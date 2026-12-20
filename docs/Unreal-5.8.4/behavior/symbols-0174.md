# Записи 173001–174000

[По модулям](README.md) · [Предыдущий том](symbols-0173.md) · [Следующий том](symbols-0175.md)

<a id="sym-173001"></a>

## UE::ImageWidgets::ImageViewportController_Local::AdjustPan

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.cpp, строка 72 · function

```
FVector2d UE::ImageWidgets::ImageViewportController_Local::AdjustPan(const FVector2d OldPan,const double OldZoom,const double NewZoom,const FVector2d CursorPos,const FVector2d & ImageSize)
```

AST · строки 72–80

```
74 Объявляет — const FVector2d ImageCenter = ImageSize * 0.5;
75 Объявляет — const FVector2d DistanceCursorToCenter = CursorPos - ImageCenter;
76 Объявляет — const FVector2d DeltaDistanceCursorToCenter = DistanceCursorToCenter * (NewZoom - OldZoom);
77 Объявляет — const FVector2d NewPan = OldPan - DeltaDistanceCursorToCenter;
79 Возвращает NewPan
```

<a id="sym-173002"></a>

## UE::ImageWidgets::FImageViewportController::FImageViewportController

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.cpp, строка 83 · function

```
UE::ImageWidgets::FImageViewportController::FImageViewportController(const EZoomMode DefaultZoomMode)
```

AST · строки 83–87

```
84 Инициализирует — : DefaultZoomMode(DefaultZoomMode)
86 Вызывает Reset(FIntPoint::ZeroValue, FVector2d::Zero())
```

<a id="sym-173003"></a>

## UE::ImageWidgets::FImageViewportController::Pan

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.cpp, строка 89 · function

```
void UE::ImageWidgets::FImageViewportController::Pan(const FVector2d ViewportDeltaWithDPIScaling)
```

AST · строки 89–92

```
91 Обновляет PanAmount операцией += с ViewportDeltaWithDPIScaling
```

<a id="sym-173004"></a>

## UE::ImageWidgets::FImageViewportController::Reset

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.cpp, строка 94 · function

```
void UE::ImageWidgets::FImageViewportController::Reset(const FIntPoint ImageSize,const FVector2d ViewportSizeWithDPIScaling)
```

AST · строки 94–99

```
96 Вызывает SetZoom(DefaultZoomMode, 1.0, ImageSize, ViewportSizeWithDPIScaling)
98 Записывает в PanAmount значение FVector2d::Zero()
```

<a id="sym-173005"></a>

## UE::ImageWidgets::FImageViewportController::ZoomIn

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.cpp, строка 101 · function

```
void UE::ImageWidgets::FImageViewportController::ZoomIn(const FVector2d CursorPixelPos,const FIntPoint ImageSize)
```

AST · строки 101–109

```
103 Объявляет — const double OldZoom = ZoomSettings.Zoom;
105 Записывает в ZoomSettings.Mode значение EZoomMode::Custom
106 Записывает в ZoomSettings.Zoom значение ImageViewportController_Local::ZoomIn(ZoomSettings.Zoom)
108 Записывает в PanAmount значение ImageViewportController_Local::AdjustPan(PanAmount, OldZoom, ZoomSettings.Zoom, CursorPixelPos, ImageSize)
```

<a id="sym-173006"></a>

## UE::ImageWidgets::FImageViewportController::ZoomOut

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.cpp, строка 111 · function

```
void UE::ImageWidgets::FImageViewportController::ZoomOut(const FVector2d CursorPixelPos,const FIntPoint ImageSize)
```

AST · строки 111–119

```
113 Объявляет — const double OldZoom = ZoomSettings.Zoom;
115 Записывает в ZoomSettings.Mode значение EZoomMode::Custom
116 Записывает в ZoomSettings.Zoom значение ImageViewportController_Local::ZoomOut(ZoomSettings.Zoom)
118 Записывает в PanAmount значение ImageViewportController_Local::AdjustPan(PanAmount, OldZoom, ZoomSettings.Zoom, CursorPixelPos, ImageSize)
```

<a id="sym-173007"></a>

## UE::ImageWidgets::FImageViewportController::GetPan

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.cpp, строка 121 · function

```
FVector2d UE::ImageWidgets::FImageViewportController::GetPan(const FVector2d Drag) const
```

AST · строки 121–124

```
123 Возвращает PanAmount + Drag
```

<a id="sym-173008"></a>

## UE::ImageWidgets::FImageViewportController::GetZoom

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.cpp, строка 126 · function

```
FImageViewportController::FZoomSettings UE::ImageWidgets::FImageViewportController::GetZoom() const
```

AST · строки 126–129

```
128 Возвращает ZoomSettings
```

<a id="sym-173009"></a>

## UE::ImageWidgets::FImageViewportController::SetZoom

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.cpp, строка 131 · function

```
void UE::ImageWidgets::FImageViewportController::SetZoom(const EZoomMode ZoomMode,const double Zoom,const FIntPoint ImageSize,const FVector2d ViewportSizeWithDPIScaling)
```

AST · строки 131–160

```
133 Записывает в ZoomSettings.Mode значение ZoomMode
135 Если (ZoomSettings.Mode == EZoomMode::Custom)
137   Записывает в ZoomSettings.Zoom значение Zoom
138   Завершает вызов без значения
141 Если (ImageSize.X <= 0 || ImageSize.Y <= 0 || ViewportSizeWithDPIScaling == FVector2d::Zero())
143   Записывает в ZoomSettings.Zoom значение 1.0
144   Завершает вызов без значения
147 Объявляет — const FVector2d SizeRatio = ViewportSizeWithDPIScaling / ImageSize;
148 Объявляет — const double SizeRatioMin = SizeRatio.GetMin();
150 Если (ZoomSettings.Mode == EZoomMode::Fill)
152   Записывает в ZoomSettings.Zoom значение SizeRatioMin
154 Иначе
156   Записывает в ZoomSettings.Zoom значение FMath::Min(1.0, SizeRatioMin)
159 Записывает в PanAmount значение FVector2d::Zero()
```

<a id="sym-173010"></a>

## UE::ImageWidgets::FImageViewportController::FImageViewportController

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.h, строка 32 · prototype

```
UE::ImageWidgets::FImageViewportController::FImageViewportController(EZoomMode DefaultZoomMode)
```

[Разбор связанной реализации](symbols-0174.md#sym-173002)

<a id="sym-173011"></a>

## UE::ImageWidgets::FImageViewportController::Pan

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.h, строка 34 · prototype

```
void UE::ImageWidgets::FImageViewportController::Pan(FVector2d ViewportDeltaWithDPIScaling)
```

[Разбор связанной реализации](symbols-0174.md#sym-173003)

<a id="sym-173012"></a>

## UE::ImageWidgets::FImageViewportController::Reset

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.h, строка 35 · prototype

```
void UE::ImageWidgets::FImageViewportController::Reset(FIntPoint ImageSize,FVector2d ViewportSizeWithDPIScaling)
```

[Разбор связанной реализации](symbols-0174.md#sym-173004)

<a id="sym-173013"></a>

## UE::ImageWidgets::FImageViewportController::ZoomIn

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.h, строка 36 · prototype

```
void UE::ImageWidgets::FImageViewportController::ZoomIn(FVector2d CursorPixelPos,FIntPoint ImageSize)
```

[Разбор связанной реализации](symbols-0174.md#sym-173005)

<a id="sym-173014"></a>

## UE::ImageWidgets::FImageViewportController::ZoomOut

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.h, строка 37 · prototype

```
void UE::ImageWidgets::FImageViewportController::ZoomOut(FVector2d CursorPixelPos,FIntPoint ImageSize)
```

[Разбор связанной реализации](symbols-0174.md#sym-173006)

<a id="sym-173015"></a>

## UE::ImageWidgets::FImageViewportController::GetPan

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.h, строка 39 · prototype

```
FVector2d UE::ImageWidgets::FImageViewportController::GetPan(FVector2d Drag) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173007)

<a id="sym-173016"></a>

## UE::ImageWidgets::FImageViewportController::GetZoom

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.h, строка 40 · prototype

```
FZoomSettings UE::ImageWidgets::FImageViewportController::GetZoom() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173008)

<a id="sym-173017"></a>

## UE::ImageWidgets::FImageViewportController::SetZoom

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageViewportController.h, строка 41 · prototype

```
void UE::ImageWidgets::FImageViewportController::SetZoom(EZoomMode ZoomMode,double Zoom,FIntPoint ImageSize,FVector2d ViewportSizeWithDPIScaling)
```

[Разбор связанной реализации](symbols-0174.md#sym-173009)

<a id="sym-173018"></a>

## UE::ImageWidgets::FImageWidgetsCommands::FImageWidgetsCommands

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsCommands.cpp, строка 12 · function

```
UE::ImageWidgets::FImageWidgetsCommands::FImageWidgetsCommands()
```

AST · строки 12–15

```
13 Инициализирует — : TCommands("ImageWidgets", LOCTEXT("ContextDescription", "Image Widgets"), NAME_None, FAppStyle::Get().GetStyleSetName())
14 Пустое тело функции.
```

<a id="sym-173019"></a>

## UE::ImageWidgets::FImageWidgetsCommands::RegisterCommands

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsCommands.cpp, строка 17 · function

```
void UE::ImageWidgets::FImageWidgetsCommands::RegisterCommands()
```

AST · строки 17–34

```
19 Вызывает UI_COMMAND(MipMinus, "Lower", "Show next lower mip", EUserInterfaceActionType::None, FInputChord())
20 Вызывает UI_COMMAND(MipPlus, "Higher", "Show next higher mip", EUserInterfaceActionType::None, FInputChord())
22 Вызывает UI_COMMAND(ToggleOverlay, "Toggle Overlay", "Toggles the visibility of the toolbar and the status bar.", EUserInterfaceActionType::ToggleButton, FInputChord(EKeys::O))
25 Вызывает UI_COMMAND(Zoom12, "12.5%", "Set Zoom to 12.5%", EUserInterfaceActionType::Button, FInputChord())
26 Вызывает UI_COMMAND(Zoom25, "25%", "Set Zoom to 25%", EUserInterfaceActionType::Button, FInputChord())
27 Вызывает UI_COMMAND(Zoom50, "50%", "Set Zoom to 50%", EUserInterfaceActionType::Button, FInputChord())
28 Вызывает UI_COMMAND(Zoom100, "100%", "Set Zoom to 100%", EUserInterfaceActionType::Button, FInputChord())
29 Вызывает UI_COMMAND(Zoom200, "200%", "Set Zoom to 200%", EUserInterfaceActionType::Button, FInputChord())
30 Вызывает UI_COMMAND(Zoom400, "400%", "Set Zoom to 400%", EUserInterfaceActionType::Button, FInputChord())
31 Вызывает UI_COMMAND(Zoom800, "800%", "Set Zoom to 800%", EUserInterfaceActionType::Button, FInputChord())
32 Вызывает UI_COMMAND(ZoomFit, "Scale to Fit", "Optionally downscales the image to fit within the viewport", EUserInterfaceActionType::RadioButton, FInputChord())
33 Вызывает UI_COMMAND(ZoomFill, "Scale to Fill", "Downscales or upscales the image to fill the viewport", EUserInterfaceActionType::RadioButton, FInputChord())
```

<a id="sym-173020"></a>

## UE::ImageWidgets::FImageWidgetsCommands::FImageWidgetsCommands

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsCommands.h, строка 16 · prototype

```
UE::ImageWidgets::FImageWidgetsCommands::FImageWidgetsCommands()
```

[Разбор связанной реализации](symbols-0174.md#sym-173018)

<a id="sym-173021"></a>

## UE::ImageWidgets::FImageWidgetsCommands::RegisterCommands

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsCommands.h, строка 18 · prototype

```
void UE::ImageWidgets::FImageWidgetsCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0174.md#sym-173019)

<a id="sym-173022"></a>

## UE::ImageWidgets::DEFINE_LOG_CATEGORY

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsLogCategory.cpp, строка 7 · prototype

```
UE::ImageWidgets::DEFINE_LOG_CATEGORY(LogImageWidgets)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-173023"></a>

## IMPLEMENT_MODULE

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ImageWidgets)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-173024"></a>

## UE::ImageWidgets::FImageWidgetsModule::RegisterTabSpawners

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsModule.cpp, строка 30 · prototype

```
void UE::ImageWidgets::FImageWidgetsModule::RegisterTabSpawners(const TSharedPtr<FWorkspaceItem> & WorkspaceGroup)
```

[Разбор связанной реализации](symbols-0174.md#sym-173030)

<a id="sym-173025"></a>

## UE::ImageWidgets::FImageWidgetsModule::UnregisterTabSpawners

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsModule.cpp, строка 31 · prototype

```
void UE::ImageWidgets::FImageWidgetsModule::UnregisterTabSpawners()
```

[Разбор связанной реализации](symbols-0174.md#sym-173031)

<a id="sym-173026"></a>

## UE::ImageWidgets::FImageWidgetsModule::StartupModule

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsModule.cpp, строка 34 · prototype

```
void UE::ImageWidgets::FImageWidgetsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0174.md#sym-173032)

Комментарий исходника

```
IModuleInterface overrides - begin
```

<a id="sym-173027"></a>

## UE::ImageWidgets::FImageWidgetsModule::ShutdownModule

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsModule.cpp, строка 35 · prototype

```
void UE::ImageWidgets::FImageWidgetsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0174.md#sym-173033)

<a id="sym-173028"></a>

## UE::ImageWidgets::FImageWidgetsModule::MakeColorViewerTab

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsModule.cpp, строка 39 · prototype

```
TSharedRef<SDockTab> UE::ImageWidgets::FImageWidgetsModule::MakeColorViewerTab(const FSpawnTabArgs &)
```

[Разбор связанной реализации](symbols-0174.md#sym-173034)

<a id="sym-173029"></a>

## UE::ImageWidgets::FImageWidgetsModule::GetColorViewer

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsModule.cpp, строка 40 · prototype

```
TSharedRef<SWidget> UE::ImageWidgets::FImageWidgetsModule::GetColorViewer()
```

[Разбор связанной реализации](symbols-0174.md#sym-173035)

<a id="sym-173030"></a>

## UE::ImageWidgets::FImageWidgetsModule::RegisterTabSpawners

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsModule.cpp, строка 46 · function

```
void UE::ImageWidgets::FImageWidgetsModule::RegisterTabSpawners(const TSharedPtr<FWorkspaceItem> & WorkspaceGroup)
```

AST · строки 46–66

```
48 Если (bHasRegisteredTabSpawners)
50   Вызывает UnregisterTabSpawners()
53 Записывает в bHasRegisteredTabSpawners значение true
55 Объявляет — FTabSpawnerEntry& ColorViewerSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner("ColorViewer", FOnSpawnTab::CreateRaw(this, &FImageWidgetsModule::MakeColorViewerTab)) .SetDisplayName(LOCTEXT("ColorViewerTitle", "Color Viewer Sample")) .SetTooltipText(LOCTEXT("ColorViewerTooltipText", "Open the Color Viewer tab, a sample application for the ImageWidgets plugin.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsMiscCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Color"));
62 Если (WorkspaceGroup.IsValid())
64   Вызывает ColorViewerSpawnerEntry.SetGroup(WorkspaceGroup.ToSharedRef())
```

<a id="sym-173031"></a>

## UE::ImageWidgets::FImageWidgetsModule::UnregisterTabSpawners

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsModule.cpp, строка 68 · function

```
void UE::ImageWidgets::FImageWidgetsModule::UnregisterTabSpawners()
```

AST · строки 68–73

```
70 Записывает в bHasRegisteredTabSpawners значение false
72 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner("ColorViewer")
```

<a id="sym-173032"></a>

## UE::ImageWidgets::FImageWidgetsModule::StartupModule

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsModule.cpp, строка 75 · function

```
void UE::ImageWidgets::FImageWidgetsModule::StartupModule()
```

AST · строки 75–81

```
77 Записывает в bHasRegisteredTabSpawners значение false
78 Вызывает RegisterTabSpawners(nullptr)
80 Вызывает Sample::FColorViewerCommands::Register()
```

<a id="sym-173033"></a>

## UE::ImageWidgets::FImageWidgetsModule::ShutdownModule

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsModule.cpp, строка 83 · function

```
void UE::ImageWidgets::FImageWidgetsModule::ShutdownModule()
```

AST · строки 83–88

```
85 Вызывает Sample::FColorViewerCommands::Unregister()
87 Вызывает UnregisterTabSpawners()
```

<a id="sym-173034"></a>

## UE::ImageWidgets::FImageWidgetsModule::MakeColorViewerTab

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsModule.cpp, строка 90 · function

```
TSharedRef<SDockTab> UE::ImageWidgets::FImageWidgetsModule::MakeColorViewerTab(const FSpawnTabArgs &)
```

AST · строки 90–96

```
92 Объявляет — TSharedRef<SDockTab> Tab = SNew(SDockTab) .TabRole(NomadTab);
94 Вызывает Tab->SetContent(GetColorViewer())
95 Возвращает Tab
```

<a id="sym-173035"></a>

## UE::ImageWidgets::FImageWidgetsModule::GetColorViewer

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsModule.cpp, строка 98 · function

```
TSharedRef<SWidget> UE::ImageWidgets::FImageWidgetsModule::GetColorViewer()
```

AST · строки 98–109

```
100 Объявляет — TSharedPtr<Sample::SColorViewerWidget> ColorViewer = ColorViewerPtr.Pin();
102 Если (!ColorViewer.IsValid())
104   Записывает в ColorViewer значение SNew(Sample::SColorViewerWidget)
105   Записывает в ColorViewerPtr значение ColorViewer
108 Возвращает ColorViewer.ToSharedRef()
```

<a id="sym-173036"></a>

## UE::ImageWidgets::FImageWidgetsStyle::FImageWidgetsStyle

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsStyle.cpp, строка 14 · function

```
UE::ImageWidgets::FImageWidgetsStyle::FImageWidgetsStyle()
```

AST · строки 14–30

```
15 Инициализирует — : FSlateStyleSet(StyleName)
17 Вызывает FSlateStyleSet::SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
18 Вызывает FSlateStyleSet::SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
20 Объявляет — const FTextBlockStyle NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
21 Вызывает Set("RichTextBlock.Red", FTextBlockStyle(NormalText).SetColorAndOpacity(FLinearColor(1.0f, 0.1f, 0.1f)))
22 Вызывает Set("RichTextBlock.Green", FTextBlockStyle(NormalText).SetColorAndOpacity(FLinearColor(0.1f, 1.0f, 0.1f)))
23 Вызывает Set("RichTextBlock.Blue", FTextBlockStyle(NormalText).SetColorAndOpacity(FLinearColor(0.1f, 0.1f, 1.0f)))
25 Объявляет — FSlateBrush* BrushTableRowOdd = new FSlateBrush();
26 Записывает в BrushTableRowOdd->TintColor значение FLinearColor(0.5f, 0.5f, 0.5f, 1.0f)
27 Вызывает Set("TableRowOdd", BrushTableRowOdd)
29 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-173037"></a>

## UE::ImageWidgets::FImageWidgetsStyle::~FImageWidgetsStyle

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsStyle.cpp, строка 32 · function

```
UE::ImageWidgets::FImageWidgetsStyle::~FImageWidgetsStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-173038"></a>

## UE::ImageWidgets::FImageWidgetsStyle::Get

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsStyle.cpp, строка 37 · function

```
FImageWidgetsStyle & UE::ImageWidgets::FImageWidgetsStyle::Get()
```

Границы Ctags · строки 37–41

```
39 Объявляет — static FImageWidgetsStyle Instance;
40 Возвращает Instance
```

<a id="sym-173039"></a>

## UE::ImageWidgets::FImageWidgetsStyle::Get

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsStyle.h, строка 17 · prototype

```
FImageWidgetsStyle & UE::ImageWidgets::FImageWidgetsStyle::Get()
```

[Разбор связанной реализации](symbols-0174.md#sym-173038)

<a id="sym-173040"></a>

## UE::ImageWidgets::FImageWidgetsStyle::FImageWidgetsStyle

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/ImageWidgetsStyle.h, строка 20 · prototype

```
UE::ImageWidgets::FImageWidgetsStyle::FImageWidgetsStyle()
```

[Разбор связанной реализации](symbols-0174.md#sym-173036)

<a id="sym-173041"></a>

## UE::ImageWidgets::FImageCatalogItemData::FImageCatalogItemData

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 19 · function

```
UE::ImageWidgets::FImageCatalogItemData::FImageCatalogItemData(const FGuid Guid,const FSlateBrush & Brush,const FText & Name,const FText & Info,const FText & ToolTip)
```

AST · строки 19–22

```
20 Инициализирует — : Guid(Guid), Thumbnail(Brush), Name(Name), Info(Info), ToolTip(ToolTip)
21 Пустое тело функции.
```

<a id="sym-173042"></a>

## UE::ImageWidgets::FGroup::FGroup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 28 · function

```
UE::ImageWidgets::FGroup::FGroup(FName Name,FText Heading)
```

AST · строки 28–30

```
29 Инициализирует — : Name(Name), Heading(MoveTemp(Heading))
30 Пустое тело функции.
```

<a id="sym-173043"></a>

## UE::ImageWidgets::FImpl::FImpl

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 48 · prototype

```
UE::ImageWidgets::FImpl::FImpl(FName DefaultGroupName,const FText & DefaultGroupHeading,ESelectionMode::Type SelectionMode,bool bAllowSelectionAcrossGroups,bool bShowEmptyGroups,const SImageCatalog::FOnItemSelected & OnItemSelected,const SImageCatalog::FOnGetGroupContextMenu & OnGetGroupContextMenu,const SImageCatalog::FOnGetItemsContextMenu & OnGetItemsContextMenu,TSharedPtr<SScrollBox> Layout)
```

[Разбор связанной реализации](symbols-0174.md#sym-173073)

<a id="sym-173044"></a>

## UE::ImageWidgets::FImpl::GetDefaultGroupName

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 52 · function

```
FName UE::ImageWidgets::FImpl::GetDefaultGroupName() const
```

AST · строки 52–52

```
52 Возвращает DefaultGroupName
```

<a id="sym-173045"></a>

## UE::ImageWidgets::FImpl::AddGroup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 53 · prototype

```
bool UE::ImageWidgets::FImpl::AddGroup(FName Name,const FText & Heading,const FName * BeforeGroupWithThisName)
```

[Разбор связанной реализации](symbols-0174.md#sym-173074)

<a id="sym-173046"></a>

## UE::ImageWidgets::FImpl::RemoveGroup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 54 · prototype

```
TOptional<TArray<FGuid>> UE::ImageWidgets::FImpl::RemoveGroup(FName Name,const FName * GroupToMoveItemsInto)
```

[Разбор связанной реализации](symbols-0174.md#sym-173075)

<a id="sym-173047"></a>

## UE::ImageWidgets::FImpl::NumGroups

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 55 · prototype

```
int32 UE::ImageWidgets::FImpl::NumGroups() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173076)

<a id="sym-173048"></a>

## UE::ImageWidgets::FImpl::SetGroupHeading

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 56 · prototype

```
bool UE::ImageWidgets::FImpl::SetGroupHeading(FName Name,const FText & Heading)
```

[Разбор связанной реализации](symbols-0174.md#sym-173077)

<a id="sym-173049"></a>

## UE::ImageWidgets::FImpl::GetGroupNameAt

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 57 · prototype

```
TOptional<FName> UE::ImageWidgets::FImpl::GetGroupNameAt(int32 Index) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173078)

<a id="sym-173050"></a>

## UE::ImageWidgets::FImpl::AddItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 59 · prototype

```
bool UE::ImageWidgets::FImpl::AddItem(const FItemType & Item,const FName * GroupName,const FGuid * BeforeItemWithThisGuid)
```

[Разбор связанной реализации](symbols-0174.md#sym-173079)

<a id="sym-173051"></a>

## UE::ImageWidgets::FImpl::MoveItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 60 · prototype

```
bool UE::ImageWidgets::FImpl::MoveItem(const FGuid & Guid,const FName * GroupName,const FGuid * BeforeItemWithThisGuid)
```

[Разбор связанной реализации](symbols-0174.md#sym-173081)

<a id="sym-173052"></a>

## UE::ImageWidgets::FImpl::RemoveItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 61 · prototype

```
bool UE::ImageWidgets::FImpl::RemoveItem(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-0174.md#sym-173082)

<a id="sym-173053"></a>

## UE::ImageWidgets::FImpl::GetItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 62 · prototype

```
TSharedPtr<const FImageCatalogItemData> UE::ImageWidgets::FImpl::GetItem(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173083)

<a id="sym-173054"></a>

## UE::ImageWidgets::FImpl::GetItemIndex

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 63 · prototype

```
TOptional<int32> UE::ImageWidgets::FImpl::GetItemIndex(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173084)

<a id="sym-173055"></a>

## UE::ImageWidgets::FImpl::GetItemGroupNameAndIndex

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 64 · prototype

```
TOptional<TTuple<FName,int32>> UE::ImageWidgets::FImpl::GetItemGroupNameAndIndex(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173085)

<a id="sym-173056"></a>

## UE::ImageWidgets::FImpl::GetItemAt

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 65 · prototype

```
TSharedPtr<const FImageCatalogItemData> UE::ImageWidgets::FImpl::GetItemAt(int32 Index,const FName * GroupName) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173086)

<a id="sym-173057"></a>

## UE::ImageWidgets::FImpl::GetItemGuidAt

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 66 · prototype

```
TOptional<FGuid> UE::ImageWidgets::FImpl::GetItemGuidAt(int32 Index,const FName * GroupName) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173087)

<a id="sym-173058"></a>

## UE::ImageWidgets::FImpl::UpdateItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 67 · prototype

```
bool UE::ImageWidgets::FImpl::UpdateItem(const FGuid & Guid,const FSlateBrush * Thumbnail,const FText * Name,const FText * Info,const FText * ToolTip)
```

[Разбор связанной реализации](symbols-0174.md#sym-173088)

<a id="sym-173059"></a>

## UE::ImageWidgets::FImpl::SelectItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 69 · prototype

```
bool UE::ImageWidgets::FImpl::SelectItem(const FGuid & Guid,bool bSelected)
```

[Разбор связанной реализации](symbols-0174.md#sym-173089)

<a id="sym-173060"></a>

## UE::ImageWidgets::FImpl::ClearSelection

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 70 · prototype

```
bool UE::ImageWidgets::FImpl::ClearSelection(const FName * GroupName)
```

[Разбор связанной реализации](symbols-0174.md#sym-173090)

<a id="sym-173061"></a>

## UE::ImageWidgets::FImpl::NumItems

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 72 · prototype

```
int32 UE::ImageWidgets::FImpl::NumItems(const FName * GroupName) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173091)

<a id="sym-173062"></a>

## UE::ImageWidgets::FImpl::GetItemGroupName

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 73 · prototype

```
TOptional<FName> UE::ImageWidgets::FImpl::GetItemGroupName(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173093)

<a id="sym-173063"></a>

## UE::ImageWidgets::FImpl::AddGroup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 76 · prototype

```
bool UE::ImageWidgets::FImpl::AddGroup(FName Name,const FText & Heading,int32 Index)
```

[Разбор связанной реализации](symbols-0174.md#sym-173097)

<a id="sym-173064"></a>

## UE::ImageWidgets::FImpl::FindGroup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 78 · prototype

```
const FGroup * UE::ImageWidgets::FImpl::FindGroup(FName Name) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173109)

<a id="sym-173065"></a>

## UE::ImageWidgets::FImpl::FindGroup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 79 · function

```
FGroup * UE::ImageWidgets::FImpl::FindGroup(FName Name)
```

AST · строки 79–82

```
81 Возвращает const_cast<FGroup*>(const_cast<const FImpl*>(this)->FindGroup(Name))
```

<a id="sym-173066"></a>

## UE::ImageWidgets::FImpl::FindLookup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 84 · prototype

```
const FItemLookup * UE::ImageWidgets::FImpl::FindLookup(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173110)

<a id="sym-173067"></a>

## UE::ImageWidgets::FImpl::FindLookup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 85 · function

```
FItemLookup * UE::ImageWidgets::FImpl::FindLookup(const FGuid & Guid)
```

AST · строки 85–88

```
87 Возвращает const_cast<FItemLookup*>(const_cast<const FImpl*>(this)->FindLookup(Guid))
```

<a id="sym-173068"></a>

## UE::ImageWidgets::FImpl::OnGroupContextMenuOpening

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 90 · prototype

```
TSharedPtr<SWidget> UE::ImageWidgets::FImpl::OnGroupContextMenuOpening(FName Name) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173094)

<a id="sym-173069"></a>

## UE::ImageWidgets::FImpl::OnItemsContextMenuOpening

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 91 · prototype

```
TSharedPtr<SWidget> UE::ImageWidgets::FImpl::OnItemsContextMenuOpening() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173095)

<a id="sym-173070"></a>

## UE::ImageWidgets::FImpl::SortSelection

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 92 · prototype

```
void UE::ImageWidgets::FImpl::SortSelection(TArray<FGuid> & Selection) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173111)

<a id="sym-173071"></a>

## UE::ImageWidgets::FImpl::UpdateGroupMapping

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 93 · prototype

```
void UE::ImageWidgets::FImpl::UpdateGroupMapping(int32 StartingIndex)
```

[Разбор связанной реализации](symbols-0174.md#sym-173113)

<a id="sym-173072"></a>

## UE::ImageWidgets::FImpl::UpdateItemMapping

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 94 · prototype

```
void UE::ImageWidgets::FImpl::UpdateItemMapping(TArray<FItemType> & Items,int32 StartingIndex)
```

[Разбор связанной реализации](symbols-0174.md#sym-173114)

<a id="sym-173073"></a>

## UE::ImageWidgets::FImpl::FImpl

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 110 · function

```
UE::ImageWidgets::FImpl::FImpl(const FName DefaultGroupName,const FText & DefaultGroupHeading,const ESelectionMode::Type SelectionMode,const bool bAllowSelectionAcrossGroups,const bool bShowEmptyGroups,const SImageCatalog::FOnItemSelected & OnItemSelected,const SImageCatalog::FOnGetGroupContextMenu & OnGetGroupContextMenu,const SImageCatalog::FOnGetItemsContextMenu & OnGetItemsContextMenu,TSharedPtr<SScrollBox> Layout)
```

AST · строки 110–125

```
114 Инициализирует — : DefaultGroupName(DefaultGroupName) , DefaultGroupHeading(DefaultGroupHeading) , SelectionMode(SelectionMode) , bAllowSelectionAcrossGroups(bAllowSelectionAcrossGroups) , bShowEmptyGroups(bShowEmptyGroups) , OnItemSelected(OnItemSelected) , OnGetGroupContextMenu(OnGetGroupContextMenu) , OnGetItemsContextMenu(OnGetItemsContextMenu) , Layout(MoveTemp(Layout))
124 Вызывает AddGroup(DefaultGroupName, DefaultGroupHeading, nullptr)
```

<a id="sym-173074"></a>

## UE::ImageWidgets::FImpl::AddGroup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 127 · function

```
bool UE::ImageWidgets::FImpl::AddGroup(const FName Name,const FText & Heading,const FName * BeforeGroupWithThisName)
```

AST · строки 127–142

```
129 Если (Layout.IsValid())
131   Если (BeforeGroupWithThisName != nullptr)
133     Если (const int32 *const Index = GroupMapping.Find(*BeforeGroupWithThisName))
135       Возвращает AddGroup(Name, Heading, *Index)
139   Возвращает AddGroup(Name, Heading, Groups.Num())
141 Возвращает false
```

<a id="sym-173075"></a>

## UE::ImageWidgets::FImpl::RemoveGroup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 144 · function

```
TOptional<TArray<FGuid>> UE::ImageWidgets::FImpl::RemoveGroup(const FName Name,const FName * GroupToMoveItemsInto)
```

AST · строки 144–211

```
146 Если (Name == DefaultGroupName)
148   Возвращает {}
151 Если (GroupToMoveItemsInto && Name == *GroupToMoveItemsInto)
153   Возвращает {}
156 Если (const int32* GroupIndexPtr = GroupMapping.Find(Name))
158   Объявляет — const int32 GroupIndex = *GroupIndexPtr;
159   Вызывает check(0 <= GroupIndex && GroupIndex < Groups.Num())
160   Объявляет — FGroup& Group = *Groups[GroupIndex];
161   Объявляет — TArray<FItemType>& GroupItems = Group.Items;
163   Объявляет — TArray<FGuid> AffectedGuids;
164   Вызывает AffectedGuids.Reserve(GroupItems.Num())
166   Объявляет — const int32* NewGroupIndex = GroupToMoveItemsInto ? GroupMapping.Find(*GroupToMoveItemsInto) : nullptr;
167   Если (GroupToMoveItemsInto && !NewGroupIndex)
169     Записывает в NewGroupIndex значение GroupMapping.Find(DefaultGroupName)
171   Если (NewGroupIndex)
173     Вызывает check(0 <= *NewGroupIndex && *NewGroupIndex < Groups.Num())
174     Объявляет — FGroup& NewGroup = *Groups[*NewGroupIndex];
175     Объявляет — TArray<FItemType>& NewGroupItems = NewGroup.Items;
177     Перебор — for (FItemType& Item : GroupItems)
179       Вызывает AffectedGuids.Add(Item->Guid)
181       Объявляет — FItemLookup* const Lookup = FindLookup(Item->Guid);
182       Вызывает check(Lookup)
183       Записывает в Lookup->GroupIndex значение *NewGroupIndex
184       Записывает в Lookup->ItemIndex значение NewGroupItems.Num()
186       Вызывает NewGroupItems.Emplace(MoveTemp(Item))
189     Вызывает NewGroup.ListView->RequestListRefresh()
191   Иначе
193     Перебор — for (const FItemType& Item : GroupItems)
195       Вызывает AffectedGuids.Add(Item->Guid)
196       Вызывает ItemMapping.Remove(Item->Guid)
200   Вызывает check(Layout->GetChildren() && GroupIndex < Layout->NumSlots())
201   Объявляет — const TSharedRef<SWidget>& WidgetToRemove = Layout->GetSlot(GroupIndex).GetWidget();
202   Вызывает Layout->RemoveSlot(WidgetToRemove)
203   Вызывает Groups.RemoveAt(GroupIndex)
204   Вызывает GroupMapping.Remove(Name)
205   Вызывает UpdateGroupMapping(GroupIndex)
207   Возвращает {AffectedGuids}
210 Возвращает {}
```

<a id="sym-173076"></a>

## UE::ImageWidgets::FImpl::NumGroups

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 213 · function

```
int32 UE::ImageWidgets::FImpl::NumGroups() const
```

Возвращает результат Groups.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает Groups.Num()
```

<a id="sym-173077"></a>

## UE::ImageWidgets::FImpl::SetGroupHeading

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 218 · function

```
bool UE::ImageWidgets::FImpl::SetGroupHeading(const FName Name,const FText & Heading)
```

AST · строки 218–227

```
220 Если (FGroup *const Group = FindGroup(Name))
222   Записывает в Group->Heading значение Heading
223   Возвращает true
226 Возвращает false
```

<a id="sym-173078"></a>

## UE::ImageWidgets::FImpl::GetGroupNameAt

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 229 · function

```
TOptional<FName> UE::ImageWidgets::FImpl::GetGroupNameAt(const int32 Index) const
```

AST · строки 229–237

```
231 Если (0 <= Index && Index < Groups.Num())
233   Возвращает {Groups[Index]->Name}
236 Возвращает {}
```

<a id="sym-173079"></a>

## UE::ImageWidgets::FImpl::AddItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 239 · function

```
bool UE::ImageWidgets::FImpl::AddItem(const FItemType & Item,const FName * GroupName,const FGuid * BeforeItemWithThisGuid)
```

AST · строки 239–289

```
241 Если (GroupName == nullptr)
243   Записывает в GroupName значение &DefaultGroupName
246 Если (const int32* GroupIndex = GroupMapping.Find(*GroupName))
248   Вызывает check(0 <= *GroupIndex && *GroupIndex < Groups.Num())
249   Объявляет — FGroup& Group = *Groups[*GroupIndex];
251   Объявляет — const int32 ItemIndex = [&Item, BeforeItemWithThisGuid, &Group, this] { if (BeforeItemWithThisGuid) { if (FItemLookup* LookupData = FindLookup(*BeforeItemWithThisGuid)) { if (Group.Name == Groups[LookupData->GroupIndex]->Name) { // Set index for added item. const int32 Index = LookupData->ItemIndex; // Add item at the new index. Group.Items.EmplaceAt(Index, Item); // Increase index for the item we push back. ++LookupData->ItemIndex; // Update all lookup data for items that come after the item we used to determine the insert location. // This way we save the effort for finding the same lookup data again. UpdateItemMapping(Group.Items, LookupData->ItemIndex + 1); // Tell the outside where the new item was added. return Index; } } } return Group.Items.Emplace(Item); }();
281   Вызывает ItemMapping.Emplace(Item->Guid, {*GroupIndex, ItemIndex})
283   Вызывает Group.ListView->RequestListRefresh()
285   Возвращает true
288 Возвращает false
```

<a id="sym-173080"></a>

## UE::ImageWidgets::FImpl::AddItem::__anoncc525cca0102

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 252 · function

```
UE::ImageWidgets::FImpl::AddItem::__anoncc525cca0102
```

Лямбда AST · строки 252–279

```
251 Захват лямбды — [&Item, BeforeItemWithThisGuid, &Group, this]
253 Если (BeforeItemWithThisGuid)
255   Если (FItemLookup* LookupData = FindLookup(*BeforeItemWithThisGuid))
257     Если (Group.Name == Groups[LookupData->GroupIndex]->Name)
260       Объявляет — const int32 Index = LookupData->ItemIndex;
263       Вызывает Group.Items.EmplaceAt(Index, Item)
266       Операция — ++LookupData->ItemIndex
270       Вызывает UpdateItemMapping(Group.Items, LookupData->ItemIndex + 1)
273       Возвращает Index
278 Возвращает Group.Items.Emplace(Item)
```

<a id="sym-173081"></a>

## UE::ImageWidgets::FImpl::MoveItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 291 · function

```
bool UE::ImageWidgets::FImpl::MoveItem(const FGuid & Guid,const FName * GroupName,const FGuid * BeforeItemWithThisGuid)
```

AST · строки 291–352

```
294 Если (BeforeItemWithThisGuid && *BeforeItemWithThisGuid == Guid)
296   Возвращает false
299 Если (FItemLookup *const Lookup = FindLookup(Guid))
301   Объявляет — FGroup& GroupFrom = *Groups[Lookup->GroupIndex];
303   Объявляет — const int32 *const GroupToIndex = GroupName == nullptr ? &Lookup->GroupIndex : GroupMapping.Find(*GroupName);
304   Если (GroupToIndex)
306     Вызывает check(0 <= *GroupToIndex && *GroupToIndex < Groups.Num())
307     Объявляет — FGroup& GroupTo = *Groups[*GroupToIndex];
309     Если (BeforeItemWithThisGuid)
311       Если (FItemLookup *const LookupBefore = FindLookup(*BeforeItemWithThisGuid))
314         Если (*GroupToIndex == LookupBefore->GroupIndex && (Lookup->GroupIndex != LookupBefore->GroupIndex || Lookup->ItemIndex + 1 != LookupBefore->ItemIndex))
317           Объявляет — FItemType Item = MoveTemp(GroupFrom.Items[Lookup->ItemIndex]);
319           Вызывает GroupFrom.Items.RemoveAt(Lookup->ItemIndex, EAllowShrinking::No)
320           Вызывает UpdateItemMapping(GroupFrom.Items, Lookup->ItemIndex)
322           Вызывает GroupTo.Items.EmplaceAt(LookupBefore->ItemIndex, MoveTemp(Item))
323           Записывает в Lookup->GroupIndex значение LookupBefore->GroupIndex
324           Записывает в Lookup->ItemIndex значение LookupBefore->ItemIndex
325           Операция — ++LookupBefore->ItemIndex
326           Вызывает UpdateItemMapping(GroupTo.Items, LookupBefore->ItemIndex + 1)
328           Возвращает true
332     Иначе
335       Если (*GroupToIndex != Lookup->GroupIndex)
337         Объявляет — FItemType Item = MoveTemp(GroupFrom.Items[Lookup->ItemIndex]);
339         Вызывает GroupFrom.Items.RemoveAt(Lookup->ItemIndex, EAllowShrinking::No)
340         Вызывает UpdateItemMapping(GroupFrom.Items, Lookup->ItemIndex)
342         Записывает в Lookup->GroupIndex значение *GroupToIndex
343         Записывает в Lookup->ItemIndex значение GroupTo.Items.Emplace(MoveTemp(Item))
345         Возвращает true
351 Возвращает false
```

<a id="sym-173082"></a>

## UE::ImageWidgets::FImpl::RemoveItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 354 · function

```
bool UE::ImageWidgets::FImpl::RemoveItem(const FGuid & Guid)
```

AST · строки 354–370

```
356 Если (const FItemLookup *const Lookup = FindLookup(Guid))
358   Объявляет — FGroup& Group = *Groups[Lookup->GroupIndex];
359   Вызывает Group.Items.RemoveAt(Lookup->ItemIndex, EAllowShrinking::No)
361   Вызывает ItemMapping.Remove(Guid)
362   Вызывает UpdateItemMapping(Group.Items, Lookup->ItemIndex)
364   Вызывает Group.ListView->RequestListRefresh()
366   Возвращает true
369 Возвращает false
```

<a id="sym-173083"></a>

## UE::ImageWidgets::FImpl::GetItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 372 · function

```
TSharedPtr<const FImageCatalogItemData> UE::ImageWidgets::FImpl::GetItem(const FGuid & Guid) const
```

AST · строки 372–380

```
374 Если (const FItemLookup* Lookup = FindLookup(Guid))
376   Возвращает Groups[Lookup->GroupIndex]->Items[Lookup->ItemIndex]
379 Возвращает {}
```

<a id="sym-173084"></a>

## UE::ImageWidgets::FImpl::GetItemIndex

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 382 · function

```
TOptional<int32> UE::ImageWidgets::FImpl::GetItemIndex(const FGuid & Guid) const
```

AST · строки 382–390

```
384 Если (const FItemLookup* Lookup = FindLookup(Guid))
386   Возвращает Lookup->ItemIndex
389 Возвращает {}
```

<a id="sym-173085"></a>

## UE::ImageWidgets::FImpl::GetItemGroupNameAndIndex

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 392 · function

```
TOptional<TTuple<FName,int32>> UE::ImageWidgets::FImpl::GetItemGroupNameAndIndex(const FGuid & Guid) const
```

AST · строки 392–400

```
394 Если (const FItemLookup *const Lookup = FindLookup(Guid))
396   Возвращает {MakeTuple(Groups[Lookup->GroupIndex]->Name, Lookup->ItemIndex)}
399 Возвращает {}
```

<a id="sym-173086"></a>

## UE::ImageWidgets::FImpl::GetItemAt

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 402 · function

```
TSharedPtr<const FImageCatalogItemData> UE::ImageWidgets::FImpl::GetItemAt(const int32 Index,const FName * GroupName) const
```

AST · строки 402–417

```
404 Если (!GroupName)
406   Записывает в GroupName значение &DefaultGroupName
409 Если (const FGroup* const Group = FindGroup(*GroupName))
411   Если (0 <= Index && Index < Group->Items.Num())
413     Возвращает {Group->Items[Index]}
416 Возвращает {}
```

<a id="sym-173087"></a>

## UE::ImageWidgets::FImpl::GetItemGuidAt

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 419 · function

```
TOptional<FGuid> UE::ImageWidgets::FImpl::GetItemGuidAt(int32 Index,const FName * GroupName) const
```

AST · строки 419–434

```
421 Если (!GroupName)
423   Записывает в GroupName значение &DefaultGroupName
426 Если (const FGroup* const Group = FindGroup(*GroupName))
428   Если (0 <= Index && Index < Group->Items.Num())
430     Возвращает {Group->Items[Index]->Guid}
433 Возвращает {}
```

<a id="sym-173088"></a>

## UE::ImageWidgets::FImpl::UpdateItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 436 · function

```
bool UE::ImageWidgets::FImpl::UpdateItem(const FGuid & Guid,const FSlateBrush * Thumbnail,const FText * Name,const FText * Info,const FText * ToolTip)
```

AST · строки 436–454

```
438 Если (const FItemLookup* Lookup = FindLookup(Guid))
440   Объявляет — const FItemType& ItemPtr = Groups[Lookup->GroupIndex]->Items[Lookup->ItemIndex];
441   Вызывает check(ItemPtr.IsValid())
443   Объявляет — FImageCatalogItemData& Item = *ItemPtr;
445   Если (Thumbnail)
445     Записывает в Item.Thumbnail значение *Thumbnail
446   Если (Name)
446     Записывает в Item.Name значение *Name
447   Если (Info)
447     Записывает в Item.Info значение *Info
448   Если (ToolTip)
448     Записывает в Item.ToolTip значение *ToolTip
450   Возвращает true
453 Возвращает false
```

<a id="sym-173089"></a>

## UE::ImageWidgets::FImpl::SelectItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 456 · function

```
bool UE::ImageWidgets::FImpl::SelectItem(const FGuid & Guid,const bool bSelected)
```

AST · строки 456–468

```
458 Если (const FItemLookup *const Lookup = FindLookup(Guid))
460   Объявляет — const FGroup& Group = *Groups[Lookup->GroupIndex];
461   Объявляет — const FItemType& Item = Group.Items[Lookup->ItemIndex];
462   Вызывает Group.ListView->SetItemSelection(Item, bSelected)
464   Возвращает true
467 Возвращает false
```

<a id="sym-173090"></a>

## UE::ImageWidgets::FImpl::ClearSelection

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 470 · function

```
bool UE::ImageWidgets::FImpl::ClearSelection(const FName * GroupName)
```

AST · строки 470–489

```
472 Если (GroupName)
474   Если (const FGroup *const Group = FindGroup(*GroupName))
476     Вызывает Group->ListView->ClearSelection()
477     Возвращает true
480   Возвращает false
483 Перебор — for (const TUniquePtr<FGroup>& Group : Groups)
485   Вызывает Group->ListView->ClearSelection()
488 Возвращает true
```

<a id="sym-173091"></a>

## UE::ImageWidgets::FImpl::NumItems

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 491 · function

```
int32 UE::ImageWidgets::FImpl::NumItems(const FName * GroupName) const
```

AST · строки 491–504

```
493 Если (GroupName)
495   Если (const FGroup* Group = FindGroup(*GroupName))
497     Возвращает Group->Items.Num()
500   Возвращает 0
503 Возвращает Algo::Accumulate(Groups, 0, [](int32 Num, const TUniquePtr<FGroup>& Group) { return Num + Group->Items.Num(); })
```

<a id="sym-173092"></a>

## UE::ImageWidgets::FImpl::NumItems::__anoncc525cca0202

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 503 · function

```
UE::ImageWidgets::FImpl::NumItems::__anoncc525cca0202(int32 Num, const TUniquePtr<FGroup>& Group)
```

Лямбда AST · строки 503–503

```
503 Захват лямбды — []
503 Возвращает Num + Group->Items.Num()
```

<a id="sym-173093"></a>

## UE::ImageWidgets::FImpl::GetItemGroupName

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 506 · function

```
TOptional<FName> UE::ImageWidgets::FImpl::GetItemGroupName(const FGuid & Guid) const
```

AST · строки 506–514

```
508 Если (const FItemLookup* Lookup = FindLookup(Guid))
510   Возвращает { Groups[Lookup->GroupIndex]->Name }
513 Возвращает {}
```

<a id="sym-173094"></a>

## UE::ImageWidgets::FImpl::OnGroupContextMenuOpening

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 516 · function

```
TSharedPtr<SWidget> UE::ImageWidgets::FImpl::OnGroupContextMenuOpening(FName Name) const
```

AST · строки 516–524

```
518 Если (!OnGetGroupContextMenu.IsBound())
520   Возвращает SNullWidget::NullWidget
523 Возвращает OnGetGroupContextMenu.Execute(Name)
```

<a id="sym-173095"></a>

## UE::ImageWidgets::FImpl::OnItemsContextMenuOpening

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 526 · function

```
TSharedPtr<SWidget> UE::ImageWidgets::FImpl::OnItemsContextMenuOpening() const
```

AST · строки 526–547

```
528 Если (!OnGetItemsContextMenu.IsBound())
530   Возвращает SNullWidget::NullWidget
533 Объявляет — TArray<FGuid> SelectedGuids;
534 Перебор — for (const TUniquePtr<FGroup>& Group : Groups)
536   Вызывает Algo::Transform(Group->ListView->GetSelectedItems(), SelectedGuids, [](const FItemType& Item) { return Item->Guid; })
539 Если (SelectedGuids.IsEmpty())
541   Возвращает SNullWidget::NullWidget
544 Вызывает SortSelection(SelectedGuids)
546 Возвращает OnGetItemsContextMenu.Execute(SelectedGuids)
```

<a id="sym-173096"></a>

## UE::ImageWidgets::FImpl::OnItemsContextMenuOpening::__anoncc525cca0302

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 536 · function

```
UE::ImageWidgets::FImpl::OnItemsContextMenuOpening::__anoncc525cca0302(const FItemType& Item)
```

Лямбда AST · строки 536–536

```
536 Захват лямбды — []
536 Возвращает Item->Guid
```

<a id="sym-173097"></a>

## UE::ImageWidgets::FImpl::AddGroup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 549 · function

```
bool UE::ImageWidgets::FImpl::AddGroup(FName Name,const FText & Heading,const int32 Index)
```

AST · строки 549–731

```
551 Вызывает check(0 <= Index && Index <= Groups.Num())
553 Если (!GroupMapping.Contains(Name))
555   Объявляет — FGroup& Group = *Groups.EmplaceAt_GetRef(Index, MakeUnique<FGroup>(Name, Heading));
556   Вызывает GroupMapping.Emplace(Name, Index)
557   Вызывает UpdateGroupMapping(Index + 1)
559   Объявляет — const auto GetHeading = [&Group] { return Group.Heading; };
564   Объявляет — const auto GetHeadingVisibility = [bShowEmptyGroups = bShowEmptyGroups, &Group] { return !Group.Heading.IsEmpty() && (bShowEmptyGroups || !Group.Items.IsEmpty()) ? EVisibility::Visible : EVisibility::Collapsed; };
569   Объявляет — const auto GetHeadingHeight = [bShowEmptyGroups = bShowEmptyGroups, &Group] { return !Group.Heading.IsEmpty() && (bShowEmptyGroups || !Group.Items.IsEmpty()) ? 26.0f : 0.0f; };
574   Объявляет — const auto GetVisibility = [bShowEmptyGroups = bShowEmptyGroups, &Group] { return bShowEmptyGroups || (Group.bIsExpanded && !Group.Items.IsEmpty()) ? EVisibility::Visible : EVisibility::Collapsed; };
579   Объявляет — const auto GenerateItemRow = [](const FItemType& ItemData, const TSharedRef<STableViewBase>& OwnerTable) { static const FTableRowStyle TableRowStyle = [] { FTableRowStyle Style = FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row"); Style.SetOddRowBackgroundBrush(FSlateColorBrush(FStyleColors::Background)); Style.SetOddRowBackgroundHoveredBrush(FSlateColorBrush(FStyleColors::SelectHover)); Style.SetEvenRowBackgroundBrush(FSlateColorBrush(FStyleColors::Recessed)); Style.SetEvenRowBackgroundHoveredBrush(FSlateColorBrush(FStyleColors::SelectHover)); return Style; }(); TSharedPtr<SImageCatalogItem> ItemWidget; SAssignNew(ItemWidget, SImageCatalogItem, ItemData); return SNew(STableRow<FItemType>, OwnerTable) .Style(&TableRowStyle) .ShowSelection(true) [ ItemWidget.ToSharedRef() ]; };
602   Объявляет — const auto SelectionChanged = [bAllowSelectionAcrossGroups = bAllowSelectionAcrossGroups, &GroupName = Group.Name, &Groups = Groups, &OnItemSelected = OnItemSelected](const FItemType& Item, ESelectInfo::Type) { // Note that Item might be a nullptr since this callback is also executed when clearing the selection of the list. if (Item.IsValid()) { if (!bAllowSelectionAcrossGroups) { for (const TUniquePtr<FGroup>& Group : Groups) { if (Group->Name != GroupName) { if (Group->ListView) { Group->ListView->ClearSelection(); } } } } OnItemSelected.ExecuteIfBound(Item->Guid); } };
625   Объявляет — const auto OpenItemsContextMenu = [this] { return OnItemsContextMenuOpening(); };
630   Объявляет — TSharedPtr<SWidget> GroupHeader;
632   Операция — Layout->InsertSlot(Index) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.GridLine")) .Padding(0.0f, 0.0f, 0.0f, 1.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(GroupHeader, SBox) .MinDesiredHeight_Lambda(GetHeadingHeight) .Visibility_Lambda(GetHeadingVisibility) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryTop")) .Padding(0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ClickMethod(EButtonClickMethod::MouseDown) .OnClicked_Lambda([&bIsExpanded = Group.bIsExpanded]() { bIsExpanded = !bIsExpanded; return FReply::Handled(); }) .ContentPadding(0.0f) .IsFocusable(false) [ SNew(SImage) .Image_Lambda([&bIsExpanded = Group.bIsExpanded]() { return FAppStyle::Get().GetBrush(bIsExpanded ? "TreeArrow_Expanded" : "TreeArrow_Collapsed"); }) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) .Padding(2.0f, 2.0f, 2.0f, 2.0f) [ SNew(STextBlock) .Text_Lambda(GetHeading) .Font(FAppStyle::Get().GetFontStyle("DetailsView.CategoryFontStyle")) ] ] ] ] + SVerticalBox::Slot() [ SAssignNew(Group.ListView, SListView<FItemType>) .ListItemsSource(&Group.Items) .Visibility_Lambda(GetVisibility) .ScrollbarVisibility(EVisibility::Collapsed) .OnGenerateRow_Lambda(GenerateItemRow) .SelectionMode(SelectionMode) .ClearSelectionOnClick(false) .OnSelectionChanged_Lambda(SelectionChanged) .OnContextMenuOpening_Lambda(OpenItemsContextMenu) ] ] ]
705   Объявляет — TWeakPtr<SWidget> WeakGroupHeader = GroupHeader;
706   Вызывает GroupHeader->SetOnMouseButtonUp(FPointerEventHandler::CreateLambda([this, Name, WeakGroupHeader](const FGeometry& Geometry, const FPointerEvent& Event) { if (Event.GetEffectingButton() == EKeys::RightMouseButton) { if (const TSharedPtr<SWidget> PinnedHeader = WeakGroupHeader.Pin()) { const TSharedPtr<SWidget> MenuContent = OnGroupContextMenuOpening(Name); if (MenuContent.IsValid()) { const FWidgetPath WidgetPath = Event.GetEventPath() != nullptr ? *Event.GetEventPath() : FWidgetPath(); FSlateApplication::Get().PushMenu(PinnedHeader->AsShared(), WidgetPath, MenuContent.ToSharedRef(), Event.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu)); } return FReply::Handled().ReleaseMouseCapture(); } } return FReply::Unhandled(); }))
727   Возвращает true
730 Возвращает false
```

<a id="sym-173098"></a>

## UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0402

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 560 · function

```
UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0402
```

Лямбда AST · строки 560–562

```
559 Захват лямбды — [&Group]
561 Возвращает Group.Heading
```

<a id="sym-173099"></a>

## UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0502

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 565 · function

```
UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0502
```

Лямбда AST · строки 565–567

```
564 Захват лямбды — [bShowEmptyGroups = bShowEmptyGroups, &Group]
566 Возвращает !Group.Heading.IsEmpty() && (bShowEmptyGroups || !Group.Items.IsEmpty()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-173100"></a>

## UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0602

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 570 · function

```
UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0602
```

Лямбда AST · строки 570–572

```
569 Захват лямбды — [bShowEmptyGroups = bShowEmptyGroups, &Group]
571 Возвращает !Group.Heading.IsEmpty() && (bShowEmptyGroups || !Group.Items.IsEmpty()) ? 26.0f : 0.0f
```

<a id="sym-173101"></a>

## UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0702

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 575 · function

```
UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0702
```

Лямбда AST · строки 575–577

```
574 Захват лямбды — [bShowEmptyGroups = bShowEmptyGroups, &Group]
576 Возвращает bShowEmptyGroups || (Group.bIsExpanded && !Group.Items.IsEmpty()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-173102"></a>

## UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0802

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 580 · function

```
UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0802(const FItemType& ItemData, const TSharedRef<STableViewBase>& OwnerTable)
```

Лямбда AST · строки 580–600

```
579 Захват лямбды — []
581 Объявляет — static const FTableRowStyle TableRowStyle = [] { FTableRowStyle Style = FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row"); Style.SetOddRowBackgroundBrush(FSlateColorBrush(FStyleColors::Background)); Style.SetOddRowBackgroundHoveredBrush(FSlateColorBrush(FStyleColors::SelectHover)); Style.SetEvenRowBackgroundBrush(FSlateColorBrush(FStyleColors::Recessed)); Style.SetEvenRowBackgroundHoveredBrush(FSlateColorBrush(FStyleColors::SelectHover)); return Style; }();
591 Объявляет — TSharedPtr<SImageCatalogItem> ItemWidget;
592 Вызывает SAssignNew(ItemWidget, SImageCatalogItem, ItemData)
594 Возвращает SNew(STableRow<FItemType>, OwnerTable) .Style(&TableRowStyle) .ShowSelection(true) [ ItemWidget.ToSharedRef() ]
```

<a id="sym-173103"></a>

## UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0802::__anoncc525cca0902

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 582 · function

```
UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0802::__anoncc525cca0902
```

Лямбда AST · строки 582–589

```
581 Захват лямбды — []
583 Объявляет — FTableRowStyle Style = FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row");
584 Вызывает Style.SetOddRowBackgroundBrush(FSlateColorBrush(FStyleColors::Background))
585 Вызывает Style.SetOddRowBackgroundHoveredBrush(FSlateColorBrush(FStyleColors::SelectHover))
586 Вызывает Style.SetEvenRowBackgroundBrush(FSlateColorBrush(FStyleColors::Recessed))
587 Вызывает Style.SetEvenRowBackgroundHoveredBrush(FSlateColorBrush(FStyleColors::SelectHover))
588 Возвращает Style
```

<a id="sym-173104"></a>

## UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0a02

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 603 · function

```
UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0a02(const FItemType& Item, ESelectInfo::Type)
```

Лямбда AST · строки 603–623

```
602 Захват лямбды — [bAllowSelectionAcrossGroups = bAllowSelectionAcrossGroups, &GroupName = Group.Name, &Groups = Groups, &OnItemSelected = OnItemSelected]
605 Если (Item.IsValid())
607   Если (!bAllowSelectionAcrossGroups)
609     Перебор — for (const TUniquePtr<FGroup>& Group : Groups)
611       Если (Group->Name != GroupName)
613         Если (Group->ListView)
615           Вызывает Group->ListView->ClearSelection()
621   Вызывает OnItemSelected.ExecuteIfBound(Item->Guid)
```

<a id="sym-173105"></a>

## UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0b02

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 626 · function

```
UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0b02
```

Лямбда AST · строки 626–628

```
625 Захват лямбды — [this]
627 Возвращает OnItemsContextMenuOpening()
```

<a id="sym-173106"></a>

## UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0c02

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 663 · function

```
UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0c02()
```

Лямбда AST · строки 663–666

```
662 Захват лямбды — [&bIsExpanded = Group.bIsExpanded]
664 Записывает в bIsExpanded значение !bIsExpanded
665 Возвращает FReply::Handled()
```

<a id="sym-173107"></a>

## UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0d02

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 672 · function

```
UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0d02()
```

Лямбда AST · строки 672–674

```
671 Захват лямбды — [&bIsExpanded = Group.bIsExpanded]
673 Возвращает FAppStyle::Get().GetBrush(bIsExpanded ? "TreeArrow_Expanded" : "TreeArrow_Collapsed")
```

<a id="sym-173108"></a>

## UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0e02

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 707 · function

```
UE::ImageWidgets::FImpl::AddGroup::__anoncc525cca0e02(const FGeometry& Geometry, const FPointerEvent& Event)
```

Лямбда AST · строки 707–725

```
706 Захват лямбды — [this, Name, WeakGroupHeader]
708 Если (Event.GetEffectingButton() == EKeys::RightMouseButton)
710   Если (const TSharedPtr<SWidget> PinnedHeader = WeakGroupHeader.Pin())
712     Объявляет — const TSharedPtr<SWidget> MenuContent = OnGroupContextMenuOpening(Name);
713     Если (MenuContent.IsValid())
715       Объявляет — const FWidgetPath WidgetPath = Event.GetEventPath() != nullptr ? *Event.GetEventPath() : FWidgetPath();
716       Вызывает FSlateApplication::Get().PushMenu(PinnedHeader->AsShared(), WidgetPath, MenuContent.ToSharedRef(), Event.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
720     Возвращает FReply::Handled().ReleaseMouseCapture()
724 Возвращает FReply::Unhandled()
```

<a id="sym-173109"></a>

## UE::ImageWidgets::FImpl::FindGroup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 733 · function

```
const FGroup * UE::ImageWidgets::FImpl::FindGroup(const FName Name) const
```

AST · строки 733–741

```
735 Если (const int32* Index = GroupMapping.Find(Name))
737   Вызывает check(0 <= *Index && *Index < Groups.Num())
738   Возвращает Groups[*Index].Get()
740 Возвращает nullptr
```

<a id="sym-173110"></a>

## UE::ImageWidgets::FImpl::FindLookup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 743 · function

```
const FItemLookup * UE::ImageWidgets::FImpl::FindLookup(const FGuid & Guid) const
```

AST · строки 743–754

```
745 Если (const FItemLookup* Lookup = ItemMapping.Find(Guid))
747   Вызывает check(0 <= Lookup->GroupIndex && Lookup->GroupIndex < Groups.Num())
748   Вызывает check(0 <= Lookup->ItemIndex && Lookup->ItemIndex < Groups[Lookup->GroupIndex]->Items.Num())
750   Возвращает Lookup
753 Возвращает nullptr
```

<a id="sym-173111"></a>

## UE::ImageWidgets::FImpl::SortSelection

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 756 · function

```
void UE::ImageWidgets::FImpl::SortSelection(TArray<FGuid> & Selection) const
```

AST · строки 756–781

```
758 Объявляет — TArray<int32> GroupOffsets;
759 Вызывает GroupOffsets.Reserve(Groups.Num())
760 Объявляет — int32 Offset = 0;
761 Перебор — for (const TUniquePtr<FGroup>& Group : Groups)
763   Вызывает GroupOffsets.Add(Offset)
764   Обновляет Offset операцией += с Group->Items.Num()
767 Вызывает Algo::Sort(Selection, [&ItemMapping = ItemMapping, &GroupOffsets](const FGuid& A, const FGuid& B) { const FItemLookup *const LookupA = ItemMapping.Find(A); const FItemLookup *const LookupB = ItemMapping.Find(B); if (LookupA && !LookupB) return true; if (!LookupA && LookupB) return false; if (!LookupA && !LookupB) return false; const int32 PositionA = GroupOffsets[LookupA->GroupIndex] + LookupA->ItemIndex; const int32 PositionB = GroupOffsets[LookupB->GroupIndex] + LookupB->ItemIndex; return PositionA < PositionB; })
```

<a id="sym-173112"></a>

## UE::ImageWidgets::FImpl::SortSelection::__anoncc525cca0f02

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 768 · function

```
UE::ImageWidgets::FImpl::SortSelection::__anoncc525cca0f02(const FGuid& A, const FGuid& B)
```

Лямбда AST · строки 768–780

```
767 Захват лямбды — [&ItemMapping = ItemMapping, &GroupOffsets]
769 Объявляет — const FItemLookup *const LookupA = ItemMapping.Find(A);
770 Объявляет — const FItemLookup *const LookupB = ItemMapping.Find(B);
772 Если (LookupA && !LookupB)
772   Возвращает true
773 Если (!LookupA && LookupB)
773   Возвращает false
774 Если (!LookupA && !LookupB)
774   Возвращает false
776 Объявляет — const int32 PositionA = GroupOffsets[LookupA->GroupIndex] + LookupA->ItemIndex;
777 Объявляет — const int32 PositionB = GroupOffsets[LookupB->GroupIndex] + LookupB->ItemIndex;
779 Возвращает PositionA < PositionB
```

<a id="sym-173113"></a>

## UE::ImageWidgets::FImpl::UpdateGroupMapping

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 783 · function

```
void UE::ImageWidgets::FImpl::UpdateGroupMapping(const int32 StartingIndex)
```

AST · строки 783–799

```
785 Цикл — for (int32 GroupIndex = StartingIndex, NumGroups = Groups.Num(); GroupIndex < NumGroups; ++GroupIndex)
787   Объявляет — int32 *const GroupMappingIndex = GroupMapping.Find(Groups[GroupIndex]->Name);
788   Вызывает check(GroupMappingIndex)
789   Записывает в *GroupMappingIndex значение GroupIndex
791   Объявляет — const TArray<FItemType>& Items = Groups[GroupIndex]->Items;
792   Цикл — for (int32 ItemIndex = 0, NumItems = Items.Num(); ItemIndex < NumItems; ++ItemIndex)
794     Объявляет — FItemLookup *const Lookup = ItemMapping.Find(Items[ItemIndex]->Guid);
795     Вызывает check(Lookup)
796     Записывает в Lookup->GroupIndex значение GroupIndex
```

<a id="sym-173114"></a>

## UE::ImageWidgets::FImpl::UpdateItemMapping

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 801 · function

```
void UE::ImageWidgets::FImpl::UpdateItemMapping(TArray<FItemType> & Items,const int32 StartingIndex)
```

AST · строки 801–809

```
803 Цикл — for (int32 Index = StartingIndex, Num = Items.Num(); Index < Num; ++Index)
805   Объявляет — FItemLookup *const Lookup = ItemMapping.Find(Items[Index]->Guid);
806   Вызывает check(Lookup)
807   Записывает в Lookup->ItemIndex значение Index
```

<a id="sym-173115"></a>

## UE::ImageWidgets::SImageCatalog::Construct

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 811 · function

```
void UE::ImageWidgets::SImageCatalog::Construct(const FArguments & Args)
```

AST · строки 811–822

```
813 Объявляет — TSharedPtr<SScrollBox> Layout;
815 Операция — ChildSlot [ SAssignNew(Layout, SScrollBox) ]
820 Записывает в Impl значение MakePimpl<FImpl>(Args._DefaultGroupName, Args._DefaultGroupHeading, Args._SelectionMode, Args._bAllowSelectionAcrossGroups, Args._bShowEmptyGroups, Args._OnItemSelected, Args._OnGetGroupContextMenu, Args._OnGetItemsContextMenu, Layout)
```

<a id="sym-173116"></a>

## UE::ImageWidgets::SImageCatalog::GetDefaultGroupName

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 824 · function

```
FName UE::ImageWidgets::SImageCatalog::GetDefaultGroupName() const
```

Возвращает результат Impl->GetDefaultGroupName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 824–827

```
826 Возвращает Impl->GetDefaultGroupName()
```

<a id="sym-173117"></a>

## UE::ImageWidgets::SImageCatalog::AddGroup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 829 · function

```
bool UE::ImageWidgets::SImageCatalog::AddGroup(const FName Name,const FText & Heading)
```

Возвращает результат Impl->AddGroup с аргументами Name, Heading, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 829–832

```
831 Возвращает Impl->AddGroup(Name, Heading, nullptr)
```

<a id="sym-173118"></a>

## UE::ImageWidgets::SImageCatalog::AddGroup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 834 · function

```
bool UE::ImageWidgets::SImageCatalog::AddGroup(const FName Name,const FText & Heading,const FName BeforeGroupWithThisName)
```

Возвращает результат Impl->AddGroup с аргументами Name, Heading, &BeforeGroupWithThisName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 834–837

```
836 Возвращает Impl->AddGroup(Name, Heading, &BeforeGroupWithThisName)
```

<a id="sym-173119"></a>

## UE::ImageWidgets::SImageCatalog::RemoveGroup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 839 · function

```
TOptional<TArray<FGuid>> UE::ImageWidgets::SImageCatalog::RemoveGroup(const FName Name)
```

Возвращает результат Impl->RemoveGroup с аргументами Name, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 839–842

```
841 Возвращает Impl->RemoveGroup(Name, nullptr)
```

<a id="sym-173120"></a>

## UE::ImageWidgets::SImageCatalog::RemoveGroup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 844 · function

```
TOptional<TArray<FGuid>> UE::ImageWidgets::SImageCatalog::RemoveGroup(const FName Name,const FName GroupToMoveItemsInto)
```

Возвращает результат Impl->RemoveGroup с аргументами Name, &GroupToMoveItemsInto. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 844–847

```
846 Возвращает Impl->RemoveGroup(Name, &GroupToMoveItemsInto)
```

<a id="sym-173121"></a>

## UE::ImageWidgets::SImageCatalog::NumGroups

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 849 · function

```
int32 UE::ImageWidgets::SImageCatalog::NumGroups() const
```

Возвращает результат Impl->NumGroups без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 849–852

```
851 Возвращает Impl->NumGroups()
```

<a id="sym-173122"></a>

## UE::ImageWidgets::SImageCatalog::GetGroupNameAt

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 854 · function

```
TOptional<FName> UE::ImageWidgets::SImageCatalog::GetGroupNameAt(int32 Index) const
```

Возвращает результат Impl->GetGroupNameAt с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 854–857

```
856 Возвращает Impl->GetGroupNameAt(Index)
```

<a id="sym-173123"></a>

## UE::ImageWidgets::SImageCatalog::SetGroupHeading

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 859 · function

```
bool UE::ImageWidgets::SImageCatalog::SetGroupHeading(const FName Name,const FText & Heading)
```

Возвращает результат Impl->SetGroupHeading с аргументами Name, Heading. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 859–862

```
861 Возвращает Impl->SetGroupHeading(Name, Heading)
```

<a id="sym-173124"></a>

## UE::ImageWidgets::SImageCatalog::AddItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 864 · function

```
bool UE::ImageWidgets::SImageCatalog::AddItem(const FItemType & Item)
```

Возвращает результат Impl->AddItem с аргументами Item, nullptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 864–867

```
866 Возвращает Impl->AddItem(Item, nullptr, nullptr)
```

<a id="sym-173125"></a>

## UE::ImageWidgets::SImageCatalog::AddItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 869 · function

```
bool UE::ImageWidgets::SImageCatalog::AddItem(const FItemType & Item,const FGuid & BeforeItemWithThisGuid)
```

Возвращает результат Impl->AddItem с аргументами Item, nullptr, &BeforeItemWithThisGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 869–872

```
871 Возвращает Impl->AddItem(Item, nullptr, &BeforeItemWithThisGuid)
```

<a id="sym-173126"></a>

## UE::ImageWidgets::SImageCatalog::AddItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 874 · function

```
bool UE::ImageWidgets::SImageCatalog::AddItem(const TSharedPtr<FImageCatalogItemData> & Item,const FName Group)
```

Возвращает результат Impl->AddItem с аргументами Item, &Group, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 874–877

```
876 Возвращает Impl->AddItem(Item, &Group, nullptr)
```

<a id="sym-173127"></a>

## UE::ImageWidgets::SImageCatalog::AddItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 879 · function

```
bool UE::ImageWidgets::SImageCatalog::AddItem(const TSharedPtr<FImageCatalogItemData> & Item,const FName Group,const FGuid & BeforeItemWithThisGuid)
```

Возвращает результат Impl->AddItem с аргументами Item, &Group, &BeforeItemWithThisGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 879–882

```
881 Возвращает Impl->AddItem(Item, &Group, &BeforeItemWithThisGuid)
```

<a id="sym-173128"></a>

## UE::ImageWidgets::SImageCatalog::MoveItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 884 · function

```
bool UE::ImageWidgets::SImageCatalog::MoveItem(const FGuid & Guid,const FGuid & BeforeItemWithThisGuid)
```

Возвращает результат Impl->MoveItem с аргументами Guid, nullptr, &BeforeItemWithThisGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 884–887

```
886 Возвращает Impl->MoveItem(Guid, nullptr, &BeforeItemWithThisGuid)
```

<a id="sym-173129"></a>

## UE::ImageWidgets::SImageCatalog::MoveItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 889 · function

```
bool UE::ImageWidgets::SImageCatalog::MoveItem(const FGuid & Guid,FName Group)
```

Возвращает результат Impl->MoveItem с аргументами Guid, &Group, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 889–892

```
891 Возвращает Impl->MoveItem(Guid, &Group, nullptr)
```

<a id="sym-173130"></a>

## UE::ImageWidgets::SImageCatalog::MoveItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 894 · function

```
bool UE::ImageWidgets::SImageCatalog::MoveItem(const FGuid & Guid,FName Group,const FGuid & BeforeItemWithThisGuid)
```

Возвращает результат Impl->MoveItem с аргументами Guid, &Group, &BeforeItemWithThisGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 894–897

```
896 Возвращает Impl->MoveItem(Guid, &Group, &BeforeItemWithThisGuid)
```

<a id="sym-173131"></a>

## UE::ImageWidgets::SImageCatalog::RemoveItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 899 · function

```
bool UE::ImageWidgets::SImageCatalog::RemoveItem(const FGuid & Guid)
```

Возвращает результат Impl->RemoveItem с аргументами Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 899–902

```
901 Возвращает Impl->RemoveItem(Guid)
```

<a id="sym-173132"></a>

## UE::ImageWidgets::SImageCatalog::GetItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 904 · function

```
TSharedPtr<const FImageCatalogItemData> UE::ImageWidgets::SImageCatalog::GetItem(const FGuid & Guid) const
```

Возвращает результат Impl->GetItem с аргументами Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 904–907

```
906 Возвращает Impl->GetItem(Guid)
```

<a id="sym-173133"></a>

## UE::ImageWidgets::SImageCatalog::GetItemIndex

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 909 · function

```
TOptional<int32> UE::ImageWidgets::SImageCatalog::GetItemIndex(const FGuid & Guid) const
```

Возвращает результат Impl->GetItemIndex с аргументами Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 909–912

```
911 Возвращает Impl->GetItemIndex(Guid)
```

<a id="sym-173134"></a>

## UE::ImageWidgets::SImageCatalog::GetItemGroupNameAndIndex

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 914 · function

```
TOptional<TTuple<FName,int32>> UE::ImageWidgets::SImageCatalog::GetItemGroupNameAndIndex(const FGuid & Guid) const
```

Возвращает результат Impl->GetItemGroupNameAndIndex с аргументами Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 914–917

```
916 Возвращает Impl->GetItemGroupNameAndIndex(Guid)
```

<a id="sym-173135"></a>

## UE::ImageWidgets::SImageCatalog::GetItemAt

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 919 · function

```
TSharedPtr<const FImageCatalogItemData> UE::ImageWidgets::SImageCatalog::GetItemAt(const int32 Index) const
```

Возвращает результат Impl->GetItemAt с аргументами Index, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 919–922

```
921 Возвращает Impl->GetItemAt(Index, nullptr)
```

<a id="sym-173136"></a>

## UE::ImageWidgets::SImageCatalog::GetItemAt

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 924 · function

```
TSharedPtr<const FImageCatalogItemData> UE::ImageWidgets::SImageCatalog::GetItemAt(const int32 Index,const FName Group) const
```

Возвращает результат Impl->GetItemAt с аргументами Index, &Group. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 924–927

```
926 Возвращает Impl->GetItemAt(Index, &Group)
```

<a id="sym-173137"></a>

## UE::ImageWidgets::SImageCatalog::GetItemGuidAt

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 929 · function

```
TOptional<FGuid> UE::ImageWidgets::SImageCatalog::GetItemGuidAt(const int32 Index) const
```

Возвращает результат Impl->GetItemGuidAt с аргументами Index, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 929–932

```
931 Возвращает Impl->GetItemGuidAt(Index, nullptr)
```

<a id="sym-173138"></a>

## UE::ImageWidgets::SImageCatalog::GetItemGuidAt

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 934 · function

```
TOptional<FGuid> UE::ImageWidgets::SImageCatalog::GetItemGuidAt(const int32 Index,const FName Group) const
```

Возвращает результат Impl->GetItemGuidAt с аргументами Index, &Group. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 934–937

```
936 Возвращает Impl->GetItemGuidAt(Index, &Group)
```

<a id="sym-173139"></a>

## UE::ImageWidgets::SImageCatalog::NumItems

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 939 · function

```
int32 UE::ImageWidgets::SImageCatalog::NumItems() const
```

Возвращает результат Impl->NumItems с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 939–942

```
941 Возвращает Impl->NumItems(nullptr)
```

<a id="sym-173140"></a>

## UE::ImageWidgets::SImageCatalog::NumItems

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 944 · function

```
int32 UE::ImageWidgets::SImageCatalog::NumItems(FName Group) const
```

Возвращает результат Impl->NumItems с аргументами &Group. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 944–947

```
946 Возвращает Impl->NumItems(&Group)
```

<a id="sym-173141"></a>

## UE::ImageWidgets::SImageCatalog::GetItemGroupName

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 949 · function

```
TOptional<FName> UE::ImageWidgets::SImageCatalog::GetItemGroupName(const FGuid & Guid) const
```

Возвращает результат Impl->GetItemGroupName с аргументами Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 949–952

```
951 Возвращает Impl->GetItemGroupName(Guid)
```

<a id="sym-173142"></a>

## UE::ImageWidgets::SImageCatalog::SelectItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 954 · function

```
bool UE::ImageWidgets::SImageCatalog::SelectItem(const FGuid & Guid)
```

Возвращает результат Impl->SelectItem с аргументами Guid, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 954–957

```
956 Возвращает Impl->SelectItem(Guid, true)
```

<a id="sym-173143"></a>

## UE::ImageWidgets::SImageCatalog::DeselectItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 959 · function

```
bool UE::ImageWidgets::SImageCatalog::DeselectItem(const FGuid & Guid)
```

Возвращает результат Impl->SelectItem с аргументами Guid, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 959–962

```
961 Возвращает Impl->SelectItem(Guid, false)
```

<a id="sym-173144"></a>

## UE::ImageWidgets::SImageCatalog::ClearSelection

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 964 · function

```
void UE::ImageWidgets::SImageCatalog::ClearSelection()
```

Передаёт управление Impl->ClearSelection с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 964–967

```
966 Вызывает Impl->ClearSelection(nullptr)
```

<a id="sym-173145"></a>

## UE::ImageWidgets::SImageCatalog::ClearSelection

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 969 · function

```
bool UE::ImageWidgets::SImageCatalog::ClearSelection(FName Group)
```

Возвращает результат Impl->ClearSelection с аргументами &Group. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 969–972

```
971 Возвращает Impl->ClearSelection(&Group)
```

<a id="sym-173146"></a>

## UE::ImageWidgets::SImageCatalog::UpdateItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 974 · function

```
bool UE::ImageWidgets::SImageCatalog::UpdateItem(const FImageCatalogItemData & Item)
```

Возвращает результат Impl->UpdateItem с аргументами Item.Guid, &Item.Thumbnail, &Item.Name, &Item.Info, &Item.ToolTip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 974–977

```
976 Возвращает Impl->UpdateItem(Item.Guid, &Item.Thumbnail, &Item.Name, &Item.Info, &Item.ToolTip)
```

<a id="sym-173147"></a>

## UE::ImageWidgets::SImageCatalog::UpdateItemInfo

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 979 · function

```
bool UE::ImageWidgets::SImageCatalog::UpdateItemInfo(const FGuid & Guid,const FText & Info)
```

Возвращает результат Impl->UpdateItem с аргументами Guid, nullptr, nullptr, &Info, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 979–982

```
981 Возвращает Impl->UpdateItem(Guid, nullptr, nullptr, &Info, nullptr)
```

<a id="sym-173148"></a>

## UE::ImageWidgets::SImageCatalog::UpdateItemName

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 984 · function

```
bool UE::ImageWidgets::SImageCatalog::UpdateItemName(const FGuid & Guid,const FText & Name)
```

Возвращает результат Impl->UpdateItem с аргументами Guid, nullptr, &Name, nullptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 984–987

```
986 Возвращает Impl->UpdateItem(Guid, nullptr, &Name, nullptr, nullptr)
```

<a id="sym-173149"></a>

## UE::ImageWidgets::SImageCatalog::UpdateItemThumbnail

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 989 · function

```
bool UE::ImageWidgets::SImageCatalog::UpdateItemThumbnail(const FGuid & Guid,const FSlateBrush & Thumbnail)
```

Возвращает результат Impl->UpdateItem с аргументами Guid, &Thumbnail, nullptr, nullptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 989–992

```
991 Возвращает Impl->UpdateItem(Guid, &Thumbnail, nullptr, nullptr, nullptr)
```

<a id="sym-173150"></a>

## UE::ImageWidgets::SImageCatalog::UpdateItemToolTip

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalog.cpp, строка 994 · function

```
bool UE::ImageWidgets::SImageCatalog::UpdateItemToolTip(const FGuid & Guid,const FText & ToolTip)
```

Возвращает результат Impl->UpdateItem с аргументами Guid, nullptr, nullptr, nullptr, &ToolTip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 994–997

```
996 Возвращает Impl->UpdateItem(Guid, nullptr, nullptr, nullptr, &ToolTip)
```

<a id="sym-173151"></a>

## UE::ImageWidgets::SImageCatalogItem::Construct

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalogItem.cpp, строка 14 · function

```
void UE::ImageWidgets::SImageCatalogItem::Construct(const FArguments & InArgs,const TSharedPtr<FImageCatalogItemData> & InItemData)
```

AST · строки 14–60

```
16 Записывает в ItemData значение InItemData
18 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(2.0f, 2.0f)) .AutoWidth() [ SNew(SImage) .DesiredSizeOverride(FVector2D(32.0f, 32.0f)) .Image(this, &SImageCatalogItem::GetItemThumbnail) .ToolTipText(this, &SImageCatalogItem::GetItemToolTip) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(FMargin(1.0f, 1.0f)) [ SNew(STextBlock) .Text(this, &SImageCatalogItem::GetItemName) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(FMargin(1.0f, 1.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(STextBlock) .Text(this, &SImageCatalogItem::GetItemInfo) .TextStyle(&FAppStyle::Get(), "SmallText.Subdued") ] ] ] ]
```

<a id="sym-173152"></a>

## UE::ImageWidgets::SImageCatalogItem::GetItemInfo

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalogItem.cpp, строка 62 · function

```
FText UE::ImageWidgets::SImageCatalogItem::GetItemInfo() const
```

AST · строки 62–65

```
64 Возвращает ItemData->Info
```

<a id="sym-173153"></a>

## UE::ImageWidgets::SImageCatalogItem::GetItemName

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalogItem.cpp, строка 67 · function

```
FText UE::ImageWidgets::SImageCatalogItem::GetItemName() const
```

AST · строки 67–70

```
69 Возвращает ItemData->Name
```

<a id="sym-173154"></a>

## UE::ImageWidgets::SImageCatalogItem::GetItemThumbnail

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalogItem.cpp, строка 72 · function

```
const FSlateBrush * UE::ImageWidgets::SImageCatalogItem::GetItemThumbnail() const
```

Применяет унарный оператор & к ItemData->Thumbnail и возвращает результат.

AST · строки 72–75

```
74 Возвращает &ItemData->Thumbnail
```

<a id="sym-173155"></a>

## UE::ImageWidgets::SImageCatalogItem::GetItemToolTip

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalogItem.cpp, строка 77 · function

```
FText UE::ImageWidgets::SImageCatalogItem::GetItemToolTip() const
```

AST · строки 77–80

```
79 Возвращает ItemData->ToolTip
```

<a id="sym-173156"></a>

## UE::ImageWidgets::SImageCatalogItem::SLATE_BEGIN_ARGS

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalogItem.h, строка 18 · function

```
UE::ImageWidgets::SImageCatalogItem::SLATE_BEGIN_ARGS(SImageCatalogItem)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-173157"></a>

## UE::ImageWidgets::SImageCatalogItem::SLATE_END_ARGS

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalogItem.h, строка 19 · prototype

```
UE::ImageWidgets::SImageCatalogItem::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-173158"></a>

## UE::ImageWidgets::SImageCatalogItem::GetItemInfo

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalogItem.h, строка 24 · prototype

```
FText UE::ImageWidgets::SImageCatalogItem::GetItemInfo() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173152)

<a id="sym-173159"></a>

## UE::ImageWidgets::SImageCatalogItem::GetItemName

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalogItem.h, строка 25 · prototype

```
FText UE::ImageWidgets::SImageCatalogItem::GetItemName() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173153)

<a id="sym-173160"></a>

## UE::ImageWidgets::SImageCatalogItem::GetItemThumbnail

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalogItem.h, строка 26 · prototype

```
const FSlateBrush * UE::ImageWidgets::SImageCatalogItem::GetItemThumbnail() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173154)

<a id="sym-173161"></a>

## UE::ImageWidgets::SImageCatalogItem::GetItemToolTip

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageCatalogItem.h, строка 27 · prototype

```
FText UE::ImageWidgets::SImageCatalogItem::GetItemToolTip() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173155)

<a id="sym-173162"></a>

## UE::ImageWidgets::FStatusBarExtension::~FStatusBarExtension

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 23 · prototype

```
UE::ImageWidgets::FStatusBarExtension::~FStatusBarExtension()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-173163"></a>

## UE::ImageWidgets::SImageViewport::FStatusBarExtender::AddExtension

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 31 · function

```
void UE::ImageWidgets::SImageViewport::FStatusBarExtender::AddExtension(FName ExtensionHook,EExtensionHook::Position HookPosition,const TSharedPtr<FUICommandList> & Commands,const FDelegate & Delegate)
```

Границы Ctags · строки 31–39

```
34 Объявляет — const TPimplPtr<FStatusBarExtension>& Extension = Extensions.Emplace_GetRef(MakePimpl<FStatusBarExtension>());
35 Записывает в Extension->Hook значение ExtensionHook
36 Записывает в Extension->HookPosition значение HookPosition
37 Записывает в Extension->CommandList значение Commands
38 Записывает в Extension->Delegate значение Delegate
```

<a id="sym-173164"></a>

## UE::ImageWidgets::SImageViewport::FStatusBarExtender::Apply

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 41 · function

```
void UE::ImageWidgets::SImageViewport::FStatusBarExtender::Apply(FName ExtensionHook,EExtensionHook::Position HookPosition,SHorizontalBox & HorizontalBox) const
```

Границы Ctags · строки 41–50

```
43 Перебор — for (const TPimplPtr<FStatusBarExtension>& Extension : Extensions)
45   Если (Extension->Hook == ExtensionHook && Extension->HookPosition == HookPosition)
47     Вызывает Extension->Delegate.ExecuteIfBound(HorizontalBox)
```

<a id="sym-173165"></a>

## UE::ImageWidgets::__anonb92c422f0102

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 54 · function

```
UE::ImageWidgets::__anonb92c422f0102(const FGuid& Guid)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — [this]
54 Возвращает ImageViewer->IsValidImage(Guid)
```

<a id="sym-173166"></a>

## UE::ImageWidgets::__anonb92c422f0202

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 55 · function

```
UE::ImageWidgets::__anonb92c422f0202
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — [this]
55 Возвращает ImageViewer->GetCurrentImageInfo().Guid
```

<a id="sym-173167"></a>

## UE::ImageWidgets::__anonb92c422f0302

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 56 · function

```
UE::ImageWidgets::__anonb92c422f0302(const FGuid& Guid)
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [this]
56 Возвращает ImageViewer->GetImageName(Guid)
```

<a id="sym-173168"></a>

## UE::ImageWidgets::SImageViewport::SImageViewport

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 52 · function

```
UE::ImageWidgets::SImageViewport::SImageViewport()
```

AST · строки 52–58

```
53 Инициализирует — : ABComparison(MakePimpl<FImageABComparison>( FImageABComparison::FImageIsValid::CreateLambda([this](const FGuid& Guid) { return ImageViewer->IsValidImage(Guid); }), FImageABComparison::FGetCurrentImageGuid::CreateLambda([this] { return ImageViewer->GetCurrentImageInfo().Guid; }), FImageABComparison::FGetImageName::CreateLambda([this](const FGuid& Guid) { return ImageViewer->GetImageName(Guid); })))
57 Пустое тело функции.
```

<a id="sym-173169"></a>

## UE::ImageWidgets::SImageViewport::~SImageViewport

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 60 · function

```
UE::ImageWidgets::SImageViewport::~SImageViewport()
```

Передаёт управление FImageWidgetsCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает FImageWidgetsCommands::Unregister()
```

<a id="sym-173170"></a>

## UE::ImageWidgets::SImageViewport::BindCommands

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 65 · function

```
void UE::ImageWidgets::SImageViewport::BindCommands()
```

AST · строки 65–141

```
67 Объявляет — const FImageWidgetsCommands& Commands = FImageWidgetsCommands::Get();
69 Объявляет — auto ToggleOverlay = [this] { ViewportOverlay->SetVisibility(ViewportOverlay->GetVisibility() == EVisibility::Visible ? EVisibility::Hidden : EVisibility::Visible); };
74 Вызывает CommandList->MapAction( Commands.ToggleOverlay, FExecuteAction::CreateLambda(ToggleOverlay) )
81 Объявляет — auto MapZoom = [this](const TSharedPtr<FUICommandInfo>& Command, double ZoomFactor) { CommandList->MapAction( Command, FExecuteAction::CreateSP(ImageViewportClient.ToSharedRef(), &FImageViewportClient::SetZoom, FImageViewportController::EZoomMode::Custom, ZoomFactor)); };
88 Вызывает MapZoom(Commands.Zoom12, 0.125)
89 Вызывает MapZoom(Commands.Zoom25, 0.25)
90 Вызывает MapZoom(Commands.Zoom50, 0.5)
91 Вызывает MapZoom(Commands.Zoom100, 1.0)
92 Вызывает MapZoom(Commands.Zoom200, 2.0)
93 Вызывает MapZoom(Commands.Zoom400, 4.0)
94 Вызывает MapZoom(Commands.Zoom800, 8.0)
96 Объявляет — auto MapZoomFitFill = [this](const TSharedPtr<FUICommandInfo>& Command, FImageViewportController::EZoomMode ZoomMode) { CommandList->MapAction( Command, FExecuteAction::CreateSP(ImageViewportClient.ToSharedRef(), &FImageViewportClient::SetZoom, ZoomMode, 0.0), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, ZoomMode] { return ImageViewportClient->GetZoom().Mode == ZoomMode; })); };
105 Вызывает MapZoomFitFill(Commands.ZoomFit, FImageViewportController::EZoomMode::Fit)
106 Вызывает MapZoomFitFill(Commands.ZoomFill, FImageViewportController::EZoomMode::Fill)
110 Вызывает CommandList->MapAction( Commands.MipMinus, FExecuteAction::CreateLambda([this]() { const int32 CurrentMip = ImageViewportClient->GetMipLevel(); int32 NumMips = 0; if (ImageViewer.IsValid()) { const IImageViewer::FImageInfo ImageInfo = ImageViewer->GetCurrentImageInfo(); if (ImageInfo.bIsValid) { NumMips = ImageInfo.NumMips; } } if (NumMips > 0 && CurrentMip < NumMips - 1) { ImageViewportClient->SetMipLevel(CurrentMip + 1); } }))
131 Вызывает CommandList->MapAction( Commands.MipPlus, FExecuteAction::CreateLambda([this]() { const int32 CurrentMip = ImageViewportClient->GetMipLevel(); if (CurrentMip > INDEX_NONE) { ImageViewportClient->SetMipLevel(CurrentMip - 1); } }))
```

<a id="sym-173171"></a>

## UE::ImageWidgets::SImageViewport::BindCommands::__anonb92c422f0402

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 70 · function

```
UE::ImageWidgets::SImageViewport::BindCommands::__anonb92c422f0402
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [this]
71 Вызывает ViewportOverlay->SetVisibility(ViewportOverlay->GetVisibility() == EVisibility::Visible ? EVisibility::Hidden : EVisibility::Visible)
```

<a id="sym-173172"></a>

## UE::ImageWidgets::SImageViewport::BindCommands::__anonb92c422f0502

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 82 · function

```
UE::ImageWidgets::SImageViewport::BindCommands::__anonb92c422f0502(const TSharedPtr<FUICommandInfo>& Command, double ZoomFactor)
```

Лямбда AST · строки 82–86

```
81 Захват лямбды — [this]
83 Вызывает CommandList->MapAction( Command, FExecuteAction::CreateSP(ImageViewportClient.ToSharedRef(), &FImageViewportClient::SetZoom, FImageViewportController::EZoomMode::Custom, ZoomFactor))
```

<a id="sym-173173"></a>

## UE::ImageWidgets::SImageViewport::BindCommands::__anonb92c422f0602

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 97 · function

```
UE::ImageWidgets::SImageViewport::BindCommands::__anonb92c422f0602(const TSharedPtr<FUICommandInfo>& Command, FImageViewportController::EZoomMode ZoomMode)
```

Лямбда AST · строки 97–103

```
96 Захват лямбды — [this]
98 Вызывает CommandList->MapAction( Command, FExecuteAction::CreateSP(ImageViewportClient.ToSharedRef(), &FImageViewportClient::SetZoom, ZoomMode, 0.0), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, ZoomMode] { return ImageViewportClient->GetZoom().Mode == ZoomMode; }))
```

<a id="sym-173174"></a>

## UE::ImageWidgets::SImageViewport::BindCommands::__anonb92c422f0602::__anonb92c422f0702

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 102 · function

```
UE::ImageWidgets::SImageViewport::BindCommands::__anonb92c422f0602::__anonb92c422f0702
```

Лямбда AST · строки 102–102

```
102 Захват лямбды — [this, ZoomMode]
102 Возвращает ImageViewportClient->GetZoom().Mode == ZoomMode
```

<a id="sym-173175"></a>

## UE::ImageWidgets::SImageViewport::BindCommands::__anonb92c422f0802

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 113 · function

```
UE::ImageWidgets::SImageViewport::BindCommands::__anonb92c422f0802()
```

Лямбда AST · строки 113–130

```
112 Захват лямбды — [this]
114 Объявляет — const int32 CurrentMip = ImageViewportClient->GetMipLevel();
116 Объявляет — int32 NumMips = 0;
117 Если (ImageViewer.IsValid())
119   Объявляет — const IImageViewer::FImageInfo ImageInfo = ImageViewer->GetCurrentImageInfo();
120   Если (ImageInfo.bIsValid)
122     Записывает в NumMips значение ImageInfo.NumMips
126 Если (NumMips > 0 && CurrentMip < NumMips - 1)
128   Вызывает ImageViewportClient->SetMipLevel(CurrentMip + 1)
```

<a id="sym-173176"></a>

## UE::ImageWidgets::SImageViewport::BindCommands::__anonb92c422f0902

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 134 · function

```
UE::ImageWidgets::SImageViewport::BindCommands::__anonb92c422f0902()
```

Лямбда AST · строки 134–140

```
133 Захват лямбды — [this]
135 Объявляет — const int32 CurrentMip = ImageViewportClient->GetMipLevel();
136 Если (CurrentMip > INDEX_NONE)
138   Вызывает ImageViewportClient->SetMipLevel(CurrentMip - 1)
```

<a id="sym-173177"></a>

## UE::ImageWidgets::SImageViewport::Construct

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 143 · function

```
void UE::ImageWidgets::SImageViewport::Construct(const FArguments & InArgs,const TSharedRef<IImageViewer> & InImageViewer)
```

AST · строки 143–192

```
145 Вызывает FImageWidgetsCommands::Register()
147 Записывает в ImageViewer значение InImageViewer
148 Вызывает check(ImageViewer.IsValid())
150 Записывает в ToolbarExtender значение InArgs._ToolbarExtender
151 Записывает в ToolbarExtenderStyle значение InArgs._ToolbarExtenderStyle
152 Записывает в ToolbarExtenderStyleName значение InArgs._ToolbarExtenderStyleName
154 Записывает в StatusBarExtender значение InArgs._StatusBarExtender
156 Записывает в DrawSettings значение InArgs._DrawSettings
157 Записывает в OverlaySettings значение InArgs._OverlaySettings
158 Записывает в bABComparisonEnabled значение InArgs._bABComparisonEnabled
160 Объявляет — auto GetImageSize = [this] { if (ImageViewer.IsValid()) { const IImageViewer::FImageInfo ImageInfo = ImageViewer->GetCurrentImageInfo(); return ImageInfo.Size; } return FIntPoint::ZeroValue; };
170 Объявляет — auto DrawImage = [this](FViewport* Viewport, FCanvas* Canvas, const IImageViewer::FDrawProperties& DrawProperties) { ImageViewer->DrawCurrentImage(Viewport, Canvas, DrawProperties); };
175 Объявляет — auto GetDrawSettings = [this] { return DrawSettings.Get({}); };
180 Записывает в ImageViewportClient значение MakeShareable(new FImageViewportClient( StaticCastWeakPtr<SEditorViewport>(AsWeak()), FGetImageSize::CreateLambda(GetImageSize), FDrawImage::CreateLambda(DrawImage), FGetDrawSettings::CreateLambda(GetDrawSettings), FGetLayoutAndDPIScaleFactor::CreateRaw(this, &SImageViewport::GetLayoutAndDPIScaleFactor), FGetLayoutScaleFactor::CreateRaw(this, &SImageViewport::GetLayoutScaleFactor), ABComparison.Get(), InArgs._ControllerSettings) )
191 Вызывает SEditorViewport::Construct(SEditorViewport::FArguments())
```

<a id="sym-173178"></a>

## UE::ImageWidgets::SImageViewport::Construct::__anonb92c422f0a02

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 161 · function

```
UE::ImageWidgets::SImageViewport::Construct::__anonb92c422f0a02
```

Лямбда AST · строки 161–168

```
160 Захват лямбды — [this]
162 Если (ImageViewer.IsValid())
164   Объявляет — const IImageViewer::FImageInfo ImageInfo = ImageViewer->GetCurrentImageInfo();
165   Возвращает ImageInfo.Size
167 Возвращает FIntPoint::ZeroValue
```

<a id="sym-173179"></a>

## UE::ImageWidgets::SImageViewport::Construct::__anonb92c422f0b02

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 171 · function

```
UE::ImageWidgets::SImageViewport::Construct::__anonb92c422f0b02(FViewport* Viewport, FCanvas* Canvas, const IImageViewer::FDrawProperties& DrawProperties)
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — [this]
172 Вызывает ImageViewer->DrawCurrentImage(Viewport, Canvas, DrawProperties)
```

<a id="sym-173180"></a>

## UE::ImageWidgets::SImageViewport::Construct::__anonb92c422f0c02

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 176 · function

```
UE::ImageWidgets::SImageViewport::Construct::__anonb92c422f0c02
```

Лямбда AST · строки 176–178

```
175 Захват лямбды — [this]
177 Возвращает DrawSettings.Get({})
```

<a id="sym-173181"></a>

## UE::ImageWidgets::SImageViewport::ResetController

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 194 · function

```
void UE::ImageWidgets::SImageViewport::ResetController(FIntPoint ImageSize) const
```

Передаёт управление ImageViewportClient->ResetController с аргументами ImageSize. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает ImageViewportClient->ResetController(ImageSize)
```

<a id="sym-173182"></a>

## UE::ImageWidgets::SImageViewport::ResetMip

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 199 · function

```
void UE::ImageWidgets::SImageViewport::ResetMip() const
```

AST · строки 199–216

```
201 Объявляет — const int32 SelectedMip = ImageViewportClient->GetMipLevel();
202 Если (SelectedMip != INDEX_NONE)
204   Если (ImageViewer.IsValid())
206     Объявляет — const IImageViewer::FImageInfo ImageInfo = ImageViewer->GetCurrentImageInfo();
207     Если (ImageInfo.bIsValid)
209       Если (ImageInfo.NumMips <= SelectedMip)
211         Вызывает ImageViewportClient->SetMipLevel(ImageInfo.NumMips - 1)
```

<a id="sym-173183"></a>

## UE::ImageWidgets::SImageViewport::ResetZoom

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 218 · function

```
void UE::ImageWidgets::SImageViewport::ResetZoom(FIntPoint ImageSize) const
```

Передаёт управление ImageViewportClient->ResetZoom с аргументами ImageSize. Сам вызов записан как отдельная инструкция.

AST · строки 218–221

```
220 Вызывает ImageViewportClient->ResetZoom(ImageSize)
```

<a id="sym-173184"></a>

## UE::ImageWidgets::SImageViewport::GetParentToolbar

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 223 · function

```
TSharedPtr<SViewportToolBar> UE::ImageWidgets::SImageViewport::GetParentToolbar() const
```

AST · строки 223–226

```
225 Возвращает ImageViewportToolbar
```

<a id="sym-173185"></a>

## UE::ImageWidgets::SImageViewport::GetPixelCoordinatesUnderCursor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 228 · function

```
SImageViewport::FPixelCoordinatesUnderCursorResult UE::ImageWidgets::SImageViewport::GetPixelCoordinatesUnderCursor() const
```

AST · строки 228–232

```
230 Объявляет — const auto [PixelCoordsValid, PixelCoords] = ImageViewportClient->GetPixelCoordinatesUnderCursor();
231 Возвращает {PixelCoordsValid, PixelCoords}
```

<a id="sym-173186"></a>

## UE::ImageWidgets::SImageViewport::RequestRedraw

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 234 · function

```
void UE::ImageWidgets::SImageViewport::RequestRedraw() const
```

AST · строки 234–241

```
236 Объявляет — const TSharedPtr<FEditorViewportClient> ViewportClient = GetViewportClient();
237 Если (ViewportClient.IsValid())
239   Вызывает ViewportClient->RedrawRequested(ViewportClient->Viewport)
```

<a id="sym-173187"></a>

## UE::ImageWidgets::SImageViewport::MakeEditorViewportClient

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 243 · function

```
TSharedRef<FEditorViewportClient> UE::ImageWidgets::SImageViewport::MakeEditorViewportClient()
```

AST · строки 243–251

```
245 Если (!Client.IsValid())
247   Записывает в Client значение ImageViewportClient
250 Возвращает Client.ToSharedRef()
```

<a id="sym-173188"></a>

## UE::ImageWidgets::SImageViewport::MakeViewportToolbarOverlay

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 253 · function

```
TSharedRef<SWidget> UE::ImageWidgets::SImageViewport::MakeViewportToolbarOverlay()
```

AST · строки 253–305

```
255 Объявляет — auto HasImage = [this] { if (ImageViewer.IsValid()) { const IImageViewer::FImageInfo ImageInfo = ImageViewer->GetCurrentImageInfo(); return ImageInfo.bIsValid; } return false; };
265 Объявляет — auto GetNumMips = [this] { if (ImageViewer.IsValid()) { const IImageViewer::FImageInfo ImageInfo = ImageViewer->GetCurrentImageInfo(); if (ImageInfo.bIsValid) { return ImageInfo.NumMips; } } return 0; };
279 Объявляет — auto GetImageGuid = [this] { return ImageViewer.IsValid() ? ImageViewer->GetCurrentImageInfo().Guid : FGuid(); };
284 Объявляет — auto GetOverlaySettings = [this] { return OverlaySettings.Get({}); };
289 Вызывает SAssignNew(ImageViewportToolbar, SImageViewportToolbar, StaticCastSharedPtr<FImageViewportClient>(Client), CommandList, SImageViewportToolbar::FConstructParameters{ SImageViewportToolbar::FHasImage::CreateLambda(HasImage), SImageViewportToolbar::FNumMips::CreateLambda(GetNumMips), SImageViewportToolbar::FImageGuid::CreateLambda(GetImageGuid), FGetLayoutAndDPIScaleFactor::CreateRaw(this, &SImageViewport::GetLayoutAndDPIScaleFactor), SImageViewportToolbar::FGetOverlaySettings::CreateLambda(GetOverlaySettings), bABComparisonEnabled ? ABComparison.Get() : nullptr, ToolbarExtender, ToolbarExtenderStyle, ToolbarExtenderStyleName })
300 Вызывает ToolbarExtender.Reset()
301 Записывает в ToolbarExtenderStyle значение nullptr
302 Записывает в ToolbarExtenderStyleName значение FName()
304 Возвращает ImageViewportToolbar.ToSharedRef()
```

<a id="sym-173189"></a>

## UE::ImageWidgets::SImageViewport::MakeViewportToolbarOverlay::__anonb92c422f0d02

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 256 · function

```
UE::ImageWidgets::SImageViewport::MakeViewportToolbarOverlay::__anonb92c422f0d02
```

Лямбда AST · строки 256–263

```
255 Захват лямбды — [this]
257 Если (ImageViewer.IsValid())
259   Объявляет — const IImageViewer::FImageInfo ImageInfo = ImageViewer->GetCurrentImageInfo();
260   Возвращает ImageInfo.bIsValid
262 Возвращает false
```

<a id="sym-173190"></a>

## UE::ImageWidgets::SImageViewport::MakeViewportToolbarOverlay::__anonb92c422f0e02

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 266 · function

```
UE::ImageWidgets::SImageViewport::MakeViewportToolbarOverlay::__anonb92c422f0e02
```

Лямбда AST · строки 266–277

```
265 Захват лямбды — [this]
267 Если (ImageViewer.IsValid())
269   Объявляет — const IImageViewer::FImageInfo ImageInfo = ImageViewer->GetCurrentImageInfo();
270   Если (ImageInfo.bIsValid)
272     Возвращает ImageInfo.NumMips
276 Возвращает 0
```

<a id="sym-173191"></a>

## UE::ImageWidgets::SImageViewport::MakeViewportToolbarOverlay::__anonb92c422f0f02

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 280 · function

```
UE::ImageWidgets::SImageViewport::MakeViewportToolbarOverlay::__anonb92c422f0f02
```

Лямбда AST · строки 280–282

```
279 Захват лямбды — [this]
281 Возвращает ImageViewer.IsValid() ? ImageViewer->GetCurrentImageInfo().Guid : FGuid()
```

<a id="sym-173192"></a>

## UE::ImageWidgets::SImageViewport::MakeViewportToolbarOverlay::__anonb92c422f1002

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 285 · function

```
UE::ImageWidgets::SImageViewport::MakeViewportToolbarOverlay::__anonb92c422f1002
```

Лямбда AST · строки 285–287

```
284 Захват лямбды — [this]
286 Возвращает OverlaySettings.Get({})
```

<a id="sym-173193"></a>

## UE::ImageWidgets::SImageViewport::PopulateViewportOverlays

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 307 · function

```
void UE::ImageWidgets::SImageViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

AST · строки 307–320

```
309 Операция — Overlay->AddSlot() .VAlign(VAlign_Top) [ MakeViewportToolbarOverlay() ]
315 Операция — Overlay->AddSlot() .VAlign(VAlign_Bottom) [ MakeStatusBar(Overlay) ]
```

<a id="sym-173194"></a>

## UE::ImageWidgets::SImageViewport::OnArrangeChildren

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 322 · function

```
void UE::ImageWidgets::SImageViewport::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 322–327

```
324 Вызывает SEditorViewport::OnArrangeChildren(AllottedGeometry, ArrangedChildren)
326 Записывает в AllottedGeometryScale значение AllottedGeometry.Scale
```

<a id="sym-173195"></a>

## UE::ImageWidgets::SImageViewport::GetDPIScaleFactor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 329 · function

```
float UE::ImageWidgets::SImageViewport::GetDPIScaleFactor() const
```

AST · строки 329–336

```
331 Если (const TSharedPtr<SWindow> TopLevelWindow = FSlateApplication::Get().FindWidgetWindow(SharedThis(this)); TopLevelWindow.IsValid())
333   Возвращает TopLevelWindow->GetDPIScaleFactor()
335 Возвращает 1.0f
```

<a id="sym-173196"></a>

## UE::ImageWidgets::SImageViewport::GetLayoutScaleFactor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 338 · function

```
float UE::ImageWidgets::SImageViewport::GetLayoutScaleFactor() const
```

AST · строки 338–346

```
340 Объявляет — const float DPI = GetDPIScaleFactor();
341 Если (DPI > SMALL_NUMBER)
343   Возвращает FMath::Max(AllottedGeometryScale / DPI, SMALL_NUMBER)
345 Возвращает 1.0f
```

<a id="sym-173197"></a>

## UE::ImageWidgets::SImageViewport::GetLayoutAndDPIScaleFactor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 348 · function

```
float UE::ImageWidgets::SImageViewport::GetLayoutAndDPIScaleFactor() const
```

Возвращает результат FMath::Max с аргументами AllottedGeometryScale, SMALL_NUMBER. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает FMath::Max(AllottedGeometryScale, SMALL_NUMBER)
```

<a id="sym-173198"></a>

## UE::ImageWidgets::SImageViewport::GetPickerLabel

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 353 · function

```
FText UE::ImageWidgets::SImageViewport::GetPickerLabel() const
```

AST · строки 353–420

```
355 Если (!ImageViewer.IsValid())
357   Возвращает {}
360 Объявляет — const IImageViewer::FImageInfo ImageInfo = ImageViewer->GetCurrentImageInfo();
361 Если (ImageInfo.bIsValid)
363   Объявляет — const auto [PixelCoordsValid, PixelCoords] = ImageViewportClient->GetPixelCoordinatesUnderCursor();
364   Если (PixelCoordsValid)
366     Объявляет — const FIntPoint PixelCoordsInt(PixelCoords.X, PixelCoords.Y);
367     Если (0 <= PixelCoordsInt.X && 0 <= PixelCoordsInt.Y && PixelCoordsInt.X < ImageInfo.Size.X && PixelCoordsInt.Y < ImageInfo.Size.Y)
369       Объявляет — const int32 MipIndex = FMath::Max(0, ImageViewportClient->GetMipLevel());
371       Объявляет — const FIntPoint MipPixelCoords = [&PixelCoordsInt, MipIndex] { FIntPoint Coords = PixelCoordsInt; if (MipIndex > 0) { Coords.X /= 1 << MipIndex; Coords.Y /= 1 << MipIndex; } return Coords; }();
382       Объявляет — const TOptional<TVariant<FColor, FLinearColor>> PixelColor = ImageViewer->GetCurrentImagePixelColor(MipPixelCoords, MipIndex);
384       Объявляет — auto CoordsAndColorText = [&MipPixelCoords](const auto* Color, const FNumberFormattingOptions& Formatting) { return FText::Format( LOCTEXT("CoordinatesWithColor", "x={0} y={1}   <RichTextBlock.Red>{2}</> <RichTextBlock.Green>{3}</> <RichTextBlock.Blue>{4}</> {5}"), FText::AsNumber(MipPixelCoords.X), FText::AsNumber(MipPixelCoords.Y), FText::AsNumber(Color->R, &Formatting), FText::AsNumber(Color->G, &Formatting), FText::AsNumber(Color->B, &Formatting), FText::AsNumber(Color->A, &Formatting)); };
393       Объявляет — FNumberFormattingOptions FormattingByte;
394       Вызывает FormattingByte.SetMinimumIntegralDigits(3)
396       Объявляет — FNumberFormattingOptions FormattingFloat;
397       Вызывает FormattingFloat.SetMinimumFractionalDigits(3)
398       Вызывает FormattingFloat.SetMaximumFractionalDigits(3)
400       Если (PixelColor.IsSet())
402         Объявляет — const TVariant<FColor, FLinearColor>& PixelColorValue = PixelColor.GetValue();
403         Если (const FColor* Color = PixelColorValue.TryGet<FColor>())
405           Возвращает CoordsAndColorText(Color, FormattingByte)
407         Если (const FLinearColor* ColorLinear = PixelColorValue.TryGet<FLinearColor>())
409           Возвращает CoordsAndColorText(ColorLinear, FormattingFloat)
413       Возвращает FText::Format( LOCTEXT("CoordinatesOnly", "x={0} y={1}"), FText::AsNumber(MipPixelCoords.X), FText::AsNumber(MipPixelCoords.Y))
419 Возвращает {}
```

<a id="sym-173199"></a>

## UE::ImageWidgets::SImageViewport::GetPickerLabel::__anonb92c422f1102

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 372 · function

```
UE::ImageWidgets::SImageViewport::GetPickerLabel::__anonb92c422f1102
```

Лямбда AST · строки 372–380

```
371 Захват лямбды — [&PixelCoordsInt, MipIndex]
373 Объявляет — FIntPoint Coords = PixelCoordsInt;
374 Если (MipIndex > 0)
376   Обновляет Coords.X операцией /= с 1 << MipIndex
377   Обновляет Coords.Y операцией /= с 1 << MipIndex
379 Возвращает Coords
```

<a id="sym-173200"></a>

## UE::ImageWidgets::SImageViewport::GetPickerLabel::__anonb92c422f1202

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 385 · function

```
UE::ImageWidgets::SImageViewport::GetPickerLabel::__anonb92c422f1202(const auto* Color, const FNumberFormattingOptions& Formatting)
```

Лямбда AST · строки 385–391

```
384 Захват лямбды — [&MipPixelCoords]
386 Возвращает FText::Format( LOCTEXT("CoordinatesWithColor", "x={0} y={1}   <RichTextBlock.Red>{2}</> <RichTextBlock.Green>{3}</> <RichTextBlock.Blue>{4}</> {5}"), FText::AsNumber(MipPixelCoords.X), FText::AsNumber(MipPixelCoords.Y), FText::AsNumber(Color->R, &Formatting), FText::AsNumber(Color->G, &Formatting), FText::AsNumber(Color->B, &Formatting), FText::AsNumber(Color->A, &Formatting))
```

<a id="sym-173201"></a>

## UE::ImageWidgets::SImageViewport::GetResolutionLabel

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 422 · function

```
FText UE::ImageWidgets::SImageViewport::GetResolutionLabel() const
```

AST · строки 422–442

```
424 Если (ImageViewer.IsValid())
426   Объявляет — const IImageViewer::FImageInfo ImageInfo = ImageViewer->GetCurrentImageInfo();
427   Если (ImageInfo.bIsValid)
429     Объявляет — FIntPoint Size = ImageInfo.Size;
431     Объявляет — const int32 Mip = ImageViewportClient->GetMipLevel();
432     Если (Mip > 0)
434       Записывает в Size.X значение FMath::Max(1, Size.X / (1 << Mip))
435       Записывает в Size.Y значение FMath::Max(1, Size.Y / (1 << Mip))
438     Возвращает FText::Format(LOCTEXT("Resolution", "{0} \u00D7 {1}"), FText::AsNumber(Size.X), FText::AsNumber(Size.Y))
441 Возвращает {}
```

<a id="sym-173202"></a>

## UE::ImageWidgets::SImageViewport::MakeStatusBar

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 444 · function

```
TSharedRef<SWidget> UE::ImageWidgets::SImageViewport::MakeStatusBar(TSharedRef<SOverlay> Overlay)
```

AST · строки 444–509

```
446 Объявляет — const FMargin SlotPadding(6.0f, 2.0f);
448 Объявляет — const TSharedPtr<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
450 Объявляет — auto ApplyHook = [this, &HorizontalBox](FName ExtensionHook, EExtensionHook::Position HookPosition) { if (ExtensionHook != NAME_None && StatusBarExtender.IsValid()) { StatusBarExtender->Apply(ExtensionHook, HookPosition, *HorizontalBox); } };
458 Вызывает ApplyHook(FName("StatusBarLeft"), EExtensionHook::Before)
460 Операция — HorizontalBox->AddSlot() .Padding(SlotPadding) .AutoWidth() .HAlign(HAlign_Left) [ SNew(STextBlock) .Visibility_Lambda([&OverlaySettings = OverlaySettings] { return OverlaySettings.IsSet() && OverlaySettings.Get().bDisableStatusBarLeft ? EVisibility::Collapsed : EVisibility::Visible; }) .Text(this, &SImageViewport::GetResolutionLabel) ]
473 Вызывает ApplyHook(FName("StatusBarLeft"), EExtensionHook::After)
475 Вызывает ApplyHook(FName("StatusBarCenter"), EExtensionHook::Before)
477 Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Center) [ SNullWidget::NullWidget // This is deliberately left empty. // It allows for adding toolbar extensions though. ]
486 Вызывает ApplyHook(FName("StatusBarCenter"), EExtensionHook::After)
488 Вызывает ApplyHook(FName("StatusBarRight"), EExtensionHook::Before)
490 Операция — HorizontalBox->AddSlot() .Padding(SlotPadding) .AutoWidth() .HAlign(HAlign_Right) [ SNew(SRichTextBlock) .Visibility_Lambda([&OverlaySettings = OverlaySettings] { return OverlaySettings.IsSet() && OverlaySettings.Get().bDisableStatusBarRight ? EVisibility::Collapsed : EVisibility::Visible; }) .Text(this, &SImageViewport::GetPickerLabel) .DecoratorStyleSet(&FImageWidgetsStyle::Get()) ]
504 Вызывает ApplyHook(FName("StatusBarRight"), EExtensionHook::After)
506 Вызывает StatusBarExtender.Reset()
508 Возвращает HorizontalBox.ToSharedRef()
```

<a id="sym-173203"></a>

## UE::ImageWidgets::SImageViewport::MakeStatusBar::__anonb92c422f1302

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 451 · function

```
UE::ImageWidgets::SImageViewport::MakeStatusBar::__anonb92c422f1302(FName ExtensionHook, EExtensionHook::Position HookPosition)
```

Лямбда AST · строки 451–456

```
450 Захват лямбды — [this, &HorizontalBox]
452 Если (ExtensionHook != NAME_None && StatusBarExtender.IsValid())
454   Вызывает StatusBarExtender->Apply(ExtensionHook, HookPosition, *HorizontalBox)
```

<a id="sym-173204"></a>

## UE::ImageWidgets::SImageViewport::MakeStatusBar::__anonb92c422f1402

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 467 · function

```
UE::ImageWidgets::SImageViewport::MakeStatusBar::__anonb92c422f1402
```

Лямбда AST · строки 467–469

```
466 Захват лямбды — [&OverlaySettings = OverlaySettings]
468 Возвращает OverlaySettings.IsSet() && OverlaySettings.Get().bDisableStatusBarLeft ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-173205"></a>

## UE::ImageWidgets::SImageViewport::MakeStatusBar::__anonb92c422f1502

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewport.cpp, строка 497 · function

```
UE::ImageWidgets::SImageViewport::MakeStatusBar::__anonb92c422f1502
```

Лямбда AST · строки 497–499

```
496 Захват лямбды — [&OverlaySettings = OverlaySettings]
498 Возвращает OverlaySettings.IsSet() && OverlaySettings.Get().bDisableStatusBarRight ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-173206"></a>

## UE::ImageWidgets::SImageViewportToolbar::Construct

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 23 · function

```
void UE::ImageWidgets::SImageViewportToolbar::Construct(const FArguments & InArgs,const TSharedPtr<FImageViewportClient> & InViewportClient,const TSharedPtr<FUICommandList> & InCommandList,FConstructParameters Parameters)
```

AST · строки 23–75

```
26 Записывает в ViewportClient значение InViewportClient
27 Записывает в CommandList значение InCommandList
28 Вызывает check(ViewportClient.IsValid())
29 Вызывает check(CommandList.IsValid())
31 Записывает в HasImage значение MoveTemp(Parameters.HasImage)
32 Записывает в NumMips значение MoveTemp(Parameters.NumMips)
33 Записывает в ImageGuid значение MoveTemp(Parameters.ImageGuid)
34 Записывает в GetLayoutAndDPIScaleFactor значение MoveTemp(Parameters.GetLayoutAndDPIScaleFactor)
35 Записывает в GetOverlaySettings значение MoveTemp(Parameters.GetOverlaySettings)
36 Вызывает check(HasImage.IsBound())
37 Вызывает check(NumMips.IsBound())
38 Вызывает check(ImageGuid.IsBound())
39 Вызывает check(GetLayoutAndDPIScaleFactor.IsBound())
40 Вызывает check(GetOverlaySettings.IsBound())
42 Записывает в ABComparison значение Parameters.ABComparison
44 Записывает в ToolbarExtenderStyle значение Parameters.ToolbarExtenderStyle
45 Записывает в ToolbarExtenderStyleName значение Parameters.ToolbarExtenderStyleName
47 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("EditorViewportToolBar.Background")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ MakeLeftToolbar(Parameters.ToolbarExtender) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Center) [ MakeCenterToolbar(Parameters.ToolbarExtender, ABComparison != nullptr) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ MakeRightToolbar(Parameters.ToolbarExtender) ] ] ]
74 Вызывает SViewportToolBar::Construct(SViewportToolBar::FArguments())
```

<a id="sym-173207"></a>

## UE::ImageWidgets::SImageViewportToolbar::GetToolbarBuilder

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 77 · function

```
FSlimHorizontalToolBarBuilder UE::ImageWidgets::SImageViewportToolbar::GetToolbarBuilder(const TSharedPtr<FExtender> & Extender) const
```

AST · строки 77–89

```
79 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(CommandList, FMultiBoxCustomization::None, Extender, true);
81 Объявляет — const ISlateStyle* Style = ToolbarExtenderStyle ? ToolbarExtenderStyle : &FAppStyle::Get();
82 Объявляет — const FName StyleName = ToolbarExtenderStyle && !ToolbarExtenderStyleName.IsNone() ? ToolbarExtenderStyleName : FName("EditorViewportToolBar");
83 Вызывает ToolbarBuilder.SetStyle(Style, StyleName)
85 Вызывает ToolbarBuilder.SetIsFocusable(false)
86 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
88 Возвращает ToolbarBuilder
```

<a id="sym-173208"></a>

## UE::ImageWidgets::SImageViewportToolbar::MakeLeftToolbar

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 91 · function

```
TSharedRef<SWidget> UE::ImageWidgets::SImageViewportToolbar::MakeLeftToolbar(const TSharedPtr<FExtender> & Extender)
```

AST · строки 91–126

```
93 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder = GetToolbarBuilder(Extender);
95 Вызывает ToolbarBuilder.BeginSection("ToolbarLeft")
97 Вызывает ToolbarBuilder.BeginBlockGroup()
99 Вызывает ToolbarBuilder.AddWidget( SNew(SEditorViewportToolbarMenu) .ParentToolBar(SharedThis(this)) .Cursor(EMouseCursor::Default) .Label(this, &SImageViewportToolbar::GetZoomMenuLabel) .OnGetMenuContent(this, &SImageViewportToolbar::MakeZoomMenu) .IsEnabled_Lambda([this] { return HasImage.Execute(); }) .Visibility(this, &SImageViewportToolbar::GetZoomMenuVisibility) )
109 Вызывает ToolbarBuilder.AddSeparator()
111 Вызывает ToolbarBuilder.AddWidget( SNew(SEditorViewportToolbarMenu) .ParentToolBar(SharedThis(this)) .Cursor(EMouseCursor::Default) .Label(this, &SImageViewportToolbar::GetMipMenuLabel) .OnGetMenuContent(this, &SImageViewportToolbar::MakeMipMenu) .IsEnabled_Lambda([this] { return HasImage.Execute(); }) .Visibility(this, &SImageViewportToolbar::GetMipMenuVisibility) )
121 Вызывает ToolbarBuilder.EndBlockGroup()
123 Вызывает ToolbarBuilder.EndSection()
125 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-173209"></a>

## UE::ImageWidgets::SImageViewportToolbar::MakeLeftToolbar::__anonc19b85c20102

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 105 · function

```
UE::ImageWidgets::SImageViewportToolbar::MakeLeftToolbar::__anonc19b85c20102
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — [this]
105 Возвращает HasImage.Execute()
```

<a id="sym-173210"></a>

## UE::ImageWidgets::SImageViewportToolbar::MakeLeftToolbar::__anonc19b85c20202

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 117 · function

```
UE::ImageWidgets::SImageViewportToolbar::MakeLeftToolbar::__anonc19b85c20202
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [this]
117 Возвращает HasImage.Execute()
```

<a id="sym-173211"></a>

## UE::ImageWidgets::SImageViewportToolbar::MakeCenterToolbar

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 128 · function

```
TSharedRef<SWidget> UE::ImageWidgets::SImageViewportToolbar::MakeCenterToolbar(const TSharedPtr<FExtender> & Extender,bool bEnableABComparison)
```

AST · строки 128–192

```
130 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder = GetToolbarBuilder(Extender);
132 Вызывает ToolbarBuilder.BeginSection("ToolbarCenter")
134 Вызывает ToolbarBuilder.AddSeparator()
136 Если (bEnableABComparison && ABComparison)
138   Объявляет — auto GetTextButton = [this](const FString& Label, const FCheckBoxStyle* ButtonStyle, FImageABComparison::EAorB AorB) { return SNew(SCheckBox) .Style(ButtonStyle) .Visibility(this, &SImageViewportToolbar::GetABVisibility) .IsEnabled_Lambda([this, AorB] { return ABComparison->CanSetABComparison(AorB); }) .IsChecked_Lambda([this, AorB] { return ABComparison->ABComparisonIsSet(AorB) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, AorB](const ECheckBoxState State) { ABComparison->SetABComparison(AorB, State != ECheckBoxState::Checked ? FGuid() : ImageGuid.Execute()); }) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("EditorViewportToolBar.Font")) .Text(FText::FromString(Label)) .ToolTipText_Lambda([&ABComparison = ABComparison, AorB] { return ABComparison->ABComparisonIsSet(AorB) ? ABComparison->GetName(AorB) : FText(); }) .Margin(FMargin(2.0f, 0.0f)) ]; };
167   Объявляет — const FCheckBoxStyle* ButtonStyleStart = &FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("EditorViewportToolBar.ToggleButton.Start");
168   Объявляет — const FCheckBoxStyle* ButtonStyleEnd = &FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("EditorViewportToolBar.ToggleButton.End");
170   Объявляет — const TSharedRef<SHorizontalBox> RGBA = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ GetTextButton("A", ButtonStyleStart, FImageABComparison::EAorB::A) ] + SHorizontalBox::Slot() .AutoWidth() [ GetTextButton("B", ButtonStyleEnd, FImageABComparison::EAorB::B) ];
182   Вызывает ToolbarBuilder.AddToolBarWidget(RGBA)
185 Вызывает ToolbarBuilder.AddSeparator()
187 Вызывает ToolbarBuilder.EndSection()
189 Вызывает ToolbarBuilder.AddSeparator()
191 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-173212"></a>

## UE::ImageWidgets::SImageViewportToolbar::MakeCenterToolbar::__anonc19b85c20302

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 139 · function

```
UE::ImageWidgets::SImageViewportToolbar::MakeCenterToolbar::__anonc19b85c20302(const FString& Label, const FCheckBoxStyle* ButtonStyle, FImageABComparison::EAorB AorB)
```

Лямбда AST · строки 139–165

```
138 Захват лямбды — [this]
140 Возвращает SNew(SCheckBox) .Style(ButtonStyle) .Visibility(this, &SImageViewportToolbar::GetABVisibility) .IsEnabled_Lambda([this, AorB] { return ABComparison->CanSetABComparison(AorB); }) .IsChecked_Lambda([this, AorB] { return ABComparison->ABComparisonIsSet(AorB) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, AorB](const ECheckBoxState State) { ABComparison->SetABComparison(AorB, State != ECheckBoxState::Checked ? FGuid() : ImageGuid.Execute()); }) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("EditorViewportToolBar.Font")) .Text(FText::FromString(Label)) .ToolTipText_Lambda([&ABComparison = ABComparison, AorB] { return ABComparison->ABComparisonIsSet(AorB) ? ABComparison->GetName(AorB) : FText(); }) .Margin(FMargin(2.0f, 0.0f)) ]
```

<a id="sym-173213"></a>

## UE::ImageWidgets::SImageViewportToolbar::MakeCenterToolbar::__anonc19b85c20302::__anonc19b85c20402

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 144 · function

```
UE::ImageWidgets::SImageViewportToolbar::MakeCenterToolbar::__anonc19b85c20302::__anonc19b85c20402
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [this, AorB]
145 Возвращает ABComparison->CanSetABComparison(AorB)
```

<a id="sym-173214"></a>

## UE::ImageWidgets::SImageViewportToolbar::MakeCenterToolbar::__anonc19b85c20302::__anonc19b85c20502

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 148 · function

```
UE::ImageWidgets::SImageViewportToolbar::MakeCenterToolbar::__anonc19b85c20302::__anonc19b85c20502
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [this, AorB]
149 Возвращает ABComparison->ABComparisonIsSet(AorB) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-173215"></a>

## UE::ImageWidgets::SImageViewportToolbar::MakeCenterToolbar::__anonc19b85c20302::__anonc19b85c20602

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 152 · function

```
UE::ImageWidgets::SImageViewportToolbar::MakeCenterToolbar::__anonc19b85c20302::__anonc19b85c20602(const ECheckBoxState State)
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — [this, AorB]
153 Вызывает ABComparison->SetABComparison(AorB, State != ECheckBoxState::Checked ? FGuid() : ImageGuid.Execute())
```

<a id="sym-173216"></a>

## UE::ImageWidgets::SImageViewportToolbar::MakeCenterToolbar::__anonc19b85c20302::__anonc19b85c20702

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 160 · function

```
UE::ImageWidgets::SImageViewportToolbar::MakeCenterToolbar::__anonc19b85c20302::__anonc19b85c20702
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — [&ABComparison = ABComparison, AorB]
161 Возвращает ABComparison->ABComparisonIsSet(AorB) ? ABComparison->GetName(AorB) : FText()
```

<a id="sym-173217"></a>

## UE::ImageWidgets::SImageViewportToolbar::MakeRightToolbar

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 194 · function

```
TSharedRef<SWidget> UE::ImageWidgets::SImageViewportToolbar::MakeRightToolbar(const TSharedPtr<FExtender> & Extender)
```

AST · строки 194–207

```
196 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder = GetToolbarBuilder(Extender);
198 Вызывает ToolbarBuilder.BeginSection("ToolbarRight")
204 Вызывает ToolbarBuilder.EndSection()
206 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-173218"></a>

## UE::ImageWidgets::SImageViewportToolbar::GetZoomMenuLabel

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 209 · function

```
FText UE::ImageWidgets::SImageViewportToolbar::GetZoomMenuLabel() const
```

AST · строки 209–229

```
211 Объявляет — const FImageViewportController::FZoomSettings ZoomSettings = ViewportClient->GetZoom();
213 Объявляет — const float LayoutAndDPIScaleFactor = GetLayoutAndDPIScaleFactor.Execute();
215 Объявляет — const double Zoom = ZoomSettings.Zoom / LayoutAndDPIScaleFactor;
216 Объявляет — FNumberFormattingOptions FormattingOptions;
217 Вызывает FormattingOptions.SetMaximumFractionalDigits(Zoom < 1.0 ? (Zoom < 0.1 ? 2 : 1) : 0)
218 Объявляет — const FText ZoomPercentage = FText::AsPercent(Zoom, &FormattingOptions);
220 Если (ZoomSettings.Mode == FImageViewportController::EZoomMode::Custom)
222   Возвращает ZoomPercentage
225 Возвращает FText::Format( LOCTEXT("ZoomFitFill", "{0} {1}"), FText::FromString(ZoomSettings.Mode == FImageViewportController::EZoomMode::Fit ? "Fit" : "Fill"), ZoomPercentage)
```

<a id="sym-173219"></a>

## UE::ImageWidgets::SImageViewportToolbar::MakeZoomMenu

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 231 · function

```
TSharedRef<SWidget> UE::ImageWidgets::SImageViewportToolbar::MakeZoomMenu() const
```

AST · строки 231–249

```
233 Объявляет — FMenuBuilder MenuBuilder(true, CommandList, nullptr, false, &FAppStyle::Get(), false);
235 Объявляет — const auto& Commands = FImageWidgetsCommands::Get();
237 Вызывает MenuBuilder.AddMenuEntry(Commands.Zoom12)
238 Вызывает MenuBuilder.AddMenuEntry(Commands.Zoom25)
239 Вызывает MenuBuilder.AddMenuEntry(Commands.Zoom50)
240 Вызывает MenuBuilder.AddMenuEntry(Commands.Zoom100)
241 Вызывает MenuBuilder.AddMenuEntry(Commands.Zoom200)
242 Вызывает MenuBuilder.AddMenuEntry(Commands.Zoom400)
243 Вызывает MenuBuilder.AddMenuEntry(Commands.Zoom800)
244 Вызывает MenuBuilder.AddSeparator()
245 Вызывает MenuBuilder.AddMenuEntry(Commands.ZoomFit)
246 Вызывает MenuBuilder.AddMenuEntry(Commands.ZoomFill)
248 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-173220"></a>

## UE::ImageWidgets::SImageViewportToolbar::GetZoomMenuVisibility

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 251 · function

```
EVisibility UE::ImageWidgets::SImageViewportToolbar::GetZoomMenuVisibility() const
```

AST · строки 251–254

```
253 Возвращает !GetOverlaySettings.Execute().bDisableZoomButton ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-173221"></a>

## UE::ImageWidgets::SImageViewportToolbar::GetMipMenuVisibility

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 256 · function

```
EVisibility UE::ImageWidgets::SImageViewportToolbar::GetMipMenuVisibility() const
```

AST · строки 256–259

```
258 Возвращает !GetOverlaySettings.Execute().bDisableMipButton && NumMips.Execute() > 1 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-173222"></a>

## UE::ImageWidgets::SImageViewportToolbar::GetABVisibility

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 261 · function

```
EVisibility UE::ImageWidgets::SImageViewportToolbar::GetABVisibility() const
```

AST · строки 261–264

```
263 Возвращает !GetOverlaySettings.Execute().bDisableABComparisonButtons ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-173223"></a>

## UE::ImageWidgets::SImageViewportToolbar::GetMipMenuLabel

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 266 · function

```
FText UE::ImageWidgets::SImageViewportToolbar::GetMipMenuLabel() const
```

AST · строки 266–270

```
268 Объявляет — const int32 Mip = ViewportClient->GetMipLevel();
269 Возвращает FText::Format(LOCTEXT("Mip", "Mip {0}"), Mip == INDEX_NONE ? ImageViewportToolbar_Local::Auto : FText::AsNumber(Mip))
```

<a id="sym-173224"></a>

## UE::ImageWidgets::SImageViewportToolbar::MakeMipMenu

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 272 · function

```
TSharedRef<SWidget> UE::ImageWidgets::SImageViewportToolbar::MakeMipMenu() const
```

AST · строки 272–313

```
274 Объявляет — FMenuBuilder MenuBuilder(true, nullptr, nullptr, false, &FAppStyle::Get(), false);
276 Объявляет — auto AddMenuEntry = [this, &MenuBuilder](const TAttribute<FText>& Label, const TAttribute<FText>& ToolTip, int32 MipLevel) { MenuBuilder.AddMenuEntry( Label, ToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ViewportClient.ToSharedRef(), &FImageViewportClient::SetMipLevel, MipLevel), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, MipLevel]() { return ViewportClient->GetMipLevel() == MipLevel; }) ), NAME_None, EUserInterfaceActionType::RadioButton ); };
292 Вызывает AddMenuEntry(ImageViewportToolbar_Local::Auto, LOCTEXT("MipLevelAuto_Tooltip", "Choose Mip Level automatically"), INDEX_NONE)
294 Если (NumMips.IsBound())
296   Объявляет — const int32 Num = NumMips.Execute();
297   Если (Num > 1)
299     Вызывает MenuBuilder.AddSeparator()
301     Цикл — for (int32 Mip = 0; Mip < Num; ++Mip)
303       Объявляет — const FText MipText = FText::AsNumber(Mip);
305       Вызывает AddMenuEntry(FText::Format(LOCTEXT("MipLevel", "Mip {0}"), MipText), FText::Format(LOCTEXT("MipLevel_Tooltip", "Display Mip Level {0}"), MipText), Mip)
312 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-173225"></a>

## UE::ImageWidgets::SImageViewportToolbar::MakeMipMenu::__anonc19b85c20802

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 277 · function

```
UE::ImageWidgets::SImageViewportToolbar::MakeMipMenu::__anonc19b85c20802(const TAttribute<FText>& Label, const TAttribute<FText>& ToolTip, int32 MipLevel)
```

Лямбда AST · строки 277–290

```
276 Захват лямбды — [this, &MenuBuilder]
278 Вызывает MenuBuilder.AddMenuEntry( Label, ToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(ViewportClient.ToSharedRef(), &FImageViewportClient::SetMipLevel, MipLevel), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, MipLevel]() { return ViewportClient->GetMipLevel() == MipLevel; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
```

<a id="sym-173226"></a>

## UE::ImageWidgets::SImageViewportToolbar::MakeMipMenu::__anonc19b85c20802::__anonc19b85c20902

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.cpp, строка 285 · function

```
UE::ImageWidgets::SImageViewportToolbar::MakeMipMenu::__anonc19b85c20802::__anonc19b85c20902()
```

Лямбда AST · строки 285–285

```
285 Захват лямбды — [this, MipLevel]
285 Возвращает ViewportClient->GetMipLevel() == MipLevel
```

<a id="sym-173227"></a>

## UE::ImageWidgets::SImageViewportToolbar::DECLARE_DELEGATE_RetVal

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.h, строка 28 · function

```
UE::ImageWidgets::SImageViewportToolbar::DECLARE_DELEGATE_RetVal(bool,FHasImage)
```

Границы Ctags · строки 28–33

```
33 Пустое тело функции.
```

<a id="sym-173228"></a>

## UE::ImageWidgets::SImageViewportToolbar::Construct

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.h, строка 50 · prototype

```
void UE::ImageWidgets::SImageViewportToolbar::Construct(const FArguments & InArgs,const TSharedPtr<FImageViewportClient> & InViewportClient,const TSharedPtr<FUICommandList> & InCommandList,FConstructParameters Parameters)
```

[Разбор связанной реализации](symbols-0174.md#sym-173206)

<a id="sym-173229"></a>

## UE::ImageWidgets::SImageViewportToolbar::GetToolbarBuilder

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.h, строка 54 · prototype

```
FSlimHorizontalToolBarBuilder UE::ImageWidgets::SImageViewportToolbar::GetToolbarBuilder(const TSharedPtr<FExtender> & Extender) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173207)

<a id="sym-173230"></a>

## UE::ImageWidgets::SImageViewportToolbar::MakeLeftToolbar

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.h, строка 55 · prototype

```
TSharedRef<SWidget> UE::ImageWidgets::SImageViewportToolbar::MakeLeftToolbar(const TSharedPtr<FExtender> & Extender)
```

[Разбор связанной реализации](symbols-0174.md#sym-173208)

<a id="sym-173231"></a>

## UE::ImageWidgets::SImageViewportToolbar::MakeCenterToolbar

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.h, строка 56 · prototype

```
TSharedRef<SWidget> UE::ImageWidgets::SImageViewportToolbar::MakeCenterToolbar(const TSharedPtr<FExtender> & Extender,bool bEnableABComparison)
```

[Разбор связанной реализации](symbols-0174.md#sym-173211)

<a id="sym-173232"></a>

## UE::ImageWidgets::SImageViewportToolbar::MakeRightToolbar

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.h, строка 57 · prototype

```
TSharedRef<SWidget> UE::ImageWidgets::SImageViewportToolbar::MakeRightToolbar(const TSharedPtr<FExtender> & Extender)
```

[Разбор связанной реализации](symbols-0174.md#sym-173217)

<a id="sym-173233"></a>

## UE::ImageWidgets::SImageViewportToolbar::GetZoomMenuVisibility

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.h, строка 59 · prototype

```
EVisibility UE::ImageWidgets::SImageViewportToolbar::GetZoomMenuVisibility() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173220)

<a id="sym-173234"></a>

## UE::ImageWidgets::SImageViewportToolbar::GetMipMenuVisibility

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.h, строка 60 · prototype

```
EVisibility UE::ImageWidgets::SImageViewportToolbar::GetMipMenuVisibility() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173221)

<a id="sym-173235"></a>

## UE::ImageWidgets::SImageViewportToolbar::GetABVisibility

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.h, строка 61 · prototype

```
EVisibility UE::ImageWidgets::SImageViewportToolbar::GetABVisibility() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173222)

<a id="sym-173236"></a>

## UE::ImageWidgets::SImageViewportToolbar::GetMipMenuLabel

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.h, строка 62 · prototype

```
FText UE::ImageWidgets::SImageViewportToolbar::GetMipMenuLabel() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173223)

<a id="sym-173237"></a>

## UE::ImageWidgets::SImageViewportToolbar::MakeMipMenu

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.h, строка 63 · prototype

```
TSharedRef<SWidget> UE::ImageWidgets::SImageViewportToolbar::MakeMipMenu() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173224)

<a id="sym-173238"></a>

## UE::ImageWidgets::SImageViewportToolbar::GetZoomMenuLabel

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.h, строка 65 · prototype

```
FText UE::ImageWidgets::SImageViewportToolbar::GetZoomMenuLabel() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173218)

<a id="sym-173239"></a>

## UE::ImageWidgets::SImageViewportToolbar::MakeZoomMenu

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Private/SImageViewportToolbar.h, строка 66 · prototype

```
TSharedRef<SWidget> UE::ImageWidgets::SImageViewportToolbar::MakeZoomMenu() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173219)

<a id="sym-173240"></a>

## UE::ImageWidgets::IImageViewer::FDrawProperties::FABComparison::IsActive

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/IImageViewer.h, строка 77 · function

```
bool UE::ImageWidgets::IImageViewer::FDrawProperties::FABComparison::IsActive() const
```

AST · строки 77–77

```
77 Возвращает GuidA.IsValid() && GuidB.IsValid()
```

<a id="sym-173241"></a>

## UE::ImageWidgets::IImageViewer::GetCurrentImageInfo

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/IImageViewer.h, строка 105 · prototype

```
FImageInfo UE::ImageWidgets::IImageViewer::GetCurrentImageInfo() const
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-173242"></a>

## UE::ImageWidgets::IImageViewer::DrawCurrentImage

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/IImageViewer.h, строка 113 · prototype

```
void UE::ImageWidgets::IImageViewer::DrawCurrentImage(FViewport * Viewport,FCanvas * Canvas,const FDrawProperties & Properties)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-173243"></a>

## UE::ImageWidgets::IImageViewer::GetCurrentImagePixelColor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/IImageViewer.h, строка 121 · prototype

```
TOptional<TVariant<FColor,FLinearColor>> UE::ImageWidgets::IImageViewer::GetCurrentImagePixelColor(FIntPoint PixelCoords,int32 MipLevel) const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-173244"></a>

## UE::ImageWidgets::IImageViewer::OnImageSelected

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/IImageViewer.h, строка 128 · prototype

```
void UE::ImageWidgets::IImageViewer::OnImageSelected(const FGuid & Guid)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-173245"></a>

## UE::ImageWidgets::IImageViewer::IsValidImage

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/IImageViewer.h, строка 135 · prototype

```
bool UE::ImageWidgets::IImageViewer::IsValidImage(const FGuid & Guid) const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-173246"></a>

## UE::ImageWidgets::IImageViewer::GetImageName

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/IImageViewer.h, строка 142 · prototype

```
FText UE::ImageWidgets::IImageViewer::GetImageName(const FGuid & Guid) const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-173247"></a>

## UE::ImageWidgets::IImageViewer::~IImageViewer

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/IImageViewer.h, строка 145 · prototype

```
UE::ImageWidgets::IImageViewer::~IImageViewer()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-173248"></a>

## UE::ImageWidgets::FImageCatalogItemData::FImageCatalogItemData

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 16 · prototype

```
UE::ImageWidgets::FImageCatalogItemData::FImageCatalogItemData(FGuid Guid,const FSlateBrush & Brush,const FText & Name,const FText & Info,const FText & ToolTip)
```

[Разбор связанной реализации](symbols-0174.md#sym-173041)

<a id="sym-173249"></a>

## UE::ImageWidgets::SImageCatalog::DECLARE_DELEGATE_OneParam

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 46 · function

```
UE::ImageWidgets::SImageCatalog::DECLARE_DELEGATE_OneParam(FOnItemSelected,const FGuid &)
```

Границы Ctags · строки 46–67

```
66 Пустое тело функции.
```

<a id="sym-173250"></a>

## UE::ImageWidgets::SImageCatalog::SLATE_ARGUMENT

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 70 · prototype

```
UE::ImageWidgets::SImageCatalog::SLATE_ARGUMENT(FName,DefaultGroupName)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Name of the default group, i.e. the group that gets used when no group is explicitly specified.
```

<a id="sym-173251"></a>

## UE::ImageWidgets::SImageCatalog::GetDefaultGroupName

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 103 · prototype

```
FName UE::ImageWidgets::SImageCatalog::GetDefaultGroupName() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173116)

Комментарий исходника

```
@returns The name of the default group.
```

<a id="sym-173252"></a>

## UE::ImageWidgets::SImageCatalog::AddGroup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 111 · prototype

```
bool UE::ImageWidgets::SImageCatalog::AddGroup(FName Name,const FText & Heading)
```

[Разбор связанной реализации](symbols-0174.md#sym-173117)

Комментарий исходника

```
Add a custom group to the catalog.
@param Name Unique identifier for the group.
@param Heading Header text to be used for the group; no header will be shown if this is empty.
@returns False if a group with the given name already exits, otherwise true.
```

<a id="sym-173253"></a>

## UE::ImageWidgets::SImageCatalog::AddGroup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 121 · prototype

```
bool UE::ImageWidgets::SImageCatalog::AddGroup(FName Name,const FText & Heading,FName BeforeGroupWithThisName)
```

[Разбор связанной реализации](symbols-0174.md#sym-173118)

Комментарий исходника

```
Add a custom group to the catalog before an already existing group.
@param Name Unique identifier for the group.
@param Heading Header text to be used for the group; no header will be shown if this is empty.
@param BeforeGroupWithThisName Name of an already existing group before which the new custom group is going to be added.
@returns False if a group with the given name already exits or if the group before which the new group is supposed to be added does not exist,
otherwise true.
```

<a id="sym-173254"></a>

## UE::ImageWidgets::SImageCatalog::SetGroupHeading

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 129 · prototype

```
bool UE::ImageWidgets::SImageCatalog::SetGroupHeading(FName Name,const FText & Heading)
```

[Разбор связанной реализации](symbols-0174.md#sym-173123)

Комментарий исходника

```
Set the header text for an existing group.
@param Name Unique identifier for the group.
@param Heading Header text to be used for the group; no header will be shown if this is empty.
@returns False if a group with the given name does not exist, otherwise true.
```

<a id="sym-173255"></a>

## UE::ImageWidgets::SImageCatalog::RemoveGroup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 137 · prototype

```
TOptional<TArray<FGuid>> UE::ImageWidgets::SImageCatalog::RemoveGroup(FName Name)
```

[Разбор связанной реализации](symbols-0174.md#sym-173119)

Комментарий исходника

```
Remove an existing group and any items in the group.
@param Name Unique identifier of the group; must not be the default group name.
@returns An empty value if a group with the given name does not exist, otherwise a list of unique identifiers for the items that were in the group
and got removed from the catalog.
```

<a id="sym-173256"></a>

## UE::ImageWidgets::SImageCatalog::RemoveGroup

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 147 · prototype

```
TOptional<TArray<FGuid>> UE::ImageWidgets::SImageCatalog::RemoveGroup(FName Name,FName GroupToMoveItemsInto)
```

[Разбор связанной реализации](symbols-0174.md#sym-173120)

Комментарий исходника

```
Remove an existing group, and moves any items in the group into another group.
Note that if the other group does not exist, the items get moved into the default group instead.
@param Name Unique identifier of the group; must not be the default group name.
@param GroupToMoveItemsInto Name of an already existing group in which the items from the removed group get moved into.
@returns An empty value if a group with the given name does not exist, otherwise a list of unique identifiers for the items that were in the group
and got moved into the other group.
```

<a id="sym-173257"></a>

## UE::ImageWidgets::SImageCatalog::NumGroups

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 153 · prototype

```
int32 UE::ImageWidgets::SImageCatalog::NumGroups() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173121)

Комментарий исходника

```
Return the number of groups in the catalog including the default group.
@returns The number of groups in the catalog.
```

<a id="sym-173258"></a>

## UE::ImageWidgets::SImageCatalog::GetGroupNameAt

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 160 · prototype

```
TOptional<FName> UE::ImageWidgets::SImageCatalog::GetGroupNameAt(int32 Index) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173122)

Комментарий исходника

```
Return the name of the group at a given position.
@param Index Position of the group, with 0 being the first, and @see NumGroups() - 1 being the last.
@returns An empty value if the given position is invalid, otherwise the name of the group at that position.
```

<a id="sym-173259"></a>

## UE::ImageWidgets::SImageCatalog::AddItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 167 · prototype

```
bool UE::ImageWidgets::SImageCatalog::AddItem(const TSharedPtr<FImageCatalogItemData> & Item)
```

Комментарий исходника

```
Add an item to the default group.
@param Item Data for the item that is being added.
@returns True if the item was added successfully.
```

<a id="sym-173260"></a>

## UE::ImageWidgets::SImageCatalog::AddItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 176 · prototype

```
bool UE::ImageWidgets::SImageCatalog::AddItem(const TSharedPtr<FImageCatalogItemData> & Item,const FGuid & BeforeItemWithThisGuid)
```

Комментарий исходника

```
Add an item to the default group right before an existing item.
If the unique identifier for the other item is invalid or not in the default group, the item will be added at the end of the default group instead.
@param Item Data for the item that is being added.
@param BeforeItemWithThisGuid Unique identifier of the other item before which the new item should be added.
@returns True if the item was added successfully.
```

<a id="sym-173261"></a>

## UE::ImageWidgets::SImageCatalog::AddItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 184 · prototype

```
bool UE::ImageWidgets::SImageCatalog::AddItem(const TSharedPtr<FImageCatalogItemData> & Item,FName Group)
```

[Разбор связанной реализации](symbols-0174.md#sym-173126)

Комментарий исходника

```
Add an item to an existing group.
@param Item Data for the item that should be added.
@param Group Name of the existing group to which the item should be added. 
@returns False if a group with the given name does not exist, otherwise true.
```

<a id="sym-173262"></a>

## UE::ImageWidgets::SImageCatalog::AddItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 194 · prototype

```
bool UE::ImageWidgets::SImageCatalog::AddItem(const TSharedPtr<FImageCatalogItemData> & Item,FName Group,const FGuid & BeforeItemWithThisGuid)
```

[Разбор связанной реализации](symbols-0174.md#sym-173127)

Комментарий исходника

```
Add an item to an existing group right before an existing item.
If the unique identifier for the other item is invalid or not in the given group, the item will be added at the end of the group instead.
@param Item Data for the item that should be added.
@param Group Name of the existing group to which the item should be added.
@param BeforeItemWithThisGuid Unique identifier of the other item before which the new item should be added.
@returns False if a group with the given name does not exist, otherwise true.
```

<a id="sym-173263"></a>

## UE::ImageWidgets::SImageCatalog::MoveItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 203 · prototype

```
bool UE::ImageWidgets::SImageCatalog::MoveItem(const FGuid & Guid,const FGuid & BeforeItemWithThisGuid)
```

[Разбор связанной реализации](symbols-0174.md#sym-173128)

Комментарий исходника

```
Move an already existing item before another item within the same group.
@param Guid The unique identifier of the existing item that should be moved.
@param BeforeItemWithThisGuid Unique identifier of the other item before which the item should be moved.
@returns False if the item to be moved or the item before which it should be moved does not exist or if both are not in the same group,
otherwise true.
```

<a id="sym-173264"></a>

## UE::ImageWidgets::SImageCatalog::MoveItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 212 · prototype

```
bool UE::ImageWidgets::SImageCatalog::MoveItem(const FGuid & Guid,FName Group)
```

[Разбор связанной реализации](symbols-0174.md#sym-173129)

Комментарий исходника

```
Move an already existing item to another group.
@param Guid The unique identifier of the existing item that should be moved.
@param Group Name of the existing group to which the item should be moved.
@returns False if an item with the given unique identifier does not exist, a group with the given name does not exist, or the item is already in the
given group, otherwise true.
```

<a id="sym-173265"></a>

## UE::ImageWidgets::SImageCatalog::MoveItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 222 · prototype

```
bool UE::ImageWidgets::SImageCatalog::MoveItem(const FGuid & Guid,FName Group,const FGuid & BeforeItemWithThisGuid)
```

[Разбор связанной реализации](symbols-0174.md#sym-173130)

Комментарий исходника

```
Move an already existing item to another group, before another item within that group.
@param Guid The unique identifier of the existing item that should be moved.
@param Group Name of the existing group to which the item should be moved.
@param BeforeItemWithThisGuid Unique identifier of the other item before which the item should be moved.
@returns False if an item with the given unique identifier does not exist, a group with the given name does not exist, or the item is already in the
given group, otherwise true.
```

<a id="sym-173266"></a>

## UE::ImageWidgets::SImageCatalog::RemoveItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 229 · prototype

```
bool UE::ImageWidgets::SImageCatalog::RemoveItem(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-0174.md#sym-173131)

Комментарий исходника

```
Remove an existing item.
@param Guid The unique identifier of the existing item.
@returns False if an item with the given unique identifier does not exist, otherwise true.
```

<a id="sym-173267"></a>

## UE::ImageWidgets::SImageCatalog::NumItems

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 235 · prototype

```
int32 UE::ImageWidgets::SImageCatalog::NumItems() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173139)

Комментарий исходника

```
Return the total number of items in the catalog.
@returns The number of items in the catalog across all groups.
```

<a id="sym-173268"></a>

## UE::ImageWidgets::SImageCatalog::NumItems

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 242 · prototype

```
int32 UE::ImageWidgets::SImageCatalog::NumItems(FName Group) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173140)

Комментарий исходника

```
Return the number of items in a group.
@param Group Name of an existing group.
@returns The number of items in the given group.
```

<a id="sym-173269"></a>

## UE::ImageWidgets::SImageCatalog::GetItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 249 · prototype

```
TSharedPtr<const FImageCatalogItemData> UE::ImageWidgets::SImageCatalog::GetItem(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173132)

Комментарий исходника

```
Retrieve the existing item for a given unique identifier.
@param Guid The unique identifier of the item.
@return The pointer to the item or an invalid pointer if no item with the given unique identifier exists.
```

<a id="sym-173270"></a>

## UE::ImageWidgets::SImageCatalog::GetItemGroupName

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 256 · prototype

```
TOptional<FName> UE::ImageWidgets::SImageCatalog::GetItemGroupName(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173141)

Комментарий исходника

```
Return the group an existing item belongs to.
@param Guid The unique identifier of the existing item.
@returns An empty value if an item with the given unique identifier does not exist, otherwise the name of the group the item belongs to.
```

<a id="sym-173271"></a>

## UE::ImageWidgets::SImageCatalog::GetItemIndex

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 263 · prototype

```
TOptional<int32> UE::ImageWidgets::SImageCatalog::GetItemIndex(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173133)

Комментарий исходника

```
Return the index of an existing item within the group it belongs to.
@param Guid The unique identifier of the existing item.
@returns An empty value if no item with the given unique identifier exists, otherwise index of the item in the group.
```

<a id="sym-173272"></a>

## UE::ImageWidgets::SImageCatalog::GetItemGroupNameAndIndex

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 271 · prototype

```
TOptional<TTuple<FName,int32>> UE::ImageWidgets::SImageCatalog::GetItemGroupNameAndIndex(const FGuid & Guid) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173134)

Комментарий исходника

```
Return an existing item's group and the index within that group.
@param Guid The unique identifier of the existing item.
@returns An empty value if an item with the given unique identifier does not exist, otherwise the name of the group the item belongs to and
the index of the item in the group.
```

<a id="sym-173273"></a>

## UE::ImageWidgets::SImageCatalog::GetItemAt

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 278 · prototype

```
TSharedPtr<const FImageCatalogItemData> UE::ImageWidgets::SImageCatalog::GetItemAt(int32 Index) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173135)

Комментарий исходника

```
Retrieve the existing item for a given index within the default group.
@param Index Index of the item in the default group; should be at least 0 and less than @see NumItems(@see GetDefaultGroup()).
@returns The pointer to the item or an invalid pointer if the index is invalid.
```

<a id="sym-173274"></a>

## UE::ImageWidgets::SImageCatalog::GetItemAt

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 286 · prototype

```
TSharedPtr<const FImageCatalogItemData> UE::ImageWidgets::SImageCatalog::GetItemAt(int32 Index,FName Group) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173136)

Комментарий исходника

```
Retrieve the existing item within a given group for a given index.
@param Index Index of the item in the given group; should be at least 0 and less than @see NumItems(Group).
@param Group Name of an existing group.
@returns The pointer to the item or an invalid pointer if the group does not exist or the index is invalid.
```

<a id="sym-173275"></a>

## UE::ImageWidgets::SImageCatalog::GetItemGuidAt

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 293 · prototype

```
TOptional<FGuid> UE::ImageWidgets::SImageCatalog::GetItemGuidAt(int32 Index) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173137)

Комментарий исходника

```
Retrieve the unique identifier of an existing item at the given index within the default group.
@param Index Index of the item in the default group; should be at least 0 and less than @see NumItems(@see GetDefaultGroup()).
@return Unique identifier of the item or no value if the index is invalid.
```

<a id="sym-173276"></a>

## UE::ImageWidgets::SImageCatalog::GetItemGuidAt

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 301 · prototype

```
TOptional<FGuid> UE::ImageWidgets::SImageCatalog::GetItemGuidAt(int32 Index,FName Group) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173138)

Комментарий исходника

```
Retrieve the unique identifier of an existing item at the given index within the given group.
@param Index Index of the item in the given group; should be at least 0 and less than @see NumItems(Group).
@param Group Name of an existing group.
@return Unique identifier of the item or no value if the group does not exist or the index is invalid.
```

<a id="sym-173277"></a>

## UE::ImageWidgets::SImageCatalog::SelectItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 308 · prototype

```
bool UE::ImageWidgets::SImageCatalog::SelectItem(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-0174.md#sym-173142)

Комментарий исходника

```
Select an existing item.
@param Guid The unique identifier of the existing item.
@returns False if an item with the given unique identifier does not exist, otherwise true.
```

<a id="sym-173278"></a>

## UE::ImageWidgets::SImageCatalog::DeselectItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 315 · prototype

```
bool UE::ImageWidgets::SImageCatalog::DeselectItem(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-0174.md#sym-173143)

Комментарий исходника

```
Deselect an existing item.
@param Guid The unique identifier of the existing item.
@returns False if an item with the given unique identifier does not exist, otherwise true.
```

<a id="sym-173279"></a>

## UE::ImageWidgets::SImageCatalog::ClearSelection

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 320 · prototype

```
void UE::ImageWidgets::SImageCatalog::ClearSelection()
```

[Разбор связанной реализации](symbols-0174.md#sym-173144)

Комментарий исходника

```
Clear any selection in the catalog, i.e. across all groups.
```

<a id="sym-173280"></a>

## UE::ImageWidgets::SImageCatalog::ClearSelection

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 327 · prototype

```
bool UE::ImageWidgets::SImageCatalog::ClearSelection(FName Group)
```

[Разбор связанной реализации](symbols-0174.md#sym-173145)

Комментарий исходника

```
Clear the selection for a given group; selections in other groups will be unchanged.
@param Group Name of an existing group.
@returns False if a group with the given name does not exist
```

<a id="sym-173281"></a>

## UE::ImageWidgets::SImageCatalog::UpdateItem

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 334 · prototype

```
bool UE::ImageWidgets::SImageCatalog::UpdateItem(const FImageCatalogItemData & Item)
```

[Разбор связанной реализации](symbols-0174.md#sym-173146)

Комментарий исходника

```
Update an existing item's data. The item data needs to contain the item's unique identifier.
@param Item Data for the exiting item that should be updated, including its unique identifier.
@returns False if an item with the given unique identifier does not exist, otherwise true.
```

<a id="sym-173282"></a>

## UE::ImageWidgets::SImageCatalog::UpdateItemInfo

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 342 · prototype

```
bool UE::ImageWidgets::SImageCatalog::UpdateItemInfo(const FGuid & Guid,const FText & Info)
```

[Разбор связанной реализации](symbols-0174.md#sym-173147)

Комментарий исходника

```
Update the info text of an existing item.
@param Guid The unique identifier of the existing item.
@param Info Text for the info label in the item's widget.
@returns False if an item with the given unique identifier does not exist, otherwise true.
```

<a id="sym-173283"></a>

## UE::ImageWidgets::SImageCatalog::UpdateItemName

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 351 · prototype

```
bool UE::ImageWidgets::SImageCatalog::UpdateItemName(const FGuid & Guid,const FText & Name)
```

[Разбор связанной реализации](symbols-0174.md#sym-173148)

Комментарий исходника

```
Update the name of an existing item.
Nothing happens if no item with the given unique identifier exists in the catalog.
@param Guid The unique identifier of the existing item.
@param Name Text for the name label in the item's widget.
@returns False if an item with the given unique identifier does not exist, otherwise true.
```

<a id="sym-173284"></a>

## UE::ImageWidgets::SImageCatalog::UpdateItemThumbnail

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 360 · prototype

```
bool UE::ImageWidgets::SImageCatalog::UpdateItemThumbnail(const FGuid & Guid,const FSlateBrush & Thumbnail)
```

[Разбор связанной реализации](symbols-0174.md#sym-173149)

Комментарий исходника

```
Update the thumbnail of an existing item.
Nothing happens if no item with the given unique identifier exists in the catalog.
@param Guid The unique identifier of the existing item.
@param Thumbnail Brush used for the thumbnail in the item's widget.
@returns False if an item with the given unique identifier does not exist, otherwise true.
```

<a id="sym-173285"></a>

## UE::ImageWidgets::SImageCatalog::UpdateItemToolTip

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageCatalog.h, строка 369 · prototype

```
bool UE::ImageWidgets::SImageCatalog::UpdateItemToolTip(const FGuid & Guid,const FText & ToolTip)
```

[Разбор связанной реализации](symbols-0174.md#sym-173150)

Комментарий исходника

```
Update the tooltip text of an existing item.
Nothing happens if no item with the given unique identifier exists in the catalog.
@param Guid The unique identifier of the existing item.
@param ToolTip Text for the tooltip label in the item's widget.
@returns False if an item with the given unique identifier does not exist, otherwise true.
```

<a id="sym-173286"></a>

## UE::ImageWidgets::SImageViewport::FStatusBarExtender::DECLARE_DELEGATE_OneParam

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 39 · prototype

```
UE::ImageWidgets::SImageViewport::FStatusBarExtender::DECLARE_DELEGATE_OneParam(FDelegate,SHorizontalBox &)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (FDelegate,SHorizontalBox &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-173287"></a>

## UE::ImageWidgets::SImageViewport::FStatusBarExtender::AddExtension

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 48 · prototype

```
void UE::ImageWidgets::SImageViewport::FStatusBarExtender::AddExtension(FName ExtensionHook,EExtensionHook::Position HookPosition,const TSharedPtr<FUICommandList> & Commands,const FDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0174.md#sym-173163)

Комментарий исходника

```
Adds an extension to the status bar.
@param ExtensionHook The section the extension is applied to
@param HookPosition Where in relation to the section the extension is applied to
@param Commands The UI command list responsible for handling actions used in the widgets added in the extension
@param Delegate Delegate called for adding the extension widgets when the status bar is constructed
```

<a id="sym-173288"></a>

## UE::ImageWidgets::SImageViewport::FStatusBarExtender::Apply

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 55 · prototype

```
void UE::ImageWidgets::SImageViewport::FStatusBarExtender::Apply(FName ExtensionHook,EExtensionHook::Position HookPosition,SHorizontalBox & HorizontalBox) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173164)

Комментарий исходника

```
Used by the viewport to add extensions to the status bar.
```

<a id="sym-173289"></a>

## UE::ImageWidgets::SImageViewport::FControllerSettings::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 118 · prototype

```
UE::ImageWidgets::SImageViewport::FControllerSettings::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnInputKey,const FInputKeyEventArgs & EventArgs)
```

Явное объявление · строки 118–118

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnInputKey,const FInputKeyEventArgs & EventArgs). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-173290"></a>

## UE::ImageWidgets::SImageViewport::SLATE_BEGIN_ARGS

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 151 · function

```
UE::ImageWidgets::SImageViewport::SLATE_BEGIN_ARGS(SImageViewport)
```

AST · строки 151–155

```
152 Инициализирует — : _ToolbarExtenderStyle(nullptr) , _bABComparisonEnabled(false)
154 Пустое тело функции.
```

<a id="sym-173291"></a>

## UE::ImageWidgets::SImageViewport::SLATE_ARGUMENT

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 158 · prototype

```
UE::ImageWidgets::SImageViewport::SLATE_ARGUMENT(TSharedPtr<FExtender>,ToolbarExtender)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Extensions for the viewport toolbar; valid hooks are "ToolbarLeft", "ToolbarCenter", "ToolbarRight"
```

<a id="sym-173292"></a>

## UE::ImageWidgets::SImageViewport::Construct

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 194 · prototype

```
void UE::ImageWidgets::SImageViewport::Construct(const FArguments & InArgs,const TSharedRef<IImageViewer> & InImageViewer)
```

[Разбор связанной реализации](symbols-0174.md#sym-173177)

Комментарий исходника

```
Function used by Slate to construct the image viewport widget with the given arguments.
@param InArgs Slate arguments defined above
@param InImageViewer @see IImageViewer implementation that holds and draws the actual image contents.
```

<a id="sym-173293"></a>

## UE::ImageWidgets::SImageViewport::GetParentToolbar

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 201 · prototype

```
TSharedPtr<SViewportToolBar> UE::ImageWidgets::SImageViewport::GetParentToolbar() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173184)

Комментарий исходника

```
Provides access to the viewport toolbar, which is needed to dynamically generate certain toolbar widgets, e.g. an @see SEditorViewportToolbarMenu,
as part of a toolbar extension. 
@return Pointer to the viewport toolbar
```

<a id="sym-173294"></a>

## UE::ImageWidgets::SImageViewport::GetPixelCoordinatesUnderCursor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 220 · prototype

```
FPixelCoordinatesUnderCursorResult UE::ImageWidgets::SImageViewport::GetPixelCoordinatesUnderCursor() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173185)

Комментарий исходника

```
Provides the pixel coordinates under the cursor.
@return Pixel coordinates result under the cursor; see @see FPixelCoordinatesUnderCursorResult for more details
```

<a id="sym-173295"></a>

## UE::ImageWidgets::SImageViewport::RequestRedraw

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 225 · prototype

```
void UE::ImageWidgets::SImageViewport::RequestRedraw() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173186)

Комментарий исходника

```
Request to redraw the viewport contents as soon as possible.
```

<a id="sym-173296"></a>

## UE::ImageWidgets::SImageViewport::ResetController

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 231 · prototype

```
void UE::ImageWidgets::SImageViewport::ResetController(FIntPoint ImageSize) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173181)

Комментарий исходника

```
Resets the camera controller to default values.
@param ImageSize Size of the currently displayed image in pixels
```

<a id="sym-173297"></a>

## UE::ImageWidgets::SImageViewport::ResetMip

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 236 · prototype

```
void UE::ImageWidgets::SImageViewport::ResetMip() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173182)

Комментарий исходника

```
Resets the MIP level to the default.
```

<a id="sym-173298"></a>

## UE::ImageWidgets::SImageViewport::ResetZoom

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 242 · prototype

```
void UE::ImageWidgets::SImageViewport::ResetZoom(FIntPoint ImageSize) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173183)

Комментарий исходника

```
Resets the zoom to default.
@param ImageSize Size of the currently displayed image in pixels
```

<a id="sym-173299"></a>

## UE::ImageWidgets::SImageViewport::IsVisible

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 246 · function

```
bool UE::ImageWidgets::SImageViewport::IsVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 246–246

```
246 Возвращает true
```

<a id="sym-173300"></a>

## UE::ImageWidgets::SImageViewport::BindCommands

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 248 · prototype

```
void UE::ImageWidgets::SImageViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0174.md#sym-173170)

<a id="sym-173301"></a>

## UE::ImageWidgets::SImageViewport::MakeEditorViewportClient

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 249 · prototype

```
TSharedRef<FEditorViewportClient> UE::ImageWidgets::SImageViewport::MakeEditorViewportClient()
```

[Разбор связанной реализации](symbols-0174.md#sym-173187)

<a id="sym-173302"></a>

## UE::ImageWidgets::SImageViewport::PopulateViewportOverlays

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 250 · prototype

```
void UE::ImageWidgets::SImageViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-0174.md#sym-173193)

<a id="sym-173303"></a>

## UE::ImageWidgets::SImageViewport::OnArrangeChildren

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 254 · prototype

```
void UE::ImageWidgets::SImageViewport::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173194)

Комментарий исходника

```
SCompoundWidget overrides - begin
```

<a id="sym-173304"></a>

## UE::ImageWidgets::SImageViewport::MakeViewportToolbarOverlay

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 258 · prototype

```
TSharedRef<SWidget> UE::ImageWidgets::SImageViewport::MakeViewportToolbarOverlay()
```

[Разбор связанной реализации](symbols-0174.md#sym-173188)

<a id="sym-173305"></a>

## UE::ImageWidgets::SImageViewport::MakeStatusBar

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 261 · prototype

```
TSharedRef<SWidget> UE::ImageWidgets::SImageViewport::MakeStatusBar(TSharedRef<SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-0174.md#sym-173202)

Комментарий исходника

```
Create the status bar widgets.
```

<a id="sym-173306"></a>

## UE::ImageWidgets::SImageViewport::GetDPIScaleFactor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 264 · prototype

```
float UE::ImageWidgets::SImageViewport::GetDPIScaleFactor() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173195)

Комментарий исходника

```
Provides the window DPI scale factor.
```

<a id="sym-173307"></a>

## UE::ImageWidgets::SImageViewport::GetLayoutScaleFactor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 267 · prototype

```
float UE::ImageWidgets::SImageViewport::GetLayoutScaleFactor() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173196)

Комментарий исходника

```
Provides the external layout factor (ratio of accumulated scale to window DPI).
```

<a id="sym-173308"></a>

## UE::ImageWidgets::SImageViewport::GetLayoutAndDPIScaleFactor

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 270 · prototype

```
float UE::ImageWidgets::SImageViewport::GetLayoutAndDPIScaleFactor() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173197)

Комментарий исходника

```
Provides the layout and DPI scale factor, i.e. the full accumulated geometry scale.
```

<a id="sym-173309"></a>

## UE::ImageWidgets::SImageViewport::GetPickerLabel

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 273 · prototype

```
FText UE::ImageWidgets::SImageViewport::GetPickerLabel() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173198)

Комментарий исходника

```
Provides the text for the color picker display in the status bar.
```

<a id="sym-173310"></a>

## UE::ImageWidgets::SImageViewport::GetResolutionLabel

Plugins/Editor/ImageWidgets/Source/ImageWidgets/Public/SImageViewport.h, строка 276 · prototype

```
FText UE::ImageWidgets::SImageViewport::GetResolutionLabel() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173201)

Комментарий исходника

```
Provides the text for the resolution display in the status bar.
```

<a id="sym-173311"></a>

## GetFalloffAlpha

Plugins/Editor/LandscapePatch/Shaders/Private/LandscapeTexturePatchPS.usf, строка 23 · function

```
float GetFalloffAlpha(float FalloffWorldMargin,float2 PatchWorldDimensions,float2 PatchUVCoordinates,float2 EdgeUVDeadBorder,bool bRectangularFalloff)
```

AST · строки 23–80

```
25 Объявляет — static const float HALF_PI = 3.14159265f / 2;
26 Объявляет — static const float FLOAT_TOLERANCE = 0.0001;
32 Объявляет — float ClampedFalloffMargin = clamp(FalloffWorldMargin, 0, min(PatchWorldDimensions.x, PatchWorldDimensions.y) / 2);
33 Объявляет — float bFalloffAlpha = FalloffWorldMargin > 0 ? ClampedFalloffMargin / FalloffWorldMargin : 1;
37 Объявляет — float AlphaT = 1;
39 Если (bRectangularFalloff)
41   Объявляет — float2 DistancesFromEdges = PatchWorldDimensions * min(PatchUVCoordinates - EdgeUVDeadBorder, 1 - EdgeUVDeadBorder - PatchUVCoordinates);
42   Объявляет — bool bIsInsidePatch = all(DistancesFromEdges >= -FLOAT_TOLERANCE);
43   Записывает в AlphaT значение bIsInsidePatch ? 0 : 1
45   Если (bIsInsidePatch && ClampedFalloffMargin > 0)
48     Записывает в DistancesFromEdges значение DistancesFromEdges / ClampedFalloffMargin
50     Если (DistancesFromEdges.x > 0 && DistancesFromEdges.x < 1.0 && DistancesFromEdges.y > 0 && DistancesFromEdges.y < 1.0)
53       Записывает в AlphaT значение min(1.0, length(float2(1, 1) - DistancesFromEdges))
55     Иначе
57       Записывает в AlphaT значение 1 - min(1.0, min(DistancesFromEdges.x, DistancesFromEdges.y))
61 Иначе
63   Объявляет — float OuterRadius = min(PatchWorldDimensions.x, PatchWorldDimensions.y) / 2;
64   Объявляет — float DistanceFromCenter = length(PatchWorldDimensions * (PatchUVCoordinates - float2(0.5, 0.5)));
65   Объявляет — float DistanceFromOuterCircle = OuterRadius - DistanceFromCenter;
67   Объявляет — bool bIsInsideCircle = DistanceFromOuterCircle > 0;
68   Записывает в AlphaT значение bIsInsideCircle ? 0 : 1
69   Если (bIsInsideCircle && ClampedFalloffMargin > 0)
71     Записывает в AlphaT значение 1 - DistanceFromOuterCircle / ClampedFalloffMargin
72     Записывает в AlphaT значение max(0, AlphaT)
76 Объявляет — float Alpha = cos(AlphaT * HALF_PI);
77 Записывает в Alpha значение Alpha * Alpha * bFalloffAlpha
79 Возвращает Alpha
```

<a id="sym-173312"></a>

## GetChannelFromSample

Plugins/Editor/LandscapePatch/Shaders/Private/LandscapeTexturePatchPS.usf, строка 82 · function

```
float GetChannelFromSample(uint InTextureChannel,float4 InSampledValue)
```

AST · строки 82–99

```
84 Выбор ветви — switch (InTextureChannel)
86   Ветка TEXTURE_CHANNEL_R
87     Возвращает InSampledValue.r
88   Ветка TEXTURE_CHANNEL_G
89     Возвращает InSampledValue.g
90   Ветка TEXTURE_CHANNEL_B
91     Возвращает InSampledValue.b
92   Ветка TEXTURE_CHANNEL_A
93     Возвращает InSampledValue.a
94   Ветка TEXTURE_CHANNEL_LUM
95     Возвращает Luminance(InSampledValue.rgb)
96   Ветка default
97     Возвращает 1
```

<a id="sym-173313"></a>

## GetAlphaFactor

Plugins/Editor/LandscapePatch/Shaders/Private/LandscapeTexturePatchPS.usf, строка 101 · function

```
float GetAlphaFactor(uint InAlphaMode,uint InAlphaTextureChannel,float4 InPatchTextureSampledValue,float4 InAlphaTextureSampledValue)
```

AST · строки 101–116

```
103 Выбор ветви — switch (InAlphaMode)
105   Ветка ALPHA_PATCH_NONE
106     Возвращает 1
107   Ветка ALPHA_PATCH_INTERNAL_TEXTURE
108   Ветка ALPHA_PATCH_RENDER_TARGET
109   Ветка ALPHA_PATCH_TEXTURE_ASSET
110     Возвращает GetChannelFromSample(InAlphaTextureChannel, InAlphaTextureSampledValue)
111   Ветка ALPHA_PATCH_SRC_TEXTURE_CHANNEL
112     Возвращает GetChannelFromSample(InAlphaTextureChannel, InPatchTextureSampledValue)
113   Ветка default
114     Возвращает 1
```

<a id="sym-173314"></a>

## ConvertPatchBlendModeToHeightAlphaFlags

Plugins/Editor/LandscapePatch/Shaders/Private/LandscapeTexturePatchPS.usf, строка 151 · function

```
uint ConvertPatchBlendModeToHeightAlphaFlags()
```

AST · строки 151–166

```
153 Выбор ветви — switch (InBlendMode)
155   Ветка ADDITIVE_MODE
156     Возвращает EHEIGHTMAPALPHAFLAGS_ADDITIVE
157   Ветка ALPHA_BLEND_MODE
158     Возвращает (EHEIGHTMAPALPHAFLAGS_MIN | EHEIGHTMAPALPHAFLAGS_MAX)
159   Ветка MIN_MODE
160     Возвращает EHEIGHTMAPALPHAFLAGS_MIN
161   Ветка MAX_MODE
162     Возвращает EHEIGHTMAPALPHAFLAGS_MAX
163   Ветка default
164     Возвращает EHEIGHTMAPALPHAFLAGS_NONE
```

<a id="sym-173315"></a>

## ConvertPatchBlendModeToWeightAlphaFlags

Plugins/Editor/LandscapePatch/Shaders/Private/LandscapeTexturePatchPS.usf, строка 275 · function

```
uint ConvertPatchBlendModeToWeightAlphaFlags()
```

AST · строки 275–290

```
277 Выбор ветви — switch (InBlendMode)
279   Ветка ADDITIVE_MODE
280     Возвращает EWEIGHTMAPALPHAFLAGS_ADDITIVE
281   Ветка ALPHA_BLEND_MODE
282     Возвращает (EWEIGHTMAPALPHAFLAGS_MIN | EWEIGHTMAPALPHAFLAGS_MAX)
283   Ветка MIN_MODE
284     Возвращает EWEIGHTMAPALPHAFLAGS_MIN
285   Ветка MAX_MODE
286     Возвращает EWEIGHTMAPALPHAFLAGS_MAX
287   Ветка default
288     Возвращает EWEIGHTMAPALPHAFLAGS_NONE
```

<a id="sym-173316"></a>

## ULandscapeCircleHeightPatch::OnComponentCreated

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatch.cpp, строка 26 · function

```
void ULandscapeCircleHeightPatch::OnComponentCreated()
```

AST · строки 26–48

```
28 Вызывает Super::OnComponentCreated()
32 Если (!bWasCopy)
34   Объявляет — AActor* ParentActor = GetAttachParentActor();
35   Если (ParentActor)
37     Объявляет — FVector Origin, BoxExtent;
38     Вызывает GetAttachParentActor()->GetActorBounds(false, Origin, BoxExtent)
41     Обновляет Origin.Z операцией -= с BoxExtent.Z
42     Вызывает SetWorldLocation(Origin)
44     Записывает в Radius значение FMath::Sqrt(BoxExtent.X * BoxExtent.X + BoxExtent.Y * BoxExtent.Y)
45     Записывает в Falloff значение Radius / 2
```

<a id="sym-173317"></a>

## ULandscapeCircleHeightPatch::GetRenderFlags

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatch.cpp, строка 51 · function

```
UE::Landscape::EditLayers::ERenderFlags ULandscapeCircleHeightPatch::GetRenderFlags(const UE::Landscape::EditLayers::FMergeContext * InMergeContext) const
```

AST · строки 51–56

```
53 Объявляет — using namespace UE::Landscape::EditLayers;
55 Возвращает ERenderFlags::RenderMode_Recorded | ERenderFlags::BlendMode_SeparateBlend | ERenderFlags::RenderLayerGroup_SupportsGrouping
```

<a id="sym-173318"></a>

## ULandscapeCircleHeightPatch::CanGroupRenderLayerWith

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatch.cpp, строка 58 · function

```
bool ULandscapeCircleHeightPatch::CanGroupRenderLayerWith(TScriptInterface<ILandscapeEditLayerRenderer> InOtherRenderer) const
```

AST · строки 58–64

```
60 Объявляет — UObject* OtherRenderer = InOtherRenderer.GetObject();
61 Вызывает check(OtherRenderer != nullptr)
63 Возвращает OtherRenderer->IsA<ULandscapeCircleHeightPatch>()
```

<a id="sym-173319"></a>

## ULandscapeCircleHeightPatch::RenderLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatch.cpp, строка 66 · function

```
bool ULandscapeCircleHeightPatch::RenderLayer(UE::Landscape::EditLayers::FRenderParams & RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

AST · строки 66–108

```
68 Объявляет — using namespace UE::Landscape::PatchUtil;
69 Объявляет — using namespace UE::Landscape::EditLayers;
71 Вызывает checkf(RDGBuilderRecorder.IsRecording(), TEXT("ERenderFlags::RenderMode_Recorded means the command recorder should be recording at this point"))
72 Объявляет — FTransform HeightmapCoordsToWorld = GetHeightmapToWorld(RenderParams.RenderAreaWorldTransform);
74 Объявляет — ULandscapeScratchRenderTarget* LandscapeRT = RenderParams.MergeRenderContext->GetBlendRenderTargetWrite();
76 Объявляет — const bool bIsHeightmapTarget = RenderParams.MergeRenderContext->IsHeightmapMerge();
77 Если (bIsHeightmapTarget)
79   Объявляет — UTextureRenderTarget2D* OutputToBlendInto = LandscapeRT->TryGetRenderTarget2D();
80   Вызывает check(OutputToBlendInto != nullptr)
81   Возвращает ApplyCirclePatch(&RenderParams, RDGBuilderRecorder, /*bIsVisibilityLayer = */false, OutputToBlendInto->GetResource(), 0, RenderParams.RenderAreaSectionRect.Size(), HeightmapCoordsToWorld)
87 Если (!bEditVisibility)
89   Возвращает false
92 Объявляет — UTextureRenderTarget2DArray* TextureArray = LandscapeRT->TryGetRenderTarget2DArray();
93 Вызывает check(TextureArray != nullptr)
95 Объявляет — int32 NumLayers = RenderParams.TargetLayerGroupLayerInfos.Num();
96 Вызывает check(LandscapeRT->GetEffectiveNumSlices() == NumLayers)
98 Объявляет — bool bDidRenderSomething = false;
99 Цикл — for (int32 LayerIndex = 0; LayerIndex < NumLayers; ++LayerIndex)
101   Если (UE::Landscape::IsVisibilityLayer(RenderParams.TargetLayerGroupLayerInfos[LayerIndex]))
103     Обновляет bDidRenderSomething операцией |= с ApplyCirclePatch(&RenderParams, RDGBuilderRecorder, /*bIsVisibilityLayer = */true, TextureArray->GetResource(), LayerIndex, RenderParams.RenderAreaSectionRect.Size(), HeightmapCoordsToWorld)
107 Возвращает bDidRenderSomething
```

<a id="sym-173320"></a>

## ULandscapeCircleHeightPatch::BlendLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatch.cpp, строка 110 · function

```
void ULandscapeCircleHeightPatch::BlendLayer(UE::Landscape::EditLayers::FRenderParams & RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

AST · строки 110–127

```
112 Объявляет — using namespace UE::Landscape::EditLayers;
114 Объявляет — FBlendParams BlendParams;
115 Если (RenderParams.MergeRenderContext->IsHeightmapMerge())
117   Записывает в BlendParams.HeightmapBlendParams.BlendMode значение EHeightmapBlendMode::AlphaBlend
120 Иначе
120   Если (bEditVisibility)
122     Вызывает BlendParams.WeightmapBlendParams.Emplace(UMaterialExpressionLandscapeVisibilityMask::ParameterName, EWeightmapBlendMode::Additive)
126 Вызывает RenderParams.MergeRenderContext->GenericBlendLayer(BlendParams, RenderParams, RDGBuilderRecorder)
```

<a id="sym-173321"></a>

## ULandscapeCircleHeightPatch::ApplyCirclePatch

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatch.cpp, строка 129 · function

```
bool ULandscapeCircleHeightPatch::ApplyCirclePatch(UE::Landscape::EditLayers::FRenderParams * RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder,bool bIsVisibilityLayer,FTextureResource * InMergedLandscapeTextureResource,int32 LandscapeTextureSliceIndex,const FIntPoint & DestinationResolution,const FTransform & HeightmapCoordsToWorld,ERHIAccess OutputAccess)
```

AST · строки 129–229

```
133 Объявляет — using namespace UE::Landscape;
135 Если (bEditVisibility != bIsVisibilityLayer)
137   Возвращает false
140 Объявляет — const ULandscapePatchEditLayer* PatchEditLayer = GetBoundEditLayer();
141 Вызывает check(PatchEditLayer != nullptr)
142 Объявляет — const float EditLayerHeightmapAlpha = PatchEditLayer->GetAlphaForTargetType(ELandscapeToolTargetType::Heightmap);
143 Объявляет — const float EditLayerWeightmapAlpha = PatchEditLayer->GetAlphaForTargetType(ELandscapeToolTargetType::Weightmap);
145 Объявляет — double ToHeightmapRadiusScale = GetComponentTransform().GetScale3D().X / HeightmapCoordsToWorld.GetScale3D().X;
146 Объявляет — FVector3d CircleCenterWorld = GetComponentTransform().GetTranslation();
149 Обновляет CircleCenterWorld.Z операцией *= с EditLayerHeightmapAlpha
151 Объявляет — FVector3d CenterInHeightmapCoordinates = HeightmapCoordsToWorld.InverseTransformPosition(CircleCenterWorld);
152 Объявляет — float RadiusAdjustment = bExclusiveRadius ? 0 : 1;
153 Объявляет — float HeightmapRadius = Radius * ToHeightmapRadiusScale + RadiusAdjustment;
156 Объявляет — float HeightmapFalloff = Falloff * ToHeightmapRadiusScale + RadiusAdjustment;
158 Объявляет — FIntRect DestinationBounds( FMath::Clamp(FMath::Floor(CenterInHeightmapCoordinates.X - HeightmapRadius - HeightmapFalloff), 0, DestinationResolution.X), FMath::Clamp(FMath::Floor(CenterInHeightmapCoordinates.Y - HeightmapRadius - HeightmapFalloff), 0, DestinationResolution.Y), FMath::Clamp(FMath::CeilToInt(CenterInHeightmapCoordinates.X + HeightmapRadius + HeightmapFalloff) + 1, 0, DestinationResolution.X), FMath::Clamp(FMath::CeilToInt(CenterInHeightmapCoordinates.Y + HeightmapRadius + HeightmapFalloff) + 1, 0, DestinationResolution.Y));
168 Если (DestinationBounds.Area() <= 0)
171   Возвращает false
174 Объявляет — FTextureResource* OutputResource = InMergedLandscapeTextureResource;
175 Объявляет — FString OutputResourceName = OutputResource->GetResourceName().ToString();
176 Вызывает check(RenderParams != nullptr)
177 Объявляет — ULandscapeScratchRenderTarget* WriteRT = RenderParams->MergeRenderContext->GetBlendRenderTargetWrite();
180 Если (RenderParams->NumSuccessfulRenderLayerStepsUntilBlendLayerStep == 0)
182   Вызывает RenderParams->MergeRenderContext->CycleBlendRenderTargets(RDGBuilderRecorder)
183   Записывает в WriteRT значение RenderParams->MergeRenderContext->GetBlendRenderTargetWrite()
184   Вызывает WriteRT->Clear(RDGBuilderRecorder)
185   Вызывает check(WriteRT->GetCurrentState() == ERHIAccess::RTV)
187 Записывает в OutputResource значение WriteRT->GetRenderTarget()->GetResource()
188 Записывает в OutputResourceName значение WriteRT->GetDebugName()
190 Объявляет — auto RDGCommand = [ OutputResource , OutputResourceName , LandscapeTextureSliceIndex , DestinationBounds , CenterInHeightmapCoordinates , HeightmapRadius , HeightmapFalloff , EditLayerWeightmapAlpha , bEditVisibility = bEditVisibility](FRDGBuilder& GraphBuilder) { TRACE_CPUPROFILER_EVENT_SCOPE(LandscapeCircleHeightPatch); FRDGTextureRef DestinationTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(OutputResource->TextureRHI, TEXT("OutputTexture"))); const TCHAR* OutputName = bEditVisibility ? TEXT("LandscapeCircleVisibilityPatchOutput") : TEXT("LandscapeCircleHeightPatchOutput"); FLandscapeCircleHeightPatchPS::FParameters* ShaderParams = GraphBuilder.AllocParameters<FLandscapeCircleHeightPatchPS::FParameters>(); ShaderParams->InCenter = (FVector3f)CenterInHeightmapCoordinates; ShaderParams->InRadius = HeightmapRadius; ShaderParams->InFalloff = HeightmapFalloff; ShaderParams->InEditLayerWeightmapAlpha = EditLayerWeightmapAlpha; ShaderParams->RenderTargets[0] = FRenderTargetBinding(DestinationTexture, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0, LandscapeTextureSliceIndex); if (bEditVisibility) { FLandscapeCircleVisibilityPatchPS::AddToRenderGraph(RDG_EVENT_NAME("RenderCircleVisibilityPatch -> %s", *OutputResourceName), GraphBuilder, ShaderParams, DestinationBounds); } else { FLandscapeCircleHeightPatchPS::AddToRenderGraph(RDG_EVENT_NAME("RenderCircleHeightPatch -> %s", *OutputResourceName), GraphBuilder, ShaderParams, DestinationBounds); } };
226 Вызывает RDGBuilderRecorder.EnqueueRDGCommand(RDGCommand, { { InMergedLandscapeTextureResource, (OutputAccess == ERHIAccess::None) ? ERHIAccess::RTV : OutputAccess} })
228 Возвращает true
```

<a id="sym-173322"></a>

## ULandscapeCircleHeightPatch::ApplyCirclePatch::__anonb8c8c7410102

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatch.cpp, строка 200 · function

```
ULandscapeCircleHeightPatch::ApplyCirclePatch::__anonb8c8c7410102(FRDGBuilder& GraphBuilder)
```

Лямбда AST · строки 200–223

```
191 Захват лямбды — [ OutputResource , OutputResourceName , LandscapeTextureSliceIndex , DestinationBounds , CenterInHeightmapCoordinates , HeightmapRadius , HeightmapFalloff , EditLayerWeightmapAlpha , bEditVisibility = bEditVisibility]
201 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LandscapeCircleHeightPatch)
203 Объявляет — FRDGTextureRef DestinationTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(OutputResource->TextureRHI, TEXT("OutputTexture")));
204 Объявляет — const TCHAR* OutputName = bEditVisibility ? TEXT("LandscapeCircleVisibilityPatchOutput") : TEXT("LandscapeCircleHeightPatchOutput");
206 Объявляет — FLandscapeCircleHeightPatchPS::FParameters* ShaderParams = GraphBuilder.AllocParameters<FLandscapeCircleHeightPatchPS::FParameters>();
207 Записывает в ShaderParams->InCenter значение (FVector3f)CenterInHeightmapCoordinates
208 Записывает в ShaderParams->InRadius значение HeightmapRadius
209 Записывает в ShaderParams->InFalloff значение HeightmapFalloff
210 Записывает в ShaderParams->InEditLayerWeightmapAlpha значение EditLayerWeightmapAlpha
212 Записывает в ShaderParams->RenderTargets[0] значение FRenderTargetBinding(DestinationTexture, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0, LandscapeTextureSliceIndex)
215 Если (bEditVisibility)
217   Вызывает FLandscapeCircleVisibilityPatchPS::AddToRenderGraph(RDG_EVENT_NAME("RenderCircleVisibilityPatch -> %s", *OutputResourceName), GraphBuilder, ShaderParams, DestinationBounds)
219 Иначе
221   Вызывает FLandscapeCircleHeightPatchPS::AddToRenderGraph(RDG_EVENT_NAME("RenderCircleHeightPatch -> %s", *OutputResourceName), GraphBuilder, ShaderParams, DestinationBounds)
```

<a id="sym-173323"></a>

## ULandscapeCircleHeightPatch::GetRendererStateInfo

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatch.cpp, строка 231 · function

```
void ULandscapeCircleHeightPatch::GetRendererStateInfo(const UE::Landscape::EditLayers::FMergeContext * InMergeContext,UE::Landscape::EditLayers::FEditLayerTargetTypeState & OutSupported,UE::Landscape::EditLayers::FEditLayerTargetTypeState & OutEnabled,TArray<UE::Landscape::EditLayers::FTargetLayerGroup> & OutTargetLayerGroups) const
```

AST · строки 231–245

```
236 Вызывает OutSupported.AddTargetType(bEditVisibility ? ELandscapeToolTargetType::Visibility : ELandscapeToolTargetType::Heightmap)
241 Если (IsEnabled())
243   Записывает в OutEnabled значение OutSupported
```

<a id="sym-173324"></a>

## ULandscapeCircleHeightPatch::GetEditLayerRendererDebugName

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatch.cpp, строка 247 · function

```
FString ULandscapeCircleHeightPatch::GetEditLayerRendererDebugName() const
```

AST · строки 247–250

```
249 Возвращает FString::Printf(TEXT("%s:%s"), *GetOwner()->GetActorNameOrLabel(), *GetName())
```

<a id="sym-173325"></a>

## ULandscapeCircleHeightPatch::GetRenderItems

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatch.cpp, строка 252 · function

```
TArray<UE::Landscape::EditLayers::FEditLayerRenderItem> ULandscapeCircleHeightPatch::GetRenderItems(const UE::Landscape::EditLayers::FMergeContext * InMergeContext) const
```

AST · строки 252–276

```
254 Объявляет — using namespace UE::Landscape::EditLayers;
256 Объявляет — TArray<FEditLayerRenderItem> AffectedAreas;
258 Объявляет — FTransform ComponentTransform = this->GetComponentToWorld();
263 Объявляет — FVector3d LandscapeScale = InMergeContext->GetLandscape()->GetActorTransform().GetScale3D();
264 Объявляет — FVector2D Extents(2 * FMath::Max(LandscapeScale.X, LandscapeScale.Y) + Radius + Falloff);
266 Объявляет — FOOBox2D PatchArea(ComponentTransform, Extents);
268 Объявляет — FInputWorldArea InputWorldArea = FInputWorldArea::CreateOOBox(PatchArea);
269 Объявляет — FOutputWorldArea OutputWorldArea = FOutputWorldArea::CreateOOBox(PatchArea);
271 Объявляет — FEditLayerTargetTypeState TargetInfo(InMergeContext, bEditVisibility ? ELandscapeToolTargetTypeFlags::Visibility : ELandscapeToolTargetTypeFlags::Heightmap);
272 Объявляет — FEditLayerRenderItem Item(TargetInfo, InputWorldArea, OutputWorldArea, /*bInModifyExistingWeightmapsOnly = */false);
273 Вызывает AffectedAreas.Add(Item)
275 Возвращает AffectedAreas
```

<a id="sym-173326"></a>

## FLandscapeCircleHeightPatchPS::ShouldCompilePermutation

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatchPS.cpp, строка 9 · function

```
bool FLandscapeCircleHeightPatchPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

AST · строки 9–15

```
12 Возвращает IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5) && !IsConsolePlatform(Parameters.Platform) && !IsMetalMobilePlatform(Parameters.Platform)
```

<a id="sym-173327"></a>

## FLandscapeCircleHeightPatchPS::ModifyCompilationEnvironment

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatchPS.cpp, строка 17 · function

```
void FLandscapeCircleHeightPatchPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 17–21

```
19 Вызывает UE::Landscape::ModifyShaderCompilerEnvironmentForDebug(OutEnvironment)
20 Вызывает OutEnvironment.SetDefine(TEXT("CIRCLE_HEIGHT_PATCH"), 1)
```

<a id="sym-173328"></a>

## FLandscapeCircleHeightPatchPS::AddToRenderGraph

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatchPS.cpp, строка 23 · function

```
void FLandscapeCircleHeightPatchPS::AddToRenderGraph(FRDGEventName && InRDGEventName,FRDGBuilder & GraphBuilder,FParameters * Parameters,const FIntRect & DestinationBounds)
```

AST · строки 23–35

```
25 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
26 Объявляет — TShaderMapRef<FLandscapeCircleHeightPatchPS> PixelShader(ShaderMap);
28 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, ShaderMap, MoveTemp(InRDGEventName), PixelShader, Parameters, DestinationBounds)
```

<a id="sym-173329"></a>

## FLandscapeCircleVisibilityPatchPS::ModifyCompilationEnvironment

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatchPS.cpp, строка 37 · function

```
void FLandscapeCircleVisibilityPatchPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 37–41

```
39 Вызывает UE::Landscape::ModifyShaderCompilerEnvironmentForDebug(OutEnvironment)
40 Вызывает OutEnvironment.SetDefine(TEXT("CIRCLE_VISIBILITY_PATCH"), 1)
```

<a id="sym-173330"></a>

## FLandscapeCircleVisibilityPatchPS::AddToRenderGraph

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatchPS.cpp, строка 43 · function

```
void FLandscapeCircleVisibilityPatchPS::AddToRenderGraph(FRDGEventName && InRDGEventName,FRDGBuilder & GraphBuilder,FParameters * Parameters,const FIntRect & DestinationBounds)
```

AST · строки 43–55

```
45 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
46 Объявляет — TShaderMapRef<FLandscapeCircleVisibilityPatchPS> PixelShader(ShaderMap);
48 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, ShaderMap, MoveTemp(InRDGEventName), PixelShader, Parameters, DestinationBounds)
```

<a id="sym-173331"></a>

## FLandscapeCircleHeightPatchPS::DECLARE_GLOBAL_SHADER

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatchPS.h, строка 13 · prototype

```
FLandscapeCircleHeightPatchPS::DECLARE_GLOBAL_SHADER(FLandscapeCircleHeightPatchPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-173332"></a>

## FLandscapeCircleHeightPatchPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatchPS.h, строка 14 · prototype

```
FLandscapeCircleHeightPatchPS::SHADER_USE_PARAMETER_STRUCT(FLandscapeCircleHeightPatchPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-173333"></a>

## FLandscapeCircleHeightPatchPS::SHADER_PARAMETER

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatchPS.h, строка 18 · prototype

```
FParameters, FLandscapeCircleHeightPatchPS::SHADER_PARAMETER(FVector3f,InCenter)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-173334"></a>

## FLandscapeCircleHeightPatchPS::ModifyCompilationEnvironment

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatchPS.h, строка 28 · prototype

```
void FLandscapeCircleHeightPatchPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0174.md#sym-173327)

<a id="sym-173335"></a>

## FLandscapeCircleHeightPatchPS::AddToRenderGraph

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatchPS.h, строка 30 · prototype

```
void FLandscapeCircleHeightPatchPS::AddToRenderGraph(FRDGEventName && InRDGEventName,FRDGBuilder & GraphBuilder,FParameters * InParameters,const FIntRect & DestinationBounds)
```

[Разбор связанной реализации](symbols-0174.md#sym-173328)

<a id="sym-173336"></a>

## FLandscapeCircleVisibilityPatchPS::DECLARE_GLOBAL_SHADER

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatchPS.h, строка 38 · prototype

```
FLandscapeCircleVisibilityPatchPS::DECLARE_GLOBAL_SHADER(FLandscapeCircleVisibilityPatchPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-173337"></a>

## FLandscapeCircleVisibilityPatchPS::FLandscapeCircleVisibilityPatchPS

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatchPS.h, строка 41 · prototype

```
FLandscapeCircleVisibilityPatchPS::FLandscapeCircleVisibilityPatchPS()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-173338"></a>

## FLandscapeCircleVisibilityPatchPS::FLandscapeCircleVisibilityPatchPS

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatchPS.h, строка 42 · function

```
FLandscapeCircleVisibilityPatchPS::FLandscapeCircleVisibilityPatchPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 42–45

```
43 Инициализирует — : FLandscapeCircleHeightPatchPS(Initializer)
44 Пустое тело функции.
```

<a id="sym-173339"></a>

## FLandscapeCircleVisibilityPatchPS::ModifyCompilationEnvironment

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatchPS.h, строка 47 · prototype

```
void FLandscapeCircleVisibilityPatchPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0174.md#sym-173329)

<a id="sym-173340"></a>

## FLandscapeCircleVisibilityPatchPS::AddToRenderGraph

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeCircleHeightPatchPS.h, строка 48 · prototype

```
void FLandscapeCircleVisibilityPatchPS::AddToRenderGraph(FRDGEventName && InRDGEventName,FRDGBuilder & GraphBuilder,FParameters * InParameters,const FIntRect & DestinationBounds)
```

[Разбор связанной реализации](symbols-0174.md#sym-173330)

<a id="sym-173341"></a>

## LandscapePatchComponentLocals::__anon65267ea90102

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 66 · function

```
LandscapePatchComponentLocals::__anon65267ea90102()
```

Лямбда AST · строки 66–83

```
65 Захват лямбды — []
67 Объявляет — const FScopedTransaction Transaction(FixPatchBindingsTransactionName);
70 Цикл — for (TObjectIterator<ULandscapePatchComponent> It( /*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
75   Объявляет — ULandscapePatchComponent* Patch = *It;
76   Если (!IsValid(Patch))
78     Переходит к следующей итерации — continue;
81   Вызывает Patch->FixBindings()
```

<a id="sym-173342"></a>

## ULandscapePatchComponent::ULandscapePatchComponent

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 89 · function

```
ULandscapePatchComponent::ULandscapePatchComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 89–97

```
90 Инициализирует — : Super(ObjectInitializer)
96 Записывает в bWantsOnUpdateTransform значение true
```

<a id="sym-173343"></a>

## ULandscapePatchComponent::SetIsEnabled

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 99 · function

```
void ULandscapePatchComponent::SetIsEnabled(bool bEnabledIn)
```

AST · строки 99–109

```
101 Если (bEnabledIn == bIsEnabled)
103   Завершает вызов без значения
106 Вызывает Modify()
107 Записывает в bIsEnabled значение bEnabledIn
108 Вызывает RequestLandscapeUpdate()
```

<a id="sym-173344"></a>

## ULandscapePatchComponent::CheckForErrors

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 112 · function

```
void ULandscapePatchComponent::CheckForErrors()
```

AST · строки 112–197

```
114 Вызывает Super::CheckForErrors()
116 Объявляет — using namespace LandscapePatchComponentLocals;
118 Объявляет — const FText FixPatchBindingsText = LOCTEXT("FixLandscapePointerButton", "Fix patch bindings");
120 Если (!IsPatchInWorld())
122   Завершает вызов без значения
125 Объявляет — auto GetPackageAndActorArgs = [this]() { FFormatNamedArguments Arguments; Arguments.Add(TEXT("Package"), FText::FromString(*GetNameSafe(GetPackage()))); Arguments.Add(TEXT("Actor"), FText::FromString(*GetNameSafe(GetAttachmentRootActor()))); return Arguments; };
133 Если (EditLayerGuid.IsValid())
135   Объявляет — const ULandscapeEditLayerBase* LocalEditLayer = nullptr;
136   Если (!Landscape.IsValid() || Landscape->IsTemplate() || (LocalEditLayer = Landscape->GetEditLayerConst(EditLayerGuid)) == nullptr)
138     Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("GuidAndLandscapeDisagree", "The patch edit layer guid " "did not match the Landscape pointer. (Package: {Package}, Actor: {Actor}). " "Fix individually or run LandscapePatch.FixPatchBindings."), GetPackageAndActorArgs()))) ->AddToken(FActionToken::Create(FixPatchBindingsText, FText(), FOnActionTokenExecuted::CreateWeakLambda(this, [this]() { const FScopedTransaction Transaction(FixPatchBindingsTransactionName); FixBindings(); })))
150   Иначе
150     Если (Cast<ULandscapePatchEditLayer>(LocalEditLayer) == nullptr)
152       Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("GuidIsNotPatchLayer", "The patch edit layer guid points to a " "layer that is not a landscape patch layer. (Package: {Package}, Actor: {Actor}). " "Fix individually or run LandscapePatch.FixPatchBindings."), GetPackageAndActorArgs()))) ->AddToken(FActionToken::Create(FixPatchBindingsText, FText(), FOnActionTokenExecuted::CreateWeakLambda(this, [this]() { const FScopedTransaction Transaction(FixPatchBindingsTransactionName); FixBindings(); })))
166 Если (!EditLayerGuid.IsValid())
168   Если (Landscape.IsValid())
170     Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("PatchOnlyHasLandscape", "The patch had a landscape " "but did not have an edit layer guid. (Package: {Package}, Actor: {Actor}). " "Fix individually or run LandscapePatch.FixPatchBindings."), GetPackageAndActorArgs()))) ->AddToken(FActionToken::Create(FixPatchBindingsText, FText(), FOnActionTokenExecuted::CreateWeakLambda(this, [this]() { const FScopedTransaction Transaction(FixPatchBindingsTransactionName); FixBindings(); })))
182   Иначе
182     Если (IsEnabled())
184       Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("EnabledPatchNotBoundToLandscape", "Patch is enabled " "but is not bound to a landscape edit layer. (Package: {Package}, Actor: {Actor}). " "Fix individually or run LandscapePatch.FixPatchBindings."), GetPackageAndActorArgs()))) ->AddToken(FActionToken::Create(FixPatchBindingsText, FText(), FOnActionTokenExecuted::CreateWeakLambda(this, [this]() { const FScopedTransaction Transaction(FixPatchBindingsTransactionName); FixBindings(); })))
```

<a id="sym-173345"></a>

## ULandscapePatchComponent::CheckForErrors::__anon65267ea90202

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 126 · function

```
ULandscapePatchComponent::CheckForErrors::__anon65267ea90202()
```

Лямбда AST · строки 126–131

```
125 Захват лямбды — [this]
127 Объявляет — FFormatNamedArguments Arguments;
128 Вызывает Arguments.Add(TEXT("Package"), FText::FromString(*GetNameSafe(GetPackage())))
129 Вызывает Arguments.Add(TEXT("Actor"), FText::FromString(*GetNameSafe(GetAttachmentRootActor())))
130 Возвращает Arguments
```

<a id="sym-173346"></a>

## ULandscapePatchComponent::CheckForErrors::__anon65267ea90302

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 145 · function

```
ULandscapePatchComponent::CheckForErrors::__anon65267ea90302()
```

Лямбда AST · строки 145–148

```
144 Захват лямбды — [this]
146 Объявляет — const FScopedTransaction Transaction(FixPatchBindingsTransactionName);
147 Вызывает FixBindings()
```

<a id="sym-173347"></a>

## ULandscapePatchComponent::CheckForErrors::__anon65267ea90402

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 159 · function

```
ULandscapePatchComponent::CheckForErrors::__anon65267ea90402()
```

Лямбда AST · строки 159–162

```
158 Захват лямбды — [this]
160 Объявляет — const FScopedTransaction Transaction(FixPatchBindingsTransactionName);
161 Вызывает FixBindings()
```

<a id="sym-173348"></a>

## ULandscapePatchComponent::CheckForErrors::__anon65267ea90502

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 177 · function

```
ULandscapePatchComponent::CheckForErrors::__anon65267ea90502()
```

Лямбда AST · строки 177–180

```
176 Захват лямбды — [this]
178 Объявляет — const FScopedTransaction Transaction(FixPatchBindingsTransactionName);
179 Вызывает FixBindings()
```

<a id="sym-173349"></a>

## ULandscapePatchComponent::CheckForErrors::__anon65267ea90602

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 191 · function

```
ULandscapePatchComponent::CheckForErrors::__anon65267ea90602()
```

Лямбда AST · строки 191–194

```
190 Захват лямбды — [this]
192 Объявляет — const FScopedTransaction Transaction(FixPatchBindingsTransactionName);
193 Вызывает FixBindings()
```

<a id="sym-173350"></a>

## ULandscapePatchComponent::OnComponentCreated

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 199 · function

```
void ULandscapePatchComponent::OnComponentCreated()
```

AST · строки 199–273

```
201 Объявляет — using namespace LandscapePatchComponentLocals;
203 Вызывает Super::OnComponentCreated()
205 Записывает в bWasCopy значение bPropertiesCopiedIndicator
206 Записывает в bPropertiesCopiedIndicator значение true
209 Если (GIsReconstructingBlueprintInstances)
211   Завершает вызов без значения
218 Объявляет — double PriorityToResetTo = Priority;
219 Если (IsPatchInWorld() && PriorityInitialization == ELandscapePatchPriorityInitialization::AcquireHighest)
221   Записывает в Priority значение TNumericLimits<double>::Lowest()
225 Объявляет — bool bConnectionToLandscapeEstablished = false;
226 Если (EditLayerGuid.IsValid())
228   Записывает в bConnectionToLandscapeEstablished значение BindToEditLayer(EditLayerGuid)
230 Если (!bConnectionToLandscapeEstablished && Landscape.IsValid())
236   Записывает в bConnectionToLandscapeEstablished значение BindToLandscape(Landscape.Get())
238 Если (!bConnectionToLandscapeEstablished && IsPatchInWorld())
240   Вызывает BindToAnyLandscape()
244 Если (IsPatchInWorld())
246   Выбор ветви — switch (PriorityInitialization)
248     Ветка ELandscapePatchPriorityInitialization::KeepOriginal
250       Выходит из ближайшего цикла или switch — break;
251     Ветка ELandscapePatchPriorityInitialization::SmallIncrement
252       Обновляет Priority операцией += с 0.01
253       Если (EditLayer.IsValid())
255         Вызывает EditLayer->NotifyOfPriorityChange(this)
257       Выходит из ближайшего цикла или switch — break;
258     Ветка ELandscapePatchPriorityInitialization::AcquireHighest
259       Если (EditLayer.IsValid())
261         Записывает в Priority значение EditLayer->GetHighestPatchPriority() + 1
262         Вызывает EditLayer->NotifyOfPriorityChange(this)
264       Иначе
268         Записывает в Priority значение PriorityToResetTo
270       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-173351"></a>

## ULandscapePatchComponent::PostLoad

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 275 · function

```
void ULandscapePatchComponent::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 275–278

```
277 Вызывает Super::PostLoad()
```

<a id="sym-173352"></a>

## ULandscapePatchComponent::PostEditUndo

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 280 · function

```
void ULandscapePatchComponent::PostEditUndo()
```

AST · строки 280–289

```
282 Вызывает Super::PostEditUndo()
285 Вызывает BindToEditLayer(EditLayerGuid)
288 Вызывает RequestLandscapeUpdate()
```

<a id="sym-173353"></a>

## ULandscapePatchComponent::OnComponentDestroyed

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 291 · function

```
void ULandscapePatchComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 291–305

```
293 Если (!GIsReconstructingBlueprintInstances)
295   Если (EditLayer.IsValid())
300     Объявляет — ULandscapePatchEditLayer* EditLayerToNotify = EditLayer.Get();
301     Вызывает ResetEditLayer()
304 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
```

<a id="sym-173354"></a>

## ULandscapePatchComponent::OnRegister

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 307 · function

```
void ULandscapePatchComponent::OnRegister()
```

AST · строки 307–327

```
309 Вызывает Super::OnRegister()
311 Если (!IsPatchInWorld())
313   Завершает вызов без значения
316 Если (!GIsReconstructingBlueprintInstances && EditLayerGuid.IsValid())
318   Вызывает BindToEditLayer(EditLayerGuid)
323 Если (IsEnabled())
325   Вызывает RequestLandscapeUpdate()
```

<a id="sym-173355"></a>

## ULandscapePatchComponent::GetActorDescProperties

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 329 · function

```
void ULandscapePatchComponent::GetActorDescProperties(FPropertyPairsMap & PropertyPairsMap) const
```

AST · строки 329–337

```
331 Вызывает Super::GetActorDescProperties(PropertyPairsMap)
333 Если (Landscape.IsValid())
335   Вызывает PropertyPairsMap.AddProperty(ALandscape::AffectsLandscapeActorDescProperty, *Landscape->GetLandscapeGuid().ToString())
```

<a id="sym-173356"></a>

## ULandscapePatchComponent::GetComponentInstanceData

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 339 · function

```
TStructOnScope<FActorComponentInstanceData> ULandscapePatchComponent::GetComponentInstanceData() const
```

AST · строки 339–342

```
341 Возвращает MakeStructOnScope<FActorComponentInstanceData, FLandscapePatchComponentInstanceData>(this)
```

<a id="sym-173357"></a>

## ULandscapePatchComponent::OnUpdateTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 344 · function

```
void ULandscapePatchComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 344–352

```
346 Вызывает Super::OnUpdateTransform(UpdateTransformFlags, Teleport)
348 Если (IsEnabled() && CanAffectLandscape())
350   Вызывает RequestLandscapeUpdate()
```

<a id="sym-173358"></a>

## ULandscapePatchComponent::PostEditChangeProperty

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 354 · function

```
void ULandscapePatchComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 354–393

```
356 Объявляет — using namespace LandscapePatchComponentLocals;
360 Если (PropertyChangedEvent.Property && (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapePatchComponent, Landscape)))
363   Вызывает SetLandscape(Landscape.Get())
365 Иначе
365   Если (PropertyChangedEvent.Property && (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapePatchComponent, DetailPanelLayerName)))
368     Вызывает UpdateEditLayerFromDetailPanelLayerName()
370   Иначе
370     Если (PropertyChangedEvent.Property && (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapePatchComponent, Priority)))
375       Если (EditLayer.IsValid())
377         Вызывает EditLayer->NotifyOfPriorityChange(this)
382 Если (IsPatchInWorld() && (IsEnabled() || (PropertyChangedEvent.Property && (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapePatchComponent, bIsEnabled)))))
385   Вызывает RequestLandscapeUpdate()
392 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-173359"></a>

## FLandscapePatchComponentInstanceData::FLandscapePatchComponentInstanceData

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 396 · function

```
FLandscapePatchComponentInstanceData::FLandscapePatchComponentInstanceData(const ULandscapePatchComponent * Patch)
```

AST · строки 396–414

```
397 Инициализирует — : FSceneComponentInstanceData(Patch)
399 Ветка препроцессора — #if WITH_EDITOR
400   Объявляет — using namespace LandscapePatchComponentLocals;
402   Если (!ensure(Patch))
404     Завершает вызов без значения
407   Записывает в bGaveCouldNotBindToEditLayerWarning значение Patch->bGaveCouldNotBindToEditLayerWarning
408   Записывает в bGaveMismatchedLandscapeWarning значение Patch->bGaveMismatchedLandscapeWarning
409   Записывает в bGaveMissingEditLayerGuidWarning значение Patch->bGaveMissingEditLayerGuidWarning
411   Записывает в EditLayerGuid значение Patch->EditLayerGuid
412   Записывает в Priority значение Patch->Priority
```

<a id="sym-173360"></a>

## ULandscapePatchComponent::ApplyComponentInstanceData

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 418 · function

```
void ULandscapePatchComponent::ApplyComponentInstanceData(FLandscapePatchComponentInstanceData * ComponentInstanceData,ECacheApplyPhase CacheApplyPhase)
```

AST · строки 418–449

```
421 Объявляет — using namespace LandscapePatchComponentLocals;
423 Если (CacheApplyPhase == ECacheApplyPhase::PostUserConstructionScript)
426   Завершает вызов без значения
429 Если (!ComponentInstanceData)
431   Завершает вызов без значения
434 Записывает в bGaveCouldNotBindToEditLayerWarning значение ComponentInstanceData->bGaveCouldNotBindToEditLayerWarning
435 Записывает в bGaveMismatchedLandscapeWarning значение ComponentInstanceData->bGaveMismatchedLandscapeWarning
436 Записывает в bGaveMissingEditLayerGuidWarning значение ComponentInstanceData->bGaveMissingEditLayerGuidWarning
438 Записывает в EditLayerGuid значение ComponentInstanceData->EditLayerGuid
439 Записывает в Priority значение ComponentInstanceData->Priority
441 Вызывает BindToEditLayer(EditLayerGuid)
443 Записывает в bInstanceDataApplied значение true
444 Если (bDeferUpdateRequestUntilInstanceData)
446   Вызывает RequestLandscapeUpdate()
447   Записывает в bDeferUpdateRequestUntilInstanceData значение false
```

<a id="sym-173361"></a>

## ULandscapePatchComponent::SetLandscape

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 452 · function

```
void ULandscapePatchComponent::SetLandscape(ALandscape * NewLandscape)
```

AST · строки 452–472

```
454 Ветка препроцессора — #if WITH_EDITOR
456   Объявляет — using namespace LandscapePatchComponentLocals;
458   Вызывает Modify(false)
459   Записывает в Landscape значение NewLandscape
461   Если (!NewLandscape)
463     Вызывает ResetEditLayer()
464     Завершает вызов без значения
467   Если (!BindToLandscape(NewLandscape))
469     Вызывает UE_LOGF(LogLandscapePatch, Warning, "Unable to bind to given landscape (does it have edit layers enabled?).")
```

<a id="sym-173362"></a>

## ULandscapePatchComponent::SetPatchManager

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 475 · function

```
void ULandscapePatchComponent::SetPatchManager(ADEPRECATED_LandscapePatchManager * NewPatchManager)
```

AST · строки 475–476

```
476 Пустое тело функции.
```

<a id="sym-173363"></a>

## ULandscapePatchComponent::IsPatchPreview

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 479 · function

```
bool ULandscapePatchComponent::IsPatchPreview()
```

AST · строки 479–482

```
481 Возвращает GetOwner() && GetOwner()->bIsEditorPreviewActor
```

<a id="sym-173364"></a>

## ULandscapePatchComponent::GetPatchManager

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 486 · function

```
ADEPRECATED_LandscapePatchManager * ULandscapePatchComponent::GetPatchManager() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 486–489

```
488 Возвращает nullptr
```

<a id="sym-173365"></a>

## ULandscapePatchComponent::RequestLandscapeUpdate

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 491 · function

```
void ULandscapePatchComponent::RequestLandscapeUpdate(bool bInUserTriggeredUpdate)
```

AST · строки 491–550

```
496 Объявляет — using namespace LandscapePatchComponentLocals;
498 Ветка препроцессора — #if WITH_EDITOR
502   Если (!IsPatchInWorld())
504     Завершает вызов без значения
510   Если (GIsReconstructingBlueprintInstances && !bInstanceDataApplied)
512     Записывает в bDeferUpdateRequestUntilInstanceData значение true
513     Завершает вызов без значения
517   Если (!EditLayer.IsValid() && EditLayerGuid.IsValid())
519     Вызывает BindToEditLayer(EditLayerGuid)
522   Если (EditLayer.IsValid())
524     Вызывает ResetWarnings()
525     Вызывает EditLayer->RequestLandscapeUpdate()
527   Иначе
527     Если (EditLayerGuid.IsValid())
530       Если (!bGaveCouldNotBindToEditLayerWarning)
532         Вызывает UE_LOGF(LogLandscapePatch, Warning, "Could not find an edit layer with the given guid for the patch. " "(Package: %ls", *GetNameSafe(GetPackage()))
535         Записывает в bGaveCouldNotBindToEditLayerWarning значение true
538     Иначе
541       Если (!bGaveMissingEditLayerGuidWarning)
543         Вызывает UE_LOGF(LogLandscapePatch, Warning, "Patch is not bound to an edit layer. Set the landscape and edit layer guid or run LandscapePatch.FixPatchBindings." "on the patch. (Package: %ls)", *GetNameSafe(GetPackage()))
546         Записывает в bGaveMissingEditLayerGuidWarning значение true
```

<a id="sym-173366"></a>

## ULandscapePatchComponent::IsPatchInWorld

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 552 · function

```
bool ULandscapePatchComponent::IsPatchInWorld() const
```

AST · строки 552–556

```
554 Объявляет — UWorld* World = GetWorld();
555 Возвращает !IsTemplate() && IsValidChecked(this) && IsValid(World) && World->WorldType == EWorldType::Editor
```

<a id="sym-173367"></a>

## ULandscapePatchComponent::ResetWarnings

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 559 · function

```
void ULandscapePatchComponent::ResetWarnings()
```

AST · строки 559–564

```
561 Записывает в bGaveCouldNotBindToEditLayerWarning значение false
562 Записывает в bGaveMismatchedLandscapeWarning значение false
563 Записывает в bGaveMissingEditLayerGuidWarning значение false
```

<a id="sym-173368"></a>

## ULandscapePatchComponent::BindToEditLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 572 · function

```
bool ULandscapePatchComponent::BindToEditLayer(const FGuid & Guid)
```

AST · строки 572–645

```
574 Объявляет — using namespace LandscapePatchComponentLocals;
576 Если (!Guid.IsValid())
578   Вызывает ResetEditLayer()
579   Возвращает true
582 Вызывает Modify(false)
583 Объявляет — ULandscapePatchEditLayer* PreviousEditLayer = EditLayer.Get();
585 Объявляет — ULandscapeEditLayerBase* NewEditLayer = nullptr;
588 Если (Landscape.Get())
590   Записывает в NewEditLayer значение Landscape->GetEditLayer(Guid)
591   Если (!NewEditLayer && !bGaveMismatchedLandscapeWarning)
593     Вызывает UE_LOGF(LogLandscapePatch, Warning, "Mismatch between landscape and layer Guid in patch.")
594     Записывает в bGaveMismatchedLandscapeWarning значение true
599 Если (!NewEditLayer)
601   Объявляет — UWorld* World = GetWorld();
602   Если (ensure(World))
604     Цикл — for (TActorIterator<ALandscape> LandscapeIterator(World); LandscapeIterator; ++LandscapeIterator)
606       Записывает в NewEditLayer значение LandscapeIterator->GetEditLayer(Guid)
607       Если (NewEditLayer)
612         Записывает в Landscape значение *LandscapeIterator
613         Выходит из ближайшего цикла или switch — break;
619 Если (EditLayerGuid != Guid)
621   Вызывает Modify()
624 Записывает в EditLayer значение Cast<ULandscapePatchEditLayer>(NewEditLayer)
625 Записывает в EditLayerGuid значение Guid
626 Записывает в DetailPanelLayerGuid значение Guid.ToString()
627 Записывает в DetailPanelLayerName значение EditLayer.IsValid() ? EditLayer->GetName().ToString() : TEXT("-Layer Not Found-")
632 Если (PreviousEditLayer && EditLayer != PreviousEditLayer)
634   Вызывает PreviousEditLayer->NotifyOfPatchRemoval(this)
635   Вызывает PreviousEditLayer->RequestLandscapeUpdate()
638 Если (EditLayer.IsValid() && IsPatchInWorld())
641   Вызывает EditLayer->RegisterPatchForEditLayer(this)
644 Возвращает EditLayer.IsValid()
```

<a id="sym-173369"></a>

## ULandscapePatchComponent::ResetEditLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 648 · function

```
void ULandscapePatchComponent::ResetEditLayer()
```

AST · строки 648–666

```
650 Объявляет — using namespace LandscapePatchComponentLocals;
652 Объявляет — ULandscapePatchEditLayer* PreviousLayer = EditLayer.Get();
654 Вызывает Modify(false)
656 Вызывает EditLayerGuid.Invalidate()
657 Записывает в DetailPanelLayerGuid значение EditLayerGuid.ToString()
658 Записывает в DetailPanelLayerName значение NullDetailPanelLayerName
659 Записывает в EditLayer значение nullptr
661 Если (PreviousLayer)
663   Вызывает PreviousLayer->NotifyOfPatchRemoval(this)
664   Вызывает PreviousLayer->RequestLandscapeUpdate()
```

<a id="sym-173370"></a>

## ULandscapePatchComponent::BindToLandscape

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 670 · function

```
bool ULandscapePatchComponent::BindToLandscape(ALandscape * LandscapeIn)
```

AST · строки 670–730

```
672 Объявляет — using namespace LandscapePatchComponentLocals;
674 Вызывает Modify(false)
675 Записывает в Landscape значение LandscapeIn
677 Если (!LandscapeIn)
679   Вызывает ResetEditLayer()
680   Возвращает true
683 Если (LandscapeIn->IsTemplate())
685   Вызывает ResetEditLayer()
686   Возвращает false
689 Объявляет — const ULandscapeEditLayerBase* LocalEditLayer = nullptr;
690 Объявляет — const ULandscapePatchEditLayer* PatchEditLayer = nullptr;
692 Если (EditLayerGuid.IsValid())
695   Записывает в LocalEditLayer значение LandscapeIn->GetEditLayerConst(EditLayerGuid)
696   Записывает в PatchEditLayer значение LocalEditLayer ? Cast<ULandscapePatchEditLayer>(LocalEditLayer) : nullptr
698 Если (!PatchEditLayer)
701   Записывает в LocalEditLayer значение LandscapeIn->FindEditLayerOfTypeConst(ULandscapePatchEditLayer::StaticClass())
702   Записывает в PatchEditLayer значение LocalEditLayer ? Cast<ULandscapePatchEditLayer>(LocalEditLayer) : nullptr
706 Если (!PatchEditLayer && IsPatchInWorld() // We don't want to create a layer if this is the preview, because that will make the layer insertion
		// not transactable, and we're not going to delete the layer if we don't complete the drop. && !IsPatchPreview())
711   Объявляет — const FName PatchLayerName = LandscapeIn->GenerateUniqueLayerName( *ULandscapePatchEditLayer::StaticClass()->GetDefaultObject<ULandscapePatchEditLayer>()->GetDefaultName());
714   Объявляет — ILandscapeModule& LandscapeModule = FModuleManager::GetModuleChecked<ILandscapeModule>("Landscape");
715   Объявляет — int32 LayerIndex = LandscapeModule.GetLandscapeEditorServices()->GetOrCreateEditLayer(PatchLayerName, LandscapeIn, ULandscapePatchEditLayer::StaticClass());
716   Записывает в LocalEditLayer значение LandscapeIn->GetEditLayerConst(LayerIndex)
718   Записывает в PatchEditLayer значение LocalEditLayer ? Cast<ULandscapePatchEditLayer>(LocalEditLayer) : nullptr
721 Если (!PatchEditLayer)
725   Вызывает ResetEditLayer()
726   Возвращает false
729 Возвращает BindToEditLayer(LocalEditLayer->GetGuid())
```

<a id="sym-173371"></a>

## ULandscapePatchComponent::BindToAnyLandscape

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 732 · function

```
bool ULandscapePatchComponent::BindToAnyLandscape()
```

AST · строки 732–758

```
738 Если (!IsPatchInWorld())
740   Возвращает false
743 Объявляет — UWorld* World = GetWorld();
744 Если (!ensure(World))
746   Возвращает false
749 Цикл — for (TActorIterator<ALandscape> LandscapeIterator(World); LandscapeIterator; ++LandscapeIterator)
751   Если (BindToLandscape(*LandscapeIterator))
753     Возвращает true
757 Возвращает false
```

<a id="sym-173372"></a>

## ULandscapePatchComponent::UpdateEditLayerFromDetailPanelLayerName

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 760 · function

```
void ULandscapePatchComponent::UpdateEditLayerFromDetailPanelLayerName()
```

AST · строки 760–771

```
762 Объявляет — using namespace LandscapePatchComponentLocals;
764 Если (!Landscape.IsValid())
766   Завершает вызов без значения
769 Объявляет — const ULandscapeEditLayerBase* CurrentEditLayer = Landscape->GetEditLayerConst(*DetailPanelLayerName);
770 Вызывает SetEditLayerGuid(CurrentEditLayer ? CurrentEditLayer->GetGuid() : FGuid())
```

<a id="sym-173373"></a>

## ULandscapePatchComponent::FixBindings

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 773 · function

```
void ULandscapePatchComponent::FixBindings()
```

AST · строки 773–812

```
775 Вызывает Modify(false)
777 Если (EditLayerGuid.IsValid())
779   Если (BindToEditLayer(EditLayerGuid))
781     Завершает вызов без значения
785   Вызывает UE_LOGF(LogLandscapePatch, Warning, "Could not find patch edit layer with guid: %ls", *EditLayerGuid.ToString())
786   Вызывает ResetEditLayer()
790 Если (Landscape.IsValid())
792   Если (BindToLandscape(Landscape.Get()))
794     Завершает вызов без значения
801 Если (!IsPatchInWorld())
803   Завершает вызов без значения
807 Записывает в Landscape значение nullptr
808 Если (IsEnabled() && !BindToAnyLandscape())
810   Вызывает UE_LOGF(LogLandscapePatch, Warning, "Unable to find landscape with edit layers enabled.")
```

<a id="sym-173374"></a>

## ULandscapePatchComponent::NotifyOfBoundLayerDeletion

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 814 · function

```
void ULandscapePatchComponent::NotifyOfBoundLayerDeletion(ULandscapePatchEditLayer * LayerIn)
```

Передаёт управление ResetEditLayer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 814–817

```
816 Вызывает ResetEditLayer()
```

<a id="sym-173375"></a>

## ULandscapePatchComponent::SetPriority

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 820 · function

```
void ULandscapePatchComponent::SetPriority(double PriorityIn)
```

AST · строки 820–836

```
822 Ветка препроцессора — #if WITH_EDITOR
823   Если (Priority == PriorityIn)
825     Завершает вызов без значения
828   Вызывает Modify()
829   Записывает в Priority значение PriorityIn
830   Если (EditLayer.IsValid())
832     Вызывает EditLayer->NotifyOfPriorityChange(this)
833     Вызывает EditLayer->RequestLandscapeUpdate()
```

<a id="sym-173376"></a>

## ULandscapePatchComponent::SetEditLayerGuid

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 838 · function

```
void ULandscapePatchComponent::SetEditLayerGuid(const FGuid & GuidIn)
```

AST · строки 838–845

```
840 Ветка препроцессора — #if WITH_EDITOR
841   Вызывает Modify(false)
842   Вызывает BindToEditLayer(GuidIn)
843   Вызывает ResetWarnings()
```

<a id="sym-173377"></a>

## ULandscapePatchComponent::AssignToLandscape

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 847 · function

```
bool ULandscapePatchComponent::AssignToLandscape(ALandscape * InLandscape,const FName & InEditLayerName)
```

AST · строки 847–904

```
849 Объявляет — bool bSuccess = false;
851 Ветка препроцессора — #if WITH_EDITOR
852   Вызывает Modify(false)
853   Записывает в bSuccess значение BindToLandscape(InLandscape)
854   Если (bSuccess && (InLandscape != nullptr))
857     Если (InEditLayerName.IsNone())
859       Записывает в bSuccess значение BindToEditLayer(FGuid())
861     Иначе
864       Объявляет — const ULandscapeEditLayerBase* LocalEditLayer = InLandscape->GetEditLayerConst(InEditLayerName);
865       Если (LocalEditLayer != nullptr)
867         Объявляет — const ULandscapePatchEditLayer* PatchEditLayer = Cast<const ULandscapePatchEditLayer>(LocalEditLayer);
868         Если (PatchEditLayer != nullptr)
871           Записывает в bSuccess значение BindToEditLayer(LocalEditLayer->GetGuid())
873         Иначе
875           Вызывает UE_LOGF(LogLandscapePatch, Warning, "Edit layer with the given name (%ls) on landscape %ls is not a patch edit layer (%ls). " "(Package: %ls", *InEditLayerName.ToString(), *InLandscape->GetActorLabel(), *LocalEditLayer->GetClass()->GetName(), *GetNameSafe(GetPackage()))
883           Вызывает BindToEditLayer(FGuid())
884           Записывает в bSuccess значение false
887       Иначе
889         Вызывает UE_LOGF(LogLandscapePatch, Warning, "Could not find an edit layer with the given name (%ls) on landscape %ls for the patch. " "(Package: %ls", *InEditLayerName.ToString(), *InLandscape->GetActorLabel(), *GetNameSafe(GetPackage()))
896         Вызывает BindToEditLayer(FGuid())
897         Записывает в bSuccess значение false
903 Возвращает bSuccess
```

<a id="sym-173378"></a>

## ULandscapePatchComponent::GetFullNameHash

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 906 · function

```
uint32 ULandscapePatchComponent::GetFullNameHash() const
```

AST · строки 906–912

```
911 Возвращает GetTypeHash(GetFullName())
911 Операция — ;
```

<a id="sym-173379"></a>

## ULandscapePatchComponent::GetLayerOptions

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 915 · function

```
const TArray<FString> ULandscapePatchComponent::GetLayerOptions()
```

AST · строки 915–936

```
917 Объявляет — using namespace LandscapePatchComponentLocals;
919 Объявляет — TArray<FString> Options{ NullDetailPanelLayerName };
921 Ветка препроцессора — #if WITH_EDITOR
923   Если (Landscape.IsValid())
925     Перебор — for (const ULandscapeEditLayerBase* CurrentEditLayer : Landscape->GetEditLayersConst())
927       Если (CurrentEditLayer->IsA<ULandscapePatchEditLayer>())
929         Вызывает Options.Add(CurrentEditLayer->GetName().ToString())
935 Возвращает Options
```

<a id="sym-173380"></a>

## ULandscapePatchComponent::GetLandscapeHeightmapCoordsToWorld

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchComponent.cpp, строка 938 · function

```
FTransform ULandscapePatchComponent::GetLandscapeHeightmapCoordsToWorld() const
```

AST · строки 938–945

```
940 Если (Landscape.IsValid())
942   Возвращает UE::Landscape::PatchUtil::GetHeightmapToWorld(Landscape->GetTransform())
944 Возвращает FTransform::Identity
```

<a id="sym-173381"></a>

## LandscapePatchEditLayerLocals::__anone635dbd90102

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchEditLayer.cpp, строка 21 · function

```
LandscapePatchEditLayerLocals::__anone635dbd90102(ULandscapePatchComponent* A, ULandscapePatchComponent* B)
```

Лямбда AST · строки 21–36

```
20 Захват лямбды — []
22 Если (!ensure(A && B))
24   Возвращает false
28 Возвращает A->GetPriority() != B->GetPriority() ? A->GetPriority() < B->GetPriority() // If priorities are the same, use the full name hash. The comparison is meaningless, but gives // a deterministic ordering across runs, regardless of registration order. : A->GetFullNameHash() != B->GetFullNameHash() ? A->GetFullNameHash() < B->GetFullNameHash() // Hopefully we don't actually have to do full name string comparison, but that's the fallback. : A->GetFullName() < B->GetFullName()
```

<a id="sym-173382"></a>

## LandscapePatchEditLayerLocals::__anone635dbd90202

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchEditLayer.cpp, строка 39 · function

```
LandscapePatchEditLayerLocals::__anone635dbd90202(const TSoftObjectPtr<ULandscapePatchComponent>& ASoft, const TSoftObjectPtr<ULandscapePatchComponent>& BSoft)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — []
40 Возвращает PatchSortPredicateRaw(ASoft.Get(), BSoft.Get())
```

<a id="sym-173383"></a>

## ULandscapePatchEditLayer::RegisterPatchForEditLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchEditLayer.cpp, строка 44 · function

```
void ULandscapePatchEditLayer::RegisterPatchForEditLayer(ULandscapePatchComponent * Patch)
```

AST · строки 44–94

```
46 Объявляет — using namespace LandscapePatchEditLayerLocals;
48 Если (!ShouldPatchBeIncludedInList(Patch))
50   Завершает вызов без значения
54 Объявляет — int32* FoundIndex = PatchToIndex.Find(Patch);
55 Если (FoundIndex)
57   Если (!ensureMsgf(RegisteredPatches.IsValidIndex(*FoundIndex) && RegisteredPatches[*FoundIndex] == Patch, TEXT("LandscapePatchEditLayer: PatchToIndex is expected to match RegisteredPatces")))
60     Записывает в bPatchListDirty значение true
61     Записывает в FoundIndex значение nullptr
65 Если (FoundIndex)
67   Завершает вызов без значения
70 Вызывает Modify()
74 Объявляет — int32 InsertionIndex = RegisteredPatches.Num();
75 Если (!bPatchListDirty)
77   Записывает в InsertionIndex значение GetInsertionIndex(Patch, bPatchListDirty)
80 Вызывает RegisteredPatches.Insert(Patch, InsertionIndex)
83 Цикл — for (int32 i = InsertionIndex; i < RegisteredPatches.Num(); ++i)
85   Вызывает PatchToIndex.Add(RegisteredPatches[i], i)
88 Если (Patch->IsEnabled() && Patch->CanAffectLandscape())
90   Вызывает RequestLandscapeUpdate()
93 Вызывает UpdateHighestKnownPriority()
```

<a id="sym-173384"></a>

## ULandscapePatchEditLayer::NotifyOfPatchRemoval

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchEditLayer.cpp, строка 96 · function

```
void ULandscapePatchEditLayer::NotifyOfPatchRemoval(ULandscapePatchComponent * Patch)
```

AST с фрагментами · строки 96–141

```
98 Объявляет — using namespace LandscapePatchEditLayerLocals;
100 Если (!ensure(Patch))
102   Завершает вызов без значения
105 Если (!Patch->IsPatchInWorld() && ensure(!PatchToIndex.Contains(Patch)))
107   Завершает вызов без значения
112 Вызывает ensure(!ShouldPatchBeIncludedInList(Patch))
115 Объявляет — int32 RemovedIndex = 0;
116 Если (!PatchToIndex.RemoveAndCopyValue(Patch, RemovedIndex))
118   Вызывает UE_LOGF(LogLandscapePatch, Warning, "LandscapePatchEditLayer: Received NotifyOfPatchRemoval call for an unregistered patch.")
119   Завершает вызов без значения
122 Операция — ON_SCOPE_EXIT { RequestLandscapeUpdate(); }
124 Если (!ensureMsgf(RegisteredPatches.IsValidIndex(RemovedIndex) && RegisteredPatches[RemovedIndex] == Patch, TEXT("LandscapePatchEditLayer: PatchToIndex is expected to match RegisteredPatces")))
127   Записывает в bPatchListDirty значение true
128   Завершает вызов без значения
131 Вызывает Modify()
132 Вызывает RegisteredPatches.RemoveAt(RemovedIndex)
135 Цикл — for (int32 i = RemovedIndex; i < RegisteredPatches.Num(); ++i)
137   Вызывает PatchToIndex.Add(RegisteredPatches[i], i)
140 Вызывает UpdateHighestKnownPriority()
```

<a id="sym-173385"></a>

## ULandscapePatchEditLayer::NotifyOfPriorityChange

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchEditLayer.cpp, строка 143 · function

```
void ULandscapePatchEditLayer::NotifyOfPriorityChange(ULandscapePatchComponent * Patch)
```

AST с фрагментами · строки 143–201

```
145 Объявляет — using namespace LandscapePatchEditLayerLocals;
147 Если (!ensure(Patch) || !Patch->IsPatchInWorld())
149   Завершает вызов без значения
152 Объявляет — TSoftObjectPtr<ULandscapePatchComponent> PatchSoftPtr = Patch;
153 Объявляет — int32* OriginalIndexPtr = PatchToIndex.Find(PatchSoftPtr);
154 Если (!OriginalIndexPtr)
156   Вызывает UE_LOGF(LogLandscapePatch, Warning, "LandscapePatchEditLayer: Received NotifyOfPriorityChange call for an unregistered patch.")
157   Завершает вызов без значения
160 Операция — ON_SCOPE_EXIT{ RequestLandscapeUpdate(); }
162 Если (bPatchListDirty)
165   Завершает вызов без значения
168 Объявляет — int32 OriginalIndex = *OriginalIndexPtr;
169 Если (!ensureMsgf(RegisteredPatches[OriginalIndex] == Patch, TEXT("LandscapePatchEditLayer: PatchToIndex is expected to match RegisteredPatces")))
171   Записывает в bPatchListDirty значение true
172   Завершает вызов без значения
177 Объявляет — double Priority = Patch->GetPriority();
178 Объявляет — bool bPreviousPatchIsEqualOrLess = OriginalIndex == 0 || (RegisteredPatches[OriginalIndex - 1].IsValid() && RegisteredPatches[OriginalIndex - 1]->GetPriority() <= Priority);
180 Объявляет — bool bNextPatchIsEqualOrMore = OriginalIndex == RegisteredPatches.Num() - 1 || (RegisteredPatches[OriginalIndex + 1].IsValid() && RegisteredPatches[OriginalIndex + 1]->GetPriority() >= Priority);
182 Если (bPreviousPatchIsEqualOrLess && bNextPatchIsEqualOrMore)
184   Завершает вызов без значения
187 Вызывает Modify()
188 Вызывает RegisteredPatches.RemoveAt(OriginalIndex)
189 Объявляет — int32 InsertionIndex = GetInsertionIndex(Patch, bPatchListDirty);
190 Вызывает RegisteredPatches.Insert(PatchSoftPtr, InsertionIndex)
193 Объявляет — int32 MinIndex = FMath::Min(OriginalIndex, InsertionIndex);
194 Объявляет — int32 MaxIndex = FMath::Max(OriginalIndex, InsertionIndex);
195 Цикл — for (int32 i = MinIndex; i <= MaxIndex; ++i)
197   Вызывает PatchToIndex.Add(RegisteredPatches[i], i)
200 Вызывает UpdateHighestKnownPriority()
```

<a id="sym-173386"></a>

## ULandscapePatchEditLayer::UpdatePatchListIfDirty

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchEditLayer.cpp, строка 203 · function

```
void ULandscapePatchEditLayer::UpdatePatchListIfDirty()
```

AST · строки 203–209

```
205 Если (bPatchListDirty)
207   Вызывает UpdatePatchList()
```

<a id="sym-173387"></a>

## ULandscapePatchEditLayer::UpdateHighestKnownPriority

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchEditLayer.cpp, строка 211 · function

```
void ULandscapePatchEditLayer::UpdateHighestKnownPriority()
```

AST · строки 211–230

```
213 Если (!bPatchListDirty)
215   Если (RegisteredPatches.Num() == 0)
217     Записывает в HighestKnownPriority значение PATCH_PRIORITY_BASE
219   Иначе
219     Если (RegisteredPatches.Last().IsValid())
221       Записывает в HighestKnownPriority значение FMath::Max(RegisteredPatches.Last()->GetPriority(), PATCH_PRIORITY_BASE)
```

<a id="sym-173388"></a>

## ULandscapePatchEditLayer::UpdatePatchList

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchEditLayer.cpp, строка 232 · function

```
void ULandscapePatchEditLayer::UpdatePatchList()
```

AST · строки 232–255

```
234 Объявляет — using namespace LandscapePatchEditLayerLocals;
237 Вызывает RegisteredPatches.RemoveAll([this](TSoftObjectPtr<ULandscapePatchComponent> PatchSoft) { ULandscapePatchComponent* Patch = PatchSoft.Get(); return !ShouldPatchBeIncludedInList(Patch); })
244 Вызывает Algo::Sort(RegisteredPatches, PatchSortPredicate)
247 Вызывает PatchToIndex.Reset()
248 Цикл — for (int32 i = 0; i < RegisteredPatches.Num(); ++i)
250   Вызывает PatchToIndex.Add(RegisteredPatches[i].Get(), i)
253 Записывает в bPatchListDirty значение false
254 Вызывает UpdateHighestKnownPriority()
```

<a id="sym-173389"></a>

## ULandscapePatchEditLayer::UpdatePatchList::__anone635dbd90302

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchEditLayer.cpp, строка 238 · function

```
ULandscapePatchEditLayer::UpdatePatchList::__anone635dbd90302(TSoftObjectPtr<ULandscapePatchComponent> PatchSoft)
```

Лямбда AST · строки 238–241

```
237 Захват лямбды — [this]
239 Объявляет — ULandscapePatchComponent* Patch = PatchSoft.Get();
240 Возвращает !ShouldPatchBeIncludedInList(Patch)
```

<a id="sym-173390"></a>

## ULandscapePatchEditLayer::GetHighestPatchPriority

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchEditLayer.cpp, строка 257 · function

```
double ULandscapePatchEditLayer::GetHighestPatchPriority()
```

AST · строки 257–260

```
259 Возвращает HighestKnownPriority
```

<a id="sym-173391"></a>

## ULandscapePatchEditLayer::GetRenderDependencies

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchEditLayer.cpp, строка 263 · function

```
void ULandscapePatchEditLayer::GetRenderDependencies(TSet<UObject * > & OutDependencies) const
```

AST · строки 263–277

```
265 Вызывает Super::GetRenderDependencies(OutDependencies)
267 Ветка препроцессора — #if WITH_EDITOR
268   Перебор — for (const TSoftObjectPtr<ULandscapePatchComponent>& PatchSoft : RegisteredPatches)
270     Объявляет — ULandscapePatchComponent* Patch = PatchSoft.Get();
271     Если (ShouldPatchBeIncludedInList(Patch))
273       Вызывает Patch->GetRenderDependencies(OutDependencies)
```

<a id="sym-173392"></a>

## ULandscapePatchEditLayer::OnLayerRemoved

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchEditLayer.cpp, строка 279 · function

```
void ULandscapePatchEditLayer::OnLayerRemoved()
```

AST · строки 279–299

```
281 Ветка препроцессора — #if WITH_EDITOR
282   Вызывает Modify()
285   Вызывает OwningLandscape.Reset()
289   Объявляет — TArray<TSoftObjectPtr<ULandscapePatchComponent>> PatchesCopy = RegisteredPatches;
290   Перебор — for (TSoftObjectPtr<ULandscapePatchComponent> PatchSoft : PatchesCopy)
292     Объявляет — ULandscapePatchComponent* Patch = PatchSoft.Get();
293     Если (ShouldPatchBeIncludedInList(Patch))
295       Вызывает Patch->NotifyOfBoundLayerDeletion(this)
```

<a id="sym-173393"></a>

## ULandscapePatchEditLayer::SupportsTargetType

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchEditLayer.cpp, строка 301 · function

```
bool ULandscapePatchEditLayer::SupportsTargetType(ELandscapeToolTargetType InType) const
```

Результат определяет оператор != для левого операнда InType и правого операнда ELandscapeToolTargetType::Invalid.

AST · строки 301–304

```
303 Возвращает InType != ELandscapeToolTargetType::Invalid
```

<a id="sym-173394"></a>

## ULandscapePatchEditLayer::GetEditLayerRendererStates

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchEditLayer.cpp, строка 308 · function

```
TArray<UE::Landscape::EditLayers::FEditLayerRendererState> ULandscapePatchEditLayer::GetEditLayerRendererStates(const UE::Landscape::EditLayers::FMergeContext * InMergeContext)
```

AST · строки 308–330

```
310 Вызывает UpdatePatchListIfDirty()
312 Объявляет — TArray<FEditLayerRendererState> RendererStates;
313 Вызывает RendererStates.Reserve(RegisteredPatches.Num())
314 Перебор — for (TSoftObjectPtr<ULandscapePatchComponent>& PatchSoft : RegisteredPatches)
316   Объявляет — ULandscapePatchComponent* Patch = PatchSoft.Get();
317   Если (!Patch)
319     Переходит к следующей итерации — continue;
322   Объявляет — FEditLayerRendererState& RendererState = RendererStates.Emplace_GetRef(InMergeContext, Patch);
323   Если (InMergeContext->ShouldSkipProceduralRenderers() || !Patch->IsEnabled())
325     Вызывает RendererState.DisableTargetTypeMask(ELandscapeToolTargetTypeFlags::All)
329 Возвращает RendererStates
```

<a id="sym-173395"></a>

## ULandscapePatchEditLayer::PostEditUndo

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchEditLayer.cpp, строка 332 · function

```
void ULandscapePatchEditLayer::PostEditUndo()
```

AST · строки 332–337

```
334 Вызывает Super::PostEditUndo()
336 Вызывает UpdatePatchList()
```

<a id="sym-173396"></a>

## ULandscapePatchEditLayer::RequestLandscapeUpdate

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchEditLayer.cpp, строка 339 · function

```
void ULandscapePatchEditLayer::RequestLandscapeUpdate(bool bInUserTriggered)
```

AST · строки 339–348

```
341 Если (!OwningLandscape.IsValid())
343   Завершает вызов без значения
347 Вызывает OwningLandscape->RequestLayersContentUpdateForceAll(ELandscapeLayerUpdateMode::Update_All, bInUserTriggered && !UE::GetIsEditorLoadingPackage())
```

<a id="sym-173397"></a>

## ULandscapePatchEditLayer::ShouldPatchBeIncludedInList

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchEditLayer.cpp, строка 350 · function

```
bool ULandscapePatchEditLayer::ShouldPatchBeIncludedInList(const ULandscapePatchComponent * Patch) const
```

AST · строки 350–353

```
352 Возвращает Patch && Patch->IsPatchInWorld() && Patch->GetEditLayerGuid() == GetGuid()
```

<a id="sym-173398"></a>

## ULandscapePatchEditLayer::GetInsertionIndex

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchEditLayer.cpp, строка 356 · function

```
int32 ULandscapePatchEditLayer::GetInsertionIndex(ULandscapePatchComponent * Patch,bool & bFoundInvalidPatchOut) const
```

AST · строки 356–397

```
358 Объявляет — using namespace LandscapePatchEditLayerLocals;
363 Если (!ensure(Patch))
365   Возвращает INDEX_NONE
368 Если (bPatchListDirty)
370   Записывает в bFoundInvalidPatchOut значение true
371   Возвращает RegisteredPatches.Num()
375 Объявляет — int32 Start = 0;
377 Объявляет — int32 Size = RegisteredPatches.Num();
379 Цикл с условием — while (Size > 0)
381   Объявляет — const int32 LeftoverSize = Size % 2;
382   Записывает в Size значение Size / 2
384   Объявляет — const int32 CheckIndex = Start + Size;
385   Объявляет — const int32 StartIfLess = CheckIndex + LeftoverSize;
387   Объявляет — ULandscapePatchComponent* CheckValue = RegisteredPatches[CheckIndex].Get();
388   Если (!CheckValue)
390     Записывает в bFoundInvalidPatchOut значение true
391     Возвращает RegisteredPatches.Num()
393   Записывает в Start значение !PatchSortPredicateRaw(Patch, CheckValue) ? StartIfLess : Start
396 Возвращает Start
```

<a id="sym-173399"></a>

## DEFINE_LOG_CATEGORY

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchLogging.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogLandscapePatch)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-173400"></a>

## LandscapePatchManagerLocals::GetActorPtrFromPatchComponent

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchManager.cpp, строка 50 · function

```
TSoftObjectPtr<UObject> LandscapePatchManagerLocals::GetActorPtrFromPatchComponent(TSoftObjectPtr<ULandscapePatchComponent> Patch)
```

AST · строки 50–72

```
52 Объявляет — const FSoftObjectPath& PatchPath = Patch.ToSoftObjectPath();
53 Если (PatchPath.IsSubobject())
55   Объявляет — FTopLevelAssetPath AssetPath = PatchPath.GetAssetPath();
56   Объявляет — FUtf8String SubPath = PatchPath.GetSubPathUtf8String();
59   Объявляет — int32 LastPathSeparator = INDEX_NONE;
60   Если (SubPath.FindLastChar(UTF8TEXT('.'), LastPathSeparator))
62     Вызывает check(LastPathSeparator != INDEX_NONE)
63     Вызывает SubPath.LeftInline(LastPathSeparator, EAllowShrinking::No)
65     Объявляет — FSoftObjectPath ActorPath = FSoftObjectPath::ConstructFromAssetPathAndSubpath(AssetPath, MoveTemp(SubPath));
66     Объявляет — TSoftObjectPtr<UObject> ActorPtr(MoveTemp(ActorPath));
68     Возвращает ActorPtr
71 Возвращает {}
```

<a id="sym-173401"></a>

## ADEPRECATED_LandscapePatchManager::ADEPRECATED_LandscapePatchManager

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchManager.cpp, строка 77 · function

```
ADEPRECATED_LandscapePatchManager::ADEPRECATED_LandscapePatchManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 77–85

```
78 Инициализирует — : ALandscapeBlueprintBrushBase(ObjectInitializer)
80 Ветка препроцессора — #if WITH_EDITOR
81   Вызывает SetCanAffectHeightmap(true)
82   Вызывает SetCanAffectWeightmap(true)
83   Вызывает SetCanAffectVisibilityLayer(true)
```

<a id="sym-173402"></a>

## ADEPRECATED_LandscapePatchManager::SetTargetLandscape

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchManager.cpp, строка 87 · function

```
void ADEPRECATED_LandscapePatchManager::SetTargetLandscape(ALandscape * InTargetLandscape)
```

AST · строки 87–115

```
89 Ветка препроцессора — #if WITH_EDITOR
90   Если (OwningLandscape != InTargetLandscape && !bDead)
92     Если (OwningLandscape)
94       Вызывает OwningLandscape->RemoveBrush(this)
97     Если (!InTargetLandscape)
99       Если (OwningLandscape != nullptr)
103         Вызывает SetOwningLandscape(nullptr)
105       Завершает вызов без значения
108     Если (InTargetLandscape->IsTemplate())
110       Вызывает UE_LOGF(LogLandscapePatch, Warning, "Landscape target for patch manager is a template. Unable to attach manager.")
111       Вызывает SetOwningLandscape(nullptr)
```

<a id="sym-173403"></a>

## ADEPRECATED_LandscapePatchManager::MigrateToPrioritySystemAndDelete

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchManager.cpp, строка 119 · function

```
void ADEPRECATED_LandscapePatchManager::MigrateToPrioritySystemAndDelete()
```

Передаёт управление MigrateToPrioritySystemAndDeleteInternal с аргументами /*bAllowUI=*/true. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает MigrateToPrioritySystemAndDeleteInternal(/*bAllowUI=*/true)
```

<a id="sym-173404"></a>

## ADEPRECATED_LandscapePatchManager::MigrateToPrioritySystemAndDeleteInternal

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchManager.cpp, строка 124 · function

```
void ADEPRECATED_LandscapePatchManager::MigrateToPrioritySystemAndDeleteInternal(bool bAllowUI)
```

AST · строки 124–241

```
126 Вызывает check(GetWorld()->WorldType == EWorldType::Editor)
129 Объявляет — ULandscapeInfo* LandscapeInfo = OwningLandscape ? OwningLandscape->CreateLandscapeInfo(true) : nullptr;
130 Если (OwningLandscape && LandscapeInfo && !bDead && IsValid(this) && !PatchComponents.IsEmpty())
132   Вызывает Modify()
133   Вызывает LandscapeInfo->MarkObjectDirty(OwningLandscape, /*bInForceResave = */true)
137   Объявляет — TArray<TSoftObjectPtr<ULandscapePatchComponent>> PatchListCopy;
141   Объявляет — int32 PatchErrors = 0;
142   Перебор — for (TSoftObjectPtr<ULandscapePatchComponent> Patch : PatchComponents)
144     Если (Patch.IsPending())
146       Вызывает Patch.LoadSynchronous()
149     Если (!Patch.IsValid())
153       Объявляет — TSoftObjectPtr<UObject> ActorPtr = LandscapePatchManagerLocals::GetActorPtrFromPatchComponent(Patch);
154       Если (ActorPtr.IsPending())
156         Вызывает ActorPtr.LoadSynchronous()
160     Если (Patch.IsValid())
162       Вызывает LandscapeInfo->MarkObjectDirty(Patch.Get(), /*bInForceResave = */true, OwningLandscape)
163       Вызывает Patch->Modify()
164       Вызывает PatchListCopy.Add(Patch)
166     Иначе
170       Операция — ++PatchErrors
174   Если (!bAllowUI)
178     Объявляет — const ULandscapeEditLayerBase* Layer = Cast<ULandscapePatchEditLayer>(OwningLandscape->FindEditLayerOfTypeConst(ULandscapePatchEditLayer::StaticClass()));
180     Если (!Layer)
182       Объявляет — const FName PatchLayerName = OwningLandscape->GenerateUniqueLayerName(*ULandscapePatchEditLayer::StaticClass()->GetDefaultObject<ULandscapePatchEditLayer>()->GetDefaultName());
185       Объявляет — int32 LayerIdx = OwningLandscape->CreateLayer(PatchLayerName, ULandscapePatchEditLayer::StaticClass(), /*bIgnoreLayerCountLimit=*/ true);
186       Вызывает check(LayerIdx != INDEX_NONE)
189       Объявляет — int32 OldPathLayerIdx = OwningLandscape->GetBrushLayer(this);
190       Если (ensure(OldPathLayerIdx != INDEX_NONE))
192         Вызывает OwningLandscape->ReorderLayer(LayerIdx, OldPathLayerIdx)
197   Объявляет — double Priority = LEGACY_PATCH_PRIORITY_BASE;
198   Объявляет — double PriorityStep = 1.0 / FMath::Max(1, PatchComponents.Num());
200   Перебор — for (TSoftObjectPtr<ULandscapePatchComponent> Patch : PatchListCopy)
202     Вызывает Patch->SetPriority(Priority)
203     Обновляет Priority операцией += с PriorityStep
205     Вызывает Patch->FixBindings()
208   Вызывает UE_LOGF(LogLandscapePatch, Warning, "ALandscapePatchManager: %d landscape patches have been migrated from the legacy patch manager \"%ls\" to be bound directly to a ULandscapePatchEditLayer", PatchListCopy.Num(), *GetActorLabel(false))
210   Если (PatchErrors > 0)
212     Вызывает UE_LOGF(LogLandscapePatch, Error, "ALandscapePatchManager: %d landscape patches failed to migrate successfully.  They may be restorable by running the command LandscapePatch.FixPatchBindings", PatchErrors)
215   Вызывает PatchComponents.Empty()
216   Вызывает RequestLandscapeUpdate()
220 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS SetTargetLandscape(nullptr);
222 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // bDead is used as protection from unexpected weirdness if anything happens in the window between this code running and the // actor being actually removed from the world (by the actionable message update button). bDead = true;
228 Если (LandscapeInfo)
234   Вызывает LandscapeInfo->DeleteActorWhenApplyingModifiedStatus(this, bAllowUI)
236 Иначе
239   Вызывает UE::Landscape::DeleteActors({ this }, GetWorld(), bAllowUI)
```

<a id="sym-173405"></a>

## ADEPRECATED_LandscapePatchManager::PostRegisterAllComponents

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchManager.cpp, строка 243 · function

```
void ADEPRECATED_LandscapePatchManager::PostRegisterAllComponents()
```

AST · строки 243–252

```
245 Вызывает Super::PostRegisterAllComponents()
247 Если (!IsTemplate() && IsValid(GetWorld()) && GetWorld()->WorldType == EWorldType::Editor && LandscapePatchManagerLocals::CVarMigrateLegacyPatchListToPrioritySystem->GetBool())
250   Вызывает MigrateToPrioritySystemAndDeleteInternal(/*bAllowUI=*/false)
```

<a id="sym-173406"></a>

## FLandscapePatchModule::StartupModule

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchModule.cpp, строка 12 · function

```
void FLandscapePatchModule::StartupModule()
```

AST · строки 12–17

```
15 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("LandscapePatch"))->GetBaseDir(), TEXT("Shaders"));
16 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/LandscapePatch"), PluginShaderDir)
```

<a id="sym-173407"></a>

## FLandscapePatchModule::ShutdownModule

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchModule.cpp, строка 19 · function

```
void FLandscapePatchModule::ShutdownModule()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-173408"></a>

## UE::Landscape::PatchUtil::CopyTextureOnRenderThread

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchUtil.cpp, строка 12 · function

```
void UE::Landscape::PatchUtil::CopyTextureOnRenderThread(FRHICommandListImmediate & RHICmdList,const FTextureResource & Source,FTextureResource & Destination)
```

Границы Ctags · строки 12–26

```
15 Объявляет — using namespace UE::Landscape;
17 Объявляет — FRDGBuilder GraphBuilder(RHICmdList, RDG_EVENT_NAME("LandscapeTexturePatchCopyTexture"));
19 Объявляет — FRDGTextureRef SourceTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Source.GetTexture2DRHI(), TEXT("CopySource")));
20 Объявляет — FRDGTextureRef DestinationTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Destination.GetTexture2DRHI(), TEXT("CopyDestination")));
23 Вызывает FSimpleTextureCopyPS::AddToRenderGraph(GraphBuilder, SourceTexture, DestinationTexture)
25 Вызывает GraphBuilder.Execute()
```

<a id="sym-173409"></a>

## UE::Landscape::PatchUtil::GetHeightmapToWorld

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapePatchUtil.cpp, строка 28 · function

```
FTransform UE::Landscape::PatchUtil::GetHeightmapToWorld(const FTransform & InLandscapeTransform)
```

Границы Ctags · строки 28–72

```
30 Объявляет — FTransform HeightmapCoordsToWorld;
43 Объявляет — const double HEIGHTMAP_TO_OBJECT_HEIGHT_SCALE = LANDSCAPE_ZSCALE;
44 Объявляет — const double HEIGHTMAP_TO_OBJECT_HEIGHT_OFFSET = -LandscapeDataAccess::MidValue * LANDSCAPE_ZSCALE;
48 Объявляет — FVector3d PixelToObjectSpaceScale = FVector3d( 1, 1, HEIGHTMAP_TO_OBJECT_HEIGHT_SCALE );
55 Объявляет — FVector3d PixelToObjectSpaceTranslate = FVector3d( -0.5, -0.5, HEIGHTMAP_TO_OBJECT_HEIGHT_OFFSET );
62 Вызывает HeightmapCoordsToWorld.SetScale3D(InLandscapeTransform.GetScale3D() * PixelToObjectSpaceScale)
65 Вызывает HeightmapCoordsToWorld.SetRotation(InLandscapeTransform.GetRotation())
68 Вызывает HeightmapCoordsToWorld.SetTranslation(InLandscapeTransform.TransformVector(PixelToObjectSpaceTranslate) + InLandscapeTransform.GetTranslation())
71 Возвращает HeightmapCoordsToWorld
```

<a id="sym-173410"></a>

## LandscapeTextureBackedRenderTargetLocals::ClearTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 22 · function

```
void LandscapeTextureBackedRenderTargetLocals::ClearTexture(UTexture2D * Texture,FColor ClearColor)
```

AST · строки 22–41

```
24 Если (Texture)
27   Вызывает FTextureCompilingManager::Get().FinishCompilation({ Texture })
28   Если (ensure((Texture->GetPlatformData()->SizeX == Texture->GetSizeX()) && (Texture->GetPlatformData()->SizeY == Texture->GetSizeY())))
30     Объявляет — TArray<FColor> Pixels;
31     Вызывает Pixels.Init(ClearColor, Texture->GetSizeX() * Texture->GetSizeY())
33     Объявляет — void* TextureData = Texture->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_WRITE);
35     Вызывает FMemory::Memcpy(TextureData, Pixels.GetData(), Pixels.Num() * sizeof(FColor))
37     Вызывает Texture->GetPlatformData()->Mips[0].BulkData.Unlock()
38     Вызывает Texture->UpdateResource()
```

<a id="sym-173411"></a>

## ULandscapeTextureBackedRenderTargetBase::PreSave

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 46 · function

```
void ULandscapeTextureBackedRenderTargetBase::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 46–54

```
48 Вызывает Super::PreSave(SaveContext)
50 Если (!bUseInternalTextureOnly)
52   Вызывает CopyToInternalTexture()
```

<a id="sym-173412"></a>

## ULandscapeTextureBackedRenderTargetBase::PostLoad

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 57 · function

```
void ULandscapeTextureBackedRenderTargetBase::PostLoad()
```

AST · строки 57–83

```
59 Вызывает Super::PostLoad()
61 Если (!bIsTemporarilyNonTransactional)
63   Вызывает SetFlags(RF_Transactional)
64   Если (IsValid(InternalTexture))
66     Вызывает InternalTexture->SetFlags(RF_Transactional)
70 Если (!bUseInternalTextureOnly && IsValid(InternalTexture))
72   Вызывает InternalTexture->ConditionalPostLoad()
74   Вызывает ReinitializeRenderTarget(/*bClear*/ false)
76   Вызывает CopyBackFromInternalTexture()
79 Если (IsValid(RenderTarget) && !bIsTemporarilyNonTransactional)
81   Вызывает RenderTarget->SetFlags(RF_Transactional)
```

<a id="sym-173413"></a>

## ULandscapeTextureBackedRenderTargetBase::PreDuplicate

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 86 · function

```
void ULandscapeTextureBackedRenderTargetBase::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

AST · строки 86–94

```
88 Вызывает Super::PreDuplicate(DupParams)
90 Если (!bUseInternalTextureOnly)
92   Вызывает CopyToInternalTexture()
```

<a id="sym-173414"></a>

## ULandscapeTextureBackedRenderTargetBase::ExportCustomProperties

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 97 · function

```
void ULandscapeTextureBackedRenderTargetBase::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

AST · строки 97–105

```
99 Вызывает Super::ExportCustomProperties(Out, Indent)
101 Если (!bUseInternalTextureOnly)
103   Вызывает CopyToInternalTexture()
```

<a id="sym-173415"></a>

## ULandscapeTextureBackedRenderTargetBase::PostEditImport

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 108 · function

```
void ULandscapeTextureBackedRenderTargetBase::PostEditImport()
```

AST · строки 108–118

```
110 Вызывает Super::PostEditImport()
112 Если (!bUseInternalTextureOnly && IsValid(InternalTexture))
114   Вызывает ReinitializeRenderTarget(/*bClear*/ false)
116   Вызывает CopyBackFromInternalTexture()
```

<a id="sym-173416"></a>

## ULandscapeTextureBackedRenderTargetBase::PostEditUndo

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 120 · function

```
void ULandscapeTextureBackedRenderTargetBase::PostEditUndo()
```

AST · строки 120–130

```
122 Вызывает Super::PostEditUndo()
124 Если (!bUseInternalTextureOnly && IsValid(InternalTexture))
126   Вызывает ReinitializeRenderTarget(/*bClear*/ false)
128   Вызывает CopyBackFromInternalTexture()
```

<a id="sym-173417"></a>

## ULandscapeTextureBackedRenderTargetBase::SetTemporarilyNonTransactional

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 135 · function

```
void ULandscapeTextureBackedRenderTargetBase::SetTemporarilyNonTransactional(bool bInIsTemporarilyNonTransactional)
```

AST · строки 135–162

```
137 Если (bInIsTemporarilyNonTransactional)
139   Вызывает ClearFlags(RF_Transactional)
140   Если (IsValid(InternalTexture))
142     Вызывает InternalTexture->ClearFlags(RF_Transactional)
144   Если (IsValid(RenderTarget))
146     Вызывает RenderTarget->ClearFlags(RF_Transactional)
149 Иначе
151   Вызывает SetFlags(RF_Transactional)
152   Если (IsValid(InternalTexture))
154     Вызывает InternalTexture->SetFlags(RF_Transactional)
156   Если (IsValid(RenderTarget))
158     Вызывает RenderTarget->SetFlags(RF_Transactional)
161 Записывает в bIsTemporarilyNonTransactional значение bInIsTemporarilyNonTransactional
```

<a id="sym-173418"></a>

## ULandscapeTextureBackedRenderTargetBase::SetUseInternalTextureOnly

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 166 · function

```
void ULandscapeTextureBackedRenderTargetBase::SetUseInternalTextureOnly(bool bUseInternalTextureOnlyIn,bool bCopyExisting)
```

AST · строки 166–202

```
168 Ветка препроцессора — #if WITH_EDITOR
169   Если (bUseInternalTextureOnly == bUseInternalTextureOnlyIn)
171     Завершает вызов без значения
174   Вызывает Modify()
175   Записывает в bUseInternalTextureOnly значение bUseInternalTextureOnlyIn
177   Если (bUseInternalTextureOnly)
180     Если (IsValid(RenderTarget) && bCopyExisting)
182       Вызывает Modify()
183       Вызывает CopyToInternalTexture()
185     Записывает в RenderTarget значение nullptr
187   Иначе
191     Если (IsValid(InternalTexture))
193       Вызывает ReinitializeRenderTarget(/*bClear*/ !bCopyExisting)
195       Если (bCopyExisting)
197         Вызывает CopyBackFromInternalTexture()
```

<a id="sym-173419"></a>

## ULandscapeTextureBackedRenderTargetBase::SetResolution

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 204 · function

```
void ULandscapeTextureBackedRenderTargetBase::SetResolution(int32 SizeXIn,int32 SizeYIn)
```

AST · строки 204–228

```
206 Ветка препроцессора — #if WITH_EDITOR
207   Если (SizeXIn == SizeX && SizeYIn == SizeY)
209     Завершает вызов без значения
212   Вызывает Modify()
213   Записывает в SizeX значение SizeXIn
214   Записывает в SizeY значение SizeYIn
215   Если (IsValid(RenderTarget))
217     Вызывает RenderTarget->Modify()
218     Вызывает RenderTarget->InitAutoFormat(SizeX, SizeY)
219     Вызывает RenderTarget->UpdateResourceImmediate()
221   Если (IsValid(InternalTexture))
223     Вызывает InternalTexture->Modify()
224     Вызывает InternalTexture->Source.Init(SizeX, SizeY, 1, 1, GetInternalTextureFormat())
225     Вызывает InternalTexture->UpdateResource()
```

<a id="sym-173420"></a>

## ULandscapeTextureBackedRenderTargetBase::Initialize

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 230 · function

```
void ULandscapeTextureBackedRenderTargetBase::Initialize()
```

AST · строки 230–252

```
232 Ветка препроцессора — #if WITH_EDITOR
233   Объявляет — using namespace LandscapeTextureBackedRenderTargetLocals;
235   Если (!IsValid(InternalTexture) || !InternalTexture->GetResource())
237     Записывает в InternalTexture значение CreateInternalTexture()
240   Вызывает InternalTexture->Source.Init(SizeX, SizeY, 1, 1, GetInternalTextureFormat())
241   Вызывает InternalTexture->UpdateResource()
243   Если (bUseInternalTextureOnly)
245     Записывает в RenderTarget значение nullptr
247   Иначе
249     Вызывает ReinitializeRenderTarget(/*bClear*/ true)
```

<a id="sym-173421"></a>

## ULandscapeWeightTextureBackedRenderTarget::SetUseAlphaChannel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 256 · function

```
void ULandscapeWeightTextureBackedRenderTarget::SetUseAlphaChannel(bool bUseAlphaChannelIn)
```

AST · строки 256–284

```
258 Ветка препроцессора — #if WITH_EDITOR
259   Если (bUseAlphaChannel == bUseAlphaChannelIn)
261     Завершает вызов без значения
263   Вызывает Modify()
264   Записывает в bUseAlphaChannel значение bUseAlphaChannelIn
270   Если (IsValid(RenderTarget))
272     Вызывает RenderTarget->Modify()
273     Записывает в RenderTarget->RenderTargetFormat значение GetRenderTargetFormat()
274     Вызывает RenderTarget->InitAutoFormat(SizeX, SizeY)
275     Вызывает RenderTarget->UpdateResourceImmediate()
277   Если (IsValid(InternalTexture))
279     Вызывает InternalTexture->Modify()
280     Вызывает InternalTexture->Source.Init(SizeX, SizeY, 1, 1, GetInternalTextureFormat())
281     Вызывает InternalTexture->UpdateResource()
```

<a id="sym-173422"></a>

## ULandscapeWeightTextureBackedRenderTarget::GetRenderTargetFormat

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 286 · function

```
ETextureRenderTargetFormat ULandscapeWeightTextureBackedRenderTarget::GetRenderTargetFormat()
```

Выбирает возвращаемое выражение по условию bUseAlphaChannel. При истинном условии вычисляется ETextureRenderTargetFormat::RTF_RGBA8, при ложном — ETextureRenderTargetFormat::RTF_R8.

AST · строки 286–289

```
288 Возвращает bUseAlphaChannel ? ETextureRenderTargetFormat::RTF_RGBA8 : ETextureRenderTargetFormat::RTF_R8
```

<a id="sym-173423"></a>

## ULandscapeWeightTextureBackedRenderTarget::GetInternalTextureFormat

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 291 · function

```
ETextureSourceFormat ULandscapeWeightTextureBackedRenderTarget::GetInternalTextureFormat()
```

Выбирает возвращаемое выражение по условию bUseAlphaChannel. При истинном условии вычисляется ETextureSourceFormat::TSF_BGRA8, при ложном — ETextureSourceFormat::TSF_G8.

AST · строки 291–294

```
293 Возвращает bUseAlphaChannel ? ETextureSourceFormat::TSF_BGRA8 : ETextureSourceFormat::TSF_G8
```

<a id="sym-173424"></a>

## ULandscapeWeightTextureBackedRenderTarget::Initialize

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 296 · function

```
void ULandscapeWeightTextureBackedRenderTarget::Initialize()
```

AST · строки 296–308

```
298 Ветка препроцессора — #if WITH_EDITOR
299   Объявляет — using namespace LandscapeTextureBackedRenderTargetLocals;
301   Вызывает Super::Initialize()
303   Если (bUseInternalTextureOnly && ensure(InternalTexture))
305     Вызывает ClearTexture(InternalTexture, FColor::White)
```

<a id="sym-173425"></a>

## ULandscapeWeightTextureBackedRenderTarget::CopyToInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 310 · function

```
void ULandscapeWeightTextureBackedRenderTarget::CopyToInternalTexture()
```

AST · строки 310–350

```
312 Ветка препроцессора — #if WITH_EDITOR
313   Объявляет — using namespace LandscapeTextureBackedRenderTargetLocals;
315   Если (!IsCopyingBackAndForthAllowed())
317     Завершает вызов без значения
320   Если (!ensure(IsValid(RenderTarget)))
322     Завершает вызов без значения
325   Если (!(ensure(IsValid(InternalTexture)) && InternalTexture->GetResource()))
327     Вызывает Modify()
328     Записывает в InternalTexture значение CreateInternalTexture()
331   Иначе
336     Вызывает InternalTexture->Modify(false)
339   Объявляет — FText ErrorMessage;
340   Если (RenderTarget->UpdateTexture(InternalTexture, CTF_Default, /*InAlphaOverride = */nullptr, /*InTextureChangingDelegate =*/ [](UTexture*){}, &ErrorMessage))
342     Вызывает check(InternalTexture->Source.GetFormat() == GetInternalTextureFormat())
343     Вызывает InternalTexture->UpdateResource()
345   Иначе
347     Вызывает UE_LOGF(LogLandscapePatch, Error, "Couldn't copy render target to internal texture: %ls", *ErrorMessage.ToString())
```

<a id="sym-173426"></a>

## ULandscapeWeightTextureBackedRenderTarget::CopyToInternalTexture::__anonba6bc3580102

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 340 · function

```
ULandscapeWeightTextureBackedRenderTarget::CopyToInternalTexture::__anonba6bc3580102(UTexture*)
```

Лямбда AST · строки 340–340

```
340 Захват лямбды — []
340 Пустое тело функции.
```

<a id="sym-173427"></a>

## ULandscapeWeightTextureBackedRenderTarget::CopyBackFromInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 352 · function

```
void ULandscapeWeightTextureBackedRenderTarget::CopyBackFromInternalTexture()
```

AST · строки 352–409

```
354 Ветка препроцессора — #if WITH_EDITOR
355   Объявляет — using namespace LandscapeTextureBackedRenderTargetLocals;
357   Если (!IsCopyingBackAndForthAllowed())
359     Завершает вызов без значения
362   Если (!ensure(IsValid(InternalTexture)))
364     Завершает вызов без значения
366   Вызывает InternalTexture->UpdateResource()
367   Вызывает FTextureCompilingManager::Get().FinishCompilation({ InternalTexture })
369   Если (!InternalTexture->GetResource())
371     Завершает вызов без значения
374   Объявляет — bool bCreatedNewRenderTarget = false;
375   Если (!ensure(IsValid(RenderTarget)))
377     Вызывает Modify()
378     Записывает в RenderTarget значение NewObject<UTextureRenderTarget2D>(this)
379     Если (GetFlags() & RF_Transactional)
381       Вызывает check(!bIsTemporarilyNonTransactional)
382       Вызывает RenderTarget->SetFlags(RF_Transactional)
384     Записывает в bCreatedNewRenderTarget значение true
387   Если (!ensure(InternalTexture->GetResource()->GetSizeX() == RenderTarget->SizeX && InternalTexture->GetResource()->GetSizeY() == RenderTarget->SizeY && RenderTarget->RenderTargetFormat == GetRenderTargetFormat()))
391     Если (!bCreatedNewRenderTarget)
393       Вызывает RenderTarget->Modify()
395     Записывает в RenderTarget->RenderTargetFormat значение GetRenderTargetFormat()
396     Вызывает RenderTarget->InitAutoFormat(InternalTexture->GetResource()->GetSizeX(), InternalTexture->GetResource()->GetSizeY())
397     Вызывает RenderTarget->UpdateResourceImmediate(false)
400   Объявляет — FTextureResource* Source = InternalTexture->GetResource();
401   Объявляет — FTextureResource* Destination = RenderTarget->GetResource();
403   Вызывает ENQUEUE_RENDER_COMMAND(LandscapeTextureHeightPatchRTToTexture)( [Source, Destination](FRHICommandListImmediate& RHICmdList) { UE::Landscape::PatchUtil::CopyTextureOnRenderThread(RHICmdList, *Source, *Destination); })
```

<a id="sym-173428"></a>

## ULandscapeWeightTextureBackedRenderTarget::CopyBackFromInternalTexture::__anonba6bc3580202

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 405 · function

```
ULandscapeWeightTextureBackedRenderTarget::CopyBackFromInternalTexture::__anonba6bc3580202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 405–407

```
404 Захват лямбды — [Source, Destination]
406 Вызывает UE::Landscape::PatchUtil::CopyTextureOnRenderThread(RHICmdList, *Source, *Destination)
```

<a id="sym-173429"></a>

## ULandscapeHeightTextureBackedRenderTarget::SetFormat

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 412 · function

```
void ULandscapeHeightTextureBackedRenderTarget::SetFormat(ETextureRenderTargetFormat FormatToUse)
```

AST · строки 412–432

```
414 Ветка препроцессора — #if WITH_EDITOR
415   Если (RenderTargetFormat == FormatToUse)
417     Завершает вызов без значения
419   Вызывает Modify()
420   Записывает в RenderTargetFormat значение FormatToUse
424   Если (IsValid(RenderTarget))
426     Вызывает RenderTarget->Modify()
427     Записывает в RenderTarget->RenderTargetFormat значение GetRenderTargetFormat()
428     Вызывает RenderTarget->InitAutoFormat(SizeX, SizeY)
429     Вызывает RenderTarget->UpdateResourceImmediate()
```

<a id="sym-173430"></a>

## ULandscapeHeightTextureBackedRenderTarget::Initialize

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 434 · function

```
void ULandscapeHeightTextureBackedRenderTarget::Initialize()
```

AST · строки 434–447

```
436 Ветка препроцессора — #if WITH_EDITOR
437   Объявляет — using namespace LandscapeTextureBackedRenderTargetLocals;
438   Вызывает Super::Initialize()
440   Объявляет — const FColor LandscapeNativeMidHeightColor = LandscapeDataAccess::PackHeight(LandscapeDataAccess::MidValue);
442   Если (bUseInternalTextureOnly && ensure(InternalTexture))
444     Вызывает ClearTexture(InternalTexture, LandscapeNativeMidHeightColor)
```

<a id="sym-173431"></a>

## ULandscapeHeightTextureBackedRenderTarget::CopyToInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 449 · function

```
void ULandscapeHeightTextureBackedRenderTarget::CopyToInternalTexture()
```

AST · строки 449–521

```
451 Ветка препроцессора — #if WITH_EDITOR
452   Объявляет — using namespace LandscapeTextureBackedRenderTargetLocals;
454   Если (!IsCopyingBackAndForthAllowed())
456     Завершает вызов без значения
459   Если (!ensure(IsValid(RenderTarget)))
461     Завершает вызов без значения
464   Если (!(ensure(IsValid(InternalTexture)) && InternalTexture->GetResource()))
466     Вызывает Modify()
467     Записывает в InternalTexture значение CreateInternalTexture()
469   Иначе
474     Вызывает InternalTexture->Modify(false)
477   Объявляет — UTextureRenderTarget2D* NativeEncodingRenderTarget = RenderTarget;
482   Если (NativeEncodingRenderTarget->RenderTargetFormat != ETextureRenderTargetFormat::RTF_RGBA8)
485     Записывает в NativeEncodingRenderTarget значение NewObject<UTextureRenderTarget2D>(this)
486     Записывает в NativeEncodingRenderTarget->RenderTargetFormat значение ETextureRenderTargetFormat::RTF_RGBA8
487     Вызывает NativeEncodingRenderTarget->InitAutoFormat(RenderTarget->SizeX, RenderTarget->SizeY)
488     Вызывает NativeEncodingRenderTarget->UpdateResourceImmediate(false)
490     Объявляет — FTextureResource* Source = RenderTarget->GetResource();
491     Объявляет — FTextureResource* Destination = NativeEncodingRenderTarget->GetResource();
493     Вызывает ENQUEUE_RENDER_COMMAND(LandscapeTextureHeightPatchRTToTexture)( [this, Source, Destination](FRHICommandListImmediate& RHICmdList) { using namespace UE::Landscape; FRDGBuilder GraphBuilder(RHICmdList, RDG_EVENT_NAME("LandscapeTextureHeightPatchConvertToNative")); FRDGTextureRef SourceTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Source->GetTexture2DRHI(), TEXT("ConversionSource"))); FRDGTextureRef DestinationTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Destination->GetTexture2DRHI(), TEXT("ConversionDestination"))); FConvertToNativeLandscapePatchPS::AddToRenderGraph(GraphBuilder, SourceTexture, DestinationTexture, ConversionParams); GraphBuilder.Execute(); })
510   Объявляет — FText ErrorMessage;
511   Если (NativeEncodingRenderTarget->UpdateTexture(InternalTexture, CTF_Default, /*InAlphaOverride = */nullptr, /*InTextureChangingDelegate =*/ [](UTexture*) {}, &ErrorMessage))
513     Вызывает check(InternalTexture->Source.GetFormat() == GetInternalTextureFormat())
514     Вызывает InternalTexture->UpdateResource()
516   Иначе
518     Вызывает UE_LOGF(LogLandscapePatch, Error, "Couldn't copy render target to internal texture: %ls", *ErrorMessage.ToString())
```

<a id="sym-173432"></a>

## ULandscapeHeightTextureBackedRenderTarget::CopyToInternalTexture::__anonba6bc3580302

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 495 · function

```
ULandscapeHeightTextureBackedRenderTarget::CopyToInternalTexture::__anonba6bc3580302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 495–506

```
494 Захват лямбды — [this, Source, Destination]
496 Объявляет — using namespace UE::Landscape;
498 Объявляет — FRDGBuilder GraphBuilder(RHICmdList, RDG_EVENT_NAME("LandscapeTextureHeightPatchConvertToNative"));
500 Объявляет — FRDGTextureRef SourceTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Source->GetTexture2DRHI(), TEXT("ConversionSource")));
501 Объявляет — FRDGTextureRef DestinationTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Destination->GetTexture2DRHI(), TEXT("ConversionDestination")));
503 Вызывает FConvertToNativeLandscapePatchPS::AddToRenderGraph(GraphBuilder, SourceTexture, DestinationTexture, ConversionParams)
505 Вызывает GraphBuilder.Execute()
```

<a id="sym-173433"></a>

## ULandscapeHeightTextureBackedRenderTarget::CopyToInternalTexture::__anonba6bc3580402

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 511 · function

```
ULandscapeHeightTextureBackedRenderTarget::CopyToInternalTexture::__anonba6bc3580402(UTexture*)
```

Лямбда AST · строки 511–511

```
511 Захват лямбды — []
511 Пустое тело функции.
```

<a id="sym-173434"></a>

## ULandscapeHeightTextureBackedRenderTarget::CopyBackFromInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 523 · function

```
void ULandscapeHeightTextureBackedRenderTarget::CopyBackFromInternalTexture()
```

AST · строки 523–606

```
525 Ветка препроцессора — #if WITH_EDITOR
526   Объявляет — using namespace LandscapeTextureBackedRenderTargetLocals;
528   Если (!IsCopyingBackAndForthAllowed())
530     Завершает вызов без значения
533   Если (!ensure(IsValid(InternalTexture)))
535     Завершает вызов без значения
538   Вызывает InternalTexture->UpdateResource()
539   Вызывает FTextureCompilingManager::Get().FinishCompilation({ InternalTexture })
541   Если (!InternalTexture->GetResource())
543     Завершает вызов без значения
546   Объявляет — bool bCreatedNewRenderTarget = false;
547   Если (!ensure(IsValid(RenderTarget)))
549     Вызывает Modify()
550     Записывает в RenderTarget значение NewObject<UTextureRenderTarget2D>(this)
551     Если (GetFlags() & RF_Transactional)
553       Вызывает check(!bIsTemporarilyNonTransactional)
554       Вызывает RenderTarget->SetFlags(RF_Transactional)
556     Записывает в bCreatedNewRenderTarget значение true
559   Если (!ensure(InternalTexture->GetResource()->GetSizeX() == RenderTarget->SizeX && InternalTexture->GetResource()->GetSizeY() == RenderTarget->SizeY && RenderTarget->RenderTargetFormat == GetRenderTargetFormat()))
563     Если (!bCreatedNewRenderTarget)
565       Вызывает RenderTarget->Modify()
567     Записывает в RenderTarget->RenderTargetFormat значение GetRenderTargetFormat()
568     Вызывает RenderTarget->InitAutoFormat(InternalTexture->GetResource()->GetSizeX(), InternalTexture->GetResource()->GetSizeY())
571   Объявляет — FTextureResource* Source = InternalTexture->GetResource();
572   Объявляет — FTextureResource* Destination = RenderTarget->GetResource();
573   Если (!ensure(Source && Destination))
575     Завершает вызов без значения
579   Если (RenderTarget->RenderTargetFormat != ETextureRenderTargetFormat::RTF_RGBA8)
581     Вызывает ENQUEUE_RENDER_COMMAND(LandscapeTextureHeightPatchRTToTexture)( [this, Source, Destination](FRHICommandListImmediate& RHICmdList) { using namespace UE::Landscape; FRDGBuilder GraphBuilder(RHICmdList, RDG_EVENT_NAME("LandscapeTextureHeightPatchConvertFromNative")); FRDGTextureRef SourceTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Source->GetTexture2DRHI(), TEXT("ConversionSource"))); FRDGTextureRef DestinationTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Destination->GetTexture2DRHI(), TEXT("ConversionDestination"))); FConvertBackFromNativeLandscapePatchPS::AddToRenderGraph(GraphBuilder, SourceTexture, DestinationTexture, ConversionParams); GraphBuilder.Execute(); })
596   Иначе
599     Вызывает ENQUEUE_RENDER_COMMAND(LandscapeTextureHeightPatchRTToTexture)( [Source, Destination](FRHICommandListImmediate& RHICmdList) { UE::Landscape::PatchUtil::CopyTextureOnRenderThread(RHICmdList, *Source, *Destination); })
```

<a id="sym-173435"></a>

## ULandscapeHeightTextureBackedRenderTarget::CopyBackFromInternalTexture::__anonba6bc3580502

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 583 · function

```
ULandscapeHeightTextureBackedRenderTarget::CopyBackFromInternalTexture::__anonba6bc3580502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 583–594

```
582 Захват лямбды — [this, Source, Destination]
584 Объявляет — using namespace UE::Landscape;
586 Объявляет — FRDGBuilder GraphBuilder(RHICmdList, RDG_EVENT_NAME("LandscapeTextureHeightPatchConvertFromNative"));
588 Объявляет — FRDGTextureRef SourceTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Source->GetTexture2DRHI(), TEXT("ConversionSource")));
589 Объявляет — FRDGTextureRef DestinationTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Destination->GetTexture2DRHI(), TEXT("ConversionDestination")));
591 Вызывает FConvertBackFromNativeLandscapePatchPS::AddToRenderGraph(GraphBuilder, SourceTexture, DestinationTexture, ConversionParams)
593 Вызывает GraphBuilder.Execute()
```

<a id="sym-173436"></a>

## ULandscapeHeightTextureBackedRenderTarget::CopyBackFromInternalTexture::__anonba6bc3580602

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 601 · function

```
ULandscapeHeightTextureBackedRenderTarget::CopyBackFromInternalTexture::__anonba6bc3580602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 601–603

```
600 Захват лямбды — [Source, Destination]
602 Вызывает UE::Landscape::PatchUtil::CopyTextureOnRenderThread(RHICmdList, *Source, *Destination)
```

<a id="sym-173437"></a>

## ULandscapeTextureBackedRenderTargetBase::IsCopyingBackAndForthAllowed

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 608 · function

```
bool ULandscapeTextureBackedRenderTargetBase::IsCopyingBackAndForthAllowed()
```

AST · строки 608–616

```
610 Объявляет — UWorld* World = GetWorld();
611 Возвращает IsValidChecked(this) && !IsTemplate() // Note that having a null world is ok because we get that temporarily while rerunning construction // scripts. However if we do have a world, it should be the normal editor one. && (!World || (IsValid(World) && World->WorldType == EWorldType::Editor)) && FApp::CanEverRender()
```

<a id="sym-173438"></a>

## ULandscapeTextureBackedRenderTargetBase::ReinitializeRenderTarget

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 618 · function

```
void ULandscapeTextureBackedRenderTargetBase::ReinitializeRenderTarget(bool bClear)
```

AST · строки 618–637

```
620 Если (!IsValid(RenderTarget))
622   Вызывает Modify()
623   Записывает в RenderTarget значение NewObject<UTextureRenderTarget2D>(this)
624   Если (GetFlags() & RF_Transactional)
626     Вызывает check(!bIsTemporarilyNonTransactional)
627     Вызывает RenderTarget->SetFlags(RF_Transactional)
630 Иначе
632   Вызывает RenderTarget->Modify()
634 Записывает в RenderTarget->RenderTargetFormat значение GetRenderTargetFormat()
635 Вызывает RenderTarget->InitAutoFormat(SizeX, SizeY)
636 Вызывает RenderTarget->UpdateResourceImmediate(bClear)
```

<a id="sym-173439"></a>

## ULandscapeTextureBackedRenderTargetBase::CreateInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTextureBackedRenderTarget.cpp, строка 640 · function

```
UTexture2D * ULandscapeTextureBackedRenderTargetBase::CreateInternalTexture()
```

AST · строки 640–660

```
642 Объявляет — UTexture2D* Texture = NewObject<UTexture2D>(this);
643 Если (GetFlags() & RF_Transactional)
645   Вызывает check(!bIsTemporarilyNonTransactional)
646   Вызывает Texture->SetFlags(RF_Transactional)
648 Записывает в Texture->SRGB значение false
649 Записывает в Texture->MipGenSettings значение TMGS_NoMipmaps
650 Записывает в Texture->AddressX значение TA_Clamp
651 Записывает в Texture->AddressY значение TA_Clamp
654 Записывает в Texture->CompressionNone значение true
657 Вызывает Texture->Source.UseHashAsGuid()
659 Возвращает Texture
```

<a id="sym-173440"></a>

## LandscapeTexturePatchLocals::TransitionSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 38 · function

```
void LandscapeTexturePatchLocals::TransitionSourceMode(ELandscapeTexturePatchSourceMode OldMode,ELandscapeTexturePatchSourceMode NewMode,TObjectPtr<UTexture> & OutTextureAsset,TObjectPtr<TextureBackedRTType> & OutInternalData,ELandscapeTexturePatchTextureChannel & OutTextureChannel,TUniqueFunction<TextureBackedRTType * ()> InternalDataBuilder)
```

AST · строки 38–97

```
43 Если (OutTextureChannel == ELandscapeTexturePatchTextureChannel::None && NewMode != OldMode)
45   Записывает в OutTextureChannel значение ELandscapeTexturePatchTextureChannel::Red
48 Если (NewMode == ELandscapeTexturePatchSourceMode::None)
50   Записывает в OutTextureAsset значение nullptr
51   Записывает в OutInternalData значение nullptr
54   Записывает в OutTextureChannel значение ELandscapeTexturePatchTextureChannel::None
56 Иначе
56   Если (NewMode == ELandscapeTexturePatchSourceMode::TextureAsset)
58     Записывает в OutInternalData значение nullptr
60   Иначе
62     Объявляет — bool bWillUseTextureOnly = (NewMode == ELandscapeTexturePatchSourceMode::InternalTexture);
63     Объявляет — bool bNeedToCopyTextureAsset = (OldMode == ELandscapeTexturePatchSourceMode::TextureAsset && IsValid(OutTextureAsset) && OutTextureAsset->GetResource());
66     Если (!OutInternalData)
68       Записывает в OutInternalData значение InternalDataBuilder()
69       Вызывает OutInternalData->SetUseInternalTextureOnly(bWillUseTextureOnly && !bNeedToCopyTextureAsset)
70       Вызывает OutInternalData->Initialize()
72     Иначе
74       Вызывает OutInternalData->Modify()
77     Вызывает OutInternalData->SetUseInternalTextureOnly(bWillUseTextureOnly && !bNeedToCopyTextureAsset)
78     Если (bNeedToCopyTextureAsset)
81       Объявляет — FTextureResource* Source = OutTextureAsset->GetResource();
82       Объявляет — FTextureResource* Destination = OutInternalData->GetRenderTarget()->GetResource();
84       Вызывает ENQUEUE_RENDER_COMMAND(LandscapeTextureHeightPatchRTToTexture)( [Source, Destination](FRHICommandListImmediate& RHICmdList) { UE::Landscape::PatchUtil::CopyTextureOnRenderThread(RHICmdList, *Source, *Destination); })
93     Вызывает OutInternalData->SetUseInternalTextureOnly(bWillUseTextureOnly)
95     Записывает в OutTextureAsset значение nullptr
```

<a id="sym-173441"></a>

## LandscapeTexturePatchLocals::TransitionSourceMode::__anon699935c70102

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 86 · function

```
LandscapeTexturePatchLocals::TransitionSourceMode::__anon699935c70102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [Source, Destination]
87 Вызывает UE::Landscape::PatchUtil::CopyTextureOnRenderThread(RHICmdList, *Source, *Destination)
```

<a id="sym-173442"></a>

## LandscapeTexturePatchLocals::DoReinitializationOverlapCheck

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 106 · function

```
void LandscapeTexturePatchLocals::DoReinitializationOverlapCheck(FMatrix44f & PatchToHeightmapUVs,int32 PatchTextureSizeX,int32 PatchTextureSizeY)
```

AST · строки 106–124

```
108 Объявляет — auto IsInsideHeightmap = [&PatchToHeightmapUVs](int32 X, int32 Y)->bool { float U = PatchToHeightmapUVs.M[0][0] * X + PatchToHeightmapUVs.M[0][1] * Y + PatchToHeightmapUVs.M[0][3]; float V = PatchToHeightmapUVs.M[1][0] * X + PatchToHeightmapUVs.M[1][1] * Y + PatchToHeightmapUVs.M[1][3]; return U >= 0 && U <= 1 && V >= 0 && V <= 1; };
116 Если (!IsInsideHeightmap(0, 0) || !IsInsideHeightmap(0, PatchTextureSizeY-1) || !IsInsideHeightmap(PatchTextureSizeX-1, 0) || !IsInsideHeightmap(PatchTextureSizeX-1, PatchTextureSizeY-1))
121   Вызывает UE_LOGF(LogLandscapePatch, Warning, "ULandscapeTexturePatch::Reinitialize: Part or all of the patch was outside " "a region of landscape being rendered. Reinitialization might not work be fully supported here.")
```

<a id="sym-173443"></a>

## LandscapeTexturePatchLocals::DoReinitializationOverlapCheck::__anon699935c70202

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 109 · function

```
bool LandscapeTexturePatchLocals::DoReinitializationOverlapCheck::__anon699935c70202(int32 X, int32 Y)
```

Лямбда AST · строки 109–114

```
108 Захват лямбды — [&PatchToHeightmapUVs]
110 Объявляет — float U = PatchToHeightmapUVs.M[0][0] * X + PatchToHeightmapUVs.M[0][1] * Y + PatchToHeightmapUVs.M[0][3];
111 Объявляет — float V = PatchToHeightmapUVs.M[1][0] * X + PatchToHeightmapUVs.M[1][1] * Y + PatchToHeightmapUVs.M[1][3];
113 Возвращает U >= 0 && U <= 1 && V >= 0 && V <= 1
```

<a id="sym-173444"></a>

## LandscapeTexturePatchLocals::GetTexturePatchAlphaResource

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 126 · function

```
void LandscapeTexturePatchLocals::GetTexturePatchAlphaResource(FLandscapeTexturePatchAlphaSettings & InAlphaSettings,UObject * InOuter,FTextureResource * & OutAlphaTextureResource)
```

AST · строки 126–159

```
128 Объявляет — UTexture* PatchAlphaUObject = nullptr;
130 Выбор ветви — switch (InAlphaSettings.GetAlphaSourceMode())
132   Ветка ELandscapeTexturePatchAlphaSourceMode::None
133     Выходит из ближайшего цикла или switch — break;
134   Ветка ELandscapeTexturePatchAlphaSourceMode::SourceTextureChannel
135     Выходит из ближайшего цикла или switch — break;
136   Ветка ELandscapeTexturePatchAlphaSourceMode::InternalTexture
137     Записывает в PatchAlphaUObject значение InAlphaSettings.GetAlphaInternalTexture(InOuter)
138     Выходит из ближайшего цикла или switch — break;
139   Ветка ELandscapeTexturePatchAlphaSourceMode::TextureBackedRenderTarget
140     Записывает в PatchAlphaUObject значение InAlphaSettings.GetAlphaRenderTarget(InOuter)
141     Выходит из ближайшего цикла или switch — break;
142   Ветка ELandscapeTexturePatchAlphaSourceMode::TextureAsset
144     Если (InAlphaSettings.AlphaTextureAsset && InAlphaSettings.AlphaTextureAsset->VirtualTextureStreaming != 0)
146       Вызывает UE_LOGF(LogLandscapePatch, Error, "ULandscapeTexturePatch::GetTexturePatchAlphaResource: Virtual textures are not supported. ")
147       Завершает вызов без значения
149     Записывает в PatchAlphaUObject значение InAlphaSettings.AlphaTextureAsset
150     Выходит из ближайшего цикла или switch — break;
151   Ветка default
152     Вызывает checkNoEntry()
155 Если (IsValid(PatchAlphaUObject))
157   Записывает в OutAlphaTextureResource значение PatchAlphaUObject->GetResource()
```

<a id="sym-173445"></a>

## LandscapeTexturePatchLocals::GetCoverageWithExtraPixel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 167 · function

```
FVector2D LandscapeTexturePatchLocals::GetCoverageWithExtraPixel(const FVector2D & Resolution,const FVector2D & Coverage)
```

AST · строки 167–173

```
171 Объявляет — FVector2D TargetPixelSize(Coverage / FVector2D::Max(Resolution - 1, FVector2D(1, 1)));
172 Возвращает TargetPixelSize * Resolution
```

<a id="sym-173446"></a>

## LandscapeTexturePatchLocals::AlphaModeToSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 177 · function

```
ELandscapeTexturePatchSourceMode LandscapeTexturePatchLocals::AlphaModeToSourceMode(ELandscapeTexturePatchAlphaSourceMode InMode)
```

AST · строки 177–195

```
179 Выбор ветви — switch (InMode)
182   Ветка ELandscapeTexturePatchAlphaSourceMode::None
183   Ветка ELandscapeTexturePatchAlphaSourceMode::SourceTextureChannel
184     Возвращает ELandscapeTexturePatchSourceMode::None
185   Ветка ELandscapeTexturePatchAlphaSourceMode::InternalTexture
186     Возвращает ELandscapeTexturePatchSourceMode::InternalTexture
187   Ветка ELandscapeTexturePatchAlphaSourceMode::TextureBackedRenderTarget
188     Возвращает ELandscapeTexturePatchSourceMode::TextureBackedRenderTarget
189   Ветка ELandscapeTexturePatchAlphaSourceMode::TextureAsset
190     Возвращает ELandscapeTexturePatchSourceMode::TextureAsset
191   Ветка default
192     Вызывает checkNoEntry()
194 Возвращает ELandscapeTexturePatchSourceMode::None
```

<a id="sym-173447"></a>

## FLandscapeTexturePatchTextureTransform::GetTransformAsMatrix

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 198 · function

```
FMatrix44d FLandscapeTexturePatchTextureTransform::GetTransformAsMatrix(const FTransform & PatchToWorldIn,const FVector2f & PatchWorldDimensionsIn) const
```

AST · строки 198–238

```
200 Объявляет — const FVector PatchWorldScale = PatchToWorldIn.GetScale3D();
201 Объявляет — const FVector2f ScaledPatchDimensions = PatchWorldDimensionsIn * FVector2f(PatchWorldScale.X, PatchWorldScale.Y);
204 Объявляет — const double ScaleX = FMath::Abs(Scale.X) < SMALL_NUMBER ? FMath::FloatSelect(Scale.X, 1.0, -1.0) * SMALL_NUMBER : Scale.X;
205 Объявляет — const double ScaleY = FMath::Abs(Scale.Y) < SMALL_NUMBER ? FMath::FloatSelect(Scale.Y, 1.0, -1.0) * SMALL_NUMBER : Scale.Y;
208 Объявляет — FVector UVOffset = FVector(Offset.X, Offset.Y, 0.0);
211 Если (bUseWorldPositionSampling)
214   Объявляет — const FVector UVWorldScale = FVector(ScaleX, ScaleY, 1.0);
215   Объявляет — const FVector UVRelativeScale = FVector(ScaledPatchDimensions.X * ScaleX, ScaledPatchDimensions.Y * ScaleY, 1.0);
218   Обновляет UVOffset операцией += с FVector(ScaleX / 2, ScaleY / 2, 0)
221   Если (!bUseWorldSpaceScale)
223     Обновляет UVOffset операцией *= с FVector(ScaledPatchDimensions.X, ScaledPatchDimensions.Y, 0)
226   Объявляет — const FTransform TextureUVToWorld = FTransform(FRotator(0, Rotation, 0), UVOffset, bUseWorldSpaceScale ? UVWorldScale : UVRelativeScale);
228   Возвращает TextureUVToWorld.ToInverseMatrixWithScale()
230 Иначе
233   Объявляет — FVector UVRelativeScale = FVector(1.0 / ScaleX, 1.0 / ScaleY, 1.0);
234   Объявляет — FVector2f UVWorldScale = ScaledPatchDimensions / FVector2f(ScaleX, ScaleY);
236   Возвращает FTransform(FRotator(0.0, Rotation, 0.0), UVOffset, bUseWorldSpaceScale ? FVector(UVWorldScale.X, UVWorldScale.Y, 1.0) : UVRelativeScale).ToMatrixWithScale()
```

<a id="sym-173448"></a>

## FLandscapeTexturePatchAlphaSettings::GetAlphaRenderTarget

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 240 · function

```
UTextureRenderTarget2D * FLandscapeTexturePatchAlphaSettings::GetAlphaRenderTarget(UObject * InOuter,bool bAlwaysMarkDirty)
```

AST · строки 240–262

```
242 Ветка препроцессора — #if WITH_EDITOR
244   Если (!InOuter || InOuter->IsTemplate())
246     Возвращает nullptr
250   Если (AlphaSourceMode == ELandscapeTexturePatchAlphaSourceMode::TextureBackedRenderTarget)
252     Если (!InternalAlphaData || !InternalAlphaData->GetRenderTarget())
254       Вызывает SetAlphaSourceMode(AlphaSourceMode, InOuter, bAlwaysMarkDirty)
257     Возвращает ensure(InternalAlphaData) ? InternalAlphaData->GetRenderTarget() : nullptr
261 Возвращает nullptr
```

<a id="sym-173449"></a>

## FLandscapeTexturePatchAlphaSettings::GetAlphaInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 264 · function

```
UTexture2D * FLandscapeTexturePatchAlphaSettings::GetAlphaInternalTexture(UObject * InOuter,bool bAlwaysMarkDirty)
```

AST · строки 264–287

```
266 Ветка препроцессора — #if WITH_EDITOR
268   Если (!InOuter || InOuter->IsTemplate())
270     Возвращает nullptr
274   Если (AlphaSourceMode == ELandscapeTexturePatchAlphaSourceMode::InternalTexture || AlphaSourceMode == ELandscapeTexturePatchAlphaSourceMode::TextureBackedRenderTarget)
277     Если (!InternalAlphaData || !InternalAlphaData->GetInternalTexture())
279       Вызывает SetAlphaSourceMode(AlphaSourceMode, InOuter, bAlwaysMarkDirty)
282     Возвращает ensure(InternalAlphaData) ? InternalAlphaData->GetInternalTexture() : nullptr
286 Возвращает nullptr
```

<a id="sym-173450"></a>

## FLandscapeTexturePatchAlphaSettings::SetAlphaSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 289 · function

```
void FLandscapeTexturePatchAlphaSettings::SetAlphaSourceMode(ELandscapeTexturePatchAlphaSourceMode InNewSourceMode,UObject * InOuter,bool bAlwaysMarkDirty)
```

AST · строки 289–353

```
291 Ветка препроцессора — #if WITH_EDITOR
292   Объявляет — using namespace LandscapeTexturePatchLocals;
293   Если (InNewSourceMode == AlphaSourceMode)
295     Завершает вызов без значения
299   Если (!InOuter->IsTemplate())
301     Вызывает InOuter->Modify(bAlwaysMarkDirty)
303     Объявляет — FVector2D Resolution;
305     Если (ULandscapeTexturePatch* WeightTexturePatch = Cast<ULandscapeTexturePatch>(InOuter->GetOuter()))
307       Записывает в Resolution значение WeightTexturePatch->GetResolution()
309     Иначе
312       Объявляет — ULandscapeTexturePatch* TexturePatch = CastChecked<ULandscapeTexturePatch>(InOuter);
313       Записывает в Resolution значение TexturePatch->GetResolution()
317     Объявляет — ELandscapeTexturePatchSourceMode OldMode = AlphaModeToSourceMode(AlphaSourceMode);
318     Объявляет — ELandscapeTexturePatchSourceMode NewMode = AlphaModeToSourceMode(InNewSourceMode);
320     Вызывает TransitionSourceMode<ULandscapeWeightTextureBackedRenderTarget>(OldMode, NewMode, AlphaTextureAsset, InternalAlphaData, AlphaTextureChannel, [&Resolution, this, InOuter]() { check(InOuter); ULandscapeWeightTextureBackedRenderTarget* InternalDataToReturn = NewObject<ULandscapeWeightTextureBackedRenderTarget>(InOuter); // Only set the transactional flag on that new sub-object if the outer is (it can happen that the outer is temporarily made non-transactional in which case, we don't want // one of its sub-objects to become transactional) : if (InOuter->GetFlags() & RF_Transactional) { InternalDataToReturn->SetFlags(RF_Transactional); } InternalDataToReturn->SetResolution(Resolution.X, Resolution.Y); // Alpha texture only uses a single color channel and will use RTF_R8/TSF_G8 formats for internal texture/render targets InternalDataToReturn->SetUseAlphaChannel(false); return InternalDataToReturn; })
338     Если (AlphaTextureChannel == ELandscapeTexturePatchTextureChannel::None && InNewSourceMode == ELandscapeTexturePatchAlphaSourceMode::SourceTextureChannel)
340       Записывает в AlphaTextureChannel значение ELandscapeTexturePatchTextureChannel::Alpha
345   Иначе
345     Если (AlphaSourceMode != ELandscapeTexturePatchAlphaSourceMode::TextureAsset)
347       Записывает в AlphaTextureAsset значение nullptr
350   Записывает в AlphaSourceMode значение InNewSourceMode
351   Записывает в DetailPanelAlphaSourceMode значение InNewSourceMode
```

<a id="sym-173451"></a>

## FLandscapeTexturePatchAlphaSettings::SetAlphaSourceMode::__anon699935c70302

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 321 · function

```
FLandscapeTexturePatchAlphaSettings::SetAlphaSourceMode::__anon699935c70302()
```

Лямбда AST · строки 321–334

```
320 Захват лямбды — [&Resolution, this, InOuter]
322 Вызывает check(InOuter)
323 Объявляет — ULandscapeWeightTextureBackedRenderTarget* InternalDataToReturn = NewObject<ULandscapeWeightTextureBackedRenderTarget>(InOuter);
326 Если (InOuter->GetFlags() & RF_Transactional)
328   Вызывает InternalDataToReturn->SetFlags(RF_Transactional)
330 Вызывает InternalDataToReturn->SetResolution(Resolution.X, Resolution.Y)
332 Вызывает InternalDataToReturn->SetUseAlphaChannel(false)
333 Возвращает InternalDataToReturn
```

<a id="sym-173452"></a>

## ULandscapeTexturePatch::GetRenderFlags

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 356 · function

```
UE::Landscape::EditLayers::ERenderFlags ULandscapeTexturePatch::GetRenderFlags(const UE::Landscape::EditLayers::FMergeContext * InMergeContext) const
```

AST · строки 356–380

```
358 Объявляет — using namespace UE::Landscape::EditLayers;
360 Объявляет — ERenderFlags RenderFlags = ERenderFlags::None;
363 Если (InMergeContext->IsHeightmapMerge() && bReinitializeHeightOnNextRender)
365   Обновляет RenderFlags операцией |= с ERenderFlags::RenderMode_Immediate
367 Иначе
367   Если (!InMergeContext->IsHeightmapMerge() && Algo::AnyOf(WeightPatches, [](const TObjectPtr<ULandscapeWeightPatchTextureInfo>& InWeightPatch) { return IsValid(InWeightPatch) && InWeightPatch->bReinitializeOnNextRender; }))
372     Обновляет RenderFlags операцией |= с ERenderFlags::RenderMode_Immediate
374   Иначе
376     Обновляет RenderFlags операцией |= с ERenderFlags::RenderMode_Recorded
378 Обновляет RenderFlags операцией |= с ERenderFlags::BlendMode_SeparateBlend | ERenderFlags::RenderLayerGroup_SupportsGrouping
379 Возвращает RenderFlags
```

<a id="sym-173453"></a>

## ULandscapeTexturePatch::GetRenderFlags::__anon699935c70402

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 368 · function

```
ULandscapeTexturePatch::GetRenderFlags::__anon699935c70402(const TObjectPtr<ULandscapeWeightPatchTextureInfo>& InWeightPatch)
```

Лямбда AST · строки 368–370

```
367 Захват лямбды — []
369 Возвращает IsValid(InWeightPatch) && InWeightPatch->bReinitializeOnNextRender
```

<a id="sym-173454"></a>

## ULandscapeTexturePatch::CanGroupRenderLayerWith

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 382 · function

```
bool ULandscapeTexturePatch::CanGroupRenderLayerWith(TScriptInterface<ILandscapeEditLayerRenderer> InOtherRenderer) const
```

AST · строки 382–388

```
384 Объявляет — UObject* OtherRenderer = InOtherRenderer.GetObject();
385 Вызывает check(OtherRenderer != nullptr)
387 Возвращает OtherRenderer->IsA<ULandscapeTexturePatch>()
```

<a id="sym-173455"></a>

## ULandscapeTexturePatch::RenderLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 390 · function

```
bool ULandscapeTexturePatch::RenderLayer(UE::Landscape::EditLayers::FRenderParams & RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

AST · строки 390–483

```
392 Объявляет — using namespace UE::Landscape;
393 Объявляет — using namespace UE::Landscape::PatchUtil;
394 Объявляет — using namespace UE::Landscape::EditLayers;
396 Объявляет — FTransform LandscapeHeightmapToWorld = GetHeightmapToWorld(RenderParams.RenderAreaWorldTransform);
398 Объявляет — ULandscapeScratchRenderTarget* LandscapeScratchRT = RenderParams.MergeRenderContext->GetBlendRenderTargetWrite();
400 Объявляет — const bool bIsHeightmapTarget = RenderParams.MergeRenderContext->IsHeightmapMerge();
401 Если (bIsHeightmapTarget)
403   Объявляет — UTextureRenderTarget2D* CurrentData = LandscapeScratchRT->TryGetRenderTarget2D();
404   Если (!ensure(CurrentData))
406     Возвращает false
409   Если (bReinitializeHeightOnNextRender)
411     Записывает в bReinitializeHeightOnNextRender значение false
412     Вызывает checkf(!RDGBuilderRecorder.IsRecording(), TEXT("We should be using ERenderFlags::RenderMode_Immediate when reinitializing height"))
413     Вызывает ReinitializeHeight(CurrentData, LandscapeHeightmapToWorld)
414     Возвращает true
416   Иначе
418     Вызывает checkf(RDGBuilderRecorder.IsRecording(), TEXT("We should be using ERenderFlags::RenderMode_Recorded in the typical case"))
419     Объявляет — bool bHasRenderedSomething = false;
420     Вызывает ApplyToHeightmap(&RenderParams, RDGBuilderRecorder, CurrentData, GetHeightmapToWorld(RenderParams.RenderAreaWorldTransform), bHasRenderedSomething)
421     Возвращает bHasRenderedSomething
427 Объявляет — UTextureRenderTarget2DArray* TextureArray = LandscapeScratchRT->TryGetRenderTarget2DArray();
428 Вызывает check(TextureArray != nullptr)
430 Объявляет — int32 NumTargetLayersInGroup = RenderParams.TargetLayerGroupLayerNames.Num();
431 Вызывает check(LandscapeScratchRT->GetEffectiveNumSlices() == NumTargetLayersInGroup)
433 Объявляет — bool bHasRenderedSomething = false;
435 Цикл — for (int32 TargetLayerIndexInGroup = 0; TargetLayerIndexInGroup < NumTargetLayersInGroup; ++TargetLayerIndexInGroup)
437   Объявляет — bool bIsVisibilityLayer = ensure(TargetLayerIndexInGroup < RenderParams.TargetLayerGroupLayerInfos.Num()) && UE::Landscape::IsVisibilityLayer(RenderParams.TargetLayerGroupLayerInfos[TargetLayerIndexInGroup]);
441   Объявляет — ULandscapeWeightPatchTextureInfo* FoundWeightPatch = nullptr;
442   Перебор — for (const TObjectPtr<ULandscapeWeightPatchTextureInfo>& WeightPatch : WeightPatches)
444     Если (IsValid(WeightPatch))
446       Если ((bIsVisibilityLayer && WeightPatch->bEditVisibilityLayer) || (WeightPatch->WeightmapLayerName == RenderParams.TargetLayerGroupLayerNames[TargetLayerIndexInGroup]))
449         Записывает в FoundWeightPatch значение WeightPatch
450         Выходит из ближайшего цикла или switch — break;
455   Если (!FoundWeightPatch)
458     Переходит к следующей итерации — continue;
461   Если (FoundWeightPatch->bReinitializeOnNextRender)
463     Записывает в FoundWeightPatch->bReinitializeOnNextRender значение false
464     Вызывает checkf(!RDGBuilderRecorder.IsRecording(), TEXT("We should be using ERenderFlags::RenderMode_Immediate when reinitializing weight"))
465     Вызывает ReinitializeWeightPatch(FoundWeightPatch, TextureArray->GetResource(), FIntPoint(TextureArray->SizeX, TextureArray->SizeY), TargetLayerIndexInGroup, LandscapeHeightmapToWorld)
468     Записывает в bHasRenderedSomething значение true
470   Иначе
472     Вызывает checkf(RDGBuilderRecorder.IsRecording(), TEXT("We should be using ERenderFlags::RenderMode_Recorded in the typical case"))
473     Вызывает ApplyToWeightmap(&RenderParams, RDGBuilderRecorder, FoundWeightPatch, TextureArray->GetResource(), TargetLayerIndexInGroup, RenderParams.RenderAreaSectionRect.Size(), GetHeightmapToWorld(RenderParams.RenderAreaWorldTransform), bHasRenderedSomething)
482 Возвращает bHasRenderedSomething
```

<a id="sym-173456"></a>

## ULandscapeTexturePatch::BlendLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 485 · function

```
void ULandscapeTexturePatch::BlendLayer(UE::Landscape::EditLayers::FRenderParams & RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

AST · строки 485–507

```
487 Объявляет — using namespace UE::Landscape::EditLayers;
490 Объявляет — FBlendParams BlendParams;
491 Если (RenderParams.MergeRenderContext->IsHeightmapMerge())
493   Записывает в BlendParams.HeightmapBlendParams.BlendMode значение EHeightmapBlendMode::AlphaBlend
495 Иначе
497   Вызывает BlendParams.WeightmapBlendParams.Reserve(RenderParams.TargetLayerGroupLayerNames.Num())
498   Перебор — for (FName TargetLayerName : RenderParams.TargetLayerGroupLayerNames)
501     Объявляет — FWeightmapBlendParams& TargetLayerBlendParams = BlendParams.WeightmapBlendParams.Emplace(TargetLayerName, EWeightmapBlendMode::AlphaBlend);
506 Вызывает RenderParams.MergeRenderContext->GenericBlendLayer(BlendParams, RenderParams, RDGBuilderRecorder)
```

<a id="sym-173457"></a>

## ULandscapeTexturePatch::ApplyToHeightmap

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 509 · function

```
UTextureRenderTarget2D * ULandscapeTexturePatch::ApplyToHeightmap(UE::Landscape::EditLayers::FRenderParams * RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder,UTextureRenderTarget2D * InCombinedResult,const FTransform & LandscapeHeightmapToWorld,bool & bHasRenderedSomething,ERHIAccess OutputAccess)
```

AST · строки 509–626

```
512 Объявляет — using namespace UE::Landscape;
515 Объявляет — UTexture* PatchUObject = nullptr;
516 Выбор ветви — switch (HeightSourceMode)
518   Ветка ELandscapeTexturePatchSourceMode::None
519     Возвращает InCombinedResult
520   Ветка ELandscapeTexturePatchSourceMode::InternalTexture
521     Записывает в PatchUObject значение GetHeightInternalTexture()
522     Выходит из ближайшего цикла или switch — break;
523   Ветка ELandscapeTexturePatchSourceMode::TextureBackedRenderTarget
524     Записывает в PatchUObject значение GetHeightRenderTarget(/*bMarkDirty = */ false)
525     Выходит из ближайшего цикла или switch — break;
526   Ветка ELandscapeTexturePatchSourceMode::TextureAsset
527     Если (IsValid(HeightTextureAsset) && HeightTextureAsset->VirtualTextureStreaming != 0)
529       Вызывает UE_LOGF(LogLandscapePatch, Error, "ULandscapeTexturePatch::ApplyToHeightmap: Invalid texture. Virtual textures are not supported. ")
530       Возвращает InCombinedResult
532     Записывает в PatchUObject значение HeightTextureAsset
533     Выходит из ближайшего цикла или switch — break;
534   Ветка default
535     Вызывает checkNoEntry()
538 Если (!IsValid(PatchUObject))
540   Возвращает InCombinedResult
543 Объявляет — FTextureResource* PatchTextureResource = PatchUObject->GetResource();
544 Если (!PatchTextureResource)
546   Возвращает InCombinedResult
550 Объявляет — FTextureResource* PatchAlphaTextureResource = nullptr;
551 Вызывает LandscapeTexturePatchLocals::GetTexturePatchAlphaResource(HeightAlphaSettings, this, PatchAlphaTextureResource)
555 Объявляет — FApplyLandscapeTextureHeightPatchPSParameters ShaderParamsToCopy;
556 Объявляет — FIntRect DestinationBounds;
557 Вызывает GetHeightShaderParams(LandscapeHeightmapToWorld, FIntPoint(PatchTextureResource->GetSizeX(), PatchTextureResource->GetSizeY()), FIntPoint(InCombinedResult->SizeX, InCombinedResult->SizeY), ShaderParamsToCopy, DestinationBounds)
559 Если (DestinationBounds.Area() <= 0)
562   Возвращает InCombinedResult
565 Объявляет — FTextureResource* OutputResource = InCombinedResult->GetResource();
566 Объявляет — FString OutputResourceName = OutputResource->GetResourceName().ToString();
567 Вызывает check(RenderParams != nullptr)
568 Объявляет — ULandscapeScratchRenderTarget* WriteRT = RenderParams->MergeRenderContext->GetBlendRenderTargetWrite();
571 Если (!bHasRenderedSomething && (RenderParams->NumSuccessfulRenderLayerStepsUntilBlendLayerStep == 0))
573   Вызывает RenderParams->MergeRenderContext->CycleBlendRenderTargets(RDGBuilderRecorder)
574   Записывает в WriteRT значение RenderParams->MergeRenderContext->GetBlendRenderTargetWrite()
575   Вызывает WriteRT->Clear(RDGBuilderRecorder)
576   Вызывает check(WriteRT->GetCurrentState() == ERHIAccess::RTV)
578 Записывает в OutputResource значение WriteRT->GetRenderTarget()->GetResource()
579 Записывает в OutputResourceName значение WriteRT->GetDebugName()
581 Объявляет — auto RDGCommand = [ OutputResource , OutputResourceName , ShaderParamsToCopy , PatchTextureResource , PatchAlphaTextureResource , DestinationBounds](FRDGBuilder& GraphBuilder) { TRACE_CPUPROFILER_EVENT_SCOPE(LandscapeTextureHeightPatch_Render); TRefCountPtr<IPooledRenderTarget> DestinationRenderTarget = CreateRenderTarget(OutputResource->GetTexture2DRHI(), TEXT("LandscapeTextureHeightPatchOutput")); FRDGTextureRef DestinationTexture = GraphBuilder.RegisterExternalTexture(DestinationRenderTarget); FApplyLandscapeTextureHeightPatchPS::FParameters* ShaderParams = GraphBuilder.AllocParameters<FApplyLandscapeTextureHeightPatchPS::FParameters>(); *ShaderParams = ShaderParamsToCopy; TRefCountPtr<IPooledRenderTarget> PatchRenderTarget = CreateRenderTarget(PatchTextureResource->GetTexture2DRHI(), TEXT("LandscapeTextureHeightPatch")); FRDGTextureRef PatchTexture = GraphBuilder.RegisterExternalTexture(PatchRenderTarget); FRDGTextureSRVRef PatchSRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(PatchTexture, 0)); ShaderParams->InHeightPatch = PatchSRV; ShaderParams->InHeightPatchSampler = TStaticSamplerState<SF_Bilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI(); // Heightmap alpha override resource. Pass white system texture when invalid (no transparency) if (PatchAlphaTextureResource != nullptr && PatchAlphaTextureResource->GetTexture2DRHI()) { TRefCountPtr<IPooledRenderTarget> PatchAlphaRenderTarget = CreateRenderTarget(PatchAlphaTextureResource->GetTexture2DRHI(), TEXT("LandscapeAlphaTextureHeightPatch")); FRDGTextureRef PatchAlphaTexture = GraphBuilder.RegisterExternalTexture(PatchAlphaRenderTarget); FRDGTextureSRVRef PatchAlphaSRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(PatchAlphaTexture, 0)); ShaderParams->InHeightPatchAlphaTexture = PatchAlphaSRV; } else { ShaderParams->InHeightPatchAlphaTexture = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(GSystemTextures.GetWhiteDummy(GraphBuilder))); } ShaderParams->RenderTargets[0] = FRenderTargetBinding(DestinationTexture, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0); FApplyLandscapeTextureHeightPatchPS::AddToRenderGraph(RDG_EVENT_NAME("RenderTextureHeightPatch -> %s", *OutputResourceName), GraphBuilder, ShaderParams, DestinationBounds); };
622 Вызывает RDGBuilderRecorder.EnqueueRDGCommand(RDGCommand, { { OutputResource, (OutputAccess == ERHIAccess::None) ? ERHIAccess::RTV : OutputAccess} })
624 Записывает в bHasRenderedSomething значение true
625 Возвращает InCombinedResult
```

<a id="sym-173458"></a>

## ULandscapeTexturePatch::ApplyToHeightmap::__anon699935c70502

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 588 · function

```
ULandscapeTexturePatch::ApplyToHeightmap::__anon699935c70502(FRDGBuilder& GraphBuilder)
```

Лямбда AST · строки 588–620

```
582 Захват лямбды — [ OutputResource , OutputResourceName , ShaderParamsToCopy , PatchTextureResource , PatchAlphaTextureResource , DestinationBounds]
589 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LandscapeTextureHeightPatch_Render)
591 Объявляет — TRefCountPtr<IPooledRenderTarget> DestinationRenderTarget = CreateRenderTarget(OutputResource->GetTexture2DRHI(), TEXT("LandscapeTextureHeightPatchOutput"));
592 Объявляет — FRDGTextureRef DestinationTexture = GraphBuilder.RegisterExternalTexture(DestinationRenderTarget);
594 Объявляет — FApplyLandscapeTextureHeightPatchPS::FParameters* ShaderParams = GraphBuilder.AllocParameters<FApplyLandscapeTextureHeightPatchPS::FParameters>();
596 Записывает в *ShaderParams значение ShaderParamsToCopy
598 Объявляет — TRefCountPtr<IPooledRenderTarget> PatchRenderTarget = CreateRenderTarget(PatchTextureResource->GetTexture2DRHI(), TEXT("LandscapeTextureHeightPatch"));
599 Объявляет — FRDGTextureRef PatchTexture = GraphBuilder.RegisterExternalTexture(PatchRenderTarget);
600 Объявляет — FRDGTextureSRVRef PatchSRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(PatchTexture, 0));
601 Записывает в ShaderParams->InHeightPatch значение PatchSRV
602 Записывает в ShaderParams->InHeightPatchSampler значение TStaticSamplerState<SF_Bilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
605 Если (PatchAlphaTextureResource != nullptr && PatchAlphaTextureResource->GetTexture2DRHI())
607   Объявляет — TRefCountPtr<IPooledRenderTarget> PatchAlphaRenderTarget = CreateRenderTarget(PatchAlphaTextureResource->GetTexture2DRHI(), TEXT("LandscapeAlphaTextureHeightPatch"));
608   Объявляет — FRDGTextureRef PatchAlphaTexture = GraphBuilder.RegisterExternalTexture(PatchAlphaRenderTarget);
609   Объявляет — FRDGTextureSRVRef PatchAlphaSRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(PatchAlphaTexture, 0));
610   Записывает в ShaderParams->InHeightPatchAlphaTexture значение PatchAlphaSRV
612 Иначе
614   Записывает в ShaderParams->InHeightPatchAlphaTexture значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(GSystemTextures.GetWhiteDummy(GraphBuilder)))
617 Записывает в ShaderParams->RenderTargets[0] значение FRenderTargetBinding(DestinationTexture, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0)
619 Вызывает FApplyLandscapeTextureHeightPatchPS::AddToRenderGraph(RDG_EVENT_NAME("RenderTextureHeightPatch -> %s", *OutputResourceName), GraphBuilder, ShaderParams, DestinationBounds)
```

<a id="sym-173459"></a>

## ULandscapeTexturePatch::ApplyToWeightmap

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 628 · function

```
void ULandscapeTexturePatch::ApplyToWeightmap(UE::Landscape::EditLayers::FRenderParams * RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder,ULandscapeWeightPatchTextureInfo * PatchInfo,FTextureResource * InMergedLandscapeTextureResource,int32 LandscapeTextureSliceIndex,const FIntPoint & LandscapeTextureResolution,const FTransform & LandscapeHeightmapToWorld,bool & bHasRenderedSomething,ERHIAccess OutputAccess)
```

AST · строки 628–756

```
632 Объявляет — using namespace UE::Landscape;
634 Если (!PatchInfo)
636   Завершает вызов без значения
639 Объявляет — UTexture* PatchUObject = nullptr;
641 Выбор ветви — switch (PatchInfo->SourceMode)
643   Ветка ELandscapeTexturePatchSourceMode::None
644     Завершает вызов без значения
645   Ветка ELandscapeTexturePatchSourceMode::InternalTexture
646     Записывает в PatchUObject значение GetWeightPatchInternalTexture(PatchInfo)
647     Выходит из ближайшего цикла или switch — break;
648   Ветка ELandscapeTexturePatchSourceMode::TextureBackedRenderTarget
649     Записывает в PatchUObject значение GetWeightPatchRenderTarget(PatchInfo)
650     Выходит из ближайшего цикла или switch — break;
651   Ветка ELandscapeTexturePatchSourceMode::TextureAsset
652     Если (IsValid(PatchInfo->TextureAsset) && PatchInfo->TextureAsset->VirtualTextureStreaming != 0)
654       Вызывает UE_LOGF(LogLandscapePatch, Error, "ULandscapeTexturePatch::ApplyToWeightmap: Invalid texture. Virtual textures are not supported. ")
655       Завершает вызов без значения
657     Записывает в PatchUObject значение PatchInfo->TextureAsset
658     Выходит из ближайшего цикла или switch — break;
659   Ветка default
660     Вызывает checkNoEntry()
663 Если (!IsValid(PatchUObject))
665   Завершает вызов без значения
668 Объявляет — FTextureResource* PatchTextureResource = PatchUObject->GetResource();
669 Если (!PatchTextureResource)
671   Завершает вызов без значения
675 Объявляет — FTextureResource* PatchAlphaTextureResource = nullptr;
676 Объявляет — FLandscapeTexturePatchAlphaSettings& InAlphaSettings = GetWeightPatchAlphaSettings(PatchInfo);
677 Вызывает LandscapeTexturePatchLocals::GetTexturePatchAlphaResource(InAlphaSettings, PatchInfo, PatchAlphaTextureResource)
681 Объявляет — FApplyLandscapeTextureWeightPatchPSParameters ShaderParamsToCopy;
682 Объявляет — FIntRect DestinationBounds;
684 Вызывает GetWeightShaderParams(LandscapeHeightmapToWorld, FIntPoint(PatchTextureResource->GetSizeX(), PatchTextureResource->GetSizeY()), LandscapeTextureResolution, PatchInfo, ShaderParamsToCopy, DestinationBounds)
687 Если (DestinationBounds.Area() <= 0)
690   Завершает вызов без значения
693 Объявляет — FTextureResource* OutputResource = InMergedLandscapeTextureResource;
694 Объявляет — FString OutputResourceName = OutputResource->GetResourceName().ToString();
695 Вызывает check(RenderParams != nullptr)
696 Объявляет — ULandscapeScratchRenderTarget* WriteRT = RenderParams->MergeRenderContext->GetBlendRenderTargetWrite();
699 Если (!bHasRenderedSomething && (RenderParams->NumSuccessfulRenderLayerStepsUntilBlendLayerStep == 0))
701   Вызывает RenderParams->MergeRenderContext->CycleBlendRenderTargets(RDGBuilderRecorder)
702   Записывает в WriteRT значение RenderParams->MergeRenderContext->GetBlendRenderTargetWrite()
703   Вызывает WriteRT->Clear(RDGBuilderRecorder)
704   Вызывает check(WriteRT->GetCurrentState() == ERHIAccess::RTV)
706 Записывает в OutputResource значение WriteRT->GetRenderTarget()->GetResource()
707 Записывает в OutputResourceName значение WriteRT->GetDebugName()
709 Объявляет — auto RDGCommand = [ OutputResource , OutputResourceName , LandscapeTextureSliceIndex , ShaderParamsToCopy , PatchTextureResource , PatchAlphaTextureResource , DestinationBounds](FRDGBuilder& GraphBuilder) { TRACE_CPUPROFILER_EVENT_SCOPE(LandscapeTextureWeightPatch_Render); TRefCountPtr<IPooledRenderTarget> DestinationRenderTarget = CreateRenderTarget(OutputResource->GetTextureRHI(), TEXT("LandscapeTextureWeightPatchOutput")); FRDGTextureRef DestinationTexture = GraphBuilder.RegisterExternalTexture(DestinationRenderTarget); FApplyLandscapeTextureWeightPatchPS::FParameters* ShaderParams = GraphBuilder.AllocParameters<FApplyLandscapeTextureWeightPatchPS::FParameters>(); *ShaderParams = ShaderParamsToCopy; TRefCountPtr<IPooledRenderTarget> PatchRenderTarget = CreateRenderTarget(PatchTextureResource->GetTexture2DRHI(), TEXT("LandscapeTextureWeightPatch")); FRDGTextureRef PatchTexture = GraphBuilder.RegisterExternalTexture(PatchRenderTarget); FRDGTextureSRVRef PatchSRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(PatchTexture, 0)); ShaderParams->InWeightPatch = PatchSRV; ShaderParams->InWeightPatchSampler = TStaticSamplerState<SF_Bilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI(); // Weightmap alpha override resource. Pass white system texture when invalid (no transparency) if (PatchAlphaTextureResource != nullptr && PatchAlphaTextureResource->GetTexture2DRHI()) { TRefCountPtr<IPooledRenderTarget> PatchAlphaRenderTarget = CreateRenderTarget(PatchAlphaTextureResource->GetTexture2DRHI(), TEXT("LandscapeAlphaTextureWeightPatch")); FRDGTextureRef PatchAlphaTexture = GraphBuilder.RegisterExternalTexture(PatchAlphaRenderTarget); FRDGTextureSRVRef PatchAlphaSRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(PatchAlphaTexture, 0)); ShaderParams->InWeightPatchAlphaTexture = PatchAlphaSRV; } else { ShaderParams->InWeightPatchAlphaTexture = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(GSystemTextures.GetWhiteDummy(GraphBuilder))); } ShaderParams->RenderTargets[0] = FRenderTargetBinding(DestinationTexture, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0, LandscapeTextureSliceIndex); FApplyLandscapeTextureWeightPatchPS::AddToRenderGraph(RDG_EVENT_NAME("RenderTextureWeightPatch -> %s", *OutputResourceName), GraphBuilder, ShaderParams, DestinationBounds); };
753 Вызывает RDGBuilderRecorder.EnqueueRDGCommand(RDGCommand, { { InMergedLandscapeTextureResource, (OutputAccess == ERHIAccess::None) ? ERHIAccess::RTV : OutputAccess} })
755 Записывает в bHasRenderedSomething значение true
```

<a id="sym-173460"></a>

## ULandscapeTexturePatch::ApplyToWeightmap::__anon699935c70602

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 717 · function

```
ULandscapeTexturePatch::ApplyToWeightmap::__anon699935c70602(FRDGBuilder& GraphBuilder)
```

Лямбда AST · строки 717–750

```
710 Захват лямбды — [ OutputResource , OutputResourceName , LandscapeTextureSliceIndex , ShaderParamsToCopy , PatchTextureResource , PatchAlphaTextureResource , DestinationBounds]
718 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LandscapeTextureWeightPatch_Render)
720 Объявляет — TRefCountPtr<IPooledRenderTarget> DestinationRenderTarget = CreateRenderTarget(OutputResource->GetTextureRHI(), TEXT("LandscapeTextureWeightPatchOutput"));
721 Объявляет — FRDGTextureRef DestinationTexture = GraphBuilder.RegisterExternalTexture(DestinationRenderTarget);
723 Объявляет — FApplyLandscapeTextureWeightPatchPS::FParameters* ShaderParams = GraphBuilder.AllocParameters<FApplyLandscapeTextureWeightPatchPS::FParameters>();
725 Записывает в *ShaderParams значение ShaderParamsToCopy
727 Объявляет — TRefCountPtr<IPooledRenderTarget> PatchRenderTarget = CreateRenderTarget(PatchTextureResource->GetTexture2DRHI(), TEXT("LandscapeTextureWeightPatch"));
728 Объявляет — FRDGTextureRef PatchTexture = GraphBuilder.RegisterExternalTexture(PatchRenderTarget);
729 Объявляет — FRDGTextureSRVRef PatchSRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(PatchTexture, 0));
730 Записывает в ShaderParams->InWeightPatch значение PatchSRV
731 Записывает в ShaderParams->InWeightPatchSampler значение TStaticSamplerState<SF_Bilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
734 Если (PatchAlphaTextureResource != nullptr && PatchAlphaTextureResource->GetTexture2DRHI())
736   Объявляет — TRefCountPtr<IPooledRenderTarget> PatchAlphaRenderTarget = CreateRenderTarget(PatchAlphaTextureResource->GetTexture2DRHI(), TEXT("LandscapeAlphaTextureWeightPatch"));
737   Объявляет — FRDGTextureRef PatchAlphaTexture = GraphBuilder.RegisterExternalTexture(PatchAlphaRenderTarget);
738   Объявляет — FRDGTextureSRVRef PatchAlphaSRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(PatchAlphaTexture, 0));
739   Записывает в ShaderParams->InWeightPatchAlphaTexture значение PatchAlphaSRV
741 Иначе
743   Записывает в ShaderParams->InWeightPatchAlphaTexture значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::Create(GSystemTextures.GetWhiteDummy(GraphBuilder)))
746 Записывает в ShaderParams->RenderTargets[0] значение FRenderTargetBinding(DestinationTexture, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0, LandscapeTextureSliceIndex)
749 Вызывает FApplyLandscapeTextureWeightPatchPS::AddToRenderGraph(RDG_EVENT_NAME("RenderTextureWeightPatch -> %s", *OutputResourceName), GraphBuilder, ShaderParams, DestinationBounds)
```

<a id="sym-173461"></a>

## ULandscapeTexturePatch::GetCommonShaderParams

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 758 · function

```
void ULandscapeTexturePatch::GetCommonShaderParams(const FTransform & LandscapeHeightmapToWorldIn,const FIntPoint & SourceResolutionIn,const FIntPoint & DestinationResolutionIn,const FLandscapeTexturePatchTextureTransform & SourceTextureTransformIn,const FLandscapeTexturePatchTextureTransform & AlphaTextureTransformIn,FTransform & PatchToWorldOut,FVector2f & PatchWorldDimensionsOut,FMatrix44f & HeightmapToPatchUVOut,FMatrix44f & HeightmapToPatchUVTransformOut,FMatrix44f & HeightmapAlphaToPatchUVTransformOut,FIntRect & DestinationBoundsOut,FVector2f & EdgeUVDeadBorderOut,float & FalloffWorldMarginOut) const
```

AST · строки 758–846

```
764 Объявляет — using namespace LandscapeTexturePatchLocals;
766 Записывает в PatchToWorldOut значение GetPatchToWorldTransform()
768 Объявляет — FVector2D FullPatchDimensions = bUseExternalTextureFix ? GetCoverageWithExtraPixel(FVector2D(SourceResolutionIn), GetUnscaledCoverage()) : GetFullUnscaledWorldSize();
770 Записывает в PatchWorldDimensionsOut значение FVector2f(FullPatchDimensions)
772 Объявляет — FTransform FromPatchUVToPatch(FQuat4d::Identity, FVector3d(-FullPatchDimensions.X / 2, -FullPatchDimensions.Y / 2, 0), FVector3d(FullPatchDimensions.X, FullPatchDimensions.Y, 1));
774 Объявляет — FMatrix44d PatchLocalToUVs = FromPatchUVToPatch.ToInverseMatrixWithScale();
776 Объявляет — FMatrix44d LandscapeToWorld = LandscapeHeightmapToWorldIn.ToMatrixWithScale();
778 Объявляет — FMatrix44d WorldToPatch = PatchToWorldOut.ToInverseMatrixWithScale();
782 Объявляет — FMatrix44d LandscapeToPatchUVTransposed = LandscapeToWorld * WorldToPatch * PatchLocalToUVs;
783 Записывает в HeightmapToPatchUVOut значение static_cast<FMatrix44f>(LandscapeToPatchUVTransposed.GetTransposed())
787 Если (SourceTextureTransformIn.bUseWorldPositionSampling)
790   Объявляет — const FMatrix44d WorldToTextureUV = SourceTextureTransformIn.GetTransformAsMatrix(PatchToWorldOut, PatchWorldDimensionsOut);
791   Объявляет — const FMatrix44d HeightmapToTextureUV = LandscapeToWorld * WorldToTextureUV;
792   Записывает в HeightmapToPatchUVTransformOut значение static_cast<FMatrix44f>(HeightmapToTextureUV.GetTransposed())
794 Иначе
797   Объявляет — const FMatrix44d LandscapeToTransformPatchUV = LandscapeToPatchUVTransposed * SourceTextureTransformIn.GetTransformAsMatrix(PatchToWorldOut, PatchWorldDimensionsOut);
798   Записывает в HeightmapToPatchUVTransformOut значение static_cast<FMatrix44f>(LandscapeToTransformPatchUV.GetTransposed())
802 Если (AlphaTextureTransformIn.bUseWorldPositionSampling)
805   Объявляет — const FMatrix44d WorldToAlphaTextureUV = AlphaTextureTransformIn.GetTransformAsMatrix(PatchToWorldOut, PatchWorldDimensionsOut);
806   Объявляет — const FMatrix44d HeightmapAlphaToTextureUV = LandscapeToWorld * WorldToAlphaTextureUV;
807   Записывает в HeightmapAlphaToPatchUVTransformOut значение static_cast<FMatrix44f>(HeightmapAlphaToTextureUV.GetTransposed())
809 Иначе
812   Объявляет — const FMatrix44d LandscapeToTransformPatchAlphaUV = LandscapeToPatchUVTransposed * AlphaTextureTransformIn.GetTransformAsMatrix(PatchToWorldOut, PatchWorldDimensionsOut);
813   Записывает в HeightmapAlphaToPatchUVTransformOut значение static_cast<FMatrix44f>(LandscapeToTransformPatchAlphaUV.GetTransposed())
818 Объявляет — auto PatchUVToHeightmap2DCoordinates = [&PatchToWorldOut, &FromPatchUVToPatch, &LandscapeHeightmapToWorldIn](const FVector2f& UV) { FVector WorldPosition = PatchToWorldOut.TransformPosition( FromPatchUVToPatch.TransformPosition(FVector(UV.X, UV.Y, 0))); FVector HeightmapCoordinates = LandscapeHeightmapToWorldIn.InverseTransformPosition(WorldPosition); return FVector2d(HeightmapCoordinates.X, HeightmapCoordinates.Y); };
825 Объявляет — FBox2D FloatBounds(ForceInit);
826 Обновляет FloatBounds операцией += с PatchUVToHeightmap2DCoordinates(FVector2f(0, 0))
827 Обновляет FloatBounds операцией += с PatchUVToHeightmap2DCoordinates(FVector2f(0, 1))
828 Обновляет FloatBounds операцией += с PatchUVToHeightmap2DCoordinates(FVector2f(1, 0))
829 Обновляет FloatBounds операцией += с PatchUVToHeightmap2DCoordinates(FVector2f(1, 1))
831 Записывает в DestinationBoundsOut значение FIntRect( FMath::Clamp(FMath::Floor(FloatBounds.Min.X), 0, DestinationResolutionIn.X - 1), FMath::Clamp(FMath::Floor(FloatBounds.Min.Y), 0, DestinationResolutionIn.Y - 1), FMath::Clamp(FMath::CeilToInt(FloatBounds.Max.X) + 1, 0, DestinationResolutionIn.X), FMath::Clamp(FMath::CeilToInt(FloatBounds.Max.Y) + 1, 0, DestinationResolutionIn.Y))
838 Записывает в EdgeUVDeadBorderOut значение FVector2f::Zero()
839 Если (SourceResolutionIn.X * SourceResolutionIn.Y != 0)
841   Записывает в EdgeUVDeadBorderOut значение FVector2f(0.5 / SourceResolutionIn.X, 0.5 / SourceResolutionIn.Y)
844 Объявляет — FVector3d ComponentScale = PatchToWorldOut.GetScale3D();
845 Записывает в FalloffWorldMarginOut значение Falloff / FMath::Min(ComponentScale.X, ComponentScale.Y)
```

<a id="sym-173462"></a>

## ULandscapeTexturePatch::GetCommonShaderParams::__anon699935c70702

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 819 · function

```
ULandscapeTexturePatch::GetCommonShaderParams::__anon699935c70702(const FVector2f& UV)
```

Лямбда AST · строки 819–824

```
818 Захват лямбды — [&PatchToWorldOut, &FromPatchUVToPatch, &LandscapeHeightmapToWorldIn]
820 Объявляет — FVector WorldPosition = PatchToWorldOut.TransformPosition( FromPatchUVToPatch.TransformPosition(FVector(UV.X, UV.Y, 0)));
822 Объявляет — FVector HeightmapCoordinates = LandscapeHeightmapToWorldIn.InverseTransformPosition(WorldPosition);
823 Возвращает FVector2d(HeightmapCoordinates.X, HeightmapCoordinates.Y)
```

<a id="sym-173463"></a>

## ULandscapeTexturePatch::GetHeightShaderParams

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 848 · function

```
void ULandscapeTexturePatch::GetHeightShaderParams(const FTransform & LandscapeHeightmapToWorldIn,const FIntPoint & SourceResolutionIn,const FIntPoint & DestinationResolutionIn,UE::Landscape::FApplyLandscapeTextureHeightPatchPSParameters & ParamsOut,FIntRect & DestinationBoundsOut) const
```

AST · строки 848–921

```
853 Объявляет — using namespace UE::Landscape;
855 Объявляет — FTransform PatchToWorld;
856 Вызывает GetCommonShaderParams(LandscapeHeightmapToWorldIn, SourceResolutionIn, DestinationResolutionIn, HeightTextureUVTransform, HeightAlphaSettings.AlphaTextureUVTransform, PatchToWorld, ParamsOut.InPatchWorldDimensions, ParamsOut.InHeightmapToPatchUV, ParamsOut.InHeightmapToPatchUVTransform, ParamsOut.InHeightmapAlphaToPatchUVTransform, DestinationBoundsOut, ParamsOut.InEdgeUVDeadBorder, ParamsOut.InFalloffWorldMargin)
860 Объявляет — FVector3d ComponentScale = PatchToWorld.GetScale3D();
861 Объявляет — double LandscapeHeightScale = Landscape.IsValid() ? Landscape->GetTransform().GetScale3D().Z : 1;
862 Записывает в LandscapeHeightScale значение LandscapeHeightScale == 0 ? 1 : LandscapeHeightScale
864 Объявляет — bool bNativeEncoding = HeightSourceMode == ELandscapeTexturePatchSourceMode::InternalTexture || HeightEncoding == ELandscapeTextureHeightPatchEncoding::NativePackedHeight;
869 Записывает в ParamsOut.InHeightScale значение bNativeEncoding ? 1 : LANDSCAPE_INV_ZSCALE * HeightEncodingSettings.WorldSpaceEncodingScale / LandscapeHeightScale
871 Если (bApplyComponentZScale)
873   Обновляет ParamsOut.InHeightScale операцией *= с ComponentScale.Z
876 Записывает в ParamsOut.InZeroInEncoding значение bNativeEncoding ? LandscapeDataAccess::MidValue : HeightEncodingSettings.ZeroInEncoding
878 Записывает в ParamsOut.InHeightOffset значение 0
879 Выбор ветви — switch (ZeroHeightMeaning)
881   Ветка ELandscapeTextureHeightPatchZeroHeightMeaning::LandscapeZ
882     Выходит из ближайшего цикла или switch — break;
883   Ветка ELandscapeTextureHeightPatchZeroHeightMeaning::PatchZ
885     Объявляет — FVector3d PatchOriginInHeightmapCoords = LandscapeHeightmapToWorldIn.InverseTransformPosition(PatchToWorld.GetTranslation());
886     Записывает в ParamsOut.InHeightOffset значение PatchOriginInHeightmapCoords.Z - LandscapeDataAccess::MidValue
887     Выходит из ближайшего цикла или switch — break;
889   Ветка ELandscapeTextureHeightPatchZeroHeightMeaning::WorldZero
891     Объявляет — FVector3d WorldOriginInHeightmapCoords = LandscapeHeightmapToWorldIn.InverseTransformPosition(FVector::ZeroVector);
892     Записывает в ParamsOut.InHeightOffset значение WorldOriginInHeightmapCoords.Z - LandscapeDataAccess::MidValue
893     Выходит из ближайшего цикла или switch — break;
895   Ветка default
896     Вызывает checkNoEntry()
899 Записывает в ParamsOut.InBlendMode значение static_cast<uint32>(BlendMode)
902 Операция — using EShaderFlags = FApplyLandscapeTextureHeightPatchPS::EFlags;
903 Объявляет — EShaderFlags Flags = EShaderFlags::None;
905 Обновляет Flags операцией |= с (FalloffMode == ELandscapeTexturePatchFalloffMode::RoundedRectangle) ? EShaderFlags::RectangularFalloff : EShaderFlags::None
908 Обновляет Flags операцией |= с bNativeEncoding ? EShaderFlags::InputIsPackedHeight : EShaderFlags::None
911 Записывает в ParamsOut.InFlags значение static_cast<uint8>(Flags)
912 Вызывает check(!bNativeEncoding || HeightTextureChannel == ELandscapeTexturePatchTextureChannel::None)
913 Записывает в ParamsOut.InTextureChannel значение static_cast<uint8>(HeightTextureChannel)
915 Записывает в ParamsOut.InAlphaMode значение static_cast<uint8>(HeightAlphaSettings.GetAlphaSourceMode())
916 Записывает в ParamsOut.InAlphaTextureChannel значение static_cast<uint8>(HeightAlphaSettings.AlphaTextureChannel)
918 Объявляет — const ULandscapePatchEditLayer* PatchEditLayer = GetBoundEditLayer();
919 Вызывает check(PatchEditLayer != nullptr)
920 Записывает в ParamsOut.InEditLayerHeightmapAlpha значение PatchEditLayer->GetAlphaForTargetType(ELandscapeToolTargetType::Heightmap)
```

<a id="sym-173464"></a>

## ULandscapeTexturePatch::GetWeightShaderParams

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 923 · function

```
void ULandscapeTexturePatch::GetWeightShaderParams(const FTransform & LandscapeHeightmapToWorldIn,const FIntPoint & SourceResolutionIn,const FIntPoint & DestinationResolutionIn,const ULandscapeWeightPatchTextureInfo * WeightPatchInfo,UE::Landscape::FApplyLandscapeTextureWeightPatchPSParameters & ParamsOut,FIntRect & DestinationBoundsOut) const
```

AST · строки 923–957

```
929 Объявляет — using namespace UE::Landscape;
931 Объявляет — FTransform PatchToWorld;
932 Объявляет — const FLandscapeTexturePatchTextureTransform& AlphaTextureTransform = GetWeightPatchAlphaTextureTransform(WeightPatchInfo->WeightmapLayerName);
934 Вызывает GetCommonShaderParams(LandscapeHeightmapToWorldIn, SourceResolutionIn, DestinationResolutionIn, WeightPatchInfo->WeightTextureUVTransform, AlphaTextureTransform, PatchToWorld, ParamsOut.InPatchWorldDimensions, ParamsOut.InWeightmapToPatchUV, ParamsOut.InWeightmapToPatchUVTransform, ParamsOut.InWeightmapAlphaToPatchUVTransform, DestinationBoundsOut, ParamsOut.InEdgeUVDeadBorder, ParamsOut.InFalloffWorldMargin)
939 Записывает в ParamsOut.InBlendMode значение static_cast<uint32>(WeightPatchInfo->bOverrideBlendMode ? WeightPatchInfo->OverrideBlendMode : WeightPatchesBlendMode)
942 Операция — using EShaderFlags = FApplyLandscapeTextureHeightPatchPS::EFlags;
943 Объявляет — EShaderFlags Flags = EShaderFlags::None;
945 Обновляет Flags операцией |= с (FalloffMode == ELandscapeTexturePatchFalloffMode::RoundedRectangle) ? EShaderFlags::RectangularFalloff : EShaderFlags::None
948 Записывает в ParamsOut.InFlags значение static_cast<uint8>(Flags)
949 Записывает в ParamsOut.InTextureChannel значение static_cast<uint8>(WeightPatchInfo->WeightPatchTextureChannel)
951 Записывает в ParamsOut.InAlphaMode значение static_cast<uint8>(GetWeightPatchAlphaSourceMode(WeightPatchInfo->WeightmapLayerName))
952 Записывает в ParamsOut.InAlphaTextureChannel значение static_cast<uint8>(GetWeightPatchAlphaTextureChannel(WeightPatchInfo->WeightmapLayerName))
954 Объявляет — const ULandscapePatchEditLayer* PatchEditLayer = GetBoundEditLayer();
955 Вызывает check(PatchEditLayer != nullptr)
956 Записывает в ParamsOut.InEditLayerWeightmapAlpha значение PatchEditLayer->GetAlphaForTargetType(ELandscapeToolTargetType::Weightmap)
```

<a id="sym-173465"></a>

## ULandscapeTexturePatch::GetHeightConvertToNativeParams

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 971 · function

```
FLandscapeHeightPatchConvertToNativeParams ULandscapeTexturePatch::GetHeightConvertToNativeParams() const
```

AST · строки 971–986

```
975 Объявляет — FLandscapeHeightPatchConvertToNativeParams ConversionParams;
976 Записывает в ConversionParams.ZeroInEncoding значение HeightEncodingSettings.ZeroInEncoding
978 Объявляет — double LandscapeHeightScale = Landscape.IsValid() ? Landscape->GetTransform().GetScale3D().Z : 1;
979 Записывает в LandscapeHeightScale значение LandscapeHeightScale == 0 ? 1 : LandscapeHeightScale
980 Записывает в ConversionParams.HeightScale значение HeightEncodingSettings.WorldSpaceEncodingScale * LANDSCAPE_INV_ZSCALE / LandscapeHeightScale
983 Записывает в ConversionParams.HeightOffset значение 0
985 Возвращает ConversionParams
```

<a id="sym-173466"></a>

## ULandscapeTexturePatch::RequestReinitializeHeight

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 990 · function

```
void ULandscapeTexturePatch::RequestReinitializeHeight()
```

AST · строки 990–1022

```
992 Ветка препроцессора — #if WITH_EDITOR
993   Если (!Super::IsEnabled())
995     Вызывает UE_LOGF(LogLandscapePatch, Warning, "ULandscapeTexturePatch::ReinitializeHeight: Cannot reinitialize while disabled.")
996     Завершает вызов без значения
999   Если (!Landscape.IsValid())
1001     Вызывает UE_LOGF(LogLandscapePatch, Warning, "ULandscapeTexturePatch::ReinitializeHeight: No associated landscape to initialize from.")
1002     Завершает вызов без значения
1005   Если (!GetBoundEditLayer())
1007     Вызывает UE_LOGF(LogLandscapePatch, Warning, "ULandscapeTexturePatch::ReinitializeHeight: Not bound to landscape (via edit layer).")
1008     Завершает вызов без значения
1011   Объявляет — FVector2D DesiredResolution(FMath::Max(1, InitTextureSizeX), FMath::Max(1, InitTextureSizeY));
1012   Если (bBaseResolutionOffLandscape)
1014     Вызывает GetInitResolutionFromLandscape(ResolutionMultiplier, DesiredResolution)
1016   Вызывает SetResolution(DesiredResolution)
1018   Записывает в bReinitializeHeightOnNextRender значение true
1019   Вызывает RequestLandscapeUpdate()
```

<a id="sym-173467"></a>

## ULandscapeTexturePatch::RequestReinitializeWeights

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1024 · function

```
void ULandscapeTexturePatch::RequestReinitializeWeights()
```

AST · строки 1024–1109

```
1026 Ветка препроцессора — #if WITH_EDITOR
1027   Если (!Super::IsEnabled())
1029     Вызывает UE_LOGF(LogLandscapePatch, Warning, "ULandscapeTexturePatch::ReinitializeWeights: Cannot reinitialize while disabled.")
1030     Завершает вызов без значения
1033   Если (!Landscape.IsValid())
1035     Вызывает UE_LOGF(LogLandscapePatch, Warning, "ULandscapeTexturePatch::ReinitializeWeights: No associated landscape to initialize from.")
1036     Завершает вызов без значения
1039   Если (!GetBoundEditLayer())
1041     Вызывает UE_LOGF(LogLandscapePatch, Warning, "ULandscapeTexturePatch::ReinitializeWeights: Not bound to landscape (via edit layer).")
1042     Завершает вызов без значения
1045   Объявляет — FVector2D DesiredResolution(FMath::Max(1, InitTextureSizeX), FMath::Max(1, InitTextureSizeY));
1046   Если (bBaseResolutionOffLandscape)
1048     Вызывает GetInitResolutionFromLandscape(ResolutionMultiplier, DesiredResolution)
1050   Вызывает SetResolution(DesiredResolution)
1052   Объявляет — ULandscapeInfo* Info = Landscape->GetLandscapeInfo();
1053   Если (Info)
1055     Перебор — for (const FLandscapeInfoLayerSettings& InfoLayerSettings : Info->Layers)
1057       Если (!InfoLayerSettings.LayerInfoObj)
1059         Переходит к следующей итерации — continue;
1062       Объявляет — FName WeightmapLayerName = InfoLayerSettings.GetLayerName();
1063       Объявляет — bool bIsVisibilityLayer = UE::Landscape::IsVisibilityLayer(InfoLayerSettings.LayerInfoObj);
1067       Объявляет — TArray<TObjectPtr<ULandscapeWeightPatchTextureInfo>> FoundPatches;
1068       Если (bIsVisibilityLayer)
1070         Записывает в FoundPatches значение WeightPatches.FilterByPredicate([](const TObjectPtr<ULandscapeWeightPatchTextureInfo>& InWeightPatch) { return IsValid(InWeightPatch) && InWeightPatch->bEditVisibilityLayer; })
1075       Иначе
1077         Если (!ensure(WeightmapLayerName != NAME_None))
1079           Переходит к следующей итерации — continue;
1081         Записывает в FoundPatches значение WeightPatches.FilterByPredicate( [&WeightmapLayerName](const TObjectPtr<ULandscapeWeightPatchTextureInfo>& InWeightPatch) { return IsValid(InWeightPatch) && InWeightPatch->WeightmapLayerName == WeightmapLayerName; })
1088       Если (FoundPatches.IsEmpty())
1090         Вызывает CreateWeightPatch(WeightmapLayerName, ELandscapeTexturePatchSourceMode::InternalTexture, ELandscapeTexturePatchAlphaSourceMode::None)
1091         Записывает в WeightPatches.Last()->bReinitializeOnNextRender значение true
1092         Записывает в WeightPatches.Last()->bEditVisibilityLayer значение bIsVisibilityLayer
1094       Иначе
1096         Перебор — for (const TObjectPtr<ULandscapeWeightPatchTextureInfo>& WeightPatch : FoundPatches)
1098           Если (IsValid(WeightPatch))
1100             Записывает в WeightPatch->bReinitializeOnNextRender значение true
1105     Вызывает RequestLandscapeUpdate()
```

<a id="sym-173468"></a>

## ULandscapeTexturePatch::RequestReinitializeWeights::__anon699935c70802

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1071 · function

```
ULandscapeTexturePatch::RequestReinitializeWeights::__anon699935c70802(const TObjectPtr<ULandscapeWeightPatchTextureInfo>& InWeightPatch)
```

Лямбда AST · строки 1071–1073

```
1070 Захват лямбды — []
1072 Возвращает IsValid(InWeightPatch) && InWeightPatch->bEditVisibilityLayer
```

<a id="sym-173469"></a>

## ULandscapeTexturePatch::RequestReinitializeWeights::__anon699935c70902

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1083 · function

```
ULandscapeTexturePatch::RequestReinitializeWeights::__anon699935c70902(const TObjectPtr<ULandscapeWeightPatchTextureInfo>& InWeightPatch)
```

Лямбда AST · строки 1083–1085

```
1082 Захват лямбды — [&WeightmapLayerName]
1084 Возвращает IsValid(InWeightPatch) && InWeightPatch->WeightmapLayerName == WeightmapLayerName
```

<a id="sym-173470"></a>

## ULandscapeTexturePatch::ReinitializeHeight

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1112 · function

```
void ULandscapeTexturePatch::ReinitializeHeight(UTextureRenderTarget2D * InCombinedResult,const FTransform & LandscapeHeightmapToWorld)
```

AST · строки 1112–1251

```
1114 Объявляет — using namespace LandscapeTexturePatchLocals;
1116 Если (HeightSourceMode == ELandscapeTexturePatchSourceMode::TextureAsset)
1118   Вызывает UE_LOGF(LogLandscapePatch, Warning, "ULandscapeTexturePatch: Cannot reinitialize height patch when source mode is an external texture.")
1119   Завершает вызов без значения
1122 Если (HeightSourceMode == ELandscapeTexturePatchSourceMode::None)
1124   Вызывает SetHeightSourceMode(ELandscapeTexturePatchSourceMode::InternalTexture)
1126 Иначе
1126   Если (IsValid(HeightInternalData))
1128     Если (HeightSourceMode == ELandscapeTexturePatchSourceMode::InternalTexture && IsValid(HeightInternalData->GetInternalTexture()))
1130       Вызывает HeightInternalData->GetInternalTexture()->Modify()
1132     Иначе
1132       Если (HeightSourceMode == ELandscapeTexturePatchSourceMode::TextureBackedRenderTarget && IsValid(HeightInternalData->GetRenderTarget()))
1134         Вызывает HeightInternalData->GetRenderTarget()->Modify()
1138 Если (!ensure(IsValid(HeightInternalData)))
1140   Завершает вызов без значения
1143 Вызывает SetHeightAlphaSourceMode(ELandscapeTexturePatchAlphaSourceMode::None)
1144 Вызывает SetBlendMode(ELandscapeTexturePatchBlendMode::AlphaBlend)
1145 Вызывает ResetHeightRenderTargetFormat()
1153 Вызывает UpdateHeightConvertToNativeParamsIfNeeded()
1155 Объявляет — UTextureRenderTarget2D* TemporaryNativeHeightCopy = NewObject<UTextureRenderTarget2D>(this);
1156 Записывает в TemporaryNativeHeightCopy->RenderTargetFormat значение ETextureRenderTargetFormat::RTF_RGBA8
1157 Вызывает TemporaryNativeHeightCopy->InitAutoFormat(ResolutionX, ResolutionY)
1158 Вызывает TemporaryNativeHeightCopy->UpdateResourceImmediate(true)
1163 Объявляет — double OffsetToApply = 0;
1164 Если (ZeroHeightMeaning != ELandscapeTextureHeightPatchZeroHeightMeaning::LandscapeZ)
1166   Объявляет — double ZeroHeight = 0;
1167   Если (ZeroHeightMeaning == ELandscapeTextureHeightPatchZeroHeightMeaning::PatchZ)
1169     Записывает в ZeroHeight значение LandscapeHeightmapToWorld.InverseTransformPosition(GetComponentTransform().GetTranslation()).Z
1171   Иначе
1171     Если (ZeroHeightMeaning == ELandscapeTextureHeightPatchZeroHeightMeaning::WorldZero)
1173       Записывает в ZeroHeight значение LandscapeHeightmapToWorld.InverseTransformPosition(FVector::ZeroVector).Z
1175   Записывает в OffsetToApply значение LandscapeDataAccess::MidValue - ZeroHeight
1178 Объявляет — FMatrix44f PatchToSource = GetPatchToHeightmapUVs(LandscapeHeightmapToWorld, TemporaryNativeHeightCopy->SizeX, TemporaryNativeHeightCopy->SizeY, InCombinedResult->SizeX, InCombinedResult->SizeY);
1181 Вызывает DoReinitializationOverlapCheck(PatchToSource, TemporaryNativeHeightCopy->SizeX, TemporaryNativeHeightCopy->SizeY)
1183 Вызывает ENQUEUE_RENDER_COMMAND(LandscapeTexturePatchReinitializeHeight)( [Source = InCombinedResult->GetResource(), Destination = TemporaryNativeHeightCopy->GetResource(), PatchToSource, OffsetToApply](FRHICommandListImmediate& RHICmdList) { using namespace UE::Landscape; FRDGBuilder GraphBuilder(RHICmdList, RDG_EVENT_NAME("LandscapeTexturePatchReinitializeHeight")); FReinitializeLandscapePatchPS::FParameters* HeightmapResampleParams = GraphBuilder.AllocParameters<FReinitializeLandscapePatchPS::FParameters>(); FRDGTextureRef HeightmapSource = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Source->GetTexture2DRHI(), TEXT("ReinitializationSource"))); FRDGTextureSRVRef SourceSRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(HeightmapSource, 0)); HeightmapResampleParams->InSource = SourceSRV; HeightmapResampleParams->InSourceSampler = TStaticSamplerState<SF_Bilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI(); HeightmapResampleParams->InPatchToSource = PatchToSource; FRDGTextureRef DestinationTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Destination->GetTexture2DRHI(), TEXT("ReinitializationDestination"))); if (OffsetToApply != 0) { FRDGTextureRef TemporaryDestination = GraphBuilder.CreateTexture(DestinationTexture->Desc, TEXT("LandscapeTextureHeightPatchInputCopy")); HeightmapResampleParams->RenderTargets[0] = FRenderTargetBinding(TemporaryDestination, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0); FReinitializeLandscapePatchPS::AddToRenderGraph(GraphBuilder, HeightmapResampleParams, /*bHeightPatch*/ true); FOffsetHeightmapPS::FParameters* OffsetParams = GraphBuilder.AllocParameters<FOffsetHeightmapPS::FParameters>(); FRDGTextureSRVRef InputSRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(TemporaryDestination, 0)); OffsetParams->InHeightmap = InputSRV; OffsetParams->InHeightOffset = OffsetToApply; OffsetParams->RenderTargets[0] = FRenderTargetBinding(DestinationTexture, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0); FOffsetHeightmapPS::AddToRenderGraph(GraphBuilder, OffsetParams); } else { HeightmapResampleParams->RenderTargets[0] = FRenderTargetBinding(DestinationTexture, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0); FReinitializeLandscapePatchPS::AddToRenderGraph(GraphBuilder, HeightmapResampleParams, /*bHeightPatch*/ true); } GraphBuilder.Execute(); })
1228 Объявляет — UTexture2D* InternalTexture = HeightInternalData->GetInternalTexture();
1229 Вызывает InternalTexture->Modify()
1230 Объявляет — FText ErrorMessage;
1231 Если (TemporaryNativeHeightCopy->UpdateTexture(InternalTexture, CTF_Default, /*InAlphaOverride = */nullptr, /*InTextureChangingDelegate =*/ [](UTexture*) {}, &ErrorMessage))
1233   Вызывает check(InternalTexture->Source.GetFormat() == ETextureSourceFormat::TSF_BGRA8)
1234   Вызывает InternalTexture->UpdateResource()
1236 Иначе
1238   Вызывает UE_LOGF(LogLandscapePatch, Error, "Couldn't copy heightmap render target to internal texture: %ls", *ErrorMessage.ToString())
1240 Вызывает InternalTexture->UpdateResource()
1242 Если (IsValid(HeightInternalData->GetRenderTarget()))
1244   Вызывает HeightInternalData->GetRenderTarget()->Modify()
1245   Вызывает HeightInternalData->CopyBackFromInternalTexture()
1250 Вызывает ExecuteOnGameThread(TEXT("DeferredReinitializeHeightPatch"), [this] { RequestLandscapeUpdate(); })
```

<a id="sym-173471"></a>

## ULandscapeTexturePatch::ReinitializeHeight::__anon699935c70a02

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1186 · function

```
ULandscapeTexturePatch::ReinitializeHeight::__anon699935c70a02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1186–1224

```
1184 Захват лямбды — [Source = InCombinedResult->GetResource(), Destination = TemporaryNativeHeightCopy->GetResource(), PatchToSource, OffsetToApply]
1187 Объявляет — using namespace UE::Landscape;
1189 Объявляет — FRDGBuilder GraphBuilder(RHICmdList, RDG_EVENT_NAME("LandscapeTexturePatchReinitializeHeight"));
1191 Объявляет — FReinitializeLandscapePatchPS::FParameters* HeightmapResampleParams = GraphBuilder.AllocParameters<FReinitializeLandscapePatchPS::FParameters>();
1193 Объявляет — FRDGTextureRef HeightmapSource = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Source->GetTexture2DRHI(), TEXT("ReinitializationSource")));
1194 Объявляет — FRDGTextureSRVRef SourceSRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(HeightmapSource, 0));
1195 Записывает в HeightmapResampleParams->InSource значение SourceSRV
1196 Записывает в HeightmapResampleParams->InSourceSampler значение TStaticSamplerState<SF_Bilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
1197 Записывает в HeightmapResampleParams->InPatchToSource значение PatchToSource
1199 Объявляет — FRDGTextureRef DestinationTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Destination->GetTexture2DRHI(), TEXT("ReinitializationDestination")));
1201 Если (OffsetToApply != 0)
1203   Объявляет — FRDGTextureRef TemporaryDestination = GraphBuilder.CreateTexture(DestinationTexture->Desc, TEXT("LandscapeTextureHeightPatchInputCopy"));
1204   Записывает в HeightmapResampleParams->RenderTargets[0] значение FRenderTargetBinding(TemporaryDestination, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0)
1206   Вызывает FReinitializeLandscapePatchPS::AddToRenderGraph(GraphBuilder, HeightmapResampleParams, /*bHeightPatch*/ true)
1208   Объявляет — FOffsetHeightmapPS::FParameters* OffsetParams = GraphBuilder.AllocParameters<FOffsetHeightmapPS::FParameters>();
1210   Объявляет — FRDGTextureSRVRef InputSRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(TemporaryDestination, 0));
1211   Записывает в OffsetParams->InHeightmap значение InputSRV
1212   Записывает в OffsetParams->InHeightOffset значение OffsetToApply
1213   Записывает в OffsetParams->RenderTargets[0] значение FRenderTargetBinding(DestinationTexture, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0)
1215   Вызывает FOffsetHeightmapPS::AddToRenderGraph(GraphBuilder, OffsetParams)
1217 Иначе
1219   Записывает в HeightmapResampleParams->RenderTargets[0] значение FRenderTargetBinding(DestinationTexture, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0)
1220   Вызывает FReinitializeLandscapePatchPS::AddToRenderGraph(GraphBuilder, HeightmapResampleParams, /*bHeightPatch*/ true)
1223 Вызывает GraphBuilder.Execute()
```

<a id="sym-173472"></a>

## ULandscapeTexturePatch::ReinitializeHeight::__anon699935c70b02

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1231 · function

```
ULandscapeTexturePatch::ReinitializeHeight::__anon699935c70b02(UTexture*)
```

Лямбда AST · строки 1231–1231

```
1231 Захват лямбды — []
1231 Пустое тело функции.
```

<a id="sym-173473"></a>

## ULandscapeTexturePatch::ReinitializeHeight::__anon699935c70c02

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1250 · function

```
ULandscapeTexturePatch::ReinitializeHeight::__anon699935c70c02
```

Лямбда AST · строки 1250–1250

```
1250 Захват лямбды — [this]
1250 Вызывает RequestLandscapeUpdate()
```

<a id="sym-173474"></a>

## ULandscapeTexturePatch::ReinitializeWeightPatch

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1253 · function

```
void ULandscapeTexturePatch::ReinitializeWeightPatch(ULandscapeWeightPatchTextureInfo * PatchInfo,FTextureResource * InputResource,FIntPoint ResourceSize,int32 SliceIndex,const FTransform & LandscapeHeightmapToWorld)
```

AST · строки 1253–1358

```
1257 Объявляет — using namespace LandscapeTexturePatchLocals;
1259 Если (!ensure(IsValid(PatchInfo) && InputResource))
1261   Завершает вызов без значения
1264 Если (PatchInfo->SourceMode == ELandscapeTexturePatchSourceMode::TextureAsset)
1266   Объявляет — const FString LayerNameString = PatchInfo->WeightmapLayerName.ToString();
1267   Вызывает UE_LOGF(LogLandscapePatch, Warning, "ULandscapeTexturePatch: Cannot initialize weight layer %ls because source mode is an external texture.", *LayerNameString)
1268   Завершает вызов без значения
1271 Если (PatchInfo->SourceMode == ELandscapeTexturePatchSourceMode::None)
1273   Вызывает PatchInfo->SetSourceMode(ELandscapeTexturePatchSourceMode::InternalTexture)
1275 Иначе
1275   Если (IsValid(PatchInfo->InternalData))
1277     Если (PatchInfo->SourceMode == ELandscapeTexturePatchSourceMode::InternalTexture && IsValid(PatchInfo->InternalData->GetInternalTexture()))
1279       Вызывает PatchInfo->InternalData->GetInternalTexture()->Modify()
1281     Иначе
1281       Если (PatchInfo->SourceMode == ELandscapeTexturePatchSourceMode::TextureBackedRenderTarget && IsValid(PatchInfo->InternalData->GetRenderTarget()))
1283         Вызывает PatchInfo->InternalData->GetRenderTarget()->Modify()
1288 Вызывает WeightPatchesAlphaSettings.SetAlphaSourceMode(ELandscapeTexturePatchAlphaSourceMode::None, this, /*bAlwaysMarkDiry =*/true)
1291 Вызывает PatchInfo->SetWeightPatchAlphaSourceMode(ELandscapeTexturePatchAlphaSourceMode::None, /*bInOverrideAlpha =*/false)
1293 Если (!ensure(PatchInfo->InternalData))
1295   Завершает вызов без значения
1298 Вызывает PatchInfo->InternalData->SetUseAlphaChannel(false)
1299 Если (WeightPatchesBlendMode != ELandscapeTexturePatchBlendMode::AlphaBlend)
1301   Записывает в PatchInfo->bOverrideBlendMode значение true
1302   Записывает в PatchInfo->OverrideBlendMode значение ELandscapeTexturePatchBlendMode::AlphaBlend
1306 Вызывает PatchInfo->InternalData->SetUseInternalTextureOnly(false, false)
1307 Объявляет — UTextureRenderTarget2D* RenderTarget = PatchInfo->InternalData->GetRenderTarget();
1308 Если (!ensure(IsValid(RenderTarget)))
1310   Завершает вызов без значения
1313 Объявляет — FMatrix44f PatchToSource = GetPatchToHeightmapUVs(LandscapeHeightmapToWorld, RenderTarget->SizeX, RenderTarget->SizeY, ResourceSize.X, ResourceSize.Y);
1317 Вызывает DoReinitializationOverlapCheck(PatchToSource, RenderTarget->SizeX, RenderTarget->SizeY)
1319 Вызывает ENQUEUE_RENDER_COMMAND(LandscapeTexturePatchReinitializeWeight)( [InputResource, SliceIndex, Destination = RenderTarget->GetResource(), PatchToSource](FRHICommandListImmediate& RHICmdList) { using namespace UE::Landscape; FRDGBuilder GraphBuilder(RHICmdList, RDG_EVENT_NAME("LandscapeTexturePatchReinitializeWeight")); FReinitializeLandscapePatchPS::FParameters* ShaderParams = GraphBuilder.AllocParameters<FReinitializeLandscapePatchPS::FParameters>(); if (SliceIndex < 0) { FRDGTextureRef SourceTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(InputResource->GetTexture2DRHI(), TEXT("ReinitializationSource"))); ShaderParams->InSource = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(SourceTexture, 0)); } else { FRDGTextureRef SourceTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(InputResource->GetTexture2DArrayRHI(), TEXT("ReinitializationSource"))); FRDGTextureSRVDesc Desc = FRDGTextureSRVDesc::CreateForSlice(SourceTexture, SliceIndex); Desc.MipLevel = 0; Desc.NumMipLevels = 1; ShaderParams->InSource = GraphBuilder.CreateSRV(Desc); } ShaderParams->InSourceSampler = TStaticSamplerState<SF_Bilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI(); ShaderParams->InPatchToSource = PatchToSource; FRDGTextureRef DestinationTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Destination->GetTexture2DRHI(), TEXT("ReinitializationDestination"))); ShaderParams->RenderTargets[0] = FRenderTargetBinding(DestinationTexture, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0); FReinitializeLandscapePatchPS::AddToRenderGraph(GraphBuilder, ShaderParams, /*bHeightPatch*/ false); GraphBuilder.Execute(); })
1353 Вызывает PatchInfo->InternalData->SetUseInternalTextureOnly(PatchInfo->SourceMode == ELandscapeTexturePatchSourceMode::InternalTexture, true)
1357 Вызывает ExecuteOnGameThread(TEXT("DeferredReinitializeWeightPatch"), [this] { RequestLandscapeUpdate(); })
```

<a id="sym-173475"></a>

## ULandscapeTexturePatch::ReinitializeWeightPatch::__anon699935c70d02

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1321 · function

```
ULandscapeTexturePatch::ReinitializeWeightPatch::__anon699935c70d02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1321–1351

```
1320 Захват лямбды — [InputResource, SliceIndex, Destination = RenderTarget->GetResource(), PatchToSource]
1322 Объявляет — using namespace UE::Landscape;
1324 Объявляет — FRDGBuilder GraphBuilder(RHICmdList, RDG_EVENT_NAME("LandscapeTexturePatchReinitializeWeight"));
1326 Объявляет — FReinitializeLandscapePatchPS::FParameters* ShaderParams = GraphBuilder.AllocParameters<FReinitializeLandscapePatchPS::FParameters>();
1328 Если (SliceIndex < 0)
1330   Объявляет — FRDGTextureRef SourceTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(InputResource->GetTexture2DRHI(), TEXT("ReinitializationSource")));
1331   Записывает в ShaderParams->InSource значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(SourceTexture, 0))
1333 Иначе
1335   Объявляет — FRDGTextureRef SourceTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(InputResource->GetTexture2DArrayRHI(), TEXT("ReinitializationSource")));
1336   Объявляет — FRDGTextureSRVDesc Desc = FRDGTextureSRVDesc::CreateForSlice(SourceTexture, SliceIndex);
1337   Записывает в Desc.MipLevel значение 0
1338   Записывает в Desc.NumMipLevels значение 1
1339   Записывает в ShaderParams->InSource значение GraphBuilder.CreateSRV(Desc)
1342 Записывает в ShaderParams->InSourceSampler значение TStaticSamplerState<SF_Bilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
1344 Записывает в ShaderParams->InPatchToSource значение PatchToSource
1346 Объявляет — FRDGTextureRef DestinationTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(Destination->GetTexture2DRHI(), TEXT("ReinitializationDestination")));
1347 Записывает в ShaderParams->RenderTargets[0] значение FRenderTargetBinding(DestinationTexture, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0)
1348 Вызывает FReinitializeLandscapePatchPS::AddToRenderGraph(GraphBuilder, ShaderParams, /*bHeightPatch*/ false)
1350 Вызывает GraphBuilder.Execute()
```

<a id="sym-173476"></a>

## ULandscapeTexturePatch::ReinitializeWeightPatch::__anon699935c70e02

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1357 · function

```
ULandscapeTexturePatch::ReinitializeWeightPatch::__anon699935c70e02
```

Лямбда AST · строки 1357–1357

```
1357 Захват лямбды — [this]
1357 Вызывает RequestLandscapeUpdate()
```

<a id="sym-173477"></a>

## ULandscapeTexturePatch::GetPatchToHeightmapUVs

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1360 · function

```
FMatrix44f ULandscapeTexturePatch::GetPatchToHeightmapUVs(const FTransform & LandscapeHeightmapToWorld,int32 PatchSizeX,int32 PatchSizeY,int32 HeightmapSizeX,int32 HeightmapSizeY) const
```

AST · строки 1360–1381

```
1363 Объявляет — using namespace LandscapeTexturePatchLocals;
1365 Объявляет — FVector2D FullPatchDimensions = bUseExternalTextureFix ? GetCoverageWithExtraPixel(FVector2D(PatchSizeX, PatchSizeY), GetUnscaledCoverage()) : GetFullUnscaledWorldSize();
1368 Объявляет — FTransform PatchPixelToPatchLocal(FQuat4d::Identity, FVector3d(-FullPatchDimensions.X / 2, -FullPatchDimensions.Y / 2, 0), FVector3d(FullPatchDimensions.X / PatchSizeX, FullPatchDimensions.Y / PatchSizeY, 1));
1371 Объявляет — FTransform PatchToWorld = GetPatchToWorldTransform();
1373 Объявляет — FTransform LandscapeUVToWorld = LandscapeHeightmapToWorld;
1374 Вызывает LandscapeUVToWorld.MultiplyScale3D(FVector3d(HeightmapSizeX, HeightmapSizeY, 1))
1378 Объявляет — FMatrix44d PatchToLandscapeUVTransposed = PatchPixelToPatchLocal.ToMatrixWithScale() * PatchToWorld.ToMatrixWithScale() * LandscapeUVToWorld.ToInverseMatrixWithScale();
1380 Возвращает (FMatrix44f)PatchToLandscapeUVTransposed.GetTransposed()
```

<a id="sym-173478"></a>

## ULandscapeTexturePatch::CanAffectHeightmap

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1383 · function

```
bool ULandscapeTexturePatch::CanAffectHeightmap() const
```

AST · строки 1383–1390

```
1385 Возвращает (HeightSourceMode != ELandscapeTexturePatchSourceMode::None // If source mode is texture asset, we need to have an asset to read from && (HeightSourceMode != ELandscapeTexturePatchSourceMode::TextureAsset || HeightTextureAsset)) // If reinitializing, we need to read from the render call || bReinitializeHeightOnNextRender
```

<a id="sym-173479"></a>

## ULandscapeTexturePatch::CanAffectWeightmap

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1392 · function

```
bool ULandscapeTexturePatch::CanAffectWeightmap() const
```

AST · строки 1392–1398

```
1394 Возвращает Algo::AnyOf(WeightPatches, [this](const TObjectPtr<ULandscapeWeightPatchTextureInfo>& InWeightPatch) { return IsValid(InWeightPatch) && WeightPatchCanRender(*InWeightPatch); })
```

<a id="sym-173480"></a>

## ULandscapeTexturePatch::CanAffectWeightmap::__anon699935c70f02

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1395 · function

```
ULandscapeTexturePatch::CanAffectWeightmap::__anon699935c70f02(const TObjectPtr<ULandscapeWeightPatchTextureInfo>& InWeightPatch)
```

Лямбда AST · строки 1395–1397

```
1394 Захват лямбды — [this]
1396 Возвращает IsValid(InWeightPatch) && WeightPatchCanRender(*InWeightPatch)
```

<a id="sym-173481"></a>

## ULandscapeTexturePatch::CanAffectWeightmapLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1400 · function

```
bool ULandscapeTexturePatch::CanAffectWeightmapLayer(const FName & InLayerName) const
```

AST · строки 1400–1407

```
1402 Возвращает Algo::AnyOf(WeightPatches, [InLayerName, this](TObjectPtr<ULandscapeWeightPatchTextureInfo> InWeightPatch) { return IsValid(InWeightPatch) && (InWeightPatch->WeightmapLayerName == InLayerName) && WeightPatchCanRender(*InWeightPatch); })
```

<a id="sym-173482"></a>

## ULandscapeTexturePatch::CanAffectWeightmapLayer::__anon699935c71002

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1403 · function

```
ULandscapeTexturePatch::CanAffectWeightmapLayer::__anon699935c71002(TObjectPtr<ULandscapeWeightPatchTextureInfo> InWeightPatch)
```

Лямбда AST · строки 1403–1406

```
1402 Захват лямбды — [InLayerName, this]
1404 Возвращает IsValid(InWeightPatch) && (InWeightPatch->WeightmapLayerName == InLayerName) && WeightPatchCanRender(*InWeightPatch)
```

<a id="sym-173483"></a>

## ULandscapeTexturePatch::CanAffectVisibilityLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1409 · function

```
bool ULandscapeTexturePatch::CanAffectVisibilityLayer() const
```

AST · строки 1409–1416

```
1411 Возвращает Algo::AnyOf(WeightPatches, [this](const TObjectPtr<ULandscapeWeightPatchTextureInfo>& InWeightPatch) { return IsValid(InWeightPatch) && InWeightPatch->bEditVisibilityLayer && WeightPatchCanRender(*InWeightPatch); })
```

<a id="sym-173484"></a>

## ULandscapeTexturePatch::CanAffectVisibilityLayer::__anon699935c71102

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1412 · function

```
ULandscapeTexturePatch::CanAffectVisibilityLayer::__anon699935c71102(const TObjectPtr<ULandscapeWeightPatchTextureInfo>& InWeightPatch)
```

Лямбда AST · строки 1412–1415

```
1411 Захват лямбды — [this]
1413 Возвращает IsValid(InWeightPatch) && InWeightPatch->bEditVisibilityLayer && WeightPatchCanRender(*InWeightPatch)
```

<a id="sym-173485"></a>

## ULandscapeTexturePatch::WeightPatchCanRender

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1418 · function

```
bool ULandscapeTexturePatch::WeightPatchCanRender(const ULandscapeWeightPatchTextureInfo & InWeightPatch) const
```

AST · строки 1418–1426

```
1420 Возвращает (InWeightPatch.SourceMode != ELandscapeTexturePatchSourceMode::None // If source mode is texture asset, we need to have an asset to read from // It's valid for the weight patch alpha texture to be invalid, a default system texture will be supplied for the alpha && (InWeightPatch.SourceMode != ELandscapeTexturePatchSourceMode::TextureAsset || InWeightPatch.TextureAsset)) // If reinitializing, we need to read from the render call || InWeightPatch.bReinitializeOnNextRender
```

<a id="sym-173486"></a>

## ULandscapeTexturePatch::GetRenderDependencies

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1428 · function

```
void ULandscapeTexturePatch::GetRenderDependencies(TSet<UObject * > & OutDependencies) const
```

AST · строки 1428–1501

```
1430 Вызывает Super::GetRenderDependencies(OutDependencies)
1432 Если (HeightSourceMode == ELandscapeTexturePatchSourceMode::InternalTexture && HeightInternalData && HeightInternalData->GetInternalTexture())
1435   Вызывает OutDependencies.Add(HeightInternalData->GetInternalTexture())
1437 Иначе
1437   Если (HeightSourceMode == ELandscapeTexturePatchSourceMode::TextureAsset && HeightTextureAsset)
1440     Вызывает OutDependencies.Add(HeightTextureAsset)
1444 Если (HeightAlphaSettings.GetAlphaSourceMode() == ELandscapeTexturePatchAlphaSourceMode::TextureAsset)
1446   Вызывает OutDependencies.Add(HeightAlphaSettings.AlphaTextureAsset)
1448 Иначе
1448   Если (HeightAlphaSettings.GetAlphaSourceMode() == ELandscapeTexturePatchAlphaSourceMode::InternalTexture && HeightAlphaSettings.InternalAlphaData && HeightAlphaSettings.InternalAlphaData->GetInternalTexture())
1451     Вызывает OutDependencies.Add(HeightAlphaSettings.InternalAlphaData->GetInternalTexture())
1455 Если (WeightPatchesAlphaSettings.GetAlphaSourceMode() == ELandscapeTexturePatchAlphaSourceMode::TextureAsset)
1457   Вызывает OutDependencies.Add(WeightPatchesAlphaSettings.AlphaTextureAsset)
1459 Иначе
1459   Если (WeightPatchesAlphaSettings.GetAlphaSourceMode() == ELandscapeTexturePatchAlphaSourceMode::InternalTexture)
1461     Если (WeightPatchesAlphaSettings.InternalAlphaData && WeightPatchesAlphaSettings.InternalAlphaData->GetInternalTexture())
1463       Вызывает OutDependencies.Add(WeightPatchesAlphaSettings.InternalAlphaData->GetInternalTexture())
1468 Вызывает Algo::ForEach(WeightPatches, [&OutDependencies, this](const TObjectPtr<ULandscapeWeightPatchTextureInfo>& InWeightPatch) { if (IsValid(InWeightPatch)) { if (InWeightPatch->SourceMode == ELandscapeTexturePatchSourceMode::InternalTexture && InWeightPatch->InternalData && InWeightPatch->InternalData->GetInternalTexture()) { OutDependencies.Add(InWeightPatch->InternalData->GetInternalTexture()); } else if (InWeightPatch->SourceMode == ELandscapeTexturePatchSourceMode::TextureAsset && InWeightPatch->TextureAsset) { OutDependencies.Add(InWeightPatch->TextureAsset); } // If this weight patch overrides the default alpha, add the additional dependencies if (InWeightPatch->bOverrideWeightAlphaSettings) { const FLandscapeTexturePatchAlphaSettings& PatchAlphaSettings = InWeightPatch->WeightPatchAlphaSettings; if (PatchAlphaSettings.GetAlphaSourceMode() == ELandscapeTexturePatchAlphaSourceMode::TextureAsset) { OutDependencies.Add(PatchAlphaSettings.AlphaTextureAsset); } else if (PatchAlphaSettings.GetAlphaSourceMode() == ELandscapeTexturePatchAlphaSourceMode::InternalTexture) { if (PatchAlphaSettings.InternalAlphaData && PatchAlphaSettings.InternalAlphaData->GetInternalTexture()) { OutDependencies.Add(PatchAlphaSettings.InternalAlphaData->GetInternalTexture()); } } } } })
```

<a id="sym-173487"></a>

## ULandscapeTexturePatch::GetRenderDependencies::__anon699935c71202

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1469 · function

```
ULandscapeTexturePatch::GetRenderDependencies::__anon699935c71202(const TObjectPtr<ULandscapeWeightPatchTextureInfo>& InWeightPatch)
```

Лямбда AST · строки 1469–1500

```
1468 Захват лямбды — [&OutDependencies, this]
1470 Если (IsValid(InWeightPatch))
1472   Если (InWeightPatch->SourceMode == ELandscapeTexturePatchSourceMode::InternalTexture && InWeightPatch->InternalData && InWeightPatch->InternalData->GetInternalTexture())
1475     Вызывает OutDependencies.Add(InWeightPatch->InternalData->GetInternalTexture())
1477   Иначе
1477     Если (InWeightPatch->SourceMode == ELandscapeTexturePatchSourceMode::TextureAsset && InWeightPatch->TextureAsset)
1480       Вызывает OutDependencies.Add(InWeightPatch->TextureAsset)
1484   Если (InWeightPatch->bOverrideWeightAlphaSettings)
1486     Объявляет — const FLandscapeTexturePatchAlphaSettings& PatchAlphaSettings = InWeightPatch->WeightPatchAlphaSettings;
1487     Если (PatchAlphaSettings.GetAlphaSourceMode() == ELandscapeTexturePatchAlphaSourceMode::TextureAsset)
1489       Вызывает OutDependencies.Add(PatchAlphaSettings.AlphaTextureAsset)
1491     Иначе
1491       Если (PatchAlphaSettings.GetAlphaSourceMode() == ELandscapeTexturePatchAlphaSourceMode::InternalTexture)
1493         Если (PatchAlphaSettings.InternalAlphaData && PatchAlphaSettings.InternalAlphaData->GetInternalTexture())
1495           Вызывает OutDependencies.Add(PatchAlphaSettings.InternalAlphaData->GetInternalTexture())
```

<a id="sym-173488"></a>

## ULandscapeTexturePatch::GetComponentInstanceData

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1503 · function

```
TStructOnScope<FActorComponentInstanceData> ULandscapeTexturePatch::GetComponentInstanceData() const
```

AST · строки 1503–1575

```
1512 Объявляет — auto SetObjectTransactionalFlag = [](UObject* Object, bool bOn) { if (!Object) { return; } if (bOn) { Object->SetFlags(RF_Transactional); } else { Object->ClearFlags(RF_Transactional); } };
1527 Объявляет — auto MakeTemporarilyNonTransactional = [this, SetObjectTransactionalFlag](bool bInIsTemporarilyNonTransactional) { SetObjectTransactionalFlag(const_cast<ULandscapeTexturePatch*>(this), !bInIsTemporarilyNonTransactional); // ULandscapeTextureBackedRenderTargetBase::SetTemporarilyNonTransactional will internally make all of its sub-objects transactional or non-transactionals as well // as prevent the RF_Transactional flags from inadvertently being set by one of the functions called in the duplication process (e.g. ULandscapeTextureBackedRenderTargetBase::PostLoad) if (IsValid(HeightInternalData)) { HeightInternalData->SetTemporarilyNonTransactional(bInIsTemporarilyNonTransactional); } // Default heightmap alpha if (IsValid(HeightAlphaSettings.InternalAlphaData)) { HeightAlphaSettings.InternalAlphaData->SetTemporarilyNonTransactional(bInIsTemporarilyNonTransactional); } // Default weightmap alpha if (IsValid(WeightPatchesAlphaSettings.InternalAlphaData)) { WeightPatchesAlphaSettings.InternalAlphaData->SetTemporarilyNonTransactional(bInIsTemporarilyNonTransactional); } for (const TObjectPtr<ULandscapeWeightPatchTextureInfo>& WeightPatch : WeightPatches) { if (IsValid(WeightPatch)) { SetObjectTransactionalFlag(WeightPatch, !bInIsTemporarilyNonTransactional); if (IsValid(WeightPatch->InternalData)) { WeightPatch->InternalData->SetTemporarilyNonTransactional(bInIsTemporarilyNonTransactional); } // Override weightmap alpha if (WeightPatch->bOverrideWeightAlphaSettings && IsValid(WeightPatch->WeightPatchAlphaSettings.InternalAlphaData)) { WeightPatch->WeightPatchAlphaSettings.InternalAlphaData->SetTemporarilyNonTransactional(bInIsTemporarilyNonTransactional); } } } };
1570 Вызывает MakeTemporarilyNonTransactional(true)
1571 Объявляет — TStructOnScope<FActorComponentInstanceData> ToReturn = Super::GetComponentInstanceData();
1572 Вызывает MakeTemporarilyNonTransactional(false)
1574 Возвращает ToReturn
```

<a id="sym-173489"></a>

## ULandscapeTexturePatch::GetComponentInstanceData::__anon699935c71302

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1513 · function

```
ULandscapeTexturePatch::GetComponentInstanceData::__anon699935c71302(UObject* Object, bool bOn)
```

Лямбда AST · строки 1513–1526

```
1512 Захват лямбды — []
1514 Если (!Object)
1516   Завершает вызов без значения
1518 Если (bOn)
1520   Вызывает Object->SetFlags(RF_Transactional)
1522 Иначе
1524   Вызывает Object->ClearFlags(RF_Transactional)
```

<a id="sym-173490"></a>

## ULandscapeTexturePatch::GetComponentInstanceData::__anon699935c71402

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1528 · function

```
ULandscapeTexturePatch::GetComponentInstanceData::__anon699935c71402(bool bInIsTemporarilyNonTransactional)
```

Лямбда AST · строки 1528–1568

```
1527 Захват лямбды — [this, SetObjectTransactionalFlag]
1529 Вызывает SetObjectTransactionalFlag(const_cast<ULandscapeTexturePatch*>(this), !bInIsTemporarilyNonTransactional)
1533 Если (IsValid(HeightInternalData))
1535   Вызывает HeightInternalData->SetTemporarilyNonTransactional(bInIsTemporarilyNonTransactional)
1539 Если (IsValid(HeightAlphaSettings.InternalAlphaData))
1541   Вызывает HeightAlphaSettings.InternalAlphaData->SetTemporarilyNonTransactional(bInIsTemporarilyNonTransactional)
1545 Если (IsValid(WeightPatchesAlphaSettings.InternalAlphaData))
1547   Вызывает WeightPatchesAlphaSettings.InternalAlphaData->SetTemporarilyNonTransactional(bInIsTemporarilyNonTransactional)
1550 Перебор — for (const TObjectPtr<ULandscapeWeightPatchTextureInfo>& WeightPatch : WeightPatches)
1552   Если (IsValid(WeightPatch))
1554     Вызывает SetObjectTransactionalFlag(WeightPatch, !bInIsTemporarilyNonTransactional)
1556     Если (IsValid(WeightPatch->InternalData))
1558       Вызывает WeightPatch->InternalData->SetTemporarilyNonTransactional(bInIsTemporarilyNonTransactional)
1562     Если (WeightPatch->bOverrideWeightAlphaSettings && IsValid(WeightPatch->WeightPatchAlphaSettings.InternalAlphaData))
1564       Вызывает WeightPatch->WeightPatchAlphaSettings.InternalAlphaData->SetTemporarilyNonTransactional(bInIsTemporarilyNonTransactional)
```

<a id="sym-173491"></a>

## ULandscapeTexturePatch::CheckForErrors

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1577 · function

```
void ULandscapeTexturePatch::CheckForErrors()
```

AST · строки 1577–1616

```
1579 Объявляет — auto DidPatchUseATextureAsset = [this]() { if (HeightSourceMode == ELandscapeTexturePatchSourceMode::TextureAsset && HeightTextureAsset) { return true; } for (const TObjectPtr<ULandscapeWeightPatchTextureInfo>& WeightPatch : WeightPatches) { if (IsValid(WeightPatch) && WeightPatch->SourceMode == ELandscapeTexturePatchSourceMode::TextureAsset && WeightPatch->TextureAsset) { return true; } } return false; };
1596 Если (!IsTemplate() && GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::LandscapeTexturePatchUsesTextureAssetResolution && DidPatchUseATextureAsset())
1600   Объявляет — FFormatNamedArguments Arguments;
1601   Вызывает Arguments.Add(TEXT("Package"), FText::FromString(*GetNameSafe(GetPackage())))
1602   Вызывает Arguments.Add(TEXT("Actor"), FText::FromString(*GetNameSafe(this)))
1604   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(this)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("PatchAlignmentMightBeAdjusted", "Patch was saved with a texture " "asset when alignment code for texture assets had a minor bug. Verify that difference in landscape is negligible, and " "resave the patch. " "(Package: {Package}, Actor: {Actor})."), Arguments))) ->AddToken(FActionToken::Create(LOCTEXT("MarkDirtyButton", "Mark dirty"), FText(), FOnActionTokenExecuted::CreateWeakLambda(this, [this]() { MarkPackageDirty(); })))
```

<a id="sym-173492"></a>

## ULandscapeTexturePatch::CheckForErrors::__anon699935c71502

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1580 · function

```
ULandscapeTexturePatch::CheckForErrors::__anon699935c71502()
```

Лямбда AST · строки 1580–1594

```
1579 Захват лямбды — [this]
1581 Если (HeightSourceMode == ELandscapeTexturePatchSourceMode::TextureAsset && HeightTextureAsset)
1583   Возвращает true
1585 Перебор — for (const TObjectPtr<ULandscapeWeightPatchTextureInfo>& WeightPatch : WeightPatches)
1587   Если (IsValid(WeightPatch) && WeightPatch->SourceMode == ELandscapeTexturePatchSourceMode::TextureAsset && WeightPatch->TextureAsset)
1590     Возвращает true
1593 Возвращает false
```

<a id="sym-173493"></a>

## ULandscapeTexturePatch::CheckForErrors::__anon699935c71602

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1612 · function

```
ULandscapeTexturePatch::CheckForErrors::__anon699935c71602()
```

Лямбда AST · строки 1612–1614

```
1611 Захват лямбды — [this]
1613 Вызывает MarkPackageDirty()
```

<a id="sym-173494"></a>

## ULandscapeTexturePatch::SnapToLandscape

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1620 · function

```
void ULandscapeTexturePatch::SnapToLandscape()
```

AST · строки 1620–1715

```
1622 Ветка препроцессора — #if WITH_EDITOR
1623   Если (!Landscape.IsValid())
1625     Завершает вызов без значения
1628   Вызывает Modify()
1630   Объявляет — FTransform LandscapeTransform = Landscape->GetTransform();
1631   Объявляет — FTransform PatchTransform = GetComponentTransform();
1633   Объявляет — FQuat LandscapeRotation = LandscapeTransform.GetRotation();
1634   Объявляет — FQuat PatchRotation = PatchTransform.GetRotation();
1637   Объявляет — FQuat PatchRotationRelativeLandscape = LandscapeRotation.Inverse() * PatchRotation;
1640   Объявляет — double RadiansAroundZ = PatchRotationRelativeLandscape.GetTwistAngle(FVector::ZAxisVector);
1643   Объявляет — int32 Num90DegreeRotations = FMath::RoundToDouble(RadiansAroundZ / FMathd::HalfPi);
1644   Объявляет — double NewRadiansAroundZ = Num90DegreeRotations * FMathd::HalfPi;
1647   Объявляет — FQuat NewPatchRotation = FQuat(FVector::ZAxisVector, NewRadiansAroundZ) * LandscapeRotation;
1648   Вызывает SetWorldRotation(NewPatchRotation)
1654   Объявляет — FVector LandscapeScale = Landscape->GetTransform().GetScale3D();
1655   Объявляет — FVector PatchScale = GetComponentTransform().GetScale3D();
1656   Если (LandscapeScale.X == 0 || LandscapeScale.Y == 0)
1658     Вызывает UE_LOGF(LogLandscapePatch, Warning, "ULandscapeTexturePatch::SnapToLandscape: Landscape target " "for patch had a zero scale in one of the dimensions. Skipping aligning position.")
1660     Завершает вызов без значения
1662   Если (PatchScale.X == 0 || PatchScale.Y == 0)
1664     Вызывает UE_LOGF(LogLandscapePatch, Warning, "ULandscapeTexturePatch::SnapToLandscape: Patch " "had a zero scale in one of the dimensions. Skipping aligning position.")
1666     Завершает вызов без значения
1670   Объявляет — double PatchExtentX = PatchScale.X * UnscaledPatchCoverage.X;
1671   Объявляет — double PatchExtentY = PatchScale.Y * UnscaledPatchCoverage.Y;
1672   Если (Num90DegreeRotations % 2)
1675     Вызывает Swap(PatchExtentX, PatchExtentY)
1678   Объявляет — int32 LandscapeQuadsX = FMath::RoundToInt(PatchExtentX / LandscapeScale.X);
1679   Объявляет — int32 LandscapeQuadsY = FMath::RoundToInt(PatchExtentY / LandscapeScale.Y);
1681   Объявляет — double NewPatchExtentX = LandscapeQuadsX * LandscapeScale.X;
1682   Объявляет — double NewPatchExtentY = LandscapeQuadsY * LandscapeScale.Y;
1683   Если (Num90DegreeRotations % 2)
1685     Вызывает Swap(NewPatchExtentX, NewPatchExtentY)
1687   Записывает в UnscaledPatchCoverage значение FVector2D(NewPatchExtentX / PatchScale.X, NewPatchExtentY / PatchScale.Y)
1692   Объявляет — FVector PatchCenterInLandscapeCoordinates = LandscapeTransform.InverseTransformPosition(GetComponentLocation());
1693   Объявляет — double NewPatchCenterX, NewPatchCenterY;
1694   Если (LandscapeQuadsX % 2)
1696     Записывает в NewPatchCenterX значение FMath::RoundToDouble(PatchCenterInLandscapeCoordinates.X + 0.5) - 0.5
1698   Иначе
1700     Записывает в NewPatchCenterX значение FMath::RoundToDouble(PatchCenterInLandscapeCoordinates.X)
1702   Если (LandscapeQuadsY % 2)
1704     Записывает в NewPatchCenterY значение FMath::RoundToDouble(PatchCenterInLandscapeCoordinates.Y + 0.5) - 0.5
1706   Иначе
1708     Записывает в NewPatchCenterY значение FMath::RoundToDouble(PatchCenterInLandscapeCoordinates.Y)
1711   Объявляет — FVector NewCenterInLandscape(NewPatchCenterX, NewPatchCenterY, PatchCenterInLandscapeCoordinates.Z);
1712   Вызывает SetWorldLocation(LandscapeTransform.TransformPosition(NewCenterInLandscape))
1713   Вызывает RequestLandscapeUpdate()
```

<a id="sym-173495"></a>

## ULandscapeTexturePatch::SetResolution

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1717 · function

```
void ULandscapeTexturePatch::SetResolution(FVector2D ResolutionIn)
```

AST · строки 1717–1765

```
1719 Объявляет — int32 DesiredX = FMath::Max(1, ResolutionIn.X);
1720 Объявляет — int32 DesiredY = FMath::Max(1, ResolutionIn.Y);
1722 Если (DesiredX == ResolutionX && DesiredY == ResolutionY)
1724   Завершает вызов без значения
1726 Вызывает Modify()
1728 Записывает в ResolutionX значение DesiredX
1729 Записывает в ResolutionY значение DesiredY
1730 Записывает в InitTextureSizeX значение ResolutionX
1731 Записывает в InitTextureSizeY значение ResolutionY
1733 Объявляет — auto ResizePatch = [DesiredX, DesiredY](ELandscapeTexturePatchSourceMode SourceMode, ULandscapeTextureBackedRenderTargetBase* InternalData) { // Deal with height first if (SourceMode == ELandscapeTexturePatchSourceMode::TextureAsset || SourceMode == ELandscapeTexturePatchSourceMode::None) { return; } else if (ensure(IsValid(InternalData))) { InternalData->SetResolution(DesiredX, DesiredY); } };
1746 Вызывает ResizePatch(HeightSourceMode, HeightInternalData)
1748 Вызывает ResizePatch(LandscapeTexturePatchLocals::AlphaModeToSourceMode(HeightAlphaSettings.GetAlphaSourceMode()), HeightAlphaSettings.InternalAlphaData)
1750 Вызывает ResizePatch(LandscapeTexturePatchLocals::AlphaModeToSourceMode(WeightPatchesAlphaSettings.GetAlphaSourceMode()), WeightPatchesAlphaSettings.InternalAlphaData)
1752 Перебор — for (const TObjectPtr<ULandscapeWeightPatchTextureInfo>& WeightPatch : WeightPatches)
1754   Если (IsValid(WeightPatch))
1756     Вызывает ResizePatch(WeightPatch->SourceMode, WeightPatch->InternalData)
1759     Если (WeightPatch->bOverrideWeightAlphaSettings)
1761       Вызывает ResizePatch(LandscapeTexturePatchLocals::AlphaModeToSourceMode(WeightPatch->WeightPatchAlphaSettings.GetAlphaSourceMode()), WeightPatch->WeightPatchAlphaSettings.InternalAlphaData)
```

<a id="sym-173496"></a>

## ULandscapeTexturePatch::SetResolution::__anon699935c71702

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1734 · function

```
ULandscapeTexturePatch::SetResolution::__anon699935c71702(ELandscapeTexturePatchSourceMode SourceMode, ULandscapeTextureBackedRenderTargetBase* InternalData)
```

Лямбда AST · строки 1734–1744

```
1733 Захват лямбды — [DesiredX, DesiredY]
1736 Если (SourceMode == ELandscapeTexturePatchSourceMode::TextureAsset || SourceMode == ELandscapeTexturePatchSourceMode::None)
1738   Завершает вызов без значения
1740 Иначе
1740   Если (ensure(IsValid(InternalData)))
1742     Вызывает InternalData->SetResolution(DesiredX, DesiredY)
```

<a id="sym-173497"></a>

## ULandscapeTexturePatch::GetFullUnscaledWorldSize

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1767 · function

```
FVector2D ULandscapeTexturePatch::GetFullUnscaledWorldSize() const
```

AST · строки 1767–1772

```
1769 Объявляет — using namespace LandscapeTexturePatchLocals;
1771 Возвращает GetCoverageWithExtraPixel(GetResolution(), UnscaledPatchCoverage)
```

<a id="sym-173498"></a>

## ULandscapeTexturePatch::GetPatchToWorldTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1774 · function

```
FTransform ULandscapeTexturePatch::GetPatchToWorldTransform() const
```

AST · строки 1774–1786

```
1776 Объявляет — FTransform PatchToWorld = GetComponentTransform();
1778 Если (Landscape.IsValid())
1780   Объявляет — FRotator3d PatchRotator = PatchToWorld.GetRotation().Rotator();
1781   Объявляет — FRotator3d LandscapeRotator = Landscape->GetTransform().GetRotation().Rotator();
1782   Вызывает PatchToWorld.SetRotation(FRotator3d(LandscapeRotator.Pitch, PatchRotator.Yaw, LandscapeRotator.Roll).Quaternion())
1785 Возвращает PatchToWorld
```

<a id="sym-173499"></a>

## ULandscapeTexturePatch::GetInitResolutionFromLandscape

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1788 · function

```
bool ULandscapeTexturePatch::GetInitResolutionFromLandscape(float ResolutionMultiplierIn,FVector2D & ResolutionOut) const
```

AST · строки 1788–1818

```
1790 Если (!Landscape.IsValid())
1792   Возвращает false
1795 Записывает в ResolutionOut значение FVector2D::One()
1797 Объявляет — FVector LandscapeScale = Landscape->GetTransform().GetScale3D();
1799 Объявляет — double LandscapeQuadSize = FMath::Max(FMath::Abs(LandscapeScale.X), FMath::Abs(LandscapeScale.Y));
1801 Если (LandscapeQuadSize > 0)
1803   Объявляет — double PatchQuadSize = LandscapeQuadSize;
1804   Обновляет PatchQuadSize операцией /= с (ResolutionMultiplierIn > 0 ? ResolutionMultiplierIn : 1)
1806   Объявляет — FVector PatchScale = GetComponentTransform().GetScale3D();
1807   Объявляет — double NumQuadsX = FMath::Abs(UnscaledPatchCoverage.X * PatchScale.X / PatchQuadSize);
1808   Объявляет — double NumQuadsY = FMath::Abs(UnscaledPatchCoverage.Y * PatchScale.Y / PatchQuadSize);
1810   Записывает в ResolutionOut значение FVector2D( FMath::Max(1, FMath::CeilToInt(NumQuadsX) + 1), FMath::Max(1, FMath::CeilToInt(NumQuadsY) + 1) )
1815   Возвращает true
1817 Возвращает false
```

<a id="sym-173500"></a>

## ULandscapeTexturePatch::PostLoad

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1821 · function

```
void ULandscapeTexturePatch::PostLoad()
```

AST с фрагментами · строки 1821–1860

```
1823 Вызывает Super::PostLoad()
1826 Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::LandscapeTexturePatchAlphaOverride)
1829   Записывает в WeightPatchesBlendMode значение BlendMode
1832   Если (HeightSourceMode == ELandscapeTexturePatchSourceMode::InternalTexture || HeightEncoding == ELandscapeTextureHeightPatchEncoding::NativePackedHeight)
1834     Записывает в HeightTextureChannel значение ELandscapeTexturePatchTextureChannel::None
1837   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1844   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-173501"></a>

## ULandscapeTexturePatch::PostEditChangeProperty

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1862 · function

```
void ULandscapeTexturePatch::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1862–1924

```
1864 Объявляет — using namespace LandscapeTexturePatchLocals;
1866 Если (PropertyChangedEvent.Property)
1868   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeTexturePatch, DetailPanelHeightSourceMode))
1872     Если ((DetailPanelHeightSourceMode == ELandscapeTexturePatchSourceMode::TextureBackedRenderTarget // This also affects an internal texture if we're copying from a texture asset, because we copy through render target
					|| DetailPanelHeightSourceMode == ELandscapeTexturePatchSourceMode::InternalTexture)
				// However we don't want to touch the format if we started with a render target source mode, because that would clear // the render target before we can copy it to an internal texture (if that's what we're switching to). && HeightSourceMode != ELandscapeTexturePatchSourceMode::TextureBackedRenderTarget)
1879       Вызывает ResetHeightRenderTargetFormat()
1881     Вызывает SetHeightSourceMode(DetailPanelHeightSourceMode)
1883   Иначе
1883     Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeTexturePatch, HeightEncoding))
1885       Вызывает ResetHeightEncodingMode(HeightEncoding)
1887     Иначе
1887       Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeTexturePatch, WeightPatches))
1893         Перебор — for (TObjectPtr<ULandscapeWeightPatchTextureInfo>& WeightPatch : WeightPatches)
1895           Если (IsValid(WeightPatch))
1897             Вызывает WeightPatch->SetSourceMode(WeightPatch->DetailPanelSourceMode)
1901       Иначе
1901         Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeTexturePatch, WeightPatchesAlphaSettings))
1904           Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FLandscapeTexturePatchAlphaSettings, DetailPanelAlphaSourceMode))
1906             Вызывает SetWeightPatchAlphaSourceMode(FName(), WeightPatchesAlphaSettings.DetailPanelAlphaSourceMode)
1909         Иначе
1909           Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeTexturePatch, HeightAlphaSettings))
1911             Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FLandscapeTexturePatchAlphaSettings, DetailPanelAlphaSourceMode))
1913               Вызывает SetHeightAlphaSourceMode(HeightAlphaSettings.DetailPanelAlphaSourceMode)
1916           Иначе
1916             Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FLandscapeTexturePatchEncodingSettings, ZeroInEncoding) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FLandscapeTexturePatchEncodingSettings, WorldSpaceEncodingScale))
1919               Вызывает UpdateHeightConvertToNativeParamsIfNeeded()
1923 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-173502"></a>

## ULandscapeWeightPatchTextureInfo::PostEditChangeProperty

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1926 · function

```
void ULandscapeWeightPatchTextureInfo::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1926–1940

```
1928 Объявляет — using namespace LandscapeTexturePatchLocals;
1930 Если (PropertyChangedEvent.Property)
1932   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeWeightPatchTextureInfo, DetailPanelSourceMode) && DetailPanelSourceMode != SourceMode)
1935     Вызывает SetSourceMode(DetailPanelSourceMode)
1939 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-173503"></a>

## ULandscapeWeightPatchTextureInfo::PostEditChangeChainProperty

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1942 · function

```
void ULandscapeWeightPatchTextureInfo::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 1942–1969

```
1944 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
1946 Объявляет — FProperty* Property = PropertyChangedEvent.Property;
1947 Объявляет — FProperty* MemberProperty = PropertyChangedEvent.PropertyChain.GetActiveMemberNode() ? PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue() : nullptr;
1949 Если (Property && MemberProperty)
1952   Если (MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(ULandscapeWeightPatchTextureInfo, WeightPatchAlphaSettings))
1954     Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(FLandscapeTexturePatchAlphaSettings, DetailPanelAlphaSourceMode))
1956       Вызывает SetWeightPatchAlphaSourceMode(WeightPatchAlphaSettings.DetailPanelAlphaSourceMode, bOverrideWeightAlphaSettings)
1958     Иначе
1962       Если (!bOverrideWeightAlphaSettings)
1964         Вызывает SetWeightPatchAlphaSourceMode(ELandscapeTexturePatchAlphaSourceMode::None, /*bInOverrideAlpha =*/false)
```

<a id="sym-173504"></a>

## ULandscapeWeightPatchTextureInfo::PreDuplicate

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1971 · function

```
void ULandscapeWeightPatchTextureInfo::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

AST · строки 1971–1992

```
1977 Вызывает Super::PreDuplicate(DupParams)
1979 Если (SourceMode == ELandscapeTexturePatchSourceMode::TextureBackedRenderTarget && InternalData)
1981   Вызывает InternalData->CopyToInternalTexture()
1985 Если (bOverrideWeightAlphaSettings)
1987   Если (WeightPatchAlphaSettings.GetAlphaSourceMode() == ELandscapeTexturePatchAlphaSourceMode::TextureBackedRenderTarget && WeightPatchAlphaSettings.InternalAlphaData)
1989     Вызывает WeightPatchAlphaSettings.InternalAlphaData->CopyToInternalTexture()
```

<a id="sym-173505"></a>

## ULandscapeTexturePatch::Serialize

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 1995 · function

```
void ULandscapeTexturePatch::Serialize(FArchive & Ar)
```

AST · строки 1995–1999

```
1997 Вызывает Super::Serialize(Ar)
1998 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
```

<a id="sym-173506"></a>

## ULandscapeWeightPatchTextureInfo::SetSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2001 · function

```
void ULandscapeWeightPatchTextureInfo::SetSourceMode(ELandscapeTexturePatchSourceMode NewMode)
```

AST · строки 2001–2025

```
2003 Ветка препроцессора — #if WITH_EDITOR
2005   Если (SourceMode == NewMode)
2007     Завершает вызов без значения
2009   Вызывает Modify()
2011   Если (!IsTemplate())
2013     Вызывает TransitionSourceModeInternal(SourceMode, NewMode)
2017   Иначе
2017     Если (SourceMode != ELandscapeTexturePatchSourceMode::TextureAsset)
2019       Записывает в TextureAsset значение nullptr
2022   Записывает в SourceMode значение NewMode
2023   Записывает в DetailPanelSourceMode значение NewMode
```

<a id="sym-173507"></a>

## ULandscapeWeightPatchTextureInfo::SetWeightPatchAlphaSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2027 · function

```
void ULandscapeWeightPatchTextureInfo::SetWeightPatchAlphaSourceMode(ELandscapeTexturePatchAlphaSourceMode InSourceMode,bool bInOverrideAlpha,bool bAlwaysMarkDirty)
```

AST · строки 2027–2055

```
2029 Ветка препроцессора — #if WITH_EDITOR
2031   Если (bOverrideWeightAlphaSettings == bInOverrideAlpha && WeightPatchAlphaSettings.GetAlphaSourceMode() == InSourceMode)
2033     Завершает вызов без значения
2036   Вызывает Modify(bAlwaysMarkDirty)
2037   Записывает в bOverrideWeightAlphaSettings значение bInOverrideAlpha
2040   Если (bOverrideWeightAlphaSettings)
2042     Вызывает WeightPatchAlphaSettings.SetAlphaSourceMode(InSourceMode, this)
2044   Иначе
2046     Вызывает WeightPatchAlphaSettings.SetAlphaSourceMode(ELandscapeTexturePatchAlphaSourceMode::None, this)
2050   Если (InternalData)
2052     Вызывает InternalData->SetUseAlphaChannel(InSourceMode == ELandscapeTexturePatchAlphaSourceMode::SourceTextureChannel)
```

<a id="sym-173508"></a>

## ULandscapeWeightPatchTextureInfo::SetWeightPatchTextureChannel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2057 · function

```
void ULandscapeWeightPatchTextureInfo::SetWeightPatchTextureChannel(ELandscapeTexturePatchTextureChannel InTextureChannel,bool bAlwaysMarkDirty)
```

AST · строки 2057–2068

```
2059 Ветка препроцессора — #if WITH_EDITOR
2060   Если (WeightPatchTextureChannel == InTextureChannel)
2062     Завершает вызов без значения
2064   Вызывает Modify(bAlwaysMarkDirty)
2066   Записывает в WeightPatchTextureChannel значение InTextureChannel
```

<a id="sym-173509"></a>

## ULandscapeWeightPatchTextureInfo::SetWeightPatchAlphaTextureChannel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2070 · function

```
void ULandscapeWeightPatchTextureInfo::SetWeightPatchAlphaTextureChannel(ELandscapeTexturePatchTextureChannel InTextureChannel,bool bAlwaysMarkDirty)
```

AST · строки 2070–2081

```
2072 Ветка препроцессора — #if WITH_EDITOR
2073   Если (WeightPatchAlphaSettings.AlphaTextureChannel == InTextureChannel)
2075     Завершает вызов без значения
2077   Вызывает Modify(bAlwaysMarkDirty)
2079   Записывает в WeightPatchAlphaSettings.AlphaTextureChannel значение InTextureChannel
```

<a id="sym-173510"></a>

## ULandscapeWeightPatchTextureInfo::SetWeightPatchTextureTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2083 · function

```
void ULandscapeWeightPatchTextureInfo::SetWeightPatchTextureTransform(const FLandscapeTexturePatchTextureTransform & InTextureTransform,bool bAlwaysMarkDirty)
```

AST · строки 2083–2094

```
2085 Ветка препроцессора — #if WITH_EDITOR
2086   Если (WeightTextureUVTransform == InTextureTransform)
2088     Завершает вызов без значения
2090   Вызывает Modify(bAlwaysMarkDirty)
2092   Записывает в WeightTextureUVTransform значение InTextureTransform
```

<a id="sym-173511"></a>

## ULandscapeWeightPatchTextureInfo::SetWeightPatchAlphaTextureTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2096 · function

```
void ULandscapeWeightPatchTextureInfo::SetWeightPatchAlphaTextureTransform(const FLandscapeTexturePatchTextureTransform & InTextureTransform,bool bAlwaysMarkDirty)
```

AST · строки 2096–2107

```
2098 Ветка препроцессора — #if WITH_EDITOR
2099   Если (WeightPatchAlphaSettings.AlphaTextureUVTransform == InTextureTransform)
2101     Завершает вызов без значения
2103   Вызывает Modify(bAlwaysMarkDirty)
2105   Записывает в WeightPatchAlphaSettings.AlphaTextureUVTransform значение InTextureTransform
```

<a id="sym-173512"></a>

## ULandscapeWeightPatchTextureInfo::TransitionSourceModeInternal

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2110 · function

```
void ULandscapeWeightPatchTextureInfo::TransitionSourceModeInternal(ELandscapeTexturePatchSourceMode OldMode,ELandscapeTexturePatchSourceMode NewMode)
```

AST · строки 2110–2132

```
2112 Объявляет — using namespace LandscapeTexturePatchLocals;
2114 Объявляет — FVector2D Resolution(1, 1);
2115 Если (ULandscapeTexturePatch* OwningPatch = Cast<ULandscapeTexturePatch>(GetOuter()))
2117   Записывает в Resolution значение OwningPatch->GetResolution()
2120 Вызывает TransitionSourceMode<ULandscapeWeightTextureBackedRenderTarget>(SourceMode, NewMode, TextureAsset, InternalData, WeightPatchTextureChannel, [&Resolution, this]() { ULandscapeWeightTextureBackedRenderTarget* InternalDataToReturn = NewObject<ULandscapeWeightTextureBackedRenderTarget>(this); // Only set the transactional flag on that new sub-object if we are (it can happen that we are made temporarily non-transactional in which case, we don't want // one of its sub-objects to become transactional) : if (GetFlags() & RF_Transactional) { InternalDataToReturn->SetFlags(RF_Transactional); } InternalDataToReturn->SetResolution(Resolution.X, Resolution.Y); return InternalDataToReturn; })
```

<a id="sym-173513"></a>

## ULandscapeWeightPatchTextureInfo::TransitionSourceModeInternal::__anon699935c71802

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2121 · function

```
ULandscapeWeightPatchTextureInfo::TransitionSourceModeInternal::__anon699935c71802()
```

Лямбда AST · строки 2121–2131

```
2120 Захват лямбды — [&Resolution, this]
2122 Объявляет — ULandscapeWeightTextureBackedRenderTarget* InternalDataToReturn = NewObject<ULandscapeWeightTextureBackedRenderTarget>(this);
2125 Если (GetFlags() & RF_Transactional)
2127   Вызывает InternalDataToReturn->SetFlags(RF_Transactional)
2129 Вызывает InternalDataToReturn->SetResolution(Resolution.X, Resolution.Y)
2130 Возвращает InternalDataToReturn
```

<a id="sym-173514"></a>

## ULandscapeTexturePatch::SetHeightSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2135 · function

```
void ULandscapeTexturePatch::SetHeightSourceMode(ELandscapeTexturePatchSourceMode NewMode)
```

AST · строки 2135–2160

```
2137 Ветка препроцессора — #if WITH_EDITOR
2138   Объявляет — using namespace LandscapeTexturePatchLocals;
2140   Если (HeightSourceMode == NewMode)
2142     Завершает вызов без значения
2144   Вызывает Modify()
2146   Если (!IsTemplate())
2148     Вызывает TransitionHeightSourceModeInternal(HeightSourceMode, NewMode)
2152   Иначе
2152     Если (HeightSourceMode != ELandscapeTexturePatchSourceMode::TextureAsset)
2154       Записывает в HeightTextureAsset значение nullptr
2157   Записывает в HeightSourceMode значение NewMode
2158   Записывает в DetailPanelHeightSourceMode значение NewMode
```

<a id="sym-173515"></a>

## ULandscapeTexturePatch::SetHeightTextureTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2162 · function

```
void ULandscapeTexturePatch::SetHeightTextureTransform(const FLandscapeTexturePatchTextureTransform & InTextureTransform,bool bAlwaysMarkDirty)
```

AST · строки 2162–2173

```
2164 Ветка препроцессора — #if WITH_EDITOR
2165   Если (HeightTextureUVTransform == InTextureTransform)
2167     Завершает вызов без значения
2169   Вызывает Modify(bAlwaysMarkDirty)
2171   Записывает в HeightTextureUVTransform значение InTextureTransform
```

<a id="sym-173516"></a>

## ULandscapeTexturePatch::SetHeightTextureChannel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2175 · function

```
void ULandscapeTexturePatch::SetHeightTextureChannel(ELandscapeTexturePatchTextureChannel InTextureChannel,bool bAlwaysMarkDirty)
```

AST · строки 2175–2194

```
2177 Ветка препроцессора — #if WITH_EDITOR
2178   Если (HeightTextureChannel == InTextureChannel)
2180     Завершает вызов без значения
2184   Если (HeightSourceMode == ELandscapeTexturePatchSourceMode::InternalTexture || HeightEncoding == ELandscapeTextureHeightPatchEncoding::NativePackedHeight)
2186     Вызывает Modify(bAlwaysMarkDirty)
2187     Записывает в HeightTextureChannel значение ELandscapeTexturePatchTextureChannel::None
2188     Завершает вызов без значения
2191   Вызывает Modify(bAlwaysMarkDirty)
2192   Записывает в HeightTextureChannel значение InTextureChannel
```

<a id="sym-173517"></a>

## ULandscapeTexturePatch::SetHeightAlphaSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2196 · function

```
void ULandscapeTexturePatch::SetHeightAlphaSourceMode(ELandscapeTexturePatchAlphaSourceMode InNewMode,bool bAlwaysMarkDirty)
```

AST · строки 2196–2201

```
2198 Ветка препроцессора — #if WITH_EDITOR
2199   Вызывает HeightAlphaSettings.SetAlphaSourceMode(InNewMode, this, bAlwaysMarkDirty)
```

<a id="sym-173518"></a>

## ULandscapeTexturePatch::SetHeightAlphaTextureTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2203 · function

```
void ULandscapeTexturePatch::SetHeightAlphaTextureTransform(const FLandscapeTexturePatchTextureTransform & InTextureTransform,bool bAlwaysMarkDirty)
```

AST · строки 2203–2214

```
2205 Ветка препроцессора — #if WITH_EDITOR
2206   Если (HeightAlphaSettings.AlphaTextureUVTransform == InTextureTransform)
2208     Завершает вызов без значения
2210   Вызывает Modify(bAlwaysMarkDirty)
2212   Записывает в HeightAlphaSettings.AlphaTextureUVTransform значение InTextureTransform
```

<a id="sym-173519"></a>

## ULandscapeTexturePatch::SetHeightAlphaTextureChannel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2216 · function

```
void ULandscapeTexturePatch::SetHeightAlphaTextureChannel(ELandscapeTexturePatchTextureChannel InTextureChannel,bool bAlwaysMarkDirty)
```

AST · строки 2216–2227

```
2218 Ветка препроцессора — #if WITH_EDITOR
2219   Если (HeightAlphaSettings.AlphaTextureChannel == InTextureChannel)
2221     Завершает вызов без значения
2223   Вызывает Modify(bAlwaysMarkDirty)
2225   Записывает в HeightAlphaSettings.AlphaTextureChannel значение InTextureChannel
```

<a id="sym-173520"></a>

## ULandscapeTexturePatch::TransitionHeightSourceModeInternal

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2230 · function

```
void ULandscapeTexturePatch::TransitionHeightSourceModeInternal(ELandscapeTexturePatchSourceMode OldMode,ELandscapeTexturePatchSourceMode NewMode)
```

AST · строки 2230–2255

```
2232 Объявляет — using namespace LandscapeTexturePatchLocals;
2234 Вызывает TransitionSourceMode<ULandscapeHeightTextureBackedRenderTarget>(HeightSourceMode, NewMode, HeightTextureAsset, HeightInternalData, HeightTextureChannel, [this]() { ULandscapeHeightTextureBackedRenderTarget* InternalDataToReturn = NewObject<ULandscapeHeightTextureBackedRenderTarget>(this); // Only set the transactional flag on that new sub-object if we are (it can happen that we are made temporarily non-transactional in which case, we don't want // one of its sub-objects to become transactional) : if (GetFlags() & RF_Transactional) { InternalDataToReturn->SetFlags(RF_Transactional); } InternalDataToReturn->SetResolution(ResolutionX, ResolutionY); InternalDataToReturn->SetFormat(HeightRenderTargetFormat); InternalDataToReturn->ConversionParams = GetHeightConvertToNativeParams(); return InternalDataToReturn; })
2251 Если (NewMode == ELandscapeTexturePatchSourceMode::InternalTexture || HeightEncoding == ELandscapeTextureHeightPatchEncoding::NativePackedHeight)
2253   Записывает в HeightTextureChannel значение ELandscapeTexturePatchTextureChannel::None
```

<a id="sym-173521"></a>

## ULandscapeTexturePatch::TransitionHeightSourceModeInternal::__anon699935c71902

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2235 · function

```
ULandscapeTexturePatch::TransitionHeightSourceModeInternal::__anon699935c71902()
```

Лямбда AST · строки 2235–2248

```
2234 Захват лямбды — [this]
2236 Объявляет — ULandscapeHeightTextureBackedRenderTarget* InternalDataToReturn = NewObject<ULandscapeHeightTextureBackedRenderTarget>(this);
2239 Если (GetFlags() & RF_Transactional)
2241   Вызывает InternalDataToReturn->SetFlags(RF_Transactional)
2243 Вызывает InternalDataToReturn->SetResolution(ResolutionX, ResolutionY)
2244 Вызывает InternalDataToReturn->SetFormat(HeightRenderTargetFormat)
2245 Записывает в InternalDataToReturn->ConversionParams значение GetHeightConvertToNativeParams()
2247 Возвращает InternalDataToReturn
```

<a id="sym-173522"></a>

## ULandscapeTexturePatch::GetHeightAlphaRenderTarget

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2258 · function

```
UTextureRenderTarget2D * ULandscapeTexturePatch::GetHeightAlphaRenderTarget(bool bMarkDirty)
```

AST · строки 2258–2275

```
2260 Ветка препроцессора — #if WITH_EDITOR
2261   Если (IsTemplate())
2263     Возвращает nullptr
2266   Если (bMarkDirty)
2268     Вызывает MarkPackageDirty()
2271   Возвращает HeightAlphaSettings.GetAlphaRenderTarget(this, bMarkDirty)
2272   Ветка препроцессора — #else
2273     Возвращает nullptr
```

<a id="sym-173523"></a>

## ULandscapeTexturePatch::SetHeightTextureAsset

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2277 · function

```
void ULandscapeTexturePatch::SetHeightTextureAsset(UTexture * TextureIn)
```

AST · строки 2277–2285

```
2279 Если (TextureIn && TextureIn->VirtualTextureStreaming != 0)
2281   Вызывает UE_LOGF(LogLandscapePatch, Error, "ULandscapeTexturePatch::SetHeightTextureAsset: Invalid texture. Virtual textures are not supported.")
2282   Завершает вызов без значения
2284 Записывает в HeightTextureAsset значение TextureIn
```

<a id="sym-173524"></a>

## ULandscapeTexturePatch::GetHeightRenderTarget

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2287 · function

```
UTextureRenderTarget2D * ULandscapeTexturePatch::GetHeightRenderTarget(bool bMarkDirty)
```

AST · строки 2287–2322

```
2289 Ветка препроцессора — #if WITH_EDITOR
2291   Если (IsTemplate())
2293     Возвращает nullptr
2296   Если (bMarkDirty)
2298     Вызывает MarkPackageDirty()
2310   Если (HeightSourceMode == ELandscapeTexturePatchSourceMode::TextureBackedRenderTarget)
2312     Если (!HeightInternalData || !HeightInternalData->GetRenderTarget())
2314       Вызывает TransitionHeightSourceModeInternal(ELandscapeTexturePatchSourceMode::None, HeightSourceMode)
2317     Возвращает ensure(HeightInternalData) ? HeightInternalData->GetRenderTarget() : nullptr
2321 Возвращает nullptr
```

<a id="sym-173525"></a>

## ULandscapeTexturePatch::GetHeightInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2324 · function

```
UTexture2D * ULandscapeTexturePatch::GetHeightInternalTexture()
```

AST · строки 2324–2347

```
2326 Ветка препроцессора — #if WITH_EDITOR
2328   Если (IsTemplate())
2330     Возвращает nullptr
2334   Если (HeightSourceMode == ELandscapeTexturePatchSourceMode::TextureBackedRenderTarget || HeightSourceMode == ELandscapeTexturePatchSourceMode::InternalTexture)
2337     Если (!HeightInternalData || !HeightInternalData->GetInternalTexture())
2339       Вызывает TransitionHeightSourceModeInternal(ELandscapeTexturePatchSourceMode::None, HeightSourceMode)
2342     Возвращает ensure(HeightInternalData) ? HeightInternalData->GetInternalTexture() : nullptr
2346 Возвращает nullptr
```

<a id="sym-173526"></a>

## ULandscapeTexturePatch::GetHeightAlphaRenderTarget

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2349 · function

```
UTextureRenderTarget2D * ULandscapeTexturePatch::GetHeightAlphaRenderTarget()
```

AST · строки 2349–2356

```
2351 Ветка препроцессора — #if WITH_EDITOR
2352   Возвращает HeightAlphaSettings.GetAlphaRenderTarget(this)
2353   Ветка препроцессора — #else
2354     Возвращает nullptr
```

<a id="sym-173527"></a>

## ULandscapeTexturePatch::GetHeightAlphaInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2358 · function

```
UTexture2D * ULandscapeTexturePatch::GetHeightAlphaInternalTexture()
```

AST · строки 2358–2365

```
2360 Ветка препроцессора — #if WITH_EDITOR
2361   Возвращает HeightAlphaSettings.GetAlphaInternalTexture(this)
2362   Ветка препроцессора — #else
2363     Возвращает nullptr
```

<a id="sym-173528"></a>

## ULandscapeTexturePatch::UpdateHeightConvertToNativeParamsIfNeeded

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2367 · function

```
void ULandscapeTexturePatch::UpdateHeightConvertToNativeParamsIfNeeded()
```

AST · строки 2367–2390

```
2369 Ветка препроцессора — #if WITH_EDITOR
2370   Если (HeightInternalData)
2372     Объявляет — FLandscapeHeightPatchConvertToNativeParams ConversionParams = GetHeightConvertToNativeParams();
2373     Если (ConversionParams.HeightScale == 0)
2377       Записывает в ConversionParams.HeightScale значение HeightInternalData->ConversionParams.HeightScale != 0 ? HeightInternalData->ConversionParams.HeightScale : 1
2381     Если (ConversionParams.ZeroInEncoding != HeightInternalData->ConversionParams.ZeroInEncoding || ConversionParams.HeightScale != HeightInternalData->ConversionParams.HeightScale || ConversionParams.HeightOffset != HeightInternalData->ConversionParams.HeightOffset)
2385       Вызывает HeightInternalData->Modify()
2386       Записывает в HeightInternalData->ConversionParams значение ConversionParams
```

<a id="sym-173529"></a>

## ULandscapeTexturePatch::ResetHeightEncodingMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2392 · function

```
void ULandscapeTexturePatch::ResetHeightEncodingMode(ELandscapeTextureHeightPatchEncoding EncodingMode)
```

AST · строки 2392–2411

```
2394 Ветка препроцессора — #if WITH_EDITOR
2395   Вызывает Modify()
2396   Записывает в HeightEncoding значение EncodingMode
2397   Если (EncodingMode == ELandscapeTextureHeightPatchEncoding::ZeroToOne)
2399     Записывает в HeightEncodingSettings.ZeroInEncoding значение 0.5
2400     Записывает в HeightEncodingSettings.WorldSpaceEncodingScale значение 400
2402   Иначе
2402     Если (EncodingMode == ELandscapeTextureHeightPatchEncoding::WorldUnits)
2404       Записывает в HeightEncodingSettings.ZeroInEncoding значение 0
2405       Записывает в HeightEncodingSettings.WorldSpaceEncodingScale значение 1
2407   Вызывает ResetHeightRenderTargetFormat()
2409   Вызывает UpdateHeightConvertToNativeParamsIfNeeded()
```

<a id="sym-173530"></a>

## ULandscapeTexturePatch::ResetHeightRenderTargetFormat

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2414 · function

```
void ULandscapeTexturePatch::ResetHeightRenderTargetFormat()
```

AST · строки 2414–2431

```
2417 Объявляет — const bool bUsesAlphaChannel = HeightAlphaSettings.GetAlphaSourceMode() == ELandscapeTexturePatchAlphaSourceMode::SourceTextureChannel;
2418 Объявляет — const ETextureRenderTargetFormat DefaultEncodingFormat = bUsesAlphaChannel ? ETextureRenderTargetFormat::RTF_RGBA32f : ETextureRenderTargetFormat::RTF_R32f;
2420 Объявляет — const ETextureRenderTargetFormat NewFormat = (HeightEncoding == ELandscapeTextureHeightPatchEncoding::NativePackedHeight) ? ETextureRenderTargetFormat::RTF_RGBA8 : DefaultEncodingFormat;
2424 Вызывает SetHeightRenderTargetFormat(NewFormat)
2427 Если (HeightEncoding == ELandscapeTextureHeightPatchEncoding::NativePackedHeight || HeightSourceMode == ELandscapeTexturePatchSourceMode::InternalTexture)
2429   Записывает в HeightTextureChannel значение ELandscapeTexturePatchTextureChannel::None
```

<a id="sym-173531"></a>

## ULandscapeTexturePatch::SetHeightEncodingSettings

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2434 · function

```
void ULandscapeTexturePatch::SetHeightEncodingSettings(const FLandscapeTexturePatchEncodingSettings & Settings)
```

AST · строки 2434–2440

```
2436 Вызывает Modify()
2437 Записывает в HeightEncodingSettings значение Settings
2439 Вызывает UpdateHeightConvertToNativeParamsIfNeeded()
```

<a id="sym-173532"></a>

## ULandscapeTexturePatch::SetHeightRenderTargetFormat

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2442 · function

```
void ULandscapeTexturePatch::SetHeightRenderTargetFormat(ETextureRenderTargetFormat Format)
```

AST · строки 2442–2455

```
2444 Если (HeightRenderTargetFormat == Format)
2446   Завершает вызов без значения
2449 Вызывает Modify()
2450 Записывает в HeightRenderTargetFormat значение Format
2451 Если (HeightInternalData)
2453   Вызывает HeightInternalData->SetFormat(HeightRenderTargetFormat)
```

<a id="sym-173533"></a>

## ULandscapeTexturePatch::AddWeightPatch

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2458 · function

```
void ULandscapeTexturePatch::AddWeightPatch(const FName & WeightmapLayerName,ELandscapeTexturePatchSourceMode SourceMode,bool bUseAlphaChannel)
```

Передаёт управление CreateWeightPatch с аргументами WeightmapLayerName, SourceMode, bUseAlphaChannel ? ELandscapeTexturePatchAlphaSourceMode::SourceTextureChannel : ELandscapeTexturePatchAlphaSourceMode::None. Сам вызов записан как отдельная инструкция.

AST · строки 2458–2461

```
2460 Вызывает CreateWeightPatch(WeightmapLayerName, SourceMode, bUseAlphaChannel ? ELandscapeTexturePatchAlphaSourceMode::SourceTextureChannel : ELandscapeTexturePatchAlphaSourceMode::None)
```

<a id="sym-173534"></a>

## ULandscapeTexturePatch::CreateWeightPatch

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2463 · function

```
void ULandscapeTexturePatch::CreateWeightPatch(const FName & InWeightmapLayerName,ELandscapeTexturePatchSourceMode InSourceMode,ELandscapeTexturePatchAlphaSourceMode InAlphaSourceMode)
```

AST · строки 2463–2526

```
2465 Ветка препроцессора — #if WITH_EDITOR
2466   Объявляет — using namespace LandscapeTexturePatchLocals;
2469   Перебор — for (const TObjectPtr<ULandscapeWeightPatchTextureInfo>& WeightPatch : WeightPatches)
2471     Если (!IsValid(WeightPatch))
2473       Переходит к следующей итерации — continue;
2476     Если (WeightPatch->WeightmapLayerName == InWeightmapLayerName)
2478       Если (WeightPatch->SourceMode != InSourceMode)
2480         Вызывает WeightPatch->SetSourceMode(InSourceMode)
2483       Объявляет — const FLandscapeTexturePatchAlphaSettings& AlphaSettings = WeightPatch->WeightPatchAlphaSettings;
2484       Если (AlphaSettings.GetAlphaSourceMode() != InAlphaSourceMode)
2486         Вызывает WeightPatch->SetWeightPatchAlphaSourceMode(InAlphaSourceMode, /*bInOverrideAlpha =*/true)
2488       Завершает вызов без значения
2494   Объявляет — EObjectFlags NewObjectFlags = GetMaskedFlags(RF_PropagateToSubObjects);
2495   Если (HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
2497     Обновляет NewObjectFlags операцией |= с RF_ArchetypeObject
2499   Объявляет — ULandscapeWeightPatchTextureInfo* NewWeightPatch = NewObject<ULandscapeWeightPatchTextureInfo>(this, NAME_None, NewObjectFlags);
2501   Записывает в NewWeightPatch->WeightmapLayerName значение InWeightmapLayerName
2502   Записывает в NewWeightPatch->SourceMode значение InSourceMode
2503   Записывает в NewWeightPatch->DetailPanelSourceMode значение InSourceMode
2505   Если (InAlphaSourceMode != ELandscapeTexturePatchAlphaSourceMode::None)
2507     Вызывает NewWeightPatch->SetWeightPatchAlphaSourceMode(InAlphaSourceMode, /*bInOverrideAlpha =*/true)
2510   Если (NewWeightPatch->SourceMode == ELandscapeTexturePatchSourceMode::InternalTexture || NewWeightPatch->SourceMode == ELandscapeTexturePatchSourceMode::TextureBackedRenderTarget)
2513     Записывает в NewWeightPatch->InternalData значение NewObject<ULandscapeWeightTextureBackedRenderTarget>(NewWeightPatch)
2516     Если (NewWeightPatch->GetFlags() & RF_Transactional)
2518       Вызывает NewWeightPatch->InternalData->SetFlags(RF_Transactional)
2520     Вызывает NewWeightPatch->InternalData->SetResolution(ResolutionX, ResolutionY)
2521     Вызывает NewWeightPatch->InternalData->SetUseAlphaChannel(InAlphaSourceMode == ELandscapeTexturePatchAlphaSourceMode::SourceTextureChannel)
2522     Вызывает NewWeightPatch->InternalData->Initialize()
2524   Вызывает WeightPatches.Add(NewWeightPatch)
```

<a id="sym-173535"></a>

## ULandscapeTexturePatch::RemoveWeightPatch

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2528 · function

```
void ULandscapeTexturePatch::RemoveWeightPatch(const FName & InWeightmapLayerName)
```

AST · строки 2528–2534

```
2530 Вызывает WeightPatches.RemoveAll([InWeightmapLayerName](const TObjectPtr<ULandscapeWeightPatchTextureInfo>& InWeightPatch) { return IsValid(InWeightPatch) && InWeightPatch->WeightmapLayerName == InWeightmapLayerName; })
```

<a id="sym-173536"></a>

## ULandscapeTexturePatch::RemoveWeightPatch::__anon699935c71a02

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2531 · function

```
ULandscapeTexturePatch::RemoveWeightPatch::__anon699935c71a02(const TObjectPtr<ULandscapeWeightPatchTextureInfo>& InWeightPatch)
```

Лямбда AST · строки 2531–2533

```
2530 Захват лямбды — [InWeightmapLayerName]
2532 Возвращает IsValid(InWeightPatch) && InWeightPatch->WeightmapLayerName == InWeightmapLayerName
```

<a id="sym-173537"></a>

## ULandscapeTexturePatch::RemoveAllWeightPatches

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2536 · function

```
void ULandscapeTexturePatch::RemoveAllWeightPatches()
```

Передаёт управление WeightPatches.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2536–2539

```
2538 Вызывает WeightPatches.Reset()
```

<a id="sym-173538"></a>

## ULandscapeTexturePatch::DisableAllWeightPatches

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2541 · function

```
void ULandscapeTexturePatch::DisableAllWeightPatches()
```

AST · строки 2541–2550

```
2543 Перебор — for (const TObjectPtr<ULandscapeWeightPatchTextureInfo>& WeightPatch : WeightPatches)
2545   Если (IsValid(WeightPatch))
2547     Вызывает WeightPatch->SetSourceMode(ELandscapeTexturePatchSourceMode::None)
```

<a id="sym-173539"></a>

## ULandscapeTexturePatch::GetAllWeightPatchLayerNames

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2552 · function

```
TArray<FName> ULandscapeTexturePatch::GetAllWeightPatchLayerNames()
```

AST · строки 2552–2564

```
2554 Объявляет — TArray<FName> Names;
2555 Перебор — for (const TObjectPtr<ULandscapeWeightPatchTextureInfo>& WeightPatch : WeightPatches)
2557   Если (IsValid(WeightPatch) && WeightPatch->WeightmapLayerName != NAME_None)
2559     Вызывает Names.AddUnique(WeightPatch->WeightmapLayerName)
2563 Возвращает Names
```

<a id="sym-173540"></a>

## ULandscapeTexturePatch::GetWeightPatchAlphaSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2566 · function

```
ELandscapeTexturePatchAlphaSourceMode ULandscapeTexturePatch::GetWeightPatchAlphaSourceMode(const FName & InWeightmapLayerName) const
```

AST · строки 2566–2580

```
2569 Если (InWeightmapLayerName.IsNone())
2571   Возвращает WeightPatchesAlphaSettings.GetAlphaSourceMode()
2574 Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
2577   Возвращает GetWeightPatchAlphaSettingsConst(WeightPatch).GetAlphaSourceMode()
2579 Возвращает WeightPatchesAlphaSettings.GetAlphaSourceMode()
```

<a id="sym-173541"></a>

## ULandscapeTexturePatch::SetUseAlphaChannelForWeightPatch

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2583 · function

```
void ULandscapeTexturePatch::SetUseAlphaChannelForWeightPatch(const FName & InWeightmapLayerName,bool bUseAlphaChannel)
```

Передаёт управление SetWeightPatchAlphaSourceMode с аргументами InWeightmapLayerName, bUseAlphaChannel ? ELandscapeTexturePatchAlphaSourceMode::SourceTextureChannel : ELandscapeTexturePatchAlphaSourceMode::None. Сам вызов записан как отдельная инструкция.

AST · строки 2583–2586

```
2585 Вызывает SetWeightPatchAlphaSourceMode(InWeightmapLayerName, bUseAlphaChannel ? ELandscapeTexturePatchAlphaSourceMode::SourceTextureChannel : ELandscapeTexturePatchAlphaSourceMode::None)
```

<a id="sym-173542"></a>

## ULandscapeTexturePatch::SetWeightPatchAlphaSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2588 · function

```
void ULandscapeTexturePatch::SetWeightPatchAlphaSourceMode(const FName & InWeightmapLayerName,ELandscapeTexturePatchAlphaSourceMode InNewSourceMode,bool bInOverrideAlpha,bool bAlwaysMarkDirty)
```

AST · строки 2588–2603

```
2591 Если (InWeightmapLayerName.IsNone())
2593   Вызывает WeightPatchesAlphaSettings.SetAlphaSourceMode(InNewSourceMode, this)
2594   Завершает вызов без значения
2598 Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
2600   Вызывает WeightPatch->SetWeightPatchAlphaSourceMode(InNewSourceMode, bInOverrideAlpha, bAlwaysMarkDirty)
2601   Завершает вызов без значения
```

<a id="sym-173543"></a>

## ULandscapeTexturePatch::GetWeightPatchAlphaTextureAsset

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2605 · function

```
const UTexture * ULandscapeTexturePatch::GetWeightPatchAlphaTextureAsset(const FName & InWeightmapLayerName) const
```

AST · строки 2605–2620

```
2608 Если (InWeightmapLayerName.IsNone())
2610   Возвращает WeightPatchesAlphaSettings.AlphaTextureAsset
2613 Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
2616   Возвращает GetWeightPatchAlphaSettingsConst(WeightPatch).AlphaTextureAsset
2619 Возвращает WeightPatchesAlphaSettings.AlphaTextureAsset
```

<a id="sym-173544"></a>

## ULandscapeTexturePatch::GetWeightPatchAlphaRenderTarget

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2622 · function

```
UTextureRenderTarget2D * ULandscapeTexturePatch::GetWeightPatchAlphaRenderTarget(const FName & InWeightmapLayerName,bool bMarkDirty)
```

AST · строки 2622–2640

```
2624 Если (IsTemplate())
2626   Возвращает nullptr
2629 Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
2631   Если (bMarkDirty)
2633     Вызывает MarkPackageDirty()
2637   Возвращает GetWeightPatchAlphaRenderTarget(WeightPatch, bMarkDirty)
2639 Возвращает nullptr
```

<a id="sym-173545"></a>

## ULandscapeTexturePatch::SetWeightPatchAlphaTextureAsset

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2642 · function

```
void ULandscapeTexturePatch::SetWeightPatchAlphaTextureAsset(const FName & InWeightmapLayerName,UTexture * InTexture,bool bInOverrideAlpha,bool bAlwaysMarkDirty)
```

AST · строки 2642–2677

```
2644 Если (InTexture && InTexture->VirtualTextureStreaming != 0)
2646   Вызывает UE_LOGF(LogLandscapePatch, Error, "ULandscapeTexturePatch::SetWeightPatchAlphaTextureAsset: Invalid texture. Virtual textures are not supported. Weightmap Layer Name %ls.", *InWeightmapLayerName.ToString())
2647   Завершает вызов без значения
2651 Если (InWeightmapLayerName.IsNone())
2653   Если (WeightPatchesAlphaSettings.AlphaTextureAsset == InTexture)
2655     Завершает вызов без значения
2657   Вызывает Modify(bAlwaysMarkDirty)
2658   Записывает в WeightPatchesAlphaSettings.AlphaTextureAsset значение InTexture
2659   Завершает вызов без значения
2663 Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
2665   Записывает в WeightPatch->bOverrideWeightAlphaSettings значение bInOverrideAlpha
2667   Если (bInOverrideAlpha)
2669     Записывает в WeightPatch->WeightPatchAlphaSettings.AlphaTextureAsset значение InTexture
2671   Иначе
2673     Вызывает WeightPatch->SetWeightPatchAlphaSourceMode(ELandscapeTexturePatchAlphaSourceMode::None, /*bInOverrideAlpha =*/false, bAlwaysMarkDirty)
2675   Завершает вызов без значения
```

<a id="sym-173546"></a>

## ULandscapeTexturePatch::GetWeightPatchAlphaTextureTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2679 · function

```
const FLandscapeTexturePatchTextureTransform & ULandscapeTexturePatch::GetWeightPatchAlphaTextureTransform(const FName & InWeightmapLayerName) const
```

Границы Ctags · строки 2679–2692

```
2682 Если (InWeightmapLayerName.IsNone())
2684   Возвращает WeightPatchesAlphaSettings.AlphaTextureUVTransform
2687 Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
2689   Возвращает GetWeightPatchAlphaSettingsConst(WeightPatch).AlphaTextureUVTransform
2691 Возвращает WeightPatchesAlphaSettings.AlphaTextureUVTransform
```

<a id="sym-173547"></a>

## ULandscapeTexturePatch::SetWeightPatchAlphaTextureTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2694 · function

```
void ULandscapeTexturePatch::SetWeightPatchAlphaTextureTransform(const FName & InWeightmapLayerName,const FLandscapeTexturePatchTextureTransform & InTextureTransform,bool bAlwaysMarkDirty)
```

AST · строки 2694–2713

```
2697 Если (InWeightmapLayerName.IsNone())
2699   Если (WeightPatchesAlphaSettings.AlphaTextureUVTransform == InTextureTransform)
2701     Завершает вызов без значения
2703   Вызывает Modify(bAlwaysMarkDirty)
2704   Записывает в WeightPatchesAlphaSettings.AlphaTextureUVTransform значение InTextureTransform
2705   Завершает вызов без значения
2708 Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
2710   Вызывает WeightPatch->SetWeightPatchAlphaTextureTransform(InTextureTransform, bAlwaysMarkDirty)
2711   Завершает вызов без значения
```

<a id="sym-173548"></a>

## ULandscapeTexturePatch::GetWeightPatchAlphaTextureChannel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2715 · function

```
ELandscapeTexturePatchTextureChannel ULandscapeTexturePatch::GetWeightPatchAlphaTextureChannel(const FName & InWeightmapLayerName) const
```

AST · строки 2715–2729

```
2717 Если (InWeightmapLayerName.IsNone())
2719   Возвращает WeightPatchesAlphaSettings.AlphaTextureChannel
2722 Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
2725   Возвращает GetWeightPatchAlphaSettingsConst(WeightPatch).AlphaTextureChannel
2728 Возвращает WeightPatchesAlphaSettings.AlphaTextureChannel
```

<a id="sym-173549"></a>

## ULandscapeTexturePatch::SetWeightPatchAlphaTextureChannel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2731 · function

```
void ULandscapeTexturePatch::SetWeightPatchAlphaTextureChannel(const FName & InWeightmapLayerName,ELandscapeTexturePatchTextureChannel InTextureChannel,bool bInOverrideAlpha,bool bAlwaysMarkDirty)
```

AST · строки 2731–2759

```
2734 Если (InWeightmapLayerName.IsNone())
2736   Если (WeightPatchesAlphaSettings.AlphaTextureChannel == InTextureChannel)
2738     Завершает вызов без значения
2740   Вызывает Modify(bAlwaysMarkDirty)
2741   Записывает в WeightPatchesAlphaSettings.AlphaTextureChannel значение InTextureChannel
2742   Завершает вызов без значения
2745 Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
2747   Записывает в WeightPatch->bOverrideWeightAlphaSettings значение bInOverrideAlpha
2749   Если (bInOverrideAlpha)
2751     Вызывает WeightPatch->SetWeightPatchAlphaTextureChannel(InTextureChannel, bAlwaysMarkDirty)
2753   Иначе
2755     Вызывает WeightPatch->SetWeightPatchAlphaSourceMode(ELandscapeTexturePatchAlphaSourceMode::None, /*bInOverrideAlpha =*/false, bAlwaysMarkDirty)
2757   Завершает вызов без значения
```

<a id="sym-173550"></a>

## ULandscapeTexturePatch::SetWeightPatchSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2761 · function

```
void ULandscapeTexturePatch::SetWeightPatchSourceMode(const FName & InWeightmapLayerName,ELandscapeTexturePatchSourceMode NewMode)
```

AST · строки 2761–2772

```
2763 Ветка препроцессора — #if WITH_EDITOR
2764   Объявляет — using namespace LandscapeTexturePatchLocals;
2766   Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
2768     Вызывает WeightPatch->SetSourceMode(NewMode)
2769     Завершает вызов без значения
```

<a id="sym-173551"></a>

## ULandscapeTexturePatch::GetWeightPatchSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2774 · function

```
ELandscapeTexturePatchSourceMode ULandscapeTexturePatch::GetWeightPatchSourceMode(const FName & InWeightmapLayerName)
```

AST · строки 2774–2781

```
2776 Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
2778   Возвращает WeightPatch->SourceMode
2780 Возвращает ELandscapeTexturePatchSourceMode::None
```

<a id="sym-173552"></a>

## ULandscapeTexturePatch::GetWeightPatchTextureTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2783 · function

```
const FLandscapeTexturePatchTextureTransform & ULandscapeTexturePatch::GetWeightPatchTextureTransform(const FName & InWeightmapLayerName) const
```

Границы Ctags · строки 2783–2793

```
2785 Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
2787   Возвращает WeightPatch->WeightTextureUVTransform
2791 Вызывает UE_LOGF(LogLandscapePatch, Error, "ULandscapeTexturePatch::GetWeightPatchTextureTransform: Unable to get transform data for weight layer %ls. The weight patch transform will fallback to the height texture patch transform.", *InWeightmapLayerName.ToString())
2792 Возвращает HeightTextureUVTransform
```

<a id="sym-173553"></a>

## ULandscapeTexturePatch::SetWeightPatchTextureTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2795 · function

```
void ULandscapeTexturePatch::SetWeightPatchTextureTransform(const FName & InWeightmapLayerName,const FLandscapeTexturePatchTextureTransform & InTextureTransform,bool bAlwaysMarkDirty)
```

AST · строки 2795–2802

```
2797 Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
2799   Вызывает WeightPatch->SetWeightPatchTextureTransform(InTextureTransform, bAlwaysMarkDirty)
2800   Завершает вызов без значения
```

<a id="sym-173554"></a>

## ULandscapeTexturePatch::GetWeightPatchTextureChannel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2804 · function

```
ELandscapeTexturePatchTextureChannel ULandscapeTexturePatch::GetWeightPatchTextureChannel(const FName & InWeightmapLayerName) const
```

AST · строки 2804–2811

```
2806 Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
2808   Возвращает WeightPatch->WeightPatchTextureChannel
2810 Возвращает ELandscapeTexturePatchTextureChannel::None
```

<a id="sym-173555"></a>

## ULandscapeTexturePatch::SetWeightPatchTextureChannel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2813 · function

```
void ULandscapeTexturePatch::SetWeightPatchTextureChannel(const FName & InWeightmapLayerName,ELandscapeTexturePatchTextureChannel InTextureChannel,bool bAlwaysMarkDirty)
```

AST · строки 2813–2820

```
2815 Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
2817   Вызывает WeightPatch->SetWeightPatchTextureChannel(InTextureChannel, bAlwaysMarkDirty)
2818   Завершает вызов без значения
```

<a id="sym-173556"></a>

## ULandscapeTexturePatch::GetWeightPatchTextureAsset

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2822 · function

```
UTexture * ULandscapeTexturePatch::GetWeightPatchTextureAsset(const FName & InWeightmapLayerName)
```

AST · строки 2822–2829

```
2824 Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
2826   Возвращает WeightPatch->TextureAsset
2828 Возвращает nullptr
```

<a id="sym-173557"></a>

## ULandscapeTexturePatch::GetWeightPatchRenderTarget

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2831 · function

```
UTextureRenderTarget2D * ULandscapeTexturePatch::GetWeightPatchRenderTarget(const FName & InWeightmapLayerName,bool bMarkDirty)
```

AST · строки 2831–2848

```
2833 Если (IsTemplate())
2835   Возвращает nullptr
2838 Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
2840   Если (bMarkDirty)
2842     Вызывает MarkPackageDirty()
2845   Возвращает GetWeightPatchRenderTarget(WeightPatch)
2847 Возвращает nullptr
```

<a id="sym-173558"></a>

## ULandscapeTexturePatch::GetWeightPatchRenderTarget

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2850 · function

```
UTextureRenderTarget2D * ULandscapeTexturePatch::GetWeightPatchRenderTarget(ULandscapeWeightPatchTextureInfo * WeightPatch)
```

AST · строки 2850–2871

```
2852 Ветка препроцессора — #if WITH_EDITOR
2853   Если (IsTemplate() || !IsValid(WeightPatch))
2855     Возвращает nullptr
2859   Если (WeightPatch->SourceMode == ELandscapeTexturePatchSourceMode::TextureBackedRenderTarget)
2861     Если (!WeightPatch->InternalData || !WeightPatch->InternalData->GetRenderTarget())
2863       Вызывает WeightPatch->TransitionSourceModeInternal(ELandscapeTexturePatchSourceMode::None, WeightPatch->SourceMode)
2866     Возвращает ensure(WeightPatch->InternalData) ? WeightPatch->InternalData->GetRenderTarget() : nullptr
2870 Возвращает nullptr
```

<a id="sym-173559"></a>

## ULandscapeTexturePatch::GetWeightPatchAlphaSettings

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2873 · function

```
FLandscapeTexturePatchAlphaSettings & ULandscapeTexturePatch::GetWeightPatchAlphaSettings(ULandscapeWeightPatchTextureInfo * WeightPatch)
```

Границы Ctags · строки 2873–2880

```
2875 Если (WeightPatch == nullptr)
2877   Возвращает WeightPatchesAlphaSettings
2879 Возвращает WeightPatch->bOverrideWeightAlphaSettings ? WeightPatch->WeightPatchAlphaSettings : WeightPatchesAlphaSettings
```

<a id="sym-173560"></a>

## ULandscapeTexturePatch::GetWeightPatchAlphaSettingsConst

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2882 · function

```
const FLandscapeTexturePatchAlphaSettings & ULandscapeTexturePatch::GetWeightPatchAlphaSettingsConst(ULandscapeWeightPatchTextureInfo * WeightPatch) const
```

Границы Ctags · строки 2882–2889

```
2884 Если (WeightPatch == nullptr)
2886   Возвращает WeightPatchesAlphaSettings
2888 Возвращает WeightPatch->bOverrideWeightAlphaSettings ? WeightPatch->WeightPatchAlphaSettings : WeightPatchesAlphaSettings
```

<a id="sym-173561"></a>

## ULandscapeTexturePatch::GetWeightPatch

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2892 · function

```
TObjectPtr<ULandscapeWeightPatchTextureInfo> ULandscapeTexturePatch::GetWeightPatch(const FName & InWeightmapLayerName,const TCHAR * InDebugLogName) const
```

AST · строки 2892–2914

```
2894 Объявляет — TArray<TObjectPtr<ULandscapeWeightPatchTextureInfo>> FoundPatches = WeightPatches.FilterByPredicate([&InWeightmapLayerName](const TObjectPtr<ULandscapeWeightPatchTextureInfo>& WeightPatch) { return IsValid(WeightPatch) && WeightPatch->WeightmapLayerName == InWeightmapLayerName; });
2899 Объявляет — const FString LayerNameString = InWeightmapLayerName.ToString();
2900 Объявляет — const TCHAR* DebugLogName = (InDebugLogName == nullptr) ? TEXT("ULandscapeTexturePatch::GetWeightPatch") : InDebugLogName;
2902 Если (FoundPatches.IsEmpty())
2904   Вызывает UE_LOGF(LogLandscapePatch, Warning, "%ls: Unable to find weightmap patch for weightmap layer name %ls", DebugLogName, *LayerNameString)
2905   Возвращает nullptr
2908 Если (FoundPatches.Num() > 1)
2910   Вызывает UE_LOGF(LogLandscapePatch, Warning, "%ls found more than one patch using the same weightmap layer name %ls. BP functions will return the first matching weight patch only!", DebugLogName, *LayerNameString)
2913 Возвращает FoundPatches[0]
```

<a id="sym-173562"></a>

## ULandscapeTexturePatch::GetWeightPatch::__anon699935c71b02

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2895 · function

```
ULandscapeTexturePatch::GetWeightPatch::__anon699935c71b02(const TObjectPtr<ULandscapeWeightPatchTextureInfo>& WeightPatch)
```

Лямбда AST · строки 2895–2897

```
2894 Захват лямбды — [&InWeightmapLayerName]
2896 Возвращает IsValid(WeightPatch) && WeightPatch->WeightmapLayerName == InWeightmapLayerName
```

<a id="sym-173563"></a>

## ULandscapeTexturePatch::GetWeightPatchAlphaRenderTarget

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2916 · function

```
UTextureRenderTarget2D * ULandscapeTexturePatch::GetWeightPatchAlphaRenderTarget(ULandscapeWeightPatchTextureInfo * WeightPatch,bool bMarkDirty)
```

AST · строки 2916–2931

```
2918 Если (IsTemplate() || !IsValid(WeightPatch))
2920   Возвращает nullptr
2923 Если (WeightPatch->bOverrideWeightAlphaSettings)
2925   Возвращает WeightPatch->WeightPatchAlphaSettings.GetAlphaRenderTarget(WeightPatch, bMarkDirty)
2927 Иначе
2929   Возвращает WeightPatchesAlphaSettings.GetAlphaRenderTarget(this, bMarkDirty)
```

<a id="sym-173564"></a>

## ULandscapeTexturePatch::GetWeightPatchAlphaInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2933 · function

```
UTexture2D * ULandscapeTexturePatch::GetWeightPatchAlphaInternalTexture(ULandscapeWeightPatchTextureInfo * WeightPatch,bool bMarkDirty)
```

AST · строки 2933–2948

```
2935 Если (IsTemplate() || !IsValid(WeightPatch))
2937   Возвращает nullptr
2940 Если (WeightPatch->bOverrideWeightAlphaSettings)
2942   Возвращает WeightPatch->WeightPatchAlphaSettings.GetAlphaInternalTexture(WeightPatch, bMarkDirty)
2944 Иначе
2946   Возвращает WeightPatchesAlphaSettings.GetAlphaInternalTexture(this, bMarkDirty)
```

<a id="sym-173565"></a>

## ULandscapeTexturePatch::GetWeightPatchInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2950 · function

```
UTexture2D * ULandscapeTexturePatch::GetWeightPatchInternalTexture(ULandscapeWeightPatchTextureInfo * WeightPatch)
```

AST · строки 2950–2972

```
2952 Ветка препроцессора — #if WITH_EDITOR
2953   Если (IsTemplate() || !IsValid(WeightPatch))
2955     Возвращает nullptr
2959   Если (WeightPatch->SourceMode == ELandscapeTexturePatchSourceMode::InternalTexture || WeightPatch->SourceMode == ELandscapeTexturePatchSourceMode::TextureBackedRenderTarget)
2962     Если (!WeightPatch->InternalData || !WeightPatch->InternalData->GetInternalTexture())
2964       Вызывает WeightPatch->TransitionSourceModeInternal(ELandscapeTexturePatchSourceMode::None, WeightPatch->SourceMode)
2967     Возвращает ensure(WeightPatch->InternalData) ? WeightPatch->InternalData->GetInternalTexture() : nullptr
2971 Возвращает nullptr
```

<a id="sym-173566"></a>

## ULandscapeTexturePatch::SetWeightPatchTextureAsset

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2974 · function

```
void ULandscapeTexturePatch::SetWeightPatchTextureAsset(const FName & InWeightmapLayerName,UTexture * TextureIn)
```

AST · строки 2974–2990

```
2976 Если (TextureIn && TextureIn->VirtualTextureStreaming != 0)
2978   Вызывает UE_LOGF(LogLandscapePatch, Error, "ULandscapeTexturePatch::SetWeightPatchTextureAsset: Invalid texture. Virtual textures are not supported. Weightmap Layer Name %ls.", *InWeightmapLayerName.ToString())
2979   Завершает вызов без значения
2982 Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
2984   Записывает в WeightPatch->TextureAsset значение TextureIn
2985   Завершает вызов без значения
2988 Объявляет — const FString LayerNameString = InWeightmapLayerName.ToString();
2989 Вызывает UE_LOGF(LogLandscapePatch, Warning, "ULandscapeTexturePatch::SetWeightPatchTextureAsset: Unable to find data for weight layer %ls", *LayerNameString)
```

<a id="sym-173567"></a>

## ULandscapeTexturePatch::SetWeightPatchBlendModeOverride

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 2992 · function

```
void ULandscapeTexturePatch::SetWeightPatchBlendModeOverride(const FName & InWeightmapLayerName,ELandscapeTexturePatchBlendMode BlendModeIn)
```

AST · строки 2992–2999

```
2994 Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
2996   Записывает в WeightPatch->OverrideBlendMode значение BlendModeIn
2997   Записывает в WeightPatch->bOverrideBlendMode значение true
```

<a id="sym-173568"></a>

## ULandscapeTexturePatch::ClearWeightPatchBlendModeOverride

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 3001 · function

```
void ULandscapeTexturePatch::ClearWeightPatchBlendModeOverride(const FName & InWeightmapLayerName)
```

AST · строки 3001–3007

```
3003 Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
3005   Записывает в WeightPatch->bOverrideBlendMode значение false
```

<a id="sym-173569"></a>

## ULandscapeTexturePatch::SetEditVisibilityLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 3009 · function

```
void ULandscapeTexturePatch::SetEditVisibilityLayer(const FName & InWeightmapLayerName,const bool bEditVisibilityLayer)
```

AST · строки 3009–3015

```
3011 Если (TObjectPtr<ULandscapeWeightPatchTextureInfo> WeightPatch = GetWeightPatch(InWeightmapLayerName, ANSI_TO_TCHAR(__FUNCTION__)))
3013   Записывает в WeightPatch->bEditVisibilityLayer значение bEditVisibilityLayer
```

<a id="sym-173570"></a>

## ULandscapeTexturePatch::GetRendererStateInfo

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 3018 · function

```
void ULandscapeTexturePatch::GetRendererStateInfo(const UE::Landscape::EditLayers::FMergeContext * InMergeContext,UE::Landscape::EditLayers::FEditLayerTargetTypeState & OutSupported,UE::Landscape::EditLayers::FEditLayerTargetTypeState & OutEnabled,TArray<UE::Landscape::EditLayers::FTargetLayerGroup> & OutTargetLayerGroups) const
```

AST · строки 3018–3056

```
3022 Если (InMergeContext->IsHeightmapMerge())
3024   Если (CanAffectHeightmap())
3026     Вызывает OutSupported.AddTargetType(ELandscapeToolTargetType::Heightmap)
3029 Иначе
3031   Перебор — for (const TObjectPtr<ULandscapeWeightPatchTextureInfo>& WeightPatch : WeightPatches)
3033     Если (IsValid(WeightPatch) && WeightPatchCanRender(*WeightPatch))
3035       Если (WeightPatch->bEditVisibilityLayer)
3037         Вызывает OutSupported.AddTargetType(ELandscapeToolTargetType::Visibility)
3039       Иначе
3039         Если (InMergeContext->IsValidTargetLayerName(WeightPatch->WeightmapLayerName))
3041           Объявляет — const int32 TargetLayerIndex = InMergeContext->GetTargetLayerIndexForNameChecked(WeightPatch->WeightmapLayerName);
3042           Вызывает OutSupported.AddTargetType(ELandscapeToolTargetType::Weightmap)
3043           Вызывает OutSupported.AddWeightmap(TargetLayerIndex)
3049   Записывает в OutTargetLayerGroups значение InMergeContext->BuildGenericBlendTargetLayerGroups(OutSupported.GetActiveWeightmapBitIndices())
3052 Если (IsEnabled())
3054   Записывает в OutEnabled значение OutSupported
```

<a id="sym-173571"></a>

## ULandscapeTexturePatch::GetEditLayerRendererDebugName

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 3058 · function

```
FString ULandscapeTexturePatch::GetEditLayerRendererDebugName() const
```

AST · строки 3058–3061

```
3060 Возвращает FString::Printf(TEXT("%s:%s"), *GetOwner()->GetActorNameOrLabel(), *GetName())
```

<a id="sym-173572"></a>

## ULandscapeTexturePatch::GetRenderItems

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 3063 · function

```
TArray<UE::Landscape::EditLayers::FEditLayerRenderItem> ULandscapeTexturePatch::GetRenderItems(const UE::Landscape::EditLayers::FMergeContext * InMergeContext) const
```

AST · строки 3063–3134

```
3065 Объявляет — using namespace UE::Landscape::EditLayers;
3067 Объявляет — TArray<FEditLayerRenderItem> AffectedAreas;
3069 Объявляет — FTransform ComponentTransform = this->GetComponentToWorld();
3070 Объявляет — FOOBox2D PatchArea(ComponentTransform, GetUnscaledCoverage());
3072 Объявляет — FOutputWorldArea OutputWorldArea = FOutputWorldArea::CreateOOBox(PatchArea);
3074 Объявляет — FInputWorldArea InputWorldArea = FInputWorldArea::CreateLocalComponent();
3080 Объявляет — bool bForceSingleBatch = false;
3082 Если (InMergeContext->IsHeightmapMerge())
3084   Если (CanAffectHeightmap())
3086     Если (bReinitializeHeightOnNextRender)
3088       Записывает в bForceSingleBatch значение true
3091     Объявляет — FEditLayerTargetTypeState TargetInfo(InMergeContext, ELandscapeToolTargetTypeFlags::Heightmap);
3092     Объявляет — FEditLayerRenderItem Item(TargetInfo, InputWorldArea, OutputWorldArea, false);
3093     Вызывает AffectedAreas.Add(Item)
3096 Иначе
3098   Перебор — for (const TObjectPtr<ULandscapeWeightPatchTextureInfo>& WeightPatch : WeightPatches)
3100     Если (IsValid(WeightPatch) && WeightPatchCanRender(*WeightPatch))
3102       Если (WeightPatch->bReinitializeOnNextRender)
3104         Записывает в bForceSingleBatch значение true
3107       Объявляет — FEditLayerTargetTypeState TargetInfo(InMergeContext);
3108       Если (WeightPatch->bEditVisibilityLayer)
3110         Вызывает TargetInfo.AddTargetType(ELandscapeToolTargetType::Visibility)
3112       Иначе
3112         Если (InMergeContext->IsValidTargetLayerName(WeightPatch->WeightmapLayerName))
3114           Объявляет — const int32 TargetLayerIndex = InMergeContext->GetTargetLayerIndexForNameChecked(WeightPatch->WeightmapLayerName);
3115           Вызывает TargetInfo.AddTargetType(ELandscapeToolTargetType::Weightmap)
3116           Вызывает TargetInfo.AddWeightmap(TargetLayerIndex)
3118       Объявляет — FEditLayerRenderItem Item(TargetInfo, InputWorldArea, OutputWorldArea, /*bInModifyExistingWeightmapsOnly = */false);
3119       Вызывает AffectedAreas.Add(Item)
3125 Если (bForceSingleBatch)
3127   Вызывает Algo::ForEach(AffectedAreas, [](FEditLayerRenderItem& InRenderItem) { InRenderItem.SetInputWorldArea(FInputWorldArea::CreateInfinite()); })
3133 Возвращает AffectedAreas
```

<a id="sym-173573"></a>

## ULandscapeTexturePatch::GetRenderItems::__anon699935c71c02

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatch.cpp, строка 3128 · function

```
ULandscapeTexturePatch::GetRenderItems::__anon699935c71c02(FEditLayerRenderItem& InRenderItem)
```

Лямбда AST · строки 3128–3130

```
3127 Захват лямбды — []
3129 Вызывает InRenderItem.SetInputWorldArea(FInputWorldArea::CreateInfinite())
```

<a id="sym-173574"></a>

## UE::Landscape::FApplyLandscapeTextureHeightPatchPS::ShouldCompilePermutation

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 12 · function

```
bool UE::Landscape::FApplyLandscapeTextureHeightPatchPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат DoesPlatformSupportEditLayers с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает DoesPlatformSupportEditLayers(Parameters.Platform)
```

<a id="sym-173575"></a>

## UE::Landscape::FApplyLandscapeTextureHeightPatchPS::ModifyCompilationEnvironment

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 17 · function

```
void UE::Landscape::FApplyLandscapeTextureHeightPatchPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 17–43

```
19 Вызывает UE::Landscape::ModifyShaderCompilerEnvironmentForDebug(OutEnvironment)
21 Вызывает OutEnvironment.SetDefine(TEXT("APPLY_HEIGHT_PATCH"), 1)
24 Вызывает OutEnvironment.SetDefine(TEXT("RECTANGULAR_FALLOFF_FLAG"), static_cast<uint8>(FApplyLandscapeTextureHeightPatchPS::EFlags::RectangularFalloff))
25 Вызывает OutEnvironment.SetDefine(TEXT("INPUT_IS_PACKED_HEIGHT_FLAG"), static_cast<uint8>(FApplyLandscapeTextureHeightPatchPS::EFlags::InputIsPackedHeight))
27 Вызывает OutEnvironment.SetDefine(TEXT("ALPHA_BLEND_MODE"), static_cast<uint8>(ELandscapeTexturePatchBlendMode::AlphaBlend))
28 Вызывает OutEnvironment.SetDefine(TEXT("ADDITIVE_MODE"), static_cast<uint8>(ELandscapeTexturePatchBlendMode::Additive))
29 Вызывает OutEnvironment.SetDefine(TEXT("MIN_MODE"), static_cast<uint8>(ELandscapeTexturePatchBlendMode::Min))
30 Вызывает OutEnvironment.SetDefine(TEXT("MAX_MODE"), static_cast<uint8>(ELandscapeTexturePatchBlendMode::Max))
32 Вызывает OutEnvironment.SetDefine(TEXT("ALPHA_PATCH_NONE"), static_cast<uint8>(ELandscapeTexturePatchAlphaSourceMode::None))
33 Вызывает OutEnvironment.SetDefine(TEXT("ALPHA_PATCH_INTERNAL_TEXTURE"), static_cast<uint8>(ELandscapeTexturePatchAlphaSourceMode::InternalTexture))
34 Вызывает OutEnvironment.SetDefine(TEXT("ALPHA_PATCH_RENDER_TARGET"), static_cast<uint8>(ELandscapeTexturePatchAlphaSourceMode::TextureBackedRenderTarget))
35 Вызывает OutEnvironment.SetDefine(TEXT("ALPHA_PATCH_TEXTURE_ASSET"), static_cast<uint8>(ELandscapeTexturePatchAlphaSourceMode::TextureAsset))
36 Вызывает OutEnvironment.SetDefine(TEXT("ALPHA_PATCH_SRC_TEXTURE_CHANNEL"), static_cast<uint8>(ELandscapeTexturePatchAlphaSourceMode::SourceTextureChannel))
38 Вызывает OutEnvironment.SetDefine(TEXT("TEXTURE_CHANNEL_R"), static_cast<uint8>(ELandscapeTexturePatchTextureChannel::Red))
39 Вызывает OutEnvironment.SetDefine(TEXT("TEXTURE_CHANNEL_G"), static_cast<uint8>(ELandscapeTexturePatchTextureChannel::Green))
40 Вызывает OutEnvironment.SetDefine(TEXT("TEXTURE_CHANNEL_B"), static_cast<uint8>(ELandscapeTexturePatchTextureChannel::Blue))
41 Вызывает OutEnvironment.SetDefine(TEXT("TEXTURE_CHANNEL_A"), static_cast<uint8>(ELandscapeTexturePatchTextureChannel::Alpha))
42 Вызывает OutEnvironment.SetDefine(TEXT("TEXTURE_CHANNEL_LUM"), static_cast<uint8>(ELandscapeTexturePatchTextureChannel::Luminance))
```

<a id="sym-173576"></a>

## UE::Landscape::FApplyLandscapeTextureHeightPatchPS::AddToRenderGraph

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 45 · function

```
void UE::Landscape::FApplyLandscapeTextureHeightPatchPS::AddToRenderGraph(FRDGEventName && InRDGEventName,FRDGBuilder & GraphBuilder,FParameters * InParameters,const FIntRect & DestinationBounds)
```

AST · строки 45–57

```
47 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
48 Объявляет — TShaderMapRef<FApplyLandscapeTextureHeightPatchPS> PixelShader(ShaderMap);
50 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, ShaderMap, MoveTemp(InRDGEventName), PixelShader, InParameters, DestinationBounds)
```

<a id="sym-173577"></a>

## UE::Landscape::FOffsetHeightmapPS::ShouldCompilePermutation

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 59 · function

```
bool UE::Landscape::FOffsetHeightmapPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат DoesPlatformSupportEditLayers с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает DoesPlatformSupportEditLayers(Parameters.Platform)
```

<a id="sym-173578"></a>

## UE::Landscape::FOffsetHeightmapPS::ModifyCompilationEnvironment

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 64 · function

```
void UE::Landscape::FOffsetHeightmapPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 64–69

```
66 Вызывает UE::Landscape::ModifyShaderCompilerEnvironmentForDebug(OutEnvironment)
68 Вызывает OutEnvironment.SetDefine(TEXT("OFFSET_HEIGHT_PATCH"), 1)
```

<a id="sym-173579"></a>

## UE::Landscape::FOffsetHeightmapPS::AddToRenderGraph

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 71 · function

```
void UE::Landscape::FOffsetHeightmapPS::AddToRenderGraph(FRDGBuilder & GraphBuilder,FParameters * InParameters)
```

AST · строки 71–85

```
73 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
74 Объявляет — TShaderMapRef<FOffsetHeightmapPS> PixelShader(ShaderMap);
76 Объявляет — FIntVector TextureSize = InParameters->InHeightmap->Desc.Texture->Desc.GetSize();
78 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, ShaderMap, RDG_EVENT_NAME("OffsetHeightmap"), PixelShader, InParameters, FIntRect(0, 0, TextureSize.X, TextureSize.Y))
```

<a id="sym-173580"></a>

## UE::Landscape::FSimpleTextureCopyPS::ShouldCompilePermutation

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 87 · function

```
bool UE::Landscape::FSimpleTextureCopyPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат DoesPlatformSupportEditLayers с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает DoesPlatformSupportEditLayers(Parameters.Platform)
```

<a id="sym-173581"></a>

## UE::Landscape::FSimpleTextureCopyPS::ModifyCompilationEnvironment

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 92 · function

```
void UE::Landscape::FSimpleTextureCopyPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 92–97

```
94 Вызывает UE::Landscape::ModifyShaderCompilerEnvironmentForDebug(OutEnvironment)
96 Вызывает OutEnvironment.SetDefine(TEXT("SIMPLE_TEXTURE_COPY"), 1)
```

<a id="sym-173582"></a>

## UE::Landscape::FSimpleTextureCopyPS::AddToRenderGraph

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 99 · function

```
void UE::Landscape::FSimpleTextureCopyPS::AddToRenderGraph(FRDGBuilder & GraphBuilder,FRDGTextureRef SourceTexture,FRDGTextureRef DestinationTexture)
```

AST · строки 99–120

```
101 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
102 Объявляет — TShaderMapRef<FSimpleTextureCopyPS> PixelShader(ShaderMap);
104 Объявляет — FRDGTextureSRVRef SourceSRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(SourceTexture, 0));
106 Объявляет — FSimpleTextureCopyPS::FParameters* ShaderParams = GraphBuilder.AllocParameters<FSimpleTextureCopyPS::FParameters>();
107 Записывает в ShaderParams->InSource значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(SourceTexture, 0))
108 Записывает в ShaderParams->InSourceSampler значение TStaticSamplerState<SF_Bilinear, AM_Wrap, AM_Wrap, AM_Wrap>::GetRHI()
109 Записывает в ShaderParams->RenderTargets[0] значение FRenderTargetBinding(DestinationTexture, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0)
110 Объявляет — FIntVector DestinationSize = DestinationTexture->Desc.GetSize();
111 Записывает в ShaderParams->InDestinationResolution значение FVector2f(DestinationSize.X, DestinationSize.Y)
113 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, ShaderMap, RDG_EVENT_NAME("SimpleTextureCopy"), PixelShader, ShaderParams, FIntRect(0, 0, DestinationSize.X, DestinationSize.Y))
```

<a id="sym-173583"></a>

## UE::Landscape::FConvertToNativeLandscapePatchPS::ShouldCompilePermutation

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 122 · function

```
bool UE::Landscape::FConvertToNativeLandscapePatchPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат DoesPlatformSupportEditLayers с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает DoesPlatformSupportEditLayers(Parameters.Platform)
```

<a id="sym-173584"></a>

## UE::Landscape::FConvertToNativeLandscapePatchPS::ModifyCompilationEnvironment

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 127 · function

```
void UE::Landscape::FConvertToNativeLandscapePatchPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 127–132

```
129 Вызывает UE::Landscape::ModifyShaderCompilerEnvironmentForDebug(OutEnvironment)
131 Вызывает OutEnvironment.SetDefine(TEXT("CONVERT_TO_NATIVE_LANDSCAPE_PATCH"), 1)
```

<a id="sym-173585"></a>

## UE::Landscape::FConvertToNativeLandscapePatchPS::AddToRenderGraph

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 134 · function

```
void UE::Landscape::FConvertToNativeLandscapePatchPS::AddToRenderGraph(FRDGBuilder & GraphBuilder,FRDGTextureRef SourceTexture,FRDGTextureRef DestinationTexture,const FLandscapeHeightPatchConvertToNativeParams & Params)
```

AST · строки 134–157

```
137 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
138 Объявляет — TShaderMapRef<FConvertToNativeLandscapePatchPS> PixelShader(ShaderMap);
140 Объявляет — FRDGTextureSRVRef SourceSRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(SourceTexture, 0));
142 Объявляет — FConvertToNativeLandscapePatchPS::FParameters* ShaderParams = GraphBuilder.AllocParameters<FConvertToNativeLandscapePatchPS::FParameters>();
143 Записывает в ShaderParams->InHeightmap значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(SourceTexture, 0))
144 Записывает в ShaderParams->InZeroInEncoding значение Params.ZeroInEncoding
145 Записывает в ShaderParams->InHeightScale значение Params.HeightScale
146 Записывает в ShaderParams->InHeightOffset значение Params.HeightOffset
147 Записывает в ShaderParams->RenderTargets[0] значение FRenderTargetBinding(DestinationTexture, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0)
148 Объявляет — FIntVector DestinationSize = DestinationTexture->Desc.GetSize();
150 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, ShaderMap, RDG_EVENT_NAME("ConvertToNativeLandscapePatch"), PixelShader, ShaderParams, FIntRect(0, 0, DestinationSize.X, DestinationSize.Y))
```

<a id="sym-173586"></a>

## UE::Landscape::FConvertBackFromNativeLandscapePatchPS::ShouldCompilePermutation

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 159 · function

```
bool UE::Landscape::FConvertBackFromNativeLandscapePatchPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат DoesPlatformSupportEditLayers с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает DoesPlatformSupportEditLayers(Parameters.Platform)
```

<a id="sym-173587"></a>

## UE::Landscape::FConvertBackFromNativeLandscapePatchPS::ModifyCompilationEnvironment

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 164 · function

```
void UE::Landscape::FConvertBackFromNativeLandscapePatchPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 164–169

```
166 Вызывает UE::Landscape::ModifyShaderCompilerEnvironmentForDebug(OutEnvironment)
168 Вызывает OutEnvironment.SetDefine(TEXT("CONVERT_BACK_FROM_NATIVE_LANDSCAPE_PATCH"), 1)
```

<a id="sym-173588"></a>

## UE::Landscape::FConvertBackFromNativeLandscapePatchPS::AddToRenderGraph

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 171 · function

```
void UE::Landscape::FConvertBackFromNativeLandscapePatchPS::AddToRenderGraph(FRDGBuilder & GraphBuilder,FRDGTextureRef SourceTexture,FRDGTextureRef DestinationTexture,const FLandscapeHeightPatchConvertToNativeParams & Params)
```

AST · строки 171–194

```
174 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
175 Объявляет — TShaderMapRef<FConvertBackFromNativeLandscapePatchPS> PixelShader(ShaderMap);
177 Объявляет — FRDGTextureSRVRef SourceSRV = GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(SourceTexture, 0));
179 Объявляет — FConvertBackFromNativeLandscapePatchPS::FParameters* ShaderParams = GraphBuilder.AllocParameters<FConvertBackFromNativeLandscapePatchPS::FParameters>();
180 Записывает в ShaderParams->InHeightmap значение GraphBuilder.CreateSRV(FRDGTextureSRVDesc::CreateForMipLevel(SourceTexture, 0))
181 Записывает в ShaderParams->InZeroInEncoding значение Params.ZeroInEncoding
182 Записывает в ShaderParams->InHeightScale значение Params.HeightScale
183 Записывает в ShaderParams->InHeightOffset значение Params.HeightOffset
184 Записывает в ShaderParams->RenderTargets[0] значение FRenderTargetBinding(DestinationTexture, ERenderTargetLoadAction::ENoAction, /*InMipIndex = */0)
185 Объявляет — FIntVector DestinationSize = DestinationTexture->Desc.GetSize();
187 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, ShaderMap, RDG_EVENT_NAME("ConvertBackFromNativeLandscapePatch"), PixelShader, ShaderParams, FIntRect(0, 0, DestinationSize.X, DestinationSize.Y))
```

<a id="sym-173589"></a>

## UE::Landscape::FApplyLandscapeTextureWeightPatchPS::ShouldCompilePermutation

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 196 · function

```
bool UE::Landscape::FApplyLandscapeTextureWeightPatchPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат DoesPlatformSupportEditLayers с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает DoesPlatformSupportEditLayers(Parameters.Platform)
```

<a id="sym-173590"></a>

## UE::Landscape::FApplyLandscapeTextureWeightPatchPS::ModifyCompilationEnvironment

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 201 · function

```
void UE::Landscape::FApplyLandscapeTextureWeightPatchPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 201–226

```
203 Вызывает UE::Landscape::ModifyShaderCompilerEnvironmentForDebug(OutEnvironment)
205 Вызывает OutEnvironment.SetDefine(TEXT("APPLY_WEIGHT_PATCH"), 1)
208 Вызывает OutEnvironment.SetDefine(TEXT("RECTANGULAR_FALLOFF_FLAG"), static_cast<uint8>(FApplyLandscapeTextureWeightPatchPS::EFlags::RectangularFalloff))
210 Вызывает OutEnvironment.SetDefine(TEXT("ALPHA_BLEND_MODE"), static_cast<uint8>(ELandscapeTexturePatchBlendMode::AlphaBlend))
211 Вызывает OutEnvironment.SetDefine(TEXT("ADDITIVE_MODE"), static_cast<uint8>(ELandscapeTexturePatchBlendMode::Additive))
212 Вызывает OutEnvironment.SetDefine(TEXT("MIN_MODE"), static_cast<uint8>(ELandscapeTexturePatchBlendMode::Min))
213 Вызывает OutEnvironment.SetDefine(TEXT("MAX_MODE"), static_cast<uint8>(ELandscapeTexturePatchBlendMode::Max))
215 Вызывает OutEnvironment.SetDefine(TEXT("ALPHA_PATCH_NONE"), static_cast<uint8>(ELandscapeTexturePatchAlphaSourceMode::None))
216 Вызывает OutEnvironment.SetDefine(TEXT("ALPHA_PATCH_INTERNAL_TEXTURE"), static_cast<uint8>(ELandscapeTexturePatchAlphaSourceMode::InternalTexture))
217 Вызывает OutEnvironment.SetDefine(TEXT("ALPHA_PATCH_RENDER_TARGET"), static_cast<uint8>(ELandscapeTexturePatchAlphaSourceMode::TextureBackedRenderTarget))
218 Вызывает OutEnvironment.SetDefine(TEXT("ALPHA_PATCH_TEXTURE_ASSET"), static_cast<uint8>(ELandscapeTexturePatchAlphaSourceMode::TextureAsset))
219 Вызывает OutEnvironment.SetDefine(TEXT("ALPHA_PATCH_SRC_TEXTURE_CHANNEL"), static_cast<uint8>(ELandscapeTexturePatchAlphaSourceMode::SourceTextureChannel))
221 Вызывает OutEnvironment.SetDefine(TEXT("TEXTURE_CHANNEL_R"), static_cast<uint8>(ELandscapeTexturePatchTextureChannel::Red))
222 Вызывает OutEnvironment.SetDefine(TEXT("TEXTURE_CHANNEL_G"), static_cast<uint8>(ELandscapeTexturePatchTextureChannel::Green))
223 Вызывает OutEnvironment.SetDefine(TEXT("TEXTURE_CHANNEL_B"), static_cast<uint8>(ELandscapeTexturePatchTextureChannel::Blue))
224 Вызывает OutEnvironment.SetDefine(TEXT("TEXTURE_CHANNEL_A"), static_cast<uint8>(ELandscapeTexturePatchTextureChannel::Alpha))
225 Вызывает OutEnvironment.SetDefine(TEXT("TEXTURE_CHANNEL_LUM"), static_cast<uint8>(ELandscapeTexturePatchTextureChannel::Luminance))
```

<a id="sym-173591"></a>

## UE::Landscape::FApplyLandscapeTextureWeightPatchPS::AddToRenderGraph

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 228 · function

```
void UE::Landscape::FApplyLandscapeTextureWeightPatchPS::AddToRenderGraph(FRDGEventName && InRDGEventName,FRDGBuilder & GraphBuilder,FParameters * InParameters,const FIntRect & DestinationBounds)
```

AST · строки 228–240

```
230 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
231 Объявляет — TShaderMapRef<FApplyLandscapeTextureWeightPatchPS> PixelShader(ShaderMap);
233 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, ShaderMap, MoveTemp(InRDGEventName), PixelShader, InParameters, DestinationBounds)
```

<a id="sym-173592"></a>

## UE::Landscape::FReinitializeLandscapePatchPS::ShouldCompilePermutation

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 242 · function

```
bool UE::Landscape::FReinitializeLandscapePatchPS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Возвращает результат DoesPlatformSupportEditLayers с аргументами Parameters.Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает DoesPlatformSupportEditLayers(Parameters.Platform)
```

<a id="sym-173593"></a>

## UE::Landscape::FReinitializeLandscapePatchPS::ModifyCompilationEnvironment

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 247 · function

```
void UE::Landscape::FReinitializeLandscapePatchPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 247–252

```
249 Вызывает UE::Landscape::ModifyShaderCompilerEnvironmentForDebug(OutEnvironment)
251 Вызывает OutEnvironment.SetDefine(TEXT("REINITIALIZE_PATCH"), 1)
```

<a id="sym-173594"></a>

## UE::Landscape::FReinitializeLandscapePatchPS::AddToRenderGraph

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.cpp, строка 254 · function

```
void UE::Landscape::FReinitializeLandscapePatchPS::AddToRenderGraph(FRDGBuilder & GraphBuilder,FParameters * InParameters,bool bHeightPatch)
```

AST · строки 254–271

```
256 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
258 Объявляет — FReinitializeLandscapePatchPS::FPermutationDomain PermutationDomain;
259 Вызывает PermutationDomain.Set<FReinitializeLandscapePatchPS::FHeightPatch>(bHeightPatch)
260 Объявляет — TShaderMapRef<FReinitializeLandscapePatchPS> PixelShader(ShaderMap, PermutationDomain);
262 Объявляет — FIntVector DestinationSize = InParameters->RenderTargets[0].GetTexture()->Desc.GetSize();
264 Вызывает FPixelShaderUtils::AddFullscreenPass( GraphBuilder, ShaderMap, RDG_EVENT_NAME("ReinitializeLandscapeTexturePatch"), PixelShader, InParameters, FIntRect(0, 0, DestinationSize.X, DestinationSize.Y))
```

<a id="sym-173595"></a>

## UE::Landscape::FApplyLandscapeTextureHeightPatchPS::DECLARE_GLOBAL_SHADER

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 21 · prototype

```
UE::Landscape::FApplyLandscapeTextureHeightPatchPS::DECLARE_GLOBAL_SHADER(FApplyLandscapeTextureHeightPatchPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-173596"></a>

## UE::Landscape::FApplyLandscapeTextureHeightPatchPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 22 · prototype

```
UE::Landscape::FApplyLandscapeTextureHeightPatchPS::SHADER_USE_PARAMETER_STRUCT(FApplyLandscapeTextureHeightPatchPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-173597"></a>

## UE::Landscape::FApplyLandscapeTextureHeightPatchPS::SHADER_PARAMETER_RDG_TEXTURE_SRV

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 45 · prototype

```
FParameters, UE::Landscape::FApplyLandscapeTextureHeightPatchPS::SHADER_PARAMETER_RDG_TEXTURE_SRV(Texture2D<float4>,InHeightPatch)
```

[Одноимённые определения макроса](macros.md#macro-1783)

<a id="sym-173598"></a>

## UE::Landscape::FApplyLandscapeTextureHeightPatchPS::ModifyCompilationEnvironment

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 81 · prototype

```
void UE::Landscape::FApplyLandscapeTextureHeightPatchPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0174.md#sym-173575)

<a id="sym-173599"></a>

## UE::Landscape::FApplyLandscapeTextureHeightPatchPS::AddToRenderGraph

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 83 · prototype

```
void UE::Landscape::FApplyLandscapeTextureHeightPatchPS::AddToRenderGraph(FRDGEventName && InRDGEventName,FRDGBuilder & GraphBuilder,FParameters * InParameters,const FIntRect & DestinationBounds)
```

[Разбор связанной реализации](symbols-0174.md#sym-173576)

<a id="sym-173600"></a>

## UE::Landscape::ENUM_CLASS_FLAGS

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 89 · prototype

```
UE::Landscape::ENUM_CLASS_FLAGS(FApplyLandscapeTextureHeightPatchPS::EFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-173601"></a>

## UE::Landscape::FOffsetHeightmapPS::DECLARE_GLOBAL_SHADER

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 96 · prototype

```
UE::Landscape::FOffsetHeightmapPS::DECLARE_GLOBAL_SHADER(FOffsetHeightmapPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-173602"></a>

## UE::Landscape::FOffsetHeightmapPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 97 · prototype

```
UE::Landscape::FOffsetHeightmapPS::SHADER_USE_PARAMETER_STRUCT(FOffsetHeightmapPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-173603"></a>

## UE::Landscape::FOffsetHeightmapPS::SHADER_PARAMETER_RDG_TEXTURE_SRV

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 102 · prototype

```
FParameters, UE::Landscape::FOffsetHeightmapPS::SHADER_PARAMETER_RDG_TEXTURE_SRV(Texture2D<float4>,InHeightmap)
```

[Одноимённые определения макроса](macros.md#macro-1783)

<a id="sym-173604"></a>

## UE::Landscape::FOffsetHeightmapPS::ModifyCompilationEnvironment

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 108 · prototype

```
void UE::Landscape::FOffsetHeightmapPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0174.md#sym-173578)

<a id="sym-173605"></a>

## UE::Landscape::FOffsetHeightmapPS::AddToRenderGraph

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 110 · prototype

```
void UE::Landscape::FOffsetHeightmapPS::AddToRenderGraph(FRDGBuilder & GraphBuilder,FParameters * InParameters)
```

[Разбор связанной реализации](symbols-0174.md#sym-173579)

<a id="sym-173606"></a>

## UE::Landscape::FConvertToNativeLandscapePatchPS::DECLARE_GLOBAL_SHADER

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 121 · prototype

```
UE::Landscape::FConvertToNativeLandscapePatchPS::DECLARE_GLOBAL_SHADER(FConvertToNativeLandscapePatchPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-173607"></a>

## UE::Landscape::FConvertToNativeLandscapePatchPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 122 · prototype

```
UE::Landscape::FConvertToNativeLandscapePatchPS::SHADER_USE_PARAMETER_STRUCT(FConvertToNativeLandscapePatchPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-173608"></a>

## UE::Landscape::FConvertToNativeLandscapePatchPS::SHADER_PARAMETER_RDG_TEXTURE_SRV

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 127 · prototype

```
FParameters, UE::Landscape::FConvertToNativeLandscapePatchPS::SHADER_PARAMETER_RDG_TEXTURE_SRV(Texture2D<float4>,InHeightmap)
```

[Одноимённые определения макроса](macros.md#macro-1783)

<a id="sym-173609"></a>

## UE::Landscape::FConvertToNativeLandscapePatchPS::ModifyCompilationEnvironment

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 135 · prototype

```
void UE::Landscape::FConvertToNativeLandscapePatchPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0174.md#sym-173584)

<a id="sym-173610"></a>

## UE::Landscape::FConvertToNativeLandscapePatchPS::AddToRenderGraph

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 137 · prototype

```
void UE::Landscape::FConvertToNativeLandscapePatchPS::AddToRenderGraph(FRDGBuilder & GraphBuilder,FRDGTextureRef SourceTexture,FRDGTextureRef DestinationTexture,const FLandscapeHeightPatchConvertToNativeParams & Params)
```

[Разбор связанной реализации](symbols-0174.md#sym-173585)

<a id="sym-173611"></a>

## UE::Landscape::FConvertBackFromNativeLandscapePatchPS::DECLARE_GLOBAL_SHADER

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 147 · prototype

```
UE::Landscape::FConvertBackFromNativeLandscapePatchPS::DECLARE_GLOBAL_SHADER(FConvertBackFromNativeLandscapePatchPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-173612"></a>

## UE::Landscape::FConvertBackFromNativeLandscapePatchPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 148 · prototype

```
UE::Landscape::FConvertBackFromNativeLandscapePatchPS::SHADER_USE_PARAMETER_STRUCT(FConvertBackFromNativeLandscapePatchPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-173613"></a>

## UE::Landscape::FConvertBackFromNativeLandscapePatchPS::SHADER_PARAMETER_RDG_TEXTURE_SRV

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 153 · prototype

```
FParameters, UE::Landscape::FConvertBackFromNativeLandscapePatchPS::SHADER_PARAMETER_RDG_TEXTURE_SRV(Texture2D<float4>,InHeightmap)
```

[Одноимённые определения макроса](macros.md#macro-1783)

<a id="sym-173614"></a>

## UE::Landscape::FConvertBackFromNativeLandscapePatchPS::ModifyCompilationEnvironment

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 161 · prototype

```
void UE::Landscape::FConvertBackFromNativeLandscapePatchPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0174.md#sym-173587)

<a id="sym-173615"></a>

## UE::Landscape::FConvertBackFromNativeLandscapePatchPS::AddToRenderGraph

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 163 · prototype

```
void UE::Landscape::FConvertBackFromNativeLandscapePatchPS::AddToRenderGraph(FRDGBuilder & GraphBuilder,FRDGTextureRef SourceTexture,FRDGTextureRef DestinationTexture,const FLandscapeHeightPatchConvertToNativeParams & Params)
```

[Разбор связанной реализации](symbols-0174.md#sym-173588)

<a id="sym-173616"></a>

## UE::Landscape::FApplyLandscapeTextureWeightPatchPS::DECLARE_GLOBAL_SHADER

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 169 · prototype

```
UE::Landscape::FApplyLandscapeTextureWeightPatchPS::DECLARE_GLOBAL_SHADER(FApplyLandscapeTextureWeightPatchPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-173617"></a>

## UE::Landscape::FApplyLandscapeTextureWeightPatchPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 170 · prototype

```
UE::Landscape::FApplyLandscapeTextureWeightPatchPS::SHADER_USE_PARAMETER_STRUCT(FApplyLandscapeTextureWeightPatchPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-173618"></a>

## UE::Landscape::FApplyLandscapeTextureWeightPatchPS::SHADER_PARAMETER_RDG_TEXTURE_SRV

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 189 · prototype

```
FParameters, UE::Landscape::FApplyLandscapeTextureWeightPatchPS::SHADER_PARAMETER_RDG_TEXTURE_SRV(Texture2D<float4>,InWeightPatch)
```

[Одноимённые определения макроса](macros.md#macro-1783)

<a id="sym-173619"></a>

## UE::Landscape::FApplyLandscapeTextureWeightPatchPS::ModifyCompilationEnvironment

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 219 · prototype

```
void UE::Landscape::FApplyLandscapeTextureWeightPatchPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0174.md#sym-173590)

<a id="sym-173620"></a>

## UE::Landscape::FApplyLandscapeTextureWeightPatchPS::AddToRenderGraph

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 221 · prototype

```
void UE::Landscape::FApplyLandscapeTextureWeightPatchPS::AddToRenderGraph(FRDGEventName && InRDGEventName,FRDGBuilder & GraphBuilder,FParameters * InParameters,const FIntRect & DestinationBounds)
```

[Разбор связанной реализации](symbols-0174.md#sym-173591)

<a id="sym-173621"></a>

## UE::Landscape::ENUM_CLASS_FLAGS

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 227 · prototype

```
UE::Landscape::ENUM_CLASS_FLAGS(FApplyLandscapeTextureWeightPatchPS::EFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-173622"></a>

## UE::Landscape::FReinitializeLandscapePatchPS::DECLARE_GLOBAL_SHADER

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 231 · prototype

```
UE::Landscape::FReinitializeLandscapePatchPS::DECLARE_GLOBAL_SHADER(FReinitializeLandscapePatchPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-173623"></a>

## UE::Landscape::FReinitializeLandscapePatchPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 232 · prototype

```
UE::Landscape::FReinitializeLandscapePatchPS::SHADER_USE_PARAMETER_STRUCT(FReinitializeLandscapePatchPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-173624"></a>

## UE::Landscape::FReinitializeLandscapePatchPS::SHADER_PARAMETER_RDG_TEXTURE_SRV

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 240 · prototype

```
FParameters, UE::Landscape::FReinitializeLandscapePatchPS::SHADER_PARAMETER_RDG_TEXTURE_SRV(Texture2D<float4>,InSource)
```

[Одноимённые определения макроса](macros.md#macro-1783)

<a id="sym-173625"></a>

## UE::Landscape::FReinitializeLandscapePatchPS::ModifyCompilationEnvironment

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 248 · prototype

```
void UE::Landscape::FReinitializeLandscapePatchPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0174.md#sym-173593)

<a id="sym-173626"></a>

## UE::Landscape::FReinitializeLandscapePatchPS::AddToRenderGraph

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 250 · prototype

```
void UE::Landscape::FReinitializeLandscapePatchPS::AddToRenderGraph(FRDGBuilder & GraphBuilder,FParameters * InParameters,bool bHeightPatch)
```

[Разбор связанной реализации](symbols-0174.md#sym-173594)

<a id="sym-173627"></a>

## UE::Landscape::FSimpleTextureCopyPS::DECLARE_GLOBAL_SHADER

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 260 · prototype

```
UE::Landscape::FSimpleTextureCopyPS::DECLARE_GLOBAL_SHADER(FSimpleTextureCopyPS)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-173628"></a>

## UE::Landscape::FSimpleTextureCopyPS::SHADER_USE_PARAMETER_STRUCT

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 261 · prototype

```
UE::Landscape::FSimpleTextureCopyPS::SHADER_USE_PARAMETER_STRUCT(FSimpleTextureCopyPS,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-173629"></a>

## UE::Landscape::FSimpleTextureCopyPS::SHADER_PARAMETER_RDG_TEXTURE_SRV

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 266 · prototype

```
FParameters, UE::Landscape::FSimpleTextureCopyPS::SHADER_PARAMETER_RDG_TEXTURE_SRV(Texture2D<float4>,InSource)
```

[Одноимённые определения макроса](macros.md#macro-1783)

<a id="sym-173630"></a>

## UE::Landscape::FSimpleTextureCopyPS::ModifyCompilationEnvironment

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 273 · prototype

```
void UE::Landscape::FSimpleTextureCopyPS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & InParameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-0174.md#sym-173581)

<a id="sym-173631"></a>

## UE::Landscape::FSimpleTextureCopyPS::AddToRenderGraph

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Private/LandscapeTexturePatchPS.h, строка 275 · prototype

```
void UE::Landscape::FSimpleTextureCopyPS::AddToRenderGraph(FRDGBuilder & GraphBuilder,FRDGTextureRef SourceTexture,FRDGTextureRef DestinationTexture)
```

[Разбор связанной реализации](symbols-0174.md#sym-173582)

<a id="sym-173632"></a>

## ULandscapeCircleHeightPatch::GetRendererStateInfo

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeCircleHeightPatch.h, строка 32 · prototype

```
void ULandscapeCircleHeightPatch::GetRendererStateInfo(const UE::Landscape::EditLayers::FMergeContext * InMergeContext,UE::Landscape::EditLayers::FEditLayerTargetTypeState & OutSupportedTargetTypeState,UE::Landscape::EditLayers::FEditLayerTargetTypeState & OutEnabledTargetTypeState,TArray<UE::Landscape::EditLayers::FTargetLayerGroup> & OutTargetLayerGroups) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173323)

Комментарий исходника

```
ILandscapeEditLayerRenderer, via ULandscapePatchComponent
```

<a id="sym-173633"></a>

## ULandscapeCircleHeightPatch::GetEditLayerRendererDebugName

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeCircleHeightPatch.h, строка 36 · prototype

```
FString ULandscapeCircleHeightPatch::GetEditLayerRendererDebugName() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173324)

<a id="sym-173634"></a>

## ULandscapeCircleHeightPatch::GetRenderItems

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeCircleHeightPatch.h, строка 37 · prototype

```
TArray<UE::Landscape::EditLayers::FEditLayerRenderItem> ULandscapeCircleHeightPatch::GetRenderItems(const UE::Landscape::EditLayers::FMergeContext * InMergeContext) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173325)

<a id="sym-173635"></a>

## ULandscapeCircleHeightPatch::GetRenderFlags

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeCircleHeightPatch.h, строка 38 · prototype

```
UE::Landscape::EditLayers::ERenderFlags ULandscapeCircleHeightPatch::GetRenderFlags(const UE::Landscape::EditLayers::FMergeContext * InMergeContext) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173317)

<a id="sym-173636"></a>

## ULandscapeCircleHeightPatch::CanGroupRenderLayerWith

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeCircleHeightPatch.h, строка 39 · prototype

```
bool ULandscapeCircleHeightPatch::CanGroupRenderLayerWith(TScriptInterface<ILandscapeEditLayerRenderer> InOtherRenderer) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173318)

<a id="sym-173637"></a>

## ULandscapeCircleHeightPatch::RenderLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeCircleHeightPatch.h, строка 40 · prototype

```
bool ULandscapeCircleHeightPatch::RenderLayer(UE::Landscape::EditLayers::FRenderParams & RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

[Разбор связанной реализации](symbols-0174.md#sym-173319)

<a id="sym-173638"></a>

## ULandscapeCircleHeightPatch::BlendLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeCircleHeightPatch.h, строка 41 · prototype

```
void ULandscapeCircleHeightPatch::BlendLayer(UE::Landscape::EditLayers::FRenderParams & RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

[Разбор связанной реализации](symbols-0174.md#sym-173320)

<a id="sym-173639"></a>

## ULandscapeCircleHeightPatch::CanAffectHeightmap

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeCircleHeightPatch.h, строка 44 · function

```
bool ULandscapeCircleHeightPatch::CanAffectHeightmap() const
```

Возвращает результат применения оператора ! к bEditVisibility.

AST · строки 44–44

```
44 Возвращает !bEditVisibility
```

<a id="sym-173640"></a>

## ULandscapeCircleHeightPatch::CanAffectVisibilityLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeCircleHeightPatch.h, строка 45 · function

```
bool ULandscapeCircleHeightPatch::CanAffectVisibilityLayer() const
```

AST · строки 45–45

```
45 Возвращает bEditVisibility
```

<a id="sym-173641"></a>

## ULandscapeCircleHeightPatch::OnComponentCreated

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeCircleHeightPatch.h, строка 48 · prototype

```
void ULandscapeCircleHeightPatch::OnComponentCreated()
```

[Разбор связанной реализации](symbols-0174.md#sym-173316)

Комментарий исходника

```
UActorComponent
```

<a id="sym-173642"></a>

## ULandscapeCircleHeightPatch::ApplyCirclePatch

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeCircleHeightPatch.h, строка 70 · prototype

```
bool ULandscapeCircleHeightPatch::ApplyCirclePatch(UE::Landscape::EditLayers::FRenderParams * RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder,bool bIsVisibilityLayer,FTextureResource * InMergedLandscapeTextureResource,int32 LandscapeTextureSliceIndex,const FIntPoint & DestinationResolution,const FTransform & HeightmapCoordsToWorld,ERHIAccess OutputAccess=ERHIAccess::None)
```

[Разбор связанной реализации](symbols-0174.md#sym-173321)

<a id="sym-173643"></a>

## ULandscapePatchComponent::ULandscapePatchComponent

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 53 · prototype

```
ULandscapePatchComponent::ULandscapePatchComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0174.md#sym-173342)

<a id="sym-173644"></a>

## ULandscapePatchComponent::CanAffectHeightmap

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 62 · function

```
bool ULandscapePatchComponent::CanAffectHeightmap() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–62

```
62 Возвращает false
```

<a id="sym-173645"></a>

## ULandscapePatchComponent::CanAffectWeightmap

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 63 · function

```
bool ULandscapePatchComponent::CanAffectWeightmap() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-173646"></a>

## ULandscapePatchComponent::CanAffectWeightmapLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 64 · function

```
bool ULandscapePatchComponent::CanAffectWeightmapLayer(const FName & InLayerName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 64–64

```
64 Возвращает false
```

<a id="sym-173647"></a>

## ULandscapePatchComponent::CanAffectVisibilityLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 65 · function

```
bool ULandscapePatchComponent::CanAffectVisibilityLayer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–65

```
65 Возвращает false
```

<a id="sym-173648"></a>

## ULandscapePatchComponent::CanAffectLandscape

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 67 · function

```
bool ULandscapePatchComponent::CanAffectLandscape() const
```

AST · строки 67–67

```
67 Возвращает CanAffectHeightmap() || CanAffectWeightmap() || CanAffectVisibilityLayer()
```

<a id="sym-173649"></a>

## ULandscapePatchComponent::AffectsHeightmap

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 70 · function

```
bool ULandscapePatchComponent::AffectsHeightmap() const
```

AST · строки 70–70

```
70 Возвращает IsEnabled() && CanAffectHeightmap()
```

<a id="sym-173650"></a>

## ULandscapePatchComponent::AffectsWeightmap

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 71 · function

```
bool ULandscapePatchComponent::AffectsWeightmap() const
```

AST · строки 71–71

```
71 Возвращает IsEnabled() && CanAffectWeightmap()
```

<a id="sym-173651"></a>

## ULandscapePatchComponent::AffectsWeightmapLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 72 · function

```
bool ULandscapePatchComponent::AffectsWeightmapLayer(const FName & InLayerName) const
```

AST · строки 72–72

```
72 Возвращает IsEnabled() && CanAffectWeightmapLayer(InLayerName)
```

<a id="sym-173652"></a>

## ULandscapePatchComponent::AffectsVisibilityLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 73 · function

```
bool ULandscapePatchComponent::AffectsVisibilityLayer() const
```

AST · строки 73–73

```
73 Возвращает IsEnabled() && CanAffectVisibilityLayer()
```

<a id="sym-173653"></a>

## ULandscapePatchComponent::GetRenderDependencies

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 76 · function

```
void ULandscapePatchComponent::GetRenderDependencies(TSet<UObject * > & OutDependencies) const
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-173654"></a>

## ULandscapePatchComponent::RequestLandscapeUpdate

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 79 · prototype

```
void ULandscapePatchComponent::RequestLandscapeUpdate(bool bInUserTriggeredUpdate=false)
```

[Разбор связанной реализации](symbols-0174.md#sym-173365)

<a id="sym-173655"></a>

## ULandscapePatchComponent::SetIsEnabled

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 86 · prototype

```
void ULandscapePatchComponent::SetIsEnabled(bool bEnabledIn)
```

[Разбор связанной реализации](symbols-0174.md#sym-173343)

Комментарий исходника

```
Allows the patch to be disabled, so that it no longer affects the landscape. This can be useful
when deleting the patch is undesirable, usually when the disabling is temporary.
```

<a id="sym-173656"></a>

## ULandscapePatchComponent::IsEnabled

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 92 · function

```
bool ULandscapePatchComponent::IsEnabled() const
```

AST · строки 92–92

```
92 Возвращает bIsEnabled
```

<a id="sym-173657"></a>

## ULandscapePatchComponent::GetPriority

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 95 · function

```
double ULandscapePatchComponent::GetPriority() const
```

AST · строки 95–95

```
95 Возвращает Priority
```

<a id="sym-173658"></a>

## ULandscapePatchComponent::SetPriority

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 98 · prototype

```
void ULandscapePatchComponent::SetPriority(double PriorityIn)
```

[Разбор связанной реализации](symbols-0174.md#sym-173375)

<a id="sym-173659"></a>

## ULandscapePatchComponent::GetEditLayerGuid

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 101 · function

```
FGuid ULandscapePatchComponent::GetEditLayerGuid() const
```

AST · строки 101–101

```
101 Возвращает EditLayerGuid
```

<a id="sym-173660"></a>

## ULandscapePatchComponent::SetEditLayerGuid

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 104 · prototype

```
void ULandscapePatchComponent::SetEditLayerGuid(const FGuid & GuidIn)
```

[Разбор связанной реализации](symbols-0174.md#sym-173376)

<a id="sym-173661"></a>

## ULandscapePatchComponent::AssignToLandscape

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 114 · prototype

```
bool ULandscapePatchComponent::AssignToLandscape(ALandscape * InLandscape,const FName & InEditLayerName)
```

[Разбор связанной реализации](symbols-0174.md#sym-173377)

Комментарий исходника

```
Tries to assign the patch to the landscape 
@param InLandscape Landscape actor on which the patch component should be applied. Passing an null actor will un-assign the patch component from any landscape
@param InEditLayerName Name of the edit layer on which the patch component should be assigned. The layer name has to be present on the landscape and it has to be a Landscape Patch Edit Layer for this to succeed
@return true if the patch was successfully assigned (or un-assigned) to (from) the landscape's edit layer
```

<a id="sym-173662"></a>

## ULandscapePatchComponent::GetFullNameHash

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 120 · prototype

```
uint32 ULandscapePatchComponent::GetFullNameHash() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173378)

Комментарий исходника

```
Returns the result of GetTypeHash(GetFullName()) for this component. Useful for quick deterministic
(though not lexical) ordering of same-priority patches.
```

<a id="sym-173663"></a>

## ULandscapePatchComponent::GetLandscapeHeightmapCoordsToWorld

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 123 · prototype

```
FTransform ULandscapePatchComponent::GetLandscapeHeightmapCoordsToWorld() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173380)

<a id="sym-173664"></a>

## ULandscapePatchComponent::GetLandscape

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 126 · function

```
ALandscape * ULandscapePatchComponent::GetLandscape() const
```

Возвращает результат Landscape.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает Landscape.Get()
```

<a id="sym-173665"></a>

## ULandscapePatchComponent::SetLandscape

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 129 · prototype

```
void ULandscapePatchComponent::SetLandscape(ALandscape * NewLandscape)
```

[Разбор связанной реализации](symbols-0174.md#sym-173361)

<a id="sym-173666"></a>

## ULandscapePatchComponent::SetPatchManager

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 133 · prototype

```
void ULandscapePatchComponent::SetPatchManager(ADEPRECATED_LandscapePatchManager * NewPatchManager)
```

[Разбор связанной реализации](symbols-0174.md#sym-173362)

<a id="sym-173667"></a>

## ULandscapePatchComponent::GetPatchManager

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 137 · prototype

```
ADEPRECATED_LandscapePatchManager * ULandscapePatchComponent::GetPatchManager() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173364)

<a id="sym-173668"></a>

## ULandscapePatchComponent::IsPatchInWorld

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 140 · prototype

```
bool ULandscapePatchComponent::IsPatchInWorld() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173366)

Комментарий исходника

```
Verifies that we're not an archetype or trash or in an invalid world
```

<a id="sym-173669"></a>

## ULandscapePatchComponent::FixBindings

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 149 · prototype

```
void ULandscapePatchComponent::FixBindings()
```

[Разбор связанной реализации](symbols-0174.md#sym-173373)

Комментарий исходника

```
Cleanup method that can be used to fix the patch's binding to a landscape. An arbitrary landscape
will be bound to if no guid, or no landscape is set on the patch.
```

<a id="sym-173670"></a>

## ULandscapePatchComponent::NotifyOfBoundLayerDeletion

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 152 · prototype

```
void ULandscapePatchComponent::NotifyOfBoundLayerDeletion(ULandscapePatchEditLayer * LayerIn)
```

[Разбор связанной реализации](symbols-0174.md#sym-173374)

Комментарий исходника

```
Allows the patch to update its UI and cached pointer
```

<a id="sym-173671"></a>

## ULandscapePatchComponent::OnUpdateTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 155 · prototype

```
void ULandscapePatchComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-0174.md#sym-173357)

Комментарий исходника

```
USceneComponent
```

<a id="sym-173672"></a>

## ULandscapePatchComponent::CheckForErrors

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 158 · prototype

```
void ULandscapePatchComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-0174.md#sym-173344)

Комментарий исходника

```
UActorComponent
```

<a id="sym-173673"></a>

## ULandscapePatchComponent::OnComponentCreated

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 159 · prototype

```
void ULandscapePatchComponent::OnComponentCreated()
```

[Разбор связанной реализации](symbols-0174.md#sym-173350)

<a id="sym-173674"></a>

## ULandscapePatchComponent::OnComponentDestroyed

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 160 · prototype

```
void ULandscapePatchComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0174.md#sym-173353)

<a id="sym-173675"></a>

## ULandscapePatchComponent::OnRegister

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 161 · prototype

```
void ULandscapePatchComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0174.md#sym-173354)

<a id="sym-173676"></a>

## ULandscapePatchComponent::GetActorDescProperties

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 162 · prototype

```
void ULandscapePatchComponent::GetActorDescProperties(FPropertyPairsMap & PropertyPairsMap) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173355)

<a id="sym-173677"></a>

## ULandscapePatchComponent::GetComponentInstanceData

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 163 · prototype

```
TStructOnScope<FActorComponentInstanceData> ULandscapePatchComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173356)

<a id="sym-173678"></a>

## ULandscapePatchComponent::PostEditChangeProperty

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 166 · prototype

```
void ULandscapePatchComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0174.md#sym-173358)

Комментарий исходника

```
UObject
```

<a id="sym-173679"></a>

## ULandscapePatchComponent::IsPostLoadThreadSafe

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 167 · function

```
bool ULandscapePatchComponent::IsPostLoadThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 167–167

```
167 Возвращает true
```

<a id="sym-173680"></a>

## ULandscapePatchComponent::PostLoad

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 168 · prototype

```
void ULandscapePatchComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0174.md#sym-173351)

<a id="sym-173681"></a>

## ULandscapePatchComponent::PostEditUndo

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 169 · prototype

```
void ULandscapePatchComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-0174.md#sym-173352)

<a id="sym-173682"></a>

## ULandscapePatchComponent::IsEditorOnly

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 171 · function

```
bool ULandscapePatchComponent::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 171–171

```
171 Возвращает true
```

<a id="sym-173683"></a>

## ULandscapePatchComponent::NeedsLoadForClient

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 172 · function

```
bool ULandscapePatchComponent::NeedsLoadForClient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 172–172

```
172 Возвращает false
```

<a id="sym-173684"></a>

## ULandscapePatchComponent::NeedsLoadForServer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 173 · function

```
bool ULandscapePatchComponent::NeedsLoadForServer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 173–173

```
173 Возвращает false
```

<a id="sym-173685"></a>

## ULandscapePatchComponent::GetBoundEditLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 177 · function

```
ULandscapePatchEditLayer * ULandscapePatchComponent::GetBoundEditLayer() const
```

Возвращает результат EditLayer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–177

```
177 Возвращает EditLayer.Get()
```

<a id="sym-173686"></a>

## ULandscapePatchComponent::GetLayerOptions

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 233 · prototype

```
const TArray<FString> ULandscapePatchComponent::GetLayerOptions()
```

[Разбор связанной реализации](symbols-0174.md#sym-173379)

Комментарий исходника

```
~ Gives a drop down for edit layer names depending on the set landscape. Can't be editor only to be used in GetOptions
```

<a id="sym-173687"></a>

## ULandscapePatchComponent::BindToEditLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 240 · prototype

```
bool ULandscapePatchComponent::BindToEditLayer(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-0174.md#sym-173368)

<a id="sym-173688"></a>

## ULandscapePatchComponent::ResetEditLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 241 · prototype

```
void ULandscapePatchComponent::ResetEditLayer()
```

[Разбор связанной реализации](symbols-0174.md#sym-173369)

<a id="sym-173689"></a>

## ULandscapePatchComponent::BindToLandscape

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 242 · prototype

```
bool ULandscapePatchComponent::BindToLandscape(ALandscape * LandscapeIn)
```

[Разбор связанной реализации](symbols-0174.md#sym-173370)

<a id="sym-173690"></a>

## ULandscapePatchComponent::BindToAnyLandscape

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 243 · prototype

```
bool ULandscapePatchComponent::BindToAnyLandscape()
```

[Разбор связанной реализации](symbols-0174.md#sym-173371)

<a id="sym-173691"></a>

## ULandscapePatchComponent::UpdateEditLayerFromDetailPanelLayerName

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 244 · prototype

```
void ULandscapePatchComponent::UpdateEditLayerFromDetailPanelLayerName()
```

[Разбор связанной реализации](symbols-0174.md#sym-173372)

<a id="sym-173692"></a>

## ULandscapePatchComponent::IsPatchPreview

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 247 · prototype

```
bool ULandscapePatchComponent::IsPatchPreview()
```

[Разбор связанной реализации](symbols-0174.md#sym-173363)

Комментарий исходника

```
Tells us whether the patch is attached to an actor that is being dragged around as an editor preview
```

<a id="sym-173693"></a>

## ULandscapePatchComponent::ResetWarnings

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 253 · prototype

```
void ULandscapePatchComponent::ResetWarnings()
```

[Разбор связанной реализации](symbols-0174.md#sym-173367)

<a id="sym-173694"></a>

## ULandscapePatchComponent::ApplyComponentInstanceData

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 257 · prototype

```
void ULandscapePatchComponent::ApplyComponentInstanceData(struct FLandscapePatchComponentInstanceData * ComponentInstanceData,ECacheApplyPhase CacheApplyPhase)
```

[Разбор связанной реализации](symbols-0174.md#sym-173360)

<a id="sym-173695"></a>

## FLandscapePatchComponentInstanceData::FLandscapePatchComponentInstanceData

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 269 · prototype

```
FLandscapePatchComponentInstanceData::FLandscapePatchComponentInstanceData()
```

Явное объявление · строки 269–269

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-173696"></a>

## FLandscapePatchComponentInstanceData::FLandscapePatchComponentInstanceData

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 270 · prototype

```
FLandscapePatchComponentInstanceData::FLandscapePatchComponentInstanceData(const ULandscapePatchComponent * SourceComponent)
```

[Разбор связанной реализации](symbols-0174.md#sym-173359)

<a id="sym-173697"></a>

## FLandscapePatchComponentInstanceData::FLandscapePatchComponentInstanceData

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 274 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FLandscapePatchComponentInstanceData::FLandscapePatchComponentInstanceData(const FLandscapePatchComponentInstanceData &)
```

Явное объявление · строки 274–274

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-173698"></a>

## FLandscapePatchComponentInstanceData::FLandscapePatchComponentInstanceData

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 275 · prototype

```
FLandscapePatchComponentInstanceData::FLandscapePatchComponentInstanceData(FLandscapePatchComponentInstanceData &&)
```

Явное объявление · строки 275–275

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-173699"></a>

## FLandscapePatchComponentInstanceData::operator =

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 276 · prototype

```
FLandscapePatchComponentInstanceData & FLandscapePatchComponentInstanceData::operator =(const FLandscapePatchComponentInstanceData &)
```

Явное объявление · строки 276–276

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-173700"></a>

## FLandscapePatchComponentInstanceData::operator =

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 277 · prototype

```
FLandscapePatchComponentInstanceData & FLandscapePatchComponentInstanceData::operator =(FLandscapePatchComponentInstanceData &&)
```

Явное объявление · строки 277–277

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-173701"></a>

## FLandscapePatchComponentInstanceData::~FLandscapePatchComponentInstanceData

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 280 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FLandscapePatchComponentInstanceData::~FLandscapePatchComponentInstanceData()
```

Явное объявление · строки 280–280

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-173702"></a>

## FLandscapePatchComponentInstanceData::ContainsData

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 282 · function

```
bool FLandscapePatchComponentInstanceData::ContainsData() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 282–285

```
284 Возвращает true
```

<a id="sym-173703"></a>

## FLandscapePatchComponentInstanceData::ApplyToComponent

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchComponent.h, строка 287 · function

```
void FLandscapePatchComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 287–293

```
289 Ветка препроцессора — #if WITH_EDITOR
290   Вызывает Super::ApplyToComponent(Component, CacheApplyPhase)
291   Вызывает CastChecked<ULandscapePatchComponent>(Component)->ApplyComponentInstanceData(this, CacheApplyPhase)
```

<a id="sym-173704"></a>

## ULandscapePatchEditLayer::RegisterPatchForEditLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchEditLayer.h, строка 28 · prototype

```
void ULandscapePatchEditLayer::RegisterPatchForEditLayer(ULandscapePatchComponent * Patch)
```

[Разбор связанной реализации](symbols-0174.md#sym-173383)

Комментарий исходника

```
Must be called by patches on this layer to let the layer know that the patch is pointing
 to it via its layer guid.
```

<a id="sym-173705"></a>

## ULandscapePatchEditLayer::NotifyOfPatchRemoval

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchEditLayer.h, строка 34 · prototype

```
void ULandscapePatchEditLayer::NotifyOfPatchRemoval(ULandscapePatchComponent * Patch)
```

[Разбор связанной реализации](symbols-0174.md#sym-173384)

Комментарий исходника

```
Should be called to notify the edit layer when a patch is destroyed or changes its edit layer guid
 away from this layer.
```

<a id="sym-173706"></a>

## ULandscapePatchEditLayer::NotifyOfPriorityChange

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchEditLayer.h, строка 39 · prototype

```
void ULandscapePatchEditLayer::NotifyOfPriorityChange(ULandscapePatchComponent * Patch)
```

[Разбор связанной реализации](symbols-0174.md#sym-173385)

Комментарий исходника

```
Should be called to notify the edit layer when a patch priority changes.
```

<a id="sym-173707"></a>

## ULandscapePatchEditLayer::GetHighestPatchPriority

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchEditLayer.h, строка 44 · prototype

```
double ULandscapePatchEditLayer::GetHighestPatchPriority()
```

[Разбор связанной реализации](symbols-0174.md#sym-173390)

Комментарий исходника

```
Returns the highest known patch priority, or PATCH_PRIORITY_BASE if none are higher.
```

<a id="sym-173708"></a>

## ULandscapePatchEditLayer::RequestLandscapeUpdate

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchEditLayer.h, строка 46 · prototype

```
void ULandscapePatchEditLayer::RequestLandscapeUpdate(bool bInUserTriggered=false)
```

[Разбор связанной реализации](symbols-0174.md#sym-173396)

<a id="sym-173709"></a>

## ULandscapePatchEditLayer::SupportsTargetType

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchEditLayer.h, строка 52 · prototype

```
bool ULandscapePatchEditLayer::SupportsTargetType(ELandscapeToolTargetType InType) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173393)

Комментарий исходника

```
ULandscapeEditLayerBase
```

<a id="sym-173710"></a>

## ULandscapePatchEditLayer::NeedsPersistentTextures

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchEditLayer.h, строка 53 · function

```
bool ULandscapePatchEditLayer::NeedsPersistentTextures() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-173711"></a>

## ULandscapePatchEditLayer::SupportsMultiple

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchEditLayer.h, строка 54 · function

```
bool ULandscapePatchEditLayer::SupportsMultiple() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-173712"></a>

## ULandscapePatchEditLayer::GetDefaultName

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchEditLayer.h, строка 55 · function

```
FString ULandscapePatchEditLayer::GetDefaultName() const
```

Возвращает результат TEXT с аргументами "Patches". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает TEXT("Patches")
```

<a id="sym-173713"></a>

## ULandscapePatchEditLayer::GetRenderDependencies

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchEditLayer.h, строка 56 · prototype

```
void ULandscapePatchEditLayer::GetRenderDependencies(TSet<UObject * > & OutDependencies) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173391)

<a id="sym-173714"></a>

## ULandscapePatchEditLayer::OnLayerRemoved

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchEditLayer.h, строка 57 · prototype

```
void ULandscapePatchEditLayer::OnLayerRemoved()
```

[Разбор связанной реализации](symbols-0174.md#sym-173392)

<a id="sym-173715"></a>

## ULandscapePatchEditLayer::GetEditLayerRendererStates

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchEditLayer.h, строка 63 · prototype

```
TArray<FEditLayerRendererState> ULandscapePatchEditLayer::GetEditLayerRendererStates(const UE::Landscape::EditLayers::FMergeContext * InMergeContext)
```

Комментарий исходника

```
IEditLayerRendererProvider
```

<a id="sym-173716"></a>

## ULandscapePatchEditLayer::PostEditUndo

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchEditLayer.h, строка 66 · prototype

```
void ULandscapePatchEditLayer::PostEditUndo()
```

[Разбор связанной реализации](symbols-0174.md#sym-173395)

Комментарий исходника

```
UObject
```

<a id="sym-173717"></a>

## ULandscapePatchEditLayer::UpdatePatchList

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchEditLayer.h, строка 89 · prototype

```
void ULandscapePatchEditLayer::UpdatePatchList()
```

[Разбор связанной реализации](symbols-0174.md#sym-173388)

<a id="sym-173718"></a>

## ULandscapePatchEditLayer::UpdatePatchListIfDirty

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchEditLayer.h, строка 90 · prototype

```
void ULandscapePatchEditLayer::UpdatePatchListIfDirty()
```

[Разбор связанной реализации](symbols-0174.md#sym-173386)

<a id="sym-173719"></a>

## ULandscapePatchEditLayer::UpdateHighestKnownPriority

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchEditLayer.h, строка 91 · prototype

```
void ULandscapePatchEditLayer::UpdateHighestKnownPriority()
```

[Разбор связанной реализации](symbols-0174.md#sym-173387)

<a id="sym-173720"></a>

## ULandscapePatchEditLayer::ShouldPatchBeIncludedInList

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchEditLayer.h, строка 93 · prototype

```
bool ULandscapePatchEditLayer::ShouldPatchBeIncludedInList(const ULandscapePatchComponent * Patch) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173397)

<a id="sym-173721"></a>

## ULandscapePatchEditLayer::GetInsertionIndex

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchEditLayer.h, строка 94 · prototype

```
int32 ULandscapePatchEditLayer::GetInsertionIndex(ULandscapePatchComponent * Patch,bool & bFoundInvalidPatchOut) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173398)

<a id="sym-173722"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchLogging.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLandscapePatch,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-173723"></a>

## ADEPRECATED_LandscapePatchManager::ADEPRECATED_LandscapePatchManager

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 27 · prototype

```
ADEPRECATED_LandscapePatchManager::ADEPRECATED_LandscapePatchManager(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0174.md#sym-173401)

<a id="sym-173724"></a>

## ADEPRECATED_LandscapePatchManager::GetEditLayerRendererStates

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 32 · function

```
TArray<UE::Landscape::EditLayers::FEditLayerRendererState> ADEPRECATED_LandscapePatchManager::GetEditLayerRendererStates(const UE::Landscape::EditLayers::FMergeContext * InMergeContext)
```

AST · строки 32–35

```
34 Возвращает {}
```

<a id="sym-173725"></a>

## ADEPRECATED_LandscapePatchManager::GetRendererStateInfo

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 39 · function

```
void ADEPRECATED_LandscapePatchManager::GetRendererStateInfo(const UE::Landscape::EditLayers::FMergeContext * InMergeContext,UE::Landscape::EditLayers::FEditLayerTargetTypeState & OutSupportedTargetTypeState,UE::Landscape::EditLayers::FEditLayerTargetTypeState & OutEnabledTargetTypeState,TArray<UE::Landscape::EditLayers::FTargetLayerGroup> & OutTargetLayerGroups) const
```

AST · строки 39–43

```
43 Пустое тело функции.
```

<a id="sym-173726"></a>

## ADEPRECATED_LandscapePatchManager::GetRenderItems

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 46 · function

```
TArray<UE::Landscape::EditLayers::FEditLayerRenderItem> ADEPRECATED_LandscapePatchManager::GetRenderItems(const UE::Landscape::EditLayers::FMergeContext * InMergeContext) const
```

AST · строки 46–49

```
48 Возвращает {}
```

<a id="sym-173727"></a>

## ADEPRECATED_LandscapePatchManager::RenderLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 52 · function

```
bool ADEPRECATED_LandscapePatchManager::RenderLayer(UE::Landscape::EditLayers::FRenderParams & RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–55

```
54 Возвращает false
```

<a id="sym-173728"></a>

## ADEPRECATED_LandscapePatchManager::SupportsBlueprintBrushTool

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 58 · function

```
bool ADEPRECATED_LandscapePatchManager::SupportsBlueprintBrushTool() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-173729"></a>

## ADEPRECATED_LandscapePatchManager::SetTargetLandscape

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 65 · prototype

```
void ADEPRECATED_LandscapePatchManager::SetTargetLandscape(ALandscape * InOwningLandscape)
```

[Разбор связанной реализации](symbols-0174.md#sym-173402)

Комментарий исходника

```
Adds the brush to the given landscape, removing it from any previous one. This differs from SetOwningLandscape
in that SetOwningLandscape is called by the landscape itself from AddBrushToLayer to update the manager.
```

<a id="sym-173730"></a>

## ADEPRECATED_LandscapePatchManager::GetHeightmapCoordsToWorld

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 69 · function

```
FTransform ADEPRECATED_LandscapePatchManager::GetHeightmapCoordsToWorld()
```

Возвращает результат FTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает FTransform()
```

<a id="sym-173731"></a>

## ADEPRECATED_LandscapePatchManager::ContainsPatch

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 76 · function

```
bool ADEPRECATED_LandscapePatchManager::ContainsPatch(ULandscapePatchComponent * Patch) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–79

```
78 Возвращает false
```

<a id="sym-173732"></a>

## ADEPRECATED_LandscapePatchManager::AddPatch

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 83 · function

```
void ADEPRECATED_LandscapePatchManager::AddPatch(ULandscapePatchComponent * Patch)
```

AST · строки 83–84

```
84 Пустое тело функции.
```

<a id="sym-173733"></a>

## ADEPRECATED_LandscapePatchManager::RemovePatch

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 88 · function

```
bool ADEPRECATED_LandscapePatchManager::RemovePatch(ULandscapePatchComponent * Patch)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–91

```
90 Возвращает false
```

<a id="sym-173734"></a>

## ADEPRECATED_LandscapePatchManager::GetIndexOfPatch

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 95 · function

```
int32 ADEPRECATED_LandscapePatchManager::GetIndexOfPatch(const ULandscapePatchComponent * Patch) const
```

AST · строки 95–98

```
97 Возвращает INDEX_NONE
```

<a id="sym-173735"></a>

## ADEPRECATED_LandscapePatchManager::MovePatchToIndex

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 102 · function

```
void ADEPRECATED_LandscapePatchManager::MovePatchToIndex(ULandscapePatchComponent * Patch,int32 Index)
```

AST · строки 102–103

```
103 Пустое тело функции.
```

<a id="sym-173736"></a>

## ADEPRECATED_LandscapePatchManager::MigrateToPrioritySystemAndDelete

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 113 · prototype

```
void ADEPRECATED_LandscapePatchManager::MigrateToPrioritySystemAndDelete()
```

[Разбор связанной реализации](symbols-0174.md#sym-173403)

Комментарий исходника

```
Move any patches from legacy patch list to being bound directly to an edit layer,
and delete the patch manager. This will cause a popup to the user if there is still
a dangling reference to the manager (there shouldn't be).
```

<a id="sym-173737"></a>

## ADEPRECATED_LandscapePatchManager::CanAffectWeightmapLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 116 · function

```
bool ADEPRECATED_LandscapePatchManager::CanAffectWeightmapLayer(const FName & InLayerName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–119

```
118 Возвращает false
```

<a id="sym-173738"></a>

## ADEPRECATED_LandscapePatchManager::AffectsHeightmap

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 121 · function

```
bool ADEPRECATED_LandscapePatchManager::AffectsHeightmap() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 121–124

```
123 Возвращает false
```

<a id="sym-173739"></a>

## ADEPRECATED_LandscapePatchManager::AffectsWeightmap

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 126 · function

```
bool ADEPRECATED_LandscapePatchManager::AffectsWeightmap() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 126–129

```
128 Возвращает false
```

<a id="sym-173740"></a>

## ADEPRECATED_LandscapePatchManager::AffectsWeightmapLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 131 · function

```
bool ADEPRECATED_LandscapePatchManager::AffectsWeightmapLayer(const FName & InLayerName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–134

```
133 Возвращает false
```

<a id="sym-173741"></a>

## ADEPRECATED_LandscapePatchManager::AffectsVisibilityLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 136 · function

```
bool ADEPRECATED_LandscapePatchManager::AffectsVisibilityLayer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 136–139

```
138 Возвращает false
```

<a id="sym-173742"></a>

## ADEPRECATED_LandscapePatchManager::GetRenderDependencies

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 141 · function

```
void ADEPRECATED_LandscapePatchManager::GetRenderDependencies(TSet<UObject * > & OutDependencies)
```

AST · строки 141–142

```
142 Пустое тело функции.
```

<a id="sym-173743"></a>

## ADEPRECATED_LandscapePatchManager::PostRegisterAllComponents

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 145 · prototype

```
void ADEPRECATED_LandscapePatchManager::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-0174.md#sym-173405)

Комментарий исходника

```
AActor
```

<a id="sym-173744"></a>

## ADEPRECATED_LandscapePatchManager::IsEditorOnly

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 148 · function

```
bool ADEPRECATED_LandscapePatchManager::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 148–151

```
150 Возвращает true
```

<a id="sym-173745"></a>

## ADEPRECATED_LandscapePatchManager::NeedsLoadForClient

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 153 · function

```
bool ADEPRECATED_LandscapePatchManager::NeedsLoadForClient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 153–156

```
155 Возвращает false
```

<a id="sym-173746"></a>

## ADEPRECATED_LandscapePatchManager::NeedsLoadForServer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 158 · function

```
bool ADEPRECATED_LandscapePatchManager::NeedsLoadForServer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 158–161

```
160 Возвращает false
```

<a id="sym-173747"></a>

## ADEPRECATED_LandscapePatchManager::MigrateToPrioritySystemAndDeleteInternal

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchManager.h, строка 169 · prototype

```
void ADEPRECATED_LandscapePatchManager::MigrateToPrioritySystemAndDeleteInternal(bool bAllowUI)
```

[Разбор связанной реализации](symbols-0174.md#sym-173404)

<a id="sym-173748"></a>

## FLandscapePatchModule::StartupModule

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchModule.h, строка 12 · prototype

```
void FLandscapePatchModule::StartupModule()
```

[Разбор связанной реализации](symbols-0174.md#sym-173406)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-173749"></a>

## FLandscapePatchModule::ShutdownModule

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchModule.h, строка 13 · prototype

```
void FLandscapePatchModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0174.md#sym-173407)

<a id="sym-173750"></a>

## UE::Landscape::PatchUtil::CopyTextureOnRenderThread

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchUtil.h, строка 36 · prototype

```
void UE::Landscape::PatchUtil::CopyTextureOnRenderThread(FRHICommandListImmediate & RHICmdList,const FTextureResource & Source,FTextureResource & Destination)
```

[Разбор связанной реализации](symbols-0174.md#sym-173408)

<a id="sym-173751"></a>

## UE::Landscape::PatchUtil::GetHeightmapToWorld

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapePatchUtil.h, строка 42 · prototype

```
FTransform UE::Landscape::PatchUtil::GetHeightmapToWorld(const FTransform & InLandscapeTransform)
```

[Разбор связанной реализации](symbols-0174.md#sym-173409)

Комментарий исходника

```
Given a landscape transform, gives a transform from heightmap coordinates (where the Z value is the
two byte integer value stored as the height) to world coordinates.
```

<a id="sym-173752"></a>

## ULandscapeTextureBackedRenderTargetBase::GetRenderTarget

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 28 · function

```
UTextureRenderTarget2D * ULandscapeTextureBackedRenderTargetBase::GetRenderTarget()
```

AST · строки 28–28

```
28 Возвращает RenderTarget
```

<a id="sym-173753"></a>

## ULandscapeTextureBackedRenderTargetBase::GetInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 29 · function

```
UTexture2D * ULandscapeTextureBackedRenderTargetBase::GetInternalTexture()
```

AST · строки 29–29

```
29 Возвращает InternalTexture
```

<a id="sym-173754"></a>

## ULandscapeTextureBackedRenderTargetBase::SetUseInternalTextureOnly

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 34 · prototype

```
void ULandscapeTextureBackedRenderTargetBase::SetUseInternalTextureOnly(bool bUseInternalTextureOnlyIn,bool bCopyExisting=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173418)

<a id="sym-173755"></a>

## ULandscapeTextureBackedRenderTargetBase::SetResolution

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 36 · prototype

```
void ULandscapeTextureBackedRenderTargetBase::SetResolution(int32 SizeXIn,int32 SizeYIn)
```

[Разбор связанной реализации](symbols-0174.md#sym-173419)

<a id="sym-173756"></a>

## ULandscapeTextureBackedRenderTargetBase::Initialize

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 38 · prototype

```
void ULandscapeTextureBackedRenderTargetBase::Initialize()
```

[Разбор связанной реализации](symbols-0174.md#sym-173420)

<a id="sym-173757"></a>

## ULandscapeTextureBackedRenderTargetBase::CopyToInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 40 · prototype

```
void ULandscapeTextureBackedRenderTargetBase::CopyToInternalTexture()
```

Явное объявление · строки 40–40

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-173758"></a>

## ULandscapeTextureBackedRenderTargetBase::CopyBackFromInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 41 · prototype

```
void ULandscapeTextureBackedRenderTargetBase::CopyBackFromInternalTexture()
```

Явное объявление · строки 41–41

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-173759"></a>

## ULandscapeTextureBackedRenderTargetBase::PreSave

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 45 · prototype

```
void ULandscapeTextureBackedRenderTargetBase::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0174.md#sym-173411)

Комментарий исходника

```
UObject
```

<a id="sym-173760"></a>

## ULandscapeTextureBackedRenderTargetBase::PostLoad

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 46 · prototype

```
void ULandscapeTextureBackedRenderTargetBase::PostLoad()
```

[Разбор связанной реализации](symbols-0174.md#sym-173412)

<a id="sym-173761"></a>

## ULandscapeTextureBackedRenderTargetBase::PreDuplicate

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 47 · prototype

```
void ULandscapeTextureBackedRenderTargetBase::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

[Разбор связанной реализации](symbols-0174.md#sym-173413)

<a id="sym-173762"></a>

## ULandscapeTextureBackedRenderTargetBase::ExportCustomProperties

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 48 · prototype

```
void ULandscapeTextureBackedRenderTargetBase::ExportCustomProperties(FOutputDevice & Out,uint32 Indent)
```

[Разбор связанной реализации](symbols-0174.md#sym-173414)

<a id="sym-173763"></a>

## ULandscapeTextureBackedRenderTargetBase::PostEditImport

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 49 · prototype

```
void ULandscapeTextureBackedRenderTargetBase::PostEditImport()
```

[Разбор связанной реализации](symbols-0174.md#sym-173415)

<a id="sym-173764"></a>

## ULandscapeTextureBackedRenderTargetBase::PostEditUndo

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 50 · prototype

```
void ULandscapeTextureBackedRenderTargetBase::PostEditUndo()
```

[Разбор связанной реализации](symbols-0174.md#sym-173416)

<a id="sym-173765"></a>

## ULandscapeTextureBackedRenderTargetBase::SetTemporarilyNonTransactional

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 54 · prototype

```
UE_INTERNAL void ULandscapeTextureBackedRenderTargetBase::SetTemporarilyNonTransactional(bool bInIsTemporarilyNonTransactional)
```

Комментарий исходника

```
This is a very bespoke function to work around UE-225445, see comment in cpp file
```

<a id="sym-173766"></a>

## ULandscapeTextureBackedRenderTargetBase::IsCopyingBackAndForthAllowed

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 59 · prototype

```
bool ULandscapeTextureBackedRenderTargetBase::IsCopyingBackAndForthAllowed()
```

[Разбор связанной реализации](symbols-0174.md#sym-173437)

Комментарий исходника

```
Allows us to disable copying back and forth between render target and texture when this is not possible
(for instance, when rendering is turned off, so render target resources are not allocated).
```

<a id="sym-173767"></a>

## ULandscapeTextureBackedRenderTargetBase::GetInternalTextureFormat

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 61 · prototype

```
ETextureSourceFormat ULandscapeTextureBackedRenderTargetBase::GetInternalTextureFormat()
```

Явное объявление · строки 61–61

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-173768"></a>

## ULandscapeTextureBackedRenderTargetBase::GetRenderTargetFormat

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 62 · prototype

```
ETextureRenderTargetFormat ULandscapeTextureBackedRenderTargetBase::GetRenderTargetFormat()
```

Явное объявление · строки 62–62

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-173769"></a>

## ULandscapeTextureBackedRenderTargetBase::ReinitializeRenderTarget

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 64 · prototype

```
void ULandscapeTextureBackedRenderTargetBase::ReinitializeRenderTarget(bool bClear)
```

[Разбор связанной реализации](symbols-0174.md#sym-173438)

<a id="sym-173770"></a>

## ULandscapeTextureBackedRenderTargetBase::CreateInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 67 · prototype

```
UTexture2D * ULandscapeTextureBackedRenderTargetBase::CreateInternalTexture()
```

[Разбор связанной реализации](symbols-0174.md#sym-173439)

<a id="sym-173771"></a>

## ULandscapeWeightTextureBackedRenderTarget::SetUseAlphaChannel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 100 · prototype

```
void ULandscapeWeightTextureBackedRenderTarget::SetUseAlphaChannel(bool bUseAlphaChannelIn)
```

[Разбор связанной реализации](symbols-0174.md#sym-173421)

<a id="sym-173772"></a>

## ULandscapeWeightTextureBackedRenderTarget::Initialize

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 102 · prototype

```
void ULandscapeWeightTextureBackedRenderTarget::Initialize()
```

[Разбор связанной реализации](symbols-0174.md#sym-173424)

<a id="sym-173773"></a>

## ULandscapeWeightTextureBackedRenderTarget::CopyToInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 103 · prototype

```
void ULandscapeWeightTextureBackedRenderTarget::CopyToInternalTexture()
```

[Разбор связанной реализации](symbols-0174.md#sym-173425)

<a id="sym-173774"></a>

## ULandscapeWeightTextureBackedRenderTarget::CopyBackFromInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 104 · prototype

```
void ULandscapeWeightTextureBackedRenderTarget::CopyBackFromInternalTexture()
```

[Разбор связанной реализации](symbols-0174.md#sym-173427)

<a id="sym-173775"></a>

## ULandscapeWeightTextureBackedRenderTarget::GetInternalTextureFormat

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 106 · prototype

```
ETextureSourceFormat ULandscapeWeightTextureBackedRenderTarget::GetInternalTextureFormat()
```

[Разбор связанной реализации](symbols-0174.md#sym-173423)

<a id="sym-173776"></a>

## ULandscapeWeightTextureBackedRenderTarget::GetRenderTargetFormat

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 107 · prototype

```
ETextureRenderTargetFormat ULandscapeWeightTextureBackedRenderTarget::GetRenderTargetFormat()
```

[Разбор связанной реализации](symbols-0174.md#sym-173422)

<a id="sym-173777"></a>

## ULandscapeHeightTextureBackedRenderTarget::SetFormat

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 120 · prototype

```
void ULandscapeHeightTextureBackedRenderTarget::SetFormat(ETextureRenderTargetFormat FormatToUse)
```

[Разбор связанной реализации](symbols-0174.md#sym-173429)

<a id="sym-173778"></a>

## ULandscapeHeightTextureBackedRenderTarget::Initialize

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 122 · prototype

```
void ULandscapeHeightTextureBackedRenderTarget::Initialize()
```

[Разбор связанной реализации](symbols-0174.md#sym-173430)

<a id="sym-173779"></a>

## ULandscapeHeightTextureBackedRenderTarget::CopyToInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 123 · prototype

```
void ULandscapeHeightTextureBackedRenderTarget::CopyToInternalTexture()
```

[Разбор связанной реализации](symbols-0174.md#sym-173431)

<a id="sym-173780"></a>

## ULandscapeHeightTextureBackedRenderTarget::CopyBackFromInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 124 · prototype

```
void ULandscapeHeightTextureBackedRenderTarget::CopyBackFromInternalTexture()
```

[Разбор связанной реализации](symbols-0174.md#sym-173434)

<a id="sym-173781"></a>

## ULandscapeHeightTextureBackedRenderTarget::GetInternalTextureFormat

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 130 · function

```
ETextureSourceFormat ULandscapeHeightTextureBackedRenderTarget::GetInternalTextureFormat()
```

AST · строки 130–130

```
130 Возвращает ETextureSourceFormat::TSF_BGRA8
```

<a id="sym-173782"></a>

## ULandscapeHeightTextureBackedRenderTarget::GetRenderTargetFormat

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTextureBackedRenderTarget.h, строка 131 · function

```
ETextureRenderTargetFormat ULandscapeHeightTextureBackedRenderTarget::GetRenderTargetFormat()
```

AST · строки 131–131

```
131 Возвращает RenderTargetFormat
```

<a id="sym-173783"></a>

## FLandscapeTexturePatchTextureTransform::GetTransformAsMatrix

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 214 · prototype

```
FMatrix44d FLandscapeTexturePatchTextureTransform::GetTransformAsMatrix(const FTransform & PatchToWorldIn,const FVector2f & PatchWorldDimensionsIn) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173447)

<a id="sym-173784"></a>

## FLandscapeTexturePatchTextureTransform::operator ==

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 216 · function

```
bool FLandscapeTexturePatchTextureTransform::operator ==(const FLandscapeTexturePatchTextureTransform InTransform) const
```

AST · строки 216–223

```
218 Возвращает bUseWorldSpaceScale == InTransform.bUseWorldSpaceScale && bUseWorldPositionSampling == InTransform.bUseWorldPositionSampling && Scale.X == InTransform.Scale.X && Scale.Y == InTransform.Scale.Y && Offset.X == InTransform.Offset.X && Offset.Y == InTransform.Offset.Y && Rotation == InTransform.Rotation
```

<a id="sym-173785"></a>

## FLandscapeTexturePatchAlphaSettings::GetAlphaRenderTarget

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 232 · prototype

```
UTextureRenderTarget2D * FLandscapeTexturePatchAlphaSettings::GetAlphaRenderTarget(UObject * InOuter,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173448)

Комментарий исходника

```
When alpha source mode is TextureBackedRenderTarget returns the alpha render target. Will allocate new render target if not yet initialized
```

<a id="sym-173786"></a>

## FLandscapeTexturePatchAlphaSettings::GetAlphaInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 234 · prototype

```
UTexture2D * FLandscapeTexturePatchAlphaSettings::GetAlphaInternalTexture(UObject * InOuter,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173449)

Комментарий исходника

```
When alpha source mode is  InternalTexture/TextureBackedRenderTarget returns the alpha internal texture. Will allocate new internal data if not yet initialized
```

<a id="sym-173787"></a>

## FLandscapeTexturePatchAlphaSettings::SetAlphaSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 241 · prototype

```
void FLandscapeTexturePatchAlphaSettings::SetAlphaSourceMode(ELandscapeTexturePatchAlphaSourceMode InNewSourceMode,UObject * InOuter,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173450)

Комментарий исходника

```
Transitions from the previous alpha source mode to the new mode. Marks the Outer owner dirty and clears internal data if needed  
@param InNewSourceMode the new alpha source mode
@param InOuter The alpha settings owner (must be direct texture patch or weight patch info)
@param bAlwaysMarkDirty When true, marks the outer package dirty when the source mode changes
```

<a id="sym-173788"></a>

## FLandscapeTexturePatchAlphaSettings::GetAlphaSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 242 · function

```
ELandscapeTexturePatchAlphaSourceMode FLandscapeTexturePatchAlphaSettings::GetAlphaSourceMode() const
```

AST · строки 242–245

```
244 Возвращает AlphaSourceMode
```

<a id="sym-173789"></a>

## ULandscapeWeightPatchTextureInfo::PostEditChangeProperty

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 314 · prototype

```
void ULandscapeWeightPatchTextureInfo::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0174.md#sym-173502)

Комментарий исходника

```
UObject
```

<a id="sym-173790"></a>

## ULandscapeWeightPatchTextureInfo::PostEditChangeChainProperty

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 315 · prototype

```
void ULandscapeWeightPatchTextureInfo::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0174.md#sym-173503)

<a id="sym-173791"></a>

## ULandscapeWeightPatchTextureInfo::PreDuplicate

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 316 · prototype

```
void ULandscapeWeightPatchTextureInfo::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

[Разбор связанной реализации](symbols-0174.md#sym-173504)

<a id="sym-173792"></a>

## ULandscapeWeightPatchTextureInfo::SetSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 375 · prototype

```
void ULandscapeWeightPatchTextureInfo::SetSourceMode(ELandscapeTexturePatchSourceMode NewMode)
```

[Разбор связанной реализации](symbols-0174.md#sym-173506)

<a id="sym-173793"></a>

## ULandscapeWeightPatchTextureInfo::SetWeightPatchAlphaSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 376 · prototype

```
void ULandscapeWeightPatchTextureInfo::SetWeightPatchAlphaSourceMode(ELandscapeTexturePatchAlphaSourceMode InSourceMode,bool bInOverrideAlpha,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173507)

<a id="sym-173794"></a>

## ULandscapeWeightPatchTextureInfo::SetWeightPatchTextureChannel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 377 · prototype

```
void ULandscapeWeightPatchTextureInfo::SetWeightPatchTextureChannel(ELandscapeTexturePatchTextureChannel InTextureChannel,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173508)

<a id="sym-173795"></a>

## ULandscapeWeightPatchTextureInfo::SetWeightPatchAlphaTextureChannel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 378 · prototype

```
void ULandscapeWeightPatchTextureInfo::SetWeightPatchAlphaTextureChannel(ELandscapeTexturePatchTextureChannel InTextureChannel,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173509)

<a id="sym-173796"></a>

## ULandscapeWeightPatchTextureInfo::SetWeightPatchTextureTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 379 · prototype

```
void ULandscapeWeightPatchTextureInfo::SetWeightPatchTextureTransform(const FLandscapeTexturePatchTextureTransform & InTextureTransform,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173510)

<a id="sym-173797"></a>

## ULandscapeWeightPatchTextureInfo::SetWeightPatchAlphaTextureTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 380 · prototype

```
void ULandscapeWeightPatchTextureInfo::SetWeightPatchAlphaTextureTransform(const FLandscapeTexturePatchTextureTransform & InTextureTransform,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173511)

<a id="sym-173798"></a>

## ULandscapeWeightPatchTextureInfo::TransitionSourceModeInternal

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 383 · prototype

```
void ULandscapeWeightPatchTextureInfo::TransitionSourceModeInternal(ELandscapeTexturePatchSourceMode OldMode,ELandscapeTexturePatchSourceMode NewMode)
```

[Разбор связанной реализации](symbols-0174.md#sym-173512)

<a id="sym-173799"></a>

## ULandscapeTexturePatch::GetRendererStateInfo

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 399 · prototype

```
void ULandscapeTexturePatch::GetRendererStateInfo(const UE::Landscape::EditLayers::FMergeContext * InMergeContext,UE::Landscape::EditLayers::FEditLayerTargetTypeState & OutSupportedTargetTypeState,UE::Landscape::EditLayers::FEditLayerTargetTypeState & OutEnabledTargetTypeState,TArray<UE::Landscape::EditLayers::FTargetLayerGroup> & OutTargetLayerGroups) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173570)

Комментарий исходника

```
ILandscapeEditLayerRenderer, via ULandscapePatchComponent
```

<a id="sym-173800"></a>

## ULandscapeTexturePatch::GetEditLayerRendererDebugName

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 403 · prototype

```
FString ULandscapeTexturePatch::GetEditLayerRendererDebugName() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173571)

<a id="sym-173801"></a>

## ULandscapeTexturePatch::GetRenderItems

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 404 · prototype

```
TArray<UE::Landscape::EditLayers::FEditLayerRenderItem> ULandscapeTexturePatch::GetRenderItems(const UE::Landscape::EditLayers::FMergeContext * InMergeContext) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173572)

<a id="sym-173802"></a>

## ULandscapeTexturePatch::GetRenderFlags

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 405 · prototype

```
UE::Landscape::EditLayers::ERenderFlags ULandscapeTexturePatch::GetRenderFlags(const UE::Landscape::EditLayers::FMergeContext * InMergeContext) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173452)

<a id="sym-173803"></a>

## ULandscapeTexturePatch::CanGroupRenderLayerWith

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 406 · prototype

```
bool ULandscapeTexturePatch::CanGroupRenderLayerWith(TScriptInterface<ILandscapeEditLayerRenderer> InOtherRenderer) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173454)

<a id="sym-173804"></a>

## ULandscapeTexturePatch::RenderLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 407 · prototype

```
bool ULandscapeTexturePatch::RenderLayer(UE::Landscape::EditLayers::FRenderParams & RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

[Разбор связанной реализации](symbols-0174.md#sym-173455)

<a id="sym-173805"></a>

## ULandscapeTexturePatch::BlendLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 408 · prototype

```
void ULandscapeTexturePatch::BlendLayer(UE::Landscape::EditLayers::FRenderParams & RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder)
```

[Разбор связанной реализации](symbols-0174.md#sym-173456)

<a id="sym-173806"></a>

## ULandscapeTexturePatch::CanAffectHeightmap

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 411 · prototype

```
bool ULandscapeTexturePatch::CanAffectHeightmap() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173478)

Комментарий исходника

```
ULandscapePatchComponent
```

<a id="sym-173807"></a>

## ULandscapeTexturePatch::CanAffectWeightmap

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 412 · prototype

```
bool ULandscapeTexturePatch::CanAffectWeightmap() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173479)

<a id="sym-173808"></a>

## ULandscapeTexturePatch::CanAffectWeightmapLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 413 · prototype

```
bool ULandscapeTexturePatch::CanAffectWeightmapLayer(const FName & InLayerName) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173481)

<a id="sym-173809"></a>

## ULandscapeTexturePatch::CanAffectVisibilityLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 414 · prototype

```
bool ULandscapeTexturePatch::CanAffectVisibilityLayer() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173483)

<a id="sym-173810"></a>

## ULandscapeTexturePatch::GetRenderDependencies

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 415 · prototype

```
void ULandscapeTexturePatch::GetRenderDependencies(TSet<UObject * > & OutDependencies) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173486)

<a id="sym-173811"></a>

## ULandscapeTexturePatch::GetComponentInstanceData

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 418 · prototype

```
TStructOnScope<FActorComponentInstanceData> ULandscapeTexturePatch::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173488)

Комментарий исходника

```
UActorComponent
```

<a id="sym-173812"></a>

## ULandscapeTexturePatch::CheckForErrors

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 419 · prototype

```
void ULandscapeTexturePatch::CheckForErrors()
```

[Разбор связанной реализации](symbols-0174.md#sym-173491)

<a id="sym-173813"></a>

## ULandscapeTexturePatch::PostLoad

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 422 · prototype

```
void ULandscapeTexturePatch::PostLoad()
```

[Разбор связанной реализации](symbols-0174.md#sym-173500)

Комментарий исходника

```
UObject
```

<a id="sym-173814"></a>

## ULandscapeTexturePatch::PostEditChangeProperty

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 423 · prototype

```
void ULandscapeTexturePatch::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0174.md#sym-173501)

<a id="sym-173815"></a>

## ULandscapeTexturePatch::Serialize

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 425 · prototype

```
void ULandscapeTexturePatch::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0174.md#sym-173505)

<a id="sym-173816"></a>

## ULandscapeTexturePatch::GetPatchToWorldTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 433 · prototype

```
FTransform ULandscapeTexturePatch::GetPatchToWorldTransform() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173498)

Комментарий исходника

```
Gets the transform from patch to world. The transform is based off of the component
transform, but with rotation changed to align to the landscape, only using the yaw
to rotate it relative to the landscape.
```

<a id="sym-173817"></a>

## ULandscapeTexturePatch::GetUnscaledCoverage

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 442 · function

```
FVector2D ULandscapeTexturePatch::GetUnscaledCoverage() const
```

Возвращает результат FVector2D с аргументами UnscaledPatchCoverage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–442

```
442 Возвращает FVector2D(UnscaledPatchCoverage)
```

<a id="sym-173818"></a>

## ULandscapeTexturePatch::SetUnscaledCoverage

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 448 · function

```
void ULandscapeTexturePatch::SetUnscaledCoverage(FVector2D Coverage)
```

Выполняет присваивание UnscaledPatchCoverage из Coverage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 448–448

```
448 Записывает в UnscaledPatchCoverage значение Coverage
```

<a id="sym-173819"></a>

## ULandscapeTexturePatch::GetFullUnscaledWorldSize

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 457 · prototype

```
FVector2D ULandscapeTexturePatch::GetFullUnscaledWorldSize() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173497)

Комментарий исходника

```
When using an internal texture, gives size in unscaled world coordinates of the patch in the world,
based off of UnscaledCoverage and texture resolution (i.e., adds a half-pixel around UnscaledCoverage).
Does not reflect the resolution of any used texture assets (if the source mode is texture asset for
the height/weight patches).
```

<a id="sym-173820"></a>

## ULandscapeTexturePatch::GetResolution

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 464 · function

```
FVector2D ULandscapeTexturePatch::GetResolution() const
```

Возвращает результат FVector2D с аргументами ResolutionX, ResolutionY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–464

```
464 Возвращает FVector2D(ResolutionX, ResolutionY)
```

<a id="sym-173821"></a>

## ULandscapeTexturePatch::SetResolution

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 473 · prototype

```
void ULandscapeTexturePatch::SetResolution(FVector2D ResolutionIn)
```

[Разбор связанной реализации](symbols-0174.md#sym-173495)

Комментарий исходника

```
Sets the resolution of the currently used internal texture or render target. Has no effect
if the source mode is set to an external texture asset.

@return true if successful.
```

<a id="sym-173822"></a>

## ULandscapeTexturePatch::GetInitResolutionFromLandscape

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 483 · prototype

```
bool ULandscapeTexturePatch::GetInitResolutionFromLandscape(float ResolutionMultiplier,FVector2D & ResolutionOut) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173499)

Комментарий исходника

```
Given the landscape resolution, current patch coverage, and a landscape resolution multiplier, gives the
needed resolution of the landscape patch. I.e., figures out the number of pixels in the landcape that
would be in a region of such size, and then uses the resolution multiplier to give a result.

@return true if successful (may fail if landscape is not set, for instance)
```

<a id="sym-173823"></a>

## ULandscapeTexturePatch::GetFalloff

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 486 · function

```
float ULandscapeTexturePatch::GetFalloff() const
```

AST · строки 486–486

```
486 Возвращает Falloff
```

<a id="sym-173824"></a>

## ULandscapeTexturePatch::SetFalloff

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 489 · function

```
void ULandscapeTexturePatch::SetFalloff(float FalloffIn)
```

AST · строки 489–496

```
491 Если (Falloff != FalloffIn)
493   Вызывает Modify()
494   Записывает в Falloff значение FalloffIn
```

<a id="sym-173825"></a>

## ULandscapeTexturePatch::GetFalloffMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 499 · function

```
ELandscapeTexturePatchFalloffMode ULandscapeTexturePatch::GetFalloffMode() const
```

AST · строки 499–499

```
499 Возвращает FalloffMode
```

<a id="sym-173826"></a>

## ULandscapeTexturePatch::SetFalloffMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 502 · function

```
void ULandscapeTexturePatch::SetFalloffMode(ELandscapeTexturePatchFalloffMode FalloffModeIn)
```

AST · строки 502–509

```
504 Если (FalloffMode != FalloffModeIn)
506   Вызывает Modify()
507   Записывает в FalloffMode значение FalloffModeIn
```

<a id="sym-173827"></a>

## ULandscapeTexturePatch::GetBlendMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 512 · function

```
ELandscapeTexturePatchBlendMode ULandscapeTexturePatch::GetBlendMode() const
```

AST · строки 512–512

```
512 Возвращает BlendMode
```

<a id="sym-173828"></a>

## ULandscapeTexturePatch::SetBlendMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 518 · function

```
void ULandscapeTexturePatch::SetBlendMode(ELandscapeTexturePatchBlendMode BlendModeIn)
```

AST · строки 518–525

```
520 Если (BlendMode != BlendModeIn)
522   Вызывает Modify()
523   Записывает в BlendMode значение BlendModeIn
```

<a id="sym-173829"></a>

## ULandscapeTexturePatch::GetHeightSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 530 · function

```
ELandscapeTexturePatchSourceMode ULandscapeTexturePatch::GetHeightSourceMode() const
```

AST · строки 530–530

```
530 Возвращает HeightSourceMode
```

<a id="sym-173830"></a>

## ULandscapeTexturePatch::SetHeightSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 538 · prototype

```
void ULandscapeTexturePatch::SetHeightSourceMode(ELandscapeTexturePatchSourceMode NewMode)
```

[Разбор связанной реализации](symbols-0174.md#sym-173514)

Комментарий исходника

```
Changes source mode. There are currently no API guarantees regarding the initialization of the
new source data. E.g. when first switching to use an internal render target, the data in that
render target may not be initialized.
```

<a id="sym-173831"></a>

## ULandscapeTexturePatch::GetHeightTextureTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 541 · function

```
const FLandscapeTexturePatchTextureTransform & ULandscapeTexturePatch::GetHeightTextureTransform() const
```

Границы Ctags · строки 541–541

```
541 Возвращает HeightTextureUVTransform
```

<a id="sym-173832"></a>

## ULandscapeTexturePatch::SetHeightTextureTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 549 · prototype

```
void ULandscapeTexturePatch::SetHeightTextureTransform(const FLandscapeTexturePatchTextureTransform & InTextureTransform,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173515)

Комментарий исходника

```
Sets the height texture's UV transform. Transform is applied relative UVSpace unless struct property bInWorldSpaceScale is true
@param InTextureTransform the height texture's transform
@param bAlwaysMarkDirty mark the package dirty when transform changes
```

<a id="sym-173833"></a>

## ULandscapeTexturePatch::SetHeightTextureChannel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 557 · prototype

```
void ULandscapeTexturePatch::SetHeightTextureChannel(ELandscapeTexturePatchTextureChannel InTextureChannel,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173516)

Комментарий исходника

```
Sets the height texture's color channel. Texture channel is restricted when HeightSource is InternalData or HeightEncoding is NativePackedHeight (Assumes RG channels)
@param InTextureChannel the color channel of the texture to use
@param bAlwaysMarkDirty mark the package dirty when channel property changes
```

<a id="sym-173834"></a>

## ULandscapeTexturePatch::GetHeightTextureChannel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 560 · function

```
ELandscapeTexturePatchTextureChannel ULandscapeTexturePatch::GetHeightTextureChannel() const
```

AST · строки 560–560

```
560 Возвращает HeightTextureChannel
```

<a id="sym-173835"></a>

## ULandscapeTexturePatch::GetHeightAlphaSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 563 · function

```
ELandscapeTexturePatchAlphaSourceMode ULandscapeTexturePatch::GetHeightAlphaSourceMode() const
```

Возвращает результат HeightAlphaSettings.GetAlphaSourceMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–563

```
563 Возвращает HeightAlphaSettings.GetAlphaSourceMode()
```

<a id="sym-173836"></a>

## ULandscapeTexturePatch::SetHeightAlphaSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 571 · prototype

```
void ULandscapeTexturePatch::SetHeightAlphaSourceMode(ELandscapeTexturePatchAlphaSourceMode InNewMode,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173517)

Комментарий исходника

```
Changes the source mode of the height patch alpha data. There are currently no API guarantees regarding the initialization of the
new alpha source data. E.g. when first switching to use an internal render target, the data in that
render target may not be initialized.
```

<a id="sym-173837"></a>

## ULandscapeTexturePatch::GetHeightAlphaTextureTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 574 · function

```
const FLandscapeTexturePatchTextureTransform & ULandscapeTexturePatch::GetHeightAlphaTextureTransform() const
```

Границы Ctags · строки 574–574

```
574 Возвращает HeightAlphaSettings.AlphaTextureUVTransform
```

<a id="sym-173838"></a>

## ULandscapeTexturePatch::SetHeightAlphaTextureTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 582 · prototype

```
void ULandscapeTexturePatch::SetHeightAlphaTextureTransform(const FLandscapeTexturePatchTextureTransform & InTextureTransform,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173518)

Комментарий исходника

```
Sets the height alpha texture's UV transform. Transform is applied relative UVSpace unless struct property bInWorldSpaceScale is true
@param InTextureTransform the height alpha texture's transform
@param bAlwaysMarkDirty mark the package dirty when alpha transform changes
```

<a id="sym-173839"></a>

## ULandscapeTexturePatch::GetHeightAlphaSourceTextureChannel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 585 · function

```
ELandscapeTexturePatchTextureChannel ULandscapeTexturePatch::GetHeightAlphaSourceTextureChannel() const
```

AST · строки 585–585

```
585 Возвращает HeightAlphaSettings.AlphaTextureChannel
```

<a id="sym-173840"></a>

## ULandscapeTexturePatch::SetHeightAlphaTextureChannel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 593 · prototype

```
void ULandscapeTexturePatch::SetHeightAlphaTextureChannel(ELandscapeTexturePatchTextureChannel InTextureChannel,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173519)

Комментарий исходника

```
Sets the height alpha texture patch color channel
@param InTextureChannel the color channel of the texture to use for the height alpha
@param bAlwaysMarkDirty mark the package dirty when channel property changes
```

<a id="sym-173841"></a>

## ULandscapeTexturePatch::GetHeightAlphaRenderTarget

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 609 · prototype

```
UTextureRenderTarget2D * ULandscapeTexturePatch::GetHeightAlphaRenderTarget(bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173522)

Комментарий исходника

```
Gets the internal height alpha render target, if the height alpha source mode is set to Texture Backed Render Target

Things that should be set up if using the internal render target:
- An appropriate texture size should have been set with SetResolution. If the patch extent has already
 been set, you can base your resolution on the extent and the resolution of the landscape by using
 GetInitResolutionFromLandscape()
- The alpha uses RenderTargetFormat RTF_R8 by default. The AlphaTextureChannel property defines the single color channel 
  storing the Alpha data

@param bMarkDirty If true, marks the containing package as dirty, since the render target is presumably
 being written to. Can be set to false if the render target is not being written to.
```

<a id="sym-173842"></a>

## ULandscapeTexturePatch::SetHeightTextureAsset

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 616 · prototype

```
void ULandscapeTexturePatch::SetHeightTextureAsset(UTexture * TextureIn)
```

[Разбор связанной реализации](symbols-0174.md#sym-173523)

Комментарий исходника

```
Sets the texture used for height when the height source mode is set to texture asset. Note that
virtual textures are not supported.
```

<a id="sym-173843"></a>

## ULandscapeTexturePatch::GetHeightRenderTarget

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 638 · prototype

```
UTextureRenderTarget2D * ULandscapeTexturePatch::GetHeightRenderTarget(bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173524)

Комментарий исходника

```
Gets the internal height render target, if source mode is set to Texture Backed Render Target.

Things that should be set up if using the internal render target:
- SetHeightSourceMode should have been called with TextureBackedRenderTarget.
- An appropriate texture size should have been set with SetResolution. If the patch extent has already
 been set, you can base your resolution on the extent and the resolution of the landscape by using
 GetInitResolutionFromLandscape().
- SetHeightRenderTargetFormat should have been called with a desired format. In particular, if using
 an alpha channel, the format should have an alpha channel (and SetUseAlphaChannelForHeight should have
 been called with "true").

In addition, you may need to call SetHeightEncodingMode, SetHeightEncodingSettings, and SetZeroHeightMeaning
based on how you want the data you write to be interpreted. This part is not specific to using an internal render
target, since you are likely to need to do that with a TextureAsset source mode as well.

@param bMarkDirty If true, marks the containing package as dirty, since the render target is presumably
 being written to. Can be set to false if the render target is not being written to.
```

<a id="sym-173844"></a>

## ULandscapeTexturePatch::SetHeightRenderTargetFormat

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 641 · prototype

```
void ULandscapeTexturePatch::SetHeightRenderTargetFormat(ETextureRenderTargetFormat Format)
```

[Разбор связанной реализации](symbols-0174.md#sym-173532)

<a id="sym-173845"></a>

## ULandscapeTexturePatch::SetUseAlphaChannelForHeight

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 645 · function

```
void ULandscapeTexturePatch::SetUseAlphaChannelForHeight(bool bUse)
```

Передаёт управление SetHeightAlphaSourceMode с аргументами bUse ? ELandscapeTexturePatchAlphaSourceMode::SourceTextureChannel : ELandscapeTexturePatchAlphaSourceMode::None. Сам вызов записан как отдельная инструкция.

AST · строки 645–649

```
648 Вызывает SetHeightAlphaSourceMode(bUse ? ELandscapeTexturePatchAlphaSourceMode::SourceTextureChannel : ELandscapeTexturePatchAlphaSourceMode::None)
```

<a id="sym-173846"></a>

## ULandscapeTexturePatch::SetHeightEncodingMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 656 · function

```
void ULandscapeTexturePatch::SetHeightEncodingMode(ELandscapeTextureHeightPatchEncoding EncodingMode)
```

AST · строки 656–669

```
658 Если (HeightEncoding != EncodingMode)
660   Вызывает Modify()
661   Записывает в HeightEncoding значение EncodingMode
664   Если (HeightEncoding == ELandscapeTextureHeightPatchEncoding::NativePackedHeight)
666     Записывает в HeightTextureChannel значение ELandscapeTexturePatchTextureChannel::None
```

<a id="sym-173847"></a>

## ULandscapeTexturePatch::ResetHeightEncodingMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 676 · prototype

```
void ULandscapeTexturePatch::ResetHeightEncodingMode(ELandscapeTextureHeightPatchEncoding EncodingMode)
```

[Разбор связанной реализации](symbols-0174.md#sym-173529)

Комментарий исходника

```
Just like SetSourceEncodingMode, but resets ZeroInEncoding, WorldSpaceEncodingScale, and height
render target format to mode-specific defaults.
```

<a id="sym-173848"></a>

## ULandscapeTexturePatch::SetHeightEncodingSettings

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 684 · prototype

```
void ULandscapeTexturePatch::SetHeightEncodingSettings(const FLandscapeTexturePatchEncodingSettings & Settings)
```

[Разбор связанной реализации](symbols-0174.md#sym-173531)

Комментарий исходника

```
Set settings that determine how values in the patch are translated into heights. This is only
used if the encoding mode is not NativePackedHeight, where values are expected to be already
in the same space as the landscape heightmap.
```

<a id="sym-173849"></a>

## ULandscapeTexturePatch::SetZeroHeightMeaning

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 690 · function

```
void ULandscapeTexturePatch::SetZeroHeightMeaning(ELandscapeTextureHeightPatchZeroHeightMeaning ZeroHeightMeaningIn)
```

AST · строки 690–697

```
692 Если (ZeroHeightMeaning != ZeroHeightMeaningIn)
694   Вызывает Modify()
695   Записывает в ZeroHeightMeaning значение ZeroHeightMeaningIn
```

<a id="sym-173850"></a>

## ULandscapeTexturePatch::AddWeightPatch

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 703 · prototype

```
void ULandscapeTexturePatch::AddWeightPatch(const FName & InWeightmapLayerName,ELandscapeTexturePatchSourceMode SourceMode,bool bUseAlphaChannel)
```

[Разбор связанной реализации](symbols-0174.md#sym-173533)

Комментарий исходника

```
Weight related functions:
```

<a id="sym-173851"></a>

## ULandscapeTexturePatch::CreateWeightPatch

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 709 · prototype

```
void ULandscapeTexturePatch::CreateWeightPatch(const FName & InWeightmapLayerName,ELandscapeTexturePatchSourceMode InSourceMode,ELandscapeTexturePatchAlphaSourceMode InAlphaSourceMode)
```

[Разбор связанной реализации](symbols-0174.md#sym-173534)

Комментарий исходника

```
By default, the layer is added with source mode set to be a texture-backed render target.
```

<a id="sym-173852"></a>

## ULandscapeTexturePatch::RemoveWeightPatch

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 712 · prototype

```
void ULandscapeTexturePatch::RemoveWeightPatch(const FName & InWeightmapLayerName)
```

[Разбор связанной реализации](symbols-0174.md#sym-173535)

<a id="sym-173853"></a>

## ULandscapeTexturePatch::RemoveAllWeightPatches

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 715 · prototype

```
void ULandscapeTexturePatch::RemoveAllWeightPatches()
```

[Разбор связанной реализации](symbols-0174.md#sym-173537)

<a id="sym-173854"></a>

## ULandscapeTexturePatch::DisableAllWeightPatches

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 719 · prototype

```
void ULandscapeTexturePatch::DisableAllWeightPatches()
```

[Разбор связанной реализации](symbols-0174.md#sym-173538)

Комментарий исходника

```
Sets the source mode of all weight patches to "None".
```

<a id="sym-173855"></a>

## ULandscapeTexturePatch::GetAllWeightPatchLayerNames

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 722 · prototype

```
TArray<FName> ULandscapeTexturePatch::GetAllWeightPatchLayerNames()
```

[Разбор связанной реализации](symbols-0174.md#sym-173539)

<a id="sym-173856"></a>

## ULandscapeTexturePatch::GetWeightPatchSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 725 · prototype

```
ELandscapeTexturePatchSourceMode ULandscapeTexturePatch::GetWeightPatchSourceMode(const FName & InWeightmapLayerName)
```

[Разбор связанной реализации](symbols-0174.md#sym-173551)

<a id="sym-173857"></a>

## ULandscapeTexturePatch::GetWeightPatchTextureTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 728 · prototype

```
const FLandscapeTexturePatchTextureTransform & ULandscapeTexturePatch::GetWeightPatchTextureTransform(const FName & InWeightmapLayerName) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173552)

<a id="sym-173858"></a>

## ULandscapeTexturePatch::SetWeightPatchTextureTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 737 · prototype

```
void ULandscapeTexturePatch::SetWeightPatchTextureTransform(const FName & InWeightmapLayerName,const FLandscapeTexturePatchTextureTransform & InTextureTransform,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173553)

Комментарий исходника

```
Sets the weight texture's UV transform. Transform is applied relative UVSpace unless struct property bInWorldSpaceScale is true
@param InWeightmapLayerName weightmap layer name to set the texture transform
@param InTextureTransform the weight texture's transform
@param bAlwaysMarkDirty mark the package dirty when transform changes
```

<a id="sym-173859"></a>

## ULandscapeTexturePatch::GetWeightPatchTextureAsset

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 740 · prototype

```
UTexture * ULandscapeTexturePatch::GetWeightPatchTextureAsset(const FName & InWeightmapLayerName)
```

[Разбор связанной реализации](symbols-0174.md#sym-173556)

<a id="sym-173860"></a>

## ULandscapeTexturePatch::SetWeightPatchSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 743 · prototype

```
void ULandscapeTexturePatch::SetWeightPatchSourceMode(const FName & InWeightmapLayerName,ELandscapeTexturePatchSourceMode NewMode)
```

[Разбор связанной реализации](symbols-0174.md#sym-173550)

<a id="sym-173861"></a>

## ULandscapeTexturePatch::GetWeightPatchTextureChannel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 746 · prototype

```
ELandscapeTexturePatchTextureChannel ULandscapeTexturePatch::GetWeightPatchTextureChannel(const FName & InWeightmapLayerName) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173554)

<a id="sym-173862"></a>

## ULandscapeTexturePatch::SetWeightPatchTextureChannel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 755 · prototype

```
void ULandscapeTexturePatch::SetWeightPatchTextureChannel(const FName & InWeightmapLayerName,ELandscapeTexturePatchTextureChannel InTextureChannel,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173555)

Комментарий исходника

```
Sets the texture patch color channel specific weight patch
@param InWeightmapLayerName weightmap layer name to set the texture channel
@param InTextureChannel the channel of the texture the weight patch will use
@param bAlwaysMarkDirty mark the package dirty when property changes
```

<a id="sym-173863"></a>

## ULandscapeTexturePatch::SetWeightPatchTextureAsset

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 758 · prototype

```
void ULandscapeTexturePatch::SetWeightPatchTextureAsset(const FName & InWeightmapLayerName,UTexture * TextureIn)
```

[Разбор связанной реализации](symbols-0174.md#sym-173566)

<a id="sym-173864"></a>

## ULandscapeTexturePatch::GetWeightPatchRenderTarget

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 765 · prototype

```
UTextureRenderTarget2D * ULandscapeTexturePatch::GetWeightPatchRenderTarget(const FName & InWeightmapLayerName,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173557)

Комментарий исходника

```
@param bMarkDirty If true, marks the containing package as dirty, since the render target is presumably
 being written to. Can be set to false if the render target is not being written to.
```

<a id="sym-173865"></a>

## ULandscapeTexturePatch::SetUseAlphaChannelForWeightPatch

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 769 · prototype

```
void ULandscapeTexturePatch::SetUseAlphaChannelForWeightPatch(const FName & InWeightmapLayerName,bool bUseAlphaChannel)
```

[Разбор связанной реализации](symbols-0174.md#sym-173541)

<a id="sym-173866"></a>

## ULandscapeTexturePatch::GetWeightPatchAlphaSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 772 · prototype

```
ELandscapeTexturePatchAlphaSourceMode ULandscapeTexturePatch::GetWeightPatchAlphaSourceMode(const FName & InWeightmapLayerName) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173540)

<a id="sym-173867"></a>

## ULandscapeTexturePatch::SetWeightPatchAlphaSourceMode

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 782 · prototype

```
void ULandscapeTexturePatch::SetWeightPatchAlphaSourceMode(const FName & InWeightmapLayerName,ELandscapeTexturePatchAlphaSourceMode InSourceMode,bool bInOverrideAlpha=true,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173542)

Комментарий исходника

```
Sets the default weight patch alpha source mode for all weight patches or overrides the source for a specific weight patch
@param InWeightmapLayerName weightmap layer name to set the alpha mode. Overrides a specific layer or sets default source mode when name is None
@param InSourceMode the alpha source mode
@param bInOverrideAlpha sets the weightmap layer's override flag. When false, the weightmap layer will fallback to the default source mode
@param bAlwaysMarkDirty mark the package dirty when property changes
```

<a id="sym-173868"></a>

## ULandscapeTexturePatch::GetWeightPatchAlphaTextureAsset

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 785 · prototype

```
const UTexture * ULandscapeTexturePatch::GetWeightPatchAlphaTextureAsset(const FName & InWeightmapLayerName) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173543)

<a id="sym-173869"></a>

## ULandscapeTexturePatch::GetWeightPatchAlphaRenderTarget

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 798 · prototype

```
UTextureRenderTarget2D * ULandscapeTexturePatch::GetWeightPatchAlphaRenderTarget(const FName & InWeightmapLayerName,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173544)

Комментарий исходника

```
Gets the internal weight patch alpha render target, if the weight patch alpha source mode is set to Texture Backed Render Target
Returns a reference to the default (shared) weightmap alpha render target unless the given weightmap patch overrides the default alpha settings

- The alpha uses RenderTargetFormat RTF_R8 by default. The AlphaTextureChannel property defines the single color channel 
  storing the Alpha data

@param bMarkDirty If true, marks the containing package as dirty, since the render target is presumably
 being written to. Can be set to false if the render target is not being written to.
```

<a id="sym-173870"></a>

## ULandscapeTexturePatch::SetWeightPatchAlphaTextureAsset

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 808 · prototype

```
void ULandscapeTexturePatch::SetWeightPatchAlphaTextureAsset(const FName & InWeightmapLayerName,UTexture * InTexture,bool bInOverrideAlpha=true,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173545)

Комментарий исходника

```
Sets the default weight patch alpha texture asset for all weight patches or overrides the texture for a specific weight patch
@param InWeightmapLayerName weightmap layer name to set the alpha texture. Overrides a specific layer or sets the default texture when name is None
@param InTexture the alpha texture the weightmap will use
@param bInOverrideAlpha sets the weightmap layer's override flag. When false, the weightmap layer will fallback to the default alpha texture
@param bAlwaysMarkDirty mark the package dirty when property changes
```

<a id="sym-173871"></a>

## ULandscapeTexturePatch::GetWeightPatchAlphaTextureTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 811 · prototype

```
const FLandscapeTexturePatchTextureTransform & ULandscapeTexturePatch::GetWeightPatchAlphaTextureTransform(const FName & InWeightmapLayerName) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173546)

<a id="sym-173872"></a>

## ULandscapeTexturePatch::SetWeightPatchAlphaTextureTransform

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 820 · prototype

```
void ULandscapeTexturePatch::SetWeightPatchAlphaTextureTransform(const FName & InWeightmapLayerName,const FLandscapeTexturePatchTextureTransform & InTextureTransform,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173547)

Комментарий исходника

```
Sets the weight texture's alpha UV transform. Transform is applied relative UVSpace unless struct property bInWorldSpaceScale is true
@param InWeightmapLayerName weightmap layer name to set the texture transform
@param InTextureTransform the weight alpha texture's transform
@param bAlwaysMarkDirty mark the package dirty when alpha transform changes
```

<a id="sym-173873"></a>

## ULandscapeTexturePatch::GetWeightPatchAlphaTextureChannel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 823 · prototype

```
ELandscapeTexturePatchTextureChannel ULandscapeTexturePatch::GetWeightPatchAlphaTextureChannel(const FName & InWeightmapLayerName) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173548)

<a id="sym-173874"></a>

## ULandscapeTexturePatch::SetWeightPatchAlphaTextureChannel

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 833 · prototype

```
void ULandscapeTexturePatch::SetWeightPatchAlphaTextureChannel(const FName & InWeightmapLayerName,ELandscapeTexturePatchTextureChannel InTextureChannel,bool bInOverrideAlpha=true,bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173549)

Комментарий исходника

```
Sets the texture patch color channel for all weight patches or set the texture channel for a specific weight patch alpha override
@param InWeightmapLayerName weightmap layer name to set the alpha texture channel. Overrides a specific layer or sets to the default texture channel when name is None
@param InTextureChannel the channel of the texture the alpha mask will use
@param bInOverrideAlpha sets the weightmap layer's override flag. When false, the weightmap layer will fallback to the default alpha channel
@param bAlwaysMarkDirty mark the package dirty when property changes
```

<a id="sym-173875"></a>

## ULandscapeTexturePatch::SetWeightPatchBlendModeOverride

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 836 · prototype

```
void ULandscapeTexturePatch::SetWeightPatchBlendModeOverride(const FName & InWeightmapLayerName,ELandscapeTexturePatchBlendMode BlendMode)
```

[Разбор связанной реализации](symbols-0174.md#sym-173567)

<a id="sym-173876"></a>

## ULandscapeTexturePatch::ClearWeightPatchBlendModeOverride

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 839 · prototype

```
void ULandscapeTexturePatch::ClearWeightPatchBlendModeOverride(const FName & InWeightmapLayerName)
```

[Разбор связанной реализации](symbols-0174.md#sym-173568)

<a id="sym-173877"></a>

## ULandscapeTexturePatch::SetEditVisibilityLayer

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 842 · prototype

```
void ULandscapeTexturePatch::SetEditVisibilityLayer(const FName & InWeightmapLayerName,const bool bEditVisibilityLayer)
```

[Разбор связанной реализации](symbols-0174.md#sym-173569)

<a id="sym-173878"></a>

## ULandscapeTexturePatch::RequestReinitializeHeight

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 972 · prototype

```
void ULandscapeTexturePatch::RequestReinitializeHeight()
```

[Разбор связанной реализации](symbols-0174.md#sym-173466)

Комментарий исходника

```
Given the current initialization settings, reinitialize the height patch.
```

<a id="sym-173879"></a>

## ULandscapeTexturePatch::RequestReinitializeWeights

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 975 · prototype

```
void ULandscapeTexturePatch::RequestReinitializeWeights()
```

[Разбор связанной реализации](symbols-0174.md#sym-173467)

<a id="sym-173880"></a>

## ULandscapeTexturePatch::SnapToLandscape

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 989 · prototype

```
void ULandscapeTexturePatch::SnapToLandscape()
```

[Разбор связанной реализации](symbols-0174.md#sym-173494)

Комментарий исходника

```
Adjusts patch rotation to be aligned to a 90 degree increment relative to the landscape,
adjusts UnscaledPatchCoverage such that it becomes a multiple of landscape quad size, and
adjusts patch location so that the boundaries of the covered area lie on the nearest
landscape vertices.
Note that this doesn't adjust the resolution of the texture that the patch uses, so landscape
vertices within the inside of the patch may still not always align with texture patch pixel
centers (if the resolutions aren't multiples of each other).
```

<a id="sym-173881"></a>

## ULandscapeTexturePatch::GetHeightInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1011 · prototype

```
UTexture2D * ULandscapeTexturePatch::GetHeightInternalTexture()
```

[Разбор связанной реализации](symbols-0174.md#sym-173525)

<a id="sym-173882"></a>

## ULandscapeTexturePatch::GetHeightAlphaRenderTarget

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1012 · prototype

```
UTextureRenderTarget2D * ULandscapeTexturePatch::GetHeightAlphaRenderTarget()
```

[Разбор связанной реализации](symbols-0174.md#sym-173526)

<a id="sym-173883"></a>

## ULandscapeTexturePatch::GetHeightAlphaInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1013 · prototype

```
UTexture2D * ULandscapeTexturePatch::GetHeightAlphaInternalTexture()
```

[Разбор связанной реализации](symbols-0174.md#sym-173527)

<a id="sym-173884"></a>

## ULandscapeTexturePatch::GetWeightPatchRenderTarget

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1015 · prototype

```
UTextureRenderTarget2D * ULandscapeTexturePatch::GetWeightPatchRenderTarget(ULandscapeWeightPatchTextureInfo * WeightPatch)
```

[Разбор связанной реализации](symbols-0174.md#sym-173558)

<a id="sym-173885"></a>

## ULandscapeTexturePatch::GetWeightPatchInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1016 · prototype

```
UTexture2D * ULandscapeTexturePatch::GetWeightPatchInternalTexture(ULandscapeWeightPatchTextureInfo * WeightPatch)
```

[Разбор связанной реализации](symbols-0174.md#sym-173565)

<a id="sym-173886"></a>

## ULandscapeTexturePatch::GetWeightPatchAlphaRenderTarget

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1018 · prototype

```
UTextureRenderTarget2D * ULandscapeTexturePatch::GetWeightPatchAlphaRenderTarget(ULandscapeWeightPatchTextureInfo * WeightPatch,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173563)

Комментарий исходника

```
Returns the default weight patch alpha render target or the specific weight patch override render target
```

<a id="sym-173887"></a>

## ULandscapeTexturePatch::GetWeightPatchAlphaInternalTexture

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1020 · prototype

```
UTexture2D * ULandscapeTexturePatch::GetWeightPatchAlphaInternalTexture(ULandscapeWeightPatchTextureInfo * WeightPatch,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0174.md#sym-173564)

Комментарий исходника

```
Returns the default weight patch alpha internal texture or the specific weight patch override internal texture
```

<a id="sym-173888"></a>

## ULandscapeTexturePatch::UpdateHeightConvertToNativeParamsIfNeeded

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1023 · prototype

```
void ULandscapeTexturePatch::UpdateHeightConvertToNativeParamsIfNeeded()
```

[Разбор связанной реализации](symbols-0174.md#sym-173528)

<a id="sym-173889"></a>

## ULandscapeTexturePatch::GetWeightPatchAlphaSettings

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1028 · prototype

```
FLandscapeTexturePatchAlphaSettings & ULandscapeTexturePatch::GetWeightPatchAlphaSettings(ULandscapeWeightPatchTextureInfo * WeightPatch)
```

[Разбор связанной реализации](symbols-0174.md#sym-173559)

Комментарий исходника

```
If the weight patch overrides the alpha, returns the specific weight patch override settings. Otherwise, returns the default weight patch alpha settings
```

<a id="sym-173890"></a>

## ULandscapeTexturePatch::GetWeightPatchAlphaSettingsConst

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1029 · prototype

```
const FLandscapeTexturePatchAlphaSettings & ULandscapeTexturePatch::GetWeightPatchAlphaSettingsConst(ULandscapeWeightPatchTextureInfo * WeightPatch) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173560)

<a id="sym-173891"></a>

## ULandscapeTexturePatch::GetWeightPatch

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1031 · prototype

```
TObjectPtr<ULandscapeWeightPatchTextureInfo> ULandscapeTexturePatch::GetWeightPatch(const FName & InWeightmapLayerName,const TCHAR * InDebugLogName=TEXT ("ULandscapeTexturePatch::GetWeightPatch")) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173561)

<a id="sym-173892"></a>

## ULandscapeTexturePatch::TransitionHeightSourceModeInternal

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1034 · prototype

```
void ULandscapeTexturePatch::TransitionHeightSourceModeInternal(ELandscapeTexturePatchSourceMode OldMode,ELandscapeTexturePatchSourceMode NewMode)
```

[Разбор связанной реализации](symbols-0174.md#sym-173520)

<a id="sym-173893"></a>

## ULandscapeTexturePatch::GetHeightConvertToNativeParams

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1035 · prototype

```
FLandscapeHeightPatchConvertToNativeParams ULandscapeTexturePatch::GetHeightConvertToNativeParams() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173465)

<a id="sym-173894"></a>

## ULandscapeTexturePatch::ApplyToHeightmap

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1037 · prototype

```
UTextureRenderTarget2D * ULandscapeTexturePatch::ApplyToHeightmap(UE::Landscape::EditLayers::FRenderParams * RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder,UTextureRenderTarget2D * InCombinedResult,const FTransform & LandscapeHeightmapToWorld,bool & bHasRenderedSomething,ERHIAccess OutputAccess=ERHIAccess::None)
```

[Разбор связанной реализации](symbols-0174.md#sym-173457)

<a id="sym-173895"></a>

## ULandscapeTexturePatch::ApplyToWeightmap

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1040 · prototype

```
void ULandscapeTexturePatch::ApplyToWeightmap(UE::Landscape::EditLayers::FRenderParams * RenderParams,UE::Landscape::FRDGBuilderRecorder & RDGBuilderRecorder,ULandscapeWeightPatchTextureInfo * PatchInfo,FTextureResource * InMergedLandscapeTextureResource,int32 LandscapeTextureSliceIndex,const FIntPoint & LandscapeTextureResolution,const FTransform & LandscapeHeightmapToWorld,bool & bHasRenderedSomething,ERHIAccess OutputAccess=ERHIAccess::None)
```

[Разбор связанной реализации](symbols-0174.md#sym-173459)

<a id="sym-173896"></a>

## ULandscapeTexturePatch::GetCommonShaderParams

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1044 · prototype

```
void ULandscapeTexturePatch::GetCommonShaderParams(const FTransform & LandscapeHeightmapToWorldIn,const FIntPoint & SourceResolutionIn,const FIntPoint & DestinationResolutionIn,const FLandscapeTexturePatchTextureTransform & SourceTextureTransformIn,const FLandscapeTexturePatchTextureTransform & AlphaTextureTransformIn,FTransform & PatchToWorldOut,FVector2f & PatchWorldDimensionsOut,FMatrix44f & HeightmapToPatchUVOut,FMatrix44f & HeightmapToPatchUVTransformOut,FMatrix44f & HeightmapAlphaToPatchUVTransformOut,FIntRect & DestinationBoundsOut,FVector2f & EdgeUVDeadBorderOut,float & FalloffWorldMarginOut) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173461)

<a id="sym-173897"></a>

## ULandscapeTexturePatch::GetHeightShaderParams

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1050 · prototype

```
void ULandscapeTexturePatch::GetHeightShaderParams(const FTransform & LandscapeHeightmapToWorldIn,const FIntPoint & SourceResolutionIn,const FIntPoint & DestinationResolutionIn,UE::Landscape::FApplyLandscapeTextureHeightPatchPSParameters & ParamsOut,FIntRect & DestinationBoundsOut) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173463)

<a id="sym-173898"></a>

## ULandscapeTexturePatch::GetWeightShaderParams

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1053 · prototype

```
void ULandscapeTexturePatch::GetWeightShaderParams(const FTransform & LandscapeHeightmapToWorldIn,const FIntPoint & SourceResolutionIn,const FIntPoint & DestinationResolutionIn,const ULandscapeWeightPatchTextureInfo * WeightPatchInfo,UE::Landscape::FApplyLandscapeTextureWeightPatchPSParameters & ParamsOut,FIntRect & DestinationBoundsOut) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173464)

<a id="sym-173899"></a>

## ULandscapeTexturePatch::GetPatchToHeightmapUVs

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1056 · prototype

```
FMatrix44f ULandscapeTexturePatch::GetPatchToHeightmapUVs(const FTransform & LandscapeHeightmapToWorld,int32 PatchSizeX,int32 PatchSizeY,int32 HeightmapSizeX,int32 HeightmapSizeY) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173477)

<a id="sym-173900"></a>

## ULandscapeTexturePatch::ReinitializeHeight

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1057 · prototype

```
void ULandscapeTexturePatch::ReinitializeHeight(UTextureRenderTarget2D * InCombinedResult,const FTransform & LandscapeHeightmapToWorld)
```

[Разбор связанной реализации](symbols-0174.md#sym-173470)

<a id="sym-173901"></a>

## ULandscapeTexturePatch::ReinitializeWeightPatch

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1061 · prototype

```
void ULandscapeTexturePatch::ReinitializeWeightPatch(ULandscapeWeightPatchTextureInfo * PatchInfo,FTextureResource * InputResource,FIntPoint ResourceSize,int32 SliceIndex,const FTransform & LandscapeHeightmapToWorld)
```

[Разбор связанной реализации](symbols-0174.md#sym-173474)

Комментарий исходника

```
@param SliceIndex set to a negative value when not using a Texture2DArray
```

<a id="sym-173902"></a>

## ULandscapeTexturePatch::WeightPatchCanRender

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1065 · prototype

```
bool ULandscapeTexturePatch::WeightPatchCanRender(const ULandscapeWeightPatchTextureInfo & InWeightPatch) const
```

[Разбор связанной реализации](symbols-0174.md#sym-173485)

<a id="sym-173903"></a>

## ULandscapeTexturePatch::ResetHeightRenderTargetFormat

Plugins/Editor/LandscapePatch/Source/LandscapePatch/Public/LandscapeTexturePatch.h, строка 1067 · prototype

```
void ULandscapeTexturePatch::ResetHeightRenderTargetFormat()
```

[Разбор связанной реализации](symbols-0174.md#sym-173530)

<a id="sym-173904"></a>

## FLandscapePatchEditorOnlyModule::StartupModule

Plugins/Editor/LandscapePatch/Source/LandscapePatchEditorOnly/Private/LandscapePatchEditorOnlyModule.cpp, строка 15 · function

```
void FLandscapePatchEditorOnlyModule::StartupModule()
```

AST · строки 15–29

```
17 Вызывает FLandscapePatchUIStyle::Initialize()
19 Если (GUnrealEd)
22   Объявляет — TSharedPtr<FLandscapeTexturePatchVisualizer> Visualizer = MakeShared<FLandscapeTexturePatchVisualizer>();
23   Вызывает GUnrealEd->RegisterComponentVisualizer(ULandscapeTexturePatch::StaticClass()->GetFName(), Visualizer)
26   Вызывает Visualizer->OnRegister()
27   Вызывает VisualizersToUnregisterOnShutdown.Add(ULandscapeTexturePatch::StaticClass()->GetFName())
```

<a id="sym-173905"></a>

## FLandscapePatchEditorOnlyModule::ShutdownModule

Plugins/Editor/LandscapePatch/Source/LandscapePatchEditorOnly/Private/LandscapePatchEditorOnlyModule.cpp, строка 31 · function

```
void FLandscapePatchEditorOnlyModule::ShutdownModule()
```

AST · строки 31–52

```
33 Если (GUnrealEd)
35   Перебор — for (const FName& Name : VisualizersToUnregisterOnShutdown)
37     Вызывает GUnrealEd->UnregisterComponentVisualizer(Name)
42 Объявляет — FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
43 Если (PropertyEditorModule)
45   Перебор — for (const FName& ClassName : ClassesToUnregisterOnShutdown)
47     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(ClassName)
51 Вызывает FLandscapePatchUIStyle::Shutdown()
```

<a id="sym-173906"></a>

## FLandscapePatchUIStyle::Get

Plugins/Editor/LandscapePatch/Source/LandscapePatchEditorOnly/Private/LandscapePatchUIStyle.cpp, строка 14 · function

```
TSharedPtr<class ISlateStyle> FLandscapePatchUIStyle::Get()
```

AST · строки 14–14

```
14 Возвращает StyleSet
```

<a id="sym-173907"></a>

## FLandscapePatchUIStyle::GetStyleSetName

Plugins/Editor/LandscapePatch/Source/LandscapePatchEditorOnly/Private/LandscapePatchUIStyle.cpp, строка 16 · function

```
FName FLandscapePatchUIStyle::GetStyleSetName()
```

AST · строки 16–20

```
18 Объявляет — static FName LandscapePatchStyleName(TEXT("LandscapePatchUIStyle"));
19 Возвращает LandscapePatchStyleName
```

<a id="sym-173908"></a>

## FLandscapePatchUIStyle::Initialize

Plugins/Editor/LandscapePatch/Source/LandscapePatchEditorOnly/Private/LandscapePatchUIStyle.cpp, строка 22 · function

```
void FLandscapePatchUIStyle::Initialize()
```

AST · строки 22–51

```
25 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
26 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
27 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
28 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
29 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
32 Если (StyleSet.IsValid())
34   Завершает вызов без значения
37 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet(GetStyleSetName()))
39 Вызывает StyleSet->SetContentRoot(IPluginManager::Get().FindPlugin(TEXT("LandscapePatch"))->GetContentDir())
40 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
43 Вызывает StyleSet->Set("ClassIcon.LandscapePatchEditLayer", new IMAGE_BRUSH_SVG("Icons/LandscapePatchEditLayer_16", Icon16x16))
44 Вызывает StyleSet->Set("ClassThumbnail.LandscapePatchEditLayer", new IMAGE_BRUSH_SVG("Icons/LandscapePatchEditLayer_64", Icon64x64))
47 Вызывает StyleSet->Set("ClassIcon.LandscapePatchComponent", new IMAGE_BRUSH_SVG("Icons/LandscapePatchComponent_16", Icon16x16))
48 Вызывает StyleSet->Set("ClassThumbnail.LandscapePatchComponent", new IMAGE_BRUSH_SVG("Icons/LandscapePatchComponent_64", Icon64x64))
50 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-173909"></a>

## FLandscapePatchUIStyle::Shutdown

Plugins/Editor/LandscapePatch/Source/LandscapePatchEditorOnly/Private/LandscapePatchUIStyle.cpp, строка 55 · function

```
void FLandscapePatchUIStyle::Shutdown()
```

AST · строки 55–63

```
57 Если (StyleSet.IsValid())
59   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
60   Вызывает ensure(StyleSet.IsUnique())
61   Вызывает StyleSet.Reset()
```

<a id="sym-173910"></a>

## FLandscapePatchUIStyle::Initialize

Plugins/Editor/LandscapePatch/Source/LandscapePatchEditorOnly/Private/LandscapePatchUIStyle.h, строка 10 · prototype

```
void FLandscapePatchUIStyle::Initialize()
```

[Разбор связанной реализации](symbols-0174.md#sym-173908)

<a id="sym-173911"></a>

## FLandscapePatchUIStyle::Shutdown

Plugins/Editor/LandscapePatch/Source/LandscapePatchEditorOnly/Private/LandscapePatchUIStyle.h, строка 12 · prototype

```
void FLandscapePatchUIStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0174.md#sym-173909)

<a id="sym-173912"></a>

## FLandscapePatchUIStyle::Get

Plugins/Editor/LandscapePatch/Source/LandscapePatchEditorOnly/Private/LandscapePatchUIStyle.h, строка 14 · prototype

```
TSharedPtr<class ISlateStyle> FLandscapePatchUIStyle::Get()
```

[Разбор связанной реализации](symbols-0174.md#sym-173906)

<a id="sym-173913"></a>

## FLandscapePatchUIStyle::GetStyleSetName

Plugins/Editor/LandscapePatch/Source/LandscapePatchEditorOnly/Private/LandscapePatchUIStyle.h, строка 16 · prototype

```
FName FLandscapePatchUIStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0174.md#sym-173907)

<a id="sym-173914"></a>

## FLandscapeTexturePatchVisualizer::DrawVisualization

Plugins/Editor/LandscapePatch/Source/LandscapePatchEditorOnly/Private/LandscapeTexturePatchVisualizer.cpp, строка 9 · function

```
void FLandscapeTexturePatchVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 9–25

```
11 Объявляет — FColor Color = FColor::Red;
12 Объявляет — float Thickness = 3;
13 Объявляет — float DepthBias = 1;
14 Объявляет — bool bScreenSpace = 1;
16 Если (const ULandscapeTexturePatch* Patch = Cast<ULandscapeTexturePatch>(Component); (Patch != nullptr) && Patch->IsEnabled())
18   Объявляет — FTransform PatchToWorld = Patch->GetPatchToWorldTransform();
19   Вызывает DrawRectangle(PDI, PatchToWorld.GetTranslation(), PatchToWorld.GetUnitAxis(EAxis::X), PatchToWorld.GetUnitAxis(EAxis::Y), Color, Patch->GetUnscaledCoverage().X * PatchToWorld.GetScale3D().X, Patch->GetUnscaledCoverage().Y * PatchToWorld.GetScale3D().Y, SDPG_Foreground, Thickness, DepthBias, bScreenSpace)
```

<a id="sym-173915"></a>

## FLandscapeTexturePatchVisualizer::DrawVisualization

Plugins/Editor/LandscapePatch/Source/LandscapePatchEditorOnly/Private/LandscapeTexturePatchVisualizer.h, строка 16 · prototype

```
UE_API void FLandscapeTexturePatchVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0174.md#sym-173914)

<a id="sym-173916"></a>

## FLandscapePatchEditorOnlyModule::StartupModule

Plugins/Editor/LandscapePatch/Source/LandscapePatchEditorOnly/Public/LandscapePatchEditorOnlyModule.h, строка 13 · prototype

```
void FLandscapePatchEditorOnlyModule::StartupModule()
```

[Разбор связанной реализации](symbols-0174.md#sym-173904)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-173917"></a>

## FLandscapePatchEditorOnlyModule::ShutdownModule

Plugins/Editor/LandscapePatch/Source/LandscapePatchEditorOnly/Public/LandscapePatchEditorOnlyModule.h, строка 14 · prototype

```
void FLandscapePatchEditorOnlyModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0174.md#sym-173905)

<a id="sym-173918"></a>

## IMPLEMENT_MODULE

Plugins/Editor/LiveUpdateForSlate/Source/LiveUpdateForSlate/Private/LiveUpdateForSlate.cpp, строка 18 · function

```
IMPLEMENT_MODULE(FLiveUpdateForSlateModule,LiveUpdateForSlate)
```

Границы Ctags · строки 18–37

```
22 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
24   Вызывает SettingsModule->RegisterSettings("Editor", "Plugins", "Live Update for Slate", LOCTEXT("LiveUpdateSlateSettingsName", "Live Update for Slate"), LOCTEXT("LiveUpdateSlateSettingsDescription", "Live Update for Slate"), GetMutableDefault<ULiveUpdateSlateSettings>() )
31 Ветка препроцессора — #if WITH_LIVE_CODING
32   Если (ILiveCodingModule* LiveCoding = FModuleManager::LoadModulePtr<ILiveCodingModule>(LIVE_CODING_MODULE_NAME))
34     Записывает в OnPatchCompleteHandle значение LiveCoding->GetOnPatchCompleteDelegate().AddRaw(this, &FLiveUpdateForSlateModule::OnPatchComplete)
```

<a id="sym-173919"></a>

## FLiveUpdateForSlateModule::ShutdownModule

Plugins/Editor/LiveUpdateForSlate/Source/LiveUpdateForSlate/Private/LiveUpdateForSlate.cpp, строка 39 · function

```
void FLiveUpdateForSlateModule::ShutdownModule()
```

AST · строки 39–52

```
41 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
43   Вызывает SettingsModule->UnregisterSettings("Editor", "Plugins", "Live Update for Slate")
46 Ветка препроцессора — #if WITH_LIVE_CODING
47   Если (ILiveCodingModule* LiveCoding = FModuleManager::LoadModulePtr<ILiveCodingModule>(LIVE_CODING_MODULE_NAME))
49     Вызывает LiveCoding->GetOnPatchCompleteDelegate().Remove(OnPatchCompleteHandle)
```

<a id="sym-173920"></a>

## FLiveUpdateForSlateModule::OnPatchComplete

Plugins/Editor/LiveUpdateForSlate/Source/LiveUpdateForSlate/Private/LiveUpdateForSlate.cpp, строка 54 · function

```
void FLiveUpdateForSlateModule::OnPatchComplete()
```

AST · строки 54–82

```
56 Объявляет — ULiveUpdateSlateSettings* Settings = GetMutableDefault<ULiveUpdateSlateSettings>();
59 Если (!Settings->bEnableLiveUpdateForSlate)
61   Завершает вызов без значения
65 Вызывает FGlobalTabmanager::Get()->SaveAllVisualState()
68 Объявляет — const bool bRead = true;
69 Вызывает GConfig->Flush(bRead, GEditorLayoutIni)
71 Объявляет — UAssetEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
72 Объявляет — TArray<UObject*> OpenedAssets = Subsystem->GetAllEditedAssets();
75 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
76 Вызывает MainFrameModule.RecreateDefaultMainFrame(false, false)
78 Перебор — for (const UObject* Asset : OpenedAssets)
80   Вызывает Subsystem->OpenEditorForAsset(Asset)
```

<a id="sym-173921"></a>

## FLiveUpdateForSlateModule::StartupModule

Plugins/Editor/LiveUpdateForSlate/Source/LiveUpdateForSlate/Public/LiveUpdateForSlate.h, строка 13 · prototype

```
void FLiveUpdateForSlateModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-173922"></a>

## FLiveUpdateForSlateModule::ShutdownModule

Plugins/Editor/LiveUpdateForSlate/Source/LiveUpdateForSlate/Public/LiveUpdateForSlate.h, строка 14 · prototype

```
void FLiveUpdateForSlateModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0174.md#sym-173919)

<a id="sym-173923"></a>

## FLiveUpdateForSlateModule::OnPatchComplete

Plugins/Editor/LiveUpdateForSlate/Source/LiveUpdateForSlate/Public/LiveUpdateForSlate.h, строка 17 · prototype

```
void FLiveUpdateForSlateModule::OnPatchComplete()
```

[Разбор связанной реализации](symbols-0174.md#sym-173920)

<a id="sym-173924"></a>

## FPortableObjectFileDataSourceModule::StartupModule

Plugins/Editor/Localization/PortableObjectFileDataSource/Source/PortableObjectFileDataSource/Private/PortableObjectFileDataSourceModule.cpp, строка 19 · function

```
void FPortableObjectFileDataSourceModule::StartupModule()
```

AST · строки 19–98

```
21 Если (GIsEditor && !IsRunningCommandlet())
23   Объявляет — ContentBrowserFileData::FFileConfigData PoFileConfig;
25   Объявляет — static const FText PoReadOnlyError = LOCTEXT("PoReadOnlyError", "Portable Object files are managed by the localization pipeline");
27   Объявляет — auto PoCanCreate = [](const FName /*InDestFolderPath*/, const FString& /*InDestFolder*/, FText* OutErrorMsg) { ContentBrowserFileData::SetOptionalErrorMessage(OutErrorMsg, PoReadOnlyError); return false; };
33   Объявляет — auto PoCanDeleteOrDuplicate = [](const FName /*InFilePath*/, const FString& /*InFilename*/, FText* OutErrorMsg) { ContentBrowserFileData::SetOptionalErrorMessage(OutErrorMsg, PoReadOnlyError); return false; };
39   Объявляет — auto PoCanRename = [](const FName /*InFilePath*/, const FString& /*InFilename*/, const FString* /*InNewName*/, FText* OutErrorMsg) { ContentBrowserFileData::SetOptionalErrorMessage(OutErrorMsg, PoReadOnlyError); return false; };
45   Объявляет — auto PoCanCopyOrMove = [](const FName /*InFilePath*/, const FString& /*InFilename*/, const FString& /*InDestFolder*/, FText* OutErrorMsg) { ContentBrowserFileData::SetOptionalErrorMessage(OutErrorMsg, PoReadOnlyError); return false; };
51   Объявляет — ContentBrowserFileData::FDirectoryActions PoDirectoryActions;
52   Вызывает PoDirectoryActions.CanCreate.BindStatic(PoCanCreate)
53   Вызывает PoDirectoryActions.CanDelete.BindStatic(PoCanDeleteOrDuplicate)
54   Вызывает PoDirectoryActions.CanRename.BindStatic(PoCanRename)
55   Вызывает PoDirectoryActions.CanCopy.BindStatic(PoCanCopyOrMove)
56   Вызывает PoDirectoryActions.CanMove.BindStatic(PoCanCopyOrMove)
57   Вызывает PoDirectoryActions.PassesFilter.BindStatic(&ContentBrowserFileData::FDefaultFileActions::ItemPassesFilter, false)
58   Вызывает PoDirectoryActions.GetAttribute.BindStatic(&ContentBrowserFileData::FDefaultFileActions::GetItemAttribute)
59   Вызывает PoFileConfig.SetDirectoryActions(PoDirectoryActions)
61   Объявляет — ContentBrowserFileData::FFileActions PoFileActions;
62   Записывает в PoFileActions.TypeExtension значение TEXT("po")
63   Записывает в PoFileActions.TypeName значение FTopLevelAssetPath(TEXT("/Script/PortableObject.PortableObject"))
64   Записывает в PoFileActions.TypeDisplayName значение LOCTEXT("TypeName", "Portable Object")
65   Записывает в PoFileActions.TypeShortDescription значение LOCTEXT("TypeShortDescription", "Portable Object")
66   Записывает в PoFileActions.TypeFullDescription значение LOCTEXT("TypeFullDescription", "Portable Object (PO) Translation Data")
67   Записывает в PoFileActions.TypeColor значение FColor(200, 191, 231)
68   Вызывает PoFileActions.CanCreate.BindStatic(PoCanCreate)
69   Вызывает PoFileActions.CanDelete.BindStatic(PoCanDeleteOrDuplicate)
70   Вызывает PoFileActions.CanRename.BindStatic(PoCanRename)
71   Вызывает PoFileActions.CanCopy.BindStatic(PoCanCopyOrMove)
72   Вызывает PoFileActions.CanMove.BindStatic(PoCanCopyOrMove)
73   Вызывает PoFileActions.CanDuplicate.BindStatic(PoCanDeleteOrDuplicate)
74   Вызывает PoFileActions.CanEdit.BindRaw(this, &FPortableObjectFileDataSourceModule::CanEditFile)
75   Вызывает PoFileActions.PassesFilter.BindStatic(&ContentBrowserFileData::FDefaultFileActions::ItemPassesFilter, true)
76   Вызывает PoFileActions.GetAttribute.BindStatic(&ContentBrowserFileData::FDefaultFileActions::GetItemAttribute)
77   Вызывает PoFileConfig.RegisterFileActions(PoFileActions)
80   Вызывает PoFileDataSource.Reset(NewObject<UContentBrowserFileDataSource>(GetTransientPackage(), "PortableObjectData"))
81   Вызывает PoFileDataSource->Initialize(PoFileConfig)
85   Объявляет — TArray<FString> RootPaths;
86   Вызывает FPackageName::QueryRootContentPaths(RootPaths)
87   Перебор — for (const FString& RootPath : RootPaths)
89     Вызывает OnContentPathMounted(RootPath, FPackageName::LongPackageNameToFilename(RootPath))
94   Вызывает FPackageName::OnContentPathMounted().AddRaw(this, &FPortableObjectFileDataSourceModule::OnContentPathMounted)
95   Вызывает FPackageName::OnContentPathDismounted().AddRaw(this, &FPortableObjectFileDataSourceModule::OnContentPathDismounted)
96   Вызывает LocalizationDelegates::OnLocalizationTargetDataUpdated.AddRaw(this, &FPortableObjectFileDataSourceModule::OnLocalizationTargetDataUpdated)
```

<a id="sym-173925"></a>

## FPortableObjectFileDataSourceModule::StartupModule::__anonf3a06c540102

Plugins/Editor/Localization/PortableObjectFileDataSource/Source/PortableObjectFileDataSource/Private/PortableObjectFileDataSourceModule.cpp, строка 28 · function

```
FPortableObjectFileDataSourceModule::StartupModule::__anonf3a06c540102(const FName , const FString& , FText* OutErrorMsg)
```

Лямбда AST · строки 28–31

```
27 Захват лямбды — []
29 Вызывает ContentBrowserFileData::SetOptionalErrorMessage(OutErrorMsg, PoReadOnlyError)
30 Возвращает false
```

<a id="sym-173926"></a>

## FPortableObjectFileDataSourceModule::StartupModule::__anonf3a06c540202

Plugins/Editor/Localization/PortableObjectFileDataSource/Source/PortableObjectFileDataSource/Private/PortableObjectFileDataSourceModule.cpp, строка 34 · function

```
FPortableObjectFileDataSourceModule::StartupModule::__anonf3a06c540202(const FName , const FString& , FText* OutErrorMsg)
```

Лямбда AST · строки 34–37

```
33 Захват лямбды — []
35 Вызывает ContentBrowserFileData::SetOptionalErrorMessage(OutErrorMsg, PoReadOnlyError)
36 Возвращает false
```

<a id="sym-173927"></a>

## FPortableObjectFileDataSourceModule::StartupModule::__anonf3a06c540302

Plugins/Editor/Localization/PortableObjectFileDataSource/Source/PortableObjectFileDataSource/Private/PortableObjectFileDataSourceModule.cpp, строка 40 · function

```
FPortableObjectFileDataSourceModule::StartupModule::__anonf3a06c540302(const FName , const FString& , const FString* , FText* OutErrorMsg)
```

Лямбда AST · строки 40–43

```
39 Захват лямбды — []
41 Вызывает ContentBrowserFileData::SetOptionalErrorMessage(OutErrorMsg, PoReadOnlyError)
42 Возвращает false
```

<a id="sym-173928"></a>

## FPortableObjectFileDataSourceModule::StartupModule::__anonf3a06c540402

Plugins/Editor/Localization/PortableObjectFileDataSource/Source/PortableObjectFileDataSource/Private/PortableObjectFileDataSourceModule.cpp, строка 46 · function

```
FPortableObjectFileDataSourceModule::StartupModule::__anonf3a06c540402(const FName , const FString& , const FString& , FText* OutErrorMsg)
```

Лямбда AST · строки 46–49

```
45 Захват лямбды — []
47 Вызывает ContentBrowserFileData::SetOptionalErrorMessage(OutErrorMsg, PoReadOnlyError)
48 Возвращает false
```

<a id="sym-173929"></a>

## FPortableObjectFileDataSourceModule::ShutdownModule

Plugins/Editor/Localization/PortableObjectFileDataSource/Source/PortableObjectFileDataSource/Private/PortableObjectFileDataSourceModule.cpp, строка 100 · function

```
void FPortableObjectFileDataSourceModule::ShutdownModule()
```

AST · строки 100–107

```
102 Вызывает FPackageName::OnContentPathMounted().RemoveAll(this)
103 Вызывает FPackageName::OnContentPathDismounted().RemoveAll(this)
104 Вызывает LocalizationDelegates::OnLocalizationTargetDataUpdated.RemoveAll(this)
106 Вызывает PoFileDataSource.Reset()
```

<a id="sym-173930"></a>

## FPortableObjectFileDataSourceModule::RegisterCanEditFileOverride

Plugins/Editor/Localization/PortableObjectFileDataSource/Source/PortableObjectFileDataSource/Private/PortableObjectFileDataSourceModule.cpp, строка 109 · function

```
FDelegateHandle FPortableObjectFileDataSourceModule::RegisterCanEditFileOverride(FCanEditFileDelegate && Delegate)
```

AST · строки 109–114

```
111 Объявляет — FDelegateHandle Handle(FDelegateHandle::GenerateNewHandle);
112 Вызывает CanEditFileOverrides.Add(MakeTuple(Handle, MoveTemp(Delegate)))
113 Возвращает Handle
```

<a id="sym-173931"></a>

## FPortableObjectFileDataSourceModule::UnregisterCanEditFileOverride

Plugins/Editor/Localization/PortableObjectFileDataSource/Source/PortableObjectFileDataSource/Private/PortableObjectFileDataSourceModule.cpp, строка 116 · function

```
void FPortableObjectFileDataSourceModule::UnregisterCanEditFileOverride(const FDelegateHandle & Handle)
```

AST · строки 116–127

```
118 Объявляет — const int32 DelegateIndex = CanEditFileOverrides.IndexOfByPredicate([&Handle](const TTuple<FDelegateHandle, FCanEditFileDelegate>& DelegatePair) { return DelegatePair.Key == Handle; });
123 Если (DelegateIndex != INDEX_NONE)
125   Вызывает CanEditFileOverrides.RemoveAt(DelegateIndex, EAllowShrinking::No)
```

<a id="sym-173932"></a>

## FPortableObjectFileDataSourceModule::UnregisterCanEditFileOverride::__anonf3a06c540502

Plugins/Editor/Localization/PortableObjectFileDataSource/Source/PortableObjectFileDataSource/Private/PortableObjectFileDataSourceModule.cpp, строка 119 · function

```
FPortableObjectFileDataSourceModule::UnregisterCanEditFileOverride::__anonf3a06c540502(const TTuple<FDelegateHandle, FCanEditFileDelegate>& DelegatePair)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [&Handle]
120 Возвращает DelegatePair.Key == Handle
```

<a id="sym-173933"></a>

## FPortableObjectFileDataSourceModule::OnContentPathMounted

Plugins/Editor/Localization/PortableObjectFileDataSource/Source/PortableObjectFileDataSource/Private/PortableObjectFileDataSourceModule.cpp, строка 130 · function

```
void FPortableObjectFileDataSourceModule::OnContentPathMounted(const FString & InAssetPath,const FString & InFilesystemPath)
```

AST · строки 130–141

```
132 Если (PoFileDataSource)
134   Объявляет — const FString LocalizationTargetFolder = InFilesystemPath / TEXT("Localization");
135   Объявляет — const FString VirtualMountPath = InAssetPath / TEXT("Localization");
136   Если (FPaths::DirectoryExists(LocalizationTargetFolder) && !PoFileDataSource->HasFileMount(*VirtualMountPath))
138     Вызывает PoFileDataSource->AddFileMount(*VirtualMountPath, LocalizationTargetFolder)
```

<a id="sym-173934"></a>

## FPortableObjectFileDataSourceModule::OnContentPathDismounted

Plugins/Editor/Localization/PortableObjectFileDataSource/Source/PortableObjectFileDataSource/Private/PortableObjectFileDataSourceModule.cpp, строка 143 · function

```
void FPortableObjectFileDataSourceModule::OnContentPathDismounted(const FString & InAssetPath,const FString & InFilesystemPath)
```

AST · строки 143–149

```
145 Если (PoFileDataSource)
147   Вызывает PoFileDataSource->RemoveFileMount(*(InAssetPath / TEXT("Localization")))
```

<a id="sym-173935"></a>

## FPortableObjectFileDataSourceModule::OnLocalizationTargetDataUpdated

Plugins/Editor/Localization/PortableObjectFileDataSource/Source/PortableObjectFileDataSource/Private/PortableObjectFileDataSourceModule.cpp, строка 151 · function

```
void FPortableObjectFileDataSourceModule::OnLocalizationTargetDataUpdated(const FString & InLocalizationTargetPath)
```

AST · строки 151–169

```
153 Если (PoFileDataSource)
156   Объявляет — const FString LocalizationTargetFolder = FPaths::GetPath(InLocalizationTargetPath);
158   Объявляет — FString LocalizationTargetAssetPath;
159   Если (FPaths::DirectoryExists(LocalizationTargetFolder) && FPackageName::TryConvertFilenameToLongPackageName(LocalizationTargetFolder, LocalizationTargetAssetPath))
163     Если (!PoFileDataSource->HasFileMount(*LocalizationTargetAssetPath))
165       Вызывает PoFileDataSource->AddFileMount(*LocalizationTargetAssetPath, LocalizationTargetFolder)
```

<a id="sym-173936"></a>

## FPortableObjectFileDataSourceModule::CanEditFile

Plugins/Editor/Localization/PortableObjectFileDataSource/Source/PortableObjectFileDataSource/Private/PortableObjectFileDataSourceModule.cpp, строка 171 · function

```
bool FPortableObjectFileDataSourceModule::CanEditFile(const FName InFilePath,const FString & InFilename,FText * OutErrorMsg)
```

AST · строки 171–188

```
173 Цикл — for (auto DelegateIt = CanEditFileOverrides.CreateIterator(); DelegateIt; ++DelegateIt)
175   Если (!DelegateIt->Value.IsBound())
177     Вызывает DelegateIt.RemoveCurrent()
178     Переходит к следующей итерации — continue;
181   Если (!DelegateIt->Value.Execute(InFilePath, InFilename, OutErrorMsg))
183     Возвращает false
187 Возвращает true
```

<a id="sym-173937"></a>

## IMPLEMENT_MODULE

Plugins/Editor/Localization/PortableObjectFileDataSource/Source/PortableObjectFileDataSource/Private/PortableObjectFileDataSourceModule.cpp, строка 195 · prototype

```
IMPLEMENT_MODULE(FPortableObjectFileDataSourceModule,PortableObjectFileDataSource)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-173938"></a>

## IPortableObjectFileDataSourceModule::Get

Plugins/Editor/Localization/PortableObjectFileDataSource/Source/PortableObjectFileDataSource/Public/IPortableObjectFileDataSourceModule.h, строка 11 · function

```
IPortableObjectFileDataSourceModule & IPortableObjectFileDataSourceModule::Get()
```

Границы Ctags · строки 11–14

```
13 Возвращает FModuleManager::LoadModuleChecked<IPortableObjectFileDataSourceModule>("PortableObjectFileDataSource")
```

<a id="sym-173939"></a>

## IPortableObjectFileDataSourceModule::GetPtr

Plugins/Editor/Localization/PortableObjectFileDataSource/Source/PortableObjectFileDataSource/Public/IPortableObjectFileDataSourceModule.h, строка 16 · function

```
IPortableObjectFileDataSourceModule * IPortableObjectFileDataSourceModule::GetPtr()
```

AST · строки 16–19

```
18 Возвращает FModuleManager::GetModulePtr<IPortableObjectFileDataSourceModule>("PortableObjectFileDataSource")
```

<a id="sym-173940"></a>

## IPortableObjectFileDataSourceModule::RegisterCanEditFileOverride

Plugins/Editor/Localization/PortableObjectFileDataSource/Source/PortableObjectFileDataSource/Public/IPortableObjectFileDataSourceModule.h, строка 27 · prototype

```
FDelegateHandle IPortableObjectFileDataSourceModule::RegisterCanEditFileOverride(FCanEditFileDelegate && Delegate)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-173941"></a>

## IPortableObjectFileDataSourceModule::UnregisterCanEditFileOverride

Plugins/Editor/Localization/PortableObjectFileDataSource/Source/PortableObjectFileDataSource/Public/IPortableObjectFileDataSourceModule.h, строка 32 · prototype

```
void IPortableObjectFileDataSourceModule::UnregisterCanEditFileOverride(const FDelegateHandle & Handle)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-173942"></a>

## FMacGraphicsSwitchingModule::StartupModule

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingModule.cpp, строка 25 · prototype

```
void FMacGraphicsSwitchingModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-173943"></a>

## FMacGraphicsSwitchingModule::ShutdownModule

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingModule.cpp, строка 26 · prototype

```
void FMacGraphicsSwitchingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0174.md#sym-173949)

<a id="sym-173944"></a>

## FMacGraphicsSwitchingModule::Initialize

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingModule.cpp, строка 29 · prototype

```
void FMacGraphicsSwitchingModule::Initialize(TSharedPtr<SWindow> InRootWindow,bool bIsRunningStartupDialog)
```

[Разбор связанной реализации](symbols-0174.md#sym-173947)

<a id="sym-173945"></a>

## FMacGraphicsSwitchingModule::AddGraphicsSwitcher

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingModule.cpp, строка 30 · prototype

```
void FMacGraphicsSwitchingModule::AddGraphicsSwitcher(FToolBarBuilder & ToolBarBuilder)
```

[Разбор связанной реализации](symbols-0174.md#sym-173948)

<a id="sym-173946"></a>

## IMPLEMENT_MODULE

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingModule.cpp, строка 36 · function

```
IMPLEMENT_MODULE(FMacGraphicsSwitchingModule,MacGraphicsSwitching)
```

Границы Ctags · строки 36–57

```
41 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
42 Если ( SettingsModule != nullptr )
44   Вызывает SettingsModule->RegisterSettings( "Editor", "Plugins", "MacGraphicsSwitching", LOCTEXT( "MacGraphicsSwitchingSettingsName", "Graphics Switching"), LOCTEXT( "MacGraphicsSwitchingSettingsDescription", "Settings for macOS graphics switching"), GetMutableDefault< UMacGraphicsSwitchingSettings >() )
50   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
51   Вызывает PropertyModule.RegisterCustomClassLayout("MacGraphicsSwitchingSettings", FOnGetDetailCustomizationInstance::CreateStatic(&FMacGraphicsSwitchingSettingsDetails::MakeInstance))
52   Вызывает PropertyModule.NotifyCustomizationModuleChanged()
54   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
55   Вызывает MainFrameModule.OnMainFrameCreationFinished().AddRaw( this, &FMacGraphicsSwitchingModule::Initialize )
```

<a id="sym-173947"></a>

## FMacGraphicsSwitchingModule::Initialize

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingModule.cpp, строка 59 · function

```
void FMacGraphicsSwitchingModule::Initialize(TSharedPtr<SWindow> InRootWindow,bool bIsRunningStartupDialog)
```

AST · строки 59–83

```
61 Если ( !bIsRunningStartupDialog )
63   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
64   Вызывает MainFrameModule.OnMainFrameCreationFinished().RemoveAll(this)
66   Вызывает FMacGraphicsSwitchingStyle::Initialize()
68   Объявляет — bool MacUseAutomaticGraphicsSwitching = false;
69   Если ( GConfig->GetBool(TEXT("/Script/MacGraphicsSwitching.MacGraphicsSwitchingSettings"), TEXT("bShowGraphicsSwitching"), MacUseAutomaticGraphicsSwitching, GEditorSettingsIni) && MacUseAutomaticGraphicsSwitching )
```

<a id="sym-173948"></a>

## FMacGraphicsSwitchingModule::AddGraphicsSwitcher

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingModule.cpp, строка 85 · function

```
void FMacGraphicsSwitchingModule::AddGraphicsSwitcher(FToolBarBuilder & ToolBarBuilder)
```

AST · строки 85–88

```
87 Вызывает ToolBarBuilder.AddWidget( SNew( SMacGraphicsSwitchingWidget ).bLiveSwitching(true) )
```

<a id="sym-173949"></a>

## FMacGraphicsSwitchingModule::ShutdownModule

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingModule.cpp, строка 90 · function

```
void FMacGraphicsSwitchingModule::ShutdownModule()
```

AST · строки 90–119

```
93 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
94 Если ( SettingsModule != nullptr )
96   Вызывает SettingsModule->UnregisterSettings( "Editor", "Plugins", "MacGraphicsSwitching" )
99 Если ( FModuleManager::Get().IsModuleLoaded("LevelEditor") && NotificationBarExtender.IsValid() )
101   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
106 Если ( FModuleManager::Get().IsModuleLoaded("MainFrame") )
108   Вызывает FMacGraphicsSwitchingStyle::Shutdown()
110   Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::GetModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
111   Вызывает MainFrameModule.OnMainFrameCreationFinished().RemoveAll(this)
114 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
116   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
117   Вызывает PropertyEditorModule.UnregisterCustomClassLayout("MacGraphicsSwitchingSettings")
```

<a id="sym-173950"></a>

## UMacGraphicsSwitchingSettings::UMacGraphicsSwitchingSettings

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingSettings.cpp, строка 6 · function

```
UMacGraphicsSwitchingSettings::UMacGraphicsSwitchingSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6–9

```
7 Инициализирует — : Super(ObjectInitializer)
8 Пустое тело функции.
```

<a id="sym-173951"></a>

## FMacGraphicsSwitchingSettingsDetails::MakeInstance

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingSettingsDetails.cpp, строка 12 · function

```
TSharedRef<IDetailCustomization> FMacGraphicsSwitchingSettingsDetails::MakeInstance()
```

AST · строки 12–15

```
14 Возвращает MakeShareable(new FMacGraphicsSwitchingSettingsDetails())
```

<a id="sym-173952"></a>

## FMacGraphicsSwitchingSettingsDetails::CustomizeDetails

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingSettingsDetails.cpp, строка 17 · function

```
void FMacGraphicsSwitchingSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 17–36

```
19 Объявляет — TSharedRef<IPropertyHandle> PreferredRendererPropertyHandle = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UMacGraphicsSwitchingSettings, RendererID));
20 Вызывает DetailLayout.HideProperty("RendererID")
22 Объявляет — IDetailCategoryBuilder& AccessorCategory = DetailLayout.EditCategory( "RHI" );
23 Операция — AccessorCategory.AddCustomRow( LOCTEXT("PreferredRenderer", "Preferred Renderer") ) .NameContent() [ PreferredRendererPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(113) .MaxDesiredWidth(113) [ SNew(SMacGraphicsSwitchingWidget) .bLiveSwitching(false) .PreferredRendererPropertyHandle(PreferredRendererPropertyHandle) ]
```

<a id="sym-173953"></a>

## FMacGraphicsSwitchingSettingsDetails::MakeInstance

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingSettingsDetails.h, строка 12 · prototype

```
TSharedRef<IDetailCustomization> FMacGraphicsSwitchingSettingsDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0174.md#sym-173951)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-173954"></a>

## FMacGraphicsSwitchingSettingsDetails::CustomizeDetails

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingSettingsDetails.h, строка 15 · prototype

```
void FMacGraphicsSwitchingSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0174.md#sym-173952)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-173955"></a>

## FMacGraphicsSwitchingStyle::Get

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingStyle.cpp, строка 15 · function

```
TSharedPtr<class ISlateStyle> FMacGraphicsSwitchingStyle::Get()
```

AST · строки 15–15

```
15 Возвращает StyleSet
```

<a id="sym-173956"></a>

## FMacGraphicsSwitchingStyle::Initialize

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingStyle.cpp, строка 17 · function

```
void FMacGraphicsSwitchingStyle::Initialize()
```

AST · строки 17–57

```
19 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
20 Объявляет — const FLinearColor DisabledColor(FColor(0xaaaaaa));
23 Если (StyleSet.IsValid())
25   Завершает вызов без значения
28 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet("MacGraphicsSwitchingStyle"))
29 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
30 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
33 Объявляет — const FButtonStyle ComboBoxButton = FButtonStyle() .SetNormal(BOX_BRUSH("Tutorials/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), FLinearColor(0.05f,0.05f,0.05f))) .SetHovered(BOX_BRUSH("Tutorials/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), FLinearColor(0.05f,0.05f,0.05f))) .SetPressed(BOX_BRUSH("Tutorials/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), FLinearColor(0.05f,0.05f,0.05f))) .SetDisabled(BOX_BRUSH("Tutorials/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), DisabledColor)) .SetNormalPadding(FMargin(2, 2, 2, 2)) .SetPressedPadding(FMargin(2, 3, 2, 1));
41 Объявляет — const FComboButtonStyle ComboButton = FComboButtonStyle() .SetButtonStyle(FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button")) .SetDownArrowImage(IMAGE_BRUSH("Common/ComboArrow", Icon8x8)) .SetMenuBorderBrush(BOX_BRUSH("Tutorials/FlatColorSquare", FVector2D(1.0f, 1.0f), FMargin(1), FLinearColor(0.05f,0.05f,0.05f))) .SetMenuBorderPadding(FMargin(0.0f));
47 Объявляет — const FComboButtonStyle ComboBoxComboButton = FComboButtonStyle(ComboButton) .SetButtonStyle(ComboBoxButton) .SetMenuBorderPadding(FMargin(1.0));
51 Вызывает StyleSet->Set("MacGraphicsSwitcher.ComboBox", FComboBoxStyle() .SetComboButtonStyle(ComboBoxComboButton) )
56 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-173957"></a>

## FMacGraphicsSwitchingStyle::Shutdown

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingStyle.cpp, строка 63 · function

```
void FMacGraphicsSwitchingStyle::Shutdown()
```

AST · строки 63–71

```
65 Если (StyleSet.IsValid())
67   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
68   Вызывает ensure(StyleSet.IsUnique())
69   Вызывает StyleSet.Reset()
```

<a id="sym-173958"></a>

## FMacGraphicsSwitchingStyle::Initialize

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingStyle.h, строка 10 · prototype

```
void FMacGraphicsSwitchingStyle::Initialize()
```

[Разбор связанной реализации](symbols-0174.md#sym-173956)

<a id="sym-173959"></a>

## FMacGraphicsSwitchingStyle::Shutdown

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingStyle.h, строка 12 · prototype

```
void FMacGraphicsSwitchingStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0174.md#sym-173957)

<a id="sym-173960"></a>

## FMacGraphicsSwitchingStyle::Get

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingStyle.h, строка 14 · prototype

```
TSharedPtr<class ISlateStyle> FMacGraphicsSwitchingStyle::Get()
```

[Разбор связанной реализации](symbols-0174.md#sym-173955)

<a id="sym-173961"></a>

## SMacGraphicsSwitchingWidget::SMacGraphicsSwitchingWidget

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingWidget.cpp, строка 14 · function

```
SMacGraphicsSwitchingWidget::SMacGraphicsSwitchingWidget()
```

AST · строки 14–30

```
15 Инициализирует — : bLiveSwitching(false)
18 Вызывает Renderers.Empty()
20 Объявляет — FString DefaultDesc = FString(TEXT("System Default: ")) + FPlatformMisc::GetPrimaryGPUBrand();
21 Вызывает Renderers.Add(MakeShareable(new FRendererItem(FText::FromString(DefaultDesc), -1, 0)))
23 Объявляет — TArray<FPlatformMisc::FGPUDescriptor> const& GPUs = FPlatformMisc::GetGPUDescriptors();
24 Перебор — for (FPlatformMisc::FGPUDescriptor const& GPU : GPUs)
26   Объявляет — FString RendererDesc = FString::Printf(TEXT("%d: %s"), GPU.GPUIndex, *FString(GPU.GPUName));
28   Вызывает Renderers.Add(MakeShareable(new FRendererItem(FText::FromString(RendererDesc), GPU.GPUIndex, GPU.RegistryID)))
```

<a id="sym-173962"></a>

## SMacGraphicsSwitchingWidget::~SMacGraphicsSwitchingWidget

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingWidget.cpp, строка 32 · function

```
SMacGraphicsSwitchingWidget::~SMacGraphicsSwitchingWidget()
```

AST · строки 32–35

```
33 Пустое тело функции.
```

<a id="sym-173963"></a>

## SMacGraphicsSwitchingWidget::Construct

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingWidget.cpp, строка 37 · function

```
void SMacGraphicsSwitchingWidget::Construct(SMacGraphicsSwitchingWidget::FArguments const & InArgs)
```

AST · строки 37–80

```
39 Записывает в bLiveSwitching значение InArgs._bLiveSwitching
41 Если ( bLiveSwitching )
43   Операция — ChildSlot [ SNew(SComboBox< TSharedPtr<FRendererItem>>) .ToolTipText(LOCTEXT("PreferredRendererToolTip", "Choose the preferred rendering device.")) .ComboBoxStyle(FMacGraphicsSwitchingStyle::Get(), "MacGraphicsSwitcher.ComboBox") .ForegroundColor(FCoreStyle::Get().GetSlateColor("DefaultForeground")) .OptionsSource(&Renderers) .OnSelectionChanged(this, &SMacGraphicsSwitchingWidget::OnSelectionChanged, InArgs._PreferredRendererPropertyHandle) .ContentPadding(2) .OnGenerateWidget(this, &SMacGraphicsSwitchingWidget::OnGenerateWidget) .OnComboBoxOpening(this, &SMacGraphicsSwitchingWidget::OnComboBoxOpening) .Content() [ SNew(STextBlock) .Text(this, &SMacGraphicsSwitchingWidget::GetRendererText) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] ]
62 Иначе
64   Операция — ChildSlot [ SNew(SComboBox< TSharedPtr<FRendererItem>>) .ToolTipText(LOCTEXT("PreferredRendererToolTip", "Choose the preferred rendering device.")) .OptionsSource(&Renderers) .OnSelectionChanged(this, &SMacGraphicsSwitchingWidget::OnSelectionChanged, InArgs._PreferredRendererPropertyHandle) .ContentPadding(2) .OnGenerateWidget(this, &SMacGraphicsSwitchingWidget::OnGenerateWidget) .Content() [ SNew(STextBlock) .Text(this, &SMacGraphicsSwitchingWidget::GetRendererText) .Font( IDetailLayoutBuilder::GetDetailFont() ) ] ]
```

<a id="sym-173964"></a>

## SMacGraphicsSwitchingWidget::OnGenerateWidget

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingWidget.cpp, строка 82 · function

```
TSharedRef<SWidget> SMacGraphicsSwitchingWidget::OnGenerateWidget(TSharedPtr<FRendererItem> InItem)
```

AST · строки 82–86

```
84 Возвращает SNew(STextBlock) .Text(InItem->Text)
```

<a id="sym-173965"></a>

## SMacGraphicsSwitchingWidget::OnComboBoxOpening

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingWidget.cpp, строка 88 · function

```
void SMacGraphicsSwitchingWidget::OnComboBoxOpening()
```

AST · строки 88–128

```
90 Объявляет — TArray<FPlatformMisc::FGPUDescriptor> const& GPUs = FPlatformMisc::GetGPUDescriptors();
91 Перебор — for (FPlatformMisc::FGPUDescriptor const& GPU : GPUs)
93   Объявляет — bool bFound = false;
94   Перебор — for (TSharedPtr<FRendererItem> const& Item : Renderers)
96     Если (Item->RegistryID == GPU.RegistryID)
98       Объявляет — FString RendererDesc = FString::Printf(TEXT("%d: %s"), GPU.GPUIndex, *FString(GPU.GPUName));
99       Записывает в Item->Text значение FText::FromString(RendererDesc)
100       Записывает в Item->RendererID значение GPU.GPUIndex
101       Записывает в bFound значение true
102       Выходит из ближайшего цикла или switch — break;
106   Если (!bFound)
108     Объявляет — FString RendererDesc = FString::Printf(TEXT("%d: %s"), GPU.GPUIndex, *FString(GPU.GPUName));
109     Вызывает Renderers.Add(MakeShareable(new FRendererItem(FText::FromString(RendererDesc), GPU.GPUIndex, GPU.RegistryID)))
112 Цикл — for (auto It = Renderers.CreateIterator(); It; ++It)
114   Объявляет — bool bFound = false;
115   Перебор — for (FPlatformMisc::FGPUDescriptor const& GPU : GPUs)
117     Если ((*It)->RegistryID == GPU.RegistryID)
119       Записывает в bFound значение true
120       Выходит из ближайшего цикла или switch — break;
123   Если (!bFound)
125     Вызывает It.RemoveCurrent()
```

<a id="sym-173966"></a>

## SMacGraphicsSwitchingWidget::OnSelectionChanged

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingWidget.cpp, строка 130 · function

```
void SMacGraphicsSwitchingWidget::OnSelectionChanged(TSharedPtr<FRendererItem> InItem,ESelectInfo::Type InSeletionInfo,TSharedPtr<IPropertyHandle> PreferredRendererPropertyHandle)
```

AST · строки 130–153

```
132 Если ( InItem.IsValid() )
134   Если ( PreferredRendererPropertyHandle.IsValid() )
136     Вызывает PreferredRendererPropertyHandle->SetValue(InItem->RendererID)
138   Иначе
138     Если ( bLiveSwitching )
140       Вызывает GConfig->SetInt(TEXT("/Script/MacGraphicsSwitching.MacGraphicsSwitchingSettings"), TEXT("RendererID"), InItem->RendererID, GEditorSettingsIni)
142       Объявляет — ISettingsEditorModule& SettingsEditorModule = FModuleManager::GetModuleChecked<ISettingsEditorModule>("SettingsEditor");
143       Вызывает SettingsEditorModule.OnApplicationRestartRequired()
147   Объявляет — static const auto CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("Mac.ExplicitRendererID"));
148   Если ( CVar )
150     Вызывает CVar->Set( (int32)InItem->RendererID )
```

<a id="sym-173967"></a>

## SMacGraphicsSwitchingWidget::GetRendererText

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingWidget.cpp, строка 155 · function

```
FText SMacGraphicsSwitchingWidget::GetRendererText() const
```

AST · строки 155–182

```
157 Объявляет — FText Text = FText::FromString(FString::Printf(TEXT("System Default: %s"), *FPlatformMisc::GetPrimaryGPUBrand()));
159 Объявляет — int32 ExplicitRendererId = 0;
160 Если ( bLiveSwitching )
162   Записывает в ExplicitRendererId значение FPlatformMisc::GetExplicitRendererIndex()
164 Иначе
166   Вызывает GConfig->GetInt(TEXT("/Script/MacGraphicsSwitching.MacGraphicsSwitchingSettings"), TEXT("RendererID"), ExplicitRendererId, GEngineIni)
169 Если ( ExplicitRendererId )
171   Перебор — for (auto Renderer: Renderers)
173     Если ( Renderer->RendererID == ExplicitRendererId )
175       Записывает в Text значение Renderer->Text
176       Выходит из ближайшего цикла или switch — break;
181 Возвращает Text
```

<a id="sym-173968"></a>

## FRendererItem::FRendererItem

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingWidget.h, строка 12 · function

```
FRendererItem::FRendererItem(const FText & InText,int32 const InRendererID,uint64 const InRegistryID)
```

AST · строки 12–17

```
13 Инициализирует — : Text(InText) , RendererID(InRendererID) , RegistryID(InRegistryID)
16 Пустое тело функции.
```

<a id="sym-173969"></a>

## SMacGraphicsSwitchingWidget::SLATE_BEGIN_ARGS

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingWidget.h, строка 32 · function

```
SMacGraphicsSwitchingWidget::SLATE_BEGIN_ARGS(SMacGraphicsSwitchingWidget)
```

AST · строки 32–33

```
33 Инициализирует — : _bLiveSwitching(false)
33 Пустое тело функции.
```

<a id="sym-173970"></a>

## SMacGraphicsSwitchingWidget::SLATE_ARGUMENT

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingWidget.h, строка 35 · prototype

```
SMacGraphicsSwitchingWidget::SLATE_ARGUMENT(TSharedPtr<IPropertyHandle>,PreferredRendererPropertyHandle)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-173971"></a>

## SMacGraphicsSwitchingWidget::SMacGraphicsSwitchingWidget

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingWidget.h, строка 39 · prototype

```
SMacGraphicsSwitchingWidget::SMacGraphicsSwitchingWidget()
```

[Разбор связанной реализации](symbols-0174.md#sym-173961)

<a id="sym-173972"></a>

## SMacGraphicsSwitchingWidget::~SMacGraphicsSwitchingWidget

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingWidget.h, строка 40 · prototype

```
SMacGraphicsSwitchingWidget::~SMacGraphicsSwitchingWidget()
```

[Разбор связанной реализации](symbols-0174.md#sym-173962)

<a id="sym-173973"></a>

## SMacGraphicsSwitchingWidget::Construct

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingWidget.h, строка 42 · prototype

```
void SMacGraphicsSwitchingWidget::Construct(FArguments const & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-173974"></a>

## SMacGraphicsSwitchingWidget::OnGenerateWidget

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingWidget.h, строка 46 · prototype

```
TSharedRef<SWidget> SMacGraphicsSwitchingWidget::OnGenerateWidget(TSharedPtr<FRendererItem> InItem)
```

[Разбор связанной реализации](symbols-0174.md#sym-173964)

Комментарий исходника

```
Generate a row widget for display in the list view
```

<a id="sym-173975"></a>

## SMacGraphicsSwitchingWidget::OnComboBoxOpening

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingWidget.h, строка 49 · prototype

```
void SMacGraphicsSwitchingWidget::OnComboBoxOpening()
```

[Разбор связанной реализации](symbols-0174.md#sym-173965)

Комментарий исходника

```
Handle opening the combo box.
```

<a id="sym-173976"></a>

## SMacGraphicsSwitchingWidget::OnSelectionChanged

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingWidget.h, строка 52 · prototype

```
void SMacGraphicsSwitchingWidget::OnSelectionChanged(TSharedPtr<FRendererItem> InItem,ESelectInfo::Type InSeletionInfo,TSharedPtr<IPropertyHandle> PreferredProviderPropertyHandle)
```

[Разбор связанной реализации](symbols-0174.md#sym-173966)

Комментарий исходника

```
Set the renderer when we change selection
```

<a id="sym-173977"></a>

## SMacGraphicsSwitchingWidget::GetRendererText

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Private/MacGraphicsSwitchingWidget.h, строка 55 · prototype

```
FText SMacGraphicsSwitchingWidget::GetRendererText() const
```

[Разбор связанной реализации](symbols-0174.md#sym-173967)

Комментарий исходника

```
Get the text to display on the renderer drop-down
```

<a id="sym-173978"></a>

## IMacGraphicsSwitchingModule::Get

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Public/IMacGraphicsSwitchingModule.h, строка 21 · function

```
IMacGraphicsSwitchingModule & IMacGraphicsSwitchingModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked< IMacGraphicsSwitchingModule >( "MacGraphicsSwitching" )
```

<a id="sym-173979"></a>

## IMacGraphicsSwitchingModule::IsAvailable

Plugins/Editor/MacGraphicsSwitching/Source/MacGraphicsSwitching/Public/IMacGraphicsSwitchingModule.h, строка 31 · function

```
bool IMacGraphicsSwitchingModule::IsAvailable()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded( "MacGraphicsSwitching" )
```

<a id="sym-173980"></a>

## FMaterialAnalyzerModule::FMaterialAnalyzerModule

Plugins/Editor/MaterialAnalyzer/Source/MaterialAnalyzerModule.cpp, строка 16 · function

```
FMaterialAnalyzerModule::FMaterialAnalyzerModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-173981"></a>

## FMaterialAnalyzerModule::StartupModule

Plugins/Editor/MaterialAnalyzer/Source/MaterialAnalyzerModule.cpp, строка 21 · prototype

```
void FMaterialAnalyzerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0174.md#sym-173985)

Комментарий исходника

```
FModuleInterface overrides
```

<a id="sym-173982"></a>

## FMaterialAnalyzerModule::ShutdownModule

Plugins/Editor/MaterialAnalyzer/Source/MaterialAnalyzerModule.cpp, строка 22 · function

```
void FMaterialAnalyzerModule::ShutdownModule()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-173983"></a>

## FMaterialAnalyzerModule::SupportsDynamicReloading

Plugins/Editor/MaterialAnalyzer/Source/MaterialAnalyzerModule.cpp, строка 23 · function

```
bool FMaterialAnalyzerModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–26

```
25 Возвращает true
```

<a id="sym-173984"></a>

## FMaterialAnalyzerModule::SpawnMaterialAnalyzerTab

Plugins/Editor/MaterialAnalyzer/Source/MaterialAnalyzerModule.cpp, строка 28 · prototype

```
TSharedRef<SDockTab> FMaterialAnalyzerModule::SpawnMaterialAnalyzerTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0174.md#sym-173986)

<a id="sym-173985"></a>

## FMaterialAnalyzerModule::StartupModule

Plugins/Editor/MaterialAnalyzer/Source/MaterialAnalyzerModule.cpp, строка 31 · function

```
void FMaterialAnalyzerModule::StartupModule()
```

AST · строки 31–40

```
33 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( MaterialAnalyzerName, FOnSpawnTab::CreateRaw(this, &FMaterialAnalyzerModule::SpawnMaterialAnalyzerTab)) .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsAuditCategory()) .SetDisplayName(LOCTEXT("TabTitle", "Material Analyzer")) .SetTooltipText(LOCTEXT("TooltipText", "Opens Material Analyzer tool.")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "MaterialEditor.ToggleMaterialStats.Tab"))
```

<a id="sym-173986"></a>

## FMaterialAnalyzerModule::SpawnMaterialAnalyzerTab

Plugins/Editor/MaterialAnalyzer/Source/MaterialAnalyzerModule.cpp, строка 42 · function

```
TSharedRef<SDockTab> FMaterialAnalyzerModule::SpawnMaterialAnalyzerTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 42–54

```
44 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
47 Объявляет — TSharedPtr<SWidget> TabContent;
49 Записывает в TabContent значение SNew(SMaterialAnalyzer, MajorTab, SpawnTabArgs.GetOwnerWindow())
51 Вызывает MajorTab->SetContent(TabContent.ToSharedRef())
53 Возвращает MajorTab
```

<a id="sym-173987"></a>

## FBasePropertyOverrideNode::FBasePropertyOverrideNode

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 10 · function

```
FBasePropertyOverrideNode::FBasePropertyOverrideNode(FName InParameterName,FName InParameterID,float InParameterValue,bool bInOverride,const FText & InHighlightText=FText::GetEmpty ())
```

AST · строки 10–18

```
10 Инициализирует — : ParameterName(InParameterName), ParameterID(InParameterID), ParameterValue(InParameterValue), bOverride(bInOverride), HighlightText(InHighlightText)
16 Пустое тело функции.
```

<a id="sym-173988"></a>

## FStaticMaterialLayerParameterNode::FStaticMaterialLayerParameterNode

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 31 · function

```
FStaticMaterialLayerParameterNode::FStaticMaterialLayerParameterNode(FName InParameterName,FString InParameterValue,bool bInOverride,const FText & InHighlightText=FText::GetEmpty ())
```

AST · строки 31–38

```
31 Инициализирует — : ParameterName(InParameterName), ParameterValue(InParameterValue), bOverride(bInOverride), HighlightText(InHighlightText)
36 Пустое тело функции.
```

<a id="sym-173989"></a>

## FStaticSwitchParameterNode::FStaticSwitchParameterNode

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 48 · function

```
FStaticSwitchParameterNode::FStaticSwitchParameterNode(FName InParameterName,bool InParameterValue,bool bInOverride,const FText & InHighlightText=FText::GetEmpty ())
```

AST · строки 48–55

```
48 Инициализирует — : ParameterName(InParameterName), ParameterValue(InParameterValue), bOverride(bInOverride), HighlightText(InHighlightText)
53 Пустое тело функции.
```

<a id="sym-173990"></a>

## FStaticComponentMaskParameterNode::FStaticComponentMaskParameterNode

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 67 · function

```
FStaticComponentMaskParameterNode::FStaticComponentMaskParameterNode(FName InParameterName,bool InR,bool InG,bool InB,bool InA,bool bInOverride,const FText & InHighlightText=FText::GetEmpty ())
```

AST · строки 67–77

```
67 Инициализирует — : ParameterName(InParameterName), R(InR), G(InG), B(InB), A(InA), bOverride(bInOverride), HighlightText(InHighlightText)
75 Пустое тело функции.
```

<a id="sym-173991"></a>

## FAnalyzedMaterialNode::AddChildNode

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 105 · function

```
FAnalyzedMaterialNodeRef * FAnalyzedMaterialNode::AddChildNode(FAnalyzedMaterialNodeRef InChildNode)
```

AST · строки 105–109

```
107 Вызывает ChildNodes.Add(InChildNode)
108 Возвращает &ChildNodes.Last()
```

<a id="sym-173992"></a>

## FAnalyzedMaterialNode::GetChildNodes

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 114 · function

```
TArray<FAnalyzedMaterialNodeRef> & FAnalyzedMaterialNode::GetChildNodes()
```

Границы Ctags · строки 114–117

```
116 Возвращает ChildNodes
```

<a id="sym-173993"></a>

## FAnalyzedMaterialNode::GetChildNodesPtr

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 119 · function

```
TArray<FAnalyzedMaterialNodeRef> * FAnalyzedMaterialNode::GetChildNodesPtr()
```

Применяет унарный оператор & к ChildNodes и возвращает результат.

AST · строки 119–122

```
121 Возвращает &ChildNodes
```

<a id="sym-173994"></a>

## FAnalyzedMaterialNode::ActualNumberOfChildren

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 124 · function

```
int32 FAnalyzedMaterialNode::ActualNumberOfChildren() const
```

Возвращает результат ChildNodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает ChildNodes.Num()
```

<a id="sym-173995"></a>

## FAnalyzedMaterialNode::TotalNumberOfChildren

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 129 · function

```
int32 FAnalyzedMaterialNode::TotalNumberOfChildren() const
```

AST · строки 129–139

```
131 Объявляет — int32 TotalChildren = 0;
133 Перебор — for(const FAnalyzedMaterialNodeRef& ChildNode : ChildNodes)
135   Обновляет TotalChildren операцией += с ChildNode->TotalNumberOfChildren()
138 Возвращает TotalChildren + ChildNodes.Num()
```

<a id="sym-173996"></a>

## FAnalyzedMaterialNode::FindBasePropertyOverride

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 141 · function

```
FBasePropertyOverrideNodeRef FAnalyzedMaterialNode::FindBasePropertyOverride(FName ParameterName)
```

AST · строки 141–146

```
143 Объявляет — FBasePropertyOverrideNodeRef* BasePropertyOverride = BasePropertyOverrides.FindByPredicate([&](const FBasePropertyOverrideNodeRef& Entry) { return Entry->ParameterName == ParameterName; });
144 Вызывает check(BasePropertyOverride != nullptr)
145 Возвращает *BasePropertyOverride
```

<a id="sym-173997"></a>

## FAnalyzedMaterialNode::FindBasePropertyOverride::__anonc4a1155d0102

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 143 · function

```
FAnalyzedMaterialNode::FindBasePropertyOverride::__anonc4a1155d0102(const FBasePropertyOverrideNodeRef& Entry)
```

Лямбда AST · строки 143–143

```
143 Захват лямбды — [&]
143 Возвращает Entry->ParameterName == ParameterName
```

<a id="sym-173998"></a>

## FAnalyzedMaterialNode::FindMaterialLayerParameter

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 148 · function

```
FStaticMaterialLayerParameterNodeRef FAnalyzedMaterialNode::FindMaterialLayerParameter(FName ParameterName)
```

AST · строки 148–153

```
150 Объявляет — FStaticMaterialLayerParameterNodeRef* MaterialLayerParameter = MaterialLayerParameters.FindByPredicate([&](const FStaticMaterialLayerParameterNodeRef& Entry) { return Entry->ParameterName == ParameterName; });
151 Вызывает check(MaterialLayerParameter != nullptr)
152 Возвращает *MaterialLayerParameter
```

<a id="sym-173999"></a>

## FAnalyzedMaterialNode::FindMaterialLayerParameter::__anonc4a1155d0202

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 150 · function

```
FAnalyzedMaterialNode::FindMaterialLayerParameter::__anonc4a1155d0202(const FStaticMaterialLayerParameterNodeRef& Entry)
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — [&]
150 Возвращает Entry->ParameterName == ParameterName
```

<a id="sym-174000"></a>

## FAnalyzedMaterialNode::FindStaticSwitchParameter

Plugins/Editor/MaterialAnalyzer/Source/Private/AnalyzedMaterialNode.h, строка 155 · function

```
FStaticSwitchParameterNodeRef FAnalyzedMaterialNode::FindStaticSwitchParameter(FName ParameterName)
```

AST · строки 155–160

```
157 Объявляет — FStaticSwitchParameterNodeRef* StaticSwitchParameter = StaticSwitchParameters.FindByPredicate([&](const FStaticSwitchParameterNodeRef& Entry) { return Entry->ParameterName == ParameterName; });
158 Вызывает check(StaticSwitchParameter != nullptr)
159 Возвращает *StaticSwitchParameter
```

