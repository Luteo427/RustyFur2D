# Записи 98001–99000

[По модулям](README.md) · [Предыдущий том](symbols-0098.md) · [Следующий том](symbols-0100.md)

<a id="sym-98001"></a>

## UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu::__anonc49bc5b41002

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 424 · function

```
UE::SkeletalMeshModelingTools::TransformMenuExtension::ExtendTransformMenu::__anonc49bc5b41002(FToolMenuSection& InSection)
```

Лямбда AST · строки 424–431

```
423 Захват лямбды — [Entry]
426 Объявляет — const USkeletalMeshToolMenuContext* Context = InSection.FindContext<USkeletalMeshToolMenuContext>();
427 Если (Context && Context->SkeletalMeshEditor.IsValid())
429   Вызывает InSection.AddEntry(Entry)
```

<a id="sym-98002"></a>

## UE::SkeletalMeshModelingTools::ExtendSkeletalMeshEditorViewportToolbar

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 439 · function

```
void UE::SkeletalMeshModelingTools::ExtendSkeletalMeshEditorViewportToolbar(USkeletalMeshModelingToolsEditorMode & EdMode,const TSharedRef<FUICommandList> & CommandList)
```

AST · строки 439–451

```
443 Объявляет — const FToolMenuOwnerScoped ScopeOwner(SkeletalMeshEditorViewportToolbarOwnerName);
445 Объявляет — UToolMenu* const PersonaViewportToolbar = UToolMenus::Get()->ExtendMenu("AnimationEditor.ViewportToolbar");
446 Если (ensureMsgf(PersonaViewportToolbar, TEXT("Cannot find the the persona viewport toolbar, cannot extend menus")))
448   Вызывает SkeletalMeshEditorMenu::CreateSkeletalMeshEditorViewportToolbarMenu(CommandList, *PersonaViewportToolbar)
449   Вызывает TransformMenuExtension::ExtendTransformMenu(EdMode, CommandList, *PersonaViewportToolbar)
```

<a id="sym-98003"></a>

## UE::SkeletalMeshModelingTools::RemoveSkeletalMeshEditorViewportToolbarExtensions

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.cpp, строка 453 · function

```
void UE::SkeletalMeshModelingTools::RemoveSkeletalMeshEditorViewportToolbarExtensions()
```

AST · строки 453–456

```
455 Вызывает UToolMenus::Get()->UnregisterOwnerByName(SkeletalMeshEditorViewportToolbarOwnerName)
```

<a id="sym-98004"></a>

## UE::SkeletalMeshModelingTools::ExtendSkeletalMeshEditorViewportToolbar

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.h, строка 12 · prototype

```
void UE::SkeletalMeshModelingTools::ExtendSkeletalMeshEditorViewportToolbar(USkeletalMeshModelingToolsEditorMode & EdMode,const TSharedRef<FUICommandList> & CommandList)
```

[Разбор связанной реализации](symbols-0099.md#sym-98002)

<a id="sym-98005"></a>

## UE::SkeletalMeshModelingTools::RemoveSkeletalMeshEditorViewportToolbarExtensions

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/SkeletalMeshModelingToolsViewportToolbarExtension.h, строка 16 · prototype

```
void UE::SkeletalMeshModelingTools::RemoveSkeletalMeshEditorViewportToolbarExtensions()
```

[Разбор связанной реализации](symbols-0099.md#sym-98003)

<a id="sym-98006"></a>

## USkeletalMeshBackedDynamicMeshComponentToolTarget::GetSkeleton

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ToolTargets/SKMBackedDynaMeshComponentToolTarget.cpp, строка 14 · function

```
FReferenceSkeleton USkeletalMeshBackedDynamicMeshComponentToolTarget::GetSkeleton() const
```

AST · строки 14–22

```
16 Если (!GetComponent())
18   Возвращает {}
21 Возвращает GetComponent()->GetRefSkeleton()
```

<a id="sym-98007"></a>

## USkeletalMeshBackedDynamicMeshComponentToolTarget::CommitSkeletonModifier

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ToolTargets/SKMBackedDynaMeshComponentToolTarget.cpp, строка 24 · function

```
void USkeletalMeshBackedDynamicMeshComponentToolTarget::CommitSkeletonModifier(USkeletonModifier * InModifier)
```

AST · строки 24–34

```
26 Если (!GetComponent())
28   Завершает вызов без значения
31 Вызывает Super::CommitSkeletonModifier(InModifier)
33 Вызывает GetComponent()->HandleSkeletonChange(InModifier)
```

<a id="sym-98008"></a>

## USkeletalMeshBackedDynamicMeshComponentToolTarget::CommitDynamicMeshChange

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ToolTargets/SKMBackedDynaMeshComponentToolTarget.cpp, строка 36 · function

```
void USkeletalMeshBackedDynamicMeshComponentToolTarget::CommitDynamicMeshChange(TUniquePtr<FToolCommandChange> Change,const FText & ChangeMessage)
```

AST · строки 36–48

```
38 Если (!GetComponent())
40   Завершает вызов без значения
43 Вызывает Super::CommitDynamicMeshChange(MoveTemp(Change), ChangeMessage)
46 Вызывает GetComponent()->MarkBaseGeometryDirty()
47 Вызывает GetComponent()->MarkDirty()
```

<a id="sym-98009"></a>

## USkeletalMeshBackedDynamicMeshComponentToolTarget::GetSkeletalMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ToolTargets/SKMBackedDynaMeshComponentToolTarget.cpp, строка 50 · function

```
USkeletalMesh * USkeletalMeshBackedDynamicMeshComponentToolTarget::GetSkeletalMesh() const
```

AST · строки 50–58

```
52 Если (!GetComponent())
54   Возвращает nullptr
57 Возвращает GetComponent()->GetSkeletalMesh()
```

<a id="sym-98010"></a>

## USkeletalMeshBackedDynamicMeshComponentToolTarget::SetOwnerVisibility

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ToolTargets/SKMBackedDynaMeshComponentToolTarget.cpp, строка 60 · function

```
void USkeletalMeshBackedDynamicMeshComponentToolTarget::SetOwnerVisibility(bool bVisible) const
```

AST · строки 60–68

```
62 Если (!GetComponent())
64   Завершает вызов без значения
67 Вызывает GetComponent()->ForwardVisibilityChangeRequest(bVisible)
```

<a id="sym-98011"></a>

## USkeletalMeshBackedDynamicMeshComponentToolTarget::GetComponent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ToolTargets/SKMBackedDynaMeshComponentToolTarget.cpp, строка 70 · function

```
USkeletalMeshBackedDynamicMeshComponent * USkeletalMeshBackedDynamicMeshComponentToolTarget::GetComponent() const
```

AST · строки 70–78

```
72 Если (!Component.IsValid())
74   Возвращает nullptr
77 Возвращает CastChecked<USkeletalMeshBackedDynamicMeshComponent>(Component)
```

<a id="sym-98012"></a>

## USkeletalMeshBackedDynamicMeshComponentToolTargetFactory::Init

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ToolTargets/SKMBackedDynaMeshComponentToolTarget.cpp, строка 80 · function

```
void USkeletalMeshBackedDynamicMeshComponentToolTargetFactory::Init(ISkeletalMeshBackedDynamicMeshComponentProvider * InComponentProvider)
```

Выполняет присваивание ComponentProvider из InComponentProvider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в ComponentProvider значение InComponentProvider
```

<a id="sym-98013"></a>

## USkeletalMeshBackedDynamicMeshComponentToolTargetFactory::CanBuildTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ToolTargets/SKMBackedDynaMeshComponentToolTarget.cpp, строка 85 · function

```
bool USkeletalMeshBackedDynamicMeshComponentToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements) const
```

AST · строки 85–123

```
97 Объявляет — bool bValid = Cast<USkeletalMeshComponent>(SourceObject) && Cast<USkeletalMeshComponent>(SourceObject)->GetSkeletalMeshAsset() && ExactCast<USkeletalMesh>(Cast<USkeletalMeshComponent>(SourceObject)->GetSkeletalMeshAsset()) && !ExactCast<USkeletalMesh>(Cast<USkeletalMeshComponent>(SourceObject)->GetSkeletalMeshAsset())->GetOutermost()->bIsCookedForEditor;
100 Если (!bValid)
102   Возвращает false
105 Если (!CanWriteToSource(SourceObject))
107   Возвращает false
110 Если (!ComponentProvider.IsValid())
112   Возвращает false
115 Объявляет — USkeletalMeshBackedDynamicMeshComponent* Component = ComponentProvider->GetComponent(SourceObject);
117 Если (!Component)
119   Возвращает false
122 Возвращает Super::CanBuildTarget(Component, Requirements)
```

<a id="sym-98014"></a>

## USkeletalMeshBackedDynamicMeshComponentToolTargetFactory::BuildTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ToolTargets/SKMBackedDynaMeshComponentToolTarget.cpp, строка 125 · function

```
UToolTarget * USkeletalMeshBackedDynamicMeshComponentToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & Requirements)
```

AST · строки 125–145

```
127 Если (!ComponentProvider.IsValid())
129   Возвращает nullptr
132 Объявляет — USkeletalMeshBackedDynamicMeshComponent* Component = ComponentProvider->GetComponent(SourceObject);
134 Если (!Component)
136   Возвращает nullptr
139 Объявляет — USkeletalMeshBackedDynamicMeshComponentToolTarget* Target = NewObject<USkeletalMeshBackedDynamicMeshComponentToolTarget>();
140 Вызывает Target->InitializeComponent(Cast<UDynamicMeshComponent>(Component))
141 Вызывает checkSlow(Target->Component.IsValid() && Requirements.AreSatisfiedBy(Target))
143 Возвращает Target
```

<a id="sym-98015"></a>

## USkeletalMeshBackedDynamicMeshComponentToolTargetFactory::CanWriteToSource

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ToolTargets/SKMBackedDynaMeshComponentToolTarget.cpp, строка 147 · function

```
bool USkeletalMeshBackedDynamicMeshComponentToolTargetFactory::CanWriteToSource(const UObject * SourceObject)
```

AST · строки 147–157

```
149 Если (const USkeletalMeshComponent* Component = GetValid(Cast<USkeletalMeshComponent>(SourceObject)))
151   Если (const USkeletalMesh* SkeletalMesh = GetValid(Cast<USkeletalMesh>(Component->GetSkeletalMeshAsset())))
153     Возвращает !SkeletalMesh->GetPathName().StartsWith(TEXT("/Engine/"))
156 Возвращает false
```

<a id="sym-98016"></a>

## USkeletalMeshBackedDynamicMeshComponentToolTarget::GetSkeleton

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ToolTargets/SKMBackedDynaMeshComponentToolTarget.h, строка 24 · prototype

```
FReferenceSkeleton USkeletalMeshBackedDynamicMeshComponentToolTarget::GetSkeleton() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98006)

<a id="sym-98017"></a>

## USkeletalMeshBackedDynamicMeshComponentToolTarget::CommitSkeletonModifier

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ToolTargets/SKMBackedDynaMeshComponentToolTarget.h, строка 25 · prototype

```
void USkeletalMeshBackedDynamicMeshComponentToolTarget::CommitSkeletonModifier(USkeletonModifier * InModifier)
```

[Разбор связанной реализации](symbols-0099.md#sym-98007)

<a id="sym-98018"></a>

## USkeletalMeshBackedDynamicMeshComponentToolTarget::CommitDynamicMeshChange

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ToolTargets/SKMBackedDynaMeshComponentToolTarget.h, строка 27 · prototype

```
void USkeletalMeshBackedDynamicMeshComponentToolTarget::CommitDynamicMeshChange(TUniquePtr<FToolCommandChange> Change,const FText & ChangeMessage)
```

[Разбор связанной реализации](symbols-0099.md#sym-98008)

<a id="sym-98019"></a>

## USkeletalMeshBackedDynamicMeshComponentToolTarget::GetSkeletalMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ToolTargets/SKMBackedDynaMeshComponentToolTarget.h, строка 29 · prototype

```
USkeletalMesh * USkeletalMeshBackedDynamicMeshComponentToolTarget::GetSkeletalMesh() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98009)

<a id="sym-98020"></a>

## USkeletalMeshBackedDynamicMeshComponentToolTarget::SetOwnerVisibility

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ToolTargets/SKMBackedDynaMeshComponentToolTarget.h, строка 31 · prototype

```
void USkeletalMeshBackedDynamicMeshComponentToolTarget::SetOwnerVisibility(bool bVisible) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98010)

<a id="sym-98021"></a>

## USkeletalMeshBackedDynamicMeshComponentToolTarget::GetComponent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ToolTargets/SKMBackedDynaMeshComponentToolTarget.h, строка 33 · prototype

```
USkeletalMeshBackedDynamicMeshComponent * USkeletalMeshBackedDynamicMeshComponentToolTarget::GetComponent() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98011)

<a id="sym-98022"></a>

## USkeletalMeshBackedDynamicMeshComponentToolTargetFactory::Init

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ToolTargets/SKMBackedDynaMeshComponentToolTarget.h, строка 46 · prototype

```
void USkeletalMeshBackedDynamicMeshComponentToolTargetFactory::Init(ISkeletalMeshBackedDynamicMeshComponentProvider * InComponentProvider)
```

[Разбор связанной реализации](symbols-0099.md#sym-98012)

<a id="sym-98023"></a>

## USkeletalMeshBackedDynamicMeshComponentToolTargetFactory::CanBuildTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ToolTargets/SKMBackedDynaMeshComponentToolTarget.h, строка 48 · prototype

```
bool USkeletalMeshBackedDynamicMeshComponentToolTargetFactory::CanBuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98013)

<a id="sym-98024"></a>

## USkeletalMeshBackedDynamicMeshComponentToolTargetFactory::BuildTarget

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ToolTargets/SKMBackedDynaMeshComponentToolTarget.h, строка 50 · prototype

```
UToolTarget * USkeletalMeshBackedDynamicMeshComponentToolTargetFactory::BuildTarget(UObject * SourceObject,const FToolTargetTypeRequirements & TargetTypeInfo)
```

[Разбор связанной реализации](symbols-0099.md#sym-98014)

<a id="sym-98025"></a>

## USkeletalMeshBackedDynamicMeshComponentToolTargetFactory::CanWriteToSource

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ToolTargets/SKMBackedDynaMeshComponentToolTarget.h, строка 52 · prototype

```
bool USkeletalMeshBackedDynamicMeshComponentToolTargetFactory::CanWriteToSource(const UObject * SourceObject)
```

[Разбор связанной реализации](symbols-0099.md#sym-98015)

<a id="sym-98026"></a>

## USkeletalMeshRunMeshProcessorBlueprintToolProperties::ShouldShowProcessorInstance

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 36 · function

```
bool USkeletalMeshRunMeshProcessorBlueprintToolProperties::ShouldShowProcessorInstance() const
```

AST · строки 36–57

```
38 Если (!ProcessorBlueprintClass)
40   Возвращает false
43 Объявляет — const UClass* GeneratedClass = ProcessorBlueprintClass.Get();
44 Если (!GeneratedClass)
46   Возвращает false
49 Цикл — for (TFieldIterator<FProperty> PropertyIt(GeneratedClass); PropertyIt; ++PropertyIt)
51   Если (PropertyIt->HasAllPropertyFlags(CPF_Edit | CPF_BlueprintVisible))
53     Возвращает true
56 Возвращает false
```

<a id="sym-98027"></a>

## USkeletalMeshRunMeshProcessorBlueprintToolBuilder::GetTargetRequirements

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 64 · function

```
const FToolTargetTypeRequirements & USkeletalMeshRunMeshProcessorBlueprintToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 64–74

```
66 Объявляет — static FToolTargetTypeRequirements ToolRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshProvider::StaticClass(), UDynamicMeshCommitter::StaticClass(), USceneComponentBackedTarget::StaticClass(), USkeletonProvider::StaticClass(), });
73 Возвращает ToolRequirements
```

<a id="sym-98028"></a>

## USkeletalMeshRunMeshProcessorBlueprintToolBuilder::CanBuildTool

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 76 · function

```
bool USkeletalMeshRunMeshProcessorBlueprintToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 76–89

```
81 Если (!SceneState.ToolManager->GetContextObjectStore()->FindContext<USkeletalMeshEditorContextObjectBase>())
83   Возвращает false
86 Объявляет — const int32 NumQualifyingTargets = SceneState.TargetManager->CountSelectedAndTargetable( SceneState, GetTargetRequirements());
88 Возвращает NumQualifyingTargets == 1
```

<a id="sym-98029"></a>

## USkeletalMeshRunMeshProcessorBlueprintToolBuilder::BuildTool

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 91 · function

```
UInteractiveTool * USkeletalMeshRunMeshProcessorBlueprintToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 91–97

```
93 Объявляет — USkeletalMeshRunMeshProcessorBlueprintTool* Tool = NewObject<USkeletalMeshRunMeshProcessorBlueprintTool>(SceneState.ToolManager);
94 Вызывает Tool->SetTarget(SceneState.TargetManager->BuildFirstSelectedTargetable(SceneState, GetTargetRequirements()))
95 Вызывает Tool->SetWorld(SceneState.World)
96 Возвращает Tool
```

<a id="sym-98030"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::SetWorld

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 104 · function

```
void USkeletalMeshRunMeshProcessorBlueprintTool::SetWorld(UWorld * InWorld)
```

Выполняет присваивание TargetWorld из InWorld. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–107

```
106 Записывает в TargetWorld значение InWorld
```

<a id="sym-98031"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::Setup

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 109 · function

```
void USkeletalMeshRunMeshProcessorBlueprintTool::Setup()
```

AST · строки 109–160

```
111 Вызывает Super::Setup()
113 Записывает в Settings значение NewObject<USkeletalMeshRunMeshProcessorBlueprintToolProperties>(this)
114 Вызывает Settings->RestoreProperties(this)
115 Вызывает AddToolPropertySource(Settings)
117 Записывает в EditorContext значение GetToolManager() ->GetContextObjectStore() ->FindContext<USkeletalMeshEditorContextObjectBase>()
121 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = CastChecked<ISkeletonProvider>(GetTarget())->GetSkeleton();
123 Вызывает ReferenceSkeleton.GetBoneAbsoluteTransforms(ComponentSpaceTransformsRefPose)
125 Объявляет — static FGetMeshParameters MeshParams;
126 Записывает в MeshParams.bWantMeshTangents значение true
127 Записывает в FullSourceMesh значение UE::ToolTarget::GetDynamicMeshCopy(GetTarget(), MeshParams)
129 Если (EditorContext.IsValid())
131   Записывает в IsolatedTriangles значение EditorContext->GetIsolatedTriangles()
134 Вызывает RebuildProcessorInputMesh()
136 Вызывает UE::ToolTarget::HideSourceObject(GetTarget())
138 Записывает в PreviewMesh значение NewObject<UPreviewMesh>(this)
139 Вызывает PreviewMesh->CreateInWorld(TargetWorld.Get(), UE::ToolTarget::GetLocalToWorldTransform(GetTarget()))
142 Объявляет — FComponentMaterialSet MaterialSet;
143 Вызывает Cast<IMaterialProvider>(GetTarget())->GetMaterialSet(MaterialSet)
144 Вызывает PreviewMesh->SetMaterials(MaterialSet.Materials)
146 Записывает в ToolDynamicMesh значение NewObject<UDynamicMesh>(this)
148 Вызывает RebuildProcessorInstance(Settings->ProcessorBlueprintClass)
149 Вызывает RunProcessorAndUpdatePreview()
151 Вызывает SkeletalMeshToolsHelper::SetupPreviewTangentMode(Cast<UDynamicMeshComponent>(PreviewMesh->GetRootComponent()))
153 Вызывает PoseChangeDetector.GetNotifier().AddUObject( this, &USkeletalMeshRunMeshProcessorBlueprintTool::HandlePoseChangeDetectorEvent)
156 Если (EditorContext.IsValid())
158   Вызывает EditorContext->ToggleBoneManipulation(true)
```

<a id="sym-98032"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::Shutdown

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 162 · function

```
void USkeletalMeshRunMeshProcessorBlueprintTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 162–205

```
164 Если (Settings)
166   Вызывает Settings->SaveProperties(this)
169 Вызывает UnsubscribeFromBlueprintCompile()
171 Если (EditorContext.IsValid())
173   Вызывает EditorContext->ToggleBoneManipulation(false)
178 Объявляет — const bool bShouldCommit = ShutdownType == EToolShutdownType::Accept && Settings && !Settings->bPreviewOnly && ToolDynamicMesh && AreAllTargetsValid();
182 Если (bShouldCommit)
184   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("RunMeshProcBPTransaction", "Run Mesh Processor Blueprint"))
185   Вызывает ToolDynamicMesh->ProcessMesh([this](const UE::Geometry::FDynamicMesh3& InMesh) { constexpr bool bModifiedTopology = true; UE::ToolTarget::CommitDynamicMeshUpdate(GetTarget(), InMesh, bModifiedTopology); })
190   Вызывает GetToolManager()->EndUndoTransaction()
193 Если (PreviewMesh)
195   Вызывает PreviewMesh->Disconnect()
196   Записывает в PreviewMesh значение nullptr
199 Если (AreAllTargetsValid())
201   Вызывает UE::ToolTarget::ShowSourceObject(GetTarget())
204 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-98033"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::Shutdown::__anon5dd93ae20102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 186 · function

```
USkeletalMeshRunMeshProcessorBlueprintTool::Shutdown::__anon5dd93ae20102(const UE::Geometry::FDynamicMesh3& InMesh)
```

Лямбда AST · строки 186–189

```
185 Захват лямбды — [this]
187 Объявляет — constexpr bool bModifiedTopology = true;
188 Вызывает UE::ToolTarget::CommitDynamicMeshUpdate(GetTarget(), InMesh, bModifiedTopology)
```

<a id="sym-98034"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::CanAccept

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 207 · function

```
bool USkeletalMeshRunMeshProcessorBlueprintTool::CanAccept() const
```

AST · строки 207–210

```
209 Возвращает Settings && !Settings->bPreviewOnly && AreAllTargetsValid()
```

<a id="sym-98035"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::OnTick

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 212 · function

```
void USkeletalMeshRunMeshProcessorBlueprintTool::OnTick(float DeltaTime)
```

AST · строки 212–224

```
214 Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = GetComponentSpaceBoneTransforms();
215 Объявляет — const TMap<FName, float> MorphTargetWeights = GetMorphTargetWeights();
217 Вызывает PoseChangeDetector.CheckPose(ComponentSpaceTransforms, MorphTargetWeights)
219 Если (bFastDeformPreviewMesh)
221   Записывает в bFastDeformPreviewMesh значение false
222   Вызывает PosePreviewMesh(ComponentSpaceTransforms, MorphTargetWeights)
```

<a id="sym-98036"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::OnPropertyModified

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 226 · function

```
void USkeletalMeshRunMeshProcessorBlueprintTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

AST · строки 226–266

```
228 Вызывает Super::OnPropertyModified(PropertySet, Property)
230 Если (PropertySet != Settings)
232   Завершает вызов без значения
235 Объявляет — const FName ChangedName = Property ? Property->GetFName() : NAME_None;
237 Если (ChangedName == GET_MEMBER_NAME_CHECKED(USkeletalMeshRunMeshProcessorBlueprintToolProperties, bPreviewOnly))
239   Если (!Settings->bPreviewOnly)
241     Вызывает GetToolManager()->DisplayMessage( LOCTEXT("RunOnSkeletalMeshWarning", "Running a mesh processor blueprint against a skeletal mesh is experimental, some geometry operations may not preserve all skeletal mesh attributes (skin weights, morph targets, etc.)."), EToolMessageLevel::UserWarning)
246   Иначе
248     Вызывает GetToolManager()->DisplayMessage(FText::GetEmpty(), EToolMessageLevel::UserWarning)
252   Если (!IsolatedTriangles.IsEmpty())
254     Вызывает RebuildProcessorInputMesh()
255     Вызывает RunProcessorAndUpdatePreview()
257   Завершает вызов без значения
260 Если (ChangedName == GET_MEMBER_NAME_CHECKED(USkeletalMeshRunMeshProcessorBlueprintToolProperties, ProcessorBlueprintClass))
262   Вызывает RebuildProcessorInstance(Settings->ProcessorBlueprintClass)
265 Вызывает RunProcessorAndUpdatePreview()
```

<a id="sym-98037"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::RebuildProcessorInputMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 268 · function

```
void USkeletalMeshRunMeshProcessorBlueprintTool::RebuildProcessorInputMesh()
```

AST · строки 268–279

```
270 Если (Settings && Settings->bPreviewOnly && !IsolatedTriangles.IsEmpty())
272   Объявляет — UE::Geometry::FDynamicSubmesh3 Submesh(&FullSourceMesh, IsolatedTriangles);
273   Записывает в ProcessorInputMesh значение Submesh.GetSubmesh()
275 Иначе
277   Записывает в ProcessorInputMesh значение FullSourceMesh
```

<a id="sym-98038"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::RebuildProcessorInstance

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 281 · function

```
void USkeletalMeshRunMeshProcessorBlueprintTool::RebuildProcessorInstance(TSubclassOf<UEditorDynamicMeshProcessorBlueprint> NewClass)
```

AST · строки 281–294

```
284 Если (NewClass)
286   Записывает в Settings->ProcessorInstance значение NewObject<UDynamicMeshProcessorBlueprint>( Settings, NewClass, NAME_None, RF_Transactional)
289 Иначе
291   Записывает в Settings->ProcessorInstance значение nullptr
293 Вызывает SubscribeToBlueprintCompile(NewClass.Get())
```

<a id="sym-98039"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::SubscribeToBlueprintCompile

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 296 · function

```
void USkeletalMeshRunMeshProcessorBlueprintTool::SubscribeToBlueprintCompile(UClass * GeneratedClass)
```

AST · строки 296–310

```
298 Вызывает UnsubscribeFromBlueprintCompile()
299 Если (!GeneratedClass)
301   Завершает вызов без значения
303 Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(GeneratedClass->ClassGeneratedBy);
304 Если (Blueprint)
306   Записывает в CurrentProcessorBlueprint значение Blueprint
307   Записывает в BlueprintCompiledHandle значение Blueprint->OnCompiled().AddUObject( this, &USkeletalMeshRunMeshProcessorBlueprintTool::HandleBlueprintCompiled)
```

<a id="sym-98040"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::UnsubscribeFromBlueprintCompile

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 312 · function

```
void USkeletalMeshRunMeshProcessorBlueprintTool::UnsubscribeFromBlueprintCompile()
```

AST · строки 312–320

```
314 Если (UBlueprint* Blueprint = CurrentProcessorBlueprint.Get())
316   Вызывает Blueprint->OnCompiled().Remove(BlueprintCompiledHandle)
318 Записывает в CurrentProcessorBlueprint значение nullptr
319 Вызывает BlueprintCompiledHandle.Reset()
```

<a id="sym-98041"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::HandleBlueprintCompiled

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 322 · function

```
void USkeletalMeshRunMeshProcessorBlueprintTool::HandleBlueprintCompiled(UBlueprint * InBlueprint)
```

AST · строки 322–333

```
324 Если (!InBlueprint || !Settings)
326   Завершает вызов без значения
330 Записывает в Settings->ProcessorBlueprintClass значение InBlueprint->GeneratedClass
331 Вызывает RebuildProcessorInstance(Settings->ProcessorBlueprintClass)
332 Вызывает RunProcessorAndUpdatePreview()
```

<a id="sym-98042"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::RunProcessorAndUpdatePreview

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 335 · function

```
void USkeletalMeshRunMeshProcessorBlueprintTool::RunProcessorAndUpdatePreview()
```

AST · строки 335–358

```
337 Вызывает ToolDynamicMesh->SetMesh(ProcessorInputMesh)
339 Если (Settings->ProcessorInstance)
341   Объявляет — bool bFailed = false;
342   Вызывает Settings->ProcessorInstance->ProcessDynamicMesh(ToolDynamicMesh, bFailed)
343   Если (bFailed)
345     Вызывает GetToolManager()->DisplayMessage( LOCTEXT("ProcessorFailed", "Processor blueprint reported failure."), EToolMessageLevel::UserWarning)
351 Вызывает ToolDynamicMesh->ProcessMesh([this](const UE::Geometry::FDynamicMesh3& ProcessedMesh) { // Topology may have changed; rebuild render data fully. PreviewMesh->UpdatePreview(&ProcessedMesh, UPreviewMesh::ERenderUpdateMode::FullUpdate); })
357 Вызывает PosePreviewMesh(GetComponentSpaceBoneTransforms(), GetMorphTargetWeights())
```

<a id="sym-98043"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::RunProcessorAndUpdatePreview::__anon5dd93ae20202

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 352 · function

```
USkeletalMeshRunMeshProcessorBlueprintTool::RunProcessorAndUpdatePreview::__anon5dd93ae20202(const UE::Geometry::FDynamicMesh3& ProcessedMesh)
```

Лямбда AST · строки 352–355

```
351 Захват лямбды — [this]
354 Вызывает PreviewMesh->UpdatePreview(&ProcessedMesh, UPreviewMesh::ERenderUpdateMode::FullUpdate)
```

<a id="sym-98044"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::PosePreviewMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 360 · function

```
void USkeletalMeshRunMeshProcessorBlueprintTool::PosePreviewMesh(const TArray<FTransform> & ComponentSpaceTransforms,const TMap<FName,float> & MorphTargetWeights)
```

AST · строки 360–398

```
364 Объявляет — using namespace UE::Geometry;
365 Объявляет — using namespace SkeletalMeshToolsHelper;
367 Если (ComponentSpaceTransforms.IsEmpty() || ComponentSpaceTransforms.Num() != ComponentSpaceTransformsRefPose.Num())
370   Завершает вызов без значения
373 Объявляет — const TArray<FMatrix> BoneMatrices = ComputeBoneMatrices( ComponentSpaceTransformsRefPose, ComponentSpaceTransforms);
376 Вызывает ToolDynamicMesh->ProcessMesh([&](const FDynamicMesh3& Source) { constexpr bool bRebuildSpatial = false; PreviewMesh->DeferredEditMesh( [&](FDynamicMesh3& VisualMesh) { GetPosedMesh( [&VisualMesh](FVertInfo VertInfo, const FVector& PosedPosition) { VisualMesh.SetVertex(VertInfo.VertID, PosedPosition); }, Source, BoneMatrices, NAME_None, MorphTargetWeights); FMeshNormals::QuickRecomputeOverlayNormals(VisualMesh); }, bRebuildSpatial); const EMeshRenderAttributeFlags ChangedAttribs = EMeshRenderAttributeFlags::Positions | EMeshRenderAttributeFlags::VertexNormals; PreviewMesh->NotifyDeferredEditCompleted( UPreviewMesh::ERenderUpdateMode::FastUpdate, ChangedAttribs, bRebuildSpatial); })
```

<a id="sym-98045"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::PosePreviewMesh::__anon5dd93ae20302

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 377 · function

```
USkeletalMeshRunMeshProcessorBlueprintTool::PosePreviewMesh::__anon5dd93ae20302(const FDynamicMesh3& Source)
```

Лямбда AST · строки 377–397

```
376 Захват лямбды — [&]
378 Объявляет — constexpr bool bRebuildSpatial = false;
379 Вызывает PreviewMesh->DeferredEditMesh( [&](FDynamicMesh3& VisualMesh) { GetPosedMesh( [&VisualMesh](FVertInfo VertInfo, const FVector& PosedPosition) { VisualMesh.SetVertex(VertInfo.VertID, PosedPosition); }, Source, BoneMatrices, NAME_None, MorphTargetWeights); FMeshNormals::QuickRecomputeOverlayNormals(VisualMesh); }, bRebuildSpatial)
393 Объявляет — const EMeshRenderAttributeFlags ChangedAttribs = EMeshRenderAttributeFlags::Positions | EMeshRenderAttributeFlags::VertexNormals;
395 Вызывает PreviewMesh->NotifyDeferredEditCompleted( UPreviewMesh::ERenderUpdateMode::FastUpdate, ChangedAttribs, bRebuildSpatial)
```

<a id="sym-98046"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::PosePreviewMesh::__anon5dd93ae20302::__anon5dd93ae20402

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 381 · function

```
USkeletalMeshRunMeshProcessorBlueprintTool::PosePreviewMesh::__anon5dd93ae20302::__anon5dd93ae20402(FDynamicMesh3& VisualMesh)
```

Лямбда AST · строки 381–390

```
380 Захват лямбды — [&]
382 Вызывает GetPosedMesh( [&VisualMesh](FVertInfo VertInfo, const FVector& PosedPosition) { VisualMesh.SetVertex(VertInfo.VertID, PosedPosition); }, Source, BoneMatrices, NAME_None, MorphTargetWeights)
389 Вызывает FMeshNormals::QuickRecomputeOverlayNormals(VisualMesh)
```

<a id="sym-98047"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::PosePreviewMesh::__anon5dd93ae20302::__anon5dd93ae20402::__anon5dd93ae20502

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 384 · function

```
USkeletalMeshRunMeshProcessorBlueprintTool::PosePreviewMesh::__anon5dd93ae20302::__anon5dd93ae20402::__anon5dd93ae20502(FVertInfo VertInfo, const FVector& PosedPosition)
```

Лямбда AST · строки 384–386

```
383 Захват лямбды — [&VisualMesh]
385 Вызывает VisualMesh.SetVertex(VertInfo.VertID, PosedPosition)
```

<a id="sym-98048"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::HandlePoseChangeDetectorEvent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 400 · function

```
void USkeletalMeshRunMeshProcessorBlueprintTool::HandlePoseChangeDetectorEvent(SkeletalMeshToolsHelper::FPoseChangeDetector::FPayload Payload)
```

AST · строки 400–409

```
403 Объявляет — using namespace SkeletalMeshToolsHelper;
404 Если (Payload.CurrentState == FPoseChangeDetector::PoseJustChanged || Payload.CurrentState == FPoseChangeDetector::PoseChanged)
407   Записывает в bFastDeformPreviewMesh значение true
```

<a id="sym-98049"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::GetComponentSpaceBoneTransforms

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 411 · function

```
const TArray<FTransform> & USkeletalMeshRunMeshProcessorBlueprintTool::GetComponentSpaceBoneTransforms()
```

Границы Ctags · строки 411–424

```
413 Если (EditorContext.IsValid())
415   Возвращает EditorContext->GetComponentSpaceBoneTransforms(GetTarget())
418 Если (DefaultComponentSpaceBoneTransforms.IsEmpty())
420   Объявляет — ISkeletonProvider* SkeletonProvider = CastChecked<ISkeletonProvider>(GetTarget());
421   Вызывает SkeletonProvider->GetSkeleton().GetBoneAbsoluteTransforms(DefaultComponentSpaceBoneTransforms)
423 Возвращает DefaultComponentSpaceBoneTransforms
```

<a id="sym-98050"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::GetMorphTargetWeights

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.cpp, строка 426 · function

```
TMap<FName,float> USkeletalMeshRunMeshProcessorBlueprintTool::GetMorphTargetWeights()
```

AST · строки 426–433

```
428 Если (EditorContext.IsValid())
430   Возвращает EditorContext->GetMorphTargetWeights()
432 Возвращает {}
```

<a id="sym-98051"></a>

## USkeletalMeshRunMeshProcessorBlueprintToolProperties::ShouldShowProcessorInstance

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 46 · prototype

```
bool USkeletalMeshRunMeshProcessorBlueprintToolProperties::ShouldShowProcessorInstance() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98026)

Комментарий исходника

```
Returns true only when the picked subclass exposes at least one BlueprintVisible editable
property — otherwise the instance section would render as an empty header. Inherited C++
UPROPERTYs that aren't BlueprintVisible (e.g. the base class's bRequiresGameThread) don't count.
```

<a id="sym-98052"></a>

## USkeletalMeshRunMeshProcessorBlueprintToolBuilder::CanBuildTool

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 55 · prototype

```
bool USkeletalMeshRunMeshProcessorBlueprintToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98028)

<a id="sym-98053"></a>

## USkeletalMeshRunMeshProcessorBlueprintToolBuilder::BuildTool

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 56 · prototype

```
UInteractiveTool * USkeletalMeshRunMeshProcessorBlueprintToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98029)

<a id="sym-98054"></a>

## USkeletalMeshRunMeshProcessorBlueprintToolBuilder::GetTargetRequirements

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 57 · prototype

```
const FToolTargetTypeRequirements & USkeletalMeshRunMeshProcessorBlueprintToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98027)

<a id="sym-98055"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::Setup

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 72 · prototype

```
void USkeletalMeshRunMeshProcessorBlueprintTool::Setup()
```

[Разбор связанной реализации](symbols-0099.md#sym-98031)

<a id="sym-98056"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::Shutdown

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 73 · prototype

```
void USkeletalMeshRunMeshProcessorBlueprintTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0099.md#sym-98032)

<a id="sym-98057"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::OnTick

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 74 · prototype

```
void USkeletalMeshRunMeshProcessorBlueprintTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0099.md#sym-98035)

<a id="sym-98058"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::OnPropertyModified

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 75 · prototype

```
void USkeletalMeshRunMeshProcessorBlueprintTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0099.md#sym-98036)

<a id="sym-98059"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::HasCancel

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 77 · function

```
bool USkeletalMeshRunMeshProcessorBlueprintTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–77

```
77 Возвращает true
```

<a id="sym-98060"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::HasAccept

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 78 · function

```
bool USkeletalMeshRunMeshProcessorBlueprintTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 78–78

```
78 Возвращает true
```

<a id="sym-98061"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::CanAccept

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 79 · prototype

```
bool USkeletalMeshRunMeshProcessorBlueprintTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98034)

<a id="sym-98062"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::SetWorld

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 81 · prototype

```
void USkeletalMeshRunMeshProcessorBlueprintTool::SetWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0099.md#sym-98030)

<a id="sym-98063"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::IsInputIsolationValidOnOutput

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 83 · function

```
bool USkeletalMeshRunMeshProcessorBlueprintTool::IsInputIsolationValidOnOutput() const
```

AST · строки 83–83

```
83 Возвращает Settings && Settings->bPreviewOnly
```

<a id="sym-98064"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::IsInputSelectionValidOnOutput

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 84 · function

```
bool USkeletalMeshRunMeshProcessorBlueprintTool::IsInputSelectionValidOnOutput()
```

AST · строки 84–84

```
84 Возвращает Settings && Settings->bPreviewOnly
```

<a id="sym-98065"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::RebuildProcessorInstance

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 114 · prototype

```
void USkeletalMeshRunMeshProcessorBlueprintTool::RebuildProcessorInstance(TSubclassOf<UEditorDynamicMeshProcessorBlueprint> NewClass)
```

[Разбор связанной реализации](symbols-0099.md#sym-98038)

<a id="sym-98066"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::RebuildProcessorInputMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 115 · prototype

```
void USkeletalMeshRunMeshProcessorBlueprintTool::RebuildProcessorInputMesh()
```

[Разбор связанной реализации](symbols-0099.md#sym-98037)

<a id="sym-98067"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::RunProcessorAndUpdatePreview

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 116 · prototype

```
void USkeletalMeshRunMeshProcessorBlueprintTool::RunProcessorAndUpdatePreview()
```

[Разбор связанной реализации](symbols-0099.md#sym-98042)

<a id="sym-98068"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::PosePreviewMesh

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 117 · prototype

```
void USkeletalMeshRunMeshProcessorBlueprintTool::PosePreviewMesh(const TArray<FTransform> & ComponentSpaceTransforms,const TMap<FName,float> & MorphTargetWeights)
```

[Разбор связанной реализации](symbols-0099.md#sym-98044)

<a id="sym-98069"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::HandlePoseChangeDetectorEvent

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 121 · prototype

```
void USkeletalMeshRunMeshProcessorBlueprintTool::HandlePoseChangeDetectorEvent(SkeletalMeshToolsHelper::FPoseChangeDetector::FPayload Payload)
```

[Разбор связанной реализации](symbols-0099.md#sym-98048)

<a id="sym-98070"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::SubscribeToBlueprintCompile

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 124 · prototype

```
void USkeletalMeshRunMeshProcessorBlueprintTool::SubscribeToBlueprintCompile(UClass * GeneratedClass)
```

[Разбор связанной реализации](symbols-0099.md#sym-98039)

Комментарий исходника

```
Refresh the instance and re-run the processor when the BP author recompiles their graph.
```

<a id="sym-98071"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::UnsubscribeFromBlueprintCompile

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 125 · prototype

```
void USkeletalMeshRunMeshProcessorBlueprintTool::UnsubscribeFromBlueprintCompile()
```

[Разбор связанной реализации](symbols-0099.md#sym-98040)

<a id="sym-98072"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::HandleBlueprintCompiled

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 126 · prototype

```
void USkeletalMeshRunMeshProcessorBlueprintTool::HandleBlueprintCompiled(UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-0099.md#sym-98041)

<a id="sym-98073"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::GetComponentSpaceBoneTransforms

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 131 · prototype

```
const TArray<FTransform> & USkeletalMeshRunMeshProcessorBlueprintTool::GetComponentSpaceBoneTransforms()
```

[Разбор связанной реализации](symbols-0099.md#sym-98049)

<a id="sym-98074"></a>

## USkeletalMeshRunMeshProcessorBlueprintTool::GetMorphTargetWeights

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Tools/SKMRunMeshProcessorBlueprintTool.h, строка 132 · prototype

```
TMap<FName,float> USkeletalMeshRunMeshProcessorBlueprintTool::GetMorphTargetWeights()
```

[Разбор связанной реализации](symbols-0099.md#sym-98050)

<a id="sym-98075"></a>

## USkeletalMeshModelingToolsGeometryClickSelection::USkeletalMeshModelingToolsGeometryClickSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryClickSelection.cpp, строка 11 · function

```
USkeletalMeshModelingToolsGeometryClickSelection::USkeletalMeshModelingToolsGeometryClickSelection()
```

AST · строки 11–15

```
13 Записывает в InteractionName значение TEXT("Skeletal Mesh Modeling Tools Geometry Click Selection")
14 Записывает в Groups значение { UE::Editor::ViewportInteractions::ViewportClick }
```

<a id="sym-98076"></a>

## USkeletalMeshModelingToolsGeometryClickSelection::BuildBehaviors

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryClickSelection.cpp, строка 17 · function

```
void USkeletalMeshModelingToolsGeometryClickSelection::BuildBehaviors()
```

AST · строки 17–31

```
19 Вызывает Super::BuildBehaviors()
21 Если (UViewportClickBehavior* ClickBehavior = ClickBehaviorWeak.Get())
23   Объявляет — using namespace UE::Editor::ViewportInteractions;
25   Вызывает ClickBehavior->SetBindings({ FButtonBinding(EKeys::LeftMouseButton).TriggersStart(true), FButtonBinding(EKeys::LeftControl).Required(false), FButtonBinding(EKeys::LeftShift).Required(false) })
```

<a id="sym-98077"></a>

## USkeletalMeshModelingToolsGeometryClickSelection::OnClickUp

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryClickSelection.cpp, строка 33 · function

```
void USkeletalMeshModelingToolsGeometryClickSelection::OnClickUp(const FInputDeviceRay & InClickPos)
```

AST · строки 33–68

```
35 Если (UViewportInteractionsBehaviorSource* const ViewportInteractionBehaviorSource = GetViewportInteractionsBehaviorSource())
37   Вызывает ViewportInteractionBehaviorSource->ClearMouseCursorOverride()
40 Если (IsMouseLooking())
42   Если (UViewportInteractionsBehaviorSource* const ViewportInteractionBehaviorSource = GetViewportInteractionsBehaviorSource())
45     Объявляет — const bool bCameraHasMoved = ViewportInteractionBehaviorSource->HasCameraMoved();
46     Вызывает ViewportInteractionBehaviorSource->SetIsMouseLooking(false)
49     Если (bCameraHasMoved)
51       Завершает вызов без значения
56 Объявляет — UE::Geometry::FGeometrySelectionUpdateConfig UpdateConfig;
57 Записывает в UpdateConfig.ChangeType значение UE::Geometry::EGeometrySelectionChangeType::Replace
58 Если (IsShiftDown())
60   Записывает в UpdateConfig.ChangeType значение UE::Geometry::EGeometrySelectionChangeType::Add
62 Иначе
62   Если (IsCtrlDown())
64     Записывает в UpdateConfig.ChangeType значение UE::Geometry::EGeometrySelectionChangeType::Remove
66 Объявляет — UE::Geometry::FGeometrySelectionUpdateResult Result;
67 Вызывает SelectionManager->UpdateSelectionViaRaycast(InClickPos.WorldRay, UpdateConfig, Result)
```

<a id="sym-98078"></a>

## USkeletalMeshModelingToolsGeometryClickSelection::BindSelectionManager

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryClickSelection.cpp, строка 70 · function

```
void USkeletalMeshModelingToolsGeometryClickSelection::BindSelectionManager(UGeometrySelectionManager * InSelectionManager)
```

Выполняет присваивание SelectionManager из InSelectionManager. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в SelectionManager значение InSelectionManager
```

<a id="sym-98079"></a>

## USkeletalMeshModelingToolsGeometryClickSelection::USkeletalMeshModelingToolsGeometryClickSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryClickSelection.h, строка 17 · prototype

```
USkeletalMeshModelingToolsGeometryClickSelection::USkeletalMeshModelingToolsGeometryClickSelection()
```

[Разбор связанной реализации](symbols-0099.md#sym-98075)

<a id="sym-98080"></a>

## USkeletalMeshModelingToolsGeometryClickSelection::BuildBehaviors

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryClickSelection.h, строка 18 · prototype

```
void USkeletalMeshModelingToolsGeometryClickSelection::BuildBehaviors()
```

[Разбор связанной реализации](symbols-0099.md#sym-98076)

<a id="sym-98081"></a>

## USkeletalMeshModelingToolsGeometryClickSelection::OnClickUp

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryClickSelection.h, строка 19 · prototype

```
void USkeletalMeshModelingToolsGeometryClickSelection::OnClickUp(const FInputDeviceRay & InClickPos)
```

[Разбор связанной реализации](symbols-0099.md#sym-98077)

<a id="sym-98082"></a>

## USkeletalMeshModelingToolsGeometryClickSelection::BindSelectionManager

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryClickSelection.h, строка 21 · prototype

```
void USkeletalMeshModelingToolsGeometryClickSelection::BindSelectionManager(UGeometrySelectionManager * InSelectionManager)
```

[Разбор связанной реализации](symbols-0099.md#sym-98078)

<a id="sym-98083"></a>

## USkeletalMeshModelingToolsGeometryClickSelection::GetUnsupportedModes

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryClickSelection.h, строка 23 · function

```
TArray<FEditorModeID> USkeletalMeshModelingToolsGeometryClickSelection::GetUnsupportedModes() const
```

AST · строки 23–23

```
23 Возвращает {}
```

<a id="sym-98084"></a>

## USkeletalMeshModelingToolsGeometryDoubleClickBehavior::GetCapturePriority

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryDoubleClickSelection.cpp, строка 16 · function

```
TOptional<FInputCapturePriority> USkeletalMeshModelingToolsGeometryDoubleClickBehavior::GetCapturePriority(UE::Editor::ViewportInteractions::EInputStage Stage,const FInputDeviceState & InputState) const
```

AST · строки 16–25

```
20 Если (InputState.Mouse.Left.bDoubleClicked)
22   Возвращает FInputCapturePriority(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY - 1)
24 Возвращает TOptional<FInputCapturePriority>()
```

<a id="sym-98085"></a>

## USkeletalMeshModelingToolsGeometryDoubleClickSelection::USkeletalMeshModelingToolsGeometryDoubleClickSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryDoubleClickSelection.cpp, строка 28 · function

```
USkeletalMeshModelingToolsGeometryDoubleClickSelection::USkeletalMeshModelingToolsGeometryDoubleClickSelection()
```

AST · строки 28–32

```
30 Записывает в InteractionName значение TEXT("Skeletal Mesh Modeling Tools Geometry Double Click Selection")
31 Записывает в Groups значение { UE::Editor::ViewportInteractions::ViewportClick }
```

<a id="sym-98086"></a>

## USkeletalMeshModelingToolsGeometryDoubleClickSelection::BuildBehaviors

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryDoubleClickSelection.cpp, строка 34 · function

```
void USkeletalMeshModelingToolsGeometryDoubleClickSelection::BuildBehaviors()
```

AST · строки 34–50

```
36 Объявляет — using namespace UE::Editor::ViewportInteractions;
38 Объявляет — USkeletalMeshModelingToolsGeometryDoubleClickBehavior* ClickBehavior = NewObject<USkeletalMeshModelingToolsGeometryDoubleClickBehavior>();
40 Вызывает ClickBehavior->Initialize(this)
41 Вызывает ClickBehavior->SetAllowsCaptureStealing(true)
42 Вызывает ClickBehavior->SetBindings({ FButtonBinding(EKeys::LeftMouseButton).TriggersStart(true), FButtonBinding(EKeys::LeftControl).Required(false), FButtonBinding(EKeys::LeftShift).Required(false) })
48 Вызывает RegisterInputBehavior(ClickBehavior)
49 Записывает в ClickBehaviorWeak значение ClickBehavior
```

<a id="sym-98087"></a>

## USkeletalMeshModelingToolsGeometryDoubleClickSelection::OnClickUp

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryDoubleClickSelection.cpp, строка 52 · function

```
void USkeletalMeshModelingToolsGeometryDoubleClickSelection::OnClickUp(const FInputDeviceRay & InClickPos)
```

AST · строки 52–135

```
54 Если (UViewportInteractionsBehaviorSource* const ViewportInteractionBehaviorSource = GetViewportInteractionsBehaviorSource())
56   Вызывает ViewportInteractionBehaviorSource->ClearMouseCursorOverride()
59 Если (!SelectionManager.IsValid())
61   Завершает вызов без значения
64 Объявляет — const bool bShift = IsShiftDown();
65 Объявляет — const bool bCtrl = IsCtrlDown();
67 Объявляет — IToolsContextTransactionsAPI* TransactionsAPI = SelectionManager->GetTransactionsAPI();
69 Если (bCtrl)
71   Объявляет — UPrimitiveComponent* const EditingComponent = GetEditingComponent ? GetEditingComponent() : nullptr;
72   Если (!EditingComponent)
74     Завершает вызов без значения
77   Объявляет — UE::Geometry::FGeometrySelection PriorSelection;
78   Вызывает SelectionManager->GetSelectionForComponent(EditingComponent, PriorSelection)
80   Если (TransactionsAPI)
82     Вызывает TransactionsAPI->BeginUndoTransaction(LOCTEXT("RemoveConnectedIslandTransaction", "Remove Connected Island"))
85   Объявляет — UE::Geometry::FGeometrySelectionUpdateConfig ReplaceConfig;
86   Записывает в ReplaceConfig.ChangeType значение UE::Geometry::EGeometrySelectionChangeType::Replace
87   Объявляет — UE::Geometry::FGeometrySelectionUpdateResult Result;
88   Вызывает SelectionManager->UpdateSelectionViaRaycast(InClickPos.WorldRay, ReplaceConfig, Result)
90   Объявляет — UModifyGeometrySelectionCommand_ExpandToConnected* ExpandCommand = NewObject<UModifyGeometrySelectionCommand_ExpandToConnected>(SelectionManager.Get());
92   Вызывает SelectionManager->ExecuteSelectionCommand(ExpandCommand)
94   Объявляет — UE::Geometry::FGeometrySelection IslandSelection;
95   Вызывает SelectionManager->GetSelectionForComponent(EditingComponent, IslandSelection)
97   Объявляет — UE::Geometry::FGeometrySelection FinalSelection = PriorSelection;
98   Перебор — for (uint64 IslandElement : IslandSelection.Selection)
100     Вызывает FinalSelection.Selection.Remove(IslandElement)
102   Вызывает SelectionManager->SetSelectionForComponent(EditingComponent, FinalSelection)
104   Если (TransactionsAPI)
106     Вызывает TransactionsAPI->EndUndoTransaction()
108   Завершает вызов без значения
111 Объявляет — UE::Geometry::FGeometrySelectionUpdateConfig UpdateConfig;
112 Записывает в UpdateConfig.ChangeType значение bShift ? UE::Geometry::EGeometrySelectionChangeType::Add : UE::Geometry::EGeometrySelectionChangeType::Replace
116 Если (TransactionsAPI)
118   Вызывает TransactionsAPI->BeginUndoTransaction( bShift ? LOCTEXT("AddConnectedIslandTransaction", "Add Connected Island") : LOCTEXT("SelectConnectedIslandTransaction", "Select Connected Island"))
124 Объявляет — UE::Geometry::FGeometrySelectionUpdateResult Result;
125 Вызывает SelectionManager->UpdateSelectionViaRaycast(InClickPos.WorldRay, UpdateConfig, Result)
127 Объявляет — UModifyGeometrySelectionCommand_ExpandToConnected* ExpandCommand = NewObject<UModifyGeometrySelectionCommand_ExpandToConnected>(SelectionManager.Get());
129 Вызывает SelectionManager->ExecuteSelectionCommand(ExpandCommand)
131 Если (TransactionsAPI)
133   Вызывает TransactionsAPI->EndUndoTransaction()
```

<a id="sym-98088"></a>

## USkeletalMeshModelingToolsGeometryDoubleClickSelection::BindSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryDoubleClickSelection.cpp, строка 137 · function

```
void USkeletalMeshModelingToolsGeometryDoubleClickSelection::BindSelection(UGeometrySelectionManager * InSelectionManager,TFunction<UPrimitiveComponent * ()> InGetEditingComponent)
```

AST · строки 137–143

```
141 Записывает в SelectionManager значение InSelectionManager
142 Записывает в GetEditingComponent значение MoveTemp(InGetEditingComponent)
```

<a id="sym-98089"></a>

## USkeletalMeshModelingToolsGeometryDoubleClickBehavior::GetCapturePriority

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryDoubleClickSelection.h, строка 18 · prototype

```
TOptional<FInputCapturePriority> USkeletalMeshModelingToolsGeometryDoubleClickBehavior::GetCapturePriority(UE::Editor::ViewportInteractions::EInputStage Stage,const FInputDeviceState & InputState) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98084)

<a id="sym-98090"></a>

## USkeletalMeshModelingToolsGeometryDoubleClickSelection::USkeletalMeshModelingToolsGeometryDoubleClickSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryDoubleClickSelection.h, строка 30 · prototype

```
USkeletalMeshModelingToolsGeometryDoubleClickSelection::USkeletalMeshModelingToolsGeometryDoubleClickSelection()
```

[Разбор связанной реализации](symbols-0099.md#sym-98085)

<a id="sym-98091"></a>

## USkeletalMeshModelingToolsGeometryDoubleClickSelection::BuildBehaviors

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryDoubleClickSelection.h, строка 31 · prototype

```
void USkeletalMeshModelingToolsGeometryDoubleClickSelection::BuildBehaviors()
```

[Разбор связанной реализации](symbols-0099.md#sym-98086)

<a id="sym-98092"></a>

## USkeletalMeshModelingToolsGeometryDoubleClickSelection::OnClickUp

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryDoubleClickSelection.h, строка 32 · prototype

```
void USkeletalMeshModelingToolsGeometryDoubleClickSelection::OnClickUp(const FInputDeviceRay & InClickPos)
```

[Разбор связанной реализации](symbols-0099.md#sym-98087)

<a id="sym-98093"></a>

## USkeletalMeshModelingToolsGeometryDoubleClickSelection::BindSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryDoubleClickSelection.h, строка 34 · prototype

```
void USkeletalMeshModelingToolsGeometryDoubleClickSelection::BindSelection(UGeometrySelectionManager * InSelectionManager,TFunction<UPrimitiveComponent * ()> InGetEditingComponent)
```

[Разбор связанной реализации](symbols-0099.md#sym-98088)

<a id="sym-98094"></a>

## USkeletalMeshModelingToolsGeometryDoubleClickSelection::GetUnsupportedModes

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryDoubleClickSelection.h, строка 38 · function

```
TArray<FEditorModeID> USkeletalMeshModelingToolsGeometryDoubleClickSelection::GetUnsupportedModes() const
```

AST · строки 38–38

```
38 Возвращает {}
```

<a id="sym-98095"></a>

## USkeletalMeshModelingToolsGeometryFrustumSelection::USkeletalMeshModelingToolsGeometryFrustumSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryFrustumSelection.cpp, строка 11 · function

```
USkeletalMeshModelingToolsGeometryFrustumSelection::USkeletalMeshModelingToolsGeometryFrustumSelection()
```

AST · строки 11–25

```
13 Записывает в InteractionName значение TEXT("Skeletal Mesh Modeling Tools Geometry Frustum Selection")
14 Записывает в Groups значение { UE::Editor::ViewportInteractions::FrustumSelect }
16 Если (UViewportClickDragBehavior* ClickDragBehavior = ClickDragInputBehavior.Get())
18   Объявляет — using namespace UE::Editor::ViewportInteractions;
19   Вызывает ClickDragBehavior->SetBindings({ FButtonBinding(EKeys::LeftMouseButton).TriggersStart(), FButtonBinding(EKeys::LeftControl).Required(false), FButtonBinding(EKeys::LeftShift).Required(false) })
```

<a id="sym-98096"></a>

## USkeletalMeshModelingToolsGeometryFrustumSelection::BindSelectionManager

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryFrustumSelection.cpp, строка 27 · function

```
void USkeletalMeshModelingToolsGeometryFrustumSelection::BindSelectionManager(UGeometrySelectionManager * InSelectionManager)
```

Выполняет присваивание SelectionManager из InSelectionManager. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–30

```
29 Записывает в SelectionManager значение InSelectionManager
```

<a id="sym-98097"></a>

## USkeletalMeshModelingToolsGeometryFrustumSelection::CanBeginClickDragSequence

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryFrustumSelection.cpp, строка 32 · function

```
FInputRayHit USkeletalMeshModelingToolsGeometryFrustumSelection::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 32–40

```
34 Если (IsEnabled())
36   Возвращает Super::CanBeginClickDragSequence(PressPos)
39 Возвращает FInputRayHit()
```

<a id="sym-98098"></a>

## USkeletalMeshModelingToolsGeometryFrustumSelection::OnDragEnd

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryFrustumSelection.cpp, строка 42 · function

```
void USkeletalMeshModelingToolsGeometryFrustumSelection::OnDragEnd(const FInputDeviceRay & InReleasePos)
```

AST · строки 42–101

```
44 Записывает в End значение FVector(InReleasePos.ScreenPosition.X, InReleasePos.ScreenPosition.Y, 0)
46 Если (!EditorViewportClientProxy)
48   Завершает вызов без значения
51 Объявляет — FEditorViewportClient* const EditorViewportClient = GetEditorViewportClient();
52 Если (!EditorViewportClient)
54   Завершает вызов без значения
57 Объявляет — FViewport* Viewport = EditorViewportClient->Viewport;
58 Если (!Viewport)
60   Завершает вызов без значения
63 Объявляет — FEditorModeTools* ModeTools = EditorViewportClient->GetModeTools();
64 Если (!ModeTools)
66   Завершает вызов без значения
69 Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues(Viewport, EditorViewportClient->GetScene(), EditorViewportClient->EngineShowFlags) );
72 Объявляет — FSceneView* SceneView = EditorViewportClient->CalcSceneView(&ViewFamily);
75 Объявляет — FConvexVolume Frustum;
76 Объявляет — constexpr bool bUseBoxFrustum = true;
77 Объявляет — UE::EditorDragTools::FViewportFrustum ViewportFrustum(*EditorViewportClient, *SceneView, Start, End, bUseBoxFrustum);
78 Вызывает ViewportFrustum.Calculate(Frustum)
80 Если (SelectionManager.IsValid() && SelectionManager->HasActiveTargets() && SelectionManager->GetMeshTopologyMode() != UGeometrySelectionManager::EMeshTopologyMode::None)
84   Объявляет — UE::Geometry::FGeometrySelectionUpdateConfig UpdateConfig;
85   Записывает в UpdateConfig.ChangeType значение UE::Geometry::EGeometrySelectionChangeType::Replace
86   Если (FInputDeviceState::IsShiftKeyDown(InputState))
88     Записывает в UpdateConfig.ChangeType значение UE::Geometry::EGeometrySelectionChangeType::Add
90   Иначе
90     Если ( FInputDeviceState::IsCtrlKeyDown(InputState))
92       Записывает в UpdateConfig.ChangeType значение UE::Geometry::EGeometrySelectionChangeType::Remove
95   Объявляет — UE::Geometry::FGeometrySelectionUpdateResult Result;
96   Вызывает SelectionManager->UpdateSelectionViaConvex( Frustum, UpdateConfig, Result)
100 Вызывает UDragToolInteraction::OnDragEnd(InReleasePos)
```

<a id="sym-98099"></a>

## USkeletalMeshModelingToolsGeometryFrustumSelection::USkeletalMeshModelingToolsGeometryFrustumSelection

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryFrustumSelection.h, строка 16 · prototype

```
USkeletalMeshModelingToolsGeometryFrustumSelection::USkeletalMeshModelingToolsGeometryFrustumSelection()
```

[Разбор связанной реализации](symbols-0099.md#sym-98095)

<a id="sym-98100"></a>

## USkeletalMeshModelingToolsGeometryFrustumSelection::BindSelectionManager

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryFrustumSelection.h, строка 18 · prototype

```
void USkeletalMeshModelingToolsGeometryFrustumSelection::BindSelectionManager(UGeometrySelectionManager * InSelectionManager)
```

[Разбор связанной реализации](symbols-0099.md#sym-98096)

<a id="sym-98101"></a>

## USkeletalMeshModelingToolsGeometryFrustumSelection::CanBeginClickDragSequence

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryFrustumSelection.h, строка 20 · prototype

```
FInputRayHit USkeletalMeshModelingToolsGeometryFrustumSelection::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0099.md#sym-98097)

<a id="sym-98102"></a>

## USkeletalMeshModelingToolsGeometryFrustumSelection::OnDragEnd

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryFrustumSelection.h, строка 21 · prototype

```
void USkeletalMeshModelingToolsGeometryFrustumSelection::OnDragEnd(const FInputDeviceRay & InReleasePos)
```

[Разбор связанной реализации](symbols-0099.md#sym-98098)

<a id="sym-98103"></a>

## USkeletalMeshModelingToolsGeometryFrustumSelection::GetUnsupportedModes

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryFrustumSelection.h, строка 23 · function

```
TArray<FEditorModeID> USkeletalMeshModelingToolsGeometryFrustumSelection::GetUnsupportedModes() const
```

AST · строки 23–23

```
23 Возвращает {}
```

<a id="sym-98104"></a>

## USkeletalMeshModelingToolsGeometryHoverInteraction::USkeletalMeshModelingToolsGeometryHoverInteraction

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryHoverInteraction.cpp, строка 9 · function

```
USkeletalMeshModelingToolsGeometryHoverInteraction::USkeletalMeshModelingToolsGeometryHoverInteraction()
```

AST · строки 9–17

```
11 Записывает в InteractionName значение TEXT("Skeletal Mesh Modeling Tools Geometry Hover Interaction")
13 Записывает в HoverBehavior значение NewObject<UMouseHoverBehavior>()
14 Вызывает HoverBehavior->Initialize(this)
16 Вызывает RegisterInputBehavior(HoverBehavior)
```

<a id="sym-98105"></a>

## USkeletalMeshModelingToolsGeometryHoverInteraction::BindSelectionManager

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryHoverInteraction.cpp, строка 19 · function

```
void USkeletalMeshModelingToolsGeometryHoverInteraction::BindSelectionManager(UGeometrySelectionManager * InSelectionManager)
```

Выполняет присваивание SelectionManager из InSelectionManager. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в SelectionManager значение InSelectionManager
```

<a id="sym-98106"></a>

## USkeletalMeshModelingToolsGeometryHoverInteraction::BeginHoverSequenceHitTest

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryHoverInteraction.cpp, строка 24 · function

```
FInputRayHit USkeletalMeshModelingToolsGeometryHoverInteraction::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 24–34

```
26 Если (!IsEnabled())
28   Возвращает {}
31 Объявляет — FInputRayHit ActiveObjectHit = FInputRayHit();
32 Вызывает SelectionManager->RayHitTest(PressPos.WorldRay, ActiveObjectHit)
33 Возвращает ActiveObjectHit
```

<a id="sym-98107"></a>

## USkeletalMeshModelingToolsGeometryHoverInteraction::OnBeginHover

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryHoverInteraction.cpp, строка 37 · function

```
void USkeletalMeshModelingToolsGeometryHoverInteraction::OnBeginHover(const FInputDeviceRay & DevicePos)
```

Передаёт управление SelectionManager->UpdateSelectionPreviewViaRaycast с аргументами DevicePos.WorldRay. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает SelectionManager->UpdateSelectionPreviewViaRaycast(DevicePos.WorldRay)
```

<a id="sym-98108"></a>

## USkeletalMeshModelingToolsGeometryHoverInteraction::OnUpdateHover

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryHoverInteraction.cpp, строка 42 · function

```
bool USkeletalMeshModelingToolsGeometryHoverInteraction::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

Возвращает результат SelectionManager->UpdateSelectionPreviewViaRaycast с аргументами DevicePos.WorldRay. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает SelectionManager->UpdateSelectionPreviewViaRaycast(DevicePos.WorldRay)
```

<a id="sym-98109"></a>

## USkeletalMeshModelingToolsGeometryHoverInteraction::OnEndHover

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryHoverInteraction.cpp, строка 47 · function

```
void USkeletalMeshModelingToolsGeometryHoverInteraction::OnEndHover()
```

Передаёт управление SelectionManager->ClearSelectionPreview без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает SelectionManager->ClearSelectionPreview()
```

<a id="sym-98110"></a>

## USkeletalMeshModelingToolsGeometryHoverInteraction::USkeletalMeshModelingToolsGeometryHoverInteraction

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryHoverInteraction.h, строка 20 · prototype

```
USkeletalMeshModelingToolsGeometryHoverInteraction::USkeletalMeshModelingToolsGeometryHoverInteraction()
```

[Разбор связанной реализации](symbols-0099.md#sym-98104)

<a id="sym-98111"></a>

## USkeletalMeshModelingToolsGeometryHoverInteraction::BindSelectionManager

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryHoverInteraction.h, строка 22 · prototype

```
void USkeletalMeshModelingToolsGeometryHoverInteraction::BindSelectionManager(UGeometrySelectionManager * InSelectionManager)
```

[Разбор связанной реализации](symbols-0099.md#sym-98105)

<a id="sym-98112"></a>

## USkeletalMeshModelingToolsGeometryHoverInteraction::BeginHoverSequenceHitTest

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryHoverInteraction.h, строка 27 · prototype

```
FInputRayHit USkeletalMeshModelingToolsGeometryHoverInteraction::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-0099.md#sym-98106)

Комментарий исходника

```
Do hover hit-test
```

<a id="sym-98113"></a>

## USkeletalMeshModelingToolsGeometryHoverInteraction::OnBeginHover

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryHoverInteraction.h, строка 32 · prototype

```
void USkeletalMeshModelingToolsGeometryHoverInteraction::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0099.md#sym-98107)

Комментарий исходника

```
Initialize hover sequence at given position
```

<a id="sym-98114"></a>

## USkeletalMeshModelingToolsGeometryHoverInteraction::OnUpdateHover

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryHoverInteraction.h, строка 37 · prototype

```
bool USkeletalMeshModelingToolsGeometryHoverInteraction::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0099.md#sym-98108)

Комментарий исходника

```
Update active hover sequence with new input position
```

<a id="sym-98115"></a>

## USkeletalMeshModelingToolsGeometryHoverInteraction::OnEndHover

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometryHoverInteraction.h, строка 42 · prototype

```
void USkeletalMeshModelingToolsGeometryHoverInteraction::OnEndHover()
```

[Разбор связанной реализации](symbols-0099.md#sym-98109)

Комментарий исходника

```
Terminate active hover sequence
```

<a id="sym-98116"></a>

## USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometrySoftSelectRadiusDrag.cpp, строка 15 · function

```
USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction()
```

AST · строки 15–27

```
17 Записывает в InteractionName значение TEXT("Skeletal Mesh Modeling Tools Geometry Soft Select Radius Drag Interaction")
19 Объявляет — UViewportClickDragBehavior* MouseBehavior = NewObject<UViewportClickDragBehavior>();
20 Вызывает MouseBehavior->Initialize(this)
21 Вызывает MouseBehavior->SetBindings({ UE::Editor::ViewportInteractions::FButtonBinding(EKeys::LeftMouseButton).TriggersStart(), UE::Editor::ViewportInteractions::FButtonBinding(EKeys::B), })
26 Вызывает RegisterInputBehavior(MouseBehavior)
```

<a id="sym-98117"></a>

## USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::BindSelectionManager

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometrySoftSelectRadiusDrag.cpp, строка 29 · function

```
void USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::BindSelectionManager(UGeometrySelectionManager * InSelectionManager)
```

Выполняет присваивание SelectionManager из InSelectionManager. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–32

```
31 Записывает в SelectionManager значение InSelectionManager
```

<a id="sym-98118"></a>

## USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::Draw

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometrySoftSelectRadiusDrag.cpp, строка 34 · function

```
void USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::Draw(FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI)
```

AST · строки 34–91

```
36 Если (!ensure(InRenderAPI) || !ensure(InCanvas))
38   Завершает вызов без значения
41 Если (!IsDragging() || !EnumHasAnyFlags(InRenderAPI->GetViewInteractionState(), EViewInteractionState::Focused))
43   Завершает вызов без значения
46 Если (!SelectionManager->HasSelection())
48   Завершает вызов без значения
51 Объявляет — UE::Geometry::FFrame3d SelectionFrame;
52 Вызывает SelectionManager->GetSelectionWorldFrame(SelectionFrame)
54 Объявляет — double Radius = SelectionManager->GetSoftSelectionRadius();
56 Объявляет — const FSceneView* SceneView = InRenderAPI->GetSceneView();
57 Если (!SceneView)
59   Завершает вызов без значения
62 Объявляет — FVector2D OriginPixel;
63 Вызывает SceneView->WorldToPixel(SelectionFrame.Origin, OriginPixel)
64 Обновляет OriginPixel операцией /= с InCanvas->GetDPIScale()
66 Объявляет — FVector RadiusSamplePoint = SelectionFrame.Origin + SceneView->GetViewUp() * Radius;
67 Объявляет — FVector2D RadiusSamplePointPixel;
68 Вызывает SceneView->WorldToPixel(RadiusSamplePoint, RadiusSamplePointPixel)
69 Обновляет RadiusSamplePointPixel операцией /= с InCanvas->GetDPIScale()
71 Объявляет — double PixelRadius = FMath::Abs(RadiusSamplePointPixel.Y - OriginPixel.Y);
73 Объявляет — const int32 NumSides = FMath::Max(64, (int)PixelRadius / 25);
74 Объявляет — const double AngleDelta = 2.0 * UE_PI / NumSides;
75 Объявляет — const FVector2D AxisX(1., 0.);
76 Объявляет — const FVector2D AxisY(0., -1.);
77 Объявляет — FVector2D LastVertex = OriginPixel + AxisX * PixelRadius;
79 Цикл — for (int32 SideIndex = 0; SideIndex < NumSides; SideIndex++)
81   Объявляет — const double CurAngle = AngleDelta * (SideIndex + 1);
82   Объявляет — const FVector2D Vertex = OriginPixel + (AxisX * FMath::Cos(CurAngle) + AxisY * FMath::Sin(CurAngle)) * PixelRadius;
84   Объявляет — FCanvasLineItem LineItem{ FVector2D(LastVertex), FVector2D(Vertex) };
85   Вызывает LineItem.SetColor(FLinearColor::Green)
86   Вызывает InCanvas->DrawItem(LineItem)
88   Записывает в LastVertex значение Vertex
```

<a id="sym-98119"></a>

## USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::CanBeginClickDragSequence

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometrySoftSelectRadiusDrag.cpp, строка 93 · function

```
FInputRayHit USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 93–104

```
95 Если (IsEnabled())
97   Если (SelectionManager->HasSelection())
99     Возвращает FInputRayHit(TNumericLimits<float>::Max())
103 Возвращает FInputRayHit()
```

<a id="sym-98120"></a>

## USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::OnDragStart

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometrySoftSelectRadiusDrag.cpp, строка 106 · function

```
void USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::OnDragStart(const FInputDeviceRay & InPressPos)
```

AST · строки 106–124

```
108 Если (UViewportInteractionsBehaviorSource* BehaviorSource = GetViewportInteractionsBehaviorSource())
110   Вызывает BehaviorSource->SetMouseCursorOverride(EMouseCursor::Default)
113 Записывает в Start значение FVector(InPressPos.ScreenPosition.X, InPressPos.ScreenPosition.Y, 0)
114 Записывает в End значение Start
116 Вызывает SelectionManager->SetSoftSelectionEnabled(true)
117 Записывает в StartingRadius значение SelectionManager->GetSoftSelectionRadius()
119 Записывает в bIsDragging значение true
122 Вызывает OnActivateTool().Broadcast()
```

<a id="sym-98121"></a>

## USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::OnDrag

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometrySoftSelectRadiusDrag.cpp, строка 126 · function

```
void USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::OnDrag(const FDragArgs & InDrag)
```

AST · строки 126–155

```
128 Записывает в End значение FVector(InDrag.Ray.ScreenPosition.X, InDrag.Ray.ScreenPosition.Y, 0)
129 Объявляет — static double Multiplier = 1;
130 Объявляет — FEditorViewportClient* EditorViewportClient = GetEditorViewportClient();
132 Объявляет — FSceneViewFamilyContext ViewFamily( FSceneViewFamily::ConstructionValues(EditorViewportClient->Viewport, EditorViewportClient->GetScene(), EditorViewportClient->EngineShowFlags) .SetRealtimeUpdate(EditorViewportClient->IsRealtime()));
136 Объявляет — FSceneView* View = EditorViewportClient->CalcSceneView(&ViewFamily);
138 Объявляет — UE::Geometry::FFrame3d SelectionFrame;
139 Вызывает SelectionManager->GetSelectionWorldFrame(SelectionFrame)
141 Объявляет — double SampleRadius = 10;
143 Объявляет — FVector2D OriginPixel;
144 Вызывает View->WorldToPixel(SelectionFrame.Origin, OriginPixel)
146 Объявляет — FVector RadiusSamplePoint = SelectionFrame.Origin + View->GetViewUp() * SampleRadius;
147 Объявляет — FVector2D RadiusSamplePointPixel;
148 Вызывает View->WorldToPixel(RadiusSamplePoint, RadiusSamplePointPixel)
150 Объявляет — const double PixelRadius = FMath::Abs(RadiusSamplePointPixel.Y - OriginPixel.Y);
152 Объявляет — double CentimeterPerPixel = SampleRadius / PixelRadius;
154 Вызывает SelectionManager->SetSoftSelectionRadius(StartingRadius + (End.X - Start.X) * CentimeterPerPixel )
```

<a id="sym-98122"></a>

## USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::OnDragEnd

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometrySoftSelectRadiusDrag.cpp, строка 157 · function

```
void USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::OnDragEnd(const FInputDeviceRay & InReleasePos)
```

AST · строки 157–165

```
159 Если (SelectionManager->GetSoftSelectionRadius() == 0)
161   Вызывает SelectionManager->SetSoftSelectionEnabled(false)
164 Вызывает Super::OnDragEnd(InReleasePos)
```

<a id="sym-98123"></a>

## USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometrySoftSelectRadiusDrag.h, строка 18 · prototype

```
USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction()
```

[Разбор связанной реализации](symbols-0099.md#sym-98116)

<a id="sym-98124"></a>

## USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::BindSelectionManager

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometrySoftSelectRadiusDrag.h, строка 20 · prototype

```
void USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::BindSelectionManager(UGeometrySelectionManager * InSelectionManager)
```

[Разбор связанной реализации](symbols-0099.md#sym-98117)

<a id="sym-98125"></a>

## USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::Draw

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometrySoftSelectRadiusDrag.h, строка 22 · prototype

```
void USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::Draw(FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI)
```

[Разбор связанной реализации](symbols-0099.md#sym-98118)

<a id="sym-98126"></a>

## USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::CanBeginClickDragSequence

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometrySoftSelectRadiusDrag.h, строка 25 · prototype

```
FInputRayHit USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::CanBeginClickDragSequence(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-0099.md#sym-98119)

Комментарий исходника

```
~ Begin IViewportClickDragBehaviorTarget
```

<a id="sym-98127"></a>

## USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::OnDragStart

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometrySoftSelectRadiusDrag.h, строка 26 · prototype

```
void USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::OnDragStart(const FInputDeviceRay & InPressPos)
```

[Разбор связанной реализации](symbols-0099.md#sym-98120)

<a id="sym-98128"></a>

## USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::OnDrag

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometrySoftSelectRadiusDrag.h, строка 27 · prototype

```
void USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::OnDrag(const FDragArgs & InDrag)
```

[Разбор связанной реализации](symbols-0099.md#sym-98121)

<a id="sym-98129"></a>

## USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::OnDragEnd

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometrySoftSelectRadiusDrag.h, строка 28 · prototype

```
void USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::OnDragEnd(const FInputDeviceRay & InReleasePos)
```

[Разбор связанной реализации](symbols-0099.md#sym-98122)

<a id="sym-98130"></a>

## USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::GetUnsupportedModes

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/ViewportInteractions/SKMModelingToolsGeometrySoftSelectRadiusDrag.h, строка 32 · function

```
TArray<FEditorModeID> USkeletalMeshModelingToolsGeometrySoftSelectRadiusDragInteraction::GetUnsupportedModes() const
```

AST · строки 32–32

```
32 Возвращает {}
```

<a id="sym-98131"></a>

## UE::SkeletalMeshModelingTools::SSKMEnumPropertyComboBox::SLATE_BEGIN_ARGS

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Widgets/SSKMEnumPropertyComboBox.h, строка 19 · function

```
UE::SkeletalMeshModelingTools::SSKMEnumPropertyComboBox::SLATE_BEGIN_ARGS(SSKMEnumPropertyComboBox<TEnumType>)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-98132"></a>

## UE::SkeletalMeshModelingTools::SSKMEnumPropertyComboBox::SLATE_ATTRIBUTE

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Widgets/SSKMEnumPropertyComboBox.h, строка 23 · prototype

```
UE::SkeletalMeshModelingTools::SSKMEnumPropertyComboBox::SLATE_ATTRIBUTE(EVisibility,Visibility)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The visibility attribute for this widget
```

<a id="sym-98133"></a>

## UE::SkeletalMeshModelingTools::SSKMEnumPropertyComboBox::SLATE_ATTRIBUTE

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Widgets/SSKMEnumPropertyComboBox.h, строка 26 · prototype

```
UE::SkeletalMeshModelingTools::SSKMEnumPropertyComboBox::SLATE_ATTRIBUTE(bool,IsEnabled)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The enabled attribute for this widget. Only considered when the enum property handle is editable
```

<a id="sym-98134"></a>

## UE::SkeletalMeshModelingTools::SSKMEnumPropertyComboBox::SLATE_ARGUMENT

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Widgets/SSKMEnumPropertyComboBox.h, строка 29 · prototype

```
UE::SkeletalMeshModelingTools::SSKMEnumPropertyComboBox::SLATE_ARGUMENT(TSet<TEnumType>,ExcludedEnumerators)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Enumerators that should be excluded from the combo box
```

<a id="sym-98135"></a>

## UE::SkeletalMeshModelingTools::SSKMEnumPropertyComboBox::SLATE_END_ARGS

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Widgets/SSKMEnumPropertyComboBox.h, строка 31 · function

```
UE::SkeletalMeshModelingTools::SSKMEnumPropertyComboBox::SLATE_END_ARGS()
```

Границы Ctags · строки 31–96

```
36 Объявляет — const UEnum* Enum = StaticEnum<TEnumType>();
37 Если (!ensureMsgf(Enum, TEXT("Invalid enum type when trying to show an SSKMEnumComboBox in the SKM editor. Cannot display enum.")))
39   Завершает вызов без значения
42 Записывает в UnderlyingType значение [&InEnumPropertyHandle, this]() -> const FFieldClass* { if (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InEnumPropertyHandle->GetProperty())) { const FNumericProperty* UnderlyingTypeProperty = EnumProperty ? EnumProperty->GetUnderlyingProperty() : nullptr; return UnderlyingTypeProperty ? UnderlyingTypeProperty->GetClass() : nullptr; } else if (const FByteProperty* ByteProperty = CastField<FByteProperty>(InEnumPropertyHandle->GetProperty())) { return ByteProperty->GetClass(); } return nullptr; }()
55 Если (!ensureMsgf(UnderlyingType, TEXT("Unsupported enum type when trying to show an SSKMEnumComboBox in the SKM editor. Cannot display enum.")))
57   Завершает вызов без значения
60 Записывает в EnumPropertyHandle значение InEnumPropertyHandle
61 Записывает в IsEnabledAttribute значение InArgs._IsEnabled
63 Объявляет — TArray<int32> AvaialableValues;
64 Цикл — for (int32 EnumIndex = 0; EnumIndex < Enum->NumEnums() - 1; EnumIndex++)
66   Объявляет — const int32 EnumValue = Enum->GetValueByIndex(EnumIndex);
67   Если (!InArgs._ExcludedEnumerators.Contains(static_cast<TEnumType>(EnumValue)))
69     Объявляет — const int32 Value = static_cast<int32>(Enum->GetValueByIndex(EnumIndex));
70     Вызывает AvaialableValues.Add(Value)
74 Если (AvaialableValues.IsEmpty())
76   Завершает вызов без значения
79 Если (!AvaialableValues.Contains(GetValue()))
82   Вызывает SetValue(AvaialableValues[0], ESelectInfo::Direct)
85 Операция — ChildSlot [ SNew(SEnumComboBox, StaticEnum<TEnumType>()) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .TextStyle(FAppStyle::Get(), TEXT("SmallText")) .Visibility(InArgs._Visibility) .IsEnabled(this, &SSKMEnumPropertyComboBox::IsEnabled) .CurrentValue(this, &SSKMEnumPropertyComboBox::GetValue) .OnEnumSelectionChanged(this, &SSKMEnumPropertyComboBox::SetValue) .EnumValueSubset(AvaialableValues) ]
```

<a id="sym-98136"></a>

## UE::SkeletalMeshModelingTools::SSKMEnumPropertyComboBox::SLATE_END_ARGS::__anon51c5367e0102

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Widgets/SSKMEnumPropertyComboBox.h, строка 43 · function

```
const FFieldClass * UE::SkeletalMeshModelingTools::SSKMEnumPropertyComboBox::SLATE_END_ARGS::__anon51c5367e0102()
```

Лямбда AST · строки 43–54

```
42 Захват лямбды — [&InEnumPropertyHandle, this]
44 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InEnumPropertyHandle->GetProperty()))
46   Объявляет — const FNumericProperty* UnderlyingTypeProperty = EnumProperty ? EnumProperty->GetUnderlyingProperty() : nullptr;
47   Возвращает UnderlyingTypeProperty ? UnderlyingTypeProperty->GetClass() : nullptr
49 Иначе
49   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(InEnumPropertyHandle->GetProperty()))
51     Возвращает ByteProperty->GetClass()
53 Возвращает nullptr
```

<a id="sym-98137"></a>

## UE::SkeletalMeshModelingTools::SSKMEnumPropertyComboBox::IsEnabled

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Widgets/SSKMEnumPropertyComboBox.h, строка 100 · function

```
bool UE::SkeletalMeshModelingTools::SSKMEnumPropertyComboBox::IsEnabled() const
```

AST · строки 100–114

```
102 Если (!EnumPropertyHandle.IsValid() || !EnumPropertyHandle->IsEditable())
105   Возвращает false
108 Если (IsEnabledAttribute.IsSet())
110   Возвращает IsEnabledAttribute.Get()
113 Возвращает true
```

<a id="sym-98138"></a>

## UE::SkeletalMeshModelingTools::SSKMEnumPropertyComboBox::GetValue

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Widgets/SSKMEnumPropertyComboBox.h, строка 117 · function

```
int32 UE::SkeletalMeshModelingTools::SSKMEnumPropertyComboBox::GetValue() const
```

AST · строки 117–145

```
119 Если (EnumPropertyHandle.IsValid() && EnumPropertyHandle->IsValidHandle())
122   Если (UnderlyingType == FByteProperty::StaticClass())
124     Объявляет — uint8 Value;
125     Если (EnumPropertyHandle->GetValue(Value) == FPropertyAccess::Success)
127       Возвращает Value
130   Иначе
130     Если (UnderlyingType == FIntProperty::StaticClass())
132       Объявляет — int32 Value;
133       Если (EnumPropertyHandle->GetValue(Value) == FPropertyAccess::Success)
135         Возвращает Value
138     Иначе
140       Вызывает ensureMsgf(0, TEXT("Unsupported type"))
144 Возвращает 0
```

<a id="sym-98139"></a>

## UE::SkeletalMeshModelingTools::SSKMEnumPropertyComboBox::SetValue

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Widgets/SSKMEnumPropertyComboBox.h, строка 148 · function

```
void UE::SkeletalMeshModelingTools::SSKMEnumPropertyComboBox::SetValue(int32 EnumValue,ESelectInfo::Type SelectInfo)
```

AST · строки 148–170

```
150 Если (EnumPropertyHandle.IsValid() && EnumPropertyHandle->IsValidHandle())
153   Вызывает EnumPropertyHandle->NotifyPreChange()
155   Если (UnderlyingType == FByteProperty::StaticClass())
157     Вызывает EnumPropertyHandle->SetValue(static_cast<uint8>(EnumValue))
159   Иначе
159     Если (UnderlyingType == FIntProperty::StaticClass())
161       Вызывает EnumPropertyHandle->SetValue(EnumValue)
163     Иначе
165       Вызывает ensureMsgf(0, TEXT("Unsupported type"))
168   Вызывает EnumPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-98140"></a>

## SSkeletalMeshModelingToolsQuickAccessMenu::Construct

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Widgets/SSKMQuickAccessMenu.cpp, строка 7 · function

```
void SSkeletalMeshModelingToolsQuickAccessMenu::Construct(const FArguments & InArgs)
```

AST · строки 7–16

```
9 Объявляет — FMenuBuilder MenuBuilder(/*bShouldCloseWindowAfterMenuSelection=*/true, InArgs._CommandList);
10 Вызывает InArgs._OnPopulateMenu.ExecuteIfBound(MenuBuilder)
12 Операция — ChildSlot [ MenuBuilder.MakeWidget() ]
```

<a id="sym-98141"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Widgets/SSKMQuickAccessMenu.h, строка 12 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPopulateSKMQuickAccessMenu,FMenuBuilder &)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPopulateSKMQuickAccessMenu,FMenuBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-98142"></a>

## SSkeletalMeshModelingToolsQuickAccessMenu::SLATE_BEGIN_ARGS

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Widgets/SSKMQuickAccessMenu.h, строка 20 · function

```
SSkeletalMeshModelingToolsQuickAccessMenu::SLATE_BEGIN_ARGS(SSkeletalMeshModelingToolsQuickAccessMenu)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-98143"></a>

## SSkeletalMeshModelingToolsQuickAccessMenu::SLATE_ARGUMENT

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Private/Widgets/SSKMQuickAccessMenu.h, строка 22 · prototype

```
SSkeletalMeshModelingToolsQuickAccessMenu::SLATE_ARGUMENT(TSharedPtr<FUICommandList>,CommandList)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Should be the toolkit's command list so existing MapAction handlers fire when entries are clicked.
```

<a id="sym-98144"></a>

## ISkeletalMeshModelingModeToolExtension::~ISkeletalMeshModelingModeToolExtension

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Public/SkeletalMeshModelingModeToolExtensions.h, строка 18 · prototype

```
ISkeletalMeshModelingModeToolExtension::~ISkeletalMeshModelingModeToolExtension()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-98145"></a>

## ISkeletalMeshModelingModeToolExtension::GetModularFeatureName

Plugins/Animation/SkeletalMeshModelingTools/Source/SkeletalMeshModelingTools/Public/SkeletalMeshModelingModeToolExtensions.h, строка 20 · function

```
FName ISkeletalMeshModelingModeToolExtension::GetModularFeatureName()
```

AST · строки 20–24

```
22 Объявляет — static FName FeatureName( TEXT("SkeletalMeshModelingModeToolExtension") );
23 Возвращает FeatureName
```

<a id="sym-98146"></a>

## UE::TweeningUtils::Blend_ControlsToTween

Plugins/Animation/TweeningUtils/Source/TweeningUtils/Private/Math/KeyBlendingFunctions.cpp, строка 10 · function

```
double UE::TweeningUtils::Blend_ControlsToTween(double InBlendValue,const FVector2d & InBeforeBlendRange,const FVector2d & InAfterBlendRange)
```

AST · строки 10–16

```
13 Объявляет — const double NormalizedBlendValue = (InBlendValue + 1.0f) * 0.5f;
14 Объявляет — const double Value = InBeforeBlendRange.Y + (InAfterBlendRange.Y - InBeforeBlendRange.Y) * (NormalizedBlendValue);
15 Возвращает Value
```

<a id="sym-98147"></a>

## UE::TweeningUtils::Blend_PushPull

Plugins/Animation/TweeningUtils/Source/TweeningUtils/Private/Math/KeyBlendingFunctions.cpp, строка 18 · function

```
double UE::TweeningUtils::Blend_PushPull(double InBlendValue,const FVector2d & InBeforeBlendRange,const FVector2d & InCurrent,const FVector2d & InAfterBlendRange)
```

AST · строки 18–37

```
20 Если (FMath::IsNearlyEqual(InAfterBlendRange.X, InBeforeBlendRange.X))
22   Возвращает InCurrent.Y
24 Объявляет — const double T = (InCurrent.X - InBeforeBlendRange.X) / (InAfterBlendRange.X - InBeforeBlendRange.X);
25 Объявляет — const double ValueAtT = InBeforeBlendRange.Y + T * (InAfterBlendRange.Y - InBeforeBlendRange.Y);
26 Объявляет — double NewValue;
27 Если (InBlendValue < 0.0)
29   Записывает в NewValue значение InCurrent.Y + (-1.0 * InBlendValue) * (ValueAtT - InCurrent.Y)
31 Иначе
33   Объявляет — const double AmplifyValueAtT = InCurrent.Y + (InCurrent.Y - ValueAtT);
34   Записывает в NewValue значение InCurrent.Y + InBlendValue * (AmplifyValueAtT - InCurrent.Y)
36 Возвращает NewValue
```

<a id="sym-98148"></a>

## UE::TweeningUtils::Blend_Neighbor

Plugins/Animation/TweeningUtils/Source/TweeningUtils/Private/Math/KeyBlendingFunctions.cpp, строка 39 · function

```
double UE::TweeningUtils::Blend_Neighbor(double InBlendValue,const FVector2d & InBeforeBlendRange,const FVector2d & InCurrent,const FVector2d & InAfterBlendRange)
```

AST · строки 39–51

```
41 Объявляет — double NewValue = InCurrent.Y;
42 Если (InBlendValue < 0.0)
44   Записывает в NewValue значение InCurrent.Y + (-1.0 * InBlendValue) * (InBeforeBlendRange.Y - InCurrent.Y)
46 Иначе
48   Записывает в NewValue значение InCurrent.Y + InBlendValue * (InAfterBlendRange.Y - InCurrent.Y)
50 Возвращает NewValue
```

<a id="sym-98149"></a>

## UE::TweeningUtils::Blend_Relative

Plugins/Animation/TweeningUtils/Source/TweeningUtils/Private/Math/KeyBlendingFunctions.cpp, строка 53 · function

```
double UE::TweeningUtils::Blend_Relative(double InBlendValue,const FVector2d & InBeforeBlendRange,const FVector2d & InFirstBlended,const FVector2d & InCurrent,const FVector2d & InLastBlended,const FVector2d & InAfterBlendRange)
```

AST · строки 53–69

```
59 Объявляет — double NewValue = InCurrent.Y;
60 Если (InBlendValue < 0.0)
62   Записывает в NewValue значение InCurrent.Y + (-1.0 * InBlendValue) * (InBeforeBlendRange.Y - InFirstBlended.Y)
64 Иначе
66   Записывает в NewValue значение InCurrent.Y + InBlendValue * (InAfterBlendRange.Y - InLastBlended.Y)
68 Возвращает NewValue
```

<a id="sym-98150"></a>

## UE::TweeningUtils::Private::BlendToEase::SCurve

Plugins/Animation/TweeningUtils/Source/TweeningUtils/Private/Math/KeyBlendingFunctions.cpp, строка 88 · function

```
float UE::TweeningUtils::Private::BlendToEase::SCurve(float X,float Slope,float Width,float Height,float XShift,float YShift)
```

AST · строки 88–101

```
90 Если (X > (XShift + Width))
92   Возвращает (Height + YShift)
94 Если (X < XShift)
96   Возвращает YShift
99 Объявляет — const float Val = Height * (FMath::Pow((X - XShift), Slope) / (FMath::Pow(X - XShift, Slope) + FMath::Pow((Width - (X - XShift)), Slope))) + YShift;
100 Возвращает Val
```

<a id="sym-98151"></a>

## UE::TweeningUtils::Blend_Ease

Plugins/Animation/TweeningUtils/Source/TweeningUtils/Private/Math/KeyBlendingFunctions.cpp, строка 104 · function

```
double UE::TweeningUtils::Blend_Ease(double InBlendValue,const FVector2d & InBeforeBlendRange,const FVector2d & InCurrent,const FVector2d & InAfterBlendRange)
```

AST · строки 104–140

```
109 Если (FMath::IsNearlyEqual(InAfterBlendRange.X, InBeforeBlendRange.X))
111   Возвращает InCurrent.Y
113 Объявляет — const double Source = InCurrent.Y;
114 Объявляет — const double FullTimeDiff = InAfterBlendRange.X - InBeforeBlendRange.X;
115 Объявляет — const double X = InCurrent.X - InBeforeBlendRange.X;
116 Объявляет — const double Ratio = X / FullTimeDiff;
117 Объявляет — double Shift, Delta, Base;
118 Если (InBlendValue > 0)
120   Записывает в Shift значение -1.0
121   Записывает в Delta значение InAfterBlendRange.Y - Source
122   Записывает в Base значение Source
124 Иначе
126   Записывает в Shift значение 0.0
127   Записывает в Delta значение Source - InBeforeBlendRange.Y
128   Записывает в Base значение InBeforeBlendRange.Y
131 Объявляет — const float SlopeMultiplier = Private::BlendToEase::CVarEaseSlopeMultiplier.GetValueOnAnyThread();
132 Объявляет — const float SlopeExponent = Private::BlendToEase::CVarEaseSlopeExponent.GetValueOnAnyThread();
133 Объявляет — const double AbsValue = FMath::Abs(InBlendValue);
134 Объявляет — const double Slope = SlopeMultiplier * FMath::Pow(AbsValue, SlopeExponent);
136 Объявляет — const double EaseY = Private::BlendToEase::SCurve(Ratio, Slope, 2.0, 2.0, Shift, Shift);
137 Объявляет — const double NewValue = Base + (Delta * EaseY);
139 Возвращает NewValue
```

<a id="sym-98152"></a>

## UE::TweeningUtils::Blend_SmoothRough

Plugins/Animation/TweeningUtils/Source/TweeningUtils/Private/Math/KeyBlendingFunctions.cpp, строка 142 · function

```
double UE::TweeningUtils::Blend_SmoothRough(double InBlendValue,const FVector2d & InBeforeCurrent,const FVector2d & InCurrent,const FVector2d & InAfterCurrent)
```

AST · строки 142–156

```
144 Объявляет — const double PrevVal = InBeforeCurrent.Y;
145 Объявляет — const double CurVal = InCurrent.Y;
146 Объявляет — const double NextVal = InAfterCurrent.Y;
147 Объявляет — const double NewValue = (PrevVal * 0.25 + CurVal * 0.5 + NextVal * 0.25);
148 Если (InBlendValue < 0.0)
150   Возвращает InCurrent.Y + (-1.0 * InBlendValue) * (NewValue - InCurrent.Y)
152 Иначе
154   Возвращает InCurrent.Y + InBlendValue * (InCurrent.Y - NewValue)
```

<a id="sym-98153"></a>

## UE::TweeningUtils::Blend_OffsetTime

Plugins/Animation/TweeningUtils/Source/TweeningUtils/Private/Math/KeyBlendingFunctions.cpp, строка 158 · function

```
double UE::TweeningUtils::Blend_OffsetTime(double InBlendValue,const FVector2d & InCurrent,const FVector2d & InFirstBlended,const FVector2d & InLastBlended,const FVector2d & InBeforeBlendRange,const FVector2d & InAfterBlendRange,const TFunctionRef<double (double X)> & InEvaluate,bool bAllowExtrapolation)
```

AST · строки 158–198

```
166 Если (FMath::IsNearlyZero(InBlendValue))
168   Возвращает InCurrent.Y
172 Объявляет — const double Period = InLastBlended.X - InFirstBlended.X;
173 Объявляет — const double ShiftAmount = Period * InBlendValue;
174 Объявляет — const double ShiftedX = InCurrent.X - ShiftAmount;
176 Объявляет — const auto BlendEdge = [&ShiftedX](const FVector2d& Border, const FVector2d& BeyondBorder) { const double ExceedAmount = ShiftedX - Border.X; const double BlendEdgeToNext = BeyondBorder.X - Border.X; const double BlendValue = FMath::IsNearlyZero(BlendEdgeToNext) ? 1.0 : FMath::Min(1.0, ExceedAmount / (BlendEdgeToNext)); const double RemappedBlendValue = BlendValue * 2.0 - 1.0; // [0,1] to [-1, 1] return Blend_ControlsToTween(RemappedBlendValue, Border, BeyondBorder); };
188 Если (ShiftedX >= InLastBlended.X)
190   Возвращает bAllowExtrapolation ? InEvaluate(ShiftedX) : BlendEdge(InLastBlended, InAfterBlendRange)
192 Если (ShiftedX <= InFirstBlended.X)
194   Возвращает bAllowExtrapolation ? InEvaluate(ShiftedX) : BlendEdge(InFirstBlended, InBeforeBlendRange)
197 Возвращает InEvaluate(ShiftedX)
```

<a id="sym-98154"></a>

## UE::TweeningUtils::Blend_OffsetTime::__anon27868da00102

Plugins/Animation/TweeningUtils/Source/TweeningUtils/Private/Math/KeyBlendingFunctions.cpp, строка 177 · function

```
UE::TweeningUtils::Blend_OffsetTime::__anon27868da00102(const FVector2d& Border, const FVector2d& BeyondBorder)
```

Лямбда AST · строки 177–183

```
176 Захват лямбды — [&ShiftedX]
178 Объявляет — const double ExceedAmount = ShiftedX - Border.X;
179 Объявляет — const double BlendEdgeToNext = BeyondBorder.X - Border.X;
180 Объявляет — const double BlendValue = FMath::IsNearlyZero(BlendEdgeToNext) ? 1.0 : FMath::Min(1.0, ExceedAmount / (BlendEdgeToNext));
181 Объявляет — const double RemappedBlendValue = BlendValue * 2.0 - 1.0;
182 Возвращает Blend_ControlsToTween(RemappedBlendValue, Border, BeyondBorder)
```

<a id="sym-98155"></a>

## UE::TweeningUtils::FTweeningUtilsModule::StartupModule

Plugins/Animation/TweeningUtils/Source/TweeningUtils/Private/TweeningUtilsModule.cpp, строка 7 · function

```
void UE::TweeningUtils::FTweeningUtilsModule::StartupModule()
```

AST · строки 7–8

```
8 Пустое тело функции.
```

<a id="sym-98156"></a>

## UE::TweeningUtils::FTweeningUtilsModule::ShutdownModule

Plugins/Animation/TweeningUtils/Source/TweeningUtils/Private/TweeningUtilsModule.cpp, строка 10 · function

```
void UE::TweeningUtils::FTweeningUtilsModule::ShutdownModule()
```

AST · строки 10–11

```
11 Пустое тело функции.
```

<a id="sym-98157"></a>

## UE::TweeningUtils::FTweeningUtilsModule::StartupModule

Plugins/Animation/TweeningUtils/Source/TweeningUtils/Private/TweeningUtilsModule.h, строка 12 · prototype

```
void UE::TweeningUtils::FTweeningUtilsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0099.md#sym-98155)

<a id="sym-98158"></a>

## UE::TweeningUtils::FTweeningUtilsModule::ShutdownModule

Plugins/Animation/TweeningUtils/Source/TweeningUtils/Private/TweeningUtilsModule.h, строка 13 · prototype

```
void UE::TweeningUtils::FTweeningUtilsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0099.md#sym-98156)

<a id="sym-98159"></a>

## UE::TweeningUtils::Blend_ControlsToTween

Plugins/Animation/TweeningUtils/Source/TweeningUtils/Public/Math/KeyBlendingFunctions.h, строка 32 · prototype

```
double UE::TweeningUtils::Blend_ControlsToTween(double InBlendValue,const FVector2d & InBeforeBlendRange,const FVector2d & InAfterBlendRange)
```

[Разбор связанной реализации](symbols-0099.md#sym-98146)

Комментарий исходника

```
Blend values of -1 or 1 move all keys to be linearly interpolated between the heights of BeforeBlendRange or AfterBlendRange, respectively.
@return The new Y value that the current key should have.
```

<a id="sym-98160"></a>

## UE::TweeningUtils::Blend_PushPull

Plugins/Animation/TweeningUtils/Source/TweeningUtils/Public/Math/KeyBlendingFunctions.h, строка 38 · prototype

```
double UE::TweeningUtils::Blend_PushPull(double InBlendValue,const FVector2d & InBeforeBlendRange,const FVector2d & InCurrent,const FVector2d & InAfterBlendRange)
```

[Разбор связанной реализации](symbols-0099.md#sym-98147)

Комментарий исходника

```
Blend values of -1 or 1 flatten or exaggerates valleys and hills on the function, respectively.  
@return The new Y value that the current key should have.
```

<a id="sym-98161"></a>

## UE::TweeningUtils::Blend_Neighbor

Plugins/Animation/TweeningUtils/Source/TweeningUtils/Public/Math/KeyBlendingFunctions.h, строка 50 · prototype

```
double UE::TweeningUtils::Blend_Neighbor(double InBlendValue,const FVector2d & InBeforeBlendRange,const FVector2d & InCurrent,const FVector2d & InAfterBlendRange)
```

[Разбор связанной реализации](symbols-0099.md#sym-98148)

Комментарий исходника

```
Blend values of -1 or 1 gradually interpolate keys to the height of the BeforeBlendRange or AfterBlendRange, respectively, using linear interpolation.

Similar to Blend_Ease, which uses a S-curve instead.
Keys are moved up and down using linear interpolation - which comparatively moves much more suddenly.

@return The new Y value that the current key should have.
```

<a id="sym-98162"></a>

## UE::TweeningUtils::Blend_Relative

Plugins/Animation/TweeningUtils/Source/TweeningUtils/Public/Math/KeyBlendingFunctions.h, строка 60 · prototype

```
double UE::TweeningUtils::Blend_Relative(double InBlendValue,const FVector2d & InBeforeBlendRange,const FVector2d & InFirstBlended,const FVector2d & InCurrent,const FVector2d & InLastBlended,const FVector2d & InAfterBlendRange)
```

[Разбор связанной реализации](symbols-0099.md#sym-98149)

Комментарий исходника

```
Blend values of -1 or 1 uniformly shift all keys down or up such that the left-most or right-most keys match up with the
key before or after the blend range, respectively.

@return The new Y value that the current key should have.
```

<a id="sym-98163"></a>

## UE::TweeningUtils::Blend_Ease

Plugins/Animation/TweeningUtils/Source/TweeningUtils/Public/Math/KeyBlendingFunctions.h, строка 70 · prototype

```
double UE::TweeningUtils::Blend_Ease(double InBlendValue,const FVector2d & InBeforeBlendRange,const FVector2d & InCurrent,const FVector2d & InAfterBlendRange)
```

[Разбор связанной реализации](symbols-0099.md#sym-98151)

Комментарий исходника

```
Blend values of -1 or 1 gradually interpolate keys to the height of the BeforeBlendRange or AfterBlendRange, respectively, using a smooth S curve.
@return The new Y value that the current key should have.
```

<a id="sym-98164"></a>

## UE::TweeningUtils::Blend_SmoothRough

Plugins/Animation/TweeningUtils/Source/TweeningUtils/Public/Math/KeyBlendingFunctions.h, строка 79 · prototype

```
double UE::TweeningUtils::Blend_SmoothRough(double InBlendValue,const FVector2d & InBeforeCurrent,const FVector2d & InCurrent,const FVector2d & InAfterCurrent)
```

[Разбор связанной реализации](symbols-0099.md#sym-98152)

Комментарий исходника

```
Blend values of -1 or 1, push adjacent blended keys further together or apart, respectively. -1 averages keys out while 1 increases jumps.
Softens the curve or makes it harsh. Smooth is useful for softening noise, as found in mocap animations.
@return The new Y value that the current key should have.
```

<a id="sym-98165"></a>

## UE::TweeningUtils::Blend_OffsetTime

Plugins/Animation/TweeningUtils/Source/TweeningUtils/Public/Math/KeyBlendingFunctions.h, строка 105 · prototype

```
double UE::TweeningUtils::Blend_OffsetTime(double InBlendValue,const FVector2d & InCurrent,const FVector2d & InFirstBlended,const FVector2d & InLastBlended,const FVector2d & InBeforeBlendRange,const FVector2d & InAfterBlendRange,const TFunctionRef<double (double X)> & InEvaluate,bool bAllowExtrapolation=false)
```

[Разбор связанной реализации](symbols-0099.md#sym-98153)

Комментарий исходника

```
Effectively shifts the curve to the left and right without actually changing the keys' X values: the Y values are recomputed to achieve the shift.

Blend values of -1 or 1 shift the range a period to the left or right, respectively; the period is in (InFirstBlendedX, InLastBlendedX).
For example, imagine the keys formed a sin wave: a blend value of 0.5 would effectively make it cos wave.
Keys for which the X value would be shifted out of the blend range have their Y value clamped.

@param InBlendValue The blend value in [-1,1] that determines the shift amount (relative to InLastBlendedX - InFirstBlendedX).
@param InCurrent The value of the current key to blend
@param InFirstBlended The minimum of all keys being blended
@param InLastBlended The maximum X of all keys being blended
@param InBeforeBlendRange The value to return if the ShiftedX <= InFirstBlendedX.
Usually the X of the first key before the blended range; should be InFirstBlendedX if there is none. 
@param InAfterBlendRange The value to return if the InLastBlendedX <= ShiftedX.
Usually the X of the first key before the blended range; should be InLastBlendedX if there is none. 
@param InEvaluate Evaluates the function to shift; only needs to handle X in range InBlendInfo.FirstBlended <= X InBlendInfo.LastBlended.X,
unless bAllowExtrapolation is true, in which case it must handle any X value.
@param bAllowExtrapolation If true, InEvaluate is called for ShiftedX values outside the blended range instead of clamping to the edge.
Use this when the curve has cyclic extrapolation and InEvaluate already handles out-of-range X via the curve's infinity settings.

@return The new Y value that the current key should have.
```

<a id="sym-98166"></a>

## UE::TweeningUtilsEditor::ITweenModelContainer::IndexOf

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/ITweenModelContainer.cpp, строка 10 · function

```
int32 UE::TweeningUtilsEditor::ITweenModelContainer::IndexOf(const FTweenModel & InTweenModel) const
```

AST · строки 10–20

```
12 Цикл — for (int32 Index = 0; Index < NumModels(); ++Index)
14   Если (GetModel(Index) == &InTweenModel)
16     Возвращает Index
19 Возвращает INDEX_NONE
```

<a id="sym-98167"></a>

## UE::TweeningUtilsEditor::ITweenModelContainer::FindModelByIdentifier

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/ITweenModelContainer.cpp, строка 22 · function

```
FTweenModel * UE::TweeningUtilsEditor::ITweenModelContainer::FindModelByIdentifier(const FString & InIdentifier)
```

AST · строки 22–33

```
24 Цикл — for (int32 Index = 0; Index < NumModels(); ++Index)
26   Объявляет — FTweenModel* Function = GetModel(Index);
27   Если (Function && GetModelIdentifier(*Function) == InIdentifier)
29     Возвращает Function
32 Возвращает nullptr
```

<a id="sym-98168"></a>

## UE::TweeningUtilsEditor::FStaticBlendFunctionData::FStaticBlendFunctionData

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/KeyBlendingAbstraction.cpp, строка 29 · function

```
UE::TweeningUtilsEditor::FStaticBlendFunctionData::FStaticBlendFunctionData(EBlendFunction InType,TSharedPtr<FUICommandInfo> InCommand,FText InLabel,FText InAbbreviation,FText InDescription,FString InStringEncoding)
```

AST · строки 29–46

```
37 Инициализирует — : Type(InType) , Command(MoveTemp(InCommand)) , Label(MoveTemp(InLabel)) , Abbreviation(MoveTemp(InAbbreviation)) , Description(MoveTemp(InDescription)) , StringEncoding(MoveTemp(InStringEncoding)) , StyleBaseName(FString::Printf(TEXT("TweeningUtils.%s"), InCommand ? *InCommand->GetCommandName().ToString() : TEXT("")))
45 Вызывает check(InCommand.IsValid())
```

<a id="sym-98169"></a>

## UE::TweeningUtilsEditor::FStaticBlendFunctionData::GetUntintedIconForTweenFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/KeyBlendingAbstraction.cpp, строка 48 · function

```
const FSlateBrush * UE::TweeningUtilsEditor::FStaticBlendFunctionData::GetUntintedIconForTweenFunction() const
```

AST · строки 48–52

```
50 Объявляет — const FString StyleString = StyleBaseName + TEXT(".Icon");
51 Возвращает FTweeningUtilsStyle::Get().GetBrush(*StyleString)
```

<a id="sym-98170"></a>

## UE::TweeningUtilsEditor::FStaticBlendFunctionData::GetTintColorForTweenFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/KeyBlendingAbstraction.cpp, строка 54 · function

```
FLinearColor UE::TweeningUtilsEditor::FStaticBlendFunctionData::GetTintColorForTweenFunction() const
```

AST · строки 54–58

```
56 Объявляет — const FString StyleString = StyleBaseName + TEXT(".Color");
57 Возвращает FTweeningUtilsStyle::Get().GetColor(*StyleString)
```

<a id="sym-98171"></a>

## UE::TweeningUtilsEditor::GetFunctionData

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/KeyBlendingAbstraction.cpp, строка 61 · function

```
FStaticBlendFunctionData & UE::TweeningUtilsEditor::GetFunctionData(EBlendFunction InFunction)
```

Границы Ctags · строки 61–120

```
63 Операция — static_assert(static_cast<int32>(EBlendFunction::Num) == 7, "Extend this array");
64 Объявляет — constexpr int32 Num = static_cast<int32>(EBlendFunction::Num);
65 Объявляет — static FStaticBlendFunctionData Data[Num] = { FStaticBlendFunctionData( EBlendFunction::BlendNeighbor, FTweeningUtilsCommands::Get().SetTweenBlendNeighbor, LOCTEXT("BlendNeighbor.Label", "Blend Neighbor"), LOCTEXT("BlendNeighbour.Abbreviation", "BN"), LOCTEXT("BlendNeighbour.Description", "Blend to the next or previous values for selected keys."), TEXT("BlendNeighbour") ), FStaticBlendFunctionData( EBlendFunction::PushPull, FTweeningUtilsCommands::Get().SetTweenPushPull, LOCTEXT("PushPull.Label", "Push / Pull"), LOCTEXT("PushPull.Abbreviation", "PP"), LOCTEXT("PushPull.Description", "Push or pull the values to the interpolation between the previous and next keys"), TEXT("PushPull") ), FStaticBlendFunctionData( EBlendFunction::BlendEase, FTweeningUtilsCommands::Get().SetTweenBlendEase, LOCTEXT("BlendEase.Label", "Blend Ease"), LOCTEXT("BlendEase.Abbreviation", "BE"), LOCTEXT("BlendEase.Description", "Blend with an ease falloff to the next or previous value for selected keys"), TEXT("BlendEase") ), FStaticBlendFunctionData( EBlendFunction::ControlsToTween, FTweeningUtilsCommands::Get().SetControlsToTween, LOCTEXT("ControlsToTween.Label", "Tween"), LOCTEXT("ControlsToTween.Abbreviation", "TW"), LOCTEXT("ControlsToTween.Description", "Interpolates between the previous and next keys"), TEXT("Tween") ), FStaticBlendFunctionData( EBlendFunction::BlendRelative, FTweeningUtilsCommands::Get().SetTweenBlendRelative, LOCTEXT("BlendRelative.Label", "Move Relative"), LOCTEXT("BlendRelative.Abbreviation", "BR"), LOCTEXT("BlendRelative.Description", "Move relative to the next or previous value for selected keys"), TEXT("BlendRelative") ), FStaticBlendFunctionData( EBlendFunction::SmoothRough, FTweeningUtilsCommands::Get().SetTweenSmoothRough, LOCTEXT("SmoothRough.Label", "Smooth Rough"), LOCTEXT("SmoothRough.Abbreviation", "SR"), LOCTEXT("SmoothRough.Description", "Push adjacent blended keys further together or apart. Smooth is useful for softening noise, like in mocap animations."), TEXT("SmoothRough") ), FStaticBlendFunctionData( EBlendFunction::TimeOffset, FTweeningUtilsCommands::Get().SetTweenTimeOffset, LOCTEXT("TimeOffset.Label", "Time Offset"), LOCTEXT("TimeOffset.Abbreviation", "TO"), LOCTEXT("TimeOffset.Description", "Shifts the curve to the left / right by changing the keys' Y values and maintaining frame position."), TEXT("TimeOffset") ) };
118 Объявляет — const int32 Index = static_cast<int32>(InFunction);
119 Возвращает Data[Index]
```

<a id="sym-98172"></a>

## UE::TweeningUtilsEditor::BlendFunctionToString

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/KeyBlendingAbstraction.cpp, строка 122 · function

```
FString UE::TweeningUtilsEditor::BlendFunctionToString(EBlendFunction InFunction)
```

AST · строки 122–125

```
124 Возвращает GetFunctionData(InFunction).StringEncoding
```

<a id="sym-98173"></a>

## UE::TweeningUtilsEditor::LexBlendFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/KeyBlendingAbstraction.cpp, строка 127 · function

```
TOptional<EBlendFunction> UE::TweeningUtilsEditor::LexBlendFunction(const FString & InString)
```

AST · строки 127–138

```
129 Цикл — for (int32 FuncIndex = 0; FuncIndex < static_cast<int32>(EBlendFunction::Num); ++FuncIndex)
131   Объявляет — const EBlendFunction Function = static_cast<EBlendFunction>(FuncIndex);
132   Если (InString == GetFunctionData(Function).StringEncoding)
134     Возвращает Function
137 Возвращает {}
```

<a id="sym-98174"></a>

## UE::TweeningUtilsEditor::GetCommandForBlendFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/KeyBlendingAbstraction.cpp, строка 140 · function

```
TSharedPtr<FUICommandInfo> UE::TweeningUtilsEditor::GetCommandForBlendFunction(EBlendFunction InFunction)
```

AST · строки 140–145

```
142 Объявляет — const TSharedPtr<FUICommandInfo> Command = GetFunctionData(InFunction).Command.Pin();
143 Вызывает ensure(Command)
144 Возвращает Command
```

<a id="sym-98175"></a>

## UE::TweeningUtilsEditor::GetUntintedIconForTweenFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/KeyBlendingAbstraction.cpp, строка 147 · function

```
const FSlateBrush * UE::TweeningUtilsEditor::GetUntintedIconForTweenFunction(EBlendFunction InFunction)
```

AST · строки 147–150

```
149 Возвращает GetFunctionData(InFunction).GetUntintedIconForTweenFunction()
```

<a id="sym-98176"></a>

## UE::TweeningUtilsEditor::GetTintColorForTweenFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/KeyBlendingAbstraction.cpp, строка 152 · function

```
FLinearColor UE::TweeningUtilsEditor::GetTintColorForTweenFunction(EBlendFunction InFunction)
```

AST · строки 152–155

```
154 Возвращает GetFunctionData(InFunction).GetTintColorForTweenFunction()
```

<a id="sym-98177"></a>

## UE::TweeningUtilsEditor::GetLabelForBlendFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/KeyBlendingAbstraction.cpp, строка 157 · function

```
FText UE::TweeningUtilsEditor::GetLabelForBlendFunction(EBlendFunction InFunction)
```

AST · строки 157–160

```
159 Возвращает GetFunctionData(InFunction).Label
```

<a id="sym-98178"></a>

## UE::TweeningUtilsEditor::GetAbbreviationForBlendFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/KeyBlendingAbstraction.cpp, строка 162 · function

```
FText UE::TweeningUtilsEditor::GetAbbreviationForBlendFunction(EBlendFunction InFunction)
```

AST · строки 162–165

```
164 Возвращает GetFunctionData(InFunction).Abbreviation
```

<a id="sym-98179"></a>

## UE::TweeningUtilsEditor::GetDescriptionForBlendFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/KeyBlendingAbstraction.cpp, строка 167 · function

```
FText UE::TweeningUtilsEditor::GetDescriptionForBlendFunction(EBlendFunction InFunction)
```

AST · строки 167–170

```
169 Возвращает GetFunctionData(InFunction).Description
```

<a id="sym-98180"></a>

## UE::TweeningUtilsEditor::FTweenModelArray::ForEachModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/TweenModelArray.cpp, строка 12 · function

```
void UE::TweeningUtilsEditor::FTweenModelArray::ForEachModel(const TFunctionRef<void (FTweenModel &)> InConsumer) const
```

AST · строки 12–19

```
14 Перебор — for (const FTweenModelUIEntry& DisplayInfo : TweenModels)
16   Объявляет — const TUniquePtr<FTweenModel>& TweenModel = DisplayInfo.TweenModel;
17   Вызывает InConsumer(*TweenModel.Get())
```

<a id="sym-98181"></a>

## UE::TweeningUtilsEditor::FTweenModelArray::GetModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/TweenModelArray.cpp, строка 21 · function

```
FTweenModel * UE::TweeningUtilsEditor::FTweenModelArray::GetModel(int32 InIndex) const
```

AST · строки 21–24

```
23 Возвращает TweenModels[InIndex].TweenModel.Get()
```

<a id="sym-98182"></a>

## UE::TweeningUtilsEditor::FTweenModelArray::GetCommandForModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/TweenModelArray.cpp, строка 26 · function

```
TSharedPtr<FUICommandInfo> UE::TweeningUtilsEditor::FTweenModelArray::GetCommandForModel(const FTweenModel & InModel) const
```

AST · строки 26–30

```
28 Объявляет — const int32 Index = IndexOf(InModel);
29 Возвращает TweenModels.IsValidIndex(Index) ? TweenModels[Index].DisplayInfo.Command : nullptr
```

<a id="sym-98183"></a>

## UE::TweeningUtilsEditor::FTweenModelArray::GetIconForModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/TweenModelArray.cpp, строка 32 · function

```
const FSlateBrush * UE::TweeningUtilsEditor::FTweenModelArray::GetIconForModel(const FTweenModel & InModel) const
```

AST · строки 32–36

```
34 Объявляет — const int32 Index = IndexOf(InModel);
35 Возвращает TweenModels.IsValidIndex(Index) ? TweenModels[Index].DisplayInfo.Brush : nullptr
```

<a id="sym-98184"></a>

## UE::TweeningUtilsEditor::FTweenModelArray::GetColorForModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/TweenModelArray.cpp, строка 38 · function

```
FLinearColor UE::TweeningUtilsEditor::FTweenModelArray::GetColorForModel(const FTweenModel & InModel) const
```

AST · строки 38–42

```
40 Объявляет — const int32 Index = IndexOf(InModel);
41 Возвращает TweenModels.IsValidIndex(Index) ? TweenModels[Index].DisplayInfo.Color : FLinearColor::White
```

<a id="sym-98185"></a>

## UE::TweeningUtilsEditor::FTweenModelArray::GetLabelForModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/TweenModelArray.cpp, строка 44 · function

```
FText UE::TweeningUtilsEditor::FTweenModelArray::GetLabelForModel(const FTweenModel & InModel) const
```

AST · строки 44–48

```
46 Объявляет — const int32 Index = IndexOf(InModel);
47 Возвращает TweenModels.IsValidIndex(Index) ? TweenModels[Index].DisplayInfo.Label : FText::GetEmpty()
```

<a id="sym-98186"></a>

## UE::TweeningUtilsEditor::FTweenModelArray::GetToolTipForModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/TweenModelArray.cpp, строка 50 · function

```
FText UE::TweeningUtilsEditor::FTweenModelArray::GetToolTipForModel(const FTweenModel & InModel) const
```

AST · строки 50–54

```
52 Объявляет — const int32 Index = IndexOf(InModel);
53 Возвращает TweenModels.IsValidIndex(Index) ? TweenModels[Index].DisplayInfo.ToolTip : FText::GetEmpty()
```

<a id="sym-98187"></a>

## UE::TweeningUtilsEditor::FTweenModelArray::GetModelIdentifier

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Abstraction/TweenModelArray.cpp, строка 56 · function

```
FString UE::TweeningUtilsEditor::FTweenModelArray::GetModelIdentifier(const FTweenModel & InModel) const
```

AST · строки 56–60

```
58 Объявляет — const int32 Index = IndexOf(InModel);
59 Возвращает TweenModels.IsValidIndex(Index) ? TweenModels[Index].DisplayInfo.Identifier : FString()
```

<a id="sym-98188"></a>

## UE::TweeningUtilsEditor::GetIndex

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/ContiguousKeyMapping.cpp, строка 16 · function

```
TOptional<int32> UE::TweeningUtilsEditor::GetIndex(const TArray<FKeyPosition> & Keys,double Time)
```

AST · строки 16–38

```
18 Объявляет — const int32 Index = Algo::LowerBoundBy(Keys, Time, [](const FKeyPosition& Value) { return Value.InputValue; });
21 Если (Keys.IsValidIndex(Index))
23   Если (FMath::IsNearlyEqual(Keys[Index].InputValue, Time))
25     Возвращает Index
27   Если (((Index - 1) >= 0) && FMath::IsNearlyEqual(Keys[Index - 1].InputValue, Time))
29     Возвращает Index - 1
31   Если (((Index + 1) < Keys.Num()) && FMath::IsNearlyEqual(Keys[Index + 1].InputValue, Time))
33     Возвращает Index + 1
35   Возвращает Index
37 Возвращает {}
```

<a id="sym-98189"></a>

## UE::TweeningUtilsEditor::GetIndex::__anon8df253870102

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/ContiguousKeyMapping.cpp, строка 18 · function

```
UE::TweeningUtilsEditor::GetIndex::__anon8df253870102(const FKeyPosition& Value)
```

Лямбда AST · строки 18–18

```
18 Захват лямбды — []
18 Возвращает Value.InputValue
```

<a id="sym-98190"></a>

## UE::TweeningUtilsEditor::AppendKeyArray

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/ContiguousKeyMapping.cpp, строка 40 · function

```
void UE::TweeningUtilsEditor::AppendKeyArray(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId,TConstArrayView<FKeyHandle> KeysToBlend,TMap<FCurveModelID,FContiguousKeyMapping::FContiguousKeysArray> & OutKeyMap)
```

AST · строки 40–107

```
46 Если (const FCurveModel* Curve = InCurveEditor.FindCurve(InCurveId))
48   Объявляет — const TArray<FKeyHandle> AllKeyHandles = Curve->GetAllKeys();
50   Объявляет — TArray<FKeyPosition> AllKeyPositions;
51   Вызывает AllKeyPositions.SetNum(AllKeyHandles.Num())
52   Вызывает Curve->GetKeyPositions(AllKeyHandles, AllKeyPositions)
53   Объявляет — TArray<FVector2d> AllKeyPositionVectors;
54   Вызывает Algo::Transform(AllKeyPositions, AllKeyPositionVectors, [](const FKeyPosition& InKeyPostition) { return FVector2d{ InKeyPostition.InputValue, InKeyPostition.OutputValue }; })
60   Объявляет — TArray<FKeyPosition> KeyPositions;
61   Вызывает KeyPositions.SetNum(KeysToBlend.Num())
62   Вызывает Curve->GetKeyPositions(KeysToBlend, KeyPositions)
64   Объявляет — FContiguousKeyMapping::FContiguousKeysArray& KeyArray = OutKeyMap.Add( InCurveId, FContiguousKeyMapping::FContiguousKeysArray(AllKeyHandles, AllKeyPositionVectors) );
68   Объявляет — TArray<int32> SelectedIndices;
69   Цикл — for (int32 Index = 0; Index < KeyPositions.Num(); ++Index)
71     Объявляет — const TOptional<int32> AllKeysIndex = GetIndex(AllKeyPositions, KeyPositions[Index].InputValue);
72     Если (AllKeysIndex)
74       Вызывает SelectedIndices.Add(*AllKeysIndex)
77   Вызывает SelectedIndices.Sort()
79   Объявляет — TArray<int32> ContiguousKeyIndices;
80   Перебор — for(int32 AllKeysIndex: SelectedIndices)
82     Если (ContiguousKeyIndices.Num() > 0)
84       Если (ContiguousKeyIndices[ContiguousKeyIndices.Num() - 1] + 1 == AllKeysIndex)
86         Вызывает ContiguousKeyIndices.Add(AllKeysIndex)
88       Иначе
91         Вызывает KeyArray.AddBlendRange(ContiguousKeyIndices)
92         Вызывает ContiguousKeyIndices.Reset()
93         Вызывает ContiguousKeyIndices.Add(AllKeysIndex)
96     Иначе
98       Вызывает ContiguousKeyIndices.Add(AllKeysIndex)
101   Если (ContiguousKeyIndices.Num() > 0)
103     Вызывает KeyArray.AddBlendRange(ContiguousKeyIndices)
104     Вызывает ContiguousKeyIndices.Reset()
```

<a id="sym-98191"></a>

## UE::TweeningUtilsEditor::AppendKeyArray::__anon8df253870202

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/ContiguousKeyMapping.cpp, строка 55 · function

```
UE::TweeningUtilsEditor::AppendKeyArray::__anon8df253870202(const FKeyPosition& InKeyPostition)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — []
56 Возвращает FVector2d{ InKeyPostition.InputValue, InKeyPostition.OutputValue }
```

<a id="sym-98192"></a>

## UE::TweeningUtilsEditor::ComputeKeyMap

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/ContiguousKeyMapping.cpp, строка 109 · function

```
TMap<FCurveModelID,FContiguousKeyMapping::FContiguousKeysArray> UE::TweeningUtilsEditor::ComputeKeyMap(const FCurveEditor & InCurveEditor)
```

AST · строки 109–118

```
111 Объявляет — const TMap<FCurveModelID, FKeyHandleSet>& SelectionKeyMap = InCurveEditor.Selection.GetAll();
112 Объявляет — TMap<FCurveModelID, FContiguousKeyMapping::FContiguousKeysArray> KeyMap;
113 Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : SelectionKeyMap)
115   Вызывает AppendKeyArray(InCurveEditor, Pair.Key, Pair.Value.AsArray(), KeyMap)
117 Возвращает KeyMap
```

<a id="sym-98193"></a>

## UE::TweeningUtilsEditor::FBlendRangesData::AddBlendRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/ContiguousKeyMapping.cpp, строка 120 · function

```
void UE::TweeningUtilsEditor::FBlendRangesData::AddBlendRange(const TArray<int32> & InContiguousKeyIndices)
```

AST · строки 120–126

```
122 Если (AllKeyPositions.Num() > 0 && InContiguousKeyIndices.Num() > 0)
124   Вызывает KeysArray.Add(FContiguousKeys(AllKeyPositions, InContiguousKeyIndices))
```

<a id="sym-98194"></a>

## UE::TweeningUtilsEditor::FContiguousKeyMapping::FContiguousKeysArray::AddBlendRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/ContiguousKeyMapping.cpp, строка 128 · function

```
void UE::TweeningUtilsEditor::FContiguousKeyMapping::FContiguousKeysArray::AddBlendRange(const TArray<int32> & InContiguousKeyIndices)
```

Границы Ctags · строки 128–134

```
130 Если (AllKeyHandles.Num() > 0 && AllKeyPositions.Num() == AllKeyHandles.Num() && InContiguousKeyIndices.Num() > 0)
132   Вызывает KeysArray.Add(FContiguousKeys(AllKeyPositions, InContiguousKeyIndices))
```

<a id="sym-98195"></a>

## UE::TweeningUtilsEditor::FContiguousKeyMapping::FContiguousKeyMapping

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/ContiguousKeyMapping.cpp, строка 136 · function

```
UE::TweeningUtilsEditor::FContiguousKeyMapping::FContiguousKeyMapping(const FCurveEditor & InCurveEditor)
```

AST · строки 136–138

```
137 Инициализирует — : KeyMap(ComputeKeyMap(InCurveEditor))
138 Пустое тело функции.
```

<a id="sym-98196"></a>

## UE::TweeningUtilsEditor::FContiguousKeyMapping::Append

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/ContiguousKeyMapping.cpp, строка 140 · function

```
void UE::TweeningUtilsEditor::FContiguousKeyMapping::Append(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId,TConstArrayView<FKeyHandle> InKeysToBlend)
```

Передаёт управление AppendKeyArray с аргументами InCurveEditor, InCurveId, InKeysToBlend, KeyMap. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает AppendKeyArray(InCurveEditor, InCurveId, InKeysToBlend, KeyMap)
```

<a id="sym-98197"></a>

## UE::TweeningUtilsEditor::FCurveTimeOffsetTweenModel::FCurveTimeOffsetTweenModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Models/CurveTimeOffsetTweenModel.cpp, строка 12 · function

```
UE::TweeningUtilsEditor::FCurveTimeOffsetTweenModel::FCurveTimeOffsetTweenModel(TAttribute<TWeakPtr<FCurveEditor>> InWeakCurveEditor)
```

AST · строки 12–14

```
13 Инициализирует — : WeakCurveEditor(MoveTemp(InWeakCurveEditor))
14 Пустое тело функции.
```

<a id="sym-98198"></a>

## UE::TweeningUtilsEditor::FCurveTimeOffsetTweenModel::StartBlendOperation

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Models/CurveTimeOffsetTweenModel.cpp, строка 16 · function

```
void UE::TweeningUtilsEditor::FCurveTimeOffsetTweenModel::StartBlendOperation()
```

AST · строки 16–34

```
18 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Get().Pin();
19 Записывает в ContiguousKeySelection значение CurveEditor ? FContiguousKeyMapping(*CurveEditor) : FContiguousKeyMapping{}
21 Вызывает OriginalBlendedCurves.Empty(OriginalBlendedCurves.Num())
22 Перебор — for (const TPair<FCurveModelID, FContiguousKeyMapping::FContiguousKeysArray>& Pair : ContiguousKeySelection.KeyMap)
24   Объявляет — const FCurveModelID CurveId = Pair.Key;
25   Объявляет — const FCurveModel* Curve = CurveEditor->FindCurve(CurveId);
28   Объявляет — TUniquePtr<IBufferedCurveModel> BufferCurveCopy = Curve ? Curve->CreateBufferedCurveCopy() : nullptr;
29   Если (BufferCurveCopy)
31     Вызывает OriginalBlendedCurves.Add(CurveId, MoveTemp(BufferCurveCopy))
```

<a id="sym-98199"></a>

## UE::TweeningUtilsEditor::FCurveTimeOffsetTweenModel::StopBlendOperation

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Models/CurveTimeOffsetTweenModel.cpp, строка 36 · function

```
void UE::TweeningUtilsEditor::FCurveTimeOffsetTweenModel::StopBlendOperation()
```

AST · строки 36–40

```
38 Вызывает ContiguousKeySelection.KeyMap.Empty(ContiguousKeySelection.KeyMap.Num())
39 Вызывает OriginalBlendedCurves.Empty(OriginalBlendedCurves.Num())
```

<a id="sym-98200"></a>

## UE::TweeningUtilsEditor::FCurveTimeOffsetTweenModel::BlendValues

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Models/CurveTimeOffsetTweenModel.cpp, строка 42 · function

```
void UE::TweeningUtilsEditor::FCurveTimeOffsetTweenModel::BlendValues(float InNormalizedValue)
```

AST · строки 42–95

```
44 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Get().Pin();
45 Если (!CurveEditor)
47   Завершает вызов без значения
50 Объявляет — const float ScaledBlendValue = ScaleBlendValue(InNormalizedValue);
51 Вызывает TweeningUtilsEditor::BlendCurves_BySingleKey(*CurveEditor, ContiguousKeySelection, [this, ScaledBlendValue, &CurveEditor]( const FCurveModelID& CurveId, const FContiguousKeyMapping::FContiguousKeysArray& AllBlendedKeys, const FContiguousKeys& CurrentBlendRange, int32 Index ) { const FVector2d& CurrentKey = AllBlendedKeys.GetCurrent(CurrentBlendRange, Index); const double FallbackValue = CurrentKey.Y; const TUniquePtr<IBufferedCurveModel>* OriginalCurve = OriginalBlendedCurves.Find(CurveId); if (!OriginalCurve) { return FallbackValue; } const auto Evaluate = [&FallbackValue, &OriginalCurve](double X) { // Though it shouldn't fail normally, Evaluate can theoretically fail, in which case it does not write to OutputValue.
			// So, init OutputValue to a defined value.
			double OutputValue = FallbackValue;
			OriginalCurve->Get()->Evaluate(X, OutputValue);
			return OutputValue;
		};

		// For curves with cyclic extrapolation, allow the evaluate function to handle out-of-range X values
		// via the channel's infinity settings instead of clamping to the edge key value. bool bAllowExtrapolation = false; if (const FCurveModel* Curve = CurveEditor->FindCurve(CurveId)) { FCurveAttributes Attributes; Curve->GetCurveAttributes(Attributes); bAllowExtrapolation = (Attributes.HasPreExtrapolation() && (Attributes.GetPreExtrapolation() == RCCE_Cycle || Attributes.GetPreExtrapolation() == RCCE_CycleWithOffset)) || (Attributes.HasPostExtrapolation() && (Attributes.GetPostExtrapolation() == RCCE_Cycle || Attributes.GetPostExtrapolation() == RCCE_CycleWithOffset)); } return TweeningUtils::Blend_OffsetTime(ScaledBlendValue, CurrentKey, AllBlendedKeys.GetFirstInBlendRange(CurrentBlendRange), AllBlendedKeys.GetLastInBlendRange(CurrentBlendRange), AllBlendedKeys.GetBeforeBlendRange(CurrentBlendRange), AllBlendedKeys.GetAfterBlendRange(CurrentBlendRange), Evaluate, bAllowExtrapolation ); })
```

<a id="sym-98201"></a>

## UE::TweeningUtilsEditor::FCurveTimeOffsetTweenModel::BlendValues::__anoncaa00e640102

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Models/CurveTimeOffsetTweenModel.cpp, строка 57 · function

```
UE::TweeningUtilsEditor::FCurveTimeOffsetTweenModel::BlendValues::__anoncaa00e640102( const FCurveModelID& CurveId, const FContiguousKeyMapping::FContiguousKeysArray& AllBlendedKeys, const FContiguousKeys& CurrentBlendRange, int32 Index )
```

Лямбда AST · строки 57–94

```
52 Захват лямбды — [this, ScaledBlendValue, &CurveEditor]
58 Объявляет — const FVector2d& CurrentKey = AllBlendedKeys.GetCurrent(CurrentBlendRange, Index);
60 Объявляет — const double FallbackValue = CurrentKey.Y;
61 Объявляет — const TUniquePtr<IBufferedCurveModel>* OriginalCurve = OriginalBlendedCurves.Find(CurveId);
62 Если (!OriginalCurve)
64   Возвращает FallbackValue
67 Объявляет — const auto Evaluate = [&FallbackValue, &OriginalCurve](double X) { // Though it shouldn't fail normally, Evaluate can theoretically fail, in which case it does not write to OutputValue. // So, init OutputValue to a defined value. double OutputValue = FallbackValue; OriginalCurve->Get()->Evaluate(X, OutputValue); return OutputValue; };
78 Объявляет — bool bAllowExtrapolation = false;
79 Если (const FCurveModel* Curve = CurveEditor->FindCurve(CurveId))
81   Объявляет — FCurveAttributes Attributes;
82   Вызывает Curve->GetCurveAttributes(Attributes)
83   Записывает в bAllowExtrapolation значение (Attributes.HasPreExtrapolation() && (Attributes.GetPreExtrapolation() == RCCE_Cycle || Attributes.GetPreExtrapolation() == RCCE_CycleWithOffset)) || (Attributes.HasPostExtrapolation() && (Attributes.GetPostExtrapolation() == RCCE_Cycle || Attributes.GetPostExtrapolation() == RCCE_CycleWithOffset))
88 Возвращает TweeningUtils::Blend_OffsetTime(ScaledBlendValue, CurrentKey, AllBlendedKeys.GetFirstInBlendRange(CurrentBlendRange), AllBlendedKeys.GetLastInBlendRange(CurrentBlendRange), AllBlendedKeys.GetBeforeBlendRange(CurrentBlendRange), AllBlendedKeys.GetAfterBlendRange(CurrentBlendRange), Evaluate, bAllowExtrapolation )
```

<a id="sym-98202"></a>

## UE::TweeningUtilsEditor::FCurveTimeOffsetTweenModel::BlendValues::__anoncaa00e640102::__anoncaa00e640202

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Math/Models/CurveTimeOffsetTweenModel.cpp, строка 68 · function

```
UE::TweeningUtilsEditor::FCurveTimeOffsetTweenModel::BlendValues::__anoncaa00e640102::__anoncaa00e640202(double X)
```

Лямбда AST · строки 68–74

```
67 Захват лямбды — [&FallbackValue, &OriginalCurve]
71 Объявляет — double OutputValue = FallbackValue;
72 Вызывает OriginalCurve->Get()->Evaluate(X, OutputValue)
73 Возвращает OutputValue
```

<a id="sym-98203"></a>

## UE::TweeningUtilsEditor::Private::FCommandChordUpInputProcessor::IsDragCommandKeyUp

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Misc/CommandUtils.cpp, строка 20 · function

```
bool UE::TweeningUtilsEditor::Private::FCommandChordUpInputProcessor::IsDragCommandKeyUp(const FKeyEvent & InKeyEvent) const
```

AST · строки 20–32

```
22 Объявляет — bool bIsMovingSlider = false;
24 Цикл — for (uint32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
26   Объявляет — EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex>(i);
27   Объявляет — const FInputChord& Chord = *Command->GetActiveChord(ChordIndex);
28   Обновляет bIsMovingSlider операцией |= с Chord.IsValidChord() && InKeyEvent.GetKey() == Chord.Key
31 Возвращает bIsMovingSlider
```

<a id="sym-98204"></a>

## UE::TweeningUtilsEditor::Private::FCommandChordUpInputProcessor::FCommandChordUpInputProcessor

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Misc/CommandUtils.cpp, строка 36 · function

```
UE::TweeningUtilsEditor::Private::FCommandChordUpInputProcessor::FCommandChordUpInputProcessor(const TSharedRef<FUICommandInfo> & InCommand,FExecuteAction InAction)
```

AST · строки 36–39

```
37 Инициализирует — : Command(InCommand) , Action(MoveTemp(InAction))
39 Пустое тело функции.
```

<a id="sym-98205"></a>

## UE::TweeningUtilsEditor::Private::FCommandChordUpInputProcessor::HandleKeyUpEvent

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Misc/CommandUtils.cpp, строка 42 · function

```
bool UE::TweeningUtilsEditor::Private::FCommandChordUpInputProcessor::HandleKeyUpEvent(FSlateApplication &,const FKeyEvent & InKeyEvent)
```

AST · строки 42–53

```
44 Объявляет — const bool bStop = IsDragCommandKeyUp(InKeyEvent);
46 Если (bStop)
48   Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(SharedThis(this))
49   Вызывает Action.Execute()
52 Возвращает bStop
```

<a id="sym-98206"></a>

## UE::TweeningUtilsEditor::Private::FCommandChordUpInputProcessor::Tick

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Misc/CommandUtils.cpp, строка 55 · function

```
void UE::TweeningUtilsEditor::Private::FCommandChordUpInputProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-98207"></a>

## UE::TweeningUtilsEditor::Private::FAutoRegisterInputProcessor::FAutoRegisterInputProcessor

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Misc/CommandUtils.cpp, строка 64 · function

```
UE::TweeningUtilsEditor::Private::FAutoRegisterInputProcessor::FAutoRegisterInputProcessor(const TSharedRef<IInputProcessor> & InProcessor)
```

AST · строки 64–68

```
65 Инициализирует — : Processor(InProcessor)
67 Вызывает FSlateApplication::Get().RegisterInputPreProcessor(Processor)
```

<a id="sym-98208"></a>

## UE::TweeningUtilsEditor::Private::FAutoRegisterInputProcessor::~FAutoRegisterInputProcessor

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Misc/CommandUtils.cpp, строка 70 · function

```
UE::TweeningUtilsEditor::Private::FAutoRegisterInputProcessor::~FAutoRegisterInputProcessor()
```

AST · строки 70–74

```
73 Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(Processor)
```

<a id="sym-98209"></a>

## UE::TweeningUtilsEditor::ListenForCommandChordUp

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Misc/CommandUtils.cpp, строка 78 · function

```
TUniquePtr<FCommandChordUpListener> UE::TweeningUtilsEditor::ListenForCommandChordUp(const TSharedRef<FUICommandInfo> & InCommand,FExecuteAction InAction)
```

AST · строки 78–84

```
80 Объявляет — using namespace Private;
81 Возвращает MakeUnique<FAutoRegisterInputProcessor>( MakeShared<FCommandChordUpInputProcessor>(InCommand, InAction) )
```

<a id="sym-98210"></a>

## UE::TweeningUtilsEditor::ListenForCommandChordUp

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Misc/CommandUtils.cpp, строка 86 · function

```
TUniquePtr<FCommandChordUpListener> UE::TweeningUtilsEditor::ListenForCommandChordUp(const TSharedPtr<FUICommandInfo> & InCommand,FExecuteAction InAction)
```

AST · строки 86–89

```
88 Возвращает ListenForCommandChordUp(InCommand.ToSharedRef(), InAction)
```

<a id="sym-98211"></a>

## UE::TweeningUtilsEditor::FCommandChordUpListener::~FCommandChordUpListener

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Misc/CommandUtils.h, строка 13 · prototype

```
UE::TweeningUtilsEditor::FCommandChordUpListener::~FCommandChordUpListener()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-98212"></a>

## UE::TweeningUtilsEditor::ListenForCommandChordUp

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Misc/CommandUtils.h, строка 19 · prototype

```
TUniquePtr<FCommandChordUpListener> UE::TweeningUtilsEditor::ListenForCommandChordUp(const TSharedRef<FUICommandInfo> & InCommand,FExecuteAction InAction)
```

[Разбор связанной реализации](symbols-0099.md#sym-98209)

Комментарий исходника

```
Listens for the command chord going up as there is no built-in system for this.
@return Listener object. When it goes out of scope, the subscription is cleaned up.
```

<a id="sym-98213"></a>

## UE::TweeningUtilsEditor::ListenForCommandChordUp

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Misc/CommandUtils.h, строка 20 · prototype

```
TUniquePtr<FCommandChordUpListener> UE::TweeningUtilsEditor::ListenForCommandChordUp(const TSharedPtr<FUICommandInfo> & InCommand,FExecuteAction InAction)
```

[Разбор связанной реализации](symbols-0099.md#sym-98210)

<a id="sym-98214"></a>

## UTweeningToolsUserSettings::Get

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/TweeningToolsUserSettings.cpp, строка 9 · function

```
UTweeningToolsUserSettings * UTweeningToolsUserSettings::Get()
```

AST · строки 9–12

```
11 Возвращает GetMutableDefault<UTweeningToolsUserSettings>()
```

<a id="sym-98215"></a>

## UE::TweeningUtilsEditor::FTweeningUtilsCommands::FTweeningUtilsCommands

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/TweeningUtilsCommands.cpp, строка 13 · function

```
UE::TweeningUtilsEditor::FTweeningUtilsCommands::FTweeningUtilsCommands()
```

AST · строки 13–21

```
14 Инициализирует — : TCommands<FTweeningUtilsCommands> ( TEXT("TweeningUtils"), NSLOCTEXT("Contexts", "TweeningUtils", "Tweening"), NAME_None, FTweeningUtilsStyle::Get().GetStyleSetName() )
21 Пустое тело функции.
```

<a id="sym-98216"></a>

## UE::TweeningUtilsEditor::FTweeningUtilsCommands::RegisterCommands

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/TweeningUtilsCommands.cpp, строка 23 · function

```
void UE::TweeningUtilsEditor::FTweeningUtilsCommands::RegisterCommands()
```

AST · строки 23–44

```
25 Операция — static_assert(static_cast<int32>(EBlendFunction::Num) == 7, "Add a command here");
26 Вызывает UI_COMMAND(SetControlsToTween, "Tween ", "Interpolates between the previous and next keys", EUserInterfaceActionType::RadioButton, FInputChord() )
27 Вызывает UI_COMMAND(SetTweenPushPull, "Push / Pull", "Push or pull the values to the interpolation between the previous and next keys", EUserInterfaceActionType::RadioButton, FInputChord() )
28 Вызывает UI_COMMAND(SetTweenBlendNeighbor, "Blend Neighbor", "Blend to the next or previous values for selected keys", EUserInterfaceActionType::RadioButton, FInputChord() )
29 Вызывает UI_COMMAND(SetTweenBlendRelative, "Move Relative", "Move relative to the next or previous value for selected keys", EUserInterfaceActionType::RadioButton, FInputChord() )
30 Вызывает UI_COMMAND(SetTweenBlendEase, "Blend Ease", "Blend with an ease falloff to the next or previous value for selected keys", EUserInterfaceActionType::RadioButton, FInputChord() )
31 Вызывает UI_COMMAND(SetTweenSmoothRough, "Smooth / Rough", "Push adjacent blended keys further together or apart. Smooth is useful for softening noise, like in mocap animations.", EUserInterfaceActionType::RadioButton, FInputChord() )
32 Вызывает UI_COMMAND(SetTweenTimeOffset, "Time Offset", "Shifts the curve to the left / right by changing the keys' Y values and maintaining frame position.", EUserInterfaceActionType::RadioButton, FInputChord() )
33 Вызывает UI_COMMAND(ToggleOvershootMode, "Overshoot mode", "Overshoot extends the available range over 100%", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::U, EModifierKey::Control) )
35 Вызывает UI_COMMAND(DragAnimSliderTool, "Drag Anim Slider Tool", "Drag the anim slider", EUserInterfaceActionType::Button, FInputChord(EKeys::U))
36 Вызывает UI_COMMAND(ChangeAnimSliderTool, "Change Anim Slider Tool", "Go to the next blend function", EUserInterfaceActionType::Button, FInputChord(EKeys::U, EModifierKey::Shift))
38 Вызывает UI_COMMAND(SetSliderLeft, "Set Slider left (100%)", "Drag the anim slider 100% to the left", EUserInterfaceActionType::Button, FInputChord(EKeys::Home))
39 Вызывает UI_COMMAND(SetSliderRight, "Set Slider right (100%)", "Drag the anim slider 100% to the right", EUserInterfaceActionType::Button, FInputChord(EKeys::End))
40 Вызывает UI_COMMAND(SetSliderHalfLeft, "Set Slider half left (50%)", "Drag the anim slider 50% to the left", EUserInterfaceActionType::Button, FInputChord())
41 Вызывает UI_COMMAND(SetSliderHalfRight, "Set Slider half right (50%)", "Drag the anim slider 50% to the right", EUserInterfaceActionType::Button, FInputChord())
42 Вызывает UI_COMMAND(SetSliderQuarterLeft, "Set Slider quarter left (25%)", "Drag the anim slider 25% to the left", EUserInterfaceActionType::Button, FInputChord(EKeys::Home, EModifierKey::Shift))
43 Вызывает UI_COMMAND(SetSliderQuarterRight, "Set Slider quarter right (25%)", "Drag the anim slider 25% to the right", EUserInterfaceActionType::Button, FInputChord(EKeys::End, EModifierKey::Shift))
```

<a id="sym-98217"></a>

## UE::TweeningUtilsEditor::FTweeningUtilsEditorModule::StartupModule

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/TweeningUtilsEditorModule.cpp, строка 10 · function

```
void UE::TweeningUtilsEditor::FTweeningUtilsEditorModule::StartupModule()
```

AST · строки 10–14

```
12 Вызывает FTweeningUtilsCommands::Register()
13 Вызывает FTweeningUtilsStyle::Get()
```

<a id="sym-98218"></a>

## UE::TweeningUtilsEditor::FTweeningUtilsEditorModule::ShutdownModule

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/TweeningUtilsEditorModule.cpp, строка 16 · function

```
void UE::TweeningUtilsEditor::FTweeningUtilsEditorModule::ShutdownModule()
```

Передаёт управление FTweeningUtilsCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает FTweeningUtilsCommands::Unregister()
```

<a id="sym-98219"></a>

## UE::TweeningUtilsEditor::FTweeningUtilsEditorModule::StartupModule

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/TweeningUtilsEditorModule.h, строка 14 · prototype

```
void UE::TweeningUtilsEditor::FTweeningUtilsEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0099.md#sym-98217)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-98220"></a>

## UE::TweeningUtilsEditor::FTweeningUtilsEditorModule::ShutdownModule

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/TweeningUtilsEditorModule.h, строка 15 · prototype

```
void UE::TweeningUtilsEditor::FTweeningUtilsEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0099.md#sym-98218)

<a id="sym-98221"></a>

## UE::TweeningUtilsEditor::FTweeningUtilsStyle::Get

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/TweeningUtilsStyle.cpp, строка 12 · function

```
FTweeningUtilsStyle & UE::TweeningUtilsEditor::FTweeningUtilsStyle::Get()
```

Границы Ctags · строки 12–16

```
14 Объявляет — static FTweeningUtilsStyle Style;
15 Возвращает Style
```

<a id="sym-98222"></a>

## UE::TweeningUtilsEditor::FTweeningUtilsStyle::FTweeningUtilsStyle

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/TweeningUtilsStyle.cpp, строка 18 · function

```
UE::TweeningUtilsEditor::FTweeningUtilsStyle::FTweeningUtilsStyle()
```

AST · строки 18–71

```
19 Инициализирует — : FSlateStyleSet("TweeningUtilsStyle")
21 Объявляет — const FString PluginContentDir = FPaths::EnginePluginsDir() / TEXT("Animation") / TEXT("TweeningUtils") / TEXT("Resources");
22 Объявляет — const FString EngineEditorSlateDir = FPaths::EngineContentDir() / TEXT("Editor") / TEXT("Slate");
23 Вызывает SetContentRoot(PluginContentDir)
24 Вызывает SetCoreContentRoot(EngineEditorSlateDir)
26 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
29 Операция — static_assert(static_cast<int32>(EBlendFunction::Num) == 7, "Add a color here");
30 Объявляет — const FLinearColor ControlsToTweenTint(FColor(247, 216, 43));
31 Объявляет — const FLinearColor PushPullTint(FColor(95, 227, 103));
32 Объявляет — const FLinearColor BlendNeighborTint(FColor(187, 107, 240));
33 Объявляет — const FLinearColor BlendRelativeTint(FColor(134, 138, 253));
34 Объявляет — const FLinearColor BlendEaseTint(FColor(225, 102, 182));
35 Объявляет — const FLinearColor SmoothRoughTint(FColor(68,213, 191));
36 Объявляет — const FLinearColor TimeOffsetTint(FColor(254, 133, 57));
37 Вызывает Set("TweeningUtils.SetControlsToTween.Color", ControlsToTweenTint)
38 Вызывает Set("TweeningUtils.SetTweenPushPull.Color", PushPullTint)
39 Вызывает Set("TweeningUtils.SetTweenBlendNeighbor.Color", BlendNeighborTint)
40 Вызывает Set("TweeningUtils.SetTweenBlendRelative.Color", BlendRelativeTint)
41 Вызывает Set("TweeningUtils.SetTweenBlendEase.Color", BlendEaseTint)
42 Вызывает Set("TweeningUtils.SetTweenSmoothRough.Color", SmoothRoughTint)
43 Вызывает Set("TweeningUtils.SetTweenTimeOffset.Color", TimeOffsetTint)
47 Операция — static_assert(static_cast<int32>(EBlendFunction::Num) == 7, "Add command style");
48 Вызывает Set("TweeningUtils.SetControlsToTween", new IMAGE_BRUSH_SVG("Icons/CurveTween_16", Icon20x20, ControlsToTweenTint))
49 Вызывает Set("TweeningUtils.SetTweenPushPull", new IMAGE_BRUSH_SVG("Icons/CurvePushPull_16", Icon20x20, PushPullTint))
50 Вызывает Set("TweeningUtils.SetTweenBlendNeighbor", new IMAGE_BRUSH_SVG("Icons/CurveBlendNeighbor_16", Icon20x20, BlendNeighborTint))
51 Вызывает Set("TweeningUtils.SetTweenBlendRelative", new IMAGE_BRUSH_SVG("Icons/CurveMoveRelative_16", Icon20x20, BlendRelativeTint))
52 Вызывает Set("TweeningUtils.SetTweenBlendEase", new IMAGE_BRUSH_SVG("Icons/CurveBlendEase_16", Icon20x20, BlendEaseTint))
53 Вызывает Set("TweeningUtils.SetTweenSmoothRough", new IMAGE_BRUSH_SVG("Icons/CurveSmoothRough_16", Icon20x20, SmoothRoughTint))
54 Вызывает Set("TweeningUtils.SetTweenTimeOffset", new IMAGE_BRUSH_SVG("Icons/CurveTimeOffset_16", Icon20x20, TimeOffsetTint))
55 Вызывает Set("TweeningUtils.ToggleOvershootMode", new IMAGE_BRUSH_SVG("Icons/SliderOvershoot_20", Icon20x20))
58 Операция — static_assert(static_cast<int32>(EBlendFunction::Num) == 7, "Add untinted icon here");
59 Вызывает Set("TweeningUtils.SetControlsToTween.Icon", new IMAGE_BRUSH_SVG("Icons/CurveTween_16", Icon20x20))
60 Вызывает Set("TweeningUtils.SetTweenPushPull.Icon", new IMAGE_BRUSH_SVG("Icons/CurvePushPull_16", Icon20x20))
61 Вызывает Set("TweeningUtils.SetTweenBlendNeighbor.Icon", new IMAGE_BRUSH_SVG("Icons/CurveBlendNeighbor_16", Icon20x20))
62 Вызывает Set("TweeningUtils.SetTweenBlendRelative.Icon", new IMAGE_BRUSH_SVG("Icons/CurveMoveRelative_16", Icon20x20))
63 Вызывает Set("TweeningUtils.SetTweenBlendEase.Icon", new IMAGE_BRUSH_SVG("Icons/CurveBlendEase_16", Icon20x20))
64 Вызывает Set("TweeningUtils.SetTweenSmoothRough.Icon", new IMAGE_BRUSH_SVG("Icons/CurveSmoothRough_16", Icon20x20))
65 Вызывает Set("TweeningUtils.SetTweenTimeOffset.Icon", new IMAGE_BRUSH_SVG("Icons/CurveTimeOffset_16", Icon20x20))
68 Вызывает Set("TweenSlider", FTweenSliderStyle())
70 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-98223"></a>

## UE::TweeningUtilsEditor::FTweeningUtilsStyle::~FTweeningUtilsStyle

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/TweeningUtilsStyle.cpp, строка 73 · function

```
UE::TweeningUtilsEditor::FTweeningUtilsStyle::~FTweeningUtilsStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-98224"></a>

## UE::TweeningUtilsEditor::FTweeningUtilsStyle::Get

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/TweeningUtilsStyle.h, строка 15 · prototype

```
FTweeningUtilsStyle & UE::TweeningUtilsEditor::FTweeningUtilsStyle::Get()
```

[Разбор связанной реализации](symbols-0099.md#sym-98221)

<a id="sym-98225"></a>

## UE::TweeningUtilsEditor::FTweeningUtilsStyle::FTweeningUtilsStyle

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/TweeningUtilsStyle.h, строка 17 · prototype

```
UE::TweeningUtilsEditor::FTweeningUtilsStyle::FTweeningUtilsStyle()
```

[Разбор связанной реализации](symbols-0099.md#sym-98222)

<a id="sym-98226"></a>

## UE::TweeningUtilsEditor::FCycleFunctionController::FCycleFunctionController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/CycleFunctionController.cpp, строка 12 · function

```
UE::TweeningUtilsEditor::FCycleFunctionController::FCycleFunctionController(TAttribute<const FTweenModel * > InCurrentTweenModelAttr,const TSharedRef<ITweenModelContainer> & InTweenModelContainer,FHandleTweenChange InHandleTweenChange,const TSharedRef<FUICommandList> & InCommandList,TSharedPtr<FUICommandInfo> InCycleCommand)
```

AST · строки 12–28

```
19 Инициализирует — : CurrentTweenModelAttr(MoveTemp(InCurrentTweenModelAttr)) , TweenModelContainer(InTweenModelContainer) , HandleTweenChangeDelegate(MoveTemp(InHandleTweenChange)) , CommandList(InCommandList) , CycleCommand(MoveTemp(InCycleCommand))
25 Вызывает check(CurrentTweenModelAttr.IsSet() || CurrentTweenModelAttr.IsBound())
26 Вызывает check(CycleCommand)
27 Вызывает CommandList->MapAction(CycleCommand, FExecuteAction::CreateRaw(this, &FCycleFunctionController::CycleToNextFunction))
```

<a id="sym-98227"></a>

## UE::TweeningUtilsEditor::FCycleFunctionController::FCycleFunctionController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/CycleFunctionController.cpp, строка 30 · function

```
UE::TweeningUtilsEditor::FCycleFunctionController::FCycleFunctionController(TAttribute<const FTweenModel * > InCurrentTweenModelAttr,const TSharedRef<ITweenModelContainer> & InTweenModelContainer,FHandleTweenChange InHandleTweenChange,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 30–40

```
36 Инициализирует — : FCycleFunctionController( MoveTemp(InCurrentTweenModelAttr), InTweenModelContainer, MoveTemp(InHandleTweenChange), InCommandList, FTweeningUtilsCommands::Get().ChangeAnimSliderTool )
40 Пустое тело функции.
```

<a id="sym-98228"></a>

## UE::TweeningUtilsEditor::FCycleFunctionController::~FCycleFunctionController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/CycleFunctionController.cpp, строка 42 · function

```
UE::TweeningUtilsEditor::FCycleFunctionController::~FCycleFunctionController()
```

Передаёт управление CommandList->UnmapAction с аргументами CycleCommand. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает CommandList->UnmapAction(CycleCommand)
```

<a id="sym-98229"></a>

## UE::TweeningUtilsEditor::FCycleFunctionController::CycleToNextFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/CycleFunctionController.cpp, строка 47 · function

```
void UE::TweeningUtilsEditor::FCycleFunctionController::CycleToNextFunction() const
```

AST · строки 47–56

```
49 Объявляет — const int32 Index = TweenModelContainer->IndexOf(*CurrentTweenModelAttr.Get());
50 Если (ensure(TweenModelContainer->IsValidIndex(Index)))
52   Объявляет — const int32 NextIndex = TweenModelContainer->IsValidIndex(Index + 1) ? Index + 1 : 0;
53   Вызывает HandleTweenChangeDelegate.Execute(*TweenModelContainer->GetModel(NextIndex))
54   Вызывает OnFunctionCycleCommandInvokedDelegate.Broadcast()
```

<a id="sym-98230"></a>

## UE::TweeningUtilsEditor::FMouseSlidingInputProcessor::IsDragCommandKeyUp

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MouseSlidingController.cpp, строка 42 · function

```
bool UE::TweeningUtilsEditor::FMouseSlidingInputProcessor::IsDragCommandKeyUp(const FKeyEvent & InKeyEvent) const
```

AST · строки 42–54

```
44 Объявляет — bool bIsMovingSlider = false;
46 Цикл — for (uint32 i = 0; i < static_cast<uint8>(EMultipleKeyBindingIndex::NumChords); ++i)
48   Объявляет — EMultipleKeyBindingIndex ChordIndex = static_cast<EMultipleKeyBindingIndex>(i);
49   Объявляет — const FInputChord& Chord = *Owner.DragSliderCommand->GetActiveChord(ChordIndex);
50   Обновляет bIsMovingSlider операцией |= с Chord.IsValidChord() && InKeyEvent.GetKey() == Chord.Key
53 Возвращает bIsMovingSlider
```

<a id="sym-98231"></a>

## UE::TweeningUtilsEditor::FMouseSlidingInputProcessor::FMouseSlidingInputProcessor

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MouseSlidingController.cpp, строка 58 · function

```
UE::TweeningUtilsEditor::FMouseSlidingInputProcessor::FMouseSlidingInputProcessor(FMouseSlidingController & InOwner UE_LIFETIMEBOUND)
```

Границы Ctags · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-98232"></a>

## UE::TweeningUtilsEditor::FMouseSlidingInputProcessor::HandleKeyUpEvent

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MouseSlidingController.cpp, строка 61 · function

```
bool UE::TweeningUtilsEditor::FMouseSlidingInputProcessor::HandleKeyUpEvent(FSlateApplication &,const FKeyEvent & InKeyEvent)
```

AST · строки 61–65

```
63 Обновляет bHasStopped операцией |= с IsDragCommandKeyUp(InKeyEvent)
64 Возвращает true
```

<a id="sym-98233"></a>

## UE::TweeningUtilsEditor::FMouseSlidingInputProcessor::HandleMouseButtonDownEvent

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MouseSlidingController.cpp, строка 67 · function

```
bool UE::TweeningUtilsEditor::FMouseSlidingInputProcessor::HandleMouseButtonDownEvent(FSlateApplication & SlateApp,const FPointerEvent & InMouseEvent)
```

AST · строки 67–75

```
69 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
71   Записывает в bIsLeftMouseButtonDown значение true
72   Возвращает true
74 Возвращает false
```

<a id="sym-98234"></a>

## UE::TweeningUtilsEditor::FMouseSlidingInputProcessor::HandleMouseButtonUpEvent

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MouseSlidingController.cpp, строка 76 · function

```
bool UE::TweeningUtilsEditor::FMouseSlidingInputProcessor::HandleMouseButtonUpEvent(FSlateApplication & SlateApp,const FPointerEvent & InMouseEvent)
```

AST · строки 76–84

```
78 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
80   Записывает в bIsLeftMouseButtonDown значение false
81   Возвращает true
83 Возвращает false
```

<a id="sym-98235"></a>

## UE::TweeningUtilsEditor::FMouseSlidingInputProcessor::HandleMouseMoveEvent

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MouseSlidingController.cpp, строка 86 · function

```
bool UE::TweeningUtilsEditor::FMouseSlidingInputProcessor::HandleMouseMoveEvent(FSlateApplication &,const FPointerEvent & MouseEvent)
```

AST · строки 86–91

```
88 Записывает в LastMouse значение MouseEvent.GetScreenSpacePosition()
90 Возвращает bIsLeftMouseButtonDown
```

<a id="sym-98236"></a>

## UE::TweeningUtilsEditor::FMouseSlidingInputProcessor::Tick

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MouseSlidingController.cpp, строка 93 · function

```
void UE::TweeningUtilsEditor::FMouseSlidingInputProcessor::Tick(const float,FSlateApplication &,TSharedRef<ICursor> InCursor)
```

AST · строки 93–120

```
95 Если (bHasStopped)
97   Вызывает Owner.StopListeningForMouseEvents(*InCursor)
98   Завершает вызов без значения
101 Если (!bIsLeftMouseButtonDown && Owner.SlidingState->IsSliding())
103   Вызывает Owner.StopSliding(*InCursor)
104   Завершает вызов без значения
107 Если (!LastMouse || !bIsLeftMouseButtonDown)
109   Завершает вызов без значения
112 Объявляет — const FVector2D Mouse = *LastMouse;
113 Вызывает LastMouse.Reset()
115 Если (bIsLeftMouseButtonDown && !Owner.SlidingState->IsSliding())
117   Вызывает Owner.StartSliding(Mouse, *InCursor)
119 Вызывает Owner.UpdateSliding(Mouse)
```

<a id="sym-98237"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::FMouseSlidingController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MouseSlidingController.cpp, строка 124 · function

```
UE::TweeningUtilsEditor::FMouseSlidingController::FMouseSlidingController(TAttribute<float> InMaxSlideWidthAttr,const TSharedRef<FUICommandList> & InCommandList,TSharedPtr<FUICommandInfo> InDragSliderCommand)
```

AST · строки 124–136

```
129 Инициализирует — : MaxSlideWidthAttr(MoveTemp(InMaxSlideWidthAttr)) , CommandList(InCommandList) , DragSliderCommand(MoveTemp(InDragSliderCommand))
133 Вызывает check(InMaxSlideWidthAttr.IsSet() || InMaxSlideWidthAttr.IsBound())
134 Вызывает check(DragSliderCommand)
135 Вызывает BindCommand()
```

<a id="sym-98238"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::~FMouseSlidingController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MouseSlidingController.cpp, строка 138 · function

```
UE::TweeningUtilsEditor::FMouseSlidingController::~FMouseSlidingController()
```

AST · строки 138–142

```
140 Вызывает SlidingState.Reset()
141 Вызывает UnbindCommand()
```

<a id="sym-98239"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::BindCommand

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MouseSlidingController.cpp, строка 144 · function

```
void UE::TweeningUtilsEditor::FMouseSlidingController::BindCommand()
```

AST · строки 144–152

```
146 Если (!CommandList->IsActionMapped(DragSliderCommand))
148   Вызывает CommandList->MapAction( DragSliderCommand, FExecuteAction::CreateRaw(this, &FMouseSlidingController::StartListeningForMouseEvents) )
```

<a id="sym-98240"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::UnbindCommand

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MouseSlidingController.cpp, строка 154 · function

```
void UE::TweeningUtilsEditor::FMouseSlidingController::UnbindCommand() const
```

AST · строки 154–160

```
156 Если (CommandList->IsActionMapped(DragSliderCommand))
158   Вызывает CommandList->UnmapAction(DragSliderCommand)
```

<a id="sym-98241"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::FSlidingState::FSlidingState

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MouseSlidingController.cpp, строка 162 · function

```
UE::TweeningUtilsEditor::FMouseSlidingController::FSlidingState::FSlidingState(FMouseSlidingController & InOwner)
```

Границы Ctags · строки 162–166

```
165 Вызывает FSlateApplication::Get().RegisterInputPreProcessor(InputProcessor)
```

<a id="sym-98242"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::FSlidingState::~FSlidingState

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MouseSlidingController.cpp, строка 168 · function

```
UE::TweeningUtilsEditor::FMouseSlidingController::FSlidingState::~FSlidingState()
```

Границы Ctags · строки 168–171

```
170 Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(InputProcessor)
```

<a id="sym-98243"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::StartListeningForMouseEvents

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MouseSlidingController.cpp, строка 173 · function

```
void UE::TweeningUtilsEditor::FMouseSlidingController::StartListeningForMouseEvents()
```

AST · строки 173–187

```
177 Объявляет — const bool bIsLeftMouseButtonDown = FSlateApplication::Get().GetPressedMouseButtons().Contains(EKeys::LeftMouseButton);
178 Если (bIsLeftMouseButtonDown)
180   Завершает вызов без значения
183 Если (!SlidingState)
185   Вызывает SlidingState.Emplace(*this)
```

<a id="sym-98244"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::StopListeningForMouseEvents

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MouseSlidingController.cpp, строка 189 · function

```
void UE::TweeningUtilsEditor::FMouseSlidingController::StopListeningForMouseEvents(ICursor & InCursor)
```

AST · строки 189–203

```
191 Если (!SlidingState)
193   Завершает вызов без значения
196 Объявляет — const bool bWasSliding = SlidingState->IsSliding();
197 Если (bWasSliding)
199   Вызывает StopSliding(InCursor)
202 Вызывает SlidingState.Reset()
```

<a id="sym-98245"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::StartSliding

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MouseSlidingController.cpp, строка 205 · function

```
void UE::TweeningUtilsEditor::FMouseSlidingController::StartSliding(const FVector2D & InInitialScreenLocation,ICursor & InCursor)
```

AST · строки 205–222

```
207 Записывает в SlidingState->InitialMouse значение InInitialScreenLocation
209 Объявляет — const float SliderSize = MaxSlideWidthAttr.Get();
210 Объявляет — const float SliderHalfSize = SliderSize / 2.0;
212 Объявляет — RECT ClipRect;
213 Объявляет — constexpr float LockHalfHeight = 12.f;
214 Записывает в ClipRect.left значение FMath::RoundToInt(SlidingState->InitialMouse->X - SliderHalfSize)
215 Записывает в ClipRect.top значение FMath::RoundToInt(SlidingState->InitialMouse->Y - LockHalfHeight)
216 Записывает в ClipRect.right значение FMath::TruncToInt(SlidingState->InitialMouse->X + SliderHalfSize)
217 Записывает в ClipRect.bottom значение FMath::TruncToInt(SlidingState->InitialMouse->Y + LockHalfHeight)
219 Вызывает InCursor.Lock(&ClipRect)
221 Вызывает OnStartSlidingDelegate.Broadcast()
```

<a id="sym-98246"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::StopSliding

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MouseSlidingController.cpp, строка 224 · function

```
void UE::TweeningUtilsEditor::FMouseSlidingController::StopSliding(ICursor & InCursor)
```

AST · строки 224–229

```
226 Вызывает SlidingState->InitialMouse.Reset()
227 Вызывает InCursor.Lock(nullptr)
228 Вызывает OnStopSlidingDelegate.Broadcast()
```

<a id="sym-98247"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::UpdateSliding

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MouseSlidingController.cpp, строка 231 · function

```
void UE::TweeningUtilsEditor::FMouseSlidingController::UpdateSliding(const FVector2D & InScreenLocation)
```

AST · строки 231–241

```
233 Вызывает check(SlidingState->InitialMouse)
235 Объявляет — const float SliderSize = MaxSlideWidthAttr.Get();
236 Объявляет — const float SliderHalfSize = SliderSize / 2.0;
237 Объявляет — const float InitialX = SlidingState->InitialMouse->X;
238 Объявляет — const float StartToMouse = InScreenLocation.X - InitialX;
239 Объявляет — const float ClampedStartToMouse = FMath::Clamp(StartToMouse, -SliderHalfSize, SliderHalfSize);
240 Вызывает OnUpdateSlidingDelegate.Broadcast(ClampedStartToMouse / SliderHalfSize)
```

<a id="sym-98248"></a>

## UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::FActiveCommandOverride::FActiveCommandOverride

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MoveSliderByHotkeyController.cpp, строка 19 · function

```
UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::FActiveCommandOverride::FActiveCommandOverride(float InSliderValueOverride,TUniquePtr<FCommandChordUpListener> ChordUpListener)
```

AST · строки 19–22

```
20 Инициализирует — : SliderValueOverride(InSliderValueOverride) , ChordUpListener(MoveTemp(ChordUpListener))
22 Пустое тело функции.
```

<a id="sym-98249"></a>

## UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::FMoveSliderByHotkeyController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MoveSliderByHotkeyController.cpp, строка 25 · function

```
UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::FMoveSliderByHotkeyController(TAttribute<FTweenModel * > InTweenModelAttr,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 25–46

```
28 Инициализирует — : TweenModelAttr(MoveTemp(InTweenModelAttr)) , WeakCommandList(InCommandList)
31 Объявляет — FTweeningUtilsCommands& Commands = FTweeningUtilsCommands::Get();
32 Объявляет — const auto MapAction = [this, &InCommandList](const TSharedPtr<FUICommandInfo> Command, float SliderPosition) { InCommandList->MapAction( Command, FExecuteAction::CreateRaw(this, &FMoveSliderByHotkeyController::HandleMoveSlider, SliderPosition, Command.ToWeakPtr()) ); };
40 Вызывает MapAction(Commands.SetSliderLeft, -1.f)
41 Вызывает MapAction(Commands.SetSliderRight, 1.f)
42 Вызывает MapAction(Commands.SetSliderHalfLeft, -0.5f)
43 Вызывает MapAction(Commands.SetSliderHalfRight, 0.5f)
44 Вызывает MapAction(Commands.SetSliderQuarterLeft, -0.25f)
45 Вызывает MapAction(Commands.SetSliderQuarterRight, 0.25f)
```

<a id="sym-98250"></a>

## UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::FMoveSliderByHotkeyController::__anon04abe6910102

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MoveSliderByHotkeyController.cpp, строка 33 · function

```
UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::FMoveSliderByHotkeyController::__anon04abe6910102(const TSharedPtr<FUICommandInfo> Command, float SliderPosition)
```

Лямбда AST · строки 33–38

```
32 Захват лямбды — [this, &InCommandList]
34 Вызывает InCommandList->MapAction( Command, FExecuteAction::CreateRaw(this, &FMoveSliderByHotkeyController::HandleMoveSlider, SliderPosition, Command.ToWeakPtr()) )
```

<a id="sym-98251"></a>

## UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::~FMoveSliderByHotkeyController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MoveSliderByHotkeyController.cpp, строка 48 · function

```
UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::~FMoveSliderByHotkeyController()
```

AST · строки 48–60

```
50 Если (const TSharedPtr<FUICommandList> CommandList = WeakCommandList.Pin(); CommandList && FTweeningUtilsCommands::IsRegistered())
52   Объявляет — FTweeningUtilsCommands& Commands = FTweeningUtilsCommands::Get();
53   Вызывает CommandList->UnmapAction(Commands.SetSliderLeft)
54   Вызывает CommandList->UnmapAction(Commands.SetSliderRight)
55   Вызывает CommandList->UnmapAction(Commands.SetSliderHalfLeft)
56   Вызывает CommandList->UnmapAction(Commands.SetSliderHalfRight)
57   Вызывает CommandList->UnmapAction(Commands.SetSliderQuarterLeft)
58   Вызывает CommandList->UnmapAction(Commands.SetSliderQuarterRight)
```

<a id="sym-98252"></a>

## UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::GetCurrentSliderPosition

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MoveSliderByHotkeyController.cpp, строка 62 · function

```
TOptional<float> UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::GetCurrentSliderPosition() const
```

AST · строки 62–65

```
64 Возвращает ActiveCommand ? ActiveCommand->SliderValueOverride : TOptional<float>()
```

<a id="sym-98253"></a>

## UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::HandleMoveSlider

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MoveSliderByHotkeyController.cpp, строка 67 · function

```
void UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::HandleMoveSlider(float InBlendValue,TWeakPtr<FUICommandInfo> InCommandForChordUp)
```

AST · строки 67–79

```
69 Если (FTweenModel* TweenModel = TweenModelAttr.Get())
71   Объявляет — FExecuteAction HandleCommandChordUpAction = FExecuteAction::CreateRaw(this, &FMoveSliderByHotkeyController::HandleCommandChordUp);
72   Записывает в ActiveCommand значение MakePimpl<FActiveCommandOverride>( InBlendValue, ListenForCommandChordUp(InCommandForChordUp.Pin(), MoveTemp(HandleCommandChordUpAction)) )
77   Вызывает TweenModel->BlendOneOff(InBlendValue)
```

<a id="sym-98254"></a>

## UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::HandleCommandChordUp

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/MoveSliderByHotkeyController.cpp, строка 81 · function

```
void UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::HandleCommandChordUp()
```

Передаёт управление ActiveCommand.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–85

```
84 Вызывает ActiveCommand.Reset()
```

<a id="sym-98255"></a>

## UE::TweeningUtilsEditor::STweenView::Construct

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/STweenView.cpp, строка 12 · function

```
void UE::TweeningUtilsEditor::STweenView::Construct(const FArguments & InArgs)
```

AST · строки 12–41

```
14 Вызывает check(InArgs._TweenModel.IsSet() || InArgs._TweenModel.IsBound())
15 Вызывает check(InArgs._SliderIcon.IsSet() || InArgs._SliderIcon.IsBound())
16 Вызывает check(InArgs._SliderColor.IsSet() || InArgs._SliderColor.IsBound())
18 Записывает в TweenModelAttr значение InArgs._TweenModel
21 Вызывает SetForegroundColor(FAppStyle::GetSlateColor("CurveEditor.TweenForeground"))
23 Операция — ChildSlot [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SAssignNew(TweenSlider, STweenSlider) .SliderIcon(InArgs._SliderIcon) .SliderColor(InArgs._SliderColor) .OverrideSliderPosition(InArgs._OverrideSliderPosition) .ScaleRenderMode(this, &STweenView::GetBarRenderMode) .OnSliderDragStarted(this, &STweenView::OnDragStarted) .OnSliderDragEnded(this, &STweenView::OnDragEnded) .OnSliderValueDragged(this, &STweenView::OnDragValueUpdated) .OnPointValuePicked(this, &STweenView::OnPointPicked) .MapSliderValueToBlendValue(this, &STweenView::MapSliderValueToBlendValue) ] ]
```

<a id="sym-98256"></a>

## UE::TweeningUtilsEditor::STweenView::GetBarRenderMode

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/STweenView.cpp, строка 43 · function

```
ETweenScaleMode UE::TweeningUtilsEditor::STweenView::GetBarRenderMode() const
```

AST · строки 43–46

```
45 Возвращает TweenModelAttr.Get()->GetScaleMode()
```

<a id="sym-98257"></a>

## UE::TweeningUtilsEditor::STweenView::OnDragStarted

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/STweenView.cpp, строка 48 · function

```
void UE::TweeningUtilsEditor::STweenView::OnDragStarted() const
```

AST · строки 48–51

```
50 Вызывает TweenModelAttr.Get()->StartBlendOperation()
```

<a id="sym-98258"></a>

## UE::TweeningUtilsEditor::STweenView::OnDragEnded

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/STweenView.cpp, строка 53 · function

```
void UE::TweeningUtilsEditor::STweenView::OnDragEnded() const
```

AST · строки 53–56

```
55 Вызывает TweenModelAttr.Get()->StopBlendOperation()
```

<a id="sym-98259"></a>

## UE::TweeningUtilsEditor::STweenView::OnDragValueUpdated

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/STweenView.cpp, строка 58 · function

```
void UE::TweeningUtilsEditor::STweenView::OnDragValueUpdated(float Value) const
```

AST · строки 58–61

```
60 Вызывает TweenModelAttr.Get()->BlendValues(Value)
```

<a id="sym-98260"></a>

## UE::TweeningUtilsEditor::STweenView::OnPointPicked

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/STweenView.cpp, строка 63 · function

```
void UE::TweeningUtilsEditor::STweenView::OnPointPicked(float Value) const
```

AST · строки 63–66

```
65 Вызывает TweenModelAttr.Get()->BlendOneOff(Value)
```

<a id="sym-98261"></a>

## UE::TweeningUtilsEditor::STweenView::MapSliderValueToBlendValue

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/STweenView.cpp, строка 68 · function

```
float UE::TweeningUtilsEditor::STweenView::MapSliderValueToBlendValue(float Value) const
```

AST · строки 68–71

```
70 Возвращает TweenModelAttr.Get()->ScaleBlendValue(Value)
```

<a id="sym-98262"></a>

## UE::TweeningUtilsEditor::Private::SetupUserPreferredFunctionConfig

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenControllers.cpp, строка 12 · function

```
void UE::TweeningUtilsEditor::Private::SetupUserPreferredFunctionConfig(FTweenToolbarController & ToolbarController,const TSharedRef<ITweenModelContainer> & InTweenModels,FName UserPreferredFunctionContext)
```

AST · строки 12–37

```
16 Объявляет — const bool bShouldUsePreferredFunctions = UserPreferredFunctionContext != NAME_None;
17 Если (!bShouldUsePreferredFunctions)
19   Завершает вызов без значения
23 Объявляет — const FString* PreferredFunctionId = UTweeningToolsUserSettings::Get()->GetPreferredTweenFunction(UserPreferredFunctionContext);
24 Объявляет — FTweenModel* PreferredFunction = PreferredFunctionId ? InTweenModels->FindModelByIdentifier(*PreferredFunctionId) : nullptr;
25 Если (PreferredFunction)
27   Вызывает ToolbarController.SetSelectedTweenModel(*PreferredFunction)
31 Вызывает ToolbarController.OnTweenFunctionChanged().AddLambda([InTweenModels, UserPreferredFunctionContext](const FTweenModel& TweenModel) { UTweeningToolsUserSettings::Get()->SetPreferredTweenFunction( UserPreferredFunctionContext, InTweenModels->GetModelIdentifier(TweenModel) ); })
```

<a id="sym-98263"></a>

## UE::TweeningUtilsEditor::Private::SetupUserPreferredFunctionConfig::__anon228a085e0102

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenControllers.cpp, строка 32 · function

```
UE::TweeningUtilsEditor::Private::SetupUserPreferredFunctionConfig::__anon228a085e0102(const FTweenModel& TweenModel)
```

Лямбда AST · строки 32–36

```
31 Захват лямбды — [InTweenModels, UserPreferredFunctionContext]
33 Вызывает UTweeningToolsUserSettings::Get()->SetPreferredTweenFunction( UserPreferredFunctionContext, InTweenModels->GetModelIdentifier(TweenModel) )
```

<a id="sym-98264"></a>

## UE::TweeningUtilsEditor::__anon228a085e0202

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenControllers.cpp, строка 50 · function

```
UE::TweeningUtilsEditor::__anon228a085e0202(FTweenModel& TweenModel)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [this]
51 Вызывает ToolbarController.SetSelectedTweenModel(TweenModel)
```

<a id="sym-98265"></a>

## UE::TweeningUtilsEditor::FTweenControllers::FTweenControllers

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenControllers.cpp, строка 40 · function

```
UE::TweeningUtilsEditor::FTweenControllers::FTweenControllers(const TSharedRef<FUICommandList> & InCommandList,const TSharedRef<ITweenModelContainer> & InTweenModels,FName UserPreferredFunctionContext)
```

AST · строки 40–60

```
45 Инициализирует — : ToolbarController(InCommandList, InTweenModels) , CycleFunctionController( ToolbarController.MakeSelectedConstTweenModelAttr(), InTweenModels, FCycleFunctionController::FHandleTweenChange::CreateLambda([this](FTweenModel& TweenModel) { ToolbarController.SetSelectedTweenModel(TweenModel); }), InCommandList ) , MouseSlidingController(ToolbarController.MakeSelectedTweenModelAttr(), InCommandList) , MoveSliderByHotkeyController(ToolbarController.MakeSelectedTweenModelAttr(), InCommandList)
58 Вызывает check(InTweenModels->NumModels() > 0)
59 Вызывает Private::SetupUserPreferredFunctionConfig(ToolbarController, InTweenModels, UserPreferredFunctionContext)
```

<a id="sym-98266"></a>

## UE::TweeningUtilsEditor::FTweenControllers::GetCurrentSliderPosition

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenControllers.cpp, строка 62 · function

```
TOptional<float> UE::TweeningUtilsEditor::FTweenControllers::GetCurrentSliderPosition() const
```

AST · строки 62–75

```
64 Если (const TOptional<float> MouseOverride = MouseSlidingController.GetCurrentSliderPosition())
66   Возвращает MouseOverride
69 Если (const TOptional<float> CommandOverride = MoveSliderByHotkeyController.GetCurrentSliderPosition())
71   Возвращает CommandOverride
74 Возвращает {}
```

<a id="sym-98267"></a>

## UE::TweeningUtilsEditor::__anon83f6459e0102

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenMouseSlidingController.cpp, строка 29 · function

```
UE::TweeningUtilsEditor::__anon83f6459e0102()
```

Лямбда AST · строки 29–32

```
28 Захват лямбды — [Attr = MoveTemp(InMaxSlideWidthAttr)]
30 Объявляет — const float CVarOverride = CVarOverrideTweenSliderWidth.GetValueOnGameThread();
31 Возвращает CVarOverride <= 0.f ? Attr.Get() : CVarOverride
```

<a id="sym-98268"></a>

## UE::TweeningUtilsEditor::FTweenMouseSlidingController::FTweenMouseSlidingController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenMouseSlidingController.cpp, строка 21 · function

```
UE::TweeningUtilsEditor::FTweenMouseSlidingController::FTweenMouseSlidingController(TAttribute<float> InMaxSlideWidthAttr,TAttribute<FTweenModel * > InTweenModelAttr,const TSharedRef<FUICommandList> & InCommandList,TSharedPtr<FUICommandInfo> InDragSliderCommand)
```

AST · строки 21–40

```
27 Инициализирует — : FMouseSlidingController( TAttribute<float>::CreateLambda([Attr = MoveTemp(InMaxSlideWidthAttr)]() { const float CVarOverride = CVarOverrideTweenSliderWidth.GetValueOnGameThread(); return CVarOverride <= 0.f ? Attr.Get() : CVarOverride; }), InCommandList, MoveTemp(InDragSliderCommand) ) , TweenModelAttr(MoveTemp(InTweenModelAttr))
37 Вызывает OnStartSliding().AddRaw(this, &FTweenMouseSlidingController::OnSliderStartMove)
38 Вызывает OnStopSliding().AddRaw(this, &FTweenMouseSlidingController::OnSliderEndMove)
39 Вызывает OnUpdateSliding().AddRaw(this, &FTweenMouseSlidingController::OnSliderMove)
```

<a id="sym-98269"></a>

## UE::TweeningUtilsEditor::__anon83f6459e0202

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenMouseSlidingController.cpp, строка 45 · function

```
UE::TweeningUtilsEditor::__anon83f6459e0202
```

Лямбда AST · строки 45–59

```
44 Захват лямбды — []
48 Объявляет — constexpr float DefaultIconWidth = 20.f;
50 Объявляет — const FTweenSliderStyle TweenStyle = FTweeningUtilsStyle::Get().GetWidgetStyle<FTweenSliderStyle>("TweenSlider");
51 Объявляет — const float ButtonSize = TweenStyle.IconPadding.Left + DefaultIconWidth + TweenStyle.IconPadding.Right;
53 Объявляет — const float WidgetWidth = TweenStyle.BarDimensions.X + ButtonSize;
56 Объявляет — const TSharedPtr<SWindow> TopLevelWindow = FSlateApplication::Get().GetActiveTopLevelWindow();
57 Объявляет — const float ScaleDPI = TopLevelWindow ? TopLevelWindow->GetDPIScaleFactor() : 1.f;
58 Возвращает WidgetWidth * ScaleDPI
```

<a id="sym-98270"></a>

## UE::TweeningUtilsEditor::FTweenMouseSlidingController::FTweenMouseSlidingController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenMouseSlidingController.cpp, строка 42 · function

```
UE::TweeningUtilsEditor::FTweenMouseSlidingController::FTweenMouseSlidingController(TAttribute<FTweenModel * > InTweenModelAttr,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 42–64

```
43 Инициализирует — : FTweenMouseSlidingController( [] { // This FTweenMouseSlidingController constructor overload is for convenience and assumes default values... API user can still use the // other overload if their icon size is different. constexpr float DefaultIconWidth = 20.f; const FTweenSliderStyle TweenStyle = FTweeningUtilsStyle::Get().GetWidgetStyle<FTweenSliderStyle>("TweenSlider"); const float ButtonSize = TweenStyle.IconPadding.Left + DefaultIconWidth + TweenStyle.IconPadding.Right; // The bar is padded with half the button width on each side. So the total size is the bar plus the button brush size. const float WidgetWidth = TweenStyle.BarDimensions.X + ButtonSize; // The widget draw size needs to be multiplied by DPI to obtain the size the widget would have on screen. const TSharedPtr<SWindow> TopLevelWindow = FSlateApplication::Get().GetActiveTopLevelWindow(); const float ScaleDPI = TopLevelWindow ? TopLevelWindow->GetDPIScaleFactor() : 1.f; return WidgetWidth * ScaleDPI; }(), MoveTemp(InTweenModelAttr), InCommandList, FTweeningUtilsCommands::Get().DragAnimSliderTool )
64 Пустое тело функции.
```

<a id="sym-98271"></a>

## UE::TweeningUtilsEditor::FTweenMouseSlidingController::OnSliderStartMove

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenMouseSlidingController.cpp, строка 66 · function

```
void UE::TweeningUtilsEditor::FTweenMouseSlidingController::OnSliderStartMove()
```

AST · строки 66–69

```
68 Вызывает TweenModelAttr.Get()->StartBlendOperation()
```

<a id="sym-98272"></a>

## UE::TweeningUtilsEditor::FTweenMouseSlidingController::OnSliderEndMove

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenMouseSlidingController.cpp, строка 71 · function

```
void UE::TweeningUtilsEditor::FTweenMouseSlidingController::OnSliderEndMove()
```

AST · строки 71–75

```
73 Вызывает CurrentSliderPosition.Reset()
74 Вызывает TweenModelAttr.Get()->StopBlendOperation()
```

<a id="sym-98273"></a>

## UE::TweeningUtilsEditor::FTweenMouseSlidingController::OnSliderMove

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenMouseSlidingController.cpp, строка 77 · function

```
void UE::TweeningUtilsEditor::FTweenMouseSlidingController::OnSliderMove(float InValue)
```

AST · строки 77–81

```
79 Записывает в CurrentSliderPosition значение InValue
80 Вызывает TweenModelAttr.Get()->BlendValues(InValue)
```

<a id="sym-98274"></a>

## UE::TweeningUtilsEditor::FOvershootButtonStyleHack::FOvershootButtonStyleHack

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 24 · function

```
UE::TweeningUtilsEditor::FOvershootButtonStyleHack::FOvershootButtonStyleHack(const ITweenModelContainer & InTweenFunctions)
```

AST · строки 24–43

```
25 Инициализирует — : FSlateStyleSet(*FString::Printf(TEXT("TweeningUtils_OvershootOverride_%s"), *FGuid::NewGuid().ToString()))
27 Объявляет — const FString PluginContentDir = FPaths::EnginePluginsDir() / TEXT("Animation") / TEXT("TweeningUtils") / TEXT("Resources");
28 Объявляет — const FString EngineEditorSlateDir = FPaths::EngineContentDir() / TEXT("Editor") / TEXT("Slate");
29 Вызывает FSlateStyleSet::SetContentRoot(PluginContentDir)
30 Вызывает FSlateStyleSet::SetCoreContentRoot(EngineEditorSlateDir)
32 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
33 Объявляет — FSlateBrush* BaseBrush = new IMAGE_BRUSH_SVG("Icons/SliderOvershoot_20", Icon20x20);
34 Вызывает Set(BaseOvershootBrushName, BaseBrush)
35 Вызывает InTweenFunctions.ForEachModel([this, &InTweenFunctions, &BaseBrush](const FTweenModel& Function) { FSlateBrush* Brush = new FSlateBrush(*BaseBrush); Brush->TintColor = InTweenFunctions.GetColorForModel(Function); Set(*GetOvershootButtonStyleName(InTweenFunctions, Function), Brush); })
42 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-98275"></a>

## UE::TweeningUtilsEditor::FOvershootButtonStyleHack::FOvershootButtonStyleHack::__anon0a71837e0102

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 36 · function

```
UE::TweeningUtilsEditor::FOvershootButtonStyleHack::FOvershootButtonStyleHack::__anon0a71837e0102(const FTweenModel& Function)
```

Лямбда AST · строки 36–40

```
35 Захват лямбды — [this, &InTweenFunctions, &BaseBrush]
37 Объявляет — FSlateBrush* Brush = new FSlateBrush(*BaseBrush);
38 Записывает в Brush->TintColor значение InTweenFunctions.GetColorForModel(Function)
39 Вызывает Set(*GetOvershootButtonStyleName(InTweenFunctions, Function), Brush)
```

<a id="sym-98276"></a>

## UE::TweeningUtilsEditor::FOvershootButtonStyleHack::~FOvershootButtonStyleHack

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 45 · function

```
UE::TweeningUtilsEditor::FOvershootButtonStyleHack::~FOvershootButtonStyleHack()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-98277"></a>

## UE::TweeningUtilsEditor::FOvershootButtonStyleHack::GetOvershootButtonStyleName

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 50 · function

```
FString UE::TweeningUtilsEditor::FOvershootButtonStyleHack::GetOvershootButtonStyleName(const ITweenModelContainer & InTweenFunctions,const FTweenModel & InFunction)
```

Возвращает результат InTweenFunctions.GetModelIdentifier с аргументами InFunction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–55

```
54 Возвращает InTweenFunctions.GetModelIdentifier(InFunction)
```

<a id="sym-98278"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::FTweenToolbarController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 58 · function

```
UE::TweeningUtilsEditor::FTweenToolbarController::FTweenToolbarController(const TSharedRef<FUICommandList> & InCommandList,const TSharedRef<ITweenModelContainer> & InTweenFunctions,int32 InInitialTweenModelIndex)
```

AST · строки 58–87

```
63 Инициализирует — : CommandList(InCommandList) , TweenModels(InTweenFunctions) , SelectedTweenModel(TweenModels->GetModel(InInitialTweenModelIndex)) , OverrideStyle(MakePimpl<FOvershootButtonStyleHack>(*InTweenFunctions))
69 Вызывает TweenModels->ForEachModel([this](FTweenModel& InTweenModel) { CommandList->MapAction(TweenModels->GetCommandForModel(InTweenModel), FUIAction( FExecuteAction::CreateRaw(this, &FTweenToolbarController::SetTweenModel, &InTweenModel), {}, FIsActionChecked::CreateRaw(this, &FTweenToolbarController::IsTweenModelSelected, &InTweenModel) ) ); })
80 Вызывает InCommandList->MapAction(FTweeningUtilsCommands::Get().ToggleOvershootMode, FUIAction( FExecuteAction::CreateRaw(this, &FTweenToolbarController::ToggleOvershootMode), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FTweenToolbarController::IsOvershootModeEnabled) ) )
```

<a id="sym-98279"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::FTweenToolbarController::__anon0a71837e0202

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 70 · function

```
UE::TweeningUtilsEditor::FTweenToolbarController::FTweenToolbarController::__anon0a71837e0202(FTweenModel& InTweenModel)
```

Лямбда AST · строки 70–78

```
69 Захват лямбды — [this]
71 Вызывает CommandList->MapAction(TweenModels->GetCommandForModel(InTweenModel), FUIAction( FExecuteAction::CreateRaw(this, &FTweenToolbarController::SetTweenModel, &InTweenModel), {}, FIsActionChecked::CreateRaw(this, &FTweenToolbarController::IsTweenModelSelected, &InTweenModel) ) )
```

<a id="sym-98280"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::~FTweenToolbarController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 89 · function

```
UE::TweeningUtilsEditor::FTweenToolbarController::~FTweenToolbarController()
```

AST · строки 89–102

```
92 Вызывает TweenModels->ForEachModel([this](const FTweenModel& InTweenModel) { CommandList->UnmapAction(TweenModels->GetCommandForModel(InTweenModel)); })
98 Если (FTweeningUtilsCommands::IsRegistered())
100   Вызывает CommandList->UnmapAction(FTweeningUtilsCommands::Get().ToggleOvershootMode)
```

<a id="sym-98281"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::~FTweenToolbarController::__anon0a71837e0302

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 93 · function

```
UE::TweeningUtilsEditor::FTweenToolbarController::~FTweenToolbarController::__anon0a71837e0302(const FTweenModel& InTweenModel)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [this]
94 Вызывает CommandList->UnmapAction(TweenModels->GetCommandForModel(InTweenModel))
```

<a id="sym-98282"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::AddToToolbar

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 104 · function

```
FTweenToolbarController::FAddToToolbarResult UE::TweeningUtilsEditor::FTweenToolbarController::AddToToolbar(FToolBarBuilder & ToolBarBuilder,FMakeWidgetArgs InArgs) const
```

AST · строки 104–134

```
106 Объявляет — FAddToToolbarResult Result;
108 Вызывает ToolBarBuilder.SetLabelVisibility(EVisibility::Visible)
109 Вызывает ToolBarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateRaw(this, &FTweenToolbarController::MakeTweenModeMenu), TAttribute<FText>::CreateRaw(this, &FTweenToolbarController::GetLabelForComboBox), TAttribute<FText>::CreateRaw(this, &FTweenToolbarController::GetToolTipForComboBox), TAttribute<FSlateIcon>::CreateRaw(this, &FTweenToolbarController::GetIconForComboBox), false, NAME_None, {}, {}, {}, EUserInterfaceActionType::Button, InArgs.FunctionSelectResizeParams )
117 Вызывает ToolBarBuilder.SetLabelVisibility(EVisibility::Collapsed)
119 Объявляет — const TSharedRef<STweenView> View = SNew(STweenView) .TweenModel(MakeSelectedTweenModelAttr()) .SliderIcon(TAttribute<const FSlateBrush*>::CreateRaw(this, &FTweenToolbarController::GetIconForSlider)) .SliderColor(TAttribute<FLinearColor>::CreateRaw(this, &FTweenToolbarController::GetColorForSlider)) .OverrideSliderPosition(MoveTemp(InArgs.OverrideSliderPositionAttr));
124 Вызывает ToolBarBuilder.AddWidget(View, {}, NAME_None, true, {}, {}, InArgs.SliderResizeParams)
125 Записывает в Result.TweenSlider значение View->GetTweenSlider()
127 Вызывает ToolBarBuilder.AddToolBarButton(FTweeningUtilsCommands::Get().ToggleOvershootMode, NAME_None, TAttribute<FText>(), TAttribute<FText>(), TAttribute<FSlateIcon>::CreateRaw(this, &FTweenToolbarController::GetOvershootModeIcon), NAME_None, {}, {}, {}, InArgs.OvershootResizeParams )
133 Возвращает Result
```

<a id="sym-98283"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::SetSelectedTweenModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 136 · function

```
void UE::TweeningUtilsEditor::FTweenToolbarController::SetSelectedTweenModel(FTweenModel & InTweenModel)
```

AST · строки 136–142

```
138 Если (ensure(TweenModels->Contains(InTweenModel)))
140   Вызывает SetTweenModel(&InTweenModel)
```

<a id="sym-98284"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::MakeTweenModeMenu

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 144 · function

```
TSharedRef<SWidget> UE::TweeningUtilsEditor::FTweenToolbarController::MakeTweenModeMenu() const
```

AST · строки 144–154

```
146 Объявляет — FMenuBuilder MenuBuilder(false, CommandList);
148 Вызывает TweenModels->ForEachModel([this, &MenuBuilder](const FTweenModel& InTweenModel) { MenuBuilder.AddMenuEntry(TweenModels->GetCommandForModel(InTweenModel)); })
153 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-98285"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::MakeTweenModeMenu::__anon0a71837e0402

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 149 · function

```
UE::TweeningUtilsEditor::FTweenToolbarController::MakeTweenModeMenu::__anon0a71837e0402(const FTweenModel& InTweenModel)
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — [this, &MenuBuilder]
150 Вызывает MenuBuilder.AddMenuEntry(TweenModels->GetCommandForModel(InTweenModel))
```

<a id="sym-98286"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::GetLabelForComboBox

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 156 · function

```
FText UE::TweeningUtilsEditor::FTweenToolbarController::GetLabelForComboBox() const
```

Возвращает результат TweenModels->GetLabelForModel с аргументами *SelectedTweenModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает TweenModels->GetLabelForModel(*SelectedTweenModel)
```

<a id="sym-98287"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::GetToolTipForComboBox

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 161 · function

```
FText UE::TweeningUtilsEditor::FTweenToolbarController::GetToolTipForComboBox() const
```

Возвращает результат TweenModels->GetToolTipForModel с аргументами *SelectedTweenModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает TweenModels->GetToolTipForModel(*SelectedTweenModel)
```

<a id="sym-98288"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::GetIconForComboBox

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 166 · function

```
FSlateIcon UE::TweeningUtilsEditor::FTweenToolbarController::GetIconForComboBox() const
```

AST · строки 166–169

```
168 Возвращает TweenModels->GetCommandForModel(*SelectedTweenModel)->GetIcon()
```

<a id="sym-98289"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::SetTweenModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 171 · function

```
void UE::TweeningUtilsEditor::FTweenToolbarController::SetTweenModel(FTweenModel * InTweenModel)
```

AST · строки 171–175

```
173 Записывает в SelectedTweenModel значение InTweenModel
174 Вызывает OnTweenFunctionChangedDelegate.Broadcast(*SelectedTweenModel)
```

<a id="sym-98290"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::IsTweenModelSelected

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 177 · function

```
bool UE::TweeningUtilsEditor::FTweenToolbarController::IsTweenModelSelected(FTweenModel * InTweenModel) const
```

Результат определяет оператор == для левого операнда SelectedTweenModel и правого операнда InTweenModel.

AST · строки 177–180

```
179 Возвращает SelectedTweenModel == InTweenModel
```

<a id="sym-98291"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::ToggleOvershootMode

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 182 · function

```
void UE::TweeningUtilsEditor::FTweenToolbarController::ToggleOvershootMode() const
```

AST · строки 182–192

```
184 Вызывает TweenModels->ForEachModel([](FTweenModel& InTweenModel) { InTweenModel.SetScaleMode( InTweenModel.GetScaleMode() == ETweenScaleMode::Normalized ? ETweenScaleMode::Overshoot : ETweenScaleMode::Normalized ); })
191 Вызывает OnOvershootModeCommandInvokedDelegate.Broadcast()
```

<a id="sym-98292"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::ToggleOvershootMode::__anon0a71837e0502

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 185 · function

```
UE::TweeningUtilsEditor::FTweenToolbarController::ToggleOvershootMode::__anon0a71837e0502(FTweenModel& InTweenModel)
```

Лямбда AST · строки 185–189

```
184 Захват лямбды — []
186 Вызывает InTweenModel.SetScaleMode( InTweenModel.GetScaleMode() == ETweenScaleMode::Normalized ? ETweenScaleMode::Overshoot : ETweenScaleMode::Normalized )
```

<a id="sym-98293"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::IsOvershootModeEnabled

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 194 · function

```
bool UE::TweeningUtilsEditor::FTweenToolbarController::IsOvershootModeEnabled() const
```

AST · строки 194–197

```
196 Возвращает SelectedTweenModel->GetScaleMode() == ETweenScaleMode::Overshoot
```

<a id="sym-98294"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::GetOvershootModeIcon

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 199 · function

```
FSlateIcon UE::TweeningUtilsEditor::FTweenToolbarController::GetOvershootModeIcon() const
```

AST · строки 199–205

```
201 Возвращает FSlateIcon( OverrideStyle->GetStyleSetName(), IsOvershootModeEnabled() ? BaseOvershootBrushName : FName(*OverrideStyle->GetOvershootButtonStyleName(*TweenModels, *SelectedTweenModel)) )
```

<a id="sym-98295"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::GetIconForSlider

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 207 · function

```
const FSlateBrush * UE::TweeningUtilsEditor::FTweenToolbarController::GetIconForSlider() const
```

Возвращает результат TweenModels->GetIconForModel с аргументами *SelectedTweenModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает TweenModels->GetIconForModel(*SelectedTweenModel)
```

<a id="sym-98296"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::GetColorForSlider

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/MVC/TweenToolbarController.cpp, строка 212 · function

```
FLinearColor UE::TweeningUtilsEditor::FTweenToolbarController::GetColorForSlider() const
```

Возвращает результат TweenModels->GetColorForModel с аргументами *SelectedTweenModel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает TweenModels->GetColorForModel(*SelectedTweenModel)
```

<a id="sym-98297"></a>

## UE::TweeningUtilsEditor::FScopedDisableThrottle::FScopedDisableThrottle

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 19 · function

```
UE::TweeningUtilsEditor::FScopedDisableThrottle::FScopedDisableThrottle()
```

AST · строки 19–19

```
19 Вызывает FSlateThrottleManager::Get().DisableThrottle(true)
```

<a id="sym-98298"></a>

## UE::TweeningUtilsEditor::FScopedDisableThrottle::~FScopedDisableThrottle

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 20 · function

```
UE::TweeningUtilsEditor::FScopedDisableThrottle::~FScopedDisableThrottle()
```

AST · строки 20–20

```
20 Вызывает FSlateThrottleManager::Get().DisableThrottle(false)
```

<a id="sym-98299"></a>

## UE::TweeningUtilsEditor::FSliderWidgetData::FDelayedDragData::FDelayedDragData

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 47 · function

```
UE::TweeningUtilsEditor::FSliderWidgetData::FDelayedDragData::FDelayedDragData(const FVector2D & InInitialPosition,const FKey & InEffectiveKey)
```

AST · строки 47–49

```
48 Инициализирует — : DelayedDrag(InInitialPosition, InEffectiveKey)
49 Пустое тело функции.
```

<a id="sym-98300"></a>

## UE::TweeningUtilsEditor::FSliderWidgetData::FDelayedDragData::EnterResponsiveMode

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 51 · function

```
void UE::TweeningUtilsEditor::FSliderWidgetData::FDelayedDragData::EnterResponsiveMode()
```

Передаёт управление ScopedPreventThrottle.Emplace без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–51

```
51 Вызывает ScopedPreventThrottle.Emplace()
```

<a id="sym-98301"></a>

## UE::TweeningUtilsEditor::AsymmetricToSymmetric

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 76 · function

```
float UE::TweeningUtilsEditor::AsymmetricToSymmetric(float InValue)
```

AST · строки 76–76

```
76 Возвращает InValue * 2.0 - 1.0
```

<a id="sym-98302"></a>

## UE::TweeningUtilsEditor::SymmetricToAsymmetric

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 78 · function

```
float UE::TweeningUtilsEditor::SymmetricToAsymmetric(float InValue)
```

AST · строки 78–78

```
78 Возвращает (InValue + 1) / 2.0
```

<a id="sym-98303"></a>

## UE::TweeningUtilsEditor::ReconcileSliderPositionOverride

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 80 · function

```
float UE::TweeningUtilsEditor::ReconcileSliderPositionOverride(const FTweenWidgetArgs & InWidgetArgs,float InFallback,FTweenSliderDrawArgs & InArgs)
```

AST · строки 80–93

```
82 Объявляет — const bool bHasOverride = InWidgetArgs.OverrideSliderPositionAttr.IsBound() || InWidgetArgs.OverrideSliderPositionAttr.IsSet();
83 Объявляет — const TOptional<float> OverrideValue = bHasOverride ? InWidgetArgs.OverrideSliderPositionAttr.Get() : TOptional<float>();
84 Если (OverrideValue.IsSet())
87   Записывает в InArgs.bDrawButtonPressed значение true
88   Записывает в InArgs.bIsDragging значение true
89   Записывает в InArgs.HoverState.bIsSliderHovered значение true
90   Возвращает SymmetricToAsymmetric(*OverrideValue)
92 Возвращает InFallback
```

<a id="sym-98304"></a>

## UE::TweeningUtilsEditor::STweenSlider::Construct

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 96 · function

```
void UE::TweeningUtilsEditor::STweenSlider::Construct(const FArguments & InArgs)
```

AST · строки 96–128

```
98 Вызывает check(InArgs._Style)
99 Вызывает check(InArgs._ColorAndOpacity.IsSet() || InArgs._ColorAndOpacity.IsBound())
100 Вызывает checkf(InArgs._SliderIcon.IsSet() || InArgs._SliderIcon.IsBound(), TEXT("You must provide a getter - ok to return nullptr though"))
101 Вызывает check(InArgs._SliderColor.IsSet() || InArgs._SliderColor.IsBound())
102 Вызывает check(InArgs._ScaleRenderMode.IsSet() || InArgs._ScaleRenderMode.IsBound())
104 Записывает в Pimpl значение MakePimpl<FSliderWidgetData>()
106 Объявляет — FTweenWidgetArgs& WidgetArgs = Pimpl->WidgetArgs;
107 Записывает в WidgetArgs.Style значение InArgs._Style
108 Записывает в WidgetArgs.ColorAndOpacity значение InArgs._ColorAndOpacity
109 Записывает в WidgetArgs.SliderIconAttr значение InArgs._SliderIcon
110 Записывает в WidgetArgs.SliderColor значение InArgs._SliderColor
111 Записывает в WidgetArgs.ScaleRenderModeAttr значение InArgs._ScaleRenderMode
112 Записывает в WidgetArgs.OverrideSliderPositionAttr значение InArgs._OverrideSliderPosition
114 Записывает в Pimpl->ToolTip значение SNew(SToolTip) .Text(this, &STweenSlider::GetToolTipText) // This prevents the tooltip from disappearing when the mouse is pressed down. .IsInteractive(this, &STweenSlider::IsMouseDown)
119 Записывает в OnSliderDragStartedDelegate значение InArgs._OnSliderDragStarted
120 Записывает в OnSliderDragStoppedDelegate значение InArgs._OnSliderDragEnded
121 Записывает в OnSliderChangedDelegate значение InArgs._OnSliderValueDragged
122 Записывает в OnPointValuePickedDelegate значение InArgs._OnPointValuePicked
123 Записывает в MapSliderValueToBlendValueDelegate значение InArgs._MapSliderValueToBlendValue
124 Если (!MapSliderValueToBlendValueDelegate.IsBound())
126   Записывает в MapSliderValueToBlendValueDelegate значение FMapSliderValueToBlendValue::CreateLambda([](double Value){ return Value; })
```

<a id="sym-98305"></a>

## UE::TweeningUtilsEditor::STweenSlider::Construct::__anon96013dc80102

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 126 · function

```
UE::TweeningUtilsEditor::STweenSlider::Construct::__anon96013dc80102(double Value)
```

Лямбда AST · строки 126–126

```
126 Захват лямбды — []
126 Возвращает Value
```

<a id="sym-98306"></a>

## UE::TweeningUtilsEditor::STweenSlider::OnMouseButtonDoubleClick

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 130 · function

```
FReply UE::TweeningUtilsEditor::STweenSlider::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат OnMouseButtonDown с аргументами InMyGeometry, InMouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–135

```
134 Возвращает OnMouseButtonDown(InMyGeometry, InMouseEvent)
```

<a id="sym-98307"></a>

## UE::TweeningUtilsEditor::STweenSlider::OnMouseButtonDown

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 137 · function

```
FReply UE::TweeningUtilsEditor::STweenSlider::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 137–173

```
139 Если (InMouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
141   Возвращает FReply::Unhandled()
144 Объявляет — FTweenWidgetArgs& WidgetArgs = Pimpl->WidgetArgs;
145 Объявляет — FGeometry SliderArea, IconArea;
146 Объявляет — TArray<FGeometry> Points;
147 Вызывает GetSliderButtonGeometry(Pimpl->AnimatedCurrentSliderPosition, InGeometry, WidgetArgs, SliderArea, IconArea)
148 Вызывает GetPointHitTestGeometry(InGeometry, WidgetArgs, Points)
149 Объявляет — const FTweenSliderHoverState HoverState = GetHoverState(InMouseEvent.GetScreenSpacePosition(), SliderArea, Points);
151 Объявляет — const bool bIsHoveringPoint = HoverState.HoveredPointIndex.IsSet();
152 Записывает в Pimpl->bStartedMouseDownOnPoint значение bIsHoveringPoint
153 Если (bIsHoveringPoint)
157   Вызывает HandlePickValueOfCurrentlyHoveredPoint(InGeometry, InMouseEvent)
158   Возвращает FReply::Handled().CaptureMouse(SharedThis(this)).PreventThrottling()
161 Вызывает Pimpl->DragData.Emplace(InMouseEvent.GetScreenSpacePosition(), InMouseEvent.GetEffectingButton())
164 Если (!HoverState.bIsSliderHovered)
166   Вызывает Pimpl->DragData->DelayedDrag.ForceDragStart()
167   Вызывает UpdateLastMousePositionOnSlider(InGeometry, InMouseEvent.GetScreenSpacePosition())
168   Записывает в Pimpl->TargetSliderPosition значение Pimpl->LastMousePositionOnSliderBar
169   Вызывает OnStartDragOp()
172 Возвращает FReply::Handled().CaptureMouse(SharedThis(this)).PreventThrottling()
```

<a id="sym-98308"></a>

## UE::TweeningUtilsEditor::STweenSlider::OnMouseButtonUp

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 175 · function

```
FReply UE::TweeningUtilsEditor::STweenSlider::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 175–202

```
177 Если (InMouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
179   Возвращает FReply::Unhandled()
182 Если (Pimpl->bStartedMouseDownOnPoint)
184   Записывает в Pimpl->bStartedMouseDownOnPoint значение false
185   Возвращает FReply::Handled().ReleaseMouseCapture()
188 Если (Pimpl->DragData)
190   Вызывает Pimpl->DragData.Reset()
191   Вызывает OnSliderDragStoppedDelegate.ExecuteIfBound()
191   Операция — ;
193   Записывает в Pimpl->AnimatedCurrentSliderPosition значение 0.5f
194   Записывает в Pimpl->TargetSliderPosition значение 0.5f
196   Возвращает FReply::Handled() .ReleaseMouseCapture() .ReleaseMouseLock()
201 Возвращает FReply::Unhandled()
```

<a id="sym-98309"></a>

## UE::TweeningUtilsEditor::STweenSlider::OnMouseLeave

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 204 · function

```
void UE::TweeningUtilsEditor::STweenSlider::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 204–208

```
206 Записывает в Pimpl->HoverState значение FTweenSliderHoverState{}
207 Записывает в Pimpl->bStartedMouseDownOnPoint значение false
```

<a id="sym-98310"></a>

## UE::TweeningUtilsEditor::STweenSlider::OnMouseMove

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 210 · function

```
FReply UE::TweeningUtilsEditor::STweenSlider::OnMouseMove(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 210–247

```
212 Объявляет — const FVector2D MousePosition = InMouseEvent.GetScreenSpacePosition();
213 Записывает в Pimpl->LastMousePosition значение MousePosition
214 Вызывает UpdateLastMousePositionOnSlider(InGeometry, MousePosition)
216 Если (Pimpl->DragData)
218   Объявляет — const bool bHasStarted = Pimpl->DragData->DelayedDrag.AttemptDragStart(InMouseEvent);
219   Если (bHasStarted)
221     Вызывает OnStartDragOp()
224   Если (IsDragging())
226     Записывает в Pimpl->TargetSliderPosition значение Pimpl->LastMousePositionOnSliderBar
229   Возвращает FReply::Handled() .CaptureMouse(SharedThis(this)) // Locking the mouse gives the user instant feedback about having reached the end of the slider range. .LockMouseToWidget(SharedThis(this)) .PreventThrottling()
237 Объявляет — FTweenWidgetArgs& WidgetArgs = Pimpl->WidgetArgs;
238 Объявляет — FGeometry SliderArea, IconArea;
239 Объявляет — TArray<FGeometry> Points;
240 Вызывает GetSliderButtonGeometry(Pimpl->AnimatedCurrentSliderPosition, InGeometry, WidgetArgs, SliderArea, IconArea)
241 Вызывает GetPointHitTestGeometry(InGeometry, WidgetArgs, Points, Pimpl->PointSliderValues)
242 Записывает в Pimpl->HoverState значение GetHoverState(MousePosition, SliderArea, Points)
244 Возвращает Pimpl->bStartedMouseDownOnPoint ? FReply::Handled().CaptureMouse(SharedThis(this)) : FReply::Unhandled()
```

<a id="sym-98311"></a>

## UE::TweeningUtilsEditor::STweenSlider::OnFinishedPointerInput

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 249 · function

```
void UE::TweeningUtilsEditor::STweenSlider::OnFinishedPointerInput()
```

AST · строки 249–265

```
251 Если (Pimpl->DragData && Pimpl->DragData->DelayedDrag.IsDragging() && Pimpl->DragData->LastSliderPosition != Pimpl->TargetSliderPosition)
255   Записывает в Pimpl->DragData->LastSliderPosition значение Pimpl->TargetSliderPosition
260   Вызывает OnSliderChangedDelegate.ExecuteIfBound( // Convert [0,1] range to [-1,1] range. AsymmetricToSymmetric(Pimpl->TargetSliderPosition) )
```

<a id="sym-98312"></a>

## UE::TweeningUtilsEditor::STweenSlider::ComputeDesiredSize

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 267 · function

```
FVector2D UE::TweeningUtilsEditor::STweenSlider::ComputeDesiredSize(float) const
```

AST · строки 267–282

```
269 Объявляет — FTweenWidgetArgs& SliderStyle = Pimpl->WidgetArgs;
270 Объявляет — const FSlateBrush* SliderIconBrush = SliderStyle.SliderIconAttr.Get();
272 Объявляет — const FVector2D TotalButtonSize = SliderIconBrush ? SliderIconBrush->ImageSize + SliderStyle.Style->IconPadding.GetDesiredSize() : FVector2D::ZeroVector;
276 Возвращает FVector2D { // We want the button to fit at position 0 and 1 - so we need half the button's space each side. SliderStyle.Style->BarDimensions.X + TotalButtonSize.X, FMath::Max(TotalButtonSize.Y, SliderStyle.Style->BarDimensions.Y) }
```

<a id="sym-98313"></a>

## UE::TweeningUtilsEditor::STweenSlider::Tick

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 284 · function

```
void UE::TweeningUtilsEditor::STweenSlider::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 284–290

```
286 Объявляет — constexpr float InterpSpeed = 35.f;
287 Записывает в Pimpl->AnimatedCurrentSliderPosition значение FMath::FInterpTo( Pimpl->AnimatedCurrentSliderPosition, Pimpl->TargetSliderPosition, InDeltaTime, InterpSpeed )
```

<a id="sym-98314"></a>

## UE::TweeningUtilsEditor::STweenSlider::OnPaint

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 292 · function

```
int32 UE::TweeningUtilsEditor::STweenSlider::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 292–333

```
302 Объявляет — const bool bIsMouseButtonDown = IsMouseDown();
303 Объявляет — FTweenWidgetArgs& WidgetArgs = Pimpl->WidgetArgs;
304 Объявляет — FTweenSliderHoverState& HoverState = Pimpl->HoverState;
306 Объявляет — TArray<float> NormalizedPositions;
307 Объявляет — FTweenSliderDrawArgs DrawArgs;
309 Записывает в DrawArgs.bIsDragging значение IsDragging()
310 Записывает в DrawArgs.bDrawButtonPressed значение DrawArgs.bIsDragging || (bIsMouseButtonDown && HoverState.bIsSliderHovered) || (bIsMouseButtonDown && HoverState.HoveredPointIndex)
313 Записывает в DrawArgs.HoverState значение HoverState
315 Объявляет — const float SliderPosition = DrawArgs.bDrawButtonPressed ? Pimpl->AnimatedCurrentSliderPosition : ReconcileSliderPositionOverride(WidgetArgs, Pimpl->AnimatedCurrentSliderPosition, DrawArgs);
318 Вызывает GetBarGeometry(InAllottedGeometry, WidgetArgs, DrawArgs.BarArea)
319 Вызывает GetSliderButtonGeometry( SliderPosition, InAllottedGeometry, WidgetArgs, DrawArgs.SliderArea, DrawArgs.IconArea )
322 Вызывает GetDrawnPointGeometry( InAllottedGeometry, WidgetArgs, HoverState, bIsMouseButtonDown, DrawArgs.Points, DrawArgs.PointTypes, NormalizedPositions )
326 Если (DrawArgs.bIsDragging)
328   Вызывает GetPassedPointStates(NormalizedPositions, SliderPosition, DrawArgs.PassedPoints)
329   Вызывает GetDragValueIndicationGeometry(InAllottedGeometry, WidgetArgs, SliderPosition, DrawArgs.DragValueIndication)
332 Возвращает DrawTweenSlider(DrawArgs, WidgetArgs, OutDrawElements, InLayerId, InWidgetStyle)
```

<a id="sym-98315"></a>

## UE::TweeningUtilsEditor::STweenSlider::GetToolTip

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 335 · function

```
TSharedPtr<IToolTip> UE::TweeningUtilsEditor::STweenSlider::GetToolTip()
```

AST · строки 335–338

```
337 Возвращает Pimpl->ToolTip
```

<a id="sym-98316"></a>

## UE::TweeningUtilsEditor::STweenSlider::UpdateLastMousePositionOnSlider

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 340 · function

```
void UE::TweeningUtilsEditor::STweenSlider::UpdateLastMousePositionOnSlider(const FGeometry & InGeometry,const FVector2D & InMousePos)
```

AST · строки 340–347

```
343 Объявляет — const float DistToLeftScreenEdge = InGeometry.GetAbsolutePosition().X;
344 Объявляет — const float SliderAbsLength = InGeometry.GetAbsoluteSize().X;
345 Объявляет — const float MouseInRange = FMath::Clamp(InMousePos.X - DistToLeftScreenEdge, 0, SliderAbsLength);
346 Записывает в Pimpl->LastMousePositionOnSliderBar значение MouseInRange / SliderAbsLength
```

<a id="sym-98317"></a>

## UE::TweeningUtilsEditor::STweenSlider::IsMouseDown

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 349 · function

```
bool UE::TweeningUtilsEditor::STweenSlider::IsMouseDown() const
```

AST · строки 349–352

```
351 Возвращает Pimpl->DragData.IsSet() || Pimpl->bStartedMouseDownOnPoint
```

<a id="sym-98318"></a>

## UE::TweeningUtilsEditor::STweenSlider::IsDragging

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 354 · function

```
bool UE::TweeningUtilsEditor::STweenSlider::IsDragging() const
```

AST · строки 354–357

```
356 Возвращает Pimpl->DragData && Pimpl->DragData->DelayedDrag.IsDragging()
```

<a id="sym-98319"></a>

## UE::TweeningUtilsEditor::STweenSlider::OnStartDragOp

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 359 · function

```
void UE::TweeningUtilsEditor::STweenSlider::OnStartDragOp() const
```

AST · строки 359–363

```
361 Вызывает Pimpl->DragData->EnterResponsiveMode()
362 Вызывает OnSliderDragStartedDelegate.ExecuteIfBound()
```

<a id="sym-98320"></a>

## UE::TweeningUtilsEditor::STweenSlider::HandlePickValueOfCurrentlyHoveredPoint

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 365 · function

```
void UE::TweeningUtilsEditor::STweenSlider::HandlePickValueOfCurrentlyHoveredPoint(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent) const
```

AST · строки 365–383

```
367 Объявляет — FTweenWidgetArgs& WidgetArgs = Pimpl->WidgetArgs;
368 Объявляет — FGeometry SliderArea, IconArea;
369 Объявляет — TArray<FGeometry> Points;
370 Объявляет — TArray<float> PointValues;
372 Вызывает GetSliderButtonGeometry(Pimpl->AnimatedCurrentSliderPosition, InGeometry, WidgetArgs, SliderArea, IconArea)
373 Вызывает GetPointHitTestGeometry(InGeometry, WidgetArgs, Points, PointValues)
374 Объявляет — const FTweenSliderHoverState HoverState = GetHoverState(InMouseEvent.GetScreenSpacePosition(), SliderArea, Points);
376 Объявляет — const int32 HoverIndex = HoverState.HoveredPointIndex.Get(INDEX_NONE);
377 Если (PointValues.IsValidIndex(HoverIndex))
381   Вызывает OnPointValuePickedDelegate.ExecuteIfBound(AsymmetricToSymmetric(PointValues[HoverIndex]))
```

<a id="sym-98321"></a>

## UE::TweeningUtilsEditor::STweenSlider::GetToolTipText

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 385 · function

```
FText UE::TweeningUtilsEditor::STweenSlider::GetToolTipText() const
```

AST · строки 385–420

```
387 Объявляет — const auto ConvertSliderValue = [this](float Value) { // While sliding the button, the mouse is locked to the widget space (see LockMouseToWidget use above). // However, the mouse is missing a couple pixels on the left and right to fully reach -1 and 1 (it reaches e.g. ~0.978). // Since we display the value in the tooltip, we want the value to be rounded: It'd be weird if you fully move the slider all the way,
		// and it does not say 1; effectively, we lie to the user, but they won't be able to tell the difference. constexpr float RoundThreshold = 0.03f; const bool bRoundLower = Value < RoundThreshold; const bool bRoundUpper = 1 - Value < RoundThreshold; const float AdjustedValue = bRoundLower ? 0.0 : bRoundUpper ? 1.0 : Value; return MapSliderValueToBlendValueDelegate.Execute(AsymmetricToSymmetric(AdjustedValue)); };
401 Объявляет — const int32 HoveredIndex = Pimpl->HoverState.HoveredPointIndex.Get(INDEX_NONE);
402 Объявляет — const bool bIsHoveringPoint = Pimpl->PointSliderValues.IsValidIndex(HoveredIndex);
403 Если (bIsHoveringPoint)
405   Возвращает FText::Format( LOCTEXT("Tooltip.HoverPointFmt", "{0} blend value.\nClick to blend to this value."), ConvertSliderValue(Pimpl->PointSliderValues[HoveredIndex]) )
411 Если (Pimpl->HoverState.bIsSliderHovered && !IsDragging())
413   Возвращает LOCTEXT("Tooltip.DragSlider", "Drag to blend values.")
416 Возвращает FText::Format( LOCTEXT("Tooltip.CurrentBlendValue", "{0} blend value."), ConvertSliderValue(Pimpl->LastMousePositionOnSliderBar) )
```

<a id="sym-98322"></a>

## UE::TweeningUtilsEditor::STweenSlider::GetToolTipText::__anon96013dc80202

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/STweenSlider.cpp, строка 388 · function

```
UE::TweeningUtilsEditor::STweenSlider::GetToolTipText::__anon96013dc80202(float Value)
```

Лямбда AST · строки 388–399

```
387 Захват лямбды — [this]
393 Объявляет — constexpr float RoundThreshold = 0.03f;
394 Объявляет — const bool bRoundLower = Value < RoundThreshold;
395 Объявляет — const bool bRoundUpper = 1 - Value < RoundThreshold;
396 Объявляет — const float AdjustedValue = bRoundLower ? 0.0 : bRoundUpper ? 1.0 : Value;
398 Возвращает MapSliderValueToBlendValueDelegate.Execute(AsymmetricToSymmetric(AdjustedValue))
```

<a id="sym-98323"></a>

## UE::TweeningUtilsEditor::ComputeButtonSize

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 12 · function

```
FVector2D UE::TweeningUtilsEditor::ComputeButtonSize(const FTweenWidgetArgs & InWidgetArgs)
```

AST · строки 12–17

```
14 Объявляет — const FSlateBrush* SliderIconBrush = InWidgetArgs.SliderIconAttr.Get();
15 Объявляет — const FVector2D IconSize = SliderIconBrush ? SliderIconBrush->ImageSize : FVector2D::ZeroVector;
16 Возвращает IconSize + InWidgetArgs.Style->IconPadding.GetDesiredSize()
```

<a id="sym-98324"></a>

## UE::TweeningUtilsEditor::ComputeBarOffset

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 19 · function

```
FVector2D UE::TweeningUtilsEditor::ComputeBarOffset(const FTweenWidgetArgs & InWidgetArgs)
```

AST · строки 19–24

```
22 Объявляет — const FVector2D HalfButtonOffset { ComputeButtonSize(InWidgetArgs).X / 2.0, 0.0 };
23 Возвращает HalfButtonOffset
```

<a id="sym-98325"></a>

## UE::TweeningUtilsEditor::GetBarDimensions

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 26 · function

```
FVector2D UE::TweeningUtilsEditor::GetBarDimensions(const FGeometry & AllottedGeometry,const FTweenWidgetArgs & InWidgetArgs)
```

AST · строки 26–38

```
28 Объявляет — const FVector2D& Dimensions = InWidgetArgs.Style->BarDimensions;
33 Объявляет — const FVector2D BarSize = FVector2D{ FMath::Max(Dimensions.X, AllottedGeometry.GetLocalSize().X), Dimensions.Y };
35 Возвращает BarSize // Account for the offset (left) and inset (right); there needs to be enough space to fully drag the button to the left and right. - 2 * ComputeBarOffset(InWidgetArgs)
```

<a id="sym-98326"></a>

## UE::TweeningUtilsEditor::GetBarGeometry

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 40 · function

```
void UE::TweeningUtilsEditor::GetBarGeometry(const FGeometry & AllottedGeometry,const FTweenWidgetArgs & InWidgetArgs,FGeometry & OutBarArea)
```

AST · строки 40–46

```
42 Объявляет — const FVector2D BarSize = GetBarDimensions(AllottedGeometry, InWidgetArgs);
43 Записывает в OutBarArea значение AllottedGeometry.MakeChild( BarSize, FSlateLayoutTransform(ComputeBarOffset(InWidgetArgs) + FVector2D{ 0.f, AllottedGeometry.Size.Y / 2.f - BarSize.Y / 2.f }) )
```

<a id="sym-98327"></a>

## UE::TweeningUtilsEditor::MakeGeometryOnBar

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 48 · function

```
FGeometry UE::TweeningUtilsEditor::MakeGeometryOnBar(float InNormalizedBarPos,const FTweenWidgetArgs & InWidgetArgs,const FVector2D & InSize,const FGeometry & InAllottedGeometry)
```

AST · строки 48–62

```
52 Объявляет — const FVector2D Dimensions = GetBarDimensions(InAllottedGeometry, InWidgetArgs);
53 Объявляет — const float HorizontalOffset = Dimensions.X * InNormalizedBarPos - (InSize.X / 2.f);
54 Возвращает InAllottedGeometry.MakeChild( InSize, FSlateLayoutTransform(ComputeBarOffset(InWidgetArgs) // InAllottedGeometry.Size.Y / 2.f = vertical center of bar, // InSize.Y / 2.f = offset it needs to have from center of bar + FVector2D{ HorizontalOffset, InAllottedGeometry.Size.Y / 2.f - InSize.Y / 2.f } ) )
```

<a id="sym-98328"></a>

## UE::TweeningUtilsEditor::GetDragValueIndicationGeometry

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 64 · function

```
void UE::TweeningUtilsEditor::GetDragValueIndicationGeometry(const FGeometry & InAllottedGeometry,const FTweenWidgetArgs & InWidgetArgs,float InSliderPosition,FGeometry & OutDragValueIndication)
```

AST · строки 64–83

```
66 Объявляет — const FVector2D Dimensions = GetBarDimensions(InAllottedGeometry, InWidgetArgs);
68 Объявляет — const float RelativeWidth = InSliderPosition - 0.5f;
69 Объявляет — const float AbsoluteWidth = FMath::Abs(RelativeWidth) * Dimensions.X;
70 Объявляет — const bool bHasDraggedLeft = InSliderPosition < 0.5f;
71 Объявляет — const float StartPos = bHasDraggedLeft ? InSliderPosition : 0.5f;
73 Объявляет — const float HorizontalOffset = Dimensions.X * StartPos;
74 Объявляет — const FVector2D Size { AbsoluteWidth , Dimensions.Y };
75 Записывает в OutDragValueIndication значение InAllottedGeometry.MakeChild( Size, FSlateLayoutTransform(ComputeBarOffset(InWidgetArgs) // InAllottedGeometry.Size.Y / 2.f = vertical center of bar, // InSize.Y / 2.f = offset it needs to have from center of bar + FVector2D(HorizontalOffset, InAllottedGeometry.Size.Y / 2.f - Size.Y / 2.f) ) )
```

<a id="sym-98329"></a>

## UE::TweeningUtilsEditor::GetSliderButtonGeometry

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 85 · function

```
void UE::TweeningUtilsEditor::GetSliderButtonGeometry(float InNormalizedPosition,const FGeometry & InAllottedGeometry,const FTweenWidgetArgs & InWidgetArgs,FGeometry & OutSliderArea,FGeometry & OutIconArea)
```

AST · строки 85–95

```
89 Записывает в OutSliderArea значение MakeGeometryOnBar(InNormalizedPosition, InWidgetArgs, ComputeButtonSize(InWidgetArgs), InAllottedGeometry)
91 Объявляет — const FSlateBrush* SliderIconBrush = InWidgetArgs.SliderIconAttr.Get();
92 Записывает в OutIconArea значение SliderIconBrush ? MakeGeometryOnBar(InNormalizedPosition, InWidgetArgs, SliderIconBrush->ImageSize, InAllottedGeometry) : InAllottedGeometry.MakeChild(FVector2D::ZeroVector, FSlateLayoutTransform(FVector2D::ZeroVector))
```

<a id="sym-98330"></a>

## UE::TweeningUtilsEditor::EnumeratePoints

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 98 · function

```
requires std::is_invocable_v<TCallback,float,EPointType> void UE::TweeningUtilsEditor::EnumeratePoints(const FTweenWidgetArgs & InWidgetArgs,TCallback && AddPoint)
```

AST · строки 98–130

```
100 Вызывает AddPoint(0.f, EPointType::End)
101 Вызывает AddPoint(1.f, EPointType::End)
103 Если (InWidgetArgs.ScaleRenderModeAttr.Get() == ETweenScaleMode::Normalized)
106   Цикл — for (int32 PointIndex = 1; PointIndex < 8; ++PointIndex)
108     Объявляет — const float Percentage = PointIndex / 8.f;
109     Вызывает AddPoint(Percentage, EPointType::Small)
112 Иначе
115   Цикл — for (int32 PointIndex = 1; PointIndex < 16; ++PointIndex)
117     Объявляет — const bool bShouldBeMediumPoint = PointIndex == 4 || PointIndex == 12;
118     Если (!bShouldBeMediumPoint)
120       Объявляет — const float Percentage = PointIndex / 16.0;
121       Вызывает AddPoint(Percentage, EPointType::Small)
125   Вызывает AddPoint(0.25f, EPointType::Medium)
126   Вызывает AddPoint(0.75f, EPointType::Medium)
129 Вызывает AddPoint(0.5f, EPointType::Medium)
```

<a id="sym-98331"></a>

## UE::TweeningUtilsEditor::GetPointStyleFromPointType

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 132 · function

```
const FTweenPointStyle * UE::TweeningUtilsEditor::GetPointStyleFromPointType(const FTweenSliderStyle & InStyle,EPointType PointType)
```

AST · строки 132–142

```
134 Операция — static_assert(static_cast<int32>(EPointType::Num) == 3, "Update this switch");
135 Выбор ветви — switch (PointType)
137   Ветка EPointType::Small
137     Возвращает &InStyle.SmallPoint
138   Ветка EPointType::Medium
138     Возвращает &InStyle.MediumPoint
139   Ветка EPointType::End
139     Возвращает &InStyle.EndPoint
140   Ветка default
140     Вызывает checkNoEntry()
140     Возвращает nullptr
```

<a id="sym-98332"></a>

## UE::TweeningUtilsEditor::GetPointSize

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 150 · function

```
FVector2D UE::TweeningUtilsEditor::GetPointSize(EHoverState HoverState,const FTweenPointStyle & Style)
```

AST · строки 150–159

```
152 Выбор ветви — switch (HoverState)
154   Ветка EHoverState::Normal
154     Возвращает Style.Normal.ImageSize
155   Ветка EHoverState::Hovered
155     Возвращает Style.Hovered.ImageSize
156   Ветка EHoverState::Pressed
156     Возвращает Style.Pressed.ImageSize
157   Ветка default
157     Вызывает checkNoEntry()
157     Возвращает FVector2d::ZeroVector
```

<a id="sym-98333"></a>

## UE::TweeningUtilsEditor::GetDrawnPointGeometry

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 161 · function

```
void UE::TweeningUtilsEditor::GetDrawnPointGeometry(const FGeometry & InAllottedGeometry,const FTweenWidgetArgs & InWidgetArgs,const FTweenSliderHoverState & InHoverState,bool bIsMouseButtonDown,TArray<FGeometry> & OutPoints,TArray<EPointType> & OutPointTypes,TArray<float> & OutNormalizedPositions)
```

AST · строки 161–190

```
167 Вызывает OutPoints.Reset()
168 Вызывает OutPointTypes.Reset()
169 Вызывает OutNormalizedPositions.Reset()
171 Объявляет — const int32 HoveredIndex = InHoverState.HoveredPointIndex.Get(INDEX_NONE);
172 Вызывает EnumeratePoints(InWidgetArgs, [&InAllottedGeometry, &InWidgetArgs, bIsMouseButtonDown, &OutPoints, &OutPointTypes, &OutNormalizedPositions, HoveredIndex] (float InPosition, EPointType PointType) { const int32 AddedPointIndex = OutPoints.Num(); const EHoverState PointHoverState = AddedPointIndex == HoveredIndex ? bIsMouseButtonDown ? EHoverState::Hovered : EHoverState::Pressed : EHoverState::Normal; const FVector2D Size = GetPointSize(PointHoverState, *GetPointStyleFromPointType(*InWidgetArgs.Style, PointType)); const FGeometry Geometry = MakeGeometryOnBar( InPosition, InWidgetArgs, Size, InAllottedGeometry ); OutPoints.Add(Geometry); OutPointTypes.Add(PointType); OutNormalizedPositions.Add(InPosition); })
```

<a id="sym-98334"></a>

## UE::TweeningUtilsEditor::GetDrawnPointGeometry::__anon6e5dc6540102

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 175 · function

```
UE::TweeningUtilsEditor::GetDrawnPointGeometry::__anon6e5dc6540102(float InPosition, EPointType PointType)
```

Лямбда AST · строки 175–189

```
173 Захват лямбды — [&InAllottedGeometry, &InWidgetArgs, bIsMouseButtonDown, &OutPoints, &OutPointTypes, &OutNormalizedPositions, HoveredIndex]
176 Объявляет — const int32 AddedPointIndex = OutPoints.Num();
177 Объявляет — const EHoverState PointHoverState = AddedPointIndex == HoveredIndex ? bIsMouseButtonDown ? EHoverState::Hovered : EHoverState::Pressed : EHoverState::Normal;
181 Объявляет — const FVector2D Size = GetPointSize(PointHoverState, *GetPointStyleFromPointType(*InWidgetArgs.Style, PointType));
182 Объявляет — const FGeometry Geometry = MakeGeometryOnBar( InPosition, InWidgetArgs, Size, InAllottedGeometry );
186 Вызывает OutPoints.Add(Geometry)
187 Вызывает OutPointTypes.Add(PointType)
188 Вызывает OutNormalizedPositions.Add(InPosition)
```

<a id="sym-98335"></a>

## UE::TweeningUtilsEditor::GetPointHitTestGeometry

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 192 · function

```
void UE::TweeningUtilsEditor::GetPointHitTestGeometry(const FGeometry & InAllottedGeometry,const FTweenWidgetArgs & InWidgetArgs,TArray<FGeometry> & OutPoints,TArray<float> & OutPointSliderValues)
```

AST · строки 192–210

```
196 Вызывает OutPoints.Reset()
197 Вызывает OutPointSliderValues.Reset()
199 Вызывает EnumeratePoints(InWidgetArgs, [&InAllottedGeometry, &InWidgetArgs, &OutPoints, &OutPointSliderValues](float InPosition, EPointType PointType) { const FVector2D& HitTestSize = GetPointStyleFromPointType(*InWidgetArgs.Style, PointType)->HitTestSize; const FGeometry Geometry = MakeGeometryOnBar( InPosition, InWidgetArgs, HitTestSize, InAllottedGeometry ); OutPoints.Add(Geometry); OutPointSliderValues.Add(InPosition); })
```

<a id="sym-98336"></a>

## UE::TweeningUtilsEditor::GetPointHitTestGeometry::__anon6e5dc6540202

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 201 · function

```
UE::TweeningUtilsEditor::GetPointHitTestGeometry::__anon6e5dc6540202(float InPosition, EPointType PointType)
```

Лямбда AST · строки 201–209

```
200 Захват лямбды — [&InAllottedGeometry, &InWidgetArgs, &OutPoints, &OutPointSliderValues]
202 Объявляет — const FVector2D& HitTestSize = GetPointStyleFromPointType(*InWidgetArgs.Style, PointType)->HitTestSize;
203 Объявляет — const FGeometry Geometry = MakeGeometryOnBar( InPosition, InWidgetArgs, HitTestSize, InAllottedGeometry );
207 Вызывает OutPoints.Add(Geometry)
208 Вызывает OutPointSliderValues.Add(InPosition)
```

<a id="sym-98337"></a>

## UE::TweeningUtilsEditor::GetPointHitTestGeometry

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 212 · function

```
void UE::TweeningUtilsEditor::GetPointHitTestGeometry(const FGeometry & InAllottedGeometry,const FTweenWidgetArgs & InWidgetArgs,TArray<FGeometry> & OutPoints)
```

AST · строки 212–226

```
214 Вызывает OutPoints.Reset()
216 Вызывает EnumeratePoints(InWidgetArgs, [&InAllottedGeometry, &InWidgetArgs, &OutPoints](float InPosition, EPointType PointType) { const FVector2D& HitTestSize = GetPointStyleFromPointType(*InWidgetArgs.Style, PointType)->HitTestSize; const FGeometry Geometry = MakeGeometryOnBar( InPosition, InWidgetArgs, HitTestSize, InAllottedGeometry ); OutPoints.Add(Geometry); })
```

<a id="sym-98338"></a>

## UE::TweeningUtilsEditor::GetPointHitTestGeometry::__anon6e5dc6540302

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 218 · function

```
UE::TweeningUtilsEditor::GetPointHitTestGeometry::__anon6e5dc6540302(float InPosition, EPointType PointType)
```

Лямбда AST · строки 218–225

```
217 Захват лямбды — [&InAllottedGeometry, &InWidgetArgs, &OutPoints]
219 Объявляет — const FVector2D& HitTestSize = GetPointStyleFromPointType(*InWidgetArgs.Style, PointType)->HitTestSize;
220 Объявляет — const FGeometry Geometry = MakeGeometryOnBar( InPosition, InWidgetArgs, HitTestSize, InAllottedGeometry );
224 Вызывает OutPoints.Add(Geometry)
```

<a id="sym-98339"></a>

## UE::TweeningUtilsEditor::GetPassedPointStates

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 228 · function

```
void UE::TweeningUtilsEditor::GetPassedPointStates(const TArray<float> & InNormalizedPositions,float InSliderPosition,TBitArray<> & OutPassedPoints)
```

AST · строки 228–240

```
230 Объявляет — const bool bIsDraggingLeft = InSliderPosition < 0.5f;
231 Перебор — for (const float Position : InNormalizedPositions)
233   Объявляет — const bool bIsLeft = Position < 0.5f;
234   Объявляет — const bool bIsPassedPoint = (bIsDraggingLeft && bIsLeft && InSliderPosition < Position) || (!bIsDraggingLeft && !bIsLeft && Position < InSliderPosition) // The center point is always passed. || FMath::IsNearlyEqual(Position, 0.5f);
238   Вызывает OutPassedPoints.Add(bIsPassedPoint)
```

<a id="sym-98340"></a>

## UE::TweeningUtilsEditor::GetHoverState

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 242 · function

```
FTweenSliderHoverState UE::TweeningUtilsEditor::GetHoverState(const FVector2D & InMouseScreenSpace,const FGeometry & InButtonArea,const TArray<FGeometry> & InPoints)
```

AST · строки 242–263

```
244 Объявляет — FTweenSliderHoverState Result;
246 Если (InButtonArea.IsUnderLocation(InMouseScreenSpace))
248   Записывает в Result.bIsSliderHovered значение true
250 Иначе
252   Цикл — for (int32 PointIndex = 0; PointIndex < InPoints.Num(); ++PointIndex)
254     Если (InPoints[PointIndex].IsUnderLocation(InMouseScreenSpace))
256       Записывает в Result.HoveredPointIndex значение PointIndex
257       Выходит из ближайшего цикла или switch — break;
262 Возвращает Result
```

<a id="sym-98341"></a>

## UE::TweeningUtilsEditor::DrawBar

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 265 · function

```
void UE::TweeningUtilsEditor::DrawBar(const FTweenSliderDrawArgs & InDrawArgs,const FTweenWidgetArgs & InWidgetArgs,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle)
```

AST · строки 265–282

```
273 Объявляет — const FTweenSliderStyle* Style = InWidgetArgs.Style;
275 Объявляет — const FSlateBrush* BarBrush = &Style->BarBrush;
276 Объявляет — const FLinearColor FinalBackgroundColor = InWidgetArgs.ColorAndOpacity.Get().GetColor(InWidgetStyle) * BarBrush->TintColor.GetColor(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint();
279 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, InDrawArgs.BarArea.ToPaintGeometry(), BarBrush, ESlateDrawEffect::None, FinalBackgroundColor )
```

<a id="sym-98342"></a>

## UE::TweeningUtilsEditor::DrawDragValueIndication

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 284 · function

```
void UE::TweeningUtilsEditor::DrawDragValueIndication(const FTweenSliderDrawArgs & InDrawArgs,const FTweenWidgetArgs & InWidgetArgs,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle)
```

AST · строки 284–306

```
292 Если (!InDrawArgs.bIsDragging)
294   Завершает вызов без значения
297 Объявляет — const FTweenSliderStyle* Style = InWidgetArgs.Style;
298 Объявляет — const FLinearColor BarColor = InWidgetArgs.ColorAndOpacity.Get().GetColor(InWidgetStyle) * InWidgetArgs.SliderColor.Get() * Style->PassedValueBackground.TintColor.GetColor(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint();
303 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, InDrawArgs.DragValueIndication.ToPaintGeometry(), &Style->PassedValueBackground, ESlateDrawEffect::None, BarColor )
```

<a id="sym-98343"></a>

## UE::TweeningUtilsEditor::GetPointBrush

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 311 · function

```
TPair<const FSlateBrush *,EUseSliderColor> UE::TweeningUtilsEditor::GetPointBrush(const FTweenSliderDrawArgs & InDrawArgs,const FTweenSliderStyle & Style,int32 Index)
```

AST · строки 311–335

```
315 Объявляет — const FTweenPointStyle* PointStyle = GetPointStyleFromPointType(Style, InDrawArgs.PointTypes[Index]);
317 Объявляет — const bool bIsPassedPoint = InDrawArgs.PassedPoints.IsValidIndex(Index) && InDrawArgs.PassedPoints[Index];
318 Если (bIsPassedPoint)
321   Возвращает { &PointStyle->PassedPoint, EUseSliderColor::No }
324 Если (InDrawArgs.bIsDragging || InDrawArgs.HoverState.HoveredPointIndex != Index)
326   Возвращает { &PointStyle->Normal , EUseSliderColor::Yes }
329 Если (InDrawArgs.bDrawButtonPressed)
332   Возвращает { &PointStyle->Pressed, EUseSliderColor::No }
334 Возвращает { &PointStyle->Hovered, EUseSliderColor::Yes }
```

<a id="sym-98344"></a>

## UE::TweeningUtilsEditor::DrawBarPoints

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 337 · function

```
void UE::TweeningUtilsEditor::DrawBarPoints(const FTweenSliderDrawArgs & InDrawArgs,const FTweenWidgetArgs & InWidgetArgs,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle)
```

AST · строки 337–362

```
345 Объявляет — const FTweenSliderStyle* Style = InWidgetArgs.Style;
346 Объявляет — const FLinearColor ColorAndOpacity = InWidgetArgs.ColorAndOpacity.Get().GetColor(InWidgetStyle);
347 Объявляет — const FLinearColor SliderColor = InWidgetArgs.SliderColor.Get();
349 Цикл — for (int32 PointIndex = 0; PointIndex < InDrawArgs.Points.Num(); ++PointIndex)
351   Объявляет — const FGeometry& PointGeometry = InDrawArgs.Points[PointIndex];
352   Объявляет — const auto[Brush, UseSliderColor] = GetPointBrush(InDrawArgs, *Style, PointIndex);
354   Объявляет — const FLinearColor PointColor = UseSliderColor == EUseSliderColor::Yes ? ColorAndOpacity * SliderColor * Brush->TintColor.GetColor(InWidgetStyle) : ColorAndOpacity * Brush->TintColor.GetColor(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint();
358   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, PointGeometry.ToPaintGeometry(), Brush, ESlateDrawEffect::None, PointColor )
```

<a id="sym-98345"></a>

## UE::TweeningUtilsEditor::DrawButton

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 364 · function

```
void UE::TweeningUtilsEditor::DrawButton(const FTweenSliderDrawArgs & InDrawArgs,const FTweenWidgetArgs & InWidgetArgs,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle)
```

AST · строки 364–402

```
372 Объявляет — const FTweenSliderStyle* Style = InWidgetArgs.Style;
374 Объявляет — const FSlateBrush* SliderIconBrush = InWidgetArgs.SliderIconAttr.Get();
375 Объявляет — const FSlateBrush* SliderButtonBrush = InDrawArgs.bDrawButtonPressed ? &Style->PressedSliderButton : InDrawArgs.HoverState.bIsSliderHovered ? &Style->HoveredSliderButton : &Style->NormalSliderButton;
379 Объявляет — const FSlateColor& BaseIconTint = InDrawArgs.bDrawButtonPressed ? Style->PressedIconTint : InDrawArgs.HoverState.bIsSliderHovered ? Style->HoveredIconTint : Style->NormalIconTint;
383 Объявляет — const FLinearColor ColorAndOpacity = InWidgetArgs.ColorAndOpacity.Get().GetColor(InWidgetStyle);
384 Объявляет — const FLinearColor ButtonTint = ColorAndOpacity * InWidgetArgs.SliderColor.Get() * SliderButtonBrush->TintColor.GetColor(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint();
387 Операция — ;
389 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, InDrawArgs.SliderArea.ToPaintGeometry(), SliderButtonBrush, ESlateDrawEffect::None, ButtonTint )
392 Если (SliderIconBrush)
394   Объявляет — const FLinearColor IconTint = ColorAndOpacity * BaseIconTint.GetColor(InWidgetStyle) * SliderIconBrush->TintColor.GetColor(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint();
398   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, InDrawArgs.IconArea.ToPaintGeometry(), SliderIconBrush, ESlateDrawEffect::None, IconTint )
```

<a id="sym-98346"></a>

## UE::TweeningUtilsEditor::DrawTweenSlider

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.cpp, строка 404 · function

```
int32 UE::TweeningUtilsEditor::DrawTweenSlider(const FTweenSliderDrawArgs & InDrawArgs,const FTweenWidgetArgs & InWidgetArgs,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle)
```

AST · строки 404–418

```
412 Вызывает DrawBar(InDrawArgs, InWidgetArgs, OutDrawElements, LayerId, InWidgetStyle)
413 Вызывает DrawDragValueIndication(InDrawArgs, InWidgetArgs, OutDrawElements, LayerId, InWidgetStyle)
414 Вызывает DrawBarPoints(InDrawArgs, InWidgetArgs, OutDrawElements, LayerId, InWidgetStyle)
415 Вызывает DrawButton(InDrawArgs, InWidgetArgs, OutDrawElements, LayerId, InWidgetStyle)
417 Возвращает LayerId
```

<a id="sym-98347"></a>

## UE::TweeningUtilsEditor::GetBarGeometry

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.h, строка 97 · prototype

```
void UE::TweeningUtilsEditor::GetBarGeometry(const FGeometry & AllottedGeometry,const FTweenWidgetArgs & InWidgetArgs,FGeometry & OutBarArea)
```

[Разбор связанной реализации](symbols-0099.md#sym-98326)

Комментарий исходника

```
Gets geometry of the background bar.
```

<a id="sym-98348"></a>

## UE::TweeningUtilsEditor::GetDragValueIndicationGeometry

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.h, строка 99 · prototype

```
void UE::TweeningUtilsEditor::GetDragValueIndicationGeometry(const FGeometry & InAllottedGeometry,const FTweenWidgetArgs & InWidgetArgs,float InSliderPosition,FGeometry & OutDragValueIndication)
```

[Разбор связанной реализации](symbols-0099.md#sym-98328)

Комментарий исходника

```
This widget is shown while dragging: it draws from the center to the slider.
```

<a id="sym-98349"></a>

## UE::TweeningUtilsEditor::GetSliderButtonGeometry

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.h, строка 103 · prototype

```
void UE::TweeningUtilsEditor::GetSliderButtonGeometry(float InNormalizedPosition,const FGeometry & InAllottedGeometry,const FTweenWidgetArgs & InWidgetArgs,FGeometry & OutSliderArea,FGeometry & OutIconArea)
```

[Разбор связанной реализации](symbols-0099.md#sym-98329)

Комментарий исходника

```
Computes the geometry for the slider button
```

<a id="sym-98350"></a>

## UE::TweeningUtilsEditor::GetDrawnPointGeometry

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.h, строка 108 · prototype

```
void UE::TweeningUtilsEditor::GetDrawnPointGeometry(const FGeometry & InAllottedGeometry,const FTweenWidgetArgs & InWidgetArgs,const FTweenSliderHoverState & InHoverState,bool bIsMouseButtonDown,TArray<FGeometry> & OutPoints,TArray<EPointType> & OutPointTypes,TArray<float> & OutNormalizedPositions)
```

[Разбор связанной реализации](symbols-0099.md#sym-98333)

Комментарий исходника

```
Gets the drawn geometry of the points on the bar.
```

<a id="sym-98351"></a>

## UE::TweeningUtilsEditor::GetPointHitTestGeometry

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.h, строка 114 · prototype

```
void UE::TweeningUtilsEditor::GetPointHitTestGeometry(const FGeometry & InAllottedGeometry,const FTweenWidgetArgs & InWidgetArgs,TArray<FGeometry> & OutPoints,TArray<float> & OutPointSliderValues)
```

[Разбор связанной реализации](symbols-0099.md#sym-98335)

Комментарий исходника

```
Gets the point geometry for doing hit tests with.
```

<a id="sym-98352"></a>

## UE::TweeningUtilsEditor::GetPointHitTestGeometry

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.h, строка 119 · prototype

```
void UE::TweeningUtilsEditor::GetPointHitTestGeometry(const FGeometry & InAllottedGeometry,const FTweenWidgetArgs & InWidgetArgs,TArray<FGeometry> & OutPoints)
```

[Разбор связанной реализации](symbols-0099.md#sym-98337)

Комментарий исходника

```
Util overload for when the caller does not care about the point values.
```

<a id="sym-98353"></a>

## UE::TweeningUtilsEditor::GetPassedPointStates

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.h, строка 124 · prototype

```
void UE::TweeningUtilsEditor::GetPassedPointStates(const TArray<float> & InNormalizedPositions,float InSliderPosition,TBitArray<> & OutPassedPoints)
```

[Разбор связанной реализации](symbols-0099.md#sym-98339)

Комментарий исходника

```
Computes the points that have been passed by the slider while dragging.
```

<a id="sym-98354"></a>

## UE::TweeningUtilsEditor::GetHoverState

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.h, строка 126 · prototype

```
FTweenSliderHoverState UE::TweeningUtilsEditor::GetHoverState(const FVector2D & InMouseScreenSpace,const FGeometry & InButtonArea,const TArray<FGeometry> & InPoints)
```

[Разбор связанной реализации](symbols-0099.md#sym-98340)

Комментарий исходника

```
Computes the hover state.
```

<a id="sym-98355"></a>

## UE::TweeningUtilsEditor::DrawTweenSlider

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderDrawUtils.h, строка 132 · prototype

```
int32 UE::TweeningUtilsEditor::DrawTweenSlider(const FTweenSliderDrawArgs & InDrawArgs,const FTweenWidgetArgs & InWidgetArgs,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle)
```

[Разбор связанной реализации](symbols-0099.md#sym-98346)

Комментарий исходника

```
Draws a tween slider.
@return The max LayerId that was drawn onto.
```

<a id="sym-98356"></a>

## FTweenPointStyle::FTweenPointStyle

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderStyle.cpp, строка 15 · prototype

```
FTweenPointStyle::FTweenPointStyle()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-98357"></a>

## FTweenPointStyle::FTweenPointStyle

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderStyle.cpp, строка 17 · function

```
FTweenPointStyle::FTweenPointStyle(const FVector2D & InNormalSize,const FVector2D & InHoveredSize,const FVector2D & InPressedSize,const FVector2D & InHitSize)
```

AST · строки 17–25

```
20 Инициализирует — : Normal(static_cast<FSlateBrush>(FSlateImageBrush(NAME_None, InNormalSize, FStyleColors::ForegroundHover))) , Hovered(static_cast<FSlateBrush>(FSlateImageBrush(NAME_None, InHoveredSize, FStyleColors::ForegroundHover))) , Pressed(static_cast<FSlateBrush>(FSlateImageBrush(NAME_None, InPressedSize, FStyleColors::White))) , PassedPoint(static_cast<FSlateBrush>(FSlateImageBrush(NAME_None, InNormalSize, FStyleColors::White))) , HitTestSize(InHitSize)
25 Пустое тело функции.
```

<a id="sym-98358"></a>

## FTweenPointStyle::GetResources

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderStyle.cpp, строка 27 · function

```
void FTweenPointStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

AST · строки 27–33

```
29 Вызывает OutBrushes.Add(&Normal)
30 Вызывает OutBrushes.Add(&Hovered)
31 Вызывает OutBrushes.Add(&Pressed)
32 Вызывает OutBrushes.Add(&PassedPoint)
```

<a id="sym-98359"></a>

## FTweenSliderStyle::FTweenSliderStyle

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderStyle.cpp, строка 35 · function

```
FTweenSliderStyle::FTweenSliderStyle()
```

AST · строки 35–50

```
36 Инициализирует — : BarDimensions(200.0, 12.0) , BarBrush(static_cast<FSlateBrush>(FSlateColorBrush(FStyleColors::Black))) , NormalSliderButton(static_cast<FSlateBrush>(FSlateRoundedBoxBrush(FStyleColors::ForegroundHover, 5.0f, FStyleColors::Transparent, 0.f))) , HoveredSliderButton(static_cast<FSlateBrush>(FSlateRoundedBoxBrush(FStyleColors::ForegroundHover, 5.0f, FStyleColors::Transparent, 0.f))) , PressedSliderButton(static_cast<FSlateBrush>(FSlateRoundedBoxBrush(FStyleColors::Foreground, 5.0f, FStyleColors::Transparent, 0.f))) , NormalIconTint(FStyleColors::Black) , HoveredIconTint(FStyleColors::White) , PressedIconTint(FStyleColors::White) , SmallPoint({ 4.0, 4.0 }, { 6.0, 6.0 }, { 6.0, 6.0 }, { 10.0, 12.0 }) , MediumPoint({ 4.0, 8.0 }, { 6.0, 10.0 }, { 6.0, 10.0 }, { 10.0, 12.0 }) , EndPoint({ 4.0, 12.0 }, { 6.0, 14.0 }, { 6.0, 14.0 }, { 10.0, 12.0 }) , PassedValueBackground(static_cast<FSlateBrush>(FSlateColorBrush(FLinearColor(1.f, 1.f, 1.f, 0.3f)))) , IconPadding(4.f, 2.f)
49 Пустое тело функции.
```

<a id="sym-98360"></a>

## FTweenSliderStyle::GetResources

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderStyle.cpp, строка 52 · function

```
void FTweenSliderStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

AST · строки 52–62

```
54 Вызывает OutBrushes.Add(&BarBrush)
55 Вызывает OutBrushes.Add(&NormalSliderButton)
56 Вызывает OutBrushes.Add(&HoveredSliderButton)
57 Вызывает OutBrushes.Add(&PressedSliderButton)
58 Вызывает OutBrushes.Add(&PassedValueBackground)
59 Вызывает SmallPoint.GetResources(OutBrushes)
60 Вызывает MediumPoint.GetResources(OutBrushes)
61 Вызывает EndPoint.GetResources(OutBrushes)
```

<a id="sym-98361"></a>

## FTweenSliderStyle::GetDefault

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Private/Widgets/TweenSliderStyle.cpp, строка 64 · function

```
const FTweenSliderStyle & FTweenSliderStyle::GetDefault()
```

Границы Ctags · строки 64–68

```
66 Объявляет — static FTweenSliderStyle Default;
67 Возвращает Default
```

<a id="sym-98362"></a>

## UE::TweeningUtilsEditor::ITweenModelContainer::ForEachModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/ITweenModelContainer.h, строка 28 · prototype

```
void UE::TweeningUtilsEditor::ITweenModelContainer::ForEachModel(const TFunctionRef<void (FTweenModel &)> InConsumer) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-98363"></a>

## UE::TweeningUtilsEditor::ITweenModelContainer::GetModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/ITweenModelContainer.h, строка 31 · prototype

```
FTweenModel * UE::TweeningUtilsEditor::ITweenModelContainer::GetModel(int32 InIndex) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-98364"></a>

## UE::TweeningUtilsEditor::ITweenModelContainer::NumModels

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/ITweenModelContainer.h, строка 33 · prototype

```
int32 UE::TweeningUtilsEditor::ITweenModelContainer::NumModels() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-98365"></a>

## UE::TweeningUtilsEditor::ITweenModelContainer::IndexOf

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/ITweenModelContainer.h, строка 35 · prototype

```
int32 UE::TweeningUtilsEditor::ITweenModelContainer::IndexOf(const FTweenModel & InTweenModel) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98166)

Комментарий исходника

```
@return The index of InTweenModel if found and INDEX_NONE if not.
```

<a id="sym-98366"></a>

## UE::TweeningUtilsEditor::ITweenModelContainer::IsValidIndex

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/ITweenModelContainer.h, строка 37 · function

```
bool UE::TweeningUtilsEditor::ITweenModelContainer::IsValidIndex(int32 InIndex) const
```

AST · строки 37–37

```
37 Возвращает InIndex >= 0 && InIndex < NumModels()
```

<a id="sym-98367"></a>

## UE::TweeningUtilsEditor::ITweenModelContainer::Contains

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/ITweenModelContainer.h, строка 39 · function

```
bool UE::TweeningUtilsEditor::ITweenModelContainer::Contains(const FTweenModel & InTweenModel) const
```

AST · строки 39–39

```
39 Возвращает IsValidIndex(IndexOf(InTweenModel))
```

<a id="sym-98368"></a>

## UE::TweeningUtilsEditor::ITweenModelContainer::GetCommandForModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/ITweenModelContainer.h, строка 42 · prototype

```
TSharedPtr<FUICommandInfo> UE::TweeningUtilsEditor::ITweenModelContainer::GetCommandForModel(const FTweenModel & InTweenModel) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-98369"></a>

## UE::TweeningUtilsEditor::ITweenModelContainer::GetIconForModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/ITweenModelContainer.h, строка 45 · prototype

```
const FSlateBrush * UE::TweeningUtilsEditor::ITweenModelContainer::GetIconForModel(const FTweenModel & InTweenModel) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-98370"></a>

## UE::TweeningUtilsEditor::ITweenModelContainer::GetColorForModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/ITweenModelContainer.h, строка 47 · prototype

```
FLinearColor UE::TweeningUtilsEditor::ITweenModelContainer::GetColorForModel(const FTweenModel & InTweenModel) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-98371"></a>

## UE::TweeningUtilsEditor::ITweenModelContainer::GetLabelForModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/ITweenModelContainer.h, строка 50 · prototype

```
FText UE::TweeningUtilsEditor::ITweenModelContainer::GetLabelForModel(const FTweenModel & InTweenModel) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-98372"></a>

## UE::TweeningUtilsEditor::ITweenModelContainer::GetToolTipForModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/ITweenModelContainer.h, строка 52 · prototype

```
FText UE::TweeningUtilsEditor::ITweenModelContainer::GetToolTipForModel(const FTweenModel & InTweenModel) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-98373"></a>

## UE::TweeningUtilsEditor::ITweenModelContainer::GetModelIdentifier

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/ITweenModelContainer.h, строка 55 · prototype

```
FString UE::TweeningUtilsEditor::ITweenModelContainer::GetModelIdentifier(const FTweenModel & InTweenModel) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-98374"></a>

## UE::TweeningUtilsEditor::ITweenModelContainer::FindModelByIdentifier

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/ITweenModelContainer.h, строка 57 · prototype

```
FTweenModel * UE::TweeningUtilsEditor::ITweenModelContainer::FindModelByIdentifier(const FString & InIdentifier)
```

[Разбор связанной реализации](symbols-0099.md#sym-98167)

Комментарий исходника

```
@return The function identified by the InIdentifier (as returned by a call to GetFunctionIdentifier).
```

<a id="sym-98375"></a>

## UE::TweeningUtilsEditor::ITweenModelContainer::~ITweenModelContainer

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/ITweenModelContainer.h, строка 59 · prototype

```
UE::TweeningUtilsEditor::ITweenModelContainer::~ITweenModelContainer()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-98376"></a>

## UE::TweeningUtilsEditor::BlendFunctionToString

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/KeyBlendingAbstraction.h, строка 50 · prototype

```
FString UE::TweeningUtilsEditor::BlendFunctionToString(EBlendFunction InFunction)
```

[Разбор связанной реализации](symbols-0099.md#sym-98172)

Комментарий исходника

```
@return Converts InFunction to a string
```

<a id="sym-98377"></a>

## UE::TweeningUtilsEditor::LexBlendFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/KeyBlendingAbstraction.h, строка 52 · prototype

```
TOptional<EBlendFunction> UE::TweeningUtilsEditor::LexBlendFunction(const FString & InString)
```

[Разбор связанной реализации](symbols-0099.md#sym-98173)

Комментарий исходника

```
@return The EBlendFunction encoded by InString.
```

<a id="sym-98378"></a>

## UE::TweeningUtilsEditor::GetCommandForBlendFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/KeyBlendingAbstraction.h, строка 55 · prototype

```
TSharedPtr<FUICommandInfo> UE::TweeningUtilsEditor::GetCommandForBlendFunction(EBlendFunction InFunction)
```

[Разбор связанной реализации](symbols-0099.md#sym-98174)

Комментарий исходника

```
@return The command that is used to select the function in most UI.
```

<a id="sym-98379"></a>

## UE::TweeningUtilsEditor::GetUntintedIconForTweenFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/KeyBlendingAbstraction.h, строка 57 · prototype

```
const FSlateBrush * UE::TweeningUtilsEditor::GetUntintedIconForTweenFunction(EBlendFunction InFunction)
```

[Разбор связанной реализации](symbols-0099.md#sym-98175)

Комментарий исходника

```
@return The un-tinted icon to display the function in the UI with
```

<a id="sym-98380"></a>

## UE::TweeningUtilsEditor::GetTintColorForTweenFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/KeyBlendingAbstraction.h, строка 59 · prototype

```
FLinearColor UE::TweeningUtilsEditor::GetTintColorForTweenFunction(EBlendFunction InFunction)
```

[Разбор связанной реализации](symbols-0099.md#sym-98176)

Комментарий исходника

```
@return The color that represents the function in the UI
```

<a id="sym-98381"></a>

## UE::TweeningUtilsEditor::GetLabelForBlendFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/KeyBlendingAbstraction.h, строка 62 · prototype

```
FText UE::TweeningUtilsEditor::GetLabelForBlendFunction(EBlendFunction InFunction)
```

[Разбор связанной реализации](symbols-0099.md#sym-98177)

Комментарий исходника

```
@return The full label to display in the function with, e.g. "Push / Pull"
```

<a id="sym-98382"></a>

## UE::TweeningUtilsEditor::GetAbbreviationForBlendFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/KeyBlendingAbstraction.h, строка 64 · prototype

```
FText UE::TweeningUtilsEditor::GetAbbreviationForBlendFunction(EBlendFunction InFunction)
```

[Разбор связанной реализации](symbols-0099.md#sym-98178)

Комментарий исходника

```
@return The short label to display in the function with, e.g. "PP" (for Push / Pull)
```

<a id="sym-98383"></a>

## UE::TweeningUtilsEditor::GetDescriptionForBlendFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/KeyBlendingAbstraction.h, строка 66 · prototype

```
FText UE::TweeningUtilsEditor::GetDescriptionForBlendFunction(EBlendFunction InFunction)
```

[Разбор связанной реализации](symbols-0099.md#sym-98179)

Комментарий исходника

```
@return The description of the function
```

<a id="sym-98384"></a>

## UE::TweeningUtilsEditor::ForEachBlendFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/KeyBlendingAbstraction.h, строка 70 · prototype

```
requires std::is_invocable_v<TCallback,EBlendFunction> void UE::TweeningUtilsEditor::ForEachBlendFunction(TCallback && InCallback)
```

[Разбор связанной реализации](symbols-0099.md#sym-98386)

Комментарий исходника

```
Iterates through all blend function types.
```

<a id="sym-98385"></a>

## UE::TweeningUtilsEditor::ForEachBlendFunctionBreakable

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/KeyBlendingAbstraction.h, строка 75 · prototype

```
requires std::is_invocable_r_v<EBreakBehavior,TCallback,EBlendFunction> void UE::TweeningUtilsEditor::ForEachBlendFunctionBreakable(TCallback && InCallback)
```

[Разбор связанной реализации](symbols-0099.md#sym-98388)

Комментарий исходника

```
Iterates through all blend function types with the ability to break.
```

<a id="sym-98386"></a>

## UE::TweeningUtilsEditor::ForEachBlendFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/KeyBlendingAbstraction.h, строка 81 · function

```
requires std::is_invocable_v<TCallback,EBlendFunction> void UE::TweeningUtilsEditor::ForEachBlendFunction(TCallback && InCallback)
```

AST · строки 81–87

```
83 Вызывает ForEachBlendFunctionBreakable([&InCallback](EBlendFunction BlendFunction) { InCallback(BlendFunction); return EBreakBehavior::Continue; })
```

<a id="sym-98387"></a>

## UE::TweeningUtilsEditor::ForEachBlendFunction::__anon6d6246fa0102

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/KeyBlendingAbstraction.h, строка 84 · function

```
UE::TweeningUtilsEditor::ForEachBlendFunction::__anon6d6246fa0102(EBlendFunction BlendFunction)
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [&InCallback]
85 Вызывает InCallback(BlendFunction)
85 Возвращает EBreakBehavior::Continue
```

<a id="sym-98388"></a>

## UE::TweeningUtilsEditor::ForEachBlendFunctionBreakable

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/KeyBlendingAbstraction.h, строка 89 · function

```
requires std::is_invocable_r_v<EBreakBehavior,TCallback,EBlendFunction> void UE::TweeningUtilsEditor::ForEachBlendFunctionBreakable(TCallback && InCallback)
```

AST · строки 89–98

```
91 Цикл — for (int32 Index = 0; Index < static_cast<int32>(EBlendFunction::Num); ++Index)
93   Если (InCallback(static_cast<EBlendFunction>(Index)) == EBreakBehavior::Break)
95     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-98389"></a>

## UE::TweeningUtilsEditor::FTweenModelArray::FTweenModelArray

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenModelArray.h, строка 19 · function

```
UE::TweeningUtilsEditor::FTweenModelArray::FTweenModelArray(TArray<FTweenModelUIEntry> InTweenModels)
```

AST · строки 19–19

```
19 Инициализирует — : TweenModels(MoveTemp(InTweenModels))
19 Пустое тело функции.
```

<a id="sym-98390"></a>

## UE::TweeningUtilsEditor::FTweenModelArray::ForEachModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenModelArray.h, строка 22 · prototype

```
UE_API void UE::TweeningUtilsEditor::FTweenModelArray::ForEachModel(const TFunctionRef<void (FTweenModel &)> InConsumer) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98180)

Комментарий исходника

```
~ Begin FTweenModelContainer Interface
```

<a id="sym-98391"></a>

## UE::TweeningUtilsEditor::FTweenModelArray::GetModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenModelArray.h, строка 23 · prototype

```
UE_API FTweenModel * UE::TweeningUtilsEditor::FTweenModelArray::GetModel(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98181)

<a id="sym-98392"></a>

## UE::TweeningUtilsEditor::FTweenModelArray::NumModels

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenModelArray.h, строка 24 · function

```
int32 UE::TweeningUtilsEditor::FTweenModelArray::NumModels() const
```

Возвращает результат TweenModels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TweenModels.Num()
```

<a id="sym-98393"></a>

## UE::TweeningUtilsEditor::FTweenModelArray::GetCommandForModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenModelArray.h, строка 25 · prototype

```
UE_API TSharedPtr<FUICommandInfo> UE::TweeningUtilsEditor::FTweenModelArray::GetCommandForModel(const FTweenModel & InTweenModel) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98182)

<a id="sym-98394"></a>

## UE::TweeningUtilsEditor::FTweenModelArray::GetIconForModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenModelArray.h, строка 26 · prototype

```
UE_API const FSlateBrush * UE::TweeningUtilsEditor::FTweenModelArray::GetIconForModel(const FTweenModel & InTweenModel) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98183)

<a id="sym-98395"></a>

## UE::TweeningUtilsEditor::FTweenModelArray::GetColorForModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenModelArray.h, строка 27 · prototype

```
UE_API FLinearColor UE::TweeningUtilsEditor::FTweenModelArray::GetColorForModel(const FTweenModel & InTweenModel) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98184)

<a id="sym-98396"></a>

## UE::TweeningUtilsEditor::FTweenModelArray::GetLabelForModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenModelArray.h, строка 28 · prototype

```
UE_API FText UE::TweeningUtilsEditor::FTweenModelArray::GetLabelForModel(const FTweenModel & InTweenModel) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98185)

<a id="sym-98397"></a>

## UE::TweeningUtilsEditor::FTweenModelArray::GetToolTipForModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenModelArray.h, строка 29 · prototype

```
UE_API FText UE::TweeningUtilsEditor::FTweenModelArray::GetToolTipForModel(const FTweenModel & InTweenModel) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98186)

<a id="sym-98398"></a>

## UE::TweeningUtilsEditor::FTweenModelArray::GetModelIdentifier

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenModelArray.h, строка 30 · prototype

```
UE_API FString UE::TweeningUtilsEditor::FTweenModelArray::GetModelIdentifier(const FTweenModel & InTweenModel) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98187)

<a id="sym-98399"></a>

## UE::TweeningUtilsEditor::FTweenModelDisplayInfo::FTweenModelDisplayInfo

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenModelDisplayInfo.h, строка 30 · function

```
UE::TweeningUtilsEditor::FTweenModelDisplayInfo::FTweenModelDisplayInfo(TSharedPtr<FUICommandInfo> Command,const FSlateBrush * Brush,const FLinearColor & Color,const FText & Label,const FText & ToolTip,const FString & Identifier)
```

AST · строки 30–40

```
34 Инициализирует — : Command(MoveTemp(Command)) , Brush(Brush) , Color(Color) , Label(Label) , ToolTip(ToolTip) , Identifier(Identifier)
40 Пустое тело функции.
```

<a id="sym-98400"></a>

## UE::TweeningUtilsEditor::FTweenModelDisplayInfo::FTweenModelDisplayInfo

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenModelDisplayInfo.h, строка 42 · function

```
UE::TweeningUtilsEditor::FTweenModelDisplayInfo::FTweenModelDisplayInfo(EBlendFunction InBlendFunction)
```

AST · строки 42–51

```
43 Инициализирует — : FTweenModelDisplayInfo( GetCommandForBlendFunction(InBlendFunction), GetUntintedIconForTweenFunction(InBlendFunction), GetTintColorForTweenFunction(InBlendFunction), GetLabelForBlendFunction(InBlendFunction), GetDescriptionForBlendFunction(InBlendFunction), BlendFunctionToString(InBlendFunction) )
51 Пустое тело функции.
```

<a id="sym-98401"></a>

## UE::TweeningUtilsEditor::FTweenModelUIEntry::FTweenModelUIEntry

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenModelDisplayInfo.h, строка 60 · function

```
UE::TweeningUtilsEditor::FTweenModelUIEntry::FTweenModelUIEntry(TUniquePtr<FTweenModel> TweenModel,FTweenModelDisplayInfo DisplayInfo)
```

AST · строки 60–63

```
61 Инициализирует — : TweenModel(MoveTemp(TweenModel)) , DisplayInfo(MoveTemp(DisplayInfo))
63 Пустое тело функции.
```

<a id="sym-98402"></a>

## UE::TweeningUtilsEditor::TweenRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenRangeTemplates.h, строка 24 · prototype

```
double UE::TweeningUtilsEditor::TweenRange(double InBlendValue,const FBlendRangesData & AllBlendedKeys,const FContiguousKeys & CurrentBlendRange,int32 InCurrentKeyIndex)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0099.md#sym-98408) · [вариант 2](symbols-0099.md#sym-98409) · [вариант 3](symbols-0099.md#sym-98410) · [вариант 4](symbols-0099.md#sym-98411) · [вариант 5](symbols-0099.md#sym-98412) · [вариант 6](symbols-0099.md#sym-98413)

Комментарий исходника

```
Interface for applying "simple" blend function to range of keys.
Template specializations extract the required parameters and passes them to the underlying blend function.

This pattern is only possible with "simple" blend functions, i.e. those that only have the generic parameters described in KeyBlendingFunctions.h.
For these simple functions, all you need to do is specialize TweenRange and your function should then show up automatically, provided tools are
using ForEachCurveTweenable to go discover tween simple functions.

Some blend functions may require more arguments. For example, time offsetting / shifting would require caching underlying FCurveModel to be able
to evaluate arbitrary function values between the keys, etc.
```

<a id="sym-98403"></a>

## UE::TweeningUtilsEditor::SupportsTweenRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenRangeTemplates.h, строка 34 · prototype

```
bool UE::TweeningUtilsEditor::SupportsTweenRange(EBlendFunction BlendFunction)
```

[Разбор связанной реализации](symbols-0099.md#sym-98406)

Комментарий исходника

```
@return Whether this EBlendFunction supports simple tweening by using TweenRange.
Some blend functions require more arguments, like a cached curve, etc.
```

<a id="sym-98404"></a>

## UE::TweeningUtilsEditor::NumBlendFunctionsSupportingTweenRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenRangeTemplates.h, строка 36 · prototype

```
int32 UE::TweeningUtilsEditor::NumBlendFunctionsSupportingTweenRange()
```

[Разбор связанной реализации](symbols-0099.md#sym-98407)

Комментарий исходника

```
@return Number of functions for which SupportsTweenRange returns true.
```

<a id="sym-98405"></a>

## UE::TweeningUtilsEditor::ForEachCurveTweenable

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenRangeTemplates.h, строка 43 · prototype

```
void UE::TweeningUtilsEditor::ForEachCurveTweenable(TCallback && InCallback)
```

[Разбор связанной реализации](symbols-0099.md#sym-98414)

Комментарий исходника

```
Invokes InCallback for each EBlendFunction that TCurveTweener can be instantiated with.
InCallback must be a templated lambda, e.g. []<EBlendFunction Function>(){}.
```

<a id="sym-98406"></a>

## UE::TweeningUtilsEditor::SupportsTweenRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenRangeTemplates.h, строка 48 · function

```
bool UE::TweeningUtilsEditor::SupportsTweenRange(EBlendFunction BlendFunction)
```

AST · строки 48–67

```
51 Операция — static_assert( static_cast<int32>(EBlendFunction::Num) == 7, "Does the blend function you added support TweenRange? If so, specialize TweenRange and update this function." );
56 Выбор ветви — switch (BlendFunction)
58   Ветка EBlendFunction::BlendNeighbor
58     Операция — [[fallthrough]];
59   Ветка EBlendFunction::PushPull
59     Операция — [[fallthrough]];
60   Ветка EBlendFunction::BlendEase
60     Операция — [[fallthrough]];
61   Ветка EBlendFunction::ControlsToTween
61     Операция — [[fallthrough]];
62   Ветка EBlendFunction::BlendRelative
62     Операция — [[fallthrough]];
63   Ветка EBlendFunction::SmoothRough
64     Возвращает true
65   Ветка default
65     Возвращает false
```

<a id="sym-98407"></a>

## UE::TweeningUtilsEditor::NumBlendFunctionsSupportingTweenRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenRangeTemplates.h, строка 69 · function

```
int32 UE::TweeningUtilsEditor::NumBlendFunctionsSupportingTweenRange()
```

AST · строки 69–80

```
71 Объявляет — int32 Num = 0;
72 Цикл — for (int32 FuncIdx = 0; FuncIdx < static_cast<int32>(EBlendFunction::Num); ++FuncIdx)
74   Если (SupportsTweenRange(static_cast<EBlendFunction>(FuncIdx)))
76     Операция — ++Num
79 Возвращает Num
```

<a id="sym-98408"></a>

## UE::TweeningUtilsEditor::TweenRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenRangeTemplates.h, строка 83 · function

```
double UE::TweeningUtilsEditor::TweenRange(double InBlendValue,const FBlendRangesData & AllBlendedKeys,const FContiguousKeys & CurrentBlendRange,int32 InCurrentKeyIndex)
```

AST · строки 83–92

```
89 Возвращает TweeningUtils::Blend_ControlsToTween( InBlendValue, AllBlendedKeys.GetBeforeBlendRange(CurrentBlendRange), AllBlendedKeys.GetAfterBlendRange(CurrentBlendRange) )
```

<a id="sym-98409"></a>

## UE::TweeningUtilsEditor::TweenRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenRangeTemplates.h, строка 95 · function

```
double UE::TweeningUtilsEditor::TweenRange(double InBlendValue,const FBlendRangesData & AllBlendedKeys,const FContiguousKeys & CurrentBlendRange,int32 InCurrentKeyIndex)
```

AST · строки 95–107

```
101 Возвращает TweeningUtils::Blend_PushPull( InBlendValue, AllBlendedKeys.GetBeforeBlendRange(CurrentBlendRange), AllBlendedKeys.GetCurrent(CurrentBlendRange, InCurrentKeyIndex), AllBlendedKeys.GetAfterBlendRange(CurrentBlendRange) )
```

<a id="sym-98410"></a>

## UE::TweeningUtilsEditor::TweenRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenRangeTemplates.h, строка 110 · function

```
double UE::TweeningUtilsEditor::TweenRange(double InBlendValue,const FBlendRangesData & AllBlendedKeys,const FContiguousKeys & CurrentBlendRange,int32 InCurrentKeyIndex)
```

AST · строки 110–122

```
116 Возвращает TweeningUtils::Blend_Neighbor( InBlendValue, AllBlendedKeys.GetBeforeBlendRange(CurrentBlendRange), AllBlendedKeys.GetCurrent(CurrentBlendRange, InCurrentKeyIndex), AllBlendedKeys.GetAfterBlendRange(CurrentBlendRange) )
```

<a id="sym-98411"></a>

## UE::TweeningUtilsEditor::TweenRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenRangeTemplates.h, строка 125 · function

```
double UE::TweeningUtilsEditor::TweenRange(double InBlendValue,const FBlendRangesData & AllBlendedKeys,const FContiguousKeys & CurrentBlendRange,int32 InCurrentKeyIndex)
```

AST · строки 125–139

```
131 Возвращает TweeningUtils::Blend_Relative( InBlendValue, AllBlendedKeys.GetBeforeBlendRange(CurrentBlendRange), AllBlendedKeys.GetFirstInBlendRange(CurrentBlendRange), AllBlendedKeys.GetCurrent(CurrentBlendRange, InCurrentKeyIndex), AllBlendedKeys.GetLastInBlendRange(CurrentBlendRange), AllBlendedKeys.GetAfterBlendRange(CurrentBlendRange) )
```

<a id="sym-98412"></a>

## UE::TweeningUtilsEditor::TweenRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenRangeTemplates.h, строка 142 · function

```
double UE::TweeningUtilsEditor::TweenRange(double InBlendValue,const FBlendRangesData & AllBlendedKeys,const FContiguousKeys & CurrentBlendRange,int32 InCurrentKeyIndex)
```

AST · строки 142–154

```
148 Возвращает TweeningUtils::Blend_Ease( InBlendValue, AllBlendedKeys.GetBeforeBlendRange(CurrentBlendRange), AllBlendedKeys.GetCurrent(CurrentBlendRange, InCurrentKeyIndex), AllBlendedKeys.GetAfterBlendRange(CurrentBlendRange) )
```

<a id="sym-98413"></a>

## UE::TweeningUtilsEditor::TweenRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenRangeTemplates.h, строка 157 · function

```
double UE::TweeningUtilsEditor::TweenRange(double InBlendValue,const FBlendRangesData & AllBlendedKeys,const FContiguousKeys & CurrentBlendRange,int32 InCurrentKeyIndex)
```

AST · строки 157–169

```
163 Возвращает TweeningUtils::Blend_SmoothRough( InBlendValue, AllBlendedKeys.GetBeforeCurrent(CurrentBlendRange, InCurrentKeyIndex), AllBlendedKeys.GetCurrent(CurrentBlendRange, InCurrentKeyIndex), AllBlendedKeys.GetAfterCurrent(CurrentBlendRange, InCurrentKeyIndex) )
```

<a id="sym-98414"></a>

## UE::TweeningUtilsEditor::ForEachCurveTweenable

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Abstraction/TweenRangeTemplates.h, строка 172 · function

```
void UE::TweeningUtilsEditor::ForEachCurveTweenable(TCallback && InCallback)
```

AST · строки 172–181

```
174 Операция — static_assert(NumBlendFunctionsSupportingTweenRange() == 6, "Extend this function with the enum entry you added.");
175 Вызывает InCallback.template operator()<EBlendFunction::BlendNeighbor>()
176 Вызывает InCallback.template operator()<EBlendFunction::PushPull>()
177 Вызывает InCallback.template operator()<EBlendFunction::BlendEase>()
178 Вызывает InCallback.template operator()<EBlendFunction::ControlsToTween>()
179 Вызывает InCallback.template operator()<EBlendFunction::BlendRelative>()
180 Вызывает InCallback.template operator()<EBlendFunction::SmoothRough>()
```

<a id="sym-98415"></a>

## UE::TweeningUtilsEditor::FContiguousKeys::FContiguousKeys

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 28 · function

```
UE::TweeningUtilsEditor::FContiguousKeys::FContiguousKeys(const TArray<FVector2d> & InAllKeyPositions,const TArray<int32> & InContiguousKeyIndices)
```

AST · строки 28–32

```
29 Инициализирует — : Indices(InContiguousKeyIndices) , PreviousIndex(InAllKeyPositions.IsValidIndex(Indices[0] - 1) ? Indices[0] - 1 : INDEX_NONE) , NextIndex(InAllKeyPositions.IsValidIndex(Indices[Indices.Num() -1] + 1) ? Indices[Indices.Num() -1] + 1 : INDEX_NONE)
32 Пустое тело функции.
```

<a id="sym-98416"></a>

## UE::TweeningUtilsEditor::FBlendRangesData::FBlendRangesData

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 52 · function

```
UE::TweeningUtilsEditor::FBlendRangesData::FBlendRangesData(const TArray<FVector2d> & InAllKeyPositions)
```

AST · строки 52–52

```
52 Инициализирует — : AllKeyPositions(InAllKeyPositions)
52 Пустое тело функции.
```

<a id="sym-98417"></a>

## UE::TweeningUtilsEditor::FBlendRangesData::GetBeforeBlendRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 55 · prototype

```
const FVector2d & UE::TweeningUtilsEditor::FBlendRangesData::GetBeforeBlendRange(const FContiguousKeys & InKeys) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98430)

Комментарий исходника

```
@return The key before the blend range defined by InKeys
```

<a id="sym-98418"></a>

## UE::TweeningUtilsEditor::FBlendRangesData::GetFirstInBlendRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 57 · prototype

```
const FVector2D & UE::TweeningUtilsEditor::FBlendRangesData::GetFirstInBlendRange(const FContiguousKeys & InKeys) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98431)

Комментарий исходника

```
@retuirn The first key that is blended in the specified range.
```

<a id="sym-98419"></a>

## UE::TweeningUtilsEditor::FBlendRangesData::GetBeforeCurrent

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 63 · prototype

```
const FVector2D & UE::TweeningUtilsEditor::FBlendRangesData::GetBeforeCurrent(const FContiguousKeys & InKeys,int32 InIndex) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98432)

Комментарий исходника

```
@param InIndex Index to InKeys.Indices.
@return Gets the key before the currently blended key. If the current key is the first in the blend range, this returns GetBeforeBlendRange.
```

<a id="sym-98420"></a>

## UE::TweeningUtilsEditor::FBlendRangesData::GetCurrent

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 67 · prototype

```
const FVector2D & UE::TweeningUtilsEditor::FBlendRangesData::GetCurrent(const FContiguousKeys & InKeys,int32 InIndex) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98433)

Комментарий исходника

```
@param InIndex Index to InKeys.Indices.
@return AllKeyPositions[Indices[Index]]
```

<a id="sym-98421"></a>

## UE::TweeningUtilsEditor::FBlendRangesData::GetAfterCurrent

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 72 · prototype

```
const FVector2D & UE::TweeningUtilsEditor::FBlendRangesData::GetAfterCurrent(const FContiguousKeys & InKeys,int32 InIndex) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98434)

Комментарий исходника

```
@param InIndex Index to InKeys.Indices.
@return Gets the key after the currently blended key. If the current key is the last in the blend range, this returns GetAfterBlendRange.
```

<a id="sym-98422"></a>

## UE::TweeningUtilsEditor::FBlendRangesData::GetLastInBlendRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 75 · prototype

```
const FVector2D & UE::TweeningUtilsEditor::FBlendRangesData::GetLastInBlendRange(const FContiguousKeys & InKeys) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98435)

Комментарий исходника

```
@retuirn The last key that is blended in the specified range.
```

<a id="sym-98423"></a>

## UE::TweeningUtilsEditor::FBlendRangesData::GetAfterBlendRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 77 · prototype

```
const FVector2d & UE::TweeningUtilsEditor::FBlendRangesData::GetAfterBlendRange(const FContiguousKeys & InKeys) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98436)

Комментарий исходника

```
@return The key after the blend range defined by InKeys
```

<a id="sym-98424"></a>

## UE::TweeningUtilsEditor::FBlendRangesData::AddBlendRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 79 · prototype

```
UE_API void UE::TweeningUtilsEditor::FBlendRangesData::AddBlendRange(const TArray<int32> & InContiguousKeyIndices)
```

[Разбор связанной реализации](symbols-0099.md#sym-98193)

<a id="sym-98425"></a>

## UE::TweeningUtilsEditor::FContiguousKeyMapping::FContiguousKeysArray::FContiguousKeysArray

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 90 · function

```
UE::TweeningUtilsEditor::FContiguousKeyMapping::FContiguousKeysArray::FContiguousKeysArray(const TArray<FKeyHandle> & InAllKeyHandles,const TArray<FVector2d> & InAllKeyPositions)
```

AST · строки 90–91

```
91 Инициализирует — : FBlendRangesData(InAllKeyPositions) , AllKeyHandles(InAllKeyHandles)
91 Пустое тело функции.
```

<a id="sym-98426"></a>

## UE::TweeningUtilsEditor::FContiguousKeyMapping::FContiguousKeysArray::AddBlendRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 93 · prototype

```
UE_API void UE::TweeningUtilsEditor::FContiguousKeyMapping::FContiguousKeysArray::AddBlendRange(const TArray<int32> & ContiguousKeyIndices)
```

[Разбор связанной реализации](symbols-0099.md#sym-98194)

<a id="sym-98427"></a>

## UE::TweeningUtilsEditor::FContiguousKeyMapping::FContiguousKeyMapping

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 96 · prototype

```
UE::TweeningUtilsEditor::FContiguousKeyMapping::FContiguousKeyMapping()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-98428"></a>

## UE::TweeningUtilsEditor::FContiguousKeyMapping::FContiguousKeyMapping

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 97 · prototype

```
UE_API UE::TweeningUtilsEditor::FContiguousKeyMapping::FContiguousKeyMapping(const FCurveEditor & InCurveEditor)
```

[Разбор связанной реализации](symbols-0099.md#sym-98195)

<a id="sym-98429"></a>

## UE::TweeningUtilsEditor::FContiguousKeyMapping::Append

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 100 · prototype

```
UE_API void UE::TweeningUtilsEditor::FContiguousKeyMapping::Append(const FCurveEditor & InCurveEditor,const FCurveModelID & InCurveId,TConstArrayView<FKeyHandle> InKeysToBlend)
```

[Разбор связанной реализации](symbols-0099.md#sym-98196)

Комментарий исходника

```
Appends keys from the given curve.
```

<a id="sym-98430"></a>

## UE::TweeningUtilsEditor::FBlendRangesData::GetBeforeBlendRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 108 · function

```
const FVector2d & UE::TweeningUtilsEditor::FBlendRangesData::GetBeforeBlendRange(const FContiguousKeys & InKeys) const
```

Границы Ctags · строки 108–112

```
110 Объявляет — const int32 BeforeIndex = InKeys.PreviousIndex != INDEX_NONE ? InKeys.PreviousIndex : InKeys.Indices[0];
111 Возвращает AllKeyPositions[BeforeIndex]
```

<a id="sym-98431"></a>

## UE::TweeningUtilsEditor::FBlendRangesData::GetFirstInBlendRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 114 · function

```
const FVector2D & UE::TweeningUtilsEditor::FBlendRangesData::GetFirstInBlendRange(const FContiguousKeys & InKeys) const
```

Границы Ctags · строки 114–117

```
116 Возвращает AllKeyPositions[InKeys.Indices[0]]
```

<a id="sym-98432"></a>

## UE::TweeningUtilsEditor::FBlendRangesData::GetBeforeCurrent

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 119 · function

```
const FVector2D & UE::TweeningUtilsEditor::FBlendRangesData::GetBeforeCurrent(const FContiguousKeys & InKeys,int32 InIndex) const
```

Границы Ctags · строки 119–122

```
121 Возвращает InIndex > 0 ? AllKeyPositions[InKeys.Indices[InIndex - 1]] : GetBeforeBlendRange(InKeys)
```

<a id="sym-98433"></a>

## UE::TweeningUtilsEditor::FBlendRangesData::GetCurrent

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 124 · function

```
const FVector2D & UE::TweeningUtilsEditor::FBlendRangesData::GetCurrent(const FContiguousKeys & InKeys,int32 InIndex) const
```

Границы Ctags · строки 124–127

```
126 Возвращает AllKeyPositions[InKeys.Indices[InIndex]]
```

<a id="sym-98434"></a>

## UE::TweeningUtilsEditor::FBlendRangesData::GetAfterCurrent

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 129 · function

```
const FVector2D & UE::TweeningUtilsEditor::FBlendRangesData::GetAfterCurrent(const FContiguousKeys & InKeys,int32 InIndex) const
```

Границы Ctags · строки 129–132

```
131 Возвращает InIndex < InKeys.Indices.Num() - 1 ? AllKeyPositions[InKeys.Indices[InIndex + 1]] : GetAfterBlendRange(InKeys)
```

<a id="sym-98435"></a>

## UE::TweeningUtilsEditor::FBlendRangesData::GetLastInBlendRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 134 · function

```
const FVector2D & UE::TweeningUtilsEditor::FBlendRangesData::GetLastInBlendRange(const FContiguousKeys & InKeys) const
```

Границы Ctags · строки 134–137

```
136 Возвращает AllKeyPositions[InKeys.Indices[InKeys.Indices.Num() - 1]]
```

<a id="sym-98436"></a>

## UE::TweeningUtilsEditor::FBlendRangesData::GetAfterBlendRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/ContiguousKeyMapping.h, строка 139 · function

```
const FVector2d & UE::TweeningUtilsEditor::FBlendRangesData::GetAfterBlendRange(const FContiguousKeys & InKeys) const
```

Границы Ctags · строки 139–143

```
141 Объявляет — const int32 AfterIndex = InKeys.NextIndex != INDEX_NONE ? InKeys.NextIndex : InKeys.Indices[InKeys.Indices.Num() - 1];
142 Возвращает AllKeyPositions[AfterIndex]
```

<a id="sym-98437"></a>

## UE::TweeningUtilsEditor::BlendCurves_BySingleKey

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/CurveBlending.h, строка 27 · prototype

```
bool UE::TweeningUtilsEditor::BlendCurves_BySingleKey(const FCurveEditor & InCurveEditor,const FContiguousKeyMapping & InKeySelection,TCallback && InBlendKeyCallback)
```

[Разбор связанной реализации](symbols-0099.md#sym-98439)

Комментарий исходника

```
Blends the specified keys by using a InBlendKeyCallback, which returns the new key value each key should have.
```

<a id="sym-98438"></a>

## UE::TweeningUtilsEditor::BlendCurve_ByKeyRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/CurveBlending.h, строка 48 · prototype

```
bool UE::TweeningUtilsEditor::BlendCurve_ByKeyRange(const FCurveEditor & InCurveEditor,const FContiguousKeyMapping & InKeySelection,TCallback && InBlendRangeCallback)
```

[Разбор связанной реализации](symbols-0099.md#sym-98441)

Комментарий исходника

```
Generic helper function that invokes InBlendRangeCallback for each unbroken sub-range of keys in each curve.
@return Whether any key value was changed.
```

<a id="sym-98439"></a>

## UE::TweeningUtilsEditor::BlendCurves_BySingleKey

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/CurveBlending.h, строка 54 · function

```
bool UE::TweeningUtilsEditor::BlendCurves_BySingleKey(const FCurveEditor & InCurveEditor,const FContiguousKeyMapping & InKeySelection,TCallback && InBlendKeyCallback)
```

AST · строки 54–74

```
56 Возвращает BlendCurve_ByKeyRange(InCurveEditor, InKeySelection, [&InBlendKeyCallback]( const FCurveModelID& CurveId, const FContiguousKeyMapping::FContiguousKeysArray& AllBlendedKeys, const FContiguousKeys& CurrentBlendRange, TArray<FKeyHandle>& OutKeyHandles, TArray<FKeyPosition>& OutKeyPositions ) { const TConstArrayView<FKeyHandle>& AllKeyHandles = AllBlendedKeys.AllKeyHandles; const TConstArrayView<int32> Indices = CurrentBlendRange.Indices; for (int32 Index = 0; Index < Indices.Num(); ++Index) { const double NewValue = InBlendKeyCallback(CurveId, AllBlendedKeys, CurrentBlendRange, Index); const FVector2D& CurrentKey = AllBlendedKeys.GetCurrent(CurrentBlendRange, Index); OutKeyPositions[Index] = FKeyPosition(CurrentKey.X, NewValue); OutKeyHandles[Index] = AllKeyHandles[Indices[Index]]; } })
```

<a id="sym-98440"></a>

## UE::TweeningUtilsEditor::BlendCurves_BySingleKey::__anon9cdea4130102

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/CurveBlending.h, строка 62 · function

```
UE::TweeningUtilsEditor::BlendCurves_BySingleKey::__anon9cdea4130102( const FCurveModelID& CurveId, const FContiguousKeyMapping::FContiguousKeysArray& AllBlendedKeys, const FContiguousKeys& CurrentBlendRange, TArray<FKeyHandle>& OutKeyHandles, TArray<FKeyPosition>& OutKeyPositions )
```

Лямбда AST · строки 62–73

```
57 Захват лямбды — [&InBlendKeyCallback]
63 Объявляет — const TConstArrayView<FKeyHandle>& AllKeyHandles = AllBlendedKeys.AllKeyHandles;
64 Объявляет — const TConstArrayView<int32> Indices = CurrentBlendRange.Indices;
66 Цикл — for (int32 Index = 0; Index < Indices.Num(); ++Index)
68   Объявляет — const double NewValue = InBlendKeyCallback(CurveId, AllBlendedKeys, CurrentBlendRange, Index);
69   Объявляет — const FVector2D& CurrentKey = AllBlendedKeys.GetCurrent(CurrentBlendRange, Index);
70   Записывает в OutKeyPositions[Index] значение FKeyPosition(CurrentKey.X, NewValue)
71   Записывает в OutKeyHandles[Index] значение AllKeyHandles[Indices[Index]]
```

<a id="sym-98441"></a>

## UE::TweeningUtilsEditor::BlendCurve_ByKeyRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/CurveBlending.h, строка 77 · function

```
bool UE::TweeningUtilsEditor::BlendCurve_ByKeyRange(const FCurveEditor & InCurveEditor,const FContiguousKeyMapping & InKeySelection,TCallback && InBlendRangeCallback)
```

AST · строки 77–107

```
79 Объявляет — bool bDidBlend = false;
81 Объявляет — TArray<FKeyHandle> KeyHandles;
82 Объявляет — TArray<FKeyPosition> KeyPositions;
83 Перебор — for (const TPair<FCurveModelID, FContiguousKeyMapping::FContiguousKeysArray>& KeysArray : InKeySelection.KeyMap)
85   Объявляет — const FCurveModelID& ModelId = KeysArray.Key;
86   Объявляет — FCurveModel* Curve = InCurveEditor.FindCurve(ModelId);
87   Если (!Curve)
89     Переходит к следующей итерации — continue;
92   Объявляет — const FContiguousKeyMapping::FContiguousKeysArray& CurveBlendedKeys = KeysArray.Value;
93   Перебор — for (const FContiguousKeys& BlendRange : CurveBlendedKeys.KeysArray)
95     Объявляет — const int32 NumIndices = BlendRange.Indices.Num();
96     Вызывает KeyHandles.SetNum(NumIndices)
97     Вызывает KeyPositions.SetNum(NumIndices)
99     Вызывает InBlendRangeCallback(ModelId, CurveBlendedKeys, BlendRange, KeyHandles, KeyPositions)
101     Вызывает Curve->SetKeyPositions(KeyHandles, KeyPositions)
102     Записывает в bDidBlend значение true
106 Возвращает bDidBlend
```

<a id="sym-98442"></a>

## UE::TweeningUtilsEditor::FCurveTimeOffsetTweenModel::FCurveTimeOffsetTweenModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/CurveTimeOffsetTweenModel.h, строка 23 · prototype

```
UE_API UE::TweeningUtilsEditor::FCurveTimeOffsetTweenModel::FCurveTimeOffsetTweenModel(TAttribute<TWeakPtr<FCurveEditor>> InWeakCurveEditor)
```

[Разбор связанной реализации](symbols-0099.md#sym-98197)

<a id="sym-98443"></a>

## UE::TweeningUtilsEditor::FCurveTimeOffsetTweenModel::StartBlendOperation

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/CurveTimeOffsetTweenModel.h, строка 26 · prototype

```
UE_API void UE::TweeningUtilsEditor::FCurveTimeOffsetTweenModel::StartBlendOperation()
```

[Разбор связанной реализации](symbols-0099.md#sym-98198)

Комментарий исходника

```
~ Begin FTweenModel Interface
```

<a id="sym-98444"></a>

## UE::TweeningUtilsEditor::FCurveTimeOffsetTweenModel::StopBlendOperation

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/CurveTimeOffsetTweenModel.h, строка 27 · prototype

```
UE_API void UE::TweeningUtilsEditor::FCurveTimeOffsetTweenModel::StopBlendOperation()
```

[Разбор связанной реализации](symbols-0099.md#sym-98199)

<a id="sym-98445"></a>

## UE::TweeningUtilsEditor::FCurveTimeOffsetTweenModel::BlendValues

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/CurveTimeOffsetTweenModel.h, строка 28 · prototype

```
UE_API void UE::TweeningUtilsEditor::FCurveTimeOffsetTweenModel::BlendValues(float InNormalizedValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98200)

<a id="sym-98446"></a>

## UE::TweeningUtilsEditor::TCurveTweenModel::SupportsTweenRange

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/CurveTweenModel.h, строка 20 · prototype

```
static_assert (,"This EBlendFunction does not support TweenRange<EBlendFunction>") UE::TweeningUtilsEditor::TCurveTweenModel::SupportsTweenRange(Func)
```

Реализация для этой записи пока не установлена.

<a id="sym-98447"></a>

## UE::TweeningUtilsEditor::TCurveTweenModel::TCurveTweenModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/CurveTweenModel.h, строка 23 · prototype

```
UE::TweeningUtilsEditor::TCurveTweenModel::TCurveTweenModel(TWeakPtr<FCurveEditor> InWeakCurveEditor)
```

[Разбор связанной реализации](symbols-0099.md#sym-98452)

<a id="sym-98448"></a>

## UE::TweeningUtilsEditor::TCurveTweenModel::HasAnythingToBlend

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/CurveTweenModel.h, строка 26 · prototype

```
bool UE::TweeningUtilsEditor::TCurveTweenModel::HasAnythingToBlend() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98453)

Комментарий исходника

```
@return Whether it makes sense to call StartBlendOperation, etc.
```

<a id="sym-98449"></a>

## UE::TweeningUtilsEditor::TCurveTweenModel::StartBlendOperation

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/CurveTweenModel.h, строка 29 · prototype

```
void UE::TweeningUtilsEditor::TCurveTweenModel::StartBlendOperation()
```

[Разбор связанной реализации](symbols-0099.md#sym-98454)

Комментарий исходника

```
~ Begin FTweenModel Interface
```

<a id="sym-98450"></a>

## UE::TweeningUtilsEditor::TCurveTweenModel::StopBlendOperation

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/CurveTweenModel.h, строка 30 · prototype

```
void UE::TweeningUtilsEditor::TCurveTweenModel::StopBlendOperation()
```

[Разбор связанной реализации](symbols-0099.md#sym-98455)

<a id="sym-98451"></a>

## UE::TweeningUtilsEditor::TCurveTweenModel::BlendValues

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/CurveTweenModel.h, строка 31 · prototype

```
void UE::TweeningUtilsEditor::TCurveTweenModel::BlendValues(float InNormalizedValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98456)

<a id="sym-98452"></a>

## UE::TweeningUtilsEditor::TCurveTweenModel::TCurveTweenModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/CurveTweenModel.h, строка 47 · function

```
UE::TweeningUtilsEditor::TCurveTweenModel::TCurveTweenModel(TWeakPtr<FCurveEditor> InWeakCurveEditor)
```

AST · строки 47–49

```
48 Инициализирует — : WeakCurveEditor(MoveTemp(InWeakCurveEditor))
49 Пустое тело функции.
```

<a id="sym-98453"></a>

## UE::TweeningUtilsEditor::TCurveTweenModel::HasAnythingToBlend

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/CurveTweenModel.h, строка 52 · function

```
bool UE::TweeningUtilsEditor::TCurveTweenModel::HasAnythingToBlend() const
```

AST · строки 52–56

```
54 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
55 Возвращает CurveEditor && !CurveEditor->GetSelection().IsEmpty()
```

<a id="sym-98454"></a>

## UE::TweeningUtilsEditor::TCurveTweenModel::StartBlendOperation

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/CurveTweenModel.h, строка 59 · function

```
void UE::TweeningUtilsEditor::TCurveTweenModel::StartBlendOperation()
```

AST · строки 59–63

```
61 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
62 Записывает в ContiguousKeySelection значение CurveEditor ? FContiguousKeyMapping(*CurveEditor) : FContiguousKeyMapping{}
```

<a id="sym-98455"></a>

## UE::TweeningUtilsEditor::TCurveTweenModel::StopBlendOperation

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/CurveTweenModel.h, строка 66 · function

```
void UE::TweeningUtilsEditor::TCurveTweenModel::StopBlendOperation()
```

AST · строки 66–71

```
68 Вызывает ContiguousKeySelection.KeyMap.Empty( ContiguousKeySelection.KeyMap.Num() )
```

<a id="sym-98456"></a>

## UE::TweeningUtilsEditor::TCurveTweenModel::BlendValues

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/CurveTweenModel.h, строка 74 · function

```
void UE::TweeningUtilsEditor::TCurveTweenModel::BlendValues(float InNormalizedValue)
```

AST · строки 74–92

```
76 Объявляет — const TSharedPtr<FCurveEditor> CurveEditor = WeakCurveEditor.Pin();
77 Если (!CurveEditor)
79   Завершает вызов без значения
82 Объявляет — const float ScaledBlendValue = ScaleBlendValue(InNormalizedValue);
83 Вызывает TweeningUtilsEditor::BlendCurves_BySingleKey(*CurveEditor, ContiguousKeySelection, [this, ScaledBlendValue]( const FCurveModelID&, const FContiguousKeyMapping::FContiguousKeysArray& AllBlendedKeys, const FContiguousKeys& CurrentBlendRange, int32 InCurrentKeyIndex ) { return TweenRange<BlendFunction>(ScaledBlendValue, AllBlendedKeys, CurrentBlendRange, InCurrentKeyIndex); })
```

<a id="sym-98457"></a>

## UE::TweeningUtilsEditor::TCurveTweenModel::BlendValues::__anon770337170102

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/CurveTweenModel.h, строка 89 · function

```
UE::TweeningUtilsEditor::TCurveTweenModel::BlendValues::__anon770337170102( const FCurveModelID&, const FContiguousKeyMapping::FContiguousKeysArray& AllBlendedKeys, const FContiguousKeys& CurrentBlendRange, int32 InCurrentKeyIndex )
```

Лямбда AST · строки 89–91

```
84 Захват лямбды — [this, ScaledBlendValue]
90 Возвращает TweenRange<BlendFunction>(ScaledBlendValue, AllBlendedKeys, CurrentBlendRange, InCurrentKeyIndex)
```

<a id="sym-98458"></a>

## UE::TweeningUtilsEditor::TTangentFlatteningTweenProxy::TTangentFlatteningTweenProxy

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/TangentFlatteningTweenProxy.h, строка 25 · function

```
UE::TweeningUtilsEditor::TTangentFlatteningTweenProxy::TTangentFlatteningTweenProxy(TAttribute<TWeakPtr<FCurveEditor>> WeakCurveEditorAttr,TArg &&...Arg)
```

AST · строки 25–30

```
26 Инициализирует — : TBase(Forward<TArg>(Arg)...) , WeakCurveEditor(MoveTemp(WeakCurveEditorAttr))
29 Вызывает check(WeakCurveEditorAttr.IsBound() || WeakCurveEditorAttr.IsSet())
```

<a id="sym-98459"></a>

## UE::TweeningUtilsEditor::TTangentFlatteningTweenProxy::StartBlendOperation

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/TangentFlatteningTweenProxy.h, строка 33 · function

```
void UE::TweeningUtilsEditor::TTangentFlatteningTweenProxy::StartBlendOperation()
```

AST · строки 33–42

```
35 Вызывает TBase::StartBlendOperation()
37 Если (const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Get().Pin())
39   Вызывает TangentTweener.ResetFromSelection(*CurveEditorPin)
40   Вызывает SingleKeyTangentTweener.ResetFromSelection(*CurveEditorPin)
```

<a id="sym-98460"></a>

## UE::TweeningUtilsEditor::TTangentFlatteningTweenProxy::BlendValues

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/TangentFlatteningTweenProxy.h, строка 43 · function

```
void UE::TweeningUtilsEditor::TTangentFlatteningTweenProxy::BlendValues(float InNormalizedValue)
```

AST · строки 43–61

```
45 Объявляет — using namespace CurveEditor;
47 Вызывает TBase::BlendValues(InNormalizedValue)
48 Если (const TSharedPtr<FCurveEditor> CurveEditorPin = WeakCurveEditor.Get().Pin())
50   Объявляет — const double FinalBlendValue = TBase::ScaleBlendValue(InNormalizedValue);
54   Объявляет — const bool bIsOvershooting = FMath::Abs(FinalBlendValue) > 1.f;
55   Объявляет — const bool bTopEdgeHasCrossedBottomEdge = bIsOvershooting;
56   Вызывает TangentTweener.ComputeMirroringParallel(*CurveEditorPin, bTopEdgeHasCrossedBottomEdge)
58   Объявляет — const ESide NeighborToBlendTowards = FinalBlendValue < 0.f ? ESide::Left : ESide::Right;
59   Вызывает SingleKeyTangentTweener.ComputeMirroringParallel(*CurveEditorPin, NeighborToBlendTowards)
```

<a id="sym-98461"></a>

## UE::TweeningUtilsEditor::TTransactionalTweenModelProxy::TTransactionalTweenModelProxy

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/TransactionalTweenModelProxy.h, строка 28 · function

```
UE::TweeningUtilsEditor::TTransactionalTweenModelProxy::TTransactionalTweenModelProxy(TAttribute<TWeakPtr<FCurveEditor>> InCurveEditorAttr,TArg &&...Arg)
```

AST · строки 28–31

```
29 Инициализирует — : TBase(Forward<TArg>(Arg)...) , CurveEditorAttr(MoveTemp(InCurveEditorAttr))
31 Пустое тело функции.
```

<a id="sym-98462"></a>

## UE::TweeningUtilsEditor::TTransactionalTweenModelProxy::StartBlendOperation

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/TransactionalTweenModelProxy.h, строка 34 · function

```
void UE::TweeningUtilsEditor::TTransactionalTweenModelProxy::StartBlendOperation()
```

AST · строки 34–44

```
36 Если (const TSharedPtr<FCurveEditor> CurveEditor = CurveEditorAttr.Get().Pin())
38   Вызывает InProgressTransaction.Emplace( CurveEditor::FCurvesSnapshotBuilder(CurveEditor).TrackAllCurves(), NSLOCTEXT("FTransactionalTweenModelProxy", "Transaction", "Blend values") )
43 Вызывает TBase::StartBlendOperation()
```

<a id="sym-98463"></a>

## UE::TweeningUtilsEditor::TTransactionalTweenModelProxy::StopBlendOperation

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/TransactionalTweenModelProxy.h, строка 45 · function

```
void UE::TweeningUtilsEditor::TTransactionalTweenModelProxy::StopBlendOperation()
```

AST · строки 45–49

```
47 Вызывает TBase::StopBlendOperation()
48 Вызывает InProgressTransaction.Reset()
```

<a id="sym-98464"></a>

## UE::TweeningUtilsEditor::FTweenModel::StartBlendOperation

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/TweenModel.h, строка 18 · function

```
void UE::TweeningUtilsEditor::FTweenModel::StartBlendOperation()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-98465"></a>

## UE::TweeningUtilsEditor::FTweenModel::StopBlendOperation

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/TweenModel.h, строка 20 · function

```
void UE::TweeningUtilsEditor::FTweenModel::StopBlendOperation()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-98466"></a>

## UE::TweeningUtilsEditor::FTweenModel::BlendValues

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/TweenModel.h, строка 25 · prototype

```
void UE::TweeningUtilsEditor::FTweenModel::BlendValues(float InNormalizedValue)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-98467"></a>

## UE::TweeningUtilsEditor::FTweenModel::BlendOneOff

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/TweenModel.h, строка 31 · function

```
void UE::TweeningUtilsEditor::FTweenModel::BlendOneOff(float InNormalizedValue)
```

AST · строки 31–36

```
33 Вызывает StartBlendOperation()
34 Вызывает BlendValues(InNormalizedValue)
35 Вызывает StopBlendOperation()
```

<a id="sym-98468"></a>

## UE::TweeningUtilsEditor::FTweenModel::SetScaleMode

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/TweenModel.h, строка 38 · function

```
void UE::TweeningUtilsEditor::FTweenModel::SetScaleMode(ETweenScaleMode InMode)
```

Выполняет присваивание ScaleMode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в ScaleMode значение InMode
```

<a id="sym-98469"></a>

## UE::TweeningUtilsEditor::FTweenModel::GetScaleMode

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/TweenModel.h, строка 39 · function

```
ETweenScaleMode UE::TweeningUtilsEditor::FTweenModel::GetScaleMode() const
```

AST · строки 39–39

```
39 Возвращает ScaleMode
```

<a id="sym-98470"></a>

## UE::TweeningUtilsEditor::FTweenModel::ScaleBlendValue

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/TweenModel.h, строка 45 · function

```
float UE::TweeningUtilsEditor::FTweenModel::ScaleBlendValue(float InNormalizedValue) const
```

AST · строки 45–50

```
47 Возвращает ScaleMode == ETweenScaleMode::Normalized ? InNormalizedValue : 2.f * InNormalizedValue
```

<a id="sym-98471"></a>

## UE::TweeningUtilsEditor::FTweenModel::~FTweenModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Math/Models/TweenModel.h, строка 52 · prototype

```
UE::TweeningUtilsEditor::FTweenModel::~FTweenModel()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-98472"></a>

## UTweeningToolsUserSettings::Get

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/TweeningToolsUserSettings.h, строка 19 · prototype

```
UE_API UTweeningToolsUserSettings * UTweeningToolsUserSettings::Get()
```

[Разбор связанной реализации](symbols-0099.md#sym-98214)

<a id="sym-98473"></a>

## UTweeningToolsUserSettings::SetPreferredTweenFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/TweeningToolsUserSettings.h, строка 22 · function

```
void UTweeningToolsUserSettings::SetPreferredTweenFunction(FName InFeatureKey,FString InNewPreferredFunction)
```

AST · строки 22–26

```
24 Вызывает PreferredTweenFunction.Add(InFeatureKey, MoveTemp(InNewPreferredFunction))
25 Вызывает SaveConfig()
```

<a id="sym-98474"></a>

## UTweeningToolsUserSettings::GetPreferredTweenFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/TweeningToolsUserSettings.h, строка 28 · function

```
const FString * UTweeningToolsUserSettings::GetPreferredTweenFunction(FName InFeatureKey) const
```

Возвращает результат PreferredTweenFunction.Find с аргументами InFeatureKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает PreferredTweenFunction.Find(InFeatureKey)
```

<a id="sym-98475"></a>

## UE::TweeningUtilsEditor::FTweeningUtilsCommands::FTweeningUtilsCommands

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/TweeningUtilsCommands.h, строка 40 · prototype

```
UE::TweeningUtilsEditor::FTweeningUtilsCommands::FTweeningUtilsCommands()
```

[Разбор связанной реализации](symbols-0099.md#sym-98215)

<a id="sym-98476"></a>

## UE::TweeningUtilsEditor::FTweeningUtilsCommands::RegisterCommands

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/TweeningUtilsCommands.h, строка 43 · prototype

```
void UE::TweeningUtilsEditor::FTweeningUtilsCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0099.md#sym-98216)

Комментарий исходника

```
~ Begin TCommands Interface
```

<a id="sym-98477"></a>

## UE::TweeningUtilsEditor::FTweeningUtilsStyle::Get

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/TweeningUtilsStyle.h, строка 15 · prototype

```
FTweeningUtilsStyle & UE::TweeningUtilsEditor::FTweeningUtilsStyle::Get()
```

[Разбор связанной реализации](symbols-0099.md#sym-98221)

<a id="sym-98478"></a>

## UE::TweeningUtilsEditor::FTweeningUtilsStyle::FTweeningUtilsStyle

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/TweeningUtilsStyle.h, строка 17 · prototype

```
UE::TweeningUtilsEditor::FTweeningUtilsStyle::FTweeningUtilsStyle()
```

[Разбор связанной реализации](symbols-0099.md#sym-98222)

<a id="sym-98479"></a>

## UE::TweeningUtilsEditor::FCycleFunctionController::DECLARE_DELEGATE_OneParam

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/CycleFunctionController.h, строка 25 · prototype

```
UE::TweeningUtilsEditor::FCycleFunctionController::DECLARE_DELEGATE_OneParam(FHandleTweenChange,FTweenModel &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FHandleTweenChange,FTweenModel &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-98480"></a>

## UE::TweeningUtilsEditor::FCycleFunctionController::FCycleFunctionController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/CycleFunctionController.h, строка 34 · prototype

```
UE_API UE::TweeningUtilsEditor::FCycleFunctionController::FCycleFunctionController(TAttribute<const FTweenModel * > InCurrentTweenModelAttr,const TSharedRef<ITweenModelContainer> & InTweenModelContainer,FHandleTweenChange InHandleTweenChange,const TSharedRef<FUICommandList> & InCommandList,TSharedPtr<FUICommandInfo> InCycleCommand)
```

[Разбор связанной реализации](symbols-0099.md#sym-98226)

Комментарий исходника

```
@param InCurrentTweenModelAttr The tween model that is currently selected.
@param InTweenModelContainer Determines the functions through which you can cycle
@param InHandleTweenChange Invoked to change the current tween function
@param InCommandList The command list to add / remove the command to / from.
@param InCycleCommand The command that cycles the function
```

<a id="sym-98481"></a>

## UE::TweeningUtilsEditor::FCycleFunctionController::FCycleFunctionController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/CycleFunctionController.h, строка 42 · prototype

```
UE_API UE::TweeningUtilsEditor::FCycleFunctionController::FCycleFunctionController(TAttribute<const FTweenModel * > InCurrentTweenModelAttr,const TSharedRef<ITweenModelContainer> & InTweenModelContainer,FHandleTweenChange InHandleTweenChange,const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0099.md#sym-98227)

Комментарий исходника

```
Version that defauls the cycle command to FTweenUtilsCommands::ChangeAnimSliderTool.
```

<a id="sym-98482"></a>

## UE::TweeningUtilsEditor::FCycleFunctionController::~FCycleFunctionController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/CycleFunctionController.h, строка 48 · prototype

```
UE_API UE::TweeningUtilsEditor::FCycleFunctionController::~FCycleFunctionController()
```

[Разбор связанной реализации](symbols-0099.md#sym-98228)

<a id="sym-98483"></a>

## UE::TweeningUtilsEditor::FCycleFunctionController::DECLARE_MULTICAST_DELEGATE

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/CycleFunctionController.h, строка 50 · prototype

```
UE::TweeningUtilsEditor::FCycleFunctionController::DECLARE_MULTICAST_DELEGATE(FOnFunctionCycled)
```

Явное объявление · строки 50–50

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFunctionCycled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-98484"></a>

## UE::TweeningUtilsEditor::FCycleFunctionController::OnFunctionCycleCommandInvoked

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/CycleFunctionController.h, строка 52 · function

```
FOnFunctionCycled & UE::TweeningUtilsEditor::FCycleFunctionController::OnFunctionCycleCommandInvoked()
```

Границы Ctags · строки 52–52

```
52 Возвращает OnFunctionCycleCommandInvokedDelegate
```

<a id="sym-98485"></a>

## UE::TweeningUtilsEditor::FCycleFunctionController::CycleToNextFunction

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/CycleFunctionController.h, строка 72 · prototype

```
UE_API void UE::TweeningUtilsEditor::FCycleFunctionController::CycleToNextFunction() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98229)

Комментарий исходника

```
Sets the next tween function.
```

<a id="sym-98486"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::FMouseSlidingController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MouseSlidingController.h, строка 50 · prototype

```
UE_API UE::TweeningUtilsEditor::FMouseSlidingController::FMouseSlidingController(TAttribute<float> InMaxSlideWidthAttr,const TSharedRef<FUICommandList> & InCommandList,TSharedPtr<FUICommandInfo> InDragSliderCommand)
```

[Разбор связанной реализации](symbols-0099.md#sym-98237)

Комментарий исходника

```
@param InMaxSlideWidthAttr The total size of the "invisible" slider. The mouse can be moved left and right InMaxSlideWidthAttr.Get / 2.0 before being clamped.
@param InCommandList The command list to add / remove the command to / from.
@param InDragSliderCommand The command that triggers detection of mouse movement.
```

<a id="sym-98487"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::~FMouseSlidingController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MouseSlidingController.h, строка 55 · prototype

```
UE_API UE::TweeningUtilsEditor::FMouseSlidingController::~FMouseSlidingController()
```

[Разбор связанной реализации](symbols-0099.md#sym-98238)

<a id="sym-98488"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::BindCommand

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MouseSlidingController.h, строка 58 · prototype

```
UE_API void UE::TweeningUtilsEditor::FMouseSlidingController::BindCommand()
```

[Разбор связанной реализации](symbols-0099.md#sym-98239)

Комментарий исходника

```
Starts listening for the mouse sliding command.
```

<a id="sym-98489"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::UnbindCommand

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MouseSlidingController.h, строка 60 · prototype

```
UE_API void UE::TweeningUtilsEditor::FMouseSlidingController::UnbindCommand() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98240)

Комментарий исходника

```
Stops listening for the mouse sliding command.
```

<a id="sym-98490"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::IsSliding

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MouseSlidingController.h, строка 63 · function

```
bool UE::TweeningUtilsEditor::FMouseSlidingController::IsSliding() const
```

AST · строки 63–63

```
63 Возвращает SlidingState.IsSet() && SlidingState->InitialMouse.IsSet()
```

<a id="sym-98491"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MouseSlidingController.h, строка 65 · prototype

```
UE::TweeningUtilsEditor::FMouseSlidingController::DECLARE_MULTICAST_DELEGATE_OneParam(FMoveSliderDelegate,float)
```

Явное объявление · строки 65–65

```
Объявляет многоадресный делегат. Аргументы объявления — (FMoveSliderDelegate,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-98492"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::OnUpdateSliding

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MouseSlidingController.h, строка 67 · function

```
FMoveSliderDelegate & UE::TweeningUtilsEditor::FMouseSlidingController::OnUpdateSliding()
```

Границы Ctags · строки 67–67

```
67 Возвращает OnUpdateSlidingDelegate
```

<a id="sym-98493"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::OnStartSliding

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MouseSlidingController.h, строка 69 · function

```
FSimpleMulticastDelegate & UE::TweeningUtilsEditor::FMouseSlidingController::OnStartSliding()
```

Границы Ctags · строки 69–69

```
69 Возвращает OnStartSlidingDelegate
```

<a id="sym-98494"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::OnStopSliding

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MouseSlidingController.h, строка 71 · function

```
FSimpleMulticastDelegate & UE::TweeningUtilsEditor::FMouseSlidingController::OnStopSliding()
```

Границы Ctags · строки 71–71

```
71 Возвращает OnStopSlidingDelegate
```

<a id="sym-98495"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::GetCommandList

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MouseSlidingController.h, строка 75 · function

```
const TSharedRef<FUICommandList> & UE::TweeningUtilsEditor::FMouseSlidingController::GetCommandList() const
```

Границы Ctags · строки 75–75

```
75 Возвращает CommandList
```

<a id="sym-98496"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::FSlidingState::FSlidingState

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MouseSlidingController.h, строка 94 · prototype

```
UE::TweeningUtilsEditor::FMouseSlidingController::FSlidingState::FSlidingState(FMouseSlidingController & InOwner)
```

[Разбор связанной реализации](symbols-0099.md#sym-98241)

<a id="sym-98497"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::FSlidingState::~FSlidingState

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MouseSlidingController.h, строка 95 · prototype

```
UE::TweeningUtilsEditor::FMouseSlidingController::FSlidingState::~FSlidingState()
```

[Разбор связанной реализации](symbols-0099.md#sym-98242)

<a id="sym-98498"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::FSlidingState::IsSliding

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MouseSlidingController.h, строка 98 · function

```
bool UE::TweeningUtilsEditor::FMouseSlidingController::FSlidingState::IsSliding() const
```

Возвращает результат InitialMouse.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает InitialMouse.IsSet()
```

<a id="sym-98499"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::StartListeningForMouseEvents

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MouseSlidingController.h, строка 111 · prototype

```
void UE::TweeningUtilsEditor::FMouseSlidingController::StartListeningForMouseEvents()
```

[Разбор связанной реализации](symbols-0099.md#sym-98243)

Комментарий исходника

```
Once DragSliderCommand has triggered, start listening for mouse down events.
```

<a id="sym-98500"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::StopListeningForMouseEvents

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MouseSlidingController.h, строка 113 · prototype

```
void UE::TweeningUtilsEditor::FMouseSlidingController::StopListeningForMouseEvents(ICursor & InCursor)
```

[Разбор связанной реализации](symbols-0099.md#sym-98244)

Комментарий исходника

```
Once DragSliderCommand is released, stop listening for mouse down events.
```

<a id="sym-98501"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::StartSliding

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MouseSlidingController.h, строка 116 · prototype

```
void UE::TweeningUtilsEditor::FMouseSlidingController::StartSliding(const FVector2D & InInitialScreenLocation,ICursor & InCursor)
```

[Разбор связанной реализации](symbols-0099.md#sym-98245)

Комментарий исходника

```
Starts sliding from mouse position and locks the mouse; emits OnUpdateSliding calls. Called once DragSliderCommand and LMB are both down.
```

<a id="sym-98502"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::StopSliding

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MouseSlidingController.h, строка 118 · prototype

```
void UE::TweeningUtilsEditor::FMouseSlidingController::StopSliding(ICursor & InCursor)
```

[Разбор связанной реализации](symbols-0099.md#sym-98246)

Комментарий исходника

```
Stops emiting emitting OnUpdateSliding calls. Unlocks the cursor. Called once either DragSliderCommand or LMB are released.
```

<a id="sym-98503"></a>

## UE::TweeningUtilsEditor::FMouseSlidingController::UpdateSliding

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MouseSlidingController.h, строка 120 · prototype

```
void UE::TweeningUtilsEditor::FMouseSlidingController::UpdateSliding(const FVector2D & InScreenLocation)
```

[Разбор связанной реализации](symbols-0099.md#sym-98247)

Комментарий исходника

```
Emits a OnUpdateSliding call. Called once per frame while sliding is active.
```

<a id="sym-98504"></a>

## UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::FMoveSliderByHotkeyController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MoveSliderByHotkeyController.h, строка 30 · prototype

```
UE_API UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::FMoveSliderByHotkeyController(TAttribute<FTweenModel * > InTweenModelAttr,const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0099.md#sym-98249)

<a id="sym-98505"></a>

## UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::~FMoveSliderByHotkeyController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MoveSliderByHotkeyController.h, строка 31 · prototype

```
UE_API UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::~FMoveSliderByHotkeyController()
```

[Разбор связанной реализации](symbols-0099.md#sym-98251)

<a id="sym-98506"></a>

## UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::GetCurrentSliderPosition

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MoveSliderByHotkeyController.h, строка 34 · prototype

```
UE_API TOptional<float> UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::GetCurrentSliderPosition() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98252)

Комментарий исходника

```
@return The current slider position that is being driven by the active command. Range [-1,1].
```

<a id="sym-98507"></a>

## UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::HandleMoveSlider

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MoveSliderByHotkeyController.h, строка 49 · prototype

```
void UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::HandleMoveSlider(float InBlendValue,TWeakPtr<FUICommandInfo> InCommandForChordUp)
```

[Разбор связанной реализации](symbols-0099.md#sym-98253)

Комментарий исходника

```
Handles the command to move the slider to InBlendValue and keeps the slider position there until the key is released.
```

<a id="sym-98508"></a>

## UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::HandleCommandChordUp

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/MoveSliderByHotkeyController.h, строка 52 · prototype

```
void UE::TweeningUtilsEditor::FMoveSliderByHotkeyController::HandleCommandChordUp()
```

[Разбор связанной реализации](symbols-0099.md#sym-98254)

Комментарий исходника

```
Handles on of the command chord being released.
```

<a id="sym-98509"></a>

## UE::TweeningUtilsEditor::STweenView::SLATE_BEGIN_ARGS

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/STweenView.h, строка 26 · function

```
UE::TweeningUtilsEditor::STweenView::SLATE_BEGIN_ARGS(STweenView)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-98510"></a>

## UE::TweeningUtilsEditor::STweenView::SLATE_ATTRIBUTE

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/STweenView.h, строка 28 · prototype

```
UE::TweeningUtilsEditor::STweenView::SLATE_ATTRIBUTE(FTweenModel *,TweenModel)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Gets the tween model this view is driving.
```

<a id="sym-98511"></a>

## UE::TweeningUtilsEditor::STweenView::GetTweenSlider

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/STweenView.h, строка 40 · function

```
const TSharedPtr<STweenSlider> & UE::TweeningUtilsEditor::STweenView::GetTweenSlider() const
```

Границы Ctags · строки 40–40

```
40 Возвращает TweenSlider
```

<a id="sym-98512"></a>

## UE::TweeningUtilsEditor::STweenView::GetBarRenderMode

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/STweenView.h, строка 50 · prototype

```
UE_API ETweenScaleMode UE::TweeningUtilsEditor::STweenView::GetBarRenderMode() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98256)

<a id="sym-98513"></a>

## UE::TweeningUtilsEditor::STweenView::OnDragStarted

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/STweenView.h, строка 52 · prototype

```
UE_API void UE::TweeningUtilsEditor::STweenView::OnDragStarted() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98257)

<a id="sym-98514"></a>

## UE::TweeningUtilsEditor::STweenView::OnDragEnded

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/STweenView.h, строка 53 · prototype

```
UE_API void UE::TweeningUtilsEditor::STweenView::OnDragEnded() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98258)

<a id="sym-98515"></a>

## UE::TweeningUtilsEditor::STweenView::OnDragValueUpdated

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/STweenView.h, строка 54 · prototype

```
UE_API void UE::TweeningUtilsEditor::STweenView::OnDragValueUpdated(float Value) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98259)

<a id="sym-98516"></a>

## UE::TweeningUtilsEditor::STweenView::OnPointPicked

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/STweenView.h, строка 55 · prototype

```
UE_API void UE::TweeningUtilsEditor::STweenView::OnPointPicked(float Value) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98260)

<a id="sym-98517"></a>

## UE::TweeningUtilsEditor::STweenView::MapSliderValueToBlendValue

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/STweenView.h, строка 56 · prototype

```
UE_API float UE::TweeningUtilsEditor::STweenView::MapSliderValueToBlendValue(float Value) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98261)

<a id="sym-98518"></a>

## UE::TweeningUtilsEditor::FTweenControllers::FTweenControllers

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenControllers.h, строка 37 · prototype

```
UE_API UE::TweeningUtilsEditor::FTweenControllers::FTweenControllers(const TSharedRef<FUICommandList> & InCommandList,const TSharedRef<ITweenModelContainer> & InTweenModels,FName UserPreferredFunctionContext=NAME_None)
```

[Разбор связанной реализации](symbols-0099.md#sym-98265)

Комментарий исходника

```
@param InCommandList The command list to bind commands to
@param InTweenModels Contains all tween models that can be selected by the tweening widgets
@param UserPreferredFunctionContext Optional. The config key under which the selected tween function is saved. The function currently saved under this key will be the first one to be selected.
```

<a id="sym-98519"></a>

## UE::TweeningUtilsEditor::FTweenControllers::GetCurrentSliderPosition

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenControllers.h, строка 44 · prototype

```
UE_API TOptional<float> UE::TweeningUtilsEditor::FTweenControllers::GetCurrentSliderPosition() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98266)

Комментарий исходника

```
@return The current slider override position that may be driven by one of the subsytems, like MouseSlidingController. Range [-1,1].
```

<a id="sym-98520"></a>

## UE::TweeningUtilsEditor::FTweenMouseSlidingController::FTweenMouseSlidingController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenMouseSlidingController.h, строка 30 · prototype

```
UE_API UE::TweeningUtilsEditor::FTweenMouseSlidingController::FTweenMouseSlidingController(TAttribute<float> InMaxSlideWidthAttr,TAttribute<FTweenModel * > InTweenModelAttr,const TSharedRef<FUICommandList> & InCommandList,TSharedPtr<FUICommandInfo> InDragSliderCommand)
```

[Разбор связанной реализации](symbols-0099.md#sym-98268)

Комментарий исходника

```
Version that allows you to specify every detail
@param InMaxSlideWidthAttr The total size of the "invisible" slider. The mouse can be moved left and right InMaxSlideWidthAttr.Get / 2.0 before being clamped.
@param InTweenModelAttr The tween model that the sliding will update.
@param InCommandList The command list to bind / unbind the command with.
@param InDragSliderCommand The command that triggers detection of mouse movement.
```

<a id="sym-98521"></a>

## UE::TweeningUtilsEditor::FTweenMouseSlidingController::FTweenMouseSlidingController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenMouseSlidingController.h, строка 40 · prototype

```
UE_API UE::TweeningUtilsEditor::FTweenMouseSlidingController::FTweenMouseSlidingController(TAttribute<FTweenModel * > InTweenModelAttr,const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0099.md#sym-98270)

Комментарий исходника

```
Version that defaults to using the commands from FTweeningUtilsCommands.
The slider width is based on the size of the slider in the toolbar(= value from FTweeningUtilsStyle).
```

<a id="sym-98522"></a>

## UE::TweeningUtilsEditor::FTweenMouseSlidingController::GetCurrentSliderPosition

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenMouseSlidingController.h, строка 46 · function

```
const TOptional<float> & UE::TweeningUtilsEditor::FTweenMouseSlidingController::GetCurrentSliderPosition() const
```

Границы Ctags · строки 46–46

```
46 Возвращает CurrentSliderPosition
```

<a id="sym-98523"></a>

## UE::TweeningUtilsEditor::FTweenMouseSlidingController::OnSliderStartMove

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenMouseSlidingController.h, строка 56 · prototype

```
UE_API void UE::TweeningUtilsEditor::FTweenMouseSlidingController::OnSliderStartMove()
```

[Разбор связанной реализации](symbols-0099.md#sym-98271)

<a id="sym-98524"></a>

## UE::TweeningUtilsEditor::FTweenMouseSlidingController::OnSliderEndMove

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenMouseSlidingController.h, строка 57 · prototype

```
UE_API void UE::TweeningUtilsEditor::FTweenMouseSlidingController::OnSliderEndMove()
```

[Разбор связанной реализации](symbols-0099.md#sym-98272)

<a id="sym-98525"></a>

## UE::TweeningUtilsEditor::FTweenMouseSlidingController::OnSliderMove

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenMouseSlidingController.h, строка 58 · prototype

```
UE_API void UE::TweeningUtilsEditor::FTweenMouseSlidingController::OnSliderMove(float InValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98273)

<a id="sym-98526"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::FTweenToolbarController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 47 · prototype

```
UE_API UE::TweeningUtilsEditor::FTweenToolbarController::FTweenToolbarController(const TSharedRef<FUICommandList> & InCommandList,const TSharedRef<ITweenModelContainer> & InTweenFunctions,int32 InInitialTweenModelIndex=0)
```

[Разбор связанной реализации](symbols-0099.md#sym-98278)

Комментарий исходника

```
@param InCommandList Used to bind the commands added to the toolbar.
@param InTweenFunctions The functions that can be selected
@param InInitialTweenModelIndex Index of the tween model to initially be selected.
```

<a id="sym-98527"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::~FTweenToolbarController

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 52 · prototype

```
UE_API UE::TweeningUtilsEditor::FTweenToolbarController::~FTweenToolbarController()
```

[Разбор связанной реализации](symbols-0099.md#sym-98280)

<a id="sym-98528"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::AddToToolbar

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 80 · prototype

```
UE_API FAddToToolbarResult UE::TweeningUtilsEditor::FTweenToolbarController::AddToToolbar(FToolBarBuilder & ToolbarBuilder,FMakeWidgetArgs InArgs={}) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98282)

Комментарий исходника

```
Extends the toolbar. Safe to call multiple times (although typically you'll call this exactly once).

@param ToolbarBuilder The toolbar to add the widgets to
@param InArgs Optional additional args to control how the widget should be constructed.
```

<a id="sym-98529"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::SetSelectedTweenModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 83 · prototype

```
UE_API void UE::TweeningUtilsEditor::FTweenToolbarController::SetSelectedTweenModel(FTweenModel & InTweenModel)
```

[Разбор связанной реализации](symbols-0099.md#sym-98283)

Комментарий исходника

```
Sets the currently selected tween model. Asserts that the tween model is contained in TweenModels.
```

<a id="sym-98530"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::GetSelectedTweenModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 86 · function

```
FTweenModel & UE::TweeningUtilsEditor::FTweenToolbarController::GetSelectedTweenModel() const
```

Границы Ctags · строки 86–86

```
86 Возвращает *SelectedTweenModel
```

<a id="sym-98531"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::MakeSelectedTweenModelAttr

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 87 · function

```
TAttribute<FTweenModel * > UE::TweeningUtilsEditor::FTweenToolbarController::MakeSelectedTweenModelAttr() const
```

AST · строки 87–87

```
87 Возвращает TAttribute<FTweenModel*>::CreateLambda([this]{ return SelectedTweenModel; })
```

<a id="sym-98532"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::MakeSelectedTweenModelAttr::__anon2309ec070102

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 87 · function

```
UE::TweeningUtilsEditor::FTweenToolbarController::MakeSelectedTweenModelAttr::__anon2309ec070102
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — [this]
87 Возвращает SelectedTweenModel
```

<a id="sym-98533"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::MakeSelectedConstTweenModelAttr

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 88 · function

```
TAttribute<const FTweenModel * > UE::TweeningUtilsEditor::FTweenToolbarController::MakeSelectedConstTweenModelAttr() const
```

AST · строки 88–88

```
88 Возвращает TAttribute<const FTweenModel*>::CreateLambda([this]{ return SelectedTweenModel; })
```

<a id="sym-98534"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::MakeSelectedConstTweenModelAttr::__anon2309ec070202

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 88 · function

```
UE::TweeningUtilsEditor::FTweenToolbarController::MakeSelectedConstTweenModelAttr::__anon2309ec070202
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — [this]
88 Возвращает SelectedTweenModel
```

<a id="sym-98535"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 90 · prototype

```
UE::TweeningUtilsEditor::FTweenToolbarController::DECLARE_MULTICAST_DELEGATE_OneParam(FOnTweenFunctionChanged,const FTweenModel &)
```

Явное объявление · строки 90–90

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTweenFunctionChanged,const FTweenModel &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-98536"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::OnTweenFunctionChanged

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 92 · function

```
FOnTweenFunctionChanged & UE::TweeningUtilsEditor::FTweenToolbarController::OnTweenFunctionChanged()
```

Границы Ctags · строки 92–92

```
92 Возвращает OnTweenFunctionChangedDelegate
```

<a id="sym-98537"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::DECLARE_MULTICAST_DELEGATE

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 94 · prototype

```
UE::TweeningUtilsEditor::FTweenToolbarController::DECLARE_MULTICAST_DELEGATE(FOnOvershootModeToggled)
```

Явное объявление · строки 94–94

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOvershootModeToggled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-98538"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::OnOvershootModeCommandInvoked

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 95 · function

```
FOnOvershootModeToggled & UE::TweeningUtilsEditor::FTweenToolbarController::OnOvershootModeCommandInvoked()
```

Границы Ctags · строки 95–95

```
95 Возвращает OnOvershootModeCommandInvokedDelegate
```

<a id="sym-98539"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::MakeTweenModeMenu

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 115 · prototype

```
UE_API TSharedRef<SWidget> UE::TweeningUtilsEditor::FTweenToolbarController::MakeTweenModeMenu() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98284)

Комментарий исходника

```
Creates the drop-down list for selecting the tween mode.
```

<a id="sym-98540"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::GetLabelForComboBox

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 116 · prototype

```
UE_API FText UE::TweeningUtilsEditor::FTweenToolbarController::GetLabelForComboBox() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98286)

<a id="sym-98541"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::GetToolTipForComboBox

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 117 · prototype

```
UE_API FText UE::TweeningUtilsEditor::FTweenToolbarController::GetToolTipForComboBox() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98287)

<a id="sym-98542"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::GetIconForComboBox

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 118 · prototype

```
UE_API FSlateIcon UE::TweeningUtilsEditor::FTweenToolbarController::GetIconForComboBox() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98288)

<a id="sym-98543"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::SetTweenModel

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 120 · prototype

```
UE_API void UE::TweeningUtilsEditor::FTweenToolbarController::SetTweenModel(FTweenModel * InTweenModel)
```

[Разбор связанной реализации](symbols-0099.md#sym-98289)

<a id="sym-98544"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::IsTweenModelSelected

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 121 · prototype

```
UE_API bool UE::TweeningUtilsEditor::FTweenToolbarController::IsTweenModelSelected(FTweenModel * InTweenModel) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98290)

<a id="sym-98545"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::ToggleOvershootMode

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 123 · prototype

```
UE_API void UE::TweeningUtilsEditor::FTweenToolbarController::ToggleOvershootMode() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98291)

<a id="sym-98546"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::IsOvershootModeEnabled

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 124 · prototype

```
UE_API bool UE::TweeningUtilsEditor::FTweenToolbarController::IsOvershootModeEnabled() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98293)

<a id="sym-98547"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::GetOvershootModeIcon

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 125 · prototype

```
UE_API FSlateIcon UE::TweeningUtilsEditor::FTweenToolbarController::GetOvershootModeIcon() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98294)

<a id="sym-98548"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::GetIconForSlider

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 127 · prototype

```
UE_API const FSlateBrush * UE::TweeningUtilsEditor::FTweenToolbarController::GetIconForSlider() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98295)

<a id="sym-98549"></a>

## UE::TweeningUtilsEditor::FTweenToolbarController::GetColorForSlider

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/MVC/TweenToolbarController.h, строка 128 · prototype

```
UE_API FLinearColor UE::TweeningUtilsEditor::FTweenToolbarController::GetColorForSlider() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98296)

<a id="sym-98550"></a>

## UE::TweeningUtilsEditor::STweenSlider::DECLARE_DELEGATE_OneParam

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/STweenSlider.h, строка 34 · prototype

```
UE::TweeningUtilsEditor::STweenSlider::DECLARE_DELEGATE_OneParam(FSliderChangedDelegate,float)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (FSliderChangedDelegate,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-98551"></a>

## UE::TweeningUtilsEditor::STweenSlider::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/STweenSlider.h, строка 35 · prototype

```
UE::TweeningUtilsEditor::STweenSlider::DECLARE_DELEGATE_RetVal_OneParam(float,FMapSliderValueToBlendValue,float)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (float,FMapSliderValueToBlendValue,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-98552"></a>

## UE::TweeningUtilsEditor::STweenSlider::SLATE_BEGIN_ARGS

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/STweenSlider.h, строка 37 · function

```
UE::TweeningUtilsEditor::STweenSlider::SLATE_BEGIN_ARGS(STweenSlider)
```

AST · строки 37–43

```
38 Инициализирует — : _Style(&FTweeningUtilsStyle::Get().GetWidgetStyle<FTweenSliderStyle>("TweenSlider")) , _ColorAndOpacity(FLinearColor::White) , _SliderIcon(nullptr) , _SliderColor(FLinearColor(254.f/255.f, 155.f/255.f, 7.f/255.f)) , _ScaleRenderMode(ETweenScaleMode::Normalized)
43 Пустое тело функции.
```

<a id="sym-98553"></a>

## UE::TweeningUtilsEditor::STweenSlider::SLATE_STYLE_ARGUMENT

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/STweenSlider.h, строка 46 · prototype

```
UE::TweeningUtilsEditor::STweenSlider::SLATE_STYLE_ARGUMENT(FTweenSliderStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
The visual style of the button
```

<a id="sym-98554"></a>

## UE::TweeningUtilsEditor::STweenSlider::OnMouseButtonDoubleClick

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/STweenSlider.h, строка 100 · prototype

```
UE_API FReply UE::TweeningUtilsEditor::STweenSlider::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0099.md#sym-98306)

Комментарий исходника

```
~ Begin SLeafWidget Interface
```

<a id="sym-98555"></a>

## UE::TweeningUtilsEditor::STweenSlider::OnMouseButtonDown

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/STweenSlider.h, строка 101 · prototype

```
UE_API FReply UE::TweeningUtilsEditor::STweenSlider::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0099.md#sym-98307)

<a id="sym-98556"></a>

## UE::TweeningUtilsEditor::STweenSlider::OnMouseButtonUp

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/STweenSlider.h, строка 102 · prototype

```
UE_API FReply UE::TweeningUtilsEditor::STweenSlider::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0099.md#sym-98308)

<a id="sym-98557"></a>

## UE::TweeningUtilsEditor::STweenSlider::OnMouseLeave

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/STweenSlider.h, строка 103 · prototype

```
UE_API void UE::TweeningUtilsEditor::STweenSlider::OnMouseLeave(const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0099.md#sym-98309)

<a id="sym-98558"></a>

## UE::TweeningUtilsEditor::STweenSlider::OnMouseMove

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/STweenSlider.h, строка 104 · prototype

```
UE_API FReply UE::TweeningUtilsEditor::STweenSlider::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0099.md#sym-98310)

<a id="sym-98559"></a>

## UE::TweeningUtilsEditor::STweenSlider::OnFinishedPointerInput

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/STweenSlider.h, строка 105 · prototype

```
UE_API void UE::TweeningUtilsEditor::STweenSlider::OnFinishedPointerInput()
```

[Разбор связанной реализации](symbols-0099.md#sym-98311)

<a id="sym-98560"></a>

## UE::TweeningUtilsEditor::STweenSlider::ComputeDesiredSize

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/STweenSlider.h, строка 106 · prototype

```
UE_API FVector2D UE::TweeningUtilsEditor::STweenSlider::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98312)

<a id="sym-98561"></a>

## UE::TweeningUtilsEditor::STweenSlider::Tick

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/STweenSlider.h, строка 107 · prototype

```
UE_API void UE::TweeningUtilsEditor::STweenSlider::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0099.md#sym-98313)

<a id="sym-98562"></a>

## UE::TweeningUtilsEditor::STweenSlider::OnPaint

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/STweenSlider.h, строка 108 · prototype

```
UE_API int32 UE::TweeningUtilsEditor::STweenSlider::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98314)

<a id="sym-98563"></a>

## UE::TweeningUtilsEditor::STweenSlider::GetToolTip

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/STweenSlider.h, строка 109 · prototype

```
UE_API TSharedPtr<IToolTip> UE::TweeningUtilsEditor::STweenSlider::GetToolTip()
```

[Разбор связанной реализации](symbols-0099.md#sym-98315)

<a id="sym-98564"></a>

## UE::TweeningUtilsEditor::STweenSlider::UpdateLastMousePositionOnSlider

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/STweenSlider.h, строка 113 · prototype

```
UE_API void UE::TweeningUtilsEditor::STweenSlider::UpdateLastMousePositionOnSlider(const FGeometry & InGeometry,const FVector2D & InMousePos)
```

[Разбор связанной реализации](symbols-0099.md#sym-98316)

Комментарий исходника

```
Updates LastMousePositionOnSliderBar.
```

<a id="sym-98565"></a>

## UE::TweeningUtilsEditor::STweenSlider::IsMouseDown

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/STweenSlider.h, строка 115 · prototype

```
UE_API bool UE::TweeningUtilsEditor::STweenSlider::IsMouseDown() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98317)

<a id="sym-98566"></a>

## UE::TweeningUtilsEditor::STweenSlider::IsDragging

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/STweenSlider.h, строка 116 · prototype

```
UE_API bool UE::TweeningUtilsEditor::STweenSlider::IsDragging() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98318)

<a id="sym-98567"></a>

## UE::TweeningUtilsEditor::STweenSlider::OnStartDragOp

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/STweenSlider.h, строка 118 · prototype

```
void UE::TweeningUtilsEditor::STweenSlider::OnStartDragOp() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98319)

<a id="sym-98568"></a>

## UE::TweeningUtilsEditor::STweenSlider::HandlePickValueOfCurrentlyHoveredPoint

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/STweenSlider.h, строка 121 · prototype

```
UE_API void UE::TweeningUtilsEditor::STweenSlider::HandlePickValueOfCurrentlyHoveredPoint(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98320)

Комментарий исходника

```
If the user is currently hovering a point, set the blend value to that point's value.
```

<a id="sym-98569"></a>

## UE::TweeningUtilsEditor::STweenSlider::GetToolTipText

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/STweenSlider.h, строка 124 · prototype

```
UE_API FText UE::TweeningUtilsEditor::STweenSlider::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98321)

Комментарий исходника

```
Gets the tooltip text for what is currently being hovered.
```

<a id="sym-98570"></a>

## FTweenPointStyle::FTweenPointStyle

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 18 · prototype

```
UE_API FTweenPointStyle::FTweenPointStyle()
```

[Разбор связанной реализации](symbols-0099.md#sym-98356)

<a id="sym-98571"></a>

## FTweenPointStyle::FTweenPointStyle

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 19 · prototype

```
UE_API FTweenPointStyle::FTweenPointStyle(const FVector2D & InNormalSize,const FVector2D & InHoveredSize,const FVector2D & InPressedSize,const FVector2D & InHitSize)
```

[Разбор связанной реализации](symbols-0099.md#sym-98357)

<a id="sym-98572"></a>

## FTweenPointStyle::SetNormal

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 26 · function

```
FTweenPointStyle & FTweenPointStyle::SetNormal(const FSlateBrush & InNormal)
```

Границы Ctags · строки 26–26

```
26 Записывает в Normal значение InNormal
26 Возвращает *this
```

<a id="sym-98573"></a>

## FTweenPointStyle::SetHovered

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 31 · function

```
FTweenPointStyle & FTweenPointStyle::SetHovered(const FSlateBrush & InHovered)
```

Границы Ctags · строки 31–31

```
31 Записывает в Hovered значение InHovered
31 Возвращает *this
```

<a id="sym-98574"></a>

## FTweenPointStyle::Set

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 36 · function

```
FTweenPointStyle & FTweenPointStyle::Set(const FSlateBrush & InPressed)
```

Границы Ctags · строки 36–36

```
36 Записывает в Pressed значение InPressed
36 Возвращает *this
```

<a id="sym-98575"></a>

## FTweenPointStyle::SetPassed

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 41 · function

```
FTweenPointStyle & FTweenPointStyle::SetPassed(const FSlateBrush & InPassed)
```

Границы Ctags · строки 41–41

```
41 Записывает в PassedPoint значение InPassed
41 Возвращает *this
```

<a id="sym-98576"></a>

## FTweenPointStyle::SetHitTestSize

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 46 · function

```
FTweenPointStyle & FTweenPointStyle::SetHitTestSize(const FVector2D & InSize)
```

Границы Ctags · строки 46–46

```
46 Записывает в HitTestSize значение InSize
46 Возвращает *this
```

<a id="sym-98577"></a>

## FTweenPointStyle::GetResources

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 48 · prototype

```
UE_API void FTweenPointStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98358)

<a id="sym-98578"></a>

## FTweenSliderStyle::FTweenSliderStyle

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 57 · prototype

```
UE_API FTweenSliderStyle::FTweenSliderStyle()
```

[Разбор связанной реализации](symbols-0099.md#sym-98359)

<a id="sym-98579"></a>

## FTweenSliderStyle::GetResources

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 60 · prototype

```
UE_API void FTweenSliderStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98360)

Комментарий исходника

```
~ Begin FSlateWidgetStyle Interface
```

<a id="sym-98580"></a>

## FTweenSliderStyle::GetTypeName

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 64 · function

```
const FName FTweenSliderStyle::GetTypeName() const
```

AST · строки 64–64

```
64 Возвращает TypeName
```

<a id="sym-98581"></a>

## FTweenSliderStyle::GetDefault

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 66 · prototype

```
UE_API const FTweenSliderStyle & FTweenSliderStyle::GetDefault()
```

[Разбор связанной реализации](symbols-0099.md#sym-98361)

<a id="sym-98582"></a>

## FTweenSliderStyle::SetBarDimensions

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 71 · function

```
FTweenSliderStyle & FTweenSliderStyle::SetBarDimensions(const FVector2D & InDimensions)
```

Границы Ctags · строки 71–71

```
71 Записывает в BarDimensions значение InDimensions
71 Возвращает *this
```

<a id="sym-98583"></a>

## FTweenSliderStyle::SetBarBrush

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 76 · function

```
FTweenSliderStyle & FTweenSliderStyle::SetBarBrush(const FSlateBrush & InBarBrush)
```

Границы Ctags · строки 76–76

```
76 Записывает в BarBrush значение InBarBrush
76 Возвращает *this
```

<a id="sym-98584"></a>

## FTweenSliderStyle::SetNormalSliderButton

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 83 · function

```
FTweenSliderStyle & FTweenSliderStyle::SetNormalSliderButton(const FSlateBrush & InNormalBrush)
```

Границы Ctags · строки 83–83

```
83 Записывает в NormalSliderButton значение InNormalBrush
83 Возвращает *this
```

<a id="sym-98585"></a>

## FTweenSliderStyle::SetHoveredSliderButton

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 88 · function

```
FTweenSliderStyle & FTweenSliderStyle::SetHoveredSliderButton(const FSlateBrush & InHoveredBrush)
```

Границы Ctags · строки 88–88

```
88 Записывает в HoveredSliderButton значение InHoveredBrush
88 Возвращает *this
```

<a id="sym-98586"></a>

## FTweenSliderStyle::SetPressedSliderButton

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 93 · function

```
FTweenSliderStyle & FTweenSliderStyle::SetPressedSliderButton(const FSlateBrush & InPressedBrush)
```

Границы Ctags · строки 93–93

```
93 Записывает в PressedSliderButton значение InPressedBrush
93 Возвращает *this
```

<a id="sym-98587"></a>

## FTweenSliderStyle::SetNormalIconTint

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 100 · function

```
FTweenSliderStyle & FTweenSliderStyle::SetNormalIconTint(const FSlateColor & InNormalIconTint)
```

Границы Ctags · строки 100–100

```
100 Записывает в NormalIconTint значение InNormalIconTint
100 Возвращает *this
```

<a id="sym-98588"></a>

## FTweenSliderStyle::SetHoveredIconTint

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 105 · function

```
FTweenSliderStyle & FTweenSliderStyle::SetHoveredIconTint(const FSlateColor & InHoveredIconTint)
```

Границы Ctags · строки 105–105

```
105 Записывает в HoveredIconTint значение InHoveredIconTint
105 Возвращает *this
```

<a id="sym-98589"></a>

## FTweenSliderStyle::SetPressedIconTint

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 110 · function

```
FTweenSliderStyle & FTweenSliderStyle::SetPressedIconTint(const FSlateColor & InPressedIconTint)
```

Границы Ctags · строки 110–110

```
110 Записывает в PressedIconTint значение InPressedIconTint
110 Возвращает *this
```

<a id="sym-98590"></a>

## FTweenSliderStyle::SetSmallPoint

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 117 · function

```
FTweenSliderStyle & FTweenSliderStyle::SetSmallPoint(const FTweenPointStyle & InNormal)
```

Границы Ctags · строки 117–117

```
117 Записывает в SmallPoint значение InNormal
117 Возвращает *this
```

<a id="sym-98591"></a>

## FTweenSliderStyle::SetMediumPoint

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 122 · function

```
FTweenSliderStyle & FTweenSliderStyle::SetMediumPoint(const FTweenPointStyle & InHovered)
```

Границы Ctags · строки 122–122

```
122 Записывает в MediumPoint значение InHovered
122 Возвращает *this
```

<a id="sym-98592"></a>

## FTweenSliderStyle::SetEndPoint

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 127 · function

```
FTweenSliderStyle & FTweenSliderStyle::SetEndPoint(const FTweenPointStyle & InPressed)
```

Границы Ctags · строки 127–127

```
127 Записывает в EndPoint значение InPressed
127 Возвращает *this
```

<a id="sym-98593"></a>

## FTweenSliderStyle::SetPassedValueBackground

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 134 · function

```
FTweenSliderStyle & FTweenSliderStyle::SetPassedValueBackground(const FSlateBrush & InBrush)
```

Границы Ctags · строки 134–134

```
134 Записывает в PassedValueBackground значение InBrush
134 Возвращает *this
```

<a id="sym-98594"></a>

## FTweenSliderStyle::SetIconPadding

Plugins/Animation/TweeningUtils/Source/TweeningUtilsEditor/Public/Widgets/TweenSliderStyle.h, строка 141 · function

```
FTweenSliderStyle & FTweenSliderStyle::SetIconPadding(const FMargin & InIconPadding)
```

Границы Ctags · строки 141–141

```
141 Записывает в IconPadding значение InIconPadding
141 Возвращает *this
```

<a id="sym-98595"></a>

## UAudioAssetUserData::GetAllTags

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioAssetUserData.cpp, строка 10 · function

```
FGameplayTagContainer UAudioAssetUserData::GetAllTags(USoundBase * InSound)
```

AST · строки 10–31

```
12 Объявляет — FGameplayTagContainer AllTags;
13 Если (InSound == nullptr)
15   Возвращает AllTags
19 Если (UAudioAssetUserData* SoundData = Get(InSound))
21   Вызывает AllTags.AppendTags(SoundData->MetadataTags)
25 Если (UAudioAssetUserData* ClassData = Get(InSound->GetSoundClass()))
27   Вызывает AllTags.AppendTags(ClassData->MetadataTags)
30 Возвращает AllTags
```

<a id="sym-98596"></a>

## UAudioAssetUserData::HasTag

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioAssetUserData.cpp, строка 33 · function

```
bool UAudioAssetUserData::HasTag(USoundBase * InSound,FGameplayTag InTag,bool bExactMatch)
```

AST · строки 33–42

```
35 Объявляет — FGameplayTagContainer AllTags = GetAllTags(InSound);
36 Если (bExactMatch)
38   Возвращает AllTags.HasTagExact(InTag)
41 Возвращает AllTags.HasTag(InTag)
```

<a id="sym-98597"></a>

## UAudioAssetUserData::GetFilteredTags

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioAssetUserData.cpp, строка 44 · function

```
FGameplayTagContainer UAudioAssetUserData::GetFilteredTags(USoundBase * InSound,FGameplayTag InTag)
```

AST · строки 44–48

```
46 Объявляет — const FGameplayTagContainer AllTags = GetAllTags(InSound);
47 Возвращает AllTags.Filter(FGameplayTagContainer(InTag))
```

<a id="sym-98598"></a>

## UAudioAssetUserData::Get

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioAssetUserData.cpp, строка 50 · function

```
UAudioAssetUserData * UAudioAssetUserData::Get(UObject * InObject)
```

AST · строки 50–58

```
52 Если (IInterface_AssetUserData* Interface = Cast<IInterface_AssetUserData>(InObject))
54   Возвращает Cast<UAudioAssetUserData>(Interface->GetAssetUserDataOfClass(StaticClass()))
57 Возвращает nullptr
```

<a id="sym-98599"></a>

## UAudioComponentGroup::UAudioComponentGroup

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 12 · function

```
UAudioComponentGroup::UAudioComponentGroup(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–19

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в PrimaryComponentTick.bCanEverTick значение true
16 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
17 Записывает в PrimaryComponentTick.bAllowTickOnDedicatedServer значение false
18 Записывает в PrimaryComponentTick.TickGroup значение ETickingGroup::TG_LastDemotable
```

<a id="sym-98600"></a>

## UAudioComponentGroup::StaticGetOrCreateComponentGroup

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 21 · function

```
UAudioComponentGroup * UAudioComponentGroup::StaticGetOrCreateComponentGroup(AActor * Actor)
```

AST · строки 21–57

```
23 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAudioComponentGroup::StaticGetOrCreateComponentGroup)
25 Объявляет — AActor* Owner = Actor;
26 Объявляет — AActor* HighestValidOwner = nullptr;
27 Объявляет — TInlineComponentArray<UAudioComponentGroup*> SoundGroups;
29 Цикл с условием — while(Owner != nullptr)
31   Вызывает Owner->GetComponents(SoundGroups)
32   Если (!SoundGroups.IsEmpty())
34     Возвращает SoundGroups[0]
37   Записывает в HighestValidOwner значение Owner
40   Если (HighestValidOwner->IsA(APawn::StaticClass()))
42     Выходит из ближайшего цикла или switch — break;
45   Записывает в Owner значение Owner->GetOwner()
48 Если (HighestValidOwner != nullptr)
50   Объявляет — UAudioComponentGroup* SoundGroup = NewObject<UAudioComponentGroup>(HighestValidOwner);
51   Вызывает SoundGroup->RegisterComponent()
53   Возвращает SoundGroup
56 Возвращает nullptr
```

<a id="sym-98601"></a>

## UAudioComponentGroup::BeginPlay

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 59 · function

```
void UAudioComponentGroup::BeginPlay()
```

Передаёт управление Super::BeginPlay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Super::BeginPlay()
```

<a id="sym-98602"></a>

## UAudioComponentGroup::StopSound

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 64 · function

```
void UAudioComponentGroup::StopSound(USoundBase * Sound,const float FadeTime)
```

AST · строки 64–83

```
66 Объявляет — constexpr float TargetVolume = 0.f;
68 Перебор — for (TObjectPtr<UAudioComponent>& Comp : Components)
70   Если (Comp && Comp->IsPlaying() && Comp->Sound == Sound)
72     Вызывает Comp->FadeOut(FadeTime, TargetVolume)
76 Перебор — for (TWeakObjectPtr<UAudioComponent> Comp : ExternalComponents)
78   Если (Comp.IsValid() && Comp->IsPlaying() && Comp->Sound == Sound)
80     Вызывает Comp->FadeOut(FadeTime, TargetVolume)
```

<a id="sym-98603"></a>

## UAudioComponentGroup::IsPlayingAny

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 85 · function

```
bool UAudioComponentGroup::IsPlayingAny() const
```

Возвращает результат OnStopped.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает OnStopped.IsBound()
```

<a id="sym-98604"></a>

## UAudioComponentGroup::BroadcastStopAll

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 90 · function

```
void UAudioComponentGroup::BroadcastStopAll()
```

Передаёт управление OnStopped.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает OnStopped.Broadcast()
```

<a id="sym-98605"></a>

## UAudioComponentGroup::BroadcastKill

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 95 · function

```
void UAudioComponentGroup::BroadcastKill()
```

Передаёт управление OnKilled.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает OnKilled.Broadcast()
```

<a id="sym-98606"></a>

## UAudioComponentGroup::BroadcastEvent

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 100 · function

```
void UAudioComponentGroup::BroadcastEvent(const FName EventName)
```

AST · строки 100–116

```
102 Если (TArray<FSoundCallback>* EventCallbacks = EventSubscriptions.Find(EventName))
104   Цикл — for (auto EventIt = EventCallbacks->CreateIterator(); EventIt; ++EventIt)
106     Если (EventIt->IsBound())
108       Вызывает EventIt->Execute(EventName)
110     Иначе
112       Вызывает EventIt.RemoveCurrent()
```

<a id="sym-98607"></a>

## UAudioComponentGroup::GetNextAvailableComponent

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 118 · function

```
UAudioComponent * UAudioComponentGroup::GetNextAvailableComponent()
```

AST · строки 118–142

```
120 Объявляет — UAudioComponent* ReturnComponent = nullptr;
122 Перебор — for (TObjectPtr<UAudioComponent>& Comp : Components)
124   Если (Comp && !Comp->IsPlaying() && Comp->ActiveCount == 0)
126     Записывает в ReturnComponent значение ResetComponent(Comp)
127     Выходит из ближайшего цикла или switch — break;
131 Если (ReturnComponent == nullptr)
133   Записывает в ReturnComponent значение AddComponent()
135   Перебор — for (TScriptInterface<IAudioComponentGroupExtension> Extension : Extensions)
137     Вызывает Extension->OnComponentAdded(ReturnComponent)
141 Возвращает ReturnComponent
```

<a id="sym-98608"></a>

## UAudioComponentGroup::AddComponent

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 144 · function

```
UAudioComponent * UAudioComponentGroup::AddComponent()
```

AST · строки 144–174

```
146 Объявляет — UAudioComponent* NewComponent = nullptr;
147 Если (AActor* Owner = GetOwner())
149   Записывает в NewComponent значение NewObject<UAudioComponent>(Owner)
150   Записывает в NewComponent->bAutoActivate значение false
151   Записывает в NewComponent->bAutoManageAttachment значение true
153   Объявляет — USceneComponent* RootComponent = Owner->GetRootComponent();
154   Вызывает NewComponent->AttachToComponent(RootComponent, FAttachmentTransformRules::SnapToTargetNotIncludingScale)
156   Если (RootComponent)
158     Записывает в NewComponent->AutoAttachParent значение RootComponent->GetAttachParent()
161   Записывает в NewComponent->AutoAttachLocationRule значение EAttachmentRule::KeepRelative
162   Записывает в NewComponent->AutoAttachRotationRule значение EAttachmentRule::KeepRelative
164   Вызывает NewComponent->RegisterComponent()
166   Вызывает ApplyParams(NewComponent)
168   Вызывает ApplyModifiers(NewComponent, CachedModifier)
170   Вызывает Components.Add(NewComponent)
173 Возвращает NewComponent
```

<a id="sym-98609"></a>

## UAudioComponentGroup::ResetComponent

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 176 · function

```
UAudioComponent * UAudioComponentGroup::ResetComponent(UAudioComponent * Component) const
```

AST · строки 176–190

```
178 Если (Component)
180   Вызывает Component->SetRelativeLocationAndRotation(FVector::ZeroVector, FRotator::ZeroRotator)
181   Вызывает Component->ResetParameters()
182   Записывает в Component->bAllowSpatialization значение true
184   Вызывает ApplyParams(Component)
186   Вызывает ApplyModifiers(Component, CachedModifier)
189 Возвращает Component
```

<a id="sym-98610"></a>

## UAudioComponentGroup::RemoveComponent

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 192 · function

```
void UAudioComponentGroup::RemoveComponent(const UAudioComponent * InComponent)
```

AST · строки 192–203

```
194 Объявляет — int32 Index = Components.IndexOfByKey(InComponent);
195 Если (Index != INDEX_NONE)
197   Если (UAudioComponent* Component = Components[Index])
199     Вызывает Component->Stop()
201   Вызывает Components.RemoveAt(Index)
```

<a id="sym-98611"></a>

## UAudioComponentGroup::AddExternalComponent

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 205 · function

```
void UAudioComponentGroup::AddExternalComponent(UAudioComponent * ComponentToAdd)
```

AST · строки 205–215

```
207 Если (ComponentToAdd != nullptr)
209   Вызывает ApplyParams(ComponentToAdd)
211   Вызывает ApplyModifiers(ComponentToAdd, CachedModifier)
213   Вызывает ExternalComponents.Add(TWeakObjectPtr<UAudioComponent>(ComponentToAdd))
```

<a id="sym-98612"></a>

## UAudioComponentGroup::RemoveExternalComponent

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 217 · function

```
void UAudioComponentGroup::RemoveExternalComponent(UAudioComponent * ComponentToRemove)
```

AST · строки 217–225

```
219 Если (ComponentToRemove == nullptr)
221   Завершает вызов без значения
224 Вызывает ExternalComponents.Remove(ComponentToRemove)
```

<a id="sym-98613"></a>

## UAudioComponentGroup::EnableVirtualization

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 227 · function

```
void UAudioComponentGroup::EnableVirtualization()
```

AST · строки 227–234

```
229 Если (!bIsVirtualized)
231   Записывает в bIsVirtualized значение true
232   Вызывает OnVirtualized.Broadcast()
```

<a id="sym-98614"></a>

## UAudioComponentGroup::DisableVirtualization

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 236 · function

```
void UAudioComponentGroup::DisableVirtualization()
```

AST · строки 236–249

```
238 Если (bIsVirtualized)
241   Объявляет — TArray<FAudioParameter> Values = ParamsToSet;
242   Вызывает FAudioParameter::Merge(MoveTemp(Values), PersistentParams)
244   Записывает в ParamsToSet значение PersistentParams
246   Записывает в bIsVirtualized значение false
247   Вызывает OnUnvirtualized.Broadcast()
```

<a id="sym-98615"></a>

## UAudioComponentGroup::AddExtension

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 251 · function

```
void UAudioComponentGroup::AddExtension(TScriptInterface<IAudioComponentGroupExtension> NewExtension)
```

AST · строки 251–255

```
253 Вызывает Extensions.AddUnique(NewExtension)
254 Вызывает NewExtension->OnAddedToGroup(this)
```

<a id="sym-98616"></a>

## UAudioComponentGroup::RemoveExtension

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 257 · function

```
void UAudioComponentGroup::RemoveExtension(TScriptInterface<IAudioComponentGroupExtension> NewExtension)
```

Передаёт управление Extensions.Remove с аргументами NewExtension. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает Extensions.Remove(NewExtension)
```

<a id="sym-98617"></a>

## UAudioComponentGroup::UpdateExtensions

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 262 · function

```
void UAudioComponentGroup::UpdateExtensions(const float DeltaTime)
```

AST · строки 262–286

```
264 Объявляет — FAudioComponentModifier ExtensionModifier;
265 Перебор — for(TScriptInterface<IAudioComponentGroupExtension> Extension : Extensions)
267   Вызывает Extension->Update(DeltaTime, this, ExtensionModifier)
270 Вызывает ExtensionModifier.Combine(GroupModifier)
272 Если (bIsVirtualized)
274   Записывает в ExtensionModifier.Volume значение 0.f
277 Если (ExtensionModifier.IsNearlyEqual(CachedModifier) == false)
279   Вызывает IterateComponents([this, &ExtensionModifier](UAudioComponent* Component) { ApplyModifiers(Component, ExtensionModifier); })
284   Записывает в CachedModifier значение ExtensionModifier
```

<a id="sym-98618"></a>

## UAudioComponentGroup::UpdateExtensions::__anonf7966c450102

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 280 · function

```
UAudioComponentGroup::UpdateExtensions::__anonf7966c450102(UAudioComponent* Component)
```

Лямбда AST · строки 280–282

```
279 Захват лямбды — [this, &ExtensionModifier]
281 Вызывает ApplyModifiers(Component, ExtensionModifier)
```

<a id="sym-98619"></a>

## UAudioComponentGroup::TickComponent

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 288 · function

```
void UAudioComponentGroup::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 288–301

```
290 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAudioComponentGroup::TickComponent)
292 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
294 Вызывает UpdateExtensions(DeltaTime)
296 Вызывает UpdateComponentParameters()
298 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
299   Вызывает FAudioComponentGroupDebug::DebugPrint(this)
```

<a id="sym-98620"></a>

## UAudioComponentGroup::GetFloatParamValue

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 303 · function

```
float UAudioComponentGroup::GetFloatParamValue(const FName ParamName) const
```

AST · строки 303–311

```
305 Если (const FAudioParameter* FoundParam = GetParamInternal(ParamName))
307   Возвращает FoundParam->FloatParam
310 Возвращает 0.f
```

<a id="sym-98621"></a>

## UAudioComponentGroup::GetBoolParamValue

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 313 · function

```
bool UAudioComponentGroup::GetBoolParamValue(const FName ParamName) const
```

AST · строки 313–321

```
315 Если (const FAudioParameter* FoundParam = GetParamInternal(ParamName))
317   Возвращает FoundParam->BoolParam
320 Возвращает false
```

<a id="sym-98622"></a>

## UAudioComponentGroup::GetStringParamValue

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 323 · function

```
FString UAudioComponentGroup::GetStringParamValue(const FName ParamName) const
```

AST · строки 323–331

```
325 Если (const FAudioParameter* FoundParam = GetParamInternal(ParamName))
327   Возвращает FoundParam->StringParam
330 Возвращает FString()
```

<a id="sym-98623"></a>

## UAudioComponentGroup::SubscribeToStringParam

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 333 · function

```
void UAudioComponentGroup::SubscribeToStringParam(const FName ParamName,FStringParamCallback Delegate)
```

AST · строки 333–344

```
335 Если (TArray<FStringParamCallback>* StringCallbacks = StringSubscriptions.Find(ParamName))
337   Вызывает StringCallbacks->Add(Delegate)
339 Иначе
341   Объявляет — TArray<FStringParamCallback> NewSubscription = { Delegate };
342   Вызывает StringSubscriptions.Add(ParamName, NewSubscription)
```

<a id="sym-98624"></a>

## UAudioComponentGroup::SubscribeToEvent

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 346 · function

```
void UAudioComponentGroup::SubscribeToEvent(const FName EventName,FSoundCallback Delegate)
```

AST · строки 346–357

```
348 Если (TArray<FSoundCallback>* EventCallbacks = EventSubscriptions.Find(EventName))
350   Вызывает EventCallbacks->AddUnique(Delegate)
352 Иначе
354   Объявляет — TArray<FSoundCallback> NewSubscription = { Delegate };
355   Вызывает EventSubscriptions.Add(EventName, NewSubscription)
```

<a id="sym-98625"></a>

## UAudioComponentGroup::SubscribeToBool

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 359 · function

```
void UAudioComponentGroup::SubscribeToBool(const FName ParamName,FBoolParamCallback Delegate)
```

AST · строки 359–370

```
361 Если (TArray<FBoolParamCallback>* Callbacks = BoolSubscriptions.Find(ParamName))
363   Вызывает Callbacks->AddUnique(Delegate)
365 Иначе
367   Объявляет — TArray<FBoolParamCallback> NewSubscription = { Delegate };
368   Вызывает BoolSubscriptions.Add(ParamName, NewSubscription)
```

<a id="sym-98626"></a>

## UAudioComponentGroup::UnsubscribeObject

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 372 · function

```
void UAudioComponentGroup::UnsubscribeObject(const UObject * Object)
```

AST · строки 372–406

```
374 Перебор — for (TPair<FName,TArray<FBoolParamCallback>>& BoolCallbacks : BoolSubscriptions)
376   Цикл — for (TArray<FBoolParamCallback>::TIterator BoolCallbackIt = BoolCallbacks.Value.CreateIterator(); BoolCallbackIt; ++BoolCallbackIt)
378     Если (!BoolCallbackIt->IsBound() || BoolCallbackIt->GetUObject() == Object)
380       Вызывает BoolCallbackIt.RemoveCurrent()
385 Перебор — for (TPair<FName,TArray<FStringParamCallback>>& StringCallbacks : StringSubscriptions)
387   Цикл — for (TArray<FStringParamCallback>::TIterator StringCallbackIt = StringCallbacks.Value.CreateIterator(); StringCallbackIt; ++StringCallbackIt)
389     Если (!StringCallbackIt->IsBound() || StringCallbackIt->GetUObject() == Object)
391       Вызывает StringCallbackIt.RemoveCurrent()
396 Перебор — for (TPair<FName,TArray<FSoundCallback>>& Callbacks : EventSubscriptions)
398   Цикл — for (TArray<FSoundCallback>::TIterator CallbackIt = Callbacks.Value.CreateIterator(); CallbackIt; ++CallbackIt)
400     Если (!CallbackIt->IsBound() || CallbackIt->GetUObject() == Object)
402       Вызывает CallbackIt.RemoveCurrent()
```

<a id="sym-98627"></a>

## UAudioComponentGroup::ResetParameters

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 408 · function

```
void UAudioComponentGroup::ResetParameters()
```

Передаёт управление PersistentParams.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 408–411

```
410 Вызывает PersistentParams.Reset()
```

<a id="sym-98628"></a>

## UAudioComponentGroup::SetTriggerParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 413 · function

```
void UAudioComponentGroup::SetTriggerParameter(FName InName)
```

AST · строки 413–424

```
415 Вызывает ExecuteEventSubscriptions(InName)
417 Вызывает IterateComponents([InName](UAudioComponent* Component) { if (Component->IsPlaying()) { Component->SetTriggerParameter(InName); } })
```

<a id="sym-98629"></a>

## UAudioComponentGroup::SetTriggerParameter::__anonf7966c450202

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 418 · function

```
UAudioComponentGroup::SetTriggerParameter::__anonf7966c450202(UAudioComponent* Component)
```

Лямбда AST · строки 418–423

```
417 Захват лямбды — [InName]
419 Если (Component->IsPlaying())
421   Вызывает Component->SetTriggerParameter(InName)
```

<a id="sym-98630"></a>

## UAudioComponentGroup::SetBoolParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 426 · function

```
void UAudioComponentGroup::SetBoolParameter(FName InName,bool InBool)
```

AST · строки 426–429

```
428 Вызывает SetParameters({ FAudioParameter(InName, InBool) })
```

<a id="sym-98631"></a>

## UAudioComponentGroup::SetBoolArrayParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 431 · function

```
void UAudioComponentGroup::SetBoolArrayParameter(FName InName,const TArray<bool> & InValue)
```

AST · строки 431–434

```
433 Вызывает SetParameters({ FAudioParameter(InName, InValue) })
```

<a id="sym-98632"></a>

## UAudioComponentGroup::SetIntParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 436 · function

```
void UAudioComponentGroup::SetIntParameter(FName InName,int32 InInt)
```

AST · строки 436–439

```
438 Вызывает SetParameters({ FAudioParameter(InName, InInt) })
```

<a id="sym-98633"></a>

## UAudioComponentGroup::SetIntArrayParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 441 · function

```
void UAudioComponentGroup::SetIntArrayParameter(FName InName,const TArray<int32> & InValue)
```

AST · строки 441–444

```
443 Вызывает SetParameters({ FAudioParameter(InName, InValue) })
```

<a id="sym-98634"></a>

## UAudioComponentGroup::SetFloatParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 446 · function

```
void UAudioComponentGroup::SetFloatParameter(FName InName,float InFloat)
```

AST · строки 446–449

```
448 Вызывает SetParameters({ FAudioParameter(InName, InFloat) })
```

<a id="sym-98635"></a>

## UAudioComponentGroup::SetFloatArrayParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 451 · function

```
void UAudioComponentGroup::SetFloatArrayParameter(FName InName,const TArray<float> & InValue)
```

AST · строки 451–454

```
453 Вызывает SetParameters({ FAudioParameter(InName, InValue) })
```

<a id="sym-98636"></a>

## UAudioComponentGroup::SetStringParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 456 · function

```
void UAudioComponentGroup::SetStringParameter(FName InName,const FString & InValue)
```

AST · строки 456–459

```
458 Вызывает SetParameters({ FAudioParameter(InName, InValue) })
```

<a id="sym-98637"></a>

## UAudioComponentGroup::SetStringArrayParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 461 · function

```
void UAudioComponentGroup::SetStringArrayParameter(FName InName,const TArray<FString> & InValue)
```

AST · строки 461–464

```
463 Вызывает SetParameters({ FAudioParameter(InName, InValue) })
```

<a id="sym-98638"></a>

## UAudioComponentGroup::SetObjectParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 466 · function

```
void UAudioComponentGroup::SetObjectParameter(FName InName,UObject * InValue)
```

AST · строки 466–469

```
468 Вызывает SetParameters({ FAudioParameter(InName, InValue) })
```

<a id="sym-98639"></a>

## UAudioComponentGroup::SetObjectArrayParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 471 · function

```
void UAudioComponentGroup::SetObjectArrayParameter(FName InName,const TArray<UObject * > & InValue)
```

AST · строки 471–474

```
473 Вызывает SetParameters({ FAudioParameter(InName, InValue) })
```

<a id="sym-98640"></a>

## UAudioComponentGroup::SetParameters_Blueprint

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 476 · function

```
void UAudioComponentGroup::SetParameters_Blueprint(const TArray<FAudioParameter> & InParameters)
```

AST · строки 476–480

```
478 Объявляет — TArray<FAudioParameter> Values = InParameters;
479 Вызывает SetParameters(MoveTemp(Values))
```

<a id="sym-98641"></a>

## UAudioComponentGroup::SetParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 482 · function

```
void UAudioComponentGroup::SetParameter(FAudioParameter && InValue)
```

AST · строки 482–485

```
484 Вызывает SetParameters({ MoveTemp(InValue) })
```

<a id="sym-98642"></a>

## UAudioComponentGroup::SetParameters

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 487 · function

```
void UAudioComponentGroup::SetParameters(TArray<FAudioParameter> && InValues)
```

AST · строки 487–516

```
489 Вызывает InValues.RemoveAll([](FAudioParameter& Param) { return Param.ParamName.IsNone(); })
491 Перебор — for (FAudioParameter& Parameter : InValues)
493   Выбор ветви — switch (Parameter.ParamType)
495     Ветка EAudioParameterType::Boolean
496       Если (GetBoolParamValue(Parameter.ParamName) != Parameter.BoolParam)
498         Вызывает ExecuteBoolParamSubscriptions(Parameter)
500       Выходит из ближайшего цикла или switch — break;
501     Ветка EAudioParameterType::Trigger
502       Вызывает ExecuteEventSubscriptions(Parameter.ParamName)
503       Выходит из ближайшего цикла или switch — break;
504     Ветка EAudioParameterType::String
505       Если (GetStringParamValue(Parameter.ParamName) != Parameter.StringParam)
507         Вызывает ExecuteStringParamSubscriptions(Parameter)
509       Выходит из ближайшего цикла или switch — break;
510     Ветка default
511       Выходит из ближайшего цикла или switch — break;
515 Вызывает FAudioParameter::Merge(MoveTemp(InValues), ParamsToSet)
```

<a id="sym-98643"></a>

## UAudioComponentGroup::SetParameters::__anonf7966c450302

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 489 · function

```
UAudioComponentGroup::SetParameters::__anonf7966c450302(FAudioParameter& Param)
```

Лямбда AST · строки 489–489

```
489 Захват лямбды — []
489 Возвращает Param.ParamName.IsNone()
```

<a id="sym-98644"></a>

## UAudioComponentGroup::ApplyParams

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 518 · function

```
void UAudioComponentGroup::ApplyParams(UAudioComponent * Component) const
```

AST · строки 518–537

```
520 Если (Component)
522   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAudioComponentGroup::ApplyParams)
525   Если (Component->IsPlaying())
527     Объявляет — TArray<FAudioParameter> Params = PersistentParams;
528     Вызывает Component->SetParameters(MoveTemp(Params))
530   Иначе
533     Объявляет — TArray<FAudioParameter>& InstanceParameters = Component->GetInstanceParameters();
534     Вызывает InstanceParameters.Append(PersistentParams)
```

<a id="sym-98645"></a>

## UAudioComponentGroup::ApplyModifiers

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 539 · function

```
void UAudioComponentGroup::ApplyModifiers(UAudioComponent * Component,const FAudioComponentModifier & Modifier) const
```

AST · строки 539–547

```
541 Если (Component)
543   Вызывает Component->SetVolumeMultiplier(Modifier.Volume)
544   Вызывает Component->SetPitchMultiplier(Modifier.Pitch)
545   Вызывает Component->SetLowPassFilterFrequency(Modifier.LowPassFrequency)
```

<a id="sym-98646"></a>

## UAudioComponentGroup::IterateComponents

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 549 · function

```
void UAudioComponentGroup::IterateComponents(const TFunction<void (UAudioComponent *)> OnIterate)
```

AST · строки 549–565

```
551 Вызывает Components.RemoveAll([](const UAudioComponent* Component) { return !Component; })
552 Перебор — for (UAudioComponent* Component : Components)
554   Если (Component->IsActive())
556     Вызывает OnIterate(Component)
560 Вызывает ExternalComponents.RemoveAll([](const TWeakObjectPtr<UAudioComponent> WeakComponent) { return !WeakComponent.IsValid(); })
561 Перебор — for (TWeakObjectPtr<UAudioComponent>& WeakComponent : ExternalComponents)
563   Вызывает OnIterate(WeakComponent.Get())
```

<a id="sym-98647"></a>

## UAudioComponentGroup::IterateComponents::__anonf7966c450402

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 551 · function

```
UAudioComponentGroup::IterateComponents::__anonf7966c450402(const UAudioComponent* Component)
```

Лямбда AST · строки 551–551

```
551 Захват лямбды — []
551 Возвращает !Component
```

<a id="sym-98648"></a>

## UAudioComponentGroup::IterateComponents::__anonf7966c450502

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 560 · function

```
UAudioComponentGroup::IterateComponents::__anonf7966c450502(const TWeakObjectPtr<UAudioComponent> WeakComponent)
```

Лямбда AST · строки 560–560

```
560 Захват лямбды — []
560 Возвращает !WeakComponent.IsValid()
```

<a id="sym-98649"></a>

## UAudioComponentGroup::UpdateComponentParameters

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 567 · function

```
void UAudioComponentGroup::UpdateComponentParameters()
```

AST · строки 567–588

```
569 Если (ParamsToSet.IsEmpty())
571   Завершает вызов без значения
574 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAudioComponentGroup::UpdateComponentParameters)
576 Если (bIsVirtualized == false)
578   Вызывает IterateComponents([this](UAudioComponent* Component) { // todo: this could be a LOT of tiny allocs... can anything be done about that? TArray<FAudioParameter> Values = ParamsToSet; Component->SetParameters(MoveTemp(Values)); })
586 Вызывает FAudioParameter::Merge(MoveTemp(ParamsToSet), PersistentParams)
587 Вызывает ParamsToSet.Reset()
```

<a id="sym-98650"></a>

## UAudioComponentGroup::UpdateComponentParameters::__anonf7966c450602

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 579 · function

```
UAudioComponentGroup::UpdateComponentParameters::__anonf7966c450602(UAudioComponent* Component)
```

Лямбда AST · строки 579–583

```
578 Захват лямбды — [this]
581 Объявляет — TArray<FAudioParameter> Values = ParamsToSet;
582 Вызывает Component->SetParameters(MoveTemp(Values))
```

<a id="sym-98651"></a>

## UAudioComponentGroup::GetComponentVolume

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 590 · function

```
float UAudioComponentGroup::GetComponentVolume() const
```

AST · строки 590–598

```
592 Если (bIsVirtualized)
594   Возвращает 0.f
597 Возвращает CachedModifier.Volume
```

<a id="sym-98652"></a>

## UAudioComponentGroup::ExecuteStringParamSubscriptions

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 600 · function

```
void UAudioComponentGroup::ExecuteStringParamSubscriptions(const FAudioParameter & StringParam)
```

AST · строки 600–621

```
602 Если (StringParam.ParamType != EAudioParameterType::String)
604   Завершает вызов без значения
607 Если (TArray<FStringParamCallback>* StringCallbacks = StringSubscriptions.Find(StringParam.ParamName))
609   Цикл — for (TArray<FStringParamCallback>::TIterator StringCallbackIt = StringCallbacks->CreateIterator(); StringCallbackIt; ++StringCallbackIt)
611     Если (StringCallbackIt->IsBound())
613       Вызывает StringCallbackIt->Execute(StringParam.StringParam)
615     Иначе
617       Вызывает StringCallbackIt.RemoveCurrent()
```

<a id="sym-98653"></a>

## UAudioComponentGroup::ExecuteBoolParamSubscriptions

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 623 · function

```
void UAudioComponentGroup::ExecuteBoolParamSubscriptions(const FAudioParameter & BoolParam)
```

AST · строки 623–644

```
625 Если (BoolParam.ParamType != EAudioParameterType::Boolean)
627   Завершает вызов без значения
630 Если (TArray<FBoolParamCallback>* BoolCallbacks = BoolSubscriptions.Find(BoolParam.ParamName))
632   Цикл — for (TArray<FBoolParamCallback>::TIterator BoolCallbackIt = BoolCallbacks->CreateIterator(); BoolCallbackIt; ++BoolCallbackIt)
634     Если (BoolCallbackIt->IsBound())
636       Вызывает BoolCallbackIt->Execute(BoolParam.BoolParam)
638     Иначе
640       Вызывает BoolCallbackIt.RemoveCurrent()
```

<a id="sym-98654"></a>

## UAudioComponentGroup::ExecuteEventSubscriptions

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 646 · function

```
void UAudioComponentGroup::ExecuteEventSubscriptions(const FName EventName)
```

AST · строки 646–667

```
648 Если (EventName.IsNone())
650   Завершает вызов без значения
653 Если (TArray<FSoundCallback>* Callbacks = EventSubscriptions.Find(EventName))
655   Цикл — for (TArray<FSoundCallback>::TIterator CallbackIt = Callbacks->CreateIterator(); CallbackIt; ++CallbackIt)
657     Если (CallbackIt->IsBound())
659       Вызывает CallbackIt->Execute(EventName)
661     Иначе
663       Вызывает CallbackIt.RemoveCurrent()
```

<a id="sym-98655"></a>

## UAudioComponentGroup::GetParamInternal

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 669 · function

```
const FAudioParameter * UAudioComponentGroup::GetParamInternal(const FName ParamName) const
```

AST · строки 669–672

```
671 Возвращает PersistentParams.FindByPredicate([ParamName](const FAudioParameter& Param) { return Param.ParamName == ParamName; })
```

<a id="sym-98656"></a>

## UAudioComponentGroup::GetParamInternal::__anonf7966c450702

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroup.cpp, строка 671 · function

```
UAudioComponentGroup::GetParamInternal::__anonf7966c450702(const FAudioParameter& Param)
```

Лямбда AST · строки 671–671

```
671 Захват лямбды — [ParamName]
671 Возвращает Param.ParamName == ParamName
```

<a id="sym-98657"></a>

## FAudioComponentGroupDebug::DebugPrint

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroupDebug.cpp, строка 49 · function

```
void FAudioComponentGroupDebug::DebugPrint(const UAudioComponentGroup * ComponentGroup)
```

AST · строки 49–86

```
51 Объявляет — using namespace AudioComponentGroupCVars ;
53 Если (ComponentGroup == nullptr)
55   Завершает вызов без значения
58 Если (LIKELY(PrintSoundParams <= 0 && PrintActiveSounds <= 0))
60   Завершает вызов без значения
63 Объявляет — const AActor* ComponentGroupOwner = ComponentGroup->GetOwner();
64 Вызывает check(ComponentGroupOwner)
66 Если (PrintSoundParamsActorFilter.Equals(TEXT("All"), ESearchCase::IgnoreCase) == false && ComponentGroupOwner->GetName().Contains(PrintSoundParamsActorFilter) == false)
69   Завершает вызов без значения
72 Объявляет — FString OutString = ComponentGroup->GetOwner()->GetName();
73 Обновляет OutString операцией += с LINE_TERMINATOR
75 Если (UNLIKELY(PrintSoundParams >= 1))
77   Обновляет OutString операцией += с DebugPrintParams(ComponentGroup)
80 Если (UNLIKELY(PrintActiveSounds >= 1))
82   Обновляет OutString операцией += с DebugPrintActiveSounds(ComponentGroup)
85 Вызывает PrintDebugString(OutString, ComponentGroup->GetOwner(), GetDebugStringColor(ComponentGroup->bIsVirtualized))
```

<a id="sym-98658"></a>

## FAudioComponentGroupDebug::DebugPrintParams

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroupDebug.cpp, строка 88 · function

```
FString FAudioComponentGroupDebug::DebugPrintParams(const UAudioComponentGroup * ComponentGroup)
```

AST · строки 88–107

```
90 Объявляет — using namespace AudioComponentGroupCVars ;
92 Объявляет — FString OutString;
94 Объявляет — const bool bPrintAllParams = PrintSoundParamsParamFilter.Equals(TEXT("All"), ESearchCase::IgnoreCase);
96 Перебор — for (const FAudioParameter& Param : ComponentGroup->PersistentParams)
98   Если (bPrintAllParams || Param.ParamName.ToString().Contains(PrintSoundParamsParamFilter))
100     Обновляет OutString операцией += с GetDebugParamString(Param)
104 Обновляет OutString операцией += с LINE_TERMINATOR
106 Возвращает OutString
```

<a id="sym-98659"></a>

## FAudioComponentGroupDebug::GetDebugStringColor

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroupDebug.cpp, строка 109 · function

```
FColor FAudioComponentGroupDebug::GetDebugStringColor(const bool bVirtualized)
```

AST · строки 109–117

```
111 Если (bVirtualized)
113   Возвращает FColor::Yellow
116 Возвращает FColor::Green
```

<a id="sym-98660"></a>

## FAudioComponentGroupDebug::GetDebugParamString

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroupDebug.cpp, строка 119 · function

```
FString FAudioComponentGroupDebug::GetDebugParamString(const FAudioParameter & Param)
```

AST · строки 119–134

```
121 Выбор ветви — switch (Param.ParamType)
123   Ветка EAudioParameterType::Boolean
124     Возвращает FString::Printf(TEXT("%s : %s \n"), *Param.ParamName.ToString(), Param.BoolParam ? TEXT("true") : TEXT("false"))
125   Ветка EAudioParameterType::Float
126     Возвращает FString::Printf(TEXT("%s : %f \n"), *Param.ParamName.ToString(), Param.FloatParam)
127   Ветка EAudioParameterType::Integer
128     Возвращает FString::Printf(TEXT("%s : %d \n"), *Param.ParamName.ToString(), Param.IntParam)
129   Ветка EAudioParameterType::String
130     Возвращает FString::Printf(TEXT("%s : %s \n"), *Param.ParamName.ToString(), *Param.StringParam)
131   Ветка default
132     Возвращает FString::Printf(TEXT("%s : Unsupported Type \n"), *Param.ParamName.ToString())
```

<a id="sym-98661"></a>

## FAudioComponentGroupDebug::DebugPrintActiveSounds

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroupDebug.cpp, строка 136 · function

```
FString FAudioComponentGroupDebug::DebugPrintActiveSounds(const UAudioComponentGroup * ComponentGroup)
```

AST · строки 136–159

```
138 Объявляет — FString OutString;
140 Перебор — for(const UAudioComponent* Component : ComponentGroup->Components)
142   Если (Component && Component->Sound && Component->IsActive())
144     Обновляет OutString операцией += с FString::Printf(TEXT("%s \n"), *(Component->Sound->GetName()))
148 Перебор — for(const TWeakObjectPtr<UAudioComponent>& Component : ComponentGroup->ExternalComponents)
150   Если (Component.IsValid() && Component->Sound && Component->IsActive())
152     Обновляет OutString операцией += с FString::Printf(TEXT("%s \n"), *(Component->Sound->GetName()))
156 Обновляет OutString операцией += с LINE_TERMINATOR
158 Возвращает OutString
```

<a id="sym-98662"></a>

## FAudioComponentGroupDebug::PrintDebugString

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioComponentGroupDebug.cpp, строка 161 · function

```
void FAudioComponentGroupDebug::PrintDebugString(const FString & InString,AActor * Owner,const FColor DrawColor)
```

AST · строки 161–169

```
163 Если (Owner == nullptr)
165   Завершает вызов без значения
168 Вызывает DrawDebugString(Owner->GetWorld(), FVector(0.0f, 0.0f, AudioComponentGroupCVars ::ZOffset), *InString, Owner, DrawColor, 0.0f, true)
```

<a id="sym-98663"></a>

## UAudioGameplayComponent::UAudioGameplayComponent

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioGameplayComponent.cpp, строка 8 · function

```
UAudioGameplayComponent::UAudioGameplayComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–15

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в PrimaryComponentTick.bCanEverTick значение false
12 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение false
13 Записывает в PrimaryComponentTick.bAllowTickOnDedicatedServer значение false
14 Вызывает PrimaryComponentTick.SetTickFunctionEnable(false)
```

<a id="sym-98664"></a>

## UAudioGameplayComponent::Activate

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioGameplayComponent.cpp, строка 17 · function

```
void UAudioGameplayComponent::Activate(bool bReset)
```

AST · строки 17–26

```
19 Объявляет — const bool bWasActive = IsActive();
20 Вызывает Super::Activate(bReset)
22 Если (!bWasActive && IsActive() && GetNetMode() != NM_DedicatedServer)
24   Вызывает Enable()
```

<a id="sym-98665"></a>

## UAudioGameplayComponent::Deactivate

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioGameplayComponent.cpp, строка 28 · function

```
void UAudioGameplayComponent::Deactivate()
```

AST · строки 28–37

```
30 Объявляет — const bool bWasActive = IsActive();
31 Вызывает Super::Deactivate()
33 Если (bWasActive && !IsActive() && GetNetMode() != NM_DedicatedServer)
35   Вызывает Disable()
```

<a id="sym-98666"></a>

## UAudioGameplayComponent::EndPlay

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioGameplayComponent.cpp, строка 39 · function

```
void UAudioGameplayComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 39–43

```
41 Вызывает Deactivate()
42 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-98667"></a>

## UAudioGameplayComponent::HasPayloadType

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioGameplayComponent.cpp, строка 45 · function

```
bool UAudioGameplayComponent::HasPayloadType(PayloadFlags InType) const
```

AST · строки 45–48

```
47 Возвращает (PayloadType & InType) != PayloadFlags::AGCP_None
```

<a id="sym-98668"></a>

## UAudioGameplayComponent::Enable

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioGameplayComponent.cpp, строка 50 · function

```
void UAudioGameplayComponent::Enable()
```

AST · строки 50–53

```
52 Вызывает UE_LOGF(AudioGameplayLog, VeryVerbose, "AudioGameplayComponent Enabled (%ls).", *GetFullName())
```

<a id="sym-98669"></a>

## UAudioGameplayComponent::Disable

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioGameplayComponent.cpp, строка 55 · function

```
void UAudioGameplayComponent::Disable()
```

AST · строки 55–58

```
57 Вызывает UE_LOGF(AudioGameplayLog, VeryVerbose, "AudioGameplayComponent Disabled (%ls).", *GetFullName())
```

<a id="sym-98670"></a>

## DEFINE_LOG_CATEGORY

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioGameplayModule.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(AudioGameplayLog)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-98671"></a>

## FAudioGameplayModule::StartupModule

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioGameplayModule.cpp, строка 23 · function

```
void FAudioGameplayModule::StartupModule()
```

AST · строки 23–26

```
25 Вызывает UE_LOGF(AudioGameplayLog, Log, "%ls", ANSI_TO_TCHAR(__FUNCTION__))
```

<a id="sym-98672"></a>

## FAudioGameplayModule::ShutdownModule

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioGameplayModule.cpp, строка 28 · function

```
void FAudioGameplayModule::ShutdownModule()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-98673"></a>

## UAudioRequirementPreset::UAudioRequirementPreset

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioGameplayRequirements.cpp, строка 7 · function

```
UAudioRequirementPreset::UAudioRequirementPreset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-98674"></a>

## UAudioRequirementPreset::Matches

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioGameplayRequirements.cpp, строка 12 · function

```
bool UAudioRequirementPreset::Matches(const FGameplayTagContainer & Tags) const
```

AST · строки 12–15

```
14 Возвращает Query.IsEmpty() || Query.Matches(Tags)
```

<a id="sym-98675"></a>

## FAudioGameplayRequirements::Matches

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioGameplayRequirements.cpp, строка 17 · function

```
bool FAudioGameplayRequirements::Matches(const FGameplayTagContainer & Tags) const
```

AST · строки 17–30

```
19 Если (Preset && !Preset->Matches(Tags))
21   Возвращает false
24 Если (!Custom.IsEmpty() && !Custom.Matches(Tags))
26   Возвращает false
29 Возвращает true
```

<a id="sym-98676"></a>

## UE::Audio::FShuffleUtil::Initialize

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioGameplayShuffle.cpp, строка 7 · function

```
void UE::Audio::FShuffleUtil::Initialize(int32 ArraySize)
```

AST · строки 7–17

```
9 Вызывает ShuffleArray.SetNum(ArraySize)
11 Цикл — for (int32 i = 0; i < ShuffleArray.Num(); i++)
13   Записывает в ShuffleArray[i] значение i
16 Вызывает Shuffle()
```

<a id="sym-98677"></a>

## UE::Audio::FShuffleUtil::GetNextIndex

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioGameplayShuffle.cpp, строка 19 · function

```
uint8 UE::Audio::FShuffleUtil::GetNextIndex()
```

AST · строки 19–34

```
21 Объявляет — const int32 ShuffleArraySize = ShuffleArray.Num();
22 Если (ShuffleArraySize == 0)
24   Возвращает INDEX_NONE
27 Если (ShuffleMarker > ShuffleArraySize)
29   Вызывает Shuffle()
33 Возвращает ShuffleArray[ShuffleMarker--]
```

<a id="sym-98678"></a>

## UE::Audio::FShuffleUtil::Shuffle

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioGameplayShuffle.cpp, строка 36 · function

```
void UE::Audio::FShuffleUtil::Shuffle()
```

AST · строки 36–49

```
38 Объявляет — const int32 LastIndex = ShuffleArray.Num() - 1;
39 Цикл — for (int32 i = 0; i <= LastIndex; ++i)
41   Объявляет — const int32 SwapIndex = FMath::RandRange(i, LastIndex);
42   Если (i != SwapIndex)
44     Вызывает ShuffleArray.Swap(i, SwapIndex)
48 Записывает в ShuffleMarker значение LastIndex
```

<a id="sym-98679"></a>

## UAudioGameplayTagCacheSubsystem::ShouldCreateSubsystem

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioGameplayTagCacheSubsystem.cpp, строка 20 · function

```
bool UAudioGameplayTagCacheSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 20–28

```
22 Если (AudioGameplayTagCacheConsoleVariables::bEnabled == 0)
24   Возвращает false
27 Возвращает Super::ShouldCreateSubsystem(Outer)
```

<a id="sym-98680"></a>

## UAudioGameplayTagCacheSubsystem::Deinitialize

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioGameplayTagCacheSubsystem.cpp, строка 30 · function

```
void UAudioGameplayTagCacheSubsystem::Deinitialize()
```

AST · строки 30–35

```
32 Вызывает GameplayTagCache.Empty()
34 Вызывает Super::Deinitialize()
```

<a id="sym-98681"></a>

## UAudioGameplayTagCacheSubsystem::Get

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioGameplayTagCacheSubsystem.cpp, строка 37 · function

```
UAudioGameplayTagCacheSubsystem * UAudioGameplayTagCacheSubsystem::Get(const UWorld * WorldContext)
```

AST · строки 37–45

```
39 Если (WorldContext)
41   Возвращает WorldContext->GetSubsystem<UAudioGameplayTagCacheSubsystem>()
44 Возвращает nullptr
```

<a id="sym-98682"></a>

## AudioParameterComponentUtils::TestEquivalence

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 25 · function

```
bool AudioParameterComponentUtils::TestEquivalence(const FAudioParameter & Lhs,const FAudioParameter & Rhs)
```

AST · строки 25–100

```
27 Если (Lhs.ParamType != Rhs.ParamType)
29   Возвращает false
32 Выбор ветви — switch (Rhs.ParamType)
34   Ветка EAudioParameterType::Boolean
36     Возвращает Lhs.BoolParam == Rhs.BoolParam
39   Ветка EAudioParameterType::BooleanArray
41     Возвращает Lhs.ArrayBoolParam == Rhs.ArrayBoolParam
44   Ветка EAudioParameterType::Float
46     Возвращает FMath::IsNearlyEqual(Lhs.FloatParam, Rhs.FloatParam)
49   Ветка EAudioParameterType::FloatArray
51     Возвращает Lhs.ArrayFloatParam == Rhs.ArrayFloatParam
54   Ветка EAudioParameterType::Integer
55   Ветка EAudioParameterType::NoneArray
57     Возвращает Lhs.IntParam == Rhs.IntParam
60   Ветка EAudioParameterType::IntegerArray
62     Возвращает Lhs.ArrayIntParam == Rhs.ArrayIntParam
65   Ветка EAudioParameterType::None
68     Возвращает FMath::IsNearlyEqual(Lhs.FloatParam, Rhs.FloatParam) && Lhs.BoolParam == Rhs.BoolParam && Lhs.IntParam == Rhs.IntParam && Lhs.ObjectParam == Rhs.ObjectParam && Lhs.ArrayFloatParam == Rhs.ArrayFloatParam && Lhs.ArrayBoolParam == Rhs.ArrayBoolParam && Lhs.ArrayIntParam == Rhs.ArrayIntParam && Lhs.ArrayObjectParam == Rhs.ArrayObjectParam && Lhs.StringParam == Rhs.StringParam && Lhs.ArrayStringParam == Rhs.ArrayStringParam
74   Ветка EAudioParameterType::Object
76     Возвращает Lhs.ObjectParam == Rhs.ObjectParam
79   Ветка EAudioParameterType::ObjectArray
81     Возвращает Lhs.ArrayObjectParam == Rhs.ArrayObjectParam
84   Ветка EAudioParameterType::String
86     Возвращает Lhs.StringParam == Rhs.StringParam
89   Ветка EAudioParameterType::StringArray
91     Возвращает Lhs.ArrayStringParam == Rhs.ArrayStringParam
94   Ветка default
95     Выходит из ближайшего цикла или switch — break;
99 Возвращает false
```

<a id="sym-98683"></a>

## DEFINE_LOG_CATEGORY

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 103 · prototype

```
DEFINE_LOG_CATEGORY(LogAudioParameterComponent)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-98684"></a>

## UAudioParameterComponent::GetActorSoundParams_Implementation

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 105 · function

```
void UAudioParameterComponent::GetActorSoundParams_Implementation(TArray<FAudioParameter> & Params) const
```

AST · строки 105–108

```
107 Вызывает Params.Append(GetParameters())
```

<a id="sym-98685"></a>

## UAudioParameterComponent::ResetParameters

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 110 · function

```
void UAudioParameterComponent::ResetParameters()
```

AST · строки 110–114

```
112 Объявляет — int32 CurrSize = Parameters.Num();
113 Вызывает Parameters.Reset(CurrSize)
```

<a id="sym-98686"></a>

## UAudioParameterComponent::SetTriggerParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 116 · function

```
void UAudioParameterComponent::SetTriggerParameter(FName InName)
```

Передаёт управление UE_LOGF с аргументами LogAudio, Warning, "Trigger parameter not supported for UAudioParameterComponent". Сам вызов записан как отдельная инструкция.

AST · строки 116–120

```
119 Вызывает UE_LOGF(LogAudio, Warning, "Trigger parameter not supported for UAudioParameterComponent")
```

<a id="sym-98687"></a>

## UAudioParameterComponent::SetBoolParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 122 · function

```
void UAudioParameterComponent::SetBoolParameter(FName InName,bool InValue)
```

AST · строки 122–125

```
124 Вызывает SetParameterInternal(FAudioParameter(InName, InValue))
```

<a id="sym-98688"></a>

## UAudioParameterComponent::SetBoolArrayParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 127 · function

```
void UAudioParameterComponent::SetBoolArrayParameter(FName InName,const TArray<bool> & InValue)
```

AST · строки 127–130

```
129 Вызывает SetParameterInternal(FAudioParameter(InName, InValue))
```

<a id="sym-98689"></a>

## UAudioParameterComponent::SetIntParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 132 · function

```
void UAudioParameterComponent::SetIntParameter(FName InName,int32 InValue)
```

AST · строки 132–135

```
134 Вызывает SetParameterInternal(FAudioParameter(InName, InValue))
```

<a id="sym-98690"></a>

## UAudioParameterComponent::SetIntArrayParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 137 · function

```
void UAudioParameterComponent::SetIntArrayParameter(FName InName,const TArray<int32> & InValue)
```

AST · строки 137–140

```
139 Вызывает SetParameterInternal(FAudioParameter(InName, InValue))
```

<a id="sym-98691"></a>

## UAudioParameterComponent::SetFloatParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 142 · function

```
void UAudioParameterComponent::SetFloatParameter(FName InName,float InValue)
```

AST · строки 142–145

```
144 Вызывает SetParameterInternal(FAudioParameter(InName, InValue))
```

<a id="sym-98692"></a>

## UAudioParameterComponent::SetFloatArrayParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 147 · function

```
void UAudioParameterComponent::SetFloatArrayParameter(FName InName,const TArray<float> & InValue)
```

AST · строки 147–150

```
149 Вызывает SetParameterInternal(FAudioParameter(InName, InValue))
```

<a id="sym-98693"></a>

## UAudioParameterComponent::SetStringParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 152 · function

```
void UAudioParameterComponent::SetStringParameter(FName InName,const FString & InValue)
```

AST · строки 152–155

```
154 Вызывает SetParameterInternal(FAudioParameter(InName, InValue))
```

<a id="sym-98694"></a>

## UAudioParameterComponent::SetStringArrayParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 157 · function

```
void UAudioParameterComponent::SetStringArrayParameter(FName InName,const TArray<FString> & InValue)
```

AST · строки 157–160

```
159 Вызывает SetParameterInternal(FAudioParameter(InName, InValue))
```

<a id="sym-98695"></a>

## UAudioParameterComponent::SetObjectParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 162 · function

```
void UAudioParameterComponent::SetObjectParameter(FName InName,UObject * InValue)
```

AST · строки 162–165

```
164 Вызывает SetParameterInternal(FAudioParameter(InName, InValue))
```

<a id="sym-98696"></a>

## UAudioParameterComponent::SetObjectArrayParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 167 · function

```
void UAudioParameterComponent::SetObjectArrayParameter(FName InName,const TArray<UObject * > & InValue)
```

AST · строки 167–170

```
169 Вызывает SetParameterInternal(FAudioParameter(InName, InValue))
```

<a id="sym-98697"></a>

## UAudioParameterComponent::SetParameters_Blueprint

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 172 · function

```
void UAudioParameterComponent::SetParameters_Blueprint(const TArray<FAudioParameter> & InParameters)
```

AST · строки 172–176

```
174 Объявляет — TArray<FAudioParameter> Values = InParameters;
175 Вызывает SetParameters(MoveTemp(Values))
```

<a id="sym-98698"></a>

## UAudioParameterComponent::SetParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 178 · function

```
void UAudioParameterComponent::SetParameter(FAudioParameter && InValue)
```

AST · строки 178–181

```
180 Вызывает SetParameterInternal(MoveTemp(InValue))
```

<a id="sym-98699"></a>

## UAudioParameterComponent::SetParameters

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 183 · function

```
void UAudioParameterComponent::SetParameters(TArray<FAudioParameter> && InValues)
```

AST · строки 183–206

```
185 Перебор — for (const FAudioParameter& Value : InValues)
187   Если (FAudioParameter* CurrentParam = FAudioParameter::FindOrAddParam(Parameters, Value.ParamName))
189     Объявляет — constexpr bool bInTakeName = false;
190     Вызывает CurrentParam->Merge(Value, bInTakeName)
195 Объявляет — TArray<TObjectPtr<UAudioComponent>> Components;
196 Вызывает GetAllAudioComponents(MutableView(Components))
198 Перебор — for (auto& Component : Components)
200   Если (Component && Component->IsPlaying())
202     Объявляет — TArray<FAudioParameter> ValuesTemp = InValues;
203     Вызывает Component->SetParameters(MoveTemp(ValuesTemp))
```

<a id="sym-98700"></a>

## UAudioParameterComponent::SetParameterInternal

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 208 · function

```
void UAudioParameterComponent::SetParameterInternal(FAudioParameter && InParam)
```

AST · строки 208–288

```
210 Если (InParam.ParamName.IsNone())
212   Завершает вызов без значения
215 Объявляет — const int32 StartingParamCount = Parameters.Num();
216 Если (FAudioParameter* CurrentParam = FAudioParameter::FindOrAddParam(Parameters, InParam.ParamName))
218   Если (AudioParameterComponentConsoleVariables::bSetParamOnlyOnValueChange != 0)
220     Если (StartingParamCount == Parameters.Num())
225       Если (AudioParameterComponentUtils::TestEquivalence(*CurrentParam, InParam))
227         Завершает вызов без значения
232   Объявляет — constexpr bool bInTakeName = false;
233   Вызывает CurrentParam->Merge(InParam, bInTakeName)
237 Вызывает LogParameter(InParam)
240 Ветка препроцессора — #if WITH_EDITORONLY_DATA
241   Если (OnParameterChanged.IsBound())
243     Вызывает OnParameterChanged.Broadcast(InParam)
248 Объявляет — TArray<UAudioComponent*> Components;
249 Вызывает GetAllAudioComponents(Components)
251 Объявляет — TArray<FAudioParameter> ParametersCopy;
252 Перебор — for (auto& Component : Components)
254   Если (Component == nullptr)
256     Переходит к следующей итерации — continue;
259   Если (Component->IsPlaying() && !Component->GetDisableParameterUpdatesWhilePlaying())
261     Если (FAudioDevice* AudioDevice = Component->GetAudioDevice())
263       Записывает в ParametersCopy значение Parameters
264       Если (USoundBase* Sound = Component->GetSound())
266         Объявляет — static const FName ProxyFeatureName("AudioParameterComponent");
267         Вызывает Sound->InitParameters(ParametersCopy, ProxyFeatureName)
272       Если (!ParametersCopy.IsEmpty())
274         Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.SoundParameterControllerInterface.SetParameters"), STAT_AudioSetParameters, STATGROUP_AudioThreadCommands)
276         Вызывает AudioDevice->SendCommandToActiveSounds(Component->GetInstanceOwnerID(), [AudioDevice, Params = MoveTemp(ParametersCopy)](FActiveSound& ActiveSound) { if (Audio::IParameterTransmitter* Transmitter = ActiveSound.GetTransmitter()) { TArray<FAudioParameter> TempParams = Params; Transmitter->SetParameters(MoveTemp(TempParams)); } }, GET_STATID(STAT_AudioSetParameters))
```

<a id="sym-98701"></a>

## UAudioParameterComponent::SetParameterInternal::__anon3d757b790102

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 277 · function

```
UAudioParameterComponent::SetParameterInternal::__anon3d757b790102(FActiveSound& ActiveSound)
```

Лямбда AST · строки 277–283

```
276 Захват лямбды — [AudioDevice, Params = MoveTemp(ParametersCopy)]
278 Если (Audio::IParameterTransmitter* Transmitter = ActiveSound.GetTransmitter())
280   Объявляет — TArray<FAudioParameter> TempParams = Params;
281   Вызывает Transmitter->SetParameters(MoveTemp(TempParams))
```

<a id="sym-98702"></a>

## UAudioParameterComponent::GetAllAudioComponents

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 290 · function

```
void UAudioParameterComponent::GetAllAudioComponents(TArray<UAudioComponent * > & Components) const
```

AST · строки 290–327

```
292 Объявляет — AActor* RootActor = GetOwner();
293 Если (USceneComponent* RootComp = RootActor->GetRootComponent())
296   Записывает в RootActor значение RootComp->GetAttachmentRootActor()
300 Объявляет — auto CollectFromActor = [&Components](const AActor* InActor) { if (InActor) { TArray<UAudioComponent*> TempComponents; constexpr bool bIncludeChildActors = false; InActor->GetComponents<UAudioComponent>(TempComponents, bIncludeChildActors); Components.Append(MoveTemp(TempComponents)); } };
311 Если (RootActor)
314   Вызывает CollectFromActor(RootActor)
317   Объявляет — TArray<AActor*> AttachedActors;
318   Объявляет — constexpr bool bResetArray = false;
319   Объявляет — constexpr bool bRecursivelyIncludeAttachedActors = true;
320   Вызывает RootActor->GetAttachedActors(AttachedActors, bResetArray, bRecursivelyIncludeAttachedActors)
322   Перебор — for (AActor* Actor : AttachedActors)
324     Вызывает CollectFromActor(Actor)
```

<a id="sym-98703"></a>

## UAudioParameterComponent::GetAllAudioComponents::__anon3d757b790202

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 301 · function

```
UAudioParameterComponent::GetAllAudioComponents::__anon3d757b790202(const AActor* InActor)
```

Лямбда AST · строки 301–309

```
300 Захват лямбды — [&Components]
302 Если (InActor)
304   Объявляет — TArray<UAudioComponent*> TempComponents;
305   Объявляет — constexpr bool bIncludeChildActors = false;
306   Вызывает InActor->GetComponents<UAudioComponent>(TempComponents, bIncludeChildActors)
307   Вызывает Components.Append(MoveTemp(TempComponents))
```

<a id="sym-98704"></a>

## UAudioParameterComponent::LogParameter

Plugins/AudioGameplay/Source/AudioGameplay/Private/AudioParameterComponent.cpp, строка 329 · function

```
void UAudioParameterComponent::LogParameter(FAudioParameter & InParam)
```

AST с фрагментами · строки 329–366

```
331 Если (!UE_LOG_ACTIVE(LogAudioParameterComponent, VeryVerbose))
333   Завершает вызов без значения
336 Объявляет — const AActor* Owner = GetOwner();
337 Если (Owner == nullptr)
339   Завершает вызов без значения
342 Объявляет — FString ParamTypeString;
343 Объявляет — const UEnum* ParamTypeEnum = StaticEnum<EAudioParameterType>();
344 Если (ParamTypeEnum != nullptr)
346   Записывает в ParamTypeString значение ParamTypeEnum->GetNameStringByIndex(static_cast<int32>(InParam.ParamType))
349 Объявляет — FString ParamValueString;
350 Выбор ветви — switch (InParam.ParamType)
352   Ветка EAudioParameterType::Boolean
353     Записывает в ParamValueString значение UKismetStringLibrary::Conv_BoolToString(InParam.BoolParam)
354     Выходит из ближайшего цикла или switch — break;
356   Ветка EAudioParameterType::Integer
357     Записывает в ParamValueString значение UKismetStringLibrary::Conv_IntToString(InParam.IntParam)
358     Выходит из ближайшего цикла или switch — break;
360   Ветка EAudioParameterType::Float
361     Записывает в ParamValueString значение FString::SanitizeFloat(InParam.FloatParam)
362     Выходит из ближайшего цикла или switch — break;
365 Вызывает UE_LOGF(LogAudioParameterComponent, VeryVerbose, "%ls: Set %ls %ls to %ls", *Owner->GetName(), *ParamTypeString, *InParam.ParamName.ToString(), *ParamValueString)
```

<a id="sym-98705"></a>

## FFilteredGameplayTagContainer::AddTagFiltered

Plugins/AudioGameplay/Source/AudioGameplay/Private/FilteredGameplayTagContainer.cpp, строка 5 · function

```
bool FFilteredGameplayTagContainer::AddTagFiltered(const FilteredGPTContainer::FGPTagQueryPair & InPair)
```

AST · строки 5–14

```
7 Если (!AddTagToContainers(InPair))
9   Возвращает false
12 Вызывает FilterTags()
13 Возвращает true
```

<a id="sym-98706"></a>

## FFilteredGameplayTagContainer::AddTagFiltered

Plugins/AudioGameplay/Source/AudioGameplay/Private/FilteredGameplayTagContainer.cpp, строка 16 · function

```
bool FFilteredGameplayTagContainer::AddTagFiltered(const FGameplayTag & InTag,const FGameplayTagQuery & InQuery)
```

AST · строки 16–19

```
18 Возвращает AddTagFiltered(FilteredGPTContainer::FGPTagQueryPair(InTag, InQuery))
```

<a id="sym-98707"></a>

## FFilteredGameplayTagContainer::RemoveTagFiltered

Plugins/AudioGameplay/Source/AudioGameplay/Private/FilteredGameplayTagContainer.cpp, строка 22 · function

```
bool FFilteredGameplayTagContainer::RemoveTagFiltered(const FGameplayTag & InTag)
```

AST · строки 22–31

```
24 Если (!RemoveTagFromContainers(InTag))
26   Возвращает false
29 Вызывает FilterTags()
30 Возвращает true
```

<a id="sym-98708"></a>

## FFilteredGameplayTagContainer::AddTagToContainers

Plugins/AudioGameplay/Source/AudioGameplay/Private/FilteredGameplayTagContainer.cpp, строка 33 · function

```
bool FFilteredGameplayTagContainer::AddTagToContainers(const FilteredGPTContainer::FGPTagQueryPair & InPair)
```

AST · строки 33–44

```
35 Если (!TagContainer.HasTagExact(InPair.Key) && (InPair.Value.IsEmpty() || TagContainer.MatchesQuery(InPair.Value)))
37   Вызывает GPTagQueryPairContainer.Add(InPair)
38   Вызывает TagContainer.AddTagFast(InPair.Key)
39   Вызывает OnGameplayTagAdded.Broadcast(InPair.Key)
40   Возвращает true
43 Возвращает false
```

<a id="sym-98709"></a>

## FFilteredGameplayTagContainer::RemoveTagFromContainers

Plugins/AudioGameplay/Source/AudioGameplay/Private/FilteredGameplayTagContainer.cpp, строка 46 · function

```
bool FFilteredGameplayTagContainer::RemoveTagFromContainers(const FGameplayTag & Tag)
```

AST · строки 46–61

```
48 Цикл — for (int32 i = GPTagQueryPairContainer.Num() - 1; i >= 0; --i)
50   Если (GPTagQueryPairContainer[i].Key == Tag)
52     Вызывает GPTagQueryPairContainer.RemoveAt(i)
53     Вызывает TagContainer.RemoveTag(Tag)
54     Вызывает OnGameplayTagRemoved.Broadcast(Tag)
55     Возвращает true
60 Возвращает false
```

<a id="sym-98710"></a>

## FFilteredGameplayTagContainer::FilterTags

Plugins/AudioGameplay/Source/AudioGameplay/Private/FilteredGameplayTagContainer.cpp, строка 63 · function

```
void FFilteredGameplayTagContainer::FilterTags()
```

AST · строки 63–84

```
65 Цикл — for (int32 i = GPTagQueryPairContainer.Num() - 1; i >= 0; --i)
67   Объявляет — const FilteredGPTContainer::FGPTagQueryPair& TagQueryPair = GPTagQueryPairContainer[i];
69   Если (TagQueryPair.Value.IsEmpty())
71     Переходит к следующей итерации — continue;
74   Если (!TagContainer.MatchesQuery(TagQueryPair.Value))
76     Объявляет — FGameplayTag TagToRemove = TagQueryPair.Key;
77     Вызывает GPTagQueryPairContainer.RemoveAt(i)
78     Вызывает TagContainer.RemoveTag(TagToRemove)
79     Вызывает OnGameplayTagRemoved.Broadcast(TagToRemove)
83 Вызывает CheckContainersConsistency()
```

<a id="sym-98711"></a>

## FFilteredGameplayTagContainer::CheckContainersConsistency

Plugins/AudioGameplay/Source/AudioGameplay/Private/FilteredGameplayTagContainer.cpp, строка 86 · function

```
void FFilteredGameplayTagContainer::CheckContainersConsistency()
```

AST · строки 86–89

```
88 Вызывает ensureMsgf(GPTagQueryPairContainer.Num() == TagContainer.Num(), TEXT("Expected Event and Tag Container to have the same lenght. GPTagQueryPairContainer: %d, TagContainer: %d"), GPTagQueryPairContainer.Num(), TagContainer.Num())
```

<a id="sym-98712"></a>

## USoundHandleSubsystem::ShouldCreateSubsystem

Plugins/AudioGameplay/Source/AudioGameplay/Private/SoundHandleSubsystem.cpp, строка 12 · function

```
bool USoundHandleSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 12–15

```
14 Возвращает Super::ShouldCreateSubsystem(Outer) && !IsRunningDedicatedServer()
```

<a id="sym-98713"></a>

## USoundHandleSubsystem::Initialize

Plugins/AudioGameplay/Source/AudioGameplay/Private/SoundHandleSubsystem.cpp, строка 17 · function

```
void USoundHandleSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 17–21

```
19 Вызывает Super::Initialize(Collection)
20 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-98714"></a>

## USoundHandleSubsystem::Deinitialize

Plugins/AudioGameplay/Source/AudioGameplay/Private/SoundHandleSubsystem.cpp, строка 23 · function

```
void USoundHandleSubsystem::Deinitialize()
```

AST · строки 23–28

```
25 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), this)
26 Вызывает ActiveHandles.Reset()
27 Вызывает Super::Deinitialize()
```

<a id="sym-98715"></a>

## USoundHandleSubsystem::NotifyActiveSoundDeleting

Plugins/AudioGameplay/Source/AudioGameplay/Private/SoundHandleSubsystem.cpp, строка 30 · function

```
void USoundHandleSubsystem::NotifyActiveSoundDeleting(const FActiveSound & ActiveSound)
```

Передаёт управление NotifySoundDeleting с аргументами ActiveSound. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает NotifySoundDeleting(ActiveSound)
```

<a id="sym-98716"></a>

## USoundHandleSubsystem::NotifyVirtualizedSoundDeleting

Plugins/AudioGameplay/Source/AudioGameplay/Private/SoundHandleSubsystem.cpp, строка 35 · function

```
void USoundHandleSubsystem::NotifyVirtualizedSoundDeleting(const FActiveSound & ActiveSound)
```

Передаёт управление NotifySoundDeleting с аргументами ActiveSound. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает NotifySoundDeleting(ActiveSound)
```

<a id="sym-98717"></a>

## USoundHandleSubsystem::NotifySoundDeleting

Plugins/AudioGameplay/Source/AudioGameplay/Private/SoundHandleSubsystem.cpp, строка 40 · function

```
void USoundHandleSubsystem::NotifySoundDeleting(const FActiveSound & ActiveSound)
```

AST · строки 40–52

```
42 Вызывает check(IsInAudioThread())
43 Если (ActiveHandles.Num() > 0)
45   Объявляет — const Audio::FSoundHandleID HandleID = ActiveSound.GetInstanceID();
46   Вызывает ActiveHandles.Remove(HandleID)
47   Если (ISoundHandleOwner* Owner = Owners.FindAndRemoveChecked(HandleID))
49     Вызывает Owner->OnSoundHandleRemoved()
```

<a id="sym-98718"></a>

## USoundHandleSubsystem::CreateSoundHandle

Plugins/AudioGameplay/Source/AudioGameplay/Private/SoundHandleSubsystem.cpp, строка 54 · function

```
Audio::FSoundHandleID USoundHandleSubsystem::CreateSoundHandle(USoundBase * Sound,ISoundHandleOwner * Owner)
```

AST · строки 54–67

```
56 Если (Sound && Owner)
58   Объявляет — FSoundHandle NewHandle;
59   Записывает в NewHandle.ActiveSound.bLocationDefined значение false
60   Объявляет — Audio::FSoundHandleID HandleID = NewHandle.ActiveSound.GetInstanceID();
61   Вызывает NewHandle.ActiveSound.SetSound(Sound)
62   Вызывает ActiveHandles.Emplace(HandleID, NewHandle)
63   Вызывает Owners.Emplace(HandleID, Owner)
64   Возвращает HandleID
66 Возвращает INDEX_NONE
```

<a id="sym-98719"></a>

## USoundHandleSubsystem::SetTransform

Plugins/AudioGameplay/Source/AudioGameplay/Private/SoundHandleSubsystem.cpp, строка 69 · function

```
void USoundHandleSubsystem::SetTransform(const Audio::FSoundHandleID ID,const FTransform & Transform)
```

AST · строки 69–77

```
72 Если (FSoundHandle* Handle = ActiveHandles.Find(ID))
74   Записывает в Handle->ActiveSound.bLocationDefined значение true
75   Записывает в Handle->ActiveSound.Transform значение Transform
```

<a id="sym-98720"></a>

## USoundHandleSubsystem::Play

Plugins/AudioGameplay/Source/AudioGameplay/Private/SoundHandleSubsystem.cpp, строка 79 · function

```
Audio::EResult USoundHandleSubsystem::Play(const Audio::FSoundHandleID ID)
```

AST · строки 79–115

```
81 Если (FSoundHandle* Handle = ActiveHandles.Find(ID))
83   Объявляет — FAudioDevice* AudioDevice = GetAudioDeviceHandle().GetAudioDevice();
84   Если (Handle->ActiveSound.bLocationDefined)
86     Объявляет — float MaxDistance = 0.0f;
87     Объявляет — float FocusFactor = 1.0f;
88     Объявляет — const FVector Location = Handle->ActiveSound.Transform.GetLocation();
90     Объявляет — const TObjectPtr<USoundBase> Sound = Handle->ActiveSound.GetSound();
91     Объявляет — const FSoundAttenuationSettings* AttenuationSettings = Sound->GetAttenuationSettingsToApply();
92     Вызывает AudioDevice->GetMaxDistanceAndFocusFactor(Sound, GetWorld(), Location, AttenuationSettings, MaxDistance, FocusFactor)
94     Записывает в Handle->ActiveSound.bHasAttenuationSettings значение (AttenuationSettings != nullptr)
95     Если (Handle->ActiveSound.bHasAttenuationSettings)
97       Записывает в Handle->ActiveSound.AttenuationSettings значение *AttenuationSettings
98       Записывает в Handle->ActiveSound.FocusData.PriorityScale значение AttenuationSettings->GetFocusPriorityScale(GetAudioDeviceHandle().GetAudioDevice()->GetGlobalFocusSettings(), FocusFactor)
101     Записывает в Handle->ActiveSound.MaxDistance значение MaxDistance
104   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
105     Объявляет — const FString* EventLogID = &Audio::Trace::EventLog::ID::PlayRequestSoundHandle;
106     Ветка препроцессора — #else
107       Объявляет — const FString* EventLogID = nullptr;
110   Вызывает AudioDevice->AddNewActiveSound(Handle->ActiveSound, nullptr, EventLogID)
111   Возвращает Audio::EResult::Success
114 Возвращает Audio::EResult::Failure
```

<a id="sym-98721"></a>

## USoundHandleSubsystem::Stop

Plugins/AudioGameplay/Source/AudioGameplay/Private/SoundHandleSubsystem.cpp, строка 117 · function

```
void USoundHandleSubsystem::Stop(const Audio::FSoundHandleID ID)
```

AST · строки 117–131

```
119 Если (FSoundHandle* Handle = ActiveHandles.Find(ID))
121   Объявляет — FAudioDevice* AudioDevice = GetAudioDeviceHandle().GetAudioDevice();
123   Ветка препроцессора — #if UE_AUDIO_PROFILERTRACE_ENABLED
124     Объявляет — const FString* EventLogID = &Audio::Trace::EventLog::ID::StopRequestedSoundHandle;
125     Ветка препроцессора — #else
126       Объявляет — const FString* EventLogID = nullptr;
129   Вызывает AudioDevice->StopActiveSound(&Handle->ActiveSound, EventLogID)
```

<a id="sym-98722"></a>

## UAudioAssetUserData::GetAllTags

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioAssetUserData.h, строка 26 · prototype

```
UE_API FGameplayTagContainer UAudioAssetUserData::GetAllTags(USoundBase * InSound)
```

[Разбор связанной реализации](symbols-0099.md#sym-98595)

Комментарий исходника

```
Gather all AudioAssetUserData tags for this sound and its sound class.
```

<a id="sym-98723"></a>

## UAudioAssetUserData::HasTag

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioAssetUserData.h, строка 30 · prototype

```
UE_API bool UAudioAssetUserData::HasTag(USoundBase * InSound,FGameplayTag InTag,bool bExactMatch=false)
```

[Разбор связанной реализации](symbols-0099.md#sym-98596)

Комментарий исходника

```
Whether the sound or its sound class have the supplied (possibly exact) tag .
```

<a id="sym-98724"></a>

## UAudioAssetUserData::GetFilteredTags

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioAssetUserData.h, строка 34 · prototype

```
UE_API FGameplayTagContainer UAudioAssetUserData::GetFilteredTags(USoundBase * InSound,FGameplayTag InTag)
```

[Разбор связанной реализации](symbols-0099.md#sym-98597)

Комментарий исходника

```
Gather all AudioAssetUserData tags for this sound and its sound class, that match the supplied tag.
```

<a id="sym-98725"></a>

## UAudioAssetUserData::Get

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioAssetUserData.h, строка 37 · prototype

```
UE_API UAudioAssetUserData * UAudioAssetUserData::Get(UObject * InObject)
```

[Разбор связанной реализации](symbols-0099.md#sym-98598)

Комментарий исходника

```
If the supplied object has a UAudioAssetUserData asset user data attached, gets it. Returns nullptr otherwise.
```

<a id="sym-98726"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 18 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FSoundGroupChanged)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FSoundGroupChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-98727"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 19 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FSoundCallback,const FName &,EventName)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FSoundCallback,const FName &,EventName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-98728"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 20 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FBoolParamCallback,const bool,ParamValue)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FBoolParamCallback,const bool,ParamValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-98729"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 21 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FStringParamCallback,const FString &,Value)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FStringParamCallback,const FString &,Value). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-98730"></a>

## UAudioComponentGroup::UAudioComponentGroup

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 33 · prototype

```
UE_API UAudioComponentGroup::UAudioComponentGroup(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0099.md#sym-98599)

<a id="sym-98731"></a>

## UAudioComponentGroup::~UAudioComponentGroup

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 35 · prototype

```
UAudioComponentGroup::~UAudioComponentGroup()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-98732"></a>

## UAudioComponentGroup::StaticGetOrCreateComponentGroup

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 38 · prototype

```
UE_API UAudioComponentGroup * UAudioComponentGroup::StaticGetOrCreateComponentGroup(AActor * Actor)
```

[Разбор связанной реализации](symbols-0099.md#sym-98600)

<a id="sym-98733"></a>

## UAudioComponentGroup::BeginPlay

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 40 · prototype

```
UE_API void UAudioComponentGroup::BeginPlay()
```

[Разбор связанной реализации](symbols-0099.md#sym-98601)

<a id="sym-98734"></a>

## UAudioComponentGroup::StopSound

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 44 · prototype

```
UE_API void UAudioComponentGroup::StopSound(USoundBase * Sound,const float FadeTime=0.f)
```

[Разбор связанной реализации](symbols-0099.md#sym-98602)

Комментарий исходника

```
Stop all instances of this Sound on any internal or external components
```

<a id="sym-98735"></a>

## UAudioComponentGroup::IsPlayingAny

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 47 · prototype

```
UE_API bool UAudioComponentGroup::IsPlayingAny() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98603)

<a id="sym-98736"></a>

## UAudioComponentGroup::IsVirtualized

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 50 · function

```
bool UAudioComponentGroup::IsVirtualized() const
```

AST · строки 50–50

```
50 Возвращает bIsVirtualized
```

<a id="sym-98737"></a>

## UAudioComponentGroup::BroadcastStopAll

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 53 · prototype

```
UE_API void UAudioComponentGroup::BroadcastStopAll()
```

[Разбор связанной реализации](symbols-0099.md#sym-98604)

<a id="sym-98738"></a>

## UAudioComponentGroup::BroadcastKill

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 56 · prototype

```
UE_API void UAudioComponentGroup::BroadcastKill()
```

[Разбор связанной реализации](symbols-0099.md#sym-98605)

<a id="sym-98739"></a>

## UAudioComponentGroup::BroadcastEvent

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 59 · prototype

```
UE_API void UAudioComponentGroup::BroadcastEvent(const FName EventName)
```

[Разбор связанной реализации](symbols-0099.md#sym-98606)

<a id="sym-98740"></a>

## UAudioComponentGroup::GetNextAvailableComponent

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 62 · prototype

```
UE_API UAudioComponent * UAudioComponentGroup::GetNextAvailableComponent()
```

[Разбор связанной реализации](symbols-0099.md#sym-98607)

Комментарий исходника

```
Component interaction
```

<a id="sym-98741"></a>

## UAudioComponentGroup::AddComponent

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 64 · prototype

```
UE_API UAudioComponent * UAudioComponentGroup::AddComponent()
```

[Разбор связанной реализации](symbols-0099.md#sym-98608)

<a id="sym-98742"></a>

## UAudioComponentGroup::ResetComponent

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 65 · prototype

```
UE_API UAudioComponent * UAudioComponentGroup::ResetComponent(UAudioComponent * Component) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98609)

<a id="sym-98743"></a>

## UAudioComponentGroup::RemoveComponent

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 66 · prototype

```
UE_API void UAudioComponentGroup::RemoveComponent(const UAudioComponent * InComponent)
```

[Разбор связанной реализации](symbols-0099.md#sym-98610)

<a id="sym-98744"></a>

## UAudioComponentGroup::AddExternalComponent

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 70 · prototype

```
UE_API void UAudioComponentGroup::AddExternalComponent(UAudioComponent * ComponentToAdd)
```

[Разбор связанной реализации](symbols-0099.md#sym-98611)

Комментарий исходника

```
Allow an externally created AudioComponent to share parameters with this SoundGroup
```

<a id="sym-98745"></a>

## UAudioComponentGroup::RemoveExternalComponent

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 73 · prototype

```
UE_API void UAudioComponentGroup::RemoveExternalComponent(UAudioComponent * ComponentToRemove)
```

[Разбор связанной реализации](symbols-0099.md#sym-98612)

<a id="sym-98746"></a>

## UAudioComponentGroup::EnableVirtualization

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 76 · prototype

```
UE_API void UAudioComponentGroup::EnableVirtualization()
```

[Разбор связанной реализации](symbols-0099.md#sym-98613)

<a id="sym-98747"></a>

## UAudioComponentGroup::DisableVirtualization

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 79 · prototype

```
UE_API void UAudioComponentGroup::DisableVirtualization()
```

[Разбор связанной реализации](symbols-0099.md#sym-98614)

<a id="sym-98748"></a>

## UAudioComponentGroup::SetVolumeMultiplier

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 82 · function

```
void UAudioComponentGroup::SetVolumeMultiplier(const float InVolume)
```

Выполняет присваивание GroupModifier.Volume из InVolume. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в GroupModifier.Volume значение InVolume
```

<a id="sym-98749"></a>

## UAudioComponentGroup::SetPitchMultiplier

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 85 · function

```
void UAudioComponentGroup::SetPitchMultiplier(const float InPitch)
```

Выполняет присваивание GroupModifier.Pitch из InPitch. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–85

```
85 Записывает в GroupModifier.Pitch значение InPitch
```

<a id="sym-98750"></a>

## UAudioComponentGroup::SetLowPassFilter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 88 · function

```
void UAudioComponentGroup::SetLowPassFilter(const float InFrequency)
```

Выполняет присваивание GroupModifier.LowPassFrequency из InFrequency. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–88

```
88 Записывает в GroupModifier.LowPassFrequency значение InFrequency
```

<a id="sym-98751"></a>

## UAudioComponentGroup::GetParams

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 90 · function

```
const TArray<FAudioParameter> & UAudioComponentGroup::GetParams()
```

Границы Ctags · строки 90–90

```
90 Возвращает PersistentParams
```

<a id="sym-98752"></a>

## UAudioComponentGroup::AddExtension

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 93 · prototype

```
UE_API void UAudioComponentGroup::AddExtension(TScriptInterface<IAudioComponentGroupExtension> NewExtension)
```

[Разбор связанной реализации](symbols-0099.md#sym-98615)

<a id="sym-98753"></a>

## UAudioComponentGroup::RemoveExtension

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 96 · prototype

```
UE_API void UAudioComponentGroup::RemoveExtension(TScriptInterface<IAudioComponentGroupExtension> NewExtension)
```

[Разбор связанной реализации](symbols-0099.md#sym-98616)

<a id="sym-98754"></a>

## UAudioComponentGroup::UpdateExtensions

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 98 · prototype

```
UE_API void UAudioComponentGroup::UpdateExtensions(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0099.md#sym-98617)

<a id="sym-98755"></a>

## UAudioComponentGroup::TickComponent

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 100 · prototype

```
UE_API void UAudioComponentGroup::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0099.md#sym-98619)

<a id="sym-98756"></a>

## UAudioComponentGroup::GetFloatParamValue

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 103 · prototype

```
UE_API float UAudioComponentGroup::GetFloatParamValue(const FName ParamName) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98620)

<a id="sym-98757"></a>

## UAudioComponentGroup::GetBoolParamValue

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 106 · prototype

```
UE_API bool UAudioComponentGroup::GetBoolParamValue(const FName ParamName) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98621)

<a id="sym-98758"></a>

## UAudioComponentGroup::GetStringParamValue

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 109 · prototype

```
UE_API FString UAudioComponentGroup::GetStringParamValue(const FName ParamName) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98622)

<a id="sym-98759"></a>

## UAudioComponentGroup::SubscribeToStringParam

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 112 · prototype

```
UE_API void UAudioComponentGroup::SubscribeToStringParam(const FName ParamName,FStringParamCallback Delegate)
```

[Разбор связанной реализации](symbols-0099.md#sym-98623)

<a id="sym-98760"></a>

## UAudioComponentGroup::SubscribeToEvent

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 115 · prototype

```
UE_API void UAudioComponentGroup::SubscribeToEvent(const FName EventName,FSoundCallback Delegate)
```

[Разбор связанной реализации](symbols-0099.md#sym-98624)

<a id="sym-98761"></a>

## UAudioComponentGroup::SubscribeToBool

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 118 · prototype

```
UE_API void UAudioComponentGroup::SubscribeToBool(const FName ParamName,FBoolParamCallback Delegate)
```

[Разбор связанной реализации](symbols-0099.md#sym-98625)

<a id="sym-98762"></a>

## UAudioComponentGroup::UnsubscribeObject

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 122 · prototype

```
UE_API void UAudioComponentGroup::UnsubscribeObject(const UObject * Object)
```

[Разбор связанной реализации](symbols-0099.md#sym-98626)

Комментарий исходника

```
remove any string, event, and bool subscriptions that are bound to this object
```

<a id="sym-98763"></a>

## UAudioComponentGroup::ResetParameters

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 125 · prototype

```
UE_API void UAudioComponentGroup::ResetParameters()
```

[Разбор связанной реализации](symbols-0099.md#sym-98627)

Комментарий исходника

```
~ Begin IAudioParameterControllerInterface interface
```

<a id="sym-98764"></a>

## UAudioComponentGroup::SetTriggerParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 127 · prototype

```
UE_API void UAudioComponentGroup::SetTriggerParameter(FName InName)
```

[Разбор связанной реализации](symbols-0099.md#sym-98628)

<a id="sym-98765"></a>

## UAudioComponentGroup::SetBoolParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 128 · prototype

```
UE_API void UAudioComponentGroup::SetBoolParameter(FName InName,bool InBool)
```

[Разбор связанной реализации](symbols-0099.md#sym-98630)

<a id="sym-98766"></a>

## UAudioComponentGroup::SetBoolArrayParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 129 · prototype

```
UE_API void UAudioComponentGroup::SetBoolArrayParameter(FName InName,const TArray<bool> & InValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98631)

<a id="sym-98767"></a>

## UAudioComponentGroup::SetIntParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 130 · prototype

```
UE_API void UAudioComponentGroup::SetIntParameter(FName InName,int32 InInt)
```

[Разбор связанной реализации](symbols-0099.md#sym-98632)

<a id="sym-98768"></a>

## UAudioComponentGroup::SetIntArrayParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 131 · prototype

```
UE_API void UAudioComponentGroup::SetIntArrayParameter(FName InName,const TArray<int32> & InValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98633)

<a id="sym-98769"></a>

## UAudioComponentGroup::SetFloatParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 132 · prototype

```
UE_API void UAudioComponentGroup::SetFloatParameter(FName InName,float InFloat)
```

[Разбор связанной реализации](symbols-0099.md#sym-98634)

<a id="sym-98770"></a>

## UAudioComponentGroup::SetFloatArrayParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 133 · prototype

```
UE_API void UAudioComponentGroup::SetFloatArrayParameter(FName InName,const TArray<float> & InValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98635)

<a id="sym-98771"></a>

## UAudioComponentGroup::SetStringParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 134 · prototype

```
UE_API void UAudioComponentGroup::SetStringParameter(FName InName,const FString & InValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98636)

<a id="sym-98772"></a>

## UAudioComponentGroup::SetStringArrayParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 135 · prototype

```
UE_API void UAudioComponentGroup::SetStringArrayParameter(FName InName,const TArray<FString> & InValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98637)

<a id="sym-98773"></a>

## UAudioComponentGroup::SetObjectParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 136 · prototype

```
UE_API void UAudioComponentGroup::SetObjectParameter(FName InName,UObject * InValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98638)

<a id="sym-98774"></a>

## UAudioComponentGroup::SetObjectArrayParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 137 · prototype

```
UE_API void UAudioComponentGroup::SetObjectArrayParameter(FName InName,const TArray<UObject * > & InValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98639)

<a id="sym-98775"></a>

## UAudioComponentGroup::SetParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 139 · prototype

```
UE_API void UAudioComponentGroup::SetParameter(FAudioParameter && InValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98641)

<a id="sym-98776"></a>

## UAudioComponentGroup::SetParameters

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 140 · prototype

```
UE_API void UAudioComponentGroup::SetParameters(TArray<FAudioParameter> && InValues)
```

[Разбор связанной реализации](symbols-0099.md#sym-98642)

<a id="sym-98777"></a>

## UAudioComponentGroup::SetParameters_Blueprint

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 141 · prototype

```
UE_API void UAudioComponentGroup::SetParameters_Blueprint(const TArray<FAudioParameter> & InParameters)
```

[Разбор связанной реализации](symbols-0099.md#sym-98640)

<a id="sym-98778"></a>

## UAudioComponentGroup::IterateComponents

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 156 · prototype

```
UE_API void UAudioComponentGroup::IterateComponents(const TFunction<void (UAudioComponent *)> OnIterate)
```

[Разбор связанной реализации](symbols-0099.md#sym-98646)

<a id="sym-98779"></a>

## UAudioComponentGroup::ApplyParams

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 160 · prototype

```
UE_API void UAudioComponentGroup::ApplyParams(UAudioComponent * Component) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98644)

<a id="sym-98780"></a>

## UAudioComponentGroup::ApplyModifiers

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 161 · prototype

```
UE_API void UAudioComponentGroup::ApplyModifiers(UAudioComponent * Component,const FAudioComponentModifier & Modifier) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98645)

<a id="sym-98781"></a>

## UAudioComponentGroup::UpdateComponentParameters

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 163 · prototype

```
UE_API void UAudioComponentGroup::UpdateComponentParameters()
```

[Разбор связанной реализации](symbols-0099.md#sym-98649)

<a id="sym-98782"></a>

## UAudioComponentGroup::GetComponentVolume

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 165 · prototype

```
UE_API float UAudioComponentGroup::GetComponentVolume() const
```

[Разбор связанной реализации](symbols-0099.md#sym-98651)

<a id="sym-98783"></a>

## UAudioComponentGroup::ExecuteStringParamSubscriptions

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 167 · prototype

```
UE_API void UAudioComponentGroup::ExecuteStringParamSubscriptions(const FAudioParameter & StringParam)
```

[Разбор связанной реализации](symbols-0099.md#sym-98652)

<a id="sym-98784"></a>

## UAudioComponentGroup::ExecuteBoolParamSubscriptions

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 168 · prototype

```
UE_API void UAudioComponentGroup::ExecuteBoolParamSubscriptions(const FAudioParameter & BoolParam)
```

[Разбор связанной реализации](symbols-0099.md#sym-98653)

<a id="sym-98785"></a>

## UAudioComponentGroup::ExecuteEventSubscriptions

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 169 · prototype

```
UE_API void UAudioComponentGroup::ExecuteEventSubscriptions(const FName EventName)
```

[Разбор связанной реализации](symbols-0099.md#sym-98654)

<a id="sym-98786"></a>

## UAudioComponentGroup::GetParamInternal

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroup.h, строка 171 · prototype

```
UE_API const FAudioParameter * UAudioComponentGroup::GetParamInternal(const FName ParamName) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98655)

<a id="sym-98787"></a>

## FAudioComponentGroupDebug::DebugPrint

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroupDebug.h, строка 17 · prototype

```
void FAudioComponentGroupDebug::DebugPrint(const UAudioComponentGroup * ComponentGroup)
```

[Разбор связанной реализации](symbols-0099.md#sym-98657)

Комментарий исходника

```
Print debug info above the component group's owner, depending on which console variables are enabled
```

<a id="sym-98788"></a>

## FAudioComponentGroupDebug::DebugPrintParams

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroupDebug.h, строка 20 · prototype

```
FString FAudioComponentGroupDebug::DebugPrintParams(const UAudioComponentGroup * ComponentGroup)
```

[Разбор связанной реализации](symbols-0099.md#sym-98658)

Комментарий исходника

```
print the names and values of parameters set on this component group
```

<a id="sym-98789"></a>

## FAudioComponentGroupDebug::GetDebugParamString

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroupDebug.h, строка 23 · prototype

```
FString FAudioComponentGroupDebug::GetDebugParamString(const FAudioParameter & Param)
```

[Разбор связанной реализации](symbols-0099.md#sym-98660)

Комментарий исходника

```
return a string with the name and value of an audio parameter, depending on which underlying type is held by the parameter
```

<a id="sym-98790"></a>

## FAudioComponentGroupDebug::GetDebugStringColor

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroupDebug.h, строка 26 · prototype

```
FColor FAudioComponentGroupDebug::GetDebugStringColor(const bool bVirtualized)
```

[Разбор связанной реализации](symbols-0099.md#sym-98659)

Комментарий исходника

```
green, or yellow if the component group is virtualized
```

<a id="sym-98791"></a>

## FAudioComponentGroupDebug::DebugPrintActiveSounds

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroupDebug.h, строка 29 · prototype

```
FString FAudioComponentGroupDebug::DebugPrintActiveSounds(const UAudioComponentGroup * ComponentGroup)
```

[Разбор связанной реализации](symbols-0099.md#sym-98661)

Комментарий исходника

```
print a list of all playing sounds on the component group
```

<a id="sym-98792"></a>

## FAudioComponentGroupDebug::PrintDebugString

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroupDebug.h, строка 32 · prototype

```
void FAudioComponentGroupDebug::PrintDebugString(const FString & InString,AActor * Owner,const FColor DrawColor)
```

[Разбор связанной реализации](symbols-0099.md#sym-98662)

Комментарий исходника

```
print the final debug string above the target actor
```

<a id="sym-98793"></a>

## FAudioComponentModifier::Combine

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroupExtension.h, строка 18 · function

```
void FAudioComponentModifier::Combine(const FAudioComponentModifier & Other)
```

AST · строки 18–23

```
20 Обновляет Volume операцией *= с Other.Volume
21 Обновляет Pitch операцией *= с Other.Pitch
22 Записывает в LowPassFrequency значение FMath::Min(LowPassFrequency, Other.LowPassFrequency)
```

<a id="sym-98794"></a>

## FAudioComponentModifier::IsNearlyEqual

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroupExtension.h, строка 25 · function

```
bool FAudioComponentModifier::IsNearlyEqual(const FAudioComponentModifier & Other) const
```

AST · строки 25–30

```
27 Возвращает FMath::IsNearlyEqual(Volume, Other.Volume) && FMath::IsNearlyEqual(Pitch, Other.Pitch) && FMath::IsNearlyEqual(LowPassFrequency, Other.LowPassFrequency)
```

<a id="sym-98795"></a>

## FAudioComponentModifier::Default

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroupExtension.h, строка 32 · function

```
FAudioComponentModifier & FAudioComponentModifier::Default()
```

Границы Ctags · строки 32–36

```
34 Объявляет — static FAudioComponentModifier DefaultModifier;
35 Возвращает DefaultModifier
```

<a id="sym-98796"></a>

## IAudioComponentGroupExtension::Update

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroupExtension.h, строка 51 · function

```
void IAudioComponentGroupExtension::Update(const float DeltaTime,UAudioComponentGroup * Group,FAudioComponentModifier & OutModifier)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-98797"></a>

## IAudioComponentGroupExtension::OnAddedToGroup

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroupExtension.h, строка 53 · function

```
void IAudioComponentGroupExtension::OnAddedToGroup(UAudioComponentGroup * NewGroup)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-98798"></a>

## IAudioComponentGroupExtension::OnComponentAdded

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioComponentGroupExtension.h, строка 55 · function

```
void IAudioComponentGroupExtension::OnComponentAdded(UAudioComponent * NewComponent)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-98799"></a>

## UAudioGameplayComponent::~UAudioGameplayComponent

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayComponent.h, строка 22 · prototype

```
UAudioGameplayComponent::~UAudioGameplayComponent()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-98800"></a>

## UAudioGameplayComponent::Activate

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayComponent.h, строка 25 · prototype

```
UE_API void UAudioGameplayComponent::Activate(bool bReset=false)
```

[Разбор связанной реализации](symbols-0099.md#sym-98664)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-98801"></a>

## UAudioGameplayComponent::Deactivate

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayComponent.h, строка 26 · prototype

```
UE_API void UAudioGameplayComponent::Deactivate()
```

[Разбор связанной реализации](symbols-0099.md#sym-98665)

<a id="sym-98802"></a>

## UAudioGameplayComponent::EndPlay

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayComponent.h, строка 27 · prototype

```
UE_API void UAudioGameplayComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0099.md#sym-98666)

<a id="sym-98803"></a>

## UAudioGameplayComponent::HasPayloadType

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayComponent.h, строка 30 · prototype

```
UE_API bool UAudioGameplayComponent::HasPayloadType(PayloadFlags InType) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98667)

<a id="sym-98804"></a>

## UAudioGameplayComponent::Enable

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayComponent.h, строка 34 · prototype

```
UE_API void UAudioGameplayComponent::Enable()
```

[Разбор связанной реализации](symbols-0099.md#sym-98668)

<a id="sym-98805"></a>

## UAudioGameplayComponent::Disable

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayComponent.h, строка 35 · prototype

```
UE_API void UAudioGameplayComponent::Disable()
```

[Разбор связанной реализации](symbols-0099.md#sym-98669)

<a id="sym-98806"></a>

## ENUM_CLASS_FLAGS

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayFlags.h, строка 23 · prototype

```
ENUM_CLASS_FLAGS(AudioGameplay::EComponentPayload)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-98807"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayLogs.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(AudioGameplayLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-98808"></a>

## FAudioGameplayModule::StartupModule

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayModule.h, строка 15 · prototype

```
void FAudioGameplayModule::StartupModule()
```

[Разбор связанной реализации](symbols-0099.md#sym-98671)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-98809"></a>

## FAudioGameplayModule::ShutdownModule

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayModule.h, строка 16 · prototype

```
void FAudioGameplayModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0099.md#sym-98672)

<a id="sym-98810"></a>

## UAudioRequirementPreset::~UAudioRequirementPreset

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayRequirements.h, строка 22 · prototype

```
UAudioRequirementPreset::~UAudioRequirementPreset()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-98811"></a>

## UAudioRequirementPreset::Matches

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayRequirements.h, строка 28 · prototype

```
UE_API bool UAudioRequirementPreset::Matches(const FGameplayTagContainer & Tags) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98674)

Комментарий исходника

```
Returns true if the query is not empty and matches the provided tags
```

<a id="sym-98812"></a>

## FAudioGameplayRequirements::GENERATED_USTRUCT_BODY

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayRequirements.h, строка 37 · prototype

```
FAudioGameplayRequirements::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-98813"></a>

## FAudioGameplayRequirements::Matches

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayRequirements.h, строка 48 · prototype

```
UE_API bool FAudioGameplayRequirements::Matches(const FGameplayTagContainer & Tags) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98675)

Комментарий исходника

```
Returns true if the preset and the custom query match the provided tags; ignores preset or custom query if they are empty.
```

<a id="sym-98814"></a>

## UE::Audio::FShuffleUtil::Initialize

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayShuffle.h, строка 18 · prototype

```
UE_API void UE::Audio::FShuffleUtil::Initialize(int32 ArraySize)
```

[Разбор связанной реализации](symbols-0099.md#sym-98676)

Комментарий исходника

```
Initializes the Shuffle Array
```

<a id="sym-98815"></a>

## UE::Audio::FShuffleUtil::GetNextIndex

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayShuffle.h, строка 21 · prototype

```
UE_API uint8 UE::Audio::FShuffleUtil::GetNextIndex()
```

[Разбор связанной реализации](symbols-0099.md#sym-98677)

Комментарий исходника

```
Returns next valid index, or INDEX_NONE if not initialized. Shuffles array if needed
```

<a id="sym-98816"></a>

## UE::Audio::FShuffleUtil::Shuffle

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayShuffle.h, строка 29 · prototype

```
UE_API void UE::Audio::FShuffleUtil::Shuffle()
```

[Разбор связанной реализации](symbols-0099.md#sym-98678)

Комментарий исходника

```
Shuffles the internal array
```

<a id="sym-98817"></a>

## UAudioGameplayTagCacheSubsystem::UAudioGameplayTagCacheSubsystem

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayTagCacheSubsystem.h, строка 25 · prototype

```
UAudioGameplayTagCacheSubsystem::UAudioGameplayTagCacheSubsystem()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-98818"></a>

## UAudioGameplayTagCacheSubsystem::~UAudioGameplayTagCacheSubsystem

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayTagCacheSubsystem.h, строка 26 · prototype

```
UAudioGameplayTagCacheSubsystem::~UAudioGameplayTagCacheSubsystem()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-98819"></a>

## UAudioGameplayTagCacheSubsystem::ShouldCreateSubsystem

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayTagCacheSubsystem.h, строка 29 · prototype

```
UE_API bool UAudioGameplayTagCacheSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98679)

Комментарий исходника

```
~ Begin USubsystem interface
```

<a id="sym-98820"></a>

## UAudioGameplayTagCacheSubsystem::Deinitialize

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayTagCacheSubsystem.h, строка 30 · prototype

```
UE_API void UAudioGameplayTagCacheSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0099.md#sym-98680)

<a id="sym-98821"></a>

## UAudioGameplayTagCacheSubsystem::Get

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayTagCacheSubsystem.h, строка 33 · prototype

```
UE_API UAudioGameplayTagCacheSubsystem * UAudioGameplayTagCacheSubsystem::Get(const UWorld * WorldContext)
```

[Разбор связанной реализации](symbols-0099.md#sym-98681)

<a id="sym-98822"></a>

## UAudioGameplayTagCacheSubsystem::GetTagCache

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioGameplayTagCacheSubsystem.h, строка 35 · function

```
FGameplayTagMap & UAudioGameplayTagCacheSubsystem::GetTagCache()
```

Границы Ctags · строки 35–38

```
37 Возвращает GameplayTagCache
```

<a id="sym-98823"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAudioParameterComponent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-98824"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnParameterChanged,const FAudioParameter &,Parameter)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnParameterChanged,const FAudioParameter &,Parameter). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-98825"></a>

## UAudioParameterComponent::GetParameters

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 35 · function

```
const TArray<FAudioParameter> & UAudioParameterComponent::GetParameters() const
```

Границы Ctags · строки 35–35

```
35 Возвращает Parameters
```

<a id="sym-98826"></a>

## UAudioParameterComponent::GetActorSoundParams_Implementation

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 38 · prototype

```
UE_API void UAudioParameterComponent::GetActorSoundParams_Implementation(TArray<FAudioParameter> & Params) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98684)

Комментарий исходника

```
Begin IActorSoundParameterInterface
```

<a id="sym-98827"></a>

## UAudioParameterComponent::ResetParameters

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 42 · prototype

```
UE_API void UAudioParameterComponent::ResetParameters()
```

[Разбор связанной реализации](symbols-0099.md#sym-98685)

Комментарий исходника

```
Begin IAudioParameterControllerInterface
```

<a id="sym-98828"></a>

## UAudioParameterComponent::SetTriggerParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 43 · prototype

```
UE_API void UAudioParameterComponent::SetTriggerParameter(FName InName)
```

[Разбор связанной реализации](symbols-0099.md#sym-98686)

<a id="sym-98829"></a>

## UAudioParameterComponent::SetBoolParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 44 · prototype

```
UE_API void UAudioParameterComponent::SetBoolParameter(FName InName,bool InValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98687)

<a id="sym-98830"></a>

## UAudioParameterComponent::SetBoolArrayParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 45 · prototype

```
UE_API void UAudioParameterComponent::SetBoolArrayParameter(FName InName,const TArray<bool> & InValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98688)

<a id="sym-98831"></a>

## UAudioParameterComponent::SetIntParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 46 · prototype

```
UE_API void UAudioParameterComponent::SetIntParameter(FName InName,int32 InInt)
```

[Разбор связанной реализации](symbols-0099.md#sym-98689)

<a id="sym-98832"></a>

## UAudioParameterComponent::SetIntArrayParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 47 · prototype

```
UE_API void UAudioParameterComponent::SetIntArrayParameter(FName InName,const TArray<int32> & InValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98690)

<a id="sym-98833"></a>

## UAudioParameterComponent::SetFloatParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 48 · prototype

```
UE_API void UAudioParameterComponent::SetFloatParameter(FName InName,float InValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98691)

<a id="sym-98834"></a>

## UAudioParameterComponent::SetFloatArrayParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 49 · prototype

```
UE_API void UAudioParameterComponent::SetFloatArrayParameter(FName InName,const TArray<float> & InValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98692)

<a id="sym-98835"></a>

## UAudioParameterComponent::SetStringParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 50 · prototype

```
UE_API void UAudioParameterComponent::SetStringParameter(FName InName,const FString & InValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98693)

<a id="sym-98836"></a>

## UAudioParameterComponent::SetStringArrayParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 51 · prototype

```
UE_API void UAudioParameterComponent::SetStringArrayParameter(FName InName,const TArray<FString> & InValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98694)

<a id="sym-98837"></a>

## UAudioParameterComponent::SetObjectParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 52 · prototype

```
UE_API void UAudioParameterComponent::SetObjectParameter(FName InName,UObject * InValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98695)

<a id="sym-98838"></a>

## UAudioParameterComponent::SetObjectArrayParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 53 · prototype

```
UE_API void UAudioParameterComponent::SetObjectArrayParameter(FName InName,const TArray<UObject * > & InValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98696)

<a id="sym-98839"></a>

## UAudioParameterComponent::SetParameters_Blueprint

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 54 · prototype

```
UE_API void UAudioParameterComponent::SetParameters_Blueprint(const TArray<FAudioParameter> & InParameters)
```

[Разбор связанной реализации](symbols-0099.md#sym-98697)

<a id="sym-98840"></a>

## UAudioParameterComponent::SetParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 55 · prototype

```
UE_API void UAudioParameterComponent::SetParameter(FAudioParameter && InValue)
```

[Разбор связанной реализации](symbols-0099.md#sym-98698)

<a id="sym-98841"></a>

## UAudioParameterComponent::SetParameters

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 56 · prototype

```
UE_API void UAudioParameterComponent::SetParameters(TArray<FAudioParameter> && InValues)
```

[Разбор связанной реализации](symbols-0099.md#sym-98699)

<a id="sym-98842"></a>

## UAudioParameterComponent::SetParameterInternal

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 66 · prototype

```
UE_API void UAudioParameterComponent::SetParameterInternal(FAudioParameter && InParam)
```

[Разбор связанной реализации](symbols-0099.md#sym-98700)

<a id="sym-98843"></a>

## UAudioParameterComponent::GetAllAudioComponents

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 67 · prototype

```
UE_API void UAudioParameterComponent::GetAllAudioComponents(TArray<UAudioComponent * > & Components) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98702)

<a id="sym-98844"></a>

## UAudioParameterComponent::LogParameter

Plugins/AudioGameplay/Source/AudioGameplay/Public/AudioParameterComponent.h, строка 68 · prototype

```
UE_API void UAudioParameterComponent::LogParameter(FAudioParameter & InParam)
```

[Разбор связанной реализации](symbols-0099.md#sym-98704)

<a id="sym-98845"></a>

## FFilteredGameplayTagContainer::AddTagFiltered

Plugins/AudioGameplay/Source/AudioGameplay/Public/FilteredGameplayTagContainer.h, строка 39 · prototype

```
UE_API bool FFilteredGameplayTagContainer::AddTagFiltered(const FilteredGPTContainer::FGPTagQueryPair & InPair)
```

[Разбор связанной реализации](symbols-0099.md#sym-98705)

Комментарий исходника

```
Adds a tag to the container if the query matches. 
If the tag is added, proceeds to evaluate the conditions on the contained tags to check 
if they should remain or not.

@param InPair			The tag and query to try and add to this container

@return True if tag was added
```

<a id="sym-98846"></a>

## FFilteredGameplayTagContainer::AddTagFiltered

Plugins/AudioGameplay/Source/AudioGameplay/Public/FilteredGameplayTagContainer.h, строка 51 · prototype

```
UE_API bool FFilteredGameplayTagContainer::AddTagFiltered(const FGameplayTag & InTag,const FGameplayTagQuery & InQuery=FGameplayTagQuery ())
```

[Разбор связанной реализации](symbols-0099.md#sym-98706)

Комментарий исходника

```
Adds a tag to the container if the query matches.
If the tag is added, proceeds to evaluate the conditions on the contained tags to check
if they should be kept or not.

@param InTag			The tag to try add to this container
@param InQuery		The query to determine if this tag should be added to the container

@return True if tag was added
```

<a id="sym-98847"></a>

## FFilteredGameplayTagContainer::RemoveTagFiltered

Plugins/AudioGameplay/Source/AudioGameplay/Public/FilteredGameplayTagContainer.h, строка 59 · prototype

```
UE_API bool FFilteredGameplayTagContainer::RemoveTagFiltered(const FGameplayTag & InTag)
```

[Разбор связанной реализации](symbols-0099.md#sym-98707)

Комментарий исходника

```
Removes a tag from the container, then proceeds to evaluate the conditions on the contained tags to check
if they should be kept or not.

@return True if tag was removed
```

<a id="sym-98848"></a>

## FFilteredGameplayTagContainer::Find

Plugins/AudioGameplay/Source/AudioGameplay/Public/FilteredGameplayTagContainer.h, строка 61 · function

```
int32 FFilteredGameplayTagContainer::Find(const FilteredGPTContainer::FGPTagQueryPair & EventToFind) const
```

Возвращает результат GPTagQueryPairContainer.Find с аргументами EventToFind. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает GPTagQueryPairContainer.Find(EventToFind)
```

<a id="sym-98849"></a>

## FFilteredGameplayTagContainer::Num

Plugins/AudioGameplay/Source/AudioGameplay/Public/FilteredGameplayTagContainer.h, строка 66 · function

```
int32 FFilteredGameplayTagContainer::Num() const
```

Возвращает результат GPTagQueryPairContainer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает GPTagQueryPairContainer.Num()
```

<a id="sym-98850"></a>

## FFilteredGameplayTagContainer::IsEmpty

Plugins/AudioGameplay/Source/AudioGameplay/Public/FilteredGameplayTagContainer.h, строка 71 · function

```
bool FFilteredGameplayTagContainer::IsEmpty() const
```

AST · строки 71–74

```
73 Возвращает GPTagQueryPairContainer.Num() == 0
```

<a id="sym-98851"></a>

## FFilteredGameplayTagContainer::AddTagToContainers

Plugins/AudioGameplay/Source/AudioGameplay/Public/FilteredGameplayTagContainer.h, строка 81 · prototype

```
UE_API bool FFilteredGameplayTagContainer::AddTagToContainers(const FilteredGPTContainer::FGPTagQueryPair & InPair)
```

[Разбор связанной реализации](symbols-0099.md#sym-98708)

<a id="sym-98852"></a>

## FFilteredGameplayTagContainer::RemoveTagFromContainers

Plugins/AudioGameplay/Source/AudioGameplay/Public/FilteredGameplayTagContainer.h, строка 82 · prototype

```
UE_API bool FFilteredGameplayTagContainer::RemoveTagFromContainers(const FGameplayTag & Tag)
```

[Разбор связанной реализации](symbols-0099.md#sym-98709)

<a id="sym-98853"></a>

## FFilteredGameplayTagContainer::FilterTags

Plugins/AudioGameplay/Source/AudioGameplay/Public/FilteredGameplayTagContainer.h, строка 83 · prototype

```
UE_API void FFilteredGameplayTagContainer::FilterTags()
```

[Разбор связанной реализации](symbols-0099.md#sym-98710)

<a id="sym-98854"></a>

## FFilteredGameplayTagContainer::CheckContainersConsistency

Plugins/AudioGameplay/Source/AudioGameplay/Public/FilteredGameplayTagContainer.h, строка 84 · prototype

```
UE_API void FFilteredGameplayTagContainer::CheckContainersConsistency()
```

[Разбор связанной реализации](symbols-0099.md#sym-98711)

<a id="sym-98855"></a>

## IAudioGameplayCondition::ConditionMet

Plugins/AudioGameplay/Source/AudioGameplay/Public/Interfaces/IAudioGameplayCondition.h, строка 38 · prototype

```
bool IAudioGameplayCondition::ConditionMet() const
```

Явное объявление · строки 38–38

```
38 Событие IAudioGameplayCondition::ConditionMet допускает переопределение в Blueprint. Нативная точка реализации — ConditionMet_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0099.md#sym-98856)

<a id="sym-98856"></a>

## IAudioGameplayCondition::ConditionMet_Implementation

Plugins/AudioGameplay/Source/AudioGameplay/Public/Interfaces/IAudioGameplayCondition.h, строка 39 · function

```
bool IAudioGameplayCondition::ConditionMet_Implementation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-98857"></a>

## IAudioGameplayCondition::ConditionMet_Position

Plugins/AudioGameplay/Source/AudioGameplay/Public/Interfaces/IAudioGameplayCondition.h, строка 51 · prototype

```
bool IAudioGameplayCondition::ConditionMet_Position(const FVector & Position) const
```

Явное объявление · строки 51–51

```
51 Событие IAudioGameplayCondition::ConditionMet_Position допускает переопределение в Blueprint. Нативная точка реализации — ConditionMet_Position_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0099.md#sym-98858)

<a id="sym-98858"></a>

## IAudioGameplayCondition::ConditionMet_Position_Implementation

Plugins/AudioGameplay/Source/AudioGameplay/Public/Interfaces/IAudioGameplayCondition.h, строка 52 · function

```
bool IAudioGameplayCondition::ConditionMet_Position_Implementation(const FVector & Position) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-98859"></a>

## IAudioGameplayVolumeInteraction::OnListenerEnter

Plugins/AudioGameplay/Source/AudioGameplay/Public/Interfaces/IAudioGameplayVolumeInteraction.h, строка 36 · prototype

```
void IAudioGameplayVolumeInteraction::OnListenerEnter()
```

Явное объявление · строки 36–36

```
36 Событие IAudioGameplayVolumeInteraction::OnListenerEnter допускает переопределение в Blueprint. Нативная точка реализации — OnListenerEnter_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0099.md#sym-98860)

<a id="sym-98860"></a>

## IAudioGameplayVolumeInteraction::OnListenerEnter_Implementation

Plugins/AudioGameplay/Source/AudioGameplay/Public/Interfaces/IAudioGameplayVolumeInteraction.h, строка 37 · function

```
void IAudioGameplayVolumeInteraction::OnListenerEnter_Implementation()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-98861"></a>

## IAudioGameplayVolumeInteraction::OnListenerExit

Plugins/AudioGameplay/Source/AudioGameplay/Public/Interfaces/IAudioGameplayVolumeInteraction.h, строка 43 · prototype

```
void IAudioGameplayVolumeInteraction::OnListenerExit()
```

Явное объявление · строки 43–43

```
43 Событие IAudioGameplayVolumeInteraction::OnListenerExit допускает переопределение в Blueprint. Нативная точка реализации — OnListenerExit_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0099.md#sym-98862)

<a id="sym-98862"></a>

## IAudioGameplayVolumeInteraction::OnListenerExit_Implementation

Plugins/AudioGameplay/Source/AudioGameplay/Public/Interfaces/IAudioGameplayVolumeInteraction.h, строка 44 · function

```
void IAudioGameplayVolumeInteraction::OnListenerExit_Implementation()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-98863"></a>

## UE::AudioGameplay::TMapAnyKey::FindOrAdd

Plugins/AudioGameplay/Source/AudioGameplay/Public/MapAnyKey.h, строка 27 · function

```
ValueType & UE::AudioGameplay::TMapAnyKey::FindOrAdd(AnyKeyType Key,bool & bHadKey)
```

Границы Ctags · строки 27–41

```
30 Объявляет — uint32 KeyHash = TSet<AnyKeyType>::KeyFuncsType::GetKeyHash(Key);
33 Если (ValueType* Ptr = Super::Find(KeyHash))
35   Записывает в bHadKey значение true
36   Возвращает *Ptr
39 Записывает в bHadKey значение false
40 Возвращает Super::Add(KeyHash)
```

<a id="sym-98864"></a>

## USoundHandleSubsystem::~USoundHandleSubsystem

Plugins/AudioGameplay/Source/AudioGameplay/Public/SoundHandleSubsystem.h, строка 25 · prototype

```
USoundHandleSubsystem::~USoundHandleSubsystem()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-98865"></a>

## USoundHandleSubsystem::ShouldCreateSubsystem

Plugins/AudioGameplay/Source/AudioGameplay/Public/SoundHandleSubsystem.h, строка 28 · prototype

```
bool USoundHandleSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0099.md#sym-98712)

Комментарий исходника

```
~ Begin USubsystem interface
```

<a id="sym-98866"></a>

## USoundHandleSubsystem::Initialize

Plugins/AudioGameplay/Source/AudioGameplay/Public/SoundHandleSubsystem.h, строка 29 · prototype

```
void USoundHandleSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0099.md#sym-98713)

<a id="sym-98867"></a>

## USoundHandleSubsystem::Deinitialize

Plugins/AudioGameplay/Source/AudioGameplay/Public/SoundHandleSubsystem.h, строка 30 · prototype

```
void USoundHandleSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0099.md#sym-98714)

<a id="sym-98868"></a>

## USoundHandleSubsystem::NotifyActiveSoundDeleting

Plugins/AudioGameplay/Source/AudioGameplay/Public/SoundHandleSubsystem.h, строка 34 · prototype

```
void USoundHandleSubsystem::NotifyActiveSoundDeleting(const FActiveSound & ActiveSound)
```

[Разбор связанной реализации](symbols-0099.md#sym-98715)

Комментарий исходника

```
~ Begin IActiveSoundUpdateInterface
```

<a id="sym-98869"></a>

## USoundHandleSubsystem::NotifyVirtualizedSoundDeleting

Plugins/AudioGameplay/Source/AudioGameplay/Public/SoundHandleSubsystem.h, строка 35 · prototype

```
void USoundHandleSubsystem::NotifyVirtualizedSoundDeleting(const FActiveSound & ActiveSound)
```

[Разбор связанной реализации](symbols-0099.md#sym-98716)

<a id="sym-98870"></a>

## USoundHandleSubsystem::CreateSoundHandle

Plugins/AudioGameplay/Source/AudioGameplay/Public/SoundHandleSubsystem.h, строка 39 · prototype

```
Audio::FSoundHandleID USoundHandleSubsystem::CreateSoundHandle(USoundBase * Sound,ISoundHandleOwner * Owner)
```

[Разбор связанной реализации](symbols-0099.md#sym-98718)

Комментарий исходника

```
~ Begin ISoundHandleSystem
```

<a id="sym-98871"></a>

## USoundHandleSubsystem::SetTransform

Plugins/AudioGameplay/Source/AudioGameplay/Public/SoundHandleSubsystem.h, строка 40 · prototype

```
void USoundHandleSubsystem::SetTransform(Audio::FSoundHandleID ID,const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0099.md#sym-98719)

<a id="sym-98872"></a>

## USoundHandleSubsystem::Play

Plugins/AudioGameplay/Source/AudioGameplay/Public/SoundHandleSubsystem.h, строка 41 · prototype

```
Audio::EResult USoundHandleSubsystem::Play(Audio::FSoundHandleID ID)
```

[Разбор связанной реализации](symbols-0099.md#sym-98720)

<a id="sym-98873"></a>

## USoundHandleSubsystem::Stop

Plugins/AudioGameplay/Source/AudioGameplay/Public/SoundHandleSubsystem.h, строка 42 · prototype

```
void USoundHandleSubsystem::Stop(Audio::FSoundHandleID ID)
```

[Разбор связанной реализации](symbols-0099.md#sym-98721)

<a id="sym-98874"></a>

## USoundHandleSubsystem::NotifySoundDeleting

Plugins/AudioGameplay/Source/AudioGameplay/Public/SoundHandleSubsystem.h, строка 54 · prototype

```
void USoundHandleSubsystem::NotifySoundDeleting(const FActiveSound & ActiveSound)
```

[Разбор связанной реализации](symbols-0099.md#sym-98717)

<a id="sym-98875"></a>

## FAudioGameplayTestsModule::StartupModule

Plugins/AudioGameplay/Source/AudioGameplayTests/Private/AudioGameplayTestsModule.cpp, строка 6 · function

```
void FAudioGameplayTestsModule::StartupModule()
```

AST · строки 6–8

```
7 Пустое тело функции.
```

<a id="sym-98876"></a>

## FAudioGameplayTestsModule::ShutdownModule

Plugins/AudioGameplay/Source/AudioGameplayTests/Private/AudioGameplayTestsModule.cpp, строка 10 · function

```
void FAudioGameplayTestsModule::ShutdownModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-98877"></a>

## FAudioGameplayTagTests_TestAddTagFiltered::RunTest

Plugins/AudioGameplay/Source/AudioGameplayTests/Private/FilteredGameplayTagContainerTests.cpp, строка 18 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAudioGameplayTagTests_TestAddTagFiltered,"AudioGameplay.FilteredGameplayTags.TestAddTagFiltered",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FAudioGameplayTagTests_TestAddTagFiltered::RunTest(const FString & Parameters)
```

AST · строки 18–34

```
20 Объявляет — FGameplayTag FilteredTag1 = FGameplayTag::RequestGameplayTag(AudioGameplayTagsTestParams::TestTagName1);
21 Объявляет — FGameplayTag FilteredTag2 = FGameplayTag::RequestGameplayTag(AudioGameplayTagsTestParams::TestTagName3);
23 Объявляет — FFilteredGameplayTagContainer TestContainer;
25 Объявляет — bool AddTagFilteredReturn = true;
27 Обновляет AddTagFilteredReturn операцией &= с TestContainer.AddTagFiltered(FilteredTag1)
28 Объявляет — bool bExpectedNumToBeOne = TestContainer.Num() == 1;
30 Обновляет AddTagFilteredReturn операцией &= с TestContainer.AddTagFiltered(FilteredTag2)
31 Объявляет — bool bExpectedNumToBeTwo = TestContainer.Num() == 2;
33 Возвращает AddTagFilteredReturn && bExpectedNumToBeOne && bExpectedNumToBeTwo
```

<a id="sym-98878"></a>

## FAudioGameplayTagTests_TestRemoveTagFiltered::RunTest

Plugins/AudioGameplay/Source/AudioGameplayTests/Private/FilteredGameplayTagContainerTests.cpp, строка 37 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAudioGameplayTagTests_TestRemoveTagFiltered,"AudioGameplay.FilteredGameplayTags.TestRemoveTagFiltered",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FAudioGameplayTagTests_TestRemoveTagFiltered::RunTest(const FString & Parameters)
```

AST · строки 37–53

```
39 Объявляет — FGameplayTag FilteredTag1 = FGameplayTag::RequestGameplayTag(AudioGameplayTagsTestParams::TestTagName1);
40 Объявляет — FGameplayTag FilteredTag2 = FGameplayTag::RequestGameplayTag(AudioGameplayTagsTestParams::TestTagName3);
42 Объявляет — FFilteredGameplayTagContainer TestContainer;
44 Вызывает TestContainer.AddTagFiltered(FilteredTag1)
45 Вызывает TestContainer.AddTagFiltered(FilteredTag2)
47 Объявляет — bool bExpectedNumToBeTwo = TestContainer.Num() == 2;
49 Объявляет — bool bRemoveTagFilteredReturn = TestContainer.RemoveTagFiltered(FilteredTag1);
50 Объявляет — bool bExpectedNumToBeOne = TestContainer.Num() == 1;
52 Возвращает bRemoveTagFilteredReturn && bExpectedNumToBeOne && bExpectedNumToBeTwo
```

<a id="sym-98879"></a>

## FAudioGameplayTagTests_TestAddWithSameName::RunTest

Plugins/AudioGameplay/Source/AudioGameplayTests/Private/FilteredGameplayTagContainerTests.cpp, строка 56 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAudioGameplayTagTests_TestAddWithSameName,"AudioGameplay.FilteredGameplayTags.TestAddWithSameName",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FAudioGameplayTagTests_TestAddWithSameName::RunTest(const FString & Parameters)
```

AST · строки 56–67

```
58 Объявляет — FGameplayTag FilteredTag1 = FGameplayTag::RequestGameplayTag(AudioGameplayTagsTestParams::TestTagName1);
60 Объявляет — FFilteredGameplayTagContainer TestContainer;
62 Объявляет — const bool bFirstAddPass = TestContainer.AddTagFiltered(FilteredTag1);
63 Объявляет — const bool bSecondAddFails = !TestContainer.AddTagFiltered(FilteredTag1);
64 Объявляет — bool bExpectedNumToBeOne = TestContainer.Num() == 1;
66 Возвращает bFirstAddPass && bSecondAddFails && bExpectedNumToBeOne
```

<a id="sym-98880"></a>

## FAudioGameplayTagTests_TestRemoveWithNoMatch::RunTest

Plugins/AudioGameplay/Source/AudioGameplayTests/Private/FilteredGameplayTagContainerTests.cpp, строка 70 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAudioGameplayTagTests_TestRemoveWithNoMatch,"AudioGameplay.FilteredGameplayTags.TestRemoveWithNoMatch",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FAudioGameplayTagTests_TestRemoveWithNoMatch::RunTest(const FString & Parameters)
```

AST · строки 70–81

```
72 Объявляет — FGameplayTag FilteredTag1 = FGameplayTag::RequestGameplayTag(AudioGameplayTagsTestParams::TestTagName1);
74 Объявляет — FFilteredGameplayTagContainer TestContainer;
76 Объявляет — const bool bRemoveFails = !TestContainer.RemoveTagFiltered(FilteredTag1);
77 Объявляет — const bool bEmptyContainer = TestContainer.IsEmpty();
80 Возвращает bRemoveFails && bEmptyContainer
```

<a id="sym-98881"></a>

## FAudioGameplayTagTests_TestAddTagFilteredWithInvalidCondition::RunTest

Plugins/AudioGameplay/Source/AudioGameplayTests/Private/FilteredGameplayTagContainerTests.cpp, строка 84 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAudioGameplayTagTests_TestAddTagFilteredWithInvalidCondition,"AudioGameplay.FilteredGameplayTags.TestAddTagFilteredWithInvalidCondition",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FAudioGameplayTagTests_TestAddTagFilteredWithInvalidCondition::RunTest(const FString & Parameters)
```

AST · строки 84–97

```
86 Объявляет — FGameplayTag FilteredTag1 = FGameplayTag::RequestGameplayTag(AudioGameplayTagsTestParams::TestTagName1);
88 Объявляет — FGameplayTagQuery NotFilteredTag1Query = FGameplayTagQuery::BuildQuery(FGameplayTagQueryExpression().NoTagsMatch().AddTag(FilteredTag1));
90 Объявляет — FilteredGPTContainer::FGPTagQueryPair FilteredTag2(FGameplayTag::RequestGameplayTag(AudioGameplayTagsTestParams::TestTagName2), NotFilteredTag1Query);
92 Объявляет — FFilteredGameplayTagContainer TestContainer;
93 Вызывает TestContainer.AddTagFiltered(FilteredTag1)
94 Объявляет — bool bAddTagFilteredReturn = TestContainer.AddTagFiltered(FilteredTag2);
96 Возвращает !bAddTagFilteredReturn
```

<a id="sym-98882"></a>

## FAudioGameplayTagTests_TestEventRemovedWhenConditionBecomesFalseFromAdding::RunTest

Plugins/AudioGameplay/Source/AudioGameplayTests/Private/FilteredGameplayTagContainerTests.cpp, строка 101 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAudioGameplayTagTests_TestEventRemovedWhenConditionBecomesFalseFromAdding,"AudioGameplay.FilteredGameplayTags.TestEventRemovedWhenConditionBecomesFalseFromAdding",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FAudioGameplayTagTests_TestEventRemovedWhenConditionBecomesFalseFromAdding::RunTest(const FString & Parameters)
```

AST · строки 101–116

```
103 Объявляет — FGameplayTag FilteredTag1 = FGameplayTag::RequestGameplayTag(AudioGameplayTagsTestParams::TestTagName1);
105 Объявляет — FGameplayTagQuery NotFilteredTag1Query = FGameplayTagQuery::BuildQuery(FGameplayTagQueryExpression().NoTagsMatch().AddTag(FilteredTag1));
107 Объявляет — FilteredGPTContainer::FGPTagQueryPair FilteredTag2(FGameplayTag::RequestGameplayTag(AudioGameplayTagsTestParams::TestTagName2), NotFilteredTag1Query);
109 Объявляет — FFilteredGameplayTagContainer TestContainer;
110 Вызывает TestContainer.AddTagFiltered(FilteredTag2)
111 Объявляет — bool bFilteredTag2InitiallyAdded = TestContainer.Find(FilteredTag2) != INDEX_NONE;
112 Вызывает TestContainer.AddTagFiltered(FilteredTag1)
113 Объявляет — bool bFilteredTag2NoLongerPresent = TestContainer.Find(FilteredTag2) == INDEX_NONE;
115 Возвращает bFilteredTag2InitiallyAdded && bFilteredTag2NoLongerPresent
```

<a id="sym-98883"></a>

## FAudioGameplayTagTests_TestEventRemovedWhenConditionBecomesFalseFromRemoving::RunTest

Plugins/AudioGameplay/Source/AudioGameplayTests/Private/FilteredGameplayTagContainerTests.cpp, строка 119 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FAudioGameplayTagTests_TestEventRemovedWhenConditionBecomesFalseFromRemoving,"AudioGameplay.FilteredGameplayTags.TestEventRemovedWhenConditionBecomesFalseFromRemoving",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FAudioGameplayTagTests_TestEventRemovedWhenConditionBecomesFalseFromRemoving::RunTest(const FString & Parameters)
```

AST · строки 119–138

```
121 Объявляет — FGameplayTag FilteredTag1 = FGameplayTag::RequestGameplayTag(AudioGameplayTagsTestParams::TestTagName1);
123 Объявляет — FGameplayTagQuery FilteredTag1PresentQuery = FGameplayTagQuery::BuildQuery(FGameplayTagQueryExpression().AnyTagsMatch().AddTag(FilteredTag1));
125 Объявляет — FilteredGPTContainer::FGPTagQueryPair FilteredTag2(FGameplayTag::RequestGameplayTag(AudioGameplayTagsTestParams::TestTagName2), FilteredTag1PresentQuery);
127 Объявляет — FFilteredGameplayTagContainer TestContainer;
128 Вызывает TestContainer.AddTagFiltered(FilteredTag1)
129 Вызывает TestContainer.AddTagFiltered(FilteredTag2)
130 Объявляет — bool bFilteredTag2InitiallyAdded = TestContainer.Find(FilteredTag2) != INDEX_NONE;
131 Объявляет — bool bExpectedNumToBeTwo = TestContainer.Num() == 2;
133 Вызывает TestContainer.RemoveTagFiltered(FilteredTag1)
134 Объявляет — bool bFilteredTag2NoLongerPresent = TestContainer.Find(FilteredTag2) == INDEX_NONE;
135 Объявляет — bool bExpectedNumToBeZero = TestContainer.Num() == 0;
137 Возвращает bFilteredTag2InitiallyAdded && bFilteredTag2NoLongerPresent && bExpectedNumToBeTwo && bExpectedNumToBeZero
```

<a id="sym-98884"></a>

## FAudioGameplayTestsModule::StartupModule

Plugins/AudioGameplay/Source/AudioGameplayTests/Public/AudioGameplayTestsModule.h, строка 15 · prototype

```
void FAudioGameplayTestsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0099.md#sym-98875)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-98885"></a>

## FAudioGameplayTestsModule::ShutdownModule

Plugins/AudioGameplay/Source/AudioGameplayTests/Public/AudioGameplayTestsModule.h, строка 16 · prototype

```
void FAudioGameplayTestsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0099.md#sym-98876)

<a id="sym-98886"></a>

## FProxyMutator_Attenuation::FProxyMutator_Attenuation

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AttenuationVolumeComponent.cpp, строка 10 · function

```
FProxyMutator_Attenuation::FProxyMutator_Attenuation()
```

Выполняет присваивание MutatorName из MutatorAttenuationName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в MutatorName значение MutatorAttenuationName
```

<a id="sym-98887"></a>

## FProxyMutator_Attenuation::Apply

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AttenuationVolumeComponent.cpp, строка 15 · function

```
void FProxyMutator_Attenuation::Apply(FInteriorSettings & InteriorSettings) const
```

AST · строки 15–23

```
17 Вызывает FProxyVolumeMutator::Apply(InteriorSettings)
19 Записывает в InteriorSettings.ExteriorVolume значение ExteriorVolume
20 Записывает в InteriorSettings.ExteriorTime значение ExteriorTime
21 Записывает в InteriorSettings.InteriorVolume значение InteriorVolume
22 Записывает в InteriorSettings.InteriorTime значение InteriorTime
```

<a id="sym-98888"></a>

## FProxyMutator_Attenuation::Apply

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AttenuationVolumeComponent.cpp, строка 25 · function

```
void FProxyMutator_Attenuation::Apply(FAudioProxyActiveSoundParams & Params) const
```

AST · строки 25–28

```
27 Обновляет Params.bAffectedByAttenuation операцией |= с Params.bListenerInVolume
```

<a id="sym-98889"></a>

## UAttenuationVolumeComponent::UAttenuationVolumeComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AttenuationVolumeComponent.cpp, строка 30 · function

```
UAttenuationVolumeComponent::UAttenuationVolumeComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–35

```
31 Инициализирует — : Super(ObjectInitializer)
33 Записывает в PayloadType значение AudioGameplay::EComponentPayload::AGCP_ActiveSound | AudioGameplay::EComponentPayload::AGCP_Listener
34 Записывает в bAutoActivate значение true
```

<a id="sym-98890"></a>

## UAttenuationVolumeComponent::SetExteriorVolume

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AttenuationVolumeComponent.cpp, строка 37 · function

```
void UAttenuationVolumeComponent::SetExteriorVolume(float Volume,float InterpolateTime)
```

AST · строки 37–44

```
39 Записывает в ExteriorVolume значение Volume
40 Записывает в ExteriorTime значение InterpolateTime
43 Вызывает NotifyDataChanged()
```

<a id="sym-98891"></a>

## UAttenuationVolumeComponent::SetInteriorVolume

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AttenuationVolumeComponent.cpp, строка 46 · function

```
void UAttenuationVolumeComponent::SetInteriorVolume(float Volume,float InterpolateTime)
```

AST · строки 46–53

```
48 Записывает в InteriorVolume значение Volume
49 Записывает в InteriorTime значение InterpolateTime
52 Вызывает NotifyDataChanged()
```

<a id="sym-98892"></a>

## UAttenuationVolumeComponent::FactoryMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AttenuationVolumeComponent.cpp, строка 55 · function

```
TSharedPtr<FProxyVolumeMutator> UAttenuationVolumeComponent::FactoryMutator() const
```

AST · строки 55–58

```
57 Возвращает MakeShared<FProxyMutator_Attenuation>()
```

<a id="sym-98893"></a>

## UAttenuationVolumeComponent::CopyAudioDataToMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AttenuationVolumeComponent.cpp, строка 60 · function

```
void UAttenuationVolumeComponent::CopyAudioDataToMutator(TSharedPtr<FProxyVolumeMutator> & Mutator) const
```

AST · строки 60–67

```
62 Объявляет — TSharedPtr<FProxyMutator_Attenuation> AttenuationMutator = StaticCastSharedPtr<FProxyMutator_Attenuation>(Mutator);
63 Записывает в AttenuationMutator->ExteriorVolume значение ExteriorVolume
64 Записывает в AttenuationMutator->ExteriorTime значение ExteriorTime
65 Записывает в AttenuationMutator->InteriorVolume значение InteriorVolume
66 Записывает в AttenuationMutator->InteriorTime значение InteriorTime
```

<a id="sym-98894"></a>

## AAudioGameplayVolume::AAudioGameplayVolume

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolume.cpp, строка 12 · function

```
AAudioGameplayVolume::AAudioGameplayVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–28

```
13 Инициализирует — : Super(ObjectInitializer)
15 Если (UBrushComponent* BrushComp = GetBrushComponent())
17   Вызывает BrushComp->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
18   Вызывает BrushComp->SetGenerateOverlapEvents(false)
19   Записывает в BrushComp->bAlwaysCreatePhysicsState значение true
22 Записывает в AGVComponent значение CreateDefaultSubobject<UAudioGameplayVolumeComponent>(TEXT("AGVComponent"))
24 Ветка препроцессора — #if WITH_EDITOR
25   Записывает в bColored значение true
26   Записывает в BrushColor значение FColor(255, 255, 0, 255)
```

<a id="sym-98895"></a>

## AAudioGameplayVolume::SetEnabled

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolume.cpp, строка 30 · function

```
void AAudioGameplayVolume::SetEnabled(bool bEnable)
```

AST · строки 30–44

```
32 Если (bEnable != bEnabled)
34   Записывает в bEnabled значение bEnable
35   Если (CanSupportProxy())
37     Вызывает AddProxy()
39   Иначе
41     Вызывает RemoveProxy()
```

<a id="sym-98896"></a>

## AAudioGameplayVolume::OnListenerEnter_Implementation

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolume.cpp, строка 46 · function

```
void AAudioGameplayVolume::OnListenerEnter_Implementation()
```

Передаёт управление OnListenerEnterEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает OnListenerEnterEvent.Broadcast()
```

<a id="sym-98897"></a>

## AAudioGameplayVolume::OnListenerExit_Implementation

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolume.cpp, строка 51 · function

```
void AAudioGameplayVolume::OnListenerExit_Implementation()
```

Передаёт управление OnListenerExitEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает OnListenerExitEvent.Broadcast()
```

<a id="sym-98898"></a>

## AAudioGameplayVolume::PostEditChangeProperty

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolume.cpp, строка 57 · function

```
void AAudioGameplayVolume::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 57–72

```
59 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
61 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(AAudioGameplayVolume, bEnabled))
63   Если (CanSupportProxy())
65     Вызывает AddProxy()
67   Иначе
69     Вызывает RemoveProxy()
```

<a id="sym-98899"></a>

## AAudioGameplayVolume::GetLifetimeReplicatedProps

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolume.cpp, строка 75 · function

```
void AAudioGameplayVolume::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 75–79

```
77 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
78 Вызывает DOREPLIFETIME(AAudioGameplayVolume, bEnabled)
```

<a id="sym-98900"></a>

## AAudioGameplayVolume::PostInitializeComponents

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolume.cpp, строка 81 · function

```
void AAudioGameplayVolume::PostInitializeComponents()
```

AST · строки 81–89

```
83 Вызывает Super::PostInitializeComponents()
85 Если (CanSupportProxy())
87   Вызывает AddProxy()
```

<a id="sym-98901"></a>

## AAudioGameplayVolume::PostRegisterAllComponents

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolume.cpp, строка 91 · function

```
void AAudioGameplayVolume::PostRegisterAllComponents()
```

AST · строки 91–110

```
93 Вызывает Super::PostRegisterAllComponents()
95 Если (USceneComponent* SC = GetRootComponent())
97   Вызывает SC->TransformUpdated.AddUObject(this, &AAudioGameplayVolume::TransformUpdated)
100 Если (AGVComponent)
102   Объявляет — UAGVPrimitiveComponentProxy* PrimitiveComponentProxy = Cast<UAGVPrimitiveComponentProxy>(AGVComponent->GetProxy());
103   Если (!PrimitiveComponentProxy)
105     Вызывает AGVComponent->SetProxy(NewObject<UAGVPrimitiveComponentProxy>(AGVComponent))
108   Записывает в AGVComponent->bAutoActivate значение false
```

<a id="sym-98902"></a>

## AAudioGameplayVolume::PostUnregisterAllComponents

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolume.cpp, строка 112 · function

```
void AAudioGameplayVolume::PostUnregisterAllComponents()
```

AST · строки 112–123

```
114 Вызывает RemoveProxy()
117 Если (USceneComponent* SC = GetRootComponent())
119   Вызывает SC->TransformUpdated.RemoveAll(this)
122 Вызывает Super::PostUnregisterAllComponents()
```

<a id="sym-98903"></a>

## AAudioGameplayVolume::OnComponentDataChanged

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolume.cpp, строка 125 · function

```
void AAudioGameplayVolume::OnComponentDataChanged()
```

AST · строки 125–131

```
127 Если (CanSupportProxy())
129   Вызывает UpdateProxy()
```

<a id="sym-98904"></a>

## AAudioGameplayVolume::CanSupportProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolume.cpp, строка 133 · function

```
bool AAudioGameplayVolume::CanSupportProxy() const
```

AST · строки 133–141

```
135 Если (!bEnabled || !AGVComponent || !AGVComponent->GetProxy())
137   Возвращает false
140 Возвращает true
```

<a id="sym-98905"></a>

## AAudioGameplayVolume::OnRep_bEnabled

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolume.cpp, строка 143 · function

```
void AAudioGameplayVolume::OnRep_bEnabled()
```

AST · строки 143–153

```
145 Если (CanSupportProxy())
147   Вызывает AddProxy()
149 Иначе
151   Вызывает RemoveProxy()
```

<a id="sym-98906"></a>

## AAudioGameplayVolume::TransformUpdated

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolume.cpp, строка 155 · function

```
void AAudioGameplayVolume::TransformUpdated(USceneComponent * InRootComponent,EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

Передаёт управление UpdateProxy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает UpdateProxy()
```

<a id="sym-98907"></a>

## AAudioGameplayVolume::AddProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolume.cpp, строка 160 · function

```
void AAudioGameplayVolume::AddProxy() const
```

AST · строки 160–168

```
162 Если (AGVComponent)
164   Вызывает AGVComponent->OnProxyEnter.AddUniqueDynamic(const_cast<AAudioGameplayVolume*>(this), &AAudioGameplayVolume::OnListenerEnter)
165   Вызывает AGVComponent->OnProxyExit.AddUniqueDynamic(const_cast<AAudioGameplayVolume*>(this), &AAudioGameplayVolume::OnListenerExit)
166   Вызывает AGVComponent->Activate()
```

<a id="sym-98908"></a>

## AAudioGameplayVolume::RemoveProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolume.cpp, строка 170 · function

```
void AAudioGameplayVolume::RemoveProxy() const
```

AST · строки 170–178

```
172 Если (AGVComponent)
174   Вызывает AGVComponent->Deactivate()
175   Вызывает AGVComponent->OnProxyEnter.RemoveAll(this)
176   Вызывает AGVComponent->OnProxyExit.RemoveAll(this)
```

<a id="sym-98909"></a>

## AAudioGameplayVolume::UpdateProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolume.cpp, строка 180 · function

```
void AAudioGameplayVolume::UpdateProxy() const
```

AST · строки 180–186

```
182 Если (AGVComponent)
184   Вызывает AGVComponent->OnComponentDataChanged()
```

<a id="sym-98910"></a>

## UAudioGameplayVolumeComponent::UAudioGameplayVolumeComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeComponent.cpp, строка 21 · function

```
UAudioGameplayVolumeComponent::UAudioGameplayVolumeComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–25

```
22 Инициализирует — : Super(ObjectInitializer)
24 Записывает в bAutoActivate значение true
```

<a id="sym-98911"></a>

## UAudioGameplayVolumeComponent::SetProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeComponent.cpp, строка 27 · function

```
void UAudioGameplayVolumeComponent::SetProxy(UAudioGameplayVolumeProxy * NewProxy)
```

AST · строки 27–36

```
29 Вызывает RemoveProxy()
30 Записывает в Proxy значение NewProxy
32 Если (IsActive())
34   Вызывает AddProxy()
```

<a id="sym-98912"></a>

## UAudioGameplayVolumeComponent::OnComponentDataChanged

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeComponent.cpp, строка 38 · function

```
void UAudioGameplayVolumeComponent::OnComponentDataChanged()
```

AST · строки 38–44

```
40 Если (IsActive())
42   Вызывает UpdateProxy()
```

<a id="sym-98913"></a>

## UAudioGameplayVolumeComponent::EnterProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeComponent.cpp, строка 46 · function

```
void UAudioGameplayVolumeComponent::EnterProxy() const
```

AST · строки 46–58

```
48 Объявляет — TInlineComponentArray<UActorComponent*> ActorComponents(GetOwner());
49 Перебор — for (UActorComponent* ActorComponent : ActorComponents)
51   Если (ActorComponent && ActorComponent->Implements<UAudioGameplayVolumeInteraction>())
53     Вызывает IAudioGameplayVolumeInteraction::Execute_OnListenerEnter(ActorComponent)
57 Вызывает OnProxyEnter.Broadcast()
```

<a id="sym-98914"></a>

## UAudioGameplayVolumeComponent::ExitProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeComponent.cpp, строка 60 · function

```
void UAudioGameplayVolumeComponent::ExitProxy() const
```

AST · строки 60–72

```
62 Объявляет — TInlineComponentArray<UActorComponent*> ActorComponents(GetOwner());
63 Перебор — for (UActorComponent* ActorComponent : ActorComponents)
65   Если (ActorComponent && ActorComponent->Implements<UAudioGameplayVolumeInteraction>())
67     Вызывает IAudioGameplayVolumeInteraction::Execute_OnListenerExit(ActorComponent)
71 Вызывает OnProxyExit.Broadcast()
```

<a id="sym-98915"></a>

## UAudioGameplayVolumeComponent::PostEditChangeProperty

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeComponent.cpp, строка 75 · function

```
void UAudioGameplayVolumeComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 75–88

```
77 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
79 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UAudioGameplayVolumeComponent, Proxy))
81   Вызывает RemoveProxy()
83   Если (IsActive())
85     Вызывает AddProxy()
```

<a id="sym-98916"></a>

## UAudioGameplayVolumeComponent::OnRegister

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeComponent.cpp, строка 91 · function

```
void UAudioGameplayVolumeComponent::OnRegister()
```

AST · строки 91–102

```
93 Вызывает Super::OnRegister()
95 Если (AudioGameplayVolumeComponentVariables::bDuplicateProxy)
97   Если (Proxy != nullptr && Proxy->IsTemplate())
99     Записывает в Proxy значение DuplicateObject<UAudioGameplayVolumeProxy>(Proxy, this)
```

<a id="sym-98917"></a>

## UAudioGameplayVolumeComponent::OnUnregister

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeComponent.cpp, строка 104 · function

```
void UAudioGameplayVolumeComponent::OnUnregister()
```

AST · строки 104–108

```
106 Вызывает Super::OnUnregister()
107 Вызывает RemoveProxy()
```

<a id="sym-98918"></a>

## UAudioGameplayVolumeComponent::Enable

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeComponent.cpp, строка 110 · function

```
void UAudioGameplayVolumeComponent::Enable()
```

AST · строки 110–117

```
112 Если (Proxy != nullptr)
114   Вызывает Super::Enable()
115   Вызывает AddProxy()
```

<a id="sym-98919"></a>

## UAudioGameplayVolumeComponent::Disable

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeComponent.cpp, строка 119 · function

```
void UAudioGameplayVolumeComponent::Disable()
```

AST · строки 119–123

```
121 Вызывает RemoveProxy()
122 Вызывает Super::Disable()
```

<a id="sym-98920"></a>

## UAudioGameplayVolumeComponent::AddProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeComponent.cpp, строка 125 · function

```
void UAudioGameplayVolumeComponent::AddProxy() const
```

AST · строки 125–131

```
127 Если (UAudioGameplayVolumeSubsystem* VolumeSubsystem = GetSubsystem())
129   Вызывает VolumeSubsystem->AddVolumeComponent(this)
```

<a id="sym-98921"></a>

## UAudioGameplayVolumeComponent::RemoveProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeComponent.cpp, строка 133 · function

```
void UAudioGameplayVolumeComponent::RemoveProxy() const
```

AST · строки 133–139

```
135 Если (UAudioGameplayVolumeSubsystem* VolumeSubsystem = GetSubsystem())
137   Вызывает VolumeSubsystem->RemoveVolumeComponent(this)
```

<a id="sym-98922"></a>

## UAudioGameplayVolumeComponent::UpdateProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeComponent.cpp, строка 141 · function

```
void UAudioGameplayVolumeComponent::UpdateProxy() const
```

AST · строки 141–147

```
143 Если (UAudioGameplayVolumeSubsystem* VolumeSubsystem = GetSubsystem())
145   Вызывает VolumeSubsystem->UpdateVolumeComponent(this)
```

<a id="sym-98923"></a>

## UAudioGameplayVolumeComponent::GetSubsystem

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeComponent.cpp, строка 149 · function

```
UAudioGameplayVolumeSubsystem * UAudioGameplayVolumeComponent::GetSubsystem() const
```

AST · строки 149–157

```
151 Если (UWorld* World = GetWorld())
153   Возвращает FAudioDevice::GetSubsystem<UAudioGameplayVolumeSubsystem>(World->GetAudioDevice())
156 Возвращает nullptr
```

<a id="sym-98924"></a>

## UAudioGameplayVolumeComponentBase::UAudioGameplayVolumeComponentBase

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeComponent.cpp, строка 159 · function

```
UAudioGameplayVolumeComponentBase::UAudioGameplayVolumeComponentBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 159–163

```
160 Инициализирует — : Super(ObjectInitializer)
162 Записывает в bAutoActivate значение true
```

<a id="sym-98925"></a>

## FInterpolatedInteriorSettings::Apply

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeListener.cpp, строка 20 · function

```
void FInterpolatedInteriorSettings::Apply(const FInteriorSettings & NewSettings)
```

AST · строки 20–43

```
22 Если (InteriorSettings != NewSettings)
24   Записывает в InteriorStartTime значение FApp::GetCurrentTime()
25   Если (NewSettings.bIsWorldSettings)
28     Записывает в InteriorEndTime значение InteriorStartTime + InteriorSettings.InteriorTime
29     Записывает в ExteriorEndTime значение InteriorStartTime + InteriorSettings.ExteriorTime
30     Записывает в InteriorLPFEndTime значение InteriorStartTime + InteriorSettings.InteriorLPFTime
31     Записывает в ExteriorLPFEndTime значение InteriorStartTime + InteriorSettings.ExteriorLPFTime
33   Иначе
35     Записывает в InteriorEndTime значение InteriorStartTime + NewSettings.InteriorTime
36     Записывает в ExteriorEndTime значение InteriorStartTime + NewSettings.ExteriorTime
37     Записывает в InteriorLPFEndTime значение InteriorStartTime + NewSettings.InteriorLPFTime
38     Записывает в ExteriorLPFEndTime значение InteriorStartTime + NewSettings.ExteriorLPFTime
41   Записывает в InteriorSettings значение NewSettings
```

<a id="sym-98926"></a>

## FInterpolatedInteriorSettings::Interpolate

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeListener.cpp, строка 45 · function

```
float FInterpolatedInteriorSettings::Interpolate(double CurrentTime,double EndTime) const
```

AST · строки 45–59

```
47 Если (CurrentTime < InteriorStartTime)
49   Возвращает 0.0f
52 Если (CurrentTime >= EndTime)
54   Возвращает 1.0f
57 Объявляет — float InterpValue = (float)((CurrentTime - InteriorStartTime) / (EndTime - InteriorStartTime));
58 Возвращает FMath::Clamp(InterpValue, 0.0f, 1.0f)
```

<a id="sym-98927"></a>

## FInterpolatedInteriorSettings::UpdateInteriorValues

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeListener.cpp, строка 61 · function

```
void FInterpolatedInteriorSettings::UpdateInteriorValues()
```

AST · строки 61–69

```
64 Объявляет — double CurrentTime = FApp::GetCurrentTime();
65 Записывает в InteriorVolumeInterp значение Interpolate(CurrentTime, InteriorEndTime)
66 Записывает в ExteriorVolumeInterp значение Interpolate(CurrentTime, ExteriorEndTime)
67 Записывает в InteriorLPFInterp значение Interpolate(CurrentTime, InteriorLPFEndTime)
68 Записывает в ExteriorLPFInterp значение Interpolate(CurrentTime, ExteriorLPFEndTime)
```

<a id="sym-98928"></a>

## FAudioGameplayVolumeListener::Update

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeListener.cpp, строка 71 · function

```
void FAudioGameplayVolumeListener::Update(const FAudioProxyMutatorSearchResult & Result,const FVector & InPosition,uint32 InDeviceId)
```

AST · строки 71–137

```
73 Вызывает check(IsInAudioThread())
75 Записывает в Position значение InPosition
77 Записывает в PreviousProxies значение MoveTemp(CurrentProxies)
78 Записывает в CurrentProxies значение Result.VolumeSet
80 Объявляет — TSet<uint32> EnteredProxies = CurrentProxies.Difference(PreviousProxies);
81 Объявляет — TSet<uint32> ExitedProxies = PreviousProxies.Difference(CurrentProxies);
85 Объявляет — bool bMutatorsOutOfDate = (OwningDeviceId != InDeviceId) || EnteredProxies.Num() || ExitedProxies.Num();
87 Если (bMutatorsOutOfDate)
89   Записывает в OwningDeviceId значение InDeviceId
92   Перебор — for (const TSharedPtr<FProxyVolumeMutator>& Mutator : ActiveMutators)
94     Вызывает Mutator->Remove(*this)
99   Записывает в ActiveMutators значение Result.MatchingMutators
100   Если (AudioGameplayVolumeListenerCVars::bFilterListenerMutatorsByPriority)
102     Объявляет — FName MutatorGroup;
103     Объявляет — int32 CurrentPriority = INDEX_NONE;
104     Перебор — for (const TSharedPtr<FProxyVolumeMutator>& Mutator : ActiveMutators)
107       Если (!Mutator->MutatorName.IsEqual(MutatorGroup))
109         Записывает в MutatorGroup значение Mutator->MutatorName
110         Записывает в CurrentPriority значение Mutator->Priority
114       Если (Mutator->Priority < CurrentPriority)
116         Переходит к следующей итерации — continue;
119       Вызывает Mutator->Apply(*this)
122   Иначе
125     Перебор — for (const TSharedPtr<FProxyVolumeMutator>& Mutator : ActiveMutators)
127       Вызывает Mutator->Apply(*this)
132   Вызывает InteriorSettings.Apply(Result.InteriorSettings)
136 Вызывает InteriorSettings.UpdateInteriorValues()
```

<a id="sym-98929"></a>

## DEFINE_LOG_CATEGORY

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(AudioGameplayVolumeLog)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-98930"></a>

## FAudioGameplayVolumeModule::StartupModule

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeModule.cpp, строка 11 · function

```
void FAudioGameplayVolumeModule::StartupModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-98931"></a>

## FAudioGameplayVolumeModule::ShutdownModule

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeModule.cpp, строка 15 · function

```
void FAudioGameplayVolumeModule::ShutdownModule()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-98932"></a>

## FAudioProxyActiveSoundParams::FAudioProxyActiveSoundParams

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeMutator.cpp, строка 10 · function

```
FAudioProxyActiveSoundParams::FAudioProxyActiveSoundParams(const FAudioGameplayActiveSoundInfo & SoundInfo,const FAudioGameplayVolumeListener & InListener)
```

AST · строки 10–17

```
11 Инициализирует — : SourceInteriorVolume(SoundInfo.SourceInteriorVolume) , SourceInteriorLPF(SoundInfo.SourceInteriorLPF) , bUsingWorldSettings(SoundInfo.InteriorSettings.IsWorldSettings()) , Listener(InListener) , Sound(SoundInfo)
16 Пустое тело функции.
```

<a id="sym-98933"></a>

## FAudioProxyActiveSoundParams::UpdateInteriorValues

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeMutator.cpp, строка 19 · function

```
void FAudioProxyActiveSoundParams::UpdateInteriorValues()
```

AST · строки 19–84

```
21 Объявляет — const FInterpolatedInteriorSettings& ListenerInterior = Listener.GetInteriorSettings();
28 Объявляет — float ExtVolumeInterp = ListenerInterior.GetExteriorVolumeInterp();
29 Объявляет — float IntVolumeInterp = ListenerInterior.GetInteriorVolumeInterp();
30 Объявляет — float ExtLowPassInterp = ListenerInterior.GetExteriorLPFInterp();
31 Объявляет — float IntLowPassInterp = ListenerInterior.GetInteriorLPFInterp();
33 Если (Sound.InteriorSettings.GetInteriorStartTime() > ListenerInterior.GetInteriorStartTime())
35   Записывает в ExtVolumeInterp значение Sound.InteriorSettings.GetExteriorVolumeInterp()
36   Записывает в IntVolumeInterp значение Sound.InteriorSettings.GetInteriorVolumeInterp()
37   Записывает в ExtLowPassInterp значение Sound.InteriorSettings.GetExteriorLPFInterp()
38   Записывает в IntLowPassInterp значение Sound.InteriorSettings.GetInteriorLPFInterp()
42 Если (bAffectedByAttenuation || !bAllowSpatialization)
45   Записывает в SourceInteriorVolume значение FMath::Lerp(SourceInteriorVolume, 1.0f, IntVolumeInterp)
47 Иначе
49   Если (bUsingWorldSettings)
52     Записывает в SourceInteriorVolume значение FMath::Lerp(SourceInteriorVolume, ListenerInterior.GetExteriorVolume(), ExtVolumeInterp)
54   Иначе
57     Объявляет — float SoundInteriorValue = FMath::Lerp(SourceInteriorVolume, Sound.InteriorSettings.GetInteriorVolume(), IntVolumeInterp);
58     Объявляет — float ListenerInteriorValue = FMath::Lerp(SourceInteriorVolume, ListenerInterior.GetExteriorVolume(), ExtVolumeInterp);
59     Записывает в SourceInteriorVolume значение SoundInteriorValue * ListenerInteriorValue
64 Если (bAffectedByFilter || !bAllowSpatialization)
67   Записывает в SourceInteriorLPF значение FMath::Lerp(SourceInteriorLPF, MAX_FILTER_FREQUENCY, IntLowPassInterp)
69 Иначе
71   Если (bUsingWorldSettings)
74     Записывает в SourceInteriorLPF значение FMath::Lerp(SourceInteriorLPF, ListenerInterior.GetExteriorLPF(), ExtLowPassInterp)
76   Иначе
79     Объявляет — float SoundLPFValue = FMath::Lerp(SourceInteriorLPF, Sound.InteriorSettings.GetInteriorLPF(), IntLowPassInterp);
80     Объявляет — float ListenerLPFValue = FMath::Lerp(SourceInteriorLPF, ListenerInterior.GetExteriorLPF(), ExtLowPassInterp);
81     Записывает в SourceInteriorLPF значение FMath::Min(SoundLPFValue, ListenerLPFValue)
```

<a id="sym-98934"></a>

## FProxyVolumeMutator::FProxyVolumeMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeMutator.cpp, строка 89 · function

```
FProxyVolumeMutator::FProxyVolumeMutator()
```

Выполняет присваивание MutatorName из MutatorBaseName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–92

```
91 Записывает в MutatorName значение MutatorBaseName
```

<a id="sym-98935"></a>

## FProxyVolumeMutator::Apply

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeMutator.cpp, строка 94 · function

```
void FProxyVolumeMutator::Apply(FInteriorSettings & InteriorSettings) const
```

Выполняет присваивание InteriorSettings.bIsWorldSettings из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в InteriorSettings.bIsWorldSettings значение false
```

<a id="sym-98936"></a>

## FProxyVolumeMutator::HasPayloadType

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeMutator.cpp, строка 99 · function

```
bool FProxyVolumeMutator::HasPayloadType(PayloadFlags InType) const
```

AST · строки 99–102

```
101 Возвращает (PayloadType & InType) != PayloadFlags::AGCP_None
```

<a id="sym-98937"></a>

## UAudioGameplayVolumeMutator::UAudioGameplayVolumeMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeMutator.cpp, строка 104 · function

```
UAudioGameplayVolumeMutator::UAudioGameplayVolumeMutator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 104–107

```
105 Инициализирует — : Super(ObjectInitializer)
106 Пустое тело функции.
```

<a id="sym-98938"></a>

## UAudioGameplayVolumeMutator::SetPriority

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeMutator.cpp, строка 109 · function

```
void UAudioGameplayVolumeMutator::SetPriority(int32 InPriority)
```

AST · строки 109–116

```
111 Если (Priority != InPriority)
113   Записывает в Priority значение InPriority
114   Вызывает NotifyDataChanged()
```

<a id="sym-98939"></a>

## UAudioGameplayVolumeMutator::CreateMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeMutator.cpp, строка 118 · function

```
TSharedPtr<FProxyVolumeMutator> UAudioGameplayVolumeMutator::CreateMutator() const
```

AST · строки 118–127

```
120 Объявляет — TSharedPtr<FProxyVolumeMutator> ProxyMutator = FactoryMutator();
121 Если (ProxyMutator.IsValid())
123   Вызывает CopyAudioDataToMutatorBase(ProxyMutator)
126 Возвращает ProxyMutator
```

<a id="sym-98940"></a>

## UAudioGameplayVolumeMutator::PostEditChangeProperty

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeMutator.cpp, строка 130 · function

```
void UAudioGameplayVolumeMutator::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 130–138

```
132 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
134 Если (PropertyChangedEvent.Property)
136   Вызывает NotifyDataChanged()
```

<a id="sym-98941"></a>

## UAudioGameplayVolumeMutator::Enable

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeMutator.cpp, строка 141 · function

```
void UAudioGameplayVolumeMutator::Enable()
```

AST · строки 141–145

```
143 Вызывает Super::Enable()
144 Вызывает NotifyDataChanged()
```

<a id="sym-98942"></a>

## UAudioGameplayVolumeMutator::FactoryMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeMutator.cpp, строка 147 · function

```
TSharedPtr<FProxyVolumeMutator> UAudioGameplayVolumeMutator::FactoryMutator() const
```

AST · строки 147–150

```
149 Возвращает TSharedPtr<FProxyVolumeMutator>()
```

<a id="sym-98943"></a>

## UAudioGameplayVolumeMutator::NotifyDataChanged

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeMutator.cpp, строка 152 · function

```
void UAudioGameplayVolumeMutator::NotifyDataChanged() const
```

AST · строки 152–165

```
154 Если (IsActive())
156   Объявляет — TInlineComponentArray<UAudioGameplayVolumeComponent*> VolumeComponents(GetOwner());
157   Перебор — for (UAudioGameplayVolumeComponent* VolumeComponent : VolumeComponents)
159     Если (VolumeComponent != nullptr)
161       Вызывает VolumeComponent->OnComponentDataChanged()
```

<a id="sym-98944"></a>

## UAudioGameplayVolumeMutator::CopyAudioDataToMutatorBase

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeMutator.cpp, строка 167 · function

```
void UAudioGameplayVolumeMutator::CopyAudioDataToMutatorBase(TSharedPtr<FProxyVolumeMutator> & Mutator) const
```

AST · строки 167–174

```
169 Вызывает check(Mutator.IsValid())
170 Записывает в Mutator->PayloadType значение PayloadType
171 Записывает в Mutator->Priority значение Priority
173 Вызывает CopyAudioDataToMutator(Mutator)
```

<a id="sym-98945"></a>

## AudioGameplayVolumeUtils::NeedsPhysicsQuery

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeProxy.cpp, строка 37 · function

```
bool AudioGameplayVolumeUtils::NeedsPhysicsQuery(UPrimitiveComponent * PrimitiveComponent,const FVector & Position)
```

AST · строки 37–54

```
39 Вызывает check(PrimitiveComponent)
41 Если (!PrimitiveComponent->IsPhysicsStateCreated() || !PrimitiveComponent->HasValidPhysicsState())
43   Возвращает false
47 Если (AudioGameplayVolumeConsoleVariables::bProxyDistanceCulling == 0)
49   Возвращает true
53 Возвращает PrimitiveComponent->Bounds.GetBox().IsInsideOrOn(Position)
```

<a id="sym-98946"></a>

## UAudioGameplayVolumeProxy::ContainsPosition

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeProxy.cpp, строка 58 · function

```
bool UAudioGameplayVolumeProxy::ContainsPosition(const FVector & Position) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–61

```
60 Возвращает false
```

<a id="sym-98947"></a>

## UAudioGameplayVolumeProxy::InitFromComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeProxy.cpp, строка 63 · function

```
void UAudioGameplayVolumeProxy::InitFromComponent(const UAudioGameplayVolumeComponent * Component)
```

AST · строки 63–101

```
65 Если (!Component || !Component->GetWorld())
67   Вызывает UE_LOGF(AudioGameplayVolumeLog, Verbose, "AudioGameplayVolumeProxy - Attempted Init from invalid volume component!")
68   Завершает вызов без значения
71 Ветка препроцессора — #if !UE_BUILD_SHIPPING
72   Записывает в AGVOwnerKey значение Component->GetOwner()
75 Записывает в VolumeID значение Component->GetUniqueID()
76 Записывает в WorldID значение Component->GetWorld()->GetUniqueID()
78 Записывает в PayloadType значение PayloadFlags::AGCP_None
79 Вызывает ProxyVolumeMutators.Reset()
81 Объявляет — TInlineComponentArray<UAudioGameplayVolumeMutator*> Components(Component->GetOwner());
82 Перебор — for (UAudioGameplayVolumeMutator* Comp : Components)
84   Если (!Comp || !Comp->IsActive())
86     Переходит к следующей итерации — continue;
89   Объявляет — TSharedPtr<FProxyVolumeMutator> NewMutator = Comp->CreateMutator();
90   Если (NewMutator.IsValid())
92     Записывает в NewMutator->VolumeID значение VolumeID
93     Записывает в NewMutator->WorldID значение WorldID
95     Вызывает AddPayloadType(NewMutator->PayloadType)
96     Вызывает ProxyVolumeMutators.Emplace(NewMutator)
100 Вызывает Audio::Analytics::RecordEvent_Usage(TEXT("AudioGameplayVolume.InitializedFromComponent"))
```

<a id="sym-98948"></a>

## UAudioGameplayVolumeProxy::CollectMutators

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeProxy.cpp, строка 103 · function

```
void UAudioGameplayVolumeProxy::CollectMutators(ProxyMutatorList & OutMutators) const
```

AST · строки 103–107

```
105 Вызывает check(IsInAudioThread())
106 Вызывает OutMutators.Append(ProxyVolumeMutators)
```

<a id="sym-98949"></a>

## UAudioGameplayVolumeProxy::AddPayloadType

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeProxy.cpp, строка 110 · function

```
void UAudioGameplayVolumeProxy::AddPayloadType(PayloadFlags InType)
```

AST · строки 110–113

```
112 Обновляет PayloadType операцией |= с InType
```

<a id="sym-98950"></a>

## UAudioGameplayVolumeProxy::HasPayloadType

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeProxy.cpp, строка 115 · function

```
bool UAudioGameplayVolumeProxy::HasPayloadType(PayloadFlags InType) const
```

AST · строки 115–118

```
117 Возвращает (PayloadType & InType) != PayloadFlags::AGCP_None
```

<a id="sym-98951"></a>

## UAudioGameplayVolumeProxy::GetVolumeID

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeProxy.cpp, строка 120 · function

```
uint32 UAudioGameplayVolumeProxy::GetVolumeID() const
```

AST · строки 120–123

```
122 Возвращает VolumeID
```

<a id="sym-98952"></a>

## UAudioGameplayVolumeProxy::GetWorldID

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeProxy.cpp, строка 125 · function

```
uint32 UAudioGameplayVolumeProxy::GetWorldID() const
```

AST · строки 125–128

```
127 Возвращает WorldID
```

<a id="sym-98953"></a>

## UAudioGameplayVolumeProxy::GetOwnerName

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeProxy.cpp, строка 131 · function

```
FName UAudioGameplayVolumeProxy::GetOwnerName() const
```

AST · строки 131–134

```
133 Возвращает GetFNameSafe(AGVOwnerKey.ResolveObjectPtr())
```

<a id="sym-98954"></a>

## UAGVPrimitiveComponentProxy::ContainsPosition

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeProxy.cpp, строка 137 · function

```
bool UAGVPrimitiveComponentProxy::ContainsPosition(const FVector & Position) const
```

AST · строки 137–169

```
139 Вызывает SCOPED_NAMED_EVENT(UAGVPrimitiveComponentProxy_ContainsPosition, FColor::Blue)
141 Объявляет — bool ContainsPosition = false;
143 Перебор — for (const TObjectPtr<UPrimitiveComponent>& PrimitiveComponent : Primitives)
145   Если (!PrimitiveComponent)
147     Переходит к следующей итерации — continue;
150   Объявляет — const FBodyInstance* BodyInstance = PrimitiveComponent->GetBodyInstance();
151   Если (!BodyInstance)
153     Переходит к следующей итерации — continue;
156   Если (AudioGameplayVolumeUtils::NeedsPhysicsQuery(PrimitiveComponent, Position))
158     Объявляет — float DistanceSquared = 0.f;
159     Объявляет — FVector PointOnBody = FVector::ZeroVector;
160     Если (BodyInstance->GetSquaredDistanceToBody(Position, DistanceSquared, PointOnBody) && FMath::IsNearlyZero(DistanceSquared))
162       Записывает в ContainsPosition значение true
163       Выходит из ближайшего цикла или switch — break;
168 Возвращает ContainsPosition
```

<a id="sym-98955"></a>

## UAGVPrimitiveComponentProxy::InitFromComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeProxy.cpp, строка 171 · function

```
void UAGVPrimitiveComponentProxy::InitFromComponent(const UAudioGameplayVolumeComponent * Component)
```

AST · строки 171–196

```
173 Вызывает Super::InitFromComponent(Component)
174 Вызывает Primitives.Reset()
176 Если (Component)
178   Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimitiveComponents(Component->GetOwner());
179   Объявляет — int32 PrimitiveCount = PrimitiveComponents.Num();
181   Если (PrimitiveCount > 0)
185     Если (!AudioGameplayVolumeConsoleVariables::bAllowMultiplePrimitives)
187       Вызывает Primitives.Emplace(PrimitiveComponents[0])
189     Иначе
191       Вызывает Primitives.Reserve(PrimitiveCount)
192       Вызывает Algo::Copy(PrimitiveComponents, Primitives)
```

<a id="sym-98956"></a>

## UAGVConditionProxy::ContainsPosition

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeProxy.cpp, строка 198 · function

```
bool UAGVConditionProxy::ContainsPosition(const FVector & Position) const
```

AST · строки 198–209

```
200 Вызывает SCOPED_NAMED_EVENT(UAGVConditionProxy_ContainsPosition, FColor::Blue)
202 Если (ObjectPtr && ObjectPtr->Implements<UAudioGameplayCondition>())
204   Возвращает IAudioGameplayCondition::Execute_ConditionMet(ObjectPtr) || IAudioGameplayCondition::Execute_ConditionMet_Position(ObjectPtr, Position)
208 Возвращает false
```

<a id="sym-98957"></a>

## UAGVConditionProxy::InitFromComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeProxy.cpp, строка 211 · function

```
void UAGVConditionProxy::InitFromComponent(const UAudioGameplayVolumeComponent * Component)
```

AST · строки 211–236

```
213 Вызывает Super::InitFromComponent(Component)
215 Объявляет — AActor* OwnerActor = Component ? Component->GetOwner() : nullptr;
216 Если (OwnerActor)
218   Если (OwnerActor->Implements<UAudioGameplayCondition>())
220     Записывает в ObjectPtr значение OwnerActor
222   Иначе
224     Объявляет — TInlineComponentArray<UActorComponent*> AllComponents(OwnerActor);
226     Перебор — for (UActorComponent* ActorComponent : AllComponents)
228       Если (ActorComponent && ActorComponent->Implements<UAudioGameplayCondition>())
230         Записывает в ObjectPtr значение ActorComponent
231         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-98958"></a>

## FAudioGameplayActiveSoundInfo::Update

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 74 · function

```
void FAudioGameplayActiveSoundInfo::Update(double ListenerInteriorStartTime)
```

AST · строки 74–92

```
79 Если (FMath::IsNearlyZero(LastUpdateTime))
81   Вызывает InteriorSettings.SetInteriorStartTime(ListenerInteriorStartTime)
84 Если (LastUpdateTime < ListenerInteriorStartTime || LastUpdateTime < InteriorSettings.GetInteriorStartTime())
86   Записывает в SourceInteriorVolume значение CurrentInteriorVolume
87   Записывает в SourceInteriorLPF значение CurrentInteriorLPF
88   Записывает в LastUpdateTime значение FApp::GetCurrentTime()
91 Вызывает InteriorSettings.UpdateInteriorValues()
```

<a id="sym-98959"></a>

## FAudioProxyMutatorSearchObject::SearchVolumes

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 94 · function

```
void FAudioProxyMutatorSearchObject::SearchVolumes(const TArray<UAudioGameplayVolumeProxy * > & ProxyVolumes,FAudioProxyMutatorSearchResult & OutResult)
```

AST с фрагментами · строки 94–190

```
96 Вызывает check(IsInAudioThread())
97 Вызывает SCOPED_NAMED_EVENT(FAudioProxyMutatorSearchObject_SearchVolumes, FColor::Blue)
99 Вызывает OutResult.Reset()
101 Перебор — for (const UAudioGameplayVolumeProxy* ProxyVolume : ProxyVolumes)
103   Если (!ProxyVolume || ProxyVolume->GetWorldID() != WorldID)
105     Переходит к следующей итерации — continue;
108   Если (bFilterPayload && !ProxyVolume->HasPayloadType(PayloadType))
110     Переходит к следующей итерации — continue;
114   Ветка препроцессора — #if !UE_BUILD_SHIPPING
115     Объявляет — const uint64 StartTime = FPlatformTime::Cycles64();
116     Операция — ON_SCOPE_EXIT{ const double DurationMicroSecs = FTimespan(FPlatformTime::Cycles64() - StartTime).GetTotalMicroseconds()
118     Если (DurationMicroSecs >= AudioGameplayVolumeConsoleVariables::MicroSecsBeforeWarnContainsPositionTooLong)
124       Вызывает UE_LOGFMT(AudioGameplayVolumeLog, Verbose, "{AGV} ContainsPosition() took {Duration} µs", ProxyVolume->GetOwnerName(), DurationMicroSecs)
126     Фрагмент с неоднозначным синтаксисом — }
126     Операция — ;
129   Если (!ProxyVolume->ContainsPosition(Location))
131     Переходит к следующей итерации — continue;
135   Если (bCollectMutators)
137     Вызывает ProxyVolume->CollectMutators(OutResult.MatchingMutators)
139   Вызывает OutResult.VolumeSet.Add(ProxyVolume->GetVolumeID())
143 Если (!bAffectedByLegacySystem && AudioDeviceHandle.IsValid())
145   Вызывает AudioDeviceHandle->GetDefaultAudioSettings(WorldID, OutResult.ReverbSettings, OutResult.InteriorSettings)
149 Если (bCollectMutators)
151   Объявляет — auto SortPredicate = [](TSharedPtr<FProxyVolumeMutator>& A, TSharedPtr<FProxyVolumeMutator>& B) { check(A.IsValid() && B.IsValid()); if (A->MutatorName.IsEqual(B->MutatorName)) { return A->Priority > B->Priority; } return A->MutatorName.FastLess(B->MutatorName); };
164   Вызывает OutResult.MatchingMutators.RemoveAllSwap([](TSharedPtr<FProxyVolumeMutator>& ProxyMutator) { return !ProxyMutator.IsValid(); })
165   Вызывает Algo::Sort(OutResult.MatchingMutators, SortPredicate)
167   Объявляет — FName MutatorGroup;
168   Объявляет — int32 CurrentPriority = INDEX_NONE;
172   Перебор — for (TSharedPtr<FProxyVolumeMutator>& Mutator : OutResult.MatchingMutators)
175     Если (!Mutator->MutatorName.IsEqual(MutatorGroup))
177       Записывает в MutatorGroup значение Mutator->MutatorName
178       Записывает в CurrentPriority значение Mutator->Priority
182     Если (Mutator->Priority < CurrentPriority)
184       Переходит к следующей итерации — continue;
187     Вызывает Mutator->Apply(OutResult.InteriorSettings)
```

<a id="sym-98960"></a>

## FAudioProxyMutatorSearchObject::SearchVolumes::__anona092600c0102

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 152 · function

```
FAudioProxyMutatorSearchObject::SearchVolumes::__anona092600c0102(TSharedPtr<FProxyVolumeMutator>& A, TSharedPtr<FProxyVolumeMutator>& B)
```

Лямбда AST · строки 152–161

```
151 Захват лямбды — []
153 Вызывает check(A.IsValid() && B.IsValid())
155 Если (A->MutatorName.IsEqual(B->MutatorName))
157   Возвращает A->Priority > B->Priority
160 Возвращает A->MutatorName.FastLess(B->MutatorName)
```

<a id="sym-98961"></a>

## FAudioProxyMutatorSearchObject::SearchVolumes::__anona092600c0202

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 164 · function

```
FAudioProxyMutatorSearchObject::SearchVolumes::__anona092600c0202(TSharedPtr<FProxyVolumeMutator>& ProxyMutator)
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — []
164 Возвращает !ProxyMutator.IsValid()
```

<a id="sym-98962"></a>

## FAudioGameplayVolumeProxyInfo::Update

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 192 · function

```
void FAudioGameplayVolumeProxyInfo::Update(const TArray<FAudioGameplayVolumeListener> & VolumeListeners,FAudioGameplayProxyUpdateResult & OutResult)
```

AST · строки 192–212

```
194 Вызывает check(IsInAudioThread())
196 Записывает в PreviousProxies значение MoveTemp(CurrentProxies)
197 Перебор — for (const int32 ListenerIndex : ListenerIndexes)
199   Если (ListenerIndex <= VolumeListeners.Num())
201     Вызывает CurrentProxies.Append(VolumeListeners[ListenerIndex].GetCurrentProxies())
205 Вызывает ListenerIndexes.Reset()
208 Записывает в OutResult.EnteredProxies значение CurrentProxies.Difference(PreviousProxies)
211 Записывает в OutResult.ExitedProxies значение PreviousProxies.Difference(CurrentProxies)
```

<a id="sym-98963"></a>

## FAudioGameplayVolumeProxyInfo::AddListenerIndex

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 214 · function

```
void FAudioGameplayVolumeProxyInfo::AddListenerIndex(int32 ListenerIndex)
```

Передаёт управление ListenerIndexes.Emplace с аргументами ListenerIndex. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает ListenerIndexes.Emplace(ListenerIndex)
```

<a id="sym-98964"></a>

## FAudioGameplayVolumeProxyInfo::IsVolumeInCurrentList

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 219 · function

```
bool FAudioGameplayVolumeProxyInfo::IsVolumeInCurrentList(uint32 VolumeID) const
```

Возвращает результат CurrentProxies.Contains с аргументами VolumeID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает CurrentProxies.Contains(VolumeID)
```

<a id="sym-98965"></a>

## UAudioGameplayVolumeSubsystem::ShouldCreateSubsystem

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 224 · function

```
bool UAudioGameplayVolumeSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 224–227

```
226 Возвращает !IsRunningDedicatedServer()
```

<a id="sym-98966"></a>

## UAudioGameplayVolumeSubsystem::Deinitialize

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 229 · function

```
void UAudioGameplayVolumeSubsystem::Deinitialize()
```

AST · строки 229–233

```
231 Объявляет — FScopeLock Lock(&AGVComponentsCriticalSection);
232 Вызывает AGVComponents.Reset()
```

<a id="sym-98967"></a>

## UAudioGameplayVolumeSubsystem::Update

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 235 · function

```
void UAudioGameplayVolumeSubsystem::Update()
```

AST · строки 235–273

```
237 Вызывает check(IsInAudioThread())
240 Если (AudioGameplayVolumeConsoleVariables::bEnabled == 0 || (KnownProxyIDs.Num() == 0 && PreviousProxyCount == 0))
242   Завершает вызов без значения
246 Объявляет — const float DeltaTime = FApp::GetDeltaTime();
247 Обновляет TimeSinceUpdate операцией += с DeltaTime
248 Если (TimeSinceUpdate < NextUpdateDeltaTime)
250   Завершает вызов без значения
253 Объявляет — const float JitterDelta = FMath::RandRange(0.f, AudioGameplayVolumeConsoleVariables::UpdateRateJitterDelta);
254 Записывает в NextUpdateDeltaTime значение FMath::Max(AudioGameplayVolumeConsoleVariables::UpdateRate + JitterDelta, AudioGameplayVolumeConsoleVariables::MinUpdateRate)
255 Записывает в TimeSinceUpdate значение 0.f
257 Если (bHasStaleProxy)
259   Объявляет — FAudioDeviceHandle AudioDeviceHandle = GetAudioDeviceHandle();
260   Если (AudioDeviceHandle.IsValid())
262     Вызывает AudioDeviceHandle->InvalidateCachedInteriorVolumes()
263     Записывает в bHasStaleProxy значение false
267 Если (AudioGameplayVolumeConsoleVariables::bUpdateListeners != 0)
269   Вызывает UpdateFromListeners()
272 Записывает в PreviousProxyCount значение KnownProxyIDs.Num()
```

<a id="sym-98968"></a>

## UAudioGameplayVolumeSubsystem::GatherInteriorData

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 275 · function

```
void UAudioGameplayVolumeSubsystem::GatherInteriorData(const FActiveSound & ActiveSound,FSoundParseParameters & ParseParams)
```

AST · строки 275–302

```
277 Если (AudioGameplayVolumeConsoleVariables::bEnabled == 0)
279   Завершает вызов без значения
282 Вызывает check(IsInAudioThread())
284 Объявляет — FAudioProxyMutatorSearchObject MutatorSearch;
285 Записывает в MutatorSearch.WorldID значение ActiveSound.GetWorldID()
286 Записывает в MutatorSearch.Location значение ParseParams.Transform.GetTranslation()
287 Записывает в MutatorSearch.PayloadType значение AudioGameplay::EComponentPayload::AGCP_ActiveSound
288 Записывает в MutatorSearch.AudioDeviceHandle значение GetAudioDeviceHandle()
289 Записывает в MutatorSearch.bAffectedByLegacySystem значение (ActiveSound.AudioVolumeID != 0)
291 Вызывает GenerateVolumeProxyList()
292 Объявляет — FAudioProxyMutatorSearchResult Result;
293 Вызывает MutatorSearch.SearchVolumes(TransientProxyList, Result)
296 Объявляет — FAudioGameplayActiveSoundInfo& ActiveSoundInfo = ActiveSoundData.FindOrAdd(ActiveSound.GetInstanceID());
297 Записывает в ActiveSoundInfo.CurrentMutators значение MoveTemp(Result.MatchingMutators)
298 Вызывает ActiveSoundInfo.InteriorSettings.Apply(Result.InteriorSettings)
301 Вызывает TransientProxyList.Reset()
```

<a id="sym-98969"></a>

## UAudioGameplayVolumeSubsystem::ApplyInteriorSettings

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 304 · function

```
void UAudioGameplayVolumeSubsystem::ApplyInteriorSettings(const FActiveSound & ActiveSound,FSoundParseParameters & ParseParams)
```

AST · строки 304–406

```
306 Если (AudioGameplayVolumeConsoleVariables::bEnabled == 0)
308   Завершает вызов без значения
311 Вызывает check(IsInAudioThread())
313 Объявляет — int32 ListenerIndex = ActiveSound.GetClosestListenerIndex();
314 Если (ListenerIndex >= AGVListeners.Num())
316   Завершает вызов без значения
320 Объявляет — const FAudioGameplayVolumeListener& Listener = AGVListeners[ListenerIndex];
321 Если (ActiveSound.AudioVolumeID != 0 || Listener.GetAffectedByLegacySystem())
323   Завершает вызов без значения
326 Объявляет — FAudioGameplayActiveSoundInfo* ActiveSoundInfo = ActiveSoundData.Find(ActiveSound.GetInstanceID());
327 Если (!ActiveSoundInfo)
329   Завершает вызов без значения
332 Вызывает ActiveSoundInfo->Update(Listener.GetInteriorSettings().GetInteriorStartTime())
334 Объявляет — uint32 WorldID = ActiveSound.GetWorldID();
335 Объявляет — FAudioProxyActiveSoundParams Params(*ActiveSoundInfo, Listener);
336 Записывает в Params.bAllowSpatialization значение ActiveSound.bAllowSpatialization
340 Объявляет — FName MutatorGroup;
341 Объявляет — int32 CurrentPriority = INDEX_NONE;
342 Перебор — for (const TSharedPtr<FProxyVolumeMutator>& Mutator : ActiveSoundInfo->CurrentMutators)
344   Если (!Mutator.IsValid())
346     Переходит к следующей итерации — continue;
350   Если (!Mutator->MutatorName.IsEqual(MutatorGroup))
352     Записывает в MutatorGroup значение Mutator->MutatorName
353     Записывает в CurrentPriority значение Mutator->Priority
357   Если (Mutator->Priority < CurrentPriority)
359     Переходит к следующей итерации — continue;
362   Записывает в Params.bListenerInVolume значение IsAnyListenerInVolume(WorldID, Mutator->VolumeID)
363   Вызывает Mutator->Apply(Params)
367 Вызывает Params.UpdateInteriorValues()
368 Записывает в ActiveSoundInfo->CurrentInteriorVolume значение Params.SourceInteriorVolume
369 Записывает в ActiveSoundInfo->CurrentInteriorLPF значение Params.SourceInteriorLPF
372 Если (AudioGameplayVolumeConsoleVariables::bPreventDuplicateSubmixSends)
380   Объявляет — bool bSendAlreadyExists = false;
381   Перебор — for (const FSoundSubmixSendInfo& SendA : Params.SoundSubmixSends)
383     Перебор — for (const FSoundSubmixSendInfo& SendB : ParseParams.SoundSubmixSends)
385       Если (SendA.SoundSubmix == SendB.SoundSubmix)
387         Записывает в bSendAlreadyExists значение true
388         Выходит из ближайшего цикла или switch — break;
393   Если (!bSendAlreadyExists)
395     Вызывает ParseParams.SoundSubmixSends.Append(Params.SoundSubmixSends)
398 Иначе
400   Вызывает ParseParams.SoundSubmixSends.Append(Params.SoundSubmixSends)
404 Записывает в ParseParams.InteriorVolumeMultiplier значение ActiveSoundInfo->CurrentInteriorVolume
405 Записывает в ParseParams.AmbientZoneFilterFrequency значение ActiveSoundInfo->CurrentInteriorLPF
```

<a id="sym-98970"></a>

## UAudioGameplayVolumeSubsystem::NotifyActiveSoundDeleting

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 408 · function

```
void UAudioGameplayVolumeSubsystem::NotifyActiveSoundDeleting(const FActiveSound & ActiveSound)
```

AST · строки 408–415

```
410 Вызывает check(IsInAudioThread())
411 Если (ActiveSound.bApplyInteriorVolumes && ActiveSoundData.Num() > 0)
413   Вызывает ActiveSoundData.Remove(ActiveSound.GetInstanceID())
```

<a id="sym-98971"></a>

## UAudioGameplayVolumeSubsystem::AddVolumeComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 417 · function

```
void UAudioGameplayVolumeSubsystem::AddVolumeComponent(const UAudioGameplayVolumeComponent * VolumeComponent)
```

AST · строки 417–460

```
419 Если (!VolumeComponent)
421   Вызывает UE_LOGF(AudioGameplayVolumeLog, Verbose, "AudioGameplayVolumeSubsystem - Attempting to add invalid volume component!")
422   Завершает вызов без значения
425 Если (!DoesSupportWorld(VolumeComponent->GetWorld()))
427   Завершает вызов без значения
430 Объявляет — const uint32 ComponentID = VolumeComponent->GetUniqueID();
431 Объявляет — UAudioGameplayVolumeProxy* VolumeProxy = VolumeComponent->GetProxy();
432 Если (VolumeProxy && !AGVComponents.Contains(ComponentID))
434   Вызывает VolumeProxy->InitFromComponent(VolumeComponent)
436   Объявляет — FScopeLock Lock(&AGVComponentsCriticalSection);
437   Вызывает AGVComponents.Emplace(ComponentID, VolumeComponent)
439   Объявляет — const uint32 WorldID = VolumeProxy->GetWorldID();
441   Вызывает UE_LOGF(AudioGameplayVolumeLog, VeryVerbose, "AudioGameplayVolumeComponent %ls [%08x] added", *VolumeComponent->GetFName().ToString(), ComponentID)
444   Объявляет — Audio::FDeviceId CurrentDeviceId = GetAudioDeviceId();
445   Вызывает FAudioThread::RunCommandOnAudioThread([CurrentDeviceId, ComponentID, WorldID]() { if (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get()) { FAudioDeviceHandle DeviceHandle = AudioDeviceManager->GetAudioDevice(CurrentDeviceId); if (DeviceHandle.IsValid()) { if (UAudioGameplayVolumeSubsystem* AGVSubsystem = DeviceHandle->GetSubsystem<UAudioGameplayVolumeSubsystem>()) { AGVSubsystem->AddProxy(ComponentID, WorldID); } } } })
```

<a id="sym-98972"></a>

## UAudioGameplayVolumeSubsystem::AddVolumeComponent::__anona092600c0302

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 446 · function

```
UAudioGameplayVolumeSubsystem::AddVolumeComponent::__anona092600c0302()
```

Лямбда AST · строки 446–458

```
445 Захват лямбды — [CurrentDeviceId, ComponentID, WorldID]
447 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
449   Объявляет — FAudioDeviceHandle DeviceHandle = AudioDeviceManager->GetAudioDevice(CurrentDeviceId);
450   Если (DeviceHandle.IsValid())
452     Если (UAudioGameplayVolumeSubsystem* AGVSubsystem = DeviceHandle->GetSubsystem<UAudioGameplayVolumeSubsystem>())
454       Вызывает AGVSubsystem->AddProxy(ComponentID, WorldID)
```

<a id="sym-98973"></a>

## UAudioGameplayVolumeSubsystem::UpdateVolumeComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 462 · function

```
void UAudioGameplayVolumeSubsystem::UpdateVolumeComponent(const UAudioGameplayVolumeComponent * VolumeComponent)
```

AST · строки 462–495

```
464 Если (!VolumeComponent || !VolumeComponent->GetWorld())
466   Вызывает UE_LOGF(AudioGameplayVolumeLog, Verbose, "AudioGameplayVolumeSubsystem - Attempting to update invalid volume component!")
467   Завершает вызов без значения
470 Объявляет — const uint32 ComponentID = VolumeComponent->GetUniqueID();
471 Объявляет — UAudioGameplayVolumeProxy* VolumeProxy = VolumeComponent->GetProxy();
472 Если (VolumeProxy && AGVComponents.Contains(ComponentID))
474   Вызывает VolumeProxy->InitFromComponent(VolumeComponent)
476   Вызывает UE_LOGF(AudioGameplayVolumeLog, VeryVerbose, "AudioGameplayVolumeComponent %ls [%08x] updated", *VolumeComponent->GetFName().ToString(), ComponentID)
479   Объявляет — Audio::FDeviceId CurrentDeviceId = GetAudioDeviceId();
480   Вызывает FAudioThread::RunCommandOnAudioThread([CurrentDeviceId, ComponentID]() { if (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get()) { FAudioDeviceHandle DeviceHandle = AudioDeviceManager->GetAudioDevice(CurrentDeviceId); if (DeviceHandle.IsValid()) { if (UAudioGameplayVolumeSubsystem* AGVSubsystem = DeviceHandle->GetSubsystem<UAudioGameplayVolumeSubsystem>()) { AGVSubsystem->UpdateProxy(ComponentID); } } } })
```

<a id="sym-98974"></a>

## UAudioGameplayVolumeSubsystem::UpdateVolumeComponent::__anona092600c0402

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 481 · function

```
UAudioGameplayVolumeSubsystem::UpdateVolumeComponent::__anona092600c0402()
```

Лямбда AST · строки 481–493

```
480 Захват лямбды — [CurrentDeviceId, ComponentID]
482 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
484   Объявляет — FAudioDeviceHandle DeviceHandle = AudioDeviceManager->GetAudioDevice(CurrentDeviceId);
485   Если (DeviceHandle.IsValid())
487     Если (UAudioGameplayVolumeSubsystem* AGVSubsystem = DeviceHandle->GetSubsystem<UAudioGameplayVolumeSubsystem>())
489       Вызывает AGVSubsystem->UpdateProxy(ComponentID)
```

<a id="sym-98975"></a>

## UAudioGameplayVolumeSubsystem::RemoveVolumeComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 497 · function

```
void UAudioGameplayVolumeSubsystem::RemoveVolumeComponent(const UAudioGameplayVolumeComponent * VolumeComponent)
```

AST · строки 497–543

```
499 Если (!VolumeComponent || !VolumeComponent->GetWorld())
501   Вызывает UE_LOGF(AudioGameplayVolumeLog, Verbose, "AudioGameplayVolumeSubsystem - Attempting to remove invalid volume component!")
502   Завершает вызов без значения
505 Объявляет — const uint32 ComponentID = VolumeComponent->GetUniqueID();
506 Если (AGVComponents.Contains(ComponentID))
508   Объявляет — FScopeLock Lock(&AGVComponentsCriticalSection);
509   Вызывает AGVComponents.Remove(ComponentID)
510   Вызывает UE_LOGF(AudioGameplayVolumeLog, VeryVerbose, "AudioGameplayVolumeComponent %ls [%08x] removed", *VolumeComponent->GetFName().ToString(), ComponentID)
514 Если (AudioGameplayVolumeConsoleVariables::bAudioThreadCmdRollback)
516   Объявляет — TWeakObjectPtr<UAudioGameplayVolumeSubsystem> WeakThis(this);
517   Вызывает FAudioThread::RunCommandOnAudioThread([WeakThis, ComponentID]() { if (WeakThis.IsValid()) { WeakThis->RemoveProxy(ComponentID); } })
525 Иначе
527   Объявляет — Audio::FDeviceId CurrentDeviceId = GetAudioDeviceId();
528   Вызывает FAudioThread::RunCommandOnAudioThread([CurrentDeviceId, ComponentID]() { if (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get()) { FAudioDeviceHandle DeviceHandle = AudioDeviceManager->GetAudioDevice(CurrentDeviceId); if (DeviceHandle.IsValid()) { if (UAudioGameplayVolumeSubsystem* AGVSubsystem = DeviceHandle->GetSubsystem<UAudioGameplayVolumeSubsystem>()) { AGVSubsystem->RemoveProxy(ComponentID); } } } })
```

<a id="sym-98976"></a>

## UAudioGameplayVolumeSubsystem::RemoveVolumeComponent::__anona092600c0502

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 518 · function

```
UAudioGameplayVolumeSubsystem::RemoveVolumeComponent::__anona092600c0502()
```

Лямбда AST · строки 518–523

```
517 Захват лямбды — [WeakThis, ComponentID]
519 Если (WeakThis.IsValid())
521   Вызывает WeakThis->RemoveProxy(ComponentID)
```

<a id="sym-98977"></a>

## UAudioGameplayVolumeSubsystem::RemoveVolumeComponent::__anona092600c0602

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 529 · function

```
UAudioGameplayVolumeSubsystem::RemoveVolumeComponent::__anona092600c0602()
```

Лямбда AST · строки 529–541

```
528 Захват лямбды — [CurrentDeviceId, ComponentID]
530 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
532   Объявляет — FAudioDeviceHandle DeviceHandle = AudioDeviceManager->GetAudioDevice(CurrentDeviceId);
533   Если (DeviceHandle.IsValid())
535     Если (UAudioGameplayVolumeSubsystem* AGVSubsystem = DeviceHandle->GetSubsystem<UAudioGameplayVolumeSubsystem>())
537       Вызывает AGVSubsystem->RemoveProxy(ComponentID)
```

<a id="sym-98978"></a>

## UAudioGameplayVolumeSubsystem::DoesSupportWorld

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 545 · function

```
bool UAudioGameplayVolumeSubsystem::DoesSupportWorld(UWorld * World) const
```

AST · строки 545–552

```
547 Если (World && (World->WorldType == EWorldType::Game || World->WorldType == EWorldType::PIE))
549   Возвращает true
551 Возвращает false
```

<a id="sym-98979"></a>

## UAudioGameplayVolumeSubsystem::AddProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 554 · function

```
bool UAudioGameplayVolumeSubsystem::AddProxy(uint32 AudioGameplayVolumeID,uint32 WorldID)
```

AST · строки 554–588

```
556 Вызывает check(IsInAudioThread())
558 Объявляет — const UAudioGameplayVolumeComponent* AGVComponent;
560 Объявляет — FScopeLock Lock(&AGVComponentsCriticalSection);
561 Записывает в AGVComponent значение AGVComponents.FindRef(AudioGameplayVolumeID)
565 Если (AGVComponent == nullptr)
567   Возвращает false
571 Если (AGVComponent->GetProxy() == nullptr)
573   Возвращает false
576 Если (KnownProxyIDs.Contains(AudioGameplayVolumeID))
578   Вызывает UE_LOGF(AudioGameplayVolumeLog, VeryVerbose, "Attempting to add Proxy [%08x] multiple times", AudioGameplayVolumeID)
579   Возвращает false
582 Вызывает KnownProxyIDs.Add(AudioGameplayVolumeID)
583 Вызывает WorldProxyLists.FindOrAdd(WorldID)
584 Записывает в bHasStaleProxy значение true
586 Вызывает UE_LOGF(AudioGameplayVolumeLog, VeryVerbose, "Proxy [%08x] added", AudioGameplayVolumeID)
587 Возвращает true
```

<a id="sym-98980"></a>

## UAudioGameplayVolumeSubsystem::UpdateProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 590 · function

```
bool UAudioGameplayVolumeSubsystem::UpdateProxy(uint32 AudioGameplayVolumeID)
```

AST · строки 590–601

```
592 Вызывает check(IsInAudioThread())
594 Если (KnownProxyIDs.Contains(AudioGameplayVolumeID))
596   Записывает в bHasStaleProxy значение true
597   Возвращает true
600 Возвращает false
```

<a id="sym-98981"></a>

## UAudioGameplayVolumeSubsystem::RemoveProxy

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 603 · function

```
bool UAudioGameplayVolumeSubsystem::RemoveProxy(uint32 AudioGameplayVolumeID)
```

AST · строки 603–616

```
605 Вызывает check(IsInAudioThread())
607 Объявляет — const int32 NumRemoved = KnownProxyIDs.Remove(AudioGameplayVolumeID);
608 Если (NumRemoved > 0)
610   Записывает в bHasStaleProxy значение true
611   Вызывает UE_LOGF(AudioGameplayVolumeLog, VeryVerbose, "Removed %d Proxies with Id [%08x]", NumRemoved, AudioGameplayVolumeID)
612   Возвращает true
615 Возвращает false
```

<a id="sym-98982"></a>

## UAudioGameplayVolumeSubsystem::GenerateVolumeProxyList

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 618 · function

```
void UAudioGameplayVolumeSubsystem::GenerateVolumeProxyList()
```

AST · строки 618–627

```
620 Вызывает TransientProxyList.Reset(256)
622 Объявляет — FScopeLock Lock(&AGVComponentsCriticalSection);
623 Вызывает Algo::Transform(AGVComponents, TransientProxyList, [](const TPair<uint32, TObjectPtr<const UAudioGameplayVolumeComponent>>& Pair) { return Pair.Value ? Pair.Value->GetProxy() : nullptr; })
```

<a id="sym-98983"></a>

## UAudioGameplayVolumeSubsystem::GenerateVolumeProxyList::__anona092600c0702

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 624 · function

```
UAudioGameplayVolumeSubsystem::GenerateVolumeProxyList::__anona092600c0702(const TPair<uint32, TObjectPtr<const UAudioGameplayVolumeComponent>>& Pair)
```

Лямбда AST · строки 624–626

```
623 Захват лямбды — []
625 Возвращает Pair.Value ? Pair.Value->GetProxy() : nullptr
```

<a id="sym-98984"></a>

## UAudioGameplayVolumeSubsystem::IsAnyListenerInVolume

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 629 · function

```
bool UAudioGameplayVolumeSubsystem::IsAnyListenerInVolume(uint32 WorldID,uint32 VolumeID) const
```

AST · строки 629–637

```
632 Если (const FAudioGameplayVolumeProxyInfo* ProxyInfo = WorldProxyLists.Find(WorldID))
634   Возвращает ProxyInfo->IsVolumeInCurrentList(VolumeID)
636 Возвращает false
```

<a id="sym-98985"></a>

## UAudioGameplayVolumeSubsystem::UpdateComponentsFromProxyInfo

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 639 · function

```
void UAudioGameplayVolumeSubsystem::UpdateComponentsFromProxyInfo(const FAudioGameplayProxyUpdateResult & ProxyResults) const
```

AST · строки 639–667

```
641 Вызывает check(IsInGameThread())
642 Перебор — for (uint32 VolumeID : ProxyResults.EnteredProxies)
644   Если (!AGVComponents.Contains(VolumeID))
646     Переходит к следующей итерации — continue;
649   Если (const UAudioGameplayVolumeComponent* ProxyComponent = AGVComponents[VolumeID])
651     Вызывает ProxyComponent->EnterProxy()
655 Перебор — for (uint32 VolumeID : ProxyResults.ExitedProxies)
657   Если (!AGVComponents.Contains(VolumeID))
659     Переходит к следующей итерации — continue;
662   Если (const UAudioGameplayVolumeComponent* ProxyComponent = AGVComponents[VolumeID])
664     Вызывает ProxyComponent->ExitProxy()
```

<a id="sym-98986"></a>

## UAudioGameplayVolumeSubsystem::UpdateFromListeners

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 669 · function

```
void UAudioGameplayVolumeSubsystem::UpdateFromListeners()
```

AST · строки 669–773

```
671 Вызывает check(IsInAudioThread())
672 Вызывает SCOPED_NAMED_EVENT(UAudioGameplayVolumeSubsystem_UpdateFromListeners, FColor::Blue)
674 Объявляет — FAudioDeviceHandle DeviceHandle = GetAudioDeviceHandle();
675 Вызывает check(DeviceHandle.IsValid())
676 Объявляет — const uint32 AudioDeviceID = DeviceHandle.GetDeviceID();
678 Объявляет — const int32 ListenerCount = DeviceHandle->GetListeners().Num();
679 Вызывает AGVListeners.SetNum(ListenerCount, EAllowShrinking::No)
680 Объявляет — constexpr bool bAllowAttenuationOverride = true;
683 Объявляет — FAudioProxyMutatorSearchObject ProxySearch;
684 Записывает в ProxySearch.AudioDeviceHandle значение DeviceHandle
685 Записывает в ProxySearch.PayloadType значение AudioGameplay::EComponentPayload::AGCP_Listener
687 Объявляет — FAudioProxyMutatorSearchResult Result;
688 Объявляет — TSet<uint32> TempVolumeSet;
689 Объявляет — FTransform ListenerTransform;
691 Вызывает GenerateVolumeProxyList()
694 Объявляет — const TArray<FListener>& AudioListeners = DeviceHandle->GetListeners();
697 Цикл — for (int32 i = 0; i < ListenerCount; ++i)
699   Объявляет — const bool bValidAudioListener = DeviceHandle->GetListenerTransform(i, ListenerTransform);
700   Если (bValidAudioListener && !ListenerTransform.Equals(FTransform::Identity))
703     Если (DeviceHandle->GetListenerWorldID(i, ProxySearch.WorldID) && DeviceHandle->GetListenerPosition(i, ProxySearch.Location, bAllowAttenuationOverride))
706       Записывает в ProxySearch.bFilterPayload значение false
707       Записывает в ProxySearch.bCollectMutators значение false
708       Записывает в ProxySearch.bGetDefaultAudioSettings значение false
709       Вызывает ProxySearch.SearchVolumes(TransientProxyList, Result)
712       Вызывает Swap(TempVolumeSet, Result.VolumeSet)
715       Записывает в ProxySearch.bFilterPayload значение true
716       Записывает в ProxySearch.bCollectMutators значение true
717       Записывает в ProxySearch.bGetDefaultAudioSettings значение true
718       Вызывает ProxySearch.SearchVolumes(TransientProxyList, Result)
720       Если (i < AudioListeners.Num())
722         Вызывает AGVListeners[i].SetAffectedByLegacySystem(AudioListeners[i].AudioVolumeID != 0)
726       Вызывает Swap(TempVolumeSet, Result.VolumeSet)
727       Вызывает AGVListeners[i].Update(Result, ProxySearch.Location, AudioDeviceID)
729       Если (FAudioGameplayVolumeProxyInfo* ProxyInfo = WorldProxyLists.Find(ProxySearch.WorldID))
731         Вызывает ProxyInfo->AddListenerIndex(i)
734       Переходит к следующей итерации — continue;
739   Вызывает Result.Reset()
740   Вызывает AGVListeners[i].Update(Result, FVector::ZeroVector, AudioDeviceID)
744 Вызывает TransientProxyList.Reset()
747 Объявляет — FAudioGameplayProxyUpdateResult ProxyUpdateResult;
748 Объявляет — TArray<FAudioGameplayProxyUpdateResult> UpdateResultsForProxyWithPresenceChanges;
749 Перебор — for (TPair<uint32, FAudioGameplayVolumeProxyInfo>& WorldProxyInfo : WorldProxyLists)
751   Вызывает WorldProxyInfo.Value.Update(AGVListeners, ProxyUpdateResult)
752   Если (!ProxyUpdateResult.EnteredProxies.IsEmpty() || !ProxyUpdateResult.ExitedProxies.IsEmpty())
754     Вызывает UpdateResultsForProxyWithPresenceChanges.Add(ProxyUpdateResult)
759 Если (!UpdateResultsForProxyWithPresenceChanges.IsEmpty())
761   Вызывает FAudioThread::RunCommandOnGameThread([WeakThis = TWeakObjectPtr(this), ProxyUpdateResults = MoveTemp(UpdateResultsForProxyWithPresenceChanges)] { QUICK_SCOPE_CYCLE_COUNTER(STAT_AudioCommand_UpdateComponentsFromProxyInfo); if (ThisClass* This = WeakThis.Get()) { for (const FAudioGameplayProxyUpdateResult& ProxyUpdateResult : ProxyUpdateResults) { This->UpdateComponentsFromProxyInfo(ProxyUpdateResult); } } })
```

<a id="sym-98987"></a>

## UAudioGameplayVolumeSubsystem::UpdateFromListeners::__anona092600c0802

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/AudioGameplayVolumeSubsystem.cpp, строка 762 · function

```
UAudioGameplayVolumeSubsystem::UpdateFromListeners::__anona092600c0802
```

Лямбда AST · строки 762–771

```
761 Захват лямбды — [WeakThis = TWeakObjectPtr(this), ProxyUpdateResults = MoveTemp(UpdateResultsForProxyWithPresenceChanges)]
763 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_AudioCommand_UpdateComponentsFromProxyInfo)
764 Если (ThisClass* This = WeakThis.Get())
766   Перебор — for (const FAudioGameplayProxyUpdateResult& ProxyUpdateResult : ProxyUpdateResults)
768     Вызывает This->UpdateComponentsFromProxyInfo(ProxyUpdateResult)
```

<a id="sym-98988"></a>

## FProxyMutator_Filter::FProxyMutator_Filter

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/FilterVolumeComponent.cpp, строка 10 · function

```
FProxyMutator_Filter::FProxyMutator_Filter()
```

Выполняет присваивание MutatorName из MutatorFilterName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в MutatorName значение MutatorFilterName
```

<a id="sym-98989"></a>

## FProxyMutator_Filter::Apply

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/FilterVolumeComponent.cpp, строка 15 · function

```
void FProxyMutator_Filter::Apply(FInteriorSettings & InteriorSettings) const
```

AST · строки 15–23

```
17 Вызывает FProxyVolumeMutator::Apply(InteriorSettings)
19 Записывает в InteriorSettings.ExteriorLPF значение ExteriorLPF
20 Записывает в InteriorSettings.ExteriorLPFTime значение ExteriorLPFTime
21 Записывает в InteriorSettings.InteriorLPF значение InteriorLPF
22 Записывает в InteriorSettings.InteriorLPFTime значение InteriorLPFTime
```

<a id="sym-98990"></a>

## FProxyMutator_Filter::Apply

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/FilterVolumeComponent.cpp, строка 25 · function

```
void FProxyMutator_Filter::Apply(FAudioProxyActiveSoundParams & Params) const
```

AST · строки 25–28

```
27 Обновляет Params.bAffectedByFilter операцией |= с Params.bListenerInVolume
```

<a id="sym-98991"></a>

## UFilterVolumeComponent::UFilterVolumeComponent

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/FilterVolumeComponent.cpp, строка 30 · function

```
UFilterVolumeComponent::UFilterVolumeComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 30–35

```
31 Инициализирует — : Super(ObjectInitializer)
33 Записывает в PayloadType значение AudioGameplay::EComponentPayload::AGCP_ActiveSound | AudioGameplay::EComponentPayload::AGCP_Listener
34 Записывает в bAutoActivate значение true
```

<a id="sym-98992"></a>

## UFilterVolumeComponent::SetExteriorLPF

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/FilterVolumeComponent.cpp, строка 37 · function

```
void UFilterVolumeComponent::SetExteriorLPF(float Volume,float InterpolateTime)
```

AST · строки 37–44

```
39 Записывает в ExteriorLPF значение Volume
40 Записывает в ExteriorLPFTime значение InterpolateTime
43 Вызывает NotifyDataChanged()
```

<a id="sym-98993"></a>

## UFilterVolumeComponent::SetInteriorLPF

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/FilterVolumeComponent.cpp, строка 46 · function

```
void UFilterVolumeComponent::SetInteriorLPF(float Volume,float InterpolateTime)
```

AST · строки 46–53

```
48 Записывает в InteriorLPF значение Volume
49 Записывает в InteriorLPFTime значение InterpolateTime
52 Вызывает NotifyDataChanged()
```

<a id="sym-98994"></a>

## UFilterVolumeComponent::FactoryMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/FilterVolumeComponent.cpp, строка 55 · function

```
TSharedPtr<FProxyVolumeMutator> UFilterVolumeComponent::FactoryMutator() const
```

AST · строки 55–58

```
57 Возвращает MakeShared<FProxyMutator_Filter>()
```

<a id="sym-98995"></a>

## UFilterVolumeComponent::CopyAudioDataToMutator

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/FilterVolumeComponent.cpp, строка 60 · function

```
void UFilterVolumeComponent::CopyAudioDataToMutator(TSharedPtr<FProxyVolumeMutator> & Mutator) const
```

AST · строки 60–67

```
62 Объявляет — TSharedPtr<FProxyMutator_Filter> FilterMutator = StaticCastSharedPtr<FProxyMutator_Filter>(Mutator);
63 Записывает в FilterMutator->ExteriorLPF значение ExteriorLPF
64 Записывает в FilterMutator->ExteriorLPFTime значение ExteriorLPFTime
65 Записывает в FilterMutator->InteriorLPF значение InteriorLPF
66 Записывает в FilterMutator->InteriorLPFTime значение InteriorLPFTime
```

<a id="sym-98996"></a>

## FProxyMutator_Reverb::FProxyMutator_Reverb

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/ReverbVolumeComponent.cpp, строка 11 · function

```
FProxyMutator_Reverb::FProxyMutator_Reverb()
```

Выполняет присваивание MutatorName из MutatorReverbName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11–14

```
13 Записывает в MutatorName значение MutatorReverbName
```

<a id="sym-98997"></a>

## FProxyMutator_Reverb::Apply

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/ReverbVolumeComponent.cpp, строка 16 · function

```
void FProxyMutator_Reverb::Apply(FAudioGameplayVolumeListener & Listener) const
```

AST · строки 16–36

```
18 Вызывает check(IsInAudioThread())
20 Объявляет — FAudioDeviceHandle AudioDeviceHandle = FAudioDeviceManager::Get()->GetAudioDevice(Listener.GetOwningDeviceId());
21 Если (AudioDeviceHandle.IsValid())
23   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.AGVActivateReverb"), STAT_AGVActivateReverb, STATGROUP_AudioThreadCommands)
25   Объявляет — float PriorityAsFloat = static_cast<float>(Priority);
26   Объявляет — FReverbSettings Settings = ReverbSettings;
27   Вызывает FAudioThread::RunCommandOnGameThread([AudioDeviceHandle, Settings, PriorityAsFloat]() mutable { if (AudioDeviceHandle.IsValid()) { static FName NAME_AGVReverb(TEXT("AGVReverb")); AudioDeviceHandle->ActivateReverbEffect(Settings.ReverbEffect, NAME_AGVReverb, PriorityAsFloat, Settings.Volume, Settings.FadeTime); } }, GET_STATID(STAT_AGVActivateReverb))
```

<a id="sym-98998"></a>

## FProxyMutator_Reverb::Apply::__anon7dde1af40102

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/ReverbVolumeComponent.cpp, строка 28 · function

```
FProxyMutator_Reverb::Apply::__anon7dde1af40102()
```

Лямбда AST · строки 28–34

```
27 Захват лямбды — [AudioDeviceHandle, Settings, PriorityAsFloat]
29 Если (AudioDeviceHandle.IsValid())
31   Объявляет — static FName NAME_AGVReverb(TEXT("AGVReverb"));
32   Вызывает AudioDeviceHandle->ActivateReverbEffect(Settings.ReverbEffect, NAME_AGVReverb, PriorityAsFloat, Settings.Volume, Settings.FadeTime)
```

<a id="sym-98999"></a>

## FProxyMutator_Reverb::Remove

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/ReverbVolumeComponent.cpp, строка 38 · function

```
void FProxyMutator_Reverb::Remove(FAudioGameplayVolumeListener & Listener) const
```

AST · строки 38–56

```
40 Вызывает check(IsInAudioThread())
42 Объявляет — FAudioDeviceHandle AudioDeviceHandle = FAudioDeviceManager::Get()->GetAudioDevice(Listener.GetOwningDeviceId());
43 Если (AudioDeviceHandle.IsValid())
45   Вызывает DECLARE_CYCLE_STAT(TEXT("FAudioThreadTask.AGVDeativateReverb"), STAT_AGVDeactivateReverb, STATGROUP_AudioThreadCommands)
47   Вызывает FAudioThread::RunCommandOnGameThread([AudioDeviceHandle]() mutable { if (AudioDeviceHandle.IsValid()) { static FName NAME_AGVReverb(TEXT("AGVReverb")); AudioDeviceHandle->DeactivateReverbEffect(NAME_AGVReverb); } }, GET_STATID(STAT_AGVDeactivateReverb))
```

<a id="sym-99000"></a>

## FProxyMutator_Reverb::Remove::__anon7dde1af40202

Plugins/AudioGameplayVolume/Source/AudioGameplayVolume/Private/ReverbVolumeComponent.cpp, строка 48 · function

```
FProxyMutator_Reverb::Remove::__anon7dde1af40202()
```

Лямбда AST · строки 48–54

```
47 Захват лямбды — [AudioDeviceHandle]
49 Если (AudioDeviceHandle.IsValid())
51   Объявляет — static FName NAME_AGVReverb(TEXT("AGVReverb"));
52   Вызывает AudioDeviceHandle->DeactivateReverbEffect(NAME_AGVReverb)
```

