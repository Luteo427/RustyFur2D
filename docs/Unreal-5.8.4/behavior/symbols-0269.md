# Записи 268001–269000

[По модулям](README.md) · [Предыдущий том](symbols-0268.md) · [Следующий том](symbols-0270.md)

<a id="sym-268001"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::DeactivateSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Submodes.cpp, строка 231 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::DeactivateSubmode()
```

AST · строки 231–253

```
233 Объявляет — UEdMode* EdMode = OwningEditorMode.Get();
234 Если (IsInActiveTool() && EdMode)
236   Объявляет — EToolShutdownType ShutdownType = EToolShutdownType::Accept;
237   Если (UInteractiveToolManager* ToolManager = EdMode->GetToolManager())
239     Объявляет — UInteractiveTool* ActiveLeftTool = ToolManager->GetActiveTool(EToolSide::Left);
240     Если (IInteractiveToolShutdownQueryAPI* ShutdownQueryAPI = Cast<IInteractiveToolShutdownQueryAPI>(ActiveLeftTool))
242       Записывает в ShutdownType значение ShutdownQueryAPI->GetPreferredShutdownType(EToolShutdownReason::SwitchTool, ShutdownType)
244     Вызывает ToolManager->DeactivateTool(EToolSide::Left, ShutdownType)
248 Если (ActiveSubmode)
250   Вызывает ActiveSubmode->Deactivate()
251   Записывает в ActiveSubmode значение nullptr
```

<a id="sym-268002"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::GetQuickSettingsOverlayPosition

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Submodes.cpp, строка 255 · function

```
FToolWidget_DragBoxPosition UE::MeshTerrain::FMeshTerrainModeToolkit::GetQuickSettingsOverlayPosition() const
```

AST · строки 255–269

```
257 Объявляет — FToolWidget_DragBoxPosition OverlayPosition { FVector2f(0.0f, 16.0f), HAlign_Center, VAlign_Bottom, };
263 Объявляет — UMeshTerrainModeCustomizationSettings* CustomizationSettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
264 Если (CustomizationSettings->QuickSettingsOverlayPosition != FToolWidget_DragBoxPosition())
266   Записывает в OverlayPosition значение CustomizationSettings->QuickSettingsOverlayPosition
268 Возвращает OverlayPosition
```

<a id="sym-268003"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeQuickSettingsOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Submodes.cpp, строка 271 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::MakeQuickSettingsOverlayWidget()
```

AST · строки 271–305

```
273 Объявляет — FToolWidget_DragBoxPosition OverlayPosition = GetQuickSettingsOverlayPosition();
274 Операция — SAssignNew(QuickSettingsOverlayWidget, UE::ToolWidgets::SDraggableBoxOverlay) .HAlign(OverlayPosition.HAlign) .VAlign(OverlayPosition.VAlign) .Draggable(true) .DragOverridesCenterAlignment(true) .OnUserDraggedToNewPosition_Lambda([this]() { UMeshTerrainModeCustomizationSettings* CustomizationSettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>(); CustomizationSettings->QuickSettingsOverlayPosition = QuickSettingsOverlayWidget->GetDragBoxPosition(); CustomizationSettings->SaveConfig(); }) .InitialAlignmentOffset(OverlayPosition.RelativeOffset) .Cursor(EMouseCursor::Default) .Visibility(EVisibility::SelfHitTestInvisible) .Content() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.DropShadow")) .Padding(FMargin(0.0f, 0.0f, 0.0f, 4.0f)) .HAlign(HAlign_Center) .VAlign(VAlign_Top) [ SNew(SBorder) .Padding(6.f) .BorderImage( FMeshTerrainModeStyle::Get()->GetBrush("MeshTerrainMode.SubmodePaletteDarkerBrush")) [ SAssignNew(QuickSettingsWidget, SModelingQuickSettingsWidget) .ToolShutdownButtons(MakeToolShutdownButtons()) ] ] ]
```

<a id="sym-268004"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::MakeQuickSettingsOverlayWidget::__anon417ade280502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Submodes.cpp, строка 280 · function

```
UE::MeshTerrain::FMeshTerrainModeToolkit::MakeQuickSettingsOverlayWidget::__anon417ade280502()
```

Лямбда AST · строки 280–284

```
279 Захват лямбды — [this]
281 Объявляет — UMeshTerrainModeCustomizationSettings* CustomizationSettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
282 Записывает в CustomizationSettings->QuickSettingsOverlayPosition значение QuickSettingsOverlayWidget->GetDragBoxPosition()
283 Вызывает CustomizationSettings->SaveConfig()
```

<a id="sym-268005"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::RebuildQuickSettingsWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Submodes.cpp, строка 307 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::RebuildQuickSettingsWidget(UInteractiveTool * Tool) const
```

AST · строки 307–332

```
310 Если (QuickSettingsWidget.IsValid())
312   Вызывает QuickSettingsWidget->SetDetailsView(ModeDetailsView)
314   Если (!Tool)
316     Записывает в Tool значение GetScriptableEditorMode()->GetToolManager(EToolsContextScope::EdMode)->GetActiveTool(EToolSide::Left)
318   Вызывает ensure(Tool)
319   Вызывает QuickSettingsWidget->SetActiveTool(Tool)
323 Если (QuickSettingsOverlayWidget.IsValid())
325   Вызывает UpdateQuickSettingsOverlayWidget()
326   Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(QuickSettingsOverlayWidget.ToSharedRef())
327   Если (bShowQuickSettingsOverlayWidget)
329     Вызывает GetToolkitHost()->AddViewportOverlayWidget(QuickSettingsOverlayWidget.ToSharedRef())
```

<a id="sym-268006"></a>

## UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateQuickSettingsOverlayWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/MeshTerrainModeToolkit_Submodes.cpp, строка 334 · function

```
void UE::MeshTerrain::FMeshTerrainModeToolkit::UpdateQuickSettingsOverlayWidget() const
```

AST · строки 334–341

```
336 Если (QuickSettingsOverlayWidget.IsValid())
338   Объявляет — const FToolWidget_DragBoxPosition OverlayPosition = GetQuickSettingsOverlayPosition();
339   Вызывает QuickSettingsOverlayWidget->SetDragBoxPosition(OverlayPosition)
```

<a id="sym-268007"></a>

## FCreateSubmode::FCreateSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/CreateSubmode.cpp, строка 12 · function

```
FCreateSubmode::FCreateSubmode(const TSharedPtr<FModeToolkit> & InToolkit)
```

AST · строки 12–31

```
13 Инициализирует — : FSubmode(InToolkit)
15 Объявляет — FMeshTerrainModeToolkit* ModeToolkit = static_cast<FMeshTerrainModeToolkit*>(Toolkit.Pin().Get());
16 Объявляет — bool bShowExperimentalTools = ModeToolkit ? ModeToolkit->ExperimentalToolsEnabled() : false;
18 Объявляет — const FMeshTerrainModeManagerCommands& Commands = FMeshTerrainModeManagerCommands::Get();
19 Объявляет — TArray<TSharedPtr<FUICommandInfo>> CreateCommands = { Commands.BeginCreateMegaMeshRectangleTool, Commands.BeginHeightmapImport, Commands.BeginDrawSplineTool };
25 Если (bShowExperimentalTools)
27   Вызывает CreateCommands.Add(Commands.BeginPatternTool)
29 Вызывает ToolPalettes.Emplace(LOCTEXT("CreatePaletteLabel", "Create"), CreateCommands)
30 Записывает в EnterSubmodeAction значение GetStaticEnterSubmodeAction()
```

<a id="sym-268008"></a>

## FCreateSubmode::GetName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/CreateSubmode.cpp, строка 33 · function

```
FName FCreateSubmode::GetName() const
```

Возвращает результат GetStaticName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает GetStaticName()
```

<a id="sym-268009"></a>

## FCreateSubmode::Activate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/CreateSubmode.cpp, строка 38 · function

```
void FCreateSubmode::Activate()
```

AST · строки 38–46

```
40 Если (FMeshTerrainModeToolkit* ModeToolkit = static_cast<FMeshTerrainModeToolkit*>(Toolkit.Pin().Get()))
42   Вызывает ModeToolkit->ShowDetailsOverlayWidget(true)
43   Вызывает ModeToolkit->ShowQuickSettingsOverlayWidget(false)
44   Вызывает ModeToolkit->ShowNumericalUIOverlayWidget(false)
```

<a id="sym-268010"></a>

## FCreateSubmode::Deactivate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/CreateSubmode.cpp, строка 48 · function

```
void FCreateSubmode::Deactivate()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-268011"></a>

## FCreateSubmode::GetStaticName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/CreateSubmode.cpp, строка 52 · function

```
FName FCreateSubmode::GetStaticName()
```

AST · строки 52–55

```
54 Возвращает GetStaticEnterSubmodeAction()->GetCommandName()
```

<a id="sym-268012"></a>

## FCreateSubmode::GetStaticEnterSubmodeAction

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/CreateSubmode.cpp, строка 57 · function

```
TSharedPtr<FUICommandInfo> FCreateSubmode::GetStaticEnterSubmodeAction()
```

AST · строки 57–61

```
59 Объявляет — const FMeshTerrainModeManagerCommands& Commands = FMeshTerrainModeManagerCommands::Get();
60 Возвращает Commands.EnterCreateSubmode
```

<a id="sym-268013"></a>

## UE::MeshTerrain::FCreateSubmode::FCreateSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/CreateSubmode.h, строка 13 · prototype

```
UE::MeshTerrain::FCreateSubmode::FCreateSubmode(const TSharedPtr<FModeToolkit> & InToolkit)
```

[Разбор связанной реализации](symbols-0269.md#sym-268007)

<a id="sym-268014"></a>

## UE::MeshTerrain::FCreateSubmode::~FCreateSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/CreateSubmode.h, строка 14 · prototype

```
UE::MeshTerrain::FCreateSubmode::~FCreateSubmode()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-268015"></a>

## UE::MeshTerrain::FCreateSubmode::GetName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/CreateSubmode.h, строка 17 · prototype

```
FName UE::MeshTerrain::FCreateSubmode::GetName() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268008)

Комментарий исходника

```
FSubmode
```

<a id="sym-268016"></a>

## UE::MeshTerrain::FCreateSubmode::Activate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/CreateSubmode.h, строка 18 · prototype

```
void UE::MeshTerrain::FCreateSubmode::Activate()
```

[Разбор связанной реализации](symbols-0269.md#sym-268009)

<a id="sym-268017"></a>

## UE::MeshTerrain::FCreateSubmode::Deactivate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/CreateSubmode.h, строка 19 · prototype

```
void UE::MeshTerrain::FCreateSubmode::Deactivate()
```

[Разбор связанной реализации](symbols-0269.md#sym-268010)

<a id="sym-268018"></a>

## UE::MeshTerrain::FCreateSubmode::GetStaticName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/CreateSubmode.h, строка 21 · prototype

```
FName UE::MeshTerrain::FCreateSubmode::GetStaticName()
```

[Разбор связанной реализации](symbols-0269.md#sym-268011)

<a id="sym-268019"></a>

## UE::MeshTerrain::FCreateSubmode::GetStaticEnterSubmodeAction

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/CreateSubmode.h, строка 22 · prototype

```
TSharedPtr<FUICommandInfo> UE::MeshTerrain::FCreateSubmode::GetStaticEnterSubmodeAction()
```

[Разбор связанной реализации](symbols-0269.md#sym-268012)

<a id="sym-268020"></a>

## FEditSubmode::FEditSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/EditSubmode.cpp, строка 12 · function

```
FEditSubmode::FEditSubmode(const TSharedPtr<FModeToolkit> & InToolkit)
```

AST · строки 12–42

```
13 Инициализирует — : FSubmode(InToolkit)
15 Объявляет — const FMeshTerrainModeToolkit* const ModeToolkit = static_cast<FMeshTerrainModeToolkit*>(Toolkit.Pin().Get());
16 Объявляет — const bool bShowExperimentalTools = ModeToolkit ? ModeToolkit->ExperimentalToolsEnabled() : false;
18 Объявляет — const FMeshTerrainModeManagerCommands& Commands = FMeshTerrainModeManagerCommands::Get();
19 Объявляет — const TArray<TSharedPtr<FUICommandInfo>> EditCommands = { Commands.BeginConvertMegaMeshTool, Commands.BeginExpandMegaMeshTool, Commands.BeginSplitMegaMeshTool, Commands.BeginStitchMegaMeshTool, Commands.BeginMergeMegaMeshTool, Commands.BeginResectionMeshTool };
28 Объявляет — TArray<TSharedPtr<FUICommandInfo>> GeneralCommands = { Commands.BeginEditPivotTool, Commands.BeginBakeTransformTool, Commands.BeginAttributeEditorTool, Commands.BeginMeshInspectorTool };
35 Если (bShowExperimentalTools)
37   Вызывает GeneralCommands.Insert(Commands.BeginDuplicateMeshesTool, 0)
39 Вызывает ToolPalettes.Emplace(LOCTEXT("EditPaletteLabel", "Edit"), EditCommands)
40 Вызывает ToolPalettes.Emplace(LOCTEXT("GeneralPaletteLabel", "General"), GeneralCommands)
41 Записывает в EnterSubmodeAction значение GetStaticEnterSubmodeAction()
```

<a id="sym-268021"></a>

## FEditSubmode::GetName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/EditSubmode.cpp, строка 44 · function

```
FName FEditSubmode::GetName() const
```

Возвращает результат GetStaticName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает GetStaticName()
```

<a id="sym-268022"></a>

## FEditSubmode::Activate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/EditSubmode.cpp, строка 49 · function

```
void FEditSubmode::Activate()
```

AST · строки 49–57

```
51 Если (FMeshTerrainModeToolkit* ModeToolkit = static_cast<FMeshTerrainModeToolkit*>(Toolkit.Pin().Get()))
53   Вызывает ModeToolkit->ShowDetailsOverlayWidget(true)
54   Вызывает ModeToolkit->ShowQuickSettingsOverlayWidget(false)
55   Вызывает ModeToolkit->ShowNumericalUIOverlayWidget(false)
```

<a id="sym-268023"></a>

## FEditSubmode::Deactivate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/EditSubmode.cpp, строка 59 · function

```
void FEditSubmode::Deactivate()
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-268024"></a>

## FEditSubmode::GetStaticName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/EditSubmode.cpp, строка 63 · function

```
FName FEditSubmode::GetStaticName()
```

AST · строки 63–66

```
65 Возвращает GetStaticEnterSubmodeAction()->GetCommandName()
```

<a id="sym-268025"></a>

## FEditSubmode::GetStaticEnterSubmodeAction

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/EditSubmode.cpp, строка 68 · function

```
TSharedPtr<FUICommandInfo> FEditSubmode::GetStaticEnterSubmodeAction()
```

AST · строки 68–72

```
70 Объявляет — const FMeshTerrainModeManagerCommands& Commands = FMeshTerrainModeManagerCommands::Get();
71 Возвращает Commands.EnterEditSubmode
```

<a id="sym-268026"></a>

## UE::MeshTerrain::FEditSubmode::FEditSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/EditSubmode.h, строка 13 · prototype

```
UE::MeshTerrain::FEditSubmode::FEditSubmode(const TSharedPtr<FModeToolkit> & InToolkit)
```

[Разбор связанной реализации](symbols-0269.md#sym-268020)

<a id="sym-268027"></a>

## UE::MeshTerrain::FEditSubmode::~FEditSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/EditSubmode.h, строка 14 · prototype

```
UE::MeshTerrain::FEditSubmode::~FEditSubmode()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-268028"></a>

## UE::MeshTerrain::FEditSubmode::GetName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/EditSubmode.h, строка 17 · prototype

```
FName UE::MeshTerrain::FEditSubmode::GetName() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268021)

Комментарий исходника

```
FSubmode
```

<a id="sym-268029"></a>

## UE::MeshTerrain::FEditSubmode::Activate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/EditSubmode.h, строка 18 · prototype

```
void UE::MeshTerrain::FEditSubmode::Activate()
```

[Разбор связанной реализации](symbols-0269.md#sym-268022)

<a id="sym-268030"></a>

## UE::MeshTerrain::FEditSubmode::Deactivate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/EditSubmode.h, строка 19 · prototype

```
void UE::MeshTerrain::FEditSubmode::Deactivate()
```

[Разбор связанной реализации](symbols-0269.md#sym-268023)

<a id="sym-268031"></a>

## UE::MeshTerrain::FEditSubmode::GetStaticName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/EditSubmode.h, строка 21 · prototype

```
FName UE::MeshTerrain::FEditSubmode::GetStaticName()
```

[Разбор связанной реализации](symbols-0269.md#sym-268024)

<a id="sym-268032"></a>

## UE::MeshTerrain::FEditSubmode::GetStaticEnterSubmodeAction

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/EditSubmode.h, строка 22 · prototype

```
TSharedPtr<FUICommandInfo> UE::MeshTerrain::FEditSubmode::GetStaticEnterSubmodeAction()
```

[Разбор связанной реализации](symbols-0269.md#sym-268025)

<a id="sym-268033"></a>

## FModifiersSubmode::FModifiersSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ModifiersSubmode.cpp, строка 28 · function

```
FModifiersSubmode::FModifiersSubmode(const TSharedPtr<FModeToolkit> & InToolkit)
```

AST · строки 28–74

```
29 Инициализирует — : FSubmode(InToolkit)
31 Объявляет — const FMeshTerrainModeToolkit* const ModeToolkit = static_cast<FMeshTerrainModeToolkit*>(Toolkit.Pin().Get());
32 Объявляет — const bool bShowExperimentalTools = ModeToolkit ? ModeToolkit->ExperimentalToolsEnabled() : false;
34 Записывает в EnterSubmodeAction значение GetStaticEnterSubmodeAction()
36 Объявляет — auto CreatePlaceableItem = [](UClass* ModifierType, const FText& DisplayName) { TSharedPtr<FPlaceableItem> Item = MakeShared<FPlaceableItem>(MeshPartition::UModifierActorFactory::StaticClass(), FAssetData(ModifierType)); Item->DisplayName = DisplayName; return Item; };
43 Объявляет — TArray<TSharedPtr<FPlaceableItem>> DisplacePlaceables = { CreatePlaceableItem(MeshPartition::UMeshProjectModifier::StaticClass(), LOCTEXT("MeshProjectModifier", "Mesh")), CreatePlaceableItem(MeshPartition::UTexturePatchModifier::StaticClass(), LOCTEXT("TexturePatchModifier", "Texture")), CreatePlaceableItem(MeshPartition::USplineModifier::StaticClass(), LOCTEXT("SplineModifier", "Spline")), CreatePlaceableItem(MeshPartition::UProjectMeshLayersModifier::StaticClass(), LOCTEXT("SculptLayersModifier", "Brush")), };
50 Если (bShowExperimentalTools)
52   Вызывает DisplacePlaceables.Add(CreatePlaceableItem(MeshPartition::ULatticeModifier::StaticClass(), LOCTEXT("LatticeModifier", "Lattice")))
54 Вызывает DisplacePlaceables.Add(CreatePlaceableItem(MeshPartition::UNoiseModifier::StaticClass(), LOCTEXT("NoiseModifier", "Noise")))
55 Если (bShowExperimentalTools)
57   Вызывает DisplacePlaceables.Add(CreatePlaceableItem(MeshPartition::UPatchModifier::StaticClass(), LOCTEXT("PatchModifier", "Patch")))
60 Вызывает ModifierPlaceables.Add( { LOCTEXT("DisplaceSectionLabel", "Displace"), MoveTemp(DisplacePlaceables) })
65 Вызывает ModifierPlaceables.Add( { LOCTEXT("OtherSectionLabel", "Other"), { CreatePlaceableItem(MeshPartition::UBooleanModifier::StaticClass(), LOCTEXT("BooleanModifier", "Boolean")), CreatePlaceableItem(MeshPartition::URemeshModifier::StaticClass(), LOCTEXT("RemeshModifier", "Remesh")), CreatePlaceableItem(MeshPartition::USplineRemeshModifier::StaticClass(), LOCTEXT("SplineRemeshModifier", "Spline Remesh")), } })
```

<a id="sym-268034"></a>

## FModifiersSubmode::FModifiersSubmode::__anon61d003bc0102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ModifiersSubmode.cpp, строка 37 · function

```
FModifiersSubmode::FModifiersSubmode::__anon61d003bc0102(UClass* ModifierType, const FText& DisplayName)
```

Лямбда AST · строки 37–41

```
36 Захват лямбды — []
38 Объявляет — TSharedPtr<FPlaceableItem> Item = MakeShared<FPlaceableItem>(MeshPartition::UModifierActorFactory::StaticClass(), FAssetData(ModifierType));
39 Записывает в Item->DisplayName значение DisplayName
40 Возвращает Item
```

<a id="sym-268035"></a>

## FModifiersSubmode::GetName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ModifiersSubmode.cpp, строка 76 · function

```
FName FModifiersSubmode::GetName() const
```

Возвращает результат GetStaticName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает GetStaticName()
```

<a id="sym-268036"></a>

## FModifiersSubmode::Activate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ModifiersSubmode.cpp, строка 81 · function

```
void FModifiersSubmode::Activate()
```

AST · строки 81–89

```
83 Если (FMeshTerrainModeToolkit* ModeToolkit = static_cast<FMeshTerrainModeToolkit*>(Toolkit.Pin().Get()))
85   Вызывает ModeToolkit->ShowDetailsOverlayWidget(false)
86   Вызывает ModeToolkit->ShowQuickSettingsOverlayWidget(false)
87   Вызывает ModeToolkit->ShowNumericalUIOverlayWidget(false)
```

<a id="sym-268037"></a>

## FModifiersSubmode::Deactivate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ModifiersSubmode.cpp, строка 91 · function

```
void FModifiersSubmode::Deactivate()
```

AST · строки 91–93

```
92 Пустое тело функции.
```

<a id="sym-268038"></a>

## FModifiersSubmode::GetStaticName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ModifiersSubmode.cpp, строка 95 · function

```
FName FModifiersSubmode::GetStaticName()
```

AST · строки 95–98

```
97 Возвращает GetStaticEnterSubmodeAction()->GetCommandName()
```

<a id="sym-268039"></a>

## FModifiersSubmode::GetStaticEnterSubmodeAction

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ModifiersSubmode.cpp, строка 100 · function

```
TSharedPtr<FUICommandInfo> FModifiersSubmode::GetStaticEnterSubmodeAction()
```

AST · строки 100–104

```
102 Объявляет — const FMeshTerrainModeManagerCommands& Commands = FMeshTerrainModeManagerCommands::Get();
103 Возвращает Commands.EnterModifiersSubmode
```

<a id="sym-268040"></a>

## FModifiersSubmode::GetToolPaletteHeader

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ModifiersSubmode.cpp, строка 106 · function

```
TSharedPtr<SWidget> FModifiersSubmode::GetToolPaletteHeader()
```

AST · строки 106–146

```
108 Объявляет — auto CreatePlaceableItemWidget = [](const TSharedPtr<FPlaceableItem>& InItem) { TSharedRef<SPlaceableItemEntry> Entry = SNew(SPlaceableItemEntry, InItem.ToSharedRef()) .IconSize(FVector2D(20.0, 20.0)) .Font(FMeshTerrainModeStyle::Get()->GetFontStyle("ToolPanel.Font")) .Clipping( EWidgetClipping::ClipToBounds ); return Entry; };
117 Объявляет — int GroupCount = 0;
118 Объявляет — SVerticalBox::FArguments HeaderArgs;
119 Перебор — for (const FPlaceableGroup& Group : ModifierPlaceables)
121   Если (GroupCount > 0)
123     Операция — HeaderArgs + SVerticalBox::Slot() .Padding(2.0f, 4.0f) .AutoHeight() [ SNew(SSeparator) .SeparatorImage(FMeshTerrainModeStyle::Get()->GetBrush("ToolPanel.SeparatorBrush")) .Thickness(1.0f) ]
133   Перебор — for (const TSharedPtr<FPlaceableItem>& Item : Group.Placeables)
135     Операция — HeaderArgs + SVerticalBox::Slot() .Padding(4.0f, 2.0f) .AutoHeight() [ CreatePlaceableItemWidget(Item) ]
143   Операция — ++GroupCount
145 Возвращает SArgumentNew(HeaderArgs, SVerticalBox)
```

<a id="sym-268041"></a>

## FModifiersSubmode::GetToolPaletteHeader::__anon61d003bc0202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ModifiersSubmode.cpp, строка 109 · function

```
FModifiersSubmode::GetToolPaletteHeader::__anon61d003bc0202(const TSharedPtr<FPlaceableItem>& InItem)
```

Лямбда AST · строки 109–115

```
108 Захват лямбды — []
110 Объявляет — TSharedRef<SPlaceableItemEntry> Entry = SNew(SPlaceableItemEntry, InItem.ToSharedRef()) .IconSize(FVector2D(20.0, 20.0)) .Font(FMeshTerrainModeStyle::Get()->GetFontStyle("ToolPanel.Font")) .Clipping( EWidgetClipping::ClipToBounds );
114 Возвращает Entry
```

<a id="sym-268042"></a>

## UE::MeshTerrain::FModifiersSubmode::FModifiersSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ModifiersSubmode.h, строка 15 · prototype

```
UE::MeshTerrain::FModifiersSubmode::FModifiersSubmode(const TSharedPtr<FModeToolkit> & InToolkit)
```

[Разбор связанной реализации](symbols-0269.md#sym-268033)

<a id="sym-268043"></a>

## UE::MeshTerrain::FModifiersSubmode::~FModifiersSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ModifiersSubmode.h, строка 16 · prototype

```
UE::MeshTerrain::FModifiersSubmode::~FModifiersSubmode()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-268044"></a>

## UE::MeshTerrain::FModifiersSubmode::GetName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ModifiersSubmode.h, строка 19 · prototype

```
FName UE::MeshTerrain::FModifiersSubmode::GetName() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268035)

Комментарий исходника

```
FSubmode
```

<a id="sym-268045"></a>

## UE::MeshTerrain::FModifiersSubmode::Activate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ModifiersSubmode.h, строка 20 · prototype

```
void UE::MeshTerrain::FModifiersSubmode::Activate()
```

[Разбор связанной реализации](symbols-0269.md#sym-268036)

<a id="sym-268046"></a>

## UE::MeshTerrain::FModifiersSubmode::Deactivate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ModifiersSubmode.h, строка 21 · prototype

```
void UE::MeshTerrain::FModifiersSubmode::Deactivate()
```

[Разбор связанной реализации](symbols-0269.md#sym-268037)

<a id="sym-268047"></a>

## UE::MeshTerrain::FModifiersSubmode::GetStaticName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ModifiersSubmode.h, строка 23 · prototype

```
FName UE::MeshTerrain::FModifiersSubmode::GetStaticName()
```

[Разбор связанной реализации](symbols-0269.md#sym-268038)

<a id="sym-268048"></a>

## UE::MeshTerrain::FModifiersSubmode::GetStaticEnterSubmodeAction

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ModifiersSubmode.h, строка 24 · prototype

```
TSharedPtr<FUICommandInfo> UE::MeshTerrain::FModifiersSubmode::GetStaticEnterSubmodeAction()
```

[Разбор связанной реализации](symbols-0269.md#sym-268039)

<a id="sym-268049"></a>

## UE::MeshTerrain::FModifiersSubmode::GetToolPaletteHeader

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ModifiersSubmode.h, строка 26 · prototype

```
TSharedPtr<SWidget> UE::MeshTerrain::FModifiersSubmode::GetToolPaletteHeader()
```

[Разбор связанной реализации](symbols-0269.md#sym-268040)

<a id="sym-268050"></a>

## FPaintSubmode::FPaintSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/PaintSubmode.cpp, строка 13 · function

```
FPaintSubmode::FPaintSubmode(const TSharedPtr<FModeToolkit> & InToolkit)
```

AST · строки 13–29

```
14 Инициализирует — : FSubmode(InToolkit)
16 Объявляет — const FMeshTerrainModeManagerCommands& Commands = FMeshTerrainModeManagerCommands::Get();
17 Объявляет — const TArray<TSharedPtr<FUICommandInfo>> PaintCommands = { Commands.BeginMeshAttributePaintTool, Commands.BeginMeshVertexPaintTool, };
22 Объявляет — const TArray<TSharedPtr<FUICommandInfo>> AttrCommands = { Commands.BeginAttributeEditorTool, };
26 Вызывает ToolPalettes.Emplace(LOCTEXT("PaintPaletteLabel", "Paint"), PaintCommands)
27 Вызывает ToolPalettes.Emplace(LOCTEXT("AttrPaletteLabel", "Attributes"), AttrCommands)
28 Записывает в EnterSubmodeAction значение GetStaticEnterSubmodeAction()
```

<a id="sym-268051"></a>

## FPaintSubmode::GetName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/PaintSubmode.cpp, строка 31 · function

```
FName FPaintSubmode::GetName() const
```

Возвращает результат GetStaticName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает GetStaticName()
```

<a id="sym-268052"></a>

## FPaintSubmode::Activate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/PaintSubmode.cpp, строка 36 · function

```
void FPaintSubmode::Activate()
```

AST · строки 36–44

```
38 Если (FMeshTerrainModeToolkit* ModeToolkit = static_cast<FMeshTerrainModeToolkit*>(Toolkit.Pin().Get()))
40   Вызывает ModeToolkit->ShowDetailsOverlayWidget(true)
41   Вызывает ModeToolkit->ShowQuickSettingsOverlayWidget(false)
42   Вызывает ModeToolkit->ShowNumericalUIOverlayWidget(false)
```

<a id="sym-268053"></a>

## FPaintSubmode::Deactivate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/PaintSubmode.cpp, строка 46 · function

```
void FPaintSubmode::Deactivate()
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-268054"></a>

## UE::MeshTerrain::FPaintSubmode::OnToolStarted

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/PaintSubmode.cpp, строка 50 · function

```
void UE::MeshTerrain::FPaintSubmode::OnToolStarted(UInteractiveTool * Tool)
```

Границы Ctags · строки 50–61

```
52 Вызывает FSubmode::OnToolStarted(Tool)
54 Если (FMeshTerrainModeToolkit* ModeToolkit = static_cast<FMeshTerrainModeToolkit*>(Toolkit.Pin().Get()))
57   Объявляет — bool bIsPaintTool = Cast<UE::MeshPartition::UAttributePaintTool>(Tool) != nullptr;
58   Вызывает ModeToolkit->ShowDetailsOverlayWidget(!bIsPaintTool)
59   Вызывает ModeToolkit->ShowQuickSettingsOverlayWidget(bIsPaintTool)
```

<a id="sym-268055"></a>

## FPaintSubmode::GetStaticName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/PaintSubmode.cpp, строка 63 · function

```
FName FPaintSubmode::GetStaticName()
```

AST · строки 63–66

```
65 Возвращает GetStaticEnterSubmodeAction()->GetCommandName()
```

<a id="sym-268056"></a>

## FPaintSubmode::GetStaticEnterSubmodeAction

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/PaintSubmode.cpp, строка 68 · function

```
TSharedPtr<FUICommandInfo> FPaintSubmode::GetStaticEnterSubmodeAction()
```

AST · строки 68–72

```
70 Объявляет — const FMeshTerrainModeManagerCommands& Commands = FMeshTerrainModeManagerCommands::Get();
71 Возвращает Commands.EnterPaintSubmode
```

<a id="sym-268057"></a>

## UE::MeshTerrain::FPaintSubmode::FPaintSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/PaintSubmode.h, строка 13 · prototype

```
UE::MeshTerrain::FPaintSubmode::FPaintSubmode(const TSharedPtr<FModeToolkit> & InToolkit)
```

[Разбор связанной реализации](symbols-0269.md#sym-268050)

<a id="sym-268058"></a>

## UE::MeshTerrain::FPaintSubmode::~FPaintSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/PaintSubmode.h, строка 14 · prototype

```
UE::MeshTerrain::FPaintSubmode::~FPaintSubmode()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-268059"></a>

## UE::MeshTerrain::FPaintSubmode::GetName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/PaintSubmode.h, строка 17 · prototype

```
FName UE::MeshTerrain::FPaintSubmode::GetName() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268051)

Комментарий исходника

```
FSubmode
```

<a id="sym-268060"></a>

## UE::MeshTerrain::FPaintSubmode::Activate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/PaintSubmode.h, строка 18 · prototype

```
void UE::MeshTerrain::FPaintSubmode::Activate()
```

[Разбор связанной реализации](symbols-0269.md#sym-268052)

<a id="sym-268061"></a>

## UE::MeshTerrain::FPaintSubmode::Deactivate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/PaintSubmode.h, строка 19 · prototype

```
void UE::MeshTerrain::FPaintSubmode::Deactivate()
```

[Разбор связанной реализации](symbols-0269.md#sym-268053)

<a id="sym-268062"></a>

## UE::MeshTerrain::FPaintSubmode::OnToolStarted

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/PaintSubmode.h, строка 20 · prototype

```
void UE::MeshTerrain::FPaintSubmode::OnToolStarted(UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0269.md#sym-268054)

<a id="sym-268063"></a>

## UE::MeshTerrain::FPaintSubmode::GetStaticName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/PaintSubmode.h, строка 22 · prototype

```
FName UE::MeshTerrain::FPaintSubmode::GetStaticName()
```

[Разбор связанной реализации](symbols-0269.md#sym-268055)

<a id="sym-268064"></a>

## UE::MeshTerrain::FPaintSubmode::GetStaticEnterSubmodeAction

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/PaintSubmode.h, строка 23 · prototype

```
TSharedPtr<FUICommandInfo> UE::MeshTerrain::FPaintSubmode::GetStaticEnterSubmodeAction()
```

[Разбор связанной реализации](symbols-0269.md#sym-268056)

<a id="sym-268065"></a>

## FSculptSubmode::FSculptSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/SculptSubmode.cpp, строка 12 · function

```
FSculptSubmode::FSculptSubmode(const TSharedPtr<FModeToolkit> & InToolkit)
```

AST · строки 12–46

```
13 Инициализирует — : FSubmode(InToolkit)
15 Объявляет — const FMeshTerrainModeManagerCommands& Commands = FMeshTerrainModeManagerCommands::Get();
16 Объявляет — const TArray<TSharedPtr<FUICommandInfo>> SculptCommands = { Commands.BeginSculptMeshOffsetBrushTool, Commands.BeginSculptMeshMoveBrushTool, //Commands.BeginSculptMeshPullKelvinBrushTool, //Commands.BeginSculptMeshPullSharpKelvinBrushTool, Commands.BeginSculptMeshSmoothBrushTool, //Commands.BeginSculptMeshSmoothFillBrushTool, //Commands.BeginSculptMeshSculptViewBrushTool, //Commands.BeginSculptMeshSculptMaxBrushTool, //Commands.BeginSculptMeshInflateBrushTool, //Commands.BeginSculptMeshScaleKelvinBrushTool, Commands.BeginSculptMeshPinchBrushTool, //Commands.BeginSculptMeshTwistKelvinBrushTool, Commands.BeginSculptMeshFlattenBrushTool, //Commands.BeginSculptMeshPlaneBrushTool, //Commands.BeginSculptMeshPlaneViewAlignedBrushTool, //Commands.BeginSculptMeshFixedPlaneBrushTool Commands.BeginSculptMeshEraseLayerTool, };
36 Объявляет — const TArray<TSharedPtr<FUICommandInfo>> HeightSculptCommands = { Commands.BeginHeightSculptBrushTool, Commands.BeginHeightSmoothBrushTool, Commands.BeginHeightFlattenBrushTool, Commands.BeginSlopeErodeBrushTool, };
43 Вызывает ToolPalettes.Emplace(LOCTEXT("SculptPaletteLabel", "Sculpt"), SculptCommands)
44 Вызывает ToolPalettes.Emplace(LOCTEXT("HeightSculptPaletteLabel", "Height Sculpt"), HeightSculptCommands)
45 Записывает в EnterSubmodeAction значение GetStaticEnterSubmodeAction()
```

<a id="sym-268066"></a>

## FSculptSubmode::GetName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/SculptSubmode.cpp, строка 48 · function

```
FName FSculptSubmode::GetName() const
```

Возвращает результат GetStaticName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает GetStaticName()
```

<a id="sym-268067"></a>

## FSculptSubmode::Activate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/SculptSubmode.cpp, строка 53 · function

```
void FSculptSubmode::Activate()
```

AST · строки 53–61

```
55 Если (FMeshTerrainModeToolkit* ModeToolkit = static_cast<FMeshTerrainModeToolkit*>(Toolkit.Pin().Get()))
57   Вызывает ModeToolkit->ShowDetailsOverlayWidget(false)
58   Вызывает ModeToolkit->ShowQuickSettingsOverlayWidget(true)
59   Вызывает ModeToolkit->ShowNumericalUIOverlayWidget(false)
```

<a id="sym-268068"></a>

## FSculptSubmode::Deactivate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/SculptSubmode.cpp, строка 63 · function

```
void FSculptSubmode::Deactivate()
```

AST · строки 63–65

```
64 Пустое тело функции.
```

<a id="sym-268069"></a>

## FSculptSubmode::GetStaticName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/SculptSubmode.cpp, строка 67 · function

```
FName FSculptSubmode::GetStaticName()
```

AST · строки 67–70

```
69 Возвращает GetStaticEnterSubmodeAction()->GetCommandName()
```

<a id="sym-268070"></a>

## FSculptSubmode::GetStaticEnterSubmodeAction

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/SculptSubmode.cpp, строка 72 · function

```
TSharedPtr<FUICommandInfo> FSculptSubmode::GetStaticEnterSubmodeAction()
```

AST · строки 72–76

```
74 Объявляет — const FMeshTerrainModeManagerCommands& Commands = FMeshTerrainModeManagerCommands::Get();
75 Возвращает Commands.EnterSculptSubmode
```

<a id="sym-268071"></a>

## UE::MeshTerrain::FSculptSubmode::FSculptSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/SculptSubmode.h, строка 13 · prototype

```
UE::MeshTerrain::FSculptSubmode::FSculptSubmode(const TSharedPtr<FModeToolkit> & InToolkit)
```

[Разбор связанной реализации](symbols-0269.md#sym-268065)

<a id="sym-268072"></a>

## UE::MeshTerrain::FSculptSubmode::~FSculptSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/SculptSubmode.h, строка 14 · prototype

```
UE::MeshTerrain::FSculptSubmode::~FSculptSubmode()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-268073"></a>

## UE::MeshTerrain::FSculptSubmode::GetName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/SculptSubmode.h, строка 17 · prototype

```
FName UE::MeshTerrain::FSculptSubmode::GetName() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268066)

Комментарий исходника

```
FSubmode
```

<a id="sym-268074"></a>

## UE::MeshTerrain::FSculptSubmode::Activate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/SculptSubmode.h, строка 18 · prototype

```
void UE::MeshTerrain::FSculptSubmode::Activate()
```

[Разбор связанной реализации](symbols-0269.md#sym-268067)

<a id="sym-268075"></a>

## UE::MeshTerrain::FSculptSubmode::Deactivate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/SculptSubmode.h, строка 19 · prototype

```
void UE::MeshTerrain::FSculptSubmode::Deactivate()
```

[Разбор связанной реализации](symbols-0269.md#sym-268068)

<a id="sym-268076"></a>

## UE::MeshTerrain::FSculptSubmode::GetStaticName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/SculptSubmode.h, строка 21 · prototype

```
FName UE::MeshTerrain::FSculptSubmode::GetStaticName()
```

[Разбор связанной реализации](symbols-0269.md#sym-268069)

<a id="sym-268077"></a>

## UE::MeshTerrain::FSculptSubmode::GetStaticEnterSubmodeAction

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/SculptSubmode.h, строка 22 · prototype

```
TSharedPtr<FUICommandInfo> UE::MeshTerrain::FSculptSubmode::GetStaticEnterSubmodeAction()
```

[Разбор связанной реализации](symbols-0269.md#sym-268070)

<a id="sym-268078"></a>

## FShapesSubmode::FShapesSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ShapesSubmode.cpp, строка 12 · function

```
FShapesSubmode::FShapesSubmode(const TSharedPtr<FModeToolkit> & InToolkit)
```

AST · строки 12–39

```
13 Инициализирует — : FSubmode(InToolkit)
15 Объявляет — FMeshTerrainModeToolkit* ModeToolkit = static_cast<FMeshTerrainModeToolkit*>(Toolkit.Pin().Get());
16 Объявляет — bool bShowExperimentalTools = ModeToolkit ? ModeToolkit->ExperimentalToolsEnabled() : false;
18 Объявляет — const FMeshTerrainModeManagerCommands& Commands = FMeshTerrainModeManagerCommands::Get();
19 Объявляет — TArray<TSharedPtr<FUICommandInfo>> ShapesCommands = { Commands.BeginAddBoxPrimitiveTool, Commands.BeginAddSpherePrimitiveTool, Commands.BeginAddCylinderPrimitiveTool, Commands.BeginAddCapsulePrimitiveTool, Commands.BeginAddConePrimitiveTool, Commands.BeginAddTorusPrimitiveTool, Commands.BeginAddRectanglePrimitiveTool, Commands.BeginAddDiscPrimitiveTool, };
31 Если (bShowExperimentalTools)
33   Вызывает ShapesCommands.Add(Commands.BeginAddArrowPrimitiveTool)
34   Вызывает ShapesCommands.Add(Commands.BeginAddStairsPrimitiveTool)
37 Вызывает ToolPalettes.Emplace(LOCTEXT("AddModifierPaletteLabel", "Add Modifiers"), ShapesCommands)
38 Записывает в EnterSubmodeAction значение GetStaticEnterSubmodeAction()
```

<a id="sym-268079"></a>

## FShapesSubmode::GetName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ShapesSubmode.cpp, строка 41 · function

```
FName FShapesSubmode::GetName() const
```

Возвращает результат GetStaticName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает GetStaticName()
```

<a id="sym-268080"></a>

## FShapesSubmode::Activate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ShapesSubmode.cpp, строка 46 · function

```
void FShapesSubmode::Activate()
```

AST · строки 46–54

```
48 Если (FMeshTerrainModeToolkit* ModeToolkit = static_cast<FMeshTerrainModeToolkit*>(Toolkit.Pin().Get()))
50   Вызывает ModeToolkit->ShowDetailsOverlayWidget(true)
51   Вызывает ModeToolkit->ShowQuickSettingsOverlayWidget(false)
52   Вызывает ModeToolkit->ShowNumericalUIOverlayWidget(false)
```

<a id="sym-268081"></a>

## FShapesSubmode::Deactivate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ShapesSubmode.cpp, строка 56 · function

```
void FShapesSubmode::Deactivate()
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-268082"></a>

## FShapesSubmode::GetStaticName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ShapesSubmode.cpp, строка 60 · function

```
FName FShapesSubmode::GetStaticName()
```

AST · строки 60–63

```
62 Возвращает GetStaticEnterSubmodeAction()->GetCommandName()
```

<a id="sym-268083"></a>

## FShapesSubmode::GetStaticEnterSubmodeAction

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ShapesSubmode.cpp, строка 65 · function

```
TSharedPtr<FUICommandInfo> FShapesSubmode::GetStaticEnterSubmodeAction()
```

AST · строки 65–69

```
67 Объявляет — const FMeshTerrainModeManagerCommands& Commands = FMeshTerrainModeManagerCommands::Get();
68 Возвращает Commands.EnterShapesSubmode
```

<a id="sym-268084"></a>

## UE::MeshTerrain::FShapesSubmode::FShapesSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ShapesSubmode.h, строка 13 · prototype

```
UE::MeshTerrain::FShapesSubmode::FShapesSubmode(const TSharedPtr<FModeToolkit> & InToolkit)
```

[Разбор связанной реализации](symbols-0269.md#sym-268078)

<a id="sym-268085"></a>

## UE::MeshTerrain::FShapesSubmode::~FShapesSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ShapesSubmode.h, строка 14 · prototype

```
UE::MeshTerrain::FShapesSubmode::~FShapesSubmode()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-268086"></a>

## UE::MeshTerrain::FShapesSubmode::GetName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ShapesSubmode.h, строка 17 · prototype

```
FName UE::MeshTerrain::FShapesSubmode::GetName() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268079)

Комментарий исходника

```
FSubmode
```

<a id="sym-268087"></a>

## UE::MeshTerrain::FShapesSubmode::Activate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ShapesSubmode.h, строка 18 · prototype

```
void UE::MeshTerrain::FShapesSubmode::Activate()
```

[Разбор связанной реализации](symbols-0269.md#sym-268080)

<a id="sym-268088"></a>

## UE::MeshTerrain::FShapesSubmode::Deactivate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ShapesSubmode.h, строка 19 · prototype

```
void UE::MeshTerrain::FShapesSubmode::Deactivate()
```

[Разбор связанной реализации](symbols-0269.md#sym-268081)

<a id="sym-268089"></a>

## UE::MeshTerrain::FShapesSubmode::GetStaticName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ShapesSubmode.h, строка 21 · prototype

```
FName UE::MeshTerrain::FShapesSubmode::GetStaticName()
```

[Разбор связанной реализации](symbols-0269.md#sym-268082)

<a id="sym-268090"></a>

## UE::MeshTerrain::FShapesSubmode::GetStaticEnterSubmodeAction

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/ShapesSubmode.h, строка 22 · prototype

```
TSharedPtr<FUICommandInfo> UE::MeshTerrain::FShapesSubmode::GetStaticEnterSubmodeAction()
```

[Разбор связанной реализации](symbols-0269.md#sym-268083)

<a id="sym-268091"></a>

## FSubmodeToolPalette::FSubmodeToolPalette

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/Submode.cpp, строка 10 · function

```
FSubmodeToolPalette::FSubmodeToolPalette(const FText & InPaletteLabel,const TArray<TSharedPtr<FUICommandInfo>> & InToolCommands)
```

AST · строки 10–17

```
13 Инициализирует — : PaletteLabel(InPaletteLabel) , ToolCommands(InToolCommands)
15 Пустое тело функции.
```

<a id="sym-268092"></a>

## FSubmodeToolPalette::FSubmodeToolPalette

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/Submode.cpp, строка 19 · function

```
FSubmodeToolPalette::FSubmodeToolPalette(const FSubmodeToolPalette & Other)
```

AST · строки 19–24

```
20 Инициализирует — : PaletteLabel(Other.PaletteLabel) , ToolCommands(Other.ToolCommands)
22 Пустое тело функции.
```

<a id="sym-268093"></a>

## FSubmode::FSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/Submode.cpp, строка 29 · function

```
FSubmode::FSubmode(const TSharedPtr<FModeToolkit> & InToolkit)
```

AST · строки 29–33

```
30 Инициализирует — : Toolkit(InToolkit)
31 Пустое тело функции.
```

<a id="sym-268094"></a>

## FSubmode::GetEnterSubmodeAction

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/Submode.cpp, строка 36 · function

```
TSharedPtr<FUICommandInfo> FSubmode::GetEnterSubmodeAction() const
```

AST · строки 36–39

```
38 Возвращает EnterSubmodeAction
```

<a id="sym-268095"></a>

## FSubmode::GetToolPalettes

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/Submode.cpp, строка 41 · function

```
const TArray<FSubmodeToolPalette> & FSubmode::GetToolPalettes() const
```

Границы Ctags · строки 41–44

```
43 Возвращает ToolPalettes
```

<a id="sym-268096"></a>

## FSubmode::AddToolPalette

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/Submode.cpp, строка 46 · function

```
void FSubmode::AddToolPalette(const FSubmodeToolPalette & Palette)
```

Передаёт управление ToolPalettes.Add с аргументами Palette. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает ToolPalettes.Add(Palette)
```

<a id="sym-268097"></a>

## UE::MeshTerrain::FSubmodeToolPalette::FSubmodeToolPalette

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/Submode.h, строка 21 · prototype

```
UE::MeshTerrain::FSubmodeToolPalette::FSubmodeToolPalette(const FText & InPaletteLabel,const TArray<TSharedPtr<FUICommandInfo>> & InToolCommands)
```

[Разбор связанной реализации](symbols-0269.md#sym-268091)

<a id="sym-268098"></a>

## UE::MeshTerrain::FSubmodeToolPalette::FSubmodeToolPalette

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/Submode.h, строка 22 · prototype

```
UE::MeshTerrain::FSubmodeToolPalette::FSubmodeToolPalette(const FSubmodeToolPalette & Other)
```

[Разбор связанной реализации](symbols-0269.md#sym-268092)

<a id="sym-268099"></a>

## UE::MeshTerrain::FSubmode::FSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/Submode.h, строка 31 · prototype

```
UE::MeshTerrain::FSubmode::FSubmode(const TSharedPtr<FModeToolkit> & InToolkit)
```

[Разбор связанной реализации](symbols-0269.md#sym-268093)

<a id="sym-268100"></a>

## UE::MeshTerrain::FSubmode::~FSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/Submode.h, строка 32 · prototype

```
UE::MeshTerrain::FSubmode::~FSubmode()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-268101"></a>

## UE::MeshTerrain::FSubmode::GetName

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/Submode.h, строка 34 · prototype

```
FName UE::MeshTerrain::FSubmode::GetName() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268102"></a>

## UE::MeshTerrain::FSubmode::Activate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/Submode.h, строка 36 · function

```
void UE::MeshTerrain::FSubmode::Activate()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-268103"></a>

## UE::MeshTerrain::FSubmode::Deactivate

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/Submode.h, строка 37 · function

```
void UE::MeshTerrain::FSubmode::Deactivate()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-268104"></a>

## UE::MeshTerrain::FSubmode::OnToolStarted

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/Submode.h, строка 40 · function

```
void UE::MeshTerrain::FSubmode::OnToolStarted(UInteractiveTool * Tool)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-268105"></a>

## UE::MeshTerrain::FSubmode::OnToolEnded

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/Submode.h, строка 41 · function

```
void UE::MeshTerrain::FSubmode::OnToolEnded(UInteractiveTool * Tool)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-268106"></a>

## UE::MeshTerrain::FSubmode::HandleClick

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/Submode.h, строка 43 · function

```
bool UE::MeshTerrain::FSubmode::HandleClick(FClickContext & InOutContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-268107"></a>

## UE::MeshTerrain::FSubmode::GetEnterSubmodeAction

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/Submode.h, строка 45 · prototype

```
TSharedPtr<FUICommandInfo> UE::MeshTerrain::FSubmode::GetEnterSubmodeAction() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268094)

<a id="sym-268108"></a>

## UE::MeshTerrain::FSubmode::GetToolPaletteHeader

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/Submode.h, строка 46 · function

```
TSharedPtr<SWidget> UE::MeshTerrain::FSubmode::GetToolPaletteHeader()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 46–46

```
46 Возвращает nullptr
```

<a id="sym-268109"></a>

## UE::MeshTerrain::FSubmode::GetToolPalettes

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/Submode.h, строка 47 · prototype

```
const TArray<FSubmodeToolPalette> & UE::MeshTerrain::FSubmode::GetToolPalettes() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268095)

<a id="sym-268110"></a>

## UE::MeshTerrain::FSubmode::AddToolPalette

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Submodes/Submode.h, строка 48 · prototype

```
void UE::MeshTerrain::FSubmode::AddToolPalette(const FSubmodeToolPalette & Palette)
```

[Разбор связанной реализации](symbols-0269.md#sym-268096)

<a id="sym-268111"></a>

## UE::MeshTerrain::FPropertyWidget::FPropertyWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 32 · function

```
UE::MeshTerrain::FPropertyWidget::FPropertyWidget(const FText & InPropertyName,const TSharedRef<SWidget> & InWidgetRepresentation)
```

Границы Ctags · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-268112"></a>

## UE::MeshTerrain::CollectTaggedWidgetsRecursive

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 35 · function

```
void UE::MeshTerrain::CollectTaggedWidgetsRecursive(FProperty * Property,UObject * PropListOwner,const TCHAR * Tag,UInteractiveTool * ActiveTool,TMap<int,TArray<FPropertyWidget>> & PriorityToWidgets,const TFunction<void (FProperty * Prop,UObject * PropListOwner,TArray<FPropertyWidget> & Widgets)> & HandlePropsFunc,TMap<UClass *,FGetQuickPropertyCustomization> Customizations,const EQuickPropertyDisplay CustomizationDisplayType,TMap<UScriptStruct *,FGetQuickPropertyCustomization> StructTypeCustomizations)
```

Границы Ctags · строки 35–119

```
48 Если (Property && Property->HasAnyPropertyFlags(CPF_Edit) && Property->HasMetaData(Tag))
51   Объявляет — const FString& ModelingPriorityString = Property->GetMetaData(Tag);
52   Объявляет — int Priority = INT_MAX;
54   Если (!ModelingPriorityString.IsEmpty())
56     Вызывает TTypeFromString<int>::FromString(Priority, *ModelingPriorityString)
60   Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
61   Если (StructProperty && StructProperty->Struct)
66     Объявляет — bool bStructHandled = false;
67     Если (Customizations.Contains(ActiveTool->GetClass()))
70       Объявляет — FGetQuickPropertyCustomization CustomizationDelegate = *Customizations.Find(ActiveTool->GetClass());
71       Если (CustomizationDelegate.IsBound())
73         Записывает в bStructHandled значение CustomizationDelegate.Execute(StructProperty, PropListOwner, PriorityToWidgets.FindOrAdd(Priority), ActiveTool, CustomizationDisplayType)
78     Если (!bStructHandled && StructTypeCustomizations.Contains(StructProperty->Struct))
80       Объявляет — FGetQuickPropertyCustomization StructTypeDelegate = *StructTypeCustomizations.Find(StructProperty->Struct);
81       Если (StructTypeDelegate.IsBound())
83         Записывает в bStructHandled значение StructTypeDelegate.Execute(StructProperty, PropListOwner, PriorityToWidgets.FindOrAdd(Priority), ActiveTool, CustomizationDisplayType)
88     Если (!bStructHandled)
91       Цикл — for (TFieldIterator<FProperty> StructPropIt(StructProperty->Struct); StructPropIt; ++StructPropIt)
93         Объявляет — FProperty* InsideStructProperty = *StructPropIt;
94         Вызывает CollectTaggedWidgetsRecursive(InsideStructProperty, PropListOwner, Tag, ActiveTool, PriorityToWidgets, HandlePropsFunc, Customizations, CustomizationDisplayType, StructTypeCustomizations)
99   Иначе
102     Если (Customizations.Contains(ActiveTool->GetClass()))
105       Объявляет — FGetQuickPropertyCustomization CustomizationDelegate = *Customizations.Find(ActiveTool->GetClass());
106       Если (CustomizationDelegate.IsBound() && !CustomizationDelegate.Execute(Property, PropListOwner, PriorityToWidgets.FindOrAdd(Priority), ActiveTool, CustomizationDisplayType))
109         Вызывает HandlePropsFunc(Property, PropListOwner, PriorityToWidgets.FindOrAdd(Priority))
113     Иначе
115       Вызывает HandlePropsFunc(Property, PropListOwner, PriorityToWidgets.FindOrAdd(Priority))
```

<a id="sym-268113"></a>

## UE::MeshTerrain::AddSliderWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 121 · function

```
void UE::MeshTerrain::AddSliderWidget(FFloatProperty * FloatProperty,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,const EQuickPropertyDisplay DisplayType)
```

Границы Ctags · строки 121–218

```
123 Объявляет — const FString PropName = FloatProperty->GetName();
124 Объявляет — const FText ToolTipText = FloatProperty->GetToolTipText();
127 Объявляет — const FString& MetaUIMinString = FloatProperty->GetMetaData(TEXT("UIMin"));
128 Объявляет — const FString& MetaUIMaxString = FloatProperty->GetMetaData(TEXT("UIMax"));
129 Объявляет — const FString& ClampMinString = FloatProperty->GetMetaData(TEXT("ClampMin"));
130 Объявляет — const FString& ClampMaxString = FloatProperty->GetMetaData(TEXT("ClampMax"));
132 Объявляет — const FString& UIMinString = MetaUIMinString.Len() ? MetaUIMinString : ClampMinString;
133 Объявляет — const FString& UIMaxString = MetaUIMaxString.Len() ? MetaUIMaxString : ClampMaxString;
135 Объявляет — float ClampMin = TNumericLimits<float>::Lowest();
136 Объявляет — float ClampMax = TNumericLimits<float>::Max();
138 Если (!ClampMinString.IsEmpty())
140   Вызывает TTypeFromString<float>::FromString(ClampMin, *ClampMinString)
143 Если (!ClampMaxString.IsEmpty())
145   Вызывает TTypeFromString<float>::FromString(ClampMax, *ClampMaxString)
148 Объявляет — float UIMin = TNumericLimits<float>::Lowest();
149 Объявляет — float UIMax = TNumericLimits<float>::Max();
150 Вызывает TTypeFromString<float>::FromString(UIMin, *UIMinString)
151 Вызывает TTypeFromString<float>::FromString(UIMax, *UIMaxString)
153 Объявляет — const float ActualUIMin = FMath::Max(UIMin, ClampMin);
154 Объявляет — const float ActualUIMax = FMath::Min(UIMax, ClampMax);
157 Объявляет — TFunction<float()> SliderValueFunc = [FloatProperty, PropListOwner]() { const float Value = FloatProperty->GetPropertyValue_InContainer(PropListOwner); return Value; };
162 Объявляет — TFunction<void(float)> SetSliderValueFunc = [FloatProperty, PropListOwner](const float NewValue) { CastFieldChecked<const FFloatProperty>(FloatProperty)->SetPropertyValue_InContainer(PropListOwner, NewValue); FPropertyChangedEvent PropertyChangedEvent(FloatProperty, EPropertyChangeType::ValueSet); PropListOwner->PostEditChangeProperty(PropertyChangedEvent); };
171 Объявляет — SHorizontalBox::FArguments FloatPropArgs;
174 Если (DisplayType == EQuickPropertyDisplay::WidgetAndLabel)
176   Операция — FloatPropArgs + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .ToolTipText(ToolTipText) .Font(FAppStyle::GetFontStyle( TEXT( "MenuItem.Font" ) )) .Justification(ETextJustify::Center) .Text(FloatProperty->GetDisplayNameText()) ]
191 Если (DisplayType == EQuickPropertyDisplay::WidgetAndLabel || DisplayType == EQuickPropertyDisplay::WidgetOnly)
193   Операция — FloatPropArgs + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SNew(SBox) .WidthOverride(50.f) [ SNew(SSpinBox<float>) .ToolTipText(ToolTipText) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont")) ) .MaxFractionalDigits(2) .IsEnabled_Lambda([](){ return true; }) .Delta(0.03125f) // 1/32 .MinValue(ClampMinString.Len() ? ClampMin : TOptional<float>()) .MinSliderValue((UIMinString.Len()) ? ActualUIMin : TOptional<float>()) .MaxValue(ClampMaxString.Len() ? ClampMax : TOptional<float>()) .MaxSliderValue((UIMaxString.Len()) ? ActualUIMax : TOptional<float>()) .Value_Lambda(MoveTemp(SliderValueFunc)) .OnValueChanged_Lambda(MoveTemp(SetSliderValueFunc)) ] ]
217 Вызывает WidgetsToAdd.Add(FPropertyWidget(FloatProperty->GetDisplayNameText(), SArgumentNew(FloatPropArgs, SHorizontalBox)))
```

<a id="sym-268114"></a>

## UE::MeshTerrain::AddSliderWidget::__anon32d50cc50102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 158 · function

```
UE::MeshTerrain::AddSliderWidget::__anon32d50cc50102()
```

Лямбда AST · строки 158–161

```
157 Захват лямбды — [FloatProperty, PropListOwner]
159 Объявляет — const float Value = FloatProperty->GetPropertyValue_InContainer(PropListOwner);
160 Возвращает Value
```

<a id="sym-268115"></a>

## UE::MeshTerrain::AddSliderWidget::__anon32d50cc50202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 163 · function

```
UE::MeshTerrain::AddSliderWidget::__anon32d50cc50202(const float NewValue)
```

Лямбда AST · строки 163–167

```
162 Захват лямбды — [FloatProperty, PropListOwner]
164 Вызывает CastFieldChecked<const FFloatProperty>(FloatProperty)->SetPropertyValue_InContainer(PropListOwner, NewValue)
165 Объявляет — FPropertyChangedEvent PropertyChangedEvent(FloatProperty, EPropertyChangeType::ValueSet);
166 Вызывает PropListOwner->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-268116"></a>

## UE::MeshTerrain::AddSliderWidget::__anon32d50cc50302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 205 · function

```
UE::MeshTerrain::AddSliderWidget::__anon32d50cc50302()
```

Лямбда AST · строки 205–205

```
205 Захват лямбды — []
205 Возвращает true
```

<a id="sym-268117"></a>

## UE::MeshTerrain::AddEnumWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 220 · function

```
void UE::MeshTerrain::AddEnumWidget(FEnumProperty * EnumProperty,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,const EQuickPropertyDisplay DisplayType)
```

Границы Ctags · строки 220–318

```
224 Объявляет — const UEnum* EnumFromProp = EnumProperty->GetEnum();
225 Объявляет — const FText ToolTipText = EnumProperty->GetToolTipText();
228 Вызывает EnumOptions.Empty()
229 Цикл — for (int64 EnumIndex = 0; EnumIndex < EnumFromProp->GetMaxEnumValue(); ++EnumIndex)
231   Вызывает EnumOptions.Add(MakeShareable(new FString(EnumFromProp->GetNameStringByIndex(EnumIndex))))
235 Объявляет — uint32 CurrentEnumIndex = 0;
236 Вызывает EnumProperty->GetValue_InContainer(PropListOwner, &CurrentEnumIndex)
238 Объявляет — TSharedRef<STextComboBox> EnumDropDown = // TODO : support bitmask enum props SNew(STextComboBox) .ToolTipText(ToolTipText) .OptionsSource(&EnumOptions) // drop down options for the enum .InitiallySelectedItem(EnumOptions[CurrentEnumIndex]) .ContentPadding(FMargin(5,0)) .OnSelectionChanged_Lambda([EnumProperty, EnumFromProp, PropListOwner](TSharedPtr<FString> String, ESelectInfo::Type) { const int32 NewEnumIndex = EnumFromProp->GetIndexByName(FName(*String)); CastFieldChecked<const FEnumProperty>(EnumProperty)->SetValue_InContainer(PropListOwner, &NewEnumIndex); FPropertyChangedEvent PropertyChangedEvent(EnumProperty, EPropertyChangeType::ValueSet); PropListOwner->PostEditChangeProperty(PropertyChangedEvent); });
253 Если (UInteractiveToolPropertySet* IntToolsPropSet = Cast<UInteractiveToolPropertySet>(PropListOwner))
256   Вызывает IntToolsPropSet->GetOnModified().AddSPLambda(&EnumDropDown.Get(), [PropListOwner, EnumProperty, WeakEnumDropDown = EnumDropDown.ToWeakPtr()](const UObject* ModifiedPropSet, FProperty* ModifiedProp) { if (const FEnumProperty* ModifiedEnumProp = CastField<FEnumProperty>(ModifiedProp)) { // if the modified property is the one we are creating a widget for if (ModifiedPropSet == PropListOwner && ModifiedEnumProp == EnumProperty) { if (TSharedPtr<STextComboBox> EnumDropDown = WeakEnumDropDown.Pin()) { uint32 EnumIndex = 0; // retrieves the value that has been modified ModifiedEnumProp->GetValue_InContainer(PropListOwner, &EnumIndex); // sets the current Widget's value to the modified one EnumDropDown->SetSelectedItem(EnumOptions[EnumIndex]); } } } })
276 Объявляет — const FText PropDisplayName = EnumProperty->GetDisplayNameText();
279 Объявляет — SHorizontalBox::FArguments EnumPropArgs;
282 Если (DisplayType == EQuickPropertyDisplay::WidgetAndLabel)
284   Операция — EnumPropArgs + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .ToolTipText(ToolTipText) .Font(FAppStyle::GetFontStyle( TEXT( "MenuItem.Font" ) )) .Justification(ETextJustify::Center) .Text(PropDisplayName) // enum label ]
300 Если (DisplayType == EQuickPropertyDisplay::WidgetAndLabel || DisplayType == EQuickPropertyDisplay::WidgetOnly)
302   Операция — EnumPropArgs +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .AutoWidth() .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ EnumDropDown ]
312 Вызывает WidgetsToAdd.Add(FPropertyWidget(EnumProperty->GetDisplayNameText(), SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ SArgumentNew(EnumPropArgs, SHorizontalBox) ]))
```

<a id="sym-268118"></a>

## UE::MeshTerrain::AddEnumWidget::__anon32d50cc50402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 246 · function

```
UE::MeshTerrain::AddEnumWidget::__anon32d50cc50402(TSharedPtr<FString> String, ESelectInfo::Type)
```

Лямбда AST · строки 246–251

```
245 Захват лямбды — [EnumProperty, EnumFromProp, PropListOwner]
247 Объявляет — const int32 NewEnumIndex = EnumFromProp->GetIndexByName(FName(*String));
248 Вызывает CastFieldChecked<const FEnumProperty>(EnumProperty)->SetValue_InContainer(PropListOwner, &NewEnumIndex)
249 Объявляет — FPropertyChangedEvent PropertyChangedEvent(EnumProperty, EPropertyChangeType::ValueSet);
250 Вызывает PropListOwner->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-268119"></a>

## UE::MeshTerrain::AddEnumWidget::__anon32d50cc50502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 257 · function

```
UE::MeshTerrain::AddEnumWidget::__anon32d50cc50502(const UObject* ModifiedPropSet, FProperty* ModifiedProp)
```

Лямбда AST · строки 257–273

```
256 Захват лямбды — [PropListOwner, EnumProperty, WeakEnumDropDown = EnumDropDown.ToWeakPtr()]
258 Если (const FEnumProperty* ModifiedEnumProp = CastField<FEnumProperty>(ModifiedProp))
261   Если (ModifiedPropSet == PropListOwner && ModifiedEnumProp == EnumProperty)
263     Если (TSharedPtr<STextComboBox> EnumDropDown = WeakEnumDropDown.Pin())
265       Объявляет — uint32 EnumIndex = 0;
267       Вызывает ModifiedEnumProp->GetValue_InContainer(PropListOwner, &EnumIndex)
269       Вызывает EnumDropDown->SetSelectedItem(EnumOptions[EnumIndex])
```

<a id="sym-268120"></a>

## UE::MeshTerrain::AddBoolWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 320 · function

```
void UE::MeshTerrain::AddBoolWidget(FBoolProperty * BoolProperty,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,TMap<FName,TAttribute<const FSlateBrush * >> BoolCustomizations,const EQuickPropertyDisplay DisplayType,const EBoolPropertyDisplay BoolDisplayType)
```

Границы Ctags · строки 320–440

```
323 Объявляет — const FText PropToolTip = BoolProperty->GetToolTipText();
324 Объявляет — const FText PropDisplayName = BoolProperty->GetDisplayNameText();
326 Объявляет — TFunction<ECheckBoxState()> BoolValueFunc = [BoolProperty, PropListOwner]() { const bool Value = BoolProperty->GetPropertyValue_InContainer(PropListOwner); const ECheckBoxState CheckBoxState = Value ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; return CheckBoxState; };
333 Объявляет — const TFunction<TSharedRef<SWidget>()> CheckBoxContentFunc = [&BoolProperty, &PropDisplayName, &BoolCustomizations]() { const FName BoolPropName = BoolProperty->GetFName(); // if there is a registered override for the bool prop, use the provided brush as the checkbox content if (BoolCustomizations.Contains(BoolPropName)) { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() [ SNew(SImage) .Image(BoolCustomizations.Find(BoolPropName)->Get()) ]; } // otherwise, use the property name as text for the checkbox content return SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .Justification(ETextJustify::Center) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text( PropDisplayName ) ]; };
366 Объявляет — const TSharedRef<STextBlock> TextWidget = SNew(STextBlock) .Font(FAppStyle::GetFontStyle( TEXT( "MenuItem.Font" ) )) .Justification(ETextJustify::Center) .Text(PropDisplayName);
373 Объявляет — const TSharedRef<SBox> ButtonWidget = BoolDisplayType == EBoolPropertyDisplay::Button ? // button containing either the property label or (when customized) icon representation SNew(SBox) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .Padding(FMargin(4, 2)) .ToolTipText(PropToolTip) .HAlign(HAlign_Center) .OnCheckStateChanged_Lambda([BoolProperty, PropListOwner](const ECheckBoxState InState) { const bool BoolVal = (InState == ECheckBoxState::Checked); CastFieldChecked<const FBoolProperty>(BoolProperty)->SetPropertyValue_InContainer(PropListOwner, BoolVal); FPropertyChangedEvent PropertyChangedEvent(BoolProperty, EPropertyChangeType::ValueSet); PropListOwner->PostEditChangeProperty(PropertyChangedEvent); }) .IsChecked_Lambda(MoveTemp(BoolValueFunc)) [ CheckBoxContentFunc() ] ] : // checkbox only SNew(SBox) [ SNew(SCheckBox) .ToolTipText(PropToolTip) .HAlign(HAlign_Center) .OnCheckStateChanged_Lambda([BoolProperty, PropListOwner](const ECheckBoxState InState) { const bool BoolVal = (InState == ECheckBoxState::Checked); CastFieldChecked<const FBoolProperty>(BoolProperty)->SetPropertyValue_InContainer(PropListOwner, BoolVal); FPropertyChangedEvent PropertyChangedEvent(BoolProperty, EPropertyChangeType::ValueSet); PropListOwner->PostEditChangeProperty(PropertyChangedEvent); }) .IsChecked_Lambda(MoveTemp(BoolValueFunc)) ];
412 Объявляет — SHorizontalBox::FArguments BoolPropArgs;
415 Если (DisplayType == EQuickPropertyDisplay::WidgetAndLabel)
417   Операция — BoolPropArgs + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ TextWidget ]
428 Если (DisplayType == EQuickPropertyDisplay::WidgetAndLabel || DisplayType == EQuickPropertyDisplay::WidgetOnly)
430   Операция — BoolPropArgs + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ ButtonWidget ]
439 Вызывает WidgetsToAdd.Add(FPropertyWidget(BoolProperty->GetDisplayNameText(), SArgumentNew(BoolPropArgs, SHorizontalBox)))
```

<a id="sym-268121"></a>

## UE::MeshTerrain::AddBoolWidget::__anon32d50cc50602

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 327 · function

```
UE::MeshTerrain::AddBoolWidget::__anon32d50cc50602()
```

Лямбда AST · строки 327–331

```
326 Захват лямбды — [BoolProperty, PropListOwner]
328 Объявляет — const bool Value = BoolProperty->GetPropertyValue_InContainer(PropListOwner);
329 Объявляет — const ECheckBoxState CheckBoxState = Value ? ECheckBoxState::Checked : ECheckBoxState::Unchecked;
330 Возвращает CheckBoxState
```

<a id="sym-268122"></a>

## UE::MeshTerrain::AddBoolWidget::__anon32d50cc50702

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 334 · function

```
UE::MeshTerrain::AddBoolWidget::__anon32d50cc50702()
```

Лямбда AST · строки 334–363

```
333 Захват лямбды — [&BoolProperty, &PropDisplayName, &BoolCustomizations]
335 Объявляет — const FName BoolPropName = BoolProperty->GetFName();
338 Если (BoolCustomizations.Contains(BoolPropName))
340   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() [ SNew(SImage) .Image(BoolCustomizations.Find(BoolPropName)->Get()) ]
352 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .Justification(ETextJustify::Center) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text( PropDisplayName ) ]
```

<a id="sym-268123"></a>

## UE::MeshTerrain::AddBoolWidget::__anon32d50cc50802

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 384 · function

```
UE::MeshTerrain::AddBoolWidget::__anon32d50cc50802(const ECheckBoxState InState)
```

Лямбда AST · строки 384–389

```
383 Захват лямбды — [BoolProperty, PropListOwner]
385 Объявляет — const bool BoolVal = (InState == ECheckBoxState::Checked);
386 Вызывает CastFieldChecked<const FBoolProperty>(BoolProperty)->SetPropertyValue_InContainer(PropListOwner, BoolVal)
387 Объявляет — FPropertyChangedEvent PropertyChangedEvent(BoolProperty, EPropertyChangeType::ValueSet);
388 Вызывает PropListOwner->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-268124"></a>

## UE::MeshTerrain::AddBoolWidget::__anon32d50cc50902

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 402 · function

```
UE::MeshTerrain::AddBoolWidget::__anon32d50cc50902(const ECheckBoxState InState)
```

Лямбда AST · строки 402–407

```
401 Захват лямбды — [BoolProperty, PropListOwner]
403 Объявляет — const bool BoolVal = (InState == ECheckBoxState::Checked);
404 Вызывает CastFieldChecked<const FBoolProperty>(BoolProperty)->SetPropertyValue_InContainer(PropListOwner, BoolVal)
405 Объявляет — FPropertyChangedEvent PropertyChangedEvent(BoolProperty, EPropertyChangeType::ValueSet);
406 Вызывает PropListOwner->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-268125"></a>

## UE::MeshTerrain::CreateQuickEditPropertyRow

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 442 · function

```
TSharedRef<SWidget> UE::MeshTerrain::CreateQuickEditPropertyRow(const FPropertyWidget & PropertyWidget)
```

Границы Ctags · строки 442–478

```
444 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .Padding(5.f, 0.f, 0.f, 0.f) .HAlign(HAlign_Fill) .WidthOverride(100.f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle( TEXT( "MenuItem.Font" ) )) .Justification(ETextJustify::Left) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Text(PropertyWidget.PropertyName) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Orientation(Orient_Vertical) .Thickness(1.f) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .Padding(5.f, 0.f, 5.f, 0.f) .HAlign(HAlign_Fill) [ PropertyWidget.WidgetRepresentation ] ]
```

<a id="sym-268126"></a>

## UE::MeshTerrain::CreateFalloffWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 480 · function

```
bool UE::MeshTerrain::CreateFalloffWidget(FProperty * FalloffProperty,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,const EQuickPropertyDisplay DisplayType)
```

Границы Ctags · строки 480–573

```
483 Объявляет — UMeshVertexSculptTool* VSculptTool = Cast<UMeshVertexSculptTool>(Tool);
484 Если (!VSculptTool)
486   Возвращает false
488 Объявляет — const TArray<UMeshSculptToolBase::FFalloffTypeInfo>& FalloffTypeInfos = VSculptTool->GetRegisteredPrimaryFalloffTypes();
490 Объявляет — const TSharedRef<SWidget> ComboButton = SNew(SComboButton) .ToolTipText(LOCTEXT("FalloffToolTipText", "Primary Brush Falloff Type, multiplied by Alpha Mask where applicable")) .MenuPlacement(EMenuPlacement::MenuPlacement_CenteredBelowAnchor) .ComboButtonStyle(FMeshTerrainModeStyle::Get().Get(), "QuickProperties.SmallMarginComboButton") .OnGetMenuContent_Lambda([&FalloffTypeInfos, VSculptTool, FalloffProperty, PropListOwner]() { // build menu of all falloff types to choose from FMenuBuilder MenuBuilder(true, nullptr); // for each falloff type for ( UMeshSculptToolBase::FFalloffTypeInfo Falloff : FalloffTypeInfos) { const FString SourceBrushName = Falloff.Name.ToString(); MenuBuilder.AddMenuEntry( Falloff.Name, Falloff.Name, FSlateIcon(FMeshTerrainModeStyle::Get()->GetStyleSetName(), FName(TEXT("FalloffQuickSettings.") + (SourceBrushName) )), FUIAction( FExecuteAction::CreateLambda([VSculptTool, Falloff, FalloffProperty, PropListOwner] { VSculptTool->SetActiveFalloffType(Falloff.Identifier); // ensure normal details panel is updated VSculptTool->OnDetailsPanelRequestRebuild.Broadcast(); }) ), NAME_None, EUserInterfaceActionType::CollapsedButton ); } return MenuBuilder.MakeWidget(); }) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) [ SNew(SImage) .Image_Lambda([&FalloffTypeInfos, VSculptTool]() { // combo button should display icon of current falloff type const EMeshSculptFalloffType CurrentFalloffType = VSculptTool->SculptProperties->PrimaryFalloffType; const FSlateBrush* CurFalloffBrush = nullptr; for ( UMeshSculptToolBase::FFalloffTypeInfo Falloff : FalloffTypeInfos) { if (static_cast<EMeshSculptFalloffType>(Falloff.Identifier) == CurrentFalloffType) { const FString SourceBrushName = Falloff.Name.ToString(); CurFalloffBrush = FMeshTerrainModeStyle::Get()->GetBrush( FName(TEXT("FalloffQuickSettings.") + (SourceBrushName) )); } } return CurFalloffBrush; }) ] ] ];
553 Объявляет — SHorizontalBox::FArguments FalloffPropArgs;
556 Если (DisplayType == EQuickPropertyDisplay::WidgetAndLabel || DisplayType == EQuickPropertyDisplay::WidgetOnly)
558   Операция — FalloffPropArgs // drop drown + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() [ SNew(SBox) [ ComboButton ] ]
571 Вызывает WidgetsToAdd.Add(FPropertyWidget(FalloffProperty->GetDisplayNameText(), SArgumentNew(FalloffPropArgs, SHorizontalBox)))
572 Возвращает true
```

<a id="sym-268127"></a>

## UE::MeshTerrain::CreateFalloffWidget::__anon32d50cc50a02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 495 · function

```
UE::MeshTerrain::CreateFalloffWidget::__anon32d50cc50a02()
```

Лямбда AST · строки 495–520

```
494 Захват лямбды — [&FalloffTypeInfos, VSculptTool, FalloffProperty, PropListOwner]
497 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
500 Перебор — for ( UMeshSculptToolBase::FFalloffTypeInfo Falloff : FalloffTypeInfos)
502   Объявляет — const FString SourceBrushName = Falloff.Name.ToString();
503   Вызывает MenuBuilder.AddMenuEntry( Falloff.Name, Falloff.Name, FSlateIcon(FMeshTerrainModeStyle::Get()->GetStyleSetName(), FName(TEXT("FalloffQuickSettings.") + (SourceBrushName) )), FUIAction( FExecuteAction::CreateLambda([VSculptTool, Falloff, FalloffProperty, PropListOwner] { VSculptTool->SetActiveFalloffType(Falloff.Identifier); // ensure normal details panel is updated VSculptTool->OnDetailsPanelRequestRebuild.Broadcast(); }) ), NAME_None, EUserInterfaceActionType::CollapsedButton )
519 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-268128"></a>

## UE::MeshTerrain::CreateFalloffWidget::__anon32d50cc50a02::__anon32d50cc50b02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 509 · function

```
UE::MeshTerrain::CreateFalloffWidget::__anon32d50cc50a02::__anon32d50cc50b02
```

Лямбда AST · строки 509–513

```
508 Захват лямбды — [VSculptTool, Falloff, FalloffProperty, PropListOwner]
510 Вызывает VSculptTool->SetActiveFalloffType(Falloff.Identifier)
512 Вызывает VSculptTool->OnDetailsPanelRequestRebuild.Broadcast()
```

<a id="sym-268129"></a>

## UE::MeshTerrain::CreateFalloffWidget::__anon32d50cc50c02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 533 · function

```
UE::MeshTerrain::CreateFalloffWidget::__anon32d50cc50c02()
```

Лямбда AST · строки 533–547

```
532 Захват лямбды — [&FalloffTypeInfos, VSculptTool]
535 Объявляет — const EMeshSculptFalloffType CurrentFalloffType = VSculptTool->SculptProperties->PrimaryFalloffType;
537 Объявляет — const FSlateBrush* CurFalloffBrush = nullptr;
538 Перебор — for ( UMeshSculptToolBase::FFalloffTypeInfo Falloff : FalloffTypeInfos)
540   Если (static_cast<EMeshSculptFalloffType>(Falloff.Identifier) == CurrentFalloffType)
542     Объявляет — const FString SourceBrushName = Falloff.Name.ToString();
543     Записывает в CurFalloffBrush значение FMeshTerrainModeStyle::Get()->GetBrush( FName(TEXT("FalloffQuickSettings.") + (SourceBrushName) ))
546 Возвращает CurFalloffBrush
```

<a id="sym-268130"></a>

## UE::MeshTerrain::CreateAlphaWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 575 · function

```
bool UE::MeshTerrain::CreateAlphaWidget(FProperty * AlphaProperty,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,const EQuickPropertyDisplay DisplayType)
```

Границы Ctags · строки 575–675

```
578 Объявляет — UMeshVertexSculptTool* VSculptTool = Cast<UMeshVertexSculptTool>(Tool);
579 Если (!VSculptTool)
581   Возвращает false
585 Объявляет — UMeshTerrainModeCustomizationSettings* UISettings = GetMutableDefault<UMeshTerrainModeCustomizationSettings>();
586 Объявляет — TArray<SToolInputAssetComboPanel::FNamedCollectionList> BrushAlphasLists;
587 Перебор — for (const FMeshTerrainModeAssetCollectionSet& AlphasCollectionSet : UISettings->BrushAlphaSets)
589   Объявляет — SToolInputAssetComboPanel::FNamedCollectionList CollectionSet;
590   Записывает в CollectionSet.Name значение AlphasCollectionSet.Name
591   Перебор — for (FCollectionReference CollectionRef : AlphasCollectionSet.Collections)
593     Вызывает CollectionSet.Collections.Emplace( FCollectionManagerModule::GetModule().Get().GetProjectCollectionContainer(), CollectionRef.CollectionName, ECollectionShareType::CST_Local)
598   Вызывает BrushAlphasLists.Add(CollectionSet)
601 Объявляет — TSharedPtr<SToolInputAssetComboPanel> AlphaAssetPicker = SNew(SToolInputAssetComboPanel) .AssetClassType(UTexture2D::StaticClass()) .OnSelectionChanged_Lambda([VSculptTool](const FAssetData& InAssetData) { // set new Alpha UObject* TextureObj = InAssetData.GetAsset(); UTexture2D* Texture = Cast<UTexture2D>(TextureObj); VSculptTool->AlphaProperties->Alpha = Texture; VSculptTool->UpdateBrushAlpha(Texture); // ensure normal details panel is updated VSculptTool->OnDetailsPanelRequestRebuild.Broadcast(); }) .ComboButtonTileSize(FVector2D(16, 100)) .FlyoutTileSize(FVector2D(80, 80)) .FlyoutSize(FVector2D(1000, 600)) .CollectionSets(BrushAlphasLists) .ThumbnailDisplayMode(EThumbnailDisplayMode::AssetName);
622 Вызывает VSculptTool->AlphaProperties->GetOnModified().AddSPLambda(AlphaAssetPicker.Get(), [WeakAlphaAssetPicker = AlphaAssetPicker.ToWeakPtr()](const UObject* ModifiedPropSet, const FProperty* ModifiedProp) { if (ModifiedProp->GetFName() == FName("Alpha")) { if (TSharedPtr<SToolInputAssetComboPanel> AlphaAssetPicker = WeakAlphaAssetPicker.Pin()) { // retrieve new alpha UObject* Texture; ModifiedProp->GetValue_InContainer(ModifiedPropSet, &Texture); // refresh combo panel button in QS Widget FAssetData Data = FAssetData(Texture); AlphaAssetPicker->RefreshThumbnail(Data); } } })
639 Объявляет — SHorizontalBox::FArguments AlphaPropArgs;
642 Если (DisplayType == EQuickPropertyDisplay::WidgetAndLabel)
644   Операция — AlphaPropArgs + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ // add alpha label SNew(STextBlock) .Font(FAppStyle::GetFontStyle( TEXT( "MenuItem.Font" ) )) .Justification(ETextJustify::Center) .Text(LOCTEXT("AlphaLabel", "Alpha")) ]
659 Если (DisplayType == EQuickPropertyDisplay::WidgetAndLabel || DisplayType == EQuickPropertyDisplay::WidgetOnly)
661   Операция — AlphaPropArgs + SHorizontalBox::Slot() .Padding(4.0f, 0.0f, 4.0f, 0.0f) .AutoWidth() [ SNew(SBox) [ AlphaAssetPicker->AsShared() ] ]
673 Вызывает WidgetsToAdd.Add(FPropertyWidget(AlphaProperty->GetDisplayNameText(), SArgumentNew(AlphaPropArgs, SHorizontalBox)))
674 Возвращает true
```

<a id="sym-268131"></a>

## UE::MeshTerrain::CreateAlphaWidget::__anon32d50cc50d02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 605 · function

```
UE::MeshTerrain::CreateAlphaWidget::__anon32d50cc50d02(const FAssetData& InAssetData)
```

Лямбда AST · строки 605–614

```
604 Захват лямбды — [VSculptTool]
607 Объявляет — UObject* TextureObj = InAssetData.GetAsset();
608 Объявляет — UTexture2D* Texture = Cast<UTexture2D>(TextureObj);
609 Записывает в VSculptTool->AlphaProperties->Alpha значение Texture
610 Вызывает VSculptTool->UpdateBrushAlpha(Texture)
613 Вызывает VSculptTool->OnDetailsPanelRequestRebuild.Broadcast()
```

<a id="sym-268132"></a>

## UE::MeshTerrain::CreateAlphaWidget::__anon32d50cc50e02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 623 · function

```
UE::MeshTerrain::CreateAlphaWidget::__anon32d50cc50e02(const UObject* ModifiedPropSet, const FProperty* ModifiedProp)
```

Лямбда AST · строки 623–636

```
622 Захват лямбды — [WeakAlphaAssetPicker = AlphaAssetPicker.ToWeakPtr()]
624 Если (ModifiedProp->GetFName() == FName("Alpha"))
626   Если (TSharedPtr<SToolInputAssetComboPanel> AlphaAssetPicker = WeakAlphaAssetPicker.Pin())
629     Объявляет — UObject* Texture;
630     Вызывает ModifiedProp->GetValue_InContainer(ModifiedPropSet, &Texture)
632     Объявляет — FAssetData Data = FAssetData(Texture);
633     Вызывает AlphaAssetPicker->RefreshThumbnail(Data)
```

<a id="sym-268133"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 677 · function

```
bool UE::MeshTerrain::CreateBrushSizeToggleWidget(FProperty * BrushSizeProperty,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,const EQuickPropertyDisplay DisplayType,FIsActionButtonVisible PressureButtonVisible)
```

Границы Ctags · строки 677–918

```
682 Объявляет — TFunction<FBrushToolRadius()> GetCurBrushSizeProp = [BrushSizeProperty, PropListOwner]() { FBrushToolRadius PropValue; BrushSizeProperty->GetValue_InContainer(PropListOwner, &PropValue); return PropValue; };
690 Объявляет — TFunction<EBrushToolSizeType()> GetCurrentSizeType = [GetCurBrushSizeProp]() { const FBrushToolRadius PropValue = GetCurBrushSizeProp(); return (PropValue.SizeType == EBrushToolSizeType::World) ? EBrushToolSizeType::World : EBrushToolSizeType::Adaptive; };
697 Объявляет — TFunction<void(bool)> ToggleCurrentSizeType = [BrushSizeProperty, PropListOwner, GetCurBrushSizeProp] (bool bIsChecked) { const EBrushToolSizeType NewType = bIsChecked ? EBrushToolSizeType::World : EBrushToolSizeType::Adaptive; FBrushToolRadius PropValue = GetCurBrushSizeProp(); PropValue.SizeType = NewType; BrushSizeProperty->SetValue_InContainer(PropListOwner, &PropValue); FPropertyChangedEvent PropertyChangedEvent(BrushSizeProperty, EPropertyChangeType::ValueSet); PropListOwner->PostEditChangeProperty(PropertyChangedEvent); };
708 Объявляет — TFunction<bool()> GetEnablePressureSensitivity = [GetCurBrushSizeProp]() { const FBrushToolRadius PropValue = GetCurBrushSizeProp(); return PropValue.bEnablePressureSensitivity; };
715 Объявляет — TFunction<void(bool)> TogglePressureSensitivity = [BrushSizeProperty, PropListOwner, GetCurBrushSizeProp] (bool bIsChecked) { FBrushToolRadius PropValue = GetCurBrushSizeProp(); PropValue.bEnablePressureSensitivity = bIsChecked; BrushSizeProperty->SetValue_InContainer(PropListOwner, &PropValue); FPropertyChangedEvent PropertyChangedEvent(BrushSizeProperty, EPropertyChangeType::ValueSet); PropListOwner->PostEditChangeProperty(PropertyChangedEvent); };
725 Объявляет — const TFunction<float()> SliderValueFunc = [GetCurrentSizeType, GetCurBrushSizeProp]() { const FBrushToolRadius PropValue = GetCurBrushSizeProp(); float Value = -1; if (GetCurrentSizeType() == EBrushToolSizeType::Adaptive) { Value = PropValue.AdaptiveSize; } else if (GetCurrentSizeType() == EBrushToolSizeType::World) { Value = PropValue.WorldRadius; } return Value; };
741 Объявляет — const TFunction<void(float)> SetSliderValueFunc = [GetCurrentSizeType, BrushSizeProperty, PropListOwner, GetCurBrushSizeProp](const float NewValue) { FBrushToolRadius PropValue = GetCurBrushSizeProp(); if (GetCurrentSizeType() == EBrushToolSizeType::Adaptive) { PropValue.AdaptiveSize = NewValue; } else if (GetCurrentSizeType() == EBrushToolSizeType::World) { PropValue.WorldRadius = NewValue; } BrushSizeProperty->SetValue_InContainer(PropListOwner, &PropValue); FPropertyChangedEvent PropertyChangedEvent(BrushSizeProperty, EPropertyChangeType::ValueSet); PropListOwner->PostEditChangeProperty(PropertyChangedEvent); };
761 Объявляет — TFunction<TInterval<float>()> GetUIRange = [GetCurrentSizeType, Tool]() { TInterval<float> UI, Value; GetSculptBrushSizeRange(Tool, GetCurrentSizeType(), UI, Value); return UI; };
767 Объявляет — TFunction<TInterval<float>()> GetValueRange = [GetCurrentSizeType, Tool]() { TInterval<float> UI, Value; GetSculptBrushSizeRange(Tool, GetCurrentSizeType(), UI, Value); return Value; };
773 Объявляет — TFunction<float()> GetActualMin = [GetValueRange]() { return GetValueRange().Min; };
774 Объявляет — TFunction<float()> GetActualMax = [GetValueRange]() { return GetValueRange().Max; };
775 Объявляет — TFunction<float()> GetUIMin = [GetUIRange]() { return GetUIRange().Min; };
776 Объявляет — TFunction<float()> GetUIMax = [GetUIRange]() { return GetUIRange().Max; };
779 Объявляет — SHorizontalBox::FArguments BrushSizePropArgs;
782 Если (DisplayType == EQuickPropertyDisplay::WidgetAndLabel)
784   Операция — BrushSizePropArgs + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ // add size label SNew(STextBlock) .Font(FAppStyle::GetFontStyle( TEXT( "MenuItem.Font" ) )) .Justification(ETextJustify::Center) .Text(LOCTEXT("SizeLabel", "Size")) ]
799 Если (DisplayType == EQuickPropertyDisplay::WidgetAndLabel || DisplayType == EQuickPropertyDisplay::WidgetOnly)
802   Операция — BrushSizePropArgs + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .WidthOverride(50.f) [ SNew(SSpinBox<float>) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont")) ) .MaxFractionalDigits(2) .IsEnabled_Lambda([](){ return true; }) .Delta(0.03125f) // 1/32 .MinValue_Lambda([GetActualMin]() { return GetActualMin(); }) .MinSliderValue_Lambda([GetUIMin]() { return GetUIMin(); }) .MaxValue_Lambda([GetActualMax]() { return GetActualMax(); }) .MaxSliderValue_Lambda([GetUIMax]() { return GetUIMax(); }) .Value_Lambda([SliderValueFunc](){ return SliderValueFunc();}) .OnValueChanged_Lambda([SetSliderValueFunc](float NewValue){ SetSliderValueFunc(NewValue);}) ] ] // adaptive/world toggle + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(8.0f, 0.0f, 8.0f, 0.0f) [ SNew(SBox) [ SNew(SCheckBox) .Style(FMeshTerrainModeStyle::Get().Get(), "QuickSettingsToggleButton") .HAlign(HAlign_Center) .Padding(0.f) .ToolTipText( LOCTEXT("WorldToggleTooltip", "Specify Brush Size in World Units") ) .OnCheckStateChanged_Lambda([ToggleCurrentSizeType](ECheckBoxState State) { ToggleCurrentSizeType( State == ECheckBoxState::Checked ); }) .IsChecked_Lambda([GetCurrentSizeType]() { return (GetCurrentSizeType() == (EBrushToolSizeType::World)) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f) .AutoWidth() [ SNew(SImage) .Image(FMeshTerrainModeStyle::Get()->GetBrush("QuickSettings.RelativeCoordinateSystem_World")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ]
857   Если (GetCurBrushSizeProp().bToolSupportsPressureSensitivity)
859     Операция — BrushSizePropArgs + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ SNew(SBox) [ SNew(SCheckBox) .Style(FMeshTerrainModeStyle::Get().Get(), "QuickSettingsToggleButton") .HAlign(HAlign_Center) .Padding(0.f) .ToolTipText( LOCTEXT("PressureSensitivityToggleTooltip", "Toggle Pressure Sensitivity") ) .Visibility_Lambda([PressureButtonVisible]() { if (PressureButtonVisible.IsBound()) { return PressureButtonVisible.Execute() ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) .OnCheckStateChanged_Lambda([TogglePressureSensitivity](ECheckBoxState State) { TogglePressureSensitivity( State == ECheckBoxState::Checked ); }) .IsChecked_Lambda([GetEnablePressureSensitivity]() { return GetEnablePressureSensitivity() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f) .AutoWidth() [ SNew(SImage) .Image(FMeshTerrainModeStyle::Get()->GetBrush("BrushIcons.PressureSensitivity")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ]
902   Операция — BrushSizePropArgs + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f, 4.f, 0.f) [ SNew(SSeparator) .Orientation(Orient_Vertical) .Thickness(1.f) .ColorAndOpacity(FStyleColors::Hover) .SeparatorImage(FAppStyle::GetBrush( "ThinLine.Horizontal" )) ]
915 Вызывает WidgetsToAdd.Add(FPropertyWidget(BrushSizeProperty->GetDisplayNameText(), SArgumentNew(BrushSizePropArgs, SHorizontalBox)))
917 Возвращает true
```

<a id="sym-268134"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc50f02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 683 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc50f02()
```

Лямбда AST · строки 683–687

```
682 Захват лямбды — [BrushSizeProperty, PropListOwner]
684 Объявляет — FBrushToolRadius PropValue;
685 Вызывает BrushSizeProperty->GetValue_InContainer(PropListOwner, &PropValue)
686 Возвращает PropValue
```

<a id="sym-268135"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51002

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 691 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51002()
```

Лямбда AST · строки 691–694

```
690 Захват лямбды — [GetCurBrushSizeProp]
692 Объявляет — const FBrushToolRadius PropValue = GetCurBrushSizeProp();
693 Возвращает (PropValue.SizeType == EBrushToolSizeType::World) ? EBrushToolSizeType::World : EBrushToolSizeType::Adaptive
```

<a id="sym-268136"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 698 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51102(bool bIsChecked)
```

Лямбда AST · строки 698–705

```
697 Захват лямбды — [BrushSizeProperty, PropListOwner, GetCurBrushSizeProp]
699 Объявляет — const EBrushToolSizeType NewType = bIsChecked ? EBrushToolSizeType::World : EBrushToolSizeType::Adaptive;
700 Объявляет — FBrushToolRadius PropValue = GetCurBrushSizeProp();
701 Записывает в PropValue.SizeType значение NewType
702 Вызывает BrushSizeProperty->SetValue_InContainer(PropListOwner, &PropValue)
703 Объявляет — FPropertyChangedEvent PropertyChangedEvent(BrushSizeProperty, EPropertyChangeType::ValueSet);
704 Вызывает PropListOwner->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-268137"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 709 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51202()
```

Лямбда AST · строки 709–712

```
708 Захват лямбды — [GetCurBrushSizeProp]
710 Объявляет — const FBrushToolRadius PropValue = GetCurBrushSizeProp();
711 Возвращает PropValue.bEnablePressureSensitivity
```

<a id="sym-268138"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 716 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51302(bool bIsChecked)
```

Лямбда AST · строки 716–722

```
715 Захват лямбды — [BrushSizeProperty, PropListOwner, GetCurBrushSizeProp]
717 Объявляет — FBrushToolRadius PropValue = GetCurBrushSizeProp();
718 Записывает в PropValue.bEnablePressureSensitivity значение bIsChecked
719 Вызывает BrushSizeProperty->SetValue_InContainer(PropListOwner, &PropValue)
720 Объявляет — FPropertyChangedEvent PropertyChangedEvent(BrushSizeProperty, EPropertyChangeType::ValueSet);
721 Вызывает PropListOwner->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-268139"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 726 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51402()
```

Лямбда AST · строки 726–738

```
725 Захват лямбды — [GetCurrentSizeType, GetCurBrushSizeProp]
727 Объявляет — const FBrushToolRadius PropValue = GetCurBrushSizeProp();
728 Объявляет — float Value = -1;
729 Если (GetCurrentSizeType() == EBrushToolSizeType::Adaptive)
731   Записывает в Value значение PropValue.AdaptiveSize
733 Иначе
733   Если (GetCurrentSizeType() == EBrushToolSizeType::World)
735     Записывает в Value значение PropValue.WorldRadius
737 Возвращает Value
```

<a id="sym-268140"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 743 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51502(const float NewValue)
```

Лямбда AST · строки 743–757

```
742 Захват лямбды — [GetCurrentSizeType, BrushSizeProperty, PropListOwner, GetCurBrushSizeProp]
744 Объявляет — FBrushToolRadius PropValue = GetCurBrushSizeProp();
746 Если (GetCurrentSizeType() == EBrushToolSizeType::Adaptive)
748   Записывает в PropValue.AdaptiveSize значение NewValue
750 Иначе
750   Если (GetCurrentSizeType() == EBrushToolSizeType::World)
752     Записывает в PropValue.WorldRadius значение NewValue
754 Вызывает BrushSizeProperty->SetValue_InContainer(PropListOwner, &PropValue)
755 Объявляет — FPropertyChangedEvent PropertyChangedEvent(BrushSizeProperty, EPropertyChangeType::ValueSet);
756 Вызывает PropListOwner->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-268141"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51602

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 762 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51602()
```

Лямбда AST · строки 762–766

```
761 Захват лямбды — [GetCurrentSizeType, Tool]
763 Объявляет — TInterval<float> UI, Value;
764 Вызывает GetSculptBrushSizeRange(Tool, GetCurrentSizeType(), UI, Value)
765 Возвращает UI
```

<a id="sym-268142"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51702

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 768 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51702()
```

Лямбда AST · строки 768–772

```
767 Захват лямбды — [GetCurrentSizeType, Tool]
769 Объявляет — TInterval<float> UI, Value;
770 Вызывает GetSculptBrushSizeRange(Tool, GetCurrentSizeType(), UI, Value)
771 Возвращает Value
```

<a id="sym-268143"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51802

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 773 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51802()
```

Лямбда AST · строки 773–773

```
773 Захват лямбды — [GetValueRange]
773 Возвращает GetValueRange().Min
```

<a id="sym-268144"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51902

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 774 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51902()
```

Лямбда AST · строки 774–774

```
774 Захват лямбды — [GetValueRange]
774 Возвращает GetValueRange().Max
```

<a id="sym-268145"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51a02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 775 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51a02()
```

Лямбда AST · строки 775–775

```
775 Захват лямбды — [GetUIRange]
775 Возвращает GetUIRange().Min
```

<a id="sym-268146"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51b02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 776 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51b02()
```

Лямбда AST · строки 776–776

```
776 Захват лямбды — [GetUIRange]
776 Возвращает GetUIRange().Max
```

<a id="sym-268147"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51c02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 813 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51c02()
```

Лямбда AST · строки 813–813

```
813 Захват лямбды — []
813 Возвращает true
```

<a id="sym-268148"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51d02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 815 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51d02()
```

Лямбда AST · строки 815–815

```
815 Захват лямбды — [GetActualMin]
815 Возвращает GetActualMin()
```

<a id="sym-268149"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51e02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 816 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51e02()
```

Лямбда AST · строки 816–816

```
816 Захват лямбды — [GetUIMin]
816 Возвращает GetUIMin()
```

<a id="sym-268150"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51f02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 817 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc51f02()
```

Лямбда AST · строки 817–817

```
817 Захват лямбды — [GetActualMax]
817 Возвращает GetActualMax()
```

<a id="sym-268151"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc52002

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 818 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc52002()
```

Лямбда AST · строки 818–818

```
818 Захват лямбды — [GetUIMax]
818 Возвращает GetUIMax()
```

<a id="sym-268152"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc52102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 819 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc52102()
```

Лямбда AST · строки 819–819

```
819 Захват лямбды — [SliderValueFunc]
819 Возвращает SliderValueFunc()
```

<a id="sym-268153"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc52202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 820 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc52202(float NewValue)
```

Лямбда AST · строки 820–820

```
820 Захват лямбды — [SetSliderValueFunc]
820 Вызывает SetSliderValueFunc(NewValue)
```

<a id="sym-268154"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc52302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 837 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc52302(ECheckBoxState State)
```

Лямбда AST · строки 837–839

```
837 Захват лямбды — [ToggleCurrentSizeType]
838 Вызывает ToggleCurrentSizeType( State == ECheckBoxState::Checked )
```

<a id="sym-268155"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc52402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 840 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc52402()
```

Лямбда AST · строки 840–842

```
840 Захват лямбды — [GetCurrentSizeType]
841 Возвращает (GetCurrentSizeType() == (EBrushToolSizeType::World)) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-268156"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc52502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 873 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc52502()
```

Лямбда AST · строки 873–879

```
872 Захват лямбды — [PressureButtonVisible]
874 Если (PressureButtonVisible.IsBound())
876   Возвращает PressureButtonVisible.Execute() ? EVisibility::Visible : EVisibility::Collapsed
878 Возвращает EVisibility::Collapsed
```

<a id="sym-268157"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc52602

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 880 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc52602(ECheckBoxState State)
```

Лямбда AST · строки 880–882

```
880 Захват лямбды — [TogglePressureSensitivity]
881 Вызывает TogglePressureSensitivity( State == ECheckBoxState::Checked )
```

<a id="sym-268158"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc52702

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 883 · function

```
UE::MeshTerrain::CreateBrushSizeToggleWidget::__anon32d50cc52702()
```

Лямбда AST · строки 883–885

```
883 Захват лямбды — [GetEnablePressureSensitivity]
884 Возвращает GetEnablePressureSensitivity() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-268159"></a>

## UE::MeshTerrain::CreateBrushSizeWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 920 · function

```
bool UE::MeshTerrain::CreateBrushSizeWidget(FProperty * BrushSizeProperty,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,const EQuickPropertyDisplay DisplayType,FIsActionButtonVisible PressureButtonVisible)
```

Границы Ctags · строки 920–1108

```
924 Объявляет — UBaseBrushTool* BrushTool = Cast<UBaseBrushTool>(Tool);
925 Если (!BrushTool || !BrushTool->BrushProperties->bToolSupportsPressureSensitivity)
927   Возвращает false
931 Объявляет — TFunction<float()> SliderValueFunc = [BrushSizeProperty, PropListOwner]() { float PropValue; BrushSizeProperty->GetValue_InContainer(PropListOwner, &PropValue); return PropValue; };
939 Объявляет — const TFunction<void(float)> SetSliderValueFunc = [BrushSizeProperty, PropListOwner](const float NewValue) { BrushSizeProperty->SetValue_InContainer(PropListOwner, &NewValue); FPropertyChangedEvent PropertyChangedEvent(BrushSizeProperty, EPropertyChangeType::ValueSet); PropListOwner->PostEditChangeProperty(PropertyChangedEvent); };
947 Объявляет — TFunction<bool()> GetEnablePressureSensitivity = [BrushTool]() { return BrushTool->BrushProperties->bEnablePressureSensitivity; };
953 Объявляет — TFunction<void(bool)> TogglePressureSensitivity = [BrushTool, BrushSizeProperty, PropListOwner] (bool bIsChecked) { BrushTool->BrushProperties->bEnablePressureSensitivity = bIsChecked; FPropertyChangedEvent PropertyChangedEvent(BrushSizeProperty, EPropertyChangeType::ValueSet); PropListOwner->PostEditChangeProperty(PropertyChangedEvent); };
961 Объявляет — const FString& MetaUIMinString = BrushSizeProperty->GetMetaData(TEXT("UIMin"));
962 Объявляет — const FString& MetaUIMaxString = BrushSizeProperty->GetMetaData(TEXT("UIMax"));
963 Объявляет — const FString& ClampMinString = BrushSizeProperty->GetMetaData(TEXT("ClampMin"));
964 Объявляет — const FString& ClampMaxString = BrushSizeProperty->GetMetaData(TEXT("ClampMax"));
966 Объявляет — const FString& UIMinString = MetaUIMinString.Len() ? MetaUIMinString : ClampMinString;
967 Объявляет — const FString& UIMaxString = MetaUIMaxString.Len() ? MetaUIMaxString : ClampMaxString;
969 Объявляет — float ClampMin = TNumericLimits<float>::Lowest();
970 Объявляет — float ClampMax = TNumericLimits<float>::Max();
972 Если (!ClampMinString.IsEmpty())
974   Вызывает TTypeFromString<float>::FromString(ClampMin, *ClampMinString)
977 Если (!ClampMaxString.IsEmpty())
979   Вызывает TTypeFromString<float>::FromString(ClampMax, *ClampMaxString)
982 Объявляет — float UIMin = TNumericLimits<float>::Lowest();
983 Объявляет — float UIMax = TNumericLimits<float>::Max();
984 Вызывает TTypeFromString<float>::FromString(UIMin, *UIMinString)
985 Вызывает TTypeFromString<float>::FromString(UIMax, *UIMaxString)
987 Объявляет — const float ActualUIMin = FMath::Max(UIMin, ClampMin);
988 Объявляет — const float ActualUIMax = FMath::Min(UIMax, ClampMax);
990 Объявляет — const FText ToolTipText = BrushSizeProperty->GetToolTipText();
993 Объявляет — SHorizontalBox::FArguments BrushSizePropArgs;
996 Если (DisplayType == EQuickPropertyDisplay::WidgetAndLabel)
998   Операция — BrushSizePropArgs + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ // add BrushSize label SNew(STextBlock) .ToolTipText(ToolTipText) .Font(FAppStyle::GetFontStyle( TEXT( "MenuItem.Font" ) )) .Justification(ETextJustify::Center) .Text(LOCTEXT("SizeLabel", "Size")) ]
1014 Если (DisplayType == EQuickPropertyDisplay::WidgetAndLabel || DisplayType == EQuickPropertyDisplay::WidgetOnly)
1017   Операция — BrushSizePropArgs + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 8.0f, 0.0f) [ SNew(SBox) .WidthOverride(50.f) [ SNew(SSpinBox<float>) .ToolTipText(ToolTipText) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont")) ) .MaxFractionalDigits(2) .IsEnabled_Lambda([](){ return true; }) .Delta(0.03125f) // 1/32 .MinValue(ClampMinString.Len() ? ClampMin : TOptional<float>()) .MinSliderValue((UIMinString.Len()) ? ActualUIMin : TOptional<float>()) .MaxValue(ClampMaxString.Len() ? ClampMax : TOptional<float>()) .MaxSliderValue((UIMaxString.Len()) ? ActualUIMax : TOptional<float>()) .Value_Lambda([SliderValueFunc](){ return SliderValueFunc();}) .OnValueChanged_Lambda([SetSliderValueFunc](float NewValue){ SetSliderValueFunc(NewValue);}) ] ]
1040   Операция — BrushSizePropArgs + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ SNew(SBox) [ SNew(SCheckBox) .Style(FMeshTerrainModeStyle::Get().Get(), "QuickSettingsToggleButton") .HAlign(HAlign_Center) .Padding(0.f) .ToolTipText( LOCTEXT("PressureSensitivityToggleTooltip", "Toggle Pressure Sensitivity") ) .Visibility_Lambda([PressureButtonVisible]() { if (PressureButtonVisible.IsBound()) { return PressureButtonVisible.Execute() ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) .OnCheckStateChanged_Lambda([TogglePressureSensitivity](ECheckBoxState State) { TogglePressureSensitivity( State == ECheckBoxState::Checked ); }) .IsChecked_Lambda([GetEnablePressureSensitivity]() { return GetEnablePressureSensitivity() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f) .AutoWidth() [ SNew(SImage) .Image(FMeshTerrainModeStyle::Get()->GetBrush("BrushIcons.PressureSensitivity")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f, 8.f, 0.f) [ SNew(SSeparator) .Orientation(Orient_Vertical) .Thickness(1.f) .ColorAndOpacity(FStyleColors::Hover) .SeparatorImage(FAppStyle::GetBrush( "ThinLine.Horizontal" )) ]
1093 Объявляет — TSharedRef<SWidget> WholeWidget = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(0.0f) .Visibility_Lambda([BrushTool]() { // if we are not using BrushSize, don't display any widget return !BrushTool->BrushProperties->bSpecifyRadius ? EVisibility::Visible : EVisibility::Collapsed; }) [ SArgumentNew(BrushSizePropArgs, SHorizontalBox) ];
1106 Вызывает WidgetsToAdd.Add(FPropertyWidget(BrushSizeProperty->GetDisplayNameText(), WholeWidget))
1107 Возвращает true
```

<a id="sym-268160"></a>

## UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc52802

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 932 · function

```
UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc52802()
```

Лямбда AST · строки 932–936

```
931 Захват лямбды — [BrushSizeProperty, PropListOwner]
933 Объявляет — float PropValue;
934 Вызывает BrushSizeProperty->GetValue_InContainer(PropListOwner, &PropValue)
935 Возвращает PropValue
```

<a id="sym-268161"></a>

## UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc52902

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 940 · function

```
UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc52902(const float NewValue)
```

Лямбда AST · строки 940–944

```
939 Захват лямбды — [BrushSizeProperty, PropListOwner]
941 Вызывает BrushSizeProperty->SetValue_InContainer(PropListOwner, &NewValue)
942 Объявляет — FPropertyChangedEvent PropertyChangedEvent(BrushSizeProperty, EPropertyChangeType::ValueSet);
943 Вызывает PropListOwner->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-268162"></a>

## UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc52a02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 948 · function

```
UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc52a02()
```

Лямбда AST · строки 948–950

```
947 Захват лямбды — [BrushTool]
949 Возвращает BrushTool->BrushProperties->bEnablePressureSensitivity
```

<a id="sym-268163"></a>

## UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc52b02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 954 · function

```
UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc52b02(bool bIsChecked)
```

Лямбда AST · строки 954–958

```
953 Захват лямбды — [BrushTool, BrushSizeProperty, PropListOwner]
955 Записывает в BrushTool->BrushProperties->bEnablePressureSensitivity значение bIsChecked
956 Объявляет — FPropertyChangedEvent PropertyChangedEvent(BrushSizeProperty, EPropertyChangeType::ValueSet);
957 Вызывает PropListOwner->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-268164"></a>

## UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc52c02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1029 · function

```
UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc52c02()
```

Лямбда AST · строки 1029–1029

```
1029 Захват лямбды — []
1029 Возвращает true
```

<a id="sym-268165"></a>

## UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc52d02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1035 · function

```
UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc52d02()
```

Лямбда AST · строки 1035–1035

```
1035 Захват лямбды — [SliderValueFunc]
1035 Возвращает SliderValueFunc()
```

<a id="sym-268166"></a>

## UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc52e02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1036 · function

```
UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc52e02(float NewValue)
```

Лямбда AST · строки 1036–1036

```
1036 Захват лямбды — [SetSliderValueFunc]
1036 Вызывает SetSliderValueFunc(NewValue)
```

<a id="sym-268167"></a>

## UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc52f02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1054 · function

```
UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc52f02()
```

Лямбда AST · строки 1054–1060

```
1053 Захват лямбды — [PressureButtonVisible]
1055 Если (PressureButtonVisible.IsBound())
1057   Возвращает PressureButtonVisible.Execute() ? EVisibility::Visible : EVisibility::Collapsed
1059 Возвращает EVisibility::Collapsed
```

<a id="sym-268168"></a>

## UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc53002

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1061 · function

```
UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc53002(ECheckBoxState State)
```

Лямбда AST · строки 1061–1063

```
1061 Захват лямбды — [TogglePressureSensitivity]
1062 Вызывает TogglePressureSensitivity( State == ECheckBoxState::Checked )
```

<a id="sym-268169"></a>

## UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc53102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1064 · function

```
UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc53102()
```

Лямбда AST · строки 1064–1066

```
1064 Захват лямбды — [GetEnablePressureSensitivity]
1065 Возвращает GetEnablePressureSensitivity() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-268170"></a>

## UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc53202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1098 · function

```
UE::MeshTerrain::CreateBrushSizeWidget::__anon32d50cc53202()
```

Лямбда AST · строки 1098–1101

```
1097 Захват лямбды — [BrushTool]
1100 Возвращает !BrushTool->BrushProperties->bSpecifyRadius ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-268171"></a>

## UE::MeshTerrain::GetBrushRadiusRangeOverride

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1111 · function

```
bool UE::MeshTerrain::GetBrushRadiusRangeOverride(const UInteractiveTool * Tool,FString & OutUIMin,FString & OutUIMax,FString & OutClampMin,FString & OutClampMax)
```

Границы Ctags · строки 1111–1127

```
1120 Если (Cast<const UE::MeshPartition::UAttributePaintTool>(Tool))
1122   Записывает в OutUIMin значение TEXT("1.0")
1123   Записывает в OutUIMax значение TEXT("10000.0")
1124   Возвращает true
1126 Возвращает false
```

<a id="sym-268172"></a>

## UE::MeshTerrain::GetSculptBrushSizeRange

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1129 · function

```
void UE::MeshTerrain::GetSculptBrushSizeRange(const UInteractiveTool * Tool,EBrushToolSizeType SizeType,TInterval<float> & OutUIRange,TInterval<float> & OutValueRange)
```

Границы Ctags · строки 1129–1156

```
1137 Если (SizeType == EBrushToolSizeType::Adaptive)
1139   Записывает в OutUIRange значение TInterval<float>(0.0f, 1.0f)
1140   Записывает в OutValueRange значение TInterval<float>(0.0f, 10.0f)
1142 Иначе
1144   Записывает в OutUIRange значение TInterval<float>(1.0f, 1000.0f)
1145   Записывает в OutValueRange значение TInterval<float>(0.01f, 50000.0f)
1151 Если (SizeType == EBrushToolSizeType::World && Cast<const UE::MeshPartition::UHeightSculptTool>(Tool) != nullptr)
1154   Записывает в OutUIRange значение TInterval<float>(1.0f, 10000.0f)
```

<a id="sym-268173"></a>

## UE::MeshTerrain::CreateBrushRadiusWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1158 · function

```
bool UE::MeshTerrain::CreateBrushRadiusWidget(FProperty * BrushRadiusProperty,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,const EQuickPropertyDisplay DisplayType)
```

Границы Ctags · строки 1158–1296

```
1163 Объявляет — UBaseBrushTool* BrushTool = Cast<UBaseBrushTool>(Tool);
1164 Если (!BrushTool)
1166   Возвращает false
1170 Объявляет — TFunction<float()> SliderValueFunc = [BrushRadiusProperty, PropListOwner]() { float PropValue; BrushRadiusProperty->GetValue_InContainer(PropListOwner, &PropValue); return PropValue; };
1178 Объявляет — const TFunction<void(float)> SetSliderValueFunc = [BrushRadiusProperty, PropListOwner](const float NewValue) { BrushRadiusProperty->SetValue_InContainer(PropListOwner, &NewValue); FPropertyChangedEvent PropertyChangedEvent(BrushRadiusProperty, EPropertyChangeType::ValueSet); PropListOwner->PostEditChangeProperty(PropertyChangedEvent); };
1186 Объявляет — FString MetaUIMinString = BrushRadiusProperty->GetMetaData(TEXT("UIMin"));
1187 Объявляет — FString MetaUIMaxString = BrushRadiusProperty->GetMetaData(TEXT("UIMax"));
1188 Объявляет — FString ClampMinString = BrushRadiusProperty->GetMetaData(TEXT("ClampMin"));
1189 Объявляет — FString ClampMaxString = BrushRadiusProperty->GetMetaData(TEXT("ClampMax"));
1191 Вызывает GetBrushRadiusRangeOverride(Tool, MetaUIMinString, MetaUIMaxString, ClampMinString, ClampMaxString)
1193 Объявляет — const FString& UIMinString = MetaUIMinString.Len() ? MetaUIMinString : ClampMinString;
1194 Объявляет — const FString& UIMaxString = MetaUIMaxString.Len() ? MetaUIMaxString : ClampMaxString;
1196 Объявляет — float ClampMin = TNumericLimits<float>::Lowest();
1197 Объявляет — float ClampMax = TNumericLimits<float>::Max();
1199 Если (!ClampMinString.IsEmpty())
1201   Вызывает TTypeFromString<float>::FromString(ClampMin, *ClampMinString)
1204 Если (!ClampMaxString.IsEmpty())
1206   Вызывает TTypeFromString<float>::FromString(ClampMax, *ClampMaxString)
1209 Объявляет — float UIMin = TNumericLimits<float>::Lowest();
1210 Объявляет — float UIMax = TNumericLimits<float>::Max();
1211 Вызывает TTypeFromString<float>::FromString(UIMin, *UIMinString)
1212 Вызывает TTypeFromString<float>::FromString(UIMax, *UIMaxString)
1214 Объявляет — const float ActualUIMin = FMath::Max(UIMin, ClampMin);
1215 Объявляет — const float ActualUIMax = FMath::Min(UIMax, ClampMax);
1217 Объявляет — const FText ToolTipText = BrushRadiusProperty->GetToolTipText();
1220 Объявляет — SHorizontalBox::FArguments BrushRadiusPropArgs;
1223 Если (DisplayType == EQuickPropertyDisplay::WidgetAndLabel)
1225   Операция — BrushRadiusPropArgs + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ // add BrushRadius label SNew(STextBlock) .ToolTipText(ToolTipText) .Font(FAppStyle::GetFontStyle( TEXT( "MenuItem.Font" ) )) .Justification(ETextJustify::Center) .Text(LOCTEXT("RadiusLabel", "Radius")) ]
1241 Если (DisplayType == EQuickPropertyDisplay::WidgetAndLabel || DisplayType == EQuickPropertyDisplay::WidgetOnly)
1244   Операция — BrushRadiusPropArgs + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 8.0f, 0.0f) [ SNew(SBox) .WidthOverride(50.f) [ SNew(SSpinBox<float>) .ToolTipText(ToolTipText) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont")) ) .MaxFractionalDigits(2) .IsEnabled_Lambda([](){ return true; }) .Delta(0.03125f) // 1/32 .MinValue(ClampMinString.Len() ? ClampMin : TOptional<float>()) .MinSliderValue((UIMinString.Len()) ? ActualUIMin : TOptional<float>()) .MaxValue(ClampMaxString.Len() ? ClampMax : TOptional<float>()) .MaxSliderValue((UIMaxString.Len()) ? ActualUIMax : TOptional<float>()) .Value_Lambda([SliderValueFunc](){ return SliderValueFunc();}) .OnValueChanged_Lambda([SetSliderValueFunc](float NewValue){ SetSliderValueFunc(NewValue);}) ] ]
1267   Операция — BrushRadiusPropArgs + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f, 8.f, 0.f) [ SNew(SSeparator) .Orientation(Orient_Vertical) .Thickness(1.f) .ColorAndOpacity(FStyleColors::Hover) .SeparatorImage(FAppStyle::GetBrush( "ThinLine.Horizontal" )) ]
1280 Объявляет — TSharedRef<SWidget> WholeWidget = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(0.0f) .Visibility_Lambda([BrushTool]() { // if we are not using BrushRadius, don't show widget return BrushTool->BrushProperties->bSpecifyRadius ? EVisibility::Visible : EVisibility::Collapsed; }) [ SArgumentNew(BrushRadiusPropArgs, SHorizontalBox) ];
1294 Вызывает WidgetsToAdd.Add(FPropertyWidget(BrushRadiusProperty->GetDisplayNameText(), WholeWidget))
1295 Возвращает true
```

<a id="sym-268174"></a>

## UE::MeshTerrain::CreateBrushRadiusWidget::__anon32d50cc53302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1171 · function

```
UE::MeshTerrain::CreateBrushRadiusWidget::__anon32d50cc53302()
```

Лямбда AST · строки 1171–1175

```
1170 Захват лямбды — [BrushRadiusProperty, PropListOwner]
1172 Объявляет — float PropValue;
1173 Вызывает BrushRadiusProperty->GetValue_InContainer(PropListOwner, &PropValue)
1174 Возвращает PropValue
```

<a id="sym-268175"></a>

## UE::MeshTerrain::CreateBrushRadiusWidget::__anon32d50cc53402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1179 · function

```
UE::MeshTerrain::CreateBrushRadiusWidget::__anon32d50cc53402(const float NewValue)
```

Лямбда AST · строки 1179–1183

```
1178 Захват лямбды — [BrushRadiusProperty, PropListOwner]
1180 Вызывает BrushRadiusProperty->SetValue_InContainer(PropListOwner, &NewValue)
1181 Объявляет — FPropertyChangedEvent PropertyChangedEvent(BrushRadiusProperty, EPropertyChangeType::ValueSet);
1182 Вызывает PropListOwner->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-268176"></a>

## UE::MeshTerrain::CreateBrushRadiusWidget::__anon32d50cc53502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1256 · function

```
UE::MeshTerrain::CreateBrushRadiusWidget::__anon32d50cc53502()
```

Лямбда AST · строки 1256–1256

```
1256 Захват лямбды — []
1256 Возвращает true
```

<a id="sym-268177"></a>

## UE::MeshTerrain::CreateBrushRadiusWidget::__anon32d50cc53602

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1262 · function

```
UE::MeshTerrain::CreateBrushRadiusWidget::__anon32d50cc53602()
```

Лямбда AST · строки 1262–1262

```
1262 Захват лямбды — [SliderValueFunc]
1262 Возвращает SliderValueFunc()
```

<a id="sym-268178"></a>

## UE::MeshTerrain::CreateBrushRadiusWidget::__anon32d50cc53702

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1263 · function

```
UE::MeshTerrain::CreateBrushRadiusWidget::__anon32d50cc53702(float NewValue)
```

Лямбда AST · строки 1263–1263

```
1263 Захват лямбды — [SetSliderValueFunc]
1263 Вызывает SetSliderValueFunc(NewValue)
```

<a id="sym-268179"></a>

## UE::MeshTerrain::CreateBrushRadiusWidget::__anon32d50cc53802

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1285 · function

```
UE::MeshTerrain::CreateBrushRadiusWidget::__anon32d50cc53802()
```

Лямбда AST · строки 1285–1288

```
1284 Захват лямбды — [BrushTool]
1287 Возвращает BrushTool->BrushProperties->bSpecifyRadius ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-268180"></a>

## UE::MeshTerrain::CreateStrengthWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1298 · function

```
bool UE::MeshTerrain::CreateStrengthWidget(FProperty * StrengthProperty,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,const EQuickPropertyDisplay DisplayType,FIsActionButtonVisible PressureButtonVisible)
```

Границы Ctags · строки 1298–1472

```
1302 Объявляет — UMeshVertexSculptTool* VSculptTool = Cast<UMeshVertexSculptTool>(Tool);
1303 Если (!VSculptTool)
1305   Возвращает false
1309 Объявляет — TFunction<float()> SliderValueFunc = [StrengthProperty, PropListOwner]() { float PropValue; StrengthProperty->GetValue_InContainer(PropListOwner, &PropValue); return PropValue; };
1317 Объявляет — const TFunction<void(float)> SetSliderValueFunc = [StrengthProperty, PropListOwner](const float NewValue) { StrengthProperty->SetValue_InContainer(PropListOwner, &NewValue); FPropertyChangedEvent PropertyChangedEvent(StrengthProperty, EPropertyChangeType::ValueSet); PropListOwner->PostEditChangeProperty(PropertyChangedEvent); };
1325 Объявляет — TFunction<bool()> GetEnablePressureSensitivity = [VSculptTool]() { return VSculptTool->GetBrushStrengthPressureEnabled(); };
1331 Объявляет — TFunction<void(bool)> TogglePressureSensitivity = [VSculptTool, StrengthProperty, PropListOwner] (bool bIsChecked) { VSculptTool->SetBrushStrengthPressureEnabled(bIsChecked); FPropertyChangedEvent PropertyChangedEvent(StrengthProperty, EPropertyChangeType::ValueSet); PropListOwner->PostEditChangeProperty(PropertyChangedEvent); };
1339 Объявляет — const FString& MetaUIMinString = StrengthProperty->GetMetaData(TEXT("UIMin"));
1340 Объявляет — const FString& MetaUIMaxString = StrengthProperty->GetMetaData(TEXT("UIMax"));
1341 Объявляет — const FString& ClampMinString = StrengthProperty->GetMetaData(TEXT("ClampMin"));
1342 Объявляет — const FString& ClampMaxString = StrengthProperty->GetMetaData(TEXT("ClampMax"));
1344 Объявляет — const FString& UIMinString = MetaUIMinString.Len() ? MetaUIMinString : ClampMinString;
1345 Объявляет — const FString& UIMaxString = MetaUIMaxString.Len() ? MetaUIMaxString : ClampMaxString;
1347 Объявляет — float ClampMin = TNumericLimits<float>::Lowest();
1348 Объявляет — float ClampMax = TNumericLimits<float>::Max();
1350 Если (!ClampMinString.IsEmpty())
1352   Вызывает TTypeFromString<float>::FromString(ClampMin, *ClampMinString)
1355 Если (!ClampMaxString.IsEmpty())
1357   Вызывает TTypeFromString<float>::FromString(ClampMax, *ClampMaxString)
1360 Объявляет — float UIMin = TNumericLimits<float>::Lowest();
1361 Объявляет — float UIMax = TNumericLimits<float>::Max();
1362 Вызывает TTypeFromString<float>::FromString(UIMin, *UIMinString)
1363 Вызывает TTypeFromString<float>::FromString(UIMax, *UIMaxString)
1365 Объявляет — const float ActualUIMin = FMath::Max(UIMin, ClampMin);
1366 Объявляет — const float ActualUIMax = FMath::Min(UIMax, ClampMax);
1368 Объявляет — const FText ToolTipText = StrengthProperty->GetToolTipText();
1371 Объявляет — SHorizontalBox::FArguments StrengthPropArgs;
1374 Если (DisplayType == EQuickPropertyDisplay::WidgetAndLabel)
1376   Операция — StrengthPropArgs + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(8.0f, 0.0f, 0.0f, 0.0f) [ // add strength label SNew(STextBlock) .Font(FAppStyle::GetFontStyle( TEXT( "MenuItem.Font" ) )) .Justification(ETextJustify::Center) .Text(LOCTEXT("StrengthLabel", "Strength")) .ToolTipText(ToolTipText) ]
1392 Если (DisplayType == EQuickPropertyDisplay::WidgetAndLabel || DisplayType == EQuickPropertyDisplay::WidgetOnly)
1395   Операция — StrengthPropArgs + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 8.0f, 0.0f) [ SNew(SBox) .WidthOverride(50.f) [ SNew(SSpinBox<float>) .ToolTipText(ToolTipText) .Font(FAppStyle::GetFontStyle( TEXT("PropertyWindow.NormalFont")) ) .MaxFractionalDigits(2) .IsEnabled_Lambda([](){ return true; }) .Delta(0.03125f) // 1/32 .MinValue(ClampMinString.Len() ? ClampMin : TOptional<float>()) .MinSliderValue((UIMinString.Len()) ? ActualUIMin : TOptional<float>()) .MaxValue(ClampMaxString.Len() ? ClampMax : TOptional<float>()) .MaxSliderValue((UIMaxString.Len()) ? ActualUIMax : TOptional<float>()) .Value_Lambda([SliderValueFunc](){ return SliderValueFunc();}) .OnValueChanged_Lambda([SetSliderValueFunc](float NewValue){ SetSliderValueFunc(NewValue);}) ] ]
1418   Операция — StrengthPropArgs + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ SNew(SBox) [ SNew(SCheckBox) .Style(FMeshTerrainModeStyle::Get().Get(), "QuickSettingsToggleButton") .HAlign(HAlign_Center) .Padding(0.f) .ToolTipText( LOCTEXT("PressureSensitivityToggleTooltip", "Toggle Pressure Sensitivity") ) .Visibility_Lambda([PressureButtonVisible]() { if (PressureButtonVisible.IsBound()) { return PressureButtonVisible.Execute() ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) .OnCheckStateChanged_Lambda([TogglePressureSensitivity](ECheckBoxState State) { TogglePressureSensitivity( State == ECheckBoxState::Checked ); }) .IsChecked_Lambda([GetEnablePressureSensitivity]() { return GetEnablePressureSensitivity() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f) .AutoWidth() [ SNew(SImage) .Image(FMeshTerrainModeStyle::Get()->GetBrush("BrushIcons.PressureSensitivity")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f, 8.f, 0.f) [ SNew(SSeparator) .Orientation(Orient_Vertical) .Thickness(1.f) .ColorAndOpacity(FStyleColors::Hover) .SeparatorImage(FAppStyle::GetBrush( "ThinLine.Horizontal" )) ]
1470 Вызывает WidgetsToAdd.Add(FPropertyWidget(StrengthProperty->GetDisplayNameText(), SArgumentNew(StrengthPropArgs, SHorizontalBox)))
1471 Возвращает true
```

<a id="sym-268181"></a>

## UE::MeshTerrain::CreateStrengthWidget::__anon32d50cc53902

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1310 · function

```
UE::MeshTerrain::CreateStrengthWidget::__anon32d50cc53902()
```

Лямбда AST · строки 1310–1314

```
1309 Захват лямбды — [StrengthProperty, PropListOwner]
1311 Объявляет — float PropValue;
1312 Вызывает StrengthProperty->GetValue_InContainer(PropListOwner, &PropValue)
1313 Возвращает PropValue
```

<a id="sym-268182"></a>

## UE::MeshTerrain::CreateStrengthWidget::__anon32d50cc53a02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1318 · function

```
UE::MeshTerrain::CreateStrengthWidget::__anon32d50cc53a02(const float NewValue)
```

Лямбда AST · строки 1318–1322

```
1317 Захват лямбды — [StrengthProperty, PropListOwner]
1319 Вызывает StrengthProperty->SetValue_InContainer(PropListOwner, &NewValue)
1320 Объявляет — FPropertyChangedEvent PropertyChangedEvent(StrengthProperty, EPropertyChangeType::ValueSet);
1321 Вызывает PropListOwner->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-268183"></a>

## UE::MeshTerrain::CreateStrengthWidget::__anon32d50cc53b02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1326 · function

```
UE::MeshTerrain::CreateStrengthWidget::__anon32d50cc53b02()
```

Лямбда AST · строки 1326–1328

```
1325 Захват лямбды — [VSculptTool]
1327 Возвращает VSculptTool->GetBrushStrengthPressureEnabled()
```

<a id="sym-268184"></a>

## UE::MeshTerrain::CreateStrengthWidget::__anon32d50cc53c02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1332 · function

```
UE::MeshTerrain::CreateStrengthWidget::__anon32d50cc53c02(bool bIsChecked)
```

Лямбда AST · строки 1332–1336

```
1331 Захват лямбды — [VSculptTool, StrengthProperty, PropListOwner]
1333 Вызывает VSculptTool->SetBrushStrengthPressureEnabled(bIsChecked)
1334 Объявляет — FPropertyChangedEvent PropertyChangedEvent(StrengthProperty, EPropertyChangeType::ValueSet);
1335 Вызывает PropListOwner->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-268185"></a>

## UE::MeshTerrain::CreateStrengthWidget::__anon32d50cc53d02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1407 · function

```
UE::MeshTerrain::CreateStrengthWidget::__anon32d50cc53d02()
```

Лямбда AST · строки 1407–1407

```
1407 Захват лямбды — []
1407 Возвращает true
```

<a id="sym-268186"></a>

## UE::MeshTerrain::CreateStrengthWidget::__anon32d50cc53e02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1413 · function

```
UE::MeshTerrain::CreateStrengthWidget::__anon32d50cc53e02()
```

Лямбда AST · строки 1413–1413

```
1413 Захват лямбды — [SliderValueFunc]
1413 Возвращает SliderValueFunc()
```

<a id="sym-268187"></a>

## UE::MeshTerrain::CreateStrengthWidget::__anon32d50cc53f02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1414 · function

```
UE::MeshTerrain::CreateStrengthWidget::__anon32d50cc53f02(float NewValue)
```

Лямбда AST · строки 1414–1414

```
1414 Захват лямбды — [SetSliderValueFunc]
1414 Вызывает SetSliderValueFunc(NewValue)
```

<a id="sym-268188"></a>

## UE::MeshTerrain::CreateStrengthWidget::__anon32d50cc54002

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1432 · function

```
UE::MeshTerrain::CreateStrengthWidget::__anon32d50cc54002()
```

Лямбда AST · строки 1432–1438

```
1431 Захват лямбды — [PressureButtonVisible]
1433 Если (PressureButtonVisible.IsBound())
1435   Возвращает PressureButtonVisible.Execute() ? EVisibility::Visible : EVisibility::Collapsed
1437 Возвращает EVisibility::Collapsed
```

<a id="sym-268189"></a>

## UE::MeshTerrain::CreateStrengthWidget::__anon32d50cc54102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1439 · function

```
UE::MeshTerrain::CreateStrengthWidget::__anon32d50cc54102(ECheckBoxState State)
```

Лямбда AST · строки 1439–1441

```
1439 Захват лямбды — [TogglePressureSensitivity]
1440 Вызывает TogglePressureSensitivity( State == ECheckBoxState::Checked )
```

<a id="sym-268190"></a>

## UE::MeshTerrain::CreateStrengthWidget::__anon32d50cc54202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1442 · function

```
UE::MeshTerrain::CreateStrengthWidget::__anon32d50cc54202()
```

Лямбда AST · строки 1442–1444

```
1442 Захват лямбды — [GetEnablePressureSensitivity]
1443 Возвращает GetEnablePressureSensitivity() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-268191"></a>

## UE::MeshTerrain::CreateEditorGizmoToggleWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1474 · function

```
bool UE::MeshTerrain::CreateEditorGizmoToggleWidget(FProperty * Prop,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,const EQuickPropertyDisplay DisplayType)
```

Границы Ctags · строки 1474–1516

```
1477 Объявляет — FBoolProperty* const BoolProp = CastField<FBoolProperty>(Prop);
1478 Если (!BoolProp)
1480   Возвращает false
1483 Вызывает WidgetsToAdd.Add(FPropertyWidget( Prop->GetDisplayNameText(), SNew(SBox) [ SNew(SCheckBox) .Style(FMeshTerrainModeStyle::Get().Get(), "QuickSettingsToggleButton") .HAlign(HAlign_Center) .Padding(0.f) .ToolTipText(Prop->GetToolTipText()) .OnCheckStateChanged_Lambda([BoolProp, PropListOwner](const ECheckBoxState State) { const bool bValue = (State == ECheckBoxState::Checked); BoolProp->SetPropertyValue_InContainer(PropListOwner, bValue); FPropertyChangedEvent PropertyChangedEvent(BoolProp, EPropertyChangeType::ValueSet); PropListOwner->PostEditChangeProperty(PropertyChangedEvent); }) .IsChecked_Lambda([BoolProp, PropListOwner]() { return BoolProp->GetPropertyValue_InContainer(PropListOwner) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("LevelEditor.SelectMode")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ))
1515 Возвращает true
```

<a id="sym-268192"></a>

## UE::MeshTerrain::CreateEditorGizmoToggleWidget::__anon32d50cc54302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1492 · function

```
UE::MeshTerrain::CreateEditorGizmoToggleWidget::__anon32d50cc54302(const ECheckBoxState State)
```

Лямбда AST · строки 1492–1497

```
1492 Захват лямбды — [BoolProp, PropListOwner]
1493 Объявляет — const bool bValue = (State == ECheckBoxState::Checked);
1494 Вызывает BoolProp->SetPropertyValue_InContainer(PropListOwner, bValue)
1495 Объявляет — FPropertyChangedEvent PropertyChangedEvent(BoolProp, EPropertyChangeType::ValueSet);
1496 Вызывает PropListOwner->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-268193"></a>

## UE::MeshTerrain::CreateEditorGizmoToggleWidget::__anon32d50cc54402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1498 · function

```
UE::MeshTerrain::CreateEditorGizmoToggleWidget::__anon32d50cc54402()
```

Лямбда AST · строки 1498–1500

```
1498 Захват лямбды — [BoolProp, PropListOwner]
1499 Возвращает BoolProp->GetPropertyValue_InContainer(PropListOwner) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-268194"></a>

## UE::MeshTerrain::CreateShowGizmoToggleWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1518 · function

```
bool UE::MeshTerrain::CreateShowGizmoToggleWidget(FProperty * Prop,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,const EQuickPropertyDisplay DisplayType)
```

Границы Ctags · строки 1518–1560

```
1521 Объявляет — FBoolProperty* const BoolProp = CastField<FBoolProperty>(Prop);
1522 Если (!BoolProp)
1524   Возвращает false
1527 Вызывает WidgetsToAdd.Add(FPropertyWidget( Prop->GetDisplayNameText(), SNew(SBox) [ SNew(SCheckBox) .Style(FMeshTerrainModeStyle::Get().Get(), "QuickSettingsToggleButton") .HAlign(HAlign_Center) .Padding(0.f) .ToolTipText(Prop->GetToolTipText()) .OnCheckStateChanged_Lambda([BoolProp, PropListOwner](const ECheckBoxState State) { const bool bValue = (State == ECheckBoxState::Checked); BoolProp->SetPropertyValue_InContainer(PropListOwner, bValue); FPropertyChangedEvent PropertyChangedEvent(BoolProp, EPropertyChangeType::ValueSet); PropListOwner->PostEditChangeProperty(PropertyChangedEvent); }) .IsChecked_Lambda([BoolProp, PropListOwner]() { return BoolProp->GetPropertyValue_InContainer(PropListOwner) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::GetBrush("EditorViewport.TranslateMode")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ))
1559 Возвращает true
```

<a id="sym-268195"></a>

## UE::MeshTerrain::CreateShowGizmoToggleWidget::__anon32d50cc54502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1536 · function

```
UE::MeshTerrain::CreateShowGizmoToggleWidget::__anon32d50cc54502(const ECheckBoxState State)
```

Лямбда AST · строки 1536–1541

```
1536 Захват лямбды — [BoolProp, PropListOwner]
1537 Объявляет — const bool bValue = (State == ECheckBoxState::Checked);
1538 Вызывает BoolProp->SetPropertyValue_InContainer(PropListOwner, bValue)
1539 Объявляет — FPropertyChangedEvent PropertyChangedEvent(BoolProp, EPropertyChangeType::ValueSet);
1540 Вызывает PropListOwner->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-268196"></a>

## UE::MeshTerrain::CreateShowGizmoToggleWidget::__anon32d50cc54602

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1542 · function

```
UE::MeshTerrain::CreateShowGizmoToggleWidget::__anon32d50cc54602()
```

Лямбда AST · строки 1542–1544

```
1542 Захват лямбды — [BoolProp, PropListOwner]
1543 Возвращает BoolProp->GetPropertyValue_InContainer(PropListOwner) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-268197"></a>

## UE::MeshTerrain::CreateChannelNameWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1562 · function

```
bool UE::MeshTerrain::CreateChannelNameWidget(FProperty * Property,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,const EQuickPropertyDisplay DisplayType)
```

Границы Ctags · строки 1562–1787

```
1566 Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
1567 Если (!StructProperty)
1569   Возвращает false
1572 Объявляет — FNameProperty* NameProp = CastField<FNameProperty>(StructProperty->Struct->FindPropertyByName(TEXT("Name")));
1573 Если (!NameProp)
1575   Возвращает false
1578 Объявляет — const FText ToolTipText = Property->GetToolTipText();
1580 Объявляет — TSharedPtr<TArray<TSharedPtr<FString>>> ChannelOptions = MakeShared<TArray<TSharedPtr<FString>>>();
1581 Объявляет — TSharedPtr<bool> bConstrainToDefinition = MakeShared<bool>(false);
1582 Объявляет — TSharedPtr<TSharedPtr<SSearchableComboBox>> ComboBoxHolder = MakeShared<TSharedPtr<SSearchableComboBox>>();
1584 Объявляет — FString GetOptionsFunctionName = StructProperty->GetMetaData(TEXT("GetOptions"));
1586 Объявляет — auto GetCurrentName = [StructProperty, NameProp, PropListOwner]() -> FName { const void* StructData = StructProperty->ContainerPtrToValuePtr<void>(PropListOwner); return NameProp->GetPropertyValue(NameProp->ContainerPtrToValuePtr<FName>(StructData)); };
1592 Объявляет — auto SetCurrentName = [StructProperty, NameProp, PropListOwner](const FName& NewName) { void* StructData = StructProperty->ContainerPtrToValuePtr<void>(PropListOwner); NameProp->SetPropertyValue(NameProp->ContainerPtrToValuePtr<FName>(StructData), NewName); FPropertyChangedEvent PropertyChangedEvent(StructProperty, EPropertyChangeType::ValueSet); PropListOwner->PostEditChangeProperty(PropertyChangedEvent); };
1602 Объявляет — auto RefreshComboOptions = [PropListOwner, ChannelOptions, GetCurrentName, ComboBoxHolder](FString GetOptionsFunctionName) -> bool { ChannelOptions->Reset(); if (!GetOptionsFunctionName.IsEmpty()) { TArray<UObject*> OuterObjects = {PropListOwner}; TArray<FString> OptionStrings; PropertyEditorUtils::GetPropertyOptions(OuterObjects, GetOptionsFunctionName, OptionStrings, nullptr); for (const FString& Str : OptionStrings) { ChannelOptions->Add(MakeShared<FString>(Str)); } } const FName CurrentName = GetCurrentName(); bool bCurrentIsValid = CurrentName.IsNone(); const FString CurrentNameString = CurrentName.ToString(); TSharedPtr<SSearchableComboBox>& ComboBox = *ComboBoxHolder; if (ComboBox.IsValid()) { ComboBox->RefreshOptions(); const TSharedPtr<FString>* ExistingOption = ChannelOptions->FindByPredicate( [&CurrentNameString](const TSharedPtr<FString>& Str) { return Str && *Str == CurrentNameString; }); if (ExistingOption) { bCurrentIsValid = true; ComboBox->SetSelectedItem(*ExistingOption); } else { ComboBox->SetSelectedItem(MakeShared<FString>(CurrentNameString)); } } else { bCurrentIsValid |= ChannelOptions->ContainsByPredicate( [&CurrentNameString](const TSharedPtr<FString>& Str) { return Str && *Str == CurrentNameString; }); } return bCurrentIsValid; };
1646 Записывает в *bConstrainToDefinition значение RefreshComboOptions(GetOptionsFunctionName)
1648 Объявляет — TSharedRef<SSearchableComboBox> ComboBoxRef = SNew(SSearchableComboBox) .ToolTipText(ToolTipText) .OptionsSource(ChannelOptions.Get()) .OnComboBoxOpening_Lambda([RefreshComboOptions, GetOptionsFunctionName]() { RefreshComboOptions(GetOptionsFunctionName); }) .OnGenerateWidget_Lambda([](TSharedPtr<FString> InOption) -> TSharedRef<SWidget> { return SNew(STextBlock) .Text(InOption.IsValid() ? FText::FromString(*InOption) : FText::GetEmpty()); }) .OnSelectionChanged_Lambda([SetCurrentName](TSharedPtr<FString> InSelectedItem, ESelectInfo::Type) { if (InSelectedItem.IsValid()) { SetCurrentName(FName(**InSelectedItem)); } }) .SearchVisibility(EVisibility::Visible) .Visibility_Lambda([bConstrainToDefinition]() { return *bConstrainToDefinition ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(STextBlock) .Text_Lambda([GetCurrentName]() { return FText::FromName(GetCurrentName()); }) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ];
1680 Записывает в *ComboBoxHolder значение ComboBoxRef
1681 Записывает в *bConstrainToDefinition значение RefreshComboOptions(GetOptionsFunctionName)
1683 Объявляет — TSharedRef<SEditableTextBox> TextBoxRef = SNew(SEditableTextBox) .ToolTipText(ToolTipText) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text_Lambda([GetCurrentName]() { return FText::FromName(GetCurrentName()); }) .OnTextCommitted_Lambda([SetCurrentName](const FText& NewText, ETextCommit::Type) { SetCurrentName(FName(*NewText.ToString())); }) .Visibility_Lambda([bConstrainToDefinition]() { return *bConstrainToDefinition ? EVisibility::Collapsed : EVisibility::Visible; });
1699 Объявляет — static const FName MegaMeshStyleName(TEXT("MegaMeshEditorUIStyle"));
1700 Объявляет — static const FName DefinitionBrushName(TEXT("MeshPartitionDefinition"));
1701 Объявляет — const FSlateBrush* DefinitionBrush = FAppStyle::GetBrush("NoBrush");
1702 Если (const ISlateStyle* MegaMeshStyle = FSlateStyleRegistry::FindSlateStyle(MegaMeshStyleName))
1704   Записывает в DefinitionBrush значение MegaMeshStyle->GetBrush(DefinitionBrushName)
1707 Объявляет — TSharedRef<SCheckBox> ToggleRef = SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .Padding(FMargin(4, 2)) .ToolTipText(LOCTEXT("ChannelNameConstrainToDefinitionTooltip", "Constrain options to ones defined in the Mesh Partition Definition.")) .HAlign(HAlign_Center) .OnCheckStateChanged_Lambda([bConstrainToDefinition](const ECheckBoxState NewState) { *bConstrainToDefinition = NewState == ECheckBoxState::Checked; }) .IsChecked_Lambda([bConstrainToDefinition]() -> ECheckBoxState { return *bConstrainToDefinition ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(0)) .AutoWidth() [ SNew(SImage) .Image(DefinitionBrush) ] ];
1733 Объявляет — SHorizontalBox::FArguments ChannelNameArgs;
1735 Если (DisplayType == EQuickPropertyDisplay::WidgetAndLabel)
1737   Операция — ChannelNameArgs + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .ToolTipText(ToolTipText) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) .Justification(ETextJustify::Center) .Text(StructProperty->GetDisplayNameText()) ]
1751 Если (DisplayType == EQuickPropertyDisplay::WidgetAndLabel || DisplayType == EQuickPropertyDisplay::WidgetOnly)
1753   Операция — ChannelNameArgs + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .WidthOverride(100.f) [ TextBoxRef ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .WidthOverride(100.f) [ ComboBoxRef ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 4.0f, 0.0f) [ ToggleRef ]
1785 Вызывает WidgetsToAdd.Add(FPropertyWidget(StructProperty->GetDisplayNameText(), SArgumentNew(ChannelNameArgs, SHorizontalBox)))
1786 Возвращает true
```

<a id="sym-268198"></a>

## UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc54702

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1587 · function

```
FName UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc54702()
```

Лямбда AST · строки 1587–1590

```
1586 Захват лямбды — [StructProperty, NameProp, PropListOwner]
1588 Объявляет — const void* StructData = StructProperty->ContainerPtrToValuePtr<void>(PropListOwner);
1589 Возвращает NameProp->GetPropertyValue(NameProp->ContainerPtrToValuePtr<FName>(StructData))
```

<a id="sym-268199"></a>

## UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc54802

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1593 · function

```
UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc54802(const FName& NewName)
```

Лямбда AST · строки 1593–1598

```
1592 Захват лямбды — [StructProperty, NameProp, PropListOwner]
1594 Объявляет — void* StructData = StructProperty->ContainerPtrToValuePtr<void>(PropListOwner);
1595 Вызывает NameProp->SetPropertyValue(NameProp->ContainerPtrToValuePtr<FName>(StructData), NewName)
1596 Объявляет — FPropertyChangedEvent PropertyChangedEvent(StructProperty, EPropertyChangeType::ValueSet);
1597 Вызывает PropListOwner->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-268200"></a>

## UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc54902

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1603 · function

```
bool UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc54902(FString GetOptionsFunctionName)
```

Лямбда AST · строки 1603–1643

```
1602 Захват лямбды — [PropListOwner, ChannelOptions, GetCurrentName, ComboBoxHolder]
1604 Вызывает ChannelOptions->Reset()
1605 Если (!GetOptionsFunctionName.IsEmpty())
1607   Объявляет — TArray<UObject*> OuterObjects = {PropListOwner};
1608   Объявляет — TArray<FString> OptionStrings;
1609   Вызывает PropertyEditorUtils::GetPropertyOptions(OuterObjects, GetOptionsFunctionName, OptionStrings, nullptr)
1610   Перебор — for (const FString& Str : OptionStrings)
1612     Вызывает ChannelOptions->Add(MakeShared<FString>(Str))
1616 Объявляет — const FName CurrentName = GetCurrentName();
1617 Объявляет — bool bCurrentIsValid = CurrentName.IsNone();
1618 Объявляет — const FString CurrentNameString = CurrentName.ToString();
1620 Объявляет — TSharedPtr<SSearchableComboBox>& ComboBox = *ComboBoxHolder;
1621 Если (ComboBox.IsValid())
1623   Вызывает ComboBox->RefreshOptions()
1624   Объявляет — const TSharedPtr<FString>* ExistingOption = ChannelOptions->FindByPredicate( [&CurrentNameString](const TSharedPtr<FString>& Str) { return Str && *Str == CurrentNameString; });
1626   Если (ExistingOption)
1628     Записывает в bCurrentIsValid значение true
1629     Вызывает ComboBox->SetSelectedItem(*ExistingOption)
1631   Иначе
1633     Вызывает ComboBox->SetSelectedItem(MakeShared<FString>(CurrentNameString))
1636 Иначе
1638   Обновляет bCurrentIsValid операцией |= с ChannelOptions->ContainsByPredicate( [&CurrentNameString](const TSharedPtr<FString>& Str) { return Str && *Str == CurrentNameString; })
1642 Возвращает bCurrentIsValid
```

<a id="sym-268201"></a>

## UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc54902::__anon32d50cc54a02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1625 · function

```
UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc54902::__anon32d50cc54a02(const TSharedPtr<FString>& Str)
```

Лямбда AST · строки 1625–1625

```
1625 Захват лямбды — [&CurrentNameString]
1625 Возвращает Str && *Str == CurrentNameString
```

<a id="sym-268202"></a>

## UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc54902::__anon32d50cc54b02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1639 · function

```
UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc54902::__anon32d50cc54b02(const TSharedPtr<FString>& Str)
```

Лямбда AST · строки 1639–1639

```
1639 Захват лямбды — [&CurrentNameString]
1639 Возвращает Str && *Str == CurrentNameString
```

<a id="sym-268203"></a>

## UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc54c02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1653 · function

```
UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc54c02()
```

Лямбда AST · строки 1653–1655

```
1652 Захват лямбды — [RefreshComboOptions, GetOptionsFunctionName]
1654 Вызывает RefreshComboOptions(GetOptionsFunctionName)
```

<a id="sym-268204"></a>

## UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc54d02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1657 · function

```
TSharedRef<SWidget> UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc54d02(TSharedPtr<FString> InOption)
```

Лямбда AST · строки 1657–1660

```
1656 Захват лямбды — []
1658 Возвращает SNew(STextBlock) .Text(InOption.IsValid() ? FText::FromString(*InOption) : FText::GetEmpty())
```

<a id="sym-268205"></a>

## UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc54e02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1662 · function

```
UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc54e02(TSharedPtr<FString> InSelectedItem, ESelectInfo::Type)
```

Лямбда AST · строки 1662–1667

```
1661 Захват лямбды — [SetCurrentName]
1663 Если (InSelectedItem.IsValid())
1665   Вызывает SetCurrentName(FName(**InSelectedItem))
```

<a id="sym-268206"></a>

## UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc54f02

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1670 · function

```
UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc54f02()
```

Лямбда AST · строки 1670–1672

```
1669 Захват лямбды — [bConstrainToDefinition]
1671 Возвращает *bConstrainToDefinition ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-268207"></a>

## UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc55002

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1675 · function

```
UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc55002()
```

Лямбда AST · строки 1675–1675

```
1675 Захват лямбды — [GetCurrentName]
1675 Возвращает FText::FromName(GetCurrentName())
```

<a id="sym-268208"></a>

## UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc55102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1687 · function

```
UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc55102()
```

Лямбда AST · строки 1687–1687

```
1687 Захват лямбды — [GetCurrentName]
1687 Возвращает FText::FromName(GetCurrentName())
```

<a id="sym-268209"></a>

## UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc55202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1689 · function

```
UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc55202(const FText& NewText, ETextCommit::Type)
```

Лямбда AST · строки 1689–1691

```
1688 Захват лямбды — [SetCurrentName]
1690 Вызывает SetCurrentName(FName(*NewText.ToString()))
```

<a id="sym-268210"></a>

## UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc55302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1693 · function

```
UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc55302()
```

Лямбда AST · строки 1693–1695

```
1692 Захват лямбды — [bConstrainToDefinition]
1694 Возвращает *bConstrainToDefinition ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-268211"></a>

## UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc55402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1714 · function

```
UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc55402(const ECheckBoxState NewState)
```

Лямбда AST · строки 1714–1716

```
1713 Захват лямбды — [bConstrainToDefinition]
1715 Записывает в *bConstrainToDefinition значение NewState == ECheckBoxState::Checked
```

<a id="sym-268212"></a>

## UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc55502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.cpp, строка 1718 · function

```
ECheckBoxState UE::MeshTerrain::CreateChannelNameWidget::__anon32d50cc55502()
```

Лямбда AST · строки 1718–1720

```
1717 Захват лямбды — [bConstrainToDefinition]
1719 Возвращает *bConstrainToDefinition ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-268213"></a>

## UE::MeshTerrain::FPropertyWidget::FPropertyWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 35 · prototype

```
UE::MeshTerrain::FPropertyWidget::FPropertyWidget(const FText & InPropertyName,const TSharedRef<SWidget> & InWidgetRepresentation)
```

[Разбор связанной реализации](symbols-0269.md#sym-268111)

<a id="sym-268214"></a>

## UE::MeshTerrain::DECLARE_DELEGATE_RetVal_FiveParams

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 41 · prototype

```
UE::MeshTerrain::DECLARE_DELEGATE_RetVal_FiveParams(bool,FGetQuickPropertyCustomization,FProperty *,UObject *,TArray<FPropertyWidget> &,UInteractiveTool *,EQuickPropertyDisplay)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FGetQuickPropertyCustomization,FProperty *,UObject *,TArray<FPropertyWidget> &,UInteractiveTool *,EQuickPropertyDisplay). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:90  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-268215"></a>

## UE::MeshTerrain::FModelingQuickPropertyCustomizations::FModelingQuickPropertyCustomizations

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 47 · function

```
UE::MeshTerrain::FModelingQuickPropertyCustomizations::FModelingQuickPropertyCustomizations()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-268216"></a>

## UE::MeshTerrain::FModelingQuickPropertyCustomizations::GetCustomizations

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 50 · function

```
TMap<UClass *,FGetQuickPropertyCustomization> UE::MeshTerrain::FModelingQuickPropertyCustomizations::GetCustomizations()
```

AST · строки 50–50

```
50 Возвращает Customizations
```

<a id="sym-268217"></a>

## UE::MeshTerrain::FModelingQuickPropertyCustomizations::GetBoolCustomizations

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 53 · function

```
TMap<FName,TAttribute<const FSlateBrush * >> UE::MeshTerrain::FModelingQuickPropertyCustomizations::GetBoolCustomizations()
```

AST · строки 53–53

```
53 Возвращает BoolCustomizations
```

<a id="sym-268218"></a>

## UE::MeshTerrain::FModelingQuickPropertyCustomizations::RegisterQuickPropertyCustomization

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 56 · function

```
void UE::MeshTerrain::FModelingQuickPropertyCustomizations::RegisterQuickPropertyCustomization(UClass * ToolClass,FGetQuickPropertyCustomization CustomizationDelegate)
```

AST · строки 56–63

```
59 Если (CustomizationDelegate.IsBound())
61   Вызывает Customizations.Add(ToolClass, CustomizationDelegate)
```

<a id="sym-268219"></a>

## UE::MeshTerrain::FModelingQuickPropertyCustomizations::RegisterQuickPropertyBooleanCustomization

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 66 · function

```
void UE::MeshTerrain::FModelingQuickPropertyCustomizations::RegisterQuickPropertyBooleanCustomization(const FName BoolPropName,const TAttribute<const FSlateBrush * > & IconOverride)
```

Передаёт управление BoolCustomizations.Add с аргументами BoolPropName, IconOverride. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает BoolCustomizations.Add(BoolPropName, IconOverride)
```

<a id="sym-268220"></a>

## UE::MeshTerrain::FModelingQuickPropertyCustomizations::RegisterQuickPropertyStructTypeCustomization

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 72 · function

```
void UE::MeshTerrain::FModelingQuickPropertyCustomizations::RegisterQuickPropertyStructTypeCustomization(UScriptStruct * StructType,FGetQuickPropertyCustomization CustomizationDelegate)
```

AST · строки 72–78

```
74 Если (CustomizationDelegate.IsBound())
76   Вызывает StructTypeCustomizations.Add(StructType, CustomizationDelegate)
```

<a id="sym-268221"></a>

## UE::MeshTerrain::FModelingQuickPropertyCustomizations::GetStructTypeCustomizations

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 81 · function

```
TMap<UScriptStruct *,FGetQuickPropertyCustomization> UE::MeshTerrain::FModelingQuickPropertyCustomizations::GetStructTypeCustomizations()
```

AST · строки 81–81

```
81 Возвращает StructTypeCustomizations
```

<a id="sym-268222"></a>

## UE::MeshTerrain::CollectTaggedWidgetsRecursive

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 96 · prototype

```
void UE::MeshTerrain::CollectTaggedWidgetsRecursive(FProperty * Property,UObject * PropListOwner,const TCHAR * Tag,UInteractiveTool * ActiveTool,TMap<int,TArray<FPropertyWidget>> & PriorityToWidgets,const TFunction<void (FProperty * Prop,UObject * PropListOwner,TArray<FPropertyWidget> & Widgets)> & HandlePropsFunc,TMap<UClass *,FGetQuickPropertyCustomization> Customizations,const EQuickPropertyDisplay CustomizationDisplayType=EQuickPropertyDisplay::WidgetAndLabel,TMap<UScriptStruct *,FGetQuickPropertyCustomization> StructTypeCustomizations={})
```

[Разбор связанной реализации](symbols-0269.md#sym-268112)

<a id="sym-268223"></a>

## UE::MeshTerrain::AddSliderWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 109 · prototype

```
void UE::MeshTerrain::AddSliderWidget(FFloatProperty * FloatProperty,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,const EQuickPropertyDisplay DisplayType=EQuickPropertyDisplay::WidgetAndLabel)
```

[Разбор связанной реализации](symbols-0269.md#sym-268113)

<a id="sym-268224"></a>

## UE::MeshTerrain::AddEnumWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 111 · prototype

```
void UE::MeshTerrain::AddEnumWidget(FEnumProperty * EnumProperty,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,const EQuickPropertyDisplay DisplayType=EQuickPropertyDisplay::WidgetAndLabel)
```

[Разбор связанной реализации](symbols-0269.md#sym-268117)

<a id="sym-268225"></a>

## UE::MeshTerrain::AddBoolWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 113 · prototype

```
void UE::MeshTerrain::AddBoolWidget(FBoolProperty * BoolProperty,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,TMap<FName,TAttribute<const FSlateBrush * >> BoolCustomizations,const EQuickPropertyDisplay DisplayType=EQuickPropertyDisplay::WidgetOnly,const EBoolPropertyDisplay BoolDisplayType=EBoolPropertyDisplay::Button)
```

[Разбор связанной реализации](symbols-0269.md#sym-268120)

<a id="sym-268226"></a>

## UE::MeshTerrain::CreateQuickEditPropertyRow

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 116 · prototype

```
TSharedRef<SWidget> UE::MeshTerrain::CreateQuickEditPropertyRow(const FPropertyWidget & PropertyWidget)
```

[Разбор связанной реализации](symbols-0269.md#sym-268125)

<a id="sym-268227"></a>

## UE::MeshTerrain::CreateFalloffWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 121 · prototype

```
bool UE::MeshTerrain::CreateFalloffWidget(FProperty * FalloffProperty,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,const EQuickPropertyDisplay DisplayType=EQuickPropertyDisplay::WidgetOnly)
```

[Разбор связанной реализации](symbols-0269.md#sym-268126)

Комментарий исходника

```
appends a Widget representing the Falloff property to the provided Array
```

<a id="sym-268228"></a>

## UE::MeshTerrain::CreateBrushSizeToggleWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 125 · prototype

```
bool UE::MeshTerrain::CreateBrushSizeToggleWidget(FProperty * Prop,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,const EQuickPropertyDisplay DisplayType=EQuickPropertyDisplay::WidgetAndLabel,FIsActionButtonVisible PressureButtonVisible=nullptr)
```

[Разбор связанной реализации](symbols-0269.md#sym-268133)

Комментарий исходника

```
appends a Widget representing the BrushSize property to the provided Array - including world/adaptive size toggle
```

<a id="sym-268229"></a>

## UE::MeshTerrain::CreateAlphaWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 130 · prototype

```
bool UE::MeshTerrain::CreateAlphaWidget(FProperty * AlphaProperty,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,EQuickPropertyDisplay DisplayType=EQuickPropertyDisplay::WidgetAndLabel)
```

[Разбор связанной реализации](symbols-0269.md#sym-268130)

Комментарий исходника

```
appends a Widget representing the Alpha property to the provided Array
```

<a id="sym-268230"></a>

## UE::MeshTerrain::CreateStrengthWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 134 · prototype

```
bool UE::MeshTerrain::CreateStrengthWidget(FProperty * StrengthProperty,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,EQuickPropertyDisplay DisplayType=EQuickPropertyDisplay::WidgetAndLabel,FIsActionButtonVisible PressureButtonVisible=nullptr)
```

[Разбор связанной реализации](symbols-0269.md#sym-268180)

Комментарий исходника

```
appends a Widget representing the Strength property to the provided Array
```

<a id="sym-268231"></a>

## UE::MeshTerrain::CreateBrushSizeWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 139 · prototype

```
bool UE::MeshTerrain::CreateBrushSizeWidget(FProperty * Prop,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,const EQuickPropertyDisplay DisplayType=EQuickPropertyDisplay::WidgetAndLabel,FIsActionButtonVisible PressureButtonVisible=nullptr)
```

[Разбор связанной реализации](symbols-0269.md#sym-268159)

Комментарий исходника

```
appends a Widget representing the BrushSize property to the provided Array - only including slider and pressure sensitivity toggle
```

<a id="sym-268232"></a>

## UE::MeshTerrain::CreateBrushRadiusWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 144 · prototype

```
bool UE::MeshTerrain::CreateBrushRadiusWidget(FProperty * Prop,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,const EQuickPropertyDisplay DisplayType=EQuickPropertyDisplay::WidgetAndLabel)
```

[Разбор связанной реализации](symbols-0269.md#sym-268173)

Комментарий исходника

```
appends a Widget representing the BrushRadius property to the provided Array - only including slider
```

<a id="sym-268233"></a>

## UE::MeshTerrain::GetBrushRadiusRangeOverride

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 150 · prototype

```
bool UE::MeshTerrain::GetBrushRadiusRangeOverride(const UInteractiveTool * Tool,FString & OutUIMin,FString & OutUIMax,FString & OutClampMin,FString & OutClampMax)
```

[Разбор связанной реализации](symbols-0269.md#sym-268171)

Комментарий исходника

```
Resolves the effective slider range for the BrushRadius property when it is owned by a
specific tool. Returns true if any of the output strings have been replaced, false otherwise.
An output left empty by the helper means "fall back to the FProperty's declared metadata".
```

<a id="sym-268234"></a>

## UE::MeshTerrain::GetSculptBrushSizeRange

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 160 · prototype

```
void UE::MeshTerrain::GetSculptBrushSizeRange(const UInteractiveTool * Tool,EBrushToolSizeType SizeType,TInterval<float> & OutUIRange,TInterval<float> & OutValueRange)
```

[Разбор связанной реализации](symbols-0269.md#sym-268172)

Комментарий исходника

```
Resolves the effective slider range for FBrushToolRadius given the active tool and which
mode (Adaptive vs World) is currently selected. Returns the defaults from the metadata when no
tool-specific override applies; otherwise returns a widened range tailored to the tool.
```

<a id="sym-268235"></a>

## UE::MeshTerrain::CreateEditorGizmoToggleWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 167 · prototype

```
bool UE::MeshTerrain::CreateEditorGizmoToggleWidget(FProperty * Prop,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,const EQuickPropertyDisplay DisplayType=EQuickPropertyDisplay::WidgetAndLabel)
```

[Разбор связанной реализации](symbols-0269.md#sym-268191)

Комментарий исходника

```
appends a toggle Widget for the bAllowEditorGizmo property to the provided Array
```

<a id="sym-268236"></a>

## UE::MeshTerrain::CreateShowGizmoToggleWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 171 · prototype

```
bool UE::MeshTerrain::CreateShowGizmoToggleWidget(FProperty * Prop,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,const EQuickPropertyDisplay DisplayType=EQuickPropertyDisplay::WidgetOnly)
```

[Разбор связанной реализации](symbols-0269.md#sym-268194)

Комментарий исходника

```
appends a toggle Widget for the bShowGizmo property to the provided Array
```

<a id="sym-268237"></a>

## UE::MeshTerrain::CreateChannelNameWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/MeshTerrainModeUtil.h, строка 177 · prototype

```
bool UE::MeshTerrain::CreateChannelNameWidget(FProperty * ChannelNameProperty,UObject * PropListOwner,TArray<FPropertyWidget> & WidgetsToAdd,UInteractiveTool * Tool,const EQuickPropertyDisplay DisplayType=EQuickPropertyDisplay::WidgetAndLabel)
```

[Разбор связанной реализации](symbols-0269.md#sym-268197)

Комментарий исходника

```
appends a Widget representing a MeshPartition::FChannelName property to the provided Array.
Renders a searchable combo box constrained to GetOptions values, with a toggle to switch to
free-text entry, matching the look of FToggleableConstraintNameCustomization.
```

<a id="sym-268238"></a>

## SModelingQuickSettingsWidget::SModelingQuickSettingsWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.cpp, строка 18 · function

```
SModelingQuickSettingsWidget::SModelingQuickSettingsWidget()
```

AST · строки 18–21

```
20 Записывает в QuickSettingsCustomizations значение MakeShared<UE::MeshTerrain::FModelingQuickPropertyCustomizations>(UE::MeshTerrain::FModelingQuickPropertyCustomizations())
```

<a id="sym-268239"></a>

## SModelingQuickSettingsWidget::Construct

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.cpp, строка 23 · function

```
void SModelingQuickSettingsWidget::Construct(const FArguments & InArgs)
```

AST · строки 23–56

```
25 Записывает в this->ToolShutdownButtons значение InArgs._ToolShutdownButtons
27 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ // This outer box is intended to constrain this overlay slot's width to: // SlotWidth = TotalWidth - ShutdownContainerSlotWidth. // This ensures that this overlay slot will clip before the ShutdownContainer. SNew(SBox) .Padding(this, &SModelingQuickSettingsWidget::ComputeContentPadding) [ SNew(SBox) .Clipping(EWidgetClipping::ClipToBounds) [ SAssignNew(Container, SHorizontalBox) ] ] ] + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SAssignNew(ShutdownContainer, SHorizontalBox) ] ]
```

<a id="sym-268240"></a>

## SModelingQuickSettingsWidget::SetActiveTool

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.cpp, строка 58 · function

```
void SModelingQuickSettingsWidget::SetActiveTool(UInteractiveTool * Tool)
```

AST · строки 58–129

```
60 Вызывает Container->ClearChildren()
61 Вызывает ShutdownContainer->ClearChildren()
64 Объявляет — const TSharedRef<SWidget> PropertiesButton = SNew(SCheckBox) .HAlign(HAlign_Center) .Style(FMeshTerrainModeStyle::Get().Get(), "QuickSettingsLargeButton") .IsChecked_Lambda([this]() { return bCurrentlyShowingDetailsView ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](const ECheckBoxState CheckState) { bCurrentlyShowingDetailsView = CheckState == ECheckBoxState::Checked; OnPropertiesButtonPressed.ExecuteIfBound(bCurrentlyShowingDetailsView); }) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .DesiredSizeOverride(FVector2D(20,20)) .Image(FAppStyle::GetBrush("EditorViewportToolBar.OptionsDropdown")) ] ];
89 Если (!ToolShutdownButtons.IsValid())
91   Записывает в ToolShutdownButtons значение SNullWidget::NullWidget
94 Операция — Container->AddSlot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) .AutoWidth() .Padding(6.f, 2.f, 8.f, 2.f) [ PropertiesButton ]
104 Объявляет — const TArray<UObject*> CurToolProperties = Tool->GetToolProperties(true);
105 Записывает в ActiveTool значение Tool
106 Вызывает AddToolPropertiesToWidget(CurToolProperties)
109 Операция — ShutdownContainer->AddSlot() .Padding(8.f, 2.f, 8.f, 2.f) .HAlign(HAlign_Center) .VAlign(VAlign_Fill) .AutoWidth() [ SNew(SSeparator) .Orientation(Orient_Vertical) .Thickness(1.f) .ColorAndOpacity(FStyleColors::Hover) .SeparatorImage(FAppStyle::GetBrush("ThinLine.Horizontal")) ]
121 Операция — ShutdownContainer->AddSlot() .Padding(4.f, 0.f, 2.f, 0.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ ToolShutdownButtons.ToSharedRef() ]
```

<a id="sym-268241"></a>

## SModelingQuickSettingsWidget::SetActiveTool::__anoncfe15a010102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.cpp, строка 69 · function

```
SModelingQuickSettingsWidget::SetActiveTool::__anoncfe15a010102()
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [this]
70 Возвращает bCurrentlyShowingDetailsView ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-268242"></a>

## SModelingQuickSettingsWidget::SetActiveTool::__anoncfe15a010202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.cpp, строка 73 · function

```
SModelingQuickSettingsWidget::SetActiveTool::__anoncfe15a010202(const ECheckBoxState CheckState)
```

Лямбда AST · строки 73–76

```
72 Захват лямбды — [this]
74 Записывает в bCurrentlyShowingDetailsView значение CheckState == ECheckBoxState::Checked
75 Вызывает OnPropertiesButtonPressed.ExecuteIfBound(bCurrentlyShowingDetailsView)
```

<a id="sym-268243"></a>

## SModelingQuickSettingsWidget::CreateDetailPanel

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.cpp, строка 132 · function

```
TSharedRef<SWidget> SModelingQuickSettingsWidget::CreateDetailPanel() const
```

Возвращает результат DetailsView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает DetailsView.ToSharedRef()
```

<a id="sym-268244"></a>

## SModelingQuickSettingsWidget::ComputeContentPadding

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.cpp, строка 137 · function

```
FMargin SModelingQuickSettingsWidget::ComputeContentPadding() const
```

AST · строки 137–144

```
139 Если (!ShutdownContainer.IsValid())
141   Возвращает FMargin(0.f)
143 Возвращает FMargin(0.f, 0.f, ShutdownContainer->GetDesiredSize().X, 0.f)
```

<a id="sym-268245"></a>

## SModelingQuickSettingsWidget::AddToolPropertiesToWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.cpp, строка 146 · function

```
void SModelingQuickSettingsWidget::AddToolPropertiesToWidget(const TArray<UObject * > & AllToolPropertySets) const
```

AST · строки 146–226

```
148 Объявляет — using namespace UE::MeshTerrain;
152 Объявляет — TMap<int, TArray<FPropertyWidget>> PriorityToWidgets;
155 Объявляет — auto DefaultHandleQuickSettingsProp = [this](FProperty* Prop, UObject* PropListOwner, TArray<FPropertyWidget>& Widgets) { // collect widgets for float props (represented by slider/SSpinBox) if (FFloatProperty* FloatProperty = CastField<FFloatProperty>(Prop)) { AddSliderWidget(FloatProperty, PropListOwner, Widgets); } // collect widgets for bool props (represented by checkbox) else if (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Prop)) { AddBoolWidget(BoolProperty, PropListOwner, Widgets, QuickSettingsCustomizations->GetBoolCustomizations()); } // collect widgets for enum props (represented by drop down menu) else if (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Prop)) { AddEnumWidget(EnumProperty, PropListOwner, Widgets); } };
176 Перебор — for (UObject* PropertySet : AllToolPropertySets)
179   Цикл — for (TFieldIterator<FProperty> PropIt(PropertySet->GetClass()); PropIt; ++PropIt)
181     Объявляет — FProperty* Property = *PropIt;
185     Вызывает CollectTaggedWidgetsRecursive(Property, PropertySet, TEXT("ModelingQuickSettings"), ActiveTool, PriorityToWidgets, DefaultHandleQuickSettingsProp, QuickSettingsCustomizations->GetCustomizations(), EQuickPropertyDisplay::WidgetAndLabel, QuickSettingsCustomizations->GetStructTypeCustomizations())
192 Вызывает PriorityToWidgets.KeySort(TLess<int>())
194 Объявляет — TArray<TArray<FPropertyWidget>> SortedWidgetArrays;
195 Вызывает PriorityToWidgets.GenerateValueArray(SortedWidgetArrays)
197 Объявляет — SHorizontalBox::FArguments PropsArgs;
200 Перебор — for (TArray<FPropertyWidget> WidgetArray : SortedWidgetArrays)
202   Перебор — for (const FPropertyWidget& Widget : WidgetArray)
204     Операция — PropsArgs + SHorizontalBox::Slot() .AutoWidth() [ Widget.WidgetRepresentation->AsShared() ]
213 Операция — Container->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(1.0f) [ // To ensure that the tool properties clip first as the widget is compressed. SNew(SBox) .HAlign(HAlign_Center) .Clipping(EWidgetClipping::ClipToBounds) [ SArgumentNew(PropsArgs, SHorizontalBox) ] ]
```

<a id="sym-268246"></a>

## SModelingQuickSettingsWidget::AddToolPropertiesToWidget::__anoncfe15a010302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.cpp, строка 157 · function

```
SModelingQuickSettingsWidget::AddToolPropertiesToWidget::__anoncfe15a010302(FProperty* Prop, UObject* PropListOwner, TArray<FPropertyWidget>& Widgets)
```

Лямбда AST · строки 157–173

```
156 Захват лямбды — [this]
159 Если (FFloatProperty* FloatProperty = CastField<FFloatProperty>(Prop))
161   Вызывает AddSliderWidget(FloatProperty, PropListOwner, Widgets)
164 Иначе
164   Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Prop))
166     Вызывает AddBoolWidget(BoolProperty, PropListOwner, Widgets, QuickSettingsCustomizations->GetBoolCustomizations())
169   Иначе
169     Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Prop))
171       Вызывает AddEnumWidget(EnumProperty, PropListOwner, Widgets)
```

<a id="sym-268247"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.h, строка 13 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPropertiesButtonPressed,bool)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPropertiesButtonPressed,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-268248"></a>

## SModelingQuickSettingsWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.h, строка 19 · function

```
SModelingQuickSettingsWidget::SLATE_BEGIN_ARGS(SModelingQuickSettingsWidget)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-268249"></a>

## SModelingQuickSettingsWidget::SLATE_ARGUMENT

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.h, строка 20 · prototype

```
SModelingQuickSettingsWidget::SLATE_ARGUMENT(TSharedPtr<SWidget>,ToolShutdownButtons)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-268250"></a>

## SModelingQuickSettingsWidget::SModelingQuickSettingsWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.h, строка 23 · prototype

```
SModelingQuickSettingsWidget::SModelingQuickSettingsWidget()
```

[Разбор связанной реализации](symbols-0269.md#sym-268238)

<a id="sym-268251"></a>

## SModelingQuickSettingsWidget::Construct

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.h, строка 25 · prototype

```
void SModelingQuickSettingsWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0269.md#sym-268239)

<a id="sym-268252"></a>

## SModelingQuickSettingsWidget::SetActiveTool

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.h, строка 28 · prototype

```
void SModelingQuickSettingsWidget::SetActiveTool(UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0269.md#sym-268240)

Комментарий исходника

```
Builds the ModelingQuickSettings widget based on the active tool & its properties
```

<a id="sym-268253"></a>

## SModelingQuickSettingsWidget::SetDetailsView

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.h, строка 31 · function

```
void SModelingQuickSettingsWidget::SetDetailsView(const TSharedPtr<IDetailsView> & InDetailsView)
```

Выполняет присваивание DetailsView из InDetailsView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в DetailsView значение InDetailsView
```

<a id="sym-268254"></a>

## SModelingQuickSettingsWidget::ShowingDetailsView

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.h, строка 35 · function

```
bool SModelingQuickSettingsWidget::ShowingDetailsView() const
```

AST · строки 35–35

```
35 Возвращает bCurrentlyShowingDetailsView
```

<a id="sym-268255"></a>

## SModelingQuickSettingsWidget::SetShowingDetailsView

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.h, строка 36 · function

```
void SModelingQuickSettingsWidget::SetShowingDetailsView(const bool bShowDetailsView)
```

Выполняет присваивание bCurrentlyShowingDetailsView из bShowDetailsView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в bCurrentlyShowingDetailsView значение bShowDetailsView
```

<a id="sym-268256"></a>

## SModelingQuickSettingsWidget::GetCustomizations

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.h, строка 39 · function

```
TSharedPtr<UE::MeshTerrain::FModelingQuickPropertyCustomizations> SModelingQuickSettingsWidget::GetCustomizations()
```

AST · строки 39–39

```
39 Возвращает QuickSettingsCustomizations
```

<a id="sym-268257"></a>

## SModelingQuickSettingsWidget::ComputeContentPadding

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.h, строка 44 · prototype

```
FMargin SModelingQuickSettingsWidget::ComputeContentPadding() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268244)

<a id="sym-268258"></a>

## SModelingQuickSettingsWidget::AddToolPropertiesToWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.h, строка 47 · prototype

```
void SModelingQuickSettingsWidget::AddToolPropertiesToWidget(const TArray<UObject * > &) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268245)

Комментарий исходника

```
add widgets to the Quick Settings Overlay for given tool properties
```

<a id="sym-268259"></a>

## SModelingQuickSettingsWidget::CreateDetailPanel

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/ModelingQuickSettingsWidget.h, строка 50 · prototype

```
TSharedRef<SWidget> SModelingQuickSettingsWidget::CreateDetailPanel() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268243)

Комментарий исходника

```
creates details panel from IDetailsView
```

<a id="sym-268260"></a>

## UE::MeshTerrain::SDetailsViewPropertiesSection::Construct

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SDetailsViewPropertiesSection.cpp, строка 15 · function

```
void UE::MeshTerrain::SDetailsViewPropertiesSection::Construct(const FArguments & InArgs)
```

Границы Ctags · строки 15–27

```
17 Записывает в OnSectionedDetailsPanelRequestRebuild значение InArgs._OnSectionedDetailsPanelRequestRebuild
19 Записывает в ActiveProperties значение MakeShared<TSet<FProperty*>>()
21 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SAssignNew(Container, SVerticalBox) ]
```

<a id="sym-268261"></a>

## UE::MeshTerrain::SDetailsViewPropertiesSection::UpdateActiveSection

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SDetailsViewPropertiesSection.cpp, строка 29 · function

```
void UE::MeshTerrain::SDetailsViewPropertiesSection::UpdateActiveSection(const TArray<FDetailsCategory> & NewActiveSection,const TSharedPtr<IDetailsView> & DetailsView)
```

Границы Ctags · строки 29–34

```
32 Записывает в ActiveSection значение NewActiveSection
33 Операция — DetailsView.IsValid() ? Rebuild(DetailsView) : Rebuild()
```

<a id="sym-268262"></a>

## UE::MeshTerrain::SDetailsViewPropertiesSection::Rebuild

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SDetailsViewPropertiesSection.cpp, строка 36 · function

```
void UE::MeshTerrain::SDetailsViewPropertiesSection::Rebuild()
```

Границы Ctags · строки 36–201

```
38 Вызывает Container->ClearChildren()
40 Если (ActiveSection.Num() > 0)
42   Операция — Container->AddSlot() .MaxHeight(1.0f) .Padding(0.f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(1.f) .ColorAndOpacity(FStyleColors::Background) .SeparatorImage(FAppStyle::GetBrush( "ThinLine.Horizontal" )) ]
55 Перебор — for (FDetailsCategory Category : ActiveSection)
58   Операция — Container->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoHeight() [ MakeCategoryHeader(Category.CategoryName).ToSharedRef() ]
67   Перебор — for (FPropertyDetails PropDetails : Category.Properties)
70     Объявляет — const FMeshTerrainCustomizationData* CustomizationData = FMeshTerrainDetailCustomizations::Get()->GetCustomizationData(PropDetails.PropOwner, PropDetails.Property);
72     Объявляет — TSharedRef<SWidget> Widget = SNullWidget::NullWidget;
75     Если (CustomizationData && CustomizationData->Type != EMeshTerrainCustomizationType::None && CustomizationData->DetailCustomization.IsBound())
77       Записывает в Widget значение CustomizationData->DetailCustomization.Execute(PropDetails.Property, PropDetails.PropOwner)
80     Иначе
82       Объявляет — FPropertyEditorModule& PropertyEditor = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
84       Объявляет — FSinglePropertyParams SinglePropertyParams;
85       Записывает в SinglePropertyParams.bHideResetToDefault значение true
86       Записывает в SinglePropertyParams.NamePlacement значение EPropertyNamePlacement::Hidden
88       Объявляет — TSharedRef<ISinglePropertyView> SinglePropertyView = PropertyEditor.CreateSingleProperty(PropDetails.PropOwner, PropDetails.Property->GetFName(), SinglePropertyParams).ToSharedRef();
89       Записывает в Widget значение SinglePropertyView
92     Объявляет — SHorizontalBox::FArguments PropertyRowArgs;
94     Если (!CustomizationData || CustomizationData->Type == EMeshTerrainCustomizationType::WidgetOnly || CustomizationData->Type == EMeshTerrainCustomizationType::None)
97       Операция — PropertyRowArgs + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .Padding(5.f, 4.f, 0.f, 4.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .WidthOverride(100.f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle( TEXT("DetailsView.CategoryFontStyle"))) .Justification(ETextJustify::Left) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Text( (PropDetails.Property->GetDisplayNameText())) ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Orientation(Orient_Vertical) .Thickness(1.f) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .Padding(5.f, 0.f, 5.f, 0.f) .HAlign(HAlign_Fill) [ Widget ] ] ]
139     Иначе
139       Если (CustomizationData->Type == EMeshTerrainCustomizationType::WholeRow)
141         Операция — PropertyRowArgs + SHorizontalBox::Slot() .AutoWidth() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .Padding(5.f, 0.f, 5.f, 0.f) .HAlign(HAlign_Fill) [ Widget ] ] ]
159     Операция — Container->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoHeight() [ SNew(SBorder) .BorderImage( FAppStyle::Get().GetBrush("ToolPanel.DarkGroupBorder")) .BorderBackgroundColor(FSlateColor(FLinearColor::White)) .Padding(0.f) .Visibility_Lambda([this, PropDetails]() { const FMeshTerrainEditConditionData* EditConditionData = FMeshTerrainDetailCustomizations::Get()->GetEditCondition(PropDetails.PropOwner, PropDetails.Property); // if there is no edit condition, show the property as normal if (!EditConditionData) { return EVisibility::Visible; } const bool EditConditionResult = EditConditionData->EditCondition.Execute(PropDetails.Property, PropDetails.PropOwner); // if the EditCondition is true and EditConditionHides, hide the entire property if (!EditConditionResult && EditConditionData->bEditConditionHides) { return EVisibility::Collapsed; } // if the EditCondition is true and EditCondition does NOT hide, grey out the property if (!EditConditionResult && !EditConditionData->bEditConditionHides) { return EVisibility::HitTestInvisible; } // otherwise, there is an EditCondition and it is true (property can be edited) return EVisibility::Visible; }) [ SArgumentNew(PropertyRowArgs, SHorizontalBox) ] ]
```

<a id="sym-268263"></a>

## UE::MeshTerrain::SDetailsViewPropertiesSection::Rebuild::__anon2f2721f60102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SDetailsViewPropertiesSection.cpp, строка 169 · function

```
UE::MeshTerrain::SDetailsViewPropertiesSection::Rebuild::__anon2f2721f60102()
```

Лямбда AST · строки 169–194

```
168 Захват лямбды — [this, PropDetails]
170 Объявляет — const FMeshTerrainEditConditionData* EditConditionData = FMeshTerrainDetailCustomizations::Get()->GetEditCondition(PropDetails.PropOwner, PropDetails.Property);
173 Если (!EditConditionData)
175   Возвращает EVisibility::Visible
178 Объявляет — const bool EditConditionResult = EditConditionData->EditCondition.Execute(PropDetails.Property, PropDetails.PropOwner);
181 Если (!EditConditionResult && EditConditionData->bEditConditionHides)
183   Возвращает EVisibility::Collapsed
186 Если (!EditConditionResult && !EditConditionData->bEditConditionHides)
188   Возвращает EVisibility::HitTestInvisible
192 Возвращает EVisibility::Visible
```

<a id="sym-268264"></a>

## UE::MeshTerrain::SDetailsViewPropertiesSection::Rebuild

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SDetailsViewPropertiesSection.cpp, строка 203 · function

```
void UE::MeshTerrain::SDetailsViewPropertiesSection::Rebuild(TSharedPtr<IDetailsView> DetailsView)
```

Границы Ctags · строки 203–248

```
205 Если (!ActiveProperties)
207   Завершает вызов без значения
210 Вызывает Container->ClearChildren()
211 Вызывает ActiveProperties->Empty()
213 Если (ActiveSection.Num() > 0)
215   Операция — Container->AddSlot() .MaxHeight(1.0f) .Padding(0.f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(1.f) .ColorAndOpacity(FStyleColors::Background) .SeparatorImage(FAppStyle::GetBrush( "ThinLine.Horizontal" )) ]
228 Перебор — for (FDetailsCategory Category : ActiveSection)
231   Перебор — for (FPropertyDetails PropDetails : Category.Properties)
233     Вызывает ActiveProperties->Add(PropDetails.Property)
236 Вызывает OnSectionedDetailsPanelRequestRebuild.ExecuteIfBound()
238 Если (DetailsView.IsValid() && ActiveSection.Num() > 0)
240   Операция — Container->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoHeight() [ DetailsView.ToSharedRef() ]
```

<a id="sym-268265"></a>

## UE::MeshTerrain::SDetailsViewPropertiesSection::MakeCategoryHeader

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SDetailsViewPropertiesSection.cpp, строка 250 · function

```
TSharedPtr<SWidget> UE::MeshTerrain::SDetailsViewPropertiesSection::MakeCategoryHeader(const FName CategoryName)
```

Границы Ctags · строки 250–307

```
252 Возвращает SNew(SVerticalBox) // TODO : replace these separators with outline in border brush ? + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(1.f) .ColorAndOpacity(FStyleColors::Background) .SeparatorImage(FAppStyle::GetBrush( "ThinLine.Horizontal" )) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage( FAppStyle::Get().GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FSlateColor(FLinearColor::White)) .Padding(0.0f) [ SNew(SBox) .MinDesiredHeight(26.0f) [ SNew(SHorizontalBox) // TODO add dropdown arrow and functionality /*+ SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .Image( FAppStyle::GetBrush(TEXT("AnimEditor.RefreshButton")) ) // random icon ]*/ + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) .FillWidth(1) [ SNew(STextBlock) .Text(FText::FromName(CategoryName)) .Font(FAppStyle::GetFontStyle(TEXT("MenuItem.Font"))) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(1.f) .ColorAndOpacity(FStyleColors::Background) .SeparatorImage(FAppStyle::GetBrush( "ThinLine.Horizontal" )) ]
```

<a id="sym-268266"></a>

## UE::MeshTerrain::SDetailsViewPropertiesSection::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SDetailsViewPropertiesSection.h, строка 17 · function

```
UE::MeshTerrain::SDetailsViewPropertiesSection::SLATE_BEGIN_ARGS(SDetailsViewPropertiesSection)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-268267"></a>

## UE::MeshTerrain::SDetailsViewPropertiesSection::SLATE_EVENT

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SDetailsViewPropertiesSection.h, строка 18 · function

```
UE::MeshTerrain::SDetailsViewPropertiesSection::SLATE_EVENT(FSimpleDelegate,OnSectionedDetailsPanelRequestRebuild)
```

Границы Ctags · строки 18–21

```
21 Пустое тело функции.
```

<a id="sym-268268"></a>

## UE::MeshTerrain::SDetailsViewPropertiesSection::Construct

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SDetailsViewPropertiesSection.h, строка 23 · prototype

```
void UE::MeshTerrain::SDetailsViewPropertiesSection::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0269.md#sym-268260)

<a id="sym-268269"></a>

## UE::MeshTerrain::SDetailsViewPropertiesSection::UpdateActiveSection

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SDetailsViewPropertiesSection.h, строка 26 · prototype

```
void UE::MeshTerrain::SDetailsViewPropertiesSection::UpdateActiveSection(const TArray<FDetailsCategory> & NewActiveSection,const TSharedPtr<IDetailsView> & DetailsView)
```

[Разбор связанной реализации](symbols-0269.md#sym-268261)

Комментарий исходника

```
Update the currently active section and refresh the widget to reflect it
```

<a id="sym-268270"></a>

## UE::MeshTerrain::SDetailsViewPropertiesSection::GetActiveProperties

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SDetailsViewPropertiesSection.h, строка 29 · function

```
TSharedPtr<TSet<FProperty * >> UE::MeshTerrain::SDetailsViewPropertiesSection::GetActiveProperties() const
```

AST · строки 29–29

```
29 Возвращает ActiveProperties
```

<a id="sym-268271"></a>

## UE::MeshTerrain::SDetailsViewPropertiesSection::MakeCategoryHeader

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SDetailsViewPropertiesSection.h, строка 39 · prototype

```
TSharedPtr<SWidget> UE::MeshTerrain::SDetailsViewPropertiesSection::MakeCategoryHeader(const FName CategoryName)
```

[Разбор связанной реализации](symbols-0269.md#sym-268265)

Комментарий исходника

```
creates a widget representation of the Category Header
```

<a id="sym-268272"></a>

## UE::MeshTerrain::SDetailsViewPropertiesSection::Rebuild

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SDetailsViewPropertiesSection.h, строка 42 · prototype

```
void UE::MeshTerrain::SDetailsViewPropertiesSection::Rebuild()
```

[Разбор связанной реализации](symbols-0269.md#sym-268262)

Комментарий исходника

```
refresh the widget
```

<a id="sym-268273"></a>

## UE::MeshTerrain::SDetailsViewPropertiesSection::Rebuild

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SDetailsViewPropertiesSection.h, строка 43 · prototype

```
void UE::MeshTerrain::SDetailsViewPropertiesSection::Rebuild(TSharedPtr<IDetailsView> DetailsView)
```

[Разбор связанной реализации](symbols-0269.md#sym-268264)

<a id="sym-268274"></a>

## UE::MeshTerrain::SPlaceableItemThumbnail::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SPlaceableItemEntry.cpp, строка 46 · function

```
UE::MeshTerrain::SPlaceableItemThumbnail::SLATE_BEGIN_ARGS(SPlaceableItemThumbnail)
```

AST · строки 46–52

```
47 Инициализирует — : _Width( 32 ) , _Height( 32 ) , _AlwaysUseGenericThumbnail( false ) , _AssetTypeColorOverride() , _CustomIconBrush( nullptr )
52 Пустое тело функции.
```

<a id="sym-268275"></a>

## UE::MeshTerrain::SPlaceableItemThumbnail::SLATE_ARGUMENT

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SPlaceableItemEntry.cpp, строка 54 · function

```
UE::MeshTerrain::SPlaceableItemThumbnail::SLATE_ARGUMENT(uint32,Width)
```

Границы Ctags · строки 54–95

```
70 Записывает в Asset значение InAsset
72 Объявляет — TSharedPtr<FAssetThumbnailPool> ThumbnailPool = UThumbnailManager::Get().GetSharedThumbnailPool();
74 Записывает в Thumbnail значение MakeShareable(new FAssetThumbnail(Asset, InArgs._Width, InArgs._Height, ThumbnailPool))
76 Объявляет — TSharedPtr<SImage> ThumbnailImage;
79 Объявляет — TWeakObjectPtr<UClass> ThumbnailClass = MakeWeakObjectPtr( const_cast<UClass*>( FClassIconFinder::GetIconClassForAssetData( Asset, &bIsClassType ) ) );
80 Объявляет — const FName AssetClassName = Asset.AssetClassPath.GetAssetName();
81 Объявляет — const FName DefaultThumbnail = bIsClassType ? NAME_None : FName( *FString::Printf( TEXT("ClassThumbnail.%s"), *AssetClassName.ToString() ) );
82 Объявляет — const FSlateBrush* ThumbnailBrush = !InArgs._ClassThumbnailBrushOverride.IsNone() ? FClassIconFinder::FindThumbnailForClass( nullptr, InArgs._ClassThumbnailBrushOverride ) : FClassIconFinder::FindThumbnailForClass( ThumbnailClass.Get(), DefaultThumbnail );
86 Если ( InArgs._CustomIconBrush )
88   Записывает в ThumbnailBrush значение InArgs._CustomIconBrush
91 Операция — ChildSlot [ SAssignNew( ThumbnailImage, SImage ).Image( ThumbnailBrush ) ]
```

<a id="sym-268276"></a>

## UE::MeshTerrain::SPlaceableItemEntry::Construct

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SPlaceableItemEntry.cpp, строка 106 · function

```
void UE::MeshTerrain::SPlaceableItemEntry::Construct(const FArguments & InArgs,const TSharedPtr<const FPlaceableItem> & InItem)
```

AST · строки 106–256

```
108 Записывает в IconSize значение InArgs._IconSize.Get()
109 Записывает в Font значение InArgs._Font
110 Записывает в OnGetMenuContent значение InArgs._OnGetMenuContent
111 Записывает в bIsPressed значение false
113 Записывает в Item значение InItem
115 Объявляет — TSharedPtr< SHorizontalBox > ActorType = SNew( SHorizontalBox );
117 Объявляет — const bool bIsClass = Item->AssetData.GetClass() == UClass::StaticClass();
118 Объявляет — const bool bIsActor = bIsClass ? CastChecked<UClass>(Item->AssetData.GetAsset())->IsChildOf(AActor::StaticClass()) : false;
120 Объявляет — AActor* DefaultActor = nullptr;
121 Если (Item->Factory != nullptr)
123   Записывает в DefaultActor значение Item->Factory->GetDefaultActor(Item->AssetData)
125 Иначе
125   Если (bIsActor)
127     Записывает в DefaultActor значение CastChecked<AActor>(CastChecked<UClass>(Item->AssetData.GetAsset())->GetDefaultObject(false))
130 Объявляет — TSharedPtr<IToolTip> AssetEntryToolTip;
131 Объявляет — constexpr bool bItemInternalsInTooltip = false;
132 Если (bItemInternalsInTooltip)
134   Записывает в AssetEntryToolTip значение FSlateApplicationBase::Get().MakeToolTip( FText::Format(LOCTEXT("ItemInternalsTooltip", "Native Name: {0}\nAsset Path: {1}\nFactory Class: {2}"), FText::FromString(Item->NativeName), FText::FromString(Item->AssetData.GetObjectPathString()), FText::FromString(Item->Factory ? Item->Factory->GetClass()->GetName() : TEXT("None"))))
141 Объявляет — UClass* DocClass = nullptr;
142 Если (DefaultActor != nullptr)
144   Записывает в DocClass значение DefaultActor->GetClass()
145   Если (!AssetEntryToolTip)
147     Записывает в AssetEntryToolTip значение FEditorClassUtils::GetTooltip(DefaultActor->GetClass())
151 Если (!AssetEntryToolTip)
153   Записывает в AssetEntryToolTip значение IDocumentation::Get()->CreateToolTip(Item->DisplayName, nullptr, "Shared/Types/AssetEntries", Item->DisplayName.ToString())
156 Объявляет — const FButtonStyle& ButtonStyle = FAppStyle::GetWidgetStyle<FButtonStyle>( "PlacementBrowser.Asset" );
158 Записывает в NormalImage значение &ButtonStyle.Normal
159 Записывает в HoverImage значение &ButtonStyle.Hovered
160 Записывает в PressedImage значение &ButtonStyle.Pressed
162 Объявляет — float TextFillWidth = 0.99f;
163 Объявляет — const FMargin DragHandlePadding{ 0.f,0.f,8.f, 0.f };
165 Объявляет — FMargin WholeAssetPadding{ 8.f, 2.f, 12.f, 2.f };
166 Объявляет — const FSlateBrush* WholeAssetBackgroundBrush{ FAppStyle::Get().GetBrush( "PlacementBrowser.Asset.Background" ) };
167 Объявляет — FMargin ThumbnailBoxPadding{ 8.f ,4.f,8.f, 4.f };
168 Объявляет — FMargin AssetTextPadding{ 9, 0, 0, 1 };
169 Объявляет — TSharedRef<SWidget> DraggableAssetEndWidget = SNullWidget::NullWidget;
171 Записывает в WholeAssetPadding значение 0
172 Записывает в WholeAssetBackgroundBrush значение FAppStyle::Get().GetBrush("PlacementBrowser.Asset.ThumbnailBackground")
173 Записывает в ThumbnailBoxPadding значение FMargin{ 4.f,4.f,0.f, 4.f }
174 Записывает в AssetTextPadding значение FMargin{ 4, 0, 8, 1 }
175 Записывает в DraggableAssetEndWidget значение SNew(SBox) .Padding( DragHandlePadding ) [ SNew(SImage).Image( FAppStyle::GetBrush("VerticalBoxDragIndicatorShort") ) ]
181 Объявляет — const FSlateBrush* CustomIconBrush = nullptr;
182 Если ( Item->DragHandler.IsValid() && Item->DragHandler->IconBrush )
184   Записывает в CustomIconBrush значение Item->DragHandler->IconBrush
187 Операция — ChildSlot .Padding( WholeAssetPadding ) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .BorderImage( WholeAssetBackgroundBrush) .Cursor( EMouseCursor::GrabHand ) .ToolTip( AssetEntryToolTip ) .Padding(0) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .Padding( ThumbnailBoxPadding ) .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew( SBox ) .WidthOverride( IconSize.X ) .HeightOverride( IconSize.Y ) [ SNew( SPlaceableItemThumbnail, Item->AssetData ) .ClassThumbnailBrushOverride( Item->ClassThumbnailBrushOverride ) .AlwaysUseGenericThumbnail( Item->bAlwaysUseGenericThumbnail ) .AssetTypeColorOverride( FLinearColor::Transparent ) .CustomIconBrush( CustomIconBrush ) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .Padding(0) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("PlacementBrowser.Asset.LabelBack")) [ SNew( SHorizontalBox) +SHorizontalBox::Slot() .FillContentWidth( TextFillWidth ) .Padding( AssetTextPadding ) .VAlign(VAlign_Center) [ SNew( STextBlock ) .TextStyle( FAppStyle::Get(), "PlacementBrowser.Asset.Name" ) .Text( Item->DisplayName ) .Font(Font) .OverflowPolicy( ETextOverflowPolicy::Ellipsis ) .HighlightText( InArgs._HighlightText ) ] + SHorizontalBox::Slot() .VAlign( VAlign_Center ) .AutoWidth() [ DraggableAssetEndWidget ] ] ] ] ] + SOverlay::Slot() [ SNew(SBorder) .BorderImage( this, &SPlaceableItemEntry::GetBorder ) .Cursor( EMouseCursor::GrabHand ) .ToolTip( AssetEntryToolTip ) ] ]
```

<a id="sym-268277"></a>

## UE::MeshTerrain::SPlaceableItemEntry::OnMouseButtonDown

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SPlaceableItemEntry.cpp, строка 258 · function

```
FReply UE::MeshTerrain::SPlaceableItemEntry::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 258–280

```
260 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
262   Записывает в bIsPressed значение true
263   Возвращает FReply::Handled().DetectDrag( SharedThis( this ), MouseEvent.GetEffectingButton() )
267 Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton )
269   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
270   Вызывает FSlateApplication::Get().PushMenu( AsShared(), WidgetPath, OnGetMenuContent.IsBound() ? OnGetMenuContent.Execute() : SNullWidget::NullWidget, MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu ) )
277   Возвращает FReply::Handled()
279 Возвращает FReply::Unhandled()
```

<a id="sym-268278"></a>

## UE::MeshTerrain::SPlaceableItemEntry::OnMouseButtonUp

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SPlaceableItemEntry.cpp, строка 282 · function

```
FReply UE::MeshTerrain::SPlaceableItemEntry::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 282–290

```
284 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
286   Записывает в bIsPressed значение false
289 Возвращает FReply::Unhandled()
```

<a id="sym-268279"></a>

## UE::MeshTerrain::SPlaceableItemEntry::OnDragDetected

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SPlaceableItemEntry.cpp, строка 292 · function

```
FReply UE::MeshTerrain::SPlaceableItemEntry::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 292–313

```
294 Записывает в bIsPressed значение false
296 Если (FEditorDelegates::OnAssetDragStarted.IsBound())
298   Объявляет — TArray<FAssetData> DraggedAssetDatas;
299   Вызывает DraggedAssetDatas.Add( Item->AssetData )
300   Вызывает FEditorDelegates::OnAssetDragStarted.Broadcast( DraggedAssetDatas, Item->Factory )
301   Возвращает FReply::Handled()
304 Если ( MouseEvent.IsMouseButtonDown( EKeys::LeftMouseButton ) )
306   Если ( Item->DragHandler.IsValid() && Item->DragHandler->GetContentToDrag.IsBound() )
308     Возвращает FReply::Handled().BeginDragDrop( Item->DragHandler->GetContentToDrag.Execute() )
310   Возвращает FReply::Handled().BeginDragDrop(FAssetDragDropOp::New(Item->AssetData, Item->AssetFactory))
312 Возвращает FReply::Handled()
```

<a id="sym-268280"></a>

## UE::MeshTerrain::SPlaceableItemEntry::IsPressed

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SPlaceableItemEntry.cpp, строка 315 · function

```
bool UE::MeshTerrain::SPlaceableItemEntry::IsPressed() const
```

AST · строки 315–318

```
317 Возвращает bIsPressed
```

<a id="sym-268281"></a>

## UE::MeshTerrain::SPlaceableItemEntry::GetBorder

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SPlaceableItemEntry.cpp, строка 320 · function

```
const FSlateBrush * UE::MeshTerrain::SPlaceableItemEntry::GetBorder() const
```

AST · строки 320–323

```
322 Возвращает IsPressed() ? PressedImage : IsHovered() ? HoverImage : NormalImage
```

<a id="sym-268282"></a>

## UE::MeshTerrain::SPlaceableItemEntry::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SPlaceableItemEntry.h, строка 34 · function

```
UE::MeshTerrain::SPlaceableItemEntry::SLATE_BEGIN_ARGS(SPlaceableItemEntry)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-268283"></a>

## UE::MeshTerrain::SPlaceableItemEntry::SLATE_ATTRIBUTE

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SPlaceableItemEntry.h, строка 35 · prototype

```
UE::MeshTerrain::SPlaceableItemEntry::SLATE_ATTRIBUTE(FVector2D,IconSize)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-268284"></a>

## UE::MeshTerrain::SPlaceableItemEntry::OnMouseButtonDown

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SPlaceableItemEntry.h, строка 44 · prototype

```
FReply UE::MeshTerrain::SPlaceableItemEntry::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0269.md#sym-268277)

<a id="sym-268285"></a>

## UE::MeshTerrain::SPlaceableItemEntry::OnMouseButtonUp

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SPlaceableItemEntry.h, строка 45 · prototype

```
FReply UE::MeshTerrain::SPlaceableItemEntry::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0269.md#sym-268278)

<a id="sym-268286"></a>

## UE::MeshTerrain::SPlaceableItemEntry::OnDragDetected

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SPlaceableItemEntry.h, строка 46 · prototype

```
FReply UE::MeshTerrain::SPlaceableItemEntry::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0269.md#sym-268279)

<a id="sym-268287"></a>

## UE::MeshTerrain::SPlaceableItemEntry::IsPressed

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SPlaceableItemEntry.h, строка 48 · prototype

```
bool UE::MeshTerrain::SPlaceableItemEntry::IsPressed() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268280)

<a id="sym-268288"></a>

## UE::MeshTerrain::SPlaceableItemEntry::GetBorder

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SPlaceableItemEntry.h, строка 57 · prototype

```
const FSlateBrush * UE::MeshTerrain::SPlaceableItemEntry::GetBorder() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268281)

<a id="sym-268289"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSectionedDetailsViewWidget.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogMeshTerrain)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-268290"></a>

## UE::MeshTerrain::SSectionedDetailsViewWidget::Construct

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSectionedDetailsViewWidget.cpp, строка 20 · function

```
void UE::MeshTerrain::SSectionedDetailsViewWidget::Construct(const FArguments & InArgs)
```

Границы Ctags · строки 20–31

```
22 Записывает в this->ToolShutdownButtons значение InArgs._ToolShutdownButtons
23 Записывает в this->CloseDetailsViewButton значение InArgs._CloseDetailsViewButton
25 Операция — ChildSlot .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SAssignNew(Container, SVerticalBox) ]
```

<a id="sym-268291"></a>

## UE::MeshTerrain::SSectionedDetailsViewWidget::SetActiveTool

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSectionedDetailsViewWidget.cpp, строка 33 · function

```
void UE::MeshTerrain::SSectionedDetailsViewWidget::SetActiveTool(UInteractiveTool * Tool,const FSlateBrush * ActiveToolIcon,FText ActiveToolName,bool bDisplayToolShutdownButtons)
```

Границы Ctags · строки 33–279

```
36 Вызывает Container->ClearChildren()
37 Вызывает AllSections.Empty()
38 Записывает в ActiveSection значение NAME_None
40 Если (!ToolShutdownButtons.IsValid())
42   Записывает в ToolShutdownButtons значение SNullWidget::NullWidget
45 Если (!CloseDetailsViewButton.IsValid())
47   Записывает в CloseDetailsViewButton значение SNullWidget::NullWidget
50 Объявляет — SHorizontalBox::FArguments HeaderArgs;
52 Операция — HeaderArgs +SHorizontalBox::Slot() .AutoWidth() .FillWidth(1.0f) .HAlign(HAlign_Left) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SImage) .Image(ActiveToolIcon) .DesiredSizeOverride(FVector2D(20, 20)) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.f, 0.f, 4.f, 0.f) [ SNew(STextBlock) .Text(ActiveToolName) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Clipping(EWidgetClipping::ClipToBounds) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 12)) ] ]
82 Если (bDisplayToolShutdownButtons)
84   Операция — HeaderArgs +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ ToolShutdownButtons.ToSharedRef() ]
93 Иначе
95   Операция — HeaderArgs +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ CloseDetailsViewButton.ToSharedRef() ]
105 Операция — Container->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .AutoHeight() .Padding(8.f, 4.f, 2.f, 4.f) [ SArgumentNew(HeaderArgs, SHorizontalBox) ]
113 Операция — Container->AddSlot() .MaxHeight(1.0f) .Padding(0.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(1.f) .ColorAndOpacity(FStyleColors::Background) .SeparatorImage(FAppStyle::GetBrush( "ThinLine.Horizontal" )) ]
127 Объявляет — const TArray<UObject*> CurToolProperties = Tool->GetToolProperties(true);
130 Перебор — for (UObject* PropertySet : CurToolProperties)
132   Объявляет — TMap<FName, TArray<FPropertyDetails>> CatToProps;
135   Цикл — for (TFieldIterator<FProperty> PropIt(PropertySet->GetClass()); PropIt; ++PropIt)
137     Объявляет — FProperty* Property = *PropIt;
138     Объявляет — FName CatName = FObjectEditorUtils::GetCategoryFName(Property);
141     Если (CatToProps.Contains(CatName))
143       Вызывает CatToProps.Find(CatName)->Add(FPropertyDetails(Property, PropertySet))
145     Иначе
147       Объявляет — TArray<FPropertyDetails> CatProps;
148       Вызывает CatProps.Add(FPropertyDetails(Property, PropertySet))
149       Вызывает CatToProps.Add(CatName,CatProps)
154   Объявляет — FMeshTerrainDetailsSections* SectionsInfo = FMeshTerrainDetailsSections::Get();
155   Объявляет — FName PropSetName = FName(PropertySet->GetFName().GetPlainNameString());
156   Объявляет — TMap<FName,FName> SectionMap = SectionsInfo->GetSectionMappings(PropSetName);
159   Объявляет — TArray<FName> DefinedCategoryNames;
160   Вызывает SectionMap.GenerateKeyArray(DefinedCategoryNames)
163   Цикл — for (TMap<FName, TArray<FPropertyDetails>>::TConstIterator CategoryIterator(CatToProps); CategoryIterator; ++CategoryIterator)
165     Объявляет — FDetailsCategory NewCategory = FDetailsCategory(CategoryIterator.Key(), CategoryIterator.Value());
168     Вызывает AllCategories.Add(NewCategory)
171     Если (DefinedCategoryNames.Contains(CategoryIterator.Key()))
173       Объявляет — FName CategoryName = NewCategory.CategoryName;
174       Объявляет — FName TabName = *SectionMap.Find(CategoryName);
177       Если (!AllSections.Contains(TabName))
179         Объявляет — TArray<FDetailsCategory> CategoryArr;
180         Вызывает CategoryArr.Add(NewCategory)
181         Вызывает AllSections.Add(TabName, CategoryArr)
184       Иначе
186         Вызывает AllSections.Find(TabName)->Add(NewCategory)
190   Если (SectionMap.Num() == 0)
192     Вызывает UE_LOGF(LogMeshTerrain, Warning, "Property Set '%ls' was not found in Section mappings.", *PropSetName.ToString())
198 Если (AllSections.Num() != 1)
200   Вызывает AllSections.Add(FName("ALL_SECTIONS"), AllCategories)
204 Объявляет — SHorizontalBox::FArguments SectionsToolbar;
206 Цикл — for (TMap<FName, TArray<FDetailsCategory>>::TConstIterator SectionIt(AllSections); SectionIt; ++SectionIt)
208   Объявляет — const FName SectionName = SectionIt.Key();
209   Объявляет — TFunction<ECheckBoxState()> IsCheckedFunc = [this, SectionName]() { if (ActiveSection == SectionName) { return ECheckBoxState::Checked; } return ECheckBoxState::Unchecked; };
217   Объявляет — TFunction<void(const ECheckBoxState)> OnCheckStateChangedFunc = [this, SectionName](const ECheckBoxState NewState) { if (ActiveSection == SectionName) { ActiveSection = NAME_None; } else { ActiveSection = SectionName; } RebuildPropertiesSection(); };
231   Операция — SectionsToolbar + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SNew(SCheckBox) .Style(FMeshTerrainModeStyle::Get().Get(), "DetailsViewTabButton") .HAlign(HAlign_Center) .Padding(0.f) .Style(FMeshTerrainModeStyle::Get().Get(), "DetailsViewToggleButton") .IsChecked_Lambda(MoveTemp(IsCheckedFunc)) .OnCheckStateChanged_Lambda(MoveTemp(OnCheckStateChangedFunc)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(4.0) .AutoHeight() [ SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .Image(FMeshTerrainModeStyle::Get()->GetBrush( FName(TEXT("SectionHeader.") + SectionIt.Key().ToString()))) .DesiredSizeOverride(FVector2D(16, 16)) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
261 Операция — Container->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .Padding(4.0f) [ SArgumentNew(SectionsToolbar, SHorizontalBox) ]
270 Операция — Container->AddSlot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(PropertiesSection, SDetailsViewPropertiesSection) .OnSectionedDetailsPanelRequestRebuild(OnSectionedDetailsPanelRequestRebuild) ]
278 Вызывает RebuildPropertiesSection()
```

<a id="sym-268292"></a>

## UE::MeshTerrain::SSectionedDetailsViewWidget::SetActiveTool::__anonbd540c760102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSectionedDetailsViewWidget.cpp, строка 210 · function

```
UE::MeshTerrain::SSectionedDetailsViewWidget::SetActiveTool::__anonbd540c760102()
```

Лямбда AST · строки 210–216

```
209 Захват лямбды — [this, SectionName]
211 Если (ActiveSection == SectionName)
213   Возвращает ECheckBoxState::Checked
215 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-268293"></a>

## UE::MeshTerrain::SSectionedDetailsViewWidget::SetActiveTool::__anonbd540c760202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSectionedDetailsViewWidget.cpp, строка 218 · function

```
UE::MeshTerrain::SSectionedDetailsViewWidget::SetActiveTool::__anonbd540c760202(const ECheckBoxState NewState)
```

Лямбда AST · строки 218–228

```
217 Захват лямбды — [this, SectionName]
219 Если (ActiveSection == SectionName)
221   Записывает в ActiveSection значение NAME_None
223 Иначе
225   Записывает в ActiveSection значение SectionName
227 Вызывает RebuildPropertiesSection()
```

<a id="sym-268294"></a>

## UE::MeshTerrain::SSectionedDetailsViewWidget::GetActiveProperties

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSectionedDetailsViewWidget.cpp, строка 281 · function

```
TSharedPtr<TSet<FProperty * >> UE::MeshTerrain::SSectionedDetailsViewWidget::GetActiveProperties() const
```

Границы Ctags · строки 281–288

```
283 Если (!PropertiesSection)
285   Возвращает nullptr
287 Возвращает PropertiesSection->GetActiveProperties()
```

<a id="sym-268295"></a>

## UE::MeshTerrain::SSectionedDetailsViewWidget::RebuildPropertiesSection

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSectionedDetailsViewWidget.cpp, строка 290 · function

```
void UE::MeshTerrain::SSectionedDetailsViewWidget::RebuildPropertiesSection()
```

Границы Ctags · строки 290–303

```
292 Объявляет — TArray<FDetailsCategory> ActiveCategories;
293 Если (ActiveSection == NAME_None)
295   Записывает в ActiveCategories значение TArray<FDetailsCategory>()
297 Иначе
299   Записывает в ActiveCategories значение *AllSections.Find(ActiveSection)
302 Вызывает PropertiesSection->UpdateActiveSection(ActiveCategories, DetailsView)
```

<a id="sym-268296"></a>

## UE::MeshTerrain::SSectionedDetailsViewWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSectionedDetailsViewWidget.h, строка 40 · function

```
UE::MeshTerrain::SSectionedDetailsViewWidget::SLATE_BEGIN_ARGS(SSectionedDetailsViewWidget)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-268297"></a>

## UE::MeshTerrain::SSectionedDetailsViewWidget::SLATE_ARGUMENT

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSectionedDetailsViewWidget.h, строка 41 · prototype

```
UE::MeshTerrain::SSectionedDetailsViewWidget::SLATE_ARGUMENT(TSharedPtr<SWidget>,ToolShutdownButtons)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-268298"></a>

## UE::MeshTerrain::SSectionedDetailsViewWidget::SSectionedDetailsViewWidget

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSectionedDetailsViewWidget.h, строка 45 · function

```
UE::MeshTerrain::SSectionedDetailsViewWidget::SSectionedDetailsViewWidget()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-268299"></a>

## UE::MeshTerrain::SSectionedDetailsViewWidget::Construct

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSectionedDetailsViewWidget.h, строка 47 · prototype

```
void UE::MeshTerrain::SSectionedDetailsViewWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0269.md#sym-268290)

<a id="sym-268300"></a>

## UE::MeshTerrain::SSectionedDetailsViewWidget::SetActiveTool

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSectionedDetailsViewWidget.h, строка 50 · prototype

```
void UE::MeshTerrain::SSectionedDetailsViewWidget::SetActiveTool(UInteractiveTool * Tool,const FSlateBrush * ActiveToolIcon,FText ActiveToolName,bool bDisplayToolShutdownButtons=true)
```

[Разбор связанной реализации](symbols-0269.md#sym-268291)

Комментарий исходника

```
Builds the SSectionedDetailsView widget based on the active tool & its properties
```

<a id="sym-268301"></a>

## UE::MeshTerrain::SSectionedDetailsViewWidget::SetDetailsView

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSectionedDetailsViewWidget.h, строка 53 · function

```
void UE::MeshTerrain::SSectionedDetailsViewWidget::SetDetailsView(const TSharedPtr<IDetailsView> & InDetailsView)
```

Выполняет присваивание DetailsView из InDetailsView. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в DetailsView значение InDetailsView
```

<a id="sym-268302"></a>

## UE::MeshTerrain::SSectionedDetailsViewWidget::GetActiveProperties

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSectionedDetailsViewWidget.h, строка 57 · prototype

```
TSharedPtr<TSet<FProperty * >> UE::MeshTerrain::SSectionedDetailsViewWidget::GetActiveProperties() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268294)

Комментарий исходника

```
Return a set of properties which are 'active' and should be displayed. A property is 'active' if it falls
under a category that is currently 'active' (or all categories are active)
```

<a id="sym-268303"></a>

## UE::MeshTerrain::SSectionedDetailsViewWidget::RebuildPropertiesSection

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSectionedDetailsViewWidget.h, строка 66 · prototype

```
void UE::MeshTerrain::SSectionedDetailsViewWidget::RebuildPropertiesSection()
```

[Разбор связанной реализации](symbols-0269.md#sym-268295)

Комментарий исходника

```
Force a rebuild of this Properties section, when tool or active category changes
```

<a id="sym-268304"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSectionedDetailsViewWidget.h, строка 88 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMeshTerrain,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-268305"></a>

## SSubmodePalette::Construct

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.cpp, строка 30 · function

```
void SSubmodePalette::Construct(const FArguments & InArgs)
```

AST · строки 30–101

```
32 Если (InArgs._Width.IsSet())
34   Записывает в this->Width значение InArgs._Width
36 Записывает в this->ToolPanelFont значение InArgs._ToolPanelFont
38 Операция — ChildSlot .HAlign(HAlign_Left) [ SNew(SBox) .WidthOverride(Width) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.DropShadow")) .Padding(FMargin(0.0f, 0.0f, 0.0f, 4.0f)) .HAlign(HAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SubmodeContainer, SSubmodesPanel) .LabelVisibility(EVisibility::Collapsed) ] ] ] ] +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .FillContentWidth(1.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.DropShadow")) .Padding(FMargin(0.0f, 0.0f, 0.0f, 4.0f)) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .FillContentWidth(1.0f) [ SAssignNew(ToolContainer, SSubmodeToolPanel) .Font(ToolPanelFont) ] ] ] ] ] ]
97 Записывает в ActivePaletteChangedHandle значение SubmodeContainer->OnSubmodePaletteChanged.AddLambda([this]() { ToolContainer->SetActiveSubmode(SubmodeContainer->GetActiveSubmodePtr()); })
```

<a id="sym-268306"></a>

## SSubmodePalette::Construct::__anon13d0bad10102

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.cpp, строка 98 · function

```
SSubmodePalette::Construct::__anon13d0bad10102()
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [this]
99 Вызывает ToolContainer->SetActiveSubmode(SubmodeContainer->GetActiveSubmodePtr())
```

<a id="sym-268307"></a>

## SSubmodesPanel::Construct

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.cpp, строка 107 · function

```
void SSubmodesPanel::Construct(const FArguments & InArgs)
```

AST · строки 107–127

```
109 Записывает в this->LabelVisibility значение InArgs._LabelVisibility
111 Записывает в SubmodePaletteCommandList значение MakeShareable(new FUICommandList)
112 Операция — ChildSlot .HAlign(HAlign_Center) [ SNew(SBorder) .BorderImage( FMeshTerrainModeStyle::Get()->GetBrush("MeshTerrainMode.SubmodePaletteLighterBrush")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.f) [ SAssignNew(SubmodeContainer, SVerticalBox) ] ] ]
```

<a id="sym-268308"></a>

## SSubmodesPanel::CreateSubmodesPalette

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.cpp, строка 129 · function

```
void SSubmodesPanel::CreateSubmodesPalette()
```

AST · строки 129–298

```
131 Вызывает SubmodeContainer->ClearChildren()
134 Объявляет — SVerticalBox::FArguments SubmodesArgs;
137 Перебор — for (const TSharedPtr<FSubmode>& Submode : SubmodeList)
139   Объявляет — TSharedRef<SImage> SubmodeIconWidget = SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .Image(Submode->GetEnterSubmodeAction()->GetIcon().GetIcon()) .ColorAndOpacity(FSlateColor::UseForeground()) .DesiredSizeOverride(FVector2D(20, 20));
146   Объявляет — TSharedRef<STextBlock> SubmodeTextWidget = SNew(STextBlock) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Text(Submode->GetEnterSubmodeAction()->GetLabel());
151   Объявляет — SBox::FArguments SubmodesBoxArgs;
154   Если (UE::MeshTerrain::CVarSubmodePaletteLabelLocation.GetValueOnGameThread() == 0)
156     Объявляет — SHorizontalBox::FArguments SubmodeHorizontalBoxArgs;
157     Операция — SubmodeHorizontalBoxArgs + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() [ SubmodeIconWidget ]
166     Если (LabelVisibility.IsVisible())
168       Операция — SubmodeHorizontalBoxArgs + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(4.0f, 0.0f, 0.0f, 0.0f) .FillWidth(1.0f) [ SubmodeTextWidget ]
179     Операция — SubmodesBoxArgs .Content() [ SArgumentNew(SubmodeHorizontalBoxArgs, SHorizontalBox) ]
186   Иначе
186     Если (UE::MeshTerrain::CVarSubmodePaletteLabelLocation.GetValueOnGameThread() == 1)
188       Объявляет — SVerticalBox::FArguments SubmodeVerticalBoxArgs;
189       Операция — SubmodeVerticalBoxArgs + SVerticalBox::Slot() .HAlign(HAlign_Center) .AutoHeight() [ SubmodeIconWidget ]
197       Если (LabelVisibility.IsVisible())
199         Операция — SubmodeVerticalBoxArgs + SVerticalBox::Slot() .HAlign(HAlign_Center) .AutoHeight() [ SubmodeTextWidget ]
208       Операция — SubmodesBoxArgs .Content() [ SArgumentNew(SubmodeVerticalBoxArgs, SVerticalBox) ]
215   Объявляет — TFunction<ECheckBoxState()> IsCheckedFunc = [this, &Submode]() { if (ActiveSubmodePtr) { return SubmodePaletteCommandList->GetCheckState(Submode->GetEnterSubmodeAction().ToSharedRef()); } return ECheckBoxState::Unchecked; };
224   Объявляет — TFunction<bool()> IsEnabledFunc = [this, &Submode]() { TSharedPtr<FUICommandInfo> EnterSubmodeAction = Submode->GetEnterSubmodeAction(); if (ActiveSubmodePtr) { bool bEnabled = true; if( SubmodePaletteCommandList.IsValid() && EnterSubmodeAction.IsValid() ) { bEnabled = SubmodePaletteCommandList->CanExecuteAction( EnterSubmodeAction.ToSharedRef() ); } return bEnabled; } return false; };
239   Объявляет — TFunction<void(const ECheckBoxState)> OnCheckStateChangedFunc = [this, &Submode](const ECheckBoxState State) { TSharedPtr<FUICommandInfo> EnterSubmodeAction = Submode->GetEnterSubmodeAction(); if( SubmodePaletteCommandList.IsValid() && EnterSubmodeAction.IsValid() ) { SubmodePaletteCommandList->ExecuteAction( EnterSubmodeAction.ToSharedRef() ); } OnSubmodePaletteChanged.Broadcast(); };
249   Объявляет — TSharedPtr<SCheckBox> CheckBox;
251   Если (LabelVisibility.IsVisible())
254     Записывает в CheckBox значение SNew(SCheckBox) .Padding(4.f) .Style(FMeshTerrainModeStyle::Get().Get(), "SubmodePaletteToggleButton") .ToolTipText(Submode->GetEnterSubmodeAction()->GetDescription()) .HAlign(HAlign_Left) .IsChecked_Lambda(MoveTemp(IsCheckedFunc)) .IsEnabled_Lambda(MoveTemp(IsEnabledFunc)) .OnCheckStateChanged_Lambda(MoveTemp(OnCheckStateChangedFunc)) [ SArgumentNew(SubmodesBoxArgs, SBox) ]
266   Иначе
269     Записывает в CheckBox значение SNew(SCheckBox) .Padding(4.f) .Style(FMeshTerrainModeStyle::Get().Get(), "SubmodePaletteToggleButton") .ToolTipText(Submode->GetEnterSubmodeAction()->GetDescription()) .HAlign(HAlign_Center) .IsChecked_Lambda(MoveTemp(IsCheckedFunc)) .IsEnabled_Lambda(MoveTemp(IsEnabledFunc)) .OnCheckStateChanged_Lambda(MoveTemp(OnCheckStateChangedFunc)) [ SArgumentNew(SubmodesBoxArgs, SBox) ]
282   Операция — SubmodesArgs + SVerticalBox::Slot() .Padding(4.0f) .AutoHeight() [ CheckBox.ToSharedRef() ]
292 Операция — SubmodeContainer->AddSlot() .Padding(0.f) .HAlign(HAlign_Fill) [ SArgumentNew(SubmodesArgs, SVerticalBox) ]
```

<a id="sym-268309"></a>

## SSubmodesPanel::CreateSubmodesPalette::__anon13d0bad10202

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.cpp, строка 216 · function

```
SSubmodesPanel::CreateSubmodesPalette::__anon13d0bad10202()
```

Лямбда AST · строки 216–222

```
215 Захват лямбды — [this, &Submode]
217 Если (ActiveSubmodePtr)
219   Возвращает SubmodePaletteCommandList->GetCheckState(Submode->GetEnterSubmodeAction().ToSharedRef())
221 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-268310"></a>

## SSubmodesPanel::CreateSubmodesPalette::__anon13d0bad10302

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.cpp, строка 225 · function

```
SSubmodesPanel::CreateSubmodesPalette::__anon13d0bad10302()
```

Лямбда AST · строки 225–237

```
224 Захват лямбды — [this, &Submode]
226 Объявляет — TSharedPtr<FUICommandInfo> EnterSubmodeAction = Submode->GetEnterSubmodeAction();
227 Если (ActiveSubmodePtr)
229   Объявляет — bool bEnabled = true;
230   Если ( SubmodePaletteCommandList.IsValid() && EnterSubmodeAction.IsValid() )
232     Записывает в bEnabled значение SubmodePaletteCommandList->CanExecuteAction( EnterSubmodeAction.ToSharedRef() )
234   Возвращает bEnabled
236 Возвращает false
```

<a id="sym-268311"></a>

## SSubmodesPanel::CreateSubmodesPalette::__anon13d0bad10402

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.cpp, строка 240 · function

```
SSubmodesPanel::CreateSubmodesPalette::__anon13d0bad10402(const ECheckBoxState State)
```

Лямбда AST · строки 240–247

```
239 Захват лямбды — [this, &Submode]
241 Объявляет — TSharedPtr<FUICommandInfo> EnterSubmodeAction = Submode->GetEnterSubmodeAction();
242 Если ( SubmodePaletteCommandList.IsValid() && EnterSubmodeAction.IsValid() )
244   Вызывает SubmodePaletteCommandList->ExecuteAction( EnterSubmodeAction.ToSharedRef() )
246 Вызывает OnSubmodePaletteChanged.Broadcast()
```

<a id="sym-268312"></a>

## SSubmodesPanel::AddSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.cpp, строка 300 · function

```
void SSubmodesPanel::AddSubmode(const TSharedPtr<FSubmode> & SubmodePtr)
```

AST · строки 300–306

```
302 Если (SubmodePtr)
304   Вызывает SubmodeList.Add(SubmodePtr)
```

<a id="sym-268313"></a>

## SSubmodesPanel::GetSubmodePaletteCommandList

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.cpp, строка 308 · function

```
const TSharedPtr<FUICommandList> & SSubmodesPanel::GetSubmodePaletteCommandList()
```

Границы Ctags · строки 308–311

```
310 Возвращает SubmodePaletteCommandList
```

<a id="sym-268314"></a>

## SSubmodesPanel::EnterSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.cpp, строка 313 · function

```
void SSubmodesPanel::EnterSubmode(const TSharedPtr<FSubmode> & SubmodePtr)
```

AST · строки 313–321

```
316 Если (SubmodeList.Find(SubmodePtr) != INDEX_NONE)
318   Записывает в ActiveSubmodePtr значение SubmodePtr
319   Вызывает OnSubmodePaletteChanged.Broadcast()
```

<a id="sym-268315"></a>

## SSubmodeToolPanel::Construct

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.cpp, строка 327 · function

```
void SSubmodeToolPanel::Construct(const FArguments & InArgs)
```

AST · строки 327–366

```
329 Если (InArgs._Width.IsSet())
331   Записывает в this->Width значение InArgs._Width
333 Записывает в this->DesiredLabelVisibility значение InArgs._LabelVisibility
334 Записывает в this->Font значение InArgs._Font
336 Записывает в LabelVisibility значение DesiredLabelVisibility
338 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SBorder) .BorderImage( FMeshTerrainModeStyle::Get()->GetBrush("MeshTerrainMode.SubmodePaletteDarkerBrush")) [ SNew(SBox) .WidthOverride(Width) [ SNew(SScrollBox) .Orientation(Orient_Vertical) .ConsumeMouseWheel(EConsumeMouseWheel::Always) .ScrollBarThickness(FVector2D(3.0f, 3.0f)) .ScrollBarPadding(0.5f) + SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.f) [ SAssignNew(ToolContainer, SVerticalBox) ] ] ] ] ]
```

<a id="sym-268316"></a>

## SSubmodeToolPanel::SetToolCommandList

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.cpp, строка 368 · function

```
void SSubmodeToolPanel::SetToolCommandList(const TSharedRef<FUICommandList> & CommandList)
```

Выполняет присваивание ToolCommandList из CommandList. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 368–371

```
370 Записывает в ToolCommandList значение CommandList
```

<a id="sym-268317"></a>

## SSubmodeToolPanel::GetLabelVisibility

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.cpp, строка 373 · function

```
EVisibility SSubmodeToolPanel::GetLabelVisibility() const
```

AST · строки 373–376

```
375 Возвращает LabelVisibility
```

<a id="sym-268318"></a>

## SSubmodeToolPanel::SetLabelVisibility

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.cpp, строка 378 · function

```
void SSubmodeToolPanel::SetLabelVisibility(EVisibility Vis)
```

AST · строки 378–382

```
380 Записывает в LabelVisibility значение Vis
381 Вызывает UpdateToolsPalette()
```

<a id="sym-268319"></a>

## SSubmodeToolPanel::UpdateToolsPalette

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.cpp, строка 384 · function

```
void SSubmodeToolPanel::UpdateToolsPalette()
```

AST · строки 384–545

```
386 Вызывает ToolContainer->ClearChildren()
388 Если (ensure(ActiveSubmodePtr))
390   Если (TSharedPtr<SWidget> ToolHeader = ActiveSubmodePtr->GetToolPaletteHeader())
392     Операция — ToolContainer->AddSlot() .HAlign(HAlign_Fill) .Padding(0.f) .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4.0f) .AutoHeight() [ ToolHeader.ToSharedRef() ] ]
407   Объявляет — const TArray<FSubmodeToolPalette>& SubmodePalettes = ActiveSubmodePtr->GetToolPalettes();
408   Цикл — for (int SPaletteIndex = 0; SPaletteIndex < SubmodePalettes.Num(); SPaletteIndex++)
410     Объявляет — const FSubmodeToolPalette& Palette = SubmodePalettes[SPaletteIndex];
411     Объявляет — SVerticalBox::FArguments ToolsArgs;
414     Перебор — for (const TSharedPtr<FUICommandInfo>& Command : Palette.ToolCommands)
416       Объявляет — SHorizontalBox::FArguments ToolDisplayHBox;
419       Операция — ToolDisplayHBox + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ // tool icon SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .Image(Command->GetIcon().GetIcon()) .DesiredSizeOverride(FVector2D(20, 20)) .ColorAndOpacity(FSlateColor::UseForeground()) ]
434       Если (IsLabelVisible())
436         Операция — ToolDisplayHBox + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(4.0f, 0.0f, 0.0f, 0.0f) .FillWidth(1.0f) [ // tool text SNew(STextBlock) .OverflowPolicy(ETextOverflowPolicy::Clip) .Text(Command->GetLabel()) .Font(Font) ]
452       Объявляет — TFunction<ECheckBoxState()> IsCheckedFunc = [this, &Command]() { if (ToolCommandList.IsValid()) { return ToolCommandList->GetCheckState(Command.ToSharedRef()); } return ECheckBoxState::Unchecked; };
462       Объявляет — TFunction<bool()> IsEnabledFunc = [this, &Command]() { bool bEnabled = true; if( ToolCommandList.IsValid() && Command.IsValid() ) { bEnabled = ToolCommandList->CanExecuteAction( Command.ToSharedRef() ); } return bEnabled; };
473       Объявляет — TFunction<void(const ECheckBoxState)> OnCheckStateChangedFunc = [this, &Command](const ECheckBoxState NewState) { if(ToolCommandList.IsValid() && Command.IsValid()) { ToolCommandList->ExecuteAction( Command.ToSharedRef() ); } };
481       Объявляет — TSharedPtr<SCheckBox> CheckBox;
483       Если (IsLabelVisible())
486         Записывает в CheckBox значение SNew(SCheckBox) .Padding(4.f) .ToolTipText(Command->GetDescription()) .Style(FMeshTerrainModeStyle::Get().Get(), "ToolPaletteToggleButton") .HAlign(HAlign_Left) .IsChecked_Lambda(MoveTemp(IsCheckedFunc)) .IsEnabled_Lambda(MoveTemp(IsEnabledFunc)) .OnCheckStateChanged_Lambda(MoveTemp(OnCheckStateChangedFunc)) [ SArgumentNew(ToolDisplayHBox, SHorizontalBox) ]
498       Иначе
501         Записывает в CheckBox значение SNew(SCheckBox) .Padding(4.f) .ToolTipText(Command->GetDescription()) .Style(FMeshTerrainModeStyle::Get().Get(), "ToolPaletteToggleButton") .HAlign(HAlign_Center) .IsChecked_Lambda(MoveTemp(IsCheckedFunc)) .IsEnabled_Lambda(MoveTemp(IsEnabledFunc)) .OnCheckStateChanged_Lambda(MoveTemp(OnCheckStateChangedFunc)) [ SArgumentNew(ToolDisplayHBox, SHorizontalBox) ]
514       Операция — ToolsArgs + SVerticalBox::Slot() .Padding(4.0f) .AutoHeight() [ CheckBox.ToSharedRef() ]
523     Операция — ToolContainer->AddSlot() .HAlign(HAlign_Fill) .Padding(0.f) .AutoHeight() [ SArgumentNew(ToolsArgs, SVerticalBox) ]
532     Если (SPaletteIndex < SubmodePalettes.Num() - 1)
534       Операция — ToolContainer->AddSlot() .MaxHeight(1.0f) .Padding(4.0f, 0.0f, 4.0f, 0.0f) [ SNew(SSeparator) .SeparatorImage(FMeshTerrainModeStyle::Get()->GetBrush("ToolPanel.SeparatorBrush")) .Thickness(1.0f) ]
```

<a id="sym-268320"></a>

## SSubmodeToolPanel::UpdateToolsPalette::__anon13d0bad10502

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.cpp, строка 453 · function

```
SSubmodeToolPanel::UpdateToolsPalette::__anon13d0bad10502()
```

Лямбда AST · строки 453–459

```
452 Захват лямбды — [this, &Command]
454 Если (ToolCommandList.IsValid())
456   Возвращает ToolCommandList->GetCheckState(Command.ToSharedRef())
458 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-268321"></a>

## SSubmodeToolPanel::UpdateToolsPalette::__anon13d0bad10602

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.cpp, строка 463 · function

```
SSubmodeToolPanel::UpdateToolsPalette::__anon13d0bad10602()
```

Лямбда AST · строки 463–470

```
462 Захват лямбды — [this, &Command]
464 Объявляет — bool bEnabled = true;
465 Если ( ToolCommandList.IsValid() && Command.IsValid() )
467   Записывает в bEnabled значение ToolCommandList->CanExecuteAction( Command.ToSharedRef() )
469 Возвращает bEnabled
```

<a id="sym-268322"></a>

## SSubmodeToolPanel::UpdateToolsPalette::__anon13d0bad10702

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.cpp, строка 474 · function

```
SSubmodeToolPanel::UpdateToolsPalette::__anon13d0bad10702(const ECheckBoxState NewState)
```

Лямбда AST · строки 474–479

```
473 Захват лямбды — [this, &Command]
475 Если (ToolCommandList.IsValid() && Command.IsValid())
477   Вызывает ToolCommandList->ExecuteAction( Command.ToSharedRef() )
```

<a id="sym-268323"></a>

## SSubmodeToolPanel::IsLabelVisible

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.cpp, строка 547 · function

```
bool SSubmodeToolPanel::IsLabelVisible() const
```

AST · строки 547–550

```
549 Возвращает DesiredLabelVisibility.IsVisible() && LabelVisibility.IsVisible()
```

<a id="sym-268324"></a>

## SSubmodeToolPanel::SetActiveSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.cpp, строка 552 · function

```
void SSubmodeToolPanel::SetActiveSubmode(const TSharedPtr<FSubmode> & SubmodePtr)
```

AST · строки 552–556

```
554 Записывает в ActiveSubmodePtr значение SubmodePtr
555 Вызывает UpdateToolsPalette()
```

<a id="sym-268325"></a>

## UE::MeshTerrain::SSubmodeToolPanel::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 22 · function

```
UE::MeshTerrain::SSubmodeToolPanel::SLATE_BEGIN_ARGS(SSubmodeToolPanel)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-268326"></a>

## UE::MeshTerrain::SSubmodeToolPanel::SLATE_ATTRIBUTE

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 23 · prototype

```
UE::MeshTerrain::SSubmodeToolPanel::SLATE_ATTRIBUTE(FOptionalSize,Width)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-268327"></a>

## UE::MeshTerrain::SSubmodeToolPanel::SLATE_END_ARGS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 26 · prototype

```
UE::MeshTerrain::SSubmodeToolPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-268328"></a>

## UE::MeshTerrain::SSubmodeToolPanel::SSubmodeToolPanel

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 28 · function

```
UE::MeshTerrain::SSubmodeToolPanel::SSubmodeToolPanel()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-268329"></a>

## UE::MeshTerrain::SSubmodeToolPanel::Construct

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 30 · prototype

```
void UE::MeshTerrain::SSubmodeToolPanel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0269.md#sym-268315)

<a id="sym-268330"></a>

## UE::MeshTerrain::SSubmodeToolPanel::SetToolCommandList

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 33 · prototype

```
void UE::MeshTerrain::SSubmodeToolPanel::SetToolCommandList(const TSharedRef<FUICommandList> & CommandList)
```

[Разбор связанной реализации](symbols-0269.md#sym-268316)

Комментарий исходника

```
Assign the Command List for the Tool Container.
```

<a id="sym-268331"></a>

## UE::MeshTerrain::SSubmodeToolPanel::SetActiveSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 35 · prototype

```
void UE::MeshTerrain::SSubmodeToolPanel::SetActiveSubmode(const TSharedPtr<UE::MeshTerrain::FSubmode> & SubmodePtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-268332"></a>

## UE::MeshTerrain::SSubmodeToolPanel::GetLabelVisibility

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 37 · prototype

```
EVisibility UE::MeshTerrain::SSubmodeToolPanel::GetLabelVisibility() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268317)

<a id="sym-268333"></a>

## UE::MeshTerrain::SSubmodeToolPanel::SetLabelVisibility

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 38 · prototype

```
void UE::MeshTerrain::SSubmodeToolPanel::SetLabelVisibility(EVisibility Vis)
```

[Разбор связанной реализации](symbols-0269.md#sym-268318)

<a id="sym-268334"></a>

## UE::MeshTerrain::SSubmodeToolPanel::UpdateToolsPalette

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 41 · prototype

```
void UE::MeshTerrain::SSubmodeToolPanel::UpdateToolsPalette()
```

[Разбор связанной реализации](symbols-0269.md#sym-268319)

<a id="sym-268335"></a>

## UE::MeshTerrain::SSubmodeToolPanel::IsLabelVisible

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 43 · prototype

```
bool UE::MeshTerrain::SSubmodeToolPanel::IsLabelVisible() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268323)

<a id="sym-268336"></a>

## UE::MeshTerrain::SSubmodesPanel::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 64 · function

```
UE::MeshTerrain::SSubmodesPanel::SLATE_BEGIN_ARGS(SSubmodesPanel)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-268337"></a>

## UE::MeshTerrain::SSubmodesPanel::SLATE_ARGUMENT_DEFAULT

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 65 · prototype

```
UE::MeshTerrain::SSubmodesPanel::SLATE_ARGUMENT_DEFAULT(EVisibility,LabelVisibility)
```

[Одноимённые определения макроса](macros.md#macro-1804)

<a id="sym-268338"></a>

## UE::MeshTerrain::SSubmodesPanel::SLATE_END_ARGS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 66 · prototype

```
UE::MeshTerrain::SSubmodesPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-268339"></a>

## UE::MeshTerrain::SSubmodesPanel::SSubmodesPanel

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 68 · function

```
UE::MeshTerrain::SSubmodesPanel::SSubmodesPanel()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-268340"></a>

## UE::MeshTerrain::SSubmodesPanel::Construct

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 70 · prototype

```
void UE::MeshTerrain::SSubmodesPanel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0269.md#sym-268307)

<a id="sym-268341"></a>

## UE::MeshTerrain::SSubmodesPanel::AddSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 73 · prototype

```
void UE::MeshTerrain::SSubmodesPanel::AddSubmode(const TSharedPtr<UE::MeshTerrain::FSubmode> & SubmodePtr)
```

Комментарий исходника

```
Register a submode with the palette.
```

<a id="sym-268342"></a>

## UE::MeshTerrain::SSubmodesPanel::GetSubmodePaletteCommandList

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 76 · prototype

```
const TSharedPtr<FUICommandList> & UE::MeshTerrain::SSubmodesPanel::GetSubmodePaletteCommandList()
```

[Разбор связанной реализации](symbols-0269.md#sym-268313)

Комментарий исходника

```
Gets the pointer to the FUICommandList for the FUICommandInfos which load a tool palette.
```

<a id="sym-268343"></a>

## UE::MeshTerrain::SSubmodesPanel::EnterSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 79 · prototype

```
void UE::MeshTerrain::SSubmodesPanel::EnterSubmode(const TSharedPtr<UE::MeshTerrain::FSubmode> & SubmodePtr)
```

Комментарий исходника

```
Enter the given Submode.
```

<a id="sym-268344"></a>

## UE::MeshTerrain::SSubmodesPanel::CreateSubmodesPalette

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 82 · prototype

```
void UE::MeshTerrain::SSubmodesPanel::CreateSubmodesPalette()
```

[Разбор связанной реализации](symbols-0269.md#sym-268308)

Комментарий исходника

```
Creates the palette containing all submodes.
```

<a id="sym-268345"></a>

## UE::MeshTerrain::SSubmodesPanel::GetActiveSubmodePtr

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 85 · function

```
TSharedPtr<UE::MeshTerrain::FSubmode> UE::MeshTerrain::SSubmodesPanel::GetActiveSubmodePtr()
```

AST · строки 85–85

```
85 Возвращает ActiveSubmodePtr
```

<a id="sym-268346"></a>

## UE::MeshTerrain::SSubmodePalette::SLATE_BEGIN_ARGS

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 111 · function

```
UE::MeshTerrain::SSubmodePalette::SLATE_BEGIN_ARGS(SSubmodePalette)
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-268347"></a>

## UE::MeshTerrain::SSubmodePalette::SLATE_ATTRIBUTE

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 112 · prototype

```
UE::MeshTerrain::SSubmodePalette::SLATE_ATTRIBUTE(FOptionalSize,Width)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-268348"></a>

## UE::MeshTerrain::SSubmodePalette::SSubmodePalette

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 116 · function

```
UE::MeshTerrain::SSubmodePalette::SSubmodePalette()
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-268349"></a>

## UE::MeshTerrain::SSubmodePalette::Construct

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 118 · prototype

```
void UE::MeshTerrain::SSubmodePalette::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0269.md#sym-268305)

<a id="sym-268350"></a>

## UE::MeshTerrain::SSubmodePalette::AddSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 121 · function

```
void UE::MeshTerrain::SSubmodePalette::AddSubmode(const TSharedPtr<UE::MeshTerrain::FSubmode> & SubmodePtr)
```

Передаёт управление SubmodeContainer->AddSubmode с аргументами SubmodePtr. Сам вызов записан как отдельная инструкция.

AST · строки 121–121

```
121 Вызывает SubmodeContainer->AddSubmode(SubmodePtr)
```

<a id="sym-268351"></a>

## UE::MeshTerrain::SSubmodePalette::GetSubmodePaletteCommandList

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 124 · function

```
const TSharedPtr<FUICommandList> & UE::MeshTerrain::SSubmodePalette::GetSubmodePaletteCommandList()
```

Возвращает результат SubmodeContainer->GetSubmodePaletteCommandList без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 124–124

```
124 Возвращает SubmodeContainer->GetSubmodePaletteCommandList()
```

<a id="sym-268352"></a>

## UE::MeshTerrain::SSubmodePalette::SetToolCommandList

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 127 · function

```
void UE::MeshTerrain::SSubmodePalette::SetToolCommandList(const TSharedRef<FUICommandList> & CommandList)
```

Передаёт управление ToolContainer->SetToolCommandList с аргументами CommandList. Сам вызов записан как отдельная инструкция.

AST · строки 127–127

```
127 Вызывает ToolContainer->SetToolCommandList(CommandList)
```

<a id="sym-268353"></a>

## UE::MeshTerrain::SSubmodePalette::EnterSubmode

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 130 · function

```
void UE::MeshTerrain::SSubmodePalette::EnterSubmode(const TSharedPtr<UE::MeshTerrain::FSubmode> & SubmodePtr)
```

Передаёт управление SubmodeContainer->EnterSubmode с аргументами SubmodePtr. Сам вызов записан как отдельная инструкция.

AST · строки 130–130

```
130 Вызывает SubmodeContainer->EnterSubmode(SubmodePtr)
```

<a id="sym-268354"></a>

## UE::MeshTerrain::SSubmodePalette::CreateSubmodesPalette

Plugins/Experimental/MeshTerrainMode/Source/MeshTerrainMode/Private/Widgets/SSubmodePalette.h, строка 133 · function

```
void UE::MeshTerrain::SSubmodePalette::CreateSubmodesPalette()
```

Передаёт управление SubmodeContainer->CreateSubmodesPalette без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–133

```
133 Вызывает SubmodeContainer->CreateSubmodesPalette()
```

<a id="sym-268355"></a>

## UE::DiscoveredTester::Private::Get

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/DiscoveredTester.cpp, строка 17 · function

```
IMessageBusTesterModule & UE::DiscoveredTester::Private::Get()
```

Границы Ctags · строки 17–21

```
19 Объявляет — const FName ModuleName = TEXT("MessageBusTester");
20 Возвращает FModuleManager::LoadModuleChecked<IMessageBusTesterModule>(ModuleName)
```

<a id="sym-268356"></a>

## UE::DiscoveredTester::Private::IsAvailable

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/DiscoveredTester.cpp, строка 23 · function

```
bool UE::DiscoveredTester::Private::IsAvailable()
```

AST · строки 23–27

```
25 Объявляет — const FName ModuleName = TEXT("MessageBusTester");
26 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-268357"></a>

## FDiscoveredTester::UpdateConnectionState

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/DiscoveredTester.cpp, строка 33 · function

```
void FDiscoveredTester::UpdateConnectionState()
```

AST · строки 33–63

```
35 Если (ConnectionState != EDiscoveredTesterConnectionState::Lost)
37   Если ((FPlatformTime::Seconds() - LastUnreliableKeepAliveMessageTime > GetDefault<UMessageBusTesterSettings>()->TimeoutInterval) && (FPlatformTime::Seconds() - LastReliableKeepAliveMessageTime > GetDefault<UMessageBusTesterSettings>()->TimeoutInterval))
40     Вызывает UE_LOGF(LogMessageBusTester, Log, "Tester lost, %ls", *Descriptor.FriendlyName.ToString())
41     Вызывает UE::DiscoveredTester::Private::Get().GetLogger().Log(Descriptor.FriendlyName, FString::Printf(TEXT("Tester lost connection for missed keepalive")), EMessageSeverity::Warning)
42     Записывает в ConnectionState значение EDiscoveredTesterConnectionState::Lost
45 Иначе
45   Если (ConnectionState == EDiscoveredTesterConnectionState::Lost)
47     Если ((FPlatformTime::Seconds() - LastUnreliableKeepAliveMessageTime <= GetDefault<UMessageBusTesterSettings>()->TimeoutInterval) || (FPlatformTime::Seconds() - LastReliableKeepAliveMessageTime <= GetDefault<UMessageBusTesterSettings>()->TimeoutInterval))
50       Вызывает UE_LOGF(LogMessageBusTester, Log, "Tester back alive, %ls", *Descriptor.FriendlyName.ToString())
51       Вызывает UE::DiscoveredTester::Private::Get().GetLogger().Log(Descriptor.FriendlyName, FString::Printf(TEXT("Tester recovered")), EMessageSeverity::Info)
52       Записывает в ConnectionState значение EDiscoveredTesterConnectionState::Connected
56 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
57 Если (ModularFeatures.IsModularFeatureAvailable(INetworkMessagingExtension::ModularFeatureName))
59   Объявляет — INetworkMessagingExtension& Network = ModularFeatures.GetModularFeature<INetworkMessagingExtension>(INetworkMessagingExtension::ModularFeatureName);
60   Объявляет — FGuid Id = Network.GetNodeIdFromAddress(Address);
61   Записывает в Statistics значение Network.GetLatestNetworkStatistics(Id)
```

<a id="sym-268358"></a>

## FDiscoveredTester::NotifyPayloadSent

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/DiscoveredTester.cpp, строка 65 · function

```
void FDiscoveredTester::NotifyPayloadSent(const FTestPayloadMessage & PayloadMessage)
```

Передаёт управление SentPayloads.AddUnique с аргументами {PayloadMessage}. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает SentPayloads.AddUnique({PayloadMessage})
```

<a id="sym-268359"></a>

## FDiscoveredTester::NotifyAckReceived

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/DiscoveredTester.cpp, строка 70 · function

```
void FDiscoveredTester::NotifyAckReceived(const FTestPayloadReceptionMessage & AckMessage)
```

AST · строки 70–96

```
72 Объявляет — const double ReceivedTime = FPlatformTime::Seconds();
73 Объявляет — const int32 PayloadId = AckMessage.PayloadId;
74 Объявляет — const int32 SentPayloadIndex = SentPayloads.IndexOfByPredicate([PayloadId](const FPayloadInfo& Other) { return Other.PayloadId == PayloadId; });
75 Если (SentPayloads.IsValidIndex(SentPayloadIndex))
77   Объявляет — FPayloadInfo ReceivedPayload = SentPayloads[SentPayloadIndex];
78   Объявляет — const double Elapsed = FMath::Max(ReceivedTime - ReceivedPayload.SentTime, UE_KINDA_SMALL_NUMBER);
79   Объявляет — const double MegaByte = 1024.0f * 1024.0f;
80   Объявляет — const double BandwithMegaBytes = static_cast<double>(ReceivedPayload.PayloadSize) / MegaByte / Elapsed;
83   Вызывает AverageMbPerSecond.PushValue(BandwithMegaBytes)
85   Вызывает UE::DiscoveredTester::Private::Get().GetLogger().Log(Descriptor.FriendlyName, FString::Printf(TEXT("Packet %d acknowledged after %0.5f (%0.1f MB/s) - Avg (%0.1f MB/s)"), ReceivedPayload.PayloadId, Elapsed, BandwithMegaBytes, AverageMbPerSecond.GetAverage()), EMessageSeverity::Info)
87   Записывает в ReceivedPayload.AcknowledgedTime значение ReceivedTime
88   Вызывает SentPayloads.RemoveAtSwap(SentPayloadIndex)
89   Вызывает AcknowledgedPayloads.AddUnique(MoveTemp(ReceivedPayload))
92 Иначе
94   Вызывает ensureAlways(false)
```

<a id="sym-268360"></a>

## FDiscoveredTester::NotifyAckReceived::__anond86c31b70102

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/DiscoveredTester.cpp, строка 74 · function

```
FDiscoveredTester::NotifyAckReceived::__anond86c31b70102(const FPayloadInfo& Other)
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — [PayloadId]
74 Возвращает Other.PayloadId == PayloadId
```

<a id="sym-268361"></a>

## FDiscoveredTester::NotifyKeepAliveReceived

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/DiscoveredTester.cpp, строка 98 · function

```
void FDiscoveredTester::NotifyKeepAliveReceived(bool bIsReliable)
```

AST · строки 98–123

```
100 Объявляет — const double ReceptionTime = FPlatformTime::Seconds();
101 Если (bIsReliable)
103   Записывает в KeepAliveStatistics.LastReliableKeepAliveReceptionInterval значение ReceptionTime - LastReliableKeepAliveMessageTime
104   Записывает в KeepAliveStatistics.MinReliableKeepAliveInterval значение FMath::Min(KeepAliveStatistics.MinReliableKeepAliveInterval, KeepAliveStatistics.LastReliableKeepAliveReceptionInterval)
105   Записывает в KeepAliveStatistics.MaxReliableKeepAliveInterval значение FMath::Max(KeepAliveStatistics.MaxReliableKeepAliveInterval, KeepAliveStatistics.LastReliableKeepAliveReceptionInterval)
106   Вызывает AverageReliableKeepAliveIntervalWindow.PushValue(KeepAliveStatistics.LastReliableKeepAliveReceptionInterval)
107   Записывает в KeepAliveStatistics.AverageReliableKeepAliveInterval значение AverageReliableKeepAliveIntervalWindow.GetAverage()
108   Записывает в LastReliableKeepAliveMessageTime значение ReceptionTime
110   Вызывает UE_LOGF(LogMessageBusTester, Verbose, "Received Reliable KeepAlive from '%ls' after %0.2f", *Descriptor.FriendlyName.ToString(), KeepAliveStatistics.LastReliableKeepAliveReceptionInterval)
112 Иначе
114   Записывает в KeepAliveStatistics.LastUnreliableKeepAliveReceptionInterval значение ReceptionTime - LastUnreliableKeepAliveMessageTime
115   Записывает в KeepAliveStatistics.MinUnreliableKeepAliveInterval значение FMath::Min(KeepAliveStatistics.MinUnreliableKeepAliveInterval, KeepAliveStatistics.LastUnreliableKeepAliveReceptionInterval)
116   Записывает в KeepAliveStatistics.MaxUnreliableKeepAliveInterval значение FMath::Max(KeepAliveStatistics.MaxUnreliableKeepAliveInterval, KeepAliveStatistics.LastUnreliableKeepAliveReceptionInterval)
117   Вызывает AverageUnreliableKeepAliveIntervalWindow.PushValue(KeepAliveStatistics.LastUnreliableKeepAliveReceptionInterval)
118   Записывает в KeepAliveStatistics.AverageUnreliableKeepAliveInterval значение AverageUnreliableKeepAliveIntervalWindow.GetAverage()
119   Записывает в LastUnreliableKeepAliveMessageTime значение ReceptionTime
121   Вызывает UE_LOGF(LogMessageBusTester, Verbose, "Received Unreliable KeepAlive from '%ls' after %0.2f", *Descriptor.FriendlyName.ToString(), KeepAliveStatistics.LastUnreliableKeepAliveReceptionInterval)
```

<a id="sym-268362"></a>

## FDiscoveredTester::IsPendingPayloadAck

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/DiscoveredTester.cpp, строка 125 · function

```
bool FDiscoveredTester::IsPendingPayloadAck(int32 PayloadId) const
```

AST · строки 125–129

```
127 Возвращает INDEX_NONE != SentPayloads.IndexOfByPredicate([PayloadId](const FPayloadInfo& Other) { return Other.PayloadId == PayloadId; })
```

<a id="sym-268363"></a>

## FDiscoveredTester::IsPendingPayloadAck::__anond86c31b70202

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/DiscoveredTester.cpp, строка 127 · function

```
FDiscoveredTester::IsPendingPayloadAck::__anond86c31b70202(const FPayloadInfo& Other)
```

Лямбда AST · строки 127–127

```
127 Захват лямбды — [PayloadId]
127 Возвращает Other.PayloadId == PayloadId
```

<a id="sym-268364"></a>

## FMessageBusTesterHeartBeat::FMessageBusTesterHeartBeat

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 36 · function

```
FMessageBusTesterHeartBeat::FMessageBusTesterHeartBeat(TFunction<void ()> InKeepAliveFunc)
```

AST · строки 36–42

```
37 Инициализирует — : bIsRunning(false) , bStopRequested(false) , KeepAliveFunc(MoveTemp(InKeepAliveFunc))
41 Вызывает Thread.Reset(FRunnableThread::Create(this, TEXT("MessageBusTester Heart Beat")))
```

<a id="sym-268365"></a>

## FMessageBusTesterHeartBeat::~FMessageBusTesterHeartBeat

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 44 · function

```
FMessageBusTesterHeartBeat::~FMessageBusTesterHeartBeat()
```

AST · строки 44–52

```
46 Если (Thread)
48   Вызывает Thread->Kill(true)
49   Записывает в Thread значение nullptr
```

<a id="sym-268366"></a>

## FMessageBusTesterHeartBeat::IsRunning

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 54 · function

```
bool FMessageBusTesterHeartBeat::IsRunning() const
```

AST · строки 54–57

```
56 Возвращает Thread && bIsRunning
```

<a id="sym-268367"></a>

## FMessageBusTesterHeartBeat::Init

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 60 · function

```
bool FMessageBusTesterHeartBeat::Init()
```

AST · строки 60–64

```
62 Записывает в bIsRunning значение true
63 Возвращает true
```

<a id="sym-268368"></a>

## FMessageBusTesterHeartBeat::Run

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 69 · function

```
uint32 FMessageBusTesterHeartBeat::Run()
```

AST · строки 69–78

```
71 Цикл с условием — while (!bStopRequested)
73   Вызывает KeepAliveFunc()
75   Вызывает FPlatformProcess::SleepNoStats(1.0f)
77 Возвращает 0
```

<a id="sym-268369"></a>

## FMessageBusTesterHeartBeat::Stop

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 81 · function

```
void FMessageBusTesterHeartBeat::Stop()
```

Выполняет присваивание bStopRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в bStopRequested значение true
```

<a id="sym-268370"></a>

## FMessageBusTesterHeartBeat::Exit

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 87 · function

```
void FMessageBusTesterHeartBeat::Exit()
```

Выполняет присваивание bIsRunning из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 87–90

```
89 Записывает в bIsRunning значение false
```

<a id="sym-268371"></a>

## FMessageBusTester::FMessageBusTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 101 · prototype

```
FMessageBusTester::FMessageBusTester()
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-268372"></a>

## FMessageBusTester::~FMessageBusTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 102 · function

```
FMessageBusTester::~FMessageBusTester()
```

AST · строки 102–113

```
104 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
106 Если (TickerHandle.IsValid())
108   Вызывает FTSTicker::RemoveTicker(TickerHandle)
109   Вызывает TickerHandle.Reset()
112 Вызывает Stop()
```

<a id="sym-268373"></a>

## FMessageBusTester::SetState

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 115 · function

```
void FMessageBusTester::SetState(EMessageBusTesterState InState)
```

AST · строки 115–123

```
117 Если (InState == State)
119   Завершает вызов без значения
122 Записывает в State значение InState
```

<a id="sym-268374"></a>

## FMessageBusTester::IsActive

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 125 · function

```
bool FMessageBusTester::IsActive() const
```

AST · строки 125–128

```
127 Возвращает GetState() == EMessageBusTesterState::Active
```

<a id="sym-268375"></a>

## FMessageBusTester::GetState

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 130 · function

```
EMessageBusTesterState FMessageBusTester::GetState() const
```

AST · строки 130–133

```
132 Возвращает State
```

<a id="sym-268376"></a>

## FMessageBusTester::AddTestPlanItem

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 135 · function

```
void FMessageBusTester::AddTestPlanItem(FTestPlanItem NewItem)
```

AST · строки 135–140

```
137 Вызывает UE_LOGF(LogMessageBusTester, Display, "Adding test plan size %d with interval %f.", NewItem.NumBytes, NewItem.IntervalSeconds)
138 Вызывает TestPlan.TestPlanItems.Emplace(MoveTemp(NewItem))
139 Вызывает OnTestPlanChanged().Broadcast()
```

<a id="sym-268377"></a>

## FMessageBusTester::RemoveTestPlanItem

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 142 · function

```
void FMessageBusTester::RemoveTestPlanItem(int32 Index)
```

AST · строки 142–149

```
144 Если (TestPlan.TestPlanItems.IsValidIndex(Index))
146   Вызывает TestPlan.TestPlanItems.RemoveAt(Index)
147   Вызывает OnTestPlanChanged().Broadcast()
```

<a id="sym-268378"></a>

## FMessageBusTester::StartTest

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 151 · function

```
bool FMessageBusTester::StartTest()
```

AST · строки 151–166

```
153 Если (GetState() == EMessageBusTesterState::Idle)
155   Вызывает SetupTestPlan()
158   Объявляет — FTesterStartTestMessage* NewMsg = FMessageEndpoint::MakeMessage<FTesterStartTestMessage>();
159   Записывает в NewMsg->TestPlan значение TestPlan
160   Вызывает SendMessage(NewMsg, EMessageBusTesterMessageFlags::Reliable)
162   Возвращает true
165 Возвращает false
```

<a id="sym-268379"></a>

## FMessageBusTester::TriggerAppExit

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 168 · function

```
void FMessageBusTester::TriggerAppExit()
```

AST · строки 168–172

```
170 Объявляет — const double ShutdownWaitTime = 3.0;
171 Записывает в ShutdownTime значение FPlatformTime::Seconds() + ShutdownWaitTime
```

<a id="sym-268380"></a>

## FMessageBusTester::StopTest

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 174 · function

```
bool FMessageBusTester::StopTest(bool bShouldExitOnStop)
```

AST · строки 174–193

```
176 Если (GetState() == EMessageBusTesterState::Active)
179   Объявляет — FTesterStopTestMessage* NewMsg = FMessageEndpoint::MakeMessage<FTesterStopTestMessage>();
180   Записывает в NewMsg->bEngineShouldExit значение bShouldExitOnStop
181   Вызывает SendMessage(NewMsg, EMessageBusTesterMessageFlags::Reliable)
183   Если (bShouldExitOnStop)
185     Вызывает TriggerAppExit()
188   Вызывает SetState(EMessageBusTesterState::Idle)
189   Возвращает true
192 Возвращает false
```

<a id="sym-268381"></a>

## FMessageBusTester::Initialize

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 195 · function

```
void FMessageBusTester::Initialize()
```

AST · строки 195–265

```
197 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FMessageBusTester::OnPreExit)
199 Записывает в Identifier значение FGuid::NewGuid()
201 Записывает в CachedDiscoveryMessage.Descriptor значение MessageBusTesterUtils::GetInstanceDescriptor()
203 Объявляет — const TCHAR* CommandLine = FCommandLine::Get();
206 Объявляет — FString TestPlans;
207 Вызывает FParse::Value(CommandLine, TEXT("-MESSAGE_BUS_TESTER_PLANS="), TestPlans, false)
209 Объявляет — TArray<FString> CommandLinePlans;
210 Вызывает TestPlans.ParseIntoArray(CommandLinePlans, TEXT(","))
211 Перебор — for (const FString& Plan : CommandLinePlans)
213   Объявляет — TArray<FString> Tokens;
214   Если (Plan.ParseIntoArray(Tokens, TEXT(":"), false) == 2)
216     Объявляет — const int32 PlanSize = FCString::Atoi(*Tokens[0]);
217     Если (PlanSize > 0)
219       Объявляет — const float Interval = FCString::Atof(*Tokens[1]);
220       Если (Interval >= 0.0)
222         Вызывает AddTestPlanItem({PlanSize, Interval})
224       Иначе
226         Вызывает UE_LOGF(LogMessageBusTester, Error, "With command line flag -MESSAGE_BUS_TESTER_PLANS, invalid interval specified -> %ls", *Tokens[1])
229     Иначе
231       Вызывает UE_LOGF(LogMessageBusTester, Error, "With command line flag -MESSAGE_BUS_TESTER_PLANS, invalid plan size specified -> %ls", *Tokens[0])
234   Иначе
236     Вызывает UE_LOGF(LogMessageBusTester, Error, "With command line flag -MESSAGE_BUS_TESTER_PLANS, invalid plan specified. Expected <size>:<interval> -> %ls", *Plan)
240 Объявляет — FString RunDuration;
241 Если (FParse::Value(CommandLine, TEXT("-MESSAGE_BUS_TESTER_RUN_DURATION="), RunDuration))
243   Объявляет — const double InDuration = FCString::Atod(*RunDuration);
244   Если (InDuration > 0)
246     Записывает в TestDuration значение InDuration
247     Вызывает UE_LOGF(LogMessageBusTester, Display, "Setting run duration to '%f'", TestDuration)
251 Объявляет — FString ExportToCSV;
252 Если (FParse::Value(CommandLine, TEXT("-MESSAGE_BUS_TESTER_EXPORT_TO_CSV="), ExportToCSV))
254   Записывает в ResultsToCSV значение ExportToCSV
258 Если (FParse::Param(FCommandLine::Get(), TEXT("-MESSAGE_BUS_TESTER_START_ON_LAUNCH")))
260   Записывает в bStartOnLaunch значение true
261   Вызывает Start()
264 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FMessageBusTester::Tick), 0.0f)
```

<a id="sym-268382"></a>

## FMessageBusTester::HandleMessage

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 268 · function

```
void FMessageBusTester::HandleMessage(const TInboundType & Inbound,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 268–272

```
270 Объявляет — FInboundMessage InMsg(Inbound, Context);
271 Вызывает InboundMessages.Enqueue(MoveTemp(InMsg))
```

<a id="sym-268383"></a>

## FMessageBusTester::HandleMessage

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 275 · function

```
void FMessageBusTester::HandleMessage(const FTesterKeepAliveMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

Границы Ctags · строки 275–289

```
277 Объявляет — FScopeLock Lock(&DiscoveredTesterCriticalSection);
279 Объявляет — const FGuid& SenderIdentifier = Message.Identifier;
280 Если (TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>* FoundTesterPtr = DiscoveredTesters.FindByPredicate([SenderIdentifier](const TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>& Other) { return Other->Identifier == SenderIdentifier; }))
282   Объявляет — TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>& FoundTester = *FoundTesterPtr;
283   Если (FoundTester->ConnectionState != EDiscoveredTesterConnectionState::Lost)
285     Вызывает FoundTester->NotifyKeepAliveReceived(Message.bReliablySent)
286     Записывает в FoundTester->State значение Message.State
```

<a id="sym-268384"></a>

## FMessageBusTester::HandleMessage::__anon31bc863e0102

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 280 · function

```
FMessageBusTester::HandleMessage::__anon31bc863e0102(const TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>& Other)
```

Лямбда AST · строки 280–280

```
280 Захват лямбды — [SenderIdentifier]
280 Возвращает Other->Identifier == SenderIdentifier
```

<a id="sym-268385"></a>

## FMessageBusTester::HandleMessage

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 292 · function

```
void FMessageBusTester::HandleMessage(const FTestPayloadMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

Границы Ctags · строки 292–299

```
294 Объявляет — FTestPayloadReceptionMessage* Response = FMessageEndpoint::MakeMessage<FTestPayloadReceptionMessage>();
295 Записывает в Response->PayloadId значение Message.PayloadId
296 Записывает в Response->TestPlanIndex значение Message.TestPlanIndex
297 Записывает в Response->ReceivedPayloadSize значение Message.Payload.Num()
298 Вызывает SendMessage(Response, {Context->GetSender()}, EMessageBusTesterMessageFlags::Reliable)
```

<a id="sym-268386"></a>

## FMessageBusTester::Start

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 301 · function

```
void FMessageBusTester::Start()
```

AST · строки 301–332

```
303 Вызывает UE_LOGF(LogMessageBusTester, Log, "Starting MessageBusTester '%ls'", *CachedDiscoveryMessage.Descriptor.FriendlyName.ToString())
305 Объявляет — auto Handler = [this](const auto& T, const TSharedRef<IMessageContext, ESPMode::ThreadSafe>& Context) { HandleMessage(T, Context); };
310 Объявляет — const FString MessageEndpointName = TEXT("MessageBusTester");
311 Записывает в TesterEndpoint значение FMessageEndpoint::Builder(*MessageEndpointName) .ReceivingOnAnyThread() .Handling<FTesterDiscoveryMessage>(Handler) .Handling<FTesterKeepAliveMessage>(Handler) .Handling<FTesterStartTestMessage>(Handler) .Handling<FTesterStopTestMessage>(Handler) .Handling<FTestPayloadMessage>(Handler) .Handling<FTestPayloadReceptionMessage>(Handler)
320 Если (TesterEndpoint.IsValid())
322   Вызывает TesterEndpoint->Subscribe<FTesterDiscoveryMessage>()
324   Объявляет — auto KeepAlive = [this](){SendKeepAlive_AnyThread();};
325   Записывает в MessageBusHeartBeat значение MakeUnique<FMessageBusTesterHeartBeat>(MoveTemp(KeepAlive))
327   Если (TestPlan.TestPlanItems.Num() == 0)
329     Вызывает AddTestPlanItem({ 10 * 1024 * 1024, 0.0f})
```

<a id="sym-268387"></a>

## FMessageBusTester::Start::__anon31bc863e0202

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 306 · function

```
FMessageBusTester::Start::__anon31bc863e0202(const auto& T, const TSharedRef<IMessageContext, ESPMode::ThreadSafe>& Context)
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [this]
307 Вызывает HandleMessage(T, Context)
```

<a id="sym-268388"></a>

## FMessageBusTester::Start::__anon31bc863e0302

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 324 · function

```
FMessageBusTester::Start::__anon31bc863e0302()
```

Лямбда AST · строки 324–324

```
324 Захват лямбды — [this]
324 Вызывает SendKeepAlive_AnyThread()
```

<a id="sym-268389"></a>

## FMessageBusTester::SendKeepAlive_AnyThread

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 334 · function

```
void FMessageBusTester::SendKeepAlive_AnyThread()
```

AST · строки 334–345

```
336 Объявляет — FTesterKeepAliveMessage* NewKeepAlive = FMessageEndpoint::MakeMessage<FTesterKeepAliveMessage>(KeepAliveNumber++);
337 Записывает в NewKeepAlive->State значение GetState()
338 Записывает в NewKeepAlive->bReliablySent значение true
339 Вызывает SendMessage(NewKeepAlive, EMessageBusTesterMessageFlags::Reliable)
341 Записывает в NewKeepAlive значение FMessageEndpoint::MakeMessage<FTesterKeepAliveMessage>(KeepAliveNumber++)
342 Записывает в NewKeepAlive->State значение GetState()
343 Записывает в NewKeepAlive->bReliablySent значение false
344 Вызывает SendMessage(NewKeepAlive, EMessageBusTesterMessageFlags::None)
```

<a id="sym-268390"></a>

## UE::MessageBusTester::Private::GetCSVHeader

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 349 · function

```
FString UE::MessageBusTester::Private::GetCSVHeader()
```

AST · строки 349–360

```
351 Объявляет — TStringBuilder<512> Builder;
352 Вызывает Builder.Append(TEXT("UTC,"))
353 Вызывает Builder.Append(TEXT("IPv4Address,"))
354 Вызывает Builder.Append(TEXT("Bytes Sent,"))
355 Вызывает Builder.Append(TEXT("Bytes Received,"))
356 Вызывает Builder.Append(TEXT("Bytes Lost,"))
357 Вызывает Builder.Append(TEXT("Percent Lost,"))
358 Вызывает Builder.Append(TEXT("Average MB/s"))
359 Возвращает Builder.ToString()
```

<a id="sym-268391"></a>

## UE::MessageBusTester::Private::WriteTesterDataToCSV

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 362 · function

```
void UE::MessageBusTester::Private::WriteTesterDataToCSV(const TSharedPtr<FDiscoveredTester,ESPMode::ThreadSafe> & Tester,TUniquePtr<FArchive> & CSVArchive)
```

AST · строки 362–399

```
364 Вызывает check(CSVArchive)
366 Объявляет — const FMessageTransportStatistics& Stat = Tester->Statistics;
368 Объявляет — TStringBuilder<512> Builder;
369 Вызывает Builder.Append(FDateTime::UtcNow().ToString())
370 Вызывает Builder.Append(TEXT(","))
372 Вызывает Builder.Append(Stat.IPv4AsString)
373 Вызывает Builder.Append(TEXT(","))
375 Вызывает Builder.Appendf(TEXT("%d"), Stat.TotalBytesSent)
376 Вызывает Builder.Append(TEXT(","))
378 Вызывает Builder.Appendf(TEXT("%d"), Stat.TotalBytesReceived)
379 Вызывает Builder.Append(TEXT(","))
381 Вызывает Builder.Appendf(TEXT("%d"), Stat.TotalBytesLost)
382 Вызывает Builder.Append(TEXT(","))
384 Объявляет — double PercentLoss = 0;
385 Если (Stat.TotalBytesSent > 0)
387   Записывает в PercentLoss значение 100 * (static_cast<double>(Stat.TotalBytesLost) / static_cast<double>(Stat.TotalBytesSent))
389 Вызывает Builder.Appendf(TEXT("%.3f"), PercentLoss)
390 Вызывает Builder.Append(TEXT(","))
392 Вызывает Builder.Appendf(TEXT("%.3f"), Tester->AverageMbPerSecond.GetAverage())
394 Объявляет — FString CSVLine = Builder.ToString();
395 Обновляет CSVLine операцией += с LINE_TERMINATOR
397 Объявляет — FTCHARToUTF8 CSVLineUTF8(*CSVLine);
398 Вызывает CSVArchive->Serialize((UTF8CHAR*)CSVLineUTF8.Get(), CSVLineUTF8.Length() * sizeof(UTF8CHAR))
```

<a id="sym-268392"></a>

## FMessageBusTester::ExportResultsToCSV

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 402 · function

```
void FMessageBusTester::ExportResultsToCSV()
```

AST · строки 402–449

```
404 Если (ResultsToCSV.IsEmpty())
406   Завершает вызов без значения
409 Объявляет — FString FullPath = FPaths::ConvertRelativePathToFull(ResultsToCSV);
410 Если (FPaths::DirectoryExists(FullPath))
412   Вызывает UE_LOGF(LogMessageBusTester, Warning, "Invalid CSV filename ('%ls') provided. Skipping export of CSV data.", *FullPath)
413   Завершает вызов без значения
416 Объявляет — FString FullPathDir = FPaths::GetPath(FullPath);
417 Если (!IFileManager::Get().MakeDirectory(*FullPathDir, true))
419   Вызывает UE_LOGF(LogMessageBusTester, Error, "Error creating folders to host CSV ('%ls').", *FullPath)
420   Завершает вызов без значения
423 Объявляет — const bool bWriteHeader = !IFileManager::Get().FileExists(*FullPath);
424 Объявляет — TUniquePtr<FArchive> CSVArchive = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*FullPath, EFileWrite::FILEWRITE_Append | EFileWrite::FILEWRITE_AllowRead));
426 Если (!CSVArchive)
428   Завершает вызов без значения
431 Если (bWriteHeader)
433   Объявляет — UTF8CHAR UTF8BOM[] = { (UTF8CHAR)0xEF, (UTF8CHAR)0xBB, (UTF8CHAR)0xBF };
434   Вызывает CSVArchive->Serialize(&UTF8BOM, UE_ARRAY_COUNT(UTF8BOM) * sizeof(UTF8CHAR))
436   Объявляет — FString CSVHeader = UE::MessageBusTester::Private::GetCSVHeader();
437   Обновляет CSVHeader операцией += с LINE_TERMINATOR
439   Объявляет — FTCHARToUTF8 CSVHeaderUTF8(*CSVHeader);
440   Вызывает CSVArchive->Serialize((UTF8CHAR*)CSVHeaderUTF8.Get(), CSVHeaderUTF8.Length() * sizeof(UTF8CHAR))
443 Перебор — for (const TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>& Tester : DiscoveredTesters)
445   Вызывает UE::MessageBusTester::Private::WriteTesterDataToCSV(Tester, CSVArchive)
448 Вызывает CSVArchive->Flush()
```

<a id="sym-268393"></a>

## FMessageBusTester::Stop

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 451 · function

```
void FMessageBusTester::Stop()
```

AST · строки 451–479

```
453 Вызывает StopTest()
455 Если (MessageBusHeartBeat.IsValid())
457   Вызывает MessageBusHeartBeat->Stop()
458   Вызывает MessageBusHeartBeat.Reset()
462 Если (TesterEndpoint.IsValid())
465   Вызывает TesterEndpoint->Disable()
466   Вызывает TesterEndpoint.Reset()
472   Вызывает ExportResultsToCSV()
476 Цикл с условием — while (TOptional<FInboundMessage> Msg = InboundMessages.Dequeue())
478 Вызывает InvalidTesters.Empty()
```

<a id="sym-268394"></a>

## FMessageBusTester::Tick

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 481 · function

```
bool FMessageBusTester::Tick(float DeltaTime)
```

AST · строки 481–532

```
483 Вызывает UpdateDiscoveredTester()
485 Если (MessageBusHeartBeat.IsValid())
487   Вызывает SendDiscoveryMessage()
491 Цикл с условием — while (TOptional<FInboundMessage> Msg = InboundMessages.Dequeue())
493   Объявляет — auto ProcessOne = [this, Context=Msg->Context](const auto& InboundMessage) { ProcessOnGameThread(InboundMessage, Context); };
498   Вызывает Visit(ProcessOne, Msg->Type)
501 Если (bStartOnLaunch && GetState() != EMessageBusTesterState::Active)
503   Объявляет — FScopeLock Lock(&DiscoveredTesterCriticalSection);
504   Если (DiscoveredTesters.Num() > 0)
506     Вызывает StartTest()
508     Записывает в bStartOnLaunch значение false
512 Если (GetState() == EMessageBusTesterState::Active)
514   Вызывает UpdateTestSequence()
516   Если (StartTime > 0 && TestDuration > 0)
518     Если (FPlatformTime::Seconds() > (StartTime + TestDuration))
520       Вызывает UE_LOGF(LogMessageBusTester, Display, "Automatically stopping test because we have exceeded our test duration.")
521       Вызывает StopTest(true)
526 Если (ShutdownTime > 0 && FPlatformTime::Seconds() > ShutdownTime)
528   Вызывает RequestEngineExit(TEXT("Message bus tester shutdown requested"))
531 Возвращает true
```

<a id="sym-268395"></a>

## FMessageBusTester::Tick::__anon31bc863e0402

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 494 · function

```
FMessageBusTester::Tick::__anon31bc863e0402(const auto& InboundMessage)
```

Лямбда AST · строки 494–496

```
493 Захват лямбды — [this, Context=Msg->Context]
495 Вызывает ProcessOnGameThread(InboundMessage, Context)
```

<a id="sym-268396"></a>

## FMessageBusTester::UpdateDiscoveredTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 534 · function

```
void FMessageBusTester::UpdateDiscoveredTester()
```

AST · строки 534–542

```
536 Объявляет — FScopeLock Lock(&DiscoveredTesterCriticalSection);
538 Перебор — for (TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>& Tester : DiscoveredTesters)
540   Вызывает Tester->UpdateConnectionState()
```

<a id="sym-268397"></a>

## FMessageBusTester::SendDiscoveryMessage

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 544 · function

```
void FMessageBusTester::SendDiscoveryMessage()
```

AST · строки 544–557

```
546 Если (TesterEndpoint && (FPlatformTime::Seconds() - LastSentDiscoveryMessage) > GetDefault<UMessageBusTesterSettings>()->DiscoveryMessageInterval)
549   Объявляет — FTesterDiscoveryMessage* DiscoveryMessage = FMessageEndpoint::MakeMessage<FTesterDiscoveryMessage>();
550   Записывает в DiscoveryMessage->Identifier значение Identifier
551   Записывает в DiscoveryMessage->Descriptor значение CachedDiscoveryMessage.Descriptor
553   Вызывает TesterEndpoint->Publish(DiscoveryMessage, EMessageScope::Network, FTimespan::Zero(), FDateTime::MaxValue())
555   Записывает в LastSentDiscoveryMessage значение FPlatformTime::Seconds()
```

<a id="sym-268398"></a>

## FMessageBusTester::OnPreExit

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 559 · function

```
void FMessageBusTester::OnPreExit()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 559–562

```
561 Вызывает Stop()
```

<a id="sym-268399"></a>

## FMessageBusTester::UpdateTestSequence

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 564 · function

```
void FMessageBusTester::UpdateTestSequence()
```

AST · строки 564–620

```
566 Объявляет — FScopeLock Lock(&DiscoveredTesterCriticalSection);
568 Если (DiscoveredTesters.Num() <= 0)
570   Завершает вызов без значения
574 Перебор — for (const TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>& Tester : DiscoveredTesters)
576   Если (Tester->ConnectionState != EDiscoveredTesterConnectionState::Lost && Tester->State == EMessageBusTesterState::Active)
579     Цикл — for (int32 Index = 0; Index < TestPlanItemTrackers.Num(); ++Index)
581       Объявляет — FTestPlanItemTracker& Test = TestPlanItemTrackers[Index];
582       Если ((FPlatformTime::Seconds() - Test.LastPayloadSentTimestamp) > Test.ItemDescription.IntervalSeconds)
584         Объявляет — bool bCanSendPayload = true;
585         Если (int32* SentPayloadId = Test.SentPayloadIds.Find(Tester->Identifier))
587           Если (Tester->IsPendingPayloadAck(*SentPayloadId))
589             Записывает в bCanSendPayload значение false
593         Если (bCanSendPayload)
595           Объявляет — static int32 NextPayloadId = 0;
598           Объявляет — FTestPayloadMessage* NewPayload = FMessageEndpoint::MakeMessage<FTestPayloadMessage>();
599           Вызывает NewPayload->Payload.SetNum(Test.ItemDescription.NumBytes)
600           Записывает в NewPayload->TestPlanIndex значение Index
602           Объявляет — const int32 PayloadId = ++NextPayloadId;
603           Записывает в NewPayload->PayloadId значение PayloadId
604           Вызывает Tester->NotifyPayloadSent(*NewPayload)
606           Вызывает SendMessage(NewPayload, {Tester->Address}, EMessageBusTesterMessageFlags::Reliable)
609           Записывает в Test.LastPayloadSentTimestamp значение FPlatformTime::Seconds()
612           Записывает в Test.SentPayloadIds.FindOrAdd(Tester->Identifier) значение PayloadId
614           Вызывает UE_LOGF(LogMessageBusTester, Log, "Sending testplan item %d (payload %d of size %d)", Index, PayloadId, Test.ItemDescription.NumBytes)
```

<a id="sym-268400"></a>

## FMessageBusTester::SetupTestPlan

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 622 · function

```
void FMessageBusTester::SetupTestPlan()
```

AST · строки 622–633

```
624 Вызывает TestPlanItemTrackers.Empty(TestPlan.TestPlanItems.Num())
625 Перебор — for (const FTestPlanItem& Item : TestPlan.TestPlanItems)
627   Объявляет — FTestPlanItemTracker NewTest;
628   Записывает в NewTest.ItemDescription значение Item
629   Вызывает TestPlanItemTrackers.Emplace(MoveTemp(NewTest))
632 Вызывает SetState(EMessageBusTesterState::Active)
```

<a id="sym-268401"></a>

## FMessageBusTester::SendMessageInternal

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 635 · function

```
bool FMessageBusTester::SendMessageInternal(FTesterBaseMessage * Payload,UScriptStruct * Type,const TArray<FMessageAddress> & Addresses,EMessageBusTesterMessageFlags InFlags) const
```

AST · строки 635–649

```
637 Если (Addresses.Num() > 0 && TesterEndpoint.IsValid())
640   Записывает в Payload->Identifier значение Identifier
642   Объявляет — const EMessageFlags Flags = EnumHasAnyFlags(InFlags, EMessageBusTesterMessageFlags::Reliable) ? EMessageFlags::Reliable : EMessageFlags::None;
643   Вызывает TesterEndpoint->Send(Payload, Type, Flags, nullptr, Addresses, FTimespan::Zero(), FDateTime::MaxValue())
644   Возвращает true
647 Вызывает FMemory::Free(Payload)
648 Возвращает false
```

<a id="sym-268402"></a>

## FMessageBusTester::HandleDiscoveredTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 651 · function

```
void FMessageBusTester::HandleDiscoveredTester(const FGuid & InIdentifier,const FTesterInstanceDescriptor & Descriptor,const FMessageAddress & Address)
```

AST · строки 651–702

```
657 Объявляет — FScopeLock Lock(&DiscoveredTesterCriticalSection);
659 Объявляет — const auto FindTesterLambda = [InIdentifier, &Descriptor](const TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>& Other) { //Look for a matching lost/disconnected provider from the same machine + same stage if (Other->Descriptor.MachineName == Descriptor.MachineName && Other->Descriptor.FriendlyName == Descriptor.FriendlyName) { return true; } return (Other->Identifier == InIdentifier); };
670 Объявляет — const int32 ExistingProviderIndex = DiscoveredTesters.IndexOfByPredicate(FindTesterLambda);
671 Если (ExistingProviderIndex != INDEX_NONE)
676   Объявляет — TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>& Entry = DiscoveredTesters[ExistingProviderIndex];
677   Если (Entry->ConnectionState == EDiscoveredTesterConnectionState::Lost)
680     Объявляет — const FGuid PreviousIdentifier = Entry->Identifier;
681     Вызывает FillTesterDescription(InIdentifier, Descriptor, Address, Entry)
683     Если (InIdentifier != PreviousIdentifier)
686       Вызывает ensureAlways(false)
688       Вызывает OnDiscoveredTesterListChanged().Broadcast()
691     Вызывает UE_LOGF(LogMessageBusTester, Log, "Old tester recovered, %ls - (%ls (%d)) on sessionId %d" , *Descriptor.FriendlyName.ToString() , *Descriptor.MachineName , Descriptor.ProcessId , Descriptor.SessionId)
698 Иначе
700   Вызывает AddTester(InIdentifier, Descriptor, Address)
```

<a id="sym-268403"></a>

## FMessageBusTester::HandleDiscoveredTester::__anon31bc863e0502

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 660 · function

```
FMessageBusTester::HandleDiscoveredTester::__anon31bc863e0502(const TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>& Other)
```

Лямбда AST · строки 660–668

```
659 Захват лямбды — [InIdentifier, &Descriptor]
662 Если (Other->Descriptor.MachineName == Descriptor.MachineName && Other->Descriptor.FriendlyName == Descriptor.FriendlyName)
664   Возвращает true
667 Возвращает (Other->Identifier == InIdentifier)
```

<a id="sym-268404"></a>

## FMessageBusTester::AddTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 704 · function

```
bool FMessageBusTester::AddTester(const FGuid & InIdentifier,const FTesterInstanceDescriptor & Descriptor,const FMessageAddress & Address)
```

AST · строки 704–726

```
706 Объявляет — FScopeLock Lock(&DiscoveredTesterCriticalSection);
708 Если (DiscoveredTesters.ContainsByPredicate([InIdentifier](const TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>& Other) { return Other->Identifier == InIdentifier; }))
710   Возвращает false
713 Вызывает UE_LOGF(LogMessageBusTester, Log, "Adding tester %ls - (%ls (%d)) on sessionId %d" , *Descriptor.FriendlyName.ToString() , *Descriptor.MachineName , Descriptor.ProcessId , Descriptor.SessionId)
719 Объявляет — TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>& NewEntry = DiscoveredTesters.Emplace_GetRef(MakeShared<FDiscoveredTester, ESPMode::ThreadSafe>());
720 Вызывает FillTesterDescription(InIdentifier, Descriptor, Address, NewEntry)
723 Вызывает OnDiscoveredTesterListChanged().Broadcast()
725 Возвращает true
```

<a id="sym-268405"></a>

## FMessageBusTester::AddTester::__anon31bc863e0602

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 708 · function

```
FMessageBusTester::AddTester::__anon31bc863e0602(const TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>& Other)
```

Лямбда AST · строки 708–708

```
708 Захват лямбды — [InIdentifier]
708 Возвращает Other->Identifier == InIdentifier
```

<a id="sym-268406"></a>

## FMessageBusTester::FillTesterDescription

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 728 · function

```
void FMessageBusTester::FillTesterDescription(const FGuid & InIdentifier,const FTesterInstanceDescriptor & NewDescriptor,const FMessageAddress & NewAddress,TSharedPtr<FDiscoveredTester,ESPMode::ThreadSafe> & OutEntry) const
```

AST · строки 728–738

```
730 Записывает в OutEntry->Identifier значение InIdentifier
731 Записывает в OutEntry->Descriptor значение NewDescriptor
732 Записывает в OutEntry->Address значение NewAddress
733 Записывает в OutEntry->State значение EMessageBusTesterState::Idle
734 Записывает в OutEntry->ConnectionState значение EDiscoveredTesterConnectionState::Connected
735 Записывает в OutEntry->LastReceivedMessageTime значение FPlatformTime::Seconds()
736 Записывает в OutEntry->LastReliableKeepAliveMessageTime значение OutEntry->LastReceivedMessageTime
737 Записывает в OutEntry->LastUnreliableKeepAliveMessageTime значение OutEntry->LastReceivedMessageTime
```

<a id="sym-268407"></a>

## FMessageBusTester::ProcessOnGameThread

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 740 · function

```
void FMessageBusTester::ProcessOnGameThread(const FTesterDiscoveryMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 740–781

```
743 Если (Message.Identifier == Identifier)
745   Завершает вызов без значения
748 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMessageBusTester::HandleDiscoveryMessage)
750 Если (Message.Descriptor.MessageVersion != MessageBusTesterUtils::SupportedMessageBusTesterVersion)
753   Если (!InvalidTesters.Contains(Message.Identifier))
755     Вызывает InvalidTesters.Add(Message.Identifier)
757     Вызывает UE_LOGF(LogMessageBusTester, Warning, "Received discovery response from Tester '%ls' with unsupported version '%d'. Supported version is '%d'" , *Message.Descriptor.FriendlyName.ToString() , Message.Descriptor.MessageVersion , MessageBusTesterUtils::SupportedMessageBusTesterVersion)
763   Завершает вызов без значения
766 Объявляет — const UMessageBusTesterSettings* Settings = GetDefault<UMessageBusTesterSettings>();
767 Если (!Settings->bUseSessionId || Settings->GetSessionId() == Message.Descriptor.SessionId)
769   Вызывает HandleDiscoveredTester(Message.Identifier, Message.Descriptor, Context->GetSender())
771 Иначе
771   Если (!InvalidTesters.Contains(Message.Identifier))
774     Вызывает InvalidTesters.Add(Message.Identifier)
776     Вызывает UE_LOGF(LogMessageBusTester, Warning, "Received discovery response from Tester '%ls' with SessionId '%d' but expected '%d'" , *Message.Descriptor.FriendlyName.ToString() , Message.Descriptor.SessionId , Settings->GetSessionId())
```

<a id="sym-268408"></a>

## FMessageBusTester::ProcessOnGameThread

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 783 · function

```
void FMessageBusTester::ProcessOnGameThread(const FTesterStartTestMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 783–788

```
785 Записывает в TestPlan значение Message.TestPlan
786 Вызывает OnTestPlanChanged().Broadcast()
787 Вызывает SetupTestPlan()
```

<a id="sym-268409"></a>

## FMessageBusTester::ProcessOnGameThread

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 790 · function

```
void FMessageBusTester::ProcessOnGameThread(const FTesterStopTestMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 790–800

```
792 Если (Message.bEngineShouldExit)
794   Вызывает UE_LOGF(LogMessageBusTester, Display, "Remote connection requested shutdown.")
796   Вызывает TriggerAppExit()
799 Вызывает SetState(EMessageBusTesterState::Idle)
```

<a id="sym-268410"></a>

## FMessageBusTester::ProcessOnGameThread

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 802 · function

```
void FMessageBusTester::ProcessOnGameThread(const FTestPayloadReceptionMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 802–818

```
804 Если (TestPlanItemTrackers.IsValidIndex(Message.TestPlanIndex))
806   Если (TestDuration > 0 && StartTime < 0)
809     Записывает в StartTime значение FPlatformTime::Seconds()
812   Объявляет — const FGuid& SenderIdentifier = Message.Identifier;
813   Если (TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>* FoundTesterPtr = DiscoveredTesters.FindByPredicate([SenderIdentifier](const TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>& Other) { return Other->Identifier == SenderIdentifier; }))
815     Вызывает (*FoundTesterPtr)->NotifyAckReceived(Message)
```

<a id="sym-268411"></a>

## FMessageBusTester::ProcessOnGameThread::__anon31bc863e0702

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 813 · function

```
FMessageBusTester::ProcessOnGameThread::__anon31bc863e0702(const TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>& Other)
```

Лямбда AST · строки 813–813

```
813 Захват лямбды — [SenderIdentifier]
813 Возвращает Other->Identifier == SenderIdentifier
```

<a id="sym-268412"></a>

## FMessageBusTester::ClearLostTesters

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 820 · function

```
bool FMessageBusTester::ClearLostTesters()
```

AST · строки 820–830

```
822 Объявляет — FScopeLock Lock(&DiscoveredTesterCriticalSection);
824 Объявляет — int32 OldSize = DiscoveredTesters.Num();
825 Объявляет — int32 NewSize = Algo::RemoveIf(DiscoveredTesters, [](const TSharedPtr<FDiscoveredTester>& Tester) { return Tester.IsValid() && Tester->ConnectionState == EDiscoveredTesterConnectionState::Lost; });
828 Вызывает DiscoveredTesters.SetNum(NewSize)
829 Возвращает OldSize != NewSize
```

<a id="sym-268413"></a>

## FMessageBusTester::ClearLostTesters::__anon31bc863e0802

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.cpp, строка 825 · function

```
FMessageBusTester::ClearLostTesters::__anon31bc863e0802(const TSharedPtr<FDiscoveredTester>& Tester)
```

Лямбда AST · строки 825–827

```
825 Захват лямбды — []
826 Возвращает Tester.IsValid() && Tester->ConnectionState == EDiscoveredTesterConnectionState::Lost
```

<a id="sym-268414"></a>

## FMessageBusTester::FInboundMessage::FInboundMessage

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 34 · function

```
FMessageBusTester::FInboundMessage::FInboundMessage(const T & InType,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 34–38

```
35 Инициализирует — : Context(InContext)
37 Вызывает Type.Set<T>(InType)
```

<a id="sym-268415"></a>

## FMessageBusTester::FMessageBusTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 44 · prototype

```
FMessageBusTester::FMessageBusTester()
```

[Разбор связанной реализации](symbols-0269.md#sym-268371)

<a id="sym-268416"></a>

## FMessageBusTester::FMessageBusTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 45 · prototype

```
FMessageBusTester::FMessageBusTester(const FMessageBusTester &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-268417"></a>

## FMessageBusTester::operator =

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 46 · prototype

```
FMessageBusTester & FMessageBusTester::operator =(const FMessageBusTester &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-268418"></a>

## FMessageBusTester::~FMessageBusTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 47 · prototype

```
FMessageBusTester::~FMessageBusTester()
```

[Разбор связанной реализации](symbols-0269.md#sym-268372)

<a id="sym-268419"></a>

## FMessageBusTester::IsActive

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 50 · prototype

```
bool FMessageBusTester::IsActive() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268374)

Комментарий исходника

```
~Begin IMessageBusTester interface
```

<a id="sym-268420"></a>

## FMessageBusTester::OnDiscoveredTesterListChanged

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 51 · function

```
FOnDiscoveredTesterListChanged & FMessageBusTester::OnDiscoveredTesterListChanged()
```

Границы Ctags · строки 51–51

```
51 Возвращает DiscoveredTesterListChangedDelegate
```

<a id="sym-268421"></a>

## FMessageBusTester::OnTestPlanChanged

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 52 · function

```
FOnTestPlanChanged & FMessageBusTester::OnTestPlanChanged()
```

Границы Ctags · строки 52–52

```
52 Возвращает TestPlanChangedDelegate
```

<a id="sym-268422"></a>

## FMessageBusTester::GetDiscoveredTesters

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 53 · function

```
TConstArrayView<TSharedPtr<FDiscoveredTester,ESPMode::ThreadSafe>> FMessageBusTester::GetDiscoveredTesters() const
```

Возвращает результат MakeArrayView с аргументами DiscoveredTesters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает MakeArrayView(DiscoveredTesters)
```

<a id="sym-268423"></a>

## FMessageBusTester::IsRunning

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 58 · function

```
bool FMessageBusTester::IsRunning() const
```

Возвращает результат TesterEndpoint.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает TesterEndpoint.IsValid()
```

<a id="sym-268424"></a>

## FMessageBusTester::StartSystem

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 62 · function

```
bool FMessageBusTester::StartSystem()
```

AST · строки 62–66

```
64 Вызывает Start()
65 Возвращает true
```

<a id="sym-268425"></a>

## FMessageBusTester::StopSystem

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 67 · function

```
bool FMessageBusTester::StopSystem()
```

AST · строки 67–71

```
69 Вызывает Stop()
70 Возвращает true
```

<a id="sym-268426"></a>

## FMessageBusTester::ClearLostTesters

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 73 · prototype

```
bool FMessageBusTester::ClearLostTesters()
```

[Разбор связанной реализации](symbols-0269.md#sym-268412)

<a id="sym-268427"></a>

## FMessageBusTester::GetTestPlan

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 74 · function

```
const FMessageBusTestPlan & FMessageBusTester::GetTestPlan() const
```

Границы Ctags · строки 74–74

```
74 Возвращает TestPlan
```

<a id="sym-268428"></a>

## FMessageBusTester::AddTestPlanItem

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 75 · prototype

```
void FMessageBusTester::AddTestPlanItem(FTestPlanItem NewItem)
```

[Разбор связанной реализации](symbols-0269.md#sym-268376)

<a id="sym-268429"></a>

## FMessageBusTester::RemoveTestPlanItem

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 76 · prototype

```
void FMessageBusTester::RemoveTestPlanItem(int32 Index)
```

[Разбор связанной реализации](symbols-0269.md#sym-268377)

<a id="sym-268430"></a>

## FMessageBusTester::StartTest

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 78 · prototype

```
bool FMessageBusTester::StartTest()
```

[Разбор связанной реализации](symbols-0269.md#sym-268378)

<a id="sym-268431"></a>

## FMessageBusTester::StopTest

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 79 · prototype

```
bool FMessageBusTester::StopTest(bool bShouldExitOnStop=false)
```

[Разбор связанной реализации](symbols-0269.md#sym-268380)

<a id="sym-268432"></a>

## FMessageBusTester::GetState

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 80 · prototype

```
EMessageBusTesterState FMessageBusTester::GetState() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268375)

<a id="sym-268433"></a>

## FMessageBusTester::Initialize

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 84 · prototype

```
void FMessageBusTester::Initialize()
```

[Разбор связанной реализации](symbols-0269.md#sym-268381)

<a id="sym-268434"></a>

## FMessageBusTester::Start

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 85 · prototype

```
void FMessageBusTester::Start()
```

[Разбор связанной реализации](symbols-0269.md#sym-268386)

<a id="sym-268435"></a>

## FMessageBusTester::Stop

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 86 · prototype

```
void FMessageBusTester::Stop()
```

[Разбор связанной реализации](symbols-0269.md#sym-268393)

<a id="sym-268436"></a>

## FMessageBusTester::SendKeepAlive_AnyThread

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 91 · prototype

```
void FMessageBusTester::SendKeepAlive_AnyThread()
```

[Разбор связанной реализации](symbols-0269.md#sym-268389)

<a id="sym-268437"></a>

## FMessageBusTester::SendMessageInternal

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 94 · prototype

```
bool FMessageBusTester::SendMessageInternal(FTesterBaseMessage * Payload,UScriptStruct * Type,const TArray<FMessageAddress> & Addresses,EMessageBusTesterMessageFlags InFlags) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268401)

Комментарий исходника

```
Sends a message using messagebus to connected providers
```

<a id="sym-268438"></a>

## FMessageBusTester::HandleDiscoveredTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 97 · prototype

```
void FMessageBusTester::HandleDiscoveredTester(const FGuid & Identifier,const FTesterInstanceDescriptor & Descriptor,const FMessageAddress & Address)
```

[Разбор связанной реализации](symbols-0269.md#sym-268402)

<a id="sym-268439"></a>

## FMessageBusTester::AddTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 98 · prototype

```
bool FMessageBusTester::AddTester(const FGuid & Identifier,const FTesterInstanceDescriptor & Descriptor,const FMessageAddress & Address)
```

[Разбор связанной реализации](symbols-0269.md#sym-268404)

<a id="sym-268440"></a>

## FMessageBusTester::FillTesterDescription

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 99 · prototype

```
void FMessageBusTester::FillTesterDescription(const FGuid & Identifier,const FTesterInstanceDescriptor & NewDescriptor,const FMessageAddress & NewAddress,TSharedPtr<FDiscoveredTester,ESPMode::ThreadSafe> & OutEntry) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268406)

<a id="sym-268441"></a>

## FMessageBusTester::ProcessOnGameThread

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 101 · prototype

```
void FMessageBusTester::ProcessOnGameThread(const FTesterDiscoveryMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0269.md#sym-268407)

<a id="sym-268442"></a>

## FMessageBusTester::ProcessOnGameThread

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 102 · prototype

```
void FMessageBusTester::ProcessOnGameThread(const FTesterStartTestMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0269.md#sym-268408)

<a id="sym-268443"></a>

## FMessageBusTester::ProcessOnGameThread

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 103 · prototype

```
void FMessageBusTester::ProcessOnGameThread(const FTesterStopTestMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0269.md#sym-268409)

<a id="sym-268444"></a>

## FMessageBusTester::ProcessOnGameThread

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 104 · prototype

```
void FMessageBusTester::ProcessOnGameThread(const FTestPayloadReceptionMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0269.md#sym-268410)

<a id="sym-268445"></a>

## FMessageBusTester::Tick

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 107 · prototype

```
bool FMessageBusTester::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0269.md#sym-268394)

<a id="sym-268446"></a>

## FMessageBusTester::UpdateDiscoveredTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 110 · prototype

```
void FMessageBusTester::UpdateDiscoveredTester()
```

[Разбор связанной реализации](symbols-0269.md#sym-268396)

Комментарий исходника

```
Updates each provider's state based on last communication timestamp
```

<a id="sym-268447"></a>

## FMessageBusTester::SendDiscoveryMessage

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 113 · prototype

```
void FMessageBusTester::SendDiscoveryMessage()
```

[Разбор связанной реализации](symbols-0269.md#sym-268397)

Комментарий исходника

```
Broadcasts a discovery message to find new providers and also keep communication active with all providers
```

<a id="sym-268448"></a>

## FMessageBusTester::OnPreExit

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 116 · prototype

```
void FMessageBusTester::OnPreExit()
```

[Разбор связанной реализации](symbols-0269.md#sym-268398)

Комментарий исходника

```
Shutdowns monitor before everything has exited. Let know providers that we're out
```

<a id="sym-268449"></a>

## FMessageBusTester::UpdateTestSequence

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 118 · prototype

```
void FMessageBusTester::UpdateTestSequence()
```

[Разбор связанной реализации](symbols-0269.md#sym-268399)

<a id="sym-268450"></a>

## FMessageBusTester::SendMessage

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 122 · function

```
bool FMessageBusTester::SendMessage(MessageType * Payload,EMessageBusTesterMessageFlags Flags)
```

AST · строки 122–138

```
124 Операция — static_assert(TIsDerivedFrom<MessageType, FTesterBaseMessage>::IsDerived, "MessageType must be a FTesterBaseMessage derived UStruct.");
126 Объявляет — FScopeLock Lock(&DiscoveredTesterCriticalSection);
128 Объявляет — TArray<FMessageAddress> TestersAddress;
129 Вызывает TestersAddress.Reserve(DiscoveredTesters.Num())
130 Перебор — for (const TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>& Tester : DiscoveredTesters)
132   Если (Tester->ConnectionState == EDiscoveredTesterConnectionState::Connected)
134     Вызывает TestersAddress.Add(Tester->Address)
137 Возвращает SendMessageInternal(Payload, MessageType::StaticStruct(), TestersAddress, Flags)
```

<a id="sym-268451"></a>

## FMessageBusTester::SendMessage

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 142 · function

```
bool FMessageBusTester::SendMessage(MessageType * Payload,const TArray<FMessageAddress> & Addresses,EMessageBusTesterMessageFlags Flags)
```

AST · строки 142–146

```
144 Операция — static_assert(TIsDerivedFrom<MessageType, FTesterBaseMessage>::IsDerived, "MessageType must be a FTesterBaseMessage derived UStruct.");
145 Возвращает SendMessageInternal(Payload, MessageType::StaticStruct(), Addresses, Flags)
```

<a id="sym-268452"></a>

## FMessageBusTester::SetupTestPlan

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 148 · prototype

```
void FMessageBusTester::SetupTestPlan()
```

[Разбор связанной реализации](symbols-0269.md#sym-268400)

<a id="sym-268453"></a>

## FMessageBusTester::HandleMessage

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 151 · prototype

```
void FMessageBusTester::HandleMessage(const TInboundType & Inbound,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0269.md#sym-268382)

<a id="sym-268454"></a>

## FMessageBusTester::SetState

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 153 · prototype

```
void FMessageBusTester::SetState(EMessageBusTesterState InState)
```

[Разбор связанной реализации](symbols-0269.md#sym-268373)

<a id="sym-268455"></a>

## FMessageBusTester::ExportResultsToCSV

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 157 · prototype

```
void FMessageBusTester::ExportResultsToCSV()
```

[Разбор связанной реализации](symbols-0269.md#sym-268392)

Комментарий исходника

```
Dump test results to a CSV file.
```

<a id="sym-268456"></a>

## FMessageBusTester::TriggerAppExit

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTester.h, строка 160 · prototype

```
void FMessageBusTester::TriggerAppExit()
```

[Разбор связанной реализации](symbols-0269.md#sym-268379)

Комментарий исходника

```
Set the shutdown timer to trigger this app to exit.
```

<a id="sym-268457"></a>

## MessageBusTesterUtils::GetInstanceDescriptor

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterCommon.cpp, строка 14 · function

```
FTesterInstanceDescriptor MessageBusTesterUtils::GetInstanceDescriptor()
```

AST · строки 14–32

```
16 Объявляет — FTesterInstanceDescriptor Descriptor;
19 Записывает в Descriptor.MachineName значение CachedComputerName
20 Записывает в Descriptor.ProcessId значение CachedProcessId
22 Записывает в Descriptor.FriendlyName значение GetDefault<UMessageBusTesterSettings>()->CommandLineFriendlyName
23 Если (Descriptor.FriendlyName == NAME_None)
25   Объявляет — const FString TempName = FString::Printf(TEXT("%s:%u"), *Descriptor.MachineName, Descriptor.ProcessId);
26   Записывает в Descriptor.FriendlyName значение *TempName
29 Записывает в Descriptor.SessionId значение GetDefault<UMessageBusTesterSettings>()->GetSessionId()
31 Возвращает Descriptor
```

<a id="sym-268458"></a>

## FMessageBusTesterLogger::Log

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterLogger.cpp, строка 7 · function

```
void FMessageBusTesterLogger::Log(const FName & TesterName,FString && InLogMessage,EMessageSeverity::Type Verbosity)
```

AST · строки 7–25

```
9 Если (Verbosity == EMessageSeverity::Info)
11   Вызывает UE_LOGF(LogMessageBusTester, Display, "%ls", *InLogMessage)
13 Иначе
13   Если (Verbosity == EMessageSeverity::Warning)
15     Вызывает UE_LOGF(LogMessageBusTester, Warning, "%ls", *InLogMessage)
17   Иначе
17     Если (Verbosity == EMessageSeverity::Error)
19       Вызывает UE_LOGF(LogMessageBusTester, Error, "%ls", *InLogMessage)
22 Объявляет — TSharedPtr<FMessageBusTesterLogEntry> NewEntry = MakeShared<FMessageBusTesterLogEntry>(TesterName, MoveTemp(InLogMessage), Verbosity);
23 Вызывает Entries.Add(NewEntry)
24 Вызывает OnMessageBusTesterNewLogReceived().Broadcast(NewEntry.ToSharedRef())
```

<a id="sym-268459"></a>

## FMessageBusTesterLogger::ClearLog

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterLogger.cpp, строка 27 · function

```
void FMessageBusTesterLogger::ClearLog()
```

AST · строки 27–31

```
29 Вызывает Entries.Empty()
30 Вызывает OnMessageBusTesterLogCleared().Broadcast()
```

<a id="sym-268460"></a>

## FMessageBusTesterLogger::Log

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterLogger.h, строка 18 · prototype

```
void FMessageBusTesterLogger::Log(const FName & TesterName,FString && InLogMessage,EMessageSeverity::Type Verbosity)
```

[Разбор связанной реализации](symbols-0269.md#sym-268458)

Комментарий исходника

```
~Begin IMessageBusTesterLogger interface
```

<a id="sym-268461"></a>

## FMessageBusTesterLogger::ClearLog

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterLogger.h, строка 19 · prototype

```
void FMessageBusTesterLogger::ClearLog()
```

[Разбор связанной реализации](symbols-0269.md#sym-268459)

<a id="sym-268462"></a>

## FMessageBusTesterLogger::OnMessageBusTesterNewLogReceived

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterLogger.h, строка 20 · function

```
FOnMessageBusTesterNewLogReceived & FMessageBusTesterLogger::OnMessageBusTesterNewLogReceived()
```

Границы Ctags · строки 20–20

```
20 Возвращает NewLogReceivedDelegate
```

<a id="sym-268463"></a>

## FMessageBusTesterLogger::OnMessageBusTesterLogCleared

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterLogger.h, строка 21 · function

```
FOnMessageBusTesterLogCleared & FMessageBusTesterLogger::OnMessageBusTesterLogCleared()
```

Границы Ctags · строки 21–21

```
21 Возвращает LogClearedDelegate
```

<a id="sym-268464"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterModule.cpp, строка 11 · function

```
DEFINE_LOG_CATEGORY(LogMessageBusTester)
```

Границы Ctags · строки 11–19

```
15 Записывает в MessageBusTester значение MakeUnique<FMessageBusTester>()
16 Вызывает MessageBusTester->Initialize()
18 Записывает в Logger значение MakeUnique<FMessageBusTesterLogger>()
```

<a id="sym-268465"></a>

## FMessageBusTesterModule::ShutdownModule

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterModule.cpp, строка 21 · function

```
void FMessageBusTesterModule::ShutdownModule()
```

Передаёт управление MessageBusTester.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает MessageBusTester.Reset()
```

<a id="sym-268466"></a>

## FMessageBusTesterModule::GetMessageBusTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterModule.cpp, строка 26 · function

```
IMessageBusTester & FMessageBusTesterModule::GetMessageBusTester()
```

Границы Ctags · строки 26–30

```
28 Вызывает check(MessageBusTester.IsValid())
29 Возвращает *MessageBusTester
```

<a id="sym-268467"></a>

## FMessageBusTesterModule::GetLogger

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterModule.cpp, строка 32 · function

```
IMessageBusTesterLogger & FMessageBusTesterModule::GetLogger()
```

Границы Ctags · строки 32–36

```
34 Вызывает check(Logger.IsValid())
35 Возвращает *Logger
```

<a id="sym-268468"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterModule.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMessageBusTester,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-268469"></a>

## FMessageBusTesterModule::~FMessageBusTesterModule

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterModule.h, строка 21 · prototype

```
FMessageBusTesterModule::~FMessageBusTesterModule()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-268470"></a>

## FMessageBusTesterModule::StartupModule

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterModule.h, строка 24 · prototype

```
void FMessageBusTesterModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-268471"></a>

## FMessageBusTesterModule::ShutdownModule

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterModule.h, строка 25 · prototype

```
void FMessageBusTesterModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0269.md#sym-268465)

<a id="sym-268472"></a>

## FMessageBusTesterModule::GetMessageBusTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterModule.h, строка 29 · prototype

```
IMessageBusTester & FMessageBusTesterModule::GetMessageBusTester()
```

[Разбор связанной реализации](symbols-0269.md#sym-268466)

Комментарий исходника

```
~Begin IMessageBusTesterModule interface
```

<a id="sym-268473"></a>

## FMessageBusTesterModule::GetLogger

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterModule.h, строка 30 · prototype

```
IMessageBusTesterLogger & FMessageBusTesterModule::GetLogger()
```

[Разбор связанной реализации](symbols-0269.md#sym-268467)

<a id="sym-268474"></a>

## UMessageBusTesterSettings::UMessageBusTesterSettings

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterSettings.cpp, строка 7 · function

```
UMessageBusTesterSettings::UMessageBusTesterSettings()
```

AST · строки 7–16

```
9 Объявляет — int32 CommandLineSessionIdTmp = 0;
10 Если (FParse::Value(FCommandLine::Get(), TEXT("-MessageBusTesterSessionId="), CommandLineSessionIdTmp))
12   Записывает в CommandLineSessionId значение CommandLineSessionIdTmp
15 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-MessageBusTesterFriendlyName="), CommandLineFriendlyName)
```

<a id="sym-268475"></a>

## UMessageBusTesterSettings::GetCategoryName

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterSettings.cpp, строка 18 · function

```
FName UMessageBusTesterSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает TEXT("Plugins")
```

<a id="sym-268476"></a>

## UMessageBusTesterSettings::GetSectionText

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterSettings.cpp, строка 24 · function

```
FText UMessageBusTesterSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "MessageBusTesteringPlugin", "MessageBusTesterSettingsSection", "MessageBus Tester". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает NSLOCTEXT("MessageBusTesteringPlugin", "MessageBusTesterSettingsSection", "MessageBus Tester")
```

<a id="sym-268477"></a>

## UMessageBusTesterSettings::GetSessionId

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Private/MessageBusTesterSettings.cpp, строка 31 · function

```
int32 UMessageBusTesterSettings::GetSessionId() const
```

AST · строки 31–39

```
33 Если (CommandLineSessionId.IsSet())
35   Возвращает CommandLineSessionId.GetValue()
38 Возвращает SessionId
```

<a id="sym-268478"></a>

## FPayloadInfo::FPayloadInfo

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/DiscoveredTester.h, строка 18 · function

```
FPayloadInfo::FPayloadInfo(const FTestPayloadMessage & PayloadMessage)
```

AST · строки 18–24

```
19 Инициализирует — : PayloadId(PayloadMessage.PayloadId) , SentTime(FPlatformTime::Seconds()) , PayloadSize(PayloadMessage.Payload.Num())
22 Пустое тело функции.
```

<a id="sym-268479"></a>

## FPayloadInfo::operator ==

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/DiscoveredTester.h, строка 26 · function

```
bool FPayloadInfo::operator ==(const FPayloadInfo & Other) const
```

AST · строки 26–29

```
28 Возвращает PayloadId == Other.PayloadId && PayloadSize == Other.PayloadSize
```

<a id="sym-268480"></a>

## FDiscoveredTester::operator ==

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/DiscoveredTester.h, строка 53 · function

```
bool FDiscoveredTester::operator ==(const FDiscoveredTester & Other) const
```

Результат определяет оператор == для левого операнда Identifier и правого операнда Other.Identifier.

AST · строки 53–53

```
53 Возвращает Identifier == Other.Identifier
```

<a id="sym-268481"></a>

## FDiscoveredTester::operator !=

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/DiscoveredTester.h, строка 54 · function

```
bool FDiscoveredTester::operator !=(const FDiscoveredTester & Other) const
```

AST · строки 54–54

```
54 Возвращает !(*this == Other)
```

<a id="sym-268482"></a>

## FDiscoveredTester::UpdateConnectionState

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/DiscoveredTester.h, строка 57 · prototype

```
UE_API void FDiscoveredTester::UpdateConnectionState()
```

[Разбор связанной реализации](symbols-0269.md#sym-268357)

<a id="sym-268483"></a>

## FDiscoveredTester::NotifyPayloadSent

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/DiscoveredTester.h, строка 58 · prototype

```
UE_API void FDiscoveredTester::NotifyPayloadSent(const FTestPayloadMessage & PayloadMessage)
```

[Разбор связанной реализации](symbols-0269.md#sym-268358)

<a id="sym-268484"></a>

## FDiscoveredTester::NotifyAckReceived

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/DiscoveredTester.h, строка 59 · prototype

```
UE_API void FDiscoveredTester::NotifyAckReceived(const FTestPayloadReceptionMessage & AckMessage)
```

[Разбор связанной реализации](symbols-0269.md#sym-268359)

<a id="sym-268485"></a>

## FDiscoveredTester::NotifyKeepAliveReceived

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/DiscoveredTester.h, строка 60 · prototype

```
UE_API void FDiscoveredTester::NotifyKeepAliveReceived(bool bIsReliable)
```

[Разбор связанной реализации](symbols-0269.md#sym-268361)

<a id="sym-268486"></a>

## FDiscoveredTester::IsPendingPayloadAck

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/DiscoveredTester.h, строка 61 · prototype

```
UE_API bool FDiscoveredTester::IsPendingPayloadAck(int32 PayloadId) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268362)

<a id="sym-268487"></a>

## IMessageBusTester::~IMessageBusTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTester.h, строка 17 · function

```
IMessageBusTester::~IMessageBusTester()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-268488"></a>

## IMessageBusTester::IsActive

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTester.h, строка 22 · prototype

```
bool IMessageBusTester::IsActive() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268489"></a>

## IMessageBusTester::GetDiscoveredTesters

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTester.h, строка 24 · prototype

```
TConstArrayView<TSharedPtr<FDiscoveredTester,ESPMode::ThreadSafe>> IMessageBusTester::GetDiscoveredTesters() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268490"></a>

## IMessageBusTester::ClearLostTesters

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTester.h, строка 27 · prototype

```
bool IMessageBusTester::ClearLostTesters()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268491"></a>

## IMessageBusTester::GetTestPlan

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTester.h, строка 29 · prototype

```
const FMessageBusTestPlan & IMessageBusTester::GetTestPlan() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268492"></a>

## IMessageBusTester::IsRunning

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTester.h, строка 31 · prototype

```
bool IMessageBusTester::IsRunning() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268493"></a>

## IMessageBusTester::StartSystem

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTester.h, строка 32 · prototype

```
bool IMessageBusTester::StartSystem()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268494"></a>

## IMessageBusTester::StopSystem

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTester.h, строка 33 · prototype

```
bool IMessageBusTester::StopSystem()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268495"></a>

## IMessageBusTester::StartTest

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTester.h, строка 35 · prototype

```
bool IMessageBusTester::StartTest()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268496"></a>

## IMessageBusTester::StopTest

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTester.h, строка 36 · prototype

```
bool IMessageBusTester::StopTest(bool bShouldExitOnStop=false)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268497"></a>

## IMessageBusTester::AddTestPlanItem

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTester.h, строка 37 · prototype

```
void IMessageBusTester::AddTestPlanItem(FTestPlanItem NewItem)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268498"></a>

## IMessageBusTester::RemoveTestPlanItem

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTester.h, строка 38 · prototype

```
void IMessageBusTester::RemoveTestPlanItem(int32 Index)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268499"></a>

## IMessageBusTester::GetState

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTester.h, строка 39 · prototype

```
EMessageBusTesterState IMessageBusTester::GetState() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268500"></a>

## IMessageBusTester::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTester.h, строка 41 · prototype

```
IMessageBusTester::DECLARE_MULTICAST_DELEGATE(FOnDiscoveredTesterListChanged)
```

Явное объявление · строки 41–41

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDiscoveredTesterListChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-268501"></a>

## IMessageBusTester::OnDiscoveredTesterListChanged

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTester.h, строка 42 · prototype

```
FOnDiscoveredTesterListChanged & IMessageBusTester::OnDiscoveredTesterListChanged()
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268502"></a>

## IMessageBusTester::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTester.h, строка 44 · prototype

```
IMessageBusTester::DECLARE_MULTICAST_DELEGATE(FOnTestPlanChanged)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTestPlanChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-268503"></a>

## IMessageBusTester::OnTestPlanChanged

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTester.h, строка 45 · prototype

```
FOnTestPlanChanged & IMessageBusTester::OnTestPlanChanged()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268504"></a>

## FMessageBusTesterLogEntry::FMessageBusTesterLogEntry

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTesterLogger.h, строка 12 · prototype

```
FMessageBusTesterLogEntry::FMessageBusTesterLogEntry()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-268505"></a>

## FMessageBusTesterLogEntry::FMessageBusTesterLogEntry

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTesterLogger.h, строка 13 · function

```
FMessageBusTesterLogEntry::FMessageBusTesterLogEntry(FName InLogSource,FString && InLogMessage,EMessageSeverity::Type InMessageSeverity)
```

AST · строки 13–17

```
14 Инициализирует — : Source(InLogSource) , LogMessage(MoveTemp(InLogMessage)) , MessageSeverity(InMessageSeverity)
17 Пустое тело функции.
```

<a id="sym-268506"></a>

## IMessageBusTesterLogger::~IMessageBusTesterLogger

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTesterLogger.h, строка 29 · prototype

```
IMessageBusTesterLogger::~IMessageBusTesterLogger()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-268507"></a>

## IMessageBusTesterLogger::Log

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTesterLogger.h, строка 31 · prototype

```
void IMessageBusTesterLogger::Log(const FName & TesterName,FString && InLogMessage,EMessageSeverity::Type Verbosity=EMessageSeverity::Info)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268508"></a>

## IMessageBusTesterLogger::ClearLog

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTesterLogger.h, строка 32 · prototype

```
void IMessageBusTesterLogger::ClearLog()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268509"></a>

## IMessageBusTesterLogger::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTesterLogger.h, строка 34 · prototype

```
IMessageBusTesterLogger::DECLARE_MULTICAST_DELEGATE_OneParam(FOnMessageBusTesterNewLogReceived,TSharedRef<FMessageBusTesterLogEntry>)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMessageBusTesterNewLogReceived,TSharedRef<FMessageBusTesterLogEntry>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-268510"></a>

## IMessageBusTesterLogger::OnMessageBusTesterNewLogReceived

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTesterLogger.h, строка 35 · prototype

```
FOnMessageBusTesterNewLogReceived & IMessageBusTesterLogger::OnMessageBusTesterNewLogReceived()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268511"></a>

## IMessageBusTesterLogger::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTesterLogger.h, строка 37 · prototype

```
IMessageBusTesterLogger::DECLARE_MULTICAST_DELEGATE(FOnMessageBusTesterLogCleared)
```

Явное объявление · строки 37–37

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMessageBusTesterLogCleared). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-268512"></a>

## IMessageBusTesterLogger::OnMessageBusTesterLogCleared

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTesterLogger.h, строка 38 · prototype

```
FOnMessageBusTesterLogCleared & IMessageBusTesterLogger::OnMessageBusTesterLogCleared()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268513"></a>

## IMessageBusTesterModule::GetMessageBusTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTesterModule.h, строка 14 · prototype

```
IMessageBusTester & IMessageBusTesterModule::GetMessageBusTester()
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268514"></a>

## IMessageBusTesterModule::GetLogger

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/IMessageBusTesterModule.h, строка 16 · prototype

```
IMessageBusTesterLogger & IMessageBusTesterModule::GetLogger()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268515"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/MessageBusTesterCommon.h, строка 24 · prototype

```
ENUM_CLASS_FLAGS(EMessageBusTesterMessageFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-268516"></a>

## FTesterDiscoveryMessage::FTesterDiscoveryMessage

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/MessageBusTesterCommon.h, строка 107 · prototype

```
FTesterDiscoveryMessage::FTesterDiscoveryMessage()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-268517"></a>

## FTesterDiscoveryMessage::FTesterDiscoveryMessage

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/MessageBusTesterCommon.h, строка 108 · function

```
FTesterDiscoveryMessage::FTesterDiscoveryMessage(FTesterInstanceDescriptor && InDescriptor)
```

AST · строки 108–110

```
109 Инициализирует — : Descriptor(MoveTemp(InDescriptor))
110 Пустое тело функции.
```

<a id="sym-268518"></a>

## FTesterKeepAliveMessage::FTesterKeepAliveMessage

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/MessageBusTesterCommon.h, строка 128 · prototype

```
FTesterKeepAliveMessage::FTesterKeepAliveMessage()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-268519"></a>

## FTesterKeepAliveMessage::FTesterKeepAliveMessage

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/MessageBusTesterCommon.h, строка 129 · function

```
FTesterKeepAliveMessage::FTesterKeepAliveMessage(uint64 InNumber)
```

AST · строки 129–131

```
130 Инициализирует — : KeepAliveNumber(InNumber)
131 Пустое тело функции.
```

<a id="sym-268520"></a>

## FTesterStartTestMessage::FTesterStartTestMessage

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/MessageBusTesterCommon.h, строка 176 · prototype

```
FTesterStartTestMessage::FTesterStartTestMessage()
```

Явное объявление · строки 176–176

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-268521"></a>

## FTesterStopTestMessage::FTesterStopTestMessage

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/MessageBusTesterCommon.h, строка 193 · prototype

```
FTesterStopTestMessage::FTesterStopTestMessage()
```

Явное объявление · строки 193–193

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-268522"></a>

## FTestPayloadMessage::FTestPayloadMessage

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/MessageBusTesterCommon.h, строка 210 · prototype

```
FTestPayloadMessage::FTestPayloadMessage()
```

Явное объявление · строки 210–210

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-268523"></a>

## FTestPayloadReceptionMessage::FTestPayloadReceptionMessage

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/MessageBusTesterCommon.h, строка 233 · prototype

```
FTestPayloadReceptionMessage::FTestPayloadReceptionMessage()
```

Явное объявление · строки 233–233

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-268524"></a>

## MessageBusTesterUtils::GetInstanceDescriptor

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/MessageBusTesterCommon.h, строка 249 · prototype

```
UE_API FTesterInstanceDescriptor MessageBusTesterUtils::GetInstanceDescriptor()
```

[Разбор связанной реализации](symbols-0269.md#sym-268457)

<a id="sym-268525"></a>

## UMessageBusTesterSettings::UMessageBusTesterSettings

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/MessageBusTesterSettings.h, строка 21 · prototype

```
UE_API UMessageBusTesterSettings::UMessageBusTesterSettings()
```

[Разбор связанной реализации](symbols-0269.md#sym-268474)

<a id="sym-268526"></a>

## UMessageBusTesterSettings::GetCategoryName

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/MessageBusTesterSettings.h, строка 23 · prototype

```
UE_API FName UMessageBusTesterSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268475)

Комментарий исходника

```
~ Begin UDevelopperSettings interface
```

<a id="sym-268527"></a>

## UMessageBusTesterSettings::GetSectionText

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/MessageBusTesterSettings.h, строка 25 · prototype

```
UE_API FText UMessageBusTesterSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268476)

<a id="sym-268528"></a>

## UMessageBusTesterSettings::GetSessionId

Plugins/Experimental/MessageBusTester/Source/MessageBusTester/Public/MessageBusTesterSettings.h, строка 30 · prototype

```
UE_API int32 UMessageBusTesterSettings::GetSessionId() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268477)

Комментарий исходника

```
Returns current SessionId either based on settings or overriden by commandline
```

<a id="sym-268529"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/MessageBusTesterEditorModule.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogMessageBusTesterEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-268530"></a>

## FMessageBusTesterEditorModule::DisplayMessageBusTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/MessageBusTesterEditorModule.cpp, строка 16 · function

```
void FMessageBusTesterEditorModule::DisplayMessageBusTester()
```

AST · строки 16–19

```
18 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(SMessageBusTesterPanel::GetTabName())
```

<a id="sym-268531"></a>

## FMessageBusTesterEditorModule::StartupModule

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/MessageBusTesterEditorModule.cpp, строка 21 · function

```
void FMessageBusTesterEditorModule::StartupModule()
```

AST · строки 21–24

```
23 Вызывает SMessageBusTesterPanel::RegisterNomadTabSpawner(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsMiscCategory())
```

<a id="sym-268532"></a>

## FMessageBusTesterEditorModule::ShutdownModule

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/MessageBusTesterEditorModule.cpp, строка 26 · function

```
void FMessageBusTesterEditorModule::ShutdownModule()
```

AST · строки 26–32

```
28 Если (!IsRunningCommandlet() && UObjectInitialized() && !IsEngineExitRequested())
30   Вызывает SMessageBusTesterPanel::UnregisterNomadTabSpawner()
```

<a id="sym-268533"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/MessageBusTesterEditorModule.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMessageBusTesterEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-268534"></a>

## MessageBusTesterHelper::Get

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/MessageBusTesterEditorModule.h, строка 22 · function

```
IMessageBusTesterModule & MessageBusTesterHelper::Get()
```

Границы Ctags · строки 22–26

```
24 Объявляет — const FName ModuleName = TEXT("MessageBusTester");
25 Возвращает FModuleManager::LoadModuleChecked<IMessageBusTesterModule>(ModuleName)
```

<a id="sym-268535"></a>

## MessageBusTesterHelper::IsAvailable

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/MessageBusTesterEditorModule.h, строка 28 · function

```
bool MessageBusTesterHelper::IsAvailable()
```

AST · строки 28–32

```
30 Объявляет — const FName ModuleName = TEXT("MessageBusTester");
31 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-268536"></a>

## FMessageBusTesterEditorModule::DisplayMessageBusTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/MessageBusTesterEditorModule.h, строка 38 · prototype

```
void FMessageBusTesterEditorModule::DisplayMessageBusTester()
```

[Разбор связанной реализации](symbols-0269.md#sym-268530)

<a id="sym-268537"></a>

## FMessageBusTesterEditorModule::GetMessagingStatistics

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/MessageBusTesterEditorModule.h, строка 41 · function

```
INetworkMessagingExtension * FMessageBusTesterEditorModule::GetMessagingStatistics()
```

AST с фрагментами · строки 41–66

```
43 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
44 Если (IsInGameThread())
46   Если (ModularFeatures.IsModularFeatureAvailable(INetworkMessagingExtension::ModularFeatureName))
48     Возвращает &ModularFeatures.GetModularFeature<INetworkMessagingExtension>(INetworkMessagingExtension::ModularFeatureName)
51 Иначе
53   Вызывает ModularFeatures.LockModularFeatureList()
54   Операция — ON_SCOPE_EXIT { ModularFeatures.UnlockModularFeatureList(); }
59   Если (ModularFeatures.IsModularFeatureAvailable(INetworkMessagingExtension::ModularFeatureName))
61     Возвращает &ModularFeatures.GetModularFeature<INetworkMessagingExtension>(INetworkMessagingExtension::ModularFeatureName)
64 Вызывает ensureMsgf(false, TEXT("Feature %s is unavailable"), *INetworkMessagingExtension::ModularFeatureName.ToString())
65 Возвращает nullptr
```

<a id="sym-268538"></a>

## FMessageBusTesterEditorModule::StartupModule

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/MessageBusTesterEditorModule.h, строка 69 · prototype

```
void FMessageBusTesterEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0269.md#sym-268531)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-268539"></a>

## FMessageBusTesterEditorModule::ShutdownModule

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/MessageBusTesterEditorModule.h, строка 70 · prototype

```
void FMessageBusTesterEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0269.md#sym-268532)

<a id="sym-268540"></a>

## FMessageBusTesterEditorStyle::FMessageBusTesterEditorStyle

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/MessageBusTesterEditorStyle.cpp, строка 11 · function

```
FMessageBusTesterEditorStyle::FMessageBusTesterEditorStyle()
```

AST · строки 11–50

```
12 Инициализирует — : FSlateStyleSet("MessageBusTesterEditorStyle")
14 Если (IPluginManager::Get().FindPlugin(TEXT("MessageBusTester")))
16   Объявляет — const FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("MessageBusTester"))->GetContentDir();
17   Вызывает SetContentRoot(ContentDir)
18   Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
23 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
24 Объявляет — FTableRowStyle CriticalStateRow(FCoreStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row"));
25 Вызывает CriticalStateRow.SetEvenRowBackgroundBrush(FSlateColorBrush(FLinearColor(0.2f, 0.0f, 0.0f, 0.1f))) .SetOddRowBackgroundBrush(FSlateColorBrush(FLinearColor(0.2f, 0.0f, 0.0f, 0.1f)))
28 Вызывает Set("TableView.CriticalStateRow", CriticalStateRow)
33 Объявляет — FCheckBoxStyle SwitchStyle = FCheckBoxStyle() .SetForegroundColor(FLinearColor::White) .SetUncheckedImage(FSlateImageBrush(RootToContentDir(TEXT("Switch_OFF.png")), FVector2D(28.0F, 14.0F))) .SetUncheckedHoveredImage(FSlateImageBrush(RootToContentDir(TEXT("Switch_OFF.png")), FVector2D(28.0F, 14.0F))) .SetUncheckedPressedImage(FSlateImageBrush(RootToContentDir(TEXT("Switch_OFF.png")), FVector2D(28.0F, 14.0F))) .SetCheckedImage(FSlateImageBrush(RootToContentDir(TEXT("Switch_ON.png")), FVector2D(28.0F, 14.0F))) .SetCheckedHoveredImage(FSlateImageBrush(RootToContentDir(TEXT("Switch_ON.png")), FVector2D(28.0F, 14.0F))) .SetCheckedPressedImage(FSlateImageBrush(RootToContentDir(TEXT("Switch_ON.png")), FVector2D(28.0F, 14.0F))) .SetPadding(FMargin(0, 0, 0, 1));
43 Вызывает Set("ViewMode", SwitchStyle)
47 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
49 Операция — #undef IMAGE_BRUSH
```

<a id="sym-268541"></a>

## FMessageBusTesterEditorStyle::~FMessageBusTesterEditorStyle

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/MessageBusTesterEditorStyle.cpp, строка 52 · function

```
FMessageBusTesterEditorStyle::~FMessageBusTesterEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-268542"></a>

## FMessageBusTesterEditorStyle::Get

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/MessageBusTesterEditorStyle.cpp, строка 57 · function

```
FMessageBusTesterEditorStyle & FMessageBusTesterEditorStyle::Get()
```

Границы Ctags · строки 57–61

```
59 Объявляет — static FMessageBusTesterEditorStyle Inst;
60 Возвращает Inst
```

<a id="sym-268543"></a>

## FMessageBusTesterEditorStyle::Get

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/MessageBusTesterEditorStyle.h, строка 14 · prototype

```
FMessageBusTesterEditorStyle & FMessageBusTesterEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0269.md#sym-268542)

Комментарий исходника

```
Access the singleton instance for this style set
```

<a id="sym-268544"></a>

## FMessageBusTesterEditorStyle::FMessageBusTesterEditorStyle

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/MessageBusTesterEditorStyle.h, строка 18 · prototype

```
FMessageBusTesterEditorStyle::FMessageBusTesterEditorStyle()
```

[Разбор связанной реализации](symbols-0269.md#sym-268540)

<a id="sym-268545"></a>

## FMessageBusTesterEditorStyle::~FMessageBusTesterEditorStyle

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/MessageBusTesterEditorStyle.h, строка 19 · prototype

```
FMessageBusTesterEditorStyle::~FMessageBusTesterEditorStyle()
```

[Разбор связанной реализации](symbols-0269.md#sym-268541)

<a id="sym-268546"></a>

## SMessageBusTesterLogEntryTableRow::Construct

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.cpp, строка 27 · function

```
void SMessageBusTesterLogEntryTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwerTableView)
```

AST · строки 27–34

```
29 Записывает в LogEntry значение InArgs._LogEntry
31 Объявляет — Super::FArguments Arg;
33 Вызывает Super::Construct(Arg, InOwerTableView)
```

<a id="sym-268547"></a>

## SMessageBusTesterLogEntryTableRow::GenerateWidgetForColumn

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.cpp, строка 36 · function

```
TSharedRef<SWidget> SMessageBusTesterLogEntryTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 36–65

```
38 Если (MessageBusTesterLoggerUtils::HeaderIdName_SourceTester == ColumnName)
40   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SMessageBusTesterLogEntryTableRow::GetSourceTester) ]
50 Если (MessageBusTesterLoggerUtils::HeaderIdName_LogMessage == ColumnName)
52   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SMessageBusTesterLogEntryTableRow::GetLogMessage) .ColorAndOpacity(this, &SMessageBusTesterLogEntryTableRow::GetLogMessageTextColor) ]
64 Возвращает SNullWidget::NullWidget
```

<a id="sym-268548"></a>

## SMessageBusTesterLogEntryTableRow::GetSourceTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.cpp, строка 67 · function

```
FText SMessageBusTesterLogEntryTableRow::GetSourceTester() const
```

AST · строки 67–75

```
69 Если (TSharedPtr<FMessageBusTesterLogEntry> EntryPtr = LogEntry.Pin())
71   Возвращает FText::FromName(EntryPtr->Source)
74 Возвращает FText::GetEmpty()
```

<a id="sym-268549"></a>

## SMessageBusTesterLogEntryTableRow::GetLogMessage

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.cpp, строка 77 · function

```
FText SMessageBusTesterLogEntryTableRow::GetLogMessage() const
```

AST · строки 77–85

```
79 Если (TSharedPtr<FMessageBusTesterLogEntry> EntryPtr = LogEntry.Pin())
81   Возвращает FText::FromString(EntryPtr->LogMessage)
84 Возвращает FText::GetEmpty()
```

<a id="sym-268550"></a>

## SMessageBusTesterLogEntryTableRow::GetLogMessageTextColor

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.cpp, строка 88 · function

```
FSlateColor SMessageBusTesterLogEntryTableRow::GetLogMessageTextColor() const
```

AST · строки 88–103

```
90 Если (TSharedPtr<FMessageBusTesterLogEntry> EntryPtr = LogEntry.Pin())
92   Выбор ветви — switch (EntryPtr->MessageSeverity)
94     Ветка EMessageSeverity::Warning
94       Возвращает FLinearColor::Yellow
95     Ветка EMessageSeverity::Error
95       Возвращает FLinearColor::Red
96     Ветка EMessageSeverity::PerformanceWarning
96       Возвращает FLinearColor::Yellow
97     Ветка EMessageSeverity::Info
97       Возвращает FSlateColor::UseForeground()
98     Ветка default
98       Возвращает FSlateColor::UseForeground()
102 Возвращает FLinearColor::Gray
```

<a id="sym-268551"></a>

## SMessageBusTestLogger::~SMessageBusTestLogger

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.cpp, строка 105 · function

```
SMessageBusTestLogger::~SMessageBusTestLogger()
```

AST · строки 105–112

```
107 Если (MessageBusTesterHelper::IsAvailable())
109   Вызывает MessageBusTesterHelper::Get().GetLogger().OnMessageBusTesterNewLogReceived().RemoveAll(this)
110   Вызывает MessageBusTesterHelper::Get().GetLogger().OnMessageBusTesterLogCleared().RemoveAll(this)
```

<a id="sym-268552"></a>

## SMessageBusTestLogger::Construct

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.cpp, строка 114 · function

```
void SMessageBusTestLogger::Construct(const FArguments & InArgs)
```

AST · строки 114–164

```
116 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Fill) .Padding(10.f, 0.f, 10.f, 10.f) [ SNew(SBorder) //.BorderImage(FEditorStyle::GetBrush("Menu.Background")) .Padding(2.f) [ SAssignNew(LogEntriesListView, SListView<TSharedPtr<FMessageBusTesterLogEntry>>) .ListItemsSource(&LogEntries) .OnGenerateRow(this, &SMessageBusTestLogger::OnGenerateActivityRowWidget) .SelectionMode(ESelectionMode::None) //.AllowOverscroll(EAllowOverscroll::No) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(MessageBusTesterLoggerUtils::HeaderIdName_SourceTester) .FillWidth(25.f) .DefaultLabel(LOCTEXT("HeaderName_SourceName", "Tester Name")) + SHeaderRow::Column(MessageBusTesterLoggerUtils::HeaderIdName_LogMessage) .FillWidth(75.f) .DefaultLabel(LOCTEXT("HeaderName_LogMessage", "Message")) ) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) [ SNew(SButton) .ContentPadding(FMargin(4.f, 2.f)) .OnClicked(this, &SMessageBusTestLogger::OnLogClearedClicked) [ SNew(STextBlock) .Text(LOCTEXT("ClearLabel", "Clear")) ] ] ] ]
162 Вызывает MessageBusTesterHelper::Get().GetLogger().OnMessageBusTesterNewLogReceived().AddSP(this, &SMessageBusTestLogger::OnNewLogReceived)
163 Вызывает MessageBusTesterHelper::Get().GetLogger().OnMessageBusTesterLogCleared().AddSP(this, &SMessageBusTestLogger::OnLogCleared)
```

<a id="sym-268553"></a>

## SMessageBusTestLogger::Tick

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.cpp, строка 166 · function

```
void SMessageBusTestLogger::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 166–169

```
167 Пустое тело функции.
```

<a id="sym-268554"></a>

## SMessageBusTestLogger::OnGenerateActivityRowWidget

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.cpp, строка 171 · function

```
TSharedRef<ITableRow> SMessageBusTestLogger::OnGenerateActivityRowWidget(TSharedPtr<FMessageBusTesterLogEntry> InLogEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 171–176

```
173 Объявляет — TSharedRef<SMessageBusTesterLogEntryTableRow> Row = SNew(SMessageBusTesterLogEntryTableRow, OwnerTable) .LogEntry(InLogEntry);
175 Возвращает Row
```

<a id="sym-268555"></a>

## SMessageBusTestLogger::OnNewLogReceived

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.cpp, строка 178 · function

```
void SMessageBusTestLogger::OnNewLogReceived(TSharedRef<FMessageBusTesterLogEntry> NewLog)
```

AST · строки 178–182

```
180 Вызывает LogEntries.Insert(NewLog, 0)
181 Вызывает LogEntriesListView->RequestListRefresh()
```

<a id="sym-268556"></a>

## SMessageBusTestLogger::OnLogCleared

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.cpp, строка 184 · function

```
void SMessageBusTestLogger::OnLogCleared()
```

AST · строки 184–188

```
186 Вызывает LogEntries.Empty()
187 Вызывает LogEntriesListView->RequestListRefresh()
```

<a id="sym-268557"></a>

## SMessageBusTestLogger::OnLogClearedClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.cpp, строка 190 · function

```
FReply SMessageBusTestLogger::OnLogClearedClicked()
```

AST · строки 190–194

```
192 Вызывает MessageBusTesterHelper::Get().GetLogger().ClearLog()
193 Возвращает FReply::Handled()
```

<a id="sym-268558"></a>

## SMessageBusTesterLogEntryTableRow::SLATE_BEGIN_ARGS

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.h, строка 24 · function

```
SMessageBusTesterLogEntryTableRow::SLATE_BEGIN_ARGS(SMessageBusTesterLogEntryTableRow)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-268559"></a>

## SMessageBusTesterLogEntryTableRow::SLATE_ARGUMENT

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.h, строка 25 · prototype

```
SMessageBusTesterLogEntryTableRow::SLATE_ARGUMENT(TSharedPtr<FMessageBusTesterLogEntry>,LogEntry)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-268560"></a>

## SMessageBusTesterLogEntryTableRow::GenerateWidgetForColumn

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.h, строка 31 · prototype

```
TSharedRef<SWidget> SMessageBusTesterLogEntryTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0269.md#sym-268547)

<a id="sym-268561"></a>

## SMessageBusTesterLogEntryTableRow::GetSourceTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.h, строка 33 · prototype

```
FText SMessageBusTesterLogEntryTableRow::GetSourceTester() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268548)

<a id="sym-268562"></a>

## SMessageBusTesterLogEntryTableRow::GetLogMessage

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.h, строка 34 · prototype

```
FText SMessageBusTesterLogEntryTableRow::GetLogMessage() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268549)

<a id="sym-268563"></a>

## SMessageBusTesterLogEntryTableRow::GetLogMessageTextColor

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.h, строка 35 · prototype

```
FSlateColor SMessageBusTesterLogEntryTableRow::GetLogMessageTextColor() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268550)

<a id="sym-268564"></a>

## SMessageBusTestLogger::SLATE_BEGIN_ARGS

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.h, строка 45 · function

```
SMessageBusTestLogger::SLATE_BEGIN_ARGS(SMessageBusTestLogger)
```

AST · строки 45–46

```
46 Пустое тело функции.
```

<a id="sym-268565"></a>

## SMessageBusTestLogger::~SMessageBusTestLogger

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.h, строка 49 · prototype

```
SLATE_END_ARGS () SMessageBusTestLogger::~SMessageBusTestLogger()
```

Реализация для этой записи пока не установлена.

<a id="sym-268566"></a>

## SMessageBusTestLogger::Construct

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.h, строка 52 · prototype

```
void SMessageBusTestLogger::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0269.md#sym-268552)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-268567"></a>

## SMessageBusTestLogger::Tick

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.h, строка 55 · prototype

```
void SMessageBusTestLogger::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0269.md#sym-268553)

Комментарий исходника

```
~ Begin SCompoundWidget interface
```

<a id="sym-268568"></a>

## SMessageBusTestLogger::OnGenerateActivityRowWidget

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.h, строка 59 · prototype

```
TSharedRef<ITableRow> SMessageBusTestLogger::OnGenerateActivityRowWidget(TSharedPtr<FMessageBusTesterLogEntry> InLogEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0269.md#sym-268554)

<a id="sym-268569"></a>

## SMessageBusTestLogger::OnNewLogReceived

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.h, строка 60 · prototype

```
void SMessageBusTestLogger::OnNewLogReceived(TSharedRef<FMessageBusTesterLogEntry> NewLog)
```

[Разбор связанной реализации](symbols-0269.md#sym-268555)

<a id="sym-268570"></a>

## SMessageBusTestLogger::OnLogCleared

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.h, строка 61 · prototype

```
void SMessageBusTestLogger::OnLogCleared()
```

[Разбор связанной реализации](symbols-0269.md#sym-268556)

<a id="sym-268571"></a>

## SMessageBusTestLogger::OnLogClearedClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestLogger.h, строка 62 · prototype

```
FReply SMessageBusTestLogger::OnLogClearedClicked()
```

[Разбор связанной реализации](symbols-0269.md#sym-268557)

<a id="sym-268572"></a>

## SMessageBusTesterSegmentersTableRow::Construct

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 34 · function

```
void SMessageBusTesterSegmentersTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwerTableView)
```

AST · строки 34–41

```
36 Записывает в Segmenter значение InArgs._Segmenter
38 Объявляет — Super::FArguments Arg;
40 Вызывает Super::Construct(Arg, InOwerTableView)
```

<a id="sym-268573"></a>

## SMessageBusTesterSegmentersTableRow::GenerateWidgetForColumn

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 43 · function

```
TSharedRef<SWidget> SMessageBusTesterSegmentersTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 43–107

```
45 Объявляет — using namespace MessageBusTesterNetworkUtils;
46 Если (HeaderIdName_MessageId == ColumnName)
48   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SMessageBusTesterSegmentersTableRow::GetMessageId) ]
58 Если (HeaderIdName_SentSegments == ColumnName)
60   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SMessageBusTesterSegmentersTableRow::GetSentSegments) ]
70 Если (HeaderIdName_AckSegments == ColumnName)
72   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SMessageBusTesterSegmentersTableRow::GetAckSegments) ]
82 Если (HeaderIdName_TotalSize == ColumnName)
84   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SMessageBusTesterSegmentersTableRow::GetSize) ]
94 Если (HeaderIdName_DataRate == ColumnName)
96   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SMessageBusTesterSegmentersTableRow::GetDataRate) ]
106 Возвращает SNullWidget::NullWidget
```

<a id="sym-268574"></a>

## SMessageBusTesterSegmentersTableRow::GetMessageId

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 109 · function

```
FText SMessageBusTesterSegmentersTableRow::GetMessageId() const
```

AST · строки 109–116

```
111 Если (TSharedPtr<FSegmenterRowData> SegStats = Segmenter.Pin() )
113   Возвращает FText::AsNumber(SegStats->Stats.MessageId)
115 Возвращает FText::GetEmpty()
```

<a id="sym-268575"></a>

## SMessageBusTesterSegmentersTableRow::GetSentSegments

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 118 · function

```
FText SMessageBusTesterSegmentersTableRow::GetSentSegments() const
```

AST · строки 118–125

```
120 Если (TSharedPtr<FSegmenterRowData> SegStats = Segmenter.Pin() )
122   Возвращает FText::AsNumber(SegStats->Stats.BytesSent)
124 Возвращает FText::GetEmpty()
```

<a id="sym-268576"></a>

## SMessageBusTesterSegmentersTableRow::GetAckSegments

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 127 · function

```
FText SMessageBusTesterSegmentersTableRow::GetAckSegments() const
```

AST · строки 127–134

```
129 Если (TSharedPtr<FSegmenterRowData> SegStats = Segmenter.Pin() )
131   Возвращает FText::AsNumber(SegStats->Stats.BytesAcknowledged)
133 Возвращает FText::GetEmpty()
```

<a id="sym-268577"></a>

## SMessageBusTesterSegmentersTableRow::GetSize

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 136 · function

```
FText SMessageBusTesterSegmentersTableRow::GetSize() const
```

AST · строки 136–143

```
138 Если (TSharedPtr<FSegmenterRowData> SegStats = Segmenter.Pin() )
140   Возвращает FText::AsNumber(SegStats->Stats.BytesToSend)
142 Возвращает FText::GetEmpty()
```

<a id="sym-268578"></a>

## SMessageBusTesterSegmentersTableRow::GetDataRate

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 145 · function

```
FText SMessageBusTesterSegmentersTableRow::GetDataRate() const
```

AST · строки 145–155

```
147 Если (TSharedPtr<FSegmenterRowData> SegStats = Segmenter.Pin() )
149   Объявляет — FNumberFormattingOptions Options;
150   Записывает в Options.MaximumFractionalDigits значение 2
151   Записывает в Options.MinimumFractionalDigits значение 2
152   Возвращает FText::Format(LOCTEXT("BitsPerSec", "{0}"), FText::AsNumber(SegStats->ComputeTransferRate(), &Options) )
154 Возвращает LOCTEXT("ZeroBits","0")
```

<a id="sym-268579"></a>

## SMessageBusTestNetwork::Construct

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 159 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMessageBusTestNetwork::Construct(const FArguments & InArgs)
```

AST · строки 159–250

```
161 Объявляет — using namespace MessageBusTesterNetworkUtils;
163 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SVerticalBox) // Toolbar + SVerticalBox::Slot() .HAlign(HAlign_Left) .AutoHeight() [ SNew(STextBlock) .Text(this, &SMessageBusTestNetwork::GetIPAddress) ] + SVerticalBox::Slot() .HAlign(HAlign_Left) .AutoHeight() [ SNew(STextBlock) .Text(this, &SMessageBusTestNetwork::GetWindowSize) ] + SVerticalBox::Slot() .HAlign(HAlign_Left) .AutoHeight() [ SNew(STextBlock) .Text(this, &SMessageBusTestNetwork::GetAverageRTT) ] + SVerticalBox::Slot() .HAlign(HAlign_Left) .AutoHeight() [ SNew(STextBlock) .Text(this, &SMessageBusTestNetwork::GetSegmentsInFlight) ] + SVerticalBox::Slot() .HAlign(HAlign_Left) .AutoHeight() [ SNew(STextBlock) .Text(this, &SMessageBusTestNetwork::GetBytesSent) ] + SVerticalBox::Slot() .HAlign(HAlign_Left) .AutoHeight() [ SNew(STextBlock) .Text(this, &SMessageBusTestNetwork::GetSegmentsLost) ] ] + SVerticalBox::Slot() [ SNew(SBorder) .Padding(2.f) [ SAssignNew(SegmenterListView, SListView<TSharedPtr<FSegmenterRowData>>) .ListItemsSource(GetSegmenterListSource()) .OnGenerateRow(this, &SMessageBusTestNetwork::OnGenerateActivityRowWidget) .SelectionMode(ESelectionMode::None) //.AllowOverscroll(EAllowOverscroll::No) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column( HeaderIdName_MessageId ) .FillWidth(2.f) .DefaultLabel(LOCTEXT("HeaderName_MessageId", "Id")) + SHeaderRow::Column( HeaderIdName_SentSegments ) .FillWidth(2.f) .DefaultLabel(LOCTEXT("HeaderName_SentSegments", "Sent")) + SHeaderRow::Column( HeaderIdName_AckSegments ) .FillWidth(2.f) .DefaultLabel(LOCTEXT("HeaderName_AckSegments", "Ack")) + SHeaderRow::Column( HeaderIdName_TotalSize ) .FillWidth(2.f) .DefaultLabel(LOCTEXT("HeaderName_TotalSize", "Size")) + SHeaderRow::Column( HeaderIdName_DataRate ) .FillWidth(2.f) .DefaultLabel(LOCTEXT("HeaderName_Rate", "Rate (Mbit/s)")) ) ] ] ]
246 Если (INetworkMessagingExtension* Statistics = FMessageBusTesterEditorModule::GetMessagingStatistics())
248   Вызывает Statistics->OnOutboundTransferUpdatedFromThread().AddRaw(this, &SMessageBusTestNetwork::HandleSegmenterUpdated)
```

<a id="sym-268580"></a>

## SMessageBusTestNetwork::~SMessageBusTestNetwork

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 255 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION SMessageBusTestNetwork::~SMessageBusTestNetwork()
```

AST · строки 255–261

```
257 Если (INetworkMessagingExtension* Statistics = FMessageBusTesterEditorModule::GetMessagingStatistics())
259   Вызывает Statistics->OnOutboundTransferUpdatedFromThread().RemoveAll(this)
```

<a id="sym-268581"></a>

## SMessageBusTestNetwork::HandleSegmenterUpdated

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 263 · function

```
void SMessageBusTestNetwork::HandleSegmenterUpdated(FOutboundTransferStatistics InStats)
```

AST · строки 263–266

```
265 Вызывает OutboundStats.Enqueue(MoveTemp(InStats))
```

<a id="sym-268582"></a>

## SMessageBusTestNetwork::GetSegmenterListSource

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 268 · function

```
const SMessageBusTestNetwork::FSegmenterStatsArray * SMessageBusTestNetwork::GetSegmenterListSource() const
```

AST · строки 268–284

```
270 Если (Item.IsValid())
272   Объявляет — TSharedPtr<FDiscoveredTesterTableRowData> Data = Item.Pin();
273   Если (Data.IsValid())
275     Если (SMessageBusTestNetwork::FSegmenterStatsArray const * SegmenterData = AllSegmenters.Find(Data->EndpointIdentifier))
277       Возвращает SegmenterData
282 Объявляет — static FSegmenterStatsArray EmptyArray;
283 Возвращает &EmptyArray
```

<a id="sym-268583"></a>

## SMessageBusTestNetwork::OnGenerateActivityRowWidget

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 286 · function

```
TSharedRef<ITableRow> SMessageBusTestNetwork::OnGenerateActivityRowWidget(TSharedPtr<FSegmenterRowData> InSegmenter,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 286–291

```
288 Объявляет — TSharedRef<SMessageBusTesterSegmentersTableRow> Row = SNew(SMessageBusTesterSegmentersTableRow, OwnerTable) .Segmenter(InSegmenter);
290 Возвращает Row
```

<a id="sym-268584"></a>

## SMessageBusTestNetwork::Tick

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 293 · function

```
void SMessageBusTestNetwork::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 293–331

```
295 Объявляет — TArray<FOutboundTransferStatistics> StatsList;
296 Объявляет — FOutboundTransferStatistics Stats;
297 Цикл с условием — while (OutboundStats.Dequeue(Stats))
299   Вызывает StatsList.Add(Stats)
302 Если (StatsList.Num())
304   Перебор — for (FOutboundTransferStatistics SingleStat : StatsList)
306     Объявляет — FSegmenterStatsArray& Array = AllSegmenters.FindOrAdd(SingleStat.DestinationId);
307     Объявляет — TSharedPtr<FSegmenterRowData> SharedValue = MakeShared<FSegmenterRowData>(SingleStat);
310     Объявляет — auto Pos = Algo::UpperBound(Array, SharedValue, [](const TSharedPtr<FSegmenterRowData>& Value, const TSharedPtr<FSegmenterRowData>& Check) { if (Check.IsValid() && Value.IsValid()) { return *Value < *Check; } return false; });
318     Если (Array.Num()>0 && Pos < Array.Num() && Array[Pos] && *Array[Pos] == SingleStat)
320       Записывает в *Array[Pos] значение SingleStat
322     Иначе
324       Вызывает Array.Insert(MoveTemp(SharedValue),Pos)
327   Вызывает SegmenterListView->RequestListRefresh()
330 Вызывает Super::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-268585"></a>

## SMessageBusTestNetwork::Tick::__anon316500ab0102

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 311 · function

```
SMessageBusTestNetwork::Tick::__anon316500ab0102(const TSharedPtr<FSegmenterRowData>& Value, const TSharedPtr<FSegmenterRowData>& Check)
```

Лямбда AST · строки 311–317

```
310 Захват лямбды — []
312 Если (Check.IsValid() && Value.IsValid())
314   Возвращает *Value < *Check
316 Возвращает false
```

<a id="sym-268586"></a>

## SMessageBusTestNetwork::GetStats

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 334 · function

```
FMessageTransportStatistics SMessageBusTestNetwork::GetStats() const
```

AST · строки 334–341

```
336 Если (TSharedPtr<FDiscoveredTesterTableRowData> RowData = Item.Pin())
338   Возвращает RowData->LatestStats()
340 Возвращает {}
```

<a id="sym-268587"></a>

## SMessageBusTestNetwork::SetNetworkViewData

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 343 · function

```
void SMessageBusTestNetwork::SetNetworkViewData(TWeakPtr<FDiscoveredTesterTableRowData> View)
```

AST · строки 343–351

```
345 Записывает в Item значение View
346 Если (SegmenterListView)
348   Вызывает SegmenterListView->SetItemsSource(GetSegmenterListSource())
349   Вызывает SegmenterListView->RequestListRefresh()
```

<a id="sym-268588"></a>

## SMessageBusTestNetwork::GetIPAddress

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 353 · function

```
FText SMessageBusTestNetwork::GetIPAddress() const
```

AST · строки 353–357

```
355 Объявляет — FMessageTransportStatistics Stats = GetStats();
356 Возвращает FText::Format(LOCTEXT("CurrentIpAddress", "IPv4 Address {0}"), FText::FromString(Stats.IPv4AsString))
```

<a id="sym-268589"></a>

## SMessageBusTestNetwork::GetAverageRTT

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 359 · function

```
FText SMessageBusTestNetwork::GetAverageRTT() const
```

AST · строки 359–363

```
361 Объявляет — FMessageTransportStatistics Stats = GetStats();
362 Возвращает FText::Format(LOCTEXT("CurrentRTT", "Average RTT: {0} ms"), FText::AsNumber(Stats.AverageRTT.GetFractionMilli()))
```

<a id="sym-268590"></a>

## SMessageBusTestNetwork::GetSegmentsInFlight

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 365 · function

```
FText SMessageBusTestNetwork::GetSegmentsInFlight() const
```

AST · строки 365–369

```
367 Объявляет — FMessageTransportStatistics Stats = GetStats();
368 Возвращает FText::Format(LOCTEXT("BytesInFlight", "Bytes Inflight: {0}"), FText::AsNumber(Stats.BytesInflight))
```

<a id="sym-268591"></a>

## SMessageBusTestNetwork::GetWindowSize

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 371 · function

```
FText SMessageBusTestNetwork::GetWindowSize() const
```

AST · строки 371–375

```
373 Объявляет — FMessageTransportStatistics Stats = GetStats();
374 Возвращает FText::Format(LOCTEXT("WindowSize", "WindowSize : {0}"), FText::AsNumber(Stats.WindowSize))
```

<a id="sym-268592"></a>

## SMessageBusTestNetwork::GetBytesSent

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 377 · function

```
FText SMessageBusTestNetwork::GetBytesSent() const
```

AST · строки 377–381

```
379 Объявляет — FMessageTransportStatistics Stats = GetStats();
380 Возвращает FText::Format(LOCTEXT("BytesSent", "Bytes Sent : {0}"), FText::AsNumber(Stats.TotalBytesSent))
```

<a id="sym-268593"></a>

## SMessageBusTestNetwork::GetSegmentsLost

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.cpp, строка 383 · function

```
FText SMessageBusTestNetwork::GetSegmentsLost() const
```

AST · строки 383–397

```
385 Объявляет — FMessageTransportStatistics Stats = GetStats();
386 Объявляет — double PercentLoss = 0;
388 Если (Stats.TotalBytesSent > 0)
390   Записывает в PercentLoss значение 100 * (static_cast<double>(Stats.TotalBytesLost) / static_cast<double>(Stats.TotalBytesSent))
393 Объявляет — FNumberFormattingOptions Options;
394 Записывает в Options.MaximumFractionalDigits значение 2
395 Записывает в Options.MinimumFractionalDigits значение 2
396 Возвращает FText::Format(LOCTEXT("BytesLost", "Bytes Lost : {0} ({1}%) "), FText::AsNumber(Stats.TotalBytesLost), FText::AsNumber(PercentLoss, &Options))
```

<a id="sym-268594"></a>

## FSegmenterRowData::FSegmenterRowData

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 24 · function

```
FSegmenterRowData::FSegmenterRowData(const FOutboundTransferStatistics & InStats)
```

AST · строки 24–28

```
25 Инициализирует — : Stats(InStats)
27 Записывает в UpdateTime значение AddTime = FDateTime::UtcNow()
```

<a id="sym-268595"></a>

## FSegmenterRowData::operator <

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 30 · function

```
bool FSegmenterRowData::operator <(const FSegmenterRowData & Other) const
```

Результат определяет оператор >= для левого операнда Stats.MessageId и правого операнда Other.Stats.MessageId.

AST · строки 30–34

```
33 Возвращает Stats.MessageId >= Other.Stats.MessageId
```

<a id="sym-268596"></a>

## FSegmenterRowData::operator ==

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 36 · function

```
bool FSegmenterRowData::operator ==(const FOutboundTransferStatistics & Other) const
```

Результат определяет оператор == для левого операнда Stats.MessageId и правого операнда Other.MessageId.

AST · строки 36–39

```
38 Возвращает Stats.MessageId == Other.MessageId
```

<a id="sym-268597"></a>

## FSegmenterRowData::operator =

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 41 · function

```
FSegmenterRowData & FSegmenterRowData::operator =(const FOutboundTransferStatistics & InStats)
```

Границы Ctags · строки 41–46

```
43 Записывает в Stats значение InStats
44 Записывает в UpdateTime значение FDateTime::UtcNow()
45 Возвращает *this
```

<a id="sym-268598"></a>

## FSegmenterRowData::ComputeTransferRate

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 48 · function

```
double FSegmenterRowData::ComputeTransferRate() const
```

AST · строки 48–61

```
50 Объявляет — FTimespan Span = UpdateTime - AddTime;
51 Объявляет — double Seconds = Span.GetTotalSeconds();
52 Если (Seconds > UE_KINDA_SMALL_NUMBER )
56   Объявляет — constexpr double Bits = 8.0;
57   Объявляет — constexpr double MegaBits = 1000000;
58   Возвращает (double)(Stats.BytesSent * 8.0) / MegaBits /(double)Seconds
60 Возвращает 0
```

<a id="sym-268599"></a>

## SMessageBusTesterSegmentersTableRow::SLATE_BEGIN_ARGS

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 72 · function

```
SMessageBusTesterSegmentersTableRow::SLATE_BEGIN_ARGS(SMessageBusTesterSegmentersTableRow)
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-268600"></a>

## SMessageBusTesterSegmentersTableRow::SLATE_ARGUMENT

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 73 · prototype

```
SMessageBusTesterSegmentersTableRow::SLATE_ARGUMENT(TSharedPtr<FSegmenterRowData>,Segmenter)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-268601"></a>

## SMessageBusTesterSegmentersTableRow::GenerateWidgetForColumn

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 80 · prototype

```
TSharedRef<SWidget> SMessageBusTesterSegmentersTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0269.md#sym-268573)

<a id="sym-268602"></a>

## SMessageBusTesterSegmentersTableRow::GetMessageId

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 82 · prototype

```
FText SMessageBusTesterSegmentersTableRow::GetMessageId() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268574)

<a id="sym-268603"></a>

## SMessageBusTesterSegmentersTableRow::GetSentSegments

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 83 · prototype

```
FText SMessageBusTesterSegmentersTableRow::GetSentSegments() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268575)

<a id="sym-268604"></a>

## SMessageBusTesterSegmentersTableRow::GetAckSegments

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 84 · prototype

```
FText SMessageBusTesterSegmentersTableRow::GetAckSegments() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268576)

<a id="sym-268605"></a>

## SMessageBusTesterSegmentersTableRow::GetSize

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 85 · prototype

```
FText SMessageBusTesterSegmentersTableRow::GetSize() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268577)

<a id="sym-268606"></a>

## SMessageBusTesterSegmentersTableRow::GetDataRate

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 86 · prototype

```
FText SMessageBusTesterSegmentersTableRow::GetDataRate() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268578)

<a id="sym-268607"></a>

## SMessageBusTestNetwork::~SMessageBusTestNetwork

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 97 · prototype

```
SMessageBusTestNetwork::~SMessageBusTestNetwork()
```

Реализация для этой записи пока не установлена.

<a id="sym-268608"></a>

## SMessageBusTestNetwork::SLATE_BEGIN_ARGS

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 103 · function

```
SMessageBusTestNetwork::SLATE_BEGIN_ARGS(SMessageBusTestNetwork)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-268609"></a>

## SMessageBusTestNetwork::SLATE_END_ARGS

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 104 · prototype

```
SMessageBusTestNetwork::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-268610"></a>

## SMessageBusTestNetwork::GetIPAddress

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 108 · prototype

```
FText SMessageBusTestNetwork::GetIPAddress() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268588)

<a id="sym-268611"></a>

## SMessageBusTestNetwork::GetAverageRTT

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 109 · prototype

```
FText SMessageBusTestNetwork::GetAverageRTT() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268589)

<a id="sym-268612"></a>

## SMessageBusTestNetwork::GetWindowSize

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 110 · prototype

```
FText SMessageBusTestNetwork::GetWindowSize() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268591)

<a id="sym-268613"></a>

## SMessageBusTestNetwork::GetSegmentsInFlight

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 111 · prototype

```
FText SMessageBusTestNetwork::GetSegmentsInFlight() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268590)

<a id="sym-268614"></a>

## SMessageBusTestNetwork::GetBytesSent

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 112 · prototype

```
FText SMessageBusTestNetwork::GetBytesSent() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268592)

<a id="sym-268615"></a>

## SMessageBusTestNetwork::GetSegmentsLost

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 113 · prototype

```
FText SMessageBusTestNetwork::GetSegmentsLost() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268593)

<a id="sym-268616"></a>

## SMessageBusTestNetwork::GetStats

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 115 · prototype

```
FMessageTransportStatistics SMessageBusTestNetwork::GetStats() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268586)

<a id="sym-268617"></a>

## SMessageBusTestNetwork::SetNetworkViewData

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 116 · prototype

```
void SMessageBusTestNetwork::SetNetworkViewData(TWeakPtr<FDiscoveredTesterTableRowData> View)
```

[Разбор связанной реализации](symbols-0269.md#sym-268587)

<a id="sym-268618"></a>

## SMessageBusTestNetwork::GetSegmenterListSource

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 119 · prototype

```
const FSegmenterStatsArray * SMessageBusTestNetwork::GetSegmenterListSource() const
```

Реализация для этой записи пока не установлена.

<a id="sym-268619"></a>

## SMessageBusTestNetwork::Tick

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 121 · prototype

```
void SMessageBusTestNetwork::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0269.md#sym-268584)

<a id="sym-268620"></a>

## SMessageBusTestNetwork::HandleSegmenterUpdated

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 124 · prototype

```
void SMessageBusTestNetwork::HandleSegmenterUpdated(FOutboundTransferStatistics InStats)
```

[Разбор связанной реализации](symbols-0269.md#sym-268581)

<a id="sym-268621"></a>

## SMessageBusTestNetwork::OnGenerateActivityRowWidget

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestNetwork.h, строка 126 · prototype

```
TSharedRef<ITableRow> SMessageBusTestNetwork::OnGenerateActivityRowWidget(TSharedPtr<FSegmenterRowData> InLogEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0269.md#sym-268583)

<a id="sym-268622"></a>

## SMessageBusTestPlan::Construct

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestPlan.cpp, строка 27 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMessageBusTestPlan::Construct(const FArguments & InArgs)
```

AST · строки 27–86

```
29 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .VAlign(VAlign_Fill) [ // Test plan entries SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) [ SNew(SMessageBusTestPlanListView) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .ContentPadding(FMargin(4.f, 2.f)) .OnClicked(this, &SMessageBusTestPlan::OnAddPayloadClicked) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("AddPayload", "Add")) ] ] + SHorizontalBox::Slot() [ SNew(SButton) .ContentPadding(FMargin(4.f, 2.f)) .OnClicked(this, &SMessageBusTestPlan::OnStartTestClicked) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("StartActivity", "Start")) ] ] + SHorizontalBox::Slot() [ SNew(SButton) .ContentPadding(FMargin(4.f, 2.f)) .OnClicked(this, &SMessageBusTestPlan::OnStopTestClicked) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("StopActivity", "Stop")) ] ] ] ]
```

<a id="sym-268623"></a>

## SMessageBusTestPlan::OnStartTestClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestPlan.cpp, строка 88 · function

```
FReply SMessageBusTestPlan::OnStartTestClicked()
```

AST · строки 88–94

```
90 Вызывает MessageBusTesterHelper::Get().GetMessageBusTester().StartTest()
93 Возвращает FReply::Handled()
```

<a id="sym-268624"></a>

## SMessageBusTestPlan::OnStopTestClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestPlan.cpp, строка 97 · function

```
FReply SMessageBusTestPlan::OnStopTestClicked()
```

AST · строки 97–101

```
99 Вызывает MessageBusTesterHelper::Get().GetMessageBusTester().StopTest()
100 Возвращает FReply::Handled()
```

<a id="sym-268625"></a>

## SMessageBusTestPlan::OnAddPayloadClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestPlan.cpp, строка 103 · function

```
FReply SMessageBusTestPlan::OnAddPayloadClicked()
```

AST · строки 103–107

```
105 Вызывает SAddTestPlanEntryDialog::OpenDialog()
106 Возвращает FReply::Handled()
```

<a id="sym-268626"></a>

## SMessageBusTestPlan::~SMessageBusTestPlan

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestPlan.h, строка 28 · prototype

```
SMessageBusTestPlan::~SMessageBusTestPlan()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-268627"></a>

## SMessageBusTestPlan::SLATE_BEGIN_ARGS

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestPlan.h, строка 34 · function

```
SMessageBusTestPlan::SLATE_BEGIN_ARGS(SMessageBusTestPlan)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-268628"></a>

## SMessageBusTestPlan::SLATE_END_ARGS

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestPlan.h, строка 35 · prototype

```
SMessageBusTestPlan::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-268629"></a>

## SMessageBusTestPlan::OnStartTestClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestPlan.h, строка 41 · prototype

```
FReply SMessageBusTestPlan::OnStartTestClicked()
```

[Разбор связанной реализации](symbols-0269.md#sym-268623)

<a id="sym-268630"></a>

## SMessageBusTestPlan::OnStopTestClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestPlan.h, строка 42 · prototype

```
FReply SMessageBusTestPlan::OnStopTestClicked()
```

[Разбор связанной реализации](symbols-0269.md#sym-268624)

<a id="sym-268631"></a>

## SMessageBusTestPlan::OnAddPayloadClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTestPlan.h, строка 43 · prototype

```
FReply SMessageBusTestPlan::OnAddPayloadClicked()
```

[Разбор связанной реализации](symbols-0269.md#sym-268625)

<a id="sym-268632"></a>

## MessageBusTesterUtilities::CreateApp

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.cpp, строка 41 · function

```
TSharedRef<SDockTab> MessageBusTesterUtilities::CreateApp(const FSpawnTabArgs & Args)
```

AST · строки 41–48

```
43 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SMessageBusTesterPanel) ]
```

<a id="sym-268633"></a>

## SMessageBusTesterPanel::GetTabName

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.cpp, строка 51 · function

```
FName SMessageBusTesterPanel::GetTabName()
```

AST · строки 51–54

```
53 Возвращает MessageBusTesterUtilities::NAME_App
```

<a id="sym-268634"></a>

## SMessageBusTesterPanel::RegisterNomadTabSpawner

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.cpp, строка 56 · function

```
void SMessageBusTesterPanel::RegisterNomadTabSpawner(TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

AST · строки 56–68

```
58 Объявляет — FTabSpawnerEntry& TabSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(MessageBusTesterUtilities::NAME_App, FOnSpawnTab::CreateStatic(&MessageBusTesterUtilities::CreateApp)) .SetDisplayName(LOCTEXT("TabTitle", "MessageBus Tester")) .SetTooltipText(LOCTEXT("TooltipText", "Test MessageBus performance")) .SetIcon(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.GameSettings.Small"));
63 Ветка препроцессора — #if WITH_EDITOR
64   Вызывает TabSpawnerEntry.SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsMiscCategory())
65   Ветка препроцессора — #else
66     Вызывает TabSpawnerEntry.SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory())
```

<a id="sym-268635"></a>

## SMessageBusTesterPanel::UnregisterNomadTabSpawner

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.cpp, строка 70 · function

```
void SMessageBusTesterPanel::UnregisterNomadTabSpawner()
```

AST · строки 70–76

```
72 Если (FSlateApplication::IsInitialized())
74   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(MessageBusTesterUtilities::NAME_App)
```

<a id="sym-268636"></a>

## SMessageBusTesterPanel::GetPanelInstance

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.cpp, строка 78 · function

```
TSharedPtr<SMessageBusTesterPanel> SMessageBusTesterPanel::GetPanelInstance()
```

Возвращает результат SMessageBusTesterPanel::PanelInstance.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает SMessageBusTesterPanel::PanelInstance.Pin()
```

<a id="sym-268637"></a>

## SMessageBusTesterPanel::~SMessageBusTesterPanel

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.cpp, строка 83 · function

```
SMessageBusTesterPanel::~SMessageBusTesterPanel()
```

AST · строки 83–89

```
85 Если (DiscoveredTestersList.IsValid())
87   Вызывает DiscoveredTestersList->OnSelectionChanged().RemoveAll(this)
```

<a id="sym-268638"></a>

## SMessageBusTesterPanel::Construct

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.cpp, строка 92 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMessageBusTesterPanel::Construct(const FArguments & InArgs)
```

AST · строки 92–196

```
94 Записывает в PanelInstance значение StaticCastSharedRef<SMessageBusTesterPanel>(AsShared())
96 Вызывает SAssignNew(DiscoveredTestersList, SDiscoveredTesterListView)
98 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) // Toolbar + SVerticalBox::Slot() .AutoHeight() .Padding(5.f, 5.f, 5.f, 5.f) [ MakeToolbarWidget() ] + SVerticalBox::Slot() .Padding(5.f, 5.f, 5.f, 5.f) .FillHeight(.3) [ SNew(SSplitter) .Orientation(Orient_Horizontal) + SSplitter::Slot() .Value(.75f) [ // Discovered tester List SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) [ DiscoveredTestersList.ToSharedRef() ] ] + SSplitter::Slot() .Value(.25f) [ // Data Provider Activities SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) [ SAssignNew(NetworkView, SMessageBusTestNetwork) ] ] ] + SVerticalBox::Slot() .FillHeight(.3f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(.75f) [ SAssignNew(Logger, SMessageBusTestLogger) ] + SHorizontalBox::Slot() .FillWidth(.25f) [ SAssignNew(TestPlan, SMessageBusTestPlan) ] ] // This tester status + SVerticalBox::Slot() .Padding(5.f, 5.f, 5.f, 5.f) .AutoHeight() [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) [ SNew(SHorizontalBox) // Spacer + SHorizontalBox::Slot() [ SNew(SSpacer) ] // Status + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(10.f, 10.f, 10.f, 10.f) [ SNew(STextBlock) .Text(LOCTEXT("TesterStatusLabel", "State : ")) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(10.f, 10.f, 10.f, 10.f) [ SNew(STextBlock) .Text(this, &SMessageBusTesterPanel::GetTesterStatus) ] ] ] ] ]
195 Вызывает DiscoveredTestersList->OnSelectionChanged().AddRaw(this, &SMessageBusTesterPanel::HandleSelectionChange)
```

<a id="sym-268639"></a>

## SMessageBusTesterPanel::HandleSelectionChange

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.cpp, строка 198 · function

```
void SMessageBusTesterPanel::HandleSelectionChange(FDiscoveredTesterTableRowDataPtr RowData)
```

AST · строки 198–204

```
200 Если (NetworkView.IsValid())
202   Вызывает NetworkView->SetNetworkViewData(RowData)
```

<a id="sym-268640"></a>

## SMessageBusTesterPanel::MakeToolbarWidget

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.cpp, строка 206 · function

```
TSharedRef<SWidget> SMessageBusTesterPanel::MakeToolbarWidget()
```

AST · строки 206–259

```
208 Объявляет — TSharedRef<SWidget> Toolbar = SNew(SBorder) .VAlign(VAlign_Center) .Padding(FMargin(5.f, 5.f, 5.f, 5.f)) [ SNew(SHorizontalBox) // Clear entries buttons + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "ToggleButton") .ToolTipText_Lambda([this]() {return GetStartStopButtonTooltip();}) .ContentPadding(FMargin(4.f, 4.f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SMessageBusTesterPanel::OnStartStopClicked) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "AnimViewport.MessageText") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.14")) .Text(FEditorFontGlyphs::Stop) .ColorAndOpacity_Lambda([this]() {return GetStartStopButtonColor();}) ] ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "ToggleButton") .ToolTipText(LOCTEXT("ClearButton_ToolTip", "Clear lost providers.")) .ContentPadding(FMargin(4.f, 4.f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SMessageBusTesterPanel::OnClearClicked) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.14")) .Text(FEditorFontGlyphs::Eraser) .ColorAndOpacity(FLinearColor::White) ] ] ] ];
258 Возвращает Toolbar
```

<a id="sym-268641"></a>

## SMessageBusTesterPanel::MakeToolbarWidget::__anon46df44480102

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.cpp, строка 225 · function

```
SMessageBusTesterPanel::MakeToolbarWidget::__anon46df44480102()
```

Лямбда AST · строки 225–225

```
225 Захват лямбды — [this]
225 Возвращает GetStartStopButtonTooltip()
```

<a id="sym-268642"></a>

## SMessageBusTesterPanel::MakeToolbarWidget::__anon46df44480202

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.cpp, строка 235 · function

```
SMessageBusTesterPanel::MakeToolbarWidget::__anon46df44480202()
```

Лямбда AST · строки 235–235

```
235 Захват лямбды — [this]
235 Возвращает GetStartStopButtonColor()
```

<a id="sym-268643"></a>

## SMessageBusTesterPanel::GetStartStopButtonTooltip

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.cpp, строка 262 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FText SMessageBusTesterPanel::GetStartStopButtonTooltip()
```

AST · строки 262–272

```
264 Если (MessageBusTesterHelper::Get().GetMessageBusTester().IsRunning())
266   Возвращает LOCTEXT("StopTesting", "Stop testing framework.")
268 Иначе
270   Возвращает LOCTEXT("StartTesting", "Start testing framework.")
```

<a id="sym-268644"></a>

## SMessageBusTesterPanel::GetStartStopButtonColor

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.cpp, строка 274 · function

```
FLinearColor SMessageBusTesterPanel::GetStartStopButtonColor()
```

AST · строки 274–284

```
276 Если (MessageBusTesterHelper::Get().GetMessageBusTester().IsRunning())
278   Возвращает FLinearColor::Green
280 Иначе
282   Возвращает FLinearColor::Red
```

<a id="sym-268645"></a>

## SMessageBusTesterPanel::OnStartStopClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.cpp, строка 286 · function

```
FReply SMessageBusTesterPanel::OnStartStopClicked()
```

AST · строки 286–297

```
288 Если (!MessageBusTesterHelper::Get().GetMessageBusTester().IsRunning())
290   Вызывает MessageBusTesterHelper::Get().GetMessageBusTester().StartSystem()
292 Иначе
294   Вызывает MessageBusTesterHelper::Get().GetMessageBusTester().StopSystem()
296 Возвращает FReply::Handled()
```

<a id="sym-268646"></a>

## SMessageBusTesterPanel::OnClearClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.cpp, строка 299 · function

```
FReply SMessageBusTesterPanel::OnClearClicked()
```

AST · строки 299–306

```
301 Если (MessageBusTesterHelper::Get().GetMessageBusTester().ClearLostTesters())
303   Вызывает DiscoveredTestersList->RebuildDiscoveredTesterList()
305 Возвращает FReply::Handled()
```

<a id="sym-268647"></a>

## SMessageBusTesterPanel::GetTesterStatus

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.cpp, строка 308 · function

```
FText SMessageBusTesterPanel::GetTesterStatus() const
```

AST · строки 308–319

```
310 Объявляет — const EMessageBusTesterState State = MessageBusTesterHelper::Get().GetMessageBusTester().GetState();
311 Если (State == EMessageBusTesterState::Active)
313   Возвращает LOCTEXT("MonitorStatusActive", "Active")
315 Иначе
317   Возвращает LOCTEXT("MonitorStatusInactive", "Inactive")
```

<a id="sym-268648"></a>

## SMessageBusTesterPanel::~SMessageBusTesterPanel

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.h, строка 29 · prototype

```
SMessageBusTesterPanel::~SMessageBusTesterPanel()
```

[Разбор связанной реализации](symbols-0269.md#sym-268637)

<a id="sym-268649"></a>

## SMessageBusTesterPanel::GetTabName

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.h, строка 31 · prototype

```
FName SMessageBusTesterPanel::GetTabName()
```

[Разбор связанной реализации](symbols-0269.md#sym-268633)

<a id="sym-268650"></a>

## SMessageBusTesterPanel::RegisterNomadTabSpawner

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.h, строка 32 · prototype

```
void SMessageBusTesterPanel::RegisterNomadTabSpawner(TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

[Разбор связанной реализации](symbols-0269.md#sym-268634)

<a id="sym-268651"></a>

## SMessageBusTesterPanel::UnregisterNomadTabSpawner

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.h, строка 33 · prototype

```
void SMessageBusTesterPanel::UnregisterNomadTabSpawner()
```

[Разбор связанной реализации](symbols-0269.md#sym-268635)

<a id="sym-268652"></a>

## SMessageBusTesterPanel::GetPanelInstance

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.h, строка 34 · prototype

```
TSharedPtr<SMessageBusTesterPanel> SMessageBusTesterPanel::GetPanelInstance()
```

[Разбор связанной реализации](symbols-0269.md#sym-268636)

<a id="sym-268653"></a>

## SMessageBusTesterPanel::SLATE_BEGIN_ARGS

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.h, строка 42 · function

```
SMessageBusTesterPanel::SLATE_BEGIN_ARGS(SMessageBusTesterPanel)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-268654"></a>

## SMessageBusTesterPanel::SLATE_END_ARGS

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.h, строка 43 · prototype

```
SMessageBusTesterPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-268655"></a>

## SMessageBusTesterPanel::HandleSelectionChange

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.h, строка 47 · prototype

```
void SMessageBusTesterPanel::HandleSelectionChange(FDiscoveredTesterTableRowDataPtr RowData)
```

[Разбор связанной реализации](symbols-0269.md#sym-268639)

<a id="sym-268656"></a>

## SMessageBusTesterPanel::MakeToolbarWidget

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.h, строка 51 · prototype

```
TSharedRef<SWidget> SMessageBusTesterPanel::MakeToolbarWidget()
```

[Разбор связанной реализации](symbols-0269.md#sym-268640)

Комментарий исходника

```
Make the toolbar widgets
```

<a id="sym-268657"></a>

## SMessageBusTesterPanel::GetStartStopButtonTooltip

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.h, строка 54 · prototype

```
FText SMessageBusTesterPanel::GetStartStopButtonTooltip()
```

Комментарий исходника

```
Get the tooltip text for the stop / start toolbar button.
```

<a id="sym-268658"></a>

## SMessageBusTesterPanel::GetStartStopButtonColor

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.h, строка 57 · prototype

```
FLinearColor SMessageBusTesterPanel::GetStartStopButtonColor()
```

[Разбор связанной реализации](symbols-0269.md#sym-268644)

Комментарий исходника

```
Get the start stop button color.
```

<a id="sym-268659"></a>

## SMessageBusTesterPanel::OnStartStopClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.h, строка 60 · prototype

```
FReply SMessageBusTesterPanel::OnStartStopClicked()
```

[Разбор связанной реализации](symbols-0269.md#sym-268645)

Комментарий исходника

```
Handles start / stop button clicked
```

<a id="sym-268660"></a>

## SMessageBusTesterPanel::OnClearClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.h, строка 63 · prototype

```
FReply SMessageBusTesterPanel::OnClearClicked()
```

[Разбор связанной реализации](symbols-0269.md#sym-268646)

Комментарий исходника

```
Handles clear everything button clicked
```

<a id="sym-268661"></a>

## SMessageBusTesterPanel::OnShowProjectSettingsClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.h, строка 66 · prototype

```
FReply SMessageBusTesterPanel::OnShowProjectSettingsClicked()
```

Комментарий исходника

```
Handles message bus tester settings button clicked
```

<a id="sym-268662"></a>

## SMessageBusTesterPanel::GetTesterStatus

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.h, строка 69 · prototype

```
FText SMessageBusTesterPanel::GetTesterStatus() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268647)

Комментарий исходника

```
Returns tester status
```

<a id="sym-268663"></a>

## SMessageBusTesterPanel::OnStartTestClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.h, строка 71 · prototype

```
FReply SMessageBusTesterPanel::OnStartTestClicked()
```

Реализация для этой записи пока не установлена.

<a id="sym-268664"></a>

## SMessageBusTesterPanel::OnStopTestClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.h, строка 72 · prototype

```
FReply SMessageBusTesterPanel::OnStopTestClicked()
```

Реализация для этой записи пока не установлена.

<a id="sym-268665"></a>

## SMessageBusTesterPanel::OnAddPayloadClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/SMessageBusTesterPanel.h, строка 73 · prototype

```
FReply SMessageBusTesterPanel::OnAddPayloadClicked()
```

Реализация для этой записи пока не установлена.

<a id="sym-268666"></a>

## SAddTestPlanEntryDialog::Construct

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SAddTestPlanEntryDialog.cpp, строка 19 · function

```
void SAddTestPlanEntryDialog::Construct(const FArguments & InArgs)
```

AST · строки 19–94

```
21 Объявляет — const int32 MaxTestPlanBytes = 2 << 29;
22 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(5.0f, 5.0f) .AutoHeight() [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(5.0f, 5.0f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 1, 0, 1)) .FillWidth(1) [ SNew(STextBlock) .Text(LOCTEXT("PayloadSizeLabel", "Payload size :")) ] + SHorizontalBox::Slot() [ SNew(SNumericEntryBox<int32>) .AllowSpin(false) .Value_Lambda([this]() { return TestPlanItem.NumBytes; }) .OnValueChanged(SNumericEntryBox<int32>::FOnValueChanged::CreateLambda([this, MaxTestPlanBytes](int32 NewValue) { TestPlanItem.NumBytes = FMath::Clamp<int32>(NewValue, 16, MaxTestPlanBytes); })) .OnValueCommitted(SNumericEntryBox<int32>::FOnValueCommitted::CreateLambda([this, MaxTestPlanBytes](int32 NewValue, ETextCommit::Type CommitType) { TestPlanItem.NumBytes = FMath::Clamp<int32>(NewValue, 16, MaxTestPlanBytes); })) ] ] + SVerticalBox::Slot() .Padding(5.0f, 5.0f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0, 1, 0, 1)) .FillWidth(1) [ SNew(STextBlock) .Text(LOCTEXT("IntervalLabel", "Interval (s) :")) ] + SHorizontalBox::Slot() [ SNew(SNumericEntryBox<float>) .AllowSpin(false) .Value_Lambda([this]() { return TestPlanItem.IntervalSeconds; }) .OnValueChanged(SNumericEntryBox<float>::FOnValueChanged::CreateLambda([this](float NewValue) { TestPlanItem.IntervalSeconds = FMath::Max(0.0,NewValue); })) .OnValueCommitted(SNumericEntryBox<float>::FOnValueCommitted::CreateLambda([this](float NewValue, ETextCommit::Type CommitType) { TestPlanItem.IntervalSeconds = FMath::Max(0.0,NewValue); })) ] ] ] ] + SVerticalBox::Slot() .Padding(5.0f, 5.0f) .AutoHeight() [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) [ MakeButtonsWidget() ] ] ]
```

<a id="sym-268667"></a>

## SAddTestPlanEntryDialog::Construct::__anon00c1e76e0102

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SAddTestPlanEntryDialog.cpp, строка 51 · function

```
SAddTestPlanEntryDialog::Construct::__anon00c1e76e0102()
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — [this]
51 Возвращает TestPlanItem.NumBytes
```

<a id="sym-268668"></a>

## SAddTestPlanEntryDialog::Construct::__anon00c1e76e0202

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SAddTestPlanEntryDialog.cpp, строка 53 · function

```
SAddTestPlanEntryDialog::Construct::__anon00c1e76e0202(int32 NewValue)
```

Лямбда AST · строки 53–53

```
52 Захват лямбды — [this, MaxTestPlanBytes]
53 Записывает в TestPlanItem.NumBytes значение FMath::Clamp<int32>(NewValue, 16, MaxTestPlanBytes)
```

<a id="sym-268669"></a>

## SAddTestPlanEntryDialog::Construct::__anon00c1e76e0302

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SAddTestPlanEntryDialog.cpp, строка 55 · function

```
SAddTestPlanEntryDialog::Construct::__anon00c1e76e0302(int32 NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 55–55

```
54 Захват лямбды — [this, MaxTestPlanBytes]
55 Записывает в TestPlanItem.NumBytes значение FMath::Clamp<int32>(NewValue, 16, MaxTestPlanBytes)
```

<a id="sym-268670"></a>

## SAddTestPlanEntryDialog::Construct::__anon00c1e76e0402

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SAddTestPlanEntryDialog.cpp, строка 74 · function

```
SAddTestPlanEntryDialog::Construct::__anon00c1e76e0402()
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — [this]
74 Возвращает TestPlanItem.IntervalSeconds
```

<a id="sym-268671"></a>

## SAddTestPlanEntryDialog::Construct::__anon00c1e76e0502

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SAddTestPlanEntryDialog.cpp, строка 75 · function

```
SAddTestPlanEntryDialog::Construct::__anon00c1e76e0502(float NewValue)
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — [this]
75 Записывает в TestPlanItem.IntervalSeconds значение FMath::Max(0.0,NewValue)
```

<a id="sym-268672"></a>

## SAddTestPlanEntryDialog::Construct::__anon00c1e76e0602

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SAddTestPlanEntryDialog.cpp, строка 76 · function

```
SAddTestPlanEntryDialog::Construct::__anon00c1e76e0602(float NewValue, ETextCommit::Type CommitType)
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — [this]
76 Записывает в TestPlanItem.IntervalSeconds значение FMath::Max(0.0,NewValue)
```

<a id="sym-268673"></a>

## SAddTestPlanEntryDialog::OpenDialog

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SAddTestPlanEntryDialog.cpp, строка 96 · function

```
void SAddTestPlanEntryDialog::OpenDialog()
```

AST · строки 96–119

```
98 Объявляет — TSharedPtr<SWindow> PopupWindowPin = AddPointDialogWindow.Pin();
99 Если (PopupWindowPin.IsValid())
101   Вызывает PopupWindowPin->BringToFront()
103 Иначе
105   Записывает в PopupWindowPin значение SNew(SWindow) .HasCloseButton(true) .SupportsMaximize(false) .SupportsMinimize(false) .ClientSize(FVector2D(240, 180))
111   Вызывает FSlateApplication::Get().AddWindow(PopupWindowPin.ToSharedRef())
114 Вызывает PopupWindowPin->SetTitle(LOCTEXT("AddTestPlanEntryDialog", "Add TestPlan item"))
116 Объявляет — TSharedPtr<SAddTestPlanEntryDialog> NewDialogContent = SNew(SAddTestPlanEntryDialog);
117 Вызывает PopupWindowPin->SetContent(NewDialogContent.ToSharedRef())
118 Записывает в AddPointDialogWindow значение PopupWindowPin
```

<a id="sym-268674"></a>

## SAddTestPlanEntryDialog::OnAddEntryClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SAddTestPlanEntryDialog.cpp, строка 121 · function

```
FReply SAddTestPlanEntryDialog::OnAddEntryClicked()
```

AST · строки 121–126

```
123 Вызывает MessageBusTesterHelper::Get().GetMessageBusTester().AddTestPlanItem(TestPlanItem)
124 Вызывает CloseDialog()
125 Возвращает FReply::Handled()
```

<a id="sym-268675"></a>

## SAddTestPlanEntryDialog::OnCancelClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SAddTestPlanEntryDialog.cpp, строка 128 · function

```
FReply SAddTestPlanEntryDialog::OnCancelClicked()
```

AST · строки 128–132

```
130 Вызывает CloseDialog()
131 Возвращает FReply::Handled()
```

<a id="sym-268676"></a>

## SAddTestPlanEntryDialog::MakeButtonsWidget

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SAddTestPlanEntryDialog.cpp, строка 134 · function

```
TSharedRef<SWidget> SAddTestPlanEntryDialog::MakeButtonsWidget()
```

AST · строки 134–153

```
136 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SAddTestPlanEntryDialog::OnAddEntryClicked) .HAlign(HAlign_Center) .Text(LOCTEXT("AddDataPoint", "Add")) ] + SHorizontalBox::Slot() [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SAddTestPlanEntryDialog::OnCancelClicked) .HAlign(HAlign_Center) .Text(LOCTEXT("CancelAddingDataPoint", "Cancel")) ]
```

<a id="sym-268677"></a>

## SAddTestPlanEntryDialog::CloseDialog

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SAddTestPlanEntryDialog.cpp, строка 155 · function

```
void SAddTestPlanEntryDialog::CloseDialog()
```

AST · строки 155–163

```
157 Объявляет — TSharedPtr<SWindow> ExistingWindowPin = AddPointDialogWindow.Pin();
158 Если (ExistingWindowPin.IsValid())
160   Вызывает ExistingWindowPin->RequestDestroyWindow()
161   Записывает в ExistingWindowPin значение nullptr
```

<a id="sym-268678"></a>

## SAddTestPlanEntryDialog::SLATE_BEGIN_ARGS

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SAddTestPlanEntryDialog.h, строка 16 · function

```
SAddTestPlanEntryDialog::SLATE_BEGIN_ARGS(SAddTestPlanEntryDialog)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-268679"></a>

## SAddTestPlanEntryDialog::SLATE_END_ARGS

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SAddTestPlanEntryDialog.h, строка 19 · prototype

```
SAddTestPlanEntryDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-268680"></a>

## SAddTestPlanEntryDialog::OpenDialog

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SAddTestPlanEntryDialog.h, строка 23 · prototype

```
void SAddTestPlanEntryDialog::OpenDialog()
```

[Разбор связанной реализации](symbols-0269.md#sym-268673)

<a id="sym-268681"></a>

## SAddTestPlanEntryDialog::OnAddEntryClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SAddTestPlanEntryDialog.h, строка 28 · prototype

```
FReply SAddTestPlanEntryDialog::OnAddEntryClicked()
```

[Разбор связанной реализации](symbols-0269.md#sym-268674)

Комментарий исходника

```
Called when Add button is clicked
```

<a id="sym-268682"></a>

## SAddTestPlanEntryDialog::OnCancelClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SAddTestPlanEntryDialog.h, строка 31 · prototype

```
FReply SAddTestPlanEntryDialog::OnCancelClicked()
```

[Разбор связанной реализации](symbols-0269.md#sym-268675)

Комментарий исходника

```
Called when Cancel button is clicked
```

<a id="sym-268683"></a>

## SAddTestPlanEntryDialog::MakeButtonsWidget

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SAddTestPlanEntryDialog.h, строка 33 · prototype

```
TSharedRef<SWidget> SAddTestPlanEntryDialog::MakeButtonsWidget()
```

[Разбор связанной реализации](symbols-0269.md#sym-268676)

<a id="sym-268684"></a>

## SAddTestPlanEntryDialog::CloseDialog

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SAddTestPlanEntryDialog.h, строка 36 · prototype

```
void SAddTestPlanEntryDialog::CloseDialog()
```

[Разбор связанной реализации](symbols-0269.md#sym-268677)

Комментарий исходника

```
Closes this dialog
```

<a id="sym-268685"></a>

## SAddTestPlanEntryDialog::AddEntry

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SAddTestPlanEntryDialog.h, строка 38 · prototype

```
void SAddTestPlanEntryDialog::AddEntry() const
```

Реализация для этой записи пока не установлена.

<a id="sym-268686"></a>

## FDiscoveredTesterTableRowData::FDiscoveredTesterTableRowData

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 36 · function

```
FDiscoveredTesterTableRowData::FDiscoveredTesterTableRowData(const FGuid & InIdentifier,const FTesterInstanceDescriptor & InDescriptor,const FMessageAddress & InAddress)
```

AST · строки 36–46

```
38 Инициализирует — : Identifier(InIdentifier) , Descriptor(InDescriptor) , Address(InAddress)
42 Если (INetworkMessagingExtension* NetworkMessagingExtension = FMessageBusTesterEditorModule::GetMessagingStatistics())
44   Записывает в EndpointIdentifier значение NetworkMessagingExtension->GetNodeIdFromAddress(Address)
```

<a id="sym-268687"></a>

## GetMessagingStatistics

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 48 · function

```
INetworkMessagingExtension * GetMessagingStatistics()
```

AST с фрагментами · строки 48–74

```
50 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
51 Если (IsInGameThread())
53   Если (ModularFeatures.IsModularFeatureAvailable(INetworkMessagingExtension::ModularFeatureName))
55     Возвращает &ModularFeatures.GetModularFeature<INetworkMessagingExtension>(INetworkMessagingExtension::ModularFeatureName)
58 Иначе
60   Вызывает ModularFeatures.LockModularFeatureList()
61   Операция — ON_SCOPE_EXIT { ModularFeatures.UnlockModularFeatureList(); }
66   Если (ModularFeatures.IsModularFeatureAvailable(INetworkMessagingExtension::ModularFeatureName))
68     Возвращает &ModularFeatures.GetModularFeature<INetworkMessagingExtension>(INetworkMessagingExtension::ModularFeatureName)
72 Вызывает ensureMsgf(false, TEXT("Feature %s is unavailable"), *INetworkMessagingExtension::ModularFeatureName.ToString())
73 Возвращает nullptr
```

<a id="sym-268688"></a>

## FDiscoveredTesterTableRowData::UpdateCachedValues

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 76 · function

```
void FDiscoveredTesterTableRowData::UpdateCachedValues()
```

AST · строки 76–102

```
78 Объявляет — const TConstArrayView<TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>> DiscoveredTesters = MessageBusTesterHelper::Get().GetMessageBusTester().GetDiscoveredTesters();
79 Объявляет — const FGuid CurrentIdentifier = Identifier;
80 Объявляет — const TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>* LinkedTesterPtr = DiscoveredTesters.FindByPredicate([CurrentIdentifier](const TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>& Other) { return CurrentIdentifier == Other->Identifier; });
81 Если (LinkedTesterPtr)
83   Объявляет — const TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe> LinkedTester = *LinkedTesterPtr;
84   Записывает в CachedTestingState значение LinkedTester->State
85   Записывает в CachedConnectionState значение LinkedTester->ConnectionState
87   Записывает в CachedKeepAliveStatistics значение LinkedTester->KeepAliveStatistics
89 Иначе
91   Записывает в CachedTestingState значение EMessageBusTesterState::Idle
92   Записывает в CachedConnectionState значение EDiscoveredTesterConnectionState::Lost
95 Если (INetworkMessagingExtension* NetworkMessagingExtension = FMessageBusTesterEditorModule::GetMessagingStatistics())
99   Записывает в EndpointIdentifier значение NetworkMessagingExtension->GetNodeIdFromAddress(Address)
100   Записывает в Statistics значение NetworkMessagingExtension->GetLatestNetworkStatistics(EndpointIdentifier)
```

<a id="sym-268689"></a>

## FDiscoveredTesterTableRowData::UpdateCachedValues::__anonaadc96ce0102

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 80 · function

```
FDiscoveredTesterTableRowData::UpdateCachedValues::__anonaadc96ce0102(const TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>& Other)
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [CurrentIdentifier]
80 Возвращает CurrentIdentifier == Other->Identifier
```

<a id="sym-268690"></a>

## FDiscoveredTesterTableRowData::GetNetSummary

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 104 · function

```
FText FDiscoveredTesterTableRowData::GetNetSummary()
```

AST · строки 104–110

```
106 Возвращает FText::Format(LOCTEXT("NetStats", "{0} Snt / {1} Rcv / {2} Ack"), FText::AsNumber(Statistics.PacketsSent), FText::AsNumber(Statistics.PacketsReceived), FText::AsNumber(Statistics.PacketsAcked))
```

<a id="sym-268691"></a>

## SDiscoveredTesterTableRow::Construct

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 115 · function

```
void SDiscoveredTesterTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwerTableView)
```

AST · строки 115–122

```
117 Записывает в Item значение InArgs._Item
118 Вызывает check(Item.IsValid())
120 Объявляет — Super::FArguments Arg;
121 Вызывает Super::Construct(Arg, InOwerTableView)
```

<a id="sym-268692"></a>

## SDiscoveredTesterTableRow::GenerateWidgetForColumn

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 124 · function

```
TSharedRef<SWidget> SDiscoveredTesterTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 124–214

```
126 Если (DiscoveredTesterListView::HeaderIdName_ConnectionState == ColumnName)
128   Возвращает SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(this, &SDiscoveredTesterTableRow::GetConnectionStateGlyphs) .ColorAndOpacity(this, &SDiscoveredTesterTableRow::GetConnectionStateColorAndOpacity)
133 Если (DiscoveredTesterListView::HeaderIdName_TestingState == ColumnName)
135   Возвращает SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(this, &SDiscoveredTesterTableRow::GetTestingStateGlyphs) .ColorAndOpacity(this, &SDiscoveredTesterTableRow::GetTestingStateColorAndOpacity)
140 Если (DiscoveredTesterListView::HeaderIdName_MachineName == ColumnName)
142   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SDiscoveredTesterTableRow::GetMachineName) ]
152 Если (DiscoveredTesterListView::HeaderIdName_TesterName == ColumnName)
154   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SDiscoveredTesterTableRow::GetFriendlyName) ]
164 Если (DiscoveredTesterListView::HeaderIdName_ProcessId == ColumnName)
166   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SDiscoveredTesterTableRow::GetProcessId) ]
176 Если (DiscoveredTesterListView::HeaderIdName_NetStats == ColumnName)
178   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SDiscoveredTesterTableRow::GetNetStats) ]
188 Если (DiscoveredTesterListView::HeaderIdName_ReliableKeepAlive == ColumnName)
190   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SDiscoveredTesterTableRow::GetReliableKeepAliveStats) ]
200 Если (DiscoveredTesterListView::HeaderIdName_UnreliableKeepAlive == ColumnName)
202   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SDiscoveredTesterTableRow::GetUnreliableKeepAliveStats) ]
213 Возвращает SNullWidget::NullWidget
```

<a id="sym-268693"></a>

## SDiscoveredTesterTableRow::GetConnectionStateGlyphs

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 216 · function

```
FText SDiscoveredTesterTableRow::GetConnectionStateGlyphs() const
```

AST · строки 216–219

```
218 Возвращает FEditorFontGlyphs::Circle
```

<a id="sym-268694"></a>

## SDiscoveredTesterTableRow::GetConnectionStateColorAndOpacity

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 221 · function

```
FSlateColor SDiscoveredTesterTableRow::GetConnectionStateColorAndOpacity() const
```

AST · строки 221–235

```
223 Выбор ветви — switch (Item->CachedConnectionState)
225   Ветка EDiscoveredTesterConnectionState::Connected
227     Возвращает FLinearColor::Green
229   Ветка EDiscoveredTesterConnectionState::Lost
230   Ветка default
232     Возвращает FLinearColor::Red
```

<a id="sym-268695"></a>

## SDiscoveredTesterTableRow::GetTestingStateGlyphs

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 237 · function

```
FText SDiscoveredTesterTableRow::GetTestingStateGlyphs() const
```

AST · строки 237–240

```
239 Возвращает FEditorFontGlyphs::Long_Arrow_Down
```

<a id="sym-268696"></a>

## SDiscoveredTesterTableRow::GetTestingStateColorAndOpacity

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 242 · function

```
FSlateColor SDiscoveredTesterTableRow::GetTestingStateColorAndOpacity() const
```

AST · строки 242–256

```
244 Выбор ветви — switch (Item->CachedTestingState)
246   Ветка EMessageBusTesterState::Active
248     Возвращает FLinearColor::Green
250   Ветка EMessageBusTesterState::Idle
251   Ветка default
253     Возвращает FLinearColor::White
```

<a id="sym-268697"></a>

## SDiscoveredTesterTableRow::GetMachineName

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 258 · function

```
FText SDiscoveredTesterTableRow::GetMachineName() const
```

Возвращает результат FText::FromString с аргументами Item->Descriptor.MachineName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает FText::FromString(Item->Descriptor.MachineName)
```

<a id="sym-268698"></a>

## SDiscoveredTesterTableRow::GetProcessId

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 263 · function

```
FText SDiscoveredTesterTableRow::GetProcessId() const
```

Возвращает результат FText::AsNumber с аргументами Item->Descriptor.ProcessId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает FText::AsNumber(Item->Descriptor.ProcessId)
```

<a id="sym-268699"></a>

## SDiscoveredTesterTableRow::GetNetStats

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 268 · function

```
FText SDiscoveredTesterTableRow::GetNetStats() const
```

Возвращает результат Item->GetNetSummary без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает Item->GetNetSummary()
```

<a id="sym-268700"></a>

## SDiscoveredTesterTableRow::GetReliableKeepAliveStats

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 273 · function

```
FText SDiscoveredTesterTableRow::GetReliableKeepAliveStats() const
```

AST · строки 273–280

```
275 Возвращает FText::Format(LOCTEXT("ReliableKeepAliveStats", "{0} [{1} / {2} / {3}]"), FText::AsNumber(Item->CachedKeepAliveStatistics.LastReliableKeepAliveReceptionInterval), FText::AsNumber(Item->CachedKeepAliveStatistics.MinReliableKeepAliveInterval), FText::AsNumber(Item->CachedKeepAliveStatistics.AverageReliableKeepAliveInterval), FText::AsNumber(Item->CachedKeepAliveStatistics.MaxReliableKeepAliveInterval))
```

<a id="sym-268701"></a>

## SDiscoveredTesterTableRow::GetUnreliableKeepAliveStats

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 282 · function

```
FText SDiscoveredTesterTableRow::GetUnreliableKeepAliveStats() const
```

AST · строки 282–289

```
284 Возвращает FText::Format(LOCTEXT("UnreliableKeepAliveStats", "{0} [{1} / {2} / {3}]"), FText::AsNumber(Item->CachedKeepAliveStatistics.LastUnreliableKeepAliveReceptionInterval), FText::AsNumber(Item->CachedKeepAliveStatistics.MinUnreliableKeepAliveInterval), FText::AsNumber(Item->CachedKeepAliveStatistics.AverageUnreliableKeepAliveInterval), FText::AsNumber(Item->CachedKeepAliveStatistics.MaxUnreliableKeepAliveInterval))
```

<a id="sym-268702"></a>

## SDiscoveredTesterTableRow::GetFriendlyName

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 291 · function

```
FText SDiscoveredTesterTableRow::GetFriendlyName() const
```

Возвращает результат FText::FromName с аргументами Item->Descriptor.FriendlyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает FText::FromName(Item->Descriptor.FriendlyName)
```

<a id="sym-268703"></a>

## SDiscoveredTesterListView::HandleSelectionChanged

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 296 · function

```
void SDiscoveredTesterListView::HandleSelectionChanged(FDiscoveredTesterTableRowDataPtr Item,ESelectInfo::Type)
```

AST · строки 296–299

```
298 Вызывает OnSelectionChanged().Broadcast(Item)
```

<a id="sym-268704"></a>

## SDiscoveredTesterListView::Construct

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 304 · function

```
void SDiscoveredTesterListView::Construct(const FArguments & InArgs)
```

AST · строки 304–360

```
306 Вызывает MessageBusTesterHelper::Get().GetMessageBusTester().OnDiscoveredTesterListChanged().AddSP(this, &SDiscoveredTesterListView::OnDiscoveredTesterListChanged)
308 Вызывает Super::Construct ( Super::FArguments() .ListItemsSource(&ListItemsSource) .SelectionMode(ESelectionMode::Single) .OnSelectionChanged(this, &SDiscoveredTesterListView::HandleSelectionChanged) .OnGenerateRow(this, &SDiscoveredTesterListView::OnGenerateRow) .HeaderRow ( SNew(SHeaderRow) .CanSelectGeneratedColumn(true) //To show/hide columns + SHeaderRow::Column(DiscoveredTesterListView::HeaderIdName_ConnectionState) .FixedWidth(30.f) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("HeaderName_ConnectionState", "ConnectionState")) + SHeaderRow::Column(DiscoveredTesterListView::HeaderIdName_TestingState) .FixedWidth(30.f) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .DefaultLabel(LOCTEXT("HeaderName_TestingState", "Testing")) + SHeaderRow::Column(DiscoveredTesterListView::HeaderIdName_MachineName) .FillWidth(.1f) .DefaultLabel(LOCTEXT("HeaderName_MachineName", "Machine")) + SHeaderRow::Column(DiscoveredTesterListView::HeaderIdName_ProcessId) .FillWidth(.1f) .DefaultLabel(LOCTEXT("HeaderName_ProcessId", "Process Id")) + SHeaderRow::Column(DiscoveredTesterListView::HeaderIdName_TesterName) .FillWidth(.15f) .DefaultLabel(LOCTEXT("HeaderName_FriendlyName", "Friendly Name")) .ShouldGenerateWidget(true) //Can't hide this column + SHeaderRow::Column(DiscoveredTesterListView::HeaderIdName_UnreliableKeepAlive) .FillWidth(.2f) .DefaultLabel(LOCTEXT("HeaderName_UnreliableKeepAlive", "Unreliable KeepAlive")) + SHeaderRow::Column(DiscoveredTesterListView::HeaderIdName_ReliableKeepAlive) .FillWidth(.2f) .DefaultLabel(LOCTEXT("HeaderName_ReliableKeepAlive", "Reliable KeepAlive")) + SHeaderRow::Column(DiscoveredTesterListView::HeaderIdName_NetStats) .FillWidth(.2f) .DefaultLabel(LOCTEXT("HeaderName_NetStats", "Net stats")) ) )
359 Вызывает RebuildDiscoveredTesterList()
```

<a id="sym-268705"></a>

## SDiscoveredTesterListView::~SDiscoveredTesterListView

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 362 · function

```
SDiscoveredTesterListView::~SDiscoveredTesterListView()
```

AST · строки 362–368

```
364 Если (MessageBusTesterHelper::IsAvailable())
366   Вызывает MessageBusTesterHelper::Get().GetMessageBusTester().OnDiscoveredTesterListChanged().RemoveAll(this)
```

<a id="sym-268706"></a>

## SDiscoveredTesterListView::Tick

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 370 · function

```
void SDiscoveredTesterListView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 370–393

```
372 Объявляет — bool bForceRefresh = false;
373 Если (bRebuildListRequested)
375   Вызывает RebuildDiscoveredTesterList()
376   Вызывает RebuildList()
377   Записывает в bRebuildListRequested значение false
378   Записывает в bForceRefresh значение true
382 Объявляет — constexpr double RefreshRate = .33;
383 Если (bForceRefresh || (InCurrentTime - LastRefreshTime > RefreshRate))
385   Записывает в LastRefreshTime значение InCurrentTime
386   Перебор — for (FDiscoveredTesterTableRowDataPtr& RowDataPtr : ListItemsSource)
388     Вызывает RowDataPtr->UpdateCachedValues()
392 Вызывает Super::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-268707"></a>

## SDiscoveredTesterListView::OnGenerateRow

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 395 · function

```
TSharedRef<ITableRow> SDiscoveredTesterListView::OnGenerateRow(FDiscoveredTesterTableRowDataPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 395–400

```
397 Объявляет — TSharedRef<SDiscoveredTesterTableRow> Row = SNew(SDiscoveredTesterTableRow, OwnerTable).Item(InItem);
398 Вызывает ListRowWidgets.Add(Row)
399 Возвращает Row
```

<a id="sym-268708"></a>

## SDiscoveredTesterListView::OnDiscoveredTesterListChanged

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 402 · function

```
void SDiscoveredTesterListView::OnDiscoveredTesterListChanged()
```

Выполняет присваивание bRebuildListRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 402–405

```
404 Записывает в bRebuildListRequested значение true
```

<a id="sym-268709"></a>

## SDiscoveredTesterListView::RebuildDiscoveredTesterList

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.cpp, строка 407 · function

```
void SDiscoveredTesterListView::RebuildDiscoveredTesterList()
```

AST · строки 407–424

```
409 Вызывает ListItemsSource.Reset()
411 Объявляет — const TConstArrayView<TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>> DiscoveredTesters = MessageBusTesterHelper::Get().GetMessageBusTester().GetDiscoveredTesters();
412 Перебор — for (const TSharedPtr<FDiscoveredTester, ESPMode::ThreadSafe>& Tester : DiscoveredTesters)
414   Объявляет — TSharedRef<FDiscoveredTesterTableRowData> RowData = MakeShared<FDiscoveredTesterTableRowData>(Tester->Identifier, Tester->Descriptor, Tester->Address);
415   Вызывает ListItemsSource.Add(RowData)
418 Перебор — for (FDiscoveredTesterTableRowDataPtr& TableRowData : ListItemsSource)
420   Вызывает TableRowData->UpdateCachedValues()
423 Вызывает RequestListRefresh()
```

<a id="sym-268710"></a>

## FDiscoveredTesterTableRowData::FDiscoveredTesterTableRowData

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 25 · prototype

```
FDiscoveredTesterTableRowData::FDiscoveredTesterTableRowData(const FGuid & InIdentifier,const FTesterInstanceDescriptor & InDescriptor,const FMessageAddress & InAddress)
```

[Разбор связанной реализации](symbols-0269.md#sym-268686)

<a id="sym-268711"></a>

## FDiscoveredTesterTableRowData::UpdateCachedValues

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 28 · prototype

```
void FDiscoveredTesterTableRowData::UpdateCachedValues()
```

[Разбор связанной реализации](symbols-0269.md#sym-268688)

Комментарий исходника

```
Fetch latest information for the associated data provider
```

<a id="sym-268712"></a>

## FDiscoveredTesterTableRowData::GetNetSummary

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 31 · prototype

```
FText FDiscoveredTesterTableRowData::GetNetSummary()
```

[Разбор связанной реализации](symbols-0269.md#sym-268690)

Комментарий исходника

```
Get a summary of current network statistics.
```

<a id="sym-268713"></a>

## FDiscoveredTesterTableRowData::LatestStats

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 34 · function

```
const FMessageTransportStatistics & FDiscoveredTesterTableRowData::LatestStats()
```

Границы Ctags · строки 34–37

```
36 Возвращает Statistics
```

<a id="sym-268714"></a>

## SDiscoveredTesterTableRow::SLATE_BEGIN_ARGS

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 64 · function

```
SDiscoveredTesterTableRow::SLATE_BEGIN_ARGS(SDiscoveredTesterTableRow)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-268715"></a>

## SDiscoveredTesterTableRow::SLATE_ARGUMENT

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 65 · prototype

```
SDiscoveredTesterTableRow::SLATE_ARGUMENT(FDiscoveredTesterTableRowDataPtr,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-268716"></a>

## SDiscoveredTesterTableRow::GenerateWidgetForColumn

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 73 · prototype

```
TSharedRef<SWidget> SDiscoveredTesterTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0269.md#sym-268692)

Комментарий исходника

```
Handles creation of each columns widget
```

<a id="sym-268717"></a>

## SDiscoveredTesterTableRow::GetConnectionStateGlyphs

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 76 · prototype

```
FText SDiscoveredTesterTableRow::GetConnectionStateGlyphs() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268693)

Комментарий исходника

```
Getters to populate the UI
```

<a id="sym-268718"></a>

## SDiscoveredTesterTableRow::GetConnectionStateColorAndOpacity

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 77 · prototype

```
FSlateColor SDiscoveredTesterTableRow::GetConnectionStateColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268694)

<a id="sym-268719"></a>

## SDiscoveredTesterTableRow::GetTestingStateGlyphs

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 78 · prototype

```
FText SDiscoveredTesterTableRow::GetTestingStateGlyphs() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268695)

<a id="sym-268720"></a>

## SDiscoveredTesterTableRow::GetTestingStateColorAndOpacity

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 79 · prototype

```
FSlateColor SDiscoveredTesterTableRow::GetTestingStateColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268696)

<a id="sym-268721"></a>

## SDiscoveredTesterTableRow::GetMachineName

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 80 · prototype

```
FText SDiscoveredTesterTableRow::GetMachineName() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268697)

<a id="sym-268722"></a>

## SDiscoveredTesterTableRow::GetProcessId

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 81 · prototype

```
FText SDiscoveredTesterTableRow::GetProcessId() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268698)

<a id="sym-268723"></a>

## SDiscoveredTesterTableRow::GetFriendlyName

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 82 · prototype

```
FText SDiscoveredTesterTableRow::GetFriendlyName() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268702)

<a id="sym-268724"></a>

## SDiscoveredTesterTableRow::GetNetStats

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 83 · prototype

```
FText SDiscoveredTesterTableRow::GetNetStats() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268699)

<a id="sym-268725"></a>

## SDiscoveredTesterTableRow::GetReliableKeepAliveStats

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 84 · prototype

```
FText SDiscoveredTesterTableRow::GetReliableKeepAliveStats() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268700)

<a id="sym-268726"></a>

## SDiscoveredTesterTableRow::GetUnreliableKeepAliveStats

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 85 · prototype

```
FText SDiscoveredTesterTableRow::GetUnreliableKeepAliveStats() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268701)

<a id="sym-268727"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 96 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnSelectionChangedNetworkItem,FDiscoveredTesterTableRowDataPtr)
```

Явное объявление · строки 96–96

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChangedNetworkItem,FDiscoveredTesterTableRowDataPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-268728"></a>

## SDiscoveredTesterListView::SLATE_BEGIN_ARGS

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 106 · function

```
SDiscoveredTesterListView::SLATE_BEGIN_ARGS(SDiscoveredTesterListView)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-268729"></a>

## SDiscoveredTesterListView::SLATE_END_ARGS

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 107 · prototype

```
SDiscoveredTesterListView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-268730"></a>

## SDiscoveredTesterListView::~SDiscoveredTesterListView

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 112 · prototype

```
SDiscoveredTesterListView::~SDiscoveredTesterListView()
```

[Разбор связанной реализации](symbols-0269.md#sym-268705)

Комментарий исходника

```
Cleanup ourselves
```

<a id="sym-268731"></a>

## SDiscoveredTesterListView::Tick

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 115 · prototype

```
void SDiscoveredTesterListView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0269.md#sym-268706)

Комментарий исходника

```
Used to refresh cached values shown in UI
```

<a id="sym-268732"></a>

## SDiscoveredTesterListView::OnSelectionChanged

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 120 · function

```
FOnSelectionChangedNetworkItem & SDiscoveredTesterListView::OnSelectionChanged()
```

Границы Ctags · строки 120–123

```
122 Возвращает SelectionChangeEvent
```

<a id="sym-268733"></a>

## SDiscoveredTesterListView::RebuildDiscoveredTesterList

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 126 · prototype

```
void SDiscoveredTesterListView::RebuildDiscoveredTesterList()
```

[Разбор связанной реализации](symbols-0269.md#sym-268709)

Комментарий исходника

```
Rebuild provider list from scratch
```

<a id="sym-268734"></a>

## SDiscoveredTesterListView::OnGenerateRow

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 131 · prototype

```
TSharedRef<ITableRow> SDiscoveredTesterListView::OnGenerateRow(FDiscoveredTesterTableRowDataPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0269.md#sym-268707)

Комментарий исходника

```
Generate a new row for the listview using the Item data
```

<a id="sym-268735"></a>

## SDiscoveredTesterListView::HandleSelectionChanged

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 134 · prototype

```
void SDiscoveredTesterListView::HandleSelectionChanged(FDiscoveredTesterTableRowDataPtr,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0269.md#sym-268703)

Комментарий исходника

```
Handler for when the list view selection changes.
```

<a id="sym-268736"></a>

## SDiscoveredTesterListView::OnDiscoveredTesterListChanged

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SDiscoveredTesterListView.h, строка 136 · prototype

```
void SDiscoveredTesterListView::OnDiscoveredTesterListChanged()
```

[Разбор связанной реализации](symbols-0269.md#sym-268708)

<a id="sym-268737"></a>

## FMessageBusTestPlanTableRowData::FMessageBusTestPlanTableRowData

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.cpp, строка 29 · function

```
FMessageBusTestPlanTableRowData::FMessageBusTestPlanTableRowData(int32 InIndex,int32 InPayloadSizeBytes,double InIntervalSeconds)
```

AST · строки 29–34

```
30 Инициализирует — : EntryIndex(InIndex) , PayloadSizeBytes(InPayloadSizeBytes) , IntervalSeconds(InIntervalSeconds)
33 Пустое тело функции.
```

<a id="sym-268738"></a>

## SMessageBusTestPlanTableRow::Construct

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.cpp, строка 47 · function

```
void SMessageBusTestPlanTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwerTableView)
```

AST · строки 47–54

```
49 Записывает в Item значение InArgs._Item
50 Вызывает check(Item.IsValid())
52 Объявляет — Super::FArguments Arg;
53 Вызывает Super::Construct(Arg, InOwerTableView)
```

<a id="sym-268739"></a>

## SMessageBusTestPlanTableRow::GenerateWidgetForColumn

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.cpp, строка 56 · function

```
TSharedRef<SWidget> SMessageBusTestPlanTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 56–101

```
58 Если (MessageBusTestPlanListView::HeaderIdName_PayloadSize == ColumnName)
60   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SMessageBusTestPlanTableRow::GetPayloadSize) ]
70 Если (MessageBusTestPlanListView::HeaderIdName_Interval == ColumnName)
72   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SMessageBusTestPlanTableRow::GetInterval) ]
82 Если (MessageBusTestPlanListView::HeaderIdName_Remove == ColumnName)
84   Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SMessageBusTestPlanTableRow::OnRemoveEntryClicked) .ToolTipText(LOCTEXT("RemoveTestPlanEntry", "Remove entry from test plan")) .ContentPadding(0.f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.Button_EmptyArray")) .ColorAndOpacity(FSlateColor::UseForeground()) ]
100 Возвращает SNullWidget::NullWidget
```

<a id="sym-268740"></a>

## SMessageBusTestPlanTableRow::OnRemoveEntryClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.cpp, строка 103 · function

```
FReply SMessageBusTestPlanTableRow::OnRemoveEntryClicked()
```

AST · строки 103–107

```
105 Вызывает MessageBusTesterHelper::Get().GetMessageBusTester().RemoveTestPlanItem(Item->EntryIndex)
106 Возвращает FReply::Handled()
```

<a id="sym-268741"></a>

## SMessageBusTestPlanTableRow::GetPayloadSize

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.cpp, строка 109 · function

```
FText SMessageBusTestPlanTableRow::GetPayloadSize() const
```

Возвращает результат FText::AsNumber с аргументами Item->PayloadSizeBytes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает FText::AsNumber(Item->PayloadSizeBytes)
```

<a id="sym-268742"></a>

## SMessageBusTestPlanTableRow::GetInterval

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.cpp, строка 114 · function

```
FText SMessageBusTestPlanTableRow::GetInterval() const
```

Возвращает результат FText::AsNumber с аргументами Item->IntervalSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает FText::AsNumber(Item->IntervalSeconds)
```

<a id="sym-268743"></a>

## SMessageBusTestPlanListView::~SMessageBusTestPlanListView

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.cpp, строка 119 · function

```
SMessageBusTestPlanListView::~SMessageBusTestPlanListView()
```

AST · строки 119–125

```
121 Если (MessageBusTesterHelper::IsAvailable())
123   Вызывает MessageBusTesterHelper::Get().GetMessageBusTester().OnTestPlanChanged().RemoveAll(this)
```

<a id="sym-268744"></a>

## SMessageBusTestPlanListView::Construct

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.cpp, строка 130 · function

```
void SMessageBusTestPlanListView::Construct(const FArguments & InArgs)
```

AST · строки 130–161

```
132 Вызывает MessageBusTesterHelper::Get().GetMessageBusTester().OnTestPlanChanged().AddSP(this, &SMessageBusTestPlanListView::OnMessageBusTestPlanChanged)
134 Вызывает Super::Construct ( Super::FArguments() .ListItemsSource(&ListItemsSource) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SMessageBusTestPlanListView::OnGenerateRow) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(MessageBusTestPlanListView::HeaderIdName_PayloadSize) .FillWidth(.6f) .DefaultLabel(LOCTEXT("HeaderName_Payload", "Size (bytes)")) + SHeaderRow::Column(MessageBusTestPlanListView::HeaderIdName_Interval) .FillWidth(.4f) .DefaultLabel(LOCTEXT("HeaderName_Interval", "Interval (s)")) + SHeaderRow::Column(MessageBusTestPlanListView::HeaderIdName_Remove) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) .ManualWidth(20.f) .DefaultLabel(FText::GetEmpty()) ) )
160 Вызывает RebuildMessageBusTestPlanList()
```

<a id="sym-268745"></a>

## SMessageBusTestPlanListView::Tick

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.cpp, строка 163 · function

```
void SMessageBusTestPlanListView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 163–173

```
165 Если (bRebuildListRequested)
167   Вызывает RebuildMessageBusTestPlanList()
168   Вызывает RebuildList()
169   Записывает в bRebuildListRequested значение false
172 Вызывает Super::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-268746"></a>

## SMessageBusTestPlanListView::OnGenerateRow

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.cpp, строка 175 · function

```
TSharedRef<ITableRow> SMessageBusTestPlanListView::OnGenerateRow(FMessageBusTestPlanTableRowDataPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 175–180

```
177 Объявляет — TSharedRef<SMessageBusTestPlanTableRow> Row = SNew(SMessageBusTestPlanTableRow, OwnerTable) .Item(InItem);
179 Возвращает Row
```

<a id="sym-268747"></a>

## SMessageBusTestPlanListView::OnMessageBusTestPlanChanged

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.cpp, строка 182 · function

```
void SMessageBusTestPlanListView::OnMessageBusTestPlanChanged()
```

Выполняет присваивание bRebuildListRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–185

```
184 Записывает в bRebuildListRequested значение true
```

<a id="sym-268748"></a>

## SMessageBusTestPlanListView::RebuildMessageBusTestPlanList

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.cpp, строка 187 · function

```
void SMessageBusTestPlanListView::RebuildMessageBusTestPlanList()
```

AST · строки 187–199

```
189 Вызывает ListItemsSource.Reset()
191 Объявляет — const FMessageBusTestPlan& MessageBusTestPlan = MessageBusTesterHelper::Get().GetMessageBusTester().GetTestPlan();
192 Цикл — for (int32 Index = 0; Index < MessageBusTestPlan.TestPlanItems.Num(); ++Index)
194   Объявляет — TSharedRef<FMessageBusTestPlanTableRowData> RowData = MakeShared<FMessageBusTestPlanTableRowData>(Index, MessageBusTestPlan.TestPlanItems[Index].NumBytes, MessageBusTestPlan.TestPlanItems[Index].IntervalSeconds);
195   Вызывает ListItemsSource.Add(RowData)
198 Вызывает RequestListRefresh()
```

<a id="sym-268749"></a>

## SMessageBusTestPlanTableRow::SLATE_BEGIN_ARGS

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.h, строка 27 · function

```
SMessageBusTestPlanTableRow::SLATE_BEGIN_ARGS(SMessageBusTestPlanTableRow)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-268750"></a>

## SMessageBusTestPlanTableRow::SLATE_ARGUMENT

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.h, строка 28 · prototype

```
SMessageBusTestPlanTableRow::SLATE_ARGUMENT(FMessageBusTestPlanTableRowDataPtr,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-268751"></a>

## SMessageBusTestPlanTableRow::GenerateWidgetForColumn

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.h, строка 36 · prototype

```
TSharedRef<SWidget> SMessageBusTestPlanTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0269.md#sym-268739)

Комментарий исходника

```
Handles creation of each columns widget
```

<a id="sym-268752"></a>

## SMessageBusTestPlanTableRow::OnRemoveEntryClicked

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.h, строка 38 · prototype

```
FReply SMessageBusTestPlanTableRow::OnRemoveEntryClicked()
```

[Разбор связанной реализации](symbols-0269.md#sym-268740)

<a id="sym-268753"></a>

## SMessageBusTestPlanTableRow::GetPayloadSize

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.h, строка 41 · prototype

```
FText SMessageBusTestPlanTableRow::GetPayloadSize() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268741)

Комментарий исходника

```
Getters to populate the UI
```

<a id="sym-268754"></a>

## SMessageBusTestPlanTableRow::GetInterval

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.h, строка 42 · prototype

```
FText SMessageBusTestPlanTableRow::GetInterval() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268742)

<a id="sym-268755"></a>

## SMessageBusTestPlanListView::~SMessageBusTestPlanListView

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.h, строка 62 · prototype

```
SMessageBusTestPlanListView::~SMessageBusTestPlanListView()
```

[Разбор связанной реализации](symbols-0269.md#sym-268743)

<a id="sym-268756"></a>

## SMessageBusTestPlanListView::SLATE_BEGIN_ARGS

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.h, строка 64 · function

```
SMessageBusTestPlanListView::SLATE_BEGIN_ARGS(SMessageBusTestPlanListView)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-268757"></a>

## SMessageBusTestPlanListView::SLATE_END_ARGS

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.h, строка 65 · prototype

```
SMessageBusTestPlanListView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-268758"></a>

## SMessageBusTestPlanListView::Tick

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.h, строка 70 · prototype

```
void SMessageBusTestPlanListView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0269.md#sym-268745)

Комментарий исходника

```
Used to refresh cached values shown in UI
```

<a id="sym-268759"></a>

## SMessageBusTestPlanListView::OnGenerateRow

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.h, строка 75 · prototype

```
TSharedRef<ITableRow> SMessageBusTestPlanListView::OnGenerateRow(FMessageBusTestPlanTableRowDataPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0269.md#sym-268746)

Комментарий исходника

```
Generate a new row for the listview using the Item data
```

<a id="sym-268760"></a>

## SMessageBusTestPlanListView::OnMessageBusTestPlanChanged

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.h, строка 77 · prototype

```
void SMessageBusTestPlanListView::OnMessageBusTestPlanChanged()
```

[Разбор связанной реализации](symbols-0269.md#sym-268747)

<a id="sym-268761"></a>

## SMessageBusTestPlanListView::RebuildMessageBusTestPlanList

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Private/Widgets/SMessageBusTestPlanListView.h, строка 80 · prototype

```
void SMessageBusTestPlanListView::RebuildMessageBusTestPlanList()
```

[Разбор связанной реализации](symbols-0269.md#sym-268748)

Комментарий исходника

```
Rebuild list from scratch
```

<a id="sym-268762"></a>

## IMessageBusTesterEditorModule::DisplayMessageBusTester

Plugins/Experimental/MessageBusTester/Source/MessageBusTesterEditor/Public/IMessageBusTesterEditorModule.h, строка 10 · prototype

```
void IMessageBusTesterEditorModule::DisplayMessageBusTester()
```

Явное объявление · строки 10–10

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268763"></a>

## FMetaHumanCalibrationDiagnosticsCommands::FMetaHumanCalibrationDiagnosticsCommands

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/MetaHumanCalibrationDiagnosticsCommands.h, строка 18 · function

```
FMetaHumanCalibrationDiagnosticsCommands::FMetaHumanCalibrationDiagnosticsCommands()
```

AST · строки 18–25

```
19 Инициализирует — : TCommands<FMetaHumanCalibrationDiagnosticsCommands>( "MetaHumanCalibrationDiagnostics", NSLOCTEXT("Contexts", "MetaHumanCalibrationDiagnostics", "MetaHuman Calibration Diagnostics"), NAME_None, FAppStyle::GetAppStyleSetName() )
24 Пустое тело функции.
```

<a id="sym-268764"></a>

## FMetaHumanCalibrationDiagnosticsCommands::RegisterCommands

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/MetaHumanCalibrationDiagnosticsCommands.h, строка 30 · function

```
void FMetaHumanCalibrationDiagnosticsCommands::RegisterCommands()
```

AST · строки 30–37

```
32 Вызывает UI_COMMAND(SelectAreaOfInterest, "Select Area of Interest", "Selects area of interest for a view", EUserInterfaceActionType::Button, FInputChord())
33 Вызывает UI_COMMAND(ResetView, "Reset View", "Resets the view to default", EUserInterfaceActionType::Button, FInputChord(EKeys::F))
34 Вызывает UI_COMMAND(TogglePoints, "Detected Points", "Shows/hides the detected points overlay", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::P))
35 Вызывает UI_COMMAND(TogglePerBlockErrors, "Per Block Errors", "Shows/hides the errors within a block. The image is split in 4x6 blocks.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::E))
36 Вызывает UI_COMMAND(ToggleAreaOfInterest, "Area of Interest", "Shows/hides the current area of interest.", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-268765"></a>

## FMetaHumanCalibrationDiagnosticsModule::StartupModule

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/MetaHumanCalibrationDiagnosticsModule.cpp, строка 32 · function

```
void FMetaHumanCalibrationDiagnosticsModule::StartupModule()
```

AST · строки 32–66

```
34 Вызывает RegisterTabSpawner()
36 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UFootageCaptureData::StaticClass());
37 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
38 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { const TAttribute<FText> Label = LOCTEXT("CalibrationDiagnostics", "Calibration Diagnostics"); const TAttribute<FText> ToolTip = LOCTEXT("CalibrationDiagnostics_Tooltip", "Calibration diagnostics for the stereo footage"); const FSlateIcon Icon(FMetaHumanCalibrationStyle::Get().GetStyleSetName(), "MetaHumanCalibration.Diagnostics.Icon"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext); UFootageCaptureData* FootageCaptureData = Context->LoadFirstSelectedObject<UFootageCaptureData>(); if (FootageCaptureData) { TSharedPtr<SDockTab> DockTab = FGlobalTabmanager::Get()->TryInvokeTab(TabName); if (DockTab) { DockTab->SetContent( SNew(SCalibrationDiagnosticsWindow, DockTab->GetParentWindow(), DockTab.ToSharedRef()) .FootageCaptureData(FootageCaptureData)); } } }); InSection.AddMenuEntry("DiagnosticsFootageCaptureDataCalibration", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-268766"></a>

## FMetaHumanCalibrationDiagnosticsModule::StartupModule::__anon08fadbe10102

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/MetaHumanCalibrationDiagnosticsModule.cpp, строка 39 · function

```
FMetaHumanCalibrationDiagnosticsModule::StartupModule::__anon08fadbe10102(FToolMenuSection& InSection)
```

Лямбда AST · строки 39–65

```
38 Захват лямбды — [this]
40 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
42   Объявляет — const TAttribute<FText> Label = LOCTEXT("CalibrationDiagnostics", "Calibration Diagnostics");
43   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("CalibrationDiagnostics_Tooltip", "Calibration diagnostics for the stereo footage");
44   Объявляет — const FSlateIcon Icon(FMetaHumanCalibrationStyle::Get().GetStyleSetName(), "MetaHumanCalibration.Diagnostics.Icon");
46   Объявляет — FToolUIAction UIAction;
47   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext); UFootageCaptureData* FootageCaptureData = Context->LoadFirstSelectedObject<UFootageCaptureData>(); if (FootageCaptureData) { TSharedPtr<SDockTab> DockTab = FGlobalTabmanager::Get()->TryInvokeTab(TabName); if (DockTab) { DockTab->SetContent( SNew(SCalibrationDiagnosticsWindow, DockTab->GetParentWindow(), DockTab.ToSharedRef()) .FootageCaptureData(FootageCaptureData)); } } })
63   Вызывает InSection.AddMenuEntry("DiagnosticsFootageCaptureDataCalibration", Label, ToolTip, Icon, UIAction)
```

<a id="sym-268767"></a>

## FMetaHumanCalibrationDiagnosticsModule::StartupModule::__anon08fadbe10102::__anon08fadbe10202

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/MetaHumanCalibrationDiagnosticsModule.cpp, строка 48 · function

```
FMetaHumanCalibrationDiagnosticsModule::StartupModule::__anon08fadbe10102::__anon08fadbe10202(const FToolMenuContext& InContext)
```

Лямбда AST · строки 48–62

```
47 Захват лямбды — [this]
49 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
51 Объявляет — UFootageCaptureData* FootageCaptureData = Context->LoadFirstSelectedObject<UFootageCaptureData>();
52 Если (FootageCaptureData)
54   Объявляет — TSharedPtr<SDockTab> DockTab = FGlobalTabmanager::Get()->TryInvokeTab(TabName);
55   Если (DockTab)
57     Вызывает DockTab->SetContent( SNew(SCalibrationDiagnosticsWindow, DockTab->GetParentWindow(), DockTab.ToSharedRef()) .FootageCaptureData(FootageCaptureData))
```

<a id="sym-268768"></a>

## FMetaHumanCalibrationDiagnosticsModule::ShutdownModule

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/MetaHumanCalibrationDiagnosticsModule.cpp, строка 68 · function

```
void FMetaHumanCalibrationDiagnosticsModule::ShutdownModule()
```

AST · строки 68–71

```
70 Вызывает FGlobalTabmanager::Get()->UnregisterTabSpawner(TabName)
```

<a id="sym-268769"></a>

## FMetaHumanCalibrationDiagnosticsModule::RegisterTabSpawner

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/MetaHumanCalibrationDiagnosticsModule.cpp, строка 75 · function

```
void FMetaHumanCalibrationDiagnosticsModule::RegisterTabSpawner()
```

AST · строки 75–92

```
77 Объявляет — auto SpawnMainTab = [this](const FSpawnTabArgs& Args) -> TSharedRef<SDockTab> { const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("MainTabTitle", "Calibration Diagnostics")) .TabRole(ETabRole::MajorTab) .OnTabClosed_Raw(this, &FMetaHumanCalibrationDiagnosticsModule::OnClose); return DockTab; };
87 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(TabName, FOnSpawnTab::CreateLambda(MoveTemp(SpawnMainTab))) .SetDisplayName(LOCTEXT("MainTabTitle", "Calibration Diagnostics")) .SetTooltipText(LOCTEXT("CalibrationDiagnosticsToolTip", "Provides calibration diagnostics on the performance footage")) .SetAutoGenerateMenuEntry(false) .SetMenuType(ETabSpawnerMenuType::Hidden)
```

<a id="sym-268770"></a>

## FMetaHumanCalibrationDiagnosticsModule::RegisterTabSpawner::__anon08fadbe10302

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/MetaHumanCalibrationDiagnosticsModule.cpp, строка 78 · function

```
TSharedRef<SDockTab> FMetaHumanCalibrationDiagnosticsModule::RegisterTabSpawner::__anon08fadbe10302(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 78–85

```
77 Захват лямбды — [this]
79 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("MainTabTitle", "Calibration Diagnostics")) .TabRole(ETabRole::MajorTab) .OnTabClosed_Raw(this, &FMetaHumanCalibrationDiagnosticsModule::OnClose);
84 Возвращает DockTab
```

<a id="sym-268771"></a>

## FMetaHumanCalibrationDiagnosticsModule::OnClose

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/MetaHumanCalibrationDiagnosticsModule.cpp, строка 94 · function

```
void FMetaHumanCalibrationDiagnosticsModule::OnClose(TSharedRef<SDockTab> InClosingTab)
```

AST · строки 94–103

```
96 Объявляет — TSharedPtr<SCalibrationDiagnosticsWindow> Window = StaticCastSharedPtr<SCalibrationDiagnosticsWindow>(InClosingTab->GetContent().ToSharedPtr());
99 Если (Window)
101   Вызывает Window->OnClose()
```

<a id="sym-268772"></a>

## UE::MetaHuman::SplitCalibrationArrayToViews

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Selectors/CalibrationArraySplitter.cpp, строка 11 · function

```
TArray<TArrayView<UCameraCalibration * const>> UE::MetaHuman::SplitCalibrationArrayToViews(const TArray<UCameraCalibration * > & SourceArray,int32 InNumberOfChunks)
```

AST · строки 11–35

```
13 Объявляет — TArray<TArrayView<UCameraCalibration* const>> Views;
14 Объявляет — int32 TotalNum = SourceArray.Num();
15 Если (SourceArray.IsEmpty())
17   Возвращает Views
20 Объявляет — int32 ActualNumberOfChunks = FMath::Min(InNumberOfChunks, TotalNum);
22 Объявляет — int32 StandardBatchSize = TotalNum / ActualNumberOfChunks;
23 Объявляет — int32 Remainder = TotalNum % ActualNumberOfChunks;
24 Объявляет — int32 StartIndex = 0;
26 Цикл — for (int32 Index = 0; Index < ActualNumberOfChunks; ++Index)
28   Объявляет — int32 SizeForThisBatch = StandardBatchSize + (Index < Remainder ? 1 : 0);
30   Вызывает Views.Add(TArrayView<UCameraCalibration* const>(SourceArray.GetData() + StartIndex, SizeForThisBatch))
31   Обновляет StartIndex операцией += с SizeForThisBatch
34 Возвращает Views
```

<a id="sym-268773"></a>

## UE::MetaHuman::SplitCalibrationArrayToViews

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Selectors/CalibrationArraySplitter.h, строка 18 · prototype

```
TArray<TArrayView<UCameraCalibration * const>> UE::MetaHuman::SplitCalibrationArrayToViews(const TArray<UCameraCalibration * > & SourceArray,int32 InNumberOfChunks)
```

[Разбор связанной реализации](symbols-0269.md#sym-268772)

Комментарий исходника

```
Splits a calibration array into roughly-equal contiguous views.
The first (SourceArray.Num() % InNumberOfChunks) views get one extra element.
InNumberOfChunks is clamped to SourceArray.Num().
```

<a id="sym-268774"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Selectors/MetaHumanDiagnosticsBasedSelector.cpp, строка 25 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogDiagnosticsBasedCalibrationSelector,Log,All)
```

Границы Ctags с фрагментами · строки 25–215

```
29 Объявляет — TArray<UCameraCalibration*> OrderedCameraCalibrations;
31 Если (!InCaptureData)
33   Вызывает UE_LOGF(LogDiagnosticsBasedCalibrationSelector, Error, "Footage Capture Data isn't provided")
34   Возвращает OrderedCameraCalibrations
37 Если (InCaptureData->ImageSequences.Num() < 2)
39   Вызывает UE_LOGF(LogDiagnosticsBasedCalibrationSelector, Error, "Diagnostics based selector requires 2 image sequences in the Footage Capture Data [%ls], but found %d", *InCaptureData->GetName(), InCaptureData->ImageSequences.Num())
42   Возвращает OrderedCameraCalibrations
45 Если (!InCaptureData->ImageSequences[0] || !InCaptureData->ImageSequences[1])
47   Вызывает UE_LOGF(LogDiagnosticsBasedCalibrationSelector, Error, "Image sequences can't be null in the Footage Capture Data [%ls]", *InCaptureData->GetName())
48   Возвращает OrderedCameraCalibrations
51 Объявляет — const UMetaHumanDiagnosticsBasedSelectorSettings* LocalSettings = GetSettings<UMetaHumanDiagnosticsBasedSelectorSettings>();
52 Если (!LocalSettings || !LocalSettings->FrameProvider)
54   Вызывает UE_LOGF(LogDiagnosticsBasedCalibrationSelector, Error, "Diagnostics based selector requires a valid settings object")
55   Возвращает OrderedCameraCalibrations
58 Объявляет — const TArray<int32>& SelectedFrames = LocalSettings->FrameProvider->GetSelectedFrames();
60 Если (SelectedFrames.IsEmpty())
62   Вызывает UE_LOGF(LogDiagnosticsBasedCalibrationSelector, Error, "Diagnostics based selector requires frame selection to run the diagnostics on")
63   Возвращает OrderedCameraCalibrations
66 Объявляет — FScopedSlowTask SlowTask(InCameraCalibrations.Num() * SelectedFrames.Num(), NSLOCTEXT("MetaHumanDiagnosticsBasedSelector", "MetaHumanDiagnosticsBasedSelector_Dialog", "Running calibration selection..."));
67 Вызывает SlowTask.MakeDialog(true)
69 Операция — using FOrderedArray = TArray<TPair<double, UCameraCalibration*>>;
72 Объявляет — UE::CaptureManager::TMonitor<FOrderedArray> ProtectedOrderedMap;
73 Объявляет — UE::CaptureManager::FStopRequester StopRequest;
74 Объявляет — std::atomic_int Progress = 0;
76 Объявляет — int32 NumWorkers = FTaskGraphInterface::Get().GetNumWorkerThreads();
78 Объявляет — const int32 NumberOfThreads = NumWorkers < MaxNumberOfThreads ? NumWorkers : MaxNumberOfThreads;
80 Объявляет — TArray<TArrayView<UCameraCalibration* const>> SplitArray = UE::MetaHuman::SplitCalibrationArrayToViews(InCameraCalibrations, NumberOfThreads);
82 Объявляет — TArray<UE::Tasks::FTask> RunningTasks;
83 Вызывает RunningTasks.Reserve(SplitArray.Num())
85 Перебор — for (TArrayView<UCameraCalibration* const> Chunk : SplitArray)
87   Объявляет — auto Task = [Chunk, InCaptureData, SelectedFrames, &ProtectedOrderedMap, StopToken = StopRequest.CreateToken(), &Progress]() { if (StopToken.IsStopRequested()) { return; } for (UCameraCalibration* CameraCalibration : Chunk) { TStrongObjectPtr<UMetaHumanCalibrationDiagnosticsOptions> DiagnosticsOptions(NewObject<UMetaHumanCalibrationDiagnosticsOptions>()); DiagnosticsOptions->CameraCalibration = CameraCalibration; TStrongObjectPtr<UMetaHumanRobustFeatureMatcher> RobustFeatureMatcher(NewObject<UMetaHumanRobustFeatureMatcher>()); RobustFeatureMatcher->Init(InCaptureData, DiagnosticsOptions.Get()); static const FVector2D GridSize(8.0, 8.0); FMetaHumanCalibrationErrorCalculator Calculator(GridSize, RobustFeatureMatcher->GetCameraNames(), RobustFeatureMatcher->GetImageSizes()); TArray<int32> SuccessfullyDetectedFrames; for (int32 FrameNumber : SelectedFrames) { if (StopToken.IsStopRequested()) { return; } bool bSuccess = RobustFeatureMatcher->DetectFeatures(FrameNumber); if (bSuccess) { FDetectedFeatures DetectedFeatures = RobustFeatureMatcher->GetFeatures(FrameNumber); Calculator.Update(DetectedFeatures); SuccessfullyDetectedFrames.Add(FrameNumber); } ++Progress; } // Ignore calibrations for which we failed to detect features if (SuccessfullyDetectedFrames.IsEmpty()) { UE_LOGF(LogDiagnosticsBasedCalibrationSelector, Error, "Ignoring calibration asset [%ls] due to failure to detect features on the Footage Capture Data [%ls]", *CameraCalibration->GetName(), *InCaptureData->GetName()); continue; } FMetaHumanCalibrationErrorAnalysis Analysis(Calculator, SuccessfullyDetectedFrames); TMap<FString, FCameraCalibrationScore> CalibrationScores = Analysis.Analyze(); TArray<FCameraCalibrationScore> Scores; CalibrationScores.GenerateValueArray(Scores); double TotalScore = 0.0; for (const FCameraCalibrationScore& Score : Scores) { TotalScore += Score.MeanTotalScore; } TotalScore /= Scores.Num(); ProtectedOrderedMap->Add({ TotalScore, CameraCalibration }); RobustFeatureMatcher->MarkAsGarbage(); DiagnosticsOptions->MarkAsGarbage(); } };
156   Вызывает RunningTasks.Add(UE::Tasks::Launch(UE_SOURCE_LOCATION, MoveTemp(Task), UE::Tasks::ETaskPriority::BackgroundNormal))
159 Объявляет — UE::Tasks::FTask WaiterTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [] {}, RunningTasks, UE::Tasks::ETaskPriority::BackgroundNormal);
162 Цикл с условием — while (!WaiterTask.IsCompleted())
164   Если (SlowTask.ShouldCancel())
166     Вызывает StopRequest.RequestStop()
167     Вызывает WaiterTask.Wait()
168     Выходит из ближайшего цикла или switch — break;
171   Объявляет — int32 CurrentProgress = Progress.exchange(0);
172   Вызывает SlowTask.EnterProgressFrame(CurrentProgress)
175   Вызывает FPlatformProcess::SleepNoStats(0.05f)
178 Вызывает RunningTasks.Reset()
181 Вызывает SlowTask.EnterProgressFrame(Progress.load())
183 Если (StopRequest.IsStopRequested())
185   Возвращает OrderedCameraCalibrations
188 Объявляет — FOrderedArray OrderedMap = ProtectedOrderedMap.Claim();
190 Если (!OrderedMap.IsEmpty())
192   Вызывает OrderedMap.Sort([](const TPair<double, UCameraCalibration*>& InLeft, const TPair<double, UCameraCalibration*>& InRight) { return TGreater<double>()(InLeft.Key, InRight.Key); })
197   Вызывает Algo::Transform(OrderedMap, OrderedCameraCalibrations, [](const TPair<double, UCameraCalibration*>& InElem) { return InElem.Value; })
202   Объявляет — FOrderedArray::TConstIterator Iterator = OrderedMap.CreateConstIterator();
203   Вызывает UE_LOGF(LogDiagnosticsBasedCalibrationSelector, Display, "Selected camera calibration [%ls] for Footage Capture Data [%ls] based on best feature-matching diagnostic score (%lf)", *Iterator->Value->GetName(), *InCaptureData->GetName(), Iterator->Key)
209 Иначе
211   Вызывает UE_LOGF(LogDiagnosticsBasedCalibrationSelector, Error, "Failed to find calibration assets for Footage Capture Data [%ls]", *InCaptureData->GetName())
214 Возвращает OrderedCameraCalibrations
```

<a id="sym-268775"></a>

## DEFINE_LOG_CATEGORY_STATIC::__anon118bd0160102

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Selectors/MetaHumanDiagnosticsBasedSelector.cpp, строка 88 · function

```
DEFINE_LOG_CATEGORY_STATIC::__anon118bd0160102()
```

Лямбда AST · строки 88–154

```
87 Захват лямбды — [Chunk, InCaptureData, SelectedFrames, &ProtectedOrderedMap, StopToken = StopRequest.CreateToken(), &Progress]
89 Если (StopToken.IsStopRequested())
91   Завершает вызов без значения
94 Перебор — for (UCameraCalibration* CameraCalibration : Chunk)
96   Объявляет — TStrongObjectPtr<UMetaHumanCalibrationDiagnosticsOptions> DiagnosticsOptions(NewObject<UMetaHumanCalibrationDiagnosticsOptions>());
97   Записывает в DiagnosticsOptions->CameraCalibration значение CameraCalibration
99   Объявляет — TStrongObjectPtr<UMetaHumanRobustFeatureMatcher> RobustFeatureMatcher(NewObject<UMetaHumanRobustFeatureMatcher>());
100   Вызывает RobustFeatureMatcher->Init(InCaptureData, DiagnosticsOptions.Get())
102   Объявляет — static const FVector2D GridSize(8.0, 8.0);
103   Объявляет — FMetaHumanCalibrationErrorCalculator Calculator(GridSize, RobustFeatureMatcher->GetCameraNames(), RobustFeatureMatcher->GetImageSizes());
105   Объявляет — TArray<int32> SuccessfullyDetectedFrames;
107   Перебор — for (int32 FrameNumber : SelectedFrames)
109     Если (StopToken.IsStopRequested())
111       Завершает вызов без значения
114     Объявляет — bool bSuccess = RobustFeatureMatcher->DetectFeatures(FrameNumber);
115     Если (bSuccess)
117       Объявляет — FDetectedFeatures DetectedFeatures = RobustFeatureMatcher->GetFeatures(FrameNumber);
120       Вызывает Calculator.Update(DetectedFeatures)
122       Вызывает SuccessfullyDetectedFrames.Add(FrameNumber)
125     Операция — ++Progress
129   Если (SuccessfullyDetectedFrames.IsEmpty())
131     Вызывает UE_LOGF(LogDiagnosticsBasedCalibrationSelector, Error, "Ignoring calibration asset [%ls] due to failure to detect features on the Footage Capture Data [%ls]", *CameraCalibration->GetName(), *InCaptureData->GetName())
132     Переходит к следующей итерации — continue;
135   Объявляет — FMetaHumanCalibrationErrorAnalysis Analysis(Calculator, SuccessfullyDetectedFrames);
136   Объявляет — TMap<FString, FCameraCalibrationScore> CalibrationScores = Analysis.Analyze();
138   Объявляет — TArray<FCameraCalibrationScore> Scores;
139   Вызывает CalibrationScores.GenerateValueArray(Scores)
141   Объявляет — double TotalScore = 0.0;
142   Перебор — for (const FCameraCalibrationScore& Score : Scores)
144     Обновляет TotalScore операцией += с Score.MeanTotalScore
147   Обновляет TotalScore операцией /= с Scores.Num()
149   Вызывает ProtectedOrderedMap->Add({ TotalScore, CameraCalibration })
151   Вызывает RobustFeatureMatcher->MarkAsGarbage()
152   Вызывает DiagnosticsOptions->MarkAsGarbage()
```

<a id="sym-268776"></a>

## DEFINE_LOG_CATEGORY_STATIC::__anon118bd0160202

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Selectors/MetaHumanDiagnosticsBasedSelector.cpp, строка 160 · function

```
DEFINE_LOG_CATEGORY_STATIC::__anon118bd0160202
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — []
160 Пустое тело функции.
```

<a id="sym-268777"></a>

## DEFINE_LOG_CATEGORY_STATIC::__anon118bd0160302

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Selectors/MetaHumanDiagnosticsBasedSelector.cpp, строка 193 · function

```
DEFINE_LOG_CATEGORY_STATIC::__anon118bd0160302(const TPair<double, UCameraCalibration*>& InLeft, const TPair<double, UCameraCalibration*>& InRight)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — []
194 Возвращает TGreater<double>()(InLeft.Key, InRight.Key)
```

<a id="sym-268778"></a>

## DEFINE_LOG_CATEGORY_STATIC::__anon118bd0160402

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Selectors/MetaHumanDiagnosticsBasedSelector.cpp, строка 198 · function

```
DEFINE_LOG_CATEGORY_STATIC::__anon118bd0160402(const TPair<double, UCameraCalibration*>& InElem)
```

Лямбда AST · строки 198–200

```
197 Захват лямбды — []
199 Возвращает InElem.Value
```

<a id="sym-268779"></a>

## UMetaHumanDiagnosticsBasedSelector::GetSettingsClass_Implementation

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Selectors/MetaHumanDiagnosticsBasedSelector.cpp, строка 217 · function

```
TSubclassOf<UMetaHumanCalibrationSelectorSettings> UMetaHumanDiagnosticsBasedSelector::GetSettingsClass_Implementation() const
```

Возвращает результат UMetaHumanDiagnosticsBasedSelectorSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает UMetaHumanDiagnosticsBasedSelectorSettings::StaticClass()
```

<a id="sym-268780"></a>

## UE::MetaHuman::Private::DiagnosticsBasedSelectorTestUtils::CreateFootageCaptureData

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Tests/TestDiagnosticsBasedSelector.cpp, строка 23 · function

```
UFootageCaptureData * UE::MetaHuman::Private::DiagnosticsBasedSelectorTestUtils::CreateFootageCaptureData()
```

AST · строки 23–34

```
25 Объявляет — UFootageCaptureData* CaptureData = NewObject<UFootageCaptureData>();
27 Объявляет — UImgMediaSource* ImageSequence0 = NewObject<UImgMediaSource>(CaptureData);
28 Объявляет — UImgMediaSource* ImageSequence1 = NewObject<UImgMediaSource>(CaptureData);
30 Вызывает CaptureData->ImageSequences.Add(ImageSequence0)
31 Вызывает CaptureData->ImageSequences.Add(ImageSequence1)
33 Возвращает CaptureData
```

<a id="sym-268781"></a>

## UE::MetaHuman::Private::DiagnosticsBasedSelectorTestUtils::CreateSelectorWithSettings

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Tests/TestDiagnosticsBasedSelector.cpp, строка 39 · function

```
UMetaHumanDiagnosticsBasedSelector * UE::MetaHuman::Private::DiagnosticsBasedSelectorTestUtils::CreateSelectorWithSettings(const TArray<int32> & InSelectedFrames)
```

AST · строки 39–52

```
41 Объявляет — UMetaHumanDiagnosticsBasedSelector* Selector = NewObject<UMetaHumanDiagnosticsBasedSelector>();
43 Объявляет — UMetaHumanDiagnosticsBasedSelectorSettings* Settings = NewObject<UMetaHumanDiagnosticsBasedSelectorSettings>();
45 Объявляет — UMetaHumanManualFrameProvider* FrameProvider = NewObject<UMetaHumanManualFrameProvider>();
46 Записывает в FrameProvider->SelectedFrames значение InSelectedFrames
47 Записывает в Settings->FrameProvider значение FrameProvider
49 Вызывает Selector->SetSettings(Settings)
51 Возвращает Selector
```

<a id="sym-268782"></a>

## UE::MetaHuman::Private::DiagnosticsBasedSelectorTestUtils::RunSelectorWithoutSettings

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Tests/TestDiagnosticsBasedSelector.cpp, строка 57 · function

```
TArray<UCameraCalibration * > UE::MetaHuman::Private::DiagnosticsBasedSelectorTestUtils::RunSelectorWithoutSettings(UFootageCaptureData * InCaptureData,const TArray<UCameraCalibration * > & InCalibrations)
```

AST · строки 57–61

```
59 Объявляет — UMetaHumanDiagnosticsBasedSelector* Selector = NewObject<UMetaHumanDiagnosticsBasedSelector>();
60 Возвращает Selector->OrderCalibrations(InCaptureData, InCalibrations)
```

<a id="sym-268783"></a>

## UE::MetaHuman::Private::DiagnosticsBasedSelectorTestUtils::RunSelector

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Tests/TestDiagnosticsBasedSelector.cpp, строка 66 · function

```
TArray<UCameraCalibration * > UE::MetaHuman::Private::DiagnosticsBasedSelectorTestUtils::RunSelector(UFootageCaptureData * InCaptureData,const TArray<UCameraCalibration * > & InCalibrations,const TArray<int32> & InSelectedFrames)
```

AST · строки 66–70

```
68 Объявляет — UMetaHumanDiagnosticsBasedSelector* Selector = CreateSelectorWithSettings(InSelectedFrames);
69 Возвращает Selector->OrderCalibrations(InCaptureData, InCalibrations)
```

<a id="sym-268784"></a>

## UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_SplitEven::RunTest

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Tests/TestDiagnosticsBasedSelector.cpp, строка 83 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDiagnosticsBasedSelectorTest_SplitEven,"MetaHuman.Calibration.DiagnosticsBasedSelector.SplitArrayToViews.EvenSplit",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_SplitEven::RunTest(const FString & InParameters)
```

AST · строки 83–103

```
85 Объявляет — TArray<UCameraCalibration*> Source;
86 Цикл — for (int32 i = 0; i < 6; ++i)
88   Вызывает Source.Add(NewObject<UCameraCalibration>())
91 Объявляет — TArray<TArrayView<UCameraCalibration* const>> Views = UE::MetaHuman::SplitCalibrationArrayToViews(Source, 3);
93 Вызывает UTEST_EQUAL("Three views created", Views.Num(), 3)
94 Вызывает UTEST_EQUAL("View 0 has 2 elements", Views[0].Num(), 2)
95 Вызывает UTEST_EQUAL("View 1 has 2 elements", Views[1].Num(), 2)
96 Вызывает UTEST_EQUAL("View 2 has 2 elements", Views[2].Num(), 2)
99 Вызывает UTEST_EQUAL("View 0 starts at element 0", Views[0][0], Source[0])
100 Вызывает UTEST_EQUAL("View 1 starts at element 2", Views[1][0], Source[2])
101 Вызывает UTEST_EQUAL("View 2 starts at element 4", Views[2][0], Source[4])
102 Возвращает true
```

<a id="sym-268785"></a>

## UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_SplitUneven::RunTest

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Tests/TestDiagnosticsBasedSelector.cpp, строка 110 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDiagnosticsBasedSelectorTest_SplitUneven,"MetaHuman.Calibration.DiagnosticsBasedSelector.SplitArrayToViews.UnevenSplit",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_SplitUneven::RunTest(const FString & InParameters)
```

AST · строки 110–130

```
112 Объявляет — TArray<UCameraCalibration*> Source;
113 Цикл — for (int32 i = 0; i < 7; ++i)
115   Вызывает Source.Add(NewObject<UCameraCalibration>())
118 Объявляет — TArray<TArrayView<UCameraCalibration* const>> Views = UE::MetaHuman::SplitCalibrationArrayToViews(Source, 3);
120 Вызывает UTEST_EQUAL("Three views created", Views.Num(), 3)
122 Вызывает UTEST_EQUAL("View 0 has 3 elements (gets remainder)", Views[0].Num(), 3)
123 Вызывает UTEST_EQUAL("View 1 has 2 elements", Views[1].Num(), 2)
124 Вызывает UTEST_EQUAL("View 2 has 2 elements", Views[2].Num(), 2)
127 Объявляет — int32 TotalElements = Views[0].Num() + Views[1].Num() + Views[2].Num();
128 Вызывает UTEST_EQUAL("All elements accounted for", TotalElements, 7)
129 Возвращает true
```

<a id="sym-268786"></a>

## UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_SplitMoreChunksThanElements::RunTest

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Tests/TestDiagnosticsBasedSelector.cpp, строка 137 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDiagnosticsBasedSelectorTest_SplitMoreChunksThanElements,"MetaHuman.Calibration.DiagnosticsBasedSelector.SplitArrayToViews.MoreChunksThanElements",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_SplitMoreChunksThanElements::RunTest(const FString & InParameters)
```

AST · строки 137–150

```
139 Объявляет — TArray<UCameraCalibration*> Source;
140 Вызывает Source.Add(NewObject<UCameraCalibration>())
141 Вызывает Source.Add(NewObject<UCameraCalibration>())
143 Объявляет — TArray<TArrayView<UCameraCalibration* const>> Views = UE::MetaHuman::SplitCalibrationArrayToViews(Source, 5);
146 Вызывает UTEST_EQUAL("Two views created (clamped)", Views.Num(), 2)
147 Вызывает UTEST_EQUAL("View 0 has 1 element", Views[0].Num(), 1)
148 Вызывает UTEST_EQUAL("View 1 has 1 element", Views[1].Num(), 1)
149 Возвращает true
```

<a id="sym-268787"></a>

## UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_SplitSingleElement::RunTest

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Tests/TestDiagnosticsBasedSelector.cpp, строка 157 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDiagnosticsBasedSelectorTest_SplitSingleElement,"MetaHuman.Calibration.DiagnosticsBasedSelector.SplitArrayToViews.SingleElement",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_SplitSingleElement::RunTest(const FString & InParameters)
```

AST · строки 157–168

```
159 Объявляет — TArray<UCameraCalibration*> Source;
160 Вызывает Source.Add(NewObject<UCameraCalibration>())
162 Объявляет — TArray<TArrayView<UCameraCalibration* const>> Views = UE::MetaHuman::SplitCalibrationArrayToViews(Source, 3);
164 Вызывает UTEST_EQUAL("One view created", Views.Num(), 1)
165 Вызывает UTEST_EQUAL("View 0 has 1 element", Views[0].Num(), 1)
166 Вызывает UTEST_EQUAL("View 0 contains the source element", Views[0][0], Source[0])
167 Возвращает true
```

<a id="sym-268788"></a>

## UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_SplitSingleChunk::RunTest

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Tests/TestDiagnosticsBasedSelector.cpp, строка 175 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDiagnosticsBasedSelectorTest_SplitSingleChunk,"MetaHuman.Calibration.DiagnosticsBasedSelector.SplitArrayToViews.SingleChunk",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_SplitSingleChunk::RunTest(const FString & InParameters)
```

AST · строки 175–188

```
177 Объявляет — TArray<UCameraCalibration*> Source;
178 Цикл — for (int32 i = 0; i < 5; ++i)
180   Вызывает Source.Add(NewObject<UCameraCalibration>())
183 Объявляет — TArray<TArrayView<UCameraCalibration* const>> Views = UE::MetaHuman::SplitCalibrationArrayToViews(Source, 1);
185 Вызывает UTEST_EQUAL("One view created", Views.Num(), 1)
186 Вызывает UTEST_EQUAL("View 0 has all 5 elements", Views[0].Num(), 5)
187 Возвращает true
```

<a id="sym-268789"></a>

## UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_NullCaptureData::RunTest

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Tests/TestDiagnosticsBasedSelector.cpp, строка 199 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDiagnosticsBasedSelectorTest_NullCaptureData,"MetaHuman.Calibration.DiagnosticsBasedSelector.NullCaptureData",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_NullCaptureData::RunTest(const FString & InParameters)
```

AST · строки 199–207

```
201 Записывает в bSuppressLogs значение true
203 Объявляет — TArray<UCameraCalibration*> Calibrations;
204 Объявляет — TArray<UCameraCalibration*> Result = DiagnosticsBasedSelectorTestUtils::RunSelector(nullptr, Calibrations, { 0, 1, 2 });
205 Вызывает UTEST_TRUE("Result is empty when CaptureData is null", Result.IsEmpty())
206 Возвращает true
```

<a id="sym-268790"></a>

## UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_EmptyImageSequences::RunTest

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Tests/TestDiagnosticsBasedSelector.cpp, строка 214 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDiagnosticsBasedSelectorTest_EmptyImageSequences,"MetaHuman.Calibration.DiagnosticsBasedSelector.EmptyImageSequences",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_EmptyImageSequences::RunTest(const FString & InParameters)
```

AST · строки 214–224

```
216 Записывает в bSuppressLogs значение true
218 Объявляет — UFootageCaptureData* CaptureData = NewObject<UFootageCaptureData>();
220 Объявляет — TArray<UCameraCalibration*> Calibrations;
221 Объявляет — TArray<UCameraCalibration*> Result = DiagnosticsBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations, { 0, 1, 2 });
222 Вызывает UTEST_TRUE("Result is empty when ImageSequences is empty", Result.IsEmpty())
223 Возвращает true
```

<a id="sym-268791"></a>

## UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_SingleImageSequence::RunTest

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Tests/TestDiagnosticsBasedSelector.cpp, строка 231 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDiagnosticsBasedSelectorTest_SingleImageSequence,"MetaHuman.Calibration.DiagnosticsBasedSelector.SingleImageSequence",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_SingleImageSequence::RunTest(const FString & InParameters)
```

AST · строки 231–242

```
233 Записывает в bSuppressLogs значение true
235 Объявляет — UFootageCaptureData* CaptureData = NewObject<UFootageCaptureData>();
236 Вызывает CaptureData->ImageSequences.Add(NewObject<UImgMediaSource>(CaptureData))
238 Объявляет — TArray<UCameraCalibration*> Calibrations;
239 Объявляет — TArray<UCameraCalibration*> Result = DiagnosticsBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations, { 0, 1, 2 });
240 Вызывает UTEST_TRUE("Result is empty when only one ImageSequence is provided", Result.IsEmpty())
241 Возвращает true
```

<a id="sym-268792"></a>

## UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_NullFirstImageSequence::RunTest

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Tests/TestDiagnosticsBasedSelector.cpp, строка 249 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDiagnosticsBasedSelectorTest_NullFirstImageSequence,"MetaHuman.Calibration.DiagnosticsBasedSelector.NullFirstImageSequence",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_NullFirstImageSequence::RunTest(const FString & InParameters)
```

AST · строки 249–261

```
251 Записывает в bSuppressLogs значение true
253 Объявляет — UFootageCaptureData* CaptureData = NewObject<UFootageCaptureData>();
254 Вызывает CaptureData->ImageSequences.Add(nullptr)
255 Вызывает CaptureData->ImageSequences.Add(NewObject<UImgMediaSource>(CaptureData))
257 Объявляет — TArray<UCameraCalibration*> Calibrations;
258 Объявляет — TArray<UCameraCalibration*> Result = DiagnosticsBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations, { 0, 1, 2 });
259 Вызывает UTEST_TRUE("Result is empty when first ImageSequence is null", Result.IsEmpty())
260 Возвращает true
```

<a id="sym-268793"></a>

## UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_NullSecondImageSequence::RunTest

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Tests/TestDiagnosticsBasedSelector.cpp, строка 268 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDiagnosticsBasedSelectorTest_NullSecondImageSequence,"MetaHuman.Calibration.DiagnosticsBasedSelector.NullSecondImageSequence",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_NullSecondImageSequence::RunTest(const FString & InParameters)
```

AST · строки 268–280

```
270 Записывает в bSuppressLogs значение true
272 Объявляет — UFootageCaptureData* CaptureData = NewObject<UFootageCaptureData>();
273 Вызывает CaptureData->ImageSequences.Add(NewObject<UImgMediaSource>(CaptureData))
274 Вызывает CaptureData->ImageSequences.Add(nullptr)
276 Объявляет — TArray<UCameraCalibration*> Calibrations;
277 Объявляет — TArray<UCameraCalibration*> Result = DiagnosticsBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations, { 0, 1, 2 });
278 Вызывает UTEST_TRUE("Result is empty when second ImageSequence is null", Result.IsEmpty())
279 Возвращает true
```

<a id="sym-268794"></a>

## UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_NullSettings::RunTest

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Tests/TestDiagnosticsBasedSelector.cpp, строка 287 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDiagnosticsBasedSelectorTest_NullSettings,"MetaHuman.Calibration.DiagnosticsBasedSelector.NullSettings",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_NullSettings::RunTest(const FString & InParameters)
```

AST · строки 287–297

```
289 Записывает в bSuppressLogs значение true
291 Объявляет — UFootageCaptureData* CaptureData = DiagnosticsBasedSelectorTestUtils::CreateFootageCaptureData();
293 Объявляет — TArray<UCameraCalibration*> Calibrations;
294 Объявляет — TArray<UCameraCalibration*> Result = DiagnosticsBasedSelectorTestUtils::RunSelectorWithoutSettings(CaptureData, Calibrations);
295 Вызывает UTEST_TRUE("Result is empty when settings are not set", Result.IsEmpty())
296 Возвращает true
```

<a id="sym-268795"></a>

## UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_NullFrameProvider::RunTest

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Tests/TestDiagnosticsBasedSelector.cpp, строка 304 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDiagnosticsBasedSelectorTest_NullFrameProvider,"MetaHuman.Calibration.DiagnosticsBasedSelector.NullFrameProvider",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_NullFrameProvider::RunTest(const FString & InParameters)
```

AST · строки 304–319

```
306 Записывает в bSuppressLogs значение true
308 Объявляет — UFootageCaptureData* CaptureData = DiagnosticsBasedSelectorTestUtils::CreateFootageCaptureData();
310 Объявляет — UMetaHumanDiagnosticsBasedSelector* Selector = NewObject<UMetaHumanDiagnosticsBasedSelector>();
311 Объявляет — UMetaHumanDiagnosticsBasedSelectorSettings* Settings = NewObject<UMetaHumanDiagnosticsBasedSelectorSettings>();
313 Вызывает Selector->SetSettings(Settings)
315 Объявляет — TArray<UCameraCalibration*> Calibrations;
316 Объявляет — TArray<UCameraCalibration*> Result = Selector->OrderCalibrations(CaptureData, Calibrations);
317 Вызывает UTEST_TRUE("Result is empty when FrameProvider is null", Result.IsEmpty())
318 Возвращает true
```

<a id="sym-268796"></a>

## UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_EmptySelectedFrames::RunTest

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Tests/TestDiagnosticsBasedSelector.cpp, строка 326 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDiagnosticsBasedSelectorTest_EmptySelectedFrames,"MetaHuman.Calibration.DiagnosticsBasedSelector.EmptySelectedFrames",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_EmptySelectedFrames::RunTest(const FString & InParameters)
```

AST · строки 326–336

```
328 Записывает в bSuppressLogs значение true
330 Объявляет — UFootageCaptureData* CaptureData = DiagnosticsBasedSelectorTestUtils::CreateFootageCaptureData();
332 Объявляет — TArray<UCameraCalibration*> Calibrations;
333 Объявляет — TArray<UCameraCalibration*> Result = DiagnosticsBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations, {});
334 Вызывает UTEST_TRUE("Result is empty when SelectedFrames is empty", Result.IsEmpty())
335 Возвращает true
```

<a id="sym-268797"></a>

## UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_ManualFrameProviderReturnsFrames::RunTest

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Tests/TestDiagnosticsBasedSelector.cpp, строка 347 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDiagnosticsBasedSelectorTest_ManualFrameProviderReturnsFrames,"MetaHuman.Calibration.DiagnosticsBasedSelector.ManualFrameProvider.ReturnsSetFrames",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_ManualFrameProviderReturnsFrames::RunTest(const FString & InParameters)
```

AST · строки 347–360

```
349 Объявляет — UMetaHumanManualFrameProvider* Provider = NewObject<UMetaHumanManualFrameProvider>();
350 Записывает в Provider->SelectedFrames значение { 5, 10, 15, 20 }
352 Объявляет — TArray<int32> Result = Provider->GetSelectedFrames();
354 Вызывает UTEST_EQUAL("Returns correct number of frames", Result.Num(), 4)
355 Вызывает UTEST_EQUAL("Frame 0 is 5", Result[0], 5)
356 Вызывает UTEST_EQUAL("Frame 1 is 10", Result[1], 10)
357 Вызывает UTEST_EQUAL("Frame 2 is 15", Result[2], 15)
358 Вызывает UTEST_EQUAL("Frame 3 is 20", Result[3], 20)
359 Возвращает true
```

<a id="sym-268798"></a>

## UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_ManualFrameProviderEmptyByDefault::RunTest

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Tests/TestDiagnosticsBasedSelector.cpp, строка 367 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDiagnosticsBasedSelectorTest_ManualFrameProviderEmptyByDefault,"MetaHuman.Calibration.DiagnosticsBasedSelector.ManualFrameProvider.EmptyByDefault",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_ManualFrameProviderEmptyByDefault::RunTest(const FString & InParameters)
```

AST · строки 367–375

```
369 Объявляет — UMetaHumanManualFrameProvider* Provider = NewObject<UMetaHumanManualFrameProvider>();
371 Объявляет — TArray<int32> Result = Provider->GetSelectedFrames();
373 Вызывает UTEST_TRUE("Default-constructed provider returns empty frames", Result.IsEmpty())
374 Возвращает true
```

<a id="sym-268799"></a>

## UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_GetSettingsClass::RunTest

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Tests/TestDiagnosticsBasedSelector.cpp, строка 386 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FDiagnosticsBasedSelectorTest_GetSettingsClass,"MetaHuman.Calibration.DiagnosticsBasedSelector.GetSettingsClass",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FDiagnosticsBasedSelectorTest_GetSettingsClass::RunTest(const FString & InParameters)
```

AST · строки 386–394

```
388 Объявляет — UMetaHumanDiagnosticsBasedSelector* Selector = NewObject<UMetaHumanDiagnosticsBasedSelector>();
389 Объявляет — TSubclassOf<UMetaHumanCalibrationSelectorSettings> SettingsClass = Selector->GetSettingsClass();
391 Вызывает UTEST_TRUE("Settings class is not null", SettingsClass != nullptr)
392 Вызывает UTEST_EQUAL("Settings class is UMetaHumanDiagnosticsBasedSelectorSettings", SettingsClass.Get(), UMetaHumanDiagnosticsBasedSelectorSettings::StaticClass())
393 Возвращает true
```

<a id="sym-268800"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMetaHumanRobustFeatureMatcher,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-268801"></a>

## Private::GetCalibrationForView

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.cpp, строка 25 · function

```
TOptional<FCameraCalibration> Private::GetCalibrationForView(const TArray<FCameraCalibration> & InCameraCalibrations,TObjectPtr<UImgMediaSource> InView,int32 InViewIndex)
```

AST · строки 25–59

```
29 Вызывает check(InView)
31 Объявляет — UPackage* Package = InView->GetPackage();
32 Вызывает check(Package)
34 Объявляет — FMetaData& MetaData = Package->GetMetaData();
36 Объявляет — FName CameraIdTag = GET_MEMBER_NAME_CHECKED(UCaptureMetadata, CameraId);
37 Если (MetaData.HasValue(InView, CameraIdTag))
39   Объявляет — FString CameraId = MetaData.GetValue(InView, CameraIdTag);
41   Объявляет — const FCameraCalibration* Found = InCameraCalibrations.FindByPredicate([CameraId](const FCameraCalibration& InCameraCalibration) { return InCameraCalibration.CameraId == CameraId; });
47   Если (Found)
49     Возвращает *Found
53 Если (InCameraCalibrations.IsValidIndex(InViewIndex))
55   Возвращает InCameraCalibrations[InViewIndex]
58 Возвращает {}
```

<a id="sym-268802"></a>

## Private::GetCalibrationForView::__anon88fd283f0102

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.cpp, строка 43 · function

```
Private::GetCalibrationForView::__anon88fd283f0102(const FCameraCalibration& InCameraCalibration)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — [CameraId]
44 Возвращает InCameraCalibration.CameraId == CameraId
```

<a id="sym-268803"></a>

## FDetectedFeatures::IsValid

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.cpp, строка 63 · function

```
bool FDetectedFeatures::IsValid() const
```

AST · строки 63–71

```
65 Если (FrameIndex == INDEX_NONE || Points3d.IsEmpty() || CameraPoints.IsEmpty() || Points3dReprojected.IsEmpty())
67   Возвращает false
70 Возвращает true
```

<a id="sym-268804"></a>

## UMetaHumanRobustFeatureMatcher::UMetaHumanRobustFeatureMatcher

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.cpp, строка 73 · function

```
UMetaHumanRobustFeatureMatcher::UMetaHumanRobustFeatureMatcher()
```

AST · строки 73–76

```
74 Инициализирует — : FeatureMatcher(MakeShared<UE::Wrappers::FMetaHumanRobustFeatureMatcher>())
75 Пустое тело функции.
```

<a id="sym-268805"></a>

## UMetaHumanRobustFeatureMatcher::Init

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.cpp, строка 78 · function

```
bool UMetaHumanRobustFeatureMatcher::Init(UFootageCaptureData * InCaptureData,UMetaHumanCalibrationDiagnosticsOptions * InOptions)
```

AST · строки 78–161

```
80 Если (!InOptions->CameraCalibration)
82   Вызывает UE_LOGF(LogMetaHumanRobustFeatureMatcher, Error, "Missing Camera Calibration asset")
83   Возвращает false
86 Если (InCaptureData->ImageSequences.Num() < 2)
88   Вызывает UE_LOGF(LogMetaHumanRobustFeatureMatcher, Error, "Feature matching process expects two cameras but found %d", InCaptureData->ImageSequences.Num())
89   Возвращает false
92 Если (!(IsValid(InCaptureData->ImageSequences[0]) && IsValid(InCaptureData->ImageSequences[1])))
94   Вызывает UE_LOGF(LogMetaHumanRobustFeatureMatcher, Error, "Image sequences are invalid")
95   Возвращает false
98 Объявляет — TArray<FCameraCalibration> Calibrations;
99 Объявляет — TArray<TPair<FString, FString>> StereoReconstructionPairs;
100 Вызывает InOptions->CameraCalibration->ConvertToTrackerNodeCameraModels(Calibrations, StereoReconstructionPairs)
102 Объявляет — TOptional<FMetaHumanCalibrationFrameResolver> ResolverOpt = FMetaHumanCalibrationFrameResolver::CreateFromCaptureData(InCaptureData);
103 Вызывает check(ResolverOpt.IsSet())
105 Объявляет — FMetaHumanCalibrationFrameResolver Resolver = MoveTemp(ResolverOpt.GetValue());
106 Если (!Resolver.HasFrames())
108   Вызывает UE_LOGF(LogMetaHumanRobustFeatureMatcher, Error, "No matching frames found.")
109   Возвращает false
113 Объявляет — static constexpr int32 ExpectedNumberOfCameras = 2;
114 Объявляет — TArray<FCameraCalibration> MatchedCalibrations;
115 Вызывает MatchedCalibrations.Reserve(ExpectedNumberOfCameras)
117 Цикл — for (int32 Index = 0; Index < ExpectedNumberOfCameras; ++Index)
119   Объявляет — UImgMediaSource* View = InCaptureData->ImageSequences[Index];
121   Объявляет — FString CameraId = UE::MetaHuman::Image::GetCameraId(View);
123   Объявляет — TArray<FString>& ImagePath = StereoPairImagePaths.Add(CameraId);
124   Вызывает Resolver.GetFramePathsForCameraIndex(Index, ImagePath)
126   Объявляет — TOptional<FCameraCalibration> CameraCalibrationOpt = Private::GetCalibrationForView(Calibrations, View, Index);
128   Если (CameraCalibrationOpt.IsSet())
130     Объявляет — FCameraCalibration CameraCalibration = MoveTemp(CameraCalibrationOpt.GetValue());
131     Вызывает StereoPairImageSizes.Add(CameraId, FIntVector2(CameraCalibration.ImageSize.X, CameraCalibration.ImageSize.Y))
133     Вызывает MatchedCalibrations.Add(MoveTemp(CameraCalibration))
135   Иначе
137     Вызывает UE_LOGF(LogMetaHumanRobustFeatureMatcher, Error, "Could not determine calibration for the camera %ls.", *View->GetName())
138     Возвращает false
142 Если (MatchedCalibrations.Num() < ExpectedNumberOfCameras)
144   Вызывает UE_LOGF(LogMetaHumanRobustFeatureMatcher, Error, "Feature matching process expects 2 cameras with calibration but found %d", MatchedCalibrations.Num())
145   Возвращает false
148 Объявляет — bool bSuccess = FeatureMatcher->Init(MatchedCalibrations, InOptions->FeatureMatchErrorThreshold, InOptions->RatioThreshold);
149 Если (!bSuccess)
151   Вызывает UE_LOGF(LogMetaHumanRobustFeatureMatcher, Error, "Failed to initialize the feature matching process.")
152   Возвращает false
153 Операция — ;
155 Перебор — for (const FCameraCalibration& CameraCalibration : MatchedCalibrations)
157   Вызывает FeatureMatcher->AddCamera(CameraCalibration.CameraId, CameraCalibration.ImageSize.X, CameraCalibration.ImageSize.Y)
160 Возвращает true
```

<a id="sym-268806"></a>

## UMetaHumanRobustFeatureMatcher::DetectFeatures

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.cpp, строка 163 · function

```
bool UMetaHumanRobustFeatureMatcher::DetectFeatures(int64 InFrame)
```

AST · строки 163–199

```
165 Если (StereoPairImagePaths.IsEmpty())
167   Вызывает UE_LOGF(LogMetaHumanRobustFeatureMatcher, Error, "Feature matcher isn't initialized")
168   Возвращает false
171 Объявляет — TArray<TArray64<uint8>> ArrayImageData;
172 Перебор — for (const TPair<FString, TArray<FString>>& CameraFrames : StereoPairImagePaths)
174   Объявляет — const TArray<FString>& CameraFramePaths = CameraFrames.Value;
175   Если (!CameraFrames.Value.IsValidIndex(InFrame))
177     Вызывает UE_LOGF(LogMetaHumanRobustFeatureMatcher, Error, "Camera %ls doesn't contain the frame %lld.", *CameraFrames.Key, InFrame)
178     Возвращает false
181   Объявляет — TArray64<uint8> CameraImage = UE::MetaHuman::Image::GetGrayscaleImageData(CameraFramePaths[InFrame]);
183   Если (CameraImage.IsEmpty())
185     Вызывает UE_LOGF(LogMetaHumanRobustFeatureMatcher, Error, "Image %lld for camera %ls couldn't be read.", InFrame, *CameraFrames.Key)
186     Возвращает false
189   Вызывает ArrayImageData.Add(CameraImage)
192 Объявляет — TArray<const unsigned char*> ImageData;
193 Перебор — for (const TArray64<uint8>& ArrayImage : ArrayImageData)
195   Вызывает ImageData.Add(ArrayImage.GetData())
198 Возвращает FeatureMatcher->DetectFeatures(InFrame, ImageData)
```

<a id="sym-268807"></a>

## UMetaHumanRobustFeatureMatcher::GetFeatures

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.cpp, строка 201 · function

```
FDetectedFeatures UMetaHumanRobustFeatureMatcher::GetFeatures(int64 InFrame)
```

AST · строки 201–232

```
203 Объявляет — TArray<FVector> OutPoints3d;
204 Объявляет — TArray<TArray<FVector2D>> OutCameraPoints;
205 Объявляет — TArray<TArray<FVector2D>> OutPoints3dReprojected;
207 Объявляет — FDetectedFeatures DetectedFeatures;
208 Объявляет — bool bSuccess = FeatureMatcher->GetFeatures(InFrame, OutPoints3d, OutCameraPoints, OutPoints3dReprojected);
209 Если (!bSuccess)
211   Возвращает DetectedFeatures
214 Записывает в DetectedFeatures.FrameIndex значение InFrame
215 Записывает в DetectedFeatures.Points3d значение MoveTemp(OutPoints3d)
217 Вызывает Algo::Transform(OutCameraPoints, DetectedFeatures.CameraPoints, [](const TArray<FVector2D>& InElem) { FCameraPoints CameraPoints; CameraPoints.Points = InElem; return CameraPoints; })
224 Вызывает Algo::Transform(OutPoints3dReprojected, DetectedFeatures.Points3dReprojected, [](const TArray<FVector2D>& InElem) { FCameraPoints CameraPoints; CameraPoints.Points = InElem; return CameraPoints; })
231 Возвращает DetectedFeatures
```

<a id="sym-268808"></a>

## UMetaHumanRobustFeatureMatcher::GetFeatures::__anon88fd283f0202

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.cpp, строка 218 · function

```
UMetaHumanRobustFeatureMatcher::GetFeatures::__anon88fd283f0202(const TArray<FVector2D>& InElem)
```

Лямбда AST · строки 218–222

```
217 Захват лямбды — []
219 Объявляет — FCameraPoints CameraPoints;
220 Записывает в CameraPoints.Points значение InElem
221 Возвращает CameraPoints
```

<a id="sym-268809"></a>

## UMetaHumanRobustFeatureMatcher::GetFeatures::__anon88fd283f0302

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.cpp, строка 225 · function

```
UMetaHumanRobustFeatureMatcher::GetFeatures::__anon88fd283f0302(const TArray<FVector2D>& InElem)
```

Лямбда AST · строки 225–229

```
224 Захват лямбды — []
226 Объявляет — FCameraPoints CameraPoints;
227 Записывает в CameraPoints.Points значение InElem
228 Возвращает CameraPoints
```

<a id="sym-268810"></a>

## UMetaHumanRobustFeatureMatcher::GetImagePaths

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.cpp, строка 234 · function

```
TArray<FString> UMetaHumanRobustFeatureMatcher::GetImagePaths(const FString & InCameraName)
```

AST · строки 234–242

```
236 Если (TArray<FString>* Found = StereoPairImagePaths.Find(InCameraName))
238   Возвращает *Found
241 Возвращает TArray<FString>()
```

<a id="sym-268811"></a>

## UMetaHumanRobustFeatureMatcher::GetCameraNames

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.cpp, строка 244 · function

```
TArray<FString> UMetaHumanRobustFeatureMatcher::GetCameraNames() const
```

AST · строки 244–250

```
246 Объявляет — TArray<FString> CameraNames;
247 Вызывает StereoPairImagePaths.GenerateKeyArray(CameraNames)
249 Возвращает CameraNames
```

<a id="sym-268812"></a>

## UMetaHumanRobustFeatureMatcher::GetImageSizes

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.cpp, строка 252 · function

```
TArray<FIntVector2> UMetaHumanRobustFeatureMatcher::GetImageSizes() const
```

AST · строки 252–267

```
254 Объявляет — TArray<FIntVector2> ImageSizes;
256 Объявляет — TArray<FString> CameraNames = GetCameraNames();
257 Перебор — for (const FString& CameraName : CameraNames)
259   Объявляет — const FIntVector2* Found = StereoPairImageSizes.Find(CameraName);
260   Если (ensure(Found))
262     Вызывает ImageSizes.Add(*Found)
266 Возвращает ImageSizes
```

<a id="sym-268813"></a>

## FDetectedFeatures::IsValid

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.h, строка 39 · prototype

```
bool FDetectedFeatures::IsValid() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268803)

<a id="sym-268814"></a>

## UMetaHumanRobustFeatureMatcher::UMetaHumanRobustFeatureMatcher

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.h, строка 48 · prototype

```
UMetaHumanRobustFeatureMatcher::UMetaHumanRobustFeatureMatcher()
```

[Разбор связанной реализации](symbols-0269.md#sym-268804)

<a id="sym-268815"></a>

## UMetaHumanRobustFeatureMatcher::Init

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.h, строка 51 · prototype

```
bool UMetaHumanRobustFeatureMatcher::Init(UFootageCaptureData * InCaptureData,UMetaHumanCalibrationDiagnosticsOptions * InOptions)
```

[Разбор связанной реализации](symbols-0269.md#sym-268805)

<a id="sym-268816"></a>

## UMetaHumanRobustFeatureMatcher::DetectFeatures

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.h, строка 54 · prototype

```
bool UMetaHumanRobustFeatureMatcher::DetectFeatures(int64 InFrame)
```

[Разбор связанной реализации](symbols-0269.md#sym-268806)

<a id="sym-268817"></a>

## UMetaHumanRobustFeatureMatcher::GetFeatures

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.h, строка 57 · prototype

```
FDetectedFeatures UMetaHumanRobustFeatureMatcher::GetFeatures(int64 InFrame)
```

[Разбор связанной реализации](symbols-0269.md#sym-268807)

<a id="sym-268818"></a>

## UMetaHumanRobustFeatureMatcher::GetImagePaths

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.h, строка 60 · prototype

```
TArray<FString> UMetaHumanRobustFeatureMatcher::GetImagePaths(const FString & InCameraName)
```

[Разбор связанной реализации](symbols-0269.md#sym-268810)

<a id="sym-268819"></a>

## UMetaHumanRobustFeatureMatcher::GetCameraNames

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.h, строка 63 · prototype

```
TArray<FString> UMetaHumanRobustFeatureMatcher::GetCameraNames() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268811)

<a id="sym-268820"></a>

## UMetaHumanRobustFeatureMatcher::GetImageSizes

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/UMetaHumanRobustFeatureMatcher.h, строка 66 · prototype

```
TArray<FIntVector2> UMetaHumanRobustFeatureMatcher::GetImageSizes() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268812)

<a id="sym-268821"></a>

## UE::MetaHuman::Private::CalculatePercentageFromValueOfDiag

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorAnalysis.cpp, строка 31 · function

```
double UE::MetaHuman::Private::CalculatePercentageFromValueOfDiag(double InDiag,double InValue)
```

AST · строки 31–34

```
33 Возвращает InValue / InDiag
```

<a id="sym-268822"></a>

## UE::MetaHuman::Private::MapToInterval

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorAnalysis.cpp, строка 36 · function

```
double UE::MetaHuman::Private::MapToInterval(double InValue,double InGood,double InBad)
```

AST · строки 36–42

```
38 Объявляет — double Score = (InValue - InGood) / (InBad - InGood);
39 Записывает в Score значение FMath::Clamp(Score, 0.0, 1.0)
41 Возвращает 1.0 - Score
```

<a id="sym-268823"></a>

## UE::MetaHuman::Private::CreateNormalizedSettings

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorAnalysis.cpp, строка 44 · function

```
FCalibrationScoringSettings UE::MetaHuman::Private::CreateNormalizedSettings(double InDiag)
```

AST · строки 44–55

```
46 Объявляет — FCalibrationScoringSettings Settings;
47 Записывает в Settings.MedianGood значение CalculatePercentageFromValueOfDiag(InDiag, 1.0)
48 Записывает в Settings.MedianBad значение CalculatePercentageFromValueOfDiag(InDiag, 3.5)
49 Записывает в Settings.P90Good значение CalculatePercentageFromValueOfDiag(InDiag, 1.4)
50 Записывает в Settings.P90Bad значение CalculatePercentageFromValueOfDiag(InDiag, 4.0)
51 Записывает в Settings.RMSGood значение CalculatePercentageFromValueOfDiag(InDiag, 1.2)
52 Записывает в Settings.RMSBad значение CalculatePercentageFromValueOfDiag(InDiag, 3.7)
54 Возвращает Settings
```

<a id="sym-268824"></a>

## FMetaHumanCalibrationErrorAnalysis::FMetaHumanCalibrationErrorAnalysis

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorAnalysis.cpp, строка 58 · function

```
FMetaHumanCalibrationErrorAnalysis::FMetaHumanCalibrationErrorAnalysis(const FMetaHumanCalibrationErrorCalculator & InCalculator,const TArray<int32> & InFrames)
```

AST · строки 58–66

```
60 Инициализирует — : Calculator(InCalculator) , Frames(InFrames)
63 Вызывает Frames.Sort()
65 Вызывает check(Calculator.ContainsErrors())
```

<a id="sym-268825"></a>

## FMetaHumanCalibrationErrorAnalysis::Analyze

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorAnalysis.cpp, строка 68 · function

```
TMap<FString,FCameraCalibrationScore> FMetaHumanCalibrationErrorAnalysis::Analyze() const
```

AST · строки 68–177

```
70 Объявляет — using namespace UE::MetaHuman::Private;
72 Объявляет — TArray<FString> CameraNames = Calculator.GetCameraNames();
73 Объявляет — TArray<FBox2D> AreaOfInterest = Calculator.GetAreaOfInterest();
74 Объявляет — TArray<FIntVector2> ImageSizes = Calculator.GetImageSizes();
76 Объявляет — TMap<FString, FCameraCalibrationScore> Score;
78 Цикл — for (int32 CameraIndex = 0; CameraIndex < CameraNames.Num(); ++CameraIndex)
80   Объявляет — const FString& CameraName = CameraNames[CameraIndex];
82   Объявляет — double ImageDiagonal = FVector2D(ImageSizes[CameraIndex]).Length();
84   Объявляет — FCalibrationScoringSettings ScoringSettings = CreateNormalizedSettings(ImageDiagonal);
87   Объявляет — double ImageArea = static_cast<double>(ImageSizes[CameraIndex].X) * ImageSizes[CameraIndex].Y;
88   Объявляет — double AOIArea = AreaOfInterest[CameraIndex].GetArea();
89   Записывает в ScoringSettings.MaxFeaturesPerFrame значение (ScoringSettings.MaxFeaturesPerFrame * AOIArea) / ImageArea
91   Объявляет — FCameraCalibrationScore CameraScore;
92   Объявляет — double MeanTotalScore = 0.0;
93   Объявляет — double MeanErrorScore = 0.0;
94   Объявляет — double MeanCoverageScore = 0.0;
96   Объявляет — TArray<int32> BlockIndices = Calculator.GetBlockIndices(CameraName);
97   Вызывает checkf(!BlockIndices.IsEmpty(), TEXT("Number of blocks can't be 0"))
99   Перебор — for (int32 FrameIndex : Frames)
101     Объявляет — FMetaHumanCalibrationErrorCalculator::FErrors FrameErrors = Calculator.GetErrorsForFrame(CameraName, FrameIndex);
104     Объявляет — const double NormalizedRMS = CalculatePercentageFromValueOfDiag(ImageDiagonal, FrameErrors.RMSError);
105     Объявляет — const double NormalizedMedian = CalculatePercentageFromValueOfDiag(ImageDiagonal, FrameErrors.MedianError);
106     Объявляет — const double NormalizedP90 = CalculatePercentageFromValueOfDiag(ImageDiagonal, FrameErrors.P90Error);
108     Объявляет — const double RMSScore = MapToInterval(NormalizedRMS, ScoringSettings.RMSGood, ScoringSettings.RMSBad);
109     Объявляет — const double MedianScore = MapToInterval(NormalizedMedian, ScoringSettings.MedianGood, ScoringSettings.MedianBad);
110     Объявляет — const double P90Score = MapToInterval(NormalizedP90, ScoringSettings.P90Good, ScoringSettings.P90Bad);
112     Объявляет — const double PointCountScore = MapToInterval(FrameErrors.Errors.Num(), ScoringSettings.MaxFeaturesPerFrame, 0.0);
114     Объявляет — const double TotalErrorScore = MedianScore * ScoringSettings.WeightMedian + RMSScore * ScoringSettings.WeightRMS + PointCountScore * ScoringSettings.WeightPointCount + P90Score * ScoringSettings.WeightP90;
119     Обновляет MeanErrorScore операцией += с TotalErrorScore
121     Объявляет — FFrameCalibrationErrorScore ResultErrorScore { .TotalErrorScore = TotalErrorScore, .MedianScore = MedianScore, .RMSScore = RMSScore, .PointCountScore = PointCountScore, .P90Score = P90Score };
130     Вызывает CameraScore.ErrorScorePerFrame.Add(FrameIndex, MoveTemp(ResultErrorScore))
132     Объявляет — int32 GoodBlocks = 0;
133     Перебор — for (int32 BlockIndex : BlockIndices)
135       Объявляет — FMetaHumanCalibrationErrorCalculator::FErrors BlockErrors = Calculator.GetErrorsForBlock(CameraName, BlockIndex, FrameIndex);
138       Если (BlockErrors.Errors.IsEmpty())
140         Переходит к следующей итерации — continue;
143       Объявляет — bool bHasEnoughPoints = BlockErrors.Errors.Num() >= ScoringSettings.MinFeaturesPerBlock;
145       Объявляет — const double NormalizedBlockMedian = CalculatePercentageFromValueOfDiag(ImageDiagonal, BlockErrors.MedianError);
148       Объявляет — const double BlockMedianScore = MapToInterval(NormalizedBlockMedian, ScoringSettings.MedianGood, ScoringSettings.MedianBad);
149       Объявляет — bool bHasGoodMedian = BlockMedianScore >= 0.8;
151       Если (bHasEnoughPoints && bHasGoodMedian)
153         Операция — ++GoodBlocks
157     Объявляет — const double CoverageBlockScore = static_cast<double>(GoodBlocks) / BlockIndices.Num();
158     Вызывает CameraScore.CoverageScorePerFrame.Add(FrameIndex, CoverageBlockScore)
159     Обновляет MeanCoverageScore операцией += с CoverageBlockScore
161     Объявляет — const double TotalScore = TotalErrorScore * ScoringSettings.WeightError + CoverageBlockScore * ScoringSettings.WeightCoverage;
163     Вызывает CameraScore.TotalScorePerFrame.Add(FrameIndex, TotalScore)
164     Обновляет MeanTotalScore операцией += с TotalScore
167   Записывает в CameraScore.MeanErrorScore значение MeanErrorScore / Frames.Num()
168   Записывает в CameraScore.MeanCoverageScore значение MeanCoverageScore / Frames.Num()
169   Записывает в CameraScore.MeanTotalScore значение MeanTotalScore / Frames.Num()
171   Вызывает Score.Add(CameraName, MoveTemp(CameraScore))
174 Вызывает check(Score.Num() == CameraNames.Num())
176 Возвращает Score
```

<a id="sym-268826"></a>

## FMetaHumanCalibrationErrorAnalysis::FMetaHumanCalibrationErrorAnalysis

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorAnalysis.h, строка 52 · prototype

```
FMetaHumanCalibrationErrorAnalysis::FMetaHumanCalibrationErrorAnalysis(const FMetaHumanCalibrationErrorCalculator & InCalculator,const TArray<int32> & InFrames)
```

[Разбор связанной реализации](symbols-0269.md#sym-268824)

<a id="sym-268827"></a>

## FMetaHumanCalibrationErrorAnalysis::Analyze

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorAnalysis.h, строка 55 · prototype

```
TMap<FString,FCameraCalibrationScore> FMetaHumanCalibrationErrorAnalysis::Analyze() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268825)

<a id="sym-268828"></a>

## FMetaHumanCalibrationErrorCalculator::FMetaHumanCalibrationErrorCalculator

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 5 · function

```
FMetaHumanCalibrationErrorCalculator::FMetaHumanCalibrationErrorCalculator(const FVector2D & InCoverageMapSize,const TArray<FString> & InCameraNames,const TArray<FIntVector2> & InImageSizes)
```

AST · строки 5–22

```
8 Инициализирует — : CoverageMapSize(InCoverageMapSize) , CameraNames(InCameraNames) , ImageSizes(InImageSizes)
12 Вызывает check(!InCameraNames.IsEmpty() && !InImageSizes.IsEmpty())
13 Вызывает check(InCameraNames.Num() == InImageSizes.Num())
14 Вызывает check(CoverageMapSize != FVector2D::ZeroVector)
16 Перебор — for (const FIntVector2& ImageSize : ImageSizes)
18   Вызывает AreaOfInterest.Add(FBox2D(FVector2D::ZeroVector, FVector2D(ImageSize)))
21 Вызывает Invalidate()
```

<a id="sym-268829"></a>

## FMetaHumanCalibrationErrorCalculator::SetAreaOfInterestForCamera

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 24 · function

```
void FMetaHumanCalibrationErrorCalculator::SetAreaOfInterestForCamera(const FString & InCameraName,const FBox2D & InAreaOfInterest)
```

AST · строки 24–32

```
26 Объявляет — int32 CameraIndex = CameraNames.IndexOfByKey(InCameraName);
27 Вызывает check(CameraIndex != INDEX_NONE)
29 Записывает в AreaOfInterest[CameraIndex] значение InAreaOfInterest
31 Вызывает InvalidateForCamera(InCameraName)
```

<a id="sym-268830"></a>

## FMetaHumanCalibrationErrorCalculator::ContainsErrors

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 34 · function

```
bool FMetaHumanCalibrationErrorCalculator::ContainsErrors() const
```

AST · строки 34–42

```
36 Если (ErrorsPerCameraPerFramePerBlock.IsEmpty())
38   Возвращает false
41 Возвращает ErrorsPerCameraPerFramePerBlock.CreateConstIterator()->Value.Num() != 0
```

<a id="sym-268831"></a>

## FMetaHumanCalibrationErrorCalculator::ContainsErrors

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 44 · function

```
bool FMetaHumanCalibrationErrorCalculator::ContainsErrors(int32 InFrame) const
```

AST · строки 44–52

```
46 Если (ErrorsPerCameraPerFramePerBlock.IsEmpty())
48   Возвращает false
51 Возвращает ErrorsPerCameraPerFramePerBlock.CreateConstIterator()->Value.Contains(InFrame)
```

<a id="sym-268832"></a>

## FMetaHumanCalibrationErrorCalculator::Invalidate

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 54 · function

```
void FMetaHumanCalibrationErrorCalculator::Invalidate(TOptional<FVector2D> InCoverageMapSize)
```

AST · строки 54–65

```
56 Если (InCoverageMapSize.IsSet())
58   Записывает в CoverageMapSize значение InCoverageMapSize.GetValue()
61 Вызывает ArrayOfBlocks.Empty()
62 Вызывает ErrorsPerCameraPerFramePerBlock.Empty()
64 Вызывает Reset()
```

<a id="sym-268833"></a>

## FMetaHumanCalibrationErrorCalculator::Update

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 67 · function

```
void FMetaHumanCalibrationErrorCalculator::Update(const TArray<FDetectedFeatures> & InDetectedFeaturesArray)
```

AST · строки 67–73

```
69 Перебор — for (const FDetectedFeatures& DetectedFeatures : InDetectedFeaturesArray)
71   Вызывает Update(DetectedFeatures)
```

<a id="sym-268834"></a>

## FMetaHumanCalibrationErrorCalculator::Update

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 75 · function

```
void FMetaHumanCalibrationErrorCalculator::Update(const FDetectedFeatures & InDetectedPoints)
```

AST · строки 75–118

```
77 Цикл — for (int32 CameraIndex = 0; CameraIndex < CameraNames.Num(); ++CameraIndex)
79   Объявляет — const TArray<FBlockInfo>& ArrayOfBlocksForCamera = ArrayOfBlocks[CameraNames[CameraIndex]];
80   Объявляет — TMap<int32, TArray<FErrors>>& ErrorsPerFramePerBlockForCamera = ErrorsPerCameraPerFramePerBlock[CameraNames[CameraIndex]];
82   Объявляет — const TArray<FVector2D>& CameraPoints = InDetectedPoints.CameraPoints[CameraIndex].Points;
83   Объявляет — const TArray<FVector2D>& ReprojectedPoints = InDetectedPoints.Points3dReprojected[CameraIndex].Points;
85   Вызывает check(CameraPoints.Num() == ReprojectedPoints.Num())
87   Вызывает ErrorsPerFramePerBlockForCamera.Add(InDetectedPoints.FrameIndex).Init(FErrors(), ArrayOfBlocksForCamera.Num())
88   Объявляет — TArray<FErrors>& ErrorsPerBlockForCamera = ErrorsPerFramePerBlockForCamera[InDetectedPoints.FrameIndex];
90   Цикл — for (int32 BlockIndex = 0; BlockIndex < ArrayOfBlocksForCamera.Num(); ++BlockIndex)
92     Объявляет — TArray<double> Errors;
94     Цикл — for (int32 PointIndex = 0; PointIndex < CameraPoints.Num(); ++PointIndex)
96       Если (!AreaOfInterest[CameraIndex].IsInside(CameraPoints[PointIndex]))
98         Переходит к следующей итерации — continue;
101       Если (ArrayOfBlocksForCamera[BlockIndex].Box.IsInside(CameraPoints[PointIndex]))
103         Объявляет — FVector2D PointDiff = CameraPoints[PointIndex] - ReprojectedPoints[PointIndex];
104         Объявляет — double Error = FMath::Sqrt(PointDiff.X * PointDiff.X + PointDiff.Y * PointDiff.Y);
105         Вызывает Errors.Add(Error)
109     Если (!Errors.IsEmpty())
111       Объявляет — FErrors ErrorsForFrame = CalculateErrors(Errors);
113       Вызывает check(ErrorsPerBlockForCamera[BlockIndex].Errors.IsEmpty())
114       Записывает в ErrorsPerBlockForCamera[BlockIndex] значение ErrorsForFrame
```

<a id="sym-268835"></a>

## FMetaHumanCalibrationErrorCalculator::GetTotalRMSError

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 120 · function

```
double FMetaHumanCalibrationErrorCalculator::GetTotalRMSError() const
```

AST · строки 120–142

```
122 Если (ErrorsPerCameraPerFramePerBlock.IsEmpty())
124   Возвращает 0.0
127 Объявляет — TArray<int32> FrameIndices;
128 Вызывает ErrorsPerCameraPerFramePerBlock.CreateConstIterator()->Value.GenerateKeyArray(FrameIndices)
130 Если (FrameIndices.IsEmpty())
132   Возвращает 0.0
135 Объявляет — double TotalRMSError = 0.0;
136 Перебор — for (int32 FrameIndex : FrameIndices)
138   Обновляет TotalRMSError операцией += с GetRMSErrorForFrame(FrameIndex)
141 Возвращает TotalRMSError / FrameIndices.Num()
```

<a id="sym-268836"></a>

## FMetaHumanCalibrationErrorCalculator::GetTotalMeanError

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 144 · function

```
double FMetaHumanCalibrationErrorCalculator::GetTotalMeanError() const
```

AST · строки 144–166

```
146 Если (ErrorsPerCameraPerFramePerBlock.IsEmpty())
148   Возвращает 0.0
151 Объявляет — TArray<int32> FrameIndices;
152 Вызывает ErrorsPerCameraPerFramePerBlock.CreateConstIterator()->Value.GenerateKeyArray(FrameIndices)
154 Если (FrameIndices.IsEmpty())
156   Возвращает 0.0
159 Объявляет — double TotalMeanError = 0.0;
160 Перебор — for (int32 FrameIndex : FrameIndices)
162   Обновляет TotalMeanError операцией += с GetMeanErrorForFrame(FrameIndex)
165 Возвращает TotalMeanError / FrameIndices.Num()
```

<a id="sym-268837"></a>

## FMetaHumanCalibrationErrorCalculator::GetRMSErrorForFrame

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 168 · function

```
double FMetaHumanCalibrationErrorCalculator::GetRMSErrorForFrame(int32 InFrameIndex) const
```

AST · строки 168–190

```
170 Объявляет — double FrameRMSError = 0.0;
171 Объявляет — int32 FramePointCount = 0;
172 Перебор — for (const FString& CameraName : CameraNames)
174   Объявляет — const TMap<int32, TArray<FErrors>>& ErrorsPerBlockForCamera = ErrorsPerCameraPerFramePerBlock[CameraName];
175   Вызывает check(ErrorsPerBlockForCamera.Contains(InFrameIndex))
177   Перебор — for (const FErrors& ErrorType : ErrorsPerBlockForCamera[InFrameIndex])
179     Обновляет FrameRMSError операцией += с (ErrorType.RMSError * ErrorType.RMSError) * ErrorType.Errors.Num()
180     Обновляет FramePointCount операцией += с ErrorType.Errors.Num()
184 Если (FramePointCount == 0)
186   Возвращает 0.0
189 Возвращает FMath::Sqrt(FrameRMSError / FramePointCount)
```

<a id="sym-268838"></a>

## FMetaHumanCalibrationErrorCalculator::GetMeanErrorForFrame

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 192 · function

```
double FMetaHumanCalibrationErrorCalculator::GetMeanErrorForFrame(int32 InFrameIndex) const
```

AST · строки 192–214

```
194 Объявляет — double FrameMeanError = 0.0;
195 Объявляет — int32 FramePointCount = 0;
196 Перебор — for (const FString& CameraName : CameraNames)
198   Объявляет — const TMap<int32, TArray<FErrors>>& ErrorsPerBlockForCamera = ErrorsPerCameraPerFramePerBlock[CameraName];
199   Вызывает check(ErrorsPerBlockForCamera.Contains(InFrameIndex))
201   Перебор — for (const FErrors& ErrorType : ErrorsPerBlockForCamera[InFrameIndex])
203     Обновляет FrameMeanError операцией += с ErrorType.MeanError * ErrorType.Errors.Num()
204     Обновляет FramePointCount операцией += с ErrorType.Errors.Num()
208 Если (FramePointCount == 0)
210   Возвращает 0.0
213 Возвращает FrameMeanError / FramePointCount
```

<a id="sym-268839"></a>

## FMetaHumanCalibrationErrorCalculator::GetMedianErrorForFrame

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 216 · function

```
double FMetaHumanCalibrationErrorCalculator::GetMedianErrorForFrame(int32 InFrameIndex) const
```

AST · строки 216–236

```
218 Объявляет — TArray<double> FrameErrors;
219 Перебор — for (const FString& CameraName : CameraNames)
221   Объявляет — const TMap<int32, TArray<FErrors>>& ErrorsPerBlockForCamera = ErrorsPerCameraPerFramePerBlock[CameraName];
222   Вызывает check(ErrorsPerBlockForCamera.Contains(InFrameIndex))
224   Перебор — for (const FErrors& ErrorType : ErrorsPerBlockForCamera[InFrameIndex])
226     Вызывает FrameErrors.Append(ErrorType.Errors)
230 Если (FrameErrors.IsEmpty())
232   Возвращает 0.0
235 Возвращает CalculateMedian(FrameErrors)
```

<a id="sym-268840"></a>

## FMetaHumanCalibrationErrorCalculator::GetErrorsForFrame

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 238 · function

```
FMetaHumanCalibrationErrorCalculator::FErrors FMetaHumanCalibrationErrorCalculator::GetErrorsForFrame(int32 InFrameIndex) const
```

AST · строки 238–261

```
240 Объявляет — FErrors Errors;
241 Записывает в Errors.RMSError значение GetRMSErrorForFrame(InFrameIndex)
242 Записывает в Errors.MeanError значение GetMeanErrorForFrame(InFrameIndex)
244 Объявляет — TArray<double> FrameErrors;
245 Перебор — for (const FString& CameraName : CameraNames)
247   Объявляет — const TMap<int32, TArray<FErrors>>& ErrorsPerBlockForCamera = ErrorsPerCameraPerFramePerBlock[CameraName];
248   Вызывает check(ErrorsPerBlockForCamera.Contains(InFrameIndex))
250   Перебор — for (const FErrors& ErrorType : ErrorsPerBlockForCamera[InFrameIndex])
252     Вызывает FrameErrors.Append(ErrorType.Errors)
256 Записывает в Errors.MedianError значение CalculateMedian(FrameErrors)
257 Записывает в Errors.P90Error значение CalculateP90(FrameErrors)
258 Записывает в Errors.Errors значение MoveTemp(FrameErrors)
260 Возвращает Errors
```

<a id="sym-268841"></a>

## FMetaHumanCalibrationErrorCalculator::GetRMSErrorForFrame

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 263 · function

```
double FMetaHumanCalibrationErrorCalculator::GetRMSErrorForFrame(const FString & InCameraName,int32 InFrameIndex) const
```

AST · строки 263–285

```
265 Вызывает check(ErrorsPerCameraPerFramePerBlock.Contains(InCameraName))
267 Объявляет — double FrameRMSError = 0.0;
268 Объявляет — int32 FramePointCount = 0;
270 Объявляет — const TMap<int32, TArray<FErrors>>& ErrorsPerBlockForCamera = ErrorsPerCameraPerFramePerBlock[InCameraName];
271 Вызывает check(ErrorsPerBlockForCamera.Contains(InFrameIndex))
273 Перебор — for (const FErrors& ErrorType : ErrorsPerBlockForCamera[InFrameIndex])
275   Обновляет FrameRMSError операцией += с (ErrorType.RMSError * ErrorType.RMSError) * ErrorType.Errors.Num()
276   Обновляет FramePointCount операцией += с ErrorType.Errors.Num()
279 Если (FramePointCount == 0)
281   Возвращает 0.0
284 Возвращает FMath::Sqrt(FrameRMSError / FramePointCount)
```

<a id="sym-268842"></a>

## FMetaHumanCalibrationErrorCalculator::GetMeanErrorForFrame

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 287 · function

```
double FMetaHumanCalibrationErrorCalculator::GetMeanErrorForFrame(const FString & InCameraName,int32 InFrameIndex) const
```

AST · строки 287–309

```
289 Вызывает check(ErrorsPerCameraPerFramePerBlock.Contains(InCameraName))
291 Объявляет — double FrameMeanError = 0.0;
292 Объявляет — int32 FramePointCount = 0;
294 Объявляет — const TMap<int32, TArray<FErrors>>& ErrorsPerBlockForCamera = ErrorsPerCameraPerFramePerBlock[InCameraName];
295 Вызывает check(ErrorsPerBlockForCamera.Contains(InFrameIndex))
297 Перебор — for (const FErrors& ErrorType : ErrorsPerBlockForCamera[InFrameIndex])
299   Обновляет FrameMeanError операцией += с ErrorType.MeanError * ErrorType.Errors.Num()
300   Обновляет FramePointCount операцией += с ErrorType.Errors.Num()
303 Если (FramePointCount == 0)
305   Возвращает 0.0
308 Возвращает FrameMeanError / FramePointCount
```

<a id="sym-268843"></a>

## FMetaHumanCalibrationErrorCalculator::GetMedianErrorForFrame

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 311 · function

```
double FMetaHumanCalibrationErrorCalculator::GetMedianErrorForFrame(const FString & InCameraName,int32 InFrameIndex) const
```

AST · строки 311–330

```
313 Вызывает check(ErrorsPerCameraPerFramePerBlock.Contains(InCameraName))
315 Объявляет — TArray<double> FrameErrors;
316 Объявляет — const TMap<int32, TArray<FErrors>>& ErrorsPerBlockForCamera = ErrorsPerCameraPerFramePerBlock[InCameraName];
317 Вызывает check(ErrorsPerBlockForCamera.Contains(InFrameIndex))
319 Перебор — for (const FErrors& ErrorType : ErrorsPerBlockForCamera[InFrameIndex])
321   Вызывает FrameErrors.Append(ErrorType.Errors)
324 Если (FrameErrors.IsEmpty())
326   Возвращает 0.0
329 Возвращает CalculateMedian(FrameErrors)
```

<a id="sym-268844"></a>

## FMetaHumanCalibrationErrorCalculator::GetErrorsForFrame

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 332 · function

```
FMetaHumanCalibrationErrorCalculator::FErrors FMetaHumanCalibrationErrorCalculator::GetErrorsForFrame(const FString & InCameraName,int32 InFrameIndex) const
```

AST · строки 332–352

```
334 Объявляет — FErrors Errors;
335 Записывает в Errors.RMSError значение GetRMSErrorForFrame(InCameraName, InFrameIndex)
336 Записывает в Errors.MeanError значение GetMeanErrorForFrame(InCameraName, InFrameIndex)
338 Объявляет — TArray<double> FrameErrors;
339 Объявляет — const TMap<int32, TArray<FErrors>>& ErrorsPerBlockForCamera = ErrorsPerCameraPerFramePerBlock[InCameraName];
340 Вызывает check(ErrorsPerBlockForCamera.Contains(InFrameIndex))
342 Перебор — for (const FErrors& ErrorType : ErrorsPerBlockForCamera[InFrameIndex])
344   Вызывает FrameErrors.Append(ErrorType.Errors)
347 Записывает в Errors.MedianError значение CalculateMedian(FrameErrors)
348 Записывает в Errors.P90Error значение CalculateP90(FrameErrors)
349 Записывает в Errors.Errors значение MoveTemp(FrameErrors)
351 Возвращает Errors
```

<a id="sym-268845"></a>

## FMetaHumanCalibrationErrorCalculator::GetRMSErrorForBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 354 · function

```
double FMetaHumanCalibrationErrorCalculator::GetRMSErrorForBlock(const FString & InCameraName,int32 InBlockIndex,int32 InFrameIndex) const
```

AST · строки 354–365

```
356 Вызывает check(ErrorsPerCameraPerFramePerBlock.Contains(InCameraName))
358 Если (ErrorsPerCameraPerFramePerBlock[InCameraName].Contains(InFrameIndex))
360   Вызывает check(ErrorsPerCameraPerFramePerBlock[InCameraName][InFrameIndex].IsValidIndex(InBlockIndex))
361   Возвращает ErrorsPerCameraPerFramePerBlock[InCameraName][InFrameIndex][InBlockIndex].RMSError
364 Возвращает 0.0
```

<a id="sym-268846"></a>

## FMetaHumanCalibrationErrorCalculator::GetMeanErrorForBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 367 · function

```
double FMetaHumanCalibrationErrorCalculator::GetMeanErrorForBlock(const FString & InCameraName,int32 InBlockIndex,int32 InFrameIndex) const
```

AST · строки 367–378

```
369 Вызывает check(ErrorsPerCameraPerFramePerBlock.Contains(InCameraName))
371 Если (ErrorsPerCameraPerFramePerBlock[InCameraName].Contains(InFrameIndex))
373   Вызывает check(ErrorsPerCameraPerFramePerBlock[InCameraName][InFrameIndex].IsValidIndex(InBlockIndex))
374   Возвращает ErrorsPerCameraPerFramePerBlock[InCameraName][InFrameIndex][InBlockIndex].MeanError
377 Возвращает 0.0
```

<a id="sym-268847"></a>

## FMetaHumanCalibrationErrorCalculator::GetMedianErrorForBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 380 · function

```
double FMetaHumanCalibrationErrorCalculator::GetMedianErrorForBlock(const FString & InCameraName,int32 InBlockIndex,int32 InFrameIndex) const
```

AST · строки 380–391

```
382 Вызывает check(ErrorsPerCameraPerFramePerBlock.Contains(InCameraName))
384 Если (ErrorsPerCameraPerFramePerBlock[InCameraName].Contains(InFrameIndex))
386   Вызывает check(ErrorsPerCameraPerFramePerBlock[InCameraName][InFrameIndex].IsValidIndex(InBlockIndex))
387   Возвращает ErrorsPerCameraPerFramePerBlock[InCameraName][InFrameIndex][InBlockIndex].MedianError
390 Возвращает 0.0
```

<a id="sym-268848"></a>

## FMetaHumanCalibrationErrorCalculator::GetP90ErrorForBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 393 · function

```
double FMetaHumanCalibrationErrorCalculator::GetP90ErrorForBlock(const FString & InCameraName,int32 InBlockIndex,int32 InFrameIndex) const
```

AST · строки 393–404

```
395 Вызывает check(ErrorsPerCameraPerFramePerBlock.Contains(InCameraName))
397 Если (ErrorsPerCameraPerFramePerBlock[InCameraName].Contains(InFrameIndex))
399   Вызывает check(ErrorsPerCameraPerFramePerBlock[InCameraName][InFrameIndex].IsValidIndex(InBlockIndex))
400   Возвращает ErrorsPerCameraPerFramePerBlock[InCameraName][InFrameIndex][InBlockIndex].P90Error
403 Возвращает 0.0
```

<a id="sym-268849"></a>

## FMetaHumanCalibrationErrorCalculator::GetErrorArrayForBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 406 · function

```
TArray<double> FMetaHumanCalibrationErrorCalculator::GetErrorArrayForBlock(const FString & InCameraName,int32 InBlockIndex,int32 InFrameIndex) const
```

AST · строки 406–417

```
408 Вызывает check(ErrorsPerCameraPerFramePerBlock.Contains(InCameraName))
410 Если (ErrorsPerCameraPerFramePerBlock[InCameraName].Contains(InFrameIndex))
412   Вызывает check(ErrorsPerCameraPerFramePerBlock[InCameraName][InFrameIndex].IsValidIndex(InBlockIndex))
413   Возвращает ErrorsPerCameraPerFramePerBlock[InCameraName][InFrameIndex][InBlockIndex].Errors
416 Возвращает TArray<double>()
```

<a id="sym-268850"></a>

## FMetaHumanCalibrationErrorCalculator::GetErrorsForBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 419 · function

```
FMetaHumanCalibrationErrorCalculator::FErrors FMetaHumanCalibrationErrorCalculator::GetErrorsForBlock(const FString & InCameraName,int32 InBlockIndex,int32 InFrameIndex) const
```

AST · строки 419–429

```
421 Объявляет — FErrors Errors;
422 Записывает в Errors.RMSError значение GetRMSErrorForBlock(InCameraName, InBlockIndex, InFrameIndex)
423 Записывает в Errors.MeanError значение GetMeanErrorForBlock(InCameraName, InBlockIndex, InFrameIndex)
424 Записывает в Errors.MedianError значение GetMedianErrorForBlock(InCameraName, InBlockIndex, InFrameIndex)
425 Записывает в Errors.P90Error значение GetP90ErrorForBlock(InCameraName, InBlockIndex, InFrameIndex)
426 Записывает в Errors.Errors значение GetErrorArrayForBlock(InCameraName, InBlockIndex, InFrameIndex)
428 Возвращает Errors
```

<a id="sym-268851"></a>

## FMetaHumanCalibrationErrorCalculator::GetBlockIndices

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 431 · function

```
TArray<int32> FMetaHumanCalibrationErrorCalculator::GetBlockIndices(const FString & InCameraName) const
```

AST · строки 431–444

```
433 Вызывает check(ArrayOfBlocks.Contains(InCameraName))
435 Объявляет — const TArray<FBlockInfo>& ArrayOfBlocksForCamera = ArrayOfBlocks[InCameraName];
437 Объявляет — TArray<int32> BlockIndices;
438 Цикл — for (int32 Index = 0; Index < ArrayOfBlocksForCamera.Num(); ++Index)
440   Вызывает BlockIndices.Add(Index)
443 Возвращает BlockIndices
```

<a id="sym-268852"></a>

## FMetaHumanCalibrationErrorCalculator::GetBlockSize

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 446 · function

```
FVector2D FMetaHumanCalibrationErrorCalculator::GetBlockSize(const FString & InCameraName) const
```

AST · строки 446–452

```
448 Объявляет — int32 Index = CameraNames.IndexOfByKey(InCameraName);
449 Вызывает check(AreaOfInterest.IsValidIndex(Index))
451 Возвращает AreaOfInterest[Index].GetSize() / CoverageMapSize
```

<a id="sym-268853"></a>

## FMetaHumanCalibrationErrorCalculator::GetBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 454 · function

```
FBox2D FMetaHumanCalibrationErrorCalculator::GetBlock(const FString & InCameraName,int32 InBlockIndex) const
```

AST · строки 454–460

```
456 Вызывает check(ArrayOfBlocks.Contains(InCameraName))
457 Вызывает check(ArrayOfBlocks[InCameraName].IsValidIndex(InBlockIndex))
459 Возвращает ArrayOfBlocks[InCameraName][InBlockIndex].Box
```

<a id="sym-268854"></a>

## FMetaHumanCalibrationErrorCalculator::GetBlockNum

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 462 · function

```
int32 FMetaHumanCalibrationErrorCalculator::GetBlockNum() const
```

AST · строки 462–465

```
464 Возвращает ArrayOfBlocks.CreateConstIterator()->Value.Num()
```

<a id="sym-268855"></a>

## FMetaHumanCalibrationErrorCalculator::ToggleMarkBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 467 · function

```
void FMetaHumanCalibrationErrorCalculator::ToggleMarkBlock(const FString & InCameraName,int32 InBlockIndex)
```

AST · строки 467–474

```
469 Вызывает check(ArrayOfBlocks.Contains(InCameraName))
470 Вызывает check(ArrayOfBlocks[InCameraName].IsValidIndex(InBlockIndex))
472 Объявляет — bool bIsMarked = ArrayOfBlocks[InCameraName][InBlockIndex].bIsMarked;
473 Записывает в ArrayOfBlocks[InCameraName][InBlockIndex].bIsMarked значение !bIsMarked
```

<a id="sym-268856"></a>

## FMetaHumanCalibrationErrorCalculator::IsBlockMarked

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 476 · function

```
bool FMetaHumanCalibrationErrorCalculator::IsBlockMarked(const FString & InCameraName,int32 InBlockIndex) const
```

AST · строки 476–482

```
478 Вызывает check(ArrayOfBlocks.Contains(InCameraName))
479 Вызывает check(ArrayOfBlocks[InCameraName].IsValidIndex(InBlockIndex))
481 Возвращает ArrayOfBlocks[InCameraName][InBlockIndex].bIsMarked
```

<a id="sym-268857"></a>

## FMetaHumanCalibrationErrorCalculator::Reset

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 484 · function

```
void FMetaHumanCalibrationErrorCalculator::Reset()
```

AST · строки 484–506

```
486 Цикл — for (int32 Index = 0; Index < CameraNames.Num(); ++Index)
488   Объявляет — int32 XSize = (AreaOfInterest[Index].Max.X - AreaOfInterest[Index].Min.X) / CoverageMapSize.X;
489   Объявляет — int32 YSize = (AreaOfInterest[Index].Max.Y - AreaOfInterest[Index].Min.Y) / CoverageMapSize.Y;
491   Объявляет — TArray<FBlockInfo>& CameraBlocks = ArrayOfBlocks.Add(CameraNames[Index]);
493   Цикл — for (int32 YIndex = 0; YIndex < CoverageMapSize.Y; ++YIndex)
495     Цикл — for (int32 XIndex = 0; XIndex < CoverageMapSize.X; ++XIndex)
497       Объявляет — FVector2D TopLeft(XIndex * XSize + AreaOfInterest[Index].Min.X, YIndex * YSize + AreaOfInterest[Index].Min.Y);
498       Объявляет — FVector2D BottomRight((XIndex + 1) * XSize + AreaOfInterest[Index].Min.X, (YIndex + 1) * YSize + AreaOfInterest[Index].Min.Y);
499       Объявляет — FBox2D Block(MoveTemp(TopLeft), MoveTemp(BottomRight));
500       Вызывает CameraBlocks.Add({ MoveTemp(Block), false })
504   Вызывает ErrorsPerCameraPerFramePerBlock.Add(CameraNames[Index])
```

<a id="sym-268858"></a>

## FMetaHumanCalibrationErrorCalculator::InvalidateForCamera

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 508 · function

```
void FMetaHumanCalibrationErrorCalculator::InvalidateForCamera(const FString & InCameraName)
```

AST · строки 508–514

```
510 Вызывает ArrayOfBlocks.Remove(InCameraName)
511 Вызывает ErrorsPerCameraPerFramePerBlock.Remove(InCameraName)
513 Вызывает ResetForCamera(InCameraName)
```

<a id="sym-268859"></a>

## FMetaHumanCalibrationErrorCalculator::ResetForCamera

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 516 · function

```
void FMetaHumanCalibrationErrorCalculator::ResetForCamera(const FString & InCameraName)
```

AST · строки 516–538

```
518 Объявляет — int32 Index = CameraNames.IndexOfByKey(InCameraName);
519 Вызывает check(Index != INDEX_NONE)
521 Объявляет — int32 XSize = (AreaOfInterest[Index].Max.X - AreaOfInterest[Index].Min.X) / CoverageMapSize.X;
522 Объявляет — int32 YSize = (AreaOfInterest[Index].Max.Y - AreaOfInterest[Index].Min.Y) / CoverageMapSize.Y;
524 Объявляет — TArray<FBlockInfo>& CameraBlocks = ArrayOfBlocks.Add(CameraNames[Index]);
526 Цикл — for (int32 YIndex = 0; YIndex < CoverageMapSize.Y; ++YIndex)
528   Цикл — for (int32 XIndex = 0; XIndex < CoverageMapSize.X; ++XIndex)
530     Объявляет — FVector2D TopLeft(XIndex * XSize + AreaOfInterest[Index].Min.X, YIndex * YSize + AreaOfInterest[Index].Min.Y);
531     Объявляет — FVector2D BottomRight((XIndex + 1) * XSize + AreaOfInterest[Index].Min.X, (YIndex + 1) * YSize + AreaOfInterest[Index].Min.Y);
532     Объявляет — FBox2D Block(MoveTemp(TopLeft), MoveTemp(BottomRight));
533     Вызывает CameraBlocks.Add({ MoveTemp(Block), false })
537 Вызывает ErrorsPerCameraPerFramePerBlock.Add(CameraNames[Index])
```

<a id="sym-268860"></a>

## FMetaHumanCalibrationErrorCalculator::CalculateErrors

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 540 · function

```
FMetaHumanCalibrationErrorCalculator::FErrors FMetaHumanCalibrationErrorCalculator::CalculateErrors(const TArray<double> & InErrors)
```

AST · строки 540–558

```
542 Объявляет — FErrors ErrorsForFrame;
544 Перебор — for (double Error : InErrors)
546   Обновляет ErrorsForFrame.MeanError операцией += с Error
547   Обновляет ErrorsForFrame.RMSError операцией += с Error * Error
550 Обновляет ErrorsForFrame.MeanError операцией /= с InErrors.Num()
551 Записывает в ErrorsForFrame.RMSError значение FMath::Sqrt(ErrorsForFrame.RMSError / InErrors.Num())
553 Записывает в ErrorsForFrame.MedianError значение CalculateMedian(InErrors)
554 Записывает в ErrorsForFrame.P90Error значение CalculateP90(InErrors)
555 Записывает в ErrorsForFrame.Errors значение InErrors
557 Возвращает ErrorsForFrame
```

<a id="sym-268861"></a>

## FMetaHumanCalibrationErrorCalculator::CalculateMedian

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 560 · function

```
double FMetaHumanCalibrationErrorCalculator::CalculateMedian(const TArray<double> & InErrors)
```

AST · строки 560–577

```
562 Если (InErrors.IsEmpty())
564   Возвращает 0.0
567 Объявляет — TArray<double> SortedErrors = InErrors;
568 Вызывает SortedErrors.Sort()
570 Объявляет — int32 Size = SortedErrors.Num();
571 Если (Size % 2 != 0)
573   Возвращает SortedErrors[Size / 2]
576 Возвращает (SortedErrors[(Size / 2) - 1] + SortedErrors[Size / 2]) / 2.0
```

<a id="sym-268862"></a>

## FMetaHumanCalibrationErrorCalculator::CalculateP90

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.cpp, строка 579 · function

```
double FMetaHumanCalibrationErrorCalculator::CalculateP90(const TArray<double> & InErrors)
```

AST · строки 579–594

```
581 Если (InErrors.IsEmpty())
583   Возвращает 0.0
586 Объявляет — TArray<double> SortedErrors = InErrors;
587 Вызывает SortedErrors.Sort()
589 Объявляет — int32 Size = SortedErrors.Num();
590 Объявляет — int32 IndexOf90th = FMath::FloorToInt32((Size - 1) * 0.9);
592 Вызывает check(SortedErrors.IsValidIndex(IndexOf90th))
593 Возвращает SortedErrors[IndexOf90th]
```

<a id="sym-268863"></a>

## FMetaHumanCalibrationErrorCalculator::FMetaHumanCalibrationErrorCalculator

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 28 · prototype

```
FMetaHumanCalibrationErrorCalculator::FMetaHumanCalibrationErrorCalculator(const FVector2D & InCoverageMapSize,const TArray<FString> & InCameraNames,const TArray<FIntVector2> & InImageSizes)
```

[Разбор связанной реализации](symbols-0269.md#sym-268828)

<a id="sym-268864"></a>

## FMetaHumanCalibrationErrorCalculator::SetAreaOfInterestForCamera

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 32 · prototype

```
void FMetaHumanCalibrationErrorCalculator::SetAreaOfInterestForCamera(const FString & InCameraName,const FBox2D & InAreaOfInterest)
```

[Разбор связанной реализации](symbols-0269.md#sym-268829)

<a id="sym-268865"></a>

## FMetaHumanCalibrationErrorCalculator::ContainsErrors

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 34 · prototype

```
bool FMetaHumanCalibrationErrorCalculator::ContainsErrors() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268830)

<a id="sym-268866"></a>

## FMetaHumanCalibrationErrorCalculator::ContainsErrors

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 35 · prototype

```
bool FMetaHumanCalibrationErrorCalculator::ContainsErrors(int32 InFrame) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268831)

<a id="sym-268867"></a>

## FMetaHumanCalibrationErrorCalculator::Invalidate

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 37 · prototype

```
void FMetaHumanCalibrationErrorCalculator::Invalidate(TOptional<FVector2D> InCoverageMapSize=TOptional<FVector2D> ())
```

[Разбор связанной реализации](symbols-0269.md#sym-268832)

<a id="sym-268868"></a>

## FMetaHumanCalibrationErrorCalculator::Update

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 39 · prototype

```
void FMetaHumanCalibrationErrorCalculator::Update(const TArray<FDetectedFeatures> & InDetectedFeaturesArray)
```

[Разбор связанной реализации](symbols-0269.md#sym-268833)

<a id="sym-268869"></a>

## FMetaHumanCalibrationErrorCalculator::Update

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 40 · prototype

```
void FMetaHumanCalibrationErrorCalculator::Update(const FDetectedFeatures & InDetectedFeatures)
```

[Разбор связанной реализации](symbols-0269.md#sym-268834)

<a id="sym-268870"></a>

## FMetaHumanCalibrationErrorCalculator::GetTotalRMSError

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 42 · prototype

```
double FMetaHumanCalibrationErrorCalculator::GetTotalRMSError() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268835)

<a id="sym-268871"></a>

## FMetaHumanCalibrationErrorCalculator::GetTotalMeanError

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 43 · prototype

```
double FMetaHumanCalibrationErrorCalculator::GetTotalMeanError() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268836)

<a id="sym-268872"></a>

## FMetaHumanCalibrationErrorCalculator::GetRMSErrorForFrame

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 45 · prototype

```
double FMetaHumanCalibrationErrorCalculator::GetRMSErrorForFrame(int32 InFrameIndex) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268837)

<a id="sym-268873"></a>

## FMetaHumanCalibrationErrorCalculator::GetMeanErrorForFrame

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 46 · prototype

```
double FMetaHumanCalibrationErrorCalculator::GetMeanErrorForFrame(int32 InFrameIndex) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268838)

<a id="sym-268874"></a>

## FMetaHumanCalibrationErrorCalculator::GetMedianErrorForFrame

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 47 · prototype

```
double FMetaHumanCalibrationErrorCalculator::GetMedianErrorForFrame(int32 InFrameIndex) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268839)

<a id="sym-268875"></a>

## FMetaHumanCalibrationErrorCalculator::GetErrorsForFrame

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 48 · prototype

```
FErrors FMetaHumanCalibrationErrorCalculator::GetErrorsForFrame(int32 InFrameIndex) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268840)

<a id="sym-268876"></a>

## FMetaHumanCalibrationErrorCalculator::GetRMSErrorForFrame

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 50 · prototype

```
double FMetaHumanCalibrationErrorCalculator::GetRMSErrorForFrame(const FString & InCameraName,int32 InFrameIndex) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268841)

<a id="sym-268877"></a>

## FMetaHumanCalibrationErrorCalculator::GetMeanErrorForFrame

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 51 · prototype

```
double FMetaHumanCalibrationErrorCalculator::GetMeanErrorForFrame(const FString & InCameraName,int32 InFrameIndex) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268842)

<a id="sym-268878"></a>

## FMetaHumanCalibrationErrorCalculator::GetMedianErrorForFrame

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 52 · prototype

```
double FMetaHumanCalibrationErrorCalculator::GetMedianErrorForFrame(const FString & InCameraName,int32 InFrameIndex) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268843)

<a id="sym-268879"></a>

## FMetaHumanCalibrationErrorCalculator::GetErrorsForFrame

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 53 · prototype

```
FErrors FMetaHumanCalibrationErrorCalculator::GetErrorsForFrame(const FString & InCameraName,int32 InFrameIndex) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268844)

<a id="sym-268880"></a>

## FMetaHumanCalibrationErrorCalculator::GetRMSErrorForBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 55 · prototype

```
double FMetaHumanCalibrationErrorCalculator::GetRMSErrorForBlock(const FString & InCameraName,int32 InBlockIndex,int32 InFrameIndex) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268845)

<a id="sym-268881"></a>

## FMetaHumanCalibrationErrorCalculator::GetMeanErrorForBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 56 · prototype

```
double FMetaHumanCalibrationErrorCalculator::GetMeanErrorForBlock(const FString & InCameraName,int32 InBlockIndex,int32 InFrameIndex) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268846)

<a id="sym-268882"></a>

## FMetaHumanCalibrationErrorCalculator::GetMedianErrorForBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 57 · prototype

```
double FMetaHumanCalibrationErrorCalculator::GetMedianErrorForBlock(const FString & InCameraName,int32 InBlockIndex,int32 InFrameIndex) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268847)

<a id="sym-268883"></a>

## FMetaHumanCalibrationErrorCalculator::GetP90ErrorForBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 58 · prototype

```
double FMetaHumanCalibrationErrorCalculator::GetP90ErrorForBlock(const FString & InCameraName,int32 InBlockIndex,int32 InFrameIndex) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268848)

<a id="sym-268884"></a>

## FMetaHumanCalibrationErrorCalculator::GetErrorArrayForBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 59 · prototype

```
TArray<double> FMetaHumanCalibrationErrorCalculator::GetErrorArrayForBlock(const FString & InCameraName,int32 InBlockIndex,int32 InFrameIndex) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268849)

<a id="sym-268885"></a>

## FMetaHumanCalibrationErrorCalculator::GetErrorsForBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 60 · prototype

```
FErrors FMetaHumanCalibrationErrorCalculator::GetErrorsForBlock(const FString & InCameraName,int32 InBlockIndex,int32 InFrameIndex) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268850)

<a id="sym-268886"></a>

## FMetaHumanCalibrationErrorCalculator::GetBlockIndices

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 62 · prototype

```
TArray<int32> FMetaHumanCalibrationErrorCalculator::GetBlockIndices(const FString & InCameraName) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268851)

<a id="sym-268887"></a>

## FMetaHumanCalibrationErrorCalculator::GetBlockSize

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 64 · prototype

```
FVector2D FMetaHumanCalibrationErrorCalculator::GetBlockSize(const FString & InCameraName) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268852)

<a id="sym-268888"></a>

## FMetaHumanCalibrationErrorCalculator::GetBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 65 · prototype

```
FBox2D FMetaHumanCalibrationErrorCalculator::GetBlock(const FString & InCameraName,int32 InBlockIndex) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268853)

<a id="sym-268889"></a>

## FMetaHumanCalibrationErrorCalculator::GetBlockNum

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 66 · prototype

```
int32 FMetaHumanCalibrationErrorCalculator::GetBlockNum() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268854)

<a id="sym-268890"></a>

## FMetaHumanCalibrationErrorCalculator::GetAreaOfInterest

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 68 · function

```
TArray<FBox2D> FMetaHumanCalibrationErrorCalculator::GetAreaOfInterest() const
```

AST · строки 68–68

```
68 Возвращает AreaOfInterest
```

<a id="sym-268891"></a>

## FMetaHumanCalibrationErrorCalculator::GetImageSizes

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 69 · function

```
TArray<FIntVector2> FMetaHumanCalibrationErrorCalculator::GetImageSizes() const
```

AST · строки 69–69

```
69 Возвращает ImageSizes
```

<a id="sym-268892"></a>

## FMetaHumanCalibrationErrorCalculator::GetCameraNames

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 70 · function

```
TArray<FString> FMetaHumanCalibrationErrorCalculator::GetCameraNames() const
```

AST · строки 70–70

```
70 Возвращает CameraNames
```

<a id="sym-268893"></a>

## FMetaHumanCalibrationErrorCalculator::ToggleMarkBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 72 · prototype

```
void FMetaHumanCalibrationErrorCalculator::ToggleMarkBlock(const FString & InCameraName,int32 InBlockIndex)
```

[Разбор связанной реализации](symbols-0269.md#sym-268855)

<a id="sym-268894"></a>

## FMetaHumanCalibrationErrorCalculator::IsBlockMarked

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 73 · prototype

```
bool FMetaHumanCalibrationErrorCalculator::IsBlockMarked(const FString & InCameraName,int32 InBlockIndex) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268856)

<a id="sym-268895"></a>

## FMetaHumanCalibrationErrorCalculator::Reset

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 77 · prototype

```
void FMetaHumanCalibrationErrorCalculator::Reset()
```

[Разбор связанной реализации](symbols-0269.md#sym-268857)

<a id="sym-268896"></a>

## FMetaHumanCalibrationErrorCalculator::InvalidateForCamera

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 78 · prototype

```
void FMetaHumanCalibrationErrorCalculator::InvalidateForCamera(const FString & InCameraName)
```

[Разбор связанной реализации](symbols-0269.md#sym-268858)

<a id="sym-268897"></a>

## FMetaHumanCalibrationErrorCalculator::ResetForCamera

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 79 · prototype

```
void FMetaHumanCalibrationErrorCalculator::ResetForCamera(const FString & InCameraName)
```

[Разбор связанной реализации](symbols-0269.md#sym-268859)

<a id="sym-268898"></a>

## FMetaHumanCalibrationErrorCalculator::CalculateErrors

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 81 · prototype

```
FErrors FMetaHumanCalibrationErrorCalculator::CalculateErrors(const TArray<double> & InErrors)
```

[Разбор связанной реализации](symbols-0269.md#sym-268860)

<a id="sym-268899"></a>

## FMetaHumanCalibrationErrorCalculator::CalculateMedian

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 82 · prototype

```
double FMetaHumanCalibrationErrorCalculator::CalculateMedian(const TArray<double> & InErrors)
```

[Разбор связанной реализации](symbols-0269.md#sym-268861)

<a id="sym-268900"></a>

## FMetaHumanCalibrationErrorCalculator::CalculateP90

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Utils/MetaHumanCalibrationErrorCalculator.h, строка 83 · prototype

```
double FMetaHumanCalibrationErrorCalculator::CalculateP90(const TArray<double> & InErrors)
```

[Разбор связанной реализации](symbols-0269.md#sym-268862)

<a id="sym-268901"></a>

## SCalibrationDiagnosticsImageViewer::Construct

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 38 · function

```
void SCalibrationDiagnosticsImageViewer::Construct(const FArguments & InArgs)
```

AST · строки 38–252

```
40 Записывает в CaptureData значение InArgs._FootageCaptureData
41 Вызывает check(CaptureData.Get())
43 Записывает в Options значение InArgs._Options
44 Вызывает check(Options.Get())
46 Записывает в FeatureDetector значение InArgs._FeatureDetector
47 Вызывает check(FeatureDetector.Get())
49 Вызывает ImageViewers.Reserve(UE::MetaHuman::Private::ExpectedNumberOfCameras)
51 Объявляет — bool bShouldInitialize = true;
52 Если (CaptureData->ImageSequences.Num() < UE::MetaHuman::Private::ExpectedNumberOfCameras || !IsValid(CaptureData->ImageSequences[0]) || !IsValid(CaptureData->ImageSequences[1]))
56   Записывает в bShouldInitialize значение false
59 Объявляет — TSharedPtr<SHorizontalBox> ImageViewerBox = SNew(SHorizontalBox);
61 Вызывает Options->AreaOfInterestsForCameras.AddUninitialized(UE::MetaHuman::Private::ExpectedNumberOfCameras)
63 Если (bShouldInitialize)
65   Вызывает FMetaHumanCalibrationDiagnosticsCommands::Register()
67   Объявляет — TOptional<FMetaHumanCalibrationFrameResolver> ResolverOpt = FMetaHumanCalibrationFrameResolver::CreateFromCaptureData(CaptureData.Get());
68   Вызывает check(ResolverOpt.IsSet())
70   Объявляет — FMetaHumanCalibrationFrameResolver Resolver = MoveTemp(ResolverOpt.GetValue());
71   Цикл — for (int32 Index = 0; Index < UE::MetaHuman::Private::ExpectedNumberOfCameras; ++Index)
73     Объявляет — TArray<FString> CameraImagePaths;
74     Вызывает Resolver.GetFramePathsForCameraIndex(Index, CameraImagePaths)
76     Объявляет — TSharedPtr<SMetaHumanCalibrationSingleImageViewer> CameraImageViewer = SNew(SMetaHumanCalibrationSingleImageViewer) .Images(MoveTemp(CameraImagePaths)) .OnAddOverlays(this, &SCalibrationDiagnosticsImageViewer::OnAddOverlays, Index) .OnImageClick(this, &SCalibrationDiagnosticsImageViewer::OnImageClicked, Index);
82     Вызывает ImageViewers.Add(MoveTemp(CameraImageViewer))
83     Вызывает CameraToolkitCommands.Add(Index, MakeShared<FUICommandList>())
85     Операция — ImageViewerBox->AddSlot() .FillWidth(0.5f) [ SNew(SOverlay) + SOverlay::Slot() [ ImageViewers[Index].ToSharedRef() ] + SOverlay::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Center) [ GetViewToolbarWidget(Index).ToSharedRef() ] ]
101     Объявляет — FIntVector2 ImageSize = ImageViewers[Index]->GetImageSize();
102     Объявляет — FSlateRect InitialArea(FVector2D::ZeroVector, FVector2D(ImageSize));
104     Вызывает Options->AreaOfInterestsForCameras[Index].SetFromSlateRect(InitialArea)
108 Вызывает RegisterCommandHandlers()
110 Объявляет — TSharedPtr<SVerticalBox> MainWidget = SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SBox) .Padding(FMargin(4.f)) [ SNew(SBorder) .Padding(FMargin(0)) .BorderImage(FAppStyle::GetBrush("Brushes.Recessed")) [ SNew(SOverlay) + SOverlay::Slot() [ ImageViewerBox.ToSharedRef() ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(TEXT("Images are not found"))) .Visibility(this, &SCalibrationDiagnosticsImageViewer::ImagesNotFoundVisibility) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .ForegroundColor(FLinearColor::Gray) .Padding(2.0f) [ SAssignNew(ScrubberSlider, SMetaHumanImageViewerScrubber) .Style(&FMetaHumanCalibrationStyle::Get().GetWidgetStyle<FSliderStyle>("MetaHumanCalibration.Scrubber")) .OnValueChanged(this, &SCalibrationDiagnosticsImageViewer::OnScrubberValueChanged) .AllowVisualization(true) .FrameRate(CaptureData->Metadata.FrameRate) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(8.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("MeanError", "Mean Error:")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SCalibrationDiagnosticsImageViewer::HandleMeanErrorTextBlock) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(12.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("RMSError", "RMS Error:")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(8.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SCalibrationDiagnosticsImageViewer::HandleRMSErrorTextBlock) .ColorAndOpacity(this, &SCalibrationDiagnosticsImageViewer::HandleRMSErrorColor) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(8.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ SNew(SButton) .OnClicked(this, &SCalibrationDiagnosticsImageViewer::OnDetectButtonClicked) .IsEnabled(this, &SCalibrationDiagnosticsImageViewer::IsDetectButtonEnabled) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FMetaHumanCalibrationStyle::Get().GetBrush("MetaHumanCalibration.Diagnostics.Icon")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(this, &SCalibrationDiagnosticsImageViewer::HandleDetectButtonText) ] ] ] ];
228 Операция — ChildSlot [ MainWidget.ToSharedRef() ]
233 Если (bShouldInitialize)
235   Вызывает ScrubberSlider->SetMinAndMaxValues(0.0f, ImageViewers[0]->GetImageNum() - 1)
237   Объявляет — TArray<FString> CameraNames;
238   Вызывает CameraNames.Add(CaptureData->ImageSequences[0].GetName())
239   Вызывает CameraNames.Add(CaptureData->ImageSequences[1].GetName())
241   Объявляет — TArray<FIntVector2> Dimensions;
242   Вызывает Dimensions.Add(ImageViewers[0]->GetImageSize())
243   Вызывает Dimensions.Add(ImageViewers[1]->GetImageSize())
245   Объявляет — static const FVector2D GridSize(4.0, 4.0);
246   Вызывает Calculator.Reset(new FMetaHumanCalibrationErrorCalculator(GridSize, CameraNames, Dimensions))
249 Вызывает SetCanTick(true)
251 Вызывает SetImages(0)
```

<a id="sym-268902"></a>

## SCalibrationDiagnosticsImageViewer::SetImages

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 254 · function

```
void SCalibrationDiagnosticsImageViewer::SetImages(int32 InFrameId)
```

AST · строки 254–262

```
256 Записывает в CurrentFrameId значение InFrameId
258 Перебор — for (TSharedPtr<SMetaHumanCalibrationSingleImageViewer> ImageViewer : ImageViewers)
260   Вызывает ImageViewer->ShowImage(CurrentFrameId)
```

<a id="sym-268903"></a>

## SCalibrationDiagnosticsImageViewer::UpdateState

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 264 · function

```
void SCalibrationDiagnosticsImageViewer::UpdateState()
```

AST · строки 264–270

```
266 Если (Calculator)
268   Вызывает Calculator->Invalidate()
```

<a id="sym-268904"></a>

## SCalibrationDiagnosticsImageViewer::ResetState

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 272 · function

```
void SCalibrationDiagnosticsImageViewer::ResetState()
```

AST · строки 272–282

```
274 Вызывает DetectedFrames.Empty()
275 Вызывает ScrubberSlider->RemoveFrameStates()
276 Вызывает ScrubberSlider->SetValue(0)
277 Если (Calculator)
279   Вызывает Calculator->Invalidate()
281 Записывает в PendingValueChange значение 0
```

<a id="sym-268905"></a>

## SCalibrationDiagnosticsImageViewer::OnClose

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 284 · function

```
void SCalibrationDiagnosticsImageViewer::OnClose()
```

Передаёт управление FMetaHumanCalibrationDiagnosticsCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает FMetaHumanCalibrationDiagnosticsCommands::Unregister()
```

<a id="sym-268906"></a>

## SCalibrationDiagnosticsImageViewer::OnAddOverlays

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 289 · function

```
void SCalibrationDiagnosticsImageViewer::OnAddOverlays(FBox2d InUvRegion,const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & OutLayerId,int32 InCameraIndex)
```

AST · строки 289–317

```
295 Если (!ImageViewers.IsValidIndex(InCameraIndex))
297   Завершает вызов без значения
300 Если (EnumHasAnyFlags(ShowViewOptions[InCameraIndex], EViewOptions::DetectedFeatures))
302   Операция — ++OutLayerId
303   Вызывает ShowDetectedFeatures(InUvRegion, InAllottedGeometry, OutDrawElements, OutLayerId, InCameraIndex)
306 Если (EnumHasAnyFlags(ShowViewOptions[InCameraIndex], EViewOptions::AreaOfInterests))
308   Операция — ++OutLayerId
309   Вызывает ShowAreaOfInterest(InUvRegion, InAllottedGeometry, OutDrawElements, OutLayerId, InCameraIndex)
312 Если (EnumHasAnyFlags(ShowViewOptions[InCameraIndex], EViewOptions::ErrorsPerBlock))
314   Операция — ++OutLayerId
315   Вызывает ShowGridMap(InUvRegion, InAllottedGeometry, OutDrawElements, OutLayerId, InCameraIndex)
```

<a id="sym-268907"></a>

## SCalibrationDiagnosticsImageViewer::OnImageClicked

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 319 · function

```
void SCalibrationDiagnosticsImageViewer::OnImageClicked(FVector2D InMousePoint,FBox2d InUvRegion,FVector2D InWidgetSize,int32 InCameraIndex)
```

AST · строки 319–348

```
321 Объявляет — using namespace UE::MetaHuman::Points;
323 Если (!DetectedFrames.Contains(CurrentFrameId))
325   Завершает вызов без значения
328 Объявляет — const FVector2D ImageSize = FVector2D(ImageViewers[InCameraIndex]->GetImageSize());
330 Объявляет — FVector2D MousePointOnImage = MapWidgetPointToTextureSpace(InMousePoint, InWidgetSize, InUvRegion, ImageSize);
331 Если (!FBox2d(FVector2D::ZeroVector, ImageSize).IsInside(MousePointOnImage))
333   Завершает вызов без значения
336 Объявляет — const FString& Name = CaptureData->ImageSequences[InCameraIndex]->GetName();
338 Объявляет — TArray<int32> BlockIndices = Calculator->GetBlockIndices(Name);
340 Перебор — for (int32 BlockIndex : BlockIndices)
342   Если (Calculator->GetBlock(Name, BlockIndex).IsInside(MousePointOnImage))
344     Вызывает Calculator->ToggleMarkBlock(Name, BlockIndex)
345     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-268908"></a>

## SCalibrationDiagnosticsImageViewer::ShowDetectedFeatures

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 350 · function

```
void SCalibrationDiagnosticsImageViewer::ShowDetectedFeatures(FBox2d InUVRegion,const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & OutLayerId,int32 InCameraIndex)
```

AST · строки 350–425

```
353 Объявляет — using namespace UE::MetaHuman::Points;
355 Если (!DetectedFrames.Contains(CurrentFrameId))
357   Завершает вызов без значения
360 Объявляет — FDetectedFeatures Features = FeatureDetector->GetDetectedFeatures(CurrentFrameId);
362 Если (!Features.IsValid())
364   Завершает вызов без значения
367 Объявляет — const FVector2D WidgetSize = InAllottedGeometry.GetLocalSize();
368 Объявляет — const FIntVector2 ImageSize = ImageViewers[InCameraIndex]->GetImageSize();
370 Объявляет — const FVector2D ImageSizeVector(ImageSize.X, ImageSize.Y);
372 Если (ImageSizeVector.IsZero())
374   Завершает вызов без значения
377 Объявляет — const TArray<FVector2D>& CameraPoints = Features.CameraPoints[InCameraIndex].Points;
378 Объявляет — const TArray<FVector2D>& ReprojectedPoints = Features.Points3dReprojected[InCameraIndex].Points;
380 Вызывает check(CameraPoints.Num() == ReprojectedPoints.Num())
382 Цикл — for (int32 PointIndex = 0; PointIndex < CameraPoints.Num(); ++PointIndex)
384   Объявляет — FVector2D ScaledCameraPoint = MapTexturePointToLocalWidgetSpace(CameraPoints[PointIndex], ImageSizeVector, InUVRegion, WidgetSize);
385   Объявляет — FVector2D ScaledReprojectedPoint = MapTexturePointToLocalWidgetSpace(ReprojectedPoints[PointIndex], ImageSizeVector, InUVRegion, WidgetSize);
387   Объявляет — double Scale = ScaledCameraPoint.X / CameraPoints[PointIndex].X;
389   Если (IsOutsideWidgetBounds(ScaledCameraPoint, WidgetSize) || IsOutsideWidgetBounds(ScaledReprojectedPoint, WidgetSize))
391     Переходит к следующей итерации — continue;
394   Объявляет — FSlateRect AreaOfInterest = Options->AreaOfInterestsForCameras[InCameraIndex].GetSlateRect();
396   Если (!AreaOfInterest.ContainsPoint(CameraPoints[PointIndex]) || !AreaOfInterest.ContainsPoint(ReprojectedPoints[PointIndex]))
399     Переходит к следующей итерации — continue;
402   Объявляет — FVector2D PointDiff = CameraPoints[PointIndex] - ReprojectedPoints[PointIndex];
403   Объявляет — double Error = FMath::Sqrt(PointDiff.X * PointDiff.X + PointDiff.Y * PointDiff.Y);
405   Объявляет — static constexpr float MinThickness = 1.0;
406   Объявляет — static constexpr float MaxThickness = 3.0;
407   Объявляет — static constexpr float BaselineThickness = 1.0;
408   Объявляет — float Thickness = FMath::Clamp(BaselineThickness / InUVRegion.GetSize().X, MinThickness, MaxThickness);
410   Объявляет — static constexpr float MinReprojectionError = FMetaHumanCalibrationErrorAnalysis::MinRMS;
411   Объявляет — FLinearColor HeatColor = HandleErrorColor(Error, MinReprojectionError, Options->ReprojectionErrorThreshold).GetSpecifiedColor();
413   Объявляет — TArray<FVector2D> LinePoints = { ScaledCameraPoint, ScaledReprojectedPoint };
414   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, OutLayerId, InAllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, HeatColor, true, Thickness )
```

<a id="sym-268909"></a>

## SCalibrationDiagnosticsImageViewer::ShowAreaOfInterest

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 427 · function

```
void SCalibrationDiagnosticsImageViewer::ShowAreaOfInterest(FBox2d InUVRegion,const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & OutLayerId,int32 InCameraIndex)
```

AST · строки 427–463

```
430 Объявляет — using namespace UE::MetaHuman::Points;
432 Объявляет — const FVector2D WidgetSize = InAllottedGeometry.GetLocalSize();
433 Объявляет — const FIntVector2 ImageSize = ImageViewers[InCameraIndex]->GetImageSize();
435 Объявляет — const FVector2D ImageSizeVector(ImageSize.X, ImageSize.Y);
437 Если (ImageSizeVector.IsZero())
439   Завершает вызов без значения
442 Объявляет — FSlateRect AreaOfInterest = Options->AreaOfInterestsForCameras[InCameraIndex].GetSlateRect();
445 Если (AreaOfInterest.GetTopLeft() == FVector2D::ZeroVector && AreaOfInterest.GetBottomRight() == ImageSizeVector)
448   Завершает вызов без значения
451 Объявляет — FVector2D ActualCellSize = MapTextureSizeToLocalWidgetSize(AreaOfInterest.GetTopLeft(), AreaOfInterest.GetSize(), ImageSizeVector, InUVRegion, WidgetSize);
452 Объявляет — FVector2D TopLeft = MapTexturePointToLocalWidgetSpace(AreaOfInterest.GetTopLeft(), ImageSizeVector, InUVRegion, WidgetSize);
454 Записывает в TopLeft значение FVector2D::Clamp(TopLeft, FVector2D::ZeroVector, WidgetSize)
456 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, OutLayerId, InAllottedGeometry.ToPaintGeometry(ActualCellSize, FSlateLayoutTransform(TopLeft)), FAppStyle::GetBrush(TEXT("MarqueeSelection")), ESlateDrawEffect::NoPixelSnapping )
```

<a id="sym-268910"></a>

## SCalibrationDiagnosticsImageViewer::ShowGridMap

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 465 · function

```
void SCalibrationDiagnosticsImageViewer::ShowGridMap(FBox2d InUVRegion,const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & OutLayerId,int32 InCameraIndex)
```

AST · строки 465–559

```
468 Объявляет — using namespace UE::MetaHuman::Points;
470 Объявляет — const FVector2D WidgetSize = InAllottedGeometry.GetLocalSize();
471 Объявляет — const FVector2D ImageSize = FVector2D(ImageViewers[InCameraIndex]->GetImageSize());
473 Объявляет — const FString& Name = CaptureData->ImageSequences[InCameraIndex]->GetName();
475 Объявляет — TArray<int32> BlockIndices = Calculator->GetBlockIndices(Name);
477 Перебор — for (int32 BlockIndex : BlockIndices)
479   Объявляет — const FBox2D Cell = Calculator->GetBlock(Name, BlockIndex);
481   Если (!Calculator->ContainsErrors(CurrentFrameId))
483     Переходит к следующей итерации — continue;
486   Объявляет — FMetaHumanCalibrationErrorCalculator::FErrors Errors = Calculator->GetErrorsForBlock(Name, BlockIndex, CurrentFrameId);
489   Объявляет — static FNumberFormattingOptions NumberFormattingOptions;
490   Записывает в NumberFormattingOptions.MaximumFractionalDigits значение 1
491   Записывает в NumberFormattingOptions.MinimumFractionalDigits значение 1
493   Если (Errors.Errors.IsEmpty())
495     Переходит к следующей итерации — continue;
498   Объявляет — FLinearColor Color = HandleErrorColor(Errors.RMSError, FMetaHumanCalibrationErrorAnalysis::MinRMS, Options->RMSErrorThreshold).GetSpecifiedColor();
499   Записывает в Color.A значение 0.2f
501   Объявляет — FVector2D ActualCellSize = MapTextureSizeToLocalWidgetSize(Cell.Min, Cell.GetSize(), ImageSize, InUVRegion, WidgetSize);
504   Объявляет — FVector2D BeginCellPoint = MapTexturePointToLocalWidgetSpace(Cell.Min, ImageSize, InUVRegion, WidgetSize);
507   Объявляет — FVector2D RealCellSize = MapRealTextureSizeToLocalWidgetSize(BeginCellPoint, Cell.GetSize(), ImageSize, InUVRegion, WidgetSize);
510   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, OutLayerId, InAllottedGeometry.ToPaintGeometry(ActualCellSize, FSlateLayoutTransform(FVector2D::Clamp(BeginCellPoint, FVector2D(0.0, 0.0), WidgetSize))), FCoreStyle::Get().GetBrush("WhiteBrush"), ESlateDrawEffect::NoPixelSnapping, Color )
519   Объявляет — FTextBuilder TextBuilder;
520   Вызывает TextBuilder.AppendLineFormat(FText::FromString(TEXT("RMS {0}px")), FText::AsNumber(Errors.RMSError, &NumberFormattingOptions))
522   Если (Calculator->IsBlockMarked(Name, BlockIndex))
524     Вызывает TextBuilder.AppendLineFormat(FText::FromString(TEXT("Mean {0}px")), FText::AsNumber(Errors.MeanError, &NumberFormattingOptions))
526     Вызывает TextBuilder.AppendLineFormat(FText::FromString(TEXT("Median {0}px")), FText::AsNumber(Errors.MedianError, &NumberFormattingOptions))
528     Вызывает TextBuilder.AppendLineFormat(FText::FromString(TEXT("Count {0}")), FText::AsNumber(Errors.Errors.Num(), &NumberFormattingOptions))
532   Объявляет — float Size = 6;
533   Объявляет — FFontOutlineSettings FontSettings(0, FLinearColor::White);
534   Объявляет — FSlateFontInfo FontInfo = FCoreStyle::GetDefaultFontStyle("Regular", Size, FontSettings);
536   Объявляет — FVector2D FontLocation = BeginCellPoint + (RealCellSize / 2);
538   Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
541   Объявляет — const FText Text = TextBuilder.ToText();
542   Объявляет — FVector2D FontSize = FontMeasure->Measure(Text, FontInfo);
544   Обновляет FontLocation.X операцией -= с FontSize.X / 2
545   Обновляет FontLocation.Y операцией -= с FontSize.Y / 2
547   Если (!IsOutsideWidgetBounds(FontLocation, WidgetSize) && !IsOutsideWidgetBounds(FontLocation + FontSize, WidgetSize))
550     Вызывает FSlateDrawElement::MakeText(OutDrawElements, OutLayerId, InAllottedGeometry.ToPaintGeometry(InAllottedGeometry.Size, FSlateLayoutTransform(FontLocation)), Text, FontInfo, ESlateDrawEffect::NoPixelSnapping, FLinearColor::White)
```

<a id="sym-268911"></a>

## SCalibrationDiagnosticsImageViewer::ImagesNotFoundVisibility

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 561 · function

```
EVisibility SCalibrationDiagnosticsImageViewer::ImagesNotFoundVisibility() const
```

AST · строки 561–570

```
563 Объявляет — bool bShouldPresentText = true;
564 Перебор — for (const TSharedPtr<SMetaHumanCalibrationSingleImageViewer>& ImageViewer : ImageViewers)
566   Обновляет bShouldPresentText операцией &= с (ImageViewer->GetImageNum() == 0)
569 Возвращает bShouldPresentText ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-268912"></a>

## SCalibrationDiagnosticsImageViewer::HandleDetectButtonText

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 572 · function

```
FText SCalibrationDiagnosticsImageViewer::HandleDetectButtonText() const
```

AST · строки 572–580

```
574 Если (DetectedFrames.Contains(CurrentFrameId))
576   Возвращает LOCTEXT("SimpleButtonDetected", "Features Detected")
579 Возвращает LOCTEXT("SimpleButtonDetect", "Detect Features")
```

<a id="sym-268913"></a>

## SCalibrationDiagnosticsImageViewer::OnDetectButtonClicked

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 582 · function

```
FReply SCalibrationDiagnosticsImageViewer::OnDetectButtonClicked()
```

AST · строки 582–592

```
584 Если (DetectedFrames.Contains(CurrentFrameId))
586   Возвращает FReply::Handled()
589 Вызывает DetectForFrame(CurrentFrameId)
591 Возвращает FReply::Handled()
```

<a id="sym-268914"></a>

## SCalibrationDiagnosticsImageViewer::DetectForFrame

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 594 · function

```
bool SCalibrationDiagnosticsImageViewer::DetectForFrame(int32 InFrame)
```

AST · строки 594–607

```
596 Объявляет — FDetectedFeatures Features = FeatureDetector->DetectFeatures(InFrame);
597 Если (!Features.IsValid())
599   Возвращает false
602 Вызывает CalculateErrors(InFrame)
603 Вызывает ScrubberSlider->SetFrameState(InFrame, EFrameState::Neutral)
604 Вызывает DetectedFrames.Add(InFrame)
606 Возвращает true
```

<a id="sym-268915"></a>

## SCalibrationDiagnosticsImageViewer::IsDetectButtonEnabled

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 609 · function

```
bool SCalibrationDiagnosticsImageViewer::IsDetectButtonEnabled() const
```

AST · строки 609–612

```
611 Возвращает !DetectedFrames.Contains(CurrentFrameId)
```

<a id="sym-268916"></a>

## SCalibrationDiagnosticsImageViewer::HandleMeanErrorTextBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 614 · function

```
FText SCalibrationDiagnosticsImageViewer::HandleMeanErrorTextBlock() const
```

AST · строки 614–623

```
616 Объявляет — double TotalMeanError = 0.0;
617 Если (CurrentFrameMean.IsSet())
619   Записывает в TotalMeanError значение CurrentFrameMean.GetValue()
622 Возвращает HandleErrorTextBlock(TotalMeanError)
```

<a id="sym-268917"></a>

## SCalibrationDiagnosticsImageViewer::HandleRMSErrorTextBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 625 · function

```
FText SCalibrationDiagnosticsImageViewer::HandleRMSErrorTextBlock() const
```

AST · строки 625–634

```
627 Объявляет — double TotalRMSError = 0.0;
628 Если (CurrentFrameRMS.IsSet())
630   Записывает в TotalRMSError значение CurrentFrameRMS.GetValue()
633 Возвращает HandleErrorTextBlock(TotalRMSError)
```

<a id="sym-268918"></a>

## SCalibrationDiagnosticsImageViewer::HandleRMSErrorColor

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 636 · function

```
FSlateColor SCalibrationDiagnosticsImageViewer::HandleRMSErrorColor() const
```

AST · строки 636–645

```
638 Объявляет — double TotalRMSError = 0.0;
639 Если (CurrentFrameRMS.IsSet())
641   Записывает в TotalRMSError значение CurrentFrameRMS.GetValue()
644 Возвращает HandleErrorColor(TotalRMSError, FMetaHumanCalibrationErrorAnalysis::MinRMS, Options->RMSErrorThreshold)
```

<a id="sym-268919"></a>

## SCalibrationDiagnosticsImageViewer::HandleErrorTextBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 647 · function

```
FText SCalibrationDiagnosticsImageViewer::HandleErrorTextBlock(double InError) const
```

AST · строки 647–654

```
649 Объявляет — FNumberFormattingOptions FormattingOptions;
650 Записывает в FormattingOptions.MaximumFractionalDigits значение 2
651 Записывает в FormattingOptions.MinimumFractionalDigits значение 2
653 Возвращает FText::AsNumber(InError, &FormattingOptions)
```

<a id="sym-268920"></a>

## SCalibrationDiagnosticsImageViewer::HandleErrorColor

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 656 · function

```
FSlateColor SCalibrationDiagnosticsImageViewer::HandleErrorColor(double InError,double InMinValue,double InThreshold) const
```

AST · строки 656–663

```
658 Объявляет — float Normalized = FMath::Clamp(FMath::GetRangePct(InMinValue, InThreshold, InError), 0.0, 1.0);
660 Объявляет — FLinearColor HeatColor = FLinearColor::LerpUsingHSV(FLinearColor::Green, FLinearColor::Red, Normalized);
662 Возвращает FSlateColor(HeatColor)
```

<a id="sym-268921"></a>

## SCalibrationDiagnosticsImageViewer::UpdateErrors

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 665 · function

```
void SCalibrationDiagnosticsImageViewer::UpdateErrors()
```

AST · строки 665–671

```
667 Перебор — for (int32 FrameIndex : DetectedFrames)
669   Вызывает CalculateErrors(FrameIndex)
```

<a id="sym-268922"></a>

## SCalibrationDiagnosticsImageViewer::CalculateErrors

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 673 · function

```
void SCalibrationDiagnosticsImageViewer::CalculateErrors(int32 InFrameIndex,bool bInUpdateUI)
```

AST · строки 673–692

```
675 Объявляет — FDetectedFeatures Features = FeatureDetector->GetDetectedFeatures(InFrameIndex);
677 Если (!Features.IsValid())
679   Завершает вызов без значения
682 Если (Calculator)
684   Вызывает Calculator->Update(Features)
686   Если (bInUpdateUI)
688     Записывает в CurrentFrameRMS значение Calculator->GetRMSErrorForFrame(InFrameIndex)
689     Записывает в CurrentFrameMean значение Calculator->GetMeanErrorForFrame(InFrameIndex)
```

<a id="sym-268923"></a>

## SCalibrationDiagnosticsImageViewer::Tick

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 694 · function

```
void SCalibrationDiagnosticsImageViewer::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 694–717

```
696 Если (PendingValueChange.IsSet())
698   Вызывает SetImages(PendingValueChange.GetValue())
699   Вызывает PendingValueChange.Reset()
701   Если (Calculator && Calculator->ContainsErrors(CurrentFrameId))
703     Записывает в CurrentFrameRMS значение Calculator->GetRMSErrorForFrame(CurrentFrameId)
704     Записывает в CurrentFrameMean значение Calculator->GetMeanErrorForFrame(CurrentFrameId)
706   Иначе
708     Вызывает CurrentFrameRMS.Reset()
709     Вызывает CurrentFrameMean.Reset()
713 Если (Calculator && !Calculator->ContainsErrors())
715   Вызывает UpdateErrors()
```

<a id="sym-268924"></a>

## SCalibrationDiagnosticsImageViewer::OnScrubberValueChanged

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 719 · function

```
void SCalibrationDiagnosticsImageViewer::OnScrubberValueChanged(float InValue)
```

AST · строки 719–723

```
721 Объявляет — int32 Value = FMath::Floor(InValue);
722 Записывает в PendingValueChange значение Value
```

<a id="sym-268925"></a>

## SCalibrationDiagnosticsImageViewer::GetViewToolbarWidget

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 725 · function

```
TSharedPtr<SWidget> SCalibrationDiagnosticsImageViewer::GetViewToolbarWidget(int32 InCameraIndex)
```

AST · строки 725–757

```
727 Вызывает check(CaptureData->ImageSequences.IsValidIndex(InCameraIndex))
729 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(CameraToolkitCommands[InCameraIndex], FMultiBoxCustomization::None);
730 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), TEXT("EditorViewportToolBar"))
731 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Visible)
733 Объявляет — const FText ViewTextName = InCameraIndex == 0 ? LOCTEXT("ViewA", "A") : LOCTEXT("ViewB", "B");
734 Объявляет — const FName ViewName = *ViewTextName.ToString();
736 Объявляет — const FMetaHumanCalibrationDiagnosticsCommands& Commands = FMetaHumanCalibrationDiagnosticsCommands::Get();
738 Вызывает ToolbarBuilder.BeginSection(ViewName)
740 Вызывает ToolbarBuilder.AddToolBarButton(Commands.SelectAreaOfInterest, NAME_None, FText(), Commands.SelectAreaOfInterest->GetDescription(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.SelectMode"))
746 Объявляет — TSharedRef<SEditorViewportToolbarMenu> ViewDisplayOptionsDropdownMenu = SNew(SEditorViewportToolbarMenu) .ToolTipText(FText::Format(LOCTEXT("CalibDiagViewDisplayOptionsMenuToolTip", "Display Options for View {0}"), { ViewTextName })) .Label(FText::Format(LOCTEXT("CalibDiagViewDisplayOptionsMenu", "{0}"), { ViewTextName })) .OnGetMenuContent(this, &SCalibrationDiagnosticsImageViewer::FillDisplayOptionsForViewMenu, InCameraIndex);
751 Объявляет — TSharedPtr<FUICommandList> CommandList = CameraToolkitCommands[InCameraIndex];
752 Вызывает ToolbarBuilder.AddWidget(ViewDisplayOptionsDropdownMenu)
754 Вызывает ToolbarBuilder.EndSection()
756 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-268926"></a>

## SCalibrationDiagnosticsImageViewer::FillDisplayOptionsForViewMenu

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 759 · function

```
TSharedRef<SWidget> SCalibrationDiagnosticsImageViewer::FillDisplayOptionsForViewMenu(int32 InCameraIndex)
```

AST · строки 759–782

```
761 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
762 Объявляет — TSharedPtr<FUICommandList> CommandList = CameraToolkitCommands[InCameraIndex];
763 Объявляет — FMenuBuilder MenuBuilder{ bShouldCloseWindowAfterMenuSelection, CommandList };
765 Объявляет — const FMetaHumanCalibrationDiagnosticsCommands& Commands = FMetaHumanCalibrationDiagnosticsCommands::Get();
767 Вызывает MenuBuilder.BeginSection(TEXT("ViewControlExtensionSection"), LOCTEXT("Diag_ViewControlExtensionSectionLabel", "Control"))
769 Вызывает MenuBuilder.AddMenuEntry(Commands.ResetView)
771 Вызывает MenuBuilder.EndSection()
773 Вызывает MenuBuilder.BeginSection(TEXT("DiagnosticsExtensionSection"), LOCTEXT("Diag_DiagnosticsExtensionSectionLabel", "Diagnostics"))
775 Вызывает MenuBuilder.AddMenuEntry(Commands.TogglePoints)
776 Вызывает MenuBuilder.AddMenuEntry(Commands.TogglePerBlockErrors)
777 Вызывает MenuBuilder.AddMenuEntry(Commands.ToggleAreaOfInterest)
779 Вызывает MenuBuilder.EndSection()
781 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-268927"></a>

## SCalibrationDiagnosticsImageViewer::RegisterCommandHandlers

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 784 · function

```
void SCalibrationDiagnosticsImageViewer::RegisterCommandHandlers()
```

AST · строки 784–818

```
786 Если (CameraToolkitCommands.IsEmpty())
788   Завершает вызов без значения
791 Объявляет — FMetaHumanCalibrationDiagnosticsCommands& Commands = FMetaHumanCalibrationDiagnosticsCommands::Get();
793 Цикл — for (int32 Index = 0; Index < UE::MetaHuman::Private::ExpectedNumberOfCameras; ++Index)
795   Вызывает CameraToolkitCommands[Index]->MapAction(Commands.SelectAreaOfInterest, FExecuteAction::CreateSP(this, &SCalibrationDiagnosticsImageViewer::StartAreaOfInterestSelection, Index))
798   Вызывает CameraToolkitCommands[Index]->MapAction(Commands.ResetView, FExecuteAction::CreateSP(this, &SCalibrationDiagnosticsImageViewer::ResetView, Index))
801   Вызывает CameraToolkitCommands[Index]->MapAction(Commands.TogglePoints, FExecuteAction::CreateSP(this, &SCalibrationDiagnosticsImageViewer::ToggleView, Index, EViewOptions::DetectedFeatures), nullptr, FGetActionCheckState::CreateSP(this, &SCalibrationDiagnosticsImageViewer::IsViewToggled, Index, EViewOptions::DetectedFeatures))
806   Вызывает CameraToolkitCommands[Index]->MapAction(Commands.TogglePerBlockErrors, FExecuteAction::CreateSP(this, &SCalibrationDiagnosticsImageViewer::ToggleView, Index, EViewOptions::ErrorsPerBlock), nullptr, FGetActionCheckState::CreateSP(this, &SCalibrationDiagnosticsImageViewer::IsViewToggled, Index, EViewOptions::ErrorsPerBlock))
811   Вызывает CameraToolkitCommands[Index]->MapAction(Commands.ToggleAreaOfInterest, FExecuteAction::CreateSP(this, &SCalibrationDiagnosticsImageViewer::ToggleView, Index, EViewOptions::AreaOfInterests), nullptr, FGetActionCheckState::CreateSP(this, &SCalibrationDiagnosticsImageViewer::IsViewToggled, Index, EViewOptions::AreaOfInterests))
816   Вызывает ShowViewOptions.Add(Index, EViewOptions::All)
```

<a id="sym-268928"></a>

## SCalibrationDiagnosticsImageViewer::StartAreaOfInterestSelection

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 820 · function

```
void SCalibrationDiagnosticsImageViewer::StartAreaOfInterestSelection(int32 InCameraIndex)
```

AST · строки 820–827

```
822 Вызывает check(ImageViewers.IsValidIndex(InCameraIndex))
824 Объявляет — SMetaHumanCalibrationSingleImageViewer::FAreaSelectionEnded SelectionEnded = SMetaHumanCalibrationSingleImageViewer::FAreaSelectionEnded::CreateSP(this, &SCalibrationDiagnosticsImageViewer::UpdateAfterSelection, InCameraIndex);
826 Вызывает ImageViewers[InCameraIndex]->StartSelecting(MoveTemp(SelectionEnded))
```

<a id="sym-268929"></a>

## SCalibrationDiagnosticsImageViewer::UpdateAfterSelection

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 829 · function

```
void SCalibrationDiagnosticsImageViewer::UpdateAfterSelection(FSlateRect InSlateRect,FBox2d InUvRegion,FVector2D InWidgetSize,int32 InCameraIndex)
```

AST · строки 829–850

```
831 Объявляет — using namespace UE::MetaHuman::Points;
833 Вызывает check(Options->AreaOfInterestsForCameras.IsValidIndex(InCameraIndex))
834 Вызывает check(ImageViewers.IsValidIndex(InCameraIndex))
836 Объявляет — FVector2D TextureSize = FVector2D(ImageViewers[InCameraIndex]->GetImageSize());
838 Объявляет — FVector2D TopLeft = MapWidgetPointToTextureSpace(InSlateRect.GetTopLeft(), InWidgetSize, InUvRegion, TextureSize);
839 Объявляет — FVector2D BottomRight = MapWidgetPointToTextureSpace(InSlateRect.GetBottomRight(), InWidgetSize, InUvRegion, TextureSize);
841 Записывает в TopLeft значение FVector2D::Clamp(TopLeft, FVector2D::ZeroVector, TextureSize)
842 Записывает в BottomRight значение FVector2D::Clamp(BottomRight, FVector2D::ZeroVector, TextureSize)
844 Записывает в Options->AreaOfInterestsForCameras[InCameraIndex].TopLeft значение MoveTemp(TopLeft)
845 Записывает в Options->AreaOfInterestsForCameras[InCameraIndex].BottomRight значение MoveTemp(BottomRight)
847 Вызывает Calculator->SetAreaOfInterestForCamera(CaptureData->ImageSequences[InCameraIndex].GetName(), Options->AreaOfInterestsForCameras[InCameraIndex].GetBox2D())
849 Вызывает Calculator->Invalidate()
```

<a id="sym-268930"></a>

## SCalibrationDiagnosticsImageViewer::ResetView

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 852 · function

```
void SCalibrationDiagnosticsImageViewer::ResetView(int32 InCameraIndex)
```

AST · строки 852–856

```
854 Вызывает check(ImageViewers.IsValidIndex(InCameraIndex))
855 Вызывает ImageViewers[InCameraIndex]->ResetView()
```

<a id="sym-268931"></a>

## SCalibrationDiagnosticsImageViewer::ToggleView

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 858 · function

```
void SCalibrationDiagnosticsImageViewer::ToggleView(int32 InIndex,EViewOptions InView)
```

AST · строки 858–868

```
860 Если (EnumHasAnyFlags(ShowViewOptions[InIndex], InView))
862   Вызывает EnumRemoveFlags(ShowViewOptions[InIndex], InView)
864 Иначе
866   Вызывает EnumAddFlags(ShowViewOptions[InIndex], InView)
```

<a id="sym-268932"></a>

## SCalibrationDiagnosticsImageViewer::IsViewToggled

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 870 · function

```
ECheckBoxState SCalibrationDiagnosticsImageViewer::IsViewToggled(int32 InIndex,EViewOptions InView) const
```

AST · строки 870–873

```
872 Возвращает EnumHasAnyFlags(ShowViewOptions[InIndex], InView) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-268933"></a>

## SCalibrationDiagnosticsImageViewer::OnKeyUp

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.cpp, строка 875 · function

```
FReply SCalibrationDiagnosticsImageViewer::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 875–889

```
877 Объявляет — bool bIsHandled = true;
878 Цикл — for (int32 CameraIndex = 0; CameraIndex < ImageViewers.Num(); ++CameraIndex)
880   Записывает в bIsHandled значение bIsHandled && CameraToolkitCommands[CameraIndex]->ProcessCommandBindings(InKeyEvent)
883 Если (bIsHandled)
885   Возвращает FReply::Handled()
888 Возвращает SWidget::OnKeyUp(MyGeometry, InKeyEvent)
```

<a id="sym-268934"></a>

## IFeatureDetector::~IFeatureDetector

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 21 · prototype

```
IFeatureDetector::~IFeatureDetector()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-268935"></a>

## IFeatureDetector::GetDetectedFeatures

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 23 · prototype

```
FDetectedFeatures IFeatureDetector::GetDetectedFeatures(int32 InFrameId)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268936"></a>

## IFeatureDetector::DetectFeatures

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 24 · prototype

```
FDetectedFeatures IFeatureDetector::DetectFeatures(int32 InFrameId)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-268937"></a>

## SCalibrationDiagnosticsImageViewer::SLATE_BEGIN_ARGS

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 30 · function

```
SCalibrationDiagnosticsImageViewer::SLATE_BEGIN_ARGS(SCalibrationDiagnosticsImageViewer)
```

AST · строки 30–35

```
31 Инициализирует — : _FootageCaptureData(nullptr) , _Options(nullptr) , _FeatureDetector()
34 Пустое тело функции.
```

<a id="sym-268938"></a>

## SCalibrationDiagnosticsImageViewer::SLATE_ARGUMENT

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 36 · prototype

```
SCalibrationDiagnosticsImageViewer::SLATE_ARGUMENT(UFootageCaptureData *,FootageCaptureData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-268939"></a>

## SCalibrationDiagnosticsImageViewer::SetImages

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 43 · prototype

```
void SCalibrationDiagnosticsImageViewer::SetImages(int32 InFrameId)
```

[Разбор связанной реализации](symbols-0269.md#sym-268902)

<a id="sym-268940"></a>

## SCalibrationDiagnosticsImageViewer::UpdateState

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 45 · prototype

```
void SCalibrationDiagnosticsImageViewer::UpdateState()
```

[Разбор связанной реализации](symbols-0269.md#sym-268903)

<a id="sym-268941"></a>

## SCalibrationDiagnosticsImageViewer::ResetState

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 46 · prototype

```
void SCalibrationDiagnosticsImageViewer::ResetState()
```

[Разбор связанной реализации](symbols-0269.md#sym-268904)

<a id="sym-268942"></a>

## SCalibrationDiagnosticsImageViewer::OnClose

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 47 · prototype

```
void SCalibrationDiagnosticsImageViewer::OnClose()
```

[Разбор связанной реализации](symbols-0269.md#sym-268905)

<a id="sym-268943"></a>

## SCalibrationDiagnosticsImageViewer::OnAddOverlays

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 51 · prototype

```
void SCalibrationDiagnosticsImageViewer::OnAddOverlays(FBox2d InUvRegion,const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & OutLayerId,int32 InCameraIndex)
```

[Разбор связанной реализации](symbols-0269.md#sym-268906)

<a id="sym-268944"></a>

## SCalibrationDiagnosticsImageViewer::OnImageClicked

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 56 · prototype

```
void SCalibrationDiagnosticsImageViewer::OnImageClicked(FVector2D InMousePoint,FBox2d InUvRegion,FVector2D InWidgetSize,int32 InCameraIndex)
```

[Разбор связанной реализации](symbols-0269.md#sym-268907)

<a id="sym-268945"></a>

## SCalibrationDiagnosticsImageViewer::ShowDetectedFeatures

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 58 · prototype

```
void SCalibrationDiagnosticsImageViewer::ShowDetectedFeatures(FBox2d InUVRegion,const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & OutLayerId,int32 InCameraIndex)
```

[Разбор связанной реализации](symbols-0269.md#sym-268908)

<a id="sym-268946"></a>

## SCalibrationDiagnosticsImageViewer::ShowAreaOfInterest

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 60 · prototype

```
void SCalibrationDiagnosticsImageViewer::ShowAreaOfInterest(FBox2d InUVRegion,const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & OutLayerId,int32 InCameraIndex)
```

[Разбор связанной реализации](symbols-0269.md#sym-268909)

<a id="sym-268947"></a>

## SCalibrationDiagnosticsImageViewer::ShowGridMap

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 62 · prototype

```
void SCalibrationDiagnosticsImageViewer::ShowGridMap(FBox2d InUVRegion,const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & OutLayerId,int32 InCameraIndex)
```

[Разбор связанной реализации](symbols-0269.md#sym-268910)

<a id="sym-268948"></a>

## SCalibrationDiagnosticsImageViewer::ImagesNotFoundVisibility

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 65 · prototype

```
EVisibility SCalibrationDiagnosticsImageViewer::ImagesNotFoundVisibility() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268911)

<a id="sym-268949"></a>

## SCalibrationDiagnosticsImageViewer::UpdateErrors

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 67 · prototype

```
void SCalibrationDiagnosticsImageViewer::UpdateErrors()
```

[Разбор связанной реализации](symbols-0269.md#sym-268921)

<a id="sym-268950"></a>

## SCalibrationDiagnosticsImageViewer::CalculateErrors

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 68 · prototype

```
void SCalibrationDiagnosticsImageViewer::CalculateErrors(int32 InFrameIndex,bool bInUpdateUI=true)
```

[Разбор связанной реализации](symbols-0269.md#sym-268922)

<a id="sym-268951"></a>

## SCalibrationDiagnosticsImageViewer::Tick

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 70 · prototype

```
void SCalibrationDiagnosticsImageViewer::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0269.md#sym-268923)

<a id="sym-268952"></a>

## SCalibrationDiagnosticsImageViewer::OnScrubberValueChanged

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 72 · prototype

```
void SCalibrationDiagnosticsImageViewer::OnScrubberValueChanged(float InValue)
```

[Разбор связанной реализации](symbols-0269.md#sym-268924)

<a id="sym-268953"></a>

## SCalibrationDiagnosticsImageViewer::HandleDetectButtonText

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 74 · prototype

```
FText SCalibrationDiagnosticsImageViewer::HandleDetectButtonText() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268912)

<a id="sym-268954"></a>

## SCalibrationDiagnosticsImageViewer::OnDetectButtonClicked

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 75 · prototype

```
FReply SCalibrationDiagnosticsImageViewer::OnDetectButtonClicked()
```

[Разбор связанной реализации](symbols-0269.md#sym-268913)

<a id="sym-268955"></a>

## SCalibrationDiagnosticsImageViewer::DetectForFrame

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 76 · prototype

```
bool SCalibrationDiagnosticsImageViewer::DetectForFrame(int32 InFrame)
```

[Разбор связанной реализации](symbols-0269.md#sym-268914)

<a id="sym-268956"></a>

## SCalibrationDiagnosticsImageViewer::IsDetectButtonEnabled

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 77 · prototype

```
bool SCalibrationDiagnosticsImageViewer::IsDetectButtonEnabled() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268915)

<a id="sym-268957"></a>

## SCalibrationDiagnosticsImageViewer::HandleMeanErrorTextBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 79 · prototype

```
FText SCalibrationDiagnosticsImageViewer::HandleMeanErrorTextBlock() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268916)

<a id="sym-268958"></a>

## SCalibrationDiagnosticsImageViewer::HandleRMSErrorTextBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 80 · prototype

```
FText SCalibrationDiagnosticsImageViewer::HandleRMSErrorTextBlock() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268917)

<a id="sym-268959"></a>

## SCalibrationDiagnosticsImageViewer::HandleRMSErrorColor

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 81 · prototype

```
FSlateColor SCalibrationDiagnosticsImageViewer::HandleRMSErrorColor() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268918)

<a id="sym-268960"></a>

## SCalibrationDiagnosticsImageViewer::HandleErrorTextBlock

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 82 · prototype

```
FText SCalibrationDiagnosticsImageViewer::HandleErrorTextBlock(double InError) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268919)

<a id="sym-268961"></a>

## SCalibrationDiagnosticsImageViewer::HandleErrorColor

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 83 · prototype

```
FSlateColor SCalibrationDiagnosticsImageViewer::HandleErrorColor(double InError,double InMinValue,double InThreshold) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268920)

<a id="sym-268962"></a>

## SCalibrationDiagnosticsImageViewer::GetViewToolbarWidget

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 85 · prototype

```
TSharedPtr<SWidget> SCalibrationDiagnosticsImageViewer::GetViewToolbarWidget(int32 InCameraIndex)
```

[Разбор связанной реализации](symbols-0269.md#sym-268925)

<a id="sym-268963"></a>

## SCalibrationDiagnosticsImageViewer::FillDisplayOptionsForViewMenu

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 86 · prototype

```
TSharedRef<SWidget> SCalibrationDiagnosticsImageViewer::FillDisplayOptionsForViewMenu(int32 InCameraIndex)
```

[Разбор связанной реализации](symbols-0269.md#sym-268926)

<a id="sym-268964"></a>

## SCalibrationDiagnosticsImageViewer::RegisterCommandHandlers

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 87 · prototype

```
void SCalibrationDiagnosticsImageViewer::RegisterCommandHandlers()
```

[Разбор связанной реализации](symbols-0269.md#sym-268927)

<a id="sym-268965"></a>

## SCalibrationDiagnosticsImageViewer::FRIEND_ENUM_CLASS_FLAGS

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 99 · prototype

```
SCalibrationDiagnosticsImageViewer::FRIEND_ENUM_CLASS_FLAGS(EViewOptions)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-268966"></a>

## SCalibrationDiagnosticsImageViewer::StartAreaOfInterestSelection

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 101 · prototype

```
void SCalibrationDiagnosticsImageViewer::StartAreaOfInterestSelection(int32 InCameraIndex)
```

[Разбор связанной реализации](symbols-0269.md#sym-268928)

<a id="sym-268967"></a>

## SCalibrationDiagnosticsImageViewer::UpdateAfterSelection

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 102 · prototype

```
void SCalibrationDiagnosticsImageViewer::UpdateAfterSelection(FSlateRect InSlateRect,FBox2d InUvRegion,FVector2D InWidgetSize,int32 InCameraIndex)
```

[Разбор связанной реализации](symbols-0269.md#sym-268929)

<a id="sym-268968"></a>

## SCalibrationDiagnosticsImageViewer::ResetView

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 103 · prototype

```
void SCalibrationDiagnosticsImageViewer::ResetView(int32 InCameraIndex)
```

[Разбор связанной реализации](symbols-0269.md#sym-268930)

<a id="sym-268969"></a>

## SCalibrationDiagnosticsImageViewer::ToggleView

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 104 · prototype

```
void SCalibrationDiagnosticsImageViewer::ToggleView(int32 InIndex,EViewOptions InView)
```

[Разбор связанной реализации](symbols-0269.md#sym-268931)

<a id="sym-268970"></a>

## SCalibrationDiagnosticsImageViewer::IsViewToggled

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 105 · prototype

```
ECheckBoxState SCalibrationDiagnosticsImageViewer::IsViewToggled(int32 InIndex,EViewOptions InView) const
```

[Разбор связанной реализации](symbols-0269.md#sym-268932)

<a id="sym-268971"></a>

## SCalibrationDiagnosticsImageViewer::OnKeyUp

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsImageViewer.h, строка 107 · prototype

```
FReply SCalibrationDiagnosticsImageViewer::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0269.md#sym-268933)

<a id="sym-268972"></a>

## SCalibrationDiagnosticsWindow::Construct

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.cpp, строка 29 · function

```
void SCalibrationDiagnosticsWindow::Construct(const FArguments & InArgs,const TSharedPtr<SWindow> & InOwningWindow,const TSharedRef<SDockTab> & InOwningTab)
```

AST · строки 29–87

```
31 Вызывает FeatureMatcher.Reset(NewObject<UMetaHumanRobustFeatureMatcher>())
32 Вызывает check(FeatureMatcher.Get())
34 Вызывает CaptureData.Reset(InArgs._FootageCaptureData)
35 Вызывает check(CaptureData)
37 Вызывает Options.Reset(NewObject<UMetaHumanCalibrationDiagnosticsOptions>())
39 Если (CaptureData->CameraCalibrations.IsValidIndex(0))
41   Записывает в Options->CameraCalibration значение CaptureData->CameraCalibrations[0]
44 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(InOwningTab)
46 Объявляет — const TSharedRef<FWorkspaceItem> TargetSetsWorkspaceMenuCategory = TabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("CalibrationDiagnosticsWorkspaceMenuCategory", "Calibration Diagnostics"));
48 Вызывает RegisterImageViewerTabSpawner(TabManager.ToSharedRef(), TargetSetsWorkspaceMenuCategory)
49 Вызывает RegisterOptionsTabSpawner(TabManager.ToSharedRef(), TargetSetsWorkspaceMenuCategory)
51 Записывает в bIsFeatureDetectorInitialized значение FeatureMatcher->Init(CaptureData.Get(), Options.Get())
53 Объявляет — const auto& PersistLayout = [](const TSharedRef<FTabManager::FLayout>& LayoutToSave) { FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, LayoutToSave); };
58 Вызывает TabManager->SetOnPersistLayout(FTabManager::FOnPersistLayout::CreateLambda(PersistLayout))
60 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("CalibrationDiagnostics") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetHideTabWell(false) ->SetSizeCoefficient(0.75) ->AddTab(UE::MetaHuman::Private::ImageViewerTabName, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.25) ->SetHideTabWell(false) ->AddTab(UE::MetaHuman::Private::OptionsTabName, ETabState::OpenedTab) ) );
81 Операция — ChildSlot [ TabManager->RestoreFrom(Layout, InOwningWindow).ToSharedRef() ]
86 Вызывает SetImages(0)
```

<a id="sym-268973"></a>

## SCalibrationDiagnosticsWindow::Construct::__anon8ea2328c0102

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.cpp, строка 54 · function

```
SCalibrationDiagnosticsWindow::Construct::__anon8ea2328c0102(const TSharedRef<FTabManager::FLayout>& LayoutToSave)
```

Лямбда AST · строки 54–56

```
53 Захват лямбды — []
55 Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, LayoutToSave)
```

<a id="sym-268974"></a>

## SCalibrationDiagnosticsWindow::SetImages

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.cpp, строка 89 · function

```
void SCalibrationDiagnosticsWindow::SetImages(int32 InFrameId)
```

Передаёт управление ImageViewer->SetImages с аргументами InFrameId. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает ImageViewer->SetImages(InFrameId)
```

<a id="sym-268975"></a>

## SCalibrationDiagnosticsWindow::OnClose

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.cpp, строка 94 · function

```
void SCalibrationDiagnosticsWindow::OnClose()
```

Передаёт управление ImageViewer->OnClose без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает ImageViewer->OnClose()
```

<a id="sym-268976"></a>

## SCalibrationDiagnosticsWindow::OnFinishedChangingProperties

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.cpp, строка 99 · function

```
void SCalibrationDiagnosticsWindow::OnFinishedChangingProperties(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 99–137

```
101 Если (InPropertyChangedEvent.Property == nullptr)
103   Завершает вызов без значения
106 Если (InPropertyChangedEvent.MemberProperty != nullptr)
109   Объявляет — const FName MemberPropertyName(InPropertyChangedEvent.MemberProperty->GetFName());
111   Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanCalibrationDiagnosticsOptions, AreaOfInterestsForCameras))
113     Вызывает ImageViewer->UpdateState()
114     Завершает вызов без значения
118 Объявляет — const FName PropertyName(InPropertyChangedEvent.Property->GetFName());
119 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanCalibrationDiagnosticsOptions, FeatureMatchErrorThreshold) || PropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanCalibrationDiagnosticsOptions, CameraCalibration))
122   Если (FeatureMatcher)
124     Вызывает FeatureMatcher->MarkAsGarbage()
127   Вызывает FeatureMatcher.Reset(NewObject<UMetaHumanRobustFeatureMatcher>())
128   Записывает в bIsFeatureDetectorInitialized значение false
130   Если (Options->CameraCalibration != nullptr)
132     Записывает в bIsFeatureDetectorInitialized значение FeatureMatcher->Init(CaptureData.Get(), Options.Get())
135   Вызывает ImageViewer->ResetState()
```

<a id="sym-268977"></a>

## SCalibrationDiagnosticsWindow::RegisterImageViewerTabSpawner

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.cpp, строка 139 · function

```
void SCalibrationDiagnosticsWindow::RegisterImageViewerTabSpawner(TSharedRef<FTabManager> InTabManager,const TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

AST · строки 139–167

```
141 Объявляет — const auto& ImageViewerTabSpawner = [this](const FSpawnTabArgs& SpawnTabArgs) -> TSharedRef<SDockTab> { const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("ImageViewerTabLabel", "Image Viewer")) .CanEverClose(false) .OnCanCloseTab_Lambda([]() { return false; }); ImageViewer = SNew(SCalibrationDiagnosticsImageViewer) .FootageCaptureData(CaptureData.Get()) .Options(Options.Get()) .FeatureDetector(AsSharedSubobject(this)); DockTab->SetContent( ImageViewer.ToSharedRef() ); return DockTab; };
163 Объявляет — FTabSpawnerEntry& TabSpawnerEntry = InTabManager->RegisterTabSpawner(UE::MetaHuman::Private::ImageViewerTabName, FOnSpawnTab::CreateLambda(ImageViewerTabSpawner)) .SetDisplayName(LOCTEXT("ImageViewerTabSpawner", "Image Viewer"));
166 Вызывает InWorkspaceItem->AddItem(TabSpawnerEntry.AsShared())
```

<a id="sym-268978"></a>

## SCalibrationDiagnosticsWindow::RegisterImageViewerTabSpawner::__anon8ea2328c0202

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.cpp, строка 142 · function

```
TSharedRef<SDockTab> SCalibrationDiagnosticsWindow::RegisterImageViewerTabSpawner::__anon8ea2328c0202(const FSpawnTabArgs& SpawnTabArgs)
```

Лямбда AST · строки 142–161

```
141 Захват лямбды — [this]
143 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("ImageViewerTabLabel", "Image Viewer")) .CanEverClose(false) .OnCanCloseTab_Lambda([]() { return false; });
151 Записывает в ImageViewer значение SNew(SCalibrationDiagnosticsImageViewer) .FootageCaptureData(CaptureData.Get()) .Options(Options.Get()) .FeatureDetector(AsSharedSubobject(this))
156 Вызывает DockTab->SetContent( ImageViewer.ToSharedRef() )
160 Возвращает DockTab
```

<a id="sym-268979"></a>

## SCalibrationDiagnosticsWindow::RegisterImageViewerTabSpawner::__anon8ea2328c0202::__anon8ea2328c0302

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.cpp, строка 147 · function

```
SCalibrationDiagnosticsWindow::RegisterImageViewerTabSpawner::__anon8ea2328c0202::__anon8ea2328c0302()
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — []
148 Возвращает false
```

<a id="sym-268980"></a>

## SCalibrationDiagnosticsWindow::RegisterOptionsTabSpawner

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.cpp, строка 169 · function

```
void SCalibrationDiagnosticsWindow::RegisterOptionsTabSpawner(TSharedRef<FTabManager> InTabManager,const TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

AST · строки 169–196

```
171 Объявляет — const auto& OptionsTabSpawner = [this](const FSpawnTabArgs& SpawnTabArgs) -> TSharedRef<SDockTab> { const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("OptionsTabLabel", "Options")) .CanEverClose(false) .OnCanCloseTab_Lambda([]() { return false; }); OptionsViewer = SNew(SMetaHumanCalibrationOptionsWidget) .Object(Options.Get()) .OnObjectChanged(this, &SCalibrationDiagnosticsWindow::OnFinishedChangingProperties); DockTab->SetContent( OptionsViewer.ToSharedRef() ); return DockTab; };
192 Объявляет — FTabSpawnerEntry& TabSpawnerEntry = InTabManager->RegisterTabSpawner(UE::MetaHuman::Private::OptionsTabName, FOnSpawnTab::CreateLambda(OptionsTabSpawner)) .SetDisplayName(LOCTEXT("OptionsTabSpawner", "Options"));
195 Вызывает InWorkspaceItem->AddItem(TabSpawnerEntry.AsShared())
```

<a id="sym-268981"></a>

## SCalibrationDiagnosticsWindow::RegisterOptionsTabSpawner::__anon8ea2328c0402

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.cpp, строка 172 · function

```
TSharedRef<SDockTab> SCalibrationDiagnosticsWindow::RegisterOptionsTabSpawner::__anon8ea2328c0402(const FSpawnTabArgs& SpawnTabArgs)
```

Лямбда AST · строки 172–190

```
171 Захват лямбды — [this]
173 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("OptionsTabLabel", "Options")) .CanEverClose(false) .OnCanCloseTab_Lambda([]() { return false; });
181 Записывает в OptionsViewer значение SNew(SMetaHumanCalibrationOptionsWidget) .Object(Options.Get()) .OnObjectChanged(this, &SCalibrationDiagnosticsWindow::OnFinishedChangingProperties)
185 Вызывает DockTab->SetContent( OptionsViewer.ToSharedRef() )
189 Возвращает DockTab
```

<a id="sym-268982"></a>

## SCalibrationDiagnosticsWindow::RegisterOptionsTabSpawner::__anon8ea2328c0402::__anon8ea2328c0502

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.cpp, строка 177 · function

```
SCalibrationDiagnosticsWindow::RegisterOptionsTabSpawner::__anon8ea2328c0402::__anon8ea2328c0502()
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — []
178 Возвращает false
```

<a id="sym-268983"></a>

## SCalibrationDiagnosticsWindow::GetDetectedFeatures

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.cpp, строка 198 · function

```
FDetectedFeatures SCalibrationDiagnosticsWindow::GetDetectedFeatures(int32 InFrameId)
```

AST · строки 198–206

```
200 Если (!bIsFeatureDetectorInitialized)
202   Возвращает FDetectedFeatures()
205 Возвращает FeatureMatcher->GetFeatures(InFrameId)
```

<a id="sym-268984"></a>

## SCalibrationDiagnosticsWindow::DetectFeatures

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.cpp, строка 208 · function

```
FDetectedFeatures SCalibrationDiagnosticsWindow::DetectFeatures(int32 InFrameId)
```

AST · строки 208–229

```
210 Если (!bIsFeatureDetectorInitialized)
212   Возвращает FDetectedFeatures()
215 Объявляет — FDetectedFeatures DetectedFeatures = FeatureMatcher->GetFeatures(InFrameId);
218 Если (DetectedFeatures.IsValid())
220   Возвращает DetectedFeatures
223 Если (!FeatureMatcher->DetectFeatures(InFrameId))
225   Возвращает FDetectedFeatures()
228 Возвращает FeatureMatcher->GetFeatures(InFrameId)
```

<a id="sym-268985"></a>

## SCalibrationDiagnosticsWindow::SLATE_BEGIN_ARGS

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.h, строка 22 · function

```
SCalibrationDiagnosticsWindow::SLATE_BEGIN_ARGS(SCalibrationDiagnosticsWindow)
```

AST · строки 22–25

```
23 Инициализирует — : _FootageCaptureData(nullptr)
24 Пустое тело функции.
```

<a id="sym-268986"></a>

## SCalibrationDiagnosticsWindow::SLATE_ARGUMENT

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.h, строка 26 · prototype

```
SCalibrationDiagnosticsWindow::SLATE_ARGUMENT(UFootageCaptureData *,FootageCaptureData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-268987"></a>

## SCalibrationDiagnosticsWindow::SetImages

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.h, строка 31 · prototype

```
void SCalibrationDiagnosticsWindow::SetImages(int32 InFrameId)
```

[Разбор связанной реализации](symbols-0269.md#sym-268974)

<a id="sym-268988"></a>

## SCalibrationDiagnosticsWindow::OnClose

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.h, строка 33 · prototype

```
void SCalibrationDiagnosticsWindow::OnClose()
```

[Разбор связанной реализации](symbols-0269.md#sym-268975)

<a id="sym-268989"></a>

## SCalibrationDiagnosticsWindow::RegisterImageViewerTabSpawner

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.h, строка 37 · prototype

```
void SCalibrationDiagnosticsWindow::RegisterImageViewerTabSpawner(TSharedRef<FTabManager> InTabManager,const TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

[Разбор связанной реализации](symbols-0269.md#sym-268977)

<a id="sym-268990"></a>

## SCalibrationDiagnosticsWindow::RegisterOptionsTabSpawner

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.h, строка 38 · prototype

```
void SCalibrationDiagnosticsWindow::RegisterOptionsTabSpawner(TSharedRef<FTabManager> InTabManager,const TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

[Разбор связанной реализации](symbols-0269.md#sym-268980)

<a id="sym-268991"></a>

## SCalibrationDiagnosticsWindow::GetDetectedFeatures

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.h, строка 40 · prototype

```
FDetectedFeatures SCalibrationDiagnosticsWindow::GetDetectedFeatures(int32 InFrameId)
```

[Разбор связанной реализации](symbols-0269.md#sym-268983)

<a id="sym-268992"></a>

## SCalibrationDiagnosticsWindow::DetectFeatures

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.h, строка 41 · prototype

```
FDetectedFeatures SCalibrationDiagnosticsWindow::DetectFeatures(int32 InFrameId)
```

[Разбор связанной реализации](symbols-0269.md#sym-268984)

<a id="sym-268993"></a>

## SCalibrationDiagnosticsWindow::OnFinishedChangingProperties

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Private/Widgets/SCalibrationDiagnosticsWindow.h, строка 43 · prototype

```
void SCalibrationDiagnosticsWindow::OnFinishedChangingProperties(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0269.md#sym-268976)

<a id="sym-268994"></a>

## UMetaHumanFeatureMatcherFrameProvider::GetSelectedFrames

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Public/Selectors/MetaHumanDiagnosticsBasedSelector.h, строка 20 · prototype

```
TArray<int32> UMetaHumanFeatureMatcherFrameProvider::GetSelectedFrames() const
```

Явное объявление · строки 20–20

```
20 Событие UMetaHumanFeatureMatcherFrameProvider::GetSelectedFrames допускает переопределение в Blueprint. Нативная точка реализации — GetSelectedFrames_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-268995"></a>

## UMetaHumanFeatureMatcherFrameProvider::GetSelectedFrames_Implementation

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Public/Selectors/MetaHumanDiagnosticsBasedSelector.h, строка 24 · prototype

```
TArray<int32> UMetaHumanFeatureMatcherFrameProvider::GetSelectedFrames_Implementation() const
```

Явное объявление · строки 24–24

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-268996"></a>

## UMetaHumanManualFrameProvider::GetSelectedFrames_Implementation

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Public/Selectors/MetaHumanDiagnosticsBasedSelector.h, строка 38 · function

```
TArray<int32> UMetaHumanManualFrameProvider::GetSelectedFrames_Implementation() const
```

AST · строки 38–38

```
38 Возвращает SelectedFrames
```

<a id="sym-268997"></a>

## UMetaHumanDiagnosticsBasedSelector::OrderCalibrations_Implementation

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Public/Selectors/MetaHumanDiagnosticsBasedSelector.h, строка 59 · prototype

```
TArray<UCameraCalibration * > UMetaHumanDiagnosticsBasedSelector::OrderCalibrations_Implementation(UFootageCaptureData * InCaptureData,const TArray<UCameraCalibration * > & InCameraCalibrations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-268998"></a>

## UMetaHumanDiagnosticsBasedSelector::GetSettingsClass_Implementation

Plugins/Experimental/MetaHuman/MetaHumanCalibrationDiagnostics/Source/MetaHumanCalibrationDiagnostics/Public/Selectors/MetaHumanDiagnosticsBasedSelector.h, строка 60 · prototype

```
TSubclassOf<UMetaHumanCalibrationSelectorSettings> UMetaHumanDiagnosticsBasedSelector::GetSettingsClass_Implementation() const
```

[Разбор связанной реализации](symbols-0269.md#sym-268779)

<a id="sym-268999"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/Private/MetaHumanCharacterUAFEditorModule.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMetaHumanCharacterUAF,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-269000"></a>

## FMetaHumanCharacterUAFEditorModule::StartupModule

Plugins/Experimental/MetaHuman/MetaHumanCharacterUAF/Source/MetaHumanCharacterUAFEditor/Private/MetaHumanCharacterUAFEditorModule.cpp, строка 29 · function

```
void FMetaHumanCharacterUAFEditorModule::StartupModule()
```

AST · строки 29–33

```
31 Вызывает IModularFeatures::Get().RegisterModularFeature(IMetaHumanCharacterBuildExtender::FeatureName, static_cast<IMetaHumanCharacterBuildExtender*>(this))
32 Вызывает IModularFeatures::Get().RegisterModularFeature(IMetaHumanCharacterPipelineExtender::FeatureName, static_cast<IMetaHumanCharacterPipelineExtender*>(this))
```

