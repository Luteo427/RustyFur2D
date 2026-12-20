# Записи 1053001–1054000

[По модулям](README.md) · [Предыдущий том](symbols-1053.md) · [Следующий том](symbols-1055.md)

<a id="sym-1053001"></a>

## FLevelViewportTabContent::Initialize

Source/Editor/LevelEditor/Private/LevelViewportTabContent.cpp, строка 52 · function

```
void FLevelViewportTabContent::Initialize(AssetEditorViewportFactoryFunction Func,TSharedPtr<SDockTab> InParentTab,const FString & InLayoutString)
```

AST · строки 52–61

```
54 Вызывает check(InParentTab.IsValid())
55 Вызывает InParentTab->SetOnPersistVisualState( SDockTab::FOnPersistVisualState::CreateSP(this, &FLevelViewportTabContent::SaveConfig) )
57 Вызывает OnViewportTabContentLayoutStartChangeEvent.AddSP(this, &FLevelViewportTabContent::OnLayoutStartChange)
58 Вызывает OnViewportTabContentLayoutChangedEvent.AddSP(this, &FLevelViewportTabContent::OnLayoutChanged)
60 Вызывает FEditorViewportTabContent::Initialize(Func, InParentTab, InLayoutString)
```

<a id="sym-1053002"></a>

## FLevelViewportTabContent::BindViewportLayoutCommands

Source/Editor/LevelEditor/Private/LevelViewportTabContent.cpp, строка 63 · function

```
void FLevelViewportTabContent::BindViewportLayoutCommands(FUICommandList & InOutCommandList,FName ViewportConfigKey)
```

AST · строки 63–103

```
65 Вызывает FEditorViewportTabContent::BindViewportLayoutCommands(InOutCommandList, ViewportConfigKey)
67 Объявляет — FLevelViewportCommands& ViewportActions = FLevelViewportCommands::Get();
69 Объявляет — auto AddViewportConfigurationAction = [&InOutCommandList, this](const TSharedPtr<FUICommandInfo>& InCommandInfo, FName InLayoutType) { InOutCommandList.MapAction( InCommandInfo, FExecuteAction::CreateSP(this, &FLevelViewportTabContent::OnUIActionSetViewportConfiguration, InLayoutType), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FLevelViewportTabContent::IsViewportConfigurationChecked, InLayoutType)); };
78 Вызывает AddViewportConfigurationAction(ViewportActions.ViewportConfig_OnePane, LevelViewportConfigurationNames::OnePane)
79 Вызывает AddViewportConfigurationAction(ViewportActions.ViewportConfig_TwoPanesH, LevelViewportConfigurationNames::TwoPanesHoriz)
80 Вызывает AddViewportConfigurationAction(ViewportActions.ViewportConfig_TwoPanesV, LevelViewportConfigurationNames::TwoPanesVert)
81 Вызывает AddViewportConfigurationAction(ViewportActions.ViewportConfig_ThreePanesLeft, LevelViewportConfigurationNames::ThreePanesLeft)
82 Вызывает AddViewportConfigurationAction(ViewportActions.ViewportConfig_ThreePanesRight, LevelViewportConfigurationNames::ThreePanesRight)
83 Вызывает AddViewportConfigurationAction(ViewportActions.ViewportConfig_ThreePanesTop, LevelViewportConfigurationNames::ThreePanesTop)
84 Вызывает AddViewportConfigurationAction(ViewportActions.ViewportConfig_ThreePanesBottom, LevelViewportConfigurationNames::ThreePanesBottom)
85 Вызывает AddViewportConfigurationAction(ViewportActions.ViewportConfig_FourPanesLeft, LevelViewportConfigurationNames::FourPanesLeft)
86 Вызывает AddViewportConfigurationAction(ViewportActions.ViewportConfig_FourPanesRight, LevelViewportConfigurationNames::FourPanesRight)
87 Вызывает AddViewportConfigurationAction(ViewportActions.ViewportConfig_FourPanesTop, LevelViewportConfigurationNames::FourPanesTop)
88 Вызывает AddViewportConfigurationAction(ViewportActions.ViewportConfig_FourPanesBottom, LevelViewportConfigurationNames::FourPanesBottom)
89 Вызывает AddViewportConfigurationAction(ViewportActions.ViewportConfig_FourPanes2x2, LevelViewportConfigurationNames::FourPanes2x2)
91 Объявляет — auto ProcessViewportTypeActions = [&InOutCommandList, ViewportConfigKey, this](FName InViewportTypeName, const FViewportTypeDefinition& InDefinition) { if (InDefinition.ActivationCommand.IsValid()) { InOutCommandList.MapAction(InDefinition.ActivationCommand, FUIAction( FExecuteAction::CreateSP(this, &FLevelViewportTabContent::OnUIActionSetViewportTypeWithinLayout, ViewportConfigKey, InViewportTypeName), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FLevelViewportTabContent::IsViewportTypeWithinLayoutEqual, ViewportConfigKey, InViewportTypeName) )); } };
101 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
102 Вызывает LevelEditorModule.IterateViewportTypes(ProcessViewportTypeActions)
```

<a id="sym-1053003"></a>

## FLevelViewportTabContent::BindViewportLayoutCommands::__anondfde9ace0102

Source/Editor/LevelEditor/Private/LevelViewportTabContent.cpp, строка 70 · function

```
FLevelViewportTabContent::BindViewportLayoutCommands::__anondfde9ace0102(const TSharedPtr<FUICommandInfo>& InCommandInfo, FName InLayoutType)
```

Лямбда AST · строки 70–76

```
69 Захват лямбды — [&InOutCommandList, this]
71 Вызывает InOutCommandList.MapAction( InCommandInfo, FExecuteAction::CreateSP(this, &FLevelViewportTabContent::OnUIActionSetViewportConfiguration, InLayoutType), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FLevelViewportTabContent::IsViewportConfigurationChecked, InLayoutType))
```

<a id="sym-1053004"></a>

## FLevelViewportTabContent::BindViewportLayoutCommands::__anondfde9ace0202

Source/Editor/LevelEditor/Private/LevelViewportTabContent.cpp, строка 91 · function

```
FLevelViewportTabContent::BindViewportLayoutCommands::__anondfde9ace0202(FName InViewportTypeName, const FViewportTypeDefinition& InDefinition)
```

Лямбда AST · строки 91–100

```
91 Захват лямбды — [&InOutCommandList, ViewportConfigKey, this]
92 Если (InDefinition.ActivationCommand.IsValid())
94   Вызывает InOutCommandList.MapAction(InDefinition.ActivationCommand, FUIAction( FExecuteAction::CreateSP(this, &FLevelViewportTabContent::OnUIActionSetViewportTypeWithinLayout, ViewportConfigKey, InViewportTypeName), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FLevelViewportTabContent::IsViewportTypeWithinLayoutEqual, ViewportConfigKey, InViewportTypeName) ))
```

<a id="sym-1053005"></a>

## FLevelViewportTabContent::OnLayoutStartChange

Source/Editor/LevelEditor/Private/LevelViewportTabContent.cpp, строка 105 · function

```
void FLevelViewportTabContent::OnLayoutStartChange(bool bSwitchingLayouts)
```

AST · строки 105–109

```
107 Записывает в GCurrentLevelEditingViewportClient значение nullptr
108 Записывает в GLastKeyLevelEditingViewportClient значение nullptr
```

<a id="sym-1053006"></a>

## FLevelViewportTabContent::OnLayoutChanged

Source/Editor/LevelEditor/Private/LevelViewportTabContent.cpp, строка 111 · function

```
void FLevelViewportTabContent::OnLayoutChanged()
```

AST · строки 111–150

```
114 Объявляет — TSharedPtr<FLevelViewportLayout> Layout = StaticCastSharedPtr<FLevelViewportLayout>(ActiveViewportLayout);
115 Объявляет — const bool bIsLayoutMaximized = Layout->IsMaximizeSupported() && Layout->IsMaximized();
116 Объявляет — FLevelEditorViewportClient* ClientToSetAsCurrent = nullptr;
118 Перебор — for (const TPair<FName, TSharedPtr<IEditorViewportLayoutEntity>>& Viewport : ActiveViewportLayout->GetViewports())
120   Объявляет — ILevelViewportLayoutEntity* LevelLayoutEntity = static_cast<ILevelViewportLayoutEntity*>(Viewport.Value.Get());
122   Если (bIsLayoutMaximized)
124     Если (Layout->IsViewportMaximized(Viewport.Key))
126       Записывает в ClientToSetAsCurrent значение &LevelLayoutEntity->GetLevelViewportClient()
127       Выходит из ближайшего цикла или switch — break;
131   Иначе
131     Если (LevelLayoutEntity->GetLevelViewportClient().IsPerspective())
133       Записывает в ClientToSetAsCurrent значение &LevelLayoutEntity->GetLevelViewportClient()
134       Выходит из ближайшего цикла или switch — break;
137     Иначе
137       Если (!ClientToSetAsCurrent)
139         Записывает в ClientToSetAsCurrent значение &LevelLayoutEntity->GetLevelViewportClient()
143 Если (ensure(ClientToSetAsCurrent))
145   Вызывает ClientToSetAsCurrent->SetCurrentViewport()
148 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
149 Вызывает LevelEditorModule.OnTabContentChanged().Broadcast()
```

<a id="sym-1053007"></a>

## FLevelViewportTabContent::OnUIActionSetViewportConfiguration

Source/Editor/LevelEditor/Private/LevelViewportTabContent.cpp, строка 152 · function

```
void FLevelViewportTabContent::OnUIActionSetViewportConfiguration(FName InConfigurationName)
```

AST · строки 152–158

```
154 Вызывает SetViewportConfiguration(InConfigurationName)
156 Вызывает FSlateApplication::Get().DismissAllMenus()
157 Вызывает UToolMenus::Get()->CleanupStaleWidgetsNextTick(true)
```

<a id="sym-1053008"></a>

## FLevelViewportTabContent::GetViewportTypeWithinLayout

Source/Editor/LevelEditor/Private/LevelViewportTabContent.cpp, строка 160 · function

```
FName FLevelViewportTabContent::GetViewportTypeWithinLayout(FName InConfigKey) const
```

AST · строки 160–171

```
162 Если (ActiveViewportLayout && !InConfigKey.IsNone())
164   Если (TSharedPtr<IEditorViewportLayoutEntity> LayoutEntity = ActiveViewportLayout->GetViewports().FindRef(InConfigKey))
166     Возвращает LayoutEntity->GetType()
170 Возвращает "Default"
```

<a id="sym-1053009"></a>

## FLevelViewportTabContent::OnUIActionSetViewportTypeWithinLayout

Source/Editor/LevelEditor/Private/LevelViewportTabContent.cpp, строка 173 · function

```
void FLevelViewportTabContent::OnUIActionSetViewportTypeWithinLayout(FName InConfigKey,FName InLayoutType)
```

AST · строки 173–186

```
175 Если (!IsViewportTypeWithinLayoutEqual(InConfigKey, InLayoutType))
177   Вызывает SaveConfig()
179   Объявляет — const FString& IniSection = FLayoutSaveRestore::GetAdditionalLayoutConfigIni();
180   Вызывает GConfig->SetString(*IniSection, *(InConfigKey.ToString() + TEXT(".TypeWithinLayout")), *InLayoutType.ToString(), GEditorPerProjectIni)
183   Вызывает RefreshViewportConfiguration()
184   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1053010"></a>

## FLevelViewportTabContent::IsViewportTypeWithinLayoutEqual

Source/Editor/LevelEditor/Private/LevelViewportTabContent.cpp, строка 188 · function

```
bool FLevelViewportTabContent::IsViewportTypeWithinLayoutEqual(FName InConfigKey,FName InLayoutType) const
```

AST · строки 188–191

```
190 Возвращает (GetViewportTypeWithinLayout(InConfigKey) == InLayoutType)
```

<a id="sym-1053011"></a>

## FLevelViewportTabContent::IsViewportConfigurationChecked

Source/Editor/LevelEditor/Private/LevelViewportTabContent.cpp, строка 193 · function

```
bool FLevelViewportTabContent::IsViewportConfigurationChecked(FName InLayoutType) const
```

AST · строки 193–197

```
196 Возвращает IsViewportConfigurationSet(InLayoutType) && !IsLayoutMaximized()
```

<a id="sym-1053012"></a>

## FLevelViewportTabContent::IsLayoutMaximized

Source/Editor/LevelEditor/Private/LevelViewportTabContent.cpp, строка 199 · function

```
bool FLevelViewportTabContent::IsLayoutMaximized() const
```

AST · строки 199–206

```
201 Если (TSharedPtr<FLevelViewportLayout> Layout = StaticCastSharedPtr<FLevelViewportLayout>(ActiveViewportLayout))
203   Возвращает Layout->IsMaximized()
205 Возвращает false
```

<a id="sym-1053013"></a>

## FLightEditingCommands::RegisterCommands

Source/Editor/LevelEditor/Private/LightEditorSubsystem.cpp, строка 20 · function

```
void FLightEditingCommands::RegisterCommands()
```

AST · строки 20–23

```
22 Вызывает UI_COMMAND(SwapLightType, "Add Key Frame", "Inserts a new key frame at the current time", EUserInterfaceActionType::Button, FInputChord(EKeys::P, EModifierKey::Shift))
```

<a id="sym-1053014"></a>

## ULightEditorSubsystem::Initialize

Source/Editor/LevelEditor/Private/LightEditorSubsystem.cpp, строка 26 · function

```
void ULightEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 26–30

```
28 Вызывает FLightEditingCommands::Register()
29 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateUObject(this, &ULightEditorSubsystem::ExtendQuickActionMenu))
```

<a id="sym-1053015"></a>

## ULightEditorSubsystem::Deinitialize

Source/Editor/LevelEditor/Private/LightEditorSubsystem.cpp, строка 32 · function

```
void ULightEditorSubsystem::Deinitialize()
```

AST · строки 32–36

```
34 Вызывает UToolMenus::UnRegisterStartupCallback(this)
35 Вызывает UToolMenus::UnregisterOwner(this)
```

<a id="sym-1053016"></a>

## ULightEditorSubsystem::ExtendQuickActionMenu

Source/Editor/LevelEditor/Private/LightEditorSubsystem.cpp, строка 38 · function

```
void ULightEditorSubsystem::ExtendQuickActionMenu()
```

AST · строки 38–77

```
40 Объявляет — FToolMenuOwnerScoped MenuOwner(this);
41 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.InViewportPanel");
43 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("QuickActions");
44 Объявляет — FToolMenuEntry& Entry = Section.AddDynamicEntry("Lights", FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { UQuickActionMenuContext* Context = InSection.FindContext<UQuickActionMenuContext>(); if (Context && Context->CurrentSelection && Context->CurrentSelection->GetElementList()->Num() > 0) { // Only SpotLights Selected if (Context->CurrentSelection->CountSelectedObjects<ASpotLight>() == Context->CurrentSelection->GetNumSelectedElements()) { FToolMenuEntry& SwapLightEntry = InSection.AddEntry(FToolMenuEntry::InitToolBarButton( "SwapLightTypes", FToolUIAction(FToolMenuExecuteAction::CreateUObject(this, &ULightEditorSubsystem::SwapLightType, APointLight::StaticClass())), LOCTEXT("SwapToPointLights", "Swap to Point Lights"), LOCTEXT("SwapToPointLightsToolTip", "Changes all selected spot lights to point lights."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "PlacementBrowser.Icons.Lights") )); SwapLightEntry.AddKeybindFromCommand(FLightEditingCommands::Get().SwapLightType); } // Only PointLights selected if (Context->CurrentSelection->CountSelectedObjects<APointLight>() == Context->CurrentSelection->GetNumSelectedElements()) { FToolMenuEntry& SwapLightEntry = InSection.AddEntry(FToolMenuEntry::InitToolBarButton( "SwapLightTypes", FToolUIAction(FToolMenuExecuteAction::CreateUObject(this, &ULightEditorSubsystem::SwapLightType, ASpotLight::StaticClass())), LOCTEXT("SwapToSpotLights", "Swap to Spot Lights"), LOCTEXT("SwapToSpotLightsToolTip", "Changes all selected point lights to spot lights."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "PlacementBrowser.Icons.Lights") )); SwapLightEntry.AddKeybindFromCommand(FLightEditingCommands::Get().SwapLightType); } } }));
```

<a id="sym-1053017"></a>

## ULightEditorSubsystem::ExtendQuickActionMenu::__anon1581e5f20102

Source/Editor/LevelEditor/Private/LightEditorSubsystem.cpp, строка 45 · function

```
ULightEditorSubsystem::ExtendQuickActionMenu::__anon1581e5f20102(FToolMenuSection& InSection)
```

Лямбда AST · строки 45–74

```
44 Захват лямбды — [this]
46 Объявляет — UQuickActionMenuContext* Context = InSection.FindContext<UQuickActionMenuContext>();
47 Если (Context && Context->CurrentSelection && Context->CurrentSelection->GetElementList()->Num() > 0)
50   Если (Context->CurrentSelection->CountSelectedObjects<ASpotLight>() == Context->CurrentSelection->GetNumSelectedElements())
52     Объявляет — FToolMenuEntry& SwapLightEntry = InSection.AddEntry(FToolMenuEntry::InitToolBarButton( "SwapLightTypes", FToolUIAction(FToolMenuExecuteAction::CreateUObject(this, &ULightEditorSubsystem::SwapLightType, APointLight::StaticClass())), LOCTEXT("SwapToPointLights", "Swap to Point Lights"), LOCTEXT("SwapToPointLightsToolTip", "Changes all selected spot lights to point lights."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "PlacementBrowser.Icons.Lights") ));
59     Вызывает SwapLightEntry.AddKeybindFromCommand(FLightEditingCommands::Get().SwapLightType)
62   Если (Context->CurrentSelection->CountSelectedObjects<APointLight>() == Context->CurrentSelection->GetNumSelectedElements())
64     Объявляет — FToolMenuEntry& SwapLightEntry = InSection.AddEntry(FToolMenuEntry::InitToolBarButton( "SwapLightTypes", FToolUIAction(FToolMenuExecuteAction::CreateUObject(this, &ULightEditorSubsystem::SwapLightType, ASpotLight::StaticClass())), LOCTEXT("SwapToSpotLights", "Swap to Spot Lights"), LOCTEXT("SwapToSpotLightsToolTip", "Changes all selected point lights to spot lights."), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "PlacementBrowser.Icons.Lights") ));
71     Вызывает SwapLightEntry.AddKeybindFromCommand(FLightEditingCommands::Get().SwapLightType)
```

<a id="sym-1053018"></a>

## ULightEditorSubsystem::SwapLightType

Source/Editor/LevelEditor/Private/LightEditorSubsystem.cpp, строка 79 · function

```
void ULightEditorSubsystem::SwapLightType(const FToolMenuContext & InContext,UClass * InClass) const
```

AST · строки 79–87

```
81 Объявляет — const FAssetData NoAssetData;
82 Объявляет — UActorFactory* ActorFactory = GEditor->FindActorFactoryForActorClass(InClass);
83 Если (ActorFactory)
85   Вызывает UEditorActorSubsystem::ReplaceSelectedActors(ActorFactory, NoAssetData)
```

<a id="sym-1053019"></a>

## FLightEditingCommands::FLightEditingCommands

Source/Editor/LevelEditor/Private/LightEditorSubsystem.h, строка 26 · function

```
FLightEditingCommands::FLightEditingCommands()
```

AST · строки 26–33

```
26 Инициализирует — : TCommands<FLightEditingCommands> ( "LightActor", // Context name for fast lookup NSLOCTEXT("Contexts", "LightActor", "Light Actor"), // Localized context name for displaying NAME_None, FAppStyle::GetAppStyleSetName() )
32 Пустое тело функции.
```

<a id="sym-1053020"></a>

## FLightEditingCommands::RegisterCommands

Source/Editor/LevelEditor/Private/LightEditorSubsystem.h, строка 37 · prototype

```
void FLightEditingCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053013)

<a id="sym-1053021"></a>

## ULightEditorSubsystem::ULightEditorSubsystem

Source/Editor/LevelEditor/Private/LightEditorSubsystem.h, строка 45 · function

```
ULightEditorSubsystem::ULightEditorSubsystem()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1053022"></a>

## ULightEditorSubsystem::Initialize

Source/Editor/LevelEditor/Private/LightEditorSubsystem.h, строка 46 · prototype

```
void ULightEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053014)

<a id="sym-1053023"></a>

## ULightEditorSubsystem::Deinitialize

Source/Editor/LevelEditor/Private/LightEditorSubsystem.h, строка 48 · prototype

```
void ULightEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053015)

<a id="sym-1053024"></a>

## ULightEditorSubsystem::ExtendQuickActionMenu

Source/Editor/LevelEditor/Private/LightEditorSubsystem.h, строка 49 · prototype

```
void ULightEditorSubsystem::ExtendQuickActionMenu()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053016)

<a id="sym-1053025"></a>

## ULightEditorSubsystem::SwapLightType

Source/Editor/LevelEditor/Private/LightEditorSubsystem.h, строка 50 · prototype

```
void ULightEditorSubsystem::SwapLightType(const FToolMenuContext & InContext,UClass * InClass) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053018)

<a id="sym-1053026"></a>

## FLightmapResRatioAdjustSettings::ApplyRatioAdjustment

Source/Editor/LevelEditor/Private/LightmapResRatioAdjust.cpp, строка 31 · function

```
bool FLightmapResRatioAdjustSettings::ApplyRatioAdjustment()
```

AST · строки 31–259

```
33 Объявляет — FLightmapResRatioAdjustSettings& Settings = Get();
34 Объявляет — FMessageLog EditorErrors("EditorErrors");
36 Если ((Settings.bStaticMeshes == false) && (Settings.bBSPSurfaces == false))
40   Вызывает EditorErrors.Warning(LOCTEXT("LMRatioAdjust_NoPrimitivesSelected", "No primitive type selected."))
41   Вызывает EditorErrors.Notify()
42   Возвращает false
45 Объявляет — bool bRebuildGeometry = false;
46 Объявляет — bool bRefreshViewport = false;
51 Объявляет — TArray<UWorld*> Worlds;
52 Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
53 Объявляет — TArray<ULevel*> MeshLevels;
54 Объявляет — TArray<ULevel*> BrushLevels;
56 Цикл — for (TObjectIterator<UObject> ObjIt; ObjIt; ++ObjIt)
58   Объявляет — UStaticMeshComponent* StaticMeshComp = Cast<UStaticMeshComponent>(*ObjIt);
60   Если (StaticMeshComp && (Settings.bStaticMeshes == true))
62     Объявляет — bool AddThisItem = false;
63     Если (Settings.bSelectedObjectsOnly == true)
65       Объявляет — AActor* OwnerActor = StaticMeshComp->GetOwner();
66       Если (OwnerActor && OwnerActor->IsSelected() == true)
68         Записывает в AddThisItem значение true
71     Иначе
73       Записывает в AddThisItem значение true
75     Если ( AddThisItem )
77       Вызывает StaticMeshComponents.AddUnique(StaticMeshComp)
79       Объявляет — UWorld* MeshWorld = StaticMeshComp->GetWorld();
81       Если ( MeshWorld && (MeshWorld->WorldType != EWorldType::EditorPreview && MeshWorld->WorldType != EWorldType::Inactive) )
83         Вызывает AddRequiredLevels( Settings.LevelOptions, MeshWorld , MeshLevels )
84         Вызывает Worlds.AddUnique( MeshWorld )
90   Объявляет — AActor* Actor = Cast<AActor>(*ObjIt);
91   Если ( Actor && Settings.bBSPSurfaces == true)
93     Объявляет — ABrush* Brush = Cast< ABrush >( Actor );
94     Если (Brush && !FActorEditorUtils::IsABuilderBrush(Brush))
96       Объявляет — UWorld* BrushWorld = Brush->GetWorld();
98       Если ( BrushWorld->WorldType != EWorldType::EditorPreview && BrushWorld->WorldType != EWorldType::Inactive )
100         Вызывает AddRequiredLevels( Settings.LevelOptions, BrushWorld, BrushLevels )
101         Вызывает Worlds.AddUnique( BrushWorld )
104     Иначе
107       Объявляет — TArray<AActor*> AttachedActors;
108       Вызывает Actor->GetAttachedActors( AttachedActors )
110       Объявляет — TArray<AActor*> AttachedBrushes;
112       Если ( ContainsObjectOfClass( AttachedActors, ABrush::StaticClass(), EFindObjectFlags::ExactClass, &AttachedBrushes ) )
114         Цикл — for( int32 BrushIndex = 0; BrushIndex < AttachedBrushes.Num(); ++BrushIndex )
116           Объявляет — ABrush* AttachedBrush = CastChecked<ABrush>( AttachedBrushes[BrushIndex] );
117           Объявляет — UWorld* BrushWorld = AttachedBrush->GetWorld();
119           Если ( BrushWorld->WorldType != EWorldType::EditorPreview && BrushWorld->WorldType != EWorldType::Inactive )
121             Вызывает AddRequiredLevels( Settings.LevelOptions, BrushWorld, BrushLevels )
122             Вызывает Worlds.AddUnique( BrushWorld )
130 Если ( (MeshLevels.Num() == 0) && ( BrushLevels.Num() == 0 ) )
133   Вызывает EditorErrors.Warning( LOCTEXT("LMRatioAdjust_NoLevelsToProcess", "No levels to process.") )
134   Вызывает EditorErrors.Notify()
135   Возвращает false
139 Если ( Worlds.Num() != 1 )
142   Вызывает EditorErrors.Warning( LOCTEXT("LMRatioAdjust_TooManyWorldsToProcess", "you can only process one world at a time.") )
143   Вызывает EditorErrors.Notify()
144   Возвращает false
146 Объявляет — UWorld* World = Worlds[0];
148 Цикл — for (int32 LevelIdx = 0; LevelIdx < MeshLevels.Num(); LevelIdx++)
150   Объявляет — ULevel* EachLevel = MeshLevels[ LevelIdx ];
151   Цикл — for (int32 StaticMeshIdx = 0; StaticMeshIdx < StaticMeshComponents.Num(); StaticMeshIdx++)
153     Объявляет — UStaticMeshComponent* SMComp = StaticMeshComponents[StaticMeshIdx];
154     Если (SMComp && SMComp->IsIn(EachLevel) == true)
157       Объявляет — int32 CurrentResolution = SMComp->GetStaticLightMapResolution();
158       Объявляет — bool bConvertIt = true;
159       Если (((SMComp->bOverrideLightMapRes == true) && (CurrentResolution == 0)) || ((SMComp->bOverrideLightMapRes == false) && (SMComp->GetStaticMesh() != nullptr) && (SMComp->GetStaticMesh()->GetLightMapResolution() == 0)))
163         Записывает в bConvertIt значение false
165       Иначе
165         Если ((Settings.Ratio >= 1.0f) && (CurrentResolution >= Settings.Max_StaticMeshes))
167           Записывает в bConvertIt значение false
169         Иначе
169           Если ((Settings.Ratio < 1.0f) && (CurrentResolution <= Settings.Min_StaticMeshes))
171             Записывает в bConvertIt значение false
173           Иначе
173             Если ( SMComp->GetWorld() && (SMComp->GetWorld()->WorldType == EWorldType::EditorPreview || SMComp->GetWorld()->WorldType == EWorldType::Inactive) )
176               Записывает в bConvertIt значение false
178       Если (bConvertIt)
180         Вызывает SMComp->Modify()
181         Объявляет — float AdjustedResolution = (float)CurrentResolution * (Settings.Ratio);
182         Объявляет — int32 NewResolution = FMath::TruncToInt(AdjustedResolution);
183         Записывает в NewResolution значение FMath::Max(NewResolution + 3 & ~3,4)
184         Вызывает SMComp->SetStaticLightingMapping(true, NewResolution)
185         Вызывает SMComp->InvalidateLightingCache()
186         Вызывает SMComp->MarkRenderStateDirty()
187         Записывает в bRefreshViewport значение true
194 Если (Settings.bBSPSurfaces == true)
196   Объявляет — ULevel* OrigCurrentLevel = World->GetCurrentLevel();
197   Цикл — for (int32 LevelIdx = 0; LevelIdx < BrushLevels.Num(); LevelIdx++)
199     Объявляет — ULevel* EachLevel = BrushLevels[ LevelIdx ];
200     Вызывает World->SetCurrentLevel( EachLevel )
201     Цикл — for (TSurfaceIterator<FCurrentLevelSurfaceLevelFilter> It(World); It; ++It)
203       Объявляет — UModel* Model = It.GetModel();
204       Объявляет — bool bConvertIt = true;
205       Объявляет — const int32 SurfaceIndex = It.GetSurfaceIndex();
206       Объявляет — FBspSurf& Surf = Model->Surfs[SurfaceIndex];
207       Если (Settings.bSelectedObjectsOnly == true)
209         Если ((Surf.PolyFlags & PF_Selected) == 0)
211           Записывает в bConvertIt значение false
215       Если (bConvertIt == true)
218         Объявляет — int32 CurrentResolution = FMath::TruncToInt32(Surf.LightMapScale);
219         Объявляет — float Scalar = 1.0f / Settings.Ratio;
220         Если ((Scalar < 1.0f) && (CurrentResolution <= Settings.Min_BSPSurfaces))
222           Записывает в bConvertIt значение false
224         Иначе
224           Если ((Scalar >= 1.0f) && (CurrentResolution >= Settings.Max_BSPSurfaces))
226             Записывает в bConvertIt значение false
229         Если (bConvertIt == true)
231           Вызывает Model->ModifySurf( SurfaceIndex, true )
232           Объявляет — int32 NewResolution = FMath::TruncToInt(Surf.LightMapScale * Scalar);
233           Записывает в NewResolution значение FMath::Max(NewResolution + 3 & ~3,4)
234           Записывает в Surf.LightMapScale значение (float)NewResolution
235           Если (Surf.Actor != NULL)
237             Записывает в Surf.Actor->Brush->Polys->Element[Surf.iBrushPoly].LightMapScale значение Surf.LightMapScale
239           Записывает в bRefreshViewport значение true
240           Записывает в bRebuildGeometry значение true
245   Вызывает World->SetCurrentLevel( OrigCurrentLevel )
248 Если (bRebuildGeometry == true)
250   Вызывает GUnrealEd->Exec( World, TEXT("MAP REBUILD") )
252 Если (bRefreshViewport == true)
254   Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
255   Вызывает FEditorSupportDelegates::RefreshPropertyWindows.Broadcast()
258 Возвращает true
```

<a id="sym-1053027"></a>

## FLightmapResRatioAdjustSettings::AddRequiredLevels

Source/Editor/LevelEditor/Private/LightmapResRatioAdjust.cpp, строка 261 · function

```
void FLightmapResRatioAdjustSettings::AddRequiredLevels(AdjustLevels InLevelOptions,UWorld * InWorld,TArray<ULevel * > & OutLevels)
```

AST · строки 261–313

```
263 Выбор ветви — switch (InLevelOptions)
265   Ветка AdjustLevels::Current
267     Вызывает check(InWorld)
268     Вызывает OutLevels.AddUnique(InWorld->GetCurrentLevel())
270     Выходит из ближайшего цикла или switch — break;
271   Ветка AdjustLevels::Selected
273     Объявляет — TArray<TObjectPtr<class ULevel>>& SelectedLevels = InWorld->GetSelectedLevels();
274     Цикл — for(auto It = SelectedLevels.CreateIterator(); It; ++It)
276       Объявляет — ULevel* Level = *It;
277       Если (Level)
279         Вызывает OutLevels.AddUnique(Level)
283     Если (OutLevels.Num() == 0)
286       Вызывает check(InWorld)
287       Вызывает OutLevels.AddUnique(InWorld->GetCurrentLevel())
290     Выходит из ближайшего цикла или switch — break;
291   Ветка AdjustLevels::AllLoaded
293     Если (InWorld != NULL)
296       Вызывает OutLevels.AddUnique(InWorld->PersistentLevel)
299       Перебор — for (ULevelStreaming* StreamingLevel : InWorld->GetStreamingLevels())
301         Если (StreamingLevel)
303           Если (ULevel* Level = StreamingLevel->GetLoadedLevel())
305             Вызывает OutLevels.AddUnique(Level)
311     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1053028"></a>

## UE::LevelEditor::Private::SElementSelectionDetailsButtons::SLATE_BEGIN_ARGS

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 57 · function

```
UE::LevelEditor::Private::SElementSelectionDetailsButtons::SLATE_BEGIN_ARGS(SElementSelectionDetailsButtons)
```

AST · строки 57–58

```
58 Пустое тело функции.
```

<a id="sym-1053029"></a>

## UE::LevelEditor::Private::SElementSelectionDetailsButtons::SLATE_END_ARGS

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 60 · function

```
UE::LevelEditor::Private::SElementSelectionDetailsButtons::SLATE_END_ARGS()
```

Границы Ctags · строки 60–94

```
64 Записывает в GetDetailsHandles значение MoveTemp(InGetDetailsHandles)
66 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() [ SAssignNew(PromoteElementButton, SButton) .ButtonStyle(FAppStyle::Get(), "DetailsView.NameAreaButton") .ContentPadding(0.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("Element.PromoteElement"))) .OnClicked(this, &SElementSelectionDetailsButtons::OnPromoteElement) .ToolTipText(LOCTEXT("PromoteElementTooltip", "Promote the selected elements.")) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PromoteElements")) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SubobjectEditorButtonBox ] ]
```

<a id="sym-1053030"></a>

## UE::LevelEditor::Private::SElementSelectionDetailsButtons::UpdateSelection

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 96 · function

```
void UE::LevelEditor::Private::SElementSelectionDetailsButtons::UpdateSelection(TArrayView<const TTypedElement<ITypedElementDetailsInterface>> * InDetailsElementsPtr)
```

AST · строки 96–133

```
98 Объявляет — TArrayView<const TTypedElement<ITypedElementDetailsInterface>> DetailsElementsView;
99 Объявляет — TArray<TTypedElement<ITypedElementDetailsInterface>> DetailsElementsContainer;
101 Если (InDetailsElementsPtr)
103   Записывает в DetailsElementsView значение *InDetailsElementsPtr
105 Иначе
107   Записывает в DetailsElementsContainer значение GetDetailsHandles()
108   Записывает в DetailsElementsView значение MakeArrayView(DetailsElementsContainer)
111 Объявляет — bool bCanPromoteAnElement = false;
112 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
113 Перебор — for (const TTypedElement<ITypedElementDetailsInterface>& DetailsElement : DetailsElementsView)
115   Если (TTypedElement<ITypedElementWorldInterface> WorldElement = Registry->GetElement<ITypedElementWorldInterface>(DetailsElement))
117     Если (WorldElement.CanPromoteElement())
119       Записывает в bCanPromoteAnElement значение true
120       Выходит из ближайшего цикла или switch — break;
125 Если (bCanPromoteAnElement)
127   Вызывает PromoteElementButton->SetVisibility(EVisibility::Visible)
129 Иначе
131   Вызывает PromoteElementButton->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-1053031"></a>

## UE::LevelEditor::Private::SElementSelectionDetailsButtons::OnPromoteElement

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 136 · function

```
FReply UE::LevelEditor::Private::SElementSelectionDetailsButtons::OnPromoteElement()
```

AST · строки 136–166

```
138 Объявляет — FScopedTransaction Transaction(LOCTEXT("PromoteElementsTransaction", "Promote Elements"));
140 Объявляет — TArray<TTypedElement<ITypedElementDetailsInterface>> DetailsElements = GetDetailsHandles();
142 Объявляет — TArray<AActor*> Actors;
143 Вызывает Actors.Reserve(DetailsElements.Num())
145 Объявляет — UTypedElementSelectionSet* SelectionSet = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>()->GetSelectionSet();
146 Объявляет — FTypedElementSelectionOptions SelectionOptions;
147 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
149 Перебор — for (const TTypedElement<ITypedElementDetailsInterface>& DetailsElement : DetailsElements)
151   Если (TTypedElement<ITypedElementWorldInterface> WorldElement = Registry->GetElement<ITypedElementWorldInterface>(DetailsElement))
153     Если (WorldElement.CanPromoteElement())
155       Вызывает SelectionSet->DeselectElement(WorldElement, SelectionOptions)
158     Если (FTypedElementHandle PromotedElement = WorldElement.PromoteElement())
160       Вызывает SelectionSet->SelectElement(PromotedElement, SelectionOptions)
165 Возвращает FReply::Handled()
```

<a id="sym-1053032"></a>

## SActorDetailsUneditableComponentWarning::SLATE_BEGIN_ARGS

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 176 · function

```
SActorDetailsUneditableComponentWarning::SLATE_BEGIN_ARGS(SActorDetailsUneditableComponentWarning)
```

AST · строки 176–179

```
177 Инициализирует — : _WarningText() , _OnHyperlinkClicked()
179 Пустое тело функции.
```

<a id="sym-1053033"></a>

## SActorDetailsUneditableComponentWarning::SLATE_ATTRIBUTE

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 182 · function

```
SActorDetailsUneditableComponentWarning::SLATE_ATTRIBUTE(FText,WarningText)
```

Границы Ctags · строки 182–221

```
192 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Warning")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SRichTextBlock) .DecoratorStyleSet(&FAppStyle::Get()) .Justification(ETextJustify::Left) .TextStyle(FAppStyle::Get(), "DetailsView.BPMessageTextStyle") .Text(InArgs._WarningText) .AutoWrapText(true) + SRichTextBlock::HyperlinkDecorator(TEXT("HyperlinkDecorator"), InArgs._OnHyperlinkClicked) ] ] ]
```

<a id="sym-1053034"></a>

## SActorDetails::FInternalSubobjectCustomization::FInternalSubobjectCustomization

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 228 · prototype

```
SActorDetails::FInternalSubobjectCustomization::FInternalSubobjectCustomization(TSharedPtr<FActorDetailsSCSEditorUICustomization> & ParentCustomization)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053068)

<a id="sym-1053035"></a>

## SActorDetails::FInternalSubobjectCustomization::~FInternalSubobjectCustomization

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 229 · prototype

```
SActorDetails::FInternalSubobjectCustomization::~FInternalSubobjectCustomization()
```

Явное объявление · строки 229–229

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1053036"></a>

## SActorDetails::FInternalSubobjectCustomization::SetHideAddComponentButton

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 231 · prototype

```
void SActorDetails::FInternalSubobjectCustomization::SetHideAddComponentButton(bool bShouldHide)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053069)

<a id="sym-1053037"></a>

## SActorDetails::FInternalSubobjectCustomization::SetHideBlueprintButton

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 232 · prototype

```
void SActorDetails::FInternalSubobjectCustomization::SetHideBlueprintButton(bool bShouldHide)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053070)

<a id="sym-1053038"></a>

## SActorDetails::FInternalSubobjectCustomization::HideAddComponentButton

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 234 · prototype

```
bool SActorDetails::FInternalSubobjectCustomization::HideAddComponentButton(TArrayView<UObject * > Context) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053053)

<a id="sym-1053039"></a>

## SActorDetails::FInternalSubobjectCustomization::HideBlueprintButtons

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 235 · prototype

```
bool SActorDetails::FInternalSubobjectCustomization::HideBlueprintButtons(TArrayView<UObject * > Context) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053054)

<a id="sym-1053040"></a>

## SActorDetails::FInternalSubobjectCustomization::HideComponentsTree

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 236 · prototype

```
bool SActorDetails::FInternalSubobjectCustomization::HideComponentsTree(TArrayView<UObject * > Context) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053055)

<a id="sym-1053041"></a>

## SActorDetails::FInternalSubobjectCustomization::HideComponentsFilterBox

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 237 · prototype

```
bool SActorDetails::FInternalSubobjectCustomization::HideComponentsFilterBox(TArrayView<UObject * > Context) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053056)

<a id="sym-1053042"></a>

## SActorDetails::FInternalSubobjectCustomization::GetIconBrush

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 238 · prototype

```
const FSlateBrush * SActorDetails::FInternalSubobjectCustomization::GetIconBrush(const FSubobjectData &) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053057)

<a id="sym-1053043"></a>

## SActorDetails::FInternalSubobjectCustomization::GetControlsWidget

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 239 · prototype

```
TSharedPtr<SWidget> SActorDetails::FInternalSubobjectCustomization::GetControlsWidget(TSharedRef<SSubobjectEditor> & InSubobjectEditor,const FSubobjectData &) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053058)

<a id="sym-1053044"></a>

## SActorDetails::FInternalSubobjectCustomization::OverrideDesiredVisibility

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 240 · prototype

```
bool SActorDetails::FInternalSubobjectCustomization::OverrideDesiredVisibility(const UE::Editor::FSubobjectEditorContext & Context,EVisibility & VisibilityOut) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053059)

<a id="sym-1053045"></a>

## SActorDetails::FInternalSubobjectCustomization::GetChildActorVisualizationMode

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 241 · prototype

```
EChildActorComponentTreeViewVisualizationMode SActorDetails::FInternalSubobjectCustomization::GetChildActorVisualizationMode() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053060)

<a id="sym-1053046"></a>

## SActorDetails::FInternalSubobjectCustomization::GetComponentTypeFilter

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 242 · prototype

```
TSubclassOf<UActorComponent> SActorDetails::FInternalSubobjectCustomization::GetComponentTypeFilter(TArrayView<UObject * > Context) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053061)

<a id="sym-1053047"></a>

## SActorDetails::FInternalSubobjectCustomization::FilterSubobjectData

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 243 · prototype

```
bool SActorDetails::FInternalSubobjectCustomization::FilterSubobjectData(TArray<FSubobjectDataHandle> & SubobjectData) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053062)

<a id="sym-1053048"></a>

## SActorDetails::FInternalSubobjectCustomization::SortSubobjectData

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 244 · prototype

```
bool SActorDetails::FInternalSubobjectCustomization::SortSubobjectData(TArray<FSubobjectDataHandle> & SubobjectData)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053063)

<a id="sym-1053049"></a>

## SActorDetails::FInternalSubobjectCustomization::SupportsTreeViewOverlay

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 245 · prototype

```
bool SActorDetails::FInternalSubobjectCustomization::SupportsTreeViewOverlay(const SSubobjectEditor & Editor) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053064)

<a id="sym-1053050"></a>

## SActorDetails::FInternalSubobjectCustomization::ConstructTreeViewOverlay

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 246 · prototype

```
TSharedRef<class SWidget> SActorDetails::FInternalSubobjectCustomization::ConstructTreeViewOverlay(TWeakPtr<class SSubobjectEditor> Editor) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053065)

<a id="sym-1053051"></a>

## SActorDetails::FInternalSubobjectCustomization::PrePotentialTargetChange

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 247 · prototype

```
void SActorDetails::FInternalSubobjectCustomization::PrePotentialTargetChange(SSubobjectEditor & SubobjectEditor)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053066)

<a id="sym-1053052"></a>

## SActorDetails::FInternalSubobjectCustomization::SelectDefaultSubobject

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 248 · prototype

```
bool SActorDetails::FInternalSubobjectCustomization::SelectDefaultSubobject(SSubobjectEditor & SubobjectEditor)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053067)

<a id="sym-1053053"></a>

## SActorDetails::FInternalSubobjectCustomization::HideAddComponentButton

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 257 · function

```
bool SActorDetails::FInternalSubobjectCustomization::HideAddComponentButton(TArrayView<UObject * > Context) const
```

Границы Ctags · строки 257–265

```
259 Если (const bool bParentHides = ParentCustomization && ParentCustomization->HideAddComponentButton(Context))
261   Возвращает bParentHides
264 Возвращает bHideAddComponentButton
```

<a id="sym-1053054"></a>

## SActorDetails::FInternalSubobjectCustomization::HideBlueprintButtons

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 267 · function

```
bool SActorDetails::FInternalSubobjectCustomization::HideBlueprintButtons(TArrayView<UObject * > Context) const
```

Границы Ctags · строки 267–275

```
269 Если (const bool bParentHides = ParentCustomization && ParentCustomization->HideBlueprintButtons(Context))
271   Возвращает bParentHides
274 Возвращает bHideBlueprintButton
```

<a id="sym-1053055"></a>

## SActorDetails::FInternalSubobjectCustomization::HideComponentsTree

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 277 · function

```
bool SActorDetails::FInternalSubobjectCustomization::HideComponentsTree(TArrayView<UObject * > Context) const
```

Границы Ctags · строки 277–285

```
279 Если (const bool bParentHides = ParentCustomization && ParentCustomization->HideComponentsTree(Context))
281   Возвращает bParentHides
284 Возвращает false
```

<a id="sym-1053056"></a>

## SActorDetails::FInternalSubobjectCustomization::HideComponentsFilterBox

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 287 · function

```
bool SActorDetails::FInternalSubobjectCustomization::HideComponentsFilterBox(TArrayView<UObject * > Context) const
```

Границы Ctags · строки 287–295

```
289 Если (const bool bParentHides = ParentCustomization && ParentCustomization->HideComponentsFilterBox(Context))
291   Возвращает bParentHides
294 Возвращает false
```

<a id="sym-1053057"></a>

## SActorDetails::FInternalSubobjectCustomization::GetIconBrush

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 297 · function

```
const FSlateBrush * SActorDetails::FInternalSubobjectCustomization::GetIconBrush(const FSubobjectData & SubobjectData) const
```

Границы Ctags · строки 297–305

```
299 Если (ParentCustomization)
301   Возвращает ParentCustomization->GetIconBrush(SubobjectData)
304 Возвращает ISCSEditorUICustomization::GetIconBrush(SubobjectData)
```

<a id="sym-1053058"></a>

## SActorDetails::FInternalSubobjectCustomization::GetControlsWidget

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 307 · function

```
TSharedPtr<SWidget> SActorDetails::FInternalSubobjectCustomization::GetControlsWidget(TSharedRef<SSubobjectEditor> & InSubobjectEditor,const FSubobjectData & SubobjectData) const
```

Границы Ctags · строки 307–315

```
309 Если (ParentCustomization)
311   Возвращает ParentCustomization->GetControlsWidget(InSubobjectEditor, SubobjectData)
314 Возвращает ISCSEditorUICustomization::GetControlsWidget(InSubobjectEditor, SubobjectData)
```

<a id="sym-1053059"></a>

## SActorDetails::FInternalSubobjectCustomization::OverrideDesiredVisibility

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 317 · function

```
bool SActorDetails::FInternalSubobjectCustomization::OverrideDesiredVisibility(const UE::Editor::FSubobjectEditorContext & Context,EVisibility & VisibilityOut) const
```

Границы Ctags · строки 317–327

```
319 Если (ParentCustomization)
321   Если (ParentCustomization->OverrideDesiredVisibility(Context, VisibilityOut))
323     Возвращает true
326 Возвращает ISCSEditorUICustomization::OverrideDesiredVisibility(Context, VisibilityOut)
```

<a id="sym-1053060"></a>

## SActorDetails::FInternalSubobjectCustomization::GetChildActorVisualizationMode

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 329 · function

```
EChildActorComponentTreeViewVisualizationMode SActorDetails::FInternalSubobjectCustomization::GetChildActorVisualizationMode() const
```

Границы Ctags · строки 329–337

```
331 Если (ParentCustomization)
333   Возвращает ParentCustomization->GetChildActorVisualizationMode()
336 Возвращает EChildActorComponentTreeViewVisualizationMode::UseDefault
```

<a id="sym-1053061"></a>

## SActorDetails::FInternalSubobjectCustomization::GetComponentTypeFilter

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 339 · function

```
TSubclassOf<UActorComponent> SActorDetails::FInternalSubobjectCustomization::GetComponentTypeFilter(TArrayView<UObject * > Context) const
```

Границы Ctags · строки 339–347

```
341 Если (ParentCustomization)
343   Возвращает ParentCustomization->GetComponentTypeFilter(Context)
346 Возвращает nullptr
```

<a id="sym-1053062"></a>

## SActorDetails::FInternalSubobjectCustomization::FilterSubobjectData

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 349 · function

```
bool SActorDetails::FInternalSubobjectCustomization::FilterSubobjectData(TArray<FSubobjectDataHandle> & SubobjectData) const
```

Границы Ctags · строки 349–356

```
351 Если (ParentCustomization)
353   Возвращает ParentCustomization->FilterSubobjectData(SubobjectData)
355 Возвращает false
```

<a id="sym-1053063"></a>

## SActorDetails::FInternalSubobjectCustomization::SortSubobjectData

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 358 · function

```
bool SActorDetails::FInternalSubobjectCustomization::SortSubobjectData(TArray<FSubobjectDataHandle> & SubobjectData)
```

Границы Ctags · строки 358–365

```
360 Если (ParentCustomization)
362   Возвращает ParentCustomization->SortSubobjectData(SubobjectData)
364 Возвращает false
```

<a id="sym-1053064"></a>

## SActorDetails::FInternalSubobjectCustomization::SupportsTreeViewOverlay

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 367 · function

```
bool SActorDetails::FInternalSubobjectCustomization::SupportsTreeViewOverlay(const SSubobjectEditor & Editor) const
```

Границы Ctags · строки 367–374

```
369 Если (ParentCustomization)
371   Возвращает ParentCustomization->SupportsTreeViewOverlay(Editor)
373 Возвращает false
```

<a id="sym-1053065"></a>

## SActorDetails::FInternalSubobjectCustomization::ConstructTreeViewOverlay

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 376 · function

```
TSharedRef<SWidget> SActorDetails::FInternalSubobjectCustomization::ConstructTreeViewOverlay(TWeakPtr<SSubobjectEditor> Editor) const
```

Границы Ctags · строки 376–383

```
378 Если (ParentCustomization)
380   Возвращает ParentCustomization->ConstructTreeViewOverlay(Editor)
382 Возвращает SNullWidget::NullWidget
```

<a id="sym-1053066"></a>

## SActorDetails::FInternalSubobjectCustomization::PrePotentialTargetChange

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 385 · function

```
void SActorDetails::FInternalSubobjectCustomization::PrePotentialTargetChange(SSubobjectEditor & InSubobjectEditor)
```

Границы Ctags · строки 385–392

```
387 Если (ParentCustomization)
389   Вызывает ParentCustomization->PrePotentialTargetChange(InSubobjectEditor)
391 Вызывает ISCSEditorUICustomization::PrePotentialTargetChange(InSubobjectEditor)
```

<a id="sym-1053067"></a>

## SActorDetails::FInternalSubobjectCustomization::SelectDefaultSubobject

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 394 · function

```
bool SActorDetails::FInternalSubobjectCustomization::SelectDefaultSubobject(SSubobjectEditor & InSubobjectEditor)
```

Границы Ctags · строки 394–401

```
396 Если (ParentCustomization)
398   Возвращает ParentCustomization->SelectDefaultSubobject(InSubobjectEditor)
400 Возвращает ISCSEditorUICustomization::SelectDefaultSubobject(InSubobjectEditor)
```

<a id="sym-1053068"></a>

## SActorDetails::FInternalSubobjectCustomization::FInternalSubobjectCustomization

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 403 · function

```
SActorDetails::FInternalSubobjectCustomization::FInternalSubobjectCustomization(TSharedPtr<FActorDetailsSCSEditorUICustomization> & InParentCustomization)
```

Границы Ctags · строки 403–407

```
406 Пустое тело функции.
```

<a id="sym-1053069"></a>

## SActorDetails::FInternalSubobjectCustomization::SetHideAddComponentButton

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 409 · function

```
void SActorDetails::FInternalSubobjectCustomization::SetHideAddComponentButton(bool bShouldHide)
```

Выполняет присваивание bHideAddComponentButton из bShouldHide. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 409–412

```
411 Записывает в bHideAddComponentButton значение bShouldHide
```

<a id="sym-1053070"></a>

## SActorDetails::FInternalSubobjectCustomization::SetHideBlueprintButton

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 414 · function

```
void SActorDetails::FInternalSubobjectCustomization::SetHideBlueprintButton(bool bShouldHide)
```

Выполняет присваивание bHideBlueprintButton из bShouldHide. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 414–417

```
416 Записывает в bHideBlueprintButton значение bShouldHide
```

<a id="sym-1053071"></a>

## SActorDetails::Construct

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 429 · function

```
void SActorDetails::Construct(const FArguments & InArgs,UTypedElementSelectionSet * InSelectionSet,const FName TabIdentifier,TSharedPtr<FUICommandList> InCommandList,TSharedPtr<FTabManager> InTabManager,TWeakPtr<FActorDetailsSCSEditorUICustomization> InLevelEditorSubobjectEditorCustomization)
```

AST · строки 429–634

```
437 Записывает в SelectionSet значение InSelectionSet
438 Вызывает checkf(SelectionSet, TEXT("SActorDetails must be constructed with a valid selection set!"))
440 Вызывает FCoreUObjectDelegates::OnObjectsReinstanced.AddRaw(this, &SActorDetails::OnObjectsReinstanced)
441 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &SActorDetails::OnObjectPropertyChanged)
443 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
444 Вызывает LevelEditor.OnComponentsEdited().AddRaw(this, &SActorDetails::OnComponentsEditedInWorld)
446 Объявляет — FDetailsViewArgs DetailsViewArgs;
447 Записывает в DetailsViewArgs.bUpdatesFromSelection значение true
448 Записывает в DetailsViewArgs.bLockable значение true
449 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение true
450 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ObjectsUseNameArea | FDetailsViewArgs::ComponentsAndActorsUseNameArea
451 Записывает в DetailsViewArgs.NotifyHook значение GUnrealEd
452 Записывает в DetailsViewArgs.ViewIdentifier значение TabIdentifier
453 Записывает в DetailsViewArgs.bCustomNameAreaLocation значение true
454 Записывает в DetailsViewArgs.bCustomFilterAreaLocation значение true
455 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
456 Записывает в DetailsViewArgs.HostCommandList значение InCommandList
457 Записывает в DetailsViewArgs.HostTabManager значение InTabManager
458 Записывает в DetailsViewArgs.bShowSectionSelector значение true
459 Записывает в DetailsViewArgs.RightColumnMinWidth значение 44.0f
461 Объявляет — FPropertyEditorModule& PropPlugin = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
462 Записывает в DetailsView значение PropPlugin.CreateDetailView(DetailsViewArgs)
464 Объявляет — auto IsPropertyVisible = [](const FPropertyAndParent& PropertyAndParent) { // For details views in the level editor all properties are the instanced versions if(PropertyAndParent.Property.HasAllPropertyFlags(CPF_DisableEditOnInstance)) { return false; } return true; };
475 Вызывает DetailsView->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateLambda(IsPropertyVisible))
476 Вызывает DetailsView->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateSP(this, &SActorDetails::IsPropertyReadOnly))
477 Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateSP(this, &SActorDetails::IsPropertyEditingEnabled))
480 Вызывает DetailsView->SetGenericLayoutDetailsDelegate(FOnGetDetailCustomizationInstance::CreateStatic(&FLevelEditorGenericDetails::MakeInstance))
482 Вызывает GEditor->RegisterForUndo(this)
484 Записывает в ComponentsBox значение SNew(SBox) .Padding(FMargin(2.0f, 0.0f, 2.0f, 0.0f)) .Visibility(this, &SActorDetails::GetComponentEditorVisibility)
488 Вызывает FModuleManager::LoadModuleChecked<FSubobjectEditorModule>("SubobjectEditor")
490 Записывает в LevelEditorSubobjectEditorCustomization значение InLevelEditorSubobjectEditorCustomization.Pin()
492 Объявляет — TSharedPtr<ISCSEditorUICustomization> SubobjectEditorCustomization = nullptr;
493 Если (ActorDetails::bCVarDisableComponentEditorButtonsAreaOnMultiSelect)
495   Записывает в SubobjectEditorCustomization значение LevelEditorSubobjectEditorCustomization
497 Иначе
499   Записывает в InternalSubobjectEditorCustomization значение MakeShared<FInternalSubobjectCustomization>(LevelEditorSubobjectEditorCustomization)
500   Записывает в SubobjectEditorCustomization значение InternalSubobjectEditorCustomization
503 Записывает в SubobjectEditor значение SNew(SSubobjectInstanceEditor) .ObjectContext(this, &SActorDetails::GetObjectContext) .AllowEditing(this, &SActorDetails::GetAllowComponentTreeEditing) .OnSelectionUpdated(this, &SActorDetails::OnSubobjectEditorTreeViewSelectionChanged) .OnItemDoubleClicked(this, &SActorDetails::OnSubobjectEditorTreeViewItemDoubleClicked) .SCSEditorUICustomization(SubobjectEditorCustomization)
510 Вызывает SubobjectEditor->SetSelectionSet(SelectionSet)
512 Вызывает ComponentsBox->SetContent(SubobjectEditor.ToSharedRef())
514 Объявляет — TSharedRef<SWidget> SubobjectEditorButtonBox = SubobjectEditor->GetToolButtonsBox().ToSharedRef();
516 Если (ActorDetails::bCVarDisableComponentEditorButtonsAreaOnMultiSelect)
518   Вызывает SubobjectEditorButtonBox->SetVisibility(MakeAttributeSP(this, &SActorDetails::GetComponentEditorButtonsVisibility))
521 Объявляет — TFunction<TArray<TTypedElement<ITypedElementDetailsInterface>>()> GetDetailsHandles = [this]() { TArray<TTypedElement<ITypedElementDetailsInterface>> DetailsElements; // Regenerate the details handles if (bHasSelectionOverride) { UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance(); DetailsElements.Reserve(SelectionOverrideActors.Num()); for (AActor* Actor : SelectionOverrideActors) { if (FTypedElementHandle ActorElementHandle = UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor)) { if (TTypedElement<ITypedElementDetailsInterface> ActorDetailsHandle = Registry->GetElement<ITypedElementDetailsInterface>(ActorElementHandle)) { // Check if the actor element does to provide a details object if (TUniquePtr<ITypedElementDetailsObject> ElementDetailsObject = ActorDetailsHandle.GetDetailsObject()) { DetailsElements.Add(ActorDetailsHandle); } } } } } else { DetailsElements.Reserve(SelectionSet->GetNumSelectedElements()); SelectionSet->ForEachSelectedElement<ITypedElementDetailsInterface>([&DetailsElements](const TTypedElement<ITypedElementDetailsInterface>& InDetailsElement) { // Check if the element does to provide a details object if (TUniquePtr<ITypedElementDetailsObject> ElementDetailsObject = InDetailsElement.GetDetailsObject()) { DetailsElements.Add(InDetailsElement); } return true; }); } return DetailsElements; };
564 Объявляет — TSharedRef<SWidget> ButtonBox = SAssignNew(ElementSelectionDetailsButtons, UE::LevelEditor::Private::SElementSelectionDetailsButtons, SubobjectEditorButtonBox, MoveTemp(GetDetailsHandles));
565 Вызывает DetailsView->SetNameAreaCustomContent(ButtonBox)
567 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(10.f, 4.f, 0.f, 0.f) .AutoHeight() [ DetailsView->GetNameAreaWidget().ToSharedRef() ] +SVerticalBox::Slot() [ SAssignNew(DetailsSplitter, SSplitter) .MinimumSlotHeight(80.0f) .Orientation(Orient_Vertical) .Style(FAppStyle::Get(), "SplitterDark") .PhysicalSplitterHandleSize(2.0f) + SSplitter::Slot() [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() .Padding( FMargin(0.f,0.f,0.f,1.f) ) [ SNew(SActorDetailsUneditableComponentWarning) .Visibility(this, &SActorDetails::GetUCSComponentWarningVisibility) .WarningText(NSLOCTEXT("SActorDetails", "BlueprintUCSComponentWarning", "Components created by the User Construction Script can only be edited in the <a id=\"HyperlinkDecorator\" style=\"DetailsView.BPMessageHyperlinkStyle\">Blueprint</>")) .OnHyperlinkClicked(this, &SActorDetails::OnBlueprintedComponentWarningHyperlinkClicked) ] +SVerticalBox::Slot() .AutoHeight() .Padding( FMargin(0.f,0.f,0.f,1.f) ) [ SNew(SActorDetailsUneditableComponentWarning) .Visibility(this, &SActorDetails::GetInheritedBlueprintComponentWarningVisibility) .WarningText(NSLOCTEXT("SActorDetails", "BlueprintUneditableInheritedComponentWarning", "Components flagged as not editable when inherited must be edited in the <a id=\"HyperlinkDecorator\" style=\"DetailsView.BPMessageHyperlinkStyle\">Blueprint</>")) .OnHyperlinkClicked(this, &SActorDetails::OnBlueprintedComponentWarningHyperlinkClicked) ] +SVerticalBox::Slot() .AutoHeight() .Padding( FMargin(0.f,0.f,0.f,1.f) ) [ SNew(SActorDetailsUneditableComponentWarning) .Visibility(this, &SActorDetails::GetNativeComponentWarningVisibility) .WarningText(NSLOCTEXT("SActorDetails", "UneditableNativeComponentWarning", "Native components are editable when declared as a FProperty in <a id=\"HyperlinkDecorator\" style=\"DetailsView.BPMessageHyperlinkStyle\">C++</>")) .OnHyperlinkClicked(this, &SActorDetails::OnNativeComponentWarningHyperlinkClicked) ] + SVerticalBox::Slot() .AutoHeight() [ DetailsView->GetFilterAreaWidget().ToSharedRef() ] + SVerticalBox::Slot() [ DetailsView.ToSharedRef() ] ] ] ]
626 Операция — DetailsSplitter->AddSlot(0) .Value(.2f) [ ComponentsBox.ToSharedRef() ]
633 Вызывает RefreshSelection(/*bForceRefresh*/true)
```

<a id="sym-1053072"></a>

## SActorDetails::Construct::__anon217246f60102

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 465 · function

```
SActorDetails::Construct::__anon217246f60102(const FPropertyAndParent& PropertyAndParent)
```

Лямбда AST · строки 465–473

```
464 Захват лямбды — []
467 Если (PropertyAndParent.Property.HasAllPropertyFlags(CPF_DisableEditOnInstance))
469   Возвращает false
472 Возвращает true
```

<a id="sym-1053073"></a>

## SActorDetails::Construct::__anon217246f60202

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 522 · function

```
SActorDetails::Construct::__anon217246f60202()
```

Лямбда AST · строки 522–561

```
521 Захват лямбды — [this]
523 Объявляет — TArray<TTypedElement<ITypedElementDetailsInterface>> DetailsElements;
526 Если (bHasSelectionOverride)
528   Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
529   Вызывает DetailsElements.Reserve(SelectionOverrideActors.Num())
531   Перебор — for (AActor* Actor : SelectionOverrideActors)
533     Если (FTypedElementHandle ActorElementHandle = UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor))
535       Если (TTypedElement<ITypedElementDetailsInterface> ActorDetailsHandle = Registry->GetElement<ITypedElementDetailsInterface>(ActorElementHandle))
538         Если (TUniquePtr<ITypedElementDetailsObject> ElementDetailsObject = ActorDetailsHandle.GetDetailsObject())
540           Вызывает DetailsElements.Add(ActorDetailsHandle)
546 Иначе
548   Вызывает DetailsElements.Reserve(SelectionSet->GetNumSelectedElements())
549   Вызывает SelectionSet->ForEachSelectedElement<ITypedElementDetailsInterface>([&DetailsElements](const TTypedElement<ITypedElementDetailsInterface>& InDetailsElement) { // Check if the element does to provide a details object if (TUniquePtr<ITypedElementDetailsObject> ElementDetailsObject = InDetailsElement.GetDetailsObject()) { DetailsElements.Add(InDetailsElement); } return true; })
560 Возвращает DetailsElements
```

<a id="sym-1053074"></a>

## SActorDetails::Construct::__anon217246f60202::__anon217246f60302

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 550 · function

```
SActorDetails::Construct::__anon217246f60202::__anon217246f60302(const TTypedElement<ITypedElementDetailsInterface>& InDetailsElement)
```

Лямбда AST · строки 550–557

```
549 Захват лямбды — [&DetailsElements]
552 Если (TUniquePtr<ITypedElementDetailsObject> ElementDetailsObject = InDetailsElement.GetDetailsObject())
554   Вызывает DetailsElements.Add(InDetailsElement)
556 Возвращает true
```

<a id="sym-1053075"></a>

## SActorDetails::~SActorDetails

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 636 · function

```
SActorDetails::~SActorDetails()
```

AST · строки 636–653

```
638 Если (GEditor)
640   Вызывает GEditor->UnregisterForUndo(this)
643 Вызывает FCoreUObjectDelegates::OnObjectsReinstanced.RemoveAll(this)
644 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
646 Вызывает RemoveBPComponentCompileEventDelegate()
648 Объявляет — FLevelEditorModule* LevelEditor = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor");
649 Если (LevelEditor != nullptr)
651   Вызывает LevelEditor->OnComponentsEdited().RemoveAll(this)
```

<a id="sym-1053076"></a>

## SActorDetails::IsObservingSelectionSet

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 655 · function

```
bool SActorDetails::IsObservingSelectionSet(const UTypedElementSelectionSet * InSelectionSet) const
```

Результат определяет оператор == для левого операнда SelectionSet и правого операнда InSelectionSet.

AST · строки 655–658

```
657 Возвращает SelectionSet == InSelectionSet
```

<a id="sym-1053077"></a>

## SActorDetails::RefreshSelection

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 660 · function

```
void SActorDetails::RefreshSelection(const bool bForceRefresh)
```

AST · строки 660–679

```
662 Если (bSelectionGuard)
664   Завершает вызов без значения
667 Объявляет — TArray<TTypedElement<ITypedElementDetailsInterface>> DetailsElements;
668 Вызывает DetailsElements.Reserve(SelectionSet->GetNumSelectedElements())
669 Вызывает SelectionSet->ForEachSelectedElement<ITypedElementDetailsInterface>([&DetailsElements](const TTypedElement<ITypedElementDetailsInterface>& InDetailsElement) { DetailsElements.Add(InDetailsElement); return true; })
675 Записывает в bHasSelectionOverride значение false
676 Вызывает SelectionOverrideActors.Reset()
678 Вызывает RefreshTopLevelElements(DetailsElements, bForceRefresh, /*bOverrideLock*/false)
```

<a id="sym-1053078"></a>

## SActorDetails::RefreshSelection::__anon217246f60402

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 670 · function

```
SActorDetails::RefreshSelection::__anon217246f60402(const TTypedElement<ITypedElementDetailsInterface>& InDetailsElement)
```

Лямбда AST · строки 670–673

```
669 Захват лямбды — [&DetailsElements]
671 Вызывает DetailsElements.Add(InDetailsElement)
672 Возвращает true
```

<a id="sym-1053079"></a>

## SActorDetails::OverrideSelection

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 681 · function

```
void SActorDetails::OverrideSelection(const TArray<AActor * > & InActors,const bool bForceRefresh)
```

AST · строки 681–702

```
683 Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
685 Объявляет — TArray<TTypedElement<ITypedElementDetailsInterface>> DetailsElements;
686 Вызывает DetailsElements.Reserve(InActors.Num())
687 Перебор — for (AActor* Actor : InActors)
689   Если (FTypedElementHandle ActorElementHandle = UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor))
691     Если (TTypedElement<ITypedElementDetailsInterface> ActorDetailsHandle = Registry->GetElement<ITypedElementDetailsInterface>(ActorElementHandle))
693       Вызывает DetailsElements.Add(MoveTemp(ActorDetailsHandle))
698 Записывает в bHasSelectionOverride значение true
699 Записывает в SelectionOverrideActors значение InActors
701 Вызывает RefreshTopLevelElements(DetailsElements, bForceRefresh, /*bOverrideLock*/false)
```

<a id="sym-1053080"></a>

## SActorDetails::RefreshTopLevelElements

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 704 · function

```
void SActorDetails::RefreshTopLevelElements(TArrayView<const TTypedElement<ITypedElementDetailsInterface>> InDetailsElements,const bool bForceRefresh,const bool bOverrideLock)
```

AST · строки 704–755

```
707 Если (DetailsView->IsLocked() && !bOverrideLock)
709   Завершает вызов без значения
713 Вызывает TopLevelElements.Reset(InDetailsElements.Num())
714 Перебор — for (const TTypedElement<ITypedElementDetailsInterface>& DetailsElement : InDetailsElements)
716   Если (DetailsElement.IsTopLevelElement())
718     Если (TUniquePtr<ITypedElementDetailsObject> ElementDetailsObject = DetailsElement.GetDetailsObject())
720       Вызывает TopLevelElements.Add(MoveTemp(ElementDetailsObject))
725 Если (InternalSubobjectEditorCustomization)
727   Объявляет — const bool bHideButtons = TopLevelElements.Num() != 1;
728   Вызывает InternalSubobjectEditorCustomization->SetHideAddComponentButton(bHideButtons)
729   Вызывает InternalSubobjectEditorCustomization->SetHideBlueprintButton(bHideButtons)
733 Вызывает SetElementDetailsObjects(TopLevelElements, bForceRefresh, bOverrideLock, &InDetailsElements)
738 Объявляет — TGuardValue<bool> SelectionGuard(bSelectionGuard, true);
739 Вызывает SubobjectEditor->PrePotentialTargetChange()
741 Вызывает SubobjectEditor->UpdateTree()
743 Вызывает UpdateComponentTreeFromEditorSelection()
747 Если (TSharedPtr<FTabManager> TabManager = DetailsView->GetHostTabManager())
749   Объявляет — TSharedPtr<SDockTab> Tab = TabManager->FindExistingLiveTab(DetailsView->GetIdentifier());
750   Если (Tab.IsValid() && !Tab->IsForeground())
752     Вызывает Tab->FlashTab()
```

<a id="sym-1053081"></a>

## SActorDetails::RefreshSubobjectTreeElements

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 757 · function

```
void SActorDetails::RefreshSubobjectTreeElements(TArrayView<const FSubobjectEditorTreeNodePtrType> InSelectedNodes,const bool bForceRefresh,const bool bOverrideLock)
```

AST · строки 757–861

```
760 Если (DetailsView->IsLocked() && !bOverrideLock)
762   Завершает вызов без значения
766 Объявляет — TArray<FTypedElementHandle> Components;
767 Если (const AActor* Actor = GetActorContext())
769   Перебор — for (const FSubobjectEditorTreeNodePtrType& SelectedNode : InSelectedNodes)
771     Если (SelectedNode)
773       Если (const FSubobjectData* Data = SelectedNode->GetDataSource())
775         Если (Data->IsRootActor())
778           Вызывает Components.Reset()
779           Выходит из ближайшего цикла или switch — break;
782         Если (Data->IsComponent())
784           Если (const UActorComponent* Component = Data->FindComponentInstanceInActor(Actor))
786             Если (FTypedElementHandle ComponentElementHandle = UEngineElementsLibrary::AcquireEditorComponentElementHandle(Component))
788               Вызывает Components.Add(ComponentElementHandle)
796 Иначе
798   Объявляет — using namespace UE::Editor::DataStorage;
799   Объявляет — const ICoreProvider* CoreProvider = GetDataStorageFeature<ICoreProvider>(StorageFeatureName);
800   Перебор — for (const FSubobjectEditorTreeNodePtrType& SelectedNode : InSelectedNodes)
802     Если (SelectedNode)
804       Если (const FSubobjectData* Data = SelectedNode->GetDataSource())
806         Если (Data->IsRootActor())
809           Вызывает Components.Reset()
810           Выходит из ближайшего цикла или switch — break;
813         Если (Data->IsComponent())
815           Объявляет — const FSubobjectDataSubsystemContextData_TedsRow* TedsRowAdapter = Data->GetContextData().GetPtr<FSubobjectDataSubsystemContextData_TedsRow>();
816           Если (TedsRowAdapter)
818             Объявляет — RowHandle ComponentRowHandle = TedsRowAdapter->GetRow();
820             Если (const FSubobjectDataSubsystemRowReferenceCollection* Collection = CoreProvider->GetColumn<FSubobjectDataSubsystemRowReferenceCollection>(ComponentRowHandle))
822               Перебор — for (UE::Editor::DataStorage::RowHandle Row : Collection->Rows)
824                 Если (const Compatibility::FTypedElementColumn* TypedElementColumn = CoreProvider->GetColumn<UE::Editor::DataStorage::Compatibility::FTypedElementColumn>(Row))
826                   Вызывает Components.Add(TypedElementColumn->Handle)
838 Вызывает SubobjectTreeElements.Reset(Components.Num())
839 Если (Components.Num() > 0)
841   Объявляет — UTypedElementRegistry* Registry = UTypedElementRegistry::GetInstance();
842   Перебор — for (const FTypedElementHandle& ComponentElementHandle : Components)
844     Если (TTypedElement<ITypedElementDetailsInterface> ComponentDetailsHandle = Registry->GetElement<ITypedElementDetailsInterface>(ComponentElementHandle))
846       Если (TUniquePtr<ITypedElementDetailsObject> ElementDetailsObject = ComponentDetailsHandle.GetDetailsObject())
848         Вызывает SubobjectTreeElements.Add(MoveTemp(ElementDetailsObject))
854   Вызывает SetElementDetailsObjects(SubobjectTreeElements, bForceRefresh, bOverrideLock)
856 Иначе
859   Вызывает SetElementDetailsObjects(TopLevelElements, bForceRefresh, bOverrideLock)
```

<a id="sym-1053082"></a>

## SActorDetails::SetElementDetailsObjects

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 863 · function

```
void SActorDetails::SetElementDetailsObjects(TArrayView<const TUniquePtr<ITypedElementDetailsObject>> InElementDetailsObjects,const bool bForceRefresh,const bool bOverrideLock,TArrayView<const TTypedElement<ITypedElementDetailsInterface>> * InDetailsElementsPtr)
```

AST · строки 863–876

```
865 Объявляет — TArray<UObject*> DetailsObjects;
866 Вызывает DetailsObjects.Reserve(InElementDetailsObjects.Num())
867 Перебор — for (const TUniquePtr<ITypedElementDetailsObject>& ElementDetailsObject : InElementDetailsObjects)
869   Если (UObject* DetailsObject = ElementDetailsObject->GetObject())
871     Вызывает DetailsObjects.Add(DetailsObject)
874 Вызывает DetailsView->SetObjects(DetailsObjects, bForceRefresh, bOverrideLock)
875 Вызывает ElementSelectionDetailsButtons->UpdateSelection(InDetailsElementsPtr)
```

<a id="sym-1053083"></a>

## SActorDetails::PostUndo

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 878 · function

```
void SActorDetails::PostUndo(bool bSuccess)
```

AST · строки 878–886

```
881 Объявляет — TGuardValue<bool> SelectionGuard(bSelectionGuard, true);
884 Вызывает SubobjectEditor->UpdateTree()
885 Вызывает UpdateComponentTreeFromEditorSelection()
```

<a id="sym-1053084"></a>

## SActorDetails::PostRedo

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 888 · function

```
void SActorDetails::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 888–891

```
890 Вызывает PostUndo(bSuccess)
```

<a id="sym-1053085"></a>

## SActorDetails::AddReferencedObjects

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 893 · function

```
void SActorDetails::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 893–899

```
895 Перебор — for (const TUniquePtr<ITypedElementDetailsObject>& TopLevelElement : TopLevelElements)
897   Вызывает TopLevelElement->AddReferencedObjects(Collector)
```

<a id="sym-1053086"></a>

## SActorDetails::GetReferencerName

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 901 · function

```
FString SActorDetails::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SActorDetails". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 901–904

```
903 Возвращает TEXT("SActorDetails")
```

<a id="sym-1053087"></a>

## SActorDetails::SetActorDetailsRootCustomization

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 906 · function

```
void SActorDetails::SetActorDetailsRootCustomization(TSharedPtr<FDetailsViewObjectFilter> InActorDetailsObjectFilter,TSharedPtr<IDetailRootObjectCustomization> ActorDetailsRootCustomization)
```

AST · строки 906–916

```
908 Если (InActorDetailsObjectFilter.IsValid())
910   Записывает в DisplayManager значение InActorDetailsObjectFilter->GetDisplayManager()
913 Вызывает DetailsView->SetObjectFilter(InActorDetailsObjectFilter)
914 Вызывает DetailsView->SetRootObjectCustomizationInstance(ActorDetailsRootCustomization)
915 Вызывает DetailsView->ForceRefresh()
```

<a id="sym-1053088"></a>

## SActorDetails::OnComponentsEditedInWorld

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 918 · function

```
void SActorDetails::OnComponentsEditedInWorld()
```

AST · строки 918–932

```
920 Если (AActor* Actor = GetActorContext())
922   Если (SelectionSet->IsElementSelected(UEngineElementsLibrary::AcquireEditorActorElementHandle(Actor), FTypedElementIsSelectedOptions()))
925     Объявляет — TGuardValue<bool> SelectionGuard(bSelectionGuard, true);
928     Вызывает SubobjectEditor->UpdateTree()
929     Вызывает DetailsView->ForceRefresh()
```

<a id="sym-1053089"></a>

## SActorDetails::GetAllowComponentTreeEditing

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 934 · function

```
bool SActorDetails::GetAllowComponentTreeEditing() const
```

Результат определяет оператор == для левого операнда GEditor->PlayWorld и правого операнда nullptr.

AST · строки 934–937

```
936 Возвращает GEditor->PlayWorld == nullptr
```

<a id="sym-1053090"></a>

## SActorDetails::GetActorContext

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 939 · function

```
AActor * SActorDetails::GetActorContext() const
```

AST · строки 939–944

```
941 Возвращает TopLevelElements.Num() == 1 ? Cast<AActor>(TopLevelElements[0]->GetObject()) : nullptr
```

<a id="sym-1053091"></a>

## SActorDetails::GetObjectContext

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 946 · function

```
UObject * SActorDetails::GetObjectContext() const
```

AST · строки 946–951

```
948 Возвращает TopLevelElements.Num() == 1 ? TopLevelElements[0]->GetObject() : nullptr
```

<a id="sym-1053092"></a>

## SActorDetails::OnSubobjectEditorTreeViewSelectionChanged

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 953 · function

```
void SActorDetails::OnSubobjectEditorTreeViewSelectionChanged(const TArray<FSubobjectEditorTreeNodePtrType> & SelectedNodes)
```

AST · строки 953–1044

```
955 Если (bSelectionGuard)
958   Завершает вызов без значения
961 Если (SelectedNodes.Num() == 0)
964   Завершает вызов без значения
967 Если (AActor* ActorContext = GetActorContext())
969   Если (SelectedNodes.Num() > 1 && SelectedBPComponentBlueprint.IsValid())
972     Вызывает RemoveBPComponentCompileEventDelegate()
974   Иначе
974     Если (SelectedNodes.Num() == 1 && SelectedNodes[0]->IsComponentNode())
977       Объявляет — FSubobjectData* SelectedData = SelectedNodes[0]->GetDataSource();
978       Если (UActorComponent* Component = const_cast<UActorComponent*>(SelectedData->FindComponentInstanceInActor(ActorContext)))
980         Если (UBlueprintGeneratedClass* ComponentBPGC = Cast<UBlueprintGeneratedClass>(Component->GetClass()))
982           Если (UBlueprint* ComponentBlueprint = Cast<UBlueprint>(ComponentBPGC->ClassGeneratedBy))
984             Вызывает AddBPComponentCompileEventDelegate(ComponentBlueprint)
991   Если (!DetailsView->IsLocked())
993     Объявляет — TArray<FTypedElementHandle> NewEditorSelection;
994     Вызывает NewEditorSelection.Add(UEngineElementsLibrary::AcquireEditorActorElementHandle(ActorContext))
996     Перебор — for (const FSubobjectEditorTreeNodePtrType& SelectedNode : SelectedNodes)
998       Если (SelectedNode)
1000         Если (FSubobjectData* Data = SelectedNode->GetDataSource())
1002           Если (Data->IsRootActor())
1005             Вызывает NewEditorSelection.Reset()
1006             Вызывает NewEditorSelection.Add(UEngineElementsLibrary::AcquireEditorActorElementHandle(ActorContext))
1007             Выходит из ближайшего цикла или switch — break;
1010           Если (Data->IsComponent())
1012             Если (const UActorComponent* Component = Data->FindComponentInstanceInActor(ActorContext))
1014               Вызывает NewEditorSelection.Add(UEngineElementsLibrary::AcquireEditorComponentElementHandle(Component))
1022     Объявляет — const bool bShouldActuallyTransact = !GIsTransacting;
1023     Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "ClickingOnComponentInTree", "Clicking on Component (tree view)"), bShouldActuallyTransact);
1026     Объявляет — TGuardValue<bool> SelectionGuard(bSelectionGuard, true);
1029     Если (GUnrealEd && GUnrealEd->ComponentVisManager.IsActive())
1031       Вызывает GUnrealEd->ComponentVisManager.ClearActiveComponentVis()
1034     Вызывает SelectionSet->SetSelection(NewEditorSelection, FTypedElementSelectionOptions())
1035     Вызывает SelectionSet->NotifyPendingChanges()
1038   Вызывает RefreshSubobjectTreeElements(SelectedNodes, /*bForceRefresh*/false, DetailsView->IsLocked())
1040 Иначе
1040   Если (!TopLevelElements.IsEmpty())
1042     Вызывает RefreshSubobjectTreeElements(SelectedNodes, /*bForceRefresh*/false, DetailsView->IsLocked())
```

<a id="sym-1053093"></a>

## SActorDetails::OnSubobjectEditorTreeViewItemDoubleClicked

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 1046 · function

```
void SActorDetails::OnSubobjectEditorTreeViewItemDoubleClicked(const FSubobjectEditorTreeNodePtrType ClickedNode)
```

AST · строки 1046–1056

```
1048 Если (ClickedNode && ClickedNode->IsComponentNode())
1050   Если (const USceneComponent* SceneComponent = Cast<USceneComponent>(ClickedNode->GetComponentTemplate()))
1052     Объявляет — const bool bActiveViewportOnly = false;
1053     Вызывает GEditor->MoveViewportCamerasToComponent(SceneComponent, bActiveViewportOnly)
```

<a id="sym-1053094"></a>

## SActorDetails::UpdateComponentTreeFromEditorSelection

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 1058 · function

```
void SActorDetails::UpdateComponentTreeFromEditorSelection()
```

AST · строки 1058–1093

```
1060 Если (DetailsView->IsLocked())
1062   Завершает вызов без значения
1066 Объявляет — TGuardValue<bool> SelectionGuard(bSelectionGuard, true);
1068 Объявляет — TSharedPtr<SSubobjectEditorDragDropTree> TreeWidget = SubobjectEditor->GetDragDropTree();
1071 Вызывает SubobjectEditor->ClearSelection()
1072 Вызывает SelectionSet->ForEachSelectedObject<UActorComponent>([this, &TreeWidget](UActorComponent* InComponent) { FSubobjectEditorTreeNodePtrType TreeNode = SubobjectEditor->FindSlateNodeForObject(InComponent, false); if (TreeNode && TreeNode->GetComponentTemplate()) { TreeWidget->RequestScrollIntoView(TreeNode); TreeWidget->SetItemSelection(TreeNode, true); check(InComponent == TreeNode->GetComponentTemplate() || InComponent->GetArchetype() == TreeNode->GetComponentTemplate()); } return true; })
1084 Объявляет — TArray<FSubobjectEditorTreeNodePtrType> SelectedNodes = SubobjectEditor->GetSelectedNodes();
1085 Если (SelectedNodes.Num() == 0)
1087   Вызывает SubobjectEditor->SelectDefaultSubobject()
1088   Записывает в SelectedNodes значение SubobjectEditor->GetSelectedNodes()
1092 Вызывает RefreshSubobjectTreeElements(SelectedNodes, bSelectedComponentRecompiled, /*bOverrideLock*/false)
```

<a id="sym-1053095"></a>

## SActorDetails::UpdateComponentTreeFromEditorSelection::__anon217246f60502

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 1073 · function

```
SActorDetails::UpdateComponentTreeFromEditorSelection::__anon217246f60502(UActorComponent* InComponent)
```

Лямбда AST · строки 1073–1082

```
1072 Захват лямбды — [this, &TreeWidget]
1074 Объявляет — FSubobjectEditorTreeNodePtrType TreeNode = SubobjectEditor->FindSlateNodeForObject(InComponent, false);
1075 Если (TreeNode && TreeNode->GetComponentTemplate())
1077   Вызывает TreeWidget->RequestScrollIntoView(TreeNode)
1078   Вызывает TreeWidget->SetItemSelection(TreeNode, true)
1079   Вызывает check(InComponent == TreeNode->GetComponentTemplate() || InComponent->GetArchetype() == TreeNode->GetComponentTemplate())
1081 Возвращает true
```

<a id="sym-1053096"></a>

## SActorDetails::IsPropertyReadOnly

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 1095 · function

```
bool SActorDetails::IsPropertyReadOnly(const FPropertyAndParent & PropertyAndParent) const
```

AST · строки 1095–1114

```
1097 Объявляет — bool bIsReadOnly = false;
1098 Перебор — for (const FSubobjectEditorTreeNodePtrType& Node : SubobjectEditor->GetSelectedNodes())
1100   Объявляет — const UActorComponent* Component = Node->GetComponentTemplate();
1101   Если (Component && Component->CreationMethod == EComponentCreationMethod::SimpleConstructionScript)
1103     Объявляет — TSet<const FProperty*> UCSModifiedProperties;
1104     Вызывает Component->GetUCSModifiedProperties(UCSModifiedProperties)
1105     Если (UCSModifiedProperties.Contains(&PropertyAndParent.Property) || (PropertyAndParent.ParentProperties.Num() > 0 && UCSModifiedProperties.Contains(PropertyAndParent.ParentProperties[0])))
1108       Записывает в bIsReadOnly значение true
1109       Выходит из ближайшего цикла или switch — break;
1113 Возвращает bIsReadOnly
```

<a id="sym-1053097"></a>

## SActorDetails::IsPropertyEditingEnabled

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 1116 · function

```
bool SActorDetails::IsPropertyEditingEnabled() const
```

AST · строки 1116–1137

```
1118 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1119 Если (!LevelEditor.AreObjectsEditable(DetailsView->GetSelectedObjects()))
1121   Возвращает false
1124 Объявляет — bool bIsEditable = true;
1125 Перебор — for (const FSubobjectEditorTreeNodePtrType& Node : SubobjectEditor->GetSelectedNodes())
1127   Если (const FSubobjectData* Data = Node->GetDataSource())
1129     Записывает в bIsEditable значение Data->CanEdit()
1130     Если (!bIsEditable)
1132       Выходит из ближайшего цикла или switch — break;
1136 Возвращает bIsEditable
```

<a id="sym-1053098"></a>

## SActorDetails::OnBlueprintedComponentWarningHyperlinkClicked

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 1139 · function

```
void SActorDetails::OnBlueprintedComponentWarningHyperlinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

AST · строки 1139–1147

```
1141 Объявляет — UBlueprint* Blueprint = SubobjectEditor->GetBlueprint();
1142 Если (Blueprint)
1145   Вызывает GEditor->EditObject(Blueprint)
```

<a id="sym-1053099"></a>

## SActorDetails::OnNativeComponentWarningHyperlinkClicked

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 1149 · function

```
void SActorDetails::OnNativeComponentWarningHyperlinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

AST · строки 1149–1170

```
1152 Объявляет — UBlueprint* Blueprint = SubobjectEditor->GetBlueprint();
1153 Объявляет — UClass* ParentClass = Blueprint ? *Blueprint->ParentClass : GetActorContext()->GetClass();
1154 Цикл с условием — while (ParentClass && !ParentClass->HasAllClassFlags(CLASS_Native))
1156   Записывает в ParentClass значение ParentClass->GetSuperClass()
1159 Если (ParentClass)
1161   Объявляет — FString NativeParentClassHeaderPath;
1162   Объявляет — const bool bFileFound = FSourceCodeNavigation::FindClassHeaderPath(ParentClass, NativeParentClassHeaderPath) && ( IFileManager::Get().FileSize(*NativeParentClassHeaderPath) != INDEX_NONE );
1164   Если (bFileFound)
1166     Объявляет — const FString AbsoluteHeaderPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*NativeParentClassHeaderPath);
1167     Вызывает FSourceCodeNavigation::OpenSourceFileAsync(AbsoluteHeaderPath)
```

<a id="sym-1053100"></a>

## SActorDetails::GetComponentEditorVisibility

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 1172 · function

```
EVisibility SActorDetails::GetComponentEditorVisibility() const
```

AST · строки 1172–1183

```
1175 Объявляет — const bool bHideEditorFromDetailsView = (DisplayManager.IsValid() && DisplayManager->ShouldHideComponentEditor() );
1177 Если (bHideEditorFromDetailsView)
1179   Возвращает EVisibility::Collapsed
1182 Возвращает SubobjectEditor.IsValid() ? SubobjectEditor->GetDesiredVisibility() : EVisibility::Collapsed
```

<a id="sym-1053101"></a>

## SActorDetails::GetComponentEditorButtonsVisibility

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 1185 · function

```
EVisibility SActorDetails::GetComponentEditorButtonsVisibility() const
```

AST · строки 1185–1188

```
1187 Возвращает GetObjectContext() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1053102"></a>

## SActorDetails::GetUCSComponentWarningVisibility

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 1190 · function

```
EVisibility SActorDetails::GetUCSComponentWarningVisibility() const
```

AST · строки 1190–1213

```
1192 Объявляет — bool bIsUneditableBlueprintComponent = false;
1195 Перебор — for (const FSubobjectEditorTreeNodePtrType& Node : SubobjectEditor->GetSelectedNodes())
1197   Если (const FSubobjectData* Data = Node->GetDataSource())
1199     Если (!Data->IsNativeComponent())
1201       Объявляет — const UActorComponent* Component = Data->GetComponentTemplate();
1202       Записывает в bIsUneditableBlueprintComponent значение Component ? Component->CreationMethod == EComponentCreationMethod::UserConstructionScript : false
1203       Если (bIsUneditableBlueprintComponent)
1205         Выходит из ближайшего цикла или switch — break;
1212 Возвращает bIsUneditableBlueprintComponent ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1053103"></a>

## NotEditableSetByBlueprint

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 1215 · function

```
bool NotEditableSetByBlueprint(const UActorComponent * Component)
```

AST · строки 1215–1237

```
1218 Объявляет — UActorComponent* Archetype = CastChecked<UActorComponent>(Component->GetArchetype());
1219 Цикл с условием — while (Archetype)
1221   Если (Archetype->GetOuter()->IsA<UBlueprintGeneratedClass>() || Archetype->GetOuter()->GetClass()->HasAllClassFlags(CLASS_CompiledFromBlueprint))
1223     Если (!Archetype->bEditableWhenInherited)
1225       Возвращает true
1228     Записывает в Archetype значение CastChecked<UActorComponent>(Archetype->GetArchetype())
1230   Иначе
1232     Записывает в Archetype значение nullptr
1236 Возвращает false
```

<a id="sym-1053104"></a>

## SActorDetails::GetInheritedBlueprintComponentWarningVisibility

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 1239 · function

```
EVisibility SActorDetails::GetInheritedBlueprintComponentWarningVisibility() const
```

AST · строки 1239–1268

```
1241 Объявляет — bool bIsUneditableBlueprintComponent = false;
1244 Перебор — for (const FSubobjectEditorTreeNodePtrType& Node : SubobjectEditor->GetSelectedNodes())
1246   Если (const FSubobjectData* Data = Node->GetDataSource())
1248     Если (!Data->IsNativeComponent())
1250       Если (const UActorComponent* Component = Data->GetComponentTemplate())
1252         Если (!Component->IsEditableWhenInherited() && Component->CreationMethod == EComponentCreationMethod::SimpleConstructionScript)
1254           Записывает в bIsUneditableBlueprintComponent значение true
1255           Выходит из ближайшего цикла или switch — break;
1259     Иначе
1259       Если (!Data->CanEdit() && NotEditableSetByBlueprint(Data->GetComponentTemplate()))
1261         Записывает в bIsUneditableBlueprintComponent значение true
1262         Выходит из ближайшего цикла или switch — break;
1267 Возвращает bIsUneditableBlueprintComponent ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1053105"></a>

## SActorDetails::GetNativeComponentWarningVisibility

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 1270 · function

```
EVisibility SActorDetails::GetNativeComponentWarningVisibility() const
```

AST · строки 1270–1288

```
1272 Объявляет — bool bIsUneditableNative = false;
1273 Перебор — for (const FSubobjectEditorTreeNodePtrType& Node : SubobjectEditor->GetSelectedNodes())
1275   Если (const FSubobjectData* Data = Node->GetDataSource())
1278     Если (Data->IsNativeComponent() && !Data->CanEdit() && !NotEditableSetByBlueprint(Data->GetComponentTemplate()))
1280       Записывает в bIsUneditableNative значение true
1281       Выходит из ближайшего цикла или switch — break;
1287 Возвращает bIsUneditableNative ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1053106"></a>

## SActorDetails::AddBPComponentCompileEventDelegate

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 1290 · function

```
void SActorDetails::AddBPComponentCompileEventDelegate(UBlueprint * ComponentBlueprint)
```

AST · строки 1290–1302

```
1292 Если (SelectedBPComponentBlueprint.Get() != ComponentBlueprint)
1294   Вызывает RemoveBPComponentCompileEventDelegate()
1295   Записывает в SelectedBPComponentBlueprint значение ComponentBlueprint
1297   Если (!ComponentBlueprint->OnCompiled().IsBoundToObject(this))
1299     Вызывает ComponentBlueprint->OnCompiled().AddSP(this, &SActorDetails::OnBlueprintComponentCompiled)
```

<a id="sym-1053107"></a>

## SActorDetails::RemoveBPComponentCompileEventDelegate

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 1304 · function

```
void SActorDetails::RemoveBPComponentCompileEventDelegate()
```

AST · строки 1304–1313

```
1307 Если (SelectedBPComponentBlueprint.IsValid())
1309   Вызывает SelectedBPComponentBlueprint.Get()->OnCompiled().RemoveAll(this)
1310   Вызывает SelectedBPComponentBlueprint.Reset()
1311   Записывает в bSelectedComponentRecompiled значение false
```

<a id="sym-1053108"></a>

## SActorDetails::OnBlueprintComponentCompiled

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 1315 · function

```
void SActorDetails::OnBlueprintComponentCompiled(UBlueprint * ComponentBlueprint)
```

AST · строки 1315–1319

```
1317 Объявляет — TGuardValue<bool> SelectedComponentRecompiledGuard(bSelectedComponentRecompiled, true);
1318 Вызывает UpdateComponentTreeFromEditorSelection()
```

<a id="sym-1053109"></a>

## SActorDetails::OnObjectsReinstanced

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 1321 · function

```
void SActorDetails::OnObjectsReinstanced(const TMap<UObject *,UObject * > & InReplacementObjects)
```

AST · строки 1321–1359

```
1323 Если (bHasSelectionOverride && SelectionOverrideActors.Num() > 0)
1325   Объявляет — bool bHasChanges = false;
1327   Цикл — for (auto It = SelectionOverrideActors.CreateIterator(); It; ++It)
1329     Объявляет — AActor*& Actor = *It;
1331     Если (UObject* const* ReplacementObjectPtr = InReplacementObjects.Find(Actor))
1333       Записывает в bHasChanges значение true
1335       Объявляет — AActor* ReplacementActor = Cast<AActor>(*ReplacementObjectPtr);
1336       Если (ReplacementActor)
1338         Записывает в Actor значение ReplacementActor
1340       Иначе
1342         Вызывает It.RemoveCurrent()
1347   Если (bHasChanges)
1349     Объявляет — TArray<AActor*> NewSelection = SelectionOverrideActors;
1350     Вызывает OverrideSelection(NewSelection)
1353 Иначе
1356   Объявляет — TGuardValue<bool> SelectionGuard(bSelectionGuard, true);
1357   Вызывает SubobjectEditor->UpdateTree()
```

<a id="sym-1053110"></a>

## SActorDetails::OnObjectPropertyChanged

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 1361 · function

```
void SActorDetails::OnObjectPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1361–1384

```
1364 Если (!ObjectBeingModified || !ObjectBeingModified->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject) || !PropertyChangedEvent.Property || !PropertyChangedEvent.Property->HasAnyPropertyFlags(CPF_Edit) || PropertyChangedEvent.Property->HasAnyPropertyFlags(CPF_DisableEditOnInstance))
1370   Завершает вызов без значения
1375 Перебор — for (const TWeakObjectPtr<>& SelectedObject : DetailsView->GetSelectedObjects())
1377   Если (SelectedObject.IsValid() && SelectedObject->GetArchetype() == ObjectBeingModified)
1380     Вызывает DetailsView->InvalidateCachedState()
1381     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1053111"></a>

## SActorDetails::OnKeyDown

Source/Editor/LevelEditor/Private/SActorDetails.cpp, строка 1386 · function

```
FReply SActorDetails::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1386–1399

```
1388 Если (DetailsView.IsValid())
1391   Объявляет — FReply Reply = DetailsView->OnKeyDown(InGeometry, InKeyEvent);
1392   Если (Reply.IsEventHandled())
1394     Возвращает Reply
1398 Возвращает SCompoundWidget::OnKeyDown(InGeometry, InKeyEvent)
```

<a id="sym-1053112"></a>

## SActorDetails::SLATE_BEGIN_ARGS

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 42 · function

```
SActorDetails::SLATE_BEGIN_ARGS(SActorDetails)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1053113"></a>

## SActorDetails::SLATE_END_ARGS

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 43 · prototype

```
SActorDetails::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1053114"></a>

## SActorDetails::IsObservingSelectionSet

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 56 · prototype

```
bool SActorDetails::IsObservingSelectionSet(const UTypedElementSelectionSet * InSelectionSet) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053076)

Комментарий исходника

```
Return true if this details panel is observing the given selection set.
```

<a id="sym-1053115"></a>

## SActorDetails::RefreshSelection

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 61 · prototype

```
void SActorDetails::RefreshSelection(const bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053077)

Комментарий исходника

```
Update the view based on our observed selection set.
```

<a id="sym-1053116"></a>

## SActorDetails::OverrideSelection

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 66 · prototype

```
void SActorDetails::OverrideSelection(const TArray<AActor * > & InActors,const bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053079)

Комментарий исходника

```
Update the view based on the given set of actors.
```

<a id="sym-1053117"></a>

## SActorDetails::PostUndo

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 69 · prototype

```
void SActorDetails::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053083)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-1053118"></a>

## SActorDetails::PostRedo

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 70 · prototype

```
void SActorDetails::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053084)

<a id="sym-1053119"></a>

## SActorDetails::AddReferencedObjects

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 73 · prototype

```
void SActorDetails::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053085)

Комментарий исходника

```
~ FGCObject
```

<a id="sym-1053120"></a>

## SActorDetails::GetReferencerName

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 74 · prototype

```
FString SActorDetails::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053086)

<a id="sym-1053121"></a>

## SActorDetails::SetActorDetailsRootCustomization

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 81 · prototype

```
void SActorDetails::SetActorDetailsRootCustomization(TSharedPtr<FDetailsViewObjectFilter> InActorDetailsObjectFilter,TSharedPtr<class IDetailRootObjectCustomization> ActorDetailsRootCustomization)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053087)

Комментарий исходника

```
Sets the filter that should be used to filter incoming actors in or out of the details panel

@param InFilter	The filter to use or nullptr to remove the active filter
```

<a id="sym-1053122"></a>

## SActorDetails::OnKeyDown

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 85 · prototype

```
FReply SActorDetails::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053111)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-1053123"></a>

## SActorDetails::RefreshTopLevelElements

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 95 · prototype

```
void SActorDetails::RefreshTopLevelElements(TArrayView<const TTypedElement<ITypedElementDetailsInterface>> InDetailsElements,const bool bForceRefresh,const bool bOverrideLock)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053080)

<a id="sym-1053124"></a>

## SActorDetails::RefreshSubobjectTreeElements

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 96 · prototype

```
void SActorDetails::RefreshSubobjectTreeElements(TArrayView<const TSharedPtr<FSubobjectEditorTreeNode>> InSelectedNodes,const bool bForceRefresh,const bool bOverrideLock)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1038](symbols-1054.md#sym-1053092) · [строка 1092](symbols-1054.md#sym-1053094)

<a id="sym-1053125"></a>

## SActorDetails::SetElementDetailsObjects

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 97 · prototype

```
void SActorDetails::SetElementDetailsObjects(TArrayView<const TUniquePtr<ITypedElementDetailsObject>> InElementDetailsObjects,const bool bForceRefresh,const bool bOverrideLock,TArrayView<const TTypedElement<ITypedElementDetailsInterface>> * InDetailsElementsPtr=nullptr)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053082)

<a id="sym-1053126"></a>

## SActorDetails::GetActorContext

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 99 · prototype

```
AActor * SActorDetails::GetActorContext() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053090)

<a id="sym-1053127"></a>

## SActorDetails::GetObjectContext

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 100 · prototype

```
UObject * SActorDetails::GetObjectContext() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053091)

<a id="sym-1053128"></a>

## SActorDetails::GetAllowComponentTreeEditing

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 101 · prototype

```
bool SActorDetails::GetAllowComponentTreeEditing() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053089)

<a id="sym-1053129"></a>

## SActorDetails::GetComponentEditorButtonsVisibility

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 106 · prototype

```
EVisibility SActorDetails::GetComponentEditorButtonsVisibility() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053101)

Комментарий исходника

```
Gets the Visibility of the top of the panel buttons in the details panel
```

<a id="sym-1053130"></a>

## SActorDetails::OnComponentsEditedInWorld

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 108 · prototype

```
void SActorDetails::OnComponentsEditedInWorld()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053088)

<a id="sym-1053131"></a>

## SActorDetails::OnSubobjectEditorTreeViewSelectionChanged

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 109 · prototype

```
void SActorDetails::OnSubobjectEditorTreeViewSelectionChanged(const TArray<TSharedPtr<FSubobjectEditorTreeNode>> & SelectedNodes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1053132"></a>

## SActorDetails::OnSubobjectEditorTreeViewItemDoubleClicked

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 110 · prototype

```
void SActorDetails::OnSubobjectEditorTreeViewItemDoubleClicked(const TSharedPtr<FSubobjectEditorTreeNode> ClickedNode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1053133"></a>

## SActorDetails::UpdateComponentTreeFromEditorSelection

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 111 · prototype

```
void SActorDetails::UpdateComponentTreeFromEditorSelection()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053094)

<a id="sym-1053134"></a>

## SActorDetails::IsPropertyReadOnly

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 113 · prototype

```
bool SActorDetails::IsPropertyReadOnly(const struct FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053096)

<a id="sym-1053135"></a>

## SActorDetails::IsPropertyEditingEnabled

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 114 · prototype

```
bool SActorDetails::IsPropertyEditingEnabled() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053097)

<a id="sym-1053136"></a>

## SActorDetails::GetComponentEditorVisibility

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 115 · prototype

```
EVisibility SActorDetails::GetComponentEditorVisibility() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053100)

<a id="sym-1053137"></a>

## SActorDetails::GetUCSComponentWarningVisibility

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 116 · prototype

```
EVisibility SActorDetails::GetUCSComponentWarningVisibility() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053102)

<a id="sym-1053138"></a>

## SActorDetails::GetInheritedBlueprintComponentWarningVisibility

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 117 · prototype

```
EVisibility SActorDetails::GetInheritedBlueprintComponentWarningVisibility() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053104)

<a id="sym-1053139"></a>

## SActorDetails::GetNativeComponentWarningVisibility

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 118 · prototype

```
EVisibility SActorDetails::GetNativeComponentWarningVisibility() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053105)

<a id="sym-1053140"></a>

## SActorDetails::OnBlueprintedComponentWarningHyperlinkClicked

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 119 · prototype

```
void SActorDetails::OnBlueprintedComponentWarningHyperlinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053098)

<a id="sym-1053141"></a>

## SActorDetails::OnNativeComponentWarningHyperlinkClicked

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 120 · prototype

```
void SActorDetails::OnNativeComponentWarningHyperlinkClicked(const FSlateHyperlinkRun::FMetadata & Metadata)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053099)

<a id="sym-1053142"></a>

## SActorDetails::AddBPComponentCompileEventDelegate

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 122 · prototype

```
void SActorDetails::AddBPComponentCompileEventDelegate(UBlueprint * ComponentBlueprint)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053106)

<a id="sym-1053143"></a>

## SActorDetails::RemoveBPComponentCompileEventDelegate

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 123 · prototype

```
void SActorDetails::RemoveBPComponentCompileEventDelegate()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053107)

<a id="sym-1053144"></a>

## SActorDetails::OnBlueprintComponentCompiled

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 124 · prototype

```
void SActorDetails::OnBlueprintComponentCompiled(UBlueprint * ComponentBlueprint)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053108)

<a id="sym-1053145"></a>

## SActorDetails::OnObjectsReinstanced

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 125 · prototype

```
void SActorDetails::OnObjectsReinstanced(const TMap<UObject *,UObject * > & InReinstancedObjects)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053109)

<a id="sym-1053146"></a>

## SActorDetails::OnObjectPropertyChanged

Source/Editor/LevelEditor/Private/SActorDetails.h, строка 126 · prototype

```
void SActorDetails::OnObjectPropertyChanged(UObject * ObjectBeingModified,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053110)

<a id="sym-1053147"></a>

## SActorPilotViewportToolbar::Construct

Source/Editor/LevelEditor/Private/SActorPilotViewportToolbar.cpp, строка 23 · function

```
void SActorPilotViewportToolbar::Construct(const FArguments & InArgs)
```

AST · строки 23–86

```
25 Вызывает SViewportToolBar::Construct(SViewportToolBar::FArguments())
27 Записывает в Viewport значение InArgs._Viewport
29 Объявляет — FLevelViewportCommands& ViewportCommands = FLevelViewportCommands::Get();
31 Объявляет — TSharedPtr<const FUICommandList> CommandList = InArgs._Viewport->GetCommandList();
32 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(CommandList, FMultiBoxCustomization::None);
35 Объявляет — FName ToolBarStyle = "EditorViewportToolBar";
36 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), ToolBarStyle)
37 Вызывает ToolbarBuilder.SetIsFocusable(false)
39 Вызывает ToolbarBuilder.BeginSection("ActorPilot")
41 Вызывает ToolbarBuilder.BeginBlockGroup()
43 Объявляет — static const FName PilotedActorName = "PilotedActor";
44 Вызывает ToolbarBuilder.AddToolBarButton( ViewportCommands.SelectPilotedActor, NAME_None, TAttribute<FText>::Create([this]() { return GetActiveText(); }), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelViewport.PilotSelectedActor"), PilotedActorName)
55 Объявляет — static const FName EjectActorPilotName = "EjectActorPilot";
56 Вызывает ToolbarBuilder.AddToolBarButton( ViewportCommands.EjectActorPilot, NAME_None, FText::GetEmpty(), TAttribute<FText>(), TAttribute<FSlateIcon>(), EjectActorPilotName)
64 Объявляет — static FName ToggleActorPilotCameraViewName = "ToggleActorPilotCameraView";
65 Вызывает ToolbarBuilder.AddToolBarButton( ViewportCommands.ToggleActorPilotCameraView, NAME_None, FText::GetEmpty(), TAttribute<FText>(), TAttribute<FSlateIcon>(), ToggleActorPilotCameraViewName)
73 Вызывает ToolbarBuilder.EndBlockGroup()
75 Вызывает ToolbarBuilder.EndSection()
77 Операция — ChildSlot [ SNew( SBorder ) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .Padding(FMargin(4.f, 0.f)) [ ToolbarBuilder.MakeWidget() ] ]
```

<a id="sym-1053148"></a>

## SActorPilotViewportToolbar::Construct::__anonbc9739eb0102

Source/Editor/LevelEditor/Private/SActorPilotViewportToolbar.cpp, строка 48 · function

```
SActorPilotViewportToolbar::Construct::__anonbc9739eb0102()
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [this]
49 Возвращает GetActiveText()
```

<a id="sym-1053149"></a>

## SActorPilotViewportToolbar::GetActiveText

Source/Editor/LevelEditor/Private/SActorPilotViewportToolbar.cpp, строка 88 · function

```
FText SActorPilotViewportToolbar::GetActiveText() const
```

AST · строки 88–98

```
90 Объявляет — const AActor* Pilot = nullptr;
91 Объявляет — const TSharedPtr<SLevelViewport> ViewportPtr = Viewport.Pin();
92 Если (ViewportPtr.IsValid())
94   Записывает в Pilot значение ViewportPtr->GetLevelViewportClient().GetActiveActorLock().Get()
97 Возвращает Pilot ? FText::Format(LOCTEXT("ActiveText", "Pilot Actor: {0} "), FText::FromString(Pilot->GetActorLabel())) : FText()
```

<a id="sym-1053150"></a>

## SActorPilotViewportToolbar::GetLockedTextVisibility

Source/Editor/LevelEditor/Private/SActorPilotViewportToolbar.cpp, строка 100 · function

```
EVisibility SActorPilotViewportToolbar::GetLockedTextVisibility() const
```

AST · строки 100–110

```
102 Объявляет — const AActor* Pilot = nullptr;
103 Объявляет — const TSharedPtr<SLevelViewport> ViewportPtr = Viewport.Pin();
104 Если (ViewportPtr.IsValid())
106   Записывает в Pilot значение ViewportPtr->GetLevelViewportClient().GetActiveActorLock().Get()
109 Возвращает Pilot && Pilot->IsLockLocation() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1053151"></a>

## SActorPilotViewportToolbar::SLATE_BEGIN_ARGS

Source/Editor/LevelEditor/Private/SActorPilotViewportToolbar.h, строка 11 · function

```
SActorPilotViewportToolbar::SLATE_BEGIN_ARGS(SActorPilotViewportToolbar)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-1053152"></a>

## SActorPilotViewportToolbar::SLATE_ARGUMENT

Source/Editor/LevelEditor/Private/SActorPilotViewportToolbar.h, строка 12 · prototype

```
SActorPilotViewportToolbar::SLATE_ARGUMENT(TSharedPtr<SLevelViewport>,Viewport)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1053153"></a>

## SActorPilotViewportToolbar::GetActiveText

Source/Editor/LevelEditor/Private/SActorPilotViewportToolbar.h, строка 17 · prototype

```
FText SActorPilotViewportToolbar::GetActiveText() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053149)

<a id="sym-1053154"></a>

## SActorPilotViewportToolbar::GetLockedTextVisibility

Source/Editor/LevelEditor/Private/SActorPilotViewportToolbar.h, строка 19 · prototype

```
EVisibility SActorPilotViewportToolbar::GetLockedTextVisibility() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053150)

<a id="sym-1053155"></a>

## SCaptureRegionWidget::Construct

Source/Editor/LevelEditor/Private/SCaptureRegionWidget.cpp, строка 26 · function

```
void SCaptureRegionWidget::Construct(const FArguments & InArgs)
```

AST · строки 26–46

```
28 Операция — this->ChildSlot .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 20)) .ShadowOffset(FVector2D(1, 1)) .Text(NSLOCTEXT("CaptureRegion", "SpecifyRectangleToCaptureMessage", "Please specify capture rectangle")) ]
38 Вызывает Deactivate(true)
43 Записывает в CurrentState значение State_Inactive
44 Записывает в PotentialInteraction значение PI_DrawNewCaptureRegion
45 Записывает в bIgnoreExistingCaptureRegion значение false
```

<a id="sym-1053156"></a>

## SCaptureRegionWidget::Activate

Source/Editor/LevelEditor/Private/SCaptureRegionWidget.cpp, строка 48 · function

```
void SCaptureRegionWidget::Activate(bool bCurrentCaptureRegionIsFullViewport)
```

AST · строки 48–54

```
50 Вызывает SetVisibility(EVisibility::Visible)
52 Записывает в OriginalCaptureRegion значение GetHighResScreenshotConfig().UnscaledCaptureRegion
53 Записывает в bIgnoreExistingCaptureRegion значение bCurrentCaptureRegionIsFullViewport
```

<a id="sym-1053157"></a>

## SCaptureRegionWidget::Deactivate

Source/Editor/LevelEditor/Private/SCaptureRegionWidget.cpp, строка 56 · function

```
void SCaptureRegionWidget::Deactivate(bool bKeepChanges)
```

AST · строки 56–69

```
58 Если (GetVisibility() != EVisibility::Hidden)
60   Вызывает SetVisibility(EVisibility::Hidden)
62   Записывает в bIgnoreExistingCaptureRegion значение false
64   Если (!bKeepChanges)
66     Записывает в GetHighResScreenshotConfig().UnscaledCaptureRegion значение OriginalCaptureRegion
```

<a id="sym-1053158"></a>

## SCaptureRegionWidget::Reset

Source/Editor/LevelEditor/Private/SCaptureRegionWidget.cpp, строка 71 · function

```
void SCaptureRegionWidget::Reset()
```

Выполняет присваивание bIgnoreExistingCaptureRegion из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–74

```
73 Записывает в bIgnoreExistingCaptureRegion значение true
```

<a id="sym-1053159"></a>

## SCaptureRegionWidget::OnMouseButtonDown

Source/Editor/LevelEditor/Private/SCaptureRegionWidget.cpp, строка 76 · function

```
FReply SCaptureRegionWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 76–165

```
78 Если (IsEnabled() && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
80   Объявляет — FVector2D ViewportPosition = MouseEvent.GetScreenSpacePosition() - FVector2D(MyGeometry.AbsolutePosition);
81   Объявляет — FIntRect& CurrentCaptureRegion = GetHighResScreenshotConfig().UnscaledCaptureRegion;
83   Выбор ветви — switch (PotentialInteraction)
85     Ветка PI_DrawNewCaptureRegion
87       Записывает в DragStartPosition значение MouseEvent.GetScreenSpacePosition() - FVector2D(MyGeometry.AbsolutePosition)
88       Вызывает BuildNewCaptureRegion(DragStartPosition, DragStartPosition)
89       Записывает в CurrentState значение State_Dragging
90       Выходит из ближайшего цикла или switch — break;
92     Ветка PI_ResizeBL
94       Записывает в DragStartPosition значение FVector2D(CurrentCaptureRegion.Max.X, CurrentCaptureRegion.Min.Y)
95       Вызывает BuildNewCaptureRegion(ViewportPosition, DragStartPosition)
96       Записывает в CurrentState значение State_Dragging
97       Выходит из ближайшего цикла или switch — break;
100     Ветка PI_ResizeTL
102       Записывает в DragStartPosition значение FVector2D(CurrentCaptureRegion.Max.X, CurrentCaptureRegion.Max.Y)
103       Вызывает BuildNewCaptureRegion(ViewportPosition, DragStartPosition)
104       Записывает в CurrentState значение State_Dragging
105       Выходит из ближайшего цикла или switch — break;
107     Ветка PI_ResizeBR
109       Записывает в DragStartPosition значение FVector2D(CurrentCaptureRegion.Min.X, CurrentCaptureRegion.Min.Y)
110       Вызывает BuildNewCaptureRegion(ViewportPosition, DragStartPosition)
111       Записывает в CurrentState значение State_Dragging
112       Выходит из ближайшего цикла или switch — break;
115     Ветка PI_ResizeTR
117       Записывает в DragStartPosition значение FVector2D(CurrentCaptureRegion.Min.X, CurrentCaptureRegion.Max.Y)
118       Вызывает BuildNewCaptureRegion(ViewportPosition, DragStartPosition)
119       Записывает в CurrentState значение State_Dragging
120       Выходит из ближайшего цикла или switch — break;
123     Ветка PI_ResizeBottom
125       Записывает в DragStartPosition значение FVector2D(CurrentCaptureRegion.Min.X, CurrentCaptureRegion.Min.Y)
126       Записывает в CurrentState значение State_YAxisResize
127       Выходит из ближайшего цикла или switch — break;
130     Ветка PI_ResizeTop
132       Записывает в DragStartPosition значение FVector2D(CurrentCaptureRegion.Min.X, CurrentCaptureRegion.Max.Y)
133       Записывает в CurrentState значение State_YAxisResize
134       Выходит из ближайшего цикла или switch — break;
137     Ветка PI_ResizeLeft
139       Записывает в DragStartPosition значение FVector2D(CurrentCaptureRegion.Max.X, CurrentCaptureRegion.Min.Y)
140       Записывает в CurrentState значение State_XAxisResize
141       Выходит из ближайшего цикла или switch — break;
144     Ветка PI_ResizeRight
146       Записывает в DragStartPosition значение FVector2D(CurrentCaptureRegion.Min.X, CurrentCaptureRegion.Min.Y)
147       Записывает в CurrentState значение State_XAxisResize
148       Выходит из ближайшего цикла или switch — break;
151     Ветка PI_MoveExistingRegion
153       Записывает в DragStartPosition значение ViewportPosition
154       Записывает в CurrentState значение State_Moving
155       Выходит из ближайшего цикла или switch — break;
159   Возвращает FReply::Handled()
161 Иначе
163   Возвращает FReply::Unhandled()
```

<a id="sym-1053160"></a>

## SCaptureRegionWidget::OnMouseButtonUp

Source/Editor/LevelEditor/Private/SCaptureRegionWidget.cpp, строка 167 · function

```
FReply SCaptureRegionWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 167–226

```
169 Если (IsEnabled() && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
171   Объявляет — FVector2D ViewportPosition = MouseEvent.GetScreenSpacePosition() - FVector2D(MyGeometry.AbsolutePosition);
172   Объявляет — FIntRect& CurrentCaptureRegion = GetHighResScreenshotConfig().UnscaledCaptureRegion;
174   Выбор ветви — switch (CurrentState)
176     Ветка State_Dragging
178       Вызывает BuildNewCaptureRegion(ViewportPosition, DragStartPosition)
179       Записывает в CurrentState значение State_Inactive
180       Записывает в bIgnoreExistingCaptureRegion значение false
181       Выходит из ближайшего цикла или switch — break;
184     Ветка State_XAxisResize
186       Записывает в ViewportPosition.Y значение CurrentCaptureRegion.Max.Y
187       Вызывает BuildNewCaptureRegion(ViewportPosition, DragStartPosition)
188       Записывает в CurrentState значение State_Inactive
189       Выходит из ближайшего цикла или switch — break;
192     Ветка State_YAxisResize
194       Записывает в ViewportPosition.X значение CurrentCaptureRegion.Max.X
195       Вызывает BuildNewCaptureRegion(ViewportPosition, DragStartPosition)
196       Записывает в CurrentState значение State_Inactive
197       Выходит из ближайшего цикла или switch — break;
200     Ветка State_Moving
202       Записывает в CurrentState значение State_Inactive
204       Вызывает SendUpdatedCaptureRegion()
205       Выходит из ближайшего цикла или switch — break;
208     Ветка State_Inactive
210       Выходит из ближайшего цикла или switch — break;
213     Ветка default
215       Вызывает check(false)
216       Выходит из ближайшего цикла или switch — break;
220   Возвращает FReply::Handled()
222 Иначе
224   Возвращает FReply::Unhandled()
```

<a id="sym-1053161"></a>

## SCaptureRegionWidget::OnMouseMove

Source/Editor/LevelEditor/Private/SCaptureRegionWidget.cpp, строка 228 · function

```
FReply SCaptureRegionWidget::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 228–352

```
230 Если (IsEnabled())
232   Объявляет — FVector2D ViewportPosition = MouseEvent.GetScreenSpacePosition() - FVector2D(MyGeometry.AbsolutePosition);
233   Объявляет — FIntRect& CurrentCaptureRegion = GetHighResScreenshotConfig().UnscaledCaptureRegion;
235   Выбор ветви — switch (CurrentState)
237     Ветка State_Dragging
239       Вызывает BuildNewCaptureRegion(ViewportPosition, DragStartPosition)
240       Выходит из ближайшего цикла или switch — break;
243     Ветка State_Moving
245       Объявляет — FVector2D Delta = ViewportPosition - DragStartPosition;
246       Записывает в DragStartPosition значение ViewportPosition
247       Обновляет CurrentCaptureRegion операцией += с FIntPoint((int32)Delta.X, (int32)Delta.Y)
249       Вызывает SendUpdatedCaptureRegion()
250       Выходит из ближайшего цикла или switch — break;
253     Ветка State_XAxisResize
255       Записывает в ViewportPosition.Y значение CurrentCaptureRegion.Max.Y
256       Вызывает BuildNewCaptureRegion(ViewportPosition, DragStartPosition)
257       Выходит из ближайшего цикла или switch — break;
260     Ветка State_YAxisResize
262       Записывает в ViewportPosition.X значение CurrentCaptureRegion.Max.X
263       Вызывает BuildNewCaptureRegion(ViewportPosition, DragStartPosition)
264       Выходит из ближайшего цикла или switch — break;
267     Ветка State_Inactive
269       Если (CurrentCaptureRegion.Area() > 0 && !bIgnoreExistingCaptureRegion)
272         Объявляет — bool bWithinXRangeOfExistingRegion = ViewportPosition.X >= CurrentCaptureRegion.Min.X && ViewportPosition.X <= CurrentCaptureRegion.Max.X;
273         Объявляет — bool bWithinYRangeOfExistingRegion = ViewportPosition.Y >= CurrentCaptureRegion.Min.Y && ViewportPosition.Y <= CurrentCaptureRegion.Max.Y;
276         Объявляет — const float EdgeDistance = 5;
279         Если ((ViewportPosition - FVector2D((float)CurrentCaptureRegion.Min.X, CurrentCaptureRegion.Min.Y)).Size() < EdgeDistance)
281           Вызывает SetCursor(EMouseCursor::ResizeSouthEast)
282           Записывает в PotentialInteraction значение PI_ResizeTL
284         Иначе
284           Если ((ViewportPosition - FVector2D((float)CurrentCaptureRegion.Min.X, CurrentCaptureRegion.Max.Y)).Size() < EdgeDistance)
286             Вызывает SetCursor(EMouseCursor::ResizeSouthWest)
287             Записывает в PotentialInteraction значение PI_ResizeBL
289           Иначе
289             Если ((ViewportPosition - FVector2D((float)CurrentCaptureRegion.Max.X, CurrentCaptureRegion.Min.Y)).Size() < EdgeDistance)
291               Вызывает SetCursor(EMouseCursor::ResizeSouthWest)
292               Записывает в PotentialInteraction значение PI_ResizeTR
294             Иначе
294               Если ((ViewportPosition - FVector2D((float)CurrentCaptureRegion.Max.X, CurrentCaptureRegion.Max.Y)).Size() < EdgeDistance)
296                 Вызывает SetCursor(EMouseCursor::ResizeSouthEast)
297                 Записывает в PotentialInteraction значение PI_ResizeBR
299               Иначе
299                 Если (FMath::Abs((float)CurrentCaptureRegion.Min.X - ViewportPosition.X) < EdgeDistance && bWithinYRangeOfExistingRegion)
301                   Вызывает SetCursor(EMouseCursor::ResizeLeftRight)
302                   Записывает в PotentialInteraction значение PI_ResizeLeft
304                 Иначе
304                   Если (FMath::Abs((float)CurrentCaptureRegion.Max.X - ViewportPosition.X) < EdgeDistance && bWithinYRangeOfExistingRegion)
306                     Вызывает SetCursor(EMouseCursor::ResizeLeftRight)
307                     Записывает в PotentialInteraction значение PI_ResizeRight
309                   Иначе
309                     Если (FMath::Abs((float)CurrentCaptureRegion.Min.Y - ViewportPosition.Y) < EdgeDistance && bWithinXRangeOfExistingRegion)
311                       Вызывает SetCursor(EMouseCursor::ResizeUpDown)
312                       Записывает в PotentialInteraction значение PI_ResizeTop
314                     Иначе
314                       Если (FMath::Abs((float)CurrentCaptureRegion.Max.Y - ViewportPosition.Y) < EdgeDistance && bWithinXRangeOfExistingRegion)
316                         Вызывает SetCursor(EMouseCursor::ResizeUpDown)
317                         Записывает в PotentialInteraction значение PI_ResizeBottom
319                       Иначе
319                         Если (CurrentCaptureRegion.Contains(FIntPoint((int32)ViewportPosition.X, (int32)ViewportPosition.Y)))
321                           Вызывает SetCursor(EMouseCursor::CardinalCross)
322                           Записывает в PotentialInteraction значение PI_MoveExistingRegion
324                         Иначе
326                           Вызывает SetCursor(EMouseCursor::Crosshairs)
327                           Записывает в PotentialInteraction значение PI_DrawNewCaptureRegion
330       Иначе
332         Вызывает SetCursor(EMouseCursor::Crosshairs)
333         Записывает в PotentialInteraction значение PI_DrawNewCaptureRegion
336       Выходит из ближайшего цикла или switch — break;
339     Ветка default
341       Вызывает check(false)
342       Выходит из ближайшего цикла или switch — break;
346   Возвращает FReply::Handled()
348 Иначе
350   Возвращает FReply::Unhandled()
```

<a id="sym-1053162"></a>

## SCaptureRegionWidget::BuildNewCaptureRegion

Source/Editor/LevelEditor/Private/SCaptureRegionWidget.cpp, строка 354 · function

```
void SCaptureRegionWidget::BuildNewCaptureRegion(const FVector2D & InPointA,const FVector2D & InPointB)
```

AST · строки 354–361

```
356 Объявляет — FIntRect& CurrentCaptureRegion = GetHighResScreenshotConfig().UnscaledCaptureRegion;
357 Записывает в CurrentCaptureRegion.Min значение FIntPoint(FMath::Min((int32)InPointA.X, (int32)InPointB.X), FMath::Min((int32)InPointA.Y, (int32)InPointB.Y))
358 Записывает в CurrentCaptureRegion.Max значение FIntPoint(FMath::Max((int32)InPointA.X, (int32)InPointB.X), FMath::Max((int32)InPointA.Y, (int32)InPointB.Y))
360 Вызывает SendUpdatedCaptureRegion()
```

<a id="sym-1053163"></a>

## SCaptureRegionWidget::SendUpdatedCaptureRegion

Source/Editor/LevelEditor/Private/SCaptureRegionWidget.cpp, строка 363 · function

```
void SCaptureRegionWidget::SendUpdatedCaptureRegion()
```

AST · строки 363–371

```
365 Объявляет — auto& Config = GetHighResScreenshotConfig();
366 Объявляет — auto ConfigViewport = Config.TargetViewport.Pin();
367 Если (ConfigViewport.IsValid())
369   Вызывает ConfigViewport->Invalidate()
```

<a id="sym-1053164"></a>

## SCaptureRegionWidget::SLATE_BEGIN_ARGS

Source/Editor/LevelEditor/Private/SCaptureRegionWidget.h, строка 23 · function

```
SCaptureRegionWidget::SLATE_BEGIN_ARGS(SCaptureRegionWidget)
```

AST · строки 23–25

```
24 Инициализирует — : _Enabled()
25 Пустое тело функции.
```

<a id="sym-1053165"></a>

## SCaptureRegionWidget::SLATE_ATTRIBUTE

Source/Editor/LevelEditor/Private/SCaptureRegionWidget.h, строка 28 · prototype

```
SCaptureRegionWidget::SLATE_ATTRIBUTE(bool,Enabled)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Whether the control is enabled
```

<a id="sym-1053166"></a>

## SCaptureRegionWidget::Activate

Source/Editor/LevelEditor/Private/SCaptureRegionWidget.h, строка 39 · prototype

```
void SCaptureRegionWidget::Activate(bool bCurrentCaptureRegionIsFullViewport)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053156)

<a id="sym-1053167"></a>

## SCaptureRegionWidget::Deactivate

Source/Editor/LevelEditor/Private/SCaptureRegionWidget.h, строка 40 · prototype

```
void SCaptureRegionWidget::Deactivate(bool bKeepChanges)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053157)

<a id="sym-1053168"></a>

## SCaptureRegionWidget::Reset

Source/Editor/LevelEditor/Private/SCaptureRegionWidget.h, строка 41 · prototype

```
void SCaptureRegionWidget::Reset()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053158)

<a id="sym-1053169"></a>

## SCaptureRegionWidget::OnMouseButtonDown

Source/Editor/LevelEditor/Private/SCaptureRegionWidget.h, строка 43 · prototype

```
FReply SCaptureRegionWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053159)

<a id="sym-1053170"></a>

## SCaptureRegionWidget::OnMouseButtonUp

Source/Editor/LevelEditor/Private/SCaptureRegionWidget.h, строка 44 · prototype

```
FReply SCaptureRegionWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053160)

<a id="sym-1053171"></a>

## SCaptureRegionWidget::OnMouseMove

Source/Editor/LevelEditor/Private/SCaptureRegionWidget.h, строка 45 · prototype

```
FReply SCaptureRegionWidget::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053161)

<a id="sym-1053172"></a>

## SCaptureRegionWidget::BuildNewCaptureRegion

Source/Editor/LevelEditor/Private/SCaptureRegionWidget.h, строка 85 · prototype

```
void SCaptureRegionWidget::BuildNewCaptureRegion(const FVector2D & InPointA,const FVector2D & InPointB)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053162)

<a id="sym-1053173"></a>

## SCaptureRegionWidget::SendUpdatedCaptureRegion

Source/Editor/LevelEditor/Private/SCaptureRegionWidget.h, строка 87 · prototype

```
void SCaptureRegionWidget::SendUpdatedCaptureRegion()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053163)

<a id="sym-1053174"></a>

## SInViewportDetailsRow::SLATE_BEGIN_ARGS

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 54 · function

```
SInViewportDetailsRow::SLATE_BEGIN_ARGS(SInViewportDetailsRow)
```

AST · строки 54–55

```
55 Пустое тело функции.
```

<a id="sym-1053175"></a>

## SInViewportDetailsRow::SLATE_ARGUMENT

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 58 · function

```
SInViewportDetailsRow::SLATE_ARGUMENT(TSharedPtr<IDetailTreeNode>,InNode)
```

Границы Ctags · строки 58–139

```
70 Записывает в ParentDetailsView значение InArgs._InDetailsView
71 Объявляет — FDetailColumnSizeData& ColumnSizeData = InArgs._InDetailsView->GetColumnSizeData();
73 Объявляет — TSharedPtr<IDetailPropertyRow> DetailPropertyRow = InArgs._InNode->GetRow();
74 Объявляет — FDetailWidgetRow Row;
75 Объявляет — TSharedPtr< SWidget > NameWidget;
76 Объявляет — TSharedPtr< SWidget > ValueWidget;
77 Вызывает DetailPropertyRow->GetDefaultWidgets(NameWidget, ValueWidget, Row, true)
78 Объявляет — TSharedPtr< SWidget > ResetWidget = SNew(SResetToDefaultPropertyEditor, InArgs._InNode->CreatePropertyHandle());
79 Объявляет — TSharedPtr<SWidget> RowWidget = SNullWidget::NullWidget;
82 Записывает в RowWidget значение SNew(SSplitter) .Style(FAppStyle::Get(), "PropertyTable.InViewport.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) + SSplitter::Slot() .Value(ColumnSizeData.GetNameColumnWidth()) .OnSlotResized(ColumnSizeData.GetOnNameColumnResized()) [ SNew(SBox) .HAlign(HAlign_Left) .Padding(2.0f) .Clipping(EWidgetClipping::OnDemand) [ NameWidget.ToSharedRef() ] ] + SSplitter::Slot() .Value(ColumnSizeData.GetValueColumnWidth()) .OnSlotResized(ColumnSizeData.GetOnValueColumnResized()) [ SNew(SBox) .Padding(2.0f) [ ValueWidget.ToSharedRef() ] ] + SSplitter::Slot() .Value(ColumnSizeData.GetRightColumnWidth()) .OnSlotResized(ColumnSizeData.GetOnRightColumnResized()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(2.0f) [ ResetWidget.ToSharedRef() ] ]
123 Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(250.0f) .Padding(FMargin(14.f, 0.f, 10.f, 0.f)) [ RowWidget.ToSharedRef() ] ]
133 Вызывает STableRow< TSharedPtr<IDetailTreeNode> >::ConstructInternal( STableRow::FArguments() .Style(FAppStyle::Get(), "PropertyTable.InViewport.Row") .ShowSelection(false), InOwnerTableView )
```

<a id="sym-1053176"></a>

## SInViewportDetails::Construct

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 145 · function

```
void SInViewportDetails::Construct(const FArguments & InArgs)
```

AST · строки 145–162

```
147 Записывает в OwningViewport значение InArgs._InOwningViewport
148 Записывает в ParentLevelEditor значение InArgs._InOwningLevelEditor
149 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
150 Объявляет — FPropertyRowGeneratorArgs Args;
151 Записывает в Args.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
152 Записывает в Args.NotifyHook значение GUnrealEd
153 Вызывает ColumnSizeData.SetValueColumnWidth(0.5f)
154 Записывает в PropertyRowGenerator значение PropertyEditorModule.CreatePropertyRowGenerator(Args)
156 Вызывает USelection::SelectionChangedEvent.AddRaw(this, &SInViewportDetails::OnEditorSelectionChanged)
158 Вызывает GEditor->RegisterForUndo(this)
160 Вызывает GenerateWidget()
```

<a id="sym-1053177"></a>

## SInViewportDetails::GenerateWidget

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 164 · function

```
void SInViewportDetails::GenerateWidget()
```

AST · строки 164–265

```
166 Если (AActor* SelectedActor = GetSelectedActorInEditor())
169   Если (SelectedActor->GetWorld()->WorldType != EWorldType::Editor)
171     Завершает вызов без значения
174   Объявляет — FString NameString;
175   Если (GEditor->GetSelectedActors()->Num() > 1)
177     Записывает в NameString значение LOCTEXT("SelectedObjects", "Selected Objects").ToString()
179   Иначе
182     Записывает в NameString значение SelectedActor->GetActorLabel()
186   Объявляет — UClass* BaseClass = NULL;
187   Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
189     Объявляет — AActor* Actor = Cast<AActor>(*It);
190     Если (Actor)
192       Объявляет — UClass* ActorClass = Actor->GetClass();
194       Если (!BaseClass)
196         Записывает в BaseClass значение ActorClass
199       Цикл с условием — while (!ActorClass->IsChildOf(BaseClass))
201         Записывает в BaseClass значение BaseClass->GetSuperClass()
205   Объявляет — const FSlateBrush* ActorIcon = FSlateIconFinder::FindIconBrushForClass(BaseClass);
206   Операция — ChildSlot [ SNew(SBackgroundBlur) .BlurStrength(4) .Padding(0.0f) .CornerRadius(FVector4(4.0f, 4.0f, 4.0f, 4.0f)) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("PropertyTable.InViewport.Background")) .Visibility(this, &SInViewportDetails::GetHeaderVisibility) .Padding(0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f) [ SNew(SInViewportDetailsHeader) .Parent(SharedThis(this)) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0.f) [ SNew(SImage) .Image(ActorIcon) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Text(FText::FromString(NameString)) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f) [ SNew(SInViewportDetailsToolbar) .Parent(SharedThis(this)) ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 5.0f)) [ MakeDetailsWidget() ] ] ] ]
```

<a id="sym-1053178"></a>

## SInViewportDetails::GetHeaderVisibility

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 267 · function

```
EVisibility SInViewportDetails::GetHeaderVisibility() const
```

AST · строки 267–270

```
269 Возвращает Nodes.Num() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1053179"></a>

## SInViewportDetails::MakeDetailsWidget

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 272 · function

```
TSharedRef<SWidget> SInViewportDetails::MakeDetailsWidget()
```

AST · строки 272–319

```
274 Объявляет — TSharedRef<SWidget> DetailWidget = SNullWidget::NullWidget;
275 Объявляет — static const FName Name_ShouldShowInViewport("ShouldShowInViewport");
276 Если (PropertyRowGenerator.IsValid())
278   Вызывает Nodes.Empty()
280   Перебор — for (TSharedRef<IDetailTreeNode> RootNode : PropertyRowGenerator->GetRootTreeNodes())
282     Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
283     Вызывает RootNode->GetChildren(Children)
285     Перебор — for (TSharedRef<IDetailTreeNode> Child : Children)
287       Объявляет — bool bShowChild = false;
289       Объявляет — TSharedPtr<IPropertyHandle> NodePropertyHandle = Child->CreatePropertyHandle();
290       Если (NodePropertyHandle && NodePropertyHandle->GetProperty() && NodePropertyHandle->GetProperty()->HasAllPropertyFlags(CPF_DisableEditOnInstance))
292         Переходит к следующей итерации — continue;
294       Если (NodePropertyHandle && NodePropertyHandle->GetProperty() && NodePropertyHandle->GetProperty()->GetBoolMetaData(Name_ShouldShowInViewport))
296         Записывает в bShowChild значение true
298       Если (bShowChild)
300         Вызывает Nodes.Add(Child)
308 Если (Nodes.Num())
310   Записывает в NodeList значение SNew(SListView< TSharedPtr<IDetailTreeNode> >) .ListViewStyle(&FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("PropertyTable.InViewport.ListView")) .ListItemsSource(&Nodes) .OnGenerateRow(this, &SInViewportDetails::GenerateListRow)
316   Записывает в DetailWidget значение NodeList.ToSharedRef()
318 Возвращает DetailWidget
```

<a id="sym-1053180"></a>

## SInViewportDetails::~SInViewportDetails

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 321 · function

```
SInViewportDetails::~SInViewportDetails()
```

AST · строки 321–328

```
323 Если (GEditor)
325   Вызывает GEditor->UnregisterForUndo(this)
327 Вызывает USelection::SelectionChangedEvent.RemoveAll(this)
```

<a id="sym-1053181"></a>

## SInViewportDetails::SetObjects

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 331 · function

```
void SInViewportDetails::SetObjects(const TArray<UObject * > & InObjects,bool bForceRefresh)
```

AST · строки 331–354

```
333 Если (PropertyRowGenerator)
335   Вызывает PropertyRowGenerator->SetObjects(InObjects)
336   Вызывает GenerateWidget()
337   Если (!Nodes.Num())
339     Объявляет — TWeakPtr<SInViewportDetails> ThisWeak = SharedThis(this);
342     Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([ThisWeak]() { if (TSharedPtr<SInViewportDetails> This = ThisWeak.Pin()) { if (TSharedPtr<SEditorViewport> Viewport = This->OwningViewport.Pin()) { Viewport->HideInViewportContextMenu(); } } })
```

<a id="sym-1053182"></a>

## SInViewportDetails::SetObjects::__anon6b3b06540102

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 343 · function

```
SInViewportDetails::SetObjects::__anon6b3b06540102()
```

Лямбда AST · строки 343–351

```
342 Захват лямбды — [ThisWeak]
344 Если (TSharedPtr<SInViewportDetails> This = ThisWeak.Pin())
346   Если (TSharedPtr<SEditorViewport> Viewport = This->OwningViewport.Pin())
348     Вызывает Viewport->HideInViewportContextMenu()
```

<a id="sym-1053183"></a>

## SInViewportDetails::PostUndo

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 356 · function

```
void SInViewportDetails::PostUndo(bool bSuccess)
```

AST · строки 356–359

```
357 Пустое тело функции.
```

<a id="sym-1053184"></a>

## SInViewportDetails::PostRedo

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 361 · function

```
void SInViewportDetails::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 361–364

```
363 Вызывает PostUndo(bSuccess)
```

<a id="sym-1053185"></a>

## SInViewportDetails::OnEditorSelectionChanged

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 368 · function

```
void SInViewportDetails::OnEditorSelectionChanged(UObject * Object)
```

AST · строки 368–386

```
370 Если (Object && Object->GetWorld() && Object->GetWorld()->WorldType != EWorldType::Editor)
372   Завершает вызов без значения
374 Объявляет — TArray<UObject*> SelectedActors;
375 Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
377   Объявляет — AActor* Actor = static_cast<AActor*>(*It);
378   Вызывает checkSlow(Actor->IsA(AActor::StaticClass()))
380   Если (IsValidChecked(Actor))
382     Вызывает SelectedActors.Add(Actor)
385 Вызывает SetObjects(SelectedActors)
```

<a id="sym-1053186"></a>

## SInViewportDetails::GetSelectedActorInEditor

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 388 · function

```
AActor * SInViewportDetails::GetSelectedActorInEditor() const
```

AST · строки 388–392

```
391 Возвращает GEditor->GetSelectedActors()->GetTop<AActor>()
```

<a id="sym-1053187"></a>

## SInViewportDetails::GetGeneratedToolbarMenu

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 394 · function

```
UToolMenu * SInViewportDetails::GetGeneratedToolbarMenu() const
```

AST · строки 394–397

```
396 Возвращает GeneratedToolbarMenu.IsValid() ? GeneratedToolbarMenu.Get() : nullptr
```

<a id="sym-1053188"></a>

## SInViewportDetails::GetActorContext

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 399 · function

```
AActor * SInViewportDetails::GetActorContext() const
```

AST · строки 399–404

```
401 Объявляет — AActor* SelectedActorInEditor = GetSelectedActorInEditor();
403 Возвращает SelectedActorInEditor
```

<a id="sym-1053189"></a>

## SInViewportDetails::GenerateListRow

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 406 · function

```
TSharedRef<ITableRow> SInViewportDetails::GenerateListRow(TSharedPtr<IDetailTreeNode> InItem,const TSharedRef<STableViewBase> & InOwningTable)
```

AST · строки 406–412

```
408 Возвращает SNew(SInViewportDetailsRow, InOwningTable) .InNode(InItem) .InDetailsView(SharedThis(this))
```

<a id="sym-1053190"></a>

## SInViewportDetails::StartDraggingDetails

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 414 · function

```
FReply SInViewportDetails::StartDraggingDetails(FVector2D InTabGrabScreenSpaceOffset,const FPointerEvent & MouseEvent)
```

AST · строки 414–430

```
416 Объявляет — FOnInViewportUIDropped OnUIDropped = FOnInViewportUIDropped::CreateSP(this, &SInViewportDetails::FinishDraggingDetails);
418 Объявляет — TSharedRef<FInViewportUIDragOperation> DragDropOperation = FInViewportUIDragOperation::New( SharedThis(this), InTabGrabScreenSpaceOffset, GetDesiredSize(), OnUIDropped );
425 Если (OwningViewport.IsValid())
427   Вызывает OwningViewport.Pin()->ToggleInViewportContextMenu()
429 Возвращает FReply::Handled().BeginDragDrop(DragDropOperation)
```

<a id="sym-1053191"></a>

## SInViewportDetails::FinishDraggingDetails

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 432 · function

```
void SInViewportDetails::FinishDraggingDetails(const FVector2D InLocation)
```

AST · строки 432–439

```
434 Если (OwningViewport.IsValid())
436   Вызывает OwningViewport.Pin()->UpdateInViewportMenuLocation(InLocation)
437   Вызывает OwningViewport.Pin()->ToggleInViewportContextMenu()
```

<a id="sym-1053192"></a>

## SInViewportDetailsHeader::Construct

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 441 · function

```
void SInViewportDetailsHeader::Construct(const FArguments & InArgs)
```

AST · строки 441–453

```
443 Записывает в ParentPtr значение InArgs._Parent
444 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("PropertyTable.InViewport.Header")) .Padding(FMargin(8.0f, 5.0f)) [ InArgs._Content.Widget ] ]
```

<a id="sym-1053193"></a>

## SInViewportDetailsHeader::OnDragDetected

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 455 · function

```
FReply SInViewportDetailsHeader::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 455–467

```
458 Объявляет — const FVector2D TabGrabScreenSpaceOffset = MouseEvent.GetScreenSpacePosition() - MyGeometry.GetAbsolutePosition();
460 Объявляет — TSharedPtr<SInViewportDetails> PinnedParent = ParentPtr.Pin();
461 Если (PinnedParent.IsValid())
463   Возвращает PinnedParent->StartDraggingDetails(TabGrabScreenSpaceOffset, MouseEvent)
466 Возвращает FReply::Unhandled()
```

<a id="sym-1053194"></a>

## SInViewportDetailsHeader::CreateDragDropOperation

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 469 · function

```
TSharedPtr<class FDragDropOperation> SInViewportDetailsHeader::CreateDragDropOperation()
```

AST · строки 469–474

```
471 Объявляет — TSharedPtr<FDragDropOperation> Operation = MakeShareable(new FDragDropOperation());
473 Возвращает Operation
```

<a id="sym-1053195"></a>

## SInViewportDetailsToolbar::Construct

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 476 · function

```
void SInViewportDetailsToolbar::Construct(const FArguments & InArgs)
```

AST · строки 476–513

```
478 Объявляет — TSharedPtr<SInViewportDetails> Parent = InArgs._Parent;
479 Если (!Parent.IsValid())
481   Завершает вызов без значения
483 Объявляет — const FName ToolBarName = GetQuickActionMenuName(Parent->GetSelectedActorInEditor()->GetClass());
484 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
485 Объявляет — UToolMenu* FoundMenu = ToolMenus->FindMenu(ToolBarName);
487 Если (!FoundMenu || !FoundMenu->IsRegistered())
489   Записывает в FoundMenu значение ToolMenus->RegisterMenu(ToolBarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar)
492 Объявляет — FToolMenuContext MenuContext;
494 Объявляет — UQuickActionMenuContext* ToolbarMenuContext = NewObject<UQuickActionMenuContext>(FoundMenu);
495 Объявляет — TWeakPtr<ILevelEditor> ParentLevelEditor = Parent->ParentLevelEditor;
496 Если (ParentLevelEditor.IsValid())
498   Записывает в ToolbarMenuContext->CurrentSelection значение ParentLevelEditor.Pin()->GetElementSelectionSet()
500 Вызывает MenuContext.AddObject(ToolbarMenuContext)
501 Записывает в Parent->GeneratedToolbarMenu значение ToolMenus->GenerateMenu(ToolBarName, MenuContext)
504 Записывает в Parent->GeneratedToolbarMenu->StyleName значение "InViewportToolbar"
505 Записывает в Parent->GeneratedToolbarMenu->bToolBarIsFocusable значение false
506 Записывает в Parent->GeneratedToolbarMenu->bToolBarForceSmallIcons значение true
507 Объявляет — TSharedRef< class SWidget > ToolBarWidget = ToolMenus->GenerateWidget(Parent->GeneratedToolbarMenu.Get());
509 Операция — ChildSlot [ ToolBarWidget ]
```

<a id="sym-1053196"></a>

## SInViewportDetailsToolbar::GetQuickActionMenuName

Source/Editor/LevelEditor/Private/SInViewportDetails.cpp, строка 515 · function

```
FName SInViewportDetailsToolbar::GetQuickActionMenuName(UClass * InClass)
```

Возвращает результат FName с аргументами "LevelEditor.InViewportPanel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–518

```
517 Возвращает FName("LevelEditor.InViewportPanel")
```

<a id="sym-1053197"></a>

## SInViewportDetails::SLATE_BEGIN_ARGS

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 35 · function

```
SInViewportDetails::SLATE_BEGIN_ARGS(SInViewportDetails)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1053198"></a>

## SInViewportDetails::SLATE_ARGUMENT

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 36 · prototype

```
SInViewportDetails::SLATE_ARGUMENT(TSharedPtr<class SEditorViewport>,InOwningViewport)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1053199"></a>

## SInViewportDetails::GenerateWidget

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 42 · prototype

```
void SInViewportDetails::GenerateWidget()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053177)

<a id="sym-1053200"></a>

## SInViewportDetails::GetHeaderVisibility

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 44 · prototype

```
EVisibility SInViewportDetails::GetHeaderVisibility() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053178)

<a id="sym-1053201"></a>

## SInViewportDetails::MakeDetailsWidget

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 45 · prototype

```
TSharedRef<SWidget> SInViewportDetails::MakeDetailsWidget()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053179)

<a id="sym-1053202"></a>

## SInViewportDetails::~SInViewportDetails

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 46 · prototype

```
SInViewportDetails::~SInViewportDetails()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053180)

<a id="sym-1053203"></a>

## SInViewportDetails::SetObjects

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 53 · prototype

```
void SInViewportDetails::SetObjects(const TArray<UObject * > & InObjects,bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053181)

Комментарий исходника

```
Sets the objects to be viewed by the details panel

@param InObjects	The objects to set
```

<a id="sym-1053204"></a>

## SInViewportDetails::PostUndo

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 56 · prototype

```
void SInViewportDetails::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053183)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-1053205"></a>

## SInViewportDetails::PostRedo

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 57 · prototype

```
void SInViewportDetails::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053184)

<a id="sym-1053206"></a>

## SInViewportDetails::StartDraggingDetails

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 59 · prototype

```
FReply SInViewportDetails::StartDraggingDetails(FVector2D InTabGrabScreenSpaceOffset,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053190)

<a id="sym-1053207"></a>

## SInViewportDetails::FinishDraggingDetails

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 60 · prototype

```
void SInViewportDetails::FinishDraggingDetails(const FVector2D InLocation)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053191)

<a id="sym-1053208"></a>

## SInViewportDetails::GetColumnSizeData

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 61 · function

```
FDetailColumnSizeData & SInViewportDetails::GetColumnSizeData()
```

Границы Ctags · строки 61–61

```
61 Возвращает ColumnSizeData
```

<a id="sym-1053209"></a>

## SInViewportDetails::GetSelectedActorInEditor

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 62 · prototype

```
AActor * SInViewportDetails::GetSelectedActorInEditor() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053186)

<a id="sym-1053210"></a>

## SInViewportDetails::GetGeneratedToolbarMenu

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 63 · prototype

```
UToolMenu * SInViewportDetails::GetGeneratedToolbarMenu() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053187)

<a id="sym-1053211"></a>

## SInViewportDetails::GetActorContext

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 68 · prototype

```
AActor * SInViewportDetails::GetActorContext() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053188)

<a id="sym-1053212"></a>

## SInViewportDetails::GenerateListRow

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 69 · prototype

```
TSharedRef<ITableRow> SInViewportDetails::GenerateListRow(TSharedPtr<IDetailTreeNode> InItem,const TSharedRef<STableViewBase> & InOwningTable)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053189)

<a id="sym-1053213"></a>

## SInViewportDetails::OnEditorSelectionChanged

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 70 · prototype

```
void SInViewportDetails::OnEditorSelectionChanged(UObject * Object)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053185)

<a id="sym-1053214"></a>

## SInViewportDetailsHeader::SLATE_BEGIN_ARGS

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 87 · function

```
SInViewportDetailsHeader::SLATE_BEGIN_ARGS(SInViewportDetailsHeader)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1053215"></a>

## SInViewportDetailsHeader::SLATE_DEFAULT_SLOT

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 88 · prototype

```
SInViewportDetailsHeader::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1053216"></a>

## SInViewportDetailsHeader::OnMouseButtonDown

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 94 · function

```
FReply SInViewportDetailsHeader::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 94–97

```
96 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-1053217"></a>

## SInViewportDetailsHeader::OnDragDetected

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 100 · prototype

```
FReply SInViewportDetailsHeader::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053193)

<a id="sym-1053218"></a>

## SInViewportDetailsHeader::CreateDragDropOperation

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 101 · prototype

```
TSharedPtr<class FDragDropOperation> SInViewportDetailsHeader::CreateDragDropOperation()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053194)

<a id="sym-1053219"></a>

## SInViewportDetailsToolbar::SLATE_BEGIN_ARGS

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 110 · function

```
SInViewportDetailsToolbar::SLATE_BEGIN_ARGS(SInViewportDetailsToolbar)
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-1053220"></a>

## SInViewportDetailsToolbar::SLATE_ARGUMENT

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 111 · prototype

```
SInViewportDetailsToolbar::SLATE_ARGUMENT(TSharedPtr<SInViewportDetails>,Parent)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1053221"></a>

## SInViewportDetailsToolbar::GetQuickActionMenuName

Source/Editor/LevelEditor/Private/SInViewportDetails.h, строка 115 · prototype

```
FName SInViewportDetailsToolbar::GetQuickActionMenuName(UClass * InClass)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053196)

<a id="sym-1053222"></a>

## __anonb295f6960102

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 118 · function

```
__anonb295f6960102(IConsoleVariable* )
```

Лямбда AST · строки 118–124

```
117 Захват лямбды — []
119 Если (FModuleManager::Get().IsModuleLoaded(LevelEditorModuleName))
121   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(LevelEditorModuleName);
122   Вызывает LevelEditorModule.RefreshLevelEditorOutliners()
```

<a id="sym-1053223"></a>

## SLevelEditor::SLevelEditor

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 126 · function

```
SLevelEditor::SLevelEditor()
```

AST · строки 126–139

```
127 Инициализирует — : World(nullptr) , bNeedsRefresh(false) // Ensure the Actor main menu has a default label before the first selection change. , CachedViewportContextMenuTitle(FLevelEditorContextMenu::GetContextMenuTitle(ELevelEditorMenuContext::MainMenu, nullptr))
132 Если (UModeManagerInteractiveToolsContext* const ModeManagerInteractiveToolsContext = SLevelEditor::GetEditorModeManager().GetInteractiveToolsContext())
135   Вызывает ModeManagerInteractiveToolsContext->SetViewportInteractionsEnabled(true)
137   Вызывает ModeManagerInteractiveToolsContext->OnBuildViewportInteractions().AddRaw(this, &SLevelEditor::RegisterViewportInteractions)
```

<a id="sym-1053224"></a>

## SLevelEditor::BindCommands

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 141 · function

```
void SLevelEditor::BindCommands()
```

AST · строки 141–245

```
143 Записывает в LevelEditorCommands значение MakeShareable( new FUICommandList )
145 Объявляет — const FLevelEditorCommands& Actions = FLevelEditorCommands::Get();
148 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>( LevelEditorModuleName );
151 Вызывает LevelEditorCommands->Append( LevelEditorModule.GetGlobalLevelEditorActions() )
154 Вызывает LevelEditorCommands->Append( FPlayWorldCommands::GlobalPlayWorldActions.ToSharedRef() )
156 Вызывает LevelEditorCommands->MapAction( Actions.EditAsset, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::EditAsset_Clicked, EToolkitMode::Standalone, TWeakPtr< SLevelEditor >( SharedThis( this ) ), true ), FCanExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::EditAsset_CanExecute ) )
161 Вызывает LevelEditorCommands->MapAction( Actions.EditAssetNoConfirmMultiple, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::EditAsset_Clicked, EToolkitMode::Standalone, TWeakPtr< SLevelEditor >( SharedThis( this ) ), false ), FCanExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::EditAsset_CanExecute ) )
166 Вызывает LevelEditorCommands->MapAction( Actions.OpenSelectionInPropertyMatrix, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::OpenSelectionInPropertyMatrix_Clicked ), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(&FLevelEditorActionCallbacks::OpenSelectionInPropertyMatrix_IsVisible))
173 Вызывает LevelEditorCommands->MapAction( Actions.CheckOutProjectSettingsConfig, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::CheckOutProjectSettingsConfig ) )
177 Вызывает LevelEditorCommands->MapAction( Actions.OpenLevelBlueprint, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::OpenLevelBlueprint, TWeakPtr< SLevelEditor >( SharedThis( this ) ) ) )
181 Вызывает LevelEditorCommands->MapAction( Actions.CreateBlankBlueprintClass, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::CreateBlankBlueprintClass ) )
185 Вызывает LevelEditorCommands->MapAction( Actions.ConvertSelectionToBlueprint, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::ConvertSelectedActorsIntoBlueprintClass ), FCanExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::CanConvertSelectedActorsIntoBlueprintClass ) )
190 Вызывает LevelEditorCommands->MapAction( Actions.OpenPlaceActors, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::OpenPlaceActors) )
194 Вызывает LevelEditorCommands->MapAction( Actions.OpenContentBrowser, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::OpenContentBrowser ) )
198 Вызывает LevelEditorCommands->MapAction( Actions.ImportContent, FExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::ImportContent))
202 Вызывает LevelEditorCommands->MapAction( Actions.ToggleVR, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::ToggleVR ), FCanExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::ToggleVR_CanExecute ), FIsActionChecked::CreateStatic( &FLevelEditorActionCallbacks::ToggleVR_IsChecked ), FIsActionButtonVisible::CreateStatic(&FLevelEditorActionCallbacks::ToggleVR_IsButtonActive))
209 Вызывает LevelEditorCommands->MapAction( Actions.WorldProperties, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::OnShowWorldProperties, TWeakPtr< SLevelEditor >( SharedThis( this ) ) ) )
213 Вызывает LevelEditorCommands->MapAction( FEditorViewportCommands::Get().FocusAllViewportsToSelection, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::ExecuteExecCommand, FString( TEXT("CAMERA ALIGN") ) ) )
218 Вызывает LevelEditorCommands->MapAction( FEditorViewportCommands::Get().FocusViewportToSelection, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::ExecuteExecCommand, FString( TEXT("CAMERA ALIGN ACTIVEVIEWPORTONLY") ) ) )
223 Вызывает LevelEditorCommands->MapAction( FEditorViewportCommands::Get().FocusOutlinerToSelection, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::OnFocusOutlinerToSelection, TWeakPtr< SLevelEditor >( SharedThis( this ) ) ) )
228 Вызывает LevelEditorCommands->MapAction( FEditorViewportCommands::Get().FocusOutlinerToContextFolder, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::OnFocusOutlinerToContextFolder, TWeakPtr< SLevelEditor >( SharedThis( this ) ) ) )
233 Вызывает LevelEditorCommands->MapAction( FLevelViewportCommands::Get().ToggleViewportToolbar, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::OnToggleShowViewportToolbar ), FCanExecuteAction(), FIsActionChecked::CreateStatic( &FLevelEditorActionCallbacks::IsViewportToolbarVisible ) )
240 Если (FPlayWorldCommands::GlobalPlayWorldActions.IsValid())
242   Объявляет — FUICommandList& PlayWorldActionList = *FPlayWorldCommands::GlobalPlayWorldActions;
243   Вызывает PlayWorldActionList.MapAction(Actions.RecompileGameCode, *LevelEditorCommands->GetActionForCommand(Actions.RecompileGameCode))
```

<a id="sym-1053225"></a>

## SLevelEditor::RegisterMenus

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 247 · function

```
void SLevelEditor::RegisterMenus()
```

AST · строки 247–252

```
249 Вызывает FLevelEditorMenu::RegisterLevelEditorMenus()
250 Вызывает FLevelEditorToolBar::RegisterLevelEditorToolBar(LevelEditorCommands.ToSharedRef(), SharedThis(this))
251 Вызывает FLevelEditorToolBar::RegisterLevelEditorSecondaryModeToolbar()
```

<a id="sym-1053226"></a>

## SLevelEditor::Construct

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 254 · function

```
void SLevelEditor::Construct(const SLevelEditor::FArguments & InArgs)
```

AST · строки 254–326

```
256 Записывает в ActorDetailsSCSEditorUICustomization значение FActorDetailsSCSEditorUICustomization::NewInstance()
261 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked< FLevelEditorModule >( LevelEditorModuleName );
262 Вызывает LevelEditorModule.OnTitleBarMessagesChanged().AddRaw( this, &SLevelEditor::ConstructTitleBarMessages )
264 Вызывает GetMutableDefault<UEditorExperimentalSettings>()->OnSettingChanged().AddRaw(this, &SLevelEditor::HandleExperimentalSettingChanged)
266 Вызывает BindCommands()
270 Вызывает RefreshEditorModeCommands()
272 Вызывает RegisterMenus()
275 Если (GEditor != nullptr)
277   Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
279     Вызывает AssetEditorSubsystem->OnEditorModesChanged().AddRaw(this, &SLevelEditor::EditorModeCommandsChanged)
284 Если (GEditor != nullptr)
286   Вызывает GEditor->GetEditorWorldContext(true).AddRef(World)
289   Вызывает World->ShaderPlatformChanged(GEditor->GetActiveShaderPlatform())
291   Записывает в LevelActorDeletedHandle значение GEditor->OnLevelActorDeleted().AddSP(this, &SLevelEditor::OnLevelActorDeleted)
292   Записывает в LevelActorOuterChangedHandle значение GEditor->OnLevelActorOuterChanged().AddSP(this, &SLevelEditor::OnLevelActorOuterChanged)
295 Записывает в PreviewPlatformChangedHandle значение GEditor->OnPreviewShaderPlatformChanged().AddLambda([this](EShaderPlatform NewShaderPlatform) { // Do one recapture if atleast one ReflectionComponent is dirty // BuildReflectionCapturesOnly_Execute in LevelEditorActions relies on this happening on toggle between SM5->ES31. If you remove this, update that code! ERHIFeatureLevel::Type NewFeatureLevel = GetMaxSupportedFeatureLevel(NewShaderPlatform); if (World->NumUnbuiltReflectionCaptures >= 1 && NewFeatureLevel == ERHIFeatureLevel::ES3_1 && GEditor != nullptr) { GEditor->BuildReflectionCaptures(); } World->ShaderPlatformChanged(NewShaderPlatform, true); })
308 Объявляет — using namespace UE::Editor::DataStorage;
309 Объявляет — using namespace UE::Editor::DataStorage::Scope;
310 Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
312   Записывает в LevelEditorScopeRow значение Storage->AddScopeRow(TEXT("Level Editor"))
313   Вызывает Storage->SetParentScope(LevelEditorScopeRow, GetCurrentScope())
316 Вызывает FEditorDelegates::MapChange.AddRaw(this, &SLevelEditor::HandleEditorMapChange)
317 Вызывает FEditorDelegates::OnAssetsDeleted.AddRaw(this, &SLevelEditor::HandleAssetsDeleted)
319 Вызывает HandleEditorMapChange(MapChangeEventFlags::NewMap)
322 Вызывает SceneOutlinerDisplayNames.Add(LevelEditorTabIds::LevelEditorSceneOutliner, NSLOCTEXT("LevelEditorTabs", "LevelEditorSceneOutliner", "Outliner 1"))
323 Вызывает SceneOutlinerDisplayNames.Add(LevelEditorTabIds::LevelEditorSceneOutliner2, NSLOCTEXT("LevelEditorTabs", "LevelEditorSceneOutliner2", "Outliner 2"))
324 Вызывает SceneOutlinerDisplayNames.Add(LevelEditorTabIds::LevelEditorSceneOutliner3, NSLOCTEXT("LevelEditorTabs", "LevelEditorSceneOutliner3", "Outliner 3"))
325 Вызывает SceneOutlinerDisplayNames.Add(LevelEditorTabIds::LevelEditorSceneOutliner4, NSLOCTEXT("LevelEditorTabs", "LevelEditorSceneOutliner4", "Outliner 4"))
```

<a id="sym-1053227"></a>

## SLevelEditor::Construct::__anonb295f6960202

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 296 · function

```
SLevelEditor::Construct::__anonb295f6960202(EShaderPlatform NewShaderPlatform)
```

Лямбда AST · строки 296–305

```
295 Захват лямбды — [this]
299 Объявляет — ERHIFeatureLevel::Type NewFeatureLevel = GetMaxSupportedFeatureLevel(NewShaderPlatform);
300 Если (World->NumUnbuiltReflectionCaptures >= 1 && NewFeatureLevel == ERHIFeatureLevel::ES3_1 && GEditor != nullptr)
302   Вызывает GEditor->BuildReflectionCaptures()
304 Вызывает World->ShaderPlatformChanged(NewShaderPlatform, true)
```

<a id="sym-1053228"></a>

## SLevelEditor::Initialize

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 328 · function

```
void SLevelEditor::Initialize(const TSharedRef<SDockTab> & OwnerTab,const TSharedRef<SWindow> & OwnerWindow)
```

AST · строки 328–420

```
331 Объявляет — UE::Editor::DataStorage::Scope::FPushScopeGuard PushScopeGuard(LevelEditorScopeRow);
333 Записывает в SelectedElements значение NewObject<UTypedElementSelectionSet>(GetTransientPackage(), NAME_None, RF_Transactional)
334 Вызывает SelectedElements->AddToRoot()
338 Объявляет — TUniquePtr<FActorElementLevelEditorSelectionCustomization> ActorCustomization = MakeUnique<FActorElementLevelEditorSelectionCustomization>();
339 Вызывает ActorCustomization->SetToolkitHost(this)
340 Вызывает SelectedElements->RegisterInterfaceCustomizationByTypeName(NAME_Actor, MoveTemp(ActorCustomization))
343 Объявляет — TUniquePtr<FComponentElementLevelEditorSelectionCustomization> ComponentCustomization = MakeUnique<FComponentElementLevelEditorSelectionCustomization>();
344 Вызывает ComponentCustomization->SetToolkitHost(this)
345 Вызывает SelectedElements->RegisterInterfaceCustomizationByTypeName(NAME_Components, MoveTemp(ComponentCustomization))
348 Объявляет — TUniquePtr<FSMInstanceElementLevelEditorSelectionCustomization> SMInstanceCustomization = MakeUnique<FSMInstanceElementLevelEditorSelectionCustomization>();
349 Вызывает SMInstanceCustomization->SetToolkitHost(this)
350 Вызывает SelectedElements->RegisterInterfaceCustomizationByTypeName(NAME_SMInstance, MoveTemp(SMInstanceCustomization))
354 Вызывает GUnrealEd->GetSelectedActors()->SetElementSelectionSet(SelectedElements)
355 Вызывает GUnrealEd->GetSelectedComponents()->SetElementSelectionSet(SelectedElements)
358 Вызывает FSMInstanceElementIdMap::Get().OnInstancePreRemoval().AddSP(this, &SLevelEditor::OnIsmInstanceRemoving)
360 Записывает в CommonActions значение NewObject<ULevelEditorCommonActions>()
361 Вызывает CommonActions->AddToRoot()
365 Объявляет — TUniquePtr<FActorElementLevelEditorCommonActionsCustomization> ActorCustomization = MakeUnique<FActorElementLevelEditorCommonActionsCustomization>();
366 Вызывает ActorCustomization->SetToolkitHost(this)
367 Вызывает CommonActions->RegisterInterfaceCustomizationByTypeName(NAME_Actor, MoveTemp(ActorCustomization))
370 Объявляет — TUniquePtr<FComponentElementLevelEditorCommonActionsCustomization> ComponentCustomization = MakeUnique<FComponentElementLevelEditorCommonActionsCustomization>();
371 Вызывает ComponentCustomization->SetToolkitHost(this)
372 Вызывает CommonActions->RegisterInterfaceCustomizationByTypeName(NAME_Components, MoveTemp(ComponentCustomization))
375 Объявляет — TUniquePtr<FActorFolderElementLevelEditorCommonActionsCustomization> FolderCustomization = MakeUnique<FActorFolderElementLevelEditorCommonActionsCustomization>();
376 Вызывает FolderCustomization->SetToolkitHost(this)
377 Вызывает CommonActions->RegisterInterfaceCustomizationByTypeName(UE::Editor::ActorFolders::NAME_ActorFolder, MoveTemp(FolderCustomization))
381 Вызывает OwnerTab->SetLabel( TAttribute<FText>( this, &SLevelEditor::GetTabTitle) )
382 Вызывает OwnerTab->SetTabLabelSuffix(TAttribute<FText>(this, &SLevelEditor::GetTabSuffix))
384 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked< FLevelEditorModule >(LevelEditorModuleName);
386 Вызывает FModuleManager::Get().LoadModuleChecked("StatusBar")
388 Вызывает LevelEditorModule.OnElementSelectionChanged().AddSP(this, &SLevelEditor::OnElementSelectionChanged)
389 Вызывает LevelEditorModule.OnActorSelectionChanged().AddSP(this, &SLevelEditor::OnActorSelectionChanged)
390 Вызывает LevelEditorModule.OnOverridePropertyEditorSelection().AddSP(this, &SLevelEditor::OnOverridePropertyEditorSelection)
392 Объявляет — TSharedRef<SWidget> ContentArea = RestoreContentArea( OwnerTab, OwnerWindow );
394 Вызывает FLevelEditorMenu::MakeLevelEditorMenu(LevelEditorCommands, SharedThis(this))
397 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ ContentArea ] +SVerticalBox::Slot() .Padding(0.0f, 2.0f, 0.0f, 0.0f) .AutoHeight() [ GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->MakeStatusBarWidget(GetStatusBarName(), OwnerTab) ] ]
413 Вызывает RegisterStatusBarTools()
415 Записывает в TtileBarMessageBox значение SNew(SHorizontalBox)
417 Вызывает ConstructTitleBarMessages()
419 Вызывает OnLayoutHasChanged()
```

<a id="sym-1053229"></a>

## SLevelEditor::ConstructTitleBarMessages

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 422 · function

```
void SLevelEditor::ConstructTitleBarMessages()
```

AST · строки 422–441

```
424 Вызывает TtileBarMessageBox->ClearChildren()
426 Объявляет — const IMainFrameModule& MainFrameModule = FModuleManager::GetModuleChecked<IMainFrameModule>(MainFrameModuleName);
427 Объявляет — const FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked< FLevelEditorModule >(LevelEditorModuleName);
429 Объявляет — TArray<FMainFrameDeveloperTool> Tools;
430 Перебор — for (const TPair<FName, FLevelEditorModule::FTitleBarItem>& Item : LevelEditorModule.GetTitleBarItems())
432   Вызывает Tools.Add({Item.Value.Visibility, Item.Value.Label, Item.Value.Value})
435 Операция — TtileBarMessageBox->AddSlot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) [ MainFrameModule.MakeDeveloperTools( Tools ) ]
```

<a id="sym-1053230"></a>

## SLevelEditor::~SLevelEditor

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 444 · function

```
SLevelEditor::~SLevelEditor()
```

AST · строки 444–520

```
448 Объявляет — using namespace UE::Editor::DataStorage;
449 Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
451   Вызывает Storage->RemoveScopeRow(LevelEditorScopeRow)
453 Записывает в LevelEditorScopeRow значение InvalidRowHandle
456 Записывает в ActorDetailsSCSEditorUICustomization значение nullptr
459 Вызывает FToolkitManager::Get().OnToolkitHostDestroyed( this )
460 Вызывает HostedToolkits.Reset()
463 Вызывает GetEditorModeManager().SetDefaultMode(FBuiltinEditorModes::EM_Default)
464 Вызывает GetEditorModeManager().DeactivateAllModes()
466 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked< FLevelEditorModule >( LevelEditorModuleName );
467 Вызывает LevelEditorModule.OnTitleBarMessagesChanged().RemoveAll( this )
469 Если (UObjectInitialized())
471   Вызывает GetMutableDefault<UEditorExperimentalSettings>()->OnSettingChanged().RemoveAll(this)
472   Вызывает GetMutableDefault<UEditorPerProjectUserSettings>()->OnUserSettingChanged().RemoveAll(this)
475 Вызывает FEditorDelegates::OnAssetsDeleted.RemoveAll(this)
476 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
478 Если (GEngine)
480   Вызывает CastChecked<UEditorEngine>(GEngine)->OnPreviewShaderPlatformChanged().Remove(PreviewPlatformChangedHandle)
483 Если (GEditor)
485   Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
487     Вызывает AssetEditorSubsystem->OnEditorModesChanged().RemoveAll(this)
489   Вызывает GEditor->OnLevelActorDeleted().Remove(LevelActorDeletedHandle)
490   Вызывает GEditor->OnLevelActorOuterChanged().Remove(LevelActorOuterChangedHandle)
491   Вызывает GEditor->GetEditorWorldContext(true).RemoveRef(World)
495 Если (UObjectInitialized())
497   Если (!SelectedElements->HasAnyFlags(RF_BeginDestroyed | RF_FinishDestroyed))
499     Вызывает SelectedElements->ClearSelection(FTypedElementSelectionOptions())
501   Вызывает SelectedElements->OnPreChange().Clear()
502   Вызывает SelectedElements->OnChanged().Clear()
503   Вызывает SelectedElements->RemoveFromRoot()
504   Записывает в SelectedElements значение nullptr
506   Вызывает CommonActions->RemoveFromRoot()
507   Записывает в CommonActions значение nullptr
509 Если (GUnrealEd)
511   Вызывает GUnrealEd->GetSelectedActors()->SetElementSelectionSet(nullptr)
512   Вызывает GUnrealEd->GetSelectedComponents()->SetElementSelectionSet(nullptr)
515 Если (UModeManagerInteractiveToolsContext* const ModeManagerInteractiveToolsContext = SLevelEditor::GetEditorModeManager().GetInteractiveToolsContext())
518   Вызывает ModeManagerInteractiveToolsContext->OnBuildViewportInteractions().RemoveAll(this)
```

<a id="sym-1053231"></a>

## SLevelEditor::GetTabTitle

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 522 · function

```
FText SLevelEditor::GetTabTitle() const
```

AST · строки 522–527

```
524 Объявляет — const IMainFrameModule& MainFrameModule = FModuleManager::GetModuleChecked< IMainFrameModule >( MainFrameModuleName );
526 Возвращает FText::FromString(MainFrameModule.GetLoadedLevelName())
```

<a id="sym-1053232"></a>

## SLevelEditor::GetTabSuffix

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 529 · function

```
FText SLevelEditor::GetTabSuffix() const
```

AST · строки 529–533

```
531 Объявляет — const bool bDirtyState = World && World->GetCurrentLevel()->GetOutermost()->IsDirty();
532 Возвращает bDirtyState ? FText::FromString(TEXT("*")) : FText::GetEmpty()
```

<a id="sym-1053233"></a>

## SLevelEditor::HasActivePlayInEditorViewport

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 535 · function

```
bool SLevelEditor::HasActivePlayInEditorViewport() const
```

AST · строки 535–576

```
538 Цикл — for( int32 TabIndex = 0; TabIndex < ViewportTabs.Num(); ++TabIndex )
540   Объявляет — TWeakPtr<FLevelViewportTabContent> ViewportTab = ViewportTabs[ TabIndex ];
542   Если (ViewportTab.IsValid())
545     Объявляет — const TMap< FName, TSharedPtr< IEditorViewportLayoutEntity > >* LevelViewports = ViewportTab.Pin()->GetViewports();
547     Если (LevelViewports != NULL)
550       Перебор — for (auto& Pair : *LevelViewports)
552         Объявляет — TSharedPtr<ILevelViewportLayoutEntity> ViewportEntity = StaticCastSharedPtr<ILevelViewportLayoutEntity>(Pair.Value);
553         Если (ViewportEntity.IsValid() && ViewportEntity->IsPlayInEditorViewportActive())
555           Возвращает true
563 Перебор — for( const TWeakPtr< SLevelViewport >& StandaloneViewportWeakPtr : StandaloneViewports )
565   Объявляет — const TSharedPtr< SLevelViewport > Viewport = StandaloneViewportWeakPtr.Pin();
566   Если ( Viewport.IsValid() )
568     Если ( Viewport->IsPlayInEditorViewportActive() )
570       Возвращает true
575 Возвращает false
```

<a id="sym-1053234"></a>

## SLevelEditor::Tick

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 578 · function

```
void SLevelEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 578–591

```
581 Объявляет — UE::Editor::DataStorage::Scope::FPushScopeGuard PushScopeGuard(LevelEditorScopeRow);
584 Объявляет — TSharedPtr<SLevelViewport> LastActiveViewport = CachedActiveViewport.Pin();
585 Если (!LastActiveViewport || &LastActiveViewport->GetLevelViewportClient() != GCurrentLevelEditingViewportClient)
587   Объявляет — TSharedPtr<SLevelViewport> NewActiveViewport = GetActiveViewport();
588   Записывает в CachedActiveViewport значение NewActiveViewport
589   Вызывает OnActiveViewportChanged().Broadcast(LastActiveViewport, NewActiveViewport)
```

<a id="sym-1053235"></a>

## SLevelEditor::GetActiveViewport

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 593 · function

```
TSharedPtr<SLevelViewport> SLevelEditor::GetActiveViewport() const
```

AST · строки 593–659

```
596 Объявляет — TSharedPtr<SLevelViewport> FirstVisibleViewport;
599 Цикл — for( int32 TabIndex = 0; TabIndex < ViewportTabs.Num(); ++TabIndex )
601   Объявляет — TSharedPtr<FLevelViewportTabContent> ViewportTab = ViewportTabs[ TabIndex ].Pin();
603   Если (ViewportTab.IsValid())
606     Если ( ViewportTab->IsVisible() )
608       Объявляет — const TMap< FName, TSharedPtr< IEditorViewportLayoutEntity > >* LevelViewports = ViewportTab->GetViewports();
610       Если (LevelViewports != nullptr)
612         Перебор — for(auto& Pair : *LevelViewports)
614           Объявляет — TSharedPtr<SLevelViewport> Viewport = StaticCastSharedPtr<ILevelViewportLayoutEntity>(Pair.Value)->AsLevelViewport();
615           Если ( Viewport.IsValid() && Viewport->IsInForegroundTab() )
617             Если ( &Viewport->GetLevelViewportClient() == GCurrentLevelEditingViewportClient )
621               Возвращает Viewport
623             Иначе
623               Если ( !FirstVisibleViewport.IsValid() )
627                 Записывает в FirstVisibleViewport значение Viewport
637 Перебор — for( const TWeakPtr< SLevelViewport >& StandaloneViewportWeakPtr : StandaloneViewports )
639   Объявляет — const TSharedPtr< SLevelViewport > Viewport = StandaloneViewportWeakPtr.Pin();
640   Если ( Viewport.IsValid() )
642     Если ( &Viewport->GetLevelViewportClient() == GCurrentLevelEditingViewportClient )
646       Возвращает Viewport
648     Иначе
648       Если ( !FirstVisibleViewport.IsValid() )
652         Записывает в FirstVisibleViewport значение Viewport
658 Возвращает FirstVisibleViewport
```

<a id="sym-1053236"></a>

## SLevelEditor::GetParentWidget

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 662 · function

```
TSharedRef<SWidget> SLevelEditor::GetParentWidget()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 662–665

```
664 Возвращает AsShared()
```

<a id="sym-1053237"></a>

## SLevelEditor::BringToFront

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 667 · function

```
void SLevelEditor::BringToFront()
```

AST · строки 667–676

```
669 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>( LevelEditorModuleName );
670 Объявляет — TSharedPtr<SDockTab> LevelEditorTab = LevelEditorModule.GetLevelEditorInstanceTab().Pin();
671 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
672 Если (LevelEditorTabManager.IsValid() && LevelEditorTab.IsValid())
674   Вызывает LevelEditorTabManager->DrawAttention( LevelEditorTab.ToSharedRef() )
```

<a id="sym-1053238"></a>

## SLevelEditor::OnToolkitHostingStarted

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 678 · function

```
void SLevelEditor::OnToolkitHostingStarted(const TSharedRef<class IToolkit> & Toolkit)
```

AST · строки 678–692

```
684 Объявляет — TSharedPtr<FLevelEditorModeUILayer> ModeUILayer = MakeShareable(new FLevelEditorModeUILayer(this));
685 Вызывает ModeUILayer->SetSecondaryModeToolbarName(FLevelEditorToolBar::GetSecondaryModeToolbarName())
686 Вызывает HostedToolkits.Add( Toolkit )
687 Вызывает ModeUILayer->OnToolkitHostingStarted(Toolkit)
689 Вызывает ModeUILayers.Add(Toolkit->GetToolkitFName(), ModeUILayer)
691 Вызывает SecondaryModeToolbarWidget->SetContent(FLevelEditorToolBar::MakeLevelEditorSecondaryModeToolbar(LevelEditorCommands.ToSharedRef(), ModeUILayers))
```

<a id="sym-1053239"></a>

## SLevelEditor::OnToolkitHostingFinished

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 694 · function

```
void SLevelEditor::OnToolkitHostingFinished(const TSharedRef<class IToolkit> & Toolkit)
```

AST · строки 694–708

```
696 Объявляет — TSharedPtr<FLevelEditorModeUILayer> ModeUILayer;
697 Вызывает ModeUILayers.RemoveAndCopyValue(Toolkit->GetToolkitFName(), ModeUILayer)
698 Если (ModeUILayer)
700   Вызывает ModeUILayer->OnToolkitHostingFinished(Toolkit)
702 Вызывает HostedToolkits.Remove( Toolkit )
704 Вызывает SecondaryModeToolbarWidget->SetContent(FLevelEditorToolBar::MakeLevelEditorSecondaryModeToolbar(LevelEditorCommands.ToSharedRef(), ModeUILayers))
```

<a id="sym-1053240"></a>

## SLevelEditor::GetTabManager

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 710 · function

```
TSharedPtr<FTabManager> SLevelEditor::GetTabManager() const
```

AST · строки 710–715

```
712 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>( LevelEditorModuleName );
713 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
714 Возвращает LevelEditorTabManager
```

<a id="sym-1053241"></a>

## SLevelEditor::AttachSequencer

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 717 · function

```
TSharedPtr<SDockTab> SLevelEditor::AttachSequencer(TSharedPtr<SWidget> SequencerWidget,TSharedPtr<IAssetEditorInstance> NewSequencerAssetEditor)
```

AST · строки 717–777

```
719 Операция — struct Local { static void OnSequencerClosed( TSharedRef<SDockTab> DockTab, TWeakPtr<IAssetEditorInstance> InSequencerAssetEditor ) { TSharedPtr<IAssetEditorInstance> AssetEditorInstance = InSequencerAssetEditor.Pin(); if (AssetEditorInstance.IsValid()) { InSequencerAssetEditor.Pin()->CloseWindow(EAssetEditorCloseReason::AssetEditorHostClosed); } } }
732 Объявляет — static bool bIsReentrant = false;
734 Если ( !bIsReentrant )
736   Объявляет — TSharedPtr<SDockTab> Tab = TryInvokeTab(LevelEditorTabIds::Sequencer);
737   Если (Tab.IsValid())
740     Если (SequencerAssetEditor.IsValid())
743       Объявляет — TGuardValue<bool> ReentrantGuard(bIsReentrant, true);
745       Вызывает SequencerAssetEditor.Pin()->CloseWindow(EAssetEditorCloseReason::AssetEditorHostClosed)
748     Если (!FGlobalTabmanager::Get()->OnOverrideDockableAreaRestore_Handler.IsBound())
751       Вызывает Tab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateStatic(&Local::OnSequencerClosed, TWeakPtr<IAssetEditorInstance>(NewSequencerAssetEditor)))
753     Если (SequencerWidget.IsValid() && NewSequencerAssetEditor.IsValid())
755       Вызывает Tab->SetContent(SequencerWidget.ToSharedRef())
756       Записывает в SequencerWidgetPtr значение SequencerWidget
757       Записывает в SequencerAssetEditor значение NewSequencerAssetEditor
758       Если (FGlobalTabmanager::Get()->OnOverrideDockableAreaRestore_Handler.IsBound())
762         Вызывает Tab->RequestCloseTab()
765     Иначе
767       Вызывает Tab->SetContent(SNullWidget::NullWidget)
768       Вызывает Tab->RequestCloseTab()
769       Вызывает SequencerAssetEditor.Reset()
773   Возвращает Tab
776 Возвращает nullptr
```

<a id="sym-1053242"></a>

## SLevelEditor::AttachSequencer::Local::OnSequencerClosed

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 721 · function

```
void SLevelEditor::AttachSequencer::Local::OnSequencerClosed(TSharedRef<SDockTab> DockTab,TWeakPtr<IAssetEditorInstance> InSequencerAssetEditor)
```

AST · строки 721–729

```
723 Объявляет — TSharedPtr<IAssetEditorInstance> AssetEditorInstance = InSequencerAssetEditor.Pin();
725 Если (AssetEditorInstance.IsValid())
727   Вызывает InSequencerAssetEditor.Pin()->CloseWindow(EAssetEditorCloseReason::AssetEditorHostClosed)
```

<a id="sym-1053243"></a>

## SLevelEditor::GetSceneOutlinerInitializationOptions

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 779 · function

```
void SLevelEditor::GetSceneOutlinerInitializationOptions(const FName TabIdentifier,FSceneOutlinerInitializationOptions & OutInitOptions)
```

AST · строки 779–817

```
781 Записывает в OutInitOptions.bShowTransient значение true
787 Записывает в OutInitOptions.CommandList значение LevelEditorCommands
790 Объявляет — static const FName MenuName = "LevelEditor.LevelEditorSceneOutliner.ContextMenu";
791 Вызывает FLevelEditorContextMenu::RegisterAsDerivedMenu(MenuName, "SceneOutliner.DefaultContextMenuBase", FToolMenuInsert("MainSection", EToolMenuInsertType::Before))
794 Объявляет — TWeakPtr<SLevelEditor> WeakLevelEditor = SharedThis(this);
795 Вызывает OutInitOptions.ModifyContextMenu.BindLambda([=](FName& OutMenuName, FToolMenuContext& MenuContext) { OutMenuName = MenuName; if (WeakLevelEditor.IsValid()) { FLevelEditorContextMenu::InitMenuContext(MenuContext, WeakLevelEditor, ELevelEditorMenuContext::SceneOutliner); } })
806 Записывает в OutInitOptions.OutlinerIdentifier значение TabIdentifier
807 Записывает в OutInitOptions.FilterBarOptions.bHasFilterBar значение true
810 Записывает в OutInitOptions.FilterBarOptions.bUseSharedSettings значение true
812 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(LevelEditorModuleName);
814 Объявляет — TSharedPtr<FLevelEditorOutlinerSettings> OutlinerSettings = LevelEditorModule.GetLevelEditorOutlinerSettings();
815 Вызывает OutlinerSettings->GetOutlinerFilters(OutInitOptions.FilterBarOptions)
816 Записывает в OutInitOptions.FilterBarOptions.CategoryToExpand значение OutlinerSettings->GetFilterCategory(FLevelEditorOutlinerBuiltInCategories::Common())
```

<a id="sym-1053244"></a>

## SLevelEditor::GetSceneOutlinerInitializationOptions::__anonb295f6960302

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 796 · function

```
SLevelEditor::GetSceneOutlinerInitializationOptions::__anonb295f6960302(FName& OutMenuName, FToolMenuContext& MenuContext)
```

Лямбда AST · строки 796–803

```
795 Захват лямбды — [=]
797 Записывает в OutMenuName значение MenuName
799 Если (WeakLevelEditor.IsValid())
801   Вызывает FLevelEditorContextMenu::InitMenuContext(MenuContext, WeakLevelEditor, ELevelEditorMenuContext::SceneOutliner)
```

<a id="sym-1053245"></a>

## SLevelEditor::GetAllSceneOutliners

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 819 · function

```
TArray<TWeakPtr<ISceneOutliner>> SLevelEditor::GetAllSceneOutliners() const
```

AST · строки 819–824

```
821 Объявляет — TArray<TWeakPtr<ISceneOutliner>> OutValueArray;
822 Вызывает SceneOutliners.GenerateValueArray(OutValueArray)
823 Возвращает OutValueArray
```

<a id="sym-1053246"></a>

## SLevelEditor::SetMostRecentlyUsedSceneOutliner

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 826 · function

```
void SLevelEditor::SetMostRecentlyUsedSceneOutliner(FName OutlinerIdentifier)
```

AST · строки 826–837

```
828 Объявляет — TWeakPtr<ISceneOutliner> *Outliner = SceneOutliners.Find(OutlinerIdentifier);
830 Если (Outliner)
832   Если (TSharedPtr<ISceneOutliner> OutlinerPtr = Outliner->Pin())
834     Записывает в SceneOutlinerPtr значение OutlinerPtr
```

<a id="sym-1053247"></a>

## SLevelEditor::ResetMostRecentOutliner

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 839 · function

```
void SLevelEditor::ResetMostRecentOutliner()
```

AST · строки 839–853

```
842 Перебор — for(const TPair<FName, TWeakPtr<ISceneOutliner>>& Outliner : SceneOutliners)
844   Если (TSharedPtr<ISceneOutliner> OutlinerPin = Outliner.Value.Pin())
846     Записывает в SceneOutlinerPtr значение OutlinerPin
847     Завершает вызов без значения
852 Вызывает SceneOutlinerPtr.Reset()
```

<a id="sym-1053248"></a>

## SLevelEditor::RegisterViewportInteractions

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 855 · function

```
void SLevelEditor::RegisterViewportInteractions(UViewportInteractionsBehaviorSource * Source) const
```

AST · строки 855–871

```
857 Вызывает UE::Editor::ViewportInteractions::AddDefaultCameraMovementInteractions(Source)
858 Вызывает UE::Editor::ViewportInteractions::AddDefaultDragToolsInteractions(Source)
861 Вызывает Source->AddInteraction<ULevelViewportClickSelection>()
864 Вызывает Source->AddInteraction<ULevelViewportClickContextMenu>()
867 Вызывает Source->AddInteraction<ULevelViewportSetPivot>()
870 Вызывает Source->AddInteraction<ULevelViewportDoubleClick>()
```

<a id="sym-1053249"></a>

## SLevelEditor::GetMostRecentlyUsedSceneOutliner

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 873 · function

```
TSharedPtr<ISceneOutliner> SLevelEditor::GetMostRecentlyUsedSceneOutliner()
```

AST · строки 873–885

```
876 Если (TSharedPtr<ISceneOutliner> SceneOutlinerPin = SceneOutlinerPtr.Pin())
878   Возвращает SceneOutlinerPin
882 Вызывает ResetMostRecentOutliner()
884 Возвращает SceneOutlinerPtr.Pin()
```

<a id="sym-1053250"></a>

## SLevelEditor::SummonDetailsPanel

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 887 · function

```
TSharedRef<SDockTab> SLevelEditor::SummonDetailsPanel(FName TabIdentifier)
```

AST · строки 887–919

```
889 Объявляет — TSharedRef<SActorDetails> ActorDetails = StaticCastSharedRef<SActorDetails>( CreateActorDetails( TabIdentifier ) );
891 Объявляет — TWeakPtr<SActorDetails> ActorDetailsWeakPtr = ActorDetails;
893 Объявляет — const FText Label = NSLOCTEXT( "LevelEditor", "DetailsTabTitle", "Details" );
895 Объявляет — TSharedRef<SDockTab> DocTab = SNew(SDockTab) .Label( Label ) .ToolTip( IDocumentation::Get()->CreateToolTip( Label, nullptr, "Shared/LevelEditor", "DetailsTab" ) ) .OnTabDrawerClosed_Lambda([ActorDetailsWeakPtr]() { // Close the color picker if a details panel is put into a drawer since you cant visually see the properties anymore if (TSharedPtr<SColorPicker> ColorPicker = GetColorPicker()) { if (ColorPicker->GetOptionalOwningDetailsView().IsValid()) { DestroyColorPicker(); } } }) [ SNew( SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Panel")) .AddMetaData<FTutorialMetaData>(FTutorialMetaData(TEXT("ActorDetails"), TEXT("LevelEditorSelectionDetails"))) [ ActorDetails ] ];
918 Возвращает DocTab
```

<a id="sym-1053251"></a>

## SLevelEditor::SummonDetailsPanel::__anonb295f6960402

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 899 · function

```
SLevelEditor::SummonDetailsPanel::__anonb295f6960402()
```

Лямбда AST · строки 899–908

```
898 Захват лямбды — [ActorDetailsWeakPtr]
901 Если (TSharedPtr<SColorPicker> ColorPicker = GetColorPicker())
903   Если (ColorPicker->GetOptionalOwningDetailsView().IsValid())
905     Вызывает DestroyColorPicker()
```

<a id="sym-1053252"></a>

## SLevelEditor::CreateSceneOutliner

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 921 · function

```
TSharedRef<ISceneOutliner> SLevelEditor::CreateSceneOutliner(FName TabIdentifier)
```

AST · строки 921–994

```
923 Объявляет — using namespace UE::Editor::DataStorage;
925 Объявляет — TSharedPtr<ISceneOutliner> NewSceneOutlinerPtr;
927 Объявляет — ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
928 Объявляет — IUiProvider* StorageUi = GetMutableDataStorageFeature<IUiProvider>(UiFeatureName);
929 Если (Storage && StorageUi)
931   Объявляет — IUiProvider::FWidgetConstructorPtr OutSceneOutlinerConstructorPtr;
933   Объявляет — auto AssignWidgetToColumn = [&OutSceneOutlinerConstructorPtr] (IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { OutSceneOutlinerConstructorPtr = MoveTemp(WidgetConstructor); return false; };
939   Объявляет — const FName TEDSOutlinerId = FName(*CVarSetOutlinerPurposeStr->GetString());
940   Объявляет — RowHandle WidgetPurposeRow = StorageUi->FindPurpose( IUiProvider::FPurposeInfo(LevelEditorModuleName, SceneOutlinerModuleName, TEDSOutlinerId).GeneratePurposeID());
944   Если (!ensureAlwaysMsgf(Storage->IsRowAvailable(WidgetPurposeRow), TEXT("The given Outliner purpose was not found, falling back to using the base Non-TEDS Outliner")))
947     Записывает в WidgetPurposeRow значение StorageUi->FindPurpose( IUiProvider::FPurposeInfo(LevelEditorModuleName, SceneOutlinerModuleName, "ActorOutliner").GeneratePurposeID())
950   Вызывает StorageUi->CreateWidgetConstructors(WidgetPurposeRow, FMetaDataView(), AssignWidgetToColumn)
952   Если (OutSceneOutlinerConstructorPtr)
954     Объявляет — const FName NamePurposeTableName = TEXT("Editor_WidgetTable");
956     Если (RowHandle RowHandle = Storage->AddRow(Storage->FindTable(NamePurposeTableName)); Storage->IsRowAvailable(RowHandle))
959       Объявляет — UE::Editor::DataStorage::FMetaData OutlinerMetaData;
960       Вызывает OutlinerMetaData.AddImmutableData(TEXT("OutlinerIdentifier"), TabIdentifier.ToString())
963       Объявляет — const TSharedPtr<SWidget> OutlinerWidget = StorageUi->ConstructWidget(RowHandle, *OutSceneOutlinerConstructorPtr, FGenericMetaDataView(OutlinerMetaData));
964       Если (OutlinerWidget)
967         Объявляет — const FSceneOutlinerColumn* OutlinerColumn = Storage->GetColumn<FSceneOutlinerColumn>(RowHandle);
968         Если (OutlinerColumn && OutlinerColumn->Outliner.IsValid())
970           Записывает в NewSceneOutlinerPtr значение OutlinerColumn->Outliner.Pin()
978 Если (!NewSceneOutlinerPtr)
980   Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::Get().LoadModuleChecked<FSceneOutlinerModule>(SceneOutlinerModuleName);
981   Объявляет — FSceneOutlinerInitializationOptions InitOptions;
982   Вызывает GetSceneOutlinerInitializationOptions(TabIdentifier, InitOptions)
984   Записывает в NewSceneOutlinerPtr значение SceneOutlinerModule.CreateActorBrowser(InitOptions)
988 Вызывает SceneOutliners.Add(TabIdentifier, NewSceneOutlinerPtr)
991 Вызывает SetMostRecentlyUsedSceneOutliner(TabIdentifier)
993 Возвращает NewSceneOutlinerPtr.ToSharedRef()
```

<a id="sym-1053253"></a>

## SLevelEditor::CreateSceneOutliner::__anonb295f6960502

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 934 · function

```
SLevelEditor::CreateSceneOutliner::__anonb295f6960502(IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 934–937

```
933 Захват лямбды — [&OutSceneOutlinerConstructorPtr]
935 Записывает в OutSceneOutlinerConstructorPtr значение MoveTemp(WidgetConstructor)
936 Возвращает false
```

<a id="sym-1053254"></a>

## SLevelEditor::OnExtendSceneOutlinerTabContextMenu

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 996 · function

```
void SLevelEditor::OnExtendSceneOutlinerTabContextMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 996–1036

```
998 Вызывает InMenuBuilder.BeginSection("LevelEditorOutlinerContextMenu", LOCTEXT("LevelEditorOutlinerContextMenuOptions", "Outliner Tabs"))
1000 Перебор — for (const TPair<FName, FText>& OutlinerTabName : SceneOutlinerDisplayNames)
1002   Вызывает InMenuBuilder.AddMenuEntry(OutlinerTabName.Value, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([OutlinerTabName]() { FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(LevelEditorModuleName); TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager(); // Close the tab if it is already open, otherwise open it if (TSharedPtr<SDockTab> LevelEditorOutlinerTab = LevelEditorTabManager->FindExistingLiveTab(OutlinerTabName.Key)) { LevelEditorOutlinerTab->RequestCloseTab(); } else { LevelEditorTabManager->TryInvokeTab(OutlinerTabName.Key); } } ), FCanExecuteAction(), FIsActionChecked::CreateLambda([OutlinerTabName]() { FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(LevelEditorModuleName); TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager(); return LevelEditorTabManager->FindExistingLiveTab(OutlinerTabName.Key) != nullptr; } )), NAME_None, EUserInterfaceActionType::Check)
1035 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-1053255"></a>

## SLevelEditor::OnExtendSceneOutlinerTabContextMenu::__anonb295f6960602

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1007 · function

```
SLevelEditor::OnExtendSceneOutlinerTabContextMenu::__anonb295f6960602()
```

Лямбда AST · строки 1007–1020

```
1006 Захват лямбды — [OutlinerTabName]
1008 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(LevelEditorModuleName);
1009 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
1012 Если (TSharedPtr<SDockTab> LevelEditorOutlinerTab = LevelEditorTabManager->FindExistingLiveTab(OutlinerTabName.Key))
1014   Вызывает LevelEditorOutlinerTab->RequestCloseTab()
1016 Иначе
1018   Вызывает LevelEditorTabManager->TryInvokeTab(OutlinerTabName.Key)
```

<a id="sym-1053256"></a>

## SLevelEditor::OnExtendSceneOutlinerTabContextMenu::__anonb295f6960702

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1024 · function

```
SLevelEditor::OnExtendSceneOutlinerTabContextMenu::__anonb295f6960702()
```

Лямбда AST · строки 1024–1029

```
1023 Захват лямбды — [OutlinerTabName]
1025 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(LevelEditorModuleName);
1026 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
1028 Возвращает LevelEditorTabManager->FindExistingLiveTab(OutlinerTabName.Key) != nullptr
```

<a id="sym-1053257"></a>

## SLevelEditor::GetSceneOutlinerLabel

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1038 · function

```
FText SLevelEditor::GetSceneOutlinerLabel(FName SceneOutlinerTabIdentifier)
```

AST · строки 1038–1056

```
1040 Объявляет — int32 NumActiveOutliners = 0;
1041 Перебор — for (const TPair<FName, TWeakPtr<SDockTab>>& OutlinerTab : SceneOutlinerTabs)
1043   Если (OutlinerTab.Value.IsValid())
1045     Операция — ++NumActiveOutliners
1050 Если (NumActiveOutliners == 1)
1052   Возвращает NSLOCTEXT("LevelEditor", "SceneOutlinerTabTitle", "Outliner")
1055 Возвращает SceneOutlinerDisplayNames[SceneOutlinerTabIdentifier]
```

<a id="sym-1053258"></a>

## SLevelEditor::SpawnLevelEditorTab

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1059 · function

```
TSharedRef<SDockTab> SLevelEditor::SpawnLevelEditorTab(const FSpawnTabArgs & Args,FName TabIdentifier,FString InitializationPayload)
```

AST · строки 1059–1279

```
1061 Объявляет — UE::Editor::DataStorage::Scope::FPushScopeGuard PushScopeGuard(LevelEditorScopeRow);
1063 Если ( TabIdentifier == LevelEditorTabIds::LevelEditorViewport)
1065   Возвращает this->BuildViewportTab( NSLOCTEXT("LevelViewportTypes", "LevelEditorViewport", "Viewport 1"), TEXT("Viewport 1"), InitializationPayload )
1067 Иначе
1067   Если ( TabIdentifier == LevelEditorTabIds::LevelEditorViewport_Clone1)
1069     Возвращает this->BuildViewportTab( NSLOCTEXT("LevelViewportTypes", "LevelEditorViewport_Clone1", "Viewport 2"), TEXT("Viewport 2"), InitializationPayload )
1071   Иначе
1071     Если ( TabIdentifier == LevelEditorTabIds::LevelEditorViewport_Clone2)
1073       Возвращает this->BuildViewportTab( NSLOCTEXT("LevelViewportTypes", "LevelEditorViewport_Clone2", "Viewport 3"), TEXT("Viewport 3"), InitializationPayload )
1075     Иначе
1075       Если ( TabIdentifier == LevelEditorTabIds::LevelEditorViewport_Clone3)
1077         Возвращает this->BuildViewportTab( NSLOCTEXT("LevelViewportTypes", "LevelEditorViewport_Clone3", "Viewport 4"), TEXT("Viewport 4"), InitializationPayload )
1079       Иначе
1079         Если ( TabIdentifier == TEXT("LevelEditorSelectionDetails") || TabIdentifier == TEXT("LevelEditorSelectionDetails2") || TabIdentifier == TEXT("LevelEditorSelectionDetails3") || TabIdentifier == TEXT("LevelEditorSelectionDetails4") )
1081           Возвращает SummonDetailsPanel( TabIdentifier )
1083         Иначе
1083           Если (TabIdentifier == LevelEditorTabIds::PlacementBrowser)
1085             Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(NSLOCTEXT("LevelEditor", "PlacementBrowserTitle", "Place Actors")) .AddMetaData<FTutorialMetaData>(FTutorialMetaData(TEXT("PlacementBrowser"), TEXT("PlacementBrowser")));
1089             Вызывает DockTab->SetContent(IPlacementModeModule::Get().CreatePlacementModeBrowser(DockTab))
1091             Возвращает DockTab
1093           Иначе
1093             Если ( TabIdentifier == LevelEditorTabIds::LevelEditorBuildAndSubmit )
1095               Объявляет — TSharedRef<SLevelEditorBuildAndSubmit> NewBuildAndSubmit = SNew( SLevelEditorBuildAndSubmit, SharedThis( this ) );
1097               Объявляет — TSharedRef<SDockTab> NewTab = SNew( SDockTab ) .Label( NSLOCTEXT("LevelEditor", "BuildAndSubmitTabTitle", "Build and Submit") ) [ NewBuildAndSubmit ];
1103               Вызывает NewBuildAndSubmit->SetDockableTab(NewTab)
1105               Возвращает NewTab
1107             Иначе
1107               Если (TabIdentifier == LevelEditorTabIds::LevelEditorSceneOutliner || TabIdentifier == LevelEditorTabIds::LevelEditorSceneOutliner2 || TabIdentifier == LevelEditorTabIds::LevelEditorSceneOutliner3 || TabIdentifier == LevelEditorTabIds::LevelEditorSceneOutliner4)
1109                 Объявляет — TSharedRef<ISceneOutliner> SceneOutlinerRef = CreateSceneOutliner(TabIdentifier);
1111                 Объявляет — TAttribute<FText> Label = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateRaw(this, &SLevelEditor::GetSceneOutlinerLabel, TabIdentifier));
1113                 Объявляет — TSharedRef<SDockTab> SceneOutlinerTab = SNew( SDockTab ) .Label( Label ) .ToolTip( IDocumentation::Get()->CreateToolTip(NSLOCTEXT("LevelEditor", "OutlinerTabTooltip", "The Outliner lists all actors in the level by name, organized in a tree view."), nullptr, "Shared/LevelEditor", "SceneOutlinerTab" ) ) .OnExtendContextMenu(this, &SLevelEditor::OnExtendSceneOutlinerTabContextMenu) [ SNew(SBorder) .Padding( 0.f ) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) .AddMetaData<FTutorialMetaData>(FTutorialMetaData(TEXT("SceneOutliner"), TEXT("LevelEditorSceneOutliner"))) [ SceneOutlinerRef ] ];
1128                 Вызывает SceneOutlinerTabs.Add(TabIdentifier, SceneOutlinerTab)
1130                 Возвращает SceneOutlinerTab
1132               Иначе
1132                 Если (TabIdentifier == LevelEditorTabIds::LevelEditorLayerBrowser)
1134                   Объявляет — FLayersModule& LayersModule = FModuleManager::LoadModuleChecked<FLayersModule>( "Layers" );
1135                   Возвращает SNew( SDockTab ) .Label( NSLOCTEXT("LevelEditor", "LayersTabTitle", "Layers") ) [ SNew(SBorder) .Padding( 0.f ) .BorderImage( FAppStyle::GetBrush("ToolPanel.GroupBorder") ) .AddMetaData<FTutorialMetaData>(FTutorialMetaData(TEXT("LayerBrowser"), TEXT("LevelEditorLayerBrowser"))) [ LayersModule.CreateLayerBrowser() ] ]
1147                 Иначе
1147                   Если (TabIdentifier == LevelEditorTabIds::LevelEditorHierarchicalLODOutliner)
1149                     Объявляет — FText Label = NSLOCTEXT("LevelEditor", "HLODOutlinerTabTitle", "Hierarchical LOD Outliner");
1151                     Объявляет — FHierarchicalLODOutlinerModule& HLODModule = FModuleManager::LoadModuleChecked<FHierarchicalLODOutlinerModule>("HierarchicalLODOutliner");
1152                     Возвращает SNew(SDockTab) .Label(Label) .ToolTip(IDocumentation::Get()->CreateToolTip(Label, nullptr, "Shared/Editor/HLOD", "main")) [ HLODModule.CreateHLODOutlinerWidget() ]
1159                   Иначе
1159                     Если ( TabIdentifier == LevelEditorTabIds::WorldBrowserHierarchy)
1161                       Объявляет — FWorldBrowserModule& WorldBrowserModule = FModuleManager::LoadModuleChecked<FWorldBrowserModule>( "WorldBrowser" );
1162                       Объявляет — const TSharedRef<UE::WorldHierarchy::IWorldHierarchy> LevelHierarchyWidget = WorldBrowserModule.CreateWorldBrowserHierarchyWidget();
1163                       Записывает в WorldHierarchy значение LevelHierarchyWidget
1164                       Возвращает SNew( SDockTab ) .Label( NSLOCTEXT("LevelEditor", "WorldBrowserHierarchyTabTitle", "Levels") ) [ LevelHierarchyWidget->GetWidget() ]
1170                     Иначе
1170                       Если ( TabIdentifier == LevelEditorTabIds::WorldBrowserDetails)
1172                         Объявляет — FWorldBrowserModule& WorldBrowserModule = FModuleManager::LoadModuleChecked<FWorldBrowserModule>( "WorldBrowser" );
1173                         Возвращает SNew( SDockTab ) .Label( NSLOCTEXT("LevelEditor", "WorldBrowserDetailsTabTitle", "Level Details") ) [ WorldBrowserModule.CreateWorldBrowserDetails() ]
1179                       Иначе
1179                         Если ( TabIdentifier == LevelEditorTabIds::WorldBrowserComposition )
1181                           Объявляет — FWorldBrowserModule& WorldBrowserModule = FModuleManager::LoadModuleChecked<FWorldBrowserModule>( "WorldBrowser" );
1182                           Возвращает SNew( SDockTab ) .Label( NSLOCTEXT("LevelEditor", "WorldBrowserCompositionTabTitle", "World Composition") ) [ WorldBrowserModule.CreateWorldBrowserComposition() ]
1188                         Иначе
1188                           Если (TabIdentifier == LevelEditorTabIds::LevelEditorDataLayerBrowser)
1190                             Объявляет — FDataLayerEditorModule& DataLayerEditorModule = FModuleManager::LoadModuleChecked<FDataLayerEditorModule>( "DataLayerEditor" );
1191                             Возвращает SNew(SDockTab) .Label(NSLOCTEXT("LevelEditor", "DataLayersTabTitle", "Data Layers")) [ SNew(SBorder) .Padding(0.f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .AddMetaData<FTutorialMetaData>(FTutorialMetaData(TEXT("DataLayerBrowser"), TEXT("LevelEditorDataLayerBrowser"))) [ DataLayerEditorModule.CreateDataLayerBrowser() ] ]
1203                           Иначе
1203                             Если ( TabIdentifier == TEXT("Sequencer") )
1206                               Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = GetTabManager();
1207                               Если (LevelEditorTabManager.IsValid())
1209                                 Объявляет — TSharedPtr<SDockTab> Tab = LevelEditorTabManager->FindExistingLiveTab(LevelEditorTabIds::Sequencer);
1210                                 Если (Tab.IsValid())
1212                                   Вызывает LevelEditorTabManager->DrawAttention(Tab.ToSharedRef())
1213                                   Возвращает Tab.ToSharedRef()
1218                               Если (FSlateStyleRegistry::FindSlateStyle("LevelSequenceEditorStyle"))
1221                                 Возвращает SNew(SDockTab) .Label(NSLOCTEXT("Sequencer", "SequencerMainTitle", "Sequencer")) [ SNullWidget::NullWidget ]
1228                             Иначе
1228                               Если (TabIdentifier == LevelEditorTabIds::SequencerGraphEditor )
1231                                 Возвращает SNew(SDockTab) .Label(NSLOCTEXT("Sequencer", "SequencerMainGraphEditorTitle", "Sequencer Curves")) [ SNullWidget::NullWidget ]
1237                               Иначе
1237                                 Если ( TabIdentifier == LevelEditorTabIds::LevelEditorStatsViewer )
1239                                   Объявляет — FStatsViewerModule& StatsViewerModule = FModuleManager::Get().LoadModuleChecked<FStatsViewerModule>( "StatsViewer" );
1240                                   Возвращает SNew( SDockTab ) .Label( NSLOCTEXT("LevelEditor", "StatsViewerTabTitle", "Statistics") ) [ StatsViewerModule.CreateStatsViewer() ]
1246                                 Иначе
1246                                   Если (TabIdentifier == LevelEditorTabIds::WorldSettings)
1248                                     Объявляет — FPropertyEditorModule& PropPlugin = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
1249                                     Объявляет — FDetailsViewArgs DetailsViewArgs;
1250                                     Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
1251                                     Записывает в DetailsViewArgs.NotifyHook значение GUnrealEd
1252                                     Записывает в DetailsViewArgs.ColumnWidth значение 0.5f
1254                                     Записывает в WorldSettingsView значение PropPlugin.CreateDetailView( DetailsViewArgs )
1256                                     Если (GetWorld() != nullptr)
1258                                       Вызывает WorldSettingsView->SetObject(GetWorld()->GetWorldSettings())
1261                                     Возвращает SNew( SDockTab ) .Label( NSLOCTEXT("LevelEditor", "WorldSettingsTabTitle", "World Settings") ) .AddMetaData<FTutorialMetaData>(FTutorialMetaData(TEXT("WorldSettings"), TEXT("WorldSettingsTab"))) [ WorldSettingsView.ToSharedRef() ]
1268                                   Иначе
1268                                     Если ( TabIdentifier == LevelEditorTabIds::LevelEditorEnvironmentLightingViewer)
1270                                       Объявляет — FEnvironmentLightingViewerModule& EnvironmentLightingViewerModule = FModuleManager::Get().LoadModuleChecked<FEnvironmentLightingViewerModule>( "EnvironmentLightingViewer" );
1271                                       Возвращает SNew(SDockTab) .Label(NSLOCTEXT("LevelEditor", "EnvironmentLightingViewerTitle", "Env. Light Mixer")) [ EnvironmentLightingViewerModule.CreateEnvironmentLightingViewer() ]
1278 Возвращает SNew(SDockTab)
```

<a id="sym-1053259"></a>

## SLevelEditor::CanSpawnLevelEditorTab

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1282 · function

```
bool SLevelEditor::CanSpawnLevelEditorTab(const FSpawnTabArgs & Args,FName TabIdentifier)
```

AST · строки 1282–1291

```
1285 Если (TabIdentifier == LevelEditorTabIds::LevelEditorHierarchicalLODOutliner && ensure(World) && World->IsPartitionedWorld())
1287   Возвращает false
1290 Возвращает true
```

<a id="sym-1053260"></a>

## SLevelEditor::TryInvokeTab

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1293 · function

```
TSharedPtr<SDockTab> SLevelEditor::TryInvokeTab(FName TabID)
```

AST · строки 1293–1297

```
1295 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = GetTabManager();
1296 Возвращает LevelEditorTabManager->TryInvokeTab(TabID)
```

<a id="sym-1053261"></a>

## SLevelEditor::SyncDetailsToSelection

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1299 · function

```
void SLevelEditor::SyncDetailsToSelection()
```

AST · строки 1299–1339

```
1301 Объявляет — static const FName DetailsTabIdentifiers[] = { LevelEditorTabIds::LevelEditorSelectionDetails, LevelEditorTabIds::LevelEditorSelectionDetails2, LevelEditorTabIds::LevelEditorSelectionDetails3, LevelEditorTabIds::LevelEditorSelectionDetails4 };
1307 Объявляет — FPropertyEditorModule& PropPlugin = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
1309 Объявляет — FName FirstClosedDetailsTabIdentifier;
1313 Перебор — for(const FName& DetailsTabIdentifier : DetailsTabIdentifiers)
1315   Объявляет — TSharedPtr<IDetailsView> DetailsView = PropPlugin.FindDetailView(DetailsTabIdentifier);
1317   Если (!DetailsView.IsValid())
1320     Если (FirstClosedDetailsTabIdentifier.IsNone())
1322       Записывает в FirstClosedDetailsTabIdentifier значение DetailsTabIdentifier
1324     Переходит к следующей итерации — continue;
1327   Если (DetailsView->IsUpdatable() && !DetailsView->IsLocked())
1329     Вызывает TryInvokeTab(DetailsTabIdentifier)
1330     Завершает вызов без значения
1335 Если (!FirstClosedDetailsTabIdentifier.IsNone())
1337   Вызывает TryInvokeTab(FirstClosedDetailsTabIdentifier)
```

<a id="sym-1053262"></a>

## SLevelEditor::BuildViewportTab

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1342 · function

```
TSharedRef<SDockTab> SLevelEditor::BuildViewportTab(const FText & Label,const FString LayoutId,const FString & InitializationPayload)
```

AST · строки 1342–1368

```
1345 Объявляет — TSharedRef< SDockTab > DockableTab = SNew(SDockTab) .Label(Label) .OnTabClosed(this, &SLevelEditor::OnViewportTabClosed);
1351 Объявляет — TSharedRef<FLevelViewportTabContent> ViewportTabContent = MakeShareable(new FLevelViewportTabContent());
1354 Вызывает CleanupPointerArray(ViewportTabs)
1355 Вызывает ViewportTabs.Add(ViewportTabContent)
1357 Объявляет — auto MakeLevelViewportFunc = [this](const FAssetEditorViewportConstructionArgs& InConstructionArgs) { return SNew(SLevelViewport, InConstructionArgs) .ParentLevelEditor(SharedThis(this)); };
1362 Вызывает ViewportTabContent->Initialize(MakeLevelViewportFunc, DockableTab, LayoutId)
1365 Вызывает RestoreViewportTabInfo(ViewportTabContent)
1367 Возвращает DockableTab
```

<a id="sym-1053263"></a>

## SLevelEditor::BuildViewportTab::__anonb295f6960802

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1358 · function

```
SLevelEditor::BuildViewportTab::__anonb295f6960802(const FAssetEditorViewportConstructionArgs& InConstructionArgs)
```

Лямбда AST · строки 1358–1361

```
1357 Захват лямбды — [this]
1359 Возвращает SNew(SLevelViewport, InConstructionArgs) .ParentLevelEditor(SharedThis(this))
```

<a id="sym-1053264"></a>

## SLevelEditor::OnViewportTabClosed

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1370 · function

```
void SLevelEditor::OnViewportTabClosed(TSharedRef<SDockTab> ClosedTab)
```

AST · строки 1370–1390

```
1372 Объявляет — TWeakPtr<FLevelViewportTabContent>* const ClosedTabContent = ViewportTabs.FindByPredicate([&ClosedTab](TWeakPtr<FLevelViewportTabContent>& InPotentialElement) -> bool { TSharedPtr<FLevelViewportTabContent> ViewportTabContent = InPotentialElement.Pin(); return ViewportTabContent.IsValid() && ViewportTabContent->BelongsToTab(ClosedTab); });
1378 Если (ClosedTabContent)
1380   Объявляет — TSharedPtr<FLevelViewportTabContent> ClosedTabContentPin = ClosedTabContent->Pin();
1381   Если (ClosedTabContentPin.IsValid())
1383     Вызывает SaveViewportTabInfo(ClosedTabContentPin.ToSharedRef())
1386     Вызывает ViewportTabs.Remove(ClosedTabContentPin)
1387     Вызывает CleanupPointerArray(ViewportTabs)
```

<a id="sym-1053265"></a>

## SLevelEditor::OnViewportTabClosed::__anonb295f6960902

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1373 · function

```
bool SLevelEditor::OnViewportTabClosed::__anonb295f6960902(TWeakPtr<FLevelViewportTabContent>& InPotentialElement)
```

Лямбда AST · строки 1373–1376

```
1372 Захват лямбды — [&ClosedTab]
1374 Объявляет — TSharedPtr<FLevelViewportTabContent> ViewportTabContent = InPotentialElement.Pin();
1375 Возвращает ViewportTabContent.IsValid() && ViewportTabContent->BelongsToTab(ClosedTab)
```

<a id="sym-1053266"></a>

## SLevelEditor::OnToolboxTabClosed

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1392 · function

```
void SLevelEditor::OnToolboxTabClosed(TSharedRef<SDockTab> ClosedTab)
```

AST · строки 1392–1395

```
1394 Вызывает GetEditorModeManager().ActivateDefaultMode()
```

<a id="sym-1053267"></a>

## SLevelEditor::SaveViewportTabInfo

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1398 · function

```
void SLevelEditor::SaveViewportTabInfo(TSharedRef<const FLevelViewportTabContent> ViewportTabContent)
```

AST · строки 1398–1425

```
1400 Объявляет — const TMap<FName, TSharedPtr<IEditorViewportLayoutEntity>>* const Viewports = ViewportTabContent->GetViewports();
1401 Если (Viewports)
1403   Объявляет — const FString& LayoutId = ViewportTabContent->GetLayoutString();
1404   Перебор — for (auto& Pair : *Viewports)
1406     Объявляет — TSharedPtr<SLevelViewport> Viewport = StaticCastSharedPtr<ILevelViewportLayoutEntity>(Pair.Value)->AsLevelViewport();
1408     Если ( !Viewport.IsValid() )
1410       Переходит к следующей итерации — continue;
1414     Объявляет — const FLevelEditorViewportClient& LevelViewportClient = Viewport->GetLevelViewportClient();
1415     Объявляет — const FString Key = FString::Printf(TEXT("%s[%d]"), *LayoutId, static_cast<int32>(LevelViewportClient.ViewportType));
1416     Вызывает TransientEditorViews.Add( Key, FLevelViewportInfo( LevelViewportClient.GetViewLocation(), LevelViewportClient.GetViewRotation(), LevelViewportClient.GetOrthoZoom() ) )
```

<a id="sym-1053268"></a>

## SLevelEditor::RestoreViewportTabInfo

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1427 · function

```
void SLevelEditor::RestoreViewportTabInfo(TSharedRef<FLevelViewportTabContent> ViewportTabContent) const
```

AST · строки 1427–1467

```
1429 Объявляет — const TMap<FName, TSharedPtr<IEditorViewportLayoutEntity>>* const Viewports = ViewportTabContent->GetViewports();
1430 Если (Viewports)
1432   Объявляет — const FString& LayoutId = ViewportTabContent->GetLayoutString();
1433   Перебор — for (auto& Pair : *Viewports)
1435     Объявляет — TSharedPtr<SLevelViewport> Viewport = StaticCastSharedPtr<ILevelViewportLayoutEntity>(Pair.Value)->AsLevelViewport();
1436     Если ( !Viewport.IsValid() )
1438       Переходит к следующей итерации — continue;
1441     Объявляет — FLevelEditorViewportClient& LevelViewportClient = Viewport->GetLevelViewportClient();
1442     Объявляет — bool bInitializedOrthoViewport = false;
1443     Цикл — for (int32 ViewportType = 0; ViewportType < LVT_MAX; ViewportType++)
1445       Если (ViewportType == LVT_Perspective || !bInitializedOrthoViewport)
1447         Объявляет — const FString Key = FString::Printf(TEXT("%s[%d]"), *LayoutId, ViewportType);
1448         Объявляет — const FLevelViewportInfo* const TransientEditorView = TransientEditorViews.Find(Key);
1449         Если (TransientEditorView)
1451           Вызывает LevelViewportClient.SetInitialViewTransform( static_cast<ELevelViewportType>(ViewportType), TransientEditorView->CamPosition, TransientEditorView->CamRotation, TransientEditorView->CamOrthoZoom )
1458           Если (ViewportType != LVT_Perspective)
1460             Записывает в bInitializedOrthoViewport значение true
```

<a id="sym-1053269"></a>

## SLevelEditor::ResetViewportTabInfo

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1469 · function

```
void SLevelEditor::ResetViewportTabInfo()
```

Передаёт управление TransientEditorViews.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1469–1472

```
1471 Вызывает TransientEditorViews.Reset()
```

<a id="sym-1053270"></a>

## SLevelEditor::RestoreContentArea

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1474 · function

```
TSharedRef<SWidget> SLevelEditor::RestoreContentArea(const TSharedRef<SDockTab> & OwnerTab,const TSharedRef<SWindow> & OwnerWindow)
```

AST · строки 1474–1865

```
1476 Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
1478 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>( LevelEditorModuleName );
1479 Вызывает LevelEditorModule.SetLevelEditorTabManager(OwnerTab)
1481 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
1486 Объявляет — const FText ViewportTooltip = NSLOCTEXT("LevelEditorTabs", "LevelEditorViewportTooltip", "Open a Viewport tab. Use this to view and edit the current level.");
1487 Объявляет — const FSlateIcon ViewportIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports");
1489 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::LevelEditorViewport, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::LevelEditorViewport, FString())) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "LevelEditorViewport", "Viewport 1")) .SetTooltipText(ViewportTooltip) .SetGroup(MenuStructure.GetLevelEditorViewportsCategory()) .SetIcon(ViewportIcon) .SetCanSidebarTab(false)
1496 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::LevelEditorViewport_Clone1, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::LevelEditorViewport_Clone1, FString()) ) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "LevelEditorViewport_Clone1", "Viewport 2")) .SetTooltipText(ViewportTooltip) .SetGroup( MenuStructure.GetLevelEditorViewportsCategory() ) .SetIcon(ViewportIcon)
1502 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::LevelEditorViewport_Clone2, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::LevelEditorViewport_Clone2, FString()) ) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "LevelEditorViewport_Clone2", "Viewport 3")) .SetTooltipText(ViewportTooltip) .SetGroup( MenuStructure.GetLevelEditorViewportsCategory() ) .SetIcon(ViewportIcon)
1508 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::LevelEditorViewport_Clone3, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::LevelEditorViewport_Clone3, FString()) ) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "LevelEditorViewport_Clone3", "Viewport 4")) .SetTooltipText(ViewportTooltip) .SetGroup( MenuStructure.GetLevelEditorViewportsCategory() ) .SetIcon(ViewportIcon)
1515 Объявляет — const FText DetailsTooltip = NSLOCTEXT("LevelEditorTabs", "LevelEditorSelectionDetailsTooltip", "Open a Details tab. Use this to view and edit properties of the selected object(s).");
1516 Объявляет — const FSlateIcon DetailsIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details");
1518 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::LevelEditorSelectionDetails, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::LevelEditorSelectionDetails, FString()) ) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "LevelEditorSelectionDetails", "Details 1")) .SetTooltipText(DetailsTooltip) .SetGroup( MenuStructure.GetLevelEditorDetailsCategory() ) .SetIcon( DetailsIcon )
1524 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::LevelEditorSelectionDetails2, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::LevelEditorSelectionDetails2, FString()) ) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "LevelEditorSelectionDetails2", "Details 2")) .SetTooltipText(DetailsTooltip) .SetGroup( MenuStructure.GetLevelEditorDetailsCategory() ) .SetIcon( DetailsIcon )
1530 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::LevelEditorSelectionDetails3, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::LevelEditorSelectionDetails3, FString()) ) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "LevelEditorSelectionDetails3", "Details 3")) .SetTooltipText(DetailsTooltip) .SetGroup( MenuStructure.GetLevelEditorDetailsCategory() ) .SetIcon( DetailsIcon )
1536 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::LevelEditorSelectionDetails4, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::LevelEditorSelectionDetails4, FString()) ) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "LevelEditorSelectionDetails4", "Details 4")) .SetTooltipText(DetailsTooltip) .SetGroup( MenuStructure.GetLevelEditorDetailsCategory() ) .SetIcon( DetailsIcon )
1544 Объявляет — const FSlateIcon ToolsIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.PlacementBrowser");
1545 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::PlacementBrowser, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::PlacementBrowser, FString())) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "PlacementBrowser", "Place Actors")) .SetTooltipText(NSLOCTEXT("LevelEditorTabs", "PlacementBrowserTooltipText", "Actor Placement Browser")) .SetGroup(MenuStructure.GetLevelEditorCategory()) .SetIcon(ToolsIcon)
1553 Объявляет — const FText OutlinerTooltip = NSLOCTEXT("LevelEditorTabs", "LevelEditorSceneOutlinerTooltipText", "Open the Outliner tab, which provides a searchable and filterable list of all actors in the world.");
1554 Объявляет — const FSlateIcon OutlinerIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner");
1556 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::LevelEditorSceneOutliner, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::LevelEditorSceneOutliner, FString())) .SetDisplayName(SceneOutlinerDisplayNames[LevelEditorTabIds::LevelEditorSceneOutliner]) .SetTooltipText(OutlinerTooltip) .SetGroup(MenuStructure.GetLevelEditorOutlinerCategory()) .SetIcon(OutlinerIcon)
1562 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::LevelEditorSceneOutliner2, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::LevelEditorSceneOutliner2, FString())) .SetDisplayName(SceneOutlinerDisplayNames[LevelEditorTabIds::LevelEditorSceneOutliner2]) .SetTooltipText(OutlinerTooltip) .SetGroup(MenuStructure.GetLevelEditorOutlinerCategory()) .SetIcon(OutlinerIcon)
1568 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::LevelEditorSceneOutliner3, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::LevelEditorSceneOutliner3, FString())) .SetDisplayName(SceneOutlinerDisplayNames[LevelEditorTabIds::LevelEditorSceneOutliner3]) .SetTooltipText(OutlinerTooltip) .SetGroup(MenuStructure.GetLevelEditorOutlinerCategory()) .SetIcon(OutlinerIcon)
1574 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::LevelEditorSceneOutliner4, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::LevelEditorSceneOutliner4, FString())) .SetDisplayName(SceneOutlinerDisplayNames[LevelEditorTabIds::LevelEditorSceneOutliner4]) .SetTooltipText(OutlinerTooltip) .SetGroup(MenuStructure.GetLevelEditorOutlinerCategory()) .SetIcon(OutlinerIcon)
1582 Объявляет — const FSlateIcon LayersIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Layers");
1583 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::LevelEditorLayerBrowser, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::LevelEditorLayerBrowser, FString()) ) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "LevelEditorLayerBrowser", "Layers")) .SetTooltipText(NSLOCTEXT("LevelEditorTabs", "LevelEditorLayerBrowserTooltipText", "Open the Layers tab. Use this to manage which actors in the world belong to which layers.")) .SetGroup( MenuStructure.GetLevelEditorCategory() ) .SetIcon( LayersIcon )
1591 Объявляет — const FSlateIcon DataLayersIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.DataLayers");
1592 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::LevelEditorDataLayerBrowser, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::LevelEditorDataLayerBrowser, FString()) ) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "LevelEditorDataLayerBrowser", "Data Layers Outliner")) .SetTooltipText(NSLOCTEXT("LevelEditorTabs", "LevelEditorDataLayerBrowserTooltipText", "Open the Data Layers Outliner.")) .SetGroup(MenuStructure.GetLevelEditorWorldPartitionCategory()) .SetIcon(DataLayersIcon)
1602 Объявляет — const FSlateIcon HLODIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.HLOD");
1603 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::LevelEditorHierarchicalLODOutliner, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::LevelEditorHierarchicalLODOutliner, FString()), FCanSpawnTab::CreateSP(this, &SLevelEditor::CanSpawnLevelEditorTab, LevelEditorTabIds::LevelEditorHierarchicalLODOutliner)) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "LevelEditorHierarchicalLODOutliner", "Hierarchical LOD Outliner")) .SetTooltipText(NSLOCTEXT("LevelEditorTabs", "LevelEditorHierarchicalLODOutlinerTooltipText", "Open the Hierarchical LOD Outliner.")) .SetGroup(MenuStructure.GetLevelEditorCategory()) .SetIcon(HLODIcon)
1613 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::WorldBrowserHierarchy, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::WorldBrowserHierarchy, FString()) ) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "WorldBrowserHierarchy", "Levels")) .SetTooltipText(NSLOCTEXT("LevelEditorTabs", "WorldBrowserHierarchyTooltipText", "Open the Levels tab. Use this to manage the levels in the current project.")) .SetGroup( WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory() ) .SetIcon( FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.WorldBrowser") )
1619 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::WorldBrowserDetails, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::WorldBrowserDetails, FString()) ) .SetMenuType( ETabSpawnerMenuType::Hidden ) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "WorldBrowserDetails", "Level Details")) .SetGroup( WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory() ) .SetIcon( FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.WorldBrowserDetails") )
1625 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::WorldBrowserComposition, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::WorldBrowserComposition, FString()) ) .SetMenuType( ETabSpawnerMenuType::Hidden ) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "WorldBrowserComposition", "World Composition")) .SetGroup( WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory() ) .SetIcon( FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.WorldBrowserComposition") )
1633 Объявляет — const FSlateIcon StatsViewerIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.StatsViewer");
1634 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::LevelEditorStatsViewer, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::LevelEditorStatsViewer, FString())) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "LevelEditorStatsViewer", "Statistics")) .SetTooltipText(NSLOCTEXT("LevelEditorTabs", "LevelEditorStatsViewerTooltipText", "Open the Statistics tab, in order to see data pertaining to lighting, textures and primitives.")) .SetGroup(MenuStructure.GetDeveloperToolsAuditCategory()) .SetIcon(StatsViewerIcon)
1643 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::Sequencer, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::Sequencer, FString()), FCanSpawnTab::CreateSP(this, &SLevelEditor::CanSpawnLevelEditorTab, LevelEditorTabIds::Sequencer)) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "Sequencer", "Sequencer")) .SetTooltipText(NSLOCTEXT("LevelEditorTabs", "SequencerTooltipText", "Open the Sequencer tab to animate characters, cameras, and properties.")) .SetGroup( MenuStructure.GetLevelEditorCinematicsCategory() ) .SetIcon( FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Cinematics") )
1654 Объявляет — const FSlateIcon SequencerGraphIcon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCurveEditor.TabIcon");
1655 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::SequencerGraphEditor, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::SequencerGraphEditor, FString())) .SetMenuType(ETabSpawnerMenuType::Type::Hidden) .SetIcon(SequencerGraphIcon)
1661 Объявляет — const FSlateIcon WorldPropertiesIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.WorldProperties.Tab");
1662 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::WorldSettings, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::WorldSettings, FString()) ) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "WorldSettings", "World Settings")) .SetTooltipText(NSLOCTEXT("LevelEditorTabs", "WorldSettingsTooltipText", "Open the World Settings tab, in which global properties of the level can be viewed and edited.")) .SetGroup( MenuStructure.GetLevelEditorCategory() ) .SetIcon( WorldPropertiesIcon )
1670 Объявляет — const FSlateIcon EnvironmentLightingViewerIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.ReflectionOverrideMode");
1671 Вызывает LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::LevelEditorEnvironmentLightingViewer, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::LevelEditorEnvironmentLightingViewer, FString())) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "EnvironmentLightingViewer", "Env. Light Mixer")) .SetTooltipText(NSLOCTEXT("LevelEditorTabs", "LevelEditorEnvironmentLightingViewerTooltipText", "Open the Environmment Lighting tab to edit all the entities important for world lighting.")) .SetGroup(MenuStructure.GetLevelEditorCategory()) .SetIcon(EnvironmentLightingViewerIcon)
1678 Объявляет — FTabSpawnerEntry& BuildAndSubmitEntry = LevelEditorTabManager->RegisterTabSpawner(LevelEditorTabIds::LevelEditorBuildAndSubmit, FOnSpawnTab::CreateSP(this, &SLevelEditor::SpawnLevelEditorTab, LevelEditorTabIds::LevelEditorBuildAndSubmit, FString()));
1679 Вызывает BuildAndSubmitEntry.SetAutoGenerateMenuEntry(false)
1681 Вызывает LevelEditorModule.OnRegisterTabs().Broadcast(LevelEditorTabManager)
1702 Объявляет — const FName LayoutName = TEXT("LevelEditor_Layout_v1.8");
1703 Объявляет — const TSharedRef<FTabManager::FLayout> DefaultLayout = FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, FTabManager::NewLayout( LayoutName ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation( Orient_Horizontal ) ->SetExtensionId( "TopLevelArea" ) ->Split ( FTabManager::NewSplitter() ->SetOrientation( Orient_Vertical ) ->SetSizeCoefficient( 1 ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient( .75f ) ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient( .15f ) ->SetHideTabWell(true) ->SetExtensionId("VerticalToolbar") ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(.3f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient( 0.5f ) ->AddTab(LevelEditorTabIds::PlacementBrowser, ETabState::ClosedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->SetExtensionId("BottomLeftPanel") ) ) ->Split ( FTabManager::NewStack() ->SetHideTabWell(true) ->SetSizeCoefficient( 1.0f ) ->AddTab(LevelEditorTabIds::LevelEditorViewport, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(.4f) ->SetHideTabWell(false) ->AddTab("ContentBrowserTab1", ETabState::ClosedTab) ->AddTab(LevelEditorTabIds::Sequencer, ETabState::ClosedTab) ->AddTab(LevelEditorTabIds::OutputLog, ETabState::ClosedTab) ) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.25f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->AddTab(LevelEditorTabIds::LevelEditorSceneOutliner, ETabState::OpenedTab) ->AddTab(LevelEditorTabIds::LevelEditorLayerBrowser, ETabState::ClosedTab) ) ->Split ( FTabManager::NewStack() ->AddTab(LevelEditorTabIds::LevelEditorSelectionDetails, ETabState::OpenedTab) ->AddTab(LevelEditorTabIds::WorldSettings, ETabState::ClosedTab) ->SetForegroundTab(LevelEditorTabIds::LevelEditorSelectionDetails) ) ) ));
1786 Вызывает FGlobalTabmanager::Get()->SetInitialLayoutSP(DefaultLayout)
1788 Объявляет — const EOutputCanBeNullptr OutputCanBeNullptr = EOutputCanBeNullptr::IfNoTabValid;
1789 Объявляет — TArray<FString> RemovedOlderLayoutVersions;
1790 Объявляет — const TSharedRef<FTabManager::FLayout> Layout = FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, DefaultLayout, OutputCanBeNullptr, RemovedOlderLayoutVersions);
1796 Объявляет — static std::atomic<bool> bIsBeingRecreated(false);
1798 Если (RemovedOlderLayoutVersions.Num() > 0)
1801   Объявляет — const FText WarningText = FText::Format(LOCTEXT("LevelEditorVersionErrorBody", "The expected Unreal Level Editor layout version is \"{0}\", while only version \"{1}\" was found. I.e., the current layout was created with a previous version of Unreal that is deprecated and no longer compatible.\n\nUnreal will continue with the default layout for its current version, the deprecated one has been removed.\n\nYou can create and save your custom layouts with \"Window\"->\"Save Layout\"->\"Save Layout As...\"."), FText::FromString(LayoutName.ToString()), FText::FromString(RemovedOlderLayoutVersions[0]));
1803   Вызывает UE_LOGF(LogSlate, Warning, "%ls", *WarningText.ToString())
1805   Если (bIsBeingRecreated)
1807     Объявляет — const FText TextTitle = LOCTEXT("LevelEditorVersionErrorTitle", "Unreal Level Editor Layout Version Mismatch");
1808     Вызывает FMessageDialog::Open(EAppMsgType::Ok, WarningText, TextTitle)
1811 Записывает в bIsBeingRecreated значение true
1813 Объявляет — FLayoutExtender LayoutExtender;
1815 Вызывает LevelEditorModule.OnRegisterLayoutExtensions().Broadcast(LayoutExtender)
1816 Вызывает Layout->ProcessExtensions(LayoutExtender)
1818 Объявляет — const bool bEmbedTitleAreaContent = false;
1819 Объявляет — TSharedPtr<SWidget> ContentAreaWidget = LevelEditorTabManager->RestoreFrom(Layout, OwnerWindow, bEmbedTitleAreaContent, OutputCanBeNullptr);
1821 Если (!ContentAreaWidget.IsValid())
1824   Записывает в ContentAreaWidget значение LevelEditorTabManager->RestoreFrom(DefaultLayout, OwnerWindow, bEmbedTitleAreaContent, EOutputCanBeNullptr::Never)
1826   Объявляет — const FString WarningMessage = FString::Format(TEXT("Level editor layout could not be loaded from the config file {0}, trying to reset this config file to the default one."), { *GEditorLayoutIni });
1827   Вызывает UE_LOGF(LogTemp, Warning, "%ls", *WarningMessage)
1828   Вызывает ensureMsgf(false, TEXT("Some additional testing of that layout file should be done."))
1830 Вызывает check(ContentAreaWidget.IsValid())
1832 Записывает в SecondaryModeToolbarWidget значение SNew(SBorder) .Padding(0.f) .BorderImage(FAppStyle::Get().GetBrush("NoBorder"))
1837 Вызывает SecondaryModeToolbarWidget->SetContent(FLevelEditorToolBar::MakeLevelEditorSecondaryModeToolbar(LevelEditorCommands.ToSharedRef(), ModeUILayers))
1839 Объявляет — TSharedRef<SWidget> LevelEditorContent = SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 2.0f)) .AutoHeight() [ FLevelEditorToolBar::MakeLevelEditorToolBar(LevelEditorCommands.ToSharedRef(), SharedThis(this)) ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 0.0f, 0.0f, 2.0f)) .AutoHeight() [ SecondaryModeToolbarWidget.ToSharedRef() ] + SVerticalBox::Slot() .Padding(4.0f, 2.f, 4.f, 2.f) .FillHeight(1.0f) [ ContentAreaWidget.ToSharedRef() ];
1859 Если (TSharedPtr<SWidget> PanelDrawer = LevelEditorTabManager->RestorePanelDrawer(LevelEditorContent, OwnerWindow))
1861   Записывает в LevelEditorContent значение PanelDrawer.ToSharedRef()
1864 Возвращает LevelEditorContent
```

<a id="sym-1053271"></a>

## SLevelEditor::HandleExperimentalSettingChanged

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1867 · function

```
void SLevelEditor::HandleExperimentalSettingChanged(FName PropertyName)
```

AST · строки 1867–1872

```
1869 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1870 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
1871 Вызывает LevelEditorTabManager->UpdateMainMenu(nullptr, true)
```

<a id="sym-1053272"></a>

## SLevelEditor::GetEditorModeTabId

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1874 · function

```
FName SLevelEditor::GetEditorModeTabId(FEditorModeID ModeID)
```

AST · строки 1874–1877

```
1876 Возвращает FName(*(FString("EditorMode.Tab.") + ModeID.ToString()))
```

<a id="sym-1053273"></a>

## SLevelEditor::ToggleEditorMode

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1879 · function

```
void SLevelEditor::ToggleEditorMode(FEditorModeID ModeID)
```

AST · строки 1879–1893

```
1881 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
1882 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
1885 Если (GCurrentLevelEditingViewportClient)
1887   Вызывает GCurrentLevelEditingViewportClient->AbortTracking()
1892 Вызывает GetEditorModeManager().ActivateMode( ModeID )
```

<a id="sym-1053274"></a>

## SLevelEditor::IsModeActive

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1895 · function

```
bool SLevelEditor::IsModeActive(FEditorModeID ModeID)
```

AST · строки 1895–1898

```
1897 Возвращает GetEditorModeManager().IsModeActive( ModeID )
```

<a id="sym-1053275"></a>

## SLevelEditor::ShouldShowModeInToolbar

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1900 · function

```
bool SLevelEditor::ShouldShowModeInToolbar(FEditorModeID ModeID)
```

AST · строки 1900–1912

```
1902 Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
1904   Объявляет — FEditorModeInfo ModeInfo;
1905   Если (AssetEditorSubsystem->FindEditorModeInfo(ModeID, ModeInfo))
1907     Возвращает ModeInfo.IsVisible()
1911 Возвращает false
```

<a id="sym-1053276"></a>

## SLevelEditor::EditorModeCommandsChanged

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1914 · function

```
void SLevelEditor::EditorModeCommandsChanged()
```

AST · строки 1914–1922

```
1916 Если (FLevelEditorModesCommands::IsRegistered())
1918   Вызывает FLevelEditorModesCommands::Unregister()
1921 Вызывает RefreshEditorModeCommands()
```

<a id="sym-1053277"></a>

## SLevelEditor::RefreshEditorModeCommands

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1924 · function

```
void SLevelEditor::RefreshEditorModeCommands()
```

AST · строки 1924–1960

```
1926 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>( "LevelEditor" );
1928 Если (!FLevelEditorModesCommands::IsRegistered())
1930   Вызывает FLevelEditorModesCommands::Register()
1934 Объявляет — const FLevelEditorModesCommands& Commands = FLevelEditorModesCommands::Get();
1936 Объявляет — int32 CommandIndex = 0;
1937 Если (UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
1939   Перебор — for (const FEditorModeInfo& Mode : AssetEditorSubsystem->GetEditorModeInfoOrderedByPriority())
1941     Объявляет — FName EditorModeTabName = GetEditorModeTabId(Mode.ID);
1942     Объявляет — FName EditorModeCommandName = FName(*(FString("EditorMode.") + Mode.ID.ToString()));
1944     Объявляет — TSharedPtr<FUICommandInfo> EditorModeCommand = FInputBindingManager::Get().FindCommandInContext(Commands.GetContextName(), EditorModeCommandName);
1948     Если (EditorModeCommand.IsValid() && Mode.IsVisible() && !LevelEditorCommands->IsActionMapped(Commands.EditorModeCommands[CommandIndex]))
1950       Вызывает LevelEditorCommands->MapAction( Commands.EditorModeCommands[CommandIndex], FExecuteAction::CreateSP(SharedThis(this), &SLevelEditor::ToggleEditorMode, Mode.ID), FCanExecuteAction(), FIsActionChecked::CreateSP(SharedThis(this), &SLevelEditor::IsModeActive, Mode.ID), FIsActionButtonVisible::CreateSP(SharedThis(this), &SLevelEditor::ShouldShowModeInToolbar, Mode.ID))
1956       Операция — CommandIndex++
```

<a id="sym-1053278"></a>

## SLevelEditor::OnKeyDown

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1962 · function

```
FReply SLevelEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1962–1985

```
1966 Если (FSlateApplication::Get().IsNormalExecution())
1968   Перебор — for (const auto& ActiveToolkit : HostedToolkits)
1971     Если (ActiveToolkit->ProcessCommandBindings(InKeyEvent))
1973       Возвращает FReply::Handled()
1978   Если (LevelEditorCommands->ProcessCommandBindings(InKeyEvent))
1980     Возвращает FReply::Handled()
1984 Возвращает FReply::Unhandled()
```

<a id="sym-1053279"></a>

## SLevelEditor::OnKeyDownInViewport

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 1987 · function

```
FReply SLevelEditor::OnKeyDownInViewport(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1987–1998

```
1990 Если ( LevelEditorCommands->ProcessCommandBindings( InKeyEvent ) )
1992   Возвращает FReply::Handled()
1997 Возвращает FReply::Unhandled()
```

<a id="sym-1053280"></a>

## SLevelEditor::OnLayoutHasChanged

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2001 · function

```
void SLevelEditor::OnLayoutHasChanged()
```

AST · строки 2001–2004

```
2002 Пустое тело функции.
```

<a id="sym-1053281"></a>

## SLevelEditor::GetElementSelectionSet

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2006 · function

```
const UTypedElementSelectionSet * SLevelEditor::GetElementSelectionSet() const
```

AST · строки 2006–2009

```
2008 Возвращает SelectedElements
```

<a id="sym-1053282"></a>

## SLevelEditor::GetMutableElementSelectionSet

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2011 · function

```
UTypedElementSelectionSet * SLevelEditor::GetMutableElementSelectionSet()
```

AST · строки 2011–2014

```
2013 Возвращает SelectedElements
```

<a id="sym-1053283"></a>

## SLevelEditor::SummonLevelViewportContextMenu

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2016 · function

```
void SLevelEditor::SummonLevelViewportContextMenu(const FTypedElementHandle & HitProxyElement)
```

AST · строки 2016–2019

```
2018 Вызывает FLevelEditorContextMenu::SummonMenu( SharedThis( this ), ELevelEditorMenuContext::Viewport, HitProxyElement)
```

<a id="sym-1053284"></a>

## SLevelEditor::GetLevelViewportContextMenuTitle

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2021 · function

```
FText SLevelEditor::GetLevelViewportContextMenuTitle() const
```

AST · строки 2021–2024

```
2023 Возвращает CachedViewportContextMenuTitle
```

<a id="sym-1053285"></a>

## SLevelEditor::SummonLevelViewportViewOptionMenu

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2026 · function

```
void SLevelEditor::SummonLevelViewportViewOptionMenu(const ELevelViewportType ViewOption)
```

AST · строки 2026–2029

```
2028 Вызывает FLevelEditorContextMenu::SummonViewOptionMenu( SharedThis( this ), ViewOption)
```

<a id="sym-1053286"></a>

## SLevelEditor::GetHostedToolkits

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2031 · function

```
const TArray<TSharedPtr<IToolkit>> & SLevelEditor::GetHostedToolkits() const
```

Границы Ctags · строки 2031–2034

```
2033 Возвращает HostedToolkits
```

<a id="sym-1053287"></a>

## SLevelEditor::GetViewports

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2036 · function

```
TArray<TSharedPtr<SLevelViewport>> SLevelEditor::GetViewports() const
```

AST · строки 2036–2075

```
2038 Объявляет — TArray< TSharedPtr<SLevelViewport> > OutViewports;
2040 Цикл — for( int32 TabIndex = 0; TabIndex < ViewportTabs.Num(); ++TabIndex )
2042   Объявляет — TSharedPtr<FLevelViewportTabContent> ViewportTab = ViewportTabs[ TabIndex ].Pin();
2044   Если (ViewportTab.IsValid())
2046     Объявляет — const TMap< FName, TSharedPtr< IEditorViewportLayoutEntity > >* LevelViewports = ViewportTab->GetViewports();
2048     Если (LevelViewports != NULL)
2050       Перебор — for (auto& Pair : *LevelViewports)
2052         Объявляет — TSharedPtr<SLevelViewport> Viewport = StaticCastSharedPtr<ILevelViewportLayoutEntity>(Pair.Value)->AsLevelViewport();
2053         Если ( Viewport.IsValid() )
2055           Вызывает OutViewports.Add(Viewport)
2064 Перебор — for( const TWeakPtr< SLevelViewport >& StandaloneViewportWeakPtr : StandaloneViewports )
2066   Объявляет — const TSharedPtr< SLevelViewport > Viewport = StandaloneViewportWeakPtr.Pin();
2067   Если ( Viewport.IsValid() )
2069     Вызывает OutViewports.Add( Viewport )
2074 Возвращает OutViewports
```

<a id="sym-1053288"></a>

## SLevelEditor::GetViewportsByTab

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2077 · function

```
TMap<int32,TArray<TSharedPtr<SLevelViewport>>> SLevelEditor::GetViewportsByTab() const
```

AST · строки 2077–2129

```
2079 Объявляет — constexpr int32 ExternalViewportIndex = 4;
2081 Объявляет — TMap< int32, TArray< TSharedPtr< SLevelViewport > > > OutViewports;
2082 Вызывает OutViewports.Reserve(5)
2084 Цикл — for (int32 TabIndex = 0; TabIndex < ViewportTabs.Num(); ++TabIndex)
2086   Объявляет — TArray< TSharedPtr< SLevelViewport > > TabViewportList;
2087   Вызывает TabViewportList.Reserve(4)
2089   Объявляет — TSharedPtr<FLevelViewportTabContent> ViewportTab = ViewportTabs[TabIndex].Pin();
2091   Если (ViewportTab.IsValid())
2093     Объявляет — const TMap< FName, TSharedPtr< IEditorViewportLayoutEntity > >* LevelViewports = ViewportTab->GetViewports();
2095     Если (LevelViewports != NULL)
2097       Перебор — for (auto& Pair : *LevelViewports)
2099         Объявляет — TSharedPtr<SLevelViewport> Viewport = StaticCastSharedPtr<ILevelViewportLayoutEntity>(Pair.Value)->AsLevelViewport();
2100         Если (Viewport.IsValid())
2102           Вызывает TabViewportList.Add(Viewport)
2108   Вызывает OutViewports.Add(TabIndex, TabViewportList)
2113 Объявляет — TArray< TSharedPtr< SLevelViewport > > StandaloneViewportList;
2114 Вызывает StandaloneViewportList.Reserve(StandaloneViewports.Num())
2116 Перебор — for (const TWeakPtr< SLevelViewport >& StandaloneViewportWeakPtr : StandaloneViewports)
2118   Объявляет — const TSharedPtr< SLevelViewport > Viewport = StandaloneViewportWeakPtr.Pin();
2119   Если (Viewport.IsValid())
2121     Вызывает StandaloneViewportList.Add(Viewport)
2125 Вызывает OutViewports.Add(ExternalViewportIndex, StandaloneViewportList)
2128 Возвращает OutViewports
```

<a id="sym-1053289"></a>

## SLevelEditor::GetActiveViewportInterface

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2131 · function

```
TSharedPtr<SLevelViewport> SLevelEditor::GetActiveViewportInterface()
```

Возвращает результат GetActiveViewport без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2131–2134

```
2133 Возвращает GetActiveViewport()
```

<a id="sym-1053290"></a>

## SLevelEditor::AppendCommands

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2136 · function

```
void SLevelEditor::AppendCommands(const TSharedRef<FUICommandList> & InCommandsToAppend)
```

Передаёт управление LevelEditorCommands->Append с аргументами InCommandsToAppend. Сам вызов записан как отдельная инструкция.

AST · строки 2136–2139

```
2138 Вызывает LevelEditorCommands->Append(InCommandsToAppend)
```

<a id="sym-1053291"></a>

## SLevelEditor::GetWorld

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2141 · function

```
UWorld * SLevelEditor::GetWorld() const
```

AST · строки 2141–2144

```
2143 Возвращает World
```

<a id="sym-1053292"></a>

## SLevelEditor::HandleEditorMapChange

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2146 · function

```
void SLevelEditor::HandleEditorMapChange(uint32 MapChangeFlags)
```

AST · строки 2146–2198

```
2148 Вызывает ResetViewportTabInfo()
2150 Если (WorldSettingsView.IsValid())
2152   Вызывает WorldSettingsView->SetObject(GetWorld()->GetWorldSettings(), true)
2156 Если (MapChangeFlags == MapChangeEventFlags::NewMap)
2158   Объявляет — using namespace UE::Editor::DataStorage;
2159   Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
2161     Если (Storage->IsRowAvailable(LevelEditorScopeRow))
2163       Объявляет — FEditingVerseScope Scope;
2164       Если (UWorld* EditorWorld = GetWorld())
2166         Объявляет — UE::Core::FVersePath VersePath = EditorWorld->GetVersePath();
2167         Записывает в Scope.EditingScopeVersePath значение VersePath.ToString()
2169       Вызывает Storage->SetScopeData<FEditingVerseScope>(LevelEditorScopeRow, MoveTemp(Scope))
2175 Если (MapChangeFlags == MapChangeEventFlags::NewMap)
2177   Вызывает SceneOutliners.Empty()
2179   Перебор — for (TPair<FName, TWeakPtr<SDockTab>> OutlinerTab : SceneOutlinerTabs)
2181     Если (TSharedPtr<SDockTab> SceneOutlinerTabPin = OutlinerTab.Value.Pin())
2185       Вызывает SceneOutlinerTabPin->SetContent(SNullWidget::NullWidget)
2188       Объявляет — TSharedRef<ISceneOutliner> SceneOutlinerRef = CreateSceneOutliner(OutlinerTab.Key);
2191       Вызывает SceneOutliners.Add(OutlinerTab.Key, SceneOutlinerRef)
2194       Вызывает SceneOutlinerTabPin->SetContent(SceneOutlinerRef)
```

<a id="sym-1053293"></a>

## SLevelEditor::HandleAssetsDeleted

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2200 · function

```
void SLevelEditor::HandleAssetsDeleted(const TArray<UClass * > & DeletedClasses)
```

AST · строки 2200–2220

```
2202 Объявляет — bool bDeletedMaterials = false;
2203 Перебор — for (UClass* AssetClass : DeletedClasses)
2205   Если (AssetClass == nullptr || AssetClass->IsChildOf<UMaterialInterface>())
2207     Записывает в bDeletedMaterials значение true
2208     Выходит из ближайшего цикла или switch — break;
2212 Если (bDeletedMaterials)
2217   Вызывает GetWorld()->InvalidateModelSurface(false)
2218   Вызывает GetWorld()->CommitModelSurfaces()
```

<a id="sym-1053294"></a>

## SLevelEditor::OnIsmInstanceRemoving

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2222 · function

```
void SLevelEditor::OnIsmInstanceRemoving(const FSMInstanceElementId & SMInstanceElementId,int32 InstanceIndex)
```

AST · строки 2222–2226

```
2224 Вызывает SelectedElements->DeselectElement( UEngineElementsLibrary::AcquireEditorSMInstanceElementHandle(SMInstanceElementId), FTypedElementSelectionOptions{})
```

<a id="sym-1053295"></a>

## SLevelEditor::OnElementSelectionChanged

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2228 · function

```
void SLevelEditor::OnElementSelectionChanged(const UTypedElementSelectionSet * SelectionSet,bool bForceRefresh)
```

AST · строки 2228–2251

```
2230 Перебор — for (TSharedRef<SActorDetails> ActorDetails : GetAllActorDetails())
2232   Если (ActorDetails->IsObservingSelectionSet(SelectionSet))
2234     Вызывает ActorDetails->RefreshSelection(bForceRefresh || bNeedsRefresh)
2238 Вызывает GetEditorModeManager().ElementSelectionChangeNotify()
2240 Записывает в CachedViewportContextMenuTitle значение FLevelEditorContextMenu::GetContextMenuTitle(ELevelEditorMenuContext::MainMenu, SelectionSet)
2242 Ветка препроцессора — #if PLATFORM_MAC
2245   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(LevelEditorModuleName);
2246   Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
2247   Вызывает LevelEditorTabManager->UpdateMainMenu(nullptr, true)
2250 Записывает в bNeedsRefresh значение false
```

<a id="sym-1053296"></a>

## SLevelEditor::OnActorSelectionChanged

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2253 · function

```
void SLevelEditor::OnActorSelectionChanged(const TArray<UObject * > & NewSelection,bool bForceRefresh)
```

AST · строки 2253–2256

```
2255 Вызывает GetEditorModeManager().ActorSelectionChangeNotify()
```

<a id="sym-1053297"></a>

## SLevelEditor::OnOverridePropertyEditorSelection

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2258 · function

```
void SLevelEditor::OnOverridePropertyEditorSelection(const TArray<AActor * > & NewSelection,bool bForceRefresh)
```

AST · строки 2258–2266

```
2260 Перебор — for (TSharedRef<SActorDetails> ActorDetails : GetAllActorDetails())
2262   Вызывает ActorDetails->OverrideSelection(NewSelection, bForceRefresh || bNeedsRefresh)
2265 Записывает в bNeedsRefresh значение false
```

<a id="sym-1053298"></a>

## SLevelEditor::OnLevelActorDeleted

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2268 · function

```
void SLevelEditor::OnLevelActorDeleted(AActor * InActor)
```

AST · строки 2268–2285

```
2270 Если (SelectedElements && InActor->GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor))
2273   Если (FTypedElementHandle ActorElement = UEngineElementsLibrary::AcquireEditorActorElementHandle(InActor, /*bAllowCreate*/false))
2275     Объявляет — const FTypedElementSelectionOptions SelectionOptions = FTypedElementSelectionOptions() .SetAllowHidden(true) .SetAllowGroups(false) .SetAllowLegacyNotifications(false) .SetWarnIfLocked(false) .SetChildElementInclusionMethod(ETypedElementChildInclusionMethod::Recursive);
2282     Вызывает SelectedElements->DeselectElement(ActorElement, SelectionOptions)
```

<a id="sym-1053299"></a>

## SLevelEditor::OnLevelActorOuterChanged

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2287 · function

```
void SLevelEditor::OnLevelActorOuterChanged(AActor * InActor,UObject * InOldOuter)
```

Выполняет присваивание bNeedsRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2287–2290

```
2289 Записывает в bNeedsRefresh значение true
```

<a id="sym-1053300"></a>

## SLevelEditor::RegisterStatusBarTools

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2292 · function

```
void SLevelEditor::RegisterStatusBarTools()
```

AST · строки 2292–2376

```
2294 Ветка препроцессора — #if WITH_LIVE_CODING
2295   Если (!UToolMenus::Get()->IsMenuRegistered("LevelEditor.StatusBar.ToolBar.CompileComboButton"))
2297     Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu("LevelEditor.StatusBar.ToolBar.CompileComboButton");
2299     Объявляет — FToolMenuSection& Section = Menu->AddSection("LiveCodingMode", LOCTEXT("LiveCodingMode", "General"));
2300     Вызывает Section.AddMenuEntryWithCommandList(FLevelEditorCommands::Get().LiveCoding_Enable, LevelEditorCommands)
2304     Объявляет — FToolMenuSection& Section = Menu->AddSection("LiveCodingActions", LOCTEXT("LiveCodingActions", "Actions"));
2305     Вызывает Section.AddMenuEntryWithCommandList(FLevelEditorCommands::Get().LiveCoding_StartSession, LevelEditorCommands)
2306     Вызывает Section.AddMenuEntryWithCommandList(FLevelEditorCommands::Get().LiveCoding_ShowConsole, LevelEditorCommands)
2307     Вызывает Section.AddMenuEntryWithCommandList(FLevelEditorCommands::Get().LiveCoding_Settings, LevelEditorCommands)
2313 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.StatusBar.ToolBar");
2315 Объявляет — FToolMenuSection& CompileSection = Menu->AddSection("Compile", FText::GetEmpty(), FToolMenuInsert("SourceControl", EToolMenuInsertType::Before));
2317 Вызывает CompileSection.AddDynamicEntry("CompilerAvailable", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { // Only show the compile options on machines with the solution (assuming they can build it) if (FSourceCodeNavigation::IsCompilerAvailable()) { // Since we can always add new code to the project, only hide these buttons if we haven't done so yet InSection.AddEntry(FToolMenuEntry::InitToolBarButton( "CompileButton", FUIAction( FExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::RecompileGameCode_Clicked), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::Recompile_CanExecute), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(FLevelEditorActionCallbacks::CanShowSourceCodeActions)), FText::GetEmpty(), FLevelEditorCommands::Get().RecompileGameCode->GetDescription(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Recompile") )); #if WITH_LIVE_CODING InSection.AddEntry(FToolMenuEntry::InitComboButton( "CompileComboButton", FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(FLevelEditorActionCallbacks::CanShowSourceCodeActions)), FNewToolMenuChoice(), LOCTEXT("CompileCombo_Label", "Compile Options"), LOCTEXT("CompileComboToolTip", "Compile options menu"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Recompile"), true )); #endif } }))
2354 Объявляет — FZenEditor& ZenEditor = FModuleManager::LoadModuleChecked<FZenEditor>("ZenEditor");
2356 Если (ZenEditor.IsZenEnabled())
2359   Объявляет — FToolMenuSection& ZenSection = Menu->AddSection("Zen", FText::GetEmpty(), FToolMenuInsert("Compile", EToolMenuInsertType::Before));
2361   Вызывает ZenSection.AddEntry( FToolMenuEntry::InitWidget("ZentatusBar", ZenEditor.CreateStatusBarWidget(), FText::GetEmpty(), true, false) )
2365 Иначе
2368   Объявляет — FDerivedDataEditor& DerivedDataEditor = FModuleManager::LoadModuleChecked<FDerivedDataEditor>("DerivedDataEditor");
2370   Объявляет — FToolMenuSection& DerivedDataSection = Menu->AddSection("DDC", FText::GetEmpty(), FToolMenuInsert("Compile", EToolMenuInsertType::Before));
2372   Вызывает DerivedDataSection.AddEntry( FToolMenuEntry::InitWidget("DerivedDatatatusBar", DerivedDataEditor.CreateStatusBarWidget(), FText::GetEmpty(), true, false) )
```

<a id="sym-1053301"></a>

## SLevelEditor::RegisterStatusBarTools::__anonb295f6960a02

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2319 · function

```
SLevelEditor::RegisterStatusBarTools::__anonb295f6960a02(FToolMenuSection& InSection)
```

Лямбда AST · строки 2319–2352

```
2318 Захват лямбды — []
2321 Если (FSourceCodeNavigation::IsCompilerAvailable())
2324   Вызывает InSection.AddEntry(FToolMenuEntry::InitToolBarButton( "CompileButton", FUIAction( FExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::RecompileGameCode_Clicked), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::Recompile_CanExecute), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(FLevelEditorActionCallbacks::CanShowSourceCodeActions)), FText::GetEmpty(), FLevelEditorCommands::Get().RecompileGameCode->GetDescription(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Recompile") ))
2336   Ветка препроцессора — #if WITH_LIVE_CODING
2337     Вызывает InSection.AddEntry(FToolMenuEntry::InitComboButton( "CompileComboButton", FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(FLevelEditorActionCallbacks::CanShowSourceCodeActions)), FNewToolMenuChoice(), LOCTEXT("CompileCombo_Label", "Compile Options"), LOCTEXT("CompileComboToolTip", "Compile options menu"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Recompile"), true ))
```

<a id="sym-1053302"></a>

## SLevelEditor::AddStandaloneLevelViewport

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2378 · function

```
void SLevelEditor::AddStandaloneLevelViewport(const TSharedRef<SLevelViewport> & LevelViewport)
```

AST · строки 2378–2382

```
2380 Вызывает CleanupPointerArray( StandaloneViewports )
2381 Вызывает StandaloneViewports.Add( LevelViewport )
```

<a id="sym-1053303"></a>

## SLevelEditor::CreateActorDetails

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2385 · function

```
TSharedRef<SWidget> SLevelEditor::CreateActorDetails(const FName TabIdentifier)
```

AST · строки 2385–2393

```
2387 Объявляет — TSharedRef<SActorDetails> ActorDetails = SNew( SActorDetails, GetMutableElementSelectionSet(), TabIdentifier, LevelEditorCommands, GetTabManager(), ActorDetailsSCSEditorUICustomization);
2389 Вызывает ActorDetails->SetActorDetailsRootCustomization(ActorDetailsObjectFilter, ActorDetailsRootCustomization)
2391 Вызывает AllActorDetailPanels.Add( ActorDetails )
2392 Возвращает ActorDetails
```

<a id="sym-1053304"></a>

## SLevelEditor::GetAllActorDetails

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2395 · function

```
TArray<TSharedRef<SActorDetails>> SLevelEditor::GetAllActorDetails() const
```

AST · строки 2395–2419

```
2397 Объявляет — TArray<TSharedRef<SActorDetails>> AllValidActorDetails;
2398 Вызывает AllValidActorDetails.Reserve(AllActorDetailPanels.Num())
2400 Перебор — for (TWeakPtr<SActorDetails> ActorDetails : AllActorDetailPanels)
2402   Если (TSharedPtr<SActorDetails> ActorDetailsPinned = ActorDetails.Pin())
2404     Вызывает AllValidActorDetails.Add(ActorDetailsPinned.ToSharedRef())
2408 Если (AllActorDetailPanels.Num() > AllValidActorDetails.Num())
2410   Объявляет — TArray<TWeakPtr<SActorDetails>>& AllActorDetailPanelsNonConst = const_cast<TArray<TWeakPtr<SActorDetails>>&>(AllActorDetailPanels);
2411   Вызывает AllActorDetailPanelsNonConst.Reset(AllValidActorDetails.Num())
2412   Перебор — for (const TSharedRef<SActorDetails>& ValidActorDetails : AllValidActorDetails)
2414     Вызывает AllActorDetailPanelsNonConst.Add(ValidActorDetails)
2418 Возвращает AllValidActorDetails
```

<a id="sym-1053305"></a>

## SLevelEditor::SetActorDetailsRootCustomization

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2421 · function

```
void SLevelEditor::SetActorDetailsRootCustomization(TSharedPtr<FDetailsViewObjectFilter> InActorDetailsObjectFilter,TSharedPtr<IDetailRootObjectCustomization> InActorDetailsRootCustomization)
```

AST · строки 2421–2430

```
2423 Записывает в ActorDetailsObjectFilter значение InActorDetailsObjectFilter
2424 Записывает в ActorDetailsRootCustomization значение InActorDetailsRootCustomization
2426 Перебор — for (TSharedRef<SActorDetails> ActorDetails : GetAllActorDetails())
2428   Вызывает ActorDetails->SetActorDetailsRootCustomization(ActorDetailsObjectFilter, ActorDetailsRootCustomization)
```

<a id="sym-1053306"></a>

## SLevelEditor::AddActorDetailsSCSEditorUICustomization

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2432 · function

```
void SLevelEditor::AddActorDetailsSCSEditorUICustomization(TSharedPtr<ISCSEditorUICustomization> InActorDetailsSCSEditorUICustomization)
```

AST · строки 2432–2436

```
2434 Вызывает check(ActorDetailsSCSEditorUICustomization)
2435 Вызывает ActorDetailsSCSEditorUICustomization->AddCustomization(InActorDetailsSCSEditorUICustomization)
```

<a id="sym-1053307"></a>

## SLevelEditor::RemoveActorDetailsSCSEditorUICustomization

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2438 · function

```
void SLevelEditor::RemoveActorDetailsSCSEditorUICustomization(TSharedPtr<ISCSEditorUICustomization> InActorDetailsSCSEditorUICustomization)
```

AST · строки 2438–2444

```
2440 Если (ActorDetailsSCSEditorUICustomization)
2442   Вызывает ActorDetailsSCSEditorUICustomization->RemoveCustomization(InActorDetailsSCSEditorUICustomization)
```

<a id="sym-1053308"></a>

## SLevelEditor::GetEditorModeManager

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2446 · function

```
FEditorModeTools & SLevelEditor::GetEditorModeManager() const
```

Возвращает результат GLevelEditorModeTools без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2446–2449

```
2448 Возвращает GLevelEditorModeTools()
```

<a id="sym-1053309"></a>

## SLevelEditor::GetCommonActions

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2451 · function

```
UTypedElementCommonActions * SLevelEditor::GetCommonActions() const
```

AST · строки 2451–2454

```
2453 Возвращает CommonActions
```

<a id="sym-1053310"></a>

## SLevelEditor::GetStatusBarName

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2456 · function

```
FName SLevelEditor::GetStatusBarName() const
```

AST · строки 2456–2460

```
2458 Объявляет — static const FName LevelEditorStatusBarName = "LevelEditor.StatusBar";
2459 Возвращает LevelEditorStatusBarName
```

<a id="sym-1053311"></a>

## SLevelEditor::AddViewportOverlayWidget

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2462 · function

```
void SLevelEditor::AddViewportOverlayWidget(TSharedRef<SWidget> InWidget,int32 ZOrder,TSharedPtr<IAssetViewport> InViewport)
```

AST · строки 2462–2472

```
2464 Если (InViewport != nullptr)
2466   Вызывает InViewport->AddOverlayWidget(InWidget, ZOrder)
2468 Иначе
2468   Если (TSharedPtr<SLevelViewport> ActiveViewport = GetActiveViewport())
2470     Вызывает ActiveViewport->AddOverlayWidget(InWidget, ZOrder)
```

<a id="sym-1053312"></a>

## SLevelEditor::RemoveViewportOverlayWidget

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2474 · function

```
void SLevelEditor::RemoveViewportOverlayWidget(TSharedRef<SWidget> InWidget,TSharedPtr<IAssetViewport> InViewport)
```

AST · строки 2474–2484

```
2476 Если (InViewport != nullptr)
2478   Вызывает InViewport->RemoveOverlayWidget(InWidget)
2480 Иначе
2480   Если (TSharedPtr<SLevelViewport> ActiveViewport = GetActiveViewport())
2482     Вызывает ActiveViewport->RemoveOverlayWidget(InWidget)
```

<a id="sym-1053313"></a>

## SLevelEditor::GetActiveViewportWidgetSize

Source/Editor/LevelEditor/Private/SLevelEditor.cpp, строка 2486 · function

```
FVector2f SLevelEditor::GetActiveViewportWidgetSize() const
```

AST · строки 2486–2503

```
2488 Если (TSharedPtr<SLevelViewport> ActiveViewport = GetActiveViewport())
2490   Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( ActiveViewport->GetActiveViewport(), ActiveViewport->GetViewportClient()->GetScene(), ActiveViewport->GetViewportClient()->EngineShowFlags) .SetRealtimeUpdate(ActiveViewport->IsRealtime()));
2496   Объявляет — FSceneView* SceneView = ActiveViewport->GetViewportClient()->CalcSceneView(&ViewFamily);
2497   Объявляет — const float InvDpiScale = 1.0f / ActiveViewport->GetViewportClient()->GetDPIScale();
2498   Объявляет — const float MaxX = static_cast<float>(SceneView->UnscaledViewRect.Width()) * InvDpiScale;
2499   Объявляет — const float MaxY = static_cast<float>(SceneView->UnscaledViewRect.Height()) * InvDpiScale;
2500   Возвращает FVector2f(MaxX, MaxY)
2502 Возвращает FVector2f::ZeroVector
```

<a id="sym-1053314"></a>

## SLevelEditor::SLATE_BEGIN_ARGS

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 41 · function

```
SLevelEditor::SLATE_BEGIN_ARGS(SLevelEditor)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1053315"></a>

## SLevelEditor::SLevelEditor

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 48 · prototype

```
SLATE_END_ARGS () SLevelEditor::SLevelEditor()
```

Комментарий исходника

```
Constructor
```

<a id="sym-1053316"></a>

## SLevelEditor::~SLevelEditor

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 50 · prototype

```
SLevelEditor::~SLevelEditor()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053230)

<a id="sym-1053317"></a>

## SLevelEditor::Construct

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 57 · prototype

```
void SLevelEditor::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Constructs this widget

@param InArgs    Declaration from which to construct the widget
```

<a id="sym-1053318"></a>

## SLevelEditor::Initialize

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 63 · prototype

```
void SLevelEditor::Initialize(const TSharedRef<SDockTab> & OwnerTab,const TSharedRef<SWindow> & OwnerWindow)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053228)

Комментарий исходника

```
Initialize the newly constructed level editor UI, needed because restoring the layout could trigger showing tabs
that immediately try to get a reference to the current level editor.
```

<a id="sym-1053319"></a>

## SLevelEditor::GetActiveViewport

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 71 · prototype

```
TSharedPtr<class SLevelViewport> SLevelEditor::GetActiveViewport() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053235)

Комментарий исходника

```
Gets the currently active viewport in the level editor
@todo Slate: Needs a better implementation 

@return The active viewport.  If multiple are active it returns the first one
```

<a id="sym-1053320"></a>

## SLevelEditor::GetElementSelectionSet

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 74 · prototype

```
const UTypedElementSelectionSet * SLevelEditor::GetElementSelectionSet() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053281)

Комментарий исходника

```
ILevelEditor interface
```

<a id="sym-1053321"></a>

## SLevelEditor::GetMutableElementSelectionSet

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 75 · prototype

```
UTypedElementSelectionSet * SLevelEditor::GetMutableElementSelectionSet()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053282)

<a id="sym-1053322"></a>

## SLevelEditor::SummonLevelViewportContextMenu

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 76 · prototype

```
void SLevelEditor::SummonLevelViewportContextMenu(const FTypedElementHandle & HitProxyElement=FTypedElementHandle ())
```

[Разбор связанной реализации](symbols-1054.md#sym-1053283)

<a id="sym-1053323"></a>

## SLevelEditor::GetLevelViewportContextMenuTitle

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 77 · prototype

```
FText SLevelEditor::GetLevelViewportContextMenuTitle() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053284)

<a id="sym-1053324"></a>

## SLevelEditor::SummonLevelViewportViewOptionMenu

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 78 · prototype

```
void SLevelEditor::SummonLevelViewportViewOptionMenu(const ELevelViewportType ViewOption)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053285)

<a id="sym-1053325"></a>

## SLevelEditor::GetHostedToolkits

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 79 · prototype

```
const TArray<TSharedPtr<class IToolkit>> & SLevelEditor::GetHostedToolkits() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053286)

<a id="sym-1053326"></a>

## SLevelEditor::GetViewports

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 80 · prototype

```
TArray<TSharedPtr<SLevelViewport>> SLevelEditor::GetViewports() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053287)

<a id="sym-1053327"></a>

## SLevelEditor::GetViewportsByTab

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 81 · prototype

```
TMap<int32,TArray<TSharedPtr<SLevelViewport>>> SLevelEditor::GetViewportsByTab() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053288)

<a id="sym-1053328"></a>

## SLevelEditor::GetActiveViewportInterface

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 82 · prototype

```
TSharedPtr<SLevelViewport> SLevelEditor::GetActiveViewportInterface()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053289)

<a id="sym-1053329"></a>

## SLevelEditor::AppendCommands

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 83 · prototype

```
void SLevelEditor::AppendCommands(const TSharedRef<FUICommandList> & InCommandsToAppend)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053290)

<a id="sym-1053330"></a>

## SLevelEditor::AddStandaloneLevelViewport

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 84 · prototype

```
void SLevelEditor::AddStandaloneLevelViewport(const TSharedRef<SLevelViewport> & LevelViewport)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053302)

<a id="sym-1053331"></a>

## SLevelEditor::TryInvokeTab

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 90 · prototype

```
TSharedPtr<SDockTab> SLevelEditor::TryInvokeTab(FName TabID)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053260)

Комментарий исходника

```
Given a tab ID, summons a new tab in the position saved in the current layout, or in a default position.
@return the invoked tab
```

<a id="sym-1053332"></a>

## SLevelEditor::SyncDetailsToSelection

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 96 · prototype

```
void SLevelEditor::SyncDetailsToSelection()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053261)

Комментарий исходника

```
Sync the details panel to the current selection
Will spawn a new details window if required (and possible) due to other details windows being locked
```

<a id="sym-1053333"></a>

## SLevelEditor::HasActivePlayInEditorViewport

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 101 · prototype

```
bool SLevelEditor::HasActivePlayInEditorViewport() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053233)

Комментарий исходника

```
@return true if the level editor has a viewport currently being used for pie
```

<a id="sym-1053334"></a>

## SLevelEditor::GetTabTitle

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 104 · prototype

```
FText SLevelEditor::GetTabTitle() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053231)

Комментарий исходника

```
@return	Returns the title to display in the level editor's tab label
```

<a id="sym-1053335"></a>

## SLevelEditor::GetTabSuffix

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 107 · prototype

```
FText SLevelEditor::GetTabSuffix() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053232)

Комментарий исходника

```
@return	Returns the suffix to display in the level editor's after tab label
```

<a id="sym-1053336"></a>

## SLevelEditor::OnKeyDownInViewport

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 115 · prototype

```
FReply SLevelEditor::OnKeyDownInViewport(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053279)

Комментарий исходника

```
Processes level editor keybindings using events made in a viewport

@param MyGeometry		Information about the size and position of the viewport widget
@param InKeyEvent	The event which just occurred
```

<a id="sym-1053337"></a>

## SLevelEditor::GetLevelEditorActions

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 118 · function

```
const TSharedPtr<FUICommandList> & SLevelEditor::GetLevelEditorActions() const
```

Границы Ctags · строки 118–121

```
120 Возвращает LevelEditorCommands
```

<a id="sym-1053338"></a>

## SLevelEditor::GetParentWidget

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 124 · prototype

```
TSharedRef<class SWidget> SLevelEditor::GetParentWidget()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053236)

Комментарий исходника

```
IToolKitHost interface
```

<a id="sym-1053339"></a>

## SLevelEditor::BringToFront

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 125 · prototype

```
void SLevelEditor::BringToFront()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053237)

<a id="sym-1053340"></a>

## SLevelEditor::GetTabManager

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 126 · prototype

```
TSharedPtr<FTabManager> SLevelEditor::GetTabManager() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053240)

<a id="sym-1053341"></a>

## SLevelEditor::OnToolkitHostingStarted

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 127 · prototype

```
void SLevelEditor::OnToolkitHostingStarted(const TSharedRef<class IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053238)

<a id="sym-1053342"></a>

## SLevelEditor::OnToolkitHostingFinished

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 128 · prototype

```
void SLevelEditor::OnToolkitHostingFinished(const TSharedRef<class IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053239)

<a id="sym-1053343"></a>

## SLevelEditor::GetWorld

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 129 · prototype

```
UWorld * SLevelEditor::GetWorld() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053291)

<a id="sym-1053344"></a>

## SLevelEditor::CreateActorDetails

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 130 · prototype

```
TSharedRef<SWidget> SLevelEditor::CreateActorDetails(const FName TabIdentifier)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053303)

<a id="sym-1053345"></a>

## SLevelEditor::SetActorDetailsRootCustomization

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 131 · prototype

```
void SLevelEditor::SetActorDetailsRootCustomization(TSharedPtr<FDetailsViewObjectFilter> InActorDetailsObjectFilter,TSharedPtr<IDetailRootObjectCustomization> InActorDetailsRootCustomization)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053305)

<a id="sym-1053346"></a>

## SLevelEditor::AddActorDetailsSCSEditorUICustomization

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 132 · prototype

```
void SLevelEditor::AddActorDetailsSCSEditorUICustomization(TSharedPtr<ISCSEditorUICustomization> ActorDetailsSCSEditorUICustomization)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053306)

<a id="sym-1053347"></a>

## SLevelEditor::RemoveActorDetailsSCSEditorUICustomization

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 133 · prototype

```
void SLevelEditor::RemoveActorDetailsSCSEditorUICustomization(TSharedPtr<ISCSEditorUICustomization> ActorDetailsSCSEditorUICustomization)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053307)

<a id="sym-1053348"></a>

## SLevelEditor::GetEditorModeManager

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 134 · prototype

```
FEditorModeTools & SLevelEditor::GetEditorModeManager() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053308)

<a id="sym-1053349"></a>

## SLevelEditor::GetCommonActions

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 135 · prototype

```
UTypedElementCommonActions * SLevelEditor::GetCommonActions() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053309)

<a id="sym-1053350"></a>

## SLevelEditor::GetStatusBarName

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 136 · prototype

```
FName SLevelEditor::GetStatusBarName() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053310)

<a id="sym-1053351"></a>

## SLevelEditor::OnActiveViewportChanged

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 137 · function

```
FOnActiveViewportChanged & SLevelEditor::OnActiveViewportChanged()
```

Границы Ctags · строки 137–137

```
137 Возвращает OnActiveViewportChangedDelegate
```

<a id="sym-1053352"></a>

## SLevelEditor::AddViewportOverlayWidget

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 138 · prototype

```
void SLevelEditor::AddViewportOverlayWidget(TSharedRef<SWidget>,int32 ZOrder=INDEX_NONE,TSharedPtr<IAssetViewport> InViewport=nullptr)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053311)

<a id="sym-1053353"></a>

## SLevelEditor::RemoveViewportOverlayWidget

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 139 · prototype

```
void SLevelEditor::RemoveViewportOverlayWidget(TSharedRef<SWidget>,TSharedPtr<IAssetViewport> InViewport=nullptr)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053312)

<a id="sym-1053354"></a>

## SLevelEditor::GetActiveViewportWidgetSize

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 142 · prototype

```
FVector2f SLevelEditor::GetActiveViewportWidgetSize() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053313)

<a id="sym-1053355"></a>

## SLevelEditor::Tick

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 144 · prototype

```
void SLevelEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053234)

Комментарий исходника

```
Tick to check the ActiveViewport
```

<a id="sym-1053356"></a>

## SLevelEditor::SupportsKeyboardFocus

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 147 · function

```
bool SLevelEditor::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 147–150

```
149 Возвращает true
```

<a id="sym-1053357"></a>

## SLevelEditor::AttachSequencer

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 153 · prototype

```
TSharedPtr<SDockTab> SLevelEditor::AttachSequencer(TSharedPtr<SWidget> SequencerWidget,TSharedPtr<IAssetEditorInstance> NewSequencerAssetEditor)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053241)

Комментарий исходника

```
Attaches a sequencer asset editor used to animate objects in the level to this level editor
```

<a id="sym-1053358"></a>

## SLevelEditor::GetSceneOutlinerInitializationOptions

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 156 · prototype

```
void SLevelEditor::GetSceneOutlinerInitializationOptions(const FName TabIdentifier,FSceneOutlinerInitializationOptions & OutInitOptions)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053243)

Комментарий исходника

```
Gets the default FSceneOutlinerInitializationOptions for this Level Editor's Scene Outliners
```

<a id="sym-1053359"></a>

## SLevelEditor::GetAllSceneOutliners

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 159 · prototype

```
TArray<TWeakPtr<ISceneOutliner>> SLevelEditor::GetAllSceneOutliners() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053245)

Комментарий исходника

```
Get an array containing weak pointers to all 4 Scene Outliners which could be potentially active
```

<a id="sym-1053360"></a>

## SLevelEditor::SetMostRecentlyUsedSceneOutliner

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 162 · prototype

```
void SLevelEditor::SetMostRecentlyUsedSceneOutliner(FName OutlinerIdentifier)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053246)

Комментарий исходника

```
Set the outliner with the given name as the most recently interacted with
```

<a id="sym-1053361"></a>

## SLevelEditor::GetMostRecentlyUsedSceneOutliner

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 165 · prototype

```
TSharedPtr<ISceneOutliner> SLevelEditor::GetMostRecentlyUsedSceneOutliner()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053249)

Комментарий исходника

```
Return the most recently interacted with Outliner
```

<a id="sym-1053362"></a>

## SLevelEditor::GetWorldHierarchy

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 167 · function

```
TWeakPtr<UE::WorldHierarchy::IWorldHierarchy> SLevelEditor::GetWorldHierarchy()
```

AST · строки 167–167

```
167 Возвращает WorldHierarchy
```

<a id="sym-1053363"></a>

## SLevelEditor::GetTitleBarMessageWidget

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 169 · function

```
TSharedRef<SWidget> SLevelEditor::GetTitleBarMessageWidget() const
```

Возвращает результат TtileBarMessageBox.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает TtileBarMessageBox.ToSharedRef()
```

<a id="sym-1053364"></a>

## SLevelEditor::SpawnLevelEditorTab

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 172 · prototype

```
TSharedRef<SDockTab> SLevelEditor::SpawnLevelEditorTab(const FSpawnTabArgs & Args,FName TabIdentifier,FString InitializationPayload)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053258)

<a id="sym-1053365"></a>

## SLevelEditor::CanSpawnLevelEditorTab

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 173 · prototype

```
bool SLevelEditor::CanSpawnLevelEditorTab(const FSpawnTabArgs & Args,FName TabIdentifier)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053259)

<a id="sym-1053366"></a>

## SLevelEditor::SummonDetailsPanel

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 175 · prototype

```
TSharedRef<SDockTab> SLevelEditor::SummonDetailsPanel(FName Identifier)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053250)

Комментарий исходника

```
TSharedRef<SDockTab> SpawnLevelEditorModeTab(const FSpawnTabArgs& Args, FEdMode* EditorMode);
```

<a id="sym-1053367"></a>

## SLevelEditor::BindCommands

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 180 · prototype

```
void SLevelEditor::BindCommands()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053224)

Комментарий исходника

```
Binds UI commands to actions for the level editor
```

<a id="sym-1053368"></a>

## SLevelEditor::RegisterMenus

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 183 · prototype

```
void SLevelEditor::RegisterMenus()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053225)

Комментарий исходника

```
Registers menus associated with level editor
```

<a id="sym-1053369"></a>

## SLevelEditor::RestoreContentArea

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 189 · prototype

```
TSharedRef<SWidget> SLevelEditor::RestoreContentArea(const TSharedRef<SDockTab> & OwnerTab,const TSharedRef<SWindow> & OwnerWindow)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053270)

Комментарий исходника

```
Fills the level editor with content, using the layout string, or the default if
no layout string is passed in
```

<a id="sym-1053370"></a>

## SLevelEditor::HandleExperimentalSettingChanged

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 192 · prototype

```
void SLevelEditor::HandleExperimentalSettingChanged(FName PropertyName)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053271)

Комментарий исходника

```
Called when a property is changed
```

<a id="sym-1053371"></a>

## SLevelEditor::RefreshEditorModeCommands

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 195 · prototype

```
void SLevelEditor::RefreshEditorModeCommands()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053277)

Комментарий исходника

```
Rebuilds the command list for spawning editor modes, this is done when new modes are registered.
```

<a id="sym-1053372"></a>

## SLevelEditor::EditorModeCommandsChanged

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 198 · prototype

```
void SLevelEditor::EditorModeCommandsChanged()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053276)

Комментарий исходника

```
Editor mode has been added or removed, clears cached command list so it will be rebuilt
```

<a id="sym-1053373"></a>

## SLevelEditor::GetEditorModeTabId

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 201 · prototype

```
FName SLevelEditor::GetEditorModeTabId(FEditorModeID ModeID)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053272)

Комментарий исходника

```
Gets the tabId mapping to an editor mode
```

<a id="sym-1053374"></a>

## SLevelEditor::ToggleEditorMode

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 204 · prototype

```
void SLevelEditor::ToggleEditorMode(FEditorModeID ModeID)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053273)

Комментарий исходника

```
Toggles the editor mode on and off, this is what the auto generated editor mode commands are mapped to.
```

<a id="sym-1053375"></a>

## SLevelEditor::IsModeActive

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 207 · prototype

```
bool SLevelEditor::IsModeActive(FEditorModeID ModeID)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053274)

Комментарий исходника

```
Checks if the editor mode is active for the auto-generated editor mode command.
```

<a id="sym-1053376"></a>

## SLevelEditor::ShouldShowModeInToolbar

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 210 · prototype

```
bool SLevelEditor::ShouldShowModeInToolbar(FEditorModeID ModeID)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053275)

Комментарий исходника

```
Checks if the editor mode is visible for the auto-generated editor mode command.
```

<a id="sym-1053377"></a>

## SLevelEditor::OnKeyDown

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 218 · prototype

```
FReply SLevelEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053278)

Комментарий исходника

```
Processes keybindings on the level editor

@param MyGeometry		Information about the size and position of the level editor widget
@param InKeyEvent	The event which just occurred
```

<a id="sym-1053378"></a>

## SLevelEditor::OnLayoutHasChanged

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 221 · prototype

```
void SLevelEditor::OnLayoutHasChanged()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053280)

Комментарий исходника

```
Callback for when the level editor layout has changed
```

<a id="sym-1053379"></a>

## SLevelEditor::ConstructTitleBarMessages

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 224 · prototype

```
void SLevelEditor::ConstructTitleBarMessages()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053229)

Комментарий исходника

```
Constructs the title bar message widget
```

<a id="sym-1053380"></a>

## SLevelEditor::BuildViewportTab

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 227 · prototype

```
TSharedRef<SDockTab> SLevelEditor::BuildViewportTab(const FText & Label,const FString LayoutId,const FString & InitializationPayload)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053262)

Комментарий исходника

```
Builds a viewport tab.
```

<a id="sym-1053381"></a>

## SLevelEditor::OnViewportTabClosed

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 230 · prototype

```
void SLevelEditor::OnViewportTabClosed(TSharedRef<SDockTab> ClosedTab)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053264)

Комментарий исходника

```
Called when a viewport tab is closed
```

<a id="sym-1053382"></a>

## SLevelEditor::OnToolboxTabClosed

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 233 · prototype

```
void SLevelEditor::OnToolboxTabClosed(TSharedRef<SDockTab> ClosedTab)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053266)

Комментарий исходника

```
Called when the toolbox tab is closed
```

<a id="sym-1053383"></a>

## SLevelEditor::SaveViewportTabInfo

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 236 · prototype

```
void SLevelEditor::SaveViewportTabInfo(TSharedRef<const class FLevelViewportTabContent> ViewportTabContent)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053267)

Комментарий исходника

```
Save the information about the given viewport in the transient viewport information
```

<a id="sym-1053384"></a>

## SLevelEditor::RestoreViewportTabInfo

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 239 · prototype

```
void SLevelEditor::RestoreViewportTabInfo(TSharedRef<FLevelViewportTabContent> ViewportTabContent) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053268)

Комментарий исходника

```
Restore the information about the given viewport from the transient viewport information
```

<a id="sym-1053385"></a>

## SLevelEditor::ResetViewportTabInfo

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 242 · prototype

```
void SLevelEditor::ResetViewportTabInfo()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053269)

Комментарий исходника

```
Reset the transient viewport information
```

<a id="sym-1053386"></a>

## SLevelEditor::HandleEditorMapChange

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 245 · prototype

```
void SLevelEditor::HandleEditorMapChange(uint32 MapChangeFlags)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053292)

Комментарий исходника

```
Handles Editor map changes
```

<a id="sym-1053387"></a>

## SLevelEditor::HandleAssetsDeleted

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 248 · prototype

```
void SLevelEditor::HandleAssetsDeleted(const TArray<UClass * > & DeletedClasses)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053293)

Комментарий исходника

```
Handles deletion of assets
```

<a id="sym-1053388"></a>

## SLevelEditor::OnIsmInstanceRemoving

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 251 · prototype

```
void SLevelEditor::OnIsmInstanceRemoving(const FSMInstanceElementId & SMInstanceElementId,int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053294)

Комментарий исходника

```
Handles events where an instance of an Instanced Static Mesh is about to be removed.
```

<a id="sym-1053389"></a>

## SLevelEditor::OnElementSelectionChanged

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 254 · prototype

```
void SLevelEditor::OnElementSelectionChanged(const UTypedElementSelectionSet * SelectionSet,bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053295)

Комментарий исходника

```
Called when element selection changes
```

<a id="sym-1053390"></a>

## SLevelEditor::OnActorSelectionChanged

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 257 · prototype

```
void SLevelEditor::OnActorSelectionChanged(const TArray<UObject * > & NewSelection,bool bForceRefresh)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053296)

Комментарий исходника

```
Called when actor selection changes
```

<a id="sym-1053391"></a>

## SLevelEditor::OnOverridePropertyEditorSelection

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 260 · prototype

```
void SLevelEditor::OnOverridePropertyEditorSelection(const TArray<AActor * > & NewSelection,bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053297)

Комментарий исходника

```
Called to set property editors to show the given actors, even if those actors aren't in the current selection set
```

<a id="sym-1053392"></a>

## SLevelEditor::OnLevelActorDeleted

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 263 · prototype

```
void SLevelEditor::OnLevelActorDeleted(AActor * InActor)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053298)

Комментарий исходника

```
Called when an actor is destroyed
```

<a id="sym-1053393"></a>

## SLevelEditor::OnLevelActorOuterChanged

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 266 · prototype

```
void SLevelEditor::OnLevelActorOuterChanged(AActor * InActor=nullptr,UObject * InOldOuter=nullptr)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053299)

Комментарий исходника

```
Called when an actor changes outer
```

<a id="sym-1053394"></a>

## SLevelEditor::RegisterStatusBarTools

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 269 · prototype

```
void SLevelEditor::RegisterStatusBarTools()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053300)

Комментарий исходника

```
Registers toolbar options for the level editor status bar
```

<a id="sym-1053395"></a>

## SLevelEditor::GetAllActorDetails

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 272 · prototype

```
TArray<TSharedRef<SActorDetails>> SLevelEditor::GetAllActorDetails() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053304)

Комментарий исходника

```
@return All valid actor details panels
```

<a id="sym-1053396"></a>

## SLevelEditor::CreateSceneOutliner

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 275 · prototype

```
TSharedRef<ISceneOutliner> SLevelEditor::CreateSceneOutliner(FName TabIdentifier)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053252)

Комментарий исходника

```
Create a Scene Outliner for the Level Editor
```

<a id="sym-1053397"></a>

## SLevelEditor::OnExtendSceneOutlinerTabContextMenu

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 278 · prototype

```
void SLevelEditor::OnExtendSceneOutlinerTabContextMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053254)

Комментарий исходника

```
Function to extend the context menu for the outliner tab
```

<a id="sym-1053398"></a>

## SLevelEditor::GetSceneOutlinerLabel

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 281 · prototype

```
FText SLevelEditor::GetSceneOutlinerLabel(FName SceneOutlinerTabIdentifier)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053257)

Комментарий исходника

```
Helper function to get the display name for an outliner
```

<a id="sym-1053399"></a>

## SLevelEditor::ResetMostRecentOutliner

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 284 · prototype

```
void SLevelEditor::ResetMostRecentOutliner()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053247)

Комментарий исходника

```
Sets the first available outliner as the most recent outliner
```

<a id="sym-1053400"></a>

## SLevelEditor::RegisterViewportInteractions

Source/Editor/LevelEditor/Private/SLevelEditor.h, строка 286 · prototype

```
void SLevelEditor::RegisterViewportInteractions(UViewportInteractionsBehaviorSource * Source) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053248)

<a id="sym-1053401"></a>

## SPackageItem::SLATE_BEGIN_ARGS

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.cpp, строка 35 · function

```
SPackageItem::SLATE_BEGIN_ARGS(SPackageItem)
```

AST · строки 35–37

```
36 Инициализирует — : _Item()
37 Пустое тело функции.
```

<a id="sym-1053402"></a>

## SPackageItem::SLATE_ARGUMENT

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.cpp, строка 39 · function

```
SPackageItem::SLATE_ARGUMENT(TSharedPtr<SLevelEditorBuildAndSubmit::FPackageItem>,Item)
```

Границы Ctags · строки 39–108

```
50 Если (NAME_NameColumn == ColumnName)
54   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 1.f) [ SNew(SCheckBox) .OnCheckStateChanged(this, &SPackageItem::OnCheckStateChanged) .IsChecked(Item->Selected ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("BuildAndSubmit.NormalFont")) .Text(FText::FromString(Item->Name)) .ToolTipText(FText::FromString(Item->Name)) ] ]
71 Иначе
71   Если (NAME_StateColumn == ColumnName)
75     Объявляет — FText StateText;
76     Если (Item->SourceControlState->IsCheckedOut())
78       Записывает в StateText значение LOCTEXT("SourceControlState_CheckedOut", "CHECKED OUT")
80     Иначе
80       Если (!Item->SourceControlState->IsSourceControlled())
82         Записывает в StateText значение LOCTEXT("SourceControlState_NotInDepot", "NOT IN DEPOT")
84       Иначе
84         Если (Item->SourceControlState->IsAdded())
86           Записывает в StateText значение LOCTEXT("SourceControlState_OpenForAdd", "OPEN FOR ADD")
88         Иначе
90           Записывает в StateText значение LOCTEXT("SourceControlState_Unknown", "UNKNOWN")
93     Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(5.f, 0.f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("BuildAndSubmit.SmallFont")) .Text(StateText) ]
104   Иначе
106     Возвращает SNullWidget::NullWidget
```

<a id="sym-1053403"></a>

## SPackageItem::Construct

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.cpp, строка 115 · function

```
void SPackageItem::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 115–120

```
117 Записывает в Item значение InArgs._Item
119 Вызывает FSuperRowType::Construct( FSuperRowType::FArguments(), InOwnerTableView )
```

<a id="sym-1053404"></a>

## SPackageItem::OnCheckStateChanged

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.cpp, строка 124 · function

```
void SPackageItem::OnCheckStateChanged(const ECheckBoxState NewCheckedState)
```

AST · строки 124–127

```
126 Записывает в Item->Selected значение (NewCheckedState == ECheckBoxState::Checked)
```

<a id="sym-1053405"></a>

## SLevelEditorBuildAndSubmit::~SLevelEditorBuildAndSubmit

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.cpp, строка 133 · function

```
SLevelEditorBuildAndSubmit::~SLevelEditorBuildAndSubmit()
```

AST · строки 133–138

```
135 Вызывает UPackage::PackageDirtyStateChangedEvent.RemoveAll(this)
137 Вызывает ISourceControlModule::Get().GetProvider().UnregisterSourceControlStateChanged_Handle(OnSourceControlStateChangedDelegateHandle)
```

<a id="sym-1053406"></a>

## SLevelEditorBuildAndSubmit::Construct

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.cpp, строка 140 · function

```
void SLevelEditorBuildAndSubmit::Construct(const FArguments & InArgs,const TSharedRef<class ILevelEditor> & OwningLevelEditor)
```

AST · строки 140–290

```
142 Записывает в bIsExtraPackagesSectionExpanded значение false
143 Записывает в LevelEditor значение OwningLevelEditor
145 Объявляет — TSharedRef< SHeaderRow > PackagesListHeaderRow = SNew( SHeaderRow ) + SHeaderRow::Column(NAME_NameColumn) .FillWidth(SIZE_NameColumn) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding( 0.0f, 3.0f, 0.0f, 0.0f ) [ SNew( STextBlock ) .Text(LOCTEXT("ColumnHeader_Name", "Name")) ] ] + SHeaderRow::Column(NAME_StateColumn) .FillWidth(SIZE_StateColumn) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding( 0.0f, 3.0f, 0.0f, 0.0f ) [ SNew( STextBlock ) .Text(LOCTEXT("ColumnHeader_State", "State")) ] ];
172 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(5.f) [ SNew(SExpandableArea) .AreaTitle(LOCTEXT("DescriptionSectionTitle", "Submission Description")) .Padding(2.f) .BodyContent() [ SAssignNew(DescriptionBox, SEditableTextBox) .HintText(LOCTEXT("DescriptionDefaultText", "Enter change description here...")) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(5) [ SNew(SExpandableArea ) .AreaTitle(LOCTEXT("ExtraPackagesSectionTitle", "Additional Files to Submit")) .Padding(2.f) .InitiallyCollapsed(true) .MaxHeight(300.f) .OnAreaExpansionChanged(this, &SLevelEditorBuildAndSubmit::OnShowHideExtraPackagesSection) .BodyContent() [ SNew(SListView<TSharedPtr<FPackageItem>>) .ListItemsSource(&PackagesList) .OnGenerateRow( this, &SLevelEditorBuildAndSubmit::OnGenerateWidgetForPackagesList ) .SelectionMode( ESelectionMode::None ) .HeaderRow(PackagesListHeaderRow) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(5.f) [ SNew( SExpandableArea ) .AreaTitle(LOCTEXT("BuildOptionsSectionTitle", "Build Options")) .Padding(2.f) .BodyContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ SAssignNew(NoSubmitOnMapErrorBox, SCheckBox) [ SNew(STextBlock) .Text(LOCTEXT("NoSubmitMapErrorsButtonLabel", "Don't Submit in Event of Map Errors")) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ SAssignNew(NoSubmitOnSaveErrorBox, SCheckBox) [ SNew(STextBlock) .Text(LOCTEXT("NoSubmitSaveErrorsButtonLabel", "Don't Submit in Event of Save Errors")) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ SAssignNew(ShowPackagesNotInSCBox, SCheckBox) .OnCheckStateChanged(this, &SLevelEditorBuildAndSubmit::OnShowPackagesNotInSCBoxChanged) [ SNew(STextBlock) .Text(LOCTEXT("ShowPackagesButtonLabel", "Show Files not in Revision Control")) ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ SAssignNew(AddFilesToSCBox, SCheckBox) .IsChecked(ECheckBoxState::Checked) [ SNew(STextBlock) .Text(LOCTEXT("AddFilesButtonLabel", "Add Files to Revision Control if Necessary")) ] ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(5.f) .HAlign(HAlign_Right) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.f, 0.f, 10.f, 0.f) [ SNew(SButton) .OnClicked(this, &SLevelEditorBuildAndSubmit::OnBuildAndCloseClicked) .Text(LOCTEXT("BuildAndCloseButtonLabel", "Build and Close")) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .OnClicked(this, &SLevelEditorBuildAndSubmit::OnBuildClicked) .Text(LOCTEXT("BuildButtonLabel", "Build")) ] ] ]
285 Вызывает UpdatePackagesList()
287 Записывает в OnSourceControlStateChangedDelegateHandle значение ISourceControlModule::Get().GetProvider().RegisterSourceControlStateChanged_Handle(FSourceControlStateChanged::FDelegate::CreateRaw(this, &SLevelEditorBuildAndSubmit::OnSourceControlStateChanged))
289 Вызывает UPackage::PackageDirtyStateChangedEvent.AddRaw(this, &SLevelEditorBuildAndSubmit::OnEditorPackageModified)
```

<a id="sym-1053407"></a>

## SLevelEditorBuildAndSubmit::OnEditorPackageModified

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.cpp, строка 292 · function

```
void SLevelEditorBuildAndSubmit::OnEditorPackageModified(UPackage * Package)
```

AST · строки 292–298

```
294 Если (bIsExtraPackagesSectionExpanded && Package->IsDirty())
296   Вызывает UpdatePackagesList()
```

<a id="sym-1053408"></a>

## SLevelEditorBuildAndSubmit::OnSourceControlStateChanged

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.cpp, строка 300 · function

```
void SLevelEditorBuildAndSubmit::OnSourceControlStateChanged()
```

AST · строки 300–308

```
302 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SLevelEditorBuildAndSubmit::OnSourceControlStateChanged)
304 Если (bIsExtraPackagesSectionExpanded)
306   Вызывает UpdatePackagesList()
```

<a id="sym-1053409"></a>

## SLevelEditorBuildAndSubmit::OnGenerateWidgetForPackagesList

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.cpp, строка 310 · function

```
TSharedRef<ITableRow> SLevelEditorBuildAndSubmit::OnGenerateWidgetForPackagesList(TSharedPtr<FPackageItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 310–314

```
312 Возвращает SNew( SPackageItem, OwnerTable ) .Item( InItem )
```

<a id="sym-1053410"></a>

## SLevelEditorBuildAndSubmit::UpdatePackagesList

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.cpp, строка 316 · function

```
void SLevelEditorBuildAndSubmit::UpdatePackagesList()
```

AST · строки 316–361

```
318 Объявляет — int32 NumSelected = 0;
319 Вызывает PackagesList.Empty()
321 Объявляет — TMap<FString, FSourceControlStatePtr> PackageStates;
322 Вызывает FEditorFileUtils::FindAllSubmittablePackageFiles( PackageStates, false )
323 Цикл — for (TMap<FString, FSourceControlStatePtr>::TConstIterator PackageIter(PackageStates); PackageIter; ++PackageIter)
325   Объявляет — FString PackageName = *PackageIter.Key();
326   Объявляет — const FSourceControlStatePtr CurPackageSCCState = PackageIter.Value();
329   Если ( CurPackageSCCState.IsValid() && (CurPackageSCCState->IsSourceControlled() || ShowPackagesNotInSCBox->IsChecked()) )
331     Объявляет — UPackage* Package = FindPackage(NULL, *PackageName);
332     Если (Package != NULL)
334       Объявляет — bool bSelected = false;
335       Если (CurPackageSCCState->IsCheckedOut() || CurPackageSCCState->IsAdded())
337         Если (Package->IsDirty())
340           Записывает в bSelected значение true
344       Объявляет — TSharedPtr<FPackageItem> Item(new FPackageItem());
345       Записывает в Item->Name значение PackageName
346       Записывает в Item->SourceControlState значение CurPackageSCCState
347       Записывает в Item->Selected значение bSelected
350       Если (CurPackageSCCState->IsSourceControlled())
352         Вызывает PackagesList.Insert(Item, NumSelected++)
354       Иначе
356         Вызывает PackagesList.Add(Item)
```

<a id="sym-1053411"></a>

## SLevelEditorBuildAndSubmit::OnBuildAndCloseClicked

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.cpp, строка 363 · function

```
FReply SLevelEditorBuildAndSubmit::OnBuildAndCloseClicked()
```

AST · строки 363–374

```
365 Вызывает OnBuildClicked()
368 Если (ParentDockTab.IsValid())
370   Вызывает ParentDockTab.Pin()->RemoveTabFromParent()
373 Возвращает FReply::Handled()
```

<a id="sym-1053412"></a>

## SLevelEditorBuildAndSubmit::OnBuildClicked

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.cpp, строка 376 · function

```
FReply SLevelEditorBuildAndSubmit::OnBuildClicked()
```

AST · строки 376–432

```
378 Вызывает FLevelEditorActionCallbacks::ConfigureLightingBuildOptions(FLightingBuildOptions())
381 Объявляет — FEditorBuildUtils::FEditorAutomatedBuildSettings BuildSettings;
384 Записывает в BuildSettings.BuildErrorBehavior значение NoSubmitOnMapErrorBox->IsChecked() ? FEditorBuildUtils::ABB_FailOnError : FEditorBuildUtils::ABB_ProceedOnError
385 Записывает в BuildSettings.FailedToSaveBehavior значение NoSubmitOnSaveErrorBox->IsChecked() ? FEditorBuildUtils::ABB_FailOnError : FEditorBuildUtils::ABB_ProceedOnError
386 Записывает в BuildSettings.bCheckInPackages значение true
387 Записывает в BuildSettings.bAutoAddNewFiles значение AddFilesToSCBox->IsChecked()
389 Цикл — for (int32 i = 0; i < PackagesList.Num(); i++)
391   Объявляет — TSharedPtr<FPackageItem> Item = PackagesList[i];
393   Если (Item->Selected)
395     Вызывает BuildSettings.PackagesToCheckIn.Add(Item->Name)
399 Записывает в BuildSettings.ChangeDescription значение DescriptionBox->GetText().ToString()
402 Записывает в BuildSettings.bShutdownEditorOnCompletion значение false
405 Записывает в BuildSettings.NewMapBehavior значение FEditorBuildUtils::ABB_PromptOnError
406 Записывает в BuildSettings.UnableToCheckoutFilesBehavior значение FEditorBuildUtils::ABB_PromptOnError
409 Объявляет — FText ErrorMessage;
410 Вызывает FEditorBuildUtils::EditorAutomatedBuildAndSubmit( BuildSettings, ErrorMessage )
415 Если ( !ErrorMessage.IsEmpty() )
417   Объявляет — FMessageLog BuildAndSubmitErrors("BuildAndSubmitErrors");
418   Вызывает BuildAndSubmitErrors.NewPage(LOCTEXT("BuildAndSubmitErrorsNewPage", "Build and Submit"))
420   Объявляет — TArray<FString> Errors;
421   Вызывает ErrorMessage.ToString().Replace(LINE_TERMINATOR, TEXT("\n")).ParseIntoArray(Errors, TEXT("\n"), true)
423   Цикл — for (int32 ErrorIdx = 0; ErrorIdx < Errors.Num(); ErrorIdx++)
425     Вызывает BuildAndSubmitErrors.Error(FText::FromString(Errors[ErrorIdx]))
428   Вызывает BuildAndSubmitErrors.Open()
431 Возвращает FReply::Handled()
```

<a id="sym-1053413"></a>

## SLevelEditorBuildAndSubmit::OnShowHideExtraPackagesSection

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.cpp, строка 434 · function

```
void SLevelEditorBuildAndSubmit::OnShowHideExtraPackagesSection(bool bIsExpanded)
```

AST · строки 434–442

```
436 Записывает в bIsExtraPackagesSectionExpanded значение bIsExpanded
438 Если (bIsExtraPackagesSectionExpanded)
440   Вызывает UpdatePackagesList()
```

<a id="sym-1053414"></a>

## SLevelEditorBuildAndSubmit::OnShowPackagesNotInSCBoxChanged

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.cpp, строка 444 · function

```
void SLevelEditorBuildAndSubmit::OnShowPackagesNotInSCBoxChanged(ECheckBoxState InNewState)
```

AST · строки 444–450

```
446 Если (bIsExtraPackagesSectionExpanded)
448   Вызывает UpdatePackagesList()
```

<a id="sym-1053415"></a>

## SLevelEditorBuildAndSubmit::SLATE_BEGIN_ARGS

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.h, строка 34 · function

```
SLevelEditorBuildAndSubmit::SLATE_BEGIN_ARGS(SLevelEditorBuildAndSubmit)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1053416"></a>

## SLevelEditorBuildAndSubmit::~SLevelEditorBuildAndSubmit

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.h, строка 37 · prototype

```
SLATE_END_ARGS () SLevelEditorBuildAndSubmit::~SLevelEditorBuildAndSubmit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1053417"></a>

## SLevelEditorBuildAndSubmit::Construct

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.h, строка 42 · prototype

```
void SLevelEditorBuildAndSubmit::Construct(const FArguments & InArgs,const TSharedRef<class ILevelEditor> & OwningLevelEditor)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053406)

Комментарий исходника

```
Construct a SLevelEditorBuildAndSubmit widget based on initial parameters.
```

<a id="sym-1053418"></a>

## SLevelEditorBuildAndSubmit::SetDockableTab

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.h, строка 49 · function

```
void SLevelEditorBuildAndSubmit::SetDockableTab(TSharedRef<SDockTab> InParentDockTab)
```

Выполняет присваивание ParentDockTab из InParentDockTab. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в ParentDockTab значение InParentDockTab
```

<a id="sym-1053419"></a>

## SLevelEditorBuildAndSubmit::OnEditorPackageModified

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.h, строка 51 · prototype

```
void SLevelEditorBuildAndSubmit::OnEditorPackageModified(class UPackage * Package)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053407)

<a id="sym-1053420"></a>

## SLevelEditorBuildAndSubmit::OnSourceControlStateChanged

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.h, строка 55 · prototype

```
void SLevelEditorBuildAndSubmit::OnSourceControlStateChanged()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053408)

Комментарий исходника

```
Called by the package file cache callback to inform this widget of source control state changes
```

<a id="sym-1053421"></a>

## SLevelEditorBuildAndSubmit::OnGenerateWidgetForPackagesList

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.h, строка 58 · prototype

```
TSharedRef<ITableRow> SLevelEditorBuildAndSubmit::OnGenerateWidgetForPackagesList(TSharedPtr<FPackageItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053409)

Комментарий исходника

```
Called by the OnGenerateRow event of the additional package list - creates the widget representing each package in the list
```

<a id="sym-1053422"></a>

## SLevelEditorBuildAndSubmit::UpdatePackagesList

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.h, строка 61 · prototype

```
void SLevelEditorBuildAndSubmit::UpdatePackagesList()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053410)

Комментарий исходника

```
Called from various places internally, to rebuild the additional package list contents based on the states in the global package file cache
```

<a id="sym-1053423"></a>

## SLevelEditorBuildAndSubmit::OnBuildAndCloseClicked

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.h, строка 64 · prototype

```
FReply SLevelEditorBuildAndSubmit::OnBuildAndCloseClicked()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053411)

Комментарий исходника

```
Called when the Build and Clsoe button is clicked. Runs the automated build and submit process based in the options set in the widget THEN closes the widget's tab/window
```

<a id="sym-1053424"></a>

## SLevelEditorBuildAndSubmit::OnBuildClicked

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.h, строка 67 · prototype

```
FReply SLevelEditorBuildAndSubmit::OnBuildClicked()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053412)

Комментарий исходника

```
Called when the Build button is clicked. Runs the automated build and submit process based in the options set in the widget.
```

<a id="sym-1053425"></a>

## SLevelEditorBuildAndSubmit::OnShowHideExtraPackagesSection

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.h, строка 74 · prototype

```
void SLevelEditorBuildAndSubmit::OnShowHideExtraPackagesSection(bool bIsExpanded)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053413)

Комментарий исходника

```
Called when the additional package list is shown/hidden by the user clicking the expander arrow around the list

@param bIsExpanded	The expansion state of the package list area (true => visible)
```

<a id="sym-1053426"></a>

## SLevelEditorBuildAndSubmit::OnShowPackagesNotInSCBoxChanged

Source/Editor/LevelEditor/Private/SLevelEditorBuildAndSubmit.h, строка 82 · prototype

```
void SLevelEditorBuildAndSubmit::OnShowPackagesNotInSCBoxChanged(ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053414)

Комментарий исходника

```
Called when the check box to show/hide packages not in source control is clicked.
Changes the packages shown in the additional package list.

@param InNewState	The state of the check box
```

<a id="sym-1053427"></a>

## ULevelEditorUISubsystem::Initialize

Source/Editor/LevelEditor/Private/SLevelEditorToolBox.cpp, строка 33 · function

```
void ULevelEditorUISubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 33–37

```
35 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
36 Вызывает LevelEditorModule.OnRegisterLayoutExtensions().AddUObject(this, &ULevelEditorUISubsystem::RegisterLayoutExtensions)
```

<a id="sym-1053428"></a>

## ULevelEditorUISubsystem::Deinitialize

Source/Editor/LevelEditor/Private/SLevelEditorToolBox.cpp, строка 39 · function

```
void ULevelEditorUISubsystem::Deinitialize()
```

AST · строки 39–43

```
41 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
42 Вызывает LevelEditorModule.OnRegisterLayoutExtensions().RemoveAll(this)
```

<a id="sym-1053429"></a>

## ULevelEditorUISubsystem::RegisterLayoutExtensions

Source/Editor/LevelEditor/Private/SLevelEditorToolBox.cpp, строка 45 · function

```
void ULevelEditorUISubsystem::RegisterLayoutExtensions(FLayoutExtender & Extender)
```

AST · строки 45–52

```
47 Вызывает Extender.ExtendLayout(LevelEditorTabIds::PlacementBrowser, ELayoutExtensionPosition::Before, FTabManager::FTab(UAssetEditorUISubsystem::TopLeftTabID, ETabState::ClosedTab))
48 Вызывает Extender.ExtendStack("BottomLeftPanel", ELayoutExtensionPosition::Before, FTabManager::FTab(UAssetEditorUISubsystem::BottomLeftTabID, ETabState::ClosedTab))
49 Вызывает Extender.ExtendStack("VerticalToolbar", ELayoutExtensionPosition::Before, FTabManager::FTab(UAssetEditorUISubsystem::VerticalToolbarID, ETabState::ClosedTab))
50 Вызывает Extender.ExtendLayout(LevelEditorTabIds::LevelEditorSceneOutliner, ELayoutExtensionPosition::Before, FTabManager::FTab(UAssetEditorUISubsystem::TopRightTabID, ETabState::ClosedTab))
51 Вызывает Extender.ExtendLayout(LevelEditorTabIds::LevelEditorSelectionDetails, ELayoutExtensionPosition::Before, FTabManager::FTab(UAssetEditorUISubsystem::BottomRightTabID, ETabState::ClosedTab))
```

<a id="sym-1053430"></a>

## FLevelEditorModeUILayer::FLevelEditorModeUILayer

Source/Editor/LevelEditor/Private/SLevelEditorToolBox.cpp, строка 55 · function

```
FLevelEditorModeUILayer::FLevelEditorModeUILayer(const IToolkitHost * InToolkitHost)
```

AST · строки 55–59

```
56 Инициализирует — : FAssetEditorModeUILayer(InToolkitHost)
57 Пустое тело функции.
```

<a id="sym-1053431"></a>

## FLevelEditorModeUILayer::OnToolkitHostingStarted

Source/Editor/LevelEditor/Private/SLevelEditorToolBox.cpp, строка 61 · function

```
void FLevelEditorModeUILayer::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 61–80

```
63 Если (!Toolkit->IsAssetEditor())
65   Вызывает FAssetEditorModeUILayer::OnToolkitHostingStarted(Toolkit)
66   Записывает в HostedToolkit значение Toolkit
67   Вызывает Toolkit->SetModeUILayer(SharedThis(this))
68   Вызывает Toolkit->RegisterTabSpawners(ToolkitHost->GetTabManager().ToSharedRef())
69   Вызывает RegisterModeTabSpawners()
70   Вызывает OnToolkitHostReadyForUI.ExecuteIfBound()
73   Объявляет — FToolMenuOwnerScoped Owner(Toolkit->GetToolkitFName());
75   Объявляет — UToolMenu* SecondaryModeToolbar = UToolMenus::Get()->ExtendMenu(GetSecondaryModeToolbarName());
77   Вызывает OnRegisterSecondaryModeToolbarExtension.ExecuteIfBound(SecondaryModeToolbar)
```

<a id="sym-1053432"></a>

## FLevelEditorModeUILayer::OnToolkitHostingFinished

Source/Editor/LevelEditor/Private/SLevelEditorToolBox.cpp, строка 82 · function

```
void FLevelEditorModeUILayer::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 82–90

```
84 Если (HostedToolkit.IsValid() && HostedToolkit.Pin() == Toolkit)
86   Вызывает FAssetEditorModeUILayer::OnToolkitHostingFinished(Toolkit)
88   Вызывает UToolMenus::Get()->UnregisterOwnerByName(Toolkit->GetToolkitFName())
```

<a id="sym-1053433"></a>

## FLevelEditorModeUILayer::GetModeMenuCategory

Source/Editor/LevelEditor/Private/SLevelEditorToolBox.cpp, строка 99 · function

```
TSharedPtr<FWorkspaceItem> FLevelEditorModeUILayer::GetModeMenuCategory() const
```

AST · строки 99–103

```
101 Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
102 Возвращает MenuStructure.GetLevelEditorModesCategory()
```

<a id="sym-1053434"></a>

## ULevelEditorUISubsystem::Initialize

Source/Editor/LevelEditor/Private/SLevelEditorToolBox.h, строка 32 · prototype

```
void ULevelEditorUISubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053427)

<a id="sym-1053435"></a>

## ULevelEditorUISubsystem::Deinitialize

Source/Editor/LevelEditor/Private/SLevelEditorToolBox.h, строка 33 · prototype

```
void ULevelEditorUISubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053428)

<a id="sym-1053436"></a>

## ULevelEditorUISubsystem::RegisterLayoutExtensions

Source/Editor/LevelEditor/Private/SLevelEditorToolBox.h, строка 34 · prototype

```
void ULevelEditorUISubsystem::RegisterLayoutExtensions(FLayoutExtender & Extender)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053429)

<a id="sym-1053437"></a>

## FLevelEditorModeUILayer::FLevelEditorModeUILayer

Source/Editor/LevelEditor/Private/SLevelEditorToolBox.h, строка 41 · prototype

```
FLevelEditorModeUILayer::FLevelEditorModeUILayer(const IToolkitHost * InToolkitHost)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053430)

<a id="sym-1053438"></a>

## FLevelEditorModeUILayer::FLevelEditorModeUILayer

Source/Editor/LevelEditor/Private/SLevelEditorToolBox.h, строка 42 · function

```
FLevelEditorModeUILayer::FLevelEditorModeUILayer()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1053439"></a>

## FLevelEditorModeUILayer::OnToolkitHostingStarted

Source/Editor/LevelEditor/Private/SLevelEditorToolBox.h, строка 43 · prototype

```
void FLevelEditorModeUILayer::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053431)

<a id="sym-1053440"></a>

## FLevelEditorModeUILayer::OnToolkitHostingFinished

Source/Editor/LevelEditor/Private/SLevelEditorToolBox.h, строка 44 · prototype

```
void FLevelEditorModeUILayer::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053432)

<a id="sym-1053441"></a>

## FLevelEditorModeUILayer::GetModeMenuCategory

Source/Editor/LevelEditor/Private/SLevelEditorToolBox.h, строка 46 · prototype

```
TSharedPtr<FWorkspaceItem> FLevelEditorModeUILayer::GetModeMenuCategory() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053433)

<a id="sym-1053442"></a>

## UE::SLevelViewport::Internal::SaveViewportInfo

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 136 · function

```
bool UE::SLevelViewport::Internal::SaveViewportInfo(UWorld * World,FLevelEditorViewportClient * LevelEditorViewportClient,ULevelEditorViewportSettings * LevelEditorViewportSettings)
```

AST · строки 136–154

```
138 Если (!World || !LevelEditorViewportClient || !LevelEditorViewportSettings)
140   Возвращает false
144 Записывает в World->EditorViews[LevelEditorViewportClient->ViewportType] значение FLevelViewportInfo( LevelEditorViewportClient->GetViewLocation(), LevelEditorViewportClient->GetViewRotation(), LevelEditorViewportClient->GetOrthoZoom())
150 Записывает в LevelEditorViewportSettings->EditorViews.FindOrAdd(World).LevelViewportsInfo значение World->EditorViews
151 Вызывает LevelEditorViewportSettings->SaveConfig()
153 Возвращает true
```

<a id="sym-1053443"></a>

## UE::SLevelViewport::Internal::LoadViewportInfo

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 156 · function

```
bool UE::SLevelViewport::Internal::LoadViewportInfo(UWorld * World,FLevelEditorViewportClient * LevelEditorViewportClient,ULevelEditorViewportSettings * LevelEditorViewportSettings)
```

AST · строки 156–195

```
158 Если (!World || !LevelEditorViewportClient || !LevelEditorViewportSettings)
160   Возвращает false
163 Если (FLevelEditorViewporEditorViews* PerUserEditorViews = LevelEditorViewportSettings->EditorViews.Find(World))
165   Записывает в World->EditorViews значение PerUserEditorViews->LevelViewportsInfo
168 Вызывает LevelEditorViewportClient->ResetCamera()
170 Объявляет — bool bInitializedOrthoViewport = false;
171 Цикл — for (int32 ViewportType = 0; ViewportType < LVT_MAX; ViewportType++)
173   Объявляет — float& CamOrthoZoom = World->EditorViews[ViewportType].CamOrthoZoom;
174   Если (CamOrthoZoom < MIN_ORTHOZOOM || CamOrthoZoom > MAX_ORTHOZOOM)
176     Записывает в CamOrthoZoom значение DEFAULT_ORTHOZOOM
179   Если (ViewportType == LVT_Perspective || !bInitializedOrthoViewport)
181     Вызывает LevelEditorViewportClient->SetInitialViewTransform( static_cast<ELevelViewportType>(ViewportType), World->EditorViews[ViewportType].CamPosition, World->EditorViews[ViewportType].CamRotation, World->EditorViews[ViewportType].CamOrthoZoom)
187     Если (ViewportType != LVT_Perspective)
189       Записывает в bInitializedOrthoViewport значение true
194 Возвращает true
```

<a id="sym-1053444"></a>

## UE::SLevelViewport::Internal::SelectActor

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 198 · function

```
void UE::SLevelViewport::Internal::SelectActor(AActor * InActor)
```

AST · строки 198–212

```
200 Вызывает check(InActor)
202 Объявляет — const FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(LevelEditorName);
203 Объявляет — FEditorModeTools& EditorModeManager = LevelEditorModule.GetFirstLevelEditor()->GetEditorModeManager();
206 Вызывает EditorModeManager.SelectNone()
207 Вызывает EditorModeManager.GetSelectedActors()->DeselectAll()
208 Вызывает EditorModeManager.GetSelectedObjects()->DeselectAll()
209 Вызывает EditorModeManager.GetSelectedActors()->Select(InActor, true)
211 Вызывает EditorModeManager.ActorSelectionChangeNotify()
```

<a id="sym-1053445"></a>

## FLevelViewportDropContextMenuImpl::FillDropAddReplaceActorMenu

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 224 · prototype

```
void FLevelViewportDropContextMenuImpl::FillDropAddReplaceActorMenu(bool bReplace,class FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053483)

Комментарий исходника

```
Fills in menu options for the actor add/replacement submenu

@param bReplace		true if we want to add a replace menu instead of add
@param MenuBuilder	The menu to add items to
```

<a id="sym-1053446"></a>

## SLevelViewport::SLevelViewport

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 228 · function

```
SLevelViewport::SLevelViewport()
```

AST · строки 228–236

```
229 Инициализирует — : HighResScreenshotDialog( nullptr ) , ViewTransitionType( EViewTransition::None ) , bViewTransitionAnimPending( false ) , bPIEHasFocus(false) , bPIEContainsFocus(false) , UserAllowThrottlingValue(0)
235 Пустое тело функции.
```

<a id="sym-1053447"></a>

## SLevelViewport::~SLevelViewport

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 238 · function

```
SLevelViewport::~SLevelViewport()
```

AST с фрагментами · строки 238–272

```
241 Перебор — for (FViewportActorPreview& ActorPreview : ActorPreviews)
243   Записывает в ActorPreview.bIsPinned значение false
245 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bPreviewInDesktopViewport = !IVREditorModule::Get().IsVREditorModeActive();
247 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS PreviewActors( TArray< AActor* >(), bPreviewInDesktopViewport);
250 Вызывает FLevelViewportCommands::NewStatCommandDelegate.RemoveAll(this)
252 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>( LevelEditorName );
253 Вызывает LevelEditor.OnRedrawLevelEditingViewports().RemoveAll( this )
254 Вызывает LevelEditor.OnActorSelectionChanged().RemoveAll( this )
255 Вызывает LevelEditor.OnElementSelectionChanged().RemoveAll( this )
256 Вызывает LevelEditor.OnMapChanged().RemoveAll( this )
258 Если (UObjectInitialized())
260   Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
261   Вызывает GEngine->OnEditorClose().RemoveAll( this )
263   Вызывает GetMutableDefault<ULevelEditorViewportSettings>()->OnSettingChanged().RemoveAll(this)
267 Если (HighResScreenshotDialog.IsValid())
269   Вызывает HighResScreenshotDialog.Pin()->RequestDestroyWindow()
270   Вызывает HighResScreenshotDialog.Reset()
```

<a id="sym-1053448"></a>

## SLevelViewport::HandleViewportSettingChanged

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 274 · function

```
void SLevelViewport::HandleViewportSettingChanged(FName PropertyName)
```

AST · строки 274–280

```
276 Если ( PropertyName == TEXT("bPreviewSelectedCameras") )
278   Вызывает OnPreviewSelectedCamerasChange()
```

<a id="sym-1053449"></a>

## SLevelViewport::IsVisible

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 282 · function

```
bool SLevelViewport::IsVisible() const
```

AST · строки 282–286

```
285 Возвращает IsInForegroundTab() && SEditorViewport::IsVisible()
```

<a id="sym-1053450"></a>

## SLevelViewport::IsInForegroundTab

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 288 · function

```
bool SLevelViewport::IsInForegroundTab() const
```

AST · строки 288–295

```
290 Если (ViewportWidget.IsValid() && ParentLayout.IsValid() && !ConfigKey.IsNone())
292   Возвращает ParentLayout.Pin()->IsLevelViewportVisible(ConfigKey)
294 Возвращает false
```

<a id="sym-1053451"></a>

## SLevelViewport::Construct

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 297 · function

```
void SLevelViewport::Construct(const FArguments & InArgs,const FAssetEditorViewportConstructionArgs & InConstructionArguments)
```

AST · строки 297–370

```
299 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SLevelViewport::Construct)
301 Вызывает GetMutableDefault<ULevelEditorViewportSettings>()->OnSettingChanged().AddRaw(this, &SLevelViewport::HandleViewportSettingChanged)
303 Записывает в ParentLayout значение StaticCastSharedPtr<FLevelViewportLayout>(InConstructionArguments.ParentLayout)
304 Записывает в ParentLevelEditor значение StaticCastSharedRef<SLevelEditor>( InArgs._ParentLevelEditor.Pin().ToSharedRef() )
305 Записывает в ConfigKey значение InConstructionArguments.ConfigKey
306 Записывает в LevelViewportClient значение InArgs._LevelEditorViewportClient
308 Записывает в DebuggingBorder значение FAppStyle::Get().GetBrush( "LevelViewport.DebugBorder" )
309 Записывает в BlackBackground значение FAppStyle::Get().GetBrush( "LevelViewport.BlackBackground" )
310 Записывает в StartingPlayInEditorBorder значение FAppStyle::Get().GetBrush( "LevelViewport.StartingPlayInEditorBorder" )
311 Записывает в StartingSimulateBorder значение FAppStyle::Get().GetBrush( "LevelViewport.StartingSimulateBorder" )
312 Записывает в ReturningToEditorBorder значение FAppStyle::Get().GetBrush( "LevelViewport.ReturningToEditorBorder" )
313 Записывает в NonMaximizedBorder значение FAppStyle::Get().GetBrush("LevelViewport.NonMaximizedBorder")
316 Объявляет — FLevelEditorViewportInstanceSettings ViewportInstanceSettings;
317 Записывает в ViewportInstanceSettings.ViewportType значение InConstructionArguments.ViewportType
318 Записывает в ViewportInstanceSettings.PerspViewModeIndex значение VMI_Lit
319 Записывает в ViewportInstanceSettings.OrthoViewModeIndex значение VMI_Unlit
320 Записывает в ViewportInstanceSettings.bIsRealtime значение InConstructionArguments.bRealtime
321 Вызывает ConstructLevelEditorViewportClient(ViewportInstanceSettings)
323 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments() .ViewportSize(MakeAttributeSP(this, &SLevelViewport::GetSViewportSize)) )
326 Объявляет — TSharedRef<SWidget> EditorViewportWidget = ChildSlot.GetChildAt(0);
327 Операция — ChildSlot [ SNew(SScaleBox) .Stretch(this, &SLevelViewport::OnGetScaleBoxStretch) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .StretchDirection(EStretchDirection::Both) [ EditorViewportWidget ] ]
339 Записывает в ActiveViewport значение SceneViewport
341 Вызывает ConstructViewportOverlayContent()
345 Вызывает OnMapChanged( GWorld, EMapChangeType::LoadMap )
350 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>( LevelEditorName );
351 Вызывает LevelEditor.OnRedrawLevelEditingViewports().AddRaw( this, &SLevelViewport::RedrawViewport )
354 Вызывает LevelEditor.OnActorSelectionChanged().AddRaw( this, &SLevelViewport::OnActorSelectionChanged )
357 Вызывает LevelEditor.OnElementSelectionChanged().AddRaw( this, &SLevelViewport::OnElementSelectionChanged )
360 Вызывает LevelEditor.OnMapChanged().AddRaw( this, &SLevelViewport::OnMapChanged )
362 Вызывает GEngine->OnLevelActorDeleted().AddRaw( this, &SLevelViewport::OnLevelActorsRemoved )
363 Вызывает GEngine->OnEditorClose().AddRaw( this, &SLevelViewport::OnEditorClose )
365 Вызывает FEditorDelegates::PostPIEStarted.AddSP(this, &SLevelViewport::TransitionToPIE)
366 Вызывает FEditorDelegates::PrePIEEnded.AddSP(this, &SLevelViewport::TransitionFromPIE)
368 Записывает в bIsInViewportMenuShowing значение false
369 Записывает в bIsInViewportMenuInitialized значение false
```

<a id="sym-1053452"></a>

## SLevelViewport::ConstructViewportOverlayContent

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 372 · function

```
void SLevelViewport::ConstructViewportOverlayContent()
```

AST · строки 372–542

```
374 Объявляет — int32 SlotIndex = 0;
377 Вызывает SAssignNew(EditorDebugCanvas, SDebugCanvas).SceneViewport(ActiveViewport.Get())
378 Операция — ViewportOverlay->AddSlot(SlotIndex++) [ EditorDebugCanvas.ToSharedRef() ]
386 Операция — ViewportOverlay->AddSlot(SlotIndex) .Padding(FMargin(0.f, 8.f, 10.f, 0.f)) .VAlign(VAlign_Top) .HAlign(HAlign_Right) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ActionableMessage.Border")) [ SAssignNew(ActionableMessageViewportWidget, SActionableMessageViewportWidget) .Visibility_Lambda( [this]() { if (GetToolBarVisibility() != EVisibility::Visible) { return EVisibility::Collapsed; } if (!IsActiveLevelViewport()) { return EVisibility::Collapsed; } return ActionableMessageViewportWidget->GetVisibility(); } ) ] ]
416 Операция — ViewportOverlay->AddSlot( SlotIndex ) .HAlign(HAlign_Right) .Padding(0.0f, 0.0f, 0.0f, 35.0f) [ SAssignNew( ActorPreviewHorizontalBox, SHorizontalBox ) ]
423 Объявляет — auto GetCombinedVisibility = [this]() { if (GetCurrentScreenPercentageVisibility() == EVisibility::Collapsed && GetCurrentShaderPlatformPreviewTextVisibility() == EVisibility::Collapsed && GetSelectedActorsCurrentLevelTextVisibility() == EVisibility::Collapsed && !IsActorEditorContextVisible()) { return EVisibility::Collapsed; } return EVisibility::Visible; };
436 Операция — ViewportOverlay->AddSlot( SlotIndex ) .VAlign( VAlign_Bottom ) .HAlign( HAlign_Right ) .Padding( 5.0f ) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("FloatingBorder")) [ SNew(SVerticalBox) .Visibility_Lambda(GetCombinedVisibility) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f, 1.0f, 2.0f, 1.0f) [ SNew(SHorizontalBox) .Visibility(this, &SLevelViewport::GetCurrentScreenPercentageVisibility) // Current screen percentage label + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 1.0f, 2.0f, 1.0f) [ SNew(STextBlock) .Text(LOCTEXT("ScreenPercentageLabel", "Screen Percentage")) .ShadowOffset(FVector2D(1, 1)) ] // Current screen percentage + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 1.0f, 2.0f, 1.0f) [ SNew(STextBlock) .Text(this, &SLevelViewport::GetCurrentScreenPercentageText) .ShadowOffset(FVector2D(1, 1)) ] ] // add feature level widget + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f, 1.0f, 2.0f, 1.0f) [ BuildShaderPlatformWidget() ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f, 1.0f, 2.0f, 1.0f) [ SNew(SVerticalBox) .Visibility(this, &SLevelViewport::GetSelectedActorsCurrentLevelTextVisibility) // Current level label + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f, 1.0f, 2.0f, 1.0f) [ SNew(STextBlock) .Text(this, &SLevelViewport::GetSelectedActorsCurrentLevelText, true) .ShadowOffset(FVector2D(1, 1)) ] // Current level + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 1.0f, 2.0f, 1.0f) [ SNew(STextBlock) .Text(this, &SLevelViewport::GetSelectedActorsCurrentLevelText, false) .ShadowOffset(FVector2D(1, 1)) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SActorEditorContext) .World(GetWorld()) .Visibility_Lambda([this]() { return IsActorEditorContextVisible() ? OnGetViewportContentVisibility() : EVisibility::Collapsed; }) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("FloatingBorder")) [ SAssignNew(WorldPartitionViewportWidget, SWorldPartitionViewportWidget) .Clickable(true) .Visibility_Lambda([this]() { return (!ActiveViewport.IsValid() || IsPlayInEditorViewportActive()) ? EVisibility::Collapsed : WorldPartitionViewportWidget->GetVisibility(GetWorld()); }) ] ] ]
535 Операция — ViewportOverlay->AddSlot(SlotIndex) .VAlign( VAlign_Fill ) .HAlign( HAlign_Fill ) .Padding( 0.f ) [ SAssignNew(CaptureRegionWidget, SCaptureRegionWidget) ]
```

<a id="sym-1053453"></a>

## SLevelViewport::ConstructViewportOverlayContent::__anon7d32f0cf0102

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 397 · function

```
SLevelViewport::ConstructViewportOverlayContent::__anon7d32f0cf0102()
```

Лямбда AST · строки 397–409

```
396 Захват лямбды — [this]
398 Если (GetToolBarVisibility() != EVisibility::Visible)
400   Возвращает EVisibility::Collapsed
403 Если (!IsActiveLevelViewport())
405   Возвращает EVisibility::Collapsed
408 Возвращает ActionableMessageViewportWidget->GetVisibility()
```

<a id="sym-1053454"></a>

## SLevelViewport::ConstructViewportOverlayContent::__anon7d32f0cf0202

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 424 · function

```
SLevelViewport::ConstructViewportOverlayContent::__anon7d32f0cf0202()
```

Лямбда AST · строки 424–434

```
423 Захват лямбды — [this]
425 Если (GetCurrentScreenPercentageVisibility() == EVisibility::Collapsed && GetCurrentShaderPlatformPreviewTextVisibility() == EVisibility::Collapsed && GetSelectedActorsCurrentLevelTextVisibility() == EVisibility::Collapsed && !IsActorEditorContextVisible())
430   Возвращает EVisibility::Collapsed
433 Возвращает EVisibility::Visible
```

<a id="sym-1053455"></a>

## SLevelViewport::ConstructViewportOverlayContent::__anon7d32f0cf0302

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 513 · function

```
SLevelViewport::ConstructViewportOverlayContent::__anon7d32f0cf0302()
```

Лямбда AST · строки 513–513

```
513 Захват лямбды — [this]
513 Возвращает IsActorEditorContextVisible() ? OnGetViewportContentVisibility() : EVisibility::Collapsed
```

<a id="sym-1053456"></a>

## SLevelViewport::ConstructViewportOverlayContent::__anon7d32f0cf0402

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 527 · function

```
SLevelViewport::ConstructViewportOverlayContent::__anon7d32f0cf0402()
```

Лямбда AST · строки 527–529

```
526 Захват лямбды — [this]
528 Возвращает (!ActiveViewport.IsValid() || IsPlayInEditorViewportActive()) ? EVisibility::Collapsed : WorldPartitionViewportWidget->GetVisibility(GetWorld())
```

<a id="sym-1053457"></a>

## SLevelViewport::IsActorEditorContextVisible

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 544 · function

```
bool SLevelViewport::IsActorEditorContextVisible() const
```

AST · строки 544–553

```
546 Возвращает GetDefault<ULevelEditorViewportSettings>()->bShowActorEditorContext && GetWorld() && GetWorld()->GetCurrentLevel() && (&GetLevelViewportClient() == GCurrentLevelEditingViewportClient) && ActiveViewport.IsValid() && (ActiveViewport->GetPlayInEditorIsSimulate() || (ActiveViewport->GetClient()->GetWorld() && !ActiveViewport->GetClient()->GetWorld()->IsGameWorld())) && SActorEditorContext::IsVisible(GetWorld())
```

<a id="sym-1053458"></a>

## SLevelViewport::ConstructLevelEditorViewportClient

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 555 · function

```
void SLevelViewport::ConstructLevelEditorViewportClient(FLevelEditorViewportInstanceSettings & ViewportInstanceSettings)
```

AST · строки 555–678

```
557 Если (!LevelViewportClient.IsValid())
559   Записывает в LevelViewportClient значение MakeShareable( new FLevelEditorViewportClient(SharedThis(this)) )
562 Объявляет — FEngineShowFlags EditorShowFlags(ESFIM_Editor);
563 Объявляет — FEngineShowFlags GameShowFlags(ESFIM_Game);
566 Если (!ConfigKey.IsNone())
568   Объявляет — FString ConfigKeyAsString = ConfigKey.ToString();
569   Объявляет — const FLevelEditorViewportInstanceSettings* const ViewportInstanceSettingsPtr = GetDefault<ULevelEditorViewportSettings>()->GetViewportInstanceSettings(ConfigKeyAsString);
570   Записывает в ViewportInstanceSettings значение (ViewportInstanceSettingsPtr) ? *ViewportInstanceSettingsPtr : LoadLegacyConfigFromIni(ConfigKeyAsString, ViewportInstanceSettings)
572   Если (!ViewportInstanceSettings.EditorShowFlagsString.IsEmpty())
574     Вызывает EditorShowFlags.SetFromString(*ViewportInstanceSettings.EditorShowFlagsString)
577   Если (!ViewportInstanceSettings.GameShowFlagsString.IsEmpty())
579     Вызывает GameShowFlags.SetFromString(*ViewportInstanceSettings.GameShowFlagsString)
582   Если (!GetBufferVisualizationData().GetMaterial(ViewportInstanceSettings.BufferVisualizationMode))
584     Записывает в ViewportInstanceSettings.BufferVisualizationMode значение NAME_None
589 Если (ViewportInstanceSettings.ViewportType == LVT_Perspective)
591   Вызывает ApplyViewMode(ViewportInstanceSettings.PerspViewModeIndex, true, EditorShowFlags)
592   Вызывает ApplyViewMode(ViewportInstanceSettings.PerspViewModeIndex, true, GameShowFlags)
594 Иначе
596   Вызывает ApplyViewMode(ViewportInstanceSettings.OrthoViewModeIndex, false, EditorShowFlags)
597   Вызывает ApplyViewMode(ViewportInstanceSettings.OrthoViewModeIndex, false, GameShowFlags)
601 Если (ViewportInstanceSettings.ViewportType != LVT_Perspective)
603   Записывает в EditorShowFlags.MotionBlur значение 0
604   Записывает в EditorShowFlags.Fog значение 0
605   Вызывает EditorShowFlags.SetDepthOfField(false)
606   Записывает в GameShowFlags.MotionBlur значение 0
607   Записывает в GameShowFlags.Fog значение 0
608   Вызывает GameShowFlags.SetDepthOfField(false)
611 Вызывает EditorShowFlags.SetSnap(1)
612 Вызывает GameShowFlags.SetSnap(1)
615 Записывает в LevelViewportClient->ParentLevelEditor значение ParentLevelEditor.Pin()
616 Записывает в LevelViewportClient->ViewportType значение ViewportInstanceSettings.ViewportType
617 Записывает в LevelViewportClient->bSetListenerPosition значение false
618 Записывает в LevelViewportClient->EngineShowFlags значение EditorShowFlags
619 Записывает в LevelViewportClient->LastEngineShowFlags значение GameShowFlags
620 Записывает в LevelViewportClient->CurrentBufferVisualizationMode значение ViewportInstanceSettings.BufferVisualizationMode
621 Записывает в LevelViewportClient->CurrentNaniteVisualizationMode значение ViewportInstanceSettings.NaniteVisualizationMode
622 Записывает в LevelViewportClient->CurrentLumenVisualizationMode значение ViewportInstanceSettings.LumenVisualizationMode
623 Записывает в LevelViewportClient->CurrentMegaLightsVisualizationMode значение ViewportInstanceSettings.MegaLightsVisualizationMode
624 Записывает в LevelViewportClient->CurrentSubstrateVisualizationMode значение ViewportInstanceSettings.SubstrateVisualizationMode
625 Записывает в LevelViewportClient->CurrentGroomVisualizationMode значение ViewportInstanceSettings.GroomVisualizationMode
626 Записывает в LevelViewportClient->CurrentVirtualShadowMapVisualizationMode значение ViewportInstanceSettings.VirtualShadowMapVisualizationMode
627 Записывает в LevelViewportClient->CurrentVirtualTextureVisualizationMode значение ViewportInstanceSettings.VirtualTextureVisualizationMode
628 Записывает в LevelViewportClient->CurrentRayTracingDebugVisualizationMode значение ViewportInstanceSettings.RayTracingDebugVisualizationMode
629 Записывает в LevelViewportClient->CurrentGPUSkinCacheVisualizationMode значение ViewportInstanceSettings.GPUSkinCacheVisualizationMode
630 Записывает в LevelViewportClient->ChannelMaskParams.ColorChannelMask значение (EColorChannelMask)ViewportInstanceSettings.ColorChannelMask
631 Записывает в LevelViewportClient->ChannelMaskParams.bInvertAlphaChannelMask значение ViewportInstanceSettings.bInvertAlphaChannelMask
632 Записывает в LevelViewportClient->ChannelMaskParams.bDrawAlphaBlendedCheckerboard значение ViewportInstanceSettings.bDrawAlphaBlendedCheckerboard
633 Записывает в LevelViewportClient->ExposureSettings значение ViewportInstanceSettings.ExposureSettings
634 Если (ViewportInstanceSettings.ViewportType == LVT_Perspective)
636   Вызывает LevelViewportClient->SetViewLocation( EditorViewportDefs::DefaultPerspectiveViewLocation )
637   Вызывает LevelViewportClient->SetViewRotation( EditorViewportDefs::DefaultPerspectiveViewRotation )
639 Вызывает LevelViewportClient->SetAllowCinematicControl(ViewportInstanceSettings.bAllowCinematicControl)
640 Вызывает LevelViewportClient->SetRealtime(ViewportInstanceSettings.bIsRealtime)
641 Вызывает LevelViewportClient->SetShowStats(ViewportInstanceSettings.bShowOnScreenStats)
642 Если (ViewportInstanceSettings.bShowFPS_DEPRECATED)
644   Записывает в GetMutableDefault<ULevelEditorViewportSettings>()->bSaveEngineStats значение true
645   Вызывает ViewportInstanceSettings.EnabledStats.AddUnique(TEXT("FPS"))
647 Если (GetDefault<ULevelEditorViewportSettings>()->bSaveEngineStats)
649   Вызывает GEngine->SetEngineStats(GetWorld(), LevelViewportClient.Get(), ViewportInstanceSettings.EnabledStats, true)
651 Вызывает LevelViewportClient->VisibilityDelegate.BindSP( this, &SLevelViewport::IsVisible )
652 Вызывает LevelViewportClient->ImmersiveDelegate.BindSP( this, &SLevelViewport::IsImmersive )
653 Записывает в LevelViewportClient->bDrawBaseInfo значение true
654 Записывает в LevelViewportClient->bDrawVertices значение true
655 Записывает в LevelViewportClient->ViewFOV значение LevelViewportClient->FOVAngle = ViewportInstanceSettings.FOVAngle
656 Вызывает LevelViewportClient->OverrideFarClipPlane( ViewportInstanceSettings.FarViewPlane )
659 Вызывает LevelViewportClient->EngineShowFlags.SetSelectionOutline(GetDefault<ULevelEditorViewportSettings>()->bUseSelectionOutline)
662 Вызывает LevelViewportClient->EngineShowFlags.SetCompositeEditorPrimitives(true)
664 Вызывает LevelViewportClient->SetViewModes(ViewportInstanceSettings.PerspViewModeIndex, ViewportInstanceSettings.OrthoViewModeIndex )
666 Вызывает LevelViewportClient->InitializeViewportInteraction()
668 Записывает в bShowEditorToolbar значение ViewportInstanceSettings.bShowFullToolbar
670 Если (FPlatformMisc::IsRemoteSession())
673   Объявляет — UEditorPerformanceSettings* PerformanceSettings = GetMutableDefault< UEditorPerformanceSettings>();
674   Вызывает PerformanceSettings->OnSettingChanged().AddSP(this, &SLevelViewport::OnPerformanceSettingsChanged)
675   Объявляет — FPropertyChangedEvent DummyEvent(nullptr);
676   Вызывает OnPerformanceSettingsChanged(PerformanceSettings, DummyEvent)
```

<a id="sym-1053459"></a>

## SLevelViewport::OnPerformanceSettingsChanged

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 681 · function

```
void SLevelViewport::OnPerformanceSettingsChanged(UObject * Obj,FPropertyChangedEvent & ChangeEvent)
```

AST · строки 681–702

```
683 Если (FPlatformMisc::IsRemoteSession())
685   Объявляет — const FText RDPRealtimeOverrideName = LOCTEXT("RealtimeOverrideMessage_RDP", "Remote Desktop");
686   Объявляет — UEditorPerformanceSettings* PerformanceSettings = GetMutableDefault< UEditorPerformanceSettings>();
688   Если (Obj == PerformanceSettings && ensure(LevelViewportClient))
691     Если (PerformanceSettings->bDisableRealtimeViewportsInRemoteSessions && !LevelViewportClient->HasRealtimeOverride(RDPRealtimeOverrideName))
693       Объявляет — bool bShouldBeRealtime = false;
694       Вызывает LevelViewportClient->AddRealtimeOverride(bShouldBeRealtime, RDPRealtimeOverrideName)
696     Иначе
696       Если (!PerformanceSettings->bDisableRealtimeViewportsInRemoteSessions && LevelViewportClient->HasRealtimeOverride(RDPRealtimeOverrideName))
698         Вызывает LevelViewportClient->RemoveRealtimeOverride(RDPRealtimeOverrideName, false)
```

<a id="sym-1053460"></a>

## SLevelViewport::OnToggleEditorShortcutsInPIE

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 704 · function

```
void SLevelViewport::OnToggleEditorShortcutsInPIE()
```

AST · строки 704–708

```
706 Объявляет — ULevelEditorPlaySettings* const PlaySettings = GetMutableDefault<ULevelEditorPlaySettings>();
707 Записывает в PlaySettings->EnableEditorShortcutsInPIE значение !PlaySettings->EnableEditorShortcutsInPIE
```

<a id="sym-1053461"></a>

## SLevelViewport::IsEditorShortcutsEnabledInPIE

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 710 · function

```
bool SLevelViewport::IsEditorShortcutsEnabledInPIE()
```

AST · строки 710–713

```
712 Возвращает GetDefault<ULevelEditorPlaySettings>()->EnableEditorShortcutsInPIE
```

<a id="sym-1053462"></a>

## SLevelViewport::GetGameSceneViewport

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 715 · function

```
FSceneViewport * SLevelViewport::GetGameSceneViewport() const
```

Возвращает результат ActiveViewport.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 715–718

```
717 Возвращает ActiveViewport.Get()
```

<a id="sym-1053463"></a>

## SLevelViewport::ToggleViewportToolbarVisibility

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 720 · function

```
void SLevelViewport::ToggleViewportToolbarVisibility()
```

AST · строки 720–741

```
722 Если (IsPlayInEditorViewportActive())
724   Если (IsImmersive())
726     Записывает в bShowImmersivePIEToolbar значение !bShowImmersivePIEToolbar
728   Иначе
730     Записывает в bShowPIEToolbar значение !bShowPIEToolbar
731     Если (!bShowPIEToolbar)
733       Записывает в bShowImmersivePIEToolbar значение false
737 Иначе
739   Записывает в bShowEditorToolbar значение !bShowEditorToolbar
```

<a id="sym-1053464"></a>

## SLevelViewport::IsViewportToolbarVisible

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 743 · function

```
bool SLevelViewport::IsViewportToolbarVisible() const
```

AST · строки 743–750

```
745 Если (IsPlayInEditorViewportActive())
747   Возвращает IsImmersive() ? bShowImmersivePIEToolbar : bShowPIEToolbar
749 Возвращает bShowEditorToolbar
```

<a id="sym-1053465"></a>

## SLevelViewport::TransitionToPIE

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 752 · function

```
void SLevelViewport::TransitionToPIE(bool bIsSimulating)
```

AST · строки 752–761

```
754 Перебор — for (FViewportActorPreview& ActorPreview : ActorPreviews)
756   Если (ActorPreview.LevelViewportClient.IsValid() && !ActorPreview.LevelViewportClient->IsSimulateInEditorViewport())
758     Вызывает ActorPreview.LevelViewportClient->SetIsSimulateInEditorViewport(true)
```

<a id="sym-1053466"></a>

## SLevelViewport::TransitionFromPIE

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 763 · function

```
void SLevelViewport::TransitionFromPIE(bool bIsSimulating)
```

AST · строки 763–772

```
765 Перебор — for (FViewportActorPreview& ActorPreview : ActorPreviews)
767   Если (ActorPreview.LevelViewportClient.IsValid() && ActorPreview.LevelViewportClient->IsSimulateInEditorViewport())
769     Вызывает ActorPreview.LevelViewportClient->SetIsSimulateInEditorViewport(false)
```

<a id="sym-1053467"></a>

## SLevelViewport::OnGetScaleBoxStretch

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 774 · function

```
EStretch::Type SLevelViewport::OnGetScaleBoxStretch() const
```

AST · строки 774–782

```
776 Объявляет — FSceneViewport* GameSceneViewport = GetGameSceneViewport();
777 Если (GameSceneViewport && GameSceneViewport->HasFixedSize())
779   Возвращает EStretch::ScaleToFit
781 Возвращает EStretch::Fill
```

<a id="sym-1053468"></a>

## SLevelViewport::GetSViewportSize

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 784 · function

```
FVector2D SLevelViewport::GetSViewportSize() const
```

AST · строки 784–793

```
786 Объявляет — FSceneViewport* GameSceneViewport = GetGameSceneViewport();
787 Если (GameSceneViewport && GameSceneViewport->HasFixedSize())
789   Возвращает GameSceneViewport->GetSize()
792 Возвращает SViewport::FArguments::GetDefaultViewportSize()
```

<a id="sym-1053469"></a>

## SLevelViewport::OnKeyDown

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 795 · function

```
FReply SLevelViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 795–846

```
798 Объявляет — FReply Reply = FReply::Unhandled();
800 Объявляет — bool bEnableEditorShortcuts = true;
801 Если (ULevelEditorPlaySettings* const PlaySettings = GetMutableDefault<ULevelEditorPlaySettings>())
803   Записывает в bEnableEditorShortcuts значение PlaySettings->EnableEditorShortcutsInPIE
806 Если ( HasPlayInEditorViewport() || LevelViewportClient->IsSimulateInEditorViewport() )
809   Объявляет — bool bHandled = FPlayWorldCommands::GlobalPlayWorldActions->ProcessCommandBindings( InKeyEvent );
811   Если (bEnableEditorShortcuts && HasPlayInEditorViewport())
813     Записывает в bHandled значение bHandled || PIECommands->ProcessCommandBindings(InKeyEvent)
817   Записывает в Reply значение FReply::Handled()
820 Если ( !IsPlayInEditorViewportActive() )
822   Записывает в Reply значение SEditorViewport::OnKeyDown(MyGeometry,InKeyEvent)
825   Если (!Reply.IsEventHandled() && InViewportMenu.IsValid())
827     Записывает в Reply значение InViewportMenu->GetGeneratedToolbarMenu()->OnKeyDown(MyGeometry, InKeyEvent)
835   Если ( this->IsImmersive() && !Reply.IsEventHandled() )
837     Объявляет — TSharedPtr<ILevelEditor> ParentLevelEditorSharedPtr = ParentLevelEditor.Pin();
838     Если ( ParentLevelEditorSharedPtr.IsValid() )
840       Записывает в Reply значение ParentLevelEditorSharedPtr->OnKeyDownInViewport( MyGeometry, InKeyEvent )
845 Возвращает Reply
```

<a id="sym-1053470"></a>

## SLevelViewport::OnDragEnter

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 848 · function

```
void SLevelViewport::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 848–883

```
853 Объявляет — static bool bDragEnterReentranceGuard = false;
854 Если ( !bDragEnterReentranceGuard )
856   Записывает в bDragEnterReentranceGuard значение true
859   Объявляет — ULevel* CurrentLevel = (GetWorld()) ? GetWorld()->GetCurrentLevel() : nullptr;
861   Если ( CurrentLevel && !FLevelUtils::IsLevelLocked(CurrentLevel) )
863     Если ( HandleDragObjects(MyGeometry, DragDropEvent) )
867       Если (TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation())
872         Вызывает Operation->SetDecoratorVisibility(false)
873         Если ( !HandlePlaceDraggedObjects(MyGeometry, DragDropEvent, /*bCreateDropPreview=*/true) )
875           Вызывает Operation->SetDecoratorVisibility(true)
881   Записывает в bDragEnterReentranceGuard значение false
```

<a id="sym-1053471"></a>

## SLevelViewport::OnDragLeave

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 885 · function

```
void SLevelViewport::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 885–903

```
887 Если ( LevelViewportClient->HasDropPreviewActors() )
889   Вызывает LevelViewportClient->DestroyDropPreviewElements()
892 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
893 Если (Operation.IsValid())
895   Вызывает Operation->SetDecoratorVisibility(true)
897   Если (Operation->IsOfType<FDecoratedDragDropOp>())
899     Объявляет — TSharedPtr<FDecoratedDragDropOp> DragDropOp = StaticCastSharedPtr<FDecoratedDragDropOp>(Operation);
900     Вызывает DragDropOp->ResetToDefaultToolTip()
```

<a id="sym-1053472"></a>

## SLevelViewport::HandleDragObjects

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 905 · function

```
bool SLevelViewport::HandleDragObjects(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 905–1019

```
907 Объявляет — bool bValidDrag = false;
908 Объявляет — TArray<FAssetData> SelectedAssetDatas;
910 Объявляет — TSharedPtr< FDragDropOperation > Operation = DragDropEvent.GetOperation();
911 Если (!Operation.IsValid())
913   Возвращает false
916 Если (Operation->IsOfType<FClassDragDropOp>())
918   Объявляет — auto ClassOperation = StaticCastSharedPtr<FClassDragDropOp>( Operation );
920   Записывает в bValidDrag значение true
922   Цикл — for (int32 DroppedAssetIdx = 0; DroppedAssetIdx < ClassOperation->ClassesToDrop.Num(); ++DroppedAssetIdx)
924     Операция — new(SelectedAssetDatas)FAssetData(ClassOperation->ClassesToDrop[DroppedAssetIdx].Get())
927 Иначе
927   Если (Operation->IsOfType<FExportTextDragDropOp>())
929     Записывает в bValidDrag значение true
931   Иначе
931     Если (Operation->IsOfType<FBrushBuilderDragDropOp>())
933       Записывает в bValidDrag значение true
935       Объявляет — auto BrushOperation = StaticCastSharedPtr<FBrushBuilderDragDropOp>( Operation );
937       Операция — new(SelectedAssetDatas) FAssetData(BrushOperation->GetBrushBuilder().Get())
939     Иначе
939       Если (Operation->IsOfType<FInViewportUIDragOperation>())
941         Записывает в bValidDrag значение true
943       Иначе
943         Если (Operation->IsOfType<FExternalDragOperation>() && StaticCastSharedPtr<FExternalDragOperation>(Operation)->HasText())
945           Записывает в bValidDrag значение true
947         Иначе
949           Вызывает GetAssetsFromDrag(DragDropEvent, SelectedAssetDatas)
951           Если ( SelectedAssetDatas.Num() > 0 )
953             Записывает в bValidDrag значение true
958 Если ( bValidDrag )
961   Объявляет — FIntPoint ViewportOrigin, ViewportSize;
962   Вызывает LevelViewportClient->GetViewportDimensions(ViewportOrigin, ViewportSize)
965   Объявляет — const FVector2D ToViewportPixelScale = UE::Slate::Viewport::GetViewportLocalToPixelScale(MyGeometry, ViewportSize);
966   Записывает в CachedOnDropLocalMousePos значение FVector2f(MyGeometry.AbsoluteToLocal( DragDropEvent.GetScreenSpacePosition() ) * ToViewportPixelScale).IntPoint()
967   Обновляет CachedOnDropLocalMousePos операцией -= с ViewportOrigin
971 Объявляет — bool bDroppedObjectsVisible = true;
972 Если (LevelViewportClient->UpdateDropPreviewActors(CachedOnDropLocalMousePos.X, CachedOnDropLocalMousePos.Y, DroppedObjects, bDroppedObjectsVisible))
975   Вызывает Operation->SetDecoratorVisibility(! bDroppedObjectsVisible)
978 Вызывает Operation->SetCursorOverride(TOptional<EMouseCursor::Type>())
980 Объявляет — FText HintText;
983 Цикл — for ( auto InfoIt = SelectedAssetDatas.CreateConstIterator(); InfoIt; ++InfoIt )
985   Объявляет — const FAssetData& AssetData = *InfoIt;
988   Если ( !AssetData.IsValid() )
990     Переходит к следующей итерации — continue;
993   Объявляет — FDropQuery DropResult = LevelViewportClient->CanDropObjectsAtCoordinates(CachedOnDropLocalMousePos.X, CachedOnDropLocalMousePos.Y, AssetData);
995   Если ( !DropResult.bCanDrop )
998     Вызывает Operation->SetCursorOverride(EMouseCursor::SlashedCircle)
999     Записывает в bValidDrag значение false
1000     Записывает в HintText значение DropResult.HintText
1001     Выходит из ближайшего цикла или switch — break;
1003   Иначе
1005     Если ( HintText.IsEmpty() )
1007       Записывает в HintText значение DropResult.HintText
1012 Если ( Operation->IsOfType<FAssetDragDropOp>() )
1014   Объявляет — auto AssetOperation = StaticCastSharedPtr<FAssetDragDropOp>(DragDropEvent.GetOperation());
1015   Вызывает AssetOperation->SetToolTip(HintText, nullptr)
1018 Возвращает bValidDrag
```

<a id="sym-1053473"></a>

## SLevelViewport::OnDragOver

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1021 · function

```
FReply SLevelViewport::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1021–1029

```
1023 Если ( HandleDragObjects(MyGeometry, DragDropEvent) )
1025   Возвращает FReply::Handled()
1028 Возвращает FReply::Unhandled()
```

<a id="sym-1053474"></a>

## SLevelViewport::HandlePlaceDraggedObjects

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1031 · function

```
bool SLevelViewport::HandlePlaceDraggedObjects(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent,bool bCreateDropPreview)
```

AST · строки 1031–1209

```
1033 Объявляет — bool bAllAssetWereLoaded = false;
1034 Объявляет — bool bValidDrop = false;
1035 Объявляет — TScriptInterface<IAssetFactoryInterface> AssetFactory = nullptr;
1037 Объявляет — TSharedPtr< FDragDropOperation > Operation = DragDropEvent.GetOperation();
1038 Если (!Operation.IsValid())
1040   Возвращает false
1044 Если (!HandleDragObjects(MyGeometry, DragDropEvent))
1046   Возвращает false
1049 Если (Operation->IsOfType<FClassDragDropOp>())
1051   Объявляет — auto ClassOperation = StaticCastSharedPtr<FClassDragDropOp>( Operation );
1053   Вызывает DroppedObjects.Empty()
1056   Записывает в bAllAssetWereLoaded значение true
1058   Цикл — for (int32 DroppedAssetIdx = 0; DroppedAssetIdx < ClassOperation->ClassesToDrop.Num(); ++DroppedAssetIdx)
1060     Объявляет — UObject* Object = ClassOperation->ClassesToDrop[DroppedAssetIdx].Get();
1062     Если (Object)
1064       Вызывает DroppedObjects.Add(Object)
1066     Иначе
1068       Записывает в bAllAssetWereLoaded значение false
1072   Записывает в bValidDrop значение true
1074 Иначе
1074   Если (Operation->IsOfType<FAssetDragDropOp>())
1076     Записывает в bValidDrop значение true
1077     Вызывает DroppedObjects.Empty()
1079     Объявляет — TSharedPtr<FAssetDragDropOp> DragDropOp = StaticCastSharedPtr<FAssetDragDropOp>( Operation );
1081     Записывает в AssetFactory значение DragDropOp->GetAssetFactory()
1083     Записывает в bAllAssetWereLoaded значение true
1084     Перебор — for (const FAssetData& AssetData : DragDropOp->GetAssets())
1086       Объявляет — UObject* Asset = AssetData.GetAsset();
1087       Если ( Asset != nullptr )
1089         Вызывает DroppedObjects.Add( Asset )
1091       Иначе
1093         Записывает в bAllAssetWereLoaded значение false
1099   Иначе
1099     Если ( !bCreateDropPreview && Operation->IsOfType<FExternalDragOperation>() )
1101       Записывает в bValidDrop значение true
1102       Вызывает DroppedObjects.Empty()
1104       Объявляет — TArray<FAssetData> DroppedAssetDatas;
1105       Вызывает GetAssetsFromDrag(DragDropEvent, DroppedAssetDatas)
1107       Записывает в bAllAssetWereLoaded значение true
1108       Цикл — for (int32 AssetIdx = 0; AssetIdx < DroppedAssetDatas.Num(); ++AssetIdx)
1110         Объявляет — const FAssetData& AssetData = DroppedAssetDatas[AssetIdx];
1112         Объявляет — UObject* Asset = AssetData.GetAsset();
1113         Если (Asset != nullptr)
1115           Вызывает DroppedObjects.Add(Asset)
1117         Иначе
1119           Записывает в bAllAssetWereLoaded значение false
1123     Иначе
1123       Если ( Operation->IsOfType<FExportTextDragDropOp>() )
1125         Записывает в bValidDrop значение true
1127         Объявляет — TSharedPtr<FExportTextDragDropOp> DragDropOp = StaticCastSharedPtr<FExportTextDragDropOp>( Operation );
1130         Записывает в bAllAssetWereLoaded значение true
1131         Вызывает DroppedObjects.Empty()
1134         Объявляет — UExportTextContainer* NewContainer = NewObject<UExportTextContainer>();
1135         Записывает в NewContainer->ExportText значение DragDropOp->ActorExportText
1136         Вызывает DroppedObjects.Add(NewContainer)
1138       Иначе
1138         Если ( Operation->IsOfType<FBrushBuilderDragDropOp>() )
1140           Записывает в bValidDrop значение true
1141           Вызывает DroppedObjects.Empty()
1143           Объявляет — TSharedPtr<FBrushBuilderDragDropOp> DragDropOp = StaticCastSharedPtr<FBrushBuilderDragDropOp>( Operation );
1145           Если (DragDropOp->GetBrushBuilder().IsValid())
1147             Вызывает DroppedObjects.Add(DragDropOp->GetBrushBuilder().Get())
1151 Если ( bValidDrop )
1154   Объявляет — HHitProxy* HitProxy = LevelViewportClient->Viewport->GetHitProxy(CachedOnDropLocalMousePos.X, CachedOnDropLocalMousePos.Y);
1157   Объявляет — const bool bShowDropContextMenu = !bCreateDropPreview && DragDropEvent.IsControlDown() && ( !HitProxy || !( HitProxy->IsA( HWidgetAxis::StaticGetType() ) ) );
1158   Объявляет — bool bDropSuccessful = false;
1162   Объявляет — TArray<TStrongObjectPtr<UObject>> DroppedObjectsLocked;
1163   Вызывает Algo::Transform(DroppedObjects, DroppedObjectsLocked, [](UObject* Obj){ return TStrongObjectPtr<UObject>(Obj); })
1164   Вызывает LevelViewportClient->DestroyDropPreviewElements()
1166   Если ( !bShowDropContextMenu || !bCreateDropPreview )
1169     Объявляет — FLevelEditorViewportClient::FDropObjectOptions DropOptions;
1170     Записывает в DropOptions.FactoryToUse значение AssetFactory
1171     Записывает в DropOptions.bOnlyDropOnTarget значение false
1172     Записывает в DropOptions.bCreateDropPreview значение bCreateDropPreview
1174     Записывает в DropOptions.bSelectOutput значение !bCreateDropPreview
1176     Объявляет — TArray<FTypedElementHandle> Unused;
1177     Записывает в bDropSuccessful значение LevelViewportClient->DropObjectsAtCoordinates(CachedOnDropLocalMousePos.X, CachedOnDropLocalMousePos.Y, DroppedObjects, Unused, DropOptions)
1180   Иначе
1180     Если ( bAllAssetWereLoaded && DroppedObjects.Num() > 0 )
1182       Объявляет — FWidgetPath WidgetPath = DragDropEvent.GetEventPath() != nullptr ? *DragDropEvent.GetEventPath() : FWidgetPath();
1184       Вызывает FSlateApplication::Get().PushMenu( SharedThis( this ), WidgetPath, BuildViewportDragDropContextMenu(), DragDropEvent.GetScreenSpacePosition(), FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu ) )
1191       Записывает в bDropSuccessful значение true
1195   Если (ParentLevelEditor.IsValid())
1197     Вызывает FGlobalTabmanager::Get()->DrawAttentionToTabManager(ParentLevelEditor.Pin()->GetTabManager().ToSharedRef())
1200   Если (bDropSuccessful)
1202     Вызывает SetKeyboardFocusToThisViewport()
1205   Возвращает bDropSuccessful
1208 Возвращает false
```

<a id="sym-1053475"></a>

## SLevelViewport::HandlePlaceDraggedObjects::__anon7d32f0cf0502

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1163 · function

```
SLevelViewport::HandlePlaceDraggedObjects::__anon7d32f0cf0502(UObject* Obj)
```

Лямбда AST · строки 1163–1163

```
1163 Захват лямбды — []
1163 Возвращает TStrongObjectPtr<UObject>(Obj)
```

<a id="sym-1053476"></a>

## SLevelViewport::GetAssetsFromDrag

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1211 · function

```
void SLevelViewport::GetAssetsFromDrag(const FDragDropEvent & DragDropEvent,TArray<FAssetData> & AssetDataArray)
```

AST · строки 1211–1241

```
1213 Записывает в AssetDataArray значение AssetUtil::ExtractAssetDataFromDrag(DragDropEvent)
1216 Если (AssetDataArray.Num() == 0)
1219   Объявляет — const TSharedPtr<FDragDropOperation>& Operation = DragDropEvent.GetOperation();
1220   Если (Operation.IsValid())
1222     Если (Operation->IsOfType<FExternalDragOperation>())
1224       Объявляет — TSharedPtr<FExternalDragOperation> DragDropOp = StaticCastSharedPtr<FExternalDragOperation>(Operation);
1225       Если (DragDropOp->HasFiles())
1227         Объявляет — const TArray<FString>& Files = DragDropOp->GetFiles();
1228         Если (Files.Num() > 0)
1231           Объявляет — UEditorAssetSubsystem* EditorAssetSubsystem = GEditor->GetEditorSubsystem<UEditorAssetSubsystem>();
1232           Если (EditorAssetSubsystem != nullptr)
1234             Вызывает EditorAssetSubsystem->GetOnExtractAssetFromFile().Broadcast(Files, AssetDataArray)
```

<a id="sym-1053477"></a>

## SLevelViewport::OnDrop

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1243 · function

```
FReply SLevelViewport::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1243–1275

```
1247 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
1248 Если (!Operation.IsValid())
1250   Возвращает FReply::Unhandled()
1253 Если (Operation->IsOfType<FInViewportUIDragOperation>())
1255   Объявляет — FVector2D ScreenSpaceDropLocation = DragDropEvent.GetScreenSpacePosition() - DragDropEvent.GetOperationAs<FInViewportUIDragOperation>()->GetDecoratorOffsetFromCursor();
1256   Вызывает DragDropEvent.GetOperationAs<FInViewportUIDragOperation>()->BroadcastDropEvent(MyGeometry.AbsoluteToLocal(ScreenSpaceDropLocation))
1258 Иначе
1260   Объявляет — ULevel* CurrentLevel = (GetWorld()) ? GetWorld()->GetCurrentLevel() : nullptr;
1262   Если (CurrentLevel && !FLevelUtils::IsLevelLocked(CurrentLevel))
1264     Возвращает HandlePlaceDraggedObjects(MyGeometry, DragDropEvent, /*bCreateDropPreview=*/false) ? FReply::Handled() : FReply::Unhandled()
1266   Иначе
1268     Объявляет — FNotificationInfo Info(LOCTEXT("Error_OperationDisallowedOnLockedLevel", "The requested operation could not be completed because the level is locked."));
1269     Записывает в Info.ExpireDuration значение 3.0f
1270     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
1271     Возвращает FReply::Handled()
1274 Возвращает FReply::Unhandled()
```

<a id="sym-1053478"></a>

## SLevelViewport::Tick

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1278 · function

```
void SLevelViewport::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST с фрагментами · строки 1278–1367

```
1280 Вызывает SEditorViewport::Tick( AllottedGeometry, InCurrentTime, InDeltaTime )
1282 Объявляет — const bool bContainsFocus = HasFocusedDescendants();
1286 Если ( GEditor->PlayWorld != nullptr && bPIEContainsFocus != bContainsFocus )
1289   Объявляет — static const FSlateThrottleManager & ThrottleManager = FSlateThrottleManager::Get();
1290   Объявляет — static IConsoleVariable* AllowThrottling = IConsoleManager::Get().FindConsoleVariable(TEXT("Slate.bAllowThrottling"));
1291   Вызывает check(AllowThrottling)
1293   Если ( bContainsFocus )
1295     Записывает в UserAllowThrottlingValue значение AllowThrottling->GetInt()
1296     Вызывает AllowThrottling->Set(0)
1298   Иначе
1300     Вызывает AllowThrottling->Set(UserAllowThrottlingValue)
1303   Записывает в bPIEContainsFocus значение bContainsFocus
1309 Если ( bViewTransitionAnimPending )
1311   Вызывает ViewTransitionAnim.Play(this->AsShared())
1312   Записывает в bViewTransitionAnimPending значение false
1317 Если ( !ViewTransitionAnim.IsPlaying() && ViewTransitionType != EViewTransition::None )
1319   Если (ViewTransitionType == EViewTransition::StartingPlayInEditor)
1321     Если (PIEOverlayBorder.IsValid())
1323       Записывает в PIEOverlayAnim значение FCurveSequence(0.0f, SLevelViewportPIEAnimation::MouseControlLabelFadeout, ECurveEaseFunction::CubicInOut)
1324       Вызывает PIEOverlayAnim.Play(this->AsShared())
1327   Записывает в ViewTransitionType значение EViewTransition::None
1328   Записывает в ViewTransitionAnim значение FCurveSequence( 0.0f, 0.25f, ECurveEaseFunction::QuadOut )
1329   Вызывает ViewTransitionAnim.PlayReverse(this->AsShared())
1332 Если (IsPlayInEditorViewportActive() && bPIEHasFocus != ActiveViewport->HasMouseCapture())
1334   Записывает в bPIEHasFocus значение ActiveViewport->HasMouseCapture()
1335   Если (!bPIEHasFocus)
1337     Записывает в PIEOverlayAnim значение FCurveSequence(0.0f, SLevelViewportPIEAnimation::MouseControlLabelFadeout, ECurveEaseFunction::CubicInOut)
1338     Вызывает PIEOverlayAnim.Play(this->AsShared())
1343 Вызывает UpdateActorPreviewViewports()
1345 Ветка препроцессора — #if STATS
1347   Объявляет — extern CORE_API void CheckForRegisteredStatGroups();
1348   Вызывает CheckForRegisteredStatGroups()
1351 Если (bNeedToUpdatePreviews)
1353   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bPreviewInDesktopViewport = !IVREditorModule::Get().IsVREditorModeActive();
1355   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (GetDefault<ULevelEditorViewportSettings>()->bPreviewSelectedCameras && GCurrentLevelEditingViewportClient == LevelViewportClient.Get())
1358   Вызывает PreviewSelectedCameraActors(bPreviewInDesktopViewport)
1360   Операция — else { // We're no longer the active viewport client, so remove any existing previewed actors PreviewActors(TArray<AActor*>(), bPreviewInDesktopViewport)
1365 Записывает в bNeedToUpdatePreviews значение false
```

<a id="sym-1053479"></a>

## SLevelViewport::BuildViewportDragDropContextMenu

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1370 · function

```
TSharedRef<SWidget> SLevelViewport::BuildViewportDragDropContextMenu()
```

AST · строки 1370–1417

```
1373 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>( LevelEditorName );
1374 Объявляет — TArray<FLevelEditorModule::FLevelViewportMenuExtender_SelectedObjects> MenuExtenderDelegates = LevelEditorModule.GetAllLevelViewportDragDropContextMenuExtenders();
1376 Объявляет — TArray<TSharedPtr<FExtender>> Extenders;
1377 Цикл — for (int32 i = 0; i < MenuExtenderDelegates.Num(); ++i)
1379   Если (MenuExtenderDelegates[i].IsBound())
1381     Вызывает Extenders.Add(MenuExtenderDelegates[i].Execute(CommandList.ToSharedRef(), DroppedObjects))
1384 Объявляет — TSharedPtr<FExtender> MenuExtender = FExtender::Combine(Extenders);
1387 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1388 Объявляет — FMenuBuilder ViewportContextMenuBuilder( bShouldCloseWindowAfterMenuSelection, CommandList, MenuExtender );
1390 Вызывает FLevelViewportDropContextMenuImpl::FillDropAddReplaceActorMenu( false, ViewportContextMenuBuilder )
1393 Если ( GEditor->GetSelectedActorCount() > 0 && !AssetSelectionUtils::IsBuilderBrushSelected() )
1395   Вызывает FLevelViewportDropContextMenuImpl::FillDropAddReplaceActorMenu( true, ViewportContextMenuBuilder )
1398 Если (DroppedObjects.Num() > 0)
1401   Объявляет — const HHitProxy* DroppedUponProxy = LevelViewportClient->Viewport->GetHitProxy(CachedOnDropLocalMousePos.X, CachedOnDropLocalMousePos.Y);
1402   Объявляет — UObject* FirstDroppedObject = DroppedObjects[0];
1405   Если (DroppedUponProxy && Cast<UMaterialInterface>(FirstDroppedObject) && LevelViewportClient->CanApplyMaterialToHitProxy(DroppedUponProxy))
1407     Вызывает ViewportContextMenuBuilder.BeginSection("ApplyMaterial")
1409     Вызывает ViewportContextMenuBuilder.AddMenuEntry( FLevelViewportCommands::Get().ApplyMaterialToActor )
1411     Вызывает ViewportContextMenuBuilder.EndSection()
1416 Возвращает ViewportContextMenuBuilder.MakeWidget()
```

<a id="sym-1053480"></a>

## SLevelViewport::OnMapChanged

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1419 · function

```
void SLevelViewport::OnMapChanged(UWorld * World,EMapChangeType MapChangeType)
```

AST · строки 1419–1445

```
1421 Объявляет — using namespace UE::SLevelViewport::Internal;
1423 Если ( World && ( ( World == GetWorld() ) || ( World->EditorViews[LevelViewportClient->ViewportType].CamUpdated ) ) )
1425   Если ( MapChangeType == EMapChangeType::LoadMap )
1427     Вызывает ResetNewLevelViewFlags()
1428     Вызывает LoadViewportInfo(World, LevelViewportClient.Get(), GetMutableDefault<ULevelEditorViewportSettings>())
1430   Иначе
1430     Если ( (MapChangeType == EMapChangeType::SaveMap) || (MapChangeType == EMapChangeType::TearDownWorld))
1432       Вызывает SaveViewportInfo(World, LevelViewportClient.Get(), GetMutableDefault<ULevelEditorViewportSettings>())
1434     Иначе
1434       Если ( MapChangeType == EMapChangeType::NewMap )
1436         Вызывает ResetNewLevelViewFlags()
1437         Вызывает LevelViewportClient->ResetViewForNewMap()
1439   Записывает в World->EditorViews[LevelViewportClient->ViewportType].CamUpdated значение false
1441   Вызывает World->ShaderPlatformChanged(GEditor->GetActiveShaderPlatform())
1443   Вызывает RedrawViewport(true)
```

<a id="sym-1053481"></a>

## SLevelViewport::OnEditorClose

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1447 · function

```
void SLevelViewport::OnEditorClose()
```

AST · строки 1447–1450

```
1449 Вызывает UE::SLevelViewport::Internal::SaveViewportInfo(GetWorld(), LevelViewportClient.Get(), GetMutableDefault<ULevelEditorViewportSettings>())
```

<a id="sym-1053482"></a>

## SLevelViewport::OnLevelActorsRemoved

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1452 · function

```
void SLevelViewport::OnLevelActorsRemoved(AActor * InActor)
```

AST · строки 1452–1472

```
1457 Если (InActor && LevelViewportClient->IsActorLocked(InActor))
1459   Вызывает OnActorUnlock()
1463 Цикл — for( int32 PreviewIndex = 0; PreviewIndex < ActorPreviews.Num(); ++PreviewIndex )
1465   Объявляет — AActor* ExistingActor = ActorPreviews[PreviewIndex].Actor.Get();
1466   Если ( !ExistingActor || ExistingActor == InActor )
1469     Вызывает RemoveActorPreview( PreviewIndex-- )
```

<a id="sym-1053483"></a>

## FLevelViewportDropContextMenuImpl::FillDropAddReplaceActorMenu

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1474 · function

```
void FLevelViewportDropContextMenuImpl::FillDropAddReplaceActorMenu(bool bReplace,FMenuBuilder & MenuBuilder)
```

AST · строки 1474–1527

```
1477 Объявляет — TArray<FAssetData> SelectedAssets;
1478 Вызывает AssetSelectionUtils::GetSelectedAssets( SelectedAssets )
1480 Объявляет — FAssetData TargetAssetData;
1481 Если ( SelectedAssets.Num() > 0 )
1483   Записывает в TargetAssetData значение SelectedAssets.Top()
1486 Объявляет — TArray< FActorFactoryAssetProxy::FMenuItem > SelectedAssetMenuOptions;
1487 Вызывает FActorFactoryAssetProxy::GenerateActorFactoryMenuItems( TargetAssetData, &SelectedAssetMenuOptions, false )
1489 Если (SelectedAssetMenuOptions.Num() > 0)
1491   Объявляет — FText AddReplaceTitle = (bReplace)? FText::GetEmpty() : LOCTEXT("DragDropContext_AddAsType", "Add As Type");
1493   Вызывает MenuBuilder.BeginSection("AddReplace", AddReplaceTitle)
1495   Цикл — for( int32 ItemIndex = 0; ItemIndex < SelectedAssetMenuOptions.Num(); ++ItemIndex )
1497     Объявляет — const FActorFactoryAssetProxy::FMenuItem& MenuItem = SelectedAssetMenuOptions[ItemIndex];
1499     Если ( bReplace )
1501       Объявляет — FUIAction Action( FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::ReplaceActors_Clicked, MenuItem.FactoryToUse, MenuItem.AssetData ) );
1503       Объявляет — FText MenuEntryName = FText::Format( NSLOCTEXT("LevelEditor", "ReplaceActorMenuFormat", "Replace with {0}"), MenuItem.FactoryToUse->GetDisplayName() );
1504       Если ( MenuItem.AssetData.IsValid() )
1506         Записывает в MenuEntryName значение FText::Format( NSLOCTEXT("LevelEditor", "ReplaceActorUsingAssetMenuFormat", "Replace with {0}: {1}"), MenuItem.FactoryToUse->GetDisplayName(), FText::FromName( MenuItem.AssetData.AssetName ) )
1511     Иначе
1513       Объявляет — FUIAction Action( FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::AddActor_Clicked, MenuItem.FactoryToUse, MenuItem.AssetData ) );
1515       Объявляет — FText MenuEntryName = FText::Format( NSLOCTEXT("SLevelViewport", "AddActorMenuFormat", "Add {0}"), MenuItem.FactoryToUse->GetDisplayName() );
1516       Если ( MenuItem.AssetData.IsValid() )
1518         Записывает в MenuEntryName значение FText::Format( NSLOCTEXT("SLevelViewport", "AddActorUsingAssetMenuFormat", "Add {0}: {1}"), MenuItem.FactoryToUse->GetDisplayName(), FText::FromName( MenuItem.AssetData.AssetName ) )
1525   Вызывает MenuBuilder.EndSection()
```

<a id="sym-1053484"></a>

## SLevelViewport::OnApplyMaterialToViewportTarget

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1533 · function

```
void SLevelViewport::OnApplyMaterialToViewportTarget()
```

AST · строки 1533–1549

```
1535 Если (DroppedObjects.Num() > 0)
1538   Объявляет — const HHitProxy* DroppedUponProxy = LevelViewportClient->Viewport->GetHitProxy(CachedOnDropLocalMousePos.X, CachedOnDropLocalMousePos.Y);
1539   Объявляет — UObject* FirstDroppedObject = DroppedObjects[0];
1542   Если (DroppedUponProxy && Cast<UMaterialInterface>(FirstDroppedObject) && LevelViewportClient->CanApplyMaterialToHitProxy(DroppedUponProxy))
1545     Объявляет — TArray< AActor* > TemporaryActors;
1546     Вызывает LevelViewportClient->DropObjectsAtCoordinates(CachedOnDropLocalMousePos.X,CachedOnDropLocalMousePos.Y, DroppedObjects, TemporaryActors, true)
```

<a id="sym-1053485"></a>

## SLevelViewport::BindCommands

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1551 · function

```
void SLevelViewport::BindCommands()
```

AST · строки 1551–1622

```
1553 Вызывает SEditorViewport::BindCommands()
1555 Объявляет — FUICommandList& UICommandListRef = *CommandList;
1557 Вызывает BindOptionCommands( UICommandListRef )
1558 Вызывает BindViewCommands( UICommandListRef )
1559 Вызывает BindDropCommands( UICommandListRef )
1565 Объявляет — const TWeakPtr<SLevelViewport>& LevelViewportWeak = SharedThis(this).ToWeakPtr();
1567 Вызывает UICommandListRef.MapAction( FEditorViewportCommands::Get().Perspective, FExecuteAction::CreateLambda( [LevelViewportWeak]() { if (const TSharedPtr<::SLevelViewport>& LevelViewportPinned = LevelViewportWeak.Pin()) { // If piloting, stop LevelViewportPinned->OnActorUnlock(); if (const TSharedPtr<FEditorViewportClient>& ViewportClient = LevelViewportPinned->GetViewportClient()) { // Set to perspective ViewportClient->SetViewportType(LVT_Perspective); } } } ), FCanExecuteAction(), FIsActionChecked::CreateLambda( [LevelViewportWeak]() { if (const TSharedPtr<::SLevelViewport>& LevelViewportPinned = LevelViewportWeak.Pin()) { // Don't check action when piloting an actor if (LevelViewportPinned->IsAnyActorLocked()) { return false; } if (const TSharedPtr<FEditorViewportClient>& ViewportClient = LevelViewportPinned->GetViewportClient()) { return ViewportClient->IsPerspective(); } } return false; } ) )
1610 Если ( ParentLevelEditor.IsValid() )
1612   Вызывает UICommandListRef.Append(ParentLevelEditor.Pin()->GetLevelEditorActions().ToSharedRef())
1615 Вызывает UICommandListRef.SetCanProduceActionForCommand( FUICommandList::FCanProduceActionForCommand::CreateSP(this, &SLevelViewport::CanProduceActionForCommand) )
1618 Вызывает FInputBindingManager::Get().RegisterCommandList(FLevelViewportCommands::Get().GetContextName(), CommandList.ToSharedRef())
1620 Записывает в PIECommands значение MakeShared<FUICommandList>()
1621 Вызывает BindPIECommands(*PIECommands)
```

<a id="sym-1053486"></a>

## SLevelViewport::BindCommands::__anon7d32f0cf0602

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1571 · function

```
SLevelViewport::BindCommands::__anon7d32f0cf0602()
```

Лямбда AST · строки 1571–1584

```
1570 Захват лямбды — [LevelViewportWeak]
1572 Если (const TSharedPtr<::SLevelViewport>& LevelViewportPinned = LevelViewportWeak.Pin())
1576   Вызывает LevelViewportPinned->OnActorUnlock()
1578   Если (const TSharedPtr<FEditorViewportClient>& ViewportClient = LevelViewportPinned->GetViewportClient())
1581     Вызывает ViewportClient->SetViewportType(LVT_Perspective)
```

<a id="sym-1053487"></a>

## SLevelViewport::BindCommands::__anon7d32f0cf0702

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1589 · function

```
SLevelViewport::BindCommands::__anon7d32f0cf0702()
```

Лямбда AST · строки 1589–1605

```
1588 Захват лямбды — [LevelViewportWeak]
1590 Если (const TSharedPtr<::SLevelViewport>& LevelViewportPinned = LevelViewportWeak.Pin())
1594   Если (LevelViewportPinned->IsAnyActorLocked())
1596     Возвращает false
1599   Если (const TSharedPtr<FEditorViewportClient>& ViewportClient = LevelViewportPinned->GetViewportClient())
1601     Возвращает ViewportClient->IsPerspective()
1604 Возвращает false
```

<a id="sym-1053488"></a>

## SLevelViewport::BindOptionCommands

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1624 · function

```
void SLevelViewport::BindOptionCommands(FUICommandList & OutCommandList)
```

AST · строки 1624–1789

```
1626 Объявляет — const FLevelViewportCommands& ViewportActions = FLevelViewportCommands::Get();
1628 Вызывает OutCommandList.MapAction( ViewportActions.AdvancedSettings, FExecuteAction::CreateSP( this, &SLevelViewport::OnAdvancedSettings ) )
1631 Вызывает OutCommandList.MapAction( ViewportActions.PlaySettings, FExecuteAction::CreateSP( this, &SLevelViewport::OnPlaySettings ) )
1635 Вызывает OutCommandList.MapAction( ViewportActions.ToggleMaximize, FExecuteAction::CreateSP( this, &SLevelViewport::OnToggleMaximizeMode ), FCanExecuteAction::CreateSP( this, &SLevelViewport::CanToggleMaximizeMode ) )
1641 Вызывает OutCommandList.MapAction( ViewportActions.ToggleGameView, FExecuteAction::CreateSP( this, &SLevelViewport::ToggleGameView ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SLevelViewport::IsInGameView ) )
1647 Вызывает OutCommandList.MapAction( ViewportActions.ToggleImmersive, FExecuteAction::CreateSP( this, &SLevelViewport::OnToggleImmersive), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SLevelViewport::IsImmersive ) )
1653 Вызывает OutCommandList.MapAction( ViewportActions.ToggleSidebarAllTabs, FExecuteAction::CreateSP(this, &SLevelViewport::OnToggleSidebarTabs) )
1658 Вызывает OutCommandList.MapAction( ViewportActions.ToggleCinematicPreview, FExecuteAction::CreateSP( this, &SLevelViewport::OnToggleAllowCinematicPreview ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SLevelViewport::AllowsCinematicPreview ) )
1665 Вызывает OutCommandList.MapAction( ViewportActions.ToggleAllowConstrainedAspectRatioInPreview, FExecuteAction::CreateLambda([]() { GEditor->ToggleAllowConstrainedAspectRatioInPreview(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([]() { return GEditor->GetAllowConstrainedAspectRatioInPreview(); }), FIsActionButtonVisible::CreateLambda([]() { return GEditor->IsPreviewPlatformActive() && (GEditor->PreviewPlatform.GetConstrainedAspectRatio() != 0.0f); }) )
1673 Вызывает OutCommandList.MapAction( ViewportActions.ToggleFlipConstrainedAspectRatioInPreview, FExecuteAction::CreateLambda([]() { GEditor->ToggleFlipConstrainedAspectRatioInPreview(); }), FCanExecuteAction::CreateLambda([]() { return GEditor->GetAllowConstrainedAspectRatioInPreview(); }), FIsActionChecked::CreateLambda([]() { return GEditor->GetFlipConstrainedAspectRatioInPreview(); }), FIsActionButtonVisible::CreateLambda([]() { return GEditor->IsPreviewPlatformActive() && (GEditor->PreviewPlatform.GetConstrainedAspectRatio() != 0.0f); }) )
1681 Объявляет — IAssetRegistry & AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
1682 Объявляет — TArray<FTopLevelAssetPath> ClassNames;
1683 Объявляет — TSet<FTopLevelAssetPath> DerivedClassNames;
1684 Вызывает ClassNames.Add(ACameraActor::StaticClass()->GetClassPathName())
1685 Вызывает AssetRegistry.GetDerivedClassNames(ClassNames, TSet<FTopLevelAssetPath>(), DerivedClassNames)
1687 Перебор — for (FTopLevelAssetPath ClassPathName : DerivedClassNames)
1689   Объявляет — FString Name = ClassPathName.ToString();
1691   Если (Name.Contains("SKEL_") || Name.Contains("REINST_"))
1693     Переходит к следующей итерации — continue;
1696   Объявляет — UClass* CameraClass = FindObject<UClass>(ClassPathName);
1697   Если (!CameraClass || CameraClass->HasAnyClassFlags(CLASS_Abstract|CLASS_NotPlaceable|CLASS_HideDropDown|CLASS_Hidden))
1699     Переходит к следующей итерации — continue;
1703   Объявляет — FName CommandName;
1705   Объявляет — int32 DotIndex = -1;
1706   Вызывает Name.FindLastChar('.', DotIndex)
1707   Записывает в CommandName значение *Name.Mid(DotIndex + 1)
1709   Объявляет — TSharedPtr<FUICommandInfo> * FoundCamera = FLevelViewportCommands::Get().CreateCameras.FindByPredicate([CommandName](TSharedPtr<FUICommandInfo> Camera) { return Camera->GetCommandName() == CommandName; });
1711   Если (FoundCamera)
1713     Вызывает OutCommandList.MapAction( *FoundCamera, FExecuteAction::CreateSP(this, &SLevelViewport::OnCreateCameraActor, CameraClass) )
1718   Иначе
1721     Объявляет — TSharedRef<FUICommandInfo> NewCamera = FUICommandInfoDecl(FLevelViewportCommands::Get().AsShared(), CommandName, CameraClass->GetDisplayNameText(), FText::Format(LOCTEXT("SpawnCamerasTooltip", "Spawn Camera here of type {0}"), FText::FromString(Name))).UserInterfaceType(EUserInterfaceActionType::Button).DefaultChord(FInputChord());
1723     Вызывает OutCommandList.MapAction( NewCamera, FExecuteAction::CreateSP(this, &SLevelViewport::OnCreateCameraActor, CameraClass) )
1728     Вызывает FLevelViewportCommands::Get().CreateCameras.Add(NewCamera)
1733 Вызывает OutCommandList.MapAction( ViewportActions.HighResScreenshot, FExecuteAction::CreateSP( this, &SLevelViewport::OnTakeHighResScreenshot ), FCanExecuteAction() )
1739 Вызывает OutCommandList.MapAction( ViewportActions.ToggleActorPilotCameraView, FExecuteAction::CreateSP(this, &SLevelViewport::ToggleActorPilotCameraView), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SLevelViewport::IsLockedCameraViewEnabled ) )
1747 Цикл — for( int32 BookmarkIndex = 0; BookmarkIndex < AWorldSettings::NumMappedBookmarks; ++BookmarkIndex )
1749   Вызывает OutCommandList.MapAction( ViewportActions.JumpToBookmarkCommands[BookmarkIndex], FExecuteAction::CreateSP( this, &SLevelViewport::OnJumpToBookmark, BookmarkIndex ), FCanExecuteAction::CreateSP(this, &SLevelViewport::OnHasBookmarkSet, BookmarkIndex) )
1755   Вызывает OutCommandList.MapAction( ViewportActions.SetBookmarkCommands[BookmarkIndex], FExecuteAction::CreateSP( this, &SLevelViewport::OnSetBookmark, BookmarkIndex ) )
1760   Вызывает OutCommandList.MapAction( ViewportActions.ClearBookmarkCommands[BookmarkIndex], FExecuteAction::CreateSP( this, &SLevelViewport::OnClearBookmark, BookmarkIndex ) )
1766 Вызывает OutCommandList.MapAction( ViewportActions.CompactBookmarks, FExecuteAction::CreateSP( this, &SLevelViewport::OnCompactBookmarks ) )
1771 Вызывает OutCommandList.MapAction( ViewportActions.ClearAllBookmarks, FExecuteAction::CreateSP( this, &SLevelViewport::OnClearAllBookmarks ) )
1776 Вызывает OutCommandList.MapAction( ViewportActions.ToggleViewportToolbar, FExecuteAction::CreateSP( this, &SLevelViewport::ToggleViewportToolbarVisibility ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SLevelViewport::IsViewportToolbarVisible ) )
1783 Вызывает OutCommandList.MapAction( ViewportActions.EnableEditorShortcutsInPIE, FExecuteAction::CreateSP( this, &SLevelViewport::OnToggleEditorShortcutsInPIE ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SLevelViewport::IsEditorShortcutsEnabledInPIE ) )
```

<a id="sym-1053489"></a>

## SLevelViewport::BindOptionCommands::__anon7d32f0cf0802

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1667 · function

```
SLevelViewport::BindOptionCommands::__anon7d32f0cf0802()
```

Лямбда AST · строки 1667–1667

```
1667 Захват лямбды — []
1667 Вызывает GEditor->ToggleAllowConstrainedAspectRatioInPreview()
```

<a id="sym-1053490"></a>

## SLevelViewport::BindOptionCommands::__anon7d32f0cf0902

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1669 · function

```
SLevelViewport::BindOptionCommands::__anon7d32f0cf0902()
```

Лямбда AST · строки 1669–1669

```
1669 Захват лямбды — []
1669 Возвращает GEditor->GetAllowConstrainedAspectRatioInPreview()
```

<a id="sym-1053491"></a>

## SLevelViewport::BindOptionCommands::__anon7d32f0cf0a02

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1670 · function

```
SLevelViewport::BindOptionCommands::__anon7d32f0cf0a02()
```

Лямбда AST · строки 1670–1670

```
1670 Захват лямбды — []
1670 Возвращает GEditor->IsPreviewPlatformActive() && (GEditor->PreviewPlatform.GetConstrainedAspectRatio() != 0.0f)
```

<a id="sym-1053492"></a>

## SLevelViewport::BindOptionCommands::__anon7d32f0cf0b02

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1675 · function

```
SLevelViewport::BindOptionCommands::__anon7d32f0cf0b02()
```

Лямбда AST · строки 1675–1675

```
1675 Захват лямбды — []
1675 Вызывает GEditor->ToggleFlipConstrainedAspectRatioInPreview()
```

<a id="sym-1053493"></a>

## SLevelViewport::BindOptionCommands::__anon7d32f0cf0c02

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1676 · function

```
SLevelViewport::BindOptionCommands::__anon7d32f0cf0c02()
```

Лямбда AST · строки 1676–1676

```
1676 Захват лямбды — []
1676 Возвращает GEditor->GetAllowConstrainedAspectRatioInPreview()
```

<a id="sym-1053494"></a>

## SLevelViewport::BindOptionCommands::__anon7d32f0cf0d02

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1677 · function

```
SLevelViewport::BindOptionCommands::__anon7d32f0cf0d02()
```

Лямбда AST · строки 1677–1677

```
1677 Захват лямбды — []
1677 Возвращает GEditor->GetFlipConstrainedAspectRatioInPreview()
```

<a id="sym-1053495"></a>

## SLevelViewport::BindOptionCommands::__anon7d32f0cf0e02

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1678 · function

```
SLevelViewport::BindOptionCommands::__anon7d32f0cf0e02()
```

Лямбда AST · строки 1678–1678

```
1678 Захват лямбды — []
1678 Возвращает GEditor->IsPreviewPlatformActive() && (GEditor->PreviewPlatform.GetConstrainedAspectRatio() != 0.0f)
```

<a id="sym-1053496"></a>

## SLevelViewport::BindOptionCommands::__anon7d32f0cf0f02

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1709 · function

```
SLevelViewport::BindOptionCommands::__anon7d32f0cf0f02(TSharedPtr<FUICommandInfo> Camera)
```

Лямбда AST · строки 1709–1709

```
1709 Захват лямбды — [CommandName]
1709 Возвращает Camera->GetCommandName() == CommandName
```

<a id="sym-1053497"></a>

## SLevelViewport::BindViewCommands

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1791 · function

```
void SLevelViewport::BindViewCommands(FUICommandList & OutCommandList)
```

AST · строки 1791–1856

```
1793 Объявляет — const FLevelViewportCommands& ViewportActions = FLevelViewportCommands::Get();
1795 Вызывает OutCommandList.MapAction( ViewportActions.FindInLevelScriptBlueprint, FExecuteAction::CreateSP( this, &SLevelViewport::FindSelectedInLevelScript ), FCanExecuteAction::CreateSP( this, &SLevelViewport::CanFindSelectedInLevelScript ) )
1801 Вызывает OutCommandList.MapAction( ViewportActions.SelectPilotedActor, FExecuteAction::CreateSP( this, &SLevelViewport::OnSelectLockedActor ), FCanExecuteAction::CreateSP( this, &SLevelViewport::CanExecuteSelectLockedActor ) )
1807 Вызывает OutCommandList.MapAction( ViewportActions.EjectActorPilot, FExecuteAction::CreateSP( this, &SLevelViewport::OnActorUnlock ), FCanExecuteAction::CreateSP( this, &SLevelViewport::CanExecuteActorUnlock ) )
1813 Вызывает OutCommandList.MapAction( ViewportActions.PilotSelectedActor, FExecuteAction::CreateSP( this, &SLevelViewport::OnActorLockSelected ), FCanExecuteAction::CreateSP( this, &SLevelViewport::CanExecuteActorLockSelected ) )
1819 Если (TSharedPtr<FLevelViewportLayout> LayoutPinned = ParentLayout.Pin())
1821   Если (TSharedPtr<FEditorViewportTabContent> ParentTabContentPinned = LayoutPinned->GetParentTabContent().Pin())
1823     Вызывает ParentTabContentPinned->BindViewportLayoutCommands(OutCommandList, ConfigKey)
1826     Вызывает OutCommandList.MapAction( ViewportActions.ViewportConfig_OnePane, FExecuteAction::CreateSP(this, &SLevelViewport::MakeMaximized, true, true), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SLevelViewport::IsMaximized) )
1835 Вызывает FBufferVisualizationMenuCommands::Get().BindCommands(OutCommandList, Client)
1836 Если (IsRayTracingAllowed())
1838   Вызывает FRayTracingDebugVisualizationMenuCommands::Get().BindCommands(OutCommandList, Client)
1840 Вызывает FNaniteVisualizationMenuCommands::Get().BindCommands(OutCommandList, Client)
1841 Вызывает FLumenVisualizationMenuCommands::Get().BindCommands(OutCommandList, Client)
1842 Вызывает FMegaLightsVisualizationMenuCommands::Get().BindCommands(OutCommandList, Client)
1843 Если (Substrate::IsSubstrateEnabled())
1845   Вызывает FSubstrateVisualizationMenuCommands::Get().BindCommands(OutCommandList, Client)
1847 Если (IsGroomEnabled())
1849   Вызывает FGroomVisualizationMenuCommands::Get().BindCommands(OutCommandList, Client)
1851 Вызывает FVirtualShadowMapVisualizationMenuCommands::Get().BindCommands(OutCommandList, Client)
1852 Если (UseVirtualTexturing(GMaxRHIShaderPlatform))
1854   Вызывает FVirtualTextureVisualizationMenuCommands::Get().BindCommands(OutCommandList, Client)
```

<a id="sym-1053498"></a>

## SLevelViewport::BindShowCommands

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1859 · function

```
void SLevelViewport::BindShowCommands(FUICommandList & OutCommandList)
```

AST · строки 1859–1954

```
1861 Объявляет — FLevelViewportCommands& LevelViewportCommands = FLevelViewportCommands::Get();
1863 Вызывает OutCommandList.MapAction( LevelViewportCommands.UseDefaultShowFlags, FExecuteAction::CreateSP( this, &SLevelViewport::OnUseDefaultShowFlags, false ) )
1867 Вызывает SEditorViewport::BindShowCommands( OutCommandList )
1872 Вызывает OutCommandList.MapAction( LevelViewportCommands.ShowAllVolumes, FExecuteAction::CreateSP( this, &SLevelViewport::OnToggleAllVolumeActors, true ) )
1876 Вызывает OutCommandList.MapAction( LevelViewportCommands.HideAllVolumes, FExecuteAction::CreateSP( this, &SLevelViewport::OnToggleAllVolumeActors, false ) )
1881 Вызывает LevelViewportCommands.RegisterShowVolumeCommands()
1882 Объявляет — const TArray<FLevelViewportCommands::FShowMenuCommand>& ShowVolumeCommands = LevelViewportCommands.ShowVolumeCommands;
1883 Цикл — for (int32 VolumeCommandIndex = 0; VolumeCommandIndex < ShowVolumeCommands.Num(); ++VolumeCommandIndex)
1885   Вызывает OutCommandList.MapAction( ShowVolumeCommands[ VolumeCommandIndex ].ShowMenuItem, FExecuteAction::CreateSP( this, &SLevelViewport::ToggleShowVolumeClass, VolumeCommandIndex ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SLevelViewport::IsVolumeVisible, VolumeCommandIndex ) )
1895 Объявляет — auto CanToggleAllLayers = [this]() { return !UWorld::IsPartitionedWorld(GetWorld()); };
1897 Вызывает OutCommandList.MapAction( LevelViewportCommands.ShowAllLayers, FExecuteAction::CreateSP( this, &SLevelViewport::OnToggleAllLayers, true ), FCanExecuteAction::CreateLambda(CanToggleAllLayers))
1902 Вызывает OutCommandList.MapAction( LevelViewportCommands.HideAllLayers, FExecuteAction::CreateSP( this, &SLevelViewport::OnToggleAllLayers, false ), FCanExecuteAction::CreateLambda(CanToggleAllLayers))
1911 Вызывает OutCommandList.MapAction( LevelViewportCommands.ShowAllSprites, FExecuteAction::CreateSP( this, &SLevelViewport::OnToggleAllSpriteCategories, true ) )
1915 Вызывает OutCommandList.MapAction( LevelViewportCommands.HideAllSprites, FExecuteAction::CreateSP( this, &SLevelViewport::OnToggleAllSpriteCategories, false ) )
1920 Вызывает LevelViewportCommands.RegisterShowSpriteCommands()
1921 Объявляет — const TArray<FLevelViewportCommands::FShowMenuCommand>& ShowSpriteCommands = LevelViewportCommands.ShowSpriteCommands;
1922 Цикл — for (int32 SpriteCommandIndex = 0; SpriteCommandIndex < ShowSpriteCommands.Num(); ++SpriteCommandIndex)
1924   Вызывает OutCommandList.MapAction( ShowSpriteCommands[SpriteCommandIndex].ShowMenuItem, FExecuteAction::CreateSP(this, &SLevelViewport::ToggleSpriteCategory, SpriteCommandIndex), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SLevelViewport::IsSpriteCategoryVisible, SpriteCommandIndex))
1934 Ветка препроцессора — #if STATS
1936   Вызывает OutCommandList.MapAction( LevelViewportCommands.HideAllStats, FExecuteAction::CreateSP(this, &SLevelViewport::OnToggleAllStatCommands, false))
1941 Цикл — for (auto StatCatIt = LevelViewportCommands.ShowStatCatCommands.CreateConstIterator(); StatCatIt; ++StatCatIt)
1943   Объявляет — const TArray< FLevelViewportCommands::FShowMenuCommand >& ShowStatCommands = StatCatIt.Value();
1944   Цикл — for (int32 StatIndex = 0; StatIndex < ShowStatCommands.Num(); ++StatIndex)
1946     Объявляет — const FLevelViewportCommands::FShowMenuCommand& StatCommand = ShowStatCommands[StatIndex];
1947     Вызывает BindStatCommand(StatCommand.ShowMenuItem, StatCommand.LabelOverride.ToString())
1952 Вызывает FLevelViewportCommands::NewStatCommandDelegate.AddRaw(this, &SLevelViewport::BindStatCommand)
```

<a id="sym-1053499"></a>

## SLevelViewport::BindShowCommands::__anon7d32f0cf1002

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1895 · function

```
SLevelViewport::BindShowCommands::__anon7d32f0cf1002()
```

Лямбда AST · строки 1895–1895

```
1895 Захват лямбды — [this]
1895 Возвращает !UWorld::IsPartitionedWorld(GetWorld())
```

<a id="sym-1053500"></a>

## SLevelViewport::BindDropCommands

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1956 · function

```
void SLevelViewport::BindDropCommands(FUICommandList & OutCommandList)
```

AST · строки 1956–1961

```
1958 Вызывает OutCommandList.MapAction( FLevelViewportCommands::Get().ApplyMaterialToActor, FExecuteAction::CreateSP( this, &SLevelViewport::OnApplyMaterialToViewportTarget ) )
```

<a id="sym-1053501"></a>

## SLevelViewport::BindStatCommand

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1964 · function

```
void SLevelViewport::BindStatCommand(const TSharedPtr<FUICommandInfo> InMenuItem,const FString & InCommandName)
```

AST · строки 1964–1971

```
1966 Вызывает CommandList->MapAction( InMenuItem, FExecuteAction::CreateSP(this, &SLevelViewport::ToggleStatCommand, InCommandName), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SLevelViewport::IsStatCommandVisible, InCommandName))
```

<a id="sym-1053502"></a>

## SLevelViewport::BindPIECommands

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 1973 · function

```
void SLevelViewport::BindPIECommands(FUICommandList & OutCommandList)
```

AST · строки 1973–2057

```
1975 Вызывает OutCommandList.MapAction( FLevelViewportCommands::Get().ToggleViewportToolbar, FExecuteAction::CreateSP( this, &SLevelViewport::ToggleViewportToolbarVisibility ), FCanExecuteAction(), FIsActionChecked::CreateSP( this, &SLevelViewport::IsViewportToolbarVisible ) )
1982 Вызывает OutCommandList.MapAction(FLevelViewportCommands::Get().UseDefaultShowFlags, FExecuteAction::CreateSP(this, &SLevelViewport::ResetPIEShowFlags) )
1986 Перебор — for (const FShowFlagMenuCommands::FShowFlagCommand& FlagCommand : FShowFlagMenuCommands::Get().GetCommands())
1988   Вызывает OutCommandList.MapAction(FlagCommand.ShowMenuItem, FExecuteAction::CreateSP(this, &SLevelViewport::TogglePIEShowFlag, FlagCommand.FlagIndex), FCanExecuteAction::CreateStatic(&FEngineShowFlags::IsForceFlagSet, static_cast<uint32>(FlagCommand.FlagIndex)), FIsActionChecked::CreateSP(this, &SLevelViewport::IsPIEShowFlagEnabled, FlagCommand.FlagIndex) )
1995 Объявляет — const FEditorViewportCommands& Commands = FEditorViewportCommands::Get();
1997 Операция — #define MAP_VIEWMODE_ACTION( ViewModeCommand, ViewModeID ) \ OutCommandList.MapAction( \ ViewModeCommand, \ FExecuteAction::CreateSP( this, &SLevelViewport::SetPIEViewMode, ViewModeID ), \ FCanExecuteAction(), \ FIsActionChecked::CreateSP( this, &SLevelViewport::IsPIEViewModeEnabled, ViewModeID ) )
2005 Вызывает MAP_VIEWMODE_ACTION( Commands.WireframeMode, VMI_BrushWireframe )
2006 Вызывает MAP_VIEWMODE_ACTION( Commands.UnlitMode, VMI_Unlit )
2007 Вызывает MAP_VIEWMODE_ACTION( Commands.LitMode, VMI_Lit )
2008 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MAP_VIEWMODE_ACTION( Commands.LitWireframeMode, VMI_Lit_Wireframe);
2010 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2018 Вызывает MAP_VIEWMODE_ACTION( Commands.DetailLightingMode, VMI_Lit_DetailLighting )
2019 Вызывает MAP_VIEWMODE_ACTION( Commands.LightingOnlyMode, VMI_LightingOnly )
2020 Вызывает MAP_VIEWMODE_ACTION( Commands.LightComplexityMode, VMI_LightComplexity )
2021 Вызывает MAP_VIEWMODE_ACTION( Commands.ShaderComplexityMode, VMI_ShaderComplexity )
2022 Вызывает MAP_VIEWMODE_ACTION( Commands.QuadOverdrawMode, VMI_QuadOverdraw)
2023 Вызывает MAP_VIEWMODE_ACTION( Commands.ShaderComplexityWithQuadOverdrawMode, VMI_ShaderComplexityWithQuadOverdraw )
2024 Вызывает MAP_VIEWMODE_ACTION( Commands.TexStreamAccPrimitiveDistanceMode, VMI_PrimitiveDistanceAccuracy )
2025 Вызывает MAP_VIEWMODE_ACTION( Commands.TexStreamAccMeshUVDensityMode, VMI_MeshUVDensityAccuracy)
2026 Вызывает MAP_VIEWMODE_ACTION( Commands.TexStreamAccMaterialTextureScaleMode, VMI_MaterialTextureScaleAccuracy )
2027 Вызывает MAP_VIEWMODE_ACTION( Commands.RequiredTextureResolutionMode, VMI_RequiredTextureResolution)
2028 Вызывает MAP_VIEWMODE_ACTION( Commands.StationaryLightOverlapMode, VMI_StationaryLightOverlap )
2030 Если (IsStaticLightingAllowed())
2032   Вызывает MAP_VIEWMODE_ACTION(Commands.LightmapDensityMode, VMI_LightmapDensity)
2035 Вызывает MAP_VIEWMODE_ACTION( Commands.ReflectionOverrideMode, VMI_ReflectionOverride )
2036 Вызывает MAP_VIEWMODE_ACTION( Commands.GroupLODColorationMode, VMI_GroupLODColoration)
2037 Вызывает MAP_VIEWMODE_ACTION( Commands.LODColorationMode, VMI_LODColoration )
2038 Вызывает MAP_VIEWMODE_ACTION( Commands.HLODColorationMode, VMI_HLODColoration)
2039 Вызывает MAP_VIEWMODE_ACTION( Commands.GroupStreamingDeficitMode, VMI_StreamingTextureDeficit)
2040 Вызывает MAP_VIEWMODE_ACTION( Commands.StreamingTextureDeficitMode, VMI_StreamingTextureDeficit)
2041 Вызывает MAP_VIEWMODE_ACTION( Commands.StreamingTextureResidencyMode, VMI_StreamingTextureResidency)
2042 Вызывает MAP_VIEWMODE_ACTION( Commands.StreamingMeshLODDeficitMode, VMI_StreamingMeshLODDeficit)
2043 Вызывает MAP_VIEWMODE_ACTION( Commands.StreamingMeshLODResidencyMode, VMI_StreamingMeshLODResidency)
2044 Вызывает MAP_VIEWMODE_ACTION( Commands.VisualizeBufferMode, VMI_VisualizeBuffer )
2045 Вызывает MAP_VIEWMODE_ACTION( Commands.VisualizeNaniteMode, VMI_VisualizeNanite )
2046 Вызывает MAP_VIEWMODE_ACTION( Commands.VisualizeLumenMode, VMI_VisualizeLumen )
2047 Вызывает MAP_VIEWMODE_ACTION( Commands.VisualizeMegaLightsMode, VMI_VisualizeMegaLights )
2048 Вызывает MAP_VIEWMODE_ACTION( Commands.VisualizeSubstrateMode, VMI_VisualizeSubstrate)
2049 Вызывает MAP_VIEWMODE_ACTION( Commands.VisualizeGroomMode, VMI_VisualizeGroom)
2050 Вызывает MAP_VIEWMODE_ACTION( Commands.VisualizeVirtualShadowMapMode, VMI_VisualizeVirtualShadowMap )
2051 Вызывает MAP_VIEWMODE_ACTION( Commands.VisualizeVirtualTextureMode, VMI_VisualizeVirtualTexture)
2052 Вызывает MAP_VIEWMODE_ACTION( Commands.CollisionPawn, VMI_CollisionPawn)
2053 Вызывает MAP_VIEWMODE_ACTION( Commands.CollisionVisibility, VMI_CollisionVisibility)
2055 Вызывает MAP_VIEWMODE_ACTION( Commands.VisualizeLWCComplexity, VMI_LWCComplexity)
```

<a id="sym-1053503"></a>

## SLevelViewport::ResetPIEShowFlags

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2059 · function

```
void SLevelViewport::ResetPIEShowFlags()
```

AST · строки 2059–2066

```
2061 Если (UGameViewportClient* GameClient = GetPlayClient())
2063   Записывает в GameClient->EngineShowFlags значение FEngineShowFlags(EShowFlagInitMode::ESFIM_Game)
2064   Вызывает RefreshPIEViewport()
```

<a id="sym-1053504"></a>

## SLevelViewport::TogglePIEShowFlag

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2068 · function

```
void SLevelViewport::TogglePIEShowFlag(FEngineShowFlags::EShowFlag Flag)
```

AST · строки 2068–2075

```
2070 Если (UGameViewportClient* GameClient = GetPlayClient())
2072   Вызывает GameClient->GetEngineShowFlags()->SetSingleFlag(Flag, !GameClient->EngineShowFlags.GetSingleFlag(Flag))
2073   Вызывает RefreshPIEViewport()
```

<a id="sym-1053505"></a>

## SLevelViewport::IsPIEShowFlagEnabled

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2077 · function

```
bool SLevelViewport::IsPIEShowFlagEnabled(FEngineShowFlags::EShowFlag Flag) const
```

AST · строки 2077–2084

```
2079 Если (UGameViewportClient* GameClient = GetPlayClient())
2081   Возвращает GameClient->GetEngineShowFlags()->GetSingleFlag(Flag)
2083 Возвращает false
```

<a id="sym-1053506"></a>

## SLevelViewport::SetPIEViewMode

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2086 · function

```
void SLevelViewport::SetPIEViewMode(EViewModeIndex ViewMode)
```

AST · строки 2086–2093

```
2088 Если (UGameViewportClient* GameClient = GetPlayClient())
2090   Вызывает GameClient->SetViewMode(ViewMode)
2091   Вызывает RefreshPIEViewport()
```

<a id="sym-1053507"></a>

## SLevelViewport::IsPIEViewModeEnabled

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2095 · function

```
bool SLevelViewport::IsPIEViewModeEnabled(EViewModeIndex ViewMode) const
```

AST · строки 2095–2102

```
2097 Если (UGameViewportClient* GameClient = GetPlayClient())
2099   Возвращает GameClient->ViewModeIndex == ViewMode
2101 Возвращает false
```

<a id="sym-1053508"></a>

## SLevelViewport::RefreshPIEViewport

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2104 · function

```
void SLevelViewport::RefreshPIEViewport()
```

AST · строки 2104–2119

```
2106 Если (UGameViewportClient* GameClient = GetPlayClient())
2108   Если (UWorld* World = GameClient->GetWorld())
2110     Вызывает FSlateThrottleManager::Get().DisableThrottle(true)
2112     Объявляет — FTimerHandle TimerHandle;
2113     Вызывает World->GetTimerManager().SetTimer(TimerHandle, [] { FSlateThrottleManager::Get().DisableThrottle(false); }, 0.1f, false)
```

<a id="sym-1053509"></a>

## SLevelViewport::RefreshPIEViewport::__anon7d32f0cf1102

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2114 · function

```
SLevelViewport::RefreshPIEViewport::__anon7d32f0cf1102
```

Лямбда AST · строки 2114–2116

```
2113 Захват лямбды — []
2115 Вызывает FSlateThrottleManager::Get().DisableThrottle(false)
```

<a id="sym-1053510"></a>

## SLevelViewport::OnPIEViewportInputOverride

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2127 · function

```
bool SLevelViewport::OnPIEViewportInputOverride(FInputKeyEventArgs & Input)
```

AST · строки 2127–2159

```
2129 Если (CVarLevelEditorPIEInputOverride.GetValueOnGameThread() == 0)
2131   Возвращает false
2134 Если (Input.Event != IE_Pressed)
2136   Возвращает false
2139 Объявляет — FModifierKeysState Modifiers = FSlateApplication::Get().GetModifierKeys();
2140 Объявляет — FInputChord CheckChord(Input.Key, EModifierKey::FromBools( Modifiers.IsControlDown(), Modifiers.IsAltDown(), Modifiers.IsShiftDown(), Modifiers.IsCommandDown() ));
2149 Объявляет — const TSharedPtr<FUICommandInfo>& Command = FLevelViewportCommands::Get().ToggleViewportToolbar;
2150 Если (Command->HasActiveChord(CheckChord))
2152   Если (const FUIAction* Action = PIECommands->GetActionForCommand(Command))
2154     Возвращает Action->Execute()
2158 Возвращает false
```

<a id="sym-1053511"></a>

## SLevelViewport::OnGetViewportBorderBrush

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2161 · function

```
const FSlateBrush * SLevelViewport::OnGetViewportBorderBrush() const
```

AST · строки 2161–2199

```
2163 Объявляет — const FSlateBrush* BorderBrush = nullptr;
2164 Если ( FSlateApplication::Get().IsNormalExecution() )
2167   Если ( ViewTransitionAnim.IsPlaying() )
2169     Выбор ветви — switch( ViewTransitionType )
2171       Ветка EViewTransition::FadingIn
2172         Записывает в BorderBrush значение BlackBackground
2173         Выходит из ближайшего цикла или switch — break;
2175       Ветка EViewTransition::StartingPlayInEditor
2176         Записывает в BorderBrush значение StartingPlayInEditorBorder
2177         Выходит из ближайшего цикла или switch — break;
2179       Ветка EViewTransition::StartingSimulate
2180         Записывает в BorderBrush значение StartingSimulateBorder
2181         Выходит из ближайшего цикла или switch — break;
2183       Ветка EViewTransition::ReturningToEditor
2184         Записывает в BorderBrush значение ReturningToEditorBorder
2185         Выходит из ближайшего цикла или switch — break;
2188   Иначе
2188     Если (!IsMaximized())
2190       Записывает в BorderBrush значение NonMaximizedBorder
2193 Иначе
2195   Записывает в BorderBrush значение DebuggingBorder
2198 Возвращает BorderBrush
```

<a id="sym-1053512"></a>

## SLevelViewport::OnGetFocusedViewportIndicatorVisibility

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2201 · function

```
EVisibility SLevelViewport::OnGetFocusedViewportIndicatorVisibility() const
```

AST · строки 2201–2218

```
2203 Объявляет — EVisibility BaseVisibility = OnGetViewportContentVisibility();
2204 Если (BaseVisibility != EVisibility::Collapsed)
2207   Если (LevelViewportClient.IsValid() && LevelViewportClient.Get() == GCurrentLevelEditingViewportClient && !IsImmersive())
2209     Возвращает EVisibility::HitTestInvisible
2211   Иначе
2213     Возвращает EVisibility::Collapsed
2217 Возвращает BaseVisibility
```

<a id="sym-1053513"></a>

## SLevelViewport::OnGetViewportBorderColorAndOpacity

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2220 · function

```
FSlateColor SLevelViewport::OnGetViewportBorderColorAndOpacity() const
```

AST · строки 2220–2231

```
2222 Объявляет — FLinearColor ViewportBorderColorAndOpacity = FLinearColor::White;
2223 Если ( FSlateApplication::Get().IsNormalExecution() )
2225   Если ( ViewTransitionAnim.IsPlaying() )
2227     Записывает в ViewportBorderColorAndOpacity значение FLinearColor( 1.0f, 1.0f, 1.0f, 1.0f - ViewTransitionAnim.GetLerp() )
2230 Возвращает ViewportBorderColorAndOpacity
```

<a id="sym-1053514"></a>

## SLevelViewport::OnGetViewportContentVisibility

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2233 · function

```
EVisibility SLevelViewport::OnGetViewportContentVisibility() const
```

AST · строки 2233–2244

```
2237 Объявляет — EVisibility BaseVisibility = SEditorViewport::OnGetViewportContentVisibility();
2238 Если (BaseVisibility != EVisibility::Visible)
2240   Возвращает BaseVisibility
2243 Возвращает ( ( IsPlayInEditorViewportActive() && IsImmersive() ) || GEngine->IsStereoscopic3D( ActiveViewport.Get() ) ) ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1053515"></a>

## SLevelViewport::GetToolBarVisibility

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2246 · function

```
EVisibility SLevelViewport::GetToolBarVisibility() const
```

AST · строки 2246–2255

```
2248 Если (GEngine->IsStereoscopic3D(ActiveViewport.Get()))
2251   Возвращает EVisibility::Collapsed
2254 Возвращает IsViewportToolbarVisible() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1053516"></a>

## SLevelViewport::GetMaximizeToggleVisibility

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2257 · function

```
EVisibility SLevelViewport::GetMaximizeToggleVisibility() const
```

AST · строки 2257–2270

```
2259 Объявляет — bool bIsMaximizeSupported = false;
2260 Объявляет — bool bShowMaximizeToggle = false;
2261 Объявляет — TSharedPtr<FLevelViewportLayout> LayoutPinned = ParentLayout.Pin();
2262 Если (LayoutPinned.IsValid())
2264   Записывает в bIsMaximizeSupported значение LayoutPinned->IsMaximizeSupported()
2265   Записывает в bShowMaximizeToggle значение !LayoutPinned->IsTransitioning()
2269 Возвращает (!bIsMaximizeSupported || IsImmersive()) ? EVisibility::Collapsed : (bShowMaximizeToggle ? EVisibility::Visible : EVisibility::Hidden)
```

<a id="sym-1053517"></a>

## SLevelViewport::GetCloseImmersiveButtonVisibility

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2272 · function

```
EVisibility SLevelViewport::GetCloseImmersiveButtonVisibility() const
```

AST · строки 2272–2276

```
2275 Возвращает IsImmersive() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1053518"></a>

## SLevelViewport::GetTransformToolbarVisibility

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2278 · function

```
EVisibility SLevelViewport::GetTransformToolbarVisibility() const
```

AST · строки 2278–2287

```
2280 Если (IsActiveLevelViewport())
2283   Возвращает EVisibility::Visible
2286 Возвращает EVisibility::Hidden
```

<a id="sym-1053519"></a>

## SLevelViewport::IsMaximized

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2289 · function

```
bool SLevelViewport::IsMaximized() const
```

AST · строки 2289–2298

```
2291 Если ( ParentLayout.IsValid() && !ConfigKey.IsNone())
2293   Возвращает ParentLayout.Pin()->IsViewportMaximized( ConfigKey )
2297 Возвращает true
```

<a id="sym-1053520"></a>

## SLevelViewport::CanMaximize

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2300 · function

```
bool SLevelViewport::CanMaximize() const
```

AST · строки 2300–2307

```
2302 Если (TSharedPtr<FLevelViewportLayout> PinnedParentLayout = ParentLayout.Pin())
2304   Возвращает PinnedParentLayout->IsMaximizeSupported()
2306 Возвращает false
```

<a id="sym-1053521"></a>

## SLevelViewport::MakeEditorViewportClient

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2309 · function

```
TSharedRef<FEditorViewportClient> SLevelViewport::MakeEditorViewportClient()
```

Возвращает результат LevelViewportClient.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2309–2312

```
2311 Возвращает LevelViewportClient.ToSharedRef()
```

<a id="sym-1053522"></a>

## SLevelViewport::RegisterViewportToolbar

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2314 · function

```
FName SLevelViewport::RegisterViewportToolbar() const
```

AST с фрагментами · строки 2314–2486

```
2316 Объявляет — const FName ViewportToolbarName = "LevelEditor.ViewportToolbar";
2318 Если (!UToolMenus::Get()->IsMenuRegistered(ViewportToolbarName))
2320   Объявляет — UToolMenu* const ViewportToolbarMenu = UToolMenus::Get()->RegisterMenu( ViewportToolbarName, NAME_None /* parent */, EMultiBoxType::SlimHorizontalToolBar );
2324   Записывает в ViewportToolbarMenu->StyleName значение "ViewportToolbar"
2325   Записывает в ViewportToolbarMenu->bSeparateSections значение false
2329   Объявляет — FToolMenuSection& LeftSection = ViewportToolbarMenu->AddSection("Left");
2331   Вызывает LeftSection.AddEntry(UE::UnrealEd::CreateTransformsSubmenu())
2332   Вызывает UE::LevelEditor::ExtendTransformSubmenu("LevelEditor.ViewportToolbar.Transform")
2334   Вызывает LeftSection.AddEntry(UE::UnrealEd::CreateSnappingSubmenu())
2335   Вызывает UE::LevelEditor::ExtendSnappingSubmenu("LevelEditor.ViewportToolbar.Snapping")
2340   Объявляет — FToolMenuSection& RightSection = ViewportToolbarMenu->AddSection("Right");
2341   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
2347   Объявляет — const FName ParentSubmenuName = "LevelEditor.LevelViewportToolBar.Camera";
2350   Если (!UToolMenus::Get()->IsMenuRegistered(ParentSubmenuName))
2352     Вызывает UToolMenus::Get()->RegisterMenu(ParentSubmenuName)
2357   Объявляет — const FName SubmenuName = UToolMenus::JoinMenuPaths(ViewportToolbarName, "Camera");
2360   Вызывает UToolMenus::Get()->RegisterMenu(SubmenuName, ParentSubmenuName)
2363   Вызывает RightSection.AddEntry(UE::LevelEditor::CreateToolbarCameraSubmenu())
2364   Вызывает UE::LevelEditor::ExtendCameraSubmenu(SubmenuName)
2372   Если (!UToolMenus::Get()->IsMenuRegistered("UnrealEd.ViewportToolbar.View"))
2374     Вызывает UToolMenus::Get()->RegisterMenu("UnrealEd.ViewportToolbar.View")
2378   Если (!UToolMenus::Get()->IsMenuRegistered("LevelEditor.LevelViewportToolbar.View"))
2380     Вызывает UToolMenus::Get()->RegisterMenu( "LevelEditor.LevelViewportToolbar.View", "UnrealEd.ViewportToolbar.View" )
2386   Вызывает UToolMenus::Get()->RegisterMenu( "LevelEditor.ViewportToolbar.ViewModes", "LevelEditor.LevelViewportToolbar.View" )
2392   Вызывает UE::LevelEditor::ExtendViewModesSubmenu("LevelEditor.ViewportToolbar.ViewModes")
2396   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateViewModesSubmenu())
2400   Вызывает RightSection.AddEntry(UE::LevelEditor::CreateDynamicChannelsSubmenu())
2407   Если (!UToolMenus::Get()->IsMenuRegistered("LevelEditor.LevelViewportToolbar.Show"))
2409     Вызывает UToolMenus::Get()->RegisterMenu("LevelEditor.LevelViewportToolbar.Show")
2411   Вызывает UToolMenus::Get()->RegisterMenu( "LevelEditor.ViewportToolbar.Show", "LevelEditor.LevelViewportToolbar.Show" )
2416   Вызывает RightSection.AddEntry(UE::LevelEditor::CreateShowSubmenu())
2419   Вызывает RightSection.AddEntry(UE::LevelEditor::CreatePerformanceAndScalabilitySubmenu())
2420   Вызывает RightSection.AddEntry(UE::LevelEditor::CreateSettingsSubmenu())
2430   Записывает в ViewportToolbarMenu->AddSection("Transform").Alignment значение EToolMenuSectionAlign::Last
2431   Записывает в ViewportToolbarMenu->AddSection("LocationGridSnap").Alignment значение EToolMenuSectionAlign::Last
2432   Записывает в ViewportToolbarMenu->AddSection("RotationGridSnap").Alignment значение EToolMenuSectionAlign::Last
2433   Записывает в ViewportToolbarMenu->AddSection("Layer2DSnap").Alignment значение EToolMenuSectionAlign::Last
2434   Записывает в ViewportToolbarMenu->AddSection("ScaleGridSnap").Alignment значение EToolMenuSectionAlign::Last
2435   Записывает в ViewportToolbarMenu->AddSection("CameraSpeed").Alignment значение EToolMenuSectionAlign::Last
2438   Объявляет — FToolMenuSection& FallbackSection = ViewportToolbarMenu->AddSection("Fallback");
2439   Записывает в FallbackSection.Alignment значение EToolMenuSectionAlign::Last
2441   Вызывает FallbackSection.AddDynamicEntry("FallbackExtensionPanels", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { ULegacyLevelViewportToolbarContext* Context = Section.FindContext<ULegacyLevelViewportToolbarContext>(); if (!Context || !Context->LevelViewport.IsValid() || !Context->LevelViewportToolBarWidget.IsValid()) { return; } UViewportToolBarContext* ExtensionContext = NewObject<UViewportToolBarContext>(); ExtensionContext->Viewport = Context->LevelViewport; PRAGMA_DISABLE_DEPRECATION_WARNINGS ExtensionContext->ViewportToolBar = Context->LevelViewportToolBarWidget; PRAGMA_ENABLE_DEPRECATION_WARNINGS auto MakeExtensionPanel = [ExtensionContext, &Section](FName ExtensionId) { FToolMenuEntry& Entry = Section.AddEntry(FToolMenuEntry::InitWidget( ExtensionId, SNew(SExtensionPanel) .ExtensionPanelID(ExtensionId) .ExtensionContext(ExtensionContext), FText::GetEmpty(), true, false, true )); Entry.ToolBarData.ResizeParams.VisibleInOverflow = false; }; MakeExtensionPanel("LevelViewportToolBar.LeftExtension"); MakeExtensionPanel("LevelViewportToolBar.MiddleExtension"); MakeExtensionPanel("LevelViewportToolBar.RightExtension"); MakeExtensionPanel("LevelViewportToolBar.RightmostExtension"); }))
2479   Объявляет — FToolMenuSection& SizingSection = ViewportToolbarMenu->AddSection("ViewportSizing");
2480   Записывает в SizingSection.Alignment значение EToolMenuSectionAlign::Last
2481   Вызывает SizingSection.AddEntry(UE::LevelEditor::CreateViewportSizingSubmenu())
2485 Возвращает ViewportToolbarName
```

<a id="sym-1053523"></a>

## SLevelViewport::RegisterViewportToolbar::__anon7d32f0cf1202

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2442 · function

```
SLevelViewport::RegisterViewportToolbar::__anon7d32f0cf1202(FToolMenuSection& Section)
```

Лямбда AST с фрагментами · строки 2442–2473

```
2441 Захват лямбды — []
2443 Объявляет — ULegacyLevelViewportToolbarContext* Context = Section.FindContext<ULegacyLevelViewportToolbarContext>();
2444 Если (!Context || !Context->LevelViewport.IsValid() || !Context->LevelViewportToolBarWidget.IsValid())
2446   Завершает вызов без значения
2449 Объявляет — UViewportToolBarContext* ExtensionContext = NewObject<UViewportToolBarContext>();
2450 Записывает в ExtensionContext->Viewport значение Context->LevelViewport
2451 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ExtensionContext->ViewportToolBar = Context->LevelViewportToolBarWidget;
2453 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS auto MakeExtensionPanel = [ExtensionContext, &Section](FName ExtensionId) { FToolMenuEntry& Entry = Section.AddEntry(FToolMenuEntry::InitWidget( ExtensionId, SNew(SExtensionPanel) .ExtensionPanelID(ExtensionId) .ExtensionContext(ExtensionContext), FText::GetEmpty(), true, false, true )); Entry.ToolBarData.ResizeParams.VisibleInOverflow = false; };
2469 Вызывает MakeExtensionPanel("LevelViewportToolBar.LeftExtension")
2470 Вызывает MakeExtensionPanel("LevelViewportToolBar.MiddleExtension")
2471 Вызывает MakeExtensionPanel("LevelViewportToolBar.RightExtension")
2472 Вызывает MakeExtensionPanel("LevelViewportToolBar.RightmostExtension")
```

<a id="sym-1053524"></a>

## SLevelViewport::RegisterViewportToolbar::__anon7d32f0cf1202::__anon7d32f0cf1302

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2456 · function

```
SLevelViewport::RegisterViewportToolbar::__anon7d32f0cf1202::__anon7d32f0cf1302(FName ExtensionId)
```

Лямбда AST · строки 2456–2467

```
2455 Захват лямбды — [ExtensionContext, &Section]
2457 Объявляет — FToolMenuEntry& Entry = Section.AddEntry(FToolMenuEntry::InitWidget( ExtensionId, SNew(SExtensionPanel) .ExtensionPanelID(ExtensionId) .ExtensionContext(ExtensionContext), FText::GetEmpty(), true, false, true ));
2466 Записывает в Entry.ToolBarData.ResizeParams.VisibleInOverflow значение false
```

<a id="sym-1053525"></a>

## SLevelViewport::BuildViewportToolbar

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2488 · function

```
TSharedPtr<SWidget> SLevelViewport::BuildViewportToolbar()
```

AST с фрагментами · строки 2488–2585

```
2490 Объявляет — FToolMenuContext ViewportToolbarContext;
2492 Вызывает ViewportToolbarContext.AppendCommandList(GetCommandList())
2496 Вызывает ViewportToolbarContext.AddExtender(UE::LevelEditor::GetViewModesLegacyExtenders())
2498 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
2501 Объявляет — TSharedRef<FUICommandList> CommandListRef = GetCommandList().ToSharedRef();
2505 Объявляет — TSharedPtr<FExtender> Extenders = LevelEditorModule.AssembleExtenders( CommandListRef, LevelEditorModule.GetAllLevelViewportShowMenuExtenders() );
2508 Вызывает ViewportToolbarContext.AddExtender(Extenders)
2513 Объявляет — TSharedPtr<FExtender> ViewMenuExtenders = LevelEditorModule.AssembleExtenders( CommandListRef, LevelEditorModule.GetAllLevelEditorToolbarViewMenuExtenders() );
2516 Вызывает ViewportToolbarContext.AddExtender(ViewMenuExtenders)
2521 Объявляет — TSharedPtr<FExtender> ViewMenuExtenders = LevelEditorModule.AssembleExtenders( CommandListRef, LevelEditorModule.GetAllLevelViewportOptionsMenuExtenders() );
2525 Если (ViewMenuExtenders.IsValid())
2527   Вызывает ViewportToolbarContext.AddExtender(ViewMenuExtenders)
2533 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<FExtender> OldToolbarExtenders = LevelEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders();
2536 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (OldToolbarExtenders.IsValid())
2540 Вызывает ViewportToolbarContext.AddExtender(OldToolbarExtenders)
2547 Объявляет — UUnrealEdViewportToolbarContext* const ContextObject = NewObject<UUnrealEdViewportToolbarContext>();
2548 Записывает в ContextObject->Viewport значение SharedThis(this)
2549 Вызывает ViewportToolbarContext.AddObject(ContextObject)
2554 Объявляет — ULevelViewportContext* const ContextObject = NewObject<ULevelViewportContext>();
2555 Записывает в ContextObject->LevelViewport значение SharedThis(this)
2556 Вызывает ViewportToolbarContext.AddObject(ContextObject)
2560 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LevelViewportToolBar = SNew(SLevelViewportToolBar);
2563 Объявляет — ULegacyLevelViewportToolbarContext* const LegacyContext = NewObject<ULegacyLevelViewportToolbarContext>();
2564 Записывает в LegacyContext->LevelViewport значение SharedThis(this)
2565 Записывает в LegacyContext->LevelViewportToolBarWidget значение LevelViewportToolBar
2566 Вызывает ViewportToolbarContext.AddObject(LegacyContext)
2567 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS ExtendToolbarContext(ViewportToolbarContext);
2573 Возвращает SNew(SWidgetSwitcher) .WidgetIndex(this, &SLevelViewport::GetViewportToolbarIndex) .Visibility(this, &SLevelViewport::GetToolBarVisibility) + SWidgetSwitcher::Slot() [ UToolMenus::Get()->GenerateWidget(RegisterViewportToolbar(), ViewportToolbarContext) ] + SWidgetSwitcher::Slot() [ BuildPIEViewportToolbar() ]
```

<a id="sym-1053526"></a>

## SLevelViewport::BuildPIEViewportToolbar

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2587 · function

```
TSharedRef<SWidget> SLevelViewport::BuildPIEViewportToolbar()
```

AST с фрагментами · строки 2587–2703

```
2589 Объявляет — const FName ToolbarName = "LevelEditor.PIEViewportToolbar";
2591 Если (!UToolMenus::Get()->IsMenuRegistered(ToolbarName))
2593   Объявляет — UToolMenu* ToolbarMenu = UToolMenus::Get()->RegisterMenu(ToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
2595   Записывает в ToolbarMenu->StyleName значение "ViewportToolbar"
2596   Записывает в ToolbarMenu->bSeparateSections значение false
2599   Объявляет — FToolMenuSection& LeftSection = ToolbarMenu->AddSection("Left");
2600   Вызывает LeftSection.AddEntry(FToolMenuEntry::InitDynamicEntry( "DynamicPIEDetachHint", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { TSharedPtr<SLevelViewport> Viewport = ULevelViewportContext::GetLevelViewport(Section); if (!Viewport) { return; } Section.AddEntry(FToolMenuEntry::InitWidget( "PIEDetachHint", SNew(SBox) .Padding(FMargin(8.f, 0.f, 0.f, 0.f)) .Visibility_Lambda([WeakViewport = Viewport.ToWeakPtr()] { const ULevelEditorPlaySettings* EditorPlayInSettings = GetDefault<ULevelEditorPlaySettings>(); if (!EditorPlayInSettings->ShowMouseControlLabel) { return EVisibility::Collapsed; } if (TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin()) { return Viewport->GetActiveViewport()->HasMouseCapture() ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) [ Viewport->BuildMouseCaptureWidget() ], FText::GetEmpty() )); }) ))
2638   Объявляет — FToolMenuSection& RightSection = ToolbarMenu->AddSection("Right");
2639   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
2641   Вызывает RightSection.AddEntry(UE::LevelEditor::CreatePIEViewModesSubmenu())
2642   Вызывает RightSection.AddEntry(UE::LevelEditor::CreatePIEShowSubmenu())
2643   Вызывает RightSection.AddEntry(UE::LevelEditor::CreatePIEPerformanceAndScalabilitySubmenu())
2644   Вызывает RightSection.AddEntry(UE::LevelEditor::CreatePIESettingsSubmenu())
2648 Объявляет — FToolMenuContext ToolbarContext;
2650 Вызывает ToolbarContext.AppendCommandList(PIECommands)
2651 Вызывает ToolbarContext.AppendCommandList(GetCommandList())
2655 Объявляет — UUnrealEdViewportToolbarContext* const ContextObject = NewObject<UUnrealEdViewportToolbarContext>();
2656 Записывает в ContextObject->Viewport значение SharedThis(this)
2657 Вызывает ToolbarContext.AddObject(ContextObject)
2659 Вызывает ContextObject->ExcludedShowMenuFlags.Append({ FEngineShowFlags::SF_Cameras, FEngineShowFlags::SF_CameraFrustums, FEngineShowFlags::SF_Grid })
2665 Вызывает ContextObject->IsViewModeSupported.BindLambda([](EViewModeIndex ViewMode) { switch (ViewMode) { PRAGMA_DISABLE_DEPRECATION_WARNINGS case VMI_Lit_Wireframe: PRAGMA_ENABLE_DEPRECATION_WARNINGS case VMI_Clay: case VMI_Zebra: case VMI_FrontBackFace: case VMI_RandomColor: return false; default: return true; } })
2682 Вызывает ContextObject->DoesViewModeMenuShowSection.BindLambda([](UE::UnrealEd::EHidableViewModeMenuSections InMenuSection) { switch (InMenuSection) { case UE::UnrealEd::EHidableViewModeMenuSections::GPUSkinCache: return false; default: return true; } })
2696 Объявляет — ULevelViewportContext* const ContextObject = NewObject<ULevelViewportContext>();
2697 Записывает в ContextObject->LevelViewport значение SharedThis(this)
2698 Вызывает ToolbarContext.AddObject(ContextObject)
2702 Возвращает UToolMenus::Get()->GenerateWidget(ToolbarName, ToolbarContext)
```

<a id="sym-1053527"></a>

## SLevelViewport::BuildPIEViewportToolbar::__anon7d32f0cf1402

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2603 · function

```
SLevelViewport::BuildPIEViewportToolbar::__anon7d32f0cf1402(FToolMenuSection& Section)
```

Лямбда AST · строки 2603–2633

```
2602 Захват лямбды — []
2604 Объявляет — TSharedPtr<SLevelViewport> Viewport = ULevelViewportContext::GetLevelViewport(Section);
2605 Если (!Viewport)
2607   Завершает вызов без значения
2610 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget( "PIEDetachHint", SNew(SBox) .Padding(FMargin(8.f, 0.f, 0.f, 0.f)) .Visibility_Lambda([WeakViewport = Viewport.ToWeakPtr()] { const ULevelEditorPlaySettings* EditorPlayInSettings = GetDefault<ULevelEditorPlaySettings>(); if (!EditorPlayInSettings->ShowMouseControlLabel) { return EVisibility::Collapsed; } if (TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin()) { return Viewport->GetActiveViewport()->HasMouseCapture() ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) [ Viewport->BuildMouseCaptureWidget() ], FText::GetEmpty() ))
```

<a id="sym-1053528"></a>

## SLevelViewport::BuildPIEViewportToolbar::__anon7d32f0cf1402::__anon7d32f0cf1502

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2615 · function

```
SLevelViewport::BuildPIEViewportToolbar::__anon7d32f0cf1402::__anon7d32f0cf1502
```

Лямбда AST · строки 2615–2627

```
2614 Захват лямбды — [WeakViewport = Viewport.ToWeakPtr()]
2616 Объявляет — const ULevelEditorPlaySettings* EditorPlayInSettings = GetDefault<ULevelEditorPlaySettings>();
2617 Если (!EditorPlayInSettings->ShowMouseControlLabel)
2619   Возвращает EVisibility::Collapsed
2622 Если (TSharedPtr<SLevelViewport> Viewport = WeakViewport.Pin())
2624   Возвращает Viewport->GetActiveViewport()->HasMouseCapture() ? EVisibility::Visible : EVisibility::Collapsed
2626 Возвращает EVisibility::Collapsed
```

<a id="sym-1053529"></a>

## SLevelViewport::BuildPIEViewportToolbar::__anon7d32f0cf1602

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2666 · function

```
SLevelViewport::BuildPIEViewportToolbar::__anon7d32f0cf1602(EViewModeIndex ViewMode)
```

Лямбда AST с фрагментами · строки 2666–2680

```
2665 Захват лямбды — []
2667 Выбор ветви — switch (ViewMode)
2669   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS case VMI_Lit_Wireframe: PRAGMA_ENABLE_DEPRECATION_WARNINGS case VMI_Clay: case VMI_Zebra: case VMI_FrontBackFace: case VMI_RandomColor: return false;
2677   Ветка default
2678     Возвращает true
```

<a id="sym-1053530"></a>

## SLevelViewport::BuildPIEViewportToolbar::__anon7d32f0cf1702

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2683 · function

```
SLevelViewport::BuildPIEViewportToolbar::__anon7d32f0cf1702(UE::UnrealEd::EHidableViewModeMenuSections InMenuSection)
```

Лямбда AST · строки 2683–2691

```
2682 Захват лямбды — []
2684 Выбор ветви — switch (InMenuSection)
2686   Ветка UE::UnrealEd::EHidableViewModeMenuSections::GPUSkinCache
2687     Возвращает false
2688   Ветка default
2689     Возвращает true
```

<a id="sym-1053531"></a>

## SLevelViewport::OnUndo

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2705 · function

```
void SLevelViewport::OnUndo()
```

AST · строки 2705–2708

```
2707 Вызывает GUnrealEd->Exec( GetWorld(), TEXT("TRANSACTION UNDO") )
```

<a id="sym-1053532"></a>

## SLevelViewport::OnRedo

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2710 · function

```
void SLevelViewport::OnRedo()
```

AST · строки 2710–2713

```
2712 Вызывает GUnrealEd->Exec( GetWorld(), TEXT("TRANSACTION REDO") )
```

<a id="sym-1053533"></a>

## SLevelViewport::CanExecuteUndo

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2715 · function

```
bool SLevelViewport::CanExecuteUndo() const
```

AST · строки 2715–2718

```
2717 Возвращает GUnrealEd->Trans->CanUndo() && FSlateApplication::Get().IsNormalExecution()
```

<a id="sym-1053534"></a>

## SLevelViewport::CanExecuteRedo

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2720 · function

```
bool SLevelViewport::CanExecuteRedo() const
```

AST · строки 2720–2723

```
2722 Возвращает GUnrealEd->Trans->CanRedo() && FSlateApplication::Get().IsNormalExecution()
```

<a id="sym-1053535"></a>

## SLevelViewport::GetViewportToolbarIndex

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2725 · function

```
int32 SLevelViewport::GetViewportToolbarIndex() const
```

AST · строки 2725–2728

```
2727 Возвращает IsPlayInEditorViewportActive() ? 1 : 0
```

<a id="sym-1053536"></a>

## SLevelViewport::OnAdvancedSettings

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2730 · function

```
void SLevelViewport::OnAdvancedSettings()
```

AST · строки 2730–2733

```
2732 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "LevelEditor", "Viewport")
```

<a id="sym-1053537"></a>

## SLevelViewport::OnPlaySettings

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2735 · function

```
void SLevelViewport::OnPlaySettings()
```

AST · строки 2735–2738

```
2737 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Editor", "LevelEditor", "PlayIn")
```

<a id="sym-1053538"></a>

## SLevelViewport::OnToggleImmersive

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2740 · function

```
void SLevelViewport::OnToggleImmersive()
```

AST · строки 2740–2747

```
2742 Объявляет — const bool bWantImmersive = !IsImmersive();
2744 Объявляет — constexpr bool bAllowAnimation = true;
2746 Вызывает MakeImmersive(bWantImmersive, bAllowAnimation)
```

<a id="sym-1053539"></a>

## SLevelViewport::OnToggleSidebarTabs

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2749 · function

```
void SLevelViewport::OnToggleSidebarTabs()
```

AST · строки 2749–2753

```
2751 Объявляет — static const TSet<FTabId> Exceptions = { FTabId(TEXT("Sequencer")) };
2752 Вызывает ParentLevelEditor.Pin()->GetTabManager()->ToggleSidebarOpenTabs(Exceptions)
```

<a id="sym-1053540"></a>

## SLevelViewport::IsImmersive

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2755 · function

```
bool SLevelViewport::IsImmersive() const
```

AST · строки 2755–2764

```
2757 Если ( ParentLayout.IsValid() && !ConfigKey.IsNone())
2759   Возвращает ParentLayout.Pin()->IsViewportImmersive( ConfigKey )
2763 Возвращает false
```

<a id="sym-1053541"></a>

## SLevelViewport::OnCreateCameraActor

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2766 · function

```
void SLevelViewport::OnCreateCameraActor(UClass * InClass)
```

AST · строки 2766–2803

```
2769 Объявляет — FViewport* pViewPort = GEditor->GetActiveViewport();
2770 Объявляет — FLevelEditorViewportClient* ViewportClient = nullptr;
2771 Перебор — for( FLevelEditorViewportClient* LevelViewport : GEditor->GetLevelViewportClients())
2773   Если ( LevelViewport->IsPerspective() && LevelViewport->Viewport == pViewPort )
2775     Записывает в ViewportClient значение LevelViewport
2776     Выходит из ближайшего цикла или switch — break;
2780 Если ( ViewportClient == nullptr )
2784   Завершает вызов без значения
2787 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("LevelViewport", "CreateCameraHere", "Create Camera Here"));
2790 Объявляет — ACameraActor* pNewCamera = Cast<ACameraActor>(ViewportClient->GetWorld()->SpawnActor(InClass));
2791 Вызывает pNewCamera->SetActorLocation( ViewportClient->GetViewLocation(), false )
2792 Вызывает pNewCamera->SetActorRotation( ViewportClient->GetViewRotation() )
2793 Вызывает pNewCamera->GetCameraComponent()->SetFieldOfView( ViewportClient->ViewFOV )
2796 Вызывает UE::SLevelViewport::Internal::SelectActor(pNewCamera)
2799 Вызывает ULevel::LevelDirtiedEvent.Broadcast()
2802 Вызывает GEditor->RedrawAllViewports()
```

<a id="sym-1053542"></a>

## SLevelViewport::IsActiveLevelViewport

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2805 · function

```
bool SLevelViewport::IsActiveLevelViewport() const
```

AST · строки 2805–2809

```
2807 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(LevelEditorName);
2808 Возвращает LevelEditorModule.GetFirstActiveViewport().Get() == this
```

<a id="sym-1053543"></a>

## SLevelViewport::IsPerspectiveViewport

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2811 · function

```
bool SLevelViewport::IsPerspectiveViewport() const
```

AST · строки 2811–2820

```
2813 Объявляет — bool bIsPerspective = false;
2814 Объявляет — FViewport* pViewPort = GEditor->GetActiveViewport();
2815 Если ( pViewPort && pViewPort->GetClient()->IsOrtho() == false )
2817   Записывает в bIsPerspective значение true
2819 Возвращает bIsPerspective
```

<a id="sym-1053544"></a>

## SLevelViewport::OnTakeHighResScreenshot

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2822 · function

```
void SLevelViewport::OnTakeHighResScreenshot()
```

AST · строки 2822–2825

```
2824 Записывает в HighResScreenshotDialog значение SHighResScreenshotDialog::OpenDialog(ActiveViewport, CaptureRegionWidget)
```

<a id="sym-1053545"></a>

## SLevelViewport::ToggleGameView

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2827 · function

```
void SLevelViewport::ToggleGameView()
```

AST · строки 2827–2842

```
2829 Объявляет — bool bGameViewEnable = !LevelViewportClient->IsInGameView();
2832 Записывает в LevelViewportClient->bAlwaysShowModeWidgetAfterSelectionChanges значение bGameViewEnable ? false : true
2834 Вызывает LevelViewportClient->SetGameView(bGameViewEnable)
2836 Если (!bGameViewEnable)
2840   Вызывает LevelViewportClient->ShowWidget(true)
```

<a id="sym-1053546"></a>

## SLevelViewport::CanToggleGameView

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2844 · function

```
bool SLevelViewport::CanToggleGameView() const
```

Возвращает результат LevelViewportClient->IsPerspective без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2844–2847

```
2846 Возвращает LevelViewportClient->IsPerspective()
```

<a id="sym-1053547"></a>

## SLevelViewport::IsInGameView

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2849 · function

```
bool SLevelViewport::IsInGameView() const
```

Возвращает результат LevelViewportClient->IsInGameView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2849–2852

```
2851 Возвращает LevelViewportClient->IsInGameView()
```

<a id="sym-1053548"></a>

## SLevelViewport::OnToggleAllVolumeActors

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2854 · function

```
void SLevelViewport::OnToggleAllVolumeActors(bool bVisible)
```

AST · строки 2854–2862

```
2857 Вызывает LevelViewportClient->VolumeActorVisibility.Init( bVisible, LevelViewportClient->VolumeActorVisibility.Num() )
2861 Вызывает GUnrealEd->UpdateVolumeActorVisibility( nullptr, LevelViewportClient.Get() )
```

<a id="sym-1053549"></a>

## SLevelViewport::ToggleShowVolumeClass

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2865 · function

```
void SLevelViewport::ToggleShowVolumeClass(int32 VolumeID)
```

AST · строки 2865–2877

```
2867 Объявляет — TArray< UClass* > VolumeClasses;
2868 Вызывает UUnrealEdEngine::GetSortedVolumeClasses(&VolumeClasses)
2871 Объявляет — UClass *SelectedVolumeClass = VolumeClasses[ VolumeID ];
2873 Записывает в LevelViewportClient->VolumeActorVisibility[ VolumeID ] значение !LevelViewportClient->VolumeActorVisibility[ VolumeID ]
2876 Вызывает GUnrealEd->UpdateVolumeActorVisibility( SelectedVolumeClass, LevelViewportClient.Get() )
```

<a id="sym-1053550"></a>

## SLevelViewport::IsVolumeVisible

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2880 · function

```
bool SLevelViewport::IsVolumeVisible(int32 VolumeID) const
```

AST · строки 2880–2883

```
2882 Возвращает LevelViewportClient->VolumeActorVisibility[ VolumeID ]
```

<a id="sym-1053551"></a>

## SLevelViewport::OnToggleAllLayers

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2886 · function

```
void SLevelViewport::OnToggleAllLayers(bool bVisible)
```

AST · строки 2886–2906

```
2888 Объявляет — ULayersSubsystem* Layers = GEditor->GetEditorSubsystem<ULayersSubsystem>();
2889 Если (bVisible)
2892   Вызывает LevelViewportClient->ViewHiddenLayers.Empty()
2894 Иначе
2897   Объявляет — TArray<FName> AllLayerNames;
2898   Вызывает Layers->AddAllLayerNamesTo(AllLayerNames)
2899   Записывает в LevelViewportClient->ViewHiddenLayers значение AllLayerNames
2903 Вызывает Layers->UpdatePerViewVisibility(LevelViewportClient.Get())
2905 Вызывает LevelViewportClient->Invalidate()
```

<a id="sym-1053552"></a>

## SLevelViewport::ToggleShowLayer

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2909 · function

```
void SLevelViewport::ToggleShowLayer(FName LayerName)
```

AST · строки 2909–2926

```
2911 Объявляет — int32 HiddenIndex = LevelViewportClient->ViewHiddenLayers.Find(LayerName);
2912 Если ( HiddenIndex == INDEX_NONE )
2914   Вызывает LevelViewportClient->ViewHiddenLayers.Add(LayerName)
2916 Иначе
2918   Вызывает LevelViewportClient->ViewHiddenLayers.RemoveAt(HiddenIndex)
2922 Объявляет — ULayersSubsystem* Layers = GEditor->GetEditorSubsystem<ULayersSubsystem>();
2923 Вызывает Layers->UpdatePerViewVisibility(LevelViewportClient.Get(), LayerName)
2925 Вызывает LevelViewportClient->Invalidate()
```

<a id="sym-1053553"></a>

## SLevelViewport::IsLayerVisible

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2929 · function

```
bool SLevelViewport::IsLayerVisible(FName LayerName) const
```

AST · строки 2929–2932

```
2931 Возвращает LevelViewportClient->ViewHiddenLayers.Find(LayerName) == INDEX_NONE
```

<a id="sym-1053554"></a>

## SLevelViewport::ToggleShowFoliageType

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2934 · function

```
void SLevelViewport::ToggleShowFoliageType(TWeakObjectPtr<UFoliageType> InFoliageType)
```

AST · строки 2934–2946

```
2936 Объявляет — UFoliageType* FoliageType = InFoliageType.Get();
2937 Если (FoliageType)
2939   Обновляет FoliageType->HiddenEditorViews операцией ^= с (1ull << LevelViewportClient->ViewIndex)
2941   Вызывает FoliageType->OnHiddenEditorViewMaskChanged(GetWorld())
2944   Вызывает LevelViewportClient->Invalidate()
```

<a id="sym-1053555"></a>

## SLevelViewport::ToggleAllFoliageTypes

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2948 · function

```
void SLevelViewport::ToggleAllFoliageTypes(bool bVisible)
```

AST · строки 2948–2973

```
2950 Объявляет — UWorld* CurrentWorld = GetWorld();
2951 Объявляет — TArray<UFoliageType*> AllFoliageTypes = GEditor->GetFoliageTypesInWorld(CurrentWorld);
2952 Если (AllFoliageTypes.Num())
2954   Объявляет — const uint64 ViewMask = (1ull << LevelViewportClient->ViewIndex);
2956   Перебор — for (UFoliageType* FoliageType : AllFoliageTypes)
2958     Если (bVisible)
2960       Обновляет FoliageType->HiddenEditorViews операцией &= с ~ViewMask
2962     Иначе
2964       Обновляет FoliageType->HiddenEditorViews операцией |= с ViewMask
2967     Вызывает FoliageType->OnHiddenEditorViewMaskChanged(CurrentWorld)
2971   Вызывает LevelViewportClient->Invalidate()
```

<a id="sym-1053556"></a>

## SLevelViewport::IsFoliageTypeVisible

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2975 · function

```
bool SLevelViewport::IsFoliageTypeVisible(TWeakObjectPtr<UFoliageType> InFoliageType) const
```

AST · строки 2975–2983

```
2977 Объявляет — const UFoliageType* FoliageType = InFoliageType.Get();
2978 Если (FoliageType)
2980   Возвращает (FoliageType->HiddenEditorViews & (1ull << LevelViewportClient->ViewIndex)) == 0
2982 Возвращает false
```

<a id="sym-1053557"></a>

## SLevelViewport::GetActiveViewport

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2985 · function

```
FViewport * SLevelViewport::GetActiveViewport()
```

Возвращает результат ActiveViewport.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2985–2988

```
2987 Возвращает ActiveViewport.Get()
```

<a id="sym-1053558"></a>

## SLevelViewport::OnFocusViewportToSelection

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2990 · function

```
void SLevelViewport::OnFocusViewportToSelection()
```

AST · строки 2990–2993

```
2992 Вызывает GUnrealEd->Exec( GetWorld(), TEXT("CAMERA ALIGN ACTIVEVIEWPORTONLY") )
```

<a id="sym-1053559"></a>

## SLevelViewport::OnToggleAllSpriteCategories

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 2996 · function

```
void SLevelViewport::OnToggleAllSpriteCategories(bool bVisible)
```

AST · строки 2996–3000

```
2998 Вызывает LevelViewportClient->SetAllSpriteCategoryVisibility( bVisible )
2999 Вызывает LevelViewportClient->Invalidate()
```

<a id="sym-1053560"></a>

## SLevelViewport::ToggleSpriteCategory

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3003 · function

```
void SLevelViewport::ToggleSpriteCategory(int32 CategoryID)
```

AST · строки 3003–3007

```
3005 Вызывает LevelViewportClient->SetSpriteCategoryVisibility( CategoryID, !LevelViewportClient->GetSpriteCategoryVisibility( CategoryID ) )
3006 Вызывает LevelViewportClient->Invalidate()
```

<a id="sym-1053561"></a>

## SLevelViewport::IsSpriteCategoryVisible

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3010 · function

```
bool SLevelViewport::IsSpriteCategoryVisible(int32 CategoryID) const
```

Возвращает результат LevelViewportClient->GetSpriteCategoryVisibility с аргументами  CategoryID . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3010–3013

```
3012 Возвращает LevelViewportClient->GetSpriteCategoryVisibility( CategoryID )
```

<a id="sym-1053562"></a>

## SLevelViewport::OnToggleAllStatCommands

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3015 · function

```
void SLevelViewport::OnToggleAllStatCommands(bool bVisible)
```

AST · строки 3015–3026

```
3017 Вызывает check(bVisible == 0)
3019 Объявляет — const TArray<FString>* EnabledStats = LevelViewportClient->GetEnabledStats();
3020 Вызывает check(EnabledStats)
3021 Цикл с условием — while (EnabledStats->Num() > 0)
3023   Объявляет — const FString& CommandName = EnabledStats->Last();
3024   Вызывает ToggleStatCommand(CommandName)
```

<a id="sym-1053563"></a>

## SLevelViewport::OnUseDefaultShowFlags

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3028 · function

```
void SLevelViewport::OnUseDefaultShowFlags(bool bUseSavedDefaults)
```

AST · строки 3028–3081

```
3031 Объявляет — const EViewModeIndex CachedViewMode = LevelViewportClient->GetViewMode();
3034 Вызывает LevelViewportClient->SetGameView(false)
3037 Объявляет — FEngineShowFlags EditorShowFlags(ESFIM_Editor);
3038 Объявляет — FEngineShowFlags GameShowFlags(ESFIM_Game);
3040 Если (bUseSavedDefaults && !ConfigKey.IsNone())
3042   Объявляет — FLevelEditorViewportInstanceSettings ViewportInstanceSettings;
3043   Записывает в ViewportInstanceSettings.ViewportType значение LevelViewportClient->ViewportType
3046   Объявляет — FString ConfigKeyAsString = ConfigKey.ToString();
3047   Объявляет — const FLevelEditorViewportInstanceSettings* const ViewportInstanceSettingsPtr = GetDefault<ULevelEditorViewportSettings>()->GetViewportInstanceSettings(ConfigKeyAsString);
3048   Записывает в ViewportInstanceSettings значение ViewportInstanceSettingsPtr ? *ViewportInstanceSettingsPtr : LoadLegacyConfigFromIni(ConfigKeyAsString, ViewportInstanceSettings)
3050   Если (!ViewportInstanceSettings.EditorShowFlagsString.IsEmpty())
3052     Вызывает EditorShowFlags.SetFromString(*ViewportInstanceSettings.EditorShowFlagsString)
3055   Если (!ViewportInstanceSettings.GameShowFlagsString.IsEmpty())
3057     Вызывает GameShowFlags.SetFromString(*ViewportInstanceSettings.GameShowFlagsString)
3062 Записывает в LevelViewportClient->EngineShowFlags значение EditorShowFlags
3064 Вызывает LevelViewportClient->EngineShowFlags.SetSelectionOutline(GetDefault<ULevelEditorViewportSettings>()->bUseSelectionOutline)
3065 Записывает в LevelViewportClient->LastEngineShowFlags значение GameShowFlags
3068 Вызывает ApplyViewMode(CachedViewMode, LevelViewportClient->IsPerspective(), LevelViewportClient->EngineShowFlags)
3069 Вызывает ApplyViewMode(CachedViewMode, LevelViewportClient->IsPerspective(), LevelViewportClient->LastEngineShowFlags)
3072 Если (!bUseSavedDefaults)
3074   Вызывает LevelViewportClient->InitializeVisibilityFlags()
3075   Вызывает GUnrealEd->UpdateVolumeActorVisibility(nullptr, LevelViewportClient.Get())
3076   Объявляет — ULayersSubsystem* Layers = GEditor->GetEditorSubsystem<ULayersSubsystem>();
3077   Вызывает Layers->UpdatePerViewVisibility(LevelViewportClient.Get())
3080 Вызывает LevelViewportClient->Invalidate()
```

<a id="sym-1053564"></a>

## SLevelViewport::SetKeyboardFocusToThisViewport

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3084 · function

```
void SLevelViewport::SetKeyboardFocusToThisViewport()
```

AST · строки 3084–3091

```
3086 Если ( ensure( ViewportWidget.IsValid() ) )
3089   Вызывает FSlateApplication::Get().SetKeyboardFocus( ViewportWidget.ToSharedRef() )
```

<a id="sym-1053565"></a>

## SLevelViewport::SaveConfig

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3094 · function

```
void SLevelViewport::SaveConfig(const FString & ConfigName) const
```

AST · строки 3094–3156

```
3096 Если (GUnrealEd && GetDefault<ULevelEditorViewportSettings>())
3099   Объявляет — FEngineShowFlags& EditorShowFlagsToSave = LevelViewportClient->IsInGameView() ? LevelViewportClient->LastEngineShowFlags : LevelViewportClient->EngineShowFlags;
3100   Объявляет — FEngineShowFlags& GameShowFlagsToSave = LevelViewportClient->IsInGameView() ? LevelViewportClient->EngineShowFlags : LevelViewportClient->LastEngineShowFlags;
3102   Объявляет — FLevelEditorViewportInstanceSettings ViewportInstanceSettings;
3103   Если (const FLevelEditorViewportInstanceSettings* CurrentViewportInstanceSettingsPtr = GetDefault<ULevelEditorViewportSettings>()->GetViewportInstanceSettings(ConfigName))
3105     Записывает в ViewportInstanceSettings значение *CurrentViewportInstanceSettingsPtr
3107   Записывает в ViewportInstanceSettings.ViewportType значение LevelViewportClient->ViewportType
3108   Записывает в ViewportInstanceSettings.PerspViewModeIndex значение LevelViewportClient->GetPerspViewMode()
3109   Записывает в ViewportInstanceSettings.OrthoViewModeIndex значение LevelViewportClient->GetOrthoViewMode()
3110   Записывает в ViewportInstanceSettings.EditorShowFlagsString значение EditorShowFlagsToSave.ToString()
3111   Записывает в ViewportInstanceSettings.GameShowFlagsString значение GameShowFlagsToSave.ToString()
3112   Записывает в ViewportInstanceSettings.BufferVisualizationMode значение LevelViewportClient->CurrentBufferVisualizationMode
3113   Записывает в ViewportInstanceSettings.NaniteVisualizationMode значение LevelViewportClient->CurrentNaniteVisualizationMode
3114   Записывает в ViewportInstanceSettings.LumenVisualizationMode значение LevelViewportClient->CurrentLumenVisualizationMode
3115   Записывает в ViewportInstanceSettings.MegaLightsVisualizationMode значение LevelViewportClient->CurrentMegaLightsVisualizationMode
3116   Записывает в ViewportInstanceSettings.SubstrateVisualizationMode значение LevelViewportClient->CurrentSubstrateVisualizationMode
3117   Записывает в ViewportInstanceSettings.GroomVisualizationMode значение LevelViewportClient->CurrentGroomVisualizationMode
3118   Записывает в ViewportInstanceSettings.VirtualShadowMapVisualizationMode значение LevelViewportClient->CurrentVirtualShadowMapVisualizationMode
3119   Записывает в ViewportInstanceSettings.VirtualTextureVisualizationMode значение LevelViewportClient->CurrentVirtualTextureVisualizationMode
3120   Записывает в ViewportInstanceSettings.RayTracingDebugVisualizationMode значение LevelViewportClient->CurrentRayTracingDebugVisualizationMode
3121   Записывает в ViewportInstanceSettings.GPUSkinCacheVisualizationMode значение LevelViewportClient->CurrentGPUSkinCacheVisualizationMode
3122   Записывает в ViewportInstanceSettings.ColorChannelMask значение (int32)LevelViewportClient->ChannelMaskParams.ColorChannelMask
3123   Записывает в ViewportInstanceSettings.bInvertAlphaChannelMask значение LevelViewportClient->ChannelMaskParams.bInvertAlphaChannelMask
3124   Записывает в ViewportInstanceSettings.bDrawAlphaBlendedCheckerboard значение LevelViewportClient->ChannelMaskParams.bDrawAlphaBlendedCheckerboard
3125   Записывает в ViewportInstanceSettings.ExposureSettings значение LevelViewportClient->ExposureSettings
3126   Записывает в ViewportInstanceSettings.FOVAngle значение LevelViewportClient->FOVAngle
3127   Записывает в ViewportInstanceSettings.bAllowCinematicControl значение LevelViewportClient->AllowsCinematicControl()
3129   Вызывает LevelViewportClient->SaveRealtimeStateToConfig(ViewportInstanceSettings.bIsRealtime)
3131   Записывает в ViewportInstanceSettings.bShowOnScreenStats значение LevelViewportClient->ShouldShowStats()
3132   Записывает в ViewportInstanceSettings.FarViewPlane значение LevelViewportClient->GetFarClipPlaneOverride()
3133   Записывает в ViewportInstanceSettings.bShowFullToolbar значение bShowEditorToolbar
3135   Если (GetDefault<ULevelEditorViewportSettings>()->bSaveEngineStats)
3137     Объявляет — const TArray<FString>* EnabledStats = nullptr;
3141     Если (IsPlayInEditorViewportActive())
3143       Записывает в EnabledStats значение ActiveViewport->GetClient()->GetEnabledStats()
3145     Иначе
3147       Записывает в EnabledStats значение LevelViewportClient->GetEnabledStats()
3150     Вызывает check(EnabledStats)
3151     Записывает в ViewportInstanceSettings.EnabledStats значение *EnabledStats
3153   Вызывает GetMutableDefault<ULevelEditorViewportSettings>()->SetViewportInstanceSettings(ConfigName, ViewportInstanceSettings)
```

<a id="sym-1053566"></a>

## SLevelViewport::LoadLegacyConfigFromIni

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3159 · function

```
FLevelEditorViewportInstanceSettings SLevelViewport::LoadLegacyConfigFromIni(const FString & InConfigKey,const FLevelEditorViewportInstanceSettings & InDefaultSettings)
```

AST · строки 3159–3230

```
3161 Объявляет — FLevelEditorViewportInstanceSettings ViewportInstanceSettings = InDefaultSettings;
3163 Объявляет — const FString& IniSection = FLayoutSaveRestore::GetAdditionalLayoutConfigIni();
3166 Объявляет — int32 ViewportTypeAsInt = ViewportInstanceSettings.ViewportType;
3167 Вызывает GConfig->GetInt(*IniSection, *(InConfigKey + TEXT(".Type")), ViewportTypeAsInt, GEditorPerProjectIni)
3168 Записывает в ViewportInstanceSettings.ViewportType значение (ViewportTypeAsInt == -1 || ViewportTypeAsInt == 255) ? LVT_None : static_cast<ELevelViewportType>(ViewportTypeAsInt)
3170 Если (ViewportInstanceSettings.ViewportType == LVT_None)
3172   Записывает в ViewportInstanceSettings.ViewportType значение LVT_Perspective
3176 Вызывает GConfig->GetString(*IniSection, *(InConfigKey + TEXT(".EditorShowFlags")), ViewportInstanceSettings.EditorShowFlagsString, GEditorPerProjectIni)
3177 Вызывает GConfig->GetString(*IniSection, *(InConfigKey + TEXT(".GameShowFlags")), ViewportInstanceSettings.GameShowFlagsString, GEditorPerProjectIni)
3180 Объявляет — EViewModeIndex LegacyViewModeIndex = VMI_Unknown;
3182 Объявляет — int32 LegacyVMIAsInt = VMI_Unknown;
3183 Вызывает GConfig->GetInt(*IniSection, *(InConfigKey+TEXT(".ViewModeIndex")), LegacyVMIAsInt, GEditorPerProjectIni)
3184 Записывает в LegacyViewModeIndex значение (LegacyVMIAsInt == -1) ? VMI_Unknown : static_cast<EViewModeIndex>(LegacyVMIAsInt)
3187 Если (!GConfig->GetInt(*IniSection, *(InConfigKey+TEXT(".PerspViewModeIndex")), (int32&)ViewportInstanceSettings.PerspViewModeIndex, GEditorPerProjectIni))
3189   Если (ViewportInstanceSettings.ViewportType == LVT_Perspective)
3192     Записывает в ViewportInstanceSettings.PerspViewModeIndex значение (LegacyViewModeIndex == VMI_Unknown) ? FindViewMode(LevelViewportClient->EngineShowFlags) : LegacyViewModeIndex
3194   Иначе
3197     Записывает в ViewportInstanceSettings.PerspViewModeIndex значение VMI_Lit
3201 Если (!GConfig->GetInt(*IniSection, *(InConfigKey+TEXT(".OrthoViewModeIndex")), (int32&)ViewportInstanceSettings.OrthoViewModeIndex, GEditorPerProjectIni))
3204   Записывает в ViewportInstanceSettings.OrthoViewModeIndex значение (ViewportInstanceSettings.ViewportType != LVT_Perspective && LegacyViewModeIndex != VMI_Unknown) ? LegacyViewModeIndex : VMI_Unlit
3208 Объявляет — FString BufferVisualizationModeString;
3209 Если (GConfig->GetString(*IniSection, *(InConfigKey+TEXT(".BufferVisualizationMode")), BufferVisualizationModeString, GEditorPerProjectIni))
3211   Записывает в ViewportInstanceSettings.BufferVisualizationMode значение *BufferVisualizationModeString
3216 Объявляет — FString ExposureSettingsString;
3217 Если (GConfig->GetString(*IniSection, *(InConfigKey + TEXT(".ExposureSettings")), ExposureSettingsString, GEditorPerProjectIni))
3219   Вызывает ViewportInstanceSettings.ExposureSettings.SetFromString(*ExposureSettingsString)
3223 Вызывает GConfig->GetBool(*IniSection, *(InConfigKey + TEXT(".bIsRealtime")), ViewportInstanceSettings.bIsRealtime, GEditorPerProjectIni)
3224 Вызывает GConfig->GetBool(*IniSection, *(InConfigKey + TEXT(".bWantStats")), ViewportInstanceSettings.bShowOnScreenStats, GEditorPerProjectIni)
3225 Вызывает GConfig->GetBool(*IniSection, *(InConfigKey + TEXT(".bWantFPS")), ViewportInstanceSettings.bShowFPS_DEPRECATED, GEditorPerProjectIni)
3226 Вызывает GConfig->GetFloat(*IniSection, *(InConfigKey + TEXT(".FOVAngle")), ViewportInstanceSettings.FOVAngle, GEditorPerProjectIni)
3227 Вызывает GConfig->GetBool(*IniSection, *(InConfigKey + TEXT(".bAllowCinematicControl")), ViewportInstanceSettings.bAllowCinematicControl, GEditorPerProjectIni)
3229 Возвращает ViewportInstanceSettings
```

<a id="sym-1053567"></a>

## SLevelViewport::OnSetBookmark

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3233 · function

```
void SLevelViewport::OnSetBookmark(int32 BookmarkIndex)
```

AST · строки 3233–3236

```
3235 Вызывает IBookmarkTypeTools::Get().CreateOrSetBookmark( BookmarkIndex, LevelViewportClient.Get() )
```

<a id="sym-1053568"></a>

## SLevelViewport::OnJumpToBookmark

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3238 · function

```
void SLevelViewport::OnJumpToBookmark(int32 BookmarkIndex)
```

AST · строки 3238–3241

```
3240 Вызывает IBookmarkTypeTools::Get().JumpToBookmark( BookmarkIndex, TSharedPtr<struct FBookmarkBaseJumpToSettings>(), LevelViewportClient.Get() )
```

<a id="sym-1053569"></a>

## SLevelViewport::OnHasBookmarkSet

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3243 · function

```
bool SLevelViewport::OnHasBookmarkSet(int32 BookmarkIndex)
```

AST · строки 3243–3246

```
3245 Возвращает IBookmarkTypeTools::Get().CheckBookmark(BookmarkIndex, LevelViewportClient.Get())
```

<a id="sym-1053570"></a>

## SLevelViewport::OnClearBookmark

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3248 · function

```
void SLevelViewport::OnClearBookmark(int32 BookmarkIndex)
```

AST · строки 3248–3251

```
3250 Вызывает IBookmarkTypeTools::Get().ClearBookmark(BookmarkIndex, LevelViewportClient.Get())
```

<a id="sym-1053571"></a>

## SLevelViewport::OnClearAllBookmarks

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3253 · function

```
void SLevelViewport::OnClearAllBookmarks()
```

AST · строки 3253–3256

```
3255 Вызывает IBookmarkTypeTools::Get().ClearAllBookmarks(LevelViewportClient.Get())
```

<a id="sym-1053572"></a>

## SLevelViewport::OnCompactBookmarks

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3258 · function

```
void SLevelViewport::OnCompactBookmarks()
```

AST · строки 3258–3261

```
3260 Вызывает IBookmarkTypeTools::Get().CompactBookmarks(LevelViewportClient.Get())
```

<a id="sym-1053573"></a>

## SLevelViewport::OnToggleAllowCinematicPreview

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3263 · function

```
void SLevelViewport::OnToggleAllowCinematicPreview()
```

AST · строки 3263–3270

```
3266 Записывает в LevelViewportClient->ViewFOV значение LevelViewportClient->AllowsCinematicControl() ? LevelViewportClient->ViewFOV : LevelViewportClient->FOVAngle
3268 Вызывает LevelViewportClient->SetAllowCinematicControl( !LevelViewportClient->AllowsCinematicControl() )
3269 Вызывает LevelViewportClient->Invalidate( false )
```

<a id="sym-1053574"></a>

## SLevelViewport::AllowsCinematicPreview

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3272 · function

```
bool SLevelViewport::AllowsCinematicPreview() const
```

Возвращает результат LevelViewportClient->AllowsCinematicControl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3272–3275

```
3274 Возвращает LevelViewportClient->AllowsCinematicControl()
```

<a id="sym-1053575"></a>

## SLevelViewport::OnIncrementPositionGridSize

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3277 · function

```
void SLevelViewport::OnIncrementPositionGridSize()
```

AST · строки 3277–3281

```
3279 Вызывает GEditor->GridSizeIncrement()
3280 Вызывает GEditor->RedrawLevelEditingViewports()
```

<a id="sym-1053576"></a>

## SLevelViewport::OnDecrementPositionGridSize

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3283 · function

```
void SLevelViewport::OnDecrementPositionGridSize()
```

AST · строки 3283–3287

```
3285 Вызывает GEditor->GridSizeDecrement()
3286 Вызывает GEditor->RedrawLevelEditingViewports()
```

<a id="sym-1053577"></a>

## SLevelViewport::OnIncrementRotationGridSize

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3289 · function

```
void SLevelViewport::OnIncrementRotationGridSize()
```

AST · строки 3289–3293

```
3291 Вызывает GEditor->RotGridSizeIncrement()
3292 Вызывает GEditor->RedrawLevelEditingViewports()
```

<a id="sym-1053578"></a>

## SLevelViewport::OnDecrementRotationGridSize

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3295 · function

```
void SLevelViewport::OnDecrementRotationGridSize()
```

AST · строки 3295–3299

```
3297 Вызывает GEditor->RotGridSizeDecrement()
3298 Вызывает GEditor->RedrawLevelEditingViewports()
```

<a id="sym-1053579"></a>

## SLevelViewport::OnActorLockToggleFromMenu

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3301 · function

```
void SLevelViewport::OnActorLockToggleFromMenu(AActor * Actor)
```

AST · строки 3301–3316

```
3303 Если (Actor != nullptr)
3305   Объявляет — const bool bLockNewActor = Actor != LevelViewportClient->GetActiveActorLock().Get();
3308   Если (bLockNewActor)
3311     Вызывает OnActorUnlock()
3313     Вызывает LockActorInternal(Actor)
```

<a id="sym-1053580"></a>

## SLevelViewport::OnActorLockToggleFromMenu

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3318 · function

```
void SLevelViewport::OnActorLockToggleFromMenu()
```

Передаёт управление OnActorUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3318–3321

```
3320 Вызывает OnActorUnlock()
```

<a id="sym-1053581"></a>

## SLevelViewport::IsActorLocked

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3323 · function

```
bool SLevelViewport::IsActorLocked(const TWeakObjectPtr<AActor> Actor) const
```

Возвращает результат LevelViewportClient->IsActorLocked с аргументами Actor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3323–3326

```
3325 Возвращает LevelViewportClient->IsActorLocked(Actor)
```

<a id="sym-1053582"></a>

## SLevelViewport::IsAnyActorLocked

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3328 · function

```
bool SLevelViewport::IsAnyActorLocked() const
```

Возвращает результат LevelViewportClient->IsAnyActorLocked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3328–3331

```
3330 Возвращает LevelViewportClient->IsAnyActorLocked()
```

<a id="sym-1053583"></a>

## SLevelViewport::ToggleActorPilotCameraView

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3333 · function

```
void SLevelViewport::ToggleActorPilotCameraView()
```

AST · строки 3333–3336

```
3335 Записывает в LevelViewportClient->bLockedCameraView значение !LevelViewportClient->bLockedCameraView
```

<a id="sym-1053584"></a>

## SLevelViewport::IsLockedCameraViewEnabled

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3338 · function

```
bool SLevelViewport::IsLockedCameraViewEnabled() const
```

AST · строки 3338–3341

```
3340 Возвращает LevelViewportClient->bLockedCameraView
```

<a id="sym-1053585"></a>

## SLevelViewport::SetAllowsCinematicControl

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3343 · function

```
void SLevelViewport::SetAllowsCinematicControl(bool bAllow)
```

Передаёт управление LevelViewportClient->SetAllowCinematicControl с аргументами bAllow. Сам вызов записан как отдельная инструкция.

AST · строки 3343–3346

```
3345 Вызывает LevelViewportClient->SetAllowCinematicControl(bAllow)
```

<a id="sym-1053586"></a>

## SLevelViewport::GetAllowsCinematicControl

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3348 · function

```
bool SLevelViewport::GetAllowsCinematicControl() const
```

Возвращает результат LevelViewportClient->AllowsCinematicControl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3348–3351

```
3350 Возвращает LevelViewportClient->AllowsCinematicControl()
```

<a id="sym-1053587"></a>

## SLevelViewport::FindSelectedInLevelScript

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3353 · function

```
void SLevelViewport::FindSelectedInLevelScript()
```

Передаёт управление GUnrealEd->FindSelectedActorsInLevelScript без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3353–3356

```
3355 Вызывает GUnrealEd->FindSelectedActorsInLevelScript()
```

<a id="sym-1053588"></a>

## SLevelViewport::CanFindSelectedInLevelScript

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3358 · function

```
bool SLevelViewport::CanFindSelectedInLevelScript() const
```

AST · строки 3358–3362

```
3360 Объявляет — AActor* Actor = GEditor->GetSelectedActors()->GetTop<AActor>();
3361 Возвращает (Actor != nullptr)
```

<a id="sym-1053589"></a>

## SLevelViewport::OnSelectLockedActor

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3364 · function

```
void SLevelViewport::OnSelectLockedActor()
```

AST · строки 3364–3371

```
3366 Если (AActor* LockedActor = LevelViewportClient->GetActiveActorLock().Get())
3369   Вызывает UE::SLevelViewport::Internal::SelectActor(LockedActor)
```

<a id="sym-1053590"></a>

## SLevelViewport::CanExecuteSelectLockedActor

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3373 · function

```
bool SLevelViewport::CanExecuteSelectLockedActor() const
```

AST · строки 3373–3381

```
3375 Если (const AActor* LockedActor = LevelViewportClient->GetActiveActorLock().Get())
3377   Возвращает LockedActor->IsSelectable()
3380 Возвращает false
```

<a id="sym-1053591"></a>

## SLevelViewport::OnActorUnlock

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3383 · function

```
void SLevelViewport::OnActorUnlock()
```

AST · строки 3383–3407

```
3385 Если (AActor* LockedActor = LevelViewportClient->GetActiveActorLock().Get())
3388   Если (CanGetCameraInformationFromActor(LockedActor))
3391     Записывает в LevelViewportClient->ViewFOV значение LevelViewportClient->FOVAngle
3394   Вызывает LevelViewportClient->SetActorLock(nullptr)
3397   Вызывает GEditor->RemovePerspectiveViewRotation(true, true, false)
3400   Вызывает LevelViewportClient->SetViewLocation(CachedPerspectiveCameraTransform.GetLocation())
3401   Вызывает LevelViewportClient->SetViewRotation(CachedPerspectiveCameraTransform.GetRotation())
3402   Вызывает Invalidate()
3405   Вызывает OnPreviewSelectedCamerasChange()
```

<a id="sym-1053592"></a>

## SLevelViewport::CanExecuteActorUnlock

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3409 · function

```
bool SLevelViewport::CanExecuteActorUnlock() const
```

Возвращает результат IsAnyActorLocked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3409–3412

```
3411 Возвращает IsAnyActorLocked()
```

<a id="sym-1053593"></a>

## SLevelViewport::OnActorLockSelected

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3414 · function

```
void SLevelViewport::OnActorLockSelected()
```

AST · строки 3414–3422

```
3416 Объявляет — USelection* ActorSelection = GEditor->GetSelectedActors();
3417 Если (1 == ActorSelection->Num())
3419   Объявляет — AActor* Actor = CastChecked<AActor>(ActorSelection->GetSelectedObject(0));
3420   Вызывает LockActorInternal(Actor)
```

<a id="sym-1053594"></a>

## SLevelViewport::CanExecuteActorLockSelected

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3424 · function

```
bool SLevelViewport::CanExecuteActorLockSelected() const
```

AST · строки 3424–3432

```
3426 Объявляет — USelection* ActorSelection = GEditor->GetSelectedActors();
3427 Если (1 == ActorSelection->Num())
3429   Возвращает true
3431 Возвращает false
```

<a id="sym-1053595"></a>

## SLevelViewport::IsSelectedActorLocked

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3434 · function

```
bool SLevelViewport::IsSelectedActorLocked() const
```

AST · строки 3434–3446

```
3436 Объявляет — USelection* ActorSelection = GEditor->GetSelectedActors();
3437 Если (1 == ActorSelection->Num() && IsAnyActorLocked())
3439   Объявляет — AActor* Actor = CastChecked<AActor>(ActorSelection->GetSelectedObject(0));
3440   Если (LevelViewportClient->GetActiveActorLock().Get() == Actor)
3442     Возвращает true
3445 Возвращает false
```

<a id="sym-1053596"></a>

## SLevelViewport::GetActorLockSceneOutlinerColumnWidth

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3448 · function

```
float SLevelViewport::GetActorLockSceneOutlinerColumnWidth()
```

AST · строки 3448–3451

```
3450 Возвращает 18.0f
```

<a id="sym-1053597"></a>

## SLevelViewport::CreateActorLockSceneOutlinerColumn

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3453 · function

```
TSharedRef<ISceneOutlinerColumn> SLevelViewport::CreateActorLockSceneOutlinerColumn(ISceneOutliner & SceneOutliner) const
```

AST · строки 3453–3525

```
3458 Операция — class FCustomColumn : public ISceneOutlinerColumn { public: /** * Constructor */ FCustomColumn( const SLevelViewport* const InViewport ) : Viewport(InViewport) { } virtual ~FCustomColumn() { } ////////////////////////////////////////////////////////////////////////// // Begin ISceneOutlinerColumn Implementation virtual FName GetColumnID() override { return FName( "LockedToViewport" ); } virtual SHeaderRow::FColumn::FArguments ConstructHeaderRowColumn() override { return SHeaderRow::Column( GetColumnID() ) .FixedWidth(SLevelViewport::GetActorLockSceneOutlinerColumnWidth()) [ SNew( SSpacer ) ]; } virtual const TSharedRef< SWidget > ConstructRowWidget( FSceneOutlinerTreeItemRef TreeItem, const STableRow<FSceneOutlinerTreeItemPtr>& InRow ) override { if (FActorTreeItem* ActorItem = TreeItem->CastTo<FActorTreeItem>()) { AActor* Actor = ActorItem->Actor.Get(); if (!Actor) { return SNullWidget::NullWidget; } const bool bLocked = Viewport->IsActorLocked(Actor); return SNew(SBox) .WidthOverride(SLevelViewport::GetActorLockSceneOutlinerColumnWidth()) .Padding(FMargin(2.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SImage) .Image(FAppStyle::GetBrush(bLocked ? "PropertyWindow.Locked" : "PropertyWindow.Unlocked")) .ColorAndOpacity(bLocked ? FLinearColor::White : FLinearColor(1.0f, 1.0f, 1.0f, 0.5f)) ]; } else { return SNullWidget::NullWidget; } } // End ISceneOutlinerColumn Implementation ////////////////////////////////////////////////////////////////////////// private: const SLevelViewport* Viewport; }
3524 Возвращает MakeShareable( new FCustomColumn( this ) )
```

<a id="sym-1053598"></a>

## SLevelViewport::CreateActorLockSceneOutlinerColumn::FCustomColumn::FCustomColumn

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3464 · function

```
SLevelViewport::CreateActorLockSceneOutlinerColumn::FCustomColumn::FCustomColumn(const SLevelViewport * const InViewport)
```

AST · строки 3464–3467

```
3465 Инициализирует — : Viewport(InViewport)
3466 Пустое тело функции.
```

<a id="sym-1053599"></a>

## SLevelViewport::CreateActorLockSceneOutlinerColumn::FCustomColumn::~FCustomColumn

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3469 · function

```
SLevelViewport::CreateActorLockSceneOutlinerColumn::FCustomColumn::~FCustomColumn()
```

AST · строки 3469–3471

```
3470 Пустое тело функции.
```

<a id="sym-1053600"></a>

## SLevelViewport::CreateActorLockSceneOutlinerColumn::FCustomColumn::GetColumnID

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3476 · function

```
FName SLevelViewport::CreateActorLockSceneOutlinerColumn::FCustomColumn::GetColumnID()
```

Возвращает результат FName с аргументами  "LockedToViewport" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3476–3479

```
3478 Возвращает FName( "LockedToViewport" )
```

<a id="sym-1053601"></a>

## SLevelViewport::CreateActorLockSceneOutlinerColumn::FCustomColumn::ConstructHeaderRowColumn

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3481 · function

```
SHeaderRow::FColumn::FArguments SLevelViewport::CreateActorLockSceneOutlinerColumn::FCustomColumn::ConstructHeaderRowColumn()
```

AST · строки 3481–3488

```
3483 Возвращает SHeaderRow::Column( GetColumnID() ) .FixedWidth(SLevelViewport::GetActorLockSceneOutlinerColumnWidth()) [ SNew( SSpacer ) ]
```

<a id="sym-1053602"></a>

## SLevelViewport::CreateActorLockSceneOutlinerColumn::FCustomColumn::ConstructRowWidget

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3490 · function

```
const TSharedRef<SWidget> SLevelViewport::CreateActorLockSceneOutlinerColumn::FCustomColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

AST · строки 3490–3515

```
3492 Если (FActorTreeItem* ActorItem = TreeItem->CastTo<FActorTreeItem>())
3494   Объявляет — AActor* Actor = ActorItem->Actor.Get();
3495   Если (!Actor)
3497     Возвращает SNullWidget::NullWidget
3500   Объявляет — const bool bLocked = Viewport->IsActorLocked(Actor);
3502   Возвращает SNew(SBox) .WidthOverride(SLevelViewport::GetActorLockSceneOutlinerColumnWidth()) .Padding(FMargin(2.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SImage) .Image(FAppStyle::GetBrush(bLocked ? "PropertyWindow.Locked" : "PropertyWindow.Unlocked")) .ColorAndOpacity(bLocked ? FLinearColor::White : FLinearColor(1.0f, 1.0f, 1.0f, 0.5f)) ]
3511 Иначе
3513   Возвращает SNullWidget::NullWidget
```

<a id="sym-1053603"></a>

## SLevelViewport::RedrawViewport

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3527 · function

```
void SLevelViewport::RedrawViewport(bool bInvalidateHitProxies)
```

AST · строки 3527–3564

```
3529 Если ( bInvalidateHitProxies )
3532   Вызывает LevelViewportClient->Viewport->Invalidate()
3536   Вызывает LevelViewportClient->Viewport->InvalidateHitProxy()
3539   Перебор — for (const FViewportActorPreview& CurActorPreview : ActorPreviews)
3541     Если (CurActorPreview.LevelViewportClient.IsValid())
3543       Вызывает CurActorPreview.LevelViewportClient->Viewport->Invalidate()
3544       Вызывает CurActorPreview.LevelViewportClient->Viewport->InvalidateHitProxy()
3548 Иначе
3551   Вызывает LevelViewportClient->Viewport->InvalidateDisplay()
3554   Перебор — for (const FViewportActorPreview& CurActorPreview : ActorPreviews)
3556     Если (CurActorPreview.LevelViewportClient.IsValid())
3558       Вызывает CurActorPreview.LevelViewportClient->Viewport->InvalidateDisplay()
3563 Вызывает RefreshPIEViewport()
```

<a id="sym-1053604"></a>

## SLevelViewport::CanToggleMaximizeMode

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3566 · function

```
bool SLevelViewport::CanToggleMaximizeMode() const
```

AST · строки 3566–3570

```
3568 Объявляет — TSharedPtr<FLevelViewportLayout> ParentLayoutPinned = ParentLayout.Pin();
3569 Возвращает (ParentLayoutPinned.IsValid() && ParentLayoutPinned->IsMaximizeSupported() && !ParentLayoutPinned->IsTransitioning())
```

<a id="sym-1053605"></a>

## SLevelViewport::OnToggleMaximizeMode

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3572 · function

```
void SLevelViewport::OnToggleMaximizeMode()
```

AST · строки 3572–3602

```
3574 Объявляет — TSharedPtr<FLevelViewportLayout> ParentLayoutPinned = ParentLayout.Pin();
3575 Если (ParentLayoutPinned.IsValid() && ParentLayoutPinned->IsMaximizeSupported())
3577   Вызывает OnFloatingButtonClicked()
3579   Объявляет — bool bWantImmersive = IsImmersive();
3580   Объявляет — bool bWantMaximize = IsMaximized();
3583   Если ( bWantImmersive )
3585     Записывает в bWantImmersive значение false
3587   Иначе
3589     Записывает в bWantMaximize значение !bWantMaximize
3593   Объявляет — const bool bAllowAnimation = true;
3596   Объявляет — FName ViewportName = ConfigKey;
3597   Если (!ViewportName.IsNone())
3599     Вызывает ParentLayout.Pin()->RequestMaximizeViewport( ViewportName, bWantMaximize, bWantImmersive, bAllowAnimation )
```

<a id="sym-1053606"></a>

## SLevelViewport::OnToggleMaximize

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3604 · function

```
FReply SLevelViewport::OnToggleMaximize()
```

AST · строки 3604–3608

```
3606 Вызывает OnToggleMaximizeMode()
3607 Возвращает FReply::Handled()
```

<a id="sym-1053607"></a>

## SLevelViewport::MakeMaximized

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3610 · function

```
void SLevelViewport::MakeMaximized(bool bWantMaximized,bool bAllowAnimation)
```

AST · строки 3610–3621

```
3612 Если (TSharedPtr<FLevelViewportLayout> Layout = ParentLayout.Pin())
3614   Объявляет — const FName ViewportName = ConfigKey;
3615   Если (!ViewportName.IsNone())
3617     Объявляет — const bool bWantImmersive = IsImmersive();
3618     Вызывает Layout->RequestMaximizeViewport( ViewportName, bWantMaximized, bWantImmersive, bAllowAnimation )
```

<a id="sym-1053608"></a>

## SLevelViewport::MakeImmersive

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3623 · function

```
void SLevelViewport::MakeImmersive(const bool bWantImmersive,const bool bAllowAnimation)
```

AST · строки 3623–3635

```
3625 Если ( ensure( ParentLayout.IsValid() ) )
3627   Объявляет — const bool bWantMaximize = IsMaximized();
3629   Объявляет — FName ViewportName = ConfigKey;
3630   Если (!ViewportName.IsNone())
3632     Вызывает ParentLayout.Pin()->RequestMaximizeViewport( ViewportName, bWantMaximize, bWantImmersive, bAllowAnimation )
```

<a id="sym-1053609"></a>

## SLevelViewport::RegisterGameViewportIfPIE

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3640 · function

```
void SLevelViewport::RegisterGameViewportIfPIE()
```

AST · строки 3640–3646

```
3642 Если (ActiveViewport->IsPlayInEditorViewport())
3644   Вызывает FSlateApplication::Get().RegisterGameViewport(ViewportWidget.ToSharedRef())
```

<a id="sym-1053610"></a>

## SLevelViewport::HasPlayInEditorViewport

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3648 · function

```
bool SLevelViewport::HasPlayInEditorViewport() const
```

AST · строки 3648–3651

```
3650 Возвращает ActiveViewport->IsPlayInEditorViewport() || ( InactiveViewport.IsValid() && InactiveViewport->IsPlayInEditorViewport() )
```

<a id="sym-1053611"></a>

## SLevelViewport::IsPlayInEditorViewportActive

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3653 · function

```
bool SLevelViewport::IsPlayInEditorViewportActive() const
```

Возвращает результат ActiveViewport->IsPlayInEditorViewport без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3653–3656

```
3655 Возвращает ActiveViewport->IsPlayInEditorViewport()
```

<a id="sym-1053612"></a>

## SLevelViewport::GetPlayClient

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3658 · function

```
UGameViewportClient * SLevelViewport::GetPlayClient() const
```

Возвращает результат PlayClient.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3658–3661

```
3660 Возвращает PlayClient.Get()
```

<a id="sym-1053613"></a>

## SLevelViewport::OnActorSelectionChanged

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3663 · function

```
void SLevelViewport::OnActorSelectionChanged(const TArray<UObject * > & NewSelection,bool bForceRefresh)
```

AST · строки 3663–3680

```
3666 Если (IsVisible() && IsInGameView() && NewSelection.Num() != 0)
3668   Если ( LevelViewportClient->bAlwaysShowModeWidgetAfterSelectionChanges )
3670     Вызывает LevelViewportClient->EngineShowFlags.SetModeWidgets(true)
3674   Вызывает LevelViewportClient->ShowWidget(true)
3675   Вызывает LevelViewportClient->EngineShowFlags.SetSelection(true)
3676   Вызывает LevelViewportClient->EngineShowFlags.SetSelectionOutline(GetDefault<ULevelEditorViewportSettings>()->bUseSelectionOutline)
3679 Записывает в bNeedToUpdatePreviews значение true
```

<a id="sym-1053614"></a>

## SLevelViewport::OnElementSelectionChanged

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3682 · function

```
void SLevelViewport::OnElementSelectionChanged(const UTypedElementSelectionSet * SelectionSet,bool bForceRefresh)
```

AST · строки 3682–3736

```
3686 Записывает в bNeedToUpdatePreviews значение true
3688 Если (!DepthBar)
3690   Завершает вызов без значения
3693 Вызывает DepthBar->ClearDepthIndicators()
3694 Объявляет — FTypedElementListConstRef ElementList = SelectionSet->GetElementList();
3695 Цикл — for (int32 Index = 0; Index < ElementList->Num(); ++Index)
3697   Объявляет — FTypedElementHandle Handle = ElementList->GetElementHandleAt(Index);
3699   Если (TTypedElement<ITypedElementWorldInterface> WorldElement = ElementList->GetElement<ITypedElementWorldInterface>(Handle))
3701     Объявляет — TAttribute<FBoxSphereBounds> Bounds = TAttribute<FBoxSphereBounds>::CreateLambda([SelectionSet, Handle] { FBoxSphereBounds Bounds(ForceInit); if (TTypedElement<ITypedElementWorldInterface> WorldElement = SelectionSet->GetElementList()->GetElement<ITypedElementWorldInterface>(Handle)) { WorldElement.GetBounds(Bounds); } return Bounds; });
3712     Объявляет — TAttribute<FText> DisplayName;
3714     Если (TTypedElement<ITypedElementObjectInterface> ObjectElement = ElementList->GetElement<ITypedElementObjectInterface>(Handle))
3716       Если (AActor* Actor = ObjectElement.GetObjectAs<AActor>())
3718         Вызывает DisplayName.BindWeakLambda(Actor, [Actor] { return FText::FromString(Actor->GetActorNameOrLabel()); })
3725     Операция — DepthBar->AddDepthIndicatorSlot() .Bounds(Bounds) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("EditorViewport.DepthBar.SelectionHighlight")) .ToolTipText(DisplayName) .DesiredSizeOverride(FVector2d(8, 4)) ]
```

<a id="sym-1053615"></a>

## SLevelViewport::OnElementSelectionChanged::__anon7d32f0cf1802

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3702 · function

```
SLevelViewport::OnElementSelectionChanged::__anon7d32f0cf1802
```

Лямбда AST · строки 3702–3710

```
3701 Захват лямбды — [SelectionSet, Handle]
3703 Объявляет — FBoxSphereBounds Bounds(ForceInit);
3704 Если (TTypedElement<ITypedElementWorldInterface> WorldElement = SelectionSet->GetElementList()->GetElement<ITypedElementWorldInterface>(Handle))
3706   Вызывает WorldElement.GetBounds(Bounds)
3709 Возвращает Bounds
```

<a id="sym-1053616"></a>

## SLevelViewport::OnElementSelectionChanged::__anon7d32f0cf1902

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3719 · function

```
SLevelViewport::OnElementSelectionChanged::__anon7d32f0cf1902
```

Лямбда AST · строки 3719–3721

```
3718 Захват лямбды — [Actor]
3720 Возвращает FText::FromString(Actor->GetActorNameOrLabel())
```

<a id="sym-1053617"></a>

## SLevelViewport::PreviewSelectedCameraActors

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3738 · function

```
void SLevelViewport::PreviewSelectedCameraActors(const bool bPreviewInDesktopViewport)
```

AST · строки 3738–3757

```
3740 Объявляет — TArray<AActor*> ActorsToPreview;
3742 Цикл — for (FSelectionIterator SelectionIt( *GEditor->GetSelectedActors()); SelectionIt; ++SelectionIt)
3744   Объявляет — AActor* SelectedActor = CastChecked<AActor>( *SelectionIt );
3746   Если (LevelViewportClient->IsLockedToActor(SelectedActor))
3750   Иначе
3750     Если (!FLevelEditorViewportClient::IsDroppingPreviewActor() && CanGetCameraInformationFromActor(SelectedActor))
3752       Вызывает ActorsToPreview.Add(SelectedActor)
3756 Вызывает PreviewActors(ActorsToPreview, bPreviewInDesktopViewport)
```

<a id="sym-1053618"></a>

## SActorPreview::~SActorPreview

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3765 · prototype

```
SActorPreview::~SActorPreview()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053640)

<a id="sym-1053619"></a>

## SActorPreview::SLATE_BEGIN_ARGS

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3767 · function

```
SActorPreview::SLATE_BEGIN_ARGS(SActorPreview)
```

AST · строки 3767–3770

```
3768 Инициализирует — : _ViewportWidth( 240 ), _ViewportHeight( 180 ), _IsInteractive( false )
3770 Пустое тело функции.
```

<a id="sym-1053620"></a>

## SActorPreview::SLATE_ARGUMENT

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3773 · prototype

```
SActorPreview::SLATE_ARGUMENT(int32,ViewportWidth)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Width of the viewport
```

<a id="sym-1053621"></a>

## SActorPreview::GetViewportWidget

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3797 · function

```
const TSharedPtr<SViewport> SActorPreview::GetViewportWidget() const
```

AST · строки 3797–3800

```
3799 Возвращает ViewportWidget
```

<a id="sym-1053622"></a>

## SActorPreview::OnMouseEnter

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3804 · prototype

```
void SActorPreview::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053650)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-1053623"></a>

## SActorPreview::OnMouseLeave

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3805 · prototype

```
void SActorPreview::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053651)

<a id="sym-1053624"></a>

## SActorPreview::Highlight

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3808 · prototype

```
void SActorPreview::Highlight()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053654)

Комментарий исходника

```
Highlight this preview window by flashing the border. Will replay the curve sequence if it is already in the middle of a highlight.
```

<a id="sym-1053625"></a>

## SActorPreview::OnActorSelected

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3813 · prototype

```
void SActorPreview::OnActorSelected(UObject * InActor)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053653)

Комментарий исходника

```
Called when an actor in the world is selected
```

<a id="sym-1053626"></a>

## SActorPreview::GetColorAndOpacity

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3816 · prototype

```
FLinearColor SActorPreview::GetColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053652)

Комментарий исходника

```
@return Returns the color and opacity to use for this widget
```

<a id="sym-1053627"></a>

## SActorPreview::GetBorderColorAndOpacity

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3819 · prototype

```
FSlateColor SActorPreview::GetBorderColorAndOpacity() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053655)

Комментарий исходника

```
@return Returns the border color and opacity to use for this widget (FSlateColor version)
```

<a id="sym-1053628"></a>

## SActorPreview::OnReadText

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3822 · prototype

```
FText SActorPreview::OnReadText() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053656)

Комментарий исходника

```
@return Gets the name of the preview actor.
```

<a id="sym-1053629"></a>

## SActorPreview::OnFilmbackText

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3825 · prototype

```
FText SActorPreview::OnFilmbackText() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053657)

Комментарий исходника

```
@return Gets the camera settings of the preview actor.
```

<a id="sym-1053630"></a>

## SActorPreview::OnReadWidth

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3828 · prototype

```
FOptionalSize SActorPreview::OnReadWidth() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053658)

Комментарий исходника

```
@return Gets the Width of the preview viewport.
```

<a id="sym-1053631"></a>

## SActorPreview::OnReadHeight

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3831 · prototype

```
FOptionalSize SActorPreview::OnReadHeight() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053659)

Комментарий исходника

```
@return Gets the Height of the preview viewport.
```

<a id="sym-1053632"></a>

## SActorPreview::OnReadTextWidth

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3834 · prototype

```
float SActorPreview::OnReadTextWidth() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053660)

Комментарий исходника

```
@return Get the Width to wrap the preview actor name at.
```

<a id="sym-1053633"></a>

## SActorPreview::OnTogglePinnedButtonClicked

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3837 · prototype

```
FReply SActorPreview::OnTogglePinnedButtonClicked()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053643)

Комментарий исходника

```
Called when the pin preview button is clicked
```

<a id="sym-1053634"></a>

## SActorPreview::GetVRPinButtonIconBrush

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3840 · prototype

```
const FSlateBrush * SActorPreview::GetVRPinButtonIconBrush() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053644)

Комментарий исходника

```
Swap between the pinned and unpinned icons for VR mode
```

<a id="sym-1053635"></a>

## SActorPreview::GetPinButtonIconBrush

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3843 · prototype

```
const FSlateBrush * SActorPreview::GetPinButtonIconBrush() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053645)

Комментарий исходника

```
Swap between the pinned and unpinned icons
```

<a id="sym-1053636"></a>

## SActorPreview::GetPinButtonToolTipText

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3846 · prototype

```
FText SActorPreview::GetPinButtonToolTipText() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053646)

Комментарий исходника

```
@return the tooltip to display when hovering over the pin button
```

<a id="sym-1053637"></a>

## SActorPreview::OnToggleDetachButtonClicked

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3849 · prototype

```
FReply SActorPreview::OnToggleDetachButtonClicked()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053647)

Комментарий исходника

```
Called when the detach button is clicked
```

<a id="sym-1053638"></a>

## SActorPreview::GetDetachButtonIconBrush

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3852 · prototype

```
const FSlateBrush * SActorPreview::GetDetachButtonIconBrush() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053648)

Комментарий исходника

```
Swap between the attached and detached icons
```

<a id="sym-1053639"></a>

## SActorPreview::GetDetachButtonToolTipText

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3855 · prototype

```
FText SActorPreview::GetDetachButtonToolTipText() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053649)

Комментарий исходника

```
@return the tooltip to display when hovering over the detach button
```

<a id="sym-1053640"></a>

## SActorPreview::~SActorPreview

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3878 · function

```
SActorPreview::~SActorPreview()
```

Передаёт управление USelection::SelectObjectEvent.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 3878–3881

```
3880 Вызывает USelection::SelectObjectEvent.RemoveAll(this)
```

<a id="sym-1053641"></a>

## SActorPreview::Construct

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3883 · function

```
void SActorPreview::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 3883–4085

```
3885 Объявляет — const int32 HorizSpacingBetweenViewports = 18;
3886 Объявляет — const int32 PaddingBeforeBorder = 6;
3888 Вызывает USelection::SelectObjectEvent.AddRaw(this, &SActorPreview::OnActorSelected)
3892 Вызывает this->SetVisibility(EVisibility::SelfHitTestInvisible)
3894 Объявляет — TSharedPtr<SViewport> PreviewViewport;
3895 Объявляет — auto GetPreviewContent = [&PreviewViewport](const FArguments& InOpArgs)->TSharedRef<SWidget> { if (InOpArgs._Content.Widget == SNullWidget::NullWidget) { return SAssignNew(PreviewViewport, SViewport) .RenderDirectlyToWindow(false) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .EnableGammaCorrection(false) // Scene rendering handles gamma correction .EnableBlending(true); } else { return InOpArgs._Content.Widget; } };
3912 Объявляет — EVisibility BorderVisibility = (InArgs._IsInteractive ? EVisibility::SelfHitTestInvisible : EVisibility::HitTestInvisible);
3915 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS EVisibility VRVisibility = IVREditorModule::Get().IsVREditorModeActive() ? EVisibility::Visible : EVisibility::Hidden;
3917 Объявляет — EVisibility EditorVisibility = IVREditorModule::Get().IsVREditorModeActive() ? EVisibility::Hidden : EVisibility::Visible;
3918 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS this->ChildSlot [ SNew(SBorder) .Padding(0.f) .Visibility(EVisibility::SelfHitTestInvisible) .BorderImage(FAppStyle::GetBrush("NoBorder")) .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(FMargin(0, 0, PaddingBeforeBorder, PaddingBeforeBorder)) [ SNew( SOverlay ) +SOverlay::Slot() [ SNew( SBorder ) .Visibility(BorderVisibility) .Padding( 16.0f ) .BorderImage( FAppStyle::GetBrush( "UniformShadow_Tint" ) ) .BorderBackgroundColor( this, &SActorPreview::GetBorderColorAndOpacity ) .ColorAndOpacity( this, &SActorPreview::GetColorAndOpacity ) [ SNew( SBox ) .WidthOverride( this, &SActorPreview::OnReadWidth ) .HeightOverride(this, &SActorPreview::OnReadHeight ) [ SNew( SOverlay ) +SOverlay::Slot() [ GetPreviewContent(InArgs) ] +SOverlay::Slot() .Padding(PreviewTextPadding) .HAlign(HAlign_Center) [ SNew( STextBlock ) .Text( this, &SActorPreview::OnReadText ) .Font( FCoreStyle::GetDefaultFontStyle("Bold", 10) ) .ShadowOffset( FVector2D::UnitVector ) .WrapTextAt( this, &SActorPreview::OnReadTextWidth ) ] + SOverlay::Slot() .Padding(PreviewTextPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) [ SNew(STextBlock) .Text(this, &SActorPreview::OnFilmbackText) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 10)) .ShadowOffset(FVector2D::UnitVector) ] ] ] ] +SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) .Padding(24.0f) [ // Create a button to pin/unpin this viewport SNew(SButton) .ContentPadding(0.f) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "ToggleButton") .IsFocusable(false) [ SNew(SImage) .Visibility(EVisibility::Visible) .Image(this, &SActorPreview::GetPinButtonIconBrush) ] // Bind the button's "on clicked" event to our object's method for this .OnClicked(this, &SActorPreview::OnTogglePinnedButtonClicked) .Visibility(EditorVisibility) // Pass along the block's tool-tip string
					.ToolTipText(this, &SActorPreview::GetPinButtonToolTipText)
			]
			+SOverlay::Slot()
			.HAlign(HAlign_Left)
			.VAlign(VAlign_Bottom)
			.Padding( 0.f )
			[
				SNew(SBox)
				.WidthOverride(45.f)
				.HeightOverride(45.f)
				[
					// Create a button to pin/unpin this viewport
					SNew( SButton )
						.ContentPadding(0.f)
						.ForegroundColor( FSlateColor::UseForeground() )
						.ButtonStyle( FAppStyle::Get(), "ToggleButton" )

						.IsFocusable(false)
						[
							SNew( SImage )
								.Visibility( EVisibility::Visible )	
								.Image( this, &SActorPreview::GetVRPinButtonIconBrush )
						]

						// Bind the button's "on clicked" event to our object's method for this
						.OnClicked( this, &SActorPreview::OnTogglePinnedButtonClicked )
						.Visibility( VRVisibility )

						// Pass along the block's tool-tip string .ToolTipText( this, &SActorPreview::GetPinButtonToolTipText ) ] ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(0.f) [ SNew(SBox) .WidthOverride(45.f) .HeightOverride(45.f) [ // Create a button to attach/detach this viewport SNew(SButton) .ContentPadding(0.f) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "ToggleButton") .IsFocusable(false) [ SNew(SImage) .Visibility(EVisibility::Visible) .Image(this, &SActorPreview::GetDetachButtonIconBrush) ] // Bind the button's "on clicked" event to our object's method for this .OnClicked(this, &SActorPreview::OnToggleDetachButtonClicked) .Visibility(VRVisibility) // Pass along the block's tool-tip string .ToolTipText(this, &SActorPreview::GetDetachButtonToolTipText) ] ] ] ];
4064 Записывает в ViewportWidget значение PreviewViewport
4070 Объявляет — const float TimeBeforeFadingIn = 0.5f;
4073 Объявляет — const float FadeTime = 0.25f;
4075 Записывает в FadeSequence значение FCurveSequence( TimeBeforeFadingIn, FadeTime )
4078 Вызывает FadeSequence.Play(this->AsShared(), false, TimeBeforeFadingIn)
4081 Записывает в HighlightSequence значение FCurveSequence(0.f, 0.5f, ECurveEaseFunction::Linear)
4083 Записывает в PreviewActorPtr значение InArgs._PreviewActor
4084 Записывает в ParentViewport значение InArgs._ParentViewport
```

<a id="sym-1053642"></a>

## SActorPreview::Construct::__anon7d32f0cf1a02

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 3896 · function

```
TSharedRef<SWidget> SActorPreview::Construct::__anon7d32f0cf1a02(const FArguments& InOpArgs)
```

Лямбда AST · строки 3896–3909

```
3895 Захват лямбды — [&PreviewViewport]
3897 Если (InOpArgs._Content.Widget == SNullWidget::NullWidget)
3899   Возвращает SAssignNew(PreviewViewport, SViewport) .RenderDirectlyToWindow(false) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .EnableGammaCorrection(false) // Scene rendering handles gamma correction .EnableBlending(true)
3905 Иначе
3907   Возвращает InOpArgs._Content.Widget
```

<a id="sym-1053643"></a>

## SActorPreview::OnTogglePinnedButtonClicked

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4087 · function

```
FReply SActorPreview::OnTogglePinnedButtonClicked()
```

AST · строки 4087–4097

```
4089 Объявляет — TSharedPtr<SLevelViewport> ParentViewportPtr = ParentViewport.Pin();
4091 Если (ParentViewportPtr.IsValid())
4093   Вызывает ParentViewportPtr->ToggleActorPreviewIsPinned(PreviewActorPtr)
4096 Возвращает FReply::Handled()
```

<a id="sym-1053644"></a>

## SActorPreview::GetVRPinButtonIconBrush

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4099 · function

```
const FSlateBrush * SActorPreview::GetVRPinButtonIconBrush() const
```

AST · строки 4099–4119

```
4101 Объявляет — const FSlateBrush* IconBrush = nullptr;
4103 Объявляет — TSharedPtr<SLevelViewport> ParentViewportPtr = ParentViewport.Pin();
4105 Если (ParentViewportPtr.IsValid())
4107   Если (ParentViewportPtr->IsActorPreviewPinned(PreviewActorPtr))
4109     Записывает в IconBrush значение FAppStyle::GetBrush("VRViewportActorPreview.Pinned")
4111   Иначе
4113     Записывает в IconBrush значение FAppStyle::GetBrush("VRViewportActorPreview.Unpinned")
4118 Возвращает IconBrush
```

<a id="sym-1053645"></a>

## SActorPreview::GetPinButtonIconBrush

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4121 · function

```
const FSlateBrush * SActorPreview::GetPinButtonIconBrush() const
```

AST · строки 4121–4141

```
4123 Объявляет — const FSlateBrush* IconBrush = nullptr;
4125 Объявляет — TSharedPtr<SLevelViewport> ParentViewportPtr = ParentViewport.Pin();
4127 Если (ParentViewportPtr.IsValid())
4129   Если ( ParentViewportPtr->IsActorPreviewPinned(PreviewActorPtr) )
4131     Записывает в IconBrush значение FAppStyle::GetBrush( "ViewportActorPreview.Pinned" )
4133   Иначе
4135     Записывает в IconBrush значение FAppStyle::GetBrush( "ViewportActorPreview.Unpinned" )
4140 Возвращает IconBrush
```

<a id="sym-1053646"></a>

## SActorPreview::GetPinButtonToolTipText

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4143 · function

```
FText SActorPreview::GetPinButtonToolTipText() const
```

AST · строки 4143–4158

```
4145 Объявляет — FText CurrentToolTipText = LOCTEXT("PinPreviewActorTooltip", "Pin Preview");
4147 Объявляет — TSharedPtr<SLevelViewport> ParentViewportPtr = ParentViewport.Pin();
4149 Если (ParentViewportPtr.IsValid())
4151   Если ( ParentViewportPtr->IsActorPreviewPinned(PreviewActorPtr) )
4153     Записывает в CurrentToolTipText значение LOCTEXT("UnpinPreviewActorTooltip", "Unpin Preview")
4157 Возвращает CurrentToolTipText
```

<a id="sym-1053647"></a>

## SActorPreview::OnToggleDetachButtonClicked

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4160 · function

```
FReply SActorPreview::OnToggleDetachButtonClicked()
```

AST · строки 4160–4170

```
4162 Объявляет — TSharedPtr<SLevelViewport> ParentViewportPtr = ParentViewport.Pin();
4164 Если (ParentViewportPtr.IsValid())
4166   Вызывает ParentViewportPtr->ToggleActorPreviewIsPanelDetached(PreviewActorPtr)
4169 Возвращает FReply::Handled()
```

<a id="sym-1053648"></a>

## SActorPreview::GetDetachButtonIconBrush

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4172 · function

```
const FSlateBrush * SActorPreview::GetDetachButtonIconBrush() const
```

AST · строки 4172–4192

```
4174 Объявляет — const FSlateBrush* IconBrush = nullptr;
4176 Объявляет — TSharedPtr<SLevelViewport> ParentViewportPtr = ParentViewport.Pin();
4178 Если (ParentViewportPtr.IsValid())
4180   Если (ParentViewportPtr->IsActorPreviewDetached(PreviewActorPtr))
4182     Записывает в IconBrush значение FAppStyle::GetBrush("VRViewportActorPreview.Attached")
4184   Иначе
4186     Записывает в IconBrush значение FAppStyle::GetBrush("VRViewportActorPreview.Detached")
4191 Возвращает IconBrush
```

<a id="sym-1053649"></a>

## SActorPreview::GetDetachButtonToolTipText

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4194 · function

```
FText SActorPreview::GetDetachButtonToolTipText() const
```

AST · строки 4194–4209

```
4196 Объявляет — FText CurrentToolTipText = LOCTEXT("DetachPreviewActorTooltip", "Detach Preview from actor");
4198 Объявляет — TSharedPtr<SLevelViewport> ParentViewportPtr = ParentViewport.Pin();
4200 Если (ParentViewportPtr.IsValid())
4202   Если (ParentViewportPtr->IsActorPreviewDetached(PreviewActorPtr))
4204     Записывает в CurrentToolTipText значение LOCTEXT("AttachPreviewActorTooltip", "Attach Preview to actor")
4208 Возвращает CurrentToolTipText
```

<a id="sym-1053650"></a>

## SActorPreview::OnMouseEnter

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4212 · function

```
void SActorPreview::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 4212–4234

```
4214 Вызывает SCompoundWidget::OnMouseEnter( MyGeometry, MouseEvent )
4218 Если ( !FSlateApplication::Get().IsUsingHighPrecisionMouseMovment() )
4220   Если ( FadeSequence.IsPlaying() )
4222     Если ( FadeSequence.IsForward() )
4226       Вызывает FadeSequence.JumpToStart()
4229   Иначе
4231     Вызывает FadeSequence.PlayReverse(this->AsShared())
```

<a id="sym-1053651"></a>

## SActorPreview::OnMouseLeave

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4237 · function

```
void SActorPreview::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 4237–4264

```
4239 Вызывает SCompoundWidget::OnMouseLeave( MouseEvent )
4243 Если ( !FSlateApplication::Get().IsUsingHighPrecisionMouseMovment() )
4245   Если ( FadeSequence.IsPlaying() )
4247     Если ( FadeSequence.IsInReverse() )
4249       Вызывает FadeSequence.Reverse()
4252   Иначе
4254     Вызывает FadeSequence.Play(this->AsShared())
4259 Объявляет — TSharedPtr<SLevelViewport> ParentViewportPtr = ParentViewport.Pin();
4260 Если (ParentViewportPtr.IsValid())
4262   Вызывает ParentViewportPtr->OnPreviewSelectedCamerasChange()
```

<a id="sym-1053652"></a>

## SActorPreview::GetColorAndOpacity

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4267 · function

```
FLinearColor SActorPreview::GetColorAndOpacity() const
```

AST · строки 4267–4277

```
4269 Объявляет — FLinearColor Color = FLinearColor::White;
4271 Объявляет — const float HoveredOpacity = 0.4f;
4272 Объявляет — const float NonHoveredOpacity = 1.0f;
4274 Записывает в Color.A значение FMath::Lerp( HoveredOpacity, NonHoveredOpacity, FadeSequence.GetLerp() )
4276 Возвращает Color
```

<a id="sym-1053653"></a>

## SActorPreview::OnActorSelected

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4279 · function

```
void SActorPreview::OnActorSelected(UObject * InActor)
```

AST · строки 4279–4291

```
4281 Если (InActor && InActor == PreviewActorPtr && InActor->IsSelected())
4283   Объявляет — TSharedPtr<SLevelViewport> ParentViewportPtr = ParentViewport.Pin();
4284   Объявляет — const bool bIsPreviewPinned = ParentViewportPtr.IsValid() && ParentViewportPtr->IsActorPreviewPinned(PreviewActorPtr);
4286   Если (bIsPreviewPinned)
4288     Вызывает Highlight()
```

<a id="sym-1053654"></a>

## SActorPreview::Highlight

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4293 · function

```
void SActorPreview::Highlight()
```

AST · строки 4293–4297

```
4295 Вызывает HighlightSequence.JumpToStart()
4296 Вызывает HighlightSequence.Play(this->AsShared())
```

<a id="sym-1053655"></a>

## SActorPreview::GetBorderColorAndOpacity

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4299 · function

```
FSlateColor SActorPreview::GetBorderColorAndOpacity() const
```

AST · строки 4299–4313

```
4301 Объявляет — FLinearColor Color(0.f, 0.f, 0.f, 0.5f);
4303 Если (HighlightSequence.IsPlaying())
4305   Объявляет — static const FName SelectionColorName("SelectionColor");
4306   Объявляет — const FLinearColor SelectionColor = FAppStyle::Get().GetSlateColor(SelectionColorName).GetSpecifiedColor().CopyWithNewOpacity(0.5f);
4308   Объявляет — const float Interp = FMath::Sin(HighlightSequence.GetLerp()*6*PI) / 2 + 1;
4309   Записывает в Color значение FMath::Lerp(SelectionColor, Color, Interp)
4312 Возвращает Color
```

<a id="sym-1053656"></a>

## SActorPreview::OnReadText

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4315 · function

```
FText SActorPreview::OnReadText() const
```

AST · строки 4315–4325

```
4317 Если ( PreviewActorPtr.IsValid() )
4319   Возвращает FText::FromString(PreviewActorPtr.Get()->GetActorLabel())
4321 Иначе
4323   Возвращает FText::GetEmpty()
```

<a id="sym-1053657"></a>

## SActorPreview::OnFilmbackText

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4327 · function

```
FText SActorPreview::OnFilmbackText() const
```

AST · строки 4327–4339

```
4329 Если (PreviewActorPtr.IsValid())
4331   Объявляет — UActorComponent* ViewComponent = FLevelEditorViewportClient::FindViewComponentForActor(PreviewActorPtr.Get());
4332   Объявляет — UCameraComponent* CameraComponent = Cast<UCameraComponent>(ViewComponent);
4333   Если (CameraComponent)
4335     Возвращает CameraComponent->GetFilmbackText()
4338 Возвращает FText::GetEmpty()
```

<a id="sym-1053658"></a>

## SActorPreview::OnReadWidth

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4341 · function

```
FOptionalSize SActorPreview::OnReadWidth() const
```

AST · строки 4341–4365

```
4343 Объявляет — const float PreviewHeight = OnReadHeight().Get();
4346 Если (AActor* PreviewActor = PreviewActorPtr.Get())
4348   Объявляет — FMinimalViewInfo CameraInfo;
4349   Если (SLevelViewport::GetCameraInformationFromActor(PreviewActor, /*out*/ CameraInfo))
4351     Если (CameraInfo.bConstrainAspectRatio && (CameraInfo.AspectRatio > 0.0f))
4353       Возвращает PreviewHeight * CameraInfo.AspectRatio
4359 Если ( ParentViewport.IsValid() )
4361   Возвращает PreviewHeight * ParentViewport.Pin()->GetActiveViewport()->GetDesiredAspectRatio()
4364 Возвращает PreviewHeight * 1.7777f
```

<a id="sym-1053659"></a>

## SActorPreview::OnReadHeight

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4367 · function

```
FOptionalSize SActorPreview::OnReadHeight() const
```

AST · строки 4367–4381

```
4369 Объявляет — const float MinimumHeight = 32;
4371 Объявляет — const FIntPoint::IntType MaximumHeight = 428;
4373 Объявляет — const float PreviewScalingFactor = 0.06308f;
4375 Объявляет — FIntPoint::IntType ParentHeight = MaximumHeight;
4376 Если ( ParentViewport.IsValid() )
4378   Записывает в ParentHeight значение ParentViewport.Pin()->GetActiveViewport()->GetSizeXY().Y
4380 Возвращает FMath::Clamp( GetDefault<ULevelEditorViewportSettings>()->CameraPreviewSize * static_cast<float>(ParentHeight) * PreviewScalingFactor, MinimumHeight, MaximumHeight )
```

<a id="sym-1053660"></a>

## SActorPreview::OnReadTextWidth

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4383 · function

```
float SActorPreview::OnReadTextWidth() const
```

AST · строки 4383–4386

```
4385 Возвращает OnReadWidth().Get() - (PreviewTextPadding*2.0f)
```

<a id="sym-1053661"></a>

## SLevelViewport::PreviewActors

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4388 · function

```
void SLevelViewport::PreviewActors(const TArray<AActor * > & InActorsToPreview,const bool bPreviewInDesktopViewport)
```

AST с фрагментами · строки 4388–4606

```
4390 Объявляет — TArray< AActor* > ActorsToPreview(InActorsToPreview);
4392 Объявляет — TArray< AActor* > NewActorsToPreview;
4393 Объявляет — TArray< AActor* > ActorsToStopPreviewing;
4394 Перебор — for (TWeakObjectPtr<AActor> Actor : AlwaysPreviewActors)
4396   Объявляет — AActor *CurActor = Actor.Get();
4397   Если (CurActor != nullptr)
4399     Вызывает ActorsToPreview.AddUnique(CurActor)
4404 Цикл — for( auto ActorPreviewIt = ActorPreviews.CreateConstIterator(); ActorPreviewIt; ++ActorPreviewIt )
4406   Объявляет — auto ExistingActor = ActorPreviewIt->Actor.Get();
4407   Если ( ExistingActor != nullptr )
4409     Объявляет — auto bShouldKeepActor = false;
4410     Цикл — for( auto ActorIt = ActorsToPreview.CreateConstIterator(); ActorIt; ++ActorIt )
4412       Объявляет — auto CurActor = *ActorIt;
4413       Если ( CurActor != nullptr && CurActor == ExistingActor )
4415         Записывает в bShouldKeepActor значение true
4416         Выходит из ближайшего цикла или switch — break;
4420     Если ( !bShouldKeepActor )
4423       Вызывает ActorsToStopPreviewing.AddUnique( ExistingActor )
4429 Цикл — for( auto ActorIt = ActorsToPreview.CreateConstIterator(); ActorIt; ++ActorIt )
4431   Объявляет — auto CurActor = *ActorIt;
4434   Объявляет — auto bIsAlreadyPreviewed = false;
4435   Цикл — for( auto ExistingPreviewIt = ActorPreviews.CreateConstIterator(); ExistingPreviewIt; ++ExistingPreviewIt )
4438     Объявляет — auto ExistingActor = ExistingPreviewIt->Actor.Get();
4439     Если ( ExistingActor != nullptr && CurActor == ExistingActor )
4442       Записывает в bIsAlreadyPreviewed значение true
4443       Выходит из ближайшего цикла или switch — break;
4447   Если ( !bIsAlreadyPreviewed )
4450     Вызывает NewActorsToPreview.Add( CurActor )
4456 Цикл — for( int32 PreviewIndex = 0; PreviewIndex < ActorPreviews.Num(); ++PreviewIndex )
4458   Объявляет — AActor* ExistingActor = ActorPreviews[PreviewIndex].Actor.Get();
4459   Если ( ExistingActor == nullptr )
4462     Вызывает RemoveActorPreview( PreviewIndex-- , nullptr, bPreviewInDesktopViewport)
4464   Иначе
4466     Если ( !ActorPreviews[PreviewIndex].bIsPinned )
4468       Цикл — for( auto ActorIt = ActorsToStopPreviewing.CreateConstIterator(); ActorIt; ++ActorIt )
4470         Объявляет — auto CurActor = *ActorIt;
4471         Если ( ExistingActor == CurActor )
4475           Вызывает RemoveActorPreview( PreviewIndex-- , CurActor, bPreviewInDesktopViewport)
4476           Выходит из ближайшего цикла или switch — break;
4484 Если ( NewActorsToPreview.Num() > 0 )
4486   Перебор — for (AActor* CurActor : NewActorsToPreview)
4488     Объявляет — TSharedPtr<SWidget> CustomPreviewContent;
4489     Если (UActorComponent* PreviewComp = FLevelEditorViewportClient::FindViewComponentForActor(CurActor))
4491       Записывает в CustomPreviewContent значение PreviewComp->GetCustomEditorPreviewWidget()
4493     Объявляет — const bool bNeedsLevelViewport = !CustomPreviewContent.IsValid();
4495     Объявляет — TSharedPtr<FLevelEditorViewportClient> ActorPreviewLevelViewportClient;
4496     Если (bNeedsLevelViewport)
4498       Записывает в ActorPreviewLevelViewportClient значение MakeShareable(new FLevelEditorViewportClient(SharedThis(this)))
4505       Записывает в ActorPreviewLevelViewportClient->ParentLevelEditor значение ParentLevelEditor.Pin()
4507       Записывает в ActorPreviewLevelViewportClient->ViewportType значение LVT_Perspective
4508       Записывает в ActorPreviewLevelViewportClient->bSetListenerPosition значение false
4511       Записывает в ActorPreviewLevelViewportClient->bDrawAxes значение false
4515       Записывает в ActorPreviewLevelViewportClient->EngineShowFlags значение FEngineShowFlags(ESFIM_Game)
4516       Вызывает ActorPreviewLevelViewportClient->EngineShowFlags.SetSelection(true)
4517       Записывает в ActorPreviewLevelViewportClient->LastEngineShowFlags значение FEngineShowFlags(ESFIM_Editor)
4518       Если (!bPreviewInDesktopViewport)
4520         Записывает в ActorPreviewLevelViewportClient->EngineShowFlags.Tonemapper значение false
4524       Вызывает ActorPreviewLevelViewportClient->SetViewMode(VMI_Unknown)
4527       Записывает в ActorPreviewLevelViewportClient->bDisableInput значение true
4530       Вызывает ActorPreviewLevelViewportClient->SetAllowCinematicControl( false )
4534       Вызывает ActorPreviewLevelViewportClient->VisibilityDelegate.BindSP(this, &SLevelViewport::IsVisible)
4538       Вызывает ActorPreviewLevelViewportClient->SetActorLock(CurActor)
4539       Вызывает ActorPreviewLevelViewportClient->UpdateViewForLockedActor()
4542       Если (CurActor->GetWorld()->IsGameWorld())
4544         Вызывает ActorPreviewLevelViewportClient->SetIsSimulateInEditorViewport(true)
4548     Объявляет — TSharedPtr< SActorPreview > ActorPreviewWidget;
4549     Если (CustomPreviewContent.IsValid())
4551       Операция — SAssignNew(ActorPreviewWidget, SActorPreview) .PreviewActor(CurActor) .ParentViewport(SharedThis(this)) .IsInteractive(true) .Content() [ CustomPreviewContent.ToSharedRef() ]
4560     Иначе
4562       Вызывает SAssignNew(ActorPreviewWidget, SActorPreview) .PreviewActor(CurActor) .ParentViewport(SharedThis(this))
4567     Объявляет — TSharedPtr<FSceneViewport> ActorPreviewSceneViewport;
4568     Если (bNeedsLevelViewport)
4570       Объявляет — TSharedPtr<SViewport> ActorPreviewViewportWidget = ActorPreviewWidget->GetViewportWidget();
4571       Вызывает ensure(ActorPreviewViewportWidget.IsValid())
4572       Записывает в ActorPreviewSceneViewport значение FSceneViewport::Create(ActorPreviewLevelViewportClient, ActorPreviewViewportWidget)
4575     Объявляет — FViewportActorPreview& NewActorPreview = *new( ActorPreviews ) FViewportActorPreview;
4576     Записывает в NewActorPreview.Actor значение CurActor
4577     Записывает в NewActorPreview.LevelViewportClient значение ActorPreviewLevelViewportClient
4578     Записывает в NewActorPreview.SceneViewport значение ActorPreviewSceneViewport
4579     Записывает в NewActorPreview.PreviewWidget значение ActorPreviewWidget
4580     Записывает в NewActorPreview.bIsPinned значение false
4584     Объявляет — IVREditorModule& VREditorModule = IVREditorModule::Get();
4585     Если (!bPreviewInDesktopViewport)
4587       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS VREditorModule.UpdateActorPreview( NewActorPreview.PreviewWidget.ToSharedRef(), ActorPreviews.Num()-1, CurActor);
4589       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
4591     Иначе
4593       Операция — ActorPreviewHorizontalBox->AddSlot() .AutoWidth() [ ActorPreviewWidget.ToSharedRef() ]
4604   Вызывает UpdateActorPreviewViewports()
```

<a id="sym-1053662"></a>

## SLevelViewport::IsActorAlwaysPreview

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4608 · function

```
bool SLevelViewport::IsActorAlwaysPreview(TWeakObjectPtr<AActor> Actor) const
```

Возвращает результат AlwaysPreviewActors.Contains с аргументами Actor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4608–4611

```
4610 Возвращает AlwaysPreviewActors.Contains(Actor)
```

<a id="sym-1053663"></a>

## SLevelViewport::SetActorAlwaysPreview

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4613 · function

```
void SLevelViewport::SetActorAlwaysPreview(TWeakObjectPtr<AActor> PreviewActor,bool bAlwaysPreview)
```

AST · строки 4613–4625

```
4615 Если (!IsActorAlwaysPreview(PreviewActor) && bAlwaysPreview)
4617   Вызывает AlwaysPreviewActors.Add(PreviewActor)
4618   Записывает в bNeedToUpdatePreviews значение true
4620 Иначе
4620   Если (IsActorAlwaysPreview(PreviewActor) && !bAlwaysPreview)
4622     Вызывает AlwaysPreviewActors.Remove(PreviewActor)
4623     Записывает в bNeedToUpdatePreviews значение true
```

<a id="sym-1053664"></a>

## SLevelViewport::ToggleActorPreviewIsPinned

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4627 · function

```
void SLevelViewport::ToggleActorPreviewIsPinned(TWeakObjectPtr<AActor> ActorToTogglePinned)
```

AST · строки 4627–4644

```
4629 Если (ActorToTogglePinned.IsValid())
4631   Объявляет — AActor* ActorToTogglePinnedPtr = ActorToTogglePinned.Get();
4633   Перебор — for (FViewportActorPreview& ActorPreview : ActorPreviews)
4635     Если ( ActorPreview.Actor.IsValid() )
4637       Если ( ActorToTogglePinnedPtr == ActorPreview.Actor.Get() )
4639         Вызывает ActorPreview.ToggleIsPinned()
```

<a id="sym-1053665"></a>

## SLevelViewport::ToggleActorPreviewIsPanelDetached

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4646 · function

```
void SLevelViewport::ToggleActorPreviewIsPanelDetached(TWeakObjectPtr<AActor> PreviewActor)
```

AST с фрагментами · строки 4646–4670

```
4648 Если (PreviewActor.IsValid())
4650   Объявляет — AActor* PreviewActorPtr = PreviewActor.Get();
4652   Перебор — for (FViewportActorPreview& ActorPreview : ActorPreviews)
4654     Если (ActorPreview.Actor.IsValid())
4656       Если (PreviewActorPtr == ActorPreview.Actor.Get())
4658         Вызывает ActorPreview.ToggleIsPanelDetached()
4659         Объявляет — IVREditorModule& VREditorModule = IVREditorModule::Get();
4660         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS //Disable current actor preview VREditorModule.UpdateActorPreview(SNullWidget::NullWidget, ActorPreviews.Num() - 1, PreviewActor.Get(), !ActorPreview.bIsPanelDetached);
4664         Вызывает VREditorModule.UpdateActorPreview(ActorPreview.PreviewWidget.ToSharedRef(), ActorPreviews.Num() - 1, PreviewActor.Get(), ActorPreview.bIsPanelDetached)
4665         Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1053666"></a>

## SLevelViewport::IsActorPreviewPinned

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4674 · function

```
bool SLevelViewport::IsActorPreviewPinned(TWeakObjectPtr<AActor> PreviewActor)
```

AST · строки 4674–4693

```
4676 Если (PreviewActor.IsValid())
4678   Объявляет — AActor* PreviewActorPtr = PreviewActor.Get();
4680   Перебор — for (FViewportActorPreview& ActorPreview : ActorPreviews)
4682     Если ( ActorPreview.Actor.IsValid() )
4684       Если ( PreviewActorPtr == ActorPreview.Actor.Get() )
4686         Возвращает ActorPreview.bIsPinned
4692 Возвращает false
```

<a id="sym-1053667"></a>

## SLevelViewport::IsActorPreviewDetached

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4695 · function

```
bool SLevelViewport::IsActorPreviewDetached(TWeakObjectPtr<AActor> PreviewActor)
```

AST · строки 4695–4714

```
4697 Если (PreviewActor.IsValid())
4699   Объявляет — AActor* PreviewActorPtr = PreviewActor.Get();
4701   Перебор — for (FViewportActorPreview& ActorPreview : ActorPreviews)
4703     Если (ActorPreview.Actor.IsValid())
4705       Если (PreviewActorPtr == ActorPreview.Actor.Get())
4707         Возвращает ActorPreview.bIsPanelDetached
4713 Возвращает false
```

<a id="sym-1053668"></a>

## SLevelViewport::UpdateActorPreviewViewports

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4716 · function

```
void SLevelViewport::UpdateActorPreviewViewports()
```

AST · строки 4716–4740

```
4719 Цикл — for( int32 PreviewIndex = 0; PreviewIndex < ActorPreviews.Num(); ++PreviewIndex )
4721   Объявляет — AActor* ExistingActor = ActorPreviews[PreviewIndex].Actor.Get();
4722   Если (ExistingActor && LevelViewportClient->IsActorLocked(ExistingActor))
4724     Вызывает RemoveActorPreview( PreviewIndex-- )
4729 Перебор — for(const FViewportActorPreview& CurActorPreview : ActorPreviews)
4731   Если (CurActorPreview.LevelViewportClient.IsValid())
4733     Вызывает CurActorPreview.LevelViewportClient->SetRealtime(LevelViewportClient->IsRealtime())
4734     Записывает в CurActorPreview.LevelViewportClient->bDrawBaseInfo значение LevelViewportClient->bDrawBaseInfo
4735     Записывает в CurActorPreview.LevelViewportClient->bDrawVertices значение LevelViewportClient->bDrawVertices
4736     Вызывает CurActorPreview.LevelViewportClient->EngineShowFlags.SetSelectionOutline(LevelViewportClient->EngineShowFlags.SelectionOutline)
4737     Вызывает CurActorPreview.LevelViewportClient->EngineShowFlags.SetCompositeEditorPrimitives(LevelViewportClient->EngineShowFlags.CompositeEditorPrimitives)
```

<a id="sym-1053669"></a>

## SLevelViewport::OnPreviewSelectedCamerasChange

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4742 · function

```
void SLevelViewport::OnPreviewSelectedCamerasChange()
```

AST с фрагментами · строки 4742–4758

```
4744 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bPreviewInDesktopViewport = !IVREditorModule::Get().IsVREditorModeActive();
4746 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Check to see if previewing selected cameras is enabled and if we're the active level viewport client. if (GetDefault<ULevelEditorViewportSettings>()->bPreviewSelectedCameras && GCurrentLevelEditingViewportClient == LevelViewportClient.Get())
4751 Вызывает PreviewSelectedCameraActors(bPreviewInDesktopViewport)
4753 Операция — else { // We're either not the active viewport client or preview selected cameras option is disabled, so remove any existing previewed actors PreviewActors(TArray<AActor*>(), bPreviewInDesktopViewport); }
```

<a id="sym-1053670"></a>

## SLevelViewport::GetCurrentScreenPercentageText

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4760 · function

```
FText SLevelViewport::GetCurrentScreenPercentageText() const
```

AST · строки 4760–4763

```
4762 Возвращает FText::FromString(FString::Printf(TEXT("%3d%%"), int32(GetLevelViewportClient().GetPreviewScreenPercentage())))
```

<a id="sym-1053671"></a>

## SLevelViewport::GetSelectedActorsCurrentLevelTextVisibility

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4765 · function

```
EVisibility SLevelViewport::GetSelectedActorsCurrentLevelTextVisibility() const
```

AST · строки 4765–4778

```
4767 Объявляет — EVisibility ContentVisibility = OnGetViewportContentVisibility();
4768 Если (ContentVisibility == EVisibility::Visible)
4770   Записывает в ContentVisibility значение EVisibility::SelfHitTestInvisible
4772 Возвращает (&GetLevelViewportClient() == GCurrentLevelEditingViewportClient) && (GEditor->GetSelectedActorCount() > 0) && !IsPlayInEditorViewportActive() && GetWorld() && GetWorld()->GetCurrentLevel() && GetWorld()->GetCurrentLevel()->OwningWorld->GetLevels().Num() > 1 && !GetWorld()->IsPartitionedWorld() ? ContentVisibility : EVisibility::Collapsed
```

<a id="sym-1053672"></a>

## SLevelViewport::GetSelectedActorsCurrentLevelText

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4780 · function

```
FText SLevelViewport::GetSelectedActorsCurrentLevelText(bool bDrawOnlyLabel) const
```

AST · строки 4780–4847

```
4783 Объявляет — FText LabelName;
4784 Объявляет — FText CurrentLevelName;
4787 Если (ActiveViewport.IsValid() && (&GetLevelViewportClient() == GCurrentLevelEditingViewportClient) && GetWorld())
4789   Если (ActiveViewport->GetPlayInEditorIsSimulate() || !ActiveViewport->GetClient()->GetWorld()->IsGameWorld())
4791     Если (bDrawOnlyLabel)
4793       Записывает в LabelName значение LOCTEXT("SelectedActorsCurrentLevelLabel", "Selected Actor(s) in")
4795     Иначе
4797       Объявляет — ULevel* LevelToMakeCurrent = nullptr;
4801       Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
4803         Объявляет — AActor* Actor = static_cast<AActor*>(*It);
4804         Вызывает checkSlow(Actor->IsA(AActor::StaticClass()))
4806         Объявляет — ULevel* ActorLevel = Actor->GetLevel();
4808         Если (!LevelToMakeCurrent)
4811           Записывает в LevelToMakeCurrent значение ActorLevel
4813         Иначе
4813           Если (LevelToMakeCurrent != ActorLevel)
4816             Записывает в LevelToMakeCurrent значение nullptr
4817             Выходит из ближайшего цикла или switch — break;
4821       Объявляет — FText ActualLevelName = LOCTEXT("MultipleLevelValues", "Multiple Levels");
4822       Если (LevelToMakeCurrent)
4824         Записывает в ActualLevelName значение FText::FromName(FPackageName::GetShortFName(LevelToMakeCurrent->GetOutermost()->GetFName()))
4826       Если (LevelToMakeCurrent == GetWorld()->PersistentLevel)
4829         Объявляет — FFormatNamedArguments Args;
4830         Вызывает Args.Add(TEXT("ActualLevelName"), ActualLevelName)
4831         Записывает в CurrentLevelName значение FText::Format(LOCTEXT("LevelName", "{0} (Persistent)"), ActualLevelName)
4833       Иначе
4835         Записывает в CurrentLevelName значение ActualLevelName
4839     Если (bDrawOnlyLabel)
4841       Возвращает LabelName
4846 Возвращает CurrentLevelName
```

<a id="sym-1053673"></a>

## SLevelViewport::GetCurrentScreenPercentageVisibility

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4849 · function

```
EVisibility SLevelViewport::GetCurrentScreenPercentageVisibility() const
```

AST · строки 4849–4856

```
4851 Объявляет — bool Visible = !IsPlayInEditorViewportActive() && GetLevelViewportClient().SupportsPreviewResolutionFraction() && GetLevelViewportClient().GetPreviewScreenPercentage() > 100;
4855 Возвращает Visible ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1053674"></a>

## SLevelViewport::OnSetViewportConfiguration

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4858 · function

```
void SLevelViewport::OnSetViewportConfiguration(FName ConfigurationName)
```

AST · строки 4858–4871

```
4860 Объявляет — TSharedPtr<FLevelViewportLayout> LayoutPinned = ParentLayout.Pin();
4861 Если (LayoutPinned.IsValid())
4863   Объявляет — TSharedPtr<FEditorViewportTabContent> ViewportTabPinned = LayoutPinned->GetParentTabContent().Pin();
4864   Если (ViewportTabPinned.IsValid())
4866     Вызывает ViewportTabPinned->SetViewportConfiguration(ConfigurationName)
4867     Вызывает FSlateApplication::Get().DismissAllMenus()
4868     Вызывает UToolMenus::Get()->CleanupStaleWidgetsNextTick(true)
```

<a id="sym-1053675"></a>

## SLevelViewport::IsViewportConfigurationSet

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4873 · function

```
bool SLevelViewport::IsViewportConfigurationSet(FName ConfigurationName) const
```

AST · строки 4873–4885

```
4875 Объявляет — TSharedPtr<FLevelViewportLayout> LayoutPinned = ParentLayout.Pin();
4876 Если (LayoutPinned.IsValid())
4878   Объявляет — TSharedPtr<FEditorViewportTabContent> ViewportTabPinned = LayoutPinned->GetParentTabContent().Pin();
4879   Если (ViewportTabPinned.IsValid())
4881     Возвращает ViewportTabPinned->IsViewportConfigurationSet(ConfigurationName)
4884 Возвращает false
```

<a id="sym-1053676"></a>

## SLevelViewport::GetViewportTypeWithinLayout

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4887 · function

```
FName SLevelViewport::GetViewportTypeWithinLayout() const
```

AST · строки 4887–4899

```
4889 Объявляет — TSharedPtr<FLevelViewportLayout> LayoutPinned = ParentLayout.Pin();
4890 Если (LayoutPinned.IsValid() && !ConfigKey.IsNone())
4892   Объявляет — TSharedPtr<ILevelViewportLayoutEntity> Entity = StaticCastSharedPtr<ILevelViewportLayoutEntity>(LayoutPinned->GetViewports().FindRef(ConfigKey));
4893   Если (Entity.IsValid())
4895     Возвращает Entity->GetType()
4898 Возвращает "Default"
```

<a id="sym-1053677"></a>

## SLevelViewport::SetViewportTypeWithinLayout

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4901 · function

```
void SLevelViewport::SetViewportTypeWithinLayout(FName InLayoutType)
```

AST · строки 4901–4922

```
4903 Объявляет — TSharedPtr<FLevelViewportLayout> LayoutPinned = ParentLayout.Pin();
4904 Если (LayoutPinned.IsValid() && !ConfigKey.IsNone())
4907   Объявляет — TSharedPtr<FEditorViewportTabContent> ViewportTabPinned = LayoutPinned->GetParentTabContent().Pin();
4908   Если (!ViewportTabPinned)
4910     Завершает вызов без значения
4913   Вызывает ViewportTabPinned->SaveConfig()
4915   Объявляет — const FString& IniSection = FLayoutSaveRestore::GetAdditionalLayoutConfigIni();
4916   Вызывает GConfig->SetString( *IniSection, *( ConfigKey.ToString() + TEXT(".TypeWithinLayout") ), *InLayoutType.ToString(), GEditorPerProjectIni )
4919   Вызывает ViewportTabPinned->RefreshViewportConfiguration()
4920   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1053678"></a>

## SLevelViewport::ToggleViewportTypeActivationWithinLayout

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4924 · function

```
void SLevelViewport::ToggleViewportTypeActivationWithinLayout(FName InLayoutType)
```

AST с фрагментами · строки 4924–4932

```
4926 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (GetViewportTypeWithinLayout() != InLayoutType)
4929 Вызывает SetViewportTypeWithinLayout(InLayoutType)
4931 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1053679"></a>

## SLevelViewport::IsViewportTypeWithinLayoutEqual

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4934 · function

```
bool SLevelViewport::IsViewportTypeWithinLayoutEqual(FName InLayoutType)
```

AST с фрагментами · строки 4934–4939

```
4936 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetViewportTypeWithinLayout() == InLayoutType;
4938 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1053680"></a>

## SLevelViewport::StartPlayInEditorSession

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4941 · function

```
void SLevelViewport::StartPlayInEditorSession(UGameViewportClient * InPlayClient,const bool bInSimulateInEditor)
```

AST · строки 4941–5029

```
4943 Вызывает check( !HasPlayInEditorViewport() )
4945 Вызывает check( !InactiveViewport.IsValid() )
4948 Вызывает check( ActiveViewport->GetClient() == LevelViewportClient.Get() )
4950 Вызывает LevelViewportClient->PrepareCameraForPIE()
4952 Записывает в PlayClient значение InPlayClient
4955 Объявляет — FOverrideInputKeyHandler& PlayInputKeyOverride = PlayClient->OnOverrideInputKey();
4956 Если (PlayInputKeyOverride.IsBound())
4959   Объявляет — FOverrideInputKeyHandler OldHandler = PlayInputKeyOverride;
4960   Вызывает PlayInputKeyOverride.BindLambda([WeakThis = SharedThis(this).ToWeakPtr(), OldHandler](FInputKeyEventArgs& Args) { if (OldHandler.IsBound() && OldHandler.Execute(Args)) { return true; } if (TSharedPtr<SLevelViewport> Viewport = WeakThis.Pin()) { return Viewport->OnPIEViewportInputOverride(Args); } return false; })
4973 Иначе
4975   Вызывает PlayInputKeyOverride.BindSP(this, &SLevelViewport::OnPIEViewportInputOverride)
4979 Записывает в InactiveViewport значение ActiveViewport
4981 Записывает в InactiveViewportWidgetEditorContent значение ViewportWidget->GetContent()
4985 Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::SetDirectly)
4988 Вызывает EditorDebugCanvas->SetSceneViewport(nullptr)
4989 Вызывает ViewportOverlay->RemoveSlot(0)
4991 Записывает в ActiveViewport значение FSceneViewport::Create(PlayClient.Get(), ViewportWidget.ToSharedRef())
4992 Вызывает ActiveViewport->SetPlayInEditorViewport( true )
4995 Вызывает ActiveViewport->SetPlayInEditorGetsMouseControl(GetDefault<ULevelEditorPlaySettings>()->GameGetsMouseControl)
4996 Вызывает ActiveViewport->SetPlayInEditorIsSimulate(bInSimulateInEditor)
4998 Вызывает ActiveViewport->OnPlayWorldViewportSwapped( *InactiveViewport )
5000 Вызывает LevelViewportClient->AddRealtimeOverride(false, LOCTEXT("LevelViewport_RealTimeDisableOnPie", "Disable LevelViewport Realtime for PIE"))
5003 Вызывает FSlateApplication::Get().RegisterGameViewport(ViewportWidget.ToSharedRef() )
5005 Объявляет — ULevelEditorPlaySettings const* EditorPlayInSettings = GetDefault<ULevelEditorPlaySettings>();
5006 Вызывает check(EditorPlayInSettings)
5009 Записывает в ViewTransitionType значение EViewTransition::StartingPlayInEditor
5010 Записывает в ViewTransitionAnim значение FCurveSequence( 0.0f, 1.5f, ECurveEaseFunction::CubicOut )
5011 Записывает в bViewTransitionAnimPending значение true
5012 Если (EditorPlayInSettings->EnablePIEEnterAndExitSounds)
5014   Вызывает GEditor->PlayEditorSound(TEXT("/Engine/EditorSounds/GamePreview/StartPlayInEditor_Cue.StartPlayInEditor_Cue"))
5017 Записывает в bPIEHasFocus значение ActiveViewport->HasMouseCapture()
5019 Вызывает GEngine->BroadcastLevelActorListChanged()
5022 Объявляет — UEditorEngine* Editor = CastChecked<UEditorEngine>(GEngine);
5024 Записывает в PIEPreviewFeatureLevelChangedHandle значение Editor->OnPreviewShaderPlatformChanged().AddLambda([InPlayClient](EShaderPlatform NewShaderPlatform) { InPlayClient->GetWorld()->ShaderPlatformChanged(NewShaderPlatform, true); })
```

<a id="sym-1053681"></a>

## SLevelViewport::StartPlayInEditorSession::__anon7d32f0cf1b02

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 4961 · function

```
SLevelViewport::StartPlayInEditorSession::__anon7d32f0cf1b02(FInputKeyEventArgs& Args)
```

Лямбда AST · строки 4961–4971

```
4960 Захват лямбды — [WeakThis = SharedThis(this).ToWeakPtr(), OldHandler]
4962 Если (OldHandler.IsBound() && OldHandler.Execute(Args))
4964   Возвращает true
4966 Если (TSharedPtr<SLevelViewport> Viewport = WeakThis.Pin())
4968   Возвращает Viewport->OnPIEViewportInputOverride(Args)
4970 Возвращает false
```

<a id="sym-1053682"></a>

## SLevelViewport::StartPlayInEditorSession::__anon7d32f0cf1c02

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5025 · function

```
SLevelViewport::StartPlayInEditorSession::__anon7d32f0cf1c02(EShaderPlatform NewShaderPlatform)
```

Лямбда AST · строки 5025–5027

```
5024 Захват лямбды — [InPlayClient]
5026 Вызывает InPlayClient->GetWorld()->ShaderPlatformChanged(NewShaderPlatform, true)
```

<a id="sym-1053683"></a>

## SLevelViewport::GetMouseCaptureLabelVisibility

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5031 · function

```
EVisibility SLevelViewport::GetMouseCaptureLabelVisibility() const
```

AST · строки 5031–5044

```
5033 Если (GEditor->PlayWorld)
5036   Объявляет — auto const TargetPlayer = GEngine->GetLocalPlayerFromControllerId(GEditor->PlayWorld, 0);
5037   Если (TargetPlayer && TargetPlayer->PlayerController && !TargetPlayer->PlayerController->ShouldShowMouseCursor())
5039     Возвращает EVisibility::HitTestInvisible
5043 Возвращает EVisibility::Collapsed
```

<a id="sym-1053684"></a>

## SLevelViewport::GetMouseCaptureLabelColorAndOpacity

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5046 · function

```
FLinearColor SLevelViewport::GetMouseCaptureLabelColorAndOpacity() const
```

AST · строки 5046–5065

```
5048 Объявляет — static const FName DefaultForegroundName("DefaultForeground");
5050 Объявляет — FSlateColor SlateColor = FAppStyle::GetSlateColor(DefaultForegroundName);
5051 Объявляет — FLinearColor Col = SlateColor.IsColorSpecified() ? SlateColor.GetSpecifiedColor() : FLinearColor::White;
5053 Объявляет — float Alpha = 0.0f;
5055 Если (ViewTransitionAnim.IsPlaying() && ViewTransitionType == EViewTransition::StartingPlayInEditor)
5057   Записывает в Alpha значение ViewTransitionAnim.GetLerp()
5059 Иначе
5059   Если (PIEOverlayAnim.IsPlaying())
5061     Записывает в Alpha значение 1.0f - PIEOverlayAnim.GetLerp()
5064 Возвращает Col.CopyWithNewOpacity(Alpha)
```

<a id="sym-1053685"></a>

## SLevelViewport::GetMouseCaptureLabelText

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5067 · function

```
FText SLevelViewport::GetMouseCaptureLabelText() const
```

AST · строки 5067–5087

```
5069 Если (ActiveViewport->HasMouseCapture())
5072   Объявляет — static FInputChord Chord(EKeys::F1, EModifierKey::Shift);
5073   Объявляет — TSharedPtr<FUICommandInfo> UICommand = FInputBindingManager::Get().FindCommandInContext(TEXT("PlayWorld"), TEXT("GetMouseControl"));
5074   Если (UICommand.IsValid() && UICommand->GetFirstValidChord()->IsValidChord())
5077     Записывает в Chord значение UICommand->GetFirstValidChord().Get()
5079   Объявляет — FFormatNamedArguments Args;
5080   Вызывает Args.Add(TEXT("InputText"), Chord.GetInputText())
5081   Возвращает FText::Format( LOCTEXT("ShowMouseCursorLabel", "{InputText} for Mouse Cursor"), Args )
5083 Иначе
5085   Возвращает LOCTEXT("GameMouseControlLabel", "Click for Mouse Control")
```

<a id="sym-1053686"></a>

## SLevelViewport::ShowMouseCaptureLabel

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5089 · function

```
void SLevelViewport::ShowMouseCaptureLabel(ELabelAnchorMode AnchorMode)
```

AST · строки 5089–5129

```
5091 Операция — static_assert((EVerticalAlignment)((ELabelAnchorMode::LabelAnchorMode_TopLeft / 3) + 1) == EVerticalAlignment::VAlign_Top && (EHorizontalAlignment)((ELabelAnchorMode::LabelAnchorMode_TopLeft % 3) + 1) == EHorizontalAlignment::HAlign_Left, "Alignment from ELabelAnchorMode error.");
5092 Операция — static_assert((EVerticalAlignment)((ELabelAnchorMode::LabelAnchorMode_TopCenter / 3) + 1) == EVerticalAlignment::VAlign_Top && (EHorizontalAlignment)((ELabelAnchorMode::LabelAnchorMode_TopCenter % 3) + 1) == EHorizontalAlignment::HAlign_Center, "Alignment from ELabelAnchorMode error.");
5093 Операция — static_assert((EVerticalAlignment)((ELabelAnchorMode::LabelAnchorMode_TopRight / 3) + 1) == EVerticalAlignment::VAlign_Top && (EHorizontalAlignment)((ELabelAnchorMode::LabelAnchorMode_TopRight % 3) + 1) == EHorizontalAlignment::HAlign_Right, "Alignment from ELabelAnchorMode error.");
5095 Операция — static_assert((EVerticalAlignment)((ELabelAnchorMode::LabelAnchorMode_CenterLeft / 3) + 1) == EVerticalAlignment::VAlign_Center && (EHorizontalAlignment)((ELabelAnchorMode::LabelAnchorMode_CenterLeft % 3) + 1) == EHorizontalAlignment::HAlign_Left, "Alignment from ELabelAnchorMode error.");
5096 Операция — static_assert((EVerticalAlignment)((ELabelAnchorMode::LabelAnchorMode_Centered / 3) + 1) == EVerticalAlignment::VAlign_Center && (EHorizontalAlignment)((ELabelAnchorMode::LabelAnchorMode_Centered % 3) + 1) == EHorizontalAlignment::HAlign_Center, "Alignment from ELabelAnchorMode error.");
5097 Операция — static_assert((EVerticalAlignment)((ELabelAnchorMode::LabelAnchorMode_CenterRight / 3) + 1) == EVerticalAlignment::VAlign_Center && (EHorizontalAlignment)((ELabelAnchorMode::LabelAnchorMode_CenterRight % 3) + 1) == EHorizontalAlignment::HAlign_Right, "Alignment from ELabelAnchorMode error.");
5099 Операция — static_assert((EVerticalAlignment)((ELabelAnchorMode::LabelAnchorMode_BottomLeft / 3) + 1) == EVerticalAlignment::VAlign_Bottom && (EHorizontalAlignment)((ELabelAnchorMode::LabelAnchorMode_BottomLeft % 3) + 1) == EHorizontalAlignment::HAlign_Left, "Alignment from ELabelAnchorMode error.");
5100 Операция — static_assert((EVerticalAlignment)((ELabelAnchorMode::LabelAnchorMode_BottomCenter / 3) + 1) == EVerticalAlignment::VAlign_Bottom && (EHorizontalAlignment)((ELabelAnchorMode::LabelAnchorMode_BottomCenter % 3) + 1) == EHorizontalAlignment::HAlign_Center, "Alignment from ELabelAnchorMode error.");
5101 Операция — static_assert((EVerticalAlignment)((ELabelAnchorMode::LabelAnchorMode_BottomRight / 3) + 1) == EVerticalAlignment::VAlign_Bottom && (EHorizontalAlignment)((ELabelAnchorMode::LabelAnchorMode_BottomRight % 3) + 1) == EHorizontalAlignment::HAlign_Right, "Alignment from ELabelAnchorMode error.");
5103 Объявляет — EVerticalAlignment VAlign = (EVerticalAlignment)((AnchorMode/3)+1);
5104 Объявляет — EHorizontalAlignment HAlign = (EHorizontalAlignment)((AnchorMode%3)+1);
5107 Операция — ViewportOverlay->AddSlot() .HAlign(HAlign) .VAlign(VAlign) [ SAssignNew( PIEOverlayBorder, SBorder ) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .Visibility(this, &SLevelViewport::GetMouseCaptureLabelVisibility) .ColorAndOpacity( this, &SLevelViewport::GetMouseCaptureLabelColorAndOpacity ) .ForegroundColor( FLinearColor::White ) .Padding(15.0f) [ SNew( SButton ) .ButtonStyle( FAppStyle::Get(), "EditorViewportToolBar.MenuButton" ) .IsFocusable(false) .ButtonColorAndOpacity( FSlateColor(FLinearColor::Black) ) .ForegroundColor( FLinearColor::White ) [ BuildMouseCaptureWidget() ] ] ]
```

<a id="sym-1053687"></a>

## SLevelViewport::BuildMouseCaptureWidget

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5131 · function

```
TSharedRef<SWidget> SLevelViewport::BuildMouseCaptureWidget()
```

AST · строки 5131–5158

```
5133 Возвращает SNew( SHorizontalBox ) + SHorizontalBox::Slot() .MaxWidth(32.f) .VAlign(VAlign_Center) .Padding(0.0f, 2.0f, 2.0f, 2.0f) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .MaxHeight(16.f) [ SNew(SImage) .Image(FAppStyle::GetBrush("LevelViewport.CursorIcon")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(2.0f, 2.0f) [ SNew(STextBlock) .Text(this, &SLevelViewport::GetMouseCaptureLabelText) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FLinearColor::White) ]
```

<a id="sym-1053688"></a>

## SLevelViewport::HideMouseCaptureLabel

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5160 · function

```
void SLevelViewport::HideMouseCaptureLabel()
```

AST · строки 5160–5167

```
5162 Если (PIEOverlayBorder.IsValid())
5164   Вызывает ViewportOverlay->RemoveSlot(PIEOverlayBorder.ToSharedRef())
5165   Вызывает PIEOverlayBorder.Reset()
```

<a id="sym-1053689"></a>

## SLevelViewport::ResetNewLevelViewFlags

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5169 · function

```
void SLevelViewport::ResetNewLevelViewFlags()
```

AST · строки 5169–5173

```
5171 Объявляет — const bool bUseSavedDefaults = true;
5172 Вызывает OnUseDefaultShowFlags(bUseSavedDefaults)
```

<a id="sym-1053690"></a>

## SLevelViewport::EndPlayInEditorSession

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5175 · function

```
void SLevelViewport::EndPlayInEditorSession()
```

AST · строки 5175–5260

```
5177 Вызывает check( HasPlayInEditorViewport() )
5179 Вызывает FSlateApplication::Get().UnregisterGameViewport()
5181 Вызывает check( InactiveViewport.IsValid() )
5183 Объявляет — const bool bCheckMissingOverride = false;
5184 Вызывает LevelViewportClient->RemoveRealtimeOverride(LOCTEXT("LevelViewport_RealTimeDisableOnPie", "Disable LevelViewport Realtime for PIE"), bCheckMissingOverride)
5186 Вызывает PlayClient.Reset()
5188 Если ( IsPlayInEditorViewportActive() )
5191   Объявляет — TSharedPtr<FSceneViewport> GameViewport = ActiveViewport;
5192   Записывает в ActiveViewport значение InactiveViewport
5193   Вызывает ActiveViewport->OnPlayWorldViewportSwapped( *GameViewport )
5196   Вызывает check( GameViewport.IsUnique() )
5200   Вызывает check( ActiveViewport->GetClient() == LevelViewportClient.Get() )
5203   Если ( GEngine->IsStereoscopic3D( ActiveViewport.Get() ) )
5205     Вызывает ActiveViewport->UpdateViewportRHI( false, ActiveViewport->GetSizeXY().X, ActiveViewport->GetSizeXY().Y, ActiveViewport->GetWindowMode(), PF_Unknown )
5207   Иначе
5210     Вызывает LevelViewportClient->RestoreCameraFromPIE()
5211     Вызывает RedrawViewport(true)
5214     Вызывает LevelViewportClient->RemoveCameraRoll()
5218 Если (ViewportOverlay->HasSlotWithZOrder(0))
5220   Вызывает ViewportOverlay->RemoveSlot(0)
5224 Вызывает EditorDebugCanvas->SetSceneViewport(ActiveViewport.Get())
5225 Операция — ViewportOverlay->AddSlot(0) [ EditorDebugCanvas.ToSharedRef() ]
5231 Вызывает InactiveViewport.Reset()
5234 Вызывает ViewportWidget->SetViewportInterface( ActiveViewport.ToSharedRef() )
5235 Вызывает ViewportWidget->SetContent( InactiveViewportWidgetEditorContent )
5238 Вызывает InactiveViewportWidgetEditorContent.Reset()
5240 Вызывает HideMouseCaptureLabel()
5243 Записывает в ViewTransitionType значение EViewTransition::ReturningToEditor
5244 Записывает в ViewTransitionAnim значение FCurveSequence( 0.0f, 1.5f, ECurveEaseFunction::CubicOut )
5245 Записывает в bViewTransitionAnimPending значение true
5247 Если (GetDefault<ULevelEditorPlaySettings>()->EnablePIEEnterAndExitSounds)
5249   Вызывает GEditor->PlayEditorSound( TEXT( "/Engine/EditorSounds/GamePreview/EndPlayInEditor_Cue.EndPlayInEditor_Cue" ) )
5252 Вызывает GEngine->BroadcastLevelActorListChanged()
5255 Если (PIEPreviewFeatureLevelChangedHandle.IsValid())
5257   Вызывает CastChecked<UEditorEngine>(GEngine)->OnPreviewShaderPlatformChanged().Remove(PIEPreviewFeatureLevelChangedHandle)
5258   Вызывает PIEPreviewFeatureLevelChangedHandle.Reset()
```

<a id="sym-1053691"></a>

## SLevelViewport::SwapViewportsForSimulateInEditor

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5262 · function

```
void SLevelViewport::SwapViewportsForSimulateInEditor()
```

AST · строки 5262–5299

```
5265 Вызывает check( IsPlayInEditorViewportActive() )
5268 Вызывает HideMouseCaptureLabel()
5271 Вызывает FSlateApplication::Get().UnregisterGameViewport()
5274 Объявляет — TSharedPtr<FSceneViewport> TempViewport = ActiveViewport;
5275 Записывает в ActiveViewport значение InactiveViewport
5276 Записывает в InactiveViewport значение TempViewport
5278 Вызывает ViewportWidget->SetContent( InactiveViewportWidgetEditorContent )
5282 Вызывает ActiveViewport->OnPlayWorldViewportSwapped( *InactiveViewport )
5284 Если (TSharedPtr<IGameLayerManager> GameLayerManager = PlayClient.IsValid() ? PlayClient->GetGameLayerManager() : nullptr)
5286   Вызывает GameLayerManager->SetSceneViewport(ActiveViewport.Get())
5289 Вызывает ViewportWidget->SetViewportInterface( ActiveViewport.ToSharedRef() )
5292 Записывает в ViewTransitionType значение EViewTransition::StartingSimulate
5293 Записывает в ViewTransitionAnim значение FCurveSequence( 0.0f, 1.5f, ECurveEaseFunction::CubicOut )
5294 Записывает в bViewTransitionAnimPending значение true
5295 Если (GetDefault<ULevelEditorPlaySettings>()->EnablePIEEnterAndExitSounds)
5297   Вызывает GEditor->PlayEditorSound(TEXT("/Engine/EditorSounds/GamePreview/PossessPlayer_Cue.PossessPlayer_Cue"))
```

<a id="sym-1053692"></a>

## SLevelViewport::SwapViewportsForPlayInEditor

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5302 · function

```
void SLevelViewport::SwapViewportsForPlayInEditor()
```

AST · строки 5302–5340

```
5305 Вызывает check( !IsPlayInEditorViewportActive() && HasPlayInEditorViewport() )
5308 Объявляет — ULevelEditorPlaySettings const* EditorPlayInSettings = GetDefault<ULevelEditorPlaySettings>();
5309 Вызывает check(EditorPlayInSettings)
5312 Объявляет — TSharedPtr<FSceneViewport> TempViewport = ActiveViewport;
5313 Записывает в ActiveViewport значение InactiveViewport
5314 Записывает в InactiveViewport значение TempViewport
5318 Вызывает ActiveViewport->OnPlayWorldViewportSwapped( *InactiveViewport )
5320 Если (TSharedPtr<IGameLayerManager> GameLayerManager = PlayClient.IsValid() ? PlayClient->GetGameLayerManager() : nullptr)
5322   Вызывает GameLayerManager->SetSceneViewport(ActiveViewport.Get())
5325 Записывает в InactiveViewportWidgetEditorContent значение ViewportWidget->GetContent()
5326 Вызывает ViewportWidget->SetViewportInterface( ActiveViewport.ToSharedRef() )
5329 Вызывает FSlateApplication::Get().RegisterGameViewport( ViewportWidget.ToSharedRef() )
5332 Записывает в ViewTransitionType значение EViewTransition::StartingPlayInEditor
5333 Записывает в ViewTransitionAnim значение FCurveSequence( 0.0f, 1.5f, ECurveEaseFunction::CubicOut )
5334 Записывает в bViewTransitionAnimPending значение true
5336 Если (EditorPlayInSettings->EnablePIEEnterAndExitSounds)
5338   Вызывает GEditor->PlayEditorSound( TEXT( "/Engine/EditorSounds/GamePreview/EjectFromPlayer_Cue.EjectFromPlayer_Cue" ) )
```

<a id="sym-1053693"></a>

## SLevelViewport::OnSimulateSessionStarted

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5343 · function

```
void SLevelViewport::OnSimulateSessionStarted()
```

AST · строки 5343–5356

```
5346 Записывает в ViewTransitionType значение EViewTransition::StartingSimulate
5347 Записывает в ViewTransitionAnim значение FCurveSequence( 0.0f, 1.5f, ECurveEaseFunction::CubicOut )
5348 Записывает в bViewTransitionAnimPending значение true
5349 Если (GetDefault<ULevelEditorPlaySettings>()->EnablePIEEnterAndExitSounds)
5351   Вызывает GEditor->PlayEditorSound( TEXT( "/Engine/EditorSounds/GamePreview/StartSimulate_Cue.StartSimulate_Cue" ) )
5355 Вызывает ActiveViewport->InvalidateHitProxy()
```

<a id="sym-1053694"></a>

## SLevelViewport::OnSimulateSessionFinished

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5359 · function

```
void SLevelViewport::OnSimulateSessionFinished()
```

AST · строки 5359–5372

```
5362 Записывает в ViewTransitionType значение EViewTransition::ReturningToEditor
5363 Записывает в ViewTransitionAnim значение FCurveSequence( 0.0f, 1.5f, ECurveEaseFunction::CubicOut )
5364 Записывает в bViewTransitionAnimPending значение true
5365 Если (GetDefault<ULevelEditorPlaySettings>()->EnablePIEEnterAndExitSounds)
5367   Вызывает GEditor->PlayEditorSound( TEXT( "/Engine/EditorSounds/GamePreview/EndSimulate_Cue.EndSimulate_Cue" ) )
5371 Вызывает ActiveViewport->InvalidateHitProxy()
```

<a id="sym-1053695"></a>

## SLevelViewport::GetLockedIconToolTip

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5374 · function

```
FText SLevelViewport::GetLockedIconToolTip() const
```

AST · строки 5374–5383

```
5376 Объявляет — FText ToolTipText;
5377 Если (IsAnyActorLocked())
5379   Записывает в ToolTipText значение FText::Format( LOCTEXT("ActorLockedIcon_ToolTip", "Viewport Locked to {0}"), FText::FromString( LevelViewportClient->GetActiveActorLock().Get()->GetActorLabel() ) )
5382 Возвращает ToolTipText
```

<a id="sym-1053696"></a>

## SLevelViewport::GetWorld

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5385 · function

```
UWorld * SLevelViewport::GetWorld() const
```

AST · строки 5385–5388

```
5387 Возвращает ParentLevelEditor.IsValid() ? ParentLevelEditor.Pin()->GetWorld() : nullptr
```

<a id="sym-1053697"></a>

## SLevelViewport::OnFocusReceived

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5390 · function

```
FReply SLevelViewport::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5390–5395

```
5394 Возвращает FReply::Unhandled()
```

<a id="sym-1053698"></a>

## SLevelViewport::ToggleInViewportContextMenu

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5397 · function

```
void SLevelViewport::ToggleInViewportContextMenu()
```

AST · строки 5397–5481

```
5399 Объявляет — USelection* ActorSelection = GEditor->GetSelectedActors();
5400 Если (ActorSelection->Num())
5402   Если (!bIsInViewportMenuShowing)
5405     Если (!bIsInViewportMenuInitialized)
5407       Объявляет — FVector2D NewViewportContextMenuLocation = GetDefault<ULevelEditorViewportSettings>()->LastInViewportMenuLocation;
5408       Если (!NewViewportContextMenuLocation.IsZero())
5410         Вызывает UpdateInViewportMenuLocation(NewViewportContextMenuLocation)
5412       Иначе
5414         Объявляет — AActor* SelectedActor = ActorSelection->GetTop<AActor>();
5415         Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( GetActiveViewport(), LevelViewportClient->GetScene(), LevelViewportClient->EngineShowFlags) .SetRealtimeUpdate(IsRealtime()));
5421         Объявляет — FSceneView* SceneView = LevelViewportClient->CalcSceneView(&ViewFamily);
5422         Объявляет — const float InvDpiScale = 1.0f / LevelViewportClient->GetDPIScale();
5423         Объявляет — FVector2D ScreenPos;
5424         Вызывает SceneView->WorldToPixel(SelectedActor->GetTransform().GetLocation(), ScreenPos)
5425         Обновляет ScreenPos операцией *= с InvDpiScale
5426         Объявляет — const float EdgeFactor = 0.85f;
5427         Объявляет — const float MinX = static_cast<float>(SceneView->UnscaledViewRect.Width()) * InvDpiScale * (1.f - EdgeFactor);
5428         Объявляет — const float MinY = static_cast<float>(SceneView->UnscaledViewRect.Height()) * InvDpiScale * (1.f - EdgeFactor);
5429         Объявляет — const float MaxX = static_cast<float>(SceneView->UnscaledViewRect.Width()) * InvDpiScale * EdgeFactor;
5430         Объявляет — const float MaxY = (static_cast<float>(SceneView->UnscaledViewRect.Height()) * InvDpiScale * EdgeFactor);
5431         Объявляет — const bool bOutside = ScreenPos.X < MinX || ScreenPos.X > MaxX || ScreenPos.Y < MinY || ScreenPos.Y > MaxY;
5432         Если (bOutside)
5434           Записывает в ScreenPos.X значение (static_cast<float>(SceneView->UnscaledViewRect.Width()) * InvDpiScale) / 2.0f
5435           Записывает в ScreenPos.Y значение (static_cast<float>(SceneView->UnscaledViewRect.Height()) * InvDpiScale) / 2.0f
5437         Вызывает UpdateInViewportMenuLocation(ScreenPos)
5439       Записывает в bIsInViewportMenuInitialized значение true
5442     Записывает в bIsInViewportMenuShowing значение true
5443     Записывает в InViewportMenu значение SNew(SInViewportDetails) .InOwningViewport(SharedThis(this)) .InOwningLevelEditor(ParentLevelEditor.Pin())
5446     Записывает в InViewportMenuWrapper значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Top) .HAlign(HAlign_Left) .Padding(TAttribute<FMargin>(this, &SLevelViewport::GetContextMenuPadding)) [ InViewportMenu.ToSharedRef() ]
5458     Объявляет — TArray<UObject*> SelectedActors;
5459     Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
5461       Объявляет — AActor* Actor = static_cast<AActor*>(*It);
5462       Вызывает checkSlow(Actor->IsA(AActor::StaticClass()))
5464       Если (IsValidChecked(Actor))
5466         Вызывает SelectedActors.Add(Actor)
5470     Объявляет — const bool bForceRefresh = true;
5471     Вызывает InViewportMenu->SetObjects(SelectedActors, bForceRefresh)
5473     Вызывает AddOverlayWidget(InViewportMenuWrapper.ToSharedRef())
5475   Иначе
5477     Вызывает HideInViewportContextMenu()
```

<a id="sym-1053699"></a>

## SLevelViewport::HideInViewportContextMenu

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5483 · function

```
void SLevelViewport::HideInViewportContextMenu()
```

AST · строки 5483–5491

```
5485 Если (InViewportMenuWrapper.IsValid())
5487   Вызывает RemoveOverlayWidget(InViewportMenuWrapper.ToSharedRef())
5489 Записывает в bIsInViewportMenuShowing значение false
5490 Вызывает InViewportMenu.Reset()
```

<a id="sym-1053700"></a>

## SLevelViewport::CanToggleInViewportContextMenu

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5493 · function

```
bool SLevelViewport::CanToggleInViewportContextMenu()
```

AST · строки 5493–5496

```
5495 Возвращает SLevelViewport::bInViewportMenuEnabled
```

<a id="sym-1053701"></a>

## SLevelViewport::EnableInViewportMenu

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5498 · function

```
void SLevelViewport::EnableInViewportMenu()
```

AST · строки 5498–5501

```
5500 Записывает в SLevelViewport::bInViewportMenuEnabled значение !SLevelViewport::bInViewportMenuEnabled
```

<a id="sym-1053702"></a>

## SLevelViewport::GetContextMenuPadding

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5503 · function

```
FMargin SLevelViewport::GetContextMenuPadding() const
```

Возвращает результат FMargin с аргументами InViewportContextMenuLocation.X, InViewportContextMenuLocation.Y, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5503–5506

```
5505 Возвращает FMargin(InViewportContextMenuLocation.X, InViewportContextMenuLocation.Y, 0, 0)
```

<a id="sym-1053703"></a>

## SLevelViewport::RemoveActorPreview

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5508 · function

```
void SLevelViewport::RemoveActorPreview(int32 PreviewIndex,AActor * Actor,const bool bRemoveFromDesktopViewport)
```

AST с фрагментами · строки 5508–5530

```
5510 Объявляет — IVREditorModule& VREditorModule = IVREditorModule::Get();
5511 Если (!bRemoveFromDesktopViewport)
5513   Если (ActorPreviews.IsValidIndex(PreviewIndex))
5515     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS VREditorModule.UpdateActorPreview(SNullWidget::NullWidget, PreviewIndex, Actor, ActorPreviews[PreviewIndex].bIsPanelDetached);
5517     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
5520 Иначе
5523   Вызывает ActorPreviewHorizontalBox->RemoveSlot(ActorPreviews[PreviewIndex].PreviewWidget.ToSharedRef())
5525 Если (ActorPreviews.IsValidIndex(PreviewIndex))
5528   Вызывает ActorPreviews.RemoveAt(PreviewIndex)
```

<a id="sym-1053704"></a>

## SLevelViewport::AddOverlayWidget

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5532 · function

```
void SLevelViewport::AddOverlayWidget(TSharedRef<SWidget> OverlaidWidget,int32 ZOrder)
```

AST · строки 5532–5538

```
5534 Операция — ViewportOverlay->AddSlot(ZOrder) [ OverlaidWidget ]
```

<a id="sym-1053705"></a>

## SLevelViewport::RemoveOverlayWidget

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5540 · function

```
void SLevelViewport::RemoveOverlayWidget(TSharedRef<SWidget> OverlaidWidget)
```

Передаёт управление ViewportOverlay->RemoveSlot с аргументами OverlaidWidget. Сам вызов записан как отдельная инструкция.

AST · строки 5540–5543

```
5542 Вызывает ViewportOverlay->RemoveSlot(OverlaidWidget)
```

<a id="sym-1053706"></a>

## SLevelViewport::CanProduceActionForCommand

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5545 · function

```
bool SLevelViewport::CanProduceActionForCommand(const TSharedRef<const FUICommandInfo> & Command) const
```

Возвращает результат IsActiveLevelViewport без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5545–5548

```
5547 Возвращает IsActiveLevelViewport()
```

<a id="sym-1053707"></a>

## SLevelViewport::LockActorInternal

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5550 · function

```
void SLevelViewport::LockActorInternal(AActor * NewActorToLock)
```

AST · строки 5550–5565

```
5552 Если (NewActorToLock != nullptr)
5554   Вызывает LevelViewportClient->SetActorLock(NewActorToLock)
5555   Если (LevelViewportClient->IsPerspective() && LevelViewportClient->GetActiveActorLock().IsValid())
5558     Записывает в CachedPerspectiveCameraTransform значение LevelViewportClient->GetViewTransform()
5559     Вызывает LevelViewportClient->MoveCameraToLockedActor()
5564 Вызывает OnPreviewSelectedCamerasChange()
```

<a id="sym-1053708"></a>

## SLevelViewport::GetCameraInformationFromActor

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5567 · function

```
bool SLevelViewport::GetCameraInformationFromActor(AActor * Actor,FMinimalViewInfo & out_CameraInfo)
```

AST · строки 5567–5579

```
5572 Объявляет — bool bFoundCamInfo = false;
5573 Если (UActorComponent* ViewComponent = FLevelEditorViewportClient::FindViewComponentForActor(Actor))
5575   Записывает в bFoundCamInfo значение ViewComponent->GetEditorPreviewInfo(/*DeltaTime =*/0.0f, out_CameraInfo)
5576   Вызывает ensure(bFoundCamInfo)
5578 Возвращает bFoundCamInfo
```

<a id="sym-1053709"></a>

## SLevelViewport::CanGetCameraInformationFromActor

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5581 · function

```
bool SLevelViewport::CanGetCameraInformationFromActor(AActor * Actor)
```

AST · строки 5581–5586

```
5583 Объявляет — FMinimalViewInfo CameraInfo;
5585 Возвращает GetCameraInformationFromActor(Actor, /*out*/ CameraInfo)
```

<a id="sym-1053710"></a>

## SLevelViewport::OnFloatingButtonClicked

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5588 · function

```
void SLevelViewport::OnFloatingButtonClicked()
```

Передаёт управление LevelViewportClient->SetLastKeyViewport без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5588–5592

```
5591 Вызывает LevelViewportClient->SetLastKeyViewport()
```

<a id="sym-1053711"></a>

## SLevelViewport::RemoveAllPreviews

Source/Editor/LevelEditor/Private/SLevelViewport.cpp, строка 5594 · function

```
void SLevelViewport::RemoveAllPreviews(const bool bRemoveFromDesktopViewport)
```

AST · строки 5594–5602

```
5597 Перебор — for (FViewportActorPreview& ActorPreview : ActorPreviews)
5599   Записывает в ActorPreview.bIsPinned значение false
5601 Вызывает PreviewActors(TArray< AActor* >(), bRemoveFromDesktopViewport)
```

<a id="sym-1053712"></a>

## SSurfaceProperties::Construct

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 28 · function

```
void SSurfaceProperties::Construct(const FArguments & InArgs)
```

AST · строки 28–153

```
30 Записывает в bUseNegativePanningU значение false
31 Записывает в bUseNegativePanningV значение false
32 Записывает в bUseNegativeRotation значение false
34 Записывает в CachedScalingValueU значение 1.0f
35 Записывает в CachedScalingValueV значение 1.0f
38 Если (TSelectedSurfaceIterator<> It(GetWorld()); It)
40   Объявляет — FBspSurf* Surf = *It;
41   Объявляет — UModel* Model = It.GetModel();
43   Объявляет — const FVector3f TextureU(Model->Vectors[Surf->vTextureU]);
44   Объявляет — const FVector3f TextureV(Model->Vectors[Surf->vTextureV]);
46   Объявляет — const float TextureUSize = TextureU.Size();
47   Объявляет — const float TextureVSize = TextureV.Size();
49   Если (!FMath::IsNearlyZero(TextureUSize))
51     Записывает в CachedScalingValueU значение 1.0f / TextureUSize
54   Если (!FMath::IsNearlyZero(TextureVSize))
56     Записывает в CachedScalingValueV значение 1.0f / TextureVSize
60 Записывает в bPreserveScaleRatio значение false
61 Записывает в bUseRelativeScaling значение false
63 Вызывает GConfig->GetBool(TEXT("SelectionDetails"), TEXT("PreserveScaleRatio"), bPreserveScaleRatio, GEditorPerProjectIni)
64 Вызывает GConfig->GetBool(TEXT("SelectionDetails"), TEXT("UseRelativeScaling"), bUseRelativeScaling, GEditorPerProjectIni)
66 Объявляет — static const float ScalingValues[] = { 1.0f / 16, 1.0f / 8, 1.0f / 4, 1.0f / 2, 1, 2, 4, 8, 16 };
67 Цикл — for(int Idx = 0; Idx < UE_ARRAY_COUNT(ScalingValues); Idx++)
69   Вызывает ScalingFactors.Add(MakeShareable(new FString(FString::Printf(TEXT("%f"),ScalingValues[Idx]))))
72 Объявляет — static const FSlateBrush* BorderStyle = FAppStyle::GetBrush( "DetailsView.GroupSection" );
73 Объявляет — static const FLinearColor BorderColor = FLinearColor(.2f,.2f,.2f,.2f);
75 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.f,0.f,0.f,5.f) [ SNew(SBorder) .BorderBackgroundColor( BorderColor ) .BorderImage( BorderStyle ) .Padding(10.f) .AddMetaData<FTagMetaData>(TEXT("DetailsView.TexturePan")) [ ConstructTexturePan() ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f,0.f,0.f,5.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(3) .Padding(0.f,0.f,5.f,0.f) [ SNew(SBorder) .BorderBackgroundColor( BorderColor ) .BorderImage( BorderStyle ) .Padding(10.f) .AddMetaData<FTagMetaData>(TEXT("DetailsView.TextureRotate")) [ ConstructTextureRotate() ] ] + SHorizontalBox::Slot() .FillWidth(2.f) [ SNew(SBorder) .BorderBackgroundColor( BorderColor ) .BorderImage( BorderStyle ) .Padding(10.f) .AddMetaData<FTagMetaData>(TEXT("DetailsView.TextureFlip")) [ ConstructTextureFlip() ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f,0.f,0.f,5.f) [ SNew(SBorder) .BorderBackgroundColor( BorderColor ) .BorderImage( BorderStyle ) .Padding(10.f) .AddMetaData<FTagMetaData>(TEXT("DetailsView.TextureScale")) [ ConstructTextureScale() ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(0.f,0.f,0.f,5.f) [ SNew(SBorder) .BorderBackgroundColor( BorderColor ) .BorderImage( BorderStyle ) .Padding(10.f) .AddMetaData<FTagMetaData>(TEXT("DetailsView.ConstructLighting")) [ ConstructLighting() ] ] ]
```

<a id="sym-1053713"></a>

## SSurfaceProperties::ConstructTexturePan

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 156 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SSurfaceProperties::ConstructTexturePan()
```

AST · строки 156–281

```
158 Объявляет — TSharedRef<SVerticalBox> ParentBox = SNew(SVerticalBox);
160 Операция — ParentBox->AddSlot() .AutoHeight() .Padding(0.f,0.f,0.f,5.f) [ SNew(STextBlock) .Text( LOCTEXT("Pan", "Pan:") ) ]
168 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
170 Операция — ParentBox->AddSlot() .AutoHeight() [ SAssignNew(HorizontalBox,SHorizontalBox) ]
176 Объявляет — TSharedPtr<SVerticalBox> VerticalBox;
177 Операция — HorizontalBox->AddSlot() .AutoWidth() [ SAssignNew(VerticalBox,SVerticalBox) ]
183 Объявляет — static const TextureCoordChannel Channels[] = {UChannel,VChannel};
184 Цикл — for (int i = 0; i < 2; i++)
186   Операция — VerticalBox->AddSlot() .FillHeight(1) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(5.f) [ SNew( SCheckBox ) .IsChecked( this, &SSurfaceProperties::IsUsingNegativePanning, Channels[i] ) .OnCheckStateChanged( this, &SSurfaceProperties::OnTogglePanningDirection, Channels[i]) .Style( FAppStyle::Get(), "TransparentCheckBox" ) .ToolTipText( LOCTEXT("InvertPanningDirection", "Toggle panning direction.") ) [ SNew( SImage ) .Image( this, &SSurfaceProperties::GetTogglePanDirectionImage, Channels[i] ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ]
205 Объявляет — TSharedPtr<SUniformGridPanel> GridBox;
206 Операция — HorizontalBox->AddSlot() .FillWidth(1.f) [ SAssignNew(GridBox,SUniformGridPanel) ]
212 Объявляет — const static FText ButtonFields[] = {FText::FromString("1/256"), FText::FromString("1/64"), FText::FromString("1/16"), FText::FromString("1/4")};
213 Объявляет — const static int32 ButtonIncriments[] = {1,4,16,64};
214 Цикл — for (int32 i = 0; i < UE_ARRAY_COUNT(ButtonFields); i++)
216   Операция — GridBox->AddSlot(i, 0) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(ButtonFields[i]) .ToolTipText(LOCTEXT("PanUTooltip", "Pans U texture coordinate")) .OnClicked(this,&SSurfaceProperties::OnPanTexture,ButtonIncriments[i],SSurfaceProperties::UChannel) ]
228   Операция — GridBox->AddSlot(i, 1) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(ButtonFields[i]) .ToolTipText(LOCTEXT("PanVTooltip", "Pans V texture coordinate")) .OnClicked(this,&SSurfaceProperties::OnPanTexture,ButtonIncriments[i],SSurfaceProperties::VChannel) ]
242 Цикл — for (int i = 0; i < 2; i++)
244   Объявляет — TSharedPtr<SComboButton> ComboButton;
245   Объявляет — TSharedPtr<SWidget> NumberBox;
246   Операция — GridBox->AddSlot(UE_ARRAY_COUNT(ButtonFields),i) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SAssignNew(ComboButton,SComboButton) .VAlign(VAlign_Fill) .ButtonContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("PanToolCustomPan", "---")) .ToolTipText(LOCTEXT("PanToolCustomPanToolTip", "Set Custom pan amount")) ] ] .MenuContent() [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ SAssignNew(NumberBox, SNumericEntryBox<int32>) .OnValueCommitted( this, &SSurfaceProperties::OnCustomPanValueCommitted,(TextureCoordChannel)i) ] ] ]
275   Вызывает ComboButton->SetMenuContentWidgetToFocus(NumberBox)
277   Вызывает CustomPanButtoms.Add(TWeakPtr<SComboButton>(ComboButton))
280 Возвращает ParentBox
```

<a id="sym-1053714"></a>

## SSurfaceProperties::ConstructTextureRotate

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 285 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SSurfaceProperties::ConstructTextureRotate()
```

AST · строки 285–386

```
288 Объявляет — TSharedRef<SVerticalBox> Parent = SNew(SVerticalBox);
290 Операция — Parent->AddSlot() .AutoHeight() .Padding(0.f,0.f,5.f,5.f) [ SNew (STextBlock) .Text(LOCTEXT("RotateTitle", "Rotate:")) ]
298 Объявляет — TSharedPtr<SHorizontalBox> RotateBox;
299 Операция — Parent->AddSlot() .AutoHeight() [ SAssignNew(RotateBox,SHorizontalBox) ]
305 Операция — RotateBox->AddSlot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(5.f) [ SNew( SCheckBox ) .IsChecked( this, &SSurfaceProperties::IsUsingNegativeRotation ) .OnCheckStateChanged( this, &SSurfaceProperties::OnToggleRotationDirection ) .Style( FAppStyle::Get(), "TransparentCheckBox" ) .ToolTipText( LOCTEXT("InvertRotation", "Toggle Rotation direction.") ) [ SNew( SImage ) .Image( this, &SSurfaceProperties::GetToggleRotationDirectionImage ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ]
324 Объявляет — const static FText ButtonFields[] = { LOCTEXT("Rotate45Degrees", "45"), LOCTEXT("Rotate90Degrees", "90"), LOCTEXT("RotateCustom", "---") };
325 Объявляет — const static int32 RotationValues[] = {45, 90, -1};
326 Объявляет — const static RotationAction RotationActions[] = {Rotate,Rotate,RotateCustom};
329 Цикл — for (int Idx = 0; Idx < UE_ARRAY_COUNT(RotationValues); Idx++)
331   Если (RotationActions[Idx] == RotateCustom)
333     Объявляет — TSharedPtr<SComboButton> CurrentButton;
334     Объявляет — TSharedPtr<SWidget> NumberBox;
335     Операция — RotateBox->AddSlot() .FillWidth(1.f) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SAssignNew(CurrentButton,SComboButton) .VAlign(VAlign_Center) .ButtonContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(ButtonFields[Idx]) .ToolTipText(LOCTEXT("RotateToolTip_Custom", "Sets a custom rotate amount")) ] ] .MenuContent() [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( "ToolPanel.GroupBorder" ) ) [ SAssignNew(NumberBox, SNumericEntryBox<int32>) .OnValueCommitted( this, &SSurfaceProperties::OnCustomRotateValueCommitted) ] ] ]
365     Вызывает CurrentButton->SetMenuContentWidgetToFocus(NumberBox)
366     Записывает в CustomRotationButton значение TWeakPtr<SComboButton>(CurrentButton)
368   Иначе
370     Операция — RotateBox->AddSlot() .FillWidth(1.f) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Text(ButtonFields[Idx]) .ToolTipText(LOCTEXT("RotateToolTip", "Rotate texture")) .OnClicked(this,&SSurfaceProperties::OnRotateTexture,RotationValues[Idx],RotationActions[Idx]) ]
385 Возвращает Parent
```

<a id="sym-1053715"></a>

## SSurfaceProperties::ConstructTextureFlip

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 389 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SSurfaceProperties::ConstructTextureFlip()
```

AST · строки 389–431

```
391 Объявляет — TSharedPtr<SHorizontalBox> FlipBox;
393 Объявляет — TSharedRef<SVerticalBox> Parent = SNew(SVerticalBox);
394 Операция — Parent->AddSlot() .AutoHeight() .Padding(0.f,0.f,5.f,5.f) [ SNew (STextBlock) .Text(LOCTEXT("FlipTitle", "Flip:")) ]
402 Операция — Parent->AddSlot() .AutoHeight() [ SAssignNew(FlipBox,SHorizontalBox) ]
409 Объявляет — const static FText ButtonFields[] = {LOCTEXT("RotateFlipU", "Flip U"), LOCTEXT("RotateFlipV", "Flip V")};
410 Объявляет — const static TextureCoordChannel TextureCoordinateChannels[] = {UChannel,VChannel};
413 Цикл — for (int Idx = 0; Idx < UE_ARRAY_COUNT(ButtonFields); Idx++)
415   Операция — FlipBox->AddSlot() .FillWidth(1) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SButton) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ContentPadding(FMargin(0.f, 5.f)) .Text(ButtonFields[Idx]) .ToolTipText(LOCTEXT("FlipToolTip", "Flip texture")) .OnClicked(this,&SSurfaceProperties::OnFlipTexture,TextureCoordinateChannels[Idx]) ]
430 Возвращает Parent
```

<a id="sym-1053716"></a>

## SSurfaceProperties::ConstructTextureScale

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 434 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SSurfaceProperties::ConstructTextureScale()
```

AST · строки 434–534

```
436 Объявляет — TSharedRef<SVerticalBox> Parent = SNew(SVerticalBox);
438 Операция — Parent->AddSlot() .AutoHeight() .Padding(0.f,0.f,0.f,5.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SHyperlink) .Text(this, &SSurfaceProperties::GetScalingLabel) .ToolTipText(LOCTEXT("ScalingRelativeToggle", "Toggle between Absolute and Relative scaling")) .OnNavigate( this, &SSurfaceProperties::OnScaleLabelClicked ) .TextStyle(FAppStyle::Get(), "DetailsView.HyperlinkStyle") ] ]
455 Объявляет — TSharedPtr<SHorizontalBox> Controls;
456 Операция — Parent->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) [ SAssignNew(Controls,SHorizontalBox) ]
463 Объявляет — TSharedPtr<SComboButton> NewComboButton;
464 Объявляет — TSharedPtr<SListView<TSharedPtr<FString>>> NewListView;
466 Объявляет — FString ControlLabels[] = {"U", "V"};
467 Объявляет — TextureCoordChannel Channels[] = {UChannel,VChannel};
469 Цикл — for(int idx = 0; idx < UE_ARRAY_COUNT(ControlLabels); idx++)
471   Операция — Controls->AddSlot() .HAlign(HAlign_Fill) .FillWidth(1.f) [ SAssignNew(NewComboButton, SComboButton) .ContentPadding(0.f) .HAlign(HAlign_Fill) .ButtonContent() [ SNew(SNumericEntryBox<float>) .OnValueCommitted( this,&SSurfaceProperties::OnScaleValueCommitted,Channels[idx]) .Value( this, &SSurfaceProperties::OnGetScalingValue,Channels[idx] ) .LabelVAlign(VAlign_Center) .Label() [ SNew(STextBlock) .Text(FText::FromString(ControlLabels[idx])) ] ] .MenuContent() [ SAssignNew(NewListView, SListView<TSharedPtr<FString>>) .ListItemsSource(&ScalingFactors) .OnGenerateRow(this, &SSurfaceProperties::OnGenerateScaleTableRow) .OnSelectionChanged(this, &SSurfaceProperties::OnScaleSelectionChanged,Channels[idx]) ] ]
499   Вызывает ScalingComboButton.Add(NewComboButton)
500   Вызывает ScalingListViews.Add(NewListView)
503 Операция — Controls->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew( SCheckBox ) .IsChecked( this, &SSurfaceProperties::IsPreserveScaleRatioChecked ) .OnCheckStateChanged( this, &SSurfaceProperties::OnPreserveScaleRatioToggled ) .Style( FAppStyle::Get(), "TransparentCheckBox" ) .ToolTipText( LOCTEXT("PreserveScaleSurfaceToolTip", "When locked changes to either scaling value will be applied to the other.") ) [ SNew( SImage ) .Image( this, &SSurfaceProperties::GetPreserveScaleRatioImage ) .ColorAndOpacity( FSlateColor::UseForeground() ) ] ]
520 Вызывает Controls->AddSlot() .FillWidth(1.f)
523 Операция — Controls->AddSlot() .AutoWidth() .HAlign(HAlign_Right) [ SNew(SButton) .Text(LOCTEXT("ApplyScaling", "Apply")) .ToolTipText(LOCTEXT("ApplyScalingToolTip", "Apply scaling to selected surfaces")) .OnClicked(this, &SSurfaceProperties::OnApplyScaling) ]
533 Возвращает Parent
```

<a id="sym-1053717"></a>

## SSurfaceProperties::ConstructLighting

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 537 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SSurfaceProperties::ConstructLighting()
```

AST · строки 537–634

```
539 Вызывает LevelLightmassSettingsObjects.Empty()
540 Вызывает SelectedLightmassSettingsObjects.Empty()
542 Если ( GetWorld() )
544   Цикл — for ( int32 LevelIndex = 0 ; LevelIndex < GetWorld()->GetNumLevels() ; ++LevelIndex )
546     Объявляет — const ULevel* Level = GetWorld()->GetLevel(LevelIndex);
547     Объявляет — const UModel* Model = Level->Model;
549     Объявляет — TLightmassSettingsObjectArray ObjArray;
550     Цикл — for(int32 SurfaceIndex = 0; SurfaceIndex < Model->Surfs.Num();SurfaceIndex++)
552       Объявляет — const FBspSurf& Surf = Model->Surfs[SurfaceIndex];
554       Если (Surf.PolyFlags & PF_Selected)
556         Объявляет — FLightmassPrimitiveSettings TempSettings = Model->LightmassSettings[Surf.iLightmassIndex];
557         Объявляет — int32 FoundIndex = INDEX_NONE;
558         Цикл — for (int32 CheckIndex = 0; CheckIndex < ObjArray.Num(); CheckIndex++)
560           Если (ObjArray[CheckIndex]->LightmassSettings == TempSettings)
562             Записывает в FoundIndex значение CheckIndex
563             Выходит из ближайшего цикла или switch — break;
566         Если (FoundIndex == INDEX_NONE)
568           Объявляет — ULightmassPrimitiveSettingsObject* LightmassSettingsObject = NewObject<ULightmassPrimitiveSettingsObject>();
569           Записывает в LightmassSettingsObject->LightmassSettings значение TempSettings
570           Вызывает ObjArray.Add(LightmassSettingsObject)
571           Вызывает SelectedLightmassSettingsObjects.Add(LightmassSettingsObject)
575     Вызывает LevelLightmassSettingsObjects.Add(ObjArray)
580 Объявляет — TSharedRef<SVerticalBox> Parent = SNew(SVerticalBox);
582 Операция — Parent->AddSlot() .AutoHeight() .Padding(0.f,0.f,0.f,5.f) [ SNew(STextBlock) .Text(LOCTEXT("LightingTitle", "Lighting:")) ]
590 Операция — Parent->AddSlot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.f,0.f,10.f,5.f) [ SNew(STextBlock) .Text(LOCTEXT("LightingLightMapResolution", "Lightmap Resolution:")) ] +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .FillWidth(1.f) .Padding(0.f,0.f,0.f,5.f) [ SNew(SNumericEntryBox<float>) .OnValueCommitted(this, &SSurfaceProperties::OnLightmapResolutionCommitted) .UndeterminedString( LOCTEXT("MultipleValues", "Multiple Values") ) .Value(this, &SSurfaceProperties::GetLightmapResolutionValue) ] +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .FillWidth(1.f) ]
618 Объявляет — FDetailsViewArgs Args;
619 Записывает в Args.bHideSelectionTip значение true
620 Записывает в Args.bAllowSearch значение false
621 Записывает в Args.NotifyHook значение this
623 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
624 Записывает в PropertyView значение PropertyModule.CreateDetailView(Args)
625 Вызывает PropertyView->SetObjects( ObjectPtrDecay(SelectedLightmassSettingsObjects) )
627 Операция — Parent->AddSlot() .AutoHeight() [ PropertyView.ToSharedRef() ]
633 Возвращает Parent
```

<a id="sym-1053718"></a>

## SSurfaceProperties::OnPanTexture

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 636 · function

```
FReply SSurfaceProperties::OnPanTexture(int32 PanAmount,TextureCoordChannel Channel)
```

AST · строки 636–656

```
638 Объявляет — int32 PanV = 0;
639 Объявляет — int32 PanU = 0;
640 Объявляет — bool InvertPanDirection = false;
641 Если (Channel == UChannel)
643   Записывает в PanU значение PanAmount
644   Записывает в InvertPanDirection значение bUseNegativePanningU
646 Иначе
648   Записывает в PanV значение PanAmount
649   Записывает в InvertPanDirection значение bUseNegativePanningV
652 Объявляет — const float Mod = InvertPanDirection? -1.f : 1.f;
653 Вызывает GUnrealEd->Exec( GetWorld(), *FString::Printf( TEXT("POLY TEXPAN U=%f V=%f"), static_cast<float>(PanU) * Mod, static_cast<float>(PanV) * Mod ) )
655 Возвращает FReply::Handled()
```

<a id="sym-1053719"></a>

## SSurfaceProperties::OnRotateTexture

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 658 · function

```
FReply SSurfaceProperties::OnRotateTexture(int32 RotationAmount,RotationAction Action)
```

AST · строки 658–671

```
660 Объявляет — const float Mod = bUseNegativeRotation ? -1.f : 1.f;
662 Объявляет — const float RotateRadians = static_cast<float>(RotationAmount) / 180.0f * PI;
664 Объявляет — const float UU = cosf(RotateRadians);
665 Объявляет — const float VV = UU;
666 Объявляет — const float UV = -sinf(RotateRadians) * Mod;
667 Объявляет — const float VU = sinf(RotateRadians) * Mod;
668 Вызывает GUnrealEd->Exec( GetWorld(), *FString::Printf( TEXT("POLY TEXMULT UU=%f VV=%f UV=%f VU=%f"), UU, VV, UV, VU ) )
670 Возвращает FReply::Handled()
```

<a id="sym-1053720"></a>

## SSurfaceProperties::OnFlipTexture

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 673 · function

```
FReply SSurfaceProperties::OnFlipTexture(TextureCoordChannel Channel)
```

AST · строки 673–685

```
675 Если (Channel == UChannel)
677   Вызывает GUnrealEd->Exec( GetWorld(), TEXT("POLY TEXMULT UU=-1 VV=1") )
679 Иначе
681   Вызывает GUnrealEd->Exec( GetWorld(), TEXT("POLY TEXMULT UU=1 VV=-1") )
684 Возвращает FReply::Handled()
```

<a id="sym-1053721"></a>

## SSurfaceProperties::OnScaleTexture

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 687 · function

```
void SSurfaceProperties::OnScaleTexture(float InScaleU,float InScaleV,bool InRelative)
```

AST · строки 687–702

```
689 Если ( InScaleU == 0.f )
691   Записывает в InScaleU значение 1.f
693 Если ( InScaleV == 0.f )
695   Записывает в InScaleV значение 1.f
698 Записывает в InScaleU значение 1.0f / InScaleU
699 Записывает в InScaleV значение 1.0f / InScaleV
701 Вызывает GUnrealEd->Exec( GetWorld(), *FString::Printf( TEXT("POLY TEXSCALE %s UU=%f VV=%f"), InRelative?TEXT("RELATIVE"):TEXT(""), InScaleU, InScaleV ) )
```

<a id="sym-1053722"></a>

## SSurfaceProperties::AddReferencedObjects

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 704 · function

```
void SSurfaceProperties::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 704–719

```
707 Цикл — for( int32 Index = 0; Index < LevelLightmassSettingsObjects.Num(); Index++ )
709   Объявляет — TLightmassSettingsObjectArray& SettingsArray = LevelLightmassSettingsObjects[ Index ];
710   Цикл — for( int32 SettingIndex = 0; SettingIndex < SettingsArray.Num(); SettingIndex++ )
712     Вызывает Collector.AddReferencedObject( SettingsArray[ SettingIndex ] )
715 Цикл — for( int32 Index = 0; Index < SelectedLightmassSettingsObjects.Num(); Index++ )
717   Вызывает Collector.AddReferencedObject( SelectedLightmassSettingsObjects[ Index ] )
```

<a id="sym-1053723"></a>

## SSurfaceProperties::GetReferencerName

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 721 · function

```
FString SSurfaceProperties::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SSurfaceProperties". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 721–724

```
723 Возвращает TEXT("SSurfaceProperties")
```

<a id="sym-1053724"></a>

## SSurfaceProperties::GetLightmapResolutionValue

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 726 · function

```
TOptional<float> SSurfaceProperties::GetLightmapResolutionValue() const
```

AST · строки 726–769

```
728 Объявляет — float LightMapScale = 0.0f;
729 Объявляет — int32 SelectedSurfaceCount = 0;
730 Объявляет — bool bMultipleValues = false;
731 Если ( GetWorld() )
733   Цикл — for ( int32 LevelIndex = 0 ; LevelIndex < GetWorld()->GetNumLevels() ; ++LevelIndex )
735     Объявляет — const ULevel* Level = GetWorld()->GetLevel(LevelIndex);
736     Объявляет — const UModel* Model = Level->Model;
738     Объявляет — TLightmassSettingsObjectArray ObjArray;
739     Цикл — for(int32 SurfaceIndex = 0; SurfaceIndex < Model->Surfs.Num();SurfaceIndex++)
741       Объявляет — const FBspSurf& Surf = Model->Surfs[SurfaceIndex];
743       Если (Surf.PolyFlags & PF_Selected)
745         Если (SelectedSurfaceCount == 0)
747           Записывает в LightMapScale значение Surf.LightMapScale
749         Иначе
749           Если (SelectedSurfaceCount > 0 && LightMapScale != Surf.LightMapScale)
751             Записывает в bMultipleValues значение true
754         Операция — SelectedSurfaceCount++
760 Если (bMultipleValues)
763   Возвращает TOptional<float>()
765 Иначе
767   Возвращает LightMapScale
```

<a id="sym-1053725"></a>

## SSurfaceProperties::OnLightmapResolutionCommitted

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 771 · function

```
void SSurfaceProperties::OnLightmapResolutionCommitted(float NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 771–797

```
773 Объявляет — const float LightMapScale = FMath::Clamp<float>(NewValue, 0.1f, 65536.0f);
775 Объявляет — bool bSurfacesDirty = false;
776 Цикл — for ( int32 LevelIndex = 0 ; LevelIndex < GetWorld()->GetNumLevels(); ++LevelIndex )
778   Объявляет — ULevel* Level = GetWorld()->GetLevel(LevelIndex);
779   Объявляет — UModel* Model = Level->Model;
780   Цикл — for(int32 SurfaceIndex = 0;SurfaceIndex < Model->Surfs.Num();SurfaceIndex++)
782     Объявляет — FBspSurf& Surf = Model->Surfs[SurfaceIndex];
783     Если ( (Surf.PolyFlags&PF_Selected) != 0 && Surf.Actor != NULL )
785       Записывает в Surf.Actor->Brush->Polys->Element[Surf.iBrushPoly].LightMapScale значение LightMapScale
786       Записывает в Surf.LightMapScale значение LightMapScale
787       Записывает в bSurfacesDirty значение true
792 Если ( bSurfacesDirty )
794   Вызывает GetWorld()->MarkPackageDirty()
795   Вызывает ULevel::LevelDirtiedEvent.Broadcast()
```

<a id="sym-1053726"></a>

## SSurfaceProperties::NotifyPostChange

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 799 · function

```
void SSurfaceProperties::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 799–806

```
802 Если (SelectedLightmassSettingsObjects.Num() > 0)
804   Вызывает SetLightmassSettingsForSelectedSurfaces(Cast<ULightmassPrimitiveSettingsObject>(SelectedLightmassSettingsObjects[0])->LightmassSettings)
```

<a id="sym-1053727"></a>

## SSurfaceProperties::SetLightmassSettingsForSelectedSurfaces

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 808 · function

```
void SSurfaceProperties::SetLightmassSettingsForSelectedSurfaces(FLightmassPrimitiveSettings & InSettings)
```

AST · строки 808–882

```
810 Объявляет — bool bSawLightmassSettingsChange = false;
811 Цикл — for (int32 LevelIndex = 0 ; LevelIndex < GetWorld()->GetNumLevels() ; ++LevelIndex)
813   Объявляет — ULevel* Level = GetWorld()->GetLevel(LevelIndex);
814   Объявляет — UModel* Model = Level->Model;
815   Цикл — for (int32 SurfaceIndex = 0 ; SurfaceIndex < Model->Surfs.Num() ; ++SurfaceIndex)
817     Объявляет — FBspSurf& Surf = Model->Surfs[SurfaceIndex];
818     Если (((Surf.PolyFlags&PF_Selected) != 0) && (Surf.Actor != NULL))
820       Объявляет — int32 LookupIndex = FMath::Clamp<int32>(Surf.iLightmassIndex, 0, Model->LightmassSettings.Num());
821       Объявляет — FLightmassPrimitiveSettings& Settings = Model->LightmassSettings[LookupIndex];
822       Если (!(Settings == InSettings))
825         Объявляет — int32 FoundLightmassIndex = INDEX_NONE;
826         Если (Model->LightmassSettings.Find(InSettings, FoundLightmassIndex) == false)
828           Записывает в FoundLightmassIndex значение Model->LightmassSettings.Add(InSettings)
830         Записывает в Surf.iLightmassIndex значение FoundLightmassIndex
831         Записывает в bSawLightmassSettingsChange значение true
832         Записывает в Surf.Actor->Brush->Polys->Element[Surf.iBrushPoly].LightmassSettings значение InSettings
838   Если (bSawLightmassSettingsChange)
840     Объявляет — TArray<bool> UsedIndices;
841     Вызывает UsedIndices.Empty(Model->LightmassSettings.Num())
842     Вызывает UsedIndices.AddZeroed(Model->LightmassSettings.Num())
843     Цикл — for (int32 SurfaceIndex = 0 ; SurfaceIndex < Model->Surfs.Num() ; ++SurfaceIndex)
845       Объявляет — FBspSurf& Surf = Model->Surfs[SurfaceIndex];
846       Если (Surf.Actor != NULL)
848         Если ((Surf.iLightmassIndex >= 0) && (Surf.iLightmassIndex < Model->LightmassSettings.Num()))
850           Записывает в UsedIndices[Surf.iLightmassIndex] значение true
855     Цикл — for (int32 UsedIndex = UsedIndices.Num() - 1; UsedIndex >= 0; UsedIndex--)
857       Если (UsedIndices[UsedIndex] == false)
859         Вызывает Model->LightmassSettings.RemoveAt(UsedIndex)
860         Цикл — for (int32 SurfaceIndex = 0 ; SurfaceIndex < Model->Surfs.Num() ; ++SurfaceIndex)
862           Объявляет — FBspSurf& Surf = Model->Surfs[SurfaceIndex];
863           Если (Surf.Actor != NULL)
865             Вызывает check (Surf.iLightmassIndex != UsedIndex)
866             Если (Surf.iLightmassIndex > UsedIndex)
868               Операция — Surf.iLightmassIndex--
869               Вызывает check(Surf.iLightmassIndex >= 0)
877 Если (bSawLightmassSettingsChange)
879   Вызывает GetWorld()->MarkPackageDirty()
880   Вызывает ULevel::LevelDirtiedEvent.Broadcast()
```

<a id="sym-1053728"></a>

## SSurfaceProperties::OnCustomPanValueCommitted

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 884 · function

```
void SSurfaceProperties::OnCustomPanValueCommitted(int32 NewValue,ETextCommit::Type CommitInfo,TextureCoordChannel Channel)
```

AST · строки 884–892

```
886 Если (CommitInfo == ETextCommit::OnEnter)
888   Вызывает OnPanTexture( NewValue, Channel)
891 Вызывает CustomPanButtoms[Channel].Pin()->SetIsOpen(false)
```

<a id="sym-1053729"></a>

## SSurfaceProperties::OnScaleLabelClicked

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 894 · function

```
void SSurfaceProperties::OnScaleLabelClicked()
```

AST · строки 894–898

```
896 Записывает в bUseRelativeScaling значение !bUseRelativeScaling
897 Вызывает GConfig->SetBool(TEXT("SurfaceSelection"), TEXT("UseRelativeScaling"), bUseRelativeScaling, GEditorPerProjectIni)
```

<a id="sym-1053730"></a>

## SSurfaceProperties::GetScalingLabel

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 900 · function

```
FText SSurfaceProperties::GetScalingLabel() const
```

AST · строки 900–903

```
902 Возвращает (bUseRelativeScaling) ? LOCTEXT("ScaleRelativeTitle", "Scale Relative:") : LOCTEXT("ScaleTitle", "Scale:")
```

<a id="sym-1053731"></a>

## SSurfaceProperties::OnGenerateScaleTableRow

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 905 · function

```
TSharedRef<ITableRow> SSurfaceProperties::OnGenerateScaleTableRow(TSharedPtr<FString> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 905–911

```
907 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) [ SNew(STextBlock) .Text(FText::FromString(*Item.Get())) ]
```

<a id="sym-1053732"></a>

## SSurfaceProperties::OnScaleSelectionChanged

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 913 · function

```
void SSurfaceProperties::OnScaleSelectionChanged(TSharedPtr<FString> ProposedSelection,ESelectInfo::Type SelectInfo,TextureCoordChannel Channel)
```

AST · строки 913–923

```
915 Если (ProposedSelection.IsValid())
917   Объявляет — float Scaling = FCString::Atof(*(*ProposedSelection.Get()));
918   Вызывает OnScaleValueCommitted(Scaling, ETextCommit::OnEnter, Channel)
920   Вызывает ScalingListViews[Channel].Pin()->ClearSelection()
921   Вызывает ScalingComboButton[Channel].Pin()->SetIsOpen(false)
```

<a id="sym-1053733"></a>

## SSurfaceProperties::OnScaleValueCommitted

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 925 · function

```
void SSurfaceProperties::OnScaleValueCommitted(float Value,ETextCommit::Type CommitInfo,TextureCoordChannel Channel)
```

AST · строки 925–939

```
927 Если (bPreserveScaleRatio)
929   Записывает в CachedScalingValueU значение CachedScalingValueV = Value
931 Иначе
931   Если (Channel == UChannel)
933     Записывает в CachedScalingValueU значение Value
935   Иначе
937     Записывает в CachedScalingValueV значение Value
```

<a id="sym-1053734"></a>

## SSurfaceProperties::OnGetScalingValue

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 941 · function

```
TOptional<float> SSurfaceProperties::OnGetScalingValue(TextureCoordChannel Channel) const
```

AST · строки 941–944

```
943 Возвращает (Channel == UChannel) ? CachedScalingValueU : CachedScalingValueV
```

<a id="sym-1053735"></a>

## SSurfaceProperties::OnApplyScaling

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 946 · function

```
FReply SSurfaceProperties::OnApplyScaling()
```

AST · строки 946–950

```
948 Вызывает OnScaleTexture(CachedScalingValueU,CachedScalingValueV,bUseRelativeScaling)
949 Возвращает FReply::Handled()
```

<a id="sym-1053736"></a>

## SSurfaceProperties::GetPreserveScaleRatioImage

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 952 · function

```
const FSlateBrush * SSurfaceProperties::GetPreserveScaleRatioImage() const
```

AST · строки 952–955

```
954 Возвращает bPreserveScaleRatio ? FAppStyle::GetBrush( TEXT("Icons.Lock") ) : FAppStyle::GetBrush( TEXT("Icons.Unlock") )
```

<a id="sym-1053737"></a>

## SSurfaceProperties::IsPreserveScaleRatioChecked

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 957 · function

```
ECheckBoxState SSurfaceProperties::IsPreserveScaleRatioChecked() const
```

Выбирает возвращаемое выражение по условию bPreserveScaleRatio. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 957–960

```
959 Возвращает bPreserveScaleRatio ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1053738"></a>

## SSurfaceProperties::OnPreserveScaleRatioToggled

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 962 · function

```
void SSurfaceProperties::OnPreserveScaleRatioToggled(ECheckBoxState NewState)
```

AST · строки 962–967

```
964 Записывает в bPreserveScaleRatio значение (NewState == ECheckBoxState::Checked) ? true : false
965 Записывает в CachedScalingValueV значение CachedScalingValueU
966 Вызывает GConfig->SetBool(TEXT("SurfaceSelection"), TEXT("PreserveScaleRatio"), bPreserveScaleRatio, GEditorPerProjectIni)
```

<a id="sym-1053739"></a>

## SSurfaceProperties::OnCustomRotateValueCommitted

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 969 · function

```
void SSurfaceProperties::OnCustomRotateValueCommitted(int32 NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 969–977

```
971 Если (CommitInfo == ETextCommit::OnEnter)
973   Вызывает OnRotateTexture(NewValue,Rotate)
976 Вызывает CustomRotationButton.Pin()->SetIsOpen(false)
```

<a id="sym-1053740"></a>

## SSurfaceProperties::GetTogglePanDirectionImage

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 979 · function

```
const FSlateBrush * SSurfaceProperties::GetTogglePanDirectionImage(TextureCoordChannel Channel) const
```

AST · строки 979–987

```
981 Если (Channel == UChannel)
983   Возвращает bUseNegativePanningU ? FAppStyle::GetBrush( TEXT("SurfaceDetails.PanUNegative") ) : FAppStyle::GetBrush( TEXT("SurfaceDetails.PanUPositive") )
986 Возвращает bUseNegativePanningV ? FAppStyle::GetBrush( TEXT("SurfaceDetails.PanVNegative") ) : FAppStyle::GetBrush( TEXT("SurfaceDetails.PanVPositive") )
```

<a id="sym-1053741"></a>

## SSurfaceProperties::IsUsingNegativePanning

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 989 · function

```
ECheckBoxState SSurfaceProperties::IsUsingNegativePanning(TextureCoordChannel Channel) const
```

AST · строки 989–997

```
991 Если (Channel == UChannel)
993   Возвращает bUseNegativePanningU ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
996 Возвращает bUseNegativePanningV ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1053742"></a>

## SSurfaceProperties::OnTogglePanningDirection

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 999 · function

```
void SSurfaceProperties::OnTogglePanningDirection(ECheckBoxState NewState,TextureCoordChannel Channel)
```

AST · строки 999–1003

```
1001 Объявляет — bool CheckBoxState = (NewState == ECheckBoxState::Checked) ? true : false;
1002 Операция — (Channel == UChannel) ? bUseNegativePanningU = CheckBoxState : bUseNegativePanningV = CheckBoxState
```

<a id="sym-1053743"></a>

## SSurfaceProperties::GetToggleRotationDirectionImage

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 1005 · function

```
const FSlateBrush * SSurfaceProperties::GetToggleRotationDirectionImage() const
```

AST · строки 1005–1008

```
1007 Возвращает bUseNegativeRotation ? FAppStyle::GetBrush( TEXT("SurfaceDetails.ClockwiseRotation") ) : FAppStyle::GetBrush( TEXT("SurfaceDetails.AntiClockwiseRotation") )
```

<a id="sym-1053744"></a>

## SSurfaceProperties::IsUsingNegativeRotation

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 1010 · function

```
ECheckBoxState SSurfaceProperties::IsUsingNegativeRotation() const
```

Выбирает возвращаемое выражение по условию bUseNegativeRotation. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 1010–1013

```
1012 Возвращает bUseNegativeRotation ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1053745"></a>

## SSurfaceProperties::OnToggleRotationDirection

Source/Editor/LevelEditor/Private/SSurfaceProperties.cpp, строка 1015 · function

```
void SSurfaceProperties::OnToggleRotationDirection(ECheckBoxState NewState)
```

AST · строки 1015–1018

```
1017 Записывает в bUseNegativeRotation значение (NewState == ECheckBoxState::Checked) ? true : false
```

<a id="sym-1053746"></a>

## SSurfaceProperties::SLATE_BEGIN_ARGS

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 30 · function

```
SSurfaceProperties::SLATE_BEGIN_ARGS(SSurfaceProperties)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1053747"></a>

## SSurfaceProperties::SLATE_END_ARGS

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 31 · prototype

```
SSurfaceProperties::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1053748"></a>

## SSurfaceProperties::GetWorld

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 36 · function

```
UWorld * SSurfaceProperties::GetWorld() const
```

AST · строки 36–36

```
36 Возвращает GWorld
```

<a id="sym-1053749"></a>

## SSurfaceProperties::NotifyPostChange

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 53 · prototype

```
void SSurfaceProperties::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053726)

Комментарий исходника

```
FNotifyHook Interface
```

<a id="sym-1053750"></a>

## SSurfaceProperties::AddReferencedObjects

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 56 · prototype

```
void SSurfaceProperties::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053722)

Комментарий исходника

```
FGCObject Interface
```

<a id="sym-1053751"></a>

## SSurfaceProperties::GetReferencerName

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 57 · prototype

```
FString SSurfaceProperties::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053723)

<a id="sym-1053752"></a>

## SSurfaceProperties::ConstructTexturePan

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 63 · prototype

```
TSharedRef<SWidget> SSurfaceProperties::ConstructTexturePan()
```

Комментарий исходника

```
Creates Pan texture controls
@returns Shared Reference to a widget containing constructed UI elements
```

<a id="sym-1053753"></a>

## SSurfaceProperties::ConstructTextureRotate

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 69 · prototype

```
TSharedRef<SWidget> SSurfaceProperties::ConstructTextureRotate()
```

Комментарий исходника

```
Creates Rotate texture controls
@returns Shared Reference to a widget containing constructed UI elements
```

<a id="sym-1053754"></a>

## SSurfaceProperties::ConstructTextureFlip

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 75 · prototype

```
TSharedRef<SWidget> SSurfaceProperties::ConstructTextureFlip()
```

Комментарий исходника

```
Creates Flip texture controls
@returns Shared Reference to a widget containing constructed UI elements
```

<a id="sym-1053755"></a>

## SSurfaceProperties::ConstructTextureScale

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 81 · prototype

```
TSharedRef<SWidget> SSurfaceProperties::ConstructTextureScale()
```

Комментарий исходника

```
Creates Scale texture controls
@returns Shared Reference to a widget containing constructed UI elements
```

<a id="sym-1053756"></a>

## SSurfaceProperties::ConstructLighting

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 87 · prototype

```
TSharedRef<SWidget> SSurfaceProperties::ConstructLighting()
```

Комментарий исходника

```
Creates Lighting controls
@returns Shared Reference to a widget containing constructed UI elements
```

<a id="sym-1053757"></a>

## SSurfaceProperties::OnPanTexture

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 96 · prototype

```
FReply SSurfaceProperties::OnPanTexture(int32 PanAmount,TextureCoordChannel Channel)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053718)

Комментарий исходника

```
Pans the texture on the selected surfaces
@param PanAmount			- The amount to pan the texture coordinates.
@param Channel			- The Texture coordinate channel to perform the operation on.

@return Always returns FReply::Handled()
```

<a id="sym-1053758"></a>

## SSurfaceProperties::OnRotateTexture

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 105 · prototype

```
FReply SSurfaceProperties::OnRotateTexture(int32 RotationAmount,RotationAction Action)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053719)

Комментарий исходника

```
Rotates the texture on the selected surfaces
@param RotationAmount	- The amount in Degrees to rotate the texture. 
@param Action			- Dictates whether to Rotate by the passed in amount or Flip the texture

@return Always returns FReply::Handled()
```

<a id="sym-1053759"></a>

## SSurfaceProperties::OnFlipTexture

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 113 · prototype

```
FReply SSurfaceProperties::OnFlipTexture(TextureCoordChannel Channel)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053720)

Комментарий исходника

```
Flips the texture on the selected surfaces
@param Channel			- which texture coordinate Channel to flip the texture around.

@return Always returns FReply::Handled()
```

<a id="sym-1053760"></a>

## SSurfaceProperties::OnScaleTexture

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 121 · prototype

```
void SSurfaceProperties::OnScaleTexture(float InScaleU,float InScaleV,bool InRelative)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053721)

Комментарий исходника

```
Scales the texture on the selected surfaces
@param InScaleU			- Value to scale the U texture coordinate by.
@param InScaleV			- Value to scale the V texture coordinate by.
@param InRelative		- Whether to scale the coordinates relatively or absolutely.
```

<a id="sym-1053761"></a>

## SSurfaceProperties::SetLightmassSettingsForSelectedSurfaces

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 127 · prototype

```
void SSurfaceProperties::SetLightmassSettingsForSelectedSurfaces(FLightmassPrimitiveSettings & InSettings)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053727)

Комментарий исходника

```
Updates the selected surfaces light mass settings.
@param InSettings		- Updated settings to be applied to surfaces
```

<a id="sym-1053762"></a>

## SSurfaceProperties::GetLightmapResolutionValue

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 133 · prototype

```
TOptional<float> SSurfaceProperties::GetLightmapResolutionValue() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053724)

Комментарий исходника

```
Called by the lightmap resolution control to access what value to display.
@return Value to display
```

<a id="sym-1053763"></a>

## SSurfaceProperties::OnLightmapResolutionCommitted

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 139 · prototype

```
void SSurfaceProperties::OnLightmapResolutionCommitted(float NewValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053725)

Комментарий исходника

```
Called when the lightmap resolution field has been updated
@param NewValue			- New Lightmap resolution value
```

<a id="sym-1053764"></a>

## SSurfaceProperties::OnScaleSelectionChanged

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 147 · prototype

```
void SSurfaceProperties::OnScaleSelectionChanged(TSharedPtr<FString> ProposedSelection,ESelectInfo::Type SelectInfo,TextureCoordChannel Channel)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053732)

Комментарий исходника

```
Called when a new value is chosen from the scale Combobuttons drop down menu.
@param ProposedSelection	- Value chosen from the menu, to be applied as the new scale value
@param Channel			- Texture coordinate channel to operate on
@param SelectInfo		- Provides context on how the selection changed
```

<a id="sym-1053765"></a>

## SSurfaceProperties::OnScaleValueCommitted

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 154 · prototype

```
void SSurfaceProperties::OnScaleValueCommitted(float Value,ETextCommit::Type CommitInfo,TextureCoordChannel Channel)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053733)

Комментарий исходника

```
Called when a new Scale value is typed into the editable text field on a scale Combobutton.
@param Channel			- Texture coordinate channel to operate on
@param Value				- New value to be set as the scaling factor
```

<a id="sym-1053766"></a>

## SSurfaceProperties::OnGetScalingValue

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 161 · prototype

```
TOptional<float> SSurfaceProperties::OnGetScalingValue(TextureCoordChannel Channel) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053734)

Комментарий исходника

```
Called by the scaling combobuttons to access what value to display.
@param Channel			- Texture coordinate channel to operate on
@returns Value to display (CachedScalingValueU or CachedScalingValueV)
```

<a id="sym-1053767"></a>

## SSurfaceProperties::OnApplyScaling

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 167 · prototype

```
FReply SSurfaceProperties::OnApplyScaling()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053735)

Комментарий исходника

```
Called by the Apply button in the scaling field, results in 
executing a scaling operation using the values from the scaling factors.
```

<a id="sym-1053768"></a>

## SSurfaceProperties::GetPreserveScaleRatioImage

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 173 · prototype

```
const FSlateBrush * SSurfaceProperties::GetPreserveScaleRatioImage() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053736)

Комментарий исходника

```
Called by the Preserve Scaling Ratio control to access which image to display
@returns A FSlateBursh pointer to the correct image to display
```

<a id="sym-1053769"></a>

## SSurfaceProperties::OnPreserveScaleRatioToggled

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 179 · prototype

```
void SSurfaceProperties::OnPreserveScaleRatioToggled(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053738)

Комментарий исходника

```
Called by the Preserve Scaling Ratio control when clicked
@param NewState			- The new state which the control has entered into
```

<a id="sym-1053770"></a>

## SSurfaceProperties::IsPreserveScaleRatioChecked

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 185 · prototype

```
ECheckBoxState SSurfaceProperties::IsPreserveScaleRatioChecked() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053737)

Комментарий исходника

```
called by the Preserve scaling ratio control to determine whether or not the control is toggled
@returns The appropriate Checked state for whether the control is toggled
```

<a id="sym-1053771"></a>

## SSurfaceProperties::OnGenerateScaleTableRow

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 194 · prototype

```
TSharedRef<ITableRow> SSurfaceProperties::OnGenerateScaleTableRow(TSharedPtr<FString> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053731)

Комментарий исходника

```
Constructs the internal Table rows of the Scale combobuttons menu. 
@param Item				- Table entry to generate row for 
@param OwnerTable		- Table entry parent table

@return Shared reference to a newly generated TableRow
```

<a id="sym-1053772"></a>

## SSurfaceProperties::OnScaleLabelClicked

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 200 · prototype

```
void SSurfaceProperties::OnScaleLabelClicked()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053729)

Комментарий исходника

```
Toggles Scale mode from Relative to Absolute, called when Scale label clicked
@param Payload			- Required by delegate format, ignored in this case.
```

<a id="sym-1053773"></a>

## SSurfaceProperties::GetScalingLabel

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 205 · prototype

```
FText SSurfaceProperties::GetScalingLabel() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053730)

Комментарий исходника

```
Returns the text for the scaling label, determined by the value of bUseRelativeScaling
```

<a id="sym-1053774"></a>

## SSurfaceProperties::OnCustomPanValueCommitted

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 212 · prototype

```
void SSurfaceProperties::OnCustomPanValueCommitted(int32 NewValue,ETextCommit::Type CommitInfo,TextureCoordChannel Channel)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053728)

Комментарий исходника

```
Called with a value has been committed by one of the custom pan combobuttons
@param NewValue			- The amount to pan texture coordinate by. 
@param Channel			- Texture coordinate channel to apply the panning on.
```

<a id="sym-1053775"></a>

## SSurfaceProperties::OnCustomRotateValueCommitted

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 218 · prototype

```
void SSurfaceProperties::OnCustomRotateValueCommitted(int32 NewValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053739)

Комментарий исходника

```
Called when a custom rotate value has been set via the rotations combobutton.
@param NewValue			- Rotation value to be applied.
```

<a id="sym-1053776"></a>

## SSurfaceProperties::GetTogglePanDirectionImage

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 224 · prototype

```
const FSlateBrush * SSurfaceProperties::GetTogglePanDirectionImage(TextureCoordChannel Channel) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053740)

Комментарий исходника

```
Returns the image to display on the Toggle Pan Direction control, for the specified texture channel
@param Channel			- Texture Coordinate Channel this control operates on.
```

<a id="sym-1053777"></a>

## SSurfaceProperties::IsUsingNegativePanning

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 230 · prototype

```
ECheckBoxState SSurfaceProperties::IsUsingNegativePanning(TextureCoordChannel Channel) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053741)

Комментарий исходника

```
Returns the correct checkbox state for the specified texture channels panning state.
@param Channel			- Texture Coordinate Channel this control operates on.
```

<a id="sym-1053778"></a>

## SSurfaceProperties::OnTogglePanningDirection

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 237 · prototype

```
void SSurfaceProperties::OnTogglePanningDirection(ECheckBoxState NewState,TextureCoordChannel Channel)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053742)

Комментарий исходника

```
Toggles the specified texture channels panning state.
@param NewState			- State of the toggled control. 
@param Channel			- Texture Coordinate Channel this control operates on.
```

<a id="sym-1053779"></a>

## SSurfaceProperties::GetToggleRotationDirectionImage

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 242 · prototype

```
const FSlateBrush * SSurfaceProperties::GetToggleRotationDirectionImage() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053743)

Комментарий исходника

```
Returns the image to display on the Toggle Rotation Direction control.
```

<a id="sym-1053780"></a>

## SSurfaceProperties::IsUsingNegativeRotation

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 247 · prototype

```
ECheckBoxState SSurfaceProperties::IsUsingNegativeRotation() const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053744)

Комментарий исходника

```
Returns the correct checkbox state for the current rotation directions state.
```

<a id="sym-1053781"></a>

## SSurfaceProperties::OnToggleRotationDirection

Source/Editor/LevelEditor/Private/SSurfaceProperties.h, строка 253 · prototype

```
void SSurfaceProperties::OnToggleRotationDirection(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053745)

Комментарий исходника

```
Toggles the Rotation directions state.
@param NewValue			- Rotation value to be applied.
```

<a id="sym-1053782"></a>

## USceneOutlinerWidgetFactory::RegisterWidgetPurposes

Source/Editor/LevelEditor/Private/TedsOutliner/SceneOutlinerWidgetFactory.cpp, строка 13 · function

```
void USceneOutlinerWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 13–21

```
15 Объявляет — using namespace UE::Editor::DataStorage;
17 Вызывает DataStorageUi.RegisterWidgetPurpose(IUiProvider::FPurposeInfo( "LevelEditor", "SceneOutliner", "ActorOutliner", IUiProvider::EPurposeType::UniqueByName, LOCTEXT("ActorOutlinerPurpose", "Widget used to generate the base ISceneOutliner widget.")))
```

<a id="sym-1053783"></a>

## USceneOutlinerWidgetFactory::RegisterWidgetConstructors

Source/Editor/LevelEditor/Private/TedsOutliner/SceneOutlinerWidgetFactory.cpp, строка 23 · function

```
void USceneOutlinerWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 23–30

```
26 Объявляет — using namespace UE::Editor::DataStorage::Queries;
28 Вызывает DataStorageUi.RegisterWidgetFactory<FSceneOutlinerWidgetConstructor>(DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo( "LevelEditor", "SceneOutliner", "ActorOutliner").GeneratePurposeID()))
```

<a id="sym-1053784"></a>

## FSceneOutlinerWidgetConstructor::FSceneOutlinerWidgetConstructor

Source/Editor/LevelEditor/Private/TedsOutliner/SceneOutlinerWidgetFactory.cpp, строка 32 · function

```
FSceneOutlinerWidgetConstructor::FSceneOutlinerWidgetConstructor()
```

AST · строки 32–35

```
33 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
34 Пустое тело функции.
```

<a id="sym-1053785"></a>

## FSceneOutlinerWidgetConstructor::CreateWidget

Source/Editor/LevelEditor/Private/TedsOutliner/SceneOutlinerWidgetFactory.cpp, строка 37 · function

```
TSharedPtr<SWidget> FSceneOutlinerWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 37–67

```
44 Объявляет — using namespace UE::Editor::DataStorage;
46 Объявляет — TWeakPtr<ILevelEditor> LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor")).GetLevelEditorInstance();
48 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
49 Если (TSharedPtr<ILevelEditor> LevelEditorPinned = LevelEditor.Pin())
52   Объявляет — FName TabIdentifier = LevelEditorTabIds::LevelEditorSceneOutliner;
54   Объявляет — const FMetaDataEntryView OutlinerIdMeta = Arguments.FindGeneric("OutlinerIdentifier");
55   Если (const FString* const* IdMetaData = OutlinerIdMeta.TryGetExact<const FString*>())
57     Записывает в TabIdentifier значение FName(**IdMetaData)
59   Вызывает LevelEditorPinned->GetSceneOutlinerInitializationOptions(TabIdentifier, InitOptions)
62 Объявляет — FSceneOutlinerModule& SceneOutlinerModule = FModuleManager::Get().LoadModuleChecked<FSceneOutlinerModule>("SceneOutliner");
63 Объявляет — TSharedRef<ISceneOutliner> Outliner = SceneOutlinerModule.CreateActorBrowser(InitOptions);
64 Вызывает DataStorage->AddColumn(WidgetRow, FSceneOutlinerColumn { .Outliner = Outliner })
66 Возвращает Outliner
```

<a id="sym-1053786"></a>

## USceneOutlinerWidgetFactory::~USceneOutlinerWidgetFactory

Source/Editor/LevelEditor/Private/TedsOutliner/SceneOutlinerWidgetFactory.h, строка 24 · prototype

```
USceneOutlinerWidgetFactory::~USceneOutlinerWidgetFactory()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1053787"></a>

## USceneOutlinerWidgetFactory::RegisterWidgetPurposes

Source/Editor/LevelEditor/Private/TedsOutliner/SceneOutlinerWidgetFactory.h, строка 26 · prototype

```
void USceneOutlinerWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053782)

<a id="sym-1053788"></a>

## USceneOutlinerWidgetFactory::RegisterWidgetConstructors

Source/Editor/LevelEditor/Private/TedsOutliner/SceneOutlinerWidgetFactory.h, строка 28 · prototype

```
void USceneOutlinerWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053783)

<a id="sym-1053789"></a>

## FSceneOutlinerWidgetConstructor::FSceneOutlinerWidgetConstructor

Source/Editor/LevelEditor/Private/TedsOutliner/SceneOutlinerWidgetFactory.h, строка 38 · prototype

```
FSceneOutlinerWidgetConstructor::FSceneOutlinerWidgetConstructor()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053784)

<a id="sym-1053790"></a>

## FSceneOutlinerWidgetConstructor::~FSceneOutlinerWidgetConstructor

Source/Editor/LevelEditor/Private/TedsOutliner/SceneOutlinerWidgetFactory.h, строка 39 · prototype

```
FSceneOutlinerWidgetConstructor::~FSceneOutlinerWidgetConstructor()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1053791"></a>

## FSceneOutlinerWidgetConstructor::CreateWidget

Source/Editor/LevelEditor/Private/TedsOutliner/SceneOutlinerWidgetFactory.h, строка 41 · prototype

```
TSharedPtr<SWidget> FSceneOutlinerWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053785)

<a id="sym-1053792"></a>

## UE::Editor::LevelViewportInteractions::ProcessClick

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.cpp, строка 21 · function

```
void UE::Editor::LevelViewportInteractions::ProcessClick(FEditorViewportClient * InEditorViewportClient,const FViewportClick & InViewportClick,HHitProxy * InHitProxy)
```

AST · строки 21–100

```
23 Если (!InEditorViewportClient)
25   Завершает вызов без значения
28 Если (!InEditorViewportClient->IsLevelEditorClient())
30   Завершает вызов без значения
33 Объявляет — FEditorModeTools* ModeTools = InEditorViewportClient->GetModeTools();
34 Если (!ModeTools)
36   Завершает вызов без значения
39 Объявляет — UBrushEditingSubsystem* BrushSubsystem = GEditor->GetEditorSubsystem<UBrushEditingSubsystem>();
41 Если (ModeTools->HandleClick(InEditorViewportClient, InHitProxy, InViewportClick))
43   Завершает вызов без значения
46 Объявляет — const FTypedElementHandle HitElement = InHitProxy ? InHitProxy->GetElementHandle() : FTypedElementHandle();
48 Если (InHitProxy == nullptr)
50   Вызывает UE::Editor::ViewportSelectionUtilities::ClickBackdrop(InEditorViewportClient,InViewportClick)
52 Иначе
52   Если (GUnrealEd->ComponentVisManager.HandleClick(InEditorViewportClient, InHitProxy, InViewportClick))
56   Иначе
56     Если (HitElement && UE::Editor::ViewportSelectionUtilities::ClickElement(InEditorViewportClient, HitElement, InViewportClick))
60     Иначе
60       Если (InHitProxy->IsA(HBSPBrushVert::StaticGetType()) && static_cast<HBSPBrushVert*>(InHitProxy)->Brush.IsValid())
62         Объявляет — FVector Vertex = FVector(*static_cast<HBSPBrushVert*>(InHitProxy)->Vertex);
63         Вызывает UE::Editor::ViewportSelectionUtilities::ClickBrushVertex(InEditorViewportClient, static_cast<HBSPBrushVert*>(InHitProxy)->Brush.Get(),&Vertex,InViewportClick)
65       Иначе
65         Если (InHitProxy->IsA(HStaticMeshVert::StaticGetType()))
67           Вызывает UE::Editor::ViewportSelectionUtilities::ClickStaticMeshVertex(InEditorViewportClient, static_cast<HStaticMeshVert*>(InHitProxy)->Actor, static_cast<HStaticMeshVert*>(InHitProxy)->Vertex,InViewportClick)
71         Иначе
71           Если (BrushSubsystem && BrushSubsystem->ProcessClickOnBrushGeometry(InEditorViewportClient, InHitProxy, InViewportClick))
75           Иначе
75             Если (InHitProxy->IsA(HModel::StaticGetType()))
77               Объявляет — HModel* ModelHit = static_cast<HModel*>(InHitProxy);
80               Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( InEditorViewportClient->Viewport, InEditorViewportClient->GetScene(), InEditorViewportClient->EngineShowFlags ));
81               Объявляет — FSceneView* SceneView = InEditorViewportClient->CalcSceneView( &ViewFamily );
83               Объявляет — uint32 SurfaceIndex = INDEX_NONE;
84               Если (ModelHit->ResolveSurface(SceneView,InViewportClick.GetClickPos().X,InViewportClick.GetClickPos().Y,SurfaceIndex))
86                 Вызывает UE::Editor::ViewportSelectionUtilities::ClickSurface(InEditorViewportClient, ModelHit->GetModel(),SurfaceIndex,InViewportClick)
89             Иначе
89               Если (InHitProxy->IsA(HLevelSocketProxy::StaticGetType()))
91                 Вызывает UE::Editor::ViewportSelectionUtilities::ClickLevelSocket(InEditorViewportClient, InHitProxy, InViewportClick)
93               Иначе
93                 Если (InViewportClick.GetKey() == EKeys::LeftMouseButton && !InViewportClick.IsControlDown() && !InViewportClick.IsShiftDown() && !InViewportClick.IsAltDown())
98                   Вызывает UE::Editor::ViewportSelectionUtilities::ClickBackdrop(InEditorViewportClient, InViewportClick)
```

<a id="sym-1053793"></a>

## ULevelViewportClickSelection::ULevelViewportClickSelection

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.cpp, строка 103 · function

```
ULevelViewportClickSelection::ULevelViewportClickSelection()
```

AST · строки 103–107

```
105 Записывает в InteractionName значение TEXT("Level Viewport Click Selection")
106 Записывает в Groups значение { UE::Editor::ViewportInteractions::ViewportClick }
```

<a id="sym-1053794"></a>

## ULevelViewportClickSelection::BuildBehaviors

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.cpp, строка 109 · function

```
void ULevelViewportClickSelection::BuildBehaviors()
```

AST · строки 109–130

```
111 Вызывает Super::BuildBehaviors()
113 Объявляет — using namespace UE::Editor::ViewportInteractions;
115 Если (UViewportClickBehavior* ClickBehavior = ClickBehaviorWeak.Get())
117   Вызывает ClickBehavior->SetBindings({ EKeys::LeftMouseButton, FButtonBinding(EKeys::LeftControl).Required(false), FButtonBinding(EKeys::LeftCommand).Required(false), FButtonBinding(EKeys::LeftAlt).Required(false), FButtonBinding(EKeys::LeftShift).Required(false) })
126 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>();
127 Вызывает HoverBehavior->Initialize(this)
128 Вызывает HoverBehavior->SetDefaultPriority(CLICK_PRIORITY)
129 Вызывает RegisterInputBehavior(HoverBehavior)
```

<a id="sym-1053795"></a>

## ULevelViewportClickSelection::OnClickDown

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.cpp, строка 132 · function

```
void ULevelViewportClickSelection::OnClickDown(const FInputDeviceRay & InClickPos)
```

AST · строки 132–138

```
134 Если (!OnUpdateHover(InClickPos))
136   Вызывает SetMouseCursorOverride(EMouseCursor::Default)
```

<a id="sym-1053796"></a>

## ULevelViewportClickSelection::BeginHoverSequenceHitTest

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.cpp, строка 140 · function

```
FInputRayHit ULevelViewportClickSelection::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 140–160

```
142 Если (LastPosition.IsSet() && LastPosition.GetValue() == PressPos.ScreenPosition)
145   Возвращает LastResult.Get(false) ? FInputRayHit(0.0f) : FInputRayHit()
148 Объявляет — const HHitProxy* HitProxy = GetHitProxy(PressPos);
149 Записывает в LastProxyId значение HitProxy ? HitProxy->Id : FHitProxyId()
150 Записывает в LastPosition значение PressPos.ScreenPosition
152 Если (HitProxy)
154   Записывает в LastResult значение true
155   Возвращает FInputRayHit(0.0)
158 Записывает в LastResult значение false
159 Возвращает FInputRayHit()
```

<a id="sym-1053797"></a>

## ULevelViewportClickSelection::OnBeginHover

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.cpp, строка 162 · function

```
void ULevelViewportClickSelection::OnBeginHover(const FInputDeviceRay & DevicePos)
```

Передаёт управление OnUpdateHover с аргументами DevicePos. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает OnUpdateHover(DevicePos)
```

<a id="sym-1053798"></a>

## ULevelViewportClickSelection::OnUpdateHover

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.cpp, строка 167 · function

```
bool ULevelViewportClickSelection::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 167–186

```
169 Объявляет — const TRefCountPtr<HHitProxy> LastProxy = GetHitProxyById(LastProxyId);
170 Записывает в LastProxyId значение FHitProxyId()
172 Если (LastProxy.IsValid())
174   Объявляет — const EMouseCursor::Type Cursor = FEditorViewportSelectability::PassesAdditionalObjectSelectablePredicates(LastProxy) ? LastProxy->GetMouseCursor() : EMouseCursor::Default;
178   Вызывает SetMouseCursorOverride(Cursor)
179   Если (FEditorViewportClient* Client = GetEditorViewportClient())
181     Вызывает Client->CheckHoveredHitProxy(LastProxy)
185 Возвращает true
```

<a id="sym-1053799"></a>

## ULevelViewportClickSelection::OnEndHover

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.cpp, строка 188 · function

```
void ULevelViewportClickSelection::OnEndHover()
```

AST · строки 188–197

```
190 Вызывает LastPosition.Reset()
191 Записывает в LastProxyId значение FHitProxyId()
192 Вызывает ClearMouseCursorOverride()
193 Если (FEditorViewportClient* Client = GetEditorViewportClient())
195   Вызывает Client->CheckHoveredHitProxy(nullptr)
```

<a id="sym-1053800"></a>

## ULevelViewportClickSelection::ProcessClick_Internal

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.cpp, строка 199 · function

```
void ULevelViewportClickSelection::ProcessClick_Internal(const FViewportClick & InViewportClick,HHitProxy * InHitProxy,FSceneView & View)
```

AST · строки 199–202

```
201 Вызывает UE::Editor::LevelViewportInteractions::ProcessClick(GetEditorViewportClient(), InViewportClick, InHitProxy)
```

<a id="sym-1053801"></a>

## ULevelViewportClickContextMenu::ULevelViewportClickContextMenu

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.cpp, строка 204 · function

```
ULevelViewportClickContextMenu::ULevelViewportClickContextMenu()
```

AST · строки 204–208

```
206 Записывает в InteractionName значение TEXT("Level Viewport Context Menu")
207 Записывает в Groups значение { UE::Editor::ViewportInteractions::ViewportClick }
```

<a id="sym-1053802"></a>

## ULevelViewportClickContextMenu::BuildBehaviors

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.cpp, строка 210 · function

```
void ULevelViewportClickContextMenu::BuildBehaviors()
```

AST · строки 210–226

```
212 Вызывает Super::BuildBehaviors()
214 Объявляет — using namespace UE::Editor::ViewportInteractions;
216 Если (UViewportClickBehavior* ClickBehavior = ClickBehaviorWeak.Get())
218   Вызывает ClickBehavior->SetBindings({ EKeys::RightMouseButton, FButtonBinding(EKeys::LeftControl).Required(false), FButtonBinding(EKeys::LeftCommand).Required(false), FButtonBinding(EKeys::LeftAlt).Required(false), FButtonBinding(EKeys::LeftShift).Required(false) })
```

<a id="sym-1053803"></a>

## ULevelViewportSetPivot::ULevelViewportSetPivot

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.cpp, строка 228 · function

```
ULevelViewportSetPivot::ULevelViewportSetPivot()
```

AST · строки 228–232

```
230 Записывает в InteractionName значение TEXT("Level Viewport Set Pivot")
231 Записывает в Groups значение { UE::Editor::ViewportInteractions::ViewportClick }
```

<a id="sym-1053804"></a>

## ULevelViewportSetPivot::BuildBehaviors

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.cpp, строка 234 · function

```
void ULevelViewportSetPivot::BuildBehaviors()
```

AST · строки 234–245

```
236 Вызывает Super::BuildBehaviors()
238 Если (UViewportClickBehavior* ClickBehavior = ClickBehaviorWeak.Get())
240   Вызывает ClickBehavior->SetBindings({ EKeys::MiddleMouseButton, EKeys::LeftAlt })
```

<a id="sym-1053805"></a>

## ULevelViewportSetPivot::ProcessClick_Internal

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.cpp, строка 247 · function

```
void ULevelViewportSetPivot::ProcessClick_Internal(const FViewportClick & InViewportClick,HHitProxy * InHitProxy,FSceneView & View)
```

AST · строки 247–256

```
249 Если (GEditor)
254   Вызывает GEditor->SetPivot(GEditor->ClickLocation, true, false, true)
```

<a id="sym-1053806"></a>

## ULevelViewportDoubleClickBehavior::GetCapturePriority

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.cpp, строка 258 · function

```
TOptional<FInputCapturePriority> ULevelViewportDoubleClickBehavior::GetCapturePriority(UE::Editor::ViewportInteractions::EInputStage Stage,const FInputDeviceState & InputState) const
```

AST · строки 258–265

```
260 Если (InputState.Mouse.Left.bDoubleClicked)
262   Возвращает FInputCapturePriority(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY - 1)
264 Возвращает TOptional<FInputCapturePriority>()
```

<a id="sym-1053807"></a>

## ULevelViewportDoubleClick::ULevelViewportDoubleClick

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.cpp, строка 267 · function

```
ULevelViewportDoubleClick::ULevelViewportDoubleClick()
```

AST · строки 267–271

```
269 Записывает в InteractionName значение TEXT("Level Viewport Double Click")
270 Записывает в Groups значение { UE::Editor::ViewportInteractions::ViewportClick }
```

<a id="sym-1053808"></a>

## ULevelViewportDoubleClick::BuildBehaviors

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.cpp, строка 273 · function

```
void ULevelViewportDoubleClick::BuildBehaviors()
```

AST · строки 273–282

```
275 Объявляет — ULevelViewportDoubleClickBehavior* ClickBehavior = NewObject<ULevelViewportDoubleClickBehavior>();
276 Вызывает ClickBehavior->Initialize(this)
278 Вызывает ClickBehavior->SetAllowsCaptureStealing(true)
279 Вызывает RegisterInputBehavior(ClickBehavior)
281 Записывает в ClickBehaviorWeak значение ClickBehavior
```

<a id="sym-1053809"></a>

## ULevelViewportClickSelection::ULevelViewportClickSelection

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.h, строка 22 · prototype

```
UE_API ULevelViewportClickSelection::ULevelViewportClickSelection()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053793)

<a id="sym-1053810"></a>

## ULevelViewportClickSelection::OnClickDown

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.h, строка 24 · prototype

```
UE_API void ULevelViewportClickSelection::OnClickDown(const FInputDeviceRay & InClickPos)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053795)

<a id="sym-1053811"></a>

## ULevelViewportClickSelection::BeginHoverSequenceHitTest

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.h, строка 26 · prototype

```
UE_API FInputRayHit ULevelViewportClickSelection::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053796)

<a id="sym-1053812"></a>

## ULevelViewportClickSelection::OnBeginHover

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.h, строка 27 · prototype

```
UE_API void ULevelViewportClickSelection::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053797)

<a id="sym-1053813"></a>

## ULevelViewportClickSelection::OnUpdateHover

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.h, строка 28 · prototype

```
UE_API bool ULevelViewportClickSelection::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053798)

<a id="sym-1053814"></a>

## ULevelViewportClickSelection::OnEndHover

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.h, строка 29 · prototype

```
UE_API void ULevelViewportClickSelection::OnEndHover()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053799)

<a id="sym-1053815"></a>

## ULevelViewportClickSelection::BuildBehaviors

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.h, строка 32 · prototype

```
UE_API void ULevelViewportClickSelection::BuildBehaviors()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053794)

<a id="sym-1053816"></a>

## ULevelViewportClickSelection::ProcessClick_Internal

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.h, строка 33 · prototype

```
UE_API void ULevelViewportClickSelection::ProcessClick_Internal(const FViewportClick & InViewportClick,HHitProxy * InHitProxy,FSceneView & View)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053800)

<a id="sym-1053817"></a>

## ULevelViewportClickContextMenu::ULevelViewportClickContextMenu

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.h, строка 55 · prototype

```
UE_API ULevelViewportClickContextMenu::ULevelViewportClickContextMenu()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053801)

<a id="sym-1053818"></a>

## ULevelViewportClickContextMenu::BuildBehaviors

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.h, строка 58 · prototype

```
UE_API void ULevelViewportClickContextMenu::BuildBehaviors()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053802)

<a id="sym-1053819"></a>

## ULevelViewportSetPivot::ULevelViewportSetPivot

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.h, строка 70 · prototype

```
UE_API ULevelViewportSetPivot::ULevelViewportSetPivot()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053803)

<a id="sym-1053820"></a>

## ULevelViewportSetPivot::BuildBehaviors

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.h, строка 73 · prototype

```
UE_API void ULevelViewportSetPivot::BuildBehaviors()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053804)

<a id="sym-1053821"></a>

## ULevelViewportSetPivot::ProcessClick_Internal

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.h, строка 75 · prototype

```
UE_API void ULevelViewportSetPivot::ProcessClick_Internal(const FViewportClick & InViewportClick,HHitProxy * InHitProxy,FSceneView & View)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053805)

<a id="sym-1053822"></a>

## ULevelViewportDoubleClickBehavior::GetCapturePriority

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.h, строка 84 · prototype

```
UE_API TOptional<FInputCapturePriority> ULevelViewportDoubleClickBehavior::GetCapturePriority(UE::Editor::ViewportInteractions::EInputStage Stage,const FInputDeviceState & InputState) const
```

[Разбор связанной реализации](symbols-1054.md#sym-1053806)

<a id="sym-1053823"></a>

## ULevelViewportDoubleClick::ULevelViewportDoubleClick

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.h, строка 96 · prototype

```
UE_API ULevelViewportDoubleClick::ULevelViewportDoubleClick()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053807)

<a id="sym-1053824"></a>

## ULevelViewportDoubleClick::BuildBehaviors

Source/Editor/LevelEditor/Private/ViewportInteractions/LevelViewportClickSelection.h, строка 99 · prototype

```
UE_API void ULevelViewportDoubleClick::BuildBehaviors()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053808)

<a id="sym-1053825"></a>

## UE::LevelEditor::Private::IsLandscapeLODSettingChecked

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 50 · function

```
bool UE::LevelEditor::Private::IsLandscapeLODSettingChecked(FLevelEditorViewportClient & ViewportClient,int8 Value)
```

Результат определяет оператор == для левого операнда ViewportClient.LandscapeLODOverride и правого операнда Value.

AST · строки 50–53

```
52 Возвращает ViewportClient.LandscapeLODOverride == Value
```

<a id="sym-1053826"></a>

## UE::LevelEditor::Private::OnLandscapeLODChanged

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 55 · function

```
void UE::LevelEditor::Private::OnLandscapeLODChanged(FLevelEditorViewportClient & ViewportClient,int8 NewValue)
```

AST · строки 55–59

```
57 Записывает в ViewportClient.LandscapeLODOverride значение NewValue
58 Вызывает ViewportClient.Invalidate()
```

<a id="sym-1053827"></a>

## UE::LevelEditor::Private::GroupFoliageByOuter

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 61 · function

```
TMap<FName,TArray<UFoliageType * >> UE::LevelEditor::Private::GroupFoliageByOuter(const TArray<UFoliageType * > FoliageList)
```

AST · строки 61–85

```
63 Объявляет — TMap<FName, TArray<UFoliageType*>> Result;
65 Перебор — for (UFoliageType* FoliageType : FoliageList)
67   Если (FoliageType->IsAsset())
69     Вызывает Result.FindOrAdd(NAME_None).Add(FoliageType)
71   Иначе
73     Объявляет — FName LevelName = FoliageType->GetOutermost()->GetFName();
74     Вызывает Result.FindOrAdd(LevelName).Add(FoliageType)
78 Вызывает Result.KeySort( [](const FName& A, const FName& B) { return (A.LexicalLess(B) && B != NAME_None); } )
84 Возвращает Result
```

<a id="sym-1053828"></a>

## UE::LevelEditor::Private::GroupFoliageByOuter::__anon180724d70102

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 80 · function

```
UE::LevelEditor::Private::GroupFoliageByOuter::__anon180724d70102(const FName& A, const FName& B)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — []
81 Возвращает (A.LexicalLess(B) && B != NAME_None)
```

<a id="sym-1053829"></a>

## UE::LevelEditor::Private::PopulateMenuWithCommands

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 87 · function

```
void UE::LevelEditor::Private::PopulateMenuWithCommands(UToolMenu * Menu,TArray<FLevelViewportCommands::FShowMenuCommand> MenuCommands,int32 EntryOffset)
```

AST · строки 87–110

```
89 Объявляет — FToolMenuSection& Section = Menu->AddSection("Section");
93 Цикл — for (int32 EntryIndex = 0; EntryIndex < MenuCommands.Num(); ++EntryIndex)
95   Объявляет — FName EntryName = NAME_None;
97   Если (MenuCommands[EntryIndex].ShowMenuItem)
99     Записывает в EntryName значение MenuCommands[EntryIndex].ShowMenuItem->GetCommandName()
100     Вызывает ensure(Section.FindEntry(EntryName) == nullptr)
103   Вызывает Section.AddMenuEntry(EntryName, MenuCommands[EntryIndex].ShowMenuItem, MenuCommands[EntryIndex].LabelOverride)
105   Если (EntryIndex == EntryOffset - 1)
107     Вызывает Section.AddSeparator(NAME_None)
```

<a id="sym-1053830"></a>

## UE::LevelEditor::Private::PopulateShowLayersSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 112 · function

```
void UE::LevelEditor::Private::PopulateShowLayersSubmenu(UToolMenu * InMenu,TWeakPtr<::SLevelViewport> InViewport)
```

AST · строки 112–144

```
115 Объявляет — FToolMenuSection& Section = InMenu->AddSection("LevelViewportLayers");
116 Вызывает Section.AddMenuEntry(FLevelViewportCommands::Get().ShowAllLayers, LOCTEXT("ShowAllLabel", "Show All"))
117 Вызывает Section.AddMenuEntry(FLevelViewportCommands::Get().HideAllLayers, LOCTEXT("HideAllLabel", "Hide All"))
120 Если (TSharedPtr<::SLevelViewport> ViewportPinned = InViewport.Pin())
122   Объявляет — FToolMenuSection& Section = InMenu->AddSection("LevelViewportLayers2");
124   Объявляет — TArray<FName> AllLayerNames;
125   Объявляет — ULayersSubsystem* Layers = GEditor->GetEditorSubsystem<ULayersSubsystem>();
126   Вызывает Layers->AddAllLayerNamesTo(AllLayerNames)
128   Цикл — for (int32 LayerIndex = 0; LayerIndex < AllLayerNames.Num(); ++LayerIndex)
130     Объявляет — const FName LayerName = AllLayerNames[LayerIndex];
133     Объявляет — FUIAction Action( FExecuteAction::CreateSP(ViewportPinned.ToSharedRef(), &::SLevelViewport::ToggleShowLayer, LayerName), FCanExecuteAction(), FIsActionChecked::CreateSP(ViewportPinned.ToSharedRef(), &::SLevelViewport::IsLayerVisible, LayerName) );
139     Вызывает Section.AddMenuEntry( NAME_None, FText::FromName(LayerName), FText::GetEmpty(), FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-1053831"></a>

## UE::LevelEditor::Private::SetLevelViewportFOV

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 146 · function

```
void UE::LevelEditor::Private::SetLevelViewportFOV(const TSharedRef<::SLevelViewport> & InLevelViewport,float InValue)
```

AST · строки 146–167

```
148 Объявляет — bool bUpdateStoredFOV = true;
150 Если (InLevelViewport->GetLevelViewportClient().GetActiveActorLock().IsValid())
152   Если (ACameraActor* CameraActor = Cast<ACameraActor>(InLevelViewport->GetLevelViewportClient().GetActiveActorLock().Get()))
155     Записывает в CameraActor->GetCameraComponent()->FieldOfView значение InValue
156     Записывает в bUpdateStoredFOV значение false
160 Если (bUpdateStoredFOV)
162   Записывает в InLevelViewport->GetLevelViewportClient().FOVAngle значение InValue
165 Записывает в InLevelViewport->GetLevelViewportClient().ViewFOV значение InValue
166 Вызывает InLevelViewport->GetLevelViewportClient().Invalidate()
```

<a id="sym-1053832"></a>

## UE::LevelEditor::Private::SetFarViewPlaneValue

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 169 · function

```
void UE::LevelEditor::Private::SetFarViewPlaneValue(const TSharedRef<::SLevelViewport> & InLevelViewport,float InValue)
```

AST · строки 169–173

```
171 Объявляет — FLevelEditorViewportClient& ViewportClient = InLevelViewport->GetLevelViewportClient();
172 Возвращает ViewportClient.OverrideFarClipPlane(InValue)
```

<a id="sym-1053833"></a>

## UE::LevelEditor::Private::GetLevelViewportFOV

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 175 · function

```
float UE::LevelEditor::Private::GetLevelViewportFOV(const TSharedRef<::SLevelViewport> & InLevelViewport)
```

AST · строки 175–179

```
177 Объявляет — FLevelEditorViewportClient& ViewportClient = InLevelViewport->GetLevelViewportClient();
178 Возвращает ViewportClient.ViewFOV
```

<a id="sym-1053834"></a>

## UE::LevelEditor::Private::GetFarViewPlaneValue

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 181 · function

```
float UE::LevelEditor::Private::GetFarViewPlaneValue(const TSharedRef<::SLevelViewport> & InLevelViewport)
```

AST · строки 181–185

```
183 Объявляет — FLevelEditorViewportClient& ViewportClient = InLevelViewport->GetLevelViewportClient();
184 Возвращает ViewportClient.GetFarClipPlaneOverride()
```

<a id="sym-1053835"></a>

## UE::LevelEditor::Private::AddJumpToBookmarkMenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 187 · function

```
bool UE::LevelEditor::Private::AddJumpToBookmarkMenu(UToolMenu * InMenu,const FLevelEditorViewportClient * ViewportClient)
```

AST · строки 187–215

```
189 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("JumpToBookmark", LOCTEXT("JumpToBookmarksSectionName", "Jump to Bookmark"));
194 Объявляет — const int32 NumberOfBookmarks = static_cast<int32>(IBookmarkTypeTools::Get().GetMaxNumberOfBookmarks(ViewportClient));
195 Объявляет — const int32 NumberOfMappedBookmarks = FMath::Min<int32>(AWorldSettings::NumMappedBookmarks, NumberOfBookmarks);
197 Объявляет — bool bFoundAnyBookmarks = false;
199 Цикл — for (int32 BookmarkIndex = 0; BookmarkIndex < NumberOfMappedBookmarks; ++BookmarkIndex)
201   Если (IBookmarkTypeTools::Get().CheckBookmark(BookmarkIndex, ViewportClient))
203     Записывает в bFoundAnyBookmarks значение true
204     Вызывает Section.AddMenuEntry( NAME_None, FLevelViewportCommands::Get().JumpToBookmarkCommands[BookmarkIndex], FBookmarkUI::GetPlainLabel(BookmarkIndex), FBookmarkUI::GetJumpToTooltip(BookmarkIndex), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.SubMenu.Bookmarks") )
214 Возвращает bFoundAnyBookmarks
```

<a id="sym-1053836"></a>

## UE::LevelEditor::Private::AddClearBookmarkMenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 217 · function

```
void UE::LevelEditor::Private::AddClearBookmarkMenu(UToolMenu * InMenu,const TWeakPtr<::SLevelViewport> & InViewport)
```

AST · строки 217–262

```
219 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Section");
223 Если (TSharedPtr<::SLevelViewport> LevelViewportPinned = InViewport.Pin())
225   Объявляет — FLevelEditorViewportClient& ViewportClient = LevelViewportPinned->GetLevelViewportClient();
227   Объявляет — const int32 NumberOfBookmarks = static_cast<int32>(IBookmarkTypeTools::Get().GetMaxNumberOfBookmarks(&ViewportClient));
229   Объявляет — const int32 NumberOfMappedBookmarks = FMath::Min<int32>(AWorldSettings::NumMappedBookmarks, NumberOfBookmarks);
231   Цикл — for (int32 BookmarkIndex = 0; BookmarkIndex < NumberOfMappedBookmarks; ++BookmarkIndex)
233     Если (IBookmarkTypeTools::Get().CheckBookmark(BookmarkIndex, &ViewportClient))
235       Вызывает Section.AddMenuEntry( NAME_None, FLevelViewportCommands::Get().ClearBookmarkCommands[BookmarkIndex], FBookmarkUI::GetPlainLabel(BookmarkIndex) )
243   Цикл — for (int32 BookmarkIndex = NumberOfMappedBookmarks; BookmarkIndex < NumberOfBookmarks; ++BookmarkIndex)
245     Если (IBookmarkTypeTools::Get().CheckBookmark(BookmarkIndex, &ViewportClient))
247       Объявляет — FUIAction Action;
248       Вызывает Action.ExecuteAction.BindSP( LevelViewportPinned.ToSharedRef(), &::SLevelViewport::OnClearBookmark, BookmarkIndex )
252       Вызывает Section.AddMenuEntry( NAME_None, FBookmarkUI::GetPlainLabel(BookmarkIndex), FBookmarkUI::GetClearTooltip(BookmarkIndex), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Clean"), Action )
```

<a id="sym-1053837"></a>

## UE::LevelEditor::Private::GeneratePlacedCameraMenuEntries

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 264 · function

```
void UE::LevelEditor::Private::GeneratePlacedCameraMenuEntries(FToolMenuSection & InSection,TArray<AActor * > InLookThroughActors,const TSharedPtr<::SLevelViewport> & InLevelViewport)
```

AST · строки 264–315

```
269 Вызывает InLookThroughActors.StableSort( [](const AActor& Left, const AActor& Right) { // Do "natural sorting" via SceneOutliner::FNumericStringWrapper to make more sense to humans (also matches // the Scene Outliner). This sorts "Camera2" before "Camera10" which a normal lexicographical sort wouldn't. SceneOutliner::FNumericStringWrapper LeftWrapper(FString(Left.GetActorLabel())); SceneOutliner::FNumericStringWrapper RightWrapper(FString(Right.GetActorLabel())); return LeftWrapper < RightWrapper; } )
281 Перебор — for (AActor* LookThroughActor : InLookThroughActors)
284   Объявляет — AActor* GenericActor = LookThroughActor;
286   Объявляет — FText ActorDisplayName = FText::FromString(LookThroughActor->GetActorLabel());
287   Объявляет — FUIAction LookThroughCameraAction( FExecuteAction::CreateSP(InLevelViewport.ToSharedRef(), &::SLevelViewport::OnActorLockToggleFromMenu, GenericActor), FCanExecuteAction(), FIsActionChecked::CreateSP( InLevelViewport.ToSharedRef(), &::SLevelViewport::IsActorLocked, MakeWeakObjectPtr(GenericActor) ) );
295   Объявляет — FSlateIcon ActorIcon;
297   Если (LookThroughActor->IsA<ACameraActor>() || LookThroughActor->IsA<ASceneCapture>())
299     Записывает в ActorIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.CameraComponent")
301   Иначе
303     Записывает в ActorIcon значение FSlateIconFinder::FindIconForClass(LookThroughActor->GetClass())
306   Вызывает InSection.AddMenuEntry( NAME_None, ActorDisplayName, FText::Format(LOCTEXT("LookThroughCameraActor_ToolTip", "Look through and pilot {0}"), ActorDisplayName), ActorIcon, LookThroughCameraAction, EUserInterfaceActionType::RadioButton )
```

<a id="sym-1053838"></a>

## UE::LevelEditor::Private::GeneratePlacedCameraMenuEntries::__anon180724d70202

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 271 · function

```
UE::LevelEditor::Private::GeneratePlacedCameraMenuEntries::__anon180724d70202(const AActor& Left, const AActor& Right)
```

Лямбда AST · строки 271–278

```
270 Захват лямбды — []
274 Объявляет — SceneOutliner::FNumericStringWrapper LeftWrapper(FString(Left.GetActorLabel()));
275 Объявляет — SceneOutliner::FNumericStringWrapper RightWrapper(FString(Right.GetActorLabel()));
277 Возвращает LeftWrapper < RightWrapper
```

<a id="sym-1053839"></a>

## UE::LevelEditor::Private::CreateEjectActorPilotEntry

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 317 · function

```
FToolMenuEntry UE::LevelEditor::Private::CreateEjectActorPilotEntry()
```

AST · строки 317–389

```
319 Возвращает FToolMenuEntry::InitDynamicEntry( "EjectActorPilotDynamicSection", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InnerSection) -> void { TSharedPtr<::SLevelViewport> LevelViewport = ULevelViewportContext::GetLevelViewport(InnerSection); if (!LevelViewport) { return; } FToolUIAction EjectActorPilotAction; EjectActorPilotAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda( [LevelViewportWeak = LevelViewport.ToWeakPtr()](const FToolMenuContext& Context) -> void { if (TSharedPtr<::SLevelViewport> LevelViewport = LevelViewportWeak.Pin()) { LevelViewport->OnActorLockToggleFromMenu(); } } ); EjectActorPilotAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateLambda( [LevelViewportWeak = LevelViewport.ToWeakPtr()](const FToolMenuContext& Context) { if (TSharedPtr<::SLevelViewport> EditorViewport = LevelViewportWeak.Pin()) { return EditorViewport->IsAnyActorLocked(); } return false; } ); // We use this entry to gather its Name, Tooltip and Icon. See comment below as to why we cannot directly use this entry. FToolMenuEntry SourceEjectPilotEntry = FToolMenuEntry::InitMenuEntry(FLevelViewportCommands::Get().EjectActorPilot); // We want to use SetShowInToolbarTopLevel to show the Eject entry in the Top Level only when piloting is active. // Currently, this will not work with Commands, e.g. AddMenuEntry(FLevelViewportCommands::Get().EjectActorPilot). // So, we create the entry using FToolMenuEntry::InitMenuEntry, and we create our own Action to handle it. FToolMenuEntry EjectPilotActor = FToolMenuEntry::InitMenuEntry( "EjectActorPilot", LOCTEXT("EjectActorPilotLabel", "Stop Piloting Actor"), LOCTEXT( "EjectActorPilotTooltip", "Stop piloting an actor with the current viewport. Unlocks the viewport's position and orientation from the actor the viewport is currently piloting." ), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelViewport.EjectActorPilot"), EjectActorPilotAction, EUserInterfaceActionType::Button ); const TAttribute<bool> bShownInTopLevel = TAttribute<bool>::CreateLambda( [LevelViewportWeak = LevelViewport.ToWeakPtr()]() -> bool { if (TSharedPtr<::SLevelViewport> LevelViewport = LevelViewportWeak.Pin()) { return LevelViewport->IsAnyActorLocked(); } return true; } ); EjectPilotActor.SetShowInToolbarTopLevel(bShownInTopLevel); InnerSection.AddEntry(EjectPilotActor); } ) )
```

<a id="sym-1053840"></a>

## UE::LevelEditor::Private::CreateEjectActorPilotEntry::__anon180724d70302

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 323 · function

```
void UE::LevelEditor::Private::CreateEjectActorPilotEntry::__anon180724d70302(FToolMenuSection& InnerSection)
```

Лямбда AST · строки 323–386

```
322 Захват лямбды — []
324 Объявляет — TSharedPtr<::SLevelViewport> LevelViewport = ULevelViewportContext::GetLevelViewport(InnerSection);
325 Если (!LevelViewport)
327   Завершает вызов без значения
330 Объявляет — FToolUIAction EjectActorPilotAction;
332 Записывает в EjectActorPilotAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda( [LevelViewportWeak = LevelViewport.ToWeakPtr()](const FToolMenuContext& Context) -> void { if (TSharedPtr<::SLevelViewport> LevelViewport = LevelViewportWeak.Pin()) { LevelViewport->OnActorLockToggleFromMenu(); } } )
342 Записывает в EjectActorPilotAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateLambda( [LevelViewportWeak = LevelViewport.ToWeakPtr()](const FToolMenuContext& Context) { if (TSharedPtr<::SLevelViewport> EditorViewport = LevelViewportWeak.Pin()) { return EditorViewport->IsAnyActorLocked(); } return false; } )
354 Объявляет — FToolMenuEntry SourceEjectPilotEntry = FToolMenuEntry::InitMenuEntry(FLevelViewportCommands::Get().EjectActorPilot);
360 Объявляет — FToolMenuEntry EjectPilotActor = FToolMenuEntry::InitMenuEntry( "EjectActorPilot", LOCTEXT("EjectActorPilotLabel", "Stop Piloting Actor"), LOCTEXT( "EjectActorPilotTooltip", "Stop piloting an actor with the current viewport. Unlocks the viewport's position and orientation from the actor the viewport is currently piloting." ), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelViewport.EjectActorPilot"), EjectActorPilotAction, EUserInterfaceActionType::Button );
371 Объявляет — const TAttribute<bool> bShownInTopLevel = TAttribute<bool>::CreateLambda( [LevelViewportWeak = LevelViewport.ToWeakPtr()]() -> bool { if (TSharedPtr<::SLevelViewport> LevelViewport = LevelViewportWeak.Pin()) { return LevelViewport->IsAnyActorLocked(); } return true; } );
383 Вызывает EjectPilotActor.SetShowInToolbarTopLevel(bShownInTopLevel)
385 Вызывает InnerSection.AddEntry(EjectPilotActor)
```

<a id="sym-1053841"></a>

## UE::LevelEditor::Private::CreateEjectActorPilotEntry::__anon180724d70302::__anon180724d70402

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 334 · function

```
void UE::LevelEditor::Private::CreateEjectActorPilotEntry::__anon180724d70302::__anon180724d70402(const FToolMenuContext& Context)
```

Лямбда AST · строки 334–339

```
333 Захват лямбды — [LevelViewportWeak = LevelViewport.ToWeakPtr()]
335 Если (TSharedPtr<::SLevelViewport> LevelViewport = LevelViewportWeak.Pin())
337   Вызывает LevelViewport->OnActorLockToggleFromMenu()
```

<a id="sym-1053842"></a>

## UE::LevelEditor::Private::CreateEjectActorPilotEntry::__anon180724d70302::__anon180724d70502

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 344 · function

```
UE::LevelEditor::Private::CreateEjectActorPilotEntry::__anon180724d70302::__anon180724d70502(const FToolMenuContext& Context)
```

Лямбда AST · строки 344–350

```
343 Захват лямбды — [LevelViewportWeak = LevelViewport.ToWeakPtr()]
345 Если (TSharedPtr<::SLevelViewport> EditorViewport = LevelViewportWeak.Pin())
347   Возвращает EditorViewport->IsAnyActorLocked()
349 Возвращает false
```

<a id="sym-1053843"></a>

## UE::LevelEditor::Private::CreateEjectActorPilotEntry::__anon180724d70302::__anon180724d70602

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 373 · function

```
bool UE::LevelEditor::Private::CreateEjectActorPilotEntry::__anon180724d70302::__anon180724d70602()
```

Лямбда AST · строки 373–380

```
372 Захват лямбды — [LevelViewportWeak = LevelViewport.ToWeakPtr()]
374 Если (TSharedPtr<::SLevelViewport> LevelViewport = LevelViewportWeak.Pin())
376   Возвращает LevelViewport->IsAnyActorLocked()
379 Возвращает true
```

<a id="sym-1053844"></a>

## UE::LevelEditor::Private::GetCameraSubmenuLabelFromLevelViewport

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 391 · function

```
FText UE::LevelEditor::Private::GetCameraSubmenuLabelFromLevelViewport(const TWeakPtr<::SLevelViewport> & InLevelEditorViewportClientWeak)
```

AST · строки 391–408

```
393 Если (TSharedPtr<::SLevelViewport> LevelViewport = InLevelEditorViewportClientWeak.Pin())
395   Объявляет — const FLevelEditorViewportClient& LevelViewportClient = LevelViewport->GetLevelViewportClient();
397   Если (!LevelViewportClient.IsAnyActorLocked())
399     Возвращает UnrealEd::GetCameraSubmenuLabelFromViewportType(LevelViewportClient.GetViewportType())
401   Иначе
401     Если (TStrongObjectPtr<AActor> ActorLock = LevelViewportClient.GetActiveActorLock().Pin())
403       Возвращает FText::FromString(ActorLock->GetActorNameOrLabel())
407 Возвращает LOCTEXT("MissingActiveCameraLabel", "No Active Camera")
```

<a id="sym-1053845"></a>

## UE::LevelEditor::Private::GetCameraSubmenuIconFromLevelViewport

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 410 · function

```
FSlateIcon UE::LevelEditor::Private::GetCameraSubmenuIconFromLevelViewport(const TWeakPtr<::SLevelViewport> & InLevelEditorViewportClientWeak)
```

AST · строки 410–431

```
412 Если (TSharedPtr<::SLevelViewport> LevelViewport = InLevelEditorViewportClientWeak.Pin())
414   Объявляет — const FLevelEditorViewportClient& LevelViewportClient = LevelViewport->GetLevelViewportClient();
415   Если (!LevelViewportClient.IsAnyActorLocked())
417     Объявляет — const FName IconName = UnrealEd::GetCameraSubmenuIconFNameFromViewportType(LevelViewportClient.GetViewportType());
419     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), IconName)
421   Иначе
421     Если (TStrongObjectPtr<AActor> LockedActor = LevelViewportClient.GetActorLock().LockedActor.Pin())
423       Если (!LockedActor->IsA<ACameraActor>() && !LockedActor->IsA<ASceneCapture>())
425         Возвращает FSlateIconFinder::FindIconForClass(LockedActor->GetClass())
430 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.CameraComponent")
```

<a id="sym-1053846"></a>

## UE::LevelEditor::Private::CreateActorSnapCheckboxMenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 433 · function

```
FToolMenuEntry UE::LevelEditor::Private::CreateActorSnapCheckboxMenu()
```

AST · строки 433–527

```
435 Объявляет — FNewToolMenuDelegate MakeMenuDelegate = FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) { // Add "Actor snapping" widget. { FToolMenuSection& ActorSnappingSection = Submenu->FindOrAddSection("ActorSnapping", LOCTEXT("ActorSnappingLabel", "Actor Snapping")); const FText Label = LOCTEXT("ActorSnapDistanceLabel", "Snap Distance"); const FText Tooltip = LOCTEXT("ActorSnapDistanceTooltip", "The amount of offset to apply when snapping to surfaces"); const FMargin WidgetsMargin(2.0f, 0.0f, 3.0f, 0.0f); FToolMenuEntry SnapDistance = FToolMenuEntry::InitMenuEntry( "ActorSnapDistance", FUIAction( FExecuteAction(), FCanExecuteAction::CreateLambda( []() { return !!GetDefault<ULevelEditorViewportSettings>()->bEnableActorSnap; } ) ), // clang-format off SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(WidgetsMargin) .AutoWidth() [ SNew(STextBlock) .Text(Label) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(WidgetsMargin) .AutoWidth() [ SNew(SBox).Padding(WidgetsMargin).MinDesiredWidth(100.0f) [ // TODO: Check how to improve performance for this widget OnValueChanged. // Same functionality in LevelEditorToolBar.cpp seems to have better performance SNew(SNumericEntryBox<float>) .ToolTipText(Tooltip) .MinValue(0.0f) .MaxValue(1.0f) .MaxSliderValue(1.0f) .AllowSpin(true) .MaxFractionalDigits(1) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .OnValueChanged_Static(&FLevelEditorActionCallbacks::SetActorSnapSetting) .Value_Lambda([]() { return FLevelEditorActionCallbacks::GetActorSnapSetting(); }) ] ] // clang-format on ); ActorSnappingSection.AddEntry(SnapDistance); } } );
496 Объявляет — FToolUIAction CheckboxMenuAction;
498 Записывает в CheckboxMenuAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda( [](const FToolMenuContext& InContext) { if (ULevelEditorViewportSettings* Settings = GetMutableDefault<ULevelEditorViewportSettings>()) { Settings->bEnableActorSnap = !Settings->bEnableActorSnap; } } )
507 Записывает в CheckboxMenuAction.GetActionCheckState значение FToolMenuGetActionCheckState::CreateLambda( [](const FToolMenuContext& InContext) { return GetDefault<ULevelEditorViewportSettings>()->bEnableActorSnap ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
515 Объявляет — FToolMenuEntry ActorSnapping = FToolMenuEntry::InitSubMenu( "ActorSnapping", LOCTEXT("ActorSnapLabel", "Actor"), FLevelEditorCommands::Get().EnableActorSnap->GetDescription(), MakeMenuDelegate, CheckboxMenuAction, EUserInterfaceActionType::ToggleButton, false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.EnableActorSnap") );
526 Возвращает ActorSnapping
```

<a id="sym-1053847"></a>

## UE::LevelEditor::Private::CreateActorSnapCheckboxMenu::__anon180724d70702

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 437 · function

```
UE::LevelEditor::Private::CreateActorSnapCheckboxMenu::__anon180724d70702(UToolMenu* Submenu)
```

Лямбда AST · строки 437–494

```
436 Захват лямбды — []
440 Объявляет — FToolMenuSection& ActorSnappingSection = Submenu->FindOrAddSection("ActorSnapping", LOCTEXT("ActorSnappingLabel", "Actor Snapping"));
442 Объявляет — const FText Label = LOCTEXT("ActorSnapDistanceLabel", "Snap Distance");
443 Объявляет — const FText Tooltip = LOCTEXT("ActorSnapDistanceTooltip", "The amount of offset to apply when snapping to surfaces");
444 Объявляет — const FMargin WidgetsMargin(2.0f, 0.0f, 3.0f, 0.0f);
445 Объявляет — FToolMenuEntry SnapDistance = FToolMenuEntry::InitMenuEntry( "ActorSnapDistance", FUIAction( FExecuteAction(), FCanExecuteAction::CreateLambda( []() { return !!GetDefault<ULevelEditorViewportSettings>()->bEnableActorSnap; } ) ), // clang-format off SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(WidgetsMargin) .AutoWidth() [ SNew(STextBlock) .Text(Label) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(WidgetsMargin) .AutoWidth() [ SNew(SBox).Padding(WidgetsMargin).MinDesiredWidth(100.0f) [ // TODO: Check how to improve performance for this widget OnValueChanged. // Same functionality in LevelEditorToolBar.cpp seems to have better performance SNew(SNumericEntryBox<float>) .ToolTipText(Tooltip) .MinValue(0.0f) .MaxValue(1.0f) .MaxSliderValue(1.0f) .AllowSpin(true) .MaxFractionalDigits(1) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .OnValueChanged_Static(&FLevelEditorActionCallbacks::SetActorSnapSetting) .Value_Lambda([]() { return FLevelEditorActionCallbacks::GetActorSnapSetting(); }) ] ] // clang-format on );
492 Вызывает ActorSnappingSection.AddEntry(SnapDistance)
```

<a id="sym-1053848"></a>

## UE::LevelEditor::Private::CreateActorSnapCheckboxMenu::__anon180724d70702::__anon180724d70802

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 451 · function

```
UE::LevelEditor::Private::CreateActorSnapCheckboxMenu::__anon180724d70702::__anon180724d70802()
```

Лямбда AST · строки 451–453

```
450 Захват лямбды — []
452 Возвращает !!GetDefault<ULevelEditorViewportSettings>()->bEnableActorSnap
```

<a id="sym-1053849"></a>

## UE::LevelEditor::Private::CreateActorSnapCheckboxMenu::__anon180724d70702::__anon180724d70902

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 485 · function

```
UE::LevelEditor::Private::CreateActorSnapCheckboxMenu::__anon180724d70702::__anon180724d70902()
```

Лямбда AST · строки 485–487

```
484 Захват лямбды — []
486 Возвращает FLevelEditorActionCallbacks::GetActorSnapSetting()
```

<a id="sym-1053850"></a>

## UE::LevelEditor::Private::CreateActorSnapCheckboxMenu::__anon180724d70a02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 500 · function

```
UE::LevelEditor::Private::CreateActorSnapCheckboxMenu::__anon180724d70a02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 500–505

```
499 Захват лямбды — []
501 Если (ULevelEditorViewportSettings* Settings = GetMutableDefault<ULevelEditorViewportSettings>())
503   Записывает в Settings->bEnableActorSnap значение !Settings->bEnableActorSnap
```

<a id="sym-1053851"></a>

## UE::LevelEditor::Private::CreateActorSnapCheckboxMenu::__anon180724d70b02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 509 · function

```
UE::LevelEditor::Private::CreateActorSnapCheckboxMenu::__anon180724d70b02(const FToolMenuContext& InContext)
```

Лямбда AST · строки 509–512

```
508 Захват лямбды — []
510 Возвращает GetDefault<ULevelEditorViewportSettings>()->bEnableActorSnap ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1053852"></a>

## UE::LevelEditor::Private::GetIsPerspectiveAttribute

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 530 · function

```
TAttribute<bool> UE::LevelEditor::Private::GetIsPerspectiveAttribute(const TWeakPtr<::SLevelViewport> & LevelViewportWeak)
```

AST · строки 530–538

```
532 Если (TSharedPtr<::SLevelViewport> LevelViewport = LevelViewportWeak.Pin())
534   Возвращает UE::UnrealEd::GetIsPerspectiveAttribute(LevelViewport->GetViewportClient())
537 Возвращает false
```

<a id="sym-1053853"></a>

## UE::LevelEditor::Private::CreatePilotSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 540 · function

```
FToolMenuEntry UE::LevelEditor::Private::CreatePilotSubmenu(TWeakPtr<::SLevelViewport> LevelViewportWeak)
```

AST · строки 540–610

```
542 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "PilotingSubmenu", LOCTEXT("PilotingSubmenu", "Pilot"), LOCTEXT("PilotingSubmenu_ToolTip", "Piloting cameras and actors"), FNewToolMenuDelegate::CreateLambda( [LevelViewportWeak](UToolMenu* InMenu) { FToolMenuSection& PilotSection = InMenu->FindOrAddSection("Pilot"); bool bShowPilotSelectedActorEntry = false; AActor* SelectedActor = nullptr; if (TSharedPtr<::SLevelViewport> LevelViewport = LevelViewportWeak.Pin()) { TArray<AActor*> SelectedActors; GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(SelectedActors); if (!SelectedActors.IsEmpty() && !LevelViewport->IsSelectedActorLocked()) { SelectedActor = SelectedActors[0]; const FLevelEditorViewportClient& ViewportClient = LevelViewport->GetLevelViewportClient(); bShowPilotSelectedActorEntry = SelectedActor && ViewportClient.IsPerspective() && !ViewportClient.IsLockedToCinematic(); } } if (bShowPilotSelectedActorEntry) { // Pilot Selected Actor Entry PilotSection.AddMenuEntry( FLevelViewportCommands::Get().PilotSelectedActor, FText::Format(LOCTEXT("PilotActor", "Pilot '{0}'"), FText::FromString(SelectedActor->GetActorLabel())) ); } // Stop Piloting Entry PilotSection.AddEntry(UE::LevelEditor::Private::CreateEjectActorPilotEntry()); // Exact Camera View Entry { FToolMenuEntry& ToggleCameraView = PilotSection.AddMenuEntry(FLevelViewportCommands::Get().ToggleActorPilotCameraView); ToggleCameraView.Label = LOCTEXT("ToggleCameraViewLabel", "Exact Camera View"); ToggleCameraView.SetShowInToolbarTopLevel( TAttribute<bool>::CreateLambda( [LevelViewportWeak]() { if (TSharedPtr<::SLevelViewport> EditorViewport = LevelViewportWeak.Pin()) { return EditorViewport->IsAnyActorLocked(); } return false; } ) ); } PilotSection.AddMenuEntry(FLevelViewportCommands::Get().SelectPilotedActor); } ), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelViewport.PilotSelectedActor") );
607 Записывает в Entry.Visibility значение GetIsPerspectiveAttribute(LevelViewportWeak)
609 Возвращает Entry
```

<a id="sym-1053854"></a>

## UE::LevelEditor::Private::CreatePilotSubmenu::__anon180724d70c02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 548 · function

```
UE::LevelEditor::Private::CreatePilotSubmenu::__anon180724d70c02(UToolMenu* InMenu)
```

Лямбда AST · строки 548–601

```
547 Захват лямбды — [LevelViewportWeak]
549 Объявляет — FToolMenuSection& PilotSection = InMenu->FindOrAddSection("Pilot");
551 Объявляет — bool bShowPilotSelectedActorEntry = false;
553 Объявляет — AActor* SelectedActor = nullptr;
554 Если (TSharedPtr<::SLevelViewport> LevelViewport = LevelViewportWeak.Pin())
556   Объявляет — TArray<AActor*> SelectedActors;
557   Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(SelectedActors)
559   Если (!SelectedActors.IsEmpty() && !LevelViewport->IsSelectedActorLocked())
561     Записывает в SelectedActor значение SelectedActors[0]
562     Объявляет — const FLevelEditorViewportClient& ViewportClient = LevelViewport->GetLevelViewportClient();
564     Записывает в bShowPilotSelectedActorEntry значение SelectedActor && ViewportClient.IsPerspective() && !ViewportClient.IsLockedToCinematic()
569 Если (bShowPilotSelectedActorEntry)
572   Вызывает PilotSection.AddMenuEntry( FLevelViewportCommands::Get().PilotSelectedActor, FText::Format(LOCTEXT("PilotActor", "Pilot '{0}'"), FText::FromString(SelectedActor->GetActorLabel())) )
579 Вызывает PilotSection.AddEntry(UE::LevelEditor::Private::CreateEjectActorPilotEntry())
583 Объявляет — FToolMenuEntry& ToggleCameraView = PilotSection.AddMenuEntry(FLevelViewportCommands::Get().ToggleActorPilotCameraView);
585 Записывает в ToggleCameraView.Label значение LOCTEXT("ToggleCameraViewLabel", "Exact Camera View")
586 Вызывает ToggleCameraView.SetShowInToolbarTopLevel( TAttribute<bool>::CreateLambda( [LevelViewportWeak]() { if (TSharedPtr<::SLevelViewport> EditorViewport = LevelViewportWeak.Pin()) { return EditorViewport->IsAnyActorLocked(); } return false; } ) )
600 Вызывает PilotSection.AddMenuEntry(FLevelViewportCommands::Get().SelectPilotedActor)
```

<a id="sym-1053855"></a>

## UE::LevelEditor::Private::CreatePilotSubmenu::__anon180724d70c02::__anon180724d70d02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 589 · function

```
UE::LevelEditor::Private::CreatePilotSubmenu::__anon180724d70c02::__anon180724d70d02()
```

Лямбда AST · строки 589–595

```
588 Захват лямбды — [LevelViewportWeak]
590 Если (TSharedPtr<::SLevelViewport> EditorViewport = LevelViewportWeak.Pin())
592   Возвращает EditorViewport->IsAnyActorLocked()
594 Возвращает false
```

<a id="sym-1053856"></a>

## UE::LevelEditor::Private::CreateCameraMovementSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 612 · function

```
FToolMenuEntry UE::LevelEditor::Private::CreateCameraMovementSubmenu(const TWeakPtr<::SLevelViewport> & LevelViewportWeak)
```

AST · строки 612–669

```
614 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "CameraMovement", LOCTEXT("CameraMovementSubmenu", "Camera Movement"), LOCTEXT("CameraMovementSubmenu_ToolTip", "Camera movement options"), FNewToolMenuDelegate::CreateLambda( [LevelViewportWeak](UToolMenu* InMenu) { { // Camera Movement { FToolMenuSection& CameraMovementSection = InMenu->FindOrAddSection("CameraMovement", LOCTEXT("CameraMovementLabel", "Camera Movement")); // This entry is created as perspective view only CameraMovementSection.AddEntry(UE::UnrealEd::CreateCameraSpeedMenu()); // Frame Selection (both perspective and orthographic) { FToolMenuEntry& FrameEntry = CameraMovementSection.AddMenuEntry(FEditorViewportCommands::Get().FocusViewportToSelection); FrameEntry.Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FrameActor"); FToolMenuEntry& FrameAndClip = CameraMovementSection.AddMenuEntry(FEditorViewportCommands::Get().FocusAndClipViewportToSelection); FrameAndClip.Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FrameActor"); } // The following entries are perspective view only { FToolMenuSection& PerspectiveOnlySection = InMenu->FindOrAddSection("CameraMovement_Perspective"); PerspectiveOnlySection.AddMenuEntry(FLevelEditorCommands::Get().SnapCameraToObject); PerspectiveOnlySection.AddMenuEntry(FLevelEditorCommands::Get().SnapObjectToCamera); PerspectiveOnlySection.AddMenuEntry(FLevelEditorCommands::Get().OrbitCameraAroundSelection); PerspectiveOnlySection.Visibility = GetIsPerspectiveAttribute(LevelViewportWeak); } } // Orthographic { FToolMenuSection& OrthoSection = InMenu->FindOrAddSection("Orthographic", LOCTEXT("OrthographicSectionLabel", "Orthographic")); OrthoSection.AddMenuEntry(FLevelEditorCommands::Get().LinkOrthographicViewports); OrthoSection.AddMenuEntry(FLevelEditorCommands::Get().OrthoZoomToCursor); } } } ), false, FSlateIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.CameraComponent")) );
668 Возвращает Entry
```

<a id="sym-1053857"></a>

## UE::LevelEditor::Private::CreateCameraMovementSubmenu::__anon180724d70e02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 620 · function

```
UE::LevelEditor::Private::CreateCameraMovementSubmenu::__anon180724d70e02(UToolMenu* InMenu)
```

Лямбда AST · строки 620–662

```
619 Захват лямбды — [LevelViewportWeak]
624 Объявляет — FToolMenuSection& CameraMovementSection = InMenu->FindOrAddSection("CameraMovement", LOCTEXT("CameraMovementLabel", "Camera Movement"));
628 Вызывает CameraMovementSection.AddEntry(UE::UnrealEd::CreateCameraSpeedMenu())
632 Объявляет — FToolMenuEntry& FrameEntry = CameraMovementSection.AddMenuEntry(FEditorViewportCommands::Get().FocusViewportToSelection);
634 Записывает в FrameEntry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FrameActor")
636 Объявляет — FToolMenuEntry& FrameAndClip = CameraMovementSection.AddMenuEntry(FEditorViewportCommands::Get().FocusAndClipViewportToSelection);
637 Записывает в FrameAndClip.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FrameActor")
642 Объявляет — FToolMenuSection& PerspectiveOnlySection = InMenu->FindOrAddSection("CameraMovement_Perspective");
645 Вызывает PerspectiveOnlySection.AddMenuEntry(FLevelEditorCommands::Get().SnapCameraToObject)
646 Вызывает PerspectiveOnlySection.AddMenuEntry(FLevelEditorCommands::Get().SnapObjectToCamera)
647 Вызывает PerspectiveOnlySection.AddMenuEntry(FLevelEditorCommands::Get().OrbitCameraAroundSelection)
649 Записывает в PerspectiveOnlySection.Visibility значение GetIsPerspectiveAttribute(LevelViewportWeak)
655 Объявляет — FToolMenuSection& OrthoSection = InMenu->FindOrAddSection("Orthographic", LOCTEXT("OrthographicSectionLabel", "Orthographic"));
658 Вызывает OrthoSection.AddMenuEntry(FLevelEditorCommands::Get().LinkOrthographicViewports)
659 Вызывает OrthoSection.AddMenuEntry(FLevelEditorCommands::Get().OrthoZoomToCursor)
```

<a id="sym-1053858"></a>

## UE::LevelEditor::Private::ExtendCameraSpeedSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 671 · function

```
void UE::LevelEditor::Private::ExtendCameraSpeedSubmenu(FName InCameraSpeedSubmenuName)
```

AST · строки 671–690

```
673 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu(InCameraSpeedSubmenuName);
675 Объявляет — FToolMenuSection& SettingsSection = Menu->AddSection("Settings");
676 Вызывает SettingsSection.AddMenuEntry( "OpenPreferences", LOCTEXT("OpenCameraSpeedPreferencesLabel", "Show Camera Speed Preferences..."), LOCTEXT("OpenCameraSpeedPreferencesTooltip", "Opens the Editor Preferences page for camera speed."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorPreferences.TabIcon"), FExecuteAction::CreateLambda([] { ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"); if (SettingsModule) { SettingsModule->ShowViewer("Editor", "LevelEditor", "Viewport"); } }) )
```

<a id="sym-1053859"></a>

## UE::LevelEditor::Private::ExtendCameraSpeedSubmenu::__anon180724d70f02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 682 · function

```
UE::LevelEditor::Private::ExtendCameraSpeedSubmenu::__anon180724d70f02
```

Лямбда AST · строки 682–688

```
681 Захват лямбды — []
683 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
684 Если (SettingsModule)
686   Вызывает SettingsModule->ShowViewer("Editor", "LevelEditor", "Viewport")
```

<a id="sym-1053860"></a>

## UE::LevelEditor::Private::CreatePreviewSelectedCamerasCheckBoxSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 692 · function

```
FToolMenuEntry UE::LevelEditor::Private::CreatePreviewSelectedCamerasCheckBoxSubmenu()
```

AST · строки 692–769

```
694 Объявляет — FNewToolMenuDelegate PreviewSelectedCamerasMenuDelegate = FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) { FToolMenuSection& CameraPreviewSection = Submenu->FindOrAddSection("Camera Preview", LOCTEXT("CameraPreviewLabel", "Camera Preview")); constexpr float PreviewSizeMin = 1.0f; constexpr float PreviewSizeMax = 10.0f; TSharedPtr<::SLevelViewport> LevelViewport = ULevelViewportContext::GetLevelViewport(Submenu); FToolMenuEntry PreviewSizeEntry = UnrealEd::CreateNumericEntry( "PreviewSize", LOCTEXT("PreviewSizeLabel", "Preview Size"), LOCTEXT("PreviewSizeTooltip", "Affects the size of 'picture in picture' previews if they are enabled"), FCanExecuteAction(), UnrealEd::FNumericEntryExecuteActionDelegate::CreateLambda( [LevelViewportWeak = LevelViewport.ToWeakPtr()](float InValue) { if (ULevelEditorViewportSettings* const ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>()) { ViewportSettings->CameraPreviewSize = InValue; // If preview is not on, we assume the user wants to turn it on as they are editing preview size, so let's toggle it if (!FLevelEditorActionCallbacks::IsPreviewSelectedCamerasChecked()) { FLevelEditorActionCallbacks::TogglePreviewSelectedCameras(LevelViewportWeak); } } } ), TAttribute<float>::CreateLambda( []() { if (const ULevelEditorViewportSettings* const ViewportSettings = GetDefault<ULevelEditorViewportSettings>()) { return ViewportSettings->CameraPreviewSize; } return PreviewSizeMin; } ), PreviewSizeMin, PreviewSizeMax ); CameraPreviewSection.AddEntry(PreviewSizeEntry); } );
745 Объявляет — FText PreviewSelectedCamerasTooltip = LOCTEXT( "CameraPreviewWindowTooltip", "When enabled, selecting a camera actor will display a live 'picture in picture' preview from the camera's perspective within the current editor view port.  This can be used to easily tweak camera positioning, post-processing and other settings without having to possess the camera itself.  This feature may reduce application performance when enabled." );
749 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "PreviewSelectedCameras", LOCTEXT("PreviewSelectedCamerasLabel", "Preview Selected Cameras"), PreviewSelectedCamerasTooltip, PreviewSelectedCamerasMenuDelegate, FToolUIAction( FToolMenuExecuteAction::CreateLambda([](const FToolMenuContext& InContext) { FLevelEditorActionCallbacks::TogglePreviewSelectedCameras(ULevelViewportContext::GetLevelViewport(InContext)); }), FToolMenuGetActionCheckState::CreateLambda([](const FToolMenuContext& InContext) { return FLevelEditorActionCallbacks::IsPreviewSelectedCamerasChecked() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), EUserInterfaceActionType::ToggleButton );
768 Возвращает Entry
```

<a id="sym-1053861"></a>

## UE::LevelEditor::Private::CreatePreviewSelectedCamerasCheckBoxSubmenu::__anon180724d71002

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 696 · function

```
UE::LevelEditor::Private::CreatePreviewSelectedCamerasCheckBoxSubmenu::__anon180724d71002(UToolMenu* Submenu)
```

Лямбда AST · строки 696–742

```
695 Захват лямбды — []
697 Объявляет — FToolMenuSection& CameraPreviewSection = Submenu->FindOrAddSection("Camera Preview", LOCTEXT("CameraPreviewLabel", "Camera Preview"));
700 Объявляет — constexpr float PreviewSizeMin = 1.0f;
701 Объявляет — constexpr float PreviewSizeMax = 10.0f;
703 Объявляет — TSharedPtr<::SLevelViewport> LevelViewport = ULevelViewportContext::GetLevelViewport(Submenu);
705 Объявляет — FToolMenuEntry PreviewSizeEntry = UnrealEd::CreateNumericEntry( "PreviewSize", LOCTEXT("PreviewSizeLabel", "Preview Size"), LOCTEXT("PreviewSizeTooltip", "Affects the size of 'picture in picture' previews if they are enabled"), FCanExecuteAction(), UnrealEd::FNumericEntryExecuteActionDelegate::CreateLambda( [LevelViewportWeak = LevelViewport.ToWeakPtr()](float InValue) { if (ULevelEditorViewportSettings* const ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>()) { ViewportSettings->CameraPreviewSize = InValue; // If preview is not on, we assume the user wants to turn it on as they are editing preview size, so let's toggle it if (!FLevelEditorActionCallbacks::IsPreviewSelectedCamerasChecked()) { FLevelEditorActionCallbacks::TogglePreviewSelectedCameras(LevelViewportWeak); } } } ), TAttribute<float>::CreateLambda( []() { if (const ULevelEditorViewportSettings* const ViewportSettings = GetDefault<ULevelEditorViewportSettings>()) { return ViewportSettings->CameraPreviewSize; } return PreviewSizeMin; } ), PreviewSizeMin, PreviewSizeMax );
741 Вызывает CameraPreviewSection.AddEntry(PreviewSizeEntry)
```

<a id="sym-1053862"></a>

## UE::LevelEditor::Private::CreatePreviewSelectedCamerasCheckBoxSubmenu::__anon180724d71002::__anon180724d71102

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 712 · function

```
UE::LevelEditor::Private::CreatePreviewSelectedCamerasCheckBoxSubmenu::__anon180724d71002::__anon180724d71102(float InValue)
```

Лямбда AST · строки 712–724

```
711 Захват лямбды — [LevelViewportWeak = LevelViewport.ToWeakPtr()]
713 Если (ULevelEditorViewportSettings* const ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>())
716   Записывает в ViewportSettings->CameraPreviewSize значение InValue
719   Если (!FLevelEditorActionCallbacks::IsPreviewSelectedCamerasChecked())
721     Вызывает FLevelEditorActionCallbacks::TogglePreviewSelectedCameras(LevelViewportWeak)
```

<a id="sym-1053863"></a>

## UE::LevelEditor::Private::CreatePreviewSelectedCamerasCheckBoxSubmenu::__anon180724d71002::__anon180724d71202

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 728 · function

```
UE::LevelEditor::Private::CreatePreviewSelectedCamerasCheckBoxSubmenu::__anon180724d71002::__anon180724d71202()
```

Лямбда AST · строки 728–735

```
727 Захват лямбды — []
729 Если (const ULevelEditorViewportSettings* const ViewportSettings = GetDefault<ULevelEditorViewportSettings>())
732   Возвращает ViewportSettings->CameraPreviewSize
734 Возвращает PreviewSizeMin
```

<a id="sym-1053864"></a>

## UE::LevelEditor::Private::CreatePreviewSelectedCamerasCheckBoxSubmenu::__anon180724d71302

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 756 · function

```
UE::LevelEditor::Private::CreatePreviewSelectedCamerasCheckBoxSubmenu::__anon180724d71302(const FToolMenuContext& InContext)
```

Лямбда AST · строки 756–758

```
755 Захват лямбды — []
757 Вызывает FLevelEditorActionCallbacks::TogglePreviewSelectedCameras(ULevelViewportContext::GetLevelViewport(InContext))
```

<a id="sym-1053865"></a>

## UE::LevelEditor::Private::CreatePreviewSelectedCamerasCheckBoxSubmenu::__anon180724d71402

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 760 · function

```
UE::LevelEditor::Private::CreatePreviewSelectedCamerasCheckBoxSubmenu::__anon180724d71402(const FToolMenuContext& InContext)
```

Лямбда AST · строки 760–763

```
759 Захват лямбды — []
761 Возвращает FLevelEditorActionCallbacks::IsPreviewSelectedCamerasChecked() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1053866"></a>

## UE::LevelEditor::Private::CreateMouseScrollCameraSpeedEntry

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 771 · function

```
FToolMenuEntry UE::LevelEditor::Private::CreateMouseScrollCameraSpeedEntry()
```

AST · строки 771–803

```
773 Объявляет — constexpr int32 SpeedMin = 1;
774 Объявляет — constexpr int32 SpeedMax = 8;
776 Возвращает UE::UnrealEd::CreateNumericEntry( "MouseScrollCameraSpeed", LOCTEXT("MouseScrollCameraSpeedLabel", "Mouse Scroll Zoom Speed"), LOCTEXT("MouseScrollCameraSpeedTooltip", "How fast the perspective camera moves through the world when using mouse scroll"), FCanExecuteAction(), UnrealEd::FNumericEntryExecuteActionDelegateInt32::CreateLambda( [](int32 InValue) { if (ULevelEditorViewportSettings* const ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>()) { ViewportSettings->MouseScrollCameraSpeed = InValue; } } ), TAttribute<int32>::CreateLambda( []() { if (const ULevelEditorViewportSettings* const ViewportSettings = GetDefault<ULevelEditorViewportSettings>()) { return ViewportSettings->MouseScrollCameraSpeed; } return SpeedMin; } ), SpeedMin, SpeedMax )
```

<a id="sym-1053867"></a>

## UE::LevelEditor::Private::CreateMouseScrollCameraSpeedEntry::__anon180724d71502

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 783 · function

```
UE::LevelEditor::Private::CreateMouseScrollCameraSpeedEntry::__anon180724d71502(int32 InValue)
```

Лямбда AST · строки 783–788

```
782 Захват лямбды — []
784 Если (ULevelEditorViewportSettings* const ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>())
786   Записывает в ViewportSettings->MouseScrollCameraSpeed значение InValue
```

<a id="sym-1053868"></a>

## UE::LevelEditor::Private::CreateMouseScrollCameraSpeedEntry::__anon180724d71602

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 792 · function

```
UE::LevelEditor::Private::CreateMouseScrollCameraSpeedEntry::__anon180724d71602()
```

Лямбда AST · строки 792–798

```
791 Захват лямбды — []
793 Если (const ULevelEditorViewportSettings* const ViewportSettings = GetDefault<ULevelEditorViewportSettings>())
795   Возвращает ViewportSettings->MouseScrollCameraSpeed
797 Возвращает SpeedMin
```

<a id="sym-1053869"></a>

## UE::LevelEditor::Private::CreateMouseSensitivityEntry

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 805 · function

```
FToolMenuEntry UE::LevelEditor::Private::CreateMouseSensitivityEntry()
```

AST · строки 805–837

```
807 Объявляет — constexpr float SpeedMin = 0.01f;
808 Объявляет — constexpr float SpeedMax = 1.0f;
809 Возвращает UnrealEd::CreateNumericEntry( "MouseSensitivity", LOCTEXT("MouseSensitivityLabel", "Mouse Sensitivity"), LOCTEXT("MouseSensitivityTooltip", "How fast the perspective camera moves through the world when using mouse scroll"), FCanExecuteAction(), UnrealEd::FNumericEntryExecuteActionDelegate::CreateLambda( [](float InValue) { if (ULevelEditorViewportSettings* const ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>()) { ViewportSettings->MouseSensitivty = InValue; } } ), TAttribute<float>::CreateLambda( []() { if (const ULevelEditorViewportSettings* const ViewportSettings = GetDefault<ULevelEditorViewportSettings>()) { return ViewportSettings->MouseSensitivty; } return SpeedMin; } ), SpeedMin, SpeedMax, 2 )
```

<a id="sym-1053870"></a>

## UE::LevelEditor::Private::CreateMouseSensitivityEntry::__anon180724d71702

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 816 · function

```
UE::LevelEditor::Private::CreateMouseSensitivityEntry::__anon180724d71702(float InValue)
```

Лямбда AST · строки 816–821

```
815 Захват лямбды — []
817 Если (ULevelEditorViewportSettings* const ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>())
819   Записывает в ViewportSettings->MouseSensitivty значение InValue
```

<a id="sym-1053871"></a>

## UE::LevelEditor::Private::CreateMouseSensitivityEntry::__anon180724d71802

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 825 · function

```
UE::LevelEditor::Private::CreateMouseSensitivityEntry::__anon180724d71802()
```

Лямбда AST · строки 825–831

```
824 Захват лямбды — []
826 Если (const ULevelEditorViewportSettings* const ViewportSettings = GetDefault<ULevelEditorViewportSettings>())
828   Возвращает ViewportSettings->MouseSensitivty
830 Возвращает SpeedMin
```

<a id="sym-1053872"></a>

## UE::LevelEditor::Private::CreateGestureDirectionWidget

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 839 · function

```
TSharedRef<SWidget> UE::LevelEditor::Private::CreateGestureDirectionWidget(EScrollGestureDirection & InOutScrollGestureProperty,const FName InMenuName)
```

AST · строки 839–887

```
841 Если (!UToolMenus::Get()->IsMenuRegistered(InMenuName))
843   Если (UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(InMenuName, NAME_None))
845     Объявляет — FToolMenuSection& Section = Menu->AddSection(NAME_None, FText());
846     Объявляет — auto AddGestureRadioButton = [&Section, &InOutScrollGestureProperty](const FText& InLabel, EScrollGestureDirection InDirection) { Section.AddMenuEntry( NAME_None, InLabel, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [InDirection, &InOutScrollGestureProperty]() { InOutScrollGestureProperty = InDirection; } ), FCanExecuteAction(), FIsActionChecked::CreateLambda( [InDirection, &InOutScrollGestureProperty]() { if (InOutScrollGestureProperty == InDirection) { return true; } return false; } ) ), EUserInterfaceActionType::RadioButton ); };
876     Вызывает AddGestureRadioButton( LOCTEXT("ScrollGestureDirectionSystemSettingsLabel", "System Setting"), EScrollGestureDirection::UseSystemSetting )
879     Вызывает AddGestureRadioButton( LOCTEXT("ScrollGestureDirectionStandardLabel", "Standard"), EScrollGestureDirection::Standard )
882     Вызывает AddGestureRadioButton(LOCTEXT("ScrollGestureDirectionNaturalLabel", "Natural"), EScrollGestureDirection::Natural)
885 Объявляет — FToolMenuContext MenuContext;
886 Возвращает UToolMenus::Get()->GenerateWidget(InMenuName, MenuContext)
```

<a id="sym-1053873"></a>

## UE::LevelEditor::Private::CreateGestureDirectionWidget::__anon180724d71902

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 848 · function

```
UE::LevelEditor::Private::CreateGestureDirectionWidget::__anon180724d71902(const FText& InLabel, EScrollGestureDirection InDirection)
```

Лямбда AST · строки 848–875

```
847 Захват лямбды — [&Section, &InOutScrollGestureProperty]
849 Вызывает Section.AddMenuEntry( NAME_None, InLabel, FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [InDirection, &InOutScrollGestureProperty]() { InOutScrollGestureProperty = InDirection; } ), FCanExecuteAction(), FIsActionChecked::CreateLambda( [InDirection, &InOutScrollGestureProperty]() { if (InOutScrollGestureProperty == InDirection) { return true; } return false; } ) ), EUserInterfaceActionType::RadioButton )
```

<a id="sym-1053874"></a>

## UE::LevelEditor::Private::CreateGestureDirectionWidget::__anon180724d71902::__anon180724d71a02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 857 · function

```
UE::LevelEditor::Private::CreateGestureDirectionWidget::__anon180724d71902::__anon180724d71a02()
```

Лямбда AST · строки 857–859

```
856 Захват лямбды — [InDirection, &InOutScrollGestureProperty]
858 Записывает в InOutScrollGestureProperty значение InDirection
```

<a id="sym-1053875"></a>

## UE::LevelEditor::Private::CreateGestureDirectionWidget::__anon180724d71902::__anon180724d71b02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 864 · function

```
UE::LevelEditor::Private::CreateGestureDirectionWidget::__anon180724d71902::__anon180724d71b02()
```

Лямбда AST · строки 864–870

```
863 Захват лямбды — [InDirection, &InOutScrollGestureProperty]
865 Если (InOutScrollGestureProperty == InDirection)
867   Возвращает true
869 Возвращает false
```

<a id="sym-1053876"></a>

## UE::LevelEditor::Private::CreatePerspectiveViewportGestureDirectionWidget

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 889 · function

```
TSharedRef<SWidget> UE::LevelEditor::Private::CreatePerspectiveViewportGestureDirectionWidget()
```

AST · строки 889–897

```
891 Если (ULevelEditorViewportSettings* ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>())
893   Объявляет — EScrollGestureDirection& Property = ViewportSettings->ScrollGestureDirectionFor3DViewports;
894   Возвращает CreateGestureDirectionWidget(Property, "GestureDirectionSubmenu_Perspective")
896 Возвращает SNullWidget::NullWidget
```

<a id="sym-1053877"></a>

## UE::LevelEditor::Private::CreateOrthographicViewportGestureDirectionWidget

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 899 · function

```
TSharedRef<SWidget> UE::LevelEditor::Private::CreateOrthographicViewportGestureDirectionWidget()
```

AST · строки 899–907

```
901 Если (ULevelEditorViewportSettings* ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>())
903   Объявляет — EScrollGestureDirection& Property = ViewportSettings->ScrollGestureDirectionForOrthoViewports;
904   Возвращает CreateGestureDirectionWidget(Property, "GestureDirectionSubmenu_Orthographic")
906 Возвращает SNullWidget::NullWidget
```

<a id="sym-1053878"></a>

## UE::LevelEditor::Private::CreateChannelsSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 909 · function

```
FToolMenuEntry UE::LevelEditor::Private::CreateChannelsSubmenu(const TWeakPtr<::SLevelViewport> & LevelViewportWeak,bool bUseFullLabel)
```

AST · строки 909–1070

```
911 Объявляет — static FText ChannelLabels[] = { LOCTEXT("ChannelRGB_Label", "RGB"), LOCTEXT("ChannelRed_Label", "Red"), LOCTEXT("ChannelGreen_Label", "Green"), LOCTEXT("ChannelBlue_Label", "Blue"), LOCTEXT("ChannelAlpha_Label", "Alpha") };
920 Объявляет — static FName ChannelIcons[] = { "EditorViewport.AllChannelsMask", "EditorViewport.RedChannelMask", "EditorViewport.GreenChannelMask", "EditorViewport.BlueChannelMask", "EditorViewport.AlphaChannelMask" };
929 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "Channels", TAttribute<FText>::CreateLambda([LevelViewportWeak, bUseFullLabel] { if (const TSharedPtr<::SLevelViewport> Viewport = LevelViewportWeak.Pin()) { const int8 ChannelMaskIndex = (int8)Viewport->GetViewportClient()->ChannelMaskParams.ColorChannelMask; return bUseFullLabel ? FText::Format(LOCTEXT("ChannelsMenu_LabelFormat", "Channels ({0})"), ChannelLabels[ChannelMaskIndex + 1]) : ChannelLabels[ChannelMaskIndex + 1]; } return FText::GetEmpty(); }), LOCTEXT("ChannelsMenu_ToolTip", "Display specific color channels in this viewport"), FNewToolMenuDelegate::CreateLambda([LevelViewportWeak](UToolMenu* InMenu) { FToolMenuSection& ChannelsSubMenuSection = InMenu->AddSection("ChannelsSubMenuSection", LOCTEXT("ChannelsSubMenuSectionHeader", "Channels")); ChannelsSubMenuSection.AddMenuEntry(FEditorViewportCommands::Get().AllChannelsMask); ChannelsSubMenuSection.AddMenuEntry(FEditorViewportCommands::Get().RedChannelMask); ChannelsSubMenuSection.AddMenuEntry(FEditorViewportCommands::Get().GreenChannelMask); ChannelsSubMenuSection.AddMenuEntry(FEditorViewportCommands::Get().BlueChannelMask); ChannelsSubMenuSection.AddMenuEntry(FEditorViewportCommands::Get().AlphaChannelMask); FToolMenuSection& OptionsSubMenuSection = InMenu->AddSection("OptionsSubMenuSection", LOCTEXT("OptionsSubMenuSectionHeader", "Options")); OptionsSubMenuSection.AddMenuEntry( "ShowChannelsInViewportToolbar", LOCTEXT("ShowChannelsInToolbarLabel", "Show Channels in Viewport Toolbar"), LOCTEXT("ShowChannelsInToolbarToolTip", "Show the channel selector in the level editor toolbar"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (ULevelEditorViewportSettings* Settings = GetMutableDefault<ULevelEditorViewportSettings>()) { Settings->bShowChannelsInToolbar = !Settings->bShowChannelsInToolbar; } }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([]() { return GetDefault<ULevelEditorViewportSettings>()->bShowChannelsInToolbar ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), EUserInterfaceActionType::ToggleButton ); OptionsSubMenuSection.AddMenuEntry( "InvertAlpha", LOCTEXT("InvertAlphaLabel", "View Alpha as Inverted"), LOCTEXT("InvertAlphaToolTip", "Invert the alpha value displayed when viewing the alpha channel"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([LevelViewportWeak] { if (const TSharedPtr<::SLevelViewport> Viewport = LevelViewportWeak.Pin()) { Viewport->GetViewportClient()->ChannelMaskParams.bInvertAlphaChannelMask = !Viewport->GetViewportClient()->ChannelMaskParams.bInvertAlphaChannelMask; if (!Viewport->GetViewportClient()->ChannelMaskParams.bInvertAlphaChannelMask) { // Disable the checkerboard blend when not inverting alpha as it will be broken due to UE conventions around alpha Viewport->GetViewportClient()->ChannelMaskParams.bDrawAlphaBlendedCheckerboard = false; } Viewport->GetViewportClient()->Invalidate(); } }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([LevelViewportWeak] { bool bChecked = false; if (const TSharedPtr<::SLevelViewport> Viewport = LevelViewportWeak.Pin()) { bChecked = Viewport->GetViewportClient()->ChannelMaskParams.bInvertAlphaChannelMask; } return bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), EUserInterfaceActionType::ToggleButton ); OptionsSubMenuSection.AddMenuEntry( "VisualizeAlphaWithCheckerboard", LOCTEXT("VisualizeWithCheckerboardLabel", "Visualize Alpha with Checkerboard"), LOCTEXT("VisualizeWithCheckerboardToolTip", "Displays a checkerboard underneath the viewport to help visualize the alpha channel"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([LevelViewportWeak] { if (const TSharedPtr<::SLevelViewport> Viewport = LevelViewportWeak.Pin()) { Viewport->GetViewportClient()->ChannelMaskParams.bDrawAlphaBlendedCheckerboard = !Viewport->GetViewportClient()->ChannelMaskParams.bDrawAlphaBlendedCheckerboard; Viewport->GetViewportClient()->Invalidate(); } }), FCanExecuteAction::CreateLambda([LevelViewportWeak] { FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor")); const bool bEnabled = LevelEditorModule.OnGetVisualizeCheckerboardEnabled().IsBound() ? LevelEditorModule.OnGetVisualizeCheckerboardEnabled().Execute() : true; if (const TSharedPtr<::SLevelViewport> Viewport = LevelViewportWeak.Pin()) { return bEnabled && Viewport->GetViewportClient()->ChannelMaskParams.bInvertAlphaChannelMask; } return bEnabled; }), FGetActionCheckState::CreateLambda([LevelViewportWeak] { bool bChecked = false; if (const TSharedPtr<::SLevelViewport> Viewport = LevelViewportWeak.Pin()) { bChecked = Viewport->GetViewportClient()->ChannelMaskParams.bDrawAlphaBlendedCheckerboard; } return bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), EUserInterfaceActionType::ToggleButton ); }), /*bInOpenSubMenuOnClick=*/false, TAttribute<FSlateIcon>::CreateLambda( [LevelViewportWeak] { if (const TSharedPtr<::SLevelViewport> Viewport = LevelViewportWeak.Pin()) { const int8 ChannelMaskIndex = (int8)Viewport->GetViewportClient()->ChannelMaskParams.ColorChannelMask; return FSlateIcon(FAppStyle::GetAppStyleSetName(), ChannelIcons[ChannelMaskIndex + 1]); } return FSlateIcon(); }) );
1069 Возвращает Entry
```

<a id="sym-1053879"></a>

## UE::LevelEditor::Private::CreateChannelsSubmenu::__anon180724d71c02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 932 · function

```
UE::LevelEditor::Private::CreateChannelsSubmenu::__anon180724d71c02
```

Лямбда AST · строки 932–942

```
931 Захват лямбды — [LevelViewportWeak, bUseFullLabel]
933 Если (const TSharedPtr<::SLevelViewport> Viewport = LevelViewportWeak.Pin())
935   Объявляет — const int8 ChannelMaskIndex = (int8)Viewport->GetViewportClient()->ChannelMaskParams.ColorChannelMask;
936   Возвращает bUseFullLabel ? FText::Format(LOCTEXT("ChannelsMenu_LabelFormat", "Channels ({0})"), ChannelLabels[ChannelMaskIndex + 1]) : ChannelLabels[ChannelMaskIndex + 1]
941 Возвращает FText::GetEmpty()
```

<a id="sym-1053880"></a>

## UE::LevelEditor::Private::CreateChannelsSubmenu::__anon180724d71d02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 945 · function

```
UE::LevelEditor::Private::CreateChannelsSubmenu::__anon180724d71d02(UToolMenu* InMenu)
```

Лямбда AST · строки 945–1055

```
944 Захват лямбды — [LevelViewportWeak]
946 Объявляет — FToolMenuSection& ChannelsSubMenuSection = InMenu->AddSection("ChannelsSubMenuSection", LOCTEXT("ChannelsSubMenuSectionHeader", "Channels"));
949 Вызывает ChannelsSubMenuSection.AddMenuEntry(FEditorViewportCommands::Get().AllChannelsMask)
950 Вызывает ChannelsSubMenuSection.AddMenuEntry(FEditorViewportCommands::Get().RedChannelMask)
951 Вызывает ChannelsSubMenuSection.AddMenuEntry(FEditorViewportCommands::Get().GreenChannelMask)
952 Вызывает ChannelsSubMenuSection.AddMenuEntry(FEditorViewportCommands::Get().BlueChannelMask)
953 Вызывает ChannelsSubMenuSection.AddMenuEntry(FEditorViewportCommands::Get().AlphaChannelMask)
955 Объявляет — FToolMenuSection& OptionsSubMenuSection = InMenu->AddSection("OptionsSubMenuSection", LOCTEXT("OptionsSubMenuSectionHeader", "Options"));
958 Вызывает OptionsSubMenuSection.AddMenuEntry( "ShowChannelsInViewportToolbar", LOCTEXT("ShowChannelsInToolbarLabel", "Show Channels in Viewport Toolbar"), LOCTEXT("ShowChannelsInToolbarToolTip", "Show the channel selector in the level editor toolbar"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (ULevelEditorViewportSettings* Settings = GetMutableDefault<ULevelEditorViewportSettings>()) { Settings->bShowChannelsInToolbar = !Settings->bShowChannelsInToolbar; } }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([]() { return GetDefault<ULevelEditorViewportSettings>()->bShowChannelsInToolbar ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), EUserInterfaceActionType::ToggleButton )
980 Вызывает OptionsSubMenuSection.AddMenuEntry( "InvertAlpha", LOCTEXT("InvertAlphaLabel", "View Alpha as Inverted"), LOCTEXT("InvertAlphaToolTip", "Invert the alpha value displayed when viewing the alpha channel"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([LevelViewportWeak] { if (const TSharedPtr<::SLevelViewport> Viewport = LevelViewportWeak.Pin()) { Viewport->GetViewportClient()->ChannelMaskParams.bInvertAlphaChannelMask = !Viewport->GetViewportClient()->ChannelMaskParams.bInvertAlphaChannelMask; if (!Viewport->GetViewportClient()->ChannelMaskParams.bInvertAlphaChannelMask) { // Disable the checkerboard blend when not inverting alpha as it will be broken due to UE conventions around alpha Viewport->GetViewportClient()->ChannelMaskParams.bDrawAlphaBlendedCheckerboard = false; } Viewport->GetViewportClient()->Invalidate(); } }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([LevelViewportWeak] { bool bChecked = false; if (const TSharedPtr<::SLevelViewport> Viewport = LevelViewportWeak.Pin()) { bChecked = Viewport->GetViewportClient()->ChannelMaskParams.bInvertAlphaChannelMask; } return bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), EUserInterfaceActionType::ToggleButton )
1015 Вызывает OptionsSubMenuSection.AddMenuEntry( "VisualizeAlphaWithCheckerboard", LOCTEXT("VisualizeWithCheckerboardLabel", "Visualize Alpha with Checkerboard"), LOCTEXT("VisualizeWithCheckerboardToolTip", "Displays a checkerboard underneath the viewport to help visualize the alpha channel"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([LevelViewportWeak] { if (const TSharedPtr<::SLevelViewport> Viewport = LevelViewportWeak.Pin()) { Viewport->GetViewportClient()->ChannelMaskParams.bDrawAlphaBlendedCheckerboard = !Viewport->GetViewportClient()->ChannelMaskParams.bDrawAlphaBlendedCheckerboard; Viewport->GetViewportClient()->Invalidate(); } }), FCanExecuteAction::CreateLambda([LevelViewportWeak] { FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor")); const bool bEnabled = LevelEditorModule.OnGetVisualizeCheckerboardEnabled().IsBound() ? LevelEditorModule.OnGetVisualizeCheckerboardEnabled().Execute() : true; if (const TSharedPtr<::SLevelViewport> Viewport = LevelViewportWeak.Pin()) { return bEnabled && Viewport->GetViewportClient()->ChannelMaskParams.bInvertAlphaChannelMask; } return bEnabled; }), FGetActionCheckState::CreateLambda([LevelViewportWeak] { bool bChecked = false; if (const TSharedPtr<::SLevelViewport> Viewport = LevelViewportWeak.Pin()) { bChecked = Viewport->GetViewportClient()->ChannelMaskParams.bDrawAlphaBlendedCheckerboard; } return bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), EUserInterfaceActionType::ToggleButton )
```

<a id="sym-1053881"></a>

## UE::LevelEditor::Private::CreateChannelsSubmenu::__anon180724d71d02::__anon180724d71e02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 965 · function

```
UE::LevelEditor::Private::CreateChannelsSubmenu::__anon180724d71d02::__anon180724d71e02()
```

Лямбда AST · строки 965–970

```
964 Захват лямбды — []
966 Если (ULevelEditorViewportSettings* Settings = GetMutableDefault<ULevelEditorViewportSettings>())
968   Записывает в Settings->bShowChannelsInToolbar значение !Settings->bShowChannelsInToolbar
```

<a id="sym-1053882"></a>

## UE::LevelEditor::Private::CreateChannelsSubmenu::__anon180724d71d02::__anon180724d71f02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 973 · function

```
UE::LevelEditor::Private::CreateChannelsSubmenu::__anon180724d71d02::__anon180724d71f02()
```

Лямбда AST · строки 973–975

```
972 Захват лямбды — []
974 Возвращает GetDefault<ULevelEditorViewportSettings>()->bShowChannelsInToolbar ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1053883"></a>

## UE::LevelEditor::Private::CreateChannelsSubmenu::__anon180724d71d02::__anon180724d72002

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 987 · function

```
UE::LevelEditor::Private::CreateChannelsSubmenu::__anon180724d71d02::__anon180724d72002
```

Лямбда AST · строки 987–999

```
986 Захват лямбды — [LevelViewportWeak]
988 Если (const TSharedPtr<::SLevelViewport> Viewport = LevelViewportWeak.Pin())
990   Записывает в Viewport->GetViewportClient()->ChannelMaskParams.bInvertAlphaChannelMask значение !Viewport->GetViewportClient()->ChannelMaskParams.bInvertAlphaChannelMask
991   Если (!Viewport->GetViewportClient()->ChannelMaskParams.bInvertAlphaChannelMask)
994     Записывает в Viewport->GetViewportClient()->ChannelMaskParams.bDrawAlphaBlendedCheckerboard значение false
997   Вызывает Viewport->GetViewportClient()->Invalidate()
```

<a id="sym-1053884"></a>

## UE::LevelEditor::Private::CreateChannelsSubmenu::__anon180724d71d02::__anon180724d72102

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1002 · function

```
UE::LevelEditor::Private::CreateChannelsSubmenu::__anon180724d71d02::__anon180724d72102
```

Лямбда AST · строки 1002–1010

```
1001 Захват лямбды — [LevelViewportWeak]
1003 Объявляет — bool bChecked = false;
1004 Если (const TSharedPtr<::SLevelViewport> Viewport = LevelViewportWeak.Pin())
1006   Записывает в bChecked значение Viewport->GetViewportClient()->ChannelMaskParams.bInvertAlphaChannelMask
1009 Возвращает bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1053885"></a>

## UE::LevelEditor::Private::CreateChannelsSubmenu::__anon180724d71d02::__anon180724d72202

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1022 · function

```
UE::LevelEditor::Private::CreateChannelsSubmenu::__anon180724d71d02::__anon180724d72202
```

Лямбда AST · строки 1022–1028

```
1021 Захват лямбды — [LevelViewportWeak]
1023 Если (const TSharedPtr<::SLevelViewport> Viewport = LevelViewportWeak.Pin())
1025   Записывает в Viewport->GetViewportClient()->ChannelMaskParams.bDrawAlphaBlendedCheckerboard значение !Viewport->GetViewportClient()->ChannelMaskParams.bDrawAlphaBlendedCheckerboard
1026   Вызывает Viewport->GetViewportClient()->Invalidate()
```

<a id="sym-1053886"></a>

## UE::LevelEditor::Private::CreateChannelsSubmenu::__anon180724d71d02::__anon180724d72302

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1030 · function

```
UE::LevelEditor::Private::CreateChannelsSubmenu::__anon180724d71d02::__anon180724d72302
```

Лямбда AST · строки 1030–1041

```
1029 Захват лямбды — [LevelViewportWeak]
1031 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
1032 Объявляет — const bool bEnabled = LevelEditorModule.OnGetVisualizeCheckerboardEnabled().IsBound() ? LevelEditorModule.OnGetVisualizeCheckerboardEnabled().Execute() : true;
1035 Если (const TSharedPtr<::SLevelViewport> Viewport = LevelViewportWeak.Pin())
1037   Возвращает bEnabled && Viewport->GetViewportClient()->ChannelMaskParams.bInvertAlphaChannelMask
1040 Возвращает bEnabled
```

<a id="sym-1053887"></a>

## UE::LevelEditor::Private::CreateChannelsSubmenu::__anon180724d71d02::__anon180724d72402

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1043 · function

```
UE::LevelEditor::Private::CreateChannelsSubmenu::__anon180724d71d02::__anon180724d72402
```

Лямбда AST · строки 1043–1051

```
1042 Захват лямбды — [LevelViewportWeak]
1044 Объявляет — bool bChecked = false;
1045 Если (const TSharedPtr<::SLevelViewport> Viewport = LevelViewportWeak.Pin())
1047   Записывает в bChecked значение Viewport->GetViewportClient()->ChannelMaskParams.bDrawAlphaBlendedCheckerboard
1050 Возвращает bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1053888"></a>

## UE::LevelEditor::Private::CreateChannelsSubmenu::__anon180724d72502

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1059 · function

```
UE::LevelEditor::Private::CreateChannelsSubmenu::__anon180724d72502
```

Лямбда AST · строки 1059–1066

```
1058 Захват лямбды — [LevelViewportWeak]
1060 Если (const TSharedPtr<::SLevelViewport> Viewport = LevelViewportWeak.Pin())
1062   Объявляет — const int8 ChannelMaskIndex = (int8)Viewport->GetViewportClient()->ChannelMaskParams.ColorChannelMask;
1063   Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), ChannelIcons[ChannelMaskIndex + 1])
1065 Возвращает FSlateIcon()
```

<a id="sym-1053889"></a>

## UE::LevelEditor::GetViewModesLegacyExtenders

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1077 · function

```
TSharedPtr<FExtender> UE::LevelEditor::GetViewModesLegacyExtenders()
```

AST · строки 1077–1081

```
1079 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
1080 Возвращает LevelEditorModule.GetMenuExtensibilityManager()->GetAllExtenders()
```

<a id="sym-1053890"></a>

## UE::LevelEditor::PopulateViewModesMenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1083 · function

```
void UE::LevelEditor::PopulateViewModesMenu(UToolMenu * InMenu)
```

AST · строки 1083–1493

```
1085 Объявляет — const TSharedPtr<::SLevelViewport> LevelViewport = ULevelViewportContext::GetLevelViewport(InMenu);
1086 Если (!LevelViewport)
1088   Завершает вызов без значения
1091 Объявляет — const FToolMenuInsert InsertPosition("ViewMode", EToolMenuInsertType::After);
1094 Объявляет — FToolMenuSection& Section = InMenu->AddSection( "LevelViewportDeferredRendering", LOCTEXT("DeferredRenderingHeader", "Deferred Rendering"), InsertPosition );
1100 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("ViewMode");
1101 Вызывает Section.AddSubMenu( "VisualizeBufferViewMode", LOCTEXT("VisualizeBufferViewModeDisplayName", "Buffer Visualization"), LOCTEXT("BufferVisualizationMenu_ToolTip", "Select a mode for buffer visualization"), FNewMenuDelegate::CreateStatic(&FBufferVisualizationMenuCommands::BuildVisualisationSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda( [WeakViewport = LevelViewport.ToWeakPtr()]() { const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin(); check(Viewport.IsValid()); FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient(); return ViewportClient.IsViewModeEnabled(VMI_VisualizeBuffer); } ) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.VisualizeBufferMode") )
1125 Если (IsRayTracingEnabled())
1127   Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("ViewMode");
1128   Вызывает Section.AddSubMenu( "RayTracingDebugSubMenu", LOCTEXT("RayTracingDebugSubMenu", "Ray Tracing Debug"), LOCTEXT("RayTracing_ToolTip", "Select ray tracing buffer visualization view modes"), FNewToolMenuDelegate::CreateStatic(&FRayTracingDebugVisualizationMenuCommands::BuildVisualisationSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda( [WeakViewport = LevelViewport.ToWeakPtr()]() { const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin(); check(Viewport.IsValid()); FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient(); return ViewportClient.IsViewModeEnabled(VMI_RayTracingDebug); } ) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.RayTracingDebugMode") )
1153 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("ViewMode");
1154 Вызывает Section.AddSubMenu( "VisualizeNaniteViewMode", LOCTEXT("VisualizeNaniteViewModeDisplayName", "Nanite Visualization"), LOCTEXT("NaniteVisualizationMenu_ToolTip", "Select a mode for Nanite visualization"), FNewMenuDelegate::CreateStatic(&FNaniteVisualizationMenuCommands::BuildVisualisationSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda( [WeakViewport = LevelViewport.ToWeakPtr()]() { const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin(); check(Viewport.IsValid()); FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient(); return ViewportClient.IsViewModeEnabled(VMI_VisualizeNanite); } ) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.VisualizeNaniteMode") )
1179 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("ViewMode");
1180 Вызывает Section.AddSubMenu( "VisualizeLumenViewMode", LOCTEXT("VisualizeLumenViewModeDisplayName", "Lumen"), LOCTEXT("LumenVisualizationMenu_ToolTip", "Select a mode for Lumen visualization"), FNewMenuDelegate::CreateStatic(&FLumenVisualizationMenuCommands::BuildVisualisationSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda( [WeakViewport = LevelViewport.ToWeakPtr()]() { const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin(); check(Viewport.IsValid()); FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient(); return ViewportClient.IsViewModeEnabled(VMI_VisualizeLumen); } ) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.VisualizeLumenMode") )
1204 Если (ShouldCompileMegaLightsShaders(GMaxRHIShaderPlatform))
1206   Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("ViewMode");
1207   Вызывает Section.AddSubMenu( "VisualizeMegaLightsViewMode", LOCTEXT("VisualizeMegaLightsViewModeDisplayName", "MegaLights"), LOCTEXT("MegaLightsVisualizationMenu_ToolTip", "Select a mode for MegaLights visualization"), FNewMenuDelegate::CreateLambda([WeakViewport = LevelViewport.ToWeakPtr()](FMenuBuilder& Menu) { FMegaLightsVisualizationMenuCommands::BuildVisualisationSubMenu(Menu, WeakViewport); }), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda( [WeakViewport = LevelViewport.ToWeakPtr()]() { const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin(); check(Viewport.IsValid()); FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient(); return ViewportClient.IsViewModeEnabled(VMI_VisualizeMegaLights); } ) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.VisualizeMegaLightsMode") )
1234 Если (Substrate::IsSubstrateEnabled())
1236   Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("ViewMode");
1237   Вызывает Section.AddSubMenu( "VisualizeSubstrateViewMode", LOCTEXT("VisualizeSubstrateViewModeDisplayName", "Substrate"), LOCTEXT("SubstrateVisualizationMenu_ToolTip", "Select a mode for Substrate visualization"), FNewMenuDelegate::CreateStatic(&FSubstrateVisualizationMenuCommands::BuildVisualisationSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda( [WeakViewport = LevelViewport.ToWeakPtr()]() { const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin(); check(Viewport.IsValid()); FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient(); return ViewportClient.IsViewModeEnabled(VMI_VisualizeSubstrate); } ) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.VisualizeSubstrateMode") )
1261 Если (IsGroomEnabled())
1263   Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("ViewMode");
1264   Вызывает Section.AddEntry(FGroomVisualizationMenuCommands::BuildVisualizationSubMenuItem(LevelViewport.ToWeakPtr()))
1268 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("ViewMode");
1269 Вызывает Section.AddSubMenu( "VisualizeVirtualShadowMapViewMode", LOCTEXT("VisualizeVirtualShadowMapViewModeDisplayName", "Virtual Shadow Map"), LOCTEXT( "VirtualShadowMapVisualizationMenu_ToolTip", "Select a mode for virtual shadow map visualization. Select a light component in the world outliner to " "visualize that light." ), FNewMenuDelegate::CreateStatic(&FVirtualShadowMapVisualizationMenuCommands::BuildVisualisationSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda( [WeakViewport = LevelViewport.ToWeakPtr()]() { const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin(); check(Viewport.IsValid()); FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient(); return GetVirtualShadowMapVisualizationData().IsVSMViewMode(ViewportClient.GetViewMode()); } ) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.VisualizeVirtualShadowMapMode") )
1297 Если (UseVirtualTexturing(GMaxRHIShaderPlatform))
1299   Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("ViewMode");
1300   Вызывает Section.AddSubMenu( "VirtualTextureSubMenu", LOCTEXT("VirtualTexture_SubMenu", "Virtual Texture"), LOCTEXT("VirtualTexure_ToolTip", "Select virtual texture visualization view modes"), FNewMenuDelegate::CreateStatic(&FVirtualTextureVisualizationMenuCommands::BuildVisualisationSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda( [WeakViewport = LevelViewport.ToWeakPtr()]() { const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin(); check(Viewport.IsValid()); FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient(); return ViewportClient.IsViewModeEnabled(VMI_VisualizeVirtualTexture); } ) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.VisualizeVirtualTextureMode") )
1325 Объявляет — auto BuildActorColorationMenu = [WeakViewport = LevelViewport.ToWeakPtr()](UToolMenu* InMenu) { FToolMenuSection& SubMenuSection = InMenu->AddSection("LevelViewportActorColoration", LOCTEXT("ActorColorationHeader", "Actor Coloration")); TArray<FActorPrimitiveColorHandler::FPrimitiveColorHandler> PrimitiveColorHandlers; FActorPrimitiveColorHandler::Get().GetRegisteredPrimitiveColorHandlers(PrimitiveColorHandlers); for (const FActorPrimitiveColorHandler::FPrimitiveColorHandler& PrimitiveColorHandler : PrimitiveColorHandlers) { if (!PrimitiveColorHandler.bAvailalbleInEditor) { continue; } SubMenuSection.AddMenuEntry( NAME_None, PrimitiveColorHandler.HandlerText, PrimitiveColorHandler.HandlerToolTipText, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [WeakViewport, PrimitiveColorHandler]() { if (TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin()) { FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient(); ViewportClient.ChangeActorColorationVisualizationMode(PrimitiveColorHandler.HandlerName); } } ), FCanExecuteAction::CreateLambda( [WeakViewport]() { if (TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin()) { return true; } return false; } ), FGetActionCheckState::CreateLambda( [WeakViewport, PrimitiveColorHandler]() { if (TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin()) { FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient(); return ViewportClient.IsActorColorationVisualizationModeSelected( PrimitiveColorHandler.HandlerName ) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Unchecked; } ) ), EUserInterfaceActionType::RadioButton ); } };
1388 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("ViewMode");
1389 Вызывает Section.AddSubMenu( "VisualizeActorColorationViewMode", LOCTEXT("VisualizeActorColorationViewModeDisplayName", "Actor Coloration"), LOCTEXT("ActorColorationVisualizationMenu_ToolTip", "Select a mode for actor coloration visualization."), FNewToolMenuDelegate::CreateLambda(BuildActorColorationMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda( [WeakViewport = LevelViewport.ToWeakPtr()]() { const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin(); check(Viewport.IsValid()); FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient(); return ViewportClient.IsViewModeEnabled(VMI_VisualizeActorColoration); } ) ), EUserInterfaceActionType::RadioButton, /* bInOpenSubMenuOnClick = */ false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.VisualizeActorColorationMode") )
1414 Объявляет — FToolMenuSection& Section = InMenu->AddSection("LevelViewportChannels", LOCTEXT("ChannelsHeader", "Channels"), InsertPosition);
1417 Объявляет — constexpr bool bUseFullLabel = true;
1418 Вызывает Section.AddEntry(UE::LevelEditor::Private::CreateChannelsSubmenu(LevelViewport.ToWeakPtr(), bUseFullLabel))
1422 Объявляет — FToolMenuSection& Section = InMenu->AddSection("LevelViewportLandscape", LOCTEXT("LandscapeHeader", "Landscape"), InsertPosition);
1425 Объявляет — auto BuildLandscapeLODMenu = [WeakViewport = LevelViewport.ToWeakPtr()](UToolMenu* InMenu) { FToolMenuSection& SubMenuSection = InMenu->AddSection("LevelViewportLandScapeLOD", LOCTEXT("LandscapeLODHeader", "Landscape LOD")); auto CreateLandscapeLODAction = [WeakViewport](int8 LODValue) { FUIAction LandscapeLODAction; LandscapeLODAction.ExecuteAction = FExecuteAction::CreateLambda( [WeakViewport, LODValue]() { if (const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin()) { UE::LevelEditor::Private::OnLandscapeLODChanged(Viewport->GetLevelViewportClient(), LODValue); } } ); LandscapeLODAction.GetActionCheckState = FGetActionCheckState::CreateLambda( [WeakViewport, LODValue]() -> ECheckBoxState { bool bChecked = false; if (const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin()) { bChecked = UE::LevelEditor::Private::IsLandscapeLODSettingChecked( Viewport->GetLevelViewportClient(), LODValue ); } return bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ); return LandscapeLODAction; }; SubMenuSection.AddMenuEntry( "LandscapeLODAuto", LOCTEXT("LandscapeLODAuto", "Auto"), FText(), FSlateIcon(), CreateLandscapeLODAction(-1), EUserInterfaceActionType::RadioButton ); SubMenuSection.AddSeparator("LandscapeLODSeparator"); static const FText FormatString = LOCTEXT("LandscapeLODFixed", "Fixed at {0}"); for (int8 i = 0; i < 8; ++i) { SubMenuSection.AddMenuEntry( NAME_None, FText::Format(FormatString, FText::AsNumber(i)), FText(), FSlateIcon(), CreateLandscapeLODAction(i), EUserInterfaceActionType::RadioButton ); } };
1484 Вызывает Section.AddSubMenu( "LandscapeLOD", LOCTEXT("LandscapeLODDisplayName", "LOD"), LOCTEXT("LandscapeLODMenu_ToolTip", "Override Landscape LOD in this viewport"), FNewToolMenuDelegate::CreateLambda(BuildLandscapeLODMenu), /*bInOpenSubMenuOnClick=*/false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.LOD") )
```

<a id="sym-1053891"></a>

## UE::LevelEditor::PopulateViewModesMenu::__anon180724d72602

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1111 · function

```
UE::LevelEditor::PopulateViewModesMenu::__anon180724d72602()
```

Лямбда AST · строки 1111–1116

```
1110 Захват лямбды — [WeakViewport = LevelViewport.ToWeakPtr()]
1112 Объявляет — const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin();
1113 Вызывает check(Viewport.IsValid())
1114 Объявляет — FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient();
1115 Возвращает ViewportClient.IsViewModeEnabled(VMI_VisualizeBuffer)
```

<a id="sym-1053892"></a>

## UE::LevelEditor::PopulateViewModesMenu::__anon180724d72702

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1138 · function

```
UE::LevelEditor::PopulateViewModesMenu::__anon180724d72702()
```

Лямбда AST · строки 1138–1143

```
1137 Захват лямбды — [WeakViewport = LevelViewport.ToWeakPtr()]
1139 Объявляет — const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin();
1140 Вызывает check(Viewport.IsValid())
1141 Объявляет — FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient();
1142 Возвращает ViewportClient.IsViewModeEnabled(VMI_RayTracingDebug)
```

<a id="sym-1053893"></a>

## UE::LevelEditor::PopulateViewModesMenu::__anon180724d72802

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1164 · function

```
UE::LevelEditor::PopulateViewModesMenu::__anon180724d72802()
```

Лямбда AST · строки 1164–1169

```
1163 Захват лямбды — [WeakViewport = LevelViewport.ToWeakPtr()]
1165 Объявляет — const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin();
1166 Вызывает check(Viewport.IsValid())
1167 Объявляет — FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient();
1168 Возвращает ViewportClient.IsViewModeEnabled(VMI_VisualizeNanite)
```

<a id="sym-1053894"></a>

## UE::LevelEditor::PopulateViewModesMenu::__anon180724d72902

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1190 · function

```
UE::LevelEditor::PopulateViewModesMenu::__anon180724d72902()
```

Лямбда AST · строки 1190–1195

```
1189 Захват лямбды — [WeakViewport = LevelViewport.ToWeakPtr()]
1191 Объявляет — const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin();
1192 Вызывает check(Viewport.IsValid())
1193 Объявляет — FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient();
1194 Возвращает ViewportClient.IsViewModeEnabled(VMI_VisualizeLumen)
```

<a id="sym-1053895"></a>

## UE::LevelEditor::PopulateViewModesMenu::__anon180724d72a02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1212 · function

```
UE::LevelEditor::PopulateViewModesMenu::__anon180724d72a02(FMenuBuilder& Menu)
```

Лямбда AST · строки 1212–1214

```
1211 Захват лямбды — [WeakViewport = LevelViewport.ToWeakPtr()]
1213 Вызывает FMegaLightsVisualizationMenuCommands::BuildVisualisationSubMenu(Menu, WeakViewport)
```

<a id="sym-1053896"></a>

## UE::LevelEditor::PopulateViewModesMenu::__anon180724d72b02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1220 · function

```
UE::LevelEditor::PopulateViewModesMenu::__anon180724d72b02()
```

Лямбда AST · строки 1220–1225

```
1219 Захват лямбды — [WeakViewport = LevelViewport.ToWeakPtr()]
1221 Объявляет — const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin();
1222 Вызывает check(Viewport.IsValid())
1223 Объявляет — FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient();
1224 Возвращает ViewportClient.IsViewModeEnabled(VMI_VisualizeMegaLights)
```

<a id="sym-1053897"></a>

## UE::LevelEditor::PopulateViewModesMenu::__anon180724d72c02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1247 · function

```
UE::LevelEditor::PopulateViewModesMenu::__anon180724d72c02()
```

Лямбда AST · строки 1247–1252

```
1246 Захват лямбды — [WeakViewport = LevelViewport.ToWeakPtr()]
1248 Объявляет — const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin();
1249 Вызывает check(Viewport.IsValid())
1250 Объявляет — FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient();
1251 Возвращает ViewportClient.IsViewModeEnabled(VMI_VisualizeSubstrate)
```

<a id="sym-1053898"></a>

## UE::LevelEditor::PopulateViewModesMenu::__anon180724d72d02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1283 · function

```
UE::LevelEditor::PopulateViewModesMenu::__anon180724d72d02()
```

Лямбда AST · строки 1283–1288

```
1282 Захват лямбды — [WeakViewport = LevelViewport.ToWeakPtr()]
1284 Объявляет — const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin();
1285 Вызывает check(Viewport.IsValid())
1286 Объявляет — FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient();
1287 Возвращает GetVirtualShadowMapVisualizationData().IsVSMViewMode(ViewportClient.GetViewMode())
```

<a id="sym-1053899"></a>

## UE::LevelEditor::PopulateViewModesMenu::__anon180724d72e02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1310 · function

```
UE::LevelEditor::PopulateViewModesMenu::__anon180724d72e02()
```

Лямбда AST · строки 1310–1315

```
1309 Захват лямбды — [WeakViewport = LevelViewport.ToWeakPtr()]
1311 Объявляет — const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin();
1312 Вызывает check(Viewport.IsValid())
1313 Объявляет — FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient();
1314 Возвращает ViewportClient.IsViewModeEnabled(VMI_VisualizeVirtualTexture)
```

<a id="sym-1053900"></a>

## UE::LevelEditor::PopulateViewModesMenu::__anon180724d72f02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1326 · function

```
UE::LevelEditor::PopulateViewModesMenu::__anon180724d72f02(UToolMenu* InMenu)
```

Лямбда AST · строки 1326–1386

```
1325 Захват лямбды — [WeakViewport = LevelViewport.ToWeakPtr()]
1327 Объявляет — FToolMenuSection& SubMenuSection = InMenu->AddSection("LevelViewportActorColoration", LOCTEXT("ActorColorationHeader", "Actor Coloration"));
1330 Объявляет — TArray<FActorPrimitiveColorHandler::FPrimitiveColorHandler> PrimitiveColorHandlers;
1331 Вызывает FActorPrimitiveColorHandler::Get().GetRegisteredPrimitiveColorHandlers(PrimitiveColorHandlers)
1333 Перебор — for (const FActorPrimitiveColorHandler::FPrimitiveColorHandler& PrimitiveColorHandler : PrimitiveColorHandlers)
1335   Если (!PrimitiveColorHandler.bAvailalbleInEditor)
1337     Переходит к следующей итерации — continue;
1340   Вызывает SubMenuSection.AddMenuEntry( NAME_None, PrimitiveColorHandler.HandlerText, PrimitiveColorHandler.HandlerToolTipText, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [WeakViewport, PrimitiveColorHandler]() { if (TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin()) { FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient(); ViewportClient.ChangeActorColorationVisualizationMode(PrimitiveColorHandler.HandlerName); } } ), FCanExecuteAction::CreateLambda( [WeakViewport]() { if (TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin()) { return true; } return false; } ), FGetActionCheckState::CreateLambda( [WeakViewport, PrimitiveColorHandler]() { if (TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin()) { FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient(); return ViewportClient.IsActorColorationVisualizationModeSelected( PrimitiveColorHandler.HandlerName ) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Unchecked; } ) ), EUserInterfaceActionType::RadioButton )
```

<a id="sym-1053901"></a>

## UE::LevelEditor::PopulateViewModesMenu::__anon180724d72f02::__anon180724d73002

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1348 · function

```
UE::LevelEditor::PopulateViewModesMenu::__anon180724d72f02::__anon180724d73002()
```

Лямбда AST · строки 1348–1354

```
1347 Захват лямбды — [WeakViewport, PrimitiveColorHandler]
1349 Если (TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin())
1351   Объявляет — FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient();
1352   Вызывает ViewportClient.ChangeActorColorationVisualizationMode(PrimitiveColorHandler.HandlerName)
```

<a id="sym-1053902"></a>

## UE::LevelEditor::PopulateViewModesMenu::__anon180724d72f02::__anon180724d73102

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1358 · function

```
UE::LevelEditor::PopulateViewModesMenu::__anon180724d72f02::__anon180724d73102()
```

Лямбда AST · строки 1358–1364

```
1357 Захват лямбды — [WeakViewport]
1359 Если (TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin())
1361   Возвращает true
1363 Возвращает false
```

<a id="sym-1053903"></a>

## UE::LevelEditor::PopulateViewModesMenu::__anon180724d72f02::__anon180724d73202

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1368 · function

```
UE::LevelEditor::PopulateViewModesMenu::__anon180724d72f02::__anon180724d73202()
```

Лямбда AST · строки 1368–1380

```
1367 Захват лямбды — [WeakViewport, PrimitiveColorHandler]
1369 Если (TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin())
1371   Объявляет — FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient();
1372   Возвращает ViewportClient.IsActorColorationVisualizationModeSelected( PrimitiveColorHandler.HandlerName ) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1379 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1053904"></a>

## UE::LevelEditor::PopulateViewModesMenu::__anon180724d73302

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1399 · function

```
UE::LevelEditor::PopulateViewModesMenu::__anon180724d73302()
```

Лямбда AST · строки 1399–1404

```
1398 Захват лямбды — [WeakViewport = LevelViewport.ToWeakPtr()]
1400 Объявляет — const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin();
1401 Вызывает check(Viewport.IsValid())
1402 Объявляет — FLevelEditorViewportClient& ViewportClient = Viewport->GetLevelViewportClient();
1403 Возвращает ViewportClient.IsViewModeEnabled(VMI_VisualizeActorColoration)
```

<a id="sym-1053905"></a>

## UE::LevelEditor::PopulateViewModesMenu::__anon180724d73402

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1426 · function

```
UE::LevelEditor::PopulateViewModesMenu::__anon180724d73402(UToolMenu* InMenu)
```

Лямбда AST · строки 1426–1482

```
1425 Захват лямбды — [WeakViewport = LevelViewport.ToWeakPtr()]
1427 Объявляет — FToolMenuSection& SubMenuSection = InMenu->AddSection("LevelViewportLandScapeLOD", LOCTEXT("LandscapeLODHeader", "Landscape LOD"));
1430 Объявляет — auto CreateLandscapeLODAction = [WeakViewport](int8 LODValue) { FUIAction LandscapeLODAction; LandscapeLODAction.ExecuteAction = FExecuteAction::CreateLambda( [WeakViewport, LODValue]() { if (const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin()) { UE::LevelEditor::Private::OnLandscapeLODChanged(Viewport->GetLevelViewportClient(), LODValue); } } ); LandscapeLODAction.GetActionCheckState = FGetActionCheckState::CreateLambda( [WeakViewport, LODValue]() -> ECheckBoxState { bool bChecked = false; if (const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin()) { bChecked = UE::LevelEditor::Private::IsLandscapeLODSettingChecked( Viewport->GetLevelViewportClient(), LODValue ); } return bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } ); return LandscapeLODAction; };
1459 Вызывает SubMenuSection.AddMenuEntry( "LandscapeLODAuto", LOCTEXT("LandscapeLODAuto", "Auto"), FText(), FSlateIcon(), CreateLandscapeLODAction(-1), EUserInterfaceActionType::RadioButton )
1468 Вызывает SubMenuSection.AddSeparator("LandscapeLODSeparator")
1470 Объявляет — static const FText FormatString = LOCTEXT("LandscapeLODFixed", "Fixed at {0}");
1471 Цикл — for (int8 i = 0; i < 8; ++i)
1473   Вызывает SubMenuSection.AddMenuEntry( NAME_None, FText::Format(FormatString, FText::AsNumber(i)), FText(), FSlateIcon(), CreateLandscapeLODAction(i), EUserInterfaceActionType::RadioButton )
```

<a id="sym-1053906"></a>

## UE::LevelEditor::PopulateViewModesMenu::__anon180724d73402::__anon180724d73502

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1431 · function

```
UE::LevelEditor::PopulateViewModesMenu::__anon180724d73402::__anon180724d73502(int8 LODValue)
```

Лямбда AST · строки 1431–1457

```
1430 Захват лямбды — [WeakViewport]
1432 Объявляет — FUIAction LandscapeLODAction;
1433 Записывает в LandscapeLODAction.ExecuteAction значение FExecuteAction::CreateLambda( [WeakViewport, LODValue]() { if (const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin()) { UE::LevelEditor::Private::OnLandscapeLODChanged(Viewport->GetLevelViewportClient(), LODValue); } } )
1442 Записывает в LandscapeLODAction.GetActionCheckState значение FGetActionCheckState::CreateLambda( [WeakViewport, LODValue]() -> ECheckBoxState { bool bChecked = false; if (const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin()) { bChecked = UE::LevelEditor::Private::IsLandscapeLODSettingChecked( Viewport->GetLevelViewportClient(), LODValue ); } return bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } )
1456 Возвращает LandscapeLODAction
```

<a id="sym-1053907"></a>

## UE::LevelEditor::PopulateViewModesMenu::__anon180724d73402::__anon180724d73502::__anon180724d73602

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1435 · function

```
UE::LevelEditor::PopulateViewModesMenu::__anon180724d73402::__anon180724d73502::__anon180724d73602()
```

Лямбда AST · строки 1435–1440

```
1434 Захват лямбды — [WeakViewport, LODValue]
1436 Если (const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin())
1438   Вызывает UE::LevelEditor::Private::OnLandscapeLODChanged(Viewport->GetLevelViewportClient(), LODValue)
```

<a id="sym-1053908"></a>

## UE::LevelEditor::PopulateViewModesMenu::__anon180724d73402::__anon180724d73502::__anon180724d73702

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1444 · function

```
ECheckBoxState UE::LevelEditor::PopulateViewModesMenu::__anon180724d73402::__anon180724d73502::__anon180724d73702()
```

Лямбда AST · строки 1444–1453

```
1443 Захват лямбды — [WeakViewport, LODValue]
1445 Объявляет — bool bChecked = false;
1446 Если (const TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin())
1448   Записывает в bChecked значение UE::LevelEditor::Private::IsLandscapeLODSettingChecked( Viewport->GetLevelViewportClient(), LODValue )
1452 Возвращает bChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1053909"></a>

## UE::LevelEditor::ExtendViewModesSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1495 · function

```
void UE::LevelEditor::ExtendViewModesSubmenu(FName InViewModesSubmenuName)
```

AST · строки 1495–1508

```
1497 Объявляет — UToolMenu* const Submenu = UToolMenus::Get()->ExtendMenu(InViewModesSubmenuName);
1499 Вызывает Submenu->AddDynamicSection( "LevelEditorViewModesExtensionDynamicSection", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InDynamicMenu) { PopulateViewModesMenu(InDynamicMenu); } ) )
```

<a id="sym-1053910"></a>

## UE::LevelEditor::ExtendViewModesSubmenu::__anon180724d73802

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1503 · function

```
UE::LevelEditor::ExtendViewModesSubmenu::__anon180724d73802(UToolMenu* InDynamicMenu)
```

Лямбда AST · строки 1503–1505

```
1502 Захват лямбды — []
1504 Вызывает PopulateViewModesMenu(InDynamicMenu)
```

<a id="sym-1053911"></a>

## UE::LevelEditor::CreatePIEViewModesSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1510 · function

```
FToolMenuEntry UE::LevelEditor::CreatePIEViewModesSubmenu()
```

AST · строки 1510–1560

```
1512 Возвращает FToolMenuEntry::InitDynamicEntry( "DynamicViewModes", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InDynamicSection) -> void { ULevelViewportContext* const Context = InDynamicSection.FindContext<ULevelViewportContext>(); if (!Context) { return; } TAttribute<FText> LabelAttribute = TAttribute<FText>::CreateLambda( [WeakViewport = Context->LevelViewport] { if (TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin()) { return UE::UnrealEd::GetViewModesSubmenuLabel(Viewport->GetPlayClient()); } return FText::GetEmpty(); } ); TAttribute<FSlateIcon> IconAttribute = TAttribute<FSlateIcon>::CreateLambda( [WeakViewport = Context->LevelViewport] { if (TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin()) { return UE::UnrealEd::GetViewModesSubmenuIcon(Viewport->GetPlayClient()); } return FSlateIcon(); } ); FToolMenuEntry& Entry = InDynamicSection.AddSubMenu( "ViewModes", LabelAttribute, LOCTEXT("ViewModesSubmenuTooltip", "View mode settings for the game viewport."), FNewToolMenuDelegate::CreateLambda([](UToolMenu* Submenu) { UE::UnrealEd::PopulateViewModesMenu(Submenu); }), false, IconAttribute ); Entry.ToolBarData.ResizeParams.ClippingPriority = 800; } ) )
```

<a id="sym-1053912"></a>

## UE::LevelEditor::CreatePIEViewModesSubmenu::__anon180724d73902

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1516 · function

```
void UE::LevelEditor::CreatePIEViewModesSubmenu::__anon180724d73902(FToolMenuSection& InDynamicSection)
```

Лямбда AST · строки 1516–1557

```
1515 Захват лямбды — []
1517 Объявляет — ULevelViewportContext* const Context = InDynamicSection.FindContext<ULevelViewportContext>();
1518 Если (!Context)
1520   Завершает вызов без значения
1523 Объявляет — TAttribute<FText> LabelAttribute = TAttribute<FText>::CreateLambda( [WeakViewport = Context->LevelViewport] { if (TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin()) { return UE::UnrealEd::GetViewModesSubmenuLabel(Viewport->GetPlayClient()); } return FText::GetEmpty(); } );
1534 Объявляет — TAttribute<FSlateIcon> IconAttribute = TAttribute<FSlateIcon>::CreateLambda( [WeakViewport = Context->LevelViewport] { if (TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin()) { return UE::UnrealEd::GetViewModesSubmenuIcon(Viewport->GetPlayClient()); } return FSlateIcon(); } );
1545 Объявляет — FToolMenuEntry& Entry = InDynamicSection.AddSubMenu( "ViewModes", LabelAttribute, LOCTEXT("ViewModesSubmenuTooltip", "View mode settings for the game viewport."), FNewToolMenuDelegate::CreateLambda([](UToolMenu* Submenu) { UE::UnrealEd::PopulateViewModesMenu(Submenu); }), false, IconAttribute );
1556 Записывает в Entry.ToolBarData.ResizeParams.ClippingPriority значение 800
```

<a id="sym-1053913"></a>

## UE::LevelEditor::CreatePIEViewModesSubmenu::__anon180724d73902::__anon180724d73a02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1525 · function

```
UE::LevelEditor::CreatePIEViewModesSubmenu::__anon180724d73902::__anon180724d73a02
```

Лямбда AST · строки 1525–1531

```
1524 Захват лямбды — [WeakViewport = Context->LevelViewport]
1526 Если (TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin())
1528   Возвращает UE::UnrealEd::GetViewModesSubmenuLabel(Viewport->GetPlayClient())
1530 Возвращает FText::GetEmpty()
```

<a id="sym-1053914"></a>

## UE::LevelEditor::CreatePIEViewModesSubmenu::__anon180724d73902::__anon180724d73b02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1536 · function

```
UE::LevelEditor::CreatePIEViewModesSubmenu::__anon180724d73902::__anon180724d73b02
```

Лямбда AST · строки 1536–1542

```
1535 Захват лямбды — [WeakViewport = Context->LevelViewport]
1537 Если (TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin())
1539   Возвращает UE::UnrealEd::GetViewModesSubmenuIcon(Viewport->GetPlayClient())
1541 Возвращает FSlateIcon()
```

<a id="sym-1053915"></a>

## UE::LevelEditor::CreatePIEViewModesSubmenu::__anon180724d73902::__anon180724d73c02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1550 · function

```
UE::LevelEditor::CreatePIEViewModesSubmenu::__anon180724d73902::__anon180724d73c02(UToolMenu* Submenu)
```

Лямбда AST · строки 1550–1552

```
1549 Захват лямбды — []
1551 Вызывает UE::UnrealEd::PopulateViewModesMenu(Submenu)
```

<a id="sym-1053916"></a>

## UE::LevelEditor::CreateShowFoliageSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1562 · function

```
FToolMenuEntry UE::LevelEditor::CreateShowFoliageSubmenu()
```

AST · строки 1562–1641

```
1564 Возвращает FToolMenuEntry::InitSubMenu( "ShowFoliage", LOCTEXT("ShowFoliageTypesMenu", "Foliage Types"), LOCTEXT("ShowFoliageTypesMenu_ToolTip", "Show/hide specific foliage types"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) { TSharedPtr<::SLevelViewport> Viewport = ULevelViewportContext::GetLevelViewport(Submenu); if (!Viewport) { return; } if (!Viewport->GetWorld()) { return; } { FToolMenuSection& Section = Submenu->AddSection("LevelViewportFoliageMeshes"); // Map 'Show All' and 'Hide All' commands FUIAction ShowAllFoliage( FExecuteAction::CreateSP(Viewport.ToSharedRef(), &::SLevelViewport::ToggleAllFoliageTypes, true) ); FUIAction HideAllFoliage( FExecuteAction::CreateSP(Viewport.ToSharedRef(), &::SLevelViewport::ToggleAllFoliageTypes, false) ); Section.AddMenuEntry( "ShowAll", LOCTEXT("ShowAllLabel", "Show All"), FText::GetEmpty(), FSlateIcon(), ShowAllFoliage ); Section.AddMenuEntry( "HideAll", LOCTEXT("HideAllLabel", "Hide All"), FText::GetEmpty(), FSlateIcon(), HideAllFoliage ); } // Gather all foliage types used in this world and group them by sub-levels auto AllFoliageMap = UE::LevelEditor::Private::GroupFoliageByOuter(GEditor->GetFoliageTypesInWorld(Viewport->GetWorld())); for (auto& FoliagePair : AllFoliageMap) { // Name foliage group by an outer sub-level name, or empty if foliage type is an asset FText EntryName = (FoliagePair.Key == NAME_None ? FText::GetEmpty() : FText::FromName(FPackageName::GetShortFName(FoliagePair.Key))); FToolMenuSection& Section = Submenu->AddSection(NAME_None, EntryName); TArray<UFoliageType*>& FoliageList = FoliagePair.Value; for (UFoliageType* FoliageType : FoliageList) { FName MeshName = FoliageType->GetDisplayFName(); TWeakObjectPtr<UFoliageType> FoliageTypePtr = FoliageType; FUIAction Action( FExecuteAction::CreateSP( Viewport.ToSharedRef(), &::SLevelViewport::ToggleShowFoliageType, FoliageTypePtr ), FCanExecuteAction(), FIsActionChecked::CreateSP(Viewport.ToSharedRef(), &::SLevelViewport::IsFoliageTypeVisible, FoliageTypePtr) ); Section.AddMenuEntry( NAME_None, FText::FromName(MeshName), FText::GetEmpty(), FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton ); } } } ), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "ShowFlagsMenu.SubMenu.FoliageTypes") )
```

<a id="sym-1053917"></a>

## UE::LevelEditor::CreateShowFoliageSubmenu::__anon180724d73d02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1570 · function

```
UE::LevelEditor::CreateShowFoliageSubmenu::__anon180724d73d02(UToolMenu* Submenu)
```

Лямбда AST · строки 1570–1636

```
1569 Захват лямбды — []
1571 Объявляет — TSharedPtr<::SLevelViewport> Viewport = ULevelViewportContext::GetLevelViewport(Submenu);
1572 Если (!Viewport)
1574   Завершает вызов без значения
1577 Если (!Viewport->GetWorld())
1579   Завершает вызов без значения
1583 Объявляет — FToolMenuSection& Section = Submenu->AddSection("LevelViewportFoliageMeshes");
1585 Объявляет — FUIAction ShowAllFoliage( FExecuteAction::CreateSP(Viewport.ToSharedRef(), &::SLevelViewport::ToggleAllFoliageTypes, true) );
1588 Объявляет — FUIAction HideAllFoliage( FExecuteAction::CreateSP(Viewport.ToSharedRef(), &::SLevelViewport::ToggleAllFoliageTypes, false) );
1592 Вызывает Section.AddMenuEntry( "ShowAll", LOCTEXT("ShowAllLabel", "Show All"), FText::GetEmpty(), FSlateIcon(), ShowAllFoliage )
1595 Вызывает Section.AddMenuEntry( "HideAll", LOCTEXT("HideAllLabel", "Hide All"), FText::GetEmpty(), FSlateIcon(), HideAllFoliage )
1601 Объявляет — auto AllFoliageMap = UE::LevelEditor::Private::GroupFoliageByOuter(GEditor->GetFoliageTypesInWorld(Viewport->GetWorld()));
1604 Перебор — for (auto& FoliagePair : AllFoliageMap)
1607   Объявляет — FText EntryName = (FoliagePair.Key == NAME_None ? FText::GetEmpty() : FText::FromName(FPackageName::GetShortFName(FoliagePair.Key)));
1610   Объявляет — FToolMenuSection& Section = Submenu->AddSection(NAME_None, EntryName);
1612   Объявляет — TArray<UFoliageType*>& FoliageList = FoliagePair.Value;
1613   Перебор — for (UFoliageType* FoliageType : FoliageList)
1615     Объявляет — FName MeshName = FoliageType->GetDisplayFName();
1616     Объявляет — TWeakObjectPtr<UFoliageType> FoliageTypePtr = FoliageType;
1618     Объявляет — FUIAction Action( FExecuteAction::CreateSP( Viewport.ToSharedRef(), &::SLevelViewport::ToggleShowFoliageType, FoliageTypePtr ), FCanExecuteAction(), FIsActionChecked::CreateSP(Viewport.ToSharedRef(), &::SLevelViewport::IsFoliageTypeVisible, FoliageTypePtr) );
1626     Вызывает Section.AddMenuEntry( NAME_None, FText::FromName(MeshName), FText::GetEmpty(), FSlateIcon(), Action, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-1053918"></a>

## UE::LevelEditor::CreateShowLayersSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1643 · function

```
FToolMenuEntry UE::LevelEditor::CreateShowLayersSubmenu()
```

AST · строки 1643–1683

```
1647 Возвращает FToolMenuEntry::InitDynamicEntry( "ShowLayersDynamic", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InDynamicSection) -> void { TSharedPtr<::SLevelViewport> Viewport = ULevelViewportContext::GetLevelViewport(InDynamicSection); if (!Viewport) { return; } UWorld* World = Viewport->GetWorld(); if (!World) { return; } // Only add this submenu for non-partitioned worlds. if (World->IsPartitionedWorld()) { return; } InDynamicSection.AddSubMenu( "ShowLayers", LOCTEXT("ShowLayersMenu", "Layers"), LOCTEXT("ShowLayersMenu_ToolTip", "Show layers flags"), FNewToolMenuDelegate::CreateStatic( &UE::LevelEditor::Private::PopulateShowLayersSubmenu, Viewport.ToWeakPtr() ), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "ShowFlagsMenu.SubMenu.Layers") ); } ) )
```

<a id="sym-1053919"></a>

## UE::LevelEditor::CreateShowLayersSubmenu::__anon180724d73e02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1651 · function

```
void UE::LevelEditor::CreateShowLayersSubmenu::__anon180724d73e02(FToolMenuSection& InDynamicSection)
```

Лямбда AST · строки 1651–1680

```
1650 Захват лямбды — []
1652 Объявляет — TSharedPtr<::SLevelViewport> Viewport = ULevelViewportContext::GetLevelViewport(InDynamicSection);
1653 Если (!Viewport)
1655   Завершает вызов без значения
1658 Объявляет — UWorld* World = Viewport->GetWorld();
1659 Если (!World)
1661   Завершает вызов без значения
1665 Если (World->IsPartitionedWorld())
1667   Завершает вызов без значения
1670 Вызывает InDynamicSection.AddSubMenu( "ShowLayers", LOCTEXT("ShowLayersMenu", "Layers"), LOCTEXT("ShowLayersMenu_ToolTip", "Show layers flags"), FNewToolMenuDelegate::CreateStatic( &UE::LevelEditor::Private::PopulateShowLayersSubmenu, Viewport.ToWeakPtr() ), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "ShowFlagsMenu.SubMenu.Layers") )
```

<a id="sym-1053920"></a>

## UE::LevelEditor::CreateShowSpritesSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1685 · function

```
FToolMenuEntry UE::LevelEditor::CreateShowSpritesSubmenu()
```

AST · строки 1685–1709

```
1687 Объявляет — const FLevelViewportCommands& Actions = FLevelViewportCommands::Get();
1688 Объявляет — TArray<FLevelViewportCommands::FShowMenuCommand> ShowSpritesMenu;
1691 Вызывает ShowSpritesMenu.Add( FLevelViewportCommands::FShowMenuCommand(Actions.ShowAllSprites, LOCTEXT("ShowAllLabel", "Show All")) )
1694 Вызывает ShowSpritesMenu.Add( FLevelViewportCommands::FShowMenuCommand(Actions.HideAllSprites, LOCTEXT("HideAllLabel", "Hide All")) )
1699 Обновляет ShowSpritesMenu операцией += с Actions.ShowSpriteCommands
1701 Возвращает FToolMenuEntry::InitSubMenu( "ShowSprites", LOCTEXT("ShowSpritesMenu", "Sprites"), LOCTEXT("ShowSpritesMenu_ToolTip", "Show sprites flags"), FNewToolMenuDelegate::CreateStatic(&UE::LevelEditor::Private::PopulateMenuWithCommands, ShowSpritesMenu, 2), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "ShowFlagsMenu.SubMenu.Sprites") )
```

<a id="sym-1053921"></a>

## UE::LevelEditor::CreateShowVolumesSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1711 · function

```
FToolMenuEntry UE::LevelEditor::CreateShowVolumesSubmenu()
```

AST · строки 1711–1735

```
1713 Объявляет — const FLevelViewportCommands& Actions = FLevelViewportCommands::Get();
1714 Объявляет — TArray<FLevelViewportCommands::FShowMenuCommand> ShowVolumesMenu;
1717 Вызывает ShowVolumesMenu.Add( FLevelViewportCommands::FShowMenuCommand(Actions.ShowAllVolumes, LOCTEXT("ShowAllLabel", "Show All")) )
1720 Вызывает ShowVolumesMenu.Add( FLevelViewportCommands::FShowMenuCommand(Actions.HideAllVolumes, LOCTEXT("HideAllLabel", "Hide All")) )
1725 Обновляет ShowVolumesMenu операцией += с Actions.ShowVolumeCommands
1727 Возвращает FToolMenuEntry::InitSubMenu( "ShowVolumes", LOCTEXT("ShowVolumesMenu", "Volumes"), LOCTEXT("ShowVolumesMenu_ToolTip", "Show volumes flags"), FNewToolMenuDelegate::CreateStatic(&UE::LevelEditor::Private::PopulateMenuWithCommands, ShowVolumesMenu, 2), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "ShowFlagsMenu.SubMenu.Volumes") )
```

<a id="sym-1053922"></a>

## UE::LevelEditor::CreateShowStatsSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1738 · function

```
FToolMenuEntry UE::LevelEditor::CreateShowStatsSubmenu(bool bInAddToggleStatsCheckbox,TAttribute<FText> InLabelOverride)
```

AST · строки 1738–1881

```
1740 Возвращает FToolMenuEntry::InitDynamicEntry( "DynamicShowStatsEntry", FNewToolMenuSectionDelegate::CreateLambda( [bInAddToggleStatsCheckbox, InLabelOverride](FToolMenuSection& InDynamicSection) { FToolUIActionChoice CommandAction; if (bInAddToggleStatsCheckbox) { if (TSharedPtr<::SLevelViewport> Viewport = ULevelViewportContext::GetLevelViewport(InDynamicSection)) { CommandAction = FToolUIActionChoice(FEditorViewportCommands::Get().ToggleStats, *Viewport->GetCommandList()); } } const TAttribute<FText> Label = InLabelOverride.IsSet() ? InLabelOverride : LOCTEXT("ShowStatsMenu", "Stat"); InDynamicSection.AddSubMenu( "ShowStatsMenu", Label, LOCTEXT("ShowStatsMenu_ToolTip", "Show Stat commands"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) -> void { // Hide All { FToolMenuSection& UnnamedSection = InMenu->AddSection(NAME_None); UnnamedSection.AddMenuEntry( FLevelViewportCommands::Get().HideAllStats, LOCTEXT("HideAllLabel", "Hide All"), FText(), FSlateIconFinder::FindIcon("Cross") ); } // Common Stats // The list of Stat Commands we want to show right below the Hide All Stats TArray<FName> CommonStatCommandNames = { TEXT("STAT_FPS"), TEXT("STAT_UNIT"), TEXT("STATGROUP_Memory"), TEXT("STATGROUP_RHI"), TEXT("STATGROUP_SceneRendering") }; FToolMenuSection& CommonStatsSection = InMenu->AddSection("CommonStats", LOCTEXT("CommonStatsLabel", "Common Stats")); FToolMenuSection& Section = InMenu->AddSection("Section"); // Separate out stats into two list, those with and without submenus TArray<FLevelViewportCommands::FShowMenuCommand> SingleStatCommands; TMap<FString, TArray<FLevelViewportCommands::FShowMenuCommand>> SubbedStatCommands; for (auto StatCatIt = FLevelViewportCommands::Get().ShowStatCatCommands.CreateConstIterator(); StatCatIt; ++StatCatIt) { const TArray<FLevelViewportCommands::FShowMenuCommand>& ShowStatCommands = StatCatIt.Value(); const FString& CategoryName = StatCatIt.Key(); // If no category is specified, or there's only one category, don't use submenus FString NoCategory = FStatConstants::NAME_NoCategory.ToString(); NoCategory.RemoveFromStart(TEXT("STATCAT_")); if (CategoryName == NoCategory || FLevelViewportCommands::Get().ShowStatCatCommands.Num() == 1) { for (int32 StatIndex = 0; StatIndex < ShowStatCommands.Num(); ++StatIndex) { const FLevelViewportCommands::FShowMenuCommand& StatCommand = ShowStatCommands[StatIndex]; SingleStatCommands.Add(StatCommand); } } else { SubbedStatCommands.Add(CategoryName, ShowStatCommands); } // Search for commands to be added to the Common Stats Section for (const FLevelViewportCommands::FShowMenuCommand& ShowMenuCommand : ShowStatCommands) { if (TSharedPtr<FUICommandInfo> Command = ShowMenuCommand.ShowMenuItem) { for (FName StatCommandName : CommonStatCommandNames) { if (StatCommandName == Command->GetCommandName()) { CommonStatsSection.AddMenuEntry(Command); } } } } } // Sort Common Stats section entries alphabetically CommonStatsSection.Blocks.Sort( [](const FToolMenuEntry& A, const FToolMenuEntry& B) { return A.Label.Get().ToLower().ToString() < B.Label.Get().ToLower().ToString(); } ); CommonStatsSection.AddSeparator("CommonStatsSeparator"); // First add all the stats that don't have a sub menu for (auto StatCatIt = SingleStatCommands.CreateConstIterator(); StatCatIt; ++StatCatIt) { const FLevelViewportCommands::FShowMenuCommand& StatCommand = *StatCatIt; Section.AddMenuEntry(NAME_None, StatCommand.ShowMenuItem, StatCommand.LabelOverride); } // Now add all the stats that have sub menus for (auto StatCatIt = SubbedStatCommands.CreateConstIterator(); StatCatIt; ++StatCatIt) { const TArray<FLevelViewportCommands::FShowMenuCommand>& StatCommands = StatCatIt.Value(); const FText CategoryName = FText::FromString(StatCatIt.Key()); FFormatNamedArguments Args; Args.Add(TEXT("StatCat"), CategoryName); const FText CategoryDescription = FText::Format(NSLOCTEXT("UICommands", "StatShowCatName", "Show {StatCat} stats"), Args); Section.AddSubMenu( NAME_None, CategoryName, CategoryDescription, FNewToolMenuDelegate::CreateStatic( &UE::LevelEditor::Private::PopulateMenuWithCommands, StatCommands, 0 ) ); } } ), CommandAction, bInAddToggleStatsCheckbox ? EUserInterfaceActionType::ToggleButton : EUserInterfaceActionType::Button, false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.SubMenu.Stats") ); } ) )
```

<a id="sym-1053923"></a>

## UE::LevelEditor::CreateShowStatsSubmenu::__anon180724d73f02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1744 · function

```
UE::LevelEditor::CreateShowStatsSubmenu::__anon180724d73f02(FToolMenuSection& InDynamicSection)
```

Лямбда AST · строки 1744–1878

```
1743 Захват лямбды — [bInAddToggleStatsCheckbox, InLabelOverride]
1745 Объявляет — FToolUIActionChoice CommandAction;
1746 Если (bInAddToggleStatsCheckbox)
1748   Если (TSharedPtr<::SLevelViewport> Viewport = ULevelViewportContext::GetLevelViewport(InDynamicSection))
1750     Записывает в CommandAction значение FToolUIActionChoice(FEditorViewportCommands::Get().ToggleStats, *Viewport->GetCommandList())
1755 Объявляет — const TAttribute<FText> Label = InLabelOverride.IsSet() ? InLabelOverride : LOCTEXT("ShowStatsMenu", "Stat");
1758 Вызывает InDynamicSection.AddSubMenu( "ShowStatsMenu", Label, LOCTEXT("ShowStatsMenu_ToolTip", "Show Stat commands"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) -> void { // Hide All { FToolMenuSection& UnnamedSection = InMenu->AddSection(NAME_None); UnnamedSection.AddMenuEntry( FLevelViewportCommands::Get().HideAllStats, LOCTEXT("HideAllLabel", "Hide All"), FText(), FSlateIconFinder::FindIcon("Cross") ); } // Common Stats // The list of Stat Commands we want to show right below the Hide All Stats TArray<FName> CommonStatCommandNames = { TEXT("STAT_FPS"), TEXT("STAT_UNIT"), TEXT("STATGROUP_Memory"), TEXT("STATGROUP_RHI"), TEXT("STATGROUP_SceneRendering") }; FToolMenuSection& CommonStatsSection = InMenu->AddSection("CommonStats", LOCTEXT("CommonStatsLabel", "Common Stats")); FToolMenuSection& Section = InMenu->AddSection("Section"); // Separate out stats into two list, those with and without submenus TArray<FLevelViewportCommands::FShowMenuCommand> SingleStatCommands; TMap<FString, TArray<FLevelViewportCommands::FShowMenuCommand>> SubbedStatCommands; for (auto StatCatIt = FLevelViewportCommands::Get().ShowStatCatCommands.CreateConstIterator(); StatCatIt; ++StatCatIt) { const TArray<FLevelViewportCommands::FShowMenuCommand>& ShowStatCommands = StatCatIt.Value(); const FString& CategoryName = StatCatIt.Key(); // If no category is specified, or there's only one category, don't use submenus FString NoCategory = FStatConstants::NAME_NoCategory.ToString(); NoCategory.RemoveFromStart(TEXT("STATCAT_")); if (CategoryName == NoCategory || FLevelViewportCommands::Get().ShowStatCatCommands.Num() == 1) { for (int32 StatIndex = 0; StatIndex < ShowStatCommands.Num(); ++StatIndex) { const FLevelViewportCommands::FShowMenuCommand& StatCommand = ShowStatCommands[StatIndex]; SingleStatCommands.Add(StatCommand); } } else { SubbedStatCommands.Add(CategoryName, ShowStatCommands); } // Search for commands to be added to the Common Stats Section for (const FLevelViewportCommands::FShowMenuCommand& ShowMenuCommand : ShowStatCommands) { if (TSharedPtr<FUICommandInfo> Command = ShowMenuCommand.ShowMenuItem) { for (FName StatCommandName : CommonStatCommandNames) { if (StatCommandName == Command->GetCommandName()) { CommonStatsSection.AddMenuEntry(Command); } } } } } // Sort Common Stats section entries alphabetically CommonStatsSection.Blocks.Sort( [](const FToolMenuEntry& A, const FToolMenuEntry& B) { return A.Label.Get().ToLower().ToString() < B.Label.Get().ToLower().ToString(); } ); CommonStatsSection.AddSeparator("CommonStatsSeparator"); // First add all the stats that don't have a sub menu for (auto StatCatIt = SingleStatCommands.CreateConstIterator(); StatCatIt; ++StatCatIt) { const FLevelViewportCommands::FShowMenuCommand& StatCommand = *StatCatIt; Section.AddMenuEntry(NAME_None, StatCommand.ShowMenuItem, StatCommand.LabelOverride); } // Now add all the stats that have sub menus for (auto StatCatIt = SubbedStatCommands.CreateConstIterator(); StatCatIt; ++StatCatIt) { const TArray<FLevelViewportCommands::FShowMenuCommand>& StatCommands = StatCatIt.Value(); const FText CategoryName = FText::FromString(StatCatIt.Key()); FFormatNamedArguments Args; Args.Add(TEXT("StatCat"), CategoryName); const FText CategoryDescription = FText::Format(NSLOCTEXT("UICommands", "StatShowCatName", "Show {StatCat} stats"), Args); Section.AddSubMenu( NAME_None, CategoryName, CategoryDescription, FNewToolMenuDelegate::CreateStatic( &UE::LevelEditor::Private::PopulateMenuWithCommands, StatCommands, 0 ) ); } } ), CommandAction, bInAddToggleStatsCheckbox ? EUserInterfaceActionType::ToggleButton : EUserInterfaceActionType::Button, false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.SubMenu.Stats") )
```

<a id="sym-1053924"></a>

## UE::LevelEditor::CreateShowStatsSubmenu::__anon180724d73f02::__anon180724d74002

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1764 · function

```
void UE::LevelEditor::CreateShowStatsSubmenu::__anon180724d73f02::__anon180724d74002(UToolMenu* InMenu)
```

Лямбда AST · строки 1764–1871

```
1763 Захват лямбды — []
1767 Объявляет — FToolMenuSection& UnnamedSection = InMenu->AddSection(NAME_None);
1768 Вызывает UnnamedSection.AddMenuEntry( FLevelViewportCommands::Get().HideAllStats, LOCTEXT("HideAllLabel", "Hide All"), FText(), FSlateIconFinder::FindIcon("Cross") )
1778 Объявляет — TArray<FName> CommonStatCommandNames = { TEXT("STAT_FPS"), TEXT("STAT_UNIT"), TEXT("STATGROUP_Memory"), TEXT("STATGROUP_RHI"), TEXT("STATGROUP_SceneRendering") };
1784 Объявляет — FToolMenuSection& CommonStatsSection = InMenu->AddSection("CommonStats", LOCTEXT("CommonStatsLabel", "Common Stats"));
1787 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Section");
1790 Объявляет — TArray<FLevelViewportCommands::FShowMenuCommand> SingleStatCommands;
1791 Объявляет — TMap<FString, TArray<FLevelViewportCommands::FShowMenuCommand>> SubbedStatCommands;
1792 Цикл — for (auto StatCatIt = FLevelViewportCommands::Get().ShowStatCatCommands.CreateConstIterator(); StatCatIt; ++StatCatIt)
1796   Объявляет — const TArray<FLevelViewportCommands::FShowMenuCommand>& ShowStatCommands = StatCatIt.Value();
1798   Объявляет — const FString& CategoryName = StatCatIt.Key();
1801   Объявляет — FString NoCategory = FStatConstants::NAME_NoCategory.ToString();
1802   Вызывает NoCategory.RemoveFromStart(TEXT("STATCAT_"))
1803   Если (CategoryName == NoCategory || FLevelViewportCommands::Get().ShowStatCatCommands.Num() == 1)
1806     Цикл — for (int32 StatIndex = 0; StatIndex < ShowStatCommands.Num(); ++StatIndex)
1808       Объявляет — const FLevelViewportCommands::FShowMenuCommand& StatCommand = ShowStatCommands[StatIndex];
1810       Вызывает SingleStatCommands.Add(StatCommand)
1813   Иначе
1815     Вызывает SubbedStatCommands.Add(CategoryName, ShowStatCommands)
1819   Перебор — for (const FLevelViewportCommands::FShowMenuCommand& ShowMenuCommand : ShowStatCommands)
1821     Если (TSharedPtr<FUICommandInfo> Command = ShowMenuCommand.ShowMenuItem)
1823       Перебор — for (FName StatCommandName : CommonStatCommandNames)
1825         Если (StatCommandName == Command->GetCommandName())
1827           Вызывает CommonStatsSection.AddMenuEntry(Command)
1835 Вызывает CommonStatsSection.Blocks.Sort( [](const FToolMenuEntry& A, const FToolMenuEntry& B) { return A.Label.Get().ToLower().ToString() < B.Label.Get().ToLower().ToString(); } )
1842 Вызывает CommonStatsSection.AddSeparator("CommonStatsSeparator")
1845 Цикл — for (auto StatCatIt = SingleStatCommands.CreateConstIterator(); StatCatIt; ++StatCatIt)
1847   Объявляет — const FLevelViewportCommands::FShowMenuCommand& StatCommand = *StatCatIt;
1848   Вызывает Section.AddMenuEntry(NAME_None, StatCommand.ShowMenuItem, StatCommand.LabelOverride)
1852 Цикл — for (auto StatCatIt = SubbedStatCommands.CreateConstIterator(); StatCatIt; ++StatCatIt)
1854   Объявляет — const TArray<FLevelViewportCommands::FShowMenuCommand>& StatCommands = StatCatIt.Value();
1855   Объявляет — const FText CategoryName = FText::FromString(StatCatIt.Key());
1857   Объявляет — FFormatNamedArguments Args;
1858   Вызывает Args.Add(TEXT("StatCat"), CategoryName)
1859   Объявляет — const FText CategoryDescription = FText::Format(NSLOCTEXT("UICommands", "StatShowCatName", "Show {StatCat} stats"), Args);
1862   Вызывает Section.AddSubMenu( NAME_None, CategoryName, CategoryDescription, FNewToolMenuDelegate::CreateStatic( &UE::LevelEditor::Private::PopulateMenuWithCommands, StatCommands, 0 ) )
```

<a id="sym-1053925"></a>

## UE::LevelEditor::CreateShowStatsSubmenu::__anon180724d73f02::__anon180724d74002::__anon180724d74102

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1837 · function

```
UE::LevelEditor::CreateShowStatsSubmenu::__anon180724d73f02::__anon180724d74002::__anon180724d74102(const FToolMenuEntry& A, const FToolMenuEntry& B)
```

Лямбда AST · строки 1837–1839

```
1836 Захват лямбды — []
1838 Возвращает A.Label.Get().ToLower().ToString() < B.Label.Get().ToLower().ToString()
```

<a id="sym-1053926"></a>

## UE::LevelEditor::CreateDynamicChannelsSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1884 · function

```
FToolMenuEntry UE::LevelEditor::CreateDynamicChannelsSubmenu()
```

AST · строки 1884–1905

```
1887 Возвращает FToolMenuEntry::InitDynamicEntry( "DynamicChannels", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InDynamicSection) -> void { if (ULevelViewportContext* const LevelViewportContext = InDynamicSection.FindContext<ULevelViewportContext>()) { constexpr bool bUseFullLabel = false; FToolMenuEntry& Entry = InDynamicSection.AddEntry(UE::LevelEditor::Private::CreateChannelsSubmenu(LevelViewportContext->LevelViewport, bUseFullLabel)); Entry.Visibility = TAttribute<bool>::CreateLambda([] { return (bool)GetDefault<ULevelEditorViewportSettings>()->bShowChannelsInToolbar; }); Entry.ToolBarData.ResizeParams.ClippingPriority = 800; } } ) )
```

<a id="sym-1053927"></a>

## UE::LevelEditor::CreateDynamicChannelsSubmenu::__anon180724d74202

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1891 · function

```
void UE::LevelEditor::CreateDynamicChannelsSubmenu::__anon180724d74202(FToolMenuSection& InDynamicSection)
```

Лямбда AST · строки 1891–1902

```
1890 Захват лямбды — []
1892 Если (ULevelViewportContext* const LevelViewportContext = InDynamicSection.FindContext<ULevelViewportContext>())
1894   Объявляет — constexpr bool bUseFullLabel = false;
1895   Объявляет — FToolMenuEntry& Entry = InDynamicSection.AddEntry(UE::LevelEditor::Private::CreateChannelsSubmenu(LevelViewportContext->LevelViewport, bUseFullLabel));
1896   Записывает в Entry.Visibility значение TAttribute<bool>::CreateLambda([] { return (bool)GetDefault<ULevelEditorViewportSettings>()->bShowChannelsInToolbar; })
1900   Записывает в Entry.ToolBarData.ResizeParams.ClippingPriority значение 800
```

<a id="sym-1053928"></a>

## UE::LevelEditor::CreateDynamicChannelsSubmenu::__anon180724d74202::__anon180724d74302

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1897 · function

```
UE::LevelEditor::CreateDynamicChannelsSubmenu::__anon180724d74202::__anon180724d74302
```

Лямбда AST · строки 1897–1899

```
1896 Захват лямбды — []
1898 Возвращает (bool)GetDefault<ULevelEditorViewportSettings>()->bShowChannelsInToolbar
```

<a id="sym-1053929"></a>

## UE::LevelEditor::CreateShowSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1907 · function

```
FToolMenuEntry UE::LevelEditor::CreateShowSubmenu()
```

AST · строки 1907–1981

```
1909 Возвращает UE::UnrealEd::CreateShowSubmenu( FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) -> void { { FToolMenuSection& UnnamedSection = InMenu->FindOrAddSection(NAME_None); UnnamedSection.AddMenuEntry(FLevelViewportCommands::Get().UseDefaultShowFlags); UnnamedSection.AddSeparator("ViewportStatsSeparator"); #if STATS // Override the label of the stats submenu for the new viewport toolbar. UnnamedSection.AddEntry( UE::LevelEditor::CreateShowStatsSubmenu(true, LOCTEXT("ViewportStatsLabel", "Viewport Stats")) ); #endif } // Starting from commonly used flags UE::UnrealEd::AddDefaultShowFlags(InMenu); // Add Level Editor specific entries to the All Show Flags Section { FToolMenuSection& AllShowFlagsSection = InMenu->FindOrAddSection("AllShowFlags", LOCTEXT("AllShowFlagsLabel", "All Show Flags")); // Show Foliage { FToolMenuEntry ShowFoliageSubmenu = CreateShowFoliageSubmenu(); ShowFoliageSubmenu.Label = LOCTEXT("ShowFoliageLabel", "Foliage"); ShowFoliageSubmenu.InsertPosition.Position = EToolMenuInsertType::First; AllShowFlagsSection.AddEntry(ShowFoliageSubmenu); } // Show Layers { FToolMenuEntry ShowLayersSubmenu = CreateShowLayersSubmenu(); ShowLayersSubmenu.InsertPosition.Position = EToolMenuInsertType::First; AllShowFlagsSection.AddEntry(ShowLayersSubmenu); } // Show Sprites { FToolMenuEntry ShowSpriteSubmenu = CreateShowSpritesSubmenu(); ShowSpriteSubmenu.InsertPosition.Position = EToolMenuInsertType::First; AllShowFlagsSection.AddEntry(ShowSpriteSubmenu); } // Show Volumes { FToolMenuEntry ShowVolumesSubmenu = CreateShowVolumesSubmenu(); ShowVolumesSubmenu.InsertPosition.Position = EToolMenuInsertType::First; AllShowFlagsSection.AddEntry(ShowVolumesSubmenu); } } // Adds show flags sections for backward compatibility with the old viewport toolbar. // If your entries end up in this section, you should move it to the new "CommonShowFlags" section instead. InMenu->FindOrAddSection( "ShowFlagsMenuSectionCommon", LOCTEXT("ShowFlagsMenuSectionCommonLabel", "Common Show Flags (Deprecated section)") ); // If your entries end up in these sections, you should move them to the above "AllShowFlags" section instead. InMenu->FindOrAddSection( "LevelViewportShowFlags", LOCTEXT("LevelViewportShowFlagsLabel", "All Show Flags (Deprecated section)") ); InMenu->FindOrAddSection( "LevelViewportEditorShow", LOCTEXT("LevelViewportEditorShowLabel", "Editor (Deprecated section)") ); } ))
```

<a id="sym-1053930"></a>

## UE::LevelEditor::CreateShowSubmenu::__anon180724d74402

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1911 · function

```
void UE::LevelEditor::CreateShowSubmenu::__anon180724d74402(UToolMenu* InMenu)
```

Лямбда AST · строки 1911–1979

```
1910 Захват лямбды — []
1913 Объявляет — FToolMenuSection& UnnamedSection = InMenu->FindOrAddSection(NAME_None);
1915 Вызывает UnnamedSection.AddMenuEntry(FLevelViewportCommands::Get().UseDefaultShowFlags)
1917 Вызывает UnnamedSection.AddSeparator("ViewportStatsSeparator")
1919 Ветка препроцессора — #if STATS
1921   Вызывает UnnamedSection.AddEntry( UE::LevelEditor::CreateShowStatsSubmenu(true, LOCTEXT("ViewportStatsLabel", "Viewport Stats")) )
1928 Вызывает UE::UnrealEd::AddDefaultShowFlags(InMenu)
1932 Объявляет — FToolMenuSection& AllShowFlagsSection = InMenu->FindOrAddSection("AllShowFlags", LOCTEXT("AllShowFlagsLabel", "All Show Flags"));
1937 Объявляет — FToolMenuEntry ShowFoliageSubmenu = CreateShowFoliageSubmenu();
1938 Записывает в ShowFoliageSubmenu.Label значение LOCTEXT("ShowFoliageLabel", "Foliage")
1939 Записывает в ShowFoliageSubmenu.InsertPosition.Position значение EToolMenuInsertType::First
1940 Вызывает AllShowFlagsSection.AddEntry(ShowFoliageSubmenu)
1945 Объявляет — FToolMenuEntry ShowLayersSubmenu = CreateShowLayersSubmenu();
1946 Записывает в ShowLayersSubmenu.InsertPosition.Position значение EToolMenuInsertType::First
1947 Вызывает AllShowFlagsSection.AddEntry(ShowLayersSubmenu)
1952 Объявляет — FToolMenuEntry ShowSpriteSubmenu = CreateShowSpritesSubmenu();
1953 Записывает в ShowSpriteSubmenu.InsertPosition.Position значение EToolMenuInsertType::First
1954 Вызывает AllShowFlagsSection.AddEntry(ShowSpriteSubmenu)
1959 Объявляет — FToolMenuEntry ShowVolumesSubmenu = CreateShowVolumesSubmenu();
1960 Записывает в ShowVolumesSubmenu.InsertPosition.Position значение EToolMenuInsertType::First
1961 Вызывает AllShowFlagsSection.AddEntry(ShowVolumesSubmenu)
1967 Вызывает InMenu->FindOrAddSection( "ShowFlagsMenuSectionCommon", LOCTEXT("ShowFlagsMenuSectionCommonLabel", "Common Show Flags (Deprecated section)") )
1973 Вызывает InMenu->FindOrAddSection( "LevelViewportShowFlags", LOCTEXT("LevelViewportShowFlagsLabel", "All Show Flags (Deprecated section)") )
1976 Вызывает InMenu->FindOrAddSection( "LevelViewportEditorShow", LOCTEXT("LevelViewportEditorShowLabel", "Editor (Deprecated section)") )
```

<a id="sym-1053931"></a>

## UE::LevelEditor::CreatePIEShowSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1983 · function

```
FToolMenuEntry UE::LevelEditor::CreatePIEShowSubmenu()
```

AST · строки 1983–1996

```
1985 Возвращает UE::UnrealEd::CreateShowSubmenu(FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) -> void { { FToolMenuSection& UnnamedSection = InMenu->FindOrAddSection(NAME_None); UnnamedSection.AddMenuEntry(FLevelViewportCommands::Get().UseDefaultShowFlags); } UE::UnrealEd::AddDefaultShowFlags(InMenu); } ))
```

<a id="sym-1053932"></a>

## UE::LevelEditor::CreatePIEShowSubmenu::__anon180724d74502

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1987 · function

```
void UE::LevelEditor::CreatePIEShowSubmenu::__anon180724d74502(UToolMenu* InMenu)
```

Лямбда AST · строки 1987–1994

```
1986 Захват лямбды — []
1989 Объявляет — FToolMenuSection& UnnamedSection = InMenu->FindOrAddSection(NAME_None);
1990 Вызывает UnnamedSection.AddMenuEntry(FLevelViewportCommands::Get().UseDefaultShowFlags)
1993 Вызывает UE::UnrealEd::AddDefaultShowFlags(InMenu)
```

<a id="sym-1053933"></a>

## UE::LevelEditor::CreateFeatureLevelPreviewSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 1998 · function

```
FToolMenuEntry UE::LevelEditor::CreateFeatureLevelPreviewSubmenu()
```

AST · строки 1998–2089

```
2000 Возвращает FToolMenuEntry::InitSubMenu( "FeatureLevelPreview", NSLOCTEXT("LevelToolBarViewMenu", "PreviewPlatformSubMenu", "Preview Platform"), NSLOCTEXT("LevelToolBarViewMenu", "PreviewPlatformSubMenu_ToolTip", "Sets the preview platform used by the main editor"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) -> void { FToolMenuSection& Section = InMenu->AddSection("EditorPreviewMode", LOCTEXT("EditorPreviewModePlatforms", "Preview Platforms")); if (FLevelEditorCommands::Get().DisablePlatformPreview.IsValid()) { Section.AddMenuEntry(FLevelEditorCommands::Get().DisablePlatformPreview); } Section.AddSeparator("DisablePlatformPreviewSeparator"); for (auto Iter = FLevelEditorCommands::Get().PlatformToPreviewPlatformOverrides.CreateConstIterator(); Iter; ++Iter) { FName PlatformName = Iter.Key(); const TArray<FLevelEditorCommands::PreviewPlatformCommand>& CommandList = Iter.Value(); const TArray<FLevelEditorCommands::PreviewPlatformCommand>* CommandListJson = FLevelEditorCommands::Get().PlatformToPreviewJsonPlatformOverrides.Find(PlatformName); Section.AddSubMenu( FName(PlatformName), FText::FromString(PlatformName.ToString()), FText(), FNewToolMenuDelegate::CreateLambda( [CommandList, CommandListJson, PlatformName](UToolMenu* InSubMenu) { for (const FLevelEditorCommands::PreviewPlatformCommand& Command : CommandList) { FToolMenuSection& Section = InSubMenu->FindOrAddSection( Command.SectionName, FText::Format(LOCTEXT("PreviewShaderPlatform", "{0}"), FText::FromName(Command.SectionName)) ); Section.AddMenuEntry(Command.CommandInfo); } bool bJsonPreviewEnabled = FLevelEditorActionCallbacks::IsPreviewJsonVisible(PlatformName) || FLevelEditorActionCallbacks::IsGeneratePreviewJsonVisible(PlatformName); if (bJsonPreviewEnabled && CommandListJson != nullptr) { FToolMenuSection& SectionJson = InSubMenu->FindOrAddSection( "PreviewWithJson", LOCTEXT("PreviewWithJsonLabel", "Preview With Json") ); TArray < TSharedPtr<FUICommandInfo>> CommandArray; for (const FLevelEditorCommands::PreviewPlatformCommand& PreviewJsonPlatform : *CommandListJson) { if (PreviewJsonPlatform.bIsGeneratingJsonCommand) { SectionJson.AddMenuEntry(PreviewJsonPlatform.CommandInfo); } else { CommandArray.Add(PreviewJsonPlatform.CommandInfo); } } SectionJson.AddSubMenu( PlatformName, FText::Format( LOCTEXT("PreviewJsonLabel", "Preview {0} with Json"), FText::FromName(PlatformName) ), FText::Format( LOCTEXT("PreviewJsonTooltip", "Preview {0} with Json"), FText::FromName(PlatformName) ), FNewToolMenuDelegate::CreateLambda( [CommandArray](UToolMenu* InSubMenu) { FToolMenuSection& Section = InSubMenu->AddSection(NAME_None); for (const TSharedPtr<FUICommandInfo>& Command : CommandArray) { Section.AddMenuEntry(Command); } } ) ); } } ) ); } } ), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.PreviewPlatform") )
```

<a id="sym-1053934"></a>

## UE::LevelEditor::CreateFeatureLevelPreviewSubmenu::__anon180724d74602

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2006 · function

```
void UE::LevelEditor::CreateFeatureLevelPreviewSubmenu::__anon180724d74602(UToolMenu* InMenu)
```

Лямбда AST · строки 2006–2084

```
2005 Захват лямбды — []
2007 Объявляет — FToolMenuSection& Section = InMenu->AddSection("EditorPreviewMode", LOCTEXT("EditorPreviewModePlatforms", "Preview Platforms"));
2010 Если (FLevelEditorCommands::Get().DisablePlatformPreview.IsValid())
2012   Вызывает Section.AddMenuEntry(FLevelEditorCommands::Get().DisablePlatformPreview)
2014 Вызывает Section.AddSeparator("DisablePlatformPreviewSeparator")
2016 Цикл — for (auto Iter = FLevelEditorCommands::Get().PlatformToPreviewPlatformOverrides.CreateConstIterator(); Iter; ++Iter)
2019   Объявляет — FName PlatformName = Iter.Key();
2020   Объявляет — const TArray<FLevelEditorCommands::PreviewPlatformCommand>& CommandList = Iter.Value();
2021   Объявляет — const TArray<FLevelEditorCommands::PreviewPlatformCommand>* CommandListJson = FLevelEditorCommands::Get().PlatformToPreviewJsonPlatformOverrides.Find(PlatformName);
2024   Вызывает Section.AddSubMenu( FName(PlatformName), FText::FromString(PlatformName.ToString()), FText(), FNewToolMenuDelegate::CreateLambda( [CommandList, CommandListJson, PlatformName](UToolMenu* InSubMenu) { for (const FLevelEditorCommands::PreviewPlatformCommand& Command : CommandList) { FToolMenuSection& Section = InSubMenu->FindOrAddSection( Command.SectionName, FText::Format(LOCTEXT("PreviewShaderPlatform", "{0}"), FText::FromName(Command.SectionName)) ); Section.AddMenuEntry(Command.CommandInfo); } bool bJsonPreviewEnabled = FLevelEditorActionCallbacks::IsPreviewJsonVisible(PlatformName) || FLevelEditorActionCallbacks::IsGeneratePreviewJsonVisible(PlatformName); if (bJsonPreviewEnabled && CommandListJson != nullptr) { FToolMenuSection& SectionJson = InSubMenu->FindOrAddSection( "PreviewWithJson", LOCTEXT("PreviewWithJsonLabel", "Preview With Json") ); TArray < TSharedPtr<FUICommandInfo>> CommandArray; for (const FLevelEditorCommands::PreviewPlatformCommand& PreviewJsonPlatform : *CommandListJson) { if (PreviewJsonPlatform.bIsGeneratingJsonCommand) { SectionJson.AddMenuEntry(PreviewJsonPlatform.CommandInfo); } else { CommandArray.Add(PreviewJsonPlatform.CommandInfo); } } SectionJson.AddSubMenu( PlatformName, FText::Format( LOCTEXT("PreviewJsonLabel", "Preview {0} with Json"), FText::FromName(PlatformName) ), FText::Format( LOCTEXT("PreviewJsonTooltip", "Preview {0} with Json"), FText::FromName(PlatformName) ), FNewToolMenuDelegate::CreateLambda( [CommandArray](UToolMenu* InSubMenu) { FToolMenuSection& Section = InSubMenu->AddSection(NAME_None); for (const TSharedPtr<FUICommandInfo>& Command : CommandArray) { Section.AddMenuEntry(Command); } } ) ); } } ) )
```

<a id="sym-1053935"></a>

## UE::LevelEditor::CreateFeatureLevelPreviewSubmenu::__anon180724d74602::__anon180724d74702

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2030 · function

```
UE::LevelEditor::CreateFeatureLevelPreviewSubmenu::__anon180724d74602::__anon180724d74702(UToolMenu* InSubMenu)
```

Лямбда AST · строки 2030–2080

```
2029 Захват лямбды — [CommandList, CommandListJson, PlatformName]
2031 Перебор — for (const FLevelEditorCommands::PreviewPlatformCommand& Command : CommandList)
2033   Объявляет — FToolMenuSection& Section = InSubMenu->FindOrAddSection( Command.SectionName, FText::Format(LOCTEXT("PreviewShaderPlatform", "{0}"), FText::FromName(Command.SectionName)) );
2037   Вызывает Section.AddMenuEntry(Command.CommandInfo)
2040 Объявляет — bool bJsonPreviewEnabled = FLevelEditorActionCallbacks::IsPreviewJsonVisible(PlatformName) || FLevelEditorActionCallbacks::IsGeneratePreviewJsonVisible(PlatformName);
2041 Если (bJsonPreviewEnabled && CommandListJson != nullptr)
2043   Объявляет — FToolMenuSection& SectionJson = InSubMenu->FindOrAddSection( "PreviewWithJson", LOCTEXT("PreviewWithJsonLabel", "Preview With Json") );
2046   Объявляет — TArray < TSharedPtr<FUICommandInfo>> CommandArray;
2047   Перебор — for (const FLevelEditorCommands::PreviewPlatformCommand& PreviewJsonPlatform : *CommandListJson)
2050     Если (PreviewJsonPlatform.bIsGeneratingJsonCommand)
2052       Вызывает SectionJson.AddMenuEntry(PreviewJsonPlatform.CommandInfo)
2054     Иначе
2056       Вызывает CommandArray.Add(PreviewJsonPlatform.CommandInfo)
2060   Вызывает SectionJson.AddSubMenu( PlatformName, FText::Format( LOCTEXT("PreviewJsonLabel", "Preview {0} with Json"), FText::FromName(PlatformName) ), FText::Format( LOCTEXT("PreviewJsonTooltip", "Preview {0} with Json"), FText::FromName(PlatformName) ), FNewToolMenuDelegate::CreateLambda( [CommandArray](UToolMenu* InSubMenu) { FToolMenuSection& Section = InSubMenu->AddSection(NAME_None); for (const TSharedPtr<FUICommandInfo>& Command : CommandArray) { Section.AddMenuEntry(Command); } } ) )
```

<a id="sym-1053936"></a>

## UE::LevelEditor::CreateFeatureLevelPreviewSubmenu::__anon180724d74602::__anon180724d74702::__anon180724d74802

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2070 · function

```
UE::LevelEditor::CreateFeatureLevelPreviewSubmenu::__anon180724d74602::__anon180724d74702::__anon180724d74802(UToolMenu* InSubMenu)
```

Лямбда AST · строки 2070–2076

```
2069 Захват лямбды — [CommandArray]
2071 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection(NAME_None);
2072 Перебор — for (const TSharedPtr<FUICommandInfo>& Command : CommandArray)
2074   Вызывает Section.AddMenuEntry(Command)
```

<a id="sym-1053937"></a>

## UE::LevelEditor::CreateMaterialQualityLevelSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2091 · function

```
FToolMenuEntry UE::LevelEditor::CreateMaterialQualityLevelSubmenu()
```

AST · строки 2091–2118

```
2093 Возвращает FToolMenuEntry::InitSubMenu( "MaterialQualityLevel", NSLOCTEXT("LevelToolBarViewMenu", "MaterialQualityLevelSubMenu", "Material Quality Level"), NSLOCTEXT( "LevelToolBarViewMenu", "MaterialQualityLevelSubMenu_ToolTip", "Sets the value of the CVar \"r.MaterialQualityLevel\" (low=0, high=1, medium=2, Epic=3). This affects " "materials via the QualitySwitch material expression." ), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) -> void { FToolMenuSection& Section = InMenu->AddSection( "LevelEditorMaterialQualityLevel", NSLOCTEXT("LevelToolBarViewMenu", "MaterialQualityLevelHeading", "Material Quality Level") ); Section.AddMenuEntry(FLevelEditorCommands::Get().MaterialQualityLevel_Low); Section.AddMenuEntry(FLevelEditorCommands::Get().MaterialQualityLevel_Medium); Section.AddMenuEntry(FLevelEditorCommands::Get().MaterialQualityLevel_High); Section.AddMenuEntry(FLevelEditorCommands::Get().MaterialQualityLevel_Epic); } ), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.MaterialQuality") )
```

<a id="sym-1053938"></a>

## UE::LevelEditor::CreateMaterialQualityLevelSubmenu::__anon180724d74902

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2104 · function

```
void UE::LevelEditor::CreateMaterialQualityLevelSubmenu::__anon180724d74902(UToolMenu* InMenu)
```

Лямбда AST · строки 2104–2113

```
2103 Захват лямбды — []
2105 Объявляет — FToolMenuSection& Section = InMenu->AddSection( "LevelEditorMaterialQualityLevel", NSLOCTEXT("LevelToolBarViewMenu", "MaterialQualityLevelHeading", "Material Quality Level") );
2109 Вызывает Section.AddMenuEntry(FLevelEditorCommands::Get().MaterialQualityLevel_Low)
2110 Вызывает Section.AddMenuEntry(FLevelEditorCommands::Get().MaterialQualityLevel_Medium)
2111 Вызывает Section.AddMenuEntry(FLevelEditorCommands::Get().MaterialQualityLevel_High)
2112 Вызывает Section.AddMenuEntry(FLevelEditorCommands::Get().MaterialQualityLevel_Epic)
```

<a id="sym-1053939"></a>

## UE::LevelEditor::CreatePerformanceAndScalabilitySubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2120 · function

```
FToolMenuEntry UE::LevelEditor::CreatePerformanceAndScalabilitySubmenu()
```

AST · строки 2120–2170

```
2122 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "PerformanceAndScalability", LOCTEXT("PerformanceAndScalabilityLabel", "Performance & Scalability"), LOCTEXT("PerformanceAndScalabilityTooltip", "Performance and scalability tools tied to this viewport."), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { { FToolMenuSection& UnnamedSection = Submenu->FindOrAddSection(NAME_None); UnnamedSection.AddEntry(UE::UnrealEd::CreateToggleRealtimeEntry()); UnnamedSection.AddEntry(UE::UnrealEd::CreateResetScalabilitySubmenu()); if (const UUnrealEdViewportToolbarContext* Context = Submenu->FindContext<UUnrealEdViewportToolbarContext>()) { UnnamedSection.AddEntry(UE::UnrealEd::CreateRemoveRealtimeOverrideEntry(Context->Viewport)); } FToolMenuEntry& MenuEntryAllowConstrainedAspectRatio = UnnamedSection.AddMenuEntry(FLevelViewportCommands::Get().ToggleAllowConstrainedAspectRatioInPreview); MenuEntryAllowConstrainedAspectRatio.SetShowInToolbarTopLevel(true); FToolMenuEntry& MenuEntryFlipConstrainedAspectRatio = UnnamedSection.AddMenuEntry(FLevelViewportCommands::Get().ToggleFlipConstrainedAspectRatioInPreview); MenuEntryFlipConstrainedAspectRatio.SetShowInToolbarTopLevel(true); } { FToolMenuSection& PerformanceAndScalabilitySection = Submenu->FindOrAddSection( "PerformanceAndScalability", LOCTEXT("PerformanceAndScalabilitySectionLabel", "Performance & Scalability") ); PerformanceAndScalabilitySection.AddEntry(CreateFeatureLevelPreviewSubmenu()); PerformanceAndScalabilitySection.AddSeparator("PerformanceAndScalabilitySettings"); PerformanceAndScalabilitySection.AddEntry(UE::UnrealEd::CreateScalabilitySubmenu()); PerformanceAndScalabilitySection.AddEntry(CreateMaterialQualityLevelSubmenu()); PerformanceAndScalabilitySection.AddEntry(UE::UnrealEd::CreateScreenPercentageSubmenu()); } } ) );
2166 Записывает в Entry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Scalability")
2167 Записывает в Entry.ToolBarData.LabelOverride значение FText()
2168 Записывает в Entry.ToolBarData.ResizeParams.ClippingPriority значение 800
2169 Возвращает Entry
```

<a id="sym-1053940"></a>

## UE::LevelEditor::CreatePerformanceAndScalabilitySubmenu::__anon180724d74a02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2128 · function

```
void UE::LevelEditor::CreatePerformanceAndScalabilitySubmenu::__anon180724d74a02(UToolMenu* Submenu)
```

Лямбда AST · строки 2128–2163

```
2127 Захват лямбды — []
2130 Объявляет — FToolMenuSection& UnnamedSection = Submenu->FindOrAddSection(NAME_None);
2132 Вызывает UnnamedSection.AddEntry(UE::UnrealEd::CreateToggleRealtimeEntry())
2133 Вызывает UnnamedSection.AddEntry(UE::UnrealEd::CreateResetScalabilitySubmenu())
2135 Если (const UUnrealEdViewportToolbarContext* Context = Submenu->FindContext<UUnrealEdViewportToolbarContext>())
2138   Вызывает UnnamedSection.AddEntry(UE::UnrealEd::CreateRemoveRealtimeOverrideEntry(Context->Viewport))
2141 Объявляет — FToolMenuEntry& MenuEntryAllowConstrainedAspectRatio = UnnamedSection.AddMenuEntry(FLevelViewportCommands::Get().ToggleAllowConstrainedAspectRatioInPreview);
2142 Вызывает MenuEntryAllowConstrainedAspectRatio.SetShowInToolbarTopLevel(true)
2143 Объявляет — FToolMenuEntry& MenuEntryFlipConstrainedAspectRatio = UnnamedSection.AddMenuEntry(FLevelViewportCommands::Get().ToggleFlipConstrainedAspectRatioInPreview);
2144 Вызывает MenuEntryFlipConstrainedAspectRatio.SetShowInToolbarTopLevel(true)
2148 Объявляет — FToolMenuSection& PerformanceAndScalabilitySection = Submenu->FindOrAddSection( "PerformanceAndScalability", LOCTEXT("PerformanceAndScalabilitySectionLabel", "Performance & Scalability") );
2153 Вызывает PerformanceAndScalabilitySection.AddEntry(CreateFeatureLevelPreviewSubmenu())
2155 Вызывает PerformanceAndScalabilitySection.AddSeparator("PerformanceAndScalabilitySettings")
2157 Вызывает PerformanceAndScalabilitySection.AddEntry(UE::UnrealEd::CreateScalabilitySubmenu())
2159 Вызывает PerformanceAndScalabilitySection.AddEntry(CreateMaterialQualityLevelSubmenu())
2161 Вызывает PerformanceAndScalabilitySection.AddEntry(UE::UnrealEd::CreateScreenPercentageSubmenu())
```

<a id="sym-1053941"></a>

## UE::LevelEditor::CreatePIEPerformanceAndScalabilitySubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2172 · function

```
FToolMenuEntry UE::LevelEditor::CreatePIEPerformanceAndScalabilitySubmenu()
```

AST · строки 2172–2208

```
2174 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "PerformanceAndScalability", LOCTEXT("PIEPerformanceAndScalabilityLabel", "Performance & Scalability"), LOCTEXT("PIEPerformanceAndScalabilityTooltip", "Performance and scalability tools tied to this viewport."), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { { FToolMenuSection& UnnamedSection = Submenu->FindOrAddSection(NAME_None); FToolMenuEntry& MenuEntryAllowConstrainedAspectRatio = UnnamedSection.AddMenuEntry(FLevelViewportCommands::Get().ToggleAllowConstrainedAspectRatioInPreview); MenuEntryAllowConstrainedAspectRatio.SetShowInToolbarTopLevel(true); FToolMenuEntry& MenuEntryAllowFlipConstrainedAspectRatio = UnnamedSection.AddMenuEntry(FLevelViewportCommands::Get().ToggleFlipConstrainedAspectRatioInPreview); MenuEntryAllowFlipConstrainedAspectRatio.SetShowInToolbarTopLevel(true); UnnamedSection.AddEntry(UE::UnrealEd::CreateResetScalabilitySubmenu()); } { FToolMenuSection& PerformanceAndScalabilitySection = Submenu->FindOrAddSection( "PerformanceAndScalability", LOCTEXT("PerformanceAndScalabilitySectionLabel", "Performance & Scalability") ); PerformanceAndScalabilitySection.AddEntry(CreateFeatureLevelPreviewSubmenu()); PerformanceAndScalabilitySection.AddEntry(UE::UnrealEd::CreateScalabilitySubmenu()); } } ) );
2204 Записывает в Entry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Scalability")
2205 Записывает в Entry.ToolBarData.LabelOverride значение FText()
2206 Записывает в Entry.ToolBarData.ResizeParams.ClippingPriority значение 800
2207 Возвращает Entry
```

<a id="sym-1053942"></a>

## UE::LevelEditor::CreatePIEPerformanceAndScalabilitySubmenu::__anon180724d74b02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2180 · function

```
void UE::LevelEditor::CreatePIEPerformanceAndScalabilitySubmenu::__anon180724d74b02(UToolMenu* Submenu)
```

Лямбда AST · строки 2180–2201

```
2179 Захват лямбды — []
2182 Объявляет — FToolMenuSection& UnnamedSection = Submenu->FindOrAddSection(NAME_None);
2184 Объявляет — FToolMenuEntry& MenuEntryAllowConstrainedAspectRatio = UnnamedSection.AddMenuEntry(FLevelViewportCommands::Get().ToggleAllowConstrainedAspectRatioInPreview);
2185 Вызывает MenuEntryAllowConstrainedAspectRatio.SetShowInToolbarTopLevel(true)
2186 Объявляет — FToolMenuEntry& MenuEntryAllowFlipConstrainedAspectRatio = UnnamedSection.AddMenuEntry(FLevelViewportCommands::Get().ToggleFlipConstrainedAspectRatioInPreview);
2187 Вызывает MenuEntryAllowFlipConstrainedAspectRatio.SetShowInToolbarTopLevel(true)
2189 Вызывает UnnamedSection.AddEntry(UE::UnrealEd::CreateResetScalabilitySubmenu())
2193 Объявляет — FToolMenuSection& PerformanceAndScalabilitySection = Submenu->FindOrAddSection( "PerformanceAndScalability", LOCTEXT("PerformanceAndScalabilitySectionLabel", "Performance & Scalability") );
2198 Вызывает PerformanceAndScalabilitySection.AddEntry(CreateFeatureLevelPreviewSubmenu())
2199 Вызывает PerformanceAndScalabilitySection.AddEntry(UE::UnrealEd::CreateScalabilitySubmenu())
```

<a id="sym-1053943"></a>

## UE::LevelEditor::GenerateViewportLayoutsMenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2210 · function

```
void UE::LevelEditor::GenerateViewportLayoutsMenu(UToolMenu * InMenu)
```

AST · строки 2210–2347

```
2212 Объявляет — const TSharedPtr<::SLevelViewport> LevelViewport = ULevelViewportContext::GetLevelViewport(InMenu);
2213 Если (!LevelViewport)
2215   Завершает вызов без значения
2217 Объявляет — TSharedPtr<FUICommandList> CommandList = LevelViewport->GetCommandList();
2221 Записывает в InMenu->bSearchable значение false
2224 Объявляет — FToolMenuSection& Section = InMenu->AddSection("LevelViewportOnePaneConfigs", LOCTEXT("OnePaneConfigHeader", "One Pane"));
2227 Объявляет — FSlimHorizontalToolBarBuilder OnePaneButton(CommandList, FMultiBoxCustomization::None);
2228 Вызывает OnePaneButton.SetLabelVisibility(EVisibility::Collapsed)
2229 Вызывает OnePaneButton.SetStyle(&FAppStyle::Get(), "ViewportLayoutToolbar")
2231 Вызывает OnePaneButton.AddToolBarButton(FLevelViewportCommands::Get().ViewportConfig_OnePane)
2233 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget( "LevelViewportOnePaneConfigs", // clang-format off SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ OnePaneButton.MakeWidget() ] + SHorizontalBox::Slot() .FillWidth(1) [ SNullWidget::NullWidget ], // clang-format on FText::GetEmpty(), true ))
2254 Объявляет — FToolMenuSection& Section = InMenu->AddSection("LevelViewportTwoPaneConfigs", LOCTEXT("TwoPaneConfigHeader", "Two Panes"));
2256 Объявляет — FSlimHorizontalToolBarBuilder TwoPaneButtons(CommandList, FMultiBoxCustomization::None);
2257 Вызывает TwoPaneButtons.SetLabelVisibility(EVisibility::Collapsed)
2258 Вызывает TwoPaneButtons.SetStyle(&FAppStyle::Get(), "ViewportLayoutToolbar")
2260 Вызывает TwoPaneButtons.AddToolBarButton(FLevelViewportCommands::Get().ViewportConfig_TwoPanesH, NAME_None, FText())
2261 Вызывает TwoPaneButtons.AddToolBarButton(FLevelViewportCommands::Get().ViewportConfig_TwoPanesV, NAME_None, FText())
2263 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget( "LevelViewportTwoPaneConfigs", // clang-format off SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ TwoPaneButtons.MakeWidget() ] +SHorizontalBox::Slot() .FillWidth(1) [ SNullWidget::NullWidget ], // clang-format on FText::GetEmpty(), true ))
2284 Объявляет — FToolMenuSection& Section = InMenu->AddSection("LevelViewportThreePaneConfigs", LOCTEXT("ThreePaneConfigHeader", "Three Panes"));
2286 Объявляет — FSlimHorizontalToolBarBuilder ThreePaneButtons(CommandList, FMultiBoxCustomization::None);
2287 Вызывает ThreePaneButtons.SetLabelVisibility(EVisibility::Collapsed)
2288 Вызывает ThreePaneButtons.SetStyle(&FAppStyle::Get(), "ViewportLayoutToolbar")
2290 Вызывает ThreePaneButtons.AddToolBarButton(FLevelViewportCommands::Get().ViewportConfig_ThreePanesLeft, NAME_None, FText())
2291 Вызывает ThreePaneButtons.AddToolBarButton(FLevelViewportCommands::Get().ViewportConfig_ThreePanesRight, NAME_None, FText())
2292 Вызывает ThreePaneButtons.AddToolBarButton(FLevelViewportCommands::Get().ViewportConfig_ThreePanesTop, NAME_None, FText())
2293 Вызывает ThreePaneButtons.AddToolBarButton(FLevelViewportCommands::Get().ViewportConfig_ThreePanesBottom, NAME_None, FText())
2295 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget( "LevelViewportThreePaneConfigs", // clang-format off SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ ThreePaneButtons.MakeWidget() ] +SHorizontalBox::Slot() .FillWidth(1) [ SNullWidget::NullWidget ], // clang-format on FText::GetEmpty(), true ))
2316 Объявляет — FToolMenuSection& Section = InMenu->AddSection("LevelViewportFourPaneConfigs", LOCTEXT("FourPaneConfigHeader", "Four Panes"));
2318 Объявляет — FSlimHorizontalToolBarBuilder FourPaneButtons(CommandList, FMultiBoxCustomization::None);
2319 Вызывает FourPaneButtons.SetLabelVisibility(EVisibility::Collapsed)
2320 Вызывает FourPaneButtons.SetStyle(&FAppStyle::Get(), "ViewportLayoutToolbar")
2322 Вызывает FourPaneButtons.AddToolBarButton(FLevelViewportCommands::Get().ViewportConfig_FourPanes2x2, NAME_None, FText())
2323 Вызывает FourPaneButtons.AddToolBarButton(FLevelViewportCommands::Get().ViewportConfig_FourPanesLeft, NAME_None, FText())
2324 Вызывает FourPaneButtons.AddToolBarButton(FLevelViewportCommands::Get().ViewportConfig_FourPanesRight, NAME_None, FText())
2325 Вызывает FourPaneButtons.AddToolBarButton(FLevelViewportCommands::Get().ViewportConfig_FourPanesTop, NAME_None, FText())
2326 Вызывает FourPaneButtons.AddToolBarButton(FLevelViewportCommands::Get().ViewportConfig_FourPanesBottom, NAME_None, FText())
2328 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget( "LevelViewportFourPaneConfigs", // clang-format off SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ FourPaneButtons.MakeWidget() ] +SHorizontalBox::Slot() .FillWidth(1) [ SNullWidget::NullWidget ], // clang-format on FText::GetEmpty(), true ))
```

<a id="sym-1053944"></a>

## UE::LevelEditor::BuildVolumeControlCustomWidget

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2349 · function

```
TSharedRef<SWidget> UE::LevelEditor::BuildVolumeControlCustomWidget()
```

AST · строки 2349–2367

```
2352 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.9f) .Padding(FMargin(2.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SVolumeControl) .ToolTipText_Static(&FLevelEditorActionCallbacks::GetAudioVolumeToolTip) .Volume_Static(&FLevelEditorActionCallbacks::GetAudioVolume) .OnVolumeChanged_Static(&FLevelEditorActionCallbacks::OnAudioVolumeChanged) .Muted_Static(&FLevelEditorActionCallbacks::GetAudioMuted) .OnMuteChanged_Static(&FLevelEditorActionCallbacks::OnAudioMutedChanged) ] + SHorizontalBox::Slot() .FillWidth(0.1f)
```

<a id="sym-1053945"></a>

## UE::LevelEditor::GetAudioFromViewport

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2369 · function

```
FAudioDeviceHandle UE::LevelEditor::GetAudioFromViewport(const TWeakPtr<::SLevelViewport> & WeakViewport)
```

AST · строки 2369–2379

```
2371 Если (TSharedPtr<::SLevelViewport> Viewport = WeakViewport.Pin())
2373   Если (UGameViewportClient* Client = Viewport->GetPlayClient())
2375     Возвращает Client->GetWorld()->GetAudioDevice()
2378 Возвращает FAudioDeviceHandle()
```

<a id="sym-1053946"></a>

## UE::LevelEditor::BuildPIEVolumeControlCustomWidget

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2381 · function

```
TSharedRef<SWidget> UE::LevelEditor::BuildPIEVolumeControlCustomWidget(const TWeakPtr<::SLevelViewport> & Viewport)
```

AST · строки 2381–2439

```
2384 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.9f) .MinWidth(100.0f) .Padding(FMargin(2.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SVolumeControl) .ToolTipText_Lambda([WeakViewport = Viewport] { if (FAudioDeviceHandle Audio = GetAudioFromViewport(WeakViewport)) { if (Audio->IsAudioDeviceMuted()) { return LOCTEXT("PIEMuted", "Muted"); } const float Volume = Audio->GetTransientPrimaryVolume() * 100.0f; return FText::AsNumber(FMath::RoundToInt(Volume)); } return LOCTEXT("PIEVolume", "PIE Volume"); }) .Volume_Lambda([WeakViewport = Viewport] { if (FAudioDeviceHandle Audio = GetAudioFromViewport(WeakViewport)) { return Audio->GetTransientPrimaryVolume(); } return 0.0f; }) .OnVolumeChanged_Lambda([WeakViewport = Viewport](float Volume) { if (FAudioDeviceHandle Audio = GetAudioFromViewport(WeakViewport)) { Audio->SetTransientPrimaryVolume(Volume); } }) .Muted_Lambda([WeakViewport = Viewport] { if (FAudioDeviceHandle Audio = GetAudioFromViewport(WeakViewport)) { return Audio->IsAudioDeviceMuted(); } return false; }) .OnMuteChanged_Lambda([WeakViewport = Viewport](bool bMuted) { if (FAudioDeviceHandle Audio = GetAudioFromViewport(WeakViewport)) { Audio->SetDeviceMuted(bMuted); } }) ] + SHorizontalBox::Slot() .FillWidth(0.1f)
```

<a id="sym-1053947"></a>

## UE::LevelEditor::BuildPIEVolumeControlCustomWidget::__anon180724d74c02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2392 · function

```
UE::LevelEditor::BuildPIEVolumeControlCustomWidget::__anon180724d74c02
```

Лямбда AST · строки 2392–2404

```
2391 Захват лямбды — [WeakViewport = Viewport]
2393 Если (FAudioDeviceHandle Audio = GetAudioFromViewport(WeakViewport))
2395   Если (Audio->IsAudioDeviceMuted())
2397     Возвращает LOCTEXT("PIEMuted", "Muted")
2400   Объявляет — const float Volume = Audio->GetTransientPrimaryVolume() * 100.0f;
2401   Возвращает FText::AsNumber(FMath::RoundToInt(Volume))
2403 Возвращает LOCTEXT("PIEVolume", "PIE Volume")
```

<a id="sym-1053948"></a>

## UE::LevelEditor::BuildPIEVolumeControlCustomWidget::__anon180724d74d02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2406 · function

```
UE::LevelEditor::BuildPIEVolumeControlCustomWidget::__anon180724d74d02
```

Лямбда AST · строки 2406–2412

```
2405 Захват лямбды — [WeakViewport = Viewport]
2407 Если (FAudioDeviceHandle Audio = GetAudioFromViewport(WeakViewport))
2409   Возвращает Audio->GetTransientPrimaryVolume()
2411 Возвращает 0.0f
```

<a id="sym-1053949"></a>

## UE::LevelEditor::BuildPIEVolumeControlCustomWidget::__anon180724d74e02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2414 · function

```
UE::LevelEditor::BuildPIEVolumeControlCustomWidget::__anon180724d74e02(float Volume)
```

Лямбда AST · строки 2414–2419

```
2413 Захват лямбды — [WeakViewport = Viewport]
2415 Если (FAudioDeviceHandle Audio = GetAudioFromViewport(WeakViewport))
2417   Вызывает Audio->SetTransientPrimaryVolume(Volume)
```

<a id="sym-1053950"></a>

## UE::LevelEditor::BuildPIEVolumeControlCustomWidget::__anon180724d74f02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2421 · function

```
UE::LevelEditor::BuildPIEVolumeControlCustomWidget::__anon180724d74f02
```

Лямбда AST · строки 2421–2427

```
2420 Захват лямбды — [WeakViewport = Viewport]
2422 Если (FAudioDeviceHandle Audio = GetAudioFromViewport(WeakViewport))
2424   Возвращает Audio->IsAudioDeviceMuted()
2426 Возвращает false
```

<a id="sym-1053951"></a>

## UE::LevelEditor::BuildPIEVolumeControlCustomWidget::__anon180724d75002

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2429 · function

```
UE::LevelEditor::BuildPIEVolumeControlCustomWidget::__anon180724d75002(bool bMuted)
```

Лямбда AST · строки 2429–2434

```
2428 Захват лямбды — [WeakViewport = Viewport]
2430 Если (FAudioDeviceHandle Audio = GetAudioFromViewport(WeakViewport))
2432   Вызывает Audio->SetDeviceMuted(bMuted)
```

<a id="sym-1053952"></a>

## UE::LevelEditor::CreateSettingsSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2441 · function

```
FToolMenuEntry UE::LevelEditor::CreateSettingsSubmenu()
```

AST · строки 2441–2551

```
2443 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "Settings", LOCTEXT("SettingsSubmenuLabel", "Settings"), LOCTEXT("SettingsSubmenuTooltip", "Viewport-related settings"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { { { FToolMenuSection& SettingsSection = Submenu->FindOrAddSection("Settings", LOCTEXT("SettingsSectionLabel", "Settings")); SettingsSection.AddEntry(FToolMenuEntry::InitWidget( "Level Editor Volume (dB)", BuildVolumeControlCustomWidget(), LOCTEXT("VolumeControlLabel", "Level Editor Volume (dB)"), false, true, false, LOCTEXT("VolumeControlToolTip", "Sets the level editor's preview volume of audio placed on actors in the level editor (e.g. Ambient Actors).") )); } // Mouse Control { FToolMenuSection& ControlsSection = Submenu->FindOrAddSection("Controls", LOCTEXT("ControlsSectionLabel", "Controls")); ControlsSection.AddEntry(UE::LevelEditor::Private::CreateMouseSensitivityEntry()); ControlsSection.AddEntry(UE::LevelEditor::Private::CreateMouseScrollCameraSpeedEntry()); ControlsSection.AddMenuEntry(FLevelEditorCommands::Get().InvertMiddleMousePan); ControlsSection.AddMenuEntry(FLevelEditorCommands::Get().InvertOrbitYAxis); ControlsSection.AddMenuEntry(FLevelEditorCommands::Get().InvertRightMouseDollyYAxis); ControlsSection.AddSubMenu( "ScrollGestures", LOCTEXT("ScrollGesturesLabel", "Scroll Gestures"), LOCTEXT("ScrollGesturesTooltip", "Scroll Gestures Options"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { // Perspective Scroll Gesture { FToolMenuSection& PerspectiveSection = InMenu->AddSection( "PerspectiveScrollGestureDirection", LOCTEXT("PerspectiveScrollGestureDirectionLabel", "Perspective Scroll Gesture Direction") ); PerspectiveSection.AddEntry( FToolMenuEntry::InitWidget( "PerspectiveScrollGestureDirectionWidget", UE::LevelEditor::Private::CreatePerspectiveViewportGestureDirectionWidget(), FText() ) ); } // Orthographic Scroll Gesture { FToolMenuSection& OrthographicSection = InMenu->AddSection( "OrthographicScrollGestureDirection", LOCTEXT("OrthographicScrollGestureDirectionLabel", "Ortho Scroll Gesture Direction") ); OrthographicSection.AddEntry( FToolMenuEntry::InitWidget( "OrthographicScrollGestureDirectionWidget", UE::LevelEditor::Private::CreateOrthographicViewportGestureDirectionWidget(), FText() ) ); } } ) ); } // Viewport advanced settings { FToolMenuSection& UnnamedSection = Submenu->FindOrAddSection(NAME_None, FText()); UnnamedSection.AddSeparator(NAME_None); const FLevelViewportCommands& LevelViewportActions = FLevelViewportCommands::Get(); UnnamedSection.AddMenuEntry(LevelViewportActions.AdvancedSettings); } // Cascade { FToolMenuSection& CascadeSection = Submenu->FindOrAddSection("Cascade", LOCTEXT("CascadeSectionLabel", "Cascade")); constexpr bool bInOpenSubMenuOnClick = false; CascadeSection.AddSubMenu( "CascadeSubmenu", LOCTEXT("CascadeLabel", "Cascade"), LOCTEXT("CascadeTooltip", "Cascade Options"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { FToolMenuSection& Section = InMenu->AddSection("Cascade", LOCTEXT("CascadeLabel", "Cascade")); Section.AddMenuEntry(FLevelEditorCommands::Get().ToggleParticleSystemLOD); Section.AddMenuEntry(FLevelEditorCommands::Get().ToggleParticleSystemHelpers); Section.AddMenuEntry(FLevelEditorCommands::Get().ToggleFreezeParticleSimulation); } ), bInOpenSubMenuOnClick, FSlateIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.ParticleSystemComponent")) ); } } } ) );
2547 Записывает в Entry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.GameSettings")
2548 Записывает в Entry.ToolBarData.LabelOverride значение FText()
2549 Записывает в Entry.ToolBarData.ResizeParams.ClippingPriority значение 1000
2550 Возвращает Entry
```

<a id="sym-1053953"></a>

## UE::LevelEditor::CreateSettingsSubmenu::__anon180724d75102

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2449 · function

```
void UE::LevelEditor::CreateSettingsSubmenu::__anon180724d75102(UToolMenu* Submenu)
```

Лямбда AST · строки 2449–2543

```
2448 Захват лямбды — []
2452 Объявляет — FToolMenuSection& SettingsSection = Submenu->FindOrAddSection("Settings", LOCTEXT("SettingsSectionLabel", "Settings"));
2453 Вызывает SettingsSection.AddEntry(FToolMenuEntry::InitWidget( "Level Editor Volume (dB)", BuildVolumeControlCustomWidget(), LOCTEXT("VolumeControlLabel", "Level Editor Volume (dB)"), false, true, false, LOCTEXT("VolumeControlToolTip", "Sets the level editor's preview volume of audio placed on actors in the level editor (e.g. Ambient Actors).") ))
2463 Объявляет — FToolMenuSection& ControlsSection = Submenu->FindOrAddSection("Controls", LOCTEXT("ControlsSectionLabel", "Controls"));
2465 Вызывает ControlsSection.AddEntry(UE::LevelEditor::Private::CreateMouseSensitivityEntry())
2466 Вызывает ControlsSection.AddEntry(UE::LevelEditor::Private::CreateMouseScrollCameraSpeedEntry())
2467 Вызывает ControlsSection.AddMenuEntry(FLevelEditorCommands::Get().InvertMiddleMousePan)
2468 Вызывает ControlsSection.AddMenuEntry(FLevelEditorCommands::Get().InvertOrbitYAxis)
2469 Вызывает ControlsSection.AddMenuEntry(FLevelEditorCommands::Get().InvertRightMouseDollyYAxis)
2470 Вызывает ControlsSection.AddSubMenu( "ScrollGestures", LOCTEXT("ScrollGesturesLabel", "Scroll Gestures"), LOCTEXT("ScrollGesturesTooltip", "Scroll Gestures Options"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { // Perspective Scroll Gesture { FToolMenuSection& PerspectiveSection = InMenu->AddSection( "PerspectiveScrollGestureDirection", LOCTEXT("PerspectiveScrollGestureDirectionLabel", "Perspective Scroll Gesture Direction") ); PerspectiveSection.AddEntry( FToolMenuEntry::InitWidget( "PerspectiveScrollGestureDirectionWidget", UE::LevelEditor::Private::CreatePerspectiveViewportGestureDirectionWidget(), FText() ) ); } // Orthographic Scroll Gesture { FToolMenuSection& OrthographicSection = InMenu->AddSection( "OrthographicScrollGestureDirection", LOCTEXT("OrthographicScrollGestureDirectionLabel", "Ortho Scroll Gesture Direction") ); OrthographicSection.AddEntry( FToolMenuEntry::InitWidget( "OrthographicScrollGestureDirectionWidget", UE::LevelEditor::Private::CreateOrthographicViewportGestureDirectionWidget(), FText() ) ); } } ) )
2512 Объявляет — FToolMenuSection& UnnamedSection = Submenu->FindOrAddSection(NAME_None, FText());
2513 Вызывает UnnamedSection.AddSeparator(NAME_None)
2514 Объявляет — const FLevelViewportCommands& LevelViewportActions = FLevelViewportCommands::Get();
2515 Вызывает UnnamedSection.AddMenuEntry(LevelViewportActions.AdvancedSettings)
2520 Объявляет — FToolMenuSection& CascadeSection = Submenu->FindOrAddSection("Cascade", LOCTEXT("CascadeSectionLabel", "Cascade"));
2523 Объявляет — constexpr bool bInOpenSubMenuOnClick = false;
2524 Вызывает CascadeSection.AddSubMenu( "CascadeSubmenu", LOCTEXT("CascadeLabel", "Cascade"), LOCTEXT("CascadeTooltip", "Cascade Options"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { FToolMenuSection& Section = InMenu->AddSection("Cascade", LOCTEXT("CascadeLabel", "Cascade")); Section.AddMenuEntry(FLevelEditorCommands::Get().ToggleParticleSystemLOD); Section.AddMenuEntry(FLevelEditorCommands::Get().ToggleParticleSystemHelpers); Section.AddMenuEntry(FLevelEditorCommands::Get().ToggleFreezeParticleSimulation); } ), bInOpenSubMenuOnClick, FSlateIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.ParticleSystemComponent")) )
```

<a id="sym-1053954"></a>

## UE::LevelEditor::CreateSettingsSubmenu::__anon180724d75102::__anon180724d75202

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2476 · function

```
UE::LevelEditor::CreateSettingsSubmenu::__anon180724d75102::__anon180724d75202(UToolMenu* InMenu)
```

Лямбда AST · строки 2476–2506

```
2475 Захват лямбды — []
2479 Объявляет — FToolMenuSection& PerspectiveSection = InMenu->AddSection( "PerspectiveScrollGestureDirection", LOCTEXT("PerspectiveScrollGestureDirectionLabel", "Perspective Scroll Gesture Direction") );
2483 Вызывает PerspectiveSection.AddEntry( FToolMenuEntry::InitWidget( "PerspectiveScrollGestureDirectionWidget", UE::LevelEditor::Private::CreatePerspectiveViewportGestureDirectionWidget(), FText() ) )
2494 Объявляет — FToolMenuSection& OrthographicSection = InMenu->AddSection( "OrthographicScrollGestureDirection", LOCTEXT("OrthographicScrollGestureDirectionLabel", "Ortho Scroll Gesture Direction") );
2498 Вызывает OrthographicSection.AddEntry( FToolMenuEntry::InitWidget( "OrthographicScrollGestureDirectionWidget", UE::LevelEditor::Private::CreateOrthographicViewportGestureDirectionWidget(), FText() ) )
```

<a id="sym-1053955"></a>

## UE::LevelEditor::CreateSettingsSubmenu::__anon180724d75102::__anon180724d75302

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2530 · function

```
UE::LevelEditor::CreateSettingsSubmenu::__anon180724d75102::__anon180724d75302(UToolMenu* InMenu)
```

Лямбда AST · строки 2530–2536

```
2529 Захват лямбды — []
2531 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Cascade", LOCTEXT("CascadeLabel", "Cascade"));
2533 Вызывает Section.AddMenuEntry(FLevelEditorCommands::Get().ToggleParticleSystemLOD)
2534 Вызывает Section.AddMenuEntry(FLevelEditorCommands::Get().ToggleParticleSystemHelpers)
2535 Вызывает Section.AddMenuEntry(FLevelEditorCommands::Get().ToggleFreezeParticleSimulation)
```

<a id="sym-1053956"></a>

## UE::LevelEditor::CreatePIESettingsSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2553 · function

```
FToolMenuEntry UE::LevelEditor::CreatePIESettingsSubmenu()
```

AST · строки 2553–2594

```
2555 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "Settings", LOCTEXT("PIESettingsSubmenuLabel", "Settings"), LOCTEXT("PIESettingsSubmenuTooltip", "Viewport-related settings"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { { if (ULevelViewportContext* Context = Submenu->FindContext<ULevelViewportContext>()) { FToolMenuSection& SettingsSection = Submenu->FindOrAddSection("Settings", LOCTEXT("PIESettingsSectionLabel", "Settings")); SettingsSection.AddEntry(FToolMenuEntry::InitWidget( "Volume", BuildPIEVolumeControlCustomWidget(Context->LevelViewport), LOCTEXT("PIEVolumeControlLabel", "Volume") )); FToolMenuEntry EditorShortcutsEntry = FToolMenuEntry::InitMenuEntry(FLevelViewportCommands::Get().EnableEditorShortcutsInPIE, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.BrowseViewportControls")); EditorShortcutsEntry.SetShowInToolbarTopLevel(true); SettingsSection.AddEntry(EditorShortcutsEntry); } // Viewport advanced settings { FToolMenuSection& UnnamedSection = Submenu->FindOrAddSection(NAME_None, FText()); UnnamedSection.AddSeparator(NAME_None); const FLevelViewportCommands& LevelViewportActions = FLevelViewportCommands::Get(); UnnamedSection.AddMenuEntry(LevelViewportActions.PlaySettings); } } } ) );
2590 Записывает в Entry.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.GameSettings")
2591 Записывает в Entry.ToolBarData.LabelOverride значение FText()
2592 Записывает в Entry.ToolBarData.ResizeParams.ClippingPriority значение 1000
2593 Возвращает Entry
```

<a id="sym-1053957"></a>

## UE::LevelEditor::CreatePIESettingsSubmenu::__anon180724d75402

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2561 · function

```
void UE::LevelEditor::CreatePIESettingsSubmenu::__anon180724d75402(UToolMenu* Submenu)
```

Лямбда AST · строки 2561–2586

```
2560 Захват лямбды — []
2563 Если (ULevelViewportContext* Context = Submenu->FindContext<ULevelViewportContext>())
2565   Объявляет — FToolMenuSection& SettingsSection = Submenu->FindOrAddSection("Settings", LOCTEXT("PIESettingsSectionLabel", "Settings"));
2566   Вызывает SettingsSection.AddEntry(FToolMenuEntry::InitWidget( "Volume", BuildPIEVolumeControlCustomWidget(Context->LevelViewport), LOCTEXT("PIEVolumeControlLabel", "Volume") ))
2571   Объявляет — FToolMenuEntry EditorShortcutsEntry = FToolMenuEntry::InitMenuEntry(FLevelViewportCommands::Get().EnableEditorShortcutsInPIE, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.BrowseViewportControls"));
2574   Вызывает EditorShortcutsEntry.SetShowInToolbarTopLevel(true)
2575   Вызывает SettingsSection.AddEntry(EditorShortcutsEntry)
2580 Объявляет — FToolMenuSection& UnnamedSection = Submenu->FindOrAddSection(NAME_None, FText());
2581 Вызывает UnnamedSection.AddSeparator(NAME_None)
2582 Объявляет — const FLevelViewportCommands& LevelViewportActions = FLevelViewportCommands::Get();
2583 Вызывает UnnamedSection.AddMenuEntry(LevelViewportActions.PlaySettings)
```

<a id="sym-1053958"></a>

## UE::LevelEditor::CreateViewportSizingSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2596 · function

```
FToolMenuEntry UE::LevelEditor::CreateViewportSizingSubmenu()
```

AST · строки 2596–2696

```
2598 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "ViewportSizing", LOCTEXT("ViewportSizingLabel", "..."), LOCTEXT("ViewportSizingTooltip", "Viewport-sizing settings"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { if (const TSharedPtr<::SLevelViewport> LevelViewport = ULevelViewportContext::GetLevelViewport(Submenu)) { GenerateViewportLayoutsMenu(Submenu); } { FToolMenuSection& MaximizeSection = Submenu->FindOrAddSection("MaximizeSection"); MaximizeSection.AddSeparator("MaximizeSeparator"); MaximizeSection.AddMenuEntry(FLevelViewportCommands::Get().ToggleImmersive); MaximizeSection.AddDynamicEntry( "MaximizeRestoreDynamicEntry", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InnerSection) -> void { ULevelViewportContext* const LevelViewportContext = InnerSection.FindContext<ULevelViewportContext>(); if (!LevelViewportContext) { return; } const TAttribute<FText> Label = TAttribute<FText>::CreateLambda( [WeakLevelViewport = LevelViewportContext->LevelViewport]() -> FText { if (const TSharedPtr<::SLevelViewport> LevelViewport = WeakLevelViewport.Pin()) { if (!LevelViewport->IsMaximized()) { return LOCTEXT("MaximizeRestoreLabel_Maximize", "Maximize Viewport"); } } return LOCTEXT("MaximizeRestoreLabel_Restore", "Restore All Viewports"); } ); const TAttribute<FText> Tooltip = TAttribute<FText>::CreateLambda( [WeakLevelViewport = LevelViewportContext->LevelViewport]() -> FText { if (const TSharedPtr<::SLevelViewport> LevelViewport = WeakLevelViewport.Pin()) { if (!LevelViewport->IsMaximized()) { return LOCTEXT("MaximizeRestoreTooltip_Maximize", "Maximizes this viewport"); } } return LOCTEXT( "MaximizeRestoreTooltip_Restore", "Restores the layout to show all viewports" ); } ); const TAttribute<FSlateIcon> Icon = TAttribute<FSlateIcon>::CreateLambda( [WeakLevelViewport = LevelViewportContext->LevelViewport]() -> FSlateIcon { if (const TSharedPtr<::SLevelViewport> LevelViewport = WeakLevelViewport.Pin()) { if (!LevelViewport->IsMaximized()) { return FSlateIcon( FAppStyle::GetAppStyleSetName(), "EditorViewportToolBar.Maximize.Normal" ); } } return FSlateIcon( FAppStyle::GetAppStyleSetName(), "EditorViewportToolBar.Maximize.Checked" ); } ); FToolMenuEntry& MaximizeRestoreEntry = InnerSection.AddMenuEntry(FLevelViewportCommands::Get().ToggleMaximize, Label, Tooltip, Icon); MaximizeRestoreEntry.SetShowInToolbarTopLevel(true); MaximizeRestoreEntry.ToolBarData.ResizeParams.AllowClipping = false; MaximizeRestoreEntry.StyleNameOverride = FName("ViewportToolbarViewportSizingSubmenu"); } ) ); } } ) );
2690 Записывает в Entry.StyleNameOverride значение FName("ViewportToolbarViewportSizingSubmenu")
2691 Записывает в Entry.InsertPosition.Position значение EToolMenuInsertType::Last
2692 Записывает в Entry.ToolBarData.LabelOverride значение FText()
2693 Записывает в Entry.ToolBarData.ResizeParams.AllowClipping значение false
2695 Возвращает Entry
```

<a id="sym-1053959"></a>

## UE::LevelEditor::CreateViewportSizingSubmenu::__anon180724d75502

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2604 · function

```
void UE::LevelEditor::CreateViewportSizingSubmenu::__anon180724d75502(UToolMenu* Submenu)
```

Лямбда AST · строки 2604–2686

```
2603 Захват лямбды — []
2605 Если (const TSharedPtr<::SLevelViewport> LevelViewport = ULevelViewportContext::GetLevelViewport(Submenu))
2607   Вызывает GenerateViewportLayoutsMenu(Submenu)
2611 Объявляет — FToolMenuSection& MaximizeSection = Submenu->FindOrAddSection("MaximizeSection");
2613 Вызывает MaximizeSection.AddSeparator("MaximizeSeparator")
2615 Вызывает MaximizeSection.AddMenuEntry(FLevelViewportCommands::Get().ToggleImmersive)
2617 Вызывает MaximizeSection.AddDynamicEntry( "MaximizeRestoreDynamicEntry", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InnerSection) -> void { ULevelViewportContext* const LevelViewportContext = InnerSection.FindContext<ULevelViewportContext>(); if (!LevelViewportContext) { return; } const TAttribute<FText> Label = TAttribute<FText>::CreateLambda( [WeakLevelViewport = LevelViewportContext->LevelViewport]() -> FText { if (const TSharedPtr<::SLevelViewport> LevelViewport = WeakLevelViewport.Pin()) { if (!LevelViewport->IsMaximized()) { return LOCTEXT("MaximizeRestoreLabel_Maximize", "Maximize Viewport"); } } return LOCTEXT("MaximizeRestoreLabel_Restore", "Restore All Viewports"); } ); const TAttribute<FText> Tooltip = TAttribute<FText>::CreateLambda( [WeakLevelViewport = LevelViewportContext->LevelViewport]() -> FText { if (const TSharedPtr<::SLevelViewport> LevelViewport = WeakLevelViewport.Pin()) { if (!LevelViewport->IsMaximized()) { return LOCTEXT("MaximizeRestoreTooltip_Maximize", "Maximizes this viewport"); } } return LOCTEXT( "MaximizeRestoreTooltip_Restore", "Restores the layout to show all viewports" ); } ); const TAttribute<FSlateIcon> Icon = TAttribute<FSlateIcon>::CreateLambda( [WeakLevelViewport = LevelViewportContext->LevelViewport]() -> FSlateIcon { if (const TSharedPtr<::SLevelViewport> LevelViewport = WeakLevelViewport.Pin()) { if (!LevelViewport->IsMaximized()) { return FSlateIcon( FAppStyle::GetAppStyleSetName(), "EditorViewportToolBar.Maximize.Normal" ); } } return FSlateIcon( FAppStyle::GetAppStyleSetName(), "EditorViewportToolBar.Maximize.Checked" ); } ); FToolMenuEntry& MaximizeRestoreEntry = InnerSection.AddMenuEntry(FLevelViewportCommands::Get().ToggleMaximize, Label, Tooltip, Icon); MaximizeRestoreEntry.SetShowInToolbarTopLevel(true); MaximizeRestoreEntry.ToolBarData.ResizeParams.AllowClipping = false; MaximizeRestoreEntry.StyleNameOverride = FName("ViewportToolbarViewportSizingSubmenu"); } ) )
```

<a id="sym-1053960"></a>

## UE::LevelEditor::CreateViewportSizingSubmenu::__anon180724d75502::__anon180724d75602

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2621 · function

```
void UE::LevelEditor::CreateViewportSizingSubmenu::__anon180724d75502::__anon180724d75602(FToolMenuSection& InnerSection)
```

Лямбда AST · строки 2621–2682

```
2620 Захват лямбды — []
2622 Объявляет — ULevelViewportContext* const LevelViewportContext = InnerSection.FindContext<ULevelViewportContext>();
2624 Если (!LevelViewportContext)
2626   Завершает вызов без значения
2629 Объявляет — const TAttribute<FText> Label = TAttribute<FText>::CreateLambda( [WeakLevelViewport = LevelViewportContext->LevelViewport]() -> FText { if (const TSharedPtr<::SLevelViewport> LevelViewport = WeakLevelViewport.Pin()) { if (!LevelViewport->IsMaximized()) { return LOCTEXT("MaximizeRestoreLabel_Maximize", "Maximize Viewport"); } } return LOCTEXT("MaximizeRestoreLabel_Restore", "Restore All Viewports"); } );
2643 Объявляет — const TAttribute<FText> Tooltip = TAttribute<FText>::CreateLambda( [WeakLevelViewport = LevelViewportContext->LevelViewport]() -> FText { if (const TSharedPtr<::SLevelViewport> LevelViewport = WeakLevelViewport.Pin()) { if (!LevelViewport->IsMaximized()) { return LOCTEXT("MaximizeRestoreTooltip_Maximize", "Maximizes this viewport"); } } return LOCTEXT( "MaximizeRestoreTooltip_Restore", "Restores the layout to show all viewports" ); } );
2659 Объявляет — const TAttribute<FSlateIcon> Icon = TAttribute<FSlateIcon>::CreateLambda( [WeakLevelViewport = LevelViewportContext->LevelViewport]() -> FSlateIcon { if (const TSharedPtr<::SLevelViewport> LevelViewport = WeakLevelViewport.Pin()) { if (!LevelViewport->IsMaximized()) { return FSlateIcon( FAppStyle::GetAppStyleSetName(), "EditorViewportToolBar.Maximize.Normal" ); } } return FSlateIcon( FAppStyle::GetAppStyleSetName(), "EditorViewportToolBar.Maximize.Checked" ); } );
2678 Объявляет — FToolMenuEntry& MaximizeRestoreEntry = InnerSection.AddMenuEntry(FLevelViewportCommands::Get().ToggleMaximize, Label, Tooltip, Icon);
2679 Вызывает MaximizeRestoreEntry.SetShowInToolbarTopLevel(true)
2680 Записывает в MaximizeRestoreEntry.ToolBarData.ResizeParams.AllowClipping значение false
2681 Записывает в MaximizeRestoreEntry.StyleNameOverride значение FName("ViewportToolbarViewportSizingSubmenu")
```

<a id="sym-1053961"></a>

## UE::LevelEditor::CreateViewportSizingSubmenu::__anon180724d75502::__anon180724d75602::__anon180724d75702

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2631 · function

```
FText UE::LevelEditor::CreateViewportSizingSubmenu::__anon180724d75502::__anon180724d75602::__anon180724d75702()
```

Лямбда AST · строки 2631–2640

```
2630 Захват лямбды — [WeakLevelViewport = LevelViewportContext->LevelViewport]
2632 Если (const TSharedPtr<::SLevelViewport> LevelViewport = WeakLevelViewport.Pin())
2634   Если (!LevelViewport->IsMaximized())
2636     Возвращает LOCTEXT("MaximizeRestoreLabel_Maximize", "Maximize Viewport")
2639 Возвращает LOCTEXT("MaximizeRestoreLabel_Restore", "Restore All Viewports")
```

<a id="sym-1053962"></a>

## UE::LevelEditor::CreateViewportSizingSubmenu::__anon180724d75502::__anon180724d75602::__anon180724d75802

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2645 · function

```
FText UE::LevelEditor::CreateViewportSizingSubmenu::__anon180724d75502::__anon180724d75602::__anon180724d75802()
```

Лямбда AST · строки 2645–2656

```
2644 Захват лямбды — [WeakLevelViewport = LevelViewportContext->LevelViewport]
2646 Если (const TSharedPtr<::SLevelViewport> LevelViewport = WeakLevelViewport.Pin())
2648   Если (!LevelViewport->IsMaximized())
2650     Возвращает LOCTEXT("MaximizeRestoreTooltip_Maximize", "Maximizes this viewport")
2653 Возвращает LOCTEXT( "MaximizeRestoreTooltip_Restore", "Restores the layout to show all viewports" )
```

<a id="sym-1053963"></a>

## UE::LevelEditor::CreateViewportSizingSubmenu::__anon180724d75502::__anon180724d75602::__anon180724d75902

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2661 · function

```
FSlateIcon UE::LevelEditor::CreateViewportSizingSubmenu::__anon180724d75502::__anon180724d75602::__anon180724d75902()
```

Лямбда AST · строки 2661–2675

```
2660 Захват лямбды — [WeakLevelViewport = LevelViewportContext->LevelViewport]
2662 Если (const TSharedPtr<::SLevelViewport> LevelViewport = WeakLevelViewport.Pin())
2664   Если (!LevelViewport->IsMaximized())
2666     Возвращает FSlateIcon( FAppStyle::GetAppStyleSetName(), "EditorViewportToolBar.Maximize.Normal" )
2672 Возвращает FSlateIcon( FAppStyle::GetAppStyleSetName(), "EditorViewportToolBar.Maximize.Checked" )
```

<a id="sym-1053964"></a>

## UE::LevelEditor::CreateCameraSpawnMenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2698 · function

```
void UE::LevelEditor::CreateCameraSpawnMenu(UToolMenu * InMenu)
```

AST · строки 2698–2707

```
2700 Объявляет — FToolMenuSection& Section = InMenu->AddSection("Section");
2701 Объявляет — const FLevelViewportCommands& Actions = FLevelViewportCommands::Get();
2703 Перебор — for (TSharedPtr<FUICommandInfo> Camera : Actions.CreateCameras)
2705   Вызывает Section.AddMenuEntry(NAME_None, Camera)
```

<a id="sym-1053965"></a>

## UE::LevelEditor::CreateBookmarksMenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2709 · function

```
void UE::LevelEditor::CreateBookmarksMenu(UToolMenu * InMenu)
```

AST · строки 2709–2809

```
2711 Объявляет — const TSharedPtr<::SLevelViewport> LevelViewport = ULevelViewportContext::GetLevelViewport(InMenu);
2712 Если (!LevelViewport)
2714   Завершает вызов без значения
2718 Объявляет — const FLevelEditorViewportClient& ViewportClient = LevelViewport->GetLevelViewportClient();
2720 Объявляет — FToolMenuSection& ManageBookmarksSection = InMenu->FindOrAddSection("ManageBookmarks", LOCTEXT("ManageBookmarkSectionName", "Manage Bookmarks"));
2723 Объявляет — bool bFoundBookmarks = Private::AddJumpToBookmarkMenu(InMenu, &ViewportClient);
2729 Объявляет — const int32 NumberOfBookmarks = static_cast<int32>(IBookmarkTypeTools::Get().GetMaxNumberOfBookmarks(&ViewportClient));
2731 Объявляет — const int32 NumberOfMappedBookmarks = FMath::Min<int32>(AWorldSettings::NumMappedBookmarks, NumberOfBookmarks);
2733 Вызывает ManageBookmarksSection.AddSubMenu( "SetBookmark", LOCTEXT("SetBookmarkSubMenu", "Set Bookmark"), LOCTEXT("SetBookmarkSubMenu_ToolTip", "Setting bookmarks"), FNewToolMenuDelegate::CreateLambda( [NumberOfMappedBookmarks](UToolMenu* InMenu) { const FLevelViewportCommands& Actions = FLevelViewportCommands::Get(); FToolMenuSection& SetBookmarksSection = InMenu->FindOrAddSection("SetBookmark", LOCTEXT("SetBookmarkSectionName", "Set Bookmark")); for (int32 BookmarkIndex = 0; BookmarkIndex < NumberOfMappedBookmarks; ++BookmarkIndex) { SetBookmarksSection.AddMenuEntry( NAME_None, Actions.SetBookmarkCommands[BookmarkIndex], FBookmarkUI::GetPlainLabel(BookmarkIndex), FBookmarkUI::GetSetTooltip(BookmarkIndex), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelViewport.ToggleActorPilotCameraView") ); } } ), false, FSlateIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelViewport.ToggleActorPilotCameraView")) )
2764 Если (bFoundBookmarks)
2766   Вызывает ManageBookmarksSection.AddSubMenu( "ManageBookmarks", LOCTEXT("ManageBookmarksSubMenu", "Manage Bookmarks"), LOCTEXT("ManageBookmarksSubMenu_ToolTip", "Bookmarks related actions"), FNewToolMenuDelegate::CreateLambda( [bFoundBookmarks, LevelViewportWeak = LevelViewport.ToWeakPtr()](UToolMenu* InMenu) { if (!bFoundBookmarks) { return; } const FLevelViewportCommands& Actions = FLevelViewportCommands::Get(); FToolMenuSection& ManageBookmarksSubsection = InMenu->FindOrAddSection( "ManageBookmarks", LOCTEXT("ManageBookmarkSectionName", "Manage Bookmarks") ); ManageBookmarksSubsection.AddSubMenu( "ClearBookmark", LOCTEXT("ClearBookmarkSubMenu", "Clear Bookmark"), LOCTEXT("ClearBookmarkSubMenu_ToolTip", "Clear viewport bookmarks"), FNewToolMenuDelegate::CreateLambda(&Private::AddClearBookmarkMenu, LevelViewportWeak), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.SubMenu.Bookmarks") ); FToolMenuEntry& CompactBookmarks = ManageBookmarksSubsection.AddMenuEntry(Actions.CompactBookmarks); CompactBookmarks.Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "AnimationEditor.ApplyCompression"); FToolMenuEntry& ClearBookmarks = ManageBookmarksSubsection.AddMenuEntry(Actions.ClearAllBookmarks); ClearBookmarks.Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Clean"); } ), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.SubMenu.Bookmarks") )
```

<a id="sym-1053966"></a>

## UE::LevelEditor::CreateBookmarksMenu::__anon180724d75a02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2739 · function

```
UE::LevelEditor::CreateBookmarksMenu::__anon180724d75a02(UToolMenu* InMenu)
```

Лямбда AST · строки 2739–2755

```
2738 Захват лямбды — [NumberOfMappedBookmarks]
2740 Объявляет — const FLevelViewportCommands& Actions = FLevelViewportCommands::Get();
2742 Объявляет — FToolMenuSection& SetBookmarksSection = InMenu->FindOrAddSection("SetBookmark", LOCTEXT("SetBookmarkSectionName", "Set Bookmark"));
2745 Цикл — for (int32 BookmarkIndex = 0; BookmarkIndex < NumberOfMappedBookmarks; ++BookmarkIndex)
2747   Вызывает SetBookmarksSection.AddMenuEntry( NAME_None, Actions.SetBookmarkCommands[BookmarkIndex], FBookmarkUI::GetPlainLabel(BookmarkIndex), FBookmarkUI::GetSetTooltip(BookmarkIndex), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelViewport.ToggleActorPilotCameraView") )
```

<a id="sym-1053967"></a>

## UE::LevelEditor::CreateBookmarksMenu::__anon180724d75b02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2772 · function

```
UE::LevelEditor::CreateBookmarksMenu::__anon180724d75b02(UToolMenu* InMenu)
```

Лямбда AST · строки 2772–2801

```
2771 Захват лямбды — [bFoundBookmarks, LevelViewportWeak = LevelViewport.ToWeakPtr()]
2773 Если (!bFoundBookmarks)
2775   Завершает вызов без значения
2778 Объявляет — const FLevelViewportCommands& Actions = FLevelViewportCommands::Get();
2780 Объявляет — FToolMenuSection& ManageBookmarksSubsection = InMenu->FindOrAddSection( "ManageBookmarks", LOCTEXT("ManageBookmarkSectionName", "Manage Bookmarks") );
2784 Вызывает ManageBookmarksSubsection.AddSubMenu( "ClearBookmark", LOCTEXT("ClearBookmarkSubMenu", "Clear Bookmark"), LOCTEXT("ClearBookmarkSubMenu_ToolTip", "Clear viewport bookmarks"), FNewToolMenuDelegate::CreateLambda(&Private::AddClearBookmarkMenu, LevelViewportWeak), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.SubMenu.Bookmarks") )
2793 Объявляет — FToolMenuEntry& CompactBookmarks = ManageBookmarksSubsection.AddMenuEntry(Actions.CompactBookmarks);
2795 Записывает в CompactBookmarks.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "AnimationEditor.ApplyCompression")
2798 Объявляет — FToolMenuEntry& ClearBookmarks = ManageBookmarksSubsection.AddMenuEntry(Actions.ClearAllBookmarks);
2800 Записывает в ClearBookmarks.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Clean")
```

<a id="sym-1053968"></a>

## UE::LevelEditor::CreateFOVMenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2811 · function

```
FToolMenuEntry UE::LevelEditor::CreateFOVMenu(TWeakPtr<::SLevelViewport> InLevelViewportWeak)
```

AST · строки 2811–2845

```
2813 Объявляет — constexpr float FOVMin = 5.0f;
2814 Объявляет — constexpr float FOVMax = 170.0f;
2816 Возвращает UnrealEd::CreateNumericEntry( "FOVAngle", LOCTEXT("FOVAngle", "Field of View"), LOCTEXT("FOVAngleTooltip", "Field of View"), FCanExecuteAction(), UnrealEd::FNumericEntryExecuteActionDelegate::CreateLambda( [InLevelViewportWeak](float InValue) { if (TSharedPtr<::SLevelViewport> LevelViewport = InLevelViewportWeak.Pin()) { Private::SetLevelViewportFOV(LevelViewport.ToSharedRef(), InValue); } } ), TAttribute<float>::CreateLambda( [InLevelViewportWeak]() { if (TSharedPtr<::SLevelViewport> Viewport = InLevelViewportWeak.Pin()) { return Private::GetLevelViewportFOV(Viewport.ToSharedRef()); } return FOVMin; } ), FOVMin, FOVMax, 1 )
```

<a id="sym-1053969"></a>

## UE::LevelEditor::CreateFOVMenu::__anon180724d75c02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2823 · function

```
UE::LevelEditor::CreateFOVMenu::__anon180724d75c02(float InValue)
```

Лямбда AST · строки 2823–2828

```
2822 Захват лямбды — [InLevelViewportWeak]
2824 Если (TSharedPtr<::SLevelViewport> LevelViewport = InLevelViewportWeak.Pin())
2826   Вызывает Private::SetLevelViewportFOV(LevelViewport.ToSharedRef(), InValue)
```

<a id="sym-1053970"></a>

## UE::LevelEditor::CreateFOVMenu::__anon180724d75d02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2832 · function

```
UE::LevelEditor::CreateFOVMenu::__anon180724d75d02()
```

Лямбда AST · строки 2832–2839

```
2831 Захват лямбды — [InLevelViewportWeak]
2833 Если (TSharedPtr<::SLevelViewport> Viewport = InLevelViewportWeak.Pin())
2835   Возвращает Private::GetLevelViewportFOV(Viewport.ToSharedRef())
2838 Возвращает FOVMin
```

<a id="sym-1053971"></a>

## UE::LevelEditor::CreateFarViewPlaneMenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2847 · function

```
FToolMenuEntry UE::LevelEditor::CreateFarViewPlaneMenu(TWeakPtr<::SLevelViewport> InLevelViewportWeak)
```

AST · строки 2847–2881

```
2849 Объявляет — constexpr float FarMin = 0.0f;
2850 Объявляет — constexpr float FarMax = 100000.0f;
2852 Возвращает UnrealEd::CreateNumericEntry( "FarViewPlane", LOCTEXT("FarViewPlane", "Far View Plane"), LOCTEXT("FarViewPlaneTooltip", "Far View Plane"), FCanExecuteAction(), UnrealEd::FNumericEntryExecuteActionDelegate::CreateLambda( [InLevelViewportWeak](float InValue) { if (TSharedPtr<::SLevelViewport> LevelViewport = InLevelViewportWeak.Pin()) { Private::SetFarViewPlaneValue(LevelViewport.ToSharedRef(), InValue); } } ), TAttribute<float>::CreateLambda( [InLevelViewportWeak]() { if (TSharedPtr<::SLevelViewport> Viewport = InLevelViewportWeak.Pin()) { return Private::GetFarViewPlaneValue(Viewport.ToSharedRef()); } return FarMax; } ), FarMin, FarMax, 1 )
```

<a id="sym-1053972"></a>

## UE::LevelEditor::CreateFarViewPlaneMenu::__anon180724d75e02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2859 · function

```
UE::LevelEditor::CreateFarViewPlaneMenu::__anon180724d75e02(float InValue)
```

Лямбда AST · строки 2859–2864

```
2858 Захват лямбды — [InLevelViewportWeak]
2860 Если (TSharedPtr<::SLevelViewport> LevelViewport = InLevelViewportWeak.Pin())
2862   Вызывает Private::SetFarViewPlaneValue(LevelViewport.ToSharedRef(), InValue)
```

<a id="sym-1053973"></a>

## UE::LevelEditor::CreateFarViewPlaneMenu::__anon180724d75f02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2868 · function

```
UE::LevelEditor::CreateFarViewPlaneMenu::__anon180724d75f02()
```

Лямбда AST · строки 2868–2875

```
2867 Захват лямбды — [InLevelViewportWeak]
2869 Если (TSharedPtr<::SLevelViewport> Viewport = InLevelViewportWeak.Pin())
2871   Возвращает Private::GetFarViewPlaneValue(Viewport.ToSharedRef())
2874 Возвращает FarMax
```

<a id="sym-1053974"></a>

## UE::LevelEditor::AddCameraActorSelectSection

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2883 · function

```
void UE::LevelEditor::AddCameraActorSelectSection(UToolMenu * InMenu)
```

AST · строки 2883–2949

```
2885 Объявляет — TSharedPtr<::SLevelViewport> LevelViewport = ULevelViewportContext::GetLevelViewport(InMenu);
2886 Если (!LevelViewport)
2888   Завершает вызов без значения
2891 Объявляет — TArray<AActor*> LookThroughActors;
2893 Если (UWorld* World = LevelViewport->GetWorld())
2895   Цикл — for (TActorIterator<ACameraActor> It(World); It; ++It)
2897     Вызывает LookThroughActors.Add(Cast<AActor>(*It))
2900   Цикл — for (TActorIterator<ASceneCapture> It(World); It; ++It)
2902     Вызывает LookThroughActors.Add(Cast<AActor>(*It))
2906 Объявляет — FText CameraActorsHeading = LOCTEXT("CameraActorsHeading", "Cameras");
2908 Объявляет — FToolMenuInsert InsertPosition("LevelViewportCameraType_Perspective", EToolMenuInsertType::After);
2910 Объявляет — FToolMenuSection& Section = InMenu->AddSection("CameraActors");
2911 Записывает в Section.InsertPosition значение InsertPosition
2914 Объявляет — constexpr uint32 MaxCamerasInTopLevelMenu = 10;
2915 Если (LookThroughActors.Num() > MaxCamerasInTopLevelMenu)
2917   Объявляет — FToolMenuEntry& Entry = Section.AddSubMenu( "CameraActors", CameraActorsHeading, LOCTEXT("LookThroughPlacedCameras_ToolTip", "Look through and pilot placed cameras"), FNewToolMenuDelegate::CreateLambda( [LookThroughActors, LevelViewportWeak = LevelViewport.ToWeakPtr()](UToolMenu* InMenu) { if (TSharedPtr<::SLevelViewport> LevelViewport = LevelViewportWeak.Pin()) { FToolMenuSection& Section = InMenu->FindOrAddSection(NAME_None); UE::LevelEditor::Private::GeneratePlacedCameraMenuEntries(Section, LookThroughActors, LevelViewport); } } ) );
2932   Записывает в Entry.Icon значение FSlateIconFinder::FindIconForClass(ACameraActor::StaticClass())
2934 Иначе
2934   Если (!LookThroughActors.IsEmpty())
2936     Вызывает Section.AddSeparator(NAME_None)
2937     Вызывает UE::LevelEditor::Private::GeneratePlacedCameraMenuEntries(Section, LookThroughActors, LevelViewport)
2940 Объявляет — TWeakObjectPtr<AActor> LockedActorWeak = LevelViewport->GetLevelViewportClient().GetActorLock().LockedActor;
2942 Если (TStrongObjectPtr<AActor> LockedActor = LockedActorWeak.Pin())
2944   Если (!LockedActor->IsA<ACameraActor>() && !LockedActor->IsA<ASceneCapture>())
2946     Вызывает UE::LevelEditor::Private::GeneratePlacedCameraMenuEntries(Section, { LockedActor.Get() }, LevelViewport)
```

<a id="sym-1053975"></a>

## UE::LevelEditor::AddCameraActorSelectSection::__anon180724d76002

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2923 · function

```
UE::LevelEditor::AddCameraActorSelectSection::__anon180724d76002(UToolMenu* InMenu)
```

Лямбда AST · строки 2923–2929

```
2922 Захват лямбды — [LookThroughActors, LevelViewportWeak = LevelViewport.ToWeakPtr()]
2924 Если (TSharedPtr<::SLevelViewport> LevelViewport = LevelViewportWeak.Pin())
2926   Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection(NAME_None);
2927   Вызывает UE::LevelEditor::Private::GeneratePlacedCameraMenuEntries(Section, LookThroughActors, LevelViewport)
```

<a id="sym-1053976"></a>

## UE::LevelEditor::ExtendCameraSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2951 · function

```
void UE::LevelEditor::ExtendCameraSubmenu(FName InCameraOptionsSubmenuName)
```

AST · строки 2951–3046

```
2953 Объявляет — UToolMenu* const Submenu = UToolMenus::Get()->ExtendMenu(InCameraOptionsSubmenuName);
2955 Вызывает Submenu->AddDynamicSection( "LevelEditorCameraExtensionDynamicSection", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InDynamicMenu) { TWeakPtr<::SLevelViewport> LevelViewportWeak = ULevelViewportContext::GetLevelViewport(InDynamicMenu); // Camera Selection elements { AddCameraActorSelectSection(InDynamicMenu); } // Movement Menus { FToolMenuSection& MovementSection = InDynamicMenu->FindOrAddSection("Movement"); MovementSection.AddEntry(Private::CreatePilotSubmenu(LevelViewportWeak)); MovementSection.AddEntry(Private::CreateCameraMovementSubmenu(LevelViewportWeak)); } UE::UnrealEd::GenerateViewportTypeMenu(InDynamicMenu); // Create Section { FToolMenuSection& CreateSection = InDynamicMenu->FindOrAddSection("Create", LOCTEXT("CreateLabel", "Create")); CreateSection.AddSubMenu( "CreateCamera", LOCTEXT("CameraSubMenu", "Create Camera"), LOCTEXT("CameraSubMenu_ToolTip", "Select a camera type to create at current viewport's location"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { CreateCameraSpawnMenu(InMenu); } ), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.SubMenu.CreateCamera") ); CreateSection.AddSubMenu( "Bookmarks", LOCTEXT("BookmarksSubMenu", "Bookmarks"), LOCTEXT("BookmarksSubMenu_ToolTip", "Bookmarks related actions"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { CreateBookmarksMenu(InMenu); } ), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.SubMenu.Bookmarks") ); } // Options Section { FToolMenuSection& OptionsSection = InDynamicMenu->FindOrAddSection("CameraOptions", LOCTEXT("OptionsLabel", "Options")); // add Cinematic Viewport // add Allow Cinematic Control // add Game View FToolMenuEntry AllowCinematicControl = FToolMenuEntry::InitMenuEntry(FLevelViewportCommands::Get().ToggleCinematicPreview); AllowCinematicControl.UserInterfaceActionType = EUserInterfaceActionType::ToggleButton; OptionsSection.AddEntry(AllowCinematicControl); FToolMenuEntry ToggleGameView = FToolMenuEntry::InitMenuEntry(FLevelViewportCommands::Get().ToggleGameView); ToggleGameView.UserInterfaceActionType = EUserInterfaceActionType::ToggleButton; OptionsSection.AddEntry(ToggleGameView); // This additional options section is used to force certain elements to appear after extensions { FToolMenuSection& AdditionalOptions = InDynamicMenu->FindOrAddSection("AdditionalOptions"); AdditionalOptions.AddEntry(UE::LevelEditor::Private::CreatePreviewSelectedCamerasCheckBoxSubmenu()); AdditionalOptions.AddSeparator("AdditionalOptionsSeparator"); FToolMenuEntry HighResolutionScreenshot = FToolMenuEntry::InitMenuEntry(FLevelViewportCommands::Get().HighResScreenshot); HighResolutionScreenshot.UserInterfaceActionType = EUserInterfaceActionType::ToggleButton; AdditionalOptions.AddEntry(HighResolutionScreenshot); } } } ) )
3045 Вызывает Private::ExtendCameraSpeedSubmenu(UToolMenus::JoinMenuPaths(InCameraOptionsSubmenuName, "CameraMovement.CameraSpeed"))
```

<a id="sym-1053977"></a>

## UE::LevelEditor::ExtendCameraSubmenu::__anon180724d76102

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2959 · function

```
UE::LevelEditor::ExtendCameraSubmenu::__anon180724d76102(UToolMenu* InDynamicMenu)
```

Лямбда AST · строки 2959–3041

```
2958 Захват лямбды — []
2960 Объявляет — TWeakPtr<::SLevelViewport> LevelViewportWeak = ULevelViewportContext::GetLevelViewport(InDynamicMenu);
2964 Вызывает AddCameraActorSelectSection(InDynamicMenu)
2969 Объявляет — FToolMenuSection& MovementSection = InDynamicMenu->FindOrAddSection("Movement");
2971 Вызывает MovementSection.AddEntry(Private::CreatePilotSubmenu(LevelViewportWeak))
2972 Вызывает MovementSection.AddEntry(Private::CreateCameraMovementSubmenu(LevelViewportWeak))
2975 Вызывает UE::UnrealEd::GenerateViewportTypeMenu(InDynamicMenu)
2979 Объявляет — FToolMenuSection& CreateSection = InDynamicMenu->FindOrAddSection("Create", LOCTEXT("CreateLabel", "Create"));
2982 Вызывает CreateSection.AddSubMenu( "CreateCamera", LOCTEXT("CameraSubMenu", "Create Camera"), LOCTEXT("CameraSubMenu_ToolTip", "Select a camera type to create at current viewport's location"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { CreateCameraSpawnMenu(InMenu); } ), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.SubMenu.CreateCamera") )
2996 Вызывает CreateSection.AddSubMenu( "Bookmarks", LOCTEXT("BookmarksSubMenu", "Bookmarks"), LOCTEXT("BookmarksSubMenu_ToolTip", "Bookmarks related actions"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { CreateBookmarksMenu(InMenu); } ), false, FSlateIcon(FAppStyle::Get().GetStyleSetName(), "EditorViewport.SubMenu.Bookmarks") )
3013 Объявляет — FToolMenuSection& OptionsSection = InDynamicMenu->FindOrAddSection("CameraOptions", LOCTEXT("OptionsLabel", "Options"));
3019 Объявляет — FToolMenuEntry AllowCinematicControl = FToolMenuEntry::InitMenuEntry(FLevelViewportCommands::Get().ToggleCinematicPreview);
3021 Записывает в AllowCinematicControl.UserInterfaceActionType значение EUserInterfaceActionType::ToggleButton
3022 Вызывает OptionsSection.AddEntry(AllowCinematicControl)
3024 Объявляет — FToolMenuEntry ToggleGameView = FToolMenuEntry::InitMenuEntry(FLevelViewportCommands::Get().ToggleGameView);
3026 Записывает в ToggleGameView.UserInterfaceActionType значение EUserInterfaceActionType::ToggleButton
3027 Вызывает OptionsSection.AddEntry(ToggleGameView)
3031 Объявляет — FToolMenuSection& AdditionalOptions = InDynamicMenu->FindOrAddSection("AdditionalOptions");
3032 Вызывает AdditionalOptions.AddEntry(UE::LevelEditor::Private::CreatePreviewSelectedCamerasCheckBoxSubmenu())
3033 Вызывает AdditionalOptions.AddSeparator("AdditionalOptionsSeparator")
3035 Объявляет — FToolMenuEntry HighResolutionScreenshot = FToolMenuEntry::InitMenuEntry(FLevelViewportCommands::Get().HighResScreenshot);
3037 Записывает в HighResolutionScreenshot.UserInterfaceActionType значение EUserInterfaceActionType::ToggleButton
3038 Вызывает AdditionalOptions.AddEntry(HighResolutionScreenshot)
```

<a id="sym-1053978"></a>

## UE::LevelEditor::ExtendCameraSubmenu::__anon180724d76102::__anon180724d76202

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 2988 · function

```
UE::LevelEditor::ExtendCameraSubmenu::__anon180724d76102::__anon180724d76202(UToolMenu* InMenu)
```

Лямбда AST · строки 2988–2990

```
2987 Захват лямбды — []
2989 Вызывает CreateCameraSpawnMenu(InMenu)
```

<a id="sym-1053979"></a>

## UE::LevelEditor::ExtendCameraSubmenu::__anon180724d76102::__anon180724d76302

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 3002 · function

```
UE::LevelEditor::ExtendCameraSubmenu::__anon180724d76102::__anon180724d76302(UToolMenu* InMenu)
```

Лямбда AST · строки 3002–3004

```
3001 Захват лямбды — []
3003 Вызывает CreateBookmarksMenu(InMenu)
```

<a id="sym-1053980"></a>

## UE::LevelEditor::ExtendTransformSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 3048 · function

```
void UE::LevelEditor::ExtendTransformSubmenu(FName InTransformSubmenuName)
```

AST · строки 3048–3157

```
3050 Объявляет — UToolMenu* const Submenu = UToolMenus::Get()->ExtendMenu(InTransformSubmenuName);
3051 Если (!Submenu)
3053   Завершает вызов без значения
3058 Объявляет — FToolMenuSection& GizmoSection = Submenu->FindOrAddSection("Gizmo", LOCTEXT("GizmoLabel", "Gizmo"));
3059 Объявляет — FToolMenuEntry& ShowTransformGizmoEntry = GizmoSection.AddMenuEntry(FLevelEditorCommands::Get().ShowTransformWidget);
3060 Записывает в ShowTransformGizmoEntry.InsertPosition.Position значение EToolMenuInsertType::First
3062 Вызывает GizmoSection.AddMenuEntry(FLevelEditorCommands::Get().AllowArcballRotation)
3063 Вызывает GizmoSection.AddMenuEntry(FLevelEditorCommands::Get().AllowScreenspaceRotation)
3068 Объявляет — FToolMenuSection& SelectionSection = Submenu->FindOrAddSection("Selection", LOCTEXT("SelectionLabel", "Selection"));
3069 Вызывает SelectionSection.AddMenuEntry(FLevelEditorCommands::Get().AllowTranslucentSelection)
3070 Вызывает SelectionSection.AddMenuEntry(FLevelEditorCommands::Get().AllowGroupSelection)
3071 Вызывает SelectionSection.AddMenuEntry(FLevelEditorCommands::Get().StrictBoxSelect)
3072 Вызывает SelectionSection.AddMenuEntry(FLevelEditorCommands::Get().TransparentBoxSelect)
3073 Вызывает SelectionSection.AddMenuEntry(FLevelEditorCommands::Get().ShowSelectionSubcomponents)
3074 Вызывает SelectionSection.AddMenuEntry(FLevelEditorCommands::Get().EnableViewportHoverFeedback)
3078 Объявляет — FToolMenuEntry& MarqueeMode = SelectionSection.AddSubMenu( "StrictBoxSelect", // Overwrite the other setting LOCTEXT("MarqueeSelectionLabel", "Marquee Selection"), LOCTEXT("MarqueeSelectionTooltip", "Define how objects are selected by marquee selection"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Menu) { FProperty* Property = ULevelEditorViewportSettings::StaticClass()->FindPropertyByName( GET_MEMBER_NAME_CHECKED(ULevelEditorViewportSettings, MarqueeSelectionMode) ); if (!Property || !Property->IsA<FEnumProperty>()) { return; } FEnumProperty* EnumProperty = StaticCast<FEnumProperty*>(Property); UEnum* Enum = EnumProperty->GetEnum(); if (!Enum) { return; } TWeakObjectPtr<UEnum> WeakEnum = Enum; FToolMenuSection& Section = Menu->AddSection("Mode", LOCTEXT("MarqueeModeSection", "Mode")); const int32 MaxIndex = Enum->NumEnums() - (Enum->ContainsExistingMax() ? 1 : 0); for (int32 Index = 0; Index < MaxIndex; Index++) { Section.AddMenuEntry( NAME_None, Enum->GetDisplayNameTextByIndex(Index), Enum->GetToolTipTextByIndex(Index), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [WeakEnum, Index] { if (UEnum* Enum = WeakEnum.Get()) { ULevelEditorViewportSettings* Settings = GetMutableDefault<ULevelEditorViewportSettings>(); Settings->MarqueeSelectionMode = static_cast<EMarqueeSelectionMode>(Enum->GetValueByIndex(Index)); Settings->SaveConfig(); } } ), FCanExecuteAction(), FIsActionChecked::CreateLambda( [WeakEnum, Index] { if (UEnum* Enum = WeakEnum.Get()) { const ULevelEditorViewportSettings* Settings = GetDefault<ULevelEditorViewportSettings>(); return Settings->MarqueeSelectionMode == static_cast<EMarqueeSelectionMode>(Enum->GetValueByIndex(Index)); } return false; } ) ), EUserInterfaceActionType::RadioButton ); } } ) );
3148 Записывает в MarqueeMode.Icon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.StrictBoxSelect")
3149 Записывает в MarqueeMode.InsertPosition значение FToolMenuInsert("TransparentBoxSelect", EToolMenuInsertType::Before)
3150 Записывает в MarqueeMode.Visibility значение TAttribute<bool>::CreateLambda([]() { // ITF Drag Tools are automatically enabled by new TRS Gizmos return GLevelEditorModeTools().GetInteractiveToolsContext()->UsesViewportInteractions(); })
```

<a id="sym-1053981"></a>

## UE::LevelEditor::ExtendTransformSubmenu::__anon180724d76402

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 3084 · function

```
UE::LevelEditor::ExtendTransformSubmenu::__anon180724d76402(UToolMenu* Menu)
```

Лямбда AST · строки 3084–3144

```
3083 Захват лямбды — []
3085 Объявляет — FProperty* Property = ULevelEditorViewportSettings::StaticClass()->FindPropertyByName( GET_MEMBER_NAME_CHECKED(ULevelEditorViewportSettings, MarqueeSelectionMode) );
3088 Если (!Property || !Property->IsA<FEnumProperty>())
3090   Завершает вызов без значения
3093 Объявляет — FEnumProperty* EnumProperty = StaticCast<FEnumProperty*>(Property);
3094 Объявляет — UEnum* Enum = EnumProperty->GetEnum();
3095 Если (!Enum)
3097   Завершает вызов без значения
3100 Объявляет — TWeakObjectPtr<UEnum> WeakEnum = Enum;
3102 Объявляет — FToolMenuSection& Section = Menu->AddSection("Mode", LOCTEXT("MarqueeModeSection", "Mode"));
3104 Объявляет — const int32 MaxIndex = Enum->NumEnums() - (Enum->ContainsExistingMax() ? 1 : 0);
3105 Цикл — for (int32 Index = 0; Index < MaxIndex; Index++)
3107   Вызывает Section.AddMenuEntry( NAME_None, Enum->GetDisplayNameTextByIndex(Index), Enum->GetToolTipTextByIndex(Index), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda( [WeakEnum, Index] { if (UEnum* Enum = WeakEnum.Get()) { ULevelEditorViewportSettings* Settings = GetMutableDefault<ULevelEditorViewportSettings>(); Settings->MarqueeSelectionMode = static_cast<EMarqueeSelectionMode>(Enum->GetValueByIndex(Index)); Settings->SaveConfig(); } } ), FCanExecuteAction(), FIsActionChecked::CreateLambda( [WeakEnum, Index] { if (UEnum* Enum = WeakEnum.Get()) { const ULevelEditorViewportSettings* Settings = GetDefault<ULevelEditorViewportSettings>(); return Settings->MarqueeSelectionMode == static_cast<EMarqueeSelectionMode>(Enum->GetValueByIndex(Index)); } return false; } ) ), EUserInterfaceActionType::RadioButton )
```

<a id="sym-1053982"></a>

## UE::LevelEditor::ExtendTransformSubmenu::__anon180724d76402::__anon180724d76502

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 3115 · function

```
UE::LevelEditor::ExtendTransformSubmenu::__anon180724d76402::__anon180724d76502
```

Лямбда AST · строки 3115–3124

```
3114 Захват лямбды — [WeakEnum, Index]
3116 Если (UEnum* Enum = WeakEnum.Get())
3118   Объявляет — ULevelEditorViewportSettings* Settings = GetMutableDefault<ULevelEditorViewportSettings>();
3120   Записывает в Settings->MarqueeSelectionMode значение static_cast<EMarqueeSelectionMode>(Enum->GetValueByIndex(Index))
3122   Вызывает Settings->SaveConfig()
```

<a id="sym-1053983"></a>

## UE::LevelEditor::ExtendTransformSubmenu::__anon180724d76402::__anon180724d76602

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 3129 · function

```
UE::LevelEditor::ExtendTransformSubmenu::__anon180724d76402::__anon180724d76602
```

Лямбда AST · строки 3129–3138

```
3128 Захват лямбды — [WeakEnum, Index]
3130 Если (UEnum* Enum = WeakEnum.Get())
3132   Объявляет — const ULevelEditorViewportSettings* Settings = GetDefault<ULevelEditorViewportSettings>();
3134   Возвращает Settings->MarqueeSelectionMode == static_cast<EMarqueeSelectionMode>(Enum->GetValueByIndex(Index))
3137 Возвращает false
```

<a id="sym-1053984"></a>

## UE::LevelEditor::ExtendTransformSubmenu::__anon180724d76702

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 3151 · function

```
UE::LevelEditor::ExtendTransformSubmenu::__anon180724d76702()
```

Лямбда AST · строки 3151–3154

```
3150 Захват лямбды — []
3153 Возвращает GLevelEditorModeTools().GetInteractiveToolsContext()->UsesViewportInteractions()
```

<a id="sym-1053985"></a>

## UE::LevelEditor::ExtendSnappingSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 3159 · function

```
void UE::LevelEditor::ExtendSnappingSubmenu(FName InSnappingSubmenuName)
```

AST · строки 3159–3174

```
3161 Если (UToolMenu* const Submenu = UToolMenus::Get()->ExtendMenu(InSnappingSubmenuName))
3163   Объявляет — FToolMenuSection& SnappingSection = Submenu->FindOrAddSection("Snapping");
3166   Вызывает SnappingSection.AddEntry(UE::LevelEditor::Private::CreateActorSnapCheckboxMenu())
3169   Вызывает SnappingSection.AddMenuEntry(FLevelEditorCommands::Get().ToggleSocketSnapping)
3172   Вызывает SnappingSection.AddMenuEntry(FLevelEditorCommands::Get().EnableVertexSnap)
```

<a id="sym-1053986"></a>

## UE::LevelEditor::CreateToolbarCameraSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 3176 · function

```
FToolMenuEntry UE::LevelEditor::CreateToolbarCameraSubmenu()
```

AST · строки 3176–3220

```
3178 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitDynamicEntry( "DynamicCameraOptions", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InDynamicSection) -> void { if (ULevelViewportContext* const LevelViewportContext = InDynamicSection.FindContext<ULevelViewportContext>()) { const TAttribute<FText> Label = TAttribute<FText>::CreateLambda( [LevelViewportWeak = LevelViewportContext->LevelViewport]() { return UE::LevelEditor::Private::GetCameraSubmenuLabelFromLevelViewport(LevelViewportWeak); } ); const TAttribute<FSlateIcon> Icon = TAttribute<FSlateIcon>::CreateLambda( [LevelViewportWeak = LevelViewportContext->LevelViewport]() { return UE::LevelEditor::Private::GetCameraSubmenuIconFromLevelViewport(LevelViewportWeak); } ); FToolMenuEntry& Entry = InDynamicSection.AddSubMenu( "Camera", Label, LOCTEXT("CameraSubmenuTooltip", "Camera options"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { UnrealEd::PopulateCameraMenu(Submenu, UnrealEd::FViewportCameraMenuOptions().ShowLensControls()); } ), false, Icon ); Entry.ToolBarData.ResizeParams.ClippingPriority = 800; } } ) );
3219 Возвращает Entry
```

<a id="sym-1053987"></a>

## UE::LevelEditor::CreateToolbarCameraSubmenu::__anon180724d76802

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 3182 · function

```
void UE::LevelEditor::CreateToolbarCameraSubmenu::__anon180724d76802(FToolMenuSection& InDynamicSection)
```

Лямбда AST · строки 3182–3215

```
3181 Захват лямбды — []
3183 Если (ULevelViewportContext* const LevelViewportContext = InDynamicSection.FindContext<ULevelViewportContext>())
3186   Объявляет — const TAttribute<FText> Label = TAttribute<FText>::CreateLambda( [LevelViewportWeak = LevelViewportContext->LevelViewport]() { return UE::LevelEditor::Private::GetCameraSubmenuLabelFromLevelViewport(LevelViewportWeak); } );
3193   Объявляет — const TAttribute<FSlateIcon> Icon = TAttribute<FSlateIcon>::CreateLambda( [LevelViewportWeak = LevelViewportContext->LevelViewport]() { return UE::LevelEditor::Private::GetCameraSubmenuIconFromLevelViewport(LevelViewportWeak); } );
3200   Объявляет — FToolMenuEntry& Entry = InDynamicSection.AddSubMenu( "Camera", Label, LOCTEXT("CameraSubmenuTooltip", "Camera options"), FNewToolMenuDelegate::CreateLambda( [](UToolMenu* Submenu) -> void { UnrealEd::PopulateCameraMenu(Submenu, UnrealEd::FViewportCameraMenuOptions().ShowLensControls()); } ), false, Icon );
3213   Записывает в Entry.ToolBarData.ResizeParams.ClippingPriority значение 800
```

<a id="sym-1053988"></a>

## UE::LevelEditor::CreateToolbarCameraSubmenu::__anon180724d76802::__anon180724d76902

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 3188 · function

```
UE::LevelEditor::CreateToolbarCameraSubmenu::__anon180724d76802::__anon180724d76902()
```

Лямбда AST · строки 3188–3190

```
3187 Захват лямбды — [LevelViewportWeak = LevelViewportContext->LevelViewport]
3189 Возвращает UE::LevelEditor::Private::GetCameraSubmenuLabelFromLevelViewport(LevelViewportWeak)
```

<a id="sym-1053989"></a>

## UE::LevelEditor::CreateToolbarCameraSubmenu::__anon180724d76802::__anon180724d76a02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 3195 · function

```
UE::LevelEditor::CreateToolbarCameraSubmenu::__anon180724d76802::__anon180724d76a02()
```

Лямбда AST · строки 3195–3197

```
3194 Захват лямбды — [LevelViewportWeak = LevelViewportContext->LevelViewport]
3196 Возвращает UE::LevelEditor::Private::GetCameraSubmenuIconFromLevelViewport(LevelViewportWeak)
```

<a id="sym-1053990"></a>

## UE::LevelEditor::CreateToolbarCameraSubmenu::__anon180724d76802::__anon180724d76b02

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.cpp, строка 3206 · function

```
void UE::LevelEditor::CreateToolbarCameraSubmenu::__anon180724d76802::__anon180724d76b02(UToolMenu* Submenu)
```

Лямбда AST · строки 3206–3208

```
3205 Захват лямбды — []
3207 Вызывает UnrealEd::PopulateCameraMenu(Submenu, UnrealEd::FViewportCameraMenuOptions().ShowLensControls())
```

<a id="sym-1053991"></a>

## UE::LevelEditor::CreateCameraSpawnMenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.h, строка 17 · prototype

```
void UE::LevelEditor::CreateCameraSpawnMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053964)

<a id="sym-1053992"></a>

## UE::LevelEditor::CreateBookmarksMenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.h, строка 18 · prototype

```
void UE::LevelEditor::CreateBookmarksMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053965)

<a id="sym-1053993"></a>

## UE::LevelEditor::AddCameraActorSelectSection

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.h, строка 19 · prototype

```
void UE::LevelEditor::AddCameraActorSelectSection(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053974)

<a id="sym-1053994"></a>

## UE::LevelEditor::CreateFOVMenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.h, строка 21 · prototype

```
FToolMenuEntry UE::LevelEditor::CreateFOVMenu(TWeakPtr<SLevelViewport> InLevelViewportWeak)
```

Реализация для этой записи пока не установлена.

<a id="sym-1053995"></a>

## UE::LevelEditor::CreateFarViewPlaneMenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.h, строка 22 · prototype

```
FToolMenuEntry UE::LevelEditor::CreateFarViewPlaneMenu(TWeakPtr<SLevelViewport> InLevelViewportWeak)
```

Реализация для этой записи пока не установлена.

<a id="sym-1053996"></a>

## UE::LevelEditor::CreateCameraSpeedSlider

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.h, строка 23 · prototype

```
FToolMenuEntry UE::LevelEditor::CreateCameraSpeedSlider(TWeakPtr<SLevelViewport> InLevelViewportWeak)
```

Реализация для этой записи пока не установлена.

<a id="sym-1053997"></a>

## UE::LevelEditor::CreateCameraSpeedScalarSlider

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.h, строка 24 · prototype

```
FToolMenuEntry UE::LevelEditor::CreateCameraSpeedScalarSlider(TWeakPtr<SLevelViewport> InLevelViewportWeak)
```

Реализация для этой записи пока не установлена.

<a id="sym-1053998"></a>

## UE::LevelEditor::CreateToolbarCameraSubmenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.h, строка 25 · prototype

```
FToolMenuEntry UE::LevelEditor::CreateToolbarCameraSubmenu()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053986)

<a id="sym-1053999"></a>

## UE::LevelEditor::GetViewModesLegacyExtenders

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.h, строка 27 · prototype

```
TSharedPtr<FExtender> UE::LevelEditor::GetViewModesLegacyExtenders()
```

[Разбор связанной реализации](symbols-1054.md#sym-1053889)

<a id="sym-1054000"></a>

## UE::LevelEditor::PopulateViewModesMenu

Source/Editor/LevelEditor/Private/ViewportToolbar/LevelEditorSubmenus.h, строка 28 · prototype

```
void UE::LevelEditor::PopulateViewModesMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1054.md#sym-1053890)

