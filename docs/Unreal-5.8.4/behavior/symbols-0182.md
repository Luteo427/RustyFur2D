# Записи 181001–182000

[По модулям](README.md) · [Предыдущий том](symbols-0181.md) · [Следующий том](symbols-0183.md)

<a id="sym-181001"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 32 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnCreateAdditionalTrailHierarchies,TArray<TSharedPtr<UE::SequencerAnimTools::FTrailHierarchy>> &,TWeakPtr<ISequencer>)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCreateAdditionalTrailHierarchies,TArray<TSharedPtr<UE::SequencerAnimTools::FTrailHierarchy>> &,TWeakPtr<ISequencer>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-181002"></a>

## FLeftRghtClickBehaviorTarget::FLeftRghtClickBehaviorTarget

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 44 · function

```
FLeftRghtClickBehaviorTarget::FLeftRghtClickBehaviorTarget()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-181003"></a>

## FLeftRghtClickBehaviorTarget::IsHitByClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 51 · function

```
FInputRayHit FLeftRghtClickBehaviorTarget::IsHitByClick(const FInputDeviceRay & ClickPos)
```

AST · строки 51–57

```
53 Записывает в bClicked значение true
54 Объявляет — FInputRayHit Hit = Target->IsHitByClick(ClickPos);
55 Записывает в bClicked значение false
56 Возвращает Hit
```

<a id="sym-181004"></a>

## FLeftRghtClickBehaviorTarget::OnClicked

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 59 · function

```
void FLeftRghtClickBehaviorTarget::OnClicked(const FInputDeviceRay & ClickPos)
```

AST · строки 59–64

```
61 Записывает в bClicked значение true
62 Вызывает Target->OnClicked(ClickPos)
63 Записывает в bClicked значение false
```

<a id="sym-181005"></a>

## FLeftRghtClickBehaviorTarget::OnUpdateModifierState

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 66 · function

```
void FLeftRghtClickBehaviorTarget::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 66–71

```
68 Записывает в bClicked значение true
69 Вызывает Target->OnUpdateModifierState(ModifierID, bIsOn)
70 Записывает в bClicked значение false
```

<a id="sym-181006"></a>

## UMotionTrailToolBuilder::CanBuildTool

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 85 · function

```
bool UMotionTrailToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–85

```
85 Возвращает true
```

<a id="sym-181007"></a>

## UMotionTrailToolBuilder::BuildTool

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 86 · prototype

```
UInteractiveTool * UMotionTrailToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180487)

<a id="sym-181008"></a>

## FMotionTrailCommands::FMotionTrailCommands

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 93 · function

```
FMotionTrailCommands::FMotionTrailCommands()
```

AST · строки 93–100

```
94 Инициализирует — : TCommands<FMotionTrailCommands>( "MotionTrailCommands", NSLOCTEXT("MotionTrailTool", "MotionTrailCommands", "Motion Trail Commands"), NAME_None, FAppStyle::GetAppStyleSetName() )
100 Пустое тело функции.
```

<a id="sym-181009"></a>

## FMotionTrailCommands::RegisterCommands

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 103 · prototype

```
void FMotionTrailCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0181.md#sym-180489)

<a id="sym-181010"></a>

## FMotionTrailCommands::GetCommands

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 104 · function

```
const TMap<FName,TArray<TSharedPtr<FUICommandInfo>>> & FMotionTrailCommands::GetCommands()
```

Границы Ctags · строки 104–107

```
106 Возвращает FMotionTrailCommands::Get().Commands
```

<a id="sym-181011"></a>

## UMotionTrailTool::IsHitByClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 134 · prototype

```
FInputRayHit UMotionTrailTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0181.md#sym-180498)

Комментарий исходника

```
IClickBehaviorTarget interface
```

<a id="sym-181012"></a>

## UMotionTrailTool::OnClicked

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 135 · prototype

```
void UMotionTrailTool::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0181.md#sym-180500)

<a id="sym-181013"></a>

## UMotionTrailTool::OnUpdateModifierState

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 138 · prototype

```
void UMotionTrailTool::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

[Разбор связанной реализации](symbols-0181.md#sym-180497)

Комментарий исходника

```
IModifierToggleBehaviorTarget implementation, inherited through IClickBehaviorTarget
```

<a id="sym-181014"></a>

## UMotionTrailTool::Setup

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 141 · prototype

```
void UMotionTrailTool::Setup()
```

[Разбор связанной реализации](symbols-0181.md#sym-180492)

Комментарий исходника

```
UInteractiveTool overrides
```

<a id="sym-181015"></a>

## UMotionTrailTool::Shutdown

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 142 · prototype

```
void UMotionTrailTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0181.md#sym-180495)

<a id="sym-181016"></a>

## UMotionTrailTool::Render

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 143 · prototype

```
void UMotionTrailTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0181.md#sym-180502)

<a id="sym-181017"></a>

## UMotionTrailTool::DrawHUD

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 144 · prototype

```
void UMotionTrailTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0181.md#sym-180504)

<a id="sym-181018"></a>

## UMotionTrailTool::OnTick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 146 · prototype

```
void UMotionTrailTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0181.md#sym-180506)

<a id="sym-181019"></a>

## UMotionTrailTool::GetToolProperties

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 148 · prototype

```
TArray<UObject * > UMotionTrailTool::GetToolProperties(bool bEnabledOnly=true) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180508)

<a id="sym-181020"></a>

## UMotionTrailTool::ProcessCommandBindings

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 151 · prototype

```
bool UMotionTrailTool::ProcessCommandBindings(const FKey Key,const bool bRepeat) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180488)

Комментарий исходника

```
IBaseSequencerAnimTool
```

<a id="sym-181021"></a>

## UMotionTrailTool::SetWorldGizmoModeManager

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 155 · function

```
void UMotionTrailTool::SetWorldGizmoModeManager(UWorld * World,UInteractiveGizmoManager * InGizmoManager,FEditorModeTools * InModeManager)
```

AST · строки 155–160

```
157 Записывает в TargetWorld значение World
158 Записывает в GizmoManager значение InGizmoManager
159 Записывает в ModeManager значение InModeManager
```

<a id="sym-181022"></a>

## UMotionTrailTool::GetWorld

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 161 · function

```
UWorld * UMotionTrailTool::GetWorld() const
```

AST · строки 161–161

```
161 Возвращает TargetWorld
```

<a id="sym-181023"></a>

## UMotionTrailTool::GetModeManager

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 163 · function

```
FEditorModeTools * UMotionTrailTool::GetModeManager() const
```

AST · строки 163–163

```
163 Возвращает ModeManager
```

<a id="sym-181024"></a>

## UMotionTrailTool::GetHierarchyForSequencer

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 181 · function

```
UE::SequencerAnimTools::FTrailHierarchy * UMotionTrailTool::GetHierarchyForSequencer(ISequencer * Sequencer) const
```

Возвращает результат индексирования SequencerHierarchies значением Sequencer. Проверка допустимости индекса внутри оператора [] зависит от типа SequencerHierarchies.

AST · строки 181–181

```
181 Возвращает SequencerHierarchies[Sequencer]
```

<a id="sym-181025"></a>

## UMotionTrailTool::GetHierarchies

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 182 · function

```
const TArray<TSharedPtr<UE::SequencerAnimTools::FTrailHierarchy>> & UMotionTrailTool::GetHierarchies() const
```

Границы Ctags · строки 182–182

```
182 Возвращает TrailHierarchies
```

<a id="sym-181026"></a>

## UMotionTrailTool::AddTrailHierarchy

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 184 · prototype

```
void UMotionTrailTool::AddTrailHierarchy(TSharedPtr<UE::SequencerAnimTools::FTrailHierarchy> InHierarchy)
```

[Разбор связанной реализации](symbols-0181.md#sym-180491)

<a id="sym-181027"></a>

## UMotionTrailTool::SelectNone

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 189 · prototype

```
void UMotionTrailTool::SelectNone()
```

[Разбор связанной реализации](symbols-0181.md#sym-180527)

<a id="sym-181028"></a>

## UMotionTrailTool::SetupIntegration

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 192 · prototype

```
void UMotionTrailTool::SetupIntegration()
```

[Разбор связанной реализации](symbols-0181.md#sym-180493)

<a id="sym-181029"></a>

## UMotionTrailTool::ShutdownIntegration

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 193 · prototype

```
void UMotionTrailTool::ShutdownIntegration()
```

[Разбор связанной реализации](symbols-0181.md#sym-180496)

<a id="sym-181030"></a>

## UMotionTrailTool::UpdateGizmoVisibility

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 194 · prototype

```
void UMotionTrailTool::UpdateGizmoVisibility()
```

[Разбор связанной реализации](symbols-0181.md#sym-180515)

<a id="sym-181031"></a>

## UMotionTrailTool::UpdateGizmoLocation

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 195 · prototype

```
void UMotionTrailTool::UpdateGizmoLocation()
```

[Разбор связанной реализации](symbols-0181.md#sym-180518)

<a id="sym-181032"></a>

## UMotionTrailTool::GizmoTransformChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 197 · prototype

```
void UMotionTrailTool::GizmoTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0181.md#sym-180511)

<a id="sym-181033"></a>

## UMotionTrailTool::GizmoTransformStarted

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 198 · prototype

```
void UMotionTrailTool::GizmoTransformStarted(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0181.md#sym-180509)

<a id="sym-181034"></a>

## UMotionTrailTool::GizmoTransformEnded

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 199 · prototype

```
void UMotionTrailTool::GizmoTransformEnded(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0181.md#sym-180513)

<a id="sym-181035"></a>

## UMotionTrailTool::TranslateSelectedKeysLeft

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 203 · prototype

```
void UMotionTrailTool::TranslateSelectedKeysLeft()
```

[Разбор связанной реализации](symbols-0181.md#sym-180521)

Комментарий исходника

```
Actions
```

<a id="sym-181036"></a>

## UMotionTrailTool::TranslateSelectedKeysRight

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 204 · prototype

```
void UMotionTrailTool::TranslateSelectedKeysRight()
```

[Разбор связанной реализации](symbols-0181.md#sym-180523)

<a id="sym-181037"></a>

## UMotionTrailTool::FrameSelection

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 205 · prototype

```
void UMotionTrailTool::FrameSelection()
```

[Разбор связанной реализации](symbols-0181.md#sym-180525)

<a id="sym-181038"></a>

## UMotionTrailTool::DeleteSelectedKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 206 · prototype

```
void UMotionTrailTool::DeleteSelectedKeys()
```

[Разбор связанной реализации](symbols-0181.md#sym-180529)

<a id="sym-181039"></a>

## UMotionTrailTool::SomeKeysAreSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 207 · prototype

```
bool UMotionTrailTool::SomeKeysAreSelected() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180531)

<a id="sym-181040"></a>

## UMotionTrailTool::IsHierarchyActive

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 243 · prototype

```
bool UMotionTrailTool::IsHierarchyActive(const UE::SequencerAnimTools::FTrailHierarchy * Hierarchy) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180490)

<a id="sym-181041"></a>

## UMotionTrailTool::ForEachActiveHierarchy

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 247 · function

```
void UMotionTrailTool::ForEachActiveHierarchy(Func && InFunc) const
```

AST · строки 247–256

```
249 Перебор — for (const TSharedPtr<UE::SequencerAnimTools::FTrailHierarchy>& Hierarchy : TrailHierarchies)
251   Если (IsHierarchyActive(Hierarchy.Get()))
253     Вызывает InFunc(*Hierarchy)
```

<a id="sym-181042"></a>

## UMotionTrailTool::ForEachActiveHierarchyUntil

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/MotionTrailTool.h, строка 261 · function

```
bool UMotionTrailTool::ForEachActiveHierarchyUntil(Func && InFunc) const
```

AST · строки 261–274

```
263 Перебор — for (const TSharedPtr<UE::SequencerAnimTools::FTrailHierarchy>& Hierarchy : TrailHierarchies)
265   Если (IsHierarchyActive(Hierarchy.Get()))
267     Если (InFunc(*Hierarchy))
269       Возвращает true
273 Возвращает false
```

<a id="sym-181043"></a>

## USequencerPivotToolBuilder::CanBuildTool

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 53 · prototype

```
bool USequencerPivotToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180878)

<a id="sym-181044"></a>

## USequencerPivotToolBuilder::BuildTool

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 54 · prototype

```
UInteractiveTool * USequencerPivotToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180879)

<a id="sym-181045"></a>

## FControlRigMappings::GetWorldTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 78 · prototype

```
TOptional<FTransform> FControlRigMappings::GetWorldTransform(const FName & Name) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180880)

<a id="sym-181046"></a>

## FControlRigMappings::SetFromWorldTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 79 · prototype

```
void FControlRigMappings::SetFromWorldTransform(const FName & Name,const FTransform & WorldTransform)
```

[Разбор связанной реализации](symbols-0181.md#sym-180881)

<a id="sym-181047"></a>

## FControlRigMappings::GetAllControls

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 80 · prototype

```
TArray<FName> FControlRigMappings::GetAllControls() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180882)

<a id="sym-181048"></a>

## FControlRigMappings::SelectControls

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 81 · prototype

```
void FControlRigMappings::SelectControls()
```

[Разбор связанной реализации](symbols-0181.md#sym-180883)

<a id="sym-181049"></a>

## FControlRigMappings::IsAnyControlDeselected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 82 · prototype

```
bool FControlRigMappings::IsAnyControlDeselected() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180884)

<a id="sym-181050"></a>

## FActorMappings::GetWorldTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 91 · prototype

```
TOptional<FTransform> FActorMappings::GetWorldTransform() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180885)

<a id="sym-181051"></a>

## FActorMappings::SetFromWorldTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 92 · prototype

```
void FActorMappings::SetFromWorldTransform(const FTransform & WorldTransform)
```

[Разбор связанной реализации](symbols-0181.md#sym-180886)

<a id="sym-181052"></a>

## FActorMappings::SelectActors

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 93 · prototype

```
void FActorMappings::SelectActors()
```

[Разбор связанной реализации](symbols-0181.md#sym-180887)

<a id="sym-181053"></a>

## FEditPivotCommands::FEditPivotCommands

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 113 · function

```
FEditPivotCommands::FEditPivotCommands()
```

AST · строки 113–120

```
114 Инициализирует — : TCommands<FEditPivotCommands>( "SequencerEditPivotTool", NSLOCTEXT("SequencerEditPivotTool", "SequencerEditPivotTool", "Edit Pivot Commands"), NAME_None, FAppStyle::GetAppStyleSetName() )
120 Пустое тело функции.
```

<a id="sym-181054"></a>

## FEditPivotCommands::RegisterCommands

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 123 · prototype

```
void FEditPivotCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0181.md#sym-180872)

<a id="sym-181055"></a>

## FEditPivotCommands::GetCommands

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 124 · function

```
const TMap<FName,TArray<TSharedPtr<FUICommandInfo>>> & FEditPivotCommands::GetCommands()
```

Границы Ctags · строки 124–127

```
126 Возвращает FEditPivotCommands::Get().Commands
```

<a id="sym-181056"></a>

## USequencerPivotTool::SetWorld

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 150 · prototype

```
void USequencerPivotTool::SetWorld(UWorld * World,UInteractiveGizmoManager * GizmoManager)
```

[Разбор связанной реализации](symbols-0181.md#sym-180891)

Комментарий исходника

```
UInteractiveTool overrides
```

<a id="sym-181057"></a>

## USequencerPivotTool::Setup

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 151 · prototype

```
void USequencerPivotTool::Setup()
```

[Разбор связанной реализации](symbols-0181.md#sym-180892)

<a id="sym-181058"></a>

## USequencerPivotTool::Render

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 152 · prototype

```
void USequencerPivotTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0181.md#sym-180918)

<a id="sym-181059"></a>

## USequencerPivotTool::OnPropertyModified

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 153 · prototype

```
void USequencerPivotTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0181.md#sym-180917)

<a id="sym-181060"></a>

## USequencerPivotTool::Shutdown

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 154 · prototype

```
void USequencerPivotTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0181.md#sym-180900)

<a id="sym-181061"></a>

## USequencerPivotTool::HasCancel

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 155 · function

```
bool USequencerPivotTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 155–155

```
155 Возвращает false
```

<a id="sym-181062"></a>

## USequencerPivotTool::HasAccept

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 156 · function

```
bool USequencerPivotTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 156–156

```
156 Возвращает false
```

<a id="sym-181063"></a>

## USequencerPivotTool::CanAccept

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 157 · function

```
bool USequencerPivotTool::CanAccept() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 157–157

```
157 Возвращает false
```

<a id="sym-181064"></a>

## USequencerPivotTool::OnTick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 158 · prototype

```
void USequencerPivotTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0181.md#sym-180894)

<a id="sym-181065"></a>

## USequencerPivotTool::IsHitByClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 161 · prototype

```
FInputRayHit USequencerPivotTool::IsHitByClick(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0181.md#sym-180914)

Комментарий исходника

```
IClickBehaviorTarget interface
```

<a id="sym-181066"></a>

## USequencerPivotTool::OnClicked

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 162 · prototype

```
void USequencerPivotTool::OnClicked(const FInputDeviceRay & ClickPos)
```

[Разбор связанной реализации](symbols-0181.md#sym-180915)

<a id="sym-181067"></a>

## USequencerPivotTool::ProcessCommandBindings

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 165 · prototype

```
bool USequencerPivotTool::ProcessCommandBindings(const FKey Key,const bool bRepeat) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180898)

Комментарий исходника

```
IBaseSequencerAnimTool
```

<a id="sym-181068"></a>

## USequencerPivotTool::IsInPivotMode

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 170 · function

```
bool USequencerPivotTool::IsInPivotMode() const
```

AST · строки 170–170

```
170 Возвращает bInPivotMode
```

<a id="sym-181069"></a>

## USequencerPivotTool::TogglePivotMode

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 172 · function

```
void USequencerPivotTool::TogglePivotMode()
```

Передаёт управление SetPivotMode с аргументами !bInPivotMode. Сам вызов записан как отдельная инструкция.

AST · строки 172–172

```
172 Вызывает SetPivotMode(!bInPivotMode)
```

<a id="sym-181070"></a>

## USequencerPivotTool::SetPivotMode

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 174 · prototype

```
void USequencerPivotTool::SetPivotMode(bool bVal)
```

[Разбор связанной реализации](symbols-0181.md#sym-180893)

Комментарий исходника

```
Set Pivot Mode
```

<a id="sym-181071"></a>

## USequencerPivotTool::UpdateGizmoVisibility

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 212 · prototype

```
void USequencerPivotTool::UpdateGizmoVisibility()
```

[Разбор связанной реализации](symbols-0181.md#sym-180912)

<a id="sym-181072"></a>

## USequencerPivotTool::UpdateGizmoTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 213 · prototype

```
void USequencerPivotTool::UpdateGizmoTransform()
```

[Разбор связанной реализации](symbols-0181.md#sym-180913)

<a id="sym-181073"></a>

## USequencerPivotTool::UpdateTransformAndSelectionOnEntering

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 214 · prototype

```
void USequencerPivotTool::UpdateTransformAndSelectionOnEntering()
```

[Разбор связанной реализации](symbols-0181.md#sym-180897)

<a id="sym-181074"></a>

## USequencerPivotTool::SetGizmoBasedOnSelection

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 215 · prototype

```
bool USequencerPivotTool::SetGizmoBasedOnSelection(bool bUseSaved=true)
```

[Разбор связанной реализации](symbols-0181.md#sym-180899)

<a id="sym-181075"></a>

## USequencerPivotTool::FindRayHit

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 217 · prototype

```
FInputRayHit USequencerPivotTool::FindRayHit(const FRay & WorldRay,FVector & HitPos)
```

[Разбор связанной реализации](symbols-0181.md#sym-180916)

<a id="sym-181076"></a>

## USequencerPivotTool::GizmoTransformChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 220 · prototype

```
void USequencerPivotTool::GizmoTransformChanged(UTransformProxy * Proxy,FTransform Transform)
```

[Разбор связанной реализации](symbols-0181.md#sym-180909)

Комментарий исходника

```
Callbacks we'll receive from the gizmo proxy
```

<a id="sym-181077"></a>

## USequencerPivotTool::GizmoTransformStarted

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 221 · prototype

```
void USequencerPivotTool::GizmoTransformStarted(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0181.md#sym-180905)

<a id="sym-181078"></a>

## USequencerPivotTool::GizmoTransformEnded

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 222 · prototype

```
void USequencerPivotTool::GizmoTransformEnded(UTransformProxy * Proxy)
```

[Разбор связанной реализации](symbols-0181.md#sym-180910)

<a id="sym-181079"></a>

## USequencerPivotTool::SavePivotTransforms

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 225 · prototype

```
void USequencerPivotTool::SavePivotTransforms()
```

[Разбор связанной реализации](symbols-0181.md#sym-180911)

Комментарий исходника

```
Handle Selection and Pivot Location
```

<a id="sym-181080"></a>

## USequencerPivotTool::SaveLastSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 226 · prototype

```
void USequencerPivotTool::SaveLastSelected()
```

[Разбор связанной реализации](symbols-0181.md#sym-180896)

<a id="sym-181081"></a>

## USequencerPivotTool::DeactivateMe

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 229 · prototype

```
void USequencerPivotTool::DeactivateMe()
```

[Разбор связанной реализации](symbols-0181.md#sym-180901)

Комментарий исходника

```
selection delegates
```

<a id="sym-181082"></a>

## USequencerPivotTool::RemoveDelegates

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 230 · prototype

```
void USequencerPivotTool::RemoveDelegates()
```

[Разбор связанной реализации](symbols-0181.md#sym-180904)

<a id="sym-181083"></a>

## USequencerPivotTool::HandleControlSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 231 · prototype

```
void USequencerPivotTool::HandleControlSelected(UControlRig * Subject,FRigControlElement * InControl,bool bSelected)
```

[Разбор связанной реализации](symbols-0181.md#sym-180903)

<a id="sym-181084"></a>

## USequencerPivotTool::OnEditorSelectionChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 232 · prototype

```
void USequencerPivotTool::OnEditorSelectionChanged(UObject * NewSelection)
```

[Разбор связанной реализации](symbols-0181.md#sym-180902)

<a id="sym-181085"></a>

## USequencerPivotTool::CreateAndShowPivotOverlay

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 236 · prototype

```
void USequencerPivotTool::CreateAndShowPivotOverlay()
```

[Разбор связанной реализации](symbols-0181.md#sym-180929)

Комментарий исходника

```
Functions and variables for handling the overlay for switching between free and pivot mode
```

<a id="sym-181086"></a>

## USequencerPivotTool::RemoveAndDestroyPivotOverlay

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 237 · prototype

```
void USequencerPivotTool::RemoveAndDestroyPivotOverlay()
```

[Разбор связанной реализации](symbols-0181.md#sym-180931)

<a id="sym-181087"></a>

## USequencerPivotTool::GetPivotOverlayPadding

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 239 · prototype

```
FMargin USequencerPivotTool::GetPivotOverlayPadding() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180930)

<a id="sym-181088"></a>

## USequencerPivotTool::TryRemovePivotOverlay

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 245 · prototype

```
void USequencerPivotTool::TryRemovePivotOverlay()
```

[Разбор связанной реализации](symbols-0181.md#sym-180932)

<a id="sym-181089"></a>

## USequencerPivotTool::TryShowPivotOverlay

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 246 · prototype

```
void USequencerPivotTool::TryShowPivotOverlay()
```

[Разбор связанной реализации](symbols-0181.md#sym-180933)

<a id="sym-181090"></a>

## USequencerPivotTool::UpdatePivotOverlayLocation

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 247 · prototype

```
void USequencerPivotTool::UpdatePivotOverlayLocation(const FVector2D InLocation,TSharedPtr<IAssetViewport> ActiveLevelViewport)
```

[Разбор связанной реализации](symbols-0181.md#sym-180934)

<a id="sym-181091"></a>

## USequencerPivotTool::ResetPivot

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 251 · prototype

```
void USequencerPivotTool::ResetPivot()
```

[Разбор связанной реализации](symbols-0181.md#sym-180895)

<a id="sym-181092"></a>

## USequencerPivotTool::PrepareRigForManipulation

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 254 · prototype

```
void USequencerPivotTool::PrepareRigForManipulation(UControlRig * InControlRig)
```

[Разбор связанной реализации](symbols-0181.md#sym-180935)

Комментарий исходника

```
Stores data related to InControlRig to prepare its manipulation
```

<a id="sym-181093"></a>

## USequencerPivotTool::PrepareActorForManipulation

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 257 · prototype

```
void USequencerPivotTool::PrepareActorForManipulation(AActor * InActor)
```

[Разбор связанной реализации](symbols-0181.md#sym-180938)

Комментарий исходника

```
Stores data related to InActor to prepare its manipulation
```

<a id="sym-181094"></a>

## USequencerPivotTool::SetControlTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 260 · prototype

```
void USequencerPivotTool::SetControlTransform(const FControlRigSelectionDuringDrag & InControlDrag)
```

[Разбор связанной реализации](symbols-0181.md#sym-180907)

Комментарий исходника

```
Updates a control using provided FControlRigSelectionDuringDrag data.
```

<a id="sym-181095"></a>

## USequencerPivotTool::UpdateBoundComponents

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimEditPivotTool.h, строка 275 · prototype

```
void USequencerPivotTool::UpdateBoundComponents()
```

[Разбор связанной реализации](symbols-0181.md#sym-180939)

Комментарий исходника

```
Updates the components bound to the control rigs for a responsive feedback
```

<a id="sym-181096"></a>

## UE::SequencerAnimTools::FSequencerAnimToolsModule::StartupModule

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimToolsModule.h, строка 21 · prototype

```
void UE::SequencerAnimTools::FSequencerAnimToolsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0181.md#sym-180941)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-181097"></a>

## UE::SequencerAnimTools::FSequencerAnimToolsModule::ShutdownModule

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimToolsModule.h, строка 22 · prototype

```
void UE::SequencerAnimTools::FSequencerAnimToolsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0181.md#sym-180942)

<a id="sym-181098"></a>

## UE::SequencerAnimTools::FSequencerAnimToolsModule::OnMotionTralOptionChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerAnimToolsModule.h, строка 28 · prototype

```
void UE::SequencerAnimTools::FSequencerAnimToolsModule::OnMotionTralOptionChanged(FName PropertyName)
```

[Разбор связанной реализации](symbols-0181.md#sym-180943)

Комментарий исходника

```
delegates
```

<a id="sym-181099"></a>

## USequencerToolsEditMode::USequencerToolsEditMode

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerToolsEditMode.h, строка 17 · prototype

```
USequencerToolsEditMode::USequencerToolsEditMode()
```

[Разбор связанной реализации](symbols-0181.md#sym-180944)

<a id="sym-181100"></a>

## USequencerToolsEditMode::~USequencerToolsEditMode

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerToolsEditMode.h, строка 18 · prototype

```
USequencerToolsEditMode::~USequencerToolsEditMode()
```

[Разбор связанной реализации](symbols-0181.md#sym-180945)

<a id="sym-181101"></a>

## USequencerToolsEditMode::Enter

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerToolsEditMode.h, строка 21 · prototype

```
void USequencerToolsEditMode::Enter()
```

[Разбор связанной реализации](symbols-0181.md#sym-180946)

Комментарий исходника

```
UEdMode interface
```

<a id="sym-181102"></a>

## USequencerToolsEditMode::Exit

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerToolsEditMode.h, строка 22 · prototype

```
void USequencerToolsEditMode::Exit()
```

[Разбор связанной реализации](symbols-0181.md#sym-180947)

<a id="sym-181103"></a>

## USequencerToolsEditMode::UsesToolkits

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerToolsEditMode.h, строка 26 · function

```
bool USequencerToolsEditMode::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-181104"></a>

## USequencerToolsEditMode::InputKey

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerToolsEditMode.h, строка 27 · prototype

```
bool USequencerToolsEditMode::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

[Разбор связанной реализации](symbols-0181.md#sym-180950)

<a id="sym-181105"></a>

## USequencerToolsEditMode::UsesTransformWidget

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerToolsEditMode.h, строка 28 · function

```
bool USequencerToolsEditMode::UsesTransformWidget() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-181106"></a>

## USequencerToolsEditMode::IsCompatibleWith

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerToolsEditMode.h, строка 29 · prototype

```
bool USequencerToolsEditMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180949)

<a id="sym-181107"></a>

## USequencerToolsEditMode::RequiresLegacyViewportInteractions

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerToolsEditMode.h, строка 30 · function

```
bool USequencerToolsEditMode::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-181108"></a>

## USequencerToolsEditMode::LocalOnModeActivated

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/SequencerToolsEditMode.h, строка 33 · prototype

```
void USequencerToolsEditMode::LocalOnModeActivated(const FEditorModeID & InID,bool bIsActive)
```

[Разбор связанной реализации](symbols-0181.md#sym-180948)

<a id="sym-181109"></a>

## UE::SequencerAnimTools::FInputClick::FInputClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 28 · function

```
UE::SequencerAnimTools::FInputClick::FInputClick()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-181110"></a>

## UE::SequencerAnimTools::FInputClick::FInputClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 29 · function

```
UE::SequencerAnimTools::FInputClick::FInputClick(bool bA,bool bC,bool bS)
```

AST · строки 29–29

```
29 Инициализирует — : bAltIsDown(bA), bCtrlIsDown(bC), bShiftIsDown(bS)
29 Пустое тело функции.
```

<a id="sym-181111"></a>

## UE::SequencerAnimTools::HBaseTrailProxy::DECLARE_HIT_PROXY

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 37 · prototype

```
UE::SequencerAnimTools::HBaseTrailProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-181112"></a>

## UE::SequencerAnimTools::HBaseTrailProxy::HBaseTrailProxy

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 40 · function

```
UE::SequencerAnimTools::HBaseTrailProxy::HBaseTrailProxy(const FGuid & InGuid,EHitProxyPriority InPriority=HPP_Foreground)
```

AST · строки 40–43

```
41 Инициализирует — :HHitProxy(InPriority) ,Guid(InGuid)
43 Пустое тело функции.
```

<a id="sym-181113"></a>

## UE::SequencerAnimTools::HNewMotionTrailProxy::DECLARE_HIT_PROXY

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 48 · prototype

```
UE::SequencerAnimTools::HNewMotionTrailProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-181114"></a>

## UE::SequencerAnimTools::HNewMotionTrailProxy::HNewMotionTrailProxy

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 53 · function

```
UE::SequencerAnimTools::HNewMotionTrailProxy::HNewMotionTrailProxy(const FGuid & InGuid,const FVector & InPoint,const FFrameNumber & InFrame)
```

AST · строки 53–57

```
54 Инициализирует — :HBaseTrailProxy(InGuid) , Point(InPoint) , CurrentFrame(InFrame)
57 Пустое тело функции.
```

<a id="sym-181115"></a>

## UE::SequencerAnimTools::FColorState::Setup

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 88 · prototype

```
void UE::SequencerAnimTools::FColorState::Setup(FTrailHierarchy * TrailHierarchy)
```

[Разбор связанной реализации](symbols-0181.md#sym-180787)

<a id="sym-181116"></a>

## UE::SequencerAnimTools::FColorState::ReadyForTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 89 · prototype

```
void UE::SequencerAnimTools::FColorState::ReadyForTrail(bool bInIsPinned,EMotionTrailTrailStyle InPinnedStyle)
```

[Разбор связанной реализации](symbols-0181.md#sym-180789)

<a id="sym-181117"></a>

## UE::SequencerAnimTools::FColorState::GetStyle

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 90 · prototype

```
EMotionTrailTrailStyle UE::SequencerAnimTools::FColorState::GetStyle() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180788)

<a id="sym-181118"></a>

## UE::SequencerAnimTools::FTrail::FTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 98 · function

```
UE::SequencerAnimTools::FTrail::FTrail(UObject * InOwner)
```

AST · строки 98–102

```
99 Инициализирует — : Owner(InOwner) ,CacheState(ETrailCacheState::Stale) , bForceEvaluateNextTick(true)
102 Пустое тело функции.
```

<a id="sym-181119"></a>

## UE::SequencerAnimTools::FTrail::~FTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 104 · prototype

```
UE::SequencerAnimTools::FTrail::~FTrail()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-181120"></a>

## UE::SequencerAnimTools::FTrail::GetOwner

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 113 · function

```
UObject * UE::SequencerAnimTools::FTrail::GetOwner() const
```

AST · строки 113–116

```
115 Возвращает (Owner.IsValid() ? Owner.Get() : nullptr)
```

<a id="sym-181121"></a>

## UE::SequencerAnimTools::FTrail::UpdateTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 118 · prototype

```
FTrailCurrentStatus UE::SequencerAnimTools::FTrail::UpdateTrail(const FNewSceneContext & NewSceneContext)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181122"></a>

## UE::SequencerAnimTools::FTrail::Interp

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 120 · function

```
void UE::SequencerAnimTools::FTrail::Interp(const FFrameNumber & Time,FTransform & OutTransform,FTransform & OutParentTransform)
```

AST · строки 120–121

```
120 Записывает в OutTransform значение FTransform::Identity
120 Записывает в OutParentTransform значение FTransform::Identity
```

<a id="sym-181123"></a>

## UE::SequencerAnimTools::FTrail::UpdateFinished

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 123 · function

```
void UE::SequencerAnimTools::FTrail::UpdateFinished(const TRange<FFrameNumber> & UpdatedRange,const TArray<int32> & IndicesToCalcluate,bool bDoneCalcuating)
```

AST · строки 123–123

```
123 Вызывает ClearCachedData()
123 Записывает в CacheState значение ETrailCacheState::UpToDate
```

<a id="sym-181124"></a>

## UE::SequencerAnimTools::FTrail::GetName

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 124 · prototype

```
FText UE::SequencerAnimTools::FTrail::GetName() const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181125"></a>

## UE::SequencerAnimTools::FTrail::AddImportantTimes

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 127 · function

```
void UE::SequencerAnimTools::FTrail::AddImportantTimes(TSet<FFrameNumber> & InOutImportantTimes)
```

Границы Ctags · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-181126"></a>

## UE::SequencerAnimTools::FTrail::Render

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 130 · function

```
void UE::SequencerAnimTools::FTrail::Render(const FGuid & Guid,const FSceneView * View,FPrimitiveDrawInterface * PDI,bool bTrailIsEvaluating)
```

Границы Ctags · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-181127"></a>

## UE::SequencerAnimTools::FTrail::RenderEvaluating

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 131 · function

```
void UE::SequencerAnimTools::FTrail::RenderEvaluating(const FGuid & Guid,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

Границы Ctags · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-181128"></a>

## UE::SequencerAnimTools::FTrail::DrawHUD

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 132 · function

```
void UE::SequencerAnimTools::FTrail::DrawHUD(const FSceneView * View,FCanvas * Canvas)
```

Границы Ctags · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-181129"></a>

## UE::SequencerAnimTools::FTrail::HandleClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 133 · function

```
bool UE::SequencerAnimTools::FTrail::HandleClick(const FGuid & Guid,FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,FInputClick Click)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 133–133

```
133 Возвращает false
```

<a id="sym-181130"></a>

## UE::SequencerAnimTools::FTrail::IsAnythingSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 134 · function

```
bool UE::SequencerAnimTools::FTrail::IsAnythingSelected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 134–134

```
134 Возвращает false
```

<a id="sym-181131"></a>

## UE::SequencerAnimTools::FTrail::IsAnythingSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 135 · function

```
bool UE::SequencerAnimTools::FTrail::IsAnythingSelected(FVector & OutVectorPosition,FQuat & OutRotation) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 135–135

```
135 Возвращает false
```

<a id="sym-181132"></a>

## UE::SequencerAnimTools::FTrail::IsAnythingSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 136 · function

```
bool UE::SequencerAnimTools::FTrail::IsAnythingSelected(TArray<FVector> & OutVectorPositions) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 136–136

```
136 Возвращает false
```

<a id="sym-181133"></a>

## UE::SequencerAnimTools::FTrail::IsTrailSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 137 · function

```
bool UE::SequencerAnimTools::FTrail::IsTrailSelected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 137–137

```
137 Возвращает false
```

<a id="sym-181134"></a>

## UE::SequencerAnimTools::FTrail::BoxSelect

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 138 · function

```
bool UE::SequencerAnimTools::FTrail::BoxSelect(FBox & InBox,bool InSelect=true)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–138

```
138 Возвращает false
```

<a id="sym-181135"></a>

## UE::SequencerAnimTools::FTrail::FrustumSelect

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 139 · function

```
bool UE::SequencerAnimTools::FTrail::FrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,bool InSelect=true)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 139–139

```
139 Возвращает false
```

<a id="sym-181136"></a>

## UE::SequencerAnimTools::FTrail::SetOffsetMode

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 140 · function

```
void UE::SequencerAnimTools::FTrail::SetOffsetMode()
```

Границы Ctags · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-181137"></a>

## UE::SequencerAnimTools::FTrail::GetOffsetMode

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 141 · function

```
bool UE::SequencerAnimTools::FTrail::GetOffsetMode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 141–141

```
141 Возвращает false
```

<a id="sym-181138"></a>

## UE::SequencerAnimTools::FTrail::StartTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 142 · function

```
bool UE::SequencerAnimTools::FTrail::StartTracking()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 142–142

```
142 Возвращает false
```

<a id="sym-181139"></a>

## UE::SequencerAnimTools::FTrail::ApplyDelta

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 143 · function

```
bool UE::SequencerAnimTools::FTrail::ApplyDelta(const FVector & Pos,const FRotator & Rot,const FVector & WidgetLocation,bool bApplyToOffset)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 143–143

```
143 Возвращает false
```

<a id="sym-181140"></a>

## UE::SequencerAnimTools::FTrail::EndTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 144 · function

```
bool UE::SequencerAnimTools::FTrail::EndTracking()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 144–144

```
144 Возвращает false
```

<a id="sym-181141"></a>

## UE::SequencerAnimTools::FTrail::IsTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 145 · function

```
bool UE::SequencerAnimTools::FTrail::IsTracking() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 145–145

```
145 Возвращает false
```

<a id="sym-181142"></a>

## UE::SequencerAnimTools::FTrail::TranslateSelectedKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 146 · function

```
void UE::SequencerAnimTools::FTrail::TranslateSelectedKeys(bool bRight)
```

Границы Ctags · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-181143"></a>

## UE::SequencerAnimTools::FTrail::DeleteSelectedKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 147 · function

```
void UE::SequencerAnimTools::FTrail::DeleteSelectedKeys()
```

Границы Ctags · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-181144"></a>

## UE::SequencerAnimTools::FTrail::SelectNone

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 148 · function

```
void UE::SequencerAnimTools::FTrail::SelectNone()
```

Границы Ctags · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-181145"></a>

## UE::SequencerAnimTools::FTrail::UpdateKeysInRange

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 149 · function

```
void UE::SequencerAnimTools::FTrail::UpdateKeysInRange(const TRange<FFrameNumber> & ViewRange)
```

Границы Ctags · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-181146"></a>

## UE::SequencerAnimTools::FTrail::ClearCachedData

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 150 · function

```
void UE::SequencerAnimTools::FTrail::ClearCachedData()
```

Границы Ctags · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-181147"></a>

## UE::SequencerAnimTools::FTrail::HasStartedEvaluating

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 151 · function

```
void UE::SequencerAnimTools::FTrail::HasStartedEvaluating()
```

Границы Ctags · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-181148"></a>

## UE::SequencerAnimTools::FTrail::ReadyToDrawTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 152 · function

```
void UE::SequencerAnimTools::FTrail::ReadyToDrawTrail(FColorState & ColorState,const FCurrentFramesInfo * InCurrentFramesInfo,bool bIsEvaluating,bool bIsPinned)
```

Границы Ctags · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-181149"></a>

## UE::SequencerAnimTools::FTrail::ActorChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 153 · function

```
void UE::SequencerAnimTools::FTrail::ActorChanged(AActor * InActor)
```

Границы Ctags · строки 153–153

```
153 Пустое тело функции.
```

<a id="sym-181150"></a>

## UE::SequencerAnimTools::FTrail::HandleObjectsChanged

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 154 · prototype

```
bool UE::SequencerAnimTools::FTrail::HandleObjectsChanged(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-0181.md#sym-180951)

<a id="sym-181151"></a>

## UE::SequencerAnimTools::FTrail::GetKeyTimes

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 157 · function

```
TArray<FFrameNumber> UE::SequencerAnimTools::FTrail::GetKeyTimes() const
```

AST · строки 157–157

```
157 Возвращает TArray<FFrameNumber>()
```

<a id="sym-181152"></a>

## UE::SequencerAnimTools::FTrail::GetSelectedKeyTimes

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 158 · function

```
TArray<FFrameNumber> UE::SequencerAnimTools::FTrail::GetSelectedKeyTimes() const
```

AST · строки 158–158

```
158 Возвращает TArray<FFrameNumber>()
```

<a id="sym-181153"></a>

## UE::SequencerAnimTools::FTrail::GetTrajectoryPointsForDisplay

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 160 · function

```
void UE::SequencerAnimTools::FTrail::GetTrajectoryPointsForDisplay(const FCurrentFramesInfo & InCurrentFramesInfo,bool bIsEvaluating,TArray<FVector> & OutPoints,TArray<FFrameNumber> & OutFrames)
```

AST · строки 160–166

```
162 Если (FTrajectoryDrawInfo* DI = GetDrawInfo())
164   Вызывает DI->GetTrajectoryPointsForDisplay(FTransform::Identity, GetParentSpaceTransform(), InCurrentFramesInfo, bIsEvaluating, OutPoints, OutFrames)
```

<a id="sym-181154"></a>

## UE::SequencerAnimTools::FTrail::GetTickPointsForDisplay

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 167 · function

```
void UE::SequencerAnimTools::FTrail::GetTickPointsForDisplay(const FTrailScreenSpaceTransform & InScreenSpaceTransform,const FCurrentFramesInfo & InCurrentFramesInfo,bool bIsEvaluating,TArray<FVector2D> & OutTicks,TArray<FVector2D> & OutTickTangents)
```

AST · строки 167–173

```
169 Если (FTrajectoryDrawInfo* DI = GetDrawInfo())
171   Вызывает DI->GetTickPointsForDisplay(FTransform::Identity, GetParentSpaceTransform(), InScreenSpaceTransform, InCurrentFramesInfo, bIsEvaluating, OutTicks, OutTickTangents)
```

<a id="sym-181155"></a>

## UE::SequencerAnimTools::FTrail::GetOffsetTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 176 · function

```
FTransform UE::SequencerAnimTools::FTrail::GetOffsetTransform() const
```

AST · строки 176–176

```
176 Возвращает FTransform::Identity
```

<a id="sym-181156"></a>

## UE::SequencerAnimTools::FTrail::ClearOffsetTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 177 · function

```
void UE::SequencerAnimTools::FTrail::ClearOffsetTransform()
```

Передаёт управление ForceEvaluateNextTick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 177–177

```
177 Вызывает ForceEvaluateNextTick()
```

<a id="sym-181157"></a>

## UE::SequencerAnimTools::FTrail::HasOffsetTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 178 · function

```
bool UE::SequencerAnimTools::FTrail::HasOffsetTransform()
```

AST · строки 178–178

```
178 Возвращает !GetOffsetTransform().Equals(FTransform::Identity)
```

<a id="sym-181158"></a>

## UE::SequencerAnimTools::FTrail::GetParentSpaceTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 180 · function

```
FTransform UE::SequencerAnimTools::FTrail::GetParentSpaceTransform() const
```

AST · строки 180–180

```
180 Возвращает FTransform::Identity
```

<a id="sym-181159"></a>

## UE::SequencerAnimTools::FTrail::SetSpace

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 181 · function

```
void UE::SequencerAnimTools::FTrail::SetSpace(AActor * InActor,const FName & InComponentName)
```

Границы Ctags · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-181160"></a>

## UE::SequencerAnimTools::FTrail::ClearSpace

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 182 · function

```
void UE::SequencerAnimTools::FTrail::ClearSpace()
```

Границы Ctags · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-181161"></a>

## UE::SequencerAnimTools::FTrail::ForceEvaluateNextTick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 184 · function

```
void UE::SequencerAnimTools::FTrail::ForceEvaluateNextTick()
```

Выполняет присваивание bForceEvaluateNextTick из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–184

```
184 Записывает в bForceEvaluateNextTick значение true
```

<a id="sym-181162"></a>

## UE::SequencerAnimTools::FTrail::GetColor

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 186 · prototype

```
void UE::SequencerAnimTools::FTrail::GetColor(const FFrameNumber & CurrentTime,FColorState & InOutColorState)
```

[Разбор связанной реализации](symbols-0181.md#sym-180954)

<a id="sym-181163"></a>

## UE::SequencerAnimTools::FTrail::FMotionTrailState::~FMotionTrailState

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 191 · prototype

```
UE::SequencerAnimTools::FTrail::FMotionTrailState::~FMotionTrailState()
```

Явное объявление · строки 191–191

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-181164"></a>

## UE::SequencerAnimTools::FTrail::FMotionTrailState::RestoreTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 192 · prototype

```
void UE::SequencerAnimTools::FTrail::FMotionTrailState::RestoreTrail(FTrailHierarchy * TrailHierarchy)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181165"></a>

## UE::SequencerAnimTools::FTrail::GetMotionTrailState

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 194 · function

```
TUniquePtr<FMotionTrailState> UE::SequencerAnimTools::FTrail::GetMotionTrailState() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 194–194

```
194 Возвращает nullptr
```

<a id="sym-181166"></a>

## UE::SequencerAnimTools::FTrail::GetDrawInfo

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 196 · function

```
FTrajectoryDrawInfo * UE::SequencerAnimTools::FTrail::GetDrawInfo() const
```

Возвращает результат DrawInfo.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает DrawInfo.Get()
```

<a id="sym-181167"></a>

## UE::SequencerAnimTools::FTrail::GetCacheState

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/Trail.h, строка 198 · function

```
ETrailCacheState UE::SequencerAnimTools::FTrail::GetCacheState() const
```

AST · строки 198–198

```
198 Возвращает CacheState
```

<a id="sym-181168"></a>

## UE::SequencerAnimTools::FTrailVisibilityManager::IsTrailVisible

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 20 · function

```
bool UE::SequencerAnimTools::FTrailVisibilityManager::IsTrailVisible(const FGuid & Guid,const FTrail * Trail,bool bShowSelected=true) const
```

AST · строки 20–24

```
22 Возвращает !InactiveMask.Contains(Guid) && !VisibilityMask.Contains(Guid) && (AlwaysVisible.Contains(Guid) || (bShowSelected == true && (Selected.Contains(Guid) || ControlSelected.Contains(Guid))) || Trail->IsAnythingSelected()) && Guid.IsValid()
```

<a id="sym-181169"></a>

## UE::SequencerAnimTools::FTrailVisibilityManager::IsTrailAlwaysVisible

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 26 · function

```
bool UE::SequencerAnimTools::FTrailVisibilityManager::IsTrailAlwaysVisible(const FGuid & Guid) const
```

Возвращает результат AlwaysVisible.Contains с аргументами Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает AlwaysVisible.Contains(Guid)
```

<a id="sym-181170"></a>

## UE::SequencerAnimTools::FTrailVisibilityManager::SetTrailAlwaysVisible

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 30 · function

```
void UE::SequencerAnimTools::FTrailVisibilityManager::SetTrailAlwaysVisible(const FGuid & Guid,bool bSet)
```

AST · строки 30–40

```
32 Если (bSet)
34   Вызывает AlwaysVisible.Add(Guid)
36 Иначе
38   Вызывает AlwaysVisible.Remove(Guid)
```

<a id="sym-181171"></a>

## UE::SequencerAnimTools::FTrailVisibilityManager::Reset

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 42 · function

```
void UE::SequencerAnimTools::FTrailVisibilityManager::Reset()
```

AST · строки 42–49

```
44 Вызывает InactiveMask.Empty()
45 Вызывает VisibilityMask.Empty()
46 Вызывает AlwaysVisible.Empty()
47 Вызывает Selected.Empty()
48 Вызывает ControlSelected.Empty()
```

<a id="sym-181172"></a>

## UE::SequencerAnimTools::ITrailHierarchyRenderer::~ITrailHierarchyRenderer

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 61 · prototype

```
UE::SequencerAnimTools::ITrailHierarchyRenderer::~ITrailHierarchyRenderer()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-181173"></a>

## UE::SequencerAnimTools::ITrailHierarchyRenderer::Render

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 62 · prototype

```
void UE::SequencerAnimTools::ITrailHierarchyRenderer::Render(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181174"></a>

## UE::SequencerAnimTools::ITrailHierarchyRenderer::DrawHUD

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 63 · prototype

```
void UE::SequencerAnimTools::ITrailHierarchyRenderer::DrawHUD(const FSceneView * View,FCanvas * Canvas)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181175"></a>

## UE::SequencerAnimTools::FTrailHierarchyRenderer::FTrailHierarchyRenderer

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 69 · function

```
UE::SequencerAnimTools::FTrailHierarchyRenderer::FTrailHierarchyRenderer(FTrailHierarchy * InOwningHierarchy,UMotionTrailToolOptions * InOptions)
```

AST · строки 69–71

```
70 Инициализирует — : OwningHierarchy(InOwningHierarchy), CachedOptions(InOptions)
71 Пустое тело функции.
```

<a id="sym-181176"></a>

## UE::SequencerAnimTools::FTrailHierarchyRenderer::Render

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 73 · prototype

```
void UE::SequencerAnimTools::FTrailHierarchyRenderer::Render(const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0181.md#sym-180955)

<a id="sym-181177"></a>

## UE::SequencerAnimTools::FTrailHierarchyRenderer::DrawHUD

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 74 · prototype

```
void UE::SequencerAnimTools::FTrailHierarchyRenderer::DrawHUD(const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0181.md#sym-180956)

<a id="sym-181178"></a>

## UE::SequencerAnimTools::FTrailHierarchy::FTrailHierarchy

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 86 · function

```
UE::SequencerAnimTools::FTrailHierarchy::FTrailHierarchy()
```

AST · строки 86–95

```
87 Инициализирует — :TickViewRange(TRange<FFrameNumber>(0,0)) ,TickEvalRange(TRange<FFrameNumber>(0,0)) ,TicksPerSegment(1) ,LastTickEvalRange(TRange<FFrameNumber>(0,0)) ,LastTicksPerSegment(1) , AllTrails() , TimingStats() , VisibilityManager()
95 Пустое тело функции.
```

<a id="sym-181179"></a>

## UE::SequencerAnimTools::FTrailHierarchy::~FTrailHierarchy

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 97 · prototype

```
UE::SequencerAnimTools::FTrailHierarchy::~FTrailHierarchy()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-181180"></a>

## UE::SequencerAnimTools::FTrailHierarchy::FTrailHierarchy

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 99 · prototype

```
UE::SequencerAnimTools::FTrailHierarchy::FTrailHierarchy(const FTrailHierarchy &)
```

Явное объявление · строки 99–99

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-181181"></a>

## UE::SequencerAnimTools::FTrailHierarchy::operator =

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 100 · prototype

```
FTrailHierarchy & UE::SequencerAnimTools::FTrailHierarchy::operator =(const FTrailHierarchy &)
```

Явное объявление · строки 100–100

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-181182"></a>

## UE::SequencerAnimTools::FTrailHierarchy::Initialize

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 102 · prototype

```
void UE::SequencerAnimTools::FTrailHierarchy::Initialize()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181183"></a>

## UE::SequencerAnimTools::FTrailHierarchy::Destroy

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 103 · prototype

```
void UE::SequencerAnimTools::FTrailHierarchy::Destroy()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181184"></a>

## UE::SequencerAnimTools::FTrailHierarchy::GetRenderer

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 104 · prototype

```
ITrailHierarchyRenderer * UE::SequencerAnimTools::FTrailHierarchy::GetRenderer() const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181185"></a>

## UE::SequencerAnimTools::FTrailHierarchy::GetLocalTime

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 105 · prototype

```
FFrameNumber UE::SequencerAnimTools::FTrailHierarchy::GetLocalTime() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181186"></a>

## UE::SequencerAnimTools::FTrailHierarchy::GetFramesPerFrame

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 106 · prototype

```
FFrameNumber UE::SequencerAnimTools::FTrailHierarchy::GetFramesPerFrame() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181187"></a>

## UE::SequencerAnimTools::FTrailHierarchy::GetFramesPerSegment

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 107 · prototype

```
FFrameNumber UE::SequencerAnimTools::FTrailHierarchy::GetFramesPerSegment() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181188"></a>

## UE::SequencerAnimTools::FTrailHierarchy::GetCurrentFramesInfo

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 109 · prototype

```
const FCurrentFramesInfo * UE::SequencerAnimTools::FTrailHierarchy::GetCurrentFramesInfo() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181189"></a>

## UE::SequencerAnimTools::FTrailHierarchy::IsVisible

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 110 · prototype

```
bool UE::SequencerAnimTools::FTrailHierarchy::IsVisible(const FGuid & InTrailGuid) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180972)

<a id="sym-181190"></a>

## UE::SequencerAnimTools::FTrailHierarchy::CheckForChanges

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 111 · prototype

```
bool UE::SequencerAnimTools::FTrailHierarchy::CheckForChanges()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181191"></a>

## UE::SequencerAnimTools::FTrailHierarchy::IsTrailEvaluating

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 112 · prototype

```
bool UE::SequencerAnimTools::FTrailHierarchy::IsTrailEvaluating(const FGuid & InTrailGuid,bool bIndirectlyOnly) const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181192"></a>

## UE::SequencerAnimTools::FTrailHierarchy::CalculateEvalRangeArray

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 114 · prototype

```
void UE::SequencerAnimTools::FTrailHierarchy::CalculateEvalRangeArray()
```

[Разбор связанной реализации](symbols-0181.md#sym-180979)

<a id="sym-181193"></a>

## UE::SequencerAnimTools::FTrailHierarchy::Update

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 115 · prototype

```
void UE::SequencerAnimTools::FTrailHierarchy::Update()
```

[Разбор связанной реализации](symbols-0181.md#sym-180980)

<a id="sym-181194"></a>

## UE::SequencerAnimTools::FTrailHierarchy::HandleClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 116 · prototype

```
bool UE::SequencerAnimTools::FTrailHierarchy::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,FInputClick Click)
```

[Разбор связанной реализации](symbols-0181.md#sym-180964)

<a id="sym-181195"></a>

## UE::SequencerAnimTools::FTrailHierarchy::IsHitByClick

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 117 · prototype

```
bool UE::SequencerAnimTools::FTrailHierarchy::IsHitByClick(HHitProxy * HitProx)
```

[Разбор связанной реализации](symbols-0181.md#sym-180963)

<a id="sym-181196"></a>

## UE::SequencerAnimTools::FTrailHierarchy::BoxSelect

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 118 · prototype

```
bool UE::SequencerAnimTools::FTrailHierarchy::BoxSelect(FBox & InBox,bool InSelect=true)
```

[Разбор связанной реализации](symbols-0181.md#sym-180974)

<a id="sym-181197"></a>

## UE::SequencerAnimTools::FTrailHierarchy::FrustumSelect

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 119 · prototype

```
bool UE::SequencerAnimTools::FTrailHierarchy::FrustumSelect(const FConvexVolume & InFrustum,FEditorViewportClient * InViewportClient,bool InSelect=true)
```

[Разбор связанной реализации](symbols-0181.md#sym-180975)

<a id="sym-181198"></a>

## UE::SequencerAnimTools::FTrailHierarchy::IsAnythingSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 121 · prototype

```
bool UE::SequencerAnimTools::FTrailHierarchy::IsAnythingSelected(FVector & OutVectorPosition,FQuat & OutRotation) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180966)

<a id="sym-181199"></a>

## UE::SequencerAnimTools::FTrailHierarchy::IsAnythingSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 122 · prototype

```
bool UE::SequencerAnimTools::FTrailHierarchy::IsAnythingSelected(TArray<FVector> & OutVectorPositions,bool bAllPositions=false) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180967)

<a id="sym-181200"></a>

## UE::SequencerAnimTools::FTrailHierarchy::IsAnythingSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 123 · prototype

```
bool UE::SequencerAnimTools::FTrailHierarchy::IsAnythingSelected() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180965)

<a id="sym-181201"></a>

## UE::SequencerAnimTools::FTrailHierarchy::SelectNone

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 124 · prototype

```
void UE::SequencerAnimTools::FTrailHierarchy::SelectNone()
```

[Разбор связанной реализации](symbols-0181.md#sym-180969)

<a id="sym-181202"></a>

## UE::SequencerAnimTools::FTrailHierarchy::IsSelected

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 125 · prototype

```
bool UE::SequencerAnimTools::FTrailHierarchy::IsSelected(const FGuid & Key) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180968)

<a id="sym-181203"></a>

## UE::SequencerAnimTools::FTrailHierarchy::IsAlwaysVisible

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 126 · prototype

```
bool UE::SequencerAnimTools::FTrailHierarchy::IsAlwaysVisible(const FGuid Key) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180973)

<a id="sym-181204"></a>

## UE::SequencerAnimTools::FTrailHierarchy::AddTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 128 · prototype

```
void UE::SequencerAnimTools::FTrailHierarchy::AddTrail(const FGuid & Key,TUniquePtr<FTrail> && TrailPtr)
```

[Разбор связанной реализации](symbols-0181.md#sym-180981)

<a id="sym-181205"></a>

## UE::SequencerAnimTools::FTrailHierarchy::RemoveTrail

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 129 · prototype

```
void UE::SequencerAnimTools::FTrailHierarchy::RemoveTrail(const FGuid & Key)
```

[Разбор связанной реализации](symbols-0181.md#sym-180982)

<a id="sym-181206"></a>

## UE::SequencerAnimTools::FTrailHierarchy::StartTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 131 · prototype

```
bool UE::SequencerAnimTools::FTrailHierarchy::StartTracking()
```

[Разбор связанной реализации](symbols-0181.md#sym-180976)

<a id="sym-181207"></a>

## UE::SequencerAnimTools::FTrailHierarchy::ApplyDelta

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 132 · prototype

```
bool UE::SequencerAnimTools::FTrailHierarchy::ApplyDelta(const FVector & Pos,const FRotator & Rot,const FVector & WidgetLocation,bool bApplyToOffset)
```

[Разбор связанной реализации](symbols-0181.md#sym-180977)

<a id="sym-181208"></a>

## UE::SequencerAnimTools::FTrailHierarchy::EndTracking

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 133 · prototype

```
bool UE::SequencerAnimTools::FTrailHierarchy::EndTracking()
```

[Разбор связанной реализации](symbols-0181.md#sym-180978)

<a id="sym-181209"></a>

## UE::SequencerAnimTools::FTrailHierarchy::TranslateSelectedKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 135 · prototype

```
void UE::SequencerAnimTools::FTrailHierarchy::TranslateSelectedKeys(bool bRight)
```

[Разбор связанной реализации](symbols-0181.md#sym-180970)

<a id="sym-181210"></a>

## UE::SequencerAnimTools::FTrailHierarchy::DeleteSelectedKeys

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 136 · prototype

```
void UE::SequencerAnimTools::FTrailHierarchy::DeleteSelectedKeys()
```

[Разбор связанной реализации](symbols-0181.md#sym-180971)

<a id="sym-181211"></a>

## UE::SequencerAnimTools::FTrailHierarchy::GetViewFrameRange

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 138 · function

```
const TRange<FFrameNumber> & UE::SequencerAnimTools::FTrailHierarchy::GetViewFrameRange() const
```

Границы Ctags · строки 138–138

```
138 Возвращает TickViewRange
```

<a id="sym-181212"></a>

## UE::SequencerAnimTools::FTrailHierarchy::GetTicksPerSegment

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 139 · function

```
FFrameNumber UE::SequencerAnimTools::FTrailHierarchy::GetTicksPerSegment() const
```

AST · строки 139–139

```
139 Возвращает TicksPerSegment
```

<a id="sym-181213"></a>

## UE::SequencerAnimTools::FTrailHierarchy::GetAllTrails

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 140 · function

```
const TMap<FGuid,TUniquePtr<FTrail>> & UE::SequencerAnimTools::FTrailHierarchy::GetAllTrails() const
```

Границы Ctags · строки 140–140

```
140 Возвращает AllTrails
```

<a id="sym-181214"></a>

## UE::SequencerAnimTools::FTrailHierarchy::GetTimingStats

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 142 · function

```
const TMap<FString,FTimespan> & UE::SequencerAnimTools::FTrailHierarchy::GetTimingStats() const
```

Границы Ctags · строки 142–142

```
142 Возвращает TimingStats
```

<a id="sym-181215"></a>

## UE::SequencerAnimTools::FTrailHierarchy::GetTimingStats

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 143 · function

```
TMap<FString,FTimespan> & UE::SequencerAnimTools::FTrailHierarchy::GetTimingStats()
```

Границы Ctags · строки 143–143

```
143 Возвращает TimingStats
```

<a id="sym-181216"></a>

## UE::SequencerAnimTools::FTrailHierarchy::GetVisibilityManager

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 145 · function

```
FTrailVisibilityManager & UE::SequencerAnimTools::FTrailHierarchy::GetVisibilityManager()
```

Границы Ctags · строки 145–145

```
145 Возвращает VisibilityManager
```

<a id="sym-181217"></a>

## UE::SequencerAnimTools::FTrailHierarchy::GetTrailCategory

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 147 · function

```
ETrailCategory UE::SequencerAnimTools::FTrailHierarchy::GetTrailCategory() const
```

AST · строки 147–147

```
147 Возвращает TrailCategory
```

<a id="sym-181218"></a>

## UE::SequencerAnimTools::FTrailHierarchy::RemoveTrailIfNotAlwaysVisible

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 150 · prototype

```
void UE::SequencerAnimTools::FTrailHierarchy::RemoveTrailIfNotAlwaysVisible(const FGuid & Key)
```

[Разбор связанной реализации](symbols-0181.md#sym-180983)

<a id="sym-181219"></a>

## UE::SequencerAnimTools::FTrailHierarchy::OpenContextMenu

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrailHierarchy.h, строка 152 · prototype

```
void UE::SequencerAnimTools::FTrailHierarchy::OpenContextMenu(const FGuid & TrailGuid)
```

[Разбор связанной реализации](symbols-0181.md#sym-180962)

<a id="sym-181220"></a>

## UE::SequencerAnimTools::FTrailScreenSpaceTransform::FTrailScreenSpaceTransform

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 24 · function

```
UE::SequencerAnimTools::FTrailScreenSpaceTransform::FTrailScreenSpaceTransform(const FSceneView * InView,const float InDPIScale=1.0f)
```

AST · строки 24–27

```
25 Инициализирует — : View(InView) , DPIScale(InDPIScale)
27 Пустое тело функции.
```

<a id="sym-181221"></a>

## UE::SequencerAnimTools::FTrailScreenSpaceTransform::ProjectPoint

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 29 · prototype

```
TOptional<FVector2D> UE::SequencerAnimTools::FTrailScreenSpaceTransform::ProjectPoint(const FVector & Point) const
```

[Разбор связанной реализации](symbols-0181.md#sym-180984)

<a id="sym-181222"></a>

## UE::SequencerAnimTools::FFrameCalculator::FFrameCalculator

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 41 · function

```
UE::SequencerAnimTools::FFrameCalculator::FFrameCalculator()
```

Передаёт управление IndicesToCalculate.Reserve с аргументами IndicesToCalculatePerBucket. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает IndicesToCalculate.Reserve(IndicesToCalculatePerBucket)
```

<a id="sym-181223"></a>

## UE::SequencerAnimTools::FFrameCalculator::SetUpFrameCalculator

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 45 · prototype

```
void UE::SequencerAnimTools::FFrameCalculator::SetUpFrameCalculator(const UE::AIE::FFrameTimeByIndex & InCurrentFrameTimes,TRange<FFrameNumber> ViewRange)
```

[Разбор связанной реализации](symbols-0181.md#sym-180985)

<a id="sym-181224"></a>

## UE::SequencerAnimTools::FFrameCalculator::AddMustHaveIndices

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 46 · prototype

```
void UE::SequencerAnimTools::FFrameCalculator::AddMustHaveIndices(const TArray<int32> & InMustHaveIndices)
```

[Разбор связанной реализации](symbols-0181.md#sym-180987)

<a id="sym-181225"></a>

## UE::SequencerAnimTools::FFrameCalculator::Reset

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 47 · prototype

```
void UE::SequencerAnimTools::FFrameCalculator::Reset()
```

[Разбор связанной реализации](symbols-0181.md#sym-180988)

<a id="sym-181226"></a>

## UE::SequencerAnimTools::FFrameCalculator::CalculateIndices

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 48 · prototype

```
bool UE::SequencerAnimTools::FFrameCalculator::CalculateIndices()
```

[Разбор связанной реализации](symbols-0181.md#sym-180989)

<a id="sym-181227"></a>

## UE::SequencerAnimTools::FFrameCalculator::CalculateStartEndIndices

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 64 · prototype

```
void UE::SequencerAnimTools::FFrameCalculator::CalculateStartEndIndices()
```

[Разбор связанной реализации](symbols-0181.md#sym-180986)

<a id="sym-181228"></a>

## UE::SequencerAnimTools::FCurrentFramesInfo::SetViewRange

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 71 · prototype

```
void UE::SequencerAnimTools::FCurrentFramesInfo::SetViewRange(const TRange<FFrameNumber> & InViewRange,bool bInViewRangeIsEvalRange)
```

[Разбор связанной реализации](symbols-0181.md#sym-180990)

<a id="sym-181229"></a>

## UE::SequencerAnimTools::FCurrentFramesInfo::SetUpFrameTimes

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 72 · prototype

```
void UE::SequencerAnimTools::FCurrentFramesInfo::SetUpFrameTimes(const TRange<FFrameNumber> & InEvalFrameRange,const FFrameNumber & InFrameStep)
```

[Разбор связанной реализации](symbols-0181.md#sym-180991)

<a id="sym-181230"></a>

## UE::SequencerAnimTools::FCurrentFramesInfo::AddMustHaveTimes

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 73 · prototype

```
void UE::SequencerAnimTools::FCurrentFramesInfo::AddMustHaveTimes(const TSet<FFrameNumber> & InMustHaveTimes,const FFrameNumber & InFrameNumber)
```

[Разбор связанной реализации](symbols-0181.md#sym-180992)

<a id="sym-181231"></a>

## UE::SequencerAnimTools::FCurrentFramesInfo::IndicesToCalculate

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 74 · prototype

```
const TArray<int32> & UE::SequencerAnimTools::FCurrentFramesInfo::IndicesToCalculate() const
```

[Разбор связанной реализации](symbols-0181.md#sym-180993)

<a id="sym-181232"></a>

## UE::SequencerAnimTools::FCurrentFramesInfo::KeepCalculating

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 75 · prototype

```
bool UE::SequencerAnimTools::FCurrentFramesInfo::KeepCalculating()
```

[Разбор связанной реализации](symbols-0181.md#sym-180994)

<a id="sym-181233"></a>

## UE::SequencerAnimTools::FCurrentFramesInfo::Reset

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 76 · prototype

```
void UE::SequencerAnimTools::FCurrentFramesInfo::Reset()
```

[Разбор связанной реализации](symbols-0181.md#sym-180995)

<a id="sym-181234"></a>

## UE::SequencerAnimTools::FTrajectoryDrawInfo::FTrajectoryDrawInfo

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 96 · function

```
UE::SequencerAnimTools::FTrajectoryDrawInfo::FTrajectoryDrawInfo(EMotionTrailTrailStyle InStyle,const FLinearColor & InColor,TSharedPtr<UE::AIE::FArrayOfTransforms> & InArrayOfTransforms,TSharedPtr<UE::AIE::FArrayOfTransforms> & InParentSpaceArrayOfTransforms)
```

AST · строки 96–101

```
98 Инициализирует — : Color(InColor) , ArrayOfTransforms(InArrayOfTransforms) , ParentSpaceTransforms(InParentSpaceArrayOfTransforms)
101 Пустое тело функции.
```

<a id="sym-181235"></a>

## UE::SequencerAnimTools::FTrajectoryDrawInfo::~FTrajectoryDrawInfo

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 103 · prototype

```
UE::SequencerAnimTools::FTrajectoryDrawInfo::~FTrajectoryDrawInfo()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-181236"></a>

## UE::SequencerAnimTools::FTrajectoryDrawInfo::GetTrajectoryPointsForDisplay

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 104 · prototype

```
void UE::SequencerAnimTools::FTrajectoryDrawInfo::GetTrajectoryPointsForDisplay(const FTransform & OffsetTransform,const FTransform & ParentSpaceTransform,const FCurrentFramesInfo & InCurrentFramesInfo,bool bIsEvaluating,TArray<FVector> & OutPoints,TArray<FFrameNumber> & OutFrames)
```

[Разбор связанной реализации](symbols-0181.md#sym-180996)

<a id="sym-181237"></a>

## UE::SequencerAnimTools::FTrajectoryDrawInfo::GetTickPointsForDisplay

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 105 · prototype

```
void UE::SequencerAnimTools::FTrajectoryDrawInfo::GetTickPointsForDisplay(const FTransform & OffsetTransform,const FTransform & ParentSpaceTransform,const FTrailScreenSpaceTransform & ScreenSpaceTransform,const FCurrentFramesInfo & InCurrentFramesInfo,bool bIsEvaluating,TArray<FVector2D> & OutTicks,TArray<FVector2D> & OutTickTangents)
```

[Разбор связанной реализации](symbols-0181.md#sym-180997)

<a id="sym-181238"></a>

## UE::SequencerAnimTools::FTrajectoryDrawInfo::GetPoint

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 106 · prototype

```
FVector UE::SequencerAnimTools::FTrajectoryDrawInfo::GetPoint(const FTransform & OffsetTransform,const FTransform & ParentSpaceTransform,const FCurrentFramesInfo & InDisplayContext,const FFrameNumber & InTime)
```

[Разбор связанной реализации](symbols-0181.md#sym-180998)

<a id="sym-181239"></a>

## UE::SequencerAnimTools::FTrajectoryDrawInfo::SetColor

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 109 · function

```
void UE::SequencerAnimTools::FTrajectoryDrawInfo::SetColor(const FLinearColor & InColor)
```

Выполняет присваивание Color из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–109

```
109 Записывает в Color значение InColor
```

<a id="sym-181240"></a>

## UE::SequencerAnimTools::FTrajectoryDrawInfo::GetColor

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 110 · function

```
FLinearColor UE::SequencerAnimTools::FTrajectoryDrawInfo::GetColor() const
```

AST · строки 110–110

```
110 Возвращает Color
```

<a id="sym-181241"></a>

## UE::SequencerAnimTools::FTrajectoryDrawInfo::SetStyle

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 111 · function

```
void UE::SequencerAnimTools::FTrajectoryDrawInfo::SetStyle(EMotionTrailTrailStyle InStyle)
```

Выполняет присваивание Style из InStyle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–111

```
111 Записывает в Style значение InStyle
```

<a id="sym-181242"></a>

## UE::SequencerAnimTools::FTrajectoryDrawInfo::GetStyle

Plugins/Editor/SequencerAnimTools/Source/SequencerAnimTools/Public/TrajectoryDrawInfo.h, строка 112 · function

```
EMotionTrailTrailStyle UE::SequencerAnimTools::FTrajectoryDrawInfo::GetStyle() const
```

AST · строки 112–112

```
112 Возвращает Style
```

<a id="sym-181243"></a>

## UReimportSpeedTreeFactory::CanReimport

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Classes/ReimportSpeedTreeFactory.h, строка 21 · prototype

```
bool UReimportSpeedTreeFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0182.md#sym-181263)

Комментарий исходника

```
~ Begin FReimportHandler interface
```

<a id="sym-181244"></a>

## UReimportSpeedTreeFactory::SetReimportPaths

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Classes/ReimportSpeedTreeFactory.h, строка 22 · prototype

```
void UReimportSpeedTreeFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-0182.md#sym-181264)

<a id="sym-181245"></a>

## UReimportSpeedTreeFactory::Reimport

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Classes/ReimportSpeedTreeFactory.h, строка 23 · prototype

```
EReimportResult::Type UReimportSpeedTreeFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-0182.md#sym-181265)

<a id="sym-181246"></a>

## UReimportSpeedTreeFactory::GetPriority

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Classes/ReimportSpeedTreeFactory.h, строка 24 · prototype

```
int32 UReimportSpeedTreeFactory::GetPriority() const
```

[Разбор связанной реализации](symbols-0182.md#sym-181266)

<a id="sym-181247"></a>

## UReimportSpeedTreeFactory::GetFactoryObject

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Classes/ReimportSpeedTreeFactory.h, строка 25 · function

```
TObjectPtr<UObject> * UReimportSpeedTreeFactory::GetFactoryObject() const
```

Применяет унарный оператор & к GCMark и возвращает результат.

AST · строки 25–28

```
27 Возвращает &GCMark
```

<a id="sym-181248"></a>

## USpeedTreeImportData::CopyFrom

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Classes/SpeedTreeImportData.h, строка 110 · prototype

```
void USpeedTreeImportData::CopyFrom(USpeedTreeImportData * Other)
```

[Разбор связанной реализации](symbols-0182.md#sym-181269)

<a id="sym-181249"></a>

## FSpeedTreeImportDataDetails::MakeInstance

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Classes/SpeedTreeImportData.h, строка 119 · prototype

```
TSharedRef<IDetailCustomization> FSpeedTreeImportDataDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0182.md#sym-181271)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-181250"></a>

## FSpeedTreeImportDataDetails::CustomizeDetails

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Classes/SpeedTreeImportData.h, строка 122 · prototype

```
void FSpeedTreeImportDataDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0182.md#sym-181272)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-181251"></a>

## FSpeedTreeImportDataDetails::FSpeedTreeImportDataDetails

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Classes/SpeedTreeImportData.h, строка 125 · prototype

```
FSpeedTreeImportDataDetails::FSpeedTreeImportDataDetails()
```

[Разбор связанной реализации](symbols-0182.md#sym-181270)

<a id="sym-181252"></a>

## FSpeedTreeImportDataDetails::OnForceRefresh

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Classes/SpeedTreeImportData.h, строка 127 · prototype

```
void FSpeedTreeImportDataDetails::OnForceRefresh()
```

[Разбор связанной реализации](symbols-0182.md#sym-181273)

<a id="sym-181253"></a>

## USpeedTreeImportFactory::GetDisplayName

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Classes/SpeedTreeImportFactory.h, строка 23 · prototype

```
FText USpeedTreeImportFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0182.md#sym-181287)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-181254"></a>

## USpeedTreeImportFactory::FactoryCanImport

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Classes/SpeedTreeImportFactory.h, строка 24 · prototype

```
bool USpeedTreeImportFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0182.md#sym-181288)

<a id="sym-181255"></a>

## USpeedTreeImportFactory::DoesSupportClass

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Classes/SpeedTreeImportFactory.h, строка 26 · prototype

```
bool USpeedTreeImportFactory::DoesSupportClass(UClass * Class)
```

[Разбор связанной реализации](symbols-0182.md#sym-181289)

<a id="sym-181256"></a>

## USpeedTreeImportFactory::ResolveSupportedClass

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Classes/SpeedTreeImportFactory.h, строка 27 · prototype

```
UClass * USpeedTreeImportFactory::ResolveSupportedClass()
```

[Разбор связанной реализации](symbols-0182.md#sym-181290)

<a id="sym-181257"></a>

## USpeedTreeImportFactory::FactoryCreateBinary

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Classes/SpeedTreeImportFactory.h, строка 28 · prototype

```
UObject * USpeedTreeImportFactory::FactoryCreateBinary(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0182.md#sym-181307)

<a id="sym-181258"></a>

## USpeedTreeImportFactory::FactoryCreateBinary7

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Classes/SpeedTreeImportFactory.h, строка 30 · prototype

```
UObject * USpeedTreeImportFactory::FactoryCreateBinary7(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0182.md#sym-181303)

<a id="sym-181259"></a>

## USpeedTreeImportFactory::FactoryCreateBinary8

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Classes/SpeedTreeImportFactory.h, строка 31 · prototype

```
UObject * USpeedTreeImportFactory::FactoryCreateBinary8(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0182.md#sym-181304)

<a id="sym-181260"></a>

## USpeedTreeImportFactory::FactoryCreateBinary9

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Classes/SpeedTreeImportFactory.h, строка 32 · prototype

```
UObject * USpeedTreeImportFactory::FactoryCreateBinary9(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0182.md#sym-181305)

<a id="sym-181261"></a>

## USpeedTreeImportFactory::GetAutomatedImportOptions

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Classes/SpeedTreeImportFactory.h, строка 35 · prototype

```
USpeedTreeImportData * USpeedTreeImportFactory::GetAutomatedImportOptions(USpeedTreeImportData * ExistingImportData) const
```

[Разбор связанной реализации](symbols-0182.md#sym-181306)

<a id="sym-181262"></a>

## UReimportSpeedTreeFactory::UReimportSpeedTreeFactory

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/ReimportSpeedTreeFactory.cpp, строка 17 · function

```
UReimportSpeedTreeFactory::UReimportSpeedTreeFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–29

```
18 Инициализирует — : Super(ObjectInitializer)
20 Ветка препроцессора — #if WITH_SPEEDTREE
21   Записывает в SupportedClass значение UStaticMesh::StaticClass()
22   Вызывает Formats.Add(TEXT("srt;SpeedTree"))
23   Вызывает Formats.Add(TEXT("st;SpeedTree v8"))
24   Вызывает Formats.Add(TEXT("st9;SpeedTree v9"))
27 Записывает в bCreateNew значение false
28 Записывает в bText значение false
```

<a id="sym-181263"></a>

## UReimportSpeedTreeFactory::CanReimport

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/ReimportSpeedTreeFactory.cpp, строка 31 · function

```
bool UReimportSpeedTreeFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 31–51

```
33 Ветка препроцессора — #if WITH_SPEEDTREE
34   Объявляет — UStaticMesh* Mesh = Cast<UStaticMesh>(Obj);
35   Если (Mesh && Mesh->GetAssetImportData())
37     Объявляет — const FString FileExtension = FPaths::GetExtension(Mesh->GetAssetImportData()->GetFirstFilename());
38     Объявляет — const bool bIsSpeedTree = (FCString::Stricmp(*FileExtension, TEXT("SRT")) == 0) || (FCString::Stricmp(*FileExtension, TEXT("ST")) == 0) || (FCString::Stricmp(*FileExtension, TEXT("ST9")) == 0);
42     Если (bIsSpeedTree)
45       Вызывает Mesh->GetAssetImportData()->ExtractFilenames(OutFilenames)
46       Возвращает true
50 Возвращает false
```

<a id="sym-181264"></a>

## UReimportSpeedTreeFactory::SetReimportPaths

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/ReimportSpeedTreeFactory.cpp, строка 53 · function

```
void UReimportSpeedTreeFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 53–62

```
55 Ветка препроцессора — #if WITH_SPEEDTREE
56   Объявляет — UStaticMesh* Mesh = Cast<UStaticMesh>(Obj);
57   Если (Mesh && Mesh->GetAssetImportData() && ensure(NewReimportPaths.Num() == 1))
59     Вызывает Mesh->GetAssetImportData()->UpdateFilenameOnly(NewReimportPaths[0])
```

<a id="sym-181265"></a>

## UReimportSpeedTreeFactory::Reimport

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/ReimportSpeedTreeFactory.cpp, строка 64 · function

```
EReimportResult::Type UReimportSpeedTreeFactory::Reimport(UObject * Obj)
```

AST · строки 64–115

```
66 Ветка препроцессора — #if WITH_SPEEDTREE
67   Объявляет — UStaticMesh* Mesh = Cast<UStaticMesh>(Obj);
68   Если (!Mesh)
70     Возвращает EReimportResult::Failed
73   Объявляет — const FString Filename = Mesh->GetAssetImportData()->GetFirstFilename();
74   Объявляет — const FString FileExtension = FPaths::GetExtension(Filename);
75   Объявляет — const bool bIsSpeedTree = (FCString::Stricmp(*FileExtension, TEXT("SRT")) == 0) || (FCString::Stricmp(*FileExtension, TEXT("ST")) == 0) || (FCString::Stricmp(*FileExtension, TEXT("ST9")) == 0);
79   Если (!bIsSpeedTree)
81     Возвращает EReimportResult::Failed
84   Если (!(Filename.Len()))
88     Возвращает EReimportResult::Failed
91   Вызывает UE_LOGF(LogEditorFactories, Log, "Performing atomic reimport of [%ls]", *Filename)
93   Объявляет — bool OutCanceled = false;
95   Если (ImportObject(Mesh->GetClass(), Mesh->GetOuter(), *Mesh->GetName(), RF_Public | RF_Standalone, Filename, nullptr, OutCanceled) != nullptr)
97     Вызывает UE_LOGF(LogEditorFactories, Log, "-- imported successfully")
99     Вызывает Mesh->GetAssetImportData()->Update(Filename)
100     Вызывает Mesh->MarkPackageDirty()
102     Возвращает EReimportResult::Succeeded
104   Иначе
104     Если (OutCanceled)
106       Вызывает UE_LOGF(LogEditorFactories, Warning, "-- import canceled")
108     Иначе
110       Вызывает UE_LOGF(LogEditorFactories, Warning, "-- import failed")
114 Возвращает EReimportResult::Failed
```

<a id="sym-181266"></a>

## UReimportSpeedTreeFactory::GetPriority

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/ReimportSpeedTreeFactory.cpp, строка 117 · function

```
int32 UReimportSpeedTreeFactory::GetPriority() const
```

AST · строки 117–120

```
119 Возвращает ImportPriority
```

<a id="sym-181267"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportData.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSpeedTreeImportData,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-181268"></a>

## USpeedTreeImportData::USpeedTreeImportData

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportData.cpp, строка 31 · function

```
USpeedTreeImportData::USpeedTreeImportData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 31–37

```
32 Инициализирует — : Super(ObjectInitializer)
34 Записывает в ImportGeometryType значение IGT_3D
35 Записывает в TreeScale значение 30.48f
36 Записывает в LODType значение ILT_PaintedFoliage
```

<a id="sym-181269"></a>

## USpeedTreeImportData::CopyFrom

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportData.cpp, строка 39 · function

```
void USpeedTreeImportData::CopyFrom(USpeedTreeImportData * Other)
```

AST · строки 39–56

```
41 Записывает в TreeScale значение Other->TreeScale
42 Записывает в ImportGeometryType значение Other->ImportGeometryType
43 Записывает в LODType значение Other->LODType
44 Записывает в IncludeCollision значение Other->IncludeCollision
45 Записывает в MakeMaterialsCheck значение Other->MakeMaterialsCheck
46 Записывает в IncludeNormalMapCheck значение Other->IncludeNormalMapCheck
47 Записывает в IncludeDetailMapCheck значение Other->IncludeDetailMapCheck
48 Записывает в IncludeSpecularMapCheck значение Other->IncludeSpecularMapCheck
49 Записывает в IncludeBranchSeamSmoothing значение Other->IncludeBranchSeamSmoothing
50 Записывает в IncludeSpeedTreeAO значение Other->IncludeSpeedTreeAO
51 Записывает в IncludeColorAdjustment значение Other->IncludeColorAdjustment
52 Записывает в IncludeSubsurface значение Other->IncludeSubsurface
53 Записывает в IncludeVertexProcessingCheck значение Other->IncludeVertexProcessingCheck
54 Записывает в IncludeWindCheck значение Other->IncludeWindCheck
55 Записывает в IncludeSmoothLODCheck значение Other->IncludeSmoothLODCheck
```

<a id="sym-181270"></a>

## FSpeedTreeImportDataDetails::FSpeedTreeImportDataDetails

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportData.cpp, строка 58 · function

```
FSpeedTreeImportDataDetails::FSpeedTreeImportDataDetails()
```

AST · строки 58–62

```
60 Записывает в SpeedTreeImportData значение nullptr
61 Записывает в CachedDetailBuilder значение nullptr
```

<a id="sym-181271"></a>

## FSpeedTreeImportDataDetails::MakeInstance

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportData.cpp, строка 64 · function

```
TSharedRef<IDetailCustomization> FSpeedTreeImportDataDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FSpeedTreeImportDataDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает MakeShareable(new FSpeedTreeImportDataDetails)
```

<a id="sym-181272"></a>

## FSpeedTreeImportDataDetails::CustomizeDetails

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportData.cpp, строка 70 · function

```
void FSpeedTreeImportDataDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 70–153

```
72 Записывает в CachedDetailBuilder значение &DetailLayout
73 Объявляет — TArray<TWeakObjectPtr<UObject>> EditingObjects;
74 Вызывает DetailLayout.GetObjectsBeingCustomized(EditingObjects)
75 Вызывает check(EditingObjects.Num() == 1)
76 Записывает в SpeedTreeImportData значение Cast<USpeedTreeImportData>(EditingObjects[0].Get())
77 Если (SpeedTreeImportData == nullptr)
79   Завершает вызов без значения
83 Объявляет — const FString FileExtension = FPaths::GetExtension(SpeedTreeImportData->GetFirstFilename());
84 Объявляет — bool bSpeedTree8 = (FCString::Stricmp(*FileExtension, TEXT("ST")) == 0);
87 Вызывает DetailLayout.HideCategory(FName(TEXT("File Path")))
90 Вызывает DetailLayout.EditCategory(FName(TEXT("Mesh")), FText::GetEmpty(), ECategoryPriority::Important)
92 Если (bSpeedTree8)
94   Вызывает DetailLayout.HideProperty(FName(TEXT("TreeScale")))
95   Вызывает DetailLayout.HideProperty(FName(TEXT("ImportGeometryType")))
99 Объявляет — IDetailCategoryBuilder& MaterialsCategoryBuilder = DetailLayout.EditCategory(FName(TEXT("Materials")));
100 Объявляет — TArray<TSharedRef<IPropertyHandle>> MaterialCategoryDefaultProperties;
101 Вызывает MaterialsCategoryBuilder.GetDefaultProperties(MaterialCategoryDefaultProperties)
104 Объявляет — TSharedRef<IPropertyHandle> MakeMaterialsCheckProp = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(USpeedTreeImportData, MakeMaterialsCheck));
105 Вызывает MakeMaterialsCheckProp->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FSpeedTreeImportDataDetails::OnForceRefresh))
107 Объявляет — TSharedRef<IPropertyHandle> IncludeVertexProcessingCheckProp = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(USpeedTreeImportData, IncludeVertexProcessingCheck));
108 Вызывает IncludeVertexProcessingCheckProp->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FSpeedTreeImportDataDetails::OnForceRefresh))
111 Перебор — for (TSharedRef<IPropertyHandle> Handle : MaterialCategoryDefaultProperties)
113   Вызывает DetailLayout.HideProperty(Handle)
116 Вызывает MaterialsCategoryBuilder.AddProperty(MakeMaterialsCheckProp)
117 Если (SpeedTreeImportData->MakeMaterialsCheck)
119   Перебор — for (TSharedRef<IPropertyHandle> Handle : MaterialCategoryDefaultProperties)
122     Объявляет — const FString& SpeedTreeMetaData = Handle->GetMetaData(TEXT("SpeedTreeVersion"));
123     Если (bSpeedTree8 && SpeedTreeMetaData.Compare(TEXT("8")) != 0)
125       Переходит к следующей итерации — continue;
128     Объявляет — const FString& MetaData = Handle->GetMetaData(TEXT("EditCondition"));
129     Если (MetaData.Compare(TEXT("MakeMaterialsCheck")) == 0 && IncludeVertexProcessingCheckProp->GetProperty() != Handle->GetProperty())
131       Вызывает MaterialsCategoryBuilder.AddProperty(Handle)
135   Если (bSpeedTree8)
137     Вызывает MaterialsCategoryBuilder.AddProperty(IncludeVertexProcessingCheckProp)
139   Иначе
141     Объявляет — IDetailGroup& VertexProcessingGroup = MaterialsCategoryBuilder.AddGroup(FName(TEXT("VertexProcessingGroup")), LOCTEXT("VertexProcessingGroup_DisplayName", "Vertex Processing"), false, true);
142     Вызывает VertexProcessingGroup.AddPropertyRow(IncludeVertexProcessingCheckProp)
143     Перебор — for (TSharedRef<IPropertyHandle> Handle : MaterialCategoryDefaultProperties)
145       Объявляет — const FString& MetaData = Handle->GetMetaData(TEXT("EditCondition"));
146       Если (MetaData.Compare(TEXT("IncludeVertexProcessingCheck")) == 0)
148         Вызывает VertexProcessingGroup.AddPropertyRow(Handle)
```

<a id="sym-181273"></a>

## FSpeedTreeImportDataDetails::OnForceRefresh

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportData.cpp, строка 155 · function

```
void FSpeedTreeImportDataDetails::OnForceRefresh()
```

AST · строки 155–161

```
157 Если (CachedDetailBuilder)
159   Вызывает CachedDetailBuilder->ForceRefreshDetails()
```

<a id="sym-181274"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 99 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSpeedTreeImport,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-181275"></a>

## UE::SpeedTreeImporter::Private::ClearOutOldMesh

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 108 · function

```
TArray<FStaticMaterial> UE::SpeedTreeImporter::Private::ClearOutOldMesh(UStaticMesh & Mesh)
```

AST · строки 108–128

```
110 Объявляет — TArray<FStaticMaterial> OldMaterials;
112 Записывает в OldMaterials значение Mesh.GetStaticMaterials()
113 Объявляет — UMaterialInterface* DefaultMaterial = UMaterial::GetDefaultMaterial(MD_Surface);
114 Цикл — for (int32 i = 0; i < OldMaterials.Num(); ++i)
116   Объявляет — UMaterialInterface* MaterialInterface = OldMaterials[i].MaterialInterface;
117   Если (MaterialInterface && MaterialInterface != DefaultMaterial)
119     Вызывает MaterialInterface->PreEditChange(NULL)
120     Вызывает MaterialInterface->PostEditChange()
125 Вызывает Mesh.PreEditChange(NULL)
127 Возвращает OldMaterials
```

<a id="sym-181276"></a>

## SSpeedTreeImportOptions::SLATE_BEGIN_ARGS

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 149 · function

```
SSpeedTreeImportOptions::SLATE_BEGIN_ARGS(SSpeedTreeImportOptions)
```

AST · строки 149–152

```
150 Инициализирует — : _WidgetWindow() , _ReimportAssetData(nullptr)
152 Пустое тело функции.
```

<a id="sym-181277"></a>

## SSpeedTreeImportOptions::SLATE_ARGUMENT

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 153 · function

```
SSpeedTreeImportOptions::SLATE_ARGUMENT(TSharedPtr<SWindow>,WidgetWindow)
```

Границы Ctags · строки 153–169

```
160 Записывает в DetailsView значение nullptr
163 Объявляет — FName SpeedTreeImportDataName = TEXT("SpeedTreeImportData");
164 Если (UObject* ObjectToMove = FindObjectFast<UObject>(GetTransientPackage(), SpeedTreeImportDataName))
166   Вызывает ObjectToMove->Rename()
168 Записывает в SpeedTreeImportData значение NewObject<USpeedTreeImportData>(GetTransientPackage(), SpeedTreeImportDataName)
```

<a id="sym-181278"></a>

## SSpeedTreeImportOptions::Construct

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 171 · function

```
void SSpeedTreeImportOptions::Construct(const FArguments & InArgs)
```

AST · строки 171–260

```
173 Записывает в WidgetWindow значение InArgs._WidgetWindow
174 Объявляет — USpeedTreeImportData* ReimportAssetData = InArgs._ReimportAssetData;
176 Если (ReimportAssetData != nullptr)
180   Вызывает SpeedTreeImportData->CopyFrom(ReimportAssetData)
182 Иначе
185   Вызывает SpeedTreeImportData->LoadConfig()
189 Вызывает SpeedTreeImportData->Update(UFactory::GetCurrentFilename())
191 Объявляет — TSharedPtr<SBox> InspectorBox;
194 Операция — this->ChildSlot [ SNew(SBorder) . BorderImage(FAppStyle::GetBrush(TEXT("Menu.Background"))) . Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SAssignNew(InspectorBox, SBox) .MaxDesiredHeight(650.0f) .WidthOverride(400.0f) ] // Ok/Cancel +SVerticalBox::Slot() .AutoHeight() .Padding(5) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ //Left Button array SNew(SUniformGridPanel) .SlotPadding(3) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .Text(LOCTEXT("SpeedTreeOptionWindow_ResetToDefault", "Reset to Default")) .OnClicked(this, &SSpeedTreeImportOptions::OnResetToDefault) ] ] +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) [ //Right button array SNew(SUniformGridPanel) .SlotPadding(3) +SUniformGridPanel::Slot(0,0) [ SNew(SButton) .Text(LOCTEXT("SpeedTreeOptionWindow_Import", "Import")) .OnClicked(this, &SSpeedTreeImportOptions::OnImport) ] +SUniformGridPanel::Slot(1,0) [ SNew(SButton) .Text(LOCTEXT("SpeedTreeOptionWindow_Cancel", "Cancel")) .OnClicked(this, &SSpeedTreeImportOptions::OnCancel) ] ] ] ] ]
253 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
254 Объявляет — FDetailsViewArgs DetailsViewArgs;
255 Записывает в DetailsViewArgs.bAllowSearch значение false
256 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
257 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
258 Вызывает InspectorBox->SetContent(DetailsView->AsShared())
259 Вызывает DetailsView->SetObject(SpeedTreeImportData)
```

<a id="sym-181279"></a>

## SSpeedTreeImportOptions::ShouldImport

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 263 · function

```
bool SSpeedTreeImportOptions::ShouldImport()
```

AST · строки 263–266

```
265 Возвращает bImport
```

<a id="sym-181280"></a>

## SSpeedTreeImportOptions::OnImport

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 271 · function

```
FReply SSpeedTreeImportOptions::OnImport()
```

AST · строки 271–277

```
273 Записывает в bImport значение true
274 Вызывает WidgetWindow->RequestDestroyWindow()
275 Вызывает SpeedTreeImportData->SaveConfig(CPF_Config, nullptr, GConfig, false)
276 Возвращает FReply::Handled()
```

<a id="sym-181281"></a>

## SSpeedTreeImportOptions::OnResetToDefault

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 279 · function

```
FReply SSpeedTreeImportOptions::OnResetToDefault()
```

AST · строки 279–302

```
281 Если (DetailsView.IsValid())
284   Объявляет — UClass* Class = SpeedTreeImportData->GetClass();
285   Объявляет — UObject* CDO = Class->GetDefaultObject();
287   Цикл — for (FProperty* Property = Class->PropertyLink; Property; Property = Property->PropertyLinkNext)
290     Если (Property->HasAnyPropertyFlags(CPF_Config))
292       Объявляет — void* Dest = Property->ContainerPtrToValuePtr<void>(SpeedTreeImportData);
293       Объявляет — const void* Source = Property->ContainerPtrToValuePtr<void>(CDO);
294       Вызывает Property->CopyCompleteValue(Dest, Source)
299   Вызывает DetailsView->SetObject(SpeedTreeImportData, true)
301 Возвращает FReply::Handled()
```

<a id="sym-181282"></a>

## SSpeedTreeImportOptions::OnCancel

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 305 · function

```
FReply SSpeedTreeImportOptions::OnCancel()
```

AST · строки 305–310

```
307 Записывает в bImport значение false
308 Вызывает WidgetWindow->RequestDestroyWindow()
309 Возвращает FReply::Handled()
```

<a id="sym-181283"></a>

## SSpeedTreeImportOptions::ScaleTextCommitted

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 312 · function

```
void SSpeedTreeImportOptions::ScaleTextCommitted(const FText & CommentText,ETextCommit::Type CommitInfo)
```

AST · строки 312–315

```
314 Вызывает TTypeFromString<float>::FromString(SpeedTreeImportData->TreeScale, *(CommentText.ToString()))
```

<a id="sym-181284"></a>

## FSpeedTreeImportContext::AddReferencedObjects

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 328 · function

```
void FSpeedTreeImportContext::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 328–338

```
330 Перебор — for (auto& KV : ImportedMaterials)
332   Вызывает Collector.AddReferencedObject(KV.Value)
334 Перебор — for (auto& KV : ImportedTextures)
336   Вызывает Collector.AddReferencedObject(KV.Value)
```

<a id="sym-181285"></a>

## FSpeedTreeImportContext::GetReferencerName

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 339 · function

```
FString FSpeedTreeImportContext::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FSpeedTreeImportContext". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает TEXT("FSpeedTreeImportContext")
```

<a id="sym-181286"></a>

## USpeedTreeImportFactory::USpeedTreeImportFactory

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 347 · function

```
USpeedTreeImportFactory::USpeedTreeImportFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 347–367

```
348 Инициализирует — : Super(ObjectInitializer)
350 Записывает в bCreateNew значение false
351 Записывает в bEditAfterNew значение true
352 Записывает в SupportedClass значение UStaticMesh::StaticClass()
354 Записывает в bEditorImport значение true
355 Записывает в bText значение false
357 Ветка препроцессора — #if WITH_SPEEDTREE
358   Вызывает Formats.Add(TEXT("srt;SpeedTree"))
359   Вызывает Formats.Add(TEXT("st;SpeedTree v8"))
360   Вызывает Formats.Add(TEXT("st9;SpeedTree v9"))
363 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> TemplateMaterialFinder(TEXT("/SpeedTreeImporter/SpeedTree9/SpeedTreeMaster"));
364 Записывает в TemplateMaterial значение TemplateMaterialFinder.Object
365 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> TemplateBillboardMaterialFinder(TEXT("/SpeedTreeImporter/SpeedTree9/SpeedTreeBillboardMaster"));
366 Записывает в TemplateBillboardMaterial значение TemplateBillboardMaterialFinder.Object
```

<a id="sym-181287"></a>

## USpeedTreeImportFactory::GetDisplayName

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 369 · function

```
FText USpeedTreeImportFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SpeedTreeImportFactoryDescription", "SpeedTree". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–372

```
371 Возвращает LOCTEXT("SpeedTreeImportFactoryDescription", "SpeedTree")
```

<a id="sym-181288"></a>

## USpeedTreeImportFactory::FactoryCanImport

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 374 · function

```
bool USpeedTreeImportFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 374–450

```
376 Объявляет — bool bCanImport = false;
378 Ветка препроцессора — #if WITH_SPEEDTREE
379   Если (FPaths::GetExtension(Filename) == TEXT("srt"))
382     Объявляет — TArray<uint8> FileData;
384     Вызывает FFileHelper::LoadFileToArray(FileData, *Filename)
386     Если (FileData.Num() > 4)
388       Записывает в bCanImport значение (FileData[0] == 'S' && FileData[1] == 'R' && FileData[2] == 'T' && FileData[3] == ' ')
394   Иначе
394     Если (FPaths::GetExtension(Filename) == TEXT("st"))
397       Объявляет — TArray<uint8> FileData;
399       Вызывает FFileHelper::LoadFileToArray(FileData, *Filename)
401       Если (FileData.Num() > 12)
403         Записывает в bCanImport значение (FileData[0] == 'S' && FileData[1] == 'p' && FileData[2] == 'e' && FileData[3] == 'e' && FileData[4] == 'd' && FileData[5] == 'T' && FileData[6] == 'r' && FileData[7] == 'e' && FileData[8] == 'e' && FileData[9] == '_' && FileData[10] == '_' && FileData[11] == '_')
417     Иначе
417       Если (FPaths::GetExtension(Filename) == TEXT("st9"))
420         Объявляет — TArray<uint8> FileData;
422         Вызывает FFileHelper::LoadFileToArray(FileData, *Filename)
424         Если (FileData.Num() > 16)
426           Записывает в bCanImport значение (FileData[0] == 'S' && FileData[1] == 'p' && FileData[2] == 'e' && FileData[3] == 'e' && FileData[4] == 'd' && FileData[5] == 'T' && FileData[6] == 'r' && FileData[7] == 'e' && FileData[8] == 'e' && FileData[9] == '9' && FileData[10] == '_' && FileData[11] == '_' && FileData[12] == '_' && FileData[13] == '_' && FileData[14] == '_' && FileData[15] == '_')
445   Ветка препроцессора — #else // WITH_SPEEDTREE
446     Записывает в bCanImport значение Super::FactoryCanImport(Filename)
449 Возвращает bCanImport
```

<a id="sym-181289"></a>

## USpeedTreeImportFactory::DoesSupportClass

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 454 · function

```
bool USpeedTreeImportFactory::DoesSupportClass(UClass * Class)
```

AST · строки 454–457

```
456 Возвращает (Class == UStaticMesh::StaticClass())
```

<a id="sym-181290"></a>

## USpeedTreeImportFactory::ResolveSupportedClass

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 459 · function

```
UClass * USpeedTreeImportFactory::ResolveSupportedClass()
```

Возвращает результат UStaticMesh::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–462

```
461 Возвращает UStaticMesh::StaticClass()
```

<a id="sym-181291"></a>

## CreateSpeedTreeMaterialTexture

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 464 · function

```
UTexture * CreateSpeedTreeMaterialTexture(UObject * Parent,const FString & Filename,bool bNormalMap,bool bMasks,TSet<UPackage * > & LoadedPackages,FSpeedTreeImportContext & ImportContext)
```

AST · строки 464–559

```
466 Если (Filename.IsEmpty( ))
468   Возвращает nullptr
471 Если (auto* Texture = ImportContext.ImportedTextures.Find(Filename))
474   Возвращает *Texture
478 Объявляет — FString Extension = FPaths::GetExtension(Filename).ToLower();
479 Объявляет — FString TextureName = ObjectTools::SanitizeObjectName(Filename) + TEXT("_Tex");
480 Объявляет — FString BasePackageName = FPackageName::GetLongPackagePath(Parent->GetOutermost()->GetName()) / TextureName;
481 Записывает в BasePackageName значение UPackageTools::SanitizePackageName(BasePackageName)
483 Объявляет — UTexture* ExistingTexture = nullptr;
484 Объявляет — UPackage* Package = nullptr;
486 Объявляет — FString ObjectPath = BasePackageName + TEXT(".") + TextureName;
487 Записывает в ExistingTexture значение LoadObject<UTexture>(nullptr, *ObjectPath, nullptr, LOAD_Quiet | LOAD_NoWarn)
490 Если (ExistingTexture)
492   Записывает в Package значение ExistingTexture->GetOutermost()
494 Иначе
496   Объявляет — const FString Suffix(TEXT(""));
498   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
499   Объявляет — FString FinalPackageName;
500   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(BasePackageName, Suffix, FinalPackageName, TextureName)
502   Записывает в Package значение CreatePackage(*FinalPackageName)
506 Объявляет — FString FilenamePath = FPaths::GetPath(UFactory::GetCurrentFilename()) + "/" + Filename;
507 Объявляет — TArray<uint8> TextureData;
508 Если (!(FFileHelper::LoadFileToArray(TextureData, *FilenamePath) && TextureData.Num() > 0))
510   Вызывает UE_LOGF(LogSpeedTreeImport, Warning, "Unable to find Texture file %ls", *FilenamePath)
511   Возвращает nullptr
514 Объявляет — auto TextureFact = NewObject<UTextureFactory>();
515 Вызывает TextureFact->AddToRoot()
516 Вызывает TextureFact->SuppressImportOverwriteDialog()
518 Если (bNormalMap)
520   Записывает в TextureFact->LODGroup значение TEXTUREGROUP_WorldNormalMap
521   Записывает в TextureFact->CompressionSettings значение TC_Normalmap
524 Если (bMasks)
526   Записывает в TextureFact->CompressionSettings значение TC_Masks
529 Объявляет — const uint8* PtrTexture = TextureData.GetData();
530 Объявляет — UTexture* Texture = (UTexture*)TextureFact->FactoryCreateBinary(UTexture2D::StaticClass(), Package, *TextureName, RF_Standalone|RF_Public, NULL, *Extension, PtrTexture, PtrTexture + TextureData.Num(), GWarn);
531 Если (Texture != nullptr)
533   Если (bMasks)
535     Если (Texture->SRGB != false || Texture->CompressionSettings != TC_Masks)
537       Вызывает Texture->PreEditChange(nullptr)
538       Записывает в Texture->SRGB значение false
539       Записывает в Texture->CompressionSettings значение TC_Masks
540       Вызывает Texture->PostEditChange()
543   Вызывает Texture->AssetImportData->Update(FilenamePath)
546   Вызывает FAssetRegistryModule::AssetCreated(Texture)
549   Вызывает Package->SetDirtyFlag(true)
550   Вызывает LoadedPackages.Add(Package)
553 Вызывает Texture->RemoveFromRoot()
556 Вызывает ImportContext.ImportedTextures.Add(Filename, Texture)
558 Возвращает Texture
```

<a id="sym-181292"></a>

## LayoutMaterial

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 561 · function

```
void LayoutMaterial(UMaterialInterface * MaterialInterface,bool bOffsetOddColumns=false)
```

AST · строки 561–666

```
563 Объявляет — UMaterial* Material = MaterialInterface->GetMaterial();
564 Записывает в Material->EditorX значение 0
565 Записывает в Material->EditorY значение 0
567 Объявляет — const int32 Height = 200;
568 Объявляет — const int32 Width = 300;
571 Объявляет — bool bContinue = true;
572 Цикл с условием — while (bContinue)
574   Записывает в bContinue значение false
576   Перебор — for (UMaterialExpression* Expression : Material->GetExpressions())
578     Записывает в Expression->MaterialExpressionEditorX значение FMath::Min(Expression->MaterialExpressionEditorX, -Width)
580     Цикл — for (FExpressionInputIterator It{ Expression }; It; ++It)
582       Если (UMaterialExpression* InputExpression = It->Expression)
584         Если (InputExpression->MaterialExpressionEditorX > Expression->MaterialExpressionEditorX - Width)
586           Записывает в InputExpression->MaterialExpressionEditorX значение Expression->MaterialExpressionEditorX - Width
587           Записывает в bContinue значение true
595 Записывает в bContinue значение true
596 Объявляет — int32 Column = 1;
597 Цикл с условием — while (bContinue)
599   Объявляет — TArray<UMaterialExpression*> ColumnExpressions;
600   Перебор — for (UMaterialExpression* Expression : Material->GetExpressions())
602     Если (Expression->MaterialExpressionEditorX == -Width * Column)
604       Записывает в Expression->MaterialExpressionEditorY значение 0
605       Объявляет — int32 NumOutputs = 0;
608       Цикл — for (int32 MaterialPropertyIndex = 0; MaterialPropertyIndex < MP_MAX; ++MaterialPropertyIndex)
610         Объявляет — FExpressionInput* FirstLevelExpression = Material->GetExpressionInputForProperty(EMaterialProperty(MaterialPropertyIndex));
611         Если (FirstLevelExpression != NULL && FirstLevelExpression->Expression == Expression)
613           Обновляет Expression->MaterialExpressionEditorY операцией += с MaterialPropertyIndex * 25 * 100
614           Обновляет NumOutputs операцией += с 100
615           Выходит из ближайшего цикла или switch — break;
620       Перебор — for (UMaterialExpression* OtherExpression : Material->GetExpressions())
622         Цикл — for (FExpressionInputIterator It{ OtherExpression }; It; ++It)
624           Если (It->Expression == Expression)
626             Обновляет Expression->MaterialExpressionEditorY операцией += с OtherExpression->MaterialExpressionEditorY
627             Операция — ++NumOutputs
632       Если (NumOutputs == 0)
634         Записывает в Expression->MaterialExpressionEditorY значение 10000
636       Иначе
638         Обновляет Expression->MaterialExpressionEditorY операцией /= с NumOutputs
641       Вызывает ColumnExpressions.Add(Expression)
645   Операция — struct FMaterialExpressionSorter { bool operator()(const UMaterialExpression& A, const UMaterialExpression& B) const { return (A.MaterialExpressionEditorY < B.MaterialExpressionEditorY); } }
652   Вызывает ColumnExpressions.Sort(FMaterialExpressionSorter())
654   Объявляет — int32 CurrentHeight = (bOffsetOddColumns && (Column % 2)) ? (Height / 3) : 0;
655   Цикл — for (int32 ExpressionIndex = 0; ExpressionIndex < ColumnExpressions.Num(); ++ExpressionIndex)
657     Объявляет — UMaterialExpression* Expression = ColumnExpressions[ExpressionIndex];
659     Записывает в Expression->MaterialExpressionEditorY значение CurrentHeight
660     Обновляет CurrentHeight операцией += с Height
663   Операция — ++Column
664   Записывает в bContinue значение (ColumnExpressions.Num() > 0)
```

<a id="sym-181293"></a>

## LayoutMaterial::FMaterialExpressionSorter::operator ()

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 647 · function

```
bool LayoutMaterial::FMaterialExpressionSorter::operator ()(const UMaterialExpression & A,const UMaterialExpression & B) const
```

AST · строки 647–650

```
649 Возвращает (A.MaterialExpressionEditorY < B.MaterialExpressionEditorY)
```

<a id="sym-181294"></a>

## CreateSpeedTreeMaterial7

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 668 · function

```
UMaterialInterface * CreateSpeedTreeMaterial7(UObject * Parent,FString MaterialFullName,const SpeedTree::SRenderState * RenderState,USpeedTreeImportData * SpeedTreeImportData,ESpeedTreeWindType WindType,int32 NumBillboards,TSet<UPackage * > & LoadedPackages,FSpeedTreeImportContext & ImportContext)
```

AST · строки 668–997

```
671 Если (!SpeedTreeImportData->MakeMaterialsCheck || !ensure(Parent))
673   Возвращает UMaterial::GetDefaultMaterial(MD_Surface)
676 Если (auto* Material = ImportContext.ImportedMaterials.Find(MaterialFullName))
679   Возвращает *Material
683 Объявляет — FString FixedMaterialName = MaterialFullName + TEXT("_Mat");
684 Объявляет — FString NewPackageName = FPackageName::GetLongPackagePath(Parent->GetOutermost()->GetName()) + TEXT("/") + FixedMaterialName;
685 Объявляет — UPackage* Package = UPackageTools::FindOrCreatePackageForAssetType(FName(*NewPackageName), UMaterial::StaticClass());
686 Вызывает check(Package)
687 Записывает в NewPackageName значение Package->GetFullName()
688 Записывает в FixedMaterialName значение FPaths::GetBaseFilename(NewPackageName, true)
691 Объявляет — UMaterialInterface* UnrealMaterialInterface = FindObject<UMaterialInterface>(Package, *FixedMaterialName);
692 Если (UnrealMaterialInterface != NULL)
695   Вызывает ImportContext.ImportedMaterials.Add(MaterialFullName, UnrealMaterialInterface)
698   Объявляет — UTexture* DiffuseTexture = CreateSpeedTreeMaterialTexture(Parent, ANSI_TO_TCHAR(RenderState->m_apTextures[SpeedTree::TL_DIFFUSE]), false, false, LoadedPackages, ImportContext);
699   Если (DiffuseTexture)
701     Если (RenderState->m_bBranchesPresent && SpeedTreeImportData->IncludeDetailMapCheck)
703       Объявляет — UTexture* DetailTexture = CreateSpeedTreeMaterialTexture(Parent, ANSI_TO_TCHAR(RenderState->m_apTextures[SpeedTree::TL_DETAIL_DIFFUSE]), false, false, LoadedPackages, ImportContext);
706   Если (SpeedTreeImportData->IncludeSpecularMapCheck)
708     Объявляет — UTexture* SpecularTexture = CreateSpeedTreeMaterialTexture(Parent, ANSI_TO_TCHAR(RenderState->m_apTextures[SpeedTree::TL_SPECULAR_MASK]), false, false, LoadedPackages, ImportContext);
710   Если (SpeedTreeImportData->IncludeNormalMapCheck)
712     Объявляет — UTexture* NormalTexture = CreateSpeedTreeMaterialTexture(Parent, ANSI_TO_TCHAR(RenderState->m_apTextures[SpeedTree::TL_NORMAL]), true, false, LoadedPackages, ImportContext);
715   Возвращает UnrealMaterialInterface
719 Объявляет — auto MaterialFactory = NewObject<UMaterialFactoryNew>();
720 Объявляет — UMaterial* UnrealMaterial = (UMaterial*)MaterialFactory->FactoryCreateNew(UMaterial::StaticClass(), Package, *FixedMaterialName, RF_Standalone|RF_Public, NULL, GWarn);
721 Вызывает FAssetRegistryModule::AssetCreated(UnrealMaterial)
722 Вызывает Package->SetDirtyFlag(true)
725 Вызывает ImportContext.ImportedMaterials.Add(MaterialFullName, UnrealMaterialInterface)
727 Объявляет — UMaterialEditorOnlyData* UnrealMaterialEditorOnly = UnrealMaterial->GetEditorOnlyData();
729 Если (!RenderState->m_bDiffuseAlphaMaskIsOpaque && !RenderState->m_bBranchesPresent && !RenderState->m_bRigidMeshesPresent)
731   Записывает в UnrealMaterial->BlendMode значение BLEND_Masked
732   Вызывает UnrealMaterial->SetCastShadowAsMasked(true)
733   Записывает в UnrealMaterial->TwoSided значение !(RenderState->m_bHorzBillboard || RenderState->m_bVertBillboard)
736 Объявляет — UMaterialExpressionClamp* BranchSeamAmount = NULL;
737 Если (SpeedTreeImportData->IncludeBranchSeamSmoothing && RenderState->m_bBranchesPresent && RenderState->m_eBranchSeamSmoothing != SpeedTree::EFFECT_OFF)
739   Объявляет — UMaterialExpressionTextureCoordinate* SeamTexcoordExpression = NewObject<UMaterialExpressionTextureCoordinate>(UnrealMaterial);
740   Записывает в SeamTexcoordExpression->CoordinateIndex значение 4
741   Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(SeamTexcoordExpression)
743   Объявляет — UMaterialExpressionComponentMask* ComponentMaskExpression = NewObject<UMaterialExpressionComponentMask>(UnrealMaterial);
744   Записывает в ComponentMaskExpression->R значение 0
745   Записывает в ComponentMaskExpression->G значение 1
746   Записывает в ComponentMaskExpression->B значение 0
747   Записывает в ComponentMaskExpression->A значение 0
748   Записывает в ComponentMaskExpression->Input.Expression значение SeamTexcoordExpression
749   Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(ComponentMaskExpression)
751   Объявляет — UMaterialExpressionPower* PowerExpression = NewObject<UMaterialExpressionPower>(UnrealMaterial);
752   Записывает в PowerExpression->Base.Expression значение ComponentMaskExpression
753   Записывает в PowerExpression->ConstExponent значение RenderState->m_fBranchSeamWeight
754   Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(PowerExpression)
756   Записывает в BranchSeamAmount значение NewObject<UMaterialExpressionClamp>(UnrealMaterial)
757   Записывает в BranchSeamAmount->Input.Expression значение PowerExpression
758   Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(BranchSeamAmount)
762 Объявляет — UTexture* DiffuseTexture = CreateSpeedTreeMaterialTexture(Parent, ANSI_TO_TCHAR(RenderState->m_apTextures[SpeedTree::TL_DIFFUSE]), false, false, LoadedPackages, ImportContext);
763 Если (DiffuseTexture)
766   Объявляет — UMaterialExpressionTextureSample* TextureExpression = NewObject<UMaterialExpressionTextureSample>(UnrealMaterial);
767   Записывает в TextureExpression->Texture значение DiffuseTexture
768   Записывает в TextureExpression->SamplerType значение SAMPLERTYPE_Color
769   Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(TextureExpression)
772   Записывает в UnrealMaterialEditorOnly->BaseColor.Expression значение TextureExpression
773   Записывает в UnrealMaterialEditorOnly->OpacityMask.Expression значение TextureExpression
774   Записывает в UnrealMaterialEditorOnly->OpacityMask.Mask значение UnrealMaterialEditorOnly->OpacityMask.Expression->GetOutputs()[0].Mask
775   Записывает в UnrealMaterialEditorOnly->OpacityMask.MaskR значение 0
776   Записывает в UnrealMaterialEditorOnly->OpacityMask.MaskG значение 0
777   Записывает в UnrealMaterialEditorOnly->OpacityMask.MaskB значение 0
778   Записывает в UnrealMaterialEditorOnly->OpacityMask.MaskA значение 1
780   Если (BranchSeamAmount != NULL)
783     Объявляет — UMaterialExpressionTextureCoordinate* SeamTexcoordExpression = NewObject<UMaterialExpressionTextureCoordinate>(UnrealMaterial);
784     Записывает в SeamTexcoordExpression->CoordinateIndex значение 6
785     Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(SeamTexcoordExpression)
787     Объявляет — UMaterialExpressionTextureSample* SeamTextureExpression = NewObject<UMaterialExpressionTextureSample>(UnrealMaterial);
788     Записывает в SeamTextureExpression->Texture значение DiffuseTexture
789     Записывает в SeamTextureExpression->SamplerType значение SAMPLERTYPE_Color
790     Записывает в SeamTextureExpression->Coordinates.Expression значение SeamTexcoordExpression
791     Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(SeamTextureExpression)
793     Объявляет — UMaterialExpressionLinearInterpolate* InterpolateExpression = NewObject<UMaterialExpressionLinearInterpolate>(UnrealMaterial);
794     Записывает в InterpolateExpression->A.Expression значение SeamTextureExpression
795     Записывает в InterpolateExpression->B.Expression значение TextureExpression
796     Записывает в InterpolateExpression->Alpha.Expression значение BranchSeamAmount
797     Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(InterpolateExpression)
799     Записывает в UnrealMaterialEditorOnly->BaseColor.Expression значение InterpolateExpression
802   Если (RenderState->m_bBranchesPresent && SpeedTreeImportData->IncludeDetailMapCheck)
804     Объявляет — UTexture* DetailTexture = CreateSpeedTreeMaterialTexture(Parent, ANSI_TO_TCHAR(RenderState->m_apTextures[SpeedTree::TL_DETAIL_DIFFUSE]), false, false, LoadedPackages, ImportContext);
805     Если (DetailTexture)
808       Объявляет — UMaterialExpressionTextureCoordinate* DetailTexcoordExpression = NewObject<UMaterialExpressionTextureCoordinate>(UnrealMaterial);
809       Записывает в DetailTexcoordExpression->CoordinateIndex значение 5
810       Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(DetailTexcoordExpression)
813       Объявляет — UMaterialExpressionTextureSample* DetailTextureExpression = NewObject<UMaterialExpressionTextureSample>(UnrealMaterial);
814       Записывает в DetailTextureExpression->Texture значение DetailTexture
815       Записывает в DetailTextureExpression->SamplerType значение SAMPLERTYPE_Color
816       Записывает в DetailTextureExpression->Coordinates.Expression значение DetailTexcoordExpression
817       Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(DetailTextureExpression)
820       Объявляет — UMaterialExpressionLinearInterpolate* InterpolateExpression = NewObject<UMaterialExpressionLinearInterpolate>(UnrealMaterial);
821       Записывает в InterpolateExpression->A.Expression значение UnrealMaterialEditorOnly->BaseColor.Expression
822       Записывает в InterpolateExpression->B.Expression значение DetailTextureExpression
823       Записывает в InterpolateExpression->Alpha.Expression значение DetailTextureExpression
824       Записывает в InterpolateExpression->Alpha.Mask значение DetailTextureExpression->GetOutputs()[0].Mask
825       Записывает в InterpolateExpression->Alpha.MaskR значение 0
826       Записывает в InterpolateExpression->Alpha.MaskG значение 0
827       Записывает в InterpolateExpression->Alpha.MaskB значение 0
828       Записывает в InterpolateExpression->Alpha.MaskA значение 1
829       Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(InterpolateExpression)
832       Записывает в UnrealMaterialEditorOnly->BaseColor.Expression значение InterpolateExpression
837 Объявляет — bool bMadeSpecular = false;
838 Если (SpeedTreeImportData->IncludeSpecularMapCheck)
840   Объявляет — UTexture* SpecularTexture = CreateSpeedTreeMaterialTexture(Parent, ANSI_TO_TCHAR(RenderState->m_apTextures[SpeedTree::TL_SPECULAR_MASK]), false, false, LoadedPackages, ImportContext);
841   Если (SpecularTexture)
844     Объявляет — UMaterialExpressionTextureSample* TextureExpression = NewObject<UMaterialExpressionTextureSample>(UnrealMaterial);
845     Записывает в TextureExpression->Texture значение SpecularTexture
846     Записывает в TextureExpression->SamplerType значение SAMPLERTYPE_Color
848     Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(TextureExpression)
849     Записывает в UnrealMaterialEditorOnly->Specular.Expression значение TextureExpression
850     Записывает в bMadeSpecular значение true
854 Если (!bMadeSpecular)
856   Объявляет — UMaterialExpressionConstant* ZeroExpression = NewObject<UMaterialExpressionConstant>(UnrealMaterial);
857   Записывает в ZeroExpression->R значение 0.0f
858   Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(ZeroExpression)
859   Записывает в UnrealMaterialEditorOnly->Specular.Expression значение ZeroExpression
862 Если (SpeedTreeImportData->IncludeNormalMapCheck)
864   Объявляет — UTexture* NormalTexture = CreateSpeedTreeMaterialTexture(Parent, ANSI_TO_TCHAR(RenderState->m_apTextures[SpeedTree::TL_NORMAL]), true, false, LoadedPackages, ImportContext);
865   Если (NormalTexture)
868     Объявляет — UMaterialExpressionTextureSample* TextureExpression = NewObject<UMaterialExpressionTextureSample>(UnrealMaterial);
869     Записывает в TextureExpression->Texture значение NormalTexture
870     Записывает в TextureExpression->SamplerType значение SAMPLERTYPE_Normal
872     Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(TextureExpression)
873     Записывает в UnrealMaterialEditorOnly->Normal.Expression значение TextureExpression
875     Если (BranchSeamAmount != NULL)
878       Объявляет — UMaterialExpressionTextureCoordinate* SeamTexcoordExpression = NewObject<UMaterialExpressionTextureCoordinate>(UnrealMaterial);
879       Записывает в SeamTexcoordExpression->CoordinateIndex значение 6
880       Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(SeamTexcoordExpression)
882       Объявляет — UMaterialExpressionTextureSample* SeamTextureExpression = NewObject<UMaterialExpressionTextureSample>(UnrealMaterial);
883       Записывает в SeamTextureExpression->Texture значение NormalTexture
884       Записывает в SeamTextureExpression->SamplerType значение SAMPLERTYPE_Normal
885       Записывает в SeamTextureExpression->Coordinates.Expression значение SeamTexcoordExpression
886       Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(SeamTextureExpression)
888       Объявляет — UMaterialExpressionLinearInterpolate* InterpolateExpression = NewObject<UMaterialExpressionLinearInterpolate>(UnrealMaterial);
889       Записывает в InterpolateExpression->A.Expression значение SeamTextureExpression
890       Записывает в InterpolateExpression->B.Expression значение TextureExpression
891       Записывает в InterpolateExpression->Alpha.Expression значение BranchSeamAmount
892       Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(InterpolateExpression)
894       Записывает в UnrealMaterialEditorOnly->Normal.Expression значение InterpolateExpression
899 Если (SpeedTreeImportData->IncludeVertexProcessingCheck && !RenderState->m_bRigidMeshesPresent)
901   Объявляет — UMaterialExpressionSpeedTree* SpeedTreeExpression = NewObject<UMaterialExpressionSpeedTree>(UnrealMaterial);
903   Записывает в SpeedTreeExpression->LODType значение (SpeedTreeImportData->IncludeSmoothLODCheck ? STLOD_Smooth : STLOD_Pop)
904   Записывает в SpeedTreeExpression->WindType значение WindType
906   Объявляет — float BillboardThreshold = FMath::Clamp((float)(NumBillboards - 8) / 16.0f, 0.0f, 1.0f);
907   Записывает в SpeedTreeExpression->BillboardThreshold значение 0.9f - BillboardThreshold * 0.8f
909   Если (RenderState->m_bBranchesPresent)
910     Записывает в SpeedTreeExpression->GeometryType значение STG_Branch
911   Иначе
911     Если (RenderState->m_bFrondsPresent)
912       Записывает в SpeedTreeExpression->GeometryType значение STG_Frond
913     Иначе
913       Если (RenderState->m_bHorzBillboard || RenderState->m_bVertBillboard)
914         Записывает в SpeedTreeExpression->GeometryType значение STG_Billboard
915       Иначе
915         Если (RenderState->m_bLeavesPresent)
916           Записывает в SpeedTreeExpression->GeometryType значение STG_Leaf
917         Иначе
918           Записывает в SpeedTreeExpression->GeometryType значение STG_FacingLeaf
920   Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(SpeedTreeExpression)
921   Записывает в UnrealMaterialEditorOnly->WorldPositionOffset.Expression значение SpeedTreeExpression
924 Если (SpeedTreeImportData->IncludeSpeedTreeAO && !(RenderState->m_bVertBillboard || RenderState->m_bHorzBillboard))
927   Объявляет — UMaterialExpressionVertexColor* VertexColor = NewObject<UMaterialExpressionVertexColor>(UnrealMaterial);
928   Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(VertexColor)
929   Записывает в UnrealMaterialEditorOnly->AmbientOcclusion.Expression значение VertexColor
930   Записывает в UnrealMaterialEditorOnly->AmbientOcclusion.Mask значение VertexColor->GetOutputs()[0].Mask
931   Записывает в UnrealMaterialEditorOnly->AmbientOcclusion.MaskR значение 1
932   Записывает в UnrealMaterialEditorOnly->AmbientOcclusion.MaskG значение 0
933   Записывает в UnrealMaterialEditorOnly->AmbientOcclusion.MaskB значение 0
934   Записывает в UnrealMaterialEditorOnly->AmbientOcclusion.MaskA значение 0
938 Если (UnrealMaterial->TwoSided)
940   Объявляет — UMaterialExpressionTwoSidedSign* TwoSidedSign = NewObject<UMaterialExpressionTwoSidedSign>(UnrealMaterial);
941   Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(TwoSidedSign)
943   Объявляет — auto Multiply = NewObject<UMaterialExpressionMultiply>(UnrealMaterial);
944   Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(Multiply)
945   Записывает в Multiply->A.Expression значение TwoSidedSign
947   Если (UnrealMaterialEditorOnly->Normal.Expression == NULL)
949     Объявляет — auto VertexNormalExpression = NewObject<UMaterialExpressionConstant3Vector>(UnrealMaterial);
950     Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(VertexNormalExpression)
951     Записывает в VertexNormalExpression->Constant значение FLinearColor(0.0f, 0.0f, 1.0f)
953     Записывает в Multiply->B.Expression значение VertexNormalExpression
955   Иначе
957     Записывает в Multiply->B.Expression значение UnrealMaterialEditorOnly->Normal.Expression
960   Записывает в UnrealMaterialEditorOnly->Normal.Expression значение Multiply
963 Если (SpeedTreeImportData->IncludeColorAdjustment && UnrealMaterialEditorOnly->BaseColor.Expression != NULL && (RenderState->m_bLeavesPresent || RenderState->m_bFacingLeavesPresent || RenderState->m_bVertBillboard || RenderState->m_bHorzBillboard))
966   Объявляет — UMaterialFunction* ColorVariationFunction = LoadObject<UMaterialFunction>(NULL, TEXT("/Engine/Functions/Engine_MaterialFunctions01/SpeedTree/SpeedTreeColorVariation.SpeedTreeColorVariation"), NULL, LOAD_None, NULL);
967   Если (ColorVariationFunction)
969     Объявляет — UMaterialExpressionMaterialFunctionCall* ColorVariation = NewObject<UMaterialExpressionMaterialFunctionCall>(UnrealMaterial);
970     Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(ColorVariation)
972     Записывает в ColorVariation->MaterialFunction значение ColorVariationFunction
973     Вызывает ColorVariation->UpdateFromFunctionResource( )
975     Записывает в ColorVariation->GetInput(0)->Expression значение UnrealMaterialEditorOnly->BaseColor.Expression
976     Записывает в ColorVariation->GetInput(0)->Mask значение UnrealMaterialEditorOnly->BaseColor.Expression->GetOutputs()[0].Mask
977     Записывает в ColorVariation->GetInput(0)->MaskR значение 1
978     Записывает в ColorVariation->GetInput(0)->MaskG значение 1
979     Записывает в ColorVariation->GetInput(0)->MaskB значение 1
980     Записывает в ColorVariation->GetInput(0)->MaskA значение 0
982     Записывает в UnrealMaterialEditorOnly->BaseColor.Expression значение ColorVariation
986 Вызывает LayoutMaterial(UnrealMaterial)
990 Объявляет — FGlobalComponentReregisterContext RecreateComponents;
993 Вызывает UnrealMaterial->PreEditChange(NULL)
994 Вызывает UnrealMaterial->PostEditChange()
996 Возвращает UnrealMaterial
```

<a id="sym-181295"></a>

## CreateSpeedTreeMaterial8

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 999 · function

```
UMaterialInterface * CreateSpeedTreeMaterial8(UObject * Parent,FString MaterialFullName,GameEngine8::CMaterial & SpeedTreeMaterial,USpeedTreeImportData * SpeedTreeImportData,ESpeedTreeWindType WindType,ESpeedTreeGeometryType GeomType,TSet<UPackage * > & LoadedPackages,bool bCrossfadeLOD,FSpeedTreeImportContext & ImportContext)
```

AST · строки 999–1294

```
1002 Если (!SpeedTreeImportData->MakeMaterialsCheck || !ensure(Parent))
1004   Возвращает UMaterial::GetDefaultMaterial(MD_Surface)
1007 Если (auto* Material = ImportContext.ImportedMaterials.Find(MaterialFullName))
1010   Возвращает *Material
1014 Объявляет — FString FixedMaterialName = ObjectTools::SanitizeObjectName(MaterialFullName);
1015 Объявляет — FString NewPackageName = FPackageName::GetLongPackagePath(Parent->GetOutermost()->GetName()) + TEXT("/") + FixedMaterialName;
1016 Объявляет — UPackage* Package = UPackageTools::FindOrCreatePackageForAssetType(FName(*NewPackageName), UMaterial::StaticClass());
1017 Вызывает check(Package)
1018 Записывает в NewPackageName значение Package->GetFullName()
1019 Записывает в FixedMaterialName значение FPaths::GetBaseFilename(NewPackageName, true)
1022 Объявляет — UMaterialInterface* UnrealMaterialInterface = FindObject<UMaterialInterface>(Package, *FixedMaterialName);
1023 Если (UnrealMaterialInterface != NULL)
1026   Вызывает ImportContext.ImportedMaterials.Add(MaterialFullName, UnrealMaterialInterface)
1029   Если (SpeedTreeMaterial.Maps().Count() > 0 && SpeedTreeMaterial.Maps()[0].Used() && !SpeedTreeMaterial.Maps()[0].Path().IsEmpty())
1031     Объявляет — UTexture* DiffuseTexture = CreateSpeedTreeMaterialTexture(Parent, ANSI_TO_TCHAR(SpeedTreeMaterial.Maps()[0].Path().Data()), false, false, LoadedPackages, ImportContext);
1034   Если (SpeedTreeMaterial.Maps().Count() > 1 && SpeedTreeMaterial.Maps()[1].Used() && !SpeedTreeMaterial.Maps()[1].Path().IsEmpty())
1036     Объявляет — UTexture* NormalTexture = CreateSpeedTreeMaterialTexture(Parent, ANSI_TO_TCHAR(SpeedTreeMaterial.Maps()[1].Path().Data()), false, false, LoadedPackages, ImportContext);
1039   Если (SpeedTreeImportData->IncludeSubsurface && SpeedTreeMaterial.Maps().Count() > 2 && SpeedTreeMaterial.Maps()[2].Used() && !SpeedTreeMaterial.Maps()[2].Path().IsEmpty())
1041     Объявляет — UTexture* SubsurfaceTexture = CreateSpeedTreeMaterialTexture(Parent, ANSI_TO_TCHAR(SpeedTreeMaterial.Maps()[2].Path().Data()), false, false, LoadedPackages, ImportContext);
1044   Возвращает UnrealMaterialInterface
1048 Объявляет — auto MaterialFactory = NewObject<UMaterialFactoryNew>();
1049 Объявляет — UMaterial* UnrealMaterial = (UMaterial*)MaterialFactory->FactoryCreateNew(UMaterial::StaticClass(), Package, *FixedMaterialName, RF_Standalone | RF_Public, NULL, GWarn);
1050 Вызывает FAssetRegistryModule::AssetCreated(UnrealMaterial)
1051 Вызывает Package->SetDirtyFlag(true)
1054 Вызывает ImportContext.ImportedMaterials.Add(MaterialFullName, UnrealMaterialInterface)
1056 Объявляет — UMaterialEditorOnlyData* UnrealMaterialEditorOnly = UnrealMaterial->GetEditorOnlyData();
1059 Записывает в UnrealMaterial->TwoSided значение SpeedTreeMaterial.TwoSided()
1060 Записывает в UnrealMaterial->BlendMode значение BLEND_Masked
1061 Вызывает UnrealMaterial->SetCastShadowAsMasked(true)
1062 Если (bCrossfadeLOD)
1064   Записывает в UnrealMaterial->DitheredLODTransition значение true
1068 Объявляет — UMaterialExpressionVertexColor* VertexColor = NULL;
1069 Если (GeomType != STG_Billboard)
1071   Записывает в VertexColor значение NewObject<UMaterialExpressionVertexColor>(UnrealMaterial)
1072   Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(VertexColor)
1073   Записывает в UnrealMaterialEditorOnly->AmbientOcclusion.Expression значение VertexColor
1074   Записывает в UnrealMaterialEditorOnly->AmbientOcclusion.Mask значение VertexColor->GetOutputs()[0].Mask
1075   Записывает в UnrealMaterialEditorOnly->AmbientOcclusion.MaskR значение 1
1076   Записывает в UnrealMaterialEditorOnly->AmbientOcclusion.MaskG значение 0
1077   Записывает в UnrealMaterialEditorOnly->AmbientOcclusion.MaskB значение 0
1078   Записывает в UnrealMaterialEditorOnly->AmbientOcclusion.MaskA значение 0
1082 Если (SpeedTreeMaterial.Maps().Count() > 0 && SpeedTreeMaterial.Maps()[0].Used())
1084   Если (SpeedTreeMaterial.Maps()[0].Path().IsEmpty())
1086     Объявляет — UMaterialExpressionConstant3Vector* ColorExpression = NewObject<UMaterialExpressionConstant3Vector>(UnrealMaterial);
1087     Объявляет — GameEngine8::Vec4 Color = SpeedTreeMaterial.Maps()[0].Color();
1088     Записывает в ColorExpression->Constant значение FLinearColor(FColor(Color.x * 255, Color.y * 255, Color.z * 255))
1089     Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(ColorExpression)
1090     Записывает в UnrealMaterialEditorOnly->BaseColor.Expression значение ColorExpression
1092     Если (VertexColor != NULL)
1094       Записывает в UnrealMaterialEditorOnly->OpacityMask.Expression значение VertexColor
1095       Записывает в UnrealMaterialEditorOnly->OpacityMask.Mask значение VertexColor->GetOutputs()[0].Mask
1096       Записывает в UnrealMaterialEditorOnly->OpacityMask.MaskR значение 0
1097       Записывает в UnrealMaterialEditorOnly->OpacityMask.MaskG значение 0
1098       Записывает в UnrealMaterialEditorOnly->OpacityMask.MaskB значение 0
1099       Записывает в UnrealMaterialEditorOnly->OpacityMask.MaskA значение 1
1102   Иначе
1104     Объявляет — UTexture* DiffuseTexture = CreateSpeedTreeMaterialTexture(Parent, ANSI_TO_TCHAR(SpeedTreeMaterial.Maps()[0].Path().Data()), false, false, LoadedPackages, ImportContext);
1105     Если (DiffuseTexture)
1108       Если (!FMath::IsNearlyEqual(DiffuseTexture->AdjustMinAlpha, 0.1f))
1110         Вызывает DiffuseTexture->PreEditChange(nullptr)
1111         Записывает в DiffuseTexture->AdjustMinAlpha значение 0.1f
1112         Вызывает DiffuseTexture->PostEditChange()
1116       Объявляет — UMaterialExpressionTextureSample* TextureExpression = NewObject<UMaterialExpressionTextureSample>(UnrealMaterial);
1117       Записывает в TextureExpression->Texture значение DiffuseTexture
1118       Записывает в TextureExpression->SamplerType значение SAMPLERTYPE_Color
1119       Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(TextureExpression)
1120       Записывает в UnrealMaterialEditorOnly->BaseColor.Expression значение TextureExpression
1122       Если (VertexColor == NULL)
1124         Объявляет — UMaterialFunction* BillboardCrossfadeFunction = LoadObject<UMaterialFunction>(NULL, TEXT("/Engine/Functions/Engine_MaterialFunctions01/SpeedTree/SpeedTreeCrossfadeBillboard.SpeedTreeCrossfadeBillboard"), NULL, LOAD_None, NULL);
1125         Если (BillboardCrossfadeFunction)
1127           Объявляет — UMaterialExpressionMaterialFunctionCall* BillboardCrossfade = NewObject<UMaterialExpressionMaterialFunctionCall>(UnrealMaterial);
1128           Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(BillboardCrossfade)
1129           Записывает в BillboardCrossfade->MaterialFunction значение BillboardCrossfadeFunction
1130           Вызывает BillboardCrossfade->UpdateFromFunctionResource()
1132           Записывает в BillboardCrossfade->GetInput(0)->Expression значение TextureExpression
1133           Записывает в BillboardCrossfade->GetInput(0)->Mask значение TextureExpression->GetOutputs()[0].Mask
1134           Записывает в BillboardCrossfade->GetInput(0)->MaskR значение 0
1135           Записывает в BillboardCrossfade->GetInput(0)->MaskG значение 0
1136           Записывает в BillboardCrossfade->GetInput(0)->MaskB значение 0
1137           Записывает в BillboardCrossfade->GetInput(0)->MaskA значение 1
1138           Записывает в UnrealMaterialEditorOnly->OpacityMask.Expression значение BillboardCrossfade
1139           Записывает в UnrealMaterialEditorOnly->OpacityMask.OutputIndex значение 0.
1141           Записывает в UnrealMaterial->NumCustomizedUVs значение 3
1142           Записывает в UnrealMaterialEditorOnly->CustomizedUVs[2].Expression значение BillboardCrossfade
1143           Записывает в UnrealMaterialEditorOnly->CustomizedUVs[2].OutputIndex значение 1
1146       Иначе
1149         Объявляет — auto Multiply = NewObject<UMaterialExpressionMultiply>(UnrealMaterial);
1150         Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(Multiply)
1151         Записывает в Multiply->B.Expression значение VertexColor
1152         Записывает в Multiply->B.Mask значение VertexColor->GetOutputs()[0].Mask
1153         Записывает в Multiply->B.MaskR значение 0
1154         Записывает в Multiply->B.MaskG значение 0
1155         Записывает в Multiply->B.MaskB значение 0
1156         Записывает в Multiply->B.MaskA значение 1
1157         Записывает в Multiply->A.Expression значение TextureExpression
1158         Записывает в Multiply->A.Mask значение TextureExpression->GetOutputs()[0].Mask
1159         Записывает в Multiply->A.MaskR значение 0
1160         Записывает в Multiply->A.MaskG значение 0
1161         Записывает в Multiply->A.MaskB значение 0
1162         Записывает в Multiply->A.MaskA значение 1
1163         Записывает в UnrealMaterialEditorOnly->OpacityMask.Expression значение Multiply
1170 Если (SpeedTreeMaterial.Maps().Count() > 1 && SpeedTreeMaterial.Maps()[1].Used())
1172   Если (SpeedTreeMaterial.Maps()[1].Path().IsEmpty())
1174     Объявляет — UMaterialExpressionConstant* RoughExpression = NewObject<UMaterialExpressionConstant>(UnrealMaterial);
1175     Записывает в RoughExpression->R значение SpeedTreeMaterial.Maps()[1].Color().w
1176     Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(RoughExpression)
1177     Записывает в UnrealMaterialEditorOnly->Roughness.Expression значение RoughExpression
1179   Иначе
1183     Объявляет — UTexture* NormalTexture = CreateSpeedTreeMaterialTexture(Parent, ANSI_TO_TCHAR(SpeedTreeMaterial.Maps()[1].Path().Data()), false, false, LoadedPackages, ImportContext);
1184     Если (NormalTexture)
1186       Если (NormalTexture->SRGB != false)
1188         Вызывает NormalTexture->PreEditChange(nullptr)
1189         Записывает в NormalTexture->SRGB значение false
1190         Вызывает NormalTexture->PostEditChange()
1194       Объявляет — UMaterialExpressionTextureSample* TextureExpression = NewObject<UMaterialExpressionTextureSample>(UnrealMaterial);
1195       Записывает в TextureExpression->Texture значение NormalTexture
1196       Записывает в TextureExpression->SamplerType значение SAMPLERTYPE_LinearColor
1197       Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(TextureExpression)
1199       Объявляет — UMaterialExpressionConstantBiasScale* BiasScale = NewObject<UMaterialExpressionConstantBiasScale>(UnrealMaterial);
1200       Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(BiasScale)
1201       Записывает в BiasScale->Bias значение -0.5f
1202       Записывает в BiasScale->Scale значение 2.0f
1203       Записывает в BiasScale->Input.Expression значение TextureExpression
1205       Если (GeomType == STG_Billboard)
1207         Объявляет — UMaterialFunction* BillboardNormalFunction = LoadObject<UMaterialFunction>(NULL, TEXT("/Engine/Functions/Engine_MaterialFunctions01/SpeedTree/SpeedTreeBillboardNormals.SpeedTreeBillboardNormals"), NULL, LOAD_None, NULL);
1208         Если (BillboardNormalFunction)
1210           Объявляет — UMaterialExpressionMaterialFunctionCall* BillboardNormals = NewObject<UMaterialExpressionMaterialFunctionCall>(UnrealMaterial);
1211           Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(BillboardNormals)
1212           Записывает в BillboardNormals->MaterialFunction значение BillboardNormalFunction
1213           Вызывает BillboardNormals->UpdateFromFunctionResource()
1215           Записывает в BillboardNormals->GetInput(0)->Expression значение BiasScale
1216           Записывает в BillboardNormals->GetInput(0)->Mask значение BiasScale->GetOutputs()[0].Mask
1217           Записывает в BillboardNormals->GetInput(0)->MaskR значение 1
1218           Записывает в BillboardNormals->GetInput(0)->MaskG значение 1
1219           Записывает в BillboardNormals->GetInput(0)->MaskB значение 1
1220           Записывает в BillboardNormals->GetInput(0)->MaskA значение 0
1222           Записывает в UnrealMaterialEditorOnly->Normal.Expression значение BillboardNormals
1223           Записывает в UnrealMaterial->bTangentSpaceNormal значение false
1227       Если (UnrealMaterialEditorOnly->Normal.Expression == NULL)
1229         Записывает в UnrealMaterialEditorOnly->Normal.Expression значение BiasScale
1233       Записывает в UnrealMaterialEditorOnly->Roughness.Expression значение TextureExpression
1234       Записывает в UnrealMaterialEditorOnly->Roughness.Mask значение TextureExpression->GetOutputs()[0].Mask
1235       Записывает в UnrealMaterialEditorOnly->Roughness.MaskR значение 0
1236       Записывает в UnrealMaterialEditorOnly->Roughness.MaskG значение 0
1237       Записывает в UnrealMaterialEditorOnly->Roughness.MaskB значение 0
1238       Записывает в UnrealMaterialEditorOnly->Roughness.MaskA значение 1
1244 Если (SpeedTreeImportData->IncludeSubsurface && SpeedTreeMaterial.Maps().Count() > 2 && SpeedTreeMaterial.Maps()[2].Used())
1246   Если (SpeedTreeMaterial.Maps()[2].Path().IsEmpty())
1248     Объявляет — UMaterialExpressionConstant3Vector* ColorExpression = NewObject<UMaterialExpressionConstant3Vector>(UnrealMaterial);
1249     Объявляет — GameEngine8::Vec4 Color = SpeedTreeMaterial.Maps()[2].Color();
1250     Записывает в ColorExpression->Constant значение FLinearColor(FColor(Color.x * 255, Color.y * 255, Color.z * 255))
1251     Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(ColorExpression)
1252     Записывает в UnrealMaterialEditorOnly->SubsurfaceColor.Expression значение ColorExpression
1254   Иначе
1256     Объявляет — UTexture* SubsurfaceTexture = CreateSpeedTreeMaterialTexture(Parent, ANSI_TO_TCHAR(SpeedTreeMaterial.Maps()[2].Path().Data()), false, false, LoadedPackages, ImportContext);
1257     Если (SubsurfaceTexture)
1260       Объявляет — UMaterialExpressionTextureSample* TextureExpression = NewObject<UMaterialExpressionTextureSample>(UnrealMaterial);
1261       Записывает в TextureExpression->Texture значение SubsurfaceTexture
1262       Записывает в TextureExpression->SamplerType значение SAMPLERTYPE_Color
1263       Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(TextureExpression)
1264       Записывает в UnrealMaterialEditorOnly->SubsurfaceColor.Expression значение TextureExpression
1266       Вызывает UnrealMaterial->SetShadingModel(MSM_TwoSidedFoliage)
1272 Если (SpeedTreeImportData->IncludeVertexProcessingCheck)
1274   Объявляет — UMaterialExpressionSpeedTree* SpeedTreeExpression = NewObject<UMaterialExpressionSpeedTree>(UnrealMaterial);
1275   Записывает в SpeedTreeExpression->LODType значение (bCrossfadeLOD ? STLOD_Pop : STLOD_Smooth)
1276   Записывает в SpeedTreeExpression->WindType значение WindType
1277   Записывает в SpeedTreeExpression->BillboardThreshold значение 1.0f
1278   Записывает в SpeedTreeExpression->GeometryType значение GeomType
1279   Вызывает UnrealMaterial->GetExpressionCollection().AddExpression(SpeedTreeExpression)
1280   Записывает в UnrealMaterialEditorOnly->WorldPositionOffset.Expression значение SpeedTreeExpression
1283 Вызывает LayoutMaterial(UnrealMaterial, true)
1287 Объявляет — FGlobalComponentReregisterContext RecreateComponents;
1290 Вызывает UnrealMaterial->PreEditChange(NULL)
1291 Вызывает UnrealMaterial->PostEditChange()
1293 Возвращает UnrealMaterial
```

<a id="sym-181296"></a>

## CreateSpeedTreeMaterial9

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 1297 · function

```
UMaterialInterface * CreateSpeedTreeMaterial9(UObject * Parent,FString MaterialFullName,GameEngine9::CMaterial & SpeedTreeMaterial,UMaterialInterface * TemplateMaterial,GameEngine9::CWindConfigSDK Wind,bool bHandleCameraFacing,int32 BillboardCount,TSet<UPackage * > & LoadedPackages,FSpeedTreeImportContext & ImportContext)
```

AST · строки 1297–1529

```
1300 Если ((TemplateMaterial == NULL) || !ensure(Parent))
1302   Возвращает UMaterial::GetDefaultMaterial(MD_Surface)
1305 Если (auto* Material = ImportContext.ImportedMaterials.Find(MaterialFullName))
1308   Возвращает *Material
1312 Объявляет — FString FixedMaterialName = ObjectTools::SanitizeObjectName(MaterialFullName);
1313 Объявляет — FString BasePackageName = FPackageName::GetLongPackagePath(Parent->GetOutermost()->GetName()) / FixedMaterialName;
1314 Записывает в BasePackageName значение UPackageTools::SanitizePackageName(BasePackageName)
1316 Объявляет — UMaterialInterface* ExistingMaterial = nullptr;
1317 Объявляет — UPackage* Package = nullptr;
1319 Объявляет — FString ObjectPath = BasePackageName + TEXT(".") + FixedMaterialName;
1320 Записывает в ExistingMaterial значение LoadObject<UMaterialInterface>(nullptr, *ObjectPath, nullptr, LOAD_Quiet | LOAD_NoWarn)
1323 Если (ExistingMaterial)
1325   Записывает в Package значение ExistingMaterial->GetOutermost()
1327 Иначе
1329   Объявляет — const FString Suffix(TEXT(""));
1331   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
1332   Объявляет — FString FinalPackageName;
1333   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(BasePackageName, Suffix, FinalPackageName, FixedMaterialName)
1335   Записывает в Package значение CreatePackage(*FinalPackageName)
1339 Если (ExistingMaterial != nullptr)
1342   Вызывает ImportContext.ImportedMaterials.Add(MaterialFullName, ExistingMaterial)
1345   Если (SpeedTreeMaterial.Maps().Count() > 0 && SpeedTreeMaterial.Maps()[0].Used() && !SpeedTreeMaterial.Maps()[0].Path().IsEmpty())
1347     Объявляет — UTexture* DiffuseTexture = CreateSpeedTreeMaterialTexture(Parent, ANSI_TO_TCHAR(SpeedTreeMaterial.Maps()[0].Path().Data()), false, false, LoadedPackages, ImportContext);
1350   Если (SpeedTreeMaterial.Maps().Count() > 1 && SpeedTreeMaterial.Maps()[1].Used() && !SpeedTreeMaterial.Maps()[1].Path().IsEmpty())
1352     Объявляет — UTexture* NormalTexture = CreateSpeedTreeMaterialTexture(Parent, ANSI_TO_TCHAR(SpeedTreeMaterial.Maps()[1].Path().Data()), false, false, LoadedPackages, ImportContext);
1355   Если (SpeedTreeMaterial.Maps().Count() > 2 && SpeedTreeMaterial.Maps()[2].Used() && !SpeedTreeMaterial.Maps()[2].Path().IsEmpty())
1357     Объявляет — UTexture* SubsurfaceTexture = CreateSpeedTreeMaterialTexture(Parent, ANSI_TO_TCHAR(SpeedTreeMaterial.Maps()[2].Path().Data()), false, false, LoadedPackages, ImportContext);
1360   Возвращает ExistingMaterial
1364 Объявляет — auto MaterialFactory = NewObject<UMaterialInstanceConstantFactoryNew>();
1365 Объявляет — UMaterialInstanceConstant* UnrealMaterialInstance = (UMaterialInstanceConstant*)MaterialFactory->FactoryCreateNew(UMaterialInstanceConstant::StaticClass(), Package, *FixedMaterialName, RF_Standalone | RF_Public, NULL, GWarn);
1366 Вызывает FAssetRegistryModule::AssetCreated(UnrealMaterialInstance)
1367 Вызывает UnrealMaterialInstance->SetParentEditorOnly(TemplateMaterial)
1368 Вызывает UnrealMaterialInstance->ClearParameterValuesEditorOnly()
1369 Вызывает Package->SetDirtyFlag(true)
1370 Вызывает UnrealMaterialInstance->PreEditChange(NULL)
1371 Вызывает UnrealMaterialInstance->PostEditChange()
1374 Вызывает ImportContext.ImportedMaterials.Add(MaterialFullName, UnrealMaterialInstance)
1377 Если (UnrealMaterialInstance->IsTwoSided() != SpeedTreeMaterial.TwoSided())
1379   Записывает в UnrealMaterialInstance->BasePropertyOverrides.bOverride_TwoSided значение true
1380   Записывает в UnrealMaterialInstance->BasePropertyOverrides.TwoSided значение SpeedTreeMaterial.TwoSided()
1382 Объявляет — EMaterialShadingModel WantedShadingModel = ((SpeedTreeMaterial.TwoSided() || SpeedTreeMaterial.Billboard()) ? MSM_TwoSidedFoliage : MSM_DefaultLit);
1383 Если (!UnrealMaterialInstance->ShadingModels.HasShadingModel(WantedShadingModel))
1385   Записывает в UnrealMaterialInstance->BasePropertyOverrides.bOverride_ShadingModel значение true
1386   Записывает в UnrealMaterialInstance->BasePropertyOverrides.ShadingModel значение WantedShadingModel
1390 Объявляет — FStaticParameterSet StaticParameters;
1391 Вызывает UnrealMaterialInstance->GetStaticParameterValues(StaticParameters)
1392 Перебор — for (FStaticSwitchParameter& SwitchParameter : StaticParameters.StaticSwitchParameters)
1394   Если (SwitchParameter.ParameterInfo.Name == FName(TEXT("SharedEnable")))
1396     Записывает в SwitchParameter.Value значение Wind.DoShared()
1397     Записывает в SwitchParameter.bOverride значение true
1399   Иначе
1399     Если (SwitchParameter.ParameterInfo.Name == FName(TEXT("Branch1Enable")))
1401       Записывает в SwitchParameter.Value значение Wind.DoBranch1()
1402       Записывает в SwitchParameter.bOverride значение true
1404     Иначе
1404       Если (SwitchParameter.ParameterInfo.Name == FName(TEXT("Branch2Enable")))
1406         Записывает в SwitchParameter.Value значение Wind.DoBranch2()
1407         Записывает в SwitchParameter.bOverride значение true
1409       Иначе
1409         Если (SwitchParameter.ParameterInfo.Name == FName(TEXT("RippleEnable")))
1411           Записывает в SwitchParameter.Value значение Wind.DoRipple()
1412           Записывает в SwitchParameter.bOverride значение true
1414         Иначе
1414           Если (SwitchParameter.ParameterInfo.Name == FName(TEXT("RippleShimmerEnable")))
1416             Записывает в SwitchParameter.Value значение Wind.DoShimmer()
1417             Записывает в SwitchParameter.bOverride значение true
1419           Иначе
1419             Если (SwitchParameter.ParameterInfo.Name == FName(TEXT("FlipBacksideNormals")))
1421               Записывает в SwitchParameter.Value значение SpeedTreeMaterial.FlipNormalsOnBackside()
1422               Записывает в SwitchParameter.bOverride значение true
1424             Иначе
1424               Если (SwitchParameter.ParameterInfo.Name == FName(TEXT("HandleCameraFacing")))
1426                 Записывает в SwitchParameter.Value значение bHandleCameraFacing
1427                 Записывает в SwitchParameter.bOverride значение true
1429               Иначе
1429                 Если (SwitchParameter.ParameterInfo.Name == FName(TEXT("HasBranch2Data_Internal")))
1431                   Записывает в SwitchParameter.Value значение Wind.DoBranch2()
1432                   Записывает в SwitchParameter.bOverride значение true
1435 Вызывает UnrealMaterialInstance->UpdateStaticPermutation(StaticParameters)
1438 Объявляет — int32 WindCurveIndex = FMath::Clamp<int32>(static_cast<int32>(Wind.Shared().Bend().Count() * Wind.Common().CurrentStrength()), 0, static_cast<int32>(Wind.Shared().Bend().Count()) - 1);
1439 Операция — #define SET_ST_PARAM(a) UnrealMaterialInstance->SetScalarParameterValueEditorOnly(FMaterialParameterInfo(#a), Wind.a());
1440 Операция — #define SET_ST_SUB_PARAM(a, b) UnrealMaterialInstance->SetScalarParameterValueEditorOnly(FMaterialParameterInfo(#a#b), Wind.a().b());
1441 Операция — #define SET_ST_INDEXED_PARAM(a, b) UnrealMaterialInstance->SetScalarParameterValueEditorOnly(FMaterialParameterInfo(#a#b), Wind.a().b()[WindCurveIndex]);
1443 Вызывает SET_ST_INDEXED_PARAM(Shared, Bend)
1444 Вызывает SET_ST_INDEXED_PARAM(Shared, Oscillation)
1445 Вызывает SET_ST_INDEXED_PARAM(Shared, Speed)
1446 Вызывает SET_ST_INDEXED_PARAM(Shared, Turbulence)
1447 Вызывает SET_ST_INDEXED_PARAM(Shared, Flexibility)
1449 Вызывает SET_ST_PARAM(SharedStartHeight)
1450 Вызывает UnrealMaterialInstance->SetScalarParameterValueEditorOnly(FMaterialParameterInfo("SharedIndependence"), 0.01f)
1452 Вызывает SET_ST_INDEXED_PARAM(Branch1, Bend)
1453 Вызывает SET_ST_INDEXED_PARAM(Branch1, Oscillation)
1454 Вызывает SET_ST_INDEXED_PARAM(Branch1, Speed)
1455 Вызывает SET_ST_INDEXED_PARAM(Branch1, Turbulence)
1456 Вызывает SET_ST_INDEXED_PARAM(Branch1, Flexibility)
1457 Вызывает SET_ST_SUB_PARAM(Branch1, Independence)
1458 Вызывает SET_ST_PARAM(Branch1StretchLimit)
1460 Вызывает SET_ST_INDEXED_PARAM(Branch2, Bend)
1461 Вызывает SET_ST_INDEXED_PARAM(Branch2, Oscillation)
1462 Вызывает SET_ST_INDEXED_PARAM(Branch2, Speed)
1463 Вызывает SET_ST_INDEXED_PARAM(Branch2, Turbulence)
1464 Вызывает SET_ST_INDEXED_PARAM(Branch2, Flexibility)
1465 Вызывает SET_ST_SUB_PARAM(Branch2, Independence)
1466 Вызывает SET_ST_PARAM(Branch2StretchLimit)
1468 Вызывает SET_ST_INDEXED_PARAM(Ripple, Planar)
1469 Вызывает SET_ST_INDEXED_PARAM(Ripple, Directional)
1470 Вызывает SET_ST_INDEXED_PARAM(Ripple, Speed)
1471 Вызывает SET_ST_INDEXED_PARAM(Ripple, Flexibility)
1472 Вызывает SET_ST_SUB_PARAM(Ripple, Shimmer)
1473 Вызывает SET_ST_SUB_PARAM(Ripple, Independence)
1475 Вызывает UnrealMaterialInstance->SetScalarParameterValueEditorOnly(FMaterialParameterInfo("BillboardCount"), BillboardCount)
1478 Если (SpeedTreeMaterial.Maps().Count() > 0 && SpeedTreeMaterial.Maps()[0].Used() && !SpeedTreeMaterial.Maps()[0].Path().IsEmpty())
1480   Объявляет — UTexture* Texture = CreateSpeedTreeMaterialTexture(Parent, ANSI_TO_TCHAR(SpeedTreeMaterial.Maps()[0].Path().Data()), false, false, LoadedPackages, ImportContext);
1481   Если (Texture)
1484     Если (!FMath::IsNearlyEqual(Texture->AdjustMinAlpha, 0.05f))
1486       Вызывает Texture->PreEditChange(nullptr)
1487       Записывает в Texture->AdjustMinAlpha значение 0.05f
1488       Вызывает Texture->PostEditChange()
1491     Вызывает UnrealMaterialInstance->SetTextureParameterValueEditorOnly(FMaterialParameterInfo("ColorOpacity"), Texture)
1495 Если (SpeedTreeMaterial.Maps().Count() > 1 && SpeedTreeMaterial.Maps()[1].Used() && !SpeedTreeMaterial.Maps()[1].Path().IsEmpty())
1497   Объявляет — UTexture* Texture = CreateSpeedTreeMaterialTexture(Parent, ANSI_TO_TCHAR(SpeedTreeMaterial.Maps()[1].Path().Data()), false, false, LoadedPackages, ImportContext);
1498   Если (Texture)
1500     Если (Texture->SRGB != false)
1502       Вызывает Texture->PreEditChange(nullptr)
1503       Записывает в Texture->SRGB значение false
1504       Вызывает Texture->PostEditChange()
1507     Вызывает UnrealMaterialInstance->SetTextureParameterValueEditorOnly(FMaterialParameterInfo("NormalRoughness"), Texture)
1511 Если (SpeedTreeMaterial.Maps().Count() > 2 && SpeedTreeMaterial.Maps()[2].Used() && !SpeedTreeMaterial.Maps()[2].Path().IsEmpty())
1513   Объявляет — UTexture* Texture = CreateSpeedTreeMaterialTexture(Parent, ANSI_TO_TCHAR(SpeedTreeMaterial.Maps()[2].Path().Data()), false, false, LoadedPackages, ImportContext);
1514   Если (Texture)
1516     Вызывает UnrealMaterialInstance->SetTextureParameterValueEditorOnly(FMaterialParameterInfo("Subsurface"), Texture)
1522 Объявляет — FGlobalComponentReregisterContext RecreateComponents;
1525 Вызывает UnrealMaterialInstance->PreEditChange(NULL)
1526 Вызывает UnrealMaterialInstance->PostEditChange()
1528 Возвращает UnrealMaterialInstance
```

<a id="sym-181297"></a>

## CopySpeedTreeWind7

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 1531 · function

```
void CopySpeedTreeWind7(const SpeedTree::CWind * Wind,TSharedPtr<FSpeedTreeWind> SpeedTreeWind)
```

AST · строки 1531–1606

```
1533 Объявляет — SpeedTree::CWind::SParams OrigParams = Wind->GetParams();
1534 Объявляет — FSpeedTreeWind::SParams NewParams;
1536 Операция — #define COPY_PARAM(name) NewParams.name = OrigParams.name;
1537 Операция — #define COPY_CURVE(name) for (int32 CurveIndex = 0; CurveIndex < FSpeedTreeWind::NUM_WIND_POINTS_IN_CURVE; ++CurveIndex) { NewParams.name[CurveIndex] = OrigParams.name[CurveIndex]; }
1539 Вызывает COPY_PARAM(m_fStrengthResponse)
1540 Вызывает COPY_PARAM(m_fDirectionResponse)
1542 Вызывает COPY_PARAM(m_fAnchorOffset)
1543 Вызывает COPY_PARAM(m_fAnchorDistanceScale)
1545 Цикл — for (int32 OscIndex = 0; OscIndex < FSpeedTreeWind::NUM_OSC_COMPONENTS; ++OscIndex)
1547   Вызывает COPY_CURVE(m_afFrequencies[OscIndex])
1550 Вызывает COPY_PARAM(m_fGlobalHeight)
1551 Вызывает COPY_PARAM(m_fGlobalHeightExponent)
1552 Вызывает COPY_CURVE(m_afGlobalDistance)
1553 Вызывает COPY_CURVE(m_afGlobalDirectionAdherence)
1555 Цикл — for (int32 BranchIndex = 0; BranchIndex < FSpeedTreeWind::NUM_BRANCH_LEVELS; ++BranchIndex)
1557   Вызывает COPY_CURVE(m_asBranch[BranchIndex].m_afDistance)
1558   Вызывает COPY_CURVE(m_asBranch[BranchIndex].m_afDirectionAdherence)
1559   Вызывает COPY_CURVE(m_asBranch[BranchIndex].m_afWhip)
1560   Вызывает COPY_PARAM(m_asBranch[BranchIndex].m_fTurbulence)
1561   Вызывает COPY_PARAM(m_asBranch[BranchIndex].m_fTwitch)
1562   Вызывает COPY_PARAM(m_asBranch[BranchIndex].m_fTwitchFreqScale)
1565 Цикл — for (int32 LeafIndex = 0; LeafIndex < FSpeedTreeWind::NUM_LEAF_GROUPS; ++LeafIndex)
1567   Вызывает COPY_CURVE(m_asLeaf[LeafIndex].m_afRippleDistance)
1568   Вызывает COPY_CURVE(m_asLeaf[LeafIndex].m_afTumbleFlip)
1569   Вызывает COPY_CURVE(m_asLeaf[LeafIndex].m_afTumbleTwist)
1570   Вызывает COPY_CURVE(m_asLeaf[LeafIndex].m_afTumbleDirectionAdherence)
1571   Вызывает COPY_CURVE(m_asLeaf[LeafIndex].m_afTwitchThrow)
1572   Вызывает COPY_PARAM(m_asLeaf[LeafIndex].m_fTwitchSharpness)
1573   Вызывает COPY_PARAM(m_asLeaf[LeafIndex].m_fRollMaxScale)
1574   Вызывает COPY_PARAM(m_asLeaf[LeafIndex].m_fRollMinScale)
1575   Вызывает COPY_PARAM(m_asLeaf[LeafIndex].m_fRollSpeed)
1576   Вызывает COPY_PARAM(m_asLeaf[LeafIndex].m_fRollSeparation)
1577   Вызывает COPY_PARAM(m_asLeaf[LeafIndex].m_fLeewardScalar)
1580 Вызывает COPY_CURVE(m_afFrondRippleDistance)
1581 Вызывает COPY_PARAM(m_fFrondRippleTile)
1582 Вызывает COPY_PARAM(m_fFrondRippleLightingScalar)
1584 Вызывает COPY_PARAM(m_fGustFrequency)
1585 Вызывает COPY_PARAM(m_fGustStrengthMin)
1586 Вызывает COPY_PARAM(m_fGustStrengthMax)
1587 Вызывает COPY_PARAM(m_fGustDurationMin)
1588 Вызывает COPY_PARAM(m_fGustDurationMax)
1589 Вызывает COPY_PARAM(m_fGustRiseScalar)
1590 Вызывает COPY_PARAM(m_fGustFallScalar)
1592 Вызывает SpeedTreeWind->SetParams(NewParams)
1594 Цикл — for (int32 OptionIndex = 0; OptionIndex < FSpeedTreeWind::NUM_WIND_OPTIONS; ++OptionIndex)
1596   Вызывает SpeedTreeWind->SetOption((FSpeedTreeWind::EOptions)OptionIndex, Wind->IsOptionEnabled((SpeedTree::CWind::EOptions)OptionIndex))
1599 Объявляет — const SpeedTree::st_float32* BranchAnchor = Wind->GetBranchAnchor();
1600 Вызывает SpeedTreeWind->SetTreeValues(FVector(BranchAnchor[0], BranchAnchor[1], BranchAnchor[2]), Wind->GetMaxBranchLength())
1602 Вызывает SpeedTreeWind->SetNeedsReload(true)
1604 Операция — #undef COPY_PARAM
1605 Операция — #undef COPY_CURVE
```

<a id="sym-181298"></a>

## CopySpeedTreeWind8

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 1608 · function

```
void CopySpeedTreeWind8(const GameEngine8::SWindConfig * Wind,TSharedPtr<FSpeedTreeWind> SpeedTreeWind)
```

AST · строки 1608–1677

```
1610 Объявляет — FSpeedTreeWind::SParams NewParams;
1612 Операция — #define COPY_PARAM(name) NewParams.name = Wind->name;
1613 Операция — #define COPY_CURVE(name) for (int32 CurveIndex = 0; CurveIndex < FSpeedTreeWind::NUM_WIND_POINTS_IN_CURVE; ++CurveIndex) { NewParams.name[CurveIndex] = Wind->name[CurveIndex]; }
1615 Вызывает COPY_PARAM(m_fStrengthResponse)
1616 Вызывает COPY_PARAM(m_fDirectionResponse)
1618 Вызывает COPY_PARAM(m_fAnchorOffset)
1619 Вызывает COPY_PARAM(m_fAnchorDistanceScale)
1621 Цикл — for (int32 OscIndex = 0; OscIndex < FSpeedTreeWind::NUM_OSC_COMPONENTS; ++OscIndex)
1623   Вызывает COPY_CURVE(m_afFrequencies[OscIndex])
1626 Вызывает COPY_PARAM(m_fGlobalHeight)
1627 Вызывает COPY_PARAM(m_fGlobalHeightExponent)
1628 Вызывает COPY_CURVE(m_afGlobalDistance)
1629 Вызывает COPY_CURVE(m_afGlobalDirectionAdherence)
1631 Цикл — for (int32 BranchIndex = 0; BranchIndex < FSpeedTreeWind::NUM_BRANCH_LEVELS; ++BranchIndex)
1633   Вызывает COPY_CURVE(m_asBranch[BranchIndex].m_afDistance)
1634   Вызывает COPY_CURVE(m_asBranch[BranchIndex].m_afDirectionAdherence)
1635   Вызывает COPY_CURVE(m_asBranch[BranchIndex].m_afWhip)
1636   Вызывает COPY_PARAM(m_asBranch[BranchIndex].m_fTurbulence)
1637   Вызывает COPY_PARAM(m_asBranch[BranchIndex].m_fTwitch)
1638   Вызывает COPY_PARAM(m_asBranch[BranchIndex].m_fTwitchFreqScale)
1641 Цикл — for (int32 LeafIndex = 0; LeafIndex < FSpeedTreeWind::NUM_LEAF_GROUPS; ++LeafIndex)
1643   Вызывает COPY_CURVE(m_asLeaf[LeafIndex].m_afRippleDistance)
1644   Вызывает COPY_CURVE(m_asLeaf[LeafIndex].m_afTumbleFlip)
1645   Вызывает COPY_CURVE(m_asLeaf[LeafIndex].m_afTumbleTwist)
1646   Вызывает COPY_CURVE(m_asLeaf[LeafIndex].m_afTumbleDirectionAdherence)
1647   Вызывает COPY_CURVE(m_asLeaf[LeafIndex].m_afTwitchThrow)
1648   Вызывает COPY_PARAM(m_asLeaf[LeafIndex].m_fTwitchSharpness)
1649   Вызывает COPY_PARAM(m_asLeaf[LeafIndex].m_fLeewardScalar)
1652 Вызывает COPY_CURVE(m_afFrondRippleDistance)
1653 Вызывает COPY_PARAM(m_fFrondRippleTile)
1654 Вызывает COPY_PARAM(m_fFrondRippleLightingScalar)
1656 Вызывает COPY_PARAM(m_fGustFrequency)
1657 Вызывает COPY_PARAM(m_fGustStrengthMin)
1658 Вызывает COPY_PARAM(m_fGustStrengthMax)
1659 Вызывает COPY_PARAM(m_fGustDurationMin)
1660 Вызывает COPY_PARAM(m_fGustDurationMax)
1661 Вызывает COPY_PARAM(m_fGustRiseScalar)
1662 Вызывает COPY_PARAM(m_fGustFallScalar)
1664 Вызывает SpeedTreeWind->SetParams(NewParams)
1666 Цикл — for (int32 OptionIndex = 0; OptionIndex < FSpeedTreeWind::NUM_WIND_OPTIONS; ++OptionIndex)
1668   Вызывает SpeedTreeWind->SetOption((FSpeedTreeWind::EOptions)OptionIndex, Wind->m_abOptions[OptionIndex] != 0)
1671 Вызывает SpeedTreeWind->SetTreeValues(FVector(Wind->m_vFrondStyleBranchAnchor[0], Wind->m_vFrondStyleBranchAnchor[1], Wind->m_vFrondStyleBranchAnchor[2]), Wind->m_fMaxBranchLength)
1673 Вызывает SpeedTreeWind->SetNeedsReload(true)
1675 Операция — #undef COPY_PARAM
1676 Операция — #undef COPY_CURVE
```

<a id="sym-181299"></a>

## MakeBodyFromCollisionObjects7

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 1679 · function

```
void MakeBodyFromCollisionObjects7(UStaticMesh * StaticMesh,const SpeedTree::SCollisionObject * CollisionObjects,int32 NumCollisionObjects)
```

AST · строки 1679–1715

```
1681 Вызывает StaticMesh->CreateBodySetup()
1682 Объявляет — FKAggregateGeom& AggGeo = StaticMesh->GetBodySetup()->AggGeom;
1684 Цикл — for (int32 CollisionObjectIndex = 0; CollisionObjectIndex < NumCollisionObjects; ++CollisionObjectIndex)
1686   Объявляет — const SpeedTree::SCollisionObject& CollisionObject = CollisionObjects[CollisionObjectIndex];
1687   Объявляет — const FVector Pos1(-CollisionObject.m_vCenter1.x, CollisionObject.m_vCenter1.y, CollisionObject.m_vCenter1.z);
1688   Объявляет — const FVector Pos2(-CollisionObject.m_vCenter2.x, CollisionObject.m_vCenter2.y, CollisionObject.m_vCenter2.z);
1690   Если (Pos1 == Pos2)
1693     Объявляет — FKSphereElem SphereElem;
1694     Записывает в SphereElem.Radius значение CollisionObject.m_fRadius
1695     Записывает в SphereElem.Center значение Pos1
1696     Вызывает AggGeo.SphereElems.Add(SphereElem)
1698   Иначе
1701     Объявляет — FKSphylElem SphylElem;
1702     Записывает в SphylElem.Radius значение CollisionObject.m_fRadius
1703     Объявляет — FVector UpDir = Pos2 - Pos1;
1704     Записывает в SphylElem.Length значение UpDir.Size()
1705     Если (SphylElem.Length != 0.0f)
1706       Обновляет UpDir операцией /= с SphylElem.Length
1707     Вызывает SphylElem.SetTransform( FTransform( FQuat::FindBetween( FVector( 0.0f, 0.0f, 1.0f ), UpDir ), ( Pos1 + Pos2 ) * 0.5f ) )
1708     Вызывает AggGeo.SphylElems.Add(SphylElem)
1712 Вызывает StaticMesh->GetBodySetup()->ClearPhysicsMeshes()
1713 Вызывает StaticMesh->GetBodySetup()->InvalidatePhysicsData()
1714 Вызывает RefreshCollisionChange(*StaticMesh)
```

<a id="sym-181300"></a>

## MakeBodyFromCollisionObjects8

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 1717 · function

```
void MakeBodyFromCollisionObjects8(UStaticMesh * StaticMesh,SpeedTreeDataBuffer::CTableArray<GameEngine8::CCollisionObject> aObjects)
```

AST · строки 1717–1759

```
1719 Если (aObjects.Count() > 0)
1721   Вызывает StaticMesh->CreateBodySetup()
1722   Вызывает StaticMesh->GetBodySetup()->ClearPhysicsMeshes()
1723   Вызывает StaticMesh->GetBodySetup()->RemoveSimpleCollision()
1724   Записывает в StaticMesh->GetBodySetup()->CollisionTraceFlag значение CTF_UseSimpleAsComplex
1726   Объявляет — FKAggregateGeom& AggGeo = StaticMesh->GetBodySetup()->AggGeom;
1728   Цикл — for (uint32 CollisionObjectIndex = 0; CollisionObjectIndex < aObjects.Count(); ++CollisionObjectIndex)
1730     Объявляет — GameEngine8::CCollisionObject CollisionObject = aObjects[CollisionObjectIndex];
1731     Объявляет — const FVector Pos1(CollisionObject.Position().x, CollisionObject.Position().y, CollisionObject.Position().z);
1732     Объявляет — const FVector Pos2(CollisionObject.Position2().x, CollisionObject.Position2().y, CollisionObject.Position2().z);
1734     Если (Pos1 == Pos2)
1737       Объявляет — FKSphereElem SphereElem;
1738       Записывает в SphereElem.Radius значение CollisionObject.Radius()
1739       Записывает в SphereElem.Center значение Pos1
1740       Вызывает AggGeo.SphereElems.Add(SphereElem)
1742     Иначе
1745       Объявляет — FKSphylElem SphylElem;
1746       Записывает в SphylElem.Radius значение CollisionObject.Radius()
1747       Объявляет — FVector UpDir = Pos2 - Pos1;
1748       Записывает в SphylElem.Length значение UpDir.Size()
1749       Если (SphylElem.Length != 0.0f)
1750         Обновляет UpDir операцией /= с SphylElem.Length
1751       Вызывает SphylElem.SetTransform(FTransform(FQuat::FindBetween(FVector(0.0f, 0.0f, 1.0f), UpDir), (Pos1 + Pos2) * 0.5f))
1752       Вызывает AggGeo.SphylElems.Add(SphylElem)
1756   Вызывает StaticMesh->GetBodySetup()->InvalidatePhysicsData()
1757   Вызывает RefreshCollisionChange(*StaticMesh)
```

<a id="sym-181301"></a>

## MakeBodyFromCollisionObjects9

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 1761 · function

```
void MakeBodyFromCollisionObjects9(UStaticMesh * StaticMesh,SpeedTreeDataBuffer::CTableArray<GameEngine9::CCollisionObject> aObjects)
```

AST · строки 1761–1803

```
1763 Если (aObjects.Count() > 0)
1765   Вызывает StaticMesh->CreateBodySetup()
1766   Вызывает StaticMesh->GetBodySetup()->ClearPhysicsMeshes()
1767   Вызывает StaticMesh->GetBodySetup()->RemoveSimpleCollision()
1768   Записывает в StaticMesh->GetBodySetup()->CollisionTraceFlag значение CTF_UseSimpleAsComplex
1770   Объявляет — FKAggregateGeom& AggGeo = StaticMesh->GetBodySetup()->AggGeom;
1772   Цикл — for (uint32 CollisionObjectIndex = 0; CollisionObjectIndex < aObjects.Count(); ++CollisionObjectIndex)
1774     Объявляет — GameEngine9::CCollisionObject CollisionObject = aObjects[CollisionObjectIndex];
1775     Объявляет — const FVector Pos1(CollisionObject.Position().x, CollisionObject.Position().y, CollisionObject.Position().z);
1776     Объявляет — const FVector Pos2(CollisionObject.Position2().x, CollisionObject.Position2().y, CollisionObject.Position2().z);
1778     Если (Pos1 == Pos2)
1781       Объявляет — FKSphereElem SphereElem;
1782       Записывает в SphereElem.Radius значение CollisionObject.Radius()
1783       Записывает в SphereElem.Center значение Pos1
1784       Вызывает AggGeo.SphereElems.Add(SphereElem)
1786     Иначе
1789       Объявляет — FKSphylElem SphylElem;
1790       Записывает в SphylElem.Radius значение CollisionObject.Radius()
1791       Объявляет — FVector UpDir = Pos2 - Pos1;
1792       Записывает в SphylElem.Length значение UpDir.Size()
1793       Если (SphylElem.Length != 0.0f)
1794         Обновляет UpDir операцией /= с SphylElem.Length
1795       Вызывает SphylElem.SetTransform(FTransform(FQuat::FindBetween(FVector(0.0f, 0.0f, 1.0f), UpDir), (Pos1 + Pos2) * 0.5f))
1796       Вызывает AggGeo.SphylElems.Add(SphylElem)
1800   Вызывает StaticMesh->GetBodySetup()->InvalidatePhysicsData()
1801   Вызывает RefreshCollisionChange(*StaticMesh)
```

<a id="sym-181302"></a>

## ProcessTriangleCorner

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 1806 · function

```
FVertexInstanceID ProcessTriangleCorner(SpeedTree::CCore & SpeedTree,const int32 TriangleIndex,const int32 Corner,const SpeedTree::SDrawCall * DrawCall,const SpeedTree::st_uint32 * Indices32,const SpeedTree::st_uint16 * Indices16,FMeshDescription & MeshDescription,const int32 IndexOffset,const int32 NumUVs,const SpeedTree::SRenderState * RenderState,TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals,TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents,TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns,TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors,TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs)
```

AST · строки 1806–1939

```
1824 Вызывает check(VertexInstanceUVs.GetNumChannels() >= 7)
1826 Объявляет — SpeedTree::st_float32 Data[ 4 ];
1829 Объявляет — int32 Index = TriangleIndex * 3 + Corner;
1831 Объявляет — int32 VertexIndex = DrawCall->m_b32BitIndices ? Indices32[ Index ] : Indices16[ Index ];
1832 Объявляет — FVertexID VertexID(IndexOffset + VertexIndex);
1833 Объявляет — const FVertexInstanceID& VertexInstanceID = MeshDescription.CreateVertexInstance(VertexID);
1836 Вызывает DrawCall->GetProperty( SpeedTree::VERTEX_PROPERTY_NORMAL, VertexIndex, Data )
1837 Объявляет — FVector Normal( -Data[ 0 ], Data[ 1 ], Data[ 2 ] );
1838 Вызывает DrawCall->GetProperty( SpeedTree::VERTEX_PROPERTY_TANGENT, VertexIndex, Data )
1839 Объявляет — FVector Tangent( -Data[ 0 ], Data[ 1 ], Data[ 2 ] );
1840 Записывает в VertexInstanceTangents[VertexInstanceID] значение (FVector3f)Tangent
1841 Записывает в VertexInstanceNormals[VertexInstanceID] значение (FVector3f)Normal
1842 Записывает в VertexInstanceBinormalSigns[VertexInstanceID] значение GetBasisDeterminantSign(Tangent.GetSafeNormal(), (Normal ^ Tangent).GetSafeNormal(), Normal.GetSafeNormal())
1845 Вызывает DrawCall->GetProperty( SpeedTree::VERTEX_PROPERTY_AMBIENT_OCCLUSION, VertexIndex, Data )
1846 Объявляет — uint8 AO = Data[ 0 ] * 255.0f;
1847 Записывает в VertexInstanceColors[VertexInstanceID] значение FLinearColor(FColor(AO, AO, AO, 255))
1850 Цикл — for( int32 PadIndex = 0; PadIndex < NumUVs; ++PadIndex )
1852   Вызывает VertexInstanceUVs.Set(VertexInstanceID, PadIndex, FVector2f::ZeroVector)
1871 Вызывает DrawCall->GetProperty( SpeedTree::VERTEX_PROPERTY_DIFFUSE_TEXCOORDS, VertexIndex, Data )
1872 Вызывает VertexInstanceUVs.Set( VertexInstanceID, 0, FVector2f( Data[ 0 ], Data[ 1 ] ) )
1875 Вызывает DrawCall->GetProperty( SpeedTree::VERTEX_PROPERTY_LIGHTMAP_TEXCOORDS, VertexIndex, Data )
1876 Вызывает VertexInstanceUVs.Set( VertexInstanceID, 1, FVector2f( Data[ 0 ], Data[ 1 ] ) )
1879 Вызывает DrawCall->GetProperty( SpeedTree::VERTEX_PROPERTY_WIND_BRANCH_DATA, VertexIndex, Data )
1880 Вызывает VertexInstanceUVs.Set( VertexInstanceID, 2, FVector2f( Data[ 0 ], Data[ 1 ] ) )
1883 Если ( RenderState->m_bFacingLeavesPresent )
1885   Вызывает DrawCall->GetProperty( SpeedTree::VERTEX_PROPERTY_LEAF_CARD_LOD_SCALAR, VertexIndex, Data )
1886   Вызывает VertexInstanceUVs.Set( VertexInstanceID, 3, FVector2f( Data[ 0 ], 0.0f ) )
1887   Вызывает VertexInstanceUVs.Set( VertexInstanceID, 4, FVector2f( 0.0f, 0.0f ) )
1889 Иначе
1891   Вызывает DrawCall->GetProperty( SpeedTree::VERTEX_PROPERTY_LOD_POSITION, VertexIndex, Data )
1892   Вызывает VertexInstanceUVs.Set( VertexInstanceID, 3, FVector2f( -Data[ 0 ], Data[ 1 ] ) )
1893   Вызывает VertexInstanceUVs.Set( VertexInstanceID, 4, FVector2f( Data[ 2 ], 0.0f ) )
1897 Если ( RenderState->m_bBranchesPresent )
1900   Вызывает DrawCall->GetProperty( SpeedTree::VERTEX_PROPERTY_DETAIL_TEXCOORDS, VertexIndex, Data )
1901   Вызывает VertexInstanceUVs.Set( VertexInstanceID, 5, FVector2f( Data[ 0 ], Data[ 1 ] ) )
1904   Вызывает DrawCall->GetProperty( SpeedTree::VERTEX_PROPERTY_BRANCH_SEAM_DIFFUSE, VertexIndex, Data )
1905   Вызывает VertexInstanceUVs.Set( VertexInstanceID, 6, FVector2f( Data[ 0 ], Data[ 1 ] ) )
1906   Вызывает VertexInstanceUVs.Set( VertexInstanceID, 4, FVector2f( VertexInstanceUVs.Get( VertexInstanceID, 4 ).X, Data[ 2 ] ) )
1908 Иначе
1908   Если ( RenderState->m_bFrondsPresent )
1911     Вызывает DrawCall->GetProperty( SpeedTree::VERTEX_PROPERTY_WIND_EXTRA_DATA, VertexIndex, Data )
1912     Вызывает VertexInstanceUVs.Set( VertexInstanceID, 5, FVector2f( Data[ 0 ], Data[ 1 ] ) )
1913     Вызывает VertexInstanceUVs.Set( VertexInstanceID, 6, FVector2f( Data[ 2 ], 0.0f ) )
1915   Иначе
1915     Если ( RenderState->m_bLeavesPresent || RenderState->m_bFacingLeavesPresent )
1917       Вызывает check(VertexInstanceUVs.GetNumChannels() == 8)
1920       Если ( RenderState->m_bFacingLeavesPresent )
1922         Вызывает DrawCall->GetProperty( SpeedTree::VERTEX_PROPERTY_POSITION, VertexIndex, Data )
1924       Иначе
1926         Вызывает DrawCall->GetProperty( SpeedTree::VERTEX_PROPERTY_LEAF_ANCHOR_POINT, VertexIndex, Data )
1928       Вызывает VertexInstanceUVs.Set( VertexInstanceID, 4, FVector2f( VertexInstanceUVs.Get( VertexInstanceID, 4 ).X, -Data[ 0 ] ) )
1929       Вызывает VertexInstanceUVs.Set( VertexInstanceID, 5, FVector2f( Data[ 1 ], Data[ 2 ] ) )
1932       Вызывает DrawCall->GetProperty( SpeedTree::VERTEX_PROPERTY_WIND_EXTRA_DATA, VertexIndex, Data )
1933       Вызывает VertexInstanceUVs.Set( VertexInstanceID, 6, FVector2f( Data[ 0 ], Data[ 1 ] ) )
1934       Вызывает VertexInstanceUVs.Set( VertexInstanceID, 7, FVector2f( Data[ 2 ], 0 ) )
1935       Вызывает DrawCall->GetProperty( SpeedTree::VERTEX_PROPERTY_WIND_FLAGS, VertexIndex, Data )
1936       Вызывает VertexInstanceUVs.Set( VertexInstanceID, 7, FVector2f( VertexInstanceUVs.Get( VertexInstanceID, 7 ).X, Data[ 0 ] ) )
1938 Возвращает VertexInstanceID
```

<a id="sym-181303"></a>

## USpeedTreeImportFactory::FactoryCreateBinary7

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 1942 · function

```
UObject * USpeedTreeImportFactory::FactoryCreateBinary7(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 1942–2452

```
1944 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, InParent, InName, Type)
1946 Объявляет — FString MeshName = ObjectTools::SanitizeObjectName(InName.ToString());
1947 Объявляет — FString NewPackageName = FPackageName::GetLongPackagePath(InParent->GetOutermost()->GetName()) + TEXT("/") + MeshName;
1948 Объявляет — UPackage* Package = UPackageTools::FindOrCreatePackageForAssetType(FName(*NewPackageName), UStaticMesh::StaticClass());
1949 Вызывает check(Package)
1950 Записывает в NewPackageName значение Package->GetFullName()
1951 Записывает в MeshName значение FPaths::GetBaseFilename(NewPackageName, true)
1953 Объявляет — UStaticMesh* ExistingMesh = FindObject<UStaticMesh>(Package, *MeshName);
1954 Объявляет — USpeedTreeImportData* ExistingImportData = nullptr;
1955 Если (ExistingMesh)
1958   Записывает в ExistingImportData значение Cast<USpeedTreeImportData>(ExistingMesh->GetAssetImportData())
1961 Объявляет — USpeedTreeImportData* SpeedTreeImportData = nullptr;
1962 Если (IsAutomatedImport())
1964   Записывает в SpeedTreeImportData значение GetAutomatedImportOptions(ExistingImportData)
1966 Иначе
1968   Объявляет — TSharedPtr<SWindow> ParentWindow;
1970   Если ( FModuleManager::Get().IsModuleLoaded( "MainFrame" ) )
1972     Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>( "MainFrame" );
1973     Записывает в ParentWindow значение MainFrame.GetParentWindow()
1976   Объявляет — TSharedPtr<SSpeedTreeImportOptions> Options;
1978   Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("WindowTitle", "SpeedTree Options" )) .SizingRule( ESizingRule::Autosized );
1982   Вызывает Window->SetContent(SAssignNew(Options, SSpeedTreeImportOptions).WidgetWindow(Window).ReimportAssetData(ExistingImportData))
1984   Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
1986   Записывает в SpeedTreeImportData значение Options->SpeedTreeImportData
1988   Если (!Options->ShouldImport())
1991     Записывает в bOutOperationCanceled значение true
1996 Объявляет — UStaticMesh* StaticMesh = nullptr;
1998 Если ( !bOutOperationCanceled )
2000   Ветка препроцессора — #ifdef SPEEDTREE_KEY
2001     Вызывает SpeedTree::CCore::Authorize(UE_STRINGIZE(SPEEDTREE_KEY))
2004   Объявляет — SpeedTree::CCore SpeedTree;
2005   Если (!SpeedTree.LoadTree(Buffer, BufferEnd - Buffer, false, false, SpeedTreeImportData->TreeScale))
2007     Вызывает UE_LOGF(LogSpeedTreeImport, Error, "%ls", ANSI_TO_TCHAR(SpeedTree.GetError( )))
2009   Иначе
2011     Объявляет — FSpeedTreeImportContext ImportContext;
2013     Объявляет — const SpeedTree::SGeometry* SpeedTreeGeometry = SpeedTree.GetGeometry();
2014     Если ((SpeedTreeImportData->ImportGeometryType == EImportGeometryType::IGT_Billboards && SpeedTreeGeometry->m_sVertBBs.m_nNumBillboards == 0) || (SpeedTreeImportData->ImportGeometryType == EImportGeometryType::IGT_3D && SpeedTreeGeometry->m_nNumLods == 0))
2017       Вызывает UE_LOGF(LogSpeedTreeImport, Error, "Tree contains no useable geometry")
2019     Иначе
2021       Вызывает LoadedPackages.Empty( )
2023       Объявляет — TArray<FStaticMaterial> OldMaterials;
2024       Объявляет — FGlobalComponentReregisterContext RecreateComponents;
2026       Если (ExistingMesh)
2028         Записывает в OldMaterials значение UE::SpeedTreeImporter::Private::ClearOutOldMesh(*ExistingMesh)
2031       Записывает в StaticMesh значение NewObject<UStaticMesh>(Package, FName(*MeshName), Flags | RF_Public)
2034       Если (StaticMesh->GetAssetImportData() == nullptr || !StaticMesh->GetAssetImportData()->IsA(USpeedTreeImportData::StaticClass()))
2036         Вызывает StaticMesh->SetAssetImportData(NewObject<USpeedTreeImportData>(StaticMesh, NAME_None))
2039       Вызывает check(SpeedTreeImportData)
2040       Вызывает StaticMesh->GetAssetImportData()->Update(UFactory::GetCurrentFilename())
2041       Вызывает Cast<USpeedTreeImportData>(StaticMesh->GetAssetImportData())->CopyFrom(SpeedTreeImportData)
2044       Вызывает StaticMesh->SetNumSourceModels(0)
2045       Вызывает StaticMesh->GetSectionInfoMap().Clear()
2046       Вызывает StaticMesh->GetOriginalSectionInfoMap().Clear()
2047       Вызывает StaticMesh->GetStaticMaterials().Empty()
2050       Вызывает StaticMesh->SetLightingGuid()
2051       Вызывает StaticMesh->SetLightMapResolution(128)
2052       Вызывает StaticMesh->SetLightMapCoordinateIndex(1)
2055       Если (!StaticMesh->SpeedTreeWind.IsValid())
2056         Записывает в StaticMesh->SpeedTreeWind значение TSharedPtr<FSpeedTreeWind>(new FSpeedTreeWind)
2057       Объявляет — const SpeedTree::CWind* Wind = &(SpeedTree.GetWind());
2058       Вызывает CopySpeedTreeWind7(Wind, StaticMesh->SpeedTreeWind)
2061       Объявляет — ESpeedTreeWindType WindType = STW_None;
2062       Если (SpeedTreeImportData->IncludeWindCheck && Wind->IsOptionEnabled(SpeedTree::CWind::GLOBAL_WIND))
2064         Записывает в WindType значение STW_Fastest
2066         Если (Wind->IsOptionEnabled(SpeedTree::CWind::BRANCH_DIRECTIONAL_FROND_1))
2068           Записывает в WindType значение STW_Palm
2070         Иначе
2070           Если (Wind->IsOptionEnabled(SpeedTree::CWind::LEAF_TUMBLE_1))
2072             Записывает в WindType значение STW_Best
2074           Иначе
2074             Если (Wind->IsOptionEnabled(SpeedTree::CWind::BRANCH_SIMPLE_1))
2076               Записывает в WindType значение STW_Better
2078             Иначе
2078               Если (Wind->IsOptionEnabled(SpeedTree::CWind::LEAF_RIPPLE_VERTEX_NORMAL_1))
2080                 Записывает в WindType значение STW_Fast
2085       Если (SpeedTreeImportData->IncludeSmoothLODCheck)
2087         Объявляет — int32 TotalLODs = 0;
2088         Если (SpeedTreeImportData->ImportGeometryType != EImportGeometryType::IGT_Billboards)
2090           Обновляет TotalLODs операцией += с SpeedTreeGeometry->m_nNumLods
2092         Если (SpeedTreeImportData->ImportGeometryType != EImportGeometryType::IGT_3D && SpeedTreeGeometry->m_sVertBBs.m_nNumBillboards > 0)
2094           Операция — ++TotalLODs
2096         Если (TotalLODs < 2)
2098           Записывает в SpeedTreeImportData->IncludeSmoothLODCheck значение !SpeedTreeImportData->IncludeSmoothLODCheck
2103       Если (SpeedTreeImportData->ImportGeometryType != EImportGeometryType::IGT_Billboards)
2105         Объявляет — int32 BranchMaterialsMade = 0;
2106         Объявляет — int32 FrondMaterialsMade = 0;
2107         Объявляет — int32 LeafMaterialsMade = 0;
2108         Объявляет — int32 FacingLeafMaterialsMade = 0;
2109         Объявляет — int32 MeshMaterialsMade = 0;
2110         Объявляет — TMap<int32, int32> RenderStateIndexToStaticMeshIndex;
2112         Цикл — for (int32 LODIndex = 0; LODIndex < SpeedTreeGeometry->m_nNumLods; ++LODIndex)
2114           Объявляет — const SpeedTree::SLod* TreeLOD = &SpeedTreeGeometry->m_pLods[LODIndex];
2115           Объявляет — FStaticMeshSourceModel& LODModel = StaticMesh->AddSourceModel();
2116           Объявляет — FMeshDescription* MeshDescription = StaticMesh->CreateMeshDescription(LODIndex);
2117           Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
2119           Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
2120           Объявляет — TEdgeAttributesRef<bool> EdgeHardnesses = Attributes.GetEdgeHardnesses();
2121           Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
2122           Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals();
2123           Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents();
2124           Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
2125           Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors();
2126           Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
2129           Объявляет — int32 NumUVs = 7;
2130           Цикл — for (int32 DrawCallIndex = 0; DrawCallIndex < TreeLOD->m_nNumDrawCalls; ++DrawCallIndex)
2132             Объявляет — const SpeedTree::SDrawCall* DrawCall = &TreeLOD->m_pDrawCalls[DrawCallIndex];
2133             Объявляет — const SpeedTree::SRenderState* RenderState = DrawCall->m_pRenderState;
2134             Если (RenderState->m_bLeavesPresent || RenderState->m_bFacingLeavesPresent)
2136               Записывает в NumUVs значение FMath::Max(8, NumUVs)
2140           Вызывает VertexInstanceUVs.SetNumChannels(NumUVs)
2142           Объявляет — TMap<int32, FPolygonGroupID> MaterialToPolygonGroup;
2143           Вызывает MaterialToPolygonGroup.Reserve(TreeLOD->m_nNumDrawCalls)
2145           Цикл — for (int32 DrawCallIndex = 0; DrawCallIndex < TreeLOD->m_nNumDrawCalls; ++DrawCallIndex)
2147             Объявляет — SpeedTree::st_float32 Data[4];
2148             Объявляет — const SpeedTree::SDrawCall* DrawCall = &TreeLOD->m_pDrawCalls[DrawCallIndex];
2149             Объявляет — const SpeedTree::SRenderState* RenderState = DrawCall->m_pRenderState;
2152             Объявляет — int32 MaterialIndex = -1;
2153             Объявляет — int32* OldMaterial = RenderStateIndexToStaticMeshIndex.Find(DrawCall->m_nRenderStateIndex);
2154             Если (OldMaterial == NULL)
2156               Объявляет — FString MaterialName = MeshName;
2158               Если (RenderState->m_bBranchesPresent)
2160                 Обновляет MaterialName операцией += с "_Branches"
2161                 Если (BranchMaterialsMade > 0)
2162                   Обновляет MaterialName операцией += с FString::Printf(TEXT("_%d"), BranchMaterialsMade + 1)
2163                 Операция — ++BranchMaterialsMade
2165               Иначе
2165                 Если (RenderState->m_bFrondsPresent)
2167                   Обновляет MaterialName операцией += с "_Fronds"
2168                   Если (FrondMaterialsMade > 0)
2169                     Обновляет MaterialName операцией += с FString::Printf(TEXT("_%d"), FrondMaterialsMade + 1)
2170                   Операция — ++FrondMaterialsMade
2172                 Иначе
2172                   Если (RenderState->m_bFacingLeavesPresent)
2174                     Обновляет MaterialName операцией += с "_FacingLeaves"
2175                     Если (FacingLeafMaterialsMade > 0)
2176                       Обновляет MaterialName операцией += с FString::Printf(TEXT("_%d"), FacingLeafMaterialsMade + 1)
2177                     Операция — ++FacingLeafMaterialsMade
2179                   Иначе
2179                     Если (RenderState->m_bLeavesPresent)
2181                       Обновляет MaterialName операцией += с "_Leaves"
2182                       Если (LeafMaterialsMade > 0)
2183                         Обновляет MaterialName операцией += с FString::Printf(TEXT("_%d"), LeafMaterialsMade + 1)
2184                       Операция — ++LeafMaterialsMade
2186                     Иначе
2186                       Если (RenderState->m_bRigidMeshesPresent)
2188                         Обновляет MaterialName операцией += с "_Meshes"
2189                         Если (MeshMaterialsMade > 0)
2190                           Обновляет MaterialName операцией += с FString::Printf(TEXT("_%d"), MeshMaterialsMade + 1)
2191                         Операция — ++MeshMaterialsMade
2193                       Иначе
2193                         Если (RenderState->m_bHorzBillboard || RenderState->m_bVertBillboard)
2195                           Обновляет MaterialName операцией += с "_Billboards"
2198               Записывает в MaterialName значение ObjectTools::SanitizeObjectName(MaterialName)
2200               Объявляет — UMaterialInterface* Material = CreateSpeedTreeMaterial7(InParent, MaterialName, RenderState, SpeedTreeImportData, WindType, SpeedTreeGeometry->m_sVertBBs.m_nNumBillboards, LoadedPackages, ImportContext);
2202               Вызывает RenderStateIndexToStaticMeshIndex.Add(DrawCall->m_nRenderStateIndex, StaticMesh->GetStaticMaterials().Num())
2203               Записывает в MaterialIndex значение StaticMesh->GetStaticMaterials().Add(FStaticMaterial(Material, FName(*MaterialName), FName(*MaterialName)))
2205             Иначе
2207               Записывает в MaterialIndex значение *OldMaterial
2210             Объявляет — const FPolygonGroupID* CurrentPolygonGroupIDPtr = MaterialToPolygonGroup.Find(MaterialIndex);
2211             Если (!CurrentPolygonGroupIDPtr)
2213               Объявляет — const FPolygonGroupID PolygonGroupID = MeshDescription->CreatePolygonGroup();
2214               Записывает в PolygonGroupImportedMaterialSlotNames[PolygonGroupID] значение StaticMesh->GetStaticMaterials()[MaterialIndex].ImportedMaterialSlotName
2215               Записывает в CurrentPolygonGroupIDPtr значение &MaterialToPolygonGroup.Add(MaterialIndex, PolygonGroupID)
2218             Объявляет — FPolygonGroupID CurrentPolygonGroupID = *CurrentPolygonGroupIDPtr;
2220             Объявляет — int32 IndexOffset = VertexPositions.GetNumElements();
2222             Цикл — for (int32 VertexIndex = 0; VertexIndex < DrawCall->m_nNumVertices; ++VertexIndex)
2225               Вызывает DrawCall->GetProperty(SpeedTree::VERTEX_PROPERTY_POSITION, VertexIndex, Data)
2227               Если (RenderState->m_bFacingLeavesPresent)
2229                 Объявляет — SpeedTree::st_float32 Data2[4];
2230                 Вызывает DrawCall->GetProperty(SpeedTree::VERTEX_PROPERTY_LEAF_CARD_CORNER, VertexIndex, Data2)
2231                 Обновляет Data[0] операцией -= с Data2[0]
2232                 Обновляет Data[1] операцией += с Data2[1]
2233                 Обновляет Data[2] операцией += с Data2[2]
2235               Объявляет — FVertexID VertexID = MeshDescription->CreateVertex();
2236               Записывает в VertexPositions[VertexID] значение FVector3f(-Data[0], Data[1], Data[2])
2239             Объявляет — const SpeedTree::st_byte* pIndexData = &*DrawCall->m_pIndexData;
2240             Объявляет — const SpeedTree::st_uint32* Indices32 = (SpeedTree::st_uint32*)pIndexData;
2241             Объявляет — const SpeedTree::st_uint16* Indices16 = (SpeedTree::st_uint16*)pIndexData;
2243             Объявляет — int32 TriangleCount = DrawCall->m_nNumIndices / 3;
2246             Цикл — for (int32 TriangleIndex = 0; TriangleIndex < TriangleCount; ++TriangleIndex)
2248               Объявляет — TArray<FVertexInstanceID> CornerVertexInstanceIDs;
2249               Вызывает CornerVertexInstanceIDs.SetNum(3)
2250               Объявляет — FVertexID CornerVertexIDs[3];
2251               Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
2254                 Записывает в CornerVertexInstanceIDs[Corner] значение ProcessTriangleCorner( SpeedTree, TriangleIndex, Corner, DrawCall, Indices32, Indices16, *MeshDescription, IndexOffset, NumUVs, RenderState, VertexInstanceNormals, VertexInstanceTangents, VertexInstanceBinormalSigns, VertexInstanceColors, VertexInstanceUVs)
2257                 Записывает в CornerVertexIDs[Corner] значение MeshDescription->GetVertexInstanceVertex(CornerVertexInstanceIDs[Corner])
2261               Вызывает MeshDescription->CreatePolygon(CurrentPolygonGroupID, CornerVertexInstanceIDs)
2265           Записывает в LODModel.BuildSettings.bRecomputeNormals значение false
2266           Записывает в LODModel.BuildSettings.bRecomputeTangents значение false
2267           Записывает в LODModel.BuildSettings.bRemoveDegenerates значение true
2268           Записывает в LODModel.BuildSettings.bUseHighPrecisionTangentBasis значение false
2269           Записывает в LODModel.BuildSettings.bUseFullPrecisionUVs значение false
2270           Записывает в LODModel.BuildSettings.bGenerateLightmapUVs значение false
2271           Записывает в LODModel.ScreenSize.Default значение 0.1f / FMath::Pow(2.0f, StaticMesh->GetNumSourceModels() - 1)
2272           Вызывает StaticMesh->CommitMeshDescription(LODIndex)
2274           Цикл — for (int32 MaterialIndex = 0; MaterialIndex < StaticMesh->GetStaticMaterials().Num(); ++MaterialIndex)
2276             Объявляет — FMeshSectionInfo Info = StaticMesh->GetSectionInfoMap().Get(LODIndex, MaterialIndex);
2277             Записывает в Info.MaterialIndex значение MaterialIndex
2278             Вызывает StaticMesh->GetSectionInfoMap().Set(LODIndex, MaterialIndex, Info)
2280           Вызывает StaticMesh->GetOriginalSectionInfoMap().CopyFrom(StaticMesh->GetSectionInfoMap())
2285       Если (SpeedTreeImportData->ImportGeometryType != EImportGeometryType::IGT_3D && SpeedTreeGeometry->m_sVertBBs.m_nNumBillboards > 0)
2287         Объявляет — FStaticMeshSourceModel& LODModel = StaticMesh->AddSourceModel();
2288         Объявляет — const int32 LODIndex = StaticMesh->GetNumSourceModels() - 1;
2289         Объявляет — FMeshDescription* MeshDescription = StaticMesh->CreateMeshDescription(LODIndex);
2290         Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
2292         Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
2293         Объявляет — TEdgeAttributesRef<bool> EdgeHardnesses = Attributes.GetEdgeHardnesses();
2294         Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
2295         Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals();
2296         Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents();
2297         Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
2298         Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors();
2299         Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
2302         Вызывает VertexInstanceUVs.SetNumChannels(2)
2304         Объявляет — FString MaterialName = MeshName + "_Billboard";
2305         Объявляет — UMaterialInterface* Material = CreateSpeedTreeMaterial7(InParent, MaterialName, &SpeedTreeGeometry->m_aBillboardRenderStates[SpeedTree::RENDER_PASS_MAIN], SpeedTreeImportData, WindType, SpeedTreeGeometry->m_sVertBBs.m_nNumBillboards, LoadedPackages, ImportContext);
2306         Объявляет — int32 MaterialIndex = StaticMesh->GetStaticMaterials().Add(FStaticMaterial(Material, FName(*MaterialName), FName(*MaterialName)));
2308         Объявляет — const FPolygonGroupID CurrentPolygonGroupID = MeshDescription->CreatePolygonGroup();
2309         Записывает в PolygonGroupImportedMaterialSlotNames[CurrentPolygonGroupID] значение StaticMesh->GetStaticMaterials()[MaterialIndex].ImportedMaterialSlotName
2312         Объявляет — float BillboardWidth = SpeedTreeGeometry->m_sVertBBs.m_fWidth;
2313         Объявляет — float BillboardBottom = SpeedTreeGeometry->m_sVertBBs.m_fBottomPos;
2314         Объявляет — float BillboardTop = SpeedTreeGeometry->m_sVertBBs.m_fTopPos;
2315         Объявляет — float BillboardHeight = BillboardTop - BillboardBottom;
2318         Объявляет — const SpeedTree::st_uint16 BillboardQuadIndices[] = { 0, 1, 2, 0, 2, 3 };
2319         Объявляет — const SpeedTree::st_float32 BillboardQuadVertices[] = { 1.0f, 1.0f, 0.0f, 1.0f, 0.0f, 0.0f, 1.0f, 0.0f };
2328         Объявляет — int32 NumVertices = SpeedTreeGeometry->m_sVertBBs.m_nNumCutoutVertices;
2329         Объявляет — const SpeedTree::st_float32* Vertices = SpeedTreeGeometry->m_sVertBBs.m_pCutoutVertices;
2330         Объявляет — int32 NumIndices = SpeedTreeGeometry->m_sVertBBs.m_nNumCutoutIndices;
2331         Объявляет — const SpeedTree::st_uint16* Indices = SpeedTreeGeometry->m_sVertBBs.m_pCutoutIndices;
2332         Если (NumIndices == 0)
2334           Записывает в NumVertices значение 4
2335           Записывает в Vertices значение BillboardQuadVertices
2336           Записывает в NumIndices значение 6
2337           Записывает в Indices значение BillboardQuadIndices
2341         Цикл — for (int32 BillboardIndex = 0; BillboardIndex < SpeedTreeGeometry->m_sVertBBs.m_nNumBillboards; ++BillboardIndex)
2343           Объявляет — FRotator Facing(0, 90.0f - 360.0f * (float)BillboardIndex / (float)SpeedTreeGeometry->m_sVertBBs.m_nNumBillboards, 0);
2344           Объявляет — FRotationMatrix BillboardRotate(Facing);
2346           Объявляет — FVector TangentX = BillboardRotate.TransformVector(FVector(1.0f, 0.0f, 0.0f));
2347           Объявляет — FVector TangentY = BillboardRotate.TransformVector(FVector(0.0f, 0.0f, -1.0f));
2348           Объявляет — FVector TangentZ = BillboardRotate.TransformVector(FVector(0.0f, 1.0f, 0.0f));
2350           Объявляет — const float* TexCoords = &SpeedTreeGeometry->m_sVertBBs.m_pTexCoords[BillboardIndex * 4];
2351           Объявляет — bool bRotated = (SpeedTreeGeometry->m_sVertBBs.m_pRotated[BillboardIndex] == 1);
2353           Объявляет — int32 IndexOffset = VertexPositions.GetNumElements();
2356           Цикл — for (int32 VertexIndex = 0; VertexIndex < NumVertices; ++VertexIndex)
2358             Объявляет — const SpeedTree::st_float32* Vertex = &Vertices[VertexIndex * 2];
2359             Объявляет — FVector Position = BillboardRotate.TransformVector(FVector(Vertex[0] * BillboardWidth - BillboardWidth * 0.5f, 0.0f, Vertex[1] * BillboardHeight + BillboardBottom));
2361             Объявляет — FVertexID VertexID = MeshDescription->CreateVertex();
2362             Записывает в VertexPositions[VertexID] значение FVector3f(Position)
2366           Объявляет — int32 NumTriangles = NumIndices / 3;
2367           Цикл — for (int32 TriangleIndex = 0; TriangleIndex < NumTriangles; ++TriangleIndex)
2369             Объявляет — TArray<FVertexInstanceID> CornerVertexInstanceIDs;
2370             Вызывает CornerVertexInstanceIDs.SetNum(3)
2371             Объявляет — FVertexID CornerVertexIDs[3];
2372             Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
2374               Объявляет — int32 Index = Indices[TriangleIndex * 3 + Corner];
2375               Объявляет — const SpeedTree::st_float32* Vertex = &Vertices[Index * 2];
2377               Объявляет — FVertexID VertexID(IndexOffset + Index);
2378               Объявляет — const FVertexInstanceID& VertexInstanceID = MeshDescription->CreateVertexInstance(VertexID);
2380               Записывает в VertexInstanceTangents[VertexInstanceID] значение (FVector3f)TangentX
2381               Записывает в VertexInstanceNormals[VertexInstanceID] значение (FVector3f)TangentZ
2382               Записывает в VertexInstanceBinormalSigns[VertexInstanceID] значение GetBasisDeterminantSign(TangentX.GetSafeNormal(), TangentY.GetSafeNormal(), TangentZ.GetSafeNormal())
2383               Если (bRotated)
2385                 Вызывает VertexInstanceUVs.Set(VertexInstanceID, 0, FVector2f(TexCoords[0] + Vertex[1] * TexCoords[2], TexCoords[1] + Vertex[0] * TexCoords[3]))
2387               Иначе
2389                 Вызывает VertexInstanceUVs.Set(VertexInstanceID, 0, FVector2f(TexCoords[0] + Vertex[0] * TexCoords[2], TexCoords[1] + Vertex[1] * TexCoords[3]))
2393               Вызывает VertexInstanceUVs.Set(VertexInstanceID, 1, VertexInstanceUVs.Get(VertexInstanceID, 0))
2395               Записывает в CornerVertexInstanceIDs[Corner] значение VertexInstanceID
2396               Записывает в CornerVertexIDs[Corner] значение VertexID
2400             Вызывает MeshDescription->CreatePolygon(CurrentPolygonGroupID, CornerVertexInstanceIDs)
2404         Записывает в LODModel.BuildSettings.bRecomputeNormals значение false
2405         Записывает в LODModel.BuildSettings.bRecomputeTangents значение false
2406         Записывает в LODModel.BuildSettings.bRemoveDegenerates значение true
2407         Записывает в LODModel.BuildSettings.bUseHighPrecisionTangentBasis значение false
2408         Записывает в LODModel.BuildSettings.bUseFullPrecisionUVs значение false
2409         Записывает в LODModel.BuildSettings.bGenerateLightmapUVs значение false
2410         Записывает в LODModel.ScreenSize.Default значение 0.1f / FMath::Pow(2.0f, StaticMesh->GetNumSourceModels() - 1)
2411         Вызывает StaticMesh->CommitMeshDescription(LODIndex)
2413         Объявляет — FMeshSectionInfo Info = StaticMesh->GetSectionInfoMap().Get(LODIndex, 0);
2414         Записывает в Info.MaterialIndex значение MaterialIndex
2415         Вызывает StaticMesh->GetSectionInfoMap().Set(LODIndex, 0, Info)
2416         Вызывает StaticMesh->GetOriginalSectionInfoMap().Set(LODIndex, MaterialIndex, Info)
2419       Если (OldMaterials.Num() == StaticMesh->GetStaticMaterials().Num())
2421         Вызывает StaticMesh->SetStaticMaterials(OldMaterials)
2425       Вызывает StaticMesh->SetImportVersion(EImportStaticMeshVersion::LastVersion)
2427       Вызывает StaticMesh->Build()
2429       Если (SpeedTreeImportData->IncludeCollision)
2431         Объявляет — int32 NumCollisionObjects = 0;
2432         Объявляет — const SpeedTree::SCollisionObject* CollisionObjects = SpeedTree.GetCollisionObjects(NumCollisionObjects);
2433         Если (CollisionObjects != NULL && NumCollisionObjects > 0)
2435           Вызывает MakeBodyFromCollisionObjects7(StaticMesh, CollisionObjects, NumCollisionObjects)
2440       Если (SpeedTreeImportData->LODType == EImportLODType::ILT_IndividualActors)
2442         Вызывает StaticMesh->SetAutoComputeLODScreenSize(false)
2444       Вызывает StaticMesh->SetRequiresLODDistanceConversion(false)
2449 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, StaticMesh)
2451 Возвращает StaticMesh
```

<a id="sym-181304"></a>

## USpeedTreeImportFactory::FactoryCreateBinary8

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 2454 · function

```
UObject * USpeedTreeImportFactory::FactoryCreateBinary8(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 2454–2825

```
2456 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, InParent, InName, Type)
2458 Объявляет — TSharedPtr<SWindow> ParentWindow;
2460 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
2462   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
2463   Записывает в ParentWindow значение MainFrame.GetParentWindow()
2466 Объявляет — FString MeshName = ObjectTools::SanitizeObjectName(InName.ToString());
2467 Объявляет — FString NewPackageName = FPackageName::GetLongPackagePath(InParent->GetOutermost()->GetName()) + TEXT("/") + MeshName;
2468 Объявляет — UPackage* Package = UPackageTools::FindOrCreatePackageForAssetType(FName(*NewPackageName), UStaticMesh::StaticClass());
2469 Вызывает check(Package)
2470 Записывает в NewPackageName значение Package->GetFullName()
2472 Объявляет — UStaticMesh* StaticMesh = NULL;
2474 Объявляет — GameEngine8::CTree SpeedTree;
2475 Если (!SpeedTree.LoadFromData(Buffer, BufferEnd - Buffer))
2477   Вызывает UE_LOGF(LogSpeedTreeImport, Error, "Not a SpeedTree file")
2479 Иначе
2481   Вызывает LoadedPackages.Empty()
2483   Объявляет — FSpeedTreeImportContext ImportContext;
2484   Объявляет — UStaticMesh* ExistingMesh = FindObject<UStaticMesh>(Package, *MeshName);
2487   Объявляет — USpeedTreeImportData* SpeedTreeImportData = nullptr;
2488   Если (ExistingMesh)
2491     Записывает в SpeedTreeImportData значение Cast<USpeedTreeImportData>(ExistingMesh->GetAssetImportData())
2494   Объявляет — bool bIsAutomatedImport = IsAutomatedImport();
2497   Объявляет — TArray<FStaticMaterial> OldMaterials;
2498   Объявляет — FGlobalComponentReregisterContext RecreateComponents;
2499   Если (ExistingMesh)
2501     Записывает в OldMaterials значение UE::SpeedTreeImporter::Private::ClearOutOldMesh(*ExistingMesh)
2502     Записывает в StaticMesh значение ExistingMesh
2505   Если (!bIsAutomatedImport && !SpeedTreeImportData)
2507     Объявляет — TSharedPtr<SSpeedTreeImportOptions> Options;
2509     Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("WindowTitle", "SpeedTree Options")) .SizingRule(ESizingRule::Autosized);
2513     Вызывает Window->SetContent(SAssignNew(Options, SSpeedTreeImportOptions).WidgetWindow(Window).ReimportAssetData(SpeedTreeImportData))
2515     Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
2517     Если (!Options->ShouldImport())
2519       Записывает в bOutOperationCanceled значение true
2520       Возвращает nullptr
2523     Записывает в SpeedTreeImportData значение Options->SpeedTreeImportData
2526   Если (bIsAutomatedImport)
2528     Записывает в SpeedTreeImportData значение GetAutomatedImportOptions(SpeedTreeImportData)
2531   Если (!StaticMesh)
2533     Записывает в StaticMesh значение NewObject<UStaticMesh>(Package, FName(*MeshName), Flags | RF_Public)
2537   Если (StaticMesh->GetAssetImportData() == nullptr || !StaticMesh->GetAssetImportData()->IsA(USpeedTreeImportData::StaticClass()))
2539     Вызывает StaticMesh->SetAssetImportData(NewObject<USpeedTreeImportData>(StaticMesh, NAME_None))
2542   Вызывает check(SpeedTreeImportData)
2543   Вызывает StaticMesh->GetAssetImportData()->Update(UFactory::GetCurrentFilename())
2544   Вызывает Cast<USpeedTreeImportData>(StaticMesh->GetAssetImportData())->CopyFrom(SpeedTreeImportData)
2547   Вызывает StaticMesh->GetSectionInfoMap().Clear()
2548   Вызывает StaticMesh->GetStaticMaterials().Empty()
2549   Если (StaticMesh->GetNumSourceModels() != SpeedTree.Lods().Count())
2551     Вызывает StaticMesh->SetNumSourceModels(0)
2552     Объявляет — float Denominator = 1.0f / FMath::Max(1.0f, SpeedTree.Lods().Count() - 1.0f);
2554     Цикл — for (uint32 LODIndex = 0; LODIndex < SpeedTree.Lods().Count(); ++LODIndex)
2556       Объявляет — FStaticMeshSourceModel& LODModel = StaticMesh->AddSourceModel();
2557       Записывает в LODModel.BuildSettings.SrcLightmapIndex значение 1
2558       Записывает в LODModel.BuildSettings.DstLightmapIndex значение 1
2559       Записывает в LODModel.BuildSettings.bRecomputeNormals значение false
2560       Записывает в LODModel.BuildSettings.bRecomputeTangents значение false
2561       Записывает в LODModel.BuildSettings.bRemoveDegenerates значение true
2562       Записывает в LODModel.BuildSettings.bUseHighPrecisionTangentBasis значение false
2563       Записывает в LODModel.BuildSettings.bUseFullPrecisionUVs значение false
2564       Записывает в LODModel.BuildSettings.bGenerateLightmapUVs значение false
2566       Если (SpeedTreeImportData->LODType == ILT_IndividualActors)
2568         Записывает в LODModel.ScreenSize значение FMath::Lerp(1.0f, 0.1f, FMath::Square(LODIndex * Denominator))
2570       Иначе
2572         Записывает в LODModel.ScreenSize значение FMath::Lerp(1.0f, 0.25f, LODIndex * Denominator)
2578   Вызывает StaticMesh->SetLightingGuid()
2579   Вызывает StaticMesh->SetLightMapResolution(SpeedTree.LightmapSize())
2580   Вызывает StaticMesh->SetLightMapCoordinateIndex(1)
2583   Если (!StaticMesh->SpeedTreeWind.IsValid())
2584     Записывает в StaticMesh->SpeedTreeWind значение TSharedPtr<FSpeedTreeWind>(new FSpeedTreeWind)
2585   Объявляет — const GameEngine8::SWindConfig* Wind = &(SpeedTree.Wind());
2586   Вызывает CopySpeedTreeWind8(Wind, StaticMesh->SpeedTreeWind)
2588   Объявляет — ESpeedTreeWindType WindType = STW_None;
2589   Выбор ветви — switch (Wind->m_ePreset)
2591     Ветка GameEngine8::SWindConfig::WIND_PRESET_FASTEST
2591       Записывает в WindType значение STW_Fastest
2591       Выходит из ближайшего цикла или switch — break;
2592     Ветка GameEngine8::SWindConfig::WIND_PRESET_FAST
2592       Записывает в WindType значение STW_Fast
2592       Выходит из ближайшего цикла или switch — break;
2593     Ветка GameEngine8::SWindConfig::WIND_PRESET_BETTER
2593       Записывает в WindType значение STW_Better
2593       Выходит из ближайшего цикла или switch — break;
2594     Ветка GameEngine8::SWindConfig::WIND_PRESET_BEST
2594       Записывает в WindType значение STW_BestPlus
2594       Выходит из ближайшего цикла или switch — break;
2595     Ветка GameEngine8::SWindConfig::WIND_PRESET_PALM
2595       Записывает в WindType значение STW_Palm
2595       Выходит из ближайшего цикла или switch — break;
2596     Ветка default
2596       Выходит из ближайшего цикла или switch — break;
2597   Операция — ;
2600   Объявляет — TMap<FIntPoint, int32> MaterialMap;
2603   Вызывает StaticMesh->SetAutoComputeLODScreenSize(false)
2604   Вызывает StaticMesh->SetRequiresLODDistanceConversion(false)
2605   Объявляет — bool bCrossfadeLOD = (SpeedTreeImportData->LODType == ILT_PaintedFoliage) || ((SpeedTree.Lods().Count() == 2) && SpeedTree.LastLodIsBillboard());
2609   Цикл — for (uint32 LODIndex = 0; LODIndex < SpeedTree.Lods().Count(); ++LODIndex)
2611     Объявляет — GameEngine8::CLod LOD = SpeedTree.Lods()[LODIndex];
2613     Объявляет — FMeshDescription* MeshDescription = StaticMesh->CreateMeshDescription(LODIndex);
2614     Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
2616     Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
2617     Объявляет — TEdgeAttributesRef<bool> EdgeHardnesses = Attributes.GetEdgeHardnesses();
2618     Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
2619     Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals();
2620     Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents();
2621     Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
2622     Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors();
2623     Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
2626     Вызывает VertexInstanceUVs.SetNumChannels(8)
2628     Цикл — for (uint32 VertexIndex = 0; VertexIndex < LOD.Vertices().Count(); ++VertexIndex)
2630       Объявляет — const GameEngine8::SVertex& Vertex = LOD.Vertices()[VertexIndex];
2631       Объявляет — FVector vPosition = FVector(Vertex.m_vAnchor.x, Vertex.m_vAnchor.y, Vertex.m_vAnchor.z) + FVector(Vertex.m_vOffset.x, Vertex.m_vOffset.y, Vertex.m_vOffset.z);
2632       Объявляет — FVertexID VertexID = MeshDescription->CreateVertex();
2633       Записывает в VertexPositions[VertexID] значение FVector3f(vPosition)
2637     Объявляет — TMap<FIntPoint, FPolygonGroupID> PolygonGroupIDMap;
2638     Вызывает PolygonGroupIDMap.Reserve(LOD.DrawCalls().Count())
2640     Цикл — for (uint32 DrawCallIndex = 0; DrawCallIndex < LOD.DrawCalls().Count(); ++DrawCallIndex)
2642       Объявляет — const GameEngine8::SDrawCall& DrawCall = LOD.DrawCalls()[DrawCallIndex];
2645       Объявляет — FIntPoint MaterialKey(DrawCall.m_uiMaterialIndex, DrawCall.m_eWindGeometryType);
2646       Если (!MaterialMap.Contains(MaterialKey))
2648         Объявляет — ESpeedTreeGeometryType GeomType;
2649         Объявляет — FString GeomString;
2650         Операция — #define HANDLE_WIND_TYPE(a) case GameEngine8::a: GeomType = STG_##a; GeomString = "_"#a; break
2651         Выбор ветви — switch (DrawCall.m_eWindGeometryType)
2653           Вызывает HANDLE_WIND_TYPE(Frond)
2654           Вызывает HANDLE_WIND_TYPE(Leaf)
2655           Вызывает HANDLE_WIND_TYPE(FacingLeaf)
2656           Вызывает HANDLE_WIND_TYPE(Billboard)
2657           Ветка default
2658             Вызывает HANDLE_WIND_TYPE(Branch)
2659         Операция — ;
2661         Объявляет — GameEngine8::CMaterial SpeedTreeMaterial = SpeedTree.Materials()[DrawCall.m_uiMaterialIndex];
2662         Объявляет — FString MaterialName = FString(SpeedTreeMaterial.Name().Data());
2663         Вызывает MaterialName.InsertAt(MaterialName.Len() - 4, GeomString)
2664         Объявляет — UMaterialInterface* Material = CreateSpeedTreeMaterial8(InParent, MaterialName, SpeedTreeMaterial, SpeedTreeImportData, WindType, GeomType, LoadedPackages, bCrossfadeLOD, ImportContext);
2665         Вызывает MaterialMap.Add(MaterialKey, StaticMesh->GetStaticMaterials().Num())
2666         Вызывает StaticMesh->GetStaticMaterials().Add(FStaticMaterial(Material, FName(*MaterialName), FName(*MaterialName)))
2669       Объявляет — const int32 MaterialIndex = MaterialMap[MaterialKey];
2671       Объявляет — const FPolygonGroupID* CurrentPolygonGroupIDPtr = PolygonGroupIDMap.Find(MaterialKey);
2673       Если (!CurrentPolygonGroupIDPtr)
2675         Объявляет — const FPolygonGroupID PolygonGroupID = MeshDescription->CreatePolygonGroup();
2676         Записывает в CurrentPolygonGroupIDPtr значение &PolygonGroupIDMap.Add(MaterialKey, PolygonGroupID)
2677         Записывает в PolygonGroupImportedMaterialSlotNames[PolygonGroupID] значение StaticMesh->GetStaticMaterials()[MaterialIndex].ImportedMaterialSlotName
2680       Объявляет — const FPolygonGroupID CurrentPolygonGroupID = *CurrentPolygonGroupIDPtr;
2682       Объявляет — FMeshSectionInfo Info = StaticMesh->GetSectionInfoMap().Get(LODIndex, DrawCallIndex);
2683       Записывает в Info.MaterialIndex значение MaterialIndex
2684       Вызывает StaticMesh->GetSectionInfoMap().Set(LODIndex, DrawCallIndex, Info)
2686       Объявляет — int32 TriangleCount = DrawCall.m_uiIndexCount / 3;
2687       Цикл — for (int32 TriangleIndex = 0; TriangleIndex < TriangleCount; ++TriangleIndex)
2689         Объявляет — TArray<FVertexInstanceID> CornerVertexInstanceIDs;
2690         Вызывает CornerVertexInstanceIDs.SetNum(3)
2691         Объявляет — FVertexID CornerVertexIDs[3];
2692         Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
2694           Объявляет — int32 VertexIndex = LOD.Indices()[DrawCall.m_uiIndexStart + TriangleIndex * 3 + (2 - Corner)];
2695           Объявляет — const GameEngine8::SVertex& Vertex = LOD.Vertices()[VertexIndex];
2697           Объявляет — FVertexID VertexID(VertexIndex);
2698           Объявляет — const FVertexInstanceID& VertexInstanceID = MeshDescription->CreateVertexInstance(VertexID);
2701           Объявляет — FVector TangentX(Vertex.m_vTangent.x, Vertex.m_vTangent.y, Vertex.m_vTangent.z);
2702           Объявляет — FVector TangentY(-Vertex.m_vBinormal.x, -Vertex.m_vBinormal.y, -Vertex.m_vBinormal.z);
2703           Объявляет — FVector TangentZ(Vertex.m_vNormal.x, Vertex.m_vNormal.y, Vertex.m_vNormal.z);
2705           Записывает в VertexInstanceTangents[VertexInstanceID] значение (FVector3f)TangentX
2706           Записывает в VertexInstanceNormals[VertexInstanceID] значение (FVector3f)TangentZ
2707           Записывает в VertexInstanceBinormalSigns[VertexInstanceID] значение GetBasisDeterminantSign(TangentX.GetSafeNormal(), TangentY.GetSafeNormal(), TangentZ.GetSafeNormal())
2710           Если (DrawCall.m_eWindGeometryType != GameEngine8::Billboard)
2712             Объявляет — uint8 AO = Vertex.m_fAmbientOcclusion * 255.0f;
2713             Записывает в VertexInstanceColors[VertexInstanceID] значение FLinearColor(FColor(AO, AO, AO, Vertex.m_fBlendWeight * 255))
2731           Вызывает VertexInstanceUVs.Set(VertexInstanceID, 0, FVector2f(Vertex.m_vTexCoord.x, Vertex.m_vTexCoord.y))
2734           Вызывает VertexInstanceUVs.Set(VertexInstanceID, 1, FVector2f(Vertex.m_vLightmapTexCoord.x, Vertex.m_vLightmapTexCoord.y))
2736           Если (DrawCall.m_eWindGeometryType == GameEngine8::Billboard)
2738             Вызывает VertexInstanceUVs.Set(VertexInstanceID, 2, FVector2f((Vertex.m_vNormal.z > 0.5f) ? 1.0f : 0.0f, 0.0f))
2740           Иначе
2743             Вызывает VertexInstanceUVs.Set(VertexInstanceID, 2, FVector2f(Vertex.m_vWindBranch.x, Vertex.m_vWindBranch.y))
2746             Объявляет — FVector vLodPosition = FVector(Vertex.m_vAnchor.x, Vertex.m_vAnchor.y, Vertex.m_vAnchor.z) + FVector(Vertex.m_vLodOffset.x, Vertex.m_vLodOffset.y, Vertex.m_vLodOffset.z);
2748             Вызывает VertexInstanceUVs.Set(VertexInstanceID, 3, FVector2f(vLodPosition[0], vLodPosition[1]))
2749             Вызывает VertexInstanceUVs.Set(VertexInstanceID, 4, FVector2f(vLodPosition[2], 0.0f))
2752             Если (DrawCall.m_eWindGeometryType == GameEngine8::Branch)
2755               Вызывает VertexInstanceUVs.Set(VertexInstanceID, 5, FVector2f(0.0f, 0.0f))
2758               Вызывает VertexInstanceUVs.Set(VertexInstanceID, 6, FVector2f(0.0f, 0.0f))
2759               Вызывает VertexInstanceUVs.Set(VertexInstanceID, 4, FVector2f(VertexInstanceUVs.Get(VertexInstanceID, 4).X, Vertex.m_fBlendWeight))
2762               Вызывает VertexInstanceUVs.Set(VertexInstanceID, 7, FVector2f(0.0f, 0.0f))
2764             Иначе
2764               Если (DrawCall.m_eWindGeometryType == GameEngine8::Frond)
2767                 Вызывает VertexInstanceUVs.Set(VertexInstanceID, 5, FVector2f(Vertex.m_vWindNonBranch.x, Vertex.m_vWindNonBranch.y))
2768                 Вызывает VertexInstanceUVs.Set(VertexInstanceID, 6, FVector2f(Vertex.m_vWindNonBranch.z, 0.0f))
2771                 Вызывает VertexInstanceUVs.Set(VertexInstanceID, 7, FVector2f(0.0f, 0.0f))
2773               Иначе
2773                 Если (DrawCall.m_eWindGeometryType == GameEngine8::Leaf || DrawCall.m_eWindGeometryType == GameEngine8::FacingLeaf)
2776                   Вызывает VertexInstanceUVs.Set(VertexInstanceID, 4, FVector2f(VertexInstanceUVs.Get(VertexInstanceID, 4).X, Vertex.m_vAnchor.x))
2777                   Вызывает VertexInstanceUVs.Set(VertexInstanceID, 5, FVector2f(Vertex.m_vAnchor.y, Vertex.m_vAnchor.z))
2780                   Вызывает VertexInstanceUVs.Set(VertexInstanceID, 6, FVector2f(Vertex.m_vWindNonBranch.x, Vertex.m_vWindNonBranch.y))
2781                   Вызывает VertexInstanceUVs.Set(VertexInstanceID, 7, FVector2f(Vertex.m_vWindNonBranch.z, (Vertex.m_bWindLeaf2Flag ? 1.0f : 0.0f)))
2784           Записывает в CornerVertexInstanceIDs[Corner] значение VertexInstanceID
2785           Записывает в CornerVertexIDs[Corner] значение VertexID
2789         Вызывает MeshDescription->CreatePolygon(CurrentPolygonGroupID, CornerVertexInstanceIDs)
2794     Вызывает StaticMesh->CommitMeshDescription(LODIndex)
2798   Если (OldMaterials.Num() == StaticMesh->GetStaticMaterials().Num())
2800     Вызывает StaticMesh->SetStaticMaterials(OldMaterials)
2804   Вызывает StaticMesh->SetImportVersion(EImportStaticMeshVersion::LastVersion)
2805   Вызывает StaticMesh->Build()
2808   Если (SpeedTreeImportData->IncludeCollision)
2810     Вызывает MakeBodyFromCollisionObjects8(StaticMesh, SpeedTree.CollisionObjects())
2812   Иначе
2814     Вызывает StaticMesh->CreateBodySetup()
2815     Вызывает StaticMesh->GetBodySetup()->RemoveSimpleCollision()
2816     Вызывает StaticMesh->GetBodySetup()->ClearPhysicsMeshes()
2817     Вызывает StaticMesh->GetBodySetup()->InvalidatePhysicsData()
2818     Вызывает RefreshCollisionChange(*StaticMesh)
2822 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, StaticMesh)
2824 Возвращает StaticMesh
```

<a id="sym-181305"></a>

## USpeedTreeImportFactory::FactoryCreateBinary9

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 2827 · function

```
UObject * USpeedTreeImportFactory::FactoryCreateBinary9(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 2827–3115

```
2829 Если (InParent == nullptr)
2831   Возвращает nullptr
2834 Вызывает GEditor->SelectNone(false, false)
2835 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, InParent, InName, Type)
2837 Объявляет — FString MeshName = ObjectTools::SanitizeObjectName(InName.ToString());
2838 Объявляет — FString BasePackageName = FPackageName::GetLongPackagePath(InParent->GetOutermost()->GetName()) / MeshName;
2839 Записывает в BasePackageName значение UPackageTools::SanitizePackageName(BasePackageName)
2841 Объявляет — UStaticMesh* ExistingMesh = nullptr;
2842 Объявляет — UPackage* Package = nullptr;
2845 Объявляет — FString ObjectPath = BasePackageName + TEXT(".") + MeshName;
2846 Записывает в ExistingMesh значение LoadObject<UStaticMesh>(nullptr, *ObjectPath, nullptr, LOAD_Quiet | LOAD_NoWarn)
2849 Если (ExistingMesh)
2851   Записывает в Package значение ExistingMesh->GetOutermost()
2853 Иначе
2855   Объявляет — const FString Suffix(TEXT(""));
2857   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
2858   Объявляет — FString FinalPackageName;
2859   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(BasePackageName, Suffix, FinalPackageName, MeshName)
2861   Записывает в Package значение CreatePackage(*FinalPackageName)
2864 Объявляет — USpeedTreeImportData* ExistingImportData = nullptr;
2865 Если (ExistingMesh)
2868   Записывает в ExistingImportData значение Cast<USpeedTreeImportData>(ExistingMesh->GetAssetImportData())
2871 Объявляет — UStaticMesh* StaticMesh = nullptr;
2873 Объявляет — GameEngine9::CTree SpeedTree;
2874 Если (!SpeedTree.LoadFromData(Buffer, BufferEnd - Buffer))
2876   Вызывает UE_LOGF(LogSpeedTreeImport, Error, "Not a SpeedTree file")
2878 Иначе
2880   Вызывает LoadedPackages.Empty()
2882   Объявляет — FSpeedTreeImportContext ImportContext;
2885   Объявляет — TArray<FStaticMaterial> OldMaterials;
2886   Объявляет — FGlobalComponentReregisterContext RecreateComponents;
2887   Если (ExistingMesh)
2889     Записывает в OldMaterials значение UE::SpeedTreeImporter::Private::ClearOutOldMesh(*ExistingMesh)
2890     Записывает в StaticMesh значение ExistingMesh
2892   Иначе
2894     Записывает в StaticMesh значение NewObject<UStaticMesh>(Package, FName(*MeshName), Flags | RF_Public)
2898   Если (StaticMesh->GetAssetImportData() == nullptr || !StaticMesh->GetAssetImportData()->IsA(USpeedTreeImportData::StaticClass()))
2900     Вызывает StaticMesh->SetAssetImportData(NewObject<USpeedTreeImportData>(StaticMesh, NAME_None))
2902   Вызывает StaticMesh->GetAssetImportData()->Update(UFactory::GetCurrentFilename())
2905   Вызывает StaticMesh->GetSectionInfoMap().Clear()
2906   Вызывает StaticMesh->GetStaticMaterials().Empty()
2907   Если (StaticMesh->GetNumSourceModels() != SpeedTree.Lods().Count())
2909     Вызывает StaticMesh->SetNumSourceModels(0)
2910     Объявляет — float Denominator = 1.0f / FMath::Max(1.0f, SpeedTree.Lods().Count() - 1.0f);
2912     Цикл — for (uint32 LODIndex = 0; LODIndex < SpeedTree.Lods().Count(); ++LODIndex)
2914       Объявляет — FStaticMeshSourceModel& LODModel = StaticMesh->AddSourceModel();
2915       Записывает в LODModel.BuildSettings.SrcLightmapIndex значение 1
2916       Записывает в LODModel.BuildSettings.DstLightmapIndex значение 1
2917       Записывает в LODModel.BuildSettings.bRecomputeNormals значение false
2918       Записывает в LODModel.BuildSettings.bRecomputeTangents значение false
2919       Записывает в LODModel.BuildSettings.bRemoveDegenerates значение true
2920       Записывает в LODModel.BuildSettings.bUseHighPrecisionTangentBasis значение false
2921       Записывает в LODModel.BuildSettings.bUseFullPrecisionUVs значение false
2922       Записывает в LODModel.BuildSettings.bGenerateLightmapUVs значение false
2923       Записывает в LODModel.ScreenSize значение FMath::Lerp(1.0f, 0.25f, LODIndex * Denominator)
2928   Объявляет — TMap<int32, int32> MaterialMap;
2931   Вызывает StaticMesh->SetAutoComputeLODScreenSize(false)
2932   Вызывает StaticMesh->SetRequiresLODDistanceConversion(false)
2935   Объявляет — bool bHasBranch2Data = SpeedTree.Wind().DoBranch2( );
2936   Объявляет — bool bHasFacingData = false;
2937   Цикл — for (uint32 LODIndex = 0; LODIndex < SpeedTree.Lods().Count(); ++LODIndex)
2939     Объявляет — GameEngine9::CLod LOD = SpeedTree.Lods()[LODIndex];
2940     Цикл — for (uint32 DrawCallIndex = 0; DrawCallIndex < LOD.DrawCalls().Count(); ++DrawCallIndex)
2942       Объявляет — const GameEngine9::SDrawCall& DrawCall = LOD.DrawCalls()[DrawCallIndex];
2943       Обновляет bHasFacingData операцией |= с DrawCall.m_bContainsFacingGeometry
2947   Объявляет — uint32 NumUVs = 4;
2948   Если (bHasBranch2Data)
2950     Обновляет NumUVs операцией += с 2
2952   Если (bHasFacingData)
2954     Обновляет NumUVs операцией += с 2
2958   Вызывает StaticMesh->SetLightingGuid()
2959   Вызывает StaticMesh->SetLightMapResolution(SpeedTree.LightmapSize())
2960   Вызывает StaticMesh->SetLightMapCoordinateIndex(3)
2963   Цикл — for (uint32 LODIndex = 0; LODIndex < SpeedTree.Lods().Count(); ++LODIndex)
2965     Объявляет — GameEngine9::CLod LOD = SpeedTree.Lods()[LODIndex];
2967     Объявляет — FMeshDescription* MeshDescription = StaticMesh->CreateMeshDescription(LODIndex);
2968     Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
2970     Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
2971     Объявляет — TEdgeAttributesRef<bool> EdgeHardnesses = Attributes.GetEdgeHardnesses();
2972     Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
2973     Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals();
2974     Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents();
2975     Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
2976     Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors();
2977     Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
2979     Вызывает VertexInstanceUVs.SetNumChannels(NumUVs)
2981     Цикл — for (int32 MatIndex = 0; MatIndex < StaticMesh->GetStaticMaterials().Num(); ++MatIndex)
2983       Объявляет — const FPolygonGroupID& PolygonGroupID = MeshDescription->CreatePolygonGroup();
2984       Записывает в PolygonGroupImportedMaterialSlotNames[PolygonGroupID] значение StaticMesh->GetStaticMaterials()[MatIndex].ImportedMaterialSlotName
2987     Цикл — for (uint32 VertexIndex = 0; VertexIndex < LOD.Vertices().Count(); ++VertexIndex)
2989       Объявляет — const GameEngine9::SVertex& Vertex = LOD.Vertices()[VertexIndex];
2990       Объявляет — FVector vPosition = FVector(Vertex.m_vAnchor.x, Vertex.m_vAnchor.y, Vertex.m_vAnchor.z) + FVector(Vertex.m_vOffset.x, Vertex.m_vOffset.y, Vertex.m_vOffset.z);
2991       Объявляет — FVertexID VertexID = MeshDescription->CreateVertex();
2992       Записывает в VertexPositions[VertexID] значение FVector3f(vPosition)
2995     Цикл — for (uint32 DrawCallIndex = 0; DrawCallIndex < LOD.DrawCalls().Count(); ++DrawCallIndex)
2997       Объявляет — const GameEngine9::SDrawCall& DrawCall = LOD.DrawCalls()[DrawCallIndex];
3000       Если (!MaterialMap.Contains(DrawCall.m_uiMaterialIndex))
3003         Объявляет — bool bBillboard = (SpeedTree.BillboardInfo().LastLodIsBillboard() && (LODIndex == (SpeedTree.Lods().Count() - 1)));
3004         Объявляет — UMaterialInterface* Template = (bBillboard ? TemplateBillboardMaterial : TemplateMaterial);
3006         Объявляет — GameEngine9::CMaterial SpeedTreeMaterial = SpeedTree.Materials()[DrawCall.m_uiMaterialIndex];
3007         Объявляет — FString MaterialName = FString(SpeedTreeMaterial.Name().Data());
3008         Объявляет — UMaterialInterface* Material = CreateSpeedTreeMaterial9(InParent, MaterialName, SpeedTreeMaterial, Template, SpeedTree.Wind(), bHasFacingData, SpeedTree.BillboardInfo().SideViewCount(), LoadedPackages, ImportContext);
3009         Вызывает MaterialMap.Add(DrawCall.m_uiMaterialIndex, StaticMesh->GetStaticMaterials().Num())
3010         Объявляет — int32 AddedMaterialIndex = StaticMesh->GetStaticMaterials().Add(FStaticMaterial(Material, FName(*MaterialName), FName(*MaterialName)));
3011         Объявляет — const FPolygonGroupID& PolygonGroupID = MeshDescription->CreatePolygonGroup();
3012         Записывает в PolygonGroupImportedMaterialSlotNames[PolygonGroupID] значение StaticMesh->GetStaticMaterials()[AddedMaterialIndex].ImportedMaterialSlotName
3014       Объявляет — const int32 MaterialIndex = MaterialMap[DrawCall.m_uiMaterialIndex];
3015       Объявляет — const FPolygonGroupID CurrentPolygonGroupID(MaterialIndex);
3017       Объявляет — FMeshSectionInfo Info = StaticMesh->GetSectionInfoMap().Get(LODIndex, DrawCallIndex);
3018       Записывает в Info.MaterialIndex значение MaterialIndex
3019       Вызывает StaticMesh->GetSectionInfoMap().Set(LODIndex, DrawCallIndex, Info)
3021       Объявляет — int32 TriangleCount = DrawCall.m_uiIndexCount / 3;
3022       Цикл — for (int32 TriangleIndex = 0; TriangleIndex < TriangleCount; ++TriangleIndex)
3024         Объявляет — TArray<FVertexInstanceID> CornerVertexInstanceIDs;
3025         Вызывает CornerVertexInstanceIDs.SetNum(3)
3026         Объявляет — FVertexID CornerVertexIDs[3];
3027         Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
3029           Объявляет — int32 VertexIndex = LOD.Indices()[DrawCall.m_uiIndexStart + TriangleIndex * 3 + (2 - Corner)];
3030           Объявляет — const GameEngine9::SVertex& Vertex = LOD.Vertices()[VertexIndex];
3032           Объявляет — FVertexID VertexID(VertexIndex);
3033           Объявляет — const FVertexInstanceID& VertexInstanceID = MeshDescription->CreateVertexInstance(VertexID);
3034           Записывает в CornerVertexInstanceIDs[Corner] значение VertexInstanceID
3035           Записывает в CornerVertexIDs[Corner] значение VertexID
3038           Объявляет — FVector TangentX(Vertex.m_vTangent.x, Vertex.m_vTangent.y, Vertex.m_vTangent.z);
3039           Объявляет — FVector TangentY(-Vertex.m_vBinormal.x, -Vertex.m_vBinormal.y, -Vertex.m_vBinormal.z);
3040           Объявляет — FVector TangentZ(Vertex.m_vNormal.x, Vertex.m_vNormal.y, Vertex.m_vNormal.z);
3042           Записывает в VertexInstanceTangents[VertexInstanceID] значение (FVector3f)TangentX
3043           Записывает в VertexInstanceNormals[VertexInstanceID] значение (FVector3f)TangentZ
3044           Записывает в VertexInstanceBinormalSigns[VertexInstanceID] значение GetBasisDeterminantSign(TangentX.GetSafeNormal(), TangentY.GetSafeNormal(), TangentZ.GetSafeNormal())
3047           Записывает в VertexInstanceColors[VertexInstanceID] значение FVector4f(FLinearColor(FColor(Vertex.m_vColor.x * 255, Vertex.m_vColor.y * 255, Vertex.m_vColor.z * 255, Vertex.m_fBlendWeight * 255)))
3064           Объявляет — int32 CurrentUV = 0;
3065           Вызывает VertexInstanceUVs.Set(VertexInstanceID, CurrentUV++, FVector2f(Vertex.m_vTexCoord.x, Vertex.m_vTexCoord.y))
3068           Вызывает VertexInstanceUVs.Set(VertexInstanceID, CurrentUV++, FVector2f(Vertex.m_vBranchWind1.x, Vertex.m_vBranchWind1.y))
3069           Вызывает VertexInstanceUVs.Set(VertexInstanceID, CurrentUV++, FVector2f(Vertex.m_vBranchWind1.z, Vertex.m_fRippleWeight))
3072           Вызывает VertexInstanceUVs.Set(VertexInstanceID, CurrentUV++, FVector2f(Vertex.m_vLightmapTexCoord.x, Vertex.m_vLightmapTexCoord.y))
3075           Если (bHasBranch2Data)
3077             Вызывает VertexInstanceUVs.Set(VertexInstanceID, CurrentUV++, FVector2f(Vertex.m_vBranchWind2.x, Vertex.m_vBranchWind2.y))
3078             Вызывает VertexInstanceUVs.Set(VertexInstanceID, CurrentUV++, FVector2f(Vertex.m_vBranchWind2.z, 0.0f))
3082           Если (bHasFacingData)
3084             Вызывает VertexInstanceUVs.Set(VertexInstanceID, CurrentUV++, FVector2f(Vertex.m_vAnchor.x, Vertex.m_vAnchor.y))
3085             Вызывает VertexInstanceUVs.Set(VertexInstanceID, CurrentUV++, FVector2f(Vertex.m_vAnchor.z, Vertex.m_bCameraFacing ? 1.0f : 0.0f))
3090         Вызывает MeshDescription->CreatePolygon(CurrentPolygonGroupID, CornerVertexInstanceIDs)
3095     Вызывает StaticMesh->CommitMeshDescription(LODIndex)
3099   Если (OldMaterials.Num() == StaticMesh->GetStaticMaterials().Num())
3101     Вызывает StaticMesh->SetStaticMaterials(OldMaterials)
3105   Вызывает StaticMesh->SetImportVersion(EImportStaticMeshVersion::LastVersion)
3106   Вызывает StaticMesh->Build()
3109   Вызывает MakeBodyFromCollisionObjects9(StaticMesh, SpeedTree.CollisionObjects())
3112 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, StaticMesh)
3114 Возвращает StaticMesh
```

<a id="sym-181306"></a>

## USpeedTreeImportFactory::GetAutomatedImportOptions

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 3117 · function

```
USpeedTreeImportData * USpeedTreeImportFactory::GetAutomatedImportOptions(USpeedTreeImportData * ExistingImportData) const
```

AST · строки 3117–3135

```
3119 Если (AssetImportTask)
3121   Если (USpeedTreeImportData* Options = Cast<USpeedTreeImportData>(AssetImportTask->Options))
3123     Возвращает Options
3127 Если (ExistingImportData)
3129   Возвращает ExistingImportData
3132 Объявляет — USpeedTreeImportData* Options = NewObject<USpeedTreeImportData>(GetTransientPackage(), NAME_None);
3133 Вызывает Options->LoadConfig()
3134 Возвращает Options
```

<a id="sym-181307"></a>

## USpeedTreeImportFactory::FactoryCreateBinary

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImportFactory.cpp, строка 3137 · function

```
UObject * USpeedTreeImportFactory::FactoryCreateBinary(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 3137–3149

```
3139 Если (FCString::Stricmp(Type, TEXT("ST9")) == 0)
3141   Возвращает FactoryCreateBinary9(InClass, InParent, InName, Flags, Context, Type, Buffer, BufferEnd, Warn, bOutOperationCanceled)
3143 Иначе
3143   Если (FCString::Stricmp(Type, TEXT("ST")) == 0)
3145     Возвращает FactoryCreateBinary8(InClass, InParent, InName, Flags, Context, Type, Buffer, BufferEnd, Warn, bOutOperationCanceled)
3148 Возвращает FactoryCreateBinary7(InClass, InParent, InName, Flags, Context, Type, Buffer, BufferEnd, Warn, bOutOperationCanceled)
```

<a id="sym-181308"></a>

## FSpeedTreeImporterModule::StartupModule

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImporterModule.cpp, строка 16 · function

```
void FSpeedTreeImporterModule::StartupModule()
```

AST · строки 16–20

```
18 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
19 Вызывает PropertyModule.RegisterCustomClassLayout(USpeedTreeImportData::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FSpeedTreeImportDataDetails::MakeInstance))
```

<a id="sym-181309"></a>

## FSpeedTreeImporterModule::ShutdownModule

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImporterModule.cpp, строка 23 · function

```
void FSpeedTreeImporterModule::ShutdownModule()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-181310"></a>

## IMPLEMENT_MODULE

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Private/SpeedTreeImporterModule.cpp, строка 29 · prototype

```
IMPLEMENT_MODULE(FSpeedTreeImporterModule,SpeedTreeImporter)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-181311"></a>

## ISpeedTreeImporter::Get

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Public/ISpeedTreeImporter.h, строка 22 · function

```
ISpeedTreeImporter & ISpeedTreeImporter::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked<ISpeedTreeImporter>("SpeedTreeImporter")
```

<a id="sym-181312"></a>

## ISpeedTreeImporter::IsAvailable

Plugins/Editor/SpeedTreeImporter/Source/SpeedTreeImporter/Public/ISpeedTreeImporter.h, строка 32 · function

```
bool ISpeedTreeImporter::IsAvailable()
```

AST · строки 32–35

```
34 Возвращает FModuleManager::Get().IsModuleLoaded("SpeedTreeImporter")
```

<a id="sym-181313"></a>

## FStaticMeshEditorModelingCommands::FStaticMeshEditorModelingCommands

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingCommands.cpp, строка 9 · function

```
FStaticMeshEditorModelingCommands::FStaticMeshEditorModelingCommands()
```

AST · строки 9–11

```
10 Инициализирует — : TCommands<FStaticMeshEditorModelingCommands>(TEXT("MeshModelingTools"), NSLOCTEXT("Contexts", "MeshModelingTools", "Static Mesh Editor - Modeling Tools"), NAME_None, FAppStyle::GetAppStyleSetName())
11 Пустое тело функции.
```

<a id="sym-181314"></a>

## FStaticMeshEditorModelingCommands::RegisterCommands

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingCommands.cpp, строка 13 · function

```
void FStaticMeshEditorModelingCommands::RegisterCommands()
```

AST · строки 13–16

```
15 Вызывает UI_COMMAND(ToggleStaticMeshEditorModelingMode, "Enable Mesh Modeling Tools", "Toggles Mesh Modeling Tools on or off.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-181315"></a>

## FStaticMeshEditorModelingCommands::Get

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingCommands.cpp, строка 18 · function

```
const FStaticMeshEditorModelingCommands & FStaticMeshEditorModelingCommands::Get()
```

Границы Ctags · строки 18–21

```
20 Возвращает TCommands<FStaticMeshEditorModelingCommands>::Get()
```

<a id="sym-181316"></a>

## FStaticMeshEditorModelingCommands::FStaticMeshEditorModelingCommands

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingCommands.h, строка 10 · prototype

```
FStaticMeshEditorModelingCommands::FStaticMeshEditorModelingCommands()
```

[Разбор связанной реализации](symbols-0182.md#sym-181313)

<a id="sym-181317"></a>

## FStaticMeshEditorModelingCommands::RegisterCommands

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingCommands.h, строка 11 · prototype

```
void FStaticMeshEditorModelingCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0182.md#sym-181314)

<a id="sym-181318"></a>

## FStaticMeshEditorModelingCommands::Get

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingCommands.h, строка 12 · prototype

```
const FStaticMeshEditorModelingCommands & FStaticMeshEditorModelingCommands::Get()
```

[Разбор связанной реализации](symbols-0182.md#sym-181315)

<a id="sym-181319"></a>

## UStaticMeshEditorModelingMode::UStaticMeshEditorModelingMode

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingMode.cpp, строка 19 · function

```
UStaticMeshEditorModelingMode::UStaticMeshEditorModelingMode()
```

AST · строки 19–22

```
21 Записывает в Info значение FEditorModeInfo(Id, LOCTEXT("StaticMeshEditorModelingMode", "Modeling"), FSlateIcon("ModelingToolsStyle", "LevelEditor.ModelingToolsMode"), false)
```

<a id="sym-181320"></a>

## UStaticMeshEditorModelingMode::Enter

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingMode.cpp, строка 24 · function

```
void UStaticMeshEditorModelingMode::Enter()
```

AST · строки 24–40

```
26 Вызывает UEdMode::Enter()
28 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UStaticMeshComponentToolTargetFactory>(GetToolManager()))
30 Объявляет — const FModelingToolsManagerCommands& ToolManagerCommands = FModelingToolsManagerCommands::Get();
32 Объявляет — const UModelingToolsEditorModeSettings* ModelingModeSettings = GetDefault<UModelingToolsEditorModeSettings>();
34 Объявляет — UGenerateStaticMeshLODAssetToolBuilder* GenerateStaticMeshLODAssetToolBuilder = NewObject<UGenerateStaticMeshLODAssetToolBuilder>();
35 Записывает в GenerateStaticMeshLODAssetToolBuilder->bUseAssetEditorMode значение true
36 Записывает в GenerateStaticMeshLODAssetToolBuilder->bInRestrictiveMode значение ModelingModeSettings->InRestrictiveMode()
37 Вызывает RegisterTool(ToolManagerCommands.BeginGenerateStaticMeshLODAssetTool, TEXT("BeginGenerateStaticMeshLODAssetTool"), GenerateStaticMeshLODAssetToolBuilder)
38 Вызывает RegisterTool(ToolManagerCommands.BeginLODManagerTool, TEXT("BeginLODManagerTool"), NewObject<ULODManagerToolBuilder>())
39 Вызывает RegisterTool(ToolManagerCommands.BeginMeshInspectorTool, TEXT("BeginMeshInspectorTool"), NewObject<UMeshInspectorToolBuilder>())
```

<a id="sym-181321"></a>

## UStaticMeshEditorModelingMode::OnRequestClose

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingMode.cpp, строка 42 · function

```
bool UStaticMeshEditorModelingMode::OnRequestClose()
```

AST · строки 42–81

```
44 Объявляет — bool bAllowClose = true;
46 Если (GetInteractiveToolsContext()->HasActiveTool())
48   Объявляет — UInteractiveToolsContext* ITC = GetInteractiveToolsContext();
50   Если (GetInteractiveToolsContext()->CanAcceptActiveTool())
52     Объявляет — EAppReturnType::Type YesNoCancelReply = FMessageDialog::Open( EAppMsgType::YesNoCancel, LOCTEXT("ShouldApplyModelingTool", "Would you like to Accept the current modeling tool changes?") );
57     Выбор ветви — switch (YesNoCancelReply)
59       Ветка EAppReturnType::Yes
60         Вызывает ITC->DeactivateAllActiveTools(EToolShutdownType::Accept)
61         Записывает в bAllowClose значение true
62         Выходит из ближайшего цикла или switch — break;
63       Ветка EAppReturnType::No
64         Вызывает ITC->DeactivateAllActiveTools(EToolShutdownType::Cancel)
65         Записывает в bAllowClose значение true
66         Выходит из ближайшего цикла или switch — break;
67       Ветка EAppReturnType::Cancel
68         Записывает в bAllowClose значение false
69         Выходит из ближайшего цикла или switch — break;
72   Иначе
75     Вызывает ITC->DeactivateAllActiveTools(EToolShutdownType::Cancel)
76     Записывает в bAllowClose значение true
80 Возвращает bAllowClose
```

<a id="sym-181322"></a>

## UStaticMeshEditorModelingMode::UsesToolkits

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingMode.cpp, строка 83 · function

```
bool UStaticMeshEditorModelingMode::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 83–86

```
85 Возвращает true
```

<a id="sym-181323"></a>

## UStaticMeshEditorModelingMode::CreateToolkit

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingMode.cpp, строка 88 · function

```
void UStaticMeshEditorModelingMode::CreateToolkit()
```

AST · строки 88–91

```
90 Записывает в Toolkit значение MakeShareable(new FStaticMeshEditorModelingToolkit)
```

<a id="sym-181324"></a>

## FStaticMeshEditorModelingModule::StartupModule

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingModule.cpp, строка 13 · function

```
void FStaticMeshEditorModelingModule::StartupModule()
```

AST · строки 13–39

```
16 Вызывает FStaticMeshEditorModelingCommands::Register()
18 Вызывает UToolMenus::RegisterStartupCallback( FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FStaticMeshEditorModelingModule::RegisterMenusAndToolbars))
21 Объявляет — IStaticMeshEditorModule& StaticMeshEditorModule = FModuleManager::LoadModuleChecked<IStaticMeshEditorModule>("StaticMeshEditor");
22 Объявляет — TArray<IStaticMeshEditorModule::FStaticMeshEditorToolbarExtender>& ToolbarExtenders = StaticMeshEditorModule.GetAllStaticMeshEditorToolbarExtenders();
25 Объявляет — auto ExtendStaticMeshEditorToolbar = [this](const TSharedRef<FUICommandList> InCommandList, TSharedRef<IStaticMeshEditor> Editor) -> TSharedRef<FExtender> { TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender); TWeakPtr<IStaticMeshEditor> Ptr(Editor); InCommandList->MapAction(FStaticMeshEditorModelingCommands::Get().ToggleStaticMeshEditorModelingMode, FExecuteAction::CreateRaw(this, &FStaticMeshEditorModelingModule::OnToggleStaticMeshEditorModelingMode, Ptr), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FStaticMeshEditorModelingModule::IsStaticMeshEditorModelingModeActive, Ptr)); return ToolbarExtender.ToSharedRef(); };
38 Вызывает ToolbarExtenders.Add(IStaticMeshEditorModule::FStaticMeshEditorToolbarExtender::CreateLambda(ExtendStaticMeshEditorToolbar))
```

<a id="sym-181325"></a>

## FStaticMeshEditorModelingModule::StartupModule::__anon53c126ac0102

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingModule.cpp, строка 26 · function

```
TSharedRef<FExtender> FStaticMeshEditorModelingModule::StartupModule::__anon53c126ac0102(const TSharedRef<FUICommandList> InCommandList, TSharedRef<IStaticMeshEditor> Editor)
```

Лямбда AST · строки 26–36

```
25 Захват лямбды — [this]
27 Объявляет — TSharedPtr<FExtender> ToolbarExtender = MakeShareable(new FExtender);
28 Объявляет — TWeakPtr<IStaticMeshEditor> Ptr(Editor);
30 Вызывает InCommandList->MapAction(FStaticMeshEditorModelingCommands::Get().ToggleStaticMeshEditorModelingMode, FExecuteAction::CreateRaw(this, &FStaticMeshEditorModelingModule::OnToggleStaticMeshEditorModelingMode, Ptr), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FStaticMeshEditorModelingModule::IsStaticMeshEditorModelingModeActive, Ptr))
35 Возвращает ToolbarExtender.ToSharedRef()
```

<a id="sym-181326"></a>

## FStaticMeshEditorModelingModule::ShutdownModule

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingModule.cpp, строка 42 · function

```
void FStaticMeshEditorModelingModule::ShutdownModule()
```

AST · строки 42–46

```
44 Вызывает UToolMenus::UnregisterOwner(this)
45 Вызывает FStaticMeshEditorModelingCommands::Unregister()
```

<a id="sym-181327"></a>

## FStaticMeshEditorModelingModule::IsStaticMeshEditorModelingModeActive

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingModule.cpp, строка 48 · function

```
bool FStaticMeshEditorModelingModule::IsStaticMeshEditorModelingModeActive(TWeakPtr<IStaticMeshEditor> InEditor) const
```

AST · строки 48–52

```
50 Объявляет — TSharedPtr<IStaticMeshEditor> PinnedEditor = InEditor.Pin();
51 Возвращает PinnedEditor.IsValid() && PinnedEditor->GetEditorModeManager().IsModeActive(UStaticMeshEditorModelingMode::Id)
```

<a id="sym-181328"></a>

## FStaticMeshEditorModelingModule::OnToggleStaticMeshEditorModelingMode

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingModule.cpp, строка 55 · function

```
void FStaticMeshEditorModelingModule::OnToggleStaticMeshEditorModelingMode(TWeakPtr<IStaticMeshEditor> InEditor)
```

AST · строки 55–69

```
57 Объявляет — TSharedPtr<IStaticMeshEditor> PinnedEditor = InEditor.Pin();
58 Если (PinnedEditor.IsValid())
60   Если (!IsStaticMeshEditorModelingModeActive(InEditor))
62     Вызывает PinnedEditor->GetEditorModeManager().ActivateMode(UStaticMeshEditorModelingMode::Id, true)
64   Иначе
66     Вызывает PinnedEditor->GetEditorModeManager().ActivateDefaultMode()
```

<a id="sym-181329"></a>

## FStaticMeshEditorModelingModule::RegisterMenusAndToolbars

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingModule.cpp, строка 71 · function

```
void FStaticMeshEditorModelingModule::RegisterMenusAndToolbars()
```

AST · строки 71–88

```
73 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
75 Объявляет — UToolMenu* Toolbar = UToolMenus::Get()->ExtendMenu("AssetEditor.StaticMeshEditor.ToolBar");
78 Объявляет — FToolMenuSection& Section = Toolbar->FindOrAddSection("StaticMesh");
79 Вызывает Section.AddDynamicEntry("ToggleStaticMeshEditorModelingMode", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { InSection.AddEntry(FToolMenuEntry::InitToolBarButton( FStaticMeshEditorModelingCommands::Get().ToggleStaticMeshEditorModelingMode, LOCTEXT("StaticMeshEditorModelingMode", "Modeling Tools"), LOCTEXT("StaticMeshEditorModelingModeTooltip", "Opens the Modeling Tools palette that provides selected mesh modification tools."), FSlateIcon("ModelingToolsStyle", "LevelEditor.ModelingToolsMode"))); }))
```

<a id="sym-181330"></a>

## FStaticMeshEditorModelingModule::RegisterMenusAndToolbars::__anon53c126ac0202

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingModule.cpp, строка 80 · function

```
FStaticMeshEditorModelingModule::RegisterMenusAndToolbars::__anon53c126ac0202(FToolMenuSection& InSection)
```

Лямбда AST · строки 80–86

```
79 Захват лямбды — [this]
81 Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton( FStaticMeshEditorModelingCommands::Get().ToggleStaticMeshEditorModelingMode, LOCTEXT("StaticMeshEditorModelingMode", "Modeling Tools"), LOCTEXT("StaticMeshEditorModelingModeTooltip", "Opens the Modeling Tools palette that provides selected mesh modification tools."), FSlateIcon("ModelingToolsStyle", "LevelEditor.ModelingToolsMode")))
```

<a id="sym-181331"></a>

## FStaticMeshEditorModelingToolkit::Init

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 22 · function

```
void FStaticMeshEditorModelingToolkit::Init(const TSharedPtr<IToolkitHost> & InToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

AST · строки 22–165

```
26 Записывает в ModeWarningArea значение SNew(STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.15f, 0.15f)))
30 Вызывает ModeWarningArea->SetText(FText::GetEmpty())
31 Вызывает ModeWarningArea->SetVisibility(EVisibility::Collapsed)
33 Записывает в ModeHeaderArea значение SNew(STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 12))
36 Вызывает ModeHeaderArea->SetText(LOCTEXT("SelectToolLabel", "Select a Tool from the Toolbar"))
37 Вызывает ModeHeaderArea->SetJustification(ETextJustify::Center)
39 Записывает в ToolWarningArea значение SNew(STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.15f, 0.15f)))
43 Вызывает ToolWarningArea->SetText(FText::GetEmpty())
45 Операция — SAssignNew(ToolkitWidget, SBorder) .HAlign(HAlign_Fill) .Padding(4) [ SNew(SVerticalBox) + SVerticalBox::Slot().AutoHeight().HAlign(HAlign_Fill).Padding(5) [ ModeWarningArea->AsShared() ] + SVerticalBox::Slot().AutoHeight().HAlign(HAlign_Fill).Padding(5) [ ModeHeaderArea->AsShared() ] + SVerticalBox::Slot().AutoHeight().HAlign(HAlign_Fill).Padding(5) [ ToolWarningArea->AsShared() ] + SVerticalBox::Slot().FillHeight(1.f).HAlign(HAlign_Fill) [ SAssignNew(ToolDetailsContainer, SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) ] ]
70 Вызывает FModeToolkit::Init(InToolkitHost, InOwningMode)
72 Вызывает ToolDetailsContainer->SetContent(DetailsView.ToSharedRef())
74 Вызывает ClearNotification()
75 Вызывает ClearWarning()
77 Записывает в ActiveToolName значение FText::GetEmpty()
78 Записывает в ActiveToolMessage значение FText::GetEmpty()
80 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->OnToolNotificationMessage.AddSP(this, &FStaticMeshEditorModelingToolkit::PostNotification)
81 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->OnToolWarningMessage.AddSP(this, &FStaticMeshEditorModelingToolkit::PostWarning)
85 Операция — SAssignNew(ViewportOverlayWidget, SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .Padding(FMargin(0.0f, 0.0f, 0.f, 15.f)) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("EditorViewport.OverlayBrush")) .Padding(8.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SImage) .Image_Lambda([this] () { return ActiveToolIcon; }) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(STextBlock) .Text(this, &FStaticMeshEditorModelingToolkit::GetActiveToolDisplayName) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0, 0.f, 2.f, 0.f)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .Text(LOCTEXT("OverlayAccept", "Accept")) .ToolTipText(LOCTEXT("OverlayAcceptTooltip", "Accept/Commit the results of the active Tool [Enter]")) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->CanAcceptActiveTool(); }) .Visibility_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed; }) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0, 0.f, 0.f, 0.f)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .Text(LOCTEXT("OverlayCancel", "Cancel")) .ToolTipText(LOCTEXT("OverlayCancelTooltip", "Cancel the active Tool [Esc]")) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCancelActiveTool(); }) .Visibility_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed; }) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0, 0.f, 0.f, 0.f)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .Text(LOCTEXT("OverlayComplete", "Complete")) .ToolTipText(LOCTEXT("OverlayCompleteTooltip", "Exit the active Tool [Enter]")) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCompleteActiveTool(); }) .Visibility_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCompleteActiveTool() ? EVisibility::Visible : EVisibility::Collapsed; }) ] ] ]
164 Вызывает SetCurrentPalette("LODManagement")
```

<a id="sym-181332"></a>

## FStaticMeshEditorModelingToolkit::Init::__anone5a7222c0102

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 104 · function

```
FStaticMeshEditorModelingToolkit::Init::__anone5a7222c0102()
```

Лямбда AST · строки 104–104

```
104 Захват лямбды — [this]
104 Возвращает ActiveToolIcon
```

<a id="sym-181333"></a>

## FStaticMeshEditorModelingToolkit::Init::__anone5a7222c0202

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 126 · function

```
FStaticMeshEditorModelingToolkit::Init::__anone5a7222c0202()
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — [this]
126 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept)
126 Возвращает FReply::Handled()
```

<a id="sym-181334"></a>

## FStaticMeshEditorModelingToolkit::Init::__anone5a7222c0302

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 127 · function

```
FStaticMeshEditorModelingToolkit::Init::__anone5a7222c0302()
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — [this]
127 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->CanAcceptActiveTool()
```

<a id="sym-181335"></a>

## FStaticMeshEditorModelingToolkit::Init::__anone5a7222c0402

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 128 · function

```
FStaticMeshEditorModelingToolkit::Init::__anone5a7222c0402()
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — [this]
128 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-181336"></a>

## FStaticMeshEditorModelingToolkit::Init::__anone5a7222c0502

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 141 · function

```
FStaticMeshEditorModelingToolkit::Init::__anone5a7222c0502()
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — [this]
141 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel)
141 Возвращает FReply::Handled()
```

<a id="sym-181337"></a>

## FStaticMeshEditorModelingToolkit::Init::__anone5a7222c0602

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 142 · function

```
FStaticMeshEditorModelingToolkit::Init::__anone5a7222c0602()
```

Лямбда AST · строки 142–142

```
142 Захват лямбды — [this]
142 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCancelActiveTool()
```

<a id="sym-181338"></a>

## FStaticMeshEditorModelingToolkit::Init::__anone5a7222c0702

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 143 · function

```
FStaticMeshEditorModelingToolkit::Init::__anone5a7222c0702()
```

Лямбда AST · строки 143–143

```
143 Захват лямбды — [this]
143 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-181339"></a>

## FStaticMeshEditorModelingToolkit::Init::__anone5a7222c0802

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 156 · function

```
FStaticMeshEditorModelingToolkit::Init::__anone5a7222c0802()
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — [this]
156 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed)
156 Возвращает FReply::Handled()
```

<a id="sym-181340"></a>

## FStaticMeshEditorModelingToolkit::Init::__anone5a7222c0902

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 157 · function

```
FStaticMeshEditorModelingToolkit::Init::__anone5a7222c0902()
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — [this]
157 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCompleteActiveTool()
```

<a id="sym-181341"></a>

## FStaticMeshEditorModelingToolkit::Init::__anone5a7222c0a02

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 158 · function

```
FStaticMeshEditorModelingToolkit::Init::__anone5a7222c0a02()
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — [this]
158 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCompleteActiveTool() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-181342"></a>

## FStaticMeshEditorModelingToolkit::GetInlineContent

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 168 · function

```
TSharedPtr<SWidget> FStaticMeshEditorModelingToolkit::GetInlineContent() const
```

AST · строки 168–171

```
170 Возвращает ToolkitWidget
```

<a id="sym-181343"></a>

## FStaticMeshEditorModelingToolkit::GetToolkitFName

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 173 · function

```
FName FStaticMeshEditorModelingToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "MeshLODEditModeToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает FName("MeshLODEditModeToolkit")
```

<a id="sym-181344"></a>

## FStaticMeshEditorModelingToolkit::GetBaseToolkitName

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 178 · function

```
FText FStaticMeshEditorModelingToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "FMeshLODPluginEditModeToolkit Tool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает LOCTEXT("DisplayName", "FMeshLODPluginEditModeToolkit Tool")
```

<a id="sym-181345"></a>

## FStaticMeshEditorModelingToolkit::GetToolPaletteNames

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 184 · function

```
void FStaticMeshEditorModelingToolkit::GetToolPaletteNames(TArray<FName> & PaletteNames) const
```

AST · строки 184–187

```
186 Записывает в PaletteNames значение { LODManagementTabName }
```

<a id="sym-181346"></a>

## FStaticMeshEditorModelingToolkit::GetToolPaletteDisplayName

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 189 · function

```
FText FStaticMeshEditorModelingToolkit::GetToolPaletteDisplayName(FName PaletteName) const
```

Возвращает результат FText::FromName с аргументами PaletteName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает FText::FromName(PaletteName)
```

<a id="sym-181347"></a>

## FStaticMeshEditorModelingToolkit::BuildToolPalette

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 194 · function

```
void FStaticMeshEditorModelingToolkit::BuildToolPalette(FName PaletteName,class FToolBarBuilder & ToolbarBuilder)
```

AST · строки 194–204

```
196 Объявляет — const FModelingToolsManagerCommands& Commands = FModelingToolsManagerCommands::Get();
198 Если (PaletteName == LODManagementTabName)
200   Вызывает ToolbarBuilder.AddToolBarButton(Commands.BeginGenerateStaticMeshLODAssetTool)
201   Вызывает ToolbarBuilder.AddToolBarButton(Commands.BeginLODManagerTool)
202   Вызывает ToolbarBuilder.AddToolBarButton(Commands.BeginMeshInspectorTool)
```

<a id="sym-181348"></a>

## FStaticMeshEditorModelingToolkit::PostNotification

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 206 · function

```
void FStaticMeshEditorModelingToolkit::PostNotification(const FText & InMessage)
```

Выполняет присваивание ActiveToolMessage из InMessage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 206–209

```
208 Записывает в ActiveToolMessage значение InMessage
```

<a id="sym-181349"></a>

## FStaticMeshEditorModelingToolkit::ClearNotification

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 212 · function

```
void FStaticMeshEditorModelingToolkit::ClearNotification()
```

AST · строки 212–215

```
214 Записывает в ActiveToolMessage значение FText::GetEmpty()
```

<a id="sym-181350"></a>

## FStaticMeshEditorModelingToolkit::GetActiveToolDisplayName

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 217 · function

```
FText FStaticMeshEditorModelingToolkit::GetActiveToolDisplayName() const
```

AST · строки 217–220

```
219 Возвращает ActiveToolName
```

<a id="sym-181351"></a>

## FStaticMeshEditorModelingToolkit::GetActiveToolMessage

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 222 · function

```
FText FStaticMeshEditorModelingToolkit::GetActiveToolMessage() const
```

AST · строки 222–225

```
224 Возвращает ActiveToolMessage
```

<a id="sym-181352"></a>

## FStaticMeshEditorModelingToolkit::PostWarning

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 227 · function

```
void FStaticMeshEditorModelingToolkit::PostWarning(const FText & Message)
```

AST · строки 227–231

```
229 Вызывает ToolWarningArea->SetText(Message)
230 Вызывает ToolWarningArea->SetVisibility(EVisibility::Visible)
```

<a id="sym-181353"></a>

## FStaticMeshEditorModelingToolkit::ClearWarning

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 234 · function

```
void FStaticMeshEditorModelingToolkit::ClearWarning()
```

AST · строки 234–238

```
236 Вызывает ToolWarningArea->SetText(FText())
237 Вызывает ToolWarningArea->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-181354"></a>

## FStaticMeshEditorModelingToolkit::UpdateActiveToolProperties

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 240 · function

```
void FStaticMeshEditorModelingToolkit::UpdateActiveToolProperties(UInteractiveTool * Tool)
```

AST · строки 240–246

```
242 Если (Tool)
244   Вызывает DetailsView->SetObjects(Tool->GetToolProperties(true))
```

<a id="sym-181355"></a>

## FStaticMeshEditorModelingToolkit::OnToolStarted

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 248 · function

```
void FStaticMeshEditorModelingToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 248–269

```
250 Вызывает FModeToolkit::OnToolStarted(Manager, Tool)
252 Вызывает Tool->OnPropertySetsModified.AddSP(this, &FStaticMeshEditorModelingToolkit::UpdateActiveToolProperties, Tool)
254 Вызывает ModeHeaderArea->SetVisibility(EVisibility::Collapsed)
255 Записывает в ActiveToolName значение Tool->GetToolInfo().ToolDisplayName
257 Объявляет — FString ActiveToolIdentifier = GetScriptableEditorMode()->GetToolManager()->GetActiveToolName(EToolSide::Left);
258 Вызывает ActiveToolIdentifier.InsertAt(0, ".")
259 Объявляет — FName ActiveToolIconName = ISlateStyle::Join(FModelingToolsManagerCommands::Get().GetContextName(), TCHAR_TO_ANSI(*ActiveToolIdentifier));
260 Записывает в ActiveToolIcon значение FModelingToolsEditorModeStyle::Get()->GetOptionalBrush(ActiveToolIconName)
262 Вызывает GetToolkitHost()->AddViewportOverlayWidget(ViewportOverlayWidget.ToSharedRef())
264 Объявляет — const UInteractiveTool* CurrentTool = GetScriptableEditorMode()->GetToolManager()->GetActiveTool(EToolSide::Left);
265 Если (CurrentTool->GetClass()->IsChildOf<UGenerateStaticMeshLODAssetTool>())
267   Вызывает PostWarning(LOCTEXT("AutoLODStaticMeshEditorWarning", "Note: This tool may create new assets including new Static Meshes, Textures, and Materials"))
```

<a id="sym-181356"></a>

## FStaticMeshEditorModelingToolkit::OnToolEnded

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Private/StaticMeshEditorModelingToolkit.cpp, строка 272 · function

```
void FStaticMeshEditorModelingToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 272–291

```
274 Вызывает FModeToolkit::OnToolEnded(Manager, Tool)
276 Если (IsHosted())
278   Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(ViewportOverlayWidget.ToSharedRef())
281 Если (Tool)
283   Вызывает Tool->OnPropertySetsModified.RemoveAll(this)
286 Вызывает ModeHeaderArea->SetVisibility(EVisibility::Visible)
287 Записывает в ActiveToolName значение FText::GetEmpty()
288 Записывает в ActiveToolIcon значение nullptr
289 Вызывает ClearNotification()
290 Вызывает ClearWarning()
```

<a id="sym-181357"></a>

## UStaticMeshEditorModelingMode::UStaticMeshEditorModelingMode

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingMode.h, строка 22 · prototype

```
UStaticMeshEditorModelingMode::UStaticMeshEditorModelingMode()
```

[Разбор связанной реализации](symbols-0182.md#sym-181319)

<a id="sym-181358"></a>

## UStaticMeshEditorModelingMode::Enter

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingMode.h, строка 24 · prototype

```
void UStaticMeshEditorModelingMode::Enter()
```

[Разбор связанной реализации](symbols-0182.md#sym-181320)

<a id="sym-181359"></a>

## UStaticMeshEditorModelingMode::OnRequestClose

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingMode.h, строка 25 · prototype

```
bool UStaticMeshEditorModelingMode::OnRequestClose()
```

[Разбор связанной реализации](symbols-0182.md#sym-181321)

<a id="sym-181360"></a>

## UStaticMeshEditorModelingMode::UsesToolkits

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingMode.h, строка 27 · prototype

```
bool UStaticMeshEditorModelingMode::UsesToolkits() const
```

[Разбор связанной реализации](symbols-0182.md#sym-181322)

<a id="sym-181361"></a>

## UStaticMeshEditorModelingMode::CreateToolkit

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingMode.h, строка 28 · prototype

```
void UStaticMeshEditorModelingMode::CreateToolkit()
```

[Разбор связанной реализации](symbols-0182.md#sym-181323)

<a id="sym-181362"></a>

## UStaticMeshEditorModelingMode::RequiresLegacyViewportInteractions

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingMode.h, строка 30 · function

```
bool UStaticMeshEditorModelingMode::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-181363"></a>

## FStaticMeshEditorModelingModule::StartupModule

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingModule.h, строка 16 · prototype

```
void FStaticMeshEditorModelingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0182.md#sym-181324)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-181364"></a>

## FStaticMeshEditorModelingModule::ShutdownModule

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingModule.h, строка 17 · prototype

```
void FStaticMeshEditorModelingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0182.md#sym-181326)

<a id="sym-181365"></a>

## FStaticMeshEditorModelingModule::IsStaticMeshEditorModelingModeActive

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingModule.h, строка 19 · prototype

```
bool FStaticMeshEditorModelingModule::IsStaticMeshEditorModelingModeActive(TWeakPtr<IStaticMeshEditor> InEditor) const
```

[Разбор связанной реализации](symbols-0182.md#sym-181327)

<a id="sym-181366"></a>

## FStaticMeshEditorModelingModule::OnToggleStaticMeshEditorModelingMode

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingModule.h, строка 20 · prototype

```
void FStaticMeshEditorModelingModule::OnToggleStaticMeshEditorModelingMode(TWeakPtr<IStaticMeshEditor> InEditor)
```

[Разбор связанной реализации](symbols-0182.md#sym-181328)

<a id="sym-181367"></a>

## FStaticMeshEditorModelingModule::RegisterMenusAndToolbars

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingModule.h, строка 22 · prototype

```
void FStaticMeshEditorModelingModule::RegisterMenusAndToolbars()
```

[Разбор связанной реализации](symbols-0182.md#sym-181329)

<a id="sym-181368"></a>

## FStaticMeshEditorModelingToolkit::Init

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingToolkit.h, строка 13 · prototype

```
void FStaticMeshEditorModelingToolkit::Init(const TSharedPtr<IToolkitHost> & InToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

[Разбор связанной реализации](symbols-0182.md#sym-181331)

<a id="sym-181369"></a>

## FStaticMeshEditorModelingToolkit::GetToolkitFName

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingToolkit.h, строка 15 · prototype

```
FName FStaticMeshEditorModelingToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0182.md#sym-181343)

<a id="sym-181370"></a>

## FStaticMeshEditorModelingToolkit::GetBaseToolkitName

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingToolkit.h, строка 16 · prototype

```
FText FStaticMeshEditorModelingToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0182.md#sym-181344)

<a id="sym-181371"></a>

## FStaticMeshEditorModelingToolkit::GetInlineContent

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingToolkit.h, строка 17 · prototype

```
TSharedPtr<SWidget> FStaticMeshEditorModelingToolkit::GetInlineContent() const
```

[Разбор связанной реализации](symbols-0182.md#sym-181342)

<a id="sym-181372"></a>

## FStaticMeshEditorModelingToolkit::GetToolPaletteNames

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingToolkit.h, строка 19 · prototype

```
void FStaticMeshEditorModelingToolkit::GetToolPaletteNames(TArray<FName> & InPaletteName) const
```

[Разбор связанной реализации](symbols-0182.md#sym-181345)

<a id="sym-181373"></a>

## FStaticMeshEditorModelingToolkit::GetToolPaletteDisplayName

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingToolkit.h, строка 20 · prototype

```
FText FStaticMeshEditorModelingToolkit::GetToolPaletteDisplayName(FName PaletteName) const
```

[Разбор связанной реализации](symbols-0182.md#sym-181346)

<a id="sym-181374"></a>

## FStaticMeshEditorModelingToolkit::BuildToolPalette

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingToolkit.h, строка 21 · prototype

```
void FStaticMeshEditorModelingToolkit::BuildToolPalette(FName PaletteName,class FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0182.md#sym-181347)

<a id="sym-181375"></a>

## FStaticMeshEditorModelingToolkit::OnToolStarted

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingToolkit.h, строка 23 · prototype

```
void FStaticMeshEditorModelingToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0182.md#sym-181355)

<a id="sym-181376"></a>

## FStaticMeshEditorModelingToolkit::OnToolEnded

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingToolkit.h, строка 24 · prototype

```
void FStaticMeshEditorModelingToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0182.md#sym-181356)

<a id="sym-181377"></a>

## FStaticMeshEditorModelingToolkit::PostNotification

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingToolkit.h, строка 28 · prototype

```
void FStaticMeshEditorModelingToolkit::PostNotification(const FText & Message)
```

[Разбор связанной реализации](symbols-0182.md#sym-181348)

<a id="sym-181378"></a>

## FStaticMeshEditorModelingToolkit::ClearNotification

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingToolkit.h, строка 29 · prototype

```
void FStaticMeshEditorModelingToolkit::ClearNotification()
```

[Разбор связанной реализации](symbols-0182.md#sym-181349)

<a id="sym-181379"></a>

## FStaticMeshEditorModelingToolkit::PostWarning

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingToolkit.h, строка 30 · prototype

```
void FStaticMeshEditorModelingToolkit::PostWarning(const FText & Message)
```

[Разбор связанной реализации](symbols-0182.md#sym-181352)

<a id="sym-181380"></a>

## FStaticMeshEditorModelingToolkit::ClearWarning

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingToolkit.h, строка 31 · prototype

```
void FStaticMeshEditorModelingToolkit::ClearWarning()
```

[Разбор связанной реализации](symbols-0182.md#sym-181353)

<a id="sym-181381"></a>

## FStaticMeshEditorModelingToolkit::UpdateActiveToolProperties

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingToolkit.h, строка 33 · prototype

```
void FStaticMeshEditorModelingToolkit::UpdateActiveToolProperties(UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0182.md#sym-181354)

<a id="sym-181382"></a>

## FStaticMeshEditorModelingToolkit::GetActiveToolDisplayName

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingToolkit.h, строка 35 · prototype

```
FText FStaticMeshEditorModelingToolkit::GetActiveToolDisplayName() const
```

[Разбор связанной реализации](symbols-0182.md#sym-181350)

<a id="sym-181383"></a>

## FStaticMeshEditorModelingToolkit::GetActiveToolMessage

Plugins/Editor/StaticMeshEditorModeling/Source/StaticMeshEditorModeling/Public/StaticMeshEditorModelingToolkit.h, строка 36 · prototype

```
FText FStaticMeshEditorModelingToolkit::GetActiveToolMessage() const
```

[Разбор связанной реализации](symbols-0182.md#sym-181351)

<a id="sym-181384"></a>

## UE::StylusInput::Private::FStylusInputImpl::CreateInstance

Plugins/Editor/StylusInput/Source/StylusInput/Private/StylusInput.cpp, строка 17 · function

```
IStylusInputInstance * UE::StylusInput::Private::FStylusInputImpl::CreateInstance(SWindow & Window,const FName * InterfaceName,const bool bRequestedInterfaceOnly) const
```

AST · строки 17–79

```
20 Объявляет — auto CreateInstanceForInterface = [&Window](IStylusInputInterface& Interface) -> IStylusInputInstance* { if (IStylusInputInstance* Instance = Interface.CreateInstance(Window)) { if (Instance->WasInitializedSuccessfully()) { return Instance; } UE_LOGF(LogStylusInput, Error, "Stylus input instance for interface '%ls' was not initialized successfully.", *Interface.GetName().ToString()); Interface.ReleaseInstance(Instance); } else { UE_LOGF(LogStylusInput, Error, "Failed to create stylus input instance for interface '%ls'.", *Interface.GetName().ToString()); } return nullptr; };
44 Если (InterfaceName)
46   Объявляет — IStylusInputInterface *const * RequestedInterface = Algo::FindByPredicate( Interfaces, [InterfaceName](const IStylusInputInterface* Interface) { return Interface->GetName() == *InterfaceName; });
49   Если (RequestedInterface)
51     Если (IStylusInputInstance* Instance = CreateInstanceForInterface(**RequestedInterface))
53       Возвращает Instance
56   Иначе
58     Вызывает UE_LOGF(LogStylusInput, Warning, "Requested stylus input interface '%ls' is not available.", *InterfaceName->ToString())
63 Если (!InterfaceName || !bRequestedInterfaceOnly)
65   Перебор — for (IStylusInputInterface* Interface : Interfaces)
67     Если (Interface)
69       Если (IStylusInputInstance* Instance = CreateInstanceForInterface(*Interface))
71         Возвращает Instance
77 Вызывает UE_LOGF(LogStylusInput, Warning, "No valid stylus input interface and/or instance available.")
78 Возвращает nullptr
```

<a id="sym-181385"></a>

## UE::StylusInput::Private::FStylusInputImpl::CreateInstance::__anonb00154310102

Plugins/Editor/StylusInput/Source/StylusInput/Private/StylusInput.cpp, строка 21 · function

```
IStylusInputInstance * UE::StylusInput::Private::FStylusInputImpl::CreateInstance::__anonb00154310102(IStylusInputInterface& Interface)
```

Лямбда AST · строки 21–41

```
20 Захват лямбды — [&Window]
22 Если (IStylusInputInstance* Instance = Interface.CreateInstance(Window))
24   Если (Instance->WasInitializedSuccessfully())
26     Возвращает Instance
29   Вызывает UE_LOGF(LogStylusInput, Error, "Stylus input instance for interface '%ls' was not initialized successfully.", *Interface.GetName().ToString())
32   Вызывает Interface.ReleaseInstance(Instance)
34 Иначе
36   Вызывает UE_LOGF(LogStylusInput, Error, "Failed to create stylus input instance for interface '%ls'.", *Interface.GetName().ToString())
40 Возвращает nullptr
```

<a id="sym-181386"></a>

## UE::StylusInput::Private::FStylusInputImpl::CreateInstance::__anonb00154310202

Plugins/Editor/StylusInput/Source/StylusInput/Private/StylusInput.cpp, строка 47 · function

```
UE::StylusInput::Private::FStylusInputImpl::CreateInstance::__anonb00154310202(const IStylusInputInterface* Interface)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — [InterfaceName]
47 Возвращает Interface->GetName() == *InterfaceName
```

<a id="sym-181387"></a>

## UE::StylusInput::Private::FStylusInputImpl::ReleaseInstance

Plugins/Editor/StylusInput/Source/StylusInput/Private/StylusInput.cpp, строка 81 · function

```
bool UE::StylusInput::Private::FStylusInputImpl::ReleaseInstance(IStylusInputInstance * Instance) const
```

AST · строки 81–94

```
83 Объявляет — const FName InterfaceName = Instance->GetInterfaceName();
85 Перебор — for (IStylusInputInterface* Interface : Interfaces)
87   Если (Interface->GetName() == InterfaceName)
89     Возвращает Interface->ReleaseInstance(Instance)
93 Возвращает false
```

<a id="sym-181388"></a>

## UE::StylusInput::Private::FStylusInputImpl::GetAvailableInterfaces

Plugins/Editor/StylusInput/Source/StylusInput/Private/StylusInput.cpp, строка 96 · function

```
TArray<FName> UE::StylusInput::Private::FStylusInputImpl::GetAvailableInterfaces() const
```

AST · строки 96–107

```
98 Объявляет — TArray<FName> APINames;
99 Вызывает APINames.Reserve(Interfaces.Num())
101 Перебор — for (const IStylusInputInterface* Interface : Interfaces)
103   Вызывает APINames.Add(Interface->GetName())
106 Возвращает APINames
```

<a id="sym-181389"></a>

## UE::StylusInput::Private::FStylusInputImpl::RegisterInterface

Plugins/Editor/StylusInput/Source/StylusInput/Private/StylusInput.cpp, строка 109 · function

```
bool UE::StylusInput::Private::FStylusInputImpl::RegisterInterface(IStylusInputInterface * Interface)
```

AST с фрагментами · строки 109–136

```
111 Если (!Interface)
113   Вызывает UE_LOGF(Private::LogStylusInput, Warning, "Nullptr passed into StylusInput::RegisterInterface().")
114   Возвращает false
117 Объявляет — const FName InterfaceName = Interface->GetName();
119 Если (Algo::AnyOf(Interfaces, [&InterfaceName](const IStylusInputInterface* I) { return I->GetName() == InterfaceName; }))
121   Вызывает UE_LOGF(Private::LogStylusInput, Error, "Interface with name '%ls' has already been registered via StylusInput::RegisterInterface().", *InterfaceName.ToString())
123   Возвращает false
127 Если (InterfaceName == "RealTimeStylus")
129   Вызывает Interfaces.EmplaceAt(0, Interface)
130   Возвращает true
133 Вызывает Interfaces.Add(Interface)
135 Возвращает true
```

<a id="sym-181390"></a>

## UE::StylusInput::Private::FStylusInputImpl::RegisterInterface::__anonb00154310302

Plugins/Editor/StylusInput/Source/StylusInput/Private/StylusInput.cpp, строка 119 · function

```
UE::StylusInput::Private::FStylusInputImpl::RegisterInterface::__anonb00154310302(const IStylusInputInterface* I)
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — [&InterfaceName]
119 Возвращает I->GetName() == InterfaceName
```

<a id="sym-181391"></a>

## UE::StylusInput::Private::FStylusInputImpl::UnregisterInterface

Plugins/Editor/StylusInput/Source/StylusInput/Private/StylusInput.cpp, строка 138 · function

```
bool UE::StylusInput::Private::FStylusInputImpl::UnregisterInterface(IStylusInputInterface * Interface)
```

AST с фрагментами · строки 138–161

```
140 Если (!Interface)
142   Вызывает UE_LOGF(Private::LogStylusInput, Warning, "Nullptr passed into StylusInput::UnregisterInterface().")
143   Возвращает false
146 Объявляет — const FName InterfaceName = Interface->GetName();
148 Объявляет — IStylusInputInterface** RegisteredInterface = Algo::FindByPredicate( Interfaces, [&InterfaceName](const IStylusInputInterface* I) { return I->GetName() == InterfaceName; });
151 Если (!RegisteredInterface)
153   Вызывает UE_LOGF(Private::LogStylusInput, Error, "StylusInput::UnregisterInterface: Interface with name '%ls' has not been previously registered.", *InterfaceName.ToString())
155   Возвращает false
158 Вызывает Interfaces.RemoveSingle(*RegisteredInterface)
160 Возвращает true
```

<a id="sym-181392"></a>

## UE::StylusInput::Private::FStylusInputImpl::UnregisterInterface::__anonb00154310402

Plugins/Editor/StylusInput/Source/StylusInput/Private/StylusInput.cpp, строка 149 · function

```
UE::StylusInput::Private::FStylusInputImpl::UnregisterInterface::__anonb00154310402(const IStylusInputInterface* I)
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — [&InterfaceName]
149 Возвращает I->GetName() == InterfaceName
```

<a id="sym-181393"></a>

## UE::StylusInput::GetImplSingleton

Plugins/Editor/StylusInput/Source/StylusInput/Private/StylusInput.cpp, строка 168 · function

```
Private::FStylusInputImpl & UE::StylusInput::GetImplSingleton()
```

Границы Ctags · строки 168–172

```
170 Объявляет — static Private::FStylusInputImpl ImplSingleton;
171 Возвращает ImplSingleton
```

<a id="sym-181394"></a>

## UE::StylusInput::CreateInstance

Plugins/Editor/StylusInput/Source/StylusInput/Private/StylusInput.cpp, строка 174 · function

```
IStylusInputInstance * UE::StylusInput::CreateInstance(SWindow & Window)
```

AST · строки 174–177

```
176 Возвращает GetImplSingleton().CreateInstance(Window, nullptr, false)
```

<a id="sym-181395"></a>

## UE::StylusInput::CreateInstance

Plugins/Editor/StylusInput/Source/StylusInput/Private/StylusInput.cpp, строка 179 · function

```
IStylusInputInstance * UE::StylusInput::CreateInstance(SWindow & Window,const FName Interface,const bool bRequestedInterfaceOnly)
```

AST · строки 179–182

```
181 Возвращает GetImplSingleton().CreateInstance(Window, &Interface, bRequestedInterfaceOnly)
```

<a id="sym-181396"></a>

## UE::StylusInput::ReleaseInstance

Plugins/Editor/StylusInput/Source/StylusInput/Private/StylusInput.cpp, строка 184 · function

```
bool UE::StylusInput::ReleaseInstance(IStylusInputInstance * Instance)
```

AST · строки 184–193

```
186 Если (!Instance)
188   Вызывает UE_LOGF(Private::LogStylusInput, Warning, "Nullptr passed into StylusInput::ReleaseInstance().")
189   Возвращает false
192 Возвращает GetImplSingleton().ReleaseInstance(Instance)
```

<a id="sym-181397"></a>

## UE::StylusInput::GetAvailableInterfaces

Plugins/Editor/StylusInput/Source/StylusInput/Private/StylusInput.cpp, строка 195 · function

```
TArray<FName> UE::StylusInput::GetAvailableInterfaces()
```

AST · строки 195–198

```
197 Возвращает GetImplSingleton().GetAvailableInterfaces()
```

<a id="sym-181398"></a>

## UE::StylusInput::RegisterInterface

Plugins/Editor/StylusInput/Source/StylusInput/Private/StylusInput.cpp, строка 200 · function

```
bool UE::StylusInput::RegisterInterface(IStylusInputInterface * Interface)
```

AST · строки 200–203

```
202 Возвращает GetImplSingleton().RegisterInterface(Interface)
```

<a id="sym-181399"></a>

## UE::StylusInput::UnregisterInterface

Plugins/Editor/StylusInput/Source/StylusInput/Private/StylusInput.cpp, строка 205 · function

```
bool UE::StylusInput::UnregisterInterface(IStylusInputInterface * Interface)
```

AST · строки 205–208

```
207 Возвращает GetImplSingleton().UnregisterInterface(Interface)
```

<a id="sym-181400"></a>

## IMPLEMENT_MODULE

Plugins/Editor/StylusInput/Source/StylusInput/Private/StylusInputModule.cpp, строка 12 · prototype

```
IMPLEMENT_MODULE(UE::StylusInput::Private::FStylusInputModule,StylusInput)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-181401"></a>

## UE::StylusInput::Private::DEFINE_LOG_CATEGORY

Plugins/Editor/StylusInput/Source/StylusInput/Private/StylusInputUtils.cpp, строка 7 · prototype

```
UE::StylusInput::Private::DEFINE_LOG_CATEGORY(LogStylusInput)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-181402"></a>

## UE::StylusInput::CreateInstance

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInput.h, строка 25 · prototype

```
IStylusInputInstance * UE::StylusInput::CreateInstance(SWindow & Window)
```

[Разбор связанной реализации](symbols-0182.md#sym-181394)

Комментарий исходника

```
Creates a stylus input instance for a given window.
Any call to this function that returns a valid instance pointer should have a corresponding call to @see #ReleaseInstance.

@param Window The window the stylus input is mapped to.
@returns The stylus input instance for the given window or a nullptr if no valid interface is available or the instance could not be initialized.
```

<a id="sym-181403"></a>

## UE::StylusInput::CreateInstance

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInput.h, строка 36 · prototype

```
IStylusInputInstance * UE::StylusInput::CreateInstance(SWindow & Window,FName Interface,bool bRequestedInterfaceOnly)
```

[Разбор связанной реализации](symbols-0182.md#sym-181395)

Комментарий исходника

```
Creates a stylus input instance for a given window and a requested interface.
Any call to this function that returns a valid instance pointer should have a corresponding call to @see #ReleaseInstance.

@param Window The window the stylus input is mapped to.
@param Interface Request a specific interface to be used for handling stylus input.
@param bRequestedInterfaceOnly Only use the requested stylus input interface, and return nullptr if this interface is not available.
@returns The stylus input instance for the given window or a nullptr if no valid interface is available or the instance could not be initialized.
```

<a id="sym-181404"></a>

## UE::StylusInput::ReleaseInstance

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInput.h, строка 46 · prototype

```
bool UE::StylusInput::ReleaseInstance(IStylusInputInstance * Instance)
```

[Разбор связанной реализации](symbols-0182.md#sym-181396)

Комментарий исходника

```
Releases any resources held for the given stylus input instance.
This function should be called for any corresponding successful call to @see #CreateInstance, e.g. when stylus input is no longer needed or the window
related to the instance is destroyed.

@param Instance The stylus input instance to be released.
@returns True if the given instance is not a nullptr and was successfully released.
```

<a id="sym-181405"></a>

## UE::StylusInput::IStylusInputInstance::~IStylusInputInstance

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInput.h, строка 63 · prototype

```
UE::StylusInput::IStylusInputInstance::~IStylusInputInstance()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-181406"></a>

## UE::StylusInput::IStylusInputInstance::AddEventHandler

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInput.h, строка 74 · prototype

```
bool UE::StylusInput::IStylusInputInstance::AddEventHandler(IStylusInputEventHandler * EventHandler,EEventHandlerThread Thread)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181407"></a>

## UE::StylusInput::IStylusInputInstance::RemoveEventHandler

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInput.h, строка 83 · prototype

```
bool UE::StylusInput::IStylusInputInstance::RemoveEventHandler(IStylusInputEventHandler * EventHandler)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181408"></a>

## UE::StylusInput::IStylusInputInstance::GetTabletContext

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInput.h, строка 95 · prototype

```
const TSharedPtr<IStylusInputTabletContext> UE::StylusInput::IStylusInputInstance::GetTabletContext(uint32 TabletContextID)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181409"></a>

## UE::StylusInput::IStylusInputInstance::GetStylusInfo

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInput.h, строка 107 · prototype

```
const TSharedPtr<IStylusInputStylusInfo> UE::StylusInput::IStylusInputInstance::GetStylusInfo(uint32 StylusID)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181410"></a>

## UE::StylusInput::IStylusInputInstance::GetPacketsPerSecond

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInput.h, строка 116 · function

```
float UE::StylusInput::IStylusInputInstance::GetPacketsPerSecond(EEventHandlerThread Thread) const
```

AST · строки 116–116

```
116 Возвращает -1.0f
```

<a id="sym-181411"></a>

## UE::StylusInput::IStylusInputInstance::GetInterfaceName

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInput.h, строка 123 · prototype

```
FName UE::StylusInput::IStylusInputInstance::GetInterfaceName()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181412"></a>

## UE::StylusInput::IStylusInputInstance::GetName

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInput.h, строка 130 · prototype

```
FText UE::StylusInput::IStylusInputInstance::GetName()
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181413"></a>

## UE::StylusInput::IStylusInputInstance::WasInitializedSuccessfully

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInput.h, строка 136 · prototype

```
bool UE::StylusInput::IStylusInputInstance::WasInitializedSuccessfully() const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181414"></a>

## UE::StylusInput::IStylusInputEventHandler::~IStylusInputEventHandler

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInput.h, строка 145 · prototype

```
UE::StylusInput::IStylusInputEventHandler::~IStylusInputEventHandler()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-181415"></a>

## UE::StylusInput::IStylusInputEventHandler::GetName

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInput.h, строка 152 · prototype

```
FString UE::StylusInput::IStylusInputEventHandler::GetName()
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181416"></a>

## UE::StylusInput::IStylusInputEventHandler::OnPacket

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInput.h, строка 162 · prototype

```
void UE::StylusInput::IStylusInputEventHandler::OnPacket(const FStylusInputPacket & Packet,IStylusInputInstance * Instance)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181417"></a>

## UE::StylusInput::IStylusInputEventHandler::OnDebugEvent

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInput.h, строка 173 · function

```
void UE::StylusInput::IStylusInputEventHandler::OnDebugEvent(const FString & Message,IStylusInputInstance * Instance)
```

AST · строки 173–173

```
173 Пустое тело функции.
```

<a id="sym-181418"></a>

## UE::StylusInput::GetAvailableInterfaces

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputInterface.h, строка 19 · prototype

```
TArray<FName> UE::StylusInput::GetAvailableInterfaces()
```

[Разбор связанной реализации](symbols-0182.md#sym-181397)

Комментарий исходника

```
Provides the names of all currently available stylus input interfaces. 

@return Names of available interfaces.
```

<a id="sym-181419"></a>

## UE::StylusInput::RegisterInterface

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputInterface.h, строка 29 · prototype

```
bool UE::StylusInput::RegisterInterface(IStylusInputInterface * Interface)
```

[Разбор связанной реализации](symbols-0182.md#sym-181398)

Комментарий исходника

```
Adds an interface to the StylusInput module.

Calls to this function are only allowed after the "Default" loading phase. This can be ensured by loading modules providing stylus input interfaces in
the "PostDefault" loading phase.

@param Interface The interface to be registered.
```

<a id="sym-181420"></a>

## UE::StylusInput::UnregisterInterface

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputInterface.h, строка 38 · prototype

```
bool UE::StylusInput::UnregisterInterface(IStylusInputInterface * Interface)
```

[Разбор связанной реализации](symbols-0182.md#sym-181399)

Комментарий исходника

```
Removes an interface from the StylusInput module.

The StylusInput module does not deallocate the provided interface.

@param Interface The interface to be unregistered.
```

<a id="sym-181421"></a>

## UE::StylusInput::IStylusInputInterface::~IStylusInputInterface

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputInterface.h, строка 46 · prototype

```
UE::StylusInput::IStylusInputInterface::~IStylusInputInterface()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-181422"></a>

## UE::StylusInput::IStylusInputInterface::GetName

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputInterface.h, строка 53 · prototype

```
FName UE::StylusInput::IStylusInputInterface::GetName() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181423"></a>

## UE::StylusInput::IStylusInputInterface::CreateInstance

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputInterface.h, строка 58 · prototype

```
IStylusInputInstance * UE::StylusInput::IStylusInputInterface::CreateInstance(SWindow & Window)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181424"></a>

## UE::StylusInput::IStylusInputInterface::ReleaseInstance

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputInterface.h, строка 63 · prototype

```
bool UE::StylusInput::IStylusInputInterface::ReleaseInstance(IStylusInputInstance * Instance)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181425"></a>

## UE::StylusInput::operator |

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputPacket.h, строка 73 · function

```
EPenStatus UE::StylusInput::operator |(EPenStatus A,EPenStatus B)
```

AST · строки 73–76

```
75 Возвращает static_cast<EPenStatus>(static_cast<std::underlying_type_t<EPenStatus>>(A) | static_cast<std::underlying_type_t<EPenStatus>>(B))
```

<a id="sym-181426"></a>

## UE::StylusInput::operator &

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputPacket.h, строка 78 · function

```
EPenStatus UE::StylusInput::operator &(EPenStatus A,EPenStatus B)
```

AST · строки 78–81

```
80 Возвращает static_cast<EPenStatus>(static_cast<std::underlying_type_t<EPenStatus>>(A) & static_cast<std::underlying_type_t<EPenStatus>>(B))
```

<a id="sym-181427"></a>

## UE::StylusInput::operator ^

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputPacket.h, строка 83 · function

```
EPenStatus UE::StylusInput::operator ^(EPenStatus A,EPenStatus B)
```

AST · строки 83–86

```
85 Возвращает static_cast<EPenStatus>(static_cast<std::underlying_type_t<EPenStatus>>(A) ^ static_cast<std::underlying_type_t<EPenStatus>>(B))
```

<a id="sym-181428"></a>

## UE::StylusInput::operator ~

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputPacket.h, строка 88 · function

```
EPenStatus UE::StylusInput::operator ~(EPenStatus A)
```

AST · строки 88–91

```
90 Возвращает static_cast<EPenStatus>(~static_cast<std::underlying_type_t<EPenStatus>>(A))
```

<a id="sym-181429"></a>

## UE::StylusInput::IStylusInputTabletContext::~IStylusInputTabletContext

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 57 · prototype

```
UE::StylusInput::IStylusInputTabletContext::~IStylusInputTabletContext()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-181430"></a>

## UE::StylusInput::IStylusInputTabletContext::GetID

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 66 · prototype

```
uint32 UE::StylusInput::IStylusInputTabletContext::GetID() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181431"></a>

## UE::StylusInput::IStylusInputTabletContext::GetName

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 74 · prototype

```
FString UE::StylusInput::IStylusInputTabletContext::GetName() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181432"></a>

## UE::StylusInput::IStylusInputTabletContext::GetInputRectangle

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 83 · prototype

```
FIntRect UE::StylusInput::IStylusInputTabletContext::GetInputRectangle() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181433"></a>

## UE::StylusInput::IStylusInputTabletContext::GetHardwareCapabilities

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 90 · prototype

```
ETabletHardwareCapabilities UE::StylusInput::IStylusInputTabletContext::GetHardwareCapabilities() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181434"></a>

## UE::StylusInput::IStylusInputTabletContext::GetSupportedProperties

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 98 · prototype

```
ETabletSupportedProperties UE::StylusInput::IStylusInputTabletContext::GetSupportedProperties() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181435"></a>

## UE::StylusInput::IStylusInputStylusButton::~IStylusInputStylusButton

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 107 · prototype

```
UE::StylusInput::IStylusInputStylusButton::~IStylusInputStylusButton()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-181436"></a>

## UE::StylusInput::IStylusInputStylusButton::GetID

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 112 · prototype

```
FString UE::StylusInput::IStylusInputStylusButton::GetID() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181437"></a>

## UE::StylusInput::IStylusInputStylusButton::GetName

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 117 · prototype

```
FString UE::StylusInput::IStylusInputStylusButton::GetName() const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181438"></a>

## UE::StylusInput::IStylusInputStylusInfo::~IStylusInputStylusInfo

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 126 · prototype

```
UE::StylusInput::IStylusInputStylusInfo::~IStylusInputStylusInfo()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-181439"></a>

## UE::StylusInput::IStylusInputStylusInfo::GetID

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 134 · prototype

```
uint32 UE::StylusInput::IStylusInputStylusInfo::GetID() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181440"></a>

## UE::StylusInput::IStylusInputStylusInfo::GetName

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 139 · prototype

```
FString UE::StylusInput::IStylusInputStylusInfo::GetName() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181441"></a>

## UE::StylusInput::IStylusInputStylusInfo::GetNumButtons

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 147 · prototype

```
uint32 UE::StylusInput::IStylusInputStylusInfo::GetNumButtons() const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181442"></a>

## UE::StylusInput::IStylusInputStylusInfo::GetButton

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 155 · prototype

```
const IStylusInputStylusButton * UE::StylusInput::IStylusInputStylusInfo::GetButton(int32 Index) const
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181443"></a>

## UE::StylusInput::operator |

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 160 · function

```
ETabletHardwareCapabilities UE::StylusInput::operator |(ETabletHardwareCapabilities A,ETabletHardwareCapabilities B)
```

AST · строки 160–164

```
162 Возвращает static_cast<ETabletHardwareCapabilities>(static_cast<std::underlying_type_t<ETabletHardwareCapabilities>>(A) | static_cast<std::underlying_type_t<ETabletHardwareCapabilities>>(B))
```

<a id="sym-181444"></a>

## UE::StylusInput::operator &

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 166 · function

```
ETabletHardwareCapabilities UE::StylusInput::operator &(ETabletHardwareCapabilities A,ETabletHardwareCapabilities B)
```

AST · строки 166–170

```
168 Возвращает static_cast<ETabletHardwareCapabilities>(static_cast<std::underlying_type_t<ETabletHardwareCapabilities>>(A) & static_cast<std::underlying_type_t<ETabletHardwareCapabilities>>(B))
```

<a id="sym-181445"></a>

## UE::StylusInput::operator ^

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 172 · function

```
ETabletHardwareCapabilities UE::StylusInput::operator ^(ETabletHardwareCapabilities A,ETabletHardwareCapabilities B)
```

AST · строки 172–176

```
174 Возвращает static_cast<ETabletHardwareCapabilities>(static_cast<std::underlying_type_t<ETabletHardwareCapabilities>>(A) ^ static_cast<std::underlying_type_t<ETabletHardwareCapabilities>>(B))
```

<a id="sym-181446"></a>

## UE::StylusInput::operator ~

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 178 · function

```
ETabletHardwareCapabilities UE::StylusInput::operator ~(ETabletHardwareCapabilities A)
```

AST · строки 178–181

```
180 Возвращает static_cast<ETabletHardwareCapabilities>(~static_cast<std::underlying_type_t<ETabletHardwareCapabilities>>(A))
```

<a id="sym-181447"></a>

## UE::StylusInput::operator |

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 183 · function

```
ETabletSupportedProperties UE::StylusInput::operator |(ETabletSupportedProperties A,ETabletSupportedProperties B)
```

AST · строки 183–187

```
185 Возвращает static_cast<ETabletSupportedProperties>(static_cast<std::underlying_type_t<ETabletSupportedProperties>>(A) | static_cast<std::underlying_type_t<ETabletSupportedProperties>>(B))
```

<a id="sym-181448"></a>

## UE::StylusInput::operator &

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 189 · function

```
ETabletSupportedProperties UE::StylusInput::operator &(ETabletSupportedProperties A,ETabletSupportedProperties B)
```

AST · строки 189–193

```
191 Возвращает static_cast<ETabletSupportedProperties>(static_cast<std::underlying_type_t<ETabletSupportedProperties>>(A) & static_cast<std::underlying_type_t<ETabletSupportedProperties>>(B))
```

<a id="sym-181449"></a>

## UE::StylusInput::operator ^

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 195 · function

```
ETabletSupportedProperties UE::StylusInput::operator ^(ETabletSupportedProperties A,ETabletSupportedProperties B)
```

AST · строки 195–199

```
197 Возвращает static_cast<ETabletSupportedProperties>(static_cast<std::underlying_type_t<ETabletSupportedProperties>>(A) ^ static_cast<std::underlying_type_t<ETabletSupportedProperties>>(B))
```

<a id="sym-181450"></a>

## UE::StylusInput::operator ~

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputTabletContext.h, строка 201 · function

```
ETabletSupportedProperties UE::StylusInput::operator ~(ETabletSupportedProperties A)
```

AST · строки 201–204

```
203 Возвращает static_cast<ETabletSupportedProperties>(~static_cast<std::underlying_type_t<ETabletSupportedProperties>>(A))
```

<a id="sym-181451"></a>

## UE::StylusInput::Private::DECLARE_LOG_CATEGORY_EXTERN

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputUtils.h, строка 11 · function

```
UE::StylusInput::Private::DECLARE_LOG_CATEGORY_EXTERN(LogStylusInput,Log,All)
```

Передаёт управление UE_LOGF с аргументами LogStylusInput, Error, "%ls: %ls", *Preamble, *Message. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 11–16

```
15 Вызывает UE_LOGF(LogStylusInput, Error, "%ls: %ls", *Preamble, *Message)
```

<a id="sym-181452"></a>

## UE::StylusInput::Private::LogWarning

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputUtils.h, строка 18 · function

```
void UE::StylusInput::Private::LogWarning(const FString & Preamble,const FString & Message)
```

Передаёт управление UE_LOGF с аргументами LogStylusInput, Warning, "%ls: %ls", *Preamble, *Message. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает UE_LOGF(LogStylusInput, Warning, "%ls: %ls", *Preamble, *Message)
```

<a id="sym-181453"></a>

## UE::StylusInput::Private::Log

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputUtils.h, строка 23 · function

```
void UE::StylusInput::Private::Log(const FString & Preamble,const FString & Message)
```

Передаёт управление UE_LOGF с аргументами LogStylusInput, Log, "%ls: %ls", *Preamble, *Message. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает UE_LOGF(LogStylusInput, Log, "%ls: %ls", *Preamble, *Message)
```

<a id="sym-181454"></a>

## UE::StylusInput::Private::LogVerbose

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputUtils.h, строка 28 · function

```
void UE::StylusInput::Private::LogVerbose(const FString & Preamble,const FString & Message)
```

Передаёт управление UE_LOGF с аргументами LogStylusInput, Verbose, "%ls: %ls", *Preamble, *Message. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает UE_LOGF(LogStylusInput, Verbose, "%ls: %ls", *Preamble, *Message)
```

<a id="sym-181455"></a>

## UE::StylusInput::Private::TSharedRefDataContainer::Add

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputUtils.h, строка 37 · function

```
TSharedRef<DataType> UE::StylusInput::Private::TSharedRefDataContainer::Add(uint32 ID)
```

AST · строки 37–41

```
39 Объявляет — WriteScopeLockType WriteLock(RWLock);
40 Возвращает Data.Emplace_GetRef(MakeShared<DataType>(ID))
```

<a id="sym-181456"></a>

## UE::StylusInput::Private::TSharedRefDataContainer::AddOrReplace

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputUtils.h, строка 43 · function

```
void UE::StylusInput::Private::TSharedRefDataContainer::AddOrReplace(TSharedPtr<DataType> && Item)
```

AST · строки 43–62

```
45 Если (Item.IsValid())
47   Объявляет — TSharedRef<DataType>* ExistingItem = Data.FindByPredicate([ID = Item->ID](const TSharedRef<DataType>& Context) { return Context->ID == ID; });
52   Объявляет — WriteScopeLockType WriteLock(RWLock);
53   Если (ExistingItem != nullptr)
55     Записывает в *ExistingItem значение MoveTemp(Item).ToSharedRef()
57   Иначе
59     Вызывает Data.Emplace(MoveTemp(Item).ToSharedRef())
```

<a id="sym-181457"></a>

## UE::StylusInput::Private::TSharedRefDataContainer::AddOrReplace::__anon9e2e1a8b0102

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputUtils.h, строка 48 · function

```
UE::StylusInput::Private::TSharedRefDataContainer::AddOrReplace::__anon9e2e1a8b0102(const TSharedRef<DataType>& Context)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [ID = Item->ID]
49 Возвращает Context->ID == ID
```

<a id="sym-181458"></a>

## UE::StylusInput::Private::TSharedRefDataContainer::Contains

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputUtils.h, строка 64 · function

```
bool UE::StylusInput::Private::TSharedRefDataContainer::Contains(uint32 ID) const
```

AST · строки 64–72

```
66 Объявляет — ReadScopeLockType ReadLock(RWLock);
67 Объявляет — const TSharedRef<DataType>* Item = Data.FindByPredicate([ID](const TSharedRef<DataType>& Context) { return Context->ID == ID; });
71 Возвращает Item != nullptr
```

<a id="sym-181459"></a>

## UE::StylusInput::Private::TSharedRefDataContainer::Contains::__anon9e2e1a8b0202

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputUtils.h, строка 68 · function

```
UE::StylusInput::Private::TSharedRefDataContainer::Contains::__anon9e2e1a8b0202(const TSharedRef<DataType>& Context)
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [ID]
69 Возвращает Context->ID == ID
```

<a id="sym-181460"></a>

## UE::StylusInput::Private::TSharedRefDataContainer::Get

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputUtils.h, строка 74 · function

```
TSharedPtr<DataType> UE::StylusInput::Private::TSharedRefDataContainer::Get(uint32 ID) const
```

AST · строки 74–82

```
76 Объявляет — ReadScopeLockType ReadLock(RWLock);
77 Объявляет — const TSharedRef<DataType>* Item = Data.FindByPredicate([ID](const TSharedRef<DataType>& Context) { return Context->ID == ID; });
81 Возвращает Item ? Item->ToSharedPtr() : TSharedPtr<DataType>{}
```

<a id="sym-181461"></a>

## UE::StylusInput::Private::TSharedRefDataContainer::Get::__anon9e2e1a8b0302

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputUtils.h, строка 78 · function

```
UE::StylusInput::Private::TSharedRefDataContainer::Get::__anon9e2e1a8b0302(const TSharedRef<DataType>& Context)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [ID]
79 Возвращает Context->ID == ID
```

<a id="sym-181462"></a>

## UE::StylusInput::Private::TSharedRefDataContainer::Remove

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputUtils.h, строка 84 · function

```
bool UE::StylusInput::Private::TSharedRefDataContainer::Remove(uint32 ID)
```

AST · строки 84–98

```
86 Объявляет — int32 Index;
88 Объявляет — ReadScopeLockType ReadLock(RWLock);
89 Записывает в Index значение Data.IndexOfByPredicate([ID](const TSharedRef<DataType>& Tc) { return Tc->ID == ID; })
90 Если (Index == INDEX_NONE)
92   Возвращает false
95 Объявляет — WriteScopeLockType WriteLock(RWLock);
96 Вызывает Data.RemoveAt(Index, EAllowShrinking::No)
97 Возвращает true
```

<a id="sym-181463"></a>

## UE::StylusInput::Private::TSharedRefDataContainer::Remove::__anon9e2e1a8b0402

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputUtils.h, строка 89 · function

```
UE::StylusInput::Private::TSharedRefDataContainer::Remove::__anon9e2e1a8b0402(const TSharedRef<DataType>& Tc)
```

Лямбда AST · строки 89–89

```
89 Захват лямбды — [ID]
89 Возвращает Tc->ID == ID
```

<a id="sym-181464"></a>

## UE::StylusInput::Private::TSharedRefDataContainer::Clear

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputUtils.h, строка 100 · function

```
void UE::StylusInput::Private::TSharedRefDataContainer::Clear()
```

AST · строки 100–104

```
102 Объявляет — WriteScopeLockType WriteLock(RWLock);
103 Вызывает Data.Reset()
```

<a id="sym-181465"></a>

## UE::StylusInput::Private::TSharedRefDataContainer::Update

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputUtils.h, строка 106 · function

```
void UE::StylusInput::Private::TSharedRefDataContainer::Update(const TSharedRefDataContainer<DataType,false> & InData)
```

AST · строки 106–114

```
108 Объявляет — WriteScopeLockType WriteLock(RWLock);
109 Вызывает Data.Reset()
110 Цикл — for (uint32 Index = 0, Num = InData.Num(); Index < Num; ++Index)
112   Вызывает Data.Emplace(InData[Index])
```

<a id="sym-181466"></a>

## UE::StylusInput::Private::TSharedRefDataContainer::Num

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputUtils.h, строка 116 · function

```
uint32 UE::StylusInput::Private::TSharedRefDataContainer::Num() const
```

Возвращает результат Data.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает Data.Num()
```

<a id="sym-181467"></a>

## UE::StylusInput::Private::TSharedRefDataContainer::operator []

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputUtils.h, строка 118 · function

```
const TSharedRef<DataType> & UE::StylusInput::Private::TSharedRefDataContainer::operator [](const uint32 Index) const
```

Возвращает результат индексирования Data значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Data.

Границы Ctags · строки 118–118

```
118 Возвращает Data[Index]
```

<a id="sym-181468"></a>

## UE::StylusInput::Private::TSharedRefDataContainer::FScopeNoLock::FScopeNoLock

Plugins/Editor/StylusInput/Source/StylusInput/Public/StylusInputUtils.h, строка 123 · function

```
UE::StylusInput::Private::TSharedRefDataContainer::FScopeNoLock::FScopeNoLock(FNoLock &)
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-181469"></a>

## UE::StylusInput::DebugWidget::DrawBackground

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugPaintWidget.cpp, строка 12 · function

```
int32 UE::StylusInput::DebugWidget::DrawBackground(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId)
```

AST · строки 12–18

```
14 Объявляет — const FLinearColor BackgroundColor(FVector3f(0.05f));
15 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), FAppStyle::GetBrush(TEXT("WhiteBrush")), ESlateDrawEffect::None, BackgroundColor)
17 Возвращает ++LayerId
```

<a id="sym-181470"></a>

## UE::StylusInput::DebugWidget::DrawCircle

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugPaintWidget.cpp, строка 20 · function

```
void UE::StylusInput::DebugWidget::DrawCircle(FVector2f Position,const float Size,const FLinearColor & Color,const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId)
```

AST · строки 20–29

```
23 Объявляет — const FPaintGeometry PaintGeometry = AllottedGeometry.ToPaintGeometry(Slate::FDeprecateVector2DParameter(Size, Size), FSlateLayoutTransform(Position));
25 Объявляет — FSlateColorBrush ColorBrush = FLinearColor::White;
26 Записывает в ColorBrush.DrawAs значение ESlateBrushDrawType::Type::RoundedBox
28 Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, PaintGeometry, &ColorBrush, ESlateDrawEffect::None, Color)
```

<a id="sym-181471"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::Construct

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugPaintWidget.cpp, строка 31 · function

```
void UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::Construct(const FArguments & Args)
```

Передаёт управление PaintPackets.Reserve с аргументами 1024. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает PaintPackets.Reserve(1024)
```

<a id="sym-181472"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::Add

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugPaintWidget.cpp, строка 36 · function

```
void UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::Add(const FStylusInputPacket & Packet)
```

AST · строки 36–41

```
38 Вызывает PaintPackets.Emplace(FPaintPacket{ FVector2f{Packet.X, Packet.Y}, Packet.NormalPressure, Packet.PenStatus, FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64()) })
```

<a id="sym-181473"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::OnPaint

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugPaintWidget.cpp, строка 43 · function

```
int32 UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 43–51

```
47 Записывает в LayerId значение DrawBackground(AllottedGeometry, OutDrawElements, LayerId)
48 Записывает в LayerId значение DrawPaintPackets(AllottedGeometry, OutDrawElements, LayerId)
50 Возвращает LayerId
```

<a id="sym-181474"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::GetCursor

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugPaintWidget.cpp, строка 53 · function

```
TOptional<EMouseCursor::Type> UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::GetCursor() const
```

AST · строки 53–56

```
55 Возвращает EMouseCursor::Crosshairs
```

<a id="sym-181475"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::DrawPaintPackets

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugPaintWidget.cpp, строка 58 · function

```
int32 UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::DrawPaintPackets(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 58–122

```
60 Если (PaintPackets.IsEmpty())
62   Возвращает LayerId
65 Объявляет — constexpr float MinSize = 2.0f;
66 Объявляет — constexpr float MaxSize = 15.0f;
67 Объявляет — constexpr double FadeOutTimeMSPenDown = 3000.0;
68 Объявляет — constexpr double FadeOutTimeMSPenUp = 1000.0;
70 Объявляет — constexpr FLinearColor ColorPenDown = {0.0f, 0.2f, 1.0f};
71 Объявляет — constexpr FLinearColor ColorPenDownInverted = {1.0f, 0.1f, 0.0f};
72 Объявляет — constexpr FLinearColor ColorPenUp = {0.5f, 0.5f, 0.5f};
74 Объявляет — Slate::FDeprecateVector2DResult WindowPosition = FVector2f::ZeroVector;
75 Объявляет — float DPIScaleFactor = 1.0f;
77 Объявляет — const TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(AsShared());
78 Если (ensure(Window))
80   Записывает в WindowPosition значение Window->GetPaintSpaceGeometry().GetAbsolutePosition()
81   Записывает в DPIScaleFactor значение Window ? Window->GetDPIScaleFactor() : 1.0f
84 Объявляет — const Slate::FDeprecateVector2DResult PaintWidgetPosition = GetPaintSpaceGeometry().GetAbsolutePosition();
85 Объявляет — const FDeprecateSlateVector2D PositionOffset = PaintWidgetPosition - WindowPosition;
87 Объявляет — const double CurrentTimeMS = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64());
89 Объявляет — auto GetOpacity = [FadeOutTimeMSPenDown, FadeOutTimeMSPenUp, CurrentTimeMS](const FPaintPacket& PaintPacket) -> float { const bool bPenIsDown = (PaintPacket.PenStatus & EPenStatus::CursorIsTouching) != EPenStatus::None; const double DeltaTimeMS = CurrentTimeMS - PaintPacket.TimeAddedMS; const double FadeOutTimeMS = bPenIsDown ? FadeOutTimeMSPenDown : FadeOutTimeMSPenUp; return static_cast<float>((FadeOutTimeMS - DeltaTimeMS) / FadeOutTimeMS); };
97 Вызывает OutDrawElements.PushClip(FSlateClippingZone(AllottedGeometry))
99 Перебор — for (const FPaintPacket& PaintPacket : PaintPackets)
101   Если (const float Opacity = GetOpacity(PaintPacket); Opacity > 0.0f)
103     Объявляет — const bool bPenIsDown = (PaintPacket.PenStatus & EPenStatus::CursorIsTouching) != EPenStatus::None;
104     Объявляет — const bool bPenIsInverted = (PaintPacket.PenStatus & EPenStatus::CursorIsInverted) != EPenStatus::None;
106     Объявляет — FLinearColor Color = bPenIsDown ? (bPenIsInverted ? ColorPenDownInverted : ColorPenDown) : ColorPenUp;
107     Записывает в Color.A значение Opacity
109     Объявляет — const float Size = FMath::Max(MinSize, PaintPacket.NormalPressure * MaxSize);
111     Объявляет — const FVector2f TransformedPosition = (PaintPacket.Position - PositionOffset - Size / 2.0f) / DPIScaleFactor;
113     Вызывает DrawCircle(TransformedPosition, Size, Color, AllottedGeometry, OutDrawElements, LayerId)
117 Вызывает OutDrawElements.PopClip()
119 Вызывает PaintPackets.RemoveAll([&GetOpacity](const FPaintPacket& PaintPacket) { return GetOpacity(PaintPacket) <= 0.0f; })
121 Возвращает ++LayerId
```

<a id="sym-181476"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::DrawPaintPackets::__anon0284cd230102

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugPaintWidget.cpp, строка 90 · function

```
float UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::DrawPaintPackets::__anon0284cd230102(const FPaintPacket& PaintPacket)
```

Лямбда AST · строки 90–95

```
89 Захват лямбды — [FadeOutTimeMSPenDown, FadeOutTimeMSPenUp, CurrentTimeMS]
91 Объявляет — const bool bPenIsDown = (PaintPacket.PenStatus & EPenStatus::CursorIsTouching) != EPenStatus::None;
92 Объявляет — const double DeltaTimeMS = CurrentTimeMS - PaintPacket.TimeAddedMS;
93 Объявляет — const double FadeOutTimeMS = bPenIsDown ? FadeOutTimeMSPenDown : FadeOutTimeMSPenUp;
94 Возвращает static_cast<float>((FadeOutTimeMS - DeltaTimeMS) / FadeOutTimeMS)
```

<a id="sym-181477"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::DrawPaintPackets::__anon0284cd230202

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugPaintWidget.cpp, строка 119 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::DrawPaintPackets::__anon0284cd230202(const FPaintPacket& PaintPacket)
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — [&GetOpacity]
119 Возвращает GetOpacity(PaintPacket) <= 0.0f
```

<a id="sym-181478"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::SLATE_BEGIN_ARGS

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugPaintWidget.h, строка 19 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::SLATE_BEGIN_ARGS(SStylusInputDebugPaintWidget)
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-181479"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::SLATE_END_ARGS

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugPaintWidget.h, строка 23 · prototype

```
UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-181480"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::Add

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugPaintWidget.h, строка 27 · prototype

```
void UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::Add(const FStylusInputPacket & Packet)
```

[Разбор связанной реализации](symbols-0182.md#sym-181472)

<a id="sym-181481"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::OnPaint

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugPaintWidget.h, строка 29 · prototype

```
int32 UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0182.md#sym-181473)

<a id="sym-181482"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::GetCursor

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugPaintWidget.h, строка 32 · prototype

```
TOptional<EMouseCursor::Type> UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::GetCursor() const
```

[Разбор связанной реализации](symbols-0182.md#sym-181474)

<a id="sym-181483"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::DrawPaintPackets

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugPaintWidget.h, строка 43 · prototype

```
int32 UE::StylusInput::DebugWidget::SStylusInputDebugPaintWidget::DrawPaintPackets(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0182.md#sym-181475)

<a id="sym-181484"></a>

## UE::StylusInput::DebugWidget::DECLARE_LOG_CATEGORY_EXTERN

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 23 · prototype

```
UE::StylusInput::DebugWidget::DECLARE_LOG_CATEGORY_EXTERN(LogStylusInputDebugWidget,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-181485"></a>

## UE::StylusInput::DebugWidget::LogError

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 27 · function

```
void UE::StylusInput::DebugWidget::LogError(const FString & Message)
```

Передаёт управление UE_LOGF с аргументами LogStylusInputDebugWidget, Error, "%ls", *Message. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает UE_LOGF(LogStylusInputDebugWidget, Error, "%ls", *Message)
```

<a id="sym-181486"></a>

## UE::StylusInput::DebugWidget::LogWarning

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 32 · function

```
void UE::StylusInput::DebugWidget::LogWarning(const FString & Message)
```

Передаёт управление UE_LOGF с аргументами LogStylusInputDebugWidget, Warning, "%ls", *Message. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает UE_LOGF(LogStylusInputDebugWidget, Warning, "%ls", *Message)
```

<a id="sym-181487"></a>

## UE::StylusInput::DebugWidget::LogVerbose

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 37 · function

```
void UE::StylusInput::DebugWidget::LogVerbose(const FString & Message)
```

Передаёт управление UE_LOGF с аргументами LogStylusInputDebugWidget, Verbose, "%ls", *Message. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает UE_LOGF(LogStylusInputDebugWidget, Verbose, "%ls", *Message)
```

<a id="sym-181488"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 42 · function

```
void UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct(const FArguments &)
```

AST · строки 42–498

```
44 Записывает в Interface значение [] { const TArray<FName> Interfaces = GetAvailableInterfaces(); return Interfaces.IsEmpty() ? NAME_None : Interfaces[0]; }()
51 Вызывает RegisterActiveTimer( 0.0f, FWidgetActiveTimerDelegate::CreateLambda([this](double, float) { AcquireStylusInput(); RegisterEventHandler(); return EActiveTimerReturnType::Stop; }))
60 Объявляет — TSharedPtr<SVerticalBox> TopLeftOverlay;
61 Объявляет — TSharedPtr<SVerticalBox> BottomLeftOverlay;
63 Операция — ChildSlot .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SSplitter) .PhysicalSplitterHandleSize(2.0f) + SSplitter::Slot() [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(PaintWidget, SStylusInputDebugPaintWidget) ] + SOverlay::Slot() .Padding(2.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(TopLeftOverlay, SVerticalBox) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNullWidget::NullWidget ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SComboButton) .OnGetMenuContent(this, &SStylusInputDebugWidget::GetInterfaceMenu) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([&Interface = Interface] { return Interface == NAME_None ? FText::FromString("<not available>") : FText::FromName(Interface); }) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SComboButton) .OnGetMenuContent(this, &SStylusInputDebugWidget::GetEventHandlerThreadMenu) .ButtonContent() [ SNew(STextBlock) .Text_Lambda([&EventHandlerThread = EventHandlerThread] { return FText::FromString( EventHandlerThread == EEventHandlerThread::Asynchronous ? "Asynchronous" : "On Game Thread"); }) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNullWidget::NullWidget ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNullWidget::NullWidget ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(BottomLeftOverlay, SVerticalBox) ] ] ] ] + SSplitter::Slot() .Value(0.2f) [ SNew(SMultiLineEditableText) .IsReadOnly(true) .Text_Lambda([&DebugMessages = DebugMessages] { return FText::FromString(DebugMessages); }) .VScrollBar(SNew(SScrollBar).Orientation(Orient_Vertical).AlwaysShowScrollbar(true).Thickness(10)) ] ]
161 Объявляет — auto AddToOverlay = [](const TSharedPtr<SVerticalBox>& Box, TFunction<FText()>&& Text) { Box->AddSlot() .AutoHeight() [ SNew(STextBlock) .Text_Lambda(MoveTemp(Text)) ]; };
171 Объявляет — auto AddToOverlayWithVisibility = [&bIsSet = LastPacketData.bIsSet, &TabletContext = LastPacketData.TabletContext](const TSharedPtr<SVerticalBox>& Box, ETabletSupportedProperties Property, TFunction<FText()>&& Text) { Box->AddSlot() .AutoHeight() [ SNew(STextBlock) .Visibility_Lambda([&bIsSet, &TabletContext, Property] { return bIsSet && TabletContext && (TabletContext->GetSupportedProperties() & Property) != ETabletSupportedProperties::None ? EVisibility::Visible : EVisibility::Collapsed; }) .Text_Lambda(MoveTemp(Text)) ]; };
188 Вызывает AddToOverlay(TopLeftOverlay, [&StylusInput = StylusInput] { return StylusInput ? FText::Format(LOCTEXT("Instance", "Instance: {0}"), StylusInput->GetName()) : FText(); })
196 Вызывает AddToOverlay(TopLeftOverlay, [&TabletContext = LastPacketData.TabletContext] { return TabletContext ? FText::Format(LOCTEXT("TabletID", "Tablet ID: {0}"), TabletContext->GetID()) : FText(); })
204 Вызывает AddToOverlay(TopLeftOverlay, [&TabletContext = LastPacketData.TabletContext] { return TabletContext ? FText::Format( LOCTEXT("TabletName", "Tablet Name: {0}"), FText::FromString([&TabletContext] { const FString Name = TabletContext->GetName(); return !Name.IsEmpty() ? Name : "<empty>"; }())) : FText(); })
218 Вызывает AddToOverlay(TopLeftOverlay, [&TabletContext = LastPacketData.TabletContext] { if (TabletContext) { const FIntRect InputRectangle = TabletContext->GetInputRectangle(); return FText::Format( LOCTEXT("TabletInputRectangle", "Tablet Input Rectangle: ({0}, {1}) x ({2}, {3})"), InputRectangle.Min.X, InputRectangle.Min.Y, InputRectangle.Max.X, InputRectangle.Max.Y); } return FText(); })
231 Вызывает AddToOverlay(TopLeftOverlay, [&TabletContext = LastPacketData.TabletContext] { if (TabletContext) { const ETabletHardwareCapabilities Capabilities = TabletContext->GetHardwareCapabilities(); FString CapabilitiesStr; if (Capabilities == ETabletHardwareCapabilities::None) { CapabilitiesStr = "None"; } else { if ((Capabilities & ETabletHardwareCapabilities::Integrated) != ETabletHardwareCapabilities::None) { CapabilitiesStr += "Integrated"; } if ((Capabilities & ETabletHardwareCapabilities::CursorMustTouch) != ETabletHardwareCapabilities::None) { CapabilitiesStr += CapabilitiesStr.IsEmpty() ? "CursorMustTouch" : ", CursorMustTouch"; } if ((Capabilities & ETabletHardwareCapabilities::HardProximity) != ETabletHardwareCapabilities::None) { CapabilitiesStr += CapabilitiesStr.IsEmpty() ? "HardProximity" : ", HardProximity"; } if ((Capabilities & ETabletHardwareCapabilities::CursorsHavePhysicalIds) != ETabletHardwareCapabilities::None) { CapabilitiesStr += CapabilitiesStr.IsEmpty() ? "CursorsHavePhysicalIds" : ", CursorsHavePhysicalIds"; } } if (CapabilitiesStr.IsEmpty()) { CapabilitiesStr = FString::Format(TEXT("Unknown ({0})"), { static_cast<std::underlying_type_t<ETabletHardwareCapabilities>>( Capabilities) }); } return FText::Format( LOCTEXT("TabletHardwareCapabilities", "Tablet Hardware Capabilities: {0}"), FText::FromString(CapabilitiesStr)); } return FText(); })
277 Вызывает AddToOverlay(TopLeftOverlay, [&StylusInfo = LastPacketData.StylusInfo] { return StylusInfo ? FText::Format(LOCTEXT("StylusID", "Stylus ID: {0}"), StylusInfo->GetID()) : FText(); })
285 Вызывает AddToOverlay(TopLeftOverlay, [&StylusInfo = LastPacketData.StylusInfo] { return StylusInfo ? FText::Format( LOCTEXT("StylusName", "Stylus Name: {0}"), FText::FromString([&StylusInfo] { const FString Name = StylusInfo->GetName(); return !Name.IsEmpty() ? Name : "<empty>"; }())) : FText(); })
299 Вызывает AddToOverlay(TopLeftOverlay, [&StylusInfo = LastPacketData.StylusInfo] { if (StylusInfo) { FString ButtonsString = "<none>"; for (int32 Index = 0, Num = StylusInfo->GetNumButtons(); Index < Num; ++Index) { if (const auto* Button = StylusInfo->GetButton(Index)) { const FString Name = Button->GetName(); if (Index == 0) { ButtonsString = !Name.IsEmpty() ? Name : "<unknown>"; } else { ButtonsString += ", " + (!Name.IsEmpty() ? Name : "<unknown>"); } } } return FText::Format(LOCTEXT("StylusButtons", "Stylus Buttons: {0}"), FText::FromString(ButtonsString)); } return FText(); })
325 Вызывает AddToOverlay(BottomLeftOverlay, [&TabletContext = LastPacketData.TabletContext, &StylusInput = StylusInput, &EventHandlerThread = EventHandlerThread] { if (TabletContext && StylusInput) { return FText::Format( LOCTEXT("PacketsPerSecond", "Packets Per Second: {0}"), FMath::RoundToInt32(StylusInput->GetPacketsPerSecond(EventHandlerThread))); } return FText(); })
337 Вызывает AddToOverlayWithVisibility(BottomLeftOverlay, ETabletSupportedProperties::TimerTick, [&TimerTick = LastPacketData.Packet.TimerTick] { return FText::Format(LOCTEXT("TimerTick", "Timer Tick: {0}"), TimerTick); })
343 Вызывает AddToOverlayWithVisibility(BottomLeftOverlay, ETabletSupportedProperties::SerialNumber, [&SerialNumber = LastPacketData.Packet.SerialNumber] { return FText::Format(LOCTEXT("SerialNumber", "Serial Number: {0}"), SerialNumber); })
349 Вызывает AddToOverlay(BottomLeftOverlay, [&bIsSet = LastPacketData.bIsSet, &PenStatus = LastPacketData.Packet.PenStatus] { if (bIsSet) { FString PenStatusStr; if (PenStatus == EPenStatus::None) { PenStatusStr = "None"; } else { if ((PenStatus & EPenStatus::CursorIsTouching) != EPenStatus::None) { PenStatusStr += "CursorIsTouching"; } if ((PenStatus & EPenStatus::CursorIsInverted) != EPenStatus::None) { PenStatusStr += PenStatusStr.IsEmpty() ? "CursorIsInverted" : " & CursorIsInverted"; } if ((PenStatus & EPenStatus::NotUsed) != EPenStatus::None) { PenStatusStr += PenStatusStr.IsEmpty() ? "NotUsed" : " & NotUsed"; } if ((PenStatus & EPenStatus::BarrelButtonPressed) != EPenStatus::None) { PenStatusStr += PenStatusStr.IsEmpty() ? "BarrelButtonPressed" : " & BarrelButtonPressed"; } } if (PenStatusStr.IsEmpty()) { PenStatusStr = FString::Format(TEXT("Unknown ({0})"), { static_cast<std::underlying_type_t<EPenStatus>>(PenStatus) }); } return FText::Format(LOCTEXT("PenStatus", "Pen Status: {0}"), FText::FromString(PenStatusStr)); } return FText(); })
391 Вызывает AddToOverlayWithVisibility(BottomLeftOverlay, ETabletSupportedProperties::X, [&X = LastPacketData.Packet.X] { return FText::Format(LOCTEXT("X", "X: {0}"), X); })
397 Вызывает AddToOverlayWithVisibility(BottomLeftOverlay, ETabletSupportedProperties::Y, [&Y = LastPacketData.Packet.Y] { return FText::Format(LOCTEXT("Y", "Y: {0}"), Y); })
403 Вызывает AddToOverlayWithVisibility(BottomLeftOverlay, ETabletSupportedProperties::Z, [&Z = LastPacketData.Packet.Z] { return FText::Format(LOCTEXT("Z", "Z: {0}"), Z); })
409 Вызывает AddToOverlayWithVisibility(BottomLeftOverlay, ETabletSupportedProperties::NormalPressure, [&NormalPressure = LastPacketData.Packet.NormalPressure] { return FText::Format(LOCTEXT("NormalPressure", "Normal Pressure: {0}"), NormalPressure); })
415 Вызывает AddToOverlayWithVisibility(BottomLeftOverlay, ETabletSupportedProperties::TangentPressure, [&TangentPressure = LastPacketData.Packet.TangentPressure] { return FText::Format(LOCTEXT("TangentPressure", "Tangent Pressure: {0}"), TangentPressure); })
421 Вызывает AddToOverlayWithVisibility(BottomLeftOverlay, ETabletSupportedProperties::ButtonPressure, [&ButtonPressure = LastPacketData.Packet.ButtonPressure] { return FText::Format(LOCTEXT("ButtonPressure", "Button Pressure: {0}"), ButtonPressure); })
427 Вызывает AddToOverlayWithVisibility(BottomLeftOverlay, ETabletSupportedProperties::XTiltOrientation, [&XTiltOrientation = LastPacketData.Packet.XTiltOrientation] { return FText::Format(LOCTEXT("XTiltOrientation", "X Tilt Orientation: {0}\u00B0"), XTiltOrientation); })
433 Вызывает AddToOverlayWithVisibility(BottomLeftOverlay, ETabletSupportedProperties::YTiltOrientation, [&YTiltOrientation = LastPacketData.Packet.YTiltOrientation] { return FText::Format(LOCTEXT("YTiltOrientation", "Y Tilt Orientation: {0}\u00B0"), YTiltOrientation); })
439 Вызывает AddToOverlayWithVisibility(BottomLeftOverlay, ETabletSupportedProperties::AzimuthOrientation, [&AzimuthOrientation = LastPacketData.Packet.AzimuthOrientation] { return FText::Format(LOCTEXT("AzimuthOrientation", "Azimuth Orientation: {0}\u00B0"), AzimuthOrientation); })
445 Вызывает AddToOverlayWithVisibility(BottomLeftOverlay, ETabletSupportedProperties::AltitudeOrientation, [&AltitudeOrientation = LastPacketData.Packet.AltitudeOrientation] { return FText::Format(LOCTEXT("AltitudeOrientation", "Altitude Orientation: {0}\u00B0"), AltitudeOrientation); })
451 Вызывает AddToOverlayWithVisibility(BottomLeftOverlay, ETabletSupportedProperties::TwistOrientation, [&TwistOrientation = LastPacketData.Packet.TwistOrientation] { return FText::Format(LOCTEXT("TwistOrientation", "Twist Orientation: {0}\u00B0"), TwistOrientation); })
457 Вызывает AddToOverlayWithVisibility(BottomLeftOverlay, ETabletSupportedProperties::PitchRotation, [&PitchRotation = LastPacketData.Packet.PitchRotation] { return FText::Format(LOCTEXT("PitchRotation", "Pitch Rotation: {0}"), PitchRotation); })
463 Вызывает AddToOverlayWithVisibility(BottomLeftOverlay, ETabletSupportedProperties::RollRotation, [&RollRotation = LastPacketData.Packet.RollRotation] { return FText::Format(LOCTEXT("RollRotation", "Roll Rotation: {0}"), RollRotation); })
469 Вызывает AddToOverlayWithVisibility(BottomLeftOverlay, ETabletSupportedProperties::YawRotation, [&YawRotation = LastPacketData.Packet.YawRotation] { return FText::Format(LOCTEXT("YawRotation", "Yaw Rotation: {0}"), YawRotation); })
475 Вызывает AddToOverlayWithVisibility(BottomLeftOverlay, ETabletSupportedProperties::Width, [&Width = LastPacketData.Packet.Width] { return FText::Format(LOCTEXT("Width", "Width: {0}"), Width); })
481 Вызывает AddToOverlayWithVisibility(BottomLeftOverlay, ETabletSupportedProperties::Height, [&Height = LastPacketData.Packet.Height] { return FText::Format(LOCTEXT("Height", "Height: {0}"), Height); })
487 Вызывает AddToOverlayWithVisibility(BottomLeftOverlay, ETabletSupportedProperties::FingerContactConfidence, [&FingerContactConfidence = LastPacketData.Packet.FingerContactConfidence] { return FText::Format(LOCTEXT("FingerContactConfidence", "Finger Contact Confidence: {0}"), FingerContactConfidence); })
493 Вызывает AddToOverlayWithVisibility(BottomLeftOverlay, ETabletSupportedProperties::DeviceContactID, [&DeviceContactID = LastPacketData.Packet.DeviceContactID] { return FText::Format(LOCTEXT("DeviceContactID", "Device Contact ID: {0}"), DeviceContactID); })
```

<a id="sym-181489"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870102

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 45 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870102
```

Лямбда AST · строки 45–48

```
44 Захват лямбды — []
46 Объявляет — const TArray<FName> Interfaces = GetAvailableInterfaces();
47 Возвращает Interfaces.IsEmpty() ? NAME_None : Interfaces[0]
```

<a id="sym-181490"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870202

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 54 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870202(double, float)
```

Лямбда AST · строки 54–58

```
53 Захват лямбды — [this]
55 Вызывает AcquireStylusInput()
56 Вызывает RegisterEventHandler()
57 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-181491"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870302

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 107 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870302
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [&Interface = Interface]
108 Возвращает Interface == NAME_None ? FText::FromString("<not available>") : FText::FromName(Interface)
```

<a id="sym-181492"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870402

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 121 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870402
```

Лямбда AST · строки 121–124

```
120 Захват лямбды — [&EventHandlerThread = EventHandlerThread]
122 Возвращает FText::FromString( EventHandlerThread == EEventHandlerThread::Asynchronous ? "Asynchronous" : "On Game Thread")
```

<a id="sym-181493"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870502

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 156 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870502
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — [&DebugMessages = DebugMessages]
156 Возвращает FText::FromString(DebugMessages)
```

<a id="sym-181494"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870602

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 162 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870602(const TSharedPtr<SVerticalBox>& Box, TFunction<FText()>&& Text)
```

Лямбда AST · строки 162–169

```
161 Захват лямбды — []
163 Операция — Box->AddSlot() .AutoHeight() [ SNew(STextBlock) .Text_Lambda(MoveTemp(Text)) ]
```

<a id="sym-181495"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870702

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 172 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870702(const TSharedPtr<SVerticalBox>& Box, ETabletSupportedProperties Property, TFunction<FText()>&& Text)
```

Лямбда AST · строки 172–186

```
171 Захват лямбды — [&bIsSet = LastPacketData.bIsSet, &TabletContext = LastPacketData.TabletContext]
173 Операция — Box->AddSlot() .AutoHeight() [ SNew(STextBlock) .Visibility_Lambda([&bIsSet, &TabletContext, Property] { return bIsSet && TabletContext && (TabletContext->GetSupportedProperties() & Property) != ETabletSupportedProperties::None ? EVisibility::Visible : EVisibility::Collapsed; }) .Text_Lambda(MoveTemp(Text)) ]
```

<a id="sym-181496"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870702::__anonc0b4bc870802

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 178 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870702::__anonc0b4bc870802
```

Лямбда AST · строки 178–183

```
177 Захват лямбды — [&bIsSet, &TabletContext, Property]
179 Возвращает bIsSet && TabletContext && (TabletContext->GetSupportedProperties() & Property) != ETabletSupportedProperties::None ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-181497"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870902

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 190 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870902
```

Лямбда AST · строки 190–194

```
189 Захват лямбды — [&StylusInput = StylusInput]
191 Возвращает StylusInput ? FText::Format(LOCTEXT("Instance", "Instance: {0}"), StylusInput->GetName()) : FText()
```

<a id="sym-181498"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870a02

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 198 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870a02
```

Лямбда AST · строки 198–202

```
197 Захват лямбды — [&TabletContext = LastPacketData.TabletContext]
199 Возвращает TabletContext ? FText::Format(LOCTEXT("TabletID", "Tablet ID: {0}"), TabletContext->GetID()) : FText()
```

<a id="sym-181499"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870b02

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 206 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870b02
```

Лямбда AST · строки 206–216

```
205 Захват лямбды — [&TabletContext = LastPacketData.TabletContext]
207 Возвращает TabletContext ? FText::Format( LOCTEXT("TabletName", "Tablet Name: {0}"), FText::FromString([&TabletContext] { const FString Name = TabletContext->GetName(); return !Name.IsEmpty() ? Name : "<empty>"; }())) : FText()
```

<a id="sym-181500"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870b02::__anonc0b4bc870c02

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 211 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870b02::__anonc0b4bc870c02
```

Лямбда AST · строки 211–214

```
210 Захват лямбды — [&TabletContext]
212 Объявляет — const FString Name = TabletContext->GetName();
213 Возвращает !Name.IsEmpty() ? Name : "<empty>"
```

<a id="sym-181501"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870d02

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 220 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870d02
```

Лямбда AST · строки 220–229

```
219 Захват лямбды — [&TabletContext = LastPacketData.TabletContext]
221 Если (TabletContext)
223   Объявляет — const FIntRect InputRectangle = TabletContext->GetInputRectangle();
224   Возвращает FText::Format( LOCTEXT("TabletInputRectangle", "Tablet Input Rectangle: ({0}, {1}) x ({2}, {3})"), InputRectangle.Min.X, InputRectangle.Min.Y, InputRectangle.Max.X, InputRectangle.Max.Y)
228 Возвращает FText()
```

<a id="sym-181502"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870e02

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 233 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870e02
```

Лямбда AST · строки 233–275

```
232 Захват лямбды — [&TabletContext = LastPacketData.TabletContext]
234 Если (TabletContext)
236   Объявляет — const ETabletHardwareCapabilities Capabilities = TabletContext->GetHardwareCapabilities();
238   Объявляет — FString CapabilitiesStr;
239   Если (Capabilities == ETabletHardwareCapabilities::None)
241     Записывает в CapabilitiesStr значение "None"
243   Иначе
245     Если ((Capabilities & ETabletHardwareCapabilities::Integrated) != ETabletHardwareCapabilities::None)
247       Обновляет CapabilitiesStr операцией += с "Integrated"
249     Если ((Capabilities & ETabletHardwareCapabilities::CursorMustTouch) != ETabletHardwareCapabilities::None)
251       Обновляет CapabilitiesStr операцией += с CapabilitiesStr.IsEmpty() ? "CursorMustTouch" : ", CursorMustTouch"
253     Если ((Capabilities & ETabletHardwareCapabilities::HardProximity) != ETabletHardwareCapabilities::None)
255       Обновляет CapabilitiesStr операцией += с CapabilitiesStr.IsEmpty() ? "HardProximity" : ", HardProximity"
257     Если ((Capabilities & ETabletHardwareCapabilities::CursorsHavePhysicalIds) != ETabletHardwareCapabilities::None)
259       Обновляет CapabilitiesStr операцией += с CapabilitiesStr.IsEmpty() ? "CursorsHavePhysicalIds" : ", CursorsHavePhysicalIds"
263   Если (CapabilitiesStr.IsEmpty())
265     Записывает в CapabilitiesStr значение FString::Format(TEXT("Unknown ({0})"), { static_cast<std::underlying_type_t<ETabletHardwareCapabilities>>( Capabilities) })
271   Возвращает FText::Format( LOCTEXT("TabletHardwareCapabilities", "Tablet Hardware Capabilities: {0}"), FText::FromString(CapabilitiesStr))
274 Возвращает FText()
```

<a id="sym-181503"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870f02

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 279 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc870f02
```

Лямбда AST · строки 279–283

```
278 Захват лямбды — [&StylusInfo = LastPacketData.StylusInfo]
280 Возвращает StylusInfo ? FText::Format(LOCTEXT("StylusID", "Stylus ID: {0}"), StylusInfo->GetID()) : FText()
```

<a id="sym-181504"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871002

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 287 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871002
```

Лямбда AST · строки 287–297

```
286 Захват лямбды — [&StylusInfo = LastPacketData.StylusInfo]
288 Возвращает StylusInfo ? FText::Format( LOCTEXT("StylusName", "Stylus Name: {0}"), FText::FromString([&StylusInfo] { const FString Name = StylusInfo->GetName(); return !Name.IsEmpty() ? Name : "<empty>"; }())) : FText()
```

<a id="sym-181505"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871002::__anonc0b4bc871102

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 292 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871002::__anonc0b4bc871102
```

Лямбда AST · строки 292–295

```
291 Захват лямбды — [&StylusInfo]
293 Объявляет — const FString Name = StylusInfo->GetName();
294 Возвращает !Name.IsEmpty() ? Name : "<empty>"
```

<a id="sym-181506"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871202

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 301 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871202
```

Лямбда AST · строки 301–323

```
300 Захват лямбды — [&StylusInfo = LastPacketData.StylusInfo]
302 Если (StylusInfo)
304   Объявляет — FString ButtonsString = "<none>";
305   Цикл — for (int32 Index = 0, Num = StylusInfo->GetNumButtons(); Index < Num; ++Index)
307     Если (const auto* Button = StylusInfo->GetButton(Index))
309       Объявляет — const FString Name = Button->GetName();
310       Если (Index == 0)
312         Записывает в ButtonsString значение !Name.IsEmpty() ? Name : "<unknown>"
314       Иначе
316         Обновляет ButtonsString операцией += с ", " + (!Name.IsEmpty() ? Name : "<unknown>")
320   Возвращает FText::Format(LOCTEXT("StylusButtons", "Stylus Buttons: {0}"), FText::FromString(ButtonsString))
322 Возвращает FText()
```

<a id="sym-181507"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871302

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 327 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871302
```

Лямбда AST · строки 327–335

```
326 Захват лямбды — [&TabletContext = LastPacketData.TabletContext, &StylusInput = StylusInput, &EventHandlerThread = EventHandlerThread]
328 Если (TabletContext && StylusInput)
330   Возвращает FText::Format( LOCTEXT("PacketsPerSecond", "Packets Per Second: {0}"), FMath::RoundToInt32(StylusInput->GetPacketsPerSecond(EventHandlerThread)))
334 Возвращает FText()
```

<a id="sym-181508"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871402

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 339 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871402
```

Лямбда AST · строки 339–341

```
338 Захват лямбды — [&TimerTick = LastPacketData.Packet.TimerTick]
340 Возвращает FText::Format(LOCTEXT("TimerTick", "Timer Tick: {0}"), TimerTick)
```

<a id="sym-181509"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871502

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 345 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871502
```

Лямбда AST · строки 345–347

```
344 Захват лямбды — [&SerialNumber = LastPacketData.Packet.SerialNumber]
346 Возвращает FText::Format(LOCTEXT("SerialNumber", "Serial Number: {0}"), SerialNumber)
```

<a id="sym-181510"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871602

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 351 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871602
```

Лямбда AST · строки 351–389

```
350 Захват лямбды — [&bIsSet = LastPacketData.bIsSet, &PenStatus = LastPacketData.Packet.PenStatus]
352 Если (bIsSet)
354   Объявляет — FString PenStatusStr;
355   Если (PenStatus == EPenStatus::None)
357     Записывает в PenStatusStr значение "None"
359   Иначе
361     Если ((PenStatus & EPenStatus::CursorIsTouching) != EPenStatus::None)
363       Обновляет PenStatusStr операцией += с "CursorIsTouching"
365     Если ((PenStatus & EPenStatus::CursorIsInverted) != EPenStatus::None)
367       Обновляет PenStatusStr операцией += с PenStatusStr.IsEmpty() ? "CursorIsInverted" : " & CursorIsInverted"
369     Если ((PenStatus & EPenStatus::NotUsed) != EPenStatus::None)
371       Обновляет PenStatusStr операцией += с PenStatusStr.IsEmpty() ? "NotUsed" : " & NotUsed"
373     Если ((PenStatus & EPenStatus::BarrelButtonPressed) != EPenStatus::None)
375       Обновляет PenStatusStr операцией += с PenStatusStr.IsEmpty() ? "BarrelButtonPressed" : " & BarrelButtonPressed"
379   Если (PenStatusStr.IsEmpty())
381     Записывает в PenStatusStr значение FString::Format(TEXT("Unknown ({0})"), { static_cast<std::underlying_type_t<EPenStatus>>(PenStatus) })
386   Возвращает FText::Format(LOCTEXT("PenStatus", "Pen Status: {0}"), FText::FromString(PenStatusStr))
388 Возвращает FText()
```

<a id="sym-181511"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871702

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 393 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871702
```

Лямбда AST · строки 393–395

```
392 Захват лямбды — [&X = LastPacketData.Packet.X]
394 Возвращает FText::Format(LOCTEXT("X", "X: {0}"), X)
```

<a id="sym-181512"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871802

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 399 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871802
```

Лямбда AST · строки 399–401

```
398 Захват лямбды — [&Y = LastPacketData.Packet.Y]
400 Возвращает FText::Format(LOCTEXT("Y", "Y: {0}"), Y)
```

<a id="sym-181513"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871902

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 405 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871902
```

Лямбда AST · строки 405–407

```
404 Захват лямбды — [&Z = LastPacketData.Packet.Z]
406 Возвращает FText::Format(LOCTEXT("Z", "Z: {0}"), Z)
```

<a id="sym-181514"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871a02

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 411 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871a02
```

Лямбда AST · строки 411–413

```
410 Захват лямбды — [&NormalPressure = LastPacketData.Packet.NormalPressure]
412 Возвращает FText::Format(LOCTEXT("NormalPressure", "Normal Pressure: {0}"), NormalPressure)
```

<a id="sym-181515"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871b02

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 417 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871b02
```

Лямбда AST · строки 417–419

```
416 Захват лямбды — [&TangentPressure = LastPacketData.Packet.TangentPressure]
418 Возвращает FText::Format(LOCTEXT("TangentPressure", "Tangent Pressure: {0}"), TangentPressure)
```

<a id="sym-181516"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871c02

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 423 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871c02
```

Лямбда AST · строки 423–425

```
422 Захват лямбды — [&ButtonPressure = LastPacketData.Packet.ButtonPressure]
424 Возвращает FText::Format(LOCTEXT("ButtonPressure", "Button Pressure: {0}"), ButtonPressure)
```

<a id="sym-181517"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871d02

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 429 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871d02
```

Лямбда AST · строки 429–431

```
428 Захват лямбды — [&XTiltOrientation = LastPacketData.Packet.XTiltOrientation]
430 Возвращает FText::Format(LOCTEXT("XTiltOrientation", "X Tilt Orientation: {0}\u00B0"), XTiltOrientation)
```

<a id="sym-181518"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871e02

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 435 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871e02
```

Лямбда AST · строки 435–437

```
434 Захват лямбды — [&YTiltOrientation = LastPacketData.Packet.YTiltOrientation]
436 Возвращает FText::Format(LOCTEXT("YTiltOrientation", "Y Tilt Orientation: {0}\u00B0"), YTiltOrientation)
```

<a id="sym-181519"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871f02

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 441 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc871f02
```

Лямбда AST · строки 441–443

```
440 Захват лямбды — [&AzimuthOrientation = LastPacketData.Packet.AzimuthOrientation]
442 Возвращает FText::Format(LOCTEXT("AzimuthOrientation", "Azimuth Orientation: {0}\u00B0"), AzimuthOrientation)
```

<a id="sym-181520"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc872002

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 447 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc872002
```

Лямбда AST · строки 447–449

```
446 Захват лямбды — [&AltitudeOrientation = LastPacketData.Packet.AltitudeOrientation]
448 Возвращает FText::Format(LOCTEXT("AltitudeOrientation", "Altitude Orientation: {0}\u00B0"), AltitudeOrientation)
```

<a id="sym-181521"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc872102

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 453 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc872102
```

Лямбда AST · строки 453–455

```
452 Захват лямбды — [&TwistOrientation = LastPacketData.Packet.TwistOrientation]
454 Возвращает FText::Format(LOCTEXT("TwistOrientation", "Twist Orientation: {0}\u00B0"), TwistOrientation)
```

<a id="sym-181522"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc872202

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 459 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc872202
```

Лямбда AST · строки 459–461

```
458 Захват лямбды — [&PitchRotation = LastPacketData.Packet.PitchRotation]
460 Возвращает FText::Format(LOCTEXT("PitchRotation", "Pitch Rotation: {0}"), PitchRotation)
```

<a id="sym-181523"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc872302

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 465 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc872302
```

Лямбда AST · строки 465–467

```
464 Захват лямбды — [&RollRotation = LastPacketData.Packet.RollRotation]
466 Возвращает FText::Format(LOCTEXT("RollRotation", "Roll Rotation: {0}"), RollRotation)
```

<a id="sym-181524"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc872402

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 471 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc872402
```

Лямбда AST · строки 471–473

```
470 Захват лямбды — [&YawRotation = LastPacketData.Packet.YawRotation]
472 Возвращает FText::Format(LOCTEXT("YawRotation", "Yaw Rotation: {0}"), YawRotation)
```

<a id="sym-181525"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc872502

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 477 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc872502
```

Лямбда AST · строки 477–479

```
476 Захват лямбды — [&Width = LastPacketData.Packet.Width]
478 Возвращает FText::Format(LOCTEXT("Width", "Width: {0}"), Width)
```

<a id="sym-181526"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc872602

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 483 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc872602
```

Лямбда AST · строки 483–485

```
482 Захват лямбды — [&Height = LastPacketData.Packet.Height]
484 Возвращает FText::Format(LOCTEXT("Height", "Height: {0}"), Height)
```

<a id="sym-181527"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc872702

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 489 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc872702
```

Лямбда AST · строки 489–491

```
488 Захват лямбды — [&FingerContactConfidence = LastPacketData.Packet.FingerContactConfidence]
490 Возвращает FText::Format(LOCTEXT("FingerContactConfidence", "Finger Contact Confidence: {0}"), FingerContactConfidence)
```

<a id="sym-181528"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc872802

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 495 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct::__anonc0b4bc872802
```

Лямбда AST · строки 495–497

```
494 Захват лямбды — [&DeviceContactID = LastPacketData.Packet.DeviceContactID]
496 Возвращает FText::Format(LOCTEXT("DeviceContactID", "Device Contact ID: {0}"), DeviceContactID)
```

<a id="sym-181529"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::NotifyWidgetRelocated

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 500 · function

```
void UE::StylusInput::DebugWidget::SStylusInputDebugWidget::NotifyWidgetRelocated()
```

AST · строки 500–519

```
502 Если (const TSharedPtr<SWindow> PrevWindow = StylusInputWindow.Pin())
504   Если (const TSharedPtr<SWindow> CurrentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared()))
506     Если (PrevWindow.Get() == CurrentWindow.Get())
509       Завершает вызов без значения
514 Вызывает UnregisterEventHandler()
515 Вызывает ReleaseStylusInput()
517 Вызывает AcquireStylusInput()
518 Вызывает RegisterEventHandler()
```

<a id="sym-181530"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::AcquireStylusInput

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 521 · function

```
void UE::StylusInput::DebugWidget::SStylusInputDebugWidget::AcquireStylusInput()
```

AST · строки 521–546

```
523 Если (StylusInput)
525   Вызывает LogWarning("Stylus input instance has already been acquired.")
526   Завершает вызов без значения
529 Вызывает check(FSlateApplication::IsInitialized())
530 Объявляет — const TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(AsShared());
532 Если (!Window.IsValid())
534   Вызывает LogError("Could not find widget window; stylus input instance has not been acquired.")
535   Завершает вызов без значения
538 Записывает в StylusInput значение Interface == NAME_None ? CreateInstance(*Window) : CreateInstance(*Window, Interface, true)
539 Если (!StylusInput)
541   Вызывает LogError("Could not acquire stylus input instance.")
542   Завершает вызов без значения
545 Записывает в StylusInputWindow значение Window.ToWeakPtr()
```

<a id="sym-181531"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::ReleaseStylusInput

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 548 · function

```
void UE::StylusInput::DebugWidget::SStylusInputDebugWidget::ReleaseStylusInput()
```

AST · строки 548–566

```
550 Если (EventHandler)
552   Вызывает LogWarning("Event handler is still registered.")
555 Если (StylusInput)
557   Если (!ReleaseInstance(StylusInput))
559     Вызывает LogError("Failed to release stylus input for StylusInput Debug Widget.")
562   Записывает в StylusInput значение nullptr
565 Записывает в StylusInputWindow значение nullptr
```

<a id="sym-181532"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::RegisterEventHandler

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 568 · function

```
void UE::StylusInput::DebugWidget::SStylusInputDebugWidget::RegisterEventHandler()
```

AST · строки 568–602

```
570 Если (!StylusInput)
572   Вызывает LogWarning("Cannot register event handler since stylus input is unavailable.")
573   Завершает вызов без значения
576 Если (EventHandler)
578   Вызывает LogWarning("Event handler is not null; please unregister event handler before trying to registering it again.")
581 Если (EventHandlerThread == EEventHandlerThread::Asynchronous)
583   Записывает в EventHandler значение MakeUnique<FDebugEventHandlerAsynchronous>(FOnPacketCallback::CreateRaw(this, &SStylusInputDebugWidget::OnPacket), FOnDebugEventCallback::CreateRaw(this, &SStylusInputDebugWidget::OnDebugEvent))
586 Иначе
588   Записывает в EventHandler значение MakeUnique<FDebugEventHandlerOnGameThread>(FOnPacketCallback::CreateRaw(this, &SStylusInputDebugWidget::OnPacket), FOnDebugEventCallback::CreateRaw(this, &SStylusInputDebugWidget::OnDebugEvent))
592 Если (StylusInput->AddEventHandler(EventHandler.Get(), EventHandlerThread))
594   Вызывает LogVerbose(EventHandlerThread == EEventHandlerThread::Asynchronous ? "Registered event handler on asynchronous thread." : "Registered event handler on game thread.")
598 Иначе
600   Вызывает LogError("Failed to register event handler.")
```

<a id="sym-181533"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::UnregisterEventHandler

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 604 · function

```
void UE::StylusInput::DebugWidget::SStylusInputDebugWidget::UnregisterEventHandler()
```

AST · строки 604–629

```
606 Если (!EventHandler)
608   Вызывает LogWarning("Cannot unregister event handler since it is invalid.")
609   Завершает вызов без значения
612 Если (StylusInput)
614   Если (StylusInput->RemoveEventHandler(EventHandler.Get()))
616     Вызывает LogVerbose("Unregistered event handler for StylusInput Debug Widget.")
618   Иначе
620     Вызывает LogError("Failed to unregister event handler for StylusInput Debug Widget.")
623 Иначе
625   Вызывает LogWarning("Cannot unregister event handler since stylus input is unavailable.")
628 Вызывает EventHandler.Reset()
```

<a id="sym-181534"></a>

## UE::StylusInput::DebugWidget::FDebugEventHandlerAsynchronous::FDebugEventHandlerAsynchronous

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 631 · function

```
UE::StylusInput::DebugWidget::FDebugEventHandlerAsynchronous::FDebugEventHandlerAsynchronous(FOnPacketCallback && OnPacketCallback,FOnDebugEventCallback && OnDebugEventCallback)
```

AST · строки 631–636

```
632 Инициализирует — : OnPacketCallback(MoveTemp(OnPacketCallback)), OnDebugEventCallback(MoveTemp(OnDebugEventCallback))
634 Вызывает check(this->OnPacketCallback.IsBound())
635 Вызывает check(this->OnDebugEventCallback.IsBound())
```

<a id="sym-181535"></a>

## UE::StylusInput::DebugWidget::FDebugEventHandlerAsynchronous::OnPacket

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 638 · function

```
void UE::StylusInput::DebugWidget::FDebugEventHandlerAsynchronous::OnPacket(const FStylusInputPacket & Packet,IStylusInputInstance *)
```

Передаёт управление PacketQueue.Enqueue с аргументами Packet. Сам вызов записан как отдельная инструкция.

AST · строки 638–641

```
640 Вызывает PacketQueue.Enqueue(Packet)
```

<a id="sym-181536"></a>

## UE::StylusInput::DebugWidget::FDebugEventHandlerAsynchronous::OnDebugEvent

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 643 · function

```
void UE::StylusInput::DebugWidget::FDebugEventHandlerAsynchronous::OnDebugEvent(const FString & Message,IStylusInputInstance *)
```

Передаёт управление DebugEventQueue.Enqueue с аргументами Message. Сам вызов записан как отдельная инструкция.

AST · строки 643–646

```
645 Вызывает DebugEventQueue.Enqueue(Message)
```

<a id="sym-181537"></a>

## UE::StylusInput::DebugWidget::FDebugEventHandlerAsynchronous::Tick

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 648 · function

```
void UE::StylusInput::DebugWidget::FDebugEventHandlerAsynchronous::Tick(float DeltaTime)
```

AST · строки 648–661

```
650 Объявляет — FStylusInputPacket Packet;
651 Цикл с условием — while (PacketQueue.Dequeue(Packet))
653   Вызывает OnPacketCallback.Execute(Packet)
656 Объявляет — FString Message;
657 Цикл с условием — while (DebugEventQueue.Dequeue(Message))
659   Вызывает OnDebugEventCallback.Execute(Message)
```

<a id="sym-181538"></a>

## UE::StylusInput::DebugWidget::FDebugEventHandlerOnGameThread::FDebugEventHandlerOnGameThread

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 663 · function

```
UE::StylusInput::DebugWidget::FDebugEventHandlerOnGameThread::FDebugEventHandlerOnGameThread(FOnPacketCallback && OnPacketCallback,FOnDebugEventCallback && OnDebugEventCallback)
```

AST · строки 663–668

```
664 Инициализирует — : OnPacketCallback(MoveTemp(OnPacketCallback)), OnDebugEventCallback(MoveTemp(OnDebugEventCallback))
666 Вызывает check(this->OnPacketCallback.IsBound())
667 Вызывает check(this->OnDebugEventCallback.IsBound())
```

<a id="sym-181539"></a>

## UE::StylusInput::DebugWidget::FDebugEventHandlerOnGameThread::OnPacket

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 670 · function

```
void UE::StylusInput::DebugWidget::FDebugEventHandlerOnGameThread::OnPacket(const FStylusInputPacket & Packet,IStylusInputInstance *)
```

Передаёт управление OnPacketCallback.Execute с аргументами Packet. Сам вызов записан как отдельная инструкция.

AST · строки 670–673

```
672 Вызывает OnPacketCallback.Execute(Packet)
```

<a id="sym-181540"></a>

## UE::StylusInput::DebugWidget::FDebugEventHandlerOnGameThread::OnDebugEvent

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 675 · function

```
void UE::StylusInput::DebugWidget::FDebugEventHandlerOnGameThread::OnDebugEvent(const FString & Message,IStylusInputInstance *)
```

Передаёт управление OnDebugEventCallback.Execute с аргументами Message. Сам вызов записан как отдельная инструкция.

AST · строки 675–678

```
677 Вызывает OnDebugEventCallback.Execute(Message)
```

<a id="sym-181541"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::~SStylusInputDebugWidget

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 680 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::~SStylusInputDebugWidget()
```

AST · строки 680–684

```
682 Вызывает UnregisterEventHandler()
683 Вызывает ReleaseStylusInput()
```

<a id="sym-181542"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::OnPacket

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 686 · function

```
void UE::StylusInput::DebugWidget::SStylusInputDebugWidget::OnPacket(const FStylusInputPacket & Packet)
```

AST · строки 686–705

```
688 Записывает в LastPacketData.bIsSet значение true
689 Записывает в LastPacketData.Packet значение Packet
691 Если (!LastPacketData.TabletContext || (LastPacketData.TabletContext && LastPacketData.TabletContext->GetID() != Packet.TabletContextID))
693   Записывает в LastPacketData.TabletContext значение GetTabletContext(Packet.TabletContextID)
696 Если (!LastPacketData.StylusInfo || (LastPacketData.StylusInfo && LastPacketData.StylusInfo->GetID() != Packet.CursorID))
698   Записывает в LastPacketData.StylusInfo значение GetStylusInfo(Packet.CursorID)
701 Если (PaintWidget)
703   Вызывает PaintWidget->Add(Packet)
```

<a id="sym-181543"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::OnDebugEvent

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 707 · function

```
void UE::StylusInput::DebugWidget::SStylusInputDebugWidget::OnDebugEvent(const FString & Message)
```

AST · строки 707–717

```
709 Если (DebugMessages.IsEmpty())
711   Записывает в DebugMessages значение Message
713 Иначе
715   Обновляет DebugMessages операцией += с "\n" + Message
```

<a id="sym-181544"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetInterfaceMenu

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 719 · function

```
TSharedRef<SWidget> UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetInterfaceMenu()
```

AST · строки 719–742

```
721 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
723 Перебор — for (const FName& AvailableInterface : GetAvailableInterfaces())
725   Вызывает MenuBuilder.AddMenuEntry(FText::FromName(AvailableInterface), {}, FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, AvailableInterface] { SetInterface(AvailableInterface); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([&Interface = Interface, AvailableInterface] { return Interface == AvailableInterface; })), NAME_None, EUserInterfaceActionType::RadioButton)
741 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-181545"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetInterfaceMenu::__anonc0b4bc872902

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 729 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetInterfaceMenu::__anonc0b4bc872902
```

Лямбда AST · строки 729–731

```
728 Захват лямбды — [this, AvailableInterface]
730 Вызывает SetInterface(AvailableInterface)
```

<a id="sym-181546"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetInterfaceMenu::__anonc0b4bc872a02

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 734 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetInterfaceMenu::__anonc0b4bc872a02
```

Лямбда AST · строки 734–736

```
733 Захват лямбды — [&Interface = Interface, AvailableInterface]
735 Возвращает Interface == AvailableInterface
```

<a id="sym-181547"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::SetInterface

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 744 · function

```
void UE::StylusInput::DebugWidget::SStylusInputDebugWidget::SetInterface(FName InInterface)
```

AST · строки 744–757

```
746 Если (Interface != InInterface)
748   Вызывает UnregisterEventHandler()
749   Вызывает ReleaseStylusInput()
751   Записывает в Interface значение InInterface
752   Записывает в LastPacketData значение {}
754   Вызывает AcquireStylusInput()
755   Вызывает RegisterEventHandler()
```

<a id="sym-181548"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetEventHandlerThreadMenu

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 759 · function

```
TSharedRef<SWidget> UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetEventHandlerThreadMenu()
```

AST · строки 759–794

```
761 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
763 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("Asynchronous", "Asynchronous"), LOCTEXT("AsynchronousTooltip", "Event handler is evaluated on a dedicated thread"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this] { SetEventHandlerThread(EEventHandlerThread::Asynchronous); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([&EventHandlerThread = EventHandlerThread] { return EventHandlerThread == EEventHandlerThread::Asynchronous; })), NAME_None, EUserInterfaceActionType::RadioButton)
778 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("GameThread", "On Game Thread"), LOCTEXT("GameThreadTooltip", "Event handler is evaluated on the game thread"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this] { SetEventHandlerThread(EEventHandlerThread::OnGameThread); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([&EventHandlerThread = EventHandlerThread] { return EventHandlerThread == EEventHandlerThread::OnGameThread; })), NAME_None, EUserInterfaceActionType::RadioButton)
793 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-181549"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetEventHandlerThreadMenu::__anonc0b4bc872b02

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 767 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetEventHandlerThreadMenu::__anonc0b4bc872b02
```

Лямбда AST · строки 767–769

```
766 Захват лямбды — [this]
768 Вызывает SetEventHandlerThread(EEventHandlerThread::Asynchronous)
```

<a id="sym-181550"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetEventHandlerThreadMenu::__anonc0b4bc872c02

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 772 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetEventHandlerThreadMenu::__anonc0b4bc872c02
```

Лямбда AST · строки 772–774

```
771 Захват лямбды — [&EventHandlerThread = EventHandlerThread]
773 Возвращает EventHandlerThread == EEventHandlerThread::Asynchronous
```

<a id="sym-181551"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetEventHandlerThreadMenu::__anonc0b4bc872d02

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 782 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetEventHandlerThreadMenu::__anonc0b4bc872d02
```

Лямбда AST · строки 782–784

```
781 Захват лямбды — [this]
783 Вызывает SetEventHandlerThread(EEventHandlerThread::OnGameThread)
```

<a id="sym-181552"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetEventHandlerThreadMenu::__anonc0b4bc872e02

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 787 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetEventHandlerThreadMenu::__anonc0b4bc872e02
```

Лямбда AST · строки 787–789

```
786 Захват лямбды — [&EventHandlerThread = EventHandlerThread]
788 Возвращает EventHandlerThread == EEventHandlerThread::OnGameThread
```

<a id="sym-181553"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::SetEventHandlerThread

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 796 · function

```
void UE::StylusInput::DebugWidget::SStylusInputDebugWidget::SetEventHandlerThread(EEventHandlerThread InEventHandlerThread)
```

AST · строки 796–806

```
798 Если (EventHandlerThread != InEventHandlerThread)
800   Вызывает UnregisterEventHandler()
802   Записывает в EventHandlerThread значение InEventHandlerThread
804   Вызывает RegisterEventHandler()
```

<a id="sym-181554"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetTabletContext

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 808 · function

```
const IStylusInputTabletContext * UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetTabletContext(uint32 TabletContextID)
```

AST · строки 808–825

```
810 Если (!StylusInput)
812   Возвращает nullptr
815 Объявляет — const TSharedPtr<IStylusInputTabletContext>* TabletContext = TabletContexts.Find(TabletContextID);
816 Если (!TabletContext)
818   Если (const TSharedPtr<IStylusInputTabletContext>& NewTabletContext = StylusInput->GetTabletContext(TabletContextID))
820     Записывает в TabletContext значение &TabletContexts.Emplace(TabletContextID, NewTabletContext)
824 Возвращает TabletContext ? TabletContext->Get() : nullptr
```

<a id="sym-181555"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetStylusInfo

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.cpp, строка 827 · function

```
const IStylusInputStylusInfo * UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetStylusInfo(uint32 StylusID)
```

AST · строки 827–848

```
829 Если (!StylusInput)
831   Возвращает nullptr
834 Объявляет — const TSharedPtr<IStylusInputStylusInfo>* StylusInfo = StylusInfos.Find(StylusID);
835 Если (!StylusInfo)
837   Если (const TSharedPtr<IStylusInputStylusInfo> NewStylusInfo = StylusInput->GetStylusInfo(StylusID))
839     Записывает в StylusInfo значение &StylusInfos.Emplace(StylusID, NewStylusInfo)
841   Иначе
843     Возвращает nullptr
847 Возвращает StylusInfo->Get()
```

<a id="sym-181556"></a>

## UE::StylusInput::DebugWidget::DECLARE_DELEGATE_OneParam

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 14 · prototype

```
UE::StylusInput::DebugWidget::DECLARE_DELEGATE_OneParam(FOnPacketCallback,const FStylusInputPacket &)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPacketCallback,const FStylusInputPacket &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-181557"></a>

## UE::StylusInput::DebugWidget::DECLARE_DELEGATE_OneParam

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 15 · prototype

```
UE::StylusInput::DebugWidget::DECLARE_DELEGATE_OneParam(FOnDebugEventCallback,const FString &)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDebugEventCallback,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-181558"></a>

## UE::StylusInput::DebugWidget::FDebugEventHandlerAsynchronous::FDebugEventHandlerAsynchronous

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 20 · prototype

```
UE::StylusInput::DebugWidget::FDebugEventHandlerAsynchronous::FDebugEventHandlerAsynchronous(FOnPacketCallback && OnPacketCallback,FOnDebugEventCallback && OnDebugEventCallback)
```

[Разбор связанной реализации](symbols-0182.md#sym-181534)

<a id="sym-181559"></a>

## UE::StylusInput::DebugWidget::FDebugEventHandlerAsynchronous::GetName

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 22 · function

```
FString UE::StylusInput::DebugWidget::FDebugEventHandlerAsynchronous::GetName()
```

AST · строки 22–22

```
22 Возвращает "DebugEventHandlerAsynchronous"
```

<a id="sym-181560"></a>

## UE::StylusInput::DebugWidget::FDebugEventHandlerAsynchronous::OnPacket

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 24 · prototype

```
void UE::StylusInput::DebugWidget::FDebugEventHandlerAsynchronous::OnPacket(const FStylusInputPacket & Packet,IStylusInputInstance * Instance)
```

[Разбор связанной реализации](symbols-0182.md#sym-181535)

<a id="sym-181561"></a>

## UE::StylusInput::DebugWidget::FDebugEventHandlerAsynchronous::OnDebugEvent

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 25 · prototype

```
void UE::StylusInput::DebugWidget::FDebugEventHandlerAsynchronous::OnDebugEvent(const FString & Message,IStylusInputInstance * Instance)
```

[Разбор связанной реализации](symbols-0182.md#sym-181536)

<a id="sym-181562"></a>

## UE::StylusInput::DebugWidget::FDebugEventHandlerAsynchronous::Tick

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 27 · prototype

```
void UE::StylusInput::DebugWidget::FDebugEventHandlerAsynchronous::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0182.md#sym-181537)

<a id="sym-181563"></a>

## UE::StylusInput::DebugWidget::FDebugEventHandlerAsynchronous::GetStatId

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 28 · function

```
TStatId UE::StylusInput::DebugWidget::FDebugEventHandlerAsynchronous::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами StylusInput_DebugEventHandlerAsynchronous, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 28–28

```
28 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(StylusInput_DebugEventHandlerAsynchronous, STATGROUP_Tickables)
```

<a id="sym-181564"></a>

## UE::StylusInput::DebugWidget::FDebugEventHandlerOnGameThread::FDebugEventHandlerOnGameThread

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 41 · prototype

```
UE::StylusInput::DebugWidget::FDebugEventHandlerOnGameThread::FDebugEventHandlerOnGameThread(FOnPacketCallback && OnPacketCallback,FOnDebugEventCallback && OnDebugEventCallback)
```

[Разбор связанной реализации](symbols-0182.md#sym-181538)

<a id="sym-181565"></a>

## UE::StylusInput::DebugWidget::FDebugEventHandlerOnGameThread::GetName

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 43 · function

```
FString UE::StylusInput::DebugWidget::FDebugEventHandlerOnGameThread::GetName()
```

AST · строки 43–43

```
43 Возвращает "DebugEventHandlerOnGameThread"
```

<a id="sym-181566"></a>

## UE::StylusInput::DebugWidget::FDebugEventHandlerOnGameThread::OnPacket

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 45 · prototype

```
void UE::StylusInput::DebugWidget::FDebugEventHandlerOnGameThread::OnPacket(const FStylusInputPacket & Packet,IStylusInputInstance * Instance)
```

[Разбор связанной реализации](symbols-0182.md#sym-181539)

<a id="sym-181567"></a>

## UE::StylusInput::DebugWidget::FDebugEventHandlerOnGameThread::OnDebugEvent

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 46 · prototype

```
void UE::StylusInput::DebugWidget::FDebugEventHandlerOnGameThread::OnDebugEvent(const FString & Message,IStylusInputInstance * Instance)
```

[Разбор связанной реализации](symbols-0182.md#sym-181540)

<a id="sym-181568"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::SLATE_BEGIN_ARGS

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 56 · function

```
UE::StylusInput::DebugWidget::SStylusInputDebugWidget::SLATE_BEGIN_ARGS(SStylusInputDebugWidget)
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-181569"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::~SStylusInputDebugWidget

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 61 · prototype

```
SLATE_END_ARGS () UE::StylusInput::DebugWidget::SStylusInputDebugWidget::~SStylusInputDebugWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-181570"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 63 · prototype

```
void UE::StylusInput::DebugWidget::SStylusInputDebugWidget::Construct(const FArguments & Args)
```

[Разбор связанной реализации](symbols-0182.md#sym-181488)

<a id="sym-181571"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::NotifyWidgetRelocated

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 65 · prototype

```
void UE::StylusInput::DebugWidget::SStylusInputDebugWidget::NotifyWidgetRelocated()
```

[Разбор связанной реализации](symbols-0182.md#sym-181529)

<a id="sym-181572"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::AcquireStylusInput

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 68 · prototype

```
void UE::StylusInput::DebugWidget::SStylusInputDebugWidget::AcquireStylusInput()
```

[Разбор связанной реализации](symbols-0182.md#sym-181530)

<a id="sym-181573"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::ReleaseStylusInput

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 69 · prototype

```
void UE::StylusInput::DebugWidget::SStylusInputDebugWidget::ReleaseStylusInput()
```

[Разбор связанной реализации](symbols-0182.md#sym-181531)

<a id="sym-181574"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::RegisterEventHandler

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 70 · prototype

```
void UE::StylusInput::DebugWidget::SStylusInputDebugWidget::RegisterEventHandler()
```

[Разбор связанной реализации](symbols-0182.md#sym-181532)

<a id="sym-181575"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::UnregisterEventHandler

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 71 · prototype

```
void UE::StylusInput::DebugWidget::SStylusInputDebugWidget::UnregisterEventHandler()
```

[Разбор связанной реализации](symbols-0182.md#sym-181533)

<a id="sym-181576"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetTabletContext

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 73 · prototype

```
const IStylusInputTabletContext * UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetTabletContext(uint32 TabletContextID)
```

[Разбор связанной реализации](symbols-0182.md#sym-181554)

<a id="sym-181577"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetStylusInfo

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 74 · prototype

```
const IStylusInputStylusInfo * UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetStylusInfo(uint32 StylusID)
```

[Разбор связанной реализации](symbols-0182.md#sym-181555)

<a id="sym-181578"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::OnPacket

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 76 · prototype

```
void UE::StylusInput::DebugWidget::SStylusInputDebugWidget::OnPacket(const FStylusInputPacket & Packet)
```

[Разбор связанной реализации](symbols-0182.md#sym-181542)

<a id="sym-181579"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::OnDebugEvent

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 77 · prototype

```
void UE::StylusInput::DebugWidget::SStylusInputDebugWidget::OnDebugEvent(const FString & Message)
```

[Разбор связанной реализации](symbols-0182.md#sym-181543)

<a id="sym-181580"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetInterfaceMenu

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 79 · prototype

```
TSharedRef<SWidget> UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetInterfaceMenu()
```

[Разбор связанной реализации](symbols-0182.md#sym-181544)

<a id="sym-181581"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::SetInterface

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 80 · prototype

```
void UE::StylusInput::DebugWidget::SStylusInputDebugWidget::SetInterface(FName InInterface)
```

[Разбор связанной реализации](symbols-0182.md#sym-181547)

<a id="sym-181582"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetEventHandlerThreadMenu

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 83 · prototype

```
TSharedRef<SWidget> UE::StylusInput::DebugWidget::SStylusInputDebugWidget::GetEventHandlerThreadMenu()
```

[Разбор связанной реализации](symbols-0182.md#sym-181548)

<a id="sym-181583"></a>

## UE::StylusInput::DebugWidget::SStylusInputDebugWidget::SetEventHandlerThread

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidget.h, строка 84 · prototype

```
void UE::StylusInput::DebugWidget::SStylusInputDebugWidget::SetEventHandlerThread(EEventHandlerThread InEventHandlerThread)
```

[Разбор связанной реализации](symbols-0182.md#sym-181553)

<a id="sym-181584"></a>

## UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::StartupModule

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidgetModule.cpp, строка 19 · prototype

```
void UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::StartupModule()
```

[Разбор связанной реализации](symbols-0182.md#sym-181592)

<a id="sym-181585"></a>

## UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::ShutdownModule

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidgetModule.cpp, строка 20 · prototype

```
void UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0182.md#sym-181593)

<a id="sym-181586"></a>

## UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::RegisterTabSpawners

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidgetModule.cpp, строка 22 · prototype

```
void UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::RegisterTabSpawners(const TSharedPtr<FWorkspaceItem> & WorkspaceGroup)
```

[Разбор связанной реализации](symbols-0182.md#sym-181594)

<a id="sym-181587"></a>

## UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::UnregisterTabSpawners

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidgetModule.cpp, строка 23 · prototype

```
void UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::UnregisterTabSpawners()
```

[Разбор связанной реализации](symbols-0182.md#sym-181595)

<a id="sym-181588"></a>

## UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::MakeDebugWidgetTab

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidgetModule.cpp, строка 26 · prototype

```
TSharedRef<SDockTab> UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::MakeDebugWidgetTab(const FSpawnTabArgs &)
```

[Разбор связанной реализации](symbols-0182.md#sym-181596)

<a id="sym-181589"></a>

## UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::GetDebugWidget

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidgetModule.cpp, строка 27 · prototype

```
TSharedRef<SWidget> UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::GetDebugWidget()
```

[Разбор связанной реализации](symbols-0182.md#sym-181598)

<a id="sym-181590"></a>

## UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::SetupStyleSet

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidgetModule.cpp, строка 28 · prototype

```
void UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::SetupStyleSet()
```

[Разбор связанной реализации](symbols-0182.md#sym-181599)

<a id="sym-181591"></a>

## UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::ResetStyleSet

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidgetModule.cpp, строка 29 · prototype

```
void UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::ResetStyleSet()
```

[Разбор связанной реализации](symbols-0182.md#sym-181600)

<a id="sym-181592"></a>

## UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::StartupModule

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidgetModule.cpp, строка 36 · function

```
void UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::StartupModule()
```

AST · строки 36–40

```
38 Вызывает SetupStyleSet()
39 Вызывает RegisterTabSpawners(nullptr)
```

<a id="sym-181593"></a>

## UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::ShutdownModule

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidgetModule.cpp, строка 42 · function

```
void UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::ShutdownModule()
```

AST · строки 42–46

```
44 Вызывает UnregisterTabSpawners()
45 Вызывает ResetStyleSet()
```

<a id="sym-181594"></a>

## UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::RegisterTabSpawners

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidgetModule.cpp, строка 48 · function

```
void UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::RegisterTabSpawners(const TSharedPtr<FWorkspaceItem> & WorkspaceGroup)
```

AST · строки 48–68

```
50 Если (bHasRegisteredTabSpawners)
52   Вызывает UnregisterTabSpawners()
55 Объявляет — FTabSpawnerEntry& DebugWidgetSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner("StylusInputDebugWidget", FOnSpawnTab::CreateRaw(this, &FStylusInputDebugWidgetModule::MakeDebugWidgetTab)) .SetDisplayName(LOCTEXT("DebugWidgetTitle", "Stylus Input")) .SetTooltipText(LOCTEXT("DebugWidgetTooltip", "Open a debug widget to verify stylus input event handling.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsDebugCategory()) .SetIcon(FSlateIcon(StyleSet->GetStyleSetName(), "StylusInput.Small"));
62 Если (WorkspaceGroup.IsValid())
64   Вызывает DebugWidgetSpawnerEntry.SetGroup(WorkspaceGroup.ToSharedRef())
67 Записывает в bHasRegisteredTabSpawners значение true
```

<a id="sym-181595"></a>

## UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::UnregisterTabSpawners

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidgetModule.cpp, строка 70 · function

```
void UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::UnregisterTabSpawners()
```

AST · строки 70–75

```
72 Записывает в bHasRegisteredTabSpawners значение false
74 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner("StylusInputDebugWidget")
```

<a id="sym-181596"></a>

## UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::MakeDebugWidgetTab

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidgetModule.cpp, строка 77 · function

```
TSharedRef<SDockTab> UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::MakeDebugWidgetTab(const FSpawnTabArgs &)
```

AST · строки 77–92

```
79 Объявляет — TSharedRef<SDockTab> Tab = SNew(SDockTab).TabRole(NomadTab);
80 Вызывает Tab->SetContent(GetDebugWidget())
83 Вызывает Tab->SetOnTabRelocated(FSimpleDelegate::CreateLambda([DebugWidgetPtr = DebugWidgetPtr] { if (const TSharedPtr<SStylusInputDebugWidget> DebugWidget = DebugWidgetPtr.Pin()) { DebugWidget->NotifyWidgetRelocated(); } }))
91 Возвращает Tab
```

<a id="sym-181597"></a>

## UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::MakeDebugWidgetTab::__anon385d964d0102

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidgetModule.cpp, строка 84 · function

```
UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::MakeDebugWidgetTab::__anon385d964d0102
```

Лямбда AST · строки 84–89

```
83 Захват лямбды — [DebugWidgetPtr = DebugWidgetPtr]
85 Если (const TSharedPtr<SStylusInputDebugWidget> DebugWidget = DebugWidgetPtr.Pin())
87   Вызывает DebugWidget->NotifyWidgetRelocated()
```

<a id="sym-181598"></a>

## UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::GetDebugWidget

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidgetModule.cpp, строка 94 · function

```
TSharedRef<SWidget> UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::GetDebugWidget()
```

AST · строки 94–105

```
96 Объявляет — TSharedPtr<SStylusInputDebugWidget> DebugWidget = DebugWidgetPtr.Pin();
98 Если (!DebugWidget.IsValid())
100   Записывает в DebugWidget значение SNew(SStylusInputDebugWidget)
101   Записывает в DebugWidgetPtr значение DebugWidget
104 Возвращает DebugWidget.ToSharedRef()
```

<a id="sym-181599"></a>

## UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::SetupStyleSet

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidgetModule.cpp, строка 107 · function

```
void UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::SetupStyleSet()
```

AST · строки 107–118

```
109 Объявляет — static FName StylusInputDebugWidgetStyle(TEXT("StylusInputDebugWidgetStyle"));
110 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(StylusInputDebugWidgetStyle)
112 Вызывает StyleSet->SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Editor/StylusInput/Resources"))
114 Вызывает StyleSet->Set("StylusInput.Small", new FSlateVectorImageBrush(StyleSet->RootToContentDir(TEXT("StylusInput_16"), TEXT(".svg")), {16.0f, 16.0f}))
117 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet)
```

<a id="sym-181600"></a>

## UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::ResetStyleSet

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidgetModule.cpp, строка 120 · function

```
void UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule::ResetStyleSet()
```

AST · строки 120–124

```
122 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet)
123 Вызывает StyleSet.Reset()
```

<a id="sym-181601"></a>

## IMPLEMENT_MODULE

Plugins/Editor/StylusInput/Source/StylusInputDebugWidget/Private/StylusInputDebugWidgetModule.cpp, строка 129 · prototype

```
IMPLEMENT_MODULE(UE::StylusInput::DebugWidget::FStylusInputDebugWidgetModule,StylusInputDebugWidget)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-181602"></a>

## UE::StylusInput::Mac::FMacInstance::FMacInstance

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.cpp, строка 20 · function

```
UE::StylusInput::Mac::FMacInstance::FMacInstance(uint32 ID,const FCocoaWindow * OSWindowHandle)
```

AST · строки 20–24

```
21 Инициализирует — : CocoaWindow(OSWindowHandle) , ID(ID)
23 Пустое тело функции.
```

<a id="sym-181603"></a>

## UE::StylusInput::Mac::FMacInstance::~FMacInstance

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.cpp, строка 26 · function

```
UE::StylusInput::Mac::FMacInstance::~FMacInstance()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-181604"></a>

## UE::StylusInput::Mac::FMacInstance::AddEventHandler

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.cpp, строка 30 · function

```
bool UE::StylusInput::Mac::FMacInstance::AddEventHandler(IStylusInputEventHandler * EventHandler,const EEventHandlerThread Thread)
```

AST · строки 30–53

```
32 Если (!EventHandler)
34   Вызывает LogWarning(LOG_PREAMBLE, "Tried to add nullptr as event handler.")
35   Возвращает false
38 Если (!NSEventHandler)
40   Вызывает EnableEventHandler(EEventHandlerThread::OnGameThread, EventHandler)
42   Если (!NSEventHandler)
44     Вызывает LogError(LOG_PREAMBLE, FString::Format( TEXT("Event handler '{0}' was not added since NSEventHandler could not be installed."), {EventHandler->GetName()}))
47     Возвращает false
49   Возвращает true
52 Возвращает NSEventHandler->AddEventHandler(EventHandler)
```

<a id="sym-181605"></a>

## UE::StylusInput::Mac::FMacInstance::RemoveEventHandler

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.cpp, строка 55 · function

```
bool UE::StylusInput::Mac::FMacInstance::RemoveEventHandler(IStylusInputEventHandler * EventHandler)
```

AST · строки 55–81

```
57 Если (!EventHandler)
59   Вызывает LogWarning(LOG_PREAMBLE, "Tried to remove nullptr event handler.")
60   Возвращает false
63 Объявляет — bool bWasRemoved = false;
65 Если (NSEventHandler && NSEventHandler->RemoveEventHandler(EventHandler))
67   Записывает в bWasRemoved значение true
69   Если (NSEventHandler->NumEventHandlers() == 0)
71     Вызывает DisableEventHandler(EEventHandlerThread::OnGameThread)
75 Если (!bWasRemoved)
77   Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Event handler '%s' does not exist."), {EventHandler->GetName()}))
80 Возвращает bWasRemoved
```

<a id="sym-181606"></a>

## UE::StylusInput::Mac::FMacInstance::GetTabletContext

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.cpp, строка 83 · function

```
const TSharedPtr<IStylusInputTabletContext> UE::StylusInput::Mac::FMacInstance::GetTabletContext(const uint32 TabletContextID)
```

Возвращает результат TabletContexts.Get с аргументами TabletContextID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает TabletContexts.Get(TabletContextID)
```

<a id="sym-181607"></a>

## UE::StylusInput::Mac::FMacInstance::GetStylusInfo

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.cpp, строка 88 · function

```
const TSharedPtr<IStylusInputStylusInfo> UE::StylusInput::Mac::FMacInstance::GetStylusInfo(uint32 StylusID)
```

Возвращает результат StylusInfo.Get с аргументами StylusID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает StylusInfo.Get(StylusID)
```

<a id="sym-181608"></a>

## UE::StylusInput::Mac::FMacInstance::GetPacketsPerSecond

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.cpp, строка 93 · function

```
float UE::StylusInput::Mac::FMacInstance::GetPacketsPerSecond(const EEventHandlerThread EventHandlerThread) const
```

AST · строки 93–96

```
95 Возвращает NSEventHandler ? NSEventHandler->GetPacketsPerSecond() : 0.0f
```

<a id="sym-181609"></a>

## UE::StylusInput::Mac::FMacInstance::SetupTabletContexts

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.cpp, строка 98 · function

```
void UE::StylusInput::Mac::FMacInstance::SetupTabletContexts()
```

AST · строки 98–109

```
100 Если ( NSEventHandler )
102   Вызывает GetMacTabletDevices(NSEventHandler->GetTabletContexts())
103   Цикл — for (int i = 0; i < NSEventHandler->GetTabletContexts().Num(); i++)
105     Вызывает LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Added tablet context for device: %s, productID: %d, vendorID: %d"), {*NSEventHandler->GetTabletContexts()[i]->ProductName, NSEventHandler->GetTabletContexts()[i]->ProductID, NSEventHandler->GetTabletContexts()[i]->VendorID}))
107   Вызывает UpdateTabletContexts(NSEventHandler->GetTabletContexts())
```

<a id="sym-181610"></a>

## UE::StylusInput::Mac::FMacInstance::UpdateTabletContexts

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.cpp, строка 111 · function

```
void UE::StylusInput::Mac::FMacInstance::UpdateTabletContexts(FTabletContextContainer & InTabletContexts)
```

Передаёт управление TabletContexts.Update с аргументами InTabletContexts. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает TabletContexts.Update(InTabletContexts)
```

<a id="sym-181611"></a>

## UE::StylusInput::Mac::FMacInstance::EnableEventHandler

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.cpp, строка 116 · function

```
void UE::StylusInput::Mac::FMacInstance::EnableEventHandler(const EEventHandlerThread EventHandlerThread,IStylusInputEventHandler * EventHandler)
```

AST · строки 116–126

```
118 Записывает в NSEventHandler значение MakeUnique<FNSEventHandler>( this, CocoaWindow, EventHandler )
124 Вызывает SetupTabletContexts()
125 Вызывает NSEventHandler->StartListen()
```

<a id="sym-181612"></a>

## UE::StylusInput::Mac::FMacInstance::DisableEventHandler

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.cpp, строка 128 · function

```
void UE::StylusInput::Mac::FMacInstance::DisableEventHandler(const EEventHandlerThread EventHandlerThread)
```

AST · строки 128–133

```
130 Если ( NSEventHandler )
131   Вызывает NSEventHandler->StopListen()
132 Вызывает NSEventHandler.Reset()
```

<a id="sym-181613"></a>

## UE::StylusInput::Mac::FMacInstance::GetInterfaceName

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.cpp, строка 135 · function

```
FName UE::StylusInput::Mac::FMacInstance::GetInterfaceName()
```

AST · строки 135–139

```
137 Объявляет — static FName Name("NSEvent");
138 Возвращает Name
```

<a id="sym-181614"></a>

## UE::StylusInput::Mac::FMacInstance::GetName

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.cpp, строка 141 · function

```
FText UE::StylusInput::Mac::FMacInstance::GetName()
```

AST · строки 141–144

```
143 Возвращает FText::Format(LOCTEXT("NSEvent", "NSEvent #{0}"), ID)
```

<a id="sym-181615"></a>

## UE::StylusInput::Mac::FMacInstance::WasInitializedSuccessfully

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.cpp, строка 146 · function

```
bool UE::StylusInput::Mac::FMacInstance::WasInitializedSuccessfully() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 146–149

```
148 Возвращает true
```

<a id="sym-181616"></a>

## UE::StylusInput::Mac::FMacInstance::FMacInstance

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.h, строка 25 · prototype

```
UE::StylusInput::Mac::FMacInstance::FMacInstance(uint32 ID,const FCocoaWindow * OSWindowHandle)
```

[Разбор связанной реализации](symbols-0182.md#sym-181602)

<a id="sym-181617"></a>

## UE::StylusInput::Mac::FMacInstance::AddEventHandler

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.h, строка 28 · prototype

```
bool UE::StylusInput::Mac::FMacInstance::AddEventHandler(IStylusInputEventHandler * EventHandler,EEventHandlerThread Thread)
```

[Разбор связанной реализации](symbols-0182.md#sym-181604)

<a id="sym-181618"></a>

## UE::StylusInput::Mac::FMacInstance::RemoveEventHandler

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.h, строка 29 · prototype

```
bool UE::StylusInput::Mac::FMacInstance::RemoveEventHandler(IStylusInputEventHandler * EventHandler)
```

[Разбор связанной реализации](symbols-0182.md#sym-181605)

<a id="sym-181619"></a>

## UE::StylusInput::Mac::FMacInstance::GetTabletContext

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.h, строка 31 · prototype

```
const TSharedPtr<IStylusInputTabletContext> UE::StylusInput::Mac::FMacInstance::GetTabletContext(uint32 TabletContextID)
```

[Разбор связанной реализации](symbols-0182.md#sym-181606)

<a id="sym-181620"></a>

## UE::StylusInput::Mac::FMacInstance::GetStylusInfo

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.h, строка 32 · prototype

```
const TSharedPtr<IStylusInputStylusInfo> UE::StylusInput::Mac::FMacInstance::GetStylusInfo(uint32 StylusID)
```

[Разбор связанной реализации](symbols-0182.md#sym-181607)

<a id="sym-181621"></a>

## UE::StylusInput::Mac::FMacInstance::GetPacketsPerSecond

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.h, строка 34 · prototype

```
float UE::StylusInput::Mac::FMacInstance::GetPacketsPerSecond(EEventHandlerThread EventHandlerThread) const
```

[Разбор связанной реализации](symbols-0182.md#sym-181608)

<a id="sym-181622"></a>

## UE::StylusInput::Mac::FMacInstance::GetInterfaceName

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.h, строка 36 · prototype

```
FName UE::StylusInput::Mac::FMacInstance::GetInterfaceName()
```

[Разбор связанной реализации](symbols-0182.md#sym-181613)

<a id="sym-181623"></a>

## UE::StylusInput::Mac::FMacInstance::GetName

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.h, строка 37 · prototype

```
FText UE::StylusInput::Mac::FMacInstance::GetName()
```

[Разбор связанной реализации](symbols-0182.md#sym-181614)

<a id="sym-181624"></a>

## UE::StylusInput::Mac::FMacInstance::WasInitializedSuccessfully

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.h, строка 39 · prototype

```
bool UE::StylusInput::Mac::FMacInstance::WasInitializedSuccessfully() const
```

[Разбор связанной реализации](symbols-0182.md#sym-181615)

<a id="sym-181625"></a>

## UE::StylusInput::Mac::FMacInstance::EnableEventHandler

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.h, строка 42 · prototype

```
void UE::StylusInput::Mac::FMacInstance::EnableEventHandler(EEventHandlerThread EventHandlerThread,IStylusInputEventHandler * EventHandler)
```

[Разбор связанной реализации](symbols-0182.md#sym-181611)

<a id="sym-181626"></a>

## UE::StylusInput::Mac::FMacInstance::DisableEventHandler

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.h, строка 43 · prototype

```
void UE::StylusInput::Mac::FMacInstance::DisableEventHandler(EEventHandlerThread EventHandlerThread)
```

[Разбор связанной реализации](symbols-0182.md#sym-181612)

<a id="sym-181627"></a>

## UE::StylusInput::Mac::FMacInstance::SetupTabletContexts

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.h, строка 46 · prototype

```
void UE::StylusInput::Mac::FMacInstance::SetupTabletContexts()
```

[Разбор связанной реализации](symbols-0182.md#sym-181609)

Комментарий исходника

```
There isn't such a thing as a "Tablet context" with NSEvent. Instead, we'll store all the devices known by the user computer and sort the events by ID
```

<a id="sym-181628"></a>

## UE::StylusInput::Mac::FMacInstance::UpdateTabletContexts

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInstance.h, строка 48 · prototype

```
void UE::StylusInput::Mac::FMacInstance::UpdateTabletContexts(FTabletContextContainer & InTabletContexts)
```

[Разбор связанной реализации](symbols-0182.md#sym-181610)

<a id="sym-181629"></a>

## UE::StylusInput::Mac::FMacInterface::GetName

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInterface.cpp, строка 18 · function

```
FName UE::StylusInput::Mac::FMacInterface::GetName() const
```

AST · строки 18–22

```
20 Объявляет — static FName Name("NSEvent");
21 Возвращает Name
```

<a id="sym-181630"></a>

## UE::StylusInput::Mac::FMacInterface::CreateInstance

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInterface.cpp, строка 24 · function

```
IStylusInputInstance * UE::StylusInput::Mac::FMacInterface::CreateInstance(SWindow & Window)
```

AST · строки 24–53

```
26 Если (FRefCountedInstance* ExistingRefCountedInstance = Instances.Find(&Window))
28   Операция — ++ExistingRefCountedInstance->RefCount
29   Возвращает ExistingRefCountedInstance->Instance.Get()
32 Объявляет — FCocoaWindow* OSWindowHandle = [&Window] { const TSharedPtr<const FGenericWindow> NativeWindow = Window.GetNativeWindow(); return NativeWindow.IsValid() ? static_cast<FCocoaWindow*>(NativeWindow->GetOSWindowHandle()) : nullptr; }();
38 Если (!OSWindowHandle)
40   Вызывает LogError("MacInterface", "Could not get native window handle.")
41   Возвращает nullptr
44 Объявляет — FMacInstance* NewInstance = Instances.Emplace( &Window, {MakeUnique<FMacInstance>(NextInstanceID++, OSWindowHandle), 1}).Instance.Get();
46 Если (!ensureMsgf(NewInstance, TEXT("MacInterface: Failed to create stylus input instance.")))
48   Вызывает Instances.Remove(&Window)
49   Возвращает nullptr
52 Возвращает NewInstance
```

<a id="sym-181631"></a>

## UE::StylusInput::Mac::FMacInterface::CreateInstance::__anond4e971600102

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInterface.cpp, строка 33 · function

```
UE::StylusInput::Mac::FMacInterface::CreateInstance::__anond4e971600102
```

Лямбда AST · строки 33–36

```
32 Захват лямбды — [&Window]
34 Объявляет — const TSharedPtr<const FGenericWindow> NativeWindow = Window.GetNativeWindow();
35 Возвращает NativeWindow.IsValid() ? static_cast<FCocoaWindow*>(NativeWindow->GetOSWindowHandle()) : nullptr
```

<a id="sym-181632"></a>

## UE::StylusInput::Mac::FMacInterface::ReleaseInstance

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInterface.cpp, строка 55 · function

```
bool UE::StylusInput::Mac::FMacInterface::ReleaseInstance(IStylusInputInstance * Instance)
```

AST · строки 55–82

```
57 Вызывает check(Instance)
59 Объявляет — FMacInstance *const MacInstance = static_cast<FMacInstance*>(Instance);
62 Перебор — for (TTuple<SWindow*, FRefCountedInstance>& Entry : Instances)
64   Объявляет — FRefCountedInstance& RefCountedInstance = Entry.Get<1>();
66   Если (RefCountedInstance.Instance.Get() == MacInstance)
69     Вызывает check(RefCountedInstance.RefCount > 0)
70     Если (--RefCountedInstance.RefCount == 0)
73       Вызывает Instances.Remove(Entry.Key)
76     Возвращает true
80 Вызывает ensureMsgf(false, TEXT("MacInterface: Failed to find provided instance."))
81 Возвращает false
```

<a id="sym-181633"></a>

## UE::StylusInput::Mac::FMacInterface::Create

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInterface.cpp, строка 84 · function

```
TUniquePtr<IStylusInputInterface> UE::StylusInput::Mac::FMacInterface::Create()
```

AST · строки 84–88

```
86 Объявляет — TUniquePtr<FMacInterface> MacImpl = MakeUnique<FMacInterface>();
87 Возвращает TUniquePtr<IStylusInputInterface>(MoveTemp(MacImpl))
```

<a id="sym-181634"></a>

## UE::StylusInput::Mac::FMacInterface::GetName

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInterface.h, строка 22 · prototype

```
FName UE::StylusInput::Mac::FMacInterface::GetName() const
```

[Разбор связанной реализации](symbols-0182.md#sym-181629)

<a id="sym-181635"></a>

## UE::StylusInput::Mac::FMacInterface::CreateInstance

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInterface.h, строка 24 · prototype

```
IStylusInputInstance * UE::StylusInput::Mac::FMacInterface::CreateInstance(SWindow & Window)
```

[Разбор связанной реализации](symbols-0182.md#sym-181630)

<a id="sym-181636"></a>

## UE::StylusInput::Mac::FMacInterface::ReleaseInstance

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInterface.h, строка 25 · prototype

```
bool UE::StylusInput::Mac::FMacInterface::ReleaseInstance(IStylusInputInstance * Instance)
```

[Разбор связанной реализации](symbols-0182.md#sym-181632)

<a id="sym-181637"></a>

## UE::StylusInput::Mac::FMacInterface::Create

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacInterface.h, строка 30 · prototype

```
TUniquePtr<IStylusInputInterface> UE::StylusInput::Mac::FMacInterface::Create()
```

[Разбор связанной реализации](symbols-0182.md#sym-181633)

<a id="sym-181638"></a>

## UE::StylusInput::Mac::FPacketStats::NewPacket

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacStats.h, строка 12 · function

```
void UE::StylusInput::Mac::FPacketStats::NewPacket()
```

AST · строки 12–25

```
14 Объявляет — const uint64 Timestamp = FPlatformTime::Cycles64();
16 Если (LatestTimestamp - EarliestTimestamp >= CyclesPerSecond)
18   Записывает в PacketsPerSecond значение EarliestTimestamp != LatestTimestamp ? NumPackets / ((LatestTimestamp - EarliestTimestamp) / CyclesPerSecond) : 0.0f
19   Записывает в EarliestTimestamp значение Timestamp
20   Записывает в NumPackets значение -1
23 Записывает в LatestTimestamp значение Timestamp
24 Операция — ++NumPackets
```

<a id="sym-181639"></a>

## UE::StylusInput::Mac::FPacketStats::GetPacketsPerSecond

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacStats.h, строка 27 · function

```
float UE::StylusInput::Mac::FPacketStats::GetPacketsPerSecond() const
```

AST · строки 27–31

```
29 Объявляет — const uint64 Timestamp = FPlatformTime::Cycles64();
30 Возвращает Timestamp - LatestTimestamp <= CyclesPerSecond ? PacketsPerSecond : 0.0f
```

<a id="sym-181640"></a>

## UE::StylusInput::Mac::CFStringToFString

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacTabletContext.cpp, строка 18 · function

```
FString UE::StylusInput::Mac::CFStringToFString(CFStringRef cfStr)
```

AST с фрагментами · строки 18–23

```
20 Если (!cfStr)
20   Возвращает FString()
21 Объявляет — NSString* nsStr = (__bridge NSString*)cfStr;
22 Возвращает FString(nsStr)
```

<a id="sym-181641"></a>

## UE::StylusInput::Mac::GetMacTabletDevices

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacTabletContext.cpp, строка 25 · function

```
bool UE::StylusInput::Mac::GetMacTabletDevices(FTabletContextContainer & OutDevices)
```

AST с фрагментами · строки 25–223

```
27 Вызывает OutDevices.Clear()
29 Объявляет — IOHIDManagerRef HidManager = IOHIDManagerCreate(kCFAllocatorDefault, kIOHIDOptionsTypeNone);
30 Если (!HidManager)
32   Возвращает false
36 Объявляет — NSDictionary* matchingGenericDesktopDict = @{ @(kIOHIDDeviceUsagePageKey): @(kHIDPage_GenericDesktop) };
41 Объявляет — NSDictionary* matchingDigitizerDict = @{ @(kIOHIDDeviceUsagePageKey): @(kHIDPage_Digitizer) };
45 Объявляет — NSArray* matchingArray = @[matchingGenericDesktopDict, matchingDigitizerDict]; IOHIDManagerSetDeviceMatchingMultiple(HidManager, (__bridge CFArrayRef) matchingArray);
48 Вызывает IOHIDManagerScheduleWithRunLoop(HidManager, CFRunLoopGetCurrent(), kCFRunLoopDefaultMode)
49 Вызывает IOHIDManagerOpen(HidManager, kIOHIDOptionsTypeNone)
51 Объявляет — CFSetRef DeviceSet = IOHIDManagerCopyDevices(HidManager);
52 Если (!DeviceSet || CFSetGetCount(DeviceSet) == 0)
54   Если (DeviceSet)
55     Вызывает CFRelease(DeviceSet)
56   Вызывает CFRelease(HidManager)
57   Возвращает false
60 Объявляет — NSSet* Devices = (__bridge NSSet*)DeviceSet;
62 Цикл — for (id DeviceObj in Devices) { IOHIDDeviceRef Device = (__bridge IOHIDDeviceRef)DeviceObj; //--- CFStringRef productKey = (CFStringRef)IOHIDDeviceGetProperty(Device, CFSTR(kIOHIDProductKey)); NSNumber* deviceUsagePageNumber = (__bridge NSNumber*)IOHIDDeviceGetProperty(Device, CFSTR(kIOHIDPrimaryUsagePageKey)); NSNumber* deviceUsageNumber = (__bridge NSNumber*)IOHIDDeviceGetProperty(Device, CFSTR(kIOHIDPrimaryUsageKey)); uint32_t deviceUsagePage = deviceUsagePageNumber.unsignedIntValue; uint32_t deviceUsage = deviceUsageNumber.unsignedIntValue; NSLog(@"Supported Device: %@ | UsagePage: %@, Usage: %@", productKey, deviceUsagePageNumber, deviceUsageNumber); //--- CFStringRef product = (CFStringRef)IOHIDDeviceGetProperty(Device, CFSTR(kIOHIDProductKey)); CFStringRef vendor = (CFStringRef)IOHIDDeviceGetProperty(Device, CFSTR(kIOHIDManufacturerKey)); CFStringRef serial = (CFStringRef)IOHIDDeviceGetProperty(Device, CFSTR(kIOHIDSerialNumberKey)); CFNumberRef vendorID = (CFNumberRef)IOHIDDeviceGetProperty(Device, CFSTR(kIOHIDVendorIDKey)); CFNumberRef productID = (CFNumberRef)IOHIDDeviceGetProperty(Device, CFSTR(kIOHIDProductIDKey)); NSLog(@"Supported product: %@ | vendor: %@, serial: %@, vendorID: %@, productID: %@", product, vendor, serial, vendorID, productID); uint32 ID = 0; if(productID) //productID is 0 if and only if we're dealing with the internal pointing device (touchpad) CFNumberGetValue(productID, kCFNumberSInt32Type, &ID); LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("ID: %d"), {ID})); TSharedRef<FTabletContext> context = OutDevices.Add(ID); context->ProductName = product; context->ProductID = ID; context->VendorName = vendor; if (vendorID) CFNumberGetValue(vendorID, kCFNumberSInt32Type, &context->VendorID); context->SerialNumber = serial; CFArrayRef elements = IOHIDDeviceCopyMatchingElements(Device, NULL, kIOHIDOptionsTypeNone); if (elements) { for (CFIndex i = 0; i < CFArrayGetCount(elements); i++)
106   Объявляет — IOHIDElementRef element = (IOHIDElementRef)CFArrayGetValueAtIndex(elements, i);
107   Объявляет — uint32_t elementUsagePage = IOHIDElementGetUsagePage(element);
108   Объявляет — uint32_t elementUsage = IOHIDElementGetUsage(element);
109   Вызывает NSLog(@"Supported element usage page 0x%X and usage: 0x%X", elementUsagePage, elementUsage)
111   Если ( elementUsagePage == kHIDPage_GenericDesktop )
113     Выбор ветви — switch(elementUsage)
115       Ветка kHIDUsage_GD_Mouse
116         Записывает в context->HardwareCapabilities значение context->HardwareCapabilities | ETabletHardwareCapabilities::Integrated
118         Вызывает NSLog(@"Supported Integrated")
119         Выходит из ближайшего цикла или switch — break;
120       Ветка kHIDUsage_GD_X
121         Записывает в context->SupportedProperties значение context->SupportedProperties | ETabletSupportedProperties::X
122         Записывает в context->InputRectangle.Min[0] значение IOHIDElementGetLogicalMin(element)
123         Записывает в context->InputRectangle.Max[0] значение IOHIDElementGetLogicalMax(element)
124         Вызывает NSLog(@"Supported X")
125         Выходит из ближайшего цикла или switch — break;
126       Ветка kHIDUsage_GD_Y
127         Записывает в context->SupportedProperties значение context->SupportedProperties | ETabletSupportedProperties::Y
128         Записывает в context->InputRectangle.Min[1] значение IOHIDElementGetLogicalMin(element)
129         Записывает в context->InputRectangle.Max[1] значение IOHIDElementGetLogicalMax(element)
130         Вызывает NSLog(@"Supported Y")
131         Выходит из ближайшего цикла или switch — break;
132       Ветка kHIDUsage_GD_Z
133         Записывает в context->SupportedProperties значение context->SupportedProperties | ETabletSupportedProperties::Z
134         Вызывает NSLog(@"Supported Z")
135         Выходит из ближайшего цикла или switch — break;
138   Если ( elementUsagePage == kHIDPage_Digitizer || elementUsagePage >= 0xFF00 )
140     Выбор ветви — switch(elementUsage)
142       Ветка kHIDUsage_Dig_Pen
143       Ветка kHIDUsage_Dig_LightPen
144       Ветка kHIDUsage_Dig_Stylus
145         Записывает в context->HardwareCapabilities значение context->HardwareCapabilities | ETabletHardwareCapabilities::CursorMustTouch
146         Вызывает NSLog(@"CursorMustTouch Supported")
147         Выходит из ближайшего цикла или switch — break;
148       Ветка kHIDUsage_Dig_TouchScreen
149       Ветка kHIDUsage_Dig_TouchPad
150         Записывает в context->HardwareCapabilities значение context->HardwareCapabilities | ETabletHardwareCapabilities::Integrated
151         Вызывает NSLog(@"Dig Integrated Supported")
152         Выходит из ближайшего цикла или switch — break;
153       Ветка kHIDUsage_Dig_InRange
154         Записывает в context->HardwareCapabilities значение context->HardwareCapabilities | ETabletHardwareCapabilities::HardProximity
155         Вызывает NSLog(@"Dig HardProximity Supported")
156         Выходит из ближайшего цикла или switch — break;
157       Ветка kHIDUsage_Dig_BarrelSwitch
158       Ветка kHIDUsage_Dig_Eraser
159         Записывает в context->SupportedProperties значение context->SupportedProperties | ETabletSupportedProperties::PacketStatus
160         Вызывает NSLog(@"PacketStatus Supported")
161         Выходит из ближайшего цикла или switch — break;
162       Ветка kHIDUsage_Dig_Touch
163         Записывает в context->SupportedProperties значение context->SupportedProperties | ETabletSupportedProperties::PacketStatus
164         Записывает в context->HardwareCapabilities значение context->HardwareCapabilities | ETabletHardwareCapabilities::Integrated
165         Вызывает NSLog(@"Touch Supported")
166         Выходит из ближайшего цикла или switch — break;
167       Ветка kHIDUsage_Dig_TipPressure
168         Записывает в context->SupportedProperties значение context->SupportedProperties | ETabletSupportedProperties::NormalPressure
169         Вызывает NSLog(@"Pressure Supported")
170         Выходит из ближайшего цикла или switch — break;
171       Ветка kHIDUsage_Dig_BarrelPressure
172         Записывает в context->SupportedProperties значение context->SupportedProperties | ETabletSupportedProperties::TangentPressure
173         Вызывает NSLog(@"Tangent Pressure Supported")
174         Выходит из ближайшего цикла или switch — break;
175       Ветка kHIDUsage_Dig_XTilt
176         Записывает в context->SupportedProperties значение context->SupportedProperties | ETabletSupportedProperties::XTiltOrientation
177         Вызывает NSLog(@"XTilt Supported")
178         Выходит из ближайшего цикла или switch — break;
179       Ветка kHIDUsage_Dig_YTilt
180         Записывает в context->SupportedProperties значение context->SupportedProperties | ETabletSupportedProperties::YTiltOrientation
181         Вызывает NSLog(@"YTilt Supported")
182         Выходит из ближайшего цикла или switch — break;
183       Ветка kHIDUsage_Dig_Azimuth
184         Записывает в context->SupportedProperties значение context->SupportedProperties | ETabletSupportedProperties::AzimuthOrientation
185         Вызывает NSLog(@"Azimuth Supported")
186         Выходит из ближайшего цикла или switch — break;
187       Ветка kHIDUsage_Dig_Altitude
188         Записывает в context->SupportedProperties значение context->SupportedProperties | ETabletSupportedProperties::AltitudeOrientation
189         Вызывает NSLog(@"Altitude Supported")
190         Выходит из ближайшего цикла или switch — break;
191       Ветка kHIDUsage_Dig_Twist
192         Записывает в context->SupportedProperties значение context->SupportedProperties | ETabletSupportedProperties::TwistOrientation
193         Вызывает NSLog(@"Twist Supported")
194         Выходит из ближайшего цикла или switch — break;
195       Ветка kHIDUsage_Dig_Width
196         Записывает в context->SupportedProperties значение context->SupportedProperties | ETabletSupportedProperties::Width
197         Вызывает NSLog(@"Width Supported")
198         Выходит из ближайшего цикла или switch — break;
199       Ветка kHIDUsage_Dig_Height
200         Записывает в context->SupportedProperties значение context->SupportedProperties | ETabletSupportedProperties::Height
201         Вызывает NSLog(@"Height Supported")
202         Выходит из ближайшего цикла или switch — break;
203       Ветка kHIDUsage_Dig_Finger
204         Записывает в context->SupportedProperties значение context->SupportedProperties | ETabletSupportedProperties::FingerContactConfidence
205         Записывает в context->HardwareCapabilities значение context->HardwareCapabilities | ETabletHardwareCapabilities::Integrated
206         Вызывает NSLog(@"Finger Confidence Supported")
207         Выходит из ближайшего цикла или switch — break;
208       Ветка kHIDUsage_Dig_ContactIdentifier
209         Записывает в context->SupportedProperties значение context->SupportedProperties | ETabletSupportedProperties::DeviceContactID
210         Записывает в context->HardwareCapabilities значение context->HardwareCapabilities | ETabletHardwareCapabilities::CursorsHavePhysicalIds
211         Вызывает NSLog(@"Device contact ID Supported")
212         Выходит из ближайшего цикла или switch — break;
216 Вызывает CFRelease(elements)
```

<a id="sym-181642"></a>

## UE::StylusInput::Mac::FTabletContext::FTabletContext

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacTabletContext.h, строка 91 · function

```
UE::StylusInput::Mac::FTabletContext::FTabletContext(const uint32 ID)
```

AST · строки 91–93

```
92 Инициализирует — : ID(ID)
93 Пустое тело функции.
```

<a id="sym-181643"></a>

## UE::StylusInput::Mac::FTabletContext::GetID

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacTabletContext.h, строка 95 · function

```
uint32 UE::StylusInput::Mac::FTabletContext::GetID() const
```

AST · строки 95–95

```
95 Возвращает ID
```

<a id="sym-181644"></a>

## UE::StylusInput::Mac::FTabletContext::GetName

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacTabletContext.h, строка 96 · function

```
FString UE::StylusInput::Mac::FTabletContext::GetName() const
```

AST · строки 96–96

```
96 Возвращает ProductName
```

<a id="sym-181645"></a>

## UE::StylusInput::Mac::FTabletContext::GetProductID

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacTabletContext.h, строка 98 · function

```
uint32 UE::StylusInput::Mac::FTabletContext::GetProductID() const
```

AST · строки 98–98

```
98 Возвращает ProductID
```

<a id="sym-181646"></a>

## UE::StylusInput::Mac::FTabletContext::GetVendorName

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacTabletContext.h, строка 99 · function

```
FString UE::StylusInput::Mac::FTabletContext::GetVendorName() const
```

AST · строки 99–99

```
99 Возвращает VendorName
```

<a id="sym-181647"></a>

## UE::StylusInput::Mac::FTabletContext::GetVendorID

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacTabletContext.h, строка 100 · function

```
uint32 UE::StylusInput::Mac::FTabletContext::GetVendorID() const
```

AST · строки 100–100

```
100 Возвращает VendorID
```

<a id="sym-181648"></a>

## UE::StylusInput::Mac::FTabletContext::GetSerialNumber

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacTabletContext.h, строка 101 · function

```
FString UE::StylusInput::Mac::FTabletContext::GetSerialNumber() const
```

AST · строки 101–101

```
101 Возвращает SerialNumber
```

<a id="sym-181649"></a>

## UE::StylusInput::Mac::FTabletContext::GetInputRectangle

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacTabletContext.h, строка 103 · function

```
FIntRect UE::StylusInput::Mac::FTabletContext::GetInputRectangle() const
```

AST · строки 103–103

```
103 Возвращает InputRectangle
```

<a id="sym-181650"></a>

## UE::StylusInput::Mac::FTabletContext::GetHardwareCapabilities

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacTabletContext.h, строка 104 · function

```
ETabletHardwareCapabilities UE::StylusInput::Mac::FTabletContext::GetHardwareCapabilities() const
```

AST · строки 104–104

```
104 Возвращает HardwareCapabilities
```

<a id="sym-181651"></a>

## UE::StylusInput::Mac::FTabletContext::GetSupportedProperties

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacTabletContext.h, строка 105 · function

```
ETabletSupportedProperties UE::StylusInput::Mac::FTabletContext::GetSupportedProperties() const
```

AST · строки 105–105

```
105 Возвращает SupportedProperties
```

<a id="sym-181652"></a>

## UE::StylusInput::Mac::FStylusButton::GetID

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacTabletContext.h, строка 125 · function

```
FString UE::StylusInput::Mac::FStylusButton::GetID() const
```

AST · строки 125–125

```
125 Возвращает ID
```

<a id="sym-181653"></a>

## UE::StylusInput::Mac::FStylusButton::GetName

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacTabletContext.h, строка 126 · function

```
FString UE::StylusInput::Mac::FStylusButton::GetName() const
```

AST · строки 126–126

```
126 Возвращает Name
```

<a id="sym-181654"></a>

## UE::StylusInput::Mac::FStylusInfo::FStylusInfo

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacTabletContext.h, строка 135 · function

```
UE::StylusInput::Mac::FStylusInfo::FStylusInfo(const uint32 ID)
```

AST · строки 135–137

```
136 Инициализирует — : ID(ID)
137 Пустое тело функции.
```

<a id="sym-181655"></a>

## UE::StylusInput::Mac::FStylusInfo::GetID

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacTabletContext.h, строка 139 · function

```
uint32 UE::StylusInput::Mac::FStylusInfo::GetID() const
```

AST · строки 139–139

```
139 Возвращает ID
```

<a id="sym-181656"></a>

## UE::StylusInput::Mac::FStylusInfo::GetName

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacTabletContext.h, строка 140 · function

```
FString UE::StylusInput::Mac::FStylusInfo::GetName() const
```

AST · строки 140–140

```
140 Возвращает Name
```

<a id="sym-181657"></a>

## UE::StylusInput::Mac::FStylusInfo::GetNumButtons

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacTabletContext.h, строка 141 · function

```
uint32 UE::StylusInput::Mac::FStylusInfo::GetNumButtons() const
```

Возвращает результат Buttons.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает Buttons.Num()
```

<a id="sym-181658"></a>

## UE::StylusInput::Mac::FStylusInfo::GetButton

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacTabletContext.h, строка 143 · function

```
const IStylusInputStylusButton * UE::StylusInput::Mac::FStylusInfo::GetButton(int32 Index) const
```

AST · строки 143–146

```
145 Возвращает 0 <= Index && Index < Buttons.Num() ? reinterpret_cast<const IStylusInputStylusButton*>(&Buttons[Index]) : nullptr
```

<a id="sym-181659"></a>

## UE::StylusInput::Mac::GetMacTabletDevices

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/MacTabletContext.h, строка 154 · prototype

```
bool UE::StylusInput::Mac::GetMacTabletDevices(FTabletContextContainer & OutDevices)
```

[Разбор связанной реализации](symbols-0182.md#sym-181641)

<a id="sym-181660"></a>

## UE::StylusInput::Mac::FNSEventHandler::FNSEventHandler

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.cpp, строка 20 · function

```
UE::StylusInput::Mac::FNSEventHandler::FNSEventHandler(IStylusInputInstance * Instance,const FCocoaWindow * CocoaWindow,IStylusInputEventHandler * EventHandler)
```

AST · строки 20–32

```
23 Инициализирует — : Instance(Instance) , CocoaWindow(CocoaWindow) , HIDManagerRef(nullptr)
27 Если (EventHandler)
30   Вызывает AddEventHandler(EventHandler)
```

<a id="sym-181661"></a>

## UE::StylusInput::Mac::FNSEventHandler::~FNSEventHandler

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.cpp, строка 34 · function

```
UE::StylusInput::Mac::FNSEventHandler::~FNSEventHandler()
```

AST · строки 34–41

```
36 Если (HIDManagerRef)
38   Вызывает CFRelease(HIDManagerRef)
39   Записывает в HIDManagerRef значение nullptr
```

<a id="sym-181662"></a>

## UE::StylusInput::Mac::FNSEventHandler::StartListen

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.cpp, строка 43 · function

```
void UE::StylusInput::Mac::FNSEventHandler::StartListen()
```

AST с фрагментами · строки 43–79

```
47 Если ( IsIOHIDAvailable() )
49   Вызывает LogVerbose(LOG_PREAMBLE, "Start IOHID")
50   Объявляет — IOHIDManagerRef hidManager = IOHIDManagerCreate(kCFAllocatorDefault, kIOHIDOptionsTypeNone);
51   Вызывает ensure(hidManager)
53   Вызывает IOHIDManagerSetDeviceMatching(hidManager, NULL)
56   Вызывает IOHIDManagerScheduleWithRunLoop(hidManager, CFRunLoopGetCurrent(), kCFRunLoopDefaultMode)
59   Объявляет — IOReturn openResult = IOHIDManagerOpen(hidManager, kIOHIDOptionsTypeNone);
60   Если (openResult != kIOReturnSuccess)
61     Вызывает NSLog(@"Failed to open IOHIDManager: 0x%08x", openResult)
65   Вызывает IOHIDManagerRegisterInputValueCallback(hidManager, HandleHIDEvent, this)
68   Записывает в this->HIDManagerRef значение hidManager
72 Вызывает LogVerbose(LOG_PREAMBLE, "Start NSEvent")
73 Вызывает ensure(TabletContextListener == nil)
75 Объявляет — NSEventMask mask = NSEventMaskTabletPoint | NSEventMaskTabletProximity | NSEventMaskLeftMouseDragged | NSEventMaskRightMouseDragged | NSEventMaskOtherMouseDragged | NSEventMaskMouseMoved;
76 Операция — TabletContextListener = ( [NSEvent addLocalMonitorForEventsMatchingMask:mask handler:^(NSEvent* Event)
78 Возвращает HandleNSEvent(Event)
78 Фрагмент с неоднозначным синтаксисом — ] )
78 Операция — ;
```

<a id="sym-181663"></a>

## UE::StylusInput::Mac::FNSEventHandler::StopListen

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.cpp, строка 81 · function

```
void UE::StylusInput::Mac::FNSEventHandler::StopListen()
```

AST с фрагментами · строки 81–96

```
83 Если ( IsIOHIDAvailable() && HIDManagerRef )
85   Вызывает IOHIDManagerUnscheduleFromRunLoop(HIDManagerRef, CFRunLoopGetCurrent(), kCFRunLoopDefaultMode)
86   Вызывает IOHIDManagerClose(HIDManagerRef, kIOHIDOptionsTypeNone)
87   Вызывает CFRelease(HIDManagerRef)
88   Записывает в HIDManagerRef значение nullptr
91 Если ( TabletContextListener == nil )
92   Завершает вызов без значения
94 Фрагмент с неоднозначным синтаксисом — [NSEvent removeMonitor:TabletContextListener]
94 Операция — ;
95 Записывает в TabletContextListener значение nil
```

<a id="sym-181664"></a>

## UE::StylusInput::Mac::FNSEventHandler::AddEventHandler

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.cpp, строка 98 · function

```
bool UE::StylusInput::Mac::FNSEventHandler::AddEventHandler(IStylusInputEventHandler * EventHandler)
```

AST · строки 98–113

```
100 Вызывает check(EventHandler)
102 Если (EventHandlers.Contains(EventHandler))
104   Вызывает LogWarning(LOG_PREAMBLE, FString::Format(TEXT("Event handler '{0}' already exists."), {EventHandler->GetName()}))
105   Возвращает false
108 Вызывает EventHandlers.Add(EventHandler)
110 Вызывает LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Event handler '{0}' was added."), {EventHandler->GetName()}))
112 Возвращает true
```

<a id="sym-181665"></a>

## UE::StylusInput::Mac::FNSEventHandler::RemoveEventHandler

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.cpp, строка 116 · function

```
bool UE::StylusInput::Mac::FNSEventHandler::RemoveEventHandler(IStylusInputEventHandler * EventHandler)
```

AST · строки 116–128

```
118 Вызывает check(EventHandler)
120 Объявляет — const bool bWasRemoved = EventHandlers.Remove(EventHandler) > 0;
122 Если (bWasRemoved)
124   Вызывает LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Event handler '{0}' was removed."), {EventHandler->GetName()}))
127 Возвращает bWasRemoved
```

<a id="sym-181666"></a>

## UE::StylusInput::Mac::FNSEventHandler::GetTabletContexts

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.cpp, строка 130 · function

```
FTabletContextContainer & UE::StylusInput::Mac::FNSEventHandler::GetTabletContexts()
```

Границы Ctags · строки 130–133

```
132 Возвращает TabletContexts
```

<a id="sym-181667"></a>

## UE::StylusInput::Mac::FNSEventHandler::DebugEvent

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.cpp, строка 135 · function

```
void UE::StylusInput::Mac::FNSEventHandler::DebugEvent(const FString & Message) const
```

AST · строки 135–141

```
137 Перебор — for (IStylusInputEventHandler* EventHandler : EventHandlers)
139   Вызывает EventHandler->OnDebugEvent(Message, Instance)
```

<a id="sym-181668"></a>

## UE::StylusInput::Mac::FNSEventHandler::IsIOHIDAvailable

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.cpp, строка 143 · function

```
bool UE::StylusInput::Mac::FNSEventHandler::IsIOHIDAvailable()
```

AST с фрагментами · строки 143–186

```
145 Объявляет — IOHIDManagerRef manager = IOHIDManagerCreate(kCFAllocatorDefault, kIOHIDOptionsTypeNone);
146 Если (!manager)
148   Вызывает NSLog(@"IOHIDManager could not be created.")
149   Возвращает false
153 Объявляет — IOReturn result = IOHIDManagerOpen(manager, kIOHIDOptionsTypeNone);
154 Если (result != kIOReturnSuccess)
156   Вызывает NSLog(@"IOHIDManagerOpen failed: 0x%08x", result)
157   Вызывает CFRelease(manager)
158   Возвращает false
161 Вызывает IOHIDManagerSetDeviceMatching(manager, NULL)
163 Объявляет — CFSetRef deviceSet = IOHIDManagerCopyDevices(manager);
164 Объявляет — bool hasDevices = false;
165 Если (deviceSet && CFGetTypeID(deviceSet) == CFSetGetTypeID())
167   Объявляет — CFIndex count = CFSetGetCount(deviceSet);
168   Записывает в hasDevices значение (count > 0)
171 Если (!hasDevices)
173   Вызывает NSLog(@"No HID devices found or permission denied.")
176 Если (deviceSet)
178   Вызывает CFRelease(deviceSet)
179   Записывает в deviceSet значение nullptr
182 Вызывает IOHIDManagerClose(manager, kIOHIDOptionsTypeNone)
183 Вызывает CFRelease(manager)
185 Возвращает hasDevices
```

<a id="sym-181669"></a>

## UE::StylusInput::Mac::FNSEventHandler::HandleHIDEvent

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.cpp, строка 188 · function

```
void UE::StylusInput::Mac::FNSEventHandler::HandleHIDEvent(void * context,IOReturn result,void * sender,IOHIDValueRef value)
```

AST · строки 188–226

```
191 Объявляет — IOHIDDeviceRef device = IOHIDElementGetDevice(IOHIDValueGetElement(value));
193 Объявляет — CFNumberRef productID = (CFNumberRef)IOHIDDeviceGetProperty(device, CFSTR(kIOHIDProductIDKey));
195 Объявляет — uint32 ID = 0;
196 Если (productID)
197   Вызывает CFNumberGetValue(productID, kCFNumberSInt32Type, &ID)
199 Записывает в CurrentTabletContextID значение ID
201 Объявляет — IOHIDElementRef elem = IOHIDValueGetElement(value);
202 Объявляет — uint32_t elementUsagePage = IOHIDElementGetUsagePage(elem);
203 Объявляет — uint32_t elementUsage = IOHIDElementGetUsage(elem);
204 Объявляет — CFIndex state = IOHIDValueGetIntegerValue(value);
206 Если (elementUsagePage == kHIDPage_Digitizer || elementUsagePage >= 0xFF00)
208   Выбор ветви — switch (elementUsage)
210     Ветка kHIDUsage_Dig_TipSwitch
211       Если (state)
211         Записывает в CurrentPenStatus значение CurrentPenStatus | EPenStatus::CursorIsTouching
212       Иначе
212         Записывает в CurrentPenStatus значение CurrentPenStatus & ~EPenStatus::CursorIsTouching
213       Выходит из ближайшего цикла или switch — break;
214     Ветка kHIDUsage_Dig_BarrelSwitch
215       Если (state)
215         Записывает в CurrentPenStatus значение CurrentPenStatus | EPenStatus::BarrelButtonPressed
216       Иначе
216         Записывает в CurrentPenStatus значение CurrentPenStatus & ~EPenStatus::BarrelButtonPressed
217       Выходит из ближайшего цикла или switch — break;
218     Ветка kHIDUsage_Dig_Eraser
219       Если (state)
219         Записывает в CurrentPenStatus значение CurrentPenStatus | EPenStatus::CursorIsInverted
220       Иначе
220         Записывает в CurrentPenStatus значение CurrentPenStatus & ~EPenStatus::CursorIsInverted
221       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-181670"></a>

## UE::StylusInput::Mac::TiltToOrientation

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.cpp, строка 229 · function

```
void UE::StylusInput::Mac::TiltToOrientation(NSPoint Tilt,float & outAzimuth,float & outAltitude)
```

AST · строки 229–243

```
231 Записывает в outAzimuth значение 0
232 Если (Tilt.x != 0)
234   Записывает в outAzimuth значение PI / 2 - FMath::Atan2(FMath::Cos(Tilt.x) * FMath::Sin(Tilt.y), FMath::Cos(Tilt.y) * FMath::Sin(Tilt.x))
235   Если (outAzimuth < 0)
236     Обновляет outAzimuth операцией += с 2 * PI
239 Записывает в outAltitude значение PI / 2 - FMath::Acos(FMath::Cos(Tilt.x) * FMath::Cos(Tilt.y))
241 Записывает в outAltitude значение FMath::RadiansToDegrees(outAltitude)
242 Записывает в outAzimuth значение FMath::RadiansToDegrees(outAzimuth)
```

<a id="sym-181671"></a>

## UE::StylusInput::Mac::FNSEventHandler::HandleNSEvent

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.cpp, строка 245 · function

```
NSEvent * UE::StylusInput::Mac::FNSEventHandler::HandleNSEvent(NSEvent * Event)
```

AST · строки 245–320

```
247 Вызывает ensure(Event)
249 Если (!Event.window)
250   Возвращает Event
252 Вызывает PacketStats.NewPacket()
253 Объявляет — FStylusInputPacket Packet;
255 Объявляет — NSPoint LocalPosition;
256 Вызывает ConvertCocoaEventPositionToSlate(Event, &LocalPosition)
258 Записывает в Packet.X значение LocalPosition.x
259 Записывает в Packet.Y значение LocalPosition.y
260 Записывает в Packet.Z значение Event.absoluteZ
262 Записывает в Packet.TimerTick значение (int32)Event.timestamp
263 Записывает в Packet.SerialNumber значение (int32)Event.pointingDeviceSerialNumber
265 Записывает в Packet.NormalPressure значение Event.pressure
266 Если (Event.pressure == 0)
268   Записывает в CurrentPenStatus значение CurrentPenStatus & ~EPenStatus::CursorIsTouching
269   Если (CurrentPacketType == EPacketType::OnDigitizer || CurrentPacketType == EPacketType::StylusDown)
270     Записывает в CurrentPacketType значение EPacketType::StylusUp
271   Иначе
272     Записывает в CurrentPacketType значение EPacketType::AboveDigitizer
275 Записывает в Packet.TangentPressure значение Event.tangentialPressure
277 Объявляет — float Azimuth = 0.f;
278 Объявляет — float Altitude = 0.f;
279 Вызывает TiltToOrientation(Event.tilt, Azimuth, Altitude)
281 Записывает в Packet.AzimuthOrientation значение Azimuth
282 Записывает в Packet.AltitudeOrientation значение Altitude
283 Записывает в Packet.TwistOrientation значение Event.rotation
285 Записывает в Packet.XTiltOrientation значение Event.tilt.x
286 Записывает в Packet.YTiltOrientation значение Event.tilt.y
288 Записывает в Packet.TabletContextID значение CurrentTabletContextID
290 Если (Event.buttonMask & NSEventButtonMaskPenTip || Event.pressure != 0)
292   Записывает в CurrentPenStatus значение CurrentPenStatus | EPenStatus::CursorIsTouching
293   Если (CurrentPacketType != EPacketType::OnDigitizer && CurrentPacketType != EPacketType::StylusDown)
294     Записывает в CurrentPacketType значение EPacketType::StylusDown
295   Иначе
296     Записывает в CurrentPacketType значение EPacketType::OnDigitizer
298 Иначе
300   Записывает в CurrentPenStatus значение CurrentPenStatus & ~EPenStatus::CursorIsTouching
303 Если (Event.buttonMask & NSEventButtonMaskPenLowerSide)
305   Записывает в CurrentPenStatus значение CurrentPenStatus | EPenStatus::BarrelButtonPressed
307 Иначе
309   Записывает в CurrentPenStatus значение CurrentPenStatus & ~EPenStatus::BarrelButtonPressed
312 Записывает в Packet.PenStatus значение CurrentPenStatus
313 Записывает в Packet.Type значение CurrentPacketType
315 Перебор — for (IStylusInputEventHandler* EventHandler : EventHandlers)
317   Вызывает EventHandler->OnPacket(Packet, Instance)
319 Возвращает Event
```

<a id="sym-181672"></a>

## UE::StylusInput::Mac::FNSEventHandler::ConvertCocoaEventPositionToSlate

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.cpp, строка 322 · function

```
bool UE::StylusInput::Mac::FNSEventHandler::ConvertCocoaEventPositionToSlate(NSEvent * Event,NSPoint * oPoint)
```

AST с фрагментами · строки 322–343

```
324 Если (!Event || !oPoint)
325   Возвращает false
327 Если (!CocoaWindow)
328   Возвращает false
330 Записывает в *oPoint значение Event.locationInWindow
333 Операция — *oPoint
334 Операция — *oPoint
335 Объявляет — NSSize windowSize = CocoaWindow.contentView.frame.size;
337 Объявляет — CGFloat scale = CocoaWindow.backingScaleFactor;
339 Обновляет oPoint->x операцией *= с scale
340 Записывает в oPoint->y значение (windowSize.height - oPoint->y) * scale
342 Возвращает true
```

<a id="sym-181673"></a>

## UE::StylusInput::Mac::FNSEventHandler::FNSEventHandler

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.h, строка 31 · prototype

```
UE::StylusInput::Mac::FNSEventHandler::FNSEventHandler(IStylusInputInstance * Instance,const FCocoaWindow * CocoaWindow,IStylusInputEventHandler * EventHandler)
```

[Разбор связанной реализации](symbols-0182.md#sym-181660)

<a id="sym-181674"></a>

## UE::StylusInput::Mac::FNSEventHandler::~FNSEventHandler

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.h, строка 32 · prototype

```
UE::StylusInput::Mac::FNSEventHandler::~FNSEventHandler()
```

[Разбор связанной реализации](symbols-0182.md#sym-181661)

<a id="sym-181675"></a>

## UE::StylusInput::Mac::FNSEventHandler::AddEventHandler

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.h, строка 34 · prototype

```
bool UE::StylusInput::Mac::FNSEventHandler::AddEventHandler(IStylusInputEventHandler * EventHandler)
```

[Разбор связанной реализации](symbols-0182.md#sym-181664)

<a id="sym-181676"></a>

## UE::StylusInput::Mac::FNSEventHandler::RemoveEventHandler

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.h, строка 35 · prototype

```
bool UE::StylusInput::Mac::FNSEventHandler::RemoveEventHandler(IStylusInputEventHandler * EventHandler)
```

[Разбор связанной реализации](symbols-0182.md#sym-181665)

<a id="sym-181677"></a>

## UE::StylusInput::Mac::FNSEventHandler::NumEventHandlers

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.h, строка 36 · function

```
int32 UE::StylusInput::Mac::FNSEventHandler::NumEventHandlers() const
```

Возвращает результат EventHandlers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает EventHandlers.Num()
```

<a id="sym-181678"></a>

## UE::StylusInput::Mac::FNSEventHandler::GetPacketsPerSecond

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.h, строка 38 · function

```
float UE::StylusInput::Mac::FNSEventHandler::GetPacketsPerSecond() const
```

Возвращает результат PacketStats.GetPacketsPerSecond без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает PacketStats.GetPacketsPerSecond()
```

<a id="sym-181679"></a>

## UE::StylusInput::Mac::FNSEventHandler::StartListen

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.h, строка 41 · prototype

```
void UE::StylusInput::Mac::FNSEventHandler::StartListen()
```

[Разбор связанной реализации](symbols-0182.md#sym-181662)

Комментарий исходника

```
Starts listening to events on all tablet contexts we have
```

<a id="sym-181680"></a>

## UE::StylusInput::Mac::FNSEventHandler::StopListen

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.h, строка 44 · prototype

```
void UE::StylusInput::Mac::FNSEventHandler::StopListen()
```

[Разбор связанной реализации](symbols-0182.md#sym-181663)

Комментарий исходника

```
Stops listening to events on all tablet contexts we have
```

<a id="sym-181681"></a>

## UE::StylusInput::Mac::FNSEventHandler::GetTabletContexts

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.h, строка 46 · prototype

```
FTabletContextContainer & UE::StylusInput::Mac::FNSEventHandler::GetTabletContexts()
```

[Разбор связанной реализации](symbols-0182.md#sym-181666)

<a id="sym-181682"></a>

## UE::StylusInput::Mac::FNSEventHandler::SetTabletContextID

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.h, строка 48 · prototype

```
void UE::StylusInput::Mac::FNSEventHandler::SetTabletContextID(uint32 ID)
```

Реализация для этой записи пока не установлена.

<a id="sym-181683"></a>

## UE::StylusInput::Mac::FNSEventHandler::SetCurrentPenStatus

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.h, строка 49 · prototype

```
void UE::StylusInput::Mac::FNSEventHandler::SetCurrentPenStatus(EPenStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-181684"></a>

## UE::StylusInput::Mac::FNSEventHandler::SetCurrentPacketType

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.h, строка 50 · prototype

```
void UE::StylusInput::Mac::FNSEventHandler::SetCurrentPacketType(EPacketType)
```

Реализация для этой записи пока не установлена.

<a id="sym-181685"></a>

## UE::StylusInput::Mac::FNSEventHandler::DebugEvent

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.h, строка 53 · prototype

```
void UE::StylusInput::Mac::FNSEventHandler::DebugEvent(const FString & Message) const
```

[Разбор связанной реализации](symbols-0182.md#sym-181667)

<a id="sym-181686"></a>

## UE::StylusInput::Mac::FNSEventHandler::IsIOHIDAvailable

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.h, строка 56 · prototype

```
bool UE::StylusInput::Mac::FNSEventHandler::IsIOHIDAvailable()
```

[Разбор связанной реализации](symbols-0182.md#sym-181668)

Комментарий исходника

```
Used to get the device ID of the device that sent the last event. We treat the actual event with NSEvent
```

<a id="sym-181687"></a>

## UE::StylusInput::Mac::FNSEventHandler::HandleHIDEvent

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.h, строка 57 · prototype

```
void UE::StylusInput::Mac::FNSEventHandler::HandleHIDEvent(void * context,IOReturn result,void * sender,IOHIDValueRef value)
```

[Разбор связанной реализации](symbols-0182.md#sym-181669)

<a id="sym-181688"></a>

## UE::StylusInput::Mac::FNSEventHandler::HandleNSEvent

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.h, строка 58 · prototype

```
NSEvent * UE::StylusInput::Mac::FNSEventHandler::HandleNSEvent(NSEvent * Event)
```

[Разбор связанной реализации](symbols-0182.md#sym-181671)

<a id="sym-181689"></a>

## UE::StylusInput::Mac::FNSEventHandler::ConvertCocoaEventPositionToSlate

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/NSEventHandler.h, строка 60 · prototype

```
bool UE::StylusInput::Mac::FNSEventHandler::ConvertCocoaEventPositionToSlate(NSEvent * Event,NSPoint * oPoint)
```

[Разбор связанной реализации](symbols-0182.md#sym-181672)

<a id="sym-181690"></a>

## UE::StylusInput::Mac::FStylusInputMacModule::StartupModule

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/StylusInputMacModule.cpp, строка 12 · prototype

```
void UE::StylusInput::Mac::FStylusInputMacModule::StartupModule()
```

[Разбор связанной реализации](symbols-0182.md#sym-181692)

<a id="sym-181691"></a>

## UE::StylusInput::Mac::FStylusInputMacModule::ShutdownModule

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/StylusInputMacModule.cpp, строка 13 · prototype

```
void UE::StylusInput::Mac::FStylusInputMacModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0182.md#sym-181693)

<a id="sym-181692"></a>

## UE::StylusInput::Mac::FStylusInputMacModule::StartupModule

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/StylusInputMacModule.cpp, строка 19 · function

```
void UE::StylusInput::Mac::FStylusInputMacModule::StartupModule()
```

AST · строки 19–26

```
21 Записывает в RegisteredInterface значение FMacInterface::Create()
22 Если (RegisteredInterface)
24   Вызывает RegisterInterface(RegisteredInterface.Get())
```

<a id="sym-181693"></a>

## UE::StylusInput::Mac::FStylusInputMacModule::ShutdownModule

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/StylusInputMacModule.cpp, строка 28 · function

```
void UE::StylusInput::Mac::FStylusInputMacModule::ShutdownModule()
```

AST · строки 28–36

```
30 Если (RegisteredInterface)
32   Вызывает UnregisterInterface(RegisteredInterface.Get())
34   Вызывает RegisteredInterface.Reset()
```

<a id="sym-181694"></a>

## IMPLEMENT_MODULE

Plugins/Editor/StylusInput/Source/StylusInputMac/Private/StylusInputMacModule.cpp, строка 39 · prototype

```
IMPLEMENT_MODULE(UE::StylusInput::Mac::FStylusInputMacModule,StylusInputMac)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-181695"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::FRealTimeStylusAPI

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusAPI.cpp, строка 18 · function

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::FRealTimeStylusAPI()
```

AST · строки 18–125

```
20 Записывает в bInitializedComLibrary значение FWindowsPlatformMisc::CoInitialize()
21 Если (!bInitializedComLibrary)
23   Вызывает LogError(LOG_PREAMBLE, "Could not initialize COM library.")
24   Завершает вызов без значения
27 Объявляет — auto GetDllHandle = [&DllHandles = DllHandles](const TCHAR* DllName) -> void* { void* DllHandle = FWindowsPlatformProcess::GetDllHandle(DllName); if (DllHandle) { DllHandles.Add(DllHandle); LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Retrieved DLL handle for {0}."), {DllName})); } else { LogError(LOG_PREAMBLE, FString::Format(TEXT("Could not get DLL handle for {0}."), {DllName})); } return DllHandle; };
41 Объявляет — auto GetDllExport = []<typename FFuncType>(const TCHAR* DllName, void* DllHandle, const TCHAR* ExportName, FFuncType& ExportHandle) { void* FuncPtr = FWindowsPlatformProcess::GetDllExport(DllHandle, ExportName); if (FuncPtr) { LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Retrieved DLL export '{0}' from {1}."), {ExportName, DllName})); } else { LogError(LOG_PREAMBLE, FString::Format(TEXT("Could not get DLL export '{0}' in {1}."), {ExportName, DllName})); } ExportHandle = static_cast<FFuncType>(FuncPtr); };
55 Объявляет — const TCHAR* Kernel32DllNAme = TEXT("Kernel32.dll");
56 Если (void* Kernel32DllHandle = GetDllHandle(Kernel32DllNAme))
58   Вызывает GetDllExport(Kernel32DllNAme, Kernel32DllHandle, TEXT("GetTickCount"), GetTickCount)
61 Объявляет — const TCHAR* User32DllName = TEXT("User32.dll");
62 Если (void* User32DllHandle = GetDllHandle(User32DllName))
64   Вызывает GetDllExport(User32DllName, User32DllHandle, TEXT("GetClientRect"), GetClientRect)
65   Вызывает GetDllExport(User32DllName, User32DllHandle, TEXT("GetDC"), GetDC)
66   Вызывает GetDllExport(User32DllName, User32DllHandle, TEXT("ReleaseDC"), ReleaseDC)
69 Объявляет — const TCHAR* Gdi32DllName = TEXT("Gdi32.dll");
70 Если (void* Gdi32DllHandle = GetDllHandle(Gdi32DllName))
72   Вызывает GetDllExport(Gdi32DllName, Gdi32DllHandle, TEXT("GetDeviceCaps"), GetDeviceCaps)
75 Объявляет — const TCHAR* Ole32DllName = TEXT("Ole32.dll");
76 Если (void* Ole32DllHandle = GetDllHandle(Ole32DllName))
78   Вызывает GetDllExport(Ole32DllName, Ole32DllHandle, TEXT("CoCreateInstance"), CoCreateInstance)
79   Вызывает GetDllExport(Ole32DllName, Ole32DllHandle, TEXT("CoCreateFreeThreadedMarshaler"), CoCreateFreeThreadedMarshaler)
80   Вызывает GetDllExport(Ole32DllName, Ole32DllHandle, TEXT("CoTaskMemFree"), CoTaskMemFree)
81   Вызывает GetDllExport(Ole32DllName, Ole32DllHandle, TEXT("StringFromGUID2"), StringFromGUID2)
84 Объявляет — const TCHAR* OleAut32DllName = TEXT("OleAut32.dll");
85 Если (void* OleAut32DllHandle = GetDllHandle(OleAut32DllName))
87   Вызывает GetDllExport(OleAut32DllName, OleAut32DllHandle, TEXT("SysFreeString"), SysFreeString)
88   Вызывает GetDllExport(OleAut32DllName, OleAut32DllHandle, TEXT("VariantClear"), VariantClear)
89   Вызывает GetDllExport(OleAut32DllName, OleAut32DllHandle, TEXT("VariantInit"), VariantInit)
94 Объявляет — const TCHAR* Shell32DllName = TEXT("Shell32.dll");
95 Если (void* Shell32DllHandle = GetDllHandle(Shell32DllName))
97   Операция — using FFuncSHGetKnownFolderPath = HRESULT(REFKNOWNFOLDERID, DWORD, HANDLE, PWSTR*);
98   Объявляет — FFuncSHGetKnownFolderPath* SHGetKnownFolderPath = nullptr;
100   Вызывает GetDllExport(Shell32DllName, Shell32DllHandle, TEXT("SHGetKnownFolderPath"), SHGetKnownFolderPath)
102   Если (SHGetKnownFolderPath && CoTaskMemFree)
104     Объявляет — PWSTR ProgramFilesCommonPath = nullptr;
105     Если (Succeeded(SHGetKnownFolderPath(FOLDERID_ProgramFilesCommon, 0, nullptr, &ProgramFilesCommonPath), LOG_PREAMBLE))
107       Объявляет — const FString InkDLLDirectory = FString(ProgramFilesCommonPath) + TEXT("\\microsoft shared\\ink");
108       Вызывает FPlatformProcess::PushDllDirectory(*InkDLLDirectory)
110       Объявляет — const TCHAR* RTSComDllName = TEXT("RTSCom.dll");
111       Объявляет — void* RTSComDllHandle = GetDllHandle(RTSComDllName);
112       Записывает в bHasRTSComDllHandle значение RTSComDllHandle != nullptr
114       Объявляет — const TCHAR* InkObjDllName = TEXT("InkObj.dll");
115       Объявляет — void* InkObjDllHandle = GetDllHandle(InkObjDllName);
116       Записывает в bHasInkObjDllHandle значение InkObjDllHandle != nullptr
118       Вызывает FPlatformProcess::PopDllDirectory(*InkDLLDirectory)
121     Вызывает CoTaskMemFree(ProgramFilesCommonPath)
```

<a id="sym-181696"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::FRealTimeStylusAPI::__anona25d0b150102

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusAPI.cpp, строка 27 · function

```
void * UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::FRealTimeStylusAPI::__anona25d0b150102(const TCHAR* DllName)
```

Лямбда AST · строки 27–39

```
27 Захват лямбды — [&DllHandles = DllHandles]
28 Объявляет — void* DllHandle = FWindowsPlatformProcess::GetDllHandle(DllName);
29 Если (DllHandle)
31   Вызывает DllHandles.Add(DllHandle)
32   Вызывает LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Retrieved DLL handle for {0}."), {DllName}))
34 Иначе
36   Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Could not get DLL handle for {0}."), {DllName}))
38 Возвращает DllHandle
```

<a id="sym-181697"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::~FRealTimeStylusAPI

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusAPI.cpp, строка 127 · function

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::~FRealTimeStylusAPI()
```

AST · строки 127–138

```
129 Перебор — for (void* DllHandle : DllHandles)
131   Вызывает FWindowsPlatformProcess::FreeDllHandle(DllHandle)
134 Если (bInitializedComLibrary)
136   Вызывает FWindowsPlatformMisc::CoUninitialize()
```

<a id="sym-181698"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::GetName

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusAPI.cpp, строка 140 · function

```
FName UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::GetName()
```

AST · строки 140–144

```
142 Объявляет — static FName Name("RealTimeStylus");
143 Возвращает Name
```

<a id="sym-181699"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::GetInstance

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusAPI.cpp, строка 146 · function

```
const FRealTimeStylusAPI & UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::GetInstance()
```

Границы Ctags · строки 146–150

```
148 Объявляет — static FRealTimeStylusAPI API;
149 Возвращает API
```

<a id="sym-181700"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::IsValid

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusAPI.cpp, строка 152 · function

```
bool UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::IsValid() const
```

AST · строки 152–173

```
154 Объявляет — bool bSuccess = true;
156 Обновляет bSuccess операцией &= с bInitializedComLibrary
157 Обновляет bSuccess операцией &= с GetTickCount != nullptr
158 Обновляет bSuccess операцией &= с GetClientRect != nullptr
159 Обновляет bSuccess операцией &= с GetDC != nullptr
160 Обновляет bSuccess операцией &= с ReleaseDC != nullptr
161 Обновляет bSuccess операцией &= с GetDeviceCaps != nullptr
162 Обновляет bSuccess операцией &= с CoCreateInstance != nullptr
163 Обновляет bSuccess операцией &= с CoCreateFreeThreadedMarshaler != nullptr
164 Обновляет bSuccess операцией &= с CoTaskMemFree != nullptr
165 Обновляет bSuccess операцией &= с StringFromGUID2 != nullptr
166 Обновляет bSuccess операцией &= с SysFreeString != nullptr
167 Обновляет bSuccess операцией &= с VariantClear != nullptr
168 Обновляет bSuccess операцией &= с VariantInit != nullptr
169 Обновляет bSuccess операцией &= с bHasRTSComDllHandle
170 Обновляет bSuccess операцией &= с bHasInkObjDllHandle
172 Возвращает bSuccess
```

<a id="sym-181701"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::GetName

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusAPI.h, строка 18 · prototype

```
FName UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::GetName()
```

[Разбор связанной реализации](symbols-0182.md#sym-181698)

<a id="sym-181702"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::GetInstance

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusAPI.h, строка 19 · prototype

```
const FRealTimeStylusAPI & UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::GetInstance()
```

[Разбор связанной реализации](symbols-0182.md#sym-181699)

<a id="sym-181703"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::IsValid

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusAPI.h, строка 21 · prototype

```
bool UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::IsValid() const
```

[Разбор связанной реализации](symbols-0182.md#sym-181700)

<a id="sym-181704"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::FRealTimeStylusAPI

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusAPI.h, строка 61 · prototype

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::FRealTimeStylusAPI()
```

[Разбор связанной реализации](symbols-0182.md#sym-181695)

<a id="sym-181705"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::~FRealTimeStylusAPI

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusAPI.h, строка 62 · prototype

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusAPI::~FRealTimeStylusAPI()
```

[Разбор связанной реализации](symbols-0182.md#sym-181697)

<a id="sym-181706"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::FRealTimeStylusInstance

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.cpp, строка 25 · function

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::FRealTimeStylusInstance(const uint32 ID,const HWND OSWindowHandle)
```

AST · строки 25–72

```
26 Инициализирует — : ID(ID) , RealTimeStylusAPI(FRealTimeStylusAPI::GetInstance())
29 Вызывает SetupWindowContext(OSWindowHandle)
31 Объявляет — void* OutInstance = nullptr;
32 Если (Failed(RealTimeStylusAPI.CoCreateInstance(CLSID_RealTimeStylus, nullptr, CLSCTX_ALL, IID_IRealTimeStylus, &OutInstance), LOG_PREAMBLE))
34   Вызывает LogError(LOG_PREAMBLE, "Could not create RealTimeStylus COM object instance!")
36 Записывает в RealTimeStylus значение static_cast<IRealTimeStylus*>(OutInstance)
38 Если (RealTimeStylus.IsValid())
40   Объявляет — TArray<GUID> DesiredPackets;
41   Вызывает DesiredPackets.Reserve(std::size(PacketPropertyConstants))
42   Вызывает Algo::Transform(PacketPropertyConstants, DesiredPackets, [](const FPacketPropertyConstant& Property) { return Property.Guid; })
44   Если (Failed(RealTimeStylus->SetDesiredPacketDescription(DesiredPackets.Num(), DesiredPackets.GetData()), LOG_PREAMBLE))
46     Вызывает LogError(LOG_PREAMBLE, "Could not set desired RealTimeStylus packet description!")
47     Записывает в bWasInitializedSuccessfully значение false
50   Если (Failed(RealTimeStylus->put_HWND(reinterpret_cast<HANDLE_PTR>(OSWindowHandle)), LOG_PREAMBLE))
52     Вызывает LogError(LOG_PREAMBLE, "Could not set RealTimeStylus window handle!")
53     Записывает в bWasInitializedSuccessfully значение false
56   Если (Failed(RealTimeStylus->put_Enabled(::Windows::TRUE), LOG_PREAMBLE))
58     Вызывает LogError(LOG_PREAMBLE, "Could not enable RealTimeStylus interface!")
59     Записывает в bWasInitializedSuccessfully значение false
62 Иначе
64   Вызывает LogError(LOG_PREAMBLE, "Stylus input via the RealTimeStylus interface is not available!")
65   Записывает в bWasInitializedSuccessfully значение false
68 Если (bWasInitializedSuccessfully)
70   Вызывает LogVerbose(LOG_PREAMBLE, "Successfully initialized RealTimeStylus COM object.")
```

<a id="sym-181707"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::FRealTimeStylusInstance::__anona0e683700102

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.cpp, строка 42 · function

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::FRealTimeStylusInstance::__anona0e683700102(const FPacketPropertyConstant& Property)
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — []
42 Возвращает Property.Guid
```

<a id="sym-181708"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::~FRealTimeStylusInstance

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.cpp, строка 74 · function

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::~FRealTimeStylusInstance()
```

AST · строки 74–81

```
76 Если (RealTimeStylus.IsValid())
78   Вызывает RealTimeStylus->RemoveAllStylusAsyncPlugins()
79   Вызывает RealTimeStylus->RemoveAllStylusSyncPlugins()
```

<a id="sym-181709"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::AddEventHandler

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.cpp, строка 83 · function

```
bool UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::AddEventHandler(IStylusInputEventHandler * EventHandler,const EEventHandlerThread Thread)
```

AST · строки 83–138

```
85 Если (!RealTimeStylus.IsValid())
87   Вызывает LogWarning(LOG_PREAMBLE, "Stylus input via the RealTimeStylus interface is not available; event handler was not installed.")
88   Возвращает false
91 Если (!EventHandler)
93   Вызывает LogWarning(LOG_PREAMBLE, "Tried to add nullptr as event handler.")
94   Возвращает false
97 Если (Thread == EEventHandlerThread::OnGameThread)
99   Если (!AsyncPlugin)
101     Вызывает EnablePlugin(EEventHandlerThread::OnGameThread, EventHandler)
103     Если (!AsyncPlugin)
105       Вызывает LogError(LOG_PREAMBLE, FString::Format( TEXT("Event handler '{0}' was not added since the game thread stylus input plugin could not be installed."), {EventHandler->GetName()}))
108       Возвращает false
111     Возвращает true
114   Возвращает AsyncPlugin->AddEventHandler(EventHandler)
117 Если (Thread == EEventHandlerThread::Asynchronous)
119   Если (!SyncPlugin)
121     Вызывает EnablePlugin(EEventHandlerThread::Asynchronous, EventHandler)
123     Если (!SyncPlugin)
125       Вызывает LogError(LOG_PREAMBLE, FString::Format( TEXT("Event handler '{0}' was not added since the asynchronous stylus input plugin could not be installed."), {EventHandler->GetName()}))
128       Возвращает false
131     Возвращает true
134   Возвращает SyncPlugin->AddEventHandler(EventHandler)
137 Возвращает false
```

<a id="sym-181710"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::RemoveEventHandler

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.cpp, строка 140 · function

```
bool UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::RemoveEventHandler(IStylusInputEventHandler * EventHandler)
```

AST · строки 140–181

```
142 Если (!RealTimeStylus.IsValid())
144   Возвращает false
147 Если (!EventHandler)
149   Вызывает LogWarning(LOG_PREAMBLE, "Tried to remove nullptr event handler.")
150   Возвращает false
153 Объявляет — bool bWasRemoved = false;
155 Если (AsyncPlugin && AsyncPlugin->RemoveEventHandler(EventHandler))
157   Записывает в bWasRemoved значение true
159   Если (AsyncPlugin->NumEventHandlers() == 0)
161     Вызывает DisablePlugin(EEventHandlerThread::OnGameThread)
165 Если (SyncPlugin && SyncPlugin->RemoveEventHandler(EventHandler))
167   Записывает в bWasRemoved значение true
169   Если (SyncPlugin->NumEventHandlers() == 0)
171     Вызывает DisablePlugin(EEventHandlerThread::Asynchronous)
175 Если (!bWasRemoved)
177   Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Event handler {0} does not exist."), {EventHandler->GetName()}))
180 Возвращает bWasRemoved
```

<a id="sym-181711"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetTabletContext

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.cpp, строка 183 · function

```
const TSharedPtr<IStylusInputTabletContext> UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetTabletContext(const uint32 TabletContextID)
```

Возвращает результат TabletContexts.Get с аргументами TabletContextID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает TabletContexts.Get(TabletContextID)
```

<a id="sym-181712"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetStylusInfo

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.cpp, строка 188 · function

```
const TSharedPtr<IStylusInputStylusInfo> UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetStylusInfo(uint32 StylusID)
```

Возвращает результат StylusInfos.Get с аргументами StylusID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает StylusInfos.Get(StylusID)
```

<a id="sym-181713"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetPacketsPerSecond

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.cpp, строка 193 · function

```
float UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetPacketsPerSecond(const EEventHandlerThread EventHandlerThread) const
```

AST · строки 193–206

```
195 Если (EventHandlerThread == EEventHandlerThread::Asynchronous)
197   Возвращает SyncPlugin ? SyncPlugin->GetPacketsPerSecond() : 0.0f
200 Если (EventHandlerThread == EEventHandlerThread::OnGameThread)
202   Возвращает AsyncPlugin ? AsyncPlugin->GetPacketsPerSecond() : 0.0f
205 Возвращает -1.0f
```

<a id="sym-181714"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetInterfaceName

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.cpp, строка 208 · function

```
FName UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetInterfaceName()
```

Возвращает результат FRealTimeStylusAPI::GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–211

```
210 Возвращает FRealTimeStylusAPI::GetName()
```

<a id="sym-181715"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetName

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.cpp, строка 213 · function

```
FText UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetName()
```

AST · строки 213–216

```
215 Возвращает FText::Format(LOCTEXT("RealTimeStylus", "RealTimeStylus #{0}"), ID)
```

<a id="sym-181716"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::WasInitializedSuccessfully

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.cpp, строка 218 · function

```
bool UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::WasInitializedSuccessfully() const
```

AST · строки 218–221

```
220 Возвращает bWasInitializedSuccessfully
```

<a id="sym-181717"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::SetupWindowContext

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.cpp, строка 223 · function

```
void UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::SetupWindowContext(const HWND HWindow)
```

AST · строки 223–303

```
225 Объявляет — RECT WindowRectangle;
226 Если (!ensure(RealTimeStylusAPI.GetClientRect(HWindow, &WindowRectangle)))
228   Вызывает LogError(LOG_PREAMBLE, "Could not retrieve window rectangle; failed to setup device context!")
229   Завершает вызов без значения
232 Если (WindowRectangle.right <= WindowRectangle.left || WindowRectangle.bottom <= WindowRectangle.top)
234   Вызывает LogError(LOG_PREAMBLE, "Window appears to be minimized; failed to setup device context!")
235   Завершает вызов без значения
238 Объявляет — const HDC HWindowDeviceContext = RealTimeStylusAPI.GetDC(HWindow);
239 Если (!ensure(HWindowDeviceContext))
241   Вызывает LogError(LOG_PREAMBLE, "Could not retrieve window device context; failed to setup device context!")
242   Завершает вызов без значения
245 Объявляет — auto CleanUp = [this, HWindow, HWindowDeviceContext] { RealTimeStylusAPI.ReleaseDC(HWindow, HWindowDeviceContext); };
250 Объявляет — const FVector2d DisplaySizeInMillimeters = { static_cast<double>(RealTimeStylusAPI.GetDeviceCaps(HWindowDeviceContext, HORZSIZE)), static_cast<double>(RealTimeStylusAPI.GetDeviceCaps(HWindowDeviceContext, VERTSIZE)) };
255 Если (!ensure(DisplaySizeInMillimeters.X > 0.0 && DisplaySizeInMillimeters.Y > 0.0))
257   Вызывает LogError(LOG_PREAMBLE, "Display size in millimeters is invalid; failed to setup device context!")
258   Вызывает CleanUp()
259   Завершает вызов без значения
262 Объявляет — const FVector2d DisplaySizeInPixels = { static_cast<double>(RealTimeStylusAPI.GetDeviceCaps(HWindowDeviceContext, HORZRES)), static_cast<double>(RealTimeStylusAPI.GetDeviceCaps(HWindowDeviceContext, VERTRES)) };
267 Если (!ensure(DisplaySizeInPixels.X > 0.0 && DisplaySizeInPixels.Y > 0.0))
269   Вызывает LogError(LOG_PREAMBLE, "Display size in pixels is invalid; failed to setup device context!")
270   Вызывает CleanUp()
271   Завершает вызов без значения
274 Объявляет — const FVector2d DisplayPixelsPerLogicalInch = { static_cast<double>(RealTimeStylusAPI.GetDeviceCaps(HWindowDeviceContext, LOGPIXELSX)), static_cast<double>(RealTimeStylusAPI.GetDeviceCaps(HWindowDeviceContext, LOGPIXELSY)) };
279 Если (!ensure(DisplayPixelsPerLogicalInch.X > 0.0 && DisplayPixelsPerLogicalInch.Y > 0.0))
281   Вызывает LogError(LOG_PREAMBLE, "Display pixels per logical inch is invalid; failed to setup device context!")
282   Вызывает CleanUp()
283   Завершает вызов без значения
286 Объявляет — const FVector2d WindowSizeInPixels = { static_cast<double>(WindowRectangle.right - WindowRectangle.left), static_cast<double>(WindowRectangle.bottom - WindowRectangle.top) };
291 Объявляет — const FVector2d DisplayMillimetersPerPixel = DisplaySizeInMillimeters / DisplaySizeInPixels;
292 Объявляет — const FVector2d WindowSizeInMillimeters = WindowSizeInPixels * DisplayMillimetersPerPixel;
293 Объявляет — const FVector2d MillimetersPerInch{25.4};
294 Объявляет — const FVector2d DisplayInchesPerPixel = MillimetersPerInch / DisplayMillimetersPerPixel;
296 Записывает в WindowContext.XYScale значение DisplayInchesPerPixel / DisplayPixelsPerLogicalInch
297 Записывает в WindowContext.XYMaximum значение WindowSizeInMillimeters * FVector2d{100.0} + FVector2d{0.5}
298 Записывает в WindowContext.WindowSize значение WindowSizeInPixels
300 Вызывает CleanUp()
302 Вызывает LogVerbose(LOG_PREAMBLE, "Successfully setup window context.")
```

<a id="sym-181718"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::SetupWindowContext::__anona0e683700202

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.cpp, строка 246 · function

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::SetupWindowContext::__anona0e683700202
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — [this, HWindow, HWindowDeviceContext]
247 Вызывает RealTimeStylusAPI.ReleaseDC(HWindow, HWindowDeviceContext)
```

<a id="sym-181719"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetWindowContext

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.cpp, строка 305 · function

```
const FWindowContext & UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetWindowContext() const
```

Границы Ctags · строки 305–308

```
307 Возвращает WindowContext
```

<a id="sym-181720"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::UpdateStylusInfo

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.cpp, строка 310 · function

```
void UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::UpdateStylusInfo(STYLUS_ID StylusID)
```

AST · строки 310–406

```
312 Если (!ensure(RealTimeStylus.IsValid()))
314   Завершает вызов без значения
317 Объявляет — TSharedPtr<FStylusInfo> StylusInfo = MakeShared<FStylusInfo>(StylusID);
319 Объявляет — TComPtr<IInkCursor> InkCursor = nullptr;
320 Если (Succeeded(RealTimeStylus->GetStylusForId(StylusID, &InkCursor), LOG_PREAMBLE) && InkCursor != nullptr)
322   Объявляет — BSTR String = nullptr;
323   Если (Succeeded(InkCursor->get_Name(&String), LOG_PREAMBLE))
325     Записывает в StylusInfo->Name значение String
326     Вызывает RealTimeStylusAPI.SysFreeString(String)
328   Иначе
330     Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Could not get name for stylus with ID {0}."), {static_cast<uint32>(StylusID)}))
333   Объявляет — TComPtr<IInkCursorButtons> Buttons = nullptr;
334   Объявляет — long NumButtons = 0;
335   Если (Succeeded(InkCursor->get_Buttons(&Buttons), LOG_PREAMBLE) && Buttons && Succeeded(Buttons->get_Count(&NumButtons), LOG_PREAMBLE))
338     Если (NumButtons > 0)
340       Объявляет — TArray<FStylusButton> StylusInfoButtons;
341       Вызывает StylusInfoButtons.Reserve(NumButtons)
343       Цикл — for (long ButtonIndex = 0; ButtonIndex < NumButtons; ++ButtonIndex)
345         Объявляет — VARIANT ButtonIdentifier;
346         Вызывает RealTimeStylusAPI.VariantInit(&ButtonIdentifier)
348         Записывает в ButtonIdentifier.vt значение VT_INT
349         Записывает в ButtonIdentifier.lVal значение ButtonIndex
351         Объявляет — TComPtr<IInkCursorButton> Button = nullptr;
352         Если (Succeeded(Buttons->Item(ButtonIdentifier, &Button), LOG_PREAMBLE))
354           Объявляет — FStylusButton NewButton;
356           Если (Succeeded(Button->get_Id(&String), LOG_PREAMBLE))
358             Записывает в NewButton.ID значение String
359             Вызывает RealTimeStylusAPI.SysFreeString(String)
361           Иначе
363             Вызывает LogError(LOG_PREAMBLE, FString::Format( TEXT("Could not get ID for button {0} for stylus with ID {1}."), {static_cast<int32>(ButtonIndex), static_cast<uint32>(StylusID)}))
367           Если (Succeeded(Button->get_Name(&String), LOG_PREAMBLE))
369             Записывает в NewButton.Name значение String
370             Вызывает RealTimeStylusAPI.SysFreeString(String)
372           Иначе
374             Вызывает LogError(LOG_PREAMBLE, FString::Format( TEXT("Could not get name for button {0} for stylus with ID {1}."), {static_cast<int32>(ButtonIndex), static_cast<uint32>(StylusID)}))
378           Если (!NewButton.ID.IsEmpty() && !NewButton.Name.IsEmpty())
380             Вызывает StylusInfoButtons.Emplace(NewButton)
383         Иначе
385           Вызывает LogError(LOG_PREAMBLE, FString::Format( TEXT("Could not get button {0} for stylus with ID {1}."), {static_cast<int32>(ButtonIndex), static_cast<uint32>(StylusID)}))
389         Вызывает RealTimeStylusAPI.VariantClear(&ButtonIdentifier)
392       Записывает в StylusInfo->Buttons значение MoveTemp(StylusInfoButtons)
395   Иначе
397     Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Could not get buttons for stylus with ID {0}."), {static_cast<uint32>(StylusID)}))
400 Иначе
402   Вызывает LogWarning(LOG_PREAMBLE, FString::Format(TEXT("Could not get stylus info for ID {0}."), {static_cast<uint32>(StylusID)}))
405 Вызывает StylusInfos.AddOrReplace(MoveTemp(StylusInfo))
```

<a id="sym-181721"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::UpdateTabletContexts

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.cpp, строка 408 · function

```
void UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::UpdateTabletContexts(const FTabletContextContainer & InTabletContexts)
```

Передаёт управление TabletContexts.Update с аргументами InTabletContexts. Сам вызов записан как отдельная инструкция.

AST · строки 408–411

```
410 Вызывает TabletContexts.Update(InTabletContexts)
```

<a id="sym-181722"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::EnablePlugin

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.cpp, строка 413 · function

```
void UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::EnablePlugin(const EEventHandlerThread EventHandlerThread,IStylusInputEventHandler * EventHandler)
```

AST · строки 413–469

```
415 Если (!ensure(RealTimeStylus.IsValid()))
417   Завершает вызов без значения
420 Если (EventHandlerThread == EEventHandlerThread::OnGameThread)
422   Записывает в AsyncPlugin значение MakeUnique<FRealTimeStylusPluginAsync>( this, FGetWindowContextCallback::CreateRaw(this, &FRealTimeStylusInstance::GetWindowContext), FUpdateTabletContextsCallback::CreateRaw(this, &FRealTimeStylusInstance::UpdateTabletContexts), FUpdateStylusInfoCallback::CreateRaw(this, &FRealTimeStylusInstance::UpdateStylusInfo), EventHandler )
430   Если (Succeeded(RealTimeStylus->AddStylusAsyncPlugin(ASYNC_PLUGIN_INDEX, AsyncPlugin.Get()), LOG_PREAMBLE))
432     Вызывает LogVerbose(LOG_PREAMBLE, "Added game thread stylus input plugin!")
434   Иначе
436     Вызывает LogError(LOG_PREAMBLE, "Could not add game thread stylus input plugin!")
437     Вызывает AsyncPlugin.Reset()
441 Если (EventHandlerThread == EEventHandlerThread::Asynchronous)
443   Записывает в SyncPlugin значение MakeUnique<FRealTimeStylusPluginSync>( this, FGetWindowContextCallback::CreateRaw(this, &FRealTimeStylusInstance::GetWindowContext), FUpdateTabletContextsCallback::CreateRaw(this, &FRealTimeStylusInstance::UpdateTabletContexts), FUpdateStylusInfoCallback::CreateRaw(this, &FRealTimeStylusInstance::UpdateStylusInfo), EventHandler )
451   Если (Succeeded(SyncPlugin->CreateFreeThreadMarshaler(), LOG_PREAMBLE))
453     Если (Succeeded(RealTimeStylus->AddStylusSyncPlugin(SYNC_PLUGIN_INDEX, SyncPlugin.Get()), LOG_PREAMBLE))
455       Вызывает LogVerbose(LOG_PREAMBLE, "Added asynchronous stylus input plugin!")
457     Иначе
459       Вызывает LogError(LOG_PREAMBLE, "Could not add asynchronous stylus input plugin!")
460       Вызывает SyncPlugin.Reset()
463   Иначе
465     Вызывает LogError(LOG_PREAMBLE, "Could not create free thread marshaler for asynchronous stylus input plugin!")
466     Вызывает SyncPlugin.Reset()
```

<a id="sym-181723"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::DisablePlugin

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.cpp, строка 471 · function

```
void UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::DisablePlugin(const EEventHandlerThread EventHandlerThread)
```

AST · строки 471–510

```
473 Если (!ensure(RealTimeStylus.IsValid()))
475   Завершает вызов без значения
478 Операция — #pragma warning(push)
479 Операция — #pragma warning(disable : 6387)
481 Если (EventHandlerThread == EEventHandlerThread::OnGameThread)
483   Если (Failed(RealTimeStylus->RemoveStylusAsyncPlugin(ASYNC_PLUGIN_INDEX, nullptr), LOG_PREAMBLE))
485     Вызывает LogError(LOG_PREAMBLE, "Could not remove game thread stylus input plugin!")
487   Иначе
489     Вызывает LogVerbose(LOG_PREAMBLE, "Removed game thread stylus input plugin!")
492   Вызывает AsyncPlugin.Reset()
495 Если (EventHandlerThread == EEventHandlerThread::Asynchronous)
497   Если (Failed(RealTimeStylus->RemoveStylusSyncPlugin(SYNC_PLUGIN_INDEX, nullptr), LOG_PREAMBLE))
499     Вызывает LogError(LOG_PREAMBLE, "Could not remove asynchronous stylus input plugin!")
501   Иначе
503     Вызывает LogVerbose(LOG_PREAMBLE, "Removed asynchronous stylus input plugin!")
506   Вызывает SyncPlugin.Reset()
509 Операция — #pragma warning(pop)
```

<a id="sym-181724"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::FRealTimeStylusInstance

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.h, строка 29 · prototype

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::FRealTimeStylusInstance(uint32 ID,HWND OSWindowHandle)
```

[Разбор связанной реализации](symbols-0182.md#sym-181706)

<a id="sym-181725"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::AddEventHandler

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.h, строка 32 · prototype

```
bool UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::AddEventHandler(IStylusInputEventHandler * EventHandler,EEventHandlerThread Thread)
```

[Разбор связанной реализации](symbols-0182.md#sym-181709)

<a id="sym-181726"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::RemoveEventHandler

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.h, строка 33 · prototype

```
bool UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::RemoveEventHandler(IStylusInputEventHandler * EventHandler)
```

[Разбор связанной реализации](symbols-0182.md#sym-181710)

<a id="sym-181727"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetTabletContext

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.h, строка 35 · prototype

```
const TSharedPtr<IStylusInputTabletContext> UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetTabletContext(uint32 TabletContextID)
```

[Разбор связанной реализации](symbols-0182.md#sym-181711)

<a id="sym-181728"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetStylusInfo

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.h, строка 36 · prototype

```
const TSharedPtr<IStylusInputStylusInfo> UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetStylusInfo(uint32 StylusID)
```

[Разбор связанной реализации](symbols-0182.md#sym-181712)

<a id="sym-181729"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetPacketsPerSecond

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.h, строка 38 · prototype

```
float UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetPacketsPerSecond(EEventHandlerThread EventHandlerThread) const
```

[Разбор связанной реализации](symbols-0182.md#sym-181713)

<a id="sym-181730"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetInterfaceName

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.h, строка 40 · prototype

```
FName UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetInterfaceName()
```

[Разбор связанной реализации](symbols-0182.md#sym-181714)

<a id="sym-181731"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetName

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.h, строка 41 · prototype

```
FText UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetName()
```

[Разбор связанной реализации](symbols-0182.md#sym-181715)

<a id="sym-181732"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::WasInitializedSuccessfully

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.h, строка 43 · prototype

```
bool UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::WasInitializedSuccessfully() const
```

[Разбор связанной реализации](symbols-0182.md#sym-181716)

<a id="sym-181733"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::EnablePlugin

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.h, строка 46 · prototype

```
void UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::EnablePlugin(EEventHandlerThread EventHandlerThread,IStylusInputEventHandler * EventHandler)
```

[Разбор связанной реализации](symbols-0182.md#sym-181722)

<a id="sym-181734"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::DisablePlugin

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.h, строка 47 · prototype

```
void UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::DisablePlugin(EEventHandlerThread EventHandlerThread)
```

[Разбор связанной реализации](symbols-0182.md#sym-181723)

<a id="sym-181735"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::SetupWindowContext

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.h, строка 49 · prototype

```
void UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::SetupWindowContext(HWND HWindow)
```

[Разбор связанной реализации](symbols-0182.md#sym-181717)

<a id="sym-181736"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetWindowContext

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.h, строка 50 · prototype

```
const FWindowContext & UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::GetWindowContext() const
```

[Разбор связанной реализации](symbols-0182.md#sym-181719)

<a id="sym-181737"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::UpdateStylusInfo

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.h, строка 52 · prototype

```
void UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::UpdateStylusInfo(STYLUS_ID StylusID)
```

[Разбор связанной реализации](symbols-0182.md#sym-181720)

<a id="sym-181738"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::UpdateTabletContexts

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInstance.h, строка 53 · prototype

```
void UE::StylusInput::RealTimeStylus::FRealTimeStylusInstance::UpdateTabletContexts(const FTabletContextContainer & InTabletContexts)
```

[Разбор связанной реализации](symbols-0182.md#sym-181721)

<a id="sym-181739"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInterface::GetName

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInterface.cpp, строка 23 · function

```
FName UE::StylusInput::RealTimeStylus::FRealTimeStylusInterface::GetName() const
```

Возвращает результат FRealTimeStylusAPI::GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает FRealTimeStylusAPI::GetName()
```

<a id="sym-181740"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInterface::CreateInstance

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInterface.cpp, строка 28 · function

```
IStylusInputInstance * UE::StylusInput::RealTimeStylus::FRealTimeStylusInterface::CreateInstance(SWindow & Window)
```

AST · строки 28–57

```
30 Если (FRefCountedInstance* ExistingRefCountedInstance = Instances.Find(&Window))
32   Операция — ++ExistingRefCountedInstance->RefCount
33   Возвращает ExistingRefCountedInstance->Instance.Get()
36 Объявляет — HWND OSWindowHandle = [&Window] { const TSharedPtr<const FGenericWindow> NativeWindow = Window.GetNativeWindow(); return NativeWindow.IsValid() ? static_cast<HWND>(NativeWindow->GetOSWindowHandle()) : nullptr; }();
42 Если (!OSWindowHandle)
44   Вызывает LogError("RealTimeStylusInterface", "Could not get native window handle.")
45   Возвращает nullptr
48 Объявляет — FRealTimeStylusInstance* NewInstance = Instances.Emplace( &Window, {MakeUnique<FRealTimeStylusInstance>(NextInstanceID++, OSWindowHandle), 1}).Instance.Get();
50 Если (!ensureMsgf(NewInstance, TEXT("RealTimeStylusInterface: Failed to create stylus input instance.")))
52   Вызывает Instances.Remove(&Window)
53   Возвращает nullptr
56 Возвращает NewInstance
```

<a id="sym-181741"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInterface::CreateInstance::__anonc5d131cc0102

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInterface.cpp, строка 37 · function

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusInterface::CreateInstance::__anonc5d131cc0102
```

Лямбда AST · строки 37–40

```
36 Захват лямбды — [&Window]
38 Объявляет — const TSharedPtr<const FGenericWindow> NativeWindow = Window.GetNativeWindow();
39 Возвращает NativeWindow.IsValid() ? static_cast<HWND>(NativeWindow->GetOSWindowHandle()) : nullptr
```

<a id="sym-181742"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInterface::ReleaseInstance

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInterface.cpp, строка 59 · function

```
bool UE::StylusInput::RealTimeStylus::FRealTimeStylusInterface::ReleaseInstance(IStylusInputInstance * Instance)
```

AST · строки 59–86

```
61 Вызывает check(Instance)
63 Объявляет — FRealTimeStylusInstance *const RealTimeStylusInstance = static_cast<FRealTimeStylusInstance*>(Instance);
66 Перебор — for (TTuple<SWindow*, FRefCountedInstance>& Entry : Instances)
68   Объявляет — FRefCountedInstance& RefCountedInstance = Entry.Get<1>();
70   Если (RefCountedInstance.Instance.Get() == RealTimeStylusInstance)
73     Вызывает check(RefCountedInstance.RefCount > 0)
74     Если (--RefCountedInstance.RefCount == 0)
77       Вызывает Instances.Remove(Entry.Key)
80     Возвращает true
84 Вызывает ensureMsgf(false, TEXT("RealTimeStylusInterface: Failed to find provided instance."))
85 Возвращает false
```

<a id="sym-181743"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInterface::Create

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInterface.cpp, строка 88 · function

```
TUniquePtr<IStylusInputInterface> UE::StylusInput::RealTimeStylus::FRealTimeStylusInterface::Create()
```

AST · строки 88–97

```
90 Если (FRealTimeStylusAPI::GetInstance().IsValid())
92   Объявляет — TUniquePtr<FRealTimeStylusInterface> RealTimeStylusInterface = MakeUnique<FRealTimeStylusInterface>();
93   Возвращает TUniquePtr<IStylusInputInterface>(MoveTemp(RealTimeStylusInterface))
96 Возвращает nullptr
```

<a id="sym-181744"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInterface::GetName

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInterface.h, строка 17 · prototype

```
FName UE::StylusInput::RealTimeStylus::FRealTimeStylusInterface::GetName() const
```

[Разбор связанной реализации](symbols-0182.md#sym-181739)

<a id="sym-181745"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInterface::CreateInstance

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInterface.h, строка 19 · prototype

```
IStylusInputInstance * UE::StylusInput::RealTimeStylus::FRealTimeStylusInterface::CreateInstance(SWindow & Window)
```

[Разбор связанной реализации](symbols-0182.md#sym-181740)

<a id="sym-181746"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInterface::ReleaseInstance

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInterface.h, строка 20 · prototype

```
bool UE::StylusInput::RealTimeStylus::FRealTimeStylusInterface::ReleaseInstance(IStylusInputInstance * Instance)
```

[Разбор связанной реализации](symbols-0182.md#sym-181742)

<a id="sym-181747"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusInterface::Create

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusInterface.h, строка 25 · prototype

```
TUniquePtr<IStylusInputInterface> UE::StylusInput::RealTimeStylus::FRealTimeStylusInterface::Create()
```

[Разбор связанной реализации](symbols-0182.md#sym-181743)

<a id="sym-181748"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::FRealTimeStylusPluginAsync

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.cpp, строка 7 · function

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::FRealTimeStylusPluginAsync(IStylusInputInstance * Instance,FGetWindowContextCallback && GetWindowContext,FUpdateTabletContextsCallback && UpdateTabletContextsCallback,FUpdateStylusInfoCallback UpdateStylusInfoCallback,IStylusInputEventHandler * EventHandler)
```

AST · строки 7–19

```
12 Инициализирует — : FRealTimeStylusPluginBase(Instance, MoveTemp(GetWindowContext), MoveTemp(UpdateTabletContextsCallback), MoveTemp(UpdateStylusInfoCallback))
14 Если (EventHandler)
17   Вызывает AddEventHandler(EventHandler)
```

<a id="sym-181749"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::~FRealTimeStylusPluginAsync

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.cpp, строка 21 · function

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::~FRealTimeStylusPluginAsync()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-181750"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::RealTimeStylusEnabled

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.cpp, строка 25 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::RealTimeStylusEnabled(IRealTimeStylus * RealTimeStylus,const ULONG TabletContextIDsCount,const TABLET_CONTEXT_ID * TabletContextIDs)
```

Возвращает результат ProcessRealTimeStylusEnabled с аргументами RealTimeStylus, TabletContextIDsCount, TabletContextIDs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–29

```
28 Возвращает ProcessRealTimeStylusEnabled(RealTimeStylus, TabletContextIDsCount, TabletContextIDs)
```

<a id="sym-181751"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::RealTimeStylusDisabled

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.cpp, строка 31 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::RealTimeStylusDisabled(IRealTimeStylus * RealTimeStylus,const ULONG TabletContextIDsCount,const TABLET_CONTEXT_ID * TabletContextIDs)
```

Возвращает результат ProcessRealTimeStylusDisabled с аргументами RealTimeStylus, TabletContextIDsCount, TabletContextIDs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–35

```
34 Возвращает ProcessRealTimeStylusDisabled(RealTimeStylus, TabletContextIDsCount, TabletContextIDs)
```

<a id="sym-181752"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusDown

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.cpp, строка 37 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusDown(IRealTimeStylus * RealTimeStylus,const StylusInfo * StylusInfo,const ULONG PropertyCount,LONG * PacketBuffer,LONG **)
```

AST · строки 37–41

```
40 Возвращает ProcessPackets(StylusInfo, 1, PropertyCount, EPacketType::StylusDown, reinterpret_cast<int32*>(PacketBuffer))
```

<a id="sym-181753"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusUp

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.cpp, строка 43 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusUp(IRealTimeStylus * RealTimeStylus,const StylusInfo * StylusInfo,const ULONG PropertyCount,LONG * PacketBuffer,LONG **)
```

AST · строки 43–47

```
46 Возвращает ProcessPackets(StylusInfo, 1, PropertyCount, EPacketType::StylusUp, reinterpret_cast<int32*>(PacketBuffer))
```

<a id="sym-181754"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::TabletAdded

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.cpp, строка 49 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::TabletAdded(IRealTimeStylus * RealTimeStylus,IInkTablet * Tablet)
```

Возвращает результат ProcessTabletAdded с аргументами Tablet. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает ProcessTabletAdded(Tablet)
```

<a id="sym-181755"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::TabletRemoved

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.cpp, строка 54 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::TabletRemoved(IRealTimeStylus * RealTimeStylus,const LONG TabletIndex)
```

Возвращает результат ProcessTabletRemoved с аргументами TabletIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает ProcessTabletRemoved(TabletIndex)
```

<a id="sym-181756"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::InAirPackets

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.cpp, строка 59 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::InAirPackets(IRealTimeStylus * RealTimeStylus,const StylusInfo * StylusInfo,const ULONG PacketCount,const ULONG PacketBufferLength,LONG * PacketBuffer,ULONG *,LONG **)
```

AST · строки 59–63

```
62 Возвращает ProcessPackets(StylusInfo, PacketCount, PacketBufferLength, EPacketType::AboveDigitizer, reinterpret_cast<int32*>(PacketBuffer))
```

<a id="sym-181757"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::Packets

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.cpp, строка 65 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::Packets(IRealTimeStylus * RealTimeStylus,const StylusInfo * StylusInfo,const ULONG PacketCount,const ULONG PacketBufferLength,LONG * PacketBuffer,ULONG *,LONG **)
```

AST · строки 65–69

```
68 Возвращает ProcessPackets(StylusInfo, PacketCount, PacketBufferLength, EPacketType::OnDigitizer, reinterpret_cast<int32*>(PacketBuffer))
```

<a id="sym-181758"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusInRange

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.cpp, строка 71 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusInRange(IRealTimeStylus * RealTimeStylus,TABLET_CONTEXT_ID TabletContextID,STYLUS_ID StylusID)
```

Возвращает результат ProcessStylusInRange с аргументами RealTimeStylus, TabletContextID, StylusID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает ProcessStylusInRange(RealTimeStylus, TabletContextID, StylusID)
```

<a id="sym-181759"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusOutOfRange

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.cpp, строка 76 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusOutOfRange(IRealTimeStylus * RealTimeStylus,TABLET_CONTEXT_ID TabletContextID,STYLUS_ID StylusID)
```

AST · строки 76–79

```
78 Возвращает E_NOTIMPL
```

<a id="sym-181760"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusButtonDown

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.cpp, строка 81 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusButtonDown(IRealTimeStylus * RealTimeStylus,STYLUS_ID StylusID,const GUID * GuidStylusButton,POINT * StylusPos)
```

AST · строки 81–85

```
84 Возвращает E_NOTIMPL
```

<a id="sym-181761"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusButtonUp

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.cpp, строка 87 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusButtonUp(IRealTimeStylus * RealTimeStylus,STYLUS_ID StylusID,const GUID * GuidStylusButton,POINT * StylusPos)
```

AST · строки 87–90

```
89 Возвращает E_NOTIMPL
```

<a id="sym-181762"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::CustomStylusDataAdded

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.cpp, строка 92 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::CustomStylusDataAdded(IRealTimeStylus * RealTimeStylus,const GUID * GuidId,ULONG DataCount,const BYTE * Data)
```

AST · строки 92–95

```
94 Возвращает E_NOTIMPL
```

<a id="sym-181763"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::SystemEvent

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.cpp, строка 97 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::SystemEvent(IRealTimeStylus * RealTimeStylus,TABLET_CONTEXT_ID TabletContextID,STYLUS_ID StylusID,SYSTEM_EVENT Event,SYSTEM_EVENT_DATA EventData)
```

AST · строки 97–101

```
100 Возвращает E_NOTIMPL
```

<a id="sym-181764"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::Error

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.cpp, строка 103 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::Error(IRealTimeStylus *,IStylusPlugin *,const RealTimeStylusDataInterest DataInterest,const HRESULT ErrorCode,LONG_PTR *)
```

Возвращает результат ProcessError с аргументами DataInterest, ErrorCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–107

```
106 Возвращает ProcessError(DataInterest, ErrorCode)
```

<a id="sym-181765"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::UpdateMapping

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.cpp, строка 109 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::UpdateMapping(IRealTimeStylus * RealTimeStylus)
```

AST · строки 109–112

```
111 Возвращает E_NOTIMPL
```

<a id="sym-181766"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::DataInterest

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.cpp, строка 114 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::DataInterest(RealTimeStylusDataInterest * DataInterest)
```

Возвращает результат ProcessDataInterest с аргументами DataInterest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает ProcessDataInterest(DataInterest)
```

<a id="sym-181767"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::FRealTimeStylusPluginAsync

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 12 · prototype

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::FRealTimeStylusPluginAsync(IStylusInputInstance * Instance,FGetWindowContextCallback && GetWindowContext,FUpdateTabletContextsCallback && UpdateTabletContextsCallback,FUpdateStylusInfoCallback UpdateStylusInfoCallback,IStylusInputEventHandler * EventHandler)
```

[Разбор связанной реализации](symbols-0182.md#sym-181748)

<a id="sym-181768"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::QueryInterface

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 18 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::QueryInterface(REFIID InterfaceID,void ** InterfaceObject)
```

AST · строки 18–29

```
20 Если (InterfaceID == IID_IStylusAsyncPlugin || InterfaceID == IID_IUnknown)
22   Записывает в *InterfaceObject значение this
23   Вызывает AddRef()
24   Возвращает S_OK
27 Записывает в *InterfaceObject значение nullptr
28 Возвращает E_NOINTERFACE
```

<a id="sym-181769"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::AddRef

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 31 · function

```
ULONG UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::AddRef()
```

AST · строки 31–34

```
33 Возвращает ++RefCount
```

<a id="sym-181770"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::Release

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 36 · function

```
ULONG UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::Release()
```

AST · строки 36–43

```
38 Объявляет — const int32 NewRefCount = --RefCount;
39 Если (NewRefCount == 0)
40   Операция — delete this
42 Возвращает NewRefCount
```

<a id="sym-181771"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::RealTimeStylusEnabled

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 46 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::RealTimeStylusEnabled(IRealTimeStylus * RealTimeStylus,ULONG TabletContextIDsCount,const TABLET_CONTEXT_ID * TabletContextIDs)
```

[Разбор связанной реализации](symbols-0182.md#sym-181750)

Комментарий исходника

```
IStylusPlugin
```

<a id="sym-181772"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::RealTimeStylusDisabled

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 47 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::RealTimeStylusDisabled(IRealTimeStylus * RealTimeStylus,ULONG TabletContextIDsCount,const TABLET_CONTEXT_ID * TabletContextIDs)
```

[Разбор связанной реализации](symbols-0182.md#sym-181751)

<a id="sym-181773"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusDown

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 48 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusDown(IRealTimeStylus * RealTimeStylus,const StylusInfo * StylusInfo,ULONG PropertyCount,LONG * PacketBuffer,LONG ** InOutPkt)
```

[Разбор связанной реализации](symbols-0182.md#sym-181752)

<a id="sym-181774"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusUp

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 49 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusUp(IRealTimeStylus * RealTimeStylus,const StylusInfo * StylusInfo,ULONG PropertyCount,LONG * PacketBuffer,LONG ** InOutPkt)
```

[Разбор связанной реализации](symbols-0182.md#sym-181753)

<a id="sym-181775"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::TabletAdded

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 50 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::TabletAdded(IRealTimeStylus * RealTimeStylus,IInkTablet * Tablet)
```

[Разбор связанной реализации](symbols-0182.md#sym-181754)

<a id="sym-181776"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::TabletRemoved

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 51 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::TabletRemoved(IRealTimeStylus * RealTimeStylus,LONG TabletIndex)
```

[Разбор связанной реализации](symbols-0182.md#sym-181755)

<a id="sym-181777"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::InAirPackets

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 52 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::InAirPackets(IRealTimeStylus * RealTimeStylus,const StylusInfo * StylusInfo,ULONG PacketCount,ULONG PacketBufferLength,LONG * PacketBuffer,ULONG * InOutPacketCount,LONG ** InOutPacketBuffer)
```

[Разбор связанной реализации](symbols-0182.md#sym-181756)

<a id="sym-181778"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::Packets

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 53 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::Packets(IRealTimeStylus * RealTimeStylus,const StylusInfo * StylusInfo,ULONG PacketCount,ULONG PacketBufferLength,LONG * PacketBuffer,ULONG * InOutPacketCount,LONG ** InOutPacketBuffer)
```

[Разбор связанной реализации](symbols-0182.md#sym-181757)

<a id="sym-181779"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusInRange

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 54 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusInRange(IRealTimeStylus * RealTimeStylus,TABLET_CONTEXT_ID TabletContextID,STYLUS_ID StylusID)
```

[Разбор связанной реализации](symbols-0182.md#sym-181758)

<a id="sym-181780"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusOutOfRange

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 55 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusOutOfRange(IRealTimeStylus * RealTimeStylus,TABLET_CONTEXT_ID TabletContextID,STYLUS_ID StylusID)
```

[Разбор связанной реализации](symbols-0182.md#sym-181759)

<a id="sym-181781"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusButtonDown

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 56 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusButtonDown(IRealTimeStylus * RealTimeStylus,STYLUS_ID StylusID,const GUID * GuidStylusButton,POINT * StylusPos)
```

[Разбор связанной реализации](symbols-0182.md#sym-181760)

<a id="sym-181782"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusButtonUp

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 57 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::StylusButtonUp(IRealTimeStylus * RealTimeStylus,STYLUS_ID StylusID,const GUID * GuidStylusButton,POINT * StylusPos)
```

[Разбор связанной реализации](symbols-0182.md#sym-181761)

<a id="sym-181783"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::CustomStylusDataAdded

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 58 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::CustomStylusDataAdded(IRealTimeStylus * RealTimeStylus,const GUID * GuidId,ULONG DataCount,const BYTE * Data)
```

[Разбор связанной реализации](symbols-0182.md#sym-181762)

<a id="sym-181784"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::SystemEvent

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 59 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::SystemEvent(IRealTimeStylus * RealTimeStylus,TABLET_CONTEXT_ID TabletContextID,STYLUS_ID StylusID,SYSTEM_EVENT Event,SYSTEM_EVENT_DATA EventData)
```

[Разбор связанной реализации](symbols-0182.md#sym-181763)

<a id="sym-181785"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::Error

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 60 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::Error(IRealTimeStylus * RealTimeStylus,IStylusPlugin * Plugin,RealTimeStylusDataInterest DataInterest,HRESULT ErrorCode,LONG_PTR * InternalKey)
```

[Разбор связанной реализации](symbols-0182.md#sym-181764)

<a id="sym-181786"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::UpdateMapping

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 61 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::UpdateMapping(IRealTimeStylus * RealTimeStylus)
```

[Разбор связанной реализации](symbols-0182.md#sym-181765)

<a id="sym-181787"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::DataInterest

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 62 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::DataInterest(RealTimeStylusDataInterest * DataInterest)
```

[Разбор связанной реализации](symbols-0182.md#sym-181766)

<a id="sym-181788"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::GetName

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginAsync.h, строка 65 · function

```
FString UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginAsync::GetName() const
```

AST · строки 65–65

```
65 Возвращает "OnGameThread"
```

<a id="sym-181789"></a>

## UE::StylusInput::RealTimeStylus::SetupTabletContextMetadata

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 21 · function

```
bool UE::StylusInput::RealTimeStylus::SetupTabletContextMetadata(IInkTablet & InkTablet,FTabletContext & TabletContext)
```

AST · строки 21–81

```
23 Объявляет — const FRealTimeStylusAPI& RealTimeStylusAPI = FRealTimeStylusAPI::GetInstance();
25 Объявляет — bool bSuccess = true;
27 Объявляет — BSTR String = nullptr;
28 Если (Succeeded(InkTablet.get_Name(&String), LOG_PREAMBLE))
30   Записывает в TabletContext.Name значение String
31   Вызывает RealTimeStylusAPI.SysFreeString(String)
33 Иначе
35   Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Could not get name for TabletContext with ID {0}."), {TabletContext.ID}))
36   Записывает в bSuccess значение false
39 Если (Succeeded(InkTablet.get_PlugAndPlayId(&String), LOG_PREAMBLE))
41   Записывает в TabletContext.PlugAndPlayID значение FString(String)
42   Вызывает RealTimeStylusAPI.SysFreeString(String)
44 Иначе
46   Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Could not get plug and play ID for TabletContext with ID {0}."), {TabletContext.ID}))
47   Записывает в bSuccess значение false
50 Объявляет — TComPtr<IInkRectangle> Rectangle = nullptr;
51 Если (Succeeded(InkTablet.get_MaximumInputRectangle(&Rectangle), LOG_PREAMBLE))
53   Объявляет — long Top, Left, Bottom, Right;
54   Если (Succeeded(Rectangle->GetRectangle(&Top, &Left, &Bottom, &Right), LOG_PREAMBLE))
56     Записывает в TabletContext.InputRectangle значение {Left, Top, Right, Bottom}
59 Иначе
61   Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Could not get input rectangle for TabletContext with ID {0}."), {TabletContext.ID}))
62   Записывает в bSuccess значение false
65 Объявляет — TabletHardwareCapabilities HardwareCapabilities;
66 Если (Succeeded(InkTablet.get_HardwareCapabilities(&HardwareCapabilities), LOG_PREAMBLE))
68   Записывает в TabletContext.HardwareCapabilities значение static_cast<ETabletHardwareCapabilities>(HardwareCapabilities & THWC_Integrated) | static_cast<ETabletHardwareCapabilities>(HardwareCapabilities & THWC_CursorMustTouch) | static_cast<ETabletHardwareCapabilities>(HardwareCapabilities & THWC_HardProximity) | static_cast<ETabletHardwareCapabilities>(HardwareCapabilities & THWC_CursorsHavePhysicalIds)
74 Иначе
76   Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Could not get hardware capabilities for TabletContext with ID {0}."), {TabletContext.ID}))
77   Записывает в bSuccess значение false
80 Возвращает bSuccess
```

<a id="sym-181790"></a>

## UE::StylusInput::RealTimeStylus::SetPropertyX

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 86 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertyX(FStylusInputPacket & Packet,const int32 Value,const int8 * Data)
```

AST · строки 86–93

```
88 Объявляет — const double& Scale = reinterpret_cast<const double*>(Data)[0];
89 Объявляет — const double& Maximum = reinterpret_cast<const double*>(Data)[1];
90 Объявляет — const double& WindowWidth = reinterpret_cast<const double*>(Data)[2];
92 Записывает в Packet.X значение Value / Scale / Maximum * WindowWidth
```

<a id="sym-181791"></a>

## UE::StylusInput::RealTimeStylus::SetPropertyY

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 96 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertyY(FStylusInputPacket & Packet,const int32 Value,const int8 * Data)
```

AST · строки 96–103

```
98 Объявляет — const double& Scale = reinterpret_cast<const double*>(Data)[0];
99 Объявляет — const double& Maximum = reinterpret_cast<const double*>(Data)[1];
100 Объявляет — const double& WindowHeight = reinterpret_cast<const double*>(Data)[2];
102 Записывает в Packet.Y значение Value / Scale / Maximum * WindowHeight
```

<a id="sym-181792"></a>

## UE::StylusInput::RealTimeStylus::SetPropertyZ

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 106 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertyZ(FStylusInputPacket & Packet,const int32 Value,const int8 * Data)
```

AST · строки 106–112

```
108 Объявляет — const int32& Minimum = reinterpret_cast<const int32*>(Data)[0];
109 Объявляет — const int32& Maximum = reinterpret_cast<const int32*>(Data)[1];
111 Записывает в Packet.Z значение static_cast<float>(Value - Minimum) / (Maximum - Minimum)
```

<a id="sym-181793"></a>

## UE::StylusInput::RealTimeStylus::SetPropertyPacketStatus

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 115 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertyPacketStatus(FStylusInputPacket & Packet,const int32 Value,const int8 *)
```

AST · строки 115–118

```
117 Записывает в Packet.PenStatus значение static_cast<EPenStatus>(Value)
```

<a id="sym-181794"></a>

## UE::StylusInput::RealTimeStylus::SetPropertyTimerTick

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 121 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertyTimerTick(FStylusInputPacket & Packet,const int32 Value,const int8 * Data)
```

AST · строки 121–129

```
123 Ветка препроцессора — #if 0
124   Записывает в Packet.TimerTick значение Value
125   Ветка препроцессора — #else
126     Объявляет — FRealTimeStylusAPI::FFuncGetTickCount* const FuncGetTickCount = *reinterpret_cast<decltype(FuncGetTickCount)*>(Data);
127     Записывает в Packet.TimerTick значение FuncGetTickCount()
```

<a id="sym-181795"></a>

## UE::StylusInput::RealTimeStylus::SetPropertySerialNumber

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 132 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertySerialNumber(FStylusInputPacket & Packet,const int32 Value,const int8 * Data)
```

Выполняет присваивание Packet.SerialNumber из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в Packet.SerialNumber значение Value
```

<a id="sym-181796"></a>

## UE::StylusInput::RealTimeStylus::SetPropertyNormalPressure

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 138 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertyNormalPressure(FStylusInputPacket & Packet,const int32 Value,const int8 * Data)
```

AST · строки 138–144

```
140 Объявляет — const int32& Minimum = reinterpret_cast<const int32*>(Data)[0];
141 Объявляет — const int32& Maximum = reinterpret_cast<const int32*>(Data)[1];
143 Записывает в Packet.NormalPressure значение static_cast<float>(Value - Minimum) / (Maximum - Minimum)
```

<a id="sym-181797"></a>

## UE::StylusInput::RealTimeStylus::SetPropertyTangentPressure

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 147 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertyTangentPressure(FStylusInputPacket & Packet,const int32 Value,const int8 * Data)
```

AST · строки 147–153

```
149 Объявляет — const int32& Minimum = reinterpret_cast<const int32*>(Data)[0];
150 Объявляет — const int32& Maximum = reinterpret_cast<const int32*>(Data)[1];
152 Записывает в Packet.TangentPressure значение static_cast<float>(Value - Minimum) / (Maximum - Minimum)
```

<a id="sym-181798"></a>

## UE::StylusInput::RealTimeStylus::SetPropertyButtonPressure

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 156 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertyButtonPressure(FStylusInputPacket & Packet,const int32 Value,const int8 * Data)
```

AST · строки 156–162

```
158 Объявляет — const int32& Minimum = reinterpret_cast<const int32*>(Data)[0];
159 Объявляет — const int32& Maximum = reinterpret_cast<const int32*>(Data)[1];
161 Записывает в Packet.ButtonPressure значение static_cast<float>(Value - Minimum) / (Maximum - Minimum)
```

<a id="sym-181799"></a>

## UE::StylusInput::RealTimeStylus::SetPropertyXTiltOrientation

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 165 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertyXTiltOrientation(FStylusInputPacket & Packet,const int32 Value,const int8 * Data)
```

AST · строки 165–170

```
167 Объявляет — const float& Resolution = reinterpret_cast<const float*>(Data)[0];
169 Записывает в Packet.XTiltOrientation значение Value / Resolution
```

<a id="sym-181800"></a>

## UE::StylusInput::RealTimeStylus::SetPropertyYTiltOrientation

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 173 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertyYTiltOrientation(FStylusInputPacket & Packet,const int32 Value,const int8 * Data)
```

AST · строки 173–178

```
175 Объявляет — const float& Resolution = reinterpret_cast<const float*>(Data)[0];
177 Записывает в Packet.YTiltOrientation значение Value / Resolution
```

<a id="sym-181801"></a>

## UE::StylusInput::RealTimeStylus::SetPropertyAzimuthOrientation

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 181 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertyAzimuthOrientation(FStylusInputPacket & Packet,const int32 Value,const int8 * Data)
```

AST · строки 181–186

```
183 Объявляет — const float& Resolution = reinterpret_cast<const float*>(Data)[0];
185 Записывает в Packet.AzimuthOrientation значение Value / Resolution
```

<a id="sym-181802"></a>

## UE::StylusInput::RealTimeStylus::SetPropertyAltitudeOrientation

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 189 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertyAltitudeOrientation(FStylusInputPacket & Packet,const int32 Value,const int8 * Data)
```

AST · строки 189–194

```
191 Объявляет — const float& Resolution = reinterpret_cast<const float*>(Data)[0];
193 Записывает в Packet.AltitudeOrientation значение Value / Resolution
```

<a id="sym-181803"></a>

## UE::StylusInput::RealTimeStylus::SetPropertyTwistOrientation

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 197 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertyTwistOrientation(FStylusInputPacket & Packet,const int32 Value,const int8 * Data)
```

AST · строки 197–202

```
199 Объявляет — const float& Resolution = reinterpret_cast<const float*>(Data)[0];
201 Записывает в Packet.TwistOrientation значение Value / Resolution
```

<a id="sym-181804"></a>

## UE::StylusInput::RealTimeStylus::SetPropertyPitchRotation

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 205 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertyPitchRotation(FStylusInputPacket & Packet,const int32 Value,const int8 * Data)
```

AST · строки 205–210

```
207 Объявляет — const float& Resolution = reinterpret_cast<const float*>(Data)[0];
209 Записывает в Packet.PitchRotation значение Value / Resolution
```

<a id="sym-181805"></a>

## UE::StylusInput::RealTimeStylus::SetPropertyRollRotation

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 213 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertyRollRotation(FStylusInputPacket & Packet,const int32 Value,const int8 * Data)
```

AST · строки 213–218

```
215 Объявляет — const float& Resolution = reinterpret_cast<const float*>(Data)[0];
217 Записывает в Packet.RollRotation значение Value / Resolution
```

<a id="sym-181806"></a>

## UE::StylusInput::RealTimeStylus::SetPropertyYawRotation

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 221 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertyYawRotation(FStylusInputPacket & Packet,const int32 Value,const int8 * Data)
```

AST · строки 221–226

```
223 Объявляет — const float& Resolution = reinterpret_cast<const float*>(Data)[0];
225 Записывает в Packet.YawRotation значение Value / Resolution
```

<a id="sym-181807"></a>

## UE::StylusInput::RealTimeStylus::SetPropertyWidth

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 229 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertyWidth(FStylusInputPacket & Packet,const int32 Value,const int8 * Data)
```

AST · строки 229–234

```
231 Объявляет — const float& Resolution = reinterpret_cast<const float*>(Data)[0];
233 Записывает в Packet.Width значение Value / Resolution
```

<a id="sym-181808"></a>

## UE::StylusInput::RealTimeStylus::SetPropertyHeight

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 237 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertyHeight(FStylusInputPacket & Packet,const int32 Value,const int8 * Data)
```

AST · строки 237–242

```
239 Объявляет — const float& Resolution = reinterpret_cast<const float*>(Data)[0];
241 Записывает в Packet.Height значение Value / Resolution
```

<a id="sym-181809"></a>

## UE::StylusInput::RealTimeStylus::SetPropertyFingerContactConfidence

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 245 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertyFingerContactConfidence(FStylusInputPacket & Packet,const int32 Value,const int8 * Data)
```

AST · строки 245–251

```
247 Объявляет — const int32& Minimum = reinterpret_cast<const int32*>(Data)[0];
248 Объявляет — const int32& Maximum = reinterpret_cast<const int32*>(Data)[1];
250 Записывает в Packet.FingerContactConfidence значение static_cast<float>(Value - Minimum) / (Maximum - Minimum)
```

<a id="sym-181810"></a>

## UE::StylusInput::RealTimeStylus::SetPropertyDeviceContactID

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 254 · function

```
void UE::StylusInput::RealTimeStylus::SetPropertyDeviceContactID(FStylusInputPacket & Packet,const int32 Value,const int8 * Data)
```

Выполняет присваивание Packet.DeviceContactID из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 254–257

```
256 Записывает в Packet.DeviceContactID значение Value
```

<a id="sym-181811"></a>

## UE::StylusInput::RealTimeStylus::GetSetPropertyFunc

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 260 · function

```
FPacketPropertyHandler::FFuncSetProperty * UE::StylusInput::RealTimeStylus::GetSetPropertyFunc(const EPacketPropertyType Type)
```

AST с фрагментами · строки 260–310

```
262 Выбор ветви — switch (Type)
264   Ветка EPacketPropertyType::X
265     Возвращает &SetPropertyX
266   Ветка EPacketPropertyType::Y
267     Возвращает &SetPropertyY
268   Ветка EPacketPropertyType::Z
269     Возвращает &SetPropertyZ
270   Ветка EPacketPropertyType::PacketStatus
271     Возвращает &SetPropertyPacketStatus
272   Ветка EPacketPropertyType::TimerTick
273     Возвращает &SetPropertyTimerTick
274   Ветка EPacketPropertyType::SerialNumber
275     Возвращает &SetPropertySerialNumber
276   Ветка EPacketPropertyType::NormalPressure
277     Возвращает &SetPropertyNormalPressure
278   Ветка EPacketPropertyType::TangentPressure
279     Возвращает &SetPropertyTangentPressure
280   Ветка EPacketPropertyType::ButtonPressure
281     Возвращает &SetPropertyButtonPressure
282   Ветка EPacketPropertyType::XTiltOrientation
283     Возвращает &SetPropertyXTiltOrientation
284   Ветка EPacketPropertyType::YTiltOrientation
285     Возвращает &SetPropertyYTiltOrientation
286   Ветка EPacketPropertyType::AzimuthOrientation
287     Возвращает &SetPropertyAzimuthOrientation
288   Ветка EPacketPropertyType::AltitudeOrientation
289     Возвращает &SetPropertyAltitudeOrientation
290   Ветка EPacketPropertyType::TwistOrientation
291     Возвращает &SetPropertyTwistOrientation
292   Ветка EPacketPropertyType::PitchRotation
293     Возвращает &SetPropertyPitchRotation
294   Ветка EPacketPropertyType::RollRotation
295     Возвращает &SetPropertyRollRotation
296   Ветка EPacketPropertyType::YawRotation
297     Возвращает &SetPropertyYawRotation
298   Ветка EPacketPropertyType::Width
299     Возвращает &SetPropertyWidth
300   Ветка EPacketPropertyType::Height
301     Возвращает &SetPropertyHeight
302   Ветка EPacketPropertyType::FingerContactConfidence
303     Возвращает &SetPropertyFingerContactConfidence
304   Ветка EPacketPropertyType::DeviceContactID
305     Возвращает &SetPropertyDeviceContactID
306   Ветка default
307     Вызывает checkSlow(false)
308     Возвращает nullptr
```

<a id="sym-181812"></a>

## UE::StylusInput::RealTimeStylus::AssignSetPropertyData

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 313 · function

```
void UE::StylusInput::RealTimeStylus::AssignSetPropertyData(const EPacketPropertyType Type,int8 * const Data,const FWindowContext & WindowContext,const FPacketProperty & Description)
```

AST с фрагментами · строки 313–368

```
315 Объявляет — int8* DataCurrent = Data;
317 Объявляет — auto Add = [&DataCurrent]<typename T>(T Value) { *reinterpret_cast<T*>(DataCurrent) = Value; DataCurrent += sizeof(T); };
323 Выбор ветви — switch (Type)
325   Ветка EPacketPropertyType::X
326     Вызывает Add(WindowContext.XYScale.X)
327     Вызывает Add(WindowContext.XYMaximum.X)
328     Вызывает Add(WindowContext.WindowSize.X)
329     Выходит из ближайшего цикла или switch — break;
330   Ветка EPacketPropertyType::Y
331     Вызывает Add(WindowContext.XYScale.Y)
332     Вызывает Add(WindowContext.XYMaximum.Y)
333     Вызывает Add(WindowContext.WindowSize.Y)
334     Выходит из ближайшего цикла или switch — break;
335   Ветка EPacketPropertyType::Z
336   Ветка EPacketPropertyType::NormalPressure
337   Ветка EPacketPropertyType::TangentPressure
338   Ветка EPacketPropertyType::ButtonPressure
339   Ветка EPacketPropertyType::FingerContactConfidence
340     Вызывает Add(Description.Minimum)
341     Вызывает Add(Description.Maximum)
342     Выходит из ближайшего цикла или switch — break;
343   Ветка EPacketPropertyType::XTiltOrientation
344   Ветка EPacketPropertyType::YTiltOrientation
345   Ветка EPacketPropertyType::AzimuthOrientation
346   Ветка EPacketPropertyType::AltitudeOrientation
347   Ветка EPacketPropertyType::TwistOrientation
348   Ветка EPacketPropertyType::PitchRotation
349   Ветка EPacketPropertyType::RollRotation
350   Ветка EPacketPropertyType::YawRotation
351   Ветка EPacketPropertyType::Width
352   Ветка EPacketPropertyType::Height
353     Вызывает Add(Description.Resolution)
354     Выходит из ближайшего цикла или switch — break;
355   Ветка EPacketPropertyType::TimerTick
356     Вызывает Add(FRealTimeStylusAPI::GetInstance().GetTickCount)
357     Выходит из ближайшего цикла или switch — break;
358   Ветка EPacketPropertyType::PacketStatus
359   Ветка EPacketPropertyType::SerialNumber
360   Ветка EPacketPropertyType::DeviceContactID
362     Выходит из ближайшего цикла или switch — break;
363   Ветка default
364     Вызывает checkSlow(false)
367 Вызывает check(std::distance(Data, DataCurrent) <= DataBufferLength)
```

<a id="sym-181813"></a>

## UE::StylusInput::RealTimeStylus::SetupTabletContextPacketDescriptionData

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 370 · function

```
bool UE::StylusInput::RealTimeStylus::SetupTabletContextPacketDescriptionData(IRealTimeStylus * RealTimeStylus,const FWindowContext & WindowContext,FTabletContext & TabletContext)
```

AST · строки 370–473

```
372 Объявляет — const FRealTimeStylusAPI& RealTimeStylusAPI = FRealTimeStylusAPI::GetInstance();
374 Объявляет — auto InvalidatePacketDescriptions = [&PacketDescriptions = TabletContext.PacketProperties](const int32 StartingIndex) { for (int32 Index = StartingIndex; Index < static_cast<int32>(EPacketPropertyType::Num_Enumerators); ++Index) { PacketDescriptions[Index] = {}; } };
382 Объявляет — FLOAT InkToDeviceScaleX = 0.0f;
383 Объявляет — FLOAT InkToDeviceScaleY = 0.0f;
384 Объявляет — ULONG PropertiesCount = 0;
385 Объявляет — PACKET_PROPERTY* Properties = nullptr;
386 Если (Succeeded(RealTimeStylus->GetPacketDescriptionData(TabletContext.ID, &InkToDeviceScaleX, &InkToDeviceScaleY, &PropertiesCount, &Properties), LOG_PREAMBLE))
388   Если (!Properties)
390     Вызывает LogWarning(LOG_PREAMBLE, FString::Format( TEXT("Retrieved nullptr when trying to get packet description data for TabletContext with ID {0}."), {TabletContext.ID}))
392     Возвращает false
395   Если (PropertiesCount == 0)
397     Вызывает LogWarning(LOG_PREAMBLE, FString::Format( TEXT("Retrieved zero packets properties when trying to get packet description data for TabletContext with ID {0}."), {TabletContext.ID}))
400     Возвращает false
403   Цикл — for (ULONG Index = 0; Index < PropertiesCount; ++Index)
405     Операция — #pragma warning(push)
406     Операция — #pragma warning(disable : 28199)
407     Объявляет — const PACKET_PROPERTY& Property = Properties[Index];
408     Операция — #pragma warning(pop)
410     Объявляет — bool bFoundProperty = false;
411     Перебор — for (const FPacketPropertyConstant& PropertyConstant : PacketPropertyConstants)
413       Если (Property.guid == PropertyConstant.Guid)
415         Объявляет — const ETabletSupportedProperties SupportedProperty = static_cast<ETabletSupportedProperties>( 1 << static_cast<std::underlying_type_t<ETabletSupportedProperties>>(PropertyConstant.PacketPropertyType) );
418         Записывает в TabletContext.SupportedProperties значение TabletContext.SupportedProperties | SupportedProperty
420         Объявляет — FPacketProperty& PropertyProperty = TabletContext.PacketProperties[Index];
421         Записывает в PropertyProperty.Type значение static_cast<EPacketPropertyType>(PropertyConstant.PacketPropertyType)
422         Записывает в PropertyProperty.Minimum значение Property.PropertyMetrics.nLogicalMin
423         Записывает в PropertyProperty.Maximum значение Property.PropertyMetrics.nLogicalMax
424         Записывает в PropertyProperty.MetricUnit значение static_cast<ETabletPropertyMetricUnit>(Property.PropertyMetrics.Units)
425         Записывает в PropertyProperty.Resolution значение Property.PropertyMetrics.fResolution
427         Объявляет — FPacketPropertyHandler& PropertyPropertyHandler = TabletContext.PacketPropertyHandlers[Index];
428         Записывает в PropertyPropertyHandler.SetProperty значение GetSetPropertyFunc(PropertyConstant.PacketPropertyType)
429         Вызывает AssignSetPropertyData<FPacketPropertyHandler::SetPropertyDataBufferLength>( PropertyConstant.PacketPropertyType, PropertyPropertyHandler.SetPropertyData, WindowContext, PropertyProperty)
432         Если (static_cast<int8>(PropertyProperty.MetricUnit) >= static_cast<int8>(ETabletPropertyMetricUnit::Num_Enumerators))
434           Записывает в PropertyProperty.MetricUnit значение ETabletPropertyMetricUnit::Default
436           Вызывает LogWarning(LOG_PREAMBLE, FString::Format( TEXT("Encountered unknown metric unit value '{0}' while evaluating packet description data for TabletContext with ID {1}."), {static_cast<int8>(PropertyProperty.MetricUnit), TabletContext.ID}))
441         Записывает в bFoundProperty значение true
442         Выходит из ближайшего цикла или switch — break;
446     Если (!bFoundProperty)
448       Объявляет — wchar_t GUIDStringBuffer[64];
449       Объявляет — const int32 GUIDStringLength = RealTimeStylusAPI.StringFromGUID2(Property.guid, GUIDStringBuffer, std::size(GUIDStringBuffer));
450       Если (ensure(GUIDStringLength > 0))
452         Вызывает LogWarning(LOG_PREAMBLE, FString::Format( TEXT("Encountered unknown property '{0}' while evaluating packet description data for TabletContext with ID {1}."), {GUIDStringBuffer, TabletContext.ID}))
459   Вызывает RealTimeStylusAPI.CoTaskMemFree(Properties)
461   Вызывает InvalidatePacketDescriptions(PropertiesCount)
463 Иначе
465   Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Could not get packet description data for TabletContext with ID {0}."), {TabletContext.ID}))
467   Вызывает InvalidatePacketDescriptions(0)
469   Возвращает false
472 Возвращает true
```

<a id="sym-181814"></a>

## UE::StylusInput::RealTimeStylus::SetupTabletContextPacketDescriptionData::__anon29ad16450102

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 375 · function

```
UE::StylusInput::RealTimeStylus::SetupTabletContextPacketDescriptionData::__anon29ad16450102(const int32 StartingIndex)
```

Лямбда AST · строки 375–380

```
374 Захват лямбды — [&PacketDescriptions = TabletContext.PacketProperties]
376 Цикл — for (int32 Index = StartingIndex; Index < static_cast<int32>(EPacketPropertyType::Num_Enumerators); ++Index)
378   Записывает в PacketDescriptions[Index] значение {}
```

<a id="sym-181815"></a>

## UE::StylusInput::RealTimeStylus::SetupTabletContext

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 475 · function

```
bool UE::StylusInput::RealTimeStylus::SetupTabletContext(IRealTimeStylus * RealTimeStylus,const FWindowContext & WindowContext,FTabletContext & TabletContext)
```

AST · строки 475–491

```
477 Объявляет — TComPtr<IInkTablet> InkTablet = nullptr;
479 Если (Failed(RealTimeStylus->GetTabletFromTabletContextId(TabletContext.ID, &InkTablet), LOG_PREAMBLE))
481   Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Could not get tablet context data for ID {0}."), {TabletContext.ID}))
482   Возвращает false
485 Объявляет — bool bSuccess = true;
487 Обновляет bSuccess операцией &= с SetupTabletContextMetadata(*InkTablet, TabletContext)
488 Обновляет bSuccess операцией &= с SetupTabletContextPacketDescriptionData(RealTimeStylus, WindowContext, TabletContext)
490 Возвращает bSuccess
```

<a id="sym-181816"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::AddEventHandler

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 493 · function

```
bool UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::AddEventHandler(IStylusInputEventHandler * EventHandler)
```

AST с фрагментами · строки 493–508

```
495 Вызывает check(EventHandler)
497 Если (EventHandlers.Contains(EventHandler))
499   Вызывает LogWarning(LOG_PREAMBLE, FString::Format(TEXT("Event handler '{0}' already exists in {1} plugin."), {EventHandler->GetName(), GetName()}))
500   Возвращает false
503 Вызывает EventHandlers.Add(EventHandler)
505 Вызывает LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Event handler '{0}' was added to {1} plugin."), {EventHandler->GetName(), GetName()}))
507 Возвращает true
```

<a id="sym-181817"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::RemoveEventHandler

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 510 · function

```
bool UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::RemoveEventHandler(IStylusInputEventHandler * EventHandler)
```

AST с фрагментами · строки 510–522

```
512 Фрагмент с неоднозначным синтаксисом — check(EventHandler) const
514 Объявляет — bool bWasRemoved = EventHandlers.Remove(EventHandler) > 0;
516 Если (bWasRemoved)
518   Вызывает LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Event handler '{0}' was removed from {1} plugin."), {EventHandler->GetName(), GetName()}))
521 Возвращает bWasRemoved
```

<a id="sym-181818"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::FRealTimeStylusPluginBase

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 524 · function

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::FRealTimeStylusPluginBase(IStylusInputInstance * Instance,FGetWindowContextCallback && GetWindowContextCallback,FUpdateTabletContextsCallback && UpdateTabletContextsCallback,FUpdateStylusInfoCallback && UpdateStylusInfoCallback)
```

AST с фрагментами · строки 524–535

```
528 Инициализирует — : Instance(Instance) , GetWindowContextCallback(MoveTemp(GetWindowContextCallback)) , UpdateTabletContextsCallback(MoveTemp(UpdateTabletContextsCallback)) , UpdateStylusInfoCallback(MoveTemp(UpdateStylusInfoCallback))
533 Вызывает check(this->GetWindowContextCallback.IsBound())
534 Вызывает check(this->UpdateTabletContextsCallback.IsBound())
```

<a id="sym-181819"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::DebugEvent

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 537 · function

```
void UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::DebugEvent(const FString & Message) const
```

AST · строки 537–543

```
539 Перебор — for (IStylusInputEventHandler* EventHandler : EventHandlers)
541   Вызывает EventHandler->OnDebugEvent(Message, Instance)
```

<a id="sym-181820"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessDataInterest

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 545 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessDataInterest(RealTimeStylusDataInterest * DataInterest)
```

AST · строки 545–568

```
547 Объявляет — constexpr bool bGetAllData = false;
549 Если (bGetAllData)
551   Записывает в *DataInterest значение RTSDI_AllData
553   Вызывает DebugEvent("Requested all data from stylus input.")
555 Иначе
557   Записывает в *DataInterest значение static_cast<RealTimeStylusDataInterest>( RTSDI_Error | RTSDI_RealTimeStylusEnabled | RTSDI_RealTimeStylusDisabled | RTSDI_InAirPackets | RTSDI_Packets | RTSDI_StylusInRange | RTSDI_StylusDown | RTSDI_StylusUp)
563   Вызывает DebugEvent("Requested data for Error, RealTimeStylusEnabled, RealTimeStylusDisabled, InAirPackets, Packets, StylusInRange, StylusDown, " "StylusUp from stylus input (DataInterest event).")
567 Возвращает S_OK
```

<a id="sym-181821"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessError

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 570 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessError(RealTimeStylusDataInterest DataInterest,const HRESULT ErrorCode)
```

AST · строки 570–632

```
572 Объявляет — constexpr bool bShowAllErrors = false;
574 Если (bShowAllErrors || ErrorCode != E_NOTIMPL)
576   Объявляет — const char* DataInterestStr = [DataInterest] { switch (DataInterest) { case RTSDI_AllData: return "AllData"; case RTSDI_None: return "None"; case RTSDI_Error: return "Error"; case RTSDI_RealTimeStylusEnabled: return "RealTimeStylusEnabled"; case RTSDI_RealTimeStylusDisabled: return "RealTimeStylusDisabled"; case RTSDI_StylusNew: return "StylusNew"; case RTSDI_StylusInRange: return "StylusInRange"; case RTSDI_InAirPackets: return "InAirPackets"; case RTSDI_StylusOutOfRange: return "StylusOutOfRange"; case RTSDI_StylusDown: return "StylusDown"; case RTSDI_Packets: return "Packets"; case RTSDI_StylusUp: return "StylusUp"; case RTSDI_StylusButtonUp: return "StylusButtonUp"; case RTSDI_StylusButtonDown: return "StylusButtonDown"; case RTSDI_SystemEvents: return "SystemEvents"; case RTSDI_TabletAdded: return "TabletAdded"; case RTSDI_TabletRemoved: return "TabletRemoved"; case RTSDI_CustomStylusDataAdded: return "CustomStylusDataAdded"; case RTSDI_UpdateMapping: return "UpdateMapping"; case RTSDI_DefaultEvents: return "DefaultEvents"; } return "<unknown>"; }();
624   Объявляет — const FString ErrorMessage = FString::Format(TEXT("Error in {0} plugin: {1}, Error={2} ({3})."), { GetName(), DataInterestStr, _com_error(ErrorCode).ErrorMessage(), static_cast<int32>(ErrorCode) });
628   Вызывает DebugEvent(ErrorMessage)
631 Возвращает S_OK
```

<a id="sym-181822"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessError::__anon29ad16450202

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 577 · function

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessError::__anon29ad16450202
```

Лямбда AST · строки 577–622

```
576 Захват лямбды — [DataInterest]
578 Выбор ветви — switch (DataInterest)
580   Ветка RTSDI_AllData
581     Возвращает "AllData"
582   Ветка RTSDI_None
583     Возвращает "None"
584   Ветка RTSDI_Error
585     Возвращает "Error"
586   Ветка RTSDI_RealTimeStylusEnabled
587     Возвращает "RealTimeStylusEnabled"
588   Ветка RTSDI_RealTimeStylusDisabled
589     Возвращает "RealTimeStylusDisabled"
590   Ветка RTSDI_StylusNew
591     Возвращает "StylusNew"
592   Ветка RTSDI_StylusInRange
593     Возвращает "StylusInRange"
594   Ветка RTSDI_InAirPackets
595     Возвращает "InAirPackets"
596   Ветка RTSDI_StylusOutOfRange
597     Возвращает "StylusOutOfRange"
598   Ветка RTSDI_StylusDown
599     Возвращает "StylusDown"
600   Ветка RTSDI_Packets
601     Возвращает "Packets"
602   Ветка RTSDI_StylusUp
603     Возвращает "StylusUp"
604   Ветка RTSDI_StylusButtonUp
605     Возвращает "StylusButtonUp"
606   Ветка RTSDI_StylusButtonDown
607     Возвращает "StylusButtonDown"
608   Ветка RTSDI_SystemEvents
609     Возвращает "SystemEvents"
610   Ветка RTSDI_TabletAdded
611     Возвращает "TabletAdded"
612   Ветка RTSDI_TabletRemoved
613     Возвращает "TabletRemoved"
614   Ветка RTSDI_CustomStylusDataAdded
615     Возвращает "CustomStylusDataAdded"
616   Ветка RTSDI_UpdateMapping
617     Возвращает "UpdateMapping"
618   Ветка RTSDI_DefaultEvents
619     Возвращает "DefaultEvents"
621 Возвращает "<unknown>"
```

<a id="sym-181823"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessPackets

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 634 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessPackets(const StylusInfo * StylusInfo,uint32 PacketCount,uint32 PacketBufferLength,EPacketType Type,const int32 * PacketBuffer)
```

AST с фрагментами · строки 634–671

```
637 Вызывает checkSlow(StylusInfo)
638 Фрагмент с неоднозначным синтаксисом — checkSlow(PacketBuffer) const
640 Объявляет — FPacketPropertyHandler* Handlers = GetPacketPropertyHandlers(StylusInfo->tcid);
641 Если (!Handlers)
643   Возвращает E_FAIL
646 Объявляет — const uint32 PropertyCount = PacketBufferLength / PacketCount;
647 Вызывает checkSlow(PropertyCount < static_cast<uint32>(EPacketPropertyType::Num_Enumerators))
649 Цикл — for (uint32 PacketIndex = 0; PacketIndex < PacketCount; PacketIndex += PropertyCount)
651   Вызывает PacketStats.NewPacket()
653   Объявляет — FStylusInputPacket Packet{StylusInfo->tcid, StylusInfo->cid, Type};
655   Цикл — for (uint32 PropertyIndex = 0; PropertyIndex < PropertyCount; ++PropertyIndex)
657     Объявляет — const FPacketPropertyHandler& Handler = Handlers[PropertyIndex];
658     Вызывает checkSlow(Handler.SetProperty) Handler.SetProperty(Packet, PacketBuffer[PropertyIndex], Handler.SetPropertyData)
662   Перебор — for (IStylusInputEventHandler* EventHandler : EventHandlers)
664     Вызывает EventHandler->OnPacket(Packet, Instance)
667   Обновляет PacketBuffer операцией += с PropertyCount
670 Возвращает S_OK
```

<a id="sym-181824"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessRealTimeStylusEnabled

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 673 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessRealTimeStylusEnabled(IRealTimeStylus * RealTimeStylus,const uint32 TabletContextIDsCount,const TABLET_CONTEXT_ID * TabletContextIDs)
```

AST · строки 673–679

```
676 Вызывает DebugEvent("Stylus input was enabled (RealTimeStylusEnabled event).")
678 Возвращает UpdateTabletContexts(RealTimeStylus, TabletContextIDsCount, TabletContextIDs)
```

<a id="sym-181825"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessRealTimeStylusDisabled

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 681 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessRealTimeStylusDisabled(IRealTimeStylus * RealTimeStylus,const uint32 TabletContextIDsCount,const TABLET_CONTEXT_ID * TabletContextIDs)
```

AST · строки 681–687

```
684 Вызывает DebugEvent("Stylus input was disabled (RealTimeStylusDisabled event).")
686 Возвращает UpdateTabletContexts(RealTimeStylus, TabletContextIDsCount, TabletContextIDs)
```

<a id="sym-181826"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessStylusInRange

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 689 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessStylusInRange(IRealTimeStylus * RealTimeStylus,TABLET_CONTEXT_ID TabletContextID,STYLUS_ID StylusID)
```

AST · строки 689–693

```
691 Вызывает UpdateStylusInfoCallback.Execute(StylusID)
692 Возвращает S_OK
```

<a id="sym-181827"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessTabletAdded

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 695 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessTabletAdded(IInkTablet * Tablet)
```

AST · строки 695–701

```
700 Возвращает E_NOTIMPL
```

<a id="sym-181828"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessTabletRemoved

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 703 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessTabletRemoved(LONG TabletIndex)
```

AST · строки 703–710

```
709 Возвращает E_NOTIMPL
```

<a id="sym-181829"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::GetPacketPropertyHandlers

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 712 · function

```
const FPacketPropertyHandler * UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::GetPacketPropertyHandlers(uint32 TabletContextID) const
```

AST · строки 712–716

```
714 Объявляет — const TSharedPtr<FTabletContext> TabletContext = TabletContexts.Get(TabletContextID);
715 Возвращает TabletContext ? TabletContext->PacketPropertyHandlers : nullptr
```

<a id="sym-181830"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::UpdateTabletContexts

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 718 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::UpdateTabletContexts(IRealTimeStylus * RealTimeStylus,uint32 TabletContextIDsNum,const TABLET_CONTEXT_ID * TabletContextIDs)
```

AST · строки 718–774

```
720 Объявляет — const FWindowContext& WindowContext = GetWindowContextCallback.Execute();
722 Объявляет — bool bSuccess = true;
725 Объявляет — uint32 TabletContextIndex = 0;
726 Цикл с условием — while (TabletContextIndex < TabletContexts.Num())
728   Объявляет — const uint32 ExistingTabletContextID = TabletContexts[TabletContextIndex]->ID;
730   Объявляет — const bool bContainsID = [ExistingTabletContextID, TabletContextIDsNum, TabletContextIDs] { for (uint32 TabletContextIDsIndex = 0; TabletContextIDsIndex < TabletContextIDsNum; ++TabletContextIDsIndex) { if (ExistingTabletContextID == TabletContextIDs[TabletContextIDsIndex]) { return true; } } return false; }();
742   Если (bContainsID)
744     Операция — ++TabletContextIndex
746   Иначе
748     Вызывает TabletContexts.Remove(ExistingTabletContextID)
750     Вызывает LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Removed tablet context data for ID {0}."), {ExistingTabletContextID}))
755 Цикл — for (uint32 TabletContextIDsIndex = 0; TabletContextIDsIndex < TabletContextIDsNum; ++TabletContextIDsIndex)
757   Объявляет — const uint32 TabletContextID = TabletContextIDs[TabletContextIDsIndex];
758   Если (!TabletContexts.Contains(TabletContextID))
760     Объявляет — const TSharedRef<FTabletContext> TabletContextRef = TabletContexts.Add(TabletContextID);
761     Объявляет — FTabletContext& TabletContext = TabletContextRef.Get();
763     Обновляет bSuccess операцией &= с SetupTabletContext(RealTimeStylus, WindowContext, TabletContext)
765     Вызывает LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Added TabletContext for ID {0} [{1}, {2}]."), { TabletContext.ID, TabletContext.Name, TabletContext.PlugAndPlayID }))
771 Вызывает UpdateTabletContextsCallback.Execute(TabletContexts)
773 Возвращает bSuccess ? S_OK : E_FAIL
```

<a id="sym-181831"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::UpdateTabletContexts::__anon29ad16450302

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.cpp, строка 731 · function

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::UpdateTabletContexts::__anon29ad16450302
```

Лямбда AST · строки 731–740

```
730 Захват лямбды — [ExistingTabletContextID, TabletContextIDsNum, TabletContextIDs]
732 Цикл — for (uint32 TabletContextIDsIndex = 0; TabletContextIDsIndex < TabletContextIDsNum; ++TabletContextIDsIndex)
734   Если (ExistingTabletContextID == TabletContextIDs[TabletContextIDsIndex])
736     Возвращает true
739 Возвращает false
```

<a id="sym-181832"></a>

## UE::StylusInput::RealTimeStylus::DECLARE_DELEGATE_RetVal

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 26 · prototype

```
UE::StylusInput::RealTimeStylus::DECLARE_DELEGATE_RetVal(const FWindowContext &,FGetWindowContextCallback)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (const FWindowContext &,FGetWindowContextCallback). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-181833"></a>

## UE::StylusInput::RealTimeStylus::DECLARE_DELEGATE_OneParam

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 27 · prototype

```
UE::StylusInput::RealTimeStylus::DECLARE_DELEGATE_OneParam(FUpdateTabletContextsCallback,const FTabletContextContainer &)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FUpdateTabletContextsCallback,const FTabletContextContainer &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-181834"></a>

## UE::StylusInput::RealTimeStylus::DECLARE_DELEGATE_OneParam

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 28 · prototype

```
UE::StylusInput::RealTimeStylus::DECLARE_DELEGATE_OneParam(FUpdateStylusInfoCallback,STYLUS_ID)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FUpdateStylusInfoCallback,STYLUS_ID). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-181835"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::AddEventHandler

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 33 · prototype

```
bool UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::AddEventHandler(IStylusInputEventHandler * EventHandler)
```

[Разбор связанной реализации](symbols-0182.md#sym-181816)

<a id="sym-181836"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::RemoveEventHandler

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 34 · prototype

```
bool UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::RemoveEventHandler(IStylusInputEventHandler * EventHandler)
```

[Разбор связанной реализации](symbols-0182.md#sym-181817)

<a id="sym-181837"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::NumEventHandlers

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 35 · function

```
int32 UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::NumEventHandlers() const
```

Возвращает результат EventHandlers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает EventHandlers.Num()
```

<a id="sym-181838"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::GetPacketsPerSecond

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 37 · function

```
float UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::GetPacketsPerSecond() const
```

Возвращает результат PacketStats.GetPacketsPerSecond без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает PacketStats.GetPacketsPerSecond()
```

<a id="sym-181839"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::FRealTimeStylusPluginBase

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 40 · prototype

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::FRealTimeStylusPluginBase(IStylusInputInstance * Instance,FGetWindowContextCallback && GetWindowContextCallback,FUpdateTabletContextsCallback && UpdateTabletContextsCallback,FUpdateStylusInfoCallback && UpdateStylusInfoCallback)
```

[Разбор связанной реализации](symbols-0182.md#sym-181818)

<a id="sym-181840"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::~FRealTimeStylusPluginBase

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 42 · prototype

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::~FRealTimeStylusPluginBase()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-181841"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::GetName

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 44 · prototype

```
FString UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::GetName() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-181842"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::DebugEvent

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 46 · prototype

```
void UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::DebugEvent(const FString & Message) const
```

[Разбор связанной реализации](symbols-0182.md#sym-181819)

<a id="sym-181843"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessDataInterest

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 48 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessDataInterest(RealTimeStylusDataInterest * DataInterest)
```

[Разбор связанной реализации](symbols-0182.md#sym-181820)

<a id="sym-181844"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessError

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 49 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessError(RealTimeStylusDataInterest DataInterest,HRESULT ErrorCode)
```

[Разбор связанной реализации](symbols-0182.md#sym-181821)

<a id="sym-181845"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessPackets

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 50 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessPackets(const StylusInfo * StylusInfo,uint32 PacketCount,uint32 PacketBufferLength,EPacketType Type,const int32 * PacketBuffer)
```

[Разбор связанной реализации](symbols-0182.md#sym-181823)

<a id="sym-181846"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessRealTimeStylusEnabled

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 51 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessRealTimeStylusEnabled(IRealTimeStylus * RealTimeStylus,uint32 TabletContextIDsCount,const TABLET_CONTEXT_ID * TabletContextIDs)
```

[Разбор связанной реализации](symbols-0182.md#sym-181824)

<a id="sym-181847"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessRealTimeStylusDisabled

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 52 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessRealTimeStylusDisabled(IRealTimeStylus * RealTimeStylus,uint32 TabletContextIDsCount,const TABLET_CONTEXT_ID * TabletContextIDs)
```

[Разбор связанной реализации](symbols-0182.md#sym-181825)

<a id="sym-181848"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessStylusInRange

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 53 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessStylusInRange(IRealTimeStylus * RealTimeStylus,TABLET_CONTEXT_ID TabletContextID,STYLUS_ID StylusID)
```

[Разбор связанной реализации](symbols-0182.md#sym-181826)

<a id="sym-181849"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessTabletAdded

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 54 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessTabletAdded(IInkTablet * Tablet)
```

[Разбор связанной реализации](symbols-0182.md#sym-181827)

<a id="sym-181850"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessTabletRemoved

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 55 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::ProcessTabletRemoved(LONG TabletIndex)
```

[Разбор связанной реализации](symbols-0182.md#sym-181828)

<a id="sym-181851"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::GetPacketPropertyHandlers

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 58 · prototype

```
const FPacketPropertyHandler * UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::GetPacketPropertyHandlers(uint32 TabletContextID) const
```

[Разбор связанной реализации](symbols-0182.md#sym-181829)

<a id="sym-181852"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::UpdateTabletContexts

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginBase.h, строка 59 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginBase::UpdateTabletContexts(IRealTimeStylus * RealTimeStylus,uint32 TabletContextIDsNum,const TABLET_CONTEXT_ID * TabletContextIDs)
```

[Разбор связанной реализации](symbols-0182.md#sym-181830)

<a id="sym-181853"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::FRealTimeStylusPluginSync

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.cpp, строка 9 · function

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::FRealTimeStylusPluginSync(IStylusInputInstance * Instance,FGetWindowContextCallback && GetWindowContext,FUpdateTabletContextsCallback && UpdateTabletContextsCallback,FUpdateStylusInfoCallback UpdateStylusInfoCallback,IStylusInputEventHandler * EventHandler)
```

AST · строки 9–21

```
14 Инициализирует — : FRealTimeStylusPluginBase(Instance, MoveTemp(GetWindowContext), MoveTemp(UpdateTabletContextsCallback), MoveTemp(UpdateStylusInfoCallback))
16 Если (EventHandler)
19   Вызывает AddEventHandler(EventHandler)
```

<a id="sym-181854"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::~FRealTimeStylusPluginSync

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.cpp, строка 23 · function

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::~FRealTimeStylusPluginSync()
```

AST · строки 23–29

```
25 Если (FreeThreadedMarshaler)
27   Вызывает FreeThreadedMarshaler->Release()
```

<a id="sym-181855"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::CreateFreeThreadMarshaler

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.cpp, строка 31 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::CreateFreeThreadMarshaler()
```

AST · строки 31–37

```
33 Вызывает check(FreeThreadedMarshaler == nullptr)
35 Объявляет — const FRealTimeStylusAPI& RealTimeStylusAPI = FRealTimeStylusAPI::GetInstance();
36 Возвращает RealTimeStylusAPI.CoCreateFreeThreadedMarshaler(this, &FreeThreadedMarshaler)
```

<a id="sym-181856"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::RealTimeStylusEnabled

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.cpp, строка 39 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::RealTimeStylusEnabled(IRealTimeStylus * RealTimeStylus,const ULONG TabletContextIDsCount,const TABLET_CONTEXT_ID * TabletContextIDs)
```

Возвращает результат ProcessRealTimeStylusEnabled с аргументами RealTimeStylus, TabletContextIDsCount, TabletContextIDs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–43

```
42 Возвращает ProcessRealTimeStylusEnabled(RealTimeStylus, TabletContextIDsCount, TabletContextIDs)
```

<a id="sym-181857"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::RealTimeStylusDisabled

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.cpp, строка 45 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::RealTimeStylusDisabled(IRealTimeStylus * RealTimeStylus,const ULONG TabletContextIDsCount,const TABLET_CONTEXT_ID * TabletContextIDs)
```

Возвращает результат ProcessRealTimeStylusDisabled с аргументами RealTimeStylus, TabletContextIDsCount, TabletContextIDs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–49

```
48 Возвращает ProcessRealTimeStylusDisabled(RealTimeStylus, TabletContextIDsCount, TabletContextIDs)
```

<a id="sym-181858"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusDown

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.cpp, строка 51 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusDown(IRealTimeStylus * RealTimeStylus,const StylusInfo * StylusInfo,const ULONG PropertyCount,LONG * PacketBuffer,LONG **)
```

AST · строки 51–55

```
54 Возвращает ProcessPackets(StylusInfo, 1, PropertyCount, EPacketType::StylusDown, reinterpret_cast<int32*>(PacketBuffer))
```

<a id="sym-181859"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusUp

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.cpp, строка 57 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusUp(IRealTimeStylus * RealTimeStylus,const StylusInfo * StylusInfo,const ULONG PropertyCount,LONG * PacketBuffer,LONG **)
```

AST · строки 57–61

```
60 Возвращает ProcessPackets(StylusInfo, 1, PropertyCount, EPacketType::StylusUp, reinterpret_cast<int32*>(PacketBuffer))
```

<a id="sym-181860"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::TabletAdded

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.cpp, строка 63 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::TabletAdded(IRealTimeStylus * RealTimeStylus,IInkTablet * Tablet)
```

Возвращает результат ProcessTabletAdded с аргументами Tablet. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает ProcessTabletAdded(Tablet)
```

<a id="sym-181861"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::TabletRemoved

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.cpp, строка 68 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::TabletRemoved(IRealTimeStylus * RealTimeStylus,const LONG TabletIndex)
```

Возвращает результат ProcessTabletRemoved с аргументами TabletIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает ProcessTabletRemoved(TabletIndex)
```

<a id="sym-181862"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::InAirPackets

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.cpp, строка 73 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::InAirPackets(IRealTimeStylus * RealTimeStylus,const StylusInfo * StylusInfo,const ULONG PacketCount,const ULONG PacketBufferLength,LONG * PacketBuffer,ULONG *,LONG **)
```

AST · строки 73–77

```
76 Возвращает ProcessPackets(StylusInfo, PacketCount, PacketBufferLength, EPacketType::AboveDigitizer, reinterpret_cast<int32*>(PacketBuffer))
```

<a id="sym-181863"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::Packets

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.cpp, строка 79 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::Packets(IRealTimeStylus * RealTimeStylus,const StylusInfo * StylusInfo,const ULONG PacketCount,const ULONG PacketBufferLength,LONG * PacketBuffer,ULONG *,LONG **)
```

AST · строки 79–83

```
82 Возвращает ProcessPackets(StylusInfo, PacketCount, PacketBufferLength, EPacketType::OnDigitizer, reinterpret_cast<int32*>(PacketBuffer))
```

<a id="sym-181864"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusInRange

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.cpp, строка 85 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusInRange(IRealTimeStylus * RealTimeStylus,TABLET_CONTEXT_ID TabletContextID,STYLUS_ID StylusID)
```

Возвращает результат ProcessStylusInRange с аргументами RealTimeStylus, TabletContextID, StylusID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает ProcessStylusInRange(RealTimeStylus, TabletContextID, StylusID)
```

<a id="sym-181865"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusOutOfRange

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.cpp, строка 90 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusOutOfRange(IRealTimeStylus * RealTimeStylus,TABLET_CONTEXT_ID TabletContextID,STYLUS_ID StylusID)
```

AST · строки 90–93

```
92 Возвращает E_NOTIMPL
```

<a id="sym-181866"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusButtonDown

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.cpp, строка 95 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusButtonDown(IRealTimeStylus * RealTimeStylus,STYLUS_ID StylusID,const GUID * GuidStylusButton,POINT * StylusPos)
```

AST · строки 95–98

```
97 Возвращает E_NOTIMPL
```

<a id="sym-181867"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusButtonUp

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.cpp, строка 100 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusButtonUp(IRealTimeStylus * RealTimeStylus,STYLUS_ID StylusID,const GUID * GuidStylusButton,POINT * StylusPos)
```

AST · строки 100–103

```
102 Возвращает E_NOTIMPL
```

<a id="sym-181868"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::CustomStylusDataAdded

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.cpp, строка 105 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::CustomStylusDataAdded(IRealTimeStylus * RealTimeStylus,const GUID * GuidId,ULONG DataCount,const BYTE * Data)
```

AST · строки 105–108

```
107 Возвращает E_NOTIMPL
```

<a id="sym-181869"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::SystemEvent

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.cpp, строка 110 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::SystemEvent(IRealTimeStylus * RealTimeStylus,TABLET_CONTEXT_ID TabletContextID,STYLUS_ID StylusID,SYSTEM_EVENT Event,SYSTEM_EVENT_DATA EventData)
```

AST · строки 110–114

```
113 Возвращает E_NOTIMPL
```

<a id="sym-181870"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::Error

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.cpp, строка 116 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::Error(IRealTimeStylus *,IStylusPlugin * Plugin,const RealTimeStylusDataInterest DataInterest,const HRESULT ErrorCode,LONG_PTR *)
```

Возвращает результат ProcessError с аргументами DataInterest, ErrorCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–120

```
119 Возвращает ProcessError(DataInterest, ErrorCode)
```

<a id="sym-181871"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::UpdateMapping

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.cpp, строка 122 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::UpdateMapping(IRealTimeStylus * RealTimeStylus)
```

AST · строки 122–125

```
124 Возвращает E_NOTIMPL
```

<a id="sym-181872"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::DataInterest

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.cpp, строка 127 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::DataInterest(RealTimeStylusDataInterest * DataInterest)
```

Возвращает результат ProcessDataInterest с аргументами DataInterest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает ProcessDataInterest(DataInterest)
```

<a id="sym-181873"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::FRealTimeStylusPluginSync

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 12 · prototype

```
UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::FRealTimeStylusPluginSync(IStylusInputInstance * Instance,FGetWindowContextCallback && GetWindowContext,FUpdateTabletContextsCallback && UpdateTabletContextsCallback,FUpdateStylusInfoCallback UpdateStylusInfoCallback,IStylusInputEventHandler * EventHandler)
```

[Разбор связанной реализации](symbols-0182.md#sym-181853)

<a id="sym-181874"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::CreateFreeThreadMarshaler

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 17 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::CreateFreeThreadMarshaler()
```

[Разбор связанной реализации](symbols-0182.md#sym-181855)

<a id="sym-181875"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::QueryInterface

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 20 · function

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::QueryInterface(REFIID InterfaceID,void ** InterfaceObject)
```

AST · строки 20–36

```
22 Если (InterfaceID == IID_IStylusSyncPlugin || InterfaceID == IID_IUnknown)
24   Записывает в *InterfaceObject значение this
25   Вызывает AddRef()
26   Возвращает S_OK
29 Если (InterfaceID == IID_IMarshal && FreeThreadedMarshaler)
31   Возвращает FreeThreadedMarshaler->QueryInterface(InterfaceID, InterfaceObject)
34 Записывает в *InterfaceObject значение nullptr
35 Возвращает E_NOINTERFACE
```

<a id="sym-181876"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::AddRef

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 38 · function

```
ULONG UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::AddRef()
```

AST · строки 38–41

```
40 Возвращает ++RefCount
```

<a id="sym-181877"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::Release

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 43 · function

```
ULONG UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::Release()
```

AST · строки 43–50

```
45 Объявляет — const int32 NewRefCount = --RefCount;
46 Если (NewRefCount == 0)
47   Операция — delete this
49 Возвращает NewRefCount
```

<a id="sym-181878"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::RealTimeStylusEnabled

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 53 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::RealTimeStylusEnabled(IRealTimeStylus * RealTimeStylus,ULONG TabletContextIDsCount,const TABLET_CONTEXT_ID * TabletContextIDs)
```

[Разбор связанной реализации](symbols-0182.md#sym-181856)

Комментарий исходника

```
IStylusPlugin
```

<a id="sym-181879"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::RealTimeStylusDisabled

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 54 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::RealTimeStylusDisabled(IRealTimeStylus * RealTimeStylus,ULONG TabletContextIDsCount,const TABLET_CONTEXT_ID * TabletContextIDs)
```

[Разбор связанной реализации](symbols-0182.md#sym-181857)

<a id="sym-181880"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusDown

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 55 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusDown(IRealTimeStylus * RealTimeStylus,const StylusInfo * StylusInfo,ULONG PropertyCount,LONG * PacketBuffer,LONG ** InOutPkt)
```

[Разбор связанной реализации](symbols-0182.md#sym-181858)

<a id="sym-181881"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusUp

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 56 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusUp(IRealTimeStylus * RealTimeStylus,const StylusInfo * StylusInfo,ULONG PropertyCount,LONG * PacketBuffer,LONG ** InOutPkt)
```

[Разбор связанной реализации](symbols-0182.md#sym-181859)

<a id="sym-181882"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::TabletAdded

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 57 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::TabletAdded(IRealTimeStylus * RealTimeStylus,IInkTablet * Tablet)
```

[Разбор связанной реализации](symbols-0182.md#sym-181860)

<a id="sym-181883"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::TabletRemoved

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 58 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::TabletRemoved(IRealTimeStylus * RealTimeStylus,LONG TabletIndex)
```

[Разбор связанной реализации](symbols-0182.md#sym-181861)

<a id="sym-181884"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::InAirPackets

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 59 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::InAirPackets(IRealTimeStylus * RealTimeStylus,const StylusInfo * StylusInfo,ULONG PacketCount,ULONG PacketBufferLength,LONG * PacketBuffer,ULONG * InOutPacketCount,LONG ** InOutPacketBuffer)
```

[Разбор связанной реализации](symbols-0182.md#sym-181862)

<a id="sym-181885"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::Packets

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 60 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::Packets(IRealTimeStylus * RealTimeStylus,const StylusInfo * StylusInfo,ULONG PacketCount,ULONG PacketBufferLength,LONG * PacketBuffer,ULONG * InOutPacketCount,LONG ** InOutPacketBuffer)
```

[Разбор связанной реализации](symbols-0182.md#sym-181863)

<a id="sym-181886"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusInRange

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 61 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusInRange(IRealTimeStylus * RealTimeStylus,TABLET_CONTEXT_ID TabletContextID,STYLUS_ID StylusID)
```

[Разбор связанной реализации](symbols-0182.md#sym-181864)

<a id="sym-181887"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusOutOfRange

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 62 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusOutOfRange(IRealTimeStylus * RealTimeStylus,TABLET_CONTEXT_ID TabletContextID,STYLUS_ID StylusID)
```

[Разбор связанной реализации](symbols-0182.md#sym-181865)

<a id="sym-181888"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusButtonDown

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 63 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusButtonDown(IRealTimeStylus * RealTimeStylus,STYLUS_ID StylusID,const GUID * GuidStylusButton,POINT * StylusPos)
```

[Разбор связанной реализации](symbols-0182.md#sym-181866)

<a id="sym-181889"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusButtonUp

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 64 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::StylusButtonUp(IRealTimeStylus * RealTimeStylus,STYLUS_ID StylusID,const GUID * GuidStylusButton,POINT * StylusPos)
```

[Разбор связанной реализации](symbols-0182.md#sym-181867)

<a id="sym-181890"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::CustomStylusDataAdded

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 65 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::CustomStylusDataAdded(IRealTimeStylus * RealTimeStylus,const GUID * GuidId,ULONG DataCount,const BYTE * Data)
```

[Разбор связанной реализации](symbols-0182.md#sym-181868)

<a id="sym-181891"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::SystemEvent

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 66 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::SystemEvent(IRealTimeStylus * RealTimeStylus,TABLET_CONTEXT_ID TabletContextID,STYLUS_ID StylusID,SYSTEM_EVENT Event,SYSTEM_EVENT_DATA EventData)
```

[Разбор связанной реализации](symbols-0182.md#sym-181869)

<a id="sym-181892"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::Error

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 67 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::Error(IRealTimeStylus * RealTimeStylus,IStylusPlugin * Plugin,RealTimeStylusDataInterest DataInterest,HRESULT ErrorCode,LONG_PTR * InternalKey)
```

[Разбор связанной реализации](symbols-0182.md#sym-181870)

<a id="sym-181893"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::UpdateMapping

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 68 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::UpdateMapping(IRealTimeStylus * RealTimeStylus)
```

[Разбор связанной реализации](symbols-0182.md#sym-181871)

<a id="sym-181894"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::DataInterest

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 69 · prototype

```
HRESULT UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::DataInterest(RealTimeStylusDataInterest * DataInterest)
```

[Разбор связанной реализации](symbols-0182.md#sym-181872)

<a id="sym-181895"></a>

## UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::GetName

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusPluginSync.h, строка 73 · function

```
FString UE::StylusInput::RealTimeStylus::FRealTimeStylusPluginSync::GetName() const
```

AST · строки 73–73

```
73 Возвращает "Asynchronous"
```

<a id="sym-181896"></a>

## UE::StylusInput::RealTimeStylus::FPacketStats::NewPacket

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusStats.h, строка 12 · function

```
void UE::StylusInput::RealTimeStylus::FPacketStats::NewPacket()
```

AST · строки 12–25

```
14 Объявляет — const uint64 Timestamp = FPlatformTime::Cycles64();
16 Если (LatestTimestamp - EarliestTimestamp >= CyclesPerSecond)
18   Записывает в PacketsPerSecond значение EarliestTimestamp != LatestTimestamp ? NumPackets / ((LatestTimestamp - EarliestTimestamp) / CyclesPerSecond) : 0.0f
19   Записывает в EarliestTimestamp значение Timestamp
20   Записывает в NumPackets значение -1
23 Записывает в LatestTimestamp значение Timestamp
24 Операция — ++NumPackets
```

<a id="sym-181897"></a>

## UE::StylusInput::RealTimeStylus::FPacketStats::GetPacketsPerSecond

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusStats.h, строка 27 · function

```
float UE::StylusInput::RealTimeStylus::FPacketStats::GetPacketsPerSecond() const
```

AST · строки 27–31

```
29 Объявляет — const uint64 Timestamp = FPlatformTime::Cycles64();
30 Возвращает Timestamp - LatestTimestamp <= CyclesPerSecond ? PacketsPerSecond : 0.0f
```

<a id="sym-181898"></a>

## UE::StylusInput::RealTimeStylus::std::size

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusTabletContext.cpp, строка 33 · prototype

```
static_assert (==static_cast<uint32> (EPacketPropertyType::Num_Enumerators)) UE::StylusInput::RealTimeStylus::std::size(PacketPropertyConstants)
```

Реализация для этой записи пока не установлена.

<a id="sym-181899"></a>

## UE::StylusInput::RealTimeStylus::FTabletContext::FTabletContext

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusTabletContext.h, строка 99 · function

```
UE::StylusInput::RealTimeStylus::FTabletContext::FTabletContext(const uint32 ID)
```

AST · строки 99–101

```
100 Инициализирует — : ID(ID)
101 Пустое тело функции.
```

<a id="sym-181900"></a>

## UE::StylusInput::RealTimeStylus::FTabletContext::GetID

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusTabletContext.h, строка 103 · function

```
uint32 UE::StylusInput::RealTimeStylus::FTabletContext::GetID() const
```

AST · строки 103–103

```
103 Возвращает ID
```

<a id="sym-181901"></a>

## UE::StylusInput::RealTimeStylus::FTabletContext::GetName

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusTabletContext.h, строка 105 · function

```
FString UE::StylusInput::RealTimeStylus::FTabletContext::GetName() const
```

AST · строки 105–112

```
107 Если (!Name.IsEmpty() && !PlugAndPlayID.IsEmpty())
109   Возвращает FString::Format(TEXT("{0} ({1})"), {Name, PlugAndPlayID})
111 Возвращает !Name.IsEmpty() ? Name : PlugAndPlayID
```

<a id="sym-181902"></a>

## UE::StylusInput::RealTimeStylus::FTabletContext::GetInputRectangle

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusTabletContext.h, строка 114 · function

```
FIntRect UE::StylusInput::RealTimeStylus::FTabletContext::GetInputRectangle() const
```

AST · строки 114–114

```
114 Возвращает InputRectangle
```

<a id="sym-181903"></a>

## UE::StylusInput::RealTimeStylus::FTabletContext::GetHardwareCapabilities

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusTabletContext.h, строка 115 · function

```
ETabletHardwareCapabilities UE::StylusInput::RealTimeStylus::FTabletContext::GetHardwareCapabilities() const
```

AST · строки 115–115

```
115 Возвращает HardwareCapabilities
```

<a id="sym-181904"></a>

## UE::StylusInput::RealTimeStylus::FTabletContext::GetSupportedProperties

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusTabletContext.h, строка 116 · function

```
ETabletSupportedProperties UE::StylusInput::RealTimeStylus::FTabletContext::GetSupportedProperties() const
```

AST · строки 116–116

```
116 Возвращает SupportedProperties
```

<a id="sym-181905"></a>

## UE::StylusInput::RealTimeStylus::FStylusButton::GetID

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusTabletContext.h, строка 134 · function

```
FString UE::StylusInput::RealTimeStylus::FStylusButton::GetID() const
```

AST · строки 134–134

```
134 Возвращает ID
```

<a id="sym-181906"></a>

## UE::StylusInput::RealTimeStylus::FStylusButton::GetName

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusTabletContext.h, строка 135 · function

```
FString UE::StylusInput::RealTimeStylus::FStylusButton::GetName() const
```

AST · строки 135–135

```
135 Возвращает Name
```

<a id="sym-181907"></a>

## UE::StylusInput::RealTimeStylus::FStylusInfo::FStylusInfo

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusTabletContext.h, строка 144 · function

```
UE::StylusInput::RealTimeStylus::FStylusInfo::FStylusInfo(const uint32 ID)
```

AST · строки 144–146

```
145 Инициализирует — : ID(ID)
146 Пустое тело функции.
```

<a id="sym-181908"></a>

## UE::StylusInput::RealTimeStylus::FStylusInfo::GetID

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusTabletContext.h, строка 148 · function

```
uint32 UE::StylusInput::RealTimeStylus::FStylusInfo::GetID() const
```

AST · строки 148–148

```
148 Возвращает ID
```

<a id="sym-181909"></a>

## UE::StylusInput::RealTimeStylus::FStylusInfo::GetName

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusTabletContext.h, строка 149 · function

```
FString UE::StylusInput::RealTimeStylus::FStylusInfo::GetName() const
```

AST · строки 149–149

```
149 Возвращает Name
```

<a id="sym-181910"></a>

## UE::StylusInput::RealTimeStylus::FStylusInfo::GetNumButtons

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusTabletContext.h, строка 150 · function

```
uint32 UE::StylusInput::RealTimeStylus::FStylusInfo::GetNumButtons() const
```

Возвращает результат Buttons.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает Buttons.Num()
```

<a id="sym-181911"></a>

## UE::StylusInput::RealTimeStylus::FStylusInfo::GetButton

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusTabletContext.h, строка 152 · function

```
const IStylusInputStylusButton * UE::StylusInput::RealTimeStylus::FStylusInfo::GetButton(int32 Index) const
```

AST · строки 152–155

```
154 Возвращает 0 <= Index && Index < Buttons.Num() ? reinterpret_cast<const IStylusInputStylusButton*>(&Buttons[Index]) : nullptr
```

<a id="sym-181912"></a>

## UE::StylusInput::RealTimeStylus::GetCOMErrorMessage

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusUtils.cpp, строка 15 · function

```
FString UE::StylusInput::RealTimeStylus::GetCOMErrorMessage(const HRESULT Result)
```

AST · строки 15–20

```
17 Объявляет — const _com_error COMError(Result);
18 Объявляет — const LPCTSTR ErrorMessage = COMError.ErrorMessage();
19 Возвращает ErrorMessage
```

<a id="sym-181913"></a>

## UE::StylusInput::RealTimeStylus::LogCOMError

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusUtils.cpp, строка 22 · function

```
void UE::StylusInput::RealTimeStylus::LogCOMError(const FString & Preamble,const HRESULT Result)
```

AST · строки 22–25

```
24 Вызывает LogError(Preamble, FString::Format(TEXT("COM Interface Error: {0}"), {GetCOMErrorMessage(Result)}))
```

<a id="sym-181914"></a>

## UE::StylusInput::RealTimeStylus::LogCOMError

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusUtils.h, строка 9 · prototype

```
void UE::StylusInput::RealTimeStylus::LogCOMError(const FString & Preamble,HRESULT Result)
```

[Разбор связанной реализации](symbols-0182.md#sym-181913)

<a id="sym-181915"></a>

## UE::StylusInput::RealTimeStylus::Succeeded

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusUtils.h, строка 11 · function

```
bool UE::StylusInput::RealTimeStylus::Succeeded(const HRESULT Result,const FString & LogPreamble)
```

AST · строки 11–19

```
13 Если (Result >= 0)
15   Возвращает true
17 Вызывает LogCOMError(LogPreamble, Result)
18 Возвращает false
```

<a id="sym-181916"></a>

## UE::StylusInput::RealTimeStylus::Failed

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/RealTimeStylusUtils.h, строка 21 · function

```
bool UE::StylusInput::RealTimeStylus::Failed(const HRESULT Result,const FString & LogPreamble)
```

AST · строки 21–29

```
23 Если (Result >= 0)
25   Возвращает false
27 Вызывает LogCOMError(LogPreamble, Result)
28 Возвращает true
```

<a id="sym-181917"></a>

## UE::StylusInput::RealTimeStylus::FStylusInputRealTimeStylusModule::StartupModule

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/StylusInputRealTimeStylusModule.cpp, строка 12 · prototype

```
void UE::StylusInput::RealTimeStylus::FStylusInputRealTimeStylusModule::StartupModule()
```

[Разбор связанной реализации](symbols-0182.md#sym-181919)

<a id="sym-181918"></a>

## UE::StylusInput::RealTimeStylus::FStylusInputRealTimeStylusModule::ShutdownModule

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/StylusInputRealTimeStylusModule.cpp, строка 13 · prototype

```
void UE::StylusInput::RealTimeStylus::FStylusInputRealTimeStylusModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0182.md#sym-181920)

<a id="sym-181919"></a>

## UE::StylusInput::RealTimeStylus::FStylusInputRealTimeStylusModule::StartupModule

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/StylusInputRealTimeStylusModule.cpp, строка 19 · function

```
void UE::StylusInput::RealTimeStylus::FStylusInputRealTimeStylusModule::StartupModule()
```

AST · строки 19–26

```
21 Записывает в RegisteredInterface значение FRealTimeStylusInterface::Create()
22 Если (RegisteredInterface)
24   Вызывает RegisterInterface(RegisteredInterface.Get())
```

<a id="sym-181920"></a>

## UE::StylusInput::RealTimeStylus::FStylusInputRealTimeStylusModule::ShutdownModule

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/StylusInputRealTimeStylusModule.cpp, строка 28 · function

```
void UE::StylusInput::RealTimeStylus::FStylusInputRealTimeStylusModule::ShutdownModule()
```

AST · строки 28–36

```
30 Если (RegisteredInterface)
32   Вызывает UnregisterInterface(RegisteredInterface.Get())
34   Вызывает RegisteredInterface.Reset()
```

<a id="sym-181921"></a>

## IMPLEMENT_MODULE

Plugins/Editor/StylusInput/Source/StylusInputRealTimeStylus/Private/StylusInputRealTimeStylusModule.cpp, строка 39 · prototype

```
IMPLEMENT_MODULE(UE::StylusInput::RealTimeStylus::FStylusInputRealTimeStylusModule,StylusInputRealTimeStylus)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-181922"></a>

## UE::StylusInput::Wintab::FStylusInputWintabModule::StartupModule

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/StylusInputWintabModule.cpp, строка 15 · prototype

```
void UE::StylusInput::Wintab::FStylusInputWintabModule::StartupModule()
```

[Разбор связанной реализации](symbols-0182.md#sym-181924)

<a id="sym-181923"></a>

## UE::StylusInput::Wintab::FStylusInputWintabModule::ShutdownModule

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/StylusInputWintabModule.cpp, строка 16 · prototype

```
void UE::StylusInput::Wintab::FStylusInputWintabModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0182.md#sym-181925)

<a id="sym-181924"></a>

## UE::StylusInput::Wintab::FStylusInputWintabModule::StartupModule

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/StylusInputWintabModule.cpp, строка 22 · function

```
void UE::StylusInput::Wintab::FStylusInputWintabModule::StartupModule()
```

AST · строки 22–46

```
24 Если (FNullPlatformApplicationMisc::IsUsingNullApplication())
26   Вызывает UE_LOGF(Private::LogStylusInput, Log, "Null Application (headless) detected; Wintab interface will not be initialized.")
27   Завершает вызов без значения
30 Если (FWintabAPI::DriverIsAvailable())
32   Записывает в RegisteredInterface значение FWintabInterface::Create()
33   Если (RegisteredInterface)
35     Вызывает RegisterInterface(RegisteredInterface.Get())
37   Иначе
39     Вызывает UE_LOGF(Private::LogStylusInput, Warning, "Wintab interface initialization failed.")
42 Иначе
44   Вызывает UE_LOGF(Private::LogStylusInput, Log, "Wintab driver is not available; Wintab interface will not be initialized.")
```

<a id="sym-181925"></a>

## UE::StylusInput::Wintab::FStylusInputWintabModule::ShutdownModule

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/StylusInputWintabModule.cpp, строка 48 · function

```
void UE::StylusInput::Wintab::FStylusInputWintabModule::ShutdownModule()
```

AST · строки 48–56

```
50 Если (RegisteredInterface)
52   Вызывает UnregisterInterface(RegisteredInterface.Get())
54   Вызывает RegisteredInterface.Reset()
```

<a id="sym-181926"></a>

## IMPLEMENT_MODULE

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/StylusInputWintabModule.cpp, строка 59 · prototype

```
IMPLEMENT_MODULE(UE::StylusInput::Wintab::FStylusInputWintabModule,StylusInputWintab)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-181927"></a>

## UE::StylusInput::Wintab::FWintabAPI::FWintabAPI

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.cpp, строка 14 · function

```
UE::StylusInput::Wintab::FWintabAPI::FWintabAPI()
```

AST · строки 14–67

```
16 Объявляет — auto GetDllHandle = [&DllHandles = DllHandles](const TCHAR* DllName) -> void* { void* DllHandle = FWindowsPlatformProcess::GetDllHandle(DllName); if (DllHandle) { DllHandles.Add(DllHandle); LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Retrieved DLL handle for {0}."), {DllName})); } else { LogError(LOG_PREAMBLE, FString::Format(TEXT("Could not get DLL handle for {0}."), {DllName})); } return DllHandle; };
30 Объявляет — auto GetDllExport = []<typename FFuncType>(const TCHAR* DllName, void* DllHandle, const TCHAR* ExportName, FFuncType& ExportHandle) { void* FuncPtr = FWindowsPlatformProcess::GetDllExport(DllHandle, ExportName); if (FuncPtr) { LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Retrieved DLL export '{0}' from {1}."), {ExportName, DllName})); } else { LogError(LOG_PREAMBLE, FString::Format(TEXT("Could not get DLL export '{0}' in {1}."), {ExportName, DllName})); } ExportHandle = static_cast<FFuncType>(FuncPtr); };
44 Объявляет — const TCHAR* User32DllName = TEXT("User32.dll");
45 Если (void* User32DllHandle = GetDllHandle(User32DllName))
47   Вызывает GetDllExport(User32DllName, User32DllHandle, TEXT("GetWindowRect"), GetWindowRect)
48   Вызывает GetDllExport(User32DllName, User32DllHandle, TEXT("GetSystemMetrics"), GetSystemMetrics)
51 Объявляет — const TCHAR* Wintab32DllName = TEXT("Wintab32.dll");
52 Если (void* Wintab32DllHandle = GetDllHandle(Wintab32DllName))
54   Вызывает GetDllExport(Wintab32DllName, Wintab32DllHandle, TEXT("WTInfoW"), WtInfo)
55   Вызывает GetDllExport(Wintab32DllName, Wintab32DllHandle, TEXT("WTOpenW"), WtOpen)
56   Вызывает GetDllExport(Wintab32DllName, Wintab32DllHandle, TEXT("WTClose"), WtClose)
57   Вызывает GetDllExport(Wintab32DllName, Wintab32DllHandle, TEXT("WTOverlap"), WtOverlap)
58   Вызывает GetDllExport(Wintab32DllName, Wintab32DllHandle, TEXT("WTPacket"), WtPacket)
61 Вызывает LogValidityDiagnostics()
63 Если (IsValid())
65   Вызывает QueryInterfaceInfo()
```

<a id="sym-181928"></a>

## UE::StylusInput::Wintab::FWintabAPI::FWintabAPI::__anon4274cc910102

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.cpp, строка 16 · function

```
void * UE::StylusInput::Wintab::FWintabAPI::FWintabAPI::__anon4274cc910102(const TCHAR* DllName)
```

Лямбда AST · строки 16–28

```
16 Захват лямбды — [&DllHandles = DllHandles]
17 Объявляет — void* DllHandle = FWindowsPlatformProcess::GetDllHandle(DllName);
18 Если (DllHandle)
20   Вызывает DllHandles.Add(DllHandle)
21   Вызывает LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Retrieved DLL handle for {0}."), {DllName}))
23 Иначе
25   Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Could not get DLL handle for {0}."), {DllName}))
27 Возвращает DllHandle
```

<a id="sym-181929"></a>

## UE::StylusInput::Wintab::FWintabAPI::~FWintabAPI

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.cpp, строка 69 · function

```
UE::StylusInput::Wintab::FWintabAPI::~FWintabAPI()
```

AST · строки 69–75

```
71 Перебор — for (void* DllHandle : DllHandles)
73   Вызывает FWindowsPlatformProcess::FreeDllHandle(DllHandle)
```

<a id="sym-181930"></a>

## UE::StylusInput::Wintab::FWintabAPI::QueryInterfaceInfo

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.cpp, строка 77 · function

```
void UE::StylusInput::Wintab::FWintabAPI::QueryInterfaceInfo()
```

AST · строки 77–214

```
80 Объявляет — FWintabInfoOutputBuffer OutputBuffer;
81 Объявляет — TCHAR* const OutputBufferPtr = OutputBuffer.Allocate(WTI_INTERFACE, IFC_WINTABID);
82 Объявляет — const UINT BytesWritten = WtInfo(WTI_INTERFACE, IFC_WINTABID, OutputBufferPtr);
83 Если (0 < BytesWritten && BytesWritten <= OutputBuffer.SizeInBytes())
85   Записывает в InterfaceInfo.ID значение OutputBufferPtr
87   Вызывает Log(LOG_PREAMBLE, FString::Format(TEXT("Interface ID: {0}"), {InterfaceInfo.ID}))
89 Иначе
89   Если (BytesWritten > OutputBuffer.SizeInBytes())
91     Вызывает LogError(LOG_PREAMBLE, FString::Format( TEXT("Failed to query tablet hardware identification string (IFC_WINTABID, return value {0})."), {BytesWritten}))
98 Объявляет — WORD SpecVersion;
99 Объявляет — const UINT BytesWritten = WtInfo(WTI_INTERFACE, IFC_SPECVERSION, &SpecVersion);
100 Если (BytesWritten == sizeof(SpecVersion))
102   Записывает в InterfaceInfo.SpecificationVersion значение {static_cast<uint16>(SpecVersion >> 8), static_cast<uint16>(SpecVersion & 0xFF)}
104   Вызывает Log(LOG_PREAMBLE, FString::Format( TEXT("Specification Version: {0}.{1}"), {InterfaceInfo.SpecificationVersion.Major, InterfaceInfo.SpecificationVersion.Minor}))
108 Иначе
108   Если (BytesWritten != 0)
110     Вызывает LogError(LOG_PREAMBLE, FString::Format( TEXT("Failed to query Specification Version (IFC_SPECVERSION, return value {0})."), {BytesWritten}))
117 Объявляет — WORD ImplVersion;
118 Объявляет — const UINT BytesWritten = WtInfo(WTI_INTERFACE, IFC_IMPLVERSION, &ImplVersion);
119 Если (BytesWritten == sizeof(ImplVersion))
121   Записывает в InterfaceInfo.ImplementationVersion значение {static_cast<uint16>(ImplVersion >> 8), static_cast<uint16>(ImplVersion & 0xFF)}
123   Вызывает Log(LOG_PREAMBLE, FString::Format( TEXT("Implementation Version: {0}.{1}"), {InterfaceInfo.ImplementationVersion.Major, InterfaceInfo.ImplementationVersion.Minor}))
127 Иначе
127   Если (BytesWritten != 0)
129     Вызывает LogError(LOG_PREAMBLE, FString::Format( TEXT("Failed to query Implementation Version (IFC_IMPLVERSION, return value {0})."), {BytesWritten}))
136 Объявляет — UINT MaxNumCursorTypes;
137 Объявляет — const UINT BytesWritten = WtInfo(WTI_INTERFACE, IFC_NCURSORS, &MaxNumCursorTypes);
138 Если (BytesWritten == sizeof(MaxNumCursorTypes))
140   Записывает в InterfaceInfo.MaximumNumberOfCursorTypes значение MaxNumCursorTypes
142   Вызывает Log(LOG_PREAMBLE, FString::Format(TEXT("Maximum Number of Cursor Types: {0}"), {MaxNumCursorTypes}))
144 Иначе
144   Если (BytesWritten != 0)
146     Вызывает LogError(LOG_PREAMBLE, FString::Format( TEXT("Failed to query Maximum Number of Cursor Types (IFC_NCURSORS, return value {0})."), {BytesWritten}))
153 Объявляет — UINT NumContexts;
154 Объявляет — const UINT BytesWritten = WtInfo(WTI_INTERFACE, IFC_NCONTEXTS, &NumContexts);
155 Если (BytesWritten == sizeof(NumContexts))
157   Записывает в InterfaceInfo.MaximumNumberOfContexts значение NumContexts
159   Вызывает Log(LOG_PREAMBLE, FString::Format(TEXT("Maximum Number of Contexts: {0}"), {InterfaceInfo.MaximumNumberOfContexts}))
161 Иначе
161   Если (BytesWritten != 0)
163     Вызывает LogError(LOG_PREAMBLE, FString::Format( TEXT("Failed to query maximum number of supported contexts (IFC_NCONTEXTS, return value {0})."), {BytesWritten}))
170 Объявляет — UINT ContextOptions;
171 Объявляет — const UINT BytesWritten = WtInfo(WTI_INTERFACE, IFC_CTXOPTIONS, &ContextOptions);
172 Если (BytesWritten == sizeof(ContextOptions))
174   Записывает в InterfaceInfo.bSupportsPacketMessages значение ContextOptions & CXO_MESSAGES
175   Записывает в InterfaceInfo.bSupportsCursorChangeMessages значение ContextOptions & CXO_CSRMESSAGES
177   Вызывает Log(LOG_PREAMBLE, FString::Format( TEXT("Supports System Cursor Contexts: {0}"), {ContextOptions & CXO_SYSTEM ? TEXT("Yes") : TEXT("No")}))
179   Вызывает Log(LOG_PREAMBLE, FString::Format( TEXT("Supports Pen Windows Contexts: {0}"), {ContextOptions & CXO_PEN ? TEXT("Yes") : TEXT("No")}))
181   Вызывает Log(LOG_PREAMBLE, FString::Format( TEXT("Supports WT_PACKET Messages: {0}"), {ContextOptions & CXO_MESSAGES ? TEXT("Yes") : TEXT("No")}))
183   Вызывает Log(LOG_PREAMBLE, FString::Format( TEXT("Supports WT_CSRCHANGE  Messages: {0}"), {ContextOptions & CXO_CSRMESSAGES ? TEXT("Yes") : TEXT("No")}))
185   Вызывает Log(LOG_PREAMBLE, FString::Format( TEXT("Supports Margins: {0}"), {ContextOptions & CXO_MARGIN ? TEXT("Yes") : TEXT("No")}))
187   Вызывает Log(LOG_PREAMBLE, FString::Format( TEXT("Supports Inside Margins: {0}"), {ContextOptions & CXO_MGNINSIDE ? TEXT("Yes") : TEXT("No")}))
190 Иначе
190   Если (BytesWritten != 0)
192     Вызывает LogError(LOG_PREAMBLE, FString::Format( TEXT("Failed to query supported context options (IFC_CTXOPTIONS, return value {0})."), {BytesWritten}))
199 Объявляет — UINT NumDevices;
200 Объявляет — const UINT BytesWritten = WtInfo(WTI_INTERFACE, IFC_NDEVICES, &NumDevices);
201 Если (BytesWritten == sizeof(NumDevices))
203   Записывает в InterfaceInfo.NumberOfDevices значение NumDevices
205   Вызывает Log(LOG_PREAMBLE, FString::Format(TEXT("Number of Devices: {0}"), {InterfaceInfo.NumberOfDevices}))
207 Иначе
207   Если (BytesWritten != 0)
209     Вызывает LogError(LOG_PREAMBLE, FString::Format( TEXT("Failed to query Number of Devices (IFC_NDEVICES, return value {0})."), {BytesWritten}))
```

<a id="sym-181931"></a>

## UE::StylusInput::Wintab::FWintabAPI::DriverIsAvailable

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.cpp, строка 216 · function

```
bool UE::StylusInput::Wintab::FWintabAPI::DriverIsAvailable()
```

AST · строки 216–231

```
218 Объявляет — bool bIsAvailable = false;
220 Если (void* Wintab32DllHandle = FWindowsPlatformProcess::GetDllHandle(TEXT("Wintab32.dll")))
222   Если (FWindowsPlatformProcess::GetDllExport(Wintab32DllHandle, TEXT("WTInfoW")))
224     Записывает в bIsAvailable значение true
227   Вызывает FWindowsPlatformProcess::FreeDllHandle(Wintab32DllHandle)
230 Возвращает bIsAvailable
```

<a id="sym-181932"></a>

## UE::StylusInput::Wintab::FWintabAPI::GetName

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.cpp, строка 233 · function

```
FName UE::StylusInput::Wintab::FWintabAPI::GetName()
```

AST · строки 233–237

```
235 Объявляет — static FName Name("Wintab");
236 Возвращает Name
```

<a id="sym-181933"></a>

## UE::StylusInput::Wintab::FWintabAPI::GetInstance

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.cpp, строка 239 · function

```
const FWintabAPI & UE::StylusInput::Wintab::FWintabAPI::GetInstance()
```

Границы Ctags · строки 239–243

```
241 Объявляет — static FWintabAPI WintabAPI;
242 Возвращает WintabAPI
```

<a id="sym-181934"></a>

## UE::StylusInput::Wintab::FWintabAPI::IsValid

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.cpp, строка 245 · function

```
bool UE::StylusInput::Wintab::FWintabAPI::IsValid() const
```

AST · строки 245–259

```
247 Объявляет — bool bSuccess = true;
249 Обновляет bSuccess операцией &= с GetWindowRect != nullptr
250 Обновляет bSuccess операцией &= с GetSystemMetrics != nullptr
251 Обновляет bSuccess операцией &= с WtInfo != nullptr
252 Обновляет bSuccess операцией &= с WtOpen != nullptr
253 Обновляет bSuccess операцией &= с WtClose != nullptr
254 Обновляет bSuccess операцией &= с WtPacket != nullptr
258 Возвращает bSuccess
```

<a id="sym-181935"></a>

## UE::StylusInput::Wintab::FWintabAPI::LogValidityDiagnostics

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.cpp, строка 261 · function

```
void UE::StylusInput::Wintab::FWintabAPI::LogValidityDiagnostics() const
```

AST · строки 261–296

```
263 Если (!WtOverlap)
265   Вызывает LogWarning(LOG_PREAMBLE, "WTOverlap export is not available; multi-window stylus context promotion is disabled. " "Only the most recently opened tablet context will receive packets across windows.")
270 Если (!IsValid())
272   Объявляет — FString MissingExports;
273   Объявляет — auto Append = [&MissingExports](const TCHAR* Name, const void* Ptr) { if (!Ptr) { if (!MissingExports.IsEmpty()) { MissingExports += TEXT(", "); } MissingExports += Name; } };
285   Вызывает Append(TEXT("GetWindowRect"), reinterpret_cast<const void*>(GetWindowRect))
286   Вызывает Append(TEXT("GetSystemMetrics"), reinterpret_cast<const void*>(GetSystemMetrics))
287   Вызывает Append(TEXT("WTInfoW"), reinterpret_cast<const void*>(WtInfo))
288   Вызывает Append(TEXT("WTOpenW"), reinterpret_cast<const void*>(WtOpen))
289   Вызывает Append(TEXT("WTClose"), reinterpret_cast<const void*>(WtClose))
290   Вызывает Append(TEXT("WTPacket"), reinterpret_cast<const void*>(WtPacket))
292   Вызывает LogError(LOG_PREAMBLE, FString::Format( TEXT("Wintab API initialization is incomplete; missing required DLL exports: {0}. Stylus input via Wintab will not be available."), {MissingExports}))
```

<a id="sym-181936"></a>

## UE::StylusInput::Wintab::FWintabAPI::LogValidityDiagnostics::__anon4274cc910202

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.cpp, строка 274 · function

```
UE::StylusInput::Wintab::FWintabAPI::LogValidityDiagnostics::__anon4274cc910202(const TCHAR* Name, const void* Ptr)
```

Лямбда AST · строки 274–283

```
273 Захват лямбды — [&MissingExports]
275 Если (!Ptr)
277   Если (!MissingExports.IsEmpty())
279     Обновляет MissingExports операцией += с TEXT(", ")
281   Обновляет MissingExports операцией += с Name
```

<a id="sym-181937"></a>

## UE::StylusInput::Wintab::FWintabAPI::UpdateNumberOfDevices

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.cpp, строка 298 · function

```
void UE::StylusInput::Wintab::FWintabAPI::UpdateNumberOfDevices() const
```

AST · строки 298–310

```
300 Объявляет — UINT NumDevices;
301 Если (WtInfo(WTI_INTERFACE, IFC_NDEVICES, &NumDevices) == sizeof(NumDevices))
303   Если (NumDevices != InterfaceInfo.NumberOfDevices)
305     Записывает в InterfaceInfo.NumberOfDevices значение NumDevices
307     Вызывает Log(LOG_PREAMBLE, FString::Format(TEXT("Wintab Number of Devices: {0}"), {InterfaceInfo.NumberOfDevices}))
```

<a id="sym-181938"></a>

## UE::StylusInput::Wintab::FWintabAPI::DriverIsAvailable

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.h, строка 49 · prototype

```
bool UE::StylusInput::Wintab::FWintabAPI::DriverIsAvailable()
```

[Разбор связанной реализации](symbols-0182.md#sym-181931)

<a id="sym-181939"></a>

## UE::StylusInput::Wintab::FWintabAPI::GetName

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.h, строка 51 · prototype

```
FName UE::StylusInput::Wintab::FWintabAPI::GetName()
```

[Разбор связанной реализации](symbols-0182.md#sym-181932)

<a id="sym-181940"></a>

## UE::StylusInput::Wintab::FWintabAPI::GetInstance

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.h, строка 52 · prototype

```
const FWintabAPI & UE::StylusInput::Wintab::FWintabAPI::GetInstance()
```

[Разбор связанной реализации](symbols-0182.md#sym-181933)

<a id="sym-181941"></a>

## UE::StylusInput::Wintab::FWintabAPI::IsValid

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.h, строка 54 · prototype

```
bool UE::StylusInput::Wintab::FWintabAPI::IsValid() const
```

[Разбор связанной реализации](symbols-0182.md#sym-181934)

<a id="sym-181942"></a>

## UE::StylusInput::Wintab::FWintabAPI::LogValidityDiagnostics

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.h, строка 56 · prototype

```
void UE::StylusInput::Wintab::FWintabAPI::LogValidityDiagnostics() const
```

[Разбор связанной реализации](symbols-0182.md#sym-181935)

<a id="sym-181943"></a>

## UE::StylusInput::Wintab::FWintabAPI::UpdateNumberOfDevices

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.h, строка 58 · prototype

```
void UE::StylusInput::Wintab::FWintabAPI::UpdateNumberOfDevices() const
```

[Разбор связанной реализации](symbols-0182.md#sym-181937)

<a id="sym-181944"></a>

## UE::StylusInput::Wintab::FWintabAPI::FWintabAPI

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.h, строка 85 · prototype

```
UE::StylusInput::Wintab::FWintabAPI::FWintabAPI()
```

[Разбор связанной реализации](symbols-0182.md#sym-181927)

<a id="sym-181945"></a>

## UE::StylusInput::Wintab::FWintabAPI::~FWintabAPI

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.h, строка 86 · prototype

```
UE::StylusInput::Wintab::FWintabAPI::~FWintabAPI()
```

[Разбор связанной реализации](symbols-0182.md#sym-181929)

<a id="sym-181946"></a>

## UE::StylusInput::Wintab::FWintabAPI::QueryInterfaceInfo

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.h, строка 88 · prototype

```
void UE::StylusInput::Wintab::FWintabAPI::QueryInterfaceInfo()
```

[Разбор связанной реализации](symbols-0182.md#sym-181930)

<a id="sym-181947"></a>

## UE::StylusInput::Wintab::HctxToUint32

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.h, строка 93 · function

```
uint32 UE::StylusInput::Wintab::HctxToUint32(const HCTX Hctx)
```

AST · строки 93–96

```
95 Возвращает IntCastChecked<uint32>(reinterpret_cast<uint64>(Hctx))
```

<a id="sym-181948"></a>

## UE::StylusInput::Wintab::Fix32ToFloat

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.h, строка 98 · function

```
float UE::StylusInput::Wintab::Fix32ToFloat(const FIX32 Value)
```

AST · строки 98–101

```
100 Возвращает Value * (1.0f / 65536.0f)
```

<a id="sym-181949"></a>

## UE::StylusInput::Wintab::FWintabInfoOutputBuffer::Allocate

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.h, строка 113 · function

```
TCHAR * UE::StylusInput::Wintab::FWintabInfoOutputBuffer::Allocate(UINT,UINT)
```

AST · строки 113–123

```
115 Если (!Buffer.IsValid())
117   Вызывает Buffer.Reset(new TCHAR[Size])
120 Записывает в Buffer[0] значение 0
122 Возвращает Buffer.Get()
```

<a id="sym-181950"></a>

## UE::StylusInput::Wintab::FWintabInfoOutputBuffer::SizeInBytes

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.h, строка 125 · function

```
UINT UE::StylusInput::Wintab::FWintabInfoOutputBuffer::SizeInBytes()
```

AST · строки 125–128

```
127 Возвращает Size * sizeof(TCHAR)
```

<a id="sym-181951"></a>

## UE::StylusInput::Wintab::FWintabInfoOutputBuffer::FWintabInfoOutputBuffer

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.h, строка 140 · function

```
UE::StylusInput::Wintab::FWintabInfoOutputBuffer::FWintabInfoOutputBuffer()
```

AST · строки 140–143

```
141 Инициализирует — : WintabAPI(FWintabAPI::GetInstance())
142 Пустое тело функции.
```

<a id="sym-181952"></a>

## UE::StylusInput::Wintab::FWintabInfoOutputBuffer::Allocate

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.h, строка 145 · function

```
TCHAR * UE::StylusInput::Wintab::FWintabInfoOutputBuffer::Allocate(const UINT Category,const UINT Index)
```

AST · строки 145–162

```
148 Объявляет — const UINT RequiredSize = WintabAPI.WtInfo(Category, Index, nullptr) / sizeof(TCHAR);
150 Если (Size < RequiredSize)
152   Записывает в Size значение RequiredSize
153   Вызывает Buffer.Reset(new TCHAR[Size])
156 Если (Size > 0)
158   Записывает в Buffer[0] значение 0
161 Возвращает Buffer.Get()
```

<a id="sym-181953"></a>

## UE::StylusInput::Wintab::FWintabInfoOutputBuffer::SizeInBytes

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabAPI.h, строка 164 · function

```
UINT UE::StylusInput::Wintab::FWintabInfoOutputBuffer::SizeInBytes() const
```

AST · строки 164–167

```
166 Возвращает Size * sizeof(TCHAR)
```

<a id="sym-181954"></a>

## UE::StylusInput::Wintab::SetupWintabContext

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 21 · function

```
bool UE::StylusInput::Wintab::SetupWintabContext(const FWintabAPI & WintabAPI,UINT WintabContextIndex,LOGCONTEXT & WintabContext)
```

AST · строки 21–56

```
23 Объявляет — bool bSuccess = true;
25 Записывает в WintabContext.lcPktData значение PACKETDATA
26 Записывает в WintabContext.lcPktMode значение PACKETMODE
32 Обновляет WintabContext.lcOptions операцией |= с CXO_CSRMESSAGES | CXO_MESSAGES | CXO_SYSTEM
34 Объявляет — AXIS AxisX = {};
35 Объявляет — AXIS AxisY = {};
36 Объявляет — AXIS AxisZ = {};
38 Обновляет bSuccess операцией &= с WintabAPI.WtInfo(WTI_DEVICES + WintabContextIndex, DVC_X, &AxisX) == sizeof(AxisX)
39 Обновляет bSuccess операцией &= с WintabAPI.WtInfo(WTI_DEVICES + WintabContextIndex, DVC_Y, &AxisY) == sizeof(AxisY)
40 Обновляет bSuccess операцией &= с WintabAPI.WtInfo(WTI_DEVICES + WintabContextIndex, DVC_Z, &AxisZ) == sizeof(AxisZ)
42 Если (!bSuccess)
44   Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Failed to query device properties for Wintab context with index {0}."), {WintabContextIndex}))
45   Возвращает false
48 Записывает в WintabContext.lcOutExtX значение AxisX.axMax - AxisX.axMin + 1
49 Записывает в WintabContext.lcOutExtY значение AxisY.axMax - AxisY.axMin + 1
50 Записывает в WintabContext.lcOutExtZ значение AxisZ.axMax - AxisZ.axMin + 1
53 Записывает в WintabContext.lcOutExtY значение -WintabContext.lcOutExtY
55 Возвращает bSuccess
```

<a id="sym-181955"></a>

## UE::StylusInput::Wintab::SetupTabletContextMetadata

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 58 · function

```
bool UE::StylusInput::Wintab::SetupTabletContextMetadata(const FWintabAPI & WintabAPI,UINT WintabContextIndex,HCTX WintabContextHandle,const LOGCONTEXT & WintabContext,FTabletContext & TabletContext)
```

AST · строки 58–127

```
61 Объявляет — bool bSuccess = true;
63 Записывает в TabletContext.WintabContextIndex значение WintabContextIndex
64 Записывает в TabletContext.WintabContextHandle значение WintabContextHandle
66 Записывает в TabletContext.InputRectangle значение { WintabContext.lcOutOrgX, WintabContext.lcOutOrgY, WintabContext.lcOutOrgX + WintabContext.lcOutExtX, WintabContext.lcOutOrgY - WintabContext.lcOutExtY }
71 Объявляет — FWintabInfoOutputBuffer OutputBuffer;
73 Записывает в TabletContext.Name значение WintabContext.lcName
74 Если (TabletContext.Name.IsEmpty())
76   Объявляет — TCHAR *const OutputBufferPtr = OutputBuffer.Allocate(WTI_DEVICES + WintabContextIndex, DVC_NAME);
77   Если (WintabAPI.WtInfo(WTI_DEVICES + WintabContextIndex, DVC_NAME, OutputBufferPtr) <= OutputBuffer.SizeInBytes())
79     Записывает в TabletContext.Name значение OutputBufferPtr
81   Иначе
83     Вызывает LogWarning(LOG_PREAMBLE, FString::Format(TEXT("Failed to query device name for Wintab context with index {0}."), {WintabContextIndex}))
87 Объявляет — TCHAR *const OutputBufferPtr = OutputBuffer.Allocate(WTI_DEVICES + WintabContextIndex, DVC_PNPID);
88 Если (WintabAPI.WtInfo(WTI_DEVICES + WintabContextIndex, DVC_PNPID, OutputBufferPtr) <= OutputBuffer.SizeInBytes())
90   Записывает в TabletContext.PlugAndPlayID значение OutputBufferPtr
92 Иначе
94   Вызывает TabletContext.PlugAndPlayID.Empty()
95   Вызывает LogWarning(LOG_PREAMBLE, FString::Format(TEXT("Failed to query Plug and Play ID for Wintab context with index {0}."), {WintabContextIndex}))
98 Объявляет — UINT HardwareCapabilities;
99 Если (WintabAPI.WtInfo(WTI_DEVICES + WintabContextIndex, DVC_HARDWARE, &HardwareCapabilities) != sizeof(HardwareCapabilities))
101   Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Failed to query hardware capabilities for Wintab context with index {0}."), {WintabContextIndex}))
102   Возвращает false
105 Записывает в TabletContext.HardwareCapabilities значение (HardwareCapabilities & HWC_INTEGRATED ? ETabletHardwareCapabilities::Integrated : ETabletHardwareCapabilities::None) | (HardwareCapabilities & HWC_TOUCH ? ETabletHardwareCapabilities::CursorMustTouch : ETabletHardwareCapabilities::None) | (HardwareCapabilities & HWC_HARDPROX ? ETabletHardwareCapabilities::HardProximity : ETabletHardwareCapabilities::None) | (HardwareCapabilities & HWC_PHYSID_CURSORS ? ETabletHardwareCapabilities::CursorsHavePhysicalIds : ETabletHardwareCapabilities::None)
113 Объявляет — UINT FirstCursor, NumCursors;
114 Если (WintabAPI.WtInfo(WTI_DEVICES + WintabContextIndex, DVC_FIRSTCSR, &FirstCursor) == sizeof(FirstCursor) && WintabAPI.WtInfo(WTI_DEVICES + WintabContextIndex, DVC_NCSRTYPES, &NumCursors) == sizeof(NumCursors))
117   Записывает в TabletContext.WintabFirstCursor значение FirstCursor
118   Записывает в TabletContext.WintabNumCursors значение NumCursors
120 Иначе
122   Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Failed to query cursor range for Wintab context with index {0}."), {WintabContextIndex}))
123   Возвращает false
126 Возвращает bSuccess
```

<a id="sym-181956"></a>

## UE::StylusInput::Wintab::SetPropertyStatus

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 129 · function

```
void UE::StylusInput::Wintab::SetPropertyStatus(FStylusInputPacket & Packet,const PACKET & WintabPacket,const int8 * Data)
```

AST · строки 129–137

```
133 Если (WintabPacket.pkStatus & TPS_INVERT)
135   Записывает в Packet.PenStatus значение Packet.PenStatus | EPenStatus::CursorIsInverted
```

<a id="sym-181957"></a>

## UE::StylusInput::Wintab::SetPropertyTime

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 140 · function

```
void UE::StylusInput::Wintab::SetPropertyTime(FStylusInputPacket & Packet,const PACKET & WintabPacket,const int8 * Data)
```

Выполняет присваивание Packet.TimerTick из WintabPacket.pkTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–143

```
142 Записывает в Packet.TimerTick значение WintabPacket.pkTime
```

<a id="sym-181958"></a>

## UE::StylusInput::Wintab::SetPropertySerialNumber

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 146 · function

```
void UE::StylusInput::Wintab::SetPropertySerialNumber(FStylusInputPacket & Packet,const PACKET & WintabPacket,const int8 * Data)
```

Выполняет присваивание Packet.SerialNumber из WintabPacket.pkSerialNumber. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в Packet.SerialNumber значение WintabPacket.pkSerialNumber
```

<a id="sym-181959"></a>

## UE::StylusInput::Wintab::SetPropertyCursor

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 152 · function

```
void UE::StylusInput::Wintab::SetPropertyCursor(FStylusInputPacket & Packet,const PACKET & WintabPacket,const int8 * Data)
```

AST · строки 152–156

```
154 Объявляет — const uint32* CursorIDPtr = *reinterpret_cast<uint32 *const *>(Data);
155 Записывает в Packet.CursorID значение *CursorIDPtr
```

<a id="sym-181960"></a>

## UE::StylusInput::Wintab::AssignSetPropertyCursorData

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 159 · function

```
void UE::StylusInput::Wintab::AssignSetPropertyCursorData(int8 * const Data,const uint32 * CursorID)
```

AST · строки 159–162

```
161 Записывает в *reinterpret_cast<const uint32**>(Data) значение CursorID
```

<a id="sym-181961"></a>

## UE::StylusInput::Wintab::SetPropertyButtons

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 164 · function

```
void UE::StylusInput::Wintab::SetPropertyButtons(FStylusInputPacket & Packet,const PACKET & WintabPacket,const int8 * Data)
```

AST · строки 164–169

```
165 Пустое тело функции.
```

<a id="sym-181962"></a>

## UE::StylusInput::Wintab::SetPropertyX

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 172 · function

```
void UE::StylusInput::Wintab::SetPropertyX(FStylusInputPacket & Packet,const PACKET & WintabPacket,const int8 * Data)
```

AST · строки 172–183

```
174 Объявляет — const RECT *const * WindowRect = reinterpret_cast<const RECT *const *>(Data);
175 Объявляет — const int32& WindowOffsetX = (*WindowRect)->left;
177 Объявляет — const int32* DataInt = reinterpret_cast<const int32*>(Data + sizeof(WindowRect));
178 Объявляет — const int32& TabletContextInputWidth = DataInt[0];
179 Объявляет — const int32& VirtualScreenWidth = DataInt[1];
180 Объявляет — const int32& VirtualOriginX = DataInt[2];
182 Записывает в Packet.X значение static_cast<float>(WintabPacket.pkX) * VirtualScreenWidth / TabletContextInputWidth + VirtualOriginX - WindowOffsetX
```

<a id="sym-181963"></a>

## UE::StylusInput::Wintab::AssignSetPropertyXData

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 186 · function

```
void UE::StylusInput::Wintab::AssignSetPropertyXData(int8 * const Data,const int32 TabletContextInputWidth,const int32 VirtualScreenWidth,const int32 VirtualOriginX,const RECT * WindowRect)
```

AST · строки 186–196

```
189 Объявляет — const RECT** DataRect = reinterpret_cast<const RECT**>(Data);
190 Записывает в *DataRect значение WindowRect
192 Объявляет — int32* DataInt = reinterpret_cast<int32*>(Data + sizeof(DataRect));
193 Записывает в *DataInt++ значение TabletContextInputWidth
194 Записывает в *DataInt++ значение VirtualScreenWidth
195 Записывает в *DataInt значение VirtualOriginX
```

<a id="sym-181964"></a>

## UE::StylusInput::Wintab::SetPropertyY

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 198 · function

```
void UE::StylusInput::Wintab::SetPropertyY(FStylusInputPacket & Packet,const PACKET & WintabPacket,const int8 * Data)
```

AST · строки 198–209

```
200 Объявляет — const RECT *const * WindowRect = reinterpret_cast<const RECT *const *>(Data);
201 Объявляет — const int32& WindowOffsetY = (*WindowRect)->top;
203 Объявляет — const int32* DataInt = reinterpret_cast<const int32*>(Data + sizeof(WindowRect));
204 Объявляет — const int32& TabletContextInputHeight = DataInt[0];
205 Объявляет — const int32& VirtualScreenHeight = DataInt[1];
206 Объявляет — const int32& VirtualOriginY = DataInt[2];
208 Записывает в Packet.Y значение static_cast<float>(WintabPacket.pkY) * VirtualScreenHeight / TabletContextInputHeight + VirtualOriginY - WindowOffsetY
```

<a id="sym-181965"></a>

## UE::StylusInput::Wintab::AssignSetPropertyYData

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 212 · function

```
void UE::StylusInput::Wintab::AssignSetPropertyYData(int8 * const Data,const int32 TabletContextInputHeight,const int32 VirtualScreenHeight,const int32 VirtualOriginY,const RECT * WindowRect)
```

AST · строки 212–222

```
215 Объявляет — const RECT** DataRect = reinterpret_cast<const RECT**>(Data);
216 Записывает в *DataRect значение WindowRect
218 Объявляет — int32* DataInt = reinterpret_cast<int32*>(Data + sizeof(DataRect));
219 Записывает в *DataInt++ значение TabletContextInputHeight
220 Записывает в *DataInt++ значение VirtualScreenHeight
221 Записывает в *DataInt значение VirtualOriginY
```

<a id="sym-181966"></a>

## UE::StylusInput::Wintab::SetPropertyZ

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 227 · function

```
void UE::StylusInput::Wintab::SetPropertyZ(FStylusInputPacket & Packet,const PACKET & WintabPacket,const int8 * Data)
```

AST · строки 227–232

```
229 Объявляет — const float& InvResolution = *reinterpret_cast<const float*>(Data);
231 Записывает в Packet.Z значение static_cast<float>(WintabPacket.pkZ) * InvResolution
```

<a id="sym-181967"></a>

## UE::StylusInput::Wintab::AssignSetPropertyZData

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 235 · function

```
void UE::StylusInput::Wintab::AssignSetPropertyZData(int8 * const Data,const float Resolution)
```

AST · строки 235–238

```
237 Записывает в *reinterpret_cast<float*>(Data) значение 1.0f / Resolution
```

<a id="sym-181968"></a>

## UE::StylusInput::Wintab::SetPropertyNormalPressure

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 240 · function

```
void UE::StylusInput::Wintab::SetPropertyNormalPressure(FStylusInputPacket & Packet,const PACKET & WintabPacket,const int8 * Data)
```

AST · строки 240–245

```
242 Объявляет — const float& InvExtent = *reinterpret_cast<const float*>(Data);
244 Записывает в Packet.NormalPressure значение static_cast<float>(WintabPacket.pkNormalPressure) * InvExtent
```

<a id="sym-181969"></a>

## UE::StylusInput::Wintab::AssignSetPropertyNormalPressureData

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 248 · function

```
void UE::StylusInput::Wintab::AssignSetPropertyNormalPressureData(int8 * const Data,const int32 Extent)
```

AST · строки 248–251

```
250 Записывает в *reinterpret_cast<float*>(Data) значение 1.0f / Extent
```

<a id="sym-181970"></a>

## UE::StylusInput::Wintab::SetPropertyTangentPressure

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 253 · function

```
void UE::StylusInput::Wintab::SetPropertyTangentPressure(FStylusInputPacket & Packet,const PACKET & WintabPacket,const int8 * Data)
```

AST · строки 253–258

```
255 Объявляет — const float& InvExtent = *reinterpret_cast<const float*>(Data);
257 Записывает в Packet.TangentPressure значение static_cast<float>(WintabPacket.pkTangentPressure) * InvExtent
```

<a id="sym-181971"></a>

## UE::StylusInput::Wintab::AssignSetPropertyTangentPressureData

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 261 · function

```
void UE::StylusInput::Wintab::AssignSetPropertyTangentPressureData(int8 * const Data,const int32 Extent)
```

AST · строки 261–264

```
263 Записывает в *reinterpret_cast<float*>(Data) значение 1.0f / Extent
```

<a id="sym-181972"></a>

## UE::StylusInput::Wintab::SetPropertyOrientation

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 266 · function

```
void UE::StylusInput::Wintab::SetPropertyOrientation(FStylusInputPacket & Packet,const PACKET & WintabPacket,const int8 * Data)
```

AST · строки 266–284

```
268 Объявляет — const float& InvScaleAzimuth = reinterpret_cast<const float*>(Data)[0];
269 Объявляет — const float& InvScaleAltitude = reinterpret_cast<const float*>(Data)[1];
270 Объявляет — const float& InvScaleTwist = reinterpret_cast<const float*>(Data)[2];
272 Записывает в Packet.AzimuthOrientation значение WintabPacket.pkOrientation.orAzimuth * InvScaleAzimuth
273 Записывает в Packet.AltitudeOrientation значение WintabPacket.pkOrientation.orAltitude * InvScaleAltitude
274 Записывает в Packet.TwistOrientation значение WintabPacket.pkOrientation.orTwist * InvScaleTwist
276 Объявляет — const float AzimuthRadians = FMath::DegreesToRadians(Packet.AzimuthOrientation);
277 Объявляет — const float AltitudeRadians = FMath::DegreesToRadians(Packet.AltitudeOrientation);
279 Объявляет — const float X = FMath::Sin(AzimuthRadians) * FMath::Cos(AltitudeRadians);
280 Объявляет — const float Y = FMath::Cos(AzimuthRadians) * FMath::Cos(AltitudeRadians);
282 Записывает в Packet.XTiltOrientation значение FMath::RadiansToDegrees(FMath::Asin(-X))
283 Записывает в Packet.YTiltOrientation значение FMath::RadiansToDegrees(FMath::Asin(-Y))
```

<a id="sym-181973"></a>

## UE::StylusInput::Wintab::AssignSetPropertyOrientationData

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 287 · function

```
void UE::StylusInput::Wintab::AssignSetPropertyOrientationData(int8 * const Data,const float AzimuthResolution,const float AltitudeResolution,const float TwistResolution)
```

AST · строки 287–293

```
289 Объявляет — float* DataFloat = reinterpret_cast<float*>(Data);
290 Записывает в *DataFloat++ значение 1.0f / AzimuthResolution * 360.0f
291 Записывает в *DataFloat++ значение 1.0f / AltitudeResolution * 360.0f
292 Записывает в *DataFloat значение 1.0f / TwistResolution * 360.0f
```

<a id="sym-181974"></a>

## UE::StylusInput::Wintab::SetPropertyRotation

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 295 · function

```
void UE::StylusInput::Wintab::SetPropertyRotation(FStylusInputPacket & Packet,const PACKET & WintabPacket,const int8 * Data)
```

AST · строки 295–304

```
297 Объявляет — const float& InvScalePitch = reinterpret_cast<const float*>(Data)[0];
298 Объявляет — const float& InvScaleRoll = reinterpret_cast<const float*>(Data)[1];
299 Объявляет — const float& InvScaleYaw = reinterpret_cast<const float*>(Data)[2];
301 Записывает в Packet.PitchRotation значение WintabPacket.pkRotation.roPitch * InvScalePitch
302 Записывает в Packet.RollRotation значение WintabPacket.pkRotation.roRoll * InvScaleRoll
303 Записывает в Packet.YawRotation значение WintabPacket.pkRotation.roYaw * InvScaleYaw
```

<a id="sym-181975"></a>

## UE::StylusInput::Wintab::AssignSetPropertyRotationData

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 307 · function

```
void UE::StylusInput::Wintab::AssignSetPropertyRotationData(int8 * const Data,const float PitchResolution,const float RollResolution,const float YawResolution)
```

AST · строки 307–313

```
309 Объявляет — float* DataFloat = reinterpret_cast<float*>(Data);
310 Записывает в *DataFloat++ значение 1.0f / PitchResolution * 360.0f
311 Записывает в *DataFloat++ значение 1.0f / RollResolution * 360.0f
312 Записывает в *DataFloat значение 1.0f / YawResolution * 360.0f
```

<a id="sym-181976"></a>

## UE::StylusInput::Wintab::SetupTabletContextPacketDescriptionData

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 315 · function

```
bool UE::StylusInput::Wintab::SetupTabletContextPacketDescriptionData(const FWintabAPI & WintabAPI,UINT WintabContextIndex,const LOGCONTEXT & WintabContext,const RECT & WindowRect,FTabletContext & TabletContext,const uint32 * CursorIDPtr)
```

AST · строки 315–575

```
318 Объявляет — bool bSuccess = true;
320 Записывает в TabletContext.SupportedProperties значение ETabletSupportedProperties::None
321 Записывает в TabletContext.NumPacketProperties значение 0
323 Объявляет — WTPKT DataAvailableForAllCursors;
324 Объявляет — WTPKT DataAvailableForSomeCursors;
325 Обновляет bSuccess операцией &= с WintabAPI.WtInfo(WTI_DEVICES + WintabContextIndex, DVC_PKTDATA, &DataAvailableForAllCursors) == sizeof(DataAvailableForAllCursors)
326 Обновляет bSuccess операцией &= с WintabAPI.WtInfo(WTI_DEVICES + WintabContextIndex, DVC_CSRDATA, &DataAvailableForSomeCursors) == sizeof(DataAvailableForSomeCursors)
328 Если (!bSuccess)
330   Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Failed to query available packet data for Wintab context with index {0}."), {WintabContextIndex}))
331   Возвращает false
334 Объявляет — const WTPKT DataAvailable = DataAvailableForAllCursors | DataAvailableForSomeCursors;
336 Объявляет — auto AddProperty = [&TabletContext](EPacketPropertyType Type, ETabletPropertyMetricUnit MetricUnit, int32 Minimum, int32 Maximum, float Resolution) -> FPacketPropertyHandler& { FPacketProperty& Property = TabletContext.PacketProperties[TabletContext.NumPacketProperties]; Property.Type = Type; Property.MetricUnit = MetricUnit; Property.Minimum = Minimum; Property.Maximum = Maximum; Property.Resolution = Resolution; FPacketPropertyHandler& PropertyHandler = TabletContext.PacketPropertyHandlers[TabletContext.NumPacketProperties]; ++TabletContext.NumPacketProperties; return PropertyHandler; };
353 Если (DataAvailable & PK_STATUS)
355   Записывает в TabletContext.SupportedProperties значение ETabletSupportedProperties::PacketStatus
356   Объявляет — FPacketPropertyHandler& PropertyHandler = AddProperty(EPacketPropertyType::Status, ETabletPropertyMetricUnit::Default, 0, 0, 0.0f);
357   Записывает в PropertyHandler.SetProperty значение &SetPropertyStatus
360 Если (DataAvailable & PK_TIME)
362   Записывает в TabletContext.SupportedProperties значение TabletContext.SupportedProperties | ETabletSupportedProperties::TimerTick
363   Объявляет — FPacketPropertyHandler& PropertyHandler = AddProperty(EPacketPropertyType::Time, ETabletPropertyMetricUnit::Default, 0, 0, 0.0f);
364   Записывает в PropertyHandler.SetProperty значение &SetPropertyTime
367 Если (DataAvailable & PK_SERIAL_NUMBER)
369   Записывает в TabletContext.SupportedProperties значение TabletContext.SupportedProperties | ETabletSupportedProperties::SerialNumber
370   Объявляет — FPacketPropertyHandler& PropertyHandler = AddProperty(EPacketPropertyType::SerialNumber, ETabletPropertyMetricUnit::Default, 0, 0, 0.0f);
371   Записывает в PropertyHandler.SetProperty значение &SetPropertySerialNumber
374 Если (DataAvailable & PK_CURSOR)
376   Объявляет — FPacketPropertyHandler& PropertyHandler = AddProperty(EPacketPropertyType::Cursor, ETabletPropertyMetricUnit::Default, 0, 0, 0.0f);
377   Записывает в PropertyHandler.SetProperty значение &SetPropertyCursor
378   Вызывает AssignSetPropertyCursorData(PropertyHandler.SetPropertyData, CursorIDPtr)
381 Если (DataAvailable & PK_BUTTONS)
383   Объявляет — FPacketPropertyHandler& PropertyHandler = AddProperty(EPacketPropertyType::Buttons, ETabletPropertyMetricUnit::Default, 0, 0, 0.0f);
384   Записывает в PropertyHandler.SetProperty значение &SetPropertyButtons
387 Если (DataAvailable & PK_X)
389   Объявляет — AXIS Axis;
390   Если (WintabAPI.WtInfo(WTI_DEVICES + WintabContextIndex, DVC_X, &Axis) == sizeof(Axis))
392     Записывает в TabletContext.SupportedProperties значение TabletContext.SupportedProperties | ETabletSupportedProperties::X
393     Объявляет — FPacketPropertyHandler& PropertyHandler = AddProperty(EPacketPropertyType::X, static_cast<ETabletPropertyMetricUnit>(Axis.axUnits), Axis.axMin, Axis.axMax, Fix32ToFloat(Axis.axResolution));
395     Записывает в PropertyHandler.SetProperty значение &SetPropertyX
400     Объявляет — const int32 VirtualScreenWidth = WintabAPI.GetSystemMetrics(SM_CXVIRTUALSCREEN);
401     Объявляет — const int32 VirtualOriginX = WintabAPI.GetSystemMetrics(SM_XVIRTUALSCREEN);
402     Объявляет — const int32 AdjustedVirtualOriginX = VirtualOriginX - WintabContext.lcInOrgX * VirtualScreenWidth / WintabContext.lcInExtX;
404     Вызывает AssignSetPropertyXData(PropertyHandler.SetPropertyData, WintabContext.lcInExtX, VirtualScreenWidth, AdjustedVirtualOriginX, &WindowRect)
408   Иначе
410     Записывает в bSuccess значение false
414 Если (DataAvailable & PK_Y)
416   Объявляет — AXIS Axis;
417   Если (WintabAPI.WtInfo(WTI_DEVICES + WintabContextIndex, DVC_Y, &Axis) == sizeof(Axis))
419     Записывает в TabletContext.SupportedProperties значение TabletContext.SupportedProperties | ETabletSupportedProperties::Y
420     Объявляет — FPacketPropertyHandler& PropertyHandler = AddProperty(EPacketPropertyType::Y, static_cast<ETabletPropertyMetricUnit>(Axis.axUnits), Axis.axMin, Axis.axMax, Fix32ToFloat(Axis.axResolution));
422     Записывает в PropertyHandler.SetProperty значение &SetPropertyY
425     Объявляет — const int32 VirtualScreenHeight = WintabAPI.GetSystemMetrics(SM_CYVIRTUALSCREEN);
426     Объявляет — const int32 VirtualOriginY = WintabAPI.GetSystemMetrics(SM_YVIRTUALSCREEN);
427     Объявляет — const int32 AdjustedVirtualOriginY = VirtualOriginY - WintabContext.lcInOrgY * VirtualScreenHeight / WintabContext.lcInExtY;
429     Вызывает AssignSetPropertyYData(PropertyHandler.SetPropertyData, WintabContext.lcInExtY, VirtualScreenHeight, AdjustedVirtualOriginY, &WindowRect)
433   Иначе
435     Записывает в bSuccess значение false
439 Если (DataAvailable & PK_Z)
441   Объявляет — AXIS Axis;
442   Если (WintabAPI.WtInfo(WTI_DEVICES + WintabContextIndex, DVC_Z, &Axis) == sizeof(Axis))
444     Записывает в TabletContext.SupportedProperties значение TabletContext.SupportedProperties | ETabletSupportedProperties::Z
445     Объявляет — FPacketPropertyHandler& PropertyHandler = AddProperty(EPacketPropertyType::Z, static_cast<ETabletPropertyMetricUnit>(Axis.axUnits), Axis.axMin, Axis.axMax, Fix32ToFloat(Axis.axResolution));
448     Объявляет — const auto& Property = TabletContext.PacketProperties[TabletContext.NumPacketProperties - 1];
449     Объявляет — const float Resolution = [&Property] { switch (Property.MetricUnit) { case ETabletPropertyMetricUnit::Inches: return Property.Resolution * 2.54f; case ETabletPropertyMetricUnit::Centimeters: return Property.Resolution; default: return 1.0f; } }();
462     Записывает в PropertyHandler.SetProperty значение &SetPropertyZ
463     Вызывает AssignSetPropertyZData(PropertyHandler.SetPropertyData, Resolution)
465   Иначе
467     Записывает в bSuccess значение false
471 Если (DataAvailable & PK_NORMAL_PRESSURE)
473   Объявляет — AXIS Axis;
474   Если (WintabAPI.WtInfo(WTI_DEVICES + WintabContextIndex, DVC_NPRESSURE, &Axis) == sizeof(Axis))
476     Записывает в TabletContext.SupportedProperties значение TabletContext.SupportedProperties | ETabletSupportedProperties::NormalPressure
477     Объявляет — FPacketPropertyHandler& PropertyHandler = AddProperty(EPacketPropertyType::NormalPressure, static_cast<ETabletPropertyMetricUnit>(Axis.axUnits), Axis.axMin, Axis.axMax, Fix32ToFloat(Axis.axResolution));
479     Записывает в PropertyHandler.SetProperty значение &SetPropertyNormalPressure
480     Вызывает AssignSetPropertyNormalPressureData(PropertyHandler.SetPropertyData, Axis.axMax - Axis.axMin + 1)
482   Иначе
484     Записывает в bSuccess значение false
488 Если (DataAvailable & PK_TANGENT_PRESSURE)
490   Объявляет — AXIS Axis;
491   Если (WintabAPI.WtInfo(WTI_DEVICES + WintabContextIndex, DVC_TPRESSURE, &Axis) == sizeof(Axis))
493     Записывает в TabletContext.SupportedProperties значение TabletContext.SupportedProperties | ETabletSupportedProperties::TangentPressure
494     Объявляет — FPacketPropertyHandler& PropertyHandler = AddProperty(EPacketPropertyType::TangentPressure, static_cast<ETabletPropertyMetricUnit>(Axis.axUnits), Axis.axMin, Axis.axMax, Fix32ToFloat(Axis.axResolution));
496     Записывает в PropertyHandler.SetProperty значение &SetPropertyTangentPressure
497     Вызывает AssignSetPropertyTangentPressureData(PropertyHandler.SetPropertyData, Axis.axMax - Axis.axMin + 1)
499   Иначе
501     Записывает в bSuccess значение false
505 Если (DataAvailable & PK_ORIENTATION)
507   Объявляет — AXIS Orientation[3];
508   Если (WintabAPI.WtInfo(WTI_DEVICES + WintabContextIndex, DVC_ORIENTATION, &Orientation) == sizeof(Orientation))
510     Если (Orientation[0].axResolution && Orientation[1].axResolution)
512       Записывает в TabletContext.SupportedProperties значение TabletContext.SupportedProperties | ETabletSupportedProperties::AzimuthOrientation | ETabletSupportedProperties::AltitudeOrientation | ETabletSupportedProperties::TwistOrientation | ETabletSupportedProperties::XTiltOrientation | ETabletSupportedProperties::YTiltOrientation
516       Если (Orientation[0].axUnits != TU_CIRCLE || Orientation[1].axUnits != TU_CIRCLE || Orientation[2].axUnits != TU_CIRCLE)
518         Вызывает LogWarning(LOG_PREAMBLE, FString::Format( TEXT("Units for orientation are not all TU_CIRCLE for Wintab context with index {0}."), {WintabContextIndex}))
522       Объявляет — FPacketPropertyHandler& PropertyHandler = AddProperty(EPacketPropertyType::Orientation, static_cast<ETabletPropertyMetricUnit>(Orientation[0].axUnits), 0, 0, Fix32ToFloat(Orientation[0].axResolution));
524       Записывает в PropertyHandler.SetProperty значение &SetPropertyOrientation
525       Вызывает AssignSetPropertyOrientationData(PropertyHandler.SetPropertyData, Fix32ToFloat(Orientation[0].axResolution), Fix32ToFloat(Orientation[1].axResolution), Fix32ToFloat(Orientation[2].axResolution))
529     Иначе
531       Вызывает LogWarning(LOG_PREAMBLE, FString::Format( TEXT( "Orientation reported as supported but azimuth/altitude resolution is zero for Wintab context with index {0}; orientation will be unavailable."), {WintabContextIndex}))
537   Иначе
539     Записывает в bSuccess значение false
543 Если (DataAvailable & PK_ROTATION)
545   Объявляет — AXIS Rotation[3];
546   Если (WintabAPI.WtInfo(WTI_DEVICES + WintabContextIndex, DVC_ROTATION, &Rotation) == sizeof(Rotation))
548     Записывает в TabletContext.SupportedProperties значение TabletContext.SupportedProperties | ETabletSupportedProperties::PitchRotation | ETabletSupportedProperties::RollRotation | ETabletSupportedProperties::YawRotation
551     Если (Rotation[0].axUnits != TU_CIRCLE || Rotation[1].axUnits != TU_CIRCLE || Rotation[2].axUnits != TU_CIRCLE)
553       Вызывает LogWarning(LOG_PREAMBLE, FString::Format( TEXT("Units for rotation are not all TU_CIRCLE for Wintab context with index {0}."), {WintabContextIndex}))
557     Объявляет — FPacketPropertyHandler& PropertyHandler = AddProperty(EPacketPropertyType::Rotation, static_cast<ETabletPropertyMetricUnit>(Rotation[0].axUnits), 0, 0, Fix32ToFloat(Rotation[0].axResolution));
559     Записывает в PropertyHandler.SetProperty значение &SetPropertyRotation
560     Вызывает AssignSetPropertyRotationData(PropertyHandler.SetPropertyData, Fix32ToFloat(Rotation[0].axResolution), Fix32ToFloat(Rotation[1].axResolution), Fix32ToFloat(Rotation[2].axResolution))
563   Иначе
565     Записывает в bSuccess значение false
569 Если (!bSuccess)
571   Вызывает LogError(LOG_PREAMBLE, FString::Format(TEXT("Failed to query packet property information for Wintab context with index {0}."), {WintabContextIndex}))
574 Возвращает bSuccess
```

<a id="sym-181977"></a>

## UE::StylusInput::Wintab::SetupTabletContextPacketDescriptionData::__anon3c3e926c0102

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 338 · function

```
FPacketPropertyHandler & UE::StylusInput::Wintab::SetupTabletContextPacketDescriptionData::__anon3c3e926c0102(EPacketPropertyType Type, ETabletPropertyMetricUnit MetricUnit, int32 Minimum, int32 Maximum, float Resolution)
```

Лямбда AST · строки 338–351

```
336 Захват лямбды — [&TabletContext]
339 Объявляет — FPacketProperty& Property = TabletContext.PacketProperties[TabletContext.NumPacketProperties];
340 Записывает в Property.Type значение Type
341 Записывает в Property.MetricUnit значение MetricUnit
342 Записывает в Property.Minimum значение Minimum
343 Записывает в Property.Maximum значение Maximum
344 Записывает в Property.Resolution значение Resolution
346 Объявляет — FPacketPropertyHandler& PropertyHandler = TabletContext.PacketPropertyHandlers[TabletContext.NumPacketProperties];
348 Операция — ++TabletContext.NumPacketProperties
350 Возвращает PropertyHandler
```

<a id="sym-181978"></a>

## UE::StylusInput::Wintab::SetupTabletContextPacketDescriptionData::__anon3c3e926c0202

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 450 · function

```
UE::StylusInput::Wintab::SetupTabletContextPacketDescriptionData::__anon3c3e926c0202
```

Лямбда AST · строки 450–460

```
449 Захват лямбды — [&Property]
451 Выбор ветви — switch (Property.MetricUnit)
453   Ветка ETabletPropertyMetricUnit::Inches
454     Возвращает Property.Resolution * 2.54f
455   Ветка ETabletPropertyMetricUnit::Centimeters
456     Возвращает Property.Resolution
457   Ветка default
458     Возвращает 1.0f
```

<a id="sym-181979"></a>

## UE::StylusInput::Wintab::SetupTabletContext

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 577 · function

```
bool UE::StylusInput::Wintab::SetupTabletContext(const FWintabAPI & WintabAPI,UINT WintabContextIndex,HCTX WintabContextHandle,const LOGCONTEXT & WintabContext,const RECT & WindowRect,FTabletContext & TabletContext,const uint32 * CursorIDPtr)
```

AST · строки 577–586

```
580 Объявляет — bool bSuccess = true;
582 Обновляет bSuccess операцией &= с SetupTabletContextMetadata(WintabAPI, WintabContextIndex, WintabContextHandle, WintabContext, TabletContext)
583 Обновляет bSuccess операцией &= с SetupTabletContextPacketDescriptionData(WintabAPI, WintabContextIndex, WintabContext, WindowRect, TabletContext, CursorIDPtr)
585 Возвращает bSuccess
```

<a id="sym-181980"></a>

## UE::StylusInput::Wintab::FWintabInstance::FWintabInstance

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 588 · function

```
UE::StylusInput::Wintab::FWintabInstance::FWintabInstance(const uint32 ID,const HWND OSWindowHandle,FWintabInterface & Interface)
```

AST · строки 588–596

```
589 Инициализирует — : ID(ID) , WintabAPI(FWintabAPI::GetInstance()) , Interface(Interface) , OSWindowHandle(OSWindowHandle)
594 Вызывает UpdateWindowRect()
595 Вызывает UpdateTabletContexts()
```

<a id="sym-181981"></a>

## UE::StylusInput::Wintab::FWintabInstance::~FWintabInstance

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 598 · function

```
UE::StylusInput::Wintab::FWintabInstance::~FWintabInstance()
```

AST · строки 598–613

```
600 Вызывает ClearTabletContexts()
602 Если (const uint32 NumInvalidPackets = PacketStats.GetNumInvalidPackets())
604   Вызывает Log(LOG_PREAMBLE, FString::Format( TEXT("Wintab instance '{0}' encountered {1} invalid packets."), {FWintabInstance::GetName().ToString(), NumInvalidPackets}))
608 Если (const uint32 NumLostPackets = PacketStats.GetNumLostPackets())
610   Вызывает Log(LOG_PREAMBLE, FString::Format( TEXT("Wintab instance '{0}' encountered {1} lost packets."), {FWintabInstance::GetName().ToString(), NumLostPackets}))
```

<a id="sym-181982"></a>

## UE::StylusInput::Wintab::FWintabInstance::AddEventHandler

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 615 · function

```
bool UE::StylusInput::Wintab::FWintabInstance::AddEventHandler(IStylusInputEventHandler * EventHandler,const EEventHandlerThread Thread)
```

AST · строки 615–646

```
617 Если (!EventHandler)
619   Вызывает LogWarning(LOG_PREAMBLE, "Tried to add nullptr as event handler.")
620   Возвращает false
623 Если (Thread == EEventHandlerThread::OnGameThread)
625   Если (EventHandlers.Contains(EventHandler))
627     Вызывает LogWarning(LOG_PREAMBLE, FString::Format(TEXT("Event handler '{0}' already exists."), {EventHandler->GetName()}))
628     Возвращает false
631   Вызывает EventHandlers.Add(EventHandler)
633   Вызывает LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Event handler '{0}' was added."), {EventHandler->GetName()}))
635   Возвращает true
638 Если (Thread == EEventHandlerThread::Asynchronous)
641   Вызывает LogError(LOG_PREAMBLE, "Asynchronous event handler is not supported yet.")
642   Возвращает false
645 Возвращает false
```

<a id="sym-181983"></a>

## UE::StylusInput::Wintab::FWintabInstance::RemoveEventHandler

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 648 · function

```
bool UE::StylusInput::Wintab::FWintabInstance::RemoveEventHandler(IStylusInputEventHandler * EventHandler)
```

AST · строки 648–665

```
650 Если (!EventHandler)
652   Вызывает LogWarning(LOG_PREAMBLE, "Tried to remove nullptr event handler.")
653   Возвращает false
656 Если (EventHandlers.Remove(EventHandler) > 0)
658   Вызывает LogVerbose(LOG_PREAMBLE, FString::Format(TEXT("Event handler '{0}' was removed."), {EventHandler->GetName()}))
659   Возвращает true
664 Возвращает false
```

<a id="sym-181984"></a>

## UE::StylusInput::Wintab::FWintabInstance::GetTabletContext

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 667 · function

```
const TSharedPtr<IStylusInputTabletContext> UE::StylusInput::Wintab::FWintabInstance::GetTabletContext(const uint32 TabletContextID)
```

Возвращает результат TabletContexts.Get с аргументами TabletContextID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 667–670

```
669 Возвращает TabletContexts.Get(TabletContextID)
```

<a id="sym-181985"></a>

## UE::StylusInput::Wintab::FWintabInstance::GetStylusInfo

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 672 · function

```
const TSharedPtr<IStylusInputStylusInfo> UE::StylusInput::Wintab::FWintabInstance::GetStylusInfo(const uint32 StylusID)
```

Возвращает результат StylusInfos.Get с аргументами StylusID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 672–675

```
674 Возвращает StylusInfos.Get(StylusID)
```

<a id="sym-181986"></a>

## UE::StylusInput::Wintab::FWintabInstance::GetPacketsPerSecond

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 677 · function

```
float UE::StylusInput::Wintab::FWintabInstance::GetPacketsPerSecond(const EEventHandlerThread EventHandlerThread) const
```

Возвращает результат PacketStats.GetPacketsPerSecond без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 677–680

```
679 Возвращает PacketStats.GetPacketsPerSecond()
```

<a id="sym-181987"></a>

## UE::StylusInput::Wintab::FWintabInstance::GetInterfaceName

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 682 · function

```
FName UE::StylusInput::Wintab::FWintabInstance::GetInterfaceName()
```

Возвращает результат FWintabAPI::GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–685

```
684 Возвращает FWintabAPI::GetName()
```

<a id="sym-181988"></a>

## UE::StylusInput::Wintab::FWintabInstance::GetName

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 687 · function

```
FText UE::StylusInput::Wintab::FWintabInstance::GetName()
```

AST · строки 687–690

```
689 Возвращает FText::Format(LOCTEXT("Wintab", "Wintab #{0}"), ID)
```

<a id="sym-181989"></a>

## UE::StylusInput::Wintab::FWintabInstance::WasInitializedSuccessfully

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 692 · function

```
bool UE::StylusInput::Wintab::FWintabInstance::WasInitializedSuccessfully() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 692–695

```
694 Возвращает true
```

<a id="sym-181990"></a>

## UE::StylusInput::Wintab::FWintabInstance::OnPacket

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 697 · function

```
void UE::StylusInput::Wintab::FWintabInstance::OnPacket(HCTX TabletContextHandle,UINT SerialNumber)
```

AST · строки 697–731

```
699 Если (SerialNumber != 0)
701   Объявляет — PACKET WintabPacket = {};
702   Если (WintabAPI.WtPacket(TabletContextHandle, SerialNumber, &WintabPacket))
704     Объявляет — const uint32 TabletContextID = HctxToUint32(TabletContextHandle);
706     Если (bCursorChange)
708       Вызывает ProcessCursorChange(TabletContextID, WintabPacket)
711     Вызывает PacketStats.NewPacket(WintabPacket.pkSerialNumber)
713     Объявляет — const FStylusInputPacket Packet = ProcessPacket(TabletContextID, WintabPacket);
715     Если (Packet.Type != EPacketType::Invalid)
717       Перебор — for (IStylusInputEventHandler* EventHandler : EventHandlers)
719         Вызывает EventHandler->OnPacket(Packet, this)
723   Иначе
725     Вызывает PacketStats.InvalidPacket()
726     Ветка препроцессора — #if ENABLE_DEBUG_EVENTS_FOR_INVALID_PACKETS
727       Вызывает DebugEvent(FString::Format(TEXT("Failed to retrieve Wintab packet number {0}."), {SerialNumber}))
```

<a id="sym-181991"></a>

## UE::StylusInput::Wintab::FWintabInstance::OnProximity

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 733 · function

```
void UE::StylusInput::Wintab::FWintabInstance::OnProximity(HCTX TabletContextHandle,LPARAM LParam)
```

AST · строки 733–747

```
735 Если (LOWORD(LParam) || HIWORD(LParam))
741   Записывает в bCursorChange значение true
743   Ветка препроцессора — #if CHECK_MESSAGE_ORDER_ASSUMPTIONS
744     Записывает в CursorChangeTabletContextID значение HctxToUint32(TabletContextHandle)
```

<a id="sym-181992"></a>

## UE::StylusInput::Wintab::FWintabInstance::OnCursorChange

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 749 · function

```
void UE::StylusInput::Wintab::FWintabInstance::OnCursorChange(HCTX TabletContextHandle,UINT SerialNumber)
```

AST · строки 749–757

```
751 Записывает в bCursorChange значение true
753 Ветка препроцессора — #if CHECK_MESSAGE_ORDER_ASSUMPTIONS
754   Записывает в CursorChangeTabletContextID значение HctxToUint32(TabletContextHandle)
755   Записывает в CursorChangeSerialNumber значение SerialNumber
```

<a id="sym-181993"></a>

## UE::StylusInput::Wintab::FWintabInstance::OnInfoChange

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 759 · function

```
void UE::StylusInput::Wintab::FWintabInstance::OnInfoChange()
```

Передаёт управление UpdateTabletContexts без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 759–762

```
761 Вызывает UpdateTabletContexts()
```

<a id="sym-181994"></a>

## UE::StylusInput::Wintab::FWintabInstance::OnWindowActivated

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 764 · function

```
void UE::StylusInput::Wintab::FWintabInstance::OnWindowActivated()
```

AST · строки 764–779

```
766 Если (!WintabAPI.WtOverlap)
768   Завершает вызов без значения
771 Цикл — for (int32 Index = 0, Num = TabletContexts.Num(); Index < Num; ++Index)
773   Объявляет — const HCTX WintabContextHandle = TabletContexts[Index]->WintabContextHandle;
774   Если (!WintabAPI.WtOverlap(WintabContextHandle, Windows::TRUE))
776     Вызывает LogWarning(LOG_PREAMBLE, FString::Format(TEXT("WTOverlap returned FALSE for HCTX {0}"), {HctxToUint32(WintabContextHandle)}))
```

<a id="sym-181995"></a>

## UE::StylusInput::Wintab::FWintabInstance::OnWindowPosChanged

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 781 · function

```
void UE::StylusInput::Wintab::FWintabInstance::OnWindowPosChanged()
```

Передаёт управление UpdateWindowRect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 781–784

```
783 Вызывает UpdateWindowRect()
```

<a id="sym-181996"></a>

## UE::StylusInput::Wintab::FWintabInstance::OnDisplayChange

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 786 · function

```
void UE::StylusInput::Wintab::FWintabInstance::OnDisplayChange()
```

Передаёт управление UpdateTabletContexts без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 786–789

```
788 Вызывает UpdateTabletContexts()
```

<a id="sym-181997"></a>

## UE::StylusInput::Wintab::FWintabInstance::OnDpiChanged

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 791 · function

```
void UE::StylusInput::Wintab::FWintabInstance::OnDpiChanged()
```

Передаёт управление UpdateTabletContexts без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 791–794

```
793 Вызывает UpdateTabletContexts()
```

<a id="sym-181998"></a>

## UE::StylusInput::Wintab::FWintabInstance::GetTabletContextInternal

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 796 · function

```
const FTabletContext * UE::StylusInput::Wintab::FWintabInstance::GetTabletContextInternal(const uint32 TabletContextID) const
```

AST · строки 796–799

```
798 Возвращает TabletContexts.Get(TabletContextID).Get()
```

<a id="sym-181999"></a>

## UE::StylusInput::Wintab::FWintabInstance::GetStylusID

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 801 · function

```
uint32 UE::StylusInput::Wintab::FWintabInstance::GetStylusID(const uint32 TabletContextID,uint32 CursorIndex)
```

AST · строки 801–923

```
803 Объявляет — DWORD CursorPhysicalID;
804 Объявляет — UINT CursorType;
805 Если (WintabAPI.WtInfo(WTI_CURSORS + CursorIndex, CSR_PHYSID, &CursorPhysicalID) == sizeof(CursorPhysicalID) && WintabAPI.WtInfo(WTI_CURSORS + CursorIndex, CSR_TYPE, &CursorType) == sizeof(CursorType))
808   Объявляет — const uint16 MaskedCursorId = MaskCursorId(CursorType);
809   Объявляет — const uint16 MaskedCursorType = MaskCursorType(CursorType);
811   Объявляет — const uint64 CursorID = static_cast<uint64>(MaskedCursorId) << 32 | CursorPhysicalID;
812   Объявляет — const TTuple<uint64, uint32>* Mapping = CursorIDToStylusIDMappings.FindByPredicate( [CursorID](const TTuple<uint64, uint32>& Tuple) { return Tuple.Get<0>() == CursorID; });
818   Если (!Mapping)
820     Объявляет — uint32 StylusID = CursorPhysicalID;
823     Цикл с условием — while (StylusInfos.Contains(StylusID))
825       Операция — ++StylusID
828     Записывает в Mapping значение &CursorIDToStylusIDMappings.Emplace_GetRef(CursorID, StylusID)
830     Объявляет — const TSharedRef<FStylusInfo> StylusInfo = StylusInfos.Add(StylusID);
832     Записывает в StylusInfo->WintabPhysicalID значение CursorPhysicalID
833     Записывает в StylusInfo->WintabCursorType значение MaskedCursorType
835     Объявляет — const ECursorIndexType CursorIndexType = [&TabletContexts = TabletContexts, TabletContextID, CursorIndex] { if (const TSharedPtr<FTabletContext> TabletContextPtr = TabletContexts.Get(TabletContextID)) { const FTabletContext& TabletContext = *TabletContextPtr; if (TabletContext.WintabFirstCursor <= CursorIndex && CursorIndex < static_cast<uint8>(TabletContext.WintabFirstCursor + TabletContext.WintabNumCursors)) { const int8 CursorIndexTypeInt = CursorIndex - TabletContext.WintabFirstCursor; if (0 <= CursorIndexTypeInt && CursorIndexTypeInt < static_cast<int8>(ECursorIndexType::Num_Enumerators)) { return static_cast<ECursorIndexType>(CursorIndexTypeInt); } } } return ECursorIndexType::Invalid_Enumerator; }();
853     Если (CursorIndexType != ECursorIndexType::Invalid_Enumerator && CursorIsInverted(CursorIndexType))
855       Операция — --CursorIndex
858     Объявляет — FWintabInfoOutputBuffer OutputBuffer;
859     Объявляет — TCHAR* OutputBufferPtr = OutputBuffer.Allocate(WTI_CURSORS + CursorIndex, CSR_NAME);
860     Если (WintabAPI.WtInfo(WTI_CURSORS + CursorIndex, CSR_NAME, OutputBufferPtr) <= OutputBuffer.SizeInBytes())
862       Записывает в StylusInfo->Name значение FString::Format(TEXT("{0} ({1})"), {OutputBufferPtr, MaskedCursorTypeToString(MaskedCursorType)})
864     Иначе
866       Вызывает LogWarning(LOG_PREAMBLE, FString::Format(TEXT("Failed to query name for Wintab cursor with index {0}."), {CursorIndex}))
869     Объявляет — BYTE NumButtons;
870     Если (WintabAPI.WtInfo(WTI_CURSORS + CursorIndex, CSR_BUTTONS, &NumButtons) == sizeof(NumButtons))
872       Вызывает StylusInfo->Buttons.SetNum(NumButtons)
874       Записывает в OutputBufferPtr значение OutputBuffer.Allocate(WTI_CURSORS + CursorIndex, CSR_BTNNAMES)
875       Если (WintabAPI.WtInfo(WTI_CURSORS + CursorIndex, CSR_BTNNAMES, OutputBufferPtr) <= OutputBuffer.SizeInBytes())
877         Объявляет — const TCHAR* Name = OutputBufferPtr;
878         Объявляет — int32 ButtonIndex = 0;
879         Цикл с условием — while (*Name)
881           Записывает в StylusInfo->Buttons[ButtonIndex].Name значение Name
882           Обновляет Name операцией += с StylusInfo->Buttons[ButtonIndex].Name.Len() + 1
883           Операция — ++ButtonIndex
886       Иначе
888         Вызывает LogWarning(LOG_PREAMBLE, FString::Format(TEXT("Failed to query button names for Wintab cursor with index {0}."), {CursorIndex}))
891       Объявляет — BYTE ButtonMap[32] = {};
892       Если (WintabAPI.WtInfo(WTI_CURSORS + CursorIndex, CSR_BUTTONMAP, &ButtonMap) == sizeof(ButtonMap))
894         Цикл — for (int32 ButtonIndex = 0; ButtonIndex < NumButtons; ++ButtonIndex)
899       Иначе
901         Вызывает LogWarning(LOG_PREAMBLE, FString::Format(TEXT("Failed to query button map for Wintab cursor with index {0}."), {CursorIndex}))
904     Иначе
906       Вызывает LogWarning(LOG_PREAMBLE, FString::Format(TEXT("Failed to query number of buttons for Wintab cursor with index {0}."), {CursorIndex}))
911   Вызывает checkSlow(Mapping && StylusInfos.Contains(Mapping->Get<1>()) && StylusInfos.Get(Mapping->Get<1>()).IsValid() && StylusInfos.Get(Mapping->Get<1>())->WintabCursorType == MaskedCursorType && StylusInfos.Get(Mapping->Get<1>())->WintabPhysicalID == CursorPhysicalID)
915   Возвращает Mapping->Get<1>()
917 Иначе
919   Вызывает LogWarning(LOG_PREAMBLE, FString::Format(TEXT("Failed to query cursor metadata for cursor index {0}."), {CursorIndex}))
922 Возвращает 0
```

<a id="sym-182000"></a>

## UE::StylusInput::Wintab::FWintabInstance::GetStylusID::__anon3c3e926c0302

Plugins/Editor/StylusInput/Source/StylusInputWintab/Private/WintabInstance.cpp, строка 814 · function

```
UE::StylusInput::Wintab::FWintabInstance::GetStylusID::__anon3c3e926c0302(const TTuple<uint64, uint32>& Tuple)
```

Лямбда AST · строки 814–816

```
813 Захват лямбды — [CursorID]
815 Возвращает Tuple.Get<0>() == CursorID
```

