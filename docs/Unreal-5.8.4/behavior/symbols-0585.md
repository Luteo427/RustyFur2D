# Записи 584001–585000

[По модулям](README.md) · [Предыдущий том](symbols-0584.md) · [Следующий том](symbols-0586.md)

<a id="sym-584001"></a>

## UPCGPaintTool::TryDeletePointsFromBrush::__anon0f7303a40302

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 378 · function

```
UPCGPaintTool::TryDeletePointsFromBrush::__anon0f7303a40302(FName DataInstanceName)
```

Лямбда AST · строки 378–401

```
377 Захват лямбды — [this]
379 Вызывает check(ToolSettings)
380 Объявляет — const FPCGInteractiveToolWorkingData_PointArrayData* WorkingData = ToolSettings->GetTypedWorkingData<FPCGInteractiveToolWorkingData_PointArrayData>(DataInstanceName);
381 Объявляет — UPCGPointArrayData* PointData = WorkingData ? WorkingData->GetPointArrayData() : nullptr;
383 Если (!PointData)
385   Завершает вызов без значения
389 Объявляет — FSphere Sphere(LastBrushStamp.WorldPosition, CurrentBrushRadius);
391 Объявляет — TArray<FTransform> Transforms = PointData->GetTransformsCopy();
392 Цикл — for(int32 Index = PointData->GetNumPoints() - 1; Index >= 0 ; --Index)
394   Если (Sphere.IsInside(Transforms[Index].GetLocation()))
396     Вызывает PointData->RemoveAt(Index)
400 Вызывает NotifyDataChanged(PointData)
```

<a id="sym-584002"></a>

## UPCGPaintToolBuilder::CanBuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 416 · function

```
bool UPCGPaintToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 416–423

```
418 Объявляет — const UPCGInteractiveToolSettings_PaintTool* SettingsCDO = GetDefault<UPCGInteractiveToolSettings_PaintTool>();
419 Вызывает check(SettingsCDO)
421 Возвращает SceneState.SelectedActors.IsEmpty() || SceneState.SelectedActors.ContainsByPredicate([SettingsCDO](const AActor* InActor) { return SettingsCDO->IsWorkingActorCompatible(InActor); })
```

<a id="sym-584003"></a>

## UPCGPaintToolBuilder::CanBuildTool::__anon0f7303a40402

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 422 · function

```
UPCGPaintToolBuilder::CanBuildTool::__anon0f7303a40402(const AActor* InActor)
```

Лямбда AST · строки 422–422

```
422 Захват лямбды — [SettingsCDO]
422 Возвращает SettingsCDO->IsWorkingActorCompatible(InActor)
```

<a id="sym-584004"></a>

## UPCGPaintToolBuilder::BuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.cpp, строка 425 · function

```
UInteractiveTool * UPCGPaintToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 425–446

```
427 Объявляет — UPCGPaintTool* NewTool = NewObject<UPCGPaintTool>(SceneState.ToolManager);
429 Вызывает NewTool->SetToolInfo( { .ToolDisplayName = PCGPaintTool::Constants::ToolDisplayName, .ToolDisplayMessage = PCGPaintTool::Constants::ToolDescription, .ToolIcon = FPCGEditorModeStyle::Get().GetBrush("PCGEditorMode.Tools.Paint") })
436 Объявляет — UToolTarget* const Target = SceneState.TargetManager->BuildFirstSelectedTargetable(SceneState, FToolTargetTypeRequirements{});
437 Вызывает NewTool->SetTarget(Target)
438 Вызывает NewTool->SetWorld(SceneState.World)
440 Если (UE::PCG::EditorMode::Tool::BuildTool(NewTool) == false)
442   Возвращает nullptr
445 Возвращает NewTool
```

<a id="sym-584005"></a>

## UPCGInteractiveToolSettings_PaintTool::UPCGInteractiveToolSettings_PaintTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 21 · prototype

```
UPCGInteractiveToolSettings_PaintTool::UPCGInteractiveToolSettings_PaintTool()
```

[Разбор связанной реализации](symbols-0584.md#sym-583973)

<a id="sym-584006"></a>

## UPCGInteractiveToolSettings_PaintTool::StaticGetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 23 · prototype

```
FName UPCGInteractiveToolSettings_PaintTool::StaticGetToolTag()
```

[Разбор связанной реализации](symbols-0584.md#sym-583974)

<a id="sym-584007"></a>

## UPCGInteractiveToolSettings_PaintTool::GetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 26 · prototype

```
FName UPCGInteractiveToolSettings_PaintTool::GetToolTag() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583975)

Комментарий исходника

```
~Begin UPCGInteractiveToolSettings interface
```

<a id="sym-584008"></a>

## UPCGInteractiveToolSettings_PaintTool::GetWorkingDataType

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 27 · prototype

```
const UScriptStruct * UPCGInteractiveToolSettings_PaintTool::GetWorkingDataType() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583977)

<a id="sym-584009"></a>

## UPCGInteractiveToolSettings_PaintTool::RegisterPropertyWatchers

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 28 · prototype

```
void UPCGInteractiveToolSettings_PaintTool::RegisterPropertyWatchers()
```

[Разбор связанной реализации](symbols-0584.md#sym-583978)

<a id="sym-584010"></a>

## UPCGInteractiveToolSettings_PaintTool::IsWorkingActorCompatibleInternal

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 57 · prototype

```
bool UPCGInteractiveToolSettings_PaintTool::IsWorkingActorCompatibleInternal(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0584.md#sym-583976)

<a id="sym-584011"></a>

## UPCGPaintTool::Setup

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 67 · prototype

```
void UPCGPaintTool::Setup()
```

[Разбор связанной реализации](symbols-0584.md#sym-583980)

Комментарий исходника

```
~Begin UPCGInteractiveToolSettings interface
```

<a id="sym-584012"></a>

## UPCGPaintTool::Shutdown

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 68 · prototype

```
void UPCGPaintTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0584.md#sym-583982)

<a id="sym-584013"></a>

## UPCGPaintTool::HasAccept

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 69 · prototype

```
bool UPCGPaintTool::HasAccept() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583983)

<a id="sym-584014"></a>

## UPCGPaintTool::CanAccept

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 70 · prototype

```
bool UPCGPaintTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583984)

<a id="sym-584015"></a>

## UPCGPaintTool::HasCancel

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 71 · prototype

```
bool UPCGPaintTool::HasCancel() const
```

[Разбор связанной реализации](symbols-0584.md#sym-583985)

<a id="sym-584016"></a>

## UPCGPaintTool::OnTick

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 72 · prototype

```
void UPCGPaintTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0584.md#sym-583986)

<a id="sym-584017"></a>

## UPCGPaintTool::HitTest

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 75 · prototype

```
bool UPCGPaintTool::HitTest(const FRay & Ray,FHitResult & OutHit)
```

[Разбор связанной реализации](symbols-0584.md#sym-583987)

<a id="sym-584018"></a>

## UPCGPaintTool::OnClickPress

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 78 · prototype

```
void UPCGPaintTool::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0584.md#sym-583988)

<a id="sym-584019"></a>

## UPCGPaintTool::OnUpdateDrag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 79 · prototype

```
void UPCGPaintTool::OnUpdateDrag(const FRay & Ray)
```

[Разбор связанной реализации](symbols-0584.md#sym-583989)

<a id="sym-584020"></a>

## UPCGPaintTool::ShouldRespondToMouseWheel

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 82 · prototype

```
FInputRayHit UPCGPaintTool::ShouldRespondToMouseWheel(const FInputDeviceRay & CurrentPos)
```

[Разбор связанной реализации](symbols-0584.md#sym-583990)

Комментарий исходника

```
IMouseWheelBehaviorTarget
```

<a id="sym-584021"></a>

## UPCGPaintTool::OnMouseWheelScrollUp

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 83 · prototype

```
void UPCGPaintTool::OnMouseWheelScrollUp(const FInputDeviceRay & CurrentPos)
```

[Разбор связанной реализации](symbols-0584.md#sym-583991)

<a id="sym-584022"></a>

## UPCGPaintTool::OnMouseWheelScrollDown

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 84 · prototype

```
void UPCGPaintTool::OnMouseWheelScrollDown(const FInputDeviceRay & CurrentPos)
```

[Разбор связанной реализации](symbols-0584.md#sym-583992)

<a id="sym-584023"></a>

## UPCGPaintTool::SetupBrushStampIndicator

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 86 · prototype

```
void UPCGPaintTool::SetupBrushStampIndicator()
```

[Разбор связанной реализации](symbols-0584.md#sym-583993)

<a id="sym-584024"></a>

## UPCGPaintTool::UpdateBrushStampIndicator

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 87 · prototype

```
void UPCGPaintTool::UpdateBrushStampIndicator()
```

[Разбор связанной реализации](symbols-0584.md#sym-583994)

<a id="sym-584025"></a>

## UPCGPaintTool::ShutdownBrushStampIndicator

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 88 · prototype

```
void UPCGPaintTool::ShutdownBrushStampIndicator()
```

[Разбор связанной реализации](symbols-0584.md#sym-583995)

<a id="sym-584026"></a>

## UPCGPaintTool::RestartBrushStampIndicator

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 90 · prototype

```
void UPCGPaintTool::RestartBrushStampIndicator()
```

[Разбор связанной реализации](symbols-0584.md#sym-583996)

<a id="sym-584027"></a>

## UPCGPaintTool::EstimateMaximumTargetDimension

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 93 · prototype

```
double UPCGPaintTool::EstimateMaximumTargetDimension()
```

[Разбор связанной реализации](symbols-0584.md#sym-583997)

Комментарий исходника

```
This will be used as the brush base, if not specifying a radius directly
```

<a id="sym-584028"></a>

## UPCGPaintTool::AddSinglePointFromBrush

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 96 · prototype

```
void UPCGPaintTool::AddSinglePointFromBrush()
```

[Разбор связанной реализации](symbols-0584.md#sym-583999)

<a id="sym-584029"></a>

## UPCGPaintTool::TryDeletePointsFromBrush

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 97 · prototype

```
void UPCGPaintTool::TryDeletePointsFromBrush()
```

[Разбор связанной реализации](symbols-0584.md#sym-584000)

<a id="sym-584030"></a>

## UPCGPaintTool::NotifyDataChanged

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 99 · prototype

```
void UPCGPaintTool::NotifyDataChanged(UPCGData * InData)
```

[Разбор связанной реализации](symbols-0584.md#sym-583998)

<a id="sym-584031"></a>

## UPCGPaintToolBuilder::CanBuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 120 · prototype

```
bool UPCGPaintToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584002)

<a id="sym-584032"></a>

## UPCGPaintToolBuilder::BuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Paint/PCGPaintTool.h, строка 121 · prototype

```
UInteractiveTool * UPCGPaintToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584004)

<a id="sym-584033"></a>

## UPCGBaseQueryTool::Setup

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 41 · function

```
void UPCGBaseQueryTool::Setup()
```

AST · строки 41–48

```
43 Вызывает Super::Setup()
45 Записывает в ClickBehavior значение NewObject<USingleClickInputBehavior>()
46 Вызывает ClickBehavior->Initialize(this)
47 Вызывает AddInputBehavior(ClickBehavior)
```

<a id="sym-584034"></a>

## UPCGBaseQueryTool::Shutdown

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 50 · function

```
void UPCGBaseQueryTool::Shutdown(const EToolShutdownType ShutdownType)
```

AST · строки 50–56

```
53 Вызывает UE::PCG::EditorMode::Tool::Shutdown(this, ShutdownType)
55 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-584035"></a>

## UPCGBaseQueryTool::GetHitProxy

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 58 · function

```
HHitProxy * UPCGBaseQueryTool::GetHitProxy(const FInputDeviceRay & ClickPosition) const
```

AST · строки 58–70

```
60 Объявляет — FViewport* FocusedViewport = GetToolManager()->GetContextQueriesAPI()->GetFocusedViewport();
61 Если (FocusedViewport)
63   Если (HHitProxy* HitProxy = FocusedViewport->GetHitProxy(ClickPosition.ScreenPosition.X, ClickPosition.ScreenPosition.Y))
65     Возвращает HitProxy
69 Возвращает nullptr
```

<a id="sym-584036"></a>

## UPCGBaseQueryTool::GetHitComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 72 · function

```
UActorComponent * UPCGBaseQueryTool::GetHitComponent(HHitProxy * HitProxy) const
```

AST · строки 72–90

```
74 Если (!HitProxy)
76   Возвращает nullptr
78 Иначе
78   Если (HInstancedStaticMeshInstance* ISMProxy = HitProxyCast<HInstancedStaticMeshInstance>(HitProxy))
80     Возвращает ISMProxy->Component.Get()
83   Иначе
83     Если (TTypedElement<ITypedElementObjectInterface> ObjectInterface = UTypedElementRegistry::GetInstance()->GetElement<ITypedElementObjectInterface>(HitProxy->GetElementHandle()))
85       Возвращает ObjectInterface.GetObjectAs<UActorComponent>()
89 Возвращает nullptr
```

<a id="sym-584037"></a>

## UPCGBaseQueryTool::GetHitComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 92 · function

```
UActorComponent * UPCGBaseQueryTool::GetHitComponent(const FInputDeviceRay & ClickPosition) const
```

AST · строки 92–95

```
94 Возвращает GetHitComponent(GetHitProxy(ClickPosition))
```

<a id="sym-584038"></a>

## UPCGBaseQueryTool::IsHitByClick

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 97 · function

```
FInputRayHit UPCGBaseQueryTool::IsHitByClick(const FInputDeviceRay & ClickPosition)
```

AST · строки 97–111

```
99 Объявляет — using namespace UE::PCG::EditorMode;
101 Если (UActorComponent* HitComponent = GetHitComponent(ClickPosition))
103   Объявляет — FInputRayHit Result;
104   Записывает в Result.bHit значение true
105   Записывает в Result.HitObject значение HitComponent
107   Возвращает Result
110 Возвращает {}
```

<a id="sym-584039"></a>

## UPCGBaseQueryTool::OnClicked

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 113 · function

```
void UPCGBaseQueryTool::OnClicked(const FInputDeviceRay & ClickPosition)
```

AST · строки 113–129

```
115 Объявляет — using namespace UE::PCG::EditorMode;
117 Если (HHitProxy* HitProxy = GetHitProxy(ClickPosition))
119   Объявляет — UActorComponent* HitComponent = GetHitComponent(HitProxy);
121   Объявляет — int32 InstanceIndex = INDEX_NONE;
122   Если (HInstancedStaticMeshInstance* ISMProxy = HitProxyCast<HInstancedStaticMeshInstance>(HitProxy))
124     Записывает в InstanceIndex значение ISMProxy->InstanceIndex
127   Вызывает OnHitProxy(HitProxy, HitComponent, InstanceIndex)
```

<a id="sym-584040"></a>

## UPCGBaseQueryTool::VisitHierarchy

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 131 · function

```
void UPCGBaseQueryTool::VisitHierarchy(UActorComponent * HitComponent,int32 InstanceIndex,TFunctionRef<void (UActorComponent *,AActor *,int32)> Func)
```

AST · строки 131–166

```
133 Если (!HitComponent)
135   Завершает вызов без значения
139 Объявляет — UActorComponent* CurrentComponent = HitComponent;
141 Цикл с условием — while (CurrentComponent)
143   Вызывает Func(CurrentComponent, nullptr, InstanceIndex)
145   Записывает в InstanceIndex значение INDEX_NONE
147   Объявляет — UActorComponent* ParentComponent = nullptr;
148   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(CurrentComponent))
150     Записывает в ParentComponent значение SceneComponent->GetAttachParent()
153   Записывает в CurrentComponent значение (CurrentComponent == ParentComponent ? nullptr : ParentComponent)
157 Объявляет — AActor* CurrentActor = HitComponent->GetOwner();
159 Цикл с условием — while (CurrentActor)
161   Вызывает Func(nullptr, CurrentActor, INDEX_NONE)
163   Объявляет — AActor* NewActor = CurrentActor->GetSceneOutlinerParent();
164   Записывает в CurrentActor значение (CurrentActor == NewActor ? nullptr : NewActor)
```

<a id="sym-584041"></a>

## UPCGQueryTool::StaticGetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 168 · function

```
FName UPCGQueryTool::StaticGetToolTag()
```

AST · строки 168–171

```
170 Возвращает PCGQueryTool::Constants::ToolTag
```

<a id="sym-584042"></a>

## UPCGQueryTool::OnHitProxy

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 173 · function

```
void UPCGQueryTool::OnHitProxy(HHitProxy * HitProxy,UActorComponent * HitComponent,int32 InstanceIndex)
```

AST · строки 173–218

```
175 Объявляет — auto OutputToLog = [&FoundActorLabel = FoundActorLabel, &SelectedTags = SelectedTags](UActorComponent* CurrentComponent, AActor* CurrentActor, int32 InstanceIndex) { if(CurrentComponent) { UE_LOGF(LogPCGEditor, Warning, "Component: '%ls'", *CurrentComponent->GetName()); if (InstanceIndex != INDEX_NONE) { UE_LOGF(LogPCGEditor, Warning, "Instance: '%d'", InstanceIndex); } if (!CurrentComponent->ComponentTags.IsEmpty()) { UE_LOGF(LogPCGEditor, Warning, "Tags: "); for (FName Tag : CurrentComponent->ComponentTags) { SelectedTags.Add(Tag.ToString()); UE_LOGF(LogPCGEditor, Warning, "      %ls", *Tag.ToString()); } } } else if (CurrentActor) { if (FoundActorLabel.IsEmpty()) { FoundActorLabel = CurrentActor->GetActorLabel(); } UE_LOGF(LogPCGEditor, Warning, "Actor: '%ls'", *CurrentActor->GetActorLabel()); if (!CurrentActor->Tags.IsEmpty()) { UE_LOGF(LogPCGEditor, Warning, "Tags: "); for (FName Tag : CurrentActor->Tags) { SelectedTags.Add(Tag.ToString()); UE_LOGF(LogPCGEditor, Warning, "      %ls", *Tag.ToString()); } } } };
215 Вызывает SelectedTags.Empty()
216 Записывает в FoundActorLabel значение FString()
217 Вызывает VisitHierarchy(HitComponent, InstanceIndex, OutputToLog)
```

<a id="sym-584043"></a>

## UPCGQueryTool::OnHitProxy::__anon73e664180102

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 176 · function

```
UPCGQueryTool::OnHitProxy::__anon73e664180102(UActorComponent* CurrentComponent, AActor* CurrentActor, int32 InstanceIndex)
```

Лямбда AST · строки 176–213

```
175 Захват лямбды — [&FoundActorLabel = FoundActorLabel, &SelectedTags = SelectedTags]
177 Если (CurrentComponent)
179   Вызывает UE_LOGF(LogPCGEditor, Warning, "Component: '%ls'", *CurrentComponent->GetName())
181   Если (InstanceIndex != INDEX_NONE)
183     Вызывает UE_LOGF(LogPCGEditor, Warning, "Instance: '%d'", InstanceIndex)
186   Если (!CurrentComponent->ComponentTags.IsEmpty())
188     Вызывает UE_LOGF(LogPCGEditor, Warning, "Tags: ")
189     Перебор — for (FName Tag : CurrentComponent->ComponentTags)
191       Вызывает SelectedTags.Add(Tag.ToString())
192       Вызывает UE_LOGF(LogPCGEditor, Warning, "      %ls", *Tag.ToString())
196 Иначе
196   Если (CurrentActor)
198     Если (FoundActorLabel.IsEmpty())
200       Записывает в FoundActorLabel значение CurrentActor->GetActorLabel()
202     Вызывает UE_LOGF(LogPCGEditor, Warning, "Actor: '%ls'", *CurrentActor->GetActorLabel())
203     Если (!CurrentActor->Tags.IsEmpty())
205       Вызывает UE_LOGF(LogPCGEditor, Warning, "Tags: ")
206       Перебор — for (FName Tag : CurrentActor->Tags)
208         Вызывает SelectedTags.Add(Tag.ToString())
209         Вызывает UE_LOGF(LogPCGEditor, Warning, "      %ls", *Tag.ToString())
```

<a id="sym-584044"></a>

## UPCGQueryToolBuilder::BuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 220 · function

```
UInteractiveTool * UPCGQueryToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 220–239

```
222 Объявляет — UPCGBaseQueryTool* NewTool = NewObject<UPCGBaseQueryTool>(SceneState.ToolManager, ToolClass);
224 Вызывает NewTool->SetToolInfo( { .ToolDisplayName = PCGQueryTool::Constants::ToolDisplayName, .ToolDisplayMessage = PCGQueryTool::Constants::ToolDescription, .ToolIcon = FPCGEditorModeStyle::Get().GetBrush("PCGEditorMode.Tools.Query") })
231 Если (!UE::PCG::EditorMode::Tool::BuildTool(NewTool))
233   Возвращает nullptr
235 Иначе
237   Возвращает NewTool
```

<a id="sym-584045"></a>

## UPCGQueryToolBuilder::CanBuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 241 · function

```
bool UPCGQueryToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 241–244

```
243 Возвращает !!ToolClass
```

<a id="sym-584046"></a>

## UPCGQueryToolBuilder::SetToolClass

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 246 · function

```
void UPCGQueryToolBuilder::SetToolClass(TSubclassOf<UPCGBaseQueryTool> InClass)
```

Выполняет присваивание ToolClass из InClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 246–249

```
248 Записывает в ToolClass значение InClass
```

<a id="sym-584047"></a>

## UPCGInteractiveToolSettings_Isolate::Apply

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 251 · function

```
void UPCGInteractiveToolSettings_Isolate::Apply(UInteractiveTool * OwningTool)
```

AST · строки 251–267

```
253 Если (AActor* Actor = SelectedActor.Get())
255   Объявляет — FPCGMoveResourceParams Params { .TemplateTargetClass = APCGIsolatedActor::StaticClass(), .Target = (bExtractToSelf ? Actor : nullptr), .RequiredTags = SelectedTags, .ExcludedTags = ExcludedTags, .bAttachToParent = bAttachToActor, .DefaultName = IsolatedActorLabel };
265   Вызывает UPCGActorHelpers::IsolateFromActor(Actor, Params)
```

<a id="sym-584048"></a>

## UPCGInteractiveToolSettings_Isolate::GetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 269 · function

```
FName UPCGInteractiveToolSettings_Isolate::GetToolTag() const
```

Возвращает результат UPCGIsolateTool::StaticGetToolTag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает UPCGIsolateTool::StaticGetToolTag()
```

<a id="sym-584049"></a>

## UPCGInteractiveToolSettings_Isolate::IsSelectionAllowed

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 274 · function

```
bool UPCGInteractiveToolSettings_Isolate::IsSelectionAllowed(AActor * InActor,bool bInSelection) const
```

AST · строки 274–277

```
276 Возвращает InActor && InActor->GetComponentByClass<UPCGComponent>() != nullptr
```

<a id="sym-584050"></a>

## UPCGIsolateTool::StaticGetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 279 · function

```
FName UPCGIsolateTool::StaticGetToolTag()
```

AST · строки 279–282

```
281 Возвращает PCGIsolateTool::Constants::ToolTag
```

<a id="sym-584051"></a>

## UPCGIsolateTool::Setup

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 284 · function

```
void UPCGIsolateTool::Setup()
```

AST · строки 284–288

```
286 Вызывает AddToolPropertySource(ToolSettings)
287 Вызывает Super::Setup()
```

<a id="sym-584052"></a>

## UPCGIsolateTool::CanAccept

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 290 · function

```
bool UPCGIsolateTool::CanAccept() const
```

AST · строки 290–302

```
293 Если (UPCGInteractiveToolSettings_Isolate* Settings = GetSettings())
295   Если (AActor* SelectedActor = Settings->SelectedActor.Get())
297     Возвращает SelectedActor->GetComponentByClass<UPCGComponent>() != nullptr
301 Возвращает false
```

<a id="sym-584053"></a>

## UPCGIsolateTool::GetSettings

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 304 · function

```
UPCGInteractiveToolSettings_Isolate * UPCGIsolateTool::GetSettings() const
```

AST · строки 304–319

```
306 Объявляет — TArray<UObject*> AllToolProperties = GetToolProperties(false);
308 Объявляет — UObject** FoundProperties = AllToolProperties.FindByPredicate([](const UObject* Candidate) { return Candidate->IsA<UPCGInteractiveToolSettings_Isolate>(); });
313 Если (FoundProperties)
315   Возвращает Cast<UPCGInteractiveToolSettings_Isolate>(*FoundProperties)
318 Возвращает nullptr
```

<a id="sym-584054"></a>

## UPCGIsolateTool::GetSettings::__anon73e664180202

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 309 · function

```
UPCGIsolateTool::GetSettings::__anon73e664180202(const UObject* Candidate)
```

Лямбда AST · строки 309–311

```
308 Захват лямбды — []
310 Возвращает Candidate->IsA<UPCGInteractiveToolSettings_Isolate>()
```

<a id="sym-584055"></a>

## UPCGIsolateTool::OnHitProxy

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 321 · function

```
void UPCGIsolateTool::OnHitProxy(HHitProxy * HitProxy,UActorComponent * HitComponent,int InstanceIndex)
```

AST · строки 321–358

```
323 Объявляет — AActor* FoundActor = nullptr;
324 Объявляет — TSet<FName> FoundTags;
325 Объявляет — int32 FoundInstanceIndex = INDEX_NONE;
327 Объявляет — auto GatherTags = [&FoundTags, &FoundActor, &FoundInstanceIndex](UActorComponent* CurrentComponent, AActor* CurrentActor, int32 InstanceIndex) { if(CurrentComponent) { FoundTags.Append(CurrentComponent->ComponentTags); } if (CurrentActor) { if (!FoundActor) { FoundActor = CurrentActor; } FoundTags.Append(CurrentActor->Tags); } if (InstanceIndex != INDEX_NONE) { FoundInstanceIndex = InstanceIndex; } };
350 Вызывает VisitHierarchy(HitComponent, InstanceIndex, GatherTags)
352 Если (UPCGInteractiveToolSettings_Isolate* Settings = GetSettings())
354   Записывает в Settings->SelectedActor значение FoundActor
355   Записывает в Settings->Tags значение FoundTags
356   Записывает в Settings->InstanceIndex значение FoundInstanceIndex
```

<a id="sym-584056"></a>

## UPCGIsolateTool::OnHitProxy::__anon73e664180302

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.cpp, строка 328 · function

```
UPCGIsolateTool::OnHitProxy::__anon73e664180302(UActorComponent* CurrentComponent, AActor* CurrentActor, int32 InstanceIndex)
```

Лямбда AST · строки 328–348

```
327 Захват лямбды — [&FoundTags, &FoundActor, &FoundInstanceIndex]
329 Если (CurrentComponent)
331   Вызывает FoundTags.Append(CurrentComponent->ComponentTags)
334 Если (CurrentActor)
336   Если (!FoundActor)
338     Записывает в FoundActor значение CurrentActor
341   Вызывает FoundTags.Append(CurrentActor->Tags)
344 Если (InstanceIndex != INDEX_NONE)
346   Записывает в FoundInstanceIndex значение InstanceIndex
```

<a id="sym-584057"></a>

## UPCGBaseQueryTool::Setup

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 31 · prototype

```
void UPCGBaseQueryTool::Setup()
```

[Разбор связанной реализации](symbols-0585.md#sym-584033)

Комментарий исходника

```
~Begin UInteractiveTool interface
```

<a id="sym-584058"></a>

## UPCGBaseQueryTool::Shutdown

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 32 · prototype

```
void UPCGBaseQueryTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0585.md#sym-584034)

<a id="sym-584059"></a>

## UPCGBaseQueryTool::RequiresSettings

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 36 · function

```
bool UPCGBaseQueryTool::RequiresSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-584060"></a>

## UPCGBaseQueryTool::IsHitByClick

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 40 · prototype

```
FInputRayHit UPCGBaseQueryTool::IsHitByClick(const FInputDeviceRay & ClickPosition)
```

[Разбор связанной реализации](symbols-0585.md#sym-584038)

Комментарий исходника

```
~Begin IClickBehaviorTarget interface
```

<a id="sym-584061"></a>

## UPCGBaseQueryTool::OnClicked

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 41 · prototype

```
void UPCGBaseQueryTool::OnClicked(const FInputDeviceRay & ClickPosition)
```

[Разбор связанной реализации](symbols-0585.md#sym-584039)

<a id="sym-584062"></a>

## UPCGBaseQueryTool::GetHitProxy

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 45 · prototype

```
HHitProxy * UPCGBaseQueryTool::GetHitProxy(const FInputDeviceRay & ClickPosition) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584035)

<a id="sym-584063"></a>

## UPCGBaseQueryTool::GetHitComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 46 · prototype

```
UActorComponent * UPCGBaseQueryTool::GetHitComponent(HHitProxy * HitProxy) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584036)

<a id="sym-584064"></a>

## UPCGBaseQueryTool::GetHitComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 47 · prototype

```
UActorComponent * UPCGBaseQueryTool::GetHitComponent(const FInputDeviceRay & ClickPosition) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584037)

<a id="sym-584065"></a>

## UPCGBaseQueryTool::OnHitProxy

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 48 · function

```
void UPCGBaseQueryTool::OnHitProxy(HHitProxy * HitProxy,UActorComponent * HitComponent,int InstanceIndex)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-584066"></a>

## UPCGBaseQueryTool::VisitHierarchy

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 49 · prototype

```
void UPCGBaseQueryTool::VisitHierarchy(UActorComponent * HitComponent,int32 InstanceIndex,TFunctionRef<void (UActorComponent *,AActor *,int32)> Func)
```

[Разбор связанной реализации](symbols-0585.md#sym-584040)

<a id="sym-584067"></a>

## UPCGQueryTool::HasCancel

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 66 · function

```
bool UPCGQueryTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-584068"></a>

## UPCGQueryTool::HasAccept

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 67 · function

```
bool UPCGQueryTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–67

```
67 Возвращает true
```

<a id="sym-584069"></a>

## UPCGQueryTool::CanAccept

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 68 · function

```
bool UPCGQueryTool::CanAccept() const
```

AST · строки 68–68

```
68 Возвращает !SelectedTags.IsEmpty()
```

<a id="sym-584070"></a>

## UPCGQueryTool::RequiresSettings

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 72 · function

```
bool UPCGQueryTool::RequiresSettings() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 72–72

```
72 Возвращает false
```

<a id="sym-584071"></a>

## UPCGQueryTool::StaticGetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 75 · prototype

```
FName UPCGQueryTool::StaticGetToolTag()
```

[Разбор связанной реализации](symbols-0585.md#sym-584041)

<a id="sym-584072"></a>

## UPCGQueryTool::OnHitProxy

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 84 · prototype

```
void UPCGQueryTool::OnHitProxy(HHitProxy * HitProxy,UActorComponent * HitComponent,int InstanceIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-584073"></a>

## UPCGQueryToolBuilder::CanBuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 95 · prototype

```
bool UPCGQueryToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584045)

<a id="sym-584074"></a>

## UPCGQueryToolBuilder::BuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 96 · prototype

```
UInteractiveTool * UPCGQueryToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584044)

<a id="sym-584075"></a>

## UPCGQueryToolBuilder::SetToolClass

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 98 · prototype

```
void UPCGQueryToolBuilder::SetToolClass(TSubclassOf<UPCGBaseQueryTool> InClass)
```

[Разбор связанной реализации](symbols-0585.md#sym-584046)

<a id="sym-584076"></a>

## UPCGInteractiveToolSettings_Isolate::Apply

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 111 · prototype

```
void UPCGInteractiveToolSettings_Isolate::Apply(UInteractiveTool * OwningTool)
```

[Разбор связанной реализации](symbols-0585.md#sym-584047)

<a id="sym-584077"></a>

## UPCGInteractiveToolSettings_Isolate::IsSelectionAllowed

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 112 · prototype

```
bool UPCGInteractiveToolSettings_Isolate::IsSelectionAllowed(AActor * InActor,bool bInSelection) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584049)

<a id="sym-584078"></a>

## UPCGInteractiveToolSettings_Isolate::GetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 113 · prototype

```
FName UPCGInteractiveToolSettings_Isolate::GetToolTag() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584048)

<a id="sym-584079"></a>

## UPCGIsolateTool::Setup

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 152 · prototype

```
void UPCGIsolateTool::Setup()
```

[Разбор связанной реализации](symbols-0585.md#sym-584051)

Комментарий исходника

```
~Begin UInteractiveTool interface
```

<a id="sym-584080"></a>

## UPCGIsolateTool::HasCancel

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 153 · function

```
bool UPCGIsolateTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 153–153

```
153 Возвращает true
```

<a id="sym-584081"></a>

## UPCGIsolateTool::HasAccept

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 154 · function

```
bool UPCGIsolateTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 154–154

```
154 Возвращает true
```

<a id="sym-584082"></a>

## UPCGIsolateTool::CanAccept

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 155 · prototype

```
bool UPCGIsolateTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584052)

<a id="sym-584083"></a>

## UPCGIsolateTool::RequiresSettings

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 159 · function

```
bool UPCGIsolateTool::RequiresSettings() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 159–159

```
159 Возвращает true
```

<a id="sym-584084"></a>

## UPCGIsolateTool::StaticGetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 162 · prototype

```
FName UPCGIsolateTool::StaticGetToolTag()
```

[Разбор связанной реализации](symbols-0585.md#sym-584050)

<a id="sym-584085"></a>

## UPCGIsolateTool::OnHitProxy

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 166 · prototype

```
void UPCGIsolateTool::OnHitProxy(HHitProxy * HitProxy,UActorComponent * HitComponent,int InstanceIndex)
```

[Разбор связанной реализации](symbols-0585.md#sym-584055)

Комментарий исходника

```
~Begin UPCGQueryTool interface
```

<a id="sym-584086"></a>

## UPCGIsolateTool::GetSettings

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Query/PCGQueryTool.h, строка 169 · prototype

```
UPCGInteractiveToolSettings_Isolate * UPCGIsolateTool::GetSettings() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584053)

<a id="sym-584087"></a>

## UPCGInteractiveToolSettings_Volume::UPCGInteractiveToolSettings_Volume

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 32 · function

```
UPCGInteractiveToolSettings_Volume::UPCGInteractiveToolSettings_Volume()
```

AST · строки 32–40

```
34 Объявляет — TInstancedStruct<FPCGRaycastFilterRule_Landscape> LandscapeRule = TInstancedStruct<FPCGRaycastFilterRule_Landscape>::Make();
35 Объявляет — TInstancedStruct<FPCGRaycastFilterRule_Meshes> MeshesRule = TInstancedStruct<FPCGRaycastFilterRule_Meshes>::Make();
36 Объявляет — TInstancedStruct<FPCGRaycastFilterRule_IgnorePCGGeneratedComponents> IgnorePCGGeneratedComponentsRule = TInstancedStruct<FPCGRaycastFilterRule_IgnorePCGGeneratedComponents>::Make();
37 Вызывает RaycastRuleCollection.RaycastRules.Add(LandscapeRule)
38 Вызывает RaycastRuleCollection.RaycastRules.Add(MeshesRule)
39 Вызывает RaycastRuleCollection.RaycastRules.Add(IgnorePCGGeneratedComponentsRule)
```

<a id="sym-584088"></a>

## UPCGInteractiveToolSettings_Volume::StaticGetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 42 · function

```
FName UPCGInteractiveToolSettings_Volume::StaticGetToolTag()
```

AST · строки 42–45

```
44 Возвращает PCGVolumeTool::Constants::ToolTag
```

<a id="sym-584089"></a>

## UPCGInteractiveToolSettings_Volume::GetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 47 · function

```
FName UPCGInteractiveToolSettings_Volume::GetToolTag() const
```

Возвращает результат StaticGetToolTag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает StaticGetToolTag()
```

<a id="sym-584090"></a>

## UPCGInteractiveToolSettings_Volume::GetWorkingDataType

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 52 · function

```
const UScriptStruct * UPCGInteractiveToolSettings_Volume::GetWorkingDataType() const
```

Возвращает результат FPCGInteractiveToolWorkingData_Volume::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает FPCGInteractiveToolWorkingData_Volume::StaticStruct()
```

<a id="sym-584091"></a>

## UPCGInteractiveToolSettings_Volume::IsWorkingActorCompatibleInternal

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 57 · function

```
bool UPCGInteractiveToolSettings_Volume::IsWorkingActorCompatibleInternal(const AActor * InActor) const
```

AST · строки 57–61

```
60 Возвращает InActor && (InActor->IsA<AVolume>() || InActor->GetComponentByClass<UBoxComponent>() != nullptr)
```

<a id="sym-584092"></a>

## UPCGInteractiveToolSettings_Volume::IsActorClassCompatibleInternal

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 63 · function

```
bool UPCGInteractiveToolSettings_Volume::IsActorClassCompatibleInternal(TSubclassOf<AActor> InClass) const
```

AST · строки 63–111

```
66 Если (InClass != nullptr)
68   Если (InClass->IsChildOf<AVolume>())
70     Возвращает true
73   Объявляет — bool bActorClassHasBoxComponent = false;
75   Если (AActor* ActorCDO = InClass->GetDefaultObject<AActor>())
77     Обновляет bActorClassHasBoxComponent операцией |= с ActorCDO->GetComponentByClass<UBoxComponent>() != nullptr
80     Если (!bActorClassHasBoxComponent && Cast<UBlueprintGeneratedClass>(InClass) != nullptr)
82       Объявляет — TArray<FSubobjectDataHandle> SubobjectHandles;
83       Вызывает USubobjectDataSubsystem::Get()->GatherSubobjectData(ActorCDO, SubobjectHandles)
85       Объявляет — const FSubobjectDataHandle* FoundHandle = SubobjectHandles.FindByPredicate( [](const FSubobjectDataHandle& Handle) { if (FSubobjectData* SubobjectData = Handle.GetData()) { if (const UActorComponent* ComponentTemplate = SubobjectData->GetComponentTemplate()) { return ComponentTemplate->IsA<UBoxComponent>(); } } return false; } );
100       Если (FoundHandle && FoundHandle->IsValid())
102         Обновляет bActorClassHasBoxComponent операцией |= с (FoundHandle->GetData()->GetObject<UBoxComponent>() != nullptr)
107   Возвращает bActorClassHasBoxComponent
110 Возвращает false
```

<a id="sym-584093"></a>

## UPCGInteractiveToolSettings_Volume::IsActorClassCompatibleInternal::__anon831c2dbc0102

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 87 · function

```
UPCGInteractiveToolSettings_Volume::IsActorClassCompatibleInternal::__anon831c2dbc0102(const FSubobjectDataHandle& Handle)
```

Лямбда AST · строки 87–97

```
86 Захват лямбды — []
88 Если (FSubobjectData* SubobjectData = Handle.GetData())
90   Если (const UActorComponent* ComponentTemplate = SubobjectData->GetComponentTemplate())
92     Возвращает ComponentTemplate->IsA<UBoxComponent>()
96 Возвращает false
```

<a id="sym-584094"></a>

## UPCGInteractiveToolSettings_Volume::GetFallbackActorClassToSpawn

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 113 · function

```
TOptional<TSubclassOf<AActor>> UPCGInteractiveToolSettings_Volume::GetFallbackActorClassToSpawn() const
```

AST · строки 113–117

```
115 Объявляет — TSubclassOf<AActor> Result = APCGVolume::StaticClass();
116 Возвращает Result
```

<a id="sym-584095"></a>

## UPCGInteractiveToolSettings_Volume::GetWorkingVolume

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 119 · function

```
AVolume * UPCGInteractiveToolSettings_Volume::GetWorkingVolume(FName DataInstanceIdentifier) const
```

AST · строки 119–127

```
121 Если (const FPCGInteractiveToolWorkingData_Volume* ToolData = GetTypedWorkingData<FPCGInteractiveToolWorkingData_Volume>(DataInstanceIdentifier))
123   Возвращает ToolData->Volume.Get()
126 Возвращает nullptr
```

<a id="sym-584096"></a>

## UPCGInteractiveToolSettings_Volume::GetWorkingBoxComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 129 · function

```
UBoxComponent * UPCGInteractiveToolSettings_Volume::GetWorkingBoxComponent(FName DataInstanceIdentifier) const
```

AST · строки 129–137

```
131 Если (const FPCGInteractiveToolWorkingData_Volume* ToolData = GetTypedWorkingData<FPCGInteractiveToolWorkingData_Volume>(DataInstanceIdentifier))
133   Возвращает ToolData->BoxComponent.Get()
136 Возвращает nullptr
```

<a id="sym-584097"></a>

## UPCGVolumeTool::Setup

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 139 · function

```
void UPCGVolumeTool::Setup()
```

AST · строки 139–161

```
141 Вызывает Super::Setup()
143 Записывает в DefaultHalfHeight значение 100
145 Записывает в ClickOrDragBehavior значение NewObject<USingleClickOrDragInputBehavior>()
146 Вызывает ClickOrDragBehavior->Initialize(this, this)
147 Вызывает AddInputBehavior(ClickOrDragBehavior)
149 Записывает в HoverBehavior значение NewObject<UMouseHoverBehavior>()
150 Вызывает HoverBehavior->Initialize(this)
151 Вызывает AddInputBehavior(HoverBehavior)
153 Вызывает AddToolPropertySource(ToolSettings)
155 Записывает в CachedRayParams значение { .World = GetWorld(), .FilterRuleCollection = &ToolSettings->RaycastRuleCollection, .bHitGroundPlanes = &ToolSettings->bHitGroundPlanes }
```

<a id="sym-584098"></a>

## UPCGVolumeTool::Shutdown

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 163 · function

```
void UPCGVolumeTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 163–168

```
165 Вызывает UE::PCG::EditorMode::Tool::Shutdown(this, ShutdownType)
167 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-584099"></a>

## UPCGVolumeTool::OnTick

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 170 · function

```
void UPCGVolumeTool::OnTick(const float DeltaTime)
```

AST · строки 170–192

```
174 Если (bIsDraggingBase || bIsDraggingHeight)
176   Объявляет — FBox Box = GetCurrentBox();
178   Если (LastBox.IsValid && (Box.GetCenter() - LastBox.GetCenter()).SquaredLength() < UE_KINDA_SMALL_NUMBER && (Box.GetExtent() - LastBox.GetExtent()).SquaredLength() < UE_KINDA_SMALL_NUMBER)
184   Иначе
186     Записывает в LastBox значение Box
187     Вызывает UpdateVolumeFromBox()
191 Вызывает Super::OnTick(DeltaTime)
```

<a id="sym-584100"></a>

## UPCGVolumeTool::UpdateVolumeFromBox

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 194 · function

```
void UPCGVolumeTool::UpdateVolumeFromBox()
```

AST · строки 194–243

```
196 Объявляет — const FVector BoxCenter = LastBox.GetCenter();
197 Объявляет — FVector Extent = 2.0 * LastBox.GetExtent();
201 Если (FSnappingUtils::IsSnapToGridEnabled())
203   Объявляет — FVector SnappedCenter = BoxCenter;
204   Объявляет — FRotator DummyRotator = FRotator::ZeroRotator;
205   Вызывает FSnappingUtils::SnapToBSPVertex(SnappedCenter, FVector::ZeroVector, DummyRotator)
208   Обновляет Extent.Z операцией += с 2.0 * FMath::Abs(SnappedCenter.Z - BoxCenter.Z)
211 Если (AVolume* WorkingVolume = ToolSettings ? ToolSettings->GetWorkingVolume(ToolSettings->DataInstance) : nullptr; WorkingVolume && WorkingVolume->GetBrushComponent())
214   Вызывает WorkingVolume->SetActorTransform(FTransform(BoxCenter))
217   Объявляет — UCubeBuilder* Builder = NewObject<UCubeBuilder>();
218   Записывает в Builder->X значение Extent.X
219   Записывает в Builder->Y значение Extent.Y
220   Записывает в Builder->Z значение Extent.Z
221   Вызывает UActorFactory::CreateBrushForVolumeActor(WorkingVolume, Builder)
223 Иначе
223   Если (UBoxComponent* WorkingBoxComponent = ToolSettings ? ToolSettings->GetWorkingBoxComponent(ToolSettings->DataInstance) : nullptr)
226     Если (ToolSettings->HasSpawnedActor() && WorkingBoxComponent->GetOwner() && WorkingBoxComponent->GetOwner()->GetRootComponent() && WorkingBoxComponent->GetOwner()->GetRootComponent() != WorkingBoxComponent)
231       Вызывает WorkingBoxComponent->GetOwner()->GetRootComponent()->SetWorldTransform(FTransform(BoxCenter))
233       Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
234       Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(WorkingBoxComponent->GetOwner()->GetRootComponent(), EmptyPropertyChangedEvent)
237     Вызывает WorkingBoxComponent->SetWorldTransform(FTransform(BoxCenter))
238     Вызывает WorkingBoxComponent->SetBoxExtent(0.5 * Extent)
240     Объявляет — FPropertyChangedEvent EmptyPropertyChangedEvent(nullptr);
241     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(WorkingBoxComponent, EmptyPropertyChangedEvent)
```

<a id="sym-584101"></a>

## UPCGVolumeTool::GetCurrentBox

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 245 · function

```
FBox UPCGVolumeTool::GetCurrentBox() const
```

AST · строки 245–298

```
247 Объявляет — FVector BoxCenter;
248 Объявляет — FVector HalfExtents;
250 Если (bIsDraggingBase)
252   Записывает в BoxCenter.X значение 0.5 * (FirstPoint.X + InteractiveSecondPoint.X)
253   Записывает в BoxCenter.Y значение 0.5 * (FirstPoint.Y + InteractiveSecondPoint.Y)
255   Записывает в HalfExtents.X значение 0.5 * FMath::Abs(FirstPoint.X - InteractiveSecondPoint.X)
256   Записывает в HalfExtents.Y значение 0.5 * FMath::Abs(FirstPoint.Y - InteractiveSecondPoint.Y)
258 Иначе
260   Записывает в BoxCenter.X значение 0.5 * (FirstPoint.X + SecondPoint.X)
261   Записывает в BoxCenter.Y значение 0.5 * (FirstPoint.Y + SecondPoint.Y)
263   Записывает в HalfExtents.X значение 0.5 * FMath::Abs(FirstPoint.X - SecondPoint.X)
264   Записывает в HalfExtents.Y значение 0.5 * FMath::Abs(FirstPoint.Y - SecondPoint.Y)
268 Объявляет — const double Bias = 1.0;
270 Если (bIsDraggingHeight)
272   Объявляет — const double MaxRayLength = 1000000.0;
273   Объявляет — FVector PointOnRay, PointOnVertical;
274   Вызывает FMath::SegmentDistToSegment(LastRay.Origin, LastRay.Origin + LastRay.Direction * MaxRayLength, SecondPoint - 0.5 * MaxRayLength * FVector::ZAxisVector, SecondPoint + 0.5 * MaxRayLength * FVector::ZAxisVector, PointOnRay, PointOnVertical)
276   Объявляет — double MinZ, MaxZ;
277   Если (PointOnVertical.Z < FirstPoint.Z)
279     Записывает в MinZ значение PointOnVertical.Z
280     Записывает в MaxZ значение FirstPoint.Z + Bias
282   Иначе
284     Записывает в MinZ значение FirstPoint.Z - Bias
285     Записывает в MaxZ значение PointOnVertical.Z
288   Записывает в BoxCenter.Z значение 0.5 * (MaxZ + MinZ)
289   Записывает в HalfExtents.Z значение 0.5 * (MaxZ - MinZ)
291 Иначе
293   Записывает в BoxCenter.Z значение FirstPoint.Z - Bias
294   Записывает в HalfExtents.Z значение DefaultHalfHeight
297 Возвращает FBox(BoxCenter - HalfExtents, BoxCenter + HalfExtents)
```

<a id="sym-584102"></a>

## UPCGVolumeTool::CanAccept

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 300 · function

```
bool UPCGVolumeTool::CanAccept() const
```

AST · строки 300–305

```
303 Возвращает ToolSettings && (ToolSettings->GetWorkingVolume(ToolSettings->DataInstance) != nullptr || ToolSettings->GetWorkingBoxComponent(ToolSettings->DataInstance) != nullptr)
```

<a id="sym-584103"></a>

## UPCGVolumeTool::IsHitByClick

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 307 · function

```
FInputRayHit UPCGVolumeTool::IsHitByClick(const FInputDeviceRay & ClickPosition)
```

AST · строки 307–313

```
310 Объявляет — FInputRayHit DummyHit;
311 Записывает в DummyHit.bHit значение true
312 Возвращает DummyHit
```

<a id="sym-584104"></a>

## UPCGVolumeTool::OnClicked

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 315 · function

```
void UPCGVolumeTool::OnClicked(const FInputDeviceRay & ClickPosition)
```

AST · строки 315–329

```
317 Записывает в bIsDraggingBase значение false
319 Если (bBaseSelectionDone)
321   Записывает в LastBox значение GetCurrentBox()
322   Записывает в bBaseSelectionDone значение false
323   Записывает в bIsDraggingHeight значение false
325   Вызывает UpdateVolumeFromBox()
```

<a id="sym-584105"></a>

## UPCGVolumeTool::CanBeginClickDragSequence

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 331 · function

```
FInputRayHit UPCGVolumeTool::CanBeginClickDragSequence(const FInputDeviceRay & DragPosition)
```

AST · строки 331–341

```
334 Объявляет — using namespace UE::PCG::EditorMode::Scene;
335 Если (TOptional<FViewHitResult> Result = ViewportRay(DragPosition, CachedRayParams))
337   Возвращает Result->ToInputRayHit()
340 Возвращает {}
```

<a id="sym-584106"></a>

## UPCGVolumeTool::OnClickPress

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 343 · function

```
void UPCGVolumeTool::OnClickPress(const FInputDeviceRay & ClickPosition)
```

AST · строки 343–356

```
346 Записывает в bBaseSelectionDone значение false
347 Записывает в bIsDraggingBase значение false
349 Объявляет — using namespace UE::PCG::EditorMode::Scene;
350 Если (TOptional<FViewHitResult> Result = ViewportRay(ClickPosition, CachedRayParams))
352   Записывает в FirstPoint значение Result->ImpactPosition
353   Записывает в InteractiveSecondPoint значение FirstPoint
354   Записывает в bIsDraggingBase значение true
```

<a id="sym-584107"></a>

## UPCGVolumeTool::OnClickDrag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 358 · function

```
void UPCGVolumeTool::OnClickDrag(const FInputDeviceRay & DragPosition)
```

AST · строки 358–362

```
361 Записывает в InteractiveSecondPoint значение GetBaseDragPosition(DragPosition)
```

<a id="sym-584108"></a>

## UPCGVolumeTool::OnClickRelease

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 364 · function

```
void UPCGVolumeTool::OnClickRelease(const FInputDeviceRay & ReleasePosition)
```

AST · строки 364–375

```
366 Вызывает OnClickDrag(ReleasePosition)
367 Записывает в SecondPoint значение GetBaseDragPosition(ReleasePosition)
369 Записывает в LastRay значение ReleasePosition.WorldRay
371 Записывает в bIsDraggingBase значение false
372 Записывает в bBaseSelectionDone значение true
373 Записывает в bIsDraggingHeight значение true
374 Вызывает OnTerminateDragSequence()
```

<a id="sym-584109"></a>

## UPCGVolumeTool::GetBaseDragPosition

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 377 · function

```
FVector UPCGVolumeTool::GetBaseDragPosition(const FInputDeviceRay & DragPosition) const
```

AST · строки 377–382

```
380 Объявляет — FPlane BasePlane(FirstPoint, FVector::ZAxisVector);
381 Возвращает FMath::RayPlaneIntersection(DragPosition.WorldRay.Origin, DragPosition.WorldRay.Direction, BasePlane)
```

<a id="sym-584110"></a>

## UPCGVolumeTool::BeginHoverSequenceHitTest

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 384 · function

```
FInputRayHit UPCGVolumeTool::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 384–396

```
387 Объявляет — FInputRayHit Hit;
390 Если (bBaseSelectionDone)
392   Записывает в Hit.bHit значение true
395 Возвращает Hit
```

<a id="sym-584111"></a>

## UPCGVolumeTool::OnUpdateHover

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 398 · function

```
bool UPCGVolumeTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 398–402

```
400 Записывает в LastRay значение DevicePos.WorldRay
401 Возвращает true
```

<a id="sym-584112"></a>

## UPCGVolumeToolBuilder::CanBuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 404 · function

```
bool UPCGVolumeToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST с фрагментами · строки 404–411

```
407 Объявляет — const UPCGInteractiveToolSettings_Volume* SettingsCDO = GetDefault<UPCGInteractiveToolSettings_Volume>();
408 Вызывает check(SettingsCDO)
409 Возвращает SceneState.SelectedActors.IsEmpty() || SceneState.SelectedActors.ContainsByPredicate([SettingsCDO](const AActor* InActor) { return SettingsCDO->IsWorkingActorCompatible(InActor); })
```

<a id="sym-584113"></a>

## UPCGVolumeToolBuilder::CanBuildTool::__anon831c2dbc0202

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 410 · function

```
UPCGVolumeToolBuilder::CanBuildTool::__anon831c2dbc0202(const AActor* InActor)
```

Лямбда AST · строки 410–410

```
410 Захват лямбды — [SettingsCDO]
410 Возвращает SettingsCDO->IsWorkingActorCompatible(InActor)
```

<a id="sym-584114"></a>

## UPCGVolumeToolBuilder::BuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.cpp, строка 413 · function

```
UInteractiveTool * UPCGVolumeToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 413–430

```
415 Объявляет — UPCGVolumeTool* NewTool = NewObject<UPCGVolumeTool>(SceneState.ToolManager);
417 Вызывает NewTool->SetToolInfo( { .ToolDisplayName = PCGVolumeTool::Constants::ToolDisplayName, .ToolDisplayMessage = LOCTEXT("VolumeToolDisplayMessage", "Creates or changes a volume."), .ToolIcon = FPCGEditorModeStyle::Get().GetBrush("PCGEditorMode.Tools.Volume") })
424 Если (UE::PCG::EditorMode::Tool::BuildTool(NewTool) == false)
426   Возвращает nullptr
429 Возвращает NewTool
```

<a id="sym-584115"></a>

## UPCGInteractiveToolSettings_Volume::UPCGInteractiveToolSettings_Volume

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 23 · prototype

```
UPCGInteractiveToolSettings_Volume::UPCGInteractiveToolSettings_Volume()
```

[Разбор связанной реализации](symbols-0585.md#sym-584087)

<a id="sym-584116"></a>

## UPCGInteractiveToolSettings_Volume::StaticGetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 25 · prototype

```
FName UPCGInteractiveToolSettings_Volume::StaticGetToolTag()
```

[Разбор связанной реализации](symbols-0585.md#sym-584088)

<a id="sym-584117"></a>

## UPCGInteractiveToolSettings_Volume::GetToolTag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 28 · prototype

```
FName UPCGInteractiveToolSettings_Volume::GetToolTag() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584089)

Комментарий исходника

```
~Begin UPCGInteractiveToolSettings interface
```

<a id="sym-584118"></a>

## UPCGInteractiveToolSettings_Volume::GetWorkingDataType

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 29 · prototype

```
const UScriptStruct * UPCGInteractiveToolSettings_Volume::GetWorkingDataType() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584090)

<a id="sym-584119"></a>

## UPCGInteractiveToolSettings_Volume::CanResetToolData

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 30 · function

```
bool UPCGInteractiveToolSettings_Volume::CanResetToolData(FName DataInstanceIdentifier)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-584120"></a>

## UPCGInteractiveToolSettings_Volume::GetWorkingVolume

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 33 · prototype

```
AVolume * UPCGInteractiveToolSettings_Volume::GetWorkingVolume(FName DataInstanceIdentifier) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584095)

<a id="sym-584121"></a>

## UPCGInteractiveToolSettings_Volume::GetWorkingBoxComponent

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 34 · prototype

```
UBoxComponent * UPCGInteractiveToolSettings_Volume::GetWorkingBoxComponent(FName DataInstanceIdentifier) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584096)

<a id="sym-584122"></a>

## UPCGInteractiveToolSettings_Volume::IsWorkingActorCompatibleInternal

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 48 · prototype

```
bool UPCGInteractiveToolSettings_Volume::IsWorkingActorCompatibleInternal(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584091)

Комментарий исходника

```
This function is called by the builder using UPCGInteractiveToolSettings_Volume default class which prohibits to have override
implementation of this function by child classes. Mark it final for that reason, to be revisited if we change the tool classes hierarchy.
```

<a id="sym-584123"></a>

## UPCGInteractiveToolSettings_Volume::IsActorClassCompatibleInternal

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 49 · prototype

```
bool UPCGInteractiveToolSettings_Volume::IsActorClassCompatibleInternal(TSubclassOf<AActor> InClass) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584092)

<a id="sym-584124"></a>

## UPCGInteractiveToolSettings_Volume::GetFallbackActorClassToSpawn

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 50 · prototype

```
TOptional<TSubclassOf<AActor>> UPCGInteractiveToolSettings_Volume::GetFallbackActorClassToSpawn() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584094)

<a id="sym-584125"></a>

## UPCGVolumeTool::HasCancel

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 65 · function

```
bool UPCGVolumeTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-584126"></a>

## UPCGVolumeTool::HasAccept

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 66 · function

```
bool UPCGVolumeTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-584127"></a>

## UPCGVolumeTool::Setup

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 68 · prototype

```
void UPCGVolumeTool::Setup()
```

[Разбор связанной реализации](symbols-0585.md#sym-584097)

<a id="sym-584128"></a>

## UPCGVolumeTool::Shutdown

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 69 · prototype

```
void UPCGVolumeTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0585.md#sym-584098)

<a id="sym-584129"></a>

## UPCGVolumeTool::OnTick

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 70 · prototype

```
void UPCGVolumeTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0585.md#sym-584099)

<a id="sym-584130"></a>

## UPCGVolumeTool::CanAccept

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 71 · prototype

```
bool UPCGVolumeTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584102)

<a id="sym-584131"></a>

## UPCGVolumeTool::IsHitByClick

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 75 · prototype

```
FInputRayHit UPCGVolumeTool::IsHitByClick(const FInputDeviceRay & ClickPosition)
```

[Разбор связанной реализации](symbols-0585.md#sym-584103)

Комментарий исходника

```
~Begin IClickBehaviorTarget interface
```

<a id="sym-584132"></a>

## UPCGVolumeTool::OnClicked

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 76 · prototype

```
void UPCGVolumeTool::OnClicked(const FInputDeviceRay & ClickPosition)
```

[Разбор связанной реализации](symbols-0585.md#sym-584104)

<a id="sym-584133"></a>

## UPCGVolumeTool::CanBeginClickDragSequence

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 80 · prototype

```
FInputRayHit UPCGVolumeTool::CanBeginClickDragSequence(const FInputDeviceRay & DragPosition)
```

[Разбор связанной реализации](symbols-0585.md#sym-584105)

Комментарий исходника

```
~Begin IClickDragBehaviorTarget interface
```

<a id="sym-584134"></a>

## UPCGVolumeTool::OnClickPress

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 81 · prototype

```
void UPCGVolumeTool::OnClickPress(const FInputDeviceRay & ClickPosition)
```

[Разбор связанной реализации](symbols-0585.md#sym-584106)

<a id="sym-584135"></a>

## UPCGVolumeTool::OnClickDrag

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 82 · prototype

```
void UPCGVolumeTool::OnClickDrag(const FInputDeviceRay & DragPosition)
```

[Разбор связанной реализации](symbols-0585.md#sym-584107)

<a id="sym-584136"></a>

## UPCGVolumeTool::OnClickRelease

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 83 · prototype

```
void UPCGVolumeTool::OnClickRelease(const FInputDeviceRay & ReleasePosition)
```

[Разбор связанной реализации](symbols-0585.md#sym-584108)

<a id="sym-584137"></a>

## UPCGVolumeTool::OnTerminateDragSequence

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 84 · function

```
void UPCGVolumeTool::OnTerminateDragSequence()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-584138"></a>

## UPCGVolumeTool::BeginHoverSequenceHitTest

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 88 · prototype

```
FInputRayHit UPCGVolumeTool::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0585.md#sym-584110)

Комментарий исходника

```
~Begin IHoverBehaviorTarget interface
```

<a id="sym-584139"></a>

## UPCGVolumeTool::OnBeginHover

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 89 · function

```
void UPCGVolumeTool::OnBeginHover(const FInputDeviceRay & DevicePos)
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-584140"></a>

## UPCGVolumeTool::OnUpdateHover

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 90 · prototype

```
bool UPCGVolumeTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0585.md#sym-584111)

<a id="sym-584141"></a>

## UPCGVolumeTool::OnEndHover

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 91 · function

```
void UPCGVolumeTool::OnEndHover()
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-584142"></a>

## UPCGVolumeTool::GetCurrentBox

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 95 · prototype

```
FBox UPCGVolumeTool::GetCurrentBox() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584101)

<a id="sym-584143"></a>

## UPCGVolumeTool::UpdateVolumeFromBox

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 96 · prototype

```
void UPCGVolumeTool::UpdateVolumeFromBox()
```

[Разбор связанной реализации](symbols-0585.md#sym-584100)

<a id="sym-584144"></a>

## UPCGVolumeTool::GetBaseDragPosition

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 97 · prototype

```
FVector UPCGVolumeTool::GetBaseDragPosition(const FInputDeviceRay & DragPosition) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584109)

<a id="sym-584145"></a>

## UPCGVolumeToolBuilder::CanBuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 128 · prototype

```
bool UPCGVolumeToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584112)

<a id="sym-584146"></a>

## UPCGVolumeToolBuilder::BuildTool

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Tools/Volume/PCGVolumeTool.h, строка 129 · prototype

```
UInteractiveTool * UPCGVolumeToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584114)

<a id="sym-584147"></a>

## SPCGEdModeAcceptToolOverlay::Construct

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGEdModeAcceptToolOverlay.cpp, строка 10 · function

```
void SPCGEdModeAcceptToolOverlay::Construct(const FArguments & InArgs)
```

AST · строки 10–78

```
12 Записывает в Args значение InArgs
15 Вызывает SetCanTick(false)
17 Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
19 Операция — this->ChildSlot [ SNew(SHorizontalBox) .Visibility(EVisibility::SelfHitTestInvisible) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .Padding(FMargin(0.0f, 0.0f, 0.f, 15.f)) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("EditorViewport.OverlayBrush")) .Padding(8.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SImage) .Image(Args._ActiveToolIcon) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(STextBlock) .Text(Args._ActiveToolDisplayName) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0, 0.f, 2.f, 0.f)) [ SNew(SPrimaryButton) .Text(Args._AcceptButtonLabel) .ToolTipText(Args._AcceptButtonTooltip) .OnClicked(Args._OnAcceptButtonClicked) .IsEnabled(Args._IsAcceptButtonEnabled) .Visibility(Args._GetAcceptButtonVisibility) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0, 0.f, 0.f, 0.f)) [ SNew(SButton) .HAlign(HAlign_Center) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(Args._CancelButtonLabel) .ToolTipText(Args._CancelButtonTooltip) .OnClicked(Args._OnCancelButtonClicked) .IsEnabled(Args._IsCancelButtonEnabled) .Visibility(Args._GetCancelButtonVisibility) ] ] ] ]
77 Вызывает SlatePrepass()
```

<a id="sym-584148"></a>

## SPCGEdModeAcceptToolOverlay::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGEdModeAcceptToolOverlay.h, строка 12 · function

```
SPCGEdModeAcceptToolOverlay::SLATE_BEGIN_ARGS(SPCGEdModeAcceptToolOverlay)
```

AST · строки 12–18

```
13 Инициализирует — : _ActiveToolDisplayName(FText::GetEmpty()) , _ActiveToolIcon(nullptr) , _IsAcceptButtonEnabled(false) , _IsCancelButtonEnabled(false) , _GetAcceptButtonVisibility(EVisibility::Collapsed) , _GetCancelButtonVisibility(EVisibility::Collapsed)
18 Пустое тело функции.
```

<a id="sym-584149"></a>

## SPCGEdModeAcceptToolOverlay::SLATE_ATTRIBUTE

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGEdModeAcceptToolOverlay.h, строка 20 · prototype

```
SPCGEdModeAcceptToolOverlay::SLATE_ATTRIBUTE(FText,ActiveToolDisplayName)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-584150"></a>

## SPCGToolPresetSection::Construct

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.cpp, строка 14 · function

```
void SPCGToolPresetSection::Construct(const FArguments & InArgs,UEdMode & InOwningEditorMode)
```

AST · строки 14–22

```
16 Записывает в OwningEditorMode значение &InOwningEditorMode
18 Вызывает ThisContext.Reset(NewObject<UPCGToolPresetMenuContext>())
19 Записывает в ThisContext->ThisSection значение SharedThis(this).ToWeakPtr()
21 Вызывает SetVisibility(TAttribute<EVisibility>::CreateSP(this, &SPCGToolPresetSection::OnGetVisibility))
```

<a id="sym-584151"></a>

## SPCGToolPresetSection::UpdatePresets

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.cpp, строка 24 · function

```
void SPCGToolPresetSection::UpdatePresets()
```

AST · строки 24–98

```
26 Вызывает Presets.Reset()
28 Если (OwningEditorMode.IsValid() == false)
30   Завершает вызов без значения
33 Объявляет — UPCGEditorMode* EdMode = CastChecked<UPCGEditorMode>(OwningEditorMode.Get());
35 Если (EdMode->GetToolkit().IsValid() == false)
37   Завершает вызов без значения
40 Объявляет — UPCGInteractiveToolSettings* ToolSettings = Cast<UPCGInteractiveToolSettings>(EdMode->GetCurrentToolSettings());
42 Если (ToolSettings == nullptr)
44   Завершает вызов без значения
46 Объявляет — TSharedPtr<FPCGEditorModeToolkit> Toolkit = StaticCastSharedPtr<FPCGEditorModeToolkit>(EdMode->GetToolkit().Pin());
48 Объявляет — TSharedPtr<FPCGToolPalette> PCGToolPalette = Toolkit->GetActivePCGToolPalette();
49 Если (PCGToolPalette.IsValid() == false)
51   Завершает вызов без значения
54 Объявляет — FName ToolTag = ToolSettings->GetToolTag();
56 Если (ToolTag.IsNone())
58   Завершает вызов без значения
61 Объявляет — using namespace UE::PCG::EditorMode::Utility;
63 Объявляет — TArray<FPCGGraphToolEditorData> GraphToolEditorData = GetGraphToolsWithToolTag(ToolTag);
65 Объявляет — bool bUsesExistingActor = ToolSettings->UsesExistingActor();
66 Объявляет — AActor* EditActor = ToolSettings->GetTypedWorkingActor<AActor>();
68 Вызывает Presets.Reserve(GraphToolEditorData.Num())
69 Перебор — for (const FPCGGraphToolEditorData& Candidate : GraphToolEditorData)
71   Если (!Candidate.GraphToolData.bIsPreset)
73     Переходит к следующей итерации — continue;
77   Если (bUsesExistingActor && EditActor)
79     Если (!IsPCGGraphInterfaceCompatibleWithActor(EditActor, Candidate.AssetData))
81       Переходит к следующей итерации — continue;
85   Объявляет — FPresetItemPtr NewPreset = MakeShared<FPresetItem>();
86   Записывает в NewPreset->Item значение TSoftObjectPtr<UPCGGraphInterface>(Candidate.AssetData.ToSoftObjectPath())
87   Записывает в NewPreset->Name значение Candidate.GraphToolData.DisplayName.IsEmpty() ? FText::AsCultureInvariant(Candidate.AssetData.AssetName.ToString()) : Candidate.GraphToolData.DisplayName
90   Записывает в NewPreset->Tooltip значение Candidate.GraphToolData.Tooltip
91   Вызывает Presets.Add(NewPreset)
94 Операция — ChildSlot [ MakePresetToolbar().ToSharedRef() ]
```

<a id="sym-584152"></a>

## SPCGToolPresetSection::HasPresets

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.cpp, строка 100 · function

```
bool SPCGToolPresetSection::HasPresets() const
```

AST · строки 100–103

```
102 Возвращает Presets.Num() > 0
```

<a id="sym-584153"></a>

## SPCGToolPresetSection::MakePresetToolbar

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.cpp, строка 105 · function

```
TSharedPtr<SWidget> SPCGToolPresetSection::MakePresetToolbar() const
```

AST · строки 105–126

```
107 Объявляет — TSharedRef<FSlimHorizontalUniformToolBarBuilder> ToolBarBuilder = MakeShared<FSlimHorizontalUniformToolBarBuilder>(nullptr, FMultiBoxCustomization::None, nullptr, false);
109 Вызывает ToolBarBuilder->SetStyle(&FAppStyle::Get(), "SlimPaletteToolBar")
111 Объявляет — static FName MenuName = "PCGToolPresetMenu";
112 Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
114   Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
116   Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->RegisterMenu(MenuName, NAME_None);
117   Записывает в ToolMenu->MenuType значение EMultiBoxType::SlimHorizontalUniformToolBar
118   Записывает в ToolMenu->StyleName значение "SlimPaletteToolBar"
119   Вызывает ToolMenu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateStatic(&SPCGToolPresetSection::OnGeneratePresetMenu))
122 Объявляет — FToolMenuContext Context;
123 Вызывает Context.AddObject(ThisContext.Get())
125 Возвращает UToolMenus::Get()->GenerateWidget(MenuName, Context)
```

<a id="sym-584154"></a>

## SPCGToolPresetSection::OnGeneratePresetMenu

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.cpp, строка 128 · function

```
void SPCGToolPresetSection::OnGeneratePresetMenu(UToolMenu * ToolMenu)
```

AST · строки 128–150

```
130 Объявляет — const UPCGToolPresetMenuContext* MenuContext = ToolMenu->FindContext<UPCGToolPresetMenuContext>();
132 Если (!ensure(MenuContext && MenuContext->ThisSection.IsValid()))
134   Завершает вызов без значения
137 Объявляет — TSharedPtr<SPCGToolPresetSection> ThisSection = MenuContext->ThisSection.Pin();
139 Перебор — for(const FPresetItemPtr& PresetItemPtr : ThisSection->GetPresets())
141   Объявляет — FUIAction Action;
142   Записывает в Action.CanExecuteAction значение FCanExecuteAction::CreateStatic(&SPCGToolPresetSection::CanActivatePreset, PresetItemPtr.ToWeakPtr(), MenuContext)
143   Записывает в Action.ExecuteAction значение FExecuteAction::CreateStatic(&SPCGToolPresetSection::ActivatePreset, PresetItemPtr.ToWeakPtr(), MenuContext)
144   Записывает в Action.GetActionCheckState значение FGetActionCheckState::CreateStatic(&SPCGToolPresetSection::IsPresetActive, PresetItemPtr.ToWeakPtr(), MenuContext)
146   Объявляет — TAttribute<FText> TooltipAttribute = TAttribute<FText>::CreateStatic(&SPCGToolPresetSection::GetPresetTooltip, PresetItemPtr.ToWeakPtr(), MenuContext);
148   Вызывает ToolMenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitToolBarButton(FName(PresetItemPtr->Name.ToString()), Action, PresetItemPtr->Name, TooltipAttribute, FSlateIconFinder::FindIconForClass(UPCGGraph::StaticClass()), EUserInterfaceActionType::ToggleButton))
```

<a id="sym-584155"></a>

## SPCGToolPresetSection::CanActivatePreset

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.cpp, строка 152 · function

```
bool SPCGToolPresetSection::CanActivatePreset(TWeakPtr<FPresetItem> PresetItemWeakPtr,const UPCGToolPresetMenuContext * Context)
```

Возвращает результат PresetItemWeakPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает PresetItemWeakPtr.IsValid()
```

<a id="sym-584156"></a>

## SPCGToolPresetSection::ActivatePreset

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.cpp, строка 157 · function

```
void SPCGToolPresetSection::ActivatePreset(TWeakPtr<FPresetItem> PresetItemWeakPtr,const UPCGToolPresetMenuContext * Context)
```

AST · строки 157–173

```
159 Если (PresetItemWeakPtr.IsValid() == false || Context->ThisSection.IsValid() == false)
161   Завершает вызов без значения
164 Объявляет — UPCGEditorMode* EdMode = CastChecked<UPCGEditorMode>(Context->ThisSection.Pin()->OwningEditorMode.Get());
166 Если (UPCGInteractiveToolSettings* ToolSettings = Cast<UPCGInteractiveToolSettings>(EdMode->GetCurrentToolSettings()))
168   Если (UPCGGraphInterface* Graph = PresetItemWeakPtr.Pin()->Item.LoadSynchronous())
170     Вызывает ToolSettings->SetToolGraph(Graph)
```

<a id="sym-584157"></a>

## SPCGToolPresetSection::GetPresetTooltip

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.cpp, строка 175 · function

```
FText SPCGToolPresetSection::GetPresetTooltip(TWeakPtr<FPresetItem> PresetItemWeakPtr,const UPCGToolPresetMenuContext * Context)
```

AST · строки 175–183

```
177 Если (PresetItemWeakPtr.IsValid() == false || Context->ThisSection.IsValid() == false)
179   Возвращает FText::GetEmpty()
182 Возвращает PresetItemWeakPtr.Pin()->Tooltip
```

<a id="sym-584158"></a>

## SPCGToolPresetSection::IsPresetActive

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.cpp, строка 185 · function

```
ECheckBoxState SPCGToolPresetSection::IsPresetActive(TWeakPtr<FPresetItem> PresetItemWeakPtr,const UPCGToolPresetMenuContext * Context)
```

AST · строки 185–205

```
187 Если (PresetItemWeakPtr.IsValid() == false || Context->ThisSection.IsValid() == false)
189   Возвращает ECheckBoxState::Undetermined
192 Объявляет — TSharedPtr<FPresetItem> PresetItem = PresetItemWeakPtr.Pin();
194 Объявляет — UPCGEditorMode* EdMode = CastChecked<UPCGEditorMode>(Context->ThisSection.Pin()->OwningEditorMode.Get());
196 Если (UPCGInteractiveToolSettings* ToolSettings = Cast<UPCGInteractiveToolSettings>(EdMode->GetCurrentToolSettings()))
198   Если (UPCGGraphInterface* Graph = PresetItem->Item.LoadSynchronous())
200     Возвращает ToolSettings->GetToolGraph() == Graph ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
204 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-584159"></a>

## SPCGToolPresetSection::OnGetVisibility

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.cpp, строка 207 · function

```
EVisibility SPCGToolPresetSection::OnGetVisibility() const
```

AST · строки 207–215

```
209 Если (bHidePresets)
211   Возвращает EVisibility::Collapsed
214 Возвращает HasPresets() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-584160"></a>

## SPCGToolPresetSection::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.h, строка 29 · function

```
SPCGToolPresetSection::SLATE_BEGIN_ARGS(SPCGToolPresetSection)
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-584161"></a>

## SPCGToolPresetSection::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.h, строка 32 · prototype

```
SPCGToolPresetSection::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-584162"></a>

## SPCGToolPresetSection::UpdatePresets

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.h, строка 36 · prototype

```
void SPCGToolPresetSection::UpdatePresets()
```

[Разбор связанной реализации](symbols-0585.md#sym-584151)

<a id="sym-584163"></a>

## SPCGToolPresetSection::HidePresets

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.h, строка 38 · function

```
void SPCGToolPresetSection::HidePresets(bool bInHide)
```

Выполняет присваивание bHidePresets из bInHide. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в bHidePresets значение bInHide
```

<a id="sym-584164"></a>

## SPCGToolPresetSection::HasPresets

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.h, строка 40 · prototype

```
bool SPCGToolPresetSection::HasPresets() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584152)

<a id="sym-584165"></a>

## SPCGToolPresetSection::GetPresets

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.h, строка 51 · function

```
const TArray<FPresetItemPtr> & SPCGToolPresetSection::GetPresets() const
```

Границы Ctags · строки 51–51

```
51 Возвращает Presets
```

<a id="sym-584166"></a>

## SPCGToolPresetSection::MakePresetToolbar

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.h, строка 54 · prototype

```
TSharedPtr<SWidget> SPCGToolPresetSection::MakePresetToolbar() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584153)

<a id="sym-584167"></a>

## SPCGToolPresetSection::OnGeneratePresetMenu

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.h, строка 55 · prototype

```
void SPCGToolPresetSection::OnGeneratePresetMenu(UToolMenu * ToolMenu)
```

[Разбор связанной реализации](symbols-0585.md#sym-584154)

<a id="sym-584168"></a>

## SPCGToolPresetSection::CanActivatePreset

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.h, строка 57 · prototype

```
bool SPCGToolPresetSection::CanActivatePreset(TWeakPtr<FPresetItem> PresetItem,const UPCGToolPresetMenuContext * Context)
```

[Разбор связанной реализации](symbols-0585.md#sym-584155)

<a id="sym-584169"></a>

## SPCGToolPresetSection::ActivatePreset

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.h, строка 58 · prototype

```
void SPCGToolPresetSection::ActivatePreset(TWeakPtr<FPresetItem> PresetItem,const UPCGToolPresetMenuContext * Context)
```

[Разбор связанной реализации](symbols-0585.md#sym-584156)

<a id="sym-584170"></a>

## SPCGToolPresetSection::GetPresetTooltip

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.h, строка 59 · prototype

```
FText SPCGToolPresetSection::GetPresetTooltip(TWeakPtr<FPresetItem> PresetItem,const UPCGToolPresetMenuContext * Context)
```

[Разбор связанной реализации](symbols-0585.md#sym-584157)

<a id="sym-584171"></a>

## SPCGToolPresetSection::IsPresetActive

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.h, строка 60 · prototype

```
ECheckBoxState SPCGToolPresetSection::IsPresetActive(TWeakPtr<FPresetItem> PresetItem,const UPCGToolPresetMenuContext * Context)
```

[Разбор связанной реализации](symbols-0585.md#sym-584158)

<a id="sym-584172"></a>

## SPCGToolPresetSection::OnGetVisibility

Plugins/PCG/Source/PCGEditor/Private/EditorMode/Widgets/SPCGToolPresetSection.h, строка 62 · prototype

```
EVisibility SPCGToolPresetSection::OnGetVisibility() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584159)

<a id="sym-584173"></a>

## UPCGBuilderSettingsFactory::UPCGBuilderSettingsFactory

Plugins/PCG/Source/PCGEditor/Private/Factories/PCGBuilderSettingsFactory.cpp, строка 8 · function

```
UPCGBuilderSettingsFactory::UPCGBuilderSettingsFactory()
```

AST · строки 8–13

```
10 Записывает в SupportedClass значение UPCGBuilderSettings::StaticClass()
11 Записывает в bCreateNew значение true
12 Записывает в bEditAfterNew значение true
```

<a id="sym-584174"></a>

## UPCGBuilderSettingsFactory::FactoryCreateNew

Plugins/PCG/Source/PCGEditor/Private/Factories/PCGBuilderSettingsFactory.cpp, строка 15 · function

```
UObject * UPCGBuilderSettingsFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 15–18

```
17 Возвращает NewObject<UPCGBuilderSettings>(InParent, InClass, InName, Flags)
```

<a id="sym-584175"></a>

## UPCGBuilderSettingsFactory::ShouldShowInNewMenu

Plugins/PCG/Source/PCGEditor/Private/Factories/PCGBuilderSettingsFactory.cpp, строка 20 · function

```
bool UPCGBuilderSettingsFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–23

```
22 Возвращает true
```

<a id="sym-584176"></a>

## UPCGBuilderSettingsFactory::UPCGBuilderSettingsFactory

Plugins/PCG/Source/PCGEditor/Private/Factories/PCGBuilderSettingsFactory.h, строка 15 · prototype

```
UPCGBuilderSettingsFactory::UPCGBuilderSettingsFactory()
```

[Разбор связанной реализации](symbols-0585.md#sym-584173)

<a id="sym-584177"></a>

## UPCGBuilderSettingsFactory::FactoryCreateNew

Plugins/PCG/Source/PCGEditor/Private/Factories/PCGBuilderSettingsFactory.h, строка 18 · prototype

```
UObject * UPCGBuilderSettingsFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0585.md#sym-584174)

Комментарий исходника

```
~UFactory interface
```

<a id="sym-584178"></a>

## UPCGBuilderSettingsFactory::ShouldShowInNewMenu

Plugins/PCG/Source/PCGEditor/Private/Factories/PCGBuilderSettingsFactory.h, строка 19 · prototype

```
bool UPCGBuilderSettingsFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584175)

<a id="sym-584179"></a>

## UPCGComputeSourceFactory::UPCGComputeSourceFactory

Plugins/PCG/Source/PCGEditor/Private/Factories/PCGComputeSourceFactory.cpp, строка 9 · function

```
UPCGComputeSourceFactory::UPCGComputeSourceFactory()
```

AST · строки 9–14

```
11 Записывает в SupportedClass значение UPCGComputeSource::StaticClass()
12 Записывает в bCreateNew значение true
13 Записывает в bEditAfterNew значение true
```

<a id="sym-584180"></a>

## UPCGComputeSourceFactory::FactoryCreateNew

Plugins/PCG/Source/PCGEditor/Private/Factories/PCGComputeSourceFactory.cpp, строка 16 · function

```
UObject * UPCGComputeSourceFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 16–19

```
18 Возвращает NewObject<UPCGComputeSource>(InParent, InClass, InName, Flags)
```

<a id="sym-584181"></a>

## UPCGComputeSourceFactory::UPCGComputeSourceFactory

Plugins/PCG/Source/PCGEditor/Private/Factories/PCGComputeSourceFactory.h, строка 15 · prototype

```
UPCGComputeSourceFactory::UPCGComputeSourceFactory()
```

[Разбор связанной реализации](symbols-0585.md#sym-584179)

<a id="sym-584182"></a>

## UPCGComputeSourceFactory::FactoryCreateNew

Plugins/PCG/Source/PCGEditor/Private/Factories/PCGComputeSourceFactory.h, строка 18 · prototype

```
UObject * UPCGComputeSourceFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0585.md#sym-584180)

Комментарий исходника

```
~Begin UFactory interface
```

<a id="sym-584183"></a>

## UPCGComputeSourceFactory::ShouldShowInNewMenu

Plugins/PCG/Source/PCGEditor/Private/Factories/PCGComputeSourceFactory.h, строка 19 · function

```
bool UPCGComputeSourceFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-584184"></a>

## FPCGEditorInspectionDataEntry::IsValid

Plugins/PCG/Source/PCGEditor/Private/Managers/PCGEditorInspectionDataManager.cpp, строка 10 · function

```
bool FPCGEditorInspectionDataEntry::IsValid() const
```

AST · строки 10–13

```
12 Возвращает !InspectionData.TaggedData.IsEmpty()
```

<a id="sym-584185"></a>

## FPCGEditorInspectionDataEntry::Clear

Plugins/PCG/Source/PCGEditor/Private/Managers/PCGEditorInspectionDataManager.cpp, строка 15 · function

```
void FPCGEditorInspectionDataEntry::Clear()
```

AST · строки 15–22

```
17 Записывает в InspectionData значение FPCGDataCollection{}
18 Вызывает Node.Reset()
19 Записывает в PinName значение NAME_None
20 Записывает в bIsOutputPin значение true
21 Записывает в Stack значение FPCGStack{}
```

<a id="sym-584186"></a>

## FPCGEditorInspectionDataManager::Cleanup

Plugins/PCG/Source/PCGEditor/Private/Managers/PCGEditorInspectionDataManager.cpp, строка 24 · function

```
void FPCGEditorInspectionDataManager::Cleanup()
```

AST · строки 24–50

```
26 Если (PCGSourceBeingInspected.IsValid())
28   Если (PCGSourceBeingInspected->GetExecutionState().GetInspection().IsInspecting())
30     Вызывает PCGSourceBeingInspected->GetExecutionState().GetInspection().DisableInspection()
33   Вызывает PCGSourceBeingInspected.Reset()
36 Если (LastValidPCGSourceBeingInspected.IsValid())
38   Если (LastValidPCGSourceBeingInspected->GetExecutionState().GetInspection().IsInspecting())
40     Вызывает LastValidPCGSourceBeingInspected->GetExecutionState().GetInspection().DisableInspection()
43   Вызывает LastValidPCGSourceBeingInspected.Reset()
46 Перебор — for (FPCGEditorInspectionDataEntry& Entry : InspectionEntries)
48   Вызывает Entry.Clear()
```

<a id="sym-584187"></a>

## FPCGEditorInspectionDataManager::SetStackBeingInspected

Plugins/PCG/Source/PCGEditor/Private/Managers/PCGEditorInspectionDataManager.cpp, строка 52 · function

```
void FPCGEditorInspectionDataManager::SetStackBeingInspected(const FPCGStack & FullStack)
```

AST · строки 52–81

```
54 Если (FullStack == StackBeingInspected)
57   Завершает вызов без значения
60 Объявляет — IPCGGraphExecutionSource* LastSource = LastValidPCGSourceBeingInspected.Get();
61 Объявляет — IPCGGraphExecutionSource* NewSource = const_cast<IPCGGraphExecutionSource*>(FullStack.GetRootSource());
63 Если (NewSource && NewSource != LastSource)
65   Если (LastSource && LastSource->GetExecutionState().GetInspection().IsInspecting())
67     Вызывает LastSource->GetExecutionState().GetInspection().DisableInspection()
70   Записывает в LastValidPCGSourceBeingInspected значение NewSource
73 Записывает в PCGSourceBeingInspected значение NewSource
75 Записывает в StackBeingInspected значение FullStack
78 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGEditor::SetStackBeingInspected::BroadcastStackBeingInspected)
79 Вызывает OnInspectedStackChangedDelegate.Broadcast(StackBeingInspected)
```

<a id="sym-584188"></a>

## FPCGEditorInspectionDataManager::OnSourceGenerated

Plugins/PCG/Source/PCGEditor/Private/Managers/PCGEditorInspectionDataManager.cpp, строка 83 · function

```
void FPCGEditorInspectionDataManager::OnSourceGenerated(IPCGGraphExecutionSource * InSource) const
```

AST · строки 83–90

```
85 Если (InSource == GetPCGSourceBeingInspected())
87   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGEditor::OnSourceGenerated::BroadcastStackBeingInspected)
88   Вызывает OnInspectedStackChangedDelegate.Broadcast(StackBeingInspected)
```

<a id="sym-584189"></a>

## FPCGEditorInspectionDataManager::GetInspectionDataPtr

Plugins/PCG/Source/PCGEditor/Private/Managers/PCGEditorInspectionDataManager.cpp, строка 92 · function

```
const TSharedPtr<FPCGInspectionData> FPCGEditorInspectionDataManager::GetInspectionDataPtr(const FPCGEditorInspectionDataEntrySetupParams & InParams) const
```

AST · строки 92–109

```
94 Объявляет — FPCGStack Stack{};
95 Объявляет — const UPCGPin* Pin = nullptr;
97 Объявляет — const IPCGGraphExecutionSource* ExecutionSource = PCGSourceBeingInspected.Get();
98 Если (!ExecutionSource)
100   Возвращает nullptr
103 Если (!GetInspectionDataParams(InParams, Stack, Pin))
105   Возвращает nullptr
108 Возвращает ExecutionSource->GetExecutionState().GetInspection().GetInspectionDataPtr(Stack)
```

<a id="sym-584190"></a>

## FPCGEditorInspectionDataManager::InspectData

Plugins/PCG/Source/PCGEditor/Private/Managers/PCGEditorInspectionDataManager.cpp, строка 111 · function

```
bool FPCGEditorInspectionDataManager::InspectData(const FPCGEditorInspectionDataEntrySetupParams & InParams,TFunctionRef<void (const FPCGDataCollection &)> InspectFunc) const
```

AST · строки 111–128

```
113 Объявляет — FPCGStack Stack{};
114 Объявляет — const UPCGPin* Pin = nullptr;
116 Объявляет — const IPCGGraphExecutionSource* ExecutionSource = PCGSourceBeingInspected.Get();
117 Если (!ExecutionSource)
119   Возвращает false
122 Если (!GetInspectionDataParams(InParams, Stack, Pin))
124   Возвращает false
127 Возвращает ExecutionSource->GetExecutionState().GetInspection().InspectData(Stack, InspectFunc)
```

<a id="sym-584191"></a>

## FPCGEditorInspectionDataManager::SetupInspectionEntry

Plugins/PCG/Source/PCGEditor/Private/Managers/PCGEditorInspectionDataManager.cpp, строка 130 · function

```
void FPCGEditorInspectionDataManager::SetupInspectionEntry(const FPCGEditorInspectionDataEntrySetupParams & InParams)
```

AST · строки 130–134

```
132 Вызывает ConstructEntry(InParams, InspectionEntries[InParams.EntryIndex])
133 Вызывает OnInspectionEntryChangedDelegate.Broadcast(InspectionEntries[InParams.EntryIndex], InParams.EntryIndex)
```

<a id="sym-584192"></a>

## FPCGEditorInspectionDataManager::GetInspectionEntry

Plugins/PCG/Source/PCGEditor/Private/Managers/PCGEditorInspectionDataManager.cpp, строка 136 · function

```
const FPCGEditorInspectionDataEntry & FPCGEditorInspectionDataManager::GetInspectionEntry(int32 EntryIndex)
```

Границы Ctags · строки 136–140

```
138 Вызывает check(EntryIndex >= 0 && EntryIndex < NumberOfEntries)
139 Возвращает InspectionEntries[EntryIndex].IsValid() ? InspectionEntries[EntryIndex] : InspectionEntries[0]
```

<a id="sym-584193"></a>

## FPCGEditorInspectionDataManager::AddReferencedObjects

Plugins/PCG/Source/PCGEditor/Private/Managers/PCGEditorInspectionDataManager.cpp, строка 142 · function

```
void FPCGEditorInspectionDataManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 142–148

```
144 Перебор — for (FPCGEditorInspectionDataEntry& Entry : InspectionEntries)
146   Вызывает Entry.InspectionData.AddReferences(Collector)
```

<a id="sym-584194"></a>

## FPCGEditorInspectionDataManager::ConstructEntry

Plugins/PCG/Source/PCGEditor/Private/Managers/PCGEditorInspectionDataManager.cpp, строка 150 · function

```
void FPCGEditorInspectionDataManager::ConstructEntry(const FPCGEditorInspectionDataEntrySetupParams & InParams,FPCGEditorInspectionDataEntry & OutEntry) const
```

AST · строки 150–190

```
152 Записывает в OutEntry значение {}
154 Объявляет — const IPCGGraphExecutionSource* ExecutionSource = PCGSourceBeingInspected.Get();
155 Если (!ExecutionSource)
157   Завершает вызов без значения
160 Если (InParams.EntryIndex < 0 || InParams.EntryIndex >= InspectionEntries.Num() || !InParams.Node || StackBeingInspected.GetStackFrames().IsEmpty())
165   Завершает вызов без значения
168 Объявляет — FPCGStack Stack{};
169 Объявляет — const UPCGPin* Pin = nullptr;
171 Если (!GetInspectionDataParams(InParams, Stack, Pin))
173   Завершает вызов без значения
176 Вызывает check(Pin)
178 Объявляет — const bool bFoundData = ExecutionSource->GetExecutionState().GetInspection().InspectData(Stack, [&OutEntry](const FPCGDataCollection& InspectionData) { OutEntry.InspectionData = InspectionData; });
183 Если (bFoundData)
185   Записывает в OutEntry.Node значение InParams.Node
186   Записывает в OutEntry.PinName значение Pin->Properties.Label
187   Записывает в OutEntry.bIsOutputPin значение InParams.bIsOutputPin
188   Записывает в OutEntry.Stack значение MoveTemp(Stack)
```

<a id="sym-584195"></a>

## FPCGEditorInspectionDataManager::ConstructEntry::__anond210ec190102

Plugins/PCG/Source/PCGEditor/Private/Managers/PCGEditorInspectionDataManager.cpp, строка 179 · function

```
FPCGEditorInspectionDataManager::ConstructEntry::__anond210ec190102(const FPCGDataCollection& InspectionData)
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — [&OutEntry]
180 Записывает в OutEntry.InspectionData значение InspectionData
```

<a id="sym-584196"></a>

## FPCGEditorInspectionDataManager::GetInspectionDataParams

Plugins/PCG/Source/PCGEditor/Private/Managers/PCGEditorInspectionDataManager.cpp, строка 192 · function

```
bool FPCGEditorInspectionDataManager::GetInspectionDataParams(const FPCGEditorInspectionDataEntrySetupParams & InParams,FPCGStack & OutStack,UPCGPin const * & OutPin) const
```

AST · строки 192–229

```
194 Объявляет — const UPCGNode* PCGNode = InParams.Node ? InParams.Node->GetPCGNode() : nullptr;
195 Если (!PCGNode)
197   Возвращает false
200 Объявляет — const TArray<TObjectPtr<UPCGPin>>& Pins = InParams.bIsOutputPin ? PCGNode->GetOutputPins() : PCGNode->GetInputPins();
201 Объявляет — int32 PinIndex = InParams.PinIndex;
202 Если (PinIndex == INDEX_NONE)
204   Записывает в PinIndex значение InParams.PinName == NAME_None ? 0 : Pins.IndexOfByPredicate([PinName = InParams.PinName](const UPCGPin* InPin) { return InPin && InPin->Properties.Label == PinName; })
207 Если (!Pins.IsValidIndex(PinIndex))
209   Возвращает false
212 Объявляет — const UPCGPin* Pin = Pins[PinIndex];
214 Вызывает PCGEditorGraphUtils::GetInspectablePin(PCGNode, Pin, PCGNode, OutPin)
216 Если (!PCGNode || !OutPin)
218   Возвращает false
222 Записывает в OutStack значение StackBeingInspected
223 Объявляет — TArray<FPCGStackFrame>& StackFrames = OutStack.GetStackFramesMutable();
224 Вызывает StackFrames.Reserve(StackFrames.Num() + 2)
225 Вызывает StackFrames.Emplace(PCGNode)
226 Вызывает StackFrames.Emplace(OutPin)
228 Возвращает true
```

<a id="sym-584197"></a>

## FPCGEditorInspectionDataManager::GetInspectionDataParams::__anond210ec190202

Plugins/PCG/Source/PCGEditor/Private/Managers/PCGEditorInspectionDataManager.cpp, строка 204 · function

```
FPCGEditorInspectionDataManager::GetInspectionDataParams::__anond210ec190202(const UPCGPin* InPin)
```

Лямбда AST · строки 204–204

```
204 Захват лямбды — [PinName = InParams.PinName]
204 Возвращает InPin && InPin->Properties.Label == PinName
```

<a id="sym-584198"></a>

## UPCGEditorGraphNode::Construct

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNode.cpp, строка 25 · function

```
void UPCGEditorGraphNode::Construct(UPCGNode * InPCGNode)
```

AST · строки 25–31

```
27 Вызывает Super::Construct(InPCGNode)
29 Объявляет — const UPCGSettings* Settings = InPCGNode->GetSettings();
30 Записывает в bCanRenameNode значение Settings && Settings->CanUserEditTitle()
```

<a id="sym-584199"></a>

## UPCGEditorGraphNode::GetNodeTitle

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNode.cpp, строка 33 · function

```
FText UPCGEditorGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 33–52

```
35 Если (!PCGNode)
37   Возвращает NSLOCTEXT("PCGEditorGraphNode", "UnnamedNodeTitle", "Unnamed Node")
40 Если (TitleType == ENodeTitleType::FullTitle)
42   Возвращает PCGNode->GetNodeTitle(EPCGNodeTitleType::FullTitle)
44 Иначе
44   Если (TitleType == ENodeTitleType::MenuTitle)
46     Возвращает FText::FromName(PCGNode->NodeTitle)
48   Иначе
50     Возвращает PCGNode->GetNodeTitle(EPCGNodeTitleType::ListView)
```

<a id="sym-584200"></a>

## UPCGEditorGraphNode::GetNodeContextMenuActions

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNode.cpp, строка 54 · function

```
void UPCGEditorGraphNode::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 54–72

```
56 Если (!Context->Node)
58   Завершает вызов без значения
61 Вызывает Super::GetNodeContextMenuActions(Menu, Context)
64 Если (GetDefault<UPCGEditorSettings>()->bShowNodeGeneralActionsRightClickContextMenu)
66   Объявляет — FToolMenuSection& Section = Menu->AddSection("EdGraphSchemaGeneral", LOCTEXT("GeneralHeader", "General"));
67   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Delete)
68   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Cut)
69   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Copy)
70   Вызывает Section.AddMenuEntry(FGenericCommands::Get().Duplicate)
```

<a id="sym-584201"></a>

## UPCGEditorGraphNode::AllocateDefaultPins

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNode.cpp, строка 74 · function

```
void UPCGEditorGraphNode::AllocateDefaultPins()
```

AST · строки 74–80

```
76 Если (PCGNode)
78   Вызывает CreatePins(PCGNode->GetInputPins(), PCGNode->GetOutputPins())
```

<a id="sym-584202"></a>

## UPCGEditorGraphNode::CreateVisualWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNode.cpp, строка 82 · function

```
TSharedPtr<SGraphNode> UPCGEditorGraphNode::CreateVisualWidget()
```

AST · строки 82–85

```
84 Возвращает ShouldDrawCompact() ? SNew(SPCGEditorGraphNodeCompact, this) : SNew(SPCGEditorGraphNode, this)
```

<a id="sym-584203"></a>

## UPCGEditorGraphNode::ShouldDrawCompact

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNode.cpp, строка 87 · function

```
bool UPCGEditorGraphNode::ShouldDrawCompact() const
```

AST · строки 87–91

```
89 Объявляет — const UPCGSettings* Settings = GetSettings();
90 Возвращает Settings && Settings->ShouldDrawNodeCompact()
```

<a id="sym-584204"></a>

## UPCGEditorGraphNode::GetCompactNodeIcon

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNode.cpp, строка 93 · function

```
bool UPCGEditorGraphNode::GetCompactNodeIcon(FName & OutCompactNodeIcon) const
```

AST · строки 93–97

```
95 Объявляет — const UPCGSettings* Settings = GetSettings();
96 Возвращает Settings && Settings->GetCompactNodeIcon(OutCompactNodeIcon)
```

<a id="sym-584205"></a>

## UPCGEditorGraphNode::OnRenameNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNode.cpp, строка 99 · function

```
void UPCGEditorGraphNode::OnRenameNode(const FString & NewName)
```

AST · строки 99–111

```
101 Вызывает check(PCGNode)
103 Объявляет — const FName Name = FName(NewName);
104 Если (PCGNode->NodeTitle != Name)
106   Если (PCGNode->SetNodeTitle(Name))
108     Вызывает Modify()
```

<a id="sym-584206"></a>

## UPCGEditorGraphNode::OnValidateNodeTitle

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNode.cpp, строка 113 · function

```
bool UPCGEditorGraphNode::OnValidateNodeTitle(const FText & NewName,FText & OutErrorMessage)
```

AST · строки 113–128

```
115 Если (NewName.IsEmpty())
117   Записывает в OutErrorMessage значение LOCTEXT("InvalidNodeTitleEmptyName", "Empty name")
118   Возвращает false
121 Если (NewName.ToString().Len() > MaxNodeNameCharacterCount)
123   Записывает в OutErrorMessage значение LOCTEXT("InvalidNodeTitleTooLong", "Name too long")
124   Возвращает false
127 Возвращает true
```

<a id="sym-584207"></a>

## PCGEditorGraphNodeBase::GetDefaultValueInterface

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 58 · function

```
IPCGSettingsDefaultValueProvider * PCGEditorGraphNodeBase::GetDefaultValueInterface(UPCGSettings * InSettings)
```

AST · строки 58–61

```
60 Возвращает (InSettings && InSettings->Implements<UPCGSettingsDefaultValueProvider>()) ? CastChecked<IPCGSettingsDefaultValueProvider>(InSettings) : nullptr
```

<a id="sym-584208"></a>

## PCGEditorGraphNodeBase::GetDynamicPinsInterface

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 63 · function

```
IPCGDynamicPinsProvider * PCGEditorGraphNodeBase::GetDynamicPinsInterface(UPCGSettings * InSettings)
```

AST · строки 63–66

```
65 Возвращает (InSettings && InSettings->Implements<UPCGDynamicPinsProvider>()) ? CastChecked<IPCGDynamicPinsProvider>(InSettings) : nullptr
```

<a id="sym-584209"></a>

## PCGEditorGraphNodeBase::ShouldDisplayAsActive

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 69 · function

```
bool PCGEditorGraphNodeBase::ShouldDisplayAsActive(const UPCGEditorGraphNodeBase * InNode,const IPCGGraphExecutionSource * InSourceBeingDebugged,const FPCGStack * InStackBeingInspected)
```

AST · строки 69–140

```
71 Если (!InNode)
73   Возвращает true
76 Объявляет — const UPCGNode* PCGNode = InNode->GetPCGNode();
77 Если (!PCGNode)
79   Возвращает true
84 Если (!InSourceBeingDebugged || InSourceBeingDebugged->GetExecutionState().IsGenerating() || InSourceBeingDebugged->GetExecutionState().IsRefreshInProgress())
86   Возвращает true
89 Объявляет — const UPCGEngineSettings* EngineSettings = GetDefault<UPCGEngineSettings>();
90 Объявляет — const bool bActiveVisualizationEnabled = !ensure(EngineSettings) || EngineSettings->bDisplayCullingStateWhenDebugging;
91 Объявляет — const UPCGSettings* Settings = PCGNode ? PCGNode->GetSettings() : nullptr;
94 Если (InStackBeingInspected && bActiveVisualizationEnabled)
96   Если (!Settings || !Settings->IsA<UPCGRerouteSettings>())
99     Возвращает InSourceBeingDebugged->GetExecutionState().GetInspection().WasNodeExecuted(PCGNode, *InStackBeingInspected)
101   Иначе
104     Если (const UPCGNamedRerouteUsageSettings* RerouteUsageSettings = Cast<UPCGNamedRerouteUsageSettings>(Settings))
106       Объявляет — const UPCGNode* DeclarationPCGNode = RerouteUsageSettings->Declaration ? Cast<UPCGNode>(RerouteUsageSettings->Declaration->GetOuter()) : nullptr;
107       Объявляет — const UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(InNode->GetOuter());
108       Объявляет — const UPCGEditorGraphNodeBase* DeclarationNode = EditorGraph && DeclarationPCGNode ? EditorGraph->GetEditorNodeFromPCGNode(DeclarationPCGNode) : nullptr;
109       Возвращает !DeclarationNode || ShouldDisplayAsActive(DeclarationNode, InSourceBeingDebugged, InStackBeingInspected)
114     Перебор — for (const UEdGraphPin* Pin : InNode->Pins)
116       Если (Pin && Pin->Direction == EEdGraphPinDirection::EGPD_Input)
118         Перебор — for (const UEdGraphPin* LinkedPin : Pin->LinkedTo)
120           Если (const UPCGEditorGraphNodeBase* UpstreamNode = LinkedPin ? Cast<UPCGEditorGraphNodeBase>(LinkedPin->GetOwningNode()) : nullptr)
122             Объявляет — const bool bUpstreamNodeActive = ShouldDisplayAsActive(UpstreamNode, InSourceBeingDebugged, InStackBeingInspected);
123             Объявляет — const bool bUpstreamPinActive = UpstreamNode->IsOutputPinActive(LinkedPin);
125             Если (bUpstreamNodeActive && bUpstreamPinActive)
128               Возвращает true
135     Возвращает false
139 Возвращает true
```

<a id="sym-584210"></a>

## PCGEditorGraphNodeBase::NodeHasDataOverrides

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 143 · function

```
bool PCGEditorGraphNodeBase::NodeHasDataOverrides(const UPCGNode * InNode,const IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 143–162

```
145 Объявляет — const FPCGSourceDataContainer* DataContainer = PCG::DataOverride::Helpers::GetSourceDataContainer(InExecutionSource);
146 Если (!InNode || !DataContainer)
148   Возвращает false
151 Объявляет — const TArray<FPCGSourceDataStorageKey> StorageKeys = PCG::DataOverride::Helpers::CollectNodeStorageKeys(InNode, InExecutionSource);
152 Перебор — for (const FPCGSourceDataStorageKey& StorageKey : StorageKeys)
154   Объявляет — const FConstSharedStruct SharedStruct = DataContainer->Get<FPCGDeltaCollection>(StorageKey);
155   Объявляет — const FPCGDeltaCollection* DeltaCollection = SharedStruct.GetPtr<const FPCGDeltaCollection>();
156   Если (DeltaCollection && !DeltaCollection->IsEmpty())
158     Возвращает true
161 Возвращает false
```

<a id="sym-584211"></a>

## PCGEditorGraphNodeBase::NodeHasOrphanedDeltas

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 164 · function

```
bool PCGEditorGraphNodeBase::NodeHasOrphanedDeltas(const UPCGNode * InNode,const IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 164–202

```
166 Объявляет — const FPCGSourceDataContainer* DataContainer = PCG::DataOverride::Helpers::GetSourceDataContainer(InExecutionSource);
167 Если (!InNode || !DataContainer)
169   Возвращает false
172 Объявляет — const FPCGGraphExecutionInspection& Inspection = InExecutionSource->GetExecutionState().GetInspection();
174 Объявляет — const TArray<FPCGSourceDataStorageKey> StorageKeys = PCG::DataOverride::Helpers::CollectNodeStorageKeys(InNode, InExecutionSource);
175 Перебор — for (const FPCGSourceDataStorageKey& StorageKey : StorageKeys)
177   Объявляет — const FConstSharedStruct SharedStruct = DataContainer->Get<FPCGDeltaCollection>(StorageKey);
178   Объявляет — const FPCGDeltaCollection* DeltaCollection = SharedStruct.GetPtr<const FPCGDeltaCollection>();
179   Если (!DeltaCollection || DeltaCollection->IsEmpty())
181     Переходит к следующей итерации — continue;
184   Объявляет — bool bFoundOrphan = false;
185   Вызывает DeltaCollection->ForEachDelta( [&Inspection, &StorageKey, &bFoundOrphan](const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& /*Delta*/) -> bool { if (!Inspection.IsDeltaResolved(StorageKey, DeltaKey)) { bFoundOrphan = true; return false; } return true; })
196   Если (bFoundOrphan)
198     Возвращает true
201 Возвращает false
```

<a id="sym-584212"></a>

## PCGEditorGraphNodeBase::NodeHasOrphanedDeltas::__anon20f4c3c60102

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 187 · function

```
bool PCGEditorGraphNodeBase::NodeHasOrphanedDeltas::__anon20f4c3c60102(const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& )
```

Лямбда AST · строки 187–194

```
186 Захват лямбды — [&Inspection, &StorageKey, &bFoundOrphan]
188 Если (!Inspection.IsDeltaResolved(StorageKey, DeltaKey))
190   Записывает в bFoundOrphan значение true
191   Возвращает false
193 Возвращает true
```

<a id="sym-584213"></a>

## UPCGEditorGraphNodeBase::UPCGEditorGraphNodeBase

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 218 · function

```
UPCGEditorGraphNodeBase::UPCGEditorGraphNodeBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 218–222

```
219 Инициализирует — : Super(ObjectInitializer)
221 Записывает в bCanRenameNode значение false
```

<a id="sym-584214"></a>

## UPCGEditorGraphNodeBase::InitNodeGuid

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 224 · function

```
void UPCGEditorGraphNodeBase::InitNodeGuid()
```

AST · строки 224–233

```
226 Если (PCGNode)
231   Записывает в NodeGuid значение FGuid::NewDeterministicGuid(PCGNode->GetName())
```

<a id="sym-584215"></a>

## UPCGEditorGraphNodeBase::FindDiffs

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 235 · function

```
void UPCGEditorGraphNodeBase::FindDiffs(UEdGraphNode * OtherNode,FDiffResults & Results)
```

AST · строки 235–260

```
237 Вызывает Super::FindDiffs(OtherNode, Results)
240 Объявляет — const UPCGEditorGraphNodeBase* OtherPCGNode = Cast<UPCGEditorGraphNodeBase>(OtherNode);
241 Если (!OtherPCGNode)
243   Завершает вызов без значения
246 Объявляет — const UPCGSettings* SettingsA = GetSettings();
247 Объявляет — const UPCGSettings* SettingsB = OtherPCGNode->GetSettings();
249 Если (SettingsA && SettingsB)
251   Объявляет — FDiffSingleResult Diff;
252   Записывает в Diff.Diff значение EDiffType::NODE_PROPERTY
253   Записывает в Diff.Node1 значение this
254   Записывает в Diff.Node2 значение OtherNode
255   Записывает в Diff.ToolTip значение LOCTEXT("DIF_PCGSettingsPropertyToolTip", "A PCG Settings property has changed")
256   Записывает в Diff.Category значение EDiffType::MODIFICATION
258   Вызывает DiffProperties(SettingsA->GetClass(), SettingsB->GetClass(), const_cast<UPCGSettings*>(SettingsA), const_cast<UPCGSettings*>(SettingsB), Results, Diff)
```

<a id="sym-584216"></a>

## UPCGEditorGraphNodeBase::Construct

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 262 · function

```
void UPCGEditorGraphNodeBase::Construct(UPCGNode * InPCGNode)
```

AST · строки 262–287

```
264 Вызывает check(InPCGNode)
265 Записывает в PCGNode значение InPCGNode
266 Вызывает InPCGNode->OnNodeChangedDelegate.AddUObject(this, &UPCGEditorGraphNodeBase::OnNodeChanged)
268 Записывает в NodePosX значение InPCGNode->PositionX
269 Записывает в NodePosY значение InPCGNode->PositionY
270 Записывает в NodeComment значение InPCGNode->NodeComment
271 Записывает в bCommentBubblePinned значение InPCGNode->bCommentBubblePinned
272 Записывает в bCommentBubbleVisible значение InPCGNode->bCommentBubbleVisible
274 Если (const UPCGSettingsInterface* PCGSettingsInterface = InPCGNode->GetSettingsInterface())
276   Объявляет — const ENodeEnabledState NewEnabledState = !PCGSettingsInterface->bEnabled ? ENodeEnabledState::Disabled : ENodeEnabledState::Enabled;
277   Вызывает SetEnabledState(NewEnabledState)
280 Вызывает InitNodeGuid()
283 Объявляет — const UPCGEditorGraph* Graph = Cast<UPCGEditorGraph>(GetOuter());
284 Объявляет — const FPCGEditor* Editor = Graph ? Graph->GetEditor().Pin().Get() : nullptr;
285 Вызывает UpdateStructuralVisualization(Editor ? Editor->GetPCGSourceBeingInspected() : nullptr, Editor ? Editor->GetStackBeingInspected() : nullptr, /*bNewlyPlaced=*/true)
286 Вызывает UpdateGPUVisualization(Editor ? Editor->GetPCGSourceBeingInspected() : nullptr, Editor ? Editor->GetStackBeingInspected() : nullptr)
```

<a id="sym-584217"></a>

## UPCGEditorGraphNodeBase::BeginDestroy

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 289 · function

```
void UPCGEditorGraphNodeBase::BeginDestroy()
```

AST · строки 289–297

```
291 Если (PCGNode)
293   Вызывает PCGNode->OnNodeChangedDelegate.RemoveAll(this)
296 Вызывает Super::BeginDestroy()
```

<a id="sym-584218"></a>

## UPCGEditorGraphNodeBase::GetCachedPinColor

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 299 · function

```
FLinearColor UPCGEditorGraphNodeBase::GetCachedPinColor(const UPCGPin * PCGPin) const
```

AST · строки 299–315

```
301 Если (!PCGPin)
303   Возвращает GetDefault<UPCGEditorSettings>()->DefaultPinColor
306 Если (const FLinearColor* Cached = CachedPinColors.Find(PCGPin))
308   Возвращает *Cached
311 Объявляет — const FLinearColor Color = FPCGModule::GetConstDataTypeRegistry().GetPinColor(PCGPin->GetCurrentTypesID());
312 Вызывает CachedPinColors.Add(PCGPin, Color)
314 Возвращает Color
```

<a id="sym-584219"></a>

## UPCGEditorGraphNodeBase::PostTransacted

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 317 · function

```
void UPCGEditorGraphNodeBase::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 317–332

```
319 Вызывает Super::PostTransacted(TransactionEvent)
321 Объявляет — TArray<FName> PropertiesChanged = TransactionEvent.GetChangedProperties();
323 Если (PropertiesChanged.Contains(TEXT("bCommentBubblePinned")))
325   Вызывает UpdateCommentBubblePinned()
328 Если (PropertiesChanged.Contains(TEXT("NodePosX")) || PropertiesChanged.Contains(TEXT("NodePosY")))
330   Вызывает UpdatePosition()
```

<a id="sym-584220"></a>

## UPCGEditorGraphNodeBase::PostLoad

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 334 · function

```
void UPCGEditorGraphNodeBase::PostLoad()
```

AST · строки 334–342

```
336 Вызывает Super::PostLoad()
338 Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::PCGInlineConstantDefaultValues)
340   Записывает в bHasEverBeenConnected значение true
```

<a id="sym-584221"></a>

## UPCGEditorGraphNodeBase::GetNodeContextMenuActions

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 344 · function

```
void UPCGEditorGraphNodeBase::GetNodeContextMenuActions(UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

AST · строки 344–576

```
346 Объявляет — using namespace PCGEditorGraphNodeBase::Constants;
348 Если (!Context->Node)
350   Завершает вызов без значения
354 Если (Context->Pin)
356   Объявляет — const bool bIsInputPin = Context->Pin->Direction == EGPD_Input;
357   Объявляет — const EPCGPinDirection PinDirection = bIsInputPin ? EPCGPinDirection::Input : EPCGPinDirection::Output;
358   Объявляет — const bool bDynamicPinSubMenu = CanUserAddRemoveDynamicPins(PinDirection);
359   Объявляет — const bool bCanRenameDynamicPin = CanUserRenameDynamicPin(const_cast<UEdGraphPin*>(Context->Pin));
360   Объявляет — const bool bDefaultValueSubMenu = !Context->Pin->HasAnyConnections() && IsSettingsDefaultValuesEnabled();
362   Если (bDynamicPinSubMenu || bCanRenameDynamicPin || bDefaultValueSubMenu)
364     Объявляет — FToolMenuSection& Section = Menu->AddSection("EdGraphSchemaPinActions", LOCTEXT("PinActionsMenuHeader", "Pin Actions"));
366     Если (bDynamicPinSubMenu)
368       Вызывает Section.AddMenuEntry(bIsInputPin ? FPCGEditorCommands::Get().AddInputPin : FPCGEditorCommands::Get().AddOutputPin)
370       Объявляет — const FText RemoveLabel = bIsInputPin ? LOCTEXT("RemoveInputPin", "Remove Input Pin") : LOCTEXT("RemoveOutputPin", "Remove Output Pin");
371       Объявляет — const FText RemoveTooltip = bIsInputPin ? LOCTEXT("RemoveInputPinTooltip", "Remove this input pin from the current node") : LOCTEXT("RemoveOutputPinTooltip", "Remove this output pin from the current node");
373       Вызывает Section.AddMenuEntry("RemovePin", RemoveLabel, RemoveTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Pin = Context->Pin, PinDirection, this] { const_cast<UPCGEditorGraphNodeBase*>(this)->OnUserRemoveDynamicPin(const_cast<UEdGraphPin*>(Pin), PinDirection); }), FCanExecuteAction::CreateLambda([Pin = Context->Pin, PinDirection, this] { return this->CanUserRemoveDynamicPin(const_cast<UEdGraphPin*>(Pin), PinDirection); })))
388     Если (bCanRenameDynamicPin)
390       Вызывает Section.AddMenuEntry("RenamePin", LOCTEXT("RenamePin", "Rename Pin"), LOCTEXT("RenamePinTooltip", "Rename this pin"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([Pin = Context->Pin, this] { OnRequestPinRenameDelegate.ExecuteIfBound(const_cast<UEdGraphPin*>(Pin)); })))
401     Если (bDefaultValueSubMenu)
403       Объявляет — const FName PinLabel = Context->Pin->PinName;
404       Объявляет — const bool bIsActive = IsPinDefaultValueActivated(PinLabel);
406       Вызывает Section.AddMenuEntry(TEXT("ActivateInlineConstantPin"), bIsActive ? LOCTEXT("DeactivateInlineConstantPin", "Deactivate Inline Constant") : LOCTEXT("ActivateInlineConstantPin", "Activate Inline Constant"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, PinLabel, bIsActive] { OnUserSetPinDefaultValueActivated(PinLabel, !bIsActive); }), FCanExecuteAction::CreateLambda([this, Pin = Context->Pin] { return IsPinDefaultValueEnabled(Pin->PinName) && !Pin->HasAnyConnections(); })))
416       Объявляет — const UEnum* EnumPtr = StaticEnum<EPCGMetadataTypes>();
417       Цикл — for (int32 I = 0; I < EnumPtr->NumEnums() - 1; ++I)
419         Если (!EnumPtr->GetMetaData(TEXT("Hidden"), I).IsEmpty())
421           Переходит к следующей итерации — continue;
424         Объявляет — EPCGMetadataTypes DataType = static_cast<EPCGMetadataTypes>(EnumPtr->GetValueByIndex(I));
425         Если (bIsActive && CanConvertToDefaultValueMetadataType(PinLabel, DataType))
427           Объявляет — const FName EntryName = FName(FString(TEXT("ConvertPinType")) + EnumPtr->GetAuthoredNameStringByIndex(I));
428           Вызывает Section.AddMenuEntry(EntryName, FText::Format(ConvertToFormat, EnumPtr->GetDisplayNameTextByIndex(I)), LOCTEXT("ConvertPinTypeTooltip", "Convert this pin's inline constant to a different type."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, PinLabel, DataType] { ConvertPinDefaultValueMetadataType(PinLabel, DataType); }), FCanExecuteAction::CreateLambda([this, Pin = Context->Pin] { return IsPinDefaultValueEnabled(Pin->PinName) && !Pin->HasAnyConnections(); })))
438       Вызывает Section.AddMenuEntry( TEXT("ResetInlineConstantPin"), LOCTEXT("ResetInlineConstantPinLabel", "Reset Inline Constant Value"), LOCTEXT("ResetInlineConstantPinTooltip", "Reset the inline constant to its default value."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, Pin = Context->Pin] { OnUserResetPinDefaultValue(Pin->PinName, const_cast<UEdGraphPin*>(Pin)); }), FCanExecuteAction::CreateLambda([this, Pin = Context->Pin] { return CanResetPinDefaultValue(Pin->PinName) && !Pin->HasAnyConnections(); })))
455 Объявляет — FToolMenuSection& Section = Menu->AddSection("EdGraphSchemaNodeActions", LOCTEXT("NodeActionsHeader", "Node Actions"));
457 Объявляет — const UPCGSettings* Settings = PCGNode->GetSettings();
460 Если (PCGNode && Settings)
462   Если (Settings->IsA<UPCGNamedRerouteDeclarationSettings>())
464     Вызывает Section.AddMenuEntry(FPCGEditorCommands::Get().SelectNamedRerouteUsages)
466   Иначе
466     Если (Settings->IsA<UPCGNamedRerouteUsageSettings>())
468       Вызывает Section.AddMenuEntry(FPCGEditorCommands::Get().SelectNamedRerouteDeclaration)
472   Объявляет — TArray<FPCGPreconfiguredInfo> ConversionInfo = Settings->GetConversionInfo();
473   Если (!ConversionInfo.IsEmpty())
475     Объявляет — const int32 NumConversions = ConversionInfo.Num();
477     Объявляет — auto AddEntries = [this, &Section, ConversionInfo = MoveTemp(ConversionInfo)](UToolMenu* AlignmentMenu) { FToolMenuSection& SubSection = (ConversionInfo.Num() > 1) ? AlignmentMenu->AddSection("EdGraphSchemaConversion", ConversionHeaderLabel) : Section; for (const FPCGPreconfiguredInfo& Conversion : ConversionInfo) { const FText Label = (ConversionInfo.Num() > 1) ? Conversion.Label : FText::Format(ConvertToFormat, Conversion.Label); const FText Tooltip = Conversion.Tooltip; FUIAction Action(FExecuteAction::CreateLambda([this, Conversion = std::move(Conversion)] { const_cast<UPCGEditorGraphNodeBase*>(this)->OnConvertNode(Conversion); })); // TODO: UX feedback (read-only or greyed out font, etc) if the conversion can't happen. SubSection.AddMenuEntry(FName(Label.ToString()), Label, std::move(Tooltip), FSlateIcon(), std::move(Action)); } };
491     Если (NumConversions == 1)
493       Вызывает AddEntries(Menu)
495     Иначе
497       Вызывает Section.AddSubMenu(NodeConversionActionName, NodeConversionActionLabel, NodeConversionActionTooltip, FNewToolMenuDelegate::CreateLambda(AddEntries))
503 Вызывает Section.AddMenuEntry(FPCGEditorCommands::Get().ToggleEnabled, LOCTEXT("ToggleEnabledLabel", "Enable"))
504 Вызывает Section.AddMenuEntry(FPCGEditorCommands::Get().RenameNode, LOCTEXT("RenameNode", "Rename"))
505 Вызывает Section.AddMenuEntry(FPCGEditorCommands::Get().ToggleDebug, LOCTEXT("ToggleDebugLabel", "Debug"))
506 Вызывает Section.AddMenuEntry(FPCGEditorCommands::Get().DebugOnlySelected)
507 Вызывает Section.AddMenuEntry(FPCGEditorCommands::Get().DisableDebugOnAllNodes)
508 Вызывает Section.AddMenuEntry(FPCGEditorCommands::Get().ToggleInspect, LOCTEXT("ToggleinspectionLabel", "Inspect"))
509 Вызывает Section.AddMenuEntry(FPCGEditorCommands::Get().EditInViewport)
510 Вызывает Section.AddMenuEntry(FPCGEditorCommands::Get().MarkForViewportEditing, LOCTEXT("MarkForViewportEditingLabel", "Mark for Edit"))
511 Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().BreakNodeLinks)
512 Вызывает Section.AddMenuEntry(FPCGEditorCommands::Get().ExportNodes, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "ClassIcon.PCGSettings"))
514 Объявляет — auto CollapseEntries = [this](UToolMenu* CollapseMenu) { FToolMenuSection& CollapseSubSection = CollapseMenu->AddSection(TEXT("CollapseSection")); CollapseSubSection.AddMenuEntry(FPCGEditorCommands::Get().CollapseNodes); CollapseSubSection.AddMenuEntry(FPCGEditorCommands::Get().CollapseNodesToEmbeddedSubgraph); };
521 Вызывает Section.AddSubMenu(TEXT("CollapseSubMenu"), LOCTEXT("CollapseSubMenuLabel", "Collapse Nodes"), FText(), FNewToolMenuDelegate::CreateLambda(CollapseEntries))
523 Вызывает Section.AddMenuEntry(FPCGEditorCommands::Get().ConvertToStandaloneNodes)
524 Вызывает Section.AddMenuEntry(FPCGEditorCommands::Get().JumpToSource)
528 Если (GetDefault<UPCGEditorSettings>()->bShowNodeOrganizationalActionsRightClickContextMenu)
530   Объявляет — FToolMenuSection& Section = Menu->AddSection("EdGraphSchemaOrganization", OrganizationHeaderLabel);
531   Вызывает Section.AddMenuEntry( "PCGNode_SetColor", LOCTEXT("PCGNode_SetColor", "Set Node Color"), LOCTEXT("PCGNode_SetColorTooltip", "Sets a specific color on the given node. Note that white maps to the default value"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ColorPicker.Mode"), FUIAction(FExecuteAction::CreateUObject(const_cast<UPCGEditorGraphNodeBase*>(this), &UPCGEditorGraphNodeBase::OnPickColor), FCanExecuteAction::CreateUObject(const_cast<UPCGEditorGraphNodeBase*>(this), &UPCGEditorGraphNodeBase::CanPickColor)))
539   Вызывает Section.AddSubMenu("Alignment", LOCTEXT("AlignmentHeader", "Alignment"), FText(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* AlignmentMenu) { { FToolMenuSection& SubSection = AlignmentMenu->AddSection("EdGraphSchemaAlignment", LOCTEXT("AlignHeader", "Align")); SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesTop); SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesMiddle); SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesBottom); SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesLeft); SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesCenter); SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesRight); SubSection.AddMenuEntry(FGraphEditorCommands::Get().StraightenConnections); } { FToolMenuSection& SubSection = AlignmentMenu->AddSection("EdGraphSchemaDistribution", LOCTEXT("DistributionHeader", "Distribution")); SubSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesHorizontally); SubSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesVertically); } }))
561 Если (GetDefault<UPCGEditorSettings>()->bShowNodeDeterminismActionsRightClickContext)
563   Объявляет — FToolMenuSection& Section = Menu->AddSection("EdGraphSchemaDeterminism", DeterminismHeaderLabel);
564   Вызывает Section.AddMenuEntry(FPCGEditorCommands::Get().RunDeterminismNodeTest, LOCTEXT("Determinism_RunTest", "Validate Determinism on Selection"), LOCTEXT("Determinism_RunTestToolTip", "Run a test to validate the selected nodes for determinism."))
571 Объявляет — FToolMenuSection& Section = Menu->AddSection("EdGraphSchemaCommentGroup", LOCTEXT("CommentGroupHeader", "Comment Group"));
572 Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().CreateComment, LOCTEXT("MultiCommentDesc", "Create Comment from Selection"), LOCTEXT("CommentToolTip", "Create a resizable comment box around selection."))
```

<a id="sym-584222"></a>

## UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60202

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 379 · function

```
UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60202
```

Лямбда AST · строки 379–381

```
378 Захват лямбды — [Pin = Context->Pin, PinDirection, this]
380 Вызывает const_cast<UPCGEditorGraphNodeBase*>(this)->OnUserRemoveDynamicPin(const_cast<UEdGraphPin*>(Pin), PinDirection)
```

<a id="sym-584223"></a>

## UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60302

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 383 · function

```
UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60302
```

Лямбда AST · строки 383–385

```
382 Захват лямбды — [Pin = Context->Pin, PinDirection, this]
384 Возвращает this->CanUserRemoveDynamicPin(const_cast<UEdGraphPin*>(Pin), PinDirection)
```

<a id="sym-584224"></a>

## UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60402

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 395 · function

```
UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60402
```

Лямбда AST · строки 395–397

```
394 Захват лямбды — [Pin = Context->Pin, this]
396 Вызывает OnRequestPinRenameDelegate.ExecuteIfBound(const_cast<UEdGraphPin*>(Pin))
```

<a id="sym-584225"></a>

## UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60502

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 413 · function

```
UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60502
```

Лямбда AST · строки 413–413

```
413 Захват лямбды — [this, PinLabel, bIsActive]
413 Вызывает OnUserSetPinDefaultValueActivated(PinLabel, !bIsActive)
```

<a id="sym-584226"></a>

## UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60602

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 414 · function

```
UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60602
```

Лямбда AST · строки 414–414

```
414 Захват лямбды — [this, Pin = Context->Pin]
414 Возвращает IsPinDefaultValueEnabled(Pin->PinName) && !Pin->HasAnyConnections()
```

<a id="sym-584227"></a>

## UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60702

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 433 · function

```
UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60702
```

Лямбда AST · строки 433–433

```
433 Захват лямбды — [this, PinLabel, DataType]
433 Вызывает ConvertPinDefaultValueMetadataType(PinLabel, DataType)
```

<a id="sym-584228"></a>

## UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60802

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 434 · function

```
UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60802
```

Лямбда AST · строки 434–434

```
434 Захват лямбды — [this, Pin = Context->Pin]
434 Возвращает IsPinDefaultValueEnabled(Pin->PinName) && !Pin->HasAnyConnections()
```

<a id="sym-584229"></a>

## UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60902

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 445 · function

```
UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60902
```

Лямбда AST · строки 445–447

```
444 Захват лямбды — [this, Pin = Context->Pin]
446 Вызывает OnUserResetPinDefaultValue(Pin->PinName, const_cast<UEdGraphPin*>(Pin))
```

<a id="sym-584230"></a>

## UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60a02

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 448 · function

```
UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60a02
```

Лямбда AST · строки 448–448

```
448 Захват лямбды — [this, Pin = Context->Pin]
448 Возвращает CanResetPinDefaultValue(Pin->PinName) && !Pin->HasAnyConnections()
```

<a id="sym-584231"></a>

## UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60b02

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 478 · function

```
UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60b02(UToolMenu* AlignmentMenu)
```

Лямбда AST · строки 478–489

```
477 Захват лямбды — [this, &Section, ConversionInfo = MoveTemp(ConversionInfo)]
479 Объявляет — FToolMenuSection& SubSection = (ConversionInfo.Num() > 1) ? AlignmentMenu->AddSection("EdGraphSchemaConversion", ConversionHeaderLabel) : Section;
481 Перебор — for (const FPCGPreconfiguredInfo& Conversion : ConversionInfo)
483   Объявляет — const FText Label = (ConversionInfo.Num() > 1) ? Conversion.Label : FText::Format(ConvertToFormat, Conversion.Label);
484   Объявляет — const FText Tooltip = Conversion.Tooltip;
485   Объявляет — FUIAction Action(FExecuteAction::CreateLambda([this, Conversion = std::move(Conversion)] { const_cast<UPCGEditorGraphNodeBase*>(this)->OnConvertNode(Conversion); }));
487   Вызывает SubSection.AddMenuEntry(FName(Label.ToString()), Label, std::move(Tooltip), FSlateIcon(), std::move(Action))
```

<a id="sym-584232"></a>

## UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60b02::__anon20f4c3c60c02

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 485 · function

```
UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60b02::__anon20f4c3c60c02
```

Лямбда AST · строки 485–485

```
485 Захват лямбды — [this, Conversion = std::move(Conversion)]
485 Вызывает const_cast<UPCGEditorGraphNodeBase*>(this)->OnConvertNode(Conversion)
```

<a id="sym-584233"></a>

## UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60d02

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 515 · function

```
UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60d02(UToolMenu* CollapseMenu)
```

Лямбда AST · строки 515–519

```
514 Захват лямбды — [this]
516 Объявляет — FToolMenuSection& CollapseSubSection = CollapseMenu->AddSection(TEXT("CollapseSection"));
517 Вызывает CollapseSubSection.AddMenuEntry(FPCGEditorCommands::Get().CollapseNodes)
518 Вызывает CollapseSubSection.AddMenuEntry(FPCGEditorCommands::Get().CollapseNodesToEmbeddedSubgraph)
```

<a id="sym-584234"></a>

## UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60e02

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 540 · function

```
UPCGEditorGraphNodeBase::GetNodeContextMenuActions::__anon20f4c3c60e02(UToolMenu* AlignmentMenu)
```

Лямбда AST · строки 540–557

```
539 Захват лямбды — []
542 Объявляет — FToolMenuSection& SubSection = AlignmentMenu->AddSection("EdGraphSchemaAlignment", LOCTEXT("AlignHeader", "Align"));
543 Вызывает SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesTop)
544 Вызывает SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesMiddle)
545 Вызывает SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesBottom)
546 Вызывает SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesLeft)
547 Вызывает SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesCenter)
548 Вызывает SubSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesRight)
549 Вызывает SubSection.AddMenuEntry(FGraphEditorCommands::Get().StraightenConnections)
553 Объявляет — FToolMenuSection& SubSection = AlignmentMenu->AddSection("EdGraphSchemaDistribution", LOCTEXT("DistributionHeader", "Distribution"));
554 Вызывает SubSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesHorizontally)
555 Вызывает SubSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesVertically)
```

<a id="sym-584235"></a>

## UPCGEditorGraphNodeBase::AutowireNewNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 578 · function

```
void UPCGEditorGraphNodeBase::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 578–609

```
580 Если (PCGNode == nullptr || FromPin == nullptr)
582   Завершает вызов без значения
585 Объявляет — const bool bFromPinIsInput = FromPin->Direction == EEdGraphPinDirection::EGPD_Input;
586 Объявляет — const TArray<TObjectPtr<UPCGPin>>& OtherPinsList = bFromPinIsInput ? PCGNode->GetOutputPins() : PCGNode->GetInputPins();
589 Перебор — for (const TObjectPtr<UPCGPin>& OtherPin : OtherPinsList)
591   Вызывает check(OtherPin)
594   Если (OtherPin->Properties.IsAdvancedPin() || OtherPin->Properties.IsDatalessPin())
596     Переходит к следующей итерации — continue;
599   Объявляет — const FName& OtherPinName = OtherPin->Properties.Label;
600   Объявляет — UEdGraphPin* ToPin = FindPinChecked(OtherPinName, bFromPinIsInput ? EEdGraphPinDirection::EGPD_Output : EEdGraphPinDirection::EGPD_Input);
601   Если (ToPin && GetSchema()->TryCreateConnection(FromPin, ToPin))
604     Выходит из ближайшего цикла или switch — break;
608 Вызывает NodeConnectionListChanged()
```

<a id="sym-584236"></a>

## UPCGEditorGraphNodeBase::PrepareForCopying

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 611 · function

```
void UPCGEditorGraphNodeBase::PrepareForCopying()
```

AST · строки 611–618

```
613 Если (PCGNode)
616   Вызывает PCGNode->Rename(nullptr, this, REN_DontCreateRedirectors | REN_DoNotDirty)
```

<a id="sym-584237"></a>

## UPCGEditorGraphNodeBase::CanCreateUnderSpecifiedSchema

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 620 · function

```
bool UPCGEditorGraphNodeBase::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

AST · строки 620–623

```
622 Возвращает Schema->IsA(UPCGEditorGraphSchema::StaticClass())
```

<a id="sym-584238"></a>

## UPCGEditorGraphNodeBase::PostCopy

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 625 · function

```
void UPCGEditorGraphNodeBase::PostCopy()
```

AST · строки 625–634

```
627 Если (PCGNode)
629   Объявляет — UPCGEditorGraph* PCGEditorGraph = CastChecked<UPCGEditorGraph>(GetGraph());
630   Объявляет — UPCGGraph* PCGGraph = PCGEditorGraph->GetPCGGraph();
631   Вызывает check(PCGGraph)
632   Вызывает PCGNode->Rename(nullptr, PCGGraph, REN_DontCreateRedirectors | REN_DoNotDirty)
```

<a id="sym-584239"></a>

## UPCGEditorGraphNodeBase::PostPasteNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 636 · function

```
void UPCGEditorGraphNodeBase::PostPasteNode()
```

Выполняет присваивание bDisableReconstructFromNode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 636–639

```
638 Записывает в bDisableReconstructFromNode значение true
```

<a id="sym-584240"></a>

## UPCGEditorGraphNodeBase::RebuildAfterPaste

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 641 · function

```
void UPCGEditorGraphNodeBase::RebuildAfterPaste()
```

AST · строки 641–662

```
643 Если (PCGNode)
645   Вызывает PCGNode->RebuildAfterPaste()
647   Вызывает RebuildEdgesFromPins()
649   Вызывает PCGNode->OnNodeChangedDelegate.AddUObject(this, &UPCGEditorGraphNodeBase::OnNodeChanged)
650   Записывает в PCGNode->PositionX значение NodePosX
651   Записывает в PCGNode->PositionY значение NodePosY
654   Если (const UPCGSettings* Settings = PCGNode->GetSettings())
656     Если (Settings->HasDynamicPins())
658       Вызывает PCGNode->OnNodeChangedDelegate.Broadcast(PCGNode, EPCGChangeType::Node)
```

<a id="sym-584241"></a>

## UPCGEditorGraphNodeBase::PostPaste

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 664 · function

```
void UPCGEditorGraphNodeBase::PostPaste()
```

Выполняет присваивание bDisableReconstructFromNode из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 664–667

```
666 Записывает в bDisableReconstructFromNode значение false
```

<a id="sym-584242"></a>

## UPCGEditorGraphNodeBase::SetInspected

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 669 · function

```
void UPCGEditorGraphNodeBase::SetInspected(bool bInIsInspecting)
```

AST · строки 669–738

```
671 Если (UPCGSettings* Settings = PCGNode ? PCGNode->GetSettings() : nullptr; ensure(Settings))
673   Объявляет — const bool bWasInspectingBefore = Settings->bIsInspecting;
675   Записывает в Settings->bIsInspecting значение bInIsInspecting
677   Если (!Settings->bEnabled)
679     Завершает вызов без значения
682   Объявляет — const bool bStartInspection = !bWasInspectingBefore && bInIsInspecting;
683   Объявляет — const bool bStopInspection = bWasInspectingBefore && !bInIsInspecting;
685   Если (IsInteractiveNode())
687     Если (bStartInspection && !Settings->IsNodeToolActive() && Settings->GetNodeToolStartBehaviour() == EPCGNodeToolStartBehavior::OnInspect)
689       Если (UPCGEditorGraph* const PCGEditorGraph = Cast<UPCGEditorGraph>(GetGraph()))
691         Если (const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorGraph->GetEditor().Pin())
693           Вызывает PCGEditor->OnNodeToolStarted(this)
697     Иначе
697       Если (bStopInspection && Settings->IsNodeToolActive())
699         Если (UPCGEditorGraph* const PCGEditorGraph = Cast<UPCGEditorGraph>(GetGraph()))
701           Если (const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorGraph->GetEditor().Pin())
703             Вызывает PCGEditor->OnNodeToolEnded(this)
713   Если (bStartInspection && Settings->ShouldExecuteOnGPU())
715     Объявляет — const UPCGEditorGraph* EditorGraph = CastChecked<UPCGEditorGraph>(GetGraph());
716     Объявляет — const FPCGEditor* Editor = EditorGraph ? EditorGraph->GetEditor().Pin().Get() : nullptr;
719     Если (IPCGGraphExecutionSource* Source = Editor ? Editor->GetPCGSourceBeingInspected() : nullptr)
721       Если (Source->GetExecutionState().IsManagedByRuntimeGenSystem())
723         Если (UPCGSubsystem* Subsystem = Cast<UPCGSubsystem>(Source->GetExecutionState().GetSubsystem()))
725           Вызывает Subsystem->RefreshRuntimeGenExecutionSource(Source, EPCGChangeType::Node)
728       Иначе
730         Объявляет — IPCGGraphExecutionState::FGenerateParams GenerateParams;
731         Записывает в GenerateParams.bEvenIfAlreadyGenerated значение true
733         Вызывает Source->GetExecutionState().Generate(GenerateParams)
```

<a id="sym-584243"></a>

## UPCGEditorGraphNodeBase::GetInspected

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 740 · function

```
bool UPCGEditorGraphNodeBase::GetInspected() const
```

AST · строки 740–744

```
742 Объявляет — const UPCGSettings* Settings = PCGNode ? PCGNode->GetSettings() : nullptr;
743 Возвращает ensure(Settings) && Settings->bIsInspecting
```

<a id="sym-584244"></a>

## UPCGEditorGraphNodeBase::EnableDeferredReconstruct

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 746 · function

```
void UPCGEditorGraphNodeBase::EnableDeferredReconstruct()
```

AST · строки 746–750

```
748 Вызывает ensure(DeferredReconstructCounter >= 0)
749 Операция — ++DeferredReconstructCounter
```

<a id="sym-584245"></a>

## UPCGEditorGraphNodeBase::DisableDeferredReconstruct

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 752 · function

```
void UPCGEditorGraphNodeBase::DisableDeferredReconstruct()
```

AST · строки 752–762

```
754 Вызывает ensure(DeferredReconstructCounter > 0)
755 Операция — --DeferredReconstructCounter
757 Если (DeferredReconstructCounter == 0 && bDeferredReconstruct)
759   Вызывает ReconstructNode()
760   Записывает в bDeferredReconstruct значение false
```

<a id="sym-584246"></a>

## UPCGEditorGraphNodeBase::RebuildEdgesFromPins

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 764 · function

```
void UPCGEditorGraphNodeBase::RebuildEdgesFromPins()
```

AST · строки 764–780

```
766 Вызывает check(PCGNode)
767 Вызывает check(bDisableReconstructFromNode)
769 Если (PCGNode->GetGraph())
771   Вызывает PCGNode->GetGraph()->DisableNotificationsForEditor()
774 Вызывает RebuildEdgesFromPins_Internal()
776 Если (PCGNode->GetGraph())
778   Вызывает PCGNode->GetGraph()->EnableNotificationsForEditor()
```

<a id="sym-584247"></a>

## UPCGEditorGraphNodeBase::RebuildEdgesFromPins_Internal

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 782 · function

```
void UPCGEditorGraphNodeBase::RebuildEdgesFromPins_Internal()
```

AST · строки 782–803

```
784 Вызывает check(PCGNode)
785 Вызывает check(bDisableReconstructFromNode)
787 Перебор — for (UEdGraphPin* Pin : Pins)
789   Если (Pin->Direction == EEdGraphPinDirection::EGPD_Output)
791     Перебор — for (UEdGraphPin* ConnectedPin : Pin->LinkedTo)
793       Объявляет — UEdGraphNode* ConnectedGraphNode = ConnectedPin->GetOwningNode();
794       Объявляет — UPCGEditorGraphNodeBase* ConnectedPCGGraphNode = CastChecked<UPCGEditorGraphNodeBase>(ConnectedGraphNode);
796       Если (UPCGNode* ConnectedPCGNode = ConnectedPCGGraphNode->GetPCGNode())
798         Вызывает PCGNode->AddEdgeTo(Pin->PinName, ConnectedPCGNode, ConnectedPin->PinName)
```

<a id="sym-584248"></a>

## UPCGEditorGraphNodeBase::OnNodeChanged

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 805 · function

```
void UPCGEditorGraphNodeBase::OnNodeChanged(UPCGNode * InNode,EPCGChangeType ChangeType)
```

AST · строки 805–837

```
807 Если (InNode == PCGNode)
812   Вызывает ClearPinColorCache()
814   Объявляет — bool bRequiresReconstructNode = false;
816   Если (!!(ChangeType & EPCGChangeType::Settings))
818     Если (const UPCGSettingsInterface* PCGSettingsInterface = InNode->GetSettingsInterface())
820       Объявляет — const ENodeEnabledState NewEnabledState = PCGSettingsInterface->bEnabled ? ENodeEnabledState::Enabled : ENodeEnabledState::Disabled;
821       Если (NewEnabledState != GetDesiredEnabledState())
823         Вызывает SetEnabledState(NewEnabledState)
824         Записывает в bRequiresReconstructNode значение true
829   Обновляет ChangeType операцией |= с UpdateErrorsAndWarnings()
831   Если (!!(ChangeType & (EPCGChangeType::Structural | EPCGChangeType::Node | EPCGChangeType::Edge | EPCGChangeType::Cosmetic)) || bRequiresReconstructNode)
834     Вызывает ReconstructNodeOnChange()
```

<a id="sym-584249"></a>

## UPCGEditorGraphNodeBase::UpdateErrorsAndWarnings

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 839 · function

```
EPCGChangeType UPCGEditorGraphNodeBase::UpdateErrorsAndWarnings()
```

AST · строки 839–898

```
841 Объявляет — IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get();
842 Если (!PCGNode || !PCGEditorModule)
844   Возвращает EPCGChangeType::None
847 Объявляет — const FPCGStack* InspectedStack = nullptr;
849 Объявляет — const UPCGEditorGraph* EditorGraph = CastChecked<UPCGEditorGraph>(GetGraph());
850 Объявляет — const FPCGEditor* Editor = (EditorGraph && EditorGraph->GetEditor().IsValid()) ? EditorGraph->GetEditor().Pin().Get() : nullptr;
851 Записывает в InspectedStack значение Editor ? Editor->GetStackBeingInspected() : nullptr
854 Объявляет — const bool bOldHasCompilerMessage = bHasCompilerMessage;
855 Объявляет — const int32 OldErrorType = ErrorType;
856 Объявляет — const FString OldErrorMsg = ErrorMsg;
858 Если (InspectedStack)
861   Объявляет — FPCGStack StackWithNode = *InspectedStack;
862   Вызывает StackWithNode.PushFrame(PCGNode)
863   Записывает в bHasCompilerMessage значение PCGEditorModule->GetNodeVisualLogs().HasLogs(StackWithNode)
865   Если (bHasCompilerMessage)
867     Записывает в ErrorMsg значение PCGEditorModule->GetNodeVisualLogs().GetLogsSummaryText(StackWithNode).ToString()
869     Объявляет — const bool bHasErrors = PCGEditorModule->GetNodeVisualLogs().HasLogsOfVerbosity(StackWithNode, ELogVerbosity::Error);
870     Записывает в ErrorType значение bHasErrors ? EMessageSeverity::Error : EMessageSeverity::Warning
872   Иначе
874     Вызывает ErrorMsg.Empty()
875     Записывает в ErrorType значение 0
878 Иначе
881   Объявляет — ELogVerbosity::Type MinimumVerbosity;
882   Записывает в ErrorMsg значение PCGEditorModule->GetNodeVisualLogs().GetLogsSummaryText(PCGNode.Get(), MinimumVerbosity).ToString()
884   Записывает в bHasCompilerMessage значение !ErrorMsg.IsEmpty()
886   Если (bHasCompilerMessage)
888     Записывает в ErrorType значение MinimumVerbosity < ELogVerbosity::Warning ? EMessageSeverity::Error : EMessageSeverity::Warning
890   Иначе
892     Записывает в ErrorType значение 0
896 Объявляет — const bool bStateChanged = (bHasCompilerMessage != bOldHasCompilerMessage) || (ErrorType != OldErrorType) || (ErrorMsg != OldErrorMsg);
897 Возвращает bStateChanged ? EPCGChangeType::Cosmetic : EPCGChangeType::None
```

<a id="sym-584250"></a>

## UPCGEditorGraphNodeBase::UpdateStructuralVisualization

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 900 · function

```
EPCGChangeType UPCGEditorGraphNodeBase::UpdateStructuralVisualization(const IPCGGraphExecutionSource * InSourceBeingDebugged,const FPCGStack * InStackBeingInspected,bool bNewlyPlaced)
```

AST · строки 900–1011

```
902 Объявляет — const UPCGGraph* Graph = PCGNode ? PCGNode->GetGraph() : nullptr;
903 Если (!Graph)
905   Возвращает EPCGChangeType::None
908 Объявляет — const bool bInspecting = InSourceBeingDebugged && InStackBeingInspected && !InStackBeingInspected->GetStackFrames().IsEmpty();
910 Объявляет — EPCGChangeType ChangeType = EPCGChangeType::None;
912 Объявляет — const uint64 NewInactiveMask = bInspecting ? InSourceBeingDebugged->GetExecutionState().GetInspection().GetNodeInactivePinMask(PCGNode, *InStackBeingInspected) : 0;
913 Если (NewInactiveMask != InactiveOutputPinMask)
915   Записывает в InactiveOutputPinMask значение NewInactiveMask
916   Обновляет ChangeType операцией |= с EPCGChangeType::Cosmetic
920 Объявляет — const UPCGGraph* TopGraph = bInspecting ? InStackBeingInspected->GetRootGraph() : Graph;
921 Объявляет — const bool HiGenEnabled = TopGraph && TopGraph->IsHierarchicalGenerationEnabled();
924 Объявляет — uint32 InspectingGridSize = PCGHiGenGrid::UninitializedGridSize();
925 Если (TopGraph && TopGraph->IsHierarchicalGenerationEnabled() && InSourceBeingDebugged && (InSourceBeingDebugged->GetExecutionState().IsPartitioned() || InSourceBeingDebugged->GetExecutionState().IsLocalSource()))
927   Записывает в InspectingGridSize значение InSourceBeingDebugged->GetExecutionState().GetGenerationGridSize()
930 Если (InspectedGridSize != InspectingGridSize)
932   Записывает в InspectedGridSize значение InspectingGridSize
933   Обновляет ChangeType операцией |= с EPCGChangeType::Cosmetic
936 Объявляет — bool bShouldDisplayAsDisabled = false;
940 Если (PCGNode && Cast<UPCGHiGenGridSizeSettings>(PCGNode->GetSettings()))
943   Записывает в bShouldDisplayAsDisabled значение (Graph != TopGraph) || !TopGraph->IsHierarchicalGenerationEnabled()
946   Если (!bShouldDisplayAsDisabled && InSourceBeingDebugged)
948     Записывает в bShouldDisplayAsDisabled значение !InSourceBeingDebugged->GetExecutionState().IsPartitioned() && !InSourceBeingDebugged->GetExecutionState().IsLocalSource()
953 Объявляет — bool bIsCulled = !bNewlyPlaced && !PCGEditorGraphNodeBase::ShouldDisplayAsActive(this, InSourceBeingDebugged, InStackBeingInspected);
955 Объявляет — uint32 ThisGridSize = PCGHiGenGrid::UninitializedGridSize();
959 Если (HiGenEnabled && InspectingGridSize != PCGHiGenGrid::UninitializedGridSize())
961   Если (InStackBeingInspected && InStackBeingInspected->IsCurrentFrameInRootGraph())
963     Объявляет — const uint32 DefaultGridSize = TopGraph->GetDefaultGridSize();
964     Объявляет — const uint32 NodeGridSize = Graph->GetNodeGenerationGridSize(PCGNode, DefaultGridSize);
966     Если (NodeGridSize < InspectingGridSize)
969       Обновляет bShouldDisplayAsDisabled операцией |= с NodeGridSize < InspectingGridSize
972       Записывает в bIsCulled значение false
974     Иначе
974       Если (NodeGridSize > InspectingGridSize)
977         Записывает в bIsCulled значение false
980     Записывает в ThisGridSize значение NodeGridSize
982   Иначе
986     Записывает в ThisGridSize значение InspectingGridSize
990 Если (GenerationGridSize != ThisGridSize)
993   Обновляет ChangeType операцией |= с EPCGChangeType::Cosmetic
994   Записывает в GenerationGridSize значение ThisGridSize
997 Вызывает SetIsCulledFromExecution(bIsCulled)
999 Если (bIsCulled)
1001   Записывает в bShouldDisplayAsDisabled значение true
1004 Если (IsDisplayAsDisabledForced() != bShouldDisplayAsDisabled)
1006   Вызывает SetForceDisplayAsDisabled(bShouldDisplayAsDisabled)
1007   Обновляет ChangeType операцией |= с EPCGChangeType::Cosmetic
1010 Возвращает ChangeType
```

<a id="sym-584251"></a>

## UPCGEditorGraphNodeBase::UpdateGPUVisualization

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1013 · function

```
EPCGChangeType UPCGEditorGraphNodeBase::UpdateGPUVisualization(const IPCGGraphExecutionSource * InSourceBeingDebugged,const FPCGStack * InStackBeingInspected)
```

AST · строки 1013–1038

```
1015 Объявляет — EPCGChangeType ChangeType = EPCGChangeType::None;
1017 Объявляет — const UPCGNode* Node = GetPCGNode();
1019 Объявляет — const bool bTriggeredUpload = InSourceBeingDebugged && InStackBeingInspected && Node && InSourceBeingDebugged->GetExecutionState().GetInspection().DidNodeTriggerCPUToGPUUpload(Node, *InStackBeingInspected);
1022 Если (bTriggeredUpload != GetTriggeredGPUUpload())
1024   Вызывает SetTriggeredGPUUpload(bTriggeredUpload)
1025   Обновляет ChangeType операцией |= с EPCGChangeType::Cosmetic
1028 Объявляет — const bool bTriggeredReadback = InSourceBeingDebugged && InStackBeingInspected && Node && InSourceBeingDebugged->GetExecutionState().GetInspection().DidNodeTriggerGPUToCPUReadback(Node, *InStackBeingInspected);
1031 Если (bTriggeredReadback != GetTriggeredGPUReadback())
1033   Вызывает SetTriggeredGPUReadback(bTriggeredReadback)
1034   Обновляет ChangeType операцией |= с EPCGChangeType::Cosmetic
1037 Возвращает ChangeType
```

<a id="sym-584252"></a>

## UPCGEditorGraphNodeBase::UpdateOverrideVisualization

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1040 · function

```
EPCGChangeType UPCGEditorGraphNodeBase::UpdateOverrideVisualization(const IPCGGraphExecutionSource * InSourceBeingDebugged,const FPCGStack * InStackBeingInspected)
```

AST · строки 1040–1073

```
1042 Объявляет — EPCGChangeType ChangeType = EPCGChangeType::None;
1044 Объявляет — const UPCGNode* Node = GetPCGNode();
1046 Объявляет — const bool bOverridesApplied = Node && InStackBeingInspected && InSourceBeingDebugged && InSourceBeingDebugged->GetExecutionState().GetInspection().NodeAppliedDataOverrides(Node, *InStackBeingInspected);
1051 Если (bOverridesApplied != GetAppliedDataOverrides())
1053   Вызывает SetAppliedDataOverrides(bOverridesApplied)
1054   Обновляет ChangeType операцией |= с EPCGChangeType::Cosmetic
1057 Объявляет — const bool bHasOverrides = PCGEditorGraphNodeBase::NodeHasDataOverrides(Node, InSourceBeingDebugged);
1058 Объявляет — const bool bHasOrphaned = bHasOverrides && PCGEditorGraphNodeBase::NodeHasOrphanedDeltas(Node, InSourceBeingDebugged);
1060 Если (bHasOverrides != GetHasDefinedOverrides())
1062   Вызывает SetHasDefinedOverrides(bHasOverrides)
1063   Обновляет ChangeType операцией |= с EPCGChangeType::Cosmetic
1066 Если (bHasOrphaned != GetHasOrphanedOverrides())
1068   Вызывает SetHasOrphanedOverrides(bHasOrphaned)
1069   Обновляет ChangeType операцией |= с EPCGChangeType::Cosmetic
1072 Возвращает ChangeType
```

<a id="sym-584253"></a>

## UPCGEditorGraphNodeBase::CanUserAddRemoveDynamicPins

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1075 · function

```
bool UPCGEditorGraphNodeBase::CanUserAddRemoveDynamicPins(EPCGPinDirection Direction) const
```

AST · строки 1075–1095

```
1077 Объявляет — const UPCGSettings* Settings = PCGNode ? PCGNode->GetSettings() : nullptr;
1078 Если (!Settings)
1080   Возвращает false
1084 Если (Direction == EPCGPinDirection::Input && Settings->IsA<UPCGSettingsWithDynamicInputs>())
1086   Возвращает true
1089 Если (const IPCGDynamicPinsProvider* Interface = GetDynamicPinsInterface())
1091   Возвращает Interface->CanUserAddDynamicPins(Direction)
1094 Возвращает false
```

<a id="sym-584254"></a>

## UPCGEditorGraphNodeBase::IsInteractiveNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1097 · function

```
bool UPCGEditorGraphNodeBase::IsInteractiveNode() const
```

AST · строки 1097–1101

```
1099 Объявляет — const UPCGSettings* PCGSettings = GetSettings();
1100 Возвращает PCGSettings && FPCGAssetEditorToolRegistry::Get().FindToolForSettings(PCGSettings->GetClass()) != nullptr
```

<a id="sym-584255"></a>

## UPCGEditorGraphNodeBase::IsSettingsDefaultValuesEnabled

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1103 · function

```
bool UPCGEditorGraphNodeBase::IsSettingsDefaultValuesEnabled() const
```

AST · строки 1103–1107

```
1105 Объявляет — const IPCGSettingsDefaultValueProvider* DefaultValueInterface = GetDefaultValueInterface();
1106 Возвращает DefaultValueInterface && DefaultValueInterface->DefaultValuesAreEnabled()
```

<a id="sym-584256"></a>

## UPCGEditorGraphNodeBase::IsPinDefaultValueEnabled

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1109 · function

```
bool UPCGEditorGraphNodeBase::IsPinDefaultValueEnabled(const FName PinLabel) const
```

AST · строки 1109–1113

```
1111 Объявляет — const IPCGSettingsDefaultValueProvider* DefaultValueInterface = GetDefaultValueInterface();
1112 Возвращает DefaultValueInterface && DefaultValueInterface->IsPinDefaultValueEnabled(PinLabel)
```

<a id="sym-584257"></a>

## UPCGEditorGraphNodeBase::IsPinDefaultValueActivated

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1115 · function

```
bool UPCGEditorGraphNodeBase::IsPinDefaultValueActivated(const FName PinLabel) const
```

AST · строки 1115–1119

```
1117 Объявляет — const IPCGSettingsDefaultValueProvider* DefaultValueInterface = GetDefaultValueInterface();
1118 Возвращает DefaultValueInterface && DefaultValueInterface->IsPinDefaultValueActivated(PinLabel)
```

<a id="sym-584258"></a>

## UPCGEditorGraphNodeBase::OnUserSetPinDefaultValueActivated

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1121 · function

```
void UPCGEditorGraphNodeBase::OnUserSetPinDefaultValueActivated(const FName PinLabel,const bool bIsActivated) const
```

AST · строки 1121–1132

```
1123 Объявляет — UPCGSettings* Settings = PCGNode ? PCGNode->GetSettings() : nullptr;
1124 Если (IPCGSettingsDefaultValueProvider* DefaultValueInterface = GetDefaultValueInterface())
1126   Объявляет — FText TransactionDescription = bIsActivated ? LOCTEXT("PCGEditorSetPinInlineConstantDeactivated", "Deactivate Pin Inline Constant") : LOCTEXT("PCGEditorSetPinInlineConstantActivated", "Activate Pin Inline Constant");
1129   Объявляет — FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, std::move(TransactionDescription), Settings);
1130   Вызывает DefaultValueInterface->SetPinDefaultValueIsActivated(PinLabel, bIsActivated)
```

<a id="sym-584259"></a>

## UPCGEditorGraphNodeBase::ConvertPinDefaultValueMetadataType

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1134 · function

```
void UPCGEditorGraphNodeBase::ConvertPinDefaultValueMetadataType(const FName PinLabel,const EPCGMetadataTypes DataType) const
```

AST · строки 1134–1142

```
1136 Объявляет — UPCGSettings* Settings = PCGNode ? PCGNode->GetSettings() : nullptr;
1137 Если (IPCGSettingsDefaultValueProvider* Interface = GetDefaultValueInterface())
1139   Объявляет — FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorConvertPinInlineConstantMetadataType", "Convert Pin Inline Constant Type"), Settings);
1140   Вызывает Interface->ConvertPinDefaultValueMetadataType(PinLabel, DataType)
```

<a id="sym-584260"></a>

## UPCGEditorGraphNodeBase::CanConvertToDefaultValueMetadataType

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1144 · function

```
bool UPCGEditorGraphNodeBase::CanConvertToDefaultValueMetadataType(const FName PinLabel,const EPCGMetadataTypes DataType) const
```

AST · строки 1144–1154

```
1147 Если (!PCGMetadataHelpers::MetadataTypeSupportsDefaultValues(DataType) || DataType == GetPinDefaultValueType(PinLabel))
1149   Возвращает false
1152 Объявляет — const IPCGSettingsDefaultValueProvider* Interface = GetDefaultValueInterface();
1153 Возвращает Interface && Interface->IsPinDefaultValueMetadataTypeValid(PinLabel, DataType)
```

<a id="sym-584261"></a>

## UPCGEditorGraphNodeBase::OnUserResetPinDefaultValue

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1156 · function

```
void UPCGEditorGraphNodeBase::OnUserResetPinDefaultValue(const FName PinLabel,UEdGraphPin * OutPin) const
```

AST · строки 1156–1171

```
1158 Если (IPCGSettingsDefaultValueProvider* Interface = GetDefaultValueInterface())
1160   Объявляет — FScopedTransaction Transaction( *FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorResetInlineConstantDefaultValue", "Reset Pin Inline Constant to Default Value"), OutPin ? OutPin->GetOwningNode() : nullptr);
1164   Вызывает Interface->ResetDefaultValue(PinLabel)
1165   Если (OutPin)
1167     Вызывает OutPin->Modify()
1168     Записывает в OutPin->DefaultValue значение Interface->GetPinDefaultValueAsString(PinLabel)
```

<a id="sym-584262"></a>

## UPCGEditorGraphNodeBase::CanResetPinDefaultValue

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1173 · function

```
bool UPCGEditorGraphNodeBase::CanResetPinDefaultValue(const FName PinLabel) const
```

AST · строки 1173–1177

```
1175 Объявляет — const IPCGSettingsDefaultValueProvider* Interface = GetDefaultValueInterface();
1176 Возвращает Interface && Interface->DefaultValuesAreEnabled() && Interface->IsPinDefaultValueActivated(PinLabel)
```

<a id="sym-584263"></a>

## UPCGEditorGraphNodeBase::GetPinDefaultValueType

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1179 · function

```
EPCGMetadataTypes UPCGEditorGraphNodeBase::GetPinDefaultValueType(const FName PinLabel) const
```

AST · строки 1179–1183

```
1181 Объявляет — const IPCGSettingsDefaultValueProvider* Interface = GetDefaultValueInterface();
1182 Возвращает Interface ? Interface->GetPinDefaultValueType(PinLabel) : EPCGMetadataTypes::Unknown
```

<a id="sym-584264"></a>

## UPCGEditorGraphNodeBase::HasFlippedTitleLines

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1185 · function

```
bool UPCGEditorGraphNodeBase::HasFlippedTitleLines() const
```

AST · строки 1185–1188

```
1187 Возвращает PCGNode ? PCGNode->HasFlippedTitleLines() : false
```

<a id="sym-584265"></a>

## UPCGEditorGraphNodeBase::GetAuthoredTitleLine

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1190 · function

```
FText UPCGEditorGraphNodeBase::GetAuthoredTitleLine() const
```

AST · строки 1190–1193

```
1192 Возвращает PCGNode ? PCGNode->GetAuthoredTitleLine() : FText()
```

<a id="sym-584266"></a>

## UPCGEditorGraphNodeBase::GetGeneratedTitleLine

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1195 · function

```
FText UPCGEditorGraphNodeBase::GetGeneratedTitleLine() const
```

AST · строки 1195–1198

```
1197 Возвращает PCGNode ? PCGNode->GetGeneratedTitleLine() : FText()
```

<a id="sym-584267"></a>

## UPCGEditorGraphNodeBase::IsOutputPinActive

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1200 · function

```
bool UPCGEditorGraphNodeBase::IsOutputPinActive(const UEdGraphPin * InOutputPin) const
```

AST · строки 1200–1230

```
1202 Объявляет — bool bPinActive = true;
1204 Если (InactiveOutputPinMask != 0)
1206   Объявляет — bool bFoundPin = false;
1207   Объявляет — int OutputPinIndex = 0;
1209   Перебор — for (const UEdGraphPin* NodePin : Pins)
1211     Если (NodePin == InOutputPin)
1213       Записывает в bFoundPin значение true
1214       Выходит из ближайшего цикла или switch — break;
1217     Если (NodePin->Direction == EEdGraphPinDirection::EGPD_Output)
1219       Операция — ++OutputPinIndex
1223   Если (bFoundPin)
1225     Записывает в bPinActive значение !((1ULL << OutputPinIndex) & InactiveOutputPinMask)
1229 Возвращает bPinActive
```

<a id="sym-584268"></a>

## UPCGEditorGraphNodeBase::IsCompatible

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1232 · function

```
bool UPCGEditorGraphNodeBase::IsCompatible(const UPCGPin * InputPin,const UPCGPin * OutputPin,FText & OutReason) const
```

AST · строки 1232–1287

```
1234 Если (PCGEditorGraphSwitches::CVarCheckConnectionCycles.GetValueOnAnyThread() && InputPin && OutputPin && InputPin->Node == PCGNode)
1237   Объявляет — TSet<const UPCGNode*> VisitedNodes;
1238   Объявляет — auto Visitor = [&VisitedNodes, ThisPCGNode = PCGNode](const UPCGNode* InNode, auto VisitorLambda) -> bool { if (InNode) { if (InNode == ThisPCGNode) { return false; } else if (VisitedNodes.Contains(InNode)) { return true; } VisitedNodes.Add(InNode); for (const TObjectPtr<UPCGPin>& InputPin : InNode->GetInputPins()) { if (InputPin) { for (const TObjectPtr<UPCGEdge>& Edge : InputPin->Edges) { if (Edge) { if (const UPCGPin* OtherPin = Edge->GetOtherPin(InputPin.Get())) { if (!VisitorLambda(OtherPin->Node, VisitorLambda)) { return false; } } } } } } } return true; };
1279   Если (!Visitor(OutputPin->Node, Visitor))
1281     Записывает в OutReason значение LOCTEXT("ConnectionFailedCyclic", "Connection would create cycle")
1282     Возвращает false
1286 Возвращает true
```

<a id="sym-584269"></a>

## UPCGEditorGraphNodeBase::IsCompatible::__anon20f4c3c60f02

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1239 · function

```
bool UPCGEditorGraphNodeBase::IsCompatible::__anon20f4c3c60f02(const UPCGNode* InNode, auto VisitorLambda)
```

Лямбда AST · строки 1239–1275

```
1238 Захват лямбды — [&VisitedNodes, ThisPCGNode = PCGNode]
1240 Если (InNode)
1242   Если (InNode == ThisPCGNode)
1244     Возвращает false
1246   Иначе
1246     Если (VisitedNodes.Contains(InNode))
1248       Возвращает true
1251   Вызывает VisitedNodes.Add(InNode)
1253   Перебор — for (const TObjectPtr<UPCGPin>& InputPin : InNode->GetInputPins())
1255     Если (InputPin)
1257       Перебор — for (const TObjectPtr<UPCGEdge>& Edge : InputPin->Edges)
1259         Если (Edge)
1261           Если (const UPCGPin* OtherPin = Edge->GetOtherPin(InputPin.Get()))
1263             Если (!VisitorLambda(OtherPin->Node, VisitorLambda))
1265               Возвращает false
1274 Возвращает true
```

<a id="sym-584270"></a>

## UPCGEditorGraphNodeBase::GetSettings

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1289 · function

```
UPCGSettings * UPCGEditorGraphNodeBase::GetSettings() const
```

AST · строки 1289–1292

```
1291 Возвращает PCGNode ? PCGNode->GetSettings() : nullptr
```

<a id="sym-584271"></a>

## UPCGEditorGraphNodeBase::GetDefaultValueInterface

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1294 · function

```
IPCGSettingsDefaultValueProvider * UPCGEditorGraphNodeBase::GetDefaultValueInterface() const
```

AST · строки 1294–1297

```
1296 Возвращает PCGEditorGraphNodeBase::GetDefaultValueInterface(GetSettings())
```

<a id="sym-584272"></a>

## UPCGEditorGraphNodeBase::GetDynamicPinsInterface

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1299 · function

```
IPCGDynamicPinsProvider * UPCGEditorGraphNodeBase::GetDynamicPinsInterface() const
```

AST · строки 1299–1302

```
1301 Возвращает PCGEditorGraphNodeBase::GetDynamicPinsInterface(GetSettings())
```

<a id="sym-584273"></a>

## UPCGEditorGraphNodeBase::OnPickColor

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1304 · function

```
void UPCGEditorGraphNodeBase::OnPickColor()
```

AST · строки 1304–1313

```
1306 Объявляет — FColorPickerArgs PickerArgs;
1307 Записывает в PickerArgs.bIsModal значение true
1308 Записывает в PickerArgs.bUseAlpha значение false
1309 Записывает в PickerArgs.InitialColor значение GetNodeTitleColor()
1310 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateUObject(this, &UPCGEditorGraphNodeBase::OnColorPicked)
1312 Вызывает OpenColorPicker(PickerArgs)
```

<a id="sym-584274"></a>

## UPCGEditorGraphNodeBase::OnColorPicked

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1315 · function

```
void UPCGEditorGraphNodeBase::OnColorPicked(FLinearColor NewColor)
```

AST · строки 1315–1322

```
1317 Если (PCGNode && GetNodeTitleColor() != NewColor)
1319   Вызывает PCGNode->Modify()
1320   Записывает в PCGNode->NodeTitleColor значение NewColor
```

<a id="sym-584275"></a>

## UPCGEditorGraphNodeBase::ReconstructNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1324 · function

```
void UPCGEditorGraphNodeBase::ReconstructNode()
```

AST · строки 1324–1385

```
1327 Если (bDisableReconstructFromNode)
1329   Завершает вызов без значения
1332 Если (DeferredReconstructCounter > 0)
1334   Записывает в bDeferredReconstruct значение true
1335   Завершает вызов без значения
1340 Если (GIsTransacting)
1342   Завершает вызов без значения
1345 Вызывает Modify()
1348 Объявляет — TArray<UEdGraphPin*> OldPins = MoveTemp(Pins);
1349 Вызывает Pins.Reset()
1352 Вызывает AllocateDefaultPins()
1355 Перебор — for (UEdGraphPin* OldPin : OldPins)
1357   Если (UEdGraphPin** NewPin = Pins.FindByPredicate([OldPin](UEdGraphPin* InPin) { return InPin->PinName == OldPin->PinName && InPin->Direction == OldPin->Direction; }))
1359     Вызывает (*NewPin)->MovePersistentDataFromOldPin(*OldPin)
1364 Перебор — for (UEdGraphPin* OldPin : OldPins)
1366   Вызывает RemovePin(OldPin)
1372 Если (PCGNode)
1374   Перебор — for (UEdGraphPin* Pin : Pins)
1376     Вызывает Pin->BreakAllPinLinks()
1379   Объявляет — UPCGEditorGraph* PCGEditorGraph = CastChecked<UPCGEditorGraph>(GetGraph());
1380   Вызывает PCGEditorGraph->CreateLinks(this, /*bCreateInbound=*/true, /*bCreateOutbound=*/true)
1384 Вызывает OnNodeChangedDelegate.ExecuteIfBound()
```

<a id="sym-584276"></a>

## UPCGEditorGraphNodeBase::ReconstructNode::__anon20f4c3c61002

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1357 · function

```
UPCGEditorGraphNodeBase::ReconstructNode::__anon20f4c3c61002(UEdGraphPin* InPin)
```

Лямбда AST · строки 1357–1357

```
1357 Захват лямбды — [OldPin]
1357 Возвращает InPin->PinName == OldPin->PinName && InPin->Direction == OldPin->Direction
```

<a id="sym-584277"></a>

## UPCGEditorGraphNodeBase::GetNodeTitleColor

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1387 · function

```
FLinearColor UPCGEditorGraphNodeBase::GetNodeTitleColor() const
```

AST · строки 1387–1414

```
1389 Если (PCGNode)
1391   Объявляет — const UPCGSettingsInterface* PCGSettingsInterface = PCGNode->GetSettingsInterface();
1392   Объявляет — const UPCGSettings* PCGSettings = PCGSettingsInterface ? PCGSettingsInterface->GetSettings() : nullptr;
1394   Если (PCGNode->NodeTitleColor != FLinearColor::White)
1396     Возвращает PCGNode->NodeTitleColor
1398   Иначе
1398     Если (PCGSettings)
1400       Объявляет — FLinearColor SettingsColor = PCGNode->GetSettings()->GetNodeTitleColor();
1401       Если (SettingsColor == FLinearColor::White)
1403         Записывает в SettingsColor значение GetDefault<UPCGEditorSettings>()->GetColor(PCGNode->GetSettings())
1406       Если (SettingsColor != FLinearColor::White)
1408         Возвращает SettingsColor
1413 Возвращает GetDefault<UPCGEditorSettings>()->DefaultNodeColor
```

<a id="sym-584278"></a>

## UPCGEditorGraphNodeBase::GetNodeBodyTintColor

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1416 · function

```
FLinearColor UPCGEditorGraphNodeBase::GetNodeBodyTintColor() const
```

AST · строки 1416–1431

```
1418 Если (PCGNode)
1420   Объявляет — const UPCGSettingsInterface* PCGSettingsInterface = PCGNode->GetSettingsInterface();
1421   Если (PCGSettingsInterface)
1423     Если (PCGSettingsInterface->IsInstance())
1425       Возвращает GetDefault<UPCGEditorSettings>()->InstancedNodeBodyTintColor
1430 Возвращает Super::GetNodeBodyTintColor()
```

<a id="sym-584279"></a>

## UPCGEditorGraphNodeBase::GetPinType

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1433 · function

```
FEdGraphPinType UPCGEditorGraphNodeBase::GetPinType(const UPCGPin * InPin)
```

AST · строки 1433–1518

```
1435 Объявляет — FEdGraphPinType EdPinType;
1436 Вызывает EdPinType.ResetToDefaults()
1438 Вызывает check(InPin)
1439 Объявляет — const FPCGDataTypeIdentifier PinType = InPin->GetCurrentTypesID();
1441 Объявляет — auto CheckType = [PinType](FPCGDataTypeIdentifier AllowedType) { return !!(PinType & AllowedType) && !PinType.IsWider(AllowedType); };
1446 Если (CheckType(EPCGDataType::Concrete))
1448   Записывает в EdPinType.PinCategory значение FPCGEditorCommon::ConcreteDataType
1451   Если (CheckType(EPCGDataType::Point))
1453     Записывает в EdPinType.PinSubCategory значение FPCGEditorCommon::PointDataType
1455   Иначе
1455     Если (CheckType(EPCGDataType::PolyLine))
1457       Записывает в EdPinType.PinSubCategory значение FPCGEditorCommon::PolyLineDataType
1459     Иначе
1459       Если (CheckType(EPCGDataType::Landscape))
1461         Записывает в EdPinType.PinSubCategory значение FPCGEditorCommon::LandscapeDataType
1463       Иначе
1463         Если (CheckType(EPCGDataType::VirtualTexture))
1465           Записывает в EdPinType.PinSubCategory значение FPCGEditorCommon::VirtualTextureDataType
1467         Иначе
1467           Если (CheckType(EPCGDataType::BaseTexture))
1469             Записывает в EdPinType.PinSubCategory значение FPCGEditorCommon::BaseTextureDataType
1471           Иначе
1471             Если (CheckType(EPCGDataType::Texture))
1473               Записывает в EdPinType.PinSubCategory значение FPCGEditorCommon::TextureDataType
1475             Иначе
1475               Если (CheckType(EPCGDataType::RenderTarget))
1477                 Записывает в EdPinType.PinSubCategory значение FPCGEditorCommon::RenderTargetDataType
1479               Иначе
1479                 Если (CheckType(EPCGDataType::Surface))
1481                   Записывает в EdPinType.PinSubCategory значение FPCGEditorCommon::SurfaceDataType
1483                 Иначе
1483                   Если (CheckType(EPCGDataType::Volume))
1485                     Записывает в EdPinType.PinSubCategory значение FPCGEditorCommon::VolumeDataType
1487                   Иначе
1487                     Если (CheckType(EPCGDataType::DynamicMesh))
1489                       Записывает в EdPinType.PinSubCategory значение FPCGEditorCommon::DynamicMeshDataType
1491                     Иначе
1491                       Если (CheckType(EPCGDataType::Primitive))
1493                         Записывает в EdPinType.PinSubCategory значение FPCGEditorCommon::PrimitiveDataType
1496 Иначе
1496   Если (CheckType(EPCGDataType::Spatial))
1498     Записывает в EdPinType.PinCategory значение FPCGEditorCommon::SpatialDataType
1500   Иначе
1500     Если (CheckType(EPCGDataType::StaticMeshResource))
1502       Записывает в EdPinType.PinSubCategory значение FPCGEditorCommon::StaticMeshResourceDataType
1504     Иначе
1504       Если (CheckType(EPCGDataType::Param))
1506         Записывает в EdPinType.PinCategory значение FPCGEditorCommon::ParamDataType
1508       Иначе
1508         Если (CheckType(EPCGDataType::Settings))
1510           Записывает в EdPinType.PinCategory значение FPCGEditorCommon::SettingsDataType
1512         Иначе
1512           Если (CheckType(EPCGDataType::Other))
1514             Записывает в EdPinType.PinCategory значение FPCGEditorCommon::OtherDataType
1517 Возвращает EdPinType
```

<a id="sym-584280"></a>

## UPCGEditorGraphNodeBase::GetPinType::__anon20f4c3c61102

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1442 · function

```
UPCGEditorGraphNodeBase::GetPinType::__anon20f4c3c61102(FPCGDataTypeIdentifier AllowedType)
```

Лямбда AST · строки 1442–1444

```
1441 Захват лямбды — [PinType]
1443 Возвращает !!(PinType & AllowedType) && !PinType.IsWider(AllowedType)
```

<a id="sym-584281"></a>

## UPCGEditorGraphNodeBase::GetTooltipText

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1520 · function

```
FText UPCGEditorGraphNodeBase::GetTooltipText() const
```

AST · строки 1520–1529

```
1523 Объявляет — const FText Description = (PCGNode && !PCGNode->GetNodeTooltipText().IsEmpty()) ? PCGNode->GetNodeTooltipText() : GetNodeTitle(ENodeTitleType::FullTitle);
1525 Возвращает FText::Format(LOCTEXT("NodeTooltip", "{0}\n\n{1} - Node index {2}"), Description, PCGNode ? FText::FromName(PCGNode->GetFName()) : LOCTEXT("InvalidNodeName", "Unbound node"), PCGNode && PCGNode->GetGraph() ? FText::AsNumber(PCGNode->GetGraph()->GetNodes().IndexOfByKey(PCGNode)) : LOCTEXT("InvalidNodeIndex", "Invalid index"))
```

<a id="sym-584282"></a>

## UPCGEditorGraphNodeBase::GetPinHoverText

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1531 · function

```
void UPCGEditorGraphNodeBase::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

AST · строки 1531–1603

```
1533 Объявляет — const bool bIsInputPin = (Pin.Direction == EGPD_Input);
1534 Объявляет — UPCGPin* MatchingPin = (PCGNode ? (bIsInputPin ? PCGNode->GetInputPin(Pin.PinName) : PCGNode->GetOutputPin(Pin.PinName)) : nullptr);
1535 Объявляет — const FPCGDataTypeIdentifier Type = MatchingPin ? MatchingPin->GetCurrentTypesID() : FPCGDataTypeIdentifier{};
1537 Объявляет — auto PinTypeToText = [&Type](const FName& Category) { if (Category != NAME_None) { return FText::FromName(Category); } if (Type == EPCGDataType::Any) { return FText::FromName(FName("Any")); } else if (Type.IsValid()) { return Type.ToDisplayText(); } else { return FText(LOCTEXT("Unknown data type", "Unknown data type")); } };
1558 Объявляет — const FText DataTypeText = PinTypeToText(Pin.PinType.PinCategory);
1559 Объявляет — const FText DataSubtypeText = Type.GetSubtypeTooltip();
1561 Объявляет — FText Description;
1562 Если (MatchingPin)
1564   Записывает в Description значение MatchingPin->Properties.Tooltip.IsEmpty() ? FText::FromName(MatchingPin->Properties.Label) : MatchingPin->Properties.Tooltip
1567 Объявляет — FText Required;
1568 Объявляет — FText MultiDataSupport;
1569 Объявляет — FText MultiConnectionSupport;
1571 Если (MatchingPin)
1573   Если (bIsInputPin)
1575     Если (PCGNode && PCGNode->IsInputPinRequiredByExecution(MatchingPin))
1577       Записывает в Required значение LOCTEXT("InputIsRequired", "Required input. ")
1580     Записывает в MultiDataSupport значение MatchingPin->Properties.bAllowMultipleData ? LOCTEXT("InputSupportsMultiData", "Supports multiple data in input(s). ") : LOCTEXT("InputSingleDataOnly", "Supports only single data in input(s). ")
1582     Записывает в MultiConnectionSupport значение MatchingPin->Properties.AllowsMultipleConnections() ? LOCTEXT("SupportsMultiInput", "Supports multiple inputs.") : LOCTEXT("SingleInputOnly", "Supports only one input.")
1584   Иначе
1586     Записывает в MultiDataSupport значение MatchingPin->Properties.bAllowMultipleData ? LOCTEXT("OutputSupportsMultiData", "Can generate multiple data.") : LOCTEXT("OutputSingleDataOnly", "Generates only single data.")
1590 Записывает в HoverTextOut значение FText::Format(LOCTEXT("PinHoverToolTipFull", "{0}\n\nType: {1}\nSubtype: {2}\nAdditional information: {3}{4}{5}"), Description, DataTypeText, DataSubtypeText, Required, MultiDataSupport, MultiConnectionSupport).ToString()
1598 Объявляет — const FText ExtraTooltip = Type.GetExtraTooltip();
1599 Если (!ExtraTooltip.IsEmpty())
1601   Записывает в HoverTextOut значение FText::Format(INVTEXT("{0}\n{1}"), FText::FromString(HoverTextOut), ExtraTooltip).ToString()
```

<a id="sym-584283"></a>

## UPCGEditorGraphNodeBase::GetPinHoverText::__anon20f4c3c61202

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1538 · function

```
UPCGEditorGraphNodeBase::GetPinHoverText::__anon20f4c3c61202(const FName& Category)
```

Лямбда AST · строки 1538–1556

```
1537 Захват лямбды — [&Type]
1539 Если (Category != NAME_None)
1541   Возвращает FText::FromName(Category)
1544 Если (Type == EPCGDataType::Any)
1546   Возвращает FText::FromName(FName("Any"))
1548 Иначе
1548   Если (Type.IsValid())
1550     Возвращает Type.ToDisplayText()
1552   Иначе
1554     Возвращает FText(LOCTEXT("Unknown data type", "Unknown data type"))
```

<a id="sym-584284"></a>

## UPCGEditorGraphNodeBase::GetJumpTargetForDoubleClick

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1605 · function

```
UObject * UPCGEditorGraphNodeBase::GetJumpTargetForDoubleClick() const
```

AST · строки 1605–1616

```
1607 Если (PCGNode)
1609   Если (UPCGSettings* Settings = PCGNode->GetSettings())
1611     Возвращает Settings->GetJumpTargetForDoubleClick()
1615 Возвращает nullptr
```

<a id="sym-584285"></a>

## UPCGEditorGraphNodeBase::OnUpdateCommentText

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1618 · function

```
void UPCGEditorGraphNodeBase::OnUpdateCommentText(const FString & NewComment)
```

AST · строки 1618–1627

```
1620 Вызывает Super::OnUpdateCommentText(NewComment)
1622 Если (PCGNode && PCGNode->NodeComment != NewComment)
1624   Вызывает PCGNode->Modify()
1625   Записывает в PCGNode->NodeComment значение NewComment
```

<a id="sym-584286"></a>

## UPCGEditorGraphNodeBase::OnCommentBubbleToggled

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1629 · function

```
void UPCGEditorGraphNodeBase::OnCommentBubbleToggled(bool bInCommentBubbleVisible)
```

AST · строки 1629–1638

```
1631 Вызывает Super::OnCommentBubbleToggled(bInCommentBubbleVisible)
1633 Если (PCGNode && PCGNode->bCommentBubbleVisible != bInCommentBubbleVisible)
1635   Вызывает PCGNode->Modify()
1636   Записывает в PCGNode->bCommentBubbleVisible значение bInCommentBubbleVisible
```

<a id="sym-584287"></a>

## UPCGEditorGraphNodeBase::PinDefaultValueChanged

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1640 · function

```
void UPCGEditorGraphNodeBase::PinDefaultValueChanged(UEdGraphPin * Pin)
```

AST · строки 1640–1656

```
1642 Вызывает check(PCGNode)
1644 Если (Pin && !Pin->IsPendingKill())
1646   Вызывает Super::PinDefaultValueChanged(Pin)
1648   Если (IPCGSettingsDefaultValueProvider* DefaultValueInterface = GetDefaultValueInterface())
1650     Если (ensure(DefaultValueInterface->IsPinDefaultValueActivated(Pin->PinName)))
1652       Вызывает DefaultValueInterface->SetPinDefaultValue(Pin->PinName, Pin->DefaultValue, /*bCreateIfNeeded=*/true)
```

<a id="sym-584288"></a>

## UPCGEditorGraphNodeBase::PinConnectionListChanged

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1658 · function

```
void UPCGEditorGraphNodeBase::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 1658–1684

```
1660 Вызывает check(PCGNode)
1662 Вызывает Super::PinConnectionListChanged(Pin)
1665 Если (!bHasEverBeenConnected && Pin && !Pin->IsPendingKill())
1667   Если (IPCGSettingsDefaultValueProvider* Interface = GetDefaultValueInterface())
1669     Если (Pin->Direction == EGPD_Input && Interface->DefaultValuesAreEnabled())
1671       Перебор — for (const UPCGPin* InputPin : PCGNode->GetInputPins())
1673         Если (InputPin && InputPin->Properties.Label != Pin->PinName && Interface->IsPinDefaultValueEnabled(InputPin->Properties.Label))
1676           Вызывает Interface->SetPinDefaultValueIsActivated(InputPin->Properties.Label, /*bIsActive=*/true, /*bDirtySettings=*/false)
1680       Записывает в bHasEverBeenConnected значение true
```

<a id="sym-584289"></a>

## UPCGEditorGraphNodeBase::OnUserAddDynamicInputPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1686 · function

```
void UPCGEditorGraphNodeBase::OnUserAddDynamicInputPin()
```

Передаёт управление OnUserAddDynamicPin с аргументами EPCGPinDirection::Input. Сам вызов записан как отдельная инструкция.

AST · строки 1686–1689

```
1688 Вызывает OnUserAddDynamicPin(EPCGPinDirection::Input)
```

<a id="sym-584290"></a>

## UPCGEditorGraphNodeBase::CanUserRemoveDynamicInputPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1691 · function

```
bool UPCGEditorGraphNodeBase::CanUserRemoveDynamicInputPin(UEdGraphPin * InPinToRemove) const
```

Возвращает результат CanUserRemoveDynamicPin с аргументами InPinToRemove, EPCGPinDirection::Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1691–1694

```
1693 Возвращает CanUserRemoveDynamicPin(InPinToRemove, EPCGPinDirection::Input)
```

<a id="sym-584291"></a>

## UPCGEditorGraphNodeBase::OnUserRemoveDynamicInputPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1696 · function

```
void UPCGEditorGraphNodeBase::OnUserRemoveDynamicInputPin(UEdGraphPin * InRemovedPin)
```

Передаёт управление OnUserRemoveDynamicPin с аргументами InRemovedPin, EPCGPinDirection::Input. Сам вызов записан как отдельная инструкция.

AST · строки 1696–1699

```
1698 Вызывает OnUserRemoveDynamicPin(InRemovedPin, EPCGPinDirection::Input)
```

<a id="sym-584292"></a>

## UPCGEditorGraphNodeBase::OnUserAddDynamicPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1701 · function

```
void UPCGEditorGraphNodeBase::OnUserAddDynamicPin(EPCGPinDirection Direction)
```

AST · строки 1701–1731

```
1703 Вызывает check(PCGNode)
1704 Объявляет — UPCGSettings* Settings = PCGNode->GetSettings();
1706 Если (Direction == EPCGPinDirection::Input)
1709   Если (UPCGSettingsWithDynamicInputs* DynamicNodeSettings = Cast<UPCGSettingsWithDynamicInputs>(Settings))
1711     Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorUserAddDynamicInputPin", "Add Source Pin"), DynamicNodeSettings);
1712     Вызывает DynamicNodeSettings->Modify()
1713     Вызывает DynamicNodeSettings->OnUserAddDynamicInputPin()
1714     Завершает вызов без значения
1718 Если (IPCGDynamicPinsProvider* Interface = GetDynamicPinsInterface())
1720   Если (FPCGDynamicPinContainer* Container = Interface->GetMutableDynamicPinContainer(Direction))
1722     Объявляет — const FText TransactionDesc = (Direction == EPCGPinDirection::Input) ? LOCTEXT("PCGEditorUserAddDynamicInputPinInterface", "Add Input Pin") : LOCTEXT("PCGEditorUserAddDynamicOutputPinInterface", "Add Output Pin");
1725     Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, TransactionDesc, Settings);
1726     Вызывает Settings->Modify()
1727     Вызывает Container->AddPin(Interface->CreateDefaultDynamicPin(Direction))
1728     Вызывает Settings->OnSettingsChangedDelegate.Broadcast(Settings, EPCGChangeType::Node | EPCGChangeType::Settings)
```

<a id="sym-584293"></a>

## UPCGEditorGraphNodeBase::CanUserRemoveDynamicPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1733 · function

```
bool UPCGEditorGraphNodeBase::CanUserRemoveDynamicPin(UEdGraphPin * InPinToRemove,EPCGPinDirection Direction) const
```

AST · строки 1733–1758

```
1735 Вызывает check(PCGNode && InPinToRemove)
1736 Объявляет — UPCGSettings* Settings = PCGNode->GetSettings();
1738 Если (Direction == EPCGPinDirection::Input)
1741   Если (UPCGSettingsWithDynamicInputs* DynamicNodeSettings = Cast<UPCGSettingsWithDynamicInputs>(Settings))
1743     Объявляет — const UPCGEditorGraphNodeBase* PCGGraphNode = CastChecked<const UPCGEditorGraphNodeBase>(InPinToRemove->GetOwningNode());
1744     Возвращает DynamicNodeSettings->CanUserRemoveDynamicInputPin(PCGGraphNode->GetPinIndex(InPinToRemove))
1749 Если (const IPCGDynamicPinsProvider* Interface = GetDynamicPinsInterface())
1751   Если (const FPCGDynamicPinContainer* Container = Interface->GetDynamicPinContainer(Direction))
1753     Возвращает Container->CanRemovePin(Container->FindPinIndex(InPinToRemove->PinName))
1757 Возвращает false
```

<a id="sym-584294"></a>

## UPCGEditorGraphNodeBase::OnUserRemoveDynamicPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1760 · function

```
void UPCGEditorGraphNodeBase::OnUserRemoveDynamicPin(UEdGraphPin * InRemovedPin,EPCGPinDirection Direction)
```

AST · строки 1760–1797

```
1762 Вызывает check(PCGNode && InRemovedPin)
1763 Объявляет — UPCGSettings* Settings = PCGNode->GetSettings();
1765 Если (Direction == EPCGPinDirection::Input)
1768   Если (UPCGSettingsWithDynamicInputs* DynamicNodeSettings = Cast<UPCGSettingsWithDynamicInputs>(Settings))
1770     Если (UPCGEditorGraphNodeBase* PCGGraphNode = Cast<UPCGEditorGraphNodeBase>(InRemovedPin->GetOwningNode()))
1772       Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorUserRemoveDynamicInputPin", "Remove Source Pin"), DynamicNodeSettings);
1773       Вызывает DynamicNodeSettings->Modify()
1774       Вызывает DynamicNodeSettings->OnUserRemoveDynamicInputPin(PCGGraphNode->GetPCGNode(), PCGGraphNode->GetPinIndex(InRemovedPin))
1776     Завершает вызов без значения
1780 Если (IPCGDynamicPinsProvider* Interface = GetDynamicPinsInterface())
1782   Если (FPCGDynamicPinContainer* Container = Interface->GetMutableDynamicPinContainer(Direction))
1784     Объявляет — const int32 Index = Container->FindPinIndex(InRemovedPin->PinName);
1785     Если (Index != INDEX_NONE)
1787       Объявляет — const FText TransactionDesc = (Direction == EPCGPinDirection::Input) ? LOCTEXT("PCGEditorUserRemoveDynamicInputPinInterface", "Remove Input Pin") : LOCTEXT("PCGEditorUserRemoveDynamicOutputPinInterface", "Remove Output Pin");
1790       Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, TransactionDesc, Settings);
1791       Вызывает Settings->Modify()
1792       Объявляет — const EPCGChangeType ChangeType = Container->RemovePin(Index, PCGNode, Direction);
1793       Вызывает Settings->OnSettingsChangedDelegate.Broadcast(Settings, ChangeType)
```

<a id="sym-584295"></a>

## UPCGEditorGraphNodeBase::CanUserRenameDynamicPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1799 · function

```
bool UPCGEditorGraphNodeBase::CanUserRenameDynamicPin(UEdGraphPin * InPin) const
```

AST · строки 1799–1825

```
1801 Если (!PCGNode || !InPin)
1803   Возвращает false
1806 Объявляет — const IPCGDynamicPinsProvider* Interface = GetDynamicPinsInterface();
1807 Если (!Interface)
1809   Возвращает false
1812 Объявляет — const EPCGPinDirection Direction = (InPin->Direction == EGPD_Input) ? EPCGPinDirection::Input : EPCGPinDirection::Output;
1814 Если (!Interface->CanUserRenameDynamicPin(Direction))
1816   Возвращает false
1819 Если (const FPCGDynamicPinContainer* Container = Interface->GetDynamicPinContainer(Direction))
1821   Возвращает Container->ContainsPin(InPin->PinName)
1824 Возвращает false
```

<a id="sym-584296"></a>

## UPCGEditorGraphNodeBase::OnUserRenameDynamicPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1827 · function

```
void UPCGEditorGraphNodeBase::OnUserRenameDynamicPin(UEdGraphPin * InPin,FName NewLabel)
```

AST · строки 1827–1853

```
1829 Вызывает check(PCGNode && InPin)
1831 Если (IPCGDynamicPinsProvider* Interface = GetDynamicPinsInterface())
1833   Объявляет — const EPCGPinDirection Direction = (InPin->Direction == EGPD_Input) ? EPCGPinDirection::Input : EPCGPinDirection::Output;
1835   Если (FPCGDynamicPinContainer* Container = Interface->GetMutableDynamicPinContainer(Direction))
1837     Объявляет — const FName PreviousName = InPin->PinName;
1838     Объявляет — const int32 Index = Container->FindPinIndex(PreviousName);
1839     Если (Index != INDEX_NONE)
1841       Объявляет — UPCGSettings* Settings = PCGNode->GetSettings();
1842       Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorUserRenameDynamicPin", "Rename Pin"), Settings);
1843       Вызывает Settings->Modify()
1844       Объявляет — const EPCGChangeType ChangeType = Container->RenamePin(Index, NewLabel, PCGNode, Direction);
1845       Если (ChangeType != EPCGChangeType::None)
1847         Вызывает Interface->OnPinRenamed(PreviousName, NewLabel, Direction)
1848         Вызывает Settings->OnSettingsChangedDelegate.Broadcast(Settings, ChangeType)
```

<a id="sym-584297"></a>

## UPCGEditorGraphNodeBase::OnConvertNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1855 · function

```
void UPCGEditorGraphNodeBase::OnConvertNode(const FPCGPreconfiguredInfo & ConversionInfo)
```

AST · строки 1855–1878

```
1857 Вызывает check(PCGNode && PCGNode->GetSettings())
1859 Если (UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(GetGraph()))
1861   Если (UPCGGraph* PCGGraph = EditorGraph->GetPCGGraph())
1863     Объявляет — FText ConversionTransactionName = FText::Format(INVTEXT("{0}: {1}"), LOCTEXT("PCGEditorConvertNode", "Convert Node"), PCGNode->GetDefaultTitle());
1864     Объявляет — FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, std::move(ConversionTransactionName), PCGGraph);
1865     Вызывает PCGNode->Modify()
1866     Вызывает PCGNode->GetSettings()->Modify()
1868     Если (!PCGNode->GetSettings()->ConvertNode(ConversionInfo))
1871       Вызывает Transaction.Cancel()
1872       Завершает вызов без значения
1875     Вызывает EditorGraph->ReconstructGraph()
```

<a id="sym-584298"></a>

## UPCGEditorGraphNodeBase::UpdateCommentBubblePinned

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1880 · function

```
void UPCGEditorGraphNodeBase::UpdateCommentBubblePinned()
```

AST · строки 1880–1887

```
1882 Если (PCGNode)
1884   Вызывает PCGNode->Modify()
1885   Записывает в PCGNode->bCommentBubblePinned значение bCommentBubblePinned
```

<a id="sym-584299"></a>

## UPCGEditorGraphNodeBase::UpdatePosition

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1889 · function

```
void UPCGEditorGraphNodeBase::UpdatePosition()
```

AST · строки 1889–1897

```
1891 Если (PCGNode)
1893   Вызывает PCGNode->Modify()
1894   Записывает в PCGNode->PositionX значение NodePosX
1895   Записывает в PCGNode->PositionY значение NodePosY
```

<a id="sym-584300"></a>

## UPCGEditorGraphNodeBase::ShouldCreatePin

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1899 · function

```
bool UPCGEditorGraphNodeBase::ShouldCreatePin(const UPCGPin * InPin) const
```

AST · строки 1899–1902

```
1901 Возвращает InPin && !InPin->Properties.bInvisiblePin
```

<a id="sym-584301"></a>

## UPCGEditorGraphNodeBase::CreatePins

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1904 · function

```
void UPCGEditorGraphNodeBase::CreatePins(const TArray<UPCGPin * > & InInputPins,const TArray<UPCGPin * > & InOutputPins)
```

AST · строки 1904–1955

```
1906 Объявляет — bool bHasAdvancedPin = false;
1908 Объявляет — const FString NodeName = PCGNode ? PCGNode->GetName() : TEXT("UNKNOWN");
1909 Объявляет — auto InitPinGuid = [&NodeName](UEdGraphPin* Pin, bool bIn) { // Assign deterministic PinIds so FGraphDiffControl can match pins across // reconstructed editor graphs. PinIds are normally random GUIDs, but the editor // graph is transient and recreated on load, so we derive stable IDs from the // owning PCG node name + pin name + direction. const FString PinIdentity = FString::Printf(TEXT("%s_%s_%s"), *NodeName, *Pin->PinName.ToString(), bIn ? TEXT("In") : TEXT("Out")); Pin->PinId = FGuid::NewDeterministicGuid(PinIdentity); };
1919 Перебор — for (const UPCGPin* InputPin : InInputPins)
1921   Если (!ShouldCreatePin(InputPin))
1923     Переходит к следующей итерации — continue;
1926   Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Input, GetPinType(InputPin), InputPin->Properties.Label);
1927   Записывает в Pin->PinFriendlyName значение GetPinFriendlyName(InputPin)
1928   Записывает в Pin->bAdvancedView значение InputPin->Properties.IsAdvancedPin() && !IsPinDefaultValueActivated(InputPin->Properties.Label)
1929   Обновляет bHasAdvancedPin операцией |= с Pin->bAdvancedView
1930   Вызывает InitPinGuid(Pin, /*bIn=*/true)
1933 Перебор — for (const UPCGPin* OutputPin : InOutputPins)
1935   Если (!ShouldCreatePin(OutputPin))
1937     Переходит к следующей итерации — continue;
1940   Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Output, GetPinType(OutputPin), OutputPin->Properties.Label);
1941   Записывает в Pin->PinFriendlyName значение GetPinFriendlyName(OutputPin)
1942   Записывает в Pin->bAdvancedView значение OutputPin->Properties.IsAdvancedPin() && !IsPinDefaultValueActivated(OutputPin->Properties.Label)
1943   Обновляет bHasAdvancedPin операцией |= с Pin->bAdvancedView
1944   Вызывает InitPinGuid(Pin, /*bIn=*/false)
1947 Если (bHasAdvancedPin && AdvancedPinDisplay == ENodeAdvancedPins::NoPins)
1949   Записывает в AdvancedPinDisplay значение ENodeAdvancedPins::Hidden
1951 Иначе
1951   Если (!bHasAdvancedPin)
1953     Записывает в AdvancedPinDisplay значение ENodeAdvancedPins::NoPins
```

<a id="sym-584302"></a>

## UPCGEditorGraphNodeBase::CreatePins::__anon20f4c3c61302

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1910 · function

```
UPCGEditorGraphNodeBase::CreatePins::__anon20f4c3c61302(UEdGraphPin* Pin, bool bIn)
```

Лямбда AST · строки 1910–1917

```
1909 Захват лямбды — [&NodeName]
1915 Объявляет — const FString PinIdentity = FString::Printf(TEXT("%s_%s_%s"), *NodeName, *Pin->PinName.ToString(), bIn ? TEXT("In") : TEXT("Out"));
1916 Записывает в Pin->PinId значение FGuid::NewDeterministicGuid(PinIdentity)
```

<a id="sym-584303"></a>

## UPCGEditorGraphNodeBase::GetPinFriendlyName

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1957 · function

```
FText UPCGEditorGraphNodeBase::GetPinFriendlyName(const UPCGPin * InPin) const
```

AST · строки 1957–1995

```
1959 Вызывает check(InPin)
1962 Если (InPin->Properties.IsAdvancedPin() && InPin->Properties.AllowedTypes == EPCGDataType::Param)
1964   Объявляет — const UPCGSettings* Settings = InPin->Node ? InPin->Node->GetSettings() : nullptr;
1965   Если (Settings)
1967     Объявляет — const FPCGSettingsOverridableParam* Param = Settings->OverridableParams().FindByPredicate([Label = InPin->Properties.Label](const FPCGSettingsOverridableParam& ParamToCheck) { return ParamToCheck.Label == Label; });
1972     Если (Param)
1974       Возвращает Param->GetDisplayPropertyPathText()
1979 Если (const IPCGDynamicPinsProvider* Interface = GetDynamicPinsInterface())
1981   Объявляет — const EPCGPinDirection Direction = InPin->IsOutputPin() ? EPCGPinDirection::Output : EPCGPinDirection::Input;
1982   Если (Interface->CanUserRenameDynamicPin(Direction))
1984     Если (const FPCGDynamicPinContainer* Container = Interface->GetDynamicPinContainer(Direction))
1986       Если (Container->PinProperties.ContainsByPredicate([&InPin](const FPCGPinProperties& Props) { return Props.Label == InPin->Properties.Label; }))
1988         Возвращает FText::FromName(InPin->Properties.Label)
1994 Возвращает FText::FromString(FName::NameToDisplayString(InPin->Properties.Label.ToString(), /*bIsBool=*/false))
```

<a id="sym-584304"></a>

## UPCGEditorGraphNodeBase::GetPinFriendlyName::__anon20f4c3c61402

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1968 · function

```
UPCGEditorGraphNodeBase::GetPinFriendlyName::__anon20f4c3c61402(const FPCGSettingsOverridableParam& ParamToCheck)
```

Лямбда AST · строки 1968–1970

```
1967 Захват лямбды — [Label = InPin->Properties.Label]
1969 Возвращает ParamToCheck.Label == Label
```

<a id="sym-584305"></a>

## UPCGEditorGraphNodeBase::GetPinFriendlyName::__anon20f4c3c61502

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeBase.cpp, строка 1986 · function

```
UPCGEditorGraphNodeBase::GetPinFriendlyName::__anon20f4c3c61502(const FPCGPinProperties& Props)
```

Лямбда AST · строки 1986–1986

```
1986 Захват лямбды — [&InPin]
1986 Возвращает Props.Label == InPin->Properties.Label
```

<a id="sym-584306"></a>

## UPCGEditorGraphNodeComment::PostTransacted

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeComment.cpp, строка 10 · function

```
void UPCGEditorGraphNodeComment::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 10–23

```
12 Вызывает Super::PostTransacted(TransactionEvent)
15 Если (TransactionEvent.HasPropertyChanges())
17   Объявляет — UPCGEditorGraph* PCGEditorGraph = CastChecked<UPCGEditorGraph>(GetGraph());
18   Если (UPCGGraph* PCGGraph = PCGEditorGraph->GetPCGGraph(); ensure(PCGGraph))
20     Вызывает PCGGraph->Modify()
```

<a id="sym-584307"></a>

## UPCGEditorGraphNodeComment::InitializeFromNodeData

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeComment.cpp, строка 25 · function

```
void UPCGEditorGraphNodeComment::InitializeFromNodeData(const FPCGGraphCommentNodeData & NodeData)
```

AST · строки 25–42

```
27 Записывает в NodePosX значение NodeData.NodePosX
28 Записывает в NodePosY значение NodeData.NodePosY
29 Записывает в NodeWidth значение NodeData.NodeWidth
30 Записывает в NodeHeight значение NodeData.NodeHeight
31 Записывает в NodeComment значение NodeData.NodeComment
32 Записывает в CommentColor значение NodeData.CommentColor
33 Записывает в FontSize значение NodeData.FontSize
34 Записывает в bCommentBubbleVisible_InDetailsPanel значение NodeData.bCommentBubbleVisible_InDetailsPanel
35 Записывает в bColorCommentBubble значение NodeData.bColorCommentBubble
36 Записывает в MoveMode значение static_cast<ECommentBoxMode::Type>(NodeData.MoveMode)
37 Записывает в NodeDetails значение NodeData.NodeDetails
38 Записывает в CommentDepth значение NodeData.CommentDepth
39 Записывает в NodeGuid значение NodeData.GUID
40 Записывает в bCommentBubblePinned значение NodeData.bCommentBubblePinned
41 Записывает в bCommentBubbleVisible значение NodeData.bCommentBubbleVisible
```

<a id="sym-584308"></a>

## UPCGEditorGraphNodeComment::PostTransacted

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeComment.h, строка 19 · prototype

```
void UPCGEditorGraphNodeComment::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0585.md#sym-584306)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-584309"></a>

## UPCGEditorGraphNodeComment::InitializeFromNodeData

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeComment.h, строка 22 · prototype

```
void UPCGEditorGraphNodeComment::InitializeFromNodeData(const FPCGGraphCommentNodeData & NodeData)
```

[Разбор связанной реализации](symbols-0585.md#sym-584307)

<a id="sym-584310"></a>

## FPCGEditorGraphNodeFactory::CreateNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeFactory.cpp, строка 8 · function

```
TSharedPtr<SGraphNode> FPCGEditorGraphNodeFactory::CreateNode(UEdGraphNode * InNode) const
```

AST · строки 8–17

```
10 Если (TSharedPtr<SGraphNode> VisualNode = InNode->CreateVisualWidget())
12   Вызывает VisualNode->SlatePrepass()
13   Возвращает VisualNode
16 Возвращает nullptr
```

<a id="sym-584311"></a>

## FPCGEditorGraphNodeFactory::CreateNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeFactory.h, строка 12 · prototype

```
TSharedPtr<SGraphNode> FPCGEditorGraphNodeFactory::CreateNode(UEdGraphNode * InNode) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584310)

<a id="sym-584312"></a>

## UPCGEditorGraphGetUserParameter::OnRenameNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeGetUserParameter.cpp, строка 27 · function

```
void UPCGEditorGraphGetUserParameter::OnRenameNode(const FString & NewName)
```

AST · строки 27–110

```
29 Объявляет — UPCGGraph* Graph = PCGNode->GetGraph();
30 Объявляет — const UPCGUserParameterGetSettings* Settings = Cast<UPCGUserParameterGetSettings>(GetSettings());
31 Если (ensure(Graph && Settings) && NewName != Settings->PropertyName.ToString())
33   Объявляет — FText DialogMessage = FText::Format(LOCTEXT("RenameGraphParameterConfirmationMessage", "Confirm renaming node from '{0}' to '{1}'?"), FText::FromName(Settings->PropertyName), FText::FromString(NewName));
34   Объявляет — FText CheckBoxMessage = LOCTEXT("RenameGraphParameterConfirmationCheckBoxMessage", "Disable this notification. Re-enable via user preferences.");
36   Если (GetDefault<UPCGEditorSettings>()->bConfirmLocalGraphParameterNameChanges)
38     Объявляет — TSharedPtr<SCheckBox> CheckBox = SNew(SCheckBox);
39     Объявляет — TSharedRef<SWidget> DisableNotificationWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() .Padding(4, 4, 0, 4) [ CheckBox.ToSharedRef() ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() .Padding(4, 6, 0, 4) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("SmallFontBold")) .Text(MoveTemp(CheckBoxMessage)) ];
58     Объявляет — bool bConfirmClicked = false;
59     Объявляет — auto OnConfirm = [&bConfirmClicked, WeakCheckBox = CheckBox.ToWeakPtr()] { if (TSharedPtr<SCheckBox> CheckBoxPtr = WeakCheckBox.Pin()) { if (CheckBoxPtr->IsChecked()) { GetMutableDefault<UPCGEditorSettings>()->bConfirmLocalGraphParameterNameChanges = false; } } bConfirmClicked = true; };
72     Вызывает PCGEditorUtils::OpenConfirmationDialog(MoveTemp(DialogMessage), OnConfirm, /*OnCancel=*/[] {}, DisableNotificationWidget)
74     Если (!bConfirmClicked)
76       Завершает вызов без значения
80   Объявляет — const EPropertyBagAlterationResult RenameResult = Graph->RenameUserParameter(Settings->PropertyName, FName(NewName));
81   Если (RenameResult != EPropertyBagAlterationResult::Success)
83     Объявляет — FText ReasonText;
84     Выбор ветви — switch (RenameResult)
86       Ветка EPropertyBagAlterationResult::PropertyNameEmpty
87         Записывает в ReasonText значение LOCTEXT("RenameFailureEmptyName", "Empty property name.")
88         Выходит из ближайшего цикла или switch — break;
89       Ветка EPropertyBagAlterationResult::PropertyNameInvalidCharacters
90         Записывает в ReasonText значение LOCTEXT("RenameFailureInvalidCharacters", "Invalid characters in property name.")
91         Выходит из ближайшего цикла или switch — break;
92       Ветка EPropertyBagAlterationResult::SourcePropertyNotFound
93         Записывает в ReasonText значение LOCTEXT("RenameFailureSourcePropertyNotFound", "Source property wasn't found.")
94         Выходит из ближайшего цикла или switch — break;
95       Ветка EPropertyBagAlterationResult::TargetPropertyAlreadyExists
96         Записывает в ReasonText значение LOCTEXT("RenameFailureTargetPropertyAlreadyExists", "Target property already exists.")
97         Выходит из ближайшего цикла или switch — break;
98       Ветка default
99         Выходит из ближайшего цикла или switch — break;
101     Объявляет — const FText ErrorMessage = FText::Format(LOCTEXT("RenameGraphParameterFailure", "Failed to rename graph parameter: '{0}' to '{1}'. {2}"), FText::FromName(Settings->PropertyName), FText::FromString(NewName), std::move(ReasonText));
103     Вызывает FMessageDialog::Open(EAppMsgType::Ok, std::move(ErrorMessage))
106   Объявляет — const FString NodeTitle = GetNodeTitle(ENodeTitleType::FullTitle).ToString();
107   Вызывает PCGNode->SetNodeTitle(FName(NodeTitle))
108   Вызывает Super::OnRenameNode(NodeTitle)
```

<a id="sym-584313"></a>

## UPCGEditorGraphGetUserParameter::OnRenameNode::__anonae750a4b0102

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeGetUserParameter.cpp, строка 60 · function

```
UPCGEditorGraphGetUserParameter::OnRenameNode::__anonae750a4b0102
```

Лямбда AST · строки 60–70

```
59 Захват лямбды — [&bConfirmClicked, WeakCheckBox = CheckBox.ToWeakPtr()]
61 Если (TSharedPtr<SCheckBox> CheckBoxPtr = WeakCheckBox.Pin())
63   Если (CheckBoxPtr->IsChecked())
65     Записывает в GetMutableDefault<UPCGEditorSettings>()->bConfirmLocalGraphParameterNameChanges значение false
69 Записывает в bConfirmClicked значение true
```

<a id="sym-584314"></a>

## UPCGEditorGraphGetUserParameter::OnRenameNode::__anonae750a4b0202

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeGetUserParameter.cpp, строка 72 · function

```
UPCGEditorGraphGetUserParameter::OnRenameNode::__anonae750a4b0202
```

Лямбда AST · строки 72–72

```
72 Захват лямбды — []
72 Пустое тело функции.
```

<a id="sym-584315"></a>

## UPCGEditorGraphGetUserParameter::OnValidateNodeTitle

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeGetUserParameter.cpp, строка 112 · function

```
bool UPCGEditorGraphGetUserParameter::OnValidateNodeTitle(const FText & NewName,FText & OutErrorMessage)
```

AST · строки 112–144

```
114 Если (!Super::OnValidateNodeTitle(NewName, OutErrorMessage))
116   Возвращает false
119 Объявляет — const FName Name(NewName.ToString());
121 Если (!FInstancedPropertyBag::IsPropertyNameValid(Name))
123   Записывает в OutErrorMessage значение LOCTEXT("InvalidPropertyNameInvalidCharacters", "Invalid character(s)")
124   Возвращает false
128 Если (const UPCGGraph* PCGGraph = PCGNode ? PCGNode->GetGraph() : nullptr)
130   Если (PCGGraph->FindNodeByTitleName(Name, /*bRecursive=*/false, UPCGUserParameterGetSettings::StaticClass()))
132     Записывает в OutErrorMessage значение LOCTEXT("NameAlreadyInUseUserParameterErrorMessage", "Name already in use (Graph Parameter)")
133     Возвращает false
136   Если (PCGGraph->FindNodeByTitleName(Name, /*bRecursive=*/false, UPCGNamedRerouteDeclarationSettings::StaticClass()))
138     Записывает в OutErrorMessage значение LOCTEXT("NameAlreadyInUseNamedRerouteErrorMessage", "Name already in use: (Named Reroute)")
139     Возвращает false
143 Возвращает true
```

<a id="sym-584316"></a>

## UPCGEditorGraphGetUserParameter::CreateVisualWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeGetUserParameter.cpp, строка 146 · function

```
TSharedPtr<SGraphNode> UPCGEditorGraphGetUserParameter::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SPCGEditorGraphNodeCompact, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает SNew(SPCGEditorGraphNodeCompact, this)
```

<a id="sym-584317"></a>

## UPCGEditorGraphGetUserParameter::GetNodeTitle

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeGetUserParameter.cpp, строка 151 · function

```
FText UPCGEditorGraphGetUserParameter::GetNodeTitle(const ENodeTitleType::Type TitleType) const
```

AST · строки 151–171

```
153 Объявляет — const UPCGUserParameterGetSettings* Settings = CastChecked<UPCGUserParameterGetSettings>(GetSettings());
154 Если (ensure(Settings))
156   Если (TitleType == ENodeTitleType::EditableTitle)
158     Возвращает FText::FromString(FName::NameToDisplayString(Settings->PropertyName.ToString(), /*bIsBool=*/false))
160   Иначе
160     Если (TitleType == ENodeTitleType::MenuTitle)
162       Возвращает FText::FromName(Settings->PropertyName)
164     Иначе
164       Если (TitleType == ENodeTitleType::ListView)
166         Возвращает FText::Format(LOCTEXT("GetUserParamListViewTitleFormat", "Graph Param: {0}"), FText::FromName(Settings->PropertyName))
170 Возвращает Super::GetNodeTitle(TitleType)
```

<a id="sym-584318"></a>

## UPCGEditorGraphGetUserParameter::OnRenameNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeGetUserParameter.h, строка 18 · prototype

```
void UPCGEditorGraphGetUserParameter::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0585.md#sym-584312)

Комментарий исходника

```
~ Begin UPCGEditorGraphNode Interface
```

<a id="sym-584319"></a>

## UPCGEditorGraphGetUserParameter::OnValidateNodeTitle

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeGetUserParameter.h, строка 19 · prototype

```
bool UPCGEditorGraphGetUserParameter::OnValidateNodeTitle(const FText & NewName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0585.md#sym-584315)

<a id="sym-584320"></a>

## UPCGEditorGraphGetUserParameter::CreateVisualWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeGetUserParameter.h, строка 20 · prototype

```
TSharedPtr<SGraphNode> UPCGEditorGraphGetUserParameter::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0585.md#sym-584316)

<a id="sym-584321"></a>

## UPCGEditorGraphGetUserParameter::GetNodeTitle

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeGetUserParameter.h, строка 24 · prototype

```
FText UPCGEditorGraphGetUserParameter::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584317)

Комментарий исходника

```
~Begin UEdGraphNode interface
```

<a id="sym-584322"></a>

## UPCGEditorGraphNodeInput::GetNodeTitle

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeInput.cpp, строка 12 · function

```
FText UPCGEditorGraphNodeInput::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Input". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает LOCTEXT("NodeTitle", "Input")
```

<a id="sym-584323"></a>

## UPCGEditorGraphNodeInput::AllocateDefaultPins

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeInput.cpp, строка 17 · function

```
void UPCGEditorGraphNodeInput::AllocateDefaultPins()
```

AST · строки 17–23

```
19 Если (PCGNode)
21   Вызывает CreatePins(/*InInputPins=*/{}, PCGNode->GetOutputPins())
```

<a id="sym-584324"></a>

## UPCGEditorGraphNodeInput::ReconstructNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeInput.cpp, строка 25 · function

```
void UPCGEditorGraphNodeInput::ReconstructNode()
```

Передаёт управление Super::ReconstructNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–29

```
27 Вызывает Super::ReconstructNode()
```

<a id="sym-584325"></a>

## UPCGEditorGraphNodeInput::UPCGEditorGraphNodeInput

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeInput.h, строка 17 · function

```
UPCGEditorGraphNodeInput::UPCGEditorGraphNodeInput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–21

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в bCanRenameNode значение false
```

<a id="sym-584326"></a>

## UPCGEditorGraphNodeInput::GetNodeTitle

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeInput.h, строка 24 · prototype

```
FText UPCGEditorGraphNodeInput::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584322)

Комментарий исходника

```
~Begin UEdGraphNode interface
```

<a id="sym-584327"></a>

## UPCGEditorGraphNodeInput::AllocateDefaultPins

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeInput.h, строка 25 · prototype

```
void UPCGEditorGraphNodeInput::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0585.md#sym-584323)

<a id="sym-584328"></a>

## UPCGEditorGraphNodeInput::CanUserDeleteNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeInput.h, строка 26 · function

```
bool UPCGEditorGraphNodeInput::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-584329"></a>

## UPCGEditorGraphNodeInput::CanDuplicateNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeInput.h, строка 27 · function

```
bool UPCGEditorGraphNodeInput::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-584330"></a>

## UPCGEditorGraphNodeInput::ReconstructNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeInput.h, строка 28 · prototype

```
void UPCGEditorGraphNodeInput::ReconstructNode()
```

[Разбор связанной реализации](symbols-0585.md#sym-584324)

<a id="sym-584331"></a>

## UPCGEditorGraphNodeOutput::GetNodeTitle

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeOutput.cpp, строка 12 · function

```
FText UPCGEditorGraphNodeOutput::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "NodeTitle", "Output". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает LOCTEXT("NodeTitle", "Output")
```

<a id="sym-584332"></a>

## UPCGEditorGraphNodeOutput::AllocateDefaultPins

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeOutput.cpp, строка 17 · function

```
void UPCGEditorGraphNodeOutput::AllocateDefaultPins()
```

AST · строки 17–23

```
19 Если (PCGNode)
21   Вызывает CreatePins(PCGNode->GetInputPins(), /*InOutputPins=*/{})
```

<a id="sym-584333"></a>

## UPCGEditorGraphNodeOutput::ReconstructNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeOutput.cpp, строка 25 · function

```
void UPCGEditorGraphNodeOutput::ReconstructNode()
```

Передаёт управление Super::ReconstructNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–29

```
27 Вызывает Super::ReconstructNode()
```

<a id="sym-584334"></a>

## UPCGEditorGraphNodeOutput::UPCGEditorGraphNodeOutput

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeOutput.h, строка 17 · function

```
UPCGEditorGraphNodeOutput::UPCGEditorGraphNodeOutput(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–21

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в bCanRenameNode значение false
```

<a id="sym-584335"></a>

## UPCGEditorGraphNodeOutput::GetNodeTitle

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeOutput.h, строка 24 · prototype

```
FText UPCGEditorGraphNodeOutput::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584331)

Комментарий исходника

```
~Begin UEdGraphNode interface
```

<a id="sym-584336"></a>

## UPCGEditorGraphNodeOutput::AllocateDefaultPins

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeOutput.h, строка 25 · prototype

```
void UPCGEditorGraphNodeOutput::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0585.md#sym-584332)

<a id="sym-584337"></a>

## UPCGEditorGraphNodeOutput::CanUserDeleteNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeOutput.h, строка 26 · function

```
bool UPCGEditorGraphNodeOutput::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-584338"></a>

## UPCGEditorGraphNodeOutput::CanDuplicateNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeOutput.h, строка 27 · function

```
bool UPCGEditorGraphNodeOutput::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-584339"></a>

## UPCGEditorGraphNodeOutput::ReconstructNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeOutput.h, строка 28 · prototype

```
void UPCGEditorGraphNodeOutput::ReconstructNode()
```

[Разбор связанной реализации](symbols-0585.md#sym-584333)

<a id="sym-584340"></a>

## SPCGEditorGraphNodeKnot::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 24 · function

```
SPCGEditorGraphNodeKnot::SLATE_BEGIN_ARGS(SPCGEditorGraphNodeKnot)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-584341"></a>

## SPCGEditorGraphNodeKnot::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 25 · prototype

```
SPCGEditorGraphNodeKnot::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-584342"></a>

## SPCGEditorGraphNodeKnot::Construct

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 27 · function

```
void SPCGEditorGraphNodeKnot::Construct(const FArguments & InArgs,UPCGEditorGraphNodeBase * InPCGGraphNode)
```

AST · строки 27–31

```
29 Вызывает SGraphNodeKnot::Construct(SGraphNodeKnot::FArguments(), InPCGGraphNode)
30 Вызывает InPCGGraphNode->OnNodeChangedDelegate.BindSP(this, &SPCGEditorGraphNodeKnot::OnNodeChanged)
```

<a id="sym-584343"></a>

## SPCGEditorGraphNodeKnot::OnNodeChanged

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 34 · function

```
void SPCGEditorGraphNodeKnot::OnNodeChanged()
```

Передаёт управление UpdateGraphNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает UpdateGraphNode()
```

<a id="sym-584344"></a>

## UPCGEditorGraphNodeReroute::UPCGEditorGraphNodeReroute

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 40 · function

```
UPCGEditorGraphNodeReroute::UPCGEditorGraphNodeReroute(const FObjectInitializer & ObjectInitializer)
```

AST · строки 40–44

```
41 Инициализирует — : Super(ObjectInitializer)
43 Записывает в bCanRenameNode значение false
```

<a id="sym-584345"></a>

## UPCGEditorGraphNodeReroute::GetNodeTitle

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 46 · function

```
FText UPCGEditorGraphNodeReroute::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат NSLOCTEXT с аргументами "PCGEditorGraphNodeReroute", "NodeTitle", "Reroute". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает NSLOCTEXT("PCGEditorGraphNodeReroute", "NodeTitle", "Reroute")
```

<a id="sym-584346"></a>

## UPCGEditorGraphNodeReroute::ShouldOverridePinNames

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 51 · function

```
bool UPCGEditorGraphNodeReroute::ShouldOverridePinNames() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–54

```
53 Возвращает true
```

<a id="sym-584347"></a>

## UPCGEditorGraphNodeReroute::GetPinNameOverride

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 56 · function

```
FText UPCGEditorGraphNodeReroute::GetPinNameOverride(const UEdGraphPin & Pin) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает FText::GetEmpty()
```

<a id="sym-584348"></a>

## UPCGEditorGraphNodeReroute::CanSplitPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 61 · function

```
bool UPCGEditorGraphNodeReroute::CanSplitPin(const UEdGraphPin * Pin) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–64

```
63 Возвращает false
```

<a id="sym-584349"></a>

## UPCGEditorGraphNodeReroute::ShouldDrawNodeAsControlPointOnly

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 66 · function

```
bool UPCGEditorGraphNodeReroute::ShouldDrawNodeAsControlPointOnly(int32 & OutInputPinIndex,int32 & OutOutputPinIndex) const
```

AST · строки 66–71

```
68 Записывает в OutInputPinIndex значение 0
69 Записывает в OutOutputPinIndex значение 1
70 Возвращает true
```

<a id="sym-584350"></a>

## UPCGEditorGraphNodeReroute::GetTooltipText

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 73 · function

```
FText UPCGEditorGraphNodeReroute::GetTooltipText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает FText::GetEmpty()
```

<a id="sym-584351"></a>

## UPCGEditorGraphNodeReroute::GetPassThroughPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 78 · function

```
UEdGraphPin * UPCGEditorGraphNodeReroute::GetPassThroughPin(const UEdGraphPin * FromPin) const
```

AST · строки 78–88

```
80 Если (FromPin == GetInputPin())
82   Возвращает GetOutputPin()
84 Иначе
86   Возвращает GetInputPin()
```

<a id="sym-584352"></a>

## UPCGEditorGraphNodeReroute::CreateVisualWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 90 · function

```
TSharedPtr<SGraphNode> UPCGEditorGraphNodeReroute::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SPCGEditorGraphNodeKnot, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает SNew(SPCGEditorGraphNodeKnot, this)
```

<a id="sym-584353"></a>

## UPCGEditorGraphNodeReroute::GetInputPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 95 · function

```
UEdGraphPin * UPCGEditorGraphNodeReroute::GetInputPin() const
```

AST · строки 95–106

```
97 Перебор — for (UEdGraphPin* Pin : Pins)
99   Если (Pin->Direction == EGPD_Input)
101     Возвращает Pin
105 Возвращает nullptr
```

<a id="sym-584354"></a>

## UPCGEditorGraphNodeReroute::GetOutputPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 108 · function

```
UEdGraphPin * UPCGEditorGraphNodeReroute::GetOutputPin() const
```

AST · строки 108–119

```
110 Перебор — for (UEdGraphPin* Pin : Pins)
112   Если (Pin->Direction == EGPD_Output)
114     Возвращает Pin
118 Возвращает nullptr
```

<a id="sym-584355"></a>

## UPCGEditorGraphNodeNamedRerouteBase::GetNodeTitle

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 121 · function

```
FText UPCGEditorGraphNodeNamedRerouteBase::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 121–125

```
124 Возвращает PCGNode ? FText::FromName(PCGNode->NodeTitle) : FText{}
```

<a id="sym-584356"></a>

## UPCGEditorGraphNodeNamedRerouteBase::CreateVisualWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 127 · function

```
TSharedPtr<SGraphNode> UPCGEditorGraphNodeNamedRerouteBase::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SPCGEditorGraphNodeCompact, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает SNew(SPCGEditorGraphNodeCompact, this)
```

<a id="sym-584357"></a>

## UPCGEditorGraphNodeNamedRerouteBase::OnValidateNodeTitle

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 132 · function

```
bool UPCGEditorGraphNodeNamedRerouteBase::OnValidateNodeTitle(const FText & NewName,FText & OutErrorMessage)
```

AST · строки 132–158

```
134 Если (!Super::OnValidateNodeTitle(NewName, OutErrorMessage))
136   Возвращает false
139 Объявляет — const FName Name(NewName.ToString());
142 Если (const UPCGGraph* PCGGraph = PCGNode ? PCGNode->GetGraph() : nullptr)
144   Если (PCGGraph->FindNodeByTitleName(Name, /*bRecursive=*/false, UPCGNamedRerouteDeclarationSettings::StaticClass()))
146     Записывает в OutErrorMessage значение LOCTEXT("NameAlreadyInUseNamedRerouteErrorMessage", "Name already in use: (Named Reroute)")
147     Возвращает false
150   Если (PCGGraph->FindNodeByTitleName(Name, /*bRecursive=*/false, UPCGUserParameterGetSettings::StaticClass()))
152     Записывает в OutErrorMessage значение LOCTEXT("NameAlreadyInUseUserParameterErrorMessage", "Name already in use (Graph Parameter)")
153     Возвращает false
157 Возвращает true
```

<a id="sym-584358"></a>

## UPCGEditorGraphNodeNamedRerouteUsage::OnRenameNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 160 · function

```
void UPCGEditorGraphNodeNamedRerouteUsage::OnRenameNode(const FString & NewName)
```

AST · строки 160–166

```
162 Вызывает ApplyToDeclarationNode([&NewName](UPCGEditorGraphNodeNamedRerouteDeclaration* Declaration) { Declaration->OnRenameNode(NewName); })
```

<a id="sym-584359"></a>

## UPCGEditorGraphNodeNamedRerouteUsage::OnRenameNode::__anon03fef0110102

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 163 · function

```
UPCGEditorGraphNodeNamedRerouteUsage::OnRenameNode::__anon03fef0110102(UPCGEditorGraphNodeNamedRerouteDeclaration* Declaration)
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [&NewName]
164 Вызывает Declaration->OnRenameNode(NewName)
```

<a id="sym-584360"></a>

## UPCGEditorGraphNodeNamedRerouteUsage::InheritRename

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 168 · function

```
void UPCGEditorGraphNodeNamedRerouteUsage::InheritRename(const FString & NewName)
```

Передаёт управление UPCGEditorGraphNodeNamedRerouteBase::OnRenameNode с аргументами NewName. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает UPCGEditorGraphNodeNamedRerouteBase::OnRenameNode(NewName)
```

<a id="sym-584361"></a>

## UPCGEditorGraphNodeNamedRerouteUsage::GetPinFriendlyName

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 173 · function

```
FText UPCGEditorGraphNodeNamedRerouteUsage::GetPinFriendlyName(const UPCGPin * InPin) const
```

Возвращает результат FText::FromString с аргументами " ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает FText::FromString(" ")
```

<a id="sym-584362"></a>

## UPCGEditorGraphNodeNamedRerouteUsage::ApplyToDeclarationNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 178 · function

```
void UPCGEditorGraphNodeNamedRerouteUsage::ApplyToDeclarationNode(TFunctionRef<void (UPCGEditorGraphNodeNamedRerouteDeclaration *)> Action) const
```

AST · строки 178–200

```
180 Если (const UPCGNamedRerouteUsageSettings* Settings = Cast<UPCGNamedRerouteUsageSettings>(GetSettings()))
182   Если (const UPCGNamedRerouteDeclarationSettings* Declaration = Cast<UPCGNamedRerouteDeclarationSettings>(Settings->Declaration))
184     Если (UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(GetGraph()))
186       Перебор — for (const TObjectPtr<UEdGraphNode>& EdGraphNode : EditorGraph->Nodes)
188         Если (UPCGEditorGraphNodeNamedRerouteDeclaration* RerouteDeclaration = Cast<UPCGEditorGraphNodeNamedRerouteDeclaration>(EdGraphNode))
190           Если (RerouteDeclaration->GetSettings() == Declaration)
192             Вызывает Action(RerouteDeclaration)
193             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-584363"></a>

## UPCGEditorGraphNodeNamedRerouteDeclaration::OnRenameNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 202 · function

```
void UPCGEditorGraphNodeNamedRerouteDeclaration::OnRenameNode(const FString & NewName)
```

AST · строки 202–220

```
204 Вызывает check(PCGNode)
205 Если (TOptional<FName> ModifiedName = UPCGRerouteSettings::GetCollisionFreeNodeName(PCGNode->GetGraph(), FName(NewName)))
208   Вызывает ApplyToUsageNodes([ModifiedName = *ModifiedName](UPCGEditorGraphNodeNamedRerouteUsage* RerouteNode) { RerouteNode->InheritRename(ModifiedName.ToString()); })
213   Вызывает Super::OnRenameNode(ModifiedName->ToString())
214   Вызывает ReconstructNodeOnChange()
216 Иначе
218   Вызывает Super::OnRenameNode(NewName)
```

<a id="sym-584364"></a>

## UPCGEditorGraphNodeNamedRerouteDeclaration::OnRenameNode::__anon03fef0110202

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 209 · function

```
UPCGEditorGraphNodeNamedRerouteDeclaration::OnRenameNode::__anon03fef0110202(UPCGEditorGraphNodeNamedRerouteUsage* RerouteNode)
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [ModifiedName = *ModifiedName]
210 Вызывает RerouteNode->InheritRename(ModifiedName.ToString())
```

<a id="sym-584365"></a>

## UPCGEditorGraphNodeNamedRerouteUsage::RebuildEdgesFromPins_Internal

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 222 · function

```
void UPCGEditorGraphNodeNamedRerouteUsage::RebuildEdgesFromPins_Internal()
```

AST · строки 222–252

```
224 Вызывает Super::RebuildEdgesFromPins_Internal()
226 Вызывает check(PCGNode)
228 Если (PCGNode->HasInboundEdges())
230   Завершает вызов без значения
233 Объявляет — UPCGGraph* Graph = PCGNode->GetGraph();
235 Если (!Graph)
237   Завершает вызов без значения
240 Объявляет — UPCGNamedRerouteUsageSettings* Usage = Cast<UPCGNamedRerouteUsageSettings>(PCGNode->GetSettings());
242 Если (!Usage)
244   Завершает вызов без значения
248 Если (UPCGNode* DeclarationNode = Graph->FindNodeWithSettings(Usage->Declaration))
250   Вызывает DeclarationNode->AddEdgeTo(PCGNamedRerouteConstants::InvisiblePinLabel, PCGNode, PCGPinConstants::DefaultInputLabel)
```

<a id="sym-584366"></a>

## UPCGEditorGraphNodeNamedRerouteDeclaration::GetPinFriendlyName

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 254 · function

```
FText UPCGEditorGraphNodeNamedRerouteDeclaration::GetPinFriendlyName(const UPCGPin * InPin) const
```

Возвращает результат FText::FromString с аргументами " ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает FText::FromString(" ")
```

<a id="sym-584367"></a>

## UPCGEditorGraphNodeNamedRerouteDeclaration::ApplyToUsageNodes

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 259 · function

```
void UPCGEditorGraphNodeNamedRerouteDeclaration::ApplyToUsageNodes(TFunctionRef<void (UPCGEditorGraphNodeNamedRerouteUsage *)> Action)
```

AST · строки 259–292

```
261 Если (!GetPCGNode())
263   Завершает вызов без значения
266 Объявляет — const UPCGNamedRerouteDeclarationSettings* Declaration = Cast<UPCGNamedRerouteDeclarationSettings>(GetPCGNode()->GetSettings());
268 Если (!Declaration)
270   Завершает вызов без значения
273 Объявляет — UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(GetGraph());
275 Если (!EditorGraph)
277   Завершает вызов без значения
280 Перебор — for (const TObjectPtr<UEdGraphNode>& EdGraphNode : EditorGraph->Nodes)
282   Если (UPCGEditorGraphNodeNamedRerouteUsage* RerouteNode = Cast<UPCGEditorGraphNodeNamedRerouteUsage>(EdGraphNode))
284     Если (RerouteNode->GetPCGNode() && Cast<UPCGNamedRerouteUsageSettings>(RerouteNode->GetPCGNode()->GetSettings()) && Cast<UPCGNamedRerouteUsageSettings>(RerouteNode->GetPCGNode()->GetSettings())->Declaration == Declaration)
288       Вызывает Action(RerouteNode)
```

<a id="sym-584368"></a>

## UPCGEditorGraphNodeNamedRerouteDeclaration::ReconstructNodeOnChange

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 294 · function

```
void UPCGEditorGraphNodeNamedRerouteDeclaration::ReconstructNodeOnChange()
```

AST · строки 294–303

```
296 Вызывает Super::ReconstructNodeOnChange()
299 Вызывает ApplyToUsageNodes([](UPCGEditorGraphNodeNamedRerouteUsage* RerouteNode) { RerouteNode->ReconstructNodeOnChange(); })
```

<a id="sym-584369"></a>

## UPCGEditorGraphNodeNamedRerouteDeclaration::ReconstructNodeOnChange::__anon03fef0110302

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 300 · function

```
UPCGEditorGraphNodeNamedRerouteDeclaration::ReconstructNodeOnChange::__anon03fef0110302(UPCGEditorGraphNodeNamedRerouteUsage* RerouteNode)
```

Лямбда AST · строки 300–302

```
299 Захват лямбды — []
301 Вызывает RerouteNode->ReconstructNodeOnChange()
```

<a id="sym-584370"></a>

## UPCGEditorGraphNodeNamedRerouteDeclaration::GenerateNodeName

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 305 · function

```
FString UPCGEditorGraphNodeNamedRerouteDeclaration::GenerateNodeName(const UPCGNode * FromNode,FName FromPinName)
```

AST · строки 305–319

```
307 Если (FromNode)
309   Возвращает FromNode->GetNodeTitle(EPCGNodeTitleType::ListView).ToString() + " " + FromPinName.ToString()
311 Иначе
311   Если (FromPinName != NAME_None)
313     Возвращает FromPinName.ToString()
315   Иначе
317     Возвращает TEXT("Reroute")
```

<a id="sym-584371"></a>

## UPCGEditorGraphNodeNamedRerouteDeclaration::OnColorPicked

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 321 · function

```
void UPCGEditorGraphNodeNamedRerouteDeclaration::OnColorPicked(FLinearColor NewColor)
```

AST · строки 321–330

```
323 Вызывает Super::OnColorPicked(NewColor)
326 Вызывает ApplyToUsageNodes([&NewColor](UPCGEditorGraphNodeNamedRerouteUsage* RerouteNode) { RerouteNode->OnColorPicked(NewColor); })
```

<a id="sym-584372"></a>

## UPCGEditorGraphNodeNamedRerouteDeclaration::OnColorPicked::__anon03fef0110402

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 327 · function

```
UPCGEditorGraphNodeNamedRerouteDeclaration::OnColorPicked::__anon03fef0110402(UPCGEditorGraphNodeNamedRerouteUsage* RerouteNode)
```

Лямбда AST · строки 327–329

```
326 Захват лямбды — [&NewColor]
328 Вызывает RerouteNode->OnColorPicked(NewColor)
```

<a id="sym-584373"></a>

## UPCGEditorGraphNodeNamedRerouteDeclaration::PostPaste

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 332 · function

```
void UPCGEditorGraphNodeNamedRerouteDeclaration::PostPaste()
```

AST · строки 332–336

```
334 Вызывает Super::PostPaste()
335 Вызывает FixNodeNameCollision()
```

<a id="sym-584374"></a>

## UPCGEditorGraphNodeNamedRerouteDeclaration::FixNodeNameCollision

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.cpp, строка 338 · function

```
void UPCGEditorGraphNodeNamedRerouteDeclaration::FixNodeNameCollision()
```

AST · строки 338–343

```
340 Объявляет — const FString BaseName = GetNodeTitle(ENodeTitleType::ListView).ToString();
342 Вызывает OnRenameNode(BaseName)
```

<a id="sym-584375"></a>

## UPCGEditorGraphNodeReroute::UPCGEditorGraphNodeReroute

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 17 · prototype

```
UPCGEditorGraphNodeReroute::UPCGEditorGraphNodeReroute(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0585.md#sym-584344)

<a id="sym-584376"></a>

## UPCGEditorGraphNodeReroute::GetNodeTitle

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 20 · prototype

```
FText UPCGEditorGraphNodeReroute::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584345)

Комментарий исходника

```
~Begin UEdGraphNode interface
```

<a id="sym-584377"></a>

## UPCGEditorGraphNodeReroute::ShouldOverridePinNames

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 21 · prototype

```
bool UPCGEditorGraphNodeReroute::ShouldOverridePinNames() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584346)

<a id="sym-584378"></a>

## UPCGEditorGraphNodeReroute::GetPinNameOverride

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 22 · prototype

```
FText UPCGEditorGraphNodeReroute::GetPinNameOverride(const UEdGraphPin & Pin) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584347)

<a id="sym-584379"></a>

## UPCGEditorGraphNodeReroute::CanSplitPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 23 · prototype

```
bool UPCGEditorGraphNodeReroute::CanSplitPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584348)

<a id="sym-584380"></a>

## UPCGEditorGraphNodeReroute::ShouldDrawNodeAsControlPointOnly

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 24 · prototype

```
bool UPCGEditorGraphNodeReroute::ShouldDrawNodeAsControlPointOnly(int32 & OutInputPinIndex,int32 & OutOutputPinIndex) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584349)

<a id="sym-584381"></a>

## UPCGEditorGraphNodeReroute::GetTooltipText

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 25 · prototype

```
FText UPCGEditorGraphNodeReroute::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584350)

<a id="sym-584382"></a>

## UPCGEditorGraphNodeReroute::GetPassThroughPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 26 · prototype

```
UEdGraphPin * UPCGEditorGraphNodeReroute::GetPassThroughPin(const UEdGraphPin * FromPin) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584351)

<a id="sym-584383"></a>

## UPCGEditorGraphNodeReroute::CreateVisualWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 27 · prototype

```
TSharedPtr<SGraphNode> UPCGEditorGraphNodeReroute::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0585.md#sym-584352)

<a id="sym-584384"></a>

## UPCGEditorGraphNodeReroute::GetInputPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 30 · prototype

```
UEdGraphPin * UPCGEditorGraphNodeReroute::GetInputPin() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584353)

<a id="sym-584385"></a>

## UPCGEditorGraphNodeReroute::GetOutputPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 31 · prototype

```
UEdGraphPin * UPCGEditorGraphNodeReroute::GetOutputPin() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584354)

<a id="sym-584386"></a>

## UPCGEditorGraphNodeNamedRerouteBase::GetNodeTitle

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 41 · prototype

```
FText UPCGEditorGraphNodeNamedRerouteBase::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584355)

Комментарий исходника

```
~Begin UEdGraphNode interface
```

<a id="sym-584387"></a>

## UPCGEditorGraphNodeNamedRerouteBase::CreateVisualWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 42 · prototype

```
TSharedPtr<SGraphNode> UPCGEditorGraphNodeNamedRerouteBase::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0585.md#sym-584356)

<a id="sym-584388"></a>

## UPCGEditorGraphNodeNamedRerouteBase::OnValidateNodeTitle

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 46 · prototype

```
bool UPCGEditorGraphNodeNamedRerouteBase::OnValidateNodeTitle(const FText & NewName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0585.md#sym-584357)

Комментарий исходника

```
~Begin UPCGEditorGraphNode interface
```

<a id="sym-584389"></a>

## UPCGEditorGraphNodeNamedRerouteUsage::OnRenameNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 57 · prototype

```
void UPCGEditorGraphNodeNamedRerouteUsage::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0585.md#sym-584358)

<a id="sym-584390"></a>

## UPCGEditorGraphNodeNamedRerouteUsage::InheritRename

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 59 · prototype

```
void UPCGEditorGraphNodeNamedRerouteUsage::InheritRename(const FString & NewName)
```

[Разбор связанной реализации](symbols-0585.md#sym-584360)

<a id="sym-584391"></a>

## UPCGEditorGraphNodeNamedRerouteUsage::RebuildEdgesFromPins_Internal

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 62 · prototype

```
void UPCGEditorGraphNodeNamedRerouteUsage::RebuildEdgesFromPins_Internal()
```

[Разбор связанной реализации](symbols-0585.md#sym-584365)

<a id="sym-584392"></a>

## UPCGEditorGraphNodeNamedRerouteUsage::CanPickColor

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 63 · function

```
bool UPCGEditorGraphNodeNamedRerouteUsage::CanPickColor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-584393"></a>

## UPCGEditorGraphNodeNamedRerouteUsage::GetPinFriendlyName

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 64 · prototype

```
FText UPCGEditorGraphNodeNamedRerouteUsage::GetPinFriendlyName(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584361)

<a id="sym-584394"></a>

## UPCGEditorGraphNodeNamedRerouteUsage::ApplyToDeclarationNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 66 · prototype

```
void UPCGEditorGraphNodeNamedRerouteUsage::ApplyToDeclarationNode(TFunctionRef<void (UPCGEditorGraphNodeNamedRerouteDeclaration *)> Action) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584362)

<a id="sym-584395"></a>

## UPCGEditorGraphNodeNamedRerouteDeclaration::PostPaste

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 76 · prototype

```
void UPCGEditorGraphNodeNamedRerouteDeclaration::PostPaste()
```

[Разбор связанной реализации](symbols-0585.md#sym-584373)

Комментарий исходника

```
~Begin UPCGEditorGraphNodeBase interface
```

<a id="sym-584396"></a>

## UPCGEditorGraphNodeNamedRerouteDeclaration::OnRenameNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 80 · prototype

```
void UPCGEditorGraphNodeNamedRerouteDeclaration::OnRenameNode(const FString & NewName)
```

[Разбор связанной реализации](symbols-0585.md#sym-584363)

Комментарий исходника

```
~Begin UPCGEditorGraphNode interface
```

<a id="sym-584397"></a>

## UPCGEditorGraphNodeNamedRerouteDeclaration::GenerateNodeName

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 83 · prototype

```
FString UPCGEditorGraphNodeNamedRerouteDeclaration::GenerateNodeName(const UPCGNode * FromNode,FName FromPinName)
```

[Разбор связанной реализации](symbols-0585.md#sym-584370)

<a id="sym-584398"></a>

## UPCGEditorGraphNodeNamedRerouteDeclaration::FixNodeNameCollision

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 84 · prototype

```
void UPCGEditorGraphNodeNamedRerouteDeclaration::FixNodeNameCollision()
```

[Разбор связанной реализации](symbols-0585.md#sym-584374)

<a id="sym-584399"></a>

## UPCGEditorGraphNodeNamedRerouteDeclaration::GetPinFriendlyName

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 87 · prototype

```
FText UPCGEditorGraphNodeNamedRerouteDeclaration::GetPinFriendlyName(const UPCGPin * InPin) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584366)

<a id="sym-584400"></a>

## UPCGEditorGraphNodeNamedRerouteDeclaration::OnColorPicked

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 88 · prototype

```
void UPCGEditorGraphNodeNamedRerouteDeclaration::OnColorPicked(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-0585.md#sym-584371)

<a id="sym-584401"></a>

## UPCGEditorGraphNodeNamedRerouteDeclaration::ReconstructNodeOnChange

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 89 · prototype

```
void UPCGEditorGraphNodeNamedRerouteDeclaration::ReconstructNodeOnChange()
```

[Разбор связанной реализации](symbols-0585.md#sym-584368)

<a id="sym-584402"></a>

## UPCGEditorGraphNodeNamedRerouteDeclaration::ApplyToUsageNodes

Plugins/PCG/Source/PCGEditor/Private/Nodes/PCGEditorGraphNodeReroute.h, строка 91 · prototype

```
void UPCGEditorGraphNodeNamedRerouteDeclaration::ApplyToUsageNodes(TFunctionRef<void (UPCGEditorGraphNodeNamedRerouteUsage *)> Action)
```

[Разбор связанной реализации](symbols-0585.md#sym-584367)

<a id="sym-584403"></a>

## SPCGEditorGraphNode::Construct

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 57 · function

```
void SPCGEditorGraphNode::Construct(const FArguments & InArgs,UPCGEditorGraphNodeBase * InNode)
```

AST · строки 57–86

```
62 Записывает в TitleBorderMargin.Right значение 4.0f
64 Записывает в GraphNode значение InNode
65 Записывает в PCGEditorGraphNode значение InNode
67 Если (InNode)
69   Вызывает InNode->OnNodeChangedDelegate.BindSP(this, &SPCGEditorGraphNode::OnNodeChanged)
70   Вызывает InNode->OnRequestPinRenameDelegate.BindSP(this, &SPCGEditorGraphNode::OnRequestPinRename)
75 Записывает в GPUUploadIndicatorWidget значение SNew(SImage) .Image(FPCGEditorStyle::Get().GetBrush(TEXT("PCG.NodeOverlay.GPUUpload"))) .ToolTipText(LOCTEXT("GPUUploadTooltip", "One or more outputs of this node were uploaded from the CPU to the GPU. Uploads are often expensive and should be minimized."))
80 Записывает в GPUReadbackIndicatorWidget значение SNew(SImage) .Image(FPCGEditorStyle::Get().GetBrush(TEXT("PCG.NodeOverlay.GPUReadback"))) .ToolTipText(LOCTEXT("GPUReadbackTooltip", "One or more inputs of this node were read back form the GPU to the CPU. Readbacks are often expensive and should be minimized."))
85 Вызывает UpdateGraphNode()
```

<a id="sym-584404"></a>

## SPCGEditorGraphNode::CreateDynamicPinButton

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 88 · function

```
void SPCGEditorGraphNode::CreateDynamicPinButton(EPCGPinDirection Direction)
```

AST · строки 88–139

```
90 Объявляет — const bool bIsInput = (Direction == EPCGPinDirection::Input);
91 Объявляет — const FText TooltipText = bIsInput ? LOCTEXT("AddInputPinTooltip", "Add a dynamic input pin") : LOCTEXT("AddOutputPinTooltip", "Add a dynamic output pin");
94 Объявляет — const TSharedRef<SWidget> Icon = SNew(SImage).Image(FAppStyle::GetBrush(TEXT("Icons.PlusCircle")));
95 Объявляет — const TSharedRef<SWidget> Text = SNew(STextBlock).Text(LOCTEXT("AddPin", "Add Pin")).ColorAndOpacity(FLinearColor::White);
98 Объявляет — TSharedRef<SHorizontalBox> ButtonContent = SNew(SHorizontalBox);
100 Операция — ButtonContent->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ bIsInput ? Icon : Text ]
107 Операция — ButtonContent->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(bIsInput ? FMargin(0, 0, 7, 0) : FMargin(7, 0, 0, 0)) [ bIsInput ? Text : Icon ]
115 Объявляет — TSharedRef<SButton> AddPinButton = SNew(SButton) .ContentPadding(0) .ButtonStyle(FAppStyle::Get(), "NoBorder") .OnClicked_Lambda([this, Direction]() { return OnAddDynamicPin(Direction); }) .IsEnabled(this, &SGraphNode::IsNodeEditable) .ToolTipText(TooltipText) .Visibility_Lambda([this, Direction]() { return IsDynamicPinButtonVisible(Direction); }) [ ButtonContent ];
126 Вызывает AddPinButton->SetCursor(EMouseCursor::Hand)
128 Объявляет — FMargin AddPinPadding = bIsInput ? Settings->GetInputPinPadding() : Settings->GetOutputPinPadding();
129 Обновляет AddPinPadding.Top операцией += с 6.0f
131 Объявляет — TSharedPtr<SVerticalBox> TargetBox = bIsInput ? LeftNodeBox : RightNodeBox;
132 Операция — TargetBox->AddSlot() .AutoHeight() .VAlign(VAlign_Bottom) .Padding(AddPinPadding) [ AddPinButton ]
```

<a id="sym-584405"></a>

## SPCGEditorGraphNode::CreateDynamicPinButton::__anon598b091e0102

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 118 · function

```
SPCGEditorGraphNode::CreateDynamicPinButton::__anon598b091e0102()
```

Лямбда AST · строки 118–118

```
118 Захват лямбды — [this, Direction]
118 Возвращает OnAddDynamicPin(Direction)
```

<a id="sym-584406"></a>

## SPCGEditorGraphNode::CreateDynamicPinButton::__anon598b091e0202

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 121 · function

```
SPCGEditorGraphNode::CreateDynamicPinButton::__anon598b091e0202()
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — [this, Direction]
121 Возвращает IsDynamicPinButtonVisible(Direction)
```

<a id="sym-584407"></a>

## SPCGEditorGraphNode::OnAddDynamicPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 141 · function

```
FReply SPCGEditorGraphNode::OnAddDynamicPin(const EPCGPinDirection Direction)
```

AST · строки 141–146

```
143 Вызывает check(PCGEditorGraphNode)
144 Вызывает PCGEditorGraphNode->OnUserAddDynamicPin(Direction)
145 Возвращает FReply::Handled()
```

<a id="sym-584408"></a>

## SPCGEditorGraphNode::IsDynamicPinButtonVisible

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 148 · function

```
EVisibility SPCGEditorGraphNode::IsDynamicPinButtonVisible(const EPCGPinDirection Direction) const
```

AST · строки 148–158

```
150 Если (!PCGEditorGraphNode || !PCGEditorGraphNode->IsNodeEnabled() || SGraphNode::IsAddPinButtonVisible() != EVisibility::Visible)
152   Возвращает EVisibility::Hidden
155 Объявляет — const bool bCanAdd = PCGEditorGraphNode->CanUserAddRemoveDynamicPins(Direction);
157 Возвращает bCanAdd ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-584409"></a>

## SPCGEditorGraphNode::OnRequestPinRename

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 160 · function

```
void SPCGEditorGraphNode::OnRequestPinRename(UEdGraphPin * InPin)
```

AST · строки 160–169

```
162 Если (const TSharedPtr<SGraphPin> PinWidget = FindWidgetForPin(InPin))
164   Если (SPCGEditorGraphNodePin* PCGPin = static_cast<SPCGEditorGraphNodePin*>(PinWidget.Get()))
166     Вызывает PCGPin->EnterLabelEditMode()
```

<a id="sym-584410"></a>

## SPCGEditorGraphNode::CreateNodeToolButtonWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 171 · function

```
TSharedRef<SWidget> SPCGEditorGraphNode::CreateNodeToolButtonWidget()
```

AST · строки 171–236

```
173 Объявляет — const FSlateIcon InteractIcon = FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), PCGEditorStyleConstants::Node_ToolStart);
174 Возвращает SNew(SBox) .Padding(0, 0, 0, 0) .HAlign(HAlign_Right) .Visibility_Lambda([this]() { if (!PCGEditorGraphNode || !PCGEditorGraphNode->IsInteractiveNode()) { return EVisibility::Collapsed; } const UPCGSettings* NodeSettings = PCGEditorGraphNode->GetSettings(); return (NodeSettings && NodeSettings->GetNodeToolStartBehaviour() == EPCGNodeToolStartBehavior::OnToolStartButton) ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("ViewportInteractButtonTooltip", "Click for viewport interaction")) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox")) .IsFocusable(false) .Padding(0.0f) .IsChecked_Lambda([this]() { if (const UPCGSettings* PCGSettings = PCGEditorGraphNode->GetSettings()) { return PCGSettings->IsNodeToolActive() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda( [this](ECheckBoxState State) { UPCGEditorGraph* const PCGEditorGraph = Cast<UPCGEditorGraph>(PCGEditorGraphNode->GetGraph()); if (!PCGEditorGraph) { return; } UPCGGraph* const PCGGraph = PCGEditorGraph->GetPCGGraph(); if (!PCGGraph) { return; } if (const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorGraph->GetEditor().Pin()) { if (State == ECheckBoxState::Checked) { PCGEditor->OnNodeToolStarted(PCGEditorGraphNode); } else if (State == ECheckBoxState::Unchecked) { PCGEditor->OnNodeToolEnded(PCGEditorGraphNode); } } }) [ SNew(SImage) .Image(InteractIcon.GetIcon()) .DesiredSizeOverride(FVector2D(PCGEditorGraphNode::TitleButtonIconSize, PCGEditorGraphNode::TitleButtonIconSize)) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-584411"></a>

## SPCGEditorGraphNode::CreateNodeToolButtonWidget::__anon598b091e0302

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 178 · function

```
SPCGEditorGraphNode::CreateNodeToolButtonWidget::__anon598b091e0302()
```

Лямбда AST · строки 178–186

```
177 Захват лямбды — [this]
179 Если (!PCGEditorGraphNode || !PCGEditorGraphNode->IsInteractiveNode())
181   Возвращает EVisibility::Collapsed
184 Объявляет — const UPCGSettings* NodeSettings = PCGEditorGraphNode->GetSettings();
185 Возвращает (NodeSettings && NodeSettings->GetNodeToolStartBehaviour() == EPCGNodeToolStartBehavior::OnToolStartButton) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-584412"></a>

## SPCGEditorGraphNode::CreateNodeToolButtonWidget::__anon598b091e0402

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 194 · function

```
SPCGEditorGraphNode::CreateNodeToolButtonWidget::__anon598b091e0402()
```

Лямбда AST · строки 194–200

```
193 Захват лямбды — [this]
195 Если (const UPCGSettings* PCGSettings = PCGEditorGraphNode->GetSettings())
197   Возвращает PCGSettings->IsNodeToolActive() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
199 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-584413"></a>

## SPCGEditorGraphNode::CreateNodeToolButtonWidget::__anon598b091e0502

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 203 · function

```
SPCGEditorGraphNode::CreateNodeToolButtonWidget::__anon598b091e0502(ECheckBoxState State)
```

Лямбда AST · строки 203–227

```
202 Захват лямбды — [this]
204 Объявляет — UPCGEditorGraph* const PCGEditorGraph = Cast<UPCGEditorGraph>(PCGEditorGraphNode->GetGraph());
205 Если (!PCGEditorGraph)
207   Завершает вызов без значения
210 Объявляет — UPCGGraph* const PCGGraph = PCGEditorGraph->GetPCGGraph();
211 Если (!PCGGraph)
213   Завершает вызов без значения
216 Если (const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorGraph->GetEditor().Pin())
218   Если (State == ECheckBoxState::Checked)
220     Вызывает PCGEditor->OnNodeToolStarted(PCGEditorGraphNode)
222   Иначе
222     Если (State == ECheckBoxState::Unchecked)
224       Вызывает PCGEditor->OnNodeToolEnded(PCGEditorGraphNode)
```

<a id="sym-584414"></a>

## SPCGEditorGraphNode::CreateDataOverrideButton

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 238 · function

```
TSharedRef<SWidget> SPCGEditorGraphNode::CreateDataOverrideButton() const
```

AST · строки 238–293

```
240 Объявляет — const FSlateIcon DataOverrideIcon = FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), PCGEditorStyleConstants::Node_DataOverride);
242 Объявляет — const TAttribute<EVisibility> ButtonVisibility = TAttribute<EVisibility>::CreateLambda([this]() { return (PCGEditorGraphNode && PCGEditorGraphNode->GetHasDefinedOverrides()) ? EVisibility::Visible : EVisibility::Collapsed; });
247 Объявляет — const TAttribute<FSlateColor> ColorAttribute = TAttribute<FSlateColor>::CreateLambda([this]() -> FSlateColor { return (PCGEditorGraphNode && PCGEditorGraphNode->GetHasOrphanedOverrides()) ? FSlateColor(PCGEditorGraphNode::OrphanedOverrideButtonColor) : FSlateColor(FLinearColor::White); });
252 Возвращает SNew(SCheckBox) .Visibility(ButtonVisibility) .ToolTipText_Lambda([this]() -> FText { if (PCGEditorGraphNode && PCGEditorGraphNode->GetHasOrphanedOverrides()) { return LOCTEXT("DataOverrideOrphanedTooltip", "There are orphaned overrides. Open Data Overrides for this node."); } else { return LOCTEXT("DataOverrideTooltip", "Open Data Overrides for this node."); } }) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox")) .IsFocusable(false) .Padding(0.0f) .IsChecked_Lambda([]() { return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { if (State != ECheckBoxState::Checked || !PCGEditorGraphNode) { return; } const UPCGEditorGraph* PCGEditorGraph = Cast<UPCGEditorGraph>(PCGEditorGraphNode->GetGraph()); if (!PCGEditorGraph) { return; } if (const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorGraph->GetEditor().Pin()) { PCGEditor->OpenDataOverridesAndInspect(PCGEditorGraphNode); } }) [ SNew(SImage) .Image(DataOverrideIcon.GetIcon()) .DesiredSizeOverride(FVector2D(PCGEditorGraphNode::TitleButtonIconSize, PCGEditorGraphNode::TitleButtonIconSize)) .ColorAndOpacity(ColorAttribute) ]
```

<a id="sym-584415"></a>

## SPCGEditorGraphNode::CreateDataOverrideButton::__anon598b091e0602

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 243 · function

```
SPCGEditorGraphNode::CreateDataOverrideButton::__anon598b091e0602()
```

Лямбда AST · строки 243–245

```
242 Захват лямбды — [this]
244 Возвращает (PCGEditorGraphNode && PCGEditorGraphNode->GetHasDefinedOverrides()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-584416"></a>

## SPCGEditorGraphNode::CreateDataOverrideButton::__anon598b091e0702

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 248 · function

```
FSlateColor SPCGEditorGraphNode::CreateDataOverrideButton::__anon598b091e0702()
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — [this]
249 Возвращает (PCGEditorGraphNode && PCGEditorGraphNode->GetHasOrphanedOverrides()) ? FSlateColor(PCGEditorGraphNode::OrphanedOverrideButtonColor) : FSlateColor(FLinearColor::White)
```

<a id="sym-584417"></a>

## SPCGEditorGraphNode::CreateDataOverrideButton::__anon598b091e0802

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 255 · function

```
FText SPCGEditorGraphNode::CreateDataOverrideButton::__anon598b091e0802()
```

Лямбда AST · строки 255–264

```
254 Захват лямбды — [this]
256 Если (PCGEditorGraphNode && PCGEditorGraphNode->GetHasOrphanedOverrides())
258   Возвращает LOCTEXT("DataOverrideOrphanedTooltip", "There are orphaned overrides. Open Data Overrides for this node.")
260 Иначе
262   Возвращает LOCTEXT("DataOverrideTooltip", "Open Data Overrides for this node.")
```

<a id="sym-584418"></a>

## SPCGEditorGraphNode::CreateDataOverrideButton::__anon598b091e0902

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 268 · function

```
SPCGEditorGraphNode::CreateDataOverrideButton::__anon598b091e0902()
```

Лямбда AST · строки 268–268

```
268 Захват лямбды — []
268 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-584419"></a>

## SPCGEditorGraphNode::CreateDataOverrideButton::__anon598b091e0a02

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 270 · function

```
SPCGEditorGraphNode::CreateDataOverrideButton::__anon598b091e0a02(ECheckBoxState State)
```

Лямбда AST · строки 270–286

```
269 Захват лямбды — [this]
271 Если (State != ECheckBoxState::Checked || !PCGEditorGraphNode)
273   Завершает вызов без значения
276 Объявляет — const UPCGEditorGraph* PCGEditorGraph = Cast<UPCGEditorGraph>(PCGEditorGraphNode->GetGraph());
277 Если (!PCGEditorGraph)
279   Завершает вызов без значения
282 Если (const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorGraph->GetEditor().Pin())
284   Вызывает PCGEditor->OpenDataOverridesAndInspect(PCGEditorGraphNode)
```

<a id="sym-584420"></a>

## SPCGEditorGraphNode::CreateManualEditButton

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 295 · function

```
TSharedRef<SWidget> SPCGEditorGraphNode::CreateManualEditButton() const
```

AST · строки 295–358

```
297 Объявляет — const FSlateIcon ManualEditIcon = FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), PCGEditorStyleConstants::Node_ManualEdit);
299 Объявляет — const TAttribute<EVisibility> ButtonVisibility = TAttribute<EVisibility>::CreateLambda([this]() { if (!PCGEditorGraphNode) { return EVisibility::Collapsed; } const UPCGNode* PCGNode = PCGEditorGraphNode->GetPCGNode(); const UPCGSettingsInterface* SettingsInterface = PCGNode ? PCGNode->GetSettingsInterface() : nullptr; if (!SettingsInterface || (!SettingsInterface->IsMarkedForManualEditing() && !SettingsInterface->IsTemporaryManualEditingEnabled())) { return EVisibility::Collapsed; } const UPCGEditorGraph* PCGEditorGraph = Cast<UPCGEditorGraph>(PCGEditorGraphNode->GetGraph()); const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorGraph ? PCGEditorGraph->GetEditor().Pin() : nullptr; if (!PCGEditor.IsValid() || !Cast<UPCGComponent>(PCGEditor->GetPCGSourceBeingInspected())) { return EVisibility::Collapsed; } return EVisibility::Visible; });
323 Объявляет — const TAttribute<FSlateColor> ColorAttribute = TAttribute<FSlateColor>::CreateLambda([this]() -> FSlateColor { const UPCGNode* PCGNode = PCGEditorGraphNode ? PCGEditorGraphNode->GetPCGNode() : nullptr; const UPCGSettingsInterface* SettingsInterface = PCGNode ? PCGNode->GetSettingsInterface() : nullptr; return (SettingsInterface && SettingsInterface->IsTemporaryManualEditingEnabled()) ? FSlateColor(PCGEditorGraphNode::TemporaryManualEditButtonColor) : FSlateColor(FLinearColor::White); });
330 Возвращает SNew(SCheckBox) .Visibility(ButtonVisibility) .ToolTipText(LOCTEXT("ManualEditTooltip", "Select parent actor and focus viewport.")) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox")) .IsFocusable(false) .Padding(0.0f) .IsChecked_Lambda([]() { return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { if (State != ECheckBoxState::Checked || !PCGEditorGraphNode) { return; } const UPCGEditorGraph* PCGEditorGraph = Cast<UPCGEditorGraph>(PCGEditorGraphNode->GetGraph()); const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorGraph ? PCGEditorGraph->GetEditor().Pin() : nullptr; if (PCGEditor.IsValid()) { PCGEditor->FocusOwningActorInLevelViewport(); PCGEditor->SelectManualEditNode(PCGEditorGraphNode); } }) [ SNew(SImage) .Image(ManualEditIcon.GetIcon()) .DesiredSizeOverride(FVector2D(PCGEditorGraphNode::TitleButtonIconSize, PCGEditorGraphNode::TitleButtonIconSize)) .ColorAndOpacity(ColorAttribute) ]
```

<a id="sym-584421"></a>

## SPCGEditorGraphNode::CreateManualEditButton::__anon598b091e0b02

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 300 · function

```
SPCGEditorGraphNode::CreateManualEditButton::__anon598b091e0b02()
```

Лямбда AST · строки 300–321

```
299 Захват лямбды — [this]
301 Если (!PCGEditorGraphNode)
303   Возвращает EVisibility::Collapsed
306 Объявляет — const UPCGNode* PCGNode = PCGEditorGraphNode->GetPCGNode();
307 Объявляет — const UPCGSettingsInterface* SettingsInterface = PCGNode ? PCGNode->GetSettingsInterface() : nullptr;
308 Если (!SettingsInterface || (!SettingsInterface->IsMarkedForManualEditing() && !SettingsInterface->IsTemporaryManualEditingEnabled()))
310   Возвращает EVisibility::Collapsed
313 Объявляет — const UPCGEditorGraph* PCGEditorGraph = Cast<UPCGEditorGraph>(PCGEditorGraphNode->GetGraph());
314 Объявляет — const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorGraph ? PCGEditorGraph->GetEditor().Pin() : nullptr;
315 Если (!PCGEditor.IsValid() || !Cast<UPCGComponent>(PCGEditor->GetPCGSourceBeingInspected()))
317   Возвращает EVisibility::Collapsed
320 Возвращает EVisibility::Visible
```

<a id="sym-584422"></a>

## SPCGEditorGraphNode::CreateManualEditButton::__anon598b091e0c02

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 324 · function

```
FSlateColor SPCGEditorGraphNode::CreateManualEditButton::__anon598b091e0c02()
```

Лямбда AST · строки 324–328

```
323 Захват лямбды — [this]
325 Объявляет — const UPCGNode* PCGNode = PCGEditorGraphNode ? PCGEditorGraphNode->GetPCGNode() : nullptr;
326 Объявляет — const UPCGSettingsInterface* SettingsInterface = PCGNode ? PCGNode->GetSettingsInterface() : nullptr;
327 Возвращает (SettingsInterface && SettingsInterface->IsTemporaryManualEditingEnabled()) ? FSlateColor(PCGEditorGraphNode::TemporaryManualEditButtonColor) : FSlateColor(FLinearColor::White)
```

<a id="sym-584423"></a>

## SPCGEditorGraphNode::CreateManualEditButton::__anon598b091e0d02

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 336 · function

```
SPCGEditorGraphNode::CreateManualEditButton::__anon598b091e0d02()
```

Лямбда AST · строки 336–336

```
336 Захват лямбды — []
336 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-584424"></a>

## SPCGEditorGraphNode::CreateManualEditButton::__anon598b091e0e02

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 338 · function

```
SPCGEditorGraphNode::CreateManualEditButton::__anon598b091e0e02(ECheckBoxState State)
```

Лямбда AST · строки 338–351

```
337 Захват лямбды — [this]
339 Если (State != ECheckBoxState::Checked || !PCGEditorGraphNode)
341   Завершает вызов без значения
344 Объявляет — const UPCGEditorGraph* PCGEditorGraph = Cast<UPCGEditorGraph>(PCGEditorGraphNode->GetGraph());
345 Объявляет — const TSharedPtr<FPCGEditor> PCGEditor = PCGEditorGraph ? PCGEditorGraph->GetEditor().Pin() : nullptr;
346 Если (PCGEditor.IsValid())
348   Вызывает PCGEditor->FocusOwningActorInLevelViewport()
349   Вызывает PCGEditor->SelectManualEditNode(PCGEditorGraphNode)
```

<a id="sym-584425"></a>

## SPCGEditorGraphNode::UpdateGraphNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 360 · function

```
void SPCGEditorGraphNode::UpdateGraphNode()
```

AST · строки 360–373

```
362 Вызывает SGraphNode::UpdateGraphNode()
364 Если (PCGEditorGraphNode->CanUserAddRemoveDynamicPins(EPCGPinDirection::Input))
366   Вызывает CreateDynamicPinButton(EPCGPinDirection::Input)
369 Если (PCGEditorGraphNode->CanUserAddRemoveDynamicPins(EPCGPinDirection::Output))
371   Вызывает CreateDynamicPinButton(EPCGPinDirection::Output)
```

<a id="sym-584426"></a>

## SPCGEditorGraphNode::GetNodeBodyBrush

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 375 · function

```
const FSlateBrush * SPCGEditorGraphNode::GetNodeBodyBrush() const
```

AST · строки 375–386

```
377 Объявляет — const bool bNeedsTint = PCGEditorGraphNode && PCGEditorGraphNode->GetPCGNode() && PCGEditorGraphNode->GetPCGNode()->IsInstance();
378 Если (bNeedsTint)
380   Возвращает FAppStyle::GetBrush("Graph.Node.TintedBody")
382 Иначе
384   Возвращает FAppStyle::GetBrush("Graph.Node.Body")
```

<a id="sym-584427"></a>

## SPCGEditorGraphNode::CreateTitleWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 388 · function

```
TSharedRef<SWidget> SPCGEditorGraphNode::CreateTitleWidget(TSharedPtr<SNodeTitle> InNodeTitle)
```

AST · строки 388–412

```
391 Объявляет — const bool bIsInstanceNode = (PCGEditorGraphNode && PCGEditorGraphNode->GetPCGNode() && PCGEditorGraphNode->GetPCGNode()->IsInstance());
393 Объявляет — TSharedRef<SBox> ReturnWidget = SNew(SBox) .Padding(0, 0, 10.0f, 0) [ SAssignNew(InlineEditableText, SInlineEditableTextBlock) .Style(FPCGEditorStyle::Get(), bIsInstanceNode ? "PCG.Node.InstancedNodeTitleInlineEditableText" : "PCG.Node.NodeTitleInlineEditableText") .Text(InNodeTitle.Get(), &SNodeTitle::GetHeadTitle) .OnVerifyTextChanged(this, &SPCGEditorGraphNode::OnVerifyNameTextChanged) .OnTextCommitted(this, &SPCGEditorGraphNode::OnNameTextCommited) .IsReadOnly(this, &SPCGEditorGraphNode::IsNameReadOnly) .IsSelected(this, &SPCGEditorGraphNode::IsSelectedExclusively) .MultiLine(false) .MaximumLength(UPCGEditorGraphNode::MaxNodeNameCharacterCount) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .DelayedLeftClickEntersEditMode(false) ];
409 Вызывает InlineEditableText->SetColorAndOpacity(TAttribute<FLinearColor>::Create(TAttribute<FLinearColor>::FGetter::CreateSP(this, &SPCGEditorGraphNode::GetNodeTitleTextColor)))
411 Возвращает ReturnWidget
```

<a id="sym-584428"></a>

## SPCGEditorGraphNode::CreateTitleRightWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 414 · function

```
TSharedRef<SWidget> SPCGEditorGraphNode::CreateTitleRightWidget()
```

AST · строки 414–444

```
416 Если (!PCGEditorGraphNode)
418   Возвращает SGraphNode::CreateTitleRightWidget()
421 Возвращает SNew(SBox) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ CreateDataOverrideButton() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ CreateManualEditButton() ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) [ CreateNodeToolButtonWidget() ] ]
```

<a id="sym-584429"></a>

## SPCGEditorGraphNode::CreatePinWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 446 · function

```
TSharedPtr<SGraphPin> SPCGEditorGraphNode::CreatePinWidget(UEdGraphPin * InPin) const
```

AST · строки 446–528

```
448 Объявляет — const UPCGNode* PCGNode = PCGEditorGraphNode ? PCGEditorGraphNode->GetPCGNode() : nullptr;
449 Объявляет — UPCGSettings* NodeSettings = PCGNode ? PCGNode->GetSettings() : nullptr;
451 Объявляет — const bool bIsRenameable = PCGEditorGraphNode && PCGEditorGraphNode->CanUserRenameDynamicPin(InPin);
454 Если (!bIsRenameable && InPin && NodeSettings && NodeSettings->Implements<UPCGSettingsDefaultValueProvider>())
456   Объявляет — const IPCGSettingsDefaultValueProvider* DefaultValueInterface = CastChecked<IPCGSettingsDefaultValueProvider>(NodeSettings);
457   Объявляет — const bool bDefaultIsEnabled = DefaultValueInterface->DefaultValuesAreEnabled();
458   Объявляет — const bool bDefaultIsActivated = DefaultValueInterface->IsPinDefaultValueActivated(InPin->PinName);
459   Объявляет — const bool bInputHasAnyConnections = InPin->HasAnyConnections();
460   Объявляет — const bool bIsInput = InPin->Direction == EGPD_Input;
462   Если (bDefaultIsEnabled && bDefaultIsActivated && (!bIsInput || !bInputHasAnyConnections))
465     Записывает в InPin->DefaultValue значение DefaultValueInterface->GetPinDefaultValueAsString(InPin->PinName)
468     Объявляет — TDelegate<void()> OnModify = FSimpleDelegate::CreateLambda([NodeSettingsPtr = TWeakObjectPtr(NodeSettings)] { if (NodeSettingsPtr.IsValid()) { NodeSettingsPtr.Pin()->Modify(); } });
476     Выбор ветви — switch (DefaultValueInterface->GetPinDefaultValueType(InPin->PinName))
478       Ветка EPCGMetadataTypes::Name
479       Ветка EPCGMetadataTypes::String
481         Объявляет — const EPCGSettingDefaultValueExtraFlags Flags = DefaultValueInterface->GetDefaultValueExtraFlags(InPin->PinName);
482         Объявляет — const bool bIsWide = EnumHasAnyFlags(Flags, EPCGSettingDefaultValueExtraFlags::WideText);
483         Объявляет — const bool bIsMultiLine = EnumHasAnyFlags(Flags, EPCGSettingDefaultValueExtraFlags::MultiLineText);
484         Возвращает SNew(SPCGEditorGraphPinString, InPin, MoveTemp(OnModify)) .MinDesiredBoxWidth(bIsWide ? 150.f : 60.f) .MaxDesiredBoxWidth(bIsWide ? 600.f : 200.f) .IsMultiline(bIsMultiLine) .OverflowPolicy(bIsMultiLine ? ETextOverflowPolicy::MultilineEllipsis : ETextOverflowPolicy::Ellipsis)
491       Ветка EPCGMetadataTypes::Float
492       Ветка EPCGMetadataTypes::Double
493         Возвращает SNew(SPCGEditorGraphPinNumSlider<double>, InPin, MoveTemp(OnModify))
494       Ветка EPCGMetadataTypes::Integer32
495         Возвращает SNew(SPCGEditorGraphPinNumSlider<int32>, InPin, MoveTemp(OnModify)) .MinDesiredBoxWidth(40.f)
497       Ветка EPCGMetadataTypes::Integer64
498         Возвращает SNew(SPCGEditorGraphPinNumSlider<int64>, InPin, MoveTemp(OnModify)) .MinDesiredBoxWidth(40.f)
500       Ветка EPCGMetadataTypes::Vector
501         Возвращает SNew(SPCGEditorGraphPinVectorSlider<FVector>, InPin, MoveTemp(OnModify))
502       Ветка EPCGMetadataTypes::Vector2
503         Возвращает SNew(SPCGEditorGraphPinVectorSlider<FVector2D>, InPin, MoveTemp(OnModify))
504       Ветка EPCGMetadataTypes::Vector4
505         Возвращает SNew(SPCGEditorGraphPinVectorSlider<FVector4>, InPin, MoveTemp(OnModify))
506       Ветка EPCGMetadataTypes::Rotator
507         Возвращает SNew(SPCGEditorGraphPinVectorSlider<FRotator>, InPin, MoveTemp(OnModify))
508       Ветка EPCGMetadataTypes::Boolean
509         Возвращает SNew(SPCGEditorGraphPinBool, InPin, MoveTemp(OnModify))
510       Ветка EPCGMetadataTypes::Quaternion
511         Возвращает SNew(SPCGEditorGraphPinQuaternion, InPin, MoveTemp(OnModify))
512       Ветка EPCGMetadataTypes::Transform
513         Возвращает SNew(SPCGEditorGraphPinTransform, InPin, MoveTemp(OnModify))
514       Ветка EPCGMetadataTypes::SoftObjectPath
515       Ветка EPCGMetadataTypes::SoftObject
516         Возвращает SNew(SPCGEditorGraphPinSoftObjectPath, InPin, MoveTemp(OnModify))
517       Ветка EPCGMetadataTypes::SoftClassPath
518       Ветка EPCGMetadataTypes::SoftClass
519         Возвращает SNew(SPCGEditorGraphPinSoftClassPath, InPin, MoveTemp(OnModify))
520       Ветка default
521         Выходит из ближайшего цикла или switch — break;
526 Возвращает SNew(SPCGEditorGraphNodePin, InPin) .IsRenameable(bIsRenameable)
```

<a id="sym-584430"></a>

## SPCGEditorGraphNode::CreatePinWidget::__anon598b091e0f02

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 469 · function

```
SPCGEditorGraphNode::CreatePinWidget::__anon598b091e0f02
```

Лямбда AST · строки 469–474

```
468 Захват лямбды — [NodeSettingsPtr = TWeakObjectPtr(NodeSettings)]
470 Если (NodeSettingsPtr.IsValid())
472   Вызывает NodeSettingsPtr.Pin()->Modify()
```

<a id="sym-584431"></a>

## SPCGEditorGraphNode::IsAddPinButtonVisible

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 530 · function

```
EVisibility SPCGEditorGraphNode::IsAddPinButtonVisible() const
```

Возвращает результат IsDynamicPinButtonVisible с аргументами EPCGPinDirection::Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–533

```
532 Возвращает IsDynamicPinButtonVisible(EPCGPinDirection::Input)
```

<a id="sym-584432"></a>

## SPCGEditorGraphNode::OnAddPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 535 · function

```
FReply SPCGEditorGraphNode::OnAddPin()
```

Возвращает результат OnAddDynamicPin с аргументами EPCGPinDirection::Input. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 535–538

```
537 Возвращает OnAddDynamicPin(EPCGPinDirection::Input)
```

<a id="sym-584433"></a>

## SPCGEditorGraphNode::CreateBelowPinControls

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 540 · function

```
void SPCGEditorGraphNode::CreateBelowPinControls(const TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 540–585

```
542 Объявляет — const UPCGSettings* NodeSettings = PCGEditorGraphNode->GetSettings();
543 Объявляет — TSharedPtr<FAssetThumbnailPool> ThumbnailPool = UThumbnailManager::Get().GetSharedThumbnailPool();
544 Если (!NodeSettings || !ThumbnailPool.IsValid())
546   Завершает вызов без значения
549 Если (TOptional<FPCGNodeThumbnailProxy> ThumbnailProxy = NodeSettings->GetNodeThumbnail(); ThumbnailProxy.IsSet())
551   Объявляет — TSharedPtr<FAssetThumbnail> NodeThumbnail;
553   Если (ThumbnailProxy->TextureSource.IsType<FSoftObjectPath>())
555     Объявляет — const FSoftObjectPath& Path = ThumbnailProxy->TextureSource.Get<FSoftObjectPath>();
556     Если (const FAssetData Asset = IAssetRegistry::Get()->GetAssetByObjectPath(Path); Asset.IsValid())
558       Записывает в NodeThumbnail значение MakeShared<FAssetThumbnail>(Asset, 64, 64, ThumbnailPool)
561   Иначе
561     Если (ensure(ThumbnailProxy->TextureSource.IsType<const UTexture*>()))
566   Если (NodeThumbnail.IsValid())
568     Объявляет — FAssetThumbnailConfig ThumbnailConfig;
569     Записывает в ThumbnailConfig.ThumbnailLabel значение EThumbnailLabel::AssetName
571     Операция — MainBox->AddSlot() .AutoHeight() .HAlign(HAlign_Center) .Padding(2) [ SNew(SBox) .MaxDesiredWidth(64) .MaxDesiredHeight(64) [ NodeThumbnail->MakeThumbnailWidget(ThumbnailConfig) ] ]
```

<a id="sym-584434"></a>

## SPCGEditorGraphNode::AddPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 587 · function

```
void SPCGEditorGraphNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

AST · строки 587–632

```
589 Вызывает check(PCGEditorGraphNode)
590 Объявляет — UPCGNode* PCGNode = PCGEditorGraphNode->GetPCGNode();
592 Если (PCGNode && PinToAdd->GetPinObj())
594   Объявляет — const bool bIsInPin = PinToAdd->GetPinObj()->Direction == EEdGraphPinDirection::EGPD_Input;
595   Объявляет — const FName& PinName = PinToAdd->GetPinObj()->PinName;
597   Если (UPCGPin* Pin = (bIsInPin ? PCGNode->GetInputPin(PinName) : PCGNode->GetOutputPin(PinName)))
599     Если (!ensure(Pin))
601       Завершает вызов без значения
604     Объявляет — const FPCGDataTypeIdentifier PinType = Pin->GetCurrentTypesID();
605     Объявляет — TTuple<const FSlateBrush*, const FSlateBrush*> PinBrushes = FPCGModule::GetConstDataTypeRegistry().GetPinIcons(PinType, Pin->Properties, bIsInPin);
608     Если (PinBrushes.Get<0>() == nullptr || PinBrushes.Get<1>() == nullptr)
610       Записывает в PinBrushes значение FPCGModule::GetConstDataTypeRegistry().GetPinIcons(FPCGDataTypeInfo::AsId(), Pin->Properties, bIsInPin)
613     Вызывает PinToAdd->SetCustomPinIcon(PinBrushes.Get<0>(), PinBrushes.Get<1>())
617 Вызывает SGraphNode::AddPin(PinToAdd)
621 Если (PinToAdd->GetDirection() == EEdGraphPinDirection::EGPD_Input)
623   Объявляет — const int LastIndex = LeftNodeBox->GetChildren()->Num() - 1;
624   Вызывает check(LastIndex >= 0)
626   Объявляет — SVerticalBox::FSlot& PinSlot = LeftNodeBox->GetSlot(LastIndex);
628   Объявляет — FMargin Margin = Settings->GetInputPinPadding();
629   Записывает в Margin.Left значение 0
630   Вызывает PinSlot.SetPadding(Margin)
```

<a id="sym-584435"></a>

## SPCGEditorGraphNode::GetOverlayWidgets

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 634 · function

```
TArray<FOverlayWidgetInfo> SPCGEditorGraphNode::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

AST · строки 634–659

```
636 Объявляет — TArray<FOverlayWidgetInfo> OverlayWidgets = SGraphNode::GetOverlayWidgets(bSelected, WidgetSize);
638 Если (UsesHiGenOverlay())
640   Вызывает AddHiGenOverlayWidget(OverlayWidgets)
643 Если (UsesGPUOverlay())
645   Вызывает AddGPUOverlayWidget(OverlayWidgets)
648 Если (PCGEditorGraphNode->GetTriggeredGPUUpload())
650   Вызывает AddGPUUploadWidget(OverlayWidgets)
653 Если (PCGEditorGraphNode->GetTriggeredGPUReadback())
655   Вызывает AddGPUReadbackWidget(OverlayWidgets)
658 Возвращает OverlayWidgets
```

<a id="sym-584436"></a>

## SPCGEditorGraphNode::GetOverlayBrushes

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 661 · function

```
void SPCGEditorGraphNode::GetOverlayBrushes(bool bSelected,const FVector2f & WidgetSize,TArray<FOverlayBrushInfo> & Brushes) const
```

AST · строки 661–710

```
663 Вызывает check(PCGEditorGraphNode)
666 Объявляет — float YOffsetLeft = PCGEditorGraphNode->GetTriggeredGPUReadback() ? PCGEditorGraphNode::OverlayIconSize : 0.0f;
668 Объявляет — float YOffsetRight = (UsesHiGenOverlay() ? PCGEditorGraphNode::OverlayIconSize + 2.0f : 0.0f) + (PCGEditorGraphNode->GetTriggeredGPUUpload() ? PCGEditorGraphNode::OverlayIconSize : 0.0f);
670 Объявляет — auto AddOverlayBrush = [&YOffsetLeft, &YOffsetRight, &Brushes, this](const FName& BrushName, bool bRightSide = false) { const FSlateBrush* Brush = FPCGEditorStyle::Get().GetBrush(BrushName); if (Brush) { float& YOffset = bRightSide ? YOffsetRight : YOffsetLeft; FOverlayBrushInfo BrushInfo; BrushInfo.Brush = Brush; BrushInfo.OverlayOffset = FVector2f(0.0f, YOffset) - Brush->GetImageSize() / 2.0f; if (bRightSide) { BrushInfo.OverlayOffset.X += GetDesiredSize().X; } Brushes.Add(BrushInfo); YOffset += Brush->GetImageSize().Y; } };
693 Если (PCGEditorGraphNode->IsCulledFromExecution())
695   Вызывает AddOverlayBrush(PCGEditorStyleConstants::Node_Overlay_Inactive)
698 Если (const UPCGNode* PCGNode = PCGEditorGraphNode->GetPCGNode())
700   Если (PCGNode->GetSettingsInterface() && PCGNode->GetSettingsInterface()->bDebug && UsesDebugBrush())
702     Вызывает AddOverlayBrush(TEXT("PCG.NodeOverlay.Debug"))
706 Если (PCGEditorGraphNode->GetInspected() && UsesInspectBrush())
708   Вызывает AddOverlayBrush(TEXT("PCG.NodeOverlay.Inspect"))
```

<a id="sym-584437"></a>

## SPCGEditorGraphNode::GetOverlayBrushes::__anon598b091e1002

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 671 · function

```
SPCGEditorGraphNode::GetOverlayBrushes::__anon598b091e1002(const FName& BrushName, bool bRightSide = false)
```

Лямбда AST · строки 671–691

```
670 Захват лямбды — [&YOffsetLeft, &YOffsetRight, &Brushes, this]
672 Объявляет — const FSlateBrush* Brush = FPCGEditorStyle::Get().GetBrush(BrushName);
674 Если (Brush)
676   Объявляет — float& YOffset = bRightSide ? YOffsetRight : YOffsetLeft;
678   Объявляет — FOverlayBrushInfo BrushInfo;
679   Записывает в BrushInfo.Brush значение Brush
680   Записывает в BrushInfo.OverlayOffset значение FVector2f(0.0f, YOffset) - Brush->GetImageSize() / 2.0f
682   Если (bRightSide)
684     Обновляет BrushInfo.OverlayOffset.X операцией += с GetDesiredSize().X
687   Вызывает Brushes.Add(BrushInfo)
689   Обновляет YOffset операцией += с Brush->GetImageSize().Y
```

<a id="sym-584438"></a>

## SPCGEditorGraphNode::OnNodeChanged

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 712 · function

```
void SPCGEditorGraphNode::OnNodeChanged()
```

AST · строки 712–725

```
717 Если (IsInGameThread())
719   Вызывает UpdateGraphNode()
721 Иначе
723   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this]() { UpdateGraphNode(); })
```

<a id="sym-584439"></a>

## SPCGEditorGraphNode::OnNodeChanged::__anon598b091e1102

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 723 · function

```
SPCGEditorGraphNode::OnNodeChanged::__anon598b091e1102()
```

Лямбда AST · строки 723–723

```
723 Захват лямбды — [this]
723 Вызывает UpdateGraphNode()
```

<a id="sym-584440"></a>

## SPCGEditorGraphNode::UsesHiGenOverlay

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 727 · function

```
bool SPCGEditorGraphNode::UsesHiGenOverlay() const
```

AST · строки 727–730

```
729 Возвращает PCGEditorGraphNode->GetInspectedGridSize() != PCGHiGenGrid::UninitializedGridSize() && PCGEditorGraphNode->IsNodeEnabled()
```

<a id="sym-584441"></a>

## SPCGEditorGraphNode::UsesGPUOverlay

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 732 · function

```
bool SPCGEditorGraphNode::UsesGPUOverlay() const
```

AST · строки 732–735

```
734 Возвращает PCGEditorGraphNode->GetSettings() && PCGEditorGraphNode->GetSettings()->ShouldExecuteOnGPU()
```

<a id="sym-584442"></a>

## SPCGEditorGraphNode::UsesInspectBrush

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 737 · function

```
bool SPCGEditorGraphNode::UsesInspectBrush() const
```

AST · строки 737–742

```
739 Объявляет — const UEdGraph* Graph = PCGEditorGraphNode->GetGraph();
740 Объявляет — const UPCGEditorGraphSchema* Schema = Graph ? Cast<UPCGEditorGraphSchema>(Graph->GetSchema()) : nullptr;
741 Возвращает Schema ? Schema->ShouldAddInspectBrushOnNode() : true
```

<a id="sym-584443"></a>

## SPCGEditorGraphNode::UsesDebugBrush

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 744 · function

```
bool SPCGEditorGraphNode::UsesDebugBrush() const
```

AST · строки 744–749

```
746 Объявляет — const UEdGraph* Graph = PCGEditorGraphNode->GetGraph();
747 Объявляет — const UPCGEditorGraphSchema* Schema = Graph ? Cast<UPCGEditorGraphSchema>(Graph->GetSchema()) : nullptr;
748 Возвращает Schema ? Schema->ShouldAddDebugBrushOnNode() : true
```

<a id="sym-584444"></a>

## SPCGEditorGraphNode::GetGridLabelColor

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 751 · function

```
FLinearColor SPCGEditorGraphNode::GetGridLabelColor(uint32 NodeGrid) const
```

AST · строки 751–807

```
753 Вызывает check(PCGEditorGraphNode)
755 Объявляет — EPCGHiGenGrid UnscaledGrid = EPCGHiGenGrid::Uninitialized;
757 Если (UPCGGraph* Graph = PCGEditorGraphNode->GetPCGNode() ? PCGEditorGraphNode->GetPCGNode()->GetGraph() : nullptr)
760   Записывает в UnscaledGrid значение PCGHiGenGrid::ScaledGridSizeToGrid(NodeGrid, Graph->GetGridSizeMultiplier())
762 Иначе
764   Записывает в UnscaledGrid значение PCGHiGenGrid::GridSizeToGrid(NodeGrid)
768 Выбор ветви — switch (UnscaledGrid)
770   Ветка EPCGHiGenGrid::Unbounded
771     Возвращает FColor(255, 255, 255, 255)
772   Ветка EPCGHiGenGrid::Grid4194304
773   Ветка EPCGHiGenGrid::Grid2097152
774   Ветка EPCGHiGenGrid::Grid1048576
775   Ветка EPCGHiGenGrid::Grid524288
776   Ветка EPCGHiGenGrid::Grid262144
777   Ветка EPCGHiGenGrid::Grid131072
778   Ветка EPCGHiGenGrid::Grid65536
779   Ветка EPCGHiGenGrid::Grid32768
780   Ветка EPCGHiGenGrid::Grid16384
781   Ветка EPCGHiGenGrid::Grid8192
782   Ветка EPCGHiGenGrid::Grid4096
783   Ветка EPCGHiGenGrid::Grid2048
784     Возвращает FColor(53, 60, 171, 255)
785   Ветка EPCGHiGenGrid::Grid1024
786     Возвращает FColor(31, 82, 210, 255)
787   Ветка EPCGHiGenGrid::Grid512
788     Возвращает FColor(16, 120, 217, 255)
789   Ветка EPCGHiGenGrid::Grid256
790     Возвращает FColor(8, 151, 208, 255)
791   Ветка EPCGHiGenGrid::Grid128
792     Возвращает FColor(9, 170, 188, 255)
793   Ветка EPCGHiGenGrid::Grid64
794     Возвращает FColor(64, 185, 150, 255)
795   Ветка EPCGHiGenGrid::Grid32
796     Возвращает FColor(144, 189, 114, 255)
797   Ветка EPCGHiGenGrid::Grid16
798     Возвращает FColor(207, 185, 89, 255)
799   Ветка EPCGHiGenGrid::Grid8
800     Возвращает FColor(252, 189, 61, 255)
801   Ветка EPCGHiGenGrid::Grid4
802     Возвращает FColor(243, 227, 28, 255)
803   Ветка default
804     Вызывает ensure(false)
805     Возвращает FLinearColor::White
```

<a id="sym-584445"></a>

## SPCGEditorGraphNode::AddHiGenOverlayWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 810 · function

```
void SPCGEditorGraphNode::AddHiGenOverlayWidget(TArray<FOverlayWidgetInfo> & OverlayWidgets) const
```

AST · строки 810–875

```
812 Вызывает check(PCGEditorGraphNode)
813 Вызывает check(UsesHiGenOverlay())
816 Объявляет — const uint32 InspectedGrid = PCGEditorGraphNode->GetInspectedGridSize();
817 Объявляет — const uint32 Grid = PCGEditorGraphNode->GetGenerationGridSize();
819 Объявляет — FText GenerationGridText;
821 Если (Grid == PCGHiGenGrid::UnboundedGridSize())
823   Записывает в GenerationGridText значение FText::FromString(TEXT("UB"))
825 Иначе
828   Записывает в GenerationGridText значение FText::AsNumber(Grid / 100, &FNumberFormattingOptions::DefaultNoGrouping())
831 Объявляет — FLinearColor Tint = FLinearColor::White;
832 Если (Grid != PCGHiGenGrid::UninitializedGridSize())
834   Записывает в Tint значение GetGridLabelColor(Grid)
836 Иначе
836   Если (PCGEditorGraphNode->IsDisplayAsDisabledForced())
838     Обновляет Tint.A операцией *= с 0.35f
843 Объявляет — const FSlateBrush* BorderBrush = GetBorderBrush(InspectedGrid, Grid);
845 Объявляет — FLinearColor TextColor = FColor::White;
846 Объявляет — FLinearColor BackgroundColor = FColor::Black;
847 Если (InspectedGrid == Grid)
850   Вызывает Swap(TextColor, BackgroundColor)
853 Объявляет — TSharedPtr<SWidget> GridSizeLabel = SNew(SHorizontalBox) .Visibility(EVisibility::Visible) + SHorizontalBox::Slot() [ SNew(SBorder) .BorderImage(BorderBrush) .Padding(FMargin(12, 3)) .ColorAndOpacity(Tint) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Graph.Node.NodeTitle") .Text(GenerationGridText) .Justification(ETextJustify::Center) .ColorAndOpacity(TextColor) ] ];
871 Объявляет — FOverlayWidgetInfo GridSizeLabelInfo(GridSizeLabel);
872 Записывает в GridSizeLabelInfo.OverlayOffset значение FVector2D(GetDesiredSize().X - 30.0f, -9.0f)
874 Вызывает OverlayWidgets.Add(GridSizeLabelInfo)
```

<a id="sym-584446"></a>

## SPCGEditorGraphNode::AddGPUOverlayWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 878 · function

```
void SPCGEditorGraphNode::AddGPUOverlayWidget(TArray<FOverlayWidgetInfo> & OverlayWidgets) const
```

AST с фрагментами · строки 878–912

```
880 Вызывает check(PCGEditorGraphNode)
881 Фрагмент с неоднозначным синтаксисом — check(UsesGPUOverlay()) constexpr
883 Объявляет — float BorderRadius = 7.0f;
884 Объявляет — constexpr float BorderStroke = 1.0f;
885 Объявляет — constexpr FLinearColor BorderColor(0.5f, 0.5f, 0.5f, 0.5f);
886 Объявляет — constexpr FLinearColor TextColor(0.5f, 0.5f, 0.5f, 0.8f);
887 Объявляет — const FText GPUText = LOCTEXT("GPULabel", "GPU");
889 Объявляет — const FSlateBrush* BorderBrush = new FSlateRoundedBoxBrush(FLinearColor::Transparent, BorderRadius, BorderColor, BorderStroke);
891 Объявляет — TSharedPtr<SWidget> GPUUsageLabel = SNew(SHorizontalBox) .Visibility(EVisibility::Visible) + SHorizontalBox::Slot() [ SNew(SBorder) .BorderImage(BorderBrush) .Padding(FMargin(4, 3)) [ SNew(STextBlock) .TextStyle(FPCGEditorStyle::Get(), "PCG.Node.AdditionalOverlayWidgetText") .Text(std::move(GPUText)) .Justification(ETextJustify::Center) .ColorAndOpacity(TextColor) ] ];
908 Объявляет — FOverlayWidgetInfo GPUUsageLabelInfo(GPUUsageLabel);
909 Записывает в GPUUsageLabelInfo.OverlayOffset значение FVector2D(GetDesiredSize().X - 34.0f, GetDesiredSize().Y + 5.0f)
911 Вызывает OverlayWidgets.Add(GPUUsageLabelInfo)
```

<a id="sym-584447"></a>

## SPCGEditorGraphNode::AddGPUUploadWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 914 · function

```
void SPCGEditorGraphNode::AddGPUUploadWidget(TArray<FOverlayWidgetInfo> & OverlayWidgets) const
```

AST · строки 914–924

```
916 Вызывает check(GPUUploadIndicatorWidget.IsValid())
919 Объявляет — const float YOffset = (UsesHiGenOverlay() ? PCGEditorGraphNode::OverlayIconSize + 2.0f : 0.0f) - PCGEditorGraphNode::OverlayHalfIconSize;
921 Объявляет — FOverlayWidgetInfo Info(GPUUploadIndicatorWidget);
922 Записывает в Info.OverlayOffset значение FVector2D(GetDesiredSize().X - PCGEditorGraphNode::OverlayHalfIconSize, YOffset)
923 Вызывает OverlayWidgets.Add(Info)
```

<a id="sym-584448"></a>

## SPCGEditorGraphNode::AddGPUReadbackWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 926 · function

```
void SPCGEditorGraphNode::AddGPUReadbackWidget(TArray<FOverlayWidgetInfo> & OverlayWidgets) const
```

AST · строки 926–934

```
928 Вызывает check(GPUReadbackIndicatorWidget.IsValid())
931 Объявляет — FOverlayWidgetInfo Info(GPUReadbackIndicatorWidget);
932 Записывает в Info.OverlayOffset значение FVector2D(-PCGEditorGraphNode::OverlayHalfIconSize, -PCGEditorGraphNode::OverlayHalfIconSize)
933 Вызывает OverlayWidgets.Add(Info)
```

<a id="sym-584449"></a>

## SPCGEditorGraphNode::GetBorderBrush

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.cpp, строка 936 · function

```
const FSlateBrush * SPCGEditorGraphNode::GetBorderBrush(uint32 InspectedGrid,uint32 NodeGrid) const
```

AST · строки 936–951

```
938 Если (InspectedGrid == NodeGrid)
940   Возвращает FPCGEditorStyle::Get().GetBrush(PCGEditorStyleConstants::Node_Overlay_GridSizeLabel_Active_Border)
944 Объявляет — const float Opacity = (InspectedGrid < NodeGrid) ? 1.0f : 0.5f;
946 Возвращает new FSlateRoundedBoxBrush( FLinearColor::Black * Opacity, PCGEditorStyleConstants::Node_Overlay_GridSizeLabel_BorderRadius, GetGridLabelColor(NodeGrid) * Opacity, PCGEditorStyleConstants::Node_Overlay_GridSizeLabel_BorderStroke)
```

<a id="sym-584450"></a>

## SPCGEditorGraphNode::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 17 · function

```
SPCGEditorGraphNode::SLATE_BEGIN_ARGS(SPCGEditorGraphNode)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-584451"></a>

## SPCGEditorGraphNode::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 18 · prototype

```
SPCGEditorGraphNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-584452"></a>

## SPCGEditorGraphNode::UpdateGraphNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 23 · prototype

```
void SPCGEditorGraphNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0585.md#sym-584425)

Комментарий исходника

```
~ Begin SGraphNode Interface
```

<a id="sym-584453"></a>

## SPCGEditorGraphNode::GetNodeBodyBrush

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 24 · prototype

```
const FSlateBrush * SPCGEditorGraphNode::GetNodeBodyBrush() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584426)

<a id="sym-584454"></a>

## SPCGEditorGraphNode::RequestRenameOnSpawn

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 25 · function

```
void SPCGEditorGraphNode::RequestRenameOnSpawn()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-584455"></a>

## SPCGEditorGraphNode::AddPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 26 · prototype

```
void SPCGEditorGraphNode::AddPin(const TSharedRef<SGraphPin> & PinToAdd)
```

[Разбор связанной реализации](symbols-0585.md#sym-584434)

<a id="sym-584456"></a>

## SPCGEditorGraphNode::CreateTitleWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 27 · prototype

```
TSharedRef<SWidget> SPCGEditorGraphNode::CreateTitleWidget(TSharedPtr<SNodeTitle> InNodeTitle)
```

[Разбор связанной реализации](symbols-0585.md#sym-584427)

<a id="sym-584457"></a>

## SPCGEditorGraphNode::CreateTitleRightWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 28 · prototype

```
TSharedRef<SWidget> SPCGEditorGraphNode::CreateTitleRightWidget()
```

[Разбор связанной реализации](symbols-0585.md#sym-584428)

<a id="sym-584458"></a>

## SPCGEditorGraphNode::CreatePinWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 29 · prototype

```
TSharedPtr<SGraphPin> SPCGEditorGraphNode::CreatePinWidget(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584429)

<a id="sym-584459"></a>

## SPCGEditorGraphNode::IsAddPinButtonVisible

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 30 · prototype

```
EVisibility SPCGEditorGraphNode::IsAddPinButtonVisible() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584431)

<a id="sym-584460"></a>

## SPCGEditorGraphNode::OnAddPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 31 · prototype

```
FReply SPCGEditorGraphNode::OnAddPin()
```

[Разбор связанной реализации](symbols-0585.md#sym-584432)

<a id="sym-584461"></a>

## SPCGEditorGraphNode::CreateBelowPinControls

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 32 · prototype

```
void SPCGEditorGraphNode::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-0585.md#sym-584433)

<a id="sym-584462"></a>

## SPCGEditorGraphNode::GetOverlayWidgets

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 36 · prototype

```
TArray<FOverlayWidgetInfo> SPCGEditorGraphNode::GetOverlayWidgets(bool bSelected,const FVector2f & WidgetSize) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584435)

Комментарий исходника

```
~ Begin SNodePanel::SNode Interface
```

<a id="sym-584463"></a>

## SPCGEditorGraphNode::GetOverlayBrushes

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 37 · prototype

```
void SPCGEditorGraphNode::GetOverlayBrushes(bool bSelected,const FVector2f & WidgetSize,TArray<FOverlayBrushInfo> & Brushes) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584436)

<a id="sym-584464"></a>

## SPCGEditorGraphNode::OnNodeChanged

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 41 · prototype

```
void SPCGEditorGraphNode::OnNodeChanged()
```

[Разбор связанной реализации](symbols-0585.md#sym-584438)

<a id="sym-584465"></a>

## SPCGEditorGraphNode::UsesHiGenOverlay

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 44 · prototype

```
bool SPCGEditorGraphNode::UsesHiGenOverlay() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584440)

Комментарий исходника

```
Will add the Hierarchical Generation overlay to the node.
```

<a id="sym-584466"></a>

## SPCGEditorGraphNode::UsesGPUOverlay

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 46 · prototype

```
bool SPCGEditorGraphNode::UsesGPUOverlay() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584441)

Комментарий исходника

```
Will add the GPU icon overlay to the node.
```

<a id="sym-584467"></a>

## SPCGEditorGraphNode::UsesInspectBrush

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 48 · prototype

```
bool SPCGEditorGraphNode::UsesInspectBrush() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584442)

Комментарий исходника

```
Will add the inspect brush to the node.
```

<a id="sym-584468"></a>

## SPCGEditorGraphNode::UsesDebugBrush

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 50 · prototype

```
bool SPCGEditorGraphNode::UsesDebugBrush() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584443)

Комментарий исходника

```
Will add the debug brush to the node.
```

<a id="sym-584469"></a>

## SPCGEditorGraphNode::CreateDynamicPinButton

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 52 · prototype

```
void SPCGEditorGraphNode::CreateDynamicPinButton(EPCGPinDirection Direction)
```

[Разбор связанной реализации](symbols-0585.md#sym-584404)

<a id="sym-584470"></a>

## SPCGEditorGraphNode::OnAddDynamicPin

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 53 · prototype

```
FReply SPCGEditorGraphNode::OnAddDynamicPin(EPCGPinDirection Direction)
```

[Разбор связанной реализации](symbols-0585.md#sym-584407)

<a id="sym-584471"></a>

## SPCGEditorGraphNode::IsDynamicPinButtonVisible

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 54 · prototype

```
EVisibility SPCGEditorGraphNode::IsDynamicPinButtonVisible(EPCGPinDirection Direction) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584408)

<a id="sym-584472"></a>

## SPCGEditorGraphNode::OnRequestPinRename

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 55 · prototype

```
void SPCGEditorGraphNode::OnRequestPinRename(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0585.md#sym-584409)

<a id="sym-584473"></a>

## SPCGEditorGraphNode::GetGridLabelColor

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 58 · prototype

```
FLinearColor SPCGEditorGraphNode::GetGridLabelColor(uint32 NodeGrid) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584444)

<a id="sym-584474"></a>

## SPCGEditorGraphNode::AddHiGenOverlayWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 61 · prototype

```
void SPCGEditorGraphNode::AddHiGenOverlayWidget(TArray<FOverlayWidgetInfo> & OverlayWidgets) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584445)

Комментарий исходника

```
Adds the Hierarchical Generation overlay to the array, displaying the HiGen grid size on the node.
```

<a id="sym-584475"></a>

## SPCGEditorGraphNode::AddGPUOverlayWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 64 · prototype

```
void SPCGEditorGraphNode::AddGPUOverlayWidget(TArray<FOverlayWidgetInfo> & OverlayWidgets) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584446)

Комментарий исходника

```
Adds the "GPU" tag to the node to indicate the node will execute on the GPU.
```

<a id="sym-584476"></a>

## SPCGEditorGraphNode::AddGPUUploadWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 67 · prototype

```
void SPCGEditorGraphNode::AddGPUUploadWidget(TArray<FOverlayWidgetInfo> & OverlayWidgets) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584447)

Комментарий исходника

```
Indicates an upload of data to the GPU occurred as a result of this node.
```

<a id="sym-584477"></a>

## SPCGEditorGraphNode::AddGPUReadbackWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 70 · prototype

```
void SPCGEditorGraphNode::AddGPUReadbackWidget(TArray<FOverlayWidgetInfo> & OverlayWidgets) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584448)

Комментарий исходника

```
Indicates a readback of data from the GPU occurred as a result of this node.
```

<a id="sym-584478"></a>

## SPCGEditorGraphNode::GetBorderBrush

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 76 · prototype

```
const FSlateBrush * SPCGEditorGraphNode::GetBorderBrush(uint32 InspectedGrid,uint32 NodeGrid) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584449)

Комментарий исходника

```
Get the border brush for the given combination of grid sizes and enabled state. All a big workaround for FSlateRoundedBoxBrush not respecting
the tint colour.
```

<a id="sym-584479"></a>

## SPCGEditorGraphNode::CreateNodeToolButtonWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 81 · prototype

```
TSharedRef<SWidget> SPCGEditorGraphNode::CreateNodeToolButtonWidget()
```

[Разбор связанной реализации](symbols-0585.md#sym-584410)

Комментарий исходника

```
Creates the interact button widget displayed in the node's title area, providing access to node-specific interaction actions.
```

<a id="sym-584480"></a>

## SPCGEditorGraphNode::CreateDataOverrideButton

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 84 · prototype

```
TSharedRef<SWidget> SPCGEditorGraphNode::CreateDataOverrideButton() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584414)

Комментарий исходника

```
Creates the pencil button that opens the Data Overrides panel and inspects this node.
```

<a id="sym-584481"></a>

## SPCGEditorGraphNode::CreateManualEditButton

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNode.h, строка 87 · prototype

```
TSharedRef<SWidget> SPCGEditorGraphNode::CreateManualEditButton() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584420)

Комментарий исходника

```
Creates the wrench button that selects the parent actor and focuses the level viewport.
```

<a id="sym-584482"></a>

## PCGEditorGraphNodeCompact::Helpers::GetTitleTextWidth

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNodeCompact.cpp, строка 40 · function

```
float PCGEditorGraphNodeCompact::Helpers::GetTitleTextWidth(const FText & Text,const float ContentScale=1.f)
```

AST · строки 40–52

```
42 Объявляет — static constexpr float FontScale = 0.07f;
43 Объявляет — const FInlineEditableTextBlockStyle& Style = FPCGEditorStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("PCG.Node.CompactNodeTitle");
44 Если (const TSharedPtr<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService())
46   Возвращает FontMeasure->Measure(Text, Style.EditableTextBoxStyle.TextStyle.Font, ContentScale).X * FontScale
48 Иначе
50   Возвращает Text.ToString().Len() * FontScale * ContentScale
```

<a id="sym-584483"></a>

## SPCGEditorGraphNodeCompact::Construct

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNodeCompact.cpp, строка 56 · function

```
void SPCGEditorGraphNodeCompact::Construct(const FArguments & InArgs,UPCGEditorGraphNodeBase * InNode)
```

AST · строки 56–60

```
58 Записывает в PCGEditorGraphNode значение CastChecked<UPCGEditorGraphNode>(InNode)
59 Вызывает SPCGEditorGraphNode::Construct(SPCGEditorGraphNode::FArguments{}, InNode)
```

<a id="sym-584484"></a>

## SPCGEditorGraphNodeCompact::UpdateGraphNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNodeCompact.cpp, строка 62 · function

```
void SPCGEditorGraphNodeCompact::UpdateGraphNode()
```

AST с фрагментами · строки 62–288

```
64 Объявляет — using namespace PCGEditorGraphNodeCompact;
65 Вызывает check(PCGEditorGraphNode)
73 Вызывает InputPins.Empty()
74 Вызывает OutputPins.Empty()
77 Вызывает SetupErrorReporting()
80 Вызывает RightNodeBox.Reset()
81 Вызывает LeftNodeBox.Reset()
83 Если (!SWidget::GetToolTip().IsValid())
87   Вызывает SetToolTipText(TAttribute<FText>(this, &SGraphNode::GetNodeTooltip))
91 Объявляет — FGraphNodeMetaData TagMeta(TEXT("Graphnode"));
92 Вызывает PopulateMetaTag(&TagMeta)
94 Записывает в IconColor значение FLinearColor::White
96 Фрагмент с неоднозначным синтаксисом — check(GraphNode) const
98 Объявляет — TSharedPtr<SWidget> TitleWidget = CreateTitleWidget(SAssignNew(NodeTitle, SNodeTitle, GraphNode));
99 Объявляет — FName NodeIcon = NAME_None;
100 Объявляет — const bool bNeedsTitle = !PCGEditorGraphNode->GetCompactNodeIcon(NodeIcon);
102 Вызывает check(InlineEditableText || NodeIcon != NAME_None)
104 Объявляет — const bool bHasInputPins = nullptr != GraphNode->FindPinByPredicate([](const UEdGraphPin* Pin) { return Pin->Direction == EGPD_Input; });
105 Объявляет — const bool bHasOutputPins = nullptr != GraphNode->FindPinByPredicate([](const UEdGraphPin* Pin) { return Pin->Direction == EGPD_Output; });
107 Объявляет — const float TitleWidth = bNeedsTitle ? Constants::TitleTextExtraWidth + Helpers::GetTitleTextWidth(InlineEditableText->GetText(), InlineEditableText->GetContentScale().X) : Constants::IconTitleWidth;
112 Объявляет — const float PinPadding = Constants::PinExtraPadding + Settings->GetInputPinPadding().GetTotalSpaceAlong<Orient_Horizontal>();
113 Объявляет — const float InputSidePadding = bHasInputPins ? PinPadding : Constants::NoPinPadding;
114 Объявляет — const float OutputSidePadding = bHasOutputPins ? PinPadding : Constants::NoPinPadding;
115 Объявляет — FMargin ContentMargin(TitleWidth * 0.5, 0);
116 Обновляет ContentMargin.Left операцией += с InputSidePadding
117 Обновляет ContentMargin.Right операцией += с OutputSidePadding
119 Объявляет — const FVector2D NodeSize = ContentMargin.GetDesiredSize();
126 Объявляет — const TSharedPtr<SOverlay> ContentOverlay = SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(ContentMargin) [ TitleWidget.ToSharedRef() ] + SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0, 0, /*Right=*/InputSidePadding, 0) [ // LEFT SAssignNew(LeftNodeBox, SVerticalBox) ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(/*Left=*/OutputSidePadding, 0, 0, 0) [ // RIGHT SAssignNew(RightNodeBox, SVerticalBox) ];
153 Объявляет — const TSharedPtr<SWidget> CustomOverlay = GraphNode->CreateNodeImage();
154 Если (CustomOverlay.IsValid())
156   Операция — ContentOverlay->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) [ CustomOverlay.ToSharedRef() ] ]
167 Вызывает check(ContentOverlay)
170 Объявляет — const TSharedRef<SOverlay> NodeContentOverlay = SNew(SOverlay) .AddMetaData<FGraphNodeMetaData>(TagMeta) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .ZOrder(0) [ SNew(SImage) .Image(FAppStyle::GetBrush("Graph.VarNode.Body")) .DesiredSizeOverride(NodeSize) .ColorAndOpacity(this, &SGraphNode::GetNodeBodyColor) .Visibility(EVisibility::SelfHitTestInvisible) ] // Color spill is ZOrder 1 and will be inserted next + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .ZOrder(2) [ SNew(SImage) .Image(FAppStyle::GetBrush("Graph.VarNode.Gloss")) .DesiredSizeOverride(NodeSize) .ColorAndOpacity(FLinearColor::White) .Visibility(EVisibility::SelfHitTestInvisible) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .ZOrder(3) [ ContentOverlay.ToSharedRef() ];
205 Если (bNeedsTitle)
207   Операция — NodeContentOverlay->AddSlot() .ZOrder(1) [ SNew(SImage) .Image(FAppStyle::GetBrush("Graph.VarNode.ColorSpill")) .DesiredSizeOverride(NodeSize) .ColorAndOpacity(this, &SPCGEditorGraphNodeCompact::GetSubduedSpillColor) .Visibility(EVisibility::SelfHitTestInvisible) ]
218 Объявляет — const TSharedRef<SVerticalBox> InnerVerticalBox = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .MinDesiredHeight(Constants::CompactNodeSize) [ NodeContentOverlay ] ];
231 Объявляет — const TSharedPtr<SWidget> EnabledStateWidget = GetEnabledStateWidget();
232 Если (EnabledStateWidget.IsValid())
234   Операция — InnerVerticalBox->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(FMargin(3, 0)) [ EnabledStateWidget.ToSharedRef() ]
244 Операция — InnerVerticalBox->AddSlot() .AutoHeight() .Padding(FMargin(5, 1)) [ ErrorReporting->AsWidget() ]
251 Операция — this->GetOrAddSlot(ENodeZone::Center) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ InnerVerticalBox ]
258 Вызывает CreatePinWidgets()
262 Объявляет — TSharedPtr<SCommentBubble> CommentBubble;
263 Объявляет — const FSlateColor CommentColor = GetDefault<UGraphEditorSettings>()->DefaultCommentNodeTitleColor;
265 Вызывает SAssignNew(CommentBubble, SCommentBubble) .GraphNode(GraphNode) .Text(this, &SGraphNode::GetNodeComment) .OnTextCommitted(this, &SGraphNode::OnCommentTextCommitted) .ColorAndOpacity(CommentColor) .AllowPinning(true) .EnableTitleBarBubble(true) .EnableBubbleCtrls(true) .GraphLOD(this, &SGraphNode::GetCurrentLOD) .IsGraphNodeHovered(this, &SGraphNode::IsHovered)
276 Операция — GetOrAddSlot(ENodeZone::TopCenter) .SlotOffset2f(TAttribute<FVector2f>(CommentBubble.Get(), &SCommentBubble::GetOffset2f)) .SlotSize2f(TAttribute<FVector2f>(CommentBubble.Get(), &SCommentBubble::GetSize2f)) .AllowScaling(TAttribute<bool>(CommentBubble.Get(), &SCommentBubble::IsScalingAllowed)) .VAlign(VAlign_Top) [ CommentBubble.ToSharedRef() ]
286 Вызывает CreateInputSideAddButton(LeftNodeBox)
287 Вызывает CreateOutputSideAddButton(RightNodeBox)
```

<a id="sym-584485"></a>

## SPCGEditorGraphNodeCompact::UpdateGraphNode::__anonad0ff7850102

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNodeCompact.cpp, строка 104 · function

```
SPCGEditorGraphNodeCompact::UpdateGraphNode::__anonad0ff7850102(const UEdGraphPin* Pin)
```

Лямбда AST · строки 104–104

```
104 Захват лямбды — []
104 Возвращает Pin->Direction == EGPD_Input
```

<a id="sym-584486"></a>

## SPCGEditorGraphNodeCompact::UpdateGraphNode::__anonad0ff7850202

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNodeCompact.cpp, строка 105 · function

```
SPCGEditorGraphNodeCompact::UpdateGraphNode::__anonad0ff7850202(const UEdGraphPin* Pin)
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — []
105 Возвращает Pin->Direction == EGPD_Output
```

<a id="sym-584487"></a>

## SPCGEditorGraphNodeCompact::CreatePinWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNodeCompact.cpp, строка 290 · function

```
TSharedPtr<SGraphPin> SPCGEditorGraphNodeCompact::CreatePinWidget(UEdGraphPin * Pin) const
```

AST · строки 290–296

```
295 Возвращает SNew(SPCGEditorGraphNodePin, Pin).ShowLabel(false)
```

<a id="sym-584488"></a>

## SPCGEditorGraphNodeCompact::CreateTitleWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNodeCompact.cpp, строка 298 · function

```
TSharedRef<SWidget> SPCGEditorGraphNodeCompact::CreateTitleWidget(TSharedPtr<SNodeTitle> InNodeTitle)
```

AST · строки 298–352

```
300 Вызывает check(PCGEditorGraphNode)
303 Объявляет — FName CompactBodyIcon = NAME_None;
304 Если (PCGEditorGraphNode->GetCompactNodeIcon(CompactBodyIcon))
306   Объявляет — const FSlateBrush* ImageBrush = FPCGEditorStyle::Get().GetBrush(CompactBodyIcon);
307   Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .MaxDesiredWidth(PCGEditorGraphNodeCompact::Constants::CompactNodeIconSize) .MaxDesiredHeight(PCGEditorGraphNodeCompact::Constants::CompactNodeIconSize) [ SNew(SImage) .Image(ImageBrush) .ColorAndOpacity(this, &SPCGEditorGraphNode::GetNodeTitleIconColor) ]
318 Иначе
326   Вызывает SAssignNew(InlineEditableText, SInlineEditableTextBlock) .Style(FPCGEditorStyle::Get(), "PCG.Node.CompactNodeTitle") .Text(InNodeTitle.Get(), &SNodeTitle::GetHeadTitle) .ColorAndOpacity(GetNodeTitleTextColor()) .OnEnterEditingMode_Lambda( [this] { InlineEditableText->SetText(PCGEditorGraphNode->GetNodeTitle(ENodeTitleType::MenuTitle)); }) .OnVerifyTextChanged(this, &SPCGEditorGraphNodeCompact::OnVerifyNameTextChanged) .OnTextCommitted(this, &SPCGEditorGraphNodeCompact::OnNameTextCommited) .IsReadOnly(this, &SPCGEditorGraphNodeCompact::IsNameReadOnly) .IsSelected(this, &SPCGEditorGraphNodeCompact::IsSelectedExclusively) .MultiLine(false) .MaximumLength(UPCGEditorGraphNode::MaxNodeNameCharacterCount) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .DelayedLeftClickEntersEditMode(false)
344   Вызывает InlineEditableText->SlatePrepass()
346   Возвращает SNew(SBox) .MaxDesiredWidth(UPCGEditorGraphNode::MaxNodeTitleWidth) [ InlineEditableText.ToSharedRef() ]
```

<a id="sym-584489"></a>

## SPCGEditorGraphNodeCompact::CreateTitleWidget::__anonad0ff7850302

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNodeCompact.cpp, строка 332 · function

```
SPCGEditorGraphNodeCompact::CreateTitleWidget::__anonad0ff7850302
```

Лямбда AST · строки 332–334

```
331 Захват лямбды — [this]
333 Вызывает InlineEditableText->SetText(PCGEditorGraphNode->GetNodeTitle(ENodeTitleType::MenuTitle))
```

<a id="sym-584490"></a>

## SPCGEditorGraphNodeCompact::GetShadowBrush

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNodeCompact.cpp, строка 354 · function

```
const FSlateBrush * SPCGEditorGraphNodeCompact::GetShadowBrush(bool bSelected) const
```

AST с фрагментами · строки 354–366

```
356 Вызывает check(GraphNode)
358 Если (GraphNode->GetDesiredEnabledState() == ENodeEnabledState::Enabled)
360   Возвращает bSelected ? FAppStyle::GetBrush(TEXT("Graph.VarNode.ShadowSelected")) : FAppStyle::GetBrush(TEXT("Graph.VarNode.Shadow"))
362 Иначе
364   Возвращает SGraphNode::GetShadowBrush(bSelected)
```

<a id="sym-584491"></a>

## SPCGEditorGraphNodeCompact::GetSubduedSpillColor

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNodeCompact.cpp, строка 368 · function

```
FSlateColor SPCGEditorGraphNodeCompact::GetSubduedSpillColor() const
```

AST · строки 368–373

```
370 Объявляет — FLinearColor SpillColor(GetNodeTitleColor().GetSpecifiedColor());
371 Обновляет SpillColor.A операцией *= с PCGEditorGraphNodeCompact::Constants::SubduedSpillColorMultiplier
372 Возвращает SpillColor
```

<a id="sym-584492"></a>

## SPCGEditorGraphNodeCompact::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNodeCompact.h, строка 12 · function

```
SPCGEditorGraphNodeCompact::SLATE_BEGIN_ARGS(SPCGEditorGraphNodeCompact)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-584493"></a>

## SPCGEditorGraphNodeCompact::SLATE_END_ARGS

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNodeCompact.h, строка 13 · prototype

```
SPCGEditorGraphNodeCompact::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-584494"></a>

## SPCGEditorGraphNodeCompact::UpdateGraphNode

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNodeCompact.h, строка 18 · prototype

```
void SPCGEditorGraphNodeCompact::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0585.md#sym-584484)

Комментарий исходника

```
~ Begin SGraphNode Interface
```

<a id="sym-584495"></a>

## SPCGEditorGraphNodeCompact::CreateTitleWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNodeCompact.h, строка 19 · prototype

```
TSharedRef<SWidget> SPCGEditorGraphNodeCompact::CreateTitleWidget(TSharedPtr<SNodeTitle> InNodeTitle)
```

[Разбор связанной реализации](symbols-0585.md#sym-584488)

<a id="sym-584496"></a>

## SPCGEditorGraphNodeCompact::GetShadowBrush

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNodeCompact.h, строка 20 · prototype

```
const FSlateBrush * SPCGEditorGraphNodeCompact::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584490)

<a id="sym-584497"></a>

## SPCGEditorGraphNodeCompact::CreatePinWidget

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNodeCompact.h, строка 21 · prototype

```
TSharedPtr<SGraphPin> SPCGEditorGraphNodeCompact::CreatePinWidget(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584487)

<a id="sym-584498"></a>

## SPCGEditorGraphNodeCompact::GetSubduedSpillColor

Plugins/PCG/Source/PCGEditor/Private/Nodes/SPCGEditorGraphNodeCompact.h, строка 25 · prototype

```
FSlateColor SPCGEditorGraphNodeCompact::GetSubduedSpillColor() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584491)

<a id="sym-584499"></a>

## IMPLEMENT_HIT_PROXY

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 34 · prototype

```
IMPLEMENT_HIT_PROXY(HPCGComponentVisualizerHitProxy,HComponentVisProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-584500"></a>

## PCG::ComponentVisualizer::FCachedMeshWireframe::IsValid

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 74 · function

```
bool PCG::ComponentVisualizer::FCachedMeshWireframe::IsValid() const
```

AST · строки 74–74

```
74 Возвращает Mesh && PositionBuffer && !Indices.IsEmpty()
```

<a id="sym-584501"></a>

## PCG::ComponentVisualizer::FCachedMeshWireframe::GetTriangleCount

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 77 · function

```
int32 PCG::ComponentVisualizer::FCachedMeshWireframe::GetTriangleCount(const UStaticMesh * InMesh)
```

AST · строки 77–91

```
79 Если (!InMesh)
81   Возвращает 0
84 Объявляет — const FStaticMeshRenderData* RenderData = InMesh->GetRenderData();
85 Если (!RenderData || RenderData->LODResources.IsEmpty())
87   Возвращает 0
90 Возвращает RenderData->LODResources[0].GetNumTriangles()
```

<a id="sym-584502"></a>

## PCG::ComponentVisualizer::FCachedMeshWireframe::TryCache

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 93 · function

```
bool PCG::ComponentVisualizer::FCachedMeshWireframe::TryCache(const UStaticMesh * InMesh)
```

AST · строки 93–123

```
95 Если (InMesh == Mesh)
97   Возвращает IsValid()
100 Вызывает Reset()
101 Записывает в Mesh значение InMesh
103 Если (!Mesh)
105   Возвращает false
108 Объявляет — const FStaticMeshRenderData* RenderData = Mesh->GetRenderData();
109 Если (!RenderData || RenderData->LODResources.IsEmpty())
111   Возвращает false
114 Объявляет — const FStaticMeshLODResources& LOD = RenderData->LODResources[0];
115 Если (LOD.IndexBuffer.GetNumIndices() == 0)
117   Возвращает false
120 Вызывает LOD.IndexBuffer.GetCopy(Indices)
121 Записывает в PositionBuffer значение &LOD.VertexBuffers.PositionVertexBuffer
122 Возвращает IsValid()
```

<a id="sym-584503"></a>

## PCG::ComponentVisualizer::FCachedMeshWireframe::Reset

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 125 · function

```
void PCG::ComponentVisualizer::FCachedMeshWireframe::Reset()
```

AST · строки 125–130

```
127 Записывает в Mesh значение nullptr
128 Вызывает Indices.Empty()
129 Записывает в PositionBuffer значение nullptr
```

<a id="sym-584504"></a>

## PCG::ComponentVisualizer::Defaults::GetNoDeltaColor

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 138 · function

```
FLinearColor PCG::ComponentVisualizer::Defaults::GetNoDeltaColor(const bool bIsSelected)
```

Выбирает возвращаемое выражение по условию bIsSelected. При истинном условии вычисляется ManualEditNoDeltaSelectedColor, при ложном — ManualEditNoDeltaColor.

AST · строки 138–141

```
140 Возвращает bIsSelected ? ManualEditNoDeltaSelectedColor : ManualEditNoDeltaColor
```

<a id="sym-584505"></a>

## PCG::ComponentVisualizer::Helpers::FindDeltaFromCollection

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 147 · function

```
FDeltaStateResult PCG::ComponentVisualizer::Helpers::FindDeltaFromCollection(const FPCGDeltaCollection & Collection,const FTransform & Transform,const FPCGDeltaViewportExtensionRegistry & Registry)
```

AST · строки 147–175

```
149 Объявляет — FDeltaStateResult Result;
152 Вызывает Collection.ForEachDelta([&Result, &Transform, &Registry, &Collection](const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaValue) -> bool { const UScriptStruct* ScriptStruct = DeltaValue.GetScriptStruct(); IPCGDeltaViewportExtension* Extension = Registry.GetExtension(ScriptStruct); if (!Extension) { return true; } // Create a read-only view so the extension can inspect the delta without a concrete type cast. const FConstStructView View(ScriptStruct, DeltaValue.GetMemory()); if (Extension->MatchesSourceElement(Transform, View, Collection.Settings.SpatialTolerance)) { Result.Key = DeltaKey; Result.Extension = Extension; Result.DeltaView = View; return false; } return true; })
174 Возвращает Result
```

<a id="sym-584506"></a>

## PCG::ComponentVisualizer::Helpers::FindDeltaFromCollection::__anon6a5225050102

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 153 · function

```
bool PCG::ComponentVisualizer::Helpers::FindDeltaFromCollection::__anon6a5225050102(const FPCGDeltaKey& DeltaKey, const TInstancedStruct<FPCGDeltaBase>& DeltaValue)
```

Лямбда AST · строки 153–172

```
152 Захват лямбды — [&Result, &Transform, &Registry, &Collection]
154 Объявляет — const UScriptStruct* ScriptStruct = DeltaValue.GetScriptStruct();
155 Объявляет — IPCGDeltaViewportExtension* Extension = Registry.GetExtension(ScriptStruct);
156 Если (!Extension)
158   Возвращает true
162 Объявляет — const FConstStructView View(ScriptStruct, DeltaValue.GetMemory());
163 Если (Extension->MatchesSourceElement(Transform, View, Collection.Settings.SpatialTolerance))
165   Записывает в Result.Key значение DeltaKey
166   Записывает в Result.Extension значение Extension
167   Записывает в Result.DeltaView значение View
168   Возвращает false
171 Возвращает true
```

<a id="sym-584507"></a>

## PCG::ComponentVisualizer::Helpers::DrawMeshWireframe

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 177 · function

```
void PCG::ComponentVisualizer::Helpers::DrawMeshWireframe(FPrimitiveDrawInterface * PDI,const FTransform & Transform,const FCachedMeshWireframe & CachedDebugMesh,const FLinearColor & Color)
```

AST · строки 177–197

```
180 Объявляет — TArray<FVector, TInlineAllocator<256>> TransformedVertices;
181 Вызывает TransformedVertices.SetNumUninitialized(CachedDebugMesh.PositionBuffer->GetNumVertices())
182 Цикл — for (uint32 i = 0; i < CachedDebugMesh.PositionBuffer->GetNumVertices(); ++i)
184   Записывает в TransformedVertices[i] значение Transform.TransformPosition(FVector(CachedDebugMesh.PositionBuffer->VertexPosition(i)))
187 Цикл — for (int32 i = 0; i + 2 < CachedDebugMesh.Indices.Num(); i += 3)
189   Объявляет — const FVector& P0 = TransformedVertices[CachedDebugMesh.Indices[i]];
190   Объявляет — const FVector& P1 = TransformedVertices[CachedDebugMesh.Indices[i + 1]];
191   Объявляет — const FVector& P2 = TransformedVertices[CachedDebugMesh.Indices[i + 2]];
193   Вызывает PDI->DrawLine(P0, P1, Color, SDPG_World)
194   Вызывает PDI->DrawLine(P1, P2, Color, SDPG_World)
195   Вызывает PDI->DrawLine(P2, P0, Color, SDPG_World)
```

<a id="sym-584508"></a>

## PCG::ComponentVisualizer::Helpers::FNodeAndPinFromStack::IsValid

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 205 · function

```
bool PCG::ComponentVisualizer::Helpers::FNodeAndPinFromStack::IsValid() const
```

AST · строки 205–205

```
205 Возвращает Node != nullptr && Pin != nullptr
```

<a id="sym-584509"></a>

## PCG::ComponentVisualizer::Helpers::ExtractNodeAndPinFromStack

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 209 · function

```
FNodeAndPinFromStack PCG::ComponentVisualizer::Helpers::ExtractNodeAndPinFromStack(const FPCGStack & InPinStack)
```

AST · строки 209–222

```
211 Объявляет — FNodeAndPinFromStack Result;
213 Объявляет — const TArray<FPCGStackFrame>& Frames = InPinStack.GetStackFrames();
214 Если (Frames.Num() < 2)
216   Возвращает Result
219 Записывает в Result.Node значение Frames[Frames.Num() - 2].GetObject_AnyThread<UPCGNode>()
220 Записывает в Result.Pin значение Frames.Last().GetObject_AnyThread<UPCGPin>()
221 Возвращает Result
```

<a id="sym-584510"></a>

## HPCGComponentVisualizerHitProxy::HPCGComponentVisualizerHitProxy

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 234 · function

```
HPCGComponentVisualizerHitProxy::HPCGComponentVisualizerHitProxy(const UActorComponent * InComponent,const FPCGStack & InPinStack,const int32 InDataIndex,const int32 InPointIndex)
```

AST · строки 234–239

```
235 Инициализирует — : HComponentVisProxy(InComponent) , PinStack(InPinStack) , DataIndex(InDataIndex) , PointIndex(InPointIndex)
239 Пустое тело функции.
```

<a id="sym-584511"></a>

## HPCGComponentVisualizerHitProxy::HPCGComponentVisualizerHitProxy

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 241 · function

```
HPCGComponentVisualizerHitProxy::HPCGComponentVisualizerHitProxy(const UActorComponent * InComponent,const FPCGStack & InPinStack,const FPCGDeltaKey & InInsertedDeltaKey,const int32 InInsertedElementIndex)
```

AST · строки 241–247

```
242 Инициализирует — : HComponentVisProxy(InComponent) , PinStack(InPinStack) , bIsInsertedElement(true) , InsertedElementIndex(InInsertedElementIndex) , InsertedDeltaKey(InInsertedDeltaKey)
247 Пустое тело функции.
```

<a id="sym-584512"></a>

## FPCGComponentVisualizerCommands::FPCGComponentVisualizerCommands

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 253 · function

```
FPCGComponentVisualizerCommands::FPCGComponentVisualizerCommands()
```

AST · строки 253–260

```
253 Инициализирует — : TCommands<FPCGComponentVisualizerCommands> ( "PCGComponentVisualizer", // Context name for fast lookup LOCTEXT("PCGComponentVisualizer", "PCG Component Visualizer"), // Localized context name for displaying NAME_None, // Parent FAppStyle::GetAppStyleSetName() )
260 Пустое тело функции.
```

<a id="sym-584513"></a>

## FPCGComponentVisualizerCommands::RegisterCommands

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 262 · function

```
void FPCGComponentVisualizerCommands::RegisterCommands()
```

AST · строки 262–266

```
264 Вызывает UI_COMMAND(RemoveAllOverrides, "Remove All Overrides", "Removes all data overrides from the active collection.", EUserInterfaceActionType::Button, FInputChord())
265 Вызывает UI_COMMAND(RemoveSelectedOverride, "Remove Selected Override", "Removes the currently selected data override.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-584514"></a>

## FPCGComponentVisualizer::FPCGComponentVisualizer

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 272 · function

```
FPCGComponentVisualizer::FPCGComponentVisualizer()
```

AST · строки 272–279

```
274 Вызывает FPCGComponentVisualizerCommands::Register()
276 Записывает в ComponentVisualizerActions значение MakeShareable(new FUICommandList)
278 Записывает в CachedWireframe значение MakeUnique<PCG::ComponentVisualizer::FCachedMeshWireframe>()
```

<a id="sym-584515"></a>

## FPCGComponentVisualizer::~FPCGComponentVisualizer

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 282 · function

```
FPCGComponentVisualizer::~FPCGComponentVisualizer()
```

AST · строки 282–292

```
284 Перебор — for (auto& [Component, Cache] : ComponentCaches)
286   Вызывает TeardownManualEditComponentCacheCallbacks(Cache, Component.Get())
289 Вызывает ComponentCaches.Empty()
291 Вызывает ResetGizmo()
```

<a id="sym-584516"></a>

## FPCGComponentVisualizer::OnRegister

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 294 · function

```
void FPCGComponentVisualizer::OnRegister()
```

AST · строки 294–307

```
296 Вызывает FComponentVisualizer::OnRegister()
298 Объявляет — const FPCGComponentVisualizerCommands& Commands = FPCGComponentVisualizerCommands::Get();
300 Вызывает ComponentVisualizerActions->MapAction( Commands.RemoveAllOverrides, FExecuteAction::CreateSP(this, &FPCGComponentVisualizer::RemoveAllDeltas))
303 Вызывает ComponentVisualizerActions->MapAction( Commands.RemoveSelectedOverride, FExecuteAction::CreateSP(this, &FPCGComponentVisualizer::RemoveSelectedDeltas), FCanExecuteAction::CreateSP(this, &FPCGComponentVisualizer::HasSelection))
```

<a id="sym-584517"></a>

## FPCGComponentVisualizer::FindOrCreateManualEditComponentCache

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 309 · function

```
FPCGComponentVisualizer::FManualEditComponentCache * FPCGComponentVisualizer::FindOrCreateManualEditComponentCache(const UPCGComponent * InComponent)
```

AST · строки 309–336

```
311 Если (!InComponent)
313   Возвращает nullptr
316 Объявляет — const TWeakObjectPtr<const UPCGComponent> Key(InComponent);
317 Если (FManualEditComponentCache* FoundCache = ComponentCaches.Find(Key))
319   Возвращает FoundCache
323 Цикл — for (auto It = ComponentCaches.CreateIterator(); It; ++It)
325   Если (!It.Key().IsValid())
327     Вызывает TeardownManualEditComponentCacheCallbacks(It.Value(), It.Key().Get())
328     Вызывает It.RemoveCurrent()
332 Объявляет — FManualEditComponentCache& NewCache = ComponentCaches.Add(Key);
333 Вызывает SetupManualEditComponentCacheCallbacks(NewCache, InComponent)
335 Возвращает &NewCache
```

<a id="sym-584518"></a>

## FPCGComponentVisualizer::SetupManualEditComponentCacheCallbacks

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 338 · function

```
void FPCGComponentVisualizer::SetupManualEditComponentCacheCallbacks(FManualEditComponentCache & Cache,const UPCGComponent * InComponent)
```

AST · строки 338–356

```
340 Если (!InComponent)
342   Завершает вызов без значения
345 Объявляет — UPCGComponent* MutableComponent = const_cast<UPCGComponent*>(InComponent);
346 Объявляет — auto MarkDirty = [this](const UPCGComponent* Component) { if (FManualEditComponentCache* Found = ComponentCaches.Find(Component)) { Found->bDirty = true; } };
354 Записывает в Cache.GraphGeneratedHandle значение MutableComponent->OnPCGGraphGeneratedDelegate.AddSPLambda(this, MarkDirty)
355 Записывает в Cache.GraphCleanedHandle значение MutableComponent->OnPCGGraphCleanedDelegate.AddSPLambda(this, MarkDirty)
```

<a id="sym-584519"></a>

## FPCGComponentVisualizer::SetupManualEditComponentCacheCallbacks::__anon6a5225050202

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 347 · function

```
FPCGComponentVisualizer::SetupManualEditComponentCacheCallbacks::__anon6a5225050202(const UPCGComponent* Component)
```

Лямбда AST · строки 347–352

```
346 Захват лямбды — [this]
348 Если (FManualEditComponentCache* Found = ComponentCaches.Find(Component))
350   Записывает в Found->bDirty значение true
```

<a id="sym-584520"></a>

## FPCGComponentVisualizer::TeardownManualEditComponentCacheCallbacks

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 358 · function

```
void FPCGComponentVisualizer::TeardownManualEditComponentCacheCallbacks(FManualEditComponentCache & Cache,const UPCGComponent * InComponent)
```

AST · строки 358–375

```
360 Если (UPCGComponent* MutableComp = const_cast<UPCGComponent*>(InComponent))
362   Если (Cache.GraphGeneratedHandle.IsValid())
364     Вызывает MutableComp->OnPCGGraphGeneratedDelegate.Remove(Cache.GraphGeneratedHandle)
367   Если (Cache.GraphCleanedHandle.IsValid())
369     Вызывает MutableComp->OnPCGGraphCleanedDelegate.Remove(Cache.GraphCleanedHandle)
373 Вызывает Cache.GraphGeneratedHandle.Reset()
374 Вызывает Cache.GraphCleanedHandle.Reset()
```

<a id="sym-584521"></a>

## FPCGComponentVisualizer::BuildExecutedNodeStacksCache

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 377 · function

```
void FPCGComponentVisualizer::BuildExecutedNodeStacksCache(FManualEditComponentCache & Cache,const UPCGComponent * InComponent)
```

AST · строки 377–405

```
379 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGComponentVisualizer::BuildExecutedNodeStacksCache)
381 Вызывает Cache.ExecutedNodeStacks.Reset()
382 Записывает в Cache.bDirty значение false
384 Если (!InComponent)
386   Завершает вызов без значения
389 Объявляет — const FPCGGraphExecutionInspection& Inspection = InComponent->GetExecutionState().GetInspection();
391 Вызывает Inspection.ForEachExecutedNodeStack( [&Cache](const UPCGNode* Node, const TSet<FPCGGraphExecutionInspection::FNodeExecutedNotificationData>& NotificationDataSet) { FManualEditComponentCache::FNodeStacks& Entry = Cache.ExecutedNodeStacks.AddDefaulted_GetRef(); Entry.Node = Node; Entry.Stacks.Reserve(NotificationDataSet.Num()); for (const FPCGGraphExecutionInspection::FNodeExecutedNotificationData& StackData : NotificationDataSet) { Entry.Stacks.Add(StackData.Stack); } return true; })
```

<a id="sym-584522"></a>

## FPCGComponentVisualizer::BuildExecutedNodeStacksCache::__anon6a5225050302

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 393 · function

```
FPCGComponentVisualizer::BuildExecutedNodeStacksCache::__anon6a5225050302(const UPCGNode* Node, const TSet<FPCGGraphExecutionInspection::FNodeExecutedNotificationData>& NotificationDataSet)
```

Лямбда AST · строки 393–404

```
392 Захват лямбды — [&Cache]
394 Объявляет — FManualEditComponentCache::FNodeStacks& Entry = Cache.ExecutedNodeStacks.AddDefaulted_GetRef();
395 Записывает в Entry.Node значение Node
396 Вызывает Entry.Stacks.Reserve(NotificationDataSet.Num())
398 Перебор — for (const FPCGGraphExecutionInspection::FNodeExecutedNotificationData& StackData : NotificationDataSet)
400   Вызывает Entry.Stacks.Add(StackData.Stack)
403 Возвращает true
```

<a id="sym-584523"></a>

## FPCGComponentVisualizer::DrawVisualization

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 407 · function

```
void FPCGComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST с фрагментами · строки 407–738

```
409 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGComponentVisualizer::DrawVisualization)
411 Объявляет — using namespace PCG::ComponentVisualizer;
412 Объявляет — using namespace PCG::ComponentVisualizer::Defaults;
414 Операция — ON_SCOPE_EXIT { FComponentVisualizer::DrawVisualization(Component, View, PDI); }
417 Объявляет — const UPCGComponent* PCGComp = Cast<const UPCGComponent>(Component);
418 Если (!PCGComp)
420   Завершает вызов без значения
423 Объявляет — const FPCGSourceDataContainer* DataContainer = PCGComp->GetExecutionState().GetSourceDataContainer();
424 Если (!DataContainer)
426   Завершает вызов без значения
429 Объявляет — FPCGEditorModule* EditorModule = FModuleManager::GetModulePtr<FPCGEditorModule>("PCGEditor");
430 Объявляет — const UPCGNode* PanelActiveNode = nullptr;
431 Объявляет — bool bPanelIsExternallyControlled = false;
432 Если (EditorModule)
434   Если (TSharedPtr<SPCGManualEditPanel> Panel = EditorModule->GetManualEditPanel())
436     Записывает в PanelActiveNode значение Panel->GetActiveNode()
437     Записывает в bPanelIsExternallyControlled значение (Panel->GetMode() == EPCGManualEditPanelMode::ExternallyControlled)
441 Объявляет — FManualEditComponentCache* Cache = FindOrCreateManualEditComponentCache(PCGComp);
444 Вызывает ActiveEditingNode.Reset()
445 Вызывает CachedDeltaContext.Reset()
447 Если (!Cache)
449   Завершает вызов без значения
452 Объявляет — const FPCGGraphExecutionInspection& Inspection = PCGComp->GetExecutionState().GetInspection();
454 Если (!PCGComp->IsGenerating())
456   Объявляет — const uint64 CurrentStacksGeneration = Inspection.GetExecutedStacksGeneration();
457   Если (CurrentStacksGeneration != Cache->PreviousStacksGeneration)
459     Записывает в Cache->bDirty значение true
460     Записывает в Cache->PreviousStacksGeneration значение CurrentStacksGeneration
463   Если (Cache->bDirty)
465     Вызывает BuildExecutedNodeStacksCache(*Cache, PCGComp)
469 Если (Cache->ExecutedNodeStacks.IsEmpty())
471   Завершает вызов без значения
475 Записывает в LastPCGComponent значение const_cast<UPCGComponent*>(PCGComp)
477 Объявляет — const FPCGDeltaViewportExtensionRegistry& ExtensionRegistry = FPCGEditorModule::GetConstDeltaViewportExtensionRegistry();
479 Объявляет — const bool bEnableCulling = GEnableCulling;
480 Объявляет — const double CullingDistance2DSquared = GCullingDistance2D * GCullingDistance2D;
481 Объявляет — const bool bFrustumCulling = GFrustumCulling;
482 Объявляет — const FVector ViewOrigin = View->ViewMatrices.GetViewOrigin();
483 Объявляет — const FVector ViewDirection = View->GetViewDirection().GetSafeNormal();
484 Объявляет — const FConvexVolume& CullingFrustum = View->GetCullingFrustum();
486 Объявляет — auto IsCulled = [bEnableCulling, bFrustumCulling, CullingDistance2DSquared, ViewOrigin, ViewDirection, CullingFrustum](const FVector& Position) { if (!bEnableCulling) { return false; } const double Dist2D = FVector::DistSquaredXY(ViewOrigin, Position); if (Dist2D > CullingDistance2DSquared) { return true; } // Remove points behind the camera if (ViewDirection.Dot(Position - ViewOrigin) < 0) { return true; } return bFrustumCulling && !CullingFrustum.IntersectPoint(Position); };
508 Перебор — for (const FManualEditComponentCache::FNodeStacks& Entry : Cache->ExecutedNodeStacks)
510   Объявляет — const UPCGNode* Node = Entry.Node.Get();
511   Объявляет — const UPCGSettingsInterface* NodeSettings = Node ? Node->GetSettingsInterface() : nullptr;
512   Если (!NodeSettings)
514     Переходит к следующей итерации — continue;
517   Объявляет — const bool bHasManualEditFlag = NodeSettings->IsTemporaryManualEditingEnabled() || NodeSettings->IsMarkedForManualEditing();
518   Объявляет — const bool bIsActiveNode = (Node == PanelActiveNode);
519   Если (!bIsActiveNode && !(bPanelIsExternallyControlled && bHasManualEditFlag))
521     Переходит к следующей итерации — continue;
524   Объявляет — FPCGElementPtr Element = Node->GetSettings() ? Node->GetSettings()->GetElement() : nullptr;
525   Если (!Element)
527     Переходит к следующей итерации — continue;
531   Объявляет — EPCGDataOverridePhase Phase = Element->GetDataOverridePhase();
532   Если (Phase != EPCGDataOverridePhase::PrepareData && Phase != EPCGDataOverridePhase::PostExecute)
534     Переходит к следующей итерации — continue;
537   Если (bIsActiveNode)
540     Записывает в ActiveEditingNode значение const_cast<UPCGNode*>(Node)
545   Объявляет — const FPCGDebugVisualizationSettings& DebugSettings = Node->GetSettingsInterface()->DebugSettings;
546   Объявляет — const UStaticMesh* DebugMesh = DebugSettings.PointMesh.Get();
547   Если (!DebugMesh)
549     Если (!CachedDefaultPointMesh.IsValid())
551       Записывает в CachedDefaultPointMesh значение Cast<UStaticMesh>(TSoftObjectPtr<UStaticMesh>(PCGDebugVisConstants::DefaultPointMesh).LoadSynchronous())
553     Записывает в DebugMesh значение CachedDefaultPointMesh.Get()
556   Объявляет — const int32 ComplexityThreshold = CVarPCGManualEditMeshComplexityThreshold.GetValueOnGameThread();
557   Если (ComplexityThreshold > 0 && FCachedMeshWireframe::GetTriangleCount(DebugMesh) > ComplexityThreshold)
559     Записывает в DebugMesh значение CachedDefaultPointMesh.Get()
562   Если (!CachedWireframe->TryCache(DebugMesh))
564     Переходит к следующей итерации — continue;
567   Объявляет — TArray<TTuple<FTransform, HPCGComponentVisualizerHitProxy*, FLinearColor>, TInlineAllocator<512>> ElementsToDraw;
569   Объявляет — const TArray<TObjectPtr<UPCGPin>>& Pins = (Phase == EPCGDataOverridePhase::PrepareData) ? Node->GetInputPins() : Node->GetOutputPins();
570   Если (Pins.Num() > 0)
572     Перебор — for (const FPCGStack& Stack : Entry.Stacks)
574       Объявляет — const UPCGPin* PinUsed = Pins[0];
575       Объявляет — const FName PinLabel = PinUsed->Properties.Label;
577       Объявляет — FPCGSourceDataStorageKey StorageKey(PCG::DataOverride::Constants::DefaultOverrideLabel, PCG::DataOverride::Helpers::ComputePinOverrideKey(Stack, Node, PinLabel).Hash);
580       Если (bIsActiveNode && EditorModule)
582         Если (TSharedPtr<SPCGManualEditPanel> Panel = EditorModule->GetManualEditPanel())
584           Вызывает Panel->SetDeltaContext(LastPCGComponent.Get(), StorageKey)
585           Если (EditTarget.IsSet())
587             Вызывает Panel->SetSelectionState(true, EditTarget->DeltaKey, EditTarget->Transform, EditTarget->SelectedElementIndex, EditTarget->OriginalPointIndex)
589           Иначе
591             Вызывает Panel->SetSelectionState(false, FPCGDeltaKey{})
596       Объявляет — FPCGStack PinStack = Stack;
597       Вызывает PinStack.PushFrame(Node)
598       Вызывает PinStack.PushFrame(PinUsed)
601       Если (bIsActiveNode)
603         Записывает в CachedDeltaContext.DataContainer значение LastPCGComponent->GetExecutionState().GetSourceDataContainer()
604         Записывает в CachedDeltaContext.StorageKey значение StorageKey
605         Записывает в CachedDeltaContext.PinStack значение PinStack
606         Записывает в CachedDeltaContext.PCGComponent значение LastPCGComponent
610       Объявляет — FConstSharedStruct SharedStruct = DataContainer->Get<FPCGDeltaCollection>(StorageKey);
611       Объявляет — const FPCGDeltaCollection* Collection = SharedStruct.IsValid() ? SharedStruct.GetPtr<const FPCGDeltaCollection>() : nullptr;
612       Объявляет — TSharedPtr<FPCGInspectionData> InspectionData = Inspection.GetInspectionDataPtr(PinStack);
614       Если (InspectionData && InspectionData->Data)
616         Объявляет — const TArray<FPCGTaggedData>& DataArray = InspectionData->Data->GetAllInputs();
619         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGComponentVisualizer::DrawVisualization::PrepareElementsToDraw)
620         Цикл — for (int DataIndex = 0; DataIndex < DataArray.Num(); DataIndex++)
622           Объявляет — const FPCGTaggedData& Input = DataArray[DataIndex];
624           Если (const UPCGBasePointData* BasePointData = Cast<UPCGBasePointData>(Input.Data))
626             Объявляет — TConstPCGValueRange<FTransform> TransformRange = BasePointData->GetConstTransformValueRange();
627             Вызывает ElementsToDraw.Reserve(ElementsToDraw.Num() + BasePointData->GetNumPoints())
628             Цикл — for (int Index = 0; Index < BasePointData->GetNumPoints(); Index++)
630               Объявляет — const FTransform& SourceElementTransform = TransformRange[Index];
633               Объявляет — FDeltaStateResult StateResult;
634               Если (Collection)
636                 Записывает в StateResult значение Helpers::FindDeltaFromCollection(*Collection, SourceElementTransform, ExtensionRegistry)
639               Объявляет — const bool bHasDelta = StateResult.Key.Hash != 0;
640               Объявляет — const bool bIsSelectedDelta = bHasDelta && EditTarget && EditTarget->DeltaKey == StateResult.Key && EditTarget->Stack == PinStack;
641               Объявляет — const bool bIsSelectedSource = !bHasDelta && EditTarget && EditTarget->OriginalPointIndex == Index && EditTarget->Stack == PinStack;
642               Объявляет — const bool bIsSelected = bIsSelectedDelta || bIsSelectedSource;
649               Если (bIsSelected && EditTarget && EditTarget->bGizmoDragging && ActiveEditingNode.IsValid() && CachedWireframe->IsValid())
651                 Объявляет — const FLinearColor DragColor = EditTarget->ActiveExtension ? EditTarget->ActiveExtension->GetDisplayColor(/*bIsSelected=*/true) : GetNoDeltaColor(/*bIsSelected=*/true);
655                 Вызывает ElementsToDraw.Emplace(EditTarget->Transform, nullptr, DragColor)
659               Объявляет — const FTransform& Transform = StateResult.Extension ? StateResult.Extension->GetDisplayTransform(SourceElementTransform, StateResult.DeltaView) : SourceElementTransform;
661               Если (IsCulled(Transform.GetLocation()))
663                 Переходит к следующей итерации — continue;
666               Объявляет — const FLinearColor ProxyColor = StateResult.Extension ? StateResult.Extension->GetDisplayColor(bIsSelected) : GetNoDeltaColor(bIsSelected);
668               Вызывает ElementsToDraw.Emplace(Transform, new HPCGComponentVisualizerHitProxy(Component, PinStack, DataIndex, Index), ProxyColor)
672             Если (Collection)
674               Объявляет — const FPCGDeltaViewportExtensionRegistry& Registry = ExtensionRegistry;
675               Объявляет — TArray<FInsertedViewportElement> InsertedElements;
676               Перебор — for (const UScriptStruct* DeltaType : Registry.GetRegisteredDeltaTypes())
678                 Объявляет — IPCGDeltaViewportExtension* Extension = Registry.GetExtension(DeltaType);
679                 Если (!Extension)
681                   Переходит к следующей итерации — continue;
684                 Вызывает InsertedElements.Reset()
685                 Вызывает Extension->GetInsertedElements(*Collection, InsertedElements)
687                 Вызывает ElementsToDraw.Reserve(ElementsToDraw.Num() + InsertedElements.Num())
689                 Перебор — for (const FInsertedViewportElement& Inserted : InsertedElements)
691                   Если (IsCulled(Inserted.Transform.GetLocation()))
693                     Переходит к следующей итерации — continue;
696                   Объявляет — const bool bIsInsertedSelected = EditTarget && EditTarget->ActiveExtension == Extension && EditTarget->DeltaKey == Inserted.DeltaKey && EditTarget->SelectedElementIndex == Inserted.ElementIndex;
701                   Объявляет — FLinearColor InsertedColor = Extension->GetDisplayColor(bIsInsertedSelected);
703                   Вызывает ElementsToDraw.Emplace(Inserted.Transform, new HPCGComponentVisualizerHitProxy(Component, PinStack, Inserted.DeltaKey, Inserted.ElementIndex), InsertedColor)
716   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGComponentVisualizer::DrawVisualization::Allocate)
717   Объявляет — const int32 NumLines = CachedWireframe->Indices.Num();
718   Вызывает PDI->AddReserveLines(SDPG_World, NumLines * ElementsToDraw.Num())
722   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGComponentVisualizer::DrawVisualization::Draw)
723   Перебор — for (auto& [Transform, HitProxy, Color] : ElementsToDraw)
725     Вызывает PDI->SetHitProxy(HitProxy)
726     Вызывает Helpers::DrawMeshWireframe(PDI, Transform, *CachedWireframe, Color)
727     Вызывает PDI->SetHitProxy(nullptr)
732   Если (!bPanelIsExternallyControlled)
734     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-584524"></a>

## FPCGComponentVisualizer::DrawVisualization::__anon6a5225050402

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 487 · function

```
FPCGComponentVisualizer::DrawVisualization::__anon6a5225050402(const FVector& Position)
```

Лямбда AST · строки 487–506

```
486 Захват лямбды — [bEnableCulling, bFrustumCulling, CullingDistance2DSquared, ViewOrigin, ViewDirection, CullingFrustum]
488 Если (!bEnableCulling)
490   Возвращает false
493 Объявляет — const double Dist2D = FVector::DistSquaredXY(ViewOrigin, Position);
494 Если (Dist2D > CullingDistance2DSquared)
496   Возвращает true
500 Если (ViewDirection.Dot(Position - ViewOrigin) < 0)
502   Возвращает true
505 Возвращает bFrustumCulling && !CullingFrustum.IntersectPoint(Position)
```

<a id="sym-584525"></a>

## FPCGComponentVisualizer::DrawVisualizationHUD

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 740 · function

```
void FPCGComponentVisualizer::DrawVisualizationHUD(const UActorComponent * Component,const FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

Передаёт управление FComponentVisualizer::DrawVisualizationHUD с аргументами Component, Viewport, View, Canvas. Сам вызов записан как отдельная инструкция.

AST · строки 740–744

```
743 Вызывает FComponentVisualizer::DrawVisualizationHUD(Component, Viewport, View, Canvas)
```

<a id="sym-584526"></a>

## FPCGComponentVisualizer::VisProxyHandleClick

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 746 · function

```
bool FPCGComponentVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * VisProxy,const FViewportClick & Click)
```

AST · строки 746–1069

```
748 Объявляет — using namespace PCG::ComponentVisualizer;
749 Объявляет — using namespace PCG::ComponentVisualizer::Helpers;
750 Объявляет — using namespace PCG::DataOverride;
751 Объявляет — using namespace PCG::DataOverride::Helpers;
753 Объявляет — FPCGEditorModule* EditorModule = FModuleManager::GetModulePtr<FPCGEditorModule>("PCGEditor");
755 Если (HPCGComponentVisualizerHitProxy* HitProxy = HitProxyCast<HPCGComponentVisualizerHitProxy>(VisProxy))
757   Объявляет — UPCGComponent* MutablePCGComponent = const_cast<UPCGComponent*>(CastChecked<const UPCGComponent>(HitProxy->Component));
759   Объявляет — FPCGSourceDataContainer* DataContainer = MutablePCGComponent->GetExecutionState().GetSourceDataContainer();
760   Вызывает check(DataContainer)
762   Объявляет — UModeManagerInteractiveToolsContext* ToolsContext = InViewportClient->GetModeTools() ? InViewportClient->GetModeTools()->GetInteractiveToolsContext() : nullptr;
763   Объявляет — UInteractiveGizmoManager* GizmoManager = ToolsContext ? ToolsContext->GizmoManager.Get() : nullptr;
764   Если (!GizmoManager)
766     Возвращает false
769   Объявляет — const FNodeAndPinFromStack Selected = ExtractNodeAndPinFromStack(HitProxy->PinStack);
770   Если (!Selected.IsValid())
772     Возвращает false
776   Если (EditorModule)
778     Если (TSharedPtr<SPCGManualEditPanel> Panel = EditorModule->GetManualEditPanel())
780       Если (Panel->GetMode() == EPCGManualEditPanelMode::ExternallyControlled && Panel->GetActiveNode() != Selected.Node)
782         Вызывает Panel->SelectNode(Selected.Node)
787   Объявляет — const FName HitPinLabel = Selected.Pin->Properties.Label;
788   Объявляет — FPCGStack HitExecutionStack = HitProxy->PinStack;
789   Вызывает HitExecutionStack.PopFrame()
790   Вызывает HitExecutionStack.PopFrame()
791   Объявляет — FPCGSourceDataStorageKey StorageKey(Constants::DefaultOverrideLabel, ComputePinOverrideKey(HitExecutionStack, Selected.Node, HitPinLabel).Hash);
795   Если (HitProxy->bIsInsertedElement)
797     Объявляет — FSharedStruct SharedStruct = DataContainer->GetMutable<FPCGDeltaCollection>(StorageKey);
798     Объявляет — FPCGDeltaCollection* Collection = SharedStruct.IsValid() ? SharedStruct.GetPtr<FPCGDeltaCollection>() : nullptr;
799     Если (!Collection)
801       Возвращает false
804     Объявляет — TInstancedStruct<FPCGDeltaBase>* DeltaInstancedStruct = Collection->Find(HitProxy->InsertedDeltaKey);
805     Если (!DeltaInstancedStruct)
807       Возвращает false
810     Объявляет — const UScriptStruct* DeltaStructType = DeltaInstancedStruct->GetScriptStruct();
811     Объявляет — IPCGDeltaViewportExtension* Extension = FPCGEditorModule::GetMutableDeltaViewportExtensionRegistry().GetExtension(DeltaStructType);
812     Если (!Extension)
814       Возвращает false
817     Объявляет — FTransform InsertedTransform = FTransform::Identity;
818     Объявляет — const int32 TargetElementIndex = HitProxy->InsertedElementIndex;
820     Объявляет — TArray<FInsertedViewportElement> InsertedElements;
821     Вызывает Extension->GetInsertedElements(*Collection, InsertedElements)
822     Перебор — for (const FInsertedViewportElement& Inserted : InsertedElements)
824       Если (Inserted.DeltaKey == HitProxy->InsertedDeltaKey && Inserted.ElementIndex == TargetElementIndex)
826         Записывает в InsertedTransform значение Inserted.Transform
827         Выходит из ближайшего цикла или switch — break;
831     Вызывает EditTarget.Emplace(MutablePCGComponent, HitProxy->PinStack, StorageKey, HitProxy->InsertedDeltaKey, /*bWasInDelta=*/true, InsertedTransform)
832     Записывает в EditTarget->OriginalTransform значение InsertedTransform
833     Записывает в EditTarget->ActiveExtension значение Extension
834     Записывает в EditTarget->DeltaStructType значение DeltaStructType
835     Записывает в EditTarget->SelectedElementIndex значение HitProxy->InsertedElementIndex
837     Вызывает ResetGizmo()
838     Если (Extension->UsesTRSGizmo())
840       Вызывает SetupGizmo(GizmoManager, InsertedTransform)
843     Вызывает RefreshKeyBindings(Extension)
844     Возвращает true
848   Объявляет — const FPCGGraphExecutionInspection& Inspection = MutablePCGComponent->GetExecutionState().GetInspection();
849   Объявляет — TSharedPtr<FPCGInspectionData> InspectionData = Inspection.GetInspectionDataPtr(HitProxy->PinStack);
850   Если (!InspectionData || !InspectionData->Data)
852     Возвращает false
855   Объявляет — const TArray<FPCGTaggedData>& DataArray = InspectionData->Data->GetAllInputs();
856   Если (!ensure(DataArray.IsValidIndex(HitProxy->DataIndex)))
858     Возвращает false
862   Объявляет — const FPCGTaggedData& Input = DataArray[HitProxy->DataIndex];
863   Если (const UPCGBasePointData* BasePointData = Cast<UPCGBasePointData>(Input.Data))
865     Объявляет — FPCGPointTransform::ConstValueRange TransformRange = BasePointData->GetConstTransformValueRange();
866     Если (!ensure(TransformRange.IsValidIndex(HitProxy->PointIndex)))
868       Возвращает false
871     Объявляет — const FTransform& CurrentTransform = TransformRange[HitProxy->PointIndex];
872     Объявляет — FPCGDeltaCollection* Collection = nullptr;
873     Объявляет — FPCGDeltaKey DeltaKey = {};
874     Объявляет — bool bWasInDelta = false;
875     Объявляет — FDeltaStateResult StateResult;
879     Объявляет — FSharedStruct SharedStruct = DataContainer->GetMutable<FPCGDeltaCollection>(StorageKey);
880     Записывает в Collection значение SharedStruct.IsValid() ? SharedStruct.GetPtr<FPCGDeltaCollection>() : nullptr
881     Если (Collection)
883       Записывает в StateResult значение FindDeltaFromCollection(*Collection, CurrentTransform, FPCGEditorModule::GetConstDeltaViewportExtensionRegistry())
884       Записывает в DeltaKey значение StateResult.Key
885       Записывает в bWasInDelta значение (DeltaKey.Hash != 0)
890     Если (Click.IsAltDown())
892       Если (!Collection)
894         Объявляет — FPCGDeltaCollection NewCollection;
895         Записывает в NewCollection.Settings.KeyPolicy значение EPCGDataOverrideKeyPolicy::Spatial
896         Записывает в NewCollection.Settings.KeyTarget значение EPCGSpatialKeyTarget::Position
897         Записывает в NewCollection.Settings.SpatialTolerance значение Constants::SpatialToleranceDefault
898         Вызывает DataContainer->Store(StorageKey, NewCollection)
900         Объявляет — FSharedStruct SharedStruct = DataContainer->GetMutable<FPCGDeltaCollection>(StorageKey);
901         Записывает в Collection значение SharedStruct.IsValid() ? SharedStruct.GetPtr<FPCGDeltaCollection>() : nullptr
903       Вызывает check(Collection)
906       Объявляет — const FTransform& SourceTransform = (StateResult.Extension && StateResult.DeltaView.IsValid()) ? StateResult.Extension->GetDisplayTransform(CurrentTransform, StateResult.DeltaView) : CurrentTransform;
911       Объявляет — IPCGDeltaViewportExtension* AltDragExtension = nullptr;
912       Если (EditorModule)
914         Если (TSharedPtr<SPCGManualEditPanel> Panel = EditorModule->GetManualEditPanel())
916           Если (const UScriptStruct* DeltaType = Panel->GetActiveDeltaType())
918             Записывает в AltDragExtension значение FPCGEditorModule::GetMutableDeltaViewportExtensionRegistry().GetExtension(DeltaType)
923       Если (!AltDragExtension)
925         Возвращает false
928       Объявляет — FScopedTransaction Transaction(LOCTEXT("InsertPointDelta", "PCG Manual Edit: Insert Point"));
929       Вызывает MutablePCGComponent->Modify()
931       Объявляет — FPCGDeltaKey InsertionDeltaKey;
932       Объявляет — int32 NewElementIndex = AltDragExtension->OnAltDrag(*Collection, SourceTransform, InsertionDeltaKey);
933       Если (NewElementIndex == INDEX_NONE)
935         Возвращает false
938       Вызывает EditTarget.Emplace(MutablePCGComponent, HitProxy->PinStack, StorageKey, InsertionDeltaKey, /*bWasInDelta=*/true, SourceTransform)
939       Записывает в EditTarget->OriginalTransform значение SourceTransform
940       Записывает в EditTarget->ActiveExtension значение AltDragExtension
941       Объявляет — const TInstancedStruct<FPCGDeltaBase>* FoundDelta = Collection->Find(InsertionDeltaKey);
942       Записывает в EditTarget->DeltaStructType значение FoundDelta ? FoundDelta->GetScriptStruct() : nullptr
943       Записывает в EditTarget->SelectedElementIndex значение NewElementIndex
944       Записывает в EditTarget->bModified значение true
946       Вызывает ResetGizmo()
948       Если (AltDragExtension->UsesTRSGizmo())
950         Вызывает SetupGizmo(GizmoManager, SourceTransform)
953       Вызывает PCG::DeltaViewportExtension::Helpers::MarkComponentDirty(MutablePCGComponent, DataContainer)
955       Вызывает RefreshKeyBindings(AltDragExtension)
957       Возвращает true
961     Если (bWasInDelta && StateResult.Extension && !StateResult.Extension->UsesTRSGizmo())
963       Объявляет — const FTransform DisplayTransform = StateResult.Extension->GetDisplayTransform(CurrentTransform, StateResult.DeltaView);
964       Вызывает EditTarget.Emplace(MutablePCGComponent, HitProxy->PinStack, StorageKey, DeltaKey, /*bWasInDelta=*/true, DisplayTransform)
965       Записывает в EditTarget->OriginalTransform значение DisplayTransform
966       Записывает в EditTarget->ActiveExtension значение StateResult.Extension
967       Записывает в EditTarget->DeltaStructType значение StateResult.DeltaView.GetScriptStruct()
968       Записывает в EditTarget->OriginalPointIndex значение HitProxy->PointIndex
970       Вызывает ResetGizmo()
971       Вызывает RefreshKeyBindings(StateResult.Extension)
973       Возвращает true
977     Объявляет — IPCGDeltaViewportExtension* DeferredExtension = nullptr;
978     Объявляет — const UScriptStruct* DeferredDeltaType = nullptr;
981     Если (!bWasInDelta)
984       Если (!Collection)
986         Объявляет — FPCGDeltaCollection NewCollection;
987         Записывает в NewCollection.Settings.KeyPolicy значение EPCGDataOverrideKeyPolicy::Spatial
988         Записывает в NewCollection.Settings.KeyTarget значение EPCGSpatialKeyTarget::Position
989         Записывает в NewCollection.Settings.SpatialTolerance значение Constants::SpatialToleranceDefault
991         Вызывает DataContainer->Store(StorageKey, NewCollection)
993         Объявляет — FSharedStruct SharedStruct = DataContainer->GetMutable<FPCGDeltaCollection>(StorageKey);
994         Записывает в Collection значение SharedStruct.IsValid() ? SharedStruct.GetPtr<FPCGDeltaCollection>() : nullptr
997       Вызывает check(Collection)
1001       Объявляет — FName DeltaName = NAME_None;
1002       Если (EditorModule)
1004         Если (TSharedPtr<SPCGManualEditPanel> Panel = EditorModule->GetManualEditPanel())
1006           Если (const UScriptStruct* DeltaType = Panel->GetActiveDeltaType())
1008             Записывает в DeferredExtension значение FPCGEditorModule::GetMutableDeltaViewportExtensionRegistry().GetExtension(DeltaType)
1009             Записывает в DeferredDeltaType значение DeltaType
1010             Если (DeferredExtension)
1012               Записывает в DeltaName значение DeferredExtension->GetDeltaName()
1019       Объявляет — bool bSignaturePosition = true;
1020       Объявляет — bool bSignatureRotation = false;
1021       Объявляет — bool bSignatureScale = false;
1022       Объявляет — double SignatureTolerance = Collection->Settings.SpatialTolerance;
1023       Если (EditorModule)
1025         Если (TSharedPtr<SPCGManualEditPanel> Panel = EditorModule->GetManualEditPanel())
1027           Если (TSharedPtr<const FPCGManualEditNodeConfiguration> NodeConfiguration = Panel->GetOrCreateConfigurationForNode(Selected.Node))
1029             Записывает в bSignaturePosition значение NodeConfiguration->bSignaturePosition
1030             Записывает в bSignatureRotation значение NodeConfiguration->bSignatureRotation
1031             Записывает в bSignatureScale значение NodeConfiguration->bSignatureScale
1032             Записывает в SignatureTolerance значение NodeConfiguration->SignatureTolerance
1037       Записывает в DeltaKey значение PCG::DataOverride::Keys::FPCGCompositeTransformDeltaKey(CurrentTransform, SignatureTolerance, bSignaturePosition, bSignatureRotation, bSignatureScale, DeltaName)
1040     Вызывает EditTarget.Emplace(MutablePCGComponent, HitProxy->PinStack, StorageKey, DeltaKey, bWasInDelta, CurrentTransform)
1041     Записывает в EditTarget->OriginalTransform значение CurrentTransform
1042     Записывает в EditTarget->OriginalPointIndex значение HitProxy->PointIndex
1044     Если (bWasInDelta && StateResult.Extension)
1046       Записывает в EditTarget->ActiveExtension значение StateResult.Extension
1047       Записывает в EditTarget->DeltaStructType значение StateResult.DeltaView.GetScriptStruct()
1049     Иначе
1049       Если (!bWasInDelta)
1051         Записывает в EditTarget->bDeltaDeferred значение true
1052         Записывает в EditTarget->ActiveExtension значение DeferredExtension
1053         Записывает в EditTarget->DeltaStructType значение DeferredDeltaType
1056     Вызывает ResetGizmo()
1057     Если (!EditTarget->ActiveExtension || EditTarget->ActiveExtension->UsesTRSGizmo())
1059       Вызывает SetupGizmo(GizmoManager, CurrentTransform)
1062     Вызывает RefreshKeyBindings(EditTarget->ActiveExtension)
1064     Возвращает true
1068 Возвращает false
```

<a id="sym-584527"></a>

## FPCGComponentVisualizer::ResetGizmo

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 1071 · function

```
void FPCGComponentVisualizer::ResetGizmo()
```

AST · строки 1071–1084

```
1073 Если (Gizmo.IsValid())
1075   Вызывает Gizmo->SetVisibility(false)
1076   Вызывает Gizmo->ClearActiveTarget()
1078   Если (UInteractiveGizmoManager* GizmoManager = Gizmo->GetGizmoManager())
1080     Вызывает GizmoManager->DestroyGizmo(Gizmo.Get())
1082   Вызывает Gizmo.Reset()
```

<a id="sym-584528"></a>

## FPCGComponentVisualizer::SetupGizmo

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 1086 · function

```
void FPCGComponentVisualizer::SetupGizmo(UInteractiveGizmoManager * GizmoManager,const FTransform & InitialTransform)
```

AST · строки 1086–1121

```
1088 Вызывает ResetGizmo()
1090 Если (!bRegisteredGizmoContextObject)
1092   Если (UModeManagerInteractiveToolsContext* ToolsContext = GLevelEditorModeTools().GetInteractiveToolsContext())
1094     Вызывает UE::TransformGizmoUtil::RegisterTransformGizmoContextObject(ToolsContext)
1095     Записывает в bRegisteredGizmoContextObject значение true
1099 Объявляет — ETransformGizmoSubElements TransformElements = ETransformGizmoSubElements::FullTranslateRotateScale;
1100 Записывает в Gizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GizmoManager, TransformElements, this, FString())
1101 Если (!Gizmo.IsValid())
1103   Завершает вызов без значения
1106 Объявляет — UTransformProxy* Proxy = NewObject<UTransformProxy>(Gizmo.Get());
1107 Вызывает Proxy->SetTransform(InitialTransform)
1108 Вызывает Gizmo->SetActiveTarget(Proxy, GizmoManager)
1109 Вызывает Gizmo->ReinitializeGizmoTransform(InitialTransform)
1110 Вызывает Gizmo->SetVisibility(true)
1112 Вызывает Proxy->OnTransformChanged.AddLambda([this](UTransformProxy* InProxy, const FTransform& NewTransform) { OnGizmoDragged(NewTransform); })
1117 Вызывает Proxy->OnEndTransformEdit.AddLambda([this](UTransformProxy* InProxy) { OnGizmoReleased(InProxy->GetTransform()); })
```

<a id="sym-584529"></a>

## FPCGComponentVisualizer::SetupGizmo::__anon6a5225050502

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 1113 · function

```
FPCGComponentVisualizer::SetupGizmo::__anon6a5225050502(UTransformProxy* InProxy, const FTransform& NewTransform)
```

Лямбда AST · строки 1113–1115

```
1112 Захват лямбды — [this]
1114 Вызывает OnGizmoDragged(NewTransform)
```

<a id="sym-584530"></a>

## FPCGComponentVisualizer::SetupGizmo::__anon6a5225050602

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 1118 · function

```
FPCGComponentVisualizer::SetupGizmo::__anon6a5225050602(UTransformProxy* InProxy)
```

Лямбда AST · строки 1118–1120

```
1117 Захват лямбды — [this]
1119 Вызывает OnGizmoReleased(InProxy->GetTransform())
```

<a id="sym-584531"></a>

## FPCGComponentVisualizer::RefreshKeyBindings

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 1123 · function

```
void FPCGComponentVisualizer::RefreshKeyBindings(IPCGDeltaViewportExtension * Extension)
```

AST · строки 1123–1133

```
1125 Вызывает ActiveKeyBindings.Empty()
1127 Если (!Extension)
1129   Завершает вызов без значения
1132 Записывает в ActiveKeyBindings значение Extension->GetKeyBindings()
```

<a id="sym-584532"></a>

## FPCGComponentVisualizer::EndEditing

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 1135 · function

```
void FPCGComponentVisualizer::EndEditing()
```

AST · строки 1135–1196

```
1137 Вызывает ActiveKeyBindings.Empty()
1138 Вызывает ClearActiveSelection()
1141 Объявляет — bool bPanelIsExternallyControlled = false;
1142 Если (const FPCGEditorModule* EditorModule = FModuleManager::GetModulePtr<FPCGEditorModule>("PCGEditor"))
1144   Если (const TSharedPtr<SPCGManualEditPanel> Panel = EditorModule->GetManualEditPanel())
1146     Записывает в bPanelIsExternallyControlled значение (Panel->GetMode() == EPCGManualEditPanelMode::ExternallyControlled)
1151 Объявляет — bool bAnyFlagCleared = false;
1152 Объявляет — const UPCGComponent* Component = LastPCGComponent.Get();
1153 Если (!bPanelIsExternallyControlled && Component)
1155   Если (const UPCGGraph* PCGGraph = Component->GetGraph())
1157     Перебор — for (UPCGNode* Node : PCGGraph->GetNodes())
1159       Объявляет — UPCGSettingsInterface* Settings = Node ? Node->GetSettingsInterface() : nullptr;
1160       Если (Settings && Settings->IsTemporaryManualEditingEnabled())
1162         Вызывает Settings->SetTemporaryManualEditingEnabled(false)
1163         Вызывает Node->OnNodeChangedDelegate.Broadcast(Node, EPCGChangeType::Cosmetic)
1164         Записывает в bAnyFlagCleared значение true
1171 Если (bAnyFlagCleared)
1173   Если (FPCGEditorModule* EditorModule = FModuleManager::GetModulePtr<FPCGEditorModule>("PCGEditor"))
1175     Вызывает EditorModule->UpdateManualEditPanelVisibility()
1179 Вызывает ActiveEditingNode.Reset()
1180 Вызывает CachedDeltaContext.Reset()
1182 Вызывает LastPCGComponent.Reset()
1185 Если (bRegisteredGizmoContextObject)
1187   Если (UModeManagerInteractiveToolsContext* ToolsContext = GLevelEditorModeTools().GetInteractiveToolsContext())
1189     Вызывает UE::TransformGizmoUtil::DeregisterTransformGizmoContextObject(ToolsContext)
1192   Записывает в bRegisteredGizmoContextObject значение false
1195 Вызывает FComponentVisualizer::EndEditing()
```

<a id="sym-584533"></a>

## FPCGComponentVisualizer::GetWidgetLocation

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 1198 · function

```
bool FPCGComponentVisualizer::GetWidgetLocation(const FEditorViewportClient * ViewportClient,FVector & OutLocation) const
```

AST · строки 1198–1207

```
1200 Если (EditTarget.IsSet())
1202   Записывает в OutLocation значение EditTarget->Transform.GetLocation()
1203   Возвращает true
1206 Возвращает false
```

<a id="sym-584534"></a>

## FPCGComponentVisualizer::GetCustomInputCoordinateSystem

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 1209 · function

```
bool FPCGComponentVisualizer::GetCustomInputCoordinateSystem(const FEditorViewportClient * ViewportClient,FMatrix & OutMatrix) const
```

Возвращает результат FComponentVisualizer::GetCustomInputCoordinateSystem с аргументами ViewportClient, OutMatrix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1209–1212

```
1211 Возвращает FComponentVisualizer::GetCustomInputCoordinateSystem(ViewportClient, OutMatrix)
```

<a id="sym-584535"></a>

## FPCGComponentVisualizer::HandleInputDelta

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 1214 · function

```
bool FPCGComponentVisualizer::HandleInputDelta(FEditorViewportClient * ViewportClient,FViewport * Viewport,FVector & DeltaTranslate,FRotator & DeltaRotate,FVector & DeltaScale)
```

Возвращает результат FComponentVisualizer::HandleInputDelta с аргументами ViewportClient, Viewport, DeltaTranslate, DeltaRotate, DeltaScale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1214–1218

```
1217 Возвращает FComponentVisualizer::HandleInputDelta(ViewportClient, Viewport, DeltaTranslate, DeltaRotate, DeltaScale)
```

<a id="sym-584536"></a>

## FPCGComponentVisualizer::HandleInputKey

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 1220 · function

```
bool FPCGComponentVisualizer::HandleInputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,const FKey Key,const EInputEvent Event)
```

AST · строки 1220–1235

```
1222 Если (Event == IE_Pressed && EditTarget.IsSet())
1224   Перебор — for (const FPCGDeltaKeyBinding& Binding : ActiveKeyBindings)
1226     Если (Binding.Key == Key && Binding.Action)
1228       Вызывает Binding.Action()
1229       Возвращает true
1234 Возвращает FComponentVisualizer::HandleInputKey(ViewportClient, Viewport, Key, Event)
```

<a id="sym-584537"></a>

## FPCGComponentVisualizer::GenerateContextMenu

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 1237 · function

```
TSharedPtr<SWidget> FPCGComponentVisualizer::GenerateContextMenu() const
```

AST · строки 1237–1246

```
1239 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, ComponentVisualizerActions);
1241 Вызывает MenuBuilder.AddMenuEntry(FPCGComponentVisualizerCommands::Get().RemoveAllOverrides)
1242 Вызывает MenuBuilder.AddMenuEntry(FPCGComponentVisualizerCommands::Get().RemoveSelectedOverride)
1244 Объявляет — TSharedPtr<SWidget> MenuWidget = MenuBuilder.MakeWidget();
1245 Возвращает MenuWidget
```

<a id="sym-584538"></a>

## FPCGComponentVisualizer::OnGizmoDragged

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 1248 · function

```
void FPCGComponentVisualizer::OnGizmoDragged(const FTransform & NewTransform)
```

AST · строки 1248–1255

```
1250 Если (FEditState* Selection = EditTarget.GetPtrOrNull())
1252   Записывает в Selection->Transform значение NewTransform
1253   Записывает в Selection->bGizmoDragging значение true
```

<a id="sym-584539"></a>

## FPCGComponentVisualizer::OnGizmoReleased

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 1257 · function

```
void FPCGComponentVisualizer::OnGizmoReleased(const FTransform & FinalTransform)
```

AST · строки 1257–1307

```
1259 Объявляет — using namespace PCG::ComponentVisualizer;
1261 Объявляет — FEditState* Selection = EditTarget.GetPtrOrNull();
1262 Если (!Selection || !EditTarget->PCGComponent.IsValid())
1264   Завершает вызов без значения
1267 Записывает в Selection->bGizmoDragging значение false
1269 Записывает в Selection->Transform значение FinalTransform
1271 Объявляет — FScopedTransaction Transaction(LOCTEXT("MovePointDelta", "PCG Manual Edit: Move Point"));
1272 Вызывает EditTarget->PCGComponent->Modify()
1274 Объявляет — FPCGSourceDataContainer* DataContainer = EditTarget->PCGComponent->GetExecutionState().GetSourceDataContainer();
1275 Если (!DataContainer)
1277   Завершает вызов без значения
1280 Объявляет — FSharedStruct SharedStruct = DataContainer->GetMutable<FPCGDeltaCollection>(EditTarget->StorageKey);
1281 Объявляет — FPCGDeltaCollection* Collection = SharedStruct.IsValid() ? SharedStruct.GetPtr<FPCGDeltaCollection>() : nullptr;
1286 Если (Selection->bDeltaDeferred && Collection && Selection->ActiveExtension)
1288   Записывает в Selection->bDeltaDeferred значение false
1290   Объявляет — FPCGDeltaCreateContext CreateContext;
1291   Записывает в CreateContext.ComponentBounds значение EditTarget->PCGComponent->GetTotalBounds()
1292   Записывает в CreateContext.OriginalElementIndex значение Selection->OriginalPointIndex
1294   Вызывает Selection->ActiveExtension->CreateNewDelta(EditTarget->DeltaKey, *Collection, Selection->OriginalTransform, FinalTransform, CreateContext)
1297 Объявляет — TInstancedStruct<FPCGDeltaBase>* DeltaInstancedStruct = Collection ? Collection->Find(EditTarget->DeltaKey) : nullptr;
1299 Если (DeltaInstancedStruct && Selection->ActiveExtension)
1301   Если (Selection->ActiveExtension->ApplyGizmoTransform(FinalTransform, *DeltaInstancedStruct, Selection->SelectedElementIndex))
1303     Записывает в EditTarget->bModified значение true
1304     Вызывает PCG::DeltaViewportExtension::Helpers::MarkComponentDirty(EditTarget->PCGComponent.Get(), DataContainer)
```

<a id="sym-584540"></a>

## FPCGComponentVisualizer::RestoreDelta

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 1309 · function

```
void FPCGComponentVisualizer::RestoreDelta(const FPCGDeltaKey & Key)
```

AST · строки 1309–1339

```
1311 Если (!CachedDeltaContext.DataContainer)
1313   Завершает вызов без значения
1316 Объявляет — FSharedStruct SharedStruct = CachedDeltaContext.DataContainer->GetMutable<FPCGDeltaCollection>(CachedDeltaContext.StorageKey);
1317 Объявляет — FPCGDeltaCollection* Collection = SharedStruct.IsValid() ? SharedStruct.GetPtr<FPCGDeltaCollection>() : nullptr;
1318 Если (!Collection)
1320   Завершает вызов без значения
1323 Если (UPCGComponent* PCGComponent = CachedDeltaContext.PCGComponent.Get())
1325   Объявляет — FScopedTransaction Transaction(LOCTEXT("RestoreDelta", "PCG Manual Edit: Restore Element"));
1326   Вызывает PCGComponent->Modify()
1328   Если (Collection->Remove(Key))
1330     Если (EditTarget.IsSet() && EditTarget->DeltaKey == Key)
1332       Вызывает EditTarget.Reset()
1333       Вызывает ResetGizmo()
1336     Вызывает PCG::DeltaViewportExtension::Helpers::MarkComponentDirty(PCGComponent, CachedDeltaContext.DataContainer)
```

<a id="sym-584541"></a>

## FPCGComponentVisualizer::RestoreAllDeltas

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 1341 · function

```
void FPCGComponentVisualizer::RestoreAllDeltas()
```

AST · строки 1341–1394

```
1343 Если (!CachedDeltaContext.DataContainer)
1345   Завершает вызов без значения
1348 Объявляет — FSharedStruct SharedStruct = CachedDeltaContext.DataContainer->GetMutable<FPCGDeltaCollection>(CachedDeltaContext.StorageKey);
1349 Объявляет — FPCGDeltaCollection* Collection = SharedStruct.IsValid() ? SharedStruct.GetPtr<FPCGDeltaCollection>() : nullptr;
1350 Если (!Collection)
1352   Завершает вызов без значения
1355 Объявляет — TArray<FPCGDeltaKey> RestorableKeys;
1356 Объявляет — const FPCGDeltaViewportExtensionRegistry& Registry = FPCGEditorModule::GetConstDeltaViewportExtensionRegistry();
1357 Перебор — for (const UScriptStruct* DeltaType : Registry.GetRegisteredDeltaTypes())
1359   Если (IPCGDeltaViewportExtension* Extension = Registry.GetExtension(DeltaType))
1361     Вызывает Extension->CollectRestorableKeys(*Collection, RestorableKeys)
1365 Если (RestorableKeys.Num() > 0)
1367   Если (UPCGComponent* PCGComponent = CachedDeltaContext.PCGComponent.Get())
1369     Объявляет — FScopedTransaction Transaction(LOCTEXT("RestoreAllElements", "PCG Manual Edit: Restore All Elements"));
1370     Вызывает PCGComponent->Modify()
1372     Перебор — for (const FPCGDeltaKey& Key : RestorableKeys)
1374       Вызывает Collection->Remove(Key)
1378     Если (EditTarget.IsSet())
1380       Перебор — for (const FPCGDeltaKey& Key : RestorableKeys)
1382         Если (EditTarget->DeltaKey == Key)
1384           Вызывает EditTarget.Reset()
1385           Вызывает ResetGizmo()
1386           Выходит из ближайшего цикла или switch — break;
1391     Вызывает PCG::DeltaViewportExtension::Helpers::MarkComponentDirty(PCGComponent, CachedDeltaContext.DataContainer)
```

<a id="sym-584542"></a>

## FPCGComponentVisualizer::SelectElement

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 1396 · function

```
void FPCGComponentVisualizer::SelectElement(const FPCGDeltaKey & DeltaKey,int32 ElementIndex)
```

AST · строки 1396–1460

```
1398 Если (!CachedDeltaContext.DataContainer)
1400   Завершает вызов без значения
1403 Объявляет — FSharedStruct SharedStruct = CachedDeltaContext.DataContainer->GetMutable<FPCGDeltaCollection>(CachedDeltaContext.StorageKey);
1404 Объявляет — FPCGDeltaCollection* Collection = SharedStruct.IsValid() ? SharedStruct.GetPtr<FPCGDeltaCollection>() : nullptr;
1405 Если (!Collection)
1407   Завершает вызов без значения
1410 Объявляет — TInstancedStruct<FPCGDeltaBase>* DeltaStruct = Collection->Find(DeltaKey);
1411 Если (!DeltaStruct)
1413   Завершает вызов без значения
1416 Объявляет — const UScriptStruct* DeltaStructType = DeltaStruct->GetScriptStruct();
1417 Объявляет — IPCGDeltaViewportExtension* Extension = FPCGEditorModule::GetMutableDeltaViewportExtensionRegistry().GetExtension(DeltaStructType);
1418 Если (!Extension)
1420   Завершает вызов без значения
1424 Объявляет — FTransform ElementTransform = FTransform::Identity;
1425 Объявляет — const FConstStructView DeltaView(DeltaStructType, DeltaStruct->GetMemory());
1427 Если (ElementIndex != INDEX_NONE)
1429   Объявляет — TArray<FInsertedViewportElement> InsertedElements;
1430   Вызывает Extension->GetInsertedElements(*Collection, InsertedElements)
1431   Перебор — for (const FInsertedViewportElement& Inserted : InsertedElements)
1433     Если (Inserted.DeltaKey == DeltaKey && Inserted.ElementIndex == ElementIndex)
1435       Записывает в ElementTransform значение Inserted.Transform
1436       Выходит из ближайшего цикла или switch — break;
1440 Иначе
1442   Записывает в ElementTransform значение Extension->GetDisplayTransform(FTransform::Identity, DeltaView)
1445 Вызывает EditTarget.Emplace(CachedDeltaContext.PCGComponent.Get(), CachedDeltaContext.PinStack, CachedDeltaContext.StorageKey, DeltaKey, /*bWasInDelta=*/true, ElementTransform)
1446 Записывает в EditTarget->OriginalTransform значение ElementTransform
1447 Записывает в EditTarget->ActiveExtension значение Extension
1448 Записывает в EditTarget->DeltaStructType значение DeltaStructType
1449 Записывает в EditTarget->SelectedElementIndex значение ElementIndex
1451 Вызывает ResetGizmo()
1452 Объявляет — UModeManagerInteractiveToolsContext* ToolsContext = GLevelEditorModeTools().GetInteractiveToolsContext();
1453 Объявляет — UInteractiveGizmoManager* GizmoManager = ToolsContext ? ToolsContext->GizmoManager.Get() : nullptr;
1454 Если (Extension->UsesTRSGizmo() && GizmoManager)
1456   Вызывает SetupGizmo(GizmoManager, ElementTransform)
1459 Вызывает RefreshKeyBindings(Extension)
```

<a id="sym-584543"></a>

## FPCGComponentVisualizer::RemoveAllDeltas

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 1462 · function

```
void FPCGComponentVisualizer::RemoveAllDeltas()
```

AST · строки 1462–1477

```
1466 Если (UPCGComponent* PCGComponent = CachedDeltaContext.IsValid() ? CachedDeltaContext.PCGComponent.Get() : nullptr)
1468   Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveAllElements", "PCG Manual Edit: Remove All Elements"));
1469   Вызывает PCGComponent->Modify()
1471   Вызывает CachedDeltaContext.DataContainer->Remove(CachedDeltaContext.StorageKey)
1472   Вызывает PCG::DeltaViewportExtension::Helpers::MarkComponentDirty(PCGComponent, CachedDeltaContext.DataContainer)
1473   Вызывает CachedDeltaContext.Reset()
1476 Вызывает ClearActiveSelection()
```

<a id="sym-584544"></a>

## FPCGComponentVisualizer::RemoveSelectedDeltas

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 1479 · function

```
void FPCGComponentVisualizer::RemoveSelectedDeltas()
```

AST · строки 1479–1506

```
1481 Если (EditTarget.IsSet())
1483   Если (UPCGComponent* PCGComponent = EditTarget->PCGComponent.Get())
1485     Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveSelectedElement", "PCG Manual Edit: Remove Selected Element"));
1486     Вызывает PCGComponent->Modify()
1488     Объявляет — FPCGSourceDataContainer* DataContainer = PCGComponent->GetExecutionState().GetSourceDataContainer();
1489     Если (!DataContainer)
1491       Завершает вызов без значения
1494     Объявляет — FSharedStruct SharedStruct = DataContainer->GetMutable<FPCGDeltaCollection>(EditTarget->StorageKey);
1495     Если (FPCGDeltaCollection* Collection = SharedStruct.IsValid() ? SharedStruct.GetPtr<FPCGDeltaCollection>() : nullptr)
1497       Вызывает Collection->Remove(EditTarget->DeltaKey)
1500     Вызывает EditTarget.Reset()
1501     Вызывает ClearActiveSelection()
1503     Вызывает PCG::DeltaViewportExtension::Helpers::MarkComponentDirty(PCGComponent, DataContainer)
```

<a id="sym-584545"></a>

## FPCGComponentVisualizer::HasSelection

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 1508 · function

```
bool FPCGComponentVisualizer::HasSelection() const
```

AST · строки 1508–1511

```
1510 Возвращает EditTarget.IsSet() && EditTarget->PCGComponent.IsValid()
```

<a id="sym-584546"></a>

## FPCGComponentVisualizer::ClearActiveSelection

Plugins/PCG/Source/PCGEditor/Private/PCGComponentVisualizer.cpp, строка 1513 · function

```
void FPCGComponentVisualizer::ClearActiveSelection()
```

AST · строки 1513–1527

```
1515 Если (EditTarget.IsSet())
1517   Если (!EditTarget->bWasInDelta && !EditTarget->bModified && !EditTarget->bDeltaDeferred)
1521     Вызывает RemoveSelectedDeltas()
1525 Вызывает EditTarget.Reset()
1526 Вызывает ResetGizmo()
```

<a id="sym-584547"></a>

## FPCGEditor::GetPCGEditorGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 147 · function

```
UPCGEditorGraph * FPCGEditor::GetPCGEditorGraph(UPCGGraph * InGraph)
```

Выбирает возвращаемое выражение по условию InGraph. При истинном условии вычисляется InGraph->PCGEditorGraph, при ложном — nullptr.

AST · строки 147–150

```
149 Возвращает InGraph ? InGraph->PCGEditorGraph : nullptr
```

<a id="sym-584548"></a>

## FPCGEditor::GetPCGEditorGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 152 · function

```
UPCGEditorGraph * FPCGEditor::GetPCGEditorGraph(const UPCGNode * InNode)
```

AST · строки 152–156

```
154 Объявляет — UPCGGraph* PCGGraph = InNode ? Cast<UPCGGraph>(InNode->GetOuter()) : nullptr;
155 Возвращает GetPCGEditorGraph(PCGGraph)
```

<a id="sym-584549"></a>

## FPCGEditor::GetPCGEditorGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 158 · function

```
UPCGEditorGraph * FPCGEditor::GetPCGEditorGraph(const UPCGSettings * InSettings)
```

AST · строки 158–162

```
160 Объявляет — UPCGNode* PCGNode = InSettings ? Cast<UPCGNode>(InSettings->GetOuter()) : nullptr;
161 Возвращает GetPCGEditorGraph(PCGNode)
```

<a id="sym-584550"></a>

## FPCGEditor::InitializePCGEditorGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 164 · function

```
void FPCGEditor::InitializePCGEditorGraph(UPCGGraph * InGraph)
```

AST · строки 164–185

```
167 Объявляет — const TSubclassOf<UPCGEditorGraphSchema> SchemaClass = GetSchemaClass();
168 Объявляет — const bool bShouldUpdateSchema = !InGraph->PCGEditorGraph || InGraph->PCGEditorGraph->Schema != SchemaClass || !InGraph->PCGEditorGraph->GetPCGGraph();
169 Если (!InGraph->PCGEditorGraph)
171   Записывает в InGraph->PCGEditorGraph значение NewObject<UPCGEditorGraph>(InGraph, UPCGEditorGraph::StaticClass(), NAME_None, RF_Transactional | RF_Transient)
174 Если (bShouldUpdateSchema)
176   Записывает в InGraph->PCGEditorGraph->Schema значение SchemaClass
177   Вызывает InGraph->PCGEditorGraph->InitFromNodeGraph(InGraph)
181 Если (InGraph == MainGraph || InGraph->GetEmbeddedParentGraph() == MainGraph)
183   Вызывает InGraph->PCGEditorGraph->SetEditor(SharedThis(this))
```

<a id="sym-584551"></a>

## FPCGEditor::GetOrCreatePCGEditorGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 187 · function

```
UPCGEditorGraph * FPCGEditor::GetOrCreatePCGEditorGraph(UPCGGraph * InPCGGraph)
```

AST · строки 187–196

```
189 Объявляет — UPCGEditorGraph* PCGEditorGraph = GetPCGEditorGraph(InPCGGraph);
190 Если (!PCGEditorGraph)
192   Вызывает InitializePCGEditorGraph(InPCGGraph)
195 Возвращает GetPCGEditorGraph(InPCGGraph)
```

<a id="sym-584552"></a>

## FPCGEditor::Initialize

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 198 · function

```
void FPCGEditor::Initialize(const EToolkitMode::Type InMode,const TSharedPtr<class IToolkitHost> & InToolkitHost,UPCGGraph * InPCGGraph,UObject * InObjectToEdit)
```

AST · строки 198–271

```
200 Записывает в InObjectToEdit значение InObjectToEdit != nullptr ? InObjectToEdit : InPCGGraph
202 Вызывает InspectionDataManager.OnInspectedStackChangedDelegate.AddSP(SharedThis(this), &FPCGEditor::UpdateAfterInspectedStackChanged)
204 Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
206   Вызывает PCGEditorModule->OnPermissionModeChanged().AddRaw(this, &FPCGEditor::OnPermissionChanged)
209 Вызывает FPCGModule::GetGraphExecutionRegistry().OnGraphExecutionSourcesChanged().AddRaw(this, &FPCGEditor::OnGraphExecutionSourcesChanged)
211 Записывает в MainGraph значение InPCGGraph
213 Вызывает UpdateDefaultExecutionSource()
215 Вызывает InitializePCGEditorGraph(MainGraph)
217 Вызывает GetOrCreateCodeEditorWidget()
219 Вызывает BindCommands()
221 Вызывает MainGraph->OnGraphChangedDelegate.AddRaw(this, &FPCGEditor::OnGraphChanged)
222 Вызывает MainGraph->OnNodeSourceCompiledDelegate.AddRaw(this, &FPCGEditor::OnNodeSourceCompiled)
225 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
226 Вызывает LevelEditor.OnMapChanged().AddRaw(this, &FPCGEditor::OnMapChanged)
229 Вызывает FEditorDelegates::PostPIEStarted.AddRaw(this, &FPCGEditor::OnPostPIEStarted)
230 Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FPCGEditor::OnEndPIE)
232 Если (UPCGEngineSubsystem* EngineSubsystem = UPCGEngineSubsystem::Get())
234   Вызывает EngineSubsystem->GetOnPCGSourceGenerationDone().AddRaw(this, &FPCGEditor::OnSourceGenerationDone)
237 Если (GEditor)
239   Вызывает RegisterDelegatesForWorld(GEditor->GetEditorWorldContext().World())
242   Вызывает RegisterDelegatesForWorld(GEditor->PlayWorld.Get())
245 Записывает в DocumentManager значение MakeShared<FDocumentTracker>(PCGEditorTabs::GraphEditorID)
247 Объявляет — const FName PCGGraphEditorAppName = FName(TEXT("PCGEditorApp"));
248 Вызывает InitAssetEditor(InMode, InToolkitHost, PCGGraphEditorAppName, FTabManager::FLayout::NullLayout, /*bCreateDefaultStandaloneMenu=*/ true, /*bCreateDefaultToolbar=*/ true, InObjectToEdit)
251 Перебор — for (UEdGraphNode* EdGraphNode : GetMainEditorGraph()->Nodes)
253   Если (UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<UPCGEditorGraphNodeBase>(EdGraphNode))
255     Вызывает PCGEditorGraphNode->SetInspected(false)
259 Объявляет — TSharedPtr<FPCGEditor> ThisPtr = SharedThis<FPCGEditor>(this);
260 Вызывает DocumentManager->Initialize(AsShared())
261 Объявляет — TSharedPtr<FDocumentTabFactory> DocumentTabFactoryPtr = MakeShareable(new FPCGGraphEditorDocumentTabFactory(ThisPtr, FPCGGraphEditorDocumentTabFactory::FOnCreateGraphEditorWidget::CreateSP(this, &FPCGEditor::CreateGraphEditorWidget)));
264 Записывает в DocumentTabFactory значение DocumentTabFactoryPtr
265 Вызывает DocumentManager->RegisterDocumentFactory(DocumentTabFactoryPtr)
267 Вызывает AddApplicationMode(FPCGEditorDefaultMode::StaticName(), MakeShared<FPCGEditorDefaultMode>(ThisPtr))
268 Вызывает SetCurrentMode(FPCGEditorDefaultMode::StaticName())
270 Вызывает NotifyModuleManualEditStateChanged()
```

<a id="sym-584553"></a>

## FPCGEditor::GetMainGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 273 · function

```
UPCGGraph * FPCGEditor::GetMainGraph() const
```

AST · строки 273–276

```
275 Возвращает MainGraph
```

<a id="sym-584554"></a>

## FPCGEditor::GetFocusedGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 278 · function

```
UPCGGraph * FPCGEditor::GetFocusedGraph() const
```

AST · строки 278–289

```
280 Если (TSharedPtr<SGraphEditor> GraphEditor = GetFocusedGraphEditorWidget())
282   Если (UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(GraphEditor->GetCurrentGraph()))
284     Возвращает EditorGraph->GetPCGGraph()
288 Возвращает GetMainGraph()
```

<a id="sym-584555"></a>

## FPCGEditor::GetMainEditorGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 291 · function

```
UPCGEditorGraph * FPCGEditor::GetMainEditorGraph() const
```

Выбирает возвращаемое выражение по условию MainGraph. При истинном условии вычисляется MainGraph->PCGEditorGraph, при ложном — nullptr.

AST · строки 291–294

```
293 Возвращает MainGraph ? MainGraph->PCGEditorGraph : nullptr
```

<a id="sym-584556"></a>

## FPCGEditor::GetFocusedEditorGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 296 · function

```
UPCGEditorGraph * FPCGEditor::GetFocusedEditorGraph() const
```

AST · строки 296–300

```
298 Объявляет — UPCGGraph* FocusedGraph = GetFocusedGraph();
299 Возвращает FocusedGraph ? FocusedGraph->PCGEditorGraph.Get() : GetMainEditorGraph()
```

<a id="sym-584557"></a>

## FPCGEditor::GetAssetEditorMode

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 302 · function

```
UPCGAssetEditorMode * FPCGEditor::GetAssetEditorMode(int32 Index) const
```

AST · строки 302–312

```
304 Если (Index >= 0 && Index < PCGEditorTabs::NumViewportTabs && ViewportModeManagers[Index].IsValid())
306   Возвращает Cast<UPCGAssetEditorMode>(ViewportModeManagers[Index]->GetActiveScriptableMode(UPCGAssetEditorMode::EM_PCGAssetEditorModeId))
308 Иначе
310   Возвращает nullptr
```

<a id="sym-584558"></a>

## FPCGEditor::NavigateTab

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 314 · function

```
void FPCGEditor::NavigateTab(FDocumentTracker::EOpenDocumentCause InCause)
```

AST · строки 314–318

```
316 Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(nullptr);
317 Вызывает DocumentManager->OpenDocument(Payload, InCause)
```

<a id="sym-584559"></a>

## FPCGEditor::OpenDocument

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 320 · function

```
TSharedPtr<SDockTab> FPCGEditor::OpenDocument(UPCGGraph * InPCGGraph,FDocumentTracker::EOpenDocumentCause InCause)
```

AST · строки 320–334

```
322 Вызывает check(InPCGGraph)
324 Вызывает InitializePCGEditorGraph(InPCGGraph)
326 Объявляет — UPCGEditorGraph* PCGEditorGraph = InPCGGraph->GetEditorGraph();
327 Если (!PCGEditorGraph)
329   Возвращает nullptr
332 Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(PCGEditorGraph);
333 Возвращает DocumentManager->OpenDocument(Payload, InCause)
```

<a id="sym-584560"></a>

## FPCGEditor::CloseDocument

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 336 · function

```
void FPCGEditor::CloseDocument(UPCGGraph * InPCGGraph)
```

AST · строки 336–348

```
338 Вызывает check(InPCGGraph)
340 Объявляет — UPCGEditorGraph* PCGEditorGraph = InPCGGraph->GetEditorGraph();
341 Если (!PCGEditorGraph)
343   Завершает вызов без значения
346 Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(PCGEditorGraph);
347 Вызывает DocumentManager->CloseTab(Payload)
```

<a id="sym-584561"></a>

## FPCGEditor::OpenEditorForGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 350 · function

```
FPCGEditor * FPCGEditor::OpenEditorForGraph(UPCGGraph * InPCGGraph)
```

AST · строки 350–365

```
352 Если (MainGraph == InPCGGraph || MainGraph->ContainsEmbeddedSubgraph(InPCGGraph))
354   Вызывает OpenDocument(InPCGGraph, FDocumentTracker::EOpenDocumentCause::OpenNewDocument)
355   Возвращает this
357 Иначе
357   Если (GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(InPCGGraph))
359     Объявляет — TSharedPtr<FPCGEditor> PCGEditor = InPCGGraph->GetEditorGraph() && InPCGGraph->GetEditorGraph()->GetEditor().IsValid() ? InPCGGraph->GetEditorGraph()->GetEditor().Pin() : nullptr;
360     Вызывает PCGEditor->OpenDocument(InPCGGraph, FDocumentTracker::OpenNewDocument)
361     Возвращает PCGEditor.Get()
364 Возвращает nullptr
```

<a id="sym-584562"></a>

## FPCGEditor::OpenAssets

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 367 · function

```
void FPCGEditor::OpenAssets(const FAssetOpenArgs & OpenArgs)
```

AST · строки 367–391

```
369 Перебор — for (UPCGGraph* PCGGraph : OpenArgs.LoadObjects<UPCGGraph>())
371   Объявляет — UPCGGraph* GraphToOpen = PCGGraph;
372   Если (UPCGGraph* MainGraph = PCGGraph->GetEmbeddedParentGraph())
374     Записывает в GraphToOpen значение MainGraph
377   Объявляет — TSharedPtr<FPCGEditor> PCGEditor = GraphToOpen->GetEditorGraph() && GraphToOpen->GetEditorGraph()->GetEditor().IsValid() ? GraphToOpen->GetEditorGraph()->GetEditor().Pin() : nullptr;
378   Если (!PCGEditor)
380     Записывает в PCGEditor значение MakeShared<FPCGEditor>()
381     Вызывает PCGEditor->Initialize(EToolkitMode::Standalone, OpenArgs.ToolkitHost, GraphToOpen)
382     Вызывает GraphToOpen->GetEditorGraph()->SetEditor(PCGEditor)
386   Если (PCGGraph != GraphToOpen)
388     Вызывает PCGEditor->OpenDocument(PCGGraph, FDocumentTracker::OpenNewDocument)
```

<a id="sym-584563"></a>

## FPCGEditor::SetStackBeingInspectedFromAnotherEditor

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 393 · function

```
void FPCGEditor::SetStackBeingInspectedFromAnotherEditor(const FPCGStack & FullStack)
```

AST · строки 393–399

```
395 Если (DebugObjectTreeWidget)
397   Вызывает DebugObjectTreeWidget->SetDebugObjectFromStackFromAnotherEditor(FullStack)
```

<a id="sym-584564"></a>

## FPCGEditor::SetStackBeingInspected

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 401 · function

```
void FPCGEditor::SetStackBeingInspected(const FPCGStack & FullStack)
```

Передаёт управление InspectionDataManager.SetStackBeingInspected с аргументами FullStack. Сам вызов записан как отдельная инструкция.

AST · строки 401–404

```
403 Вызывает InspectionDataManager.SetStackBeingInspected(FullStack)
```

<a id="sym-584565"></a>

## FPCGEditor::OnSourceGenerated

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 406 · function

```
void FPCGEditor::OnSourceGenerated(IPCGGraphExecutionSource * InSource)
```

AST · строки 406–414

```
408 Если (DebugObjectTreeWidget)
410   Вызывает DebugObjectTreeWidget->RequestRefresh()
413 Вызывает InspectionDataManager.OnSourceGenerated(InSource)
```

<a id="sym-584566"></a>

## FPCGEditor::OnValidateNodeTitle

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 416 · function

```
bool FPCGEditor::OnValidateNodeTitle(const FText & NewName,UEdGraphNode * GraphNode,FText & OutErrorMessage)
```

AST · строки 416–428

```
418 Если (UPCGEditorGraphNode* PCGGraphNode = Cast<UPCGEditorGraphNode>(GraphNode))
420   Возвращает PCGGraphNode->OnValidateNodeTitle(NewName, OutErrorMessage)
422 Иначе
422   Если (GraphNode && GraphNode->IsA<UEdGraphNode_Comment>())
424     Возвращает true
427 Возвращает false
```

<a id="sym-584567"></a>

## FPCGEditor::OnPermissionChanged

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 430 · function

```
void FPCGEditor::OnPermissionChanged(EPCGEditorPermissionMode InPermissionMode)
```

Передаёт управление CloseWindow с аргументами EAssetEditorCloseReason::EditorRefreshRequested. Сам вызов записан как отдельная инструкция.

AST · строки 430–434

```
433 Вызывает CloseWindow(EAssetEditorCloseReason::EditorRefreshRequested)
```

<a id="sym-584568"></a>

## FPCGEditor::UpdateAfterInspectedStackChanged

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 436 · function

```
void FPCGEditor::UpdateAfterInspectedStackChanged(const FPCGStack & FullStack)
```

AST · строки 436–481

```
438 Объявляет — const bool bValidStack = !FullStack.GetStackFrames().IsEmpty();
440 Объявляет — IPCGGraphExecutionSource* Source = InspectionDataManager.GetPCGSourceBeingInspected();
442 Если (bValidStack)
444   Если (MainGraph)
446     Вызывает MainGraph->EnableInspection(FullStack)
449   Если (Source)
453     Объявляет — const bool bHasBeenGeneratedThisSession = Source->GetExecutionState().IsGenerated() && Source->GetExecutionState().WasGeneratedThisSession();
454     Объявляет — const bool bWasAborted = LastExecutionStatus.IsSet() && LastExecutionStatus.GetValue().Key == Source && LastExecutionStatus.GetValue().Value == EPCGGenerationStatus::Aborted;
455     Объявляет — const bool bWasInspecting = Source->GetExecutionState().GetInspection().IsInspecting();
456     Объявляет — const bool bNeedsInspection = Algo::AnyOf(AttributesWidgets, [](const TSharedPtr<SPCGEditorGraphAttributeListView>& ALV) { return ALV.IsValid() && ALV->GetNodeBeingInspected() != nullptr; });
458     Если (!bHasBeenGeneratedThisSession || (bNeedsInspection && !bWasInspecting))
460       Вызывает Source->GetExecutionState().GetInspection().EnableInspection()
463       Если (!bWasAborted)
465         Вызывает UpdateDebugAfterSourceSelection(Source, Source, true)
470 Иначе
470   Если (MainGraph)
472     Вызывает MainGraph->DisableInspection()
476 Объявляет — IPCGBaseSubsystem* Subsystem = GetSubsystem();
477 Объявляет — const bool CacheDebuggingEnabled = Subsystem && Subsystem->IsGraphCacheDebuggingEnabled();
478 Объявляет — const EPCGChangeType InitialChangeType = CacheDebuggingEnabled ? EPCGChangeType::Cosmetic : EPCGChangeType::None;
480 Вызывает RefreshEditorNodeVisualization(Source, &FullStack, InitialChangeType)
```

<a id="sym-584569"></a>

## FPCGEditor::UpdateAfterInspectedStackChanged::__anonbea4e86b0102

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 456 · function

```
FPCGEditor::UpdateAfterInspectedStackChanged::__anonbea4e86b0102(const TSharedPtr<SPCGEditorGraphAttributeListView>& ALV)
```

Лямбда AST · строки 456–456

```
456 Захват лямбды — []
456 Возвращает ALV.IsValid() && ALV->GetNodeBeingInspected() != nullptr
```

<a id="sym-584570"></a>

## FPCGEditor::RefreshEditorNodeVisualization

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 483 · function

```
void FPCGEditor::RefreshEditorNodeVisualization(const IPCGGraphExecutionSource * InSource,const FPCGStack * InStack,EPCGChangeType InitialChangeType) const
```

AST · строки 483–519

```
485 Объявляет — const auto RefreshNodes = [InSource, InStack, InitialChangeType](UPCGEditorGraph* EditorGraph) { if (!EditorGraph) { return; } for (UEdGraphNode* Node : EditorGraph->Nodes) { if (UPCGEditorGraphNodeBase* PCGNode = Cast<UPCGEditorGraphNodeBase>(Node)) { EPCGChangeType ChangeType = InitialChangeType; ChangeType |= PCGNode->UpdateErrorsAndWarnings(); ChangeType |= PCGNode->UpdateStructuralVisualization(InSource, InStack); ChangeType |= PCGNode->UpdateGPUVisualization(InSource, InStack); ChangeType |= PCGNode->UpdateOverrideVisualization(InSource, InStack); if (ChangeType != EPCGChangeType::None) { PCGNode->ReconstructNode(); } } } };
509 Вызывает check(GetMainEditorGraph())
510 Вызывает RefreshNodes(GetMainEditorGraph())
512 Если (MainGraph)
514   Перебор — for (const UPCGGraph* EmbeddedSubgraph : MainGraph->GetEmbeddedSubgraphs())
516     Вызывает RefreshNodes(EmbeddedSubgraph ? EmbeddedSubgraph->PCGEditorGraph.Get() : nullptr)
```

<a id="sym-584571"></a>

## FPCGEditor::RefreshEditorNodeVisualization::__anonbea4e86b0202

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 486 · function

```
FPCGEditor::RefreshEditorNodeVisualization::__anonbea4e86b0202(UPCGEditorGraph* EditorGraph)
```

Лямбда AST · строки 486–507

```
485 Захват лямбды — [InSource, InStack, InitialChangeType]
487 Если (!EditorGraph)
489   Завершает вызов без значения
491 Перебор — for (UEdGraphNode* Node : EditorGraph->Nodes)
493   Если (UPCGEditorGraphNodeBase* PCGNode = Cast<UPCGEditorGraphNodeBase>(Node))
495     Объявляет — EPCGChangeType ChangeType = InitialChangeType;
496     Обновляет ChangeType операцией |= с PCGNode->UpdateErrorsAndWarnings()
497     Обновляет ChangeType операцией |= с PCGNode->UpdateStructuralVisualization(InSource, InStack)
498     Обновляет ChangeType операцией |= с PCGNode->UpdateGPUVisualization(InSource, InStack)
499     Обновляет ChangeType операцией |= с PCGNode->UpdateOverrideVisualization(InSource, InStack)
501     Если (ChangeType != EPCGChangeType::None)
503       Вызывает PCGNode->ReconstructNode()
```

<a id="sym-584572"></a>

## FPCGEditor::ClearStackBeingInspected

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 521 · function

```
void FPCGEditor::ClearStackBeingInspected()
```

AST · строки 521–527

```
523 Если (GetStackBeingInspected())
525   Вызывает SetStackBeingInspected(FPCGStack())
```

<a id="sym-584573"></a>

## FPCGEditor::GetPCGComponentBeingInspected

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 529 · function

```
UPCGComponent * FPCGEditor::GetPCGComponentBeingInspected() const
```

AST · строки 529–532

```
531 Возвращает const_cast<UPCGComponent*>(Cast<UPCGComponent>(GetPCGSourceBeingInspected()))
```

<a id="sym-584574"></a>

## FPCGEditor::GetPCGSourceBeingInspected

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 534 · function

```
IPCGGraphExecutionSource * FPCGEditor::GetPCGSourceBeingInspected() const
```

Возвращает результат InspectionDataManager.GetPCGSourceBeingInspected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–537

```
536 Возвращает InspectionDataManager.GetPCGSourceBeingInspected()
```

<a id="sym-584575"></a>

## FPCGEditor::UpdateDebugAfterSourceSelection

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 539 · function

```
void FPCGEditor::UpdateDebugAfterSourceSelection(IPCGGraphExecutionSource * InOldSource,IPCGGraphExecutionSource * InNewSource,bool bInNewSourceStartedInspecting)
```

AST · строки 539–613

```
541 Если (!ensure(MainGraph))
543   Завершает вызов без значения
546 Объявляет — auto RefreshSource = [](IPCGGraphExecutionSource* Source) { if (!ensure(Source)) { return; } // GenerateAtRuntime sources should be refreshed through the runtime gen scheduler. if (Source->GetExecutionState().IsManagedByRuntimeGenSystem()) { if (UPCGSubsystem* WorldSubsystem = GetWorldSubsystem()) { // We don't want to do a full cleanup if we're setting the debug object, since full cleanup destroys the source, which is the debug object itself! WorldSubsystem->RefreshRuntimeGenExecutionSource(Source); } } else { IPCGGraphExecutionState::FGenerateParams GenerateParams; GenerateParams.bEvenIfAlreadyGenerated = true; Source->GetExecutionState().Generate(GenerateParams); } };
572 Если (!MainGraph->DebugFlagAppliesToIndividualComponents())
574   Если (InNewSource && bInNewSourceStartedInspecting)
576     Вызывает RefreshSource(InNewSource)
579   Завершает вызов без значения
583 Если (!InOldSource)
585   Если (InNewSource && bInNewSourceStartedInspecting)
589     Вызывает RefreshSource(InNewSource->GetExecutionState().GetOriginalSource())
592 Иначе
594   Объявляет — const bool bDebugFlagSetOnAnyNode = Algo::AnyOf(MainGraph->GetNodes(), [](const UPCGNode* InNode) { return InNode && InNode->GetSettings() && InNode->GetSettings()->bDebug; });
600   Если (InNewSource != InOldSource && (InNewSource || bDebugFlagSetOnAnyNode))
603     Вызывает RefreshSource(InOldSource->GetExecutionState().GetOriginalSource())
607   Если (InNewSource && bInNewSourceStartedInspecting)
610     Вызывает RefreshSource(InNewSource->GetExecutionState().GetOriginalSource())
```

<a id="sym-584576"></a>

## FPCGEditor::UpdateDebugAfterSourceSelection::__anonbea4e86b0302

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 547 · function

```
FPCGEditor::UpdateDebugAfterSourceSelection::__anonbea4e86b0302(IPCGGraphExecutionSource* Source)
```

Лямбда AST · строки 547–569

```
546 Захват лямбды — []
548 Если (!ensure(Source))
550   Завершает вызов без значения
554 Если (Source->GetExecutionState().IsManagedByRuntimeGenSystem())
556   Если (UPCGSubsystem* WorldSubsystem = GetWorldSubsystem())
559     Вызывает WorldSubsystem->RefreshRuntimeGenExecutionSource(Source)
562 Иначе
564   Объявляет — IPCGGraphExecutionState::FGenerateParams GenerateParams;
565   Записывает в GenerateParams.bEvenIfAlreadyGenerated значение true
567   Вызывает Source->GetExecutionState().Generate(GenerateParams)
```

<a id="sym-584577"></a>

## FPCGEditor::UpdateDebugAfterSourceSelection::__anonbea4e86b0402

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 595 · function

```
FPCGEditor::UpdateDebugAfterSourceSelection::__anonbea4e86b0402(const UPCGNode* InNode)
```

Лямбда AST · строки 595–597

```
594 Захват лямбды — []
596 Возвращает InNode && InNode->GetSettings() && InNode->GetSettings()->bDebug
```

<a id="sym-584578"></a>

## FPCGEditor::GetStackBeingInspected

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 615 · function

```
const FPCGStack * FPCGEditor::GetStackBeingInspected() const
```

AST · строки 615–619

```
617 Объявляет — const FPCGStack& StackBeingInspected = InspectionDataManager.GetStackBeingInspected();
618 Возвращает StackBeingInspected.GetStackFrames().IsEmpty() ? nullptr : &StackBeingInspected
```

<a id="sym-584579"></a>

## FPCGEditor::SetSourceEditorTargetObject

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 621 · function

```
void FPCGEditor::SetSourceEditorTargetObject(UObject * InObject)
```

AST · строки 621–627

```
623 Если (CodeEditorWidget.IsValid())
625   Вызывает CodeEditorWidget->SetTextProviderObject(InObject)
```

<a id="sym-584580"></a>

## FPCGEditor::JumpToNode

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 629 · function

```
void FPCGEditor::JumpToNode(const UEdGraphNode * InNode)
```

AST · строки 629–635

```
631 Если (TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget())
633   Вызывает FocusedGraphWidget->JumpToNode(InNode)
```

<a id="sym-584581"></a>

## FPCGEditor::GetEditorNode

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 637 · function

```
UPCGEditorGraphNodeBase * FPCGEditor::GetEditorNode(const UPCGNode * InNode)
```

AST · строки 637–662

```
639 Если (!InNode)
641   Возвращает nullptr
644 Объявляет — UPCGGraph* OuterGraph = InNode->GetTypedOuter<UPCGGraph>();
645 Если (!OuterGraph || !OuterGraph->GetEditorGraph())
647   Возвращает nullptr
650 Перебор — for (UEdGraphNode* EdGraphNode : OuterGraph->GetEditorGraph()->Nodes)
652   Если (UPCGEditorGraphNodeBase* PCGEdGraphNode = Cast<UPCGEditorGraphNodeBase>(EdGraphNode))
654     Если (PCGEdGraphNode->GetPCGNode() == InNode)
656       Возвращает PCGEdGraphNode
661 Возвращает nullptr
```

<a id="sym-584582"></a>

## FPCGEditor::JumpToNode

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 664 · function

```
void FPCGEditor::JumpToNode(const UPCGNode * InNode)
```

AST · строки 664–670

```
666 Если (const UPCGEditorGraphNodeBase* EditorNode = GetEditorNode(InNode))
668   Вызывает JumpToNode(EditorNode)
```

<a id="sym-584583"></a>

## FPCGEditor::GetPanelID

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 673 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FName FPCGEditor::GetPanelID(const EPCGEditorPanel Panel) const
```

AST · строки 673–722

```
675 Выбор ветви — switch (Panel)
677   Ветка EPCGEditorPanel::Attributes1
678     Возвращает PCGEditorTabs::AttributesID[0]
679   Ветка EPCGEditorPanel::Attributes2
680     Возвращает PCGEditorTabs::AttributesID[1]
681   Ветка EPCGEditorPanel::Attributes3
682     Возвращает PCGEditorTabs::AttributesID[2]
683   Ветка EPCGEditorPanel::Attributes4
684     Возвращает PCGEditorTabs::AttributesID[3]
685   Ветка EPCGEditorPanel::DebugObjectTree
686     Возвращает PCGEditorTabs::DebugObjectID
687   Ветка EPCGEditorPanel::Determinism
688     Возвращает PCGEditorTabs::DeterminismID
689   Ветка EPCGEditorPanel::Find
690     Возвращает PCGEditorTabs::FindID
691   Ветка EPCGEditorPanel::GraphEditor
692     Возвращает PCGEditorTabs::GraphEditorID
693   Ветка EPCGEditorPanel::Log
694     Возвращает PCGEditorTabs::LogID
695   Ветка EPCGEditorPanel::NodePalette
696     Возвращает PCGEditorTabs::PaletteID
697   Ветка EPCGEditorPanel::NodeSource
698     Возвращает PCGEditorTabs::CodeEditorID
699   Ветка EPCGEditorPanel::Profiling
700     Возвращает PCGEditorTabs::ProfilingID
701   Ветка EPCGEditorPanel::PropertyDetails1
702     Возвращает PCGEditorTabs::PropertyDetailsID[0]
703   Ветка EPCGEditorPanel::PropertyDetails2
704     Возвращает PCGEditorTabs::PropertyDetailsID[1]
705   Ветка EPCGEditorPanel::PropertyDetails3
706     Возвращает PCGEditorTabs::PropertyDetailsID[2]
707   Ветка EPCGEditorPanel::PropertyDetails4
708     Возвращает PCGEditorTabs::PropertyDetailsID[3]
709   Ветка EPCGEditorPanel::UserParams
710     Возвращает PCGEditorTabs::UserParamsID
711   Ветка EPCGEditorPanel::Viewport1
712     Возвращает PCGEditorTabs::ViewportID[0]
713   Ветка EPCGEditorPanel::Viewport2
714     Возвращает PCGEditorTabs::ViewportID[1]
715   Ветка EPCGEditorPanel::Viewport3
716     Возвращает PCGEditorTabs::ViewportID[2]
717   Ветка EPCGEditorPanel::Viewport4
718     Возвращает PCGEditorTabs::ViewportID[3]
719   Ветка default
720     Возвращает NAME_None
```

<a id="sym-584584"></a>

## FPCGEditor::BringFocusToPanel

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 725 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FPCGEditor::BringFocusToPanel(FName PanelID) const
```

AST · строки 725–734

```
727 Если (PanelID != NAME_None)
729   Если (const TSharedPtr<SDockTab> Tab = TabManager->TryInvokeTab(PanelID))
731     Вызывает Tab->DrawAttention()
```

<a id="sym-584585"></a>

## FPCGEditor::CloseGraphPanel

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 736 · function

```
void FPCGEditor::CloseGraphPanel(FName PanelID) const
```

AST · строки 736–745

```
738 Если (PanelID != NAME_None)
740   Если (const TSharedPtr<SDockTab> Tab = TabManager->FindExistingLiveTab(PanelID))
742     Вызывает Tab->RequestCloseTab()
```

<a id="sym-584586"></a>

## FPCGEditor::IsPanelCurrentlyOpen

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 747 · function

```
bool FPCGEditor::IsPanelCurrentlyOpen(FName PanelID) const
```

AST · строки 747–750

```
749 Возвращает TabManager.IsValid() && TabManager->FindExistingLiveTab(PanelID)
```

<a id="sym-584587"></a>

## FPCGEditor::IsPanelCurrentlyForeground

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 752 · function

```
bool FPCGEditor::IsPanelCurrentlyForeground(FName PanelID) const
```

AST · строки 752–756

```
754 Объявляет — const TSharedPtr<SDockTab> DockTab = TabManager.IsValid() ? TabManager->FindExistingLiveTab(PanelID) : nullptr;
755 Возвращает DockTab.IsValid() && DockTab->IsForeground()
```

<a id="sym-584588"></a>

## FPCGEditor::IsPanelAvailable

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 758 · function

```
bool FPCGEditor::IsPanelAvailable(const FName PanelID) const
```

AST · строки 758–775

```
760 Если (PanelID == PCGEditorTabs::EmbeddedSubgraphsID && (!GetMainGraph() || !GetMainGraph()->SupportsEmbeddedSubgraphs()))
762   Возвращает false
765 Объявляет — bool bIsPanelAvailable = Algo::AnyOf(FPCGEditor_private::AllDefaultPanels, [PanelID](const FName& It) { return It == PanelID; });
767 Объявляет — IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get();
768 Объявляет — EPCGEditorPermissionMode PermissionMode = PCGEditorModule ? PCGEditorModule->GetPermissionMode() : EPCGEditorPermissionMode::None;
769 Если (bIsPanelAvailable && PermissionMode != EPCGEditorPermissionMode::All)
771   Записывает в bIsPanelAvailable значение Algo::NoneOf(FPCGEditor_private::AllRestrictedPanels, [PanelID](const FName& It) { return It == PanelID; })
774 Возвращает bIsPanelAvailable
```

<a id="sym-584589"></a>

## FPCGEditor::IsPanelAvailable::__anonbea4e86b0502

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 765 · function

```
FPCGEditor::IsPanelAvailable::__anonbea4e86b0502(const FName& It)
```

Лямбда AST · строки 765–765

```
765 Захват лямбды — [PanelID]
765 Возвращает It == PanelID
```

<a id="sym-584590"></a>

## FPCGEditor::IsPanelAvailable::__anonbea4e86b0602

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 771 · function

```
FPCGEditor::IsPanelAvailable::__anonbea4e86b0602(const FName& It)
```

Лямбда AST · строки 771–771

```
771 Захват лямбды — [PanelID]
771 Возвращает It == PanelID
```

<a id="sym-584591"></a>

## FPCGEditor::RegisterTabSpawners

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 777 · function

```
void FPCGEditor::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 777–783

```
779 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
780 Вызывает FWorkflowCentricApplication::RegisterTabSpawners(InTabManager)
782 Вызывает DocumentManager->SetTabManager(InTabManager)
```

<a id="sym-584592"></a>

## FPCGEditor::AddReferencedObjects

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 785 · function

```
void FPCGEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 785–799

```
787 Вызывает Collector.AddReferencedObject(MainGraph)
788 Вызывает Collector.AddReferencedObject(PCGDefaultExecutionSource)
790 Вызывает InspectionDataManager.AddReferencedObjects(Collector)
792 Перебор — for (TSharedPtr<SPCGEditorGraphAttributeListView> ALV : AttributesWidgets)
794   Если (ALV.IsValid())
796     Вызывает ALV->AddReferencedObjects(Collector)
```

<a id="sym-584593"></a>

## FPCGEditor::MatchesContext

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 801 · function

```
bool FPCGEditor::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 801–823

```
803 Если (InContext.Context == FPCGEditorCommon::ContextIdentifier)
805   Возвращает true
809 Перебор — for (const TPair<UObject*, FTransactionObjectEvent>& TransactionObjectContext : TransactionObjectContexts)
811   Объявляет — const UObject* Object = TransactionObjectContext.Key;
812   Цикл с условием — while (Object != nullptr)
814     Если (Object == MainGraph)
816       Возвращает true
818     Записывает в Object значение Object->GetOuter()
822 Возвращает false
```

<a id="sym-584594"></a>

## FPCGEditor::PostUndo

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 825 · function

```
void FPCGEditor::PostUndo(bool bSuccess)
```

AST · строки 825–846

```
827 Если (bSuccess)
829   Если (MainGraph)
832     Вызывает MainGraph->NotifyGraphChanged(EPCGChangeType::Structural | EPCGChangeType::GenerationGrid)
835   Вызывает CloseInvalidDocuments()
836   Вызывает DocumentManager->RefreshAllTabs()
838   Если (TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget())
840     Вызывает FocusedGraphWidget->ClearSelectionSet()
841     Вызывает FocusedGraphWidget->NotifyGraphChanged()
843     Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-584595"></a>

## FPCGEditor::GetToolkitName

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 848 · function

```
FText FPCGEditor::GetToolkitName() const
```

AST · строки 848–851

```
850 Возвращает MainGraph ? MainGraph->GetDisplayName() : FWorkflowCentricApplication::GetToolkitName()
```

<a id="sym-584596"></a>

## FPCGEditor::GetToolkitFName

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 853 · function

```
FName FPCGEditor::GetToolkitFName() const
```

AST · строки 853–856

```
855 Возвращает FName(TEXT("PCGEditor"))
```

<a id="sym-584597"></a>

## FPCGEditor::GetBaseToolkitName

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 858 · function

```
FText FPCGEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "PCG Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 858–861

```
860 Возвращает LOCTEXT("AppLabel", "PCG Editor")
```

<a id="sym-584598"></a>

## FPCGEditor::GetWorldCentricTabColorScale

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 863 · function

```
FLinearColor FPCGEditor::GetWorldCentricTabColorScale() const
```

AST · строки 863–866

```
865 Возвращает FLinearColor::White
```

<a id="sym-584599"></a>

## FPCGEditor::GetWorldCentricTabPrefix

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 868 · function

```
FString FPCGEditor::GetWorldCentricTabPrefix() const
```

AST · строки 868–871

```
870 Возвращает LOCTEXT("WorldCentricTabPrefix", "PCG ").ToString()
```

<a id="sym-584600"></a>

## FPCGEditor::RegisterToolbar

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 873 · function

```
void FPCGEditor::RegisterToolbar(FToolBarBuilder & ToolbarBuilder) const
```

AST · строки 873–878

```
875 Вызывает ToolbarBuilder.BeginSection("PCGToolbar")
876 Вызывает RegisterToolbarInternal(ToolbarBuilder)
877 Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-584601"></a>

## FPCGEditor::RegisterToolbarInternal

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 880 · function

```
void FPCGEditor::RegisterToolbarInternal(FToolBarBuilder & ToolbarBuilder) const
```

AST · строки 880–894

```
882 Вызывает RegisterToolbarButton(ToolbarBuilder, EPCGToolbarButtons::Find)
883 Вызывает RegisterToolbarButton(ToolbarBuilder, EPCGToolbarButtons::PauseRegen)
884 Вызывает RegisterToolbarButton(ToolbarBuilder, EPCGToolbarButtons::ForceRegen)
885 Вызывает RegisterToolbarButton(ToolbarBuilder, EPCGToolbarButtons::CancelExecution)
886 Вызывает RegisterToolbarButton(ToolbarBuilder, EPCGToolbarButtons::OpenDebugObjectTreeTab)
888 Вызывает ToolbarBuilder.AddSeparator(NAME_None)
890 Вызывает RegisterToolbarButton(ToolbarBuilder, EPCGToolbarButtons::Graph)
891 Вызывает RegisterToolbarButton(ToolbarBuilder, EPCGToolbarButtons::GraphParams)
892 Вызывает RegisterToolbarButton(ToolbarBuilder, EPCGToolbarButtons::GraphSettings)
893 Вызывает RegisterToolbarButton(ToolbarBuilder, EPCGToolbarButtons::AutoLayoutNodes)
```

<a id="sym-584602"></a>

## FPCGEditor::RegisterToolbarButton

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 896 · function

```
void FPCGEditor::RegisterToolbarButton(FToolBarBuilder & ToolbarBuilder,EPCGToolbarButtons Button) const
```

AST · строки 896–967

```
898 Объявляет — const FPCGEditorCommands& PCGEditorCommands = FPCGEditorCommands::Get();
900 Выбор ветви — switch (Button)
902   Ветка EPCGToolbarButtons::Find
904     Вызывает ToolbarBuilder.AddToolBarButton(PCGEditorCommands.Find, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.Command.Find"))
906     Выходит из ближайшего цикла или switch — break;
908   Ветка EPCGToolbarButtons::PauseRegen
910     Вызывает ToolbarBuilder.AddToolBarButton(PCGEditorCommands.PauseAutoRegeneration, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.Command.PauseRegen"))
912     Выходит из ближайшего цикла или switch — break;
914   Ветка EPCGToolbarButtons::ForceRegen
916     Вызывает ToolbarBuilder.AddToolBarButton(PCGEditorCommands.ForceGraphRegeneration, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>::CreateLambda([]() { static const FSlateIcon ForceRegen = FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.Command.ForceRegen"); static const FSlateIcon ForceRegenClearCache = FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.Command.ForceRegenClearCache"); FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys(); return ModifierKeys.IsControlDown() ? ForceRegenClearCache : ForceRegen; }))
925     Выходит из ближайшего цикла или switch — break;
927   Ветка EPCGToolbarButtons::AutoLayoutNodes
929     Вызывает ToolbarBuilder.AddToolBarButton(PCGEditorCommands.AutoLayoutNodes)
930     Выходит из ближайшего цикла или switch — break;
932   Ветка EPCGToolbarButtons::CancelExecution
934     Вызывает ToolbarBuilder.AddToolBarButton(PCGEditorCommands.CancelExecution, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.Command.StopRegen"))
936     Выходит из ближайшего цикла или switch — break;
938   Ветка EPCGToolbarButtons::OpenDebugObjectTreeTab
940     Если (IsPanelAvailable(PCGEditorTabs::DebugObjectID))
942       Вызывает ToolbarBuilder.AddToolBarButton(PCGEditorCommands.OpenDebugObjectTreeTab, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.Command.OpenDebugTreeTab"))
946     Выходит из ближайшего цикла или switch — break;
948   Ветка EPCGToolbarButtons::GraphParams
950     Вызывает ToolbarBuilder.AddToolBarButton(PCGEditorCommands.ToggleGraphParams, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.Command.OpenGraphParams"))
952     Выходит из ближайшего цикла или switch — break;
954   Ветка EPCGToolbarButtons::GraphSettings
956     Вызывает ToolbarBuilder.AddToolBarButton(PCGEditorCommands.EditGraphSettings, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.Command.GraphSettings"))
958     Выходит из ближайшего цикла или switch — break;
960   Ветка EPCGToolbarButtons::Graph
962     Вызывает ToolbarBuilder.AddToolBarButton(PCGEditorCommands.EditGraph, NAME_None, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.Command.EditGraph"))
964     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-584603"></a>

## FPCGEditor::RegisterToolbarButton::__anonbea4e86b0702

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 918 · function

```
FPCGEditor::RegisterToolbarButton::__anonbea4e86b0702()
```

Лямбда AST · строки 918–924

```
917 Захват лямбды — []
919 Объявляет — static const FSlateIcon ForceRegen = FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.Command.ForceRegen");
920 Объявляет — static const FSlateIcon ForceRegenClearCache = FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.Command.ForceRegenClearCache");
922 Объявляет — FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
923 Возвращает ModifierKeys.IsControlDown() ? ForceRegenClearCache : ForceRegen
```

<a id="sym-584604"></a>

## FPCGEditor::BindCommands

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 969 · function

```
void FPCGEditor::BindCommands()
```

AST · строки 969–1123

```
971 Вызывает CreateGraphEditorCommands()
973 Объявляет — const FPCGEditorCommands& PCGEditorCommands = FPCGEditorCommands::Get();
975 Вызывает ToolkitCommands->MapAction( PCGEditorCommands.Find, FExecuteAction::CreateSP(this, &FPCGEditor::OnFind))
979 Вызывает ToolkitCommands->MapAction( PCGEditorCommands.ShowSelectedDetails, FExecuteAction::CreateSP(this, &FPCGEditor::OpenDetailsView))
983 Вызывает ToolkitCommands->MapAction( PCGEditorCommands.PauseAutoRegeneration, FExecuteAction::CreateSP(this, &FPCGEditor::OnPauseAutomaticRegeneration_Clicked), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPCGEditor::IsAutomaticRegenerationPaused))
989 Вызывает ToolkitCommands->MapAction( PCGEditorCommands.ForceGraphRegeneration, FExecuteAction::CreateSP(this, &FPCGEditor::OnForceGraphRegeneration_Clicked))
993 Вызывает ToolkitCommands->MapAction( PCGEditorCommands.AutoLayoutNodes, FExecuteAction::CreateSP(this, &FPCGEditor::OnAutoLayoutNodes_Clicked))
997 Вызывает ToolkitCommands->MapAction( PCGEditorCommands.CancelExecution, FExecuteAction::CreateSP(this, &FPCGEditor::OnCancelExecution_Clicked), FCanExecuteAction::CreateSP(this, &FPCGEditor::IsCurrentlyGenerating))
1004 Вызывает ToolkitCommands->MapAction( PCGEditorCommands.OpenDebugObjectTreeTab, FExecuteAction::CreateSP(this, &FPCGEditor::OnOpenDebugObjectTreeTab_Clicked), FCanExecuteAction::CreateSP(this, &FPCGEditor::IsDebugObjectTreeTabClosed))
1009 Вызывает ToolkitCommands->MapAction( PCGEditorCommands.RunDeterminismGraphTest, FExecuteAction::CreateSP(this, &FPCGEditor::OnDeterminismGraphTest), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanRunDeterminismGraphTest))
1014 Вызывает ToolkitCommands->MapAction( PCGEditorCommands.ToggleGraphParams, FExecuteAction::CreateSP(this, &FPCGEditor::OnToggleGraphParamsPanel), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPCGEditor::IsToggleGraphParamsToggled))
1020 Вызывает ToolkitCommands->MapAction( PCGEditorCommands.EditGraphSettings, FExecuteAction::CreateSP(this, &FPCGEditor::OnEditGraphSettings), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FPCGEditor::IsEditGraphSettingsToggled))
1026 Вызывает ToolkitCommands->MapAction( PCGEditorCommands.EditGraph, FExecuteAction::CreateSP(this, &FPCGEditor::OnEditGraph_Clicked), FCanExecuteAction::CreateSP(this, &FPCGEditor::IsEditGraphTabClosed))
1031 Вызывает GraphEditorCommands->MapAction( PCGEditorCommands.CollapseNodes, FExecuteAction::CreateSP(this, &FPCGEditor::OnCollapseNodesInSubgraph, false), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanCollapseNodesInSubgraph, false))
1036 Вызывает GraphEditorCommands->MapAction( PCGEditorCommands.CollapseNodesToEmbeddedSubgraph, FExecuteAction::CreateSP(this, &FPCGEditor::OnCollapseNodesInSubgraph, true), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanCollapseNodesInSubgraph, true))
1041 Вызывает GraphEditorCommands->MapAction( PCGEditorCommands.ExportNodes, FExecuteAction::CreateSP(this, &FPCGEditor::OnExportNodes), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanExportNodes))
1046 Вызывает GraphEditorCommands->MapAction( PCGEditorCommands.ConvertToStandaloneNodes, FExecuteAction::CreateSP(this, &FPCGEditor::OnConvertToStandaloneNodes), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanConvertToStandaloneNodes))
1051 Вызывает GraphEditorCommands->MapAction( PCGEditorCommands.ToggleInspect, FExecuteAction::CreateSP(this, &FPCGEditor::OnToggleInspected), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanToggleInspected), FGetActionCheckState::CreateSP(this, &FPCGEditor::GetInspectedCheckState))
1057 Вызывает GraphEditorCommands->MapAction( PCGEditorCommands.RunDeterminismNodeTest, FExecuteAction::CreateSP(this, &FPCGEditor::OnDeterminismNodeTest), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanRunDeterminismNodeTest))
1062 Вызывает GraphEditorCommands->MapAction( PCGEditorCommands.ToggleEnabled, FExecuteAction::CreateSP(this, &FPCGEditor::OnToggleEnabled), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanToggleEnabled), FGetActionCheckState::CreateSP(this, &FPCGEditor::GetEnabledCheckState))
1068 Вызывает GraphEditorCommands->MapAction( PCGEditorCommands.ToggleDebug, FExecuteAction::CreateSP(this, &FPCGEditor::OnToggleDebug), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanToggleDebug), FGetActionCheckState::CreateSP(this, &FPCGEditor::GetDebugCheckState))
1074 Вызывает GraphEditorCommands->MapAction( PCGEditorCommands.DebugOnlySelected, FExecuteAction::CreateSP(this, &FPCGEditor::OnDebugOnlySelected), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanToggleDebug))
1079 Вызывает GraphEditorCommands->MapAction( PCGEditorCommands.DisableDebugOnAllNodes, FExecuteAction::CreateSP(this, &FPCGEditor::OnDisableDebugOnAllNodes), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanToggleDebug))
1084 Вызывает GraphEditorCommands->MapAction( PCGEditorCommands.EditInViewport, FExecuteAction::CreateSP(this, &FPCGEditor::OnEditInViewport), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanToggleViewportEditing))
1089 Вызывает GraphEditorCommands->MapAction( PCGEditorCommands.MarkForViewportEditing, FExecuteAction::CreateSP(this, &FPCGEditor::OnMarkForViewportEditing), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanToggleViewportEditing), FGetActionCheckState::CreateSP(this, &FPCGEditor::GetMarkForViewportEditingCheckState))
1095 Вызывает GraphEditorCommands->MapAction( PCGEditorCommands.AddInputPin, FExecuteAction::CreateSP(this, &FPCGEditor::OnAddDynamicPin, EPCGPinDirection::Input), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanAddDynamicPin, EPCGPinDirection::Input))
1100 Вызывает GraphEditorCommands->MapAction( PCGEditorCommands.AddOutputPin, FExecuteAction::CreateSP(this, &FPCGEditor::OnAddDynamicPin, EPCGPinDirection::Output), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanAddDynamicPin, EPCGPinDirection::Output))
1105 Вызывает GraphEditorCommands->MapAction( PCGEditorCommands.RenameNode, FExecuteAction::CreateSP(this, &FPCGEditor::OnRenameNode), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanRenameNode))
1110 Вызывает GraphEditorCommands->MapAction( PCGEditorCommands.SelectNamedRerouteUsages, FExecuteAction::CreateSP(this, &FPCGEditor::OnSelectNamedRerouteUsages), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanSelectNamedRerouteUsages))
1115 Вызывает GraphEditorCommands->MapAction( PCGEditorCommands.SelectNamedRerouteDeclaration, FExecuteAction::CreateSP(this, &FPCGEditor::OnSelectNamedRerouteDeclaration), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanSelectNamedRerouteDeclaration))
1120 Вызывает GraphEditorCommands->MapAction( PCGEditorCommands.JumpToSource, FExecuteAction::CreateSP(this, &FPCGEditor::OnJumpToSource))
```

<a id="sym-584605"></a>

## FPCGEditor::OnFind

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1125 · function

```
void FPCGEditor::OnFind()
```

AST · строки 1125–1135

```
1127 Если (TabManager.IsValid())
1129   Вызывает TabManager->TryInvokeTab(FTabId(PCGEditorTabs::FindID))
1130   Если (FindWidget.IsValid())
1132     Вызывает FindWidget->FocusForUse()
```

<a id="sym-584606"></a>

## FPCGEditor::OpenDetailsView

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1137 · function

```
void FPCGEditor::OpenDetailsView()
```

AST · строки 1137–1167

```
1139 Если (TabManager.IsValid())
1141   Объявляет — auto InvokeFirstUnlockedTab = [this](bool bVisibleOnly) -> bool { for (int DetailsViewIndex = 0; DetailsViewIndex < PCGEditorTabs::NumPropertyDetailTabs; ++DetailsViewIndex) { TSharedPtr<SPCGEditorGraphDetailsView> DetailsView = PropertyDetailsWidgets[DetailsViewIndex]; if (!DetailsView.IsValid() || !DetailsView->IsLocked()) { if (!bVisibleOnly || TabManager->FindExistingLiveTab(FTabId(PCGEditorTabs::PropertyDetailsID[DetailsViewIndex]))) { TabManager->TryInvokeTab(FTabId(PCGEditorTabs::PropertyDetailsID[DetailsViewIndex])); return true; } } } return false; };
1159   Если (InvokeFirstUnlockedTab(true) || InvokeFirstUnlockedTab(false))
1161     Завершает вызов без значения
1165   Вызывает TabManager->TryInvokeTab(FTabId(PCGEditorTabs::PropertyDetailsID[0]))
```

<a id="sym-584607"></a>

## FPCGEditor::OpenDetailsView::__anonbea4e86b0802

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1142 · function

```
bool FPCGEditor::OpenDetailsView::__anonbea4e86b0802(bool bVisibleOnly)
```

Лямбда AST · строки 1142–1157

```
1141 Захват лямбды — [this]
1143 Цикл — for (int DetailsViewIndex = 0; DetailsViewIndex < PCGEditorTabs::NumPropertyDetailTabs; ++DetailsViewIndex)
1145   Объявляет — TSharedPtr<SPCGEditorGraphDetailsView> DetailsView = PropertyDetailsWidgets[DetailsViewIndex];
1146   Если (!DetailsView.IsValid() || !DetailsView->IsLocked())
1148     Если (!bVisibleOnly || TabManager->FindExistingLiveTab(FTabId(PCGEditorTabs::PropertyDetailsID[DetailsViewIndex])))
1150       Вызывает TabManager->TryInvokeTab(FTabId(PCGEditorTabs::PropertyDetailsID[DetailsViewIndex]))
1151       Возвращает true
1156 Возвращает false
```

<a id="sym-584608"></a>

## FPCGEditor::OnDetailsViewTabClosed

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1169 · function

```
void FPCGEditor::OnDetailsViewTabClosed(FName Id,int32 Index)
```

AST · строки 1169–1178

```
1171 Вызывает check(Index >= 0 && Index < PCGEditorTabs::NumPropertyDetailTabs)
1172 Вызывает check(PCGEditorTabs::PropertyDetailsID[Index] == Id)
1174 Если (PropertyDetailsWidgets[Index].IsValid() && PropertyDetailsWidgets[Index]->IsLocked())
1176   Вызывает PropertyDetailsWidgets[Index]->SetIsLocked(false)
```

<a id="sym-584609"></a>

## FPCGEditor::OnAttributeListViewTabClosed

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1180 · function

```
void FPCGEditor::OnAttributeListViewTabClosed(FName Id,int32 Index)
```

AST · строки 1180–1224

```
1182 Вызывает check(Index >= 0 && Index < PCGEditorTabs::NumAttributeTabs)
1183 Вызывает check(PCGEditorTabs::AttributesID[Index] == Id)
1185 Объявляет — TSharedPtr<SPCGEditorGraphAttributeListView> AttributeListView = AttributesWidgets[Index];
1187 Если (AttributeListView.IsValid())
1189   Если (AttributeListView->IsLocked())
1191     Вызывает AttributeListView->SetIsLocked(false)
1194   Объявляет — UPCGEditorGraphNodeBase* NodeInspected = AttributeListView->GetNodeBeingInspected();
1195   Вызывает AttributeListView->SetNodeBeingInspected(nullptr)
1197   Если (NodeInspected)
1199     Объявляет — bool bIsStillInspectedOnVisibleTabs = false;
1200     Цикл — for (int OtherTabIndex = 0; OtherTabIndex < PCGEditorTabs::NumAttributeTabs; ++OtherTabIndex)
1202       Объявляет — TSharedPtr<SPCGEditorGraphAttributeListView> ALV = AttributesWidgets[OtherTabIndex];
1203       Если (ALV.IsValid() && ALV->GetNodeBeingInspected() == NodeInspected && TabManager->FindExistingLiveTab(FTabId(PCGEditorTabs::AttributesID[OtherTabIndex])))
1205         Записывает в bIsStillInspectedOnVisibleTabs значение true
1206         Выходит из ближайшего цикла или switch — break;
1210     Если (!bIsStillInspectedOnVisibleTabs)
1212       Вызывает NodeInspected->SetInspected(false)
1214       Перебор — for (TSharedPtr<SPCGEditorGraphAttributeListView> ALV : AttributesWidgets)
1216         Если (ALV.IsValid() && ALV->GetNodeBeingInspected() == NodeInspected)
1218           Вызывает ALV->SetNodeBeingInspected(nullptr)
```

<a id="sym-584610"></a>

## FPCGEditor::OnViewportViewTabClosed

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1226 · function

```
void FPCGEditor::OnViewportViewTabClosed(FName Id,int32 Index)
```

AST · строки 1226–1235

```
1228 Вызывает check(Index >= 0 && Index < PCGEditorTabs::NumViewportTabs)
1229 Вызывает check(PCGEditorTabs::ViewportID[Index] == Id)
1231 Если (ViewportWidgets[Index].IsValid())
1233   Вызывает ViewportWidgets[Index]->ResetScene()
```

<a id="sym-584611"></a>

## FPCGEditor::OnPauseAutomaticRegeneration_Clicked

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1237 · function

```
void FPCGEditor::OnPauseAutomaticRegeneration_Clicked()
```

AST · строки 1237–1245

```
1239 Если (!MainGraph)
1241   Завершает вызов без значения
1244 Вызывает MainGraph->ToggleUserPausedNotificationsForEditor()
```

<a id="sym-584612"></a>

## FPCGEditor::IsAutomaticRegenerationPaused

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1247 · function

```
bool FPCGEditor::IsAutomaticRegenerationPaused() const
```

AST · строки 1247–1250

```
1249 Возвращает MainGraph && MainGraph->NotificationsForEditorArePausedByUser()
```

<a id="sym-584613"></a>

## FPCGEditor::OnForceGraphRegeneration_Clicked

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1252 · function

```
void FPCGEditor::OnForceGraphRegeneration_Clicked()
```

AST · строки 1252–1273

```
1254 Если (MainGraph)
1256   Объявляет — EPCGChangeType ChangeType = EPCGChangeType::Structural;
1258   Объявляет — FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
1259   Если (ModifierKeys.IsControlDown())
1261     Если (IPCGBaseSubsystem* Subsystem = GetSubsystem())
1263       Вызывает Subsystem->FlushCache()
1266     Обновляет ChangeType операцией |= с EPCGChangeType::GenerationGrid
1268     Обновляет ChangeType операцией |= с EPCGChangeType::ShaderSource
1271   Вызывает MainGraph->ForceNotificationForEditor(ChangeType)
```

<a id="sym-584614"></a>

## FPCGEditor::OnAutoLayoutNodes_Clicked

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1275 · function

```
void FPCGEditor::OnAutoLayoutNodes_Clicked()
```

AST · строки 1275–1281

```
1277 Если (MainGraph)
1279   Вызывает AutoLayoutFullGraph()
```

<a id="sym-584615"></a>

## FPCGEditor::OnCancelExecution_Clicked

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1283 · function

```
void FPCGEditor::OnCancelExecution_Clicked()
```

AST · строки 1283–1290

```
1285 Объявляет — IPCGBaseSubsystem* Subsystem = GetSubsystem();
1286 Если (MainGraph && Subsystem)
1288   Вызывает Subsystem->CancelGeneration(MainGraph)
```

<a id="sym-584616"></a>

## FPCGEditor::IsCurrentlyGenerating

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1292 · function

```
bool FPCGEditor::IsCurrentlyGenerating() const
```

AST · строки 1292–1301

```
1294 Объявляет — IPCGBaseSubsystem* Subsystem = GetSubsystem();
1295 Если (MainGraph && Subsystem)
1297   Возвращает Subsystem->IsGraphCurrentlyExecuting(MainGraph)
1300 Возвращает false
```

<a id="sym-584617"></a>

## FPCGEditor::IsDebugObjectTreeTabClosed

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1303 · function

```
bool FPCGEditor::IsDebugObjectTreeTabClosed() const
```

AST · строки 1303–1306

```
1305 Возвращает !TabManager.IsValid() || !TabManager->FindExistingLiveTab(FTabId(PCGEditorTabs::DebugObjectID)).IsValid()
```

<a id="sym-584618"></a>

## FPCGEditor::OnOpenDebugObjectTreeTab_Clicked

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1308 · function

```
void FPCGEditor::OnOpenDebugObjectTreeTab_Clicked()
```

AST · строки 1308–1311

```
1310 Вызывает TabManager->TryInvokeTab(FTabId(PCGEditorTabs::DebugObjectID))
```

<a id="sym-584619"></a>

## FPCGEditor::OnEditGraph_Clicked

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1313 · function

```
void FPCGEditor::OnEditGraph_Clicked()
```

AST · строки 1313–1316

```
1315 Вызывает OpenDocument(GetMainGraph(), FDocumentTracker::EOpenDocumentCause::OpenNewDocument)
```

<a id="sym-584620"></a>

## FPCGEditor::IsEditGraphTabClosed

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1318 · function

```
bool FPCGEditor::IsEditGraphTabClosed() const
```

AST · строки 1318–1326

```
1320 Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(GetMainEditorGraph());
1322 Объявляет — TArray<TSharedPtr<SDockTab>> OpenedTabs;
1323 Вызывает DocumentManager->FindMatchingTabs(Payload, OpenedTabs)
1325 Возвращает OpenedTabs.IsEmpty()
```

<a id="sym-584621"></a>

## FPCGEditor::CanRunDeterminismNodeTest

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1328 · function

```
bool FPCGEditor::CanRunDeterminismNodeTest() const
```

AST · строки 1328–1342

```
1330 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
1331 Вызывает check(FocusedGraphWidget.IsValid())
1333 Перебор — for (const UObject* Object : FocusedGraphWidget->GetSelectedNodes())
1335   Если (Cast<const UPCGEditorGraphNodeBase>(Object) && !Cast<const UPCGEditorGraphNodeInput>(Object) && !Cast<const UPCGEditorGraphNodeOutput>(Object))
1337     Возвращает true
1341 Возвращает false
```

<a id="sym-584622"></a>

## FPCGEditor::OnDeterminismNodeTest

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1344 · function

```
void FPCGEditor::OnDeterminismNodeTest() const
```

AST · строки 1344–1446

```
1346 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
1347 Вызывает check(FocusedGraphWidget.IsValid())
1350 Вызывает const_cast<FPCGEditor*>(this)->GetOrCreateDeterminismWidget()
1352 Если (!DeterminismWidget.IsValid() || !DeterminismWidget->WidgetIsConstructed())
1354   Завершает вызов без значения
1357 Объявляет — TMap<FName, FTestColumnInfo> TestsConducted;
1358 Вызывает DeterminismWidget->ClearItems()
1359 Вызывает DeterminismWidget->BuildBaseColumns()
1361 Объявляет — int64 TestIndex = 0;
1362 Перебор — for (UObject* Object : FocusedGraphWidget->GetSelectedNodes())
1364   Вызывает check(Object)
1367   Объявляет — auto GetSlateTextWidth = [](const FText& Text) -> float { check(FSlateApplication::Get().GetRenderer()); const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService(); // TODO: Verify the below property for this part of the UI FSlateFontInfo FontInfo(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")); constexpr float Padding = 30.f; return Padding + FontMeasure->Measure(Text, FontInfo).X; };
1377   Если (!Object->IsA<UPCGEditorGraphNodeInput>() && !Object->IsA<UPCGEditorGraphNodeOutput>())
1379     Если (const UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<const UPCGEditorGraphNodeBase>(Object))
1381       Объявляет — const UPCGNode* PCGNode = PCGEditorGraphNode->GetPCGNode();
1382       Вызывает check(PCGNode && PCGNode->GetSettings())
1384       Объявляет — TSharedPtr<FDeterminismTestResult> NodeResult = MakeShared<FDeterminismTestResult>();
1385       Записывает в NodeResult->Index значение TestIndex++
1386       Записывает в NodeResult->TestResultTitle значение FName(*PCGNode->GetNodeTitle(EPCGNodeTitleType::ListView).ToString())
1387       Записывает в NodeResult->TestResultName значение PCGNode->GetName()
1388       Записывает в NodeResult->Seed значение PCGNode->GetSettings()->GetSeed()
1390       Если (PCGNode->GetSettings()->DeterminismSettings.bNativeTests)
1393         Если (TFunction<bool()> NativeTestSuite = PCGDeterminismTests::FNativeTestRegistry::GetNativeTestFunction(PCGNode->GetSettings()))
1395           Объявляет — FName NodeName(PCGNode->GetName());
1397           Объявляет — bool bSuccess = NativeTestSuite();
1398           Вызывает NodeResult->TestResults.Emplace(NodeName, bSuccess ? EDeterminismLevel::Basic : EDeterminismLevel::NoDeterminism)
1399           Вызывает NodeResult->AdditionalDetails.Emplace(FString(TEXT("Native test conducted for - ")) + NodeName.ToString())
1400           Записывает в NodeResult->bFlagRaised значение !bSuccess
1402           Объявляет — FText ColumnText = NSLOCTEXT("PCGDeterminism", "NativeTest", "Native Test");
1403           Вызывает TestsConducted.FindOrAdd(NodeName, {NodeName, ColumnText, GetSlateTextWidth(ColumnText), HAlign_Center})
1405         Иначе
1407           Объявляет — PCGDeterminismTests::FNodeTestInfo BasicTestInfo = PCGDeterminismTests::Defaults::DeterminismBasicTestInfo;
1408           Вызывает PCGDeterminismTests::RunDeterminismTest(PCGNode, *NodeResult, BasicTestInfo)
1409           Вызывает TestsConducted.FindOrAdd(BasicTestInfo.TestName, {BasicTestInfo.TestName, BasicTestInfo.TestLabel, BasicTestInfo.TestLabelWidth, HAlign_Center})
1411           Объявляет — PCGDeterminismTests::FNodeTestInfo OrderIndependenceTestInfo = PCGDeterminismTests::Defaults::DeterminismOrderIndependenceInfo;
1412           Вызывает PCGDeterminismTests::RunDeterminismTest(PCGNode, *NodeResult, OrderIndependenceTestInfo)
1413           Вызывает TestsConducted.FindOrAdd(OrderIndependenceTestInfo.TestName, {OrderIndependenceTestInfo.TestName, OrderIndependenceTestInfo.TestLabel, OrderIndependenceTestInfo.TestLabelWidth, HAlign_Center})
1418       Если (PCGNode->GetSettings()->DeterminismSettings.bUseBlueprintDeterminismTest)
1420         Объявляет — TSubclassOf<UPCGDeterminismTestBlueprintBase> Blueprint = PCGNode->GetSettings()->DeterminismSettings.DeterminismTestBlueprint;
1421         Вызывает Blueprint.GetDefaultObject()->ExecuteTest(PCGNode, *NodeResult)
1422         Объявляет — FName BlueprintName(Blueprint->GetName());
1424         Объявляет — FText ColumnText = FText::FromString(Blueprint->GetName());
1425         Вызывает TestsConducted.FindOrAdd(BlueprintName, {BlueprintName, ColumnText, GetSlateTextWidth(ColumnText), HAlign_Center})
1428       Вызывает DeterminismWidget->AddItem(NodeResult)
1433 Перебор — for (const TTuple<FName, FTestColumnInfo>& Test : TestsConducted)
1435   Вызывает DeterminismWidget->AddColumn(Test.Value)
1438 Вызывает DeterminismWidget->AddDetailsColumn()
1439 Вызывает DeterminismWidget->RefreshItems()
1442 Если (TabManager.IsValid())
1444   Вызывает TabManager->TryInvokeTab(FTabId(PCGEditorTabs::DeterminismID))
```

<a id="sym-584623"></a>

## FPCGEditor::OnDeterminismNodeTest::__anonbea4e86b0902

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1368 · function

```
float FPCGEditor::OnDeterminismNodeTest::__anonbea4e86b0902(const FText& Text)
```

Лямбда AST · строки 1368–1375

```
1367 Захват лямбды — []
1369 Вызывает check(FSlateApplication::Get().GetRenderer())
1370 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
1372 Объявляет — FSlateFontInfo FontInfo(FAppStyle::GetFontStyle("PropertyWindow.NormalFont"));
1373 Объявляет — constexpr float Padding = 30.f;
1374 Возвращает Padding + FontMeasure->Measure(Text, FontInfo).X
```

<a id="sym-584624"></a>

## FPCGEditor::CanRunDeterminismGraphTest

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1448 · function

```
bool FPCGEditor::CanRunDeterminismGraphTest() const
```

AST · строки 1448–1451

```
1450 Возвращает GetMainEditorGraph() && InspectionDataManager.GetPCGSourceBeingInspected()
```

<a id="sym-584625"></a>

## FPCGEditor::OnDeterminismGraphTest

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1453 · function

```
void FPCGEditor::OnDeterminismGraphTest() const
```

AST · строки 1453–1497

```
1455 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
1456 Вызывает check(FocusedGraphWidget.IsValid())
1459 Вызывает const_cast<FPCGEditor*>(this)->GetOrCreateDeterminismWidget()
1461 Объявляет — const IPCGGraphExecutionSource* PCGSourceBeingInspected = InspectionDataManager.GetPCGSourceBeingInspected();
1463 Если (!DeterminismWidget.IsValid() || !DeterminismWidget->WidgetIsConstructed() || !MainGraph || !PCGSourceBeingInspected)
1465   Завершает вызов без значения
1468 Если (PCGSourceBeingInspected->GetExecutionState().GetGraph() != MainGraph)
1471   Вызывает UE_LOGF(LogPCGEditor, Warning, "Running Determinism on a PCG Component with different/no attached PCG Graph")
1474 Вызывает DeterminismWidget->ClearItems()
1475 Вызывает DeterminismWidget->BuildBaseColumns()
1477 Объявляет — FTestColumnInfo ColumnInfo({PCGDeterminismTests::Defaults::GraphResultName, NSLOCTEXT("PCGDeterminism", "Result", "Result"), 120.f, HAlign_Center});
1478 Вызывает DeterminismWidget->AddColumn(ColumnInfo)
1480 Объявляет — TSharedPtr<FDeterminismTestResult> TestResult = MakeShared<FDeterminismTestResult>();
1481 Записывает в TestResult->Index значение 0
1482 Записывает в TestResult->TestResultTitle значение TEXT("Full Graph Test")
1483 Записывает в TestResult->TestResultName значение MainGraph->GetDisplayName().ToString()
1484 Записывает в TestResult->Seed значение PCGSourceBeingInspected->GetExecutionState().GetSeed()
1486 Вызывает PCGDeterminismTests::RunDeterminismTest(MainGraph, PCGSourceBeingInspected, *TestResult)
1488 Вызывает DeterminismWidget->AddItem(TestResult)
1489 Вызывает DeterminismWidget->AddDetailsColumn()
1490 Вызывает DeterminismWidget->RefreshItems()
1493 Если (TabManager.IsValid())
1495   Вызывает TabManager->TryInvokeTab(FTabId(PCGEditorTabs::DeterminismID))
```

<a id="sym-584626"></a>

## FPCGEditor::GetSchemaClass

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1499 · function

```
TSubclassOf<UPCGEditorGraphSchema> FPCGEditor::GetSchemaClass() const
```

Возвращает результат UPCGEditorGraphSchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1499–1502

```
1501 Возвращает UPCGEditorGraphSchema::StaticClass()
```

<a id="sym-584627"></a>

## FPCGEditor::GetAppearanceInfo

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1504 · function

```
TAttribute<FGraphAppearanceInfo> FPCGEditor::GetAppearanceInfo() const
```

AST · строки 1504–1510

```
1506 Объявляет — FGraphAppearanceInfo AppearanceInfo;
1507 Записывает в AppearanceInfo.CornerText значение LOCTEXT("PCGGraphEditorCornerText", "PCG Graph")
1509 Возвращает AppearanceInfo
```

<a id="sym-584628"></a>

## FPCGEditor::OnEditGraphSettings

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1512 · function

```
void FPCGEditor::OnEditGraphSettings()
```

AST · строки 1512–1529

```
1514 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
1515 Вызывает check(FocusedGraphWidget.IsValid())
1518 Вызывает FocusedGraphWidget->ClearSelectionSet()
1520 Перебор — for (TSharedPtr<SPCGEditorGraphDetailsView> PropertyDetailsWidget : PropertyDetailsWidgets)
1522   Если (PropertyDetailsWidget.IsValid())
1524     Вызывает PropertyDetailsWidget->SetObject(GetFocusedGraph())
1528 Вызывает OpenDetailsView()
```

<a id="sym-584629"></a>

## FPCGEditor::IsEditGraphSettingsToggled

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1531 · function

```
bool FPCGEditor::IsEditGraphSettingsToggled() const
```

AST · строки 1531–1560

```
1533 Если (!TabManager.IsValid())
1535   Возвращает false
1538 Цикл — for (int32 WidgetIndex = 0; WidgetIndex < PCGEditorTabs::NumPropertyDetailTabs; ++WidgetIndex)
1540   Если (!PropertyDetailsWidgets[WidgetIndex].IsValid())
1542     Переходит к следующей итерации — continue;
1545   Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = PropertyDetailsWidgets[WidgetIndex]->GetSelectedObjects();
1547   Если (SelectedObjects.Num() == 1 && SelectedObjects[0] == GetFocusedGraph())
1549     Если (const TSharedPtr<SDockTab>& Tab = TabManager->FindExistingLiveTab(FTabId(PCGEditorTabs::PropertyDetailsID[WidgetIndex])))
1551       Если (Tab.IsValid() && Tab->IsForeground())
1553         Возвращает true
1559 Возвращает false
```

<a id="sym-584630"></a>

## FPCGEditor::OnToggleGraphParamsPanel

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1562 · function

```
void FPCGEditor::OnToggleGraphParamsPanel() const
```

AST · строки 1562–1572

```
1564 Если (IsPanelCurrentlyForeground(PCGEditorTabs::UserParamsID))
1566   Вызывает CloseGraphPanel(PCGEditorTabs::UserParamsID)
1568 Иначе
1570   Вызывает BringFocusToPanel(PCGEditorTabs::UserParamsID)
```

<a id="sym-584631"></a>

## FPCGEditor::IsToggleGraphParamsToggled

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1574 · function

```
bool FPCGEditor::IsToggleGraphParamsToggled() const
```

Возвращает результат IsPanelCurrentlyOpen с аргументами PCGEditorTabs::UserParamsID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1574–1577

```
1576 Возвращает IsPanelCurrentlyOpen(PCGEditorTabs::UserParamsID)
```

<a id="sym-584632"></a>

## FPCGEditor::CanCollapseNodesInSubgraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1579 · function

```
bool FPCGEditor::CanCollapseNodesInSubgraph(bool bCollapseToEmbeddedSubgraph) const
```

AST · строки 1579–1611

```
1581 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
1582 Если (!FocusedGraphWidget)
1584   Возвращает false
1587 Объявляет — bool HasPCGNode = false;
1589 Перебор — for (UObject* Object : FocusedGraphWidget->GetSelectedNodes())
1591   Вызывает check(Object)
1594   Если (Object->IsA<UPCGEditorGraphNodeInput>() || Object->IsA<UPCGEditorGraphNodeOutput>())
1596     Переходит к следующей итерации — continue;
1599   Если (Object->IsA<UPCGEditorGraphNodeBase>())
1601     Если (HasPCGNode)
1603       Возвращает true
1606     Записывает в HasPCGNode значение true
1610 Возвращает false
```

<a id="sym-584633"></a>

## FPCGEditor::OnAddDynamicPin

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1613 · function

```
void FPCGEditor::OnAddDynamicPin(const EPCGPinDirection Direction)
```

AST · строки 1613–1628

```
1615 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
1616 Вызывает check(FocusedGraphWidget.IsValid())
1618 Объявляет — const FGraphPanelSelectionSet SelectedNodes = FocusedGraphWidget->GetSelectedNodes();
1620 Если (!ensure(SelectedNodes.Num() == 1))
1622   Вызывает UE_LOGF(LogPCGEditor, Warning, "Attempting to add new dynamic pin to multiple nodes.")
1623   Завершает вызов без значения
1626 Объявляет — UPCGEditorGraphNodeBase* Node = CastChecked<UPCGEditorGraphNodeBase>(*SelectedNodes.CreateConstIterator());
1627 Вызывает Node->OnUserAddDynamicPin(Direction)
```

<a id="sym-584634"></a>

## FPCGEditor::CanAddDynamicPin

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1630 · function

```
bool FPCGEditor::CanAddDynamicPin(const EPCGPinDirection Direction) const
```

AST · строки 1630–1643

```
1632 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
1633 Вызывает check(FocusedGraphWidget.IsValid())
1635 Объявляет — const FGraphPanelSelectionSet SelectedNodes = FocusedGraphWidget->GetSelectedNodes();
1636 Если (SelectedNodes.Num() != 1)
1638   Возвращает false
1641 Объявляет — const UPCGEditorGraphNodeBase* Node = Cast<const UPCGEditorGraphNodeBase>(*SelectedNodes.CreateConstIterator());
1642 Возвращает Node && Node->CanUserAddRemoveDynamicPins(Direction)
```

<a id="sym-584635"></a>

## FPCGEditor::OnRenameNode

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1645 · function

```
void FPCGEditor::OnRenameNode()
```

AST · строки 1645–1663

```
1647 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
1648 Вызывает check(FocusedGraphWidget.IsValid())
1650 Объявляет — const FGraphPanelSelectionSet SelectedNodes = FocusedGraphWidget->GetSelectedNodes();
1652 Если (!ensure(SelectedNodes.Num() == 1))
1654   Вызывает UE_LOGF(LogPCGEditor, Warning, "Attempting to rename multiple nodes.")
1655   Завершает вызов без значения
1658 Объявляет — const UEdGraphNode* SelectedNode = Cast<UEdGraphNode>(*SelectedNodes.CreateConstIterator());
1659 Если (SelectedNode != nullptr && SelectedNode->GetCanRenameNode())
1661   Вызывает FocusedGraphWidget->IsNodeTitleVisible(SelectedNode, true)
```

<a id="sym-584636"></a>

## FPCGEditor::CanRenameNode

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1665 · function

```
bool FPCGEditor::CanRenameNode() const
```

AST · строки 1665–1692

```
1667 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
1668 Вызывает check(FocusedGraphWidget.IsValid())
1670 Объявляет — const FGraphPanelSelectionSet SelectedNodes = FocusedGraphWidget->GetSelectedNodes();
1674 Если (SelectedNodes.Num() != 1)
1676   Возвращает false
1679 Объявляет — UObject* SelectedObject = *SelectedNodes.CreateConstIterator();
1680 Если (const UPCGEditorGraphNode* SelectedNode = Cast<UPCGEditorGraphNode>(SelectedObject))
1682   Возвращает SelectedNode->GetCanRenameNode()
1684 Иначе
1684   Если (SelectedObject && SelectedObject->IsA<UEdGraphNode_Comment>())
1686     Возвращает true
1688   Иначе
1690     Возвращает false
```

<a id="sym-584637"></a>

## FPCGEditor::InternalValidationOnAction

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1694 · function

```
bool FPCGEditor::InternalValidationOnAction()
```

AST · строки 1694–1712

```
1696 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
1697 Объявляет — UPCGEditorGraph* FocusedEditorGraph = GetFocusedEditorGraph();
1698 Если (!FocusedGraphWidget || FocusedEditorGraph == nullptr)
1700   Вызывает UE_LOGF(LogPCGEditor, Error, "FocusedGraphWidget or FocusedEditorGraph is null, aborting")
1701   Возвращает false
1704 Объявляет — UPCGGraph* PCGGraph = FocusedEditorGraph->GetPCGGraph();
1705 Если (PCGGraph == nullptr)
1707   Вызывает UE_LOGF(LogPCGEditor, Error, "PCGGraph is null, aborting")
1708   Возвращает false
1711 Возвращает true
```

<a id="sym-584638"></a>

## FPCGEditor::OnSelectNamedRerouteUsages

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1714 · function

```
void FPCGEditor::OnSelectNamedRerouteUsages()
```

AST · строки 1714–1756

```
1716 Если (!InternalValidationOnAction())
1718   Завершает вызов без значения
1721 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
1722 Объявляет — const FGraphPanelSelectionSet SelectedNodes = FocusedGraphWidget->GetSelectedNodes();
1724 Если (SelectedNodes.Num() != 1)
1726   Завершает вызов без значения
1729 Объявляет — const UPCGEditorGraphNodeNamedRerouteDeclaration* DeclarationNode = nullptr;
1731 Перебор — for (const UObject* Object : SelectedNodes)
1733   Записывает в DeclarationNode значение Cast<UPCGEditorGraphNodeNamedRerouteDeclaration>(Object)
1736 Если (!DeclarationNode || !DeclarationNode->GetPCGNode())
1738   Завершает вызов без значения
1741 Вызывает FocusedGraphWidget->ClearSelectionSet()
1744 Если (const UPCGPin* InvisiblePin = DeclarationNode->GetPCGNode()->GetOutputPin(PCGNamedRerouteConstants::InvisiblePinLabel))
1746   Перебор — for (const UPCGEdge* Edge : InvisiblePin->Edges)
1748     Если (const UPCGNode* Usage = Edge->OutputPin->Node)
1750       Вызывает FocusedGraphWidget->SetNodeSelection(GetEditorNode(Usage), true)
1755 Вызывает FocusedGraphWidget->ZoomToFit(true)
```

<a id="sym-584639"></a>

## FPCGEditor::CanSelectNamedRerouteUsages

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1758 · function

```
bool FPCGEditor::CanSelectNamedRerouteUsages() const
```

AST · строки 1758–1778

```
1760 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
1761 Если (!FocusedGraphWidget)
1763   Возвращает false
1766 Если (FocusedGraphWidget->GetSelectedNodes().Num() != 1)
1768   Возвращает false
1771 Если (auto It = FocusedGraphWidget->GetSelectedNodes().CreateConstIterator(); It)
1773   Объявляет — const UObject* Object = *It;
1774   Возвращает Object && Object->IsA<UPCGEditorGraphNodeNamedRerouteDeclaration>()
1777 Возвращает false
```

<a id="sym-584640"></a>

## FPCGEditor::OnSelectNamedRerouteDeclaration

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1780 · function

```
void FPCGEditor::OnSelectNamedRerouteDeclaration()
```

AST · строки 1780–1821

```
1782 Если (!InternalValidationOnAction())
1784   Завершает вызов без значения
1787 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
1788 Объявляет — const FGraphPanelSelectionSet SelectedNodes = FocusedGraphWidget->GetSelectedNodes();
1790 Если (SelectedNodes.Num() != 1)
1792   Завершает вызов без значения
1795 Перебор — for (const UObject* Object : SelectedNodes)
1797   Объявляет — const UPCGEditorGraphNodeNamedRerouteUsage* UsageNode = Cast<UPCGEditorGraphNodeNamedRerouteUsage>(Object);
1799   Если (!UsageNode)
1801     Переходит к следующей итерации — continue;
1804   Вызывает FocusedGraphWidget->ClearSelectionSet()
1806   Если (!UsageNode->GetPCGNode())
1808     Переходит к следующей итерации — continue;
1812   Если (UPCGNamedRerouteUsageSettings* UsageSettings = Cast<UPCGNamedRerouteUsageSettings>(UsageNode->GetPCGNode()->GetSettings()))
1814     Если (UsageSettings->Declaration && UsageSettings->Declaration->GetOuter() && UsageSettings->Declaration->GetOuter()->IsA<UPCGNode>())
1816       Вызывает JumpToNode(Cast<UPCGNode>(UsageSettings->Declaration->GetOuter()))
1817       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-584641"></a>

## FPCGEditor::CanSelectNamedRerouteDeclaration

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1823 · function

```
bool FPCGEditor::CanSelectNamedRerouteDeclaration() const
```

AST · строки 1823–1843

```
1825 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
1826 Если (!FocusedGraphWidget)
1828   Возвращает false
1831 Если (FocusedGraphWidget->GetSelectedNodes().Num() != 1)
1833   Возвращает false
1836 Если (auto It = FocusedGraphWidget->GetSelectedNodes().CreateConstIterator(); It)
1838   Объявляет — const UObject* Object = *It;
1839   Возвращает Object && Object->IsA<UPCGEditorGraphNodeNamedRerouteUsage>()
1842 Возвращает false
```

<a id="sym-584642"></a>

## FPCGEditor::OnJumpToSource

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1845 · function

```
void FPCGEditor::OnJumpToSource()
```

AST · строки 1845–1869

```
1847 Если (!InternalValidationOnAction())
1849   Завершает вызов без значения
1852 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
1853 Если (!FocusedGraphWidget)
1855   Завершает вызов без значения
1858 Перебор — for (UObject* Object : FocusedGraphWidget->GetSelectedNodes())
1860   Объявляет — const UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<const UPCGEditorGraphNodeBase>(Object);
1861   Объявляет — const UPCGNode* PCGNode = PCGEditorGraphNode ? PCGEditorGraphNode->GetPCGNode() : nullptr;
1862   Объявляет — const UPCGSettings* Settings = PCGNode ? PCGNode->GetSettings() : nullptr;
1864   Если (Settings)
1866     Вызывает JumpToDefinition(Settings->GetClass())
```

<a id="sym-584643"></a>

## FPCGEditor::OnSpawnNodeByShortcut

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1871 · function

```
FReply FPCGEditor::OnSpawnNodeByShortcut(FInputChord InChord,const FVector2D & InPosition,UPCGEditorGraph * InGraph)
```

AST · строки 1871–1874

```
1873 Возвращает OnSpawnNodeByShortcut(InChord, UE::Slate::CastToVector2f(InPosition), InGraph)
```

<a id="sym-584644"></a>

## FPCGEditor::OnSpawnNodeByShortcut

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1876 · function

```
FReply FPCGEditor::OnSpawnNodeByShortcut(FInputChord InChord,const FVector2f & InPosition,UPCGEditorGraph * InGraph)
```

AST · строки 1876–1889

```
1878 Объявляет — const TSharedPtr<FEdGraphSchemaAction> Action = FPCGEditorSpawnNodeCommands::Get().GetGraphActionByChord(InChord);
1879 Если (Action.IsValid())
1881   Объявляет — TArray<UEdGraphPin*> DummyPins;
1882   Вызывает Action->PerformAction(InGraph, DummyPins, UE::Slate::FDeprecateVector2DParameter(InPosition))
1883   Возвращает FReply::Handled()
1885 Иначе
1887   Возвращает FReply::Unhandled()
```

<a id="sym-584645"></a>

## FPCGEditor::OnCreateActionMenu

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1891 · function

```
FActionMenuContent FPCGEditor::OnCreateActionMenu(UEdGraph * InGraph,const FVector2f & Location,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed OnMenuClosed)
```

AST · строки 1891–2002

```
1893 Объявляет — TSharedRef<SGraphEditorActionMenu> Menu = SNew(SGraphEditorActionMenu) .GraphObj(InGraph) .NewNodePosition(Location) .DraggedFromPins(InDraggedPins) .AutoExpandActionMenu(bAutoExpand) .OnClosedCallback(OnMenuClosed) .OnCreateWidgetForAction(SGraphActionMenu::FOnCreateWidgetForAction::CreateLambda( [](const FCreateWidgetForActionData* const Data) { return SNew(SPCGGraphActionWidget, Data); }));
1906 Если (InDraggedPins.IsEmpty())
1908   Возвращает FActionMenuContent(Menu, Menu->GetFilterTextBox())
1911 Объявляет — TSharedRef<SWidget> MenuWithOptions = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4, 4, 4, 0) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .AutoWidth() .Padding(0) [ SNew(STextBlock) .Text_Lambda([this]() { return IsContextualFilteringEnabled(PCGActionsHelpers::ECompatibilityMask::Compatible) ? LOCTEXT("PCGAllNodesShown", "Compatible Nodes") : LOCTEXT("PCGOnlyCompatibleNodesShown", "All Nodes"); }) ] +SHorizontalBox::Slot() .FillWidth(1) .HAlign(HAlign_Center) .Padding(0) [ // Left blank to separate the text from the buttons SNullWidget::NullWidget ] +SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Right) .AutoWidth() .Padding(0) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("PCGShowContextual", "Show contextual nodes only, e.g. nodes that can be connected directly.")) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox")) .OnCheckStateChanged(FOnCheckStateChanged::CreateSP(this, &FPCGEditor::OnContextualFilteringChanged, Menu.ToWeakPtr(), PCGActionsHelpers::ECompatibilityMask::Compatible)) .IsChecked(TAttribute<ECheckBoxState>::CreateSP(this, &FPCGEditor::IsContextualFilteringChecked, PCGActionsHelpers::ECompatibilityMask::Compatible)) .Padding(FMargin(2.0f, 0)) [ SNew(STextBlock) .Text(LOCTEXT("PCGContextualMenuActivated", "Contextual")) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Right) .AutoWidth() .Padding(0) [ // Accept filters SNew(SCheckBox) .ToolTipText(LOCTEXT("PCGAcceptFiltering", "Show nodes that would apply a filter")) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox")) .OnCheckStateChanged(FOnCheckStateChanged::CreateSP(this, &FPCGEditor::OnContextualFilteringChanged, Menu.ToWeakPtr(), PCGActionsHelpers::ECompatibilityMask::Filter)) .IsChecked(TAttribute<ECheckBoxState>::CreateSP(this, &FPCGEditor::IsContextualFilteringChecked, PCGActionsHelpers::ECompatibilityMask::Filter)) .IsEnabled(TAttribute<bool>::CreateSP(this, &FPCGEditor::IsContextualFilteringEnabled, PCGActionsHelpers::ECompatibilityMask::Compatible)) .Padding(FMargin(2.0f, 0)) [ SNew(SImage) .Image(FPCGEditorStyle::Get().GetBrush(PCGEditorStyleConstants::NodeFilter)) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Right) .AutoWidth() .Padding(0) [ // Accept conversions SNew(SCheckBox) .ToolTipText(LOCTEXT("PCGAcceptConversion", "Show nodes that would apply a conversion")) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox")) .OnCheckStateChanged(FOnCheckStateChanged::CreateSP(this, &FPCGEditor::OnContextualFilteringChanged, Menu.ToWeakPtr(), PCGActionsHelpers::ECompatibilityMask::Conversion)) .IsChecked(TAttribute<ECheckBoxState>::CreateSP(this, &FPCGEditor::IsContextualFilteringChecked, PCGActionsHelpers::ECompatibilityMask::Conversion)) .IsEnabled(TAttribute<bool>::CreateSP(this, &FPCGEditor::IsContextualFilteringEnabled, PCGActionsHelpers::ECompatibilityMask::Compatible)) .Padding(FMargin(2.0f, 0)) [ SNew(SImage) .Image(FPCGEditorStyle::Get().GetBrush(PCGEditorStyleConstants::NodeConvert)) ] ] ] + SVerticalBox::Slot() .Padding(0) .AutoHeight() [ Menu ];
2001 Возвращает FActionMenuContent(MenuWithOptions, Menu->GetFilterTextBox())
```

<a id="sym-584646"></a>

## FPCGEditor::OnCreateActionMenu::__anonbea4e86b0a02

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1901 · function

```
FPCGEditor::OnCreateActionMenu::__anonbea4e86b0a02(const FCreateWidgetForActionData* const Data)
```

Лямбда AST · строки 1901–1903

```
1900 Захват лямбды — []
1902 Возвращает SNew(SPCGGraphActionWidget, Data)
```

<a id="sym-584647"></a>

## FPCGEditor::OnCreateActionMenu::__anonbea4e86b0b02

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 1926 · function

```
FPCGEditor::OnCreateActionMenu::__anonbea4e86b0b02()
```

Лямбда AST · строки 1926–1928

```
1925 Захват лямбды — [this]
1927 Возвращает IsContextualFilteringEnabled(PCGActionsHelpers::ECompatibilityMask::Compatible) ? LOCTEXT("PCGAllNodesShown", "Compatible Nodes") : LOCTEXT("PCGOnlyCompatibleNodesShown", "All Nodes")
```

<a id="sym-584648"></a>

## FPCGEditor::GetContextualCompatibilityMask

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2004 · function

```
PCGActionsHelpers::ECompatibilityMask FPCGEditor::GetContextualCompatibilityMask() const
```

AST · строки 2004–2008

```
2007 Возвращает !!(ContextualActionMask & PCGActionsHelpers::ECompatibilityMask::Compatible) ? ContextualActionMask : PCGActionsHelpers::ECompatibilityMask::NoMask
```

<a id="sym-584649"></a>

## FPCGEditor::OnContextualFilteringChanged

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2010 · function

```
void FPCGEditor::OnContextualFilteringChanged(ECheckBoxState NewState,const TWeakPtr<SGraphEditorActionMenu> WeakActionMenu,PCGActionsHelpers::ECompatibilityMask AffectedMask)
```

AST · строки 2010–2025

```
2012 Если (NewState == ECheckBoxState::Checked)
2014   Обновляет ContextualActionMask операцией |= с AffectedMask
2016 Иначе
2018   Обновляет ContextualActionMask операцией &= с ~AffectedMask
2021 Если (TSharedPtr<SGraphEditorActionMenu> ActionMenu = WeakActionMenu.Pin())
2023   Вызывает ActionMenu->RefreshAllActions()
```

<a id="sym-584650"></a>

## FPCGEditor::IsContextualFilteringEnabled

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2027 · function

```
bool FPCGEditor::IsContextualFilteringEnabled(PCGActionsHelpers::ECompatibilityMask AffectedMask) const
```

AST · строки 2027–2030

```
2029 Возвращает !!(ContextualActionMask & AffectedMask)
```

<a id="sym-584651"></a>

## FPCGEditor::IsContextualFilteringChecked

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2032 · function

```
ECheckBoxState FPCGEditor::IsContextualFilteringChecked(PCGActionsHelpers::ECompatibilityMask AffectedMask) const
```

AST · строки 2032–2035

```
2034 Возвращает IsContextualFilteringEnabled(AffectedMask) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-584652"></a>

## FPCGEditor::OnCollapseNodesInSubgraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2037 · function

```
void FPCGEditor::OnCollapseNodesInSubgraph(bool bCollapseToEmbeddedSubgraph)
```

AST с фрагментами · строки 2037–2160

```
2039 Если (!InternalValidationOnAction())
2041   Завершает вызов без значения
2044 Объявляет — UPCGGraph* PCGGraph = GetFocusedGraph();
2045 Вызывает check(PCGGraph)
2048 Объявляет — TArray<UPCGNode*> NodesToCollapse;
2049 Объявляет — TArray<UObject*> ExtraNodesToCollapse;
2051 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
2052 Вызывает check(FocusedGraphWidget)
2053 Перебор — for (UObject* Object : FocusedGraphWidget->GetSelectedNodes())
2055   Вызывает check(Object)
2058   Если (Object->IsA<UPCGEditorGraphNodeInput>() || Object->IsA<UPCGEditorGraphNodeOutput>())
2060     Переходит к следующей итерации — continue;
2063   Если (UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<UPCGEditorGraphNodeBase>(Object))
2065     Объявляет — UPCGNode* PCGNode = PCGEditorGraphNode->GetPCGNode();
2066     Вызывает check(PCGNode)
2067     Вызывает NodesToCollapse.Add(PCGNode)
2069   Иначе
2069     Если (UEdGraphNode* GraphNode = Cast<UEdGraphNode>(Object))
2071       Вызывает ExtraNodesToCollapse.Add(GraphNode)
2076 Если (NodesToCollapse.Num() <= 1)
2078   Вызывает UE_LOGF(LogPCGEditor, Warning, "There were less than 2 PCG nodes selected, abort")
2079   Завершает вызов без значения
2083 Объявляет — TObjectPtr<UPCGGraph> NewPCGGraph = nullptr;
2085 Если (!bCollapseToEmbeddedSubgraph)
2087   Объявляет — IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
2089   Объявляет — TObjectPtr<UPCGGraphFactory> Factory = NewObject<UPCGGraphFactory>();
2090   Записывает в Factory->bSkipTemplateSelection значение true
2092   Объявляет — FString NewPackageName;
2093   Объявляет — FString NewAssetName;
2094   Вызывает PCGEditorUtils::GetParentPackagePathAndUniqueName(PCGGraph, LOCTEXT("NewPCGSubgraphAsset", "NewPCGSubgraph").ToString(), NewPackageName, NewAssetName)
2096   Записывает в NewPCGGraph значение Cast<UPCGGraph>(AssetTools.CreateAssetWithDialog(NewAssetName, NewPackageName, PCGGraph->GetClass(), Factory, "PCGEditor_CollapseInSubgraph"))
2098   Если (NewPCGGraph == nullptr)
2100     Вызывает UE_LOGF(LogPCGEditor, Warning, "Subgraph asset creation was aborted or failed, abort.")
2101     Завершает вызов без значения
2106 Объявляет — FScopedTransaction Transaction(LOCTEXT("PCGCollapseInSubgraphMessage", "[PCG] Collapse into Subgraph"));
2108 Объявляет — UPCGGraph* RootGraph = nullptr;
2110 Если (bCollapseToEmbeddedSubgraph)
2112   Записывает в RootGraph значение PCGGraph
2113   Если (PCGGraph->IsEmbeddedSubgraph())
2115     Записывает в RootGraph значение PCGGraph->GetEmbeddedParentGraph()
2118   Вызывает RootGraph->DisableNotificationsForEditor()
2121 Операция — ON_SCOPE_EXIT { if (RootGraph) { RootGraph->EnableNotificationsForEditor(); } }
2129 Если (bCollapseToEmbeddedSubgraph)
2131   Записывает в NewPCGGraph значение RootGraph->AddNewEmbeddedSubgraph()
2134 Объявляет — FText OutFailReason;
2135 Объявляет — const UPCGEditorGraphSchema* PCGSchema = CastChecked<UPCGEditorGraphSchema>(PCGGraph->GetEditorGraph()->GetSchema());
2136 Записывает в NewPCGGraph значение FPCGSubgraphHelpers::CollapseIntoSubgraphWithReason(PCGGraph, NodesToCollapse, ExtraNodesToCollapse, OutFailReason, NewPCGGraph, PCGSchema->GetSubgraphSettingsClass())
2138 Если (NewPCGGraph == nullptr)
2140   Вызывает FMessageDialog::Open(EAppMsgType::Ok, OutFailReason, LOCTEXT("PCGCollapseInSubgraphFailed", "PCG Subgraph Collapse Failed"))
2141   Вызывает Transaction.Cancel()
2142   Завершает вызов без значения
2146 Вызывает PCGGraph->GetEditorGraph()->ReconstructGraph()
2149 Если (NewPCGGraph)
2151   Если (!NewPCGGraph->IsEmbeddedSubgraph())
2154     Вызывает UEditorAssetLibrary::SaveLoadedAsset(NewPCGGraph)
2158   Вызывает FocusedGraphWidget->NotifyGraphChanged()
```

<a id="sym-584653"></a>

## FPCGEditor::CanExportNodes

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2162 · function

```
bool FPCGEditor::CanExportNodes() const
```

AST · строки 2162–2202

```
2164 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
2165 Если (!FocusedGraphWidget)
2167   Возвращает false
2170 Перебор — for (const UObject* Object : FocusedGraphWidget->GetSelectedNodes())
2172   Вызывает check(Object)
2175   Если (Object->IsA<UPCGEditorGraphNodeInput>() || Object->IsA<UPCGEditorGraphNodeOutput>())
2177     Переходит к следующей итерации — continue;
2181   Если (Object->IsA<UPCGEditorGraphNodeReroute>() || Object->IsA<UPCGEditorGraphNodeNamedRerouteBase>())
2183     Переходит к следующей итерации — continue;
2186   Если (const UPCGEditorGraphNodeBase* GraphNode = Cast<UPCGEditorGraphNodeBase>(Object))
2189     Если (const UPCGBaseSubgraphNode* SubgraphNode = Cast<UPCGBaseSubgraphNode>(GraphNode->GetPCGNode()))
2191       Если (SubgraphNode->GetSubgraph() && SubgraphNode->GetSubgraph()->IsEmbeddedSubgraph())
2193         Переходит к следующей итерации — continue;
2197     Возвращает true
2201 Возвращает false
```

<a id="sym-584654"></a>

## FPCGEditor::OnExportNodes

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2204 · function

```
void FPCGEditor::OnExportNodes()
```

AST · строки 2204–2263

```
2206 Объявляет — UPCGEditorGraph* FocusedEditorGraph = GetFocusedEditorGraph();
2207 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
2208 Если (!FocusedEditorGraph || !FocusedGraphWidget)
2210   Вызывает UE_LOGF(LogPCGEditor, Error, "FocusedGraphWidget or Focused editor graph is null, aborting")
2211   Завершает вызов без значения
2214 Объявляет — IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
2216 Перебор — for (UObject* Object : FocusedGraphWidget->GetSelectedNodes())
2218   Вызывает check(Object)
2221   Если (Object->IsA<UPCGEditorGraphNodeInput>() || Object->IsA<UPCGEditorGraphNodeOutput>())
2223     Переходит к следующей итерации — continue;
2226   Объявляет — UPCGSettings* Settings = nullptr;
2228   Если (UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<UPCGEditorGraphNodeBase>(Object))
2230     Объявляет — UPCGNode* PCGNode = PCGEditorGraphNode->GetPCGNode();
2231     Вызывает check(PCGNode)
2234     Если (const UPCGBaseSubgraphNode* SubgraphNode = Cast<UPCGBaseSubgraphNode>(PCGNode))
2236       Если (SubgraphNode->GetSubgraph() && SubgraphNode->GetSubgraph()->IsEmbeddedSubgraph())
2238         Переходит к следующей итерации — continue;
2242     Записывает в Settings значение PCGNode->GetSettings()
2245   Если (!Settings)
2247     Переходит к следующей итерации — continue;
2251   Объявляет — FString NewPackageName;
2252   Объявляет — FString NewAssetName;
2253   Вызывает PCGEditorUtils::GetParentPackagePathAndUniqueName(GetFocusedGraph(), LOCTEXT("NewPCGSettingsAsset", "NewPCGSettings").ToString(), NewPackageName, NewAssetName)
2255   Объявляет — UObject* NewSettings = AssetTools.DuplicateAssetWithDialogAndTitle(NewAssetName, NewPackageName, Settings, NSLOCTEXT("PCGEditor_ExportNodes", "PCGEditor_ExportNodesTitle", "Export Settings As..."));
2257   Если (NewSettings == nullptr)
2259     Вызывает UE_LOGF(LogPCGEditor, Warning, "Settings asset creation was aborted or failed, abort.")
2260     Завершает вызов без значения
```

<a id="sym-584655"></a>

## FPCGEditor::OnConvertToStandaloneNodes

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2265 · function

```
void FPCGEditor::OnConvertToStandaloneNodes()
```

AST · строки 2265–2308

```
2267 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
2268 Если (!FocusedGraphWidget)
2270   Завершает вызов без значения
2273 Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorConvertToStandaloneMessage", "PCG Editor: Converting instanced nodes to standalone"), nullptr);
2275 Перебор — for (UObject* Object : FocusedGraphWidget->GetSelectedNodes())
2277   Вызывает check(Object)
2279   Если (Object->IsA<UPCGEditorGraphNodeInput>() || Object->IsA<UPCGEditorGraphNodeOutput>())
2281     Переходит к следующей итерации — continue;
2284   Если (UPCGEditorGraphNodeBase* Node = Cast<UPCGEditorGraphNodeBase>(Object))
2286     Если (UPCGNode* PCGNode = Node->GetPCGNode())
2288       Если (PCGNode->IsInstance())
2290         Вызывает PCGNode->Modify()
2292         Объявляет — UPCGSettings* SourceSettings = PCGNode->GetSettings();
2293         Вызывает check(SourceSettings)
2295         Объявляет — UPCGSettings* SettingsCopy = DuplicateObject(SourceSettings, PCGNode);
2296         Вызывает SettingsCopy->SetFlags(RF_Transactional)
2298         Вызывает PCGNode->SetSettingsInterface(SettingsCopy)
2302     Вызывает Node->ReconstructNode()
2307 Вызывает FocusedGraphWidget->NotifyGraphChanged()
```

<a id="sym-584656"></a>

## FPCGEditor::CanConvertToStandaloneNodes

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2310 · function

```
bool FPCGEditor::CanConvertToStandaloneNodes() const
```

AST · строки 2310–2341

```
2312 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
2313 Если (!FocusedGraphWidget)
2315   Возвращает false
2318 Перебор — for (const UObject* Object : FocusedGraphWidget->GetSelectedNodes())
2320   Вызывает check(Object)
2323   Если (Object->IsA<UPCGEditorGraphNodeInput>() || Object->IsA<UPCGEditorGraphNodeOutput>())
2325     Переходит к следующей итерации — continue;
2328   Если (const UPCGEditorGraphNodeBase* Node = Cast<const UPCGEditorGraphNodeBase>(Object))
2330     Если (const UPCGNode* PCGNode = Node->GetPCGNode())
2332       Если (PCGNode->IsInstance())
2334         Возвращает true
2340 Возвращает false
```

<a id="sym-584657"></a>

## FPCGEditor::OnToggleInspected

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2343 · function

```
void FPCGEditor::OnToggleInspected()
```

AST · строки 2343–2359

```
2345 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
2346 Если (!FocusedGraphWidget)
2348   Завершает вызов без значения
2351 Объявляет — UEdGraphNode* GraphNode = FocusedGraphWidget->GetSingleSelectedNode();
2352 Объявляет — UPCGEditorGraphNodeBase* PCGGraphNodeBase = Cast<UPCGEditorGraphNodeBase>(GraphNode);
2354 Объявляет — const UPCGNode* PCGNode = PCGGraphNodeBase ? PCGGraphNodeBase->GetPCGNode() : nullptr;
2355 Объявляет — const UPCGSettingsInterface* PCGSettingsInterface = PCGNode ? PCGNode->GetSettingsInterface() : nullptr;
2358 Вызывает SetNodeInspected(PCGGraphNodeBase, /*bValue=*/ PCGGraphNodeBase ? !PCGGraphNodeBase->GetInspected() : false)
```

<a id="sym-584658"></a>

## FPCGEditor::SetNodeInspected

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2361 · function

```
void FPCGEditor::SetNodeInspected(UPCGEditorGraphNodeBase * InspectedNode,bool bValue)
```

AST · строки 2361–2500

```
2363 Если (InspectedNode && InspectedNode->GetInspected() == bValue)
2366   Завершает вызов без значения
2369 Объявляет — const UPCGNode* PCGNode = InspectedNode ? InspectedNode->GetPCGNode() : nullptr;
2370 Объявляет — const UPCGSettingsInterface* PCGSettingsInterface = PCGNode ? PCGNode->GetSettingsInterface() : nullptr;
2372 Если (PCGSettingsInterface && !PCGSettingsInterface->CanBeDebugged())
2374   Завершает вызов без значения
2377 Объявляет — TArray<UPCGEditorGraphNodeBase*, TInlineAllocator<4>> InspectedNodesBefore;
2378 Перебор — for (TSharedPtr<SPCGEditorGraphAttributeListView> AttributeListView : AttributesWidgets)
2380   Если (AttributeListView.IsValid() && AttributeListView->GetNodeBeingInspected())
2382     Вызывает InspectedNodesBefore.Add(AttributeListView->GetNodeBeingInspected())
2386 Объявляет — bool bIsInspecting = false;
2388 Объявляет — const auto FindInspectedNodePredicate = [PCGNode](const UPCGEditorGraphNodeBase* InNode) { return InNode && InNode->GetPCGNode() == PCGNode; };
2391 Если (InspectedNodesBefore.ContainsByPredicate(FindInspectedNodePredicate))
2393   Вызывает InspectedNode->SetInspected(false)
2395   Перебор — for (TSharedPtr<SPCGEditorGraphAttributeListView> AttributeListView : AttributesWidgets)
2397     Если (AttributeListView.IsValid() && AttributeListView->GetNodeBeingInspected() && AttributeListView->GetNodeBeingInspected()->GetPCGNode() == PCGNode)
2401       Вызывает AttributeListView->SetNodeBeingInspected(nullptr)
2405   Если (DataOverridesWidget.IsValid())
2407     Вызывает DataOverridesWidget->SetNodeBeingInspected(nullptr)
2410 Иначе
2412   Объявляет — TArray<UPCGEditorGraphNodeBase*, TInlineAllocator<4>> InspectedNodesAfter;
2414   Цикл — for (int32 Index = 0; Index < PCGEditorTabs::NumAttributeTabs; ++Index)
2417     Если (!AttributesWidgets[Index].IsValid())
2419       Вызывает GetOrCreateAttributesWidget(Index)
2420       Вызывает check(AttributesWidgets[Index].IsValid())
2423     Если (!AttributesWidgets[Index]->IsLocked())
2425       Вызывает AttributesWidgets[Index]->SetNodeBeingInspected(InspectedNode)
2427       Вызывает InspectedNodesAfter.Add(AttributesWidgets[Index]->GetNodeBeingInspected())
2431   Вызывает GetOrCreateDataOverridesWidget()->SetNodeBeingInspected(InspectedNode)
2433   Перебор — for (UPCGEditorGraphNodeBase* BeforeNode : InspectedNodesBefore)
2435     Если (BeforeNode && !InspectedNodesAfter.ContainsByPredicate( [&BeforeNode](const UPCGEditorGraphNodeBase* AfterNode) { return BeforeNode ? BeforeNode->GetPCGNode() == AfterNode->GetPCGNode() : false; } ))
2443       Вызывает BeforeNode->SetInspected(false)
2447   Если (InspectedNode && InspectedNodesAfter.Contains(InspectedNode))
2449     Вызывает InspectedNode->SetInspected(true)
2450     Записывает в bIsInspecting значение true
2454 Если (bIsInspecting)
2457   Объявляет — auto InvokeFirstTab = [this, InspectedNode](bool bVisibleOnly) -> bool { for (int AttributeListViewIndex = 0; AttributeListViewIndex < PCGEditorTabs::NumAttributeTabs; ++AttributeListViewIndex) { TSharedPtr<SPCGEditorGraphAttributeListView> AttributeListView = AttributesWidgets[AttributeListViewIndex]; if (AttributeListView.IsValid() && AttributeListView->GetNodeBeingInspected() == InspectedNode) { if (!bVisibleOnly || TabManager->FindExistingLiveTab(FTabId(PCGEditorTabs::AttributesID[AttributeListViewIndex]))) { if (IsPanelAvailable(PCGEditorTabs::AttributesID[AttributeListViewIndex])) { GetTabManager()->TryInvokeTab(FTabId(PCGEditorTabs::AttributesID[AttributeListViewIndex])); return true; } } } } return false; };
2479   Объявляет — const bool bDataOverridesActive = TabManager->FindExistingLiveTab(FTabId(PCGEditorTabs::DataOverridesID)).IsValid();
2480   Объявляет — const bool bTabSummoned = !bDataOverridesActive && (InvokeFirstTab(true) || InvokeFirstTab(false));
2483   Если (!bTabSummoned && !bDataOverridesActive && IsPanelAvailable(PCGEditorTabs::AttributesID[0]))
2485     Вызывает GetTabManager()->TryInvokeTab(FTabId(PCGEditorTabs::AttributesID[0]))
2488   Если (DebugObjectTreeWidget.IsValid())
2490     Вызывает DebugObjectTreeWidget->SetNodeBeingInspected(PCGNode)
2493 Иначе
2493   Если (DebugObjectTreeWidget.IsValid())
2495     Вызывает DebugObjectTreeWidget->SetNodeBeingInspected(nullptr)
2499 Вызывает UpdateAfterInspectedStackChanged(InspectionDataManager.GetStackBeingInspected())
```

<a id="sym-584659"></a>

## FPCGEditor::SetNodeInspected::__anonbea4e86b0c02

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2388 · function

```
FPCGEditor::SetNodeInspected::__anonbea4e86b0c02(const UPCGEditorGraphNodeBase* InNode)
```

Лямбда AST · строки 2388–2388

```
2388 Захват лямбды — [PCGNode]
2388 Возвращает InNode && InNode->GetPCGNode() == PCGNode
```

<a id="sym-584660"></a>

## FPCGEditor::SetNodeInspected::__anonbea4e86b0d02

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2438 · function

```
FPCGEditor::SetNodeInspected::__anonbea4e86b0d02(const UPCGEditorGraphNodeBase* AfterNode)
```

Лямбда AST · строки 2438–2440

```
2437 Захват лямбды — [&BeforeNode]
2439 Возвращает BeforeNode ? BeforeNode->GetPCGNode() == AfterNode->GetPCGNode() : false
```

<a id="sym-584661"></a>

## FPCGEditor::SetNodeInspected::__anonbea4e86b0e02

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2458 · function

```
bool FPCGEditor::SetNodeInspected::__anonbea4e86b0e02(bool bVisibleOnly)
```

Лямбда AST · строки 2458–2476

```
2457 Захват лямбды — [this, InspectedNode]
2459 Цикл — for (int AttributeListViewIndex = 0; AttributeListViewIndex < PCGEditorTabs::NumAttributeTabs; ++AttributeListViewIndex)
2461   Объявляет — TSharedPtr<SPCGEditorGraphAttributeListView> AttributeListView = AttributesWidgets[AttributeListViewIndex];
2462   Если (AttributeListView.IsValid() && AttributeListView->GetNodeBeingInspected() == InspectedNode)
2464     Если (!bVisibleOnly || TabManager->FindExistingLiveTab(FTabId(PCGEditorTabs::AttributesID[AttributeListViewIndex])))
2466       Если (IsPanelAvailable(PCGEditorTabs::AttributesID[AttributeListViewIndex]))
2468         Вызывает GetTabManager()->TryInvokeTab(FTabId(PCGEditorTabs::AttributesID[AttributeListViewIndex]))
2469         Возвращает true
2475 Возвращает false
```

<a id="sym-584662"></a>

## FPCGEditor::CanToggleInspected

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2502 · function

```
bool FPCGEditor::CanToggleInspected() const
```

AST · строки 2502–2533

```
2504 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
2505 Если (!FocusedGraphWidget)
2507   Возвращает false
2510 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = FocusedGraphWidget->GetSelectedNodes();
2511 Если (SelectedNodes.Num() != 1)
2514   Возвращает false
2517 Перебор — for (const UObject* Object : FocusedGraphWidget->GetSelectedNodes())
2519   Объявляет — const UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<UPCGEditorGraphNodeBase>(Object);
2520   Если (!PCGEditorGraphNode)
2522     Возвращает false
2525   Объявляет — const UPCGSettingsInterface* PCGSettingsInterface = PCGEditorGraphNode->GetPCGNode() ? PCGEditorGraphNode->GetPCGNode()->GetSettingsInterface() : nullptr;
2526   Если (PCGSettingsInterface && PCGSettingsInterface->CanBeDebugged())
2528     Возвращает true
2532 Возвращает false
```

<a id="sym-584663"></a>

## FPCGEditor::GetInspectedCheckState

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2535 · function

```
ECheckBoxState FPCGEditor::GetInspectedCheckState() const
```

AST · строки 2535–2575

```
2537 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
2538 Если (!FocusedGraphWidget)
2540   Возвращает ECheckBoxState::Unchecked
2543 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = FocusedGraphWidget->GetSelectedNodes();
2545 Если (SelectedNodes.IsEmpty())
2547   Возвращает ECheckBoxState::Unchecked
2550 Объявляет — bool bAllEnabled = true;
2551 Объявляет — bool bAnyEnabled = false;
2553 Перебор — for (UObject* Object : SelectedNodes)
2555   Объявляет — const UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<UPCGEditorGraphNodeBase>(Object);
2556   Если (!PCGEditorGraphNode)
2558     Переходит к следующей итерации — continue;
2561   Обновляет bAllEnabled операцией &= с PCGEditorGraphNode->GetInspected()
2562   Обновляет bAnyEnabled операцией |= с PCGEditorGraphNode->GetInspected()
2565 Если (bAllEnabled)
2567   Возвращает ECheckBoxState::Checked
2569 Иначе
2569   Если (bAnyEnabled)
2571     Возвращает ECheckBoxState::Undetermined
2574 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-584664"></a>

## FPCGEditor::OnToggleEnabled

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2577 · function

```
void FPCGEditor::OnToggleEnabled()
```

AST · строки 2577–2632

```
2579 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
2580 Если (!FocusedGraphWidget)
2582   Завершает вызов без значения
2585 Объявляет — const ECheckBoxState CheckState = GetEnabledCheckState();
2586 Объявляет — const bool bNewCheckState = !(CheckState != ECheckBoxState::Unchecked);
2589 Объявляет — TArray<FPCGDeferNodeReconstructScope> DeferredEditorNodes;
2591 Объявляет — FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorToggleEnableTransactionMessage", "PCG Editor: Toggle Enable Nodes"), nullptr);
2593 Объявляет — UPCGGraph* PCGGraph = GetFocusedGraph();
2594 Если (!ensure(PCGGraph))
2596   Завершает вызов без значения
2599 Вызывает PCGGraph->DisableNotificationsForEditor()
2601 Объявляет — bool bChanged = false;
2602 Перебор — for (UObject* Object : FocusedGraphWidget->GetSelectedNodes())
2604   Объявляет — UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<UPCGEditorGraphNodeBase>(Object);
2605   Объявляет — UPCGNode* PCGNode = PCGEditorGraphNode ? PCGEditorGraphNode->GetPCGNode() : nullptr;
2606   Объявляет — UPCGSettingsInterface* PCGSettingsInterface = PCGNode ? PCGNode->GetSettingsInterface() : nullptr;
2608   Если (!PCGSettingsInterface || !PCGSettingsInterface->CanBeDisabled())
2610     Переходит к следующей итерации — continue;
2613   Если (PCGSettingsInterface->bEnabled != bNewCheckState)
2615     Вызывает DeferredEditorNodes.Emplace(PCGEditorGraphNode)
2616     Вызывает PCGSettingsInterface->Modify()
2617     Вызывает PCGSettingsInterface->SetEnabled(bNewCheckState)
2618     Записывает в bChanged значение true
2622 Вызывает PCGGraph->EnableNotificationsForEditor()
2624 Если (bChanged)
2626   Вызывает FocusedGraphWidget->NotifyGraphChanged()
2628 Иначе
2630   Вызывает Transaction.Cancel()
```

<a id="sym-584665"></a>

## FPCGEditor::CanToggleEnabled

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2634 · function

```
bool FPCGEditor::CanToggleEnabled() const
```

AST · строки 2634–2659

```
2636 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
2637 Если (!FocusedGraphWidget)
2639   Возвращает false
2642 Перебор — for (const UObject* Object : FocusedGraphWidget->GetSelectedNodes())
2644   Объявляет — const UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<UPCGEditorGraphNodeBase>(Object);
2645   Объявляет — const UPCGNode* PCGNode = PCGEditorGraphNode ? PCGEditorGraphNode->GetPCGNode() : nullptr;
2646   Если (!PCGNode)
2648     Переходит к следующей итерации — continue;
2651   Если (PCGNode->GetSettingsInterface() && PCGNode->GetSettingsInterface()->CanBeDisabled())
2653     Возвращает true
2658 Возвращает false
```

<a id="sym-584666"></a>

## FPCGEditor::GetEnabledCheckState

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2661 · function

```
ECheckBoxState FPCGEditor::GetEnabledCheckState() const
```

AST · строки 2661–2697

```
2663 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
2664 Если (!FocusedGraphWidget)
2666   Возвращает ECheckBoxState::Unchecked
2669 Объявляет — bool bAllEnabled = true;
2670 Объявляет — bool bAnyEnabled = false;
2672 Перебор — for (const UObject* Object : FocusedGraphWidget->GetSelectedNodes())
2674   Объявляет — const UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<UPCGEditorGraphNodeBase>(Object);
2675   Объявляет — const UPCGNode* PCGNode = PCGEditorGraphNode ? PCGEditorGraphNode->GetPCGNode() : nullptr;
2676   Объявляет — const UPCGSettingsInterface* PCGSettingsInterface = PCGNode ? PCGNode->GetSettingsInterface() : nullptr;
2678   Если (!PCGSettingsInterface || !PCGSettingsInterface->CanBeDisabled())
2680     Переходит к следующей итерации — continue;
2683   Обновляет bAllEnabled операцией &= с PCGSettingsInterface->bEnabled
2684   Обновляет bAnyEnabled операцией |= с PCGSettingsInterface->bEnabled
2687 Если (bAllEnabled)
2689   Возвращает ECheckBoxState::Checked
2691 Иначе
2691   Если (bAnyEnabled)
2693     Возвращает ECheckBoxState::Undetermined
2696 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-584667"></a>

## FPCGEditor::OnToggleDebug

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2699 · function

```
void FPCGEditor::OnToggleDebug()
```

AST · строки 2699–2731

```
2701 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
2702 Если (!FocusedGraphWidget)
2704   Завершает вызов без значения
2707 Объявляет — const ECheckBoxState CheckState = GetDebugCheckState();
2708 Объявляет — const bool bNewCheckState = !(CheckState != ECheckBoxState::Unchecked);
2710 Объявляет — FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorToggleDebugTransactionMessage", "PCG Editor: Toggle Debug Nodes"), nullptr);
2712 Объявляет — bool bChanged = false;
2713 Перебор — for (UObject* Object : FocusedGraphWidget->GetSelectedNodes())
2715   Объявляет — UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<UPCGEditorGraphNodeBase>(Object);
2716   Объявляет — UPCGNode* PCGNode = PCGEditorGraphNode ? PCGEditorGraphNode->GetPCGNode() : nullptr;
2717   Объявляет — UPCGSettingsInterface* PCGSettingsInterface = PCGNode ? PCGNode->GetSettingsInterface() : nullptr;
2719   Если (!PCGSettingsInterface || !PCGSettingsInterface->CanBeDebugged())
2721     Переходит к следующей итерации — continue;
2724   Обновляет bChanged операцией |= с PCGSettingsInterface->SetDebugged(bNewCheckState)
2727 Если (!bChanged)
2729   Вызывает Transaction.Cancel()
```

<a id="sym-584668"></a>

## FPCGEditor::CanToggleDebug

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2733 · function

```
bool FPCGEditor::CanToggleDebug() const
```

AST · строки 2733–2754

```
2735 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
2736 Если (!FocusedGraphWidget)
2738   Возвращает false
2741 Перебор — for (const UObject* Object : FocusedGraphWidget->GetSelectedNodes())
2743   Объявляет — const UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<UPCGEditorGraphNodeBase>(Object);
2744   Объявляет — const UPCGNode* PCGNode = PCGEditorGraphNode ? PCGEditorGraphNode->GetPCGNode() : nullptr;
2746   Если (PCGNode && PCGNode->GetSettingsInterface()->CanBeDebugged())
2748     Возвращает true
2753 Возвращает false
```

<a id="sym-584669"></a>

## FPCGEditor::OnDebugOnlySelected

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2756 · function

```
void FPCGEditor::OnDebugOnlySelected()
```

AST · строки 2756–2820

```
2758 Объявляет — UPCGEditorGraph* FocusedEditorGraph = GetFocusedEditorGraph();
2759 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
2760 Если (!FocusedEditorGraph || !FocusedGraphWidget)
2762   Завершает вызов без значения
2765 Объявляет — bool bChanged = false;
2767 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = FocusedGraphWidget->GetSelectedNodes();
2769 Объявляет — FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorDebugOnlySelectedTransactionMessage", "PCG Editor: Debug only selected nodes"), nullptr);
2771 Объявляет — bool bAnyNonSelectedNodesDebugged = false;
2772 Объявляет — bool bAllSelectedNodesDebugged = true;
2775 Перебор — for (const UEdGraphNode* Node : FocusedEditorGraph->Nodes)
2777   Объявляет — const UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<UPCGEditorGraphNodeBase>(Node);
2778   Объявляет — const UPCGNode* PCGNode = PCGEditorGraphNode ? PCGEditorGraphNode->GetPCGNode() : nullptr;
2779   Объявляет — const UPCGSettingsInterface* PCGSettingsInterface = PCGNode ? PCGNode->GetSettingsInterface() : nullptr;
2780   Если (!PCGSettingsInterface)
2782     Переходит к следующей итерации — continue;
2785   Если (SelectedNodes.Contains(PCGEditorGraphNode))
2787     Обновляет bAllSelectedNodesDebugged операцией &= с PCGSettingsInterface->bDebug
2789   Иначе
2791     Обновляет bAnyNonSelectedNodesDebugged операцией |= с PCGSettingsInterface->bDebug
2797 Объявляет — const bool bTargetDebugState = bAnyNonSelectedNodesDebugged || !bAllSelectedNodesDebugged;
2799 Перебор — for (UEdGraphNode* Node : FocusedEditorGraph->Nodes)
2801   Объявляет — UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<UPCGEditorGraphNodeBase>(Node);
2802   Объявляет — UPCGNode* PCGNode = PCGEditorGraphNode ? PCGEditorGraphNode->GetPCGNode() : nullptr;
2803   Объявляет — UPCGSettingsInterface* PCGSettingsInterface = PCGNode ? PCGNode->GetSettingsInterface() : nullptr;
2805   Если (!PCGSettingsInterface || !PCGSettingsInterface->CanBeDebugged())
2807     Переходит к следующей итерации — continue;
2811   Объявляет — const bool bShouldBeDebug = SelectedNodes.Contains(PCGEditorGraphNode) ? bTargetDebugState : false;
2813   Обновляет bChanged операцией |= с PCGSettingsInterface->SetDebugged(bShouldBeDebug)
2816 Если (!bChanged)
2818   Вызывает Transaction.Cancel()
```

<a id="sym-584670"></a>

## FPCGEditor::OnDisableDebugOnAllNodes

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2822 · function

```
void FPCGEditor::OnDisableDebugOnAllNodes()
```

AST · строки 2822–2851

```
2824 Объявляет — UPCGEditorGraph* FocusedEditorGraph = GetFocusedEditorGraph();
2825 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
2826 Если (!FocusedEditorGraph || !FocusedGraphWidget)
2828   Завершает вызов без значения
2831 Объявляет — bool bChanged = false;
2832 Объявляет — FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorDisableDebugAllNodesTransactionMessage", "PCG Editor: Disable debug on all nodes"), nullptr);
2834 Перебор — for (UEdGraphNode* Node : FocusedEditorGraph->Nodes)
2836   Объявляет — UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<UPCGEditorGraphNodeBase>(Node);
2837   Объявляет — UPCGNode* PCGNode = PCGEditorGraphNode ? PCGEditorGraphNode->GetPCGNode() : nullptr;
2838   Объявляет — UPCGSettingsInterface* PCGSettingsInterface = PCGNode ? PCGNode->GetSettingsInterface() : nullptr;
2839   Если (!PCGSettingsInterface)
2841     Переходит к следующей итерации — continue;
2844   Обновляет bChanged операцией |= с PCGSettingsInterface->SetDebugged(false)
2847 Если (!bChanged)
2849   Вызывает Transaction.Cancel()
```

<a id="sym-584671"></a>

## FPCGEditor::GetDebugCheckState

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2853 · function

```
ECheckBoxState FPCGEditor::GetDebugCheckState() const
```

AST · строки 2853–2889

```
2855 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
2856 Если (!FocusedGraphWidget)
2858   Возвращает ECheckBoxState::Unchecked
2861 Объявляет — bool bAllDebug = true;
2862 Объявляет — bool bAnyDebug = false;
2864 Перебор — for (const UObject* Object : FocusedGraphWidget->GetSelectedNodes())
2866   Объявляет — const UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<UPCGEditorGraphNodeBase>(Object);
2867   Объявляет — const UPCGNode* PCGNode = PCGEditorGraphNode ? PCGEditorGraphNode->GetPCGNode() : nullptr;
2868   Объявляет — const UPCGSettingsInterface* PCGSettingsInterface = PCGNode ? PCGNode->GetSettingsInterface() : nullptr;
2870   Если (!PCGSettingsInterface || !PCGSettingsInterface->CanBeDebugged())
2872     Переходит к следующей итерации — continue;
2875   Обновляет bAllDebug операцией &= с PCGSettingsInterface->bDebug
2876   Обновляет bAnyDebug операцией |= с PCGSettingsInterface->bDebug
2879 Если (bAllDebug)
2881   Возвращает ECheckBoxState::Checked
2883 Иначе
2883   Если (bAnyDebug)
2885     Возвращает ECheckBoxState::Undetermined
2888 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-584672"></a>

## FPCGEditor::OnEditInViewport

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2891 · function

```
void FPCGEditor::OnEditInViewport()
```

AST · строки 2891–2945

```
2893 Объявляет — UPCGEditorGraph* FocusedEditorGraph = GetFocusedEditorGraph();
2894 Объявляет — const TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
2895 Если (!FocusedEditorGraph || !FocusedGraphWidget)
2897   Завершает вызов без значения
2900 Объявляет — UEdGraphNode* SelectedGraphNode = FocusedGraphWidget->GetSingleSelectedNode();
2901 Объявляет — UPCGEditorGraphNodeBase* SelectedEditorGraphNode = Cast<UPCGEditorGraphNodeBase>(SelectedGraphNode);
2902 Объявляет — const UPCGNode* SelectedPCGNode = SelectedEditorGraphNode ? SelectedEditorGraphNode->GetPCGNode() : nullptr;
2903 Объявляет — UPCGSettingsInterface* SelectedSettingsInterface = SelectedPCGNode ? SelectedPCGNode->GetSettingsInterface() : nullptr;
2905 Если (!SelectedSettingsInterface || !SelectedSettingsInterface->CanBeDebugged())
2907   Завершает вызов без значения
2910 Если (!SelectedSettingsInterface->IsTemporaryManualEditingEnabled())
2913   Перебор — for (UEdGraphNode* Node : FocusedEditorGraph->Nodes)
2915     Объявляет — UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<UPCGEditorGraphNodeBase>(Node);
2916     Объявляет — const UPCGNode* PCGNode = PCGEditorGraphNode ? PCGEditorGraphNode->GetPCGNode() : nullptr;
2917     Объявляет — UPCGSettingsInterface* PCGSettingsInterface = PCGNode ? PCGNode->GetSettingsInterface() : nullptr;
2918     Если (PCGSettingsInterface && PCGSettingsInterface != SelectedSettingsInterface && PCGSettingsInterface->IsTemporaryManualEditingEnabled())
2920       Вызывает PCGSettingsInterface->SetTemporaryManualEditingEnabled(false)
2921       Вызывает PCGEditorGraphNode->OnNodeChangedDelegate.ExecuteIfBound()
2925   Вызывает SelectedSettingsInterface->SetTemporaryManualEditingEnabled(true)
2926   Вызывает SelectedEditorGraphNode->OnNodeChangedDelegate.ExecuteIfBound()
2928   Вызывает NotifyModuleManualEditStateChanged()
2932 Если (UPCGComponent* PCGComponent = Cast<UPCGComponent>(GetPCGSourceBeingInspected()))
2936   Объявляет — AActor* Actor = PCGComponent->GetOwner();
2937   Если (Actor && GEditor && GUnrealEd && GEditor->CanSelectActor(Actor, /*bInSelected=*/true))
2939     Вызывает GEditor->SelectNone(/*bNoteSelectionChange=*/false, /*bDeselectBSPSurfs=*/true, /*WarnAboutManyActors=*/false)
2940     Вызывает GEditor->SelectActor(Actor, /*bInSelected=*/true, /*bNotify=*/true, /*bSelectEvenIfHidden=*/true)
2941     Вызывает GUnrealEd->Exec(Actor->GetWorld(), TEXT("CAMERA ALIGN ACTIVEVIEWPORTONLY"))
2942     Вызывает GEditor->SelectComponent(PCGComponent, /*bInSelected=*/true, /*bNotify=*/true, /*bSelectEvenIfHidden=*/true)
```

<a id="sym-584673"></a>

## FPCGEditor::CanToggleViewportEditing

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2947 · function

```
bool FPCGEditor::CanToggleViewportEditing() const
```

AST · строки 2947–2973

```
2949 Объявляет — const TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
2950 Если (!FocusedGraphWidget)
2952   Возвращает false
2955 Объявляет — const FGraphPanelSelectionSet& SelectedNodes = FocusedGraphWidget->GetSelectedNodes();
2956 Если (SelectedNodes.Num() != 1)
2958   Возвращает false
2961 Перебор — for (const UObject* NodeObject : SelectedNodes)
2963   Объявляет — const UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<UPCGEditorGraphNodeBase>(NodeObject);
2964   Объявляет — const UPCGNode* PCGNode = PCGEditorGraphNode ? PCGEditorGraphNode->GetPCGNode() : nullptr;
2965   Объявляет — const UPCGSettingsInterface* PCGSettingsInterface = PCGNode ? PCGNode->GetSettingsInterface() : nullptr;
2966   Если (PCGSettingsInterface && PCGSettingsInterface->CanBeDebugged())
2968     Возвращает true
2972 Возвращает false
```

<a id="sym-584674"></a>

## FPCGEditor::OnMarkForViewportEditing

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 2975 · function

```
void FPCGEditor::OnMarkForViewportEditing()
```

AST · строки 2975–3002

```
2977 Объявляет — const TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
2978 Если (!FocusedGraphWidget)
2980   Завершает вызов без значения
2983 Объявляет — UEdGraphNode* SelectedGraphNode = FocusedGraphWidget->GetSingleSelectedNode();
2984 Объявляет — UPCGEditorGraphNodeBase* SelectedEditorGraphNode = Cast<UPCGEditorGraphNodeBase>(SelectedGraphNode);
2985 Объявляет — const UPCGNode* SelectedPCGNode = SelectedEditorGraphNode ? SelectedEditorGraphNode->GetPCGNode() : nullptr;
2986 Объявляет — UPCGSettingsInterface* SelectedSettingsInterface = SelectedPCGNode ? SelectedPCGNode->GetSettingsInterface() : nullptr;
2988 Если (!SelectedSettingsInterface || !SelectedSettingsInterface->CanBeDebugged())
2990   Завершает вызов без значения
2994 Объявляет — FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorMarkForViewportEditingTransactionMessage", "PCG Editor: Mark for Viewport Editing"), nullptr);
2996 Вызывает SelectedSettingsInterface->Modify()
2997 Вызывает SelectedSettingsInterface->SetMarkedForManualEditing(!SelectedSettingsInterface->IsMarkedForManualEditing())
3000 Вызывает SelectedEditorGraphNode->OnNodeChangedDelegate.ExecuteIfBound()
3001 Вызывает NotifyModuleManualEditStateChanged()
```

<a id="sym-584675"></a>

## FPCGEditor::GetMarkForViewportEditingCheckState

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3004 · function

```
ECheckBoxState FPCGEditor::GetMarkForViewportEditingCheckState() const
```

AST · строки 3004–3022

```
3006 Объявляет — const TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
3007 Если (!FocusedGraphWidget)
3009   Возвращает ECheckBoxState::Unchecked
3012 Объявляет — const UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<UPCGEditorGraphNodeBase>(FocusedGraphWidget->GetSingleSelectedNode());
3013 Объявляет — const UPCGNode* PCGNode = PCGEditorGraphNode ? PCGEditorGraphNode->GetPCGNode() : nullptr;
3014 Объявляет — const UPCGSettingsInterface* PCGSettingsInterface = PCGNode ? PCGNode->GetSettingsInterface() : nullptr;
3016 Если (PCGSettingsInterface && PCGSettingsInterface->IsMarkedForManualEditing())
3018   Возвращает ECheckBoxState::Checked
3021 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-584676"></a>

## FPCGEditor::SelectAllNodes

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3024 · function

```
void FPCGEditor::SelectAllNodes()
```

AST · строки 3024–3030

```
3026 Если (TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget())
3028   Вызывает FocusedGraphWidget->SelectAllNodes()
```

<a id="sym-584677"></a>

## FPCGEditor::CanSelectAllNodes

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3032 · function

```
bool FPCGEditor::CanSelectAllNodes() const
```

AST · строки 3032–3035

```
3034 Возвращает !!GetFocusedGraphEditorWidget()
```

<a id="sym-584678"></a>

## FPCGEditor::DeleteSelectedNodes

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3037 · function

```
void FPCGEditor::DeleteSelectedNodes()
```

AST · строки 3037–3097

```
3039 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
3040 Если (!FocusedGraphWidget)
3042   Завершает вызов без значения
3045 Объявляет — UPCGGraph* PCGGraph = GetFocusedGraph();
3046 Вызывает check(PCGGraph && PCGGraph->GetEditorGraph())
3049 Вызывает PCGGraph->PrimeGraphCompilationCache()
3051 Объявляет — bool bChanged = false;
3054 Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorDeleteTransactionMessage", "PCG Editor: Delete"), nullptr);
3055 Вызывает PCGGraph->GetEditorGraph()->Modify()
3057 Объявляет — TArray<UPCGNode*> NodesToRemove;
3059 Перебор — for (UObject* Object : FocusedGraphWidget->GetSelectedNodes())
3061   Если (UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<UPCGEditorGraphNodeBase>(Object))
3063     Если (PCGEditorGraphNode->CanUserDeleteNode())
3065       Объявляет — UPCGNode* PCGNode = PCGEditorGraphNode->GetPCGNode();
3066       Вызывает check(PCGNode)
3068       Вызывает NodesToRemove.Add(PCGNode)
3070       Вызывает PCGEditorGraphNode->DestroyNode()
3071       Записывает в bChanged значение true
3074   Иначе
3074     Если (UEdGraphNode* GraphNode = Cast<UEdGraphNode>(Object))
3076       Если (GraphNode->CanUserDeleteNode())
3078         Вызывает GraphNode->DestroyNode()
3079         Записывает в bChanged значение true
3084 Если (bChanged)
3087   Вызывает PCGGraph->Modify()
3088   Вызывает PCGGraph->RemoveNodes(NodesToRemove)
3092 Если (bChanged)
3094   Вызывает FocusedGraphWidget->ClearSelectionSet()
3095   Вызывает FocusedGraphWidget->NotifyGraphChanged()
```

<a id="sym-584679"></a>

## FPCGEditor::CanDeleteSelectedNodes

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3099 · function

```
bool FPCGEditor::CanDeleteSelectedNodes() const
```

AST · строки 3099–3115

```
3101 Если (TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget())
3103   Перебор — for (UObject* Object : FocusedGraphWidget->GetSelectedNodes())
3105     Объявляет — UEdGraphNode* GraphNode = CastChecked<UEdGraphNode>(Object);
3107     Если (GraphNode->CanUserDeleteNode())
3109       Возвращает true
3114 Возвращает false
```

<a id="sym-584680"></a>

## FPCGEditor::CopySelectedNodes

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3117 · function

```
void FPCGEditor::CopySelectedNodes()
```

AST · строки 3117–3142

```
3119 Если (TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget())
3121   Объявляет — const FGraphPanelSelectionSet SelectedNodes = FocusedGraphWidget->GetSelectedNodes();
3124   Перебор — for (UObject* SelectedNode : SelectedNodes)
3126     Объявляет — UEdGraphNode* GraphNode = CastChecked<UEdGraphNode>(SelectedNode);
3127     Вызывает GraphNode->PrepareForCopying()
3130   Объявляет — FString ExportedText;
3131   Вызывает FEdGraphUtilities::ExportNodesToText(SelectedNodes, ExportedText)
3132   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
3134   Перебор — for (UObject* SelectedNode : SelectedNodes)
3136     Если (UPCGEditorGraphNodeBase* PCGGraphNode = Cast<UPCGEditorGraphNodeBase>(SelectedNode))
3138       Вызывает PCGGraphNode->PostCopy()
```

<a id="sym-584681"></a>

## FPCGEditor::CanCopySelectedNodes

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3144 · function

```
bool FPCGEditor::CanCopySelectedNodes() const
```

AST · строки 3144–3161

```
3146 Если (TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget())
3148   Перебор — for (UObject* Object : FocusedGraphWidget->GetSelectedNodes())
3150     Если (UEdGraphNode* GraphNode = CastChecked<UEdGraphNode>(Object))
3152       Если (GraphNode->CanDuplicateNode())
3154         Возвращает true
3160 Возвращает false
```

<a id="sym-584682"></a>

## FPCGEditor::CutSelectedNodes

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3163 · function

```
void FPCGEditor::CutSelectedNodes()
```

AST · строки 3163–3167

```
3165 Вызывает CopySelectedNodes()
3166 Вызывает DeleteSelectedNodes()
```

<a id="sym-584683"></a>

## FPCGEditor::CanCutSelectedNodes

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3169 · function

```
bool FPCGEditor::CanCutSelectedNodes() const
```

AST · строки 3169–3172

```
3171 Возвращает CanCopySelectedNodes() && CanDeleteSelectedNodes()
```

<a id="sym-584684"></a>

## FPCGEditor::PasteNodes

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3174 · function

```
void FPCGEditor::PasteNodes()
```

AST · строки 3174–3180

```
3176 Если (TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget())
3178   Вызывает PasteNodesHere(FocusedGraphWidget->GetPasteLocation2f())
```

<a id="sym-584685"></a>

## FPCGEditor::PasteNodesHere

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3182 · function

```
void FPCGEditor::PasteNodesHere(const FVector2D & Location)
```

AST · строки 3182–3281

```
3184 Объявляет — UPCGEditorGraph* FocusedEditorGraph = GetFocusedEditorGraph();
3185 Если (!FocusedEditorGraph)
3187   Завершает вызов без значения
3190 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
3191 Если (!FocusedGraphWidget)
3193   Завершает вызов без значения
3196 Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorPasteTransactionMessage", "PCG Editor: Paste"), nullptr);
3197 Вызывает FocusedEditorGraph->Modify()
3200 Вызывает FocusedGraphWidget->ClearSelectionSet()
3203 Объявляет — FString TextToImport;
3204 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
3207 Объявляет — TSet<UEdGraphNode*> PastedNodes;
3208 Вызывает FEdGraphUtilities::ImportNodesFromText(FocusedEditorGraph, TextToImport, /*out*/ PastedNodes)
3211 Объявляет — FVector2D AvgNodePosition(0.0f, 0.0f);
3214 Объявляет — int32 AvgCount = 0;
3216 Перебор — for (UEdGraphNode* PastedNode : PastedNodes)
3218   Если (PastedNode)
3220     Обновляет AvgNodePosition.X операцией += с PastedNode->NodePosX
3221     Обновляет AvgNodePosition.Y операцией += с PastedNode->NodePosY
3222     Операция — ++AvgCount
3226 Если (AvgCount > 0)
3228   Объявляет — float InvNumNodes = 1.0f / float(AvgCount);
3229   Обновляет AvgNodePosition.X операцией *= с InvNumNodes
3230   Обновляет AvgNodePosition.Y операцией *= с InvNumNodes
3233 Объявляет — TArray<UPCGNode*> NodesToPaste;
3235 Перебор — for (UEdGraphNode* PastedNode : PastedNodes)
3237   Вызывает FocusedGraphWidget->SetNodeSelection(PastedNode, true)
3239   Записывает в PastedNode->NodePosX значение (PastedNode->NodePosX - AvgNodePosition.X) + Location.X
3240   Записывает в PastedNode->NodePosY значение (PastedNode->NodePosY - AvgNodePosition.Y) + Location.Y
3242   Вызывает PastedNode->SnapToGrid(SNodePanel::GetSnapGridSize())
3244   Вызывает PastedNode->CreateNewGuid()
3246   Объявляет — UPCGEditorGraphNodeBase* PastedPCGGraphNode = Cast<UPCGEditorGraphNodeBase>(PastedNode);
3247   Если (UPCGNode* PastedPCGNode = PastedPCGGraphNode ? PastedPCGGraphNode->GetPCGNode() : nullptr)
3249     Вызывает NodesToPaste.Add(PastedPCGNode)
3254 Вызывает FocusedEditorGraph->GetPCGGraph()->Modify()
3255 Вызывает FocusedEditorGraph->GetPCGGraph()->AddNodes(NodesToPaste)
3257 Перебор — for (UEdGraphNode* PastedNode : PastedNodes)
3259   Объявляет — UPCGEditorGraphNodeBase* PastedPCGGraphNode = Cast<UPCGEditorGraphNodeBase>(PastedNode);
3260   Если (UPCGNode* PastedPCGNode = PastedPCGGraphNode ? PastedPCGGraphNode->GetPCGNode() : nullptr)
3262     Вызывает PastedPCGGraphNode->RebuildAfterPaste()
3266 Перебор — for (UEdGraphNode* PastedNode : PastedNodes)
3268   Объявляет — UPCGEditorGraphNodeBase* PastedPCGGraphNode = Cast<UPCGEditorGraphNodeBase>(PastedNode);
3269   Если (UPCGNode* PastedPCGNode = PastedPCGGraphNode ? PastedPCGGraphNode->GetPCGNode() : nullptr)
3271     Вызывает PastedPCGGraphNode->PostPaste()
3273     Если (UPCGSettings* Settings = PastedPCGNode->GetSettings())
3275       Вызывает Settings->PostPaste()
3280 Вызывает FocusedGraphWidget->NotifyGraphChanged()
```

<a id="sym-584686"></a>

## FPCGEditor::CanPasteNodes

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3283 · function

```
bool FPCGEditor::CanPasteNodes() const
```

AST · строки 3283–3289

```
3285 Объявляет — FString ClipboardContent;
3286 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
3288 Возвращает FEdGraphUtilities::CanImportNodesFromText(GetFocusedEditorGraph(), ClipboardContent)
```

<a id="sym-584687"></a>

## FPCGEditor::DuplicateNodes

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3291 · function

```
void FPCGEditor::DuplicateNodes()
```

AST · строки 3291–3295

```
3293 Вызывает CopySelectedNodes()
3294 Вызывает PasteNodes()
```

<a id="sym-584688"></a>

## FPCGEditor::CanDuplicateNodes

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3297 · function

```
bool FPCGEditor::CanDuplicateNodes() const
```

Возвращает результат CanCopySelectedNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3297–3300

```
3299 Возвращает CanCopySelectedNodes()
```

<a id="sym-584689"></a>

## FPCGEditor::OnAlignTop

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3302 · function

```
void FPCGEditor::OnAlignTop()
```

AST · строки 3302–3308

```
3304 Если (TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget())
3306   Вызывает FocusedGraphWidget->OnAlignTop()
```

<a id="sym-584690"></a>

## FPCGEditor::OnAlignMiddle

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3310 · function

```
void FPCGEditor::OnAlignMiddle()
```

AST · строки 3310–3316

```
3312 Если (TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget())
3314   Вызывает FocusedGraphWidget->OnAlignMiddle()
```

<a id="sym-584691"></a>

## FPCGEditor::OnAlignBottom

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3318 · function

```
void FPCGEditor::OnAlignBottom()
```

AST · строки 3318–3324

```
3320 Если (TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget())
3322   Вызывает FocusedGraphWidget->OnAlignBottom()
```

<a id="sym-584692"></a>

## FPCGEditor::OnAlignLeft

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3326 · function

```
void FPCGEditor::OnAlignLeft()
```

AST · строки 3326–3332

```
3328 Если (TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget())
3330   Вызывает FocusedGraphWidget->OnAlignLeft()
```

<a id="sym-584693"></a>

## FPCGEditor::OnAlignCenter

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3334 · function

```
void FPCGEditor::OnAlignCenter()
```

AST · строки 3334–3340

```
3336 Если (TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget())
3338   Вызывает FocusedGraphWidget->OnAlignCenter()
```

<a id="sym-584694"></a>

## FPCGEditor::OnAlignRight

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3342 · function

```
void FPCGEditor::OnAlignRight()
```

AST · строки 3342–3348

```
3344 Если (TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget())
3346   Вызывает FocusedGraphWidget->OnAlignRight()
```

<a id="sym-584695"></a>

## FPCGEditor::OnStraightenConnections

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3350 · function

```
void FPCGEditor::OnStraightenConnections()
```

AST · строки 3350–3356

```
3352 Если (TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget())
3354   Вызывает FocusedGraphWidget->OnStraightenConnections()
```

<a id="sym-584696"></a>

## FPCGEditor::OnDistributeNodesH

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3358 · function

```
void FPCGEditor::OnDistributeNodesH()
```

AST · строки 3358–3364

```
3360 Если (TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget())
3362   Вызывает FocusedGraphWidget->OnDistributeNodesH()
```

<a id="sym-584697"></a>

## FPCGEditor::OnDistributeNodesV

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3366 · function

```
void FPCGEditor::OnDistributeNodesV()
```

AST · строки 3366–3372

```
3368 Если (TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget())
3370   Вызывает FocusedGraphWidget->OnDistributeNodesV()
```

<a id="sym-584698"></a>

## FPCGEditor::OnCreateComment

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3374 · function

```
void FPCGEditor::OnCreateComment()
```

AST · строки 3374–3389

```
3376 Если (UPCGEditorGraph* FocusedEditorGraph = GetFocusedEditorGraph())
3378   Объявляет — FPCGEditorGraphSchemaAction_NewComment CommentAction;
3380   Объявляет — TSharedPtr<SGraphEditor> GraphEditorPtr = SGraphEditor::FindGraphEditorForGraph(FocusedEditorGraph);
3381   Объявляет — FVector2f Location = FVector2f::ZeroVector;
3382   Если (GraphEditorPtr)
3384     Записывает в Location значение GraphEditorPtr->GetPasteLocation2f()
3387   Вызывает CommentAction.PerformAction(FocusedEditorGraph, nullptr, Location)
```

<a id="sym-584699"></a>

## FPCGEditor::CreateGraphEditorCommands

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3391 · function

```
void FPCGEditor::CreateGraphEditorCommands()
```

AST · строки 3391–3466

```
3393 Если (GraphEditorCommands.IsValid())
3395   Завершает вызов без значения
3398 Записывает в GraphEditorCommands значение MakeShareable(new FUICommandList)
3401 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().SelectAll, FExecuteAction::CreateSP(this, &FPCGEditor::SelectAllNodes), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanSelectAllNodes))
3405 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &FPCGEditor::DeleteSelectedNodes), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanDeleteSelectedNodes))
3409 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &FPCGEditor::CopySelectedNodes), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanCopySelectedNodes))
3413 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &FPCGEditor::CutSelectedNodes), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanCutSelectedNodes))
3417 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &FPCGEditor::PasteNodes), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanPasteNodes))
3421 Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &FPCGEditor::DuplicateNodes), FCanExecuteAction::CreateSP(this, &FPCGEditor::CanDuplicateNodes))
3426 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesTop, FExecuteAction::CreateSP(this, &FPCGEditor::OnAlignTop) )
3430 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesMiddle, FExecuteAction::CreateSP(this, &FPCGEditor::OnAlignMiddle) )
3434 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesBottom, FExecuteAction::CreateSP(this, &FPCGEditor::OnAlignBottom) )
3438 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesLeft, FExecuteAction::CreateSP(this, &FPCGEditor::OnAlignLeft) )
3442 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesCenter, FExecuteAction::CreateSP(this, &FPCGEditor::OnAlignCenter) )
3446 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesRight, FExecuteAction::CreateSP(this, &FPCGEditor::OnAlignRight) )
3450 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().StraightenConnections, FExecuteAction::CreateSP(this, &FPCGEditor::OnStraightenConnections) )
3454 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().CreateComment, FExecuteAction::CreateSP(this, &FPCGEditor::OnCreateComment) )
3459 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().DistributeNodesHorizontally, FExecuteAction::CreateSP(this, &FPCGEditor::OnDistributeNodesH) )
3463 Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().DistributeNodesVertically, FExecuteAction::CreateSP(this, &FPCGEditor::OnDistributeNodesV) )
```

<a id="sym-584700"></a>

## FPCGEditor::GetFocusedGraphEditorWidget

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3468 · function

```
TSharedPtr<SGraphEditor> FPCGEditor::GetFocusedGraphEditorWidget() const
```

AST · строки 3468–3478

```
3470 Если (TSharedPtr<SGraphEditor> FocusedGraphEditorPtr = FocusedGraphEditor.Pin())
3472   Возвращает FocusedGraphEditorPtr
3474 Иначе
3476   Возвращает GraphEditorWidget
```

<a id="sym-584701"></a>

## FPCGEditor::CreateGraphEditorWidget

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3480 · function

```
TSharedRef<SGraphEditor> FPCGEditor::CreateGraphEditorWidget(TSharedPtr<FTabInfo> InTabInfo,UPCGEditorGraph * InGraph)
```

AST · строки 3480–3517

```
3482 Если (!InGraph)
3484   Записывает в InGraph значение GetMainEditorGraph()
3487 Объявляет — TSharedPtr<SWidget> TitleBarWidget = SNew(SPCGGraphEditorTitleBar) .Graph(InGraph) .Editor(SharedThis(this)) .HistoryNavigationWidget(InTabInfo->CreateHistoryNavigationWidget());
3492 Объявляет — SGraphEditor::FGraphEditorEvents InEvents;
3493 Записывает в InEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &FPCGEditor::OnSelectedNodesChanged)
3494 Записывает в InEvents.OnVerifyTextCommit значение FOnNodeVerifyTextCommit::CreateSP(this, &FPCGEditor::OnValidateNodeTitle)
3495 Записывает в InEvents.OnTextCommitted значение FOnNodeTextCommitted::CreateSP(this, &FPCGEditor::OnNodeTitleCommitted)
3496 Записывает в InEvents.OnNodeDoubleClicked значение FSingleNodeEvent::CreateSP(this, &FPCGEditor::OnNodeDoubleClicked)
3497 Записывает в InEvents.OnSpawnNodeByShortcutAtLocation значение SGraphEditor::FOnSpawnNodeByShortcutAtLocation::CreateSP(this, &FPCGEditor::OnSpawnNodeByShortcut, InGraph)
3498 Записывает в InEvents.OnCreateActionMenuAtLocation значение SGraphEditor::FOnCreateActionMenuAtLocation::CreateSP(this, &FPCGEditor::OnCreateActionMenu)
3500 Объявляет — TSharedRef<SGraphEditor> GraphWidget = SNew(SGraphEditor) .AdditionalCommands(GraphEditorCommands) .IsEditable(true) .Appearance(GetAppearanceInfo()) .GraphToEdit(InGraph) .GraphEvents(InEvents) .ShowGraphStateOverlay(false) .TitleBar(TitleBarWidget) .OnNavigateHistoryBack(FSimpleDelegate::CreateSP(this, &FPCGEditor::NavigateTab, FDocumentTracker::EOpenDocumentCause::NavigateBackwards)) .OnNavigateHistoryForward(FSimpleDelegate::CreateSP(this, &FPCGEditor::NavigateTab, FDocumentTracker::EOpenDocumentCause::NavigateForwards));
3511 Если (InGraph == GetMainEditorGraph())
3513   Записывает в GraphEditorWidget значение GraphWidget
3516 Возвращает GraphWidget
```

<a id="sym-584702"></a>

## FPCGEditor::NotifyModuleManualEditStateChanged

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3519 · function

```
void FPCGEditor::NotifyModuleManualEditStateChanged()
```

AST · строки 3519–3522

```
3521 Вызывает FModuleManager::GetModuleChecked<FPCGEditorModule>("PCGEditor").UpdateManualEditPanelVisibility()
```

<a id="sym-584703"></a>

## FPCGEditor::OnClose

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3524 · function

```
void FPCGEditor::OnClose()
```

AST · строки 3524–3579

```
3526 Вызывает FWorkflowCentricApplication::OnClose()
3529 Вызывает NotifyModuleManualEditStateChanged()
3531 Если (FLevelEditorModule* LevelEditor = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor")))
3533   Вызывает LevelEditor->OnMapChanged().RemoveAll(this)
3536 Вызывает FEditorDelegates::PostPIEStarted.RemoveAll(this)
3537 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
3539 Вызывает FAssetEditorToolkit::OnClose()
3541 Вызывает InspectionDataManager.Cleanup()
3543 Если (MainGraph)
3545   Вызывает MainGraph->OnGraphChangedDelegate.RemoveAll(this)
3546   Вызывает MainGraph->OnNodeSourceCompiledDelegate.RemoveAll(this)
3548   Если (MainGraph->IsInspecting())
3550     Вызывает MainGraph->DisableInspection()
3553   Если (MainGraph->NotificationsForEditorArePausedByUser())
3555     Вызывает MainGraph->ToggleUserPausedNotificationsForEditor()
3559 Если (UPCGEngineSubsystem* EngineSubsystem = UPCGEngineSubsystem::Get())
3561   Вызывает EngineSubsystem->GetOnPCGSourceGenerationDone().RemoveAll(this)
3564 Если (GEditor)
3566   Вызывает UnregisterDelegatesForWorld(GEditor->GetEditorWorldContext().World())
3567   Вызывает UnregisterDelegatesForWorld(GEditor->PlayWorld.Get())
3571 Вызывает ReleaseDefaultExecutionSource()
3573 Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
3575   Вызывает PCGEditorModule->OnPermissionModeChanged().RemoveAll(this)
3578 Вызывает FPCGModule::GetGraphExecutionRegistry().OnGraphExecutionSourcesChanged().RemoveAll(this)
```

<a id="sym-584704"></a>

## FPCGEditor::InitToolMenuContext

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3581 · function

```
void FPCGEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 3581–3588

```
3583 Вызывает FAssetEditorToolkit::InitToolMenuContext(MenuContext)
3585 Объявляет — UPCGEditorMenuContext* Context = NewObject<UPCGEditorMenuContext>();
3586 Записывает в Context->PCGEditor значение SharedThis(this)
3587 Вызывает MenuContext.AddObject(Context)
```

<a id="sym-584705"></a>

## FPCGEditor::SaveEditedObjectState

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3590 · function

```
void FPCGEditor::SaveEditedObjectState()
```

AST · строки 3590–3601

```
3592 Объявляет — UPCGGraph* Graph = GetMainGraph();
3593 Если (!Graph)
3595   Завершает вызов без значения
3598 Вызывает Graph->LastEditedDocuments.Empty()
3600 Вызывает DocumentManager->SaveAllState()
```

<a id="sym-584706"></a>

## FPCGEditor::RestoreEditedObjectState

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3603 · function

```
void FPCGEditor::RestoreEditedObjectState()
```

AST · строки 3603–3648

```
3605 Объявляет — UPCGGraph* Graph = GetMainGraph();
3606 Если (!Graph)
3608   Завершает вызов без значения
3611 Объявляет — auto RestoreDocument = [this](UPCGGraph* InGraph, const FPCGGraphDocumentInfo* Info) { TSharedPtr<SDockTab> TabWithGraph = OpenDocument(InGraph, FDocumentTracker::EOpenDocumentCause::RestorePreviousDocument); if (TabWithGraph) { TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(TabWithGraph->GetContent()); if (Info) { GraphEditor->SetViewLocation(Info->SavedViewOffset, Info->SavedZoomAmount); } } };
3626 Объявляет — const FPCGGraphDocumentInfo* MainGraphInfo = Graph->LastEditedDocuments.FindByPredicate([Graph](const FPCGGraphDocumentInfo& Info) { return (Info.EditedObjectPath == Graph); });
3632 Вызывает RestoreDocument(Graph, MainGraphInfo)
3635 Перебор — for (const FPCGGraphDocumentInfo& Info : Graph->LastEditedDocuments)
3637   Если (UPCGGraph* EditedGraph = Cast<UPCGGraph>(Info.EditedObjectPath.ResolveObject()))
3639     Если (EditedGraph != Graph)
3641       Вызывает RestoreDocument(EditedGraph, &Info)
3647 Вызывает OpenDocument(Graph, FDocumentTracker::EOpenDocumentCause::RestorePreviousDocument)
```

<a id="sym-584707"></a>

## FPCGEditor::RestoreEditedObjectState::__anonbea4e86b0f02

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3612 · function

```
FPCGEditor::RestoreEditedObjectState::__anonbea4e86b0f02(UPCGGraph* InGraph, const FPCGGraphDocumentInfo* Info)
```

Лямбда AST · строки 3612–3623

```
3611 Захват лямбды — [this]
3613 Объявляет — TSharedPtr<SDockTab> TabWithGraph = OpenDocument(InGraph, FDocumentTracker::EOpenDocumentCause::RestorePreviousDocument);
3614 Если (TabWithGraph)
3616   Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(TabWithGraph->GetContent());
3618   Если (Info)
3620     Вызывает GraphEditor->SetViewLocation(Info->SavedViewOffset, Info->SavedZoomAmount)
```

<a id="sym-584708"></a>

## FPCGEditor::RestoreEditedObjectState::__anonbea4e86b1002

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3627 · function

```
FPCGEditor::RestoreEditedObjectState::__anonbea4e86b1002(const FPCGGraphDocumentInfo& Info)
```

Лямбда AST · строки 3627–3629

```
3626 Захват лямбды — [Graph]
3628 Возвращает (Info.EditedObjectPath == Graph)
```

<a id="sym-584709"></a>

## FPCGEditor::CreatePaletteTabFactory

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3650 · function

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreatePaletteTabFactory()
```

AST · строки 3650–3655

```
3652 Объявляет — FPCGGenericTabFactoryParams Params(PCGEditorTabs::PaletteID, SharedThis<FPCGEditor>(this), [this]() { return GetOrCreatePaletteWidget(); });
3653 Записывает в Params.Label значение LOCTEXT("PaletteLabel", "Palette")
3654 Возвращает MakeShared<FPCGGenericTabFactory>(Params)
```

<a id="sym-584710"></a>

## FPCGEditor::CreatePaletteTabFactory::__anonbea4e86b1102

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3652 · function

```
FPCGEditor::CreatePaletteTabFactory::__anonbea4e86b1102()
```

Лямбда AST · строки 3652–3652

```
3652 Захват лямбды — [this]
3652 Возвращает GetOrCreatePaletteWidget()
```

<a id="sym-584711"></a>

## FPCGEditor::GetOrCreatePaletteWidget

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3657 · function

```
TSharedRef<SPCGEditorGraphNodePalette> FPCGEditor::GetOrCreatePaletteWidget()
```

AST · строки 3657–3665

```
3659 Если (!PaletteWidget.IsValid())
3661   Записывает в PaletteWidget значение SNew(SPCGEditorGraphNodePalette, SharedThis(this))
3664 Возвращает PaletteWidget.ToSharedRef()
```

<a id="sym-584712"></a>

## FPCGEditor::CreateDebugObjectTreeTabFactory

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3667 · function

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateDebugObjectTreeTabFactory()
```

AST · строки 3667–3672

```
3669 Объявляет — FPCGGenericTabFactoryParams Params(PCGEditorTabs::DebugObjectID, SharedThis<FPCGEditor>(this), [this]() { return GetOrCreateDebugObjectTreeWidget(); });
3670 Записывает в Params.Label значение LOCTEXT("DebugLabel", "Debug Object")
3671 Возвращает MakeShared<FPCGGenericTabFactory>(Params)
```

<a id="sym-584713"></a>

## FPCGEditor::CreateDebugObjectTreeTabFactory::__anonbea4e86b1202

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3669 · function

```
FPCGEditor::CreateDebugObjectTreeTabFactory::__anonbea4e86b1202()
```

Лямбда AST · строки 3669–3669

```
3669 Захват лямбды — [this]
3669 Возвращает GetOrCreateDebugObjectTreeWidget()
```

<a id="sym-584714"></a>

## FPCGEditor::GetOrCreateDebugObjectTreeWidget

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3674 · function

```
TSharedRef<SPCGEditorGraphDebugObjectTree> FPCGEditor::GetOrCreateDebugObjectTreeWidget()
```

AST · строки 3674–3682

```
3676 Если (!DebugObjectTreeWidget.IsValid())
3678   Записывает в DebugObjectTreeWidget значение SNew(SPCGEditorGraphDebugObjectTree, SharedThis(this))
3681 Возвращает DebugObjectTreeWidget.ToSharedRef()
```

<a id="sym-584715"></a>

## FPCGEditor::CreateFindTabFactory

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3684 · function

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateFindTabFactory()
```

AST · строки 3684–3689

```
3686 Объявляет — FPCGGenericTabFactoryParams Params(PCGEditorTabs::FindID, SharedThis<FPCGEditor>(this), [this]() { return GetOrCreateFindWidget(); });
3687 Записывает в Params.Label значение LOCTEXT("FindLabel", "Find")
3688 Возвращает MakeShared<FPCGGenericTabFactory>(Params)
```

<a id="sym-584716"></a>

## FPCGEditor::CreateFindTabFactory::__anonbea4e86b1302

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3686 · function

```
FPCGEditor::CreateFindTabFactory::__anonbea4e86b1302()
```

Лямбда AST · строки 3686–3686

```
3686 Захват лямбды — [this]
3686 Возвращает GetOrCreateFindWidget()
```

<a id="sym-584717"></a>

## FPCGEditor::GetOrCreateFindWidget

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3691 · function

```
TSharedRef<SPCGEditorGraphFind> FPCGEditor::GetOrCreateFindWidget()
```

AST · строки 3691–3699

```
3693 Если (!FindWidget.IsValid())
3695   Записывает в FindWidget значение SNew(SPCGEditorGraphFind, SharedThis(this))
3698 Возвращает FindWidget.ToSharedRef()
```

<a id="sym-584718"></a>

## FPCGEditor::CreateAttributesTabFactory

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3701 · function

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateAttributesTabFactory(int32 Index,TSharedRef<FWorkspaceItem> Group)
```

AST · строки 3701–3719

```
3703 Вызывает check(Index >= 0 && Index < PCGEditorTabs::NumAttributeTabs)
3705 Объявляет — FPCGGenericTabFactoryParams Params(PCGEditorTabs::AttributesID[Index], SharedThis<FPCGEditor>(this), [this, Index]() { return GetOrCreateAttributesWidget(Index); });
3707 Объявляет — static FText AttributeText[4] = { LOCTEXT("AttributeLabel1", "Attributes"), LOCTEXT("AttributeLabel2", "Attributes 2"), LOCTEXT("AttributeLabel3", "Attributes 3"), LOCTEXT("AttributeLabel4", "Attributes 4") };
3715 Записывает в Params.Label значение AttributeText[Index]
3716 Записывает в Params.Group значение Group
3717 Записывает в Params.OnTabClosed значение FPCGGenericTabClosed::CreateSP(this, &FPCGEditor::OnAttributeListViewTabClosed, Index)
3718 Возвращает MakeShared<FPCGGenericTabFactory>(Params)
```

<a id="sym-584719"></a>

## FPCGEditor::CreateAttributesTabFactory::__anonbea4e86b1402

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3705 · function

```
FPCGEditor::CreateAttributesTabFactory::__anonbea4e86b1402()
```

Лямбда AST · строки 3705–3705

```
3705 Захват лямбды — [this, Index]
3705 Возвращает GetOrCreateAttributesWidget(Index)
```

<a id="sym-584720"></a>

## FPCGEditor::GetOrCreateAttributesWidget

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3721 · function

```
TSharedRef<SPCGEditorGraphAttributeListView> FPCGEditor::GetOrCreateAttributesWidget(int32 Index)
```

AST · строки 3721–3735

```
3723 Вызывает check(Index >= 0 && Index < PCGEditorTabs::NumAttributeTabs)
3725 Операция — static_assert(FPCGEditorInspectionDataManager::NumberOfEntries == PCGEditorTabs::NumAttributeTabs, "FPCGEditorInspectionDataManager::NumberOfEntries == PCGEditorTabs::NumAttributeTabs");
3727 Если (!AttributesWidgets[Index].IsValid())
3729   Записывает в AttributesWidgets[Index] значение SNew(SPCGEditorGraphAttributeListView, SharedThis(this)) .WidgetEntryNumber(Index)
3731   Вызывает AttributesWidgets[Index]->SetViewportWidget(GetOrCreateViewportWidget(Index), PCGEditorTabs::ViewportID[Index])
3734 Возвращает AttributesWidgets[Index].ToSharedRef()
```

<a id="sym-584721"></a>

## FPCGEditor::CreateDeterminismTabFactory

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3737 · function

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateDeterminismTabFactory()
```

AST · строки 3737–3742

```
3739 Объявляет — FPCGGenericTabFactoryParams Params(PCGEditorTabs::DeterminismID, SharedThis<FPCGEditor>(this), [this]() { return GetOrCreateDeterminismWidget(); });
3740 Записывает в Params.Label значение LOCTEXT("DeterminismLabel", "Determinism")
3741 Возвращает MakeShared<FPCGGenericTabFactory>(Params)
```

<a id="sym-584722"></a>

## FPCGEditor::CreateDeterminismTabFactory::__anonbea4e86b1502

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3739 · function

```
FPCGEditor::CreateDeterminismTabFactory::__anonbea4e86b1502()
```

Лямбда AST · строки 3739–3739

```
3739 Захват лямбды — [this]
3739 Возвращает GetOrCreateDeterminismWidget()
```

<a id="sym-584723"></a>

## FPCGEditor::GetOrCreateDeterminismWidget

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3744 · function

```
TSharedRef<SPCGEditorGraphDeterminismListView> FPCGEditor::GetOrCreateDeterminismWidget()
```

AST · строки 3744–3752

```
3746 Если (!DeterminismWidget.IsValid())
3748   Записывает в DeterminismWidget значение SNew(SPCGEditorGraphDeterminismListView, SharedThis(this))
3751 Возвращает DeterminismWidget.ToSharedRef()
```

<a id="sym-584724"></a>

## FPCGEditor::CreateProfilingTabFactory

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3754 · function

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateProfilingTabFactory()
```

AST · строки 3754–3759

```
3756 Объявляет — FPCGGenericTabFactoryParams Params(PCGEditorTabs::ProfilingID, SharedThis<FPCGEditor>(this), [this]() { return GetOrCreateProfilingWidget(); });
3757 Записывает в Params.Label значение LOCTEXT("ProfilingLabel", "Profiling")
3758 Возвращает MakeShared<FPCGGenericTabFactory>(Params)
```

<a id="sym-584725"></a>

## FPCGEditor::CreateProfilingTabFactory::__anonbea4e86b1602

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3756 · function

```
FPCGEditor::CreateProfilingTabFactory::__anonbea4e86b1602()
```

Лямбда AST · строки 3756–3756

```
3756 Захват лямбды — [this]
3756 Возвращает GetOrCreateProfilingWidget()
```

<a id="sym-584726"></a>

## FPCGEditor::GetOrCreateProfilingWidget

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3761 · function

```
TSharedRef<SPCGEditorGraphProfilingView> FPCGEditor::GetOrCreateProfilingWidget()
```

AST · строки 3761–3769

```
3763 Если (!ProfilingWidget.IsValid())
3765   Записывает в ProfilingWidget значение SNew(SPCGEditorGraphProfilingView, SharedThis(this))
3768 Возвращает ProfilingWidget.ToSharedRef()
```

<a id="sym-584727"></a>

## FPCGEditor::CreateLogTabFactory

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3771 · function

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateLogTabFactory()
```

AST · строки 3771–3776

```
3773 Объявляет — FPCGGenericTabFactoryParams Params(PCGEditorTabs::LogID, SharedThis<FPCGEditor>(this), [this]() { return GetOrCreateLogWidget(); });
3774 Записывает в Params.Label значение LOCTEXT("FindLog", "Log")
3775 Возвращает MakeShared<FPCGGenericTabFactory>(Params)
```

<a id="sym-584728"></a>

## FPCGEditor::CreateLogTabFactory::__anonbea4e86b1702

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3773 · function

```
FPCGEditor::CreateLogTabFactory::__anonbea4e86b1702()
```

Лямбда AST · строки 3773–3773

```
3773 Захват лямбды — [this]
3773 Возвращает GetOrCreateLogWidget()
```

<a id="sym-584729"></a>

## FPCGEditor::GetOrCreateLogWidget

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3778 · function

```
TSharedRef<SPCGEditorGraphLogView> FPCGEditor::GetOrCreateLogWidget()
```

AST · строки 3778–3786

```
3780 Если (!LogWidget.IsValid())
3782   Записывает в LogWidget значение SNew(SPCGEditorGraphLogView, SharedThis(this))
3785 Возвращает LogWidget.ToSharedRef()
```

<a id="sym-584730"></a>

## FPCGEditor::CreateCodeEditorTabFactory

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3788 · function

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateCodeEditorTabFactory()
```

AST · строки 3788–3793

```
3790 Объявляет — FPCGGenericTabFactoryParams Params(PCGEditorTabs::CodeEditorID, SharedThis<FPCGEditor>(this), [this]() { return GetOrCreateCodeEditorWidget(); });
3791 Записывает в Params.Label значение LOCTEXT("CodeEditorLabel", "Code Editor")
3792 Возвращает MakeShared<FPCGGenericTabFactory>(Params)
```

<a id="sym-584731"></a>

## FPCGEditor::CreateCodeEditorTabFactory::__anonbea4e86b1802

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3790 · function

```
FPCGEditor::CreateCodeEditorTabFactory::__anonbea4e86b1802()
```

Лямбда AST · строки 3790–3790

```
3790 Захват лямбды — [this]
3790 Возвращает GetOrCreateCodeEditorWidget()
```

<a id="sym-584732"></a>

## FPCGEditor::CreateNodeSourceTabFactory

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3796 · function

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateNodeSourceTabFactory()
```

Возвращает результат CreateCodeEditorTabFactory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3796–3799

```
3798 Возвращает CreateCodeEditorTabFactory()
```

<a id="sym-584733"></a>

## FPCGEditor::GetOrCreateCodeEditorWidget

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3801 · function

```
TSharedRef<SPCGCodeEditor> FPCGEditor::GetOrCreateCodeEditorWidget()
```

AST · строки 3801–3809

```
3803 Если (!CodeEditorWidget.IsValid())
3805   Записывает в CodeEditorWidget значение SNew(SPCGCodeEditor)
3808 Возвращает CodeEditorWidget.ToSharedRef()
```

<a id="sym-584734"></a>

## FPCGEditor::CreateGraphParamsTabFactory

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3811 · function

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateGraphParamsTabFactory()
```

AST · строки 3811–3816

```
3813 Объявляет — FPCGGenericTabFactoryParams Params(PCGEditorTabs::UserParamsID, SharedThis<FPCGEditor>(this), [this]() { return GetOrCreateGraphParamsWidget(); });
3814 Записывает в Params.Label значение LOCTEXT("UserParamsLabel", "Graph Parameters")
3815 Возвращает MakeShared<FPCGGenericTabFactory>(Params)
```

<a id="sym-584735"></a>

## FPCGEditor::CreateGraphParamsTabFactory::__anonbea4e86b1902

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3813 · function

```
FPCGEditor::CreateGraphParamsTabFactory::__anonbea4e86b1902()
```

Лямбда AST · строки 3813–3813

```
3813 Захват лямбды — [this]
3813 Возвращает GetOrCreateGraphParamsWidget()
```

<a id="sym-584736"></a>

## FPCGEditor::GetOrCreateGraphParamsWidget

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3818 · function

```
TSharedRef<SPCGEditorGraphUserParametersView> FPCGEditor::GetOrCreateGraphParamsWidget()
```

AST · строки 3818–3826

```
3820 Если (!UserParamsWidget.IsValid())
3822   Записывает в UserParamsWidget значение SNew(SPCGEditorGraphUserParametersView, SharedThis(this))
3825 Возвращает UserParamsWidget.ToSharedRef()
```

<a id="sym-584737"></a>

## FPCGEditor::CreatePropertyDetailsTabFactory

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3828 · function

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreatePropertyDetailsTabFactory(int32 Index,TSharedRef<FWorkspaceItem> Group)
```

AST · строки 3828–3846

```
3830 Вызывает check(Index >= 0 && Index < PCGEditorTabs::NumPropertyDetailTabs)
3832 Объявляет — FPCGGenericTabFactoryParams Params(PCGEditorTabs::PropertyDetailsID[Index], SharedThis<FPCGEditor>(this), [this, Index]() { return GetOrCreatePropertyDetailsWidget(Index); });
3834 Объявляет — static FText PropertyDetailText[4] = { LOCTEXT("PropertyDetailsLabel1", "Details"), LOCTEXT("PropertyDetailsLabel2", "Details 2"), LOCTEXT("PropertyDetailsLabel3", "Details 3"), LOCTEXT("PropertyDetailsLabel4", "Details 4") };
3842 Записывает в Params.Label значение PropertyDetailText[Index]
3843 Записывает в Params.Group значение Group
3844 Записывает в Params.OnTabClosed значение FPCGGenericTabClosed::CreateSP(this, &FPCGEditor::OnDetailsViewTabClosed, Index)
3845 Возвращает MakeShared<FPCGGenericTabFactory>(Params)
```

<a id="sym-584738"></a>

## FPCGEditor::CreatePropertyDetailsTabFactory::__anonbea4e86b1a02

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3832 · function

```
FPCGEditor::CreatePropertyDetailsTabFactory::__anonbea4e86b1a02()
```

Лямбда AST · строки 3832–3832

```
3832 Захват лямбды — [this, Index]
3832 Возвращает GetOrCreatePropertyDetailsWidget(Index)
```

<a id="sym-584739"></a>

## FPCGEditor::GetOrCreatePropertyDetailsWidget

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3848 · function

```
TSharedRef<SPCGEditorGraphDetailsView> FPCGEditor::GetOrCreatePropertyDetailsWidget(int32 Index)
```

AST · строки 3848–3860

```
3850 Вызывает check(Index >= 0 && Index < PCGEditorTabs::NumPropertyDetailTabs)
3852 Если (!PropertyDetailsWidgets[Index].IsValid())
3854   Записывает в PropertyDetailsWidgets[Index] значение SNew(SPCGEditorGraphDetailsView)
3855   Вызывает PropertyDetailsWidgets[Index]->SetEditor(SharedThis(this))
3856   Вызывает PropertyDetailsWidgets[Index]->SetObject(GetFocusedGraph())
3859 Возвращает PropertyDetailsWidgets[Index].ToSharedRef()
```

<a id="sym-584740"></a>

## FPCGEditor::CreateViewportTabFactory

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3862 · function

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateViewportTabFactory(int32 Index,TSharedRef<FWorkspaceItem> Group)
```

AST · строки 3862–3885

```
3864 Вызывает check(Index >= 0 && Index < PCGEditorTabs::NumViewportTabs)
3866 Объявляет — FPCGGenericTabFactoryParams Params(PCGEditorTabs::ViewportID[Index], SharedThis<FPCGEditor>(this), [this, Index]() { // Attribute Widget is tied to Viewport Widget so create it to (to make sure Viewport gets refreshed properly through Attribute Widget) GetOrCreateAttributesWidget(Index); return GetOrCreateViewportWidget(Index); });
3873 Объявляет — static FText ViewportText[4] = { LOCTEXT("ViewportLabel1", "Viewport"), LOCTEXT("ViewportLabel2", "Viewport 2"), LOCTEXT("ViewportLabel3", "Viewport 3"), LOCTEXT("ViewportLabel4", "Viewport 4") };
3881 Записывает в Params.Label значение ViewportText[Index]
3882 Записывает в Params.Group значение Group
3883 Записывает в Params.OnTabClosed значение FPCGGenericTabClosed::CreateSP(this, &FPCGEditor::OnViewportViewTabClosed, Index)
3884 Возвращает MakeShared<FPCGGenericTabFactory>(Params)
```

<a id="sym-584741"></a>

## FPCGEditor::CreateViewportTabFactory::__anonbea4e86b1b02

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3867 · function

```
FPCGEditor::CreateViewportTabFactory::__anonbea4e86b1b02()
```

Лямбда AST · строки 3867–3871

```
3866 Захват лямбды — [this, Index]
3869 Вызывает GetOrCreateAttributesWidget(Index)
3870 Возвращает GetOrCreateViewportWidget(Index)
```

<a id="sym-584742"></a>

## FPCGEditor::GetViewportWidget

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3887 · function

```
TSharedPtr<SPCGEditorViewport> FPCGEditor::GetViewportWidget(int32 Index) const
```

AST · строки 3887–3891

```
3889 Вызывает check(Index >= 0 && Index < PCGEditorTabs::NumViewportTabs)
3890 Возвращает ViewportWidgets[Index]
```

<a id="sym-584743"></a>

## FPCGEditor::AutoLayoutFullGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3893 · function

```
bool FPCGEditor::AutoLayoutFullGraph()
```

AST · строки 3893–4109

```
3895 Объявляет — FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorAutoLayout", "PCG Editor: Auto Layout"), nullptr);
3897 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphWidget = GetFocusedGraphEditorWidget();
3898 Вызывает check(FocusedGraphWidget.IsValid())
3900 Объявляет — UPCGNode* InputNode = MainGraph->InputNode;
3901 Вызывает check(InputNode)
3902 Объявляет — UPCGNode* OutputNode = MainGraph->OutputNode;
3903 Вызывает check(OutputNode)
3906 Объявляет — TArray<UPCGNode*> NodesToLayout;
3907 Перебор — for (UObject* Object : FocusedGraphWidget->GetSelectedNodes())
3909   Если (UPCGEditorGraphNode * EditorNode = Cast<UPCGEditorGraphNode>(Object))
3911     Если (EditorNode->GetPCGNode())
3913       Вызывает NodesToLayout.Add(EditorNode->GetPCGNode())
3918 Объявляет — bool bInputShouldBeLayout = false;
3919 Объявляет — bool bOutputShouldBeLayout = false;
3920 Если (NodesToLayout.IsEmpty())
3922   Записывает в NodesToLayout значение MainGraph->GetNodes()
3923   Вызывает NodesToLayout.Add(InputNode)
3924   Вызывает NodesToLayout.Add(OutputNode)
3925   Записывает в bInputShouldBeLayout значение true
3926   Записывает в bOutputShouldBeLayout значение true
3928 Иначе
3930   Записывает в bInputShouldBeLayout значение NodesToLayout.Contains(InputNode)
3931   Записывает в bOutputShouldBeLayout значение NodesToLayout.Contains(OutputNode)
3935 Объявляет — TMap<UPCGNode*, TSet<UPCGNode*>> PredecessorNodes;
3936 Перебор — for (UPCGNode* Node : NodesToLayout)
3938   Объявляет — TSet<UPCGNode*>& CurPred = PredecessorNodes.Add(Node);
3939   Перебор — for (UPCGPin* Pin : Node->GetInputPins())
3941     Перебор — for (UPCGEdge* Edge : Pin->Edges)
3943       Если (Edge && Edge->InputPin && Edge->InputPin->Node)
3945         Вызывает CurPred.Add(Edge->InputPin->Node)
3951 Объявляет — auto GetNodePredecessor = [&PredecessorNodes](const UPCGNode* Node) -> TSet<UPCGNode*> { return PredecessorNodes[Node]; };
3957 Объявляет — FIntVector2 BasePosition{NodesToLayout[0]->PositionX, NodesToLayout[0]->PositionY};
3958 Перебор — for (const UPCGNode* Node : NodesToLayout)
3960   Объявляет — FIntVector2 CurPosition{Node->PositionX, Node->PositionY};
3961   Записывает в BasePosition.X значение FMath::Min(BasePosition.X, CurPosition.X)
3962   Записывает в BasePosition.Y значение FMath::Min(BasePosition.Y, CurPosition.Y)
3965 Объявляет — bool bNodeMovementOccurred = false;
3966 Объявляет — auto SetNodePosition = [&bNodeMovementOccurred, this](UPCGNode* Node, int32 NewPositionX, int32 NewPositionY) { int32 CurPositionX = 0; int32 CurPositionY = 0; Node->GetNodePosition(CurPositionX, CurPositionY); if (CurPositionX != NewPositionX || CurPositionY != NewPositionY) { bNodeMovementOccurred = true; Node->Modify(); Node->SetNodePosition(NewPositionX, NewPositionY); if (UPCGEditorGraphNodeBase* EditorNode = GetEditorNode(Node)) { EditorNode->Modify(); EditorNode->SetNodePosX(NewPositionX); EditorNode->SetNodePosY(NewPositionY); } } };
3986 Объявляет — auto IsLonely = [](const UPCGNode* Node) -> bool { return !Node->GetFirstConnectedInputPin() && !Node->GetFirstConnectedOutputPin(); };
3991 Объявляет — TArray<UPCGNode*> LonelyNodes;
3992 Объявляет — TArray<UPCGNode*> SortedAttachedNodes;
3993 Перебор — for (UPCGNode* Node : NodesToLayout)
3995   Если (Node != InputNode && Node != OutputNode)
3997     Если (IsLonely(Node))
3999       Вызывает LonelyNodes.Add(Node)
4001     Иначе
4003       Вызывает SortedAttachedNodes.Add(Node)
4008 Объявляет — const bool bInputIsLonely = IsLonely(InputNode);
4009 Объявляет — const bool bOutputIsLonely = IsLonely(OutputNode);
4011 Если (!bInputIsLonely && NodesToLayout.Contains(InputNode))
4013   Вызывает SortedAttachedNodes.Add(InputNode)
4016 Если (!bOutputIsLonely && NodesToLayout.Contains(OutputNode))
4018   Вызывает SortedAttachedNodes.Add(OutputNode)
4022 Если (bInputIsLonely && bInputShouldBeLayout)
4024   Обновляет BasePosition.X операцией += с (FPCGEditor_private::DefaultFixedNodeWidth + FPCGEditor_private::NodeLayoutHorizontalGap)
4027 Вызывает Algo::TopologicalSort(SortedAttachedNodes, GetNodePredecessor)
4030 Объявляет — int MaxLayerIndex = 0;
4031 Объявляет — TMap<UPCGNode*, int> NodeToLayerIndex;
4032 Перебор — for (UPCGNode* Node : SortedAttachedNodes)
4034   Вызывает NodeToLayerIndex.Add(Node, 0)
4037 Перебор — for (UPCGNode* Node : SortedAttachedNodes)
4039   Объявляет — int MaxLayerOfPred = 0;
4040   Перебор — for (UPCGNode* PredNode: GetNodePredecessor(Node))
4042     Если (NodesToLayout.Contains(PredNode))
4044       Записывает в MaxLayerOfPred значение FMath::Max(MaxLayerOfPred, NodeToLayerIndex[PredNode] + 1)
4047   Записывает в NodeToLayerIndex[Node] значение MaxLayerOfPred
4048   Записывает в MaxLayerIndex значение FMath::Max(MaxLayerIndex, MaxLayerOfPred)
4051 Объявляет — TArray<TArray<UPCGNode*>> LayerMembersByIndex;
4052 Вызывает LayerMembersByIndex.SetNum(MaxLayerIndex+1)
4053 Перебор — for (UPCGNode* Node : SortedAttachedNodes)
4055   Вызывает LayerMembersByIndex[NodeToLayerIndex[Node]].Add(Node)
4059 Объявляет — int32 CurrentLayerPosX = BasePosition.X;
4060 Объявляет — int32 MaxPositionY = BasePosition.Y;
4061 Перебор — for (TArray<UPCGNode*>& CurLayer : LayerMembersByIndex)
4063   Если (CurLayer.IsEmpty())
4065     Переходит к следующей итерации — continue;
4068   Объявляет — int32 CurLayerPosY = BasePosition.Y;
4069   Объявляет — int32 MaxNodeWidthForLayer = 0;
4070   Перебор — for (UPCGNode* Node : CurLayer)
4072     Вызывает SetNodePosition(Node, CurrentLayerPosX, CurLayerPosY)
4075     Обновляет CurLayerPosY операцией += с FPCGEditor_private::DefaultFixedNodeHeight + FPCGEditor_private::NodeLayoutVerticalGap
4077     Записывает в MaxNodeWidthForLayer значение FMath::Max(MaxNodeWidthForLayer, FPCGEditor_private::DefaultFixedNodeWidth)
4078     Записывает в MaxPositionY значение FMath::Max(MaxPositionY, CurLayerPosY)
4082   Обновляет CurrentLayerPosX операцией += с MaxNodeWidthForLayer + FPCGEditor_private::NodeLayoutHorizontalGap
4085 Если (bInputIsLonely && bInputShouldBeLayout)
4087   Вызывает SetNodePosition(InputNode, BasePosition.X - (FPCGEditor_private::DefaultFixedNodeWidth + FPCGEditor_private::NodeLayoutHorizontalGap), BasePosition.Y)
4090 Если (bOutputIsLonely && bOutputShouldBeLayout)
4092   Вызывает SetNodePosition(OutputNode, CurrentLayerPosX, BasePosition.Y)
4095 Объявляет — int32 LonelyLayerPosX = BasePosition.X;
4096 Перебор — for (UPCGNode* LonelyNode : LonelyNodes)
4098   Вызывает SetNodePosition(LonelyNode, LonelyLayerPosX, MaxPositionY)
4099   Обновляет LonelyLayerPosX операцией += с FPCGEditor_private::DefaultFixedNodeWidth + FPCGEditor_private::NodeLayoutHorizontalGap
4102 Если (!bNodeMovementOccurred)
4105   Вызывает Transaction.Cancel()
4108 Возвращает bNodeMovementOccurred
```

<a id="sym-584744"></a>

## FPCGEditor::AutoLayoutFullGraph::__anonbea4e86b1c02

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3952 · function

```
TSet<UPCGNode * > FPCGEditor::AutoLayoutFullGraph::__anonbea4e86b1c02(const UPCGNode* Node)
```

Лямбда AST · строки 3952–3954

```
3951 Захват лямбды — [&PredecessorNodes]
3953 Возвращает PredecessorNodes[Node]
```

<a id="sym-584745"></a>

## FPCGEditor::AutoLayoutFullGraph::__anonbea4e86b1d02

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3967 · function

```
FPCGEditor::AutoLayoutFullGraph::__anonbea4e86b1d02(UPCGNode* Node, int32 NewPositionX, int32 NewPositionY)
```

Лямбда AST · строки 3967–3983

```
3966 Захват лямбды — [&bNodeMovementOccurred, this]
3968 Объявляет — int32 CurPositionX = 0;
3969 Объявляет — int32 CurPositionY = 0;
3970 Вызывает Node->GetNodePosition(CurPositionX, CurPositionY)
3971 Если (CurPositionX != NewPositionX || CurPositionY != NewPositionY)
3973   Записывает в bNodeMovementOccurred значение true
3974   Вызывает Node->Modify()
3975   Вызывает Node->SetNodePosition(NewPositionX, NewPositionY)
3976   Если (UPCGEditorGraphNodeBase* EditorNode = GetEditorNode(Node))
3978     Вызывает EditorNode->Modify()
3979     Вызывает EditorNode->SetNodePosX(NewPositionX)
3980     Вызывает EditorNode->SetNodePosY(NewPositionY)
```

<a id="sym-584746"></a>

## FPCGEditor::AutoLayoutFullGraph::__anonbea4e86b1e02

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 3987 · function

```
bool FPCGEditor::AutoLayoutFullGraph::__anonbea4e86b1e02(const UPCGNode* Node)
```

Лямбда AST · строки 3987–3989

```
3986 Захват лямбды — []
3988 Возвращает !Node->GetFirstConnectedInputPin() && !Node->GetFirstConnectedOutputPin()
```

<a id="sym-584747"></a>

## FPCGEditor::OpenDataOverridesAndInspect

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4111 · function

```
void FPCGEditor::OpenDataOverridesAndInspect(UPCGEditorGraphNodeBase * InNode)
```

AST · строки 4111–4126

```
4113 Если (!InNode)
4115   Завершает вызов без значения
4118 Если (!InNode->GetInspected())
4120   Вызывает SetNodeInspected(InNode, true)
4123 Вызывает GetOrCreateDataOverridesWidget()->SetNodeBeingInspected(InNode)
4125 Вызывает BringFocusToPanel(PCGEditorTabs::DataOverridesID)
```

<a id="sym-584748"></a>

## FPCGEditor::FocusOwningActorInLevelViewport

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4128 · function

```
void FPCGEditor::FocusOwningActorInLevelViewport() const
```

AST · строки 4128–4142

```
4130 Объявляет — const UPCGComponent* PCGComponent = Cast<UPCGComponent>(GetPCGSourceBeingInspected());
4131 Объявляет — AActor* Actor = PCGComponent ? PCGComponent->GetOwner() : nullptr;
4132 Если (!Actor || !GEditor || !GEditor->CanSelectActor(Actor, /*bInSelected=*/true))
4134   Завершает вызов без значения
4137 Вызывает GEditor->SelectNone(/*bNoteSelectionChange=*/false, /*bDeselectBSPSurfs=*/true, /*WarnAboutManyActors=*/false)
4138 Вызывает GEditor->SelectActor(Actor, /*bInSelected=*/true, /*bNotify=*/true, /*bSelectEvenIfHidden=*/true)
4139 Вызывает GEditor->MoveViewportCamerasToActor(*Actor, /*bActiveViewportOnly=*/false)
4141 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FTabId("LevelEditor"))
```

<a id="sym-584749"></a>

## FPCGEditor::SelectManualEditNode

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4144 · function

```
void FPCGEditor::SelectManualEditNode(UPCGEditorGraphNodeBase * InNode)
```

AST · строки 4144–4158

```
4146 Если (!InNode)
4148   Завершает вызов без значения
4151 Если (const FPCGEditorModule* EditorModule = FModuleManager::GetModulePtr<FPCGEditorModule>("PCGEditor"))
4153   Если (const TSharedPtr<SPCGManualEditPanel> Panel = EditorModule->GetManualEditPanel())
4155     Вызывает Panel->SelectNodeInList(InNode->GetPCGNode())
```

<a id="sym-584750"></a>

## FPCGEditor::CreateEditorModeManager

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4160 · function

```
void FPCGEditor::CreateEditorModeManager()
```

AST · строки 4160–4167

```
4164 Объявляет — TSharedPtr<FAssetEditorModeManager> NewManager = MakeShared<FAssetEditorModeManager>();
4165 Записывает в ViewportModeManagers[0] значение NewManager
4166 Записывает в EditorModeManager значение NewManager
```

<a id="sym-584751"></a>

## FPCGEditor::CreateViewportWidget

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4169 · function

```
TSharedRef<SPCGEditorViewport> FPCGEditor::CreateViewportWidget(int32 Index)
```

AST · строки 4169–4194

```
4173 Если (!ViewportModeManagers[Index].IsValid())
4175   Записывает в ViewportModeManagers[Index] значение MakeShared<FAssetEditorModeManager>()
4176   Вызывает ViewportModeManagers[Index]->SetToolkitHost(ToolkitHost.Pin().ToSharedRef())
4179 Объявляет — FAssetEditorModeManager* ModeManager = ViewportModeManagers[Index].Get();
4180 Объявляет — TSharedRef<SPCGEditorViewport> Viewport = SNew(SPCGEditorViewport).ModeTools(ModeManager);
4181 Вызывает ModeManager->SetSupportsViewportITF(true)
4182 Вызывает ModeManager->SetPreviewScene(Viewport->GetAdvancedPreviewScene())
4183 Вызывает ModeManager->ActivateMode(UPCGAssetEditorMode::EM_PCGAssetEditorModeId)
4185 Вызывает SetupModeTools(ModeManager)
4187 Объявляет — const TSharedPtr<FPCGEditor> ThisPtr = SharedThis<FPCGEditor>(this);
4188 Если (UPCGAssetEditorMode* const PCGAssetEditorMode = GetAssetEditorMode(Index))
4190   Вызывает PCGAssetEditorMode->SetPCGEditor(ThisPtr)
4193 Возвращает Viewport
```

<a id="sym-584752"></a>

## FPCGEditor::SetupModeTools

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4196 · function

```
void FPCGEditor::SetupModeTools(FAssetEditorModeManager * InModeTools)
```

AST · строки 4196–4205

```
4198 Вызывает check(InModeTools)
4199 Если (const UModeManagerInteractiveToolsContext* InteractiveToolsContext = InModeTools->GetInteractiveToolsContext())
4201   Объявляет — UContextObjectStore* ContextObjectStore = InteractiveToolsContext->ContextObjectStore;
4202   Объявляет — UPCGNodeToolContext* PCGNodeToolContext = NewObject<UPCGNodeToolContext>(ContextObjectStore);
4203   Вызывает ContextObjectStore->AddContextObject(PCGNodeToolContext)
```

<a id="sym-584753"></a>

## FPCGEditor::GetViewportModeManager

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4207 · function

```
FAssetEditorModeManager * FPCGEditor::GetViewportModeManager(int32 Index) const
```

AST · строки 4207–4211

```
4209 Вызывает check(Index >= 0 && Index < PCGEditorTabs::NumViewportTabs)
4210 Возвращает ViewportModeManagers[Index].Get()
```

<a id="sym-584754"></a>

## FPCGEditor::GetOrCreateViewportWidget

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4213 · function

```
TSharedRef<SPCGEditorViewport> FPCGEditor::GetOrCreateViewportWidget(int32 Index)
```

AST · строки 4213–4223

```
4215 Вызывает check(Index >= 0 && Index < PCGEditorTabs::NumViewportTabs)
4217 Если (!ViewportWidgets[Index].IsValid())
4219   Записывает в ViewportWidgets[Index] значение CreateViewportWidget(Index)
4222 Возвращает ViewportWidgets[Index].ToSharedRef()
```

<a id="sym-584755"></a>

## FPCGEditor::CreateEmbeddedSubgraphsTabFactory

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4225 · function

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateEmbeddedSubgraphsTabFactory()
```

AST · строки 4225–4230

```
4227 Объявляет — FPCGGenericTabFactoryParams Params(PCGEditorTabs::EmbeddedSubgraphsID, SharedThis<FPCGEditor>(this), [this]() { return GetOrCreateEmbeddedSubgraphsWidget(); });
4228 Записывает в Params.Label значение LOCTEXT("EmbeddedSubgraphsLabel", "Embedded Graphs")
4229 Возвращает MakeShared<FPCGGenericTabFactory>(Params)
```

<a id="sym-584756"></a>

## FPCGEditor::CreateEmbeddedSubgraphsTabFactory::__anonbea4e86b1f02

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4227 · function

```
FPCGEditor::CreateEmbeddedSubgraphsTabFactory::__anonbea4e86b1f02()
```

Лямбда AST · строки 4227–4227

```
4227 Захват лямбды — [this]
4227 Возвращает GetOrCreateEmbeddedSubgraphsWidget()
```

<a id="sym-584757"></a>

## FPCGEditor::CreateDataOverridesTabFactory

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4232 · function

```
TSharedPtr<FWorkflowTabFactory> FPCGEditor::CreateDataOverridesTabFactory()
```

AST · строки 4232–4237

```
4234 Объявляет — FPCGGenericTabFactoryParams Params(PCGEditorTabs::DataOverridesID, SharedThis<FPCGEditor>(this), [this]() { return GetOrCreateDataOverridesWidget(); });
4235 Записывает в Params.Label значение LOCTEXT("DataOverridesLabel", "Data Overrides")
4236 Возвращает MakeShared<FPCGGenericTabFactory>(Params)
```

<a id="sym-584758"></a>

## FPCGEditor::CreateDataOverridesTabFactory::__anonbea4e86b2002

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4234 · function

```
FPCGEditor::CreateDataOverridesTabFactory::__anonbea4e86b2002()
```

Лямбда AST · строки 4234–4234

```
4234 Захват лямбды — [this]
4234 Возвращает GetOrCreateDataOverridesWidget()
```

<a id="sym-584759"></a>

## FPCGEditor::GetOrCreateEmbeddedSubgraphsWidget

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4239 · function

```
TSharedRef<SPCGEditorGraphEmbeddedSubgraphsView> FPCGEditor::GetOrCreateEmbeddedSubgraphsWidget()
```

AST · строки 4239–4247

```
4241 Если (!EmbeddedSubgraphsWidget.IsValid())
4243   Записывает в EmbeddedSubgraphsWidget значение SNew(SPCGEditorGraphEmbeddedSubgraphsView, SharedThis(this))
4246 Возвращает EmbeddedSubgraphsWidget.ToSharedRef()
```

<a id="sym-584760"></a>

## FPCGEditor::GetOrCreateDataOverridesWidget

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4249 · function

```
TSharedRef<SPCGEditorGraphDataOverridesView> FPCGEditor::GetOrCreateDataOverridesWidget()
```

AST · строки 4249–4257

```
4251 Если (!DataOverridesWidget.IsValid())
4253   Записывает в DataOverridesWidget значение SNew(SPCGEditorGraphDataOverridesView, SharedThis(this))
4256 Возвращает DataOverridesWidget.ToSharedRef()
```

<a id="sym-584761"></a>

## FPCGEditor::OnGraphEditorFocused

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4259 · function

```
void FPCGEditor::OnGraphEditorFocused(const TSharedRef<SGraphEditor> & InGraphEditor)
```

AST · строки 4259–4268

```
4261 Записывает в FocusedGraphEditor значение InGraphEditor
4262 Вызывает OnSelectedNodesChanged(InGraphEditor->GetSelectedNodes())
4264 Если (UserParamsWidget)
4266   Вызывает UserParamsWidget->SetGraph(GetFocusedGraph())
```

<a id="sym-584762"></a>

## FPCGEditor::OnGraphEditorBackgrounded

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4270 · function

```
void FPCGEditor::OnGraphEditorBackgrounded(const TSharedRef<SGraphEditor> & InGraphEditor)
```

AST · строки 4270–4280

```
4272 Записывает в FocusedGraphEditor значение nullptr
4274 Вызывает OnSelectedNodesChanged(FGraphPanelSelectionSet())
4276 Если (UserParamsWidget)
4278   Вызывает UserParamsWidget->SetGraph(GetFocusedGraph())
```

<a id="sym-584763"></a>

## FPCGEditor::OnGraphPreSave

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4282 · function

```
void FPCGEditor::OnGraphPreSave(const UPCGGraph * InGraph)
```

AST · строки 4282–4288

```
4284 Если (InGraph == GetMainGraph())
4286   Вызывает SaveEditedObjectState()
```

<a id="sym-584764"></a>

## FPCGEditor::OnSelectedNodesChanged

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4290 · function

```
void FPCGEditor::OnSelectedNodesChanged(const TSet<UObject * > & NewSelection)
```

AST · строки 4290–4321

```
4292 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
4294 Если (NewSelection.Num() == 0)
4296   Вызывает SelectedObjects.Add(GetFocusedGraph())
4298 Иначе
4300   Перебор — for (UObject* Object : NewSelection)
4302     Если (UEdGraphNode* GraphNode = Cast<UEdGraphNode>(Object))
4304       Вызывает SelectedObjects.Add(GraphNode)
4309 Перебор — for (TSharedPtr<SPCGEditorGraphDetailsView> PropertyDetailsWidget : PropertyDetailsWidgets)
4311   Если (PropertyDetailsWidget.IsValid())
4313     Вызывает PropertyDetailsWidget->SetObjects(SelectedObjects, /*bForceRefresh=*/true)
4318 Объявляет — UPCGEditorGraphNode* SelectedNode = (NewSelection.Num() == 1) ? Cast<UPCGEditorGraphNode>(*NewSelection.CreateConstIterator()) : nullptr;
4319 Объявляет — UPCGNode* PCGNode = SelectedNode ? SelectedNode->GetPCGNode() : nullptr;
4320 Вызывает SetSourceEditorTargetObject(PCGNode ? PCGNode->GetSettings() : nullptr)
```

<a id="sym-584765"></a>

## FPCGEditor::OnNodeToolStarted

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4323 · function

```
void FPCGEditor::OnNodeToolStarted(UPCGEditorGraphNodeBase * InteractiveNode)
```

AST · строки 4323–4402

```
4325 Если (!InteractiveNode)
4327   Завершает вызов без значения
4330 Объявляет — const UPCGNode* PCGNode = InteractiveNode->GetPCGNode();
4331 Если (!ensure(PCGNode))
4333   Завершает вызов без значения
4336 Объявляет — UPCGSettings* NodeSettings = PCGNode->GetSettings();
4337 Если (!ensure(NodeSettings))
4339   Завершает вызов без значения
4342 Если (NodeSettings->IsNodeToolActive())
4345   Завершает вызов без значения
4349 Объявляет — const TSharedPtr<SGraphEditor> GraphWidget = GetFocusedGraphEditorWidget();
4350 Вызывает check(GraphWidget.IsValid())
4351 Вызывает GraphWidget->ClearSelectionSet()
4352 Вызывает GraphWidget->SetNodeSelection(InteractiveNode, /*bSelect=*/true)
4355 Если (!InteractiveNode->GetInspected() && CanToggleInspected())
4357   Вызывает OnToggleInspected()
4360 Записывает в ActiveToolViewportIndex значение 0
4361 Цикл — for (int32 Index = 0; Index < PCGEditorTabs::NumAttributeTabs; ++Index)
4364   Если (!AttributesWidgets[Index].IsValid())
4366     Вызывает GetOrCreateAttributesWidget(Index)
4367     Вызывает check(AttributesWidgets[Index].IsValid())
4370   Если (!AttributesWidgets[Index]->IsLocked())
4372     Записывает в ActiveToolViewportIndex значение Index
4373     Выходит из ближайшего цикла или switch — break;
4377 Объявляет — const UPCGAssetEditorMode* PCGAssetEditorMode = GetAssetEditorMode(ActiveToolViewportIndex);
4378 Если (!PCGAssetEditorMode)
4380   Завершает вызов без значения
4383 Если (const TSubclassOf<UPCGAssetEditorInteractiveTool>* ToolClass = FPCGAssetEditorToolRegistry::Get().FindToolForSettings(NodeSettings->GetClass()))
4385   Если (UEditorInteractiveToolsContext* ToolsContext = PCGAssetEditorMode->GetInteractiveToolsContext())
4387     Если (const auto SourceBeingInspected = GetPCGSourceBeingInspected())
4389       Если (UPCGNodeToolContext* ToolContext = ToolsContext->ContextObjectStore->FindContext<UPCGNodeToolContext>())
4391         Записывает в ToolContext->NodeSettings значение NodeSettings
4392         Записывает в ToolContext->ExecutionSourceObject значение Cast<UObject>(SourceBeingInspected)
4393         Записывает в ToolContext->GraphInstance значение SourceBeingInspected->GetExecutionState().GetGraphInstance()
4395         Вызывает ToolsContext->StartTool((*ToolClass)->GetName())
4397         Вызывает NodeSettings->SetNodeToolActive(true)
```

<a id="sym-584766"></a>

## FPCGEditor::OnNodeToolEnded

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4404 · function

```
void FPCGEditor::OnNodeToolEnded(UPCGEditorGraphNodeBase * InteractiveNode)
```

AST · строки 4404–4428

```
4406 Если (InteractiveNode)
4408   Если (UPCGSettings* NodeSettings = InteractiveNode->GetSettings())
4410     Вызывает NodeSettings->SetNodeToolActive(false)
4414 Если (ActiveToolViewportIndex != INDEX_NONE)
4416   Если (const UPCGAssetEditorMode* AssetEdMode = GetAssetEditorMode(ActiveToolViewportIndex))
4418     Если (UEditorInteractiveToolsContext* ToolsContext = AssetEdMode->GetInteractiveToolsContext())
4420       Если (ToolsContext->HasActiveTool())
4422         Вызывает ToolsContext->EndTool(EToolShutdownType::Accept)
4426   Записывает в ActiveToolViewportIndex значение INDEX_NONE
```

<a id="sym-584767"></a>

## FPCGEditor::OnNodeTitleCommitted

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4430 · function

```
void FPCGEditor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

AST · строки 4430–4466

```
4432 Объявляет — UPCGGraph* PCGGraph = GetFocusedGraph();
4433 Вызывает check(PCGGraph)
4435 Если (NodeBeingChanged)
4437   Если (CommitInfo == ETextCommit::OnEnter || CommitInfo == ETextCommit::OnUserMovedFocus)
4439     Объявляет — FText ErrorText;
4440     Если (OnValidateNodeTitle(NewText, NodeBeingChanged, ErrorText))
4442       Объявляет — const FScopedTransaction Transaction(*FPCGEditorCommon::ContextIdentifier, LOCTEXT("PCGEditorRenameNode", "PCG Editor: Rename Node"), nullptr);
4446       Если (!NodeBeingChanged->IsA<UPCGEditorGraphNode>())
4448         Вызывает NodeBeingChanged->Modify()
4450         Вызывает PCGGraph->Modify()
4453       Вызывает NodeBeingChanged->OnRenameNode(NewText.ToString())
4455     Иначе
4457       Вызывает UE_LOGF(LogPCGEditor, Warning, "%ls", *FText::Format(LOCTEXT("UnableToRenameNode", "Unable to rename node {0}. Reason: {1}"), NodeBeingChanged->GetNodeTitle(ENodeTitleType::FullTitle), std::move(ErrorText)).ToString())
4461   Если (const UPCGEditorGraphNodeBase* PCGEditorNode = Cast<UPCGEditorGraphNodeBase>(NodeBeingChanged))
4463     Вызывает PCGEditorNode->OnNodeChangedDelegate.ExecuteIfBound()
```

<a id="sym-584768"></a>

## FPCGEditor::OnNodeDoubleClicked

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4468 · function

```
void FPCGEditor::OnNodeDoubleClicked(UEdGraphNode * Node)
```

AST · строки 4468–4533

```
4470 Если (Node != nullptr)
4472   Объявляет — UObject* Object = Node->GetJumpTargetForDoubleClick();
4475   Если (const UPCGSettings* PCGSettings = Cast<UPCGSettings>(Object))
4478     Вызывает GetFocusedGraphEditorWidget()->SetNodeSelection(Node, /*bSelect=*/true)
4480     Выбор ветви — switch (GetDefault<UPCGEditorSettings>()->NodeDoubleClickAction)
4482       Ветка EPCGEditorDoubleClickAction::ToggleInspectNode
4483         Если (CanToggleInspected())
4485           Вызывает OnToggleInspected()
4487         Выходит из ближайшего цикла или switch — break;
4488       Ветка EPCGEditorDoubleClickAction::ToggleDebugNode
4489         Если (CanToggleDebug())
4491           Вызывает OnToggleDebug()
4493         Выходит из ближайшего цикла или switch — break;
4494       Ветка EPCGEditorDoubleClickAction::JumpToSourceFile
4495         Вызывает JumpToDefinition(PCGSettings->GetClass())
4496         Выходит из ближайшего цикла или switch — break;
4497       Ветка EPCGEditorDoubleClickAction::DoNothing
4498       Ветка default
4499         Выходит из ближайшего цикла или switch — break;
4502   Иначе
4504     Объявляет — const UPCGEditorGraphNodeBase* PCGEditorGraphNode = Cast<const UPCGEditorGraphNodeBase>(Node);
4505     Объявляет — const UPCGNode* PCGNode = PCGEditorGraphNode ? PCGEditorGraphNode->GetPCGNode() : nullptr;
4507     Объявляет — FPCGStack StackToInspect;
4510     Если (GetStackBeingInspected() && DebugObjectTreeWidget)
4512       Если (DebugObjectTreeWidget->GetFirstStackFromSelection(PCGNode, /*Graph=*/nullptr, StackToInspect))
4514         Записывает в Object значение const_cast<UPCGGraph*>(StackToInspect.GetGraphForCurrentFrame())
4518     Если (UPCGGraph* PCGGraph = Cast<UPCGGraph>(Object))
4520       Объявляет — FPCGEditor* CurrentPCGEditor = OpenEditorForGraph(PCGGraph);
4521       Если (CurrentPCGEditor && CurrentPCGEditor != this)
4523         Вызывает CurrentPCGEditor->SetStackBeingInspectedFromAnotherEditor(StackToInspect)
4526     Иначе
4526       Если (Object)
4529         Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Object)
```

<a id="sym-584769"></a>

## FPCGEditor::JumpToDefinition

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4535 · function

```
void FPCGEditor::JumpToDefinition(const UClass * Class) const
```

AST · строки 4535–4541

```
4537 Если (ensure(GUnrealEd) && GUnrealEd->GetUnrealEdOptions()->IsCPPAllowed())
4539   Вызывает FSourceCodeNavigation::NavigateToClass(Class)
```

<a id="sym-584770"></a>

## FPCGEditor::OnSourceUnregistered

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4543 · function

```
void FPCGEditor::OnSourceUnregistered(IPCGGraphExecutionSource * Source)
```

AST · строки 4543–4558

```
4546 Если (!Source || Source->GetExecutionState().GetGraph() == MainGraph)
4548   Если (DebugObjectTreeWidget.IsValid())
4550     Вызывает DebugObjectTreeWidget->RequestRefresh()
4554 Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
4556   Вызывает PCGEditorModule->GetNodeVisualLogsMutable().ClearLogs(Source)
```

<a id="sym-584771"></a>

## FPCGEditor::OnSourceGenerationDone

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4560 · function

```
void FPCGEditor::OnSourceGenerationDone(IPCGBaseSubsystem * Subsystem,IPCGGraphExecutionSource * Source,EPCGGenerationStatus Status)
```

AST · строки 4560–4588

```
4562 Объявляет — const FPCGStack& StackBeingInspected = InspectionDataManager.GetStackBeingInspected();
4563 Объявляет — const IPCGGraphExecutionSource* PCGSourceBeingInspected = InspectionDataManager.GetPCGSourceBeingInspected();
4568 Объявляет — bool bShouldRefresh = !Source || StackBeingInspected.GetRootSource() == Source || Source->GetExecutionState().GetGraph() == MainGraph;
4571 Объявляет — IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get();
4572 Если (!bShouldRefresh && !PCGSourceBeingInspected && MainGraph && PCGEditorModule)
4574   Объявляет — TArray<FPCGStackSharedPtr> ExecutedStacksContainingThisGraph = PCGEditorModule->GetExecutedStacksPtrs(Source, MainGraph);
4575   Обновляет bShouldRefresh операцией |= с !ExecutedStacksContainingThisGraph.IsEmpty()
4578 Если (!bShouldRefresh)
4580   Завершает вызов без значения
4583 Записывает в LastExecutionStatus значение { Source, Status }
4585 Вызывает OnSourceGenerated(Source)
4587 Вызывает LastExecutionStatus.Reset()
```

<a id="sym-584772"></a>

## FPCGEditor::GetSubsystem

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4590 · function

```
IPCGBaseSubsystem * FPCGEditor::GetSubsystem() const
```

Возвращает результат GetWorldSubsystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4590–4593

```
4592 Возвращает GetWorldSubsystem()
```

<a id="sym-584773"></a>

## FPCGEditor::GetWorldSubsystem

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4595 · function

```
UPCGSubsystem * FPCGEditor::GetWorldSubsystem()
```

AST · строки 4595–4599

```
4597 Объявляет — UWorld* World = (GEditor ? (GEditor->PlayWorld ? GEditor->PlayWorld.Get() : GEditor->GetEditorWorldContext().World()) : nullptr);
4598 Возвращает UPCGSubsystem::GetInstance(World)
```

<a id="sym-584774"></a>

## FPCGEditor::RegisterDelegatesForWorld

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4601 · function

```
void FPCGEditor::RegisterDelegatesForWorld(UWorld * World)
```

AST · строки 4601–4610

```
4603 Вызывает UnregisterDelegatesForWorld(World)
4605 Если (UPCGSubsystem* Subsystem = UPCGSubsystem::GetInstance(World))
4607   Вызывает Subsystem->GetOnPCGSourceUnregistered().AddRaw(this, &FPCGEditor::OnSourceUnregistered)
4608   Вызывает Subsystem->GetOnPCGSourceGenerationDone().AddRaw(this, &FPCGEditor::OnSourceGenerationDone)
```

<a id="sym-584775"></a>

## FPCGEditor::UnregisterDelegatesForWorld

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4612 · function

```
void FPCGEditor::UnregisterDelegatesForWorld(UWorld * World)
```

AST · строки 4612–4619

```
4614 Если (UPCGSubsystem* Subsystem = UPCGSubsystem::GetInstance(World))
4616   Вызывает Subsystem->GetOnPCGSourceUnregistered().RemoveAll(this)
4617   Вызывает Subsystem->GetOnPCGSourceGenerationDone().RemoveAll(this)
```

<a id="sym-584776"></a>

## FPCGEditor::OnGraphChanged

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4621 · function

```
void FPCGEditor::OnGraphChanged(UPCGGraphInterface * InGraph,EPCGChangeType ChangeType)
```

AST · строки 4621–4661

```
4623 Вызывает UpdateDefaultExecutionSource()
4625 Если (!!(ChangeType & EPCGChangeType::Structural))
4627   Если (EmbeddedSubgraphsWidget.IsValid())
4629     Вызывает EmbeddedSubgraphsWidget->RequestRefresh()
4633 Если (!!(ChangeType & EPCGChangeType::ShaderSource))
4637   Вызывает FlushShaderFileCache()
4640 Если (!!(ChangeType & (EPCGChangeType::GraphCustomization | EPCGChangeType::Cosmetic)))
4642   Если (PaletteWidget)
4644     Вызывает PaletteWidget->RequestRefresh()
4648 Если (!!(ChangeType & EPCGChangeType::Edge))
4650   Перебор — for (TSharedPtr<SPCGEditorGraphDetailsView> Widget : PropertyDetailsWidgets)
4652     Если (Widget.IsValid() && Widget->GetVisibility() == EVisibility::Visible)
4654       Объявляет — const TSharedPtr<IDetailsView> DetailsViewPtr = Widget->GetDetailsView();
4655       Вызывает DetailsViewPtr->ForceRefresh()
4660 Вызывает CloseInvalidDocuments()
```

<a id="sym-584777"></a>

## FPCGEditor::OnNodeSourceCompiled

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4663 · function

```
void FPCGEditor::OnNodeSourceCompiled(const UPCGNode * InNode,const FPCGCompilerDiagnostics & InDiagnostics)
```

AST · строки 4663–4672

```
4665 Вызывает check(CodeEditorWidget)
4667 Объявляет — const UPCGSettings* Settings = InNode ? InNode->GetSettings() : nullptr;
4668 Если (Settings && CodeEditorWidget->GetTextProviderObject() == Settings)
4670   Вызывает CodeEditorWidget->OnDiagnosticsUpdated(InDiagnostics)
```

<a id="sym-584778"></a>

## FPCGEditor::OnMapChanged

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4674 · function

```
void FPCGEditor::OnMapChanged(UWorld * InWorld,EMapChangeType InMapChangedType)
```

AST · строки 4674–4698

```
4676 Если (InMapChangedType != EMapChangeType::SaveMap)
4678   Если (InMapChangedType == EMapChangeType::TearDownWorld)
4680     Вызывает ReleaseDefaultExecutionSource()
4682   Иначе
4684     Вызывает UpdateDefaultExecutionSource()
4687   Вызывает InspectionDataManager.Cleanup()
4689   Вызывает RefreshViews()
4692   Если (GEditor)
4694     Вызывает RegisterDelegatesForWorld(GEditor->GetEditorWorldContext().World())
4695     Вызывает RegisterDelegatesForWorld(GEditor->PlayWorld.Get())
```

<a id="sym-584779"></a>

## FPCGEditor::OnPostPIEStarted

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4700 · function

```
void FPCGEditor::OnPostPIEStarted(bool bIsSimulating)
```

AST · строки 4700–4703

```
4702 Вызывает RegisterDelegatesForWorld(GEditor ? GEditor->PlayWorld.Get() : nullptr)
```

<a id="sym-584780"></a>

## FPCGEditor::OnEndPIE

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4705 · function

```
void FPCGEditor::OnEndPIE(bool bIsSimulating)
```

AST · строки 4705–4708

```
4707 Вызывает UnregisterDelegatesForWorld(GEditor ? GEditor->PlayWorld.Get() : nullptr)
```

<a id="sym-584781"></a>

## FPCGEditor::OnGraphExecutionSourcesChanged

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4710 · function

```
void FPCGEditor::OnGraphExecutionSourcesChanged()
```

AST · строки 4710–4716

```
4712 Если (DebugObjectTreeWidget.IsValid())
4714   Вызывает DebugObjectTreeWidget->RequestRefresh()
```

<a id="sym-584782"></a>

## FPCGEditor::RefreshViews

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4718 · function

```
void FPCGEditor::RefreshViews()
```

AST · строки 4718–4732

```
4720 Если (DebugObjectTreeWidget.IsValid())
4722   Вызывает DebugObjectTreeWidget->RequestRefresh()
4725 Перебор — for (TSharedPtr<SPCGEditorGraphAttributeListView>& AttributeWidget : AttributesWidgets)
4727   Если (AttributeWidget.IsValid())
4729     Вызывает AttributeWidget->RequestRefresh()
```

<a id="sym-584783"></a>

## FPCGEditor::ReleaseDefaultExecutionSource

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4734 · function

```
void FPCGEditor::ReleaseDefaultExecutionSource(bool bCollectGarbage)
```

AST · строки 4734–4746

```
4736 Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
4738   Вызывает PCGEditorModule->ClearExecutionMetadata(PCGDefaultExecutionSource)
4740 Записывает в PCGDefaultExecutionSource значение nullptr
4742 Если (bCollectGarbage)
4744   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-584784"></a>

## FPCGEditor::UpdateDefaultExecutionSource

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4748 · function

```
void FPCGEditor::UpdateDefaultExecutionSource()
```

AST · строки 4748–4781

```
4750 Объявляет — const EPCGGraphUsage PreviousUsage = (PCGDefaultExecutionSource ? (Cast<UPCGDefaultWorldObjectExecutionSource>(PCGDefaultExecutionSource) != nullptr ? EPCGGraphUsage::Level : EPCGGraphUsage::Asset) : EPCGGraphUsage::Standard);
4751 Объявляет — const EPCGGraphUsage CurrentUsage = MainGraph->GetGraphUsage();
4752 Объявляет — bool bNeedsRefreshView = false;
4754 Если (PreviousUsage != CurrentUsage && PCGDefaultExecutionSource)
4756   Вызывает ReleaseDefaultExecutionSource(/*bCollectGarbage=*/true)
4757   Записывает в bNeedsRefreshView значение true
4760 Если (CurrentUsage != EPCGGraphUsage::Standard && !PCGDefaultExecutionSource)
4762   Если (CurrentUsage == EPCGGraphUsage::Asset)
4764     Записывает в PCGDefaultExecutionSource значение IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultExecutionSource>({ .GraphInterface = MainGraph })
4766   Иначе
4766     Если (CurrentUsage == EPCGGraphUsage::Level)
4768       Объявляет — FPCGDefaultWorldObjectExecutionSourceParams Params;
4769       Записывает в Params.GraphInterface значение MainGraph
4770       Записывает в Params.WorldObject значение UPCGSubsystem::GetSubsystemForCurrentWorld()
4771       Записывает в PCGDefaultExecutionSource значение IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultWorldObjectExecutionSource>(Params)
4774   Записывает в bNeedsRefreshView значение true
4777 Если (bNeedsRefreshView)
4779   Вызывает RefreshViews()
```

<a id="sym-584785"></a>

## FPCGEditor::GetDefaultLayout

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4783 · function

```
TSharedRef<FTabManager::FLayout> FPCGEditor::GetDefaultLayout() const
```

AST · строки 4783–4786

```
4785 Возвращает PCGEditorDefaultMode::GetTabLayout().ToSharedRef()
```

<a id="sym-584786"></a>

## FPCGEditor::CloseInvalidDocuments

Plugins/PCG/Source/PCGEditor/Private/PCGEditor.cpp, строка 4788 · function

```
void FPCGEditor::CloseInvalidDocuments()
```

AST · строки 4788–4808

```
4790 Объявляет — TArray<TSharedPtr<SDockTab>> AllDocumentTabs = DocumentManager->GetAllDocumentTabs();
4791 Перебор — for (TSharedPtr<SDockTab> Tab : AllDocumentTabs)
4793   Если (Tab->GetLayoutIdentifier() == FTabId(PCGEditorTabs::GraphEditorID))
4795     Объявляет — TSharedRef<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(Tab->GetContent());
4796     Если (UPCGEditorGraph* EditorGraph = Cast<UPCGEditorGraph>(GraphEditor->GetCurrentGraph()))
4798       Если (!EditorGraph->GetPCGGraph())
4800         Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(EditorGraph);
4801         Вызывает DocumentManager->CloseTab(Payload)
4807 Вызывает DocumentManager->CleanInvalidTabs()
```

<a id="sym-584787"></a>

## FPCGEditorCommands::FPCGEditorCommands

Plugins/PCG/Source/PCGEditor/Private/PCGEditorCommands.cpp, строка 14 · function

```
FPCGEditorCommands::FPCGEditorCommands()
```

AST · строки 14–21

```
15 Инициализирует — : TCommands<FPCGEditorCommands>( "PCGEditor", NSLOCTEXT("Contexts", "PCGEditor", "PCG Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
20 Пустое тело функции.
```

<a id="sym-584788"></a>

## FPCGEditorCommands::RegisterCommands

Plugins/PCG/Source/PCGEditor/Private/PCGEditorCommands.cpp, строка 23 · function

```
void FPCGEditorCommands::RegisterCommands()
```

AST · строки 23–61

```
25 Вызывает UI_COMMAND(CollapseNodes, "Graph Asset", "Collapse selected nodes into a separate PCGGraph asset.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::J))
26 Вызывает UI_COMMAND(CollapseNodesToEmbeddedSubgraph, "Embedded Graph", "Collapse selected nodes into an embedded subgraph.", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(ExportNodes, "Export nodes to PCGSettings", "Exports selected nodes to separate and reusable PCGSettings assets.", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(ConvertToStandaloneNodes, "Convert to Standalone Nodes", "Converts instanced nodes to standalone nodes.", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(Find, "Find", "Finds PCG nodes and comments in the current graph.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::F))
30 Вызывает UI_COMMAND(ShowSelectedDetails, "Show Node Details", "Opens a details panel for the selected nodes.", EUserInterfaceActionType::Button, FInputChord(EKeys::F4))
31 Вызывает UI_COMMAND(PauseAutoRegeneration, "Pause Regen", "Pause automatic regeneration of the current graph.", EUserInterfaceActionType::ToggleButton, FInputChord(EModifierKey::Alt, EKeys::R))
32 Вызывает UI_COMMAND(ForceGraphRegeneration, "Force Regen", "Manually force a regeneration of the current graph.\nCtrl-click will also perform a flush cache before the regeneration.", EUserInterfaceActionType::Button, FInputChord())
33 Вызывает UI_COMMAND(AutoLayoutNodes, "Auto Layout", "Automatically reposition the nodes in the graph for better layout.", EUserInterfaceActionType::Button, FInputChord())
34 Вызывает UI_COMMAND(OpenDebugObjectTreeTab, "Debug Object Tree", "Open the Debug Object Tree tab to display and select graph invocations to debug.", EUserInterfaceActionType::Button, FInputChord())
35 Вызывает UI_COMMAND(RunDeterminismNodeTest, "Run Determinism Test on Node", "Evaluate the current node for determinism.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::T))
36 Вызывает UI_COMMAND(RunDeterminismGraphTest, "Graph Determinism Test", "Evaluate the current graph for determinism.", EUserInterfaceActionType::Button, FInputChord())
37 Вызывает UI_COMMAND(EditGraphSettings, "Graph Settings", "Edit the graph settings.", EUserInterfaceActionType::ToggleButton, FInputChord())
38 Вызывает UI_COMMAND(EditGraph, "Graph", "Edit the graph.", EUserInterfaceActionType::Button, FInputChord())
39 Вызывает UI_COMMAND(ToggleGraphParams, "Graph Parameters", "Open the graph settings panel.", EUserInterfaceActionType::ToggleButton, FInputChord())
40 Вызывает UI_COMMAND(CancelExecution, "Cancel Execution", "Cancels the execution of the current graph", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::Escape))
41 Вызывает UI_COMMAND(ToggleEnabled, "Toggle Enabled", "Toggle node enabled state for selected nodes.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::E))
42 Вызывает UI_COMMAND(ToggleDebug, "Toggle Debug", "Toggle node debug state for selected nodes", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::D))
43 Вызывает UI_COMMAND(DisableDebugOnAllNodes, "Disable Debug on all nodes", "Disable debug state for all nodes", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Alt, EKeys::D))
44 Вызывает UI_COMMAND(ToggleInspect, "Toggle Inspection", "Toggle node inspection for selected node", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::A))
45 Вызывает UI_COMMAND(AddInputPin, "Add Input Pin", "Add an input pin to the current node", EUserInterfaceActionType::Button, FInputChord())
46 Вызывает UI_COMMAND(AddOutputPin, "Add Output Pin", "Add an output pin to the current node", EUserInterfaceActionType::Button, FInputChord())
47 Вызывает UI_COMMAND(RenameNode, "Rename Node", "Rename the selected node", EUserInterfaceActionType::Button, FInputChord(EKeys::F2))
48 Вызывает UI_COMMAND(SelectNamedRerouteUsages, "Select Named Reroute Usages", "Selects all usages of this Named Reroute Declaration", EUserInterfaceActionType::Button, FInputChord())
49 Вызывает UI_COMMAND(SelectNamedRerouteDeclaration, "Select Named Reroute Declaration", "Selects the associated Named Reroute Declaration matching this Named Reroute Usage", EUserInterfaceActionType::Button, FInputChord())
50 Вызывает UI_COMMAND(JumpToSource, "Jump to Source", "Jumps to the associated source file.", EUserInterfaceActionType::Button, FInputChord())
51 Вызывает UI_COMMAND(AutoFocusViewport, "Auto Focus", "When inspection updates the viewport will re-focus to the data.", EUserInterfaceActionType::ToggleButton, FInputChord())
52 Вызывает UI_COMMAND(EditInViewport, "Edit in Viewport", "Begin manual viewport editing for the selected node, then select its owning actor and frame the viewport on it", EUserInterfaceActionType::Button, FInputChord(EKeys::V))
53 Вызывает UI_COMMAND(MarkForViewportEditing, "Mark for Viewport Editing", "Mark selected node for persistent viewport editing", EUserInterfaceActionType::ToggleButton, FInputChord())
56 Ветка препроцессора — #if PLATFORM_MAC
57   Вызывает UI_COMMAND(DebugOnlySelected, "Debug Only Selected", "Enable node debug state for selected nodes and disable debug state for the others", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Command | EModifierKey::Shift, EKeys::D))
58   Ветка препроцессора — #else
59     Вызывает UI_COMMAND(DebugOnlySelected, "Debug Only Selected", "Enable node debug state for selected nodes and disable debug state for the others", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Alt, EKeys::D))
```

<a id="sym-584789"></a>

## FPCGSpawnNodeCommandInfo::GetAction

Plugins/PCG/Source/PCGEditor/Private/PCGEditorCommands.cpp, строка 63 · function

```
TSharedPtr<FEdGraphSchemaAction> FPCGSpawnNodeCommandInfo::GetAction() const
```

AST · строки 63–69

```
65 Объявляет — TSharedPtr<FPCGEditorGraphSchemaAction_NewNativeElement> NewAction(new FPCGEditorGraphSchemaAction_NewNativeElement);
66 Записывает в NewAction->SettingsClass значение PCGSettingsClass
67 Записывает в NewAction->PreconfiguredInfo значение PreconfiguredInfo
68 Возвращает NewAction
```

<a id="sym-584790"></a>

## FPCGEditorSpawnNodeCommands::RegisterCommands

Plugins/PCG/Source/PCGEditor/Private/PCGEditorCommands.cpp, строка 71 · function

```
void FPCGEditorSpawnNodeCommands::RegisterCommands()
```

AST · строки 71–143

```
73 Объявляет — const FString ConfigSection = TEXT("PCGEditorSpawnNodes");
74 Объявляет — const FString SettingsLabel = TEXT("Node");
75 Объявляет — TArray<FString> SpawnNodeConfigEntries;
77 Вызывает GConfig->GetArray(*ConfigSection, *SettingsLabel, SpawnNodeConfigEntries, GEditorPerProjectIni)
79 Перебор — for (const FString& CurrentEntry : SpawnNodeConfigEntries)
81   Объявляет — FString ClassName;
82   Если (!FParse::Value(*CurrentEntry, TEXT("Class="), ClassName))
85     Переходит к следующей итерации — continue;
88   Объявляет — UClass* FoundClass = UClass::TryFindTypeSlow<UClass>(ClassName, EFindFirstObjectOptions::ExactClass);
89   Если (!FoundClass || !FoundClass->IsChildOf(UPCGSettings::StaticClass()))
91     Переходит к следующей итерации — continue;
94   Объявляет — TSharedPtr<FPCGSpawnNodeCommandInfo> SpawnCommandInfo = MakeShareable(new FPCGSpawnNodeCommandInfo(FoundClass));
97   Если (SpawnCommandInfo.IsValid())
99     Объявляет — FKey Key;
102     Объявляет — FString KeyString;
103     Если (FParse::Value(*CurrentEntry, TEXT("Key="), KeyString))
105       Записывает в Key значение *KeyString
108     Объявляет — FInputChord Chord;
110     Если (Key.IsValid())
112       Объявляет — bool bShift = false;
113       Объявляет — bool bCtrl = false;
114       Объявляет — bool bAlt = false;
116       Вызывает FParse::Bool(*CurrentEntry, TEXT("Shift="), bShift)
117       Вызывает FParse::Bool(*CurrentEntry, TEXT("Alt="), bAlt)
118       Вызывает FParse::Bool(*CurrentEntry, TEXT("Ctrl="), bCtrl)
119       Записывает в Chord значение FInputChord(Key, EModifierKey::FromBools(bCtrl, bAlt, bShift, false))
122     Вызывает FParse::Value(*CurrentEntry, TEXT("Index="), SpawnCommandInfo->PreconfiguredInfo.PreconfiguredIndex)
123     Объявляет — FString OutValue;
124     Объявляет — const bool bOverrideLabel = FParse::Value(*CurrentEntry, TEXT("Label="), OutValue, /*bShouldStopOnSeparator=*/true);
125     Записывает в SpawnCommandInfo->PreconfiguredInfo.Label значение FText::FromString(OutValue)
127     Объявляет — const UPCGSettings* CDO = CastChecked<UPCGSettings>(FoundClass->GetDefaultObject(false));
128     Объявляет — const FText CommandLabelText = bOverrideLabel ? SpawnCommandInfo->PreconfiguredInfo.Label : CDO->GetDefaultNodeTitle();
129     Объявляет — const FText Description = FText::Format(NSLOCTEXT("PCGEditor", "SpawnNodeDescription", "Hold down the bound keys and left click in the graph panel to spawn a {0} node."), CommandLabelText);
131     Вызывает FUICommandInfo::MakeCommandInfo(/*InContext=*/this->AsShared(), SpawnCommandInfo->CommandInfo, FName(FText::Format(INVTEXT("SpawnNode_{0}"), CommandLabelText).ToString()), CommandLabelText, Description, /*InIcon=*/{}, EUserInterfaceActionType::Button, Chord)
140     Вызывает SpawnNodeCommands.Add(SpawnCommandInfo)
```

<a id="sym-584791"></a>

## FPCGEditorSpawnNodeCommands::GetGraphActionByChord

Plugins/PCG/Source/PCGEditor/Private/PCGEditorCommands.cpp, строка 145 · function

```
TSharedPtr<FEdGraphSchemaAction> FPCGEditorSpawnNodeCommands::GetGraphActionByChord(const FInputChord & InChord) const
```

AST · строки 145–159

```
147 Если (InChord.IsValidChord())
149   Перебор — for (const TSharedPtr<FPCGSpawnNodeCommandInfo>& Command : SpawnNodeCommands)
151     Если (Command.IsValid() && Command->CommandInfo.IsValid() && Command->CommandInfo->HasActiveChord(InChord))
153       Возвращает Command->GetAction()
158 Возвращает TSharedPtr<FEdGraphSchemaAction>()
```

<a id="sym-584792"></a>

## FPCGEditorCommon::Helpers::DispatchEditorToast

Plugins/PCG/Source/PCGEditor/Private/PCGEditorCommon.cpp, строка 17 · function

```
void FPCGEditorCommon::Helpers::DispatchEditorToast(const FText & Text,const FText & SubText,const float Duration)
```

AST · строки 17–25

```
19 Объявляет — FNotificationInfo ToastInfo(Text);
20 Записывает в ToastInfo.ExpireDuration значение Duration
21 Записывает в ToastInfo.bFireAndForget значение true
22 Записывает в ToastInfo.SubText значение SubText
24 Вызывает FSlateNotificationManager::Get().AddNotification(ToastInfo)
```

<a id="sym-584793"></a>

## PCGEditorDefaultMode::DECLARE_DELEGATE_RetVal

Plugins/PCG/Source/PCGEditor/Private/PCGEditorDefaultMode.cpp, строка 14 · prototype

```
PCGEditorDefaultMode::DECLARE_DELEGATE_RetVal(TSharedPtr<FWorkflowTabFactory>,FCreateTabFactoryDelegate)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<FWorkflowTabFactory>,FCreateTabFactoryDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-584794"></a>

## PCGEditorDefaultMode::GetLocalizedMode

Plugins/PCG/Source/PCGEditor/Private/PCGEditorDefaultMode.cpp, строка 16 · function

```
FText PCGEditorDefaultMode::GetLocalizedMode(FName ModeName)
```

Возвращает результат LOCTEXT с аргументами "DefaultModeName", "PCG". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("DefaultModeName", "PCG")
```

<a id="sym-584795"></a>

## PCGEditorDefaultMode::GetTabLayout

Plugins/PCG/Source/PCGEditor/Private/PCGEditorDefaultMode.cpp, строка 21 · function

```
TSharedPtr<FTabManager::FLayout> PCGEditorDefaultMode::GetTabLayout()
```

AST · строки 21–85

```
23 Возвращает FTabManager::NewLayout("Standalone_PCGGraphEditor_DefaultLayout_v1.0") ->AddArea // Main PCG Graph Editor Area ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split // Top Section - Graph, Data Viewport, HLSL Source Editor, and Details View ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.65f) ->Split // Graph Palette ( FTabManager::NewStack() ->AddTab(PCGEditorTabs::PaletteID, ETabState::SidebarTab, ESidebarLocation::Left, /*SidebarSizeCoefficient=*/0.13f) ) ->Split // Data Viewport/HLSL Source Editor ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(PCGEditorTabs::ViewportID[0], ETabState::OpenedTab) ->AddTab(PCGEditorTabs::CodeEditorID, ETabState::OpenedTab) ->SetForegroundTab(FName(PCGEditorTabs::ViewportID[0])) ) ->Split // Node Graph ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->AddTab(PCGEditorTabs::GraphEditorID, ETabState::OpenedTab) ->SetHideTabWell(true) ) ->Split // Details View ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(PCGEditorTabs::PropertyDetailsID[0], ETabState::OpenedTab) ) ) ->Split // Bottom Section - Debug/Params and ALV ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->SetSizeCoefficient(0.35f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(PCGEditorTabs::DebugObjectID, ETabState::OpenedTab) ->AddTab(PCGEditorTabs::UserParamsID, ETabState::OpenedTab) ->AddTab(PCGEditorTabs::EmbeddedSubgraphsID, ETabState::OpenedTab) ->SetForegroundTab(FTabId(PCGEditorTabs::DebugObjectID)) ) ->Split // ALV, Profiling, Find, Determinism ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->SetHideTabWell(false) ->AddTab(PCGEditorTabs::AttributesID[0], ETabState::OpenedTab) ->AddTab(PCGEditorTabs::ProfilingID, ETabState::OpenedTab) ->AddTab(PCGEditorTabs::FindID, ETabState::OpenedTab) ->AddTab(PCGEditorTabs::DeterminismID, ETabState::ClosedTab) ->AddTab(PCGEditorTabs::DataOverridesID, ETabState::ClosedTab) ->SetForegroundTab(FTabId(PCGEditorTabs::AttributesID[0])) ) ) )
```

<a id="sym-584796"></a>

## FPCGEditorDefaultMode::FPCGEditorDefaultMode

Plugins/PCG/Source/PCGEditor/Private/PCGEditorDefaultMode.cpp, строка 88 · function

```
FPCGEditorDefaultMode::FPCGEditorDefaultMode(TSharedPtr<FPCGEditor> InPCGEditor)
```

AST · строки 88–151

```
89 Инициализирует — : FApplicationMode(StaticName(), PCGEditorDefaultMode::GetLocalizedMode)
91 Записывает в TabLayout значение InPCGEditor->GetDefaultLayout()
93 Операция — using CreateFactoryFunc = decltype(PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreatePaletteTabFactory));
95 Операция — struct TabInfo { FName ID; CreateFactoryFunc CreateFactory; TSharedPtr<FWorkspaceItem> Group; }
102 Объявляет — TSharedRef<FWorkspaceItem> PropertyDetailsGroup = GetWorkspaceMenuCategory()->AddGroup(LOCTEXT("WorkspaceMenu_PCGEditor_Details", "Details"));
103 Объявляет — TSharedRef<FWorkspaceItem> AttributesGroup = GetWorkspaceMenuCategory()->AddGroup(LOCTEXT("WorkspaceMenu_PCGEditor_Attributes", "Attributes"));
104 Объявляет — TSharedRef<FWorkspaceItem> ViewportGroup = GetWorkspaceMenuCategory()->AddGroup(LOCTEXT("WorkspaceMenu_PCGEditor_Viewport", "Data Viewport"));
106 Объявляет — TabInfo DefaultTabInfo[] = { {PCGEditorTabs::PropertyDetailsID[0], PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreatePropertyDetailsTabFactory, 0, PropertyDetailsGroup)}, {PCGEditorTabs::PropertyDetailsID[1], PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreatePropertyDetailsTabFactory, 1, PropertyDetailsGroup)}, {PCGEditorTabs::PropertyDetailsID[2], PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreatePropertyDetailsTabFactory, 2, PropertyDetailsGroup)}, {PCGEditorTabs::PropertyDetailsID[3], PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreatePropertyDetailsTabFactory, 3, PropertyDetailsGroup)}, {PCGEditorTabs::PaletteID, PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreatePaletteTabFactory)}, {PCGEditorTabs::DebugObjectID, PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreateDebugObjectTreeTabFactory)}, {PCGEditorTabs::AttributesID[0], PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreateAttributesTabFactory, 0, AttributesGroup)}, {PCGEditorTabs::AttributesID[1], PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreateAttributesTabFactory, 1, AttributesGroup)}, {PCGEditorTabs::AttributesID[2], PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreateAttributesTabFactory, 2, AttributesGroup)}, {PCGEditorTabs::AttributesID[3], PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreateAttributesTabFactory, 3, AttributesGroup)}, {PCGEditorTabs::FindID, PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreateFindTabFactory)}, {PCGEditorTabs::DeterminismID, PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreateDeterminismTabFactory)}, {PCGEditorTabs::ProfilingID, PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreateProfilingTabFactory)}, {PCGEditorTabs::LogID, PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreateLogTabFactory)}, {PCGEditorTabs::CodeEditorID, PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreateCodeEditorTabFactory)}, {PCGEditorTabs::UserParamsID, PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreateGraphParamsTabFactory)}, {PCGEditorTabs::ViewportID[0], PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreateViewportTabFactory, 0, ViewportGroup)}, {PCGEditorTabs::ViewportID[1], PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreateViewportTabFactory, 1, ViewportGroup)}, {PCGEditorTabs::ViewportID[2], PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreateViewportTabFactory, 2, ViewportGroup)}, {PCGEditorTabs::ViewportID[3], PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreateViewportTabFactory, 3, ViewportGroup)}, {PCGEditorTabs::EmbeddedSubgraphsID, PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreateEmbeddedSubgraphsTabFactory)}, {PCGEditorTabs::DataOverridesID, PCGEditorDefaultMode::FCreateTabFactoryDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::CreateDataOverridesTabFactory)} };
132 Перебор — for (TabInfo& Info : DefaultTabInfo)
134   Если (!InPCGEditor->IsPanelAvailable(Info.ID))
136     Переходит к следующей итерации — continue;
139   Вызывает TabFactories.RegisterFactory(Info.CreateFactory.Execute())
142 Вызывает InPCGEditor->RegisterExtraTabFactories(ExtraTabFactories)
144 Записывает в ToolbarExtender значение MakeShared<FExtender>()
145 Вызывает ToolbarExtender->AddToolBarExtension( "Asset", EExtensionHook::After, InPCGEditor->GetToolkitCommands(), FToolBarExtensionDelegate::CreateSP(InPCGEditor.Get(), &FPCGEditor::RegisterToolbar) )
```

<a id="sym-584797"></a>

## FPCGEditorDefaultMode::StaticName

Plugins/PCG/Source/PCGEditor/Private/PCGEditorDefaultMode.cpp, строка 153 · function

```
FName FPCGEditorDefaultMode::StaticName()
```

Возвращает результат FName с аргументами "PCGEditorDefaultMode". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает FName("PCGEditorDefaultMode")
```

<a id="sym-584798"></a>

## FPCGEditorDefaultMode::RegisterTabFactories

Plugins/PCG/Source/PCGEditor/Private/PCGEditorDefaultMode.cpp, строка 158 · function

```
void FPCGEditorDefaultMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 158–165

```
160 Если (TSharedPtr<FPCGEditor> PCGEditor = StaticCastSharedPtr<FPCGEditor>(GetHost()))
162   Вызывает PCGEditor->PushTabFactories(TabFactories)
163   Вызывает PCGEditor->PushTabFactories(ExtraTabFactories)
```

<a id="sym-584799"></a>

## FPCGEditorDefaultMode::PreDeactivateMode

Plugins/PCG/Source/PCGEditor/Private/PCGEditorDefaultMode.cpp, строка 167 · function

```
void FPCGEditorDefaultMode::PreDeactivateMode()
```

AST · строки 167–175

```
169 Если (TSharedPtr<FPCGEditor> PCGEditor = StaticCastSharedPtr<FPCGEditor>(GetHost()))
171   Вызывает PCGEditor->SaveEditedObjectState()
174 Вызывает FApplicationMode::PreDeactivateMode()
```

<a id="sym-584800"></a>

## FPCGEditorDefaultMode::PostActivateMode

Plugins/PCG/Source/PCGEditor/Private/PCGEditorDefaultMode.cpp, строка 177 · function

```
void FPCGEditorDefaultMode::PostActivateMode()
```

AST · строки 177–185

```
179 Вызывает FApplicationMode::PostActivateMode()
181 Если (TSharedPtr<FPCGEditor> PCGEditor = StaticCastSharedPtr<FPCGEditor>(GetHost()))
183   Вызывает PCGEditor->RestoreEditedObjectState()
```

<a id="sym-584801"></a>

## PCGEditorDefaultMode::GetTabLayout

Plugins/PCG/Source/PCGEditor/Private/PCGEditorDefaultMode.h, строка 15 · prototype

```
TSharedPtr<FTabManager::FLayout> PCGEditorDefaultMode::GetTabLayout()
```

[Разбор связанной реализации](symbols-0585.md#sym-584795)

<a id="sym-584802"></a>

## FPCGEditorDefaultMode::StaticName

Plugins/PCG/Source/PCGEditor/Private/PCGEditorDefaultMode.h, строка 21 · prototype

```
FName FPCGEditorDefaultMode::StaticName()
```

[Разбор связанной реализации](symbols-0585.md#sym-584797)

<a id="sym-584803"></a>

## FPCGEditorDefaultMode::FPCGEditorDefaultMode

Plugins/PCG/Source/PCGEditor/Private/PCGEditorDefaultMode.h, строка 23 · prototype

```
FPCGEditorDefaultMode::FPCGEditorDefaultMode(TSharedPtr<FPCGEditor> InPCGEditor)
```

[Разбор связанной реализации](symbols-0585.md#sym-584796)

<a id="sym-584804"></a>

## FPCGEditorDefaultMode::RegisterTabFactories

Plugins/PCG/Source/PCGEditor/Private/PCGEditorDefaultMode.h, строка 26 · prototype

```
void FPCGEditorDefaultMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0585.md#sym-584798)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-584805"></a>

## FPCGEditorDefaultMode::PreDeactivateMode

Plugins/PCG/Source/PCGEditor/Private/PCGEditorDefaultMode.h, строка 27 · prototype

```
void FPCGEditorDefaultMode::PreDeactivateMode()
```

[Разбор связанной реализации](symbols-0585.md#sym-584799)

<a id="sym-584806"></a>

## FPCGEditorDefaultMode::PostActivateMode

Plugins/PCG/Source/PCGEditor/Private/PCGEditorDefaultMode.h, строка 28 · prototype

```
void FPCGEditorDefaultMode::PostActivateMode()
```

[Разбор связанной реализации](symbols-0585.md#sym-584800)

<a id="sym-584807"></a>

## PCGEditorGraphUtils::GetInspectablePin

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 25 · function

```
void PCGEditorGraphUtils::GetInspectablePin(const UPCGNode * InNode,const UPCGPin * InPin,const UPCGNode * & OutNode,const UPCGPin * & OutPin)
```

AST · строки 25–48

```
27 Записывает в OutNode значение InNode
28 Записывает в OutPin значение InPin
31 Цикл с условием — while (OutPin && OutPin->IsOutputPin() && OutNode && OutNode->GetSettings() && OutNode->GetSettings()->IsA<UPCGRerouteSettings>())
35   Вызывает check(OutNode->GetInputPin(PCGPinConstants::DefaultInputLabel))
36   Объявляет — const TArray<TObjectPtr<UPCGEdge>>& Edges = OutNode->GetInputPin(PCGPinConstants::DefaultInputLabel)->Edges;
38   Если (Edges.Num() == 1)
40     Записывает в OutPin значение Edges[0]->InputPin
41     Записывает в OutNode значение OutPin->Node
43   Иначе
45     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-584808"></a>

## PCGEditorGraphUtils::GetPCGPinFromEdGraphPin

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 50 · function

```
UPCGPin * PCGEditorGraphUtils::GetPCGPinFromEdGraphPin(const UEdGraphPin * Pin)
```

AST · строки 50–56

```
52 Объявляет — UEdGraphNode* GraphNode = Pin ? Pin->GetOwningNodeUnchecked() : nullptr;
53 Объявляет — UPCGEditorGraphNodeBase* PCGGraphNode = GraphNode ? CastChecked<UPCGEditorGraphNodeBase>(GraphNode, ECastCheckedType::NullAllowed) : nullptr;
54 Объявляет — UPCGNode* PCGNode = PCGGraphNode ? PCGGraphNode->GetPCGNode() : nullptr;
55 Возвращает PCGNode ? (Pin->Direction == EGPD_Input ? PCGNode->GetInputPin(Pin->PinName) : PCGNode->GetOutputPin(Pin->PinName)) : nullptr
```

<a id="sym-584809"></a>

## UPCGEditorGraph::InitFromNodeGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 59 · function

```
void UPCGEditorGraph::InitFromNodeGraph(UPCGGraph * InPCGGraph)
```

AST · строки 59–68

```
61 Вызывает check(InPCGGraph && WeakPCGGraph.IsExplicitlyNull())
62 Записывает в WeakPCGGraph значение InPCGGraph
64 Вызывает InPCGGraph->OnGraphParametersChangedDelegate.AddUObject(this, &UPCGEditorGraph::OnGraphUserParametersChanged)
65 Вызывает InPCGGraph->OnGraphChangedDelegate.AddUObject(this, &UPCGEditorGraph::OnGraphChanged)
67 Вызывает ReconstructGraph()
```

<a id="sym-584810"></a>

## UPCGEditorGraph::ReconstructGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 70 · function

```
void UPCGEditorGraph::ReconstructGraph()
```

AST · строки 70–151

```
72 Объявляет — UPCGGraph* PCGGraph = GetPCGGraph();
73 Вызывает check(PCGGraph)
76 Если (!Nodes.IsEmpty())
78   Вызывает Modify()
80   Объявляет — TArray<TObjectPtr<class UEdGraphNode>> NodesCopy = Nodes;
81   Перебор — for (UEdGraphNode* Node : NodesCopy)
83     Вызывает RemoveNode(Node)
87 Объявляет — TMap<UPCGNode*, UPCGEditorGraphNodeBase*> NodeLookup;
88 Объявляет — constexpr bool bSelectNewNode = false;
90 Объявляет — auto ConstructNode = [this, &NodeLookup]<typename NodeType>(UPCGNode* PCGNode, TSubclassOf<NodeType> NodeClass = NodeType::StaticClass()) { check(PCGNode && NodeClass); if (!PCGNode->IsHidden()) { FGraphNodeCreator<NodeType> NodeCreator(*this); NodeType* GraphNode = NodeCreator.CreateNode(bSelectNewNode, NodeClass); GraphNode->Construct(PCGNode); NodeCreator.Finalize(); // Need to reset it there because Finalize will override the guid. GraphNode->InitNodeGuid(); NodeLookup.Add(PCGNode, GraphNode); } };
107 Вызывает ConstructNode.operator()<UPCGEditorGraphNodeInput>(PCGGraph->GetInputNode())
108 Вызывает ConstructNode.operator()<UPCGEditorGraphNodeOutput>(PCGGraph->GetOutputNode())
110 Перебор — for (UPCGNode* PCGNode : PCGGraph->GetNodes())
112   Если (!IsValid(PCGNode) || PCGNode->IsHidden())
114     Переходит к следующей итерации — continue;
118   Объявляет — const UPCGSettings* PCGSettings = PCGNode->GetSettings();
119   Объявляет — const TSubclassOf<UPCGEditorGraphNodeBase> PCGGraphNodeClass = PCGSettings ? GetGraphNodeClassFromPCGSettings(PCGSettings) : TSubclassOf<UPCGEditorGraphNodeBase>(UPCGEditorGraphNode::StaticClass());
124   Вызывает ConstructNode(PCGNode, PCGGraphNodeClass)
127 Перебор — for (const auto& NodeLookupIt : NodeLookup)
129   Объявляет — UPCGEditorGraphNodeBase* GraphNode = NodeLookupIt.Value;
130   Вызывает CreateLinks(GraphNode, /*bCreateInbound=*/false, /*bCreateOutbound=*/true, NodeLookup)
133 Перебор — for (const UObject* ExtraNode : PCGGraph->GetExtraEditorNodes())
135   Если (const UEdGraphNode* ExtraGraphNode = Cast<UEdGraphNode>(ExtraNode))
137     Объявляет — UEdGraphNode* NewNode = DuplicateObject(ExtraGraphNode, /*Outer=*/this);
138     Вызывает AddNode(NewNode, /*bIsUserAction=*/false, bSelectNewNode)
142 Перебор — for (const FPCGGraphCommentNodeData& CommentData : PCGGraph->GetCommentNodes())
144   Объявляет — UPCGEditorGraphNodeComment* NewNode = NewObject<UPCGEditorGraphNodeComment>(this, NAME_None, RF_Transactional);
145   Вызывает NewNode->InitializeFromNodeData(CommentData)
146   Вызывает AddNode(NewNode, /*bIsUserAction=*/false, bSelectNewNode)
150 Вызывает UpdateVisualizations(nullptr, nullptr)
```

<a id="sym-584811"></a>

## UPCGEditorGraph::BeginDestroy

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 153 · function

```
void UPCGEditorGraph::BeginDestroy()
```

AST · строки 153–164

```
155 Вызывает Super::BeginDestroy()
157 Вызывает SaveState()
159 Если (UPCGGraph* PCGGraph = GetPCGGraph())
161   Вызывает PCGGraph->OnGraphChangedDelegate.RemoveAll(this)
162   Вызывает PCGGraph->OnGraphParametersChangedDelegate.RemoveAll(this)
```

<a id="sym-584812"></a>

## UPCGEditorGraph::SaveState

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 166 · function

```
void UPCGEditorGraph::SaveState()
```

Передаёт управление ReplicateExtraNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает ReplicateExtraNodes()
```

<a id="sym-584813"></a>

## UPCGEditorGraph::CreateLinks

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 171 · function

```
void UPCGEditorGraph::CreateLinks(UPCGEditorGraphNodeBase * GraphNode,bool bCreateInbound,bool bCreateOutbound)
```

AST · строки 171–187

```
173 Вызывает check(GraphNode)
176 Объявляет — TMap<UPCGNode*, UPCGEditorGraphNodeBase*> PCGNodeToPCGEditorNodeMap;
177 Перебор — for (const TObjectPtr<UEdGraphNode>& EdGraphNode : Nodes)
179   Если (UPCGEditorGraphNodeBase* SomeGraphNode = Cast<UPCGEditorGraphNodeBase>(EdGraphNode))
181     Вызывает PCGNodeToPCGEditorNodeMap.Add(SomeGraphNode->GetPCGNode(), SomeGraphNode)
186 Вызывает CreateLinks(GraphNode, bCreateInbound, bCreateOutbound, PCGNodeToPCGEditorNodeMap)
```

<a id="sym-584814"></a>

## UPCGEditorGraph::ReplicateExtraNodes

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 189 · function

```
void UPCGEditorGraph::ReplicateExtraNodes() const
```

AST · строки 189–212

```
191 Если (UPCGGraph* PCGGraph = GetPCGGraph())
193   Объявляет — TArray<TObjectPtr<const UObject>> ExtraNodes;
194   Объявляет — TArray<FPCGGraphCommentNodeData> CommentData;
195   Перебор — for (const UEdGraphNode* GraphNode : Nodes)
197     Вызывает check(GraphNode)
198     Если (const UEdGraphNode_Comment* CommentNode = Cast<const UEdGraphNode_Comment>(GraphNode))
200       Вызывает CommentData.Emplace_GetRef().InitializeFromCommentNode(*CommentNode)
202     Иначе
202       Если (!GraphNode->IsA<UPCGEditorGraphNodeBase>())
204         Вызывает ExtraNodes.Add(GraphNode)
209   Вызывает PCGGraph->SetExtraEditorNodes(ExtraNodes)
210   Вызывает PCGGraph->SetCommentNodes(std::move(CommentData))
```

<a id="sym-584815"></a>

## UPCGEditorGraph::UpdateVisualizations

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 214 · function

```
void UPCGEditorGraph::UpdateVisualizations(IPCGGraphExecutionSource * PCGSourceBeingInspected,const FPCGStack * PCGStackBeingInspected)
```

AST · строки 214–231

```
216 Перебор — for (UEdGraphNode* EditorNode : Nodes)
218   Если (UPCGEditorGraphNodeBase* PCGEditorNode = Cast<UPCGEditorGraphNodeBase>(EditorNode))
220     Объявляет — EPCGChangeType ChangeType = EPCGChangeType::None;
221     Обновляет ChangeType операцией |= с PCGEditorNode->UpdateStructuralVisualization(PCGSourceBeingInspected, PCGStackBeingInspected)
222     Обновляет ChangeType операцией |= с PCGEditorNode->UpdateGPUVisualization(PCGSourceBeingInspected, PCGStackBeingInspected)
223     Обновляет ChangeType операцией |= с PCGEditorNode->UpdateOverrideVisualization(PCGSourceBeingInspected, PCGStackBeingInspected)
225     Если (ChangeType != EPCGChangeType::None)
227       Вызывает PCGEditorNode->ReconstructNode()
```

<a id="sym-584816"></a>

## UPCGEditorGraph::GetDisplayName

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 233 · function

```
FText UPCGEditorGraph::GetDisplayName() const
```

AST · строки 233–239

```
235 Объявляет — FGraphDisplayInfo DisplayInfo;
236 Вызывает GetSchema()->GetGraphDisplayInformation(*this, DisplayInfo)
238 Возвращает DisplayInfo.DisplayName
```

<a id="sym-584817"></a>

## UPCGEditorGraph::GetEditorNodeFromPCGNode

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 241 · function

```
const UPCGEditorGraphNodeBase * UPCGEditorGraph::GetEditorNodeFromPCGNode(const UPCGNode * InPCGNode) const
```

AST · строки 241–258

```
243 Если (ensure(InPCGNode))
245   Перебор — for (const UEdGraphNode* EdGraphNode : Nodes)
247     Если (const UPCGEditorGraphNodeBase* PCGEdGraphNode = Cast<UPCGEditorGraphNodeBase>(EdGraphNode))
249       Если (PCGEdGraphNode->GetPCGNode() == InPCGNode)
251         Возвращает PCGEdGraphNode
257 Возвращает nullptr
```

<a id="sym-584818"></a>

## UPCGEditorGraph::GetEditorNodeFromPCGNode

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 260 · function

```
UPCGEditorGraphNodeBase * UPCGEditorGraph::GetEditorNodeFromPCGNode(const UPCGNode * InPCGNode)
```

AST · строки 260–263

```
262 Возвращает const_cast<UPCGEditorGraphNodeBase*>(static_cast<const UPCGEditorGraph*>(this)->GetEditorNodeFromPCGNode(InPCGNode))
```

<a id="sym-584819"></a>

## UPCGEditorGraph::GetGraphNodeClassFromPCGSettings

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 265 · function

```
TSubclassOf<UPCGEditorGraphNodeBase> UPCGEditorGraph::GetGraphNodeClassFromPCGSettings(const UPCGSettings * Settings)
```

AST · строки 265–287

```
267 Если (Settings->IsA<UPCGNamedRerouteDeclarationSettings>())
269   Возвращает UPCGEditorGraphNodeNamedRerouteDeclaration::StaticClass()
271 Иначе
271   Если (Settings->IsA<UPCGNamedRerouteUsageSettings>())
273     Возвращает UPCGEditorGraphNodeNamedRerouteUsage::StaticClass()
275   Иначе
275     Если (Settings->IsA<UPCGRerouteSettings>())
277       Возвращает UPCGEditorGraphNodeReroute::StaticClass()
279     Иначе
279       Если (Settings->IsA<UPCGUserParameterGetSettings>())
281         Возвращает UPCGEditorGraphGetUserParameter::StaticClass()
283       Иначе
285         Возвращает UPCGEditorGraphNode::StaticClass()
```

<a id="sym-584820"></a>

## UPCGEditorGraph::CreateLinks

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 289 · function

```
void UPCGEditorGraph::CreateLinks(UPCGEditorGraphNodeBase * GraphNode,bool bCreateInbound,bool bCreateOutbound,const TMap<UPCGNode *,UPCGEditorGraphNodeBase * > & InPCGNodeToPCGEditorNodeMap)
```

AST · строки 289–417

```
291 Вызывает check(GraphNode)
292 Объявляет — const UPCGNode* PCGNode = GraphNode->GetPCGNode();
293 Вызывает check(PCGNode)
295 Если (bCreateInbound)
297   Перебор — for (UPCGPin* InputPin : PCGNode->GetInputPins())
299     Если (!InputPin || InputPin->Properties.bInvisiblePin)
301       Переходит к следующей итерации — continue;
304     Объявляет — UEdGraphPin* InPin = GraphNode->FindPin(InputPin->Properties.Label, EEdGraphPinDirection::EGPD_Input);
305     Если (!InPin)
307       Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid InputPin for %ls", *InputPin->Properties.Label.ToString())
308       Вызывает ensure(false)
309       Переходит к следующей итерации — continue;
312     Перебор — for (const UPCGEdge* InboundEdge : InputPin->Edges)
314       Если (!InboundEdge || !InboundEdge->IsValid())
316         Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid inbound edge for %ls", *InputPin->Properties.Label.ToString())
317         Вызывает ensure(false)
318         Переходит к следующей итерации — continue;
321       Объявляет — const UPCGNode* InboundNode = InboundEdge->InputPin ? InboundEdge->InputPin->Node : nullptr;
322       Если (!ensure(InboundNode))
324         Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid inbound node for %ls", *InputPin->Properties.Label.ToString())
325         Переходит к следующей итерации — continue;
328       Если (UPCGEditorGraphNodeBase* const* ConnectedGraphNode = InboundNode ? InPCGNodeToPCGEditorNodeMap.Find(InboundNode) : nullptr)
330         Если (UEdGraphPin* OutPin = (*ConnectedGraphNode)->FindPin(InboundEdge->InputPin->Properties.Label, EGPD_Output))
332           Вызывает OutPin->MakeLinkTo(InPin)
334         Иначе
336           Вызывает UE_LOGF(LogPCGEditor, Error, "Could not find inbound pin '%ls' to link to input pin '%ls' from node '%ls'", *InboundEdge->InputPin->Properties.Label.ToString(), *InputPin->Properties.Label.ToString(), *InboundNode->GetFName().ToString())
340           Вызывает ensure(false)
343       Иначе
362 Если (bCreateOutbound)
364   Перебор — for (UPCGPin* OutputPin : PCGNode->GetOutputPins())
366     Если (!OutputPin || OutputPin->Properties.bInvisiblePin)
368       Переходит к следующей итерации — continue;
371     Объявляет — UEdGraphPin* OutPin = GraphNode->FindPin(OutputPin->Properties.Label, EEdGraphPinDirection::EGPD_Output);
372     Если (!OutPin)
374       Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid OutputPin for %ls", *OutputPin->Properties.Label.ToString())
375       Вызывает ensure(false)
376       Переходит к следующей итерации — continue;
379     Перебор — for (const UPCGEdge* OutboundEdge : OutputPin->Edges)
381       Если (!OutboundEdge || !OutboundEdge->IsValid())
383         Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid outbound edge for %ls", *OutputPin->Properties.Label.ToString())
384         Вызывает ensure(false)
385         Переходит к следующей итерации — continue;
388       Объявляет — const UPCGNode* OutboundNode = OutboundEdge->OutputPin ? OutboundEdge->OutputPin->Node : nullptr;
389       Если (!ensure(OutboundNode))
391         Вызывает UE_LOGF(LogPCGEditor, Error, "Invalid outbound node for %ls", *OutputPin->Properties.Label.ToString())
392         Переходит к следующей итерации — continue;
395       Если (UPCGEditorGraphNodeBase* const* ConnectedGraphNode = OutboundNode ? InPCGNodeToPCGEditorNodeMap.Find(OutboundNode) : nullptr)
397         Если (UEdGraphPin* InPin = ConnectedGraphNode ? (*ConnectedGraphNode)->FindPin(OutboundEdge->OutputPin->Properties.Label, EGPD_Input) : nullptr)
399           Вызывает OutPin->MakeLinkTo(InPin)
401         Иначе
403           Вызывает UE_LOGF(LogPCGEditor, Error, "Could not find outbound pin '%ls' to link to input pin '%ls' on node '%ls'", *OutboundEdge->OutputPin->Properties.Label.ToString(), *OutputPin->Properties.Label.ToString(), *OutboundNode->GetFName().ToString())
407           Вызывает ensure(false)
410       Иначе
```

<a id="sym-584821"></a>

## UPCGEditorGraph::OnGraphChanged

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 419 · function

```
void UPCGEditorGraph::OnGraphChanged(UPCGGraphInterface * InGraph,EPCGChangeType ChangeType)
```

AST · строки 419–440

```
421 Объявляет — constexpr EPCGChangeType IgnoredChangeTypes = EPCGChangeType::Cosmetic | EPCGChangeType::Input | EPCGChangeType::ShaderSource | EPCGChangeType::GraphCustomization;
422 Если (!!(ChangeType & ~IgnoredChangeTypes))
424   Вызывает CachedEdgeUsedByExecution.Reset()
426   Перебор — for (UEdGraphNode* EdGraphNode : Nodes)
428     Если (UPCGEditorGraphNodeBase* PCGEditorNode = Cast<UPCGEditorGraphNodeBase>(EdGraphNode))
430       Вызывает PCGEditorNode->ClearPinColorCache()
435 Если (!!(ChangeType & EPCGChangeType::ExternalModification))
438   Вызывает ReconstructGraph()
```

<a id="sym-584822"></a>

## UPCGEditorGraph::OnGraphUserParametersChanged

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 442 · function

```
void UPCGEditorGraph::OnGraphUserParametersChanged(UPCGGraphInterface * InGraph,EPCGGraphParameterEvent ChangeType,FName ChangedPropertyName)
```

AST · строки 442–491

```
444 Объявляет — UPCGGraph* PCGGraph = GetPCGGraph();
445 Если (InGraph != PCGGraph)
447   Завершает вызов без значения
451 Объявляет — const bool bCheckForRemovedNodes = ChangeType == EPCGGraphParameterEvent::RemovedUnused || ChangeType == EPCGGraphParameterEvent::RemovedUsed || ChangeType == EPCGGraphParameterEvent::PropertyRenamed || ChangeType == EPCGGraphParameterEvent::PropertyTypeModified;
456 Если (!bCheckForRemovedNodes)
458   Завершает вызов без значения
462 Объявляет — TArray<UPCGEditorGraphNodeBase*> NodesToRemove;
463 Перебор — for (UEdGraphNode* EditorNode : Nodes)
465   Если (UPCGEditorGraphNodeBase* PCGEditorNode = Cast<UPCGEditorGraphNodeBase>(EditorNode))
467     Если (UPCGNode* PCGNode = PCGEditorNode->GetPCGNode())
469       Если (UPCGUserParameterGetSettings* Settings = Cast<UPCGUserParameterGetSettings>(PCGNode->GetSettings()))
471         Если (!PCGGraph->Contains(PCGNode))
473           Вызывает NodesToRemove.Add(PCGEditorNode)
480 Если (NodesToRemove.IsEmpty())
482   Завершает вызов без значения
485 Вызывает Modify()
487 Перебор — for (UPCGEditorGraphNodeBase* NodeToRemove : NodesToRemove)
489   Вызывает NodeToRemove->DestroyNode()
```

<a id="sym-584823"></a>

## UPCGEditorGraph::CanReceivePropertyBagDetailsDropOnGraphPin

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 493 · function

```
bool UPCGEditorGraph::CanReceivePropertyBagDetailsDropOnGraphPin(const UEdGraphPin * Pin) const
```

AST · строки 493–500

```
495 Объявляет — const UPCGPin* PCGPin = PCGEditorGraphUtils::GetPCGPinFromEdGraphPin(Pin);
496 Возвращает PCGPin && !PCGPin->IsOutputPin() && (PCGPin->EdgeCount() == 0 || PCGPin->AllowsMultipleConnections()) && PCGPin->IsDownstreamPinTypeCompatible(EPCGDataType::Param)
```

<a id="sym-584824"></a>

## UPCGEditorGraph::CanReceivePropertyBagDetailsDropOnGraphNode

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 502 · function

```
bool UPCGEditorGraph::CanReceivePropertyBagDetailsDropOnGraphNode(const UEdGraphNode * Node) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 502–506

```
505 Возвращает false
```

<a id="sym-584825"></a>

## UPCGEditorGraph::CanReceivePropertyBagDetailsDropOnGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 508 · function

```
bool UPCGEditorGraph::CanReceivePropertyBagDetailsDropOnGraph(const UEdGraph * Graph) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 508–512

```
511 Возвращает true
```

<a id="sym-584826"></a>

## UPCGEditorGraph::OnPropertyBagDetailsDropOnGraphPin

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 514 · function

```
FReply UPCGEditorGraph::OnPropertyBagDetailsDropOnGraphPin(const FPropertyBagPropertyDesc & PropertyDesc,UEdGraphPin * Pin,const FVector2f & GraphPosition) const
```

AST · строки 514–526

```
516 Объявляет — const UEdGraphNode* Node = Pin ? Pin->GetOwningNode() : nullptr;
517 Если (Node && Node->GetGraph() && PropertyDesc.ID.IsValid() && PropertyDesc.CachedProperty)
519   Объявляет — FPCGEditorGraphSchemaAction_NewGetParameterElement Action;
520   Записывает в Action.SettingsClass значение UPCGUserParameterGetSettings::StaticClass()
521   Записывает в Action.PropertyDesc значение PropertyDesc
522   Вызывает Action.PerformAction(Node->GetGraph(), Pin, GraphPosition, /*bSelectNewNode=*/true)
525 Возвращает FReply::Handled()
```

<a id="sym-584827"></a>

## UPCGEditorGraph::OnPropertyBagDetailsDropOnGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 528 · function

```
FReply UPCGEditorGraph::OnPropertyBagDetailsDropOnGraph(const FPropertyBagPropertyDesc & PropertyDesc,UEdGraph * Graph,const FVector2f & GraphPosition) const
```

AST · строки 528–539

```
530 Если (Graph && PropertyDesc.ID.IsValid() && PropertyDesc.CachedProperty)
532   Объявляет — FPCGEditorGraphSchemaAction_NewGetParameterElement Action;
533   Записывает в Action.SettingsClass значение UPCGUserParameterGetSettings::StaticClass()
534   Записывает в Action.PropertyDesc значение PropertyDesc
535   Вызывает Action.PerformAction(Graph, nullptr, GraphPosition, /*bSelectNewNode=*/true)
538 Возвращает FReply::Handled()
```

<a id="sym-584828"></a>

## UPCGEditorGraph::IsEdgeUsedByExecution

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.cpp, строка 541 · function

```
bool UPCGEditorGraph::IsEdgeUsedByExecution(const UPCGEdge * InEdge) const
```

AST · строки 541–554

```
543 Если (const bool* Cached = CachedEdgeUsedByExecution.Find(InEdge))
545   Возвращает *Cached
549 Объявляет — const UPCGNode* Node = InEdge && InEdge->OutputPin ? InEdge->OutputPin->Node : nullptr;
550 Объявляет — const bool bUsed = !Node || Node->IsEdgeUsedByNodeExecution(InEdge);
551 Вызывает CachedEdgeUsedByExecution.Add(InEdge, bUsed)
553 Возвращает bUsed
```

<a id="sym-584829"></a>

## PCGEditorGraphUtils::GetInspectablePin

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 23 · prototype

```
void PCGEditorGraphUtils::GetInspectablePin(const UPCGNode * InNode,const UPCGPin * InPin,const UPCGNode * & OutNode,const UPCGPin * & OutPin)
```

[Разбор связанной реализации](symbols-0585.md#sym-584807)

Комментарий исходника

```
Goes up the graph to the first non-reroute node it can, assuming it's properly connected.
```

<a id="sym-584830"></a>

## UPCGEditorGraph::BeginDestroy

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 33 · prototype

```
void UPCGEditorGraph::BeginDestroy()
```

[Разбор связанной реализации](symbols-0585.md#sym-584811)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-584831"></a>

## UPCGEditorGraph::InitFromNodeGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 37 · prototype

```
void UPCGEditorGraph::InitFromNodeGraph(UPCGGraph * InPCGGraph)
```

[Разбор связанной реализации](symbols-0585.md#sym-584809)

Комментарий исходника

```
Initialize the editor graph from a PCGGraph
```

<a id="sym-584832"></a>

## UPCGEditorGraph::ReconstructGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 40 · prototype

```
void UPCGEditorGraph::ReconstructGraph()
```

[Разбор связанной реализации](symbols-0585.md#sym-584810)

Комментарий исходника

```
If the underlying graph changed without UI interaction, use this function to reconstruct the UI elements.
```

<a id="sym-584833"></a>

## UPCGEditorGraph::SaveState

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 43 · prototype

```
void UPCGEditorGraph::SaveState()
```

[Разбор связанной реализации](symbols-0585.md#sym-584812)

Комментарий исходника

```
When the editor is closing
```

<a id="sym-584834"></a>

## UPCGEditorGraph::CreateLinks

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 46 · prototype

```
void UPCGEditorGraph::CreateLinks(UPCGEditorGraphNodeBase * InGraphNode,bool bCreateInbound,bool bCreateOutbound)
```

[Разбор связанной реализации](symbols-0585.md#sym-584813)

Комментарий исходника

```
Creates the links for a given node
```

<a id="sym-584835"></a>

## UPCGEditorGraph::ReplicateExtraNodes

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 49 · prototype

```
void UPCGEditorGraph::ReplicateExtraNodes() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584814)

Комментарий исходника

```
To be called everytime we need to replicate our extra nodes to the underlying PCGGraph
```

<a id="sym-584836"></a>

## UPCGEditorGraph::GetPCGGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 51 · function

```
UPCGGraph * UPCGEditorGraph::GetPCGGraph() const
```

Возвращает результат WeakPCGGraph.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает WeakPCGGraph.Get()
```

<a id="sym-584837"></a>

## UPCGEditorGraph::SetEditor

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 53 · function

```
void UPCGEditorGraph::SetEditor(TWeakPtr<FPCGEditor> InEditor)
```

Выполняет присваивание PCGEditor из InEditor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в PCGEditor значение InEditor
```

<a id="sym-584838"></a>

## UPCGEditorGraph::GetEditor

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 54 · function

```
TWeakPtr<FPCGEditor> UPCGEditorGraph::GetEditor() const
```

AST · строки 54–54

```
54 Возвращает PCGEditor
```

<a id="sym-584839"></a>

## UPCGEditorGraph::GetDisplayName

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 56 · prototype

```
FText UPCGEditorGraph::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0585.md#sym-584816)

<a id="sym-584840"></a>

## UPCGEditorGraph::UpdateVisualizations

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 59 · prototype

```
void UPCGEditorGraph::UpdateVisualizations(IPCGGraphExecutionSource * PCGSourceBeingInspected,const FPCGStack * PCGStackBeingInspected)
```

[Разбор связанной реализации](symbols-0585.md#sym-584815)

Комментарий исходника

```
Updates the grid size visualization in the editor.
```

<a id="sym-584841"></a>

## UPCGEditorGraph::GetEditorNodeFromPCGNode

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 62 · prototype

```
const UPCGEditorGraphNodeBase * UPCGEditorGraph::GetEditorNodeFromPCGNode(const UPCGNode * InPCGNode) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584817)

Комментарий исходника

```
Returns the PCG editor graph node corresponding to the given PCG node.
```

<a id="sym-584842"></a>

## UPCGEditorGraph::GetEditorNodeFromPCGNode

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 63 · prototype

```
UPCGEditorGraphNodeBase * UPCGEditorGraph::GetEditorNodeFromPCGNode(const UPCGNode * InPCGNode)
```

[Разбор связанной реализации](symbols-0585.md#sym-584818)

<a id="sym-584843"></a>

## UPCGEditorGraph::IsEdgeUsedByExecution

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 66 · prototype

```
bool UPCGEditorGraph::IsEdgeUsedByExecution(const UPCGEdge * InEdge) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584828)

Комментарий исходника

```
Returns whether the edge is used by the downstream node's execution. Cached per graph change.
```

<a id="sym-584844"></a>

## UPCGEditorGraph::GetGraphNodeClassFromPCGSettings

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 69 · prototype

```
TSubclassOf<UPCGEditorGraphNodeBase> UPCGEditorGraph::GetGraphNodeClassFromPCGSettings(const UPCGSettings * Settings)
```

[Разбор связанной реализации](symbols-0585.md#sym-584819)

Комментарий исходника

```
Returns the PCG Editor Graph Node that should be spawned from any given PCG Settings.
```

<a id="sym-584845"></a>

## UPCGEditorGraph::CreateLinks

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 72 · prototype

```
void UPCGEditorGraph::CreateLinks(UPCGEditorGraphNodeBase * InGraphNode,bool bCreateInbound,bool bCreateOutbound,const TMap<UPCGNode *,UPCGEditorGraphNodeBase * > & InPCGNodeToPCGEditorNodeMap)
```

[Разбор связанной реализации](symbols-0585.md#sym-584820)

<a id="sym-584846"></a>

## UPCGEditorGraph::OnGraphChanged

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 74 · prototype

```
void UPCGEditorGraph::OnGraphChanged(UPCGGraphInterface * InGraph,EPCGChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0585.md#sym-584821)

<a id="sym-584847"></a>

## UPCGEditorGraph::OnGraphUserParametersChanged

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 75 · prototype

```
void UPCGEditorGraph::OnGraphUserParametersChanged(UPCGGraphInterface * InGraph,EPCGGraphParameterEvent ChangeType,FName ChangedPropertyName)
```

[Разбор связанной реализации](symbols-0585.md#sym-584822)

<a id="sym-584848"></a>

## UPCGEditorGraph::CanReceivePropertyBagDetailsDropOnGraphPin

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 78 · prototype

```
bool UPCGEditorGraph::CanReceivePropertyBagDetailsDropOnGraphPin(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584823)

Комментарий исходника

```
~Begin IPropertyBagEdGraph interface
```

<a id="sym-584849"></a>

## UPCGEditorGraph::CanReceivePropertyBagDetailsDropOnGraphNode

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 79 · prototype

```
bool UPCGEditorGraph::CanReceivePropertyBagDetailsDropOnGraphNode(const UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584824)

<a id="sym-584850"></a>

## UPCGEditorGraph::CanReceivePropertyBagDetailsDropOnGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 80 · prototype

```
bool UPCGEditorGraph::CanReceivePropertyBagDetailsDropOnGraph(const UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584825)

<a id="sym-584851"></a>

## UPCGEditorGraph::OnPropertyBagDetailsDropOnGraphPin

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 81 · prototype

```
FReply UPCGEditorGraph::OnPropertyBagDetailsDropOnGraphPin(const FPropertyBagPropertyDesc & PropertyDesc,UEdGraphPin * Pin,const FVector2f & GraphPosition) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584826)

<a id="sym-584852"></a>

## UPCGEditorGraph::OnPropertyBagDetailsDropOnGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditorGraph.h, строка 82 · prototype

```
FReply UPCGEditorGraph::OnPropertyBagDetailsDropOnGraph(const FPropertyBagPropertyDesc & PropertyDesc,UEdGraph * Graph,const FVector2f & GraphPosition) const
```

[Разбор связанной реализации](symbols-0585.md#sym-584827)

<a id="sym-584853"></a>

## PCGEditorMenuUtils::CreatePCGSection

Plugins/PCG/Source/PCGEditor/Private/PCGEditorMenuUtils.cpp, строка 16 · function

```
FToolMenuSection & PCGEditorMenuUtils::CreatePCGSection(UToolMenu * Menu)
```

Границы Ctags · строки 16–27

```
18 Объявляет — const FName LevelSectionName = TEXT("PCG");
19 Объявляет — FToolMenuSection* SectionPtr = Menu->FindSection(LevelSectionName);
20 Если (!SectionPtr)
22   Записывает в SectionPtr значение &(Menu->AddSection(LevelSectionName, LOCTEXT("PCGSectionLabel", "Procedural (PCG)")))
25 Объявляет — FToolMenuSection& Section = *SectionPtr;
26 Возвращает Section
```

<a id="sym-584854"></a>

## PCGEditorMenuUtils::CreateOrUpdatePCGAssetFromMenu

Plugins/PCG/Source/PCGEditor/Private/PCGEditorMenuUtils.cpp, строка 29 · function

```
void PCGEditorMenuUtils::CreateOrUpdatePCGAssetFromMenu(UToolMenu * Menu,TArray<FAssetData> & InAssets)
```

AST · строки 29–88

```
31 Объявляет — TArray<FAssetData> TempWorldAssets;
32 Объявляет — TArray<FAssetData> TempPCGAssets;
34 Перебор — for (const FAssetData& Asset : InAssets)
36   Если (Asset.IsInstanceOf<UWorld>())
38     Вызывает TempWorldAssets.Add(Asset)
41   Если (Asset.IsInstanceOf<UPCGDataAsset>())
43     Вызывает TempPCGAssets.Add(Asset)
47 Если (TempWorldAssets.IsEmpty() && TempPCGAssets.IsEmpty())
49   Завершает вызов без значения
52 Объявляет — FToolMenuSection& Section = CreatePCGSection(Menu);
54 Если (!TempWorldAssets.IsEmpty())
56   Объявляет — FToolUIAction UIAction;
57   Вызывает UIAction.ExecuteAction.BindLambda([WorldAssets = MoveTemp(TempWorldAssets)](const FToolMenuContext& MenuContext) { FScopedSlowTask SlowTask(0.0f, LOCTEXT("CreateOrUpdatePCGAssetsInProgress", "Creating PCG Assets from Level(s)...")); UPCGLevelToAsset::CreateOrUpdatePCGAssets(WorldAssets); })
63   Вызывает Section.AddMenuEntry( "CreatePCGAssetFromMenu", LOCTEXT("CreatePCGAssetFromMenu", "Create PCG Assets from Level(s)"), TAttribute<FText>(), FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "ClassIcon.PCGDataAsset"), UIAction)
71 Если (!TempPCGAssets.IsEmpty())
73   Объявляет — FToolUIAction UIAction;
74   Вызывает UIAction.ExecuteAction.BindLambda([PCGAssets = MoveTemp(TempPCGAssets)](const FToolMenuContext& MenuContext) { FScopedSlowTask SlowTask(0.0f, LOCTEXT("UpdatePCGAssetsInProgress", "Updating PCG Assets...")); UPCGAssetExporterUtils::UpdateAssets(PCGAssets); })
80   Вызывает Section.AddMenuEntry( "UpdatePCGAssetFromMenu", LOCTEXT("UpdatePCGAssetFromMenu", "Update PCG Assets"), TAttribute<FText>(), FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "ClassIcon.PCGDataAsset"), UIAction)
```

<a id="sym-584855"></a>

## PCGEditorMenuUtils::CreateOrUpdatePCGAssetFromMenu::__anon14ead7110102

Plugins/PCG/Source/PCGEditor/Private/PCGEditorMenuUtils.cpp, строка 58 · function

```
PCGEditorMenuUtils::CreateOrUpdatePCGAssetFromMenu::__anon14ead7110102(const FToolMenuContext& MenuContext)
```

Лямбда AST · строки 58–61

```
57 Захват лямбды — [WorldAssets = MoveTemp(TempWorldAssets)]
59 Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("CreateOrUpdatePCGAssetsInProgress", "Creating PCG Assets from Level(s)..."));
60 Вызывает UPCGLevelToAsset::CreateOrUpdatePCGAssets(WorldAssets)
```

<a id="sym-584856"></a>

## PCGEditorMenuUtils::CreateOrUpdatePCGAssetFromMenu::__anon14ead7110202

Plugins/PCG/Source/PCGEditor/Private/PCGEditorMenuUtils.cpp, строка 75 · function

```
PCGEditorMenuUtils::CreateOrUpdatePCGAssetFromMenu::__anon14ead7110202(const FToolMenuContext& MenuContext)
```

Лямбда AST · строки 75–78

```
74 Захват лямбды — [PCGAssets = MoveTemp(TempPCGAssets)]
76 Объявляет — FScopedSlowTask SlowTask(0.0f, LOCTEXT("UpdatePCGAssetsInProgress", "Updating PCG Assets..."));
77 Вызывает UPCGAssetExporterUtils::UpdateAssets(PCGAssets)
```

<a id="sym-584857"></a>

## FPCGEditorModule::StartupModule

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 137 · function

```
void FPCGEditorModule::StartupModule()
```

AST · строки 137–188

```
139 Вызывает RegisterDetailsCustomizations()
140 Вызывает RegisterSettings()
141 Вызывает RegisterPCGDataVisualizations()
142 Вызывает RegisterDeltaVisualizations()
143 Вызывает RegisterDeltaViewportExtensions()
144 Вызывает RegisterPinColorAndIcons()
145 Вызывает RegisterTrackerFactories()
147 Записывает в LoadDataAssetChangeTracker значение MakeUnique<FPCGLoadDataAssetChangeTracker>()
149 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FPCGEditorModule::RegisterMenuExtensions))
151 Вызывает FPCGEditorStyle::Register()
152 Вызывает FPCGEditorCommands::Register()
153 Вызывает FPCGEditorSpawnNodeCommands::Register()
155 Вызывает FEditorDelegates::OnEditorInitialized.AddRaw(this, &FPCGEditorModule::OnEditorInitialized)
157 Вызывает FPCGCodeEditorTextBoxCommands::Register()
159 Вызывает UPCGEditorMode::RegisterEditorMode()
161 Записывает в GraphNodeFactory значение MakeShareable(new FPCGEditorGraphNodeFactory())
162 Вызывает FEdGraphUtilities::RegisterVisualNodeFactory(GraphNodeFactory)
164 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
165 Если (TSharedPtr<ILevelEditor> FirstLevelEditor = LevelEditorModule.GetFirstLevelEditor())
167   Вызывает OnLevelEditorCreated(FirstLevelEditor)
169 Иначе
171   Вызывает LevelEditorModule.OnLevelEditorCreated().AddRaw(this, &FPCGEditorModule::OnLevelEditorCreated)
174 Вызывает FEditorBuildUtils::RegisterCustomBuildType(PCGEditorModule::PCGBuildType, FCanDoEditorBuildDelegate::CreateStatic(&UPCGWorldPartitionBuilder::CanBuild), FDoEditorBuildDelegate::CreateStatic(&UPCGWorldPartitionBuilder::Build), /*BuildAllExtensionPoint*/NAME_None, /*MenuEntryLabel*/LOCTEXT("BuildPCG", "Build PCG"), /*MenuSectionLabel*/LOCTEXT("PCG", "PCG"), /*bExternalProcess*/true)
182 Вызывает IPCGEditorModule::SetEditorModule(this)
184 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FPCGEditorModule::OnPostEngineInit)
187 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FPCGEditorModule::OnPreExit)
```

<a id="sym-584858"></a>

## FPCGEditorModule::ShutdownModule

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 190 · function

```
void FPCGEditorModule::ShutdownModule()
```

AST · строки 190–251

```
192 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
194 Вызывает IPCGEditorModule::SetEditorModule(nullptr)
196 Вызывает LoadDataAssetChangeTracker.Reset()
198 Вызывает ManualEditPanelManager.Reset()
200 Вызывает UnregisterTrackerFactories()
201 Вызывает UnregisterDeltaViewportExtensions()
202 Вызывает UnregisterDeltaVisualizations()
203 Вызывает UnregisterPCGDataVisualizations()
204 Вызывает UnregisterSettings()
205 Вызывает UnregisterDetailsCustomizations()
206 Вызывает UnregisterMenuExtensions()
208 Вызывает UPCGEditorMode::UnregisterEditorMode()
210 Вызывает FPCGCodeEditorTextBoxCommands::Unregister()
211 Вызывает FPCGEditorSpawnNodeCommands::Unregister()
212 Вызывает FPCGEditorCommands::Unregister()
213 Вызывает FPCGEditorStyle::Unregister()
215 Вызывает FPCGAssetEditorToolRegistry::TearDown()
217 Вызывает FEdGraphUtilities::UnregisterVisualNodeFactory(GraphNodeFactory)
219 Если (GEditor)
221   Вызывает GEditor->ActorFactories.RemoveAll([](const UActorFactory* ActorFactory) { return ActorFactory->IsA<UPCGVolumeFactory>(); })
223   Вызывает GEditor->ShouldDisableCPUThrottlingDelegates.RemoveAll([this](const UEditorEngine::FShouldDisableCPUThrottling& Delegate) { return Delegate.GetHandle() == ShouldDisableCPUThrottlingDelegateHandle; })
228   Вызывает GEditor->OnSceneMaterialsModifiedEvent().RemoveAll(this)
231 Если (GUnrealEd)
233   Перебор — for (const FName& Name : VisualizersToUnregisterOnShutdown)
235     Вызывает GUnrealEd->UnregisterComponentVisualizer(Name)
237   Вызывает VisualizersToUnregisterOnShutdown.Empty()
240 Если (FModuleManager::Get().IsModuleLoaded("LevelEditor"))
242   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
243   Вызывает LevelEditorModule.OnLevelEditorCreated().RemoveAll(this)
246 Вызывает FEditorBuildUtils::UnregisterCustomBuildType(PCGEditorModule::PCGBuildType)
248 Вызывает FEditorDelegates::OnEditorInitialized.RemoveAll(this)
250 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
```

<a id="sym-584859"></a>

## FPCGEditorModule::ShutdownModule::__anon81601d310102

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 221 · function

```
FPCGEditorModule::ShutdownModule::__anon81601d310102(const UActorFactory* ActorFactory)
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — []
221 Возвращает ActorFactory->IsA<UPCGVolumeFactory>()
```

<a id="sym-584860"></a>

## FPCGEditorModule::ShutdownModule::__anon81601d310202

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 224 · function

```
FPCGEditorModule::ShutdownModule::__anon81601d310202(const UEditorEngine::FShouldDisableCPUThrottling& Delegate)
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [this]
225 Возвращает Delegate.GetHandle() == ShouldDisableCPUThrottlingDelegateHandle
```

<a id="sym-584861"></a>

## FPCGEditorModule::ExtendShowFlagsMenu

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 253 · function

```
void FPCGEditorModule::ExtendShowFlagsMenu()
```

AST · строки 253–305

```
255 Вызывает check(GEditor)
257 Объявляет — UToolMenu* const Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.ViewportToolbar.Show");
258 Если (!Menu)
260   Завершает вызов без значения
263 Объявляет — FToolMenuSection& AllShowFlagsSection = Menu->FindOrAddSection("AllShowFlags");
265 Вызывает AllShowFlagsSection.AddEntry(FToolMenuEntry::InitSubMenu( "ShowFlagsPCG", LOCTEXT("ShowFlagsPCGMenu", "PCG"), LOCTEXT("ShowFlagsPCGMenu_ToolTip", "PCG Specific show flags"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) { TSharedPtr<::SLevelViewport> Viewport = ULevelViewportContext::GetLevelViewport(Submenu); if (!Viewport) { return; } if (!Viewport->GetWorld()) { return; } { FToolMenuSection& Section = Submenu->AddSection("ShowFlagsRuntimePCG", LOCTEXT("ShowFlagsRuntimePCGLabel", "Runtime")); auto CreateTreatViewportAsGenerationSourceWidget = []() { return SNew(SEnumComboBox, StaticEnum<EPCGTreatViewportAsGenerationSource>()) .CurrentValue_Static(&FPCGEditorModule::GetTreatEditorViewportAsGenerationSourceValue) .OnEnumSelectionChanged_Static(&FPCGEditorModule::OnTreatEditorViewportAsGenerationSourceValueChanged); }; FToolMenuEntry TreatEditorViewportAsGenerationSourceMenuEntry = FToolMenuEntry::InitWidget( "TreatEditorViewportAsGenerationSource", CreateTreatViewportAsGenerationSourceWidget(), LOCTEXT("TreatEditorViewportAsGenerationSourceLabel", "Treat Editor Viewport as Generation Source") ); Section.AddEntry(TreatEditorViewportAsGenerationSourceMenuEntry); } } ), false, FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.EditorIcon") ))
```

<a id="sym-584862"></a>

## FPCGEditorModule::ExtendShowFlagsMenu::__anon81601d310302

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 271 · function

```
FPCGEditorModule::ExtendShowFlagsMenu::__anon81601d310302(UToolMenu* Submenu)
```

Лямбда AST · строки 271–300

```
270 Захват лямбды — []
272 Объявляет — TSharedPtr<::SLevelViewport> Viewport = ULevelViewportContext::GetLevelViewport(Submenu);
273 Если (!Viewport)
275   Завершает вызов без значения
278 Если (!Viewport->GetWorld())
280   Завершает вызов без значения
284 Объявляет — FToolMenuSection& Section = Submenu->AddSection("ShowFlagsRuntimePCG", LOCTEXT("ShowFlagsRuntimePCGLabel", "Runtime"));
286 Объявляет — auto CreateTreatViewportAsGenerationSourceWidget = []() { return SNew(SEnumComboBox, StaticEnum<EPCGTreatViewportAsGenerationSource>()) .CurrentValue_Static(&FPCGEditorModule::GetTreatEditorViewportAsGenerationSourceValue) .OnEnumSelectionChanged_Static(&FPCGEditorModule::OnTreatEditorViewportAsGenerationSourceValueChanged); };
293 Объявляет — FToolMenuEntry TreatEditorViewportAsGenerationSourceMenuEntry = FToolMenuEntry::InitWidget( "TreatEditorViewportAsGenerationSource", CreateTreatViewportAsGenerationSourceWidget(), LOCTEXT("TreatEditorViewportAsGenerationSourceLabel", "Treat Editor Viewport as Generation Source") );
298 Вызывает Section.AddEntry(TreatEditorViewportAsGenerationSourceMenuEntry)
```

<a id="sym-584863"></a>

## FPCGEditorModule::ExtendShowFlagsMenu::__anon81601d310302::__anon81601d310402

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 287 · function

```
FPCGEditorModule::ExtendShowFlagsMenu::__anon81601d310302::__anon81601d310402()
```

Лямбда AST · строки 287–291

```
286 Захват лямбды — []
288 Возвращает SNew(SEnumComboBox, StaticEnum<EPCGTreatViewportAsGenerationSource>()) .CurrentValue_Static(&FPCGEditorModule::GetTreatEditorViewportAsGenerationSourceValue) .OnEnumSelectionChanged_Static(&FPCGEditorModule::OnTreatEditorViewportAsGenerationSourceValueChanged)
```

<a id="sym-584864"></a>

## FPCGEditorModule::GetTreatEditorViewportAsGenerationSourceValue

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 307 · function

```
int32 FPCGEditorModule::GetTreatEditorViewportAsGenerationSourceValue()
```

AST · строки 307–315

```
309 Объявляет — EPCGTreatViewportAsGenerationSource Value = EPCGTreatViewportAsGenerationSource::PCGWorldActor;
310 Если (const UPCGEditorSettings* EditorSettings = GetDefault<UPCGEditorSettings>())
312   Записывает в Value значение EditorSettings->TreatViewportAsGenerationSource
314 Возвращает (int32)Value
```

<a id="sym-584865"></a>

## FPCGEditorModule::OnTreatEditorViewportAsGenerationSourceValueChanged

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 317 · function

```
void FPCGEditorModule::OnTreatEditorViewportAsGenerationSourceValueChanged(int32 Value,ESelectInfo::Type SelectInfo)
```

AST · строки 317–325

```
319 Объявляет — EPCGTreatViewportAsGenerationSource NewValue = static_cast<EPCGTreatViewportAsGenerationSource>(Value);
320 Если (UPCGEditorSettings* EditorSettings = GetMutableDefault<UPCGEditorSettings>())
322   Записывает в EditorSettings->TreatViewportAsGenerationSource значение NewValue
323   Вызывает EditorSettings->SaveConfig()
```

<a id="sym-584866"></a>

## FPCGEditorModule::OnLevelEditorCreated

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 327 · function

```
void FPCGEditorModule::OnLevelEditorCreated(TSharedPtr<ILevelEditor> InLevelEditor)
```

AST · строки 327–349

```
329 Если (GEditor)
332   Вызывает check(GEditor->ActorFactories.FindItemByClass<UPCGVolumeFactory>())
334   Если (!IsRunningCommandlet())
336     Вызывает GEditor->ShouldDisableCPUThrottlingDelegates.Add(UEditorEngine::FShouldDisableCPUThrottling::CreateRaw(this, &FPCGEditorModule::ShouldDisableCPUThrottling))
337     Записывает в ShouldDisableCPUThrottlingDelegateHandle значение GEditor->ShouldDisableCPUThrottlingDelegates.Last().GetHandle()
340   Вызывает GEditor->OnSceneMaterialsModifiedEvent().AddRaw(this, &FPCGEditorModule::OnSceneMaterialsModified)
342   Вызывает ExtendShowFlagsMenu()
344   Если (!IsRunningCommandlet())
346     Записывает в ManualEditPanelManager значение MakeUnique<FPCGManualEditPanelManager>()
```

<a id="sym-584867"></a>

## FPCGEditorModule::ShouldDisableCPUThrottling

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 351 · function

```
bool FPCGEditorModule::ShouldDisableCPUThrottling()
```

AST · строки 351–362

```
353 Если (const UPCGEditorSettings* EditorSettings = GetDefault<UPCGEditorSettings>(); EditorSettings && EditorSettings->bDisableCPUThrottlingDuringGraphExecution)
355   Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
357     Возвращает PCGSubsystem->IsAnyGraphCurrentlyExecuting()
361 Возвращает false
```

<a id="sym-584868"></a>

## FPCGEditorModule::ShouldTreatViewportAsGenerationSourceInternal

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 364 · function

```
bool FPCGEditorModule::ShouldTreatViewportAsGenerationSourceInternal(const APCGWorldActor * InPCGWorldActor) const
```

AST · строки 364–386

```
366 Объявляет — EPCGTreatViewportAsGenerationSource Value = EPCGTreatViewportAsGenerationSource::PCGWorldActor;
368 Если (const UPCGEditorSettings* EditorSettings = GetDefault<UPCGEditorSettings>())
370   Записывает в Value значение EditorSettings->TreatViewportAsGenerationSource
373 Выбор ветви — switch (Value)
375   Ветка EPCGTreatViewportAsGenerationSource::PCGWorldActor
376     Возвращает InPCGWorldActor && InPCGWorldActor->bTreatEditorViewportAsGenerationSource
377   Ветка EPCGTreatViewportAsGenerationSource::Always
378     Возвращает true
379   Ветка EPCGTreatViewportAsGenerationSource::Never
380     Возвращает false
381   Ветка default
382     Вызывает check(false)
385 Возвращает false
```

<a id="sym-584869"></a>

## FPCGEditorModule::OnEditorInitialized

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 388 · function

```
void FPCGEditorModule::OnEditorInitialized(double Duration)
```

AST · строки 388–409

```
390 Объявляет — TArray<UClass*> DerivedToolClasses;
391 Вызывает GetDerivedClasses(UPCGAssetEditorInteractiveTool::StaticClass(), DerivedToolClasses, /*bRecursive=*/true)
393 Объявляет — FPCGAssetEditorToolRegistry& ToolRegistry = FPCGAssetEditorToolRegistry::Get();
394 Перебор — for (UClass* ToolClass : DerivedToolClasses)
396   Если (ToolClass->HasAnyClassFlags(CLASS_Abstract))
398     Переходит к следующей итерации — continue;
400   Объявляет — const UPCGAssetEditorInteractiveTool* ToolCDO = ToolClass->GetDefaultObject<UPCGAssetEditorInteractiveTool>();
401   Перебор — for (UClass* SettingsClass : ToolCDO->GetSupportedSettingsClasses())
403     Если (SettingsClass)
405       Вызывает ToolRegistry.RegisterTool(SettingsClass, ToolClass)
```

<a id="sym-584870"></a>

## FPCGEditorModule::OnPostEngineInit

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 411 · function

```
void FPCGEditorModule::OnPostEngineInit()
```

AST · строки 411–416

```
413 Объявляет — FComponentVisualizersModule& VisualisersModule = FModuleManager::LoadModuleChecked<FComponentVisualizersModule>("ComponentVisualizers");
414 Вызывает VisualisersModule.RegisterComponentVisualizer(UPCGComponent::StaticClass()->GetFName(), MakeShared<FPCGComponentVisualizer>())
415 Вызывает VisualizersToUnregisterOnShutdown.Add(UPCGComponent::StaticClass()->GetFName())
```

<a id="sym-584871"></a>

## FPCGEditorModule::OnPreExit

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 418 · function

```
void FPCGEditorModule::OnPreExit()
```

Передаёт управление UnregisterPinColorAndIcons без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 418–421

```
420 Вызывает UnregisterPinColorAndIcons()
```

<a id="sym-584872"></a>

## FPCGEditorModule::UpdateManualEditPanelVisibility

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 423 · function

```
void FPCGEditorModule::UpdateManualEditPanelVisibility()
```

AST · строки 423–429

```
425 Если (ManualEditPanelManager)
427   Вызывает ManualEditPanelManager->UpdateManualEditPanelVisibility()
```

<a id="sym-584873"></a>

## FPCGEditorModule::GetManualEditPanel

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 431 · function

```
TSharedPtr<SPCGManualEditPanel> FPCGEditorModule::GetManualEditPanel() const
```

AST · строки 431–434

```
433 Возвращает ManualEditPanelManager ? ManualEditPanelManager->GetManualEditPanel() : nullptr
```

<a id="sym-584874"></a>

## FPCGEditorModule::OnSceneMaterialsModified

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 436 · function

```
void FPCGEditorModule::OnSceneMaterialsModified()
```

AST · строки 436–443

```
439 Если (UPCGSubsystem* Subsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
441   Вызывает Subsystem->DirtyRuntimeGenExecutionSources(EPCGChangeType::None, ERuntimeGenRefreshReason::RenderStateRefresh)
```

<a id="sym-584875"></a>

## FPCGEditorModule::SupportsDynamicReloading

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 445 · function

```
bool FPCGEditorModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 445–448

```
447 Возвращает true
```

<a id="sym-584876"></a>

## FPCGEditorModule::CreateProgressNotification

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 450 · function

```
TWeakPtr<IPCGEditorProgressNotification> FPCGEditorModule::CreateProgressNotification(const FTextFormat & TextFormat,bool bCanCancel)
```

AST · строки 450–460

```
452 Если (!FSlateNotificationManager::Get().AreNotificationsAllowed())
454   Возвращает nullptr
457 Объявляет — TSharedPtr<IPCGEditorProgressNotification> NewNotification = MakeShared<FPCGEditorProgressNotification>(TextFormat, bCanCancel);
458 Вызывает ActiveNotifications.Add(NewNotification)
459 Возвращает NewNotification.ToWeakPtr()
```

<a id="sym-584877"></a>

## FPCGEditorModule::ReleaseProgressNotification

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 462 · function

```
void FPCGEditorModule::ReleaseProgressNotification(TWeakPtr<IPCGEditorProgressNotification> InNotification)
```

AST · строки 462–471

```
464 Если (InNotification.IsValid())
466   Если (TSharedPtr<IPCGEditorProgressNotification> SharedPtr = InNotification.Pin(); ActiveNotifications.Contains(SharedPtr))
468     Вызывает ActiveNotifications.Remove(SharedPtr)
```

<a id="sym-584878"></a>

## FPCGEditorModule::SetOutlinerUIRefreshDelay

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 473 · function

```
void FPCGEditorModule::SetOutlinerUIRefreshDelay(float InDelay)
```

AST · строки 473–488

```
475 Объявляет — TWeakPtr<class ILevelEditor> LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor")).GetLevelEditorInstance();
476 Если (LevelEditor.IsValid())
478   Объявляет — TArray<TWeakPtr<class ISceneOutliner>> SceneOutlinerPtrs = LevelEditor.Pin()->GetAllSceneOutliners();
480   Перебор — for (TWeakPtr<class ISceneOutliner> SceneOutlinerPtr : SceneOutlinerPtrs)
482     Если (TSharedPtr<class ISceneOutliner> SceneOutlinerPin = SceneOutlinerPtr.Pin())
484       Вызывает SceneOutlinerPin->SetNextUIRefreshDelay(InDelay)
```

<a id="sym-584879"></a>

## FPCGEditorModule::CanSelectPartitionActors

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 490 · function

```
bool FPCGEditorModule::CanSelectPartitionActors() const
```

AST · строки 490–493

```
492 Возвращает GetDefault<UPCGEditorSettings>()->bCanSelectPartitionActors
```

<a id="sym-584880"></a>

## FPCGEditorModule::SetPermissionMode

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 495 · function

```
void FPCGEditorModule::SetPermissionMode(EPCGEditorPermissionMode InPermissionMode)
```

AST · строки 495–504

```
497 Если (InPermissionMode == PermissionMode)
499   Завершает вызов без значения
502 Записывает в PermissionMode значение InPermissionMode
503 Вызывает PermissionModeChangedEvent.Broadcast(PermissionMode)
```

<a id="sym-584881"></a>

## FPCGEditorModule::TransferPropertyBagMetadataIntoHierarchy

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 506 · function

```
void FPCGEditorModule::TransferPropertyBagMetadataIntoHierarchy(UPCGGraph * Graph) const
```

AST · строки 506–514

```
508 Если (!Graph || !Graph->UserParameterHierarchyRoot || !Graph->UserParameterHierarchyRoot->IsA<UPropertyBagHierarchyRoot>())
510   Завершает вызов без значения
513 Вызывает GetDefault<UPCGGraphParametersSchema>()->TransferPropertyBagMetadataIntoHierarchy(Graph->UserParameters, *Cast<UPropertyBagHierarchyRoot>(Graph->UserParameterHierarchyRoot))
```

<a id="sym-584882"></a>

## FPCGEditorModule::CreatePropertyBagHierarchyRootObject

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 516 · function

```
UObject * FPCGEditorModule::CreatePropertyBagHierarchyRootObject(UPCGGraph * Graph) const
```

AST · строки 516–519

```
518 Возвращает NewObject<UPropertyBagHierarchyRoot>(Graph, TEXT("UserParametersHierarchyRoot"))
```

<a id="sym-584883"></a>

## FPCGEditorModule::ConnectPropertyBagHierarchyRootObjectModifyDelegate

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 521 · function

```
void FPCGEditorModule::ConnectPropertyBagHierarchyRootObjectModifyDelegate(UPCGGraph * Graph) const
```

AST · строки 521–531

```
523 Вызывает check(Graph)
524 Если (UPropertyBagHierarchyRoot* PropertyBagHierarchyRootObject = Cast<UPropertyBagHierarchyRoot>(Graph->UserParameterHierarchyRoot))
526   Если (!PropertyBagHierarchyRootObject->OnHierarchyModified.IsBoundToObject(Graph))
528     Вызывает PropertyBagHierarchyRootObject->OnHierarchyModified.AddUObject(Graph, &UPCGGraph::OnUserParameterHierarchyModified)
```

<a id="sym-584884"></a>

## FPCGEditorModule::GraphIsBeingDestroyed

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 533 · function

```
void FPCGEditorModule::GraphIsBeingDestroyed(UPCGGraph * Graph) const
```

AST · строки 533–540

```
535 Вызывает check(Graph)
536 Если (UPropertyBagHierarchyRoot* PropertyBagHierarchyRootObject = Cast<UPropertyBagHierarchyRoot>(Graph->UserParameterHierarchyRoot))
538   Вызывает PropertyBagHierarchyRootObject->OnHierarchyModified.RemoveAll(Graph)
```

<a id="sym-584885"></a>

## FPCGEditorModule::RegisterDetailsCustomizations

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 542 · function

```
void FPCGEditorModule::RegisterDetailsCustomizations()
```

AST · строки 542–565

```
544 Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
545 Вызывает PropertyEditor.RegisterCustomClassLayout("PCGBlueprintSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FPCGBlueprintSettingsDetails::MakeInstance))
546 Вызывает PropertyEditor.RegisterCustomClassLayout("PCGComponent", FOnGetDetailCustomizationInstance::CreateStatic(&FPCGComponentDetails::MakeInstance))
547 Вызывает PropertyEditor.RegisterCustomClassLayout("PCGGraph", FOnGetDetailCustomizationInstance::CreateStatic(&FPCGGraphDetails::MakeInstance))
548 Вызывает PropertyEditor.RegisterCustomClassLayout("PCGGraphInstance", FOnGetDetailCustomizationInstance::CreateStatic(&FPCGGraphInstanceDetails::MakeInstance))
549 Вызывает PropertyEditor.RegisterCustomClassLayout("PCGVolume", FOnGetDetailCustomizationInstance::CreateStatic(&FPCGVolumeDetails::MakeInstance))
550 Вызывает PropertyEditor.RegisterCustomClassLayout("PCGUserParameterGetSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FPCGEditableUserParameterDetails::MakeInstance))
551 Вызывает PropertyEditor.RegisterCustomClassLayout("PCGCustomHLSLSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FPCGCustomHLSLSettingsDetails::MakeInstance))
552 Вызывает PropertyEditor.RegisterCustomClassLayout("PCGComputeSource", FOnGetDetailCustomizationInstance::CreateStatic(&FPCGComputeSourceDetails::MakeInstance))
553 Вызывает PropertyEditor.RegisterCustomClassLayout("PCGInteractiveToolSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FPCGInteractiveToolSettingsDetails::MakeInstance))
555 Вызывает PropertyEditor.RegisterCustomPropertyTypeLayout("PCGAttributePropertySelector", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPCGAttributePropertySelectorDetails::MakeInstance))
556 Вызывает PropertyEditor.RegisterCustomPropertyTypeLayout("PCGAttributePropertyInputSelector", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPCGAttributePropertySelectorDetails::MakeInstance))
557 Вызывает PropertyEditor.RegisterCustomPropertyTypeLayout("PCGAttributePropertyOutputSelector", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPCGAttributePropertySelectorDetails::MakeInstance))
558 Вызывает PropertyEditor.RegisterCustomPropertyTypeLayout("PCGAttributePropertyOutputNoSourceSelector", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPCGAttributePropertySelectorDetails::MakeInstance))
559 Вызывает PropertyEditor.RegisterCustomPropertyTypeLayout("PCGOverrideInstancedPropertyBag", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPCGOverrideInstancedPropertyBagDetails::MakeInstance))
560 Вызывает PropertyEditor.RegisterCustomPropertyTypeLayout("EnumSelector", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FEnumSelectorDetails::MakeInstance))
561 Вызывает PropertyEditor.RegisterCustomPropertyTypeLayout("PCGDataTypeIdentifier", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPCGDataTypeIdentifierDetails::MakeInstance))
562 Вызывает PropertyEditor.RegisterCustomPropertyTypeLayout("PCGRaycastFilterRuleCollection", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPCGRaycastFilterRuleCollectionDetails::MakeInstance))
564 Вызывает PropertyEditor.NotifyCustomizationModuleChanged()
```

<a id="sym-584886"></a>

## FPCGEditorModule::UnregisterDetailsCustomizations

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 567 · function

```
void FPCGEditorModule::UnregisterDetailsCustomizations()
```

AST · строки 567–592

```
569 Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
571   Вызывает PropertyModule->UnregisterCustomClassLayout("PCGInteractiveToolSettings")
572   Вызывает PropertyModule->UnregisterCustomClassLayout("PCGComputeSource")
573   Вызывает PropertyModule->UnregisterCustomClassLayout("PCGCustomHLSLSettings")
574   Вызывает PropertyModule->UnregisterCustomClassLayout("PCGUserParameterGetSettings")
575   Вызывает PropertyModule->UnregisterCustomClassLayout("PCGVolume")
576   Вызывает PropertyModule->UnregisterCustomClassLayout("PCGGraphInstance")
577   Вызывает PropertyModule->UnregisterCustomClassLayout("PCGGraph")
578   Вызывает PropertyModule->UnregisterCustomClassLayout("PCGComponent")
579   Вызывает PropertyModule->UnregisterCustomClassLayout("PCGBlueprintSettings")
581   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout("PCGRaycastFilterRuleCollection")
582   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout("PCGDataTypeIdentifier")
583   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout("EnumSelector")
584   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout("PCGOverrideInstancedPropertyBag")
585   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout("PCGAttributePropertyOutputNoSourceSelector")
586   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout("PCGAttributePropertyOutputSelector")
587   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout("PCGAttributePropertyInputSelector")
588   Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout("PCGAttributePropertySelector")
590   Вызывает PropertyModule->NotifyCustomizationModuleChanged()
```

<a id="sym-584887"></a>

## FPCGEditorModule::RegisterMenuExtensions

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 594 · function

```
void FPCGEditorModule::RegisterMenuExtensions()
```

AST · строки 594–778

```
596 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
598 Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Tools"))
600   Объявляет — FToolMenuSection& Section = Menu->AddSection("PCGToolsSection", LOCTEXT("PCGToolsSection", "Procedural Generation Tools"));
602   Вызывает Section.AddSubMenu( "PCGToolsSubMenu", LOCTEXT("PCGSubMenu", "PCG Framework"), LOCTEXT("PCGSubMenu_Tooltip", "Procedural Content Generation (PCG) Framework related functionality"), FNewMenuDelegate::CreateRaw(this, &FPCGEditorModule::PopulateMenuActions), /*bInOpenSubMenuOnClick=*/false, FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.EditorIcon"))
611 Если (UToolMenu* WorldAssetMenu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.AssetActionsSubMenu"))
614   Объявляет — FToolMenuSection& Section = WorldAssetMenu->AddDynamicSection("PCG", FNewToolMenuDelegate::CreateLambda([this](UToolMenu* ToolMenu) { if (!GEditor || GEditor->GetPIEWorldContext() || !ToolMenu) { return; } if (UContentBrowserAssetContextMenuContext* AssetMenuContext = ToolMenu->Context.FindContext<UContentBrowserAssetContextMenuContext>()) { PCGEditorMenuUtils::CreateOrUpdatePCGAssetFromMenu(ToolMenu, AssetMenuContext->SelectedAssets); } }), FToolMenuInsert(NAME_None, EToolMenuInsertType::Default));
629 Если (UToolMenu* ComponentMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.ComponentContextMenu"))
631   Объявляет — FToolMenuSection& Section = ComponentMenu->AddDynamicSection("PCGComponent", FNewToolMenuDelegate::CreateLambda([this](UToolMenu* ToolMenu) { if (ULevelEditorContextMenuContext* LevelEditorContext = ToolMenu->FindContext<ULevelEditorContextMenuContext>()) { if (LevelEditorContext->SelectedComponents.Num() == 1) { if (UPCGComponent* PCGComponent = Cast<UPCGComponent>(LevelEditorContext->SelectedComponents[0])) { FToolMenuSection& Section = ToolMenu->AddSection("PCGComponentSection", LOCTEXT("PCGComponentSection", "PCG Component")); FUIAction SelectOriginalComponentAction( FExecuteAction::CreateLambda([PCGComponent]() { if(UPCGComponent* OriginalComponent = PCGComponent->GetOriginalComponent(); OriginalComponent && GEditor) { FScopedTransaction Transaction(LOCTEXT("SelectionOriginalPCGComponentTransaction", "Select Original PCG Component")); GEditor->SelectNone(true, true); GEditor->SelectComponent(OriginalComponent, true, true); } }), FCanExecuteAction::CreateLambda([PCGComponent]() { return GEditor && PCGComponent->GetOriginalComponent() != nullptr && PCGComponent->GetOriginalComponent() != PCGComponent; }) ); Section.AddMenuEntry( "SelectionOriginalPCGComponent", LOCTEXT("SelectionOriginalPCGComponentLabel", "Select Original PCG Component"), LOCTEXT("SelectionOriginalPCGComponentToolTip", "Selects the original PCG Component for the currently selected PCG Component"), FSlateIcon(), SelectOriginalComponentAction ); } } } }), FToolMenuInsert(NAME_None, EToolMenuInsertType::Default));
671 Если (UToolMenu* ToolbarMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.PlayToolBar"))
673   Объявляет — FToolMenuSection& Section = ToolbarMenu->FindOrAddSection("Play");
675   Если (const UPCGEditorSettings* EditorSettings = GetDefault<UPCGEditorSettings>())
677     Если (EditorSettings->bShowPauseButton)
679       Объявляет — FToolMenuEntry PCGPauseButton = FToolMenuEntry::InitToolBarButton( "PCGPauseButton", FUIAction( FExecuteAction::CreateLambda([]() { const bool bWasPaused = PCGSystemSwitches::CVarPausePCGExecution.GetValueOnAnyThread(); if (bWasPaused) { bool bShouldCancelAll = false; if (FSlateApplication::Get().GetModifierKeys().IsControlDown()) { bShouldCancelAll = true; } else if (FSlateApplication::Get().GetModifierKeys().IsAltDown()) { bShouldCancelAll = false; } else if (const UPCGEditorSettings* EditorSettings = GetDefault<UPCGEditorSettings>()) { bShouldCancelAll = EditorSettings->bUnpauseCancelsAll; } if (bShouldCancelAll) { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World())) { PCGSubsystem->CancelAllGeneration(); } } } PCGSystemSwitches::CVarPausePCGExecution->Set(!bWasPaused); }), FIsActionButtonVisible::CreateLambda([](){ return true; }), FIsActionChecked::CreateLambda([]() { return PCGSystemSwitches::CVarPausePCGExecution.GetValueOnAnyThread(); }) ), TAttribute<FText>::CreateLambda([]() { const UPCGEditorSettings* EditorSettings = GetDefault<UPCGEditorSettings>(); if(PCGSystemSwitches::CVarPausePCGExecution.GetValueOnAnyThread()) { if (EditorSettings && EditorSettings->OverridePausedButtonLabel != NAME_None) { return FText::FromName(EditorSettings->OverridePausedButtonLabel); } else { return LOCTEXT("PCGPauseButton_Off", "Paused"); } } else { if (EditorSettings && EditorSettings->OverrideNotPausedButtonLabel != NAME_None) { return FText::FromName(EditorSettings->OverrideNotPausedButtonLabel); } else { return LOCTEXT("PCGPauseButton_On", "PCG"); } } }), TAttribute<FText>::CreateLambda([]() { const UPCGEditorSettings* EditorSettings = GetDefault<UPCGEditorSettings>(); if (EditorSettings && !EditorSettings->OverridePausedButtonTooltip.IsEmpty()) { return FText::FromString(EditorSettings->OverridePausedButtonTooltip); } else { return LOCTEXT("PCGPauseButton_Tooltip", "Toggles PCG processing on/off and will cancel tasks depending on settings.\nUse Ctrl to unpause and cancel all tasks.\nUse Alt to unpause without cancelling tasks."); } }), TAttribute<FSlateIcon>::CreateLambda([]() { const UPCGEditorSettings* EditorSettings = GetDefault<UPCGEditorSettings>(); if (EditorSettings && EditorSettings->bUseAlternatePauseButton) { return FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.Editor.AlternatePause"); } else { return FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.Editor.Pause"); } }), EUserInterfaceActionType::ToggleButton );
773       Записывает в PCGPauseButton.StyleNameOverride значение "CalloutToolbar"
774       Вызывает Section.AddEntry(PCGPauseButton)
```

<a id="sym-584888"></a>

## FPCGEditorModule::RegisterMenuExtensions::__anon81601d310502

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 615 · function

```
FPCGEditorModule::RegisterMenuExtensions::__anon81601d310502(UToolMenu* ToolMenu)
```

Лямбда AST · строки 615–626

```
614 Захват лямбды — [this]
616 Если (!GEditor || GEditor->GetPIEWorldContext() || !ToolMenu)
618   Завершает вызов без значения
621 Если (UContentBrowserAssetContextMenuContext* AssetMenuContext = ToolMenu->Context.FindContext<UContentBrowserAssetContextMenuContext>())
623   Вызывает PCGEditorMenuUtils::CreateOrUpdatePCGAssetFromMenu(ToolMenu, AssetMenuContext->SelectedAssets)
```

<a id="sym-584889"></a>

## FPCGEditorModule::RegisterMenuExtensions::__anon81601d310602

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 632 · function

```
FPCGEditorModule::RegisterMenuExtensions::__anon81601d310602(UToolMenu* ToolMenu)
```

Лямбда AST · строки 632–668

```
631 Захват лямбды — [this]
633 Если (ULevelEditorContextMenuContext* LevelEditorContext = ToolMenu->FindContext<ULevelEditorContextMenuContext>())
635   Если (LevelEditorContext->SelectedComponents.Num() == 1)
637     Если (UPCGComponent* PCGComponent = Cast<UPCGComponent>(LevelEditorContext->SelectedComponents[0]))
639       Объявляет — FToolMenuSection& Section = ToolMenu->AddSection("PCGComponentSection", LOCTEXT("PCGComponentSection", "PCG Component"));
641       Объявляет — FUIAction SelectOriginalComponentAction( FExecuteAction::CreateLambda([PCGComponent]() { if(UPCGComponent* OriginalComponent = PCGComponent->GetOriginalComponent(); OriginalComponent && GEditor) { FScopedTransaction Transaction(LOCTEXT("SelectionOriginalPCGComponentTransaction", "Select Original PCG Component")); GEditor->SelectNone(true, true); GEditor->SelectComponent(OriginalComponent, true, true); } }), FCanExecuteAction::CreateLambda([PCGComponent]() { return GEditor && PCGComponent->GetOriginalComponent() != nullptr && PCGComponent->GetOriginalComponent() != PCGComponent; }) );
657       Вызывает Section.AddMenuEntry( "SelectionOriginalPCGComponent", LOCTEXT("SelectionOriginalPCGComponentLabel", "Select Original PCG Component"), LOCTEXT("SelectionOriginalPCGComponentToolTip", "Selects the original PCG Component for the currently selected PCG Component"), FSlateIcon(), SelectOriginalComponentAction )
```

<a id="sym-584890"></a>

## FPCGEditorModule::RegisterMenuExtensions::__anon81601d310602::__anon81601d310702

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 643 · function

```
FPCGEditorModule::RegisterMenuExtensions::__anon81601d310602::__anon81601d310702()
```

Лямбда AST · строки 643–650

```
642 Захват лямбды — [PCGComponent]
644 Если (UPCGComponent* OriginalComponent = PCGComponent->GetOriginalComponent(); OriginalComponent && GEditor)
646   Объявляет — FScopedTransaction Transaction(LOCTEXT("SelectionOriginalPCGComponentTransaction", "Select Original PCG Component"));
647   Вызывает GEditor->SelectNone(true, true)
648   Вызывает GEditor->SelectComponent(OriginalComponent, true, true)
```

<a id="sym-584891"></a>

## FPCGEditorModule::RegisterMenuExtensions::__anon81601d310602::__anon81601d310802

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 652 · function

```
FPCGEditorModule::RegisterMenuExtensions::__anon81601d310602::__anon81601d310802()
```

Лямбда AST · строки 652–654

```
651 Захват лямбды — [PCGComponent]
653 Возвращает GEditor && PCGComponent->GetOriginalComponent() != nullptr && PCGComponent->GetOriginalComponent() != PCGComponent
```

<a id="sym-584892"></a>

## FPCGEditorModule::RegisterMenuExtensions::__anon81601d310902

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 683 · function

```
FPCGEditorModule::RegisterMenuExtensions::__anon81601d310902()
```

Лямбда AST · строки 683–713

```
682 Захват лямбды — []
684 Объявляет — const bool bWasPaused = PCGSystemSwitches::CVarPausePCGExecution.GetValueOnAnyThread();
686 Если (bWasPaused)
688   Объявляет — bool bShouldCancelAll = false;
690   Если (FSlateApplication::Get().GetModifierKeys().IsControlDown())
692     Записывает в bShouldCancelAll значение true
694   Иначе
694     Если (FSlateApplication::Get().GetModifierKeys().IsAltDown())
696       Записывает в bShouldCancelAll значение false
698     Иначе
698       Если (const UPCGEditorSettings* EditorSettings = GetDefault<UPCGEditorSettings>())
700         Записывает в bShouldCancelAll значение EditorSettings->bUnpauseCancelsAll
703   Если (bShouldCancelAll)
705     Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World()))
707       Вызывает PCGSubsystem->CancelAllGeneration()
712 Вызывает PCGSystemSwitches::CVarPausePCGExecution->Set(!bWasPaused)
```

<a id="sym-584893"></a>

## FPCGEditorModule::RegisterMenuExtensions::__anon81601d310a02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 714 · function

```
FPCGEditorModule::RegisterMenuExtensions::__anon81601d310a02()
```

Лямбда AST · строки 714–714

```
714 Захват лямбды — []
714 Возвращает true
```

<a id="sym-584894"></a>

## FPCGEditorModule::RegisterMenuExtensions::__anon81601d310b02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 716 · function

```
FPCGEditorModule::RegisterMenuExtensions::__anon81601d310b02()
```

Лямбда AST · строки 716–718

```
715 Захват лямбды — []
717 Возвращает PCGSystemSwitches::CVarPausePCGExecution.GetValueOnAnyThread()
```

<a id="sym-584895"></a>

## FPCGEditorModule::RegisterMenuExtensions::__anon81601d310c02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 721 · function

```
FPCGEditorModule::RegisterMenuExtensions::__anon81601d310c02()
```

Лямбда AST · строки 721–746

```
720 Захват лямбды — []
722 Объявляет — const UPCGEditorSettings* EditorSettings = GetDefault<UPCGEditorSettings>();
724 Если (PCGSystemSwitches::CVarPausePCGExecution.GetValueOnAnyThread())
726   Если (EditorSettings && EditorSettings->OverridePausedButtonLabel != NAME_None)
728     Возвращает FText::FromName(EditorSettings->OverridePausedButtonLabel)
730   Иначе
732     Возвращает LOCTEXT("PCGPauseButton_Off", "Paused")
735 Иначе
737   Если (EditorSettings && EditorSettings->OverrideNotPausedButtonLabel != NAME_None)
739     Возвращает FText::FromName(EditorSettings->OverrideNotPausedButtonLabel)
741   Иначе
743     Возвращает LOCTEXT("PCGPauseButton_On", "PCG")
```

<a id="sym-584896"></a>

## FPCGEditorModule::RegisterMenuExtensions::__anon81601d310d02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 748 · function

```
FPCGEditorModule::RegisterMenuExtensions::__anon81601d310d02()
```

Лямбда AST · строки 748–758

```
747 Захват лямбды — []
749 Объявляет — const UPCGEditorSettings* EditorSettings = GetDefault<UPCGEditorSettings>();
750 Если (EditorSettings && !EditorSettings->OverridePausedButtonTooltip.IsEmpty())
752   Возвращает FText::FromString(EditorSettings->OverridePausedButtonTooltip)
754 Иначе
756   Возвращает LOCTEXT("PCGPauseButton_Tooltip", "Toggles PCG processing on/off and will cancel tasks depending on settings.\nUse Ctrl to unpause and cancel all tasks.\nUse Alt to unpause without cancelling tasks.")
```

<a id="sym-584897"></a>

## FPCGEditorModule::RegisterMenuExtensions::__anon81601d310e02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 760 · function

```
FPCGEditorModule::RegisterMenuExtensions::__anon81601d310e02()
```

Лямбда AST · строки 760–770

```
759 Захват лямбды — []
761 Объявляет — const UPCGEditorSettings* EditorSettings = GetDefault<UPCGEditorSettings>();
762 Если (EditorSettings && EditorSettings->bUseAlternatePauseButton)
764   Возвращает FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.Editor.AlternatePause")
766 Иначе
768   Возвращает FSlateIcon(FPCGEditorStyle::Get().GetStyleSetName(), "PCG.Editor.Pause")
```

<a id="sym-584898"></a>

## FPCGEditorModule::UnregisterMenuExtensions

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 780 · function

```
void FPCGEditorModule::UnregisterMenuExtensions()
```

Передаёт управление UToolMenus::UnregisterOwner с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 780–783

```
782 Вызывает UToolMenus::UnregisterOwner(this)
```

<a id="sym-584899"></a>

## FPCGEditorModule::PopulateMenuActions

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 785 · function

```
void FPCGEditorModule::PopulateMenuActions(FMenuBuilder & MenuBuilder)
```

AST · строки 785–1067

```
787 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CreateMissingPartitionActors", "Create missing Partition Grid Actors"), LOCTEXT("CreateMissingPartitionActors_Tooltip", "Will visit all Partitioned PCG Components and create the missing intersecting Partition Grid Actors"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (GEditor) { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World())) { FScopedTransaction Transaction(LOCTEXT("CreateMissingPartitionActorsTransaction", "Create missing Partition Grid Actors")); PCGSubsystem->CreateMissingPartitionActors(); } } })), NAME_None)
805 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("PCGSubMenuDelete", "Delete"), LOCTEXT("PCGSubMenuDelete_Tooltip", "Editor commands to delete PCG Partition Actors & World Actors."), FNewMenuDelegate::CreateLambda([](FMenuBuilder& SubMenuBuilder) { SubMenuBuilder.AddMenuEntry( LOCTEXT("DeletePCGPartitionActors", "All PCG Partition Grid Actors & Generated Actors"), LOCTEXT("DeletePCGPartitionActors_Tooltip", "Deletes all PCG Partition Grid Actors and PCG Partition Generated Actors in the current world"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (GEditor) { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World())) { PCGSubsystem->DeleteSerializedPartitionActors(/*bOnlyDeleteUnused=*/false); } } })), NAME_None); SubMenuBuilder.AddMenuEntry( LOCTEXT("DeletePCGPartitionActorsChildren", "All PCG Partition Generated Actors"), LOCTEXT("DeletePCGPartitionActorsChildren_Tooltip", "Deletes all PCG Partition Generated Actors in the current world (not the Partition Grid Actors themselves)"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (GEditor) { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World())) { PCGSubsystem->DeleteSerializedPartitionActors(/*bOnlyDeleteUnused=*/false, /*bOnlyChildren=*/true); } } })), NAME_None); SubMenuBuilder.AddMenuEntry( LOCTEXT("DeletePCGWorldActor", "All PCG World Actors"), LOCTEXT("DeletePCGWorldActor_Tooltip", "Deletes all PCG World Actors (This also deletes all PCG Partition Grid Actors & Generated Actors)"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (GEditor) { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World())) { PCGSubsystem->DestroyAllPCGWorldActors(); } } })), NAME_None); SubMenuBuilder.AddMenuEntry( LOCTEXT("DeleteUnusedPCGPartitionActors", "Unused PCG Partition Grid Actors"), LOCTEXT("DeleteUnusedPCGPartitionActors_Tooltip", "Deletes unused PCG Partition Grid Actors in the current world"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (GEditor) { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World())) { PCGSubsystem->DeleteSerializedPartitionActors(/*bOnlyDeleteUnused=*/true); } } })), NAME_None); }))
879 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("PCGSubMenuLandscape", "Landscape"), LOCTEXT("PCGSubMenuLandscape_Tooltip", "PCG Landscape cache related editor commands"), FNewMenuDelegate::CreateLambda([](FMenuBuilder& SubMenuBuilder) { SubMenuBuilder.AddMenuEntry( LOCTEXT("BuildLandscapeCache", "Build Cache"), LOCTEXT("BuildLandscapeCache_Tooltip", "Caches the landscape data in the PCG World Actor"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (GEditor) { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World())) { PCGSubsystem->BuildLandscapeCache(); } } })), NAME_None); SubMenuBuilder.AddMenuEntry( LOCTEXT("ClearLandscapeCache", "Clear Cache"), LOCTEXT("ClearLandscapeCache_Tooltip", "Clears the landscape data cache in the PCG World Actor"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (GEditor) { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World())) { PCGSubsystem->ClearLandscapeCache(); } } })), NAME_None); }))
919 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CancelAllGeneration", "Cancel all PCG tasks"), LOCTEXT("CancelAllGeneration_Tooltip", "Cancels all PCG tasks running"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (GEditor) { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World())) { PCGSubsystem->CancelAllGeneration(); } } })), NAME_None)
935 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UpdatePCGBlueprintVariableVisibility", "Make all PCG blueprint variables visible to instances"), LOCTEXT("UpdatePCGBlueprintVariableVisibility_Tooltip", "Will visit all PCG blueprints, update their Instance editable flag, unless there is already one variable that is visible"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { PCGEditorUtils::ForcePCGBlueprintVariableVisibility(); })), NAME_None)
945 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("PCGToolsLoggingSubMenu", "Logging / Reporting"), LOCTEXT("PCGToolsLoggingSubMenu_Tooltip", "Logging and reporting related editor commands"), FNewMenuDelegate::CreateLambda([this](FMenuBuilder& LoggingMenuBuilder) { LoggingMenuBuilder.AddMenuEntry( LOCTEXT("LogAbnormalComponentState", "Log abnormal component state (actor order)"), LOCTEXT("LogAbnormalComponentState_Tooltip", "Logs unusual PCG components state, for every loaded actor"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World())) { PCGSubsystem->LogAbnormalComponentStates(/*bGroupByState=*/false); } })), NAME_None); LoggingMenuBuilder.AddMenuEntry( LOCTEXT("LogAbnormalComponentState_GroupedByState", "Log abnormal component state (grouped by state)"), LOCTEXT("LogAbnormalComponentState_GroupedByState_Tooltip", "Logs unusual PCG components, for every loaded actor, grouped by state"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World())) { PCGSubsystem->LogAbnormalComponentStates(/*bGroupByState=*/true); } })), NAME_None); }), false, FSlateIcon())
979 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RefreshRuntimeGen", "Refresh all runtime gen components"), LOCTEXT("RefreshRuntimeGen_Tooltip", "Cleans up and re-generates all GenerateAtRuntime PCG components, including their partition actors."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld()) { PCGSubsystem->RefreshAllRuntimeGenExecutionSources(EPCGChangeType::GenerationGrid); } })), NAME_None)
993 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("GenerateAllComponents", "Generate all PCG components"), LOCTEXT("GenerateAllComponents_Tooltip", "Generate or refresh all the loaded PCG components, whenever they are dirty or not."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld()) { PCGSubsystem->GenerateAllPCGComponents(/*bForce=*/true); } })), NAME_None)
1007 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("GenerateAllDirtyComponents", "Generate all dirty PCG components"), LOCTEXT("GenerateAllDirtyComponents_Tooltip", "Generate or refresh all the loaded and dirty PCG components."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld()) { PCGSubsystem->GenerateAllPCGComponents(/*bForce=*/false); } })), NAME_None)
1021 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CleanupAllComponents", "Cleanup all PCG components"), LOCTEXT("CleanupAllComponents_Tooltip", "Cleanup all the loaded PCG components."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld()) { PCGSubsystem->CleanupAllPCGComponents(/*bPurge=*/false); } })), NAME_None)
1035 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PurgeAllComponents", "Purge all PCG components"), LOCTEXT("PurgeAllComponents_Tooltip", "Cleanup all the loaded PCG components and also remove any ghost resources on the components owners."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld()) { PCGSubsystem->CleanupAllPCGComponents(/*bPurge=*/true); } })), NAME_None)
1049 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearPCGLinkForAllComponents", "Clear link for all PCG components"), LOCTEXT("ClearPCGLinkForAllComponents_Tooltip", "Clear PCG Link for all loaded PCG Components. Note that all components will be cleaned up after that."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { PCGEditorUtils::OpenConfirmationDialog(LOCTEXT("ClearPCGLinkForAllComponents_Confirmation", "This will clear the link for ALL loaded PCG components. It's a destructive operation. Are you sure?"), []() { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld()) { PCGSubsystem->ClearLinkForAllPCGComponents(FPCGMoveResourceParams{.TemplateTargetClass=AActor::StaticClass()}); } }, [](){}); })), NAME_None)
```

<a id="sym-584900"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d310f02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 793 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d310f02()
```

Лямбда AST · строки 793–802

```
792 Захват лямбды — []
794 Если (GEditor)
796   Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World()))
798     Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateMissingPartitionActorsTransaction", "Create missing Partition Grid Actors"));
799     Вызывает PCGSubsystem->CreateMissingPartitionActors()
```

<a id="sym-584901"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d311002

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 809 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d311002(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 809–877

```
808 Захват лямбды — []
810 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("DeletePCGPartitionActors", "All PCG Partition Grid Actors & Generated Actors"), LOCTEXT("DeletePCGPartitionActors_Tooltip", "Deletes all PCG Partition Grid Actors and PCG Partition Generated Actors in the current world"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (GEditor) { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World())) { PCGSubsystem->DeleteSerializedPartitionActors(/*bOnlyDeleteUnused=*/false); } } })), NAME_None)
827 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("DeletePCGPartitionActorsChildren", "All PCG Partition Generated Actors"), LOCTEXT("DeletePCGPartitionActorsChildren_Tooltip", "Deletes all PCG Partition Generated Actors in the current world (not the Partition Grid Actors themselves)"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (GEditor) { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World())) { PCGSubsystem->DeleteSerializedPartitionActors(/*bOnlyDeleteUnused=*/false, /*bOnlyChildren=*/true); } } })), NAME_None)
844 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("DeletePCGWorldActor", "All PCG World Actors"), LOCTEXT("DeletePCGWorldActor_Tooltip", "Deletes all PCG World Actors (This also deletes all PCG Partition Grid Actors & Generated Actors)"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (GEditor) { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World())) { PCGSubsystem->DestroyAllPCGWorldActors(); } } })), NAME_None)
861 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("DeleteUnusedPCGPartitionActors", "Unused PCG Partition Grid Actors"), LOCTEXT("DeleteUnusedPCGPartitionActors_Tooltip", "Deletes unused PCG Partition Grid Actors in the current world"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (GEditor) { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World())) { PCGSubsystem->DeleteSerializedPartitionActors(/*bOnlyDeleteUnused=*/true); } } })), NAME_None)
```

<a id="sym-584902"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d311002::__anon81601d311102

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 816 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d311002::__anon81601d311102()
```

Лямбда AST · строки 816–824

```
815 Захват лямбды — []
817 Если (GEditor)
819   Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World()))
821     Вызывает PCGSubsystem->DeleteSerializedPartitionActors(/*bOnlyDeleteUnused=*/false)
```

<a id="sym-584903"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d311002::__anon81601d311202

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 833 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d311002::__anon81601d311202()
```

Лямбда AST · строки 833–841

```
832 Захват лямбды — []
834 Если (GEditor)
836   Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World()))
838     Вызывает PCGSubsystem->DeleteSerializedPartitionActors(/*bOnlyDeleteUnused=*/false, /*bOnlyChildren=*/true)
```

<a id="sym-584904"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d311002::__anon81601d311302

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 850 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d311002::__anon81601d311302()
```

Лямбда AST · строки 850–858

```
849 Захват лямбды — []
851 Если (GEditor)
853   Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World()))
855     Вызывает PCGSubsystem->DestroyAllPCGWorldActors()
```

<a id="sym-584905"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d311002::__anon81601d311402

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 867 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d311002::__anon81601d311402()
```

Лямбда AST · строки 867–875

```
866 Захват лямбды — []
868 Если (GEditor)
870   Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World()))
872     Вызывает PCGSubsystem->DeleteSerializedPartitionActors(/*bOnlyDeleteUnused=*/true)
```

<a id="sym-584906"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d311502

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 883 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d311502(FMenuBuilder& SubMenuBuilder)
```

Лямбда AST · строки 883–917

```
882 Захват лямбды — []
884 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("BuildLandscapeCache", "Build Cache"), LOCTEXT("BuildLandscapeCache_Tooltip", "Caches the landscape data in the PCG World Actor"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (GEditor) { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World())) { PCGSubsystem->BuildLandscapeCache(); } } })), NAME_None)
901 Вызывает SubMenuBuilder.AddMenuEntry( LOCTEXT("ClearLandscapeCache", "Clear Cache"), LOCTEXT("ClearLandscapeCache_Tooltip", "Clears the landscape data cache in the PCG World Actor"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (GEditor) { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World())) { PCGSubsystem->ClearLandscapeCache(); } } })), NAME_None)
```

<a id="sym-584907"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d311502::__anon81601d311602

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 890 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d311502::__anon81601d311602()
```

Лямбда AST · строки 890–898

```
889 Захват лямбды — []
891 Если (GEditor)
893   Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World()))
895     Вызывает PCGSubsystem->BuildLandscapeCache()
```

<a id="sym-584908"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d311502::__anon81601d311702

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 907 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d311502::__anon81601d311702()
```

Лямбда AST · строки 907–915

```
906 Захват лямбды — []
908 Если (GEditor)
910   Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World()))
912     Вызывает PCGSubsystem->ClearLandscapeCache()
```

<a id="sym-584909"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d311802

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 924 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d311802()
```

Лямбда AST · строки 924–932

```
924 Захват лямбды — []
925 Если (GEditor)
927   Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World()))
929     Вызывает PCGSubsystem->CancelAllGeneration()
```

<a id="sym-584910"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d311902

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 940 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d311902()
```

Лямбда AST · строки 940–942

```
940 Захват лямбды — []
941 Вызывает PCGEditorUtils::ForcePCGBlueprintVariableVisibility()
```

<a id="sym-584911"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d311a02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 949 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d311a02(FMenuBuilder& LoggingMenuBuilder)
```

Лямбда AST · строки 949–975

```
948 Захват лямбды — [this]
950 Вызывает LoggingMenuBuilder.AddMenuEntry( LOCTEXT("LogAbnormalComponentState", "Log abnormal component state (actor order)"), LOCTEXT("LogAbnormalComponentState_Tooltip", "Logs unusual PCG components state, for every loaded actor"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World())) { PCGSubsystem->LogAbnormalComponentStates(/*bGroupByState=*/false); } })), NAME_None)
963 Вызывает LoggingMenuBuilder.AddMenuEntry( LOCTEXT("LogAbnormalComponentState_GroupedByState", "Log abnormal component state (grouped by state)"), LOCTEXT("LogAbnormalComponentState_GroupedByState_Tooltip", "Logs unusual PCG components, for every loaded actor, grouped by state"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World())) { PCGSubsystem->LogAbnormalComponentStates(/*bGroupByState=*/true); } })), NAME_None)
```

<a id="sym-584912"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d311a02::__anon81601d311b02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 955 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d311a02::__anon81601d311b02()
```

Лямбда AST · строки 955–960

```
955 Захват лямбды — []
956 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World()))
958   Вызывает PCGSubsystem->LogAbnormalComponentStates(/*bGroupByState=*/false)
```

<a id="sym-584913"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d311a02::__anon81601d311c02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 968 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d311a02::__anon81601d311c02()
```

Лямбда AST · строки 968–973

```
968 Захват лямбды — []
969 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World()))
971   Вызывает PCGSubsystem->LogAbnormalComponentStates(/*bGroupByState=*/true)
```

<a id="sym-584914"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d311d02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 985 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d311d02()
```

Лямбда AST · строки 985–990

```
984 Захват лямбды — []
986 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
988   Вызывает PCGSubsystem->RefreshAllRuntimeGenExecutionSources(EPCGChangeType::GenerationGrid)
```

<a id="sym-584915"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d311e02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 999 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d311e02()
```

Лямбда AST · строки 999–1004

```
998 Захват лямбды — []
1000 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
1002   Вызывает PCGSubsystem->GenerateAllPCGComponents(/*bForce=*/true)
```

<a id="sym-584916"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d311f02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1013 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d311f02()
```

Лямбда AST · строки 1013–1018

```
1012 Захват лямбды — []
1014 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
1016   Вызывает PCGSubsystem->GenerateAllPCGComponents(/*bForce=*/false)
```

<a id="sym-584917"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d312002

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1027 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d312002()
```

Лямбда AST · строки 1027–1032

```
1026 Захват лямбды — []
1028 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
1030   Вызывает PCGSubsystem->CleanupAllPCGComponents(/*bPurge=*/false)
```

<a id="sym-584918"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d312102

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1041 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d312102()
```

Лямбда AST · строки 1041–1046

```
1040 Захват лямбды — []
1042 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
1044   Вызывает PCGSubsystem->CleanupAllPCGComponents(/*bPurge=*/true)
```

<a id="sym-584919"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d312202

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1055 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d312202()
```

Лямбда AST · строки 1055–1065

```
1054 Захват лямбды — []
1056 Вызывает PCGEditorUtils::OpenConfirmationDialog(LOCTEXT("ClearPCGLinkForAllComponents_Confirmation", "This will clear the link for ALL loaded PCG components. It's a destructive operation. Are you sure?"), []() { if (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld()) { PCGSubsystem->ClearLinkForAllPCGComponents(FPCGMoveResourceParams{.TemplateTargetClass=AActor::StaticClass()}); } }, [](){})
```

<a id="sym-584920"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d312202::__anon81601d312302

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1058 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d312202::__anon81601d312302()
```

Лямбда AST · строки 1058–1063

```
1057 Захват лямбды — []
1059 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
1061   Вызывает PCGSubsystem->ClearLinkForAllPCGComponents(FPCGMoveResourceParams{.TemplateTargetClass=AActor::StaticClass()})
```

<a id="sym-584921"></a>

## FPCGEditorModule::PopulateMenuActions::__anon81601d312202::__anon81601d312402

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1064 · function

```
FPCGEditorModule::PopulateMenuActions::__anon81601d312202::__anon81601d312402()
```

Лямбда AST · строки 1064–1064

```
1064 Захват лямбды — []
1064 Пустое тело функции.
```

<a id="sym-584922"></a>

## FPCGEditorModule::RegisterSettings

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1069 · function

```
void FPCGEditorModule::RegisterSettings()
```

AST · строки 1069–1078

```
1071 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
1073   Вызывает SettingsModule->RegisterSettings("Editor", "ContentEditors", "PCGEditor", LOCTEXT("PCGEditorSettingsName", "PCG Editor"), LOCTEXT("PCGEditorSettingsDescription", "Configure the look and feel of the PCG Editor."), GetMutableDefault<UPCGEditorSettings>())
```

<a id="sym-584923"></a>

## FPCGEditorModule::UnregisterSettings

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1080 · function

```
void FPCGEditorModule::UnregisterSettings()
```

AST · строки 1080–1086

```
1082 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
1084   Вызывает SettingsModule->UnregisterSettings("Editor", "ContentEditors", "PCGEditor")
```

<a id="sym-584924"></a>

## FPCGEditorModule::RegisterPCGDataVisualizations

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1088 · function

```
void FPCGEditorModule::RegisterPCGDataVisualizations()
```

AST · строки 1088–1106

```
1090 Объявляет — FPCGDataVisualizationRegistry& DataVisRegistry = FPCGModule::GetMutablePCGDataVisualizationRegistry();
1091 Вызывает DataVisRegistry.InternalRegistry.Add(UPCGParamData::StaticClass(), MakeUnique<const IPCGParamDataVisualization>())
1092 Вызывает DataVisRegistry.InternalRegistry.Add(UPCGSpatialData::StaticClass(), MakeUnique<const IPCGSpatialDataVisualization>())
1093 Вызывает DataVisRegistry.InternalRegistry.Add(UPCGSplineData::StaticClass(), MakeUnique<const IPCGSplineDataVisualization>())
1094 Вызывает DataVisRegistry.InternalRegistry.Add(UPCGVolumeData::StaticClass(), MakeUnique<const FPCGVolumeDataVisualization>())
1095 Вызывает DataVisRegistry.InternalRegistry.Add(UPCGPrimitiveData::StaticClass(), MakeUnique<const FPCGPrimitiveDataVisualization>())
1096 Вызывает DataVisRegistry.InternalRegistry.Add(UPCGCollisionShapeData::StaticClass(), MakeUnique<const FPCGCollisionShapeDataVisualization>())
1097 Вызывает DataVisRegistry.InternalRegistry.Add(UPCGCollisionWrapperData::StaticClass(), MakeUnique<const FPCGCollisionWrapperDataVisualization>())
1098 Вызывает DataVisRegistry.InternalRegistry.Add(UPCGLandscapeData::StaticClass(), MakeUnique<const IPCGLandscapeDataVisualization>())
1099 Вызывает DataVisRegistry.InternalRegistry.Add(UPCGStaticMeshResourceData::StaticClass(), MakeUnique<const IPCGStaticMeshDataVisualization>())
1100 Вызывает DataVisRegistry.InternalRegistry.Add(UPCGTexture2DSingleBaseData::StaticClass(), MakeUnique<const FPCGBaseTextureDataVisualization>())
1101 Вызывает DataVisRegistry.InternalRegistry.Add(UPCGTexture2DArrayData::StaticClass(), MakeUnique<const FPCGTexture2DArrayDataVisualization>())
1102 Вызывает DataVisRegistry.InternalRegistry.Add(UPCGPolygon2DData::StaticClass(), MakeUnique<const FPCGPolygon2DDataVisualization>())
1103 Вызывает DataVisRegistry.InternalRegistry.Add(UPCGPolygon2DInteriorSurfaceData::StaticClass(), MakeUnique<const FPCGPolygon2DDataVisualization>())
1104 Вызывает DataVisRegistry.InternalRegistry.Add(UPCGDataViewData::StaticClass(), MakeUnique<const FPCGDataViewVisualization>())
1105 Вызывает DataVisRegistry.InternalRegistry.Add(UPCGRawBufferData::StaticClass(), MakeUnique<const FPCGRawBufferDataVisualization>())
```

<a id="sym-584925"></a>

## FPCGEditorModule::UnregisterPCGDataVisualizations

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1108 · function

```
void FPCGEditorModule::UnregisterPCGDataVisualizations()
```

AST · строки 1108–1111

```
1110 Вызывает FPCGModule::GetMutablePCGDataVisualizationRegistry().InternalRegistry.Empty()
```

<a id="sym-584926"></a>

## FPCGEditorModule::RegisterDeltaVisualizations

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1113 · function

```
void FPCGEditorModule::RegisterDeltaVisualizations()
```

AST · строки 1113–1120

```
1115 Вызывает DeltaVisualizationRegistry.InternalRegistry.Add(FPCGDeltaBase::StaticStruct(), MakeUnique<const FPCGDeltaBaseVisualization>())
1116 Вызывает DeltaVisualizationRegistry.InternalRegistry.Add(FPCGPointTransformDelta::StaticStruct(), MakeUnique<const FPCGPointTransformDeltaVisualization>())
1117 Вызывает DeltaVisualizationRegistry.InternalRegistry.Add(FPCGPointTransformOffsetDelta::StaticStruct(), MakeUnique<const FPCGPointTransformOffsetDeltaVisualization>())
1118 Вызывает DeltaVisualizationRegistry.InternalRegistry.Add(FPCGPointDeletionDelta::StaticStruct(), MakeUnique<const FPCGPointDeletionDeltaVisualization>())
1119 Вызывает DeltaVisualizationRegistry.InternalRegistry.Add(FPCGPointInsertionDelta::StaticStruct(), MakeUnique<const FPCGPointInsertionDeltaVisualization>())
```

<a id="sym-584927"></a>

## FPCGEditorModule::UnregisterDeltaVisualizations

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1122 · function

```
void FPCGEditorModule::UnregisterDeltaVisualizations()
```

Передаёт управление DeltaVisualizationRegistry.InternalRegistry.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1122–1125

```
1124 Вызывает DeltaVisualizationRegistry.InternalRegistry.Empty()
```

<a id="sym-584928"></a>

## FPCGEditorModule::GetConstDeltaVisualizationRegistry

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1127 · function

```
const FPCGDeltaVisualizationRegistry & FPCGEditorModule::GetConstDeltaVisualizationRegistry()
```

Границы Ctags · строки 1127–1130

```
1129 Возвращает FModuleManager::GetModuleChecked<FPCGEditorModule>("PCGEditor").DeltaVisualizationRegistry
```

<a id="sym-584929"></a>

## FPCGEditorModule::GetMutableDeltaVisualizationRegistry

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1132 · function

```
FPCGDeltaVisualizationRegistry & FPCGEditorModule::GetMutableDeltaVisualizationRegistry()
```

Границы Ctags · строки 1132–1135

```
1134 Возвращает FModuleManager::GetModuleChecked<FPCGEditorModule>("PCGEditor").DeltaVisualizationRegistry
```

<a id="sym-584930"></a>

## FPCGEditorModule::RegisterDeltaViewportExtensions

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1137 · function

```
void FPCGEditorModule::RegisterDeltaViewportExtensions()
```

AST · строки 1137–1143

```
1139 Вызывает DeltaViewportExtensionRegistry.RegisterInternalExtension(FPCGPointTransformDelta::StaticStruct(), MakeUnique<FPCGPointTransformViewportExtension>())
1140 Вызывает DeltaViewportExtensionRegistry.RegisterInternalExtension(FPCGPointTransformOffsetDelta::StaticStruct(), MakeUnique<FPCGPointTransformOffsetViewportExtension>())
1141 Вызывает DeltaViewportExtensionRegistry.RegisterInternalExtension(FPCGPointDeletionDelta::StaticStruct(), MakeUnique<FPCGPointDeletionViewportExtension>())
1142 Вызывает DeltaViewportExtensionRegistry.RegisterInternalExtension(FPCGPointInsertionDelta::StaticStruct(), MakeUnique<FPCGPointInsertionViewportExtension>())
```

<a id="sym-584931"></a>

## FPCGEditorModule::UnregisterDeltaViewportExtensions

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1145 · function

```
void FPCGEditorModule::UnregisterDeltaViewportExtensions()
```

Передаёт управление DeltaViewportExtensionRegistry.UnregisterAllInternalExtensions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1145–1148

```
1147 Вызывает DeltaViewportExtensionRegistry.UnregisterAllInternalExtensions()
```

<a id="sym-584932"></a>

## FPCGEditorModule::GetConstDeltaViewportExtensionRegistry

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1150 · function

```
const FPCGDeltaViewportExtensionRegistry & FPCGEditorModule::GetConstDeltaViewportExtensionRegistry()
```

Границы Ctags · строки 1150–1153

```
1152 Возвращает FModuleManager::GetModuleChecked<FPCGEditorModule>("PCGEditor").DeltaViewportExtensionRegistry
```

<a id="sym-584933"></a>

## FPCGEditorModule::GetMutableDeltaViewportExtensionRegistry

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1155 · function

```
FPCGDeltaViewportExtensionRegistry & FPCGEditorModule::GetMutableDeltaViewportExtensionRegistry()
```

Границы Ctags · строки 1155–1158

```
1157 Возвращает FModuleManager::GetModuleChecked<FPCGEditorModule>("PCGEditor").DeltaViewportExtensionRegistry
```

<a id="sym-584934"></a>

## FPCGEditorModule::RegisterTrackerFactories

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1160 · function

```
void FPCGEditorModule::RegisterTrackerFactories()
```

AST · строки 1160–1169

```
1162 Объявляет — FPCGChangeTrackingRegistry& TrackingRegistry = FPCGModule::GetMutableChangeTrackingRegistry();
1163 Вызывает TrackingRegistry.RegisterTrackerFactory(FPCGActorTracker::GetName(), FPCGCreateTrackerInstance::CreateStatic(&FPCGActorTracker::MakeInstance))
1164 Вызывает TrackingRegistry.RegisterTrackerFactory(FPCGLandscapeTracker::GetName(), FPCGCreateTrackerInstance::CreateStatic(&FPCGLandscapeTracker::MakeInstance))
1165 Вызывает TrackingRegistry.RegisterTrackerFactory(FPCGMiscTracker::GetName(), FPCGCreateTrackerInstance::CreateStatic(&FPCGMiscTracker::MakeInstance))
1167 Вызывает TrackingRegistry.RegisterHandlerFactory(FPCGComponentChangeHandler::GetName(), FPCGCreateHandlerInstance::CreateStatic(&FPCGComponentChangeHandler::MakeInstance))
1168 Вызывает TrackingRegistry.RegisterHandlerFactory(FPCGRuntimeGenChangeHandler::GetName(), FPCGCreateHandlerInstance::CreateStatic(&FPCGRuntimeGenChangeHandler::MakeInstance))
```

<a id="sym-584935"></a>

## FPCGEditorModule::UnregisterTrackerFactories

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1171 · function

```
void FPCGEditorModule::UnregisterTrackerFactories()
```

AST · строки 1171–1180

```
1173 Объявляет — FPCGChangeTrackingRegistry& TrackingRegistry = FPCGModule::GetMutableChangeTrackingRegistry();
1174 Вызывает TrackingRegistry.UnregisterTrackerFactory(FPCGActorTracker::GetName())
1175 Вызывает TrackingRegistry.UnregisterTrackerFactory(FPCGLandscapeTracker::GetName())
1176 Вызывает TrackingRegistry.UnregisterTrackerFactory(FPCGMiscTracker::GetName())
1178 Вызывает TrackingRegistry.UnregisterHandlerFactory(FPCGComponentChangeHandler::GetName())
1179 Вызывает TrackingRegistry.UnregisterHandlerFactory(FPCGRuntimeGenChangeHandler::GetName())
```

<a id="sym-584936"></a>

## FPCGEditorModule::RegisterPinColorAndIcons

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1182 · function

```
void FPCGEditorModule::RegisterPinColorAndIcons()
```

AST · строки 1182–1277

```
1184 Объявляет — FPCGDataTypeRegistry& InRegistry = FPCGModule::GetMutableDataTypeRegistry();
1187 Вызывает InRegistry.RegisterPinColorFunction(FPCGDataTypeInfoParam::AsId(), [](const FPCGDataTypeIdentifier& InType) { if (PCGEditorGraphSwitches::CVarEnableColorsOnParamPins.GetValueOnAnyThread()) { return GetDefault<UPCGEditorGraphSchema>()->GetMetadataTypeColor(static_cast<EPCGMetadataTypes>(InType.CustomSubtype)); } else { return GetDefault<UPCGEditorSettings>()->ParamDataPinColor; } })
1199 Вызывает InRegistry.RegisterPinColorFunction(FPCGDataTypeInfoPoint::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPCGEditorSettings>()->PointDataPinColor; })
1200 Вызывает InRegistry.RegisterPinColorFunction(FPCGDataTypeInfoConcrete::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPCGEditorSettings>()->ConcreteDataPinColor; })
1201 Вызывает InRegistry.RegisterPinColorFunction(FPCGDataTypeInfoPolygon2D::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPCGEditorSettings>()->Polygon2DDataPinColor; })
1202 Вызывает InRegistry.RegisterPinColorFunction(FPCGDataTypeInfoPolyline::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPCGEditorSettings>()->PolyLineDataPinColor; })
1203 Вызывает InRegistry.RegisterPinColorFunction(FPCGDataTypeInfoLandscape::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPCGEditorSettings>()->LandscapeDataPinColor; })
1204 Вызывает InRegistry.RegisterPinColorFunction(FPCGDataTypeInfoTexture2DSingleBase::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPCGEditorSettings>()->BaseTextureDataPinColor; })
1205 Вызывает InRegistry.RegisterPinColorFunction(FPCGDataTypeInfoTexture2D::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPCGEditorSettings>()->TextureDataPinColor; })
1206 Вызывает InRegistry.RegisterPinColorFunction(FPCGDataTypeInfoRenderTarget2D::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPCGEditorSettings>()->RenderTargetDataPinColor; })
1207 Вызывает InRegistry.RegisterPinColorFunction(FPCGDataTypeInfoVirtualTexture::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPCGEditorSettings>()->VirtualTextureDataPinColor; })
1208 Вызывает InRegistry.RegisterPinColorFunction(FPCGDataTypeInfoSurface::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPCGEditorSettings>()->SurfaceDataPinColor; })
1209 Вызывает InRegistry.RegisterPinColorFunction(FPCGDataTypeInfoVolume::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPCGEditorSettings>()->VolumeDataPinColor; })
1210 Вызывает InRegistry.RegisterPinColorFunction(FPCGDataTypeInfoPrimitive::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPCGEditorSettings>()->PrimitiveDataPinColor; })
1211 Вызывает InRegistry.RegisterPinColorFunction(FPCGDataTypeInfoDynamicMesh::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPCGEditorSettings>()->DynamicMeshPinColor; })
1212 Вызывает InRegistry.RegisterPinColorFunction(FPCGDataTypeInfoSpatial::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPCGEditorSettings>()->SpatialDataPinColor; })
1213 Вызывает InRegistry.RegisterPinColorFunction(FPCGDataTypeInfoStaticMeshResource::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPCGEditorSettings>()->StaticMeshResourcePinColor; })
1214 Вызывает InRegistry.RegisterPinColorFunction(FPCGDataTypeInfoRawBuffer::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPCGEditorSettings>()->RawBufferPinColor; })
1215 Вызывает InRegistry.RegisterPinColorFunction(FPCGDataTypeInfoDataView::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPCGEditorSettings>()->DataViewPinColor; })
1216 Вызывает InRegistry.RegisterPinColorFunction(FPCGDataTypeInfoOther::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPCGEditorSettings>()->UnknownDataPinColor; })
1217 Вызывает InRegistry.RegisterPinColorFunction(FPCGDataTypeInfo::AsId(), [](const FPCGDataTypeIdentifier&) { return GetDefault<UPCGEditorSettings>()->DefaultPinColor; })
1220 Вызывает InRegistry.RegisterPinIconsFunction(FPCGDataTypeInfo::AsId(), [](const FPCGDataTypeIdentifier& InId, const FPCGPinProperties& InProperties, const bool bIsInput) -> TTuple<const FSlateBrush*, const FSlateBrush*> { const bool bIsMultiData = InProperties.bAllowMultipleData; const bool bIsMultiConnections = InProperties.AllowsMultipleConnections(); FName ConnectedBrushName = NAME_None; FName DisconnectedBrushName = NAME_None; if (InId.IsSameType(FPCGDataTypeInfoParam::AsId())) { ConnectedBrushName = bIsInput ? PCGEditorStyleConstants::Pin_Param_IN_C : PCGEditorStyleConstants::Pin_Param_OUT_C; DisconnectedBrushName = bIsInput ? PCGEditorStyleConstants::Pin_Param_IN_DC : PCGEditorStyleConstants::Pin_Param_OUT_DC; } else if (InId.IsSameType(FPCGDataTypeInfoSpatial::AsId())) { ConnectedBrushName = bIsInput ? PCGEditorStyleConstants::Pin_Composite_IN_C : PCGEditorStyleConstants::Pin_Composite_OUT_C; DisconnectedBrushName = bIsInput ? PCGEditorStyleConstants::Pin_Composite_IN_DC : PCGEditorStyleConstants::Pin_Composite_OUT_DC; } else if (InProperties.Usage == EPCGPinUsage::DependencyOnly) { ConnectedBrushName = PCGEditorStyleConstants::Pin_Graph_Dependency_C; DisconnectedBrushName = PCGEditorStyleConstants::Pin_Graph_Dependency_DC; } else { // Node outputs are always single collection (SC). static const FName* PinBrushes[] = { &PCGEditorStyleConstants::Pin_SD_SC_IN_C, &PCGEditorStyleConstants::Pin_SD_SC_IN_DC, &PCGEditorStyleConstants::Pin_SD_MC_IN_C, &PCGEditorStyleConstants::Pin_SD_MC_IN_DC, &PCGEditorStyleConstants::Pin_MD_SC_IN_C, &PCGEditorStyleConstants::Pin_MD_SC_IN_DC, &PCGEditorStyleConstants::Pin_MD_MC_IN_C, &PCGEditorStyleConstants::Pin_MD_MC_IN_DC, &PCGEditorStyleConstants::Pin_SD_SC_OUT_C, &PCGEditorStyleConstants::Pin_SD_SC_OUT_DC, &PCGEditorStyleConstants::Pin_SD_SC_OUT_C, &PCGEditorStyleConstants::Pin_SD_SC_OUT_DC, &PCGEditorStyleConstants::Pin_MD_SC_OUT_C, &PCGEditorStyleConstants::Pin_MD_SC_OUT_DC, &PCGEditorStyleConstants::Pin_MD_SC_OUT_C, &PCGEditorStyleConstants::Pin_MD_SC_OUT_DC }; const int32 ConnectedIndex = (bIsInput ? 0 : 8) + (bIsMultiData ? 4 : 0) + (bIsMultiConnections ? 2 : 0); const int32 DisconnectedIndex = ConnectedIndex + 1; ConnectedBrushName = *PinBrushes[ConnectedIndex]; DisconnectedBrushName = *PinBrushes[DisconnectedIndex]; } const FPCGEditorStyle& EditorStyle = FPCGEditorStyle::Get(); return {EditorStyle.GetBrush(ConnectedBrushName), EditorStyle.GetBrush(DisconnectedBrushName)}; })
```

<a id="sym-584937"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312502

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1188 · function

```
FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312502(const FPCGDataTypeIdentifier& InType)
```

Лямбда AST · строки 1188–1197

```
1187 Захват лямбды — []
1189 Если (PCGEditorGraphSwitches::CVarEnableColorsOnParamPins.GetValueOnAnyThread())
1191   Возвращает GetDefault<UPCGEditorGraphSchema>()->GetMetadataTypeColor(static_cast<EPCGMetadataTypes>(InType.CustomSubtype))
1193 Иначе
1195   Возвращает GetDefault<UPCGEditorSettings>()->ParamDataPinColor
```

<a id="sym-584938"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312602

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1199 · function

```
FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312602(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 1199–1199

```
1199 Захват лямбды — []
1199 Возвращает GetDefault<UPCGEditorSettings>()->PointDataPinColor
```

<a id="sym-584939"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312702

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1200 · function

```
FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312702(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 1200–1200

```
1200 Захват лямбды — []
1200 Возвращает GetDefault<UPCGEditorSettings>()->ConcreteDataPinColor
```

<a id="sym-584940"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312802

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1201 · function

```
FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312802(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 1201–1201

```
1201 Захват лямбды — []
1201 Возвращает GetDefault<UPCGEditorSettings>()->Polygon2DDataPinColor
```

<a id="sym-584941"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312902

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1202 · function

```
FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312902(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 1202–1202

```
1202 Захват лямбды — []
1202 Возвращает GetDefault<UPCGEditorSettings>()->PolyLineDataPinColor
```

<a id="sym-584942"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312a02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1203 · function

```
FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312a02(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 1203–1203

```
1203 Захват лямбды — []
1203 Возвращает GetDefault<UPCGEditorSettings>()->LandscapeDataPinColor
```

<a id="sym-584943"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312b02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1204 · function

```
FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312b02(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 1204–1204

```
1204 Захват лямбды — []
1204 Возвращает GetDefault<UPCGEditorSettings>()->BaseTextureDataPinColor
```

<a id="sym-584944"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312c02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1205 · function

```
FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312c02(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 1205–1205

```
1205 Захват лямбды — []
1205 Возвращает GetDefault<UPCGEditorSettings>()->TextureDataPinColor
```

<a id="sym-584945"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312d02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1206 · function

```
FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312d02(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 1206–1206

```
1206 Захват лямбды — []
1206 Возвращает GetDefault<UPCGEditorSettings>()->RenderTargetDataPinColor
```

<a id="sym-584946"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312e02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1207 · function

```
FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312e02(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 1207–1207

```
1207 Захват лямбды — []
1207 Возвращает GetDefault<UPCGEditorSettings>()->VirtualTextureDataPinColor
```

<a id="sym-584947"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312f02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1208 · function

```
FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d312f02(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 1208–1208

```
1208 Захват лямбды — []
1208 Возвращает GetDefault<UPCGEditorSettings>()->SurfaceDataPinColor
```

<a id="sym-584948"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d313002

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1209 · function

```
FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d313002(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 1209–1209

```
1209 Захват лямбды — []
1209 Возвращает GetDefault<UPCGEditorSettings>()->VolumeDataPinColor
```

<a id="sym-584949"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d313102

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1210 · function

```
FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d313102(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 1210–1210

```
1210 Захват лямбды — []
1210 Возвращает GetDefault<UPCGEditorSettings>()->PrimitiveDataPinColor
```

<a id="sym-584950"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d313202

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1211 · function

```
FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d313202(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 1211–1211

```
1211 Захват лямбды — []
1211 Возвращает GetDefault<UPCGEditorSettings>()->DynamicMeshPinColor
```

<a id="sym-584951"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d313302

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1212 · function

```
FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d313302(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 1212–1212

```
1212 Захват лямбды — []
1212 Возвращает GetDefault<UPCGEditorSettings>()->SpatialDataPinColor
```

<a id="sym-584952"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d313402

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1213 · function

```
FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d313402(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 1213–1213

```
1213 Захват лямбды — []
1213 Возвращает GetDefault<UPCGEditorSettings>()->StaticMeshResourcePinColor
```

<a id="sym-584953"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d313502

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1214 · function

```
FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d313502(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 1214–1214

```
1214 Захват лямбды — []
1214 Возвращает GetDefault<UPCGEditorSettings>()->RawBufferPinColor
```

<a id="sym-584954"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d313602

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1215 · function

```
FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d313602(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 1215–1215

```
1215 Захват лямбды — []
1215 Возвращает GetDefault<UPCGEditorSettings>()->DataViewPinColor
```

<a id="sym-584955"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d313702

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1216 · function

```
FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d313702(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 1216–1216

```
1216 Захват лямбды — []
1216 Возвращает GetDefault<UPCGEditorSettings>()->UnknownDataPinColor
```

<a id="sym-584956"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d313802

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1217 · function

```
FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d313802(const FPCGDataTypeIdentifier&)
```

Лямбда AST · строки 1217–1217

```
1217 Захват лямбды — []
1217 Возвращает GetDefault<UPCGEditorSettings>()->DefaultPinColor
```

<a id="sym-584957"></a>

## FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d313902

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1221 · function

```
TTuple<const FSlateBrush *,const FSlateBrush * > FPCGEditorModule::RegisterPinColorAndIcons::__anon81601d313902(const FPCGDataTypeIdentifier& InId, const FPCGPinProperties& InProperties, const bool bIsInput)
```

Лямбда AST · строки 1221–1276

```
1220 Захват лямбды — []
1222 Объявляет — const bool bIsMultiData = InProperties.bAllowMultipleData;
1223 Объявляет — const bool bIsMultiConnections = InProperties.AllowsMultipleConnections();
1225 Объявляет — FName ConnectedBrushName = NAME_None;
1226 Объявляет — FName DisconnectedBrushName = NAME_None;
1228 Если (InId.IsSameType(FPCGDataTypeInfoParam::AsId()))
1230   Записывает в ConnectedBrushName значение bIsInput ? PCGEditorStyleConstants::Pin_Param_IN_C : PCGEditorStyleConstants::Pin_Param_OUT_C
1231   Записывает в DisconnectedBrushName значение bIsInput ? PCGEditorStyleConstants::Pin_Param_IN_DC : PCGEditorStyleConstants::Pin_Param_OUT_DC
1233 Иначе
1233   Если (InId.IsSameType(FPCGDataTypeInfoSpatial::AsId()))
1235     Записывает в ConnectedBrushName значение bIsInput ? PCGEditorStyleConstants::Pin_Composite_IN_C : PCGEditorStyleConstants::Pin_Composite_OUT_C
1236     Записывает в DisconnectedBrushName значение bIsInput ? PCGEditorStyleConstants::Pin_Composite_IN_DC : PCGEditorStyleConstants::Pin_Composite_OUT_DC
1238   Иначе
1238     Если (InProperties.Usage == EPCGPinUsage::DependencyOnly)
1240       Записывает в ConnectedBrushName значение PCGEditorStyleConstants::Pin_Graph_Dependency_C
1241       Записывает в DisconnectedBrushName значение PCGEditorStyleConstants::Pin_Graph_Dependency_DC
1243     Иначе
1246       Объявляет — static const FName* PinBrushes[] = { &PCGEditorStyleConstants::Pin_SD_SC_IN_C, &PCGEditorStyleConstants::Pin_SD_SC_IN_DC, &PCGEditorStyleConstants::Pin_SD_MC_IN_C, &PCGEditorStyleConstants::Pin_SD_MC_IN_DC, &PCGEditorStyleConstants::Pin_MD_SC_IN_C, &PCGEditorStyleConstants::Pin_MD_SC_IN_DC, &PCGEditorStyleConstants::Pin_MD_MC_IN_C, &PCGEditorStyleConstants::Pin_MD_MC_IN_DC, &PCGEditorStyleConstants::Pin_SD_SC_OUT_C, &PCGEditorStyleConstants::Pin_SD_SC_OUT_DC, &PCGEditorStyleConstants::Pin_SD_SC_OUT_C, &PCGEditorStyleConstants::Pin_SD_SC_OUT_DC, &PCGEditorStyleConstants::Pin_MD_SC_OUT_C, &PCGEditorStyleConstants::Pin_MD_SC_OUT_DC, &PCGEditorStyleConstants::Pin_MD_SC_OUT_C, &PCGEditorStyleConstants::Pin_MD_SC_OUT_DC };
1266       Объявляет — const int32 ConnectedIndex = (bIsInput ? 0 : 8) + (bIsMultiData ? 4 : 0) + (bIsMultiConnections ? 2 : 0);
1267       Объявляет — const int32 DisconnectedIndex = ConnectedIndex + 1;
1269       Записывает в ConnectedBrushName значение *PinBrushes[ConnectedIndex]
1270       Записывает в DisconnectedBrushName значение *PinBrushes[DisconnectedIndex]
1273 Объявляет — const FPCGEditorStyle& EditorStyle = FPCGEditorStyle::Get();
1275 Возвращает {EditorStyle.GetBrush(ConnectedBrushName), EditorStyle.GetBrush(DisconnectedBrushName)}
```

<a id="sym-584958"></a>

## FPCGEditorModule::UnregisterPinColorAndIcons

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1279 · function

```
void FPCGEditorModule::UnregisterPinColorAndIcons()
```

AST · строки 1279–1305

```
1281 Объявляет — FPCGDataTypeRegistry& InRegistry = FPCGModule::GetMutableDataTypeRegistry();
1283 Вызывает InRegistry.UnregisterPinColorFunction(FPCGDataTypeInfo::AsId())
1284 Вызывает InRegistry.UnregisterPinColorFunction(FPCGDataTypeInfoOther::AsId())
1285 Вызывает InRegistry.UnregisterPinColorFunction(FPCGDataTypeInfoStaticMeshResource::AsId())
1286 Вызывает InRegistry.UnregisterPinColorFunction(FPCGDataTypeInfoSpatial::AsId())
1287 Вызывает InRegistry.UnregisterPinColorFunction(FPCGDataTypeInfoDynamicMesh::AsId())
1288 Вызывает InRegistry.UnregisterPinColorFunction(FPCGDataTypeInfoPrimitive::AsId())
1289 Вызывает InRegistry.UnregisterPinColorFunction(FPCGDataTypeInfoVolume::AsId())
1290 Вызывает InRegistry.UnregisterPinColorFunction(FPCGDataTypeInfoSurface::AsId())
1291 Вызывает InRegistry.UnregisterPinColorFunction(FPCGDataTypeInfoVirtualTexture::AsId())
1292 Вызывает InRegistry.UnregisterPinColorFunction(FPCGDataTypeInfoRenderTarget2D::AsId())
1293 Вызывает InRegistry.UnregisterPinColorFunction(FPCGDataTypeInfoTexture2D::AsId())
1294 Вызывает InRegistry.UnregisterPinColorFunction(FPCGDataTypeInfoTexture2DSingleBase::AsId())
1295 Вызывает InRegistry.UnregisterPinColorFunction(FPCGDataTypeInfoLandscape::AsId())
1296 Вызывает InRegistry.UnregisterPinColorFunction(FPCGDataTypeInfoPolyline::AsId())
1297 Вызывает InRegistry.UnregisterPinColorFunction(FPCGDataTypeInfoPolygon2D::AsId())
1298 Вызывает InRegistry.UnregisterPinColorFunction(FPCGDataTypeInfoConcrete::AsId())
1299 Вызывает InRegistry.UnregisterPinColorFunction(FPCGDataTypeInfoPoint::AsId())
1300 Вызывает InRegistry.UnregisterPinColorFunction(FPCGDataTypeInfoParam::AsId())
1301 Вызывает InRegistry.UnregisterPinColorFunction(FPCGDataTypeInfoDataView::AsId())
1304 Вызывает InRegistry.UnregisterPinIconsFunction(FPCGDataTypeInfo::AsId())
```

<a id="sym-584959"></a>

## FPCGEditorModule::OnScheduleGraph

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1307 · function

```
void FPCGEditorModule::OnScheduleGraph(const FPCGStackContext & StackContext)
```

AST · строки 1307–1350

```
1309 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSubsystem::OnScheduleGraph)
1311 Перебор — for (const FPCGStack& Stack : StackContext.GetStacks())
1313   Вызывает GetNodeVisualLogsMutable().ClearLogs(Stack)
1316 Объявляет — IPCGGraphExecutionSource* RootSource = nullptr;
1320 Если (const FPCGStack* BaseStack = StackContext.GetStack(0))
1322   Записывает в RootSource значение const_cast<IPCGGraphExecutionSource*>(BaseStack->GetRootSource())
1324   Если (BaseStack->IsCurrentFrameInRootGraph())
1326     Вызывает ClearExecutionMetadata(RootSource)
1332 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSubsystem::OnScheduleGraph::RecordExecutedStacks)
1333 Объявляет — PCG::TUniqueScopeLock WriteLock(ExecutedStacksLock);
1335 Перебор — for (const FPCGStack& ExecutedStack : StackContext.GetStacks())
1337   Объявляет — FPCGStackSharedPtr SharedStack(MakeShared<FPCGStack>(ExecutedStack));
1339   Объявляет — bool bIsAlreadyInSet = false;
1342   Вызывает ExecutedStacks.Add(SharedStack, &bIsAlreadyInSet)
1344   Если (!bIsAlreadyInSet && RootSource)
1346     Вызывает ExecutedStacksPerSource.FindOrAdd(RootSource).Add(SharedStack)
```

<a id="sym-584960"></a>

## FPCGEditorModule::OnGraphPreSave

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1352 · function

```
void FPCGEditorModule::OnGraphPreSave(UPCGGraph * Graph,FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 1352–1369

```
1354 Если (!Graph || !Graph->PCGEditorGraph)
1356   Завершает вызов без значения
1360 Если (!ObjectSaveContext.IsProceduralSave())
1362   Если (TSharedPtr<FPCGEditor> PCGEditor = Graph->PCGEditorGraph->GetEditor().Pin())
1364     Вызывает PCGEditor->OnGraphPreSave(Graph)
1367   Вызывает Graph->PCGEditorGraph->ReplicateExtraNodes()
```

<a id="sym-584961"></a>

## FPCGEditorModule::ClearExecutionMetadata

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1371 · function

```
void FPCGEditorModule::ClearExecutionMetadata(IPCGGraphExecutionSource * InSource)
```

AST · строки 1371–1380

```
1373 Если (InSource)
1375   Вызывает ClearExecutedStacks(InSource)
1376   Вызывает InSource->GetExecutionState().GetInspection().ClearInspectionData()
1378   Вызывает GetNodeVisualLogsMutable().ClearLogs(InSource)
```

<a id="sym-584962"></a>

## FPCGEditorModule::ClearExecutedStacks

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1382 · function

```
void FPCGEditorModule::ClearExecutedStacks(const IPCGGraphExecutionSource * InRootSource)
```

AST · строки 1382–1399

```
1384 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGEditorModule::ClearExecutedStacksWithComponent)
1385 Если (InRootSource)
1387   Объявляет — PCG::TUniqueScopeLock WriteLock(ExecutedStacksLock);
1389   Если (TSet<FPCGStackSharedPtr>* AllStackForComponent = ExecutedStacksPerSource.Find(InRootSource))
1391     Перебор — for (const FPCGStackSharedPtr& Stack : *AllStackForComponent)
1393       Вызывает ExecutedStacks.Remove(Stack)
1396     Вызывает ExecutedStacksPerSource.Remove(InRootSource)
```

<a id="sym-584963"></a>

## FPCGEditorModule::ClearExecutedStacks

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1401 · function

```
void FPCGEditorModule::ClearExecutedStacks(const UPCGGraph * InContainingGraph)
```

AST · строки 1401–1425

```
1404 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGEditorModule::ClearExecutedStacksWithGraph)
1405 Если (!InContainingGraph)
1407   Завершает вызов без значения
1410 Объявляет — PCG::TUniqueScopeLock WriteLock(ExecutedStacksLock);
1411 Цикл — for (auto Iterator = ExecutedStacks.CreateIterator(); Iterator; ++Iterator)
1413   Объявляет — FPCGStackSharedPtr StackPtr = *Iterator;
1415   Если (StackPtr->HasObject(InContainingGraph))
1417     Вызывает Iterator.RemoveCurrent()
1419     Если (TSet<FPCGStackSharedPtr>* StacksForComponent = ExecutedStacksPerSource.Find(StackPtr->GetRootSource()))
1421       Вызывает StacksForComponent->Remove(StackPtr)
```

<a id="sym-584964"></a>

## FPCGEditorModule::GetExecutedStacksPtrs

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1427 · function

```
TArray<FPCGStackSharedPtr> FPCGEditorModule::GetExecutedStacksPtrs(const FPCGStack & BeginningWithStack)
```

AST · строки 1427–1450

```
1429 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGEditorModule::GetExecutedStacksPtrsWithBeginning)
1430 Объявляет — TArray<FPCGStackSharedPtr> MatchingStacks;
1432 Объявляет — PCG::TSharedScopeLock ReadLock(ExecutedStacksLock);
1433 Объявляет — TSet<FPCGStackSharedPtr>* StacksToTest = ExecutedStacksPerSource.Find(BeginningWithStack.GetRootSource());
1436 Если (!StacksToTest)
1438   Записывает в StacksToTest значение &ExecutedStacks
1441 Перебор — for (const FPCGStackSharedPtr& Stack : *StacksToTest)
1443   Если (Stack->BeginsWith(BeginningWithStack))
1445     Вызывает MatchingStacks.Add(Stack)
1449 Возвращает MatchingStacks
```

<a id="sym-584965"></a>

## FPCGEditorModule::GetExecutedStacksPtrs

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1452 · function

```
TArray<FPCGStackSharedPtr> FPCGEditorModule::GetExecutedStacksPtrs(const IPCGGraphExecutionSource * InSource,const UPCGGraph * InSubgraph,bool bOnlyWithSubgraphAsCurrentFrame)
```

AST · строки 1452–1486

```
1454 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGEditorModule::GetExecutedStacksPtrs)
1455 Объявляет — TArray<FPCGStackSharedPtr> MatchingStacks;
1456 Объявляет — PCG::TSharedScopeLock ReadLock(ExecutedStacksLock);
1458 Объявляет — TSet<FPCGStackSharedPtr>* ComponentSet = nullptr;
1459 Объявляет — TSet<FPCGStackSharedPtr>* GraphSet = nullptr;
1461 Если (InSource)
1463   Записывает в ComponentSet значение ExecutedStacksPerSource.Find(InSource)
1466 Если (!ComponentSet)
1468   Записывает в ComponentSet значение &ExecutedStacks
1471 Объявляет — auto StackMatches = [bOnlyWithSubgraphAsCurrentFrame, InSubgraph](const FPCGStackSharedPtr& Stack) -> bool { return ((bOnlyWithSubgraphAsCurrentFrame && Stack->GetGraphForCurrentFrame() == InSubgraph) || (!bOnlyWithSubgraphAsCurrentFrame && Stack->HasObject(InSubgraph))); };
1477 Перебор — for (const FPCGStackSharedPtr& Stack : *ComponentSet)
1479   Если (StackMatches(Stack))
1481     Вызывает MatchingStacks.Add(Stack)
1485 Возвращает MatchingStacks
```

<a id="sym-584966"></a>

## FPCGEditorModule::GetExecutedStacksPtrs::__anon81601d313a02

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1472 · function

```
bool FPCGEditorModule::GetExecutedStacksPtrs::__anon81601d313a02(const FPCGStackSharedPtr& Stack)
```

Лямбда AST · строки 1472–1475

```
1471 Захват лямбды — [bOnlyWithSubgraphAsCurrentFrame, InSubgraph]
1473 Возвращает ((bOnlyWithSubgraphAsCurrentFrame && Stack->GetGraphForCurrentFrame() == InSubgraph) || (!bOnlyWithSubgraphAsCurrentFrame && Stack->HasObject(InSubgraph)))
```

<a id="sym-584967"></a>

## FPCGEditorModule::NotifyGraphChanged

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1488 · function

```
void FPCGEditorModule::NotifyGraphChanged(UPCGGraph * InGraph,EPCGChangeType ChangeType)
```

AST · строки 1488–1496

```
1490 Если (!!(ChangeType & (EPCGChangeType::Structural | EPCGChangeType::GenerationGrid)))
1494   Вызывает ClearExecutedStacks(InGraph)
```

<a id="sym-584968"></a>

## IMPLEMENT_MODULE

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1498 · prototype

```
IMPLEMENT_MODULE(FPCGEditorModule,PCGEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-584969"></a>

## DEFINE_LOG_CATEGORY

Plugins/PCG/Source/PCGEditor/Private/PCGEditorModule.cpp, строка 1500 · prototype

```
DEFINE_LOG_CATEGORY(LogPCGEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-584970"></a>

## PCGEditorProgressNotification::SProgressNotificationWidget::SLATE_BEGIN_ARGS

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.cpp, строка 22 · function

```
PCGEditorProgressNotification::SProgressNotificationWidget::SLATE_BEGIN_ARGS(SProgressNotificationWidget)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-584971"></a>

## PCGEditorProgressNotification::SProgressNotificationWidget::Construct

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.cpp, строка 27 · function

```
void PCGEditorProgressNotification::SProgressNotificationWidget::Construct(const FArguments & InArgs)
```

AST · строки 27–123

```
29 Записывает в ProgressNotification значение InArgs._ProgressNotification
30 Если (TWeakPtr<IPCGEditorProgressNotification> ProgressNotificationWeakPtr = ProgressNotification.Get(); ProgressNotificationWeakPtr.IsValid())
32   Если (TSharedPtr<IPCGEditorProgressNotification> ProgressNotificationPtr = ProgressNotificationWeakPtr.Pin())
34     Записывает в TextFormat значение ProgressNotificationPtr->GetTextFormat()
35     Записывает в NumTasks значение ProgressNotificationPtr->GetNumTasks()
39 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SImage) .Image(FPCGEditorStyle::Get().GetBrush("PCG.EditorIcon")) ] + SHorizontalBox::Slot() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 3.0f, 0.0f, 2.0f) [ SAssignNew(ProgressTextWidget, STextBlock) .Font(FAppStyle::Get().GetFontStyle("NotificationList.FontBold")) ] + SVerticalBox::Slot() [ SNew(SBox) .HeightOverride(8.f) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Center) .Padding(1.0f, 0.0f) [ SAssignNew(ProgressBar, SProgressBar) .Percent(0.0f) ] + SOverlay::Slot() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("StatusBar.ProgressOverlay")) .Visibility(EVisibility::HitTestInvisible) ] ] ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SAssignNew(PercentText, STextBlock) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 5.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SNew(SButton) .Text(NSLOCTEXT("PCGEditorProgressNotification", "CancelButtonText", "Cancel")) .Visibility_Lambda([this]() { TWeakPtr<IPCGEditorProgressNotification> ProgressNotificationPtr = ProgressNotification.Get(); if (ProgressNotificationPtr.IsValid() && ProgressNotificationPtr.Pin()->CanCancel()) { return EVisibility::Visible; } return EVisibility::Collapsed; }) .OnClicked_Lambda([this]() { TWeakPtr<IPCGEditorProgressNotification> ProgressNotificationPtr = ProgressNotification.Get(); if (ProgressNotificationPtr.IsValid()) { ProgressNotificationPtr.Pin()->Cancel(); } return FReply::Handled(); }) ] ]
```

<a id="sym-584972"></a>

## PCGEditorProgressNotification::SProgressNotificationWidget::Construct::__anondf4889670102

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.cpp, строка 104 · function

```
PCGEditorProgressNotification::SProgressNotificationWidget::Construct::__anondf4889670102()
```

Лямбда AST · строки 104–111

```
103 Захват лямбды — [this]
105 Объявляет — TWeakPtr<IPCGEditorProgressNotification> ProgressNotificationPtr = ProgressNotification.Get();
106 Если (ProgressNotificationPtr.IsValid() && ProgressNotificationPtr.Pin()->CanCancel())
108   Возвращает EVisibility::Visible
110 Возвращает EVisibility::Collapsed
```

<a id="sym-584973"></a>

## PCGEditorProgressNotification::SProgressNotificationWidget::Construct::__anondf4889670202

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.cpp, строка 113 · function

```
PCGEditorProgressNotification::SProgressNotificationWidget::Construct::__anondf4889670202()
```

Лямбда AST · строки 113–120

```
112 Захват лямбды — [this]
114 Объявляет — TWeakPtr<IPCGEditorProgressNotification> ProgressNotificationPtr = ProgressNotification.Get();
115 Если (ProgressNotificationPtr.IsValid())
117   Вызывает ProgressNotificationPtr.Pin()->Cancel()
119 Возвращает FReply::Handled()
```

<a id="sym-584974"></a>

## PCGEditorProgressNotification::SProgressNotificationWidget::Tick

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.cpp, строка 125 · function

```
void PCGEditorProgressNotification::SProgressNotificationWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 125–149

```
127 Объявляет — uint32 NumTasksDone = NumTasks;
128 Объявляет — float PercentDone = 1.0f;
131 Объявляет — TWeakPtr<IPCGEditorProgressNotification> ProgressNotificationWeakPtr = ProgressNotification.Get();
132 Объявляет — TSharedPtr<IPCGEditorProgressNotification> ProgressNotificationPtr = ProgressNotificationWeakPtr.IsValid() ? ProgressNotificationWeakPtr.Pin() : nullptr;
133 Если (ProgressNotificationPtr)
135   Записывает в NumTasks значение ProgressNotificationPtr->GetNumTasks()
136   Записывает в NumTasksDone значение ProgressNotificationPtr->GetNumTasksDone()
137   Записывает в PercentDone значение NumTasks == 0 ? 1.0f : FMath::Clamp((float)NumTasksDone / NumTasks, 0.0f, 1.0f)
140 Объявляет — FFormatNamedArguments Args;
142 Вызывает Args.Add(TEXT("ProgressMessage"), FText::Format(TextFormat, FText::AsNumber(NumTasks)))
143 Вызывает Args.Add(TEXT("NumTasks"), FText::AsNumber(NumTasks))
144 Вызывает Args.Add(TEXT("NumTasksDone"), FText::AsNumber(NumTasksDone))
146 Вызывает ProgressTextWidget->SetText(FText::Format(NSLOCTEXT("PCGEditorProgressNotification", "ProgressText", "{ProgressMessage} ({NumTasksDone}/{NumTasks})"), Args))
147 Вызывает PercentText->SetText(FText::AsPercent(PercentDone))
148 Вызывает ProgressBar->SetPercent(PercentDone)
```

<a id="sym-584975"></a>

## PCGEditorProgressNotification::SProgressNotificationWidget::SetProgressText

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.cpp, строка 151 · function

```
void PCGEditorProgressNotification::SProgressNotificationWidget::SetProgressText(FText ProgressText)
```

Передаёт управление ProgressTextWidget->SetText с аргументами ProgressText. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает ProgressTextWidget->SetText(ProgressText)
```

<a id="sym-584976"></a>

## PCGEditorProgressNotification::SProgressNotificationWidget::SetProgressPercent

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.cpp, строка 156 · function

```
void PCGEditorProgressNotification::SProgressNotificationWidget::SetProgressPercent(float Percent)
```

AST · строки 156–160

```
158 Вызывает ProgressBar->SetPercent(Percent)
159 Вызывает PercentText->SetText(FText::AsPercent(Percent))
```

<a id="sym-584977"></a>

## PCGEditorProgressNotification::SProgressNotificationWidget::OnSetCompletionState

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.cpp, строка 163 · function

```
void PCGEditorProgressNotification::SProgressNotificationWidget::OnSetCompletionState(SNotificationItem::ECompletionState)
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-584978"></a>

## PCGEditorProgressNotification::SProgressNotificationWidget::AsWidget

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.cpp, строка 165 · function

```
TSharedRef<SWidget> PCGEditorProgressNotification::SProgressNotificationWidget::AsWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает AsShared()
```

<a id="sym-584979"></a>

## FPCGEditorProgressNotification::FPCGEditorProgressNotification

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.cpp, строка 182 · function

```
FPCGEditorProgressNotification::FPCGEditorProgressNotification(const FTextFormat & InTextFormat,bool bInCanCancel)
```

AST · строки 182–185

```
183 Инициализирует — : NumTasks(0), NumTasksDone(0), NumTasksRemaining(0), bCanCancel(bInCanCancel), TextFormat(InTextFormat)
184 Пустое тело функции.
```

<a id="sym-584980"></a>

## FPCGEditorProgressNotification::~FPCGEditorProgressNotification

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.cpp, строка 187 · function

```
FPCGEditorProgressNotification::~FPCGEditorProgressNotification()
```

AST · строки 187–194

```
189 Если (NotificationItem.IsValid())
191   Вызывает NotificationItem->ExpireAndFadeout()
192   Записывает в NotificationItem значение nullptr
```

<a id="sym-584981"></a>

## FPCGEditorProgressNotification::Update

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.cpp, строка 196 · function

```
void FPCGEditorProgressNotification::Update(uint32 InNumRemainingTasks)
```

AST · строки 196–216

```
198 Объявляет — uint32 NumNewTasks = FMath::Max(0, (int32)InNumRemainingTasks - (int32)NumTasksRemaining);
200 Обновляет NumTasks операцией += с NumNewTasks
202 Записывает в NumTasksDone значение NumTasks - InNumRemainingTasks
203 Записывает в NumTasksRemaining значение InNumRemainingTasks
205 Если (NumTasks > 0 && !NotificationItem)
207   Объявляет — FNotificationInfo ProgressNotification(FText::GetEmpty());
209   Записывает в ProgressNotification.ContentWidget значение SNew(PCGEditorProgressNotification::SProgressNotificationWidget).ProgressNotification(AsWeak())
210   Записывает в ProgressNotification.bAllowThrottleWhenFrameRateIsLow значение false
211   Записывает в ProgressNotification.bFireAndForget значение false
212   Записывает в ProgressNotification.ExpireDuration значение 1.0f
213   Записывает в ProgressNotification.FadeOutDuration значение 0.5f
214   Записывает в NotificationItem значение FSlateNotificationManager::Get().AddNotification(ProgressNotification)
```

<a id="sym-584982"></a>

## FPCGEditorProgressNotification::FPCGEditorProgressNotification

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.h, строка 14 · prototype

```
FPCGEditorProgressNotification::FPCGEditorProgressNotification(const FTextFormat & InTextFormat,bool bInCanCancel)
```

[Разбор связанной реализации](symbols-0585.md#sym-584979)

<a id="sym-584983"></a>

## FPCGEditorProgressNotification::~FPCGEditorProgressNotification

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.h, строка 15 · prototype

```
FPCGEditorProgressNotification::~FPCGEditorProgressNotification()
```

[Разбор связанной реализации](symbols-0585.md#sym-584980)

<a id="sym-584984"></a>

## FPCGEditorProgressNotification::Update

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.h, строка 17 · prototype

```
void FPCGEditorProgressNotification::Update(uint32 InNumRemainingTasks)
```

[Разбор связанной реализации](symbols-0585.md#sym-584981)

<a id="sym-584985"></a>

## FPCGEditorProgressNotification::DECLARE_DERIVED_EVENT

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.h, строка 19 · prototype

```
FPCGEditorProgressNotification::DECLARE_DERIVED_EVENT(FPCGEditorProgressNotification,IPCGEditorProgressNotification::FCancelTasksEvent,FCancelTasksEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-584986"></a>

## FPCGEditorProgressNotification::OnCancelTasks

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.h, строка 20 · function

```
FCancelTasksEvent & FPCGEditorProgressNotification::OnCancelTasks()
```

Границы Ctags · строки 20–20

```
20 Возвращает CancelTasksEvent
```

<a id="sym-584987"></a>

## FPCGEditorProgressNotification::GetNumTasks

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.h, строка 22 · function

```
uint32 FPCGEditorProgressNotification::GetNumTasks() const
```

AST · строки 22–22

```
22 Возвращает NumTasks
```

<a id="sym-584988"></a>

## FPCGEditorProgressNotification::GetNumTasksDone

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.h, строка 23 · function

```
uint32 FPCGEditorProgressNotification::GetNumTasksDone() const
```

AST · строки 23–23

```
23 Возвращает NumTasksDone
```

<a id="sym-584989"></a>

## FPCGEditorProgressNotification::GetTextFormat

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.h, строка 24 · function

```
const FTextFormat & FPCGEditorProgressNotification::GetTextFormat() const
```

Границы Ctags · строки 24–24

```
24 Возвращает TextFormat
```

<a id="sym-584990"></a>

## FPCGEditorProgressNotification::Cancel

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.h, строка 26 · function

```
void FPCGEditorProgressNotification::Cancel()
```

AST · строки 26–26

```
26 Вызывает OnCancelTasks().Broadcast()
```

<a id="sym-584991"></a>

## FPCGEditorProgressNotification::CanCancel

Plugins/PCG/Source/PCGEditor/Private/PCGEditorProgressNotification.h, строка 27 · function

```
bool FPCGEditorProgressNotification::CanCancel() const
```

AST · строки 27–27

```
27 Возвращает bCanCancel
```

<a id="sym-584992"></a>

## UPCGEditorProjectSettings::UPCGEditorProjectSettings

Plugins/PCG/Source/PCGEditor/Private/PCGEditorSettings.cpp, строка 13 · function

```
UPCGEditorProjectSettings::UPCGEditorProjectSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-584993"></a>

## UPCGEditorSettings::UPCGEditorSettings

Plugins/PCG/Source/PCGEditor/Private/PCGEditorSettings.cpp, строка 18 · function

```
UPCGEditorSettings::UPCGEditorSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–64

```
19 Инициализирует — : Super(ObjectInitializer)
21 Записывает в DefaultNodeColor значение FLinearColor(0.4f, 0.62f, 1.0f)
22 Записывает в InstancedNodeBodyTintColor значение FLinearColor(0.5f, 0.5f, 0.5f)
23 Записывает в InputOutputNodeColor значение FLinearColor(1.0f, 0.0f, 0.0f)
24 Записывает в SetOperationNodeColor значение FLinearColor(1.0f, 0.2f, 1.0f)
25 Записывает в DensityOperationNodeColor значение FLinearColor(0.2f, 0.59f, 0.99f)
26 Записывает в BlueprintNodeColor значение FLinearColor(0.02f, 0.18f, 1.0f)
27 Записывает в MetadataNodeColor значение FLinearColor(1.0f, 0.99f, 0.99f)
28 Записывает в FilterNodeColor значение FLinearColor(0.24f, 0.09f, 0.85f)
29 Записывает в SamplerNodeColor значение FLinearColor(0.0f, 0.0f, 0.0f)
30 Записывает в SpawnerNodeColor значение FLinearColor(0.0f, 1.0f, 0.69f)
31 Записывает в SubgraphNodeColor значение FLinearColor(1.0f, 0.05f, 0.05f)
32 Записывает в EmbeddedSubgraphNodeColor значение FLinearColor(0.225f, 0.f, 0.f)
33 Записывает в ParamDataNodeColor значение FLinearColor(1.0f, 0.38f, 0.02f)
34 Записывает в DebugNodeColor значение FLinearColor(1.0f, 0.0f, 1.0f)
35 Записывает в ControlFlowNodeColor значение FLinearColor(0.0f, 1.0f, 0.0f)
36 Записывает в PointOpsNodeColor значение FLinearColor(0.0f, 0.04f, 0.23f)
37 Записывает в HierarchicalGenerationNodeColor значение FLinearColor(1.0f, 0.132868f, 0.0f)
38 Записывает в GraphParametersNodeColor значение FLinearColor::Yellow
39 Записывает в RerouteNodeColor значение FLinearColor(0.5f, 1.0f, 0.83f)
40 Записывает в DynamicMeshNodeColor значение FLinearColor(0.42f, 0.25f, 1.0f)
41 Записывает в ResourceNodeColor значение FLinearColor(1.0f, 0.0f, 1.0f)
43 Записывает в DefaultPinColor значение FLinearColor(0.29f, 0.29f, 0.29f)
44 Записывает в SpatialDataPinColor значение FLinearColor(1.0f, 1.0f, 1.0f)
45 Записывает в ConcreteDataPinColor значение FLinearColor(0.45f, 0.38f, 0.96f)
46 Записывает в PointDataPinColor значение FLinearColor(0.05f, 0.25f, 1.0f)
47 Записывает в PolyLineDataPinColor значение FLinearColor(0.05f, 0.75f, 0.82f)
48 Записывает в Polygon2DDataPinColor значение FLinearColor(0.055f, 0.65f, 0.515f)
49 Записывает в SurfaceDataPinColor значение FLinearColor(0.06f, 0.55f, 0.21f)
50 Записывает в LandscapeDataPinColor значение FLinearColor(0.66f, 0.66f, 0.07f)
51 Записывает в BaseTextureDataPinColor значение FLinearColor(0.81f, 0.28f, 0.22f)
52 Записывает в TextureDataPinColor значение FLinearColor(0.79f, 0.08f, 0.01f)
53 Записывает в DataViewPinColor значение FLinearColor(0.69f, 0.92f, 0.23f)
54 Записывает в RenderTargetDataPinColor значение FLinearColor(0.8f, 0.18f, 0.12f)
55 Записывает в VirtualTextureDataPinColor значение FLinearColor(0.8f, 0.48f, 0.22f)
56 Записывает в VolumeDataPinColor значение FLinearColor(0.79f, 0.06f, 0.5f)
57 Записывает в PrimitiveDataPinColor значение FLinearColor(0.22f, 0.05f, 1.0f)
58 Записывает в DynamicMeshPinColor значение FLinearColor(0.42f, 0.25f, 1.0f)
59 Записывает в StaticMeshResourcePinColor значение FLinearColor(0.82f, 0.25f, 0.1f)
60 Записывает в RawBufferPinColor значение FLinearColor(0.6f, 0.7f, 1.0f)
62 Записывает в ParamDataPinColor значение FLinearColor(1.0f, 0.38f, 0.02f)
63 Записывает в UnknownDataPinColor значение FLinearColor(0.3f, 0.3f, 0.3f)
```

<a id="sym-584994"></a>

## UPCGEditorSettings::GetColor

Plugins/PCG/Source/PCGEditor/Private/PCGEditorSettings.cpp, строка 66 · function

```
FLinearColor UPCGEditorSettings::GetColor(UPCGSettings * Settings) const
```

AST · строки 66–137

```
68 Если (!Settings)
70   Возвращает DefaultNodeColor
74 Если (const FLinearColor* Override = OverrideNodeColorByClass.Find(Settings->GetClass()))
76   Возвращает *Override
80 Выбор ветви — switch (Settings->GetType())
82   Ветка EPCGSettingsType::InputOutput
83     Возвращает InputOutputNodeColor
84   Ветка EPCGSettingsType::Spatial
85     Возвращает SetOperationNodeColor
86   Ветка EPCGSettingsType::Density
87     Возвращает DensityOperationNodeColor
88   Ветка EPCGSettingsType::Blueprint
89     Возвращает BlueprintNodeColor
90   Ветка EPCGSettingsType::Metadata
91     Возвращает MetadataNodeColor
92   Ветка EPCGSettingsType::Filter
93     Возвращает FilterNodeColor
94   Ветка EPCGSettingsType::Sampler
95     Возвращает SamplerNodeColor
96   Ветка EPCGSettingsType::Spawner
97     Возвращает SpawnerNodeColor
98   Ветка EPCGSettingsType::Subgraph
100     Если (UPCGBaseSubgraphSettings* SubGraphSettings = Cast<UPCGBaseSubgraphSettings>(Settings))
102       Если (UPCGGraph* Subgraph = SubGraphSettings->GetSubgraph(); Subgraph && Subgraph->IsEmbeddedSubgraph())
104         Возвращает EmbeddedSubgraphNodeColor
108     Возвращает SubgraphNodeColor
110   Ветка EPCGSettingsType::Debug
111     Возвращает DebugNodeColor
112   Ветка EPCGSettingsType::Param
113     Возвращает ParamDataNodeColor
114   Ветка EPCGSettingsType::HierarchicalGeneration
115     Возвращает HierarchicalGenerationNodeColor
116   Ветка EPCGSettingsType::ControlFlow
117     Возвращает ControlFlowNodeColor
118   Ветка EPCGSettingsType::PointOps
119     Возвращает PointOpsNodeColor
120   Ветка EPCGSettingsType::GraphParameters
123     Объявляет — const TArray<FPCGPinProperties> Properties = Settings->OutputPinProperties();
124     Возвращает !Properties.IsEmpty() ? FPCGModule::GetConstDataTypeRegistry().GetPinColor(Properties[0].AllowedTypes) : GraphParametersNodeColor
126   Ветка EPCGSettingsType::Reroute
127     Возвращает RerouteNodeColor
128   Ветка EPCGSettingsType::DynamicMesh
129     Возвращает DynamicMeshNodeColor
130   Ветка EPCGSettingsType::Resource
131     Возвращает ResourceNodeColor
132   Ветка EPCGSettingsType::Generic
133   Ветка default
135     Возвращает DefaultNodeColor
```

<a id="sym-584995"></a>

## UPCGEditorSettings::GetPinColor

Plugins/PCG/Source/PCGEditor/Private/PCGEditorSettings.cpp, строка 139 · function

```
FLinearColor UPCGEditorSettings::GetPinColor(const FEdGraphPinType & PinType) const
```

AST · строки 139–213

```
141 Если (PinType.PinCategory == FPCGEditorCommon::ConcreteDataType)
144   Если (PinType.PinSubCategory == FPCGEditorCommon::PointDataType)
146     Возвращает PointDataPinColor
148   Иначе
148     Если (PinType.PinSubCategory == FPCGEditorCommon::PolyLineDataType)
150       Возвращает PolyLineDataPinColor
152     Иначе
152       Если (PinType.PinSubCategory == FPCGEditorCommon::LandscapeDataType)
154         Возвращает LandscapeDataPinColor
156       Иначе
156         Если (PinType.PinSubCategory == FPCGEditorCommon::BaseTextureDataType)
158           Возвращает BaseTextureDataPinColor
160         Иначе
160           Если (PinType.PinSubCategory == FPCGEditorCommon::TextureDataType)
162             Возвращает TextureDataPinColor
164           Иначе
164             Если (PinType.PinSubCategory == FPCGEditorCommon::RenderTargetDataType)
166               Возвращает RenderTargetDataPinColor
168             Иначе
168               Если (PinType.PinSubCategory == FPCGEditorCommon::VirtualTextureDataType)
170                 Возвращает VirtualTextureDataPinColor
172               Иначе
172                 Если (PinType.PinSubCategory == FPCGEditorCommon::SurfaceDataType)
174                   Возвращает SurfaceDataPinColor
176                 Иначе
176                   Если (PinType.PinSubCategory == FPCGEditorCommon::VolumeDataType)
178                     Возвращает VolumeDataPinColor
180                   Иначе
180                     Если (PinType.PinSubCategory == FPCGEditorCommon::DynamicMeshDataType)
182                       Возвращает DynamicMeshPinColor
184                     Иначе
184                       Если (PinType.PinSubCategory == FPCGEditorCommon::PrimitiveDataType)
186                         Возвращает PrimitiveDataPinColor
188                       Иначе
190                         Возвращает ConcreteDataPinColor
193 Иначе
193   Если (PinType.PinCategory == FPCGEditorCommon::SpatialDataType)
195     Возвращает SpatialDataPinColor
197   Иначе
197     Если (PinType.PinSubCategory == FPCGEditorCommon::StaticMeshResourceDataType)
199       Возвращает StaticMeshResourcePinColor
201     Иначе
201       Если (PinType.PinCategory == FPCGEditorCommon::ParamDataType)
203         Возвращает ParamDataPinColor
205       Иначе
205         Если (PinType.PinCategory == FPCGEditorCommon::OtherDataType)
207           Возвращает UnknownDataPinColor
209         Иначе
211           Возвращает DefaultPinColor
```

<a id="sym-584996"></a>

## FPCGEditorStyle::Register

Plugins/PCG/Source/PCGEditor/Private/PCGEditorStyle.cpp, строка 17 · function

```
void FPCGEditorStyle::Register()
```

AST · строки 17–20

```
19 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-584997"></a>

## FPCGEditorStyle::Unregister

Plugins/PCG/Source/PCGEditor/Private/PCGEditorStyle.cpp, строка 22 · function

```
void FPCGEditorStyle::Unregister()
```

AST · строки 22–25

```
24 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-584998"></a>

## FPCGEditorStyle::FPCGEditorStyle

Plugins/PCG/Source/PCGEditor/Private/PCGEditorStyle.cpp, строка 27 · function

```
FPCGEditorStyle::FPCGEditorStyle()
```

AST · строки 27–202

```
27 Инициализирует — : FSlateStyleSet("PCGEditorStyle")
29 Объявляет — static const FVector2D Icon16x16(16.0f, 16.0f);
30 Объявляет — static const FVector2D Icon20x20(20.0f, 20.0f);
31 Объявляет — static const FVector2D Icon32x32(32.0f, 32.0f);
32 Объявляет — static const FVector2D Icon64x64(64.0f, 64.0f);
33 Объявляет — static const FVector2D Icon128x128(128.0f, 128.0f);
35 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
36 Вызывает SetContentRoot(IPluginManager::Get().FindPlugin("PCG")->GetBaseDir() / TEXT("Content"))
38 Вызывает Set("PCG.NodeOverlay.Debug", new CORE_IMAGE_BRUSH_SVG("Starship/Blueprints/Breakpoint_Valid", Icon20x20, FSlateColor(FColor::Cyan)))
39 Вызывает Set("PCG.NodeOverlay.Inspect", new CORE_IMAGE_BRUSH_SVG("Starship/Blueprints/Breakpoint_Valid", Icon20x20, FSlateColor(FColor::Orange)))
40 Вызывает Set("PCG.NodeOverlay.OnInactiveBranch", new CORE_IMAGE_BRUSH_SVG("Starship/Blueprints/CompileStatus_Fail_Badge", Icon20x20, FSlateColor(FColor::White)))
41 Вызывает Set("PCG.NodeOverlay.GPUUpload", new CORE_IMAGE_BRUSH("Common/UpArrow", Icon16x16, FSlateColor(FColor::Yellow)))
42 Вызывает Set("PCG.NodeOverlay.GPUReadback", new CORE_IMAGE_BRUSH("Common/DownArrow", Icon16x16, FSlateColor(FColor::Yellow)))
44 Объявляет — static const FVector2D PinSize(22.0f, 22.0f);
45 Вызывает Set(PCGEditorStyleConstants::Pin_SD_SC_IN_C, new IMAGE_BRUSH_SVG("Style/PCG_Graph_SD_SC_IN", PinSize))
46 Вызывает Set(PCGEditorStyleConstants::Pin_SD_SC_IN_DC, new IMAGE_BRUSH_SVG("Style/PCG_Graph_SD_SC_IN_Unplugged", PinSize))
47 Вызывает Set(PCGEditorStyleConstants::Pin_SD_SC_OUT_C, new IMAGE_BRUSH_SVG("Style/PCG_Graph_SD_SC_OUT", PinSize))
48 Вызывает Set(PCGEditorStyleConstants::Pin_SD_SC_OUT_DC, new IMAGE_BRUSH_SVG("Style/PCG_Graph_SD_SC_OUT_Unplugged", PinSize))
50 Вызывает Set(PCGEditorStyleConstants::Pin_SD_MC_IN_C, new IMAGE_BRUSH_SVG("Style/PCG_Graph_SD_MC_IN", PinSize))
51 Вызывает Set(PCGEditorStyleConstants::Pin_SD_MC_IN_DC, new IMAGE_BRUSH_SVG("Style/PCG_Graph_SD_MC_IN_Unplugged", PinSize))
52 Вызывает Set(PCGEditorStyleConstants::Pin_SD_MC_OUT_C, new IMAGE_BRUSH_SVG("Style/PCG_Graph_SD_MC_OUT", PinSize))
53 Вызывает Set(PCGEditorStyleConstants::Pin_SD_MC_OUT_DC, new IMAGE_BRUSH_SVG("Style/PCG_Graph_SD_MC_OUT_Unplugged", PinSize))
55 Вызывает Set(PCGEditorStyleConstants::Pin_MD_SC_IN_C, new IMAGE_BRUSH_SVG("Style/PCG_Graph_MD_SC_IN", PinSize))
56 Вызывает Set(PCGEditorStyleConstants::Pin_MD_SC_IN_DC, new IMAGE_BRUSH_SVG("Style/PCG_Graph_MD_SC_IN_Unplugged", PinSize))
57 Вызывает Set(PCGEditorStyleConstants::Pin_MD_SC_OUT_C, new IMAGE_BRUSH_SVG("Style/PCG_Graph_MD_SC_OUT", PinSize))
58 Вызывает Set(PCGEditorStyleConstants::Pin_MD_SC_OUT_DC, new IMAGE_BRUSH_SVG("Style/PCG_Graph_MD_SC_OUT_Unplugged", PinSize))
60 Вызывает Set(PCGEditorStyleConstants::Pin_MD_MC_IN_C, new IMAGE_BRUSH_SVG("Style/PCG_Graph_MD_MC_IN", PinSize))
61 Вызывает Set(PCGEditorStyleConstants::Pin_MD_MC_IN_DC, new IMAGE_BRUSH_SVG("Style/PCG_Graph_MD_MC_IN_Unplugged", PinSize))
62 Вызывает Set(PCGEditorStyleConstants::Pin_MD_MC_OUT_C, new IMAGE_BRUSH_SVG("Style/PCG_Graph_MD_MC_OUT", PinSize))
63 Вызывает Set(PCGEditorStyleConstants::Pin_MD_MC_OUT_DC, new IMAGE_BRUSH_SVG("Style/PCG_Graph_MD_MC_OUT_Unplugged", PinSize))
65 Вызывает Set(PCGEditorStyleConstants::Pin_Param_IN_C, new IMAGE_BRUSH_SVG("Style/PCG_Graph_Param_IN", PinSize))
66 Вызывает Set(PCGEditorStyleConstants::Pin_Param_IN_DC, new IMAGE_BRUSH_SVG("Style/PCG_Graph_Param_IN_Unplugged", PinSize))
67 Вызывает Set(PCGEditorStyleConstants::Pin_Param_OUT_C, new IMAGE_BRUSH_SVG("Style/PCG_Graph_Param_OUT", PinSize))
68 Вызывает Set(PCGEditorStyleConstants::Pin_Param_OUT_DC, new IMAGE_BRUSH_SVG("Style/PCG_Graph_Param_OUT_Unplugged", PinSize))
70 Вызывает Set(PCGEditorStyleConstants::Pin_Composite_IN_C, new IMAGE_BRUSH_SVG("Style/PCG_Graph_Composite_IN", PinSize))
71 Вызывает Set(PCGEditorStyleConstants::Pin_Composite_IN_DC, new IMAGE_BRUSH_SVG("Style/PCG_Graph_Composite_IN_Unplugged", PinSize))
72 Вызывает Set(PCGEditorStyleConstants::Pin_Composite_OUT_C, new IMAGE_BRUSH_SVG("Style/PCG_Graph_Composite_OUT", PinSize))
73 Вызывает Set(PCGEditorStyleConstants::Pin_Composite_OUT_DC, new IMAGE_BRUSH_SVG("Style/PCG_Graph_Composite_OUT_Unplugged", PinSize))
75 Вызывает Set(PCGEditorStyleConstants::Pin_Required, new IMAGE_BRUSH_SVG("Style/PCG_Graph_RequiredPin_IN", FVector2D(8.0f, 22.0f)))
77 Вызывает Set(PCGEditorStyleConstants::Pin_Graph_Dependency_C, new IMAGE_BRUSH_SVG("Style/PCG_Graph_Dependency", PinSize))
78 Вызывает Set(PCGEditorStyleConstants::Pin_Graph_Dependency_DC, new IMAGE_BRUSH_SVG("Style/PCG_Graph_Dependency_Unplugged", PinSize))
80 Вызывает Set(PCGEditorStyleConstants::Node_Overlay_Inactive, new IMAGE_BRUSH_SVG("Style/PCG_Node_Overlay_Inactive", Icon20x20))
82 Вызывает Set(PCGNodeConstants::Icons::CompactNodeFilter, new IMAGE_BRUSH_SVG("Style/PCG_Graph_Filter", FVector2D(28.0f, 28.0f)))
83 Вызывает Set(PCGNodeConstants::Icons::CompactNodeConvert, new IMAGE_BRUSH_SVG("Style/PCG_Graph_To", PinSize))
85 Вызывает Set(PCGEditorStyleConstants::NodeFilter, new IMAGE_BRUSH_SVG("Style/PCG_Graph_Filter", Icon16x16))
86 Вызывает Set(PCGEditorStyleConstants::NodeConvert, new IMAGE_BRUSH_SVG("Style/PCG_Graph_To", Icon16x16))
88 Вызывает Set(PCGEditorStyleConstants::Node_ToolStart, new IMAGE_BRUSH_SVG("Style/PCG_Node_ViewportToolStart", Icon20x20))
89 Вызывает Set(PCGEditorStyleConstants::Node_DataOverride, new IMAGE_BRUSH_SVG("Style/PCG_Node_DataOverride", Icon16x16))
90 Вызывает Set(PCGEditorStyleConstants::Node_ManualEdit, new IMAGE_BRUSH_SVG("Style/PCG_Node_ManualEdit", Icon16x16))
92 Объявляет — FInlineEditableTextBlockStyle NodeTitleStyle = FInlineEditableTextBlockStyle(FAppStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("Graph.Node.NodeTitleInlineEditableText"));
93 Объявляет — FTextBlockStyle GraphNodeItalicTitle = FTextBlockStyle(FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("Graph.Node.NodeTitle")) .SetFont(DEFAULT_FONT("BoldCondensedItalic", 10));
95 Объявляет — FTextBlockStyle CompactGraphNodeTitle = FTextBlockStyle(FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("Graph.Node.NodeTitle")) .SetFont(DEFAULT_FONT("Regular", 10)) .SetShadowColorAndOpacity(FLinearColor::Black * 0.8f) .SetShadowOffset(FVector2D::UnitVector);
100 Вызывает Set("PCG.Node.NodeTitleInlineEditableText", NodeTitleStyle)
101 Вызывает Set("PCG.Node.InstancedNodeTitleInlineEditableText", FInlineEditableTextBlockStyle(NodeTitleStyle).SetTextStyle(GraphNodeItalicTitle))
102 Вызывает Set("PCG.Node.CompactNodeTitle", FInlineEditableTextBlockStyle(NodeTitleStyle).SetTextStyle(CompactGraphNodeTitle))
105 Вызывает Set(PCGEditorStyleConstants::Node_Overlay_GridSizeLabel_Active_Border, new FSlateRoundedBoxBrush( FLinearColor::White, PCGEditorStyleConstants::Node_Overlay_GridSizeLabel_BorderRadius, FLinearColor::Black, PCGEditorStyleConstants::Node_Overlay_GridSizeLabel_BorderStroke))
112 Объявляет — FTextBlockStyle AdditionalOverlayWidgetTextStyle = FTextBlockStyle(FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .SetFont(FCoreStyle::GetDefaultFontStyle("Bold", 8)) .SetColorAndOpacity(FLinearColor(218.0f / 255.0f, 218.0f / 255.0f, 218.0f / 255.0f)) .SetShadowOffset(FVector2D::ZeroVector) .SetShadowColorAndOpacity(FLinearColor(0.f, 0.f, 0.f, 0.7f));
117 Вызывает Set("PCG.Node.AdditionalOverlayWidgetText", AdditionalOverlayWidgetTextStyle)
121 Объявляет — FTableRowStyle OrphanedOverrideRowStyle = FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("DataTableEditor.CellListViewRow");
123 Объявляет — const FSlateColorBrush OrphanedOverrideEvenBackground(FLinearColor(0.135f, 0.105f, 0.090f, 1.0f));
124 Объявляет — const FSlateColorBrush OrphanedOverrideEvenBackgroundHovered(FLinearColor(0.180f, 0.140f, 0.120f, 1.0f));
125 Объявляет — const FSlateColorBrush OrphanedOverrideOddBackground(FLinearColor(0.075f, 0.055f, 0.045f, 1.0f));
126 Объявляет — const FSlateColorBrush OrphanedOverrideOddBackgroundHovered(FLinearColor(0.110f, 0.080f, 0.070f, 1.0f));
127 Объявляет — const FSlateColor OrphanedOverrideTextColor(FLinearColor(1.0f, 0.78f, 0.74f, 1.0f));
129 Вызывает OrphanedOverrideRowStyle.SetEvenRowBackgroundBrush(OrphanedOverrideEvenBackground)
130 Вызывает OrphanedOverrideRowStyle.SetEvenRowBackgroundHoveredBrush(OrphanedOverrideEvenBackgroundHovered)
131 Вызывает OrphanedOverrideRowStyle.SetOddRowBackgroundBrush(OrphanedOverrideOddBackground)
132 Вызывает OrphanedOverrideRowStyle.SetOddRowBackgroundHoveredBrush(OrphanedOverrideOddBackgroundHovered)
133 Вызывает OrphanedOverrideRowStyle.SetTextColor(OrphanedOverrideTextColor)
134 Вызывает OrphanedOverrideRowStyle.SetSelectedTextColor(OrphanedOverrideTextColor)
136 Вызывает Set("PCG.OrphanedOverrideRow", OrphanedOverrideRowStyle)
140 Вызывает Set("ClassIcon.PCGComponent", new IMAGE_BRUSH_SVG("Icons/PCG_16", Icon16x16))
141 Вызывает Set("ClassThumbnail.PCGComponent", new IMAGE_BRUSH_SVG("Icons/PCG_64", Icon64x64))
142 Вызывает Set("PCG.PluginIcon", new IMAGE_BRUSH_SVG("Icons/PCG_128", Icon128x128))
143 Вызывает Set("PCG.EditorIcon", new IMAGE_BRUSH_SVG("Icons/PCG_16", Icon16x16))
146 Вызывает Set("ClassIcon.PCGVolume", new IMAGE_BRUSH_SVG("Icons/PCG_16", Icon16x16))
147 Вызывает Set("ClassThumbnail.PCGVolume", new IMAGE_BRUSH_SVG("Icons/PCG_64", Icon64x64))
148 Вызывает Set("ClassIcon.PCGWorldActor", new IMAGE_BRUSH_SVG("Icons/PCG_16", Icon16x16))
149 Вызывает Set("ClassThumbnail.PCGWorldActor", new IMAGE_BRUSH_SVG("Icons/PCG_64", Icon64x64))
150 Вызывает Set("ClassIcon.PCGPartitionActor", new IMAGE_BRUSH_SVG("Icons/PCG_16", Icon16x16))
151 Вызывает Set("ClassThumbnail.PCGPartitionActor", new IMAGE_BRUSH_SVG("Icons/PCG_64", Icon64x64))
153 Вызывает Set("ClassIcon.PCGDataAsset", new IMAGE_BRUSH_SVG("Icons/PCGAsset_16", Icon16x16))
154 Вызывает Set("ClassThumbnail.PCGDataAsset", new IMAGE_BRUSH_SVG("Icons/PCGAsset_64", Icon64x64))
155 Вызывает Set("ClassIcon.PCGGraphInterface", new IMAGE_BRUSH_SVG("Icons/PCGGraph_16", Icon16x16))
156 Вызывает Set("ClassThumbnail.PCGGraphInterface", new IMAGE_BRUSH_SVG("Icons/PCGGraph_64", Icon64x64))
157 Вызывает Set("ClassIcon.PCGGraph", new IMAGE_BRUSH_SVG("Icons/PCGGraph_16", Icon16x16))
158 Вызывает Set("ClassThumbnail.PCGGraph", new IMAGE_BRUSH_SVG("Icons/PCGGraph_64", Icon64x64))
159 Вызывает Set("ClassIcon.PCGGraphInstance", new IMAGE_BRUSH_SVG("Icons/PCGGraphInstance_16", Icon16x16))
160 Вызывает Set("ClassThumbnail.PCGGraphInstance", new IMAGE_BRUSH_SVG("Icons/PCGGraphInstance_64", Icon64x64))
161 Вызывает Set("ClassIcon.PCGSettings", new IMAGE_BRUSH_SVG("Icons/PCGSettings_16", Icon16x16))
162 Вызывает Set("ClassThumbnail.PCGSettings", new IMAGE_BRUSH_SVG("Icons/PCGSettings_64", Icon64x64))
165 Вызывает Set("PCG.Command.Find", new IMAGE_BRUSH_SVG("Style/PCG_Command_Find", Icon20x20))
166 Вызывает Set("PCG.Command.ForceRegen", new IMAGE_BRUSH_SVG("Style/PCG_Command_ForceRegen", Icon20x20))
167 Вызывает Set("PCG.Command.ForceRegenClearCache", new IMAGE_BRUSH_SVG("Style/PCG_Command_ForceRegenClearCache", Icon20x20))
168 Вызывает Set("PCG.Command.PauseRegen", new IMAGE_BRUSH_SVG("Style/PCG_Command_PauseRegen", Icon20x20))
169 Вызывает Set("PCG.Command.StopRegen", new IMAGE_BRUSH_SVG("Style/PCG_Command_StopRegen", Icon20x20))
170 Вызывает Set("PCG.Command.OpenGraphParams", new IMAGE_BRUSH_SVG("Style/PCG_Graph_OpenGraphParams", Icon20x20))
171 Вызывает Set("PCG.Command.GraphSettings", new IMAGE_BRUSH_SVG("Style/PCG_Command_GraphSettings", Icon20x20))
172 Вызывает Set("PCG.Command.EditGraph", new IMAGE_BRUSH_SVG("Style/PCG_Command_EditGraph", Icon20x20))
173 Вызывает Set("PCG.Command.OpenDebugTreeTab", new IMAGE_BRUSH_SVG("Style/PCG_Command_OpenDebugTreeTab", Icon20x20))
174 Вызывает Set("PCG.Command.RunDeterminismTest", new IMAGE_BRUSH_SVG("Style/PCG_Command_RunDeterminismTest", Icon20x20))
176 Вызывает Set("PCG.Editor.CopyToClipboard", new IMAGE_BRUSH("Style/PCG_Editor_CopyToClipboard", Icon32x32))
177 Вызывает Set("PCG.Editor.ZoomToSelection", new IMAGE_BRUSH_SVG("Style/PCG_Editor_ZoomToSelection", Icon16x16))
178 Вызывает Set("PCG.Editor.Pause", new IMAGE_BRUSH_SVG("Icons/PCG_16", Icon16x16))
179 Вызывает Set("PCG.Editor.AlternatePause", new IMAGE_BRUSH_SVG("Style/PCG_Editor_AlternatePause", Icon16x16))
180 Вызывает Set("PCG.Editor.JumpTo", new IMAGE_BRUSH_SVG("Style/PCG_DebugTree_JumpTo", Icon16x16))
184 Объявляет — FLinearColor ViewportOverlayBackgroundColor = FStyleColors::Foreground.GetSpecifiedColor();
185 Записывает в ViewportOverlayBackgroundColor.A значение 0.4f
186 Вызывает Set("PCG.OverlayBackgroundBrush", new FSlateRoundedBoxBrush(ViewportOverlayBackgroundColor, 8.0f, FStyleColors::Dropdown, 1.0f))
188 Объявляет — FLinearColor InnerPanelColor = FStyleColors::Panel.GetSpecifiedColor();
189 Записывает в InnerPanelColor.A значение 0.85f
190 Вызывает Set("PCG.OverlayInnerPanelBrush", new FSlateRoundedBoxBrush(InnerPanelColor, 6.0f))
195 Вызывает Set("TextEditor.Border", new BOX_BRUSH("Images/TextEditorBorder", FMargin(4.0f / 16.0f), FLinearColor(0.02f, 0.02f, 0.02f, 1)))
197 Объявляет — FSearchBoxStyle SearchBoxStyle = FCoreStyle::Get().GetWidgetStyle<FSearchBoxStyle>("SearchBox");
198 Вызывает SearchBoxStyle.SetLeftAlignGlassImageAndClearButton(true)
199 Вызывает SearchBoxStyle.SetLeftAlignSearchResultButtons(false)
200 Вызывает Set("TextEditor.SearchBoxStyle", SearchBoxStyle)
```

<a id="sym-584999"></a>

## FPCGEditorStyle::Get

Plugins/PCG/Source/PCGEditor/Private/PCGEditorStyle.cpp, строка 204 · function

```
const FPCGEditorStyle & FPCGEditorStyle::Get()
```

Границы Ctags · строки 204–208

```
206 Объявляет — static FPCGEditorStyle Instance;
207 Возвращает Instance
```

<a id="sym-585000"></a>

## FPCGEditorStyle::Register

Plugins/PCG/Source/PCGEditor/Private/PCGEditorStyle.h, строка 10 · prototype

```
void FPCGEditorStyle::Register()
```

[Разбор связанной реализации](symbols-0585.md#sym-584996)

