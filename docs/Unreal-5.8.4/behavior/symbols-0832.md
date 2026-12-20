# Записи 831001–832000

[По модулям](README.md) · [Предыдущий том](symbols-0831.md) · [Следующий том](symbols-0833.md)

<a id="sym-831001"></a>

## FAvaEditorExtensionTypeRegistry::~FAvaEditorExtensionTypeRegistry

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorExtensionTypeRegistry.cpp, строка 5 · function

```
FAvaEditorExtensionTypeRegistry::~FAvaEditorExtensionTypeRegistry()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5–8

```
7 Вызывает Shutdown()
```

<a id="sym-831002"></a>

## FAvaEditorExtensionTypeRegistry::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorExtensionTypeRegistry.cpp, строка 10 · function

```
FAvaEditorExtensionTypeRegistry & FAvaEditorExtensionTypeRegistry::Get()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FAvaEditorExtensionTypeRegistry Registry;
13 Возвращает Registry
```

<a id="sym-831003"></a>

## FAvaEditorExtensionTypeRegistry::RegisterExtensionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorExtensionTypeRegistry.cpp, строка 16 · function

```
void FAvaEditorExtensionTypeRegistry::RegisterExtensionType(const TSharedRef<IAvaEditorExtension> & InExtension,FAvaEditorExtensionType && InType)
```

AST · строки 16–29

```
18 Объявляет — bool bIsAlreadyInSet;
19 Объявляет — FSetElementId ElementId = ExtensionTypes.Emplace(MoveTemp(InType), &bIsAlreadyInSet);
21 Объявляет — FAvaEditorExtensionType& ExtensionType = ExtensionTypes[ElementId];
22 Вызывает ExtensionType.Extensions.Add(InExtension)
25 Если (!bIsAlreadyInSet && ExtensionType.Startup)
27   Вызывает (*ExtensionType.Startup)()
```

<a id="sym-831004"></a>

## FAvaEditorExtensionTypeRegistry::Shutdown

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorExtensionTypeRegistry.cpp, строка 31 · function

```
void FAvaEditorExtensionTypeRegistry::Shutdown()
```

AST · строки 31–41

```
33 Перебор — for (FAvaEditorExtensionType& ExtensionType : ExtensionTypes)
35   Если (ExtensionType.Shutdown)
37     Вызывает (*ExtensionType.Shutdown)()
40 Вызывает ExtensionTypes.Empty()
```

<a id="sym-831005"></a>

## FAvaEditorExtensionTypeRegistry::RemoveStaleEntries

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorExtensionTypeRegistry.cpp, строка 43 · function

```
void FAvaEditorExtensionTypeRegistry::RemoveStaleEntries()
```

AST · строки 43–63

```
45 Цикл — for (TSet<FAvaEditorExtensionType>::TIterator Iter(ExtensionTypes); Iter; ++Iter)
47   Объявляет — FAvaEditorExtensionType& ExtensionType = *Iter;
48   Вызывает ExtensionType.Extensions.RemoveAll([](const TWeakPtr<IAvaEditorExtension>& InExtension) { return !InExtension.IsValid(); })
54   Если (ExtensionType.Extensions.IsEmpty())
56     Если (ExtensionType.Shutdown)
58       Вызывает (*ExtensionType.Shutdown)()
60     Вызывает Iter.RemoveCurrent()
```

<a id="sym-831006"></a>

## FAvaEditorExtensionTypeRegistry::RemoveStaleEntries::__anon8471fe990102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorExtensionTypeRegistry.cpp, строка 49 · function

```
FAvaEditorExtensionTypeRegistry::RemoveStaleEntries::__anon8471fe990102(const TWeakPtr<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — []
50 Возвращает !InExtension.IsValid()
```

<a id="sym-831007"></a>

## FAvaEditorPastedActor::FAvaEditorPastedActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorPastedActor.cpp, строка 8 · function

```
FAvaEditorPastedActor::FAvaEditorPastedActor(AActor * InActor,TSoftObjectPtr<AActor> && InTemplateActor)
```

AST · строки 8–12

```
9 Инициализирует — : Actor(InActor) , TemplateActor(MoveTemp(InTemplateActor))
11 Пустое тело функции.
```

<a id="sym-831008"></a>

## FAvaEditorPastedActor::GetActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorPastedActor.cpp, строка 14 · function

```
AActor * FAvaEditorPastedActor::GetActor() const
```

Возвращает результат Actor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает Actor.Get()
```

<a id="sym-831009"></a>

## FAvaEditorPastedActor::GetTemplateActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorPastedActor.cpp, строка 19 · function

```
const TSoftObjectPtr<AActor> & FAvaEditorPastedActor::GetTemplateActor() const
```

Границы Ctags · строки 19–22

```
21 Возвращает TemplateActor
```

<a id="sym-831010"></a>

## FAvaEditorPastedActor::IsDuplicate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorPastedActor.cpp, строка 24 · function

```
bool FAvaEditorPastedActor::IsDuplicate() const
```

AST · строки 24–32

```
26 Объявляет — AActor* const ResolvedTemplateActor = GetTemplateActor().Get();
27 Объявляет — AActor* const ResolvedPastedActor = GetActor();
29 Возвращает IsValid(ResolvedTemplateActor) && IsValid(ResolvedPastedActor) && ResolvedTemplateActor->GetWorld() == ResolvedPastedActor->GetWorld()
```

<a id="sym-831011"></a>

## FAvaEditorPastedActor::BuildPastedActorMap

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorPastedActor.cpp, строка 34 · function

```
TMap<FName,AActor * > FAvaEditorPastedActor::BuildPastedActorMap(TConstArrayView<FAvaEditorPastedActor> InPastedActors,bool bIncludeDuplicatedActors)
```

AST · строки 34–67

```
36 Объявляет — TMap<FName, AActor*> OutPastedActorMap;
37 Вызывает OutPastedActorMap.Reserve(InPastedActors.Num())
39 Перебор — for (const FAvaEditorPastedActor& PastedActor : InPastedActors)
41   Объявляет — AActor* const Actor = PastedActor.GetActor();
42   Если (!Actor)
44     Переходит к следующей итерации — continue;
47   Объявляет — FName TemplateName = NAME_None;
49   Если (PastedActor.IsDuplicate())
51     Если (!bIncludeDuplicatedActors)
53       Переходит к следующей итерации — continue;
55     Записывает в TemplateName значение *PastedActor.GetTemplateActor()->GetPathName(PastedActor.GetTemplateActor()->GetWorld())
57   Иначе
60     Записывает в TemplateName значение *PastedActor.GetTemplateActor().ToSoftObjectPath().GetSubPathString()
63   Вызывает OutPastedActorMap.Add(TemplateName, Actor)
66 Возвращает OutPastedActorMap
```

<a id="sym-831012"></a>

## FAvaEditorPastedActor::BuildDuplicatedActorMap

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorPastedActor.cpp, строка 69 · function

```
TMap<AActor *,AActor * > FAvaEditorPastedActor::BuildDuplicatedActorMap(TConstArrayView<FAvaEditorPastedActor> InPastedActors)
```

AST · строки 69–86

```
71 Объявляет — TMap<AActor*, AActor*> OutDuplicatedActorMap;
74 Вызывает OutDuplicatedActorMap.Reserve(InPastedActors.Num())
76 Перебор — for (const FAvaEditorPastedActor& PastedActor : InPastedActors)
79   Если (PastedActor.IsDuplicate())
81     Вызывает OutDuplicatedActorMap.Add(PastedActor.GetActor(), PastedActor.GetTemplateActor().Get())
85 Возвращает OutDuplicatedActorMap
```

<a id="sym-831013"></a>

## UAvaEditorSubsystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorSubsystem.cpp, строка 5 · function

```
bool UAvaEditorSubsystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

Результат определяет оператор == для левого операнда InWorldType и правого операнда EWorldType::Editor.

AST · строки 5–8

```
7 Возвращает InWorldType == EWorldType::Editor
```

<a id="sym-831014"></a>

## UAvaEditorSubsystem::OnEditorActivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorSubsystem.cpp, строка 10 · function

```
void UAvaEditorSubsystem::OnEditorActivated(const TSharedRef<IAvaEditor> & InAvaEditor)
```

Выполняет присваивание ActiveEditorWeak из InAvaEditor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в ActiveEditorWeak значение InAvaEditor
```

<a id="sym-831015"></a>

## UAvaEditorSubsystem::OnEditorDeactivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorSubsystem.cpp, строка 15 · function

```
void UAvaEditorSubsystem::OnEditorDeactivated()
```

Передаёт управление ActiveEditorWeak.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает ActiveEditorWeak.Reset()
```

<a id="sym-831016"></a>

## UE::AvaEditor::Private::GetWidgetChildrenOfClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorWidgetUtils.cpp, строка 17 · function

```
void UE::AvaEditor::Private::GetWidgetChildrenOfClass(const TSharedRef<SWidget> & Widget,const FName & WidgetClassName,TArray<TSharedRef<SWidget>> & Widgets)
```

AST · строки 17–33

```
19 Если (Widget->GetWidgetClass().GetWidgetType() == WidgetClassName)
21   Вызывает Widgets.Add(Widget)
24 Объявляет — FChildren* Children = Widget->GetChildren();
26 Если (Children && Children->Num() > 0)
28   Цикл — for (int32 ChildIdx = 0; ChildIdx < Children->Num(); ++ChildIdx)
30     Вызывает GetWidgetChildrenOfClass(Children->GetChildAt(ChildIdx), WidgetClassName, Widgets)
```

<a id="sym-831017"></a>

## FAvaEditorWidgetUtils::GetWidgetChildrenOfClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorWidgetUtils.cpp, строка 36 · function

```
TArray<TSharedRef<SWidget>> FAvaEditorWidgetUtils::GetWidgetChildrenOfClass(const TSharedPtr<SWidget> & InWidget,const FSlateWidgetClassData & InWidgetClass)
```

AST · строки 36–43

```
38 Объявляет — TArray<TSharedRef<SWidget>> Widgets;
40 Вызывает UE::AvaEditor::Private::GetWidgetChildrenOfClass(InWidget.ToSharedRef(), InWidgetClass.GetWidgetType(), Widgets)
42 Возвращает Widgets
```

<a id="sym-831018"></a>

## FAvaEditorWidgetUtils::FindParentWidgetWithClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorWidgetUtils.cpp, строка 45 · function

```
TSharedPtr<SWidget> FAvaEditorWidgetUtils::FindParentWidgetWithClass(const TSharedPtr<SWidget> & InWidget,const FName & InWidgetClassName)
```

AST · строки 45–58

```
47 Если (InWidget->GetWidgetClass().GetWidgetType() == InWidgetClassName)
49   Возвращает InWidget
52 Если (!InWidget->GetParentWidget().IsValid())
54   Возвращает nullptr
57 Возвращает FindParentWidgetWithClass(InWidget->GetParentWidget(), InWidgetClassName)
```

<a id="sym-831019"></a>

## FAvaEditorWidgetUtils::GetWidgetScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorWidgetUtils.cpp, строка 60 · function

```
FVector2f FAvaEditorWidgetUtils::GetWidgetScale(const SWidget * InWidget)
```

AST · строки 60–76

```
62 Если (!InWidget)
64   Возвращает FVector2f::ZeroVector
67 Объявляет — const FVector2f AbsoluteSize = InWidget->GetTickSpaceGeometry().GetAbsoluteSize();
68 Объявляет — const FVector2f LocalSize = InWidget->GetTickSpaceGeometry().GetLocalSize();
70 Если (FMath::IsNearlyZero(AbsoluteSize.X) || FMath::IsNearlyZero(AbsoluteSize.Y) || FMath::IsNearlyZero(LocalSize.X) || FMath::IsNearlyZero(LocalSize.Y))
72   Возвращает FVector2f(1.f, 1.f)
75 Возвращает AbsoluteSize / LocalSize
```

<a id="sym-831020"></a>

## FAvaEditorWidgetUtils::GetWidgetScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorWidgetUtils.cpp, строка 78 · function

```
FVector2f FAvaEditorWidgetUtils::GetWidgetScale(const TSharedRef<SWidget> InWidget)
```

AST · строки 78–89

```
80 Объявляет — const FVector2f AbsoluteSize = InWidget->GetTickSpaceGeometry().GetAbsoluteSize();
81 Объявляет — const FVector2f LocalSize = InWidget->GetTickSpaceGeometry().GetLocalSize();
83 Если (FMath::IsNearlyZero(AbsoluteSize.X) || FMath::IsNearlyZero(AbsoluteSize.Y) || FMath::IsNearlyZero(LocalSize.X) || FMath::IsNearlyZero(LocalSize.Y))
85   Возвращает FVector2f(1.f, 1.f)
88 Возвращает AbsoluteSize / LocalSize
```

<a id="sym-831021"></a>

## FAvaEditorWidgetUtils::AddKeybindToTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaEditorWidgetUtils.cpp, строка 91 · function

```
FText FAvaEditorWidgetUtils::AddKeybindToTooltip(FText InDefaultTooltip,TSharedPtr<FUICommandInfo> InCommand)
```

AST · строки 91–104

```
93 Если (InCommand.IsValid())
95   Объявляет — const TSharedRef<const FInputChord>& Chord = InCommand->GetFirstValidChord();
97   Если (Chord->IsValidChord())
99     Возвращает FText::Format(LOCTEXT("LineBreak", "{0}\n\nKeybind: {1}"), InDefaultTooltip, Chord->GetInputText(false))
103 Возвращает InDefaultTooltip
```

<a id="sym-831022"></a>

## FAvaTabSpawner::FAvaTabSpawner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaTabSpawner.cpp, строка 9 · function

```
FAvaTabSpawner::FAvaTabSpawner(const TSharedRef<IAvaEditor> & InEditor,FName InTabId)
```

AST · строки 9–14

```
10 Инициализирует — : EditorWeak(InEditor) , TabId(InTabId) , TabRole(ETabRole::PanelTab)
13 Пустое тело функции.
```

<a id="sym-831023"></a>

## FAvaTabSpawner::CanSpawnTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaTabSpawner.cpp, строка 16 · function

```
bool FAvaTabSpawner::CanSpawnTab(const FSpawnTabArgs & InArgs,TWeakPtr<FTabManager> InTabManagerWeak) const
```

Возвращает результат HasValidScene без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает HasValidScene()
```

<a id="sym-831024"></a>

## FAvaTabSpawner::SpawnTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaTabSpawner.cpp, строка 21 · function

```
TSharedRef<SDockTab> FAvaTabSpawner::SpawnTab(const FSpawnTabArgs & InArgs,TWeakPtr<FTabManager> InTabManagerWeak)
```

AST · строки 21–50

```
23 Объявляет — TSharedRef<SDockTab> NewTab = SNew(SDockTab) .TabRole(TabRole) .Label(TabLabel) .ToolTipText(TabTooltipText) .ShouldAutosize(bAutosizeTab);
29 Записывает в DockTab значение NewTab
31 Объявляет — TSharedRef<SWidget> TabBody = CreateTabBody();
34 Если (TabInnerPadding > 0.0f)
37   Объявляет — TSharedPtr<FTagMetaData> MetaData = TabBody->GetMetaData<FTagMetaData>();
39   Записывает в TabBody значение SNew(SBorder) .Padding(TabInnerPadding) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .AddMetaData<FTagMetaData>(MetaData.IsValid() ? MetaData->Tag : GetId()) [ TabBody ]
48 Вызывает NewTab->SetContent(TabBody)
49 Возвращает NewTab
```

<a id="sym-831025"></a>

## FAvaTabSpawner::RegisterTabSpawner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaTabSpawner.cpp, строка 52 · function

```
FTabSpawnerEntry & FAvaTabSpawner::RegisterTabSpawner(const TSharedRef<FTabManager> & InTabManager,const TSharedPtr<FWorkspaceItem> & InWorkspaceMenu)
```

Границы Ctags · строки 52–76

```
54 Объявляет — TWeakPtr<FTabManager> WeakTabManager(InTabManager);
56 Объявляет — TSharedRef<FAvaTabSpawner> This = SharedThis(this);
58 Объявляет — const FCanSpawnTab CanSpawnTab = FCanSpawnTab::CreateSP(This, &IAvaTabSpawner::CanSpawnTab, WeakTabManager);
59 Объявляет — const FOnSpawnTab SpawnTab = FOnSpawnTab::CreateSP(This, &IAvaTabSpawner::SpawnTab, WeakTabManager);
61 Объявляет — FTabSpawnerEntry& SpawnerEntry = InTabManager->RegisterTabSpawner(GetId(), SpawnTab, CanSpawnTab) .SetDisplayName(TabLabel) .SetTooltipText(TabTooltipText);
65 Если (InWorkspaceMenu.IsValid())
67   Вызывает SpawnerEntry.SetGroup(InWorkspaceMenu.ToSharedRef())
70 Если (TabIcon.IsSet())
72   Вызывает SpawnerEntry.SetIcon(TabIcon)
75 Возвращает SpawnerEntry
```

<a id="sym-831026"></a>

## FAvaTabSpawner::HasValidScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaTabSpawner.cpp, строка 78 · function

```
bool FAvaTabSpawner::HasValidScene() const
```

AST · строки 78–82

```
80 Объявляет — const TSharedPtr<IAvaEditor> Editor = EditorWeak.Pin();
81 Возвращает Editor.IsValid() && IsValid(Editor->GetSceneObject(EAvaEditorObjectQueryType::SkipSearch))
```

<a id="sym-831027"></a>

## FAvaTabSpawner::GetNullWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/AvaTabSpawner.cpp, строка 84 · function

```
TSharedRef<SWidget> FAvaTabSpawner::GetNullWidget() const
```

AST · строки 84–87

```
86 Возвращает SNullWidget::NullWidget
```

<a id="sym-831028"></a>

## UE::AvaEditorCore::Private::MakeOrientedBox

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 17 · function

```
FOrientedBox UE::AvaEditorCore::Private::MakeOrientedBox(const FBox & InLocalBox,const FTransform & InWorldTransform)
```

AST · строки 17–32

```
19 Объявляет — FOrientedBox OutOrientedBox;
21 Записывает в OutOrientedBox.Center значение InWorldTransform.TransformPosition(InLocalBox.GetCenter())
23 Записывает в OutOrientedBox.AxisX значение InWorldTransform.TransformVector(FVector::UnitX())
24 Записывает в OutOrientedBox.AxisY значение InWorldTransform.TransformVector(FVector::UnitY())
25 Записывает в OutOrientedBox.AxisZ значение InWorldTransform.TransformVector(FVector::UnitZ())
27 Записывает в OutOrientedBox.ExtentX значение (InLocalBox.Max.X - InLocalBox.Min.X) * 0.5
28 Записывает в OutOrientedBox.ExtentY значение (InLocalBox.Max.Y - InLocalBox.Min.Y) * 0.5
29 Записывает в OutOrientedBox.ExtentZ значение (InLocalBox.Max.Z - InLocalBox.Min.Z) * 0.5
31 Возвращает OutOrientedBox
```

<a id="sym-831029"></a>

## UAvaBoundsProviderSubsystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 35 · function

```
bool UAvaBoundsProviderSubsystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

Результат определяет оператор == для левого операнда InWorldType и правого операнда EWorldType::Editor.

AST · строки 35–38

```
37 Возвращает InWorldType == EWorldType::Editor
```

<a id="sym-831030"></a>

## UAvaBoundsProviderSubsystem::CacheComponentLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 40 · function

```
bool UAvaBoundsProviderSubsystem::CacheComponentLocalBounds(UPrimitiveComponent * InComponent)
```

AST · строки 40–65

```
42 Если (!InComponent)
44   Возвращает false
47 Если (!InComponent->IsRegistered())
49   Возвращает false
52 Если (InComponent->IsVisualizationComponent())
54   Возвращает false
58 Объявляет — const FBoxSphereBounds BoxSphereBounds = InComponent->CalcBounds(FTransform::Identity);
59 Объявляет — FBox Box = BoxSphereBounds.GetBox();
60 Записывает в Box.IsValid значение 1
62 Вызывает CachedComponentLocalBounds.Emplace(InComponent, MoveTemp(Box))
64 Возвращает true
```

<a id="sym-831031"></a>

## UAvaBoundsProviderSubsystem::CacheComponentWorldOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 67 · function

```
bool UAvaBoundsProviderSubsystem::CacheComponentWorldOrientedBounds(UPrimitiveComponent * InComponent)
```

AST · строки 67–92

```
69 Если (!InComponent)
71   Возвращает false
74 Если (CachedComponentWorldOrientedBounds.Contains(InComponent))
76   Возвращает true
79 Объявляет — using namespace UE::AvaEditorCore::Private;
81 Объявляет — const FBox LocalBounds = GetComponentLocalBounds(InComponent);
83 Если (!LocalBounds.IsValid)
85   Возвращает false
88 Объявляет — FOrientedBox OrientedBounds = MakeOrientedBox(LocalBounds, InComponent->GetComponentTransform());
89 Вызывает CachedComponentWorldOrientedBounds.Emplace(InComponent, MoveTemp(OrientedBounds))
91 Возвращает true
```

<a id="sym-831032"></a>

## UAvaBoundsProviderSubsystem::CacheComponentActorOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 94 · function

```
bool UAvaBoundsProviderSubsystem::CacheComponentActorOrientedBounds(UPrimitiveComponent * InComponent)
```

AST · строки 94–136

```
96 Если (!InComponent)
98   Возвращает false
101 Объявляет — AActor* Owner = InComponent->GetOwner();
103 Если (!Owner || !Owner->GetRootComponent())
105   Возвращает false
108 Если (CachedComponentActorOrientedBounds.Contains(InComponent))
110   Возвращает true
113 Объявляет — using namespace UE::AvaEditorCore::Private;
115 Объявляет — const FBox LocalBounds = GetComponentLocalBounds(InComponent);
117 Если (!LocalBounds.IsValid)
119   Возвращает false
122 Объявляет — FTransform ComponentTransform = FTransform::Identity;
124 Если (InComponent != Owner->GetRootComponent())
126   Объявляет — FTransform ComponentToWorld = InComponent->GetComponentTransform();
127   Объявляет — FTransform ActorToWorld = Owner->GetActorTransform();
129   Записывает в ComponentTransform значение ComponentToWorld * ActorToWorld.Inverse()
132 Объявляет — FOrientedBox OrientedBounds = MakeOrientedBox(LocalBounds, ComponentTransform);
133 Вызывает CachedComponentActorOrientedBounds.Emplace(InComponent, MoveTemp(OrientedBounds))
135 Возвращает true
```

<a id="sym-831033"></a>

## UAvaBoundsProviderSubsystem::CacheActorLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 138 · function

```
bool UAvaBoundsProviderSubsystem::CacheActorLocalBounds(AActor * InActor)
```

AST · строки 138–189

```
140 Если (!InActor || !InActor->GetRootComponent())
142   Возвращает false
145 Если (CachedActorLocalBounds.Contains(InActor))
147   Возвращает true
150 Объявляет — constexpr bool bIncludeFromChildActors = false;
152 Объявляет — FBox Box(ForceInit);
153 Записывает в Box.IsValid значение 0
155 Объявляет — FTransform ActorToWorld = InActor->GetTransform();
156 Вызывает ActorToWorld.SetScale3D(FVector::OneVector)
157 Объявляет — FTransform WorldToActor = ActorToWorld.Inverse();
159 Объявляет — uint32 FailedComponentCount = 0;
160 Вызывает InActor->ForEachComponent<UPrimitiveComponent>(bIncludeFromChildActors, [this, &FailedComponentCount, &WorldToActor, &Box](UPrimitiveComponent* InPrimitiveComponent) { FOrientedBox OrientedBox; const bool bIsValidBounds = GetComponentActorOrientedBounds(InPrimitiveComponent, OrientedBox); if (!bIsValidBounds) { FailedComponentCount++; return; } FVector Vertices[8]; OrientedBox.CalcVertices(Vertices); for (const FVector& Vertex : Vertices) { Box += Vertex; } })
181 Если (FailedComponentCount == 0)
183   Записывает в Box.IsValid значение 1
186 Вызывает CachedActorLocalBounds.Emplace(InActor, MoveTemp(Box))
188 Возвращает true
```

<a id="sym-831034"></a>

## UAvaBoundsProviderSubsystem::CacheActorLocalBounds::__anon6ffd05990102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 161 · function

```
UAvaBoundsProviderSubsystem::CacheActorLocalBounds::__anon6ffd05990102(UPrimitiveComponent* InPrimitiveComponent)
```

Лямбда AST · строки 161–178

```
160 Захват лямбды — [this, &FailedComponentCount, &WorldToActor, &Box]
162 Объявляет — FOrientedBox OrientedBox;
163 Объявляет — const bool bIsValidBounds = GetComponentActorOrientedBounds(InPrimitiveComponent, OrientedBox);
165 Если (!bIsValidBounds)
167   Операция — FailedComponentCount++
168   Завершает вызов без значения
171 Объявляет — FVector Vertices[8];
172 Вызывает OrientedBox.CalcVertices(Vertices)
174 Перебор — for (const FVector& Vertex : Vertices)
176   Обновляет Box операцией += с Vertex
```

<a id="sym-831035"></a>

## UAvaBoundsProviderSubsystem::CacheActorOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 191 · function

```
bool UAvaBoundsProviderSubsystem::CacheActorOrientedBounds(AActor * InActor)
```

AST · строки 191–216

```
193 Если (!InActor || !InActor->GetRootComponent())
195   Возвращает false
198 Если (CachedActorOrientedBounds.Contains(InActor))
200   Возвращает true
203 Объявляет — using namespace UE::AvaEditorCore::Private;
205 Объявляет — const FBox LocalBounds = GetActorLocalBounds(InActor);
207 Если (!LocalBounds.IsValid)
209   Возвращает false
212 Объявляет — FOrientedBox OrientedBounds = MakeOrientedBox(LocalBounds, InActor->GetActorTransform());
213 Вызывает CachedActorOrientedBounds.Emplace(InActor, MoveTemp(OrientedBounds))
215 Возвращает true
```

<a id="sym-831036"></a>

## UAvaBoundsProviderSubsystem::CacheActorAndChildrenLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 218 · function

```
bool UAvaBoundsProviderSubsystem::CacheActorAndChildrenLocalBounds(AActor * InActor)
```

AST · строки 218–288

```
220 Если (!InActor || !InActor->GetRootComponent())
222   Возвращает false
225 Если (CachedActorAndChildrenLocalBounds.Contains(InActor))
227   Возвращает true
230 Объявляет — FBox TotalSize = GetActorLocalBounds(InActor);
232 Если (!TotalSize.IsValid)
234   Возвращает false
237 Объявляет — UAvaSelectionProviderSubsystem* SelectionProvider = UAvaSelectionProviderSubsystem::Get(this, /* bInGenerateErrors */ true);
239 Если (!SelectionProvider)
241   Возвращает false
244 Объявляет — TConstArrayView<TWeakObjectPtr<AActor>> ChildActors = SelectionProvider->GetAttachedActors(InActor, true);
246 Если (ChildActors.IsEmpty())
248   Записывает в TotalSize.IsValid значение 1
250 Иначе
252   Объявляет — using namespace UE::AvaEditorCore::Private;
254   Объявляет — FTransform ActorTransform = InActor->GetActorTransform();
255   Объявляет — FTransform InverseActorTransformNoScale = FTransform(ActorTransform.GetRotation(), ActorTransform.GetLocation()).Inverse();
256   Объявляет — FVector Vertices[8];
258   Перебор — for (TWeakObjectPtr<AActor> ChildActorWeak : ChildActors)
260     Если (AActor* ChildActor = ChildActorWeak.Get())
262       Объявляет — const FBox ChildLocalBounds = GetActorLocalBounds(ChildActor);
264       Если (ChildLocalBounds.IsValid)
267         Объявляет — const FTransform ChildTransform = ChildActor->GetActorTransform();
268         Объявляет — const FTransform ChildTransformRelativeScale(ChildTransform.GetRotation(), ChildTransform.GetLocation(), ChildTransform.GetScale3D() / ActorTransform.GetScale3D());
271         Объявляет — const FOrientedBox ChildOrientedBounds = MakeOrientedBox(ChildLocalBounds, ChildTransformRelativeScale * InverseActorTransformNoScale);
272         Вызывает ChildOrientedBounds.CalcVertices(Vertices)
274         Перебор — for (FVector& Vertex : Vertices)
276           Обновляет TotalSize операцией += с Vertex
279         Записывает в TotalSize.IsValid значение 1
285 Вызывает CachedActorAndChildrenLocalBounds.Emplace(InActor, MoveTemp(TotalSize))
287 Возвращает true
```

<a id="sym-831037"></a>

## UAvaBoundsProviderSubsystem::CacheActorAndChildrenOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 290 · function

```
bool UAvaBoundsProviderSubsystem::CacheActorAndChildrenOrientedBounds(AActor * InActor)
```

AST · строки 290–315

```
292 Если (!InActor || !InActor->GetRootComponent())
294   Возвращает false
297 Если (CachedActorAndChildrenOrientedBounds.Contains(InActor))
299   Возвращает true
302 Объявляет — using namespace UE::AvaEditorCore::Private;
304 Объявляет — const FBox LocalBounds = GetActorAndChildrenLocalBounds(InActor);
306 Если (!LocalBounds.IsValid)
308   Возвращает false
311 Объявляет — FOrientedBox OrientedBounds = MakeOrientedBox(LocalBounds, InActor->GetActorTransform());
312 Вызывает CachedActorAndChildrenOrientedBounds.Emplace(InActor, MoveTemp(OrientedBounds))
314 Возвращает true
```

<a id="sym-831038"></a>

## UAvaBoundsProviderSubsystem::ClearCachedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 317 · function

```
void UAvaBoundsProviderSubsystem::ClearCachedBounds()
```

AST · строки 317–328

```
319 Вызывает CachedComponentLocalBounds.Empty()
320 Вызывает CachedComponentWorldOrientedBounds.Empty()
321 Вызывает CachedComponentActorOrientedBounds.Empty()
322 Вызывает CachedActorLocalBounds.Empty()
323 Вызывает CachedActorOrientedBounds.Empty()
324 Вызывает CachedActorAndChildrenLocalBounds.Empty()
325 Вызывает CachedActorAndChildrenOrientedBounds.Empty()
326 Записывает в CachedSelectionBounds значение FBox(EForceInit::ForceInit)
327 Записывает в CachedSelectionWithChildrenBounds значение FBox(EForceInit::ForceInit)
```

<a id="sym-831039"></a>

## UAvaBoundsProviderSubsystem::HasCachedComponentLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 330 · function

```
bool UAvaBoundsProviderSubsystem::HasCachedComponentLocalBounds(UPrimitiveComponent * InComponent) const
```

Возвращает результат CachedComponentLocalBounds.Contains с аргументами InComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает CachedComponentLocalBounds.Contains(InComponent)
```

<a id="sym-831040"></a>

## UAvaBoundsProviderSubsystem::HasCachedComponentWorldOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 335 · function

```
bool UAvaBoundsProviderSubsystem::HasCachedComponentWorldOrientedBounds(UPrimitiveComponent * InComponent) const
```

Возвращает результат CachedComponentWorldOrientedBounds.Contains с аргументами InComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает CachedComponentWorldOrientedBounds.Contains(InComponent)
```

<a id="sym-831041"></a>

## UAvaBoundsProviderSubsystem::HasCachedComponentActorOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 340 · function

```
bool UAvaBoundsProviderSubsystem::HasCachedComponentActorOrientedBounds(UPrimitiveComponent * InComponent) const
```

Возвращает результат CachedComponentActorOrientedBounds.Contains с аргументами InComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает CachedComponentActorOrientedBounds.Contains(InComponent)
```

<a id="sym-831042"></a>

## UAvaBoundsProviderSubsystem::HasCachedActorLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 345 · function

```
bool UAvaBoundsProviderSubsystem::HasCachedActorLocalBounds(AActor * InActor) const
```

Возвращает результат CachedActorLocalBounds.Contains с аргументами InActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–348

```
347 Возвращает CachedActorLocalBounds.Contains(InActor)
```

<a id="sym-831043"></a>

## UAvaBoundsProviderSubsystem::HasCachedActorOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 350 · function

```
bool UAvaBoundsProviderSubsystem::HasCachedActorOrientedBounds(AActor * InActor) const
```

Возвращает результат CachedActorOrientedBounds.Contains с аргументами InActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает CachedActorOrientedBounds.Contains(InActor)
```

<a id="sym-831044"></a>

## UAvaBoundsProviderSubsystem::HasCachedActorAndChildrenLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 355 · function

```
bool UAvaBoundsProviderSubsystem::HasCachedActorAndChildrenLocalBounds(AActor * InActor) const
```

Возвращает результат CachedActorAndChildrenLocalBounds.Contains с аргументами InActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает CachedActorAndChildrenLocalBounds.Contains(InActor)
```

<a id="sym-831045"></a>

## UAvaBoundsProviderSubsystem::HasCachedActorAndChildrenOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 360 · function

```
bool UAvaBoundsProviderSubsystem::HasCachedActorAndChildrenOrientedBounds(AActor * InActor) const
```

Возвращает результат CachedActorAndChildrenOrientedBounds.Contains с аргументами InActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–363

```
362 Возвращает CachedActorAndChildrenOrientedBounds.Contains(InActor)
```

<a id="sym-831046"></a>

## UAvaBoundsProviderSubsystem::GetComponentLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 365 · function

```
FBox UAvaBoundsProviderSubsystem::GetComponentLocalBounds(UPrimitiveComponent * InComponent)
```

AST · строки 365–373

```
367 Если (CacheComponentLocalBounds(InComponent))
369   Возвращает CachedComponentLocalBounds[InComponent]
372 Возвращает UE::AvaEditorCore::Private::InvalidBox
```

<a id="sym-831047"></a>

## UAvaBoundsProviderSubsystem::GetComponentWorldOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 375 · function

```
bool UAvaBoundsProviderSubsystem::GetComponentWorldOrientedBounds(UPrimitiveComponent * InComponent,FOrientedBox & OutOrientedBounds)
```

AST · строки 375–384

```
377 Если (CacheComponentWorldOrientedBounds(InComponent))
379   Записывает в OutOrientedBounds значение CachedComponentWorldOrientedBounds[InComponent]
380   Возвращает true
383 Возвращает false
```

<a id="sym-831048"></a>

## UAvaBoundsProviderSubsystem::GetComponentActorOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 386 · function

```
bool UAvaBoundsProviderSubsystem::GetComponentActorOrientedBounds(UPrimitiveComponent * InComponent,FOrientedBox & OutOrientedBounds)
```

AST · строки 386–395

```
388 Если (CacheComponentActorOrientedBounds(InComponent))
390   Записывает в OutOrientedBounds значение CachedComponentActorOrientedBounds[InComponent]
391   Возвращает true
394 Возвращает false
```

<a id="sym-831049"></a>

## UAvaBoundsProviderSubsystem::GetActorLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 397 · function

```
FBox UAvaBoundsProviderSubsystem::GetActorLocalBounds(AActor * InActor)
```

AST · строки 397–405

```
399 Если (CacheActorLocalBounds(InActor))
401   Возвращает CachedActorLocalBounds[InActor]
404 Возвращает UE::AvaEditorCore::Private::InvalidBox
```

<a id="sym-831050"></a>

## UAvaBoundsProviderSubsystem::GetActorOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 407 · function

```
bool UAvaBoundsProviderSubsystem::GetActorOrientedBounds(AActor * InActor,FOrientedBox & OutOrientedBounds)
```

AST · строки 407–416

```
409 Если (CacheActorOrientedBounds(InActor))
411   Записывает в OutOrientedBounds значение CachedActorOrientedBounds[InActor]
412   Возвращает true
415 Возвращает false
```

<a id="sym-831051"></a>

## UAvaBoundsProviderSubsystem::GetActorAndChildrenLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 418 · function

```
FBox UAvaBoundsProviderSubsystem::GetActorAndChildrenLocalBounds(AActor * InActor)
```

AST · строки 418–426

```
420 Если (CacheActorAndChildrenLocalBounds(InActor))
422   Возвращает CachedActorAndChildrenLocalBounds[InActor]
425 Возвращает UE::AvaEditorCore::Private::InvalidBox
```

<a id="sym-831052"></a>

## UAvaBoundsProviderSubsystem::GetActorAndChildrenOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 428 · function

```
bool UAvaBoundsProviderSubsystem::GetActorAndChildrenOrientedBounds(AActor * InActor,FOrientedBox & OutOrientedBounds)
```

AST · строки 428–437

```
430 Если (CacheActorAndChildrenOrientedBounds(InActor))
432   Записывает в OutOrientedBounds значение CachedActorAndChildrenOrientedBounds[InActor]
433   Возвращает true
436 Возвращает false
```

<a id="sym-831053"></a>

## UAvaBoundsProviderSubsystem::GetCachedComponentLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 439 · function

```
const TMap<TWeakObjectPtr<UPrimitiveComponent>,FBox> & UAvaBoundsProviderSubsystem::GetCachedComponentLocalBounds() const
```

Границы Ctags · строки 439–442

```
441 Возвращает CachedComponentLocalBounds
```

<a id="sym-831054"></a>

## UAvaBoundsProviderSubsystem::GetCachedComponentWorldOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 444 · function

```
const TMap<TWeakObjectPtr<UPrimitiveComponent>,FOrientedBox> & UAvaBoundsProviderSubsystem::GetCachedComponentWorldOrientedBounds() const
```

Границы Ctags · строки 444–447

```
446 Возвращает CachedComponentWorldOrientedBounds
```

<a id="sym-831055"></a>

## UAvaBoundsProviderSubsystem::GetCachedComponentActorOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 449 · function

```
const TMap<TWeakObjectPtr<UPrimitiveComponent>,FOrientedBox> & UAvaBoundsProviderSubsystem::GetCachedComponentActorOrientedBounds() const
```

Границы Ctags · строки 449–452

```
451 Возвращает CachedComponentActorOrientedBounds
```

<a id="sym-831056"></a>

## UAvaBoundsProviderSubsystem::GetCachedActorLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 454 · function

```
const TMap<TWeakObjectPtr<AActor>,FBox> & UAvaBoundsProviderSubsystem::GetCachedActorLocalBounds() const
```

Границы Ctags · строки 454–457

```
456 Возвращает CachedActorLocalBounds
```

<a id="sym-831057"></a>

## UAvaBoundsProviderSubsystem::GetCachedActorOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 459 · function

```
const TMap<TWeakObjectPtr<AActor>,FOrientedBox> & UAvaBoundsProviderSubsystem::GetCachedActorOrientedBounds() const
```

Границы Ctags · строки 459–462

```
461 Возвращает CachedActorOrientedBounds
```

<a id="sym-831058"></a>

## UAvaBoundsProviderSubsystem::GetCachedActorAndChildrenLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 464 · function

```
const TMap<TWeakObjectPtr<AActor>,FBox> & UAvaBoundsProviderSubsystem::GetCachedActorAndChildrenLocalBounds() const
```

Границы Ctags · строки 464–467

```
466 Возвращает CachedActorAndChildrenLocalBounds
```

<a id="sym-831059"></a>

## UAvaBoundsProviderSubsystem::GetCachedActorAndChildrenOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 469 · function

```
const TMap<TWeakObjectPtr<AActor>,FOrientedBox> & UAvaBoundsProviderSubsystem::GetCachedActorAndChildrenOrientedBounds() const
```

Границы Ctags · строки 469–472

```
471 Возвращает CachedActorAndChildrenOrientedBounds
```

<a id="sym-831060"></a>

## UAvaBoundsProviderSubsystem::GetSelectionBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 474 · function

```
FBox UAvaBoundsProviderSubsystem::GetSelectionBounds(bool bInIncludeChildrenOfSelectedActors)
```

AST · строки 474–579

```
476 Если (bInIncludeChildrenOfSelectedActors)
478   Если (CachedSelectionWithChildrenBounds.IsValid)
480     Возвращает CachedSelectionWithChildrenBounds
483 Иначе
485   Если (CachedSelectionBounds.IsValid)
487     Возвращает CachedSelectionBounds
491 Объявляет — UAvaSelectionProviderSubsystem* SelectionProvider = UAvaSelectionProviderSubsystem::Get(this, /* bInGenerateErrors */ true);
493 Если (!SelectionProvider)
495   Возвращает FBox(EForceInit::ForceInit)
498 Объявляет — TConstArrayView<TWeakObjectPtr<AActor>> SelectedActors = SelectionProvider->GetSelectedActors();
500 Если (SelectedActors.IsEmpty())
502   Возвращает FBox(EForceInit::ForceInit)
506 Если (SelectedActors.Num() == 1 && !bInIncludeChildrenOfSelectedActors)
508   Объявляет — AActor* OnlyActor = SelectedActors[0].Get();
510   Если (!OnlyActor)
512     Возвращает FBox(EForceInit::ForceInit)
515   Объявляет — FBox LocalBounds = bInIncludeChildrenOfSelectedActors ? GetActorAndChildrenLocalBounds(OnlyActor) : GetActorLocalBounds(OnlyActor);
519   Если (!LocalBounds.IsValid)
521     Возвращает LocalBounds
525   Объявляет — const FVector ActorScale = OnlyActor->GetActorScale3D();
526   Обновляет LocalBounds.Min операцией *= с ActorScale
527   Обновляет LocalBounds.Max операцией *= с ActorScale
529   Возвращает LocalBounds
532 Объявляет — FBox Bounds(EForceInit::ForceInit);
533 Объявляет — bool bIsFirstActor = true;
534 Объявляет — FTransform InverseFirstActorTransform;
536 Перебор — for (const TWeakObjectPtr<AActor>& ActorWeak : SelectedActors)
538   Если (AActor* Actor = ActorWeak.Get())
540     Если (bIsFirstActor)
542       Записывает в InverseFirstActorTransform значение FTransform( Actor->GetActorRotation(), Actor->GetActorLocation(), FVector::OneVector ).Inverse()
548       Записывает в bIsFirstActor значение false
551     Объявляет — FOrientedBox OrientedBounds;
552     Объявляет — const bool bValidBounds = bInIncludeChildrenOfSelectedActors ? GetActorAndChildrenOrientedBounds(Actor, OrientedBounds) : GetActorOrientedBounds(Actor, OrientedBounds);
556     Если (bValidBounds)
558       Объявляет — FVector Vertices[8];
559       Вызывает OrientedBounds.CalcVertices(Vertices)
561       Перебор — for (const FVector& Vertex : Vertices)
563         Обновляет Bounds операцией += с InverseFirstActorTransform.TransformPositionNoScale(Vertex)
569 Если (bInIncludeChildrenOfSelectedActors)
571   Записывает в CachedSelectionWithChildrenBounds значение Bounds
573 Иначе
575   Записывает в CachedSelectionBounds значение Bounds
578 Возвращает Bounds
```

<a id="sym-831061"></a>

## UAvaBoundsProviderSubsystem::GetSelectionOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 581 · function

```
bool UAvaBoundsProviderSubsystem::GetSelectionOrientedBounds(bool bInIncludeChildrenOfSelectedActors,FOrientedBox & OutOrientedBounds)
```

AST · строки 581–625

```
583 Объявляет — UAvaSelectionProviderSubsystem* SelectionProvider = UAvaSelectionProviderSubsystem::Get(this, /* bInGenerateErrors */ true);
585 Если (!SelectionProvider)
587   Возвращает false
590 Объявляет — TConstArrayView<TWeakObjectPtr<AActor>> SelectedActors = SelectionProvider->GetSelectedActors();
592 Если (SelectedActors.IsEmpty())
594   Возвращает false
597 Объявляет — const FBox SelectionAxisBounds = GetSelectionBounds(bInIncludeChildrenOfSelectedActors);
599 Если (!SelectionAxisBounds.IsValid)
601   Возвращает false
604 Объявляет — bool bFoundActor = false;
605 Объявляет — FTransform FirstActorTransform;
607 Перебор — for (const TWeakObjectPtr<AActor>& ActorWeak : SelectedActors)
609   Если (AActor* Actor = ActorWeak.Get())
611     Записывает в FirstActorTransform значение Actor->GetActorTransform()
612     Записывает в bFoundActor значение true
613     Выходит из ближайшего цикла или switch — break;
617 Если (!bFoundActor)
619   Возвращает false
622 Записывает в OutOrientedBounds значение UE::AvaEditorCore::Private::MakeOrientedBox(SelectionAxisBounds, FirstActorTransform)
624 Возвращает true
```

<a id="sym-831062"></a>

## UAvaBoundsProviderSubsystem::IsTickableWhenPaused

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 627 · function

```
bool UAvaBoundsProviderSubsystem::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 627–630

```
629 Возвращает true
```

<a id="sym-831063"></a>

## UAvaBoundsProviderSubsystem::IsTickableInEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 632 · function

```
bool UAvaBoundsProviderSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 632–635

```
634 Возвращает true
```

<a id="sym-831064"></a>

## UAvaBoundsProviderSubsystem::GetStatId

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 637 · function

```
TStatId UAvaBoundsProviderSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UAvaBoundsProviderSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 637–640

```
639 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UAvaBoundsProviderSubsystem, STATGROUP_Tickables)
```

<a id="sym-831065"></a>

## UAvaBoundsProviderSubsystem::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Bounds/AvaBoundsProviderSubsystem.cpp, строка 642 · function

```
void UAvaBoundsProviderSubsystem::Tick(float DeltaTime)
```

AST · строки 642–647

```
644 Вызывает Super::Tick(DeltaTime)
646 Вызывает ClearCachedBounds()
```

<a id="sym-831066"></a>

## FAvaLevelEditor::FAvaLevelEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.cpp, строка 15 · function

```
FAvaLevelEditor::FAvaLevelEditor(FAvaEditorBuilder & Initializer)
```

AST · строки 15–19

```
16 Инициализирует — : FAvaEditor(Initializer) , Toolbar(MakeShared<FAvaLevelEditorToolbar>())
18 Пустое тело функции.
```

<a id="sym-831067"></a>

## FAvaLevelEditor::~FAvaLevelEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.cpp, строка 21 · function

```
FAvaLevelEditor::~FAvaLevelEditor()
```

AST · строки 21–34

```
23 Если (FLevelEditorModule* const LevelEditorModule = FAvaLevelEditorUtils::GetLevelEditorModule())
25   Вызывает LevelEditorModule->OnMapChanged().Remove(OnMapChangedHandle)
26   Вызывает LevelEditorModule->OnRegisterLayoutExtensions().Remove(OnRegisterLayoutHandle)
28   Вызывает OnMapChangedHandle.Reset()
29   Вызывает OnRegisterLayoutHandle.Reset()
32 Вызывает FWorldDelegates::OnCurrentLevelChanged.Remove(OnCurrentLevelChangedHandle)
33 Вызывает OnCurrentLevelChangedHandle.Reset()
```

<a id="sym-831068"></a>

## FAvaLevelEditor::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.cpp, строка 36 · function

```
void FAvaLevelEditor::Construct()
```

AST · строки 36–62

```
40 Объявляет — static TWeakPtr<FAvaLevelEditor> AvaLevelEditor;
41 Если (!ensureMsgf(!AvaLevelEditor.IsValid(), TEXT("Trying to construct more than one Ava Level Editor! This is not allowed")))
43   Завершает вызов без значения
46 Объявляет — const TSharedRef<FAvaLevelEditor> This = SharedThis(this);
48 Записывает в AvaLevelEditor значение This
50 Вызывает FAvaEditor::Construct()
52 Записывает в OnCurrentLevelChangedHandle значение FWorldDelegates::OnCurrentLevelChanged.AddSP(This, &FAvaLevelEditor::OnCurrentLevelChanged)
54 Вызывает Toolbar->Construct(This)
56 Если (FLevelEditorModule* const LevelEditorModule = FAvaLevelEditorUtils::GetLevelEditorModule())
58   Записывает в OnRegisterLayoutHandle значение LevelEditorModule->OnRegisterLayoutExtensions().AddSP(This, &FAvaLevelEditor::ExtendLayout)
59   Записывает в OnLevelEditorCreatedHandle значение LevelEditorModule->OnLevelEditorCreated().AddSP(This, &FAvaLevelEditor::OnLevelEditorCreated)
60   Записывает в OnMapChangedHandle значение LevelEditorModule->OnMapChanged().AddSP(This, &FAvaLevelEditor::OnMapChanged)
```

<a id="sym-831069"></a>

## FAvaLevelEditor::ExtendLayout

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.cpp, строка 64 · function

```
void FAvaLevelEditor::ExtendLayout(FLayoutExtender & InExtender)
```

AST · строки 64–70

```
66 Вызывает ForEachExtension([&InExtender](const TSharedRef<IAvaEditorExtension>& InExtension) { InExtension->ExtendLevelEditorLayout(InExtender); })
```

<a id="sym-831070"></a>

## FAvaLevelEditor::ExtendLayout::__anon4dd8c9e70102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.cpp, строка 67 · function

```
FAvaLevelEditor::ExtendLayout::__anon4dd8c9e70102(const TSharedRef<IAvaEditorExtension>& InExtension)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [&InExtender]
68 Вызывает InExtension->ExtendLevelEditorLayout(InExtender)
```

<a id="sym-831071"></a>

## FAvaLevelEditor::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.cpp, строка 72 · function

```
void FAvaLevelEditor::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 72–79

```
74 Если (FLevelEditorModule* LevelEditorModule = FAvaLevelEditorUtils::LoadLevelEditorModule())
76   Вызывает LevelEditorModule->GetGlobalLevelEditorActions()->Append(InCommandList)
78 Вызывает FAvaEditor::BindCommands(InCommandList)
```

<a id="sym-831072"></a>

## FAvaLevelEditor::OnCurrentLevelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.cpp, строка 81 · function

```
void FAvaLevelEditor::OnCurrentLevelChanged(ULevel * InNewLevel,ULevel * InOldLevel,UWorld * InWorld)
```

Передаёт управление OnSceneObjectChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает OnSceneObjectChanged()
```

<a id="sym-831073"></a>

## FAvaLevelEditor::TryOpenScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.cpp, строка 86 · function

```
void FAvaLevelEditor::TryOpenScene(EAvaEditorObjectQueryType InQueryType)
```

AST · строки 86–108

```
88 Объявляет — FLevelEditorModule* LevelEditorModule = FAvaLevelEditorUtils::LoadLevelEditorModule();
89 Если (!LevelEditorModule)
91   Завершает вызов без значения
94 Объявляет — const TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule->GetLevelEditorInstance().Pin();
95 Если (!LevelEditor.IsValid())
97   Завершает вызов без значения
101 Вызывает SetToolkitHost(LevelEditor.ToSharedRef())
104 Если (UObject* const SceneObject = GetSceneObject(InQueryType))
106   Вызывает Activate()
```

<a id="sym-831074"></a>

## FAvaLevelEditor::CreateScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.cpp, строка 110 · function

```
void FAvaLevelEditor::CreateScene()
```

AST · строки 110–116

```
112 Если (CanCreateScene())
114   Вызывает TryOpenScene(EAvaEditorObjectQueryType::CreateIfNotFound)
```

<a id="sym-831075"></a>

## FAvaLevelEditor::CanCreateScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.cpp, строка 118 · function

```
bool FAvaLevelEditor::CanCreateScene() const
```

AST · строки 118–123

```
122 Возвращает !IsValid(GetSceneObject(EAvaEditorObjectQueryType::SkipSearch))
```

<a id="sym-831076"></a>

## FAvaLevelEditor::OnMapChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.cpp, строка 125 · function

```
void FAvaLevelEditor::OnMapChanged(UWorld * InWorld,EMapChangeType InChangeType)
```

AST · строки 125–156

```
127 Выбор ветви — switch (InChangeType)
129   Ветка EMapChangeType::NewMap
130     Если (ShouldAutoActivate())
132       Вызывает TryOpenScene()
134     Выходит из ближайшего цикла или switch — break;
136   Ветка EMapChangeType::LoadMap
137     Если (ShouldAutoActivate())
139       Вызывает TryOpenScene()
140       Вызывает Load()
142     Выходит из ближайшего цикла или switch — break;
144   Ветка EMapChangeType::SaveMap
145     Вызывает Save()
146     Выходит из ближайшего цикла или switch — break;
148   Ветка EMapChangeType::TearDownWorld
149     Вызывает Deactivate()
150     Вызывает Cleanup()
151     Выходит из ближайшего цикла или switch — break;
153   Ветка default
154     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-831077"></a>

## FAvaLevelEditor::OnLevelEditorCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.cpp, строка 158 · function

```
void FAvaLevelEditor::OnLevelEditorCreated(TSharedPtr<ILevelEditor> InLevelEditor)
```

AST · строки 158–175

```
160 Если (!InLevelEditor.IsValid())
162   Завершает вызов без значения
165 Вызывает SetToolkitHost(InLevelEditor.ToSharedRef())
167 Вызывает DeactivateExtensions()
168 Вызывает UnregisterTabSpawners()
170 Если (ShouldAutoActivate())
172   Вызывает TryOpenScene()
173   Вызывает RegisterTabSpawners()
```

<a id="sym-831078"></a>

## FAvaLevelEditor::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.h, строка 15 · prototype

```
FAvaLevelEditor::UE_AVA_INHERITS(FAvaLevelEditor,FAvaEditor)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-831079"></a>

## FAvaLevelEditor::FAvaLevelEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.h, строка 17 · prototype

```
FAvaLevelEditor::FAvaLevelEditor(FAvaEditorBuilder & Initializer)
```

[Разбор связанной реализации](symbols-0832.md#sym-831066)

<a id="sym-831080"></a>

## FAvaLevelEditor::CreateScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.h, строка 21 · prototype

```
void FAvaLevelEditor::CreateScene()
```

[Разбор связанной реализации](symbols-0832.md#sym-831074)

<a id="sym-831081"></a>

## FAvaLevelEditor::CanCreateScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.h, строка 23 · prototype

```
bool FAvaLevelEditor::CanCreateScene() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831075)

<a id="sym-831082"></a>

## FAvaLevelEditor::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.h, строка 27 · prototype

```
void FAvaLevelEditor::Construct()
```

[Разбор связанной реализации](symbols-0832.md#sym-831068)

Комментарий исходника

```
~ Begin FAvaEditor
```

<a id="sym-831083"></a>

## FAvaLevelEditor::ExtendLayout

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.h, строка 28 · prototype

```
void FAvaLevelEditor::ExtendLayout(FLayoutExtender & InExtender)
```

[Разбор связанной реализации](symbols-0832.md#sym-831069)

<a id="sym-831084"></a>

## FAvaLevelEditor::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.h, строка 32 · prototype

```
void FAvaLevelEditor::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0832.md#sym-831071)

Комментарий исходника

```
~ Begin IAvaEditor
```

<a id="sym-831085"></a>

## FAvaLevelEditor::OnCurrentLevelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.h, строка 36 · prototype

```
void FAvaLevelEditor::OnCurrentLevelChanged(ULevel * InNewLevel,ULevel * InOldLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0832.md#sym-831072)

<a id="sym-831086"></a>

## FAvaLevelEditor::TryOpenScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.h, строка 38 · prototype

```
void FAvaLevelEditor::TryOpenScene(EAvaEditorObjectQueryType InQueryType=EAvaEditorObjectQueryType::SearchOnly)
```

[Разбор связанной реализации](symbols-0832.md#sym-831073)

<a id="sym-831087"></a>

## FAvaLevelEditor::OnMapChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.h, строка 40 · prototype

```
void FAvaLevelEditor::OnMapChanged(UWorld * InWorld,EMapChangeType InChangeType)
```

[Разбор связанной реализации](symbols-0832.md#sym-831076)

<a id="sym-831088"></a>

## FAvaLevelEditor::OnLevelEditorCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditor.h, строка 42 · prototype

```
void FAvaLevelEditor::OnLevelEditorCreated(TSharedPtr<ILevelEditor> InLevelEditor)
```

[Разбор связанной реализации](symbols-0832.md#sym-831077)

<a id="sym-831089"></a>

## FAvaLevelEditorBuilder::CreateEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorBuilder.cpp, строка 6 · function

```
TSharedRef<IAvaEditor> FAvaLevelEditorBuilder::CreateEditor()
```

AST · строки 6–9

```
8 Возвращает MakeShared<FAvaLevelEditor>(*this)
```

<a id="sym-831090"></a>

## FAvaLevelEditorCommands::FAvaLevelEditorCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorCommands.cpp, строка 8 · function

```
FAvaLevelEditorCommands::FAvaLevelEditorCommands()
```

AST · строки 8–14

```
9 Инициализирует — : TCommands<FAvaLevelEditorCommands>(TEXT("AvaLevelEditor") , LOCTEXT("MotionDesignLevelEditor", "Motion Design Level Editor") , NAME_None , FAvaLevelEditorStyle::Get().GetStyleSetName())
13 Пустое тело функции.
```

<a id="sym-831091"></a>

## FAvaLevelEditorCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorCommands.cpp, строка 16 · function

```
void FAvaLevelEditorCommands::RegisterCommands()
```

AST · строки 16–35

```
18 Вызывает UI_COMMAND(CreateScene , "Create Scene" , "Creates a Motion Design Scene for the Level and opens the Motion Design Editor Interface" , EUserInterfaceActionType::Button , FInputChord())
24 Вызывает UI_COMMAND(ActivateScene , "Activate Scene" , "Re-opens the Motion Design Editor Interface" , EUserInterfaceActionType::Button , FInputChord())
30 Вызывает UI_COMMAND(DeactivateScene , "Deactivate Scene" , "Closes the Motion Design Editor Interface. The Motion Design Scene data is kept." , EUserInterfaceActionType::Button , FInputChord())
```

<a id="sym-831092"></a>

## FAvaLevelEditorCommands::FAvaLevelEditorCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorCommands.h, строка 10 · prototype

```
FAvaLevelEditorCommands::FAvaLevelEditorCommands()
```

[Разбор связанной реализации](symbols-0832.md#sym-831090)

<a id="sym-831093"></a>

## FAvaLevelEditorCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorCommands.h, строка 13 · prototype

```
void FAvaLevelEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0832.md#sym-831091)

Комментарий исходника

```
~ Begin TCommands
```

<a id="sym-831094"></a>

## FAvaLevelEditorStyle::FAvaLevelEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorStyle.cpp, строка 10 · function

```
FAvaLevelEditorStyle::FAvaLevelEditorStyle()
```

AST · строки 10–26

```
11 Инициализирует — : FSlateStyleSet(TEXT("AvaLevelEditor"))
13 Объявляет — const FVector2f Icon16x16(16.f, 16.f);
15 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
16 Вызывает check(Plugin.IsValid())
18 Вызывает SetContentRoot(Plugin->GetBaseDir() / TEXT("Resources"))
19 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
21 Вызывает Set("AvaLevelEditor.CreateScene", new IMAGE_BRUSH_SVG("Icons/EditorIcons/LevelEditor_CreateScene_16", Icon16x16))
22 Вызывает Set("AvaLevelEditor.ActivateScene", new IMAGE_BRUSH_SVG("Icons/EditorIcons/LevelEditor_ActivateScene_16", Icon16x16))
23 Вызывает Set("AvaLevelEditor.DeactivateScene", new IMAGE_BRUSH_SVG("Icons/EditorIcons/LevelEditor_DeactivateScene_16", Icon16x16))
25 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-831095"></a>

## FAvaLevelEditorStyle::~FAvaLevelEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorStyle.cpp, строка 28 · function

```
FAvaLevelEditorStyle::~FAvaLevelEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-831096"></a>

## FAvaLevelEditorStyle::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorStyle.h, строка 10 · function

```
FAvaLevelEditorStyle & FAvaLevelEditorStyle::Get()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FAvaLevelEditorStyle Instance;
13 Возвращает Instance
```

<a id="sym-831097"></a>

## FAvaLevelEditorStyle::FAvaLevelEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorStyle.h, строка 16 · prototype

```
FAvaLevelEditorStyle::FAvaLevelEditorStyle()
```

[Разбор связанной реализации](symbols-0832.md#sym-831094)

<a id="sym-831098"></a>

## UE::AvaEditorCore::Private::ShouldShowActivateScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorToolbar.cpp, строка 23 · function

```
bool UE::AvaEditorCore::Private::ShouldShowActivateScene(TWeakPtr<IAvaEditor> InEditorWeak)
```

AST · строки 23–27

```
25 Объявляет — TSharedPtr<IAvaEditor> Editor = InEditorWeak.Pin();
26 Возвращает Editor.IsValid() && Editor->CanActivate() && IsValid(Editor->GetSceneObject(EAvaEditorObjectQueryType::SkipSearch))
```

<a id="sym-831099"></a>

## UE::AvaEditorCore::Private::ShouldShowDeactivateScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorToolbar.cpp, строка 29 · function

```
bool UE::AvaEditorCore::Private::ShouldShowDeactivateScene(TWeakPtr<IAvaEditor> InEditorWeak)
```

AST · строки 29–33

```
31 Объявляет — TSharedPtr<IAvaEditor> Editor = InEditorWeak.Pin();
32 Возвращает Editor.IsValid() && Editor->CanDeactivate() && IsValid(Editor->GetSceneObject(EAvaEditorObjectQueryType::SkipSearch))
```

<a id="sym-831100"></a>

## UE::AvaEditorCore::Private::ActivateScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorToolbar.cpp, строка 35 · function

```
void UE::AvaEditorCore::Private::ActivateScene(TWeakPtr<IAvaEditor> InEditorWeak)
```

AST · строки 35–42

```
37 Если (TSharedPtr<IAvaEditor> Editor = InEditorWeak.Pin())
39   Вызывает Editor->SetAutoActivate(true)
40   Вызывает Editor->Activate()
```

<a id="sym-831101"></a>

## UE::AvaEditorCore::Private::DeactivateScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorToolbar.cpp, строка 44 · function

```
void UE::AvaEditorCore::Private::DeactivateScene(TWeakPtr<IAvaEditor> InEditorWeak)
```

AST · строки 44–62

```
46 Объявляет — const EAppReturnType::Type Reply = FMessageDialog::Open(EAppMsgCategory::Warning , EAppMsgType::YesNo , LOCTEXT("DeactivateSceneConfirmationDesc", "Are you sure you want to deactivate the Motion Design Interface? \n" "Note: The scene data will be kept.") , LOCTEXT("DeactivateSceneConfirmationTitle", "Deactivate Motion Design Interface"));
52 Если (Reply != EAppReturnType::Yes)
54   Завершает вызов без значения
57 Если (TSharedPtr<IAvaEditor> Editor = InEditorWeak.Pin())
59   Вызывает Editor->SetAutoActivate(false)
60   Вызывает Editor->Deactivate()
```

<a id="sym-831102"></a>

## FAvaLevelEditorToolbar::FAvaLevelEditorToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorToolbar.cpp, строка 65 · function

```
FAvaLevelEditorToolbar::FAvaLevelEditorToolbar()
```

AST · строки 65–68

```
66 Инициализирует — : CommandList(MakeShared<FUICommandList>())
67 Пустое тело функции.
```

<a id="sym-831103"></a>

## FAvaLevelEditorToolbar::~FAvaLevelEditorToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorToolbar.cpp, строка 70 · function

```
FAvaLevelEditorToolbar::~FAvaLevelEditorToolbar()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает Destroy()
```

<a id="sym-831104"></a>

## FAvaLevelEditorToolbar::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorToolbar.cpp, строка 75 · function

```
void FAvaLevelEditorToolbar::Construct(const TSharedRef<FAvaLevelEditor> & InLevelEditor)
```

AST · строки 75–80

```
77 Записывает в LevelEditorWeak значение InLevelEditor
78 Вызывает BindLevelEditorToolbarCommands(InLevelEditor)
79 Вызывает ExtendLevelEditorToolbar(InLevelEditor)
```

<a id="sym-831105"></a>

## FAvaLevelEditorToolbar::Destroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorToolbar.cpp, строка 82 · function

```
void FAvaLevelEditorToolbar::Destroy()
```

AST · строки 82–94

```
84 Объявляет — using namespace UE::AvaEditorCore;
86 Если (UObjectInitialized())
88   Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
89   Если (IsValid(ToolMenus))
91     Вызывает ToolMenus->RemoveSection(Private::LevelEditorToolbarName, Private::SceneSectionName)
```

<a id="sym-831106"></a>

## FAvaLevelEditorToolbar::BindLevelEditorToolbarCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorToolbar.cpp, строка 96 · function

```
void FAvaLevelEditorToolbar::BindLevelEditorToolbarCommands(const TSharedRef<FAvaLevelEditor> & InLevelEditor)
```

AST · строки 96–121

```
98 Объявляет — const FAvaLevelEditorCommands& AvaLevelEditorCommands = FAvaLevelEditorCommands::Get();
100 Объявляет — TWeakPtr<IAvaEditor> EditorWeak = InLevelEditor;
102 Объявляет — using namespace UE::AvaEditorCore;
104 Вызывает CommandList->MapAction(AvaLevelEditorCommands.CreateScene , FExecuteAction::CreateSP(InLevelEditor, &FAvaLevelEditor::CreateScene) , FIsActionChecked() , FCanExecuteAction() , FIsActionButtonVisible::CreateSP(InLevelEditor, &FAvaLevelEditor::CanCreateScene))
110 Вызывает CommandList->MapAction(AvaLevelEditorCommands.ActivateScene , FExecuteAction::CreateStatic(Private::ActivateScene, EditorWeak) , FIsActionChecked() , FCanExecuteAction() , FIsActionButtonVisible::CreateStatic(Private::ShouldShowActivateScene, EditorWeak))
116 Вызывает CommandList->MapAction(AvaLevelEditorCommands.DeactivateScene , FExecuteAction::CreateStatic(Private::DeactivateScene, EditorWeak) , FCanExecuteAction() , FIsActionChecked() , FIsActionButtonVisible::CreateStatic(Private::ShouldShowDeactivateScene, EditorWeak))
```

<a id="sym-831107"></a>

## FAvaLevelEditorToolbar::ExtendLevelEditorToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorToolbar.cpp, строка 123 · function

```
void FAvaLevelEditorToolbar::ExtendLevelEditorToolbar(const TSharedRef<IAvaEditor> & InLevelEditor)
```

AST · строки 123–165

```
125 Объявляет — using namespace UE::AvaEditorCore;
127 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
128 Если (!ToolMenus)
130   Завершает вызов без значения
133 Если (UToolMenu* const LevelEditorToolbar = ToolMenus->ExtendMenu(Private::LevelEditorToolbarName))
135   Объявляет — const FAvaLevelEditorCommands& AvaLevelEditorCommands = FAvaLevelEditorCommands::Get();
136   Объявляет — FToolMenuSection& Section = LevelEditorToolbar->FindOrAddSection(Private::SceneSectionName);
138   Объявляет — auto AddEntry = [this, &Section](const TSharedPtr<FUICommandInfo>& InCommand) { FToolMenuEntry& Entry = Section.AddEntry(FToolMenuEntry::InitToolBarButton(InCommand, LOCTEXT("MotionDesignScene", "Motion Design"))); Entry.SetCommandList(CommandList); Entry.StyleNameOverride = "CalloutToolbar"; };
145   Вызывает AddEntry(AvaLevelEditorCommands.CreateScene)
147   Вызывает Section.AddEntry(FToolMenuEntry::InitComboButton(TEXT("CreateSceneOptions") , FUIAction() , FNewToolMenuDelegate::CreateSPLambda(this, [this](UToolMenu* InMenu) { if (const TSharedPtr<IAvaEditor> LevelEditor = LevelEditorWeak.Pin()) { LevelEditor->ExtendCreateSceneOptions(InMenu); } }) , LOCTEXT("CreateSceneOptionsLabel", "Create Scene Options") , LOCTEXT("CreateSceneOptionsTooltip", "Options for creating a Motion Design scene") , AvaLevelEditorCommands.CreateScene->GetIcon() , /*bSimpleComboBox*/true))
162   Вызывает AddEntry(AvaLevelEditorCommands.ActivateScene)
163   Вызывает AddEntry(AvaLevelEditorCommands.DeactivateScene)
```

<a id="sym-831108"></a>

## FAvaLevelEditorToolbar::ExtendLevelEditorToolbar::__anon635b2e7a0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorToolbar.cpp, строка 139 · function

```
FAvaLevelEditorToolbar::ExtendLevelEditorToolbar::__anon635b2e7a0102(const TSharedPtr<FUICommandInfo>& InCommand)
```

Лямбда AST · строки 139–143

```
138 Захват лямбды — [this, &Section]
140 Объявляет — FToolMenuEntry& Entry = Section.AddEntry(FToolMenuEntry::InitToolBarButton(InCommand, LOCTEXT("MotionDesignScene", "Motion Design")));
141 Вызывает Entry.SetCommandList(CommandList)
142 Записывает в Entry.StyleNameOverride значение "CalloutToolbar"
```

<a id="sym-831109"></a>

## FAvaLevelEditorToolbar::ExtendLevelEditorToolbar::__anon635b2e7a0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorToolbar.cpp, строка 151 · function

```
FAvaLevelEditorToolbar::ExtendLevelEditorToolbar::__anon635b2e7a0202(UToolMenu* InMenu)
```

Лямбда AST · строки 151–156

```
150 Захват лямбды — [this]
152 Если (const TSharedPtr<IAvaEditor> LevelEditor = LevelEditorWeak.Pin())
154   Вызывает LevelEditor->ExtendCreateSceneOptions(InMenu)
```

<a id="sym-831110"></a>

## FAvaLevelEditorToolbar::FAvaLevelEditorToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorToolbar.h, строка 18 · prototype

```
FAvaLevelEditorToolbar::FAvaLevelEditorToolbar()
```

[Разбор связанной реализации](symbols-0832.md#sym-831102)

<a id="sym-831111"></a>

## FAvaLevelEditorToolbar::~FAvaLevelEditorToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorToolbar.h, строка 20 · prototype

```
FAvaLevelEditorToolbar::~FAvaLevelEditorToolbar()
```

[Разбор связанной реализации](symbols-0832.md#sym-831103)

<a id="sym-831112"></a>

## FAvaLevelEditorToolbar::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorToolbar.h, строка 22 · prototype

```
void FAvaLevelEditorToolbar::Construct(const TSharedRef<FAvaLevelEditor> & InLevelEditor)
```

[Разбор связанной реализации](symbols-0832.md#sym-831104)

<a id="sym-831113"></a>

## FAvaLevelEditorToolbar::Destroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorToolbar.h, строка 24 · prototype

```
void FAvaLevelEditorToolbar::Destroy()
```

[Разбор связанной реализации](symbols-0832.md#sym-831105)

<a id="sym-831114"></a>

## FAvaLevelEditorToolbar::BindLevelEditorToolbarCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorToolbar.h, строка 27 · prototype

```
void FAvaLevelEditorToolbar::BindLevelEditorToolbarCommands(const TSharedRef<FAvaLevelEditor> & InLevelEditor)
```

[Разбор связанной реализации](symbols-0832.md#sym-831106)

<a id="sym-831115"></a>

## FAvaLevelEditorToolbar::ExtendLevelEditorToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorToolbar.h, строка 29 · prototype

```
void FAvaLevelEditorToolbar::ExtendLevelEditorToolbar(const TSharedRef<IAvaEditor> & InLevelEditor)
```

[Разбор связанной реализации](symbols-0832.md#sym-831107)

<a id="sym-831116"></a>

## FAvaLevelEditorUtils::GetLevelEditorModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorUtils.cpp, строка 13 · function

```
FLevelEditorModule * FAvaLevelEditorUtils::GetLevelEditorModule()
```

AST · строки 13–16

```
15 Возвращает FModuleManager::Get().GetModulePtr<FLevelEditorModule>(UE::AvaEditorCore::Private::LevelEditorModuleName)
```

<a id="sym-831117"></a>

## FAvaLevelEditorUtils::LoadLevelEditorModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorUtils.cpp, строка 18 · function

```
FLevelEditorModule * FAvaLevelEditorUtils::LoadLevelEditorModule()
```

AST · строки 18–21

```
20 Возвращает FModuleManager::Get().LoadModulePtr<FLevelEditorModule>(UE::AvaEditorCore::Private::LevelEditorModuleName)
```

<a id="sym-831118"></a>

## FAvaLevelEditorUtils::GetDetailsViewNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/LevelEditor/AvaLevelEditorUtils.cpp, строка 23 · function

```
TConstArrayView<FName> FAvaLevelEditorUtils::GetDetailsViewNames()
```

AST · строки 23–33

```
25 Объявляет — static const TArray<FName> DetailsViewIds = { LevelEditorTabIds::LevelEditorSelectionDetails, LevelEditorTabIds::LevelEditorSelectionDetails2, LevelEditorTabIds::LevelEditorSelectionDetails3, LevelEditorTabIds::LevelEditorSelectionDetails4 };
32 Возвращает DetailsViewIds
```

<a id="sym-831119"></a>

## UAvaSelectionProviderSubsystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Selection/AvaSelectionProviderSubsystem.cpp, строка 11 · function

```
bool UAvaSelectionProviderSubsystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

AST · строки 11–14

```
13 Возвращает InWorldType == EWorldType::Editor || InWorldType == EWorldType::PIE
```

<a id="sym-831120"></a>

## UAvaSelectionProviderSubsystem::UpdateSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Selection/AvaSelectionProviderSubsystem.cpp, строка 16 · function

```
void UAvaSelectionProviderSubsystem::UpdateSelection(const FAvaEditorSelection & InSelection)
```

AST · строки 16–47

```
18 Объявляет — const TArray<AActor*> SelectedActors = InSelection.GetSelectedObjects<AActor>();
20 Вызывает CachedSelectedActors.Empty(SelectedActors.Num())
21 Вызывает CachedSelectedActors.Reserve(SelectedActors.Num())
23 Вызывает Algo::Transform( SelectedActors, CachedSelectedActors, [](AActor* InElement) { return InElement; } )
29 Объявляет — const TArray<UActorComponent*> SelectedComponents = InSelection.GetSelectedObjects<UActorComponent>();
31 Вызывает CachedSelectedComponents.Empty()
32 Вызывает CachedSelectedComponents.Reserve(SelectedComponents.Num())
34 Перебор — for (UActorComponent* ActorComponent : SelectedComponents)
36   Если (AActor* Actor = ActorComponent->GetOwner())
38     Если (Actor->GetRootComponent() != ActorComponent)
40       Вызывает CachedSelectedComponents.Add(ActorComponent)
46 Вызывает ClearAttachedActorCache()
```

<a id="sym-831121"></a>

## UAvaSelectionProviderSubsystem::UpdateSelection::__anon68761d2f0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Selection/AvaSelectionProviderSubsystem.cpp, строка 26 · function

```
UAvaSelectionProviderSubsystem::UpdateSelection::__anon68761d2f0102(AActor* InElement)
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — []
26 Возвращает InElement
```

<a id="sym-831122"></a>

## UAvaSelectionProviderSubsystem::ClearAttachedActorCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Selection/AvaSelectionProviderSubsystem.cpp, строка 49 · function

```
void UAvaSelectionProviderSubsystem::ClearAttachedActorCache()
```

AST · строки 49–53

```
51 Вызывает CachedDirectlyAttachedActors.Empty()
52 Вызывает CachedRecursivelyAttachedActors.Empty()
```

<a id="sym-831123"></a>

## UAvaSelectionProviderSubsystem::GetSelectionTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Selection/AvaSelectionProviderSubsystem.cpp, строка 55 · function

```
FTransform UAvaSelectionProviderSubsystem::GetSelectionTransform() const
```

AST · строки 55–86

```
57 Если (CachedSelectedActors.IsEmpty())
59   Возвращает FTransform::Identity
62 Объявляет — UAvaBoundsProviderSubsystem* BoundsProvider = UAvaBoundsProviderSubsystem::Get(this, /* bInGenerateErrors */ true);
64 Если (!BoundsProvider)
66   Возвращает FTransform::Identity
69 Перебор — for (const TWeakObjectPtr<AActor>& ActorWeak : CachedSelectedActors)
71   Если (AActor* Actor = ActorWeak.Get())
73     Объявляет — const FBox Bounds = BoundsProvider->GetSelectionBounds(false);
75     Если (!Bounds.IsValid)
77       Возвращает FTransform::Identity
81     Возвращает FTransform(Actor->GetActorRotation(), Actor->GetActorTransform().TransformPositionNoScale(Bounds.GetCenter()), FVector::OneVector)
85 Возвращает FTransform::Identity
```

<a id="sym-831124"></a>

## UAvaSelectionProviderSubsystem::GetAttachedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Selection/AvaSelectionProviderSubsystem.cpp, строка 88 · function

```
TConstArrayView<TWeakObjectPtr<AActor>> UAvaSelectionProviderSubsystem::GetAttachedActors(AActor * InActor,bool bInRecursive)
```

AST · строки 88–121

```
90 Объявляет — static TArray<TWeakObjectPtr<AActor>> EmptyArray;
92 Если (!IsValid(InActor))
94   Возвращает EmptyArray
97 Объявляет — TMap<TWeakObjectPtr<AActor>, TArray<TWeakObjectPtr<AActor>>>& CachedAttachedActors = bInRecursive ? CachedRecursivelyAttachedActors : CachedDirectlyAttachedActors;
101 Если (const TArray<TWeakObjectPtr<AActor>>* CachedList = CachedAttachedActors.Find(InActor))
103   Возвращает *CachedList
106 Объявляет — TArray<AActor*> Children;
107 Вызывает InActor->GetAttachedActors(Children, false, bInRecursive)
109 Объявляет — TArray<TWeakObjectPtr<AActor>> ChildrenWeak;
110 Вызывает ChildrenWeak.Reserve(Children.Num())
112 Вызывает Algo::Transform( Children, ChildrenWeak, [](AActor* InElement) { return InElement; } )
118 Вызывает CachedAttachedActors.Emplace(InActor, MoveTemp(ChildrenWeak))
120 Возвращает CachedAttachedActors[InActor]
```

<a id="sym-831125"></a>

## UAvaSelectionProviderSubsystem::GetAttachedActors::__anon68761d2f0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Selection/AvaSelectionProviderSubsystem.cpp, строка 115 · function

```
UAvaSelectionProviderSubsystem::GetAttachedActors::__anon68761d2f0202(AActor* InElement)
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — []
115 Возвращает InElement
```

<a id="sym-831126"></a>

## FAvaUserInputDialogDataTypeStruct::FAvaUserInputDialogDataTypeStruct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/DataTypes/AvaUserInputDialogDataTypeStruct.cpp, строка 9 · function

```
FAvaUserInputDialogDataTypeStruct::FAvaUserInputDialogDataTypeStruct(const FParams & InParams)
```

AST · строки 9–13

```
10 Инициализирует — : StructOnScope(MakeShared<FStructOnScope>(InParams.Struct)) , IsValidDelegate(InParams.IsValidDelegate)
12 Пустое тело функции.
```

<a id="sym-831127"></a>

## FAvaUserInputDialogDataTypeStruct::GetStructMemory

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/DataTypes/AvaUserInputDialogDataTypeStruct.cpp, строка 15 · function

```
const uint8 * FAvaUserInputDialogDataTypeStruct::GetStructMemory() const
```

Возвращает результат StructOnScope->GetStructMemory без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает StructOnScope->GetStructMemory()
```

<a id="sym-831128"></a>

## FAvaUserInputDialogDataTypeStruct::GetStruct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/DataTypes/AvaUserInputDialogDataTypeStruct.cpp, строка 20 · function

```
const UStruct * FAvaUserInputDialogDataTypeStruct::GetStruct() const
```

Возвращает результат StructOnScope->GetStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает StructOnScope->GetStruct()
```

<a id="sym-831129"></a>

## FAvaUserInputDialogDataTypeStruct::CreateInputWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/DataTypes/AvaUserInputDialogDataTypeStruct.cpp, строка 25 · function

```
TSharedRef<SWidget> FAvaUserInputDialogDataTypeStruct::CreateInputWidget()
```

AST · строки 25–53

```
27 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
29 Объявляет — FDetailsViewArgs DetailsViewArgs;
31 Записывает в DetailsViewArgs.bAllowSearch значение false
32 Записывает в DetailsViewArgs.bHideSelectionTip значение true
33 Записывает в DetailsViewArgs.bLockable значение false
34 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
35 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
36 Записывает в DetailsViewArgs.bShowOptions значение false
37 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
38 Записывает в DetailsViewArgs.bShowObjectLabel значение false
39 Записывает в DetailsViewArgs.bForceHiddenPropertyVisibility значение true
40 Записывает в DetailsViewArgs.bShowScrollBar значение false
43 Объявляет — FStructureDetailsViewArgs StructureViewArgs;
45 Записывает в StructureViewArgs.bShowObjects значение true
46 Записывает в StructureViewArgs.bShowAssets значение true
47 Записывает в StructureViewArgs.bShowClasses значение true
48 Записывает в StructureViewArgs.bShowInterfaces значение true
51 Объявляет — TSharedRef<IStructureDetailsView> DetailsView = PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructureViewArgs, StructOnScope);
52 Возвращает DetailsView->GetWidget().ToSharedRef()
```

<a id="sym-831130"></a>

## FAvaUserInputDialogDataTypeStruct::IsValueValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/DataTypes/AvaUserInputDialogDataTypeStruct.cpp, строка 55 · function

```
bool FAvaUserInputDialogDataTypeStruct::IsValueValid()
```

AST · строки 55–63

```
57 Если (IsValidDelegate.IsBound())
59   Возвращает IsValidDelegate.Execute(StructOnScope)
62 Возвращает true
```

<a id="sym-831131"></a>

## FAvaUserInputDialogTextData::FAvaUserInputDialogTextData

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/DataTypes/AvaUserInputDialogDataTypeText.cpp, строка 14 · function

```
FAvaUserInputDialogTextData::FAvaUserInputDialogTextData(const FParams & InParams)
```

AST · строки 14–20

```
15 Инициализирует — : Value(InParams.InitialValue) , bAllowMultiline(InParams.bAllowMultiline) , MaxLength(InParams.MaxLength) , OnVerifyDelegate(InParams.OnVerifyDelegate)
19 Пустое тело функции.
```

<a id="sym-831132"></a>

## FAvaUserInputDialogTextData::GetValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/DataTypes/AvaUserInputDialogDataTypeText.cpp, строка 22 · function

```
const FText & FAvaUserInputDialogTextData::GetValue() const
```

Границы Ctags · строки 22–25

```
24 Возвращает Value
```

<a id="sym-831133"></a>

## FAvaUserInputDialogTextData::CreateInputWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/DataTypes/AvaUserInputDialogDataTypeText.cpp, строка 27 · function

```
TSharedRef<SWidget> FAvaUserInputDialogTextData::CreateInputWidget()
```

AST · строки 27–77

```
29 Если (bAllowMultiline)
31   Объявляет — TSharedRef<SScrollBar> ScrollBar = SNew(SScrollBar) .Orientation(Orient_Vertical);
34   Возвращает SNew(SBox) .WidthOverride(500.f) .HeightOverride(200.f) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .BorderImage(&FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox").BackgroundImageFocused) ] + SOverlay::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(5.f) [ SNew(SMultiLineEditableText) .Text(Value) .OnTextChanged(this, &FAvaUserInputDialogTextData::OnTextChanged) .OnTextCommitted(this, &FAvaUserInputDialogTextData::OnTextCommitted) .AllowMultiLine(true) .VScrollBar(ScrollBar) ] + SHorizontalBox::Slot() .AutoWidth() [ ScrollBar ] ] ]
67 Возвращает SNew(SBox) .WidthOverride(FMath::Max(200.f, MaxLength.IsSet() ? MaxLength.GetValue() * 8.f : 200.f)) .HAlign(HAlign_Fill) [ SNew(SEditableTextBox) .Text(Value) .OnTextChanged(this, &FAvaUserInputDialogTextData::OnTextChanged) .OnTextCommitted(this, &FAvaUserInputDialogTextData::OnTextCommitted) .OnVerifyTextChanged(this, &FAvaUserInputDialogTextData::OnTextVerify) ]
```

<a id="sym-831134"></a>

## FAvaUserInputDialogTextData::OnTextChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/DataTypes/AvaUserInputDialogDataTypeText.cpp, строка 79 · function

```
void FAvaUserInputDialogTextData::OnTextChanged(const FText & InValue)
```

Выполняет присваивание Value из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–82

```
81 Записывает в Value значение InValue
```

<a id="sym-831135"></a>

## FAvaUserInputDialogTextData::OnTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/DataTypes/AvaUserInputDialogDataTypeText.cpp, строка 84 · function

```
void FAvaUserInputDialogTextData::OnTextCommitted(const FText & InValue,ETextCommit::Type InCommitType)
```

AST · строки 84–92

```
86 Записывает в Value значение InValue
88 Если (!bAllowMultiline && InCommitType == ETextCommit::OnEnter)
90   Вызывает OnUserCommit()
```

<a id="sym-831136"></a>

## FAvaUserInputDialogTextData::OnTextVerify

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/DataTypes/AvaUserInputDialogDataTypeText.cpp, строка 94 · function

```
bool FAvaUserInputDialogTextData::OnTextVerify(const FText & InValue,FText & OutErrorText)
```

AST · строки 94–108

```
96 Если (MaxLength.IsSet() && InValue.ToString().Len() > MaxLength.GetValue())
98   Записывает в OutErrorText значение LOCTEXT("InputTooLong", "Input too long")
99   Возвращает false
102 Если (OnVerifyDelegate.IsBound())
104   Возвращает OnVerifyDelegate.Execute(InValue, OutErrorText)
107 Возвращает true
```

<a id="sym-831137"></a>

## FAvaUserInputDialogTextData::IsValueValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/DataTypes/AvaUserInputDialogDataTypeText.cpp, строка 110 · function

```
bool FAvaUserInputDialogTextData::IsValueValid()
```

AST · строки 110–114

```
112 Объявляет — FText Unused;
113 Возвращает OnTextVerify(Value, Unused)
```

<a id="sym-831138"></a>

## SAvaMultiComboButton::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/SAvaMultiComboButton.cpp, строка 15 · function

```
void SAvaMultiComboButton::Construct(const FArguments & InArgs)
```

AST · строки 15–99

```
17 Вызывает check(InArgs._ComboButtonStyle)
18 Записывает в Style значение InArgs._ComboButtonStyle
20 Объявляет — const FButtonStyle* const OurButtonStyle = InArgs._ButtonStyle ? InArgs._ButtonStyle : &InArgs._ComboButtonStyle->ButtonStyle;
22 Записывает в MenuBorderBrush значение &InArgs._ComboButtonStyle->MenuBorderBrush
23 Записывает в MenuBorderPadding значение InArgs._ComboButtonStyle->MenuBorderPadding
25 Записывает в OnComboBoxOpened значение InArgs._OnComboBoxOpened
26 Записывает в ContentWidgetPtr значение InArgs._MenuContent.Widget
27 Записывает в bIsFocusable значение InArgs._IsFocusable
29 Объявляет — const bool bHasDownArrowShadow = !InArgs._ComboButtonStyle->ShadowOffset.IsZero();
31 Вызывает SMenuAnchor::Construct( SMenuAnchor::FArguments() .Placement(InArgs._MenuPlacement) .Method(InArgs._Method) .OnMenuOpenChanged(InArgs._OnMenuOpenChanged) .OnGetMenuContent(InArgs._OnGetMenuContent) .IsCollapsedByParent(InArgs._CollapseMenuOnParentFocus) [ SAssignNew(ButtonPtr, SButton ) .ButtonStyle( OurButtonStyle ) .ClickMethod( EButtonClickMethod::MouseDown ) .OnClicked(InArgs._OnButtonClicked) .ToolTipText( this, &SAvaMultiComboButton::GetFilteredToolTipText, InArgs._ToolTipText) .ContentPadding( InArgs._ContentPadding.IsSet() ? InArgs._ContentPadding : InArgs._ComboButtonStyle->ContentPadding ) .ForegroundColor( InArgs._ForegroundColor ) .ButtonColorAndOpacity( InArgs._ButtonColorAndOpacity ) .IsFocusable( InArgs._IsFocusable ) // We set the button to not be accessible as there are issues interacting with the menus that pop up e.g in SComboBox .AccessibleParams(FAccessibleWidgetData(EAccessibleBehavior::NotAccessible, EAccessibleBehavior::NotAccessible, false)) [ // Button and down arrow on the right // +-------------------+---+ // | Button Content | v | // +-------------------+---+ SAssignNew( HBox, SHorizontalBox ) + SHorizontalBox::Slot() .Expose( ButtonContentSlot ) .FillWidth( 1 ) .HAlign( InArgs._HAlign ) .VAlign( InArgs._VAlign ) [ InArgs._ButtonContent.Widget ] +SHorizontalBox::Slot() .AutoWidth() .HAlign( HAlign_Right ) .VAlign(InArgs._HasDownArrow ? (EVerticalAlignment) InArgs._ComboButtonStyle->DownArrowAlign : VAlign_Center) .Padding(InArgs._HasDownArrow ? InArgs._ComboButtonStyle->DownArrowPadding : FMargin(0)) [ SNew(SOverlay) // drop shadow + SOverlay::Slot() .VAlign(VAlign_Top) .Padding(FMargin(InArgs._ComboButtonStyle->ShadowOffset.X, InArgs._ComboButtonStyle->ShadowOffset.Y, 0, 0)) [ SAssignNew(ShadowImage, SImage) .Visibility( InArgs._HasDownArrow && bHasDownArrowShadow ? EVisibility::Visible : EVisibility::Collapsed ) .Image( &InArgs._ComboButtonStyle->DownArrowImage ) .ColorAndOpacity( InArgs._ComboButtonStyle->ShadowColorAndOpacity ) ] + SOverlay::Slot() .VAlign(VAlign_Top) [ SAssignNew(ForegroundArrowImage,SImage) .Visibility( InArgs._HasDownArrow ? EVisibility::Visible : EVisibility::Collapsed ) .Image( &InArgs._ComboButtonStyle->DownArrowImage ) // Inherit tinting from parent .ColorAndOpacity( FSlateColor::UseForeground() ) ] ] ] ] )
98 Вызывает SetMenuContent( InArgs._MenuContent.Widget )
```

<a id="sym-831139"></a>

## SAvaMultiComboButton::GetFilteredToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/SAvaMultiComboButton.cpp, строка 101 · function

```
FText SAvaMultiComboButton::GetFilteredToolTipText(TAttribute<FText> ToolTipText) const
```

AST · строки 101–109

```
103 Если (IsOpen())
105   Возвращает FText::GetEmpty()
108 Возвращает ToolTipText.Get()
```

<a id="sym-831140"></a>

## SAvaMultiComboButton::OnButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/SAvaMultiComboButton.cpp, строка 111 · function

```
FReply SAvaMultiComboButton::OnButtonClicked()
```

AST · строки 111–166

```
117 Вызывает SetIsOpen( ShouldOpenDueToClick(), false )
120 Если ( IsOpen() && OnComboBoxOpened.IsBound() )
122   Вызывает OnComboBoxOpened.Execute()
126 Объявляет — FReply ButtonClickedReply = FReply::Handled();
129 Если (!IsOpen())
131   Возвращает ButtonClickedReply
134 Объявляет — TSharedPtr<SWidget> WidgetToFocus = WidgetToFocusPtr.Pin();
136 Если (bIsFocusable)
138   Если (!WidgetToFocus.IsValid())
141     Если (WrappedContent.IsValid() && WrappedContent->GetChildren()->Num() == 1)
143       Записывает в WidgetToFocus значение WrappedContent->GetChildren()->GetChildAt(0)
147   Если (!WidgetToFocus.IsValid())
150     Записывает в WidgetToFocus значение MenuContent
153   Если (!WidgetToFocus.IsValid())
156     Записывает в WidgetToFocus значение ContentWidgetPtr.Pin()
160 Если (WidgetToFocus.IsValid())
162   Вызывает ButtonClickedReply.SetUserFocus(WidgetToFocus.ToSharedRef(), EFocusCause::SetDirectly)
165 Возвращает ButtonClickedReply
```

<a id="sym-831141"></a>

## SAvaMultiComboButton::OnKeyDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/SAvaMultiComboButton.cpp, строка 168 · function

```
FReply SAvaMultiComboButton::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 168–180

```
170 Объявляет — FReply Reply = FReply::Unhandled();
172 Если (FSlateApplication::Get().GetNavigationActionFromKey(InKeyEvent) == EUINavigationAction::Accept)
175   Вызывает ButtonPtr->SimulateClick()
176   Записывает в Reply значение FReply::Handled()
179 Возвращает Reply
```

<a id="sym-831142"></a>

## SAvaMultiComboButton::SetMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/SAvaMultiComboButton.cpp, строка 182 · function

```
void SAvaMultiComboButton::SetMenuContent(TSharedRef<SWidget> InContent)
```

AST · строки 182–191

```
184 Записывает в WrappedContent значение MenuContent = SNew(SBorder) .BorderImage(MenuBorderBrush) .Padding(MenuBorderPadding) [ InContent ]
```

<a id="sym-831143"></a>

## SAvaMultiComboButton::SetOnGetMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/SAvaMultiComboButton.cpp, строка 193 · function

```
void SAvaMultiComboButton::SetOnGetMenuContent(FOnGetContent InOnGetMenuContent)
```

Выполняет присваивание OnGetMenuContent из InOnGetMenuContent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–196

```
195 Записывает в OnGetMenuContent значение InOnGetMenuContent
```

<a id="sym-831144"></a>

## SAvaMultiComboButton::SetButtonContentPadding

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/SAvaMultiComboButton.cpp, строка 198 · function

```
void SAvaMultiComboButton::SetButtonContentPadding(FMargin InPadding)
```

AST · строки 198–202

```
200 Вызывает check(ButtonPtr)
201 Вызывает ButtonPtr->SetContentPadding(InPadding)
```

<a id="sym-831145"></a>

## SAvaMultiComboButton::SetHasDownArrow

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/SAvaMultiComboButton.cpp, строка 204 · function

```
void SAvaMultiComboButton::SetHasDownArrow(bool InHasArrowDown)
```

AST · строки 204–216

```
206 Объявляет — const bool bHasDownArrowShadow = !Style->ShadowOffset.IsZero();
208 Вызывает check(HBox && HBox->NumSlots() >= 2)
209 Вызывает HBox->GetSlot(1).SetVerticalAlignment(InHasArrowDown ? (EVerticalAlignment)Style->DownArrowAlign : VAlign_Center)
210 Вызывает HBox->GetSlot(1).SetPadding(InHasArrowDown ? Style->DownArrowPadding : FMargin(0))
212 Вызывает check(ForegroundArrowImage)
213 Вызывает ForegroundArrowImage->SetVisibility(InHasArrowDown ? EVisibility::Visible : EVisibility::Collapsed)
214 Вызывает check(ShadowImage)
215 Вызывает ShadowImage->SetVisibility(InHasArrowDown && bHasDownArrowShadow ? EVisibility::Visible : EVisibility::Collapsed)
```

<a id="sym-831146"></a>

## SAvaMultiComboButton::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/SAvaMultiComboButton.cpp, строка 218 · function

```
FReply SAvaMultiComboButton::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 218–226

```
220 Если (InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
222   Возвращает OnButtonClicked()
225 Возвращает SMenuAnchor::OnMouseButtonDown(InGeometry, InMouseEvent)
```

<a id="sym-831147"></a>

## SAvaUserInputDialog::CreateModalDialog

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/SAvaUserInputDialog.cpp, строка 12 · function

```
bool SAvaUserInputDialog::CreateModalDialog(const TSharedRef<FAvaUserInputDialogDataTypeBase> & InInputType,const TSharedPtr<SWidget> & InParent,const TOptional<FText> & InPrompt,const TOptional<FText> & InTitle)
```

AST · строки 12–43

```
15 Объявляет — static const FText DefaultPrompt = LOCTEXT("DefaultPrompt", "Value requested:");
16 Объявляет — static const FText DefaultTitle = LOCTEXT("DefaultTitle", "User Input Required");
18 Объявляет — const FText Prompt = InPrompt.IsSet() && !InPrompt.GetValue().IsEmpty() ? InPrompt.GetValue() : DefaultPrompt;
22 Объявляет — const FText Title = InTitle.IsSet() && !InTitle.GetValue().IsEmpty() ? InTitle.GetValue() : DefaultTitle;
26 Объявляет — TSharedPtr<SWindow> ParentWindow = InParent.IsValid() ? FSlateApplication::Get().FindWidgetWindow(InParent.ToSharedRef()) : nullptr;
28 Объявляет — TSharedRef<SAvaUserInputDialog> InputDialog = SNew(SAvaUserInputDialog, InInputType) .Prompt(Prompt);
31 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .SizingRule(ESizingRule::Autosized) .SupportsMinimize(false) .SupportsMaximize(false) .Title(Title) [ InputDialog ];
40 Вызывает FSlateApplication::Get().AddModalWindow(Window, InParent, /* Slow Task */ false)
42 Возвращает InputDialog->WasAccepted()
```

<a id="sym-831148"></a>

## SAvaUserInputDialog::PrivateRegisterAttributes

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/SAvaUserInputDialog.cpp, строка 45 · function

```
void SAvaUserInputDialog::PrivateRegisterAttributes(struct FSlateAttributeDescriptor::FInitializer & InInitializer)
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-831149"></a>

## SAvaUserInputDialog::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/SAvaUserInputDialog.cpp, строка 49 · function

```
void SAvaUserInputDialog::Construct(const FArguments & InArgs,const TSharedRef<FAvaUserInputDialogDataTypeBase> & InInputType)
```

AST · строки 49–99

```
51 Записывает в InputType значение InInputType
52 Вызывает InputType->OnCommit.BindSP(this, &SAvaUserInputDialog::OnUserCommit)
54 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(15.f) .AutoHeight() [ SNew(STextBlock) .Text(InArgs._Prompt) ] + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(15.f, 0.f, 15.f, 15.f) .AutoHeight() [ InputType->CreateInputWidget() ] + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(15.f, 0.f, 15.f, 15.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 5.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("Accept", "Accept")) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .OnClicked(this, &SAvaUserInputDialog::OnAcceptClicked) .IsEnabled(this, &SAvaUserInputDialog::GetAcceptedEnabled) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 0.f, 0.f, 0.f) [ SNew(SButton) .Text(LOCTEXT("Cancel", "Cancel")) .ButtonStyle(FAppStyle::Get(), "Button") .OnClicked(this, &SAvaUserInputDialog::OnCancelClicked) ] ] ]
```

<a id="sym-831150"></a>

## SAvaUserInputDialog::GetInputType

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/SAvaUserInputDialog.cpp, строка 101 · function

```
TSharedPtr<FAvaUserInputDialogDataTypeBase> SAvaUserInputDialog::GetInputType() const
```

AST · строки 101–104

```
103 Возвращает InputType
```

<a id="sym-831151"></a>

## SAvaUserInputDialog::WasAccepted

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/SAvaUserInputDialog.cpp, строка 106 · function

```
bool SAvaUserInputDialog::WasAccepted() const
```

AST · строки 106–109

```
108 Возвращает bAccepted
```

<a id="sym-831152"></a>

## SAvaUserInputDialog::OnAcceptClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/SAvaUserInputDialog.cpp, строка 111 · function

```
FReply SAvaUserInputDialog::OnAcceptClicked()
```

AST · строки 111–123

```
113 Если (!InputType.IsValid())
115   Вызывает Close(/* Accepted */ false)
117 Иначе
117   Если (InputType->IsValueValid())
119     Вызывает Close(/* Accepted */ true)
122 Возвращает FReply::Handled()
```

<a id="sym-831153"></a>

## SAvaUserInputDialog::GetAcceptedEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/SAvaUserInputDialog.cpp, строка 125 · function

```
bool SAvaUserInputDialog::GetAcceptedEnabled() const
```

AST · строки 125–128

```
127 Возвращает !InputType.IsValid() || InputType->IsValueValid()
```

<a id="sym-831154"></a>

## SAvaUserInputDialog::OnCancelClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/SAvaUserInputDialog.cpp, строка 130 · function

```
FReply SAvaUserInputDialog::OnCancelClicked()
```

AST · строки 130–135

```
132 Вызывает Close(/* Accepted */ false)
134 Возвращает FReply::Handled()
```

<a id="sym-831155"></a>

## SAvaUserInputDialog::OnUserCommit

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/SAvaUserInputDialog.cpp, строка 137 · function

```
void SAvaUserInputDialog::OnUserCommit()
```

Передаёт управление Close с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает Close(true)
```

<a id="sym-831156"></a>

## SAvaUserInputDialog::Close

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Private/Widgets/SAvaUserInputDialog.cpp, строка 142 · function

```
void SAvaUserInputDialog::Close(bool bInAccepted)
```

AST · строки 142–152

```
144 Записывает в bAccepted значение bInAccepted
146 Объявляет — TSharedPtr<SWindow> CurrentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
148 Если (CurrentWindow.IsValid())
150   Вызывает CurrentWindow->RequestDestroyWindow()
```

<a id="sym-831157"></a>

## FAvaEditorBuilder::~FAvaEditorBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorBuilder.h, строка 32 · prototype

```
FAvaEditorBuilder::~FAvaEditorBuilder()
```

[Разбор связанной реализации](symbols-0831.md#sym-830987)

<a id="sym-831158"></a>

## FAvaEditorBuilder::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorBuilder.h, строка 35 · prototype

```
FAvaEditorBuilder::DECLARE_MULTICAST_DELEGATE_OneParam(FOnEditorBuild,FAvaEditorBuilder &)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditorBuild,FAvaEditorBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-831159"></a>

## FAvaEditorBuilder::GetIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorBuilder.h, строка 38 · prototype

```
FName FAvaEditorBuilder::GetIdentifier() const
```

[Разбор связанной реализации](symbols-0831.md#sym-830988)

<a id="sym-831160"></a>

## FAvaEditorBuilder::SetIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorBuilder.h, строка 40 · prototype

```
FAvaEditorBuilder & FAvaEditorBuilder::SetIdentifier(FName InIdentifier)
```

[Разбор связанной реализации](symbols-0831.md#sym-830989)

<a id="sym-831161"></a>

## FAvaEditorBuilder::SetProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorBuilder.h, строка 44 · function

```
FAvaEditorBuilder & FAvaEditorBuilder::SetProvider(InArgTypes &&...InArgs)
```

Границы Ctags · строки 44–48

```
46 Записывает в Provider значение MakeShared<InProviderType>(Forward<InArgTypes>(InArgs)...)
47 Возвращает *this
```

<a id="sym-831162"></a>

## FAvaEditorBuilder::AddExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorBuilder.h, строка 52 · function

```
FAvaEditorBuilder & FAvaEditorBuilder::AddExtension(InArgTypes &&...InArgs)
```

Границы Ctags · строки 52–58

```
54 Объявляет — TSharedRef<InOverrideType> Extension = MakeShared<InOverrideType>(Forward<InArgTypes>(InArgs)...);
55 Вызывает Extensions.Add(TAvaType<InBaseType>::GetTypeId(), Extension)
56 Вызывает FAvaEditorExtensionTypeRegistry::Get().RegisterExtension(Extension)
57 Возвращает *this
```

<a id="sym-831163"></a>

## FAvaEditorBuilder::Build

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorBuilder.h, строка 61 · prototype

```
TSharedRef<IAvaEditor> FAvaEditorBuilder::Build()
```

[Разбор связанной реализации](symbols-0831.md#sym-830990)

Комментарий исходника

```
Creates the editor and initializes it and its extensions
```

<a id="sym-831164"></a>

## FAvaEditorBuilder::CreateEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorBuilder.h, строка 64 · prototype

```
TSharedRef<IAvaEditor> FAvaEditorBuilder::CreateEditor()
```

[Разбор связанной реализации](symbols-0831.md#sym-830991)

<a id="sym-831165"></a>

## UAvaEditorContext::UAvaEditorContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorContext.h, строка 17 · prototype

```
UAvaEditorContext::UAvaEditorContext()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-831166"></a>

## UAvaEditorContext::SetAvaEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorContext.h, строка 19 · function

```
void UAvaEditorContext::SetAvaEditor(const TSharedRef<IAvaEditor> & InAvaEditor)
```

Выполняет присваивание AvaEditorWeak из InAvaEditor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–19

```
19 Записывает в AvaEditorWeak значение InAvaEditor
```

<a id="sym-831167"></a>

## UAvaEditorContext::GetAvaEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorContext.h, строка 21 · function

```
TSharedPtr<IAvaEditor> UAvaEditorContext::GetAvaEditor() const
```

Возвращает результат AvaEditorWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает AvaEditorWeak.Pin()
```

<a id="sym-831168"></a>

## FAvaEditorCoreStyle::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorCoreStyle.h, строка 10 · prototype

```
FAvaEditorCoreStyle & FAvaEditorCoreStyle::Get()
```

[Разбор связанной реализации](symbols-0831.md#sym-830998)

<a id="sym-831169"></a>

## FAvaEditorCoreStyle::FAvaEditorCoreStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorCoreStyle.h, строка 12 · prototype

```
FAvaEditorCoreStyle::FAvaEditorCoreStyle()
```

[Разбор связанной реализации](symbols-0831.md#sym-830999)

<a id="sym-831170"></a>

## FAvaEditorExtensionType::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorExtensionType.h, строка 13 · function

```
bool FAvaEditorExtensionType::IsValid() const
```

AST · строки 13–16

```
15 Возвращает TypeId.IsValid() && (Startup || Shutdown)
```

<a id="sym-831171"></a>

## GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorExtensionType.h, строка 18 · function

```
uint32 GetTypeHash(const FAvaEditorExtensionType & InType)
```

Возвращает результат GetTypeHash с аргументами InType.TypeId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает GetTypeHash(InType.TypeId)
```

<a id="sym-831172"></a>

## FAvaEditorExtensionType::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorExtensionType.h, строка 23 · function

```
bool FAvaEditorExtensionType::operator ==(const FAvaEditorExtensionType & InOther) const
```

Результат определяет оператор == для левого операнда TypeId и правого операнда InOther.TypeId.

AST · строки 23–26

```
25 Возвращает TypeId == InOther.TypeId
```

<a id="sym-831173"></a>

## CAvaEditorStaticStartupProvider::Requires

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorExtensionTypeRegistry.h, строка 15 · prototype

```
decltype(T::StaticStartup ()) CAvaEditorStaticStartupProvider::Requires()
```

Реализация для этой записи пока не установлена.

<a id="sym-831174"></a>

## CAvaEditorStaticShutdownProvider::Requires

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorExtensionTypeRegistry.h, строка 22 · prototype

```
decltype(T::StaticShutdown ()) CAvaEditorStaticShutdownProvider::Requires()
```

Реализация для этой записи пока не установлена.

<a id="sym-831175"></a>

## FAvaEditorExtensionTypeRegistry::FAvaEditorExtensionTypeRegistry

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorExtensionTypeRegistry.h, строка 29 · prototype

```
FAvaEditorExtensionTypeRegistry::FAvaEditorExtensionTypeRegistry()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-831176"></a>

## FAvaEditorExtensionTypeRegistry::~FAvaEditorExtensionTypeRegistry

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorExtensionTypeRegistry.h, строка 31 · prototype

```
FAvaEditorExtensionTypeRegistry::~FAvaEditorExtensionTypeRegistry()
```

[Разбор связанной реализации](symbols-0832.md#sym-831001)

<a id="sym-831177"></a>

## FAvaEditorExtensionTypeRegistry::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorExtensionTypeRegistry.h, строка 34 · prototype

```
FAvaEditorExtensionTypeRegistry & FAvaEditorExtensionTypeRegistry::Get()
```

[Разбор связанной реализации](symbols-0832.md#sym-831002)

<a id="sym-831178"></a>

## FAvaEditorExtensionTypeRegistry::RegisterExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorExtensionTypeRegistry.h, строка 38 · function

```
void FAvaEditorExtensionTypeRegistry::RegisterExtension(const TSharedRef<InExtensionType> & InExtension)
```

AST · строки 38–58

```
40 Объявляет — FAvaEditorExtensionType ExtensionEntry;
41 Записывает в ExtensionEntry.TypeId значение TAvaType<InExtensionType>::GetTypeId()
43 Если (TModels_V<CAvaEditorStaticStartupProvider, InExtensionType>)
45   Записывает в ExtensionEntry.Startup значение &InExtensionType::StaticStartup
48 Если (TModels_V<CAvaEditorStaticShutdownProvider, InExtensionType>)
50   Записывает в ExtensionEntry.Shutdown значение &InExtensionType::StaticShutdown
54 Если (ExtensionEntry.IsValid())
56   Вызывает this->RegisterExtensionType(InExtension, MoveTemp(ExtensionEntry))
```

<a id="sym-831179"></a>

## FAvaEditorExtensionTypeRegistry::RemoveStaleEntries

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorExtensionTypeRegistry.h, строка 60 · prototype

```
void FAvaEditorExtensionTypeRegistry::RemoveStaleEntries()
```

[Разбор связанной реализации](symbols-0832.md#sym-831005)

<a id="sym-831180"></a>

## FAvaEditorExtensionTypeRegistry::RegisterExtensionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorExtensionTypeRegistry.h, строка 63 · prototype

```
void FAvaEditorExtensionTypeRegistry::RegisterExtensionType(const TSharedRef<IAvaEditorExtension> & InExtension,FAvaEditorExtensionType && InType)
```

[Разбор связанной реализации](symbols-0832.md#sym-831003)

<a id="sym-831181"></a>

## FAvaEditorExtensionTypeRegistry::Shutdown

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorExtensionTypeRegistry.h, строка 65 · prototype

```
void FAvaEditorExtensionTypeRegistry::Shutdown()
```

[Разбор связанной реализации](symbols-0832.md#sym-831004)

<a id="sym-831182"></a>

## FAvaEditorPastedActor::FAvaEditorPastedActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorPastedActor.h, строка 17 · prototype

```
FAvaEditorPastedActor::FAvaEditorPastedActor(AActor * InActor,TSoftObjectPtr<AActor> && InTemplateActor)
```

[Разбор связанной реализации](symbols-0832.md#sym-831007)

<a id="sym-831183"></a>

## FAvaEditorPastedActor::GetActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorPastedActor.h, строка 19 · prototype

```
AActor * FAvaEditorPastedActor::GetActor() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831008)

<a id="sym-831184"></a>

## FAvaEditorPastedActor::GetTemplateActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorPastedActor.h, строка 21 · prototype

```
const TSoftObjectPtr<AActor> & FAvaEditorPastedActor::GetTemplateActor() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831009)

<a id="sym-831185"></a>

## FAvaEditorPastedActor::IsDuplicate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorPastedActor.h, строка 23 · prototype

```
bool FAvaEditorPastedActor::IsDuplicate() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831010)

<a id="sym-831186"></a>

## FAvaEditorPastedActor::BuildPastedActorMap

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorPastedActor.h, строка 30 · prototype

```
TMap<FName,AActor * > FAvaEditorPastedActor::BuildPastedActorMap(TConstArrayView<FAvaEditorPastedActor> InPastedActors,bool bIncludeDuplicatedActors)
```

[Разбор связанной реализации](symbols-0832.md#sym-831011)

Комментарий исходника

```
Helper to build a map of the original actor name to its created actor on paste
@param InPastedActors the list of pasted actors to convert to the map
@param bIncludeDuplicatedActors whether to add duplicates to the actor map
```

<a id="sym-831187"></a>

## FAvaEditorPastedActor::BuildDuplicatedActorMap

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorPastedActor.h, строка 33 · prototype

```
TMap<AActor *,AActor * > FAvaEditorPastedActor::BuildDuplicatedActorMap(TConstArrayView<FAvaEditorPastedActor> InPastedActors)
```

[Разбор связанной реализации](symbols-0832.md#sym-831012)

Комментарий исходника

```
Helper to build a map of the template actor to its duplicated actor
```

<a id="sym-831188"></a>

## UAvaEditorSubsystem::~UAvaEditorSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorSubsystem.h, строка 19 · prototype

```
UAvaEditorSubsystem::~UAvaEditorSubsystem()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-831189"></a>

## UAvaEditorSubsystem::FindExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorSubsystem.h, строка 23 · function

```
TSharedPtr<InExtensionType> UAvaEditorSubsystem::FindExtension() const
```

AST · строки 23–30

```
25 Если (TSharedPtr<IAvaEditor> Editor = ActiveEditorWeak.Pin())
27   Возвращает Editor->FindExtension<InExtensionType>()
29 Возвращает nullptr
```

<a id="sym-831190"></a>

## UAvaEditorSubsystem::GetActiveEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorSubsystem.h, строка 32 · function

```
TSharedPtr<IAvaEditor> UAvaEditorSubsystem::GetActiveEditor() const
```

Возвращает результат ActiveEditorWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает ActiveEditorWeak.Pin()
```

<a id="sym-831191"></a>

## UAvaEditorSubsystem::OnEditorActivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorSubsystem.h, строка 37 · prototype

```
void UAvaEditorSubsystem::OnEditorActivated(const TSharedRef<IAvaEditor> & InAvaEditor)
```

[Разбор связанной реализации](symbols-0832.md#sym-831014)

<a id="sym-831192"></a>

## UAvaEditorSubsystem::OnEditorDeactivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorSubsystem.h, строка 38 · prototype

```
void UAvaEditorSubsystem::OnEditorDeactivated()
```

[Разбор связанной реализации](symbols-0832.md#sym-831015)

<a id="sym-831193"></a>

## UAvaEditorSubsystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorSubsystem.h, строка 44 · prototype

```
bool UAvaEditorSubsystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831013)

Комментарий исходника

```
~ Begin UWorldSubsystem
```

<a id="sym-831194"></a>

## FAvaEditorWidgetUtils::GetWidgetChildrenOfClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorWidgetUtils.h, строка 17 · prototype

```
TArray<TSharedRef<SWidget>> FAvaEditorWidgetUtils::GetWidgetChildrenOfClass(const TSharedPtr<SWidget> & InWidget,const FSlateWidgetClassData & InWidgetClass)
```

[Разбор связанной реализации](symbols-0832.md#sym-831017)

<a id="sym-831195"></a>

## FAvaEditorWidgetUtils::FindParentWidgetWithClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorWidgetUtils.h, строка 19 · prototype

```
TSharedPtr<SWidget> FAvaEditorWidgetUtils::FindParentWidgetWithClass(const TSharedPtr<SWidget> & InWidget,const FName & InWidgetClassName)
```

[Разбор связанной реализации](symbols-0832.md#sym-831018)

<a id="sym-831196"></a>

## FAvaEditorWidgetUtils::GetWidgetScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorWidgetUtils.h, строка 21 · prototype

```
FVector2f FAvaEditorWidgetUtils::GetWidgetScale(const SWidget * InWidget)
```

[Разбор связанной реализации](symbols-0832.md#sym-831019)

<a id="sym-831197"></a>

## FAvaEditorWidgetUtils::GetWidgetScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorWidgetUtils.h, строка 22 · prototype

```
FVector2f FAvaEditorWidgetUtils::GetWidgetScale(const TSharedRef<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-0832.md#sym-831020)

<a id="sym-831198"></a>

## FAvaEditorWidgetUtils::AddKeybindToTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaEditorWidgetUtils.h, строка 24 · prototype

```
FText FAvaEditorWidgetUtils::AddKeybindToTooltip(FText InDefaultTooltip,TSharedPtr<FUICommandInfo> InCommand)
```

[Разбор связанной реализации](symbols-0832.md#sym-831021)

<a id="sym-831199"></a>

## FAvaTabSpawner::FAvaTabSpawner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaTabSpawner.h, строка 17 · prototype

```
FAvaTabSpawner::FAvaTabSpawner(const TSharedRef<IAvaEditor> & InEditor,FName InTabId)
```

[Разбор связанной реализации](symbols-0832.md#sym-831022)

<a id="sym-831200"></a>

## FAvaTabSpawner::GetId

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaTabSpawner.h, строка 20 · function

```
FName FAvaTabSpawner::GetId() const
```

AST · строки 20–20

```
20 Возвращает TabId
```

<a id="sym-831201"></a>

## FAvaTabSpawner::CanSpawnTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaTabSpawner.h, строка 21 · prototype

```
bool FAvaTabSpawner::CanSpawnTab(const FSpawnTabArgs & InArgs,TWeakPtr<FTabManager> InTabManagerWeak) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831023)

<a id="sym-831202"></a>

## FAvaTabSpawner::SpawnTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaTabSpawner.h, строка 22 · prototype

```
TSharedRef<SDockTab> FAvaTabSpawner::SpawnTab(const FSpawnTabArgs & InArgs,TWeakPtr<FTabManager> InTabManagerWeak)
```

[Разбор связанной реализации](symbols-0832.md#sym-831024)

<a id="sym-831203"></a>

## FAvaTabSpawner::RegisterTabSpawner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaTabSpawner.h, строка 23 · prototype

```
FTabSpawnerEntry & FAvaTabSpawner::RegisterTabSpawner(const TSharedRef<FTabManager> & InTabManager,const TSharedPtr<FWorkspaceItem> & InWorkspaceMenu)
```

[Разбор связанной реализации](symbols-0832.md#sym-831025)

<a id="sym-831204"></a>

## FAvaTabSpawner::HasValidScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaTabSpawner.h, строка 27 · prototype

```
bool FAvaTabSpawner::HasValidScene() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831026)

<a id="sym-831205"></a>

## FAvaTabSpawner::GetNullWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/AvaTabSpawner.h, строка 29 · prototype

```
TSharedRef<SWidget> FAvaTabSpawner::GetNullWidget() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831027)

<a id="sym-831206"></a>

## UAvaBoundsProviderSubsystem::~UAvaBoundsProviderSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 23 · prototype

```
UAvaBoundsProviderSubsystem::~UAvaBoundsProviderSubsystem()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-831207"></a>

## UAvaBoundsProviderSubsystem::CacheComponentLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 27 · prototype

```
bool UAvaBoundsProviderSubsystem::CacheComponentLocalBounds(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-0832.md#sym-831030)

<a id="sym-831208"></a>

## UAvaBoundsProviderSubsystem::CacheComponentWorldOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 30 · prototype

```
bool UAvaBoundsProviderSubsystem::CacheComponentWorldOrientedBounds(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-0832.md#sym-831031)

Комментарий исходника

```
The cached oriented box of the component to the world.
```

<a id="sym-831209"></a>

## UAvaBoundsProviderSubsystem::CacheComponentActorOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 33 · prototype

```
bool UAvaBoundsProviderSubsystem::CacheComponentActorOrientedBounds(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-0832.md#sym-831032)

Комментарий исходника

```
The cached oriented box of the component to its container actor.
```

<a id="sym-831210"></a>

## UAvaBoundsProviderSubsystem::CacheActorLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 35 · prototype

```
bool UAvaBoundsProviderSubsystem::CacheActorLocalBounds(AActor * InActor)
```

[Разбор связанной реализации](symbols-0832.md#sym-831033)

<a id="sym-831211"></a>

## UAvaBoundsProviderSubsystem::CacheActorOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 36 · prototype

```
bool UAvaBoundsProviderSubsystem::CacheActorOrientedBounds(AActor * InActor)
```

[Разбор связанной реализации](symbols-0832.md#sym-831035)

<a id="sym-831212"></a>

## UAvaBoundsProviderSubsystem::CacheActorAndChildrenLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 37 · prototype

```
bool UAvaBoundsProviderSubsystem::CacheActorAndChildrenLocalBounds(AActor * InActor)
```

[Разбор связанной реализации](symbols-0832.md#sym-831036)

<a id="sym-831213"></a>

## UAvaBoundsProviderSubsystem::CacheActorAndChildrenOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 38 · prototype

```
bool UAvaBoundsProviderSubsystem::CacheActorAndChildrenOrientedBounds(AActor * InActor)
```

[Разбор связанной реализации](symbols-0832.md#sym-831037)

<a id="sym-831214"></a>

## UAvaBoundsProviderSubsystem::ClearCachedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 40 · prototype

```
void UAvaBoundsProviderSubsystem::ClearCachedBounds()
```

[Разбор связанной реализации](symbols-0832.md#sym-831038)

<a id="sym-831215"></a>

## UAvaBoundsProviderSubsystem::HasCachedComponentLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 42 · prototype

```
bool UAvaBoundsProviderSubsystem::HasCachedComponentLocalBounds(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831039)

<a id="sym-831216"></a>

## UAvaBoundsProviderSubsystem::HasCachedComponentWorldOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 43 · prototype

```
bool UAvaBoundsProviderSubsystem::HasCachedComponentWorldOrientedBounds(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831040)

<a id="sym-831217"></a>

## UAvaBoundsProviderSubsystem::HasCachedComponentActorOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 44 · prototype

```
bool UAvaBoundsProviderSubsystem::HasCachedComponentActorOrientedBounds(UPrimitiveComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831041)

<a id="sym-831218"></a>

## UAvaBoundsProviderSubsystem::HasCachedActorLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 45 · prototype

```
bool UAvaBoundsProviderSubsystem::HasCachedActorLocalBounds(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831042)

<a id="sym-831219"></a>

## UAvaBoundsProviderSubsystem::HasCachedActorOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 46 · prototype

```
bool UAvaBoundsProviderSubsystem::HasCachedActorOrientedBounds(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831043)

<a id="sym-831220"></a>

## UAvaBoundsProviderSubsystem::HasCachedActorAndChildrenLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 47 · prototype

```
bool UAvaBoundsProviderSubsystem::HasCachedActorAndChildrenLocalBounds(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831044)

<a id="sym-831221"></a>

## UAvaBoundsProviderSubsystem::HasCachedActorAndChildrenOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 48 · prototype

```
bool UAvaBoundsProviderSubsystem::HasCachedActorAndChildrenOrientedBounds(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831045)

<a id="sym-831222"></a>

## UAvaBoundsProviderSubsystem::GetComponentLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 50 · prototype

```
FBox UAvaBoundsProviderSubsystem::GetComponentLocalBounds(UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-0832.md#sym-831046)

<a id="sym-831223"></a>

## UAvaBoundsProviderSubsystem::GetComponentWorldOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 51 · prototype

```
bool UAvaBoundsProviderSubsystem::GetComponentWorldOrientedBounds(UPrimitiveComponent * InComponent,FOrientedBox & OutOrientedBounds)
```

[Разбор связанной реализации](symbols-0832.md#sym-831047)

<a id="sym-831224"></a>

## UAvaBoundsProviderSubsystem::GetComponentActorOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 52 · prototype

```
bool UAvaBoundsProviderSubsystem::GetComponentActorOrientedBounds(UPrimitiveComponent * InComponent,FOrientedBox & OutOrientedBounds)
```

[Разбор связанной реализации](symbols-0832.md#sym-831048)

<a id="sym-831225"></a>

## UAvaBoundsProviderSubsystem::GetActorLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 54 · prototype

```
FBox UAvaBoundsProviderSubsystem::GetActorLocalBounds(AActor * InActor)
```

[Разбор связанной реализации](symbols-0832.md#sym-831049)

<a id="sym-831226"></a>

## UAvaBoundsProviderSubsystem::GetActorOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 55 · prototype

```
bool UAvaBoundsProviderSubsystem::GetActorOrientedBounds(AActor * InActor,FOrientedBox & OutOrientedBounds)
```

[Разбор связанной реализации](symbols-0832.md#sym-831050)

<a id="sym-831227"></a>

## UAvaBoundsProviderSubsystem::GetActorAndChildrenLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 57 · prototype

```
FBox UAvaBoundsProviderSubsystem::GetActorAndChildrenLocalBounds(AActor * InActor)
```

[Разбор связанной реализации](symbols-0832.md#sym-831051)

<a id="sym-831228"></a>

## UAvaBoundsProviderSubsystem::GetActorAndChildrenOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 58 · prototype

```
bool UAvaBoundsProviderSubsystem::GetActorAndChildrenOrientedBounds(AActor * InActor,FOrientedBox & OutOrientedBounds)
```

[Разбор связанной реализации](symbols-0832.md#sym-831052)

<a id="sym-831229"></a>

## UAvaBoundsProviderSubsystem::GetCachedComponentLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 62 · prototype

```
const TMap<TWeakObjectPtr<UPrimitiveComponent>,FBox> & UAvaBoundsProviderSubsystem::GetCachedComponentLocalBounds() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831053)

<a id="sym-831230"></a>

## UAvaBoundsProviderSubsystem::GetCachedComponentWorldOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 63 · prototype

```
const TMap<TWeakObjectPtr<UPrimitiveComponent>,FOrientedBox> & UAvaBoundsProviderSubsystem::GetCachedComponentWorldOrientedBounds() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831054)

<a id="sym-831231"></a>

## UAvaBoundsProviderSubsystem::GetCachedComponentActorOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 64 · prototype

```
const TMap<TWeakObjectPtr<UPrimitiveComponent>,FOrientedBox> & UAvaBoundsProviderSubsystem::GetCachedComponentActorOrientedBounds() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831055)

<a id="sym-831232"></a>

## UAvaBoundsProviderSubsystem::GetCachedActorLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 65 · prototype

```
const TMap<TWeakObjectPtr<AActor>,FBox> & UAvaBoundsProviderSubsystem::GetCachedActorLocalBounds() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831056)

<a id="sym-831233"></a>

## UAvaBoundsProviderSubsystem::GetCachedActorOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 66 · prototype

```
const TMap<TWeakObjectPtr<AActor>,FOrientedBox> & UAvaBoundsProviderSubsystem::GetCachedActorOrientedBounds() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831057)

<a id="sym-831234"></a>

## UAvaBoundsProviderSubsystem::GetCachedActorAndChildrenLocalBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 67 · prototype

```
const TMap<TWeakObjectPtr<AActor>,FBox> & UAvaBoundsProviderSubsystem::GetCachedActorAndChildrenLocalBounds() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831058)

<a id="sym-831235"></a>

## UAvaBoundsProviderSubsystem::GetCachedActorAndChildrenOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 68 · prototype

```
const TMap<TWeakObjectPtr<AActor>,FOrientedBox> & UAvaBoundsProviderSubsystem::GetCachedActorAndChildrenOrientedBounds() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831059)

<a id="sym-831236"></a>

## UAvaBoundsProviderSubsystem::GetSelectionBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 74 · prototype

```
FBox UAvaBoundsProviderSubsystem::GetSelectionBounds(bool bInIncludeChildrenOfSelectedActors)
```

[Разбор связанной реализации](symbols-0832.md#sym-831060)

Комментарий исходника

```
Gets the axis-aligned, world-scaled bounds of the selected actors.
The base transform of this box is the first selected actor's location and rotation.Actor
```

<a id="sym-831237"></a>

## UAvaBoundsProviderSubsystem::GetSelectionOrientedBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 77 · prototype

```
bool UAvaBoundsProviderSubsystem::GetSelectionOrientedBounds(bool bInIncludeChildrenOfSelectedActors,FOrientedBox & OutOrientedBounds)
```

[Разбор связанной реализации](symbols-0832.md#sym-831061)

Комментарий исходника

```
Returns the oriented box representing the bounds selected actors.
```

<a id="sym-831238"></a>

## UAvaBoundsProviderSubsystem::IsTickableWhenPaused

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 80 · prototype

```
bool UAvaBoundsProviderSubsystem::IsTickableWhenPaused() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831062)

Комментарий исходника

```
~ Begin FTickableGameObject
```

<a id="sym-831239"></a>

## UAvaBoundsProviderSubsystem::IsTickableInEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 81 · prototype

```
bool UAvaBoundsProviderSubsystem::IsTickableInEditor() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831063)

<a id="sym-831240"></a>

## UAvaBoundsProviderSubsystem::GetStatId

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 82 · prototype

```
TStatId UAvaBoundsProviderSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831064)

<a id="sym-831241"></a>

## UAvaBoundsProviderSubsystem::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 86 · prototype

```
void UAvaBoundsProviderSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0832.md#sym-831065)

Комментарий исходника

```
~ Begin FTickableObjectBase
```

<a id="sym-831242"></a>

## UAvaBoundsProviderSubsystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Bounds/AvaBoundsProviderSubsystem.h, строка 104 · prototype

```
bool UAvaBoundsProviderSubsystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831029)

Комментарий исходника

```
~ Begin UWorldSubsystem
```

<a id="sym-831243"></a>

## IAvaEditor::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 38 · prototype

```
IAvaEditor::UE_AVA_INHERITS(IAvaEditor,IAvaTypeCastable)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-831244"></a>

## IAvaEditor::~IAvaEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 40 · prototype

```
IAvaEditor::~IAvaEditor()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-831245"></a>

## IAvaEditor::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 43 · function

```
void IAvaEditor::Construct()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-831246"></a>

## IAvaEditor::SetToolkitHost

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 45 · prototype

```
void IAvaEditor::SetToolkitHost(TSharedRef<IToolkitHost> InToolkitHost)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831247"></a>

## IAvaEditor::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 47 · prototype

```
void IAvaEditor::Activate(TSharedPtr<IToolkitHost> InOverrideToolkitHost=nullptr)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831248"></a>

## IAvaEditor::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 49 · prototype

```
void IAvaEditor::Deactivate()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831249"></a>

## IAvaEditor::Cleanup

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 52 · prototype

```
void IAvaEditor::Cleanup()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831250"></a>

## IAvaEditor::IsActive

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 54 · prototype

```
bool IAvaEditor::IsActive() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831251"></a>

## IAvaEditor::CanActivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 56 · prototype

```
bool IAvaEditor::CanActivate() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831252"></a>

## IAvaEditor::ShouldAutoActivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 59 · prototype

```
bool IAvaEditor::ShouldAutoActivate() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831253"></a>

## IAvaEditor::SetAutoActivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 62 · prototype

```
void IAvaEditor::SetAutoActivate(bool bInAutoActivate)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831254"></a>

## IAvaEditor::CanDeactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 64 · prototype

```
bool IAvaEditor::CanDeactivate() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831255"></a>

## IAvaEditor::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 66 · prototype

```
void IAvaEditor::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831256"></a>

## IAvaEditor::Save

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 68 · prototype

```
void IAvaEditor::Save()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831257"></a>

## IAvaEditor::Load

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 70 · prototype

```
void IAvaEditor::Load()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831258"></a>

## IAvaEditor::GetCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 72 · prototype

```
TSharedPtr<FUICommandList> IAvaEditor::GetCommandList() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831259"></a>

## IAvaEditor::GetToolkitHost

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 74 · prototype

```
TSharedPtr<IToolkitHost> IAvaEditor::GetToolkitHost() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831260"></a>

## IAvaEditor::GetTabManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 76 · prototype

```
TSharedPtr<FTabManager> IAvaEditor::GetTabManager() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831261"></a>

## IAvaEditor::GetEditorModeTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 78 · prototype

```
FEditorModeTools * IAvaEditor::GetEditorModeTools() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831262"></a>

## IAvaEditor::GetWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 80 · prototype

```
UWorld * IAvaEditor::GetWorld() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831263"></a>

## IAvaEditor::OnSceneObjectChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 82 · prototype

```
void IAvaEditor::OnSceneObjectChanged()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831264"></a>

## IAvaEditor::GetSceneObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 84 · prototype

```
UObject * IAvaEditor::GetSceneObject(EAvaEditorObjectQueryType InQueryType=EAvaEditorObjectQueryType::SearchOnly) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831265"></a>

## IAvaEditor::RegisterTabSpawners

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 86 · prototype

```
void IAvaEditor::RegisterTabSpawners()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831266"></a>

## IAvaEditor::UnregisterTabSpawners

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 88 · prototype

```
void IAvaEditor::UnregisterTabSpawners()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831267"></a>

## IAvaEditor::ExtendToolbarMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 90 · function

```
void IAvaEditor::ExtendToolbarMenu(UToolMenu * InMenu)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-831268"></a>

## IAvaEditor::ExtendCreateSceneOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 93 · function

```
void IAvaEditor::ExtendCreateSceneOptions(UToolMenu * InMenu)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-831269"></a>

## IAvaEditor::CloseTabs

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 95 · prototype

```
void IAvaEditor::CloseTabs()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831270"></a>

## IAvaEditor::DockInLayout

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 97 · prototype

```
FReply IAvaEditor::DockInLayout(FName InTabId)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831271"></a>

## IAvaEditor::GetExtensions

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 99 · prototype

```
TArray<TSharedRef<IAvaEditorExtension>> IAvaEditor::GetExtensions() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831272"></a>

## IAvaEditor::FindExtension

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 102 · function

```
TSharedPtr<InExtensionType> IAvaEditor::FindExtension() const
```

AST · строки 102–109

```
104 Если (TSharedPtr<IAvaEditorExtension> FoundExtension = this->FindExtensionImpl(TAvaType<InExtensionType>::GetTypeId()))
106   Возвращает StaticCastSharedPtr<InExtensionType>(FoundExtension)
108 Возвращает nullptr
```

<a id="sym-831273"></a>

## IAvaEditor::AddTabSpawner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 112 · function

```
void IAvaEditor::AddTabSpawner(InArgTypes &&...InArgs)
```

AST · строки 112–116

```
114 Объявляет — TSharedRef<IAvaTabSpawner> TabSpawner = MakeShared<InTabSpawnerType>(Forward<InArgTypes>(InArgs)...);
115 Вызывает this->AddTabSpawnerImpl(TabSpawner)
```

<a id="sym-831274"></a>

## IAvaEditor::OnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 118 · prototype

```
void IAvaEditor::OnSelectionChanged(UObject * InSelection)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831275"></a>

## IAvaEditor::EditCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 120 · prototype

```
bool IAvaEditor::EditCut()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831276"></a>

## IAvaEditor::EditCopy

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 122 · prototype

```
bool IAvaEditor::EditCopy()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831277"></a>

## IAvaEditor::EditPaste

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 124 · prototype

```
bool IAvaEditor::EditPaste()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831278"></a>

## IAvaEditor::EditDuplicate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 126 · prototype

```
bool IAvaEditor::EditDuplicate()
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831279"></a>

## IAvaEditor::EditDelete

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 128 · prototype

```
bool IAvaEditor::EditDelete()
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831280"></a>

## IAvaEditor::GetRootCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 131 · prototype

```
const TSharedPtr<FWorkspaceItem> & IAvaEditor::GetRootCategory() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831281"></a>

## IAvaEditor::GetOutlinerCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 134 · prototype

```
const TSharedPtr<FWorkspaceItem> & IAvaEditor::GetOutlinerCategory() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831282"></a>

## IAvaEditor::GetToolsCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 137 · prototype

```
const TSharedPtr<FWorkspaceItem> & IAvaEditor::GetToolsCategory() const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831283"></a>

## IAvaEditor::FindExtensionImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 140 · prototype

```
TSharedPtr<IAvaEditorExtension> IAvaEditor::FindExtensionImpl(FAvaTypeId InExtensionId) const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831284"></a>

## IAvaEditor::AddTabSpawnerImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditor.h, строка 142 · prototype

```
void IAvaEditor::AddTabSpawnerImpl(TSharedRef<IAvaTabSpawner> InTabSpawner)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831285"></a>

## IAvaEditorCoreModule::IsLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorCoreModule.h, строка 16 · function

```
bool IAvaEditorCoreModule::IsLoaded()
```

AST · строки 16–19

```
18 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-831286"></a>

## IAvaEditorCoreModule::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorCoreModule.h, строка 21 · function

```
IAvaEditorCoreModule & IAvaEditorCoreModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<IAvaEditorCoreModule>(ModuleName)
```

<a id="sym-831287"></a>

## IAvaEditorCoreModule::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorCoreModule.h, строка 27 · prototype

```
IAvaEditorCoreModule::DECLARE_MULTICAST_DELEGATE_OneParam(FOnExtendEditorToolbar,UToolMenu &)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExtendEditorToolbar,UToolMenu &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-831288"></a>

## IAvaEditorCoreModule::GetOnExtendEditorToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorCoreModule.h, строка 28 · prototype

```
FOnExtendEditorToolbar & IAvaEditorCoreModule::GetOnExtendEditorToolbar()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831289"></a>

## IAvaEditorExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 26 · prototype

```
IAvaEditorExtension::UE_AVA_INHERITS(IAvaEditorExtension,IAvaTypeCastable)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-831290"></a>

## IAvaEditorExtension::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 32 · function

```
void IAvaEditorExtension::Construct(const TSharedRef<IAvaEditor> & InEditor)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-831291"></a>

## IAvaEditorExtension::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 35 · function

```
void IAvaEditorExtension::Activate()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-831292"></a>

## IAvaEditorExtension::PostInvokeTabs

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 38 · function

```
void IAvaEditorExtension::PostInvokeTabs()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-831293"></a>

## IAvaEditorExtension::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 45 · function

```
void IAvaEditorExtension::Deactivate()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-831294"></a>

## IAvaEditorExtension::Cleanup

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 48 · function

```
void IAvaEditorExtension::Cleanup()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-831295"></a>

## IAvaEditorExtension::GetEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 50 · prototype

```
TSharedPtr<IAvaEditor> IAvaEditorExtension::GetEditor() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831296"></a>

## IAvaEditorExtension::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 52 · function

```
void IAvaEditorExtension::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-831297"></a>

## IAvaEditorExtension::OnSceneObjectCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 55 · function

```
void IAvaEditorExtension::OnSceneObjectCreated(UObject * InSceneObject)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-831298"></a>

## IAvaEditorExtension::OnSceneObjectChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 58 · function

```
void IAvaEditorExtension::OnSceneObjectChanged(UObject * InOldSceneObject,UObject * InNewSceneObject)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-831299"></a>

## IAvaEditorExtension::RegisterTabSpawners

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 60 · function

```
void IAvaEditorExtension::RegisterTabSpawners(const TSharedRef<IAvaEditor> & InEditor) const
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-831300"></a>

## IAvaEditorExtension::ExtendToolbarMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 63 · function

```
void IAvaEditorExtension::ExtendToolbarMenu(UToolMenu & InMenu)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-831301"></a>

## IAvaEditorExtension::ExtendLevelEditorLayout

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 66 · function

```
void IAvaEditorExtension::ExtendLevelEditorLayout(FLayoutExtender & InExtender) const
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-831302"></a>

## IAvaEditorExtension::ExtendCreateSceneOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 69 · function

```
void IAvaEditorExtension::ExtendCreateSceneOptions(UToolMenu * InMenu)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-831303"></a>

## IAvaEditorExtension::GetCategoryName

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 75 · function

```
FName IAvaEditorExtension::GetCategoryName() const
```

AST · строки 75–78

```
77 Возвращает NAME_None
```

<a id="sym-831304"></a>

## IAvaEditorExtension::ExtendSettingsCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 85 · function

```
void IAvaEditorExtension::ExtendSettingsCategory(IDetailCategoryBuilder & InCategoryBuilder)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-831305"></a>

## IAvaEditorExtension::Save

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 87 · function

```
void IAvaEditorExtension::Save()
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-831306"></a>

## IAvaEditorExtension::Load

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 89 · function

```
void IAvaEditorExtension::Load()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-831307"></a>

## IAvaEditorExtension::NotifyOnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 92 · function

```
void IAvaEditorExtension::NotifyOnSelectionChanged(const FAvaEditorSelection & InSelection)
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-831308"></a>

## IAvaEditorExtension::OnCopyActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 95 · function

```
void IAvaEditorExtension::OnCopyActors(FString & OutCopyData,TConstArrayView<AActor * > InActorsToCopy)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-831309"></a>

## IAvaEditorExtension::PrePasteActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 98 · function

```
void IAvaEditorExtension::PrePasteActors()
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-831310"></a>

## IAvaEditorExtension::PostPasteActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 101 · function

```
void IAvaEditorExtension::PostPasteActors(bool bInPasteSucceeded)
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-831311"></a>

## IAvaEditorExtension::OnPasteActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 104 · function

```
void IAvaEditorExtension::OnPasteActors(FStringView InPastedData,TConstArrayView<FAvaEditorPastedActor> InPastedActors)
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-831312"></a>

## IAvaEditorExtension::GetWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 106 · function

```
UWorld * IAvaEditorExtension::GetWorld() const
```

AST · строки 106–110

```
108 Объявляет — const TSharedPtr<IAvaEditor> Editor = GetEditor();
109 Возвращает Editor.IsValid() ? Editor->GetWorld() : nullptr
```

<a id="sym-831313"></a>

## IAvaEditorExtension::GetEditorModeTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 112 · function

```
FEditorModeTools * IAvaEditorExtension::GetEditorModeTools() const
```

AST · строки 112–116

```
114 Объявляет — const TSharedPtr<IAvaEditor> Editor = GetEditor();
115 Возвращает Editor.IsValid() ? Editor->GetEditorModeTools() : nullptr
```

<a id="sym-831314"></a>

## IAvaEditorExtension::GetSceneObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 119 · function

```
InSceneObjectType * IAvaEditorExtension::GetSceneObject() const
```

AST · строки 119–125

```
121 Объявляет — const TSharedPtr<IAvaEditor> Editor = GetEditor();
122 Возвращает Editor.IsValid() ? Cast<InSceneObjectType>(Editor->GetSceneObject(EAvaEditorObjectQueryType::SearchOnly)) : nullptr
```

<a id="sym-831315"></a>

## IAvaEditorExtension::GetToolkitHost

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 127 · function

```
TSharedPtr<IToolkitHost> IAvaEditorExtension::GetToolkitHost() const
```

AST · строки 127–131

```
129 Объявляет — const TSharedPtr<IAvaEditor> Editor = GetEditor();
130 Возвращает Editor.IsValid() ? Editor->GetToolkitHost() : nullptr
```

<a id="sym-831316"></a>

## IAvaEditorExtension::IsEditorActive

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 133 · function

```
bool IAvaEditorExtension::IsEditorActive() const
```

AST · строки 133–137

```
135 Объявляет — const TSharedPtr<IAvaEditor> Editor = GetEditor();
136 Возвращает Editor.IsValid() && Editor->IsActive()
```

<a id="sym-831317"></a>

## FAvaEditorExtension::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 143 · function

```
FAvaEditorExtension::UE_AVA_INHERITS(FAvaEditorExtension,IAvaEditorExtension)
```

Выполняет присваивание EditorWeak из InEditor. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 143–146

```
146 Записывает в EditorWeak значение InEditor
```

<a id="sym-831318"></a>

## FAvaEditorExtension::GetEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorExtension.h, строка 147 · function

```
TSharedPtr<IAvaEditor> FAvaEditorExtension::GetEditor() const
```

Возвращает результат EditorWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает EditorWeak.Pin()
```

<a id="sym-831319"></a>

## IAvaEditorProvider::~IAvaEditorProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorProvider.h, строка 16 · prototype

```
IAvaEditorProvider::~IAvaEditorProvider()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-831320"></a>

## IAvaEditorProvider::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorProvider.h, строка 19 · function

```
void IAvaEditorProvider::Construct()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-831321"></a>

## IAvaEditorProvider::GetSceneObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorProvider.h, строка 28 · prototype

```
UObject * IAvaEditorProvider::GetSceneObject(UWorld * InWorld,EAvaEditorObjectQueryType InQueryType)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831322"></a>

## IAvaEditorProvider::ShouldAutoActivateScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorProvider.h, строка 31 · function

```
bool IAvaEditorProvider::ShouldAutoActivateScene(UObject * InSceneObject) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–34

```
33 Возвращает true
```

<a id="sym-831323"></a>

## IAvaEditorProvider::SetAutoActivateScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorProvider.h, строка 37 · function

```
void IAvaEditorProvider::SetAutoActivateScene(UObject * InSceneObject,bool bInAutoActivateScene) const
```

AST · строки 37–40

```
38 Пустое тело функции.
```

<a id="sym-831324"></a>

## IAvaEditorProvider::GetActorsToEdit

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorProvider.h, строка 43 · function

```
void IAvaEditorProvider::GetActorsToEdit(TArray<AActor * > & InOutActorsToEdit) const
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-831325"></a>

## IAvaEditorProvider::OnSceneActivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorProvider.h, строка 47 · function

```
void IAvaEditorProvider::OnSceneActivated()
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-831326"></a>

## IAvaEditorProvider::OnSceneDeactivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaEditorProvider.h, строка 51 · function

```
void IAvaEditorProvider::OnSceneDeactivated()
```

AST · строки 51–53

```
52 Пустое тело функции.
```

<a id="sym-831327"></a>

## IAvaTabSpawner::~IAvaTabSpawner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaTabSpawner.h, строка 18 · prototype

```
IAvaTabSpawner::~IAvaTabSpawner()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-831328"></a>

## IAvaTabSpawner::GetId

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaTabSpawner.h, строка 20 · prototype

```
FName IAvaTabSpawner::GetId() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831329"></a>

## IAvaTabSpawner::CanSpawnTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaTabSpawner.h, строка 22 · function

```
bool IAvaTabSpawner::CanSpawnTab(const FSpawnTabArgs & InArgs,TWeakPtr<FTabManager> InTabManagerWeak) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-831330"></a>

## IAvaTabSpawner::SpawnTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaTabSpawner.h, строка 24 · prototype

```
TSharedRef<SDockTab> IAvaTabSpawner::SpawnTab(const FSpawnTabArgs & InArgs,TWeakPtr<FTabManager> InTabManagerWeak)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831331"></a>

## IAvaTabSpawner::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaTabSpawner.h, строка 26 · prototype

```
TSharedRef<SWidget> IAvaTabSpawner::CreateTabBody()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831332"></a>

## IAvaTabSpawner::RegisterTabSpawner

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/IAvaTabSpawner.h, строка 28 · prototype

```
FTabSpawnerEntry & IAvaTabSpawner::RegisterTabSpawner(const TSharedRef<FTabManager> & InTabManager,const TSharedPtr<FWorkspaceItem> & InWorkspaceMenu)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831333"></a>

## FAvaLevelEditorBuilder::CreateEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/LevelEditor/AvaLevelEditorBuilder.h, строка 11 · prototype

```
TSharedRef<IAvaEditor> FAvaLevelEditorBuilder::CreateEditor()
```

[Разбор связанной реализации](symbols-0832.md#sym-831089)

Комментарий исходника

```
~ Begin FAvaEditorBuilder
```

<a id="sym-831334"></a>

## FAvaLevelEditorUtils::GetLevelEditorModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/LevelEditor/AvaLevelEditorUtils.h, строка 14 · prototype

```
FLevelEditorModule * FAvaLevelEditorUtils::GetLevelEditorModule()
```

[Разбор связанной реализации](symbols-0832.md#sym-831116)

<a id="sym-831335"></a>

## FAvaLevelEditorUtils::LoadLevelEditorModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/LevelEditor/AvaLevelEditorUtils.h, строка 16 · prototype

```
FLevelEditorModule * FAvaLevelEditorUtils::LoadLevelEditorModule()
```

[Разбор связанной реализации](symbols-0832.md#sym-831117)

<a id="sym-831336"></a>

## FAvaLevelEditorUtils::GetDetailsViewNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/LevelEditor/AvaLevelEditorUtils.h, строка 18 · prototype

```
TConstArrayView<FName> FAvaLevelEditorUtils::GetDetailsViewNames()
```

[Разбор связанной реализации](symbols-0832.md#sym-831118)

<a id="sym-831337"></a>

## FAvaEditorSelection::FAvaEditorSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Selection/AvaEditorSelection.h, строка 29 · function

```
FAvaEditorSelection::FAvaEditorSelection(FEditorModeTools & InModeTools,UObject * InChangedSelection=nullptr)
```

AST · строки 29–33

```
30 Инициализирует — : ModeTools(InModeTools) , ChangedSelectionWeak(InChangedSelection)
32 Пустое тело функции.
```

<a id="sym-831338"></a>

## FAvaEditorSelection::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Selection/AvaEditorSelection.h, строка 39 · function

```
bool FAvaEditorSelection::IsValid() const
```

AST · строки 39–45

```
41 Возвращает !ChangedSelectionWeak.IsValid() || ChangedSelectionWeak == ModeTools.GetSelectedActors() || ChangedSelectionWeak == ModeTools.GetSelectedComponents() || ChangedSelectionWeak == ModeTools.GetSelectedObjects()
```

<a id="sym-831339"></a>

## FAvaEditorSelection::GetChangedSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Selection/AvaEditorSelection.h, строка 47 · function

```
UObject * FAvaEditorSelection::GetChangedSelection() const
```

Возвращает результат ChangedSelectionWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает ChangedSelectionWeak.Get()
```

<a id="sym-831340"></a>

## FAvaEditorSelection::GetSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Selection/AvaEditorSelection.h, строка 51 · function

```
USelection * FAvaEditorSelection::GetSelection() const
```

AST · строки 51–65

```
53 Если (TIsDerivedFrom<InObjectType, AActor>::Value)
55   Возвращает ModeTools.GetSelectedActors()
57 Иначе
57   Если (TIsDerivedFrom<InObjectType, UActorComponent>::Value)
59     Возвращает ModeTools.GetSelectedComponents()
61   Иначе
63     Возвращает ModeTools.GetSelectedObjects()
```

<a id="sym-831341"></a>

## FAvaEditorSelection::GetSelectedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Selection/AvaEditorSelection.h, строка 71 · function

```
TArray<InObjectReturnType * > FAvaEditorSelection::GetSelectedObjects() const
```

AST · строки 71–87

```
73 Объявляет — TArray<InObjectReturnType*> OutSelectedObjects;
75 Если (InSource == EAvaSelectionSource::Single)
77   Записывает в OutSelectedObjects значение GetSelectedObjects<InObjectReturnType*>(GetSelection<InObjectType>())
79 Иначе
81   Операция — static_assert(InSource == EAvaSelectionSource::All);
82   Вызывает OutSelectedObjects.Append(GetSelectedObjects<InObjectReturnType*>(GetSelection<AActor>()))
83   Вызывает OutSelectedObjects.Append(GetSelectedObjects<InObjectReturnType*>(GetSelection<UActorComponent>()))
84   Вызывает OutSelectedObjects.Append(GetSelectedObjects<InObjectReturnType*>(GetSelection<UObject>()))
86 Возвращает OutSelectedObjects
```

<a id="sym-831342"></a>

## FAvaEditorSelection::GetSelectedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Selection/AvaEditorSelection.h, строка 91 · function

```
TArray<InElementType> FAvaEditorSelection::GetSelectedObjects(USelection * InSelection) const
```

AST · строки 91–100

```
93 Если (!ensure(InSelection))
95   Возвращает TArray<InElementType>()
97 Объявляет — TArray<InElementType> OutSelectedObjects;
98 Вызывает InSelection->GetSelectedObjects(OutSelectedObjects)
99 Возвращает OutSelectedObjects
```

<a id="sym-831343"></a>

## UAvaSelectionProviderSubsystem::~UAvaSelectionProviderSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Selection/AvaSelectionProviderSubsystem.h, строка 25 · prototype

```
UAvaSelectionProviderSubsystem::~UAvaSelectionProviderSubsystem()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-831344"></a>

## UAvaSelectionProviderSubsystem::UpdateSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Selection/AvaSelectionProviderSubsystem.h, строка 27 · prototype

```
void UAvaSelectionProviderSubsystem::UpdateSelection(const FAvaEditorSelection & InSelection)
```

[Разбор связанной реализации](symbols-0832.md#sym-831120)

<a id="sym-831345"></a>

## UAvaSelectionProviderSubsystem::ClearAttachedActorCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Selection/AvaSelectionProviderSubsystem.h, строка 29 · prototype

```
void UAvaSelectionProviderSubsystem::ClearAttachedActorCache()
```

[Разбор связанной реализации](symbols-0832.md#sym-831122)

<a id="sym-831346"></a>

## UAvaSelectionProviderSubsystem::GetSelectedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Selection/AvaSelectionProviderSubsystem.h, строка 31 · function

```
TConstArrayView<TWeakObjectPtr<AActor>> UAvaSelectionProviderSubsystem::GetSelectedActors() const
```

AST · строки 31–31

```
31 Возвращает CachedSelectedActors
```

<a id="sym-831347"></a>

## UAvaSelectionProviderSubsystem::GetSelectedComponents

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Selection/AvaSelectionProviderSubsystem.h, строка 32 · function

```
TConstArrayView<TWeakObjectPtr<UActorComponent>> UAvaSelectionProviderSubsystem::GetSelectedComponents() const
```

AST · строки 32–32

```
32 Возвращает CachedSelectedComponents
```

<a id="sym-831348"></a>

## UAvaSelectionProviderSubsystem::GetSelectionTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Selection/AvaSelectionProviderSubsystem.h, строка 39 · prototype

```
FTransform UAvaSelectionProviderSubsystem::GetSelectionTransform() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831123)

Комментарий исходника

```
Location: Center of the selected actors' bounds.
Rotation: Rotation of the first actor.
Scale: 1, 1, 1
```

<a id="sym-831349"></a>

## UAvaSelectionProviderSubsystem::GetAttachedActors

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Selection/AvaSelectionProviderSubsystem.h, строка 41 · prototype

```
TConstArrayView<TWeakObjectPtr<AActor>> UAvaSelectionProviderSubsystem::GetAttachedActors(AActor * InActor,bool bInRecursive)
```

[Разбор связанной реализации](symbols-0832.md#sym-831124)

<a id="sym-831350"></a>

## UAvaSelectionProviderSubsystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Selection/AvaSelectionProviderSubsystem.h, строка 52 · prototype

```
bool UAvaSelectionProviderSubsystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831119)

Комментарий исходника

```
~ Begin UWorldSubsystem
```

<a id="sym-831351"></a>

## FAvaUserInputDialogDataTypeBase::~FAvaUserInputDialogDataTypeBase

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeBase.h, строка 15 · prototype

```
FAvaUserInputDialogDataTypeBase::~FAvaUserInputDialogDataTypeBase()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-831352"></a>

## FAvaUserInputDialogDataTypeBase::CreateInputWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeBase.h, строка 17 · prototype

```
TSharedRef<SWidget> FAvaUserInputDialogDataTypeBase::CreateInputWidget()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831353"></a>

## FAvaUserInputDialogDataTypeBase::IsValueValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeBase.h, строка 19 · function

```
bool FAvaUserInputDialogDataTypeBase::IsValueValid()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–22

```
21 Возвращает true
```

<a id="sym-831354"></a>

## FAvaUserInputDialogDataTypeBase::OnUserCommit

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeBase.h, строка 27 · function

```
void FAvaUserInputDialogDataTypeBase::OnUserCommit()
```

AST · строки 27–33

```
29 Если (IsValueValid())
31   Вызывает OnCommit.ExecuteIfBound()
```

<a id="sym-831355"></a>

## FAvaUserInputDialogNumericData::FAvaUserInputDialogNumericData

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeNumeric.h, строка 24 · function

```
FAvaUserInputDialogNumericData::FAvaUserInputDialogNumericData(const FParams & InParams)
```

AST · строки 24–29

```
25 Инициализирует — : Value(InParams.InitialValue) , MinValue(InParams.MinValue) , MaxValue(InParams.MaxValue)
28 Пустое тело функции.
```

<a id="sym-831356"></a>

## FAvaUserInputDialogNumericData::GetValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeNumeric.h, строка 31 · function

```
FNumericType FAvaUserInputDialogNumericData::GetValue() const
```

AST · строки 31–31

```
31 Возвращает Value
```

<a id="sym-831357"></a>

## FAvaUserInputDialogNumericData::CreateInputWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeNumeric.h, строка 34 · function

```
TSharedRef<SWidget> FAvaUserInputDialogNumericData::CreateInputWidget()
```

AST · строки 34–50

```
36 Возвращает SNew(SBox) .WidthOverride(200.f) .HAlign(HAlign_Fill) [ SNew(SSpinBox<FNumericType>) .Value(Value) .MinValue(MinValue) .MaxSliderValue(MinValue) .MaxValue(MaxValue) .MaxSliderValue(MaxValue) .EnableSlider(true) .OnValueChanged(this, &ThisStruct::OnValueChanged) .OnValueCommitted(this, &ThisStruct::OnValueCommitted) ]
```

<a id="sym-831358"></a>

## FAvaUserInputDialogNumericData::OnValueChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeNumeric.h, строка 58 · function

```
void FAvaUserInputDialogNumericData::OnValueChanged(FNumericType InValue)
```

Выполняет присваивание Value из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–61

```
60 Записывает в Value значение InValue
```

<a id="sym-831359"></a>

## FAvaUserInputDialogNumericData::OnValueCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeNumeric.h, строка 63 · function

```
void FAvaUserInputDialogNumericData::OnValueCommitted(FNumericType InValue,ETextCommit::Type InCommitType)
```

Выполняет присваивание Value из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в Value значение InValue
```

<a id="sym-831360"></a>

## FAvaUserInputDialogDataTypeStruct::FAvaUserInputDialogDataTypeStruct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeStruct.h, строка 21 · prototype

```
FAvaUserInputDialogDataTypeStruct::FAvaUserInputDialogDataTypeStruct(const FParams & InParams)
```

[Разбор связанной реализации](symbols-0832.md#sym-831126)

<a id="sym-831361"></a>

## FAvaUserInputDialogDataTypeStruct::~FAvaUserInputDialogDataTypeStruct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeStruct.h, строка 23 · prototype

```
FAvaUserInputDialogDataTypeStruct::~FAvaUserInputDialogDataTypeStruct()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-831362"></a>

## FAvaUserInputDialogDataTypeStruct::GetStructMemory

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeStruct.h, строка 25 · prototype

```
const uint8 * FAvaUserInputDialogDataTypeStruct::GetStructMemory() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831127)

<a id="sym-831363"></a>

## FAvaUserInputDialogDataTypeStruct::GetStruct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeStruct.h, строка 27 · prototype

```
const UStruct * FAvaUserInputDialogDataTypeStruct::GetStruct() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831128)

<a id="sym-831364"></a>

## FAvaUserInputDialogDataTypeStruct::CreateInputWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeStruct.h, строка 30 · prototype

```
TSharedRef<SWidget> FAvaUserInputDialogDataTypeStruct::CreateInputWidget()
```

[Разбор связанной реализации](symbols-0832.md#sym-831129)

Комментарий исходника

```
~ Begin FAvaUserInputDataTypeBase
```

<a id="sym-831365"></a>

## FAvaUserInputDialogDataTypeStruct::IsValueValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeStruct.h, строка 31 · prototype

```
bool FAvaUserInputDialogDataTypeStruct::IsValueValid()
```

[Разбор связанной реализации](symbols-0832.md#sym-831130)

<a id="sym-831366"></a>

## TAvaUserInputDialogDataTypeStruct::TAvaUserInputDialogDataTypeStruct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeStruct.h, строка 47 · function

```
TAvaUserInputDialogDataTypeStruct::TAvaUserInputDialogDataTypeStruct(const FParams & InParams)
```

AST · строки 47–50

```
48 Инициализирует — : FAvaUserInputDialogDataTypeStruct({TBaseStructure<InStructType>::Get(), InParams.IsValidDelegate})
49 Пустое тело функции.
```

<a id="sym-831367"></a>

## TAvaUserInputDialogDataTypeStruct::~TAvaUserInputDialogDataTypeStruct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeStruct.h, строка 52 · prototype

```
TAvaUserInputDialogDataTypeStruct::~TAvaUserInputDialogDataTypeStruct()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-831368"></a>

## TAvaUserInputDialogDataTypeStruct::GetPtr

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeStruct.h, строка 54 · function

```
const InStructType * TAvaUserInputDialogDataTypeStruct::GetPtr() const
```

AST · строки 54–62

```
56 Объявляет — const UStruct* ScriptStruct = GetStruct();
57 Если (ScriptStruct && (ScriptStruct == TBaseStructure<InStructType>::Get() || ScriptStruct->IsChildOf(TBaseStructure<InStructType>::Get())))
59   Возвращает reinterpret_cast<const InStructType*>(GetStructMemory())
61 Возвращает nullptr
```

<a id="sym-831369"></a>

## TAvaUserInputDialogDataTypeStruct::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeStruct.h, строка 64 · function

```
const InStructType & TAvaUserInputDialogDataTypeStruct::Get() const
```

Границы Ctags · строки 64–71

```
66 Объявляет — const UStruct* ScriptStruct = GetStruct();
67 Объявляет — const uint8* StructMemory = GetStructMemory();
68 Вызывает check(StructMemory)
69 Вызывает check(ScriptStruct && (ScriptStruct == TBaseStructure<InStructType>::Get() || ScriptStruct->IsChildOf(TBaseStructure<InStructType>::Get())))
70 Возвращает *reinterpret_cast<const InStructType*>(StructMemory)
```

<a id="sym-831370"></a>

## FAvaUserInputDialogTextData::FAvaUserInputDialogTextData

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeText.h, строка 22 · prototype

```
FAvaUserInputDialogTextData::FAvaUserInputDialogTextData(const FParams & InParams)
```

[Разбор связанной реализации](symbols-0832.md#sym-831131)

<a id="sym-831371"></a>

## FAvaUserInputDialogTextData::~FAvaUserInputDialogTextData

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeText.h, строка 24 · prototype

```
FAvaUserInputDialogTextData::~FAvaUserInputDialogTextData()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-831372"></a>

## FAvaUserInputDialogTextData::GetValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeText.h, строка 26 · prototype

```
const FText & FAvaUserInputDialogTextData::GetValue() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831132)

<a id="sym-831373"></a>

## FAvaUserInputDialogTextData::CreateInputWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeText.h, строка 29 · prototype

```
TSharedRef<SWidget> FAvaUserInputDialogTextData::CreateInputWidget()
```

[Разбор связанной реализации](symbols-0832.md#sym-831133)

Комментарий исходника

```
~ Begin FAvaUserInputDialogDataTypeBase
```

<a id="sym-831374"></a>

## FAvaUserInputDialogTextData::IsValueValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeText.h, строка 30 · prototype

```
bool FAvaUserInputDialogTextData::IsValueValid()
```

[Разбор связанной реализации](symbols-0832.md#sym-831137)

<a id="sym-831375"></a>

## FAvaUserInputDialogTextData::OnTextChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeText.h, строка 39 · prototype

```
void FAvaUserInputDialogTextData::OnTextChanged(const FText & InValue)
```

[Разбор связанной реализации](symbols-0832.md#sym-831134)

<a id="sym-831376"></a>

## FAvaUserInputDialogTextData::OnTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeText.h, строка 41 · prototype

```
void FAvaUserInputDialogTextData::OnTextCommitted(const FText & InValue,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0832.md#sym-831135)

<a id="sym-831377"></a>

## FAvaUserInputDialogTextData::OnTextVerify

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/DataTypes/AvaUserInputDialogDataTypeText.h, строка 43 · prototype

```
bool FAvaUserInputDialogTextData::OnTextVerify(const FText & InValue,FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0832.md#sym-831136)

<a id="sym-831378"></a>

## SAvaMultiComboButton::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaMultiComboButton.h, строка 32 · function

```
SAvaMultiComboButton::SLATE_BEGIN_ARGS(SAvaMultiComboButton)
```

AST · строки 32–46

```
33 Инициализирует — : _ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle< FComboButtonStyle >( "ComboButton" )) , _ButtonStyle(nullptr) , _ButtonContent() , _MenuContent() , _IsFocusable(true) , _HasDownArrow(true) , _ForegroundColor(FSlateColor::UseStyle()) , _ButtonColorAndOpacity(FLinearColor::White) , _MenuPlacement(MenuPlacement_ComboBox) , _HAlign(HAlign_Fill) , _VAlign(VAlign_Center) , _Method() , _CollapseMenuOnParentFocus(false)
46 Пустое тело функции.
```

<a id="sym-831379"></a>

## SAvaMultiComboButton::SLATE_STYLE_ARGUMENT

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaMultiComboButton.h, строка 48 · prototype

```
SAvaMultiComboButton::SLATE_STYLE_ARGUMENT(FComboButtonStyle,ComboButtonStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-831380"></a>

## SAvaMultiComboButton::SetOnGetMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaMultiComboButton.h, строка 89 · prototype

```
void SAvaMultiComboButton::SetOnGetMenuContent(FOnGetContent InOnGetMenuContent)
```

[Разбор связанной реализации](symbols-0832.md#sym-831143)

Комментарий исходника

```
See the OnGetMenuContent event
```

<a id="sym-831381"></a>

## SAvaMultiComboButton::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaMultiComboButton.h, строка 96 · prototype

```
void SAvaMultiComboButton::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0832.md#sym-831138)

Комментарий исходника

```
Construct the widget from a declaration

@param InArgs  The declaration from which to construct
```

<a id="sym-831382"></a>

## SAvaMultiComboButton::SetMenuContentWidgetToFocus

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaMultiComboButton.h, строка 98 · function

```
void SAvaMultiComboButton::SetMenuContentWidgetToFocus(TWeakPtr<SWidget> InWidgetToFocusPtr)
```

Выполняет присваивание WidgetToFocusPtr из InWidgetToFocusPtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–101

```
100 Записывает в WidgetToFocusPtr значение InWidgetToFocusPtr
```

<a id="sym-831383"></a>

## SAvaMultiComboButton::SetButtonContentPadding

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaMultiComboButton.h, строка 104 · prototype

```
void SAvaMultiComboButton::SetButtonContentPadding(FMargin InPadding)
```

[Разбор связанной реализации](symbols-0832.md#sym-831144)

Комментарий исходника

```
See the padding for button content.
```

<a id="sym-831384"></a>

## SAvaMultiComboButton::SetHasDownArrow

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaMultiComboButton.h, строка 107 · prototype

```
void SAvaMultiComboButton::SetHasDownArrow(bool InHasArrowDown)
```

[Разбор связанной реализации](symbols-0832.md#sym-831145)

Комментарий исходника

```
add/remove the expanding arrow.
```

<a id="sym-831385"></a>

## SAvaMultiComboButton::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaMultiComboButton.h, строка 110 · prototype

```
FReply SAvaMultiComboButton::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0832.md#sym-831146)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-831386"></a>

## SAvaMultiComboButton::OnButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaMultiComboButton.h, строка 117 · prototype

```
FReply SAvaMultiComboButton::OnButtonClicked()
```

[Разбор связанной реализации](symbols-0832.md#sym-831140)

Комментарий исходника

```
Handle the button being clicked by summoning the ComboButton.
```

<a id="sym-831387"></a>

## SAvaMultiComboButton::OnKeyDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaMultiComboButton.h, строка 118 · prototype

```
FReply SAvaMultiComboButton::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0832.md#sym-831141)

<a id="sym-831388"></a>

## SAvaMultiComboButton::GetFilteredToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaMultiComboButton.h, строка 127 · prototype

```
FText SAvaMultiComboButton::GetFilteredToolTipText(TAttribute<FText> ToolTipText) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831139)

Комментарий исходника

```
Called to query the tool tip text for this widget, but will return an empty text when the menu is already open

@param	ToolTipText	Tool tip text to display, if possible

@return	Tool tip text, or an empty text if filtered out
```

<a id="sym-831389"></a>

## SAvaUserInputDialog::CreateModalDialog

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaUserInputDialog.h, строка 13 · prototype

```
bool SAvaUserInputDialog::CreateModalDialog(const TSharedRef<FAvaUserInputDialogDataTypeBase> & InInputType,const TSharedPtr<SWidget> & InParent=nullptr,const TOptional<FText> & InPrompt=TOptional<FText> (),const TOptional<FText> & InTitle=TOptional<FText> ())
```

[Разбор связанной реализации](symbols-0832.md#sym-831147)

<a id="sym-831390"></a>

## SAvaUserInputDialog::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaUserInputDialog.h, строка 16 · function

```
SAvaUserInputDialog::SLATE_BEGIN_ARGS(SAvaUserInputDialog)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-831391"></a>

## SAvaUserInputDialog::SLATE_ARGUMENT

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaUserInputDialog.h, строка 17 · prototype

```
SAvaUserInputDialog::SLATE_ARGUMENT(FText,Prompt)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-831392"></a>

## SAvaUserInputDialog::GetInputType

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaUserInputDialog.h, строка 22 · prototype

```
TSharedPtr<FAvaUserInputDialogDataTypeBase> SAvaUserInputDialog::GetInputType() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831150)

<a id="sym-831393"></a>

## SAvaUserInputDialog::WasAccepted

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaUserInputDialog.h, строка 24 · prototype

```
bool SAvaUserInputDialog::WasAccepted() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831151)

<a id="sym-831394"></a>

## SAvaUserInputDialog::OnAcceptClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaUserInputDialog.h, строка 30 · prototype

```
FReply SAvaUserInputDialog::OnAcceptClicked()
```

[Разбор связанной реализации](symbols-0832.md#sym-831152)

<a id="sym-831395"></a>

## SAvaUserInputDialog::GetAcceptedEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaUserInputDialog.h, строка 32 · prototype

```
bool SAvaUserInputDialog::GetAcceptedEnabled() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831153)

<a id="sym-831396"></a>

## SAvaUserInputDialog::OnCancelClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaUserInputDialog.h, строка 34 · prototype

```
FReply SAvaUserInputDialog::OnCancelClicked()
```

[Разбор связанной реализации](symbols-0832.md#sym-831154)

<a id="sym-831397"></a>

## SAvaUserInputDialog::OnUserCommit

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaUserInputDialog.h, строка 36 · prototype

```
void SAvaUserInputDialog::OnUserCommit()
```

[Разбор связанной реализации](symbols-0832.md#sym-831155)

<a id="sym-831398"></a>

## SAvaUserInputDialog::Close

Plugins/VirtualProduction/Avalanche/Source/AvalancheEditorCore/Public/Widgets/SAvaUserInputDialog.h, строка 38 · prototype

```
void SAvaUserInputDialog::Close(bool bInAccepted)
```

[Разбор связанной реализации](symbols-0832.md#sym-831156)

<a id="sym-831399"></a>

## FAvalancheEffectorsModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/Private/AvalancheEffectorsModule.cpp, строка 12 · function

```
void FAvalancheEffectorsModule::StartupModule()
```

AST · строки 12–15

```
14 Вызывает UCEClonerSubsystem::OnGetSceneTreeResolver().BindStatic(&FAvalancheEffectorsModule::CreateSceneTreeResolver)
```

<a id="sym-831400"></a>

## FAvalancheEffectorsModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/Private/AvalancheEffectorsModule.cpp, строка 17 · function

```
void FAvalancheEffectorsModule::ShutdownModule()
```

AST · строки 17–20

```
19 Вызывает UCEClonerSubsystem::OnGetSceneTreeResolver().Unbind()
```

<a id="sym-831401"></a>

## FAvalancheEffectorsModule::CreateSceneTreeResolver

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/Private/AvalancheEffectorsModule.cpp, строка 22 · function

```
TSharedPtr<ICEClonerSceneTreeCustomResolver> FAvalancheEffectorsModule::CreateSceneTreeResolver(ULevel * InLevel)
```

AST · строки 22–30

```
24 Если (IsValid(InLevel))
26   Возвращает MakeShared<FAvaEffectorsSceneTreeResolver>(InLevel)
29 Возвращает nullptr
```

<a id="sym-831402"></a>

## FAvalancheEffectorsModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/Private/AvalancheEffectorsModule.h, строка 17 · prototype

```
void FAvalancheEffectorsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0832.md#sym-831399)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-831403"></a>

## FAvalancheEffectorsModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/Private/AvalancheEffectorsModule.h, строка 18 · prototype

```
void FAvalancheEffectorsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0832.md#sym-831400)

<a id="sym-831404"></a>

## FAvalancheEffectorsModule::CreateSceneTreeResolver

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/Private/AvalancheEffectorsModule.h, строка 22 · prototype

```
TSharedPtr<ICEClonerSceneTreeCustomResolver> FAvalancheEffectorsModule::CreateSceneTreeResolver(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0832.md#sym-831401)

<a id="sym-831405"></a>

## FAvaEffectorsSceneTreeResolver::FAvaEffectorsSceneTreeResolver

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/Private/AvalancheEffectorsSceneTreeResolver.cpp, строка 19 · function

```
FAvaEffectorsSceneTreeResolver::FAvaEffectorsSceneTreeResolver(ULevel * InLevel)
```

AST · строки 19–22

```
20 Инициализирует — : LevelWeak(InLevel)
21 Пустое тело функции.
```

<a id="sym-831406"></a>

## FAvaEffectorsSceneTreeResolver::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/Private/AvalancheEffectorsSceneTreeResolver.cpp, строка 24 · function

```
void FAvaEffectorsSceneTreeResolver::Activate()
```

AST · строки 24–56

```
26 Ветка препроцессора — #if WITH_EDITOR
27   Объявляет — const ULevel* Level = LevelWeak.Get();
29   Если (!Level)
31     Завершает вызов без значения
34   Объявляет — const UWorld* World = Level->GetWorld();
36   Если (!World)
38     Завершает вызов без значения
41   Если (UAvaOutlinerSubsystem* const OutlinerSubsystem = World->GetSubsystem<UAvaOutlinerSubsystem>())
43     Объявляет — UAvaOutlinerSubsystem::FActorHierarchyChanged& ActorHierarchyChanged = OutlinerSubsystem->OnActorHierarchyChanged();
45     Вызывает ActorHierarchyChanged.RemoveAll(this)
46     Вызывает ActorHierarchyChanged.AddSP(this, &FAvaEffectorsSceneTreeResolver::OnOutlinerHierarchyChanged)
48     Если (const TSharedPtr<IAvaOutliner> Outliner = OutlinerSubsystem->GetOutliner())
50       Объявляет — IAvaOutliner::FOnOutlinerLoaded& OnOutlinerLoaded = Outliner->GetOnOutlinerLoaded();
51       Вызывает OnOutlinerLoaded.RemoveAll(this)
52       Вызывает OnOutlinerLoaded.AddSP(this, &FAvaEffectorsSceneTreeResolver::OnOutlinerLoaded)
```

<a id="sym-831407"></a>

## FAvaEffectorsSceneTreeResolver::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/Private/AvalancheEffectorsSceneTreeResolver.cpp, строка 58 · function

```
void FAvaEffectorsSceneTreeResolver::Deactivate()
```

AST · строки 58–85

```
60 Ветка препроцессора — #if WITH_EDITOR
61   Объявляет — const ULevel* Level = LevelWeak.Get();
63   Если (!Level)
65     Завершает вызов без значения
68   Объявляет — const UWorld* World = Level->GetWorld();
70   Если (!World)
72     Завершает вызов без значения
75   Если (UAvaOutlinerSubsystem* const OutlinerSubsystem = World->GetSubsystem<UAvaOutlinerSubsystem>())
77     Вызывает OutlinerSubsystem->OnActorHierarchyChanged().RemoveAll(this)
79     Если (const TSharedPtr<IAvaOutliner> Outliner = OutlinerSubsystem->GetOutliner())
81       Вызывает Outliner->GetOnOutlinerLoaded().RemoveAll(this)
```

<a id="sym-831408"></a>

## FAvaEffectorsSceneTreeResolver::GetDirectChildrenActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/Private/AvalancheEffectorsSceneTreeResolver.cpp, строка 87 · function

```
bool FAvaEffectorsSceneTreeResolver::GetDirectChildrenActor(AActor * InActor,TArray<AActor * > & OutActors) const
```

AST · строки 87–121

```
89 Если (!IsValid(InActor))
91   Возвращает false
94 Объявляет — bool bIsOutlinerAttachedActors = false;
96 Ветка препроцессора — #if WITH_EDITOR
97   Если (const UWorld* const World = InActor->GetWorld())
99     Если (const UAvaOutlinerSubsystem* const OutlinerSubsystem = World->GetSubsystem<UAvaOutlinerSubsystem>())
101       Если (const TSharedPtr<IAvaOutliner> AvaOutliner = OutlinerSubsystem->GetOutliner())
103         Записывает в OutActors значение FAvaOutlinerUtils::EditorOutlinerChildActors(AvaOutliner, InActor)
104         Записывает в bIsOutlinerAttachedActors значение true
110 Если (!bIsOutlinerAttachedActors)
112   Если (const IAvaSceneInterface* SceneInterface = FAvaActorUtils::GetSceneInterfaceFromActor(InActor))
114     Объявляет — const FAvaSceneTree& SceneTree = SceneInterface->GetSceneTree();
115     Записывает в OutActors значение SceneTree.GetChildActors(InActor)
116     Записывает в bIsOutlinerAttachedActors значение true
120 Возвращает bIsOutlinerAttachedActors
```

<a id="sym-831409"></a>

## FAvaEffectorsSceneTreeResolver::OnActorHierarchyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/Private/AvalancheEffectorsSceneTreeResolver.cpp, строка 123 · function

```
FAvaEffectorsSceneTreeResolver::FOnActorHierarchyChanged::RegistrationType & FAvaEffectorsSceneTreeResolver::OnActorHierarchyChanged()
```

Границы Ctags · строки 123–126

```
125 Возвращает OnHierarchyChangedDelegate
```

<a id="sym-831410"></a>

## FAvaEffectorsSceneTreeResolver::OnOutlinerLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/Private/AvalancheEffectorsSceneTreeResolver.cpp, строка 129 · function

```
void FAvaEffectorsSceneTreeResolver::OnOutlinerLoaded()
```

Передаёт управление OnHierarchyChangedDelegate.Broadcast с аргументами /** Actor */nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает OnHierarchyChangedDelegate.Broadcast(/** Actor */nullptr)
```

<a id="sym-831411"></a>

## FAvaEffectorsSceneTreeResolver::OnOutlinerHierarchyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/Private/AvalancheEffectorsSceneTreeResolver.cpp, строка 134 · function

```
void FAvaEffectorsSceneTreeResolver::OnOutlinerHierarchyChanged(AActor * InActor,const AActor * InParent,EAvaOutlinerHierarchyChangeType InChange)
```

Передаёт управление OnHierarchyChangedDelegate.Broadcast с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает OnHierarchyChangedDelegate.Broadcast(InActor)
```

<a id="sym-831412"></a>

## FAvaEffectorsSceneTreeResolver::FAvaEffectorsSceneTreeResolver

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/Private/AvalancheEffectorsSceneTreeResolver.h, строка 16 · prototype

```
FAvaEffectorsSceneTreeResolver::FAvaEffectorsSceneTreeResolver(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0832.md#sym-831405)

<a id="sym-831413"></a>

## FAvaEffectorsSceneTreeResolver::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/Private/AvalancheEffectorsSceneTreeResolver.h, строка 19 · prototype

```
void FAvaEffectorsSceneTreeResolver::Activate()
```

[Разбор связанной реализации](symbols-0832.md#sym-831406)

Комментарий исходника

```
~ Begin ICEClonerSceneTreeCustomResolver
```

<a id="sym-831414"></a>

## FAvaEffectorsSceneTreeResolver::Deactivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/Private/AvalancheEffectorsSceneTreeResolver.h, строка 20 · prototype

```
void FAvaEffectorsSceneTreeResolver::Deactivate()
```

[Разбор связанной реализации](symbols-0832.md#sym-831407)

<a id="sym-831415"></a>

## FAvaEffectorsSceneTreeResolver::GetDirectChildrenActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/Private/AvalancheEffectorsSceneTreeResolver.h, строка 21 · prototype

```
bool FAvaEffectorsSceneTreeResolver::GetDirectChildrenActor(AActor * InActor,TArray<AActor * > & OutActors) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831408)

<a id="sym-831416"></a>

## FAvaEffectorsSceneTreeResolver::OnActorHierarchyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/Private/AvalancheEffectorsSceneTreeResolver.h, строка 22 · prototype

```
FOnActorHierarchyChanged::RegistrationType & FAvaEffectorsSceneTreeResolver::OnActorHierarchyChanged()
```

[Разбор связанной реализации](symbols-0832.md#sym-831409)

<a id="sym-831417"></a>

## FAvaEffectorsSceneTreeResolver::OnOutlinerLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/Private/AvalancheEffectorsSceneTreeResolver.h, строка 27 · prototype

```
void FAvaEffectorsSceneTreeResolver::OnOutlinerLoaded()
```

[Разбор связанной реализации](symbols-0832.md#sym-831410)

<a id="sym-831418"></a>

## FAvaEffectorsSceneTreeResolver::OnOutlinerHierarchyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectors/Private/AvalancheEffectorsSceneTreeResolver.h, строка 28 · prototype

```
void FAvaEffectorsSceneTreeResolver::OnOutlinerHierarchyChanged(AActor * InActor,const AActor * InParent,EAvaOutlinerHierarchyChangeType InChange)
```

[Разбор связанной реализации](symbols-0832.md#sym-831411)

<a id="sym-831419"></a>

## FAvaEffectorsEditorCommands::FAvaEffectorsEditorCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/AvaEffectorsEditorCommands.cpp, строка 11 · function

```
FAvaEffectorsEditorCommands::FAvaEffectorsEditorCommands()
```

AST · строки 11–19

```
12 Инициализирует — : TCommands<FAvaEffectorsEditorCommands>( TEXT("AvaEffectorsEditor") , LOCTEXT("MotionDesignEffectorsEditor", "Motion Design Effects Editor") , NAME_None , FAvaEffectorsEditorStyle::Get().GetStyleSetName() )
18 Пустое тело функции.
```

<a id="sym-831420"></a>

## FAvaEffectorsEditorCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/AvaEffectorsEditorCommands.cpp, строка 21 · function

```
void FAvaEffectorsEditorCommands::RegisterCommands()
```

AST · строки 21–60

```
23 Объявляет — TSet<FName> TypeNames;
24 Вызывает UCEEffectorLibrary::GetEffectorTypeNames(TypeNames)
26 Перебор — for (FName TypeName : TypeNames)
28   Объявляет — TSharedPtr<FUICommandInfo>& TypeCommand = Tool_Actor_Effectors.FindOrAdd(TypeName);
30   Вызывает FUICommandInfo::MakeCommandInfo( AsShared(), TypeCommand, TypeName, FText::FromString(FName::NameToDisplayString(TypeName.ToString(), /** IsBool */false)), FText::Format(LOCTEXT("EffectorCommandTooltip", "Create a {0} Effector Actor in the viewport."), FText::FromName(TypeName)), FSlateIconFinder::FindIcon(TEXT("AvaEffectorsEditor.Tool_Actor_Effector")), EUserInterfaceActionType::ToggleButton, FInputChord() )
42 Объявляет — TSet<FName> LayoutNames;
43 Вызывает UCEClonerLibrary::GetClonerLayoutNames(LayoutNames)
45 Перебор — for (FName LayoutName : LayoutNames)
47   Объявляет — TSharedPtr<FUICommandInfo>& LayoutCommand = Tool_Actor_Cloners.FindOrAdd(LayoutName);
49   Вызывает FUICommandInfo::MakeCommandInfo( AsShared(), LayoutCommand, LayoutName, FText::FromString(FName::NameToDisplayString(LayoutName.ToString(), /** IsBool */false)), FText::Format(LOCTEXT("ClonerCommandTooltip", "Create a {0} Cloner Actor in the viewport."), FText::FromName(LayoutName)), FSlateIconFinder::FindIcon(TEXT("AvaEffectorsEditor.Tool_Actor_Cloner")), EUserInterfaceActionType::ToggleButton, FInputChord() )
```

<a id="sym-831421"></a>

## FAvaEffectorsEditorCommands::FAvaEffectorsEditorCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/AvaEffectorsEditorCommands.h, строка 10 · prototype

```
FAvaEffectorsEditorCommands::FAvaEffectorsEditorCommands()
```

[Разбор связанной реализации](symbols-0832.md#sym-831419)

<a id="sym-831422"></a>

## FAvaEffectorsEditorCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/AvaEffectorsEditorCommands.h, строка 13 · prototype

```
void FAvaEffectorsEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0832.md#sym-831420)

Комментарий исходника

```
~ Begin TCommands
```

<a id="sym-831423"></a>

## FAvaEffectorsEditorStyle::FAvaEffectorsEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/AvaEffectorsEditorStyle.cpp, строка 12 · function

```
FAvaEffectorsEditorStyle::FAvaEffectorsEditorStyle()
```

AST · строки 12–26

```
13 Инициализирует — : FSlateStyleSet(TEXT("AvaEffectorsEditor"))
15 Объявляет — const FVector2f Icon16x16(16.0f, 16.0f);
17 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
18 Вызывает check(Plugin.IsValid())
20 Вызывает SetContentRoot(Plugin->GetBaseDir() / TEXT("Resources"))
22 Вызывает Set("AvaEffectorsEditor.Tool_Actor_Effector", new IMAGE_BRUSH_SVG("Icons/ToolboxIcons/effector", Icon16x16))
23 Вызывает Set("AvaEffectorsEditor.Tool_Actor_Cloner", new IMAGE_BRUSH_SVG("Icons/ToolboxIcons/cloner", Icon16x16))
25 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-831424"></a>

## FAvaEffectorsEditorStyle::~FAvaEffectorsEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/AvaEffectorsEditorStyle.cpp, строка 28 · function

```
FAvaEffectorsEditorStyle::~FAvaEffectorsEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-831425"></a>

## FAvaEffectorsEditorStyle::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/AvaEffectorsEditorStyle.h, строка 10 · function

```
FAvaEffectorsEditorStyle & FAvaEffectorsEditorStyle::Get()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FAvaEffectorsEditorStyle Instance;
13 Возвращает Instance
```

<a id="sym-831426"></a>

## FAvaEffectorsEditorStyle::FAvaEffectorsEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/AvaEffectorsEditorStyle.h, строка 16 · prototype

```
FAvaEffectorsEditorStyle::FAvaEffectorsEditorStyle()
```

[Разбор связанной реализации](symbols-0832.md#sym-831423)

<a id="sym-831427"></a>

## FAvalancheEffectorsEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/AvalancheEffectorsEditorModule.cpp, строка 19 · function

```
void FAvalancheEffectorsEditorModule::StartupModule()
```

AST · строки 19–24

```
21 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FAvalancheEffectorsEditorModule::PostEngineInit)
23 Вызывает RegisterOutlinerItems()
```

<a id="sym-831428"></a>

## FAvalancheEffectorsEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/AvalancheEffectorsEditorModule.cpp, строка 26 · function

```
void FAvalancheEffectorsEditorModule::ShutdownModule()
```

AST · строки 26–33

```
28 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
30 Вызывает FAvaEffectorsEditorCommands::Unregister()
32 Вызывает UnregisterOutlinerItems()
```

<a id="sym-831429"></a>

## FAvalancheEffectorsEditorModule::PostEngineInit

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/AvalancheEffectorsEditorModule.cpp, строка 35 · function

```
void FAvalancheEffectorsEditorModule::PostEngineInit()
```

AST · строки 35–41

```
37 Если (FSlateApplication::IsInitialized())
39   Вызывает RegisterComponentVisualizers()
```

<a id="sym-831430"></a>

## FAvalancheEffectorsEditorModule::RegisterComponentVisualizers

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/AvalancheEffectorsEditorModule.cpp, строка 43 · function

```
void FAvalancheEffectorsEditorModule::RegisterComponentVisualizers()
```

AST · строки 43–47

```
45 Вызывает IAvalancheComponentVisualizersModule::RegisterComponentVisualizer<UCEEffectorComponent, FAvaEffectorActorVisualizer>(&Visualizers)
46 Вызывает IAvalancheComponentVisualizersModule::RegisterComponentVisualizer<UCEClonerComponent, FAvaClonerActorVisualizer>(&Visualizers)
```

<a id="sym-831431"></a>

## FAvalancheEffectorsEditorModule::RegisterOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/AvalancheEffectorsEditorModule.cpp, строка 49 · function

```
void FAvalancheEffectorsEditorModule::RegisterOutlinerItems()
```

AST · строки 49–58

```
51 Объявляет — IAvaOutlinerModule& OutlinerModule = IAvaOutlinerModule::Get();
53 Записывает в OutlinerContextClonerDelegateHandle значение OutlinerModule.GetOnExtendOutlinerItemContextMenu() .AddStatic(&FAvaClonerEditorOutlinerContextMenu::OnExtendOutlinerContextMenu)
56 Записывает в OutlinerContextEffectorDelegateHandle значение OutlinerModule.GetOnExtendOutlinerItemContextMenu() .AddStatic(&FAvaEffectorEditorOutlinerContextMenu::OnExtendOutlinerContextMenu)
```

<a id="sym-831432"></a>

## FAvalancheEffectorsEditorModule::UnregisterOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/AvalancheEffectorsEditorModule.cpp, строка 60 · function

```
void FAvalancheEffectorsEditorModule::UnregisterOutlinerItems()
```

AST · строки 60–72

```
62 Если (IAvaOutlinerModule::IsLoaded())
64   Объявляет — IAvaOutlinerModule& OutlinerModule = IAvaOutlinerModule::Get();
66   Вызывает OutlinerModule.GetOnExtendOutlinerItemContextMenu().Remove(OutlinerContextClonerDelegateHandle)
67   Вызывает OutlinerContextClonerDelegateHandle.Reset()
69   Вызывает OutlinerModule.GetOnExtendOutlinerItemContextMenu().Remove(OutlinerContextEffectorDelegateHandle)
70   Вызывает OutlinerContextEffectorDelegateHandle.Reset()
```

<a id="sym-831433"></a>

## FAvalancheEffectorsEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/AvalancheEffectorsEditorModule.h, строка 17 · prototype

```
void FAvalancheEffectorsEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0832.md#sym-831427)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-831434"></a>

## FAvalancheEffectorsEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/AvalancheEffectorsEditorModule.h, строка 18 · prototype

```
void FAvalancheEffectorsEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0832.md#sym-831428)

<a id="sym-831435"></a>

## FAvalancheEffectorsEditorModule::PostEngineInit

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/AvalancheEffectorsEditorModule.h, строка 22 · prototype

```
void FAvalancheEffectorsEditorModule::PostEngineInit()
```

[Разбор связанной реализации](symbols-0832.md#sym-831429)

<a id="sym-831436"></a>

## FAvalancheEffectorsEditorModule::RegisterComponentVisualizers

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/AvalancheEffectorsEditorModule.h, строка 24 · prototype

```
void FAvalancheEffectorsEditorModule::RegisterComponentVisualizers()
```

[Разбор связанной реализации](symbols-0832.md#sym-831430)

<a id="sym-831437"></a>

## FAvalancheEffectorsEditorModule::RegisterOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/AvalancheEffectorsEditorModule.h, строка 26 · prototype

```
void FAvalancheEffectorsEditorModule::RegisterOutlinerItems()
```

[Разбор связанной реализации](symbols-0832.md#sym-831431)

<a id="sym-831438"></a>

## FAvalancheEffectorsEditorModule::UnregisterOutlinerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/AvalancheEffectorsEditorModule.h, строка 27 · prototype

```
void FAvalancheEffectorsEditorModule::UnregisterOutlinerItems()
```

[Разбор связанной реализации](symbols-0832.md#sym-831432)

<a id="sym-831439"></a>

## UAvaClonerActorTool::UAvaClonerActorTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorTool.cpp, строка 9 · function

```
UAvaClonerActorTool::UAvaClonerActorTool()
```

AST · строки 9–12

```
11 Записывает в ActorClass значение ACEClonerActor::StaticClass()
```

<a id="sym-831440"></a>

## UAvaClonerActorTool::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorTool.cpp, строка 14 · function

```
void UAvaClonerActorTool::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 14–35

```
16 Вызывает Super::OnRegisterTool(InAITModule)
19 Вызывает FAvaEffectorsEditorCommands::Register()
21 Объявляет — const FString ToolIdentifier = TEXT("Clone Actor Tool ");
22 Перебор — for (const TPair<FName, TSharedPtr<FUICommandInfo>>& ClonerCommandPair : FAvaEffectorsEditorCommands::Get().Tool_Actor_Cloners)
24   Объявляет — UCEClonerActorFactory* ClonerActorFactory = CreateActorFactory<UCEClonerActorFactory>();
25   Вызывает ClonerActorFactory->SetClonerLayout(ClonerCommandPair.Key)
27   Объявляет — FAvaInteractiveToolsToolParameters ToolParameters = CreateDefaultToolParameters();
28   Записывает в ToolParameters.UICommand значение ClonerCommandPair.Value
29   Записывает в ToolParameters.ToolIdentifier значение ToolIdentifier + ClonerCommandPair.Key.ToString()
30   Записывает в ToolParameters.Priority значение 3000
31   Вызывает ToolParameters.ActorFactory.Set<TObjectPtr<UActorFactory>>(ClonerActorFactory)
33   Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryNameCloner, MoveTemp(ToolParameters))
```

<a id="sym-831441"></a>

## UAvaClonerActorTool::UAvaClonerActorTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorTool.h, строка 14 · prototype

```
UAvaClonerActorTool::UAvaClonerActorTool()
```

[Разбор связанной реализации](symbols-0832.md#sym-831439)

<a id="sym-831442"></a>

## UAvaClonerActorTool::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorTool.h, строка 17 · prototype

```
void UAvaClonerActorTool::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

[Разбор связанной реализации](symbols-0832.md#sym-831440)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-831443"></a>

## IMPLEMENT_HIT_PROXY

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 21 · prototype

```
IMPLEMENT_HIT_PROXY(HAvaClonerActorSpacingHitProxy,HAvaHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-831444"></a>

## FAvaClonerActorVisualizer::FAvaClonerActorVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 25 · function

```
FAvaClonerActorVisualizer::FAvaClonerActorVisualizer()
```

AST · строки 25–28

```
26 Инициализирует — : FAvaVisualizerBase()
27 Пустое тело функции.
```

<a id="sym-831445"></a>

## FAvaClonerActorVisualizer::StoreInitialValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 30 · function

```
void FAvaClonerActorVisualizer::StoreInitialValues()
```

AST · строки 30–86

```
32 Вызывает Super::StoreInitialValues()
34 Если (GetEditedComponent() == nullptr)
36   Завершает вызов без значения
39 Объявляет — const UCEClonerComponent* ClonerComponent = ClonerComponentWeak.Get();
41 Если (!ClonerComponent)
43   Завершает вызов без значения
46 Если (const UCEClonerGridLayout* GridLayout = ClonerComponent->GetActiveLayout<UCEClonerGridLayout>())
48   Записывает в InitialSpacing значение FVector(GridLayout->GetSpacingX(), GridLayout->GetSpacingY(), GridLayout->GetSpacingZ())
50 Иначе
50   Если (const UCEClonerLineLayout* LineLayout = ClonerComponent->GetActiveLayout<UCEClonerLineLayout>())
52     Записывает в InitialSpacing значение FVector(LineLayout->GetSpacing())
54   Иначе
54     Если (const UCEClonerHoneycombLayout* HoneycombLayout = ClonerComponent->GetActiveLayout<UCEClonerHoneycombLayout>())
56       Объявляет — const ECEClonerPlane Plane = HoneycombLayout->GetPlane();
58       Объявляет — FVector Spacing = FVector::ZeroVector;
59       Если (Plane == ECEClonerPlane::XY)
61         Записывает в Spacing значение FVector(HoneycombLayout->GetWidthSpacing(), HoneycombLayout->GetHeightSpacing(), 0)
63       Иначе
63         Если (Plane == ECEClonerPlane::YZ)
65           Записывает в Spacing значение FVector(0, HoneycombLayout->GetWidthSpacing(), HoneycombLayout->GetHeightSpacing())
67         Иначе
67           Если (Plane == ECEClonerPlane::XZ)
69             Записывает в Spacing значение FVector(HoneycombLayout->GetWidthSpacing(), 0, HoneycombLayout->GetHeightSpacing())
72       Записывает в InitialSpacing значение Spacing
74     Иначе
74       Если (const UCEClonerCircleLayout* CircleLayout = ClonerComponent->GetActiveLayout<UCEClonerCircleLayout>())
76         Записывает в InitialSpacing значение FVector(CircleLayout->GetRadius())
78       Иначе
78         Если (const UCEClonerCylinderLayout* CylinderLayout = ClonerComponent->GetActiveLayout<UCEClonerCylinderLayout>())
80           Записывает в InitialSpacing значение FVector(0, CylinderLayout->GetRadius(), CylinderLayout->GetHeight())
82         Иначе
82           Если (const UCEClonerSphereUniformLayout* SphereLayout = ClonerComponent->GetActiveLayout<UCEClonerSphereUniformLayout>())
84             Записывает в InitialSpacing значение FVector(0, SphereLayout->GetRadius(), 0)
```

<a id="sym-831446"></a>

## FAvaClonerActorVisualizer::GetComponentBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 88 · function

```
FBox FAvaClonerActorVisualizer::GetComponentBounds(const UActorComponent * InComponent) const
```

AST · строки 88–102

```
90 Если (const UCEClonerComponent* ClonerComponent = Cast<UCEClonerComponent>(InComponent))
92   Если (const AActor* ClonerActor = ClonerComponent->GetOwner())
94     Объявляет — FVector Origin;
95     Объявляет — FVector Extent;
96     Вызывает ClonerActor->GetActorBounds(false, Origin, Extent)
97     Возвращает FBox(-Extent, Extent)
101 Возвращает Super::GetComponentBounds(InComponent)
```

<a id="sym-831447"></a>

## FAvaClonerActorVisualizer::HandleInputDeltaInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 104 · function

```
bool FAvaClonerActorVisualizer::HandleInputDeltaInternal(FEditorViewportClient * InViewportClient,FViewport * InViewport,const FVector & InAccumulatedTranslation,const FRotator & InAccumulatedRotation,const FVector & InAccumulatedScale)
```

AST · строки 104–346

```
106 Если (!FSlateApplication::Get().GetPressedMouseButtons().Contains(EKeys::LeftMouseButton))
108   Возвращает false
111 Объявляет — const UCEClonerComponent* ClonerComponent = ClonerComponentWeak.Get();
113 Если (!ClonerComponent)
115   Вызывает EndEditing()
117 Иначе
117   Если (GetViewportWidgetMode(InViewportClient) == UE::Widget::WM_Translate)
119     Объявляет — const EAxisList::Type AxisList = GetViewportWidgetAxisList(InViewportClient);
121     Если (UCEClonerGridLayout* GridLayout = ClonerComponent->GetActiveLayout<UCEClonerGridLayout>())
123       Если (AxisList & EAxisList::X)
125         Вызывает ModifyProperty( GridLayout , GET_MEMBER_NAME_CHECKED(UCEClonerGridLayout, SpacingX) , EPropertyChangeType::Interactive , [this, &InAccumulatedTranslation, &GridLayout]() { const float SpacingX = InitialSpacing.X + InAccumulatedTranslation.X / FMath::Max(1, GridLayout->GetCountX() / 2.f); GridLayout->SetSpacingX(SpacingX); })
135       Иначе
135         Если (AxisList & EAxisList::Y)
137           Вызывает ModifyProperty( GridLayout , GET_MEMBER_NAME_CHECKED(UCEClonerGridLayout, SpacingY) , EPropertyChangeType::Interactive , [this, &InAccumulatedTranslation, &GridLayout]() { const float SpacingY = InitialSpacing.Y + InAccumulatedTranslation.Y / FMath::Max(1, GridLayout->GetCountY() / 2.f); GridLayout->SetSpacingY(SpacingY); })
147         Иначе
147           Если (AxisList & EAxisList::Z)
149             Вызывает ModifyProperty( GridLayout , GET_MEMBER_NAME_CHECKED(UCEClonerGridLayout, SpacingZ) , EPropertyChangeType::Interactive , [this, &InAccumulatedTranslation, &GridLayout]() { const float SpacingZ = InitialSpacing.Z + InAccumulatedTranslation.Z / FMath::Max(1, GridLayout->GetCountZ() / 2.f); GridLayout->SetSpacingZ(SpacingZ); })
160       Возвращает true
162     Иначе
162       Если (UCEClonerLineLayout* LineLayout = ClonerComponent->GetActiveLayout<UCEClonerLineLayout>())
164         Объявляет — const int32 Count = LineLayout->GetCount();
165         Объявляет — float Spacing = LineLayout->GetSpacing();
167         Если (AxisList & EAxisList::X)
169           Записывает в Spacing значение InitialSpacing.X + InAccumulatedTranslation.X / FMath::Max(1, Count)
171         Если (AxisList & EAxisList::Y)
173           Записывает в Spacing значение InitialSpacing.Y + InAccumulatedTranslation.Y / FMath::Max(1, Count)
175         Если (AxisList & EAxisList::Z)
177           Записывает в Spacing значение InitialSpacing.Z + InAccumulatedTranslation.Z / FMath::Max(1, Count)
180         Вызывает ModifyProperty( LineLayout , GET_MEMBER_NAME_CHECKED(UCEClonerLineLayout, Spacing) , EPropertyChangeType::Interactive , [this, &Spacing, &LineLayout]() { LineLayout->SetSpacing(Spacing); })
189         Возвращает true
191       Иначе
191         Если (UCEClonerHoneycombLayout* HoneycombLayout = ClonerComponent->GetActiveLayout<UCEClonerHoneycombLayout>())
193           Объявляет — const ECEClonerPlane Plane = HoneycombLayout->GetPlane();
194           Объявляет — const int32 WidthCount = HoneycombLayout->GetWidthCount();
195           Объявляет — const int32 HeightCount = HoneycombLayout->GetHeightCount();
196           Объявляет — float WidthSpacing = HoneycombLayout->GetWidthSpacing();
197           Объявляет — float HeightSpacing = HoneycombLayout->GetHeightSpacing();
199           Если (Plane == ECEClonerPlane::XY)
201             Записывает в WidthSpacing значение InitialSpacing.X + InAccumulatedTranslation.X / FMath::Max(1, WidthCount / 2.f)
202             Записывает в HeightSpacing значение InitialSpacing.Y + InAccumulatedTranslation.Y / FMath::Max(1, HeightCount / 2.f)
204           Иначе
204             Если (Plane == ECEClonerPlane::YZ)
206               Записывает в WidthSpacing значение InitialSpacing.Y + InAccumulatedTranslation.Y / FMath::Max(1, WidthCount / 2.f)
207               Записывает в HeightSpacing значение InitialSpacing.Z + InAccumulatedTranslation.Z / FMath::Max(1, HeightCount / 2.f)
209             Иначе
209               Если (Plane == ECEClonerPlane::XZ)
211                 Записывает в WidthSpacing значение InitialSpacing.X + InAccumulatedTranslation.X / FMath::Max(1, WidthCount / 2.f)
212                 Записывает в HeightSpacing значение InitialSpacing.Z + InAccumulatedTranslation.Z / FMath::Max(1, HeightCount / 2.f)
215           Вызывает ModifyProperty( HoneycombLayout , GET_MEMBER_NAME_CHECKED(UCEClonerHoneycombLayout, WidthSpacing) , EPropertyChangeType::Interactive , [this, &WidthSpacing, &HoneycombLayout]() { HoneycombLayout->SetWidthSpacing(WidthSpacing); })
224           Вызывает ModifyProperty( HoneycombLayout , GET_MEMBER_NAME_CHECKED(UCEClonerHoneycombLayout, HeightSpacing) , EPropertyChangeType::Interactive , [this, &HeightSpacing, &HoneycombLayout]() { HoneycombLayout->SetHeightSpacing(HeightSpacing); })
233           Возвращает true
235         Иначе
235           Если (UCEClonerCircleLayout* CircleLayout = ClonerComponent->GetActiveLayout<UCEClonerCircleLayout>())
237             Объявляет — float Radius = CircleLayout->GetRadius();
239             Если (AxisList & EAxisList::X)
241               Записывает в Radius значение InitialSpacing.X + InAccumulatedTranslation.X
243             Иначе
243               Если (AxisList & EAxisList::Y)
245                 Записывает в Radius значение InitialSpacing.Y + InAccumulatedTranslation.Y
247               Иначе
247                 Если (AxisList & EAxisList::Z)
249                   Записывает в Radius значение InitialSpacing.Z + InAccumulatedTranslation.Z
252             Вызывает ModifyProperty( CircleLayout , GET_MEMBER_NAME_CHECKED(UCEClonerCircleLayout, Radius) , EPropertyChangeType::Interactive , [this, &Radius, &CircleLayout]() { CircleLayout->SetRadius(Radius); })
261             Возвращает true
263           Иначе
263             Если (UCEClonerCylinderLayout* CylinderLayout = ClonerComponent->GetActiveLayout<UCEClonerCylinderLayout>())
265               Объявляет — const ECEClonerPlane Plane = CylinderLayout->GetPlane();
266               Объявляет — float Radius = CylinderLayout->GetRadius();
267               Объявляет — float Height = CylinderLayout->GetHeight();
269               Если (Plane == ECEClonerPlane::XY)
271                 Если (AxisList & EAxisList::Y)
273                   Записывает в Radius значение InitialSpacing.Y + InAccumulatedTranslation.Y
275                 Иначе
277                   Записывает в Height значение InitialSpacing.Z + InAccumulatedTranslation.Z
280               Иначе
280                 Если (Plane == ECEClonerPlane::YZ)
282                   Если (AxisList & EAxisList::Y)
284                     Записывает в Radius значение InitialSpacing.Y + InAccumulatedTranslation.Y
286                   Иначе
288                     Записывает в Height значение InitialSpacing.Z + InAccumulatedTranslation.X
291                 Иначе
291                   Если (Plane == ECEClonerPlane::XZ)
293                     Если (AxisList & EAxisList::Z)
295                       Записывает в Radius значение InitialSpacing.Y + InAccumulatedTranslation.Z
297                     Иначе
299                       Записывает в Height значение InitialSpacing.Z + InAccumulatedTranslation.Y
303               Вызывает ModifyProperty( CylinderLayout , GET_MEMBER_NAME_CHECKED(UCEClonerCylinderLayout, Radius) , EPropertyChangeType::Interactive , [this, &Radius, &CylinderLayout]() { CylinderLayout->SetRadius(Radius); })
312               Вызывает ModifyProperty( CylinderLayout , GET_MEMBER_NAME_CHECKED(UCEClonerCylinderLayout, Height) , EPropertyChangeType::Interactive , [this, &Height, &CylinderLayout]() { CylinderLayout->SetHeight(Height); })
321               Возвращает true
323             Иначе
323               Если (UCEClonerSphereUniformLayout* SphereLayout = ClonerComponent->GetActiveLayout<UCEClonerSphereUniformLayout>())
325                 Объявляет — float Radius = SphereLayout->GetRadius();
327                 Если (AxisList & EAxisList::Y)
329                   Записывает в Radius значение InitialSpacing.Y + InAccumulatedTranslation.Y
332                 Вызывает ModifyProperty( SphereLayout , GET_MEMBER_NAME_CHECKED(UCEClonerSphereUniformLayout, Radius) , EPropertyChangeType::Interactive , [this, &Radius, &SphereLayout]() { SphereLayout->SetRadius(Radius); })
341                 Возвращает true
345 Возвращает Super::HandleInputDeltaInternal(InViewportClient, InViewport, InAccumulatedTranslation, InAccumulatedRotation, InAccumulatedScale)
```

<a id="sym-831448"></a>

## FAvaClonerActorVisualizer::HandleInputDeltaInternal::__anon5b3bf2b20102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 130 · function

```
FAvaClonerActorVisualizer::HandleInputDeltaInternal::__anon5b3bf2b20102()
```

Лямбда AST · строки 130–133

```
129 Захват лямбды — [this, &InAccumulatedTranslation, &GridLayout]
131 Объявляет — const float SpacingX = InitialSpacing.X + InAccumulatedTranslation.X / FMath::Max(1, GridLayout->GetCountX() / 2.f);
132 Вызывает GridLayout->SetSpacingX(SpacingX)
```

<a id="sym-831449"></a>

## FAvaClonerActorVisualizer::HandleInputDeltaInternal::__anon5b3bf2b20202

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 142 · function

```
FAvaClonerActorVisualizer::HandleInputDeltaInternal::__anon5b3bf2b20202()
```

Лямбда AST · строки 142–145

```
141 Захват лямбды — [this, &InAccumulatedTranslation, &GridLayout]
143 Объявляет — const float SpacingY = InitialSpacing.Y + InAccumulatedTranslation.Y / FMath::Max(1, GridLayout->GetCountY() / 2.f);
144 Вызывает GridLayout->SetSpacingY(SpacingY)
```

<a id="sym-831450"></a>

## FAvaClonerActorVisualizer::HandleInputDeltaInternal::__anon5b3bf2b20302

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 154 · function

```
FAvaClonerActorVisualizer::HandleInputDeltaInternal::__anon5b3bf2b20302()
```

Лямбда AST · строки 154–157

```
153 Захват лямбды — [this, &InAccumulatedTranslation, &GridLayout]
155 Объявляет — const float SpacingZ = InitialSpacing.Z + InAccumulatedTranslation.Z / FMath::Max(1, GridLayout->GetCountZ() / 2.f);
156 Вызывает GridLayout->SetSpacingZ(SpacingZ)
```

<a id="sym-831451"></a>

## FAvaClonerActorVisualizer::HandleInputDeltaInternal::__anon5b3bf2b20402

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 185 · function

```
FAvaClonerActorVisualizer::HandleInputDeltaInternal::__anon5b3bf2b20402()
```

Лямбда AST · строки 185–187

```
184 Захват лямбды — [this, &Spacing, &LineLayout]
186 Вызывает LineLayout->SetSpacing(Spacing)
```

<a id="sym-831452"></a>

## FAvaClonerActorVisualizer::HandleInputDeltaInternal::__anon5b3bf2b20502

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 220 · function

```
FAvaClonerActorVisualizer::HandleInputDeltaInternal::__anon5b3bf2b20502()
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — [this, &WidthSpacing, &HoneycombLayout]
221 Вызывает HoneycombLayout->SetWidthSpacing(WidthSpacing)
```

<a id="sym-831453"></a>

## FAvaClonerActorVisualizer::HandleInputDeltaInternal::__anon5b3bf2b20602

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 229 · function

```
FAvaClonerActorVisualizer::HandleInputDeltaInternal::__anon5b3bf2b20602()
```

Лямбда AST · строки 229–231

```
228 Захват лямбды — [this, &HeightSpacing, &HoneycombLayout]
230 Вызывает HoneycombLayout->SetHeightSpacing(HeightSpacing)
```

<a id="sym-831454"></a>

## FAvaClonerActorVisualizer::HandleInputDeltaInternal::__anon5b3bf2b20702

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 257 · function

```
FAvaClonerActorVisualizer::HandleInputDeltaInternal::__anon5b3bf2b20702()
```

Лямбда AST · строки 257–259

```
256 Захват лямбды — [this, &Radius, &CircleLayout]
258 Вызывает CircleLayout->SetRadius(Radius)
```

<a id="sym-831455"></a>

## FAvaClonerActorVisualizer::HandleInputDeltaInternal::__anon5b3bf2b20802

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 308 · function

```
FAvaClonerActorVisualizer::HandleInputDeltaInternal::__anon5b3bf2b20802()
```

Лямбда AST · строки 308–310

```
307 Захват лямбды — [this, &Radius, &CylinderLayout]
309 Вызывает CylinderLayout->SetRadius(Radius)
```

<a id="sym-831456"></a>

## FAvaClonerActorVisualizer::HandleInputDeltaInternal::__anon5b3bf2b20902

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 317 · function

```
FAvaClonerActorVisualizer::HandleInputDeltaInternal::__anon5b3bf2b20902()
```

Лямбда AST · строки 317–319

```
316 Захват лямбды — [this, &Height, &CylinderLayout]
318 Вызывает CylinderLayout->SetHeight(Height)
```

<a id="sym-831457"></a>

## FAvaClonerActorVisualizer::HandleInputDeltaInternal::__anon5b3bf2b20a02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 337 · function

```
FAvaClonerActorVisualizer::HandleInputDeltaInternal::__anon5b3bf2b20a02()
```

Лямбда AST · строки 337–339

```
336 Захват лямбды — [this, &Radius, &SphereLayout]
338 Вызывает SphereLayout->SetRadius(Radius)
```

<a id="sym-831458"></a>

## FAvaClonerActorVisualizer::DrawVisualizationEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 348 · function

```
void FAvaClonerActorVisualizer::DrawVisualizationEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

AST · строки 348–464

```
350 Вызывает Super::DrawVisualizationEditing(InComponent, InView, InPDI, InOutIconIndex)
352 Объявляет — const UCEClonerComponent* ClonerComponent = Cast<UCEClonerComponent>(InComponent);
354 Если (!ClonerComponent || !ClonerComponent->GetEnabled() || ClonerComponent->GetMeshCount() == 0)
356   Завершает вызов без значения
359 Если (const UCEClonerGridLayout* GridLayout = ClonerComponent->GetActiveLayout<UCEClonerGridLayout>())
361   Если (GridLayout->GetCountX() > 0)
363     Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::X, FAvaVisualizerBase::Inactive)
364     Операция — InOutIconIndex++
367   Если (GridLayout->GetCountY() > 0)
369     Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Y, FAvaVisualizerBase::Inactive)
370     Операция — InOutIconIndex++
373   Если (GridLayout->GetCountZ() > 0)
375     Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Z, FAvaVisualizerBase::Inactive)
376     Операция — InOutIconIndex++
379 Иначе
379   Если (const UCEClonerLineLayout* LineLayout = ClonerComponent->GetActiveLayout<UCEClonerLineLayout>())
381     Если (LineLayout->GetCount() > 0)
383       Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, LineLayout->GetAxis(), FAvaVisualizerBase::Inactive)
384       Операция — InOutIconIndex++
387   Иначе
387     Если (const UCEClonerHoneycombLayout* HoneycombLayout = ClonerComponent->GetActiveLayout<UCEClonerHoneycombLayout>())
389       Объявляет — const ECEClonerPlane Plane = HoneycombLayout->GetPlane();
391       Если (Plane == ECEClonerPlane::XY)
393         Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::X, FAvaVisualizerBase::Inactive)
394         Операция — InOutIconIndex++
395         Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Y, FAvaVisualizerBase::Inactive)
396         Операция — InOutIconIndex++
398       Иначе
398         Если (Plane == ECEClonerPlane::YZ)
400           Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Y, FAvaVisualizerBase::Inactive)
401           Операция — InOutIconIndex++
402           Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Z, FAvaVisualizerBase::Inactive)
403           Операция — InOutIconIndex++
405         Иначе
405           Если (Plane == ECEClonerPlane::XZ)
407             Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::X, FAvaVisualizerBase::Inactive)
408             Операция — InOutIconIndex++
409             Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Z, FAvaVisualizerBase::Inactive)
410             Операция — InOutIconIndex++
413     Иначе
413       Если (const UCEClonerCircleLayout* CircleLayout = ClonerComponent->GetActiveLayout<UCEClonerCircleLayout>())
415         Объявляет — const ECEClonerPlane Plane = CircleLayout->GetPlane();
417         Если (Plane == ECEClonerPlane::XY)
419           Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Y, FAvaVisualizerBase::Inactive)
420           Операция — InOutIconIndex++
422         Иначе
422           Если (Plane == ECEClonerPlane::YZ)
424             Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Y, FAvaVisualizerBase::Inactive)
425             Операция — InOutIconIndex++
427           Иначе
427             Если (Plane == ECEClonerPlane::XZ)
429               Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Z, FAvaVisualizerBase::Inactive)
430               Операция — InOutIconIndex++
433       Иначе
433         Если (const UCEClonerCylinderLayout* CylinderLayout = ClonerComponent->GetActiveLayout<UCEClonerCylinderLayout>())
435           Объявляет — const ECEClonerPlane Plane = CylinderLayout->GetPlane();
437           Если (Plane == ECEClonerPlane::XY)
439             Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Y, FAvaVisualizerBase::Inactive)
440             Операция — InOutIconIndex++
441             Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Z, FAvaVisualizerBase::Inactive)
442             Операция — InOutIconIndex++
444           Иначе
444             Если (Plane == ECEClonerPlane::YZ)
446               Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Y, FAvaVisualizerBase::Inactive)
447               Операция — InOutIconIndex++
448               Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::X, FAvaVisualizerBase::Inactive)
449               Операция — InOutIconIndex++
451             Иначе
451               Если (Plane == ECEClonerPlane::XZ)
453                 Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Z, FAvaVisualizerBase::Inactive)
454                 Операция — InOutIconIndex++
455                 Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Y, FAvaVisualizerBase::Inactive)
456                 Операция — InOutIconIndex++
459         Иначе
459           Если (ClonerComponent->IsActiveLayout<UCEClonerSphereUniformLayout>())
461             Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Y, FAvaVisualizerBase::Inactive)
462             Операция — InOutIconIndex++
```

<a id="sym-831459"></a>

## FAvaClonerActorVisualizer::DrawVisualizationNotEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 466 · function

```
void FAvaClonerActorVisualizer::DrawVisualizationNotEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

AST · строки 466–587

```
468 Вызывает Super::DrawVisualizationNotEditing(InComponent, InView, InPDI, InOutIconIndex)
470 Объявляет — const UCEClonerComponent* ClonerComponent = Cast<UCEClonerComponent>(InComponent);
472 Если (!ClonerComponent || !ClonerComponent->GetEnabled() || ClonerComponent->GetMeshCount() == 0)
474   Завершает вызов без значения
477 Если (const UCEClonerGridLayout* GridLayout = ClonerComponent->GetActiveLayout<UCEClonerGridLayout>())
479   Если (GridLayout->GetCountX() > 0)
481     Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::X, FAvaVisualizerBase::Inactive)
482     Операция — InOutIconIndex++
485   Если (GridLayout->GetCountY() > 0)
487     Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Y, FAvaVisualizerBase::Inactive)
488     Операция — InOutIconIndex++
491   Если (GridLayout->GetCountZ() > 0)
493     Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Z, FAvaVisualizerBase::Inactive)
494     Операция — InOutIconIndex++
497 Иначе
497   Если (const UCEClonerLineLayout* LineLayout = ClonerComponent->GetActiveLayout<UCEClonerLineLayout>())
499     Если (LineLayout->GetCount() > 0)
501       Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, LineLayout->GetAxis(), FAvaVisualizerBase::Inactive)
502       Операция — InOutIconIndex++
505   Иначе
505     Если (const UCEClonerHoneycombLayout* HoneycombLayout = ClonerComponent->GetActiveLayout<UCEClonerHoneycombLayout>())
507       Объявляет — const ECEClonerPlane Plane = HoneycombLayout->GetPlane();
509       Если (Plane == ECEClonerPlane::XY)
511         Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::X, FAvaVisualizerBase::Inactive)
512         Операция — InOutIconIndex++
513         Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Y, FAvaVisualizerBase::Inactive)
514         Операция — InOutIconIndex++
516       Иначе
516         Если (Plane == ECEClonerPlane::YZ)
518           Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Y, FAvaVisualizerBase::Inactive)
519           Операция — InOutIconIndex++
520           Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Z, FAvaVisualizerBase::Inactive)
521           Операция — InOutIconIndex++
523         Иначе
523           Если (Plane == ECEClonerPlane::XZ)
525             Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::X, FAvaVisualizerBase::Inactive)
526             Операция — InOutIconIndex++
527             Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Z, FAvaVisualizerBase::Inactive)
528             Операция — InOutIconIndex++
531     Иначе
531       Если (const UCEClonerCircleLayout* CircleLayout = ClonerComponent->GetActiveLayout<UCEClonerCircleLayout>())
533         Объявляет — const ECEClonerPlane Plane = CircleLayout->GetPlane();
535         Если (Plane == ECEClonerPlane::XY)
537           Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Y, FAvaVisualizerBase::Inactive)
538           Операция — InOutIconIndex++
540         Иначе
540           Если (Plane == ECEClonerPlane::YZ)
542             Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Y, FAvaVisualizerBase::Inactive)
543             Операция — InOutIconIndex++
545           Иначе
545             Если (Plane == ECEClonerPlane::XZ)
547               Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Z, FAvaVisualizerBase::Inactive)
548               Операция — InOutIconIndex++
550             Иначе
552               Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Custom, FAvaVisualizerBase::Inactive)
553               Операция — InOutIconIndex++
556       Иначе
556         Если (const UCEClonerCylinderLayout* CylinderLayout = ClonerComponent->GetActiveLayout<UCEClonerCylinderLayout>())
558           Объявляет — const ECEClonerPlane Plane = CylinderLayout->GetPlane();
560           Если (Plane == ECEClonerPlane::XY)
562             Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Y, FAvaVisualizerBase::Inactive)
563             Операция — InOutIconIndex++
564             Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Z, FAvaVisualizerBase::Inactive)
565             Операция — InOutIconIndex++
567           Иначе
567             Если (Plane == ECEClonerPlane::YZ)
569               Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Y, FAvaVisualizerBase::Inactive)
570               Операция — InOutIconIndex++
571               Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::X, FAvaVisualizerBase::Inactive)
572               Операция — InOutIconIndex++
574             Иначе
574               Если (Plane == ECEClonerPlane::XZ)
576                 Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Z, FAvaVisualizerBase::Inactive)
577                 Операция — InOutIconIndex++
578                 Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Y, FAvaVisualizerBase::Inactive)
579                 Операция — InOutIconIndex++
582         Иначе
582           Если (ClonerComponent->IsActiveLayout<UCEClonerSphereUniformLayout>())
584             Вызывает DrawSpacingButton(ClonerComponent, InView, InPDI, InOutIconIndex, ECEClonerAxis::Y, FAvaVisualizerBase::Inactive)
585             Операция — InOutIconIndex++
```

<a id="sym-831460"></a>

## FAvaClonerActorVisualizer::GetHandleSpacingLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 589 · function

```
FVector FAvaClonerActorVisualizer::GetHandleSpacingLocation(const UCEClonerComponent * InClonerComponent,ECEClonerAxis InAxis) const
```

AST · строки 589–721

```
591 Объявляет — const FRotator ClonerRotation = InClonerComponent->GetComponentRotation();
592 Объявляет — const FVector ClonerScale = InClonerComponent->GetComponentScale();
593 Объявляет — FVector OutLocation = FVector::ZeroVector;
594 Объявляет — FVector Axis = InAxis == ECEClonerAxis::X ? FVector::XAxisVector : (InAxis == ECEClonerAxis::Z ? FVector::ZAxisVector : FVector::YAxisVector);
596 Если (const UCEClonerGridLayout* GridLayout = InClonerComponent->GetActiveLayout<UCEClonerGridLayout>())
598   Объявляет — const FVector Spacing(GridLayout->GetSpacingX(), GridLayout->GetSpacingY(), GridLayout->GetSpacingZ());
599   Объявляет — const FVector Count(GridLayout->GetCountX(), GridLayout->GetCountY(), GridLayout->GetCountZ());
601   Записывает в OutLocation значение ClonerRotation.RotateVector(Axis * Spacing * Count / 2)
603 Иначе
603   Если (const UCEClonerLineLayout* LineLayout = InClonerComponent->GetActiveLayout<UCEClonerLineLayout>())
605     Если (InAxis == ECEClonerAxis::Custom)
607       Записывает в Axis значение LineLayout->GetDirection().GetSafeNormal()
610     Записывает в OutLocation значение ClonerRotation.RotateVector(Axis) * LineLayout->GetSpacing() * FVector(LineLayout->GetCount())
612   Иначе
612     Если (const UCEClonerHoneycombLayout* HoneycombLayout = InClonerComponent->GetActiveLayout<UCEClonerHoneycombLayout>())
614       Объявляет — const ECEClonerPlane Plane = HoneycombLayout->GetPlane();
615       Объявляет — const float WidthSpacing = HoneycombLayout->GetWidthSpacing();
616       Объявляет — const float HeightSpacing = HoneycombLayout->GetHeightSpacing();
617       Объявляет — const int32 WidthCount = HoneycombLayout->GetWidthCount();
618       Объявляет — const int32 HeightCount = HoneycombLayout->GetHeightCount();
620       Объявляет — FVector Spacing;
621       Объявляет — FVector Count;
622       Если (Plane == ECEClonerPlane::XY)
624         Записывает в Spacing значение FVector(WidthSpacing, HeightSpacing, 0)
625         Записывает в Count значение FVector(WidthCount, HeightCount, 0)
627       Иначе
627         Если (Plane == ECEClonerPlane::YZ)
629           Записывает в Spacing значение FVector(0, WidthSpacing, HeightSpacing)
630           Записывает в Count значение FVector(0, WidthCount, HeightCount)
632         Иначе
632           Если (Plane == ECEClonerPlane::XZ)
634             Записывает в Spacing значение FVector(WidthSpacing, 0, HeightSpacing)
635             Записывает в Count значение FVector(WidthCount, 0, HeightCount)
638       Записывает в OutLocation значение ClonerRotation.RotateVector(Axis * Spacing * Count/2)
640     Иначе
640       Если (const UCEClonerCircleLayout* CircleLayout = InClonerComponent->GetActiveLayout<UCEClonerCircleLayout>())
642         Объявляет — FRotator Rotation = CircleLayout->GetRotation();
643         Объявляет — const FVector Scale = CircleLayout->GetScale();
644         Объявляет — const ECEClonerPlane Plane = CircleLayout->GetPlane();
645         Объявляет — const float Radius = CircleLayout->GetRadius();
647         Если (Plane == ECEClonerPlane::XY)
649           Записывает в Rotation значение FRotator::ZeroRotator
651         Иначе
651           Если (Plane == ECEClonerPlane::YZ)
653             Записывает в Rotation значение FRotator(90, 0, 0)
655           Иначе
655             Если (Plane == ECEClonerPlane::XZ)
657               Записывает в Rotation значение FRotator(0, 90, 0)
660         Записывает в OutLocation значение ClonerRotation.RotateVector(Rotation.RotateVector(Axis * Scale)) * Radius
662       Иначе
662         Если (const UCEClonerCylinderLayout* CylinderLayout = InClonerComponent->GetActiveLayout<UCEClonerCylinderLayout>())
664           Объявляет — FRotator Rotation = CylinderLayout->GetRotation();
665           Объявляет — const FVector Scale = CylinderLayout->GetScale();
666           Объявляет — const ECEClonerPlane Plane = CylinderLayout->GetPlane();
667           Объявляет — const float Radius = CylinderLayout->GetRadius();
668           Объявляет — const float Height = CylinderLayout->GetHeight();
669           Объявляет — float Dim = 0.f;
671           Если (Plane == ECEClonerPlane::XY)
673             Записывает в Rotation значение FRotator::ZeroRotator
674             Если (InAxis == ECEClonerAxis::Y)
676               Записывает в Dim значение Radius
678             Иначе
680               Записывает в Dim значение Height / 2
683           Иначе
683             Если (Plane == ECEClonerPlane::YZ)
685               Если (InAxis == ECEClonerAxis::Y)
687                 Записывает в Rotation значение FRotator(90, 0, 0)
688                 Записывает в Dim значение Radius
690               Иначе
692                 Записывает в Rotation значение FRotator(0, 0, 90)
693                 Записывает в Dim значение Height / 2
696             Иначе
696               Если (Plane == ECEClonerPlane::XZ)
698                 Если (InAxis == ECEClonerAxis::Z)
700                   Записывает в Rotation значение FRotator(0, 90, 0)
701                   Записывает в Dim значение Radius
703                 Иначе
705                   Записывает в Rotation значение FRotator(90, 0, 0)
706                   Записывает в Dim значение Height / 2
710           Записывает в OutLocation значение ClonerRotation.RotateVector(Rotation.RotateVector(Axis * Scale)) * Dim
712         Иначе
712           Если (const UCEClonerSphereUniformLayout* SphereLayout = InClonerComponent->GetActiveLayout<UCEClonerSphereUniformLayout>())
714             Объявляет — const float Radius = SphereLayout->GetRadius();
715             Объявляет — const FVector Scale = SphereLayout->GetScale();
717             Записывает в OutLocation значение ClonerRotation.RotateVector(Axis) * Scale * Radius
720 Возвращает InClonerComponent->GetComponentLocation() + OutLocation * ClonerScale
```

<a id="sym-831461"></a>

## FAvaClonerActorVisualizer::DrawSpacingButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 723 · function

```
void FAvaClonerActorVisualizer::DrawSpacingButton(const UCEClonerComponent * InClonerComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 InIconIndex,ECEClonerAxis InAxis,FLinearColor InColor) const
```

AST · строки 723–741

```
725 Объявляет — UTexture2D* SpacingSprite = IAvalancheComponentVisualizersModule::Get().GetSettings()->GetVisualizerSprite(UE::AvaShapes::BevelSprite);
727 Если (!SpacingSprite || !SpacingSprite->GetResource() || !InClonerComponent->GetEnabled() || InClonerComponent->GetMeshCount() == 0)
729   Завершает вызов без значения
732 Объявляет — FVector IconLocation;
733 Объявляет — float IconSize;
734 Вызывает GetIconMetrics(InView, InIconIndex, IconLocation, IconSize)
736 Записывает в IconLocation значение GetHandleSpacingLocation(InClonerComponent, InAxis)
738 Вызывает InPDI->SetHitProxy(new HAvaClonerActorSpacingHitProxy(InClonerComponent, InAxis))
739 Вызывает InPDI->DrawSprite(IconLocation, IconSize, IconSize, SpacingSprite->GetResource(), InColor, SDPG_Foreground, 0, 0, 0, 0, SE_BLEND_Opaque)
740 Вызывает InPDI->SetHitProxy(nullptr)
```

<a id="sym-831462"></a>

## FAvaClonerActorVisualizer::GetEditedComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 743 · function

```
UActorComponent * FAvaClonerActorVisualizer::GetEditedComponent() const
```

Возвращает результат GetClonerComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–746

```
745 Возвращает GetClonerComponent()
```

<a id="sym-831463"></a>

## FAvaClonerActorVisualizer::GatherEditableProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 748 · function

```
TMap<UObject *,TArray<FProperty * >> FAvaClonerActorVisualizer::GatherEditableProperties(UObject * InObject) const
```

AST · строки 748–805

```
750 Если (const UCEClonerComponent* ClonerComponent = Cast<UCEClonerComponent>(InObject))
752   Если (UCEClonerLayoutBase* Layout = ClonerComponent->GetActiveLayout())
754     Объявляет — TArray<FName> PropertyNames;
756     Если (UCEClonerGridLayout* GridLayout = Cast<UCEClonerGridLayout>(Layout))
758       Записывает в PropertyNames значение { GET_MEMBER_NAME_CHECKED(UCEClonerGridLayout, SpacingX), GET_MEMBER_NAME_CHECKED(UCEClonerGridLayout, SpacingY), GET_MEMBER_NAME_CHECKED(UCEClonerGridLayout, SpacingZ) }
764     Иначе
764       Если (UCEClonerLineLayout* LineLayout = Cast<UCEClonerLineLayout>(Layout))
766         Записывает в PropertyNames значение {GET_MEMBER_NAME_CHECKED(UCEClonerLineLayout, Spacing)}
768       Иначе
768         Если (UCEClonerHoneycombLayout* HoneycombLayout = Cast<UCEClonerHoneycombLayout>(Layout))
770           Записывает в PropertyNames значение { GET_MEMBER_NAME_CHECKED(UCEClonerHoneycombLayout, WidthSpacing), GET_MEMBER_NAME_CHECKED(UCEClonerHoneycombLayout, HeightSpacing) }
775         Иначе
775           Если (UCEClonerCircleLayout* CircleLayout = Cast<UCEClonerCircleLayout>(Layout))
777             Записывает в PropertyNames значение {GET_MEMBER_NAME_CHECKED(UCEClonerCircleLayout, Radius)}
779           Иначе
779             Если (UCEClonerCylinderLayout* CylinderLayout = Cast<UCEClonerCylinderLayout>(Layout))
781               Записывает в PropertyNames значение { GET_MEMBER_NAME_CHECKED(UCEClonerCylinderLayout, Radius), GET_MEMBER_NAME_CHECKED(UCEClonerCylinderLayout, Height) }
787     Объявляет — TArray<FProperty*> Properties;
788     Вызывает Properties.Reserve(PropertyNames.Num())
790     Объявляет — UClass* LayoutClass = Layout->GetClass();
792     Перебор — for (FName PropertyName : PropertyNames)
794       Если (FProperty* Property = LayoutClass->FindPropertyByName(PropertyName))
796         Вызывает Properties.Add(Property)
800     Возвращает {{Layout, Properties}}
804 Возвращает {}
```

<a id="sym-831464"></a>

## FAvaClonerActorVisualizer::VisProxyHandleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 807 · function

```
bool FAvaClonerActorVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * InVisProxy,const FViewportClick & InClick)
```

AST · строки 807–834

```
809 Если (InClick.GetKey() != EKeys::LeftMouseButton)
811   Вызывает EndEditing()
812   Возвращает Super::VisProxyHandleClick(InViewportClient, InVisProxy, InClick)
815 Объявляет — MeshType* DynMesh = Cast<MeshType>(const_cast<UActorComponent*>(InVisProxy->Component.Get()));
817 Если (DynMesh == nullptr)
819   Возвращает Super::VisProxyHandleClick(InViewportClient, InVisProxy, InClick)
822 Если (InVisProxy->IsA(HAvaClonerActorSpacingHitProxy::StaticGetType()))
824   Вызывает EndEditing()
825   Записывает в ClonerComponentWeak значение DynMesh
826   Записывает в bEditingSpacing значение true
827   Записывает в EditingAxis значение static_cast<HAvaClonerActorSpacingHitProxy*>(InVisProxy)->Axis
828   Вызывает StartEditing(InViewportClient, DynMesh)
830   Возвращает true
833 Возвращает Super::VisProxyHandleClick(InViewportClient, InVisProxy, InClick)
```

<a id="sym-831465"></a>

## FAvaClonerActorVisualizer::GetWidgetLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 836 · function

```
bool FAvaClonerActorVisualizer::GetWidgetLocation(const FEditorViewportClient * InViewportClient,FVector & OutLocation) const
```

AST · строки 836–848

```
838 Если (const UCEClonerComponent* ClonerComponent = ClonerComponentWeak.Get())
840   Если (bEditingSpacing)
842     Записывает в OutLocation значение GetHandleSpacingLocation(ClonerComponent, EditingAxis)
843     Возвращает true
847 Возвращает Super::GetWidgetLocation(InViewportClient, OutLocation)
```

<a id="sym-831466"></a>

## FAvaClonerActorVisualizer::GetWidgetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 850 · function

```
bool FAvaClonerActorVisualizer::GetWidgetMode(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode & OutMode) const
```

AST · строки 850–860

```
853 Если (bEditingSpacing)
855   Записывает в OutMode значение UE::Widget::EWidgetMode::WM_Translate
856   Возвращает true
859 Возвращает Super::GetWidgetMode(InViewportClient, OutMode)
```

<a id="sym-831467"></a>

## FAvaClonerActorVisualizer::GetWidgetAxisList

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 862 · function

```
bool FAvaClonerActorVisualizer::GetWidgetAxisList(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

AST · строки 862–887

```
865 Если (bEditingSpacing)
867   Если (EditingAxis == ECEClonerAxis::X)
869     Записывает в OutAxisList значение EAxisList::Type::X
871   Иначе
871     Если (EditingAxis == ECEClonerAxis::Y)
873       Записывает в OutAxisList значение EAxisList::Type::Y
875     Иначе
875       Если (EditingAxis == ECEClonerAxis::Z)
877         Записывает в OutAxisList значение EAxisList::Type::Z
879       Иначе
879         Если (EditingAxis == ECEClonerAxis::Custom)
881           Записывает в OutAxisList значение EAxisList::Type::XYZ
883   Возвращает true
886 Возвращает Super::GetWidgetAxisList(InViewportClient, InWidgetMode, OutAxisList)
```

<a id="sym-831468"></a>

## FAvaClonerActorVisualizer::GetWidgetAxisListDragOverride

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 889 · function

```
bool FAvaClonerActorVisualizer::GetWidgetAxisListDragOverride(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

Возвращает результат Super::GetWidgetAxisListDragOverride с аргументами InViewportClient, InWidgetMode, OutAxisList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 889–893

```
892 Возвращает Super::GetWidgetAxisListDragOverride(InViewportClient, InWidgetMode, OutAxisList)
```

<a id="sym-831469"></a>

## FAvaClonerActorVisualizer::ResetValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 895 · function

```
bool FAvaClonerActorVisualizer::ResetValue(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy)
```

AST · строки 895–1015

```
897 Если (!InHitProxy->IsA(HAvaClonerActorSpacingHitProxy::StaticGetType()))
899   Возвращает Super::ResetValue(InViewportClient, InHitProxy)
902 Объявляет — const HAvaClonerActorSpacingHitProxy* ComponentHitProxy = static_cast<HAvaClonerActorSpacingHitProxy*>(InHitProxy);
904 Если (!ComponentHitProxy->Component.IsValid() || !ComponentHitProxy->Component->IsA<UCEClonerComponent>())
906   Возвращает Super::ResetValue(InViewportClient, InHitProxy)
909 Если (const UCEClonerComponent* ClonerComponent = Cast<UCEClonerComponent>(ComponentHitProxy->Component.Get()))
911   Если (UCEClonerGridLayout* GridLayout = ClonerComponent->GetActiveLayout<UCEClonerGridLayout>())
913     Объявляет — FScopedTransaction Transaction(LOCTEXT("VisualizerResetValue", "Visualizer Reset Value"));
915     Вызывает ModifyProperty( GridLayout , GET_MEMBER_NAME_CHECKED(UCEClonerGridLayout, SpacingX) , EPropertyChangeType::ValueSet , [this, &GridLayout]() { GridLayout->SetSpacingX(100.f); })
924     Вызывает ModifyProperty( GridLayout , GET_MEMBER_NAME_CHECKED(UCEClonerGridLayout, SpacingY) , EPropertyChangeType::ValueSet , [this, &GridLayout]() { GridLayout->SetSpacingY(100.f); })
933     Вызывает ModifyProperty( GridLayout , GET_MEMBER_NAME_CHECKED(UCEClonerGridLayout, SpacingZ) , EPropertyChangeType::ValueSet , [this, &GridLayout]() { GridLayout->SetSpacingZ(100.f); })
942   Иначе
942     Если (UCEClonerLineLayout* LineLayout = ClonerComponent->GetActiveLayout<UCEClonerLineLayout>())
944       Объявляет — FScopedTransaction Transaction(LOCTEXT("VisualizerResetValue", "Visualizer Reset Value"));
946       Вызывает ModifyProperty( LineLayout , GET_MEMBER_NAME_CHECKED(UCEClonerLineLayout, Spacing) , EPropertyChangeType::ValueSet , [this, &LineLayout]() { LineLayout->SetSpacing(500.f); })
955     Иначе
955       Если (UCEClonerHoneycombLayout* HoneycombLayout = ClonerComponent->GetActiveLayout<UCEClonerHoneycombLayout>())
957         Объявляет — FScopedTransaction Transaction(LOCTEXT( "VisualizerResetValue", "Visualizer Reset Value"));
959         Вызывает ModifyProperty( HoneycombLayout , GET_MEMBER_NAME_CHECKED(UCEClonerHoneycombLayout, WidthSpacing) , EPropertyChangeType::ValueSet , [this, &HoneycombLayout]() { HoneycombLayout->SetWidthSpacing(100.f); })
968         Вызывает ModifyProperty( HoneycombLayout , GET_MEMBER_NAME_CHECKED(UCEClonerHoneycombLayout, HeightSpacing) , EPropertyChangeType::ValueSet , [this, &HoneycombLayout]() { HoneycombLayout->SetHeightSpacing(100.f); })
977       Иначе
977         Если (UCEClonerCircleLayout* CircleLayout = ClonerComponent->GetActiveLayout<UCEClonerCircleLayout>())
979           Объявляет — FScopedTransaction Transaction(LOCTEXT("VisualizerResetValue", "Visualizer Reset Value"));
981           Вызывает ModifyProperty( CircleLayout , GET_MEMBER_NAME_CHECKED(UCEClonerCircleLayout, Radius) , EPropertyChangeType::ValueSet , [this, &CircleLayout]() { CircleLayout->SetRadius(500.f); })
990         Иначе
990           Если (UCEClonerCylinderLayout* CylinderLayout = ClonerComponent->GetActiveLayout<UCEClonerCylinderLayout>())
992             Объявляет — FScopedTransaction Transaction(LOCTEXT("VisualizerResetValue", "Visualizer Reset Value"));
994             Вызывает ModifyProperty( CylinderLayout , GET_MEMBER_NAME_CHECKED(UCEClonerCylinderLayout, Radius) , EPropertyChangeType::ValueSet , [this, &CylinderLayout]() { CylinderLayout->SetRadius(500.f); })
1003             Вызывает ModifyProperty( CylinderLayout , GET_MEMBER_NAME_CHECKED(UCEClonerCylinderLayout, Height) , EPropertyChangeType::ValueSet , [this, &CylinderLayout]() { CylinderLayout->SetHeight(1000.f); })
1014 Возвращает true
```

<a id="sym-831470"></a>

## FAvaClonerActorVisualizer::ResetValue::__anon5b3bf2b20b02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 920 · function

```
FAvaClonerActorVisualizer::ResetValue::__anon5b3bf2b20b02()
```

Лямбда AST · строки 920–922

```
919 Захват лямбды — [this, &GridLayout]
921 Вызывает GridLayout->SetSpacingX(100.f)
```

<a id="sym-831471"></a>

## FAvaClonerActorVisualizer::ResetValue::__anon5b3bf2b20c02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 929 · function

```
FAvaClonerActorVisualizer::ResetValue::__anon5b3bf2b20c02()
```

Лямбда AST · строки 929–931

```
928 Захват лямбды — [this, &GridLayout]
930 Вызывает GridLayout->SetSpacingY(100.f)
```

<a id="sym-831472"></a>

## FAvaClonerActorVisualizer::ResetValue::__anon5b3bf2b20d02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 938 · function

```
FAvaClonerActorVisualizer::ResetValue::__anon5b3bf2b20d02()
```

Лямбда AST · строки 938–940

```
937 Захват лямбды — [this, &GridLayout]
939 Вызывает GridLayout->SetSpacingZ(100.f)
```

<a id="sym-831473"></a>

## FAvaClonerActorVisualizer::ResetValue::__anon5b3bf2b20e02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 951 · function

```
FAvaClonerActorVisualizer::ResetValue::__anon5b3bf2b20e02()
```

Лямбда AST · строки 951–953

```
950 Захват лямбды — [this, &LineLayout]
952 Вызывает LineLayout->SetSpacing(500.f)
```

<a id="sym-831474"></a>

## FAvaClonerActorVisualizer::ResetValue::__anon5b3bf2b20f02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 964 · function

```
FAvaClonerActorVisualizer::ResetValue::__anon5b3bf2b20f02()
```

Лямбда AST · строки 964–966

```
963 Захват лямбды — [this, &HoneycombLayout]
965 Вызывает HoneycombLayout->SetWidthSpacing(100.f)
```

<a id="sym-831475"></a>

## FAvaClonerActorVisualizer::ResetValue::__anon5b3bf2b21002

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 973 · function

```
FAvaClonerActorVisualizer::ResetValue::__anon5b3bf2b21002()
```

Лямбда AST · строки 973–975

```
972 Захват лямбды — [this, &HoneycombLayout]
974 Вызывает HoneycombLayout->SetHeightSpacing(100.f)
```

<a id="sym-831476"></a>

## FAvaClonerActorVisualizer::ResetValue::__anon5b3bf2b21102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 986 · function

```
FAvaClonerActorVisualizer::ResetValue::__anon5b3bf2b21102()
```

Лямбда AST · строки 986–988

```
985 Захват лямбды — [this, &CircleLayout]
987 Вызывает CircleLayout->SetRadius(500.f)
```

<a id="sym-831477"></a>

## FAvaClonerActorVisualizer::ResetValue::__anon5b3bf2b21202

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 999 · function

```
FAvaClonerActorVisualizer::ResetValue::__anon5b3bf2b21202()
```

Лямбда AST · строки 999–1001

```
998 Захват лямбды — [this, &CylinderLayout]
1000 Вызывает CylinderLayout->SetRadius(500.f)
```

<a id="sym-831478"></a>

## FAvaClonerActorVisualizer::ResetValue::__anon5b3bf2b21302

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 1008 · function

```
FAvaClonerActorVisualizer::ResetValue::__anon5b3bf2b21302()
```

Лямбда AST · строки 1008–1010

```
1007 Захват лямбды — [this, &CylinderLayout]
1009 Вызывает CylinderLayout->SetHeight(1000.f)
```

<a id="sym-831479"></a>

## FAvaClonerActorVisualizer::IsEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 1017 · function

```
bool FAvaClonerActorVisualizer::IsEditing() const
```

AST · строки 1017–1025

```
1019 Если (bEditingSpacing)
1021   Возвращает true
1024 Возвращает Super::IsEditing()
```

<a id="sym-831480"></a>

## FAvaClonerActorVisualizer::EndEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.cpp, строка 1027 · function

```
void FAvaClonerActorVisualizer::EndEditing()
```

AST · строки 1027–1034

```
1029 Вызывает Super::EndEditing()
1031 Вызывает ClonerComponentWeak.Reset()
1032 Записывает в InitialSpacing значение FVector::ZeroVector
1033 Записывает в bEditingSpacing значение false
```

<a id="sym-831481"></a>

## HAvaClonerActorSpacingHitProxy::DECLARE_HIT_PROXY

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 13 · prototype

```
HAvaClonerActorSpacingHitProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-831482"></a>

## HAvaClonerActorSpacingHitProxy::HAvaClonerActorSpacingHitProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 15 · function

```
HAvaClonerActorSpacingHitProxy::HAvaClonerActorSpacingHitProxy(const UActorComponent * InComponent,ECEClonerAxis InAxis)
```

AST · строки 15–18

```
16 Инициализирует — : HAvaHitProxy(InComponent) , Axis(InAxis)
18 Пустое тело функции.
```

<a id="sym-831483"></a>

## FAvaClonerActorVisualizer::FAvaClonerActorVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 30 · prototype

```
FAvaClonerActorVisualizer::FAvaClonerActorVisualizer()
```

[Разбор связанной реализации](symbols-0832.md#sym-831444)

<a id="sym-831484"></a>

## FAvaClonerActorVisualizer::GetEditedComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 33 · prototype

```
UActorComponent * FAvaClonerActorVisualizer::GetEditedComponent() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831462)

Комментарий исходника

```
~ Begin FAvaVisualizerBase
```

<a id="sym-831485"></a>

## FAvaClonerActorVisualizer::GatherEditableProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 34 · prototype

```
TMap<UObject *,TArray<FProperty * >> FAvaClonerActorVisualizer::GatherEditableProperties(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831463)

<a id="sym-831486"></a>

## FAvaClonerActorVisualizer::VisProxyHandleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 35 · prototype

```
bool FAvaClonerActorVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * InVisProxy,const FViewportClick & InClick)
```

[Разбор связанной реализации](symbols-0832.md#sym-831464)

<a id="sym-831487"></a>

## FAvaClonerActorVisualizer::GetWidgetLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 36 · prototype

```
bool FAvaClonerActorVisualizer::GetWidgetLocation(const FEditorViewportClient * InViewportClient,FVector & OutLocation) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831465)

<a id="sym-831488"></a>

## FAvaClonerActorVisualizer::GetWidgetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 37 · prototype

```
bool FAvaClonerActorVisualizer::GetWidgetMode(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode & OutMode) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831466)

<a id="sym-831489"></a>

## FAvaClonerActorVisualizer::GetWidgetAxisList

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 38 · prototype

```
bool FAvaClonerActorVisualizer::GetWidgetAxisList(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831467)

<a id="sym-831490"></a>

## FAvaClonerActorVisualizer::GetWidgetAxisListDragOverride

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 39 · prototype

```
bool FAvaClonerActorVisualizer::GetWidgetAxisListDragOverride(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831468)

<a id="sym-831491"></a>

## FAvaClonerActorVisualizer::ResetValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 40 · prototype

```
bool FAvaClonerActorVisualizer::ResetValue(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy)
```

[Разбор связанной реализации](symbols-0832.md#sym-831469)

<a id="sym-831492"></a>

## FAvaClonerActorVisualizer::IsEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 41 · prototype

```
bool FAvaClonerActorVisualizer::IsEditing() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831479)

<a id="sym-831493"></a>

## FAvaClonerActorVisualizer::EndEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 42 · prototype

```
void FAvaClonerActorVisualizer::EndEditing()
```

[Разбор связанной реализации](symbols-0832.md#sym-831480)

<a id="sym-831494"></a>

## FAvaClonerActorVisualizer::StoreInitialValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 43 · prototype

```
void FAvaClonerActorVisualizer::StoreInitialValues()
```

[Разбор связанной реализации](symbols-0832.md#sym-831445)

<a id="sym-831495"></a>

## FAvaClonerActorVisualizer::GetComponentBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 44 · prototype

```
FBox FAvaClonerActorVisualizer::GetComponentBounds(const UActorComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831446)

<a id="sym-831496"></a>

## FAvaClonerActorVisualizer::HandleInputDeltaInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 45 · prototype

```
bool FAvaClonerActorVisualizer::HandleInputDeltaInternal(FEditorViewportClient * InViewportClient,FViewport * InViewport,const FVector & InAccumulatedTranslation,const FRotator & InAccumulatedRotation,const FVector & InAccumulatedScale)
```

[Разбор связанной реализации](symbols-0832.md#sym-831447)

<a id="sym-831497"></a>

## FAvaClonerActorVisualizer::DrawVisualizationEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 46 · prototype

```
void FAvaClonerActorVisualizer::DrawVisualizationEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

[Разбор связанной реализации](symbols-0832.md#sym-831458)

<a id="sym-831498"></a>

## FAvaClonerActorVisualizer::DrawVisualizationNotEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 47 · prototype

```
void FAvaClonerActorVisualizer::DrawVisualizationNotEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

[Разбор связанной реализации](symbols-0832.md#sym-831459)

<a id="sym-831499"></a>

## FAvaClonerActorVisualizer::GetClonerComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 50 · function

```
UCEClonerComponent * FAvaClonerActorVisualizer::GetClonerComponent() const
```

Возвращает результат ClonerComponentWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает ClonerComponentWeak.Get()
```

<a id="sym-831500"></a>

## FAvaClonerActorVisualizer::GetHandleSpacingLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 56 · prototype

```
FVector FAvaClonerActorVisualizer::GetHandleSpacingLocation(const UCEClonerComponent * InClonerComponent,ECEClonerAxis InAxis) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831460)

<a id="sym-831501"></a>

## FAvaClonerActorVisualizer::DrawSpacingButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerActorVis.h, строка 57 · prototype

```
void FAvaClonerActorVisualizer::DrawSpacingButton(const UCEClonerComponent * InClonerComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 InIconIndex,ECEClonerAxis InAxis,FLinearColor InColor) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831461)

<a id="sym-831502"></a>

## FAvaClonerEditorOutlinerContextMenu::OnExtendOutlinerContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerEditorOutlinerContextMenu.cpp, строка 13 · function

```
void FAvaClonerEditorOutlinerContextMenu::OnExtendOutlinerContextMenu(UToolMenu * InToolMenu)
```

AST · строки 13–56

```
15 Если (!InToolMenu)
17   Завершает вызов без значения
20 Объявляет — const UAvaOutlinerItemsContext* OutlinerItemsContext = InToolMenu->Context.FindContext<UAvaOutlinerItemsContext>();
22 Если (!IsValid(OutlinerItemsContext))
24   Завершает вызов без значения
27 Объявляет — UCEEditorClonerSubsystem* ClonerSubsystem = UCEEditorClonerSubsystem::Get();
29 Если (!IsValid(ClonerSubsystem))
31   Завершает вызов без значения
34 Объявляет — TSet<UObject*> ContextObjects;
35 Вызывает GetContextObjects(OutlinerItemsContext, ContextObjects)
37 Если (ContextObjects.IsEmpty())
39   Завершает вызов без значения
42 Объявляет — const FCEEditorClonerMenuContext Context(ContextObjects);
43 Объявляет — FCEEditorClonerMenuOptions Options( { ECEEditorClonerMenuType::Enable , ECEEditorClonerMenuType::Disable , ECEEditorClonerMenuType::CreateEffector , ECEEditorClonerMenuType::Convert , ECEEditorClonerMenuType::CreateCloner } );
52 Вызывает Options.UseTransact(true)
53 Вызывает Options.CreateSubMenu(true)
55 Вызывает ClonerSubsystem->FillClonerMenu(InToolMenu, Context, Options)
```

<a id="sym-831503"></a>

## FAvaClonerEditorOutlinerContextMenu::GetContextObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerEditorOutlinerContextMenu.cpp, строка 58 · function

```
void FAvaClonerEditorOutlinerContextMenu::GetContextObjects(const UAvaOutlinerItemsContext * InContext,TSet<UObject * > & OutObjects)
```

AST · строки 58–88

```
60 Вызывает OutObjects.Empty()
62 Если (!IsValid(InContext) || InContext->GetItems().IsEmpty())
64   Завершает вызов без значения
67 Перебор — for (const FAvaOutlinerItemWeakPtr& ItemWeak : InContext->GetItems())
69   Объявляет — const TSharedPtr<IAvaOutlinerItem> Item = ItemWeak.Pin();
72   Если (const FAvaOutlinerActor* ActorItem = Item->CastTo<FAvaOutlinerActor>())
74     Если (AActor* Actor = ActorItem->GetActor())
76       Вызывает OutObjects.Add(Actor)
80   Иначе
80     Если (const FAvaOutlinerComponent* ComponentItem = Item->CastTo<FAvaOutlinerComponent>())
82       Если (USceneComponent* Component = ComponentItem->GetComponent())
84         Вызывает OutObjects.Add(Component)
```

<a id="sym-831504"></a>

## FAvaClonerEditorOutlinerContextMenu::OnExtendOutlinerContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerEditorOutlinerContextMenu.h, строка 17 · prototype

```
void FAvaClonerEditorOutlinerContextMenu::OnExtendOutlinerContextMenu(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-0832.md#sym-831502)

Комментарий исходника

```
Extend outliner context menu
```

<a id="sym-831505"></a>

## FAvaClonerEditorOutlinerContextMenu::GetContextObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Cloner/AvaClonerEditorOutlinerContextMenu.h, строка 20 · prototype

```
void FAvaClonerEditorOutlinerContextMenu::GetContextObjects(const UAvaOutlinerItemsContext * InContext,TSet<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0832.md#sym-831503)

Комментарий исходника

```
Gets all pertinent context object in this context
```

<a id="sym-831506"></a>

## UAvaEffectorActorTool::UAvaEffectorActorTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorTool.cpp, строка 10 · function

```
UAvaEffectorActorTool::UAvaEffectorActorTool()
```

AST · строки 10–13

```
12 Записывает в ActorClass значение ACEEffectorActor::StaticClass()
```

<a id="sym-831507"></a>

## UAvaEffectorActorTool::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorTool.cpp, строка 15 · function

```
void UAvaEffectorActorTool::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 15–36

```
17 Вызывает Super::OnRegisterTool(InAITModule)
20 Вызывает FAvaEffectorsEditorCommands::Register()
22 Объявляет — const FString ToolIdentifier = TEXT("Effector Actor Tool ");
23 Перебор — for (const TPair<FName, TSharedPtr<FUICommandInfo>>& EffectorCommandPair : FAvaEffectorsEditorCommands::Get().Tool_Actor_Effectors)
25   Объявляет — UCEEffectorActorFactory* EffectorActorFactory = CreateActorFactory<UCEEffectorActorFactory>();
26   Вызывает EffectorActorFactory->SetEffectorTypeName(EffectorCommandPair.Key)
28   Объявляет — FAvaInteractiveToolsToolParameters ToolParameters = CreateDefaultToolParameters();
29   Записывает в ToolParameters.ToolIdentifier значение ToolIdentifier + EffectorCommandPair.Key.ToString()
30   Записывает в ToolParameters.UICommand значение EffectorCommandPair.Value
31   Записывает в ToolParameters.Priority значение 4000
32   Вызывает ToolParameters.ActorFactory.Set<TObjectPtr<UActorFactory>>(EffectorActorFactory)
34   Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryNameEffector, MoveTemp(ToolParameters))
```

<a id="sym-831508"></a>

## UAvaEffectorActorTool::UAvaEffectorActorTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorTool.h, строка 14 · prototype

```
UAvaEffectorActorTool::UAvaEffectorActorTool()
```

[Разбор связанной реализации](symbols-0832.md#sym-831506)

<a id="sym-831509"></a>

## UAvaEffectorActorTool::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorTool.h, строка 17 · prototype

```
void UAvaEffectorActorTool::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

[Разбор связанной реализации](symbols-0832.md#sym-831507)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolBase
```

<a id="sym-831510"></a>

## IMPLEMENT_HIT_PROXY

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 19 · prototype

```
IMPLEMENT_HIT_PROXY(HAvaEffectorActorZoneHitProxy,HAvaHitProxy)
```

[Одноимённые определения макроса](macros.md#macro-650)

<a id="sym-831511"></a>

## FAvaEffectorActorVisualizer::FAvaEffectorActorVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 23 · function

```
FAvaEffectorActorVisualizer::FAvaEffectorActorVisualizer()
```

AST · строки 23–48

```
24 Инициализирует — : FAvaVisualizerBase()
26 Объявляет — using namespace UE::AvaCore;
29 Записывает в InnerRadiusProperty значение GetProperty<UCEEffectorSphereType>(GET_MEMBER_NAME_CHECKED(UCEEffectorSphereType, InnerRadius))
30 Записывает в OuterRadiusProperty значение GetProperty<UCEEffectorSphereType>(GET_MEMBER_NAME_CHECKED(UCEEffectorSphereType, OuterRadius))
33 Записывает в InnerExtentProperty значение GetProperty<UCEEffectorBoxType>(GET_MEMBER_NAME_CHECKED(UCEEffectorBoxType, InnerExtent))
34 Записывает в OuterExtentProperty значение GetProperty<UCEEffectorBoxType>(GET_MEMBER_NAME_CHECKED(UCEEffectorBoxType, OuterExtent))
37 Записывает в PlaneSpacingProperty значение GetProperty<UCEEffectorPlaneType>(GET_MEMBER_NAME_CHECKED(UCEEffectorPlaneType, PlaneSpacing))
40 Записывает в RadialAngleProperty значение GetProperty<UCEEffectorRadialType>(GET_MEMBER_NAME_CHECKED(UCEEffectorRadialType, RadialAngle))
41 Записывает в RadialMinRadiusProperty значение GetProperty<UCEEffectorRadialType>(GET_MEMBER_NAME_CHECKED(UCEEffectorRadialType, RadialMinRadius))
42 Записывает в RadialMaxRadiusProperty значение GetProperty<UCEEffectorRadialType>(GET_MEMBER_NAME_CHECKED(UCEEffectorRadialType, RadialMaxRadius))
45 Записывает в TorusRadiusProperty значение GetProperty<UCEEffectorTorusType>(GET_MEMBER_NAME_CHECKED(UCEEffectorTorusType, TorusRadius))
46 Записывает в TorusInnerRadiusProperty значение GetProperty<UCEEffectorTorusType>(GET_MEMBER_NAME_CHECKED(UCEEffectorTorusType, TorusInnerRadius))
47 Записывает в TorusOuterRadiusProperty значение GetProperty<UCEEffectorTorusType>(GET_MEMBER_NAME_CHECKED(UCEEffectorTorusType, TorusOuterRadius))
```

<a id="sym-831512"></a>

## FAvaEffectorActorVisualizer::StoreInitialValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 50 · function

```
void FAvaEffectorActorVisualizer::StoreInitialValues()
```

AST · строки 50–92

```
52 Вызывает Super::StoreInitialValues()
54 Объявляет — const UCEEffectorComponent* EffectorComponent = EffectorComponentWeak.Get();
56 Если (!EffectorComponent)
58   Завершает вызов без значения
61 Если (UCEEffectorSphereType* SphereType = EffectorComponent->GetActiveType<UCEEffectorSphereType>())
64   Записывает в InitialInnerRadius значение SphereType->GetInnerRadius()
65   Записывает в InitialOuterRadius значение SphereType->GetOuterRadius()
67 Иначе
67   Если (UCEEffectorBoxType* BoxType = EffectorComponent->GetActiveType<UCEEffectorBoxType>())
70     Записывает в InitialInnerExtent значение BoxType->GetInnerExtent()
71     Записывает в InitialOuterExtent значение BoxType->GetOuterExtent()
73   Иначе
73     Если (UCEEffectorPlaneType* PlaneType = EffectorComponent->GetActiveType<UCEEffectorPlaneType>())
76       Записывает в InitialPlaneSpacing значение PlaneType->GetPlaneSpacing()
78     Иначе
78       Если (UCEEffectorRadialType* RadialType = EffectorComponent->GetActiveType<UCEEffectorRadialType>())
81         Записывает в InitialRadialAngle значение RadialType->GetRadialAngle()
82         Записывает в InitialRadialMinRadius значение RadialType->GetRadialMinRadius()
83         Записывает в InitialRadialMaxRadius значение RadialType->GetRadialMaxRadius()
85       Иначе
85         Если (UCEEffectorTorusType* TorusType = EffectorComponent->GetActiveType<UCEEffectorTorusType>())
88           Записывает в InitialTorusRadius значение TorusType->GetTorusRadius()
89           Записывает в InitialTorusInnerRadius значение TorusType->GetTorusInnerRadius()
90           Записывает в InitialTorusOuterRadius значение TorusType->GetTorusOuterRadius()
```

<a id="sym-831513"></a>

## FAvaEffectorActorVisualizer::GetComponentBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 94 · function

```
FBox FAvaEffectorActorVisualizer::GetComponentBounds(const UActorComponent * InComponent) const
```

AST · строки 94–121

```
96 Если (const UCEEffectorComponent* EffectorComponent = Cast<UCEEffectorComponent>(InComponent))
98   Если (UCEEffectorSphereType* SphereType = EffectorComponent->GetActiveType<UCEEffectorSphereType>())
100     Возвращает FBox(-FVector(SphereType->GetOuterRadius() / 2), FVector(SphereType->GetOuterRadius() / 2))
102   Иначе
102     Если (UCEEffectorBoxType* BoxType = EffectorComponent->GetActiveType<UCEEffectorBoxType>())
104       Возвращает FBox(-BoxType->GetOuterExtent(), BoxType->GetOuterExtent())
106     Иначе
106       Если (UCEEffectorPlaneType* PlaneType = EffectorComponent->GetActiveType<UCEEffectorPlaneType>())
108         Возвращает FBox(-FVector(PlaneType->GetPlaneSpacing() / 2), FVector(PlaneType->GetPlaneSpacing() / 2))
110       Иначе
110         Если (UCEEffectorRadialType* RadialType = EffectorComponent->GetActiveType<UCEEffectorRadialType>())
112           Возвращает FBox(-FVector(RadialType->GetRadialMaxRadius() / 2), FVector(RadialType->GetRadialMaxRadius() / 2))
114         Иначе
114           Если (UCEEffectorTorusType* TorusType = EffectorComponent->GetActiveType<UCEEffectorTorusType>())
116             Возвращает FBox(-FVector((TorusType->GetTorusRadius() + TorusType->GetTorusOuterRadius()) / 2), FVector((TorusType->GetTorusRadius() + TorusType->GetTorusOuterRadius()) / 2))
120 Возвращает Super::GetComponentBounds(InComponent)
```

<a id="sym-831514"></a>

## FAvaEffectorActorVisualizer::HandleInputDeltaInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 123 · function

```
bool FAvaEffectorActorVisualizer::HandleInputDeltaInternal(FEditorViewportClient * InViewportClient,FViewport * InViewport,const FVector & InAccumulatedTranslation,const FRotator & InAccumulatedRotation,const FVector & InAccumulatedScale)
```

AST · строки 123–274

```
125 Если (!FSlateApplication::Get().GetPressedMouseButtons().Contains(EKeys::LeftMouseButton))
127   Возвращает false
130 Если (UCEEffectorComponent* EffectorComponent = EffectorComponentWeak.Get())
132   Если (GetViewportWidgetMode(InViewportClient) == UE::Widget::WM_Translate)
134     Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::XYZ)
136       Если (UCEEffectorBoxType* BoxType = EffectorComponent->GetActiveType<UCEEffectorBoxType>())
138         Если (EditingHandleType == HandleTypeInnerZone)
140           Вызывает ModifyProperty(BoxType, InnerExtentProperty, EPropertyChangeType::Interactive, [this, &BoxType, &InAccumulatedTranslation]() { BoxType->SetInnerExtent(InitialInnerExtent + InAccumulatedTranslation); })
145         Иначе
145           Если (EditingHandleType == HandleTypeOuterZone)
147             Вызывает ModifyProperty(BoxType, OuterExtentProperty, EPropertyChangeType::Interactive, [this, &BoxType, &InAccumulatedTranslation]() { BoxType->SetOuterExtent(InitialOuterExtent + InAccumulatedTranslation); })
153         Возвращает true
157     Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Y)
159       Если (UCEEffectorPlaneType* PlaneType = EffectorComponent->GetActiveType<UCEEffectorPlaneType>())
161         Если (EditingHandleType == HandleTypeInnerZone || EditingHandleType == HandleTypeOuterZone)
163           Вызывает ModifyProperty(PlaneType, PlaneSpacingProperty, EPropertyChangeType::Interactive, [this, &PlaneType, &InAccumulatedTranslation]() { PlaneType->SetPlaneSpacing(InitialPlaneSpacing + InAccumulatedTranslation.Y); })
169         Возвращает true
172       Если (UCEEffectorSphereType* SphereType = EffectorComponent->GetActiveType<UCEEffectorSphereType>())
174         Если (EditingHandleType == HandleTypeInnerZone)
176           Вызывает ModifyProperty(SphereType, InnerRadiusProperty, EPropertyChangeType::Interactive, [this, &SphereType, &InAccumulatedTranslation]() { SphereType->SetInnerRadius(InitialInnerRadius + InAccumulatedTranslation.Y); })
181         Иначе
181           Если (EditingHandleType == HandleTypeOuterZone)
183             Вызывает ModifyProperty(SphereType, OuterRadiusProperty, EPropertyChangeType::Interactive, [this, &SphereType, &InAccumulatedTranslation] { SphereType->SetOuterRadius(InitialOuterRadius + InAccumulatedTranslation.Y); })
189         Возвращает true
192       Если (UCEEffectorRadialType* RadialType = EffectorComponent->GetActiveType<UCEEffectorRadialType>())
194         Если (EditingHandleType == HandleTypeInnerZone)
196           Вызывает ModifyProperty(RadialType, RadialMinRadiusProperty, EPropertyChangeType::Interactive, [this, &RadialType, &InAccumulatedTranslation] { RadialType->SetRadialMinRadius(InitialRadialMinRadius + InAccumulatedTranslation.Y); })
201         Иначе
201           Если (EditingHandleType == HandleTypeOuterZone)
203             Вызывает ModifyProperty(RadialType, RadialMaxRadiusProperty, EPropertyChangeType::Interactive, [this, &RadialType, &InAccumulatedTranslation]() { RadialType->SetRadialMaxRadius(InitialRadialMaxRadius + InAccumulatedTranslation.Y); })
209         Возвращает true
212       Если (UCEEffectorTorusType* TorusType = EffectorComponent->GetActiveType<UCEEffectorTorusType>())
214         Если (EditingHandleType == HandleTypeRadius)
216           Вызывает ModifyProperty(TorusType, TorusRadiusProperty, EPropertyChangeType::Interactive, [this, &TorusType, &InAccumulatedTranslation]() { TorusType->SetTorusRadius(InitialTorusRadius + InAccumulatedTranslation.Y); })
222         Возвращает true
226     Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Z)
228       Если (UCEEffectorTorusType* TorusType = EffectorComponent->GetActiveType<UCEEffectorTorusType>())
230         Если (EditingHandleType == HandleTypeInnerZone)
232           Вызывает ModifyProperty(TorusType, TorusInnerRadiusProperty, EPropertyChangeType::Interactive, [this, &TorusType, &InAccumulatedTranslation]() { TorusType->SetTorusInnerRadius(InitialTorusInnerRadius + InAccumulatedTranslation.Z); })
237         Иначе
237           Если (EditingHandleType == HandleTypeOuterZone)
239             Вызывает ModifyProperty(TorusType, TorusOuterRadiusProperty, EPropertyChangeType::Interactive, [this, &TorusType, &InAccumulatedTranslation]() { TorusType->SetTorusOuterRadius(InitialTorusOuterRadius + InAccumulatedTranslation.Z); })
245         Возвращает true
249   Иначе
249     Если (GetViewportWidgetMode(InViewportClient) == UE::Widget::WM_Rotate)
251       Если (GetViewportWidgetAxisList(InViewportClient) & EAxisList::Z)
253         Если (UCEEffectorRadialType* RadialType = EffectorComponent->GetActiveType<UCEEffectorRadialType>())
255           Если (EditingHandleType == HandleTypeAngle)
257             Вызывает ModifyProperty(RadialType, RadialAngleProperty, EPropertyChangeType::Interactive, [this, &RadialType, &InAccumulatedRotation]() { RadialType->SetRadialAngle(InitialRadialAngle + InAccumulatedRotation.Yaw); })
263           Возвращает true
268 Иначе
270   Вызывает EndEditing()
273 Возвращает Super::HandleInputDeltaInternal(InViewportClient, InViewport, InAccumulatedTranslation, InAccumulatedRotation, InAccumulatedScale)
```

<a id="sym-831515"></a>

## FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 141 · function

```
FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80102()
```

Лямбда AST · строки 141–143

```
140 Захват лямбды — [this, &BoxType, &InAccumulatedTranslation]
142 Вызывает BoxType->SetInnerExtent(InitialInnerExtent + InAccumulatedTranslation)
```

<a id="sym-831516"></a>

## FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80202

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 148 · function

```
FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80202()
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [this, &BoxType, &InAccumulatedTranslation]
149 Вызывает BoxType->SetOuterExtent(InitialOuterExtent + InAccumulatedTranslation)
```

<a id="sym-831517"></a>

## FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80302

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 164 · function

```
FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80302()
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — [this, &PlaneType, &InAccumulatedTranslation]
165 Вызывает PlaneType->SetPlaneSpacing(InitialPlaneSpacing + InAccumulatedTranslation.Y)
```

<a id="sym-831518"></a>

## FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80402

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 177 · function

```
FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80402()
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — [this, &SphereType, &InAccumulatedTranslation]
178 Вызывает SphereType->SetInnerRadius(InitialInnerRadius + InAccumulatedTranslation.Y)
```

<a id="sym-831519"></a>

## FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80502

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 184 · function

```
FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80502
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — [this, &SphereType, &InAccumulatedTranslation]
185 Вызывает SphereType->SetOuterRadius(InitialOuterRadius + InAccumulatedTranslation.Y)
```

<a id="sym-831520"></a>

## FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80602

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 197 · function

```
FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80602
```

Лямбда AST · строки 197–199

```
196 Захват лямбды — [this, &RadialType, &InAccumulatedTranslation]
198 Вызывает RadialType->SetRadialMinRadius(InitialRadialMinRadius + InAccumulatedTranslation.Y)
```

<a id="sym-831521"></a>

## FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80702

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 204 · function

```
FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80702()
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [this, &RadialType, &InAccumulatedTranslation]
205 Вызывает RadialType->SetRadialMaxRadius(InitialRadialMaxRadius + InAccumulatedTranslation.Y)
```

<a id="sym-831522"></a>

## FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80802

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 217 · function

```
FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80802()
```

Лямбда AST · строки 217–219

```
216 Захват лямбды — [this, &TorusType, &InAccumulatedTranslation]
218 Вызывает TorusType->SetTorusRadius(InitialTorusRadius + InAccumulatedTranslation.Y)
```

<a id="sym-831523"></a>

## FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80902

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 233 · function

```
FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80902()
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [this, &TorusType, &InAccumulatedTranslation]
234 Вызывает TorusType->SetTorusInnerRadius(InitialTorusInnerRadius + InAccumulatedTranslation.Z)
```

<a id="sym-831524"></a>

## FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80a02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 240 · function

```
FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80a02()
```

Лямбда AST · строки 240–242

```
239 Захват лямбды — [this, &TorusType, &InAccumulatedTranslation]
241 Вызывает TorusType->SetTorusOuterRadius(InitialTorusOuterRadius + InAccumulatedTranslation.Z)
```

<a id="sym-831525"></a>

## FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80b02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 258 · function

```
FAvaEffectorActorVisualizer::HandleInputDeltaInternal::__anonc26fd7c80b02()
```

Лямбда AST · строки 258–260

```
257 Захват лямбды — [this, &RadialType, &InAccumulatedRotation]
259 Вызывает RadialType->SetRadialAngle(InitialRadialAngle + InAccumulatedRotation.Yaw)
```

<a id="sym-831526"></a>

## FAvaEffectorActorVisualizer::DrawVisualizationEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 276 · function

```
void FAvaEffectorActorVisualizer::DrawVisualizationEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

AST · строки 276–307

```
278 Вызывает Super::DrawVisualizationEditing(InComponent, InView, InPDI, InOutIconIndex)
280 Объявляет — const UCEEffectorComponent* EffectorComponent = Cast<UCEEffectorComponent>(InComponent);
282 Если (!EffectorComponent)
284   Завершает вызов без значения
287 Если (!EffectorComponent->GetActiveType<UCEEffectorPlaneType>())
289   Вызывает DrawZoneButton(EffectorComponent, InView, InPDI, InOutIconIndex, HandleTypeInnerZone, FAvaVisualizerBase::Active)
290   Операция — InOutIconIndex++
293 Вызывает DrawZoneButton(EffectorComponent, InView, InPDI, InOutIconIndex, HandleTypeOuterZone, FAvaVisualizerBase::Active)
294 Операция — InOutIconIndex++
296 Если (EffectorComponent->GetActiveType<UCEEffectorRadialType>())
298   Вызывает DrawZoneButton(EffectorComponent, InView, InPDI, InOutIconIndex, HandleTypeAngle, FAvaVisualizerBase::Active)
299   Операция — InOutIconIndex++
302 Если (EffectorComponent->GetActiveType<UCEEffectorTorusType>())
304   Вызывает DrawZoneButton(EffectorComponent, InView, InPDI, InOutIconIndex, HandleTypeRadius, FAvaVisualizerBase::Active)
305   Операция — InOutIconIndex++
```

<a id="sym-831527"></a>

## FAvaEffectorActorVisualizer::DrawVisualizationNotEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 309 · function

```
void FAvaEffectorActorVisualizer::DrawVisualizationNotEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

AST · строки 309–340

```
311 Вызывает Super::DrawVisualizationNotEditing(InComponent, InView, InPDI, InOutIconIndex)
313 Объявляет — const UCEEffectorComponent* EffectorComponent = Cast<UCEEffectorComponent>(InComponent);
315 Если (!EffectorComponent)
317   Завершает вызов без значения
320 Если (!EffectorComponent->GetActiveType<UCEEffectorPlaneType>())
322   Вызывает DrawZoneButton(EffectorComponent, InView, InPDI, InOutIconIndex, HandleTypeInnerZone, FAvaVisualizerBase::Inactive)
323   Операция — InOutIconIndex++
326 Вызывает DrawZoneButton(EffectorComponent, InView, InPDI, InOutIconIndex, HandleTypeOuterZone, FAvaVisualizerBase::Inactive)
327 Операция — InOutIconIndex++
329 Если (EffectorComponent->GetActiveType<UCEEffectorRadialType>())
331   Вызывает DrawZoneButton(EffectorComponent, InView, InPDI, InOutIconIndex, HandleTypeAngle, FAvaVisualizerBase::Inactive)
332   Операция — InOutIconIndex++
335 Если (EffectorComponent->GetActiveType<UCEEffectorTorusType>())
337   Вызывает DrawZoneButton(EffectorComponent, InView, InPDI, InOutIconIndex, HandleTypeRadius, FAvaVisualizerBase::Inactive)
338   Операция — InOutIconIndex++
```

<a id="sym-831528"></a>

## FAvaEffectorActorVisualizer::GetHandleZoneLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 342 · function

```
FVector FAvaEffectorActorVisualizer::GetHandleZoneLocation(const UCEEffectorComponent * InEffectorComponent,int32 InHandleType) const
```

AST · строки 342–430

```
344 Объявляет — const FVector EffectorScale = InEffectorComponent->GetComponentScale();
345 Объявляет — const FRotator EffectorRotation = InEffectorComponent->GetComponentRotation();
346 Объявляет — FVector OutLocation = InEffectorComponent->GetComponentLocation();
349 Объявляет — constexpr float MinHandleOffset = 50.f;
350 Объявляет — constexpr float MaxHandleOffset = 100.f;
352 Если (UCEEffectorBoxType* BoxType = InEffectorComponent->GetActiveType<UCEEffectorBoxType>())
354   Если (InHandleType == HandleTypeInnerZone)
356     Обновляет OutLocation операцией += с EffectorRotation.RotateVector(BoxType->GetInnerExtent()) * EffectorScale
358   Иначе
358     Если (InHandleType == HandleTypeOuterZone)
360       Обновляет OutLocation операцией += с EffectorRotation.RotateVector(BoxType->GetOuterExtent()) * EffectorScale
363 Иначе
363   Если (UCEEffectorPlaneType* PlaneType = InEffectorComponent->GetActiveType<UCEEffectorPlaneType>())
365     Если (InHandleType == HandleTypeInnerZone || InHandleType == HandleTypeOuterZone)
368       Объявляет — const float ComponentScale = (EffectorRotation.RotateVector(-FVector::YAxisVector) * EffectorScale).Length();
369       Объявляет — const FVector HandleAxis = EffectorRotation.RotateVector(FVector::YAxisVector);
371       Обновляет OutLocation операцией += с HandleAxis * (PlaneType->GetPlaneSpacing() / 2) * ComponentScale
374   Иначе
374     Если (UCEEffectorSphereType* SphereType = InEffectorComponent->GetActiveType<UCEEffectorSphereType>())
376       Объявляет — const float MinComponentScale = FMath::Min<float>(FMath::Min<float>(EffectorScale.X, EffectorScale.Y), EffectorScale.Z);
377       Объявляет — const FVector HandleAxis = EffectorRotation.RotateVector(FVector::YAxisVector);
379       Если (InHandleType == HandleTypeInnerZone)
381         Обновляет OutLocation операцией += с FVector::Max(HandleAxis * SphereType->GetInnerRadius(), HandleAxis * MinHandleOffset) * MinComponentScale
383       Иначе
383         Если (InHandleType == HandleTypeOuterZone)
385           Обновляет OutLocation операцией += с FVector::Max(HandleAxis * SphereType->GetOuterRadius(), HandleAxis * MaxHandleOffset) * MinComponentScale
388     Иначе
388       Если (UCEEffectorRadialType* RadialType = InEffectorComponent->GetActiveType<UCEEffectorRadialType>())
390         Объявляет — const float MinComponentScale = FMath::Min<float>(FMath::Min<float>(EffectorScale.X, EffectorScale.Y), EffectorScale.Z);
391         Объявляет — const FVector UpHandleAxis = EffectorRotation.RotateVector(FVector::ZAxisVector);
392         Объявляет — const FVector RightHandleAxis = EffectorRotation.RotateVector(FVector::YAxisVector);
394         Если (InHandleType == HandleTypeInnerZone)
396           Обновляет OutLocation операцией += с FVector::Max(RightHandleAxis * RadialType->GetRadialMinRadius(), RightHandleAxis * MinHandleOffset) * MinComponentScale
398         Иначе
398           Если (InHandleType == HandleTypeOuterZone)
400             Обновляет OutLocation операцией += с FVector::Max(RightHandleAxis * RadialType->GetRadialMaxRadius(), RightHandleAxis * MaxHandleOffset) * MinComponentScale
402           Иначе
402             Если (InHandleType == HandleTypeAngle)
404               Обновляет OutLocation операцией += с UpHandleAxis * MaxHandleOffset * MinComponentScale
407       Иначе
407         Если (UCEEffectorTorusType* TorusType = InEffectorComponent->GetActiveType<UCEEffectorTorusType>())
409           Объявляет — const float MinComponentScale = FMath::Min<float>(FMath::Min<float>(EffectorScale.X, EffectorScale.Y), EffectorScale.Z);
410           Объявляет — const FVector UpHandleAxis = EffectorRotation.RotateVector(FVector::ZAxisVector);
411           Объявляет — const FVector RightHandleAxis = EffectorRotation.RotateVector(FVector::YAxisVector);
413           Если (InHandleType == HandleTypeInnerZone)
415             Обновляет OutLocation операцией += с RightHandleAxis * TorusType->GetTorusRadius() + FVector::Max(UpHandleAxis * TorusType->GetTorusInnerRadius(), UpHandleAxis * MinHandleOffset) * MinComponentScale
418           Иначе
418             Если (InHandleType == HandleTypeOuterZone)
420               Обновляет OutLocation операцией += с RightHandleAxis * TorusType->GetTorusRadius() + FVector::Max(UpHandleAxis * TorusType->GetTorusOuterRadius(), UpHandleAxis * MaxHandleOffset) * MinComponentScale
423             Иначе
423               Если (InHandleType == HandleTypeRadius)
425                 Обновляет OutLocation операцией += с FVector::Max(RightHandleAxis * TorusType->GetTorusRadius(), RightHandleAxis * MinHandleOffset) * MinComponentScale
429 Возвращает OutLocation
```

<a id="sym-831529"></a>

## FAvaEffectorActorVisualizer::DrawZoneButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 432 · function

```
void FAvaEffectorActorVisualizer::DrawZoneButton(const UCEEffectorComponent * InEffectorComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 InIconIndex,int32 InHandleType,FLinearColor InColor) const
```

AST · строки 432–450

```
434 Объявляет — UTexture2D* ZoneSprite = IAvalancheComponentVisualizersModule::Get().GetSettings()->GetVisualizerSprite(UE::AvaShapes::BevelSprite);
436 Если (!ZoneSprite || !ZoneSprite->GetResource())
438   Завершает вызов без значения
441 Объявляет — FVector IconLocation;
442 Объявляет — float IconSize;
443 Вызывает GetIconMetrics(InView, InIconIndex, IconLocation, IconSize)
445 Записывает в IconLocation значение GetHandleZoneLocation(InEffectorComponent, InHandleType)
447 Вызывает InPDI->SetHitProxy(new HAvaEffectorActorZoneHitProxy(InEffectorComponent, InHandleType))
448 Вызывает InPDI->DrawSprite(IconLocation, IconSize, IconSize, ZoneSprite->GetResource(), InColor, SDPG_Foreground, 0, 0, 0, 0, SE_BLEND_Opaque)
449 Вызывает InPDI->SetHitProxy(nullptr)
```

<a id="sym-831530"></a>

## FAvaEffectorActorVisualizer::GetEditedComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 452 · function

```
UActorComponent * FAvaEffectorActorVisualizer::GetEditedComponent() const
```

Возвращает результат EffectorComponentWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает EffectorComponentWeak.Get()
```

<a id="sym-831531"></a>

## FAvaEffectorActorVisualizer::GatherEditableProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 457 · function

```
TMap<UObject *,TArray<FProperty * >> FAvaEffectorActorVisualizer::GatherEditableProperties(UObject * InObject) const
```

AST · строки 457–484

```
459 Если (const UCEEffectorComponent* EffectorComponent = Cast<UCEEffectorComponent>(InObject))
461   Если (UCEEffectorSphereType* SphereType = EffectorComponent->GetActiveType<UCEEffectorSphereType>())
463     Возвращает {{SphereType, {InnerRadiusProperty, OuterRadiusProperty}}}
465   Иначе
465     Если (UCEEffectorBoxType* BoxType = EffectorComponent->GetActiveType<UCEEffectorBoxType>())
467       Возвращает {{BoxType, {InnerExtentProperty, OuterExtentProperty}}}
469     Иначе
469       Если (UCEEffectorPlaneType* PlaneType = EffectorComponent->GetActiveType<UCEEffectorPlaneType>())
471         Возвращает {{PlaneType, {PlaneSpacingProperty}}}
473       Иначе
473         Если (UCEEffectorRadialType* RadialType = EffectorComponent->GetActiveType<UCEEffectorRadialType>())
475           Возвращает {{RadialType, {RadialAngleProperty, RadialMinRadiusProperty, RadialMaxRadiusProperty}}}
477         Иначе
477           Если (UCEEffectorTorusType* TorusType = EffectorComponent->GetActiveType<UCEEffectorTorusType>())
479             Возвращает {{TorusType, {TorusRadiusProperty, TorusInnerRadiusProperty, TorusOuterRadiusProperty}}}
483 Возвращает {}
```

<a id="sym-831532"></a>

## FAvaEffectorActorVisualizer::VisProxyHandleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 486 · function

```
bool FAvaEffectorActorVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * InVisProxy,const FViewportClick & InClick)
```

AST · строки 486–512

```
488 Если (InClick.GetKey() != EKeys::LeftMouseButton)
490   Вызывает EndEditing()
491   Возвращает Super::VisProxyHandleClick(InViewportClient, InVisProxy, InClick)
494 Объявляет — UActorComponent* Component = const_cast<UActorComponent*>(InVisProxy->Component.Get());
496 Если (!Component || !Component->IsA<UCEEffectorComponent>())
498   Возвращает Super::VisProxyHandleClick(InViewportClient, InVisProxy, InClick)
501 Если (InVisProxy->IsA(HAvaEffectorActorZoneHitProxy::StaticGetType()))
503   Вызывает EndEditing()
504   Записывает в EffectorComponentWeak значение Cast<UCEEffectorComponent>(Component)
505   Записывает в EditingHandleType значение static_cast<HAvaEffectorActorZoneHitProxy*>(InVisProxy)->HandleType
506   Вызывает StartEditing(InViewportClient, Component)
508   Возвращает true
511 Возвращает Super::VisProxyHandleClick(InViewportClient, InVisProxy, InClick)
```

<a id="sym-831533"></a>

## FAvaEffectorActorVisualizer::GetWidgetLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 514 · function

```
bool FAvaEffectorActorVisualizer::GetWidgetLocation(const FEditorViewportClient * InViewportClient,FVector & OutLocation) const
```

AST · строки 514–523

```
516 Если (const UCEEffectorComponent* EffectorComponent = EffectorComponentWeak.Get())
518   Записывает в OutLocation значение GetHandleZoneLocation(EffectorComponent, EditingHandleType)
519   Возвращает true
522 Возвращает Super::GetWidgetLocation(InViewportClient, OutLocation)
```

<a id="sym-831534"></a>

## FAvaEffectorActorVisualizer::GetWidgetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 525 · function

```
bool FAvaEffectorActorVisualizer::GetWidgetMode(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode & OutMode) const
```

AST · строки 525–543

```
528 Если (EditingHandleType == HandleTypeInnerZone || EditingHandleType == HandleTypeOuterZone || EditingHandleType == HandleTypeRadius)
532   Записывает в OutMode значение UE::Widget::EWidgetMode::WM_Translate
533   Возвращает true
536 Если (EditingHandleType == HandleTypeAngle)
538   Записывает в OutMode значение UE::Widget::EWidgetMode::WM_Rotate
539   Возвращает true
542 Возвращает Super::GetWidgetMode(InViewportClient, OutMode)
```

<a id="sym-831535"></a>

## FAvaEffectorActorVisualizer::GetWidgetAxisList

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 545 · function

```
bool FAvaEffectorActorVisualizer::GetWidgetAxisList(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

AST · строки 545–591

```
548 Если (UCEEffectorComponent* EffectorComponent = EffectorComponentWeak.Get())
550   Если (EditingHandleType == HandleTypeInnerZone || EditingHandleType == HandleTypeOuterZone)
553     Если (!!EffectorComponent->GetActiveType<UCEEffectorTorusType>())
555       Записывает в OutAxisList значение EAxisList::Type::Z
557     Иначе
557       Если (!!EffectorComponent->GetActiveType<UCEEffectorBoxType>())
559         Записывает в OutAxisList значение EAxisList::Type::XYZ
561       Иначе
563         Записывает в OutAxisList значение EAxisList::Type::Y
566     Возвращает true
569   Если (EditingHandleType == HandleTypeRadius)
571     Если (!!EffectorComponent->GetActiveType<UCEEffectorTorusType>())
573       Записывает в OutAxisList значение EAxisList::Type::Y
576     Возвращает true
579   Если (EditingHandleType == HandleTypeAngle)
581     Если (!!EffectorComponent->GetActiveType<UCEEffectorRadialType>())
583       Записывает в OutAxisList значение EAxisList::Type::Z
586     Возвращает true
590 Возвращает Super::GetWidgetAxisList(InViewportClient, InWidgetMode, OutAxisList)
```

<a id="sym-831536"></a>

## FAvaEffectorActorVisualizer::GetWidgetAxisListDragOverride

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 593 · function

```
bool FAvaEffectorActorVisualizer::GetWidgetAxisListDragOverride(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

AST · строки 593–635

```
596 Если (UCEEffectorComponent* EffectorComponent = EffectorComponentWeak.Get())
598   Если (EditingHandleType == HandleTypeInnerZone || EditingHandleType == HandleTypeOuterZone)
601     Если (!!EffectorComponent->GetActiveType<UCEEffectorTorusType>())
603       Записывает в OutAxisList значение EAxisList::Type::Z
604       Возвращает true
607     Если (!EffectorComponent->GetActiveType<UCEEffectorBoxType>())
609       Записывает в OutAxisList значение EAxisList::Type::Y
610       Возвращает true
614   Если (EditingHandleType == HandleTypeRadius)
616     Если (!!EffectorComponent->GetActiveType<UCEEffectorTorusType>())
618       Записывает в OutAxisList значение EAxisList::Type::Y
619       Возвращает true
623   Если (EditingHandleType == HandleTypeAngle)
625     Если (!!EffectorComponent->GetActiveType<UCEEffectorRadialType>())
627       Записывает в OutAxisList значение EAxisList::Type::Z
630     Возвращает true
634 Возвращает Super::GetWidgetAxisListDragOverride(InViewportClient, InWidgetMode, OutAxisList)
```

<a id="sym-831537"></a>

## FAvaEffectorActorVisualizer::ResetValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 637 · function

```
bool FAvaEffectorActorVisualizer::ResetValue(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy)
```

AST · строки 637–754

```
639 Если (!InHitProxy->IsA(HAvaEffectorActorZoneHitProxy::StaticGetType()))
641   Возвращает Super::ResetValue(InViewportClient, InHitProxy)
644 Объявляет — const HAvaEffectorActorZoneHitProxy* ComponentHitProxy = static_cast<HAvaEffectorActorZoneHitProxy*>(InHitProxy);
645 Объявляет — UActorComponent* Component = const_cast<UActorComponent*>(ComponentHitProxy->Component.Get());
647 Если (!Component || !Component->IsA<UCEEffectorComponent>())
649   Возвращает Super::ResetValue(InViewportClient, InHitProxy)
652 Если (UCEEffectorComponent* EffectorComponent = Cast<UCEEffectorComponent>(Component))
654   Объявляет — const int32 HandleType = ComponentHitProxy->HandleType;
656   Объявляет — FScopedTransaction Transaction(LOCTEXT("VisualizerResetValue", "Visualizer Reset Value"));
658   Если (UCEEffectorBoxType* BoxType = EffectorComponent->GetActiveType<UCEEffectorBoxType>())
660     Если (HandleType == HandleTypeInnerZone)
662       Вызывает ModifyProperty(BoxType, InnerExtentProperty, EPropertyChangeType::ValueSet, [&BoxType]() { BoxType->SetInnerExtent(FVector(50.f)); })
667     Иначе
667       Если (HandleType == HandleTypeOuterZone)
669         Вызывает ModifyProperty(BoxType, OuterExtentProperty, EPropertyChangeType::ValueSet, [&BoxType]() { BoxType->SetOuterExtent(FVector(200.f)); })
675   Иначе
675     Если (UCEEffectorPlaneType* PlaneType = EffectorComponent->GetActiveType<UCEEffectorPlaneType>())
677       Если (HandleType == HandleTypeInnerZone || HandleType == HandleTypeOuterZone)
680         Вызывает ModifyProperty(PlaneType, PlaneSpacingProperty, EPropertyChangeType::ValueSet, [&PlaneType]() { PlaneType->SetPlaneSpacing(200.f); })
686     Иначе
686       Если (UCEEffectorSphereType* SphereType = EffectorComponent->GetActiveType<UCEEffectorSphereType>())
688         Если (HandleType == HandleTypeInnerZone)
690           Вызывает ModifyProperty(SphereType, InnerRadiusProperty, EPropertyChangeType::ValueSet, [&SphereType]() { SphereType->SetInnerRadius(50.f); })
695         Иначе
695           Если (HandleType == HandleTypeOuterZone)
697             Вызывает ModifyProperty(SphereType, OuterRadiusProperty, EPropertyChangeType::ValueSet, [&SphereType]() { SphereType->SetOuterRadius(200.f); })
703       Иначе
703         Если (UCEEffectorRadialType* RadialType = EffectorComponent->GetActiveType<UCEEffectorRadialType>())
705           Если (HandleType == HandleTypeInnerZone)
707             Вызывает ModifyProperty(RadialType, RadialMinRadiusProperty, EPropertyChangeType::ValueSet, [&RadialType]() { RadialType->SetRadialMinRadius(0.f); })
712           Иначе
712             Если (HandleType == HandleTypeOuterZone)
714               Вызывает ModifyProperty(RadialType, RadialMaxRadiusProperty, EPropertyChangeType::ValueSet, [&RadialType]() { RadialType->SetRadialMaxRadius(1000.f); })
719             Иначе
719               Если (HandleType == HandleTypeAngle)
721                 Вызывает ModifyProperty(RadialType, RadialAngleProperty, EPropertyChangeType::ValueSet, [&RadialType]() { RadialType->SetRadialAngle(180.f); })
727         Иначе
727           Если (UCEEffectorTorusType* TorusType = EffectorComponent->GetActiveType<UCEEffectorTorusType>())
729             Если (HandleType == HandleTypeInnerZone)
731               Вызывает ModifyProperty(TorusType, TorusInnerRadiusProperty, EPropertyChangeType::ValueSet, [&TorusType]() { TorusType->SetTorusInnerRadius(50.f); })
736             Иначе
736               Если (HandleType == HandleTypeOuterZone)
738                 Вызывает ModifyProperty(TorusType, TorusOuterRadiusProperty, EPropertyChangeType::ValueSet, [&TorusType]() { TorusType->SetTorusOuterRadius(200.f); })
743               Иначе
743                 Если (HandleType == HandleTypeRadius)
745                   Вызывает ModifyProperty(TorusType, TorusRadiusProperty, EPropertyChangeType::ValueSet, [&TorusType]() { TorusType->SetTorusRadius(250.f); })
753 Возвращает true
```

<a id="sym-831538"></a>

## FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c80c02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 663 · function

```
FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c80c02()
```

Лямбда AST · строки 663–665

```
662 Захват лямбды — [&BoxType]
664 Вызывает BoxType->SetInnerExtent(FVector(50.f))
```

<a id="sym-831539"></a>

## FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c80d02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 670 · function

```
FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c80d02()
```

Лямбда AST · строки 670–672

```
669 Захват лямбды — [&BoxType]
671 Вызывает BoxType->SetOuterExtent(FVector(200.f))
```

<a id="sym-831540"></a>

## FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c80e02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 681 · function

```
FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c80e02()
```

Лямбда AST · строки 681–683

```
680 Захват лямбды — [&PlaneType]
682 Вызывает PlaneType->SetPlaneSpacing(200.f)
```

<a id="sym-831541"></a>

## FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c80f02

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 691 · function

```
FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c80f02()
```

Лямбда AST · строки 691–693

```
690 Захват лямбды — [&SphereType]
692 Вызывает SphereType->SetInnerRadius(50.f)
```

<a id="sym-831542"></a>

## FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c81002

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 698 · function

```
FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c81002()
```

Лямбда AST · строки 698–700

```
697 Захват лямбды — [&SphereType]
699 Вызывает SphereType->SetOuterRadius(200.f)
```

<a id="sym-831543"></a>

## FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c81102

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 708 · function

```
FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c81102()
```

Лямбда AST · строки 708–710

```
707 Захват лямбды — [&RadialType]
709 Вызывает RadialType->SetRadialMinRadius(0.f)
```

<a id="sym-831544"></a>

## FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c81202

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 715 · function

```
FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c81202()
```

Лямбда AST · строки 715–717

```
714 Захват лямбды — [&RadialType]
716 Вызывает RadialType->SetRadialMaxRadius(1000.f)
```

<a id="sym-831545"></a>

## FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c81302

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 722 · function

```
FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c81302()
```

Лямбда AST · строки 722–724

```
721 Захват лямбды — [&RadialType]
723 Вызывает RadialType->SetRadialAngle(180.f)
```

<a id="sym-831546"></a>

## FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c81402

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 732 · function

```
FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c81402()
```

Лямбда AST · строки 732–734

```
731 Захват лямбды — [&TorusType]
733 Вызывает TorusType->SetTorusInnerRadius(50.f)
```

<a id="sym-831547"></a>

## FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c81502

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 739 · function

```
FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c81502()
```

Лямбда AST · строки 739–741

```
738 Захват лямбды — [&TorusType]
740 Вызывает TorusType->SetTorusOuterRadius(200.f)
```

<a id="sym-831548"></a>

## FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c81602

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 746 · function

```
FAvaEffectorActorVisualizer::ResetValue::__anonc26fd7c81602()
```

Лямбда AST · строки 746–748

```
745 Захват лямбды — [&TorusType]
747 Вызывает TorusType->SetTorusRadius(250.f)
```

<a id="sym-831549"></a>

## FAvaEffectorActorVisualizer::IsEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 756 · function

```
bool FAvaEffectorActorVisualizer::IsEditing() const
```

AST · строки 756–764

```
758 Если (EditingHandleType != INDEX_NONE)
760   Возвращает true
763 Возвращает Super::IsEditing()
```

<a id="sym-831550"></a>

## FAvaEffectorActorVisualizer::EndEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.cpp, строка 766 · function

```
void FAvaEffectorActorVisualizer::EndEditing()
```

AST · строки 766–772

```
768 Вызывает Super::EndEditing()
770 Вызывает EffectorComponentWeak.Reset()
771 Записывает в EditingHandleType значение INDEX_NONE
```

<a id="sym-831551"></a>

## HAvaEffectorActorZoneHitProxy::DECLARE_HIT_PROXY

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 10 · prototype

```
HAvaEffectorActorZoneHitProxy::DECLARE_HIT_PROXY()
```

[Одноимённые определения макроса](macros.md#macro-321)

<a id="sym-831552"></a>

## HAvaEffectorActorZoneHitProxy::HAvaEffectorActorZoneHitProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 12 · function

```
HAvaEffectorActorZoneHitProxy::HAvaEffectorActorZoneHitProxy(const UActorComponent * InComponent,int32 InHandleType)
```

AST · строки 12–15

```
13 Инициализирует — : HAvaHitProxy(InComponent) , HandleType(InHandleType)
15 Пустое тело функции.
```

<a id="sym-831553"></a>

## FAvaEffectorActorVisualizer::FAvaEffectorActorVisualizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 26 · prototype

```
FAvaEffectorActorVisualizer::FAvaEffectorActorVisualizer()
```

[Разбор связанной реализации](symbols-0832.md#sym-831511)

<a id="sym-831554"></a>

## FAvaEffectorActorVisualizer::GetEditedComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 29 · prototype

```
UActorComponent * FAvaEffectorActorVisualizer::GetEditedComponent() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831530)

Комментарий исходника

```
~ Begin FAvaVisualizerBase
```

<a id="sym-831555"></a>

## FAvaEffectorActorVisualizer::GatherEditableProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 30 · prototype

```
TMap<UObject *,TArray<FProperty * >> FAvaEffectorActorVisualizer::GatherEditableProperties(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831531)

<a id="sym-831556"></a>

## FAvaEffectorActorVisualizer::VisProxyHandleClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 31 · prototype

```
bool FAvaEffectorActorVisualizer::VisProxyHandleClick(FEditorViewportClient * InViewportClient,HComponentVisProxy * InVisProxy,const FViewportClick & InClick)
```

[Разбор связанной реализации](symbols-0832.md#sym-831532)

<a id="sym-831557"></a>

## FAvaEffectorActorVisualizer::GetWidgetLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 32 · prototype

```
bool FAvaEffectorActorVisualizer::GetWidgetLocation(const FEditorViewportClient * InViewportClient,FVector & OutLocation) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831533)

<a id="sym-831558"></a>

## FAvaEffectorActorVisualizer::GetWidgetMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 33 · prototype

```
bool FAvaEffectorActorVisualizer::GetWidgetMode(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode & OutMode) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831534)

<a id="sym-831559"></a>

## FAvaEffectorActorVisualizer::GetWidgetAxisList

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 34 · prototype

```
bool FAvaEffectorActorVisualizer::GetWidgetAxisList(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831535)

<a id="sym-831560"></a>

## FAvaEffectorActorVisualizer::GetWidgetAxisListDragOverride

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 35 · prototype

```
bool FAvaEffectorActorVisualizer::GetWidgetAxisListDragOverride(const FEditorViewportClient * InViewportClient,UE::Widget::EWidgetMode InWidgetMode,EAxisList::Type & OutAxisList) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831536)

<a id="sym-831561"></a>

## FAvaEffectorActorVisualizer::ResetValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 36 · prototype

```
bool FAvaEffectorActorVisualizer::ResetValue(FEditorViewportClient * InViewportClient,HHitProxy * InHitProxy)
```

[Разбор связанной реализации](symbols-0832.md#sym-831537)

<a id="sym-831562"></a>

## FAvaEffectorActorVisualizer::IsEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 37 · prototype

```
bool FAvaEffectorActorVisualizer::IsEditing() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831549)

<a id="sym-831563"></a>

## FAvaEffectorActorVisualizer::EndEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 38 · prototype

```
void FAvaEffectorActorVisualizer::EndEditing()
```

[Разбор связанной реализации](symbols-0832.md#sym-831550)

<a id="sym-831564"></a>

## FAvaEffectorActorVisualizer::StoreInitialValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 39 · prototype

```
void FAvaEffectorActorVisualizer::StoreInitialValues()
```

[Разбор связанной реализации](symbols-0832.md#sym-831512)

<a id="sym-831565"></a>

## FAvaEffectorActorVisualizer::GetComponentBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 40 · prototype

```
FBox FAvaEffectorActorVisualizer::GetComponentBounds(const UActorComponent * InComponent) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831513)

<a id="sym-831566"></a>

## FAvaEffectorActorVisualizer::HandleInputDeltaInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 41 · prototype

```
bool FAvaEffectorActorVisualizer::HandleInputDeltaInternal(FEditorViewportClient * InViewportClient,FViewport * InViewport,const FVector & InAccumulatedTranslation,const FRotator & InAccumulatedRotation,const FVector & InAccumulatedScale)
```

[Разбор связанной реализации](symbols-0832.md#sym-831514)

<a id="sym-831567"></a>

## FAvaEffectorActorVisualizer::DrawVisualizationEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 42 · prototype

```
void FAvaEffectorActorVisualizer::DrawVisualizationEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

[Разбор связанной реализации](symbols-0832.md#sym-831526)

<a id="sym-831568"></a>

## FAvaEffectorActorVisualizer::DrawVisualizationNotEditing

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 43 · prototype

```
void FAvaEffectorActorVisualizer::DrawVisualizationNotEditing(const UActorComponent * InComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 & InOutIconIndex)
```

[Разбор связанной реализации](symbols-0832.md#sym-831527)

<a id="sym-831569"></a>

## FAvaEffectorActorVisualizer::GetEffectorComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 46 · function

```
UCEEffectorComponent * FAvaEffectorActorVisualizer::GetEffectorComponent() const
```

Возвращает результат EffectorComponentWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает EffectorComponentWeak.Get()
```

<a id="sym-831570"></a>

## FAvaEffectorActorVisualizer::GetHandleZoneLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 52 · prototype

```
FVector FAvaEffectorActorVisualizer::GetHandleZoneLocation(const UCEEffectorComponent * InEffectorComponent,int32 InHandleType) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831528)

<a id="sym-831571"></a>

## FAvaEffectorActorVisualizer::DrawZoneButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorActorVis.h, строка 53 · prototype

```
void FAvaEffectorActorVisualizer::DrawZoneButton(const UCEEffectorComponent * InEffectorComponent,const FSceneView * InView,FPrimitiveDrawInterface * InPDI,int32 InIconIndex,int32 InHandleType,FLinearColor InColor) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831529)

<a id="sym-831572"></a>

## FAvaEffectorEditorOutlinerContextMenu::OnExtendOutlinerContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorEditorOutlinerContextMenu.cpp, строка 14 · function

```
void FAvaEffectorEditorOutlinerContextMenu::OnExtendOutlinerContextMenu(UToolMenu * InToolMenu)
```

AST · строки 14–54

```
16 Если (!InToolMenu)
18   Завершает вызов без значения
21 Объявляет — const UAvaOutlinerItemsContext* OutlinerItemsContext = InToolMenu->Context.FindContext<UAvaOutlinerItemsContext>();
23 Если (!IsValid(OutlinerItemsContext))
25   Завершает вызов без значения
28 Объявляет — UCEEditorEffectorSubsystem* EffectorSubsystem = UCEEditorEffectorSubsystem::Get();
30 Если (!IsValid(EffectorSubsystem))
32   Завершает вызов без значения
35 Объявляет — TSet<UObject*> ContextObjects;
36 Вызывает GetContextObjects(OutlinerItemsContext, ContextObjects)
38 Если (ContextObjects.IsEmpty())
40   Завершает вызов без значения
43 Объявляет — const FCEEditorEffectorMenuContext Context(ContextObjects);
44 Объявляет — FCEEditorEffectorMenuOptions Options( { ECEEditorEffectorMenuType::Enable , ECEEditorEffectorMenuType::Disable } );
50 Вызывает Options.UseTransact(true)
51 Вызывает Options.CreateSubMenu(true)
53 Вызывает EffectorSubsystem->FillEffectorMenu(InToolMenu, Context, Options)
```

<a id="sym-831573"></a>

## FAvaEffectorEditorOutlinerContextMenu::GetContextObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorEditorOutlinerContextMenu.cpp, строка 56 · function

```
void FAvaEffectorEditorOutlinerContextMenu::GetContextObjects(const UAvaOutlinerItemsContext * InContext,TSet<UObject * > & OutObjects)
```

AST · строки 56–92

```
58 Вызывает OutObjects.Empty()
60 Если (!IsValid(InContext) || InContext->GetItems().IsEmpty())
62   Завершает вызов без значения
65 Перебор — for (const FAvaOutlinerItemWeakPtr& ItemWeak : InContext->GetItems())
67   Объявляет — const TSharedPtr<IAvaOutlinerItem> Item = ItemWeak.Pin();
70   Если (const FAvaOutlinerActor* ActorItem = Item->CastTo<FAvaOutlinerActor>())
72     Если (AActor* Actor = ActorItem->GetActor())
74       Если (Actor->FindComponentByClass<UCEEffectorComponent>())
76         Вызывает OutObjects.Add(Actor)
81   Иначе
81     Если (const FAvaOutlinerComponent* ComponentItem = Item->CastTo<FAvaOutlinerComponent>())
83       Если (USceneComponent* Component = ComponentItem->GetComponent())
85         Если (Component->IsA<UCEEffectorComponent>())
87           Вызывает OutObjects.Add(Component)
```

<a id="sym-831574"></a>

## FAvaEffectorEditorOutlinerContextMenu::OnExtendOutlinerContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorEditorOutlinerContextMenu.h, строка 17 · prototype

```
void FAvaEffectorEditorOutlinerContextMenu::OnExtendOutlinerContextMenu(UToolMenu * InToolMenu)
```

[Разбор связанной реализации](symbols-0832.md#sym-831572)

Комментарий исходника

```
Extend outliner context menu
```

<a id="sym-831575"></a>

## FAvaEffectorEditorOutlinerContextMenu::GetContextObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheEffectorsEditor/Private/Effector/AvaEffectorEditorOutlinerContextMenu.h, строка 20 · prototype

```
void FAvaEffectorEditorOutlinerContextMenu::GetContextObjects(const UAvaOutlinerItemsContext * InContext,TSet<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0832.md#sym-831573)

Комментарий исходника

```
Gets all pertinent context object in this context
```

<a id="sym-831576"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Private/ScreenshotFunctionalTestAvalanche.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogScreenshotAvalanche,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-831577"></a>

## AScreenshotFunctionalTestAvalanche::AScreenshotFunctionalTestAvalanche

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Private/ScreenshotFunctionalTestAvalanche.cpp, строка 17 · function

```
AScreenshotFunctionalTestAvalanche::AScreenshotFunctionalTestAvalanche(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–32

```
18 Инициализирует — : Super(ObjectInitializer) , AntiAliasingOverride(TEXT("r.AntiAliasingMethod")) , AutoExposureOverride(TEXT("r.DefaultFeature.AutoExposure")) , MotionBlurOverride(TEXT("r.DefaultFeature.MotionBlur")) , MotionBlurQualityOverride(TEXT("r.MotionBlurQuality")) , ContactShadowsOverride(TEXT("r.ContactShadows")) , ScreenSpaceReflectionQualityOverride(TEXT("r.SSR.Quality")) , EyeAdaptationQualityOverride(TEXT("r.EyeAdaptationQuality")) , TonemapperGammaOverride(TEXT("r.TonemapperGamma")) , ScreenPercentageOverride(TEXT("r.ScreenPercentage")) , DynamicResTestScreenPercentageOverride(TEXT("r.DynamicRes.TestScreenPercentage")) , DynamicResOperationModeOverride(TEXT("r.DynamicRes.OperationMode")) , SecondaryScreenPercentageOverride(TEXT("r.SecondaryScreenPercentage.GameViewport"))
31 Пустое тело функции.
```

<a id="sym-831578"></a>

## AScreenshotFunctionalTestAvalanche::PrepareTest

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Private/ScreenshotFunctionalTestAvalanche.cpp, строка 34 · function

```
void AScreenshotFunctionalTestAvalanche::PrepareTest()
```

AST · строки 34–45

```
38 Вызывает ApplyAvalancheRenderingOverrides()
41 Записывает в ActorWaitStartTime значение GetWorld()->GetTimeSeconds()
44 Вызывает Super::PrepareTest()
```

<a id="sym-831579"></a>

## AScreenshotFunctionalTestAvalanche::RequestScreenshot

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Private/ScreenshotFunctionalTestAvalanche.cpp, строка 47 · function

```
void AScreenshotFunctionalTestAvalanche::RequestScreenshot()
```

AST · строки 47–56

```
50 Вызывает Super::RequestScreenshot()
55 Вызывает FScreenshotRequest::OnScreenshotCaptured().AddUObject(this, &AScreenshotFunctionalTestAvalanche::OnScreenShotCaptured)
```

<a id="sym-831580"></a>

## AScreenshotFunctionalTestAvalanche::OnScreenShotCaptured

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Private/ScreenshotFunctionalTestAvalanche.cpp, строка 58 · function

```
void AScreenshotFunctionalTestAvalanche::OnScreenShotCaptured(int32 InSizeX,int32 InSizeY,const TArray<FColor> & InImageData)
```

AST · строки 58–70

```
61 Объявляет — UGameViewportClient* GameViewportClient = AutomationCommon::GetAnyGameViewportClient();
62 Если (GameViewportClient)
64   Вызывает GameViewportClient->OnScreenshotCaptured().RemoveAll(this)
66 Вызывает FScreenshotRequest::OnScreenshotCaptured().RemoveAll(this)
69 Вызывает Super::OnScreenShotCaptured(InSizeX, InSizeY, InImageData)
```

<a id="sym-831581"></a>

## AScreenshotFunctionalTestAvalanche::ApplyAvalancheRenderingOverrides

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Private/ScreenshotFunctionalTestAvalanche.cpp, строка 72 · function

```
void AScreenshotFunctionalTestAvalanche::ApplyAvalancheRenderingOverrides()
```

AST · строки 72–125

```
75 Если (ScreenshotOptions.bDisableNoisyRenderingFeatures)
78   Вызывает AntiAliasingOverride.SetOverride(0)
81   Вызывает AutoExposureOverride.SetOverride(0)
84   Вызывает MotionBlurOverride.SetOverride(0)
85   Вызывает MotionBlurQualityOverride.SetOverride(0)
88   Вызывает ScreenSpaceReflectionQualityOverride.SetOverride(0)
91   Вызывает ContactShadowsOverride.SetOverride(0)
94   Вызывает EyeAdaptationQualityOverride.SetOverride(0)
97   Вызывает TonemapperGammaOverride.SetOverride(2.2f)
99 Иначе
99   Если (ScreenshotOptions.bDisableTonemapping)
102     Вызывает EyeAdaptationQualityOverride.SetOverride(0)
103     Вызывает TonemapperGammaOverride.SetOverride(2.2f)
109 Вызывает DynamicResTestScreenPercentageOverride.SetOverride(0)
110 Вызывает DynamicResOperationModeOverride.SetOverride(0)
113 Если (GEngine)
115   Вызывает GEngine->EmitDynamicResolutionEvent(EDynamicResolutionStateEvent::EndFrame)
116   Вызывает GEngine->EmitDynamicResolutionEvent(EDynamicResolutionStateEvent::BeginFrame)
120 Вызывает ScreenPercentageOverride.SetOverride(100.0f)
124 Вызывает SecondaryScreenPercentageOverride.SetOverride(100.0f)
```

<a id="sym-831582"></a>

## AScreenshotFunctionalTestAvalanche::IsReady_Implementation

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Private/ScreenshotFunctionalTestAvalanche.cpp, строка 127 · function

```
bool AScreenshotFunctionalTestAvalanche::IsReady_Implementation()
```

AST · строки 127–183

```
130 Если (!bWaitForActorReady)
132   Возвращает Super::IsReady_Implementation()
136 Если (!Super::IsReady_Implementation())
138   Возвращает false
142 Объявляет — const float CurrentTime = GetWorld()->GetTimeSeconds();
143 Объявляет — const float ElapsedWaitTime = CurrentTime - ActorWaitStartTime;
145 Если (ElapsedWaitTime > MaxActorWaitTime)
147   Вызывает UE_LOGF(LogScreenshotAvalanche, Warning, "Screenshot test '%ls' timed out waiting for actor to be ready after %.2f seconds. Proceeding with screenshot anyway.", *GetName(), ElapsedWaitTime)
150   Возвращает true
154 Объявляет — AActor* Actor = ActorToWaitFor.Get();
155 Если (!Actor)
158   Записывает в Actor значение ActorToWaitFor.LoadSynchronous()
161 Если (!Actor)
163   Вызывает UE_LOGF(LogScreenshotAvalanche, Warning, "Screenshot test '%ls' has bWaitForActorReady enabled but ActorToWaitFor is not set or couldn't be resolved. Proceeding with screenshot.", *GetName())
166   Возвращает true
170 Если (!IsActorFullyInitialized(Actor))
172   Вызывает UE_LOGF(LogScreenshotAvalanche, Verbose, "Screenshot test '%ls' waiting for actor '%ls' to be fully initialized (elapsed: %.2f / %.2f seconds)", *GetName(), *Actor->GetName(), ElapsedWaitTime, MaxActorWaitTime)
175   Возвращает false
178 Вызывает UE_LOGF(LogScreenshotAvalanche, Log, "Screenshot test '%ls' confirmed actor '%ls' is ready after %.2f seconds", *GetName(), *Actor->GetName(), ElapsedWaitTime)
182 Возвращает true
```

<a id="sym-831583"></a>

## AScreenshotFunctionalTestAvalanche::IsActorFullyInitialized

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Private/ScreenshotFunctionalTestAvalanche.cpp, строка 185 · function

```
bool AScreenshotFunctionalTestAvalanche::IsActorFullyInitialized(AActor * Actor) const
```

AST · строки 185–258

```
187 Если (!IsValid(Actor))
189   Возвращает true
193 Если (!Actor->HasActorBegunPlay())
195   Вызывает UE_LOGF(LogScreenshotAvalanche, VeryVerbose, "Actor '%ls' has not completed BeginPlay yet", *Actor->GetName())
197   Возвращает false
201 Объявляет — TArray<UNiagaraComponent*> NiagaraComponents;
202 Вызывает Actor->GetComponents<UNiagaraComponent>(NiagaraComponents)
204 Перебор — for (UNiagaraComponent* NiagaraComp : NiagaraComponents)
206   Если (!IsValid(NiagaraComp))
208     Переходит к следующей итерации — continue;
212   Если (!NiagaraComp->IsActive())
214     Вызывает UE_LOGF(LogScreenshotAvalanche, VeryVerbose, "Actor '%ls': Niagara component '%ls' is not active yet", *Actor->GetName(), *NiagaraComp->GetName())
217     Возвращает false
221   Объявляет — FNiagaraSystemInstanceControllerConstPtr SystemInstanceController = NiagaraComp->GetSystemInstanceController();
222   Если (!SystemInstanceController.IsValid())
224     Вызывает UE_LOGF(LogScreenshotAvalanche, VeryVerbose, "Actor '%ls': Niagara component '%ls' does not have a valid system instance controller yet", *Actor->GetName(), *NiagaraComp->GetName())
227     Возвращает false
232   Объявляет — const float SystemAge = SystemInstanceController->GetAge();
233   Если (SystemAge < 0.1f)
235     Вызывает UE_LOGF(LogScreenshotAvalanche, VeryVerbose, "Actor '%ls': Niagara component '%ls' system is too young (age: %.3f, waiting for at least 0.1s)", *Actor->GetName(), *NiagaraComp->GetName(), SystemAge)
238     Возвращает false
243 Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
244 Вызывает Actor->GetComponents<UPrimitiveComponent>(PrimitiveComponents)
246 Перебор — for (UPrimitiveComponent* PrimComp : PrimitiveComponents)
248   Если (IsValid(PrimComp) && !PrimComp->IsRegistered())
250     Вызывает UE_LOGF(LogScreenshotAvalanche, VeryVerbose, "Actor '%ls': Primitive component '%ls' is not registered yet", *Actor->GetName(), *PrimComp->GetName())
253     Возвращает false
257 Возвращает true
```

<a id="sym-831584"></a>

## AScreenshotFunctionalTestAvalanche::FinishTest

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Private/ScreenshotFunctionalTestAvalanche.cpp, строка 260 · function

```
void AScreenshotFunctionalTestAvalanche::FinishTest(EFunctionalTestResult TestResult,const FString & Message)
```

AST · строки 260–307

```
263 Перебор — for (UNiagaraSystem* NiagaraSystem : RootedNiagaraSystems)
265   Если (IsValid(NiagaraSystem) && NiagaraSystem->IsRooted())
267     Вызывает NiagaraSystem->RemoveFromRoot()
270 Вызывает RootedNiagaraSystems.Reset()
278 Если (UWorld* World = GetWorld())
280   Цикл — for (TObjectIterator<UNiagaraComponent> It; It; ++It)
282     Объявляет — UNiagaraComponent* NiagaraComp = *It;
283     Если (!IsValid(NiagaraComp) || NiagaraComp->GetWorld() != World)
285       Переходит к следующей итерации — continue;
288     Если (UNiagaraSystem* NiagaraSystem = NiagaraComp->GetAsset())
290       Если (!NiagaraSystem->IsRooted())
292         Вызывает NiagaraSystem->AddToRoot()
293         Вызывает RootedNiagaraSystems.Add(NiagaraSystem)
294         Вызывает UE_LOGF(LogScreenshotAvalanche, Log, "FinishTest '%ls': Rooted NiagaraSystem '%ls' to outlive async compilation tasks", *GetName(), *NiagaraSystem->GetName())
301   Вызывает UE_LOGF(LogScreenshotAvalanche, Log, "FinishTest '%ls': Rooted %d NiagaraSystem(s) to survive async compilation during teardown (result=%d)", *GetName(), RootedNiagaraSystems.Num(), (int32)TestResult)
306 Вызывает Super::FinishTest(TestResult, Message)
```

<a id="sym-831585"></a>

## AScreenshotFunctionalTestAvalanche::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Private/ScreenshotFunctionalTestAvalanche.cpp, строка 309 · function

```
void AScreenshotFunctionalTestAvalanche::BeginDestroy()
```

AST · строки 309–329

```
316 Перебор — for (UNiagaraSystem* NiagaraSystem : RootedNiagaraSystems)
318   Если (IsValid(NiagaraSystem) && NiagaraSystem->IsRooted())
320     Вызывает NiagaraSystem->RemoveFromRoot()
321     Вызывает UE_LOGF(LogScreenshotAvalanche, Log, "BeginDestroy '%ls': Unrooted NiagaraSystem '%ls'", *GetName(), *NiagaraSystem->GetName())
326 Вызывает RootedNiagaraSystems.Reset()
328 Вызывает Super::BeginDestroy()
```

<a id="sym-831586"></a>

## AScreenshotFunctionalTestAvalanche::AScreenshotFunctionalTestAvalanche

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Public/ScreenshotFunctionalTestAvalanche.h, строка 46 · prototype

```
AScreenshotFunctionalTestAvalanche::AScreenshotFunctionalTestAvalanche(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0832.md#sym-831577)

<a id="sym-831587"></a>

## AScreenshotFunctionalTestAvalanche::PrepareTest

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Public/ScreenshotFunctionalTestAvalanche.h, строка 76 · prototype

```
void AScreenshotFunctionalTestAvalanche::PrepareTest()
```

[Разбор связанной реализации](symbols-0832.md#sym-831578)

Комментарий исходника

```
Override to set up CVars with explicit priority before base class setup
```

<a id="sym-831588"></a>

## AScreenshotFunctionalTestAvalanche::IsReady_Implementation

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Public/ScreenshotFunctionalTestAvalanche.h, строка 79 · prototype

```
bool AScreenshotFunctionalTestAvalanche::IsReady_Implementation()
```

[Разбор связанной реализации](symbols-0832.md#sym-831582)

Комментарий исходника

```
Override to check if actor is ready before proceeding
```

<a id="sym-831589"></a>

## AScreenshotFunctionalTestAvalanche::RequestScreenshot

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Public/ScreenshotFunctionalTestAvalanche.h, строка 82 · prototype

```
void AScreenshotFunctionalTestAvalanche::RequestScreenshot()
```

[Разбор связанной реализации](symbols-0832.md#sym-831579)

Комментарий исходника

```
Override to register to both instance and static screenshot delegates for PIE support
```

<a id="sym-831590"></a>

## AScreenshotFunctionalTestAvalanche::OnScreenShotCaptured

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Public/ScreenshotFunctionalTestAvalanche.h, строка 83 · prototype

```
void AScreenshotFunctionalTestAvalanche::OnScreenShotCaptured(int32 InSizeX,int32 InSizeY,const TArray<FColor> & InImageData)
```

[Разбор связанной реализации](symbols-0832.md#sym-831580)

<a id="sym-831591"></a>

## AScreenshotFunctionalTestAvalanche::FinishTest

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Public/ScreenshotFunctionalTestAvalanche.h, строка 87 · prototype

```
void AScreenshotFunctionalTestAvalanche::FinishTest(EFunctionalTestResult TestResult,const FString & Message)
```

[Разбор связанной реализации](symbols-0832.md#sym-831584)

Комментарий исходника

```
Override to root NiagaraSystem assets before test teardown, preventing GC from
freeing them while async Niagara compilation tasks still hold TWeakObjectPtr refs.
```

<a id="sym-831592"></a>

## AScreenshotFunctionalTestAvalanche::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Public/ScreenshotFunctionalTestAvalanche.h, строка 90 · prototype

```
void AScreenshotFunctionalTestAvalanche::BeginDestroy()
```

[Разбор связанной реализации](symbols-0832.md#sym-831585)

Комментарий исходника

```
Override to unroot NiagaraSystem assets once the test actor is being destroyed.
```

<a id="sym-831593"></a>

## AScreenshotFunctionalTestAvalanche::IsActorFullyInitialized

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Public/ScreenshotFunctionalTestAvalanche.h, строка 101 · prototype

```
bool AScreenshotFunctionalTestAvalanche::IsActorFullyInitialized(AActor * Actor) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831583)

Комментарий исходника

```
Checks if the specified actor is fully initialized and ready for screenshot.
Returns true if:
- Actor has completed BeginPlay
- All Niagara components are active and have valid system instances
- All primitive components are registered
- Niagara systems have had time to spawn particles (at least 0.1s age)
```

<a id="sym-831594"></a>

## AScreenshotFunctionalTestAvalanche::FScreenshotTestAvalancheCVarOverride::FScreenshotTestAvalancheCVarOverride

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Public/ScreenshotFunctionalTestAvalanche.h, строка 119 · prototype

```
AScreenshotFunctionalTestAvalanche::FScreenshotTestAvalancheCVarOverride::FScreenshotTestAvalancheCVarOverride()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-831595"></a>

## AScreenshotFunctionalTestAvalanche::FScreenshotTestAvalancheCVarOverride::FScreenshotTestAvalancheCVarOverride

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Public/ScreenshotFunctionalTestAvalanche.h, строка 121 · function

```
AScreenshotFunctionalTestAvalanche::FScreenshotTestAvalancheCVarOverride::FScreenshotTestAvalancheCVarOverride(const FString & InCVarName)
```

AST · строки 121–124

```
122 Инициализирует — : CVarName(InCVarName)
123 Пустое тело функции.
```

<a id="sym-831596"></a>

## AScreenshotFunctionalTestAvalanche::FScreenshotTestAvalancheCVarOverride::SetOverride

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Public/ScreenshotFunctionalTestAvalanche.h, строка 126 · function

```
void AScreenshotFunctionalTestAvalanche::FScreenshotTestAvalancheCVarOverride::SetOverride(T NewValue)
```

AST · строки 126–136

```
128 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*CVarName);
129 Если (CVar)
134   Вызывает CVar->Set(NewValue, ECVF_SetByConsole)
```

<a id="sym-831597"></a>

## AScreenshotFunctionalTestAvalanche::ApplyAvalancheRenderingOverrides

Plugins/VirtualProduction/Avalanche/Source/AvalancheFunctionalTest/Public/ScreenshotFunctionalTestAvalanche.h, строка 157 · prototype

```
void AScreenshotFunctionalTestAvalanche::ApplyAvalancheRenderingOverrides()
```

[Разбор связанной реализации](symbols-0832.md#sym-831581)

Комментарий исходника

```
Apply Avalanche-compatible rendering overrides
```

<a id="sym-831598"></a>

## FAvaInteractiveToolsCommands::GetExternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvaInteractiveToolsCommands.cpp, строка 8 · function

```
const FAvaInteractiveToolsCommands * FAvaInteractiveToolsCommands::GetExternal()
```

AST · строки 8–16

```
10 Если (IsRegistered())
12   Возвращает &FAvaInteractiveToolsCommands::Get()
15 Возвращает nullptr
```

<a id="sym-831599"></a>

## FAvaInteractiveToolsCommands::FAvaInteractiveToolsCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvaInteractiveToolsCommands.cpp, строка 18 · function

```
FAvaInteractiveToolsCommands::FAvaInteractiveToolsCommands()
```

AST · строки 18–26

```
19 Инициализирует — : TCommands<FAvaInteractiveToolsCommands>( TEXT("AvaInteractiveTools") , LOCTEXT("MotionDesignInteractiveTools", "Motion Design Interactive Tools") , NAME_None , FAvaInteractiveToolsStyle::Get().GetStyleSetName() )
25 Пустое тело функции.
```

<a id="sym-831600"></a>

## FAvaInteractiveToolsCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvaInteractiveToolsCommands.cpp, строка 28 · function

```
void FAvaInteractiveToolsCommands::RegisterCommands()
```

AST · строки 28–33

```
30 Вызывает RegisterEdModeCommands()
31 Вызывает RegisterCategoryCommands()
32 Вызывает RegisterActorCommands()
```

<a id="sym-831601"></a>

## FAvaInteractiveToolsCommands::RegisterEdModeCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvaInteractiveToolsCommands.cpp, строка 35 · function

```
void FAvaInteractiveToolsCommands::RegisterEdModeCommands()
```

AST · строки 35–57

```
37 Вызывает UI_COMMAND(CancelActiveTool , "Cancel" , "Cancel the active Tool" , EUserInterfaceActionType::Button , FInputChord(EKeys::Escape) )
44 Вызывает UI_COMMAND(ToggleViewportToolbar , "Toggle Toolbar" , "Toggle viewport overlay toolbar visibility" , EUserInterfaceActionType::ToggleButton , FInputChord(EModifierKey::Control, EKeys::T) )
51 Вызывает UI_COMMAND(OpenViewportToolbarSettings , "Toolbar Settings" , "Opens editor toolbar settings" , EUserInterfaceActionType::Button , FInputChord() )
```

<a id="sym-831602"></a>

## FAvaInteractiveToolsCommands::RegisterCategoryCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvaInteractiveToolsCommands.cpp, строка 59 · function

```
void FAvaInteractiveToolsCommands::RegisterCategoryCommands()
```

AST · строки 59–90

```
61 Вызывает UI_COMMAND(Category_2D , "2D Shapes" , "Tools for creating 2D shapes in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
67 Вызывает UI_COMMAND(Category_3D , "3D Shapes" , "Tools for creating 3D shapes in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
73 Вызывает UI_COMMAND(Category_Actor , "Actors" , "Tools for creating Actors in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
79 Вызывает UI_COMMAND(Category_Cloner , "Cloners" , "Tools for creating cloners in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
85 Вызывает UI_COMMAND(Category_Effector , "Effectors" , "Tools for creating effectors in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
```

<a id="sym-831603"></a>

## FAvaInteractiveToolsCommands::RegisterActorCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvaInteractiveToolsCommands.cpp, строка 92 · function

```
void FAvaInteractiveToolsCommands::RegisterActorCommands()
```

AST · строки 92–105

```
94 Вызывает UI_COMMAND(Tool_Actor_Null , "Null Actor" , "Create a Null Actor in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
100 Вызывает UI_COMMAND(Tool_Actor_Spline , "Spline Actor" , "Create a Spline Actor in the viewport." , EUserInterfaceActionType::ToggleButton , FInputChord())
```

<a id="sym-831604"></a>

## FAvaInteractiveToolsDelegates::GetRegisterToolsDelegate

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvaInteractiveToolsDelegates.cpp, строка 5 · function

```
FAvaInteractiveToolsRegisterToolsDelegate & FAvaInteractiveToolsDelegates::GetRegisterToolsDelegate()
```

Границы Ctags · строки 5–9

```
7 Объявляет — static FAvaInteractiveToolsRegisterToolsDelegate Delegate;
8 Возвращает Delegate
```

<a id="sym-831605"></a>

## FAvaInteractiveToolsDelegates::GetRegisterCategoriesDelegate

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvaInteractiveToolsDelegates.cpp, строка 11 · function

```
FAvaInteractiveToolsRegisterCategoriesDelegate & FAvaInteractiveToolsDelegates::GetRegisterCategoriesDelegate()
```

Границы Ctags · строки 11–15

```
13 Объявляет — static FAvaInteractiveToolsRegisterCategoriesDelegate Delegate;
14 Возвращает Delegate
```

<a id="sym-831606"></a>

## UAvaInteractiveToolsSettings::IsViewportToolbarProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvaInteractiveToolsSettings.cpp, строка 11 · function

```
bool UAvaInteractiveToolsSettings::IsViewportToolbarProperty(FName InPropertyName)
```

AST · строки 11–15

```
13 Возвращает InPropertyName == GET_MEMBER_NAME_CHECKED(UAvaInteractiveToolsSettings, ViewportToolbarPosition) || InPropertyName == GET_MEMBER_NAME_CHECKED(UAvaInteractiveToolsSettings, bViewportToolbarLabelEnabled)
```

<a id="sym-831607"></a>

## UAvaInteractiveToolsSettings::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvaInteractiveToolsSettings.cpp, строка 17 · function

```
UAvaInteractiveToolsSettings * UAvaInteractiveToolsSettings::Get()
```

AST · строки 17–20

```
19 Возвращает GetMutableDefault<UAvaInteractiveToolsSettings>()
```

<a id="sym-831608"></a>

## UAvaInteractiveToolsSettings::UAvaInteractiveToolsSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvaInteractiveToolsSettings.cpp, строка 22 · function

```
UAvaInteractiveToolsSettings::UAvaInteractiveToolsSettings()
```

AST · строки 22–26

```
24 Записывает в CategoryName значение TEXT("Motion Design")
25 Записывает в SectionName значение TEXT("Interactive Tools")
```

<a id="sym-831609"></a>

## UAvaInteractiveToolsSettings::OpenEditorSettingsWindow

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvaInteractiveToolsSettings.cpp, строка 28 · function

```
void UAvaInteractiveToolsSettings::OpenEditorSettingsWindow() const
```

AST · строки 28–34

```
30 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>(TEXT("Settings")))
32   Вызывает SettingsModule->ShowViewer(GetContainerName(), GetCategoryName(), GetSectionName())
```

<a id="sym-831610"></a>

## UAvaInteractiveToolsSettings::IsViewportToolbarSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvaInteractiveToolsSettings.cpp, строка 36 · function

```
bool UAvaInteractiveToolsSettings::IsViewportToolbarSupported() const
```

AST · строки 36–40

```
38 Объявляет — const FEditorModeTools& EditorModeTools = GLevelEditorModeTools();
39 Возвращает EditorModeTools.IsModeActive(IAvalancheInteractiveToolsModule::EM_AvaInteractiveToolsEdModeId)
```

<a id="sym-831611"></a>

## UAvaInteractiveToolsSettings::SetViewportToolbarVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvaInteractiveToolsSettings.cpp, строка 42 · function

```
void UAvaInteractiveToolsSettings::SetViewportToolbarVisible(bool bInVisible) const
```

AST · строки 42–53

```
44 Объявляет — const FEditorModeTools& EditorModeTools = GLevelEditorModeTools();
45 Если (UEdMode* ITEdMode = EditorModeTools.GetActiveScriptableMode(IAvalancheInteractiveToolsModule::EM_AvaInteractiveToolsEdModeId))
47   Если (const TSharedPtr<FModeToolkit> ModeToolkit = ITEdMode->GetToolkit().Pin())
49     Объявляет — FAvaInteractiveToolsEdModeToolkit* ITMode = static_cast<FAvaInteractiveToolsEdModeToolkit*>(ModeToolkit.Get());
50     Вызывает ITMode->SetViewportToolbarVisibility(bInVisible)
```

<a id="sym-831612"></a>

## UAvaInteractiveToolsSettings::GetViewportToolbarVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvaInteractiveToolsSettings.cpp, строка 55 · function

```
bool UAvaInteractiveToolsSettings::GetViewportToolbarVisible() const
```

AST · строки 55–68

```
57 Объявляет — const FEditorModeTools& EditorModeTools = GLevelEditorModeTools();
58 Если (UEdMode* ITEdMode = EditorModeTools.GetActiveScriptableMode(IAvalancheInteractiveToolsModule::EM_AvaInteractiveToolsEdModeId))
60   Если (const TSharedPtr<FModeToolkit> ModeToolkit = ITEdMode->GetToolkit().Pin())
62     Объявляет — FAvaInteractiveToolsEdModeToolkit* ITMode = static_cast<FAvaInteractiveToolsEdModeToolkit*>(ModeToolkit.Get());
63     Возвращает ITMode->GetViewportToolbarVisibility()
67 Возвращает false
```

<a id="sym-831613"></a>

## FAvaInteractiveToolsStyle::FAvaInteractiveToolsStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvaInteractiveToolsStyle.cpp, строка 16 · function

```
FAvaInteractiveToolsStyle::FAvaInteractiveToolsStyle()
```

AST · строки 16–70

```
17 Инициализирует — : FSlateStyleSet(TEXT("AvaInteractiveTools"))
19 Объявляет — const FVector2f Icon16x16(16.0f, 16.0f);
21 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
22 Вызывает check(Plugin.IsValid())
24 Вызывает SetContentRoot(Plugin->GetBaseDir() / TEXT("Resources"))
25 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
27 Объявляет — const FTextBlockStyle TextStyle = FTextBlockStyle() .SetFont(FCoreStyle::GetDefaultFontStyle("Regular", 6)) .SetColorAndOpacity(FLinearColor(0.4f, 0.4f, 0.4f)) .SetOverflowPolicy(ETextOverflowPolicy::Clip);
32 Объявляет — const FMargin Margin(0.5f);
33 Объявляет — FToolBarStyle ToolbarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("EditorViewportToolBar");
34 Вызывает ToolbarStyle .SetComboLabelMaxWidth(38.f) .SetComboLabelMinWidth(38.f) .SetButtonContentMaxWidth(38.f) .SetAllowWrapButton(true) .SetIconSize(Icon16x16) .SetButtonPadding(Margin) .SetIconPadding(Margin) .SetLabelPadding(Margin) .SetLabelStyle(TextStyle) .SetBlockPadding(Margin) .SetBackgroundPadding(Margin) .SetCheckBoxPadding(Margin) .SetBackground(FSlateColorBrush(FStyleColors::Transparent))
49 Вызывает Set("ViewportToolbar", ToolbarStyle)
51 Вызывает Set("AvaInteractiveTools.ToggleViewportToolbar", new IMAGE_BRUSH_SVG("Icons/EditorIcons/visible", Icon16x16))
52 Вызывает Set("AvaInteractiveTools.OpenViewportToolbarSettings", new IMAGE_BRUSH_SVG("Icons/EditorIcons/settings", Icon16x16))
53 Вызывает Set("AvaInteractiveTools.Dropdown", new IMAGE_BRUSH_SVG("Icons/EditorIcons/chevron-down", Icon16x16))
55 Вызывает Set("Icons.Toolbox", new IMAGE_BRUSH(TEXT("Icons/ToolboxIcons/toolbox"), Icon16x16))
58 Вызывает Set("AvaInteractiveTools.Category_2D", new IMAGE_BRUSH("Icons/ToolboxIcons/rectangle", Icon16x16))
59 Вызывает Set("AvaInteractiveTools.Category_3D", new IMAGE_BRUSH("Icons/ToolboxIcons/cube", Icon16x16))
60 Вызывает Set("AvaInteractiveTools.Category_Actor", new CORE_IMAGE_BRUSH(TEXT("Icons/SequencerIcons/icon_Sequencer_Move_24x"), Icon16x16))
61 Вызывает Set("AvaInteractiveTools.Category_Cloner", new IMAGE_BRUSH_SVG("Icons/ToolboxIcons/cloner", Icon16x16))
62 Вызывает Set("AvaInteractiveTools.Category_Effector", new IMAGE_BRUSH_SVG("Icons/ToolboxIcons/effector", Icon16x16))
63 Вызывает Set("AvaInteractiveTools.Category_Layout", new IMAGE_BRUSH("Icons/ToolboxIcons/layoutgrid", Icon16x16))
66 Вызывает Set("AvaInteractiveTools.Tool_Actor_Null", new CORE_IMAGE_BRUSH(TEXT("Icons/SequencerIcons/icon_Sequencer_Move_24x"), Icon16x16))
67 Вызывает Set("AvaInteractiveTools.Tool_Actor_Spline", new IMAGE_BRUSH_SVG("Icons/ToolboxIcons/Toolbar_Spline", Icon16x16))
69 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-831614"></a>

## FAvaInteractiveToolsStyle::~FAvaInteractiveToolsStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvaInteractiveToolsStyle.cpp, строка 72 · function

```
FAvaInteractiveToolsStyle::~FAvaInteractiveToolsStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-831615"></a>

## FAvaInteractiveToolsStyle::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvaInteractiveToolsStyle.h, строка 10 · function

```
FAvaInteractiveToolsStyle & FAvaInteractiveToolsStyle::Get()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FAvaInteractiveToolsStyle Instance;
13 Возвращает Instance
```

<a id="sym-831616"></a>

## FAvaInteractiveToolsStyle::FAvaInteractiveToolsStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvaInteractiveToolsStyle.h, строка 16 · prototype

```
FAvaInteractiveToolsStyle::FAvaInteractiveToolsStyle()
```

[Разбор связанной реализации](symbols-0832.md#sym-831613)

<a id="sym-831617"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaInteractiveTools)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-831618"></a>

## FAvalancheInteractiveToolsModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 21 · function

```
void FAvalancheInteractiveToolsModule::StartupModule()
```

AST · строки 21–33

```
23 Вызывает FAvaInteractiveToolsCommands::Register()
25 Если (IPluginManager::Get().GetLastCompletedLoadingPhase() >= ELoadingPhase::PostEngineInit)
27   Вызывает OnPostEngineInit()
29 Иначе
31   Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FAvalancheInteractiveToolsModule::OnPostEngineInit)
```

<a id="sym-831619"></a>

## FAvalancheInteractiveToolsModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 35 · function

```
void FAvalancheInteractiveToolsModule::ShutdownModule()
```

AST · строки 35–39

```
37 Вызывает FAvaInteractiveToolsCommands::Unregister()
38 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
```

<a id="sym-831620"></a>

## FAvalancheInteractiveToolsModule::RegisterCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 41 · function

```
void FAvalancheInteractiveToolsModule::RegisterCategory(FName InCategoryName,TSharedPtr<FUICommandInfo> InCategoryCommand,int32 InPlacementModeSortPriority)
```

AST · строки 41–76

```
44 Если (!InCategoryCommand.IsValid())
46   Завершает вызов без значения
49 Если (Categories.Contains(InCategoryName))
51   Завершает вызов без значения
54 Вызывает Categories.Add(InCategoryName, InCategoryCommand)
55 Вызывает Tools.Add(InCategoryName, {})
57 Если (InPlacementModeSortPriority != NoPlacementCategory)
59   Объявляет — IPlacementModeModule& PlacementMode = IPlacementModeModule::Get();
61   Если (!PlacementMode.GetRegisteredPlacementCategory(InCategoryName))
63     Объявляет — static const FText LabelFormat = LOCTEXT("LabelFormat", "Motion Design {0}");
65     Объявляет — const FPlacementCategoryInfo PlacementCategory = FPlacementCategoryInfo( FText::Format(LabelFormat, InCategoryCommand->GetLabel()), InCategoryCommand->GetIcon(), InCategoryName, InCategoryCommand->GetCommandName().ToString(), InPlacementModeSortPriority );
73     Вызывает PlacementMode.RegisterPlacementCategory(PlacementCategory)
```

<a id="sym-831621"></a>

## FAvalancheInteractiveToolsModule::RegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 78 · function

```
void FAvalancheInteractiveToolsModule::RegisterTool(FName InCategory,FAvaInteractiveToolsToolParameters && InToolParams)
```

AST · строки 78–115

```
80 Если (!Categories.Contains(InCategory))
82   Завершает вызов без значения
85 Если (!Tools.Contains(InCategory))
87   Вызывает Tools.Add(InCategory, {})
90 Объявляет — const bool bToolAdded = Tools[InCategory].ContainsByPredicate( [&InToolParams](const FAvaInteractiveToolsToolParameters& InTool) { return InTool.ToolIdentifier.Equals(InToolParams.ToolIdentifier); } );
97 Если (bToolAdded)
99   Завершает вызов без значения
102 Вызывает Tools[InCategory].Add(MoveTemp(InToolParams))
104 Объявляет — using namespace UE::AvaInteractiveTools::Private;
106 Если (!bInitialRegistration)
108   Вызывает Tools[InCategory].StableSort([](const FAvaInteractiveToolsToolParameters& InA, const FAvaInteractiveToolsToolParameters& InB) { return InA.Priority < InB.Priority; })
113   Вызывает IPlacementModeModule::Get().RegenerateItemsForCategory(InCategory)
```

<a id="sym-831622"></a>

## FAvalancheInteractiveToolsModule::RegisterTool::__anonb8d920190102

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 92 · function

```
FAvalancheInteractiveToolsModule::RegisterTool::__anonb8d920190102(const FAvaInteractiveToolsToolParameters& InTool)
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [&InToolParams]
93 Возвращает InTool.ToolIdentifier.Equals(InToolParams.ToolIdentifier)
```

<a id="sym-831623"></a>

## FAvalancheInteractiveToolsModule::RegisterTool::__anonb8d920190202

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 109 · function

```
FAvalancheInteractiveToolsModule::RegisterTool::__anonb8d920190202(const FAvaInteractiveToolsToolParameters& InA, const FAvaInteractiveToolsToolParameters& InB)
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — []
110 Возвращает InA.Priority < InB.Priority
```

<a id="sym-831624"></a>

## FAvalancheInteractiveToolsModule::GetCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 117 · function

```
const TMap<FName,TSharedPtr<FUICommandInfo>> & FAvalancheInteractiveToolsModule::GetCategories()
```

Границы Ctags · строки 117–120

```
119 Возвращает Categories
```

<a id="sym-831625"></a>

## FAvalancheInteractiveToolsModule::GetTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 122 · function

```
const TArray<FAvaInteractiveToolsToolParameters> * FAvalancheInteractiveToolsModule::GetTools(FName InCategory)
```

Возвращает результат Tools.Find с аргументами InCategory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает Tools.Find(InCategory)
```

<a id="sym-831626"></a>

## FAvalancheInteractiveToolsModule::GetTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 127 · function

```
const FAvaInteractiveToolsToolParameters * FAvalancheInteractiveToolsModule::GetTool(const FString & InToolIdentifier)
```

AST · строки 127–141

```
129 Перебор — for (const TPair<FName, TArray<FAvaInteractiveToolsToolParameters>>& CategoryPair : Tools)
131   Перебор — for (const FAvaInteractiveToolsToolParameters& ToolParams : CategoryPair.Value)
133     Если (ToolParams.ToolIdentifier.Equals(InToolIdentifier))
135       Возвращает &ToolParams
140 Возвращает nullptr
```

<a id="sym-831627"></a>

## FAvalancheInteractiveToolsModule::GetToolCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 143 · function

```
FName FAvalancheInteractiveToolsModule::GetToolCategory(const FString & InToolIdentifier)
```

AST · строки 143–157

```
145 Перебор — for (const TPair<FName, TArray<FAvaInteractiveToolsToolParameters>>& CategoryPair : Tools)
147   Перебор — for (const FAvaInteractiveToolsToolParameters& ToolParams : CategoryPair.Value)
149     Если (ToolParams.ToolIdentifier.Equals(InToolIdentifier))
151       Возвращает CategoryPair.Key
156 Возвращает NAME_None
```

<a id="sym-831628"></a>

## FAvalancheInteractiveToolsModule::HasActiveTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 159 · function

```
bool FAvalancheInteractiveToolsModule::HasActiveTool() const
```

Возвращает результат ActiveToolIdentifier.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает ActiveToolIdentifier.IsSet()
```

<a id="sym-831629"></a>

## FAvalancheInteractiveToolsModule::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 164 · function

```
void FAvalancheInteractiveToolsModule::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 164–176

```
166 Перебор — for (TPair<FName, TArray<FAvaInteractiveToolsToolParameters>>& CategoryPair : Tools)
168   Перебор — for (FAvaInteractiveToolsToolParameters& ToolParams : CategoryPair.Value)
170     Если (ToolParams.ActorFactory.IsType<TObjectPtr<UActorFactory>>())
172       Вызывает InCollector.AddReferencedObject<UActorFactory>(ToolParams.ActorFactory.Get<TObjectPtr<UActorFactory>>())
```

<a id="sym-831630"></a>

## FAvalancheInteractiveToolsModule::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 178 · function

```
FString FAvalancheInteractiveToolsModule::GetReferencerName() const
```

AST · строки 178–182

```
180 Объявляет — static const FString ReferencerName = "AvaITFModule";
181 Возвращает ReferencerName
```

<a id="sym-831631"></a>

## FAvalancheInteractiveToolsModule::OnToolActivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 184 · function

```
void FAvalancheInteractiveToolsModule::OnToolActivated(const FString & InToolIdentifier)
```

AST · строки 184–188

```
186 Записывает в ActiveToolIdentifier значение InToolIdentifier
187 Вызывает OnToolActivationDelegate.Broadcast(InToolIdentifier)
```

<a id="sym-831632"></a>

## FAvalancheInteractiveToolsModule::OnToolDeactivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 190 · function

```
void FAvalancheInteractiveToolsModule::OnToolDeactivated()
```

AST · строки 190–197

```
192 Если (HasActiveTool())
194   Вызывает OnToolDeactivationDelegate.Broadcast(ActiveToolIdentifier.GetValue())
195   Вызывает ActiveToolIdentifier.Reset()
```

<a id="sym-831633"></a>

## FAvalancheInteractiveToolsModule::GetActiveToolIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 199 · function

```
FString FAvalancheInteractiveToolsModule::GetActiveToolIdentifier() const
```

AST · строки 199–202

```
201 Возвращает ActiveToolIdentifier.IsSet() ? ActiveToolIdentifier.GetValue() : FString()
```

<a id="sym-831634"></a>

## FAvalancheInteractiveToolsModule::OnPostEngineInit

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 204 · function

```
void FAvalancheInteractiveToolsModule::OnPostEngineInit()
```

AST · строки 204–232

```
206 Объявляет — using namespace UE::AvaInteractiveTools::Private;
208 Объявляет — IPlacementModeModule& PlacementMode = IPlacementModeModule::Get();
210 Записывает в bInitialRegistration значение true
211 Вызывает BroadcastRegisterCategories()
212 Вызывает BroadcastRegisterTools()
213 Записывает в bInitialRegistration значение false
215 Перебор — for (TPair<FName, TArray<FAvaInteractiveToolsToolParameters>>& ToolPair : Tools)
217   Вызывает ToolPair.Value.StableSort([](const FAvaInteractiveToolsToolParameters& InA, const FAvaInteractiveToolsToolParameters& InB) { return InA.Priority < InB.Priority; })
223 Вызывает PlacementMode.OnPlacementModeCategoryRefreshed().AddRaw( this, &FAvalancheInteractiveToolsModule::OnPlacementCategoryRefreshed )
228 Перебор — for (const TPair<FName, TArray<FAvaInteractiveToolsToolParameters>>& Pair : Tools)
230   Вызывает PlacementMode.RegenerateItemsForCategory(Pair.Key)
```

<a id="sym-831635"></a>

## FAvalancheInteractiveToolsModule::OnPostEngineInit::__anonb8d920190302

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 218 · function

```
FAvalancheInteractiveToolsModule::OnPostEngineInit::__anonb8d920190302(const FAvaInteractiveToolsToolParameters& InA, const FAvaInteractiveToolsToolParameters& InB)
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — []
219 Возвращает InA.Priority < InB.Priority
```

<a id="sym-831636"></a>

## FAvalancheInteractiveToolsModule::BroadcastRegisterCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 234 · function

```
void FAvalancheInteractiveToolsModule::BroadcastRegisterCategories()
```

AST · строки 234–239

```
237 Вызывает RegisterDefaultCategories()
238 Вызывает FAvaInteractiveToolsDelegates::GetRegisterCategoriesDelegate().Broadcast(this)
```

<a id="sym-831637"></a>

## FAvalancheInteractiveToolsModule::RegisterDefaultCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 241 · function

```
void FAvalancheInteractiveToolsModule::RegisterDefaultCategories()
```

AST · строки 241–248

```
243 Вызывает RegisterCategory(CategoryName2D, FAvaInteractiveToolsCommands::Get().Category_2D, 41)
244 Вызывает RegisterCategory(CategoryName3D, FAvaInteractiveToolsCommands::Get().Category_3D, 42)
245 Вызывает RegisterCategory(CategoryNameActor, FAvaInteractiveToolsCommands::Get().Category_Actor, 43)
246 Вызывает RegisterCategory(CategoryNameCloner, FAvaInteractiveToolsCommands::Get().Category_Cloner, 44)
247 Вызывает RegisterCategory(CategoryNameEffector, FAvaInteractiveToolsCommands::Get().Category_Effector, 45)
```

<a id="sym-831638"></a>

## FAvalancheInteractiveToolsModule::RegisterAutoRegisterTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 250 · function

```
void FAvalancheInteractiveToolsModule::RegisterAutoRegisterTools()
```

AST с фрагментами · строки 250–271

```
252 Перебор — for (const UClass* const Class : TObjectRange<UClass>())
254   Если (!Class->IsChildOf(UAvaInteractiveToolsToolBase::StaticClass()) || Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
257     Переходит к следующей итерации — continue;
260   Объявляет — UAvaInteractiveToolsToolBase* ToolCDO = Class->GetDefaultObject<UAvaInteractiveToolsToolBase>();
262   Если (!ToolCDO || !ToolCDO->ShouldAutoRegister())
264     Переходит к следующей итерации — continue;
267   Вызывает ToolCDO->OnRegisterTool(this)
269   Вызывает UE_LOGF(LogAvaInteractiveTools, Log, "Tool %ls auto registered", *Class->GetName())
```

<a id="sym-831639"></a>

## FAvalancheInteractiveToolsModule::BroadcastRegisterTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 273 · function

```
void FAvalancheInteractiveToolsModule::BroadcastRegisterTools()
```

AST · строки 273–277

```
275 Вызывает RegisterAutoRegisterTools()
276 Вызывает FAvaInteractiveToolsDelegates::GetRegisterToolsDelegate().Broadcast(this)
```

<a id="sym-831640"></a>

## FAvalancheInteractiveToolsModule::OnPlacementCategoryRefreshed

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 279 · function

```
void FAvalancheInteractiveToolsModule::OnPlacementCategoryRefreshed(FName InCategory)
```

AST · строки 279–365

```
281 Если (!Categories.Contains(InCategory))
283   Завершает вызов без значения
286 Если (!Tools.Contains(InCategory))
288   Завершает вызов без значения
291 Объявляет — IPlacementModeModule& PlacementMode = IPlacementModeModule::Get();
293 Объявляет — TArray<TSharedPtr<FPlaceableItem>> Items;
294 Вызывает PlacementMode.GetItemsForCategory(InCategory, Items)
296 Перебор — for (const FAvaInteractiveToolsToolParameters& Tool : Tools[InCategory])
298   Объявляет — const bool bHasActorClass = Tool.ActorFactory.IsType<TSubclassOf<AActor>>() && Tool.ActorFactory.Get<TSubclassOf<AActor>>().Get() != nullptr;
301   Объявляет — const bool bHasActorFactory = Tool.ActorFactory.IsType<TObjectPtr<UActorFactory>>() && Tool.ActorFactory.Get<TObjectPtr<UActorFactory>>() != nullptr && Tool.ActorFactory.Get<TObjectPtr<UActorFactory>>()->NewActorClass.Get() != nullptr;
305   Если (!bHasActorFactory && !bHasActorClass)
307     Переходит к следующей итерации — continue;
310   Объявляет — const bool bAlreadyRegistered = Items.ContainsByPredicate( [&Tool](const TSharedPtr<FPlaceableItem>& InItem) { return InItem.IsValid() && InItem->NativeName.Equals(Tool.ToolIdentifier); } );
317   Если (bAlreadyRegistered)
319     Переходит к следующей итерации — continue;
322   Объявляет — TSharedPtr<FPlaceableItem> PlaceableItem;
324   Если (bHasActorFactory)
326     Объявляет — UActorFactory* ActorFactory = Tool.ActorFactory.Get<TObjectPtr<UActorFactory>>();
328     Записывает в PlaceableItem значение MakeShared<FPlaceableItem>( ActorFactory, FAssetData(ActorFactory->NewActorClass.GetDefaultObject()), Tool.Priority )
334   Иначе
336     Объявляет — UClass* ActorClass = Tool.ActorFactory.Get<TSubclassOf<AActor>>();
338     Записывает в PlaceableItem значение MakeShared<FPlaceableItem>( *ActorClass, FAssetData(ActorClass->GetDefaultObject()), NAME_None, NAME_None, TOptional<FLinearColor>(), Tool.Priority )
348   Записывает в PlaceableItem->DisplayName значение Tool.UICommand->GetLabel()
349   Записывает в PlaceableItem->NativeName значение Tool.ToolIdentifier
351   Объявляет — const FName IconName(Tool.UICommand->GetBindingContext().ToString() + TEXT(".") + Tool.UICommand->GetCommandName().ToString());
352   Если (FSlateIconFinder::FindIcon(IconName).IsSet())
354     Записывает в PlaceableItem->ClassThumbnailBrushOverride значение IconName
355     Записывает в PlaceableItem->bAlwaysUseGenericThumbnail значение false
357   Иначе
357     Если (Tool.UICommand->GetIcon().IsSet())
359       Записывает в PlaceableItem->ClassThumbnailBrushOverride значение Tool.UICommand->GetIcon().GetStyleName()
360       Записывает в PlaceableItem->bAlwaysUseGenericThumbnail значение false
363   Вызывает PlacementMode.RegisterPlaceableItem(InCategory, PlaceableItem.ToSharedRef())
```

<a id="sym-831641"></a>

## FAvalancheInteractiveToolsModule::OnPlacementCategoryRefreshed::__anonb8d920190402

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.cpp, строка 312 · function

```
FAvalancheInteractiveToolsModule::OnPlacementCategoryRefreshed::__anonb8d920190402(const TSharedPtr<FPlaceableItem>& InItem)
```

Лямбда AST · строки 312–314

```
311 Захват лямбды — [&Tool]
313 Возвращает InItem.IsValid() && InItem->NativeName.Equals(Tool.ToolIdentifier)
```

<a id="sym-831642"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaInteractiveTools,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-831643"></a>

## FAvalancheInteractiveToolsModule::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 14 · function

```
FAvalancheInteractiveToolsModule & FAvalancheInteractiveToolsModule::Get()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static const FName ModuleName = TEXT("AvalancheInteractiveTools");
17 Возвращает FModuleManager::LoadModuleChecked<FAvalancheInteractiveToolsModule>(ModuleName)
```

<a id="sym-831644"></a>

## FAvalancheInteractiveToolsModule::GetPtr

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 20 · function

```
FAvalancheInteractiveToolsModule * FAvalancheInteractiveToolsModule::GetPtr()
```

AST · строки 20–24

```
22 Объявляет — static const FName ModuleName = TEXT("AvalancheInteractiveTools");
23 Возвращает FModuleManager::GetModulePtr<FAvalancheInteractiveToolsModule>(ModuleName)
```

<a id="sym-831645"></a>

## FAvalancheInteractiveToolsModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 27 · prototype

```
void FAvalancheInteractiveToolsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0832.md#sym-831618)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-831646"></a>

## FAvalancheInteractiveToolsModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 28 · prototype

```
void FAvalancheInteractiveToolsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0832.md#sym-831619)

<a id="sym-831647"></a>

## FAvalancheInteractiveToolsModule::RegisterCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 32 · prototype

```
void FAvalancheInteractiveToolsModule::RegisterCategory(FName InCategoryName,TSharedPtr<FUICommandInfo> InCategoryCommand,int32 InPlacementModeSortPriority=NoPlacementCategory)
```

[Разбор связанной реализации](symbols-0832.md#sym-831620)

Комментарий исходника

```
~ Begin IAvalancheInteractiveToolsModule
```

<a id="sym-831648"></a>

## FAvalancheInteractiveToolsModule::RegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 34 · prototype

```
void FAvalancheInteractiveToolsModule::RegisterTool(FName InCategory,FAvaInteractiveToolsToolParameters && InToolParams)
```

[Разбор связанной реализации](symbols-0832.md#sym-831621)

<a id="sym-831649"></a>

## FAvalancheInteractiveToolsModule::GetCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 35 · prototype

```
const TMap<FName,TSharedPtr<FUICommandInfo>> & FAvalancheInteractiveToolsModule::GetCategories()
```

[Разбор связанной реализации](symbols-0832.md#sym-831624)

<a id="sym-831650"></a>

## FAvalancheInteractiveToolsModule::GetTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 36 · prototype

```
const TArray<FAvaInteractiveToolsToolParameters> * FAvalancheInteractiveToolsModule::GetTools(FName InCategory)
```

[Разбор связанной реализации](symbols-0832.md#sym-831625)

<a id="sym-831651"></a>

## FAvalancheInteractiveToolsModule::GetTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 37 · prototype

```
const FAvaInteractiveToolsToolParameters * FAvalancheInteractiveToolsModule::GetTool(const FString & InToolIdentifier)
```

[Разбор связанной реализации](symbols-0832.md#sym-831626)

<a id="sym-831652"></a>

## FAvalancheInteractiveToolsModule::GetToolCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 38 · prototype

```
FName FAvalancheInteractiveToolsModule::GetToolCategory(const FString & InToolIdentifier)
```

[Разбор связанной реализации](symbols-0832.md#sym-831627)

<a id="sym-831653"></a>

## FAvalancheInteractiveToolsModule::HasActiveTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 39 · prototype

```
bool FAvalancheInteractiveToolsModule::HasActiveTool() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831628)

<a id="sym-831654"></a>

## FAvalancheInteractiveToolsModule::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 43 · prototype

```
void FAvalancheInteractiveToolsModule::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0832.md#sym-831629)

Комментарий исходника

```
~Begin FGCObject Interface
```

<a id="sym-831655"></a>

## FAvalancheInteractiveToolsModule::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 44 · prototype

```
FString FAvalancheInteractiveToolsModule::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831630)

<a id="sym-831656"></a>

## FAvalancheInteractiveToolsModule::OnToolActivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 47 · prototype

```
void FAvalancheInteractiveToolsModule::OnToolActivated(const FString & InToolIdentifier)
```

[Разбор связанной реализации](symbols-0832.md#sym-831631)

<a id="sym-831657"></a>

## FAvalancheInteractiveToolsModule::OnToolDeactivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 48 · prototype

```
void FAvalancheInteractiveToolsModule::OnToolDeactivated()
```

[Разбор связанной реализации](symbols-0832.md#sym-831632)

<a id="sym-831658"></a>

## FAvalancheInteractiveToolsModule::GetActiveToolIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 49 · prototype

```
FString FAvalancheInteractiveToolsModule::GetActiveToolIdentifier() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831633)

<a id="sym-831659"></a>

## FAvalancheInteractiveToolsModule::OnToolActivation

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 51 · function

```
FToolEvent::RegistrationType & FAvalancheInteractiveToolsModule::OnToolActivation()
```

Границы Ctags · строки 51–54

```
53 Возвращает OnToolActivationDelegate
```

<a id="sym-831660"></a>

## FAvalancheInteractiveToolsModule::OnToolDeactivation

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 56 · function

```
FToolEvent::RegistrationType & FAvalancheInteractiveToolsModule::OnToolDeactivation()
```

Границы Ctags · строки 56–59

```
58 Возвращает OnToolDeactivationDelegate
```

<a id="sym-831661"></a>

## FAvalancheInteractiveToolsModule::OnPostEngineInit

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 68 · prototype

```
void FAvalancheInteractiveToolsModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0832.md#sym-831634)

<a id="sym-831662"></a>

## FAvalancheInteractiveToolsModule::BroadcastRegisterCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 70 · prototype

```
void FAvalancheInteractiveToolsModule::BroadcastRegisterCategories()
```

[Разбор связанной реализации](symbols-0832.md#sym-831636)

<a id="sym-831663"></a>

## FAvalancheInteractiveToolsModule::RegisterDefaultCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 71 · prototype

```
void FAvalancheInteractiveToolsModule::RegisterDefaultCategories()
```

[Разбор связанной реализации](symbols-0832.md#sym-831637)

<a id="sym-831664"></a>

## FAvalancheInteractiveToolsModule::RegisterAutoRegisterTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 73 · prototype

```
void FAvalancheInteractiveToolsModule::RegisterAutoRegisterTools()
```

[Разбор связанной реализации](symbols-0832.md#sym-831638)

<a id="sym-831665"></a>

## FAvalancheInteractiveToolsModule::BroadcastRegisterTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 74 · prototype

```
void FAvalancheInteractiveToolsModule::BroadcastRegisterTools()
```

[Разбор связанной реализации](symbols-0832.md#sym-831639)

<a id="sym-831666"></a>

## FAvalancheInteractiveToolsModule::OnPlacementCategoryRefreshed

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/AvalancheInteractiveToolsModule.h, строка 76 · prototype

```
void FAvalancheInteractiveToolsModule::OnPlacementCategoryRefreshed(FName InCategory)
```

[Разбор связанной реализации](symbols-0832.md#sym-831640)

<a id="sym-831667"></a>

## UAvaSingleClickAndDragBehavior::UAvaSingleClickAndDragBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Behaviors/AvaSingleClickAndDragBehavior.cpp, строка 5 · function

```
UAvaSingleClickAndDragBehavior::UAvaSingleClickAndDragBehavior()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-831668"></a>

## UAvaSingleClickAndDragBehavior::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Behaviors/AvaSingleClickAndDragBehavior.cpp, строка 9 · function

```
void UAvaSingleClickAndDragBehavior::Initialize(IAvaSingleClickAndDragBehaviorTarget * InTarget)
```

AST · строки 9–13

```
11 Вызывает check(InTarget != nullptr)
12 Записывает в Target значение InTarget
```

<a id="sym-831669"></a>

## UAvaSingleClickAndDragBehavior::WantsCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Behaviors/AvaSingleClickAndDragBehavior.cpp, строка 15 · function

```
FInputCaptureRequest UAvaSingleClickAndDragBehavior::WantsCapture(const FInputDeviceState & InInput)
```

AST · строки 15–29

```
17 Записывает в bInClickDrag значение false
19 Если (IsPressed(InInput) && (ModifierCheckFunc == nullptr || ModifierCheckFunc(InInput)))
21   Объявляет — FInputRayHit HitResult = Target->CanBeginSingleClickAndDragSequence(GetDeviceRay(InInput));
23   Если (HitResult.bHit)
25     Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any, HitResult.HitDepth)
28 Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-831670"></a>

## UAvaSingleClickAndDragBehavior::BeginCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Behaviors/AvaSingleClickAndDragBehavior.cpp, строка 31 · function

```
FInputCaptureUpdate UAvaSingleClickAndDragBehavior::BeginCapture(const FInputDeviceState & InInput,EInputCaptureSide InSide)
```

AST · строки 31–39

```
33 Вызывает Modifiers.UpdateModifiers(InInput, Target)
34 Вызывает OnClickPressInternal(InInput, InSide)
35 Записывает в bInClickDrag значение true
36 Записывает в bIsDragOperation значение false
37 Записывает в InitialMouseDownRay значение GetDeviceRay(InInput)
38 Возвращает FInputCaptureUpdate::Begin(this, EInputCaptureSide::Any)
```

<a id="sym-831671"></a>

## UAvaSingleClickAndDragBehavior::UpdateCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Behaviors/AvaSingleClickAndDragBehavior.cpp, строка 41 · function

```
FInputCaptureUpdate UAvaSingleClickAndDragBehavior::UpdateCapture(const FInputDeviceState & InInput,const FInputCaptureData & InData)
```

AST · строки 41–91

```
45 Если ((GetSupportedDevices() & InInput.InputDevice) == EInputDevices::None)
47   Возвращает FInputCaptureUpdate::Continue()
50 Если (!bSupportsDrag || !bIsDragOperation)
52   Объявляет — const float DistanceSquared = (InInput.Mouse.Position2D - InitialMouseDownRay.ScreenPosition).SizeSquared();
53   Объявляет — const bool bBeyondClickDistance = DistanceSquared >= (DragStartDistance * DragStartDistance);
55   Если (bBeyondClickDistance && bSupportsDrag)
57     Записывает в bIsDragOperation значение true
58     Вызывает OnDragStartedInternal(InInput, InData)
59     Возвращает FInputCaptureUpdate::Continue()
61   Иначе
61     Если (IsReleased(InInput))
63       Если (bDistanceTestClick && bBeyondClickDistance)
65         Возвращает FInputCaptureUpdate::End()
68       Вызывает OnClickReleaseInternal(InInput, InData)
69       Возвращает FInputCaptureUpdate::End()
72   Возвращает FInputCaptureUpdate::Continue()
75 Если (bUpdateModifiersDuringDrag)
77   Вызывает Modifiers.UpdateModifiers(InInput, Target)
80 Если (IsReleased(InInput))
82   Вызывает OnClickReleaseInternal(InInput, InData)
83   Записывает в bInClickDrag значение false
84   Возвращает FInputCaptureUpdate::End()
86 Иначе
88   Вызывает OnClickDragInternal(InInput, InData)
89   Возвращает FInputCaptureUpdate::Continue()
```

<a id="sym-831672"></a>

## UAvaSingleClickAndDragBehavior::ForceEndCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Behaviors/AvaSingleClickAndDragBehavior.cpp, строка 93 · function

```
void UAvaSingleClickAndDragBehavior::ForceEndCapture(const FInputCaptureData & InData)
```

AST · строки 93–97

```
95 Вызывает Target->OnTerminateSingleClickAndDragSequence()
96 Записывает в bInClickDrag значение false
```

<a id="sym-831673"></a>

## UAvaSingleClickAndDragBehavior::OnClickPressInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Behaviors/AvaSingleClickAndDragBehavior.cpp, строка 99 · function

```
void UAvaSingleClickAndDragBehavior::OnClickPressInternal(const FInputDeviceState & InInput,EInputCaptureSide InSide)
```

AST · строки 99–102

```
101 Вызывает Target->OnClickPress(GetDeviceRay(InInput))
```

<a id="sym-831674"></a>

## UAvaSingleClickAndDragBehavior::OnDragStartedInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Behaviors/AvaSingleClickAndDragBehavior.cpp, строка 104 · function

```
void UAvaSingleClickAndDragBehavior::OnDragStartedInternal(const FInputDeviceState & InInput,const FInputCaptureData & InData)
```

AST · строки 104–107

```
106 Вызывает Target->OnDragStart(GetDeviceRay(InInput))
```

<a id="sym-831675"></a>

## UAvaSingleClickAndDragBehavior::OnClickDragInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Behaviors/AvaSingleClickAndDragBehavior.cpp, строка 109 · function

```
void UAvaSingleClickAndDragBehavior::OnClickDragInternal(const FInputDeviceState & InInput,const FInputCaptureData & InData)
```

AST · строки 109–112

```
111 Вызывает Target->OnClickDrag(GetDeviceRay(InInput))
```

<a id="sym-831676"></a>

## UAvaSingleClickAndDragBehavior::OnClickReleaseInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Behaviors/AvaSingleClickAndDragBehavior.cpp, строка 114 · function

```
void UAvaSingleClickAndDragBehavior::OnClickReleaseInternal(const FInputDeviceState & InInput,const FInputCaptureData & InData)
```

AST · строки 114–117

```
116 Вызывает Target->OnClickRelease(GetDeviceRay(InInput), bIsDragOperation)
```

<a id="sym-831677"></a>

## UAvaInteractiveToolsActorToolBuilder::CreateToolParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Builders/AvaInteractiveToolsActorToolBuilder.cpp, строка 8 · function

```
FAvaInteractiveToolsToolParameters UAvaInteractiveToolsActorToolBuilder::CreateToolParameters(FName InCategory,TSharedPtr<FUICommandInfo> InCommand,const FString & InIdentifier,int32 InPriority,TSubclassOf<AActor> InActorClass,TSubclassOf<UAvaInteractiveToolsActorTool> InToolClass)
```

AST · строки 8–22

```
12 Возвращает { InCommand, InIdentifier, InPriority, FAvalancheInteractiveToolsCreateBuilder::CreateLambda( [InCategory, InCommandWeak = InCommand.ToWeakPtr(), InIdentifier, InPriority, InActorClass, InToolClass](UEdMode* InEdMode) { return CreateActorToolBuilder(InEdMode, InCategory, InCommandWeak.Pin(), InIdentifier, InPriority, InActorClass, InToolClass); }) }
```

<a id="sym-831678"></a>

## UAvaInteractiveToolsActorToolBuilder::CreateToolParameters::__anon046b2fef0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Builders/AvaInteractiveToolsActorToolBuilder.cpp, строка 18 · function

```
UAvaInteractiveToolsActorToolBuilder::CreateToolParameters::__anon046b2fef0102()
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — [InCategory, InCommandWeak = InCommand.ToWeakPtr(), InIdentifier, InPriority, InActorClass, InToolClass]
19 Возвращает CreateActorToolBuilder(InEdMode, InCategory, InCommandWeak.Pin(), InIdentifier, InPriority, InActorClass, InToolClass)
```

<a id="sym-831679"></a>

## UAvaInteractiveToolsActorToolBuilder::CreateActorToolBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Builders/AvaInteractiveToolsActorToolBuilder.cpp, строка 24 · function

```
UAvaInteractiveToolsActorToolBuilder * UAvaInteractiveToolsActorToolBuilder::CreateActorToolBuilder(UEdMode * InEdMode,FName InCategory,TSharedPtr<FUICommandInfo> InCommand,const FString & InIdentifier,int32 InPriority,TSubclassOf<AActor> InActorClass,TSubclassOf<UAvaInteractiveToolsActorTool> InToolClass)
```

AST · строки 24–42

```
28 Вызывает check(InEdMode)
30 Объявляет — UClass* ActorClassLocal = InActorClass.Get();
31 Вызывает check(ActorClassLocal && !(ActorClassLocal->ClassFlags & EClassFlags::CLASS_Abstract))
33 Объявляет — UAvaInteractiveToolsActorToolBuilder* NewToolBuilder = NewObject<UAvaInteractiveToolsActorToolBuilder>(InEdMode);
34 Записывает в NewToolBuilder->Category значение InCategory
35 Записывает в NewToolBuilder->Command значение InCommand
36 Записывает в NewToolBuilder->Identifier значение InIdentifier
37 Записывает в NewToolBuilder->Priority значение InPriority
38 Записывает в NewToolBuilder->ActorClass значение InActorClass
39 Записывает в NewToolBuilder->ToolClass значение InToolClass
41 Возвращает NewToolBuilder
```

<a id="sym-831680"></a>

## UAvaInteractiveToolsActorToolBuilder::BuildTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Builders/AvaInteractiveToolsActorToolBuilder.cpp, строка 44 · function

```
UInteractiveTool * UAvaInteractiveToolsActorToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 44–54

```
46 Объявляет — UAvaInteractiveToolsActorTool* ActorTool = NewObject<UAvaInteractiveToolsActorTool>(SceneState.ToolManager, ToolClass);
47 Записывает в ActorTool->Category значение Category
48 Записывает в ActorTool->Command значение Command
49 Записывает в ActorTool->Identifier значение Identifier
50 Записывает в ActorTool->Priority значение Priority
51 Записывает в ActorTool->ActorClass значение ActorClass
53 Возвращает ActorTool
```

<a id="sym-831681"></a>

## UAvaInteractiveToolsActorToolBuilder::UAvaInteractiveToolsActorToolBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Builders/AvaInteractiveToolsActorToolBuilder.cpp, строка 56 · function

```
UAvaInteractiveToolsActorToolBuilder::UAvaInteractiveToolsActorToolBuilder()
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-831682"></a>

## UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateToolParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Builders/AvaInteractiveToolsStaticMeshActorToolBuilder.cpp, строка 9 · function

```
FAvaInteractiveToolsToolParameters UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateToolParameters(FName InCategory,TSharedPtr<FUICommandInfo> InCommand,const FString & InIdentifier,int32 InPriority,UStaticMesh * InStaticMesh,TSubclassOf<UAvaInteractiveToolsStaticMeshActorTool> InToolClass)
```

AST · строки 9–23

```
13 Возвращает { InCommand, InIdentifier, InPriority, FAvalancheInteractiveToolsCreateBuilder::CreateLambda( [InCategory, InCommandWeak = InCommand.ToWeakPtr(), InIdentifier, InPriority, InStaticMesh, InToolClass](UEdMode* InEdMode) { return CreateStaticMeshActorToolBuilder(InEdMode, InCategory, InCommandWeak.Pin(), InIdentifier, InPriority, InStaticMesh, InToolClass); }) }
```

<a id="sym-831683"></a>

## UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateToolParameters::__anon45ebb1440102

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Builders/AvaInteractiveToolsStaticMeshActorToolBuilder.cpp, строка 19 · function

```
UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateToolParameters::__anon45ebb1440102()
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — [InCategory, InCommandWeak = InCommand.ToWeakPtr(), InIdentifier, InPriority, InStaticMesh, InToolClass]
20 Возвращает CreateStaticMeshActorToolBuilder(InEdMode, InCategory, InCommandWeak.Pin(), InIdentifier, InPriority, InStaticMesh, InToolClass)
```

<a id="sym-831684"></a>

## UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateToolParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Builders/AvaInteractiveToolsStaticMeshActorToolBuilder.cpp, строка 25 · function

```
FAvaInteractiveToolsToolParameters UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateToolParameters(FName InCategory,TSharedPtr<FUICommandInfo> InCommand,const FString & InIdentifier,int32 InPriority,const TCHAR * InStaticMeshPath,TSubclassOf<UAvaInteractiveToolsStaticMeshActorTool> InToolClass)
```

AST · строки 25–32

```
29 Объявляет — UStaticMesh* StaticMesh = LoadObject<UStaticMesh>(nullptr, InStaticMeshPath);
31 Возвращает CreateToolParameters(InCategory, InCommand, InIdentifier, InPriority, StaticMesh, InToolClass)
```

<a id="sym-831685"></a>

## UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateStaticMeshActorToolBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Builders/AvaInteractiveToolsStaticMeshActorToolBuilder.cpp, строка 34 · function

```
UAvaInteractiveToolsStaticMeshActorToolBuilder * UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateStaticMeshActorToolBuilder(UEdMode * InEdMode,FName InCategory,TSharedPtr<FUICommandInfo> InCommand,const FString & InIdentifier,int32 InPriority,UStaticMesh * InStaticMesh,TSubclassOf<UAvaInteractiveToolsStaticMeshActorTool> InToolClass)
```

AST · строки 34–50

```
38 Вызывает check(InEdMode)
39 Вызывает check(InStaticMesh)
41 Объявляет — UAvaInteractiveToolsStaticMeshActorToolBuilder* NewToolBuilder = NewObject<UAvaInteractiveToolsStaticMeshActorToolBuilder>(InEdMode);
42 Записывает в NewToolBuilder->Category значение InCategory
43 Записывает в NewToolBuilder->Command значение InCommand
44 Записывает в NewToolBuilder->Identifier значение InIdentifier
45 Записывает в NewToolBuilder->Priority значение InPriority
46 Записывает в NewToolBuilder->StaticMesh значение InStaticMesh
47 Записывает в NewToolBuilder->ToolClass значение InToolClass
49 Возвращает NewToolBuilder
```

<a id="sym-831686"></a>

## UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateStaticMeshActorToolBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Builders/AvaInteractiveToolsStaticMeshActorToolBuilder.cpp, строка 52 · function

```
UAvaInteractiveToolsStaticMeshActorToolBuilder * UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateStaticMeshActorToolBuilder(UEdMode * InEdMode,FName InCategory,TSharedPtr<FUICommandInfo> InCommand,const FString & InIdentifier,int32 InPriority,const TCHAR * InStaticMeshPath,TSubclassOf<UAvaInteractiveToolsStaticMeshActorTool> InToolClass)
```

AST · строки 52–59

```
56 Объявляет — UStaticMesh* StaticMesh = LoadObject<UStaticMesh>(nullptr, InStaticMeshPath);
58 Возвращает CreateStaticMeshActorToolBuilder(InEdMode, InCategory, InCommand, InIdentifier, InPriority, StaticMesh, InToolClass)
```

<a id="sym-831687"></a>

## UAvaInteractiveToolsStaticMeshActorToolBuilder::BuildTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Builders/AvaInteractiveToolsStaticMeshActorToolBuilder.cpp, строка 61 · function

```
UInteractiveTool * UAvaInteractiveToolsStaticMeshActorToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 61–71

```
63 Объявляет — UAvaInteractiveToolsStaticMeshActorTool* StaticMeshActorTool = NewObject<UAvaInteractiveToolsStaticMeshActorTool>(SceneState.ToolManager);
64 Записывает в StaticMeshActorTool->Category значение Category
65 Записывает в StaticMeshActorTool->Command значение Command
66 Записывает в StaticMeshActorTool->Identifier значение Identifier
67 Записывает в StaticMeshActorTool->Priority значение Priority
68 Записывает в StaticMeshActorTool->StaticMesh значение StaticMesh
70 Возвращает StaticMeshActorTool
```

<a id="sym-831688"></a>

## UAvaInteractiveToolsStaticMeshActorToolBuilder::UAvaInteractiveToolsStaticMeshActorToolBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Builders/AvaInteractiveToolsStaticMeshActorToolBuilder.cpp, строка 73 · function

```
UAvaInteractiveToolsStaticMeshActorToolBuilder::UAvaInteractiveToolsStaticMeshActorToolBuilder()
```

AST · строки 73–75

```
74 Пустое тело функции.
```

<a id="sym-831689"></a>

## UAvaInteractiveToolsToolBuilder::CreateToolBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Builders/AvaInteractiveToolsToolBuilder.cpp, строка 9 · function

```
UAvaInteractiveToolsToolBuilder * UAvaInteractiveToolsToolBuilder::CreateToolBuilder(UEdMode * InEdMode,TSubclassOf<UAvaInteractiveToolsToolBase> InToolClass)
```

AST · строки 9–20

```
12 Вызывает check(InEdMode)
14 Объявляет — UClass* ToolClassLocal = InToolClass.Get();
15 Вызывает check(ToolClassLocal && !(ToolClassLocal->ClassFlags & EClassFlags::CLASS_Abstract))
17 Объявляет — UAvaInteractiveToolsToolBuilder* NewToolBuilder = NewObject<UAvaInteractiveToolsToolBuilder>(InEdMode);
18 Записывает в NewToolBuilder->ToolClass значение InToolClass
19 Возвращает NewToolBuilder
```

<a id="sym-831690"></a>

## UAvaInteractiveToolsToolBuilder::BuildTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Builders/AvaInteractiveToolsToolBuilder.cpp, строка 22 · function

```
UInteractiveTool * UAvaInteractiveToolsToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 22–25

```
24 Возвращает NewObject<UAvaInteractiveToolsToolBase>(SceneState.ToolManager, ToolClass)
```

<a id="sym-831691"></a>

## UAvaInteractiveToolsToolBuilder::UAvaInteractiveToolsToolBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Builders/AvaInteractiveToolsToolBuilder.cpp, строка 27 · function

```
UAvaInteractiveToolsToolBuilder::UAvaInteractiveToolsToolBuilder()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-831692"></a>

## UAvaInteractiveToolsEdMode::UAvaInteractiveToolsEdMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.cpp, строка 19 · function

```
UAvaInteractiveToolsEdMode::UAvaInteractiveToolsEdMode()
```

AST · строки 19–27

```
21 Записывает в Info значение FEditorModeInfo(IAvalancheInteractiveToolsModule::EM_AvaInteractiveToolsEdModeId, LOCTEXT("AvaInteractiveToolsEdModeName", "Motion Design"), FSlateIcon(FAvaInteractiveToolsStyle::Get().GetStyleSetName(), TEXT("Icons.Toolbox")), true)
26 Записывает в LastActiveTool значение ""
```

<a id="sym-831693"></a>

## UAvaInteractiveToolsEdMode::IsCompatibleWith

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.cpp, строка 43 · function

```
bool UAvaInteractiveToolsEdMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

AST · строки 43–46

```
45 Возвращает !UE::AvaInteractiveToolsEditorMode::Private::IncompatibleEdModes.Contains(OtherModeID)
```

<a id="sym-831694"></a>

## UAvaInteractiveToolsEdMode::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.cpp, строка 48 · function

```
void UAvaInteractiveToolsEdMode::BindCommands()
```

AST · строки 48–97

```
50 Вызывает Super::BindCommands()
52 Объявляет — const FAvaInteractiveToolsCommands& ToolManagerCommands = FAvaInteractiveToolsCommands::Get();
53 Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
55 Вызывает CommandList->MapAction( ToolManagerCommands.CancelActiveTool, FExecuteAction::CreateWeakLambda(this, [this]() { GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel); }), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible(), EUIActionRepeatMode::RepeatDisabled )
67 Вызывает CommandList->MapAction( ToolManagerCommands.ToggleViewportToolbar, FExecuteAction::CreateWeakLambda(this, [this]() { if (Toolkit.IsValid()) { FAvaInteractiveToolsEdModeToolkit* AITToolkit = static_cast<FAvaInteractiveToolsEdModeToolkit*>(Toolkit.Get()); AITToolkit->SetViewportToolbarVisibility(!AITToolkit->GetViewportToolbarVisibility()); } }), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible(), EUIActionRepeatMode::RepeatDisabled )
83 Вызывает CommandList->MapAction( ToolManagerCommands.OpenViewportToolbarSettings, FExecuteAction::CreateWeakLambda(this, [this]() { if (const UAvaInteractiveToolsSettings* Settings = UAvaInteractiveToolsSettings::Get()) { Settings->OpenEditorSettingsWindow(); } }), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible(), EUIActionRepeatMode::RepeatDisabled )
```

<a id="sym-831695"></a>

## UAvaInteractiveToolsEdMode::BindCommands::__anon1f1080930102

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.cpp, строка 58 · function

```
UAvaInteractiveToolsEdMode::BindCommands::__anon1f1080930102()
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — [this]
59 Вызывает GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel)
```

<a id="sym-831696"></a>

## UAvaInteractiveToolsEdMode::BindCommands::__anon1f1080930202

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.cpp, строка 70 · function

```
UAvaInteractiveToolsEdMode::BindCommands::__anon1f1080930202()
```

Лямбда AST · строки 70–76

```
69 Захват лямбды — [this]
71 Если (Toolkit.IsValid())
73   Объявляет — FAvaInteractiveToolsEdModeToolkit* AITToolkit = static_cast<FAvaInteractiveToolsEdModeToolkit*>(Toolkit.Get());
74   Вызывает AITToolkit->SetViewportToolbarVisibility(!AITToolkit->GetViewportToolbarVisibility())
```

<a id="sym-831697"></a>

## UAvaInteractiveToolsEdMode::BindCommands::__anon1f1080930302

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.cpp, строка 86 · function

```
UAvaInteractiveToolsEdMode::BindCommands::__anon1f1080930302()
```

Лямбда AST · строки 86–91

```
85 Захват лямбды — [this]
87 Если (const UAvaInteractiveToolsSettings* Settings = UAvaInteractiveToolsSettings::Get())
89   Вызывает Settings->OpenEditorSettingsWindow()
```

<a id="sym-831698"></a>

## UAvaInteractiveToolsEdMode::Enter

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.cpp, строка 99 · function

```
void UAvaInteractiveToolsEdMode::Enter()
```

AST · строки 99–148

```
101 Вызывает UEdMode::Enter()
103 Объявляет — UInteractiveToolManager* Manager = GetToolManager(EToolsContextScope::EdMode);
105 Если (UEditorInteractiveToolsContext* ToolContext = GetInteractiveToolsContext(EToolsContextScope::EdMode))
107   Вызывает ToolContext->ContextObjectStore->AddContextObject(this)
110 Объявляет — const TMap<FName, TSharedPtr<FUICommandInfo>>& Categories = IAvalancheInteractiveToolsModule::Get().GetCategories();
112 Перебор — for (const TPair<FName, TSharedPtr<FUICommandInfo>>& Category : Categories)
114   Если (Category.Value.IsValid())
116     Объявляет — TArray<TSharedPtr<FUICommandInfo>> CategoryCommands;
117     Объявляет — const TArray<FAvaInteractiveToolsToolParameters>* ToolList = IAvalancheInteractiveToolsModule::Get().GetTools(Category.Key);
119     Если (ToolList)
121       Перебор — for (const FAvaInteractiveToolsToolParameters& Tool : *ToolList)
123         Если (Tool.UICommand.IsValid() && Tool.CreateBuilder.IsBound())
125           Если (Manager)
127             Вызывает Manager->UnregisterToolType(Tool.ToolIdentifier)
130           Вызывает RegisterTool(Tool.UICommand, Tool.ToolIdentifier, Tool.CreateBuilder.Execute(this), EToolsContextScope::EdMode)
137 Если (FEditorModeTools* ModeTools = GetModeManager())
139   Если (USelection* ActorSelection = ModeTools->GetSelectedActors())
141     Если (UTypedElementSelectionSet* ActorSelectionSet = ActorSelection->GetElementSelectionSet())
143       Записывает в WeakActorSelectionSet значение ActorSelectionSet
144       Вызывает ActorSelectionSet->OnChanged().AddUObject(this, &UAvaInteractiveToolsEdMode::OnActorSelectionChange)
```

<a id="sym-831699"></a>

## UAvaInteractiveToolsEdMode::CreateToolkit

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.cpp, строка 150 · function

```
void UAvaInteractiveToolsEdMode::CreateToolkit()
```

AST · строки 150–153

```
152 Записывает в Toolkit значение MakeShared<FAvaInteractiveToolsEdModeToolkit>()
```

<a id="sym-831700"></a>

## UAvaInteractiveToolsEdMode::GetModeCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.cpp, строка 155 · function

```
TMap<FName,TArray<TSharedPtr<FUICommandInfo>>> UAvaInteractiveToolsEdMode::GetModeCommands() const
```

AST · строки 155–187

```
157 Объявляет — TMap<FName, TArray<TSharedPtr<FUICommandInfo>>> ToolCommands;
159 Объявляет — const TMap<FName, TSharedPtr<FUICommandInfo>>& Categories = IAvalancheInteractiveToolsModule::Get().GetCategories();
161 Перебор — for (const TPair<FName, TSharedPtr<FUICommandInfo>>& Category : Categories)
163   Если (Category.Value.IsValid())
165     Объявляет — TArray<TSharedPtr<FUICommandInfo>> CategoryCommands;
166     Объявляет — const TArray<FAvaInteractiveToolsToolParameters>* ToolList = IAvalancheInteractiveToolsModule::Get().GetTools(Category.Key);
168     Если (ToolList)
170       Перебор — for (const FAvaInteractiveToolsToolParameters& Tool : *ToolList)
172         Если (Tool.UICommand.IsValid())
174           Вызывает CategoryCommands.Add(Tool.UICommand)
179     Если (CategoryCommands.IsEmpty() == false)
181       Вызывает ToolCommands.Emplace(Category.Key, CategoryCommands)
186 Возвращает ToolCommands
```

<a id="sym-831701"></a>

## UAvaInteractiveToolsEdMode::Exit

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.cpp, строка 189 · function

```
void UAvaInteractiveToolsEdMode::Exit()
```

AST · строки 189–209

```
191 Вызывает Super::Exit()
194 Если (UTypedElementSelectionSet* StrongActorSelectionSet = WeakActorSelectionSet.Get())
196   Вызывает StrongActorSelectionSet->OnChanged().RemoveAll(this)
197   Вызывает WeakActorSelectionSet.Reset()
199 Иначе
199   Если (FEditorModeTools* ModeTools = GetModeManager())
201     Если (USelection* ActorSelection = ModeTools->GetSelectedActors())
203       Если (UTypedElementSelectionSet* ActorSelectionSet = ActorSelection->GetElementSelectionSet())
205         Вызывает ActorSelectionSet->OnChanged().RemoveAll(this)
```

<a id="sym-831702"></a>

## UAvaInteractiveToolsEdMode::OnToolPaletteChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.cpp, строка 211 · function

```
void UAvaInteractiveToolsEdMode::OnToolPaletteChanged(FName InPaletteName)
```

AST · строки 211–214

```
213 Записывает в LastActiveTool значение ""
```

<a id="sym-831703"></a>

## UAvaInteractiveToolsEdMode::OnToolSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.cpp, строка 216 · function

```
void UAvaInteractiveToolsEdMode::OnToolSetup(UInteractiveTool * InTool)
```

AST · строки 216–226

```
218 Если (UInteractiveToolsContext* Context = GetInteractiveToolsContext(EToolsContextScope::EdMode))
220   Записывает в LastActiveTool значение Context->GetActiveToolName(EToolSide::Left)
222 Иначе
224   Записывает в LastActiveTool значение ""
```

<a id="sym-831704"></a>

## UAvaInteractiveToolsEdMode::OnToolShutdown

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.cpp, строка 228 · function

```
void UAvaInteractiveToolsEdMode::OnToolShutdown(UInteractiveTool * InTool,EToolShutdownType InShutdownType)
```

AST · строки 228–236

```
230 Записывает в LastActiveTool значение ""
232 Если (UEditorInteractiveToolsContext* Context = GetInteractiveToolsContext())
234   Вызывает Context->EndTool(InShutdownType)
```

<a id="sym-831705"></a>

## UAvaInteractiveToolsEdMode::OnToolActivateEnd

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.cpp, строка 238 · function

```
void UAvaInteractiveToolsEdMode::OnToolActivateEnd()
```

AST · строки 238–241

```
240 Записывает в LastToolActivateTime значение FApp::GetCurrentTime()
```

<a id="sym-831706"></a>

## UAvaInteractiveToolsEdMode::OnActorSelectionChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.cpp, строка 243 · function

```
void UAvaInteractiveToolsEdMode::OnActorSelectionChange(const UTypedElementSelectionSet * InSelectionSet)
```

AST · строки 243–268

```
245 Объявляет — UInteractiveToolManager* ToolManager = GetToolManager();
247 Если (!ToolManager)
249   Завершает вызов без значения
253 Если (ToolManager->GetActiveTool(EToolSide::Left))
255   Завершает вызов без значения
258 Объявляет — TSharedPtr<FModeToolkit> ToolkitPin = GetToolkit().Pin();
260 Если (!ToolkitPin)
262   Завершает вызов без значения
265 Объявляет — AActor* SelectedActor = InSelectionSet->GetTopSelectedObject<AActor>();
266 Объявляет — UObject* DetailsObject = UAvaInteractiveToolsToolBase::GetDetailsObjectFromActor(SelectedActor);
267 Вызывает ToolkitPin->SetModeSettingsObject(DetailsObject)
```

<a id="sym-831707"></a>

## UAvaInteractiveToolsEdMode::UAvaInteractiveToolsEdMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.h, строка 18 · prototype

```
UAvaInteractiveToolsEdMode::UAvaInteractiveToolsEdMode()
```

[Разбор связанной реализации](symbols-0832.md#sym-831692)

<a id="sym-831708"></a>

## UAvaInteractiveToolsEdMode::~UAvaInteractiveToolsEdMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.h, строка 19 · prototype

```
UAvaInteractiveToolsEdMode::~UAvaInteractiveToolsEdMode()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-831709"></a>

## UAvaInteractiveToolsEdMode::IsCompatibleWith

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.h, строка 22 · prototype

```
bool UAvaInteractiveToolsEdMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831693)

Комментарий исходника

```
~ Begin UEdMode interface
```

<a id="sym-831710"></a>

## UAvaInteractiveToolsEdMode::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.h, строка 23 · prototype

```
void UAvaInteractiveToolsEdMode::BindCommands()
```

[Разбор связанной реализации](symbols-0832.md#sym-831694)

<a id="sym-831711"></a>

## UAvaInteractiveToolsEdMode::Enter

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.h, строка 24 · prototype

```
void UAvaInteractiveToolsEdMode::Enter()
```

[Разбор связанной реализации](symbols-0832.md#sym-831698)

<a id="sym-831712"></a>

## UAvaInteractiveToolsEdMode::CreateToolkit

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.h, строка 25 · prototype

```
void UAvaInteractiveToolsEdMode::CreateToolkit()
```

[Разбор связанной реализации](symbols-0832.md#sym-831699)

<a id="sym-831713"></a>

## UAvaInteractiveToolsEdMode::GetModeCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.h, строка 26 · prototype

```
TMap<FName,TArray<TSharedPtr<FUICommandInfo>>> UAvaInteractiveToolsEdMode::GetModeCommands() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831700)

<a id="sym-831714"></a>

## UAvaInteractiveToolsEdMode::Exit

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.h, строка 27 · prototype

```
void UAvaInteractiveToolsEdMode::Exit()
```

[Разбор связанной реализации](symbols-0832.md#sym-831701)

<a id="sym-831715"></a>

## UAvaInteractiveToolsEdMode::OnToolPaletteChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.h, строка 30 · prototype

```
void UAvaInteractiveToolsEdMode::OnToolPaletteChanged(FName InPaletteName)
```

[Разбор связанной реализации](symbols-0832.md#sym-831702)

<a id="sym-831716"></a>

## UAvaInteractiveToolsEdMode::OnToolSetup

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.h, строка 31 · prototype

```
void UAvaInteractiveToolsEdMode::OnToolSetup(UInteractiveTool * InTool)
```

[Разбор связанной реализации](symbols-0832.md#sym-831703)

<a id="sym-831717"></a>

## UAvaInteractiveToolsEdMode::OnToolShutdown

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.h, строка 32 · prototype

```
void UAvaInteractiveToolsEdMode::OnToolShutdown(UInteractiveTool * InTool,EToolShutdownType InShutdownType)
```

[Разбор связанной реализации](symbols-0832.md#sym-831704)

<a id="sym-831718"></a>

## UAvaInteractiveToolsEdMode::GetLastActiveTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.h, строка 33 · function

```
FString UAvaInteractiveToolsEdMode::GetLastActiveTool() const
```

AST · строки 33–33

```
33 Возвращает LastActiveTool
```

<a id="sym-831719"></a>

## UAvaInteractiveToolsEdMode::GetLastToolActivateTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.h, строка 34 · function

```
double UAvaInteractiveToolsEdMode::GetLastToolActivateTime() const
```

AST · строки 34–34

```
34 Возвращает LastToolActivateTime
```

<a id="sym-831720"></a>

## UAvaInteractiveToolsEdMode::OnToolActivateEnd

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.h, строка 35 · prototype

```
void UAvaInteractiveToolsEdMode::OnToolActivateEnd()
```

[Разбор связанной реализации](symbols-0832.md#sym-831705)

<a id="sym-831721"></a>

## UAvaInteractiveToolsEdMode::OnActorSelectionChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdMode.h, строка 42 · prototype

```
void UAvaInteractiveToolsEdMode::OnActorSelectionChange(const UTypedElementSelectionSet * InSelectionSet)
```

[Разбор связанной реализации](symbols-0832.md#sym-831706)

<a id="sym-831722"></a>

## FAvaInteractiveToolsEdModeToolkit::FAvaInteractiveToolsEdModeToolkit

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 19 · function

```
FAvaInteractiveToolsEdModeToolkit::FAvaInteractiveToolsEdModeToolkit()
```

Выполняет присваивание bUsesToolkitBuilder из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–22

```
21 Записывает в bUsesToolkitBuilder значение true
```

<a id="sym-831723"></a>

## FAvaInteractiveToolsEdModeToolkit::~FAvaInteractiveToolsEdModeToolkit

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 24 · function

```
FAvaInteractiveToolsEdModeToolkit::~FAvaInteractiveToolsEdModeToolkit()
```

AST · строки 24–30

```
26 Если (ToolkitHost.IsValid())
28   Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(ViewportToolbarWidget.ToSharedRef())
```

<a id="sym-831724"></a>

## FAvaInteractiveToolsEdModeToolkit::SetViewportToolbarVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 32 · function

```
void FAvaInteractiveToolsEdModeToolkit::SetViewportToolbarVisibility(bool bInShow)
```

Выполняет присваивание bViewportToolbarVisible из bInShow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в bViewportToolbarVisible значение bInShow
```

<a id="sym-831725"></a>

## FAvaInteractiveToolsEdModeToolkit::GetToolkitFName

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 37 · function

```
FName FAvaInteractiveToolsEdModeToolkit::GetToolkitFName() const
```

AST · строки 37–41

```
39 Объявляет — static const FName ToolkitName("ModelingToolsEditorMode");
40 Возвращает ToolkitName
```

<a id="sym-831726"></a>

## FAvaInteractiveToolsEdModeToolkit::GetBaseToolkitName

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 43 · function

```
FText FAvaInteractiveToolsEdModeToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "AvaInteractiveToolsEdMode Tool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает LOCTEXT("DisplayName", "AvaInteractiveToolsEdMode Tool")
```

<a id="sym-831727"></a>

## FAvaInteractiveToolsEdModeToolkit::GetInlineContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 48 · function

```
TSharedPtr<SWidget> FAvaInteractiveToolsEdModeToolkit::GetInlineContent() const
```

AST с фрагментами · строки 48–59

```
50 Вызывает checkf(ToolkitWidget.IsValid(), TEXT("Toolkit widget for interactive tools editor mode is invalid"))
52 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .VAlign(VAlign_Fill) [ ToolkitWidget.ToSharedRef() ]
```

<a id="sym-831728"></a>

## FAvaInteractiveToolsEdModeToolkit::GetToolPaletteNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 61 · function

```
void FAvaInteractiveToolsEdModeToolkit::GetToolPaletteNames(TArray<FName> & InPaletteName) const
```

AST · строки 61–65

```
63 Объявляет — const TMap<FName, TSharedPtr<FUICommandInfo>>& Categories = IAvalancheInteractiveToolsModule::Get().GetCategories();
64 Вызывает Categories.GetKeys(InPaletteName)
```

<a id="sym-831729"></a>

## FAvaInteractiveToolsEdModeToolkit::GetToolPaletteDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 67 · function

```
FText FAvaInteractiveToolsEdModeToolkit::GetToolPaletteDisplayName(FName InPaletteName) const
```

AST · строки 67–77

```
69 Объявляет — const TMap<FName, TSharedPtr<FUICommandInfo>>& Categories = IAvalancheInteractiveToolsModule::Get().GetCategories();
71 Если (const TSharedPtr<FUICommandInfo>* CommandInfo = Categories.Find(InPaletteName))
73   Возвращает CommandInfo->Get()->GetLabel()
76 Возвращает FText::FromName(InPaletteName)
```

<a id="sym-831730"></a>

## FAvaInteractiveToolsEdModeToolkit::OnToolPaletteChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 79 · function

```
void FAvaInteractiveToolsEdModeToolkit::OnToolPaletteChanged(FName InPaletteName)
```

AST · строки 79–85

```
81 Если (UAvaInteractiveToolsEdMode* AvaInteractiveToolsEdMode = Cast<UAvaInteractiveToolsEdMode>(GetScriptableEditorMode().Get()))
83   Вызывает AvaInteractiveToolsEdMode->OnToolPaletteChanged(InPaletteName)
```

<a id="sym-831731"></a>

## FAvaInteractiveToolsEdModeToolkit::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 87 · function

```
void FAvaInteractiveToolsEdModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

AST · строки 87–93

```
89 Вызывает FModeToolkit::Init(InitToolkitHost, InOwningMode)
91 Вызывает MakeViewportOverlayToolbar()
92 Вызывает MakeToolkitPalettes()
```

<a id="sym-831732"></a>

## FAvaInteractiveToolsEdModeToolkit::OnToolStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 95 · function

```
void FAvaInteractiveToolsEdModeToolkit::OnToolStarted(UInteractiveToolManager * InManager,UInteractiveTool * InTool)
```

AST · строки 95–98

```
96 Пустое тело функции.
```

<a id="sym-831733"></a>

## FAvaInteractiveToolsEdModeToolkit::OnToolEnded

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 100 · function

```
void FAvaInteractiveToolsEdModeToolkit::OnToolEnded(UInteractiveToolManager * InManager,UInteractiveTool * InTool)
```

AST · строки 100–103

```
101 Пустое тело функции.
```

<a id="sym-831734"></a>

## FAvaInteractiveToolsEdModeToolkit::InvokeUI

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 105 · function

```
void FAvaInteractiveToolsEdModeToolkit::InvokeUI()
```

AST · строки 105–111

```
107 Вызывает FModeToolkit::InvokeUI()
109 Объявляет — const TSharedPtr<SWidget> InlineContentWidget = GetInlineContent();
110 Вызывает InlineContentHolder->SetContent(InlineContentWidget.ToSharedRef())
```

<a id="sym-831735"></a>

## FAvaInteractiveToolsEdModeToolkit::RequestModeUITabs

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 113 · function

```
void FAvaInteractiveToolsEdModeToolkit::RequestModeUITabs()
```

AST · строки 113–130

```
115 Если (const TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin())
117   Записывает в PrimaryTabInfo.OnSpawnTab значение FOnSpawnTab::CreateSP(SharedThis(this), &FAvaInteractiveToolsEdModeToolkit::CreatePrimaryModePanel)
118   Записывает в PrimaryTabInfo.TabLabel значение LOCTEXT("MotionDesignToolboxTab", "Motion Design")
119   Записывает в PrimaryTabInfo.TabTooltip значение LOCTEXT("MotionDesignToolboxTabTooltipText", "Opens the Motion Design tab.")
120   Вызывает ModeUILayerPtr->SetModePanelInfo(UAssetEditorUISubsystem::TopLeftTabID, PrimaryTabInfo)
122   Если (!HasIntegratedToolPalettes() && !HasToolkitBuilder())
124     Записывает в ToolbarInfo.OnSpawnTab значение FOnSpawnTab::CreateSP(SharedThis(this), &FAvaInteractiveToolsEdModeToolkit::MakeModeToolbarTab)
125     Записывает в ToolbarInfo.TabLabel значение LOCTEXT("MotionDesignToolbarTab", "Motion Design Toolbar")
126     Записывает в ToolbarInfo.TabTooltip значение LOCTEXT("MotionDesignToolbarTabTooltipText", "Opens the toolbar for the Motion Design toolbox.")
127     Вызывает ModeUILayerPtr->SetModePanelInfo(UAssetEditorUISubsystem::VerticalToolbarID, ToolbarInfo)
```

<a id="sym-831736"></a>

## FAvaInteractiveToolsEdModeToolkit::MakeViewportOverlayToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 132 · function

```
void FAvaInteractiveToolsEdModeToolkit::MakeViewportOverlayToolbar()
```

AST · строки 132–258

```
134 Если (ViewportToolbarWidget.IsValid())
136   Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(ViewportToolbarWidget.ToSharedRef())
137   Вызывает ViewportToolbarWidget.Reset()
140 Объявляет — UAvaInteractiveToolsSettings* Settings = UAvaInteractiveToolsSettings::Get();
142 Если (!Settings)
144   Завершает вызов без значения
148 Вызывает Settings->OnSettingChanged().RemoveAll(this)
149 Вызывает Settings->OnSettingChanged().AddSP(this, &FAvaInteractiveToolsEdModeToolkit::OnSettingsChanged)
151 Если (Settings->ViewportToolbarPosition == EAvaInteractiveToolsViewportToolbarPosition::None)
153   Завершает вызов без значения
157 Вызывает GetToolkitHost()->OnActiveViewportChanged().RemoveAll(this)
158 Вызывает GetToolkitHost()->OnActiveViewportChanged().AddSP(this, &FAvaInteractiveToolsEdModeToolkit::OnViewportChanged)
160 Объявляет — const TSharedRef<FUICommandList> ToolkitCommandList = GetToolkitCommands();
162 Объявляет — auto SetupToolbar = [&ToolkitCommandList, &Settings](FToolBarBuilder& InToolbarBuilder) { InToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed); InToolbarBuilder.SetStyle(&FAvaInteractiveToolsStyle::Get(), "ViewportToolbar"); for (const TPair<FName, TSharedPtr<FUICommandInfo>>& Category : IAvalancheInteractiveToolsModule::Get().GetCategories()) { if (!Category.Value.IsValid()) { continue; } InToolbarBuilder.AddWidget( SNew(SAvaInteractiveToolsToolbarCategoryButton) .CommandList(ToolkitCommandList) .ShowLabel(Settings->bViewportToolbarLabelEnabled) .ToolCategory(Category.Key) ); } InToolbarBuilder.AddSeparator(); InToolbarBuilder.AddWidget( SNew(SAvaInteractiveToolsToolbarCategoryButton) .CommandList(ToolkitCommandList) .ShowLabel(Settings->bViewportToolbarLabelEnabled) .Command(FAvaInteractiveToolsCommands::Get().ToggleViewportToolbar) ); InToolbarBuilder.AddWidget( SNew(SAvaInteractiveToolsToolbarCategoryButton) .CommandList(ToolkitCommandList) .ShowLabel(Settings->bViewportToolbarLabelEnabled) .Command(FAvaInteractiveToolsCommands::Get().OpenViewportToolbarSettings) ); };
198 Объявляет — TSharedPtr<SWidget> ToolbarWidget;
199 Объявляет — EHorizontalAlignment HAlign;
200 Объявляет — EVerticalAlignment VAlign;
201 Если (Settings->ViewportToolbarPosition == EAvaInteractiveToolsViewportToolbarPosition::Bottom || Settings->ViewportToolbarPosition == EAvaInteractiveToolsViewportToolbarPosition::Top)
204   Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder( ToolkitCommandList, FMultiBoxCustomization::None, TSharedPtr<FExtender>(), /** ForceSmallIcon */false);
210   Вызывает SetupToolbar(ToolbarBuilder)
211   Записывает в ToolbarWidget значение ToolbarBuilder.MakeWidget()
213   Записывает в HAlign значение HAlign_Center
214   Записывает в VAlign значение Settings->ViewportToolbarPosition == EAvaInteractiveToolsViewportToolbarPosition::Bottom ? VAlign_Bottom : VAlign_Top
216 Иначе
218   Объявляет — FVerticalToolBarBuilder ToolbarBuilder( ToolkitCommandList, FMultiBoxCustomization::None, TSharedPtr<FExtender>(), /** ForceSmallIcon */false);
224   Вызывает SetupToolbar(ToolbarBuilder)
225   Записывает в ToolbarWidget значение ToolbarBuilder.MakeWidget()
227   Записывает в HAlign значение Settings->ViewportToolbarPosition == EAvaInteractiveToolsViewportToolbarPosition::Left ? HAlign_Left : HAlign_Right
228   Записывает в VAlign значение VAlign_Center
231 Операция — SAssignNew(ViewportToolbarWidget, SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign) .VAlign(VAlign) .Padding(0.f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("EditorViewport.OverlayBrush")) .Padding(FMargin(3.0f, 6.0f, 3.f, 6.f)) [ ToolbarWidget.ToSharedRef() ] ]
245 Вызывает ViewportToolbarWidget->SetVisibility(TAttribute<EVisibility>::CreateLambda([this]() { // Only show when motion design mode is selected if (UAvaInteractiveToolsEdMode* AvaMode = Cast<UAvaInteractiveToolsEdMode>(GetScriptableEditorMode())) { // to avoid affecting other viewport overlay buttons return bViewportToolbarVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed; } return EVisibility::Collapsed; }))
257 Вызывает GetToolkitHost()->AddViewportOverlayWidget(ViewportToolbarWidget.ToSharedRef())
```

<a id="sym-831737"></a>

## FAvaInteractiveToolsEdModeToolkit::MakeViewportOverlayToolbar::__anon21dec4790102

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 163 · function

```
FAvaInteractiveToolsEdModeToolkit::MakeViewportOverlayToolbar::__anon21dec4790102(FToolBarBuilder& InToolbarBuilder)
```

Лямбда AST · строки 163–196

```
162 Захват лямбды — [&ToolkitCommandList, &Settings]
164 Вызывает InToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
165 Вызывает InToolbarBuilder.SetStyle(&FAvaInteractiveToolsStyle::Get(), "ViewportToolbar")
166 Перебор — for (const TPair<FName, TSharedPtr<FUICommandInfo>>& Category : IAvalancheInteractiveToolsModule::Get().GetCategories())
168   Если (!Category.Value.IsValid())
170     Переходит к следующей итерации — continue;
173   Вызывает InToolbarBuilder.AddWidget( SNew(SAvaInteractiveToolsToolbarCategoryButton) .CommandList(ToolkitCommandList) .ShowLabel(Settings->bViewportToolbarLabelEnabled) .ToolCategory(Category.Key) )
181 Вызывает InToolbarBuilder.AddSeparator()
183 Вызывает InToolbarBuilder.AddWidget( SNew(SAvaInteractiveToolsToolbarCategoryButton) .CommandList(ToolkitCommandList) .ShowLabel(Settings->bViewportToolbarLabelEnabled) .Command(FAvaInteractiveToolsCommands::Get().ToggleViewportToolbar) )
190 Вызывает InToolbarBuilder.AddWidget( SNew(SAvaInteractiveToolsToolbarCategoryButton) .CommandList(ToolkitCommandList) .ShowLabel(Settings->bViewportToolbarLabelEnabled) .Command(FAvaInteractiveToolsCommands::Get().OpenViewportToolbarSettings) )
```

<a id="sym-831738"></a>

## FAvaInteractiveToolsEdModeToolkit::MakeViewportOverlayToolbar::__anon21dec4790202

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 246 · function

```
FAvaInteractiveToolsEdModeToolkit::MakeViewportOverlayToolbar::__anon21dec4790202()
```

Лямбда AST · строки 246–255

```
245 Захват лямбды — [this]
248 Если (UAvaInteractiveToolsEdMode* AvaMode = Cast<UAvaInteractiveToolsEdMode>(GetScriptableEditorMode()))
251   Возвращает bViewportToolbarVisible ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
254 Возвращает EVisibility::Collapsed
```

<a id="sym-831739"></a>

## FAvaInteractiveToolsEdModeToolkit::MakeToolkitPalettes

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 260 · function

```
void FAvaInteractiveToolsEdModeToolkit::MakeToolkitPalettes()
```

AST с фрагментами · строки 260–338

```
262 Объявляет — const UAvaInteractiveToolsEdMode* AvaInteractiveToolsMode = CastChecked<UAvaInteractiveToolsEdMode>(GetScriptableEditorMode().Get());
264 Вызывает ModeDetailsView->SetIsPropertyVisibleDelegate( FIsPropertyVisible::CreateLambda( [](const FPropertyAndParent& InPropertyAndParent) -> bool { static const FString Material = FString(TEXT("Material")); static const FName Category = FName(TEXT("Category")); const FString CategoryMeta = InPropertyAndParent.Property.GetMetaData(Category); return CategoryMeta != Material; } ))
275 Записывает в ToolkitSections значение MakeShared<FToolkitSections>()
278 Записывает в ToolkitSections->ToolWarningArea значение SNew(STextBlock) .Text(this, &FAvaInteractiveToolsEdModeToolkit::GetToolWarningText) .AutoWrapText(true)
282 Записывает в ToolkitBuilder значение MakeShared<FToolkitBuilder>( AvaInteractiveToolsMode->GetModeInfo().ToolbarCustomizationName, GetToolkitCommands(), ToolkitSections)
287 Объявляет — const TMap<FName, TSharedPtr<FUICommandInfo>>& Categories = IAvalancheInteractiveToolsModule::Get().GetCategories();
288 Объявляет — TSharedPtr<FUICommandInfo> FirstCategoryCommand = nullptr;
291 Перебор — for (const TPair<FName, TSharedPtr<FUICommandInfo>>& Category : Categories)
293   Если (Category.Value.IsValid())
295     Объявляет — TArray<TSharedPtr<FUICommandInfo>> CategoryCommands;
297     Если (const TArray<FAvaInteractiveToolsToolParameters>* ToolList = IAvalancheInteractiveToolsModule::Get().GetTools(Category.Key))
299       Перебор — for (const FAvaInteractiveToolsToolParameters& Tool : *ToolList)
301         Если (Tool.UICommand.IsValid())
303           Вызывает CategoryCommands.Add(Tool.UICommand)
308     Если (CategoryCommands.IsEmpty() == false)
310       Вызывает ToolkitBuilder->AddPalette(MakeShared<FToolPalette>(Category.Value.ToSharedRef(), CategoryCommands))
312       Если (FirstCategoryCommand.IsValid() == false)
314         Записывает в FirstCategoryCommand значение Category.Value
320 Если (FirstCategoryCommand.IsValid())
322   Вызывает ToolkitBuilder->SetActivePaletteOnLoad(FirstCategoryCommand.Get())
325 Вызывает ToolkitBuilder->UpdateWidget()
327 Объявляет — const TSharedPtr<SWidget> ToolkitGeneratedWidget = ToolkitBuilder->GenerateWidget();
329 Вызывает checkf(ToolkitGeneratedWidget.IsValid(), TEXT("Generated widget for interactive tools editor mode is invalid"))
331 Операция — SAssignNew(ToolkitWidget, SBorder) .HAlign(HAlign_Fill) .Padding(0) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ ToolkitGeneratedWidget->AsShared() ]
```

<a id="sym-831740"></a>

## FAvaInteractiveToolsEdModeToolkit::MakeToolkitPalettes::__anon21dec4790302

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 267 · function

```
bool FAvaInteractiveToolsEdModeToolkit::MakeToolkitPalettes::__anon21dec4790302(const FPropertyAndParent& InPropertyAndParent)
```

Лямбда AST · строки 267–272

```
266 Захват лямбды — []
268 Объявляет — static const FString Material = FString(TEXT("Material"));
269 Объявляет — static const FName Category = FName(TEXT("Category"));
270 Объявляет — const FString CategoryMeta = InPropertyAndParent.Property.GetMetaData(Category);
271 Возвращает CategoryMeta != Material
```

<a id="sym-831741"></a>

## FAvaInteractiveToolsEdModeToolkit::GetToolWarningText

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 340 · function

```
FText FAvaInteractiveToolsEdModeToolkit::GetToolWarningText() const
```

AST · строки 340–348

```
342 Объявляет — static const FText ToolActive = LOCTEXT("ActiveToolWarning", "Tool Active.\n\nSelect the tool again to perform the default action (if supported).\n\nRight click or press escape to cancel.");
343 Объявляет — static const FText ToolInactive = LOCTEXT("InactiveToolWarning", "Select a tool once to start drawing or double click to perform default action (if supported).");
345 Возвращает FAvalancheInteractiveToolsModule::Get().HasActiveTool() ? ToolActive : ToolInactive
```

<a id="sym-831742"></a>

## FAvaInteractiveToolsEdModeToolkit::OnSettingsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 350 · function

```
void FAvaInteractiveToolsEdModeToolkit::OnSettingsChanged(UObject * InSettings,FPropertyChangedEvent & InEvent)
```

AST · строки 350–356

```
352 Если (UAvaInteractiveToolsSettings::IsViewportToolbarProperty(InEvent.GetMemberPropertyName()))
354   Вызывает MakeViewportOverlayToolbar()
```

<a id="sym-831743"></a>

## FAvaInteractiveToolsEdModeToolkit::OnViewportChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.cpp, строка 358 · function

```
void FAvaInteractiveToolsEdModeToolkit::OnViewportChanged(TSharedPtr<IAssetViewport> InOldViewport,TSharedPtr<IAssetViewport> InNewViewport)
```

AST · строки 358–369

```
360 Если (!InNewViewport.IsValid())
362   Завершает вызов без значения
365 Если (InOldViewport != InNewViewport)
367   Вызывает MakeViewportOverlayToolbar()
```

<a id="sym-831744"></a>

## FAvaInteractiveToolsEdModeToolkit::FAvaInteractiveToolsEdModeToolkit

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 14 · prototype

```
FAvaInteractiveToolsEdModeToolkit::FAvaInteractiveToolsEdModeToolkit()
```

[Разбор связанной реализации](symbols-0832.md#sym-831722)

<a id="sym-831745"></a>

## FAvaInteractiveToolsEdModeToolkit::SetViewportToolbarVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 17 · prototype

```
void FAvaInteractiveToolsEdModeToolkit::SetViewportToolbarVisibility(bool bInShow)
```

[Разбор связанной реализации](symbols-0832.md#sym-831724)

<a id="sym-831746"></a>

## FAvaInteractiveToolsEdModeToolkit::GetViewportToolbarVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 18 · function

```
bool FAvaInteractiveToolsEdModeToolkit::GetViewportToolbarVisibility() const
```

AST · строки 18–21

```
20 Возвращает bViewportToolbarVisible
```

<a id="sym-831747"></a>

## FAvaInteractiveToolsEdModeToolkit::GetToolkitFName

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 25 · prototype

```
FName FAvaInteractiveToolsEdModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831725)

Комментарий исходника

```
~ Begin IToolkit
```

<a id="sym-831748"></a>

## FAvaInteractiveToolsEdModeToolkit::GetBaseToolkitName

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 26 · prototype

```
FText FAvaInteractiveToolsEdModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831726)

<a id="sym-831749"></a>

## FAvaInteractiveToolsEdModeToolkit::GetInlineContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 27 · prototype

```
TSharedPtr<SWidget> FAvaInteractiveToolsEdModeToolkit::GetInlineContent() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831727)

<a id="sym-831750"></a>

## FAvaInteractiveToolsEdModeToolkit::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 31 · prototype

```
void FAvaInteractiveToolsEdModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

[Разбор связанной реализации](symbols-0832.md#sym-831731)

Комментарий исходника

```
~ Begin FModeToolkit
```

<a id="sym-831751"></a>

## FAvaInteractiveToolsEdModeToolkit::GetToolPaletteNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 32 · prototype

```
void FAvaInteractiveToolsEdModeToolkit::GetToolPaletteNames(TArray<FName> & PaletteNames) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831728)

<a id="sym-831752"></a>

## FAvaInteractiveToolsEdModeToolkit::GetToolPaletteDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 33 · prototype

```
FText FAvaInteractiveToolsEdModeToolkit::GetToolPaletteDisplayName(FName Palette) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831729)

<a id="sym-831753"></a>

## FAvaInteractiveToolsEdModeToolkit::OnToolPaletteChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 34 · prototype

```
void FAvaInteractiveToolsEdModeToolkit::OnToolPaletteChanged(FName PaletteName)
```

[Разбор связанной реализации](symbols-0832.md#sym-831730)

<a id="sym-831754"></a>

## FAvaInteractiveToolsEdModeToolkit::HasIntegratedToolPalettes

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 35 · function

```
bool FAvaInteractiveToolsEdModeToolkit::HasIntegratedToolPalettes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-831755"></a>

## FAvaInteractiveToolsEdModeToolkit::HasExclusiveToolPalettes

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 36 · function

```
bool FAvaInteractiveToolsEdModeToolkit::HasExclusiveToolPalettes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-831756"></a>

## FAvaInteractiveToolsEdModeToolkit::OnToolStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 37 · prototype

```
void FAvaInteractiveToolsEdModeToolkit::OnToolStarted(UInteractiveToolManager * InManager,UInteractiveTool * InTool)
```

[Разбор связанной реализации](symbols-0832.md#sym-831732)

<a id="sym-831757"></a>

## FAvaInteractiveToolsEdModeToolkit::OnToolEnded

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 38 · prototype

```
void FAvaInteractiveToolsEdModeToolkit::OnToolEnded(UInteractiveToolManager * InManager,UInteractiveTool * InTool)
```

[Разбор связанной реализации](symbols-0832.md#sym-831733)

<a id="sym-831758"></a>

## FAvaInteractiveToolsEdModeToolkit::InvokeUI

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 39 · prototype

```
void FAvaInteractiveToolsEdModeToolkit::InvokeUI()
```

[Разбор связанной реализации](symbols-0832.md#sym-831734)

<a id="sym-831759"></a>

## FAvaInteractiveToolsEdModeToolkit::RequestModeUITabs

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 43 · prototype

```
void FAvaInteractiveToolsEdModeToolkit::RequestModeUITabs()
```

[Разбор связанной реализации](symbols-0832.md#sym-831735)

Комментарий исходника

```
~ Begin FModeToolkit
```

<a id="sym-831760"></a>

## FAvaInteractiveToolsEdModeToolkit::MakeViewportOverlayToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 48 · prototype

```
void FAvaInteractiveToolsEdModeToolkit::MakeViewportOverlayToolbar()
```

[Разбор связанной реализации](symbols-0832.md#sym-831736)

Комментарий исходника

```
Creates an viewport overlay toolbar
```

<a id="sym-831761"></a>

## FAvaInteractiveToolsEdModeToolkit::MakeToolkitPalettes

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 50 · prototype

```
void FAvaInteractiveToolsEdModeToolkit::MakeToolkitPalettes()
```

[Разбор связанной реализации](symbols-0832.md#sym-831739)

<a id="sym-831762"></a>

## FAvaInteractiveToolsEdModeToolkit::GetToolWarningText

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 52 · prototype

```
FText FAvaInteractiveToolsEdModeToolkit::GetToolWarningText() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831741)

<a id="sym-831763"></a>

## FAvaInteractiveToolsEdModeToolkit::OnSettingsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 54 · prototype

```
void FAvaInteractiveToolsEdModeToolkit::OnSettingsChanged(UObject * InSettings,FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0832.md#sym-831742)

<a id="sym-831764"></a>

## FAvaInteractiveToolsEdModeToolkit::OnViewportChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/EdMode/AvaInteractiveToolsEdModeToolkit.h, строка 55 · prototype

```
void FAvaInteractiveToolsEdModeToolkit::OnViewportChanged(TSharedPtr<IAssetViewport> InOldViewport,TSharedPtr<IAssetViewport> InNewViewport)
```

[Разбор связанной реализации](symbols-0832.md#sym-831743)

<a id="sym-831765"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::SetStartPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 16 · function

```
void UAvaInteractiveToolsToolViewportAreaPlanner::SetStartPosition(const FVector2f & InStartPosition)
```

Выполняет присваивание StartPosition из InStartPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в StartPosition значение InStartPosition
```

<a id="sym-831766"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::SetEndPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 21 · function

```
void UAvaInteractiveToolsToolViewportAreaPlanner::SetEndPosition(const FVector2f & InEndPosition)
```

Выполняет присваивание EndPosition из InEndPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в EndPosition значение InEndPosition
```

<a id="sym-831767"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetCenterPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 26 · function

```
FVector2f UAvaInteractiveToolsToolViewportAreaPlanner::GetCenterPosition() const
```

AST · строки 26–29

```
28 Возвращает StartPosition * 0.5f + EndPosition * 0.5f
```

<a id="sym-831768"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetTopLeftCorner

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 31 · function

```
FVector2f UAvaInteractiveToolsToolViewportAreaPlanner::GetTopLeftCorner() const
```

AST · строки 31–37

```
33 Возвращает FVector2f( FMath::Min(StartPosition.X, EndPosition.X), FMath::Min(StartPosition.Y, EndPosition.Y) )
```

<a id="sym-831769"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetTopRightCorner

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 39 · function

```
FVector2f UAvaInteractiveToolsToolViewportAreaPlanner::GetTopRightCorner() const
```

AST · строки 39–45

```
41 Возвращает FVector2f( FMath::Max(StartPosition.X, EndPosition.X), FMath::Min(StartPosition.Y, EndPosition.Y) )
```

<a id="sym-831770"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetBottomLeftCorner

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 47 · function

```
FVector2f UAvaInteractiveToolsToolViewportAreaPlanner::GetBottomLeftCorner() const
```

AST · строки 47–53

```
49 Возвращает FVector2f( FMath::Min(StartPosition.X, EndPosition.X), FMath::Max(StartPosition.Y, EndPosition.Y) )
```

<a id="sym-831771"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetBottomRightCorner

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 55 · function

```
FVector2f UAvaInteractiveToolsToolViewportAreaPlanner::GetBottomRightCorner() const
```

AST · строки 55–61

```
57 Возвращает FVector2f( FMath::Max(StartPosition.X, EndPosition.X), FMath::Max(StartPosition.Y, EndPosition.Y) )
```

<a id="sym-831772"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 63 · function

```
FVector2f UAvaInteractiveToolsToolViewportAreaPlanner::GetSize() const
```

AST · строки 63–69

```
65 Возвращает FVector2f( FMath::Abs(EndPosition.X - StartPosition.X), FMath::Abs(EndPosition.Y - StartPosition.Y) )
```

<a id="sym-831773"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetStartPositionWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 71 · function

```
FVector UAvaInteractiveToolsToolViewportAreaPlanner::GetStartPositionWorld() const
```

Возвращает результат ViewportToWorldPosition с аргументами StartPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает ViewportToWorldPosition(StartPosition)
```

<a id="sym-831774"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetEndPositionWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 76 · function

```
FVector UAvaInteractiveToolsToolViewportAreaPlanner::GetEndPositionWorld() const
```

Возвращает результат ViewportToWorldPosition с аргументами EndPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает ViewportToWorldPosition(EndPosition)
```

<a id="sym-831775"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetTopLeftCornerWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 81 · function

```
FVector UAvaInteractiveToolsToolViewportAreaPlanner::GetTopLeftCornerWorld() const
```

AST · строки 81–84

```
83 Возвращает ViewportToWorldPosition(GetTopLeftCorner())
```

<a id="sym-831776"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetTopRightCornerWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 86 · function

```
FVector UAvaInteractiveToolsToolViewportAreaPlanner::GetTopRightCornerWorld() const
```

AST · строки 86–89

```
88 Возвращает ViewportToWorldPosition(GetTopRightCorner())
```

<a id="sym-831777"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetBottomLeftCornerWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 91 · function

```
FVector UAvaInteractiveToolsToolViewportAreaPlanner::GetBottomLeftCornerWorld() const
```

AST · строки 91–94

```
93 Возвращает ViewportToWorldPosition(GetBottomLeftCorner())
```

<a id="sym-831778"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetBottomRightCornerWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 96 · function

```
FVector UAvaInteractiveToolsToolViewportAreaPlanner::GetBottomRightCornerWorld() const
```

AST · строки 96–99

```
98 Возвращает ViewportToWorldPosition(GetBottomRightCorner())
```

<a id="sym-831779"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetWorldSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 101 · function

```
FVector2D UAvaInteractiveToolsToolViewportAreaPlanner::GetWorldSize() const
```

AST · строки 101–138

```
103 Если (!Tool)
105   Возвращает FVector2D::ZeroVector
108 Объявляет — const float CameraDistance = GetDefault<UAvaInteractiveToolsSettings>()->CameraDistance;
110 Объявляет — const FVector2f TopLeftCornerViewport = GetTopLeftCorner();
111 Объявляет — const FVector2f TopRightCornerViewport = GetTopRightCorner();
112 Объявляет — const FVector2f BottomLeftCornerViewport = GetBottomLeftCorner();
114 Объявляет — UWorld* TempWorld;
115 Объявляет — FVector TempVector;
116 Объявляет — FRotator TempRotator;
117 Объявляет — bool bValid = true;
119 Обновляет bValid операцией &= с Tool->ViewportPositionToWorldPositionAndOrientation(EAvaViewportStatus::Focused, TopLeftCornerViewport, CameraDistance, TempWorld, TempVector, TempRotator)
120 Объявляет — const FVector TopLeftCornerWorld = TempVector;
122 Обновляет bValid операцией &= с Tool->ViewportPositionToWorldPositionAndOrientation(EAvaViewportStatus::Focused, TopRightCornerViewport, CameraDistance, TempWorld, TempVector, TempRotator)
123 Объявляет — const FVector TopRightCornerWorld = TempVector;
125 Обновляет bValid операцией &= с Tool->ViewportPositionToWorldPositionAndOrientation(EAvaViewportStatus::Focused, BottomLeftCornerViewport, CameraDistance, TempWorld, TempVector, TempRotator)
126 Объявляет — const FVector BottomLeftCornerWorld = TempVector;
128 Если (!bValid)
130   Возвращает FVector2D::ZeroVector
133 Объявляет — FVector2D Size;
134 Записывает в Size.X значение (TopRightCornerWorld - TopLeftCornerWorld).Size()
135 Записывает в Size.Y значение (BottomLeftCornerWorld - TopLeftCornerWorld).Size()
137 Возвращает Size
```

<a id="sym-831780"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::Setup

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 140 · function

```
void UAvaInteractiveToolsToolViewportAreaPlanner::Setup(UAvaInteractiveToolsToolBase * InTool)
```

AST · строки 140–147

```
142 Вызывает Super::Setup(InTool)
144 Записывает в bStartedAreaPlanning значение false
145 Записывает в StartPosition значение FVector2f::ZeroVector
146 Записывает в EndPosition значение FVector2f::ZeroVector
```

<a id="sym-831781"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::OnTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 149 · function

```
void UAvaInteractiveToolsToolViewportAreaPlanner::OnTick(float InDeltaTime)
```

AST · строки 149–169

```
151 Вызывает Super::OnTick(InDeltaTime)
153 Объявляет — FVector2f MousePosition = GetConstrainedMousePosition();
155 Если (!bStartedAreaPlanning)
158   Вызывает SnapLocation(MousePosition)
160 Иначе
162   Вызывает UpdateEndPosition(MousePosition)
164   Если (Tool)
166     Вызывает Tool->OnViewportPlannerUpdate()
```

<a id="sym-831782"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::DrawHUD

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 171 · function

```
void UAvaInteractiveToolsToolViewportAreaPlanner::DrawHUD(FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI)
```

AST · строки 171–267

```
173 Вызывает Super::DrawHUD(InCanvas, InRenderAPI)
175 Если (!bStartedAreaPlanning)
177   Завершает вызов без значения
180 Объявляет — static const FLinearColor BoxColor = FStyleColors::AccentBlue.GetSpecifiedColor();
181 Объявляет — static const FLinearColor SquareColor = FStyleColors::AccentGreen.GetSpecifiedColor();
183 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAvaViewportClient(GetViewport(EAvaViewportStatus::Focused));
185 Если (!AvaViewportClient.IsValid())
187   Завершает вызов без значения
190 Объявляет — const FAvaVisibleArea VisibleArea = AvaViewportClient->GetZoomedVisibleArea();
192 Если (!VisibleArea.IsValid())
194   Завершает вызов без значения
197 Объявляет — const FVector2f Offset = AvaViewportClient->GetViewportOffset();
198 Объявляет — const FVector2f Size = GetSize();
199 Объявляет — const bool bIsSquare = FMath::IsNearlyEqual(Size.X, Size.Y, 0.1);
200 Объявляет — const float AppScale = FSlateApplication::Get().GetApplicationScale();
201 Объявляет — const float DPIScale = VisibleArea.DPIScale;
203 Объявляет — const FVector2f TopLeftCorner = (VisibleArea.GetVisiblePosition(GetTopLeftCorner()) * AppScale) + Offset;
204 Объявляет — const FVector2f TopRightCorner = (VisibleArea.GetVisiblePosition(GetTopRightCorner()) * AppScale) + Offset;
205 Объявляет — const FVector2f BottomLeftCorner = (VisibleArea.GetVisiblePosition(GetBottomLeftCorner()) * AppScale) + Offset;
206 Объявляет — const FVector2f BottomRightCorner = (VisibleArea.GetVisiblePosition(GetBottomRightCorner()) * AppScale) + Offset;
208 Объявляет — FCanvasLineItem TopLine(static_cast<FVector2D>(TopLeftCorner), static_cast<FVector2D>(TopRightCorner));
209 Вызывает TopLine.SetColor(bIsSquare ? SquareColor : BoxColor)
211 Объявляет — FCanvasLineItem LeftLine(static_cast<FVector2D>(TopLeftCorner), static_cast<FVector2D>(BottomLeftCorner));
212 Вызывает LeftLine.SetColor(bIsSquare ? SquareColor : BoxColor)
214 Объявляет — FCanvasLineItem BottomLine(static_cast<FVector2D>(BottomLeftCorner), static_cast<FVector2D>(BottomRightCorner));
215 Вызывает BottomLine.SetColor(bIsSquare ? SquareColor : BoxColor)
217 Объявляет — FCanvasLineItem RightLine(static_cast<FVector2D>(TopRightCorner), static_cast<FVector2D>(BottomRightCorner));
218 Вызывает RightLine.SetColor(bIsSquare ? SquareColor : BoxColor)
220 Вызывает InCanvas->DrawItem(TopLine)
221 Вызывает InCanvas->DrawItem(LeftLine)
222 Вызывает InCanvas->DrawItem(BottomLine)
223 Вызывает InCanvas->DrawItem(RightLine)
225 Если (GEngine)
227   Объявляет — static const FSlateFontInfo FontInfo(FCoreStyle::GetDefaultFont(), 8);
228   Объявляет — static const FLinearColor SizeBackgroundColor(0.f, 0.f, 0.f, 0.25f);
229   Объявляет — static const FLinearColor SizeBorderColor = FStyleColors::AccentBlue.GetSpecifiedColor();
230   Объявляет — static const FLinearColor SizeBorderColorSquare = FStyleColors::AccentGreen.GetSpecifiedColor();
231   Объявляет — static const FLinearColor SizeTextColor = FStyleColors::AccentBlue.GetSpecifiedColor();
232   Объявляет — static const FLinearColor SizeTextColorSquare = FStyleColors::AccentGreen.GetSpecifiedColor();
234   Объявляет — const FIntRect CanvasSize = InRenderAPI->GetSceneView()->UnscaledViewRect;
236   Объявляет — const FText SizeText = FText::Format( INVTEXT("{0} x {1}"), FText::AsNumber(FMath::FloorToInt(Size.X)), FText::AsNumber(FMath::FloorToInt(Size.Y)) );
242   Объявляет — FVector2f SizePosition = VisibleArea.GetVisiblePosition(GetBottomLeftCorner()) + FVector2f(2.f, 4.f);
243   Записывает в SizePosition.X значение FMath::Clamp(SizePosition.X, 5.f, (CanvasSize.Width() / DPIScale) - 75.f)
244   Записывает в SizePosition.Y значение FMath::Clamp(SizePosition.Y, 5.f, (CanvasSize.Height() / DPIScale) - 21.f)
245   Обновляет SizePosition операцией *= с AppScale
246   Обновляет SizePosition операцией += с Offset
248   Объявляет — FCanvasTextItem SizeTextItem(static_cast<FVector2D>(SizePosition + FVector2f(2.f, 2.f)), SizeText, FontInfo, bIsSquare ? SizeTextColorSquare : SizeTextColor);
249   Записывает в SizeTextItem.Font значение GEngine->GetMediumFont()
251   Вызывает InCanvas->DrawItem(SizeTextItem)
253   Объявляет — const FVector2D TextSize = (SizeTextItem.DrawnSize / DPIScale * AppScale) + FVector2D(4.f, 4.f);
255   Объявляет — FCanvasTileItem SizeBackgroundItem(static_cast<FVector2D>(SizePosition), TextSize, SizeBackgroundColor);
256   Записывает в SizeBackgroundItem.BlendMode значение ESimpleElementBlendMode::SE_BLEND_Translucent
258   Вызывает InCanvas->DrawItem(SizeBackgroundItem)
259   Вызывает InCanvas->DrawItem(SizeTextItem)
261   Объявляет — FCanvasBoxItem SizeBorderItem(static_cast<FVector2D>(SizePosition), TextSize);
262   Записывает в SizeBorderItem.LineThickness значение 1.f
263   Вызывает SizeBorderItem.SetColor(bIsSquare ? SizeBorderColorSquare : SizeBorderColor)
265   Вызывает InCanvas->DrawItem(SizeBorderItem)
```

<a id="sym-831783"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::OnClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 269 · function

```
void UAvaInteractiveToolsToolViewportAreaPlanner::OnClicked(const FInputDeviceRay & InClickPos)
```

AST · строки 269–294

```
271 Вызывает Super::OnClicked(InClickPos)
273 Объявляет — const FVector2f MousePosition = GetConstrainedMousePosition( static_cast<FVector2f>(InClickPos.ScreenPosition) );
277 Если (!bStartedAreaPlanning)
279   Записывает в StartPosition значение MousePosition
280   Вызывает SnapLocation(StartPosition)
282   Записывает в EndPosition значение StartPosition + FVector2f(MinDim, MinDim)
283   Записывает в bStartedAreaPlanning значение true
285 Иначе
287   Вызывает UpdateEndPosition(MousePosition)
289   Если (Tool)
291     Вызывает Tool->OnViewportPlannerComplete()
```

<a id="sym-831784"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::UpdateEndPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 296 · function

```
void UAvaInteractiveToolsToolViewportAreaPlanner::UpdateEndPosition(const FVector2f & InNewPosition)
```

AST · строки 296–353

```
298 Объявляет — const bool bFromCenter = FSlateApplication::Get().GetModifierKeys().IsAltDown();
299 Объявляет — const bool bForceSquare = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
301 Объявляет — const FVector2f CenterPosition = StartPosition * 0.5f + EndPosition * 0.5f;
303 Если (bFromCenter)
305   Записывает в StartPosition значение CenterPosition
308 Объявляет — FVector2f NewPosition;
309 Записывает в NewPosition.X значение FMath::RoundToFloat(InNewPosition.X)
310 Записывает в NewPosition.Y значение FMath::RoundToFloat(InNewPosition.Y)
312 Вызывает SnapLocation(NewPosition)
314 Цикл — for (int32 Component = 0; Component < 2; ++Component)
316   Если (FMath::Abs(StartPosition[Component] - NewPosition[Component]) < MinDim)
318     Если (StartPosition[Component] < NewPosition[Component])
320       Записывает в EndPosition[Component] значение StartPosition[Component] + MinDim
322     Иначе
324       Записывает в EndPosition[Component] значение StartPosition[Component] - MinDim
327   Иначе
329     Записывает в EndPosition[Component] значение NewPosition[Component]
334 Если (bForceSquare)
336   Объявляет — const FVector2f Size = GetSize();
337   Объявляет — const int32 ComponentToChange = Size.X > Size.Y ? 1 : 0;
339   Если (EndPosition[ComponentToChange] < StartPosition[ComponentToChange])
341     Записывает в EndPosition[ComponentToChange] значение StartPosition[ComponentToChange] - Size[1 - ComponentToChange]
343   Иначе
345     Записывает в EndPosition[ComponentToChange] значение StartPosition[ComponentToChange] + Size[1 - ComponentToChange]
349 Если (bFromCenter)
351   Обновляет StartPosition операцией -= с EndPosition - CenterPosition
```

<a id="sym-831785"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::ViewportToWorldPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportAreaPlanner.cpp, строка 355 · function

```
FVector UAvaInteractiveToolsToolViewportAreaPlanner::ViewportToWorldPosition(const FVector2f & InViewportPosition) const
```

AST · строки 355–371

```
357 Если (!Tool)
359   Возвращает FVector::ZeroVector
362 Объявляет — const float CameraDistance = GetDefault<UAvaInteractiveToolsSettings>()->CameraDistance;
364 Объявляет — UWorld* TempWorld;
365 Объявляет — FVector TempVector = FVector::ZeroVector;
366 Объявляет — FRotator TempRotator;
368 Вызывает Tool->ViewportPositionToWorldPositionAndOrientation(EAvaViewportStatus::Focused, InViewportPosition, CameraDistance, TempWorld, TempVector, TempRotator)
370 Возвращает TempVector
```

<a id="sym-831786"></a>

## UAvaInteractiveToolsToolViewportPlanner::UAvaInteractiveToolsToolViewportPlanner

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportPlanner.cpp, строка 13 · function

```
UAvaInteractiveToolsToolViewportPlanner::UAvaInteractiveToolsToolViewportPlanner()
```

AST · строки 13–17

```
15 Записывает в Tool значение nullptr
16 Записывает в bAttemptedToCreateSnapOperation значение false
```

<a id="sym-831787"></a>

## UAvaInteractiveToolsToolViewportPlanner::Setup

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportPlanner.cpp, строка 19 · function

```
void UAvaInteractiveToolsToolViewportPlanner::Setup(UAvaInteractiveToolsToolBase * InTool)
```

AST · строки 19–23

```
21 Записывает в Tool значение InTool
22 Записывает в bAttemptedToCreateSnapOperation значение false
```

<a id="sym-831788"></a>

## UAvaInteractiveToolsToolViewportPlanner::Shutdown

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportPlanner.cpp, строка 25 · function

```
void UAvaInteractiveToolsToolViewportPlanner::Shutdown(EToolShutdownType ShutdownType)
```

Передаёт управление SnapOperation.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает SnapOperation.Reset()
```

<a id="sym-831789"></a>

## UAvaInteractiveToolsToolViewportPlanner::GetViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportPlanner.cpp, строка 30 · function

```
FViewport * UAvaInteractiveToolsToolViewportPlanner::GetViewport(EAvaViewportStatus InViewportStatus) const
```

AST · строки 30–38

```
32 Если (Tool)
34   Возвращает Tool->GetViewport(InViewportStatus)
37 Возвращает nullptr
```

<a id="sym-831790"></a>

## UAvaInteractiveToolsToolViewportPlanner::GetConstrainedMousePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportPlanner.cpp, строка 40 · function

```
FVector2f UAvaInteractiveToolsToolViewportPlanner::GetConstrainedMousePosition() const
```

Возвращает результат GetConstrainedMousePosition с аргументами FVector2f::ZeroVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает GetConstrainedMousePosition(FVector2f::ZeroVector)
```

<a id="sym-831791"></a>

## UAvaInteractiveToolsToolViewportPlanner::GetConstrainedMousePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportPlanner.cpp, строка 45 · function

```
FVector2f UAvaInteractiveToolsToolViewportPlanner::GetConstrainedMousePosition(const FVector2f & InClickPos) const
```

AST · строки 45–60

```
47 Если (!Tool)
49   Возвращает InClickPos
52 Объявляет — FViewport* Viewport = GetViewport(EAvaViewportStatus::Focused);
54 Если (!Viewport)
56   Возвращает InClickPos
59 Возвращает GetConstrainedMousePosition(Viewport)
```

<a id="sym-831792"></a>

## UAvaInteractiveToolsToolViewportPlanner::GetConstrainedMousePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportPlanner.cpp, строка 62 · function

```
FVector2f UAvaInteractiveToolsToolViewportPlanner::GetConstrainedMousePosition(FViewport * InViewport) const
```

AST · строки 62–70

```
64 Если (TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAvaViewportClient(InViewport))
66   Возвращает AvaViewportClient->GetConstrainedZoomedViewportMousePosition()
69 Возвращает FVector2f::ZeroVector
```

<a id="sym-831793"></a>

## UAvaInteractiveToolsToolViewportPlanner::StartSnapOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportPlanner.cpp, строка 72 · function

```
void UAvaInteractiveToolsToolViewportPlanner::StartSnapOperation()
```

AST · строки 72–98

```
74 Если (!bAttemptedToCreateSnapOperation && Tool)
76   Записывает в bAttemptedToCreateSnapOperation значение true
78   Если (UInteractiveToolManager* Manager = Tool->GetToolManager())
80     Если (IToolsContextQueriesAPI* ContextAPI = Manager->GetContextQueriesAPI())
82       Если (FViewport* Viewport = ContextAPI->GetFocusedViewport())
84         Если (TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAvaViewportClient(Viewport))
86           Записывает в SnapOperation значение AvaViewportClient->StartSnapOperation()
88           Если (SnapOperation.IsValid())
90             Вызывает SnapOperation->GenerateActorSnapPoints({}, {})
91             Вызывает SnapOperation->FinaliseSnapPoints()
```

<a id="sym-831794"></a>

## UAvaInteractiveToolsToolViewportPlanner::SnapLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportPlanner.cpp, строка 100 · function

```
void UAvaInteractiveToolsToolViewportPlanner::SnapLocation(FVector2f & InOutLocation)
```

AST · строки 100–111

```
102 Если (!bAttemptedToCreateSnapOperation && Tool && !SnapOperation.IsValid())
104   Вызывает StartSnapOperation()
107 Если (SnapOperation.IsValid())
109   Вызывает SnapOperation->SnapScreenLocation(InOutLocation)
```

<a id="sym-831795"></a>

## UAvaInteractiveToolsToolViewportPointListPlanner::OverrideCurrentViewportPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportPointListPlanner.cpp, строка 15 · function

```
void UAvaInteractiveToolsToolViewportPointListPlanner::OverrideCurrentViewportPosition(const FVector2f InPosition)
```

Выполняет присваивание CurrentViewportPosition из InPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в CurrentViewportPosition значение InPosition
```

<a id="sym-831796"></a>

## UAvaInteractiveToolsToolViewportPointListPlanner::AddViewportPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportPointListPlanner.cpp, строка 20 · function

```
void UAvaInteractiveToolsToolViewportPointListPlanner::AddViewportPosition(const FVector2f & InViewportPosition)
```

AST · строки 20–24

```
22 Вызывает ViewportPositions.Add(InViewportPosition)
23 Записывает в LineStatus значение EAvaInteractiveToolsToolViewportPointListPlannerLineStatus::Neutral
```

<a id="sym-831797"></a>

## UAvaInteractiveToolsToolViewportPointListPlanner::SetLineStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportPointListPlanner.cpp, строка 26 · function

```
void UAvaInteractiveToolsToolViewportPointListPlanner::SetLineStatus(EAvaInteractiveToolsToolViewportPointListPlannerLineStatus InLineStatus)
```

Выполняет присваивание LineStatus из InLineStatus. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–29

```
28 Записывает в LineStatus значение InLineStatus
```

<a id="sym-831798"></a>

## UAvaInteractiveToolsToolViewportPointListPlanner::Setup

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportPointListPlanner.cpp, строка 31 · function

```
void UAvaInteractiveToolsToolViewportPointListPlanner::Setup(UAvaInteractiveToolsToolBase * InTool)
```

AST · строки 31–36

```
33 Вызывает Super::Setup(InTool)
35 Записывает в CurrentViewportPosition значение FVector2f::ZeroVector
```

<a id="sym-831799"></a>

## UAvaInteractiveToolsToolViewportPointListPlanner::OnTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportPointListPlanner.cpp, строка 38 · function

```
void UAvaInteractiveToolsToolViewportPointListPlanner::OnTick(float InDeltaTime)
```

AST · строки 38–49

```
40 Вызывает Super::OnTick(InDeltaTime)
42 Если (Tool)
44   Записывает в CurrentViewportPosition значение GetConstrainedMousePosition()
45   Вызывает SnapLocation(CurrentViewportPosition)
47   Вызывает Tool->OnViewportPlannerUpdate()
```

<a id="sym-831800"></a>

## UAvaInteractiveToolsToolViewportPointListPlanner::DrawHUD

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportPointListPlanner.cpp, строка 51 · function

```
void UAvaInteractiveToolsToolViewportPointListPlanner::DrawHUD(FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI)
```

AST · строки 51–111

```
53 Вызывает Super::DrawHUD(InCanvas, InRenderAPI)
55 Если (ViewportPositions.IsEmpty())
57   Завершает вызов без значения
60 Объявляет — static const FLinearColor NeutralColor(0.5, 0.5, 1.0);
61 Объявляет — static const FLinearColor AllowedColor(0.5, 1.0, 0.5);
62 Объявляет — static const FLinearColor DisallowedColor(1.0, 0.5, 0.5);
64 Объявляет — TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAvaViewportClient(GetViewport(EAvaViewportStatus::Focused));
66 Если (!AvaViewportClient.IsValid())
68   Завершает вызов без значения
71 Объявляет — const FAvaVisibleArea VisibleArea = AvaViewportClient->GetZoomedVisibleArea();
72 Объявляет — const FVector2f Offset = AvaViewportClient->GetViewportOffset();
73 Объявляет — const float AppScale = FSlateApplication::Get().GetApplicationScale();
75 Объявляет — FVector2f FirstPoint;
76 Объявляет — FVector2f SecondPoint;
78 Цикл — for (int32 PointIdx = 1; PointIdx < ViewportPositions.Num(); ++PointIdx)
80   Записывает в FirstPoint значение (VisibleArea.GetVisiblePosition(ViewportPositions[PointIdx]) * AppScale) + Offset
81   Записывает в SecondPoint значение (VisibleArea.GetVisiblePosition(ViewportPositions[PointIdx - 1]) * AppScale) + Offset
83   Объявляет — FCanvasLineItem LineItem(static_cast<FVector2D>(FirstPoint), static_cast<FVector2D>(SecondPoint));
84   Вызывает LineItem.SetColor(NeutralColor)
86   Вызывает InCanvas->DrawItem(LineItem)
89 Записывает в FirstPoint значение (VisibleArea.GetVisiblePosition(ViewportPositions.Last()) * AppScale) + Offset
90 Записывает в SecondPoint значение (VisibleArea.GetVisiblePosition(CurrentViewportPosition) * AppScale) + Offset
92 Объявляет — FCanvasLineItem LatestLineItem(static_cast<FVector2D>(FirstPoint), static_cast<FVector2D>(SecondPoint));
94 Выбор ветви — switch (LineStatus)
96   Ветка default
97   Ветка EAvaInteractiveToolsToolViewportPointListPlannerLineStatus::Neutral
98     Вызывает LatestLineItem.SetColor(NeutralColor)
99     Выходит из ближайшего цикла или switch — break;
101   Ветка EAvaInteractiveToolsToolViewportPointListPlannerLineStatus::Allowed
102     Вызывает LatestLineItem.SetColor(AllowedColor)
103     Выходит из ближайшего цикла или switch — break;
105   Ветка EAvaInteractiveToolsToolViewportPointListPlannerLineStatus::Disallowed
106     Вызывает LatestLineItem.SetColor(DisallowedColor)
107     Выходит из ближайшего цикла или switch — break;
110 Вызывает InCanvas->DrawItem(LatestLineItem)
```

<a id="sym-831801"></a>

## UAvaInteractiveToolsToolViewportPointListPlanner::OnClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportPointListPlanner.cpp, строка 113 · function

```
void UAvaInteractiveToolsToolViewportPointListPlanner::OnClicked(const FInputDeviceRay & InClickPos)
```

AST · строки 113–124

```
115 Если (Tool)
117   Объявляет — FVector2f ScreenPosition = GetConstrainedMousePosition();
118   Вызывает SnapLocation(ScreenPosition)
120   Вызывает ViewportPositions.Add(ScreenPosition)
122   Вызывает Tool->OnViewportPlannerUpdate()
```

<a id="sym-831802"></a>

## UAvaInteractiveToolsToolViewportPointPlanner::SetViewportPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportPointPlanner.cpp, строка 7 · function

```
void UAvaInteractiveToolsToolViewportPointPlanner::SetViewportPosition(const FVector2f & InViewportPosition)
```

Выполняет присваивание ViewportPosition из InViewportPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 7–10

```
9 Записывает в ViewportPosition значение InViewportPosition
```

<a id="sym-831803"></a>

## UAvaInteractiveToolsToolViewportPointPlanner::Setup

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportPointPlanner.cpp, строка 12 · function

```
void UAvaInteractiveToolsToolViewportPointPlanner::Setup(UAvaInteractiveToolsToolBase * InTool)
```

AST · строки 12–17

```
14 Вызывает Super::Setup(InTool)
16 Записывает в ViewportPosition значение FVector2f::ZeroVector
```

<a id="sym-831804"></a>

## UAvaInteractiveToolsToolViewportPointPlanner::OnTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportPointPlanner.cpp, строка 19 · function

```
void UAvaInteractiveToolsToolViewportPointPlanner::OnTick(float InDeltaTime)
```

AST · строки 19–30

```
21 Вызывает Super::OnTick(InDeltaTime)
23 Если (Tool)
25   Записывает в ViewportPosition значение GetConstrainedMousePosition()
26   Вызывает SnapLocation(ViewportPosition)
28   Вызывает Tool->OnViewportPlannerUpdate()
```

<a id="sym-831805"></a>

## UAvaInteractiveToolsToolViewportPointPlanner::OnClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Planners/AvaInteractiveToolsToolViewportPointPlanner.cpp, строка 32 · function

```
void UAvaInteractiveToolsToolViewportPointPlanner::OnClicked(const FInputDeviceRay & InClickPos)
```

AST · строки 32–41

```
34 Если (Tool)
36   Записывает в ViewportPosition значение GetConstrainedMousePosition()
37   Вызывает SnapLocation(ViewportPosition)
39   Вызывает Tool->OnViewportPlannerComplete()
```

<a id="sym-831806"></a>

## UAvaInteractiveToolsActorAreaToolBase::UAvaInteractiveToolsActorAreaToolBase

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorAreaToolBase.cpp, строка 9 · function

```
UAvaInteractiveToolsActorAreaToolBase::UAvaInteractiveToolsActorAreaToolBase()
```

AST · строки 9–12

```
11 Записывает в ViewportPlannerClass значение UAvaInteractiveToolsToolViewportAreaPlanner::StaticClass()
```

<a id="sym-831807"></a>

## UAvaInteractiveToolsActorAreaToolBase::SpawnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorAreaToolBase.cpp, строка 14 · function

```
AActor * UAvaInteractiveToolsActorAreaToolBase::SpawnActor(TSubclassOf<AActor> InActorClass,EAvaViewportStatus InViewportStatus,const FVector2f & InViewportPosition,bool bInPreview,FString * InActorLabelOverride)
```

AST · строки 14–28

```
17 Объявляет — AActor* NewActor = Super::SpawnActor(InActorClass, InViewportStatus, InViewportPosition, bInPreview, InActorLabelOverride);
20 Если (!bPerformingDefaultAction)
22   Объявляет — FBox ActorSizeBox = NewActor->CalculateComponentsBoundingBoxInLocalSpace(false, false);
23   Записывает в const_cast<UAvaInteractiveToolsActorAreaToolBase*>(this)->OriginalActorSize значение ActorSizeBox.GetSize()
24   Вызывает SetActorScale(NewActor)
27 Возвращает NewActor
```

<a id="sym-831808"></a>

## UAvaInteractiveToolsActorAreaToolBase::OnViewportPlannerUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorAreaToolBase.cpp, строка 30 · function

```
void UAvaInteractiveToolsActorAreaToolBase::OnViewportPlannerUpdate()
```

AST · строки 30–61

```
32 Вызывает Super::OnViewportPlannerUpdate()
34 Если (UAvaInteractiveToolsToolViewportAreaPlanner* AreaPlanner = Cast<UAvaInteractiveToolsToolViewportAreaPlanner>(ViewportPlanner))
36   Если (AreaPlanner->HasStarted())
38     Если (!PreviewActor)
40       Записывает в PreviewActor значение SpawnActor(ActorClass, true)
43     Если (PreviewActor)
45       Объявляет — const FVector2f ViewportPosition = AreaPlanner->GetCenterPosition();
47       Объявляет — UWorld* World;
48       Объявляет — FVector NewLocation;
49       Объявляет — FRotator NewRotation;
51       Если (ViewportPositionToWorldPositionAndOrientation(EAvaViewportStatus::Focused, ViewportPosition, World, NewLocation, NewRotation))
53         Вызывает PreviewActor->SetActorLocation(NewLocation)
54         Вызывает PreviewActor->SetActorRotation(NewRotation)
57       Вызывает SetActorScale(PreviewActor)
```

<a id="sym-831809"></a>

## UAvaInteractiveToolsActorAreaToolBase::OnViewportPlannerComplete

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorAreaToolBase.cpp, строка 63 · function

```
void UAvaInteractiveToolsActorAreaToolBase::OnViewportPlannerComplete()
```

AST · строки 63–71

```
65 Если (UAvaInteractiveToolsToolViewportAreaPlanner* AreaPlanner = Cast<UAvaInteractiveToolsToolViewportAreaPlanner>(ViewportPlanner))
67   Записывает в SpawnedActor значение SpawnActor(ActorClass, EAvaViewportStatus::Focused, AreaPlanner->GetCenterPosition(), /* Preview */ false)
70 Вызывает Super::OnViewportPlannerComplete()
```

<a id="sym-831810"></a>

## UAvaInteractiveToolsActorAreaToolBase::SetActorScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorAreaToolBase.cpp, строка 73 · function

```
void UAvaInteractiveToolsActorAreaToolBase::SetActorScale(AActor * InActor) const
```

AST · строки 73–94

```
75 Если (!InActor)
77   Завершает вызов без значения
80 Если (UAvaInteractiveToolsToolViewportAreaPlanner* AreaPlanner = Cast<UAvaInteractiveToolsToolViewportAreaPlanner>(ViewportPlanner))
82   Если (AreaPlanner->HasStarted())
84     Объявляет — FVector2D WorldSize = AreaPlanner->GetWorldSize();
86     Объявляет — FVector Scale = FVector::OneVector;
87     Записывает в Scale.X значение 1.0f
88     Записывает в Scale.Y значение WorldSize.X / OriginalActorSize.Y
89     Записывает в Scale.Z значение WorldSize.Y / OriginalActorSize.Z
91     Вызывает InActor->SetActorScale3D(Scale)
```

<a id="sym-831811"></a>

## UAvaInteractiveToolsActorPointToolBase::UAvaInteractiveToolsActorPointToolBase

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorPointToolBase.cpp, строка 9 · function

```
UAvaInteractiveToolsActorPointToolBase::UAvaInteractiveToolsActorPointToolBase()
```

AST · строки 9–12

```
11 Записывает в ViewportPlannerClass значение UAvaInteractiveToolsToolViewportPointPlanner::StaticClass()
```

<a id="sym-831812"></a>

## UAvaInteractiveToolsActorPointToolBase::OnViewportPlannerUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorPointToolBase.cpp, строка 14 · function

```
void UAvaInteractiveToolsActorPointToolBase::OnViewportPlannerUpdate()
```

AST · строки 14–48

```
16 Вызывает Super::OnViewportPlannerUpdate()
18 Если (UAvaInteractiveToolsToolViewportPointPlanner* PointPlanner = Cast<UAvaInteractiveToolsToolViewportPointPlanner>(ViewportPlanner))
20   Если (!PreviewActor)
22     Записывает в PreviewActor значение SpawnActor(ActorClass, /* Preview */ true)
25   Объявляет — const bool bUseIdentityLocation = UseIdentityLocation();
26   Объявляет — const bool bUseIdentityRotation = UseIdentityRotation();
28   Если (PreviewActor && (!bUseIdentityLocation || !bUseIdentityRotation))
30     Объявляет — UWorld* World;
31     Объявляет — FVector NewLocation;
32     Объявляет — FRotator NewRotation;
34     Если (ViewportPositionToWorldPositionAndOrientation(EAvaViewportStatus::Focused, PointPlanner->GetViewportPosition(), World, NewLocation, NewRotation))
36       Если (!bUseIdentityLocation)
38         Вызывает PreviewActor->SetActorLocation(NewLocation)
41       Если (!bUseIdentityRotation)
43         Вызывает PreviewActor->SetActorRotation(NewRotation)
```

<a id="sym-831813"></a>

## UAvaInteractiveToolsActorPointToolBase::OnViewportPlannerComplete

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorPointToolBase.cpp, строка 50 · function

```
void UAvaInteractiveToolsActorPointToolBase::OnViewportPlannerComplete()
```

AST · строки 50–58

```
52 Если (UAvaInteractiveToolsToolViewportPointPlanner* PointPlanner = Cast<UAvaInteractiveToolsToolViewportPointPlanner>(ViewportPlanner))
54   Записывает в SpawnedActor значение SpawnActor(ActorClass, EAvaViewportStatus::Focused, PointPlanner->GetViewportPosition(), /* Preview */ false)
57 Вызывает Super::OnViewportPlannerComplete()
```

<a id="sym-831814"></a>

## UAvaInteractiveToolsActorTool::UAvaInteractiveToolsActorTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorTool.cpp, строка 7 · function

```
UAvaInteractiveToolsActorTool::UAvaInteractiveToolsActorTool()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-831815"></a>

## UAvaInteractiveToolsActorTool::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorTool.cpp, строка 11 · function

```
void UAvaInteractiveToolsActorTool::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 11–25

```
13 Вызывает Super::OnRegisterTool(InAITModule)
15 Объявляет — FAvaInteractiveToolsToolParameters ToolParameters = UAvaInteractiveToolsActorToolBuilder::CreateToolParameters( Category, Command, Identifier, Priority, ActorClass, GetClass() );
24 Вызывает InAITModule->RegisterTool(Category, MoveTemp(ToolParameters))
```

<a id="sym-831816"></a>

## UAvaInteractiveToolsActorToolBase::OnBegin

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorToolBase.cpp, строка 8 · function

```
bool UAvaInteractiveToolsActorToolBase::OnBegin()
```

AST · строки 8–16

```
10 Если (ActorClass == nullptr)
12   Возвращает false
15 Возвращает Super::OnBegin()
```

<a id="sym-831817"></a>

## UAvaInteractiveToolsActorToolBase::DefaultAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorToolBase.cpp, строка 18 · function

```
void UAvaInteractiveToolsActorToolBase::DefaultAction()
```

AST · строки 18–28

```
20 Если (OnBegin())
22   Записывает в SpawnedActor значение SpawnActor(ActorClass, /** Preview */false)
24   Вызывает OnComplete()
27 Вызывает Super::DefaultAction()
```

<a id="sym-831818"></a>

## UAvaInteractiveToolsActorToolBase::UseIdentityRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorToolBase.cpp, строка 30 · function

```
bool UAvaInteractiveToolsActorToolBase::UseIdentityRotation() const
```

Возвращает результат ConditionalIdentityRotation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает ConditionalIdentityRotation()
```

<a id="sym-831819"></a>

## UAvaInteractiveToolsActorToolBase::CreateDefaultToolParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorToolBase.cpp, строка 35 · function

```
FAvaInteractiveToolsToolParameters UAvaInteractiveToolsActorToolBase::CreateDefaultToolParameters() const
```

AST · строки 35–46

```
37 Объявляет — FAvaInteractiveToolsToolParameters Parameters;
38 Записывает в Parameters.ToolIdentifier значение GetClass()->GetName()
39 Записывает в Parameters.CreateBuilder значение FAvalancheInteractiveToolsCreateBuilder::CreateLambda( [this](UEdMode* InEdMode) { return UAvaInteractiveToolsToolBuilder::CreateToolBuilder(InEdMode, GetClass()); })
44 Вызывает Parameters.ActorFactory.Set<TSubclassOf<AActor>>(ActorClass)
45 Возвращает Parameters
```

<a id="sym-831820"></a>

## UAvaInteractiveToolsActorToolBase::CreateDefaultToolParameters::__anonfa87101a0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorToolBase.cpp, строка 41 · function

```
UAvaInteractiveToolsActorToolBase::CreateDefaultToolParameters::__anonfa87101a0102(UEdMode* InEdMode)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [this]
42 Возвращает UAvaInteractiveToolsToolBuilder::CreateToolBuilder(InEdMode, GetClass())
```

<a id="sym-831821"></a>

## UAvaInteractiveToolsActorToolNull::UAvaInteractiveToolsActorToolNull

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorToolNull.cpp, строка 9 · function

```
UAvaInteractiveToolsActorToolNull::UAvaInteractiveToolsActorToolNull()
```

AST · строки 9–12

```
11 Записывает в ActorClass значение AAvaNullActor::StaticClass()
```

<a id="sym-831822"></a>

## UAvaInteractiveToolsActorToolNull::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorToolNull.cpp, строка 14 · function

```
void UAvaInteractiveToolsActorToolNull::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 14–23

```
16 Вызывает Super::OnRegisterTool(InAITModule)
18 Объявляет — FAvaInteractiveToolsToolParameters ToolParameters = CreateDefaultToolParameters();
19 Записывает в ToolParameters.UICommand значение FAvaInteractiveToolsCommands::Get().Tool_Actor_Null
20 Записывает в ToolParameters.Priority значение 2000
22 Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryNameActor, MoveTemp(ToolParameters))
```

<a id="sym-831823"></a>

## UAvaInteractiveToolsActorToolNull::UAvaInteractiveToolsActorToolNull

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorToolNull.h, строка 14 · prototype

```
UAvaInteractiveToolsActorToolNull::UAvaInteractiveToolsActorToolNull()
```

[Разбор связанной реализации](symbols-0832.md#sym-831821)

<a id="sym-831824"></a>

## UAvaInteractiveToolsActorToolNull::UseIdentityRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorToolNull.h, строка 17 · function

```
bool UAvaInteractiveToolsActorToolNull::UseIdentityRotation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 17–17

```
17 Возвращает true
```

<a id="sym-831825"></a>

## UAvaInteractiveToolsActorToolNull::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorToolNull.h, строка 18 · prototype

```
void UAvaInteractiveToolsActorToolNull::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

[Разбор связанной реализации](symbols-0832.md#sym-831822)

<a id="sym-831826"></a>

## UAvaInteractiveToolsActorToolSpline::UAvaInteractiveToolsActorToolSpline

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorToolSpline.cpp, строка 9 · function

```
UAvaInteractiveToolsActorToolSpline::UAvaInteractiveToolsActorToolSpline()
```

AST · строки 9–12

```
11 Записывает в ActorClass значение AAvaSplineActor::StaticClass()
```

<a id="sym-831827"></a>

## UAvaInteractiveToolsActorToolSpline::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorToolSpline.cpp, строка 14 · function

```
void UAvaInteractiveToolsActorToolSpline::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 14–23

```
16 Вызывает Super::OnRegisterTool(InAITModule)
18 Объявляет — FAvaInteractiveToolsToolParameters ToolParameters = CreateDefaultToolParameters();
19 Записывает в ToolParameters.UICommand значение FAvaInteractiveToolsCommands::Get().Tool_Actor_Spline
20 Записывает в ToolParameters.Priority значение 5000
22 Вызывает InAITModule->RegisterTool(IAvalancheInteractiveToolsModule::CategoryNameActor, MoveTemp(ToolParameters))
```

<a id="sym-831828"></a>

## UAvaInteractiveToolsActorToolSpline::UAvaInteractiveToolsActorToolSpline

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorToolSpline.h, строка 14 · prototype

```
UAvaInteractiveToolsActorToolSpline::UAvaInteractiveToolsActorToolSpline()
```

[Разбор связанной реализации](symbols-0832.md#sym-831826)

<a id="sym-831829"></a>

## UAvaInteractiveToolsActorToolSpline::UseIdentityRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorToolSpline.h, строка 17 · function

```
bool UAvaInteractiveToolsActorToolSpline::UseIdentityRotation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-831830"></a>

## UAvaInteractiveToolsActorToolSpline::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsActorToolSpline.h, строка 18 · prototype

```
void UAvaInteractiveToolsActorToolSpline::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

[Разбор связанной реализации](symbols-0832.md#sym-831827)

<a id="sym-831831"></a>

## UAvaInteractiveToolsStaticMeshActorTool::UAvaInteractiveToolsStaticMeshActorTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsStaticMeshActorTool.cpp, строка 9 · function

```
UAvaInteractiveToolsStaticMeshActorTool::UAvaInteractiveToolsStaticMeshActorTool()
```

AST · строки 9–12

```
11 Записывает в ActorClass значение AStaticMeshActor::StaticClass()
```

<a id="sym-831832"></a>

## UAvaInteractiveToolsStaticMeshActorTool::OnRegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsStaticMeshActorTool.cpp, строка 14 · function

```
void UAvaInteractiveToolsStaticMeshActorTool::OnRegisterTool(IAvalancheInteractiveToolsModule * InAITModule)
```

AST · строки 14–26

```
16 Объявляет — FAvaInteractiveToolsToolParameters ToolParameters = UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateToolParameters( Category, Command, Identifier, Priority, StaticMesh, GetClass() );
25 Вызывает InAITModule->RegisterTool(Category, MoveTemp(ToolParameters))
```

<a id="sym-831833"></a>

## UAvaInteractiveToolsStaticMeshActorTool::SpawnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsStaticMeshActorTool.cpp, строка 28 · function

```
AActor * UAvaInteractiveToolsStaticMeshActorTool::SpawnActor(TSubclassOf<AActor> InActorClass,EAvaViewportStatus InViewportStatus,const FVector2f & InViewportPosition,bool bInPreview,FString * InActorLabelOverride)
```

AST · строки 28–40

```
31 Объявляет — AActor* Actor = Super::SpawnActor(InActorClass, InViewportStatus, InViewportPosition, bInPreview, InActorLabelOverride);
33 Если (AStaticMeshActor* StaticMeshActor = Cast<AStaticMeshActor>(Actor))
35   Вызывает StaticMeshActor->GetStaticMeshComponent()->SetStaticMesh(StaticMesh)
36   Вызывает StaticMeshActor->SetMobility(EComponentMobility::Type::Movable)
39 Возвращает Actor
```

<a id="sym-831834"></a>

## UAvaInteractiveToolsRightClickBehavior::UAvaInteractiveToolsRightClickBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 33 · function

```
UAvaInteractiveToolsRightClickBehavior::UAvaInteractiveToolsRightClickBehavior()
```

AST · строки 33–37

```
35 Записывает в HitTestOnRelease значение false
36 Вызывает SetUseRightMouseButton()
```

<a id="sym-831835"></a>

## UAvaInteractiveToolsRightClickBehavior::Clicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 39 · function

```
void UAvaInteractiveToolsRightClickBehavior::Clicked(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

Передаёт управление Target->OnUpdateModifierState с аргументами UAvaInteractiveToolsToolBase::BID_Cancel, true. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает Target->OnUpdateModifierState(UAvaInteractiveToolsToolBase::BID_Cancel, true)
```

<a id="sym-831836"></a>

## UAvaInteractiveToolsToolBase::GetDetailsObjectFromActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 44 · function

```
UObject * UAvaInteractiveToolsToolBase::GetDetailsObjectFromActor(AActor * InActor)
```

AST · строки 44–79

```
46 Если (!InActor)
48   Возвращает nullptr
51 Если (InActor->Implements<UAvaInteractiveToolsModeDetailsObject>())
53   Возвращает InActor
55 Иначе
55   Если (InActor->Implements<UAvaInteractiveToolsModeDetailsObjectProvider>())
57     Возвращает IAvaInteractiveToolsModeDetailsObjectProvider::Execute_GetModeDetailsObject(InActor)
60 Объявляет — TArray<UActorComponent*> Components;
61 Вызывает InActor->GetComponents<UActorComponent>(Components)
63 Перебор — for (UActorComponent* Component : Components)
65   Если (Component->Implements<UAvaInteractiveToolsModeDetailsObject>())
67     Возвращает Component
69   Иначе
69     Если (Component->Implements<UAvaInteractiveToolsModeDetailsObjectProvider>())
71       Если (UObject* DetailsObject = IAvaInteractiveToolsModeDetailsObjectProvider::Execute_GetModeDetailsObject(Component))
73         Возвращает DetailsObject
78 Возвращает nullptr
```

<a id="sym-831837"></a>

## UAvaInteractiveToolsToolBase::Setup

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 81 · function

```
void UAvaInteractiveToolsToolBase::Setup()
```

AST · строки 81–114

```
83 Вызывает Super::Setup()
85 Объявляет — UInteractiveToolManager* ToolManager = GetToolManager();
86 Объявляет — bool bReactivated = false;
87 Объявляет — UAvaInteractiveToolsEdMode* AvaInteractiveToolsEdMode = nullptr;
89 Если (const UContextObjectStore* ContextStore = ToolManager->GetContextObjectStore())
91   Записывает в AvaInteractiveToolsEdMode значение Cast<UAvaInteractiveToolsEdMode>(ContextStore->FindContextByClass(UAvaInteractiveToolsEdMode::StaticClass()))
93   Если (AvaInteractiveToolsEdMode)
96     Объявляет — static const double ReactivateDelayTime = GetDefault<UInputSettings>()->DoubleClickTime + 0.1;
98     Объявляет — const bool bIsDoubleClick = (FApp::GetCurrentTime() - AvaInteractiveToolsEdMode->GetLastToolActivateTime()) <= ReactivateDelayTime;
99     Объявляет — const bool bIsSameTool = AvaInteractiveToolsEdMode->GetLastActiveTool() == ToolManager->GetActiveToolName(EToolSide::Left);
101     Если (bIsDoubleClick && bIsSameTool && SupportsDefaultAction())
103       Записывает в bReactivated значение true
108 Если (AvaInteractiveToolsEdMode)
110   Вызывает AvaInteractiveToolsEdMode->OnToolSetup(this)
111   Вызывает Activate(AvaInteractiveToolsEdMode->GetLastActiveTool(), bReactivated)
112   Вызывает AvaInteractiveToolsEdMode->OnToolActivateEnd()
```

<a id="sym-831838"></a>

## UAvaInteractiveToolsToolBase::Shutdown

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 116 · function

```
void UAvaInteractiveToolsToolBase::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 116–137

```
118 Выбор ветви — switch (ShutdownType)
120   Ветка EToolShutdownType::Cancel
121     Вызывает OnCancel()
122     Выходит из ближайшего цикла или switch — break;
124   Ветка EToolShutdownType::Accept
125   Ветка EToolShutdownType::Completed
126     Вызывает OnComplete()
127     Выходит из ближайшего цикла или switch — break;
130 Если (ViewportPlanner)
132   Вызывает ViewportPlanner->Shutdown(ShutdownType)
133   Записывает в ViewportPlanner значение nullptr
136 Вызывает Super::Shutdown(ShutdownType)
```

<a id="sym-831839"></a>

## UAvaInteractiveToolsToolBase::DrawHUD

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 139 · function

```
void UAvaInteractiveToolsToolBase::DrawHUD(FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI)
```

AST · строки 139–147

```
141 Вызывает Super::DrawHUD(InCanvas, InRenderAPI)
143 Если (ViewportPlanner)
145   Вызывает ViewportPlanner->DrawHUD(InCanvas, InRenderAPI)
```

<a id="sym-831840"></a>

## UAvaInteractiveToolsToolBase::Render

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 149 · function

```
void UAvaInteractiveToolsToolBase::Render(IToolsContextRenderAPI * InRenderAPI)
```

AST · строки 149–157

```
151 Вызывает Super::Render(InRenderAPI)
153 Если (ViewportPlanner)
155   Вызывает ViewportPlanner->Render(InRenderAPI)
```

<a id="sym-831841"></a>

## UAvaInteractiveToolsToolBase::OnTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 159 · function

```
void UAvaInteractiveToolsToolBase::OnTick(float InDeltaTime)
```

AST · строки 159–167

```
161 Вызывает Super::OnTick(InDeltaTime)
163 Если (ViewportPlanner)
165   Вызывает ViewportPlanner->OnTick(InDeltaTime)
```

<a id="sym-831842"></a>

## UAvaInteractiveToolsToolBase::SupportsDefaultAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 169 · function

```
bool UAvaInteractiveToolsToolBase::SupportsDefaultAction() const
```

AST · строки 169–173

```
171 Возвращает ViewportPlannerClass == UAvaInteractiveToolsToolViewportPointPlanner::StaticClass() || ViewportPlannerClass == UAvaInteractiveToolsToolViewportAreaPlanner::StaticClass()
```

<a id="sym-831843"></a>

## UAvaInteractiveToolsToolBase::DefaultAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 175 · function

```
void UAvaInteractiveToolsToolBase::DefaultAction()
```

Передаёт управление RequestShutdown с аргументами EToolShutdownType::Completed. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает RequestShutdown(EToolShutdownType::Completed)
```

<a id="sym-831844"></a>

## UAvaInteractiveToolsToolBase::ConditionalIdentityRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 180 · function

```
bool UAvaInteractiveToolsToolBase::ConditionalIdentityRotation() const
```

AST · строки 180–196

```
182 Выбор ветви — switch (GetDefault<UAvaInteractiveToolsSettings>()->DefaultActionActorAlignment)
184   Ветка EAvaInteractiveToolsDefaultActionAlignment::Camera
185     Если (!bPerformingDefaultAction)
187       Возвращает false
190     Возвращает !IsMotionDesignViewport()
192   Ветка default
193   Ветка EAvaInteractiveToolsDefaultActionAlignment::Axis
194     Возвращает bPerformingDefaultAction
```

<a id="sym-831845"></a>

## UAvaInteractiveToolsToolBase::SpawnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 198 · function

```
AActor * UAvaInteractiveToolsToolBase::SpawnActor(TSubclassOf<AActor> InActorClass,bool bInPreview,FString * InActorLabelOverride)
```

AST · строки 198–219

```
200 Если (const IToolsContextQueriesAPI* ContextAPI = GetToolManager()->GetContextQueriesAPI())
202   Если (FViewport* Viewport = ContextAPI->GetFocusedViewport())
204     Если (FEditorViewportClient* ViewportClient = FAvaViewportUtils::GetAsEditorViewportClient(Viewport))
206       Если (const TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAsAvaViewportClient(ViewportClient))
208         Объявляет — const FVector2f ViewportSize = AvaViewportClient->GetViewportSize();
209         Возвращает SpawnActor(InActorClass, EAvaViewportStatus::Focused, ViewportSize * 0.5, bInPreview, InActorLabelOverride)
212       Объявляет — const FVector2f ViewportSize = Viewport->GetSizeXY();
213       Возвращает SpawnActor(InActorClass, EAvaViewportStatus::Focused, ViewportSize * 0.5, bInPreview, InActorLabelOverride)
218 Возвращает nullptr
```

<a id="sym-831846"></a>

## UAvaInteractiveToolsToolBase::SpawnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 221 · function

```
AActor * UAvaInteractiveToolsToolBase::SpawnActor(TSubclassOf<AActor> InActorClass,EAvaViewportStatus InViewportStatus,const FVector2f & InViewportPosition,bool bInPreview,FString * InActorLabelOverride)
```

AST с фрагментами · строки 221–370

```
224 Объявляет — auto GetSpawnContext = [this, &InViewportPosition, &InViewportStatus](UWorld*& OutWorld, FVector& OutSpawnLocation, FRotator& OutSpawnRotation)->bool { bool bSuccess = false; if (const IToolsContextQueriesAPI* ContextAPI = GetToolManager()->GetContextQueriesAPI()) { const bool bUseIdentityLocation = UseIdentityLocation(); const bool bUseIdentityRotation = UseIdentityRotation(); if (FViewport* Viewport = ContextAPI->GetFocusedViewport()) { FVector CameraForward = FVector(1, 0, 0); if (const TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAvaViewportClient(Viewport)) { CameraForward = AvaViewportClient->GetViewportViewTransform().TransformVectorNoScale(FVector::ForwardVector); CameraForward.Z = 0; } bSuccess = ViewportPositionToWorldPositionAndOrientation( InViewportStatus, InViewportPosition, OutWorld, OutSpawnLocation, OutSpawnRotation ); if (!bSuccess || !IsValid(OutWorld)) { return false; } if (bUseIdentityLocation) { OutSpawnLocation = FVector::ZeroVector; } if (bUseIdentityRotation) { if (CameraForward.Dot(FVector::ForwardVector) >= 0) { OutSpawnRotation = FRotator::ZeroRotator; } else { OutSpawnRotation = FRotator(0, 180, 0); } } } } return bSuccess; };
278 Объявляет — UWorld* World = nullptr;
279 Объявляет — FVector SpawnLocation = FVector::ZeroVector;
280 Объявляет — FRotator SpawnRotation = FRotator::ZeroRotator;
281 Если (!GetSpawnContext(World, SpawnLocation, SpawnRotation))
283   Возвращает nullptr
286 Объявляет — FActorSpawnParameters SpawnParams;
287 Записывает в SpawnParams.bNoFail значение true
289 Объявляет — const bool bUseOverride = !bInPreview && InActorLabelOverride && !InActorLabelOverride->IsEmpty();
291 Если (bInPreview)
293   Записывает в SpawnParams.bHideFromSceneOutliner значение true
294   Записывает в SpawnParams.bTemporaryEditorActor значение true
295   Записывает в SpawnParams.Name значение FName(TEXT("AvaITFPreviewActor"))
296   Записывает в SpawnParams.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Requested
297   Обновляет SpawnParams.ObjectFlags операцией |= с RF_Transient
299 Иначе
302   Вызывает DestroyPreviewActor()
304   Если (bUseOverride)
306     Записывает в SpawnParams.Name значение FName(*InActorLabelOverride)
307     Записывает в SpawnParams.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Requested
308     Обновляет SpawnParams.ObjectFlags операцией |= с RF_Transactional
312 Объявляет — UActorFactory* ActorFactory = nullptr;
313 Если (const FAvaInteractiveToolsToolParameters* ActiveToolParameters = GetActiveToolParameters())
315   Если (ActiveToolParameters->ActorFactory.IsType<TObjectPtr<UActorFactory>>())
317     Записывает в ActorFactory значение ActiveToolParameters->ActorFactory.Get<TObjectPtr<UActorFactory>>()
319   Иначе
319     Если (ActiveToolParameters->ActorFactory.IsType<TSubclassOf<AActor>>())
321       Записывает в ActorFactory значение GEditor->FindActorFactoryByClass(ActiveToolParameters->ActorFactory.Get<TSubclassOf<AActor>>())
325 Если (!ActorFactory)
327   Записывает в ActorFactory значение GEditor->FindActorFactoryForActorClass(InActorClass)
330 Объявляет — AActor* NewActor = nullptr;
332 Если (ActorFactory)
334   Объявляет — const FTransform SpawnTransform(SpawnRotation, SpawnLocation);
335   Записывает в NewActor значение ActorFactory->CreateActor(InActorClass.Get(), World->PersistentLevel, SpawnTransform, SpawnParams)
338 Если (!NewActor)
340   Записывает в NewActor значение World->SpawnActor<AActor>(InActorClass, SpawnLocation, SpawnRotation, SpawnParams)
343 Записывает в checkf(!!NewActor, TEXT("Motion Design Interactive Tool : Failed to spawn actor of class %s"), *InActorClass->GetName()) NewActor->bIsEditorPreviewActor значение bInPreview
346 Если (bInPreview)
349   Вызывает NewActor->OnDestroyed.AddUniqueDynamic(this, &UAvaInteractiveToolsToolBase::OnPreviewActorDestroyed)
352 Если (bUseOverride)
354   Вызывает FActorLabelUtilities::SetActorLabelUnique(NewActor, *InActorLabelOverride)
357 Иначе
357   Если (!ActorFactory)
359     Вызывает FActorLabelUtilities::SetActorLabelUnique(NewActor, NewActor->GetDefaultActorLabel())
362 Если (UObject* DetailsObject = GetDetailsObjectFromActor(NewActor))
364   Вызывает SetToolkitSettingsObject(DetailsObject)
367 Вызывает OnActorSpawned(NewActor)
369 Возвращает NewActor
```

<a id="sym-831847"></a>

## UAvaInteractiveToolsToolBase::SpawnActor::__anond14339c10102

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 225 · function

```
bool UAvaInteractiveToolsToolBase::SpawnActor::__anond14339c10102(UWorld*& OutWorld, FVector& OutSpawnLocation, FRotator& OutSpawnRotation)
```

Лямбда AST · строки 225–276

```
224 Захват лямбды — [this, &InViewportPosition, &InViewportStatus]
226 Объявляет — bool bSuccess = false;
228 Если (const IToolsContextQueriesAPI* ContextAPI = GetToolManager()->GetContextQueriesAPI())
230   Объявляет — const bool bUseIdentityLocation = UseIdentityLocation();
231   Объявляет — const bool bUseIdentityRotation = UseIdentityRotation();
233   Если (FViewport* Viewport = ContextAPI->GetFocusedViewport())
235     Объявляет — FVector CameraForward = FVector(1, 0, 0);
237     Если (const TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAvaViewportClient(Viewport))
239       Записывает в CameraForward значение AvaViewportClient->GetViewportViewTransform().TransformVectorNoScale(FVector::ForwardVector)
240       Записывает в CameraForward.Z значение 0
243     Записывает в bSuccess значение ViewportPositionToWorldPositionAndOrientation( InViewportStatus, InViewportPosition, OutWorld, OutSpawnLocation, OutSpawnRotation )
251     Если (!bSuccess || !IsValid(OutWorld))
253       Возвращает false
256     Если (bUseIdentityLocation)
258       Записывает в OutSpawnLocation значение FVector::ZeroVector
261     Если (bUseIdentityRotation)
263       Если (CameraForward.Dot(FVector::ForwardVector) >= 0)
265         Записывает в OutSpawnRotation значение FRotator::ZeroRotator
267       Иначе
269         Записывает в OutSpawnRotation значение FRotator(0, 180, 0)
275 Возвращает bSuccess
```

<a id="sym-831848"></a>

## UAvaInteractiveToolsToolBase::SetToolkitSettingsObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 372 · function

```
void UAvaInteractiveToolsToolBase::SetToolkitSettingsObject(UObject * InObject) const
```

AST · строки 372–388

```
374 Если (const UInteractiveToolManager* ToolManager = GetToolManager())
376   Если (const UContextObjectStore* ContextStore = ToolManager->GetContextObjectStore())
378     Если (UAvaInteractiveToolsEdMode* AvaInteractiveToolsEdMode = Cast<UAvaInteractiveToolsEdMode>(ContextStore->FindContextByClass(UAvaInteractiveToolsEdMode::StaticClass())))
381       Если (const TSharedPtr<FModeToolkit> Toolkit = AvaInteractiveToolsEdMode->GetToolkit().Pin())
383         Вызывает Toolkit->SetModeSettingsObject(InObject)
```

<a id="sym-831849"></a>

## UAvaInteractiveToolsToolBase::ViewportPositionToWorldPositionAndOrientation

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 390 · function

```
bool UAvaInteractiveToolsToolBase::ViewportPositionToWorldPositionAndOrientation(EAvaViewportStatus InViewportStatus,const FVector2f & InViewportPosition,UWorld * & OutWorld,FVector & OutPosition,FRotator & OutRotation) const
```

AST · строки 390–396

```
393 Объявляет — const float CameraDistance = GetDefault<UAvaInteractiveToolsSettings>()->CameraDistance;
395 Возвращает ViewportPositionToWorldPositionAndOrientation(InViewportStatus, InViewportPosition, CameraDistance, OutWorld, OutPosition, OutRotation)
```

<a id="sym-831850"></a>

## UAvaInteractiveToolsToolBase::ViewportPositionToWorldPositionAndOrientation

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 398 · function

```
bool UAvaInteractiveToolsToolBase::ViewportPositionToWorldPositionAndOrientation(EAvaViewportStatus InViewportStatus,const FVector2f & InViewportPosition,float InDistance,UWorld * & OutWorld,FVector & OutPosition,FRotator & OutRotation) const
```

AST · строки 398–422

```
401 Если (const IToolsContextQueriesAPI* ContextAPI = GetToolManager()->GetContextQueriesAPI())
403   Если (UWorld* World = ContextAPI->GetCurrentEditingWorld())
405     Если (const TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAvaViewportClient(GetViewport(InViewportStatus)))
407       Если (const FEditorViewportClient* EditorViewportClient = AvaViewportClient->AsEditorViewportClient())
409         Объявляет — const FViewportCameraTransform ViewTransform = EditorViewportClient->GetViewTransform();
411         Записывает в OutWorld значение World
412         Записывает в OutRotation значение ViewTransform.GetRotation()
413         Записывает в OutPosition значение AvaViewportClient->ViewportPositionToWorldPosition(InViewportPosition, InDistance)
415         Возвращает true
421 Возвращает false
```

<a id="sym-831851"></a>

## UAvaInteractiveToolsToolBase::GetViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 424 · function

```
FViewport * UAvaInteractiveToolsToolBase::GetViewport(EAvaViewportStatus InViewportStatus) const
```

AST · строки 424–455

```
426 Если (UInteractiveToolManager* ToolManager = GetToolManager())
428   Если (const IToolsContextQueriesAPI* ContextAPI = ToolManager->GetContextQueriesAPI())
430     Объявляет — FViewport* Viewport;
432     Выбор ветви — switch (InViewportStatus)
434       Ветка EAvaViewportStatus::Hovered
435         Записывает в Viewport значение ContextAPI->GetHoveredViewport()
436         Выходит из ближайшего цикла или switch — break;
438       Ветка EAvaViewportStatus::Focused
439         Записывает в Viewport значение ContextAPI->GetFocusedViewport()
440         Выходит из ближайшего цикла или switch — break;
442       Ветка default
443         Вызывает checkNoEntry()
444         Возвращает nullptr
447     Если (FAvaViewportUtils::GetAsEditorViewportClient(Viewport))
449       Возвращает Viewport
454 Возвращает nullptr
```

<a id="sym-831852"></a>

## UAvaInteractiveToolsToolBase::OnViewportPlannerComplete

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 457 · function

```
void UAvaInteractiveToolsToolBase::OnViewportPlannerComplete()
```

AST · строки 457–462

```
459 Вызывает DestroyPreviewActor()
461 Вызывает RequestShutdown(EToolShutdownType::Completed)
```

<a id="sym-831853"></a>

## UAvaInteractiveToolsToolBase::OnActorSpawned

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 464 · function

```
void UAvaInteractiveToolsToolBase::OnActorSpawned(AActor * InActor)
```

AST · строки 464–482

```
466 Если (!InActor || InActor->bIsEditorPreviewActor)
468   Завершает вызов без значения
472 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateWeakLambda(InActor, [InActor](float InDelta) { if (GEditor) { GEditor->SelectNone(true, true); GEditor->SelectActor(InActor, true, true, false, true); } return false; }))
```

<a id="sym-831854"></a>

## UAvaInteractiveToolsToolBase::OnActorSpawned::__anond14339c10202

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 474 · function

```
UAvaInteractiveToolsToolBase::OnActorSpawned::__anond14339c10202(float InDelta)
```

Лямбда AST · строки 474–481

```
473 Захват лямбды — [InActor]
475 Если (GEditor)
477   Вызывает GEditor->SelectNone(true, true)
478   Вызывает GEditor->SelectActor(InActor, true, true, false, true)
480 Возвращает false
```

<a id="sym-831855"></a>

## UAvaInteractiveToolsToolBase::CanBeginSingleClickAndDragSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 484 · function

```
FInputRayHit UAvaInteractiveToolsToolBase::CanBeginSingleClickAndDragSequence(const FInputDeviceRay & InPressPos)
```

Возвращает результат FInputRayHit с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–488

```
487 Возвращает FInputRayHit(0)
```

<a id="sym-831856"></a>

## UAvaInteractiveToolsToolBase::OnClickPress

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 490 · function

```
void UAvaInteractiveToolsToolBase::OnClickPress(const FInputDeviceRay & InPressPos)
```

AST · строки 490–493

```
491 Пустое тело функции.
```

<a id="sym-831857"></a>

## UAvaInteractiveToolsToolBase::OnDragStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 495 · function

```
void UAvaInteractiveToolsToolBase::OnDragStart(const FInputDeviceRay & InDragPos)
```

AST · строки 495–502

```
497 Если (LeftClickBehavior)
500   Вызывает OnClickRelease(LeftClickBehavior->GetInitialMouseDownRay(), true)
```

<a id="sym-831858"></a>

## UAvaInteractiveToolsToolBase::OnClickDrag

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 504 · function

```
void UAvaInteractiveToolsToolBase::OnClickDrag(const FInputDeviceRay & InDragPos)
```

AST · строки 504–506

```
505 Пустое тело функции.
```

<a id="sym-831859"></a>

## UAvaInteractiveToolsToolBase::OnClickRelease

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 508 · function

```
void UAvaInteractiveToolsToolBase::OnClickRelease(const FInputDeviceRay & InReleasePos,bool bInIsDragOperation)
```

AST · строки 508–514

```
510 Если (ViewportPlanner)
512   Вызывает ViewportPlanner->OnClicked(InReleasePos)
```

<a id="sym-831860"></a>

## UAvaInteractiveToolsToolBase::OnTerminateSingleClickAndDragSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 516 · function

```
void UAvaInteractiveToolsToolBase::OnTerminateSingleClickAndDragSequence()
```

Передаёт управление RequestShutdown с аргументами EToolShutdownType::Cancel. Сам вызов записан как отдельная инструкция.

AST · строки 516–519

```
518 Вызывает RequestShutdown(EToolShutdownType::Cancel)
```

<a id="sym-831861"></a>

## UAvaInteractiveToolsToolBase::IsHitByClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 521 · function

```
FInputRayHit UAvaInteractiveToolsToolBase::IsHitByClick(const FInputDeviceRay & InClickPos)
```

Возвращает результат FInputRayHit с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–524

```
523 Возвращает FInputRayHit(0)
```

<a id="sym-831862"></a>

## UAvaInteractiveToolsToolBase::OnClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 526 · function

```
void UAvaInteractiveToolsToolBase::OnClicked(const FInputDeviceRay & InClickPos)
```

Передаёт управление RequestShutdown с аргументами EToolShutdownType::Cancel. Сам вызов записан как отдельная инструкция.

AST · строки 526–530

```
529 Вызывает RequestShutdown(EToolShutdownType::Cancel)
```

<a id="sym-831863"></a>

## UAvaInteractiveToolsToolBase::GetActiveToolIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 532 · function

```
FString UAvaInteractiveToolsToolBase::GetActiveToolIdentifier() const
```

AST · строки 532–535

```
534 Возвращает FAvalancheInteractiveToolsModule::Get().GetActiveToolIdentifier()
```

<a id="sym-831864"></a>

## UAvaInteractiveToolsToolBase::GetActiveToolParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 537 · function

```
const FAvaInteractiveToolsToolParameters * UAvaInteractiveToolsToolBase::GetActiveToolParameters() const
```

AST · строки 537–540

```
539 Возвращает FAvalancheInteractiveToolsModule::Get().GetTool(GetActiveToolIdentifier())
```

<a id="sym-831865"></a>

## UAvaInteractiveToolsToolBase::OnUpdateModifierState

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 542 · function

```
void UAvaInteractiveToolsToolBase::OnUpdateModifierState(int InModifierID,bool bInIsOn)
```

AST · строки 542–555

```
544 Выбор ветви — switch (InModifierID)
546   Ветка BID_Cancel
547     Если (bInIsOn)
549       Вызывает RequestShutdown(EToolShutdownType::Cancel)
552     Выходит из ближайшего цикла или switch — break;
553   Ветка default
553     Операция — ;
```

<a id="sym-831866"></a>

## UAvaInteractiveToolsToolBase::CanActivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 557 · function

```
bool UAvaInteractiveToolsToolBase::CanActivate(const FString & InToolIdentifier,bool bInReactivate) const
```

AST · строки 557–566

```
559 Если (!bInReactivate)
562   Возвращает true
565 Возвращает SupportsDefaultAction()
```

<a id="sym-831867"></a>

## UAvaInteractiveToolsToolBase::Activate

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 568 · function

```
void UAvaInteractiveToolsToolBase::Activate(const FString & InToolIdentifier,bool bInReactivate)
```

AST · строки 568–607

```
570 Если (!CanActivate(InToolIdentifier, bInReactivate))
572   Вызывает RequestShutdown(EToolShutdownType::Cancel)
573   Завершает вызов без значения
576 Вызывает FAvalancheInteractiveToolsModule::Get().OnToolActivated(InToolIdentifier)
578 Объявляет — const bool bSupportsDefaultAction = SupportsDefaultAction();
579 Объявляет — const bool bForceDefaultAction = ShouldForceDefaultAction();
581 Если (!bForceDefaultAction && (!bInReactivate || !bSupportsDefaultAction))
583   Вызывает OnActivate()
585   Если (!OnBegin())
587     Вызывает RequestShutdown(EToolShutdownType::Cancel)
588     Завершает вызов без значения
591   Вызывает OnPostBegin()
593 Иначе
593   Если (bSupportsDefaultAction)
595     Записывает в bPerformingDefaultAction значение true
596     Вызывает DefaultAction()
598   Иначе
600     Если (bForceDefaultAction)
602       Вызывает UE_LOGF(LogAvaInteractiveTools, Warning, "Tool forced into using the default action, but it does not support default action.")
605     Вызывает RequestShutdown(EToolShutdownType::Cancel)
```

<a id="sym-831868"></a>

## UAvaInteractiveToolsToolBase::OnActivate

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 609 · function

```
void UAvaInteractiveToolsToolBase::OnActivate()
```

AST · строки 609–611

```
610 Пустое тело функции.
```

<a id="sym-831869"></a>

## UAvaInteractiveToolsToolBase::OnBegin

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 613 · function

```
bool UAvaInteractiveToolsToolBase::OnBegin()
```

AST · строки 613–622

```
615 Если (ViewportPlannerClass == nullptr)
617   Возвращает false
620 Вызывает BeginTransaction()
621 Возвращает true
```

<a id="sym-831870"></a>

## UAvaInteractiveToolsToolBase::OnPostBegin

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 624 · function

```
void UAvaInteractiveToolsToolBase::OnPostBegin()
```

AST · строки 624–641

```
626 Записывает в LeftClickBehavior значение NewObject<UAvaSingleClickAndDragBehavior>(this)
627 Вызывает LeftClickBehavior->Initialize(this)
628 Записывает в LeftClickBehavior->bSupportsDrag значение ViewportPlannerClass.Get() && ViewportPlannerClass->IsChildOf<UAvaInteractiveToolsToolViewportAreaPlanner>()
629 Вызывает AddInputBehavior(LeftClickBehavior)
631 Записывает в RightClickBehavior значение NewObject<UAvaInteractiveToolsRightClickBehavior>(this)
632 Вызывает RightClickBehavior->Initialize(this)
633 Вызывает AddInputBehavior(RightClickBehavior)
635 Записывает в EscapeKeyBehavior значение NewObject<USingleKeyCaptureBehavior>(this)
636 Вызывает EscapeKeyBehavior->Initialize(static_cast<IClickBehaviorTarget*>(this), BID_Cancel, EKeys::Escape)
637 Вызывает AddInputBehavior(EscapeKeyBehavior)
639 Записывает в ViewportPlanner значение NewObject<UAvaInteractiveToolsToolViewportPlanner>(this, ViewportPlannerClass)
640 Вызывает ViewportPlanner->Setup(this)
```

<a id="sym-831871"></a>

## UAvaInteractiveToolsToolBase::OnCancel

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 643 · function

```
void UAvaInteractiveToolsToolBase::OnCancel()
```

AST · строки 643–650

```
645 Вызывает CancelTransaction()
647 Вызывает DestroyPreviewActor()
649 Вызывает SetToolkitSettingsObject(nullptr)
```

<a id="sym-831872"></a>

## UAvaInteractiveToolsToolBase::OnComplete

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 652 · function

```
void UAvaInteractiveToolsToolBase::OnComplete()
```

AST · строки 652–669

```
654 Вызывает EndTransaction()
656 Вызывает DestroyPreviewActor()
658 Если (FEngineAnalytics::IsAvailable())
660   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
661   Вызывает Attributes.Reserve(2)
662   Вызывает Attributes.Emplace(TEXT("ToolClass"), GetClass()->GetName())
663   Если (SpawnedActor)
665     Вызывает Attributes.Emplace(TEXT("ActorClass"), GetNameSafe(SpawnedActor->GetClass()))
667   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MotionDesign.PlaceActor"), Attributes)
```

<a id="sym-831873"></a>

## UAvaInteractiveToolsToolBase::BeginTransaction

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 671 · function

```
void UAvaInteractiveToolsToolBase::BeginTransaction()
```

AST · строки 671–674

```
673 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("MotionDesignInteractiveToolsTool", "Motion Design Interactive Tools Box Tool"))
```

<a id="sym-831874"></a>

## UAvaInteractiveToolsToolBase::EndTransaction

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 676 · function

```
void UAvaInteractiveToolsToolBase::EndTransaction()
```

AST · строки 676–679

```
678 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-831875"></a>

## UAvaInteractiveToolsToolBase::CancelTransaction

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 681 · function

```
void UAvaInteractiveToolsToolBase::CancelTransaction()
```

AST · строки 681–686

```
685 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-831876"></a>

## UAvaInteractiveToolsToolBase::RequestShutdown

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 688 · function

```
void UAvaInteractiveToolsToolBase::RequestShutdown(EToolShutdownType InShutdownType)
```

AST · строки 688–708

```
690 Если (const UContextObjectStore* ContextStore = GetToolManager()->GetContextObjectStore())
692   Если (UAvaInteractiveToolsEdMode* AvaInteractiveToolsEdMode = Cast<UAvaInteractiveToolsEdMode>(ContextStore->FindContextByClass(UAvaInteractiveToolsEdMode::StaticClass())))
694     Вызывает AvaInteractiveToolsEdMode->OnToolShutdown(this, InShutdownType)
698 Если (ViewportPlanner)
700   Вызывает ViewportPlanner->Shutdown(InShutdownType)
703 Вызывает SetToolkitSettingsObject(nullptr)
705 Вызывает GetToolManager()->PostActiveToolShutdownRequest(this, InShutdownType)
707 Вызывает FAvalancheInteractiveToolsModule::Get().OnToolDeactivated()
```

<a id="sym-831877"></a>

## UAvaInteractiveToolsToolBase::IsMotionDesignViewport

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 710 · function

```
bool UAvaInteractiveToolsToolBase::IsMotionDesignViewport() const
```

AST · строки 710–724

```
712 Если (const IToolsContextQueriesAPI* ContextAPI = GetToolManager()->GetContextQueriesAPI())
714   Если (FViewport* Viewport = ContextAPI->GetFocusedViewport())
716     Если (const TSharedPtr<IAvaViewportClient> AvaViewportClient = FAvaViewportUtils::GetAvaViewportClient(Viewport))
718       Возвращает AvaViewportClient->IsMotionDesignViewport()
723 Возвращает false
```

<a id="sym-831878"></a>

## UAvaInteractiveToolsToolBase::ShouldForceDefaultAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 726 · function

```
bool UAvaInteractiveToolsToolBase::ShouldForceDefaultAction() const
```

AST · строки 726–729

```
728 Возвращает FSlateApplication::Get().GetModifierKeys().IsAltDown()
```

<a id="sym-831879"></a>

## UAvaInteractiveToolsToolBase::DestroyPreviewActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 731 · function

```
void UAvaInteractiveToolsToolBase::DestroyPreviewActor()
```

AST · строки 731–739

```
733 Если (PreviewActor)
735   Вызывает PreviewActor->OnDestroyed.RemoveAll(this)
736   Вызывает PreviewActor->Destroy()
737   Записывает в PreviewActor значение nullptr
```

<a id="sym-831880"></a>

## UAvaInteractiveToolsToolBase::OnPreviewActorDestroyed

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Tools/AvaInteractiveToolsToolBase.cpp, строка 741 · function

```
void UAvaInteractiveToolsToolBase::OnPreviewActorDestroyed(AActor * InDestroyedActor)
```

Передаёт управление RequestShutdown с аргументами EToolShutdownType::Cancel. Сам вызов записан как отдельная инструкция.

AST · строки 741–744

```
743 Вызывает RequestShutdown(EToolShutdownType::Cancel)
```

<a id="sym-831881"></a>

## SAvaInteractiveToolsToolbarCategoryButton::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Widgets/SAvaInteractiveToolsToolbarCategoryButton.cpp, строка 15 · function

```
void SAvaInteractiveToolsToolbarCategoryButton::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 15–38

```
17 Записывает в CommandList значение InArgs._CommandList
18 Записывает в bShowLabel значение InArgs._ShowLabel
19 Записывает в ToolCategory значение InArgs._ToolCategory
20 Записывает в Command значение InArgs._Command
22 Вызывает check(CommandList.IsValid())
24 Если (!ToolCategory.IsNone())
26   Объявляет — IAvalancheInteractiveToolsModule& AITModule = IAvalancheInteractiveToolsModule::Get();
27   Вызывает check(AITModule.GetCategories().Contains(ToolCategory) && !AITModule.GetTools(ToolCategory)->IsEmpty())
28   Записывает в ActiveToolIdentifier значение (*AITModule.GetTools(ToolCategory))[0].ToolIdentifier
30 Иначе
32   Вызывает check(Command.IsValid())
35 Вызывает CreateActiveCommandWidget()
37 Вызывает IAvalancheInteractiveToolsModule::Get().OnToolActivation().AddSP(this, &SAvaInteractiveToolsToolbarCategoryButton::OnToolActivated)
```

<a id="sym-831882"></a>

## SAvaInteractiveToolsToolbarCategoryButton::~SAvaInteractiveToolsToolbarCategoryButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Widgets/SAvaInteractiveToolsToolbarCategoryButton.cpp, строка 40 · function

```
SAvaInteractiveToolsToolbarCategoryButton::~SAvaInteractiveToolsToolbarCategoryButton()
```

AST · строки 40–43

```
42 Вызывает IAvalancheInteractiveToolsModule::Get().OnToolActivation().RemoveAll(this)
```

<a id="sym-831883"></a>

## SAvaInteractiveToolsToolbarCategoryButton::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Widgets/SAvaInteractiveToolsToolbarCategoryButton.cpp, строка 45 · function

```
FReply SAvaInteractiveToolsToolbarCategoryButton::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 45–58

```
47 Если (InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
49   Если (!ToolCategory.IsNone())
51     Вызывает ShowCommandsContextMenu()
54   Возвращает FReply::Handled()
57 Возвращает SCompoundWidget::OnMouseButtonDown(InGeometry, InMouseEvent)
```

<a id="sym-831884"></a>

## SAvaInteractiveToolsToolbarCategoryButton::CreateActiveCommandWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Widgets/SAvaInteractiveToolsToolbarCategoryButton.cpp, строка 60 · function

```
void SAvaInteractiveToolsToolbarCategoryButton::CreateActiveCommandWidget()
```

AST · строки 60–113

```
62 Объявляет — FVerticalToolBarBuilder CategoryToolbarBuilder( CommandList, FMultiBoxCustomization::None, TSharedPtr<FExtender>() , /* ForceSmallIcons */ true);
68 Вызывает CategoryToolbarBuilder.SetStyle(&FAvaInteractiveToolsStyle::Get(), "ViewportToolbar")
69 Вызывает CategoryToolbarBuilder.SetLabelVisibility(bShowLabel ? EVisibility::Visible : EVisibility::Collapsed)
71 Если (!ToolCategory.IsNone())
73   Объявляет — IAvalancheInteractiveToolsModule& AITModule = IAvalancheInteractiveToolsModule::Get();
74   Объявляет — const FAvaInteractiveToolsToolParameters* Tool = AITModule.GetTool(ActiveToolIdentifier);
76   Если (Tool && Tool->UICommand.IsValid())
78     Вызывает CategoryToolbarBuilder.AddToolBarButton(Tool->UICommand)
81 Иначе
83   Вызывает CategoryToolbarBuilder.AddToolBarButton(Command)
86 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() .ZOrder(1) .HAlign(HAlign_Right) .VAlign(bShowLabel ? VAlign_Top : VAlign_Bottom) .Padding(1.f) [ SNew(SImage) .DesiredSizeOverride(FVector2D(8, 8)) // Show dropdown chevron .Visibility(!ToolCategory.IsNone() ? EVisibility::HitTestInvisible : EVisibility::Collapsed) .Image(FAvaInteractiveToolsStyle::Get().GetBrush("AvaInteractiveTools.Dropdown")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SOverlay::Slot() .ZOrder(0) [ SNew(SBox) .WidthOverride(bShowLabel ? 38.f : FOptionalSize()) .HeightOverride(bShowLabel ? 38.f : FOptionalSize()) [ CategoryToolbarBuilder.MakeWidget() ] ] ]
```

<a id="sym-831885"></a>

## SAvaInteractiveToolsToolbarCategoryButton::ShowCommandsContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Widgets/SAvaInteractiveToolsToolbarCategoryButton.cpp, строка 115 · function

```
void SAvaInteractiveToolsToolbarCategoryButton::ShowCommandsContextMenu()
```

AST · строки 115–169

```
117 Вызывает HideCommandsContextMenu()
120 Вызывает FSlateThrottleManager::Get().DisableThrottle(true)
122 Объявляет — FVector2D MenuPosition = FSlateApplication::Get().GetLastCursorPos();
124 Если (UAvaInteractiveToolsSettings* ToolsSettings = UAvaInteractiveToolsSettings::Get())
126   Объявляет — const FGeometry& WidgetGeometry = GetCachedGeometry();
128   Объявляет — FVector2D LocalPosition;
129   Если (ToolsSettings->ViewportToolbarPosition == EAvaInteractiveToolsViewportToolbarPosition::Bottom || ToolsSettings->ViewportToolbarPosition == EAvaInteractiveToolsViewportToolbarPosition::Top)
132     Записывает в LocalPosition значение FVector2D(0, WidgetGeometry.GetLocalSize().Y)
134   Иначе
134     Если (ToolsSettings->ViewportToolbarPosition == EAvaInteractiveToolsViewportToolbarPosition::Left || ToolsSettings->ViewportToolbarPosition == EAvaInteractiveToolsViewportToolbarPosition::Right)
137       Записывает в LocalPosition значение FVector2D(WidgetGeometry.GetLocalSize().X, 0)
140   Записывает в MenuPosition значение WidgetGeometry.LocalToAbsolute(LocalPosition)
143 Объявляет — FMenuBuilder CategoryToolbarBuilder(/** CloseAfterSelection */true, CommandList);
144 Вызывает CategoryToolbarBuilder.SetSearchable(false)
145 Вызывает CategoryToolbarBuilder.SetCheckBoxStyle("TransparentCheckBox")
147 Объявляет — IAvalancheInteractiveToolsModule& AITModule = IAvalancheInteractiveToolsModule::Get();
148 Перебор — for (const FAvaInteractiveToolsToolParameters& Tool : (*AITModule.GetTools(ToolCategory)))
150   Если (Tool.UICommand.IsValid())
152     Вызывает CategoryToolbarBuilder.AddMenuEntry(Tool.UICommand)
156 Записывает в ContextMenu значение FSlateApplication::Get().PushMenu( FSlateApplication::Get().GetActiveTopLevelWindow().ToSharedRef(), FWidgetPath(), CategoryToolbarBuilder.MakeWidget(), MenuPosition, FPopupTransitionEffect(FPopupTransitionEffect::None) )
164 Вызывает ContextMenu->GetOnMenuDismissed().AddLambda([this](TSharedRef<IMenu>) { FSlateThrottleManager::Get().DisableThrottle(false); HideCommandsContextMenu(); })
```

<a id="sym-831886"></a>

## SAvaInteractiveToolsToolbarCategoryButton::ShowCommandsContextMenu::__anon1341916e0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Widgets/SAvaInteractiveToolsToolbarCategoryButton.cpp, строка 165 · function

```
SAvaInteractiveToolsToolbarCategoryButton::ShowCommandsContextMenu::__anon1341916e0102(TSharedRef<IMenu>)
```

Лямбда AST · строки 165–168

```
164 Захват лямбды — [this]
166 Вызывает FSlateThrottleManager::Get().DisableThrottle(false)
167 Вызывает HideCommandsContextMenu()
```

<a id="sym-831887"></a>

## SAvaInteractiveToolsToolbarCategoryButton::HideCommandsContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Widgets/SAvaInteractiveToolsToolbarCategoryButton.cpp, строка 171 · function

```
void SAvaInteractiveToolsToolbarCategoryButton::HideCommandsContextMenu()
```

AST · строки 171–178

```
173 Если (ContextMenu.IsValid())
175   Вызывает ContextMenu->Dismiss()
176   Вызывает ContextMenu.Reset()
```

<a id="sym-831888"></a>

## SAvaInteractiveToolsToolbarCategoryButton::OnToolActivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Widgets/SAvaInteractiveToolsToolbarCategoryButton.cpp, строка 180 · function

```
void SAvaInteractiveToolsToolbarCategoryButton::OnToolActivated(const FString & InToolIdentifier)
```

AST · строки 180–189

```
182 Объявляет — const FName ActiveToolCategory = IAvalancheInteractiveToolsModule::Get().GetToolCategory(InToolIdentifier);
183 Если (ActiveToolCategory.IsEqual(ToolCategory))
185   Записывает в ActiveToolIdentifier значение InToolIdentifier
186   Вызывает CreateActiveCommandWidget()
187   Вызывает HideCommandsContextMenu()
```

<a id="sym-831889"></a>

## SAvaInteractiveToolsToolbarCategoryButton::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Widgets/SAvaInteractiveToolsToolbarCategoryButton.h, строка 15 · function

```
SAvaInteractiveToolsToolbarCategoryButton::SLATE_BEGIN_ARGS(SAvaInteractiveToolsToolbarCategoryButton)
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-831890"></a>

## SAvaInteractiveToolsToolbarCategoryButton::SLATE_ARGUMENT

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Widgets/SAvaInteractiveToolsToolbarCategoryButton.h, строка 18 · prototype

```
SAvaInteractiveToolsToolbarCategoryButton::SLATE_ARGUMENT(FName,ToolCategory)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Category to retrieve ITF commands from
```

<a id="sym-831891"></a>

## SAvaInteractiveToolsToolbarCategoryButton::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Widgets/SAvaInteractiveToolsToolbarCategoryButton.h, строка 32 · prototype

```
FReply SAvaInteractiveToolsToolbarCategoryButton::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0832.md#sym-831883)

Комментарий исходника

```
~ Begin SButton
```

<a id="sym-831892"></a>

## SAvaInteractiveToolsToolbarCategoryButton::CreateActiveCommandWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Widgets/SAvaInteractiveToolsToolbarCategoryButton.h, строка 35 · prototype

```
void SAvaInteractiveToolsToolbarCategoryButton::CreateActiveCommandWidget()
```

[Разбор связанной реализации](symbols-0832.md#sym-831884)

<a id="sym-831893"></a>

## SAvaInteractiveToolsToolbarCategoryButton::ShowCommandsContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Widgets/SAvaInteractiveToolsToolbarCategoryButton.h, строка 36 · prototype

```
void SAvaInteractiveToolsToolbarCategoryButton::ShowCommandsContextMenu()
```

[Разбор связанной реализации](symbols-0832.md#sym-831885)

<a id="sym-831894"></a>

## SAvaInteractiveToolsToolbarCategoryButton::HideCommandsContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Widgets/SAvaInteractiveToolsToolbarCategoryButton.h, строка 37 · prototype

```
void SAvaInteractiveToolsToolbarCategoryButton::HideCommandsContextMenu()
```

[Разбор связанной реализации](symbols-0832.md#sym-831887)

<a id="sym-831895"></a>

## SAvaInteractiveToolsToolbarCategoryButton::OnToolActivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Private/Widgets/SAvaInteractiveToolsToolbarCategoryButton.h, строка 39 · prototype

```
void SAvaInteractiveToolsToolbarCategoryButton::OnToolActivated(const FString & InToolIdentifier)
```

[Разбор связанной реализации](symbols-0832.md#sym-831888)

<a id="sym-831896"></a>

## FAvaInteractiveToolsCommands::GetExternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/AvaInteractiveToolsCommands.h, строка 10 · prototype

```
const FAvaInteractiveToolsCommands * FAvaInteractiveToolsCommands::GetExternal()
```

[Разбор связанной реализации](symbols-0832.md#sym-831598)

<a id="sym-831897"></a>

## FAvaInteractiveToolsCommands::FAvaInteractiveToolsCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/AvaInteractiveToolsCommands.h, строка 12 · prototype

```
FAvaInteractiveToolsCommands::FAvaInteractiveToolsCommands()
```

[Разбор связанной реализации](symbols-0832.md#sym-831599)

<a id="sym-831898"></a>

## FAvaInteractiveToolsCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/AvaInteractiveToolsCommands.h, строка 15 · prototype

```
void FAvaInteractiveToolsCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0832.md#sym-831600)

Комментарий исходника

```
~ Begin TCommands
```

<a id="sym-831899"></a>

## FAvaInteractiveToolsCommands::RegisterEdModeCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/AvaInteractiveToolsCommands.h, строка 18 · prototype

```
void FAvaInteractiveToolsCommands::RegisterEdModeCommands()
```

[Разбор связанной реализации](symbols-0832.md#sym-831601)

<a id="sym-831900"></a>

## FAvaInteractiveToolsCommands::RegisterCategoryCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/AvaInteractiveToolsCommands.h, строка 19 · prototype

```
void FAvaInteractiveToolsCommands::RegisterCategoryCommands()
```

[Разбор связанной реализации](symbols-0832.md#sym-831602)

<a id="sym-831901"></a>

## FAvaInteractiveToolsCommands::RegisterActorCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/AvaInteractiveToolsCommands.h, строка 20 · prototype

```
void FAvaInteractiveToolsCommands::RegisterActorCommands()
```

[Разбор связанной реализации](symbols-0832.md#sym-831603)

<a id="sym-831902"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/AvaInteractiveToolsDelegates.h, строка 10 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FAvaInteractiveToolsRegisterCategoriesDelegate,IAvalancheInteractiveToolsModule *)
```

Явное объявление · строки 10–10

```
Объявляет многоадресный делегат. Аргументы объявления — (FAvaInteractiveToolsRegisterCategoriesDelegate,IAvalancheInteractiveToolsModule *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-831903"></a>

## FAvaInteractiveToolsDelegates::GetRegisterToolsDelegate

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/AvaInteractiveToolsDelegates.h, строка 16 · prototype

```
FAvaInteractiveToolsRegisterToolsDelegate & FAvaInteractiveToolsDelegates::GetRegisterToolsDelegate()
```

[Разбор связанной реализации](symbols-0832.md#sym-831604)

<a id="sym-831904"></a>

## FAvaInteractiveToolsDelegates::GetRegisterCategoriesDelegate

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/AvaInteractiveToolsDelegates.h, строка 18 · prototype

```
FAvaInteractiveToolsRegisterCategoriesDelegate & FAvaInteractiveToolsDelegates::GetRegisterCategoriesDelegate()
```

[Разбор связанной реализации](symbols-0832.md#sym-831605)

<a id="sym-831905"></a>

## UAvaInteractiveToolsSettings::IsViewportToolbarProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/AvaInteractiveToolsSettings.h, строка 36 · prototype

```
bool UAvaInteractiveToolsSettings::IsViewportToolbarProperty(FName InPropertyName)
```

[Разбор связанной реализации](symbols-0832.md#sym-831606)

<a id="sym-831906"></a>

## UAvaInteractiveToolsSettings::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/AvaInteractiveToolsSettings.h, строка 38 · prototype

```
UAvaInteractiveToolsSettings * UAvaInteractiveToolsSettings::Get()
```

[Разбор связанной реализации](symbols-0832.md#sym-831607)

<a id="sym-831907"></a>

## UAvaInteractiveToolsSettings::UAvaInteractiveToolsSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/AvaInteractiveToolsSettings.h, строка 40 · prototype

```
UAvaInteractiveToolsSettings::UAvaInteractiveToolsSettings()
```

[Разбор связанной реализации](symbols-0832.md#sym-831608)

<a id="sym-831908"></a>

## UAvaInteractiveToolsSettings::OpenEditorSettingsWindow

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/AvaInteractiveToolsSettings.h, строка 43 · prototype

```
void UAvaInteractiveToolsSettings::OpenEditorSettingsWindow() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831609)

Комментарий исходника

```
Open these settings in the editor
```

<a id="sym-831909"></a>

## UAvaInteractiveToolsSettings::IsViewportToolbarSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/AvaInteractiveToolsSettings.h, строка 46 · prototype

```
bool UAvaInteractiveToolsSettings::IsViewportToolbarSupported() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831610)

Комментарий исходника

```
Checks if active mode supports viewport toolbar
```

<a id="sym-831910"></a>

## UAvaInteractiveToolsSettings::SetViewportToolbarVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/AvaInteractiveToolsSettings.h, строка 49 · prototype

```
void UAvaInteractiveToolsSettings::SetViewportToolbarVisible(bool bInVisible) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831611)

Комментарий исходника

```
Set visibility of viewport toolbar
```

<a id="sym-831911"></a>

## UAvaInteractiveToolsSettings::GetViewportToolbarVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/AvaInteractiveToolsSettings.h, строка 52 · prototype

```
bool UAvaInteractiveToolsSettings::GetViewportToolbarVisible() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831612)

Комментарий исходника

```
Get visibility of viewport toolbar
```

<a id="sym-831912"></a>

## IAvaSingleClickAndDragBehaviorTarget::~IAvaSingleClickAndDragBehaviorTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Behaviors/AvaSingleClickAndDragBehavior.h, строка 22 · function

```
IAvaSingleClickAndDragBehaviorTarget::~IAvaSingleClickAndDragBehaviorTarget()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-831913"></a>

## IAvaSingleClickAndDragBehaviorTarget::CanBeginSingleClickAndDragSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Behaviors/AvaSingleClickAndDragBehavior.h, строка 29 · prototype

```
FInputRayHit IAvaSingleClickAndDragBehaviorTarget::CanBeginSingleClickAndDragSequence(const FInputDeviceRay & InPressPos)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831914"></a>

## IAvaSingleClickAndDragBehaviorTarget::OnClickPress

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Behaviors/AvaSingleClickAndDragBehavior.h, строка 35 · prototype

```
void IAvaSingleClickAndDragBehaviorTarget::OnClickPress(const FInputDeviceRay & InPressPos)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831915"></a>

## IAvaSingleClickAndDragBehaviorTarget::OnDragStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Behaviors/AvaSingleClickAndDragBehavior.h, строка 41 · prototype

```
void IAvaSingleClickAndDragBehaviorTarget::OnDragStart(const FInputDeviceRay & InDragPos)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831916"></a>

## IAvaSingleClickAndDragBehaviorTarget::OnClickDrag

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Behaviors/AvaSingleClickAndDragBehavior.h, строка 47 · prototype

```
void IAvaSingleClickAndDragBehaviorTarget::OnClickDrag(const FInputDeviceRay & InDragPos)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831917"></a>

## IAvaSingleClickAndDragBehaviorTarget::OnClickRelease

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Behaviors/AvaSingleClickAndDragBehavior.h, строка 53 · prototype

```
void IAvaSingleClickAndDragBehaviorTarget::OnClickRelease(const FInputDeviceRay & InReleasePos,bool bInIsDragOperation)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831918"></a>

## IAvaSingleClickAndDragBehaviorTarget::OnTerminateSingleClickAndDragSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Behaviors/AvaSingleClickAndDragBehavior.h, строка 58 · prototype

```
void IAvaSingleClickAndDragBehaviorTarget::OnTerminateSingleClickAndDragSequence()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831919"></a>

## UAvaSingleClickAndDragBehavior::UAvaSingleClickAndDragBehavior

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Behaviors/AvaSingleClickAndDragBehavior.h, строка 84 · prototype

```
UAvaSingleClickAndDragBehavior::UAvaSingleClickAndDragBehavior()
```

[Разбор связанной реализации](symbols-0832.md#sym-831667)

<a id="sym-831920"></a>

## UAvaSingleClickAndDragBehavior::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Behaviors/AvaSingleClickAndDragBehavior.h, строка 95 · prototype

```
void UAvaSingleClickAndDragBehavior::Initialize(IAvaSingleClickAndDragBehaviorTarget * InTarget)
```

[Разбор связанной реализации](symbols-0832.md#sym-831668)

Комментарий исходника

```
Initialize this behavior with the given Target
@param Target implementor of hit-test and on-clicked functions
```

<a id="sym-831921"></a>

## UAvaSingleClickAndDragBehavior::WantsCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Behaviors/AvaSingleClickAndDragBehavior.h, строка 103 · prototype

```
FInputCaptureRequest UAvaSingleClickAndDragBehavior::WantsCapture(const FInputDeviceState & InInput)
```

[Разбор связанной реализации](symbols-0832.md#sym-831669)

Комментарий исходника

```
~ Begin UInputBehavior
```

<a id="sym-831922"></a>

## UAvaSingleClickAndDragBehavior::BeginCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Behaviors/AvaSingleClickAndDragBehavior.h, строка 104 · prototype

```
FInputCaptureUpdate UAvaSingleClickAndDragBehavior::BeginCapture(const FInputDeviceState & InInput,EInputCaptureSide InSide)
```

[Разбор связанной реализации](symbols-0832.md#sym-831670)

<a id="sym-831923"></a>

## UAvaSingleClickAndDragBehavior::UpdateCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Behaviors/AvaSingleClickAndDragBehavior.h, строка 105 · prototype

```
FInputCaptureUpdate UAvaSingleClickAndDragBehavior::UpdateCapture(const FInputDeviceState & InInput,const FInputCaptureData & InData)
```

[Разбор связанной реализации](symbols-0832.md#sym-831671)

<a id="sym-831924"></a>

## UAvaSingleClickAndDragBehavior::ForceEndCapture

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Behaviors/AvaSingleClickAndDragBehavior.h, строка 106 · prototype

```
void UAvaSingleClickAndDragBehavior::ForceEndCapture(const FInputCaptureData & InData)
```

[Разбор связанной реализации](symbols-0832.md#sym-831672)

<a id="sym-831925"></a>

## UAvaSingleClickAndDragBehavior::GetInitialMouseDownRay

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Behaviors/AvaSingleClickAndDragBehavior.h, строка 109 · function

```
const FInputDeviceRay & UAvaSingleClickAndDragBehavior::GetInitialMouseDownRay() const
```

Границы Ctags · строки 109–109

```
109 Возвращает InitialMouseDownRay
```

<a id="sym-831926"></a>

## UAvaSingleClickAndDragBehavior::OnClickPressInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Behaviors/AvaSingleClickAndDragBehavior.h, строка 152 · prototype

```
void UAvaSingleClickAndDragBehavior::OnClickPressInternal(const FInputDeviceState & InInput,EInputCaptureSide InSide)
```

[Разбор связанной реализации](symbols-0832.md#sym-831673)

Комментарий исходника

```
Internal function that forwards click evens to Target::OnClickPress, you can customize behavior here
```

<a id="sym-831927"></a>

## UAvaSingleClickAndDragBehavior::OnDragStartedInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Behaviors/AvaSingleClickAndDragBehavior.h, строка 157 · prototype

```
void UAvaSingleClickAndDragBehavior::OnDragStartedInternal(const FInputDeviceState & InInput,const FInputCaptureData & InData)
```

[Разбор связанной реализации](symbols-0832.md#sym-831674)

Комментарий исходника

```
Internal function that forwards click evens to Target::OnDragStarted, you can customize behavior here
```

<a id="sym-831928"></a>

## UAvaSingleClickAndDragBehavior::OnClickDragInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Behaviors/AvaSingleClickAndDragBehavior.h, строка 162 · prototype

```
void UAvaSingleClickAndDragBehavior::OnClickDragInternal(const FInputDeviceState & InInput,const FInputCaptureData & InData)
```

[Разбор связанной реализации](symbols-0832.md#sym-831675)

Комментарий исходника

```
Internal function that forwards click evens to Target::OnClickDrag, you can customize behavior here
```

<a id="sym-831929"></a>

## UAvaSingleClickAndDragBehavior::OnClickReleaseInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Behaviors/AvaSingleClickAndDragBehavior.h, строка 167 · prototype

```
void UAvaSingleClickAndDragBehavior::OnClickReleaseInternal(const FInputDeviceState & InInput,const FInputCaptureData & InData)
```

[Разбор связанной реализации](symbols-0832.md#sym-831676)

Комментарий исходника

```
Internal function that forwards click evens to Target::OnClickRelease, you can customize behavior here
```

<a id="sym-831930"></a>

## UAvaInteractiveToolsActorToolBuilder::CreateToolParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Builders/AvaInteractiveToolsActorToolBuilder.h, строка 23 · prototype

```
FAvaInteractiveToolsToolParameters UAvaInteractiveToolsActorToolBuilder::CreateToolParameters(FName InCategory,TSharedPtr<FUICommandInfo> InCommand,const FString & InIdentifier,int32 InPriority,TSubclassOf<AActor> InActorClass,TSubclassOf<UAvaInteractiveToolsActorTool> InToolClass=UAvaInteractiveToolsActorTool::StaticClass ())
```

[Разбор связанной реализации](symbols-0832.md#sym-831677)

<a id="sym-831931"></a>

## UAvaInteractiveToolsActorToolBuilder::CreateToolParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Builders/AvaInteractiveToolsActorToolBuilder.h, строка 28 · function

```
FAvaInteractiveToolsToolParameters UAvaInteractiveToolsActorToolBuilder::CreateToolParameters(FName InCategory,TSharedPtr<FUICommandInfo> InCommand,const FString & InIdentifier,int32 InPriority,TSubclassOf<UAvaInteractiveToolsActorTool> InToolClass=UAvaInteractiveToolsActorTool::StaticClass ())
```

AST · строки 28–33

```
32 Возвращает CreateToolParameters(InCategory, InCommand, InIdentifier, InPriority, InActorClass::StaticClass(), InToolClass)
```

<a id="sym-831932"></a>

## UAvaInteractiveToolsActorToolBuilder::CreateActorToolBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Builders/AvaInteractiveToolsActorToolBuilder.h, строка 35 · prototype

```
UAvaInteractiveToolsActorToolBuilder * UAvaInteractiveToolsActorToolBuilder::CreateActorToolBuilder(UEdMode * InEdMode,FName InCategory,TSharedPtr<FUICommandInfo> InCommand,const FString & InIdentifier,int32 InPriority,TSubclassOf<AActor> InActorClass,TSubclassOf<UAvaInteractiveToolsActorTool> InToolClass=UAvaInteractiveToolsActorTool::StaticClass ())
```

[Разбор связанной реализации](symbols-0832.md#sym-831679)

<a id="sym-831933"></a>

## UAvaInteractiveToolsActorToolBuilder::CreateActorToolBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Builders/AvaInteractiveToolsActorToolBuilder.h, строка 40 · function

```
UAvaInteractiveToolsActorToolBuilder * UAvaInteractiveToolsActorToolBuilder::CreateActorToolBuilder(UEdMode * InEdMode,FName InCategory,TSharedPtr<FUICommandInfo> InCommand,const FString & InIdentifier,int32 InPriority,TSubclassOf<UAvaInteractiveToolsActorTool> InToolClass=UAvaInteractiveToolsActorTool::StaticClass ())
```

AST · строки 40–45

```
44 Возвращает CreateActorToolBuilder(InEdMode, InCategory, InCommand, InIdentifier, InPriority, InActorClass::StaticClass(), InToolClass)
```

<a id="sym-831934"></a>

## UAvaInteractiveToolsActorToolBuilder::BuildTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Builders/AvaInteractiveToolsActorToolBuilder.h, строка 48 · prototype

```
UInteractiveTool * UAvaInteractiveToolsActorToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831680)

Комментарий исходника

```
~ Begin UInteractiveToolBuilder
```

<a id="sym-831935"></a>

## UAvaInteractiveToolsActorToolBuilder::UAvaInteractiveToolsActorToolBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Builders/AvaInteractiveToolsActorToolBuilder.h, строка 63 · prototype

```
UAvaInteractiveToolsActorToolBuilder::UAvaInteractiveToolsActorToolBuilder()
```

[Разбор связанной реализации](symbols-0832.md#sym-831681)

<a id="sym-831936"></a>

## UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateToolParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Builders/AvaInteractiveToolsStaticMeshActorToolBuilder.h, строка 23 · prototype

```
FAvaInteractiveToolsToolParameters UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateToolParameters(FName InCategory,TSharedPtr<FUICommandInfo> InCommand,const FString & InIdentifier,int32 InPriority,UStaticMesh * InStaticMesh,TSubclassOf<UAvaInteractiveToolsStaticMeshActorTool> InToolClass=UAvaInteractiveToolsStaticMeshActorTool::StaticClass ())
```

[Разбор связанной реализации](symbols-0832.md#sym-831682)

<a id="sym-831937"></a>

## UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateToolParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Builders/AvaInteractiveToolsStaticMeshActorToolBuilder.h, строка 27 · prototype

```
FAvaInteractiveToolsToolParameters UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateToolParameters(FName InCategory,TSharedPtr<FUICommandInfo> InCommand,const FString & InIdentifier,int32 InPriority,const TCHAR * InStaticMeshPath,TSubclassOf<UAvaInteractiveToolsStaticMeshActorTool> InToolClass=UAvaInteractiveToolsStaticMeshActorTool::StaticClass ())
```

[Разбор связанной реализации](symbols-0832.md#sym-831684)

<a id="sym-831938"></a>

## UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateStaticMeshActorToolBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Builders/AvaInteractiveToolsStaticMeshActorToolBuilder.h, строка 31 · prototype

```
UAvaInteractiveToolsStaticMeshActorToolBuilder * UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateStaticMeshActorToolBuilder(UEdMode * InEdMode,FName InCategory,TSharedPtr<FUICommandInfo> InCommand,const FString & InIdentifier,int32 InPriority,UStaticMesh * InStaticMesh,TSubclassOf<UAvaInteractiveToolsStaticMeshActorTool> InToolClass=UAvaInteractiveToolsStaticMeshActorTool::StaticClass ())
```

[Разбор связанной реализации](symbols-0832.md#sym-831685)

<a id="sym-831939"></a>

## UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateStaticMeshActorToolBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Builders/AvaInteractiveToolsStaticMeshActorToolBuilder.h, строка 35 · prototype

```
UAvaInteractiveToolsStaticMeshActorToolBuilder * UAvaInteractiveToolsStaticMeshActorToolBuilder::CreateStaticMeshActorToolBuilder(UEdMode * InEdMode,FName InCategory,TSharedPtr<FUICommandInfo> InCommand,const FString & InIdentifier,int32 InPriority,const TCHAR * InStaticMeshPath,TSubclassOf<UAvaInteractiveToolsStaticMeshActorTool> InToolClass=UAvaInteractiveToolsStaticMeshActorTool::StaticClass ())
```

[Разбор связанной реализации](symbols-0832.md#sym-831686)

<a id="sym-831940"></a>

## UAvaInteractiveToolsStaticMeshActorToolBuilder::BuildTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Builders/AvaInteractiveToolsStaticMeshActorToolBuilder.h, строка 40 · prototype

```
UInteractiveTool * UAvaInteractiveToolsStaticMeshActorToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831687)

Комментарий исходника

```
~ Begin UInteractiveToolBuilder
```

<a id="sym-831941"></a>

## UAvaInteractiveToolsStaticMeshActorToolBuilder::UAvaInteractiveToolsStaticMeshActorToolBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Builders/AvaInteractiveToolsStaticMeshActorToolBuilder.h, строка 52 · prototype

```
UAvaInteractiveToolsStaticMeshActorToolBuilder::UAvaInteractiveToolsStaticMeshActorToolBuilder()
```

[Разбор связанной реализации](symbols-0832.md#sym-831688)

<a id="sym-831942"></a>

## UAvaInteractiveToolsToolBuilder::CreateToolBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Builders/AvaInteractiveToolsToolBuilder.h, строка 17 · prototype

```
UAvaInteractiveToolsToolBuilder * UAvaInteractiveToolsToolBuilder::CreateToolBuilder(UEdMode * InEdMode,TSubclassOf<UAvaInteractiveToolsToolBase> InToolClass)
```

[Разбор связанной реализации](symbols-0832.md#sym-831689)

<a id="sym-831943"></a>

## UAvaInteractiveToolsToolBuilder::CreateToolBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Builders/AvaInteractiveToolsToolBuilder.h, строка 20 · function

```
UAvaInteractiveToolsToolBuilder * UAvaInteractiveToolsToolBuilder::CreateToolBuilder(UEdMode * InEdMode)
```

AST · строки 20–23

```
22 Возвращает CreateToolBuilder(InEdMode, InToolClass::StaticClass())
```

<a id="sym-831944"></a>

## UAvaInteractiveToolsToolBuilder::CanBuildTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Builders/AvaInteractiveToolsToolBuilder.h, строка 26 · function

```
bool UAvaInteractiveToolsToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-831945"></a>

## UAvaInteractiveToolsToolBuilder::BuildTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Builders/AvaInteractiveToolsToolBuilder.h, строка 27 · prototype

```
UInteractiveTool * UAvaInteractiveToolsToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831690)

<a id="sym-831946"></a>

## UAvaInteractiveToolsToolBuilder::UAvaInteractiveToolsToolBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Builders/AvaInteractiveToolsToolBuilder.h, строка 33 · prototype

```
UAvaInteractiveToolsToolBuilder::UAvaInteractiveToolsToolBuilder()
```

[Разбор связанной реализации](symbols-0832.md#sym-831691)

<a id="sym-831947"></a>

## IAvalancheInteractiveToolsModule::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/IAvalancheInteractiveToolsModule.h, строка 51 · function

```
IAvalancheInteractiveToolsModule & IAvalancheInteractiveToolsModule::Get()
```

Границы Ctags · строки 51–55

```
53 Объявляет — static const FName ModuleName = TEXT("AvalancheInteractiveTools");
54 Возвращает FModuleManager::LoadModuleChecked<IAvalancheInteractiveToolsModule>(ModuleName)
```

<a id="sym-831948"></a>

## IAvalancheInteractiveToolsModule::GetPtr

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/IAvalancheInteractiveToolsModule.h, строка 57 · function

```
IAvalancheInteractiveToolsModule * IAvalancheInteractiveToolsModule::GetPtr()
```

AST · строки 57–61

```
59 Объявляет — static const FName ModuleName = TEXT("AvalancheInteractiveTools");
60 Возвращает FModuleManager::GetModulePtr<IAvalancheInteractiveToolsModule>(ModuleName)
```

<a id="sym-831949"></a>

## IAvalancheInteractiveToolsModule::RegisterCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/IAvalancheInteractiveToolsModule.h, строка 64 · prototype

```
void IAvalancheInteractiveToolsModule::RegisterCategory(FName InCategoryName,TSharedPtr<FUICommandInfo> InCategoryCommand,int32 InPlacementModeSortPriority=NoPlacementCategory)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831950"></a>

## IAvalancheInteractiveToolsModule::GetCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/IAvalancheInteractiveToolsModule.h, строка 67 · prototype

```
const TMap<FName,TSharedPtr<FUICommandInfo>> & IAvalancheInteractiveToolsModule::GetCategories()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831951"></a>

## IAvalancheInteractiveToolsModule::RegisterTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/IAvalancheInteractiveToolsModule.h, строка 69 · prototype

```
void IAvalancheInteractiveToolsModule::RegisterTool(FName InCategory,FAvaInteractiveToolsToolParameters && InToolParams)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831952"></a>

## IAvalancheInteractiveToolsModule::GetTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/IAvalancheInteractiveToolsModule.h, строка 71 · prototype

```
const TArray<FAvaInteractiveToolsToolParameters> * IAvalancheInteractiveToolsModule::GetTools(FName InCategory)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831953"></a>

## IAvalancheInteractiveToolsModule::GetTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/IAvalancheInteractiveToolsModule.h, строка 73 · prototype

```
const FAvaInteractiveToolsToolParameters * IAvalancheInteractiveToolsModule::GetTool(const FString & InToolIdentifier)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831954"></a>

## IAvalancheInteractiveToolsModule::GetToolCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/IAvalancheInteractiveToolsModule.h, строка 75 · prototype

```
FName IAvalancheInteractiveToolsModule::GetToolCategory(const FString & InToolIdentifier)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831955"></a>

## IAvalancheInteractiveToolsModule::HasActiveTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/IAvalancheInteractiveToolsModule.h, строка 77 · prototype

```
bool IAvalancheInteractiveToolsModule::HasActiveTool() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831956"></a>

## IAvalancheInteractiveToolsModule::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/IAvalancheInteractiveToolsModule.h, строка 79 · prototype

```
IAvalancheInteractiveToolsModule::DECLARE_MULTICAST_DELEGATE_OneParam(FToolEvent,const FString &)
```

Явное объявление · строки 79–79

```
Объявляет многоадресный делегат. Аргументы объявления — (FToolEvent,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-831957"></a>

## IAvalancheInteractiveToolsModule::OnToolDeactivation

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/IAvalancheInteractiveToolsModule.h, строка 81 · prototype

```
FToolEvent::RegistrationType & IAvalancheInteractiveToolsModule::OnToolDeactivation()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-831958"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetStartPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 14 · function

```
const FVector2f & UAvaInteractiveToolsToolViewportAreaPlanner::GetStartPosition() const
```

Границы Ctags · строки 14–14

```
14 Возвращает StartPosition
```

<a id="sym-831959"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::SetStartPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 15 · prototype

```
void UAvaInteractiveToolsToolViewportAreaPlanner::SetStartPosition(const FVector2f & InStartPosition)
```

[Разбор связанной реализации](symbols-0832.md#sym-831765)

<a id="sym-831960"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetEndPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 16 · function

```
const FVector2f & UAvaInteractiveToolsToolViewportAreaPlanner::GetEndPosition() const
```

Границы Ctags · строки 16–16

```
16 Возвращает EndPosition
```

<a id="sym-831961"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::SetEndPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 17 · prototype

```
void UAvaInteractiveToolsToolViewportAreaPlanner::SetEndPosition(const FVector2f & InEndPosition)
```

[Разбор связанной реализации](symbols-0832.md#sym-831766)

<a id="sym-831962"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetCenterPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 18 · prototype

```
FVector2f UAvaInteractiveToolsToolViewportAreaPlanner::GetCenterPosition() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831767)

<a id="sym-831963"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetTopLeftCorner

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 19 · prototype

```
FVector2f UAvaInteractiveToolsToolViewportAreaPlanner::GetTopLeftCorner() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831768)

<a id="sym-831964"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetTopRightCorner

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 20 · prototype

```
FVector2f UAvaInteractiveToolsToolViewportAreaPlanner::GetTopRightCorner() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831769)

<a id="sym-831965"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetBottomLeftCorner

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 21 · prototype

```
FVector2f UAvaInteractiveToolsToolViewportAreaPlanner::GetBottomLeftCorner() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831770)

<a id="sym-831966"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetBottomRightCorner

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 22 · prototype

```
FVector2f UAvaInteractiveToolsToolViewportAreaPlanner::GetBottomRightCorner() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831771)

<a id="sym-831967"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 23 · prototype

```
FVector2f UAvaInteractiveToolsToolViewportAreaPlanner::GetSize() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831772)

<a id="sym-831968"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetStartPositionWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 24 · prototype

```
FVector UAvaInteractiveToolsToolViewportAreaPlanner::GetStartPositionWorld() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831773)

<a id="sym-831969"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetEndPositionWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 25 · prototype

```
FVector UAvaInteractiveToolsToolViewportAreaPlanner::GetEndPositionWorld() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831774)

<a id="sym-831970"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetTopLeftCornerWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 26 · prototype

```
FVector UAvaInteractiveToolsToolViewportAreaPlanner::GetTopLeftCornerWorld() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831775)

<a id="sym-831971"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetTopRightCornerWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 27 · prototype

```
FVector UAvaInteractiveToolsToolViewportAreaPlanner::GetTopRightCornerWorld() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831776)

<a id="sym-831972"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetBottomLeftCornerWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 28 · prototype

```
FVector UAvaInteractiveToolsToolViewportAreaPlanner::GetBottomLeftCornerWorld() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831777)

<a id="sym-831973"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetBottomRightCornerWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 29 · prototype

```
FVector UAvaInteractiveToolsToolViewportAreaPlanner::GetBottomRightCornerWorld() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831778)

<a id="sym-831974"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::GetWorldSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 30 · prototype

```
FVector2D UAvaInteractiveToolsToolViewportAreaPlanner::GetWorldSize() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831779)

<a id="sym-831975"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::ViewportToWorldPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 32 · prototype

```
FVector UAvaInteractiveToolsToolViewportAreaPlanner::ViewportToWorldPosition(const FVector2f & InViewportPosition) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831785)

<a id="sym-831976"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::Setup

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 35 · prototype

```
void UAvaInteractiveToolsToolViewportAreaPlanner::Setup(UAvaInteractiveToolsToolBase * InTool)
```

[Разбор связанной реализации](symbols-0832.md#sym-831780)

Комментарий исходника

```
~ Begin UAvaInteractiveToolsToolViewportPlanner
```

<a id="sym-831977"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::OnTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 36 · prototype

```
void UAvaInteractiveToolsToolViewportAreaPlanner::OnTick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0832.md#sym-831781)

<a id="sym-831978"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::DrawHUD

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 37 · prototype

```
void UAvaInteractiveToolsToolViewportAreaPlanner::DrawHUD(FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI)
```

[Разбор связанной реализации](symbols-0832.md#sym-831782)

<a id="sym-831979"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::OnClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 38 · prototype

```
void UAvaInteractiveToolsToolViewportAreaPlanner::OnClicked(const FInputDeviceRay & InClickPos)
```

[Разбор связанной реализации](symbols-0832.md#sym-831783)

<a id="sym-831980"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::HasStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 39 · function

```
bool UAvaInteractiveToolsToolViewportAreaPlanner::HasStarted() const
```

AST · строки 39–39

```
39 Возвращает bStartedAreaPlanning
```

<a id="sym-831981"></a>

## UAvaInteractiveToolsToolViewportAreaPlanner::UpdateEndPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportAreaPlanner.h, строка 47 · prototype

```
void UAvaInteractiveToolsToolViewportAreaPlanner::UpdateEndPosition(const FVector2f & InNewPosition)
```

[Разбор связанной реализации](symbols-0832.md#sym-831784)

<a id="sym-831982"></a>

## UAvaInteractiveToolsToolViewportPlanner::UAvaInteractiveToolsToolViewportPlanner

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportPlanner.h, строка 25 · prototype

```
UAvaInteractiveToolsToolViewportPlanner::UAvaInteractiveToolsToolViewportPlanner()
```

[Разбор связанной реализации](symbols-0832.md#sym-831786)

<a id="sym-831983"></a>

## UAvaInteractiveToolsToolViewportPlanner::Setup

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportPlanner.h, строка 26 · prototype

```
void UAvaInteractiveToolsToolViewportPlanner::Setup(UAvaInteractiveToolsToolBase * InTool)
```

[Разбор связанной реализации](symbols-0832.md#sym-831787)

<a id="sym-831984"></a>

## UAvaInteractiveToolsToolViewportPlanner::DrawHUD

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportPlanner.h, строка 27 · function

```
void UAvaInteractiveToolsToolViewportPlanner::DrawHUD(FCanvas * InCanvas,IToolsContextRenderAPI * InRenderAPI)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-831985"></a>

## UAvaInteractiveToolsToolViewportPlanner::Render

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportPlanner.h, строка 28 · function

```
void UAvaInteractiveToolsToolViewportPlanner::Render(IToolsContextRenderAPI * InRenderAPI)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-831986"></a>

## UAvaInteractiveToolsToolViewportPlanner::OnTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportPlanner.h, строка 29 · function

```
void UAvaInteractiveToolsToolViewportPlanner::OnTick(float InDeltaTime)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-831987"></a>

## UAvaInteractiveToolsToolViewportPlanner::OnClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportPlanner.h, строка 30 · function

```
void UAvaInteractiveToolsToolViewportPlanner::OnClicked(const FInputDeviceRay & InClickPos)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-831988"></a>

## UAvaInteractiveToolsToolViewportPlanner::Shutdown

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportPlanner.h, строка 31 · prototype

```
void UAvaInteractiveToolsToolViewportPlanner::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0832.md#sym-831788)

<a id="sym-831989"></a>

## UAvaInteractiveToolsToolViewportPlanner::HasStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportPlanner.h, строка 32 · prototype

```
bool UAvaInteractiveToolsToolViewportPlanner::HasStarted() const
```

Явное объявление · строки 32–32

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-831990"></a>

## UAvaInteractiveToolsToolViewportPlanner::GetConstrainedMousePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportPlanner.h, строка 46 · prototype

```
FVector2f UAvaInteractiveToolsToolViewportPlanner::GetConstrainedMousePosition() const
```

[Разбор связанной реализации](symbols-0832.md#sym-831790)

<a id="sym-831991"></a>

## UAvaInteractiveToolsToolViewportPlanner::GetConstrainedMousePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportPlanner.h, строка 47 · prototype

```
FVector2f UAvaInteractiveToolsToolViewportPlanner::GetConstrainedMousePosition(const FVector2f & InClickPos) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831791)

<a id="sym-831992"></a>

## UAvaInteractiveToolsToolViewportPlanner::GetConstrainedMousePosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportPlanner.h, строка 48 · prototype

```
FVector2f UAvaInteractiveToolsToolViewportPlanner::GetConstrainedMousePosition(FViewport * InViewport) const
```

[Разбор связанной реализации](symbols-0832.md#sym-831792)

<a id="sym-831993"></a>

## UAvaInteractiveToolsToolViewportPlanner::StartSnapOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportPlanner.h, строка 50 · prototype

```
void UAvaInteractiveToolsToolViewportPlanner::StartSnapOperation()
```

[Разбор связанной реализации](symbols-0832.md#sym-831793)

<a id="sym-831994"></a>

## UAvaInteractiveToolsToolViewportPlanner::SnapLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportPlanner.h, строка 51 · prototype

```
void UAvaInteractiveToolsToolViewportPlanner::SnapLocation(FVector2f & InOutLocation)
```

[Разбор связанной реализации](symbols-0832.md#sym-831794)

<a id="sym-831995"></a>

## UAvaInteractiveToolsToolViewportPointListPlanner::GetCurrentViewportPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportPointListPlanner.h, строка 22 · function

```
const FVector2f & UAvaInteractiveToolsToolViewportPointListPlanner::GetCurrentViewportPosition() const
```

Границы Ctags · строки 22–22

```
22 Возвращает CurrentViewportPosition
```

<a id="sym-831996"></a>

## UAvaInteractiveToolsToolViewportPointListPlanner::OverrideCurrentViewportPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportPointListPlanner.h, строка 24 · prototype

```
void UAvaInteractiveToolsToolViewportPointListPlanner::OverrideCurrentViewportPosition(const FVector2f InPosition)
```

[Разбор связанной реализации](symbols-0832.md#sym-831795)

<a id="sym-831997"></a>

## UAvaInteractiveToolsToolViewportPointListPlanner::GetViewportPositions

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportPointListPlanner.h, строка 26 · function

```
const TArray<FVector2f> & UAvaInteractiveToolsToolViewportPointListPlanner::GetViewportPositions() const
```

Границы Ctags · строки 26–26

```
26 Возвращает ViewportPositions
```

<a id="sym-831998"></a>

## UAvaInteractiveToolsToolViewportPointListPlanner::GetViewportPositions

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportPointListPlanner.h, строка 28 · function

```
TArray<FVector2f> & UAvaInteractiveToolsToolViewportPointListPlanner::GetViewportPositions()
```

Границы Ctags · строки 28–28

```
28 Возвращает ViewportPositions
```

<a id="sym-831999"></a>

## UAvaInteractiveToolsToolViewportPointListPlanner::AddViewportPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportPointListPlanner.h, строка 30 · prototype

```
void UAvaInteractiveToolsToolViewportPointListPlanner::AddViewportPosition(const FVector2f & InViewportPosition)
```

[Разбор связанной реализации](symbols-0832.md#sym-831796)

<a id="sym-832000"></a>

## UAvaInteractiveToolsToolViewportPointListPlanner::GetLineStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheInteractiveTools/Public/Planners/AvaInteractiveToolsToolViewportPointListPlanner.h, строка 32 · function

```
EAvaInteractiveToolsToolViewportPointListPlannerLineStatus UAvaInteractiveToolsToolViewportPointListPlanner::GetLineStatus() const
```

AST · строки 32–32

```
32 Возвращает LineStatus
```

