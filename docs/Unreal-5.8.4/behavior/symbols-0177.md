# Записи 176001–177000

[По модулям](README.md) · [Предыдущий том](symbols-0176.md) · [Следующий том](symbols-0178.md)

<a id="sym-176001"></a>

## UModelingToolsModeCustomizationSettings::GetSectionDescription

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeSettings.h, строка 309 · prototype

```
UE_API FText UModelingToolsModeCustomizationSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-0176.md#sym-175627)

<a id="sym-176002"></a>

## FModelingToolsEditorModeStyle::Initialize

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeStyle.h, строка 14 · prototype

```
UE_API void FModelingToolsEditorModeStyle::Initialize()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 78](symbols-0176.md#sym-175623)

<a id="sym-176003"></a>

## FModelingToolsEditorModeStyle::Shutdown

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeStyle.h, строка 16 · prototype

```
UE_API void FModelingToolsEditorModeStyle::Shutdown()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 71](symbols-0176.md#sym-175622)

<a id="sym-176004"></a>

## FModelingToolsEditorModeStyle::Get

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeStyle.h, строка 18 · prototype

```
UE_API TSharedPtr<class ISlateStyle> FModelingToolsEditorModeStyle::Get()
```

[Разбор связанной реализации](symbols-0176.md#sym-175629)

<a id="sym-176005"></a>

## FModelingToolsEditorModeStyle::GetStyleSetName

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeStyle.h, строка 20 · prototype

```
UE_API FName FModelingToolsEditorModeStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0176.md#sym-175630)

<a id="sym-176006"></a>

## FModelingToolsEditorModeStyle::GetBrush

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeStyle.h, строка 23 · prototype

```
UE_API const FSlateBrush * FModelingToolsEditorModeStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

[Разбор связанной реализации](symbols-0176.md#sym-175631)

Комментарий исходника

```
use to access icons defined by the style set by name, eg GetBrush("BrushFalloffIcons.Smooth")
```

<a id="sym-176007"></a>

## FModelingToolsEditorModeStyle::InContent

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeStyle.h, строка 26 · prototype

```
UE_API FString FModelingToolsEditorModeStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0176.md#sym-175628)

<a id="sym-176008"></a>

## FModelingToolsEditorModeToolkit::FModelingToolsEditorModeToolkit

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 46 · prototype

```
FModelingToolsEditorModeToolkit::FModelingToolsEditorModeToolkit()
```

[Разбор связанной реализации](symbols-0176.md#sym-175639)

<a id="sym-176009"></a>

## FModelingToolsEditorModeToolkit::~FModelingToolsEditorModeToolkit

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 47 · prototype

```
FModelingToolsEditorModeToolkit::~FModelingToolsEditorModeToolkit()
```

[Разбор связанной реализации](symbols-0176.md#sym-175640)

<a id="sym-176010"></a>

## FModelingToolsEditorModeToolkit::Init

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 50 · prototype

```
void FModelingToolsEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

[Разбор связанной реализации](symbols-0176.md#sym-175645)

Комментарий исходника

```
FModeToolkit interface
```

<a id="sym-176011"></a>

## FModelingToolsEditorModeToolkit::GetToolkitFName

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 53 · prototype

```
FName FModelingToolsEditorModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0176.md#sym-175706)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-176012"></a>

## FModelingToolsEditorModeToolkit::GetBaseToolkitName

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 54 · prototype

```
FText FModelingToolsEditorModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0176.md#sym-175707)

<a id="sym-176013"></a>

## FModelingToolsEditorModeToolkit::GetInlineContent

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 55 · prototype

```
TSharedPtr<class SWidget> FModelingToolsEditorModeToolkit::GetInlineContent() const
```

[Разбор связанной реализации](symbols-0176.md#sym-175642)

<a id="sym-176014"></a>

## FModelingToolsEditorModeToolkit::InitializeAfterModeSetup

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 58 · prototype

```
void FModelingToolsEditorModeToolkit::InitializeAfterModeSetup()
```

[Разбор связанной реализации](symbols-0176.md#sym-175699)

Комментарий исходника

```
initialize toolkit widgets that need to wait until mode is initialized/entered
```

<a id="sym-176015"></a>

## FModelingToolsEditorModeToolkit::PostNotification

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 61 · prototype

```
void FModelingToolsEditorModeToolkit::PostNotification(const FText & Message)
```

[Разбор связанной реализации](symbols-0176.md#sym-175702)

Комментарий исходника

```
set/clear notification message area
```

<a id="sym-176016"></a>

## FModelingToolsEditorModeToolkit::ClearNotification

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 62 · prototype

```
void FModelingToolsEditorModeToolkit::ClearNotification()
```

[Разбор связанной реализации](symbols-0176.md#sym-175703)

<a id="sym-176017"></a>

## FModelingToolsEditorModeToolkit::PostWarning

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 65 · prototype

```
void FModelingToolsEditorModeToolkit::PostWarning(const FText & Message)
```

[Разбор связанной реализации](symbols-0176.md#sym-175704)

Комментарий исходника

```
set/clear warning message area
```

<a id="sym-176018"></a>

## FModelingToolsEditorModeToolkit::ClearWarning

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 66 · prototype

```
void FModelingToolsEditorModeToolkit::ClearWarning()
```

[Разбор связанной реализации](symbols-0176.md#sym-175705)

<a id="sym-176019"></a>

## FModelingToolsEditorModeToolkit::GetToolPaletteNames

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 69 · prototype

```
void FModelingToolsEditorModeToolkit::GetToolPaletteNames(TArray<FName> & InPaletteName) const
```

[Разбор связанной реализации](symbols-0176.md#sym-175708)

Комментарий исходника

```
Returns the Mode specific tabs in the mode toolbar *
```

<a id="sym-176020"></a>

## FModelingToolsEditorModeToolkit::GetToolPaletteDisplayName

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 70 · prototype

```
FText FModelingToolsEditorModeToolkit::GetToolPaletteDisplayName(FName PaletteName) const
```

[Разбор связанной реализации](symbols-0176.md#sym-175709)

<a id="sym-176021"></a>

## FModelingToolsEditorModeToolkit::BuildToolPalette

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 71 · prototype

```
void FModelingToolsEditorModeToolkit::BuildToolPalette(FName PaletteName,class FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0176.md#sym-175710)

<a id="sym-176022"></a>

## FModelingToolsEditorModeToolkit::OnToolPaletteChanged

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 72 · prototype

```
void FModelingToolsEditorModeToolkit::OnToolPaletteChanged(FName PaletteName)
```

[Разбор связанной реализации](symbols-0176.md#sym-175719)

<a id="sym-176023"></a>

## FModelingToolsEditorModeToolkit::HasIntegratedToolPalettes

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 73 · function

```
bool FModelingToolsEditorModeToolkit::HasIntegratedToolPalettes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–73

```
73 Возвращает false
```

<a id="sym-176024"></a>

## FModelingToolsEditorModeToolkit::HasExclusiveToolPalettes

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 74 · function

```
bool FModelingToolsEditorModeToolkit::HasExclusiveToolPalettes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 74–74

```
74 Возвращает false
```

<a id="sym-176025"></a>

## FModelingToolsEditorModeToolkit::GetActiveToolDisplayName

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 76 · function

```
FText FModelingToolsEditorModeToolkit::GetActiveToolDisplayName() const
```

AST · строки 76–76

```
76 Возвращает ActiveToolName
```

<a id="sym-176026"></a>

## FModelingToolsEditorModeToolkit::GetActiveToolMessage

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 77 · function

```
FText FModelingToolsEditorModeToolkit::GetActiveToolMessage() const
```

AST · строки 77–77

```
77 Возвращает ActiveToolMessage
```

<a id="sym-176027"></a>

## FModelingToolsEditorModeToolkit::ShowRealtimeAndModeWarnings

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 79 · prototype

```
void FModelingToolsEditorModeToolkit::ShowRealtimeAndModeWarnings(bool bShowRealtimeWarning)
```

[Разбор связанной реализации](symbols-0176.md#sym-175720)

<a id="sym-176028"></a>

## FModelingToolsEditorModeToolkit::OnToolStarted

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 81 · prototype

```
void FModelingToolsEditorModeToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0176.md#sym-175721)

<a id="sym-176029"></a>

## FModelingToolsEditorModeToolkit::OnToolEnded

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 82 · prototype

```
void FModelingToolsEditorModeToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0176.md#sym-175722)

<a id="sym-176030"></a>

## FModelingToolsEditorModeToolkit::CustomizeModeDetailsViewArgs

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 84 · prototype

```
void FModelingToolsEditorModeToolkit::CustomizeModeDetailsViewArgs(FDetailsViewArgs & ArgsInOut)
```

[Разбор связанной реализации](symbols-0176.md#sym-175641)

<a id="sym-176031"></a>

## FModelingToolsEditorModeToolkit::OnActiveViewportChanged

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 86 · prototype

```
void FModelingToolsEditorModeToolkit::OnActiveViewportChanged(TSharedPtr<IAssetViewport>,TSharedPtr<IAssetViewport>)
```

[Разбор связанной реализации](symbols-0176.md#sym-175723)

<a id="sym-176032"></a>

## FModelingToolsEditorModeToolkit::InvokeUI

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 88 · prototype

```
void FModelingToolsEditorModeToolkit::InvokeUI()
```

[Разбор связанной реализации](symbols-0176.md#sym-175712)

<a id="sym-176033"></a>

## FModelingToolsEditorModeToolkit::ShutdownUI

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 89 · prototype

```
void FModelingToolsEditorModeToolkit::ShutdownUI()
```

[Разбор связанной реализации](symbols-0176.md#sym-175715)

<a id="sym-176034"></a>

## FModelingToolsEditorModeToolkit::ExtendSecondaryModeToolbar

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 90 · prototype

```
void FModelingToolsEditorModeToolkit::ExtendSecondaryModeToolbar(UToolMenu * InModeToolbarMenu)
```

[Разбор связанной реализации](symbols-0176.md#sym-175438)

<a id="sym-176035"></a>

## FModelingToolsEditorModeToolkit::RequestAcceptCancelButtonOverride

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 92 · prototype

```
bool FModelingToolsEditorModeToolkit::RequestAcceptCancelButtonOverride(IToolHostCustomizationAPI::FAcceptCancelButtonOverrideParams & Params)
```

[Разбор связанной реализации](symbols-0176.md#sym-175736)

<a id="sym-176036"></a>

## FModelingToolsEditorModeToolkit::RequestCompleteButtonOverride

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 93 · prototype

```
bool FModelingToolsEditorModeToolkit::RequestCompleteButtonOverride(IToolHostCustomizationAPI::FCompleteButtonOverrideParams & Params)
```

[Разбор связанной реализации](symbols-0176.md#sym-175737)

<a id="sym-176037"></a>

## FModelingToolsEditorModeToolkit::ClearButtonOverrides

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 94 · prototype

```
void FModelingToolsEditorModeToolkit::ClearButtonOverrides()
```

[Разбор связанной реализации](symbols-0176.md#sym-175738)

<a id="sym-176038"></a>

## FModelingToolsEditorModeToolkit::GetRestrictiveModeAutoGeneratedAssetPathText

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 97 · prototype

```
FText FModelingToolsEditorModeToolkit::GetRestrictiveModeAutoGeneratedAssetPathText() const
```

[Разбор связанной реализации](symbols-0176.md#sym-175733)

Комментарий исходника

```
Read and write Autogen Subfolder quick setting in restrictive mode.
```

<a id="sym-176039"></a>

## FModelingToolsEditorModeToolkit::OnRestrictiveModeAutoGeneratedAssetPathTextCommitted

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 98 · prototype

```
void FModelingToolsEditorModeToolkit::OnRestrictiveModeAutoGeneratedAssetPathTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit) const
```

[Разбор связанной реализации](symbols-0176.md#sym-175734)

<a id="sym-176040"></a>

## FModelingToolsEditorModeToolkit::ForceToolPaletteRebuild

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 100 · prototype

```
void FModelingToolsEditorModeToolkit::ForceToolPaletteRebuild()
```

[Разбор связанной реализации](symbols-0176.md#sym-175716)

<a id="sym-176041"></a>

## FModelingToolsEditorModeToolkit::BindGizmoNumericalUI

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 104 · prototype

```
void FModelingToolsEditorModeToolkit::BindGizmoNumericalUI()
```

[Разбор связанной реализации](symbols-0176.md#sym-175717)

Комментарий исходника

```
The mode is expected to call this after setting up the gizmo context object so that any subsequently
created gizmos are bound to the numerical UI.
```

<a id="sym-176042"></a>

## FModelingToolsEditorModeToolkit::GetMeshSelectionManager

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 107 · prototype

```
UGeometrySelectionManager * FModelingToolsEditorModeToolkit::GetMeshSelectionManager()
```

[Разбор связанной реализации](symbols-0176.md#sym-175718)

Комментарий исходника

```
get cached UGeometrySelectionManager pointer for the current Mode
```

<a id="sym-176043"></a>

## FModelingToolsEditorModeToolkit::IsInActiveTool

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 110 · function

```
bool FModelingToolsEditorModeToolkit::IsInActiveTool() const
```

AST · строки 110–110

```
110 Возвращает bInActiveTool
```

<a id="sym-176044"></a>

## FModelingToolsEditorModeToolkit::GetGizmoNumericalUIOverlayWidget

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 114 · function

```
TSharedPtr<STransformGizmoNumericalUIOverlay> FModelingToolsEditorModeToolkit::GetGizmoNumericalUIOverlayWidget()
```

AST · строки 114–114

```
114 Возвращает GizmoNumericalUIOverlayWidget
```

<a id="sym-176045"></a>

## FModelingToolsEditorModeToolkit::NotifySelectionSystemEnabledStateModified

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 116 · prototype

```
void FModelingToolsEditorModeToolkit::NotifySelectionSystemEnabledStateModified()
```

[Разбор связанной реализации](symbols-0176.md#sym-175735)

<a id="sym-176046"></a>

## FModelingToolsEditorModeToolkit::DisconnectStylusStateProviderAPI

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 119 · prototype

```
void FModelingToolsEditorModeToolkit::DisconnectStylusStateProviderAPI()
```

[Разбор связанной реализации](symbols-0176.md#sym-175741)

Комментарий исходника

```
Tells the stylus API to clean up any active tracked windows / contexts
```

<a id="sym-176047"></a>

## FModelingToolsEditorModeToolkit::GetStylusStateProviderAPI

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 121 · prototype

```
IToolStylusStateProviderAPI * FModelingToolsEditorModeToolkit::GetStylusStateProviderAPI() const
```

[Разбор связанной реализации](symbols-0176.md#sym-175742)

<a id="sym-176048"></a>

## FModelingToolsEditorModeToolkit::HandleAcceptCancelClick

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 136 · prototype

```
FReply FModelingToolsEditorModeToolkit::HandleAcceptCancelClick(bool bAccept)
```

[Разбор связанной реализации](symbols-0176.md#sym-175739)

<a id="sym-176049"></a>

## FModelingToolsEditorModeToolkit::HandleCompleteClick

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 137 · prototype

```
FReply FModelingToolsEditorModeToolkit::HandleCompleteClick()
```

[Разбор связанной реализации](symbols-0176.md#sym-175740)

<a id="sym-176050"></a>

## FModelingToolsEditorModeToolkit::UpdateActiveToolProperties

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 142 · prototype

```
void FModelingToolsEditorModeToolkit::UpdateActiveToolProperties()
```

[Разбор связанной реализации](symbols-0176.md#sym-175700)

<a id="sym-176051"></a>

## FModelingToolsEditorModeToolkit::InvalidateCachedDetailPanelState

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 143 · prototype

```
void FModelingToolsEditorModeToolkit::InvalidateCachedDetailPanelState(UObject * ChangedObject)
```

[Разбор связанной реализации](symbols-0176.md#sym-175701)

<a id="sym-176052"></a>

## FModelingToolsEditorModeToolkit::RegisterPalettes

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 146 · prototype

```
void FModelingToolsEditorModeToolkit::RegisterPalettes()
```

[Разбор связанной реализации](symbols-0176.md#sym-175643)

Комментарий исходника

```
A utility function to register the tool palettes with the ToolkitBuilder
```

<a id="sym-176053"></a>

## FModelingToolsEditorModeToolkit::MakeToolShutdownOverlayWidget

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 150 · prototype

```
void FModelingToolsEditorModeToolkit::MakeToolShutdownOverlayWidget()
```

[Разбор связанной реализации](symbols-0176.md#sym-175646)

<a id="sym-176054"></a>

## FModelingToolsEditorModeToolkit::MakeGizmoNumericalUIOverlayWidget

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 152 · prototype

```
void FModelingToolsEditorModeToolkit::MakeGizmoNumericalUIOverlayWidget()
```

[Разбор связанной реализации](symbols-0176.md#sym-175663)

<a id="sym-176055"></a>

## FModelingToolsEditorModeToolkit::MakeMenu_ModelingModeConfigSettings

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 155 · prototype

```
TSharedRef<SWidget> FModelingToolsEditorModeToolkit::MakeMenu_ModelingModeConfigSettings()
```

[Разбор связанной реализации](symbols-0176.md#sym-175435)

<a id="sym-176056"></a>

## FModelingToolsEditorModeToolkit::MakeAssetConfigPanel

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 164 · prototype

```
TSharedPtr<SWidget> FModelingToolsEditorModeToolkit::MakeAssetConfigPanel()
```

[Разбор связанной реализации](symbols-0176.md#sym-175664)

<a id="sym-176057"></a>

## FModelingToolsEditorModeToolkit::UpdateAssetLocationMode

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 173 · prototype

```
void FModelingToolsEditorModeToolkit::UpdateAssetLocationMode(TSharedPtr<FString> NewString)
```

[Разбор связанной реализации](symbols-0176.md#sym-175724)

<a id="sym-176058"></a>

## FModelingToolsEditorModeToolkit::UpdateAssetSaveMode

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 174 · prototype

```
void FModelingToolsEditorModeToolkit::UpdateAssetSaveMode(TSharedPtr<FString> NewString)
```

[Разбор связанной реализации](symbols-0176.md#sym-175725)

<a id="sym-176059"></a>

## FModelingToolsEditorModeToolkit::UpdateAssetPanelFromSettings

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 175 · prototype

```
void FModelingToolsEditorModeToolkit::UpdateAssetPanelFromSettings()
```

[Разбор связанной реализации](symbols-0176.md#sym-175726)

<a id="sym-176060"></a>

## FModelingToolsEditorModeToolkit::UpdateObjectCreationOptionsFromSettings

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 176 · prototype

```
void FModelingToolsEditorModeToolkit::UpdateObjectCreationOptionsFromSettings()
```

[Разбор связанной реализации](symbols-0176.md#sym-175727)

<a id="sym-176061"></a>

## FModelingToolsEditorModeToolkit::OnAssetSettingsModified

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 177 · prototype

```
void FModelingToolsEditorModeToolkit::OnAssetSettingsModified()
```

[Разбор связанной реализации](symbols-0176.md#sym-175728)

<a id="sym-176062"></a>

## FModelingToolsEditorModeToolkit::OnShowAssetSettings

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 179 · prototype

```
void FModelingToolsEditorModeToolkit::OnShowAssetSettings()
```

[Разбор связанной реализации](symbols-0176.md#sym-175729)

<a id="sym-176063"></a>

## FModelingToolsEditorModeToolkit::SelectNewAssetPath

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 180 · prototype

```
void FModelingToolsEditorModeToolkit::SelectNewAssetPath() const
```

[Разбор связанной реализации](symbols-0176.md#sym-175730)

<a id="sym-176064"></a>

## FModelingToolsEditorModeToolkit::MakePresetPanel

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 184 · prototype

```
TSharedPtr<SWidget> FModelingToolsEditorModeToolkit::MakePresetPanel()
```

[Разбор связанной реализации](symbols-0176.md#sym-175672)

<a id="sym-176065"></a>

## FModelingToolsEditorModeToolkit::GetPresetCreateButtonContent

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 197 · prototype

```
TSharedRef<SWidget> FModelingToolsEditorModeToolkit::GetPresetCreateButtonContent()
```

[Разбор связанной реализации](symbols-0176.md#sym-175675)

<a id="sym-176066"></a>

## FModelingToolsEditorModeToolkit::CreateNewPresetInCollection

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 199 · prototype

```
void FModelingToolsEditorModeToolkit::CreateNewPresetInCollection(const FString & PresetLabel,FSoftObjectPath CollectionPath,const FString & ToolTip,FSlateIcon Icon)
```

[Разбор связанной реализации](symbols-0176.md#sym-175693)

<a id="sym-176067"></a>

## FModelingToolsEditorModeToolkit::LoadPresetFromCollection

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 200 · prototype

```
void FModelingToolsEditorModeToolkit::LoadPresetFromCollection(const int32 PresetIndex,FSoftObjectPath CollectionPath)
```

[Разбор связанной реализации](symbols-0176.md#sym-175690)

<a id="sym-176068"></a>

## FModelingToolsEditorModeToolkit::UpdatePresetInCollection

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 201 · prototype

```
void FModelingToolsEditorModeToolkit::UpdatePresetInCollection(const FToolPresetOption & PresetToEditIn,bool bUpdateStoredPresetValues)
```

[Разбор связанной реализации](symbols-0176.md#sym-175696)

<a id="sym-176069"></a>

## FModelingToolsEditorModeToolkit::GetCurrentPresetPath

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 203 · function

```
FString FModelingToolsEditorModeToolkit::GetCurrentPresetPath()
```

Возвращает результат CurrentPresetPath.GetAssetPathString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает CurrentPresetPath.GetAssetPathString()
```

<a id="sym-176070"></a>

## FModelingToolsEditorModeToolkit::HandlePresetAssetChanged

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 204 · prototype

```
void FModelingToolsEditorModeToolkit::HandlePresetAssetChanged(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0176.md#sym-175688)

<a id="sym-176071"></a>

## FModelingToolsEditorModeToolkit::HandleFilterPresetAsset

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 205 · prototype

```
bool FModelingToolsEditorModeToolkit::HandleFilterPresetAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0176.md#sym-175689)

<a id="sym-176072"></a>

## FModelingToolsEditorModeToolkit::RebuildPresetListForTool

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 207 · prototype

```
void FModelingToolsEditorModeToolkit::RebuildPresetListForTool(bool bSettingsOpened)
```

[Разбор связанной реализации](symbols-0176.md#sym-175686)

<a id="sym-176073"></a>

## FModelingToolsEditorModeToolkit::MakePresetComboWidget

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 208 · prototype

```
TSharedRef<SWidget> FModelingToolsEditorModeToolkit::MakePresetComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0176.md#sym-175671)

<a id="sym-176074"></a>

## FModelingToolsEditorModeToolkit::IsPresetEnabled

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 209 · prototype

```
bool FModelingToolsEditorModeToolkit::IsPresetEnabled() const
```

[Разбор связанной реализации](symbols-0176.md#sym-175674)

<a id="sym-176075"></a>

## FModelingToolsEditorModeToolkit::ClearPresetComboList

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 210 · prototype

```
void FModelingToolsEditorModeToolkit::ClearPresetComboList()
```

[Разбор связанной реализации](symbols-0176.md#sym-175685)

<a id="sym-176076"></a>

## FModelingToolsEditorModeToolkit::UpdateCategoryButtonLabelVisibility

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 215 · prototype

```
void FModelingToolsEditorModeToolkit::UpdateCategoryButtonLabelVisibility(UObject * Obj,FPropertyChangedEvent & ChangeEvent)
```

[Разбор связанной реализации](symbols-0176.md#sym-175731)

Комментарий исходника

```
Updates the category button labels' visibility based off of the current editor preference for it
```

<a id="sym-176077"></a>

## FModelingToolsEditorModeToolkit::UpdateSelectionColors

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 220 · prototype

```
void FModelingToolsEditorModeToolkit::UpdateSelectionColors(UObject * Obj,FPropertyChangedEvent & ChangeEvent) const
```

[Разбор связанной реализации](symbols-0176.md#sym-175732)

Комментарий исходника

```
Updates the mesh element selection colors based off of the current editor preference for it
```

<a id="sym-176078"></a>

## FModelingToolsEditorModeToolkit::EngineAssetsSelected

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsEditorModeToolkit.h, строка 235 · prototype

```
bool FModelingToolsEditorModeToolkit::EngineAssetsSelected() const
```

[Разбор связанной реализации](symbols-0176.md#sym-175743)

Комментарий исходника

```
tests if selection includes components backed by assets from the /Engine folder, of types the tools might otherwise modify (currently, static meshes)
```

<a id="sym-176079"></a>

## UModelingToolsHostCustomizationAPI::SupportsAcceptCancelButtonOverride

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsHostCustomizationAPI.h, строка 25 · function

```
bool UModelingToolsHostCustomizationAPI::SupportsAcceptCancelButtonOverride()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-176080"></a>

## UModelingToolsHostCustomizationAPI::RequestAcceptCancelButtonOverride

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsHostCustomizationAPI.h, строка 26 · prototype

```
bool UModelingToolsHostCustomizationAPI::RequestAcceptCancelButtonOverride(FAcceptCancelButtonOverrideParams & Params)
```

[Разбор связанной реализации](symbols-0176.md#sym-175746)

<a id="sym-176081"></a>

## UModelingToolsHostCustomizationAPI::SupportsCompleteButtonOverride

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsHostCustomizationAPI.h, строка 28 · function

```
bool UModelingToolsHostCustomizationAPI::SupportsCompleteButtonOverride()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-176082"></a>

## UModelingToolsHostCustomizationAPI::RequestCompleteButtonOverride

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsHostCustomizationAPI.h, строка 29 · prototype

```
bool UModelingToolsHostCustomizationAPI::RequestCompleteButtonOverride(FCompleteButtonOverrideParams & Params)
```

[Разбор связанной реализации](symbols-0176.md#sym-175747)

<a id="sym-176083"></a>

## UModelingToolsHostCustomizationAPI::ClearButtonOverrides

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsHostCustomizationAPI.h, строка 31 · prototype

```
void UModelingToolsHostCustomizationAPI::ClearButtonOverrides()
```

[Разбор связанной реализации](symbols-0176.md#sym-175748)

<a id="sym-176084"></a>

## UModelingToolsHostCustomizationAPI::Register

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsHostCustomizationAPI.h, строка 34 · prototype

```
UModelingToolsHostCustomizationAPI * UModelingToolsHostCustomizationAPI::Register(UInteractiveToolsContext * ToolsContext,TSharedRef<FModelingToolsEditorModeToolkit> Toolkit)
```

[Разбор связанной реализации](symbols-0176.md#sym-175749)

Комментарий исходника

```
Helper to create, initialize, and register a UModelingToolsHostCustomizationAPI object with the context store
```

<a id="sym-176085"></a>

## UModelingToolsHostCustomizationAPI::Deregister

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsHostCustomizationAPI.h, строка 38 · prototype

```
bool UModelingToolsHostCustomizationAPI::Deregister(UInteractiveToolsContext * ToolsContext)
```

[Разбор связанной реализации](symbols-0176.md#sym-175750)

Комментарий исходника

```
Helper to deregister the UModelingToolsHostCustomizationAPI from the context store
```

<a id="sym-176086"></a>

## FModelingToolsManagerCommands::FModelingToolsManagerCommands

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsManagerActions.h, строка 15 · prototype

```
FModelingToolsManagerCommands::FModelingToolsManagerCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-176087"></a>

## FModelingToolsManagerCommands::FindToolByName

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsManagerActions.h, строка 39 · prototype

```
TSharedPtr<FUICommandInfo> FModelingToolsManagerCommands::FindToolByName(FString Name,bool & bFound) const
```

[Разбор связанной реализации](symbols-0176.md#sym-175752)

Комментарий исходника

```
Find Tool start-command below by registered name (tool icon name in Mode palette)
```

<a id="sym-176088"></a>

## FModelingToolsManagerCommands::GetCommandLabel

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsManagerActions.h, строка 45 · prototype

```
FText FModelingToolsManagerCommands::GetCommandLabel(TSharedPtr<const FUICommandInfo> Command,bool bShortName) const
```

[Разбор связанной реализации](symbols-0176.md#sym-175753)

Комментарий исходника

```
Helper that gets the regular command label (result of GetLabel) or a shortened version
 if one was registered and bShortName is true.
```

<a id="sym-176089"></a>

## FModelingToolsManagerCommands::RegisterCommands

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsManagerActions.h, строка 245 · prototype

```
void FModelingToolsManagerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0176.md#sym-175754)

Комментарий исходника

```
Initialize above commands
```

<a id="sym-176090"></a>

## FModelingToolsManagerCommands::RegisterExtensionPaletteCommand

Plugins/Editor/ModelingToolsEditorMode/Source/ModelingToolsEditorMode/Public/ModelingToolsManagerActions.h, строка 253 · prototype

```
TSharedPtr<FUICommandInfo> FModelingToolsManagerCommands::RegisterExtensionPaletteCommand(FName Name,const FText & Label,const FText & Tooltip,const FSlateIcon & Icon)
```

[Разбор связанной реализации](symbols-0176.md#sym-175755)

Комментарий исходника

```
Dynamically register a new UI Command based on the given Name/Label/Tooltip/Icon.
This is intended to be used outside of RegisterCommands(), eg by Modeling Mode extensions
loaded when the Toolkit is created.
```

<a id="sym-176091"></a>

## IMPLEMENT_MODULE

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerModule.cpp, строка 15 · function

```
IMPLEMENT_MODULE(FLightMixerModule,LightMixer)
```

Границы Ctags · строки 15–22

```
19 Вызывает FLightMixerStyle::Initialize()
21 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FLightMixerModule::Initialize)
```

<a id="sym-176092"></a>

## FLightMixerModule::ShutdownModule

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerModule.cpp, строка 24 · function

```
void FLightMixerModule::ShutdownModule()
```

AST · строки 24–29

```
26 Вызывает FLightMixerStyle::Shutdown()
28 Вызывает Teardown()
```

<a id="sym-176093"></a>

## FLightMixerModule::Get

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerModule.cpp, строка 31 · function

```
FLightMixerModule & FLightMixerModule::Get()
```

Границы Ctags · строки 31–34

```
33 Возвращает FModuleManager::LoadModuleChecked< FLightMixerModule >("LightMixer")
```

<a id="sym-176094"></a>

## FLightMixerModule::OpenProjectSettings

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerModule.cpp, строка 36 · function

```
void FLightMixerModule::OpenProjectSettings()
```

AST · строки 36–40

```
38 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings") .ShowViewer("Editor", "Plugins", "Light Mixer")
```

<a id="sym-176095"></a>

## FLightMixerModule::Initialize

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerModule.cpp, строка 42 · function

```
void FLightMixerModule::Initialize()
```

AST · строки 42–47

```
44 Вызывает FObjectMixerEditorModule::Initialize()
46 Записывает в DefaultFilterClass значение ULightMixerObjectFilter::StaticClass()
```

<a id="sym-176096"></a>

## FLightMixerModule::GetModuleName

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerModule.cpp, строка 49 · function

```
FName FLightMixerModule::GetModuleName() const
```

AST · строки 49–52

```
51 Возвращает "LightMixer"
```

<a id="sym-176097"></a>

## FLightMixerModule::SetupMenuItemVariables

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerModule.cpp, строка 54 · function

```
void FLightMixerModule::SetupMenuItemVariables()
```

AST · строки 54–62

```
56 Записывает в TabLabel значение LOCTEXT("LightMixerTabLabel", "Light Mixer")
58 Записывает в MenuItemName значение LOCTEXT("OpenLightMixerEditorMenuItem", "Light Mixer")
59 Записывает в MenuItemIcon значение FSlateIcon(FLightMixerStyle::Get().GetStyleSetName(), "LightMixer.ToolbarButton", "LightMixer.ToolbarButton.Small")
61 Записывает в MenuItemTooltip значение LOCTEXT("OpenLightMixerEditorTooltip", "Open Light Mixer")
```

<a id="sym-176098"></a>

## FLightMixerModule::GetTabSpawnerId

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerModule.cpp, строка 64 · function

```
FName FLightMixerModule::GetTabSpawnerId()
```

AST · строки 64–67

```
66 Возвращает "LightMixerToolkit"
```

<a id="sym-176099"></a>

## FLightMixerModule::RegisterSettings

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerModule.cpp, строка 69 · function

```
void FLightMixerModule::RegisterSettings() const
```

AST · строки 69–80

```
71 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
74   Объявляет — const TSharedPtr<ISettingsSection> ProjectSettingsSectionPtr = SettingsModule->RegisterSettings( "Editor", "Plugins", "Light Mixer", LOCTEXT("LightMixerSettingsDisplayName", "Light Mixer"), LOCTEXT("LightMixerSettingsDescription", "Configure Light Mixer user settings"), GetMutableDefault<ULightMixerEditorSettings>());
```

<a id="sym-176100"></a>

## FLightMixerModule::UnregisterSettings

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerModule.cpp, строка 82 · function

```
void FLightMixerModule::UnregisterSettings() const
```

AST · строки 82–88

```
84 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
86   Вызывает SettingsModule->UnregisterSettings("Editor", "Plugins", "Light Mixer")
```

<a id="sym-176101"></a>

## FLightMixerStyle::Initialize

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerStyle.cpp, строка 14 · function

```
void FLightMixerStyle::Initialize()
```

AST · строки 14–21

```
16 Если (!StyleInstance.IsValid())
18   Записывает в StyleInstance значение Create()
19   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-176102"></a>

## FLightMixerStyle::Shutdown

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerStyle.cpp, строка 23 · function

```
void FLightMixerStyle::Shutdown()
```

AST · строки 23–28

```
25 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
26 Вызывает ensure(StyleInstance.IsUnique())
27 Вызывает StyleInstance.Reset()
```

<a id="sym-176103"></a>

## FLightMixerStyle::ReloadTextures

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerStyle.cpp, строка 30 · function

```
void FLightMixerStyle::ReloadTextures()
```

AST · строки 30–33

```
32 Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-176104"></a>

## FLightMixerStyle::Get

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerStyle.cpp, строка 35 · function

```
const ISlateStyle & FLightMixerStyle::Get()
```

Границы Ctags · строки 35–38

```
37 Возвращает *StyleInstance
```

<a id="sym-176105"></a>

## FLightMixerStyle::GetStyleSetName

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerStyle.cpp, строка 40 · function

```
const FName & FLightMixerStyle::GetStyleSetName() const
```

Границы Ctags · строки 40–44

```
42 Объявляет — static FName StyleName(TEXT("LightMixer"));
43 Возвращает StyleName
```

<a id="sym-176106"></a>

## FLightMixerStyle::GetBrush

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerStyle.cpp, строка 46 · function

```
const FSlateBrush * FLightMixerStyle::GetBrush(const FName PropertyName,const ANSICHAR * Specifier,const ISlateStyle * RequestingStyle) const
```

Возвращает результат StyleInstance->GetBrush с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает StyleInstance->GetBrush(PropertyName, Specifier)
```

<a id="sym-176107"></a>

## FLightMixerStyle::GetExternalPluginContent

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerStyle.cpp, строка 64 · function

```
FString FLightMixerStyle::GetExternalPluginContent(const FString & PluginName,const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 64–68

```
66 Объявляет — FString ContentDir = IPluginManager::Get().FindPlugin(PluginName)->GetBaseDir() / RelativePath + Extension;
67 Возвращает ContentDir
```

<a id="sym-176108"></a>

## FLightMixerStyle::Create

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerStyle.cpp, строка 70 · function

```
TSharedRef<FSlateStyleSet> FLightMixerStyle::Create()
```

AST · строки 70–87

```
72 Объявляет — TSharedRef<FSlateStyleSet> Style = MakeShared<FSlateStyleSet>("LightMixer");
74 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("LightMixer"));
75 Если (ensure(Plugin.IsValid()))
77   Вызывает Style->SetContentRoot(FPaths::Combine(Plugin->GetBaseDir(), TEXT("Resources")))
80 Вызывает Style->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
83 Вызывает Style->Set("LightMixer.ToolbarButton", new IMAGE_BRUSH_SVG("Icons/LightMixer", Icon40x40))
84 Вызывает Style->Set("LightMixer.ToolbarButton.Small", new IMAGE_BRUSH_SVG("Icons/LightMixer", Icon20x20))
86 Возвращает Style
```

<a id="sym-176109"></a>

## FLightMixerStyle::Initialize

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerStyle.h, строка 13 · prototype

```
void FLightMixerStyle::Initialize()
```

[Разбор связанной реализации](symbols-0177.md#sym-176101)

<a id="sym-176110"></a>

## FLightMixerStyle::Shutdown

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerStyle.h, строка 15 · prototype

```
void FLightMixerStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0177.md#sym-176102)

<a id="sym-176111"></a>

## FLightMixerStyle::ReloadTextures

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerStyle.h, строка 17 · prototype

```
void FLightMixerStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0177.md#sym-176103)

<a id="sym-176112"></a>

## FLightMixerStyle::Get

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerStyle.h, строка 19 · prototype

```
const ISlateStyle & FLightMixerStyle::Get()
```

[Разбор связанной реализации](symbols-0177.md#sym-176104)

<a id="sym-176113"></a>

## FLightMixerStyle::GetStyleSetName

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerStyle.h, строка 21 · prototype

```
const FName & FLightMixerStyle::GetStyleSetName() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176105)

<a id="sym-176114"></a>

## FLightMixerStyle::GetBrush

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerStyle.h, строка 23 · prototype

```
const FSlateBrush * FLightMixerStyle::GetBrush(const FName PropertyName,const ANSICHAR * Specifier=nullptr,const ISlateStyle * RequestingStyle=nullptr) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176106)

<a id="sym-176115"></a>

## FLightMixerStyle::GetWidgetStyle

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerStyle.h, строка 26 · function

```
const WidgetStyleType & FLightMixerStyle::GetWidgetStyle(FName PropertyName,const ANSICHAR * Specifier=nullptr)
```

Границы Ctags · строки 26–29

```
28 Возвращает StyleInstance->GetWidgetStyle<WidgetStyleType>(PropertyName, Specifier)
```

<a id="sym-176116"></a>

## FLightMixerStyle::GetExternalPluginContent

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerStyle.h, строка 33 · prototype

```
FString FLightMixerStyle::GetExternalPluginContent(const FString & PluginName,const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0177.md#sym-176107)

<a id="sym-176117"></a>

## FLightMixerStyle::Create

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Private/LightMixerStyle.h, строка 35 · prototype

```
TSharedRef<FSlateStyleSet> FLightMixerStyle::Create()
```

[Разбор связанной реализации](symbols-0177.md#sym-176108)

<a id="sym-176118"></a>

## ULightMixerEditorSettings::ULightMixerEditorSettings

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Public/LightMixerEditorSettings.h, строка 13 · function

```
ULightMixerEditorSettings::ULightMixerEditorSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-176119"></a>

## FLightMixerModule::StartupModule

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Public/LightMixerModule.h, строка 14 · prototype

```
UE_API void FLightMixerModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-176120"></a>

## FLightMixerModule::ShutdownModule

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Public/LightMixerModule.h, строка 15 · prototype

```
UE_API void FLightMixerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0177.md#sym-176092)

<a id="sym-176121"></a>

## FLightMixerModule::Get

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Public/LightMixerModule.h, строка 18 · prototype

```
UE_API FLightMixerModule & FLightMixerModule::Get()
```

[Разбор связанной реализации](symbols-0177.md#sym-176093)

<a id="sym-176122"></a>

## FLightMixerModule::OpenProjectSettings

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Public/LightMixerModule.h, строка 20 · prototype

```
UE_API void FLightMixerModule::OpenProjectSettings()
```

[Разбор связанной реализации](symbols-0177.md#sym-176094)

<a id="sym-176123"></a>

## FLightMixerModule::Initialize

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Public/LightMixerModule.h, строка 23 · prototype

```
UE_API void FLightMixerModule::Initialize()
```

[Разбор связанной реализации](symbols-0177.md#sym-176095)

Комментарий исходника

```
~ Begin FObjectMixerEditorModule overrides
```

<a id="sym-176124"></a>

## FLightMixerModule::GetModuleName

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Public/LightMixerModule.h, строка 24 · prototype

```
UE_API FName FLightMixerModule::GetModuleName() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176096)

<a id="sym-176125"></a>

## FLightMixerModule::SetupMenuItemVariables

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Public/LightMixerModule.h, строка 25 · prototype

```
UE_API void FLightMixerModule::SetupMenuItemVariables()
```

[Разбор связанной реализации](symbols-0177.md#sym-176097)

<a id="sym-176126"></a>

## FLightMixerModule::GetTabSpawnerId

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Public/LightMixerModule.h, строка 26 · prototype

```
UE_API FName FLightMixerModule::GetTabSpawnerId()
```

[Разбор связанной реализации](symbols-0177.md#sym-176098)

<a id="sym-176127"></a>

## FLightMixerModule::RegisterSettings

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Public/LightMixerModule.h, строка 27 · prototype

```
UE_API void FLightMixerModule::RegisterSettings() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176099)

<a id="sym-176128"></a>

## FLightMixerModule::UnregisterSettings

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Public/LightMixerModule.h, строка 28 · prototype

```
UE_API void FLightMixerModule::UnregisterSettings() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176100)

<a id="sym-176129"></a>

## ULightMixerObjectFilter::GetObjectClassesToFilter

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Public/LightMixerObjectFilter.h, строка 18 · function

```
TSet<UClass * > ULightMixerObjectFilter::GetObjectClassesToFilter() const
```

AST · строки 18–24

```
20 Возвращает { ULightComponent::StaticClass() }
```

<a id="sym-176130"></a>

## ULightMixerObjectFilter::GetObjectClassesToPlace

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Public/LightMixerObjectFilter.h, строка 26 · function

```
TSet<TSubclassOf<AActor>> ULightMixerObjectFilter::GetObjectClassesToPlace() const
```

AST · строки 26–32

```
28 Возвращает { ALight::StaticClass() }
```

<a id="sym-176131"></a>

## ULightMixerObjectFilter::GetShowTransientObjects

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Public/LightMixerObjectFilter.h, строка 34 · function

```
bool ULightMixerObjectFilter::GetShowTransientObjects() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–37

```
36 Возвращает true
```

<a id="sym-176132"></a>

## ULightMixerObjectFilter::GetColumnsToShowByDefault

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Public/LightMixerObjectFilter.h, строка 39 · function

```
TSet<FName> ULightMixerObjectFilter::GetColumnsToShowByDefault() const
```

AST · строки 39–45

```
41 Возвращает { "Intensity", "LightColor", "LightingChannels", "AttenuationRadius" }
```

<a id="sym-176133"></a>

## ULightMixerObjectFilter::GetForceAddedColumns

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Public/LightMixerObjectFilter.h, строка 47 · function

```
TSet<FName> ULightMixerObjectFilter::GetForceAddedColumns() const
```

AST · строки 47–50

```
49 Возвращает {"LightColor", "LightingChannels"}
```

<a id="sym-176134"></a>

## ULightMixerObjectFilter::ShouldIncludeUnsupportedProperties

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Public/LightMixerObjectFilter.h, строка 52 · function

```
bool ULightMixerObjectFilter::ShouldIncludeUnsupportedProperties() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–55

```
54 Возвращает false
```

<a id="sym-176135"></a>

## ULightMixerObjectFilter::GetObjectMixerPropertyInheritanceInclusionOptions

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Public/LightMixerObjectFilter.h, строка 57 · function

```
EObjectMixerInheritanceInclusionOptions ULightMixerObjectFilter::GetObjectMixerPropertyInheritanceInclusionOptions() const
```

AST · строки 57–60

```
59 Возвращает EObjectMixerInheritanceInclusionOptions::IncludeAllParentsAndChildren
```

<a id="sym-176136"></a>

## ULightMixerObjectFilter::GetObjectMixerPlacementClassInclusionOptions

Plugins/Editor/ObjectMixer/LightMixer/Source/LightMixer/Public/LightMixerObjectFilter.h, строка 62 · function

```
EObjectMixerInheritanceInclusionOptions ULightMixerObjectFilter::GetObjectMixerPlacementClassInclusionOptions() const
```

AST · строки 62–65

```
64 Возвращает EObjectMixerInheritanceInclusionOptions::IncludeAllChildren
```

<a id="sym-176137"></a>

## UAssetDefinition_MixerBlueprintObjectFilter::GetAssetDisplayName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/AssetDefinition/AssetDefinition_MixerBlueprintObjectFilter.h, строка 14 · function

```
FText UAssetDefinition_MixerBlueprintObjectFilter::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_MixerBlueprintObjectFilter", "Object Mixer Filter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_MixerBlueprintObjectFilter", "Object Mixer Filter")
```

<a id="sym-176138"></a>

## UAssetDefinition_MixerBlueprintObjectFilter::GetAssetClass

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/AssetDefinition/AssetDefinition_MixerBlueprintObjectFilter.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MixerBlueprintObjectFilter::GetAssetClass() const
```

Возвращает результат UObjectMixerBlueprintObjectFilter::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает UObjectMixerBlueprintObjectFilter::StaticClass()
```

<a id="sym-176139"></a>

## UAssetDefinition_MixerBlueprintObjectFilter::GetAssetCategories

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/AssetDefinition/AssetDefinition_MixerBlueprintObjectFilter.h, строка 16 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MixerBlueprintObjectFilter::GetAssetCategories() const
```

AST · строки 16–23

```
18 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Misc, NSLOCTEXT("AssetDefinition", "AssetDefinition_MixerBlueprintObjectFilterSubMenu", "Other"), ECategoryMenuType::Section) };
22 Возвращает Categories
```

<a id="sym-176140"></a>

## UObjectMixerObjectFilter::PostCDOCompiled

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectFilter/ObjectMixerEditorObjectFilter.cpp, строка 9 · function

```
void UObjectMixerObjectFilter::PostCDOCompiled(const FPostCDOCompiledContext & Context)
```

AST · строки 9–18

```
11 Вызывает UObject::PostCDOCompiled(Context)
14 Если (!Context.bIsRegeneratingOnLoad)
16   Вызывает FObjectMixerEditorModule::Get().OnBlueprintFilterCompiled().Broadcast()
```

<a id="sym-176141"></a>

## UObjectMixerObjectFilter::GetShowTransientObjects

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectFilter/ObjectMixerEditorObjectFilter.cpp, строка 20 · function

```
bool UObjectMixerObjectFilter::GetShowTransientObjects() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–23

```
22 Возвращает false
```

<a id="sym-176142"></a>

## UObjectMixerObjectFilter::ShouldAllowHybridRows

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectFilter/ObjectMixerEditorObjectFilter.cpp, строка 25 · function

```
bool UObjectMixerObjectFilter::ShouldAllowHybridRows() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–28

```
27 Возвращает true
```

<a id="sym-176143"></a>

## UObjectMixerObjectFilter::ShouldAllowColumnCustomizationByUser

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectFilter/ObjectMixerEditorObjectFilter.cpp, строка 30 · function

```
bool UObjectMixerObjectFilter::ShouldAllowColumnCustomizationByUser() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-176144"></a>

## UObjectMixerObjectFilter::GetColumnsToShowByDefault

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectFilter/ObjectMixerEditorObjectFilter.cpp, строка 35 · function

```
TSet<FName> UObjectMixerObjectFilter::GetColumnsToShowByDefault() const
```

AST · строки 35–38

```
37 Возвращает {}
```

<a id="sym-176145"></a>

## UObjectMixerObjectFilter::GetColumnsToExclude

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectFilter/ObjectMixerEditorObjectFilter.cpp, строка 40 · function

```
TSet<FName> UObjectMixerObjectFilter::GetColumnsToExclude() const
```

AST · строки 40–43

```
42 Возвращает {}
```

<a id="sym-176146"></a>

## UObjectMixerObjectFilter::GetObjectMixerPropertyInheritanceInclusionOptions

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectFilter/ObjectMixerEditorObjectFilter.cpp, строка 45 · function

```
EObjectMixerInheritanceInclusionOptions UObjectMixerObjectFilter::GetObjectMixerPropertyInheritanceInclusionOptions() const
```

AST · строки 45–48

```
47 Возвращает EObjectMixerInheritanceInclusionOptions::None
```

<a id="sym-176147"></a>

## UObjectMixerObjectFilter::GetObjectMixerPlacementClassInclusionOptions

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectFilter/ObjectMixerEditorObjectFilter.cpp, строка 50 · function

```
EObjectMixerInheritanceInclusionOptions UObjectMixerObjectFilter::GetObjectMixerPlacementClassInclusionOptions() const
```

AST · строки 50–53

```
52 Возвращает EObjectMixerInheritanceInclusionOptions::None
```

<a id="sym-176148"></a>

## UObjectMixerObjectFilter::ShouldIncludeUnsupportedProperties

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectFilter/ObjectMixerEditorObjectFilter.cpp, строка 55 · function

```
bool UObjectMixerObjectFilter::ShouldIncludeUnsupportedProperties() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–58

```
57 Возвращает false
```

<a id="sym-176149"></a>

## UObjectMixerObjectFilter::GetPropertiesThatRequireListRefresh

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectFilter/ObjectMixerEditorObjectFilter.cpp, строка 60 · function

```
TSet<FName> UObjectMixerObjectFilter::GetPropertiesThatRequireListRefresh() const
```

AST · строки 60–63

```
62 Возвращает { "Mobility" }
```

<a id="sym-176150"></a>

## UObjectMixerObjectFilter::FindAssociatedActors

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectFilter/ObjectMixerEditorObjectFilter.cpp, строка 65 · function

```
TArray<AActor * > UObjectMixerObjectFilter::FindAssociatedActors(AActor * InActor) const
```

AST · строки 65–68

```
67 Возвращает {}
```

<a id="sym-176151"></a>

## UObjectMixerObjectFilter::IsActorAssociated

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectFilter/ObjectMixerEditorObjectFilter.cpp, строка 70 · function

```
bool UObjectMixerObjectFilter::IsActorAssociated(AActor * Actor,AActor * AssociatedActor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–73

```
72 Возвращает false
```

<a id="sym-176152"></a>

## UObjectMixerObjectFilter::GetActorSubObjects

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectFilter/ObjectMixerEditorObjectFilter.cpp, строка 75 · function

```
TArray<FObjectMixerEditorActorSubObject> UObjectMixerObjectFilter::GetActorSubObjects(AActor * InActor) const
```

AST · строки 75–78

```
77 Возвращает {}
```

<a id="sym-176153"></a>

## UObjectMixerObjectFilter::HasCustomDropHandling

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectFilter/ObjectMixerEditorObjectFilter.cpp, строка 80 · function

```
bool UObjectMixerObjectFilter::HasCustomDropHandling(const ISceneOutlinerTreeItem & DropTarget) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–83

```
82 Возвращает false
```

<a id="sym-176154"></a>

## UObjectMixerObjectFilter::ValidateDrop

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectFilter/ObjectMixerEditorObjectFilter.cpp, строка 85 · function

```
FSceneOutlinerDragValidationInfo UObjectMixerObjectFilter::ValidateDrop(const ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

Возвращает результат FSceneOutlinerDragValidationInfo::Invalid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает FSceneOutlinerDragValidationInfo::Invalid()
```

<a id="sym-176155"></a>

## UObjectMixerObjectFilter::OnDrop

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectFilter/ObjectMixerEditorObjectFilter.cpp, строка 90 · function

```
void UObjectMixerObjectFilter::OnDrop(ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

AST · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-176156"></a>

## UObjectMixerObjectFilter::GetParentAndChildClassesFromSpecifiedClasses

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectFilter/ObjectMixerEditorObjectFilter.cpp, строка 94 · function

```
TSet<UClass * > UObjectMixerObjectFilter::GetParentAndChildClassesFromSpecifiedClasses(const TSet<UClass * > & InSpecifiedClasses,EObjectMixerInheritanceInclusionOptions Options)
```

AST · строки 94–162

```
98 Если (Options == EObjectMixerInheritanceInclusionOptions::None)
100   Возвращает InSpecifiedClasses
103 Объявляет — TSet<UClass*> ReturnValue;
105 Объявляет — auto GetChildClassesLambda = [](const UClass* Class, TSet<UClass*>& OutReturnValue, const bool bRecursive) { TArray<UClass*> DerivedClasses; GetDerivedClasses(Class, DerivedClasses, bRecursive); OutReturnValue.Append(DerivedClasses); };
112 Перебор — for (UClass* Class : InSpecifiedClasses)
114   Вызывает ReturnValue.Add(Class)
119   Если (Options == EObjectMixerInheritanceInclusionOptions::IncludeOnlyImmediateParent || Options == EObjectMixerInheritanceInclusionOptions::IncludeOnlyImmediateParentAndChildren || Options == EObjectMixerInheritanceInclusionOptions::IncludeOnlyImmediateParentAndAllChildren)
123     Если (UClass* Super = Class->GetSuperClass())
125       Вызывает ReturnValue.Add(Super)
129   Если (Options == EObjectMixerInheritanceInclusionOptions::IncludeAllParents || Options == EObjectMixerInheritanceInclusionOptions::IncludeAllParentsAndChildren || Options == EObjectMixerInheritanceInclusionOptions::IncludeAllParentsAndOnlyImmediateChildren)
133     Если (UClass* Super = Class->GetSuperClass())
135       Цикл с условием — while (Super)
137         Вызывает ReturnValue.Add(Super)
138         Записывает в Super значение Super->GetSuperClass()
146   Если (Options == EObjectMixerInheritanceInclusionOptions::IncludeOnlyImmediateChildren || Options == EObjectMixerInheritanceInclusionOptions::IncludeOnlyImmediateParentAndChildren || Options == EObjectMixerInheritanceInclusionOptions::IncludeAllParentsAndOnlyImmediateChildren)
150     Вызывает GetChildClassesLambda(Class, ReturnValue, false)
153   Если (Options == EObjectMixerInheritanceInclusionOptions::IncludeAllChildren || Options == EObjectMixerInheritanceInclusionOptions::IncludeAllParentsAndChildren || Options == EObjectMixerInheritanceInclusionOptions::IncludeOnlyImmediateParentAndAllChildren)
157     Вызывает GetChildClassesLambda(Class, ReturnValue, true)
161 Возвращает ReturnValue
```

<a id="sym-176157"></a>

## UObjectMixerObjectFilter::GetParentAndChildClassesFromSpecifiedClasses::__anon98950dd40102

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectFilter/ObjectMixerEditorObjectFilter.cpp, строка 106 · function

```
UObjectMixerObjectFilter::GetParentAndChildClassesFromSpecifiedClasses::__anon98950dd40102(const UClass* Class, TSet<UClass*>& OutReturnValue, const bool bRecursive)
```

Лямбда AST · строки 106–110

```
105 Захват лямбды — []
107 Объявляет — TArray<UClass*> DerivedClasses;
108 Вызывает GetDerivedClasses(Class, DerivedClasses, bRecursive)
109 Вызывает OutReturnValue.Append(DerivedClasses)
```

<a id="sym-176158"></a>

## UObjectMixerObjectFilter::GetParentAndChildClassesFromSpecifiedClasses

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectFilter/ObjectMixerEditorObjectFilter.cpp, строка 164 · function

```
TSet<UClass * > UObjectMixerObjectFilter::GetParentAndChildClassesFromSpecifiedClasses(const TSet<TSubclassOf<AActor>> & InSpecifiedClasses,EObjectMixerInheritanceInclusionOptions Options)
```

AST · строки 164–175

```
167 Объявляет — TSet<UClass*> AsUClasses;
169 Перебор — for (TSubclassOf<AActor> ActorClass : InSpecifiedClasses)
171   Вызывает AsUClasses.Add(ActorClass)
174 Возвращает GetParentAndChildClassesFromSpecifiedClasses(AsUClasses, Options)
```

<a id="sym-176159"></a>

## IMPLEMENT_MODULE

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 25 · function

```
IMPLEMENT_MODULE(FObjectMixerEditorModule,ObjectMixerEditor)
```

Границы Ctags · строки 25–35

```
29 Вызывает FObjectMixerEditorStyle::Initialize()
34 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FObjectMixerEditorModule::Initialize)
```

<a id="sym-176160"></a>

## FObjectMixerEditorModule::ShutdownModule

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 37 · function

```
void FObjectMixerEditorModule::ShutdownModule()
```

AST · строки 37–44

```
39 Вызывает FObjectMixerEditorStyle::Shutdown()
41 Вызывает UnregisterMenuGroup()
43 Вызывает Teardown()
```

<a id="sym-176161"></a>

## FObjectMixerEditorModule::GetWorld

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 46 · function

```
UWorld * FObjectMixerEditorModule::GetWorld()
```

AST · строки 46–50

```
48 Вызывает check(GEditor)
49 Возвращает GEditor->GetEditorWorldContext().World()
```

<a id="sym-176162"></a>

## FObjectMixerEditorModule::Initialize

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 52 · function

```
void FObjectMixerEditorModule::Initialize()
```

AST · строки 52–58

```
54 Вызывает SetupMenuItemVariables()
56 Вызывает RegisterTabSpawner()
57 Вызывает RegisterSettings()
```

<a id="sym-176163"></a>

## FObjectMixerEditorModule::Teardown

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 60 · function

```
void FObjectMixerEditorModule::Teardown()
```

AST · строки 60–68

```
62 Вызывает ListModel.Reset()
64 Вызывает UToolMenus::UnregisterOwner(this)
66 Вызывает UnregisterTabSpawner()
67 Вызывает UnregisterSettings()
```

<a id="sym-176164"></a>

## FObjectMixerEditorModule::Get

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 70 · function

```
FObjectMixerEditorModule & FObjectMixerEditorModule::Get()
```

Границы Ctags · строки 70–73

```
72 Возвращает FModuleManager::LoadModuleChecked<FObjectMixerEditorModule>("ObjectMixerEditor")
```

<a id="sym-176165"></a>

## FObjectMixerEditorModule::OpenProjectSettings

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 75 · function

```
void FObjectMixerEditorModule::OpenProjectSettings()
```

AST · строки 75–79

```
77 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings") .ShowViewer("Editor", "Plugins", "Object Mixer")
```

<a id="sym-176166"></a>

## FObjectMixerEditorModule::GetModuleName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 81 · function

```
FName FObjectMixerEditorModule::GetModuleName() const
```

AST · строки 81–84

```
83 Возвращает "ObjectMixerEditor"
```

<a id="sym-176167"></a>

## FObjectMixerEditorModule::MakeObjectMixerDialog

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 86 · function

```
TSharedPtr<SWidget> FObjectMixerEditorModule::MakeObjectMixerDialog(TSubclassOf<UObjectMixerObjectFilter> InDefaultFilterClass)
```

AST · строки 86–103

```
89 Если (!ListModel.IsValid())
91   Записывает в ListModel значение MakeShared<FObjectMixerEditorList>(GetModuleName())
92   Вызывает ListModel->Initialize()
95 Если (InDefaultFilterClass)
97   Вызывает ListModel->SetDefaultFilterClass(InDefaultFilterClass)
100 Объявляет — const TSharedPtr<SWidget> ObjectMixerDialog = ListModel->CreateWidget();
102 Возвращает ObjectMixerDialog
```

<a id="sym-176168"></a>

## FObjectMixerEditorModule::GetSequencers

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 105 · function

```
TArray<TWeakPtr<ISequencer>> FObjectMixerEditorModule::GetSequencers() const
```

AST · строки 105–108

```
107 Возвращает FLevelEditorSequencerIntegration::Get().GetSequencers()
```

<a id="sym-176169"></a>

## FObjectMixerEditorModule::FindNomadTab

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 110 · function

```
TSharedPtr<SDockTab> FObjectMixerEditorModule::FindNomadTab()
```

AST · строки 110–118

```
112 Если (!DockTab.IsValid())
114   Записывает в DockTab значение FGlobalTabmanager::Get()->FindExistingLiveTab(GetTabSpawnerId())
117 Возвращает DockTab.Pin()
```

<a id="sym-176170"></a>

## FObjectMixerEditorModule::RegenerateListWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 120 · function

```
bool FObjectMixerEditorModule::RegenerateListWidget()
```

AST · строки 120–130

```
122 Если (const TSharedPtr<SDockTab> FoundTab = FindNomadTab())
124   Объявляет — const TSharedPtr<SWidget> ObjectMixerDialog = MakeObjectMixerDialog(DefaultFilterClass);
125   Вызывает FoundTab->SetContent(ObjectMixerDialog ? ObjectMixerDialog.ToSharedRef() : SNullWidget::NullWidget)
126   Возвращает true
129 Возвращает false
```

<a id="sym-176171"></a>

## FObjectMixerEditorModule::OnRenameCommand

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 132 · function

```
void FObjectMixerEditorModule::OnRenameCommand()
```

AST · строки 132–138

```
134 Если (ListModel.IsValid())
136   Вызывает ListModel->OnRenameCommand()
```

<a id="sym-176172"></a>

## FObjectMixerEditorModule::RegisterMenuGroup

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 140 · function

```
void FObjectMixerEditorModule::RegisterMenuGroup()
```

AST · строки 140–146

```
142 Записывает в WorkspaceGroup значение WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory()->AddGroup( LOCTEXT("ObjectMixerMenuGroupItemName", "Object Mixer"), FSlateIcon(FObjectMixerEditorStyle::Get().GetStyleSetName(), "ObjectMixer.ToolbarButton", "ObjectMixer.ToolbarButton.Small"))
```

<a id="sym-176173"></a>

## FObjectMixerEditorModule::UnregisterMenuGroup

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 148 · function

```
void FObjectMixerEditorModule::UnregisterMenuGroup()
```

AST · строки 148–160

```
150 Если (WorkspaceGroup)
152   Перебор — for (const TSharedRef<FWorkspaceItem>& ChildItem : WorkspaceGroup->GetChildItems())
154     Вызывает WorkspaceGroup->RemoveItem(ChildItem)
157   Вызывает WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory()->RemoveItem(WorkspaceGroup.ToSharedRef())
158   Вызывает WorkspaceGroup.Reset()
```

<a id="sym-176174"></a>

## FObjectMixerEditorModule::SetupMenuItemVariables

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 162 · function

```
void FObjectMixerEditorModule::SetupMenuItemVariables()
```

AST · строки 162–173

```
164 Записывает в TabLabel значение LOCTEXT("ObjectMixerTabLabel", "Object Mixer")
166 Записывает в MenuItemName значение LOCTEXT("ObjectMixerEditorMenuItem", "Object Mixer")
167 Записывает в MenuItemIcon значение FSlateIcon(FObjectMixerEditorStyle::Get().GetStyleSetName(), "ObjectMixer.ToolbarButton", "ObjectMixer.ToolbarButton.Small")
169 Записывает в MenuItemTooltip значение LOCTEXT("ObjectMixerEditorMenuItemTooltip", "Open an Object Mixer instance.")
172 Записывает в TabSpawnerType значение ETabSpawnerMenuType::Hidden
```

<a id="sym-176175"></a>

## FObjectMixerEditorModule::RegisterTabSpawner

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 175 · function

```
void FObjectMixerEditorModule::RegisterTabSpawner()
```

AST · строки 175–193

```
177 Объявляет — FTabSpawnerEntry& BrowserSpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner( GetTabSpawnerId(), FOnSpawnTab::CreateRaw(this, &FObjectMixerEditorModule::SpawnTab) ) .SetIcon(MenuItemIcon) .SetDisplayName(MenuItemName) .SetTooltipText(MenuItemTooltip) .SetMenuType(TabSpawnerType) ;
189 Если (!FObjectMixerEditorModule::Get().RegisterItemInMenuGroup(BrowserSpawnerEntry))
191   Вызывает BrowserSpawnerEntry.SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorCategory())
```

<a id="sym-176176"></a>

## FObjectMixerEditorModule::GetTabSpawnerId

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 195 · function

```
FName FObjectMixerEditorModule::GetTabSpawnerId()
```

AST · строки 195–198

```
197 Возвращает "ObjectMixerToolkit"
```

<a id="sym-176177"></a>

## FObjectMixerEditorModule::RegisterItemInMenuGroup

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 200 · function

```
bool FObjectMixerEditorModule::RegisterItemInMenuGroup(FWorkspaceItem & InItem)
```

AST · строки 200–210

```
202 Если (WorkspaceGroup)
204   Вызывает WorkspaceGroup->AddItem(MakeShareable(&InItem))
206   Возвращает true
209 Возвращает false
```

<a id="sym-176178"></a>

## FObjectMixerEditorModule::UnregisterTabSpawner

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 212 · function

```
void FObjectMixerEditorModule::UnregisterTabSpawner()
```

AST · строки 212–215

```
214 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(GetTabSpawnerId())
```

<a id="sym-176179"></a>

## FObjectMixerEditorModule::RegisterSettings

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 217 · function

```
void FObjectMixerEditorModule::RegisterSettings() const
```

AST · строки 217–228

```
219 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
222   Объявляет — const TSharedPtr<ISettingsSection> ProjectSettingsSectionPtr = SettingsModule->RegisterSettings( "Editor", "Plugins", "Object Mixer", LOCTEXT("ObjectMixerSettingsDisplayName", "Object Mixer"), LOCTEXT("ObjectMixerSettingsDescription", "Configure Object Mixer user settings"), GetMutableDefault<UObjectMixerEditorSettings>());
```

<a id="sym-176180"></a>

## FObjectMixerEditorModule::UnregisterSettings

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 230 · function

```
void FObjectMixerEditorModule::UnregisterSettings() const
```

AST · строки 230–236

```
232 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
234   Вызывает SettingsModule->UnregisterSettings("Editor", "Plugins", "Object Mixer")
```

<a id="sym-176181"></a>

## FObjectMixerEditorModule::SpawnTab

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 238 · function

```
TSharedRef<SDockTab> FObjectMixerEditorModule::SpawnTab(const FSpawnTabArgs & Args)
```

AST · строки 238–248

```
240 Объявляет — TSharedRef<SDockTab> NewDockTab = SAssignNew(DockTab, SDockTab) .Label(TabLabel) .TabRole(ETabRole::NomadTab) ;
245 Вызывает RegenerateListWidget()
247 Возвращает NewDockTab
```

<a id="sym-176182"></a>

## FObjectMixerEditorModule::GetWorkspaceGroup

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 250 · function

```
TSharedPtr<FWorkspaceItem> FObjectMixerEditorModule::GetWorkspaceGroup()
```

AST · строки 250–253

```
252 Возвращает WorkspaceGroup
```

<a id="sym-176183"></a>

## FObjectMixerEditorModule::GetDefaultFilterClass

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorModule.cpp, строка 255 · function

```
const TSubclassOf<UObjectMixerObjectFilter> & FObjectMixerEditorModule::GetDefaultFilterClass() const
```

Границы Ctags · строки 255–258

```
257 Возвращает DefaultFilterClass
```

<a id="sym-176184"></a>

## UObjectMixerEditorSerializedData::FindSerializationDataByFilterClassName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 16 · function

```
FObjectMixerSerializationDataPerFilter * UObjectMixerEditorSerializedData::FindSerializationDataByFilterClassName(const FName & FilterClassName)
```

AST · строки 16–28

```
18 Если (FObjectMixerSerializationDataPerFilter* Match = Algo::FindByPredicate(SerializedDataPerFilter, [FilterClassName](const FObjectMixerSerializationDataPerFilter& Comparator) { return Comparator.FilterClassName.IsEqual(FilterClassName); }))
24   Возвращает Match
27 Возвращает nullptr
```

<a id="sym-176185"></a>

## UObjectMixerEditorSerializedData::FindSerializationDataByFilterClassName::__anonbdf397b10102

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 20 · function

```
UObjectMixerEditorSerializedData::FindSerializationDataByFilterClassName::__anonbdf397b10102(const FObjectMixerSerializationDataPerFilter& Comparator)
```

Лямбда AST · строки 20–22

```
19 Захват лямбды — [FilterClassName]
21 Возвращает Comparator.FilterClassName.IsEqual(FilterClassName)
```

<a id="sym-176186"></a>

## UObjectMixerEditorSerializedData::AddObjectsToCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 30 · function

```
bool UObjectMixerEditorSerializedData::AddObjectsToCollection(const FName & FilterClassName,const FName & CollectionName,const TSet<FSoftObjectPath> & ObjectsToAdd)
```

AST · строки 30–86

```
32 Если (CollectionName == NAME_None || CollectionName.IsEqual(UObjectMixerEditorSerializedData::AllCollectionName, ENameCase::IgnoreCase) || CollectionName.ToString().TrimStartAndEnd().IsEmpty())
36   Возвращает false
39 Объявляет — FScopedTransaction AddObjectsToCollectionTransaction(LOCTEXT("AddObjectsToCollectionTransaction","Add Objects To Collection"));
41 Вызывает Modify()
43 Объявляет — FObjectMixerSerializationDataPerFilter* Data = FindSerializationDataByFilterClassName(FilterClassName);
45 Если (!Data)
47   Вызывает SerializedDataPerFilter.Add({FilterClassName})
48   Записывает в Data значение FindSerializationDataByFilterClassName(FilterClassName)
51 Если (Data)
53   Объявляет — TArray<FObjectMixerCollectionObjectData> NewObjectsData;
54   Перебор — for (const FSoftObjectPath& Object : ObjectsToAdd)
56     Вызывает NewObjectsData.Add({Object})
59   Если (FObjectMixerCollectionObjectSet* Match = Algo::FindByPredicate(Data->SerializedCollections, [CollectionName](const FObjectMixerCollectionObjectSet& Comparator) { return Comparator.CollectionName.IsEqual(CollectionName); }))
65     Вызывает NewObjectsData.SetNum(Algo::StableRemoveIf(NewObjectsData, [Match](const FObjectMixerCollectionObjectData& Other) { return Match->CollectionObjects.Contains(Other); }))
71     Вызывает Match->CollectionObjects.Append(NewObjectsData)
73   Иначе
75     Вызывает Data->SerializedCollections.Add({CollectionName, NewObjectsData})
78   Вызывает SaveConfig()
80   Вызывает OnObjectMixerCollectionMapChanged.Broadcast()
82   Возвращает true
85 Возвращает false
```

<a id="sym-176187"></a>

## UObjectMixerEditorSerializedData::AddObjectsToCollection::__anonbdf397b10202

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 61 · function

```
UObjectMixerEditorSerializedData::AddObjectsToCollection::__anonbdf397b10202(const FObjectMixerCollectionObjectSet& Comparator)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [CollectionName]
62 Возвращает Comparator.CollectionName.IsEqual(CollectionName)
```

<a id="sym-176188"></a>

## UObjectMixerEditorSerializedData::AddObjectsToCollection::__anonbdf397b10302

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 67 · function

```
UObjectMixerEditorSerializedData::AddObjectsToCollection::__anonbdf397b10302(const FObjectMixerCollectionObjectData& Other)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [Match]
68 Возвращает Match->CollectionObjects.Contains(Other)
```

<a id="sym-176189"></a>

## UObjectMixerEditorSerializedData::RemoveObjectsFromCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 88 · function

```
bool UObjectMixerEditorSerializedData::RemoveObjectsFromCollection(const FName & FilterClassName,const FName & CollectionName,const TSet<FSoftObjectPath> & ObjectsToRemove)
```

AST · строки 88–119

```
90 Если (FObjectMixerSerializationDataPerFilter* Data = FindSerializationDataByFilterClassName(FilterClassName))
92   Если (FObjectMixerCollectionObjectSet* Match = Algo::FindByPredicate(Data->SerializedCollections, [CollectionName](const FObjectMixerCollectionObjectSet& Comparator) { return Comparator.CollectionName.IsEqual(CollectionName); }))
98     Объявляет — FScopedTransaction RemoveObjectsFromCollectionTransaction( LOCTEXT("RemoveObjectsFromCollectionTransaction_Format","Remove {0}|plural(one=Object,other=Objects) From Collection"));
101     Вызывает Modify()
103     Вызывает Match->CollectionObjects.SetNum(Algo::StableRemoveIf(Match->CollectionObjects, [&ObjectsToRemove](const FObjectMixerCollectionObjectData& Comparator) { return ObjectsToRemove.Contains(Comparator.ObjectPath); }))
109     Вызывает SaveConfig()
111     Вызывает OnObjectMixerCollectionMapChanged.Broadcast()
113     Возвращает true
118 Возвращает false
```

<a id="sym-176190"></a>

## UObjectMixerEditorSerializedData::RemoveObjectsFromCollection::__anonbdf397b10402

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 94 · function

```
UObjectMixerEditorSerializedData::RemoveObjectsFromCollection::__anonbdf397b10402(const FObjectMixerCollectionObjectSet& Comparator)
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — [CollectionName]
95 Возвращает Comparator.CollectionName.IsEqual(CollectionName)
```

<a id="sym-176191"></a>

## UObjectMixerEditorSerializedData::RemoveObjectsFromCollection::__anonbdf397b10502

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 105 · function

```
UObjectMixerEditorSerializedData::RemoveObjectsFromCollection::__anonbdf397b10502(const FObjectMixerCollectionObjectData& Comparator)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [&ObjectsToRemove]
106 Возвращает ObjectsToRemove.Contains(Comparator.ObjectPath)
```

<a id="sym-176192"></a>

## UObjectMixerEditorSerializedData::RemoveCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 121 · function

```
bool UObjectMixerEditorSerializedData::RemoveCollection(const FName & FilterClassName,const FName & CollectionName)
```

AST · строки 121–143

```
123 Если (FObjectMixerSerializationDataPerFilter* Data = FindSerializationDataByFilterClassName(FilterClassName))
125   Объявляет — FScopedTransaction RemoveCollectionTransaction(LOCTEXT("RemoveCollectionTransaction","Remove Collection"));
127   Вызывает Modify()
129   Вызывает Data->SerializedCollections.SetNum(Algo::StableRemoveIf(Data->SerializedCollections, [CollectionName](const FObjectMixerCollectionObjectSet& Comparator) { return Comparator.CollectionName.IsEqual(CollectionName); }))
135   Вызывает SaveConfig()
137   Вызывает OnObjectMixerCollectionMapChanged.Broadcast()
139   Возвращает true
142 Возвращает false
```

<a id="sym-176193"></a>

## UObjectMixerEditorSerializedData::RemoveCollection::__anonbdf397b10602

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 131 · function

```
UObjectMixerEditorSerializedData::RemoveCollection::__anonbdf397b10602(const FObjectMixerCollectionObjectSet& Comparator)
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [CollectionName]
132 Возвращает Comparator.CollectionName.IsEqual(CollectionName)
```

<a id="sym-176194"></a>

## UObjectMixerEditorSerializedData::DuplicateCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 145 · function

```
bool UObjectMixerEditorSerializedData::DuplicateCollection(const FName & FilterClassName,const FName & CollectionToDuplicateName,FName & DesiredDuplicateName)
```

AST · строки 145–190

```
148 Объявляет — uint32 NumberToAppendToCollectionName = 0;
150 Объявляет — FName DuplicateName = FName(DesiredDuplicateName.ToString() + FString::FromInt(NumberToAppendToCollectionName));
152 Цикл с условием — while (DoesCollectionExist(FilterClassName, DuplicateName))
154   Операция — NumberToAppendToCollectionName++
156   Записывает в DuplicateName значение FName(DesiredDuplicateName.ToString() + FString::FromInt(NumberToAppendToCollectionName))
159 Записывает в DesiredDuplicateName значение DuplicateName
161 Если (FObjectMixerSerializationDataPerFilter* Data = FindSerializationDataByFilterClassName(FilterClassName))
163   Объявляет — FObjectMixerCollectionObjectSet MatchCopy;
164   Если (const FObjectMixerCollectionObjectSet* Match = Algo::FindByPredicate(Data->SerializedCollections, [CollectionToDuplicateName](const FObjectMixerCollectionObjectSet& Comparator) { return Comparator.CollectionName.IsEqual(CollectionToDuplicateName); }))
171     Объявляет — FScopedTransaction DuplicateCollectionTransaction(LOCTEXT("DuplicateCollectionTransaction","Duplicate Collection"));
173     Вызывает Modify()
175     Записывает в MatchCopy значение (*Match)
177     Записывает в MatchCopy.CollectionName значение DuplicateName
179     Вызывает Data->SerializedCollections.Add(MatchCopy)
181     Вызывает SaveConfig()
183     Вызывает OnObjectMixerCollectionMapChanged.Broadcast()
185     Возвращает true
189 Возвращает false
```

<a id="sym-176195"></a>

## UObjectMixerEditorSerializedData::DuplicateCollection::__anonbdf397b10702

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 166 · function

```
UObjectMixerEditorSerializedData::DuplicateCollection::__anonbdf397b10702(const FObjectMixerCollectionObjectSet& Comparator)
```

Лямбда AST · строки 166–168

```
165 Захват лямбды — [CollectionToDuplicateName]
167 Возвращает Comparator.CollectionName.IsEqual(CollectionToDuplicateName)
```

<a id="sym-176196"></a>

## UObjectMixerEditorSerializedData::ReorderCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 192 · function

```
bool UObjectMixerEditorSerializedData::ReorderCollection(const FName & FilterClassName,const FName & CollectionToMoveName,const FName & CollectionInsertBeforeName)
```

AST · строки 192–241

```
195 Если (FObjectMixerSerializationDataPerFilter* Data = FindSerializationDataByFilterClassName(FilterClassName))
197   Объявляет — FObjectMixerCollectionObjectSet MatchCopy;
198   Объявляет — bool bFoundMatch = false;
199   Если (const FObjectMixerCollectionObjectSet* Match = Algo::FindByPredicate(Data->SerializedCollections, [CollectionToMoveName](const FObjectMixerCollectionObjectSet& Comparator) { return Comparator.CollectionName.IsEqual(CollectionToMoveName); }))
205     Записывает в MatchCopy значение (*Match)
206     Записывает в bFoundMatch значение true
209   Если (bFoundMatch)
211     Объявляет — FScopedTransaction ReorderCollectionTransaction(LOCTEXT("ReorderCollectionTransaction","Reorder Collection"));
213     Вызывает Modify()
215     Вызывает RemoveCollection(FilterClassName, CollectionToMoveName)
217     Если (CollectionInsertBeforeName == UObjectMixerEditorSerializedData::AllCollectionName)
219       Вызывает Data->SerializedCollections.Add(MatchCopy)
221     Иначе
223       Объявляет — const int32 IndexOfCollectionInsertBefore = Algo::IndexOfByPredicate(Data->SerializedCollections, [CollectionInsertBeforeName](const FObjectMixerCollectionObjectSet& Comparator) { return Comparator.CollectionName.IsEqual(CollectionInsertBeforeName); });
229       Вызывает Data->SerializedCollections.Insert(MatchCopy, IndexOfCollectionInsertBefore)
232     Вызывает SaveConfig()
234     Вызывает OnObjectMixerCollectionMapChanged.Broadcast()
236     Возвращает true
240 Возвращает false
```

<a id="sym-176197"></a>

## UObjectMixerEditorSerializedData::ReorderCollection::__anonbdf397b10802

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 201 · function

```
UObjectMixerEditorSerializedData::ReorderCollection::__anonbdf397b10802(const FObjectMixerCollectionObjectSet& Comparator)
```

Лямбда AST · строки 201–203

```
200 Захват лямбды — [CollectionToMoveName]
202 Возвращает Comparator.CollectionName.IsEqual(CollectionToMoveName)
```

<a id="sym-176198"></a>

## UObjectMixerEditorSerializedData::ReorderCollection::__anonbdf397b10902

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 225 · function

```
UObjectMixerEditorSerializedData::ReorderCollection::__anonbdf397b10902(const FObjectMixerCollectionObjectSet& Comparator)
```

Лямбда AST · строки 225–227

```
224 Захват лямбды — [CollectionInsertBeforeName]
226 Возвращает Comparator.CollectionName.IsEqual(CollectionInsertBeforeName)
```

<a id="sym-176199"></a>

## UObjectMixerEditorSerializedData::RenameCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 243 · function

```
bool UObjectMixerEditorSerializedData::RenameCollection(const FName & FilterClassName,const FName CollectionNameToRename,const FName NewCollectionName)
```

AST · строки 243–279

```
246 Если (NewCollectionName == NAME_None || NewCollectionName.IsEqual(UObjectMixerEditorSerializedData::AllCollectionName, ENameCase::IgnoreCase) || NewCollectionName.ToString().TrimStartAndEnd().IsEmpty() || DoesCollectionExist(FilterClassName, NewCollectionName))
251   Возвращает false
254 Если (FObjectMixerSerializationDataPerFilter* Data = FindSerializationDataByFilterClassName(FilterClassName))
256   Если (FObjectMixerCollectionObjectSet* Match = Algo::FindByPredicate(Data->SerializedCollections, [CollectionNameToRename](const FObjectMixerCollectionObjectSet& Comparator) { return Comparator.CollectionName.IsEqual(CollectionNameToRename); }))
262     Объявляет — FScopedTransaction RenameCollectionTransaction(LOCTEXT("RenameCollectionTransaction","Rename Collection"));
264     Вызывает Modify()
266     Записывает в Match->CollectionName значение NewCollectionName
268     Вызывает SaveConfig()
270     Вызывает OnObjectMixerCollectionRenamed.Broadcast(CollectionNameToRename, NewCollectionName)
272     Вызывает OnObjectMixerCollectionMapChanged.Broadcast()
274     Возвращает true
278 Возвращает false
```

<a id="sym-176200"></a>

## UObjectMixerEditorSerializedData::RenameCollection::__anonbdf397b10a02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 258 · function

```
UObjectMixerEditorSerializedData::RenameCollection::__anonbdf397b10a02(const FObjectMixerCollectionObjectSet& Comparator)
```

Лямбда AST · строки 258–260

```
257 Захват лямбды — [CollectionNameToRename]
259 Возвращает Comparator.CollectionName.IsEqual(CollectionNameToRename)
```

<a id="sym-176201"></a>

## UObjectMixerEditorSerializedData::DoesCollectionExist

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 281 · function

```
bool UObjectMixerEditorSerializedData::DoesCollectionExist(const FName & FilterClassName,const FName & CollectionName)
```

AST · строки 281–293

```
283 Если (FObjectMixerSerializationDataPerFilter* Data = FindSerializationDataByFilterClassName(FilterClassName))
285   Возвращает Algo::FindByPredicate(Data->SerializedCollections, [CollectionName](const FObjectMixerCollectionObjectSet& Comparator) { return Comparator.CollectionName.IsEqual(CollectionName); }) != nullptr
292 Возвращает false
```

<a id="sym-176202"></a>

## UObjectMixerEditorSerializedData::DoesCollectionExist::__anonbdf397b10b02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 287 · function

```
UObjectMixerEditorSerializedData::DoesCollectionExist::__anonbdf397b10b02(const FObjectMixerCollectionObjectSet& Comparator)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [CollectionName]
288 Возвращает Comparator.CollectionName.IsEqual(CollectionName)
```

<a id="sym-176203"></a>

## UObjectMixerEditorSerializedData::IsObjectInCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 295 · function

```
bool UObjectMixerEditorSerializedData::IsObjectInCollection(const FName & FilterClassName,const FName & CollectionName,const FSoftObjectPath & InObject)
```

AST · строки 295–314

```
297 Если (FObjectMixerSerializationDataPerFilter* Data = FindSerializationDataByFilterClassName(FilterClassName))
299   Если (const FObjectMixerCollectionObjectSet* Match = Algo::FindByPredicate(Data->SerializedCollections, [CollectionName](const FObjectMixerCollectionObjectSet& Comparator) { return Comparator.CollectionName.IsEqual(CollectionName); }))
305     Возвращает Algo::FindByPredicate(Match->CollectionObjects, [InObject](const FObjectMixerCollectionObjectData& Comparator) { return Comparator.ObjectPath == InObject; }) != nullptr
313 Возвращает false
```

<a id="sym-176204"></a>

## UObjectMixerEditorSerializedData::IsObjectInCollection::__anonbdf397b10c02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 301 · function

```
UObjectMixerEditorSerializedData::IsObjectInCollection::__anonbdf397b10c02(const FObjectMixerCollectionObjectSet& Comparator)
```

Лямбда AST · строки 301–303

```
300 Захват лямбды — [CollectionName]
302 Возвращает Comparator.CollectionName.IsEqual(CollectionName)
```

<a id="sym-176205"></a>

## UObjectMixerEditorSerializedData::IsObjectInCollection::__anonbdf397b10d02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 307 · function

```
UObjectMixerEditorSerializedData::IsObjectInCollection::__anonbdf397b10d02(const FObjectMixerCollectionObjectData& Comparator)
```

Лямбда AST · строки 307–309

```
306 Захват лямбды — [InObject]
308 Возвращает Comparator.ObjectPath == InObject
```

<a id="sym-176206"></a>

## UObjectMixerEditorSerializedData::GetCollectionsForObject

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 316 · function

```
TSet<FName> UObjectMixerEditorSerializedData::GetCollectionsForObject(const FName & FilterClassName,const FSoftObjectPath & InObject)
```

AST · строки 316–334

```
318 Если (FObjectMixerSerializationDataPerFilter* Data = FindSerializationDataByFilterClassName(FilterClassName))
320   Объявляет — TSet<FName> CollectionsWithObject;
322   Перебор — for (const FObjectMixerCollectionObjectSet& CollectionObjectSet : Data->SerializedCollections)
324     Если (IsObjectInCollection(FilterClassName, CollectionObjectSet.CollectionName, InObject))
326       Вызывает CollectionsWithObject.Add(CollectionObjectSet.CollectionName)
330   Возвращает CollectionsWithObject
333 Возвращает {}
```

<a id="sym-176207"></a>

## UObjectMixerEditorSerializedData::GetAllCollectionNames

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 336 · function

```
TArray<FName> UObjectMixerEditorSerializedData::GetAllCollectionNames(const FName & FilterClassName)
```

AST · строки 336–351

```
338 Если (FObjectMixerSerializationDataPerFilter* Data = FindSerializationDataByFilterClassName(FilterClassName))
340   Объявляет — TArray<FName> Collections;
342   Перебор — for (const FObjectMixerCollectionObjectSet& CollectionObjectSet : Data->SerializedCollections)
344     Вызывает Collections.Add(CollectionObjectSet.CollectionName)
347   Возвращает Collections
350 Возвращает {}
```

<a id="sym-176208"></a>

## UObjectMixerEditorSerializedData::SetShouldShowColumn

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 353 · function

```
void UObjectMixerEditorSerializedData::SetShouldShowColumn(const FName & FilterClassName,const FName & ColumnName,const bool bNewShouldShowColumn)
```

AST · строки 353–381

```
356 Объявляет — FObjectMixerSerializationDataPerFilter* Data = FindSerializationDataByFilterClassName(FilterClassName);
358 Если (!Data)
360   Вызывает SerializedDataPerFilter.Add({FilterClassName})
361   Записывает в Data значение FindSerializationDataByFilterClassName(FilterClassName)
364 Если (Data)
366   Если (FObjectMixerColumnData* Match = Algo::FindByPredicate(Data->SerializedColumnData, [ColumnName](const FObjectMixerColumnData& Comparator) { return Comparator.ColumnName.IsEqual(ColumnName); }))
372     Записывает в (*Match).bShouldBeEnabled значение bNewShouldShowColumn
374   Иначе
376     Вызывает Data->SerializedColumnData.Add({ColumnName, bNewShouldShowColumn})
379   Вызывает SaveConfig()
```

<a id="sym-176209"></a>

## UObjectMixerEditorSerializedData::SetShouldShowColumn::__anonbdf397b10e02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 368 · function

```
UObjectMixerEditorSerializedData::SetShouldShowColumn::__anonbdf397b10e02(const FObjectMixerColumnData& Comparator)
```

Лямбда AST · строки 368–370

```
367 Захват лямбды — [ColumnName]
369 Возвращает Comparator.ColumnName.IsEqual(ColumnName)
```

<a id="sym-176210"></a>

## UObjectMixerEditorSerializedData::IsColumnDataSerialized

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 383 · function

```
bool UObjectMixerEditorSerializedData::IsColumnDataSerialized(const FName & FilterClassName,const FName & ColumnName)
```

AST · строки 383–395

```
385 Если (FObjectMixerSerializationDataPerFilter* Data = FindSerializationDataByFilterClassName(FilterClassName))
387   Возвращает Algo::FindByPredicate(Data->SerializedColumnData, [ColumnName](const FObjectMixerColumnData& Comparator) { return Comparator.ColumnName.IsEqual(ColumnName); }) != nullptr
394 Возвращает false
```

<a id="sym-176211"></a>

## UObjectMixerEditorSerializedData::IsColumnDataSerialized::__anonbdf397b10f02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 389 · function

```
UObjectMixerEditorSerializedData::IsColumnDataSerialized::__anonbdf397b10f02(const FObjectMixerColumnData& Comparator)
```

Лямбда AST · строки 389–391

```
388 Захват лямбды — [ColumnName]
390 Возвращает Comparator.ColumnName.IsEqual(ColumnName)
```

<a id="sym-176212"></a>

## UObjectMixerEditorSerializedData::ShouldShowColumn

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 397 · function

```
bool UObjectMixerEditorSerializedData::ShouldShowColumn(const FName & FilterClassName,const FName & ColumnName)
```

AST · строки 397–412

```
399 Если (FObjectMixerSerializationDataPerFilter* Data = FindSerializationDataByFilterClassName(FilterClassName))
401   Если (const FObjectMixerColumnData* Match = Algo::FindByPredicate(Data->SerializedColumnData, [ColumnName](const FObjectMixerColumnData& Comparator) { return Comparator.ColumnName.IsEqual(ColumnName); }))
407     Возвращает (*Match).bShouldBeEnabled
411 Возвращает false
```

<a id="sym-176213"></a>

## UObjectMixerEditorSerializedData::ShouldShowColumn::__anonbdf397b11002

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorSerializedData.cpp, строка 403 · function

```
UObjectMixerEditorSerializedData::ShouldShowColumn::__anonbdf397b11002(const FObjectMixerColumnData& Comparator)
```

Лямбда AST · строки 403–405

```
402 Захват лямбды — [ColumnName]
404 Возвращает Comparator.ColumnName.IsEqual(ColumnName)
```

<a id="sym-176214"></a>

## FObjectMixerEditorStyle::Initialize

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorStyle.cpp, строка 14 · function

```
void FObjectMixerEditorStyle::Initialize()
```

AST · строки 14–21

```
16 Если (!StyleInstance.IsValid())
18   Записывает в StyleInstance значение Create()
19   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-176215"></a>

## FObjectMixerEditorStyle::Shutdown

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorStyle.cpp, строка 23 · function

```
void FObjectMixerEditorStyle::Shutdown()
```

AST · строки 23–28

```
25 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
26 Вызывает ensure(StyleInstance.IsUnique())
27 Вызывает StyleInstance.Reset()
```

<a id="sym-176216"></a>

## FObjectMixerEditorStyle::ReloadTextures

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorStyle.cpp, строка 30 · function

```
void FObjectMixerEditorStyle::ReloadTextures()
```

AST · строки 30–33

```
32 Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-176217"></a>

## FObjectMixerEditorStyle::Get

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorStyle.cpp, строка 35 · function

```
const ISlateStyle & FObjectMixerEditorStyle::Get()
```

Границы Ctags · строки 35–38

```
37 Возвращает *StyleInstance
```

<a id="sym-176218"></a>

## FObjectMixerEditorStyle::GetStyleSetName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorStyle.cpp, строка 40 · function

```
const FName & FObjectMixerEditorStyle::GetStyleSetName() const
```

Границы Ctags · строки 40–44

```
42 Объявляет — static FName StyleName(TEXT("ObjectMixerEditor"));
43 Возвращает StyleName
```

<a id="sym-176219"></a>

## FObjectMixerEditorStyle::GetBrush

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorStyle.cpp, строка 46 · function

```
const FSlateBrush * FObjectMixerEditorStyle::GetBrush(const FName PropertyName,const ANSICHAR * Specifier,const ISlateStyle * RequestingStyle) const
```

Возвращает результат StyleInstance->GetBrush с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает StyleInstance->GetBrush(PropertyName, Specifier)
```

<a id="sym-176220"></a>

## FObjectMixerEditorStyle::GetExternalPluginContent

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorStyle.cpp, строка 64 · function

```
FString FObjectMixerEditorStyle::GetExternalPluginContent(const FString & PluginName,const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 64–68

```
66 Объявляет — FString ContentDir = IPluginManager::Get().FindPlugin(PluginName)->GetBaseDir() / RelativePath + Extension;
67 Возвращает ContentDir
```

<a id="sym-176221"></a>

## FObjectMixerEditorStyle::Create

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerEditorStyle.cpp, строка 70 · function

```
TSharedRef<FSlateStyleSet> FObjectMixerEditorStyle::Create()
```

AST · строки 70–90

```
72 Объявляет — TSharedRef<FSlateStyleSet> Style = MakeShared<FSlateStyleSet>("ObjectMixerEditor");
74 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("ObjectMixer"));
75 Если (ensure(Plugin.IsValid()))
77   Вызывает Style->SetContentRoot(FPaths::Combine(Plugin->GetBaseDir(), TEXT("Resources")))
80 Вызывает Style->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
83 Вызывает Style->Set("ObjectMixer.ToolbarButton", new IMAGE_BRUSH_SVG("Icons/ObjectMixer", Icon40x40))
84 Вызывает Style->Set("ObjectMixer.ToolbarButton.Small", new IMAGE_BRUSH_SVG("Icons/ObjectMixer", Icon20x20))
86 Вызывает Style->Set("ObjectMixer.Solo", new IMAGE_BRUSH_SVG("Icons/Solo", Icon16x16))
87 Вызывает Style->Set("ObjectMixer.SoloHoverOff", new IMAGE_BRUSH_SVG("Icons/DashSmall", Icon16x16))
89 Возвращает Style
```

<a id="sym-176222"></a>

## UObjectMixerBlueprintFilterFactory::UObjectMixerBlueprintFilterFactory

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerFilterFactory.cpp, строка 16 · function

```
UObjectMixerBlueprintFilterFactory::UObjectMixerBlueprintFilterFactory()
```

AST · строки 16–23

```
18 Записывает в SupportedClass значение UBlueprint::StaticClass()
19 Записывает в ParentClass значение UObjectMixerBlueprintObjectFilter::StaticClass()
21 Записывает в bCreateNew значение true
22 Записывает в bEditAfterNew значение true
```

<a id="sym-176223"></a>

## UObjectMixerBlueprintFilterFactory::GetDisplayName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerFilterFactory.cpp, строка 25 · function

```
FText UObjectMixerBlueprintFilterFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "Object Mixer Filter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("DisplayName", "Object Mixer Filter")
```

<a id="sym-176224"></a>

## UObjectMixerBlueprintFilterFactory::FactoryCreateNew

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerFilterFactory.cpp, строка 30 · function

```
UObject * UObjectMixerBlueprintFilterFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 30–39

```
32 Объявляет — UBlueprint* FilterBlueprint = nullptr;
33 Если (ensure(SupportedClass == Class))
35   Вызывает ensure(0 != (RF_Public & Flags))
36   Записывает в FilterBlueprint значение FKismetEditorUtilities::CreateBlueprint(ParentClass, InParent, Name, BPTYPE_Normal, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass(), NAME_None)
38 Возвращает FilterBlueprint
```

<a id="sym-176225"></a>

## UObjectMixerBlueprintFilterFactory::GetDefaultNewAssetName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerFilterFactory.cpp, строка 41 · function

```
FString UObjectMixerBlueprintFilterFactory::GetDefaultNewAssetName() const
```

AST · строки 41–44

```
43 Возвращает "NewObjectMixerFilter"
```

<a id="sym-176226"></a>

## UObjectMixerBlueprintFilterFactory::GetMenuCategories

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerFilterFactory.cpp, строка 46 · function

```
uint32 UObjectMixerBlueprintFilterFactory::GetMenuCategories() const
```

AST · строки 46–49

```
48 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-176227"></a>

## UObjectMixerBlueprintFilterFactory::GetToolTip

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerFilterFactory.cpp, строка 51 · function

```
FText UObjectMixerBlueprintFilterFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "ObjectMixerFilterFactoryTooltip", "Creates a new Object Mixer Filter that can be used to define rules that govern what objects, columns and properties appear in Object Mixer.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает LOCTEXT("ObjectMixerFilterFactoryTooltip", "Creates a new Object Mixer Filter that can be used to define rules that govern what objects, columns and properties appear in Object Mixer.")
```

<a id="sym-176228"></a>

## UObjectMixerBlueprintFilterFactory::GetToolTipDocumentationExcerpt

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerFilterFactory.cpp, строка 56 · function

```
FString UObjectMixerBlueprintFilterFactory::GetToolTipDocumentationExcerpt() const
```

Возвращает результат TEXT с аргументами "UObjectMixerBlueprintFilter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает TEXT("UObjectMixerBlueprintFilter")
```

<a id="sym-176229"></a>

## UObjectMixerBlueprintFilterFactory::GetAssetMenuPathsForCategory

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/ObjectMixerFilterFactory.cpp, строка 61 · function

```
TArray<FAssetCategoryPath> UObjectMixerBlueprintFilterFactory::GetAssetMenuPathsForCategory(FName InCategory) const
```

AST · строки 61–68

```
63 Если (ParentClass)
65   Возвращает GetAssetMenuPaths(ParentClass, InCategory)
67 Возвращает Super::GetAssetMenuPathsForCategory(InCategory)
```

<a id="sym-176230"></a>

## FLevelEditorObjectMixerSelectionInterface::FLevelEditorObjectMixerSelectionInterface

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/SelectionInterface/LevelEditorObjectMixerSelectionInterface.cpp, строка 9 · function

```
FLevelEditorObjectMixerSelectionInterface::FLevelEditorObjectMixerSelectionInterface()
```

AST · строки 9–13

```
11 Вызывает USelection::SelectionChangedEvent.AddRaw(this, &FLevelEditorObjectMixerSelectionInterface::OnLevelSelectionChanged)
12 Вызывает USelection::SelectObjectEvent.AddRaw(this, &FLevelEditorObjectMixerSelectionInterface::OnLevelSelectionChanged)
```

<a id="sym-176231"></a>

## FLevelEditorObjectMixerSelectionInterface::~FLevelEditorObjectMixerSelectionInterface

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/SelectionInterface/LevelEditorObjectMixerSelectionInterface.cpp, строка 15 · function

```
FLevelEditorObjectMixerSelectionInterface::~FLevelEditorObjectMixerSelectionInterface()
```

AST · строки 15–19

```
17 Вызывает USelection::SelectionChangedEvent.RemoveAll(this)
18 Вызывает USelection::SelectObjectEvent.RemoveAll(this)
```

<a id="sym-176232"></a>

## FLevelEditorObjectMixerSelectionInterface::SelectActors

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/SelectionInterface/LevelEditorObjectMixerSelectionInterface.cpp, строка 21 · function

```
void FLevelEditorObjectMixerSelectionInterface::SelectActors(const TArray<AActor * > & InSelectedActors,bool bShouldSelect,bool bSelectEvenIfHidden)
```

AST · строки 21–44

```
23 Вызывает GEditor->GetSelectedActors()->Modify()
26 Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
28 Если (bShouldSelect)
31   Вызывает GEditor->GetSelectedActors()->DeselectAll()
34 Перебор — for (AActor* Actor : InSelectedActors)
36   Объявляет — constexpr bool bNotifyAfterSelect = false;
37   Вызывает GEditor->SelectActor(Actor, bShouldSelect, bNotifyAfterSelect, bSelectEvenIfHidden)
41 Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation(/*bNotify*/false)
43 Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-176233"></a>

## FLevelEditorObjectMixerSelectionInterface::SelectComponents

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/SelectionInterface/LevelEditorObjectMixerSelectionInterface.cpp, строка 46 · function

```
void FLevelEditorObjectMixerSelectionInterface::SelectComponents(const TArray<UActorComponent * > & InSelectedComponents,bool bShouldSelect,bool bSelectEvenIfHidden)
```

AST · строки 46–69

```
48 Вызывает GEditor->GetSelectedComponents()->Modify()
51 Вызывает GEditor->GetSelectedComponents()->BeginBatchSelectOperation()
53 Если (bShouldSelect)
56   Вызывает GEditor->GetSelectedComponents()->DeselectAll()
59 Перебор — for (UActorComponent* Component : InSelectedComponents)
61   Объявляет — constexpr bool bNotifyAfterSelect = false;
62   Вызывает GEditor->SelectComponent(Component, bShouldSelect, bNotifyAfterSelect, bSelectEvenIfHidden)
66 Вызывает GEditor->GetSelectedComponents()->EndBatchSelectOperation(/*bNotify*/false)
68 Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-176234"></a>

## FLevelEditorObjectMixerSelectionInterface::GetSelectedActors

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/SelectionInterface/LevelEditorObjectMixerSelectionInterface.cpp, строка 71 · function

```
TArray<AActor * > FLevelEditorObjectMixerSelectionInterface::GetSelectedActors() const
```

AST · строки 71–76

```
73 Объявляет — TArray<AActor*> OutActors;
74 Вызывает GEditor->GetSelectedActors()->GetSelectedObjects<AActor>(OutActors)
75 Возвращает MoveTemp(OutActors)
```

<a id="sym-176235"></a>

## FLevelEditorObjectMixerSelectionInterface::GetSelectedComponents

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/SelectionInterface/LevelEditorObjectMixerSelectionInterface.cpp, строка 78 · function

```
TArray<UActorComponent * > FLevelEditorObjectMixerSelectionInterface::GetSelectedComponents() const
```

AST · строки 78–83

```
80 Объявляет — TArray<UActorComponent*> OutComponents;
81 Вызывает GEditor->GetSelectedComponents()->GetSelectedObjects<UActorComponent>(OutComponents)
82 Возвращает MoveTemp(OutComponents)
```

<a id="sym-176236"></a>

## FLevelEditorObjectMixerSelectionInterface::OnLevelSelectionChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/SelectionInterface/LevelEditorObjectMixerSelectionInterface.cpp, строка 85 · function

```
void FLevelEditorObjectMixerSelectionInterface::OnLevelSelectionChanged(UObject * Obj)
```

Передаёт управление SelectionChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает SelectionChanged.Broadcast()
```

<a id="sym-176237"></a>

## FObjectMixerOutlinerHierarchy::Create

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 42 · function

```
TUniquePtr<FObjectMixerOutlinerHierarchy> FObjectMixerOutlinerHierarchy::Create(ISceneOutlinerMode * Mode,const TWeakObjectPtr<UWorld> & World)
```

AST · строки 42–83

```
44 Объявляет — FObjectMixerOutlinerHierarchy* Hierarchy = new FObjectMixerOutlinerHierarchy(Mode, World);
46 Вызывает GEngine->OnLevelActorAdded().AddRaw(Hierarchy, &FObjectMixerOutlinerHierarchy::OnLevelActorAdded)
47 Вызывает GEngine->OnLevelActorDeleted().AddRaw(Hierarchy, &FObjectMixerOutlinerHierarchy::OnLevelActorDeleted)
48 Вызывает GEngine->OnLevelActorDetached().AddRaw(Hierarchy, &FObjectMixerOutlinerHierarchy::OnLevelActorDetached)
49 Вызывает GEngine->OnLevelActorAttached().AddRaw(Hierarchy, &FObjectMixerOutlinerHierarchy::OnLevelActorAttached)
50 Вызывает GEngine->OnLevelActorFolderChanged().AddRaw(Hierarchy, &FObjectMixerOutlinerHierarchy::OnLevelActorFolderChanged)
51 Вызывает GEngine->OnLevelActorListChanged().AddRaw(Hierarchy, &FObjectMixerOutlinerHierarchy::OnLevelActorListChanged)
52 Вызывает GEngine->OnActorFolderAdded().AddRaw(Hierarchy, &FObjectMixerOutlinerHierarchy::OnActorFolderAdded)
53 Вызывает GEngine->OnActorFoldersUpdatedEvent().AddRaw(Hierarchy, &FObjectMixerOutlinerHierarchy::OnActorFoldersUpdatedEvent)
55 Вызывает IWorldPartitionEditorModule::Get().OnWorldPartitionCreated().AddRaw(Hierarchy, &FObjectMixerOutlinerHierarchy::OnWorldPartitionCreated)
57 Если (World.IsValid())
59   Если (World->PersistentLevel)
61     Вызывает World->PersistentLevel->OnLoadedActorAddedToLevelEvent.AddRaw(Hierarchy, &FObjectMixerOutlinerHierarchy::OnLoadedActorAdded)
62     Вызывает World->PersistentLevel->OnLoadedActorRemovedFromLevelEvent.AddRaw(Hierarchy, &FObjectMixerOutlinerHierarchy::OnLoadedActorRemoved)
65   Вызывает World->OnWorldPartitionInitialized().AddRaw(Hierarchy, &FObjectMixerOutlinerHierarchy::OnWorldPartitionInitialized)
66   Вызывает World->OnWorldPartitionUninitialized().AddRaw(Hierarchy, &FObjectMixerOutlinerHierarchy::OnWorldPartitionUninitialized)
68   Если (UWorldPartition* WorldPartition = World->GetWorldPartition())
70     Вызывает WorldPartition->OnActorDescInstanceRemovedEvent.AddRaw(Hierarchy, &FObjectMixerOutlinerHierarchy::OnActorDescInstanceRemoved)
74 Вызывает FWorldDelegates::LevelAddedToWorld.AddRaw(Hierarchy, &FObjectMixerOutlinerHierarchy::OnLevelAdded)
75 Вызывает FWorldDelegates::LevelRemovedFromWorld.AddRaw(Hierarchy, &FObjectMixerOutlinerHierarchy::OnLevelRemoved)
77 Объявляет — FActorFolders& Folders = FActorFolders::Get();
78 Вызывает Folders.OnFolderCreated.AddRaw(Hierarchy, &FObjectMixerOutlinerHierarchy::OnBroadcastFolderCreate)
79 Вызывает Folders.OnFolderMoved.AddRaw(Hierarchy, &FObjectMixerOutlinerHierarchy::OnBroadcastFolderMove)
80 Вызывает Folders.OnFolderDeleted.AddRaw(Hierarchy, &FObjectMixerOutlinerHierarchy::OnBroadcastFolderDelete)
82 Возвращает TUniquePtr<FObjectMixerOutlinerHierarchy>(Hierarchy)
```

<a id="sym-176238"></a>

## FObjectMixerOutlinerHierarchy::GetCastedMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 85 · function

```
FObjectMixerOutlinerMode * FObjectMixerOutlinerHierarchy::GetCastedMode() const
```

AST · строки 85–88

```
87 Возвращает StaticCast<FObjectMixerOutlinerMode*>(Mode)
```

<a id="sym-176239"></a>

## FObjectMixerOutlinerHierarchy::GetObjectFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 90 · function

```
const UObjectMixerObjectFilter * FObjectMixerOutlinerHierarchy::GetObjectFilter() const
```

AST · строки 90–98

```
92 Если (const TSharedPtr<FObjectMixerEditorList> ListModel = GetCastedMode()->GetListModelPtr().Pin())
94   Возвращает ListModel->GetMainObjectFilterInstance()
97 Возвращает nullptr
```

<a id="sym-176240"></a>

## FObjectMixerOutlinerHierarchy::FObjectMixerOutlinerHierarchy

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 100 · function

```
FObjectMixerOutlinerHierarchy::FObjectMixerOutlinerHierarchy(ISceneOutlinerMode * Mode,const TWeakObjectPtr<UWorld> & World)
```

AST · строки 100–104

```
101 Инициализирует — : ISceneOutlinerHierarchy(Mode) , RepresentingWorld(World)
103 Пустое тело функции.
```

<a id="sym-176241"></a>

## FObjectMixerOutlinerHierarchy::~FObjectMixerOutlinerHierarchy

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 106 · function

```
FObjectMixerOutlinerHierarchy::~FObjectMixerOutlinerHierarchy()
```

AST · строки 106–145

```
108 Если (GEngine)
110   Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
111   Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
112   Вызывает GEngine->OnLevelActorDetached().RemoveAll(this)
113   Вызывает GEngine->OnLevelActorAttached().RemoveAll(this)
114   Вызывает GEngine->OnLevelActorFolderChanged().RemoveAll(this)
115   Вызывает GEngine->OnLevelActorListChanged().RemoveAll(this)
116   Вызывает GEngine->OnActorFolderAdded().RemoveAll(this)
117   Вызывает GEngine->OnActorFoldersUpdatedEvent().RemoveAll(this)
120 Если (RepresentingWorld.IsValid())
122   Если (RepresentingWorld->PersistentLevel)
124     Вызывает RepresentingWorld->PersistentLevel->OnLoadedActorAddedToLevelEvent.RemoveAll(this)
125     Вызывает RepresentingWorld->PersistentLevel->OnLoadedActorRemovedFromLevelEvent.RemoveAll(this)
128   Вызывает RepresentingWorld->OnWorldPartitionInitialized().RemoveAll(this)
129   Вызывает RepresentingWorld->OnWorldPartitionUninitialized().RemoveAll(this)
131   Если (UWorldPartition* WorldPartition = RepresentingWorld->GetWorldPartition())
133     Вызывает WorldPartition->OnActorDescInstanceRemovedEvent.RemoveAll(this)
137 Вызывает FWorldDelegates::LevelAddedToWorld.RemoveAll(this)
138 Вызывает FWorldDelegates::LevelRemovedFromWorld.RemoveAll(this)
141 Объявляет — auto& Folders = FActorFolders::Get();
142 Вызывает Folders.OnFolderCreated.RemoveAll(this)
143 Вызывает Folders.OnFolderMoved.RemoveAll(this)
144 Вызывает Folders.OnFolderDeleted.RemoveAll(this)
```

<a id="sym-176242"></a>

## FObjectMixerOutlinerHierarchy::FindOrCreateParentItem

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 147 · function

```
FSceneOutlinerTreeItemPtr FObjectMixerOutlinerHierarchy::FindOrCreateParentItem(const ISceneOutlinerTreeItem & Item,const TMap<FSceneOutlinerTreeItemID,FSceneOutlinerTreeItemPtr> & Items,bool bCreate)
```

AST · строки 147–533

```
150 Если (Item.IsA<FWorldTreeItem>())
152   Возвращает nullptr
154 Иначе
154   Если (const FActorTreeItem* ActorTreeItem = Item.CastTo<FActorTreeItem>())
157     Если (const FObjectMixerEditorListRowActor* ObjectMixerActorItem = Item.CastTo<FObjectMixerEditorListRowActor>())
159       Если (AActor* ParentActor = ObjectMixerActorItem->OverrideParent.Get())
163         Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(ParentActor))
165           Возвращает *ParentItem
170     Если (AActor* Actor = ActorTreeItem->Actor.Get())
173       Если (AActor* ParentActor = Actor->GetSceneOutlinerParent())
175         Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(ParentActor))
177           Возвращает *ParentItem
180         Иначе
180           Если (ParentActor->IsListedInSceneOutliner())
182             Если (bCreate)
184               Если (FSceneOutlinerTreeItemPtr ActorItem = Mode->CreateItemFor<FObjectMixerEditorListRowActor>( FObjectMixerEditorListRowActor(ParentActor, GetCastedMode()->GetSceneOutliner()), true))
188                 Возвращает ActorItem
191             Возвращает nullptr
196       Объявляет — FFolder Folder = Actor->GetFolder();
197       Если (Mode->ShouldShowFolders() && !Folder.IsNone())
199         Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(Folder))
201           Возвращает *ParentItem
203         Иначе
205           Возвращает bCreate ? Mode->CreateItemFor<FObjectMixerEditorListRowFolder>(FObjectMixerEditorListRowFolder(Folder, GetCastedMode()->GetSceneOutliner(), ActorTreeItem->Actor->GetWorld()), true) : nullptr
210       Если (ILevelInstanceInterface* OwningLevelInstance = Cast<ILevelInstanceInterface>(Folder.GetRootObjectPtr()))
212         Объявляет — const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Actor);
213         Объявляет — const bool bIsAnEditingLevelInstance = LevelInstance ? LevelInstance->IsEditing() : false;
215         Если (bShowingLevelInstances || (OwningLevelInstance->IsEditing() || bIsAnEditingLevelInstance))
217           Объявляет — AActor* OwningActor = CastChecked<AActor>(OwningLevelInstance);
218           Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(OwningActor))
220             Возвращает *ParentItem
222           Иначе
224             Если (bCreate)
226               Если (FSceneOutlinerTreeItemPtr ActorItem = Mode->CreateItemFor<FObjectMixerEditorListRowActor>( FObjectMixerEditorListRowActor(OwningActor, GetCastedMode()->GetSceneOutliner()), true))
230                 Возвращает ActorItem
233             Возвращает nullptr
239       Объявляет — ULevel* OwningLevel = Cast<ULevel>(Folder.GetRootObjectPtr());
241       Если (FActorMode::IsActorLevelDisplayable(OwningLevel))
243         Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(OwningLevel))
245           Возвращает *ParentItem
247         Иначе
249           Возвращает bCreate ? Mode->CreateItemFor<FLevelTreeItem>(OwningLevel, true) : nullptr
254   Иначе
254     Если (const FActorFolderTreeItem* FolderItem = Item.CastTo<FActorFolderTreeItem>())
257       Вызывает check(Mode->ShouldShowFolders())
259       Объявляет — const FFolder ParentPath = FolderItem->GetFolder().GetParent();
262       Если (!ParentPath.IsNone())
264         Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(ParentPath))
266           Возвращает *ParentItem
268         Иначе
270           Возвращает bCreate ? Mode->CreateItemFor<FObjectMixerEditorListRowFolder>(FObjectMixerEditorListRowFolder(ParentPath, GetCastedMode()->GetSceneOutliner(), FolderItem->World.Get()), true) : nullptr
274       Иначе
274         Если (ILevelInstanceInterface* OwningLevelInstance = Cast<ILevelInstanceInterface>(ParentPath.GetRootObjectPtr()))
276           Если (bShowingLevelInstances || OwningLevelInstance->IsEditing())
278             Объявляет — AActor* OwningActor = CastChecked<AActor>(OwningLevelInstance);
279             Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(OwningActor))
281               Возвращает *ParentItem
283             Иначе
285               Если (bCreate)
287                 Если (FSceneOutlinerTreeItemPtr ActorItem = Mode->CreateItemFor<FObjectMixerEditorListRowActor>( FObjectMixerEditorListRowActor(OwningActor, GetCastedMode()->GetSceneOutliner()), true))
291                   Возвращает ActorItem
294               Возвращает nullptr
299         Иначе
299           Если (ULevel* OwningLevel = Cast<ULevel>(ParentPath.GetRootObjectPtr()))
301             Если (FActorMode::IsActorLevelDisplayable(OwningLevel))
303               Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(OwningLevel))
305                 Возвращает *ParentItem
307               Иначе
309                 Возвращает bCreate ? Mode->CreateItemFor<FLevelTreeItem>(OwningLevel, true) : nullptr
314     Иначе
314       Если (const FComponentTreeItem* ComponentTreeItem = Item.CastTo<FComponentTreeItem>())
316         Если (AActor* Owner = ComponentTreeItem->Component->GetOwner())
318           Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(Owner))
320             Возвращает *ParentItem
322           Иначе
324             Если (bCreate)
326               Если (FSceneOutlinerTreeItemPtr ActorItem = Mode->CreateItemFor<FObjectMixerEditorListRowActor>( FObjectMixerEditorListRowActor(Owner, GetCastedMode()->GetSceneOutliner()), true))
330                 Возвращает ActorItem
333             Возвращает nullptr
337         Возвращает nullptr
339       Иначе
339         Если (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>())
341           Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle)
343             Если (UWorld* RepresentingWorldPtr = RepresentingWorld.Get())
345               Объявляет — const FFolder ActorDescFolder = FActorFolders::GetActorDescInstanceFolder(*RepresentingWorldPtr, ActorDescInstance);
346               Если (!ActorDescFolder.IsNone())
348                 Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(ActorDescFolder))
350                   Возвращает *ParentItem
352                 Иначе
354                   Возвращает bCreate ? Mode->CreateItemFor<FObjectMixerEditorListRowFolder>(FObjectMixerEditorListRowFolder(ActorDescFolder, GetCastedMode()->GetSceneOutliner(), RepresentingWorldPtr), true) : nullptr
360             Объявляет — const FGuid& ParentActorGuid = ActorDescInstance->GetSceneOutlinerParent();
361             Если (ParentActorGuid.IsValid())
363               Если (UActorDescContainerInstance* ActorDescContainerInstance = ActorDescInstance->GetContainerInstance())
365                 Если (const FWorldPartitionActorDescInstance* ParentActorDescInstance = ActorDescContainerInstance->GetActorDescInstance(ParentActorGuid))
368                   Если (AActor* ParentActor = ParentActorDescInstance->GetActor())
371                     Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(ParentActor))
373                       Возвращает *ParentItem
375                     Иначе
377                       Если (bCreate)
379                         Если (FSceneOutlinerTreeItemPtr ActorItem = Mode->CreateItemFor<FObjectMixerEditorListRowActor>( FObjectMixerEditorListRowActor(ParentActor, GetCastedMode()->GetSceneOutliner()), true))
383                           Возвращает ActorItem
386                       Возвращает nullptr
391                   Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(FActorDescTreeItem::ComputeTreeItemID(ParentActorGuid, ActorDescContainerInstance)))
393                     Возвращает *ParentItem
395                   Иначе
397                     Возвращает bCreate ? Mode->CreateItemFor<FActorDescTreeItem>(FActorDescTreeItem(ParentActorGuid, ActorDescContainerInstance)) : nullptr
402             Иначе
402               Если (UActorDescContainerInstance* ActorDescContainerInstance = ActorDescInstance->GetContainerInstance())
404                 Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(RepresentingWorld.Get());
405                 Объявляет — UWorld* OuterWorld = ActorDescContainerInstance->GetTypedOuter<UWorld>();
407                 Если (AActor* ParentActor = OuterWorld ? Cast<AActor>(LevelInstanceSubsystem->GetOwningLevelInstance(OuterWorld->PersistentLevel)) : nullptr)
409                   Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(ParentActor))
411                     Возвращает *ParentItem
413                   Иначе
415                     Если (bCreate)
417                       Если (FSceneOutlinerTreeItemPtr ActorItem = Mode->CreateItemFor<FObjectMixerEditorListRowActor>( FObjectMixerEditorListRowActor(ParentActor, GetCastedMode()->GetSceneOutliner()), true))
421                         Возвращает ActorItem
424                     Возвращает nullptr
430         Иначе
430           Если (const FObjectMixerEditorListRowUObject* ObjectItem = Item.CastTo<FObjectMixerEditorListRowUObject>())
432             Если (UObject* Object = ObjectItem->ObjectSoftPtr.Get())
434               Объявляет — UObject* ParentObject = ObjectItem->bIncludeObjectStack ? Object->GetOuter() : Object->GetTypedOuter<AActor>();
435               Если (ParentObject)
437                 Если (ObjectItem->ContainerProperty != NAME_None)
439                   Объявляет — FSceneOutlinerTreeItemID ContainerRowId = HashCombineFast(GetTypeHash(ParentObject), GetTypeHash(ObjectItem->ContainerProperty));
440                   Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(ContainerRowId))
442                     Возвращает *ParentItem
444                   Иначе
444                     Если (bCreate)
446                       Если (FSceneOutlinerTreeItemPtr ContainerItem = Mode->CreateItemFor<FObjectMixerEditorListRowContainer>( FObjectMixerEditorListRowContainer(ParentObject, ObjectItem->ContainerProperty, GetCastedMode()->GetSceneOutliner()), true))
450                         Возвращает ContainerItem
454                   Возвращает nullptr
457                 Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(ParentObject))
459                   Возвращает *ParentItem
461                 Иначе
461                   Если (bCreate)
463                     Если (ParentObject->IsA<AActor>())
465                       Если (FSceneOutlinerTreeItemPtr ActorItem = Mode->CreateItemFor<FObjectMixerEditorListRowActor>( FObjectMixerEditorListRowActor(Cast<AActor>(ParentObject), GetCastedMode()->GetSceneOutliner()), true))
469                         Возвращает ActorItem
472                     Иначе
474                       Если (TSharedPtr<FObjectMixerEditorListRowUObject> ParentObjectItem = StaticCastSharedPtr<FObjectMixerEditorListRowUObject>(Mode->CreateItemFor<FObjectMixerEditorListRowUObject>( FObjectMixerEditorListRowUObject(ParentObject, GetCastedMode()->GetSceneOutliner()), true)))
478                         Записывает в ParentObjectItem->bIncludeObjectStack значение ObjectItem->bIncludeObjectStack
479                         Возвращает ParentObjectItem
484                 Возвращает nullptr
488           Иначе
488             Если (const FObjectMixerEditorListRowContainer* ContainerItem = Item.CastTo<FObjectMixerEditorListRowContainer>())
490               Если (UObject* PropertyOwner = ContainerItem->GetPropertyOwner())
492                 Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(PropertyOwner))
494                   Возвращает *ParentItem
496                 Иначе
496                   Если (bCreate)
498                     Если (PropertyOwner->IsA<AActor>())
500                       Если (FSceneOutlinerTreeItemPtr ActorItem = Mode->CreateItemFor<FObjectMixerEditorListRowActor>( FObjectMixerEditorListRowActor(Cast<AActor>(PropertyOwner), GetCastedMode()->GetSceneOutliner()), true))
504                         Возвращает ActorItem
507                     Иначе
509                       Если (TSharedPtr<FObjectMixerEditorListRowUObject> ParentObjectItem = StaticCastSharedPtr<FObjectMixerEditorListRowUObject>(Mode->CreateItemFor<FObjectMixerEditorListRowUObject>( FObjectMixerEditorListRowUObject(PropertyOwner, GetCastedMode()->GetSceneOutliner()), true)))
514                         Записывает в ParentObjectItem->bIncludeObjectStack значение true
515                         Возвращает ParentObjectItem
520                 Возвращает nullptr
525 Если (const FSceneOutlinerTreeItemPtr* ParentItem = Items.Find(RepresentingWorld.Get()))
527   Возвращает *ParentItem
529 Иначе
531   Возвращает bCreate ? Mode->CreateItemFor<FWorldTreeItem>(RepresentingWorld.Get(), true) : nullptr
```

<a id="sym-176243"></a>

## FObjectMixerOutlinerHierarchy::DoesWorldObjectHaveAcceptableClass

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 535 · function

```
bool FObjectMixerOutlinerHierarchy::DoesWorldObjectHaveAcceptableClass(const UObject * Object) const
```

AST · строки 535–549

```
537 Если (IsValid(Object))
539   Перебор — for (UClass* Class : GetCastedMode()->GetListModelPtr().Pin()->ObjectClassesToFilterCache)
541     Если (Object->IsA(Class))
543       Возвращает true
548 Возвращает false
```

<a id="sym-176244"></a>

## FObjectMixerOutlinerHierarchy::CreateFolderChild

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 551 · function

```
void FObjectMixerOutlinerHierarchy::CreateFolderChild(const FFolder & Folder,UWorld * World,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 551–559

```
553 Если (FSceneOutlinerTreeItemPtr FolderItem = Mode->CreateItemFor<FObjectMixerEditorListRowFolder>( FObjectMixerEditorListRowFolder(Folder, GetCastedMode()->GetSceneOutliner(), World)))
557   Вызывает OutItems.Add(FolderItem)
```

<a id="sym-176245"></a>

## FObjectMixerOutlinerHierarchy::ForEachActorInLevel

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 561 · function

```
void FObjectMixerOutlinerHierarchy::ForEachActorInLevel(AActor * Actor,const ULevelInstanceSubsystem * LevelInstanceSubsystem,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 561–582

```
564 Если (!Actor)
566   Завершает вызов без значения
570 Если (LevelInstanceSubsystem)
572   Если (const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(Actor))
574     Если (!bShowingLevelInstances && !ParentLevelInstance->IsEditing())
576       Завершает вызов без значения
581 Вызывает OutItems.Append(ConditionallyCreateActorAndComponentItems(Actor))
```

<a id="sym-176246"></a>

## FObjectMixerOutlinerHierarchy::CreateWorldChildren

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 584 · function

```
void FObjectMixerOutlinerHierarchy::CreateWorldChildren(UWorld * World,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 584–663

```
586 Вызывает check(World)
588 Если (Mode->ShouldShowFolders() && bShowingEmptyFolders)
591   Вызывает FActorFolders::Get().ForEachFolder(*World, [this, World, &OutItems](const FFolder& Folder) { CreateFolderChild(Folder, World, OutItems); return true; })
598 Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = World->GetSubsystem<ULevelInstanceSubsystem>();
600 Перебор — for (const ULevel* Level : World->GetLevels())
602   Если (!Level || !Level->bIsVisible)
604     Переходит к следующей итерации — continue;
607   Вызывает ForEachObjectWithOuter(Level, [&](UObject* Object) { if (AActor* Actor = Cast<AActor>(Object)) { ForEachActorInLevel(Actor, LevelInstanceSubsystem, OutItems); } // Since components are created per actor already, we only are concerned with other matching UObjects else if (!Object->IsA(UActorComponent::StaticClass()) && DoesWorldObjectHaveAcceptableClass(Object)) { if (FSceneOutlinerTreeItemPtr ObjectItem = Mode->CreateItemFor<FObjectMixerEditorListRowUObject>( FObjectMixerEditorListRowUObject(Object, GetCastedMode()->GetSceneOutliner()))) { OutItems.Add(ObjectItem); } } })
627 Если (bShowingUnloadedActors)
629   Если (UWorldPartitionSubsystem* WorldPartitionSubsystem = UWorld::GetSubsystem<UWorldPartitionSubsystem>(World))
631     Объявляет — auto ForEachWorldPartition = [this, LevelInstanceSubsystem, &OutItems](UWorldPartition* WorldPartition) { // Skip unloaded actors if they are part of a non editing level instance and the outliner hides the content of level instances if (!bShowingLevelInstances) { UWorld* OuterWorld = WorldPartition->GetTypedOuter<UWorld>(); ULevel* OuterLevel = OuterWorld ? OuterWorld->PersistentLevel.Get() : nullptr; ILevelInstanceInterface* LevelInstance = LevelInstanceSubsystem ? LevelInstanceSubsystem->GetOwningLevelInstance(OuterLevel) : nullptr; if (LevelInstance && !LevelInstance->IsEditing()) { return true; } } FWorldPartitionHelpers::ForEachActorDescInstance(WorldPartition, [this, &OutItems](const FWorldPartitionActorDescInstance* ActorDescInstance) { if (ActorDescInstance != nullptr && !ActorDescInstance->IsLoaded(true)) { if (const FSceneOutlinerTreeItemPtr ActorDescItem = Mode->CreateItemFor<FActorDescTreeItem>(FActorDescTreeItem(ActorDescInstance->GetGuid(), ActorDescInstance->GetContainerInstance()))) { OutItems.Add(ActorDescItem); } } return true; }); return true; };
660     Вызывает WorldPartitionSubsystem->ForEachWorldPartition(ForEachWorldPartition)
```

<a id="sym-176247"></a>

## FObjectMixerOutlinerHierarchy::CreateWorldChildren::__anon74dded840102

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 592 · function

```
FObjectMixerOutlinerHierarchy::CreateWorldChildren::__anon74dded840102(const FFolder& Folder)
```

Лямбда AST · строки 592–595

```
591 Захват лямбды — [this, World, &OutItems]
593 Вызывает CreateFolderChild(Folder, World, OutItems)
594 Возвращает true
```

<a id="sym-176248"></a>

## FObjectMixerOutlinerHierarchy::CreateWorldChildren::__anon74dded840202

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 609 · function

```
FObjectMixerOutlinerHierarchy::CreateWorldChildren::__anon74dded840202(UObject* Object)
```

Лямбда AST · строки 609–624

```
608 Захват лямбды — [&]
610 Если (AActor* Actor = Cast<AActor>(Object))
612   Вызывает ForEachActorInLevel(Actor, LevelInstanceSubsystem, OutItems)
615 Иначе
615   Если (!Object->IsA(UActorComponent::StaticClass()) && DoesWorldObjectHaveAcceptableClass(Object))
617     Если (FSceneOutlinerTreeItemPtr ObjectItem = Mode->CreateItemFor<FObjectMixerEditorListRowUObject>( FObjectMixerEditorListRowUObject(Object, GetCastedMode()->GetSceneOutliner())))
621       Вызывает OutItems.Add(ObjectItem)
```

<a id="sym-176249"></a>

## FObjectMixerOutlinerHierarchy::CreateWorldChildren::__anon74dded840302

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 632 · function

```
FObjectMixerOutlinerHierarchy::CreateWorldChildren::__anon74dded840302(UWorldPartition* WorldPartition)
```

Лямбда AST · строки 632–658

```
631 Захват лямбды — [this, LevelInstanceSubsystem, &OutItems]
634 Если (!bShowingLevelInstances)
636   Объявляет — UWorld* OuterWorld = WorldPartition->GetTypedOuter<UWorld>();
637   Объявляет — ULevel* OuterLevel = OuterWorld ? OuterWorld->PersistentLevel.Get() : nullptr;
638   Объявляет — ILevelInstanceInterface* LevelInstance = LevelInstanceSubsystem ? LevelInstanceSubsystem->GetOwningLevelInstance(OuterLevel) : nullptr;
639   Если (LevelInstance && !LevelInstance->IsEditing())
641     Возвращает true
644 Вызывает FWorldPartitionHelpers::ForEachActorDescInstance(WorldPartition, [this, &OutItems](const FWorldPartitionActorDescInstance* ActorDescInstance) { if (ActorDescInstance != nullptr && !ActorDescInstance->IsLoaded(true)) { if (const FSceneOutlinerTreeItemPtr ActorDescItem = Mode->CreateItemFor<FActorDescTreeItem>(FActorDescTreeItem(ActorDescInstance->GetGuid(), ActorDescInstance->GetContainerInstance()))) { OutItems.Add(ActorDescItem); } } return true; })
657 Возвращает true
```

<a id="sym-176250"></a>

## FObjectMixerOutlinerHierarchy::CreateWorldChildren::__anon74dded840302::__anon74dded840402

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 646 · function

```
FObjectMixerOutlinerHierarchy::CreateWorldChildren::__anon74dded840302::__anon74dded840402(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 646–656

```
645 Захват лямбды — [this, &OutItems]
647 Если (ActorDescInstance != nullptr && !ActorDescInstance->IsLoaded(true))
649   Если (const FSceneOutlinerTreeItemPtr ActorDescItem = Mode->CreateItemFor<FActorDescTreeItem>(FActorDescTreeItem(ActorDescInstance->GetGuid(), ActorDescInstance->GetContainerInstance())))
652     Вызывает OutItems.Add(ActorDescItem)
655 Возвращает true
```

<a id="sym-176251"></a>

## FObjectMixerOutlinerHierarchy::CreateComponentItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 665 · function

```
bool FObjectMixerOutlinerHierarchy::CreateComponentItems(AActor * Actor,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 665–692

```
667 Объявляет — bool bAnyItemsBeforeFiltering = false;
669 Вызывает check(Actor)
671 Если (bShowingComponents)
673   Объявляет — TArray<UActorComponent*> ActorComponents;
674   Вызывает Actor->GetComponents(ActorComponents)
675   Перебор — for (UActorComponent* Component : ActorComponents)
677     Если (IsValid(Component) && DoesWorldObjectHaveAcceptableClass(Component))
679       Записывает в bAnyItemsBeforeFiltering значение true
681       Если (FSceneOutlinerTreeItemPtr ComponentItem = Mode->CreateItemFor<FObjectMixerEditorListRowComponent>( FObjectMixerEditorListRowComponent(Component, GetCastedMode()->GetSceneOutliner())))
685         Вызывает OutItems.Add(ComponentItem)
691 Возвращает bAnyItemsBeforeFiltering
```

<a id="sym-176252"></a>

## FObjectMixerOutlinerHierarchy::CreateAssociatedActorItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 694 · function

```
bool FObjectMixerOutlinerHierarchy::CreateAssociatedActorItems(AActor * Actor,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 694–720

```
696 Объявляет — bool bAnyItemsBeforeFiltering = false;
698 Вызывает check(Actor)
699 Если (const UObjectMixerObjectFilter* Filter = GetObjectFilter())
701   Объявляет — const TArray<AActor*> AssociatedActors = Filter->FindAssociatedActors(Actor);
703   Перебор — for (AActor* AssociatedActor : AssociatedActors)
705     Если (IsValid(Actor))
707       Записывает в bAnyItemsBeforeFiltering значение true
709       Если (FSceneOutlinerTreeItemPtr ObjectItem = Mode->CreateItemFor<FObjectMixerEditorListRowActor>( FObjectMixerEditorListRowActor(AssociatedActor, GetCastedMode()->GetSceneOutliner(), FText::GetEmpty(), Actor)))
713         Вызывает OutItems.Add(ObjectItem)
719 Возвращает bAnyItemsBeforeFiltering
```

<a id="sym-176253"></a>

## FObjectMixerOutlinerHierarchy::CreateSubObjectItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 722 · function

```
bool FObjectMixerOutlinerHierarchy::CreateSubObjectItems(AActor * Actor,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 722–790

```
724 Объявляет — bool bAnyItemsBeforeFiltering = false;
726 Вызывает check(Actor)
727 Если (const UObjectMixerObjectFilter* Filter = GetObjectFilter())
729   Объявляет — const TArray<FObjectMixerEditorActorSubObject> SubObjects = Filter->GetActorSubObjects(Actor);
731   Перебор — for (const FObjectMixerEditorActorSubObject& SubObject : SubObjects)
733     Если (TStrongObjectPtr<UObject> Object = SubObject.Object.Pin())
735       Записывает в bAnyItemsBeforeFiltering значение true
737       Если (SubObject.bIncludeObjectStack)
739         Объявляет — bool bIsValidSubObjectStack = false;
740         Объявляет — TArray<UObject*> SubObjectStack;
741         Объявляет — UObject* Outer = Object.Get()->GetOuter();
742         Цикл с условием — while (Outer != Actor && Outer != nullptr)
744           Вызывает SubObjectStack.Add(Outer)
745           Записывает в Outer значение Outer->GetOuter()
746           Если (Outer == Actor)
748             Записывает в bIsValidSubObjectStack значение true
752         Если (bIsValidSubObjectStack)
754           Цикл — for (int32 Index = 0; Index < SubObjectStack.Num(); ++Index)
756             Если (FSceneOutlinerTreeItemPtr ObjectItem = Mode->CreateItemFor<FObjectMixerEditorListRowUObject>( FObjectMixerEditorListRowUObject(SubObjectStack[Index], GetCastedMode()->GetSceneOutliner(), FText::GetEmpty())))
760               Вызывает OutItems.Add(ObjectItem)
766       Если (SubObject.ContainerProperty.PropertyName != NAME_None)
768         Если (TSharedPtr<FObjectMixerEditorListRowContainer> ContainerItem = StaticCastSharedPtr<FObjectMixerEditorListRowContainer>(Mode->CreateItemFor<FObjectMixerEditorListRowContainer>( FObjectMixerEditorListRowContainer(Object->GetOuter(), SubObject.ContainerProperty.PropertyName, GetCastedMode()->GetSceneOutliner()))))
772           Записывает в ContainerItem->PropertyIconOverride значение SubObject.ContainerProperty.PropertyIconOverride
773           Вызывает OutItems.Add(ContainerItem)
777       Если (TSharedPtr<FObjectMixerEditorListRowUObject> ObjectItem = StaticCastSharedPtr<FObjectMixerEditorListRowUObject>(Mode->CreateItemFor<FObjectMixerEditorListRowUObject>( FObjectMixerEditorListRowUObject(Object.Get(), GetCastedMode()->GetSceneOutliner(), SubObject.DisplayName))))
781         Записывает в ObjectItem->ContainerProperty значение SubObject.ContainerProperty.PropertyName
782         Записывает в ObjectItem->bIncludeObjectStack значение SubObject.bIncludeObjectStack
783         Вызывает OutItems.Add(ObjectItem)
789 Возвращает bAnyItemsBeforeFiltering
```

<a id="sym-176254"></a>

## FObjectMixerOutlinerHierarchy::ConditionallyCreateActorAndComponentItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 792 · function

```
TArray<FSceneOutlinerTreeItemPtr> FObjectMixerOutlinerHierarchy::ConditionallyCreateActorAndComponentItems(AActor * Actor) const
```

AST · строки 792–849

```
794 Если (!IsValid(Actor))
796   Возвращает {}
800 Объявляет — bool bWouldReturnAnyChildItemsBeforeFiltering = false;
802 Объявляет — TArray<FSceneOutlinerTreeItemPtr> ComponentRows;
803 Обновляет bWouldReturnAnyChildItemsBeforeFiltering операцией |= с CreateComponentItems(Actor, ComponentRows)
805 Объявляет — TArray<FSceneOutlinerTreeItemPtr> AssociatedActorRows;
806 Обновляет bWouldReturnAnyChildItemsBeforeFiltering операцией |= с CreateAssociatedActorItems(Actor, AssociatedActorRows)
808 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SubObjectRows;
809 Обновляет bWouldReturnAnyChildItemsBeforeFiltering операцией |= с CreateSubObjectItems(Actor, SubObjectRows)
811 Объявляет — const bool bShouldCreateActorItem = bWouldReturnAnyChildItemsBeforeFiltering || !bShowingOnlyActorWithValidComponents || DoesWorldObjectHaveAcceptableClass(Actor);
814 Объявляет — TArray<FSceneOutlinerTreeItemPtr> ReturnValue;
815 Если (bShouldCreateActorItem)
818   Объявляет — const bool bForce = true;
819   Если (const FSceneOutlinerTreeItemPtr ActorItem = Mode->CreateItemFor<FObjectMixerEditorListRowActor>( FObjectMixerEditorListRowActor(Actor, GetCastedMode()->GetSceneOutliner()), bForce))
823     Объявляет — const bool bIsHybridModeEnabled = GetCastedMode()->ShouldAllowHybridRows() && GetDefault<UObjectMixerEditorSettings>()->IsHybridRowModeEnabled();
824     Если (bIsHybridModeEnabled && ComponentRows.Num() == 1 && AssociatedActorRows.IsEmpty())
826       Если (FObjectMixerEditorListRowActor* AsActorRow = FObjectMixerUtils::AsActorRow(ActorItem))
828         Объявляет — const FComponentTreeItem* ComponentItem = ComponentRows[0]->CastTo<FComponentTreeItem>();
830         Если (ComponentItem && ComponentItem->Component.IsValid())
832           Вызывает AsActorRow->RowData.SetHybridComponent(ComponentItem->Component.Get())
836     Иначе
838       Вызывает ReturnValue.Append(ComponentRows)
839       Вызывает ReturnValue.Append(AssociatedActorRows)
840       Вызывает ReturnValue.Append(SubObjectRows)
844     Вызывает ReturnValue.Insert(ActorItem, 0)
848 Возвращает ReturnValue
```

<a id="sym-176255"></a>

## FObjectMixerOutlinerHierarchy::CreateItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 851 · function

```
void FObjectMixerOutlinerHierarchy::CreateItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 851–864

```
853 Если (RepresentingWorld.IsValid())
855   Объявляет — UWorld* RepresentingWorldPtr = RepresentingWorld.Get();
856   Вызывает check(RepresentingWorldPtr)
857   Если (FSceneOutlinerTreeItemPtr WorldItem = Mode->CreateItemFor<FWorldTreeItem>(RepresentingWorldPtr))
859     Вызывает OutItems.Add(WorldItem)
862   Вызывает CreateWorldChildren(RepresentingWorldPtr, OutItems)
```

<a id="sym-176256"></a>

## FObjectMixerOutlinerHierarchy::CreateChildren

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 866 · function

```
void FObjectMixerOutlinerHierarchy::CreateChildren(const FSceneOutlinerTreeItemPtr & Item,TArray<FSceneOutlinerTreeItemPtr> & OutChildren) const
```

AST · строки 866–959

```
868 Объявляет — auto CreateChildrenFolders = [this](UWorld* InWorld, const FFolder& InParentFolder, const FFolder::FRootObject& InFolderRootObject, TArray<FSceneOutlinerTreeItemPtr>& OutChildren) { FActorFolders::Get().ForEachFolderWithRootObject(*InWorld, InFolderRootObject, [this, InWorld, &InParentFolder, &OutChildren](const FFolder& Folder) { if (Folder.IsChildOf(InParentFolder)) { if (FSceneOutlinerTreeItemPtr NewFolderItem = Mode->CreateItemFor<FObjectMixerEditorListRowFolder>(FObjectMixerEditorListRowFolder(Folder, GetCastedMode()->GetSceneOutliner(), InWorld))) { OutChildren.Add(NewFolderItem); } } return true; }); };
883 Объявляет — UWorld* World = RepresentingWorld.Get();
884 Если (FWorldTreeItem* WorldItem = Item->CastTo<FWorldTreeItem>())
886   Вызывает check(WorldItem->World == RepresentingWorld)
887   Вызывает CreateWorldChildren(WorldItem->World.Get(), OutChildren)
889 Иначе
889   Если (const FActorTreeItem* ParentActorItem = Item->CastTo<FActorTreeItem>())
891     Объявляет — AActor* ParentActor = ParentActorItem->Actor.Get();
892     Если (ParentActor->GetWorld() != RepresentingWorld)
894       Завершает вызов без значения
897     Вызывает CreateComponentItems(ParentActor, OutChildren)
898     Вызывает CreateAssociatedActorItems(ParentActor, OutChildren)
899     Вызывает CreateSubObjectItems(ParentActor, OutChildren)
901     Объявляет — TArray<AActor*> ChildActors;
903     Если (const ILevelInstanceInterface* LevelInstanceParent = Cast<ILevelInstanceInterface>(ParentActor))
905       Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>();
906       Вызывает check(LevelInstanceSubsystem)
908       Вызывает LevelInstanceSubsystem->ForEachActorInLevelInstance(LevelInstanceParent, [this, LevelInstanceParent, LevelInstanceSubsystem, &ChildActors](AActor* SubActor) { const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(SubActor); const bool bIsAnEditingLevelInstance = LevelInstance ? LevelInstanceSubsystem->IsEditingLevelInstance(LevelInstance) : false; if (bShowingLevelInstances || (LevelInstanceSubsystem->IsEditingLevelInstance(LevelInstanceParent) || bIsAnEditingLevelInstance)) { ChildActors.Add(SubActor); } return true; })
919       Вызывает check(World == CastChecked<AActor>(LevelInstanceParent)->GetWorld())
920       Объявляет — FFolder ParentFolder = ParentActor->GetFolder();
921       Вызывает CreateChildrenFolders(World, ParentFolder, ParentActor, OutChildren)
923     Иначе
925       Объявляет — TFunction<bool(AActor*)> GetAttachedActors = [&ChildActors, &GetAttachedActors](AActor* Child) { ChildActors.Add(Child); Child->ForEachAttachedActors(GetAttachedActors); // Always continue return true; };
935       Вызывает ParentActor->ForEachAttachedActors(GetAttachedActors)
938     Перебор — for (auto ChildActor : ChildActors)
940       Если (FSceneOutlinerTreeItemPtr ChildActorItem = Mode->CreateItemFor<FObjectMixerEditorListRowActor>( FObjectMixerEditorListRowActor(ChildActor, GetCastedMode()->GetSceneOutliner())))
944         Вызывает OutChildren.Add(ChildActorItem)
946         Вызывает CreateComponentItems(ChildActor, OutChildren)
950   Иначе
950     Если (FActorFolderTreeItem* FolderItem = Item->CastTo<FActorFolderTreeItem>())
952       Вызывает check(Mode->ShouldShowFolders())
954       Вызывает check(World == FolderItem->World.Get())
955       Объявляет — FFolder ParentFolder = FolderItem->GetFolder();
956       Вызывает check(!ParentFolder.IsNone())
957       Вызывает CreateChildrenFolders(World, ParentFolder, ParentFolder.GetRootObject(), OutChildren)
```

<a id="sym-176257"></a>

## FObjectMixerOutlinerHierarchy::CreateChildren::__anon74dded840502

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 869 · function

```
FObjectMixerOutlinerHierarchy::CreateChildren::__anon74dded840502(UWorld* InWorld, const FFolder& InParentFolder, const FFolder::FRootObject& InFolderRootObject, TArray<FSceneOutlinerTreeItemPtr>& OutChildren)
```

Лямбда AST · строки 869–881

```
868 Захват лямбды — [this]
870 Вызывает FActorFolders::Get().ForEachFolderWithRootObject(*InWorld, InFolderRootObject, [this, InWorld, &InParentFolder, &OutChildren](const FFolder& Folder) { if (Folder.IsChildOf(InParentFolder)) { if (FSceneOutlinerTreeItemPtr NewFolderItem = Mode->CreateItemFor<FObjectMixerEditorListRowFolder>(FObjectMixerEditorListRowFolder(Folder, GetCastedMode()->GetSceneOutliner(), InWorld))) { OutChildren.Add(NewFolderItem); } } return true; })
```

<a id="sym-176258"></a>

## FObjectMixerOutlinerHierarchy::CreateChildren::__anon74dded840502::__anon74dded840602

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 871 · function

```
FObjectMixerOutlinerHierarchy::CreateChildren::__anon74dded840502::__anon74dded840602(const FFolder& Folder)
```

Лямбда AST · строки 871–880

```
870 Захват лямбды — [this, InWorld, &InParentFolder, &OutChildren]
872 Если (Folder.IsChildOf(InParentFolder))
874   Если (FSceneOutlinerTreeItemPtr NewFolderItem = Mode->CreateItemFor<FObjectMixerEditorListRowFolder>(FObjectMixerEditorListRowFolder(Folder, GetCastedMode()->GetSceneOutliner(), InWorld)))
876     Вызывает OutChildren.Add(NewFolderItem)
879 Возвращает true
```

<a id="sym-176259"></a>

## FObjectMixerOutlinerHierarchy::CreateChildren::__anon74dded840702

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 909 · function

```
FObjectMixerOutlinerHierarchy::CreateChildren::__anon74dded840702(AActor* SubActor)
```

Лямбда AST · строки 909–917

```
908 Захват лямбды — [this, LevelInstanceParent, LevelInstanceSubsystem, &ChildActors]
910 Объявляет — const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(SubActor);
911 Объявляет — const bool bIsAnEditingLevelInstance = LevelInstance ? LevelInstanceSubsystem->IsEditingLevelInstance(LevelInstance) : false;
912 Если (bShowingLevelInstances || (LevelInstanceSubsystem->IsEditingLevelInstance(LevelInstanceParent) || bIsAnEditingLevelInstance))
914   Вызывает ChildActors.Add(SubActor)
916 Возвращает true
```

<a id="sym-176260"></a>

## FObjectMixerOutlinerHierarchy::CreateChildren::__anon74dded840802

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 926 · function

```
FObjectMixerOutlinerHierarchy::CreateChildren::__anon74dded840802(AActor* Child)
```

Лямбда AST · строки 926–932

```
925 Захват лямбды — [&ChildActors, &GetAttachedActors]
927 Вызывает ChildActors.Add(Child)
928 Вызывает Child->ForEachAttachedActors(GetAttachedActors)
931 Возвращает true
```

<a id="sym-176261"></a>

## FObjectMixerOutlinerHierarchy::FullRefreshEvent

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 961 · function

```
void FObjectMixerOutlinerHierarchy::FullRefreshEvent()
```

AST · строки 961–967

```
963 Объявляет — FSceneOutlinerHierarchyChangedData EventData;
964 Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::FullRefresh
966 Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-176262"></a>

## FObjectMixerOutlinerHierarchy::OnWorldPartitionCreated

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 969 · function

```
void FObjectMixerOutlinerHierarchy::OnWorldPartitionCreated(UWorld * InWorld)
```

AST · строки 969–975

```
971 Если (RepresentingWorld.Get() == InWorld)
973   Вызывает FullRefreshEvent()
```

<a id="sym-176263"></a>

## FObjectMixerOutlinerHierarchy::OnLevelActorAdded

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 977 · function

```
void FObjectMixerOutlinerHierarchy::OnLevelActorAdded(AActor * InActor)
```

AST · строки 977–991

```
979 Если (InActor != nullptr && RepresentingWorld.Get() == InActor->GetWorld())
981   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
982   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Added
983   Если (FSceneOutlinerTreeItemPtr ActorItem = Mode->CreateItemFor<FObjectMixerEditorListRowActor>( FObjectMixerEditorListRowActor(InActor, GetCastedMode()->GetSceneOutliner())))
987     Вызывает EventData.Items.Add(ActorItem)
989   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-176264"></a>

## FObjectMixerOutlinerHierarchy::OnLevelActorDeleted

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 993 · function

```
void FObjectMixerOutlinerHierarchy::OnLevelActorDeleted(AActor * InActor)
```

AST · строки 993–1002

```
995 Если (InActor != nullptr && RepresentingWorld.Get() == InActor->GetWorld())
997   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
998   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Removed
999   Вызывает EventData.ItemIDs.Add(InActor)
1000   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-176265"></a>

## FObjectMixerOutlinerHierarchy::OnLevelActorAttached

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 1004 · function

```
void FObjectMixerOutlinerHierarchy::OnLevelActorAttached(AActor * InActor,const AActor * InParent)
```

AST · строки 1004–1013

```
1006 Если (InActor != nullptr && RepresentingWorld.Get() == InActor->GetWorld())
1008   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
1009   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Moved
1010   Вызывает EventData.ItemIDs.Add(InActor)
1011   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-176266"></a>

## FObjectMixerOutlinerHierarchy::OnLevelActorDetached

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 1015 · function

```
void FObjectMixerOutlinerHierarchy::OnLevelActorDetached(AActor * InActor,const AActor * InParent)
```

AST · строки 1015–1024

```
1017 Если (InActor != nullptr && RepresentingWorld.Get() == InActor->GetWorld())
1019   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
1020   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Moved
1021   Вызывает EventData.ItemIDs.Add(InActor)
1022   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-176267"></a>

## FObjectMixerOutlinerHierarchy::OnLoadedActorAdded

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 1026 · function

```
void FObjectMixerOutlinerHierarchy::OnLoadedActorAdded(AActor & InActor)
```

AST · строки 1026–1042

```
1028 Вызывает OnLevelActorAdded(&InActor)
1031 Если (UWorldPartition* WorldPartition = FWorldPartitionHelpers::GetWorldPartition(&InActor))
1033   Объявляет — const FGuid& ActorGuid = InActor.GetActorGuid();
1034   Если (FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstance(ActorGuid))
1036     Объявляет — FSceneOutlinerHierarchyChangedData EventData;
1037     Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Removed
1038     Вызывает EventData.ItemIDs.Add(FActorDescTreeItem::ComputeTreeItemID(ActorDescInstance->GetGuid(), ActorDescInstance->GetContainerInstance()))
1039     Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-176268"></a>

## FObjectMixerOutlinerHierarchy::OnLoadedActorRemoved

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 1044 · function

```
void FObjectMixerOutlinerHierarchy::OnLoadedActorRemoved(AActor & InActor)
```

Передаёт управление OnLevelActorDeleted с аргументами &InActor. Сам вызов записан как отдельная инструкция.

AST · строки 1044–1047

```
1046 Вызывает OnLevelActorDeleted(&InActor)
```

<a id="sym-176269"></a>

## FObjectMixerOutlinerHierarchy::OnActorDescInstanceRemoved

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 1049 · function

```
void FObjectMixerOutlinerHierarchy::OnActorDescInstanceRemoved(FWorldPartitionActorDescInstance * ActorDescInstance)
```

AST · строки 1049–1058

```
1051 Если (bShowingUnloadedActors && ActorDescInstance)
1053   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
1054   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Removed
1055   Вызывает EventData.ItemIDs.Add(FActorDescTreeItem::ComputeTreeItemID(ActorDescInstance->GetGuid(), ActorDescInstance->GetContainerInstance()))
1056   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-176270"></a>

## FObjectMixerOutlinerHierarchy::OnWorldPartitionInitialized

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 1060 · function

```
void FObjectMixerOutlinerHierarchy::OnWorldPartitionInitialized(UWorldPartition * InWorldPartition)
```

Передаёт управление FullRefreshEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1060–1063

```
1062 Вызывает FullRefreshEvent()
```

<a id="sym-176271"></a>

## FObjectMixerOutlinerHierarchy::OnWorldPartitionUninitialized

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 1065 · function

```
void FObjectMixerOutlinerHierarchy::OnWorldPartitionUninitialized(UWorldPartition * InWorldPartition)
```

Передаёт управление FullRefreshEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1065–1068

```
1067 Вызывает FullRefreshEvent()
```

<a id="sym-176272"></a>

## FObjectMixerOutlinerHierarchy::OnComponentsUpdated

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 1070 · function

```
void FObjectMixerOutlinerHierarchy::OnComponentsUpdated()
```

Передаёт управление FullRefreshEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1070–1073

```
1072 Вызывает FullRefreshEvent()
```

<a id="sym-176273"></a>

## FObjectMixerOutlinerHierarchy::OnLevelActorListChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 1075 · function

```
void FObjectMixerOutlinerHierarchy::OnLevelActorListChanged()
```

Передаёт управление FullRefreshEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1075–1078

```
1077 Вызывает FullRefreshEvent()
```

<a id="sym-176274"></a>

## FObjectMixerOutlinerHierarchy::OnActorFoldersUpdatedEvent

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 1080 · function

```
void FObjectMixerOutlinerHierarchy::OnActorFoldersUpdatedEvent(ULevel * InLevel)
```

Передаёт управление FullRefreshEvent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1080–1083

```
1082 Вызывает FullRefreshEvent()
```

<a id="sym-176275"></a>

## FObjectMixerOutlinerHierarchy::OnActorFolderAdded

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 1085 · function

```
void FObjectMixerOutlinerHierarchy::OnActorFolderAdded(UActorFolder * InActorFolder)
```

AST · строки 1085–1096

```
1087 Вызывает check(InActorFolder)
1088 Объявляет — ULevel* Level = InActorFolder->GetOuterULevel();
1089 Если (Level && Mode->ShouldShowFolders() && (RepresentingWorld.Get() == Level->GetWorld()))
1091   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
1092   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Added
1093   Вызывает EventData.Items.Add(Mode->CreateItemFor<FObjectMixerEditorListRowFolder>(FObjectMixerEditorListRowFolder(InActorFolder->GetFolder(), GetCastedMode()->GetSceneOutliner(), RepresentingWorld.Get())))
1094   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-176276"></a>

## FObjectMixerOutlinerHierarchy::OnLevelAdded

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 1098 · function

```
void FObjectMixerOutlinerHierarchy::OnLevelAdded(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 1098–1120

```
1100 Если (InLevel != nullptr && RepresentingWorld.Get() == InWorld)
1102   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
1103   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Added
1105   Вызывает EventData.Items.Reserve(InLevel->Actors.Num())
1106   Перебор — for (AActor* Actor : InLevel->Actors)
1108     Если (Actor != nullptr)
1110       Если (FSceneOutlinerTreeItemPtr ActorItem = Mode->CreateItemFor<FObjectMixerEditorListRowActor>( FObjectMixerEditorListRowActor(Actor, GetCastedMode()->GetSceneOutliner())))
1114         Вызывает EventData.Items.Add(ActorItem)
1118   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-176277"></a>

## FObjectMixerOutlinerHierarchy::OnLevelRemoved

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 1122 · function

```
void FObjectMixerOutlinerHierarchy::OnLevelRemoved(ULevel * InLevel,UWorld * InWorld)
```

AST · строки 1122–1149

```
1124 Если (InLevel != nullptr && RepresentingWorld.Get() == InWorld)
1127   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
1128   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Removed
1129   Вызывает EventData.ItemIDs.Reserve(InLevel->Actors.Num())
1130   Перебор — for (AActor* Actor : InLevel->Actors)
1132     Если (Actor != nullptr)
1134       Вызывает EventData.ItemIDs.Add(Actor)
1137   Вызывает HierarchyChangedEvent.Broadcast(EventData)
1141   Если (InLevel->IsUsingActorFolders() || InWorld->PersistentLevel->IsUsingActorFolders())
1143     Объявляет — FSceneOutlinerHierarchyChangedData EventData;
1144     Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Removed
1145     Вызывает EventData.ItemIDs.Add(InLevel)
1146     Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-176278"></a>

## FObjectMixerOutlinerHierarchy::OnBroadcastFolderCreate

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 1152 · function

```
void FObjectMixerOutlinerHierarchy::OnBroadcastFolderCreate(UWorld & InWorld,const FFolder & InNewFolder)
```

AST · строки 1152–1162

```
1154 Если (Mode->ShouldShowFolders() && RepresentingWorld.Get() == &InWorld)
1156   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
1157   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Added
1158   Вызывает EventData.Items.Add(Mode->CreateItemFor<FObjectMixerEditorListRowFolder>(FObjectMixerEditorListRowFolder(InNewFolder, GetCastedMode()->GetSceneOutliner(), &InWorld)))
1159   Записывает в EventData.ItemActions значение SceneOutliner::ENewItemAction::Select | SceneOutliner::ENewItemAction::Rename
1160   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-176279"></a>

## FObjectMixerOutlinerHierarchy::OnBroadcastFolderMove

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 1165 · function

```
void FObjectMixerOutlinerHierarchy::OnBroadcastFolderMove(UWorld & InWorld,const FFolder & InOldFolder,const FFolder & InNewFolder)
```

AST · строки 1165–1175

```
1167 Если (Mode->ShouldShowFolders() && RepresentingWorld.Get() == &InWorld)
1169   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
1170   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::FolderMoved
1171   Вызывает EventData.ItemIDs.Add(InOldFolder)
1172   Вызывает EventData.NewPaths.Add(InNewFolder)
1173   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-176280"></a>

## FObjectMixerOutlinerHierarchy::OnBroadcastFolderDelete

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 1178 · function

```
void FObjectMixerOutlinerHierarchy::OnBroadcastFolderDelete(UWorld & InWorld,const FFolder & InFolder)
```

AST · строки 1178–1187

```
1180 Если (Mode->ShouldShowFolders() && RepresentingWorld.Get() == &InWorld)
1182   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
1183   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Removed
1184   Вызывает EventData.ItemIDs.Add(InFolder)
1185   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-176281"></a>

## FObjectMixerOutlinerHierarchy::OnLevelActorFolderChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerHierarchy.cpp, строка 1189 · function

```
void FObjectMixerOutlinerHierarchy::OnLevelActorFolderChanged(const AActor * InActor,FName OldPath)
```

AST · строки 1189–1198

```
1191 Если (Mode->ShouldShowFolders() && RepresentingWorld.Get() == InActor->GetWorld())
1193   Объявляет — FSceneOutlinerHierarchyChangedData EventData;
1194   Записывает в EventData.Type значение FSceneOutlinerHierarchyChangedData::Moved
1195   Вызывает EventData.ItemIDs.Add(FSceneOutlinerTreeItemID(InActor))
1196   Вызывает HierarchyChangedEvent.Broadcast(EventData)
```

<a id="sym-176282"></a>

## ObjectMixerOutliner::FHybridRowSelector::FHybridRowSelector

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 88 · function

```
ObjectMixerOutliner::FHybridRowSelector::FHybridRowSelector(const FObjectMixerOutlinerMode * Mode)
```

AST · строки 88–92

```
90 Вызывает check(Mode)
91 Записывает в bAllowHybridRows значение Mode->ShouldAllowHybridRows()
```

<a id="sym-176283"></a>

## ObjectMixerOutliner::FWeakActorSelectorAcceptingComponents::operator ()

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 94 · function

```
bool ObjectMixerOutliner::FWeakActorSelectorAcceptingComponents::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,TWeakObjectPtr<AActor> & DataOut) const
```

AST · строки 94–121

```
96 Если (TSharedPtr<ISceneOutlinerTreeItem> ItemPtr = Item.Pin())
98   Если (FActorTreeItem* ActorItem = ItemPtr->CastTo<FActorTreeItem>())
100     Если (ActorItem->IsValid())
102       Записывает в DataOut значение ActorItem->Actor
103       Возвращает true
107   Иначе
107     Если (FComponentTreeItem* ComponentItem = ItemPtr->CastTo<FComponentTreeItem>())
109       Если (ComponentItem->IsValid())
111         Объявляет — AActor* Actor = ComponentItem->Component->GetOwner();
112         Если (Actor)
114           Записывает в DataOut значение Actor
115           Возвращает true
120 Возвращает false
```

<a id="sym-176284"></a>

## ObjectMixerOutliner::FComponentSelector::operator ()

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 123 · function

```
bool ObjectMixerOutliner::FComponentSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,UActorComponent * & DataOut) const
```

AST · строки 123–151

```
125 Если (TSharedPtr<ISceneOutlinerTreeItem> ItemPtr = Item.Pin())
127   Если (FComponentTreeItem* ComponentTreeItem = ItemPtr->CastTo<FComponentTreeItem>())
129     Если (ComponentTreeItem->IsValid())
131       Записывает в DataOut значение ComponentTreeItem->Component.Get()
132       Возвращает true
135   Иначе
135     Если (FObjectMixerEditorListRowActor* ActorItem = ItemPtr->CastTo<FObjectMixerEditorListRowActor>())
137       Если (ActorItem->IsValid())
140         Если (ShouldAllowHybridRows() && GetDefault<UObjectMixerEditorSettings>()->HybridRowPolicy == EObjectMixerHybridMode::HybridComponent && ActorItem->RowData.GetHybridComponent())
143           Записывает в DataOut значение ActorItem->RowData.GetHybridComponent()
144           Возвращает true
150 Возвращает false
```

<a id="sym-176285"></a>

## ObjectMixerOutliner::FWeakActorSelector::operator ()

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 153 · function

```
bool ObjectMixerOutliner::FWeakActorSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,TWeakObjectPtr<AActor> & DataOut) const
```

AST · строки 153–167

```
155 Если (TSharedPtr<ISceneOutlinerTreeItem> ItemPtr = Item.Pin())
157   Если (FActorTreeItem* ActorItem = ItemPtr->CastTo<FActorTreeItem>())
159     Если (ActorItem->IsValid())
161       Записывает в DataOut значение ActorItem->Actor
162       Возвращает true
166 Возвращает false
```

<a id="sym-176286"></a>

## ObjectMixerOutliner::FActorSelector::operator ()

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 169 · function

```
bool ObjectMixerOutliner::FActorSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,AActor * & ActorPtrOut) const
```

AST · строки 169–230

```
171 Если (TSharedPtr<ISceneOutlinerTreeItem> ItemPtr = Item.Pin())
173   Если (FObjectMixerEditorListRowActor* ActorItem = ItemPtr->CastTo<FObjectMixerEditorListRowActor>())
175     Если (ActorItem->IsValid())
178       Если (ShouldAllowHybridRows() && GetDefault<UObjectMixerEditorSettings>()->HybridRowPolicy == EObjectMixerHybridMode::HybridComponent && ActorItem->RowData.GetIsHybridRow())
181         Возвращает false
184       Объявляет — AActor* Actor = ActorItem->Actor.Get();
185       Если (Actor)
187         Записывает в ActorPtrOut значение Actor
188         Возвращает true
193   Иначе
193     Если (FComponentTreeItem* ComponentItem = ItemPtr->CastTo<FComponentTreeItem>())
195       Если (ComponentItem->IsValid())
197         Объявляет — AActor* Actor = ComponentItem->Component->GetOwner();
198         Если (Actor)
200           Записывает в ActorPtrOut значение Actor
201           Возвращает true
205     Иначе
205       Если (FObjectMixerEditorListRowUObject* ObjectItem = ItemPtr->CastTo<FObjectMixerEditorListRowUObject>())
207         Если (UObject* Object = ObjectItem->ObjectSoftPtr.Get())
209           Если (AActor* Actor = Object->GetTypedOuter<AActor>())
211             Записывает в ActorPtrOut значение Actor
212             Возвращает true
216       Иначе
216         Если (FObjectMixerEditorListRowContainer* ContainerItem = ItemPtr->CastTo<FObjectMixerEditorListRowContainer>())
218           Если (UObject* PropertyOwner = ContainerItem->GetPropertyOwner())
220             Если (AActor* Actor = PropertyOwner->GetTypedOuter<AActor>())
222               Записывает в ActorPtrOut значение Actor
223               Возвращает true
229 Возвращает false
```

<a id="sym-176287"></a>

## ObjectMixerOutliner::FActorHandleSelector::operator ()

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 232 · function

```
bool ObjectMixerOutliner::FActorHandleSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,FWorldPartitionHandle & ActorHandleOut) const
```

AST · строки 232–244

```
234 Если (TSharedPtr<ISceneOutlinerTreeItem> ItemPtr = Item.Pin())
236   Если (FActorDescTreeItem* ActorDescItem = ItemPtr->CastTo<FActorDescTreeItem>())
238     Записывает в ActorHandleOut значение ActorDescItem->ActorDescHandle
239     Возвращает true
243 Возвращает false
```

<a id="sym-176288"></a>

## ObjectMixerOutliner::FFolderPathSelector::operator ()

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 246 · function

```
bool ObjectMixerOutliner::FFolderPathSelector::operator ()(TWeakPtr<ISceneOutlinerTreeItem> Item,FFolder & DataOut) const
```

AST · строки 246–257

```
248 Если (FFolderTreeItem* FolderItem = Item.Pin()->CastTo<FFolderTreeItem>())
250   Если (FolderItem->IsValid())
252     Записывает в DataOut значение FolderItem->GetFolder()
253     Возвращает true
256 Возвращает false
```

<a id="sym-176289"></a>

## ObjectMixerOutliner::FObjectSelector::operator ()

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 259 · function

```
bool ObjectMixerOutliner::FObjectSelector::operator ()(TWeakPtr<ISceneOutlinerTreeItem> Item,UObject * & OutObject)
```

AST · строки 259–305

```
261 Если (TSharedPtr<ISceneOutlinerTreeItem> ItemPtr = Item.Pin())
263   Если (FObjectMixerEditorListRowActor* ActorItem = ItemPtr->CastTo<FObjectMixerEditorListRowActor>())
265     Если (ActorItem->IsValid())
267       Если (AActor* Actor = ActorItem->Actor.Get())
269         Записывает в OutObject значение Actor
270         Возвращает true
275   Иначе
275     Если (FComponentTreeItem* ComponentItem = ItemPtr->CastTo<FComponentTreeItem>())
277       Если (ComponentItem->IsValid())
279         Если (UActorComponent* ActorComponent = ComponentItem->Component.Get())
281           Записывает в OutObject значение ActorComponent
282           Возвращает true
286     Иначе
286       Если (FObjectMixerEditorListRowUObject* ObjectItem = ItemPtr->CastTo<FObjectMixerEditorListRowUObject>())
288         Если (UObject* Object = ObjectItem->ObjectSoftPtr.Get())
290           Записывает в OutObject значение Object
291           Возвращает true
294       Иначе
294         Если (FObjectMixerEditorListRowContainer* ContainerItem = ItemPtr->CastTo<FObjectMixerEditorListRowContainer>())
296           Если (UObject* PropertyOwner = ContainerItem->GetPropertyOwner())
298             Записывает в OutObject значение PropertyOwner
299             Возвращает true
304 Возвращает false
```

<a id="sym-176290"></a>

## FObjectMixerOutlinerMode::FObjectMixerOutlinerMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 308 · function

```
FObjectMixerOutlinerMode::FObjectMixerOutlinerMode(const FObjectMixerOutlinerModeParams & Params,const TSharedRef<FObjectMixerEditorList> InListModel)
```

AST · строки 308–602

```
310 Инициализирует — : FActorMode(Params)
312 Записывает в ListModelPtr значение InListModel
314 Записывает в WorldPartitionEditorModule значение FModuleManager::GetModulePtr<IWorldPartitionEditorModule>("WorldPartitionEditor")
317 Вызывает FSceneOutlinerDelegates::Get().OnComponentsUpdated.AddRaw(this, &FObjectMixerOutlinerMode::OnComponentsUpdated)
319 Вызывает GEngine->OnLevelActorDeleted().AddRaw(this, &FObjectMixerOutlinerMode::OnLevelActorDeleted)
321 Вызывает GEditor->OnSelectUnloadedActorsEvent().AddRaw(this, &FObjectMixerOutlinerMode::OnSelectUnloadedActors)
323 Вызывает UActorEditorContextSubsystem::Get()->OnActorEditorContextSubsystemChanged().AddRaw(this, &FObjectMixerOutlinerMode::OnActorEditorContextSubsystemChanged)
325 Вызывает FEditorDelegates::OnEditCutActorsBegin.AddRaw(this, &FObjectMixerOutlinerMode::OnEditCutActorsBegin)
326 Вызывает FEditorDelegates::OnEditCutActorsEnd.AddRaw(this, &FObjectMixerOutlinerMode::OnEditCutActorsEnd)
327 Вызывает FEditorDelegates::OnEditCopyActorsBegin.AddRaw(this, &FObjectMixerOutlinerMode::OnEditCopyActorsBegin)
328 Вызывает FEditorDelegates::OnEditCopyActorsEnd.AddRaw(this, &FObjectMixerOutlinerMode::OnEditCopyActorsEnd)
329 Вызывает FEditorDelegates::OnEditPasteActorsBegin.AddRaw(this, &FObjectMixerOutlinerMode::OnEditPasteActorsBegin)
330 Вызывает FEditorDelegates::OnEditPasteActorsEnd.AddRaw(this, &FObjectMixerOutlinerMode::OnEditPasteActorsEnd)
331 Вызывает FEditorDelegates::OnDuplicateActorsBegin.AddRaw(this, &FObjectMixerOutlinerMode::OnDuplicateActorsBegin)
332 Вызывает FEditorDelegates::OnDuplicateActorsEnd.AddRaw(this, &FObjectMixerOutlinerMode::OnDuplicateActorsEnd)
333 Вызывает FEditorDelegates::OnDeleteActorsBegin.AddRaw(this, &FObjectMixerOutlinerMode::OnDeleteActorsBegin)
334 Вызывает FEditorDelegates::OnDeleteActorsEnd.AddRaw(this, &FObjectMixerOutlinerMode::OnDeleteActorsEnd)
336 Вызывает UObjectMixerOutlinerModeEditorConfig::Initialize()
337 Вызывает GetMutableDefault<UObjectMixerOutlinerModeEditorConfig>()->LoadEditorConfig()
340 Объявляет — const FObjectMixerOutlinerModeConfig* SavedSettings = GetMutableConfig();
343 Объявляет — FObjectMixerOutlinerModeConfig LocalSettings;
346 Если (SavedSettings)
348   Записывает в LocalSettings значение *SavedSettings
352 Объявляет — FSceneOutlinerFilterInfo ShowOnlySelectedActorsInfo( LOCTEXT("ToggleShowOnlySelected", "Only Selected"), LOCTEXT("ToggleShowOnlySelectedToolTip", "When enabled, only displays actors that are currently selected."), LocalSettings.bShowOnlySelectedActors, FCreateSceneOutlinerFilter::CreateStatic(&FObjectMixerOutlinerMode::CreateShowOnlySelectedActorsFilter) );
358 Вызывает ShowOnlySelectedActorsInfo.OnToggle().AddLambda([this](bool bIsActive) { FObjectMixerOutlinerModeConfig* Settings = GetMutableConfig(); if(Settings) { Settings->bShowOnlySelectedActors = bIsActive; SaveConfig(); } })
367 Вызывает FilterInfoMap.Add(TEXT("ShowOnlySelectedActors"), ShowOnlySelectedActorsInfo)
369 Объявляет — FSceneOutlinerFilterInfo HideTemporaryActorsInfo( LOCTEXT("ToggleHideTemporaryActors", "Hide Temporary Actors"), LOCTEXT("ToggleHideTemporaryActorsToolTip", "When enabled, hides temporary/run-time Actors."), LocalSettings.bHideTemporaryActors, FCreateSceneOutlinerFilter::CreateStatic(&FObjectMixerOutlinerMode::CreateHideTemporaryActorsFilter) );
375 Вызывает HideTemporaryActorsInfo.OnToggle().AddLambda([this](bool bIsActive) { FObjectMixerOutlinerModeConfig* Settings = GetMutableConfig(); if(Settings) { Settings->bHideTemporaryActors = bIsActive; SaveConfig(); } })
384 Вызывает FilterInfoMap.Add(TEXT("HideTemporaryActors"), HideTemporaryActorsInfo)
386 Объявляет — FSceneOutlinerFilterInfo OnlyCurrentLevelInfo( LOCTEXT("ToggleShowOnlyCurrentLevel", "Only in Current Level"), LOCTEXT("ToggleShowOnlyCurrentLevelToolTip", "When enabled, only shows Actors that are in the Current Level."), LocalSettings.bShowOnlyActorsInCurrentLevel, FCreateSceneOutlinerFilter::CreateStatic(&FObjectMixerOutlinerMode::CreateIsInCurrentLevelFilter) );
392 Вызывает OnlyCurrentLevelInfo.OnToggle().AddLambda([this](bool bIsActive) { FObjectMixerOutlinerModeConfig* Settings = GetMutableConfig(); if(Settings) { Settings->bShowOnlyActorsInCurrentLevel = bIsActive; SaveConfig(); } })
401 Вызывает FilterInfoMap.Add(TEXT("ShowOnlyCurrentLevel"), OnlyCurrentLevelInfo)
403 Объявляет — FSceneOutlinerFilterInfo OnlyCurrentDataLayersInfo( LOCTEXT("ToggleShowOnlyCurrentDataLayers", "Only in any Current Data Layers"), LOCTEXT("ToggleShowOnlyCurrentDataLayersToolTip", "When enabled, only shows Actors that are in any Current Data Layers."), LocalSettings.bShowOnlyActorsInCurrentDataLayers, FCreateSceneOutlinerFilter::CreateStatic(&FObjectMixerOutlinerMode::CreateIsInCurrentDataLayersFilter) );
409 Вызывает OnlyCurrentDataLayersInfo.OnToggle().AddLambda([this](bool bIsActive) { FObjectMixerOutlinerModeConfig* Settings = GetMutableConfig(); if (Settings) { Settings->bShowOnlyActorsInCurrentDataLayers = bIsActive; SaveConfig(); } })
418 Вызывает FilterInfoMap.Add(TEXT("ShowOnlyCurrentDataLayers"), OnlyCurrentDataLayersInfo)
421 Вызывает SceneOutliner->AddFilter(MakeShared<FActorDescFilter>(FActorDescTreeItem::FFilterPredicate::CreateLambda([this](const FWorldPartitionActorDescInstance* ActorDescInstance) { FObjectMixerOutlinerModeConfig* Settings = GetMutableConfig(); if (Settings && Settings->bShowOnlyActorsInCurrentDataLayers) { return true; } return true; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
431 Объявляет — FSceneOutlinerFilterInfo OnlyCurrentContentBundleInfo( LOCTEXT("ToggleShowOnlyCurrentContentBundle", "Only in Current Content Bundle"), LOCTEXT("ToggleShowOnlyCurrentContentBundleToolTip", "When enabled, only shows Actors that are in the Current Content Bundle."), LocalSettings.bShowOnlyActorsInCurrentContentBundle, FCreateSceneOutlinerFilter::CreateRaw(this, &FObjectMixerOutlinerMode::CreateIsInCurrentContentBundleFilter) );
437 Вызывает OnlyCurrentContentBundleInfo.OnToggle().AddLambda([this](bool bIsActive) { FObjectMixerOutlinerModeConfig* Settings = GetMutableConfig(); if (Settings) { Settings->bShowOnlyActorsInCurrentContentBundle = bIsActive; SaveConfig(); } })
446 Вызывает FilterInfoMap.Add(TEXT("ShowOnlyCurrentContentBundle"), OnlyCurrentContentBundleInfo)
449 Вызывает SceneOutliner->AddFilter(MakeShared<FActorDescFilter>(FActorDescTreeItem::FFilterPredicate::CreateLambda([this](const FWorldPartitionActorDescInstance* ActorDescInstance) { FObjectMixerOutlinerModeConfig* Settings = GetMutableConfig(); if (Settings && Settings->bShowOnlyActorsInCurrentContentBundle) { if (!WorldPartitionEditorModule || !WorldPartitionEditorModule->IsEditingContentBundle()) { return true; } return ActorDescInstance->GetContentBundleGuid().IsValid() && WorldPartitionEditorModule->IsEditingContentBundle(ActorDescInstance->GetContentBundleGuid()); } return true; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
464 Записывает в bHideLevelInstanceHierarchy значение LocalSettings.bHideLevelInstanceHierarchy
465 Объявляет — FSceneOutlinerFilterInfo HideLevelInstancesInfo( LOCTEXT("ToggleHideLevelInstanceContent", "Hide Level Instance Content"), LOCTEXT("ToggleHideLevelInstancesToolTip", "When enabled, hides all level instance content."), LocalSettings.bHideLevelInstanceHierarchy, FCreateSceneOutlinerFilter::CreateStatic(&FObjectMixerOutlinerMode::CreateHideLevelInstancesFilter) );
471 Вызывает HideLevelInstancesInfo.OnToggle().AddLambda([this](bool bIsActive) { FObjectMixerOutlinerModeConfig* Settings = GetMutableConfig(); if(Settings) { Settings->bHideLevelInstanceHierarchy = bHideLevelInstanceHierarchy = bIsActive; SaveConfig(); } if (auto ActorHierarchy = StaticCast<FObjectMixerOutlinerHierarchy*>(Hierarchy.Get())) { ActorHierarchy->SetShowingLevelInstances(!bIsActive); } })
485 Вызывает FilterInfoMap.Add(TEXT("HideLevelInstancesFilter"), HideLevelInstancesInfo)
488 Вызывает SceneOutliner->AddFilter( MakeShared<FActorFilter>(FActorTreeItem::FFilterPredicate::CreateStatic( [](const AActor* Actor) {return true; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass, FActorTreeItem::FFilterPredicate::CreateLambda( [this](const AActor* Actor) { if (!bHideLevelInstanceHierarchy) { if (const ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>()) { // if actor has a valid parent and the parent is not being edited, // then the actor should not be selectable. if (const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(Actor)) { if (!LevelInstanceSubsystem->IsEditingLevelInstance(ParentLevelInstance)) { return false; } } } } return true; } ) ) )
516 Записывает в bAlwaysFrameSelection значение LocalSettings.bAlwaysFrameSelection
518 Вызывает SceneOutliner->AddFilter(MakeShared<FActorFilter>(FActorTreeItem::FFilterPredicate::CreateLambda([this](const AActor* Actor) { return IsActorDisplayable(Actor); }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
523 Объявляет — auto FolderPassesFilter = [this](const FFolder& InFolder, bool bInCheckHideLevelInstanceFlag) { if (ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(InFolder.GetRootObjectPtr())) { if (LevelInstance->IsEditing()) { return true; } if (bInCheckHideLevelInstanceFlag) { return !bHideLevelInstanceHierarchy; } } if (ULevel* Level = Cast<ULevel>(InFolder.GetRootObjectPtr())) { return true; } return false; };
543 Вызывает SceneOutliner->AddFilter(MakeShared<FFolderFilter>(FFolderTreeItem::FFilterPredicate::CreateLambda([FolderPassesFilter](const FFolder& InFolder) { return FolderPassesFilter(InFolder, /*bCheckHideLevelInstanceFlag*/true); }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
548 Вызывает SceneOutliner->AddInteractiveFilter(MakeShared<FFolderFilter>(FFolderTreeItem::FFilterPredicate::CreateLambda([FolderPassesFilter](const FFolder& InFolder) { return FolderPassesFilter(InFolder, /*bCheckHideLevelInstanceFlag*/false); }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
554 Вызывает SceneOutliner->AddFilter(MakeShared<FActorFilter>(FActorTreeItem::FFilterPredicate::CreateLambda([this](const AActor* Actor) { if (const TSharedPtr<FObjectMixerEditorList> ListModel = GetListModelPtr().Pin()) { const TSet<FName>& SelectedCollections = ListModel->GetSelectedCollections(); if (SelectedCollections.Num() == 0 || (SelectedCollections.Num() == 1 && SelectedCollections.Find("All"))) { // "All" collection selected return true; } for (const FName& CollectionName : SelectedCollections) { if (FObjectMixerUtils::IsObjectRefInCollection(CollectionName, Actor, ListModel)) { return true; } const AActor* Parent = Actor->GetTypedOuter<AActor>(); if (Parent && FObjectMixerUtils::IsObjectRefInCollection(CollectionName, Parent, ListModel)) { return true; } } } return false; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
585 Если (TSharedPtr<FObjectMixerEditorList> PinnedList = GetListModelPtr().Pin())
587   Если (PinnedList->GetSelectionInterface().IsValid())
589     Вызывает PinnedList->GetSelectionInterface()->OnSelectionChanged().AddRaw(this, &FObjectMixerOutlinerMode::OnEditorSelectionChanged)
593 Вызывает FEditorDelegates::MapChange.AddRaw(this, &FObjectMixerOutlinerMode::OnMapChange)
594 Вызывает FEditorDelegates::NewCurrentLevel.AddRaw(this, &FObjectMixerOutlinerMode::OnNewCurrentLevel)
596 Вызывает FCoreDelegates::OnActorLabelChanged.AddRaw(this, &FObjectMixerOutlinerMode::OnActorLabelChanged)
597 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &FObjectMixerOutlinerMode::OnObjectsReplaced)
598 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.AddRaw(this, &FObjectMixerOutlinerMode::OnPostLoadMapWithWorld)
599 Вызывает GEngine->OnLevelActorRequestRename().AddRaw(this, &FObjectMixerOutlinerMode::OnLevelActorRequestsRename)
601 Вызывает FObjectMixerOutlinerMode::Rebuild()
```

<a id="sym-176291"></a>

## FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0102

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 359 · function

```
FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0102(bool bIsActive)
```

Лямбда AST · строки 359–366

```
358 Захват лямбды — [this]
360 Объявляет — FObjectMixerOutlinerModeConfig* Settings = GetMutableConfig();
361 Если (Settings)
363   Записывает в Settings->bShowOnlySelectedActors значение bIsActive
364   Вызывает SaveConfig()
```

<a id="sym-176292"></a>

## FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0202

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 376 · function

```
FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0202(bool bIsActive)
```

Лямбда AST · строки 376–383

```
375 Захват лямбды — [this]
377 Объявляет — FObjectMixerOutlinerModeConfig* Settings = GetMutableConfig();
378 Если (Settings)
380   Записывает в Settings->bHideTemporaryActors значение bIsActive
381   Вызывает SaveConfig()
```

<a id="sym-176293"></a>

## FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0302

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 393 · function

```
FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0302(bool bIsActive)
```

Лямбда AST · строки 393–400

```
392 Захват лямбды — [this]
394 Объявляет — FObjectMixerOutlinerModeConfig* Settings = GetMutableConfig();
395 Если (Settings)
397   Записывает в Settings->bShowOnlyActorsInCurrentLevel значение bIsActive
398   Вызывает SaveConfig()
```

<a id="sym-176294"></a>

## FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0402

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 410 · function

```
FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0402(bool bIsActive)
```

Лямбда AST · строки 410–417

```
409 Захват лямбды — [this]
411 Объявляет — FObjectMixerOutlinerModeConfig* Settings = GetMutableConfig();
412 Если (Settings)
414   Записывает в Settings->bShowOnlyActorsInCurrentDataLayers значение bIsActive
415   Вызывает SaveConfig()
```

<a id="sym-176295"></a>

## FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0502

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 422 · function

```
FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0502(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 422–429

```
421 Захват лямбды — [this]
423 Объявляет — FObjectMixerOutlinerModeConfig* Settings = GetMutableConfig();
424 Если (Settings && Settings->bShowOnlyActorsInCurrentDataLayers)
426   Возвращает true
428 Возвращает true
```

<a id="sym-176296"></a>

## FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0602

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 438 · function

```
FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0602(bool bIsActive)
```

Лямбда AST · строки 438–445

```
437 Захват лямбды — [this]
439 Объявляет — FObjectMixerOutlinerModeConfig* Settings = GetMutableConfig();
440 Если (Settings)
442   Записывает в Settings->bShowOnlyActorsInCurrentContentBundle значение bIsActive
443   Вызывает SaveConfig()
```

<a id="sym-176297"></a>

## FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0702

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 450 · function

```
FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0702(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 450–462

```
449 Захват лямбды — [this]
451 Объявляет — FObjectMixerOutlinerModeConfig* Settings = GetMutableConfig();
452 Если (Settings && Settings->bShowOnlyActorsInCurrentContentBundle)
454   Если (!WorldPartitionEditorModule || !WorldPartitionEditorModule->IsEditingContentBundle())
456     Возвращает true
459   Возвращает ActorDescInstance->GetContentBundleGuid().IsValid() && WorldPartitionEditorModule->IsEditingContentBundle(ActorDescInstance->GetContentBundleGuid())
461 Возвращает true
```

<a id="sym-176298"></a>

## FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0802

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 472 · function

```
FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0802(bool bIsActive)
```

Лямбда AST · строки 472–484

```
471 Захват лямбды — [this]
473 Объявляет — FObjectMixerOutlinerModeConfig* Settings = GetMutableConfig();
474 Если (Settings)
476   Записывает в Settings->bHideLevelInstanceHierarchy значение bHideLevelInstanceHierarchy = bIsActive
477   Вызывает SaveConfig()
480 Если (auto ActorHierarchy = StaticCast<FObjectMixerOutlinerHierarchy*>(Hierarchy.Get()))
482   Вызывает ActorHierarchy->SetShowingLevelInstances(!bIsActive)
```

<a id="sym-176299"></a>

## FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0902

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 490 · function

```
FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0902(const AActor* Actor)
```

Лямбда AST · строки 490–490

```
490 Захват лямбды — []
490 Возвращает true
```

<a id="sym-176300"></a>

## FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0a02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 494 · function

```
FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0a02(const AActor* Actor)
```

Лямбда AST · строки 494–511

```
493 Захват лямбды — [this]
495 Если (!bHideLevelInstanceHierarchy)
497   Если (const ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>())
501     Если (const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(Actor))
503       Если (!LevelInstanceSubsystem->IsEditingLevelInstance(ParentLevelInstance))
505         Возвращает false
510 Возвращает true
```

<a id="sym-176301"></a>

## FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0b02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 519 · function

```
FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0b02(const AActor* Actor)
```

Лямбда AST · строки 519–521

```
518 Захват лямбды — [this]
520 Возвращает IsActorDisplayable(Actor)
```

<a id="sym-176302"></a>

## FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0c02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 524 · function

```
FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0c02(const FFolder& InFolder, bool bInCheckHideLevelInstanceFlag)
```

Лямбда AST · строки 524–541

```
523 Захват лямбды — [this]
525 Если (ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(InFolder.GetRootObjectPtr()))
527   Если (LevelInstance->IsEditing())
529     Возвращает true
531   Если (bInCheckHideLevelInstanceFlag)
533     Возвращает !bHideLevelInstanceHierarchy
536 Если (ULevel* Level = Cast<ULevel>(InFolder.GetRootObjectPtr()))
538   Возвращает true
540 Возвращает false
```

<a id="sym-176303"></a>

## FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0d02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 544 · function

```
FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0d02(const FFolder& InFolder)
```

Лямбда AST · строки 544–546

```
543 Захват лямбды — [FolderPassesFilter]
545 Возвращает FolderPassesFilter(InFolder, /*bCheckHideLevelInstanceFlag*/true)
```

<a id="sym-176304"></a>

## FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0e02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 549 · function

```
FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0e02(const FFolder& InFolder)
```

Лямбда AST · строки 549–551

```
548 Захват лямбды — [FolderPassesFilter]
550 Возвращает FolderPassesFilter(InFolder, /*bCheckHideLevelInstanceFlag*/false)
```

<a id="sym-176305"></a>

## FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0f02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 555 · function

```
FObjectMixerOutlinerMode::FObjectMixerOutlinerMode::__anondf2f8b2a0f02(const AActor* Actor)
```

Лямбда AST · строки 555–583

```
554 Захват лямбды — [this]
556 Если (const TSharedPtr<FObjectMixerEditorList> ListModel = GetListModelPtr().Pin())
558   Объявляет — const TSet<FName>& SelectedCollections = ListModel->GetSelectedCollections();
560   Если (SelectedCollections.Num() == 0 || (SelectedCollections.Num() == 1 && SelectedCollections.Find("All")))
563     Возвращает true
566   Перебор — for (const FName& CollectionName : SelectedCollections)
568     Если (FObjectMixerUtils::IsObjectRefInCollection(CollectionName, Actor, ListModel))
570       Возвращает true
573     Объявляет — const AActor* Parent = Actor->GetTypedOuter<AActor>();
575     Если (Parent && FObjectMixerUtils::IsObjectRefInCollection(CollectionName, Parent, ListModel))
577       Возвращает true
582 Возвращает false
```

<a id="sym-176306"></a>

## FObjectMixerOutlinerMode::~FObjectMixerOutlinerMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 604 · function

```
FObjectMixerOutlinerMode::~FObjectMixerOutlinerMode()
```

AST · строки 604–656

```
606 Если (RepresentingWorld.IsValid())
608   Если (UWorldPartition* const WorldPartition = RepresentingWorld->GetWorldPartition())
610     Вызывает WorldPartition->OnActorDescInstanceRemovedEvent.RemoveAll(this)
613 Вызывает FSceneOutlinerDelegates::Get().OnComponentsUpdated.RemoveAll(this)
615 Если (GEngine)
617   Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
618   Вызывает GEngine->OnLevelActorRequestRename().RemoveAll(this)
621 Если (GEditor)
623   Вызывает GEditor->OnSelectUnloadedActorsEvent().RemoveAll(this)
625   Если (UActorEditorContextSubsystem* ActorEditorContextSubsystem = UActorEditorContextSubsystem::Get())
627     Вызывает ActorEditorContextSubsystem->OnActorEditorContextSubsystemChanged().RemoveAll(this)
631 Если (TSharedPtr<FObjectMixerEditorList> PinnedList = GetListModelPtr().Pin())
633   Если (PinnedList->GetSelectionInterface().IsValid())
635     Вызывает PinnedList->GetSelectionInterface()->OnSelectionChanged().RemoveAll(this)
639 Вызывает FEditorDelegates::OnEditCutActorsBegin.RemoveAll(this)
640 Вызывает FEditorDelegates::OnEditCutActorsEnd.RemoveAll(this)
641 Вызывает FEditorDelegates::OnEditCopyActorsBegin.RemoveAll(this)
642 Вызывает FEditorDelegates::OnEditCopyActorsEnd.RemoveAll(this)
643 Вызывает FEditorDelegates::OnEditPasteActorsBegin.RemoveAll(this)
644 Вызывает FEditorDelegates::OnEditPasteActorsEnd.RemoveAll(this)
645 Вызывает FEditorDelegates::OnDuplicateActorsBegin.RemoveAll(this)
646 Вызывает FEditorDelegates::OnDuplicateActorsEnd.RemoveAll(this)
647 Вызывает FEditorDelegates::OnDeleteActorsBegin.RemoveAll(this)
648 Вызывает FEditorDelegates::OnDeleteActorsEnd.RemoveAll(this)
650 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
651 Вызывает FEditorDelegates::NewCurrentLevel.RemoveAll(this)
653 Вызывает FCoreDelegates::OnActorLabelChanged.RemoveAll(this)
654 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
655 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.RemoveAll(this)
```

<a id="sym-176307"></a>

## FObjectMixerOutlinerMode::OnMapChange

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 658 · function

```
void FObjectMixerOutlinerMode::OnMapChange(uint32 MapFlags)
```

Передаёт управление SceneOutliner->FullRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 658–662

```
661 Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-176308"></a>

## FObjectMixerOutlinerMode::OnNewCurrentLevel

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 664 · function

```
void FObjectMixerOutlinerMode::OnNewCurrentLevel()
```

Передаёт управление SceneOutliner->FullRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 664–668

```
667 Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-176309"></a>

## FObjectMixerOutlinerMode::OnEditorSelectionChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 670 · function

```
void FObjectMixerOutlinerMode::OnEditorSelectionChanged()
```

AST · строки 670–714

```
672 Если (!ShouldSyncSelectionFromEditor())
674   Завершает вызов без значения
677 Объявляет — const FSceneOutlinerFilterInfo* ShowOnlySelectedActorsFilter = FilterInfoMap.Find(TEXT("ShowOnlySelectedActors"));
680 Если (ShowOnlySelectedActorsFilter && ShowOnlySelectedActorsFilter->IsFilterActive())
682   Вызывает SceneOutliner->FullRefresh()
683   Завершает вызов без значения
687 Если (!SceneOutliner->GetIsReentrant())
689   Вызывает SceneOutliner->RefreshSelection()
692   Объявляет — const TArray<AActor*> SelectedActors = GetSelectedActorsInEditor();
693   Если (!SelectedActors.IsEmpty())
695     Если (const AActor* LastSelectedActor = SelectedActors.Last())
697       Если (FSceneOutlinerTreeItemPtr TreeItem = SceneOutliner->GetTreeItem(LastSelectedActor, false))
700         Если (bAlwaysFrameSelection)
702           Вызывает SceneOutliner->ScrollItemIntoView(TreeItem)
705       Иначе
707         Объявляет — SceneOutliner::ENewItemAction::Type Action = bAlwaysFrameSelection ? SceneOutliner::ENewItemAction::ScrollIntoView : SceneOutliner::ENewItemAction::Select;
709         Вызывает SceneOutliner->OnItemAdded(LastSelectedActor, Action)
```

<a id="sym-176310"></a>

## FObjectMixerOutlinerMode::OnLevelActorRequestsRename

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 716 · function

```
void FObjectMixerOutlinerMode::OnLevelActorRequestsRename(const AActor * Actor)
```

AST · строки 716–740

```
718 Объявляет — TWeakPtr<ILevelEditor> LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor")).GetLevelEditorInstance();
720 Если (TSharedPtr<ILevelEditor> LevelEditorPin = LevelEditor.Pin())
725   Если (SceneOutliner == LevelEditorPin->GetMostRecentlyUsedSceneOutliner().Get())
727     Объявляет — const TArray<FSceneOutlinerTreeItemPtr>& SelectedItems = SceneOutliner->GetSelectedItems();
728     Если (SelectedItems.Num() > 0)
731       Объявляет — FSceneOutlinerTreeItemPtr ItemToRename = SelectedItems[SelectedItems.Num() - 1];
732       Если (SceneOutliner->CanExecuteRenameRequest(*ItemToRename) && ItemToRename->CanInteract())
734         Вызывает SceneOutliner->SetPendingRenameItem(ItemToRename)
735         Вызывает SceneOutliner->ScrollItemIntoView(ItemToRename)
```

<a id="sym-176311"></a>

## FObjectMixerOutlinerMode::OnPostLoadMapWithWorld

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 742 · function

```
void FObjectMixerOutlinerMode::OnPostLoadMapWithWorld(UWorld * World)
```

Передаёт управление SceneOutliner->FullRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 742–745

```
744 Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-176312"></a>

## EvaluateSyncSelectionSetting

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 747 · function

```
bool EvaluateSyncSelectionSetting()
```

AST · строки 747–754

```
749 Объявляет — const bool bIsSyncSettingOn = GetDefault<UObjectMixerEditorSettings>()->bSyncSelection;
750 Объявляет — const bool bIsAltDown = FSlateApplication::Get().GetModifierKeys().IsAltDown();
753 Возвращает (bIsSyncSettingOn && !bIsAltDown) || (!bIsSyncSettingOn && bIsAltDown)
```

<a id="sym-176313"></a>

## FObjectMixerOutlinerMode::ShouldSyncSelectionToEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 756 · function

```
bool FObjectMixerOutlinerMode::ShouldSyncSelectionToEditor()
```

AST · строки 756–759

```
758 Возвращает bShouldTemporarilyForceSelectionSyncToEditor || EvaluateSyncSelectionSetting()
```

<a id="sym-176314"></a>

## FObjectMixerOutlinerMode::ShouldSyncSelectionFromEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 761 · function

```
bool FObjectMixerOutlinerMode::ShouldSyncSelectionFromEditor()
```

AST · строки 761–764

```
763 Возвращает bShouldTemporarilyForceSelectionSyncFromEditor || EvaluateSyncSelectionSetting()
```

<a id="sym-176315"></a>

## FObjectMixerOutlinerMode::SynchronizeAllSelectionsToEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 766 · function

```
void FObjectMixerOutlinerMode::SynchronizeAllSelectionsToEditor()
```

AST · строки 766–798

```
768 Объявляет — bool bAreAnyInPIE = false;
771 Вызывает SynchronizeSelectedActorDescs()
772 Объявляет — TArray<AActor*> SelectedActors = SceneOutliner->GetSelection().GetData<AActor*>(ObjectMixerOutliner::FActorSelector(this));
773 Объявляет — bool bHasActorSelectionChanged = HasActorSelectionChanged(SelectedActors, bAreAnyInPIE);
776 Объявляет — TArray<UActorComponent*> SelectedComponents = SceneOutliner->GetSelection().GetData<UActorComponent*>(ObjectMixerOutliner::FComponentSelector(this));
777 Объявляет — bool bHasComponentSelectionChanged = HasComponentSelectionChanged(SelectedComponents, bAreAnyInPIE);
780 Если (bHasActorSelectionChanged || bHasComponentSelectionChanged)
782   Объявляет — const bool bShouldActuallyTransact = !bAreAnyInPIE;
783   Объявляет — const FScopedTransaction Transaction(LOCTEXT("ClickingOnActorsAndComponents", "Clicking on Actors & Components"), bShouldActuallyTransact);
785   Если (bHasActorSelectionChanged)
787     Вызывает SelectActorsInEditor(SelectedActors, true, true)
790   Если (bHasComponentSelectionChanged)
792     Вызывает SelectComponentsInEditor(SelectedComponents, true, true)
796 Объявляет — TArray<UObject*> SelectedObjects = SceneOutliner->GetSelection().GetData<UObject*>(ObjectMixerOutliner::FObjectSelector());
797 Вызывает SelectSubObjectsInEditor(SelectedObjects, true, true)
```

<a id="sym-176316"></a>

## FObjectMixerOutlinerMode::HasActorSelectionChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 800 · function

```
bool FObjectMixerOutlinerMode::HasActorSelectionChanged(TArray<AActor * > & OutSelectedActors,bool & bOutAreAnyInPIE)
```

AST · строки 800–850

```
802 Объявляет — TArray<AActor*> EditorSelectedActors = GetSelectedActorsInEditor();
804 Объявляет — bool bHasSelectionChanged = false;
805 Перебор — for (AActor* Actor : OutSelectedActors)
807   Если (!bOutAreAnyInPIE && Actor && Actor->GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor))
809     Записывает в bOutAreAnyInPIE значение true
811   Если (!EditorSelectedActors.Contains(Actor))
813     Записывает в bHasSelectionChanged значение true
814     Выходит из ближайшего цикла или switch — break;
818 Перебор — for (AActor* Actor : EditorSelectedActors)
820   Если (!bOutAreAnyInPIE && Actor->GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor))
822     Записывает в bOutAreAnyInPIE значение true
824   Если (!OutSelectedActors.Contains(Actor))
827     Записывает в bHasSelectionChanged значение true
830     Объявляет — const AGroupActor* DeselectedGroupActor = Cast<AGroupActor>(Actor);
831     Если (DeselectedGroupActor)
833       Объявляет — TArray<AActor*> GroupActors;
834       Вызывает DeselectedGroupActor->GetGroupActors(GroupActors)
836       Перебор — for (auto* GroupActor : GroupActors)
838         Вызывает OutSelectedActors.Remove(GroupActor)
843   Если (bHasSelectionChanged)
845     Выходит из ближайшего цикла или switch — break;
849 Возвращает bHasSelectionChanged
```

<a id="sym-176317"></a>

## FObjectMixerOutlinerMode::HasComponentSelectionChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 852 · function

```
bool FObjectMixerOutlinerMode::HasComponentSelectionChanged(TArray<UActorComponent * > & OutSelectedComponents,bool & bOutAreAnyInPIE)
```

AST · строки 852–885

```
854 Объявляет — TArray<UActorComponent*> EditorSelectedComponents = GetSelectedComponentsInEditor();
856 Объявляет — bool bHasSelectionChanged = false;
857 Перебор — for (UActorComponent* Component : OutSelectedComponents)
859   Если (!bOutAreAnyInPIE && Component && Component->GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor))
861     Записывает в bOutAreAnyInPIE значение true
863   Если (!EditorSelectedComponents.Contains(Component))
865     Записывает в bHasSelectionChanged значение true
866     Выходит из ближайшего цикла или switch — break;
870 Перебор — for (UActorComponent* Component : EditorSelectedComponents)
872   Если (!bOutAreAnyInPIE && Component->GetPackage()->HasAnyPackageFlags(PKG_PlayInEditor))
874     Записывает в bOutAreAnyInPIE значение true
876   Если (!OutSelectedComponents.Contains(Component))
879     Записывает в bHasSelectionChanged значение true
880     Выходит из ближайшего цикла или switch — break;
884 Возвращает bHasSelectionChanged
```

<a id="sym-176318"></a>

## FObjectMixerOutlinerMode::SelectActorsInEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 887 · function

```
void FObjectMixerOutlinerMode::SelectActorsInEditor(const TArray<AActor * > & InSelectedActors,bool bShouldSelect,bool bSelectEvenIfHidden)
```

AST · строки 887–896

```
889 Если (TSharedPtr<FObjectMixerEditorList> PinnedList = GetListModelPtr().Pin())
891   Если (PinnedList->GetSelectionInterface().IsValid())
893     Вызывает PinnedList->GetSelectionInterface()->SelectActors(InSelectedActors, bShouldSelect, bSelectEvenIfHidden)
```

<a id="sym-176319"></a>

## FObjectMixerOutlinerMode::SelectComponentsInEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 898 · function

```
void FObjectMixerOutlinerMode::SelectComponentsInEditor(const TArray<UActorComponent * > & InSelectedComponents,bool bShouldSelect,bool bSelectEvenIfHidden)
```

AST · строки 898–907

```
900 Если (TSharedPtr<FObjectMixerEditorList> PinnedList = GetListModelPtr().Pin())
902   Если (PinnedList->GetSelectionInterface().IsValid())
904     Вызывает PinnedList->GetSelectionInterface()->SelectComponents(InSelectedComponents, bShouldSelect, bSelectEvenIfHidden)
```

<a id="sym-176320"></a>

## FObjectMixerOutlinerMode::SelectSubObjectsInEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 909 · function

```
void FObjectMixerOutlinerMode::SelectSubObjectsInEditor(const TArray<UObject * > & InSelectedSubObjects,bool bShouldSelect,bool bSelectEvenIfHidden)
```

AST · строки 909–918

```
911 Если (TSharedPtr<FObjectMixerEditorList> PinnedList = GetListModelPtr().Pin())
913   Если (PinnedList->GetSelectionInterface().IsValid())
915     Вызывает PinnedList->GetSelectionInterface()->SelectSubObjects(InSelectedSubObjects, bShouldSelect, bSelectEvenIfHidden)
```

<a id="sym-176321"></a>

## FObjectMixerOutlinerMode::SelectActorsInMixer

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 920 · function

```
void FObjectMixerOutlinerMode::SelectActorsInMixer(const TArray<AActor * > & InSelectedActors,bool bShouldSelect,bool bSelectEvenIfHidden)
```

AST · строки 920–942

```
922 Объявляет — TArray<FSceneOutlinerTreeItemPtr> ItemsToSelect;
923 Вызывает ItemsToSelect.Reserve(InSelectedActors.Num())
925 Вызывает Algo::TransformIf(InSelectedActors, ItemsToSelect, [this, bSelectEvenIfHidden](AActor* Actor) -> bool { if (const FSceneOutlinerTreeItemPtr& Item = SceneOutliner->GetTreeItem(Actor)) { return bSelectEvenIfHidden || !Item->Flags.bIsFilteredOut; } return false; }, [this](AActor* Actor) -> FSceneOutlinerTreeItemPtr { return SceneOutliner->GetTreeItem(Actor); } )
941 Вызывает SceneOutliner->SetItemSelection(ItemsToSelect, bShouldSelect)
```

<a id="sym-176322"></a>

## FObjectMixerOutlinerMode::SelectActorsInMixer::__anondf2f8b2a1002

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 927 · function

```
bool FObjectMixerOutlinerMode::SelectActorsInMixer::__anondf2f8b2a1002(AActor* Actor)
```

Лямбда AST · строки 927–934

```
926 Захват лямбды — [this, bSelectEvenIfHidden]
928 Если (const FSceneOutlinerTreeItemPtr& Item = SceneOutliner->GetTreeItem(Actor))
930   Возвращает bSelectEvenIfHidden || !Item->Flags.bIsFilteredOut
933 Возвращает false
```

<a id="sym-176323"></a>

## FObjectMixerOutlinerMode::SelectActorsInMixer::__anondf2f8b2a1102

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 936 · function

```
FSceneOutlinerTreeItemPtr FObjectMixerOutlinerMode::SelectActorsInMixer::__anondf2f8b2a1102(AActor* Actor)
```

Лямбда AST · строки 936–938

```
935 Захват лямбды — [this]
937 Возвращает SceneOutliner->GetTreeItem(Actor)
```

<a id="sym-176324"></a>

## FObjectMixerOutlinerMode::SelectComponentsInMixer

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 944 · function

```
void FObjectMixerOutlinerMode::SelectComponentsInMixer(const TArray<UActorComponent * > & InSelectedComponents,bool bShouldSelect,bool bSelectEvenIfHidden)
```

AST · строки 944–966

```
946 Объявляет — TArray<FSceneOutlinerTreeItemPtr> ItemsToSelect;
947 Вызывает ItemsToSelect.Reserve(InSelectedComponents.Num())
949 Вызывает Algo::TransformIf(InSelectedComponents, ItemsToSelect, [this, bSelectEvenIfHidden](UActorComponent* Component) -> bool { if (const FSceneOutlinerTreeItemPtr& Item = SceneOutliner->GetTreeItem(Component)) { return bSelectEvenIfHidden || !Item->Flags.bIsFilteredOut; } return false; }, [this](UActorComponent* Component) -> FSceneOutlinerTreeItemPtr { return SceneOutliner->GetTreeItem(Component); } )
965 Вызывает SceneOutliner->SetItemSelection(ItemsToSelect, bShouldSelect)
```

<a id="sym-176325"></a>

## FObjectMixerOutlinerMode::SelectComponentsInMixer::__anondf2f8b2a1202

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 951 · function

```
bool FObjectMixerOutlinerMode::SelectComponentsInMixer::__anondf2f8b2a1202(UActorComponent* Component)
```

Лямбда AST · строки 951–958

```
950 Захват лямбды — [this, bSelectEvenIfHidden]
952 Если (const FSceneOutlinerTreeItemPtr& Item = SceneOutliner->GetTreeItem(Component))
954   Возвращает bSelectEvenIfHidden || !Item->Flags.bIsFilteredOut
957 Возвращает false
```

<a id="sym-176326"></a>

## FObjectMixerOutlinerMode::SelectComponentsInMixer::__anondf2f8b2a1302

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 960 · function

```
FSceneOutlinerTreeItemPtr FObjectMixerOutlinerMode::SelectComponentsInMixer::__anondf2f8b2a1302(UActorComponent* Component)
```

Лямбда AST · строки 960–962

```
959 Захват лямбды — [this]
961 Возвращает SceneOutliner->GetTreeItem(Component)
```

<a id="sym-176327"></a>

## FObjectMixerOutlinerMode::GetSelectedActorsInEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 968 · function

```
TArray<AActor * > FObjectMixerOutlinerMode::GetSelectedActorsInEditor() const
```

AST · строки 968–979

```
970 Если (TSharedPtr<FObjectMixerEditorList> PinnedList = GetListModelPtr().Pin())
972   Если (PinnedList->GetSelectionInterface().IsValid())
974     Возвращает PinnedList->GetSelectionInterface()->GetSelectedActors()
978 Возвращает TArray<AActor*>()
```

<a id="sym-176328"></a>

## FObjectMixerOutlinerMode::GetSelectedComponentsInEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 981 · function

```
TArray<UActorComponent * > FObjectMixerOutlinerMode::GetSelectedComponentsInEditor() const
```

AST · строки 981–992

```
983 Если (TSharedPtr<FObjectMixerEditorList> PinnedList = GetListModelPtr().Pin())
985   Если (PinnedList->GetSelectionInterface().IsValid())
987     Возвращает PinnedList->GetSelectionInterface()->GetSelectedComponents()
991 Возвращает TArray<UActorComponent*>()
```

<a id="sym-176329"></a>

## FObjectMixerOutlinerMode::GetSelectedSubObjectsInEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 994 · function

```
TArray<UObject * > FObjectMixerOutlinerMode::GetSelectedSubObjectsInEditor() const
```

AST · строки 994–1005

```
996 Если (TSharedPtr<FObjectMixerEditorList> PinnedList = GetListModelPtr().Pin())
998   Если (PinnedList->GetSelectionInterface().IsValid())
1000     Возвращает PinnedList->GetSelectionInterface()->GetSelectedSubObjects()
1004 Возвращает TArray<UObject*>()
```

<a id="sym-176330"></a>

## FObjectMixerOutlinerMode::GetIsObjectOfFilteredClass

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1007 · function

```
bool FObjectMixerOutlinerMode::GetIsObjectOfFilteredClass(const UObject * Object) const
```

AST · строки 1007–1021

```
1009 Если (IsValid(Object))
1011   Перебор — for (UClass* Class : GetListModelPtr().Pin()->ObjectClassesToFilterCache)
1013     Если (Object->IsA(Class))
1015       Возвращает true
1020 Возвращает false
```

<a id="sym-176331"></a>

## FObjectMixerOutlinerMode::OnActorLabelChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1023 · function

```
void FObjectMixerOutlinerMode::OnActorLabelChanged(AActor * ChangedActor)
```

AST · строки 1023–1066

```
1025 Если (!ensure(ChangedActor))
1027   Завершает вызов без значения
1030 Если (!IsActorDisplayable(ChangedActor) || RepresentingWorld.Get() != ChangedActor->GetWorld())
1032   Завершает вызов без значения
1036 Если (GetIsObjectOfFilteredClass(ChangedActor))
1039   Если (FSceneOutlinerTreeItemPtr Item = CreateItemFor<FObjectMixerEditorListRowActor>( FObjectMixerEditorListRowActor(ChangedActor, GetSceneOutliner()), true))
1042     Вызывает SceneOutliner->OnItemLabelChanged(Item)
1045 Иначе
1045   Если (const UObjectMixerObjectFilter* Filter = GetListModelPtr().Pin()->GetMainObjectFilterInstance())
1048     Объявляет — const TSet<TWeakObjectPtr<AActor>> ApplicableActorsCopy = ApplicableActors;
1049     Перебор — for (TWeakObjectPtr<AActor> ApplicableActor : ApplicableActorsCopy)
1051       Если (!ApplicableActor.IsValid())
1053         Переходит к следующей итерации — continue;
1056       Если (Filter->IsActorAssociated(ApplicableActor.Get(), ChangedActor))
1058         Если (FSceneOutlinerTreeItemPtr Item = CreateItemFor<FObjectMixerEditorListRowActor>( FObjectMixerEditorListRowActor(ChangedActor, GetSceneOutliner(), FText::GetEmpty(), ApplicableActor.Get()), true))
1061           Вызывает SceneOutliner->OnItemLabelChanged(Item)
```

<a id="sym-176332"></a>

## FObjectMixerOutlinerMode::OnObjectsReplaced

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1068 · function

```
void FObjectMixerOutlinerMode::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 1068–1088

```
1070 Перебор — for (const TPair<UObject*, UObject*>& Pair : ReplacementMap)
1072   Объявляет — AActor* Actor = Cast<AActor>(Pair.Value);
1073   Если (Actor && RepresentingWorld.Get() == Actor->GetWorld() && IsActorDisplayable(Actor))
1075     Если (FSceneOutlinerTreeItemPtr Item = CreateItemFor<FObjectMixerEditorListRowActor>( FObjectMixerEditorListRowActor(Actor, GetSceneOutliner()), true))
1078       Вызывает SceneOutliner->OnItemLabelChanged(Item)
1082   Объявляет — const int32 SelectionIndex = SelectedIDs.IndexOfByKey(Pair.Key);
1083   Если (SelectionIndex != INDEX_NONE)
1085     Записывает в SelectedIDs[SelectionIndex] значение Pair.Value
```

<a id="sym-176333"></a>

## FObjectMixerOutlinerMode::GetRepresentingWorld

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1090 · function

```
UWorld * FObjectMixerOutlinerMode::GetRepresentingWorld()
```

AST · строки 1090–1159

```
1094 Записывает в RepresentingWorld значение nullptr
1097 Если (SpecifiedWorldToDisplay.IsValid())
1099   Записывает в RepresentingWorld значение SpecifiedWorldToDisplay.Get()
1104 Если (!RepresentingWorld.IsValid() && UserChosenWorld.IsValid())
1106   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
1108     Если (UserChosenWorld.Get() == Context.World())
1110       Записывает в RepresentingWorld значение UserChosenWorld.Get()
1111       Выходит из ближайшего цикла или switch — break;
1117 Если (!RepresentingWorld.IsValid())
1120   Объявляет — int32 LowestPIEInstanceSeen = MAX_int32;
1121   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
1123     Объявляет — UWorld* World = Context.World();
1124     Если (World && Context.WorldType == EWorldType::PIE)
1126       Если (World->GetNetMode() == NM_Standalone)
1128         Записывает в RepresentingWorld значение World
1129         Выходит из ближайшего цикла или switch — break;
1131       Иначе
1131         Если ((World->GetNetMode() == ENetMode(GSceneOutlinerAutoRepresentingWorldNetModeForObjectMixer)) && (Context.PIEInstance < LowestPIEInstanceSeen))
1133           Записывает в RepresentingWorld значение World
1134           Записывает в LowestPIEInstanceSeen значение Context.PIEInstance
1140 Если (RepresentingWorld == nullptr)
1144   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
1146     Если (Context.WorldType == EWorldType::PIE)
1148       Записывает в RepresentingWorld значение Context.World()
1149       Выходит из ближайшего цикла или switch — break;
1151     Иначе
1151       Если (Context.WorldType == EWorldType::Editor)
1153         Записывает в RepresentingWorld значение Context.World()
1158 Возвращает RepresentingWorld.Get()
```

<a id="sym-176334"></a>

## FObjectMixerOutlinerMode::CreateHierarchy

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1161 · function

```
TUniquePtr<ISceneOutlinerHierarchy> FObjectMixerOutlinerMode::CreateHierarchy()
```

AST · строки 1161–1171

```
1163 Объявляет — TUniquePtr<FObjectMixerOutlinerHierarchy> OutlinerHierarchy = FObjectMixerOutlinerHierarchy::Create(this, RepresentingWorld);
1164 Вызывает OutlinerHierarchy->SetShowingComponents(!bHideComponents)
1165 Вызывает OutlinerHierarchy->SetShowingOnlyActorWithValidComponents(!bHideComponents && bHideActorWithNoComponent)
1166 Вызывает OutlinerHierarchy->SetShowingLevelInstances(!bHideLevelInstanceHierarchy)
1167 Вызывает OutlinerHierarchy->SetShowingUnloadedActors(!bHideUnloadedActors)
1168 Вызывает OutlinerHierarchy->SetShowingEmptyFolders(!bHideEmptyFolders)
1170 Возвращает OutlinerHierarchy
```

<a id="sym-176335"></a>

## FObjectMixerOutlinerMode::Rebuild

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1173 · function

```
void FObjectMixerOutlinerMode::Rebuild()
```

AST · строки 1173–1202

```
1176 Если (RepresentingWorld.IsValid())
1178   Если (UWorldPartition* const WorldPartition = RepresentingWorld->GetWorldPartition())
1180     Вызывает WorldPartition->OnActorDescInstanceRemovedEvent.RemoveAll(this)
1184 Вызывает GetRepresentingWorld()
1185 Записывает в Hierarchy значение CreateHierarchy()
1187 Записывает в FilteredActorCount значение 0
1188 Записывает в FilteredUnloadedActorCount значение 0
1189 Вызывает ApplicableUnloadedActors.Empty()
1190 Вызывает ApplicableActors.Empty()
1192 Записывает в bRepresentingWorldGameWorld значение RepresentingWorld.IsValid() && RepresentingWorld->IsGameWorld()
1193 Записывает в bRepresentingWorldPartitionedWorld значение RepresentingWorld.IsValid() && RepresentingWorld->IsPartitionedWorld()
1195 Если (bRepresentingWorldPartitionedWorld)
1197   Объявляет — UWorldPartition* const WorldPartition = RepresentingWorld->GetWorldPartition();
1198   Вызывает WorldPartition->OnActorDescInstanceRemovedEvent.AddRaw(this, &FObjectMixerOutlinerMode::OnActorDescInstanceRemoved)
1201 Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-176336"></a>

## FObjectMixerOutlinerMode::GetTypeSortPriority

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1204 · function

```
int32 FObjectMixerOutlinerMode::GetTypeSortPriority(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 1204–1224

```
1206 Если (Item.IsA<FWorldTreeItem>())
1208   Возвращает EItemSortOrder::World
1210 Иначе
1210   Если (Item.IsA<FLevelTreeItem>())
1212     Возвращает EItemSortOrder::Level
1214   Иначе
1214     Если (Item.IsA<FFolderTreeItem>())
1216       Возвращает EItemSortOrder::Folder
1218     Иначе
1218       Если (Item.IsA<FActorTreeItem>() || Item.IsA<FComponentTreeItem>() || Item.IsA<FActorDescTreeItem>())
1220         Возвращает EItemSortOrder::Actor
1223 Возвращает 40
```

<a id="sym-176337"></a>

## FObjectMixerOutlinerMode::GetStatusText

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1226 · function

```
FText FObjectMixerOutlinerMode::GetStatusText() const
```

AST · строки 1226–1267

```
1228 Если (!RepresentingWorld.IsValid())
1230   Возвращает FText()
1234 Объявляет — const int32 TotalActorCount = ApplicableActors.Num() + ApplicableUnloadedActors.Num();
1235 Объявляет — const int32 SelectedActorCount = SceneOutliner->GetSelection().Num<FActorTreeItem, FActorDescTreeItem>();
1237 Если (!SceneOutliner->IsTextFilterActive())
1239   Если (SelectedActorCount == 0)
1241     Если (bRepresentingWorldPartitionedWorld)
1243       Возвращает FText::Format(LOCTEXT("ShowingAllLoadedActorsFmt", "{0} actors ({1} loaded)"), FText::AsNumber(FilteredActorCount), FText::AsNumber(FilteredActorCount - FilteredUnloadedActorCount))
1245     Иначе
1247       Возвращает FText::Format(LOCTEXT("ShowingAllActorsFmt", "{0} actors"), FText::AsNumber(FilteredActorCount))
1250   Иначе
1252     Возвращает FText::Format(LOCTEXT("ShowingAllActorsSelectedFmt", "{0} actors ({1} selected)"), FText::AsNumber(FilteredActorCount), FText::AsNumber(SelectedActorCount))
1255 Иначе
1255   Если (SceneOutliner->IsTextFilterActive() && FilteredActorCount == 0)
1257     Возвращает FText::Format(LOCTEXT("ShowingNoActorsFmt", "No matching actors ({0} total)"), FText::AsNumber(TotalActorCount))
1259   Иначе
1259     Если (SelectedActorCount != 0)
1261       Возвращает FText::Format(LOCTEXT("ShowingOnlySomeActorsSelectedFmt", "Showing {0} of {1} actors ({2} selected)"), FText::AsNumber(FilteredActorCount), FText::AsNumber(TotalActorCount), FText::AsNumber(SelectedActorCount))
1263     Иначе
1265       Возвращает FText::Format(LOCTEXT("ShowingOnlySomeActorsFmt", "Showing {0} of {1} actors"), FText::AsNumber(FilteredActorCount), FText::AsNumber(TotalActorCount))
```

<a id="sym-176338"></a>

## FObjectMixerOutlinerMode::GetStatusTextColor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1269 · function

```
FSlateColor FObjectMixerOutlinerMode::GetStatusTextColor() const
```

AST · строки 1269–1283

```
1271 Если (!SceneOutliner->IsTextFilterActive())
1273   Возвращает FSlateColor::UseForeground()
1275 Иначе
1275   Если (FilteredActorCount == 0)
1277     Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentRed")
1279   Иначе
1281     Возвращает FAppStyle::Get().GetSlateColor("Colors.AccentGreen")
```

<a id="sym-176339"></a>

## FObjectMixerOutlinerMode::OnActorEditorContextSubsystemChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1285 · function

```
void FObjectMixerOutlinerMode::OnActorEditorContextSubsystemChanged()
```

Передаёт управление SceneOutliner->FullRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1285–1288

```
1287 Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-176340"></a>

## FObjectMixerOutlinerMode::OnToggleAlwaysFrameSelection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1290 · function

```
void FObjectMixerOutlinerMode::OnToggleAlwaysFrameSelection()
```

AST · строки 1290–1300

```
1292 Записывает в bAlwaysFrameSelection значение !bAlwaysFrameSelection
1294 Объявляет — FObjectMixerOutlinerModeConfig* Settings = GetMutableConfig();
1295 Если (Settings)
1297   Записывает в Settings->bAlwaysFrameSelection значение bAlwaysFrameSelection
1298   Вызывает SaveConfig()
```

<a id="sym-176341"></a>

## FObjectMixerOutlinerMode::ShouldAlwaysFrameSelection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1302 · function

```
bool FObjectMixerOutlinerMode::ShouldAlwaysFrameSelection()
```

AST · строки 1302–1305

```
1304 Возвращает bAlwaysFrameSelection
```

<a id="sym-176342"></a>

## IsBlueprintFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1307 · function

```
bool IsBlueprintFilter(const FAssetData & BlueprintClassData)
```

AST · строки 1307–1320

```
1309 Объявляет — UClass* BlueprintFilterClass = UObjectMixerBlueprintObjectFilter::StaticClass();
1311 Объявляет — const FString NativeParentClassPath = BlueprintClassData.GetTagValueRef<FString>(FBlueprintTags::NativeParentClassPath);
1312 Объявляет — const FSoftClassPath ClassPath(NativeParentClassPath);
1314 Объявляет — UClass* NativeParentClass = ClassPath.ResolveClass();
1315 Объявляет — const bool bInheritsFromBlueprintFilter = NativeParentClass // Class may have been removed, or renamed and not correctly redirected && (NativeParentClass == BlueprintFilterClass || NativeParentClass->IsChildOf(BlueprintFilterClass));
1319 Возвращает bInheritsFromBlueprintFilter
```

<a id="sym-176343"></a>

## FObjectMixerOutlinerMode::OnGenerateFilterClassMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1322 · function

```
TSharedRef<SWidget> FObjectMixerOutlinerMode::OnGenerateFilterClassMenu()
```

AST · строки 1322–1477

```
1324 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
1326 Объявляет — TSharedRef<SBox> OuterBox = SNew(SBox) .Padding(8) [ VerticalBox ];
1334 Объявляет — TArray<UClass*> DerivedClasses;
1335 Вызывает GetDerivedClasses(UObjectMixerObjectFilter::StaticClass(), DerivedClasses, true)
1337 Вызывает DerivedClasses.Remove(UObjectMixerObjectFilter::StaticClass())
1338 Вызывает DerivedClasses.Remove(UObjectMixerBlueprintObjectFilter::StaticClass())
1340 Объявляет — TArray<FAssetClassMap> AssetClassMaps;
1342 Перебор — for (UClass* Class : DerivedClasses)
1344   Вызывает AssetClassMaps.Add({Class})
1348 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked< FAssetRegistryModule >(FName("AssetRegistry"));
1349 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
1351 Объявляет — TArray< FAssetData > Assets;
1352 Вызывает AssetRegistry.GetAssetsByClass(UBlueprint::StaticClass()->GetClassPathName(), Assets)
1353 Перебор — for (const FAssetData& Asset : Assets)
1355   Если (IsBlueprintFilter(Asset))
1357     Если (const UBlueprint* BlueprintAsset = Cast<UBlueprint>(Asset.GetAsset()))
1359       Объявляет — UClass* LoadedClass = BlueprintAsset->GeneratedClass;
1360       Если (ensure(LoadedClass && BlueprintAsset->ParentClass))
1362         Если (FAssetClassMap* Match = Algo::FindByPredicate( AssetClassMaps, [LoadedClass](const FAssetClassMap& ClassMap) { return ClassMap.Class == LoadedClass; }))
1369           Записывает в Match->AssetData значение Asset
1371         Иначе
1373           Вызывает AssetClassMaps.Add({LoadedClass, Asset})
1380 Если (AssetClassMaps.Num())
1382   Вызывает check(GetListModelPtr().IsValid())
1384   Вызывает AssetClassMaps.Sort([](const FAssetClassMap& A, const FAssetClassMap& B) { return A.Class.GetFName().LexicalLess(B.Class.GetFName()); })
1389   Вызывает FilterClassSelectionInfos.Empty(FilterClassSelectionInfos.Num())
1390   Перебор — for (const FAssetClassMap& AssetClassMap : AssetClassMaps)
1392     Если (IsValid(AssetClassMap.Class))
1394       Если (AssetClassMap.Class->GetName().StartsWith(TEXT("SKEL_")) || AssetClassMap.Class->GetName().StartsWith(TEXT("REINST_")))
1396         Переходит к следующей итерации — continue;
1399       Если (AssetClassMap.Class->HasAnyClassFlags(CLASS_Abstract | CLASS_HideDropDown | CLASS_Deprecated))
1401         Переходит к следующей итерации — continue;
1404       Объявляет — TSharedPtr<FObjectMixerEditorList> ListModel = GetListModelPtr().Pin();
1406       Объявляет — const bool bIsDefaultClass = // If this is a made-to-purpose sub-plugin of Object Mixer, don't allow default class to be disabled ListModel->GetModuleName() != FObjectMixerEditorModule::BaseObjectMixerModuleName && ListModel->GetDefaultFilterClass() == AssetClassMap.Class;
1411       Объявляет — const FText TooltipText = bIsDefaultClass ? FText::Format( LOCTEXT("DefaultClassDisclaimer","This class explicitly cannot be disabled in {0}"), FText::FromName(ListModel->GetModuleName())) : FText::FromString(AssetClassMap.Class->GetClassPathName().ToString() );
1418       Вызывает FilterClassSelectionInfos.Add({AssetClassMap.Class, ListModel->IsClassSelected(AssetClassMap.Class)})
1420       Операция — VerticalBox->AddSlot() .Padding(FMargin(0, 0, 0, 8)) .AutoHeight() [ SNew(SFilterClassMenuItem, AssetClassMap, bIsDefaultClass, FilterClassSelectionInfos, TooltipText) ]
1429   Операция — VerticalBox->AddSlot() .HAlign(HAlign_Fill) [ SNew(SButton) .Text(LOCTEXT("SelectFilterClassMenu_ApplyButton", "Apply")) .HAlign(HAlign_Center) .OnClicked(FOnClicked::CreateLambda([this]() { if (const TSharedPtr<FObjectMixerEditorList> PinnedList = GetListModelPtr().Pin()) { PinnedList->ResetObjectFilterClasses(false); for (const FFilterClassSelectionInfo& Info : FilterClassSelectionInfos) { if (Info.bIsUserSelected) { PinnedList->AddObjectFilterClass(Info.Class, false); } } PinnedList->CacheAndRebuildFilters(true); } return FReply::Handled(); }) ) ]
1456 Иначе
1458   Операция — VerticalBox->AddSlot() .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoFilterClassesAvailable", "No filter classes available.")) ]
1466 Объявляет — FChildren* ChildWidgets = VerticalBox->GetChildren();
1467 Цикл — for (int32 ChildItr = 0; ChildItr < ChildWidgets->Num(); ChildItr++)
1469   Объявляет — const TSharedRef<SWidget>& Child = ChildWidgets->GetChildAt(ChildItr);
1471   Вызывает Child->EnableToolTipForceField(false)
1473 Вызывает VerticalBox->EnableToolTipForceField(false)
1474 Вызывает OuterBox->EnableToolTipForceField(false)
1476 Возвращает OuterBox
```

<a id="sym-176344"></a>

## FObjectMixerOutlinerMode::OnGenerateFilterClassMenu::__anondf2f8b2a1402

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1365 · function

```
FObjectMixerOutlinerMode::OnGenerateFilterClassMenu::__anondf2f8b2a1402(const FAssetClassMap& ClassMap)
```

Лямбда AST · строки 1365–1367

```
1364 Захват лямбды — [LoadedClass]
1366 Возвращает ClassMap.Class == LoadedClass
```

<a id="sym-176345"></a>

## FObjectMixerOutlinerMode::OnGenerateFilterClassMenu::__anondf2f8b2a1502

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1385 · function

```
FObjectMixerOutlinerMode::OnGenerateFilterClassMenu::__anondf2f8b2a1502(const FAssetClassMap& A, const FAssetClassMap& B)
```

Лямбда AST · строки 1385–1387

```
1384 Захват лямбды — []
1386 Возвращает A.Class.GetFName().LexicalLess(B.Class.GetFName())
```

<a id="sym-176346"></a>

## FObjectMixerOutlinerMode::OnGenerateFilterClassMenu::__anondf2f8b2a1602

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1436 · function

```
FObjectMixerOutlinerMode::OnGenerateFilterClassMenu::__anondf2f8b2a1602()
```

Лямбда AST · строки 1436–1452

```
1435 Захват лямбды — [this]
1437 Если (const TSharedPtr<FObjectMixerEditorList> PinnedList = GetListModelPtr().Pin())
1439   Вызывает PinnedList->ResetObjectFilterClasses(false)
1440   Перебор — for (const FFilterClassSelectionInfo& Info : FilterClassSelectionInfos)
1442     Если (Info.bIsUserSelected)
1444       Вызывает PinnedList->AddObjectFilterClass(Info.Class, false)
1448   Вызывает PinnedList->CacheAndRebuildFilters(true)
1451 Возвращает FReply::Handled()
```

<a id="sym-176347"></a>

## FObjectMixerOutlinerMode::GetTreeViewMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1479 · function

```
EObjectMixerTreeViewMode FObjectMixerOutlinerMode::GetTreeViewMode() const
```

AST · строки 1479–1485

```
1481 Объявляет — const TSharedPtr<FObjectMixerEditorList> PinnedListModel = GetListModelPtr().Pin();
1482 Вызывает check(PinnedListModel)
1484 Возвращает PinnedListModel->GetTreeViewMode()
```

<a id="sym-176348"></a>

## FObjectMixerOutlinerMode::SetTreeViewMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1487 · function

```
void FObjectMixerOutlinerMode::SetTreeViewMode(EObjectMixerTreeViewMode InViewMode)
```

AST · строки 1487–1493

```
1489 Если (TSharedPtr<FObjectMixerEditorList> PinnedListModel = GetListModelPtr().Pin())
1491   Вызывает PinnedListModel->SetTreeViewMode(InViewMode)
```

<a id="sym-176349"></a>

## FObjectMixerOutlinerMode::CreateViewContent

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1495 · function

```
void FObjectMixerOutlinerMode::CreateViewContent(FMenuBuilder & MenuBuilder)
```

AST · строки 1495–1644

```
1497 Вызывает MenuBuilder.BeginSection("OutlinerSelectionOptions", LOCTEXT("OptionsHeading", "Options"))
1499 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AlwaysFrameSelectionLabel", "Always Frame Selection"), LOCTEXT("AlwaysFrameSelectionTooltip", "When enabled, selecting an Actor in the Viewport also scrolls to that Actor in the Outliner."), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FObjectMixerOutlinerMode::OnToggleAlwaysFrameSelection), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FObjectMixerOutlinerMode::ShouldAlwaysFrameSelection) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1512 Вызывает MenuBuilder.EndSection()
1515 Вызывает MenuBuilder.BeginSection("ListViewOptions", LOCTEXT("FilterClassManagementSection", "Filter Class Management"))
1518 Объявляет — const TSharedRef<SWidget> FilterClassManagementButton = SNew(SBox) .Padding(8, 0) [ SNew(SComboButton) .ToolTipText(LOCTEXT("FilterClassManagementButton_Tooltip", "Select a filter class")) .ContentPadding(FMargin(4, 0.5f)) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("ComboButton")) .OnGetMenuContent_Raw(this, &FObjectMixerOutlinerMode::OnGenerateFilterClassMenu) .ForegroundColor(FStyleColors::Foreground) .MenuPlacement(EMenuPlacement::MenuPlacement_MenuRight) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 1, 4, 0) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Filter")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .Padding(0, 1, 0, 0) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("FilterClassToolbarButton", "Object Filter Class")) ] ] ];
1552 Вызывает MenuBuilder.AddWidget(FilterClassManagementButton, FText::GetEmpty())
1554 Вызывает MenuBuilder.EndSection()
1557 Вызывает MenuBuilder.BeginSection("ListViewOptions", LOCTEXT("ListViewOptionsSection", "List View Options"))
1560 Объявляет — const FString EnumPath = "/Script/ObjectMixerEditor.EObjectMixerTreeViewMode";
1561 Если (const UEnum* EnumPtr = FindObject<UEnum>(nullptr, *EnumPath, EFindObjectFlags::ExactClass))
1563   Цикл — for (int32 EnumItr = 0; EnumItr < EnumPtr->GetMaxEnumValue(); EnumItr++)
1565     Объявляет — EObjectMixerTreeViewMode EnumValue = (EObjectMixerTreeViewMode)EnumItr;
1567     Вызывает MenuBuilder.AddMenuEntry( EnumPtr->GetDisplayNameTextByIndex(EnumItr), EnumPtr->GetToolTipTextByIndex(EnumItr), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, EnumValue]() { SetTreeViewMode(EnumValue); }), FCanExecuteAction::CreateLambda([](){ return true; }), FIsActionChecked::CreateLambda([this, EnumValue]() { return GetTreeViewMode() == EnumValue; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1588 Вызывает MenuBuilder.EndSection()
1590 Вызывает MenuBuilder.BeginSection("MiscOptionsSection", LOCTEXT("MiscOptionsSection","Misc"))
1593 Если (GetListModelPtr().Pin()->GetModuleName() != FObjectMixerEditorModule::BaseObjectMixerModuleName)
1595   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenGenericInstanceMenuOption", "Open Generic Object Mixer Instance"), LOCTEXT("OpenGenericInstanceMenuOptionTooltip", "Open a generic object mixer instance that can take in a user-specified filter class."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([]() { FGlobalTabmanager::Get()->TryInvokeTab(FObjectMixerEditorModule::Get().GetTabSpawnerId()); })))
1605 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearSoloStatesMenuOption","Clear Solo States"), LOCTEXT("ClearSoloStatesMenuOptionTooltip","Remove the solo state from all rows in this list."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda( [this]() { if (const TSharedPtr<FObjectMixerEditorList> ListModel = GetListModelPtr().Pin()) { ListModel->ClearSoloRows(); ListModel->EvaluateAndSetEditorVisibilityPerRow(); } }) ) )
1621 Вызывает MenuBuilder.EndSection()
1623 Вызывает MenuBuilder.BeginSection("ProjectSettings", LOCTEXT("ShowProjectSettingsHeading", "Project Settings"))
1625 Объявляет — FDetailsViewArgs DetailsViewArgs;
1626 Записывает в DetailsViewArgs.bAllowSearch значение false
1627 Записывает в DetailsViewArgs.bShowOptions значение false
1628 Объявляет — FPropertyEditorModule & PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
1629 Объявляет — const TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
1630 Вызывает DetailsView->SetObject(GetMutableDefault<UObjectMixerEditorSettings>())
1631 Вызывает MenuBuilder.AddWidget(DetailsView, FText::GetEmpty(), true, false)
1633 Вызывает MenuBuilder.EndSection()
1635 Вызывает MenuBuilder.BeginSection("WorldPicker", LOCTEXT("ShowWorldHeading", "World"))
1637 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ChooseWorldSubMenu", "Choose World"), LOCTEXT("ChooseWorldSubMenuToolTip", "Choose the world to display in the outliner."), FNewMenuDelegate::CreateRaw(this, &FActorMode::BuildWorldPickerMenu) )
1643 Вызывает MenuBuilder.EndSection()
```

<a id="sym-176350"></a>

## FObjectMixerOutlinerMode::CreateViewContent::__anondf2f8b2a1702

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1573 · function

```
FObjectMixerOutlinerMode::CreateViewContent::__anondf2f8b2a1702()
```

Лямбда AST · строки 1573–1575

```
1572 Захват лямбды — [this, EnumValue]
1574 Вызывает SetTreeViewMode(EnumValue)
```

<a id="sym-176351"></a>

## FObjectMixerOutlinerMode::CreateViewContent::__anondf2f8b2a1802

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1576 · function

```
FObjectMixerOutlinerMode::CreateViewContent::__anondf2f8b2a1802()
```

Лямбда AST · строки 1576–1576

```
1576 Захват лямбды — []
1576 Возвращает true
```

<a id="sym-176352"></a>

## FObjectMixerOutlinerMode::CreateViewContent::__anondf2f8b2a1902

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1578 · function

```
FObjectMixerOutlinerMode::CreateViewContent::__anondf2f8b2a1902()
```

Лямбда AST · строки 1578–1580

```
1577 Захват лямбды — [this, EnumValue]
1579 Возвращает GetTreeViewMode() == EnumValue
```

<a id="sym-176353"></a>

## FObjectMixerOutlinerMode::CreateViewContent::__anondf2f8b2a1a02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1600 · function

```
FObjectMixerOutlinerMode::CreateViewContent::__anondf2f8b2a1a02()
```

Лямбда AST · строки 1600–1602

```
1599 Захват лямбды — []
1601 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FObjectMixerEditorModule::Get().GetTabSpawnerId())
```

<a id="sym-176354"></a>

## FObjectMixerOutlinerMode::CreateViewContent::__anondf2f8b2a1b02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1611 · function

```
FObjectMixerOutlinerMode::CreateViewContent::__anondf2f8b2a1b02()
```

Лямбда AST · строки 1611–1617

```
1610 Захват лямбды — [this]
1612 Если (const TSharedPtr<FObjectMixerEditorList> ListModel = GetListModelPtr().Pin())
1614   Вызывает ListModel->ClearSoloRows()
1615   Вызывает ListModel->EvaluateAndSetEditorVisibilityPerRow()
```

<a id="sym-176355"></a>

## FObjectMixerOutlinerMode::CreateShowOnlySelectedActorsFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1646 · function

```
TSharedRef<FSceneOutlinerFilter> FObjectMixerOutlinerMode::CreateShowOnlySelectedActorsFilter()
```

AST · строки 1646–1653

```
1648 Объявляет — auto IsActorSelected = [](const AActor* InActor) { return InActor && InActor->IsSelected(); };
1652 Возвращает MakeShareable(new FActorFilter(FActorTreeItem::FFilterPredicate::CreateStatic(IsActorSelected), FSceneOutlinerFilter::EDefaultBehaviour::Fail, FActorTreeItem::FFilterPredicate::CreateStatic(IsActorSelected)))
```

<a id="sym-176356"></a>

## FObjectMixerOutlinerMode::CreateShowOnlySelectedActorsFilter::__anondf2f8b2a1c02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1649 · function

```
FObjectMixerOutlinerMode::CreateShowOnlySelectedActorsFilter::__anondf2f8b2a1c02(const AActor* InActor)
```

Лямбда AST · строки 1649–1651

```
1648 Захват лямбды — []
1650 Возвращает InActor && InActor->IsSelected()
```

<a id="sym-176357"></a>

## FObjectMixerOutlinerMode::CreateHideTemporaryActorsFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1655 · function

```
TSharedRef<FSceneOutlinerFilter> FObjectMixerOutlinerMode::CreateHideTemporaryActorsFilter()
```

AST · строки 1655–1661

```
1657 Возвращает MakeShareable(new FActorFilter(FActorTreeItem::FFilterPredicate::CreateStatic([](const AActor* InActor) { return ((InActor->GetWorld() && InActor->GetWorld()->WorldType != EWorldType::PIE) || GEditor->ObjectsThatExistInEditorWorld.Get(InActor)) && !InActor->HasAnyFlags(EObjectFlags::RF_Transient); }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
```

<a id="sym-176358"></a>

## FObjectMixerOutlinerMode::CreateHideTemporaryActorsFilter::__anondf2f8b2a1d02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1658 · function

```
FObjectMixerOutlinerMode::CreateHideTemporaryActorsFilter::__anondf2f8b2a1d02(const AActor* InActor)
```

Лямбда AST · строки 1658–1660

```
1657 Захват лямбды — []
1659 Возвращает ((InActor->GetWorld() && InActor->GetWorld()->WorldType != EWorldType::PIE) || GEditor->ObjectsThatExistInEditorWorld.Get(InActor)) && !InActor->HasAnyFlags(EObjectFlags::RF_Transient)
```

<a id="sym-176359"></a>

## FObjectMixerOutlinerMode::CreateIsInCurrentLevelFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1663 · function

```
TSharedRef<FSceneOutlinerFilter> FObjectMixerOutlinerMode::CreateIsInCurrentLevelFilter()
```

AST · строки 1663–1674

```
1665 Возвращает MakeShareable(new FActorFilter(FActorTreeItem::FFilterPredicate::CreateStatic([](const AActor* InActor) { if (InActor->GetWorld()) { return InActor->GetLevel() == InActor->GetWorld()->GetCurrentLevel(); } return false; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
```

<a id="sym-176360"></a>

## FObjectMixerOutlinerMode::CreateIsInCurrentLevelFilter::__anondf2f8b2a1e02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1666 · function

```
FObjectMixerOutlinerMode::CreateIsInCurrentLevelFilter::__anondf2f8b2a1e02(const AActor* InActor)
```

Лямбда AST · строки 1666–1673

```
1665 Захват лямбды — []
1667 Если (InActor->GetWorld())
1669   Возвращает InActor->GetLevel() == InActor->GetWorld()->GetCurrentLevel()
1672 Возвращает false
```

<a id="sym-176361"></a>

## FObjectMixerOutlinerMode::CreateIsInCurrentDataLayersFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1676 · function

```
TSharedRef<FSceneOutlinerFilter> FObjectMixerOutlinerMode::CreateIsInCurrentDataLayersFilter()
```

AST · строки 1676–1690

```
1678 Возвращает MakeShareable(new FActorFilter(FActorTreeItem::FFilterPredicate::CreateStatic([](const AActor* InActor) { for (const UDataLayerInstance* DataLayerInstance : InActor->GetDataLayerInstances()) { if (DataLayerInstance->IsInActorEditorContext()) { return true; } } return false; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
```

<a id="sym-176362"></a>

## FObjectMixerOutlinerMode::CreateIsInCurrentDataLayersFilter::__anondf2f8b2a1f02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1679 · function

```
FObjectMixerOutlinerMode::CreateIsInCurrentDataLayersFilter::__anondf2f8b2a1f02(const AActor* InActor)
```

Лямбда AST · строки 1679–1689

```
1678 Захват лямбды — []
1680 Перебор — for (const UDataLayerInstance* DataLayerInstance : InActor->GetDataLayerInstances())
1682   Если (DataLayerInstance->IsInActorEditorContext())
1684     Возвращает true
1688 Возвращает false
```

<a id="sym-176363"></a>

## FObjectMixerOutlinerMode::CreateIsInCurrentContentBundleFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1692 · function

```
TSharedRef<FSceneOutlinerFilter> FObjectMixerOutlinerMode::CreateIsInCurrentContentBundleFilter()
```

AST · строки 1692–1702

```
1694 Возвращает MakeShareable(new FActorFilter(FActorTreeItem::FFilterPredicate::CreateLambda([this](const AActor* InActor) { if (!WorldPartitionEditorModule || !WorldPartitionEditorModule->IsEditingContentBundle()) { return true; } return InActor->GetContentBundleGuid().IsValid() && WorldPartitionEditorModule->IsEditingContentBundle(InActor->GetContentBundleGuid()); }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
```

<a id="sym-176364"></a>

## FObjectMixerOutlinerMode::CreateIsInCurrentContentBundleFilter::__anondf2f8b2a2002

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1695 · function

```
FObjectMixerOutlinerMode::CreateIsInCurrentContentBundleFilter::__anondf2f8b2a2002(const AActor* InActor)
```

Лямбда AST · строки 1695–1701

```
1694 Захват лямбды — [this]
1696 Если (!WorldPartitionEditorModule || !WorldPartitionEditorModule->IsEditingContentBundle())
1698   Возвращает true
1700 Возвращает InActor->GetContentBundleGuid().IsValid() && WorldPartitionEditorModule->IsEditingContentBundle(InActor->GetContentBundleGuid())
```

<a id="sym-176365"></a>

## FObjectMixerOutlinerMode::CreateHideComponentsFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1704 · function

```
TSharedRef<FSceneOutlinerFilter> FObjectMixerOutlinerMode::CreateHideComponentsFilter()
```

AST · строки 1704–1709

```
1706 Возвращает MakeShared<TSceneOutlinerPredicateFilter<FComponentTreeItem>>(TSceneOutlinerPredicateFilter<FComponentTreeItem>( FComponentTreeItem::FFilterPredicate::CreateStatic([](const UActorComponent*) { return false; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
```

<a id="sym-176366"></a>

## FObjectMixerOutlinerMode::CreateHideComponentsFilter::__anondf2f8b2a2102

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1707 · function

```
FObjectMixerOutlinerMode::CreateHideComponentsFilter::__anondf2f8b2a2102(const UActorComponent*)
```

Лямбда AST · строки 1707–1707

```
1707 Захват лямбды — []
1707 Возвращает false
```

<a id="sym-176367"></a>

## FObjectMixerOutlinerMode::CreateHideLevelInstancesFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1711 · function

```
TSharedRef<FSceneOutlinerFilter> FObjectMixerOutlinerMode::CreateHideLevelInstancesFilter()
```

AST · строки 1711–1729

```
1713 Возвращает MakeShareable(new FActorFilter(FActorTreeItem::FFilterPredicate::CreateStatic([](const AActor* Actor) { // Check if actor belongs to a LevelInstance if (const ULevelInstanceSubsystem* LevelInstanceSubsystem = Actor->GetWorld()->GetSubsystem<ULevelInstanceSubsystem>()) { if (const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(Actor)) { if (!LevelInstanceSubsystem->IsEditingLevelInstance(ParentLevelInstance)) { return false; } } } // Or if the actor itself is a LevelInstance editor instance return Cast<ALevelInstanceEditorInstanceActor>(Actor) == nullptr; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
```

<a id="sym-176368"></a>

## FObjectMixerOutlinerMode::CreateHideLevelInstancesFilter::__anondf2f8b2a2202

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1714 · function

```
FObjectMixerOutlinerMode::CreateHideLevelInstancesFilter::__anondf2f8b2a2202(const AActor* Actor)
```

Лямбда AST · строки 1714–1728

```
1713 Захват лямбды — []
1716 Если (const ULevelInstanceSubsystem* LevelInstanceSubsystem = Actor->GetWorld()->GetSubsystem<ULevelInstanceSubsystem>())
1718   Если (const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(Actor))
1720     Если (!LevelInstanceSubsystem->IsEditingLevelInstance(ParentLevelInstance))
1722       Возвращает false
1727 Возвращает Cast<ALevelInstanceEditorInstanceActor>(Actor) == nullptr
```

<a id="sym-176369"></a>

## FObjectMixerOutlinerMode::CreateHideUnloadedActorsFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1731 · function

```
TSharedRef<FSceneOutlinerFilter> FObjectMixerOutlinerMode::CreateHideUnloadedActorsFilter()
```

AST · строки 1731–1735

```
1733 Возвращает MakeShareable(new FActorDescFilter(FActorDescTreeItem::FFilterPredicate::CreateStatic( [](const FWorldPartitionActorDescInstance* ActorDescInstance) { return false; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
```

<a id="sym-176370"></a>

## FObjectMixerOutlinerMode::CreateHideUnloadedActorsFilter::__anondf2f8b2a2302

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1734 · function

```
FObjectMixerOutlinerMode::CreateHideUnloadedActorsFilter::__anondf2f8b2a2302(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 1734–1734

```
1734 Захват лямбды — []
1734 Возвращает false
```

<a id="sym-176371"></a>

## FObjectMixerOutlinerMode::CreateHideEmptyFoldersFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1737 · function

```
TSharedRef<FSceneOutlinerFilter> FObjectMixerOutlinerMode::CreateHideEmptyFoldersFilter()
```

AST · строки 1737–1741

```
1739 Возвращает MakeShareable(new FFolderFilter(FFolderTreeItem::FFilterPredicate::CreateStatic( [](const FFolder& Folder) { return true; }), FSceneOutlinerFilter::EDefaultBehaviour::Pass))
```

<a id="sym-176372"></a>

## FObjectMixerOutlinerMode::CreateHideEmptyFoldersFilter::__anondf2f8b2a2402

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1740 · function

```
FObjectMixerOutlinerMode::CreateHideEmptyFoldersFilter::__anondf2f8b2a2402(const FFolder& Folder)
```

Лямбда AST · строки 1740–1740

```
1740 Захват лямбды — []
1740 Возвращает true
```

<a id="sym-176373"></a>

## FObjectMixerOutlinerMode::RegisterContextMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1746 · function

```
void FObjectMixerOutlinerMode::RegisterContextMenu()
```

AST · строки 1746–1950

```
1748 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1750 Если (!ToolMenus->IsMenuRegistered(DefaultContextBaseMenuName))
1752   Объявляет — UToolMenu* Menu = ToolMenus->RegisterMenu(DefaultContextBaseMenuName);
1754   Вызывает Menu->AddDynamicSection("DynamicHierarchySection", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if(USceneOutlinerMenuContext* Context = InMenu->FindContext<USceneOutlinerMenuContext>()) { if (TSharedPtr<SSceneOutliner> SharedOutliner = Context->SceneOutliner.Pin()) { SSceneOutliner* SceneOutliner = SharedOutliner.Get(); // NOTE: the name "Section" is used in many other places FToolMenuSection& Section = InMenu->FindOrAddSection("Section"); Section.Label = LOCTEXT("HierarchySectionName", "Hierarchy"); if (Context->bShowParentTree) { if (Context->NumSelectedItems == 0) { FSceneOutlinerMenuHelper::AddMenuEntryCreateFolder(Section, *SceneOutliner); } else { if (Context->NumSelectedItems == 1) { SceneOutliner->GetTree().GetSelectedItems()[0]->GenerateContextMenu(InMenu, *SceneOutliner); } // If we've only got folders selected, show the selection and edit sub menus if (Context->NumSelectedItems > 0 && Context->NumSelectedFolders == Context->NumSelectedItems) { Section.AddSubMenu( "SelectSubMenu", LOCTEXT("SelectSubmenu", "Select"), LOCTEXT("SelectSubmenu_Tooltip", "Select the contents of the current selection"), FNewToolMenuDelegate::CreateSP(SceneOutliner, &SSceneOutliner::FillSelectionSubMenu)); } } } } } }))
1793   Вызывает Menu->AddDynamicSection("DynamicMainSection", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { // We always create a section here, even if there is no parent so that clients can still extend the menu FToolMenuSection& Section = InMenu->AddSection("MainSection", LOCTEXT("OutlinerSectionName", "Outliner")); if (USceneOutlinerMenuContext* Context = InMenu->FindContext<USceneOutlinerMenuContext>()) { if (TSharedPtr<SSceneOutliner> SharedOutliner = Context->SceneOutliner.Pin()) { SSceneOutliner* SceneOutliner = SharedOutliner.Get(); // Don't add any of these menu items if we're not showing the parent tree // Can't move worlds or level blueprints
					if (Context->bShowParentTree && Context->NumSelectedItems > 0 && Context->NumWorldsSelected == 0 && Context->SceneOutliner.IsValid())
					{
						Section.AddSubMenu(
							"MoveActorsTo",
							LOCTEXT("MoveActorsTo", "Move To"),
							LOCTEXT("MoveActorsTo_Tooltip", "Move selection to another folder"),
							FNewToolMenuDelegate::CreateSP(Context->SceneOutliner.Pin().Get(), &SSceneOutliner::FillFoldersSubMenu));
					}

					if (Context->bShowParentTree && Context->NumSelectedItems > 0 && Context->SceneOutliner.IsValid())
					{
						// Only add the menu option to wp levels
						if (!Context->bRepresentingGameWorld && Context->bRepresentingPartitionedWorld)
						{
							Section.AddMenuEntry(
								"ForceLoadItems",
								LOCTEXT("ForceLoad", "Force Load"),
								LOCTEXT("ForceLoadTooltip", "Keep the selected items loaded in the editor even when they don't overlap a loaded World Partition region"),
								FSlateIcon(),
								FUIAction(
									FExecuteAction::CreateSP(SceneOutliner, &SSceneOutliner::PinSelectedItems),
									FCanExecuteAction::CreateLambda([SceneOutliner, Context]()
									{
										if(Context->NumPinnedItems != Context->NumSelectedItems || Context->NumSelectedFolders > 0)
										{
											return SceneOutliner->CanPinSelectedItems();
										}
										return false;
									})));

							Section.AddMenuEntry(
								"ReleaseForceLoadItems",
								LOCTEXT("ReleaseForceLoad", "Release Force Load"),
								LOCTEXT("ReleaseForceLoadTooltip", "Allow the World Partition system to load and unload the selected items automatically"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(SceneOutliner, &SSceneOutliner::UnpinSelectedItems), FCanExecuteAction::CreateLambda([SceneOutliner, Context]() { if (Context->NumPinnedItems != 0 || Context->NumSelectedFolders > 0) { return SceneOutliner->CanUnpinSelectedItems(); } return false; }))); } } if (Context->NumSelectedItems > 0) { SceneOutliner->AddSourceControlMenuOptions(InMenu); } } } }))
1863   Вызывает Menu->AddDynamicSection("DynamicActorEditorContext", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { USceneOutlinerMenuContext* Context = InMenu->FindContext<USceneOutlinerMenuContext>(); if (Context && Context->bShowParentTree) { if (TSharedPtr<SSceneOutliner> SharedOutliner = Context->SceneOutliner.Pin()) { FToolMenuSection& Section = InMenu->AddSection("ActorEditorContextSection", LOCTEXT("ActorEditorContextSectionName", "Actor Editor Context")); SSceneOutliner* SceneOutliner = SharedOutliner.Get(); if ((Context->NumSelectedItems == 1) && (Context->NumSelectedFolders == 1)) { SceneOutliner->GetTree().GetSelectedItems()[0]->GenerateContextMenu(InMenu, *SceneOutliner); Section.AddMenuEntry( "MakeCurrentFolder", LOCTEXT("MakeCurrentFolder", "Make Current Folder"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SceneOutliner]() { const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection(); if (Selection.SelectedItems.Num() == 1) { FSceneOutlinerTreeItemPtr Item = Selection.SelectedItems[0].Pin(); if (FActorFolderTreeItem* FolderItem = Item->CastTo<FActorFolderTreeItem>()) { if (FolderItem->World.IsValid()) { const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "MakeCurrentActorFolder", "Make Current Actor Folder")); FActorFolders::Get().SetActorEditorContextFolder(*FolderItem->World, FolderItem->GetFolder()); } } } }), FCanExecuteAction::CreateLambda([SceneOutliner] { const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection(); if (Selection.SelectedItems.Num() == 1) { FSceneOutlinerTreeItemPtr Item = Selection.SelectedItems[0].Pin(); if (FActorFolderTreeItem* FolderItem = Item->CastTo<FActorFolderTreeItem>()) { return FolderItem->World.IsValid() && (FolderItem->World->GetCurrentLevel() == FolderItem->GetFolder().GetRootObjectAssociatedLevel()) && (FActorFolders::Get().GetActorEditorContextFolder(*FolderItem->World) != FolderItem->GetFolder()); } } return false; }) ) ); } const FObjectMixerOutlinerMode* Mode = static_cast<const FObjectMixerOutlinerMode*>(SceneOutliner->GetMode()); check(Mode); Section.AddMenuEntry( "ClearCurrentFolder", LOCTEXT("ClearCurrentFolder", "Clear Current Folder"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Mode]() { if (Mode->RepresentingWorld.IsValid()) { const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "ClearCurrentActorFolder", "Clear Current Actor Folder")); FActorFolders::Get().SetActorEditorContextFolder(*Mode->RepresentingWorld.Get(), FFolder::GetWorldRootFolder(Mode->RepresentingWorld.Get())); } }), FCanExecuteAction::CreateLambda([Mode] { return Mode->RepresentingWorld.IsValid() && !FActorFolders::Get().GetActorEditorContextFolder(*Mode->RepresentingWorld.Get()).IsNone(); }) ) ); } } }))
1946 Если (!ToolMenus->IsMenuRegistered(DefaultContextMenuName))
1948   Вызывает ToolMenus->RegisterMenu(DefaultContextMenuName, DefaultContextBaseMenuName)
```

<a id="sym-176374"></a>

## FObjectMixerOutlinerMode::RegisterContextMenu::__anondf2f8b2a2502

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1755 · function

```
FObjectMixerOutlinerMode::RegisterContextMenu::__anondf2f8b2a2502(UToolMenu* InMenu)
```

Лямбда AST · строки 1755–1791

```
1754 Захват лямбды — []
1756 Если (USceneOutlinerMenuContext* Context = InMenu->FindContext<USceneOutlinerMenuContext>())
1758   Если (TSharedPtr<SSceneOutliner> SharedOutliner = Context->SceneOutliner.Pin())
1760     Объявляет — SSceneOutliner* SceneOutliner = SharedOutliner.Get();
1762     Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("Section");
1763     Записывает в Section.Label значение LOCTEXT("HierarchySectionName", "Hierarchy")
1765     Если (Context->bShowParentTree)
1767       Если (Context->NumSelectedItems == 0)
1769         Вызывает FSceneOutlinerMenuHelper::AddMenuEntryCreateFolder(Section, *SceneOutliner)
1771       Иначе
1773         Если (Context->NumSelectedItems == 1)
1775           Вызывает SceneOutliner->GetTree().GetSelectedItems()[0]->GenerateContextMenu(InMenu, *SceneOutliner)
1779         Если (Context->NumSelectedItems > 0 && Context->NumSelectedFolders == Context->NumSelectedItems)
1781           Вызывает Section.AddSubMenu( "SelectSubMenu", LOCTEXT("SelectSubmenu", "Select"), LOCTEXT("SelectSubmenu_Tooltip", "Select the contents of the current selection"), FNewToolMenuDelegate::CreateSP(SceneOutliner, &SSceneOutliner::FillSelectionSubMenu))
```

<a id="sym-176375"></a>

## FObjectMixerOutlinerMode::RegisterContextMenu::__anondf2f8b2a2602

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1794 · function

```
FObjectMixerOutlinerMode::RegisterContextMenu::__anondf2f8b2a2602(UToolMenu* InMenu)
```

Лямбда AST · строки 1794–1861

```
1793 Захват лямбды — []
1796 Объявляет — FToolMenuSection& Section = InMenu->AddSection("MainSection", LOCTEXT("OutlinerSectionName", "Outliner"));
1798 Если (USceneOutlinerMenuContext* Context = InMenu->FindContext<USceneOutlinerMenuContext>())
1800   Если (TSharedPtr<SSceneOutliner> SharedOutliner = Context->SceneOutliner.Pin())
1802     Объявляет — SSceneOutliner* SceneOutliner = SharedOutliner.Get();
1806     Если (Context->bShowParentTree && Context->NumSelectedItems > 0 && Context->NumWorldsSelected == 0 && Context->SceneOutliner.IsValid())
1808       Вызывает Section.AddSubMenu( "MoveActorsTo", LOCTEXT("MoveActorsTo", "Move To"), LOCTEXT("MoveActorsTo_Tooltip", "Move selection to another folder"), FNewToolMenuDelegate::CreateSP(Context->SceneOutliner.Pin().Get(), &SSceneOutliner::FillFoldersSubMenu))
1815     Если (Context->bShowParentTree && Context->NumSelectedItems > 0 && Context->SceneOutliner.IsValid())
1818       Если (!Context->bRepresentingGameWorld && Context->bRepresentingPartitionedWorld)
1820         Вызывает Section.AddMenuEntry( "ForceLoadItems", LOCTEXT("ForceLoad", "Force Load"), LOCTEXT("ForceLoadTooltip", "Keep the selected items loaded in the editor even when they don't overlap a loaded World Partition region"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(SceneOutliner, &SSceneOutliner::PinSelectedItems), FCanExecuteAction::CreateLambda([SceneOutliner, Context]() { if(Context->NumPinnedItems != Context->NumSelectedItems || Context->NumSelectedFolders > 0) { return SceneOutliner->CanPinSelectedItems(); } return false; })))
1836         Вызывает Section.AddMenuEntry( "ReleaseForceLoadItems", LOCTEXT("ReleaseForceLoad", "Release Force Load"), LOCTEXT("ReleaseForceLoadTooltip", "Allow the World Partition system to load and unload the selected items automatically"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(SceneOutliner, &SSceneOutliner::UnpinSelectedItems), FCanExecuteAction::CreateLambda([SceneOutliner, Context]() { if (Context->NumPinnedItems != 0 || Context->NumSelectedFolders > 0) { return SceneOutliner->CanUnpinSelectedItems(); } return false; })))
1855     Если (Context->NumSelectedItems > 0)
1857       Вызывает SceneOutliner->AddSourceControlMenuOptions(InMenu)
```

<a id="sym-176376"></a>

## FObjectMixerOutlinerMode::RegisterContextMenu::__anondf2f8b2a2602::__anondf2f8b2a2702

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1828 · function

```
FObjectMixerOutlinerMode::RegisterContextMenu::__anondf2f8b2a2602::__anondf2f8b2a2702()
```

Лямбда AST · строки 1828–1834

```
1827 Захват лямбды — [SceneOutliner, Context]
1829 Если (Context->NumPinnedItems != Context->NumSelectedItems || Context->NumSelectedFolders > 0)
1831   Возвращает SceneOutliner->CanPinSelectedItems()
1833 Возвращает false
```

<a id="sym-176377"></a>

## FObjectMixerOutlinerMode::RegisterContextMenu::__anondf2f8b2a2602::__anondf2f8b2a2802

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1844 · function

```
FObjectMixerOutlinerMode::RegisterContextMenu::__anondf2f8b2a2602::__anondf2f8b2a2802()
```

Лямбда AST · строки 1844–1850

```
1843 Захват лямбды — [SceneOutliner, Context]
1845 Если (Context->NumPinnedItems != 0 || Context->NumSelectedFolders > 0)
1847   Возвращает SceneOutliner->CanUnpinSelectedItems()
1849 Возвращает false
```

<a id="sym-176378"></a>

## FObjectMixerOutlinerMode::RegisterContextMenu::__anondf2f8b2a2902

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1864 · function

```
FObjectMixerOutlinerMode::RegisterContextMenu::__anondf2f8b2a2902(UToolMenu* InMenu)
```

Лямбда AST · строки 1864–1943

```
1863 Захват лямбды — []
1865 Объявляет — USceneOutlinerMenuContext* Context = InMenu->FindContext<USceneOutlinerMenuContext>();
1866 Если (Context && Context->bShowParentTree)
1868   Если (TSharedPtr<SSceneOutliner> SharedOutliner = Context->SceneOutliner.Pin())
1870     Объявляет — FToolMenuSection& Section = InMenu->AddSection("ActorEditorContextSection", LOCTEXT("ActorEditorContextSectionName", "Actor Editor Context"));
1871     Объявляет — SSceneOutliner* SceneOutliner = SharedOutliner.Get();
1873     Если ((Context->NumSelectedItems == 1) && (Context->NumSelectedFolders == 1))
1875       Вызывает SceneOutliner->GetTree().GetSelectedItems()[0]->GenerateContextMenu(InMenu, *SceneOutliner)
1877       Вызывает Section.AddMenuEntry( "MakeCurrentFolder", LOCTEXT("MakeCurrentFolder", "Make Current Folder"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([SceneOutliner]() { const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection(); if (Selection.SelectedItems.Num() == 1) { FSceneOutlinerTreeItemPtr Item = Selection.SelectedItems[0].Pin(); if (FActorFolderTreeItem* FolderItem = Item->CastTo<FActorFolderTreeItem>()) { if (FolderItem->World.IsValid()) { const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "MakeCurrentActorFolder", "Make Current Actor Folder")); FActorFolders::Get().SetActorEditorContextFolder(*FolderItem->World, FolderItem->GetFolder()); } } } }), FCanExecuteAction::CreateLambda([SceneOutliner] { const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection(); if (Selection.SelectedItems.Num() == 1) { FSceneOutlinerTreeItemPtr Item = Selection.SelectedItems[0].Pin(); if (FActorFolderTreeItem* FolderItem = Item->CastTo<FActorFolderTreeItem>()) { return FolderItem->World.IsValid() && (FolderItem->World->GetCurrentLevel() == FolderItem->GetFolder().GetRootObjectAssociatedLevel()) && (FActorFolders::Get().GetActorEditorContextFolder(*FolderItem->World) != FolderItem->GetFolder()); } } return false; }) ) )
1918     Объявляет — const FObjectMixerOutlinerMode* Mode = static_cast<const FObjectMixerOutlinerMode*>(SceneOutliner->GetMode());
1919     Вызывает check(Mode)
1921     Вызывает Section.AddMenuEntry( "ClearCurrentFolder", LOCTEXT("ClearCurrentFolder", "Clear Current Folder"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([Mode]() { if (Mode->RepresentingWorld.IsValid()) { const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "ClearCurrentActorFolder", "Clear Current Actor Folder")); FActorFolders::Get().SetActorEditorContextFolder(*Mode->RepresentingWorld.Get(), FFolder::GetWorldRootFolder(Mode->RepresentingWorld.Get())); } }), FCanExecuteAction::CreateLambda([Mode] { return Mode->RepresentingWorld.IsValid() && !FActorFolders::Get().GetActorEditorContextFolder(*Mode->RepresentingWorld.Get()).IsNone(); }) ) )
```

<a id="sym-176379"></a>

## FObjectMixerOutlinerMode::RegisterContextMenu::__anondf2f8b2a2902::__anondf2f8b2a2a02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1884 · function

```
FObjectMixerOutlinerMode::RegisterContextMenu::__anondf2f8b2a2902::__anondf2f8b2a2a02()
```

Лямбда AST · строки 1884–1898

```
1883 Захват лямбды — [SceneOutliner]
1885 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
1886 Если (Selection.SelectedItems.Num() == 1)
1888   Объявляет — FSceneOutlinerTreeItemPtr Item = Selection.SelectedItems[0].Pin();
1889   Если (FActorFolderTreeItem* FolderItem = Item->CastTo<FActorFolderTreeItem>())
1891     Если (FolderItem->World.IsValid())
1893       Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "MakeCurrentActorFolder", "Make Current Actor Folder"));
1894       Вызывает FActorFolders::Get().SetActorEditorContextFolder(*FolderItem->World, FolderItem->GetFolder())
```

<a id="sym-176380"></a>

## FObjectMixerOutlinerMode::RegisterContextMenu::__anondf2f8b2a2902::__anondf2f8b2a2b02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1900 · function

```
FObjectMixerOutlinerMode::RegisterContextMenu::__anondf2f8b2a2902::__anondf2f8b2a2b02
```

Лямбда AST · строки 1900–1913

```
1899 Захват лямбды — [SceneOutliner]
1901 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
1902 Если (Selection.SelectedItems.Num() == 1)
1904   Объявляет — FSceneOutlinerTreeItemPtr Item = Selection.SelectedItems[0].Pin();
1905   Если (FActorFolderTreeItem* FolderItem = Item->CastTo<FActorFolderTreeItem>())
1907     Возвращает FolderItem->World.IsValid() && (FolderItem->World->GetCurrentLevel() == FolderItem->GetFolder().GetRootObjectAssociatedLevel()) && (FActorFolders::Get().GetActorEditorContextFolder(*FolderItem->World) != FolderItem->GetFolder())
1912 Возвращает false
```

<a id="sym-176381"></a>

## FObjectMixerOutlinerMode::RegisterContextMenu::__anondf2f8b2a2902::__anondf2f8b2a2c02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1928 · function

```
FObjectMixerOutlinerMode::RegisterContextMenu::__anondf2f8b2a2902::__anondf2f8b2a2c02()
```

Лямбда AST · строки 1928–1934

```
1927 Захват лямбды — [Mode]
1929 Если (Mode->RepresentingWorld.IsValid())
1931   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "ClearCurrentActorFolder", "Clear Current Actor Folder"));
1932   Вызывает FActorFolders::Get().SetActorEditorContextFolder(*Mode->RepresentingWorld.Get(), FFolder::GetWorldRootFolder(Mode->RepresentingWorld.Get()))
```

<a id="sym-176382"></a>

## FObjectMixerOutlinerMode::RegisterContextMenu::__anondf2f8b2a2902::__anondf2f8b2a2d02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1936 · function

```
FObjectMixerOutlinerMode::RegisterContextMenu::__anondf2f8b2a2902::__anondf2f8b2a2d02
```

Лямбда AST · строки 1936–1938

```
1935 Захват лямбды — [Mode]
1937 Возвращает Mode->RepresentingWorld.IsValid() && !FActorFolders::Get().GetActorEditorContextFolder(*Mode->RepresentingWorld.Get()).IsNone()
```

<a id="sym-176383"></a>

## FObjectMixerOutlinerMode::BuildContextMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1952 · function

```
TSharedPtr<SWidget> FObjectMixerOutlinerMode::BuildContextMenu()
```

AST · строки 1952–2030

```
1954 Объявляет — const bool bTempSyncSelectionValue = GetMutableDefault<UObjectMixerEditorSettings>()->bSyncSelection;
1955 Записывает в GetMutableDefault<UObjectMixerEditorSettings>()->bSyncSelection значение true
1956 Вызывает SynchronizeSelection()
1957 Записывает в GetMutableDefault<UObjectMixerEditorSettings>()->bSyncSelection значение bTempSyncSelectionValue
1959 Вызывает RegisterContextMenu()
1961 Объявляет — const FSceneOutlinerItemSelection ItemSelection(SceneOutliner->GetSelection());
1963 Объявляет — USceneOutlinerMenuContext* ContextObject = NewObject<USceneOutlinerMenuContext>();
1964 Записывает в ContextObject->SceneOutliner значение StaticCastSharedRef<SSceneOutliner>(SceneOutliner->AsShared())
1965 Записывает в ContextObject->bShowParentTree значение SceneOutliner->GetSharedData().bShowParentTree
1966 Записывает в ContextObject->NumSelectedItems значение ItemSelection.Num()
1967 Записывает в ContextObject->NumSelectedFolders значение ItemSelection.Num<FFolderTreeItem>()
1968 Записывает в ContextObject->NumWorldsSelected значение ItemSelection.Num<FWorldTreeItem>()
1969 Записывает в ContextObject->bRepresentingGameWorld значение bRepresentingWorldGameWorld
1970 Записывает в ContextObject->bRepresentingPartitionedWorld значение bRepresentingWorldPartitionedWorld
1972 Объявляет — int32 NumPinnedItems = 0;
1973 Если (const UWorldPartition* const WorldPartition = RepresentingWorld->GetWorldPartition())
1975   Вызывает ItemSelection.ForEachItem<IActorBaseTreeItem>([WorldPartition, &NumPinnedItems](const IActorBaseTreeItem& ActorItem) { if (WorldPartition->IsActorPinned(ActorItem.GetGuid())) { ++NumPinnedItems; } return true; })
1984 Записывает в ContextObject->NumPinnedItems значение NumPinnedItems
1986 Объявляет — FToolMenuContext Context(ContextObject);
1988 Объявляет — UObjectMixerEditorListMenuContext* ObjectMixerContextObject = NewObject<UObjectMixerEditorListMenuContext>();
1989 Записывает в ObjectMixerContextObject->Data значение {ListModelPtr.Pin()->GetSelectedTreeViewItems(), ListModelPtr.Pin()}
1991 Вызывает Context.AddObject(ObjectMixerContextObject, [](UObject* InContext) { UObjectMixerEditorListMenuContext* CastContext = CastChecked<UObjectMixerEditorListMenuContext>(InContext); CastContext->Data.SelectedItems.Empty(); CastContext->Data.ListModelPtr.Reset(); })
1998 Вызывает UObjectMixerEditorListMenuContext::RegisterObjectMixerDynamicCollectionsContextMenuExtension("LevelEditor.ActorContextMenu")
1999 Вызывает UObjectMixerEditorListMenuContext::RegisterObjectMixerDynamicCollectionsContextMenuExtension("LevelEditor.ComponentContextMenu")
2000 Вызывает UObjectMixerEditorListMenuContext::RegisterObjectMixerDynamicCollectionsContextMenuExtension("LevelEditor.ElementContextMenu")
2002 Если (const UObjectMixerObjectFilter* Filter = GetListModelPtr().Pin()->GetMainObjectFilterInstance())
2004   Вызывает Filter->OnContextMenuContextCreated(Context)
2007 Объявляет — const FName MenuName = "LevelEditor.LevelEditorSceneOutliner.ContextMenu";
2009 Объявляет — const FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
2010 Объявляет — const TSharedPtr<ILevelEditor> LevelEditorPtr = LevelEditorModule.GetLevelEditorInstance().Pin();
2012 Если (LevelEditorPtr.IsValid())
2014   Вызывает FLevelEditorContextMenu::InitMenuContext(Context, LevelEditorPtr, ELevelEditorMenuContext::SceneOutliner)
2018 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
2019 Объявляет — UToolMenu* Menu = ToolMenus->GenerateMenu(MenuName, Context);
2021 Перебор — for (const FToolMenuSection& Section : Menu->Sections)
2023   Если (Section.Blocks.Num() > 0)
2025     Возвращает ToolMenus->GenerateWidget(Menu)
2029 Возвращает nullptr
```

<a id="sym-176384"></a>

## FObjectMixerOutlinerMode::BuildContextMenu::__anondf2f8b2a2e02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1976 · function

```
FObjectMixerOutlinerMode::BuildContextMenu::__anondf2f8b2a2e02(const IActorBaseTreeItem& ActorItem)
```

Лямбда AST · строки 1976–1982

```
1975 Захват лямбды — [WorldPartition, &NumPinnedItems]
1977 Если (WorldPartition->IsActorPinned(ActorItem.GetGuid()))
1979   Операция — ++NumPinnedItems
1981 Возвращает true
```

<a id="sym-176385"></a>

## FObjectMixerOutlinerMode::BuildContextMenu::__anondf2f8b2a2f02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 1992 · function

```
FObjectMixerOutlinerMode::BuildContextMenu::__anondf2f8b2a2f02(UObject* InContext)
```

Лямбда AST · строки 1992–1996

```
1991 Захват лямбды — []
1993 Объявляет — UObjectMixerEditorListMenuContext* CastContext = CastChecked<UObjectMixerEditorListMenuContext>(InContext);
1994 Вызывает CastContext->Data.SelectedItems.Empty()
1995 Вызывает CastContext->Data.ListModelPtr.Reset()
```

<a id="sym-176386"></a>

## FObjectMixerOutlinerMode::CreateContextMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2032 · function

```
TSharedPtr<SWidget> FObjectMixerOutlinerMode::CreateContextMenu()
```

AST · строки 2032–2050

```
2034 Объявляет — constexpr bool bShouldSelect = false;
2035 Объявляет — constexpr bool bSelectEvenIfHidden = true;
2038 Объявляет — TArray<UActorComponent*> SelectedComponents = GetSelectedComponentsInEditor();
2039 Если (!SelectedComponents.IsEmpty())
2042   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "ClickingOnActorsContextMenu", "Clicking on Actors (context menu)"));
2043   Вызывает SelectComponentsInEditor(SelectedComponents, bShouldSelect, bSelectEvenIfHidden)
2045   Вызывает GUnrealEd->UpdatePivotLocationForSelection()
2046   Вызывает GEditor->RedrawLevelEditingViewports(false)
2049 Возвращает BuildContextMenu()
```

<a id="sym-176387"></a>

## FObjectMixerOutlinerMode::OnItemAdded

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2052 · function

```
void FObjectMixerOutlinerMode::OnItemAdded(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 2052–2089

```
2054 Если (const FActorTreeItem* ActorItem = Item->CastTo<FActorTreeItem>())
2056   Если (!Item->Flags.bIsFilteredOut)
2058     Операция — ++FilteredActorCount
2061     Если (ShouldSyncSelectionFromEditor() && GetSelectedActorsInEditor().Contains(ActorItem->Actor.Get()))
2063       Если (const FObjectMixerEditorListRowActor* ObjectMixerItem = Item->CastTo<FObjectMixerEditorListRowActor>())
2065         Если (ObjectMixerItem->OverrideParent)
2070           Если (!SelectedIDs.Contains(ObjectMixerItem->GetID()))
2072             Завершает вызов без значения
2077       Вызывает SceneOutliner->SetItemSelection(Item, true)
2081 Иначе
2081   Если (Item->IsA<FActorDescTreeItem>())
2083     Если (!Item->Flags.bIsFilteredOut)
2085       Операция — ++FilteredActorCount
2086       Операция — ++FilteredUnloadedActorCount
```

<a id="sym-176388"></a>

## FObjectMixerOutlinerMode::OnItemRemoved

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2091 · function

```
void FObjectMixerOutlinerMode::OnItemRemoved(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 2091–2108

```
2093 Если (Item->IsA<FActorTreeItem>())
2095   Если (!Item->Flags.bIsFilteredOut)
2097     Операция — --FilteredActorCount
2100 Иначе
2100   Если (Item->IsA<FActorDescTreeItem>())
2102     Если (!Item->Flags.bIsFilteredOut)
2104       Операция — --FilteredActorCount
2105       Операция — --FilteredUnloadedActorCount
```

<a id="sym-176389"></a>

## FObjectMixerOutlinerMode::OnComponentsUpdated

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2110 · function

```
void FObjectMixerOutlinerMode::OnComponentsUpdated()
```

Передаёт управление SceneOutliner->FullRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2110–2113

```
2112 Вызывает SceneOutliner->FullRefresh()
```

<a id="sym-176390"></a>

## FObjectMixerOutlinerMode::OnLevelActorDeleted

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2115 · function

```
void FObjectMixerOutlinerMode::OnLevelActorDeleted(AActor * Actor)
```

Передаёт управление ApplicableActors.Remove с аргументами Actor. Сам вызов записан как отдельная инструкция.

AST · строки 2115–2118

```
2117 Вызывает ApplicableActors.Remove(Actor)
```

<a id="sym-176391"></a>

## FObjectMixerOutlinerMode::OnSelectUnloadedActors

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2120 · function

```
void FObjectMixerOutlinerMode::OnSelectUnloadedActors(const TArray<FGuid> & ActorGuids)
```

AST · строки 2120–2148

```
2122 Если (UWorldPartition* WorldPartition = RepresentingWorld->GetWorldPartition())
2124   Объявляет — TArray<FSceneOutlinerTreeItemPtr> ItemsToSelect;
2125   Вызывает ItemsToSelect.Reserve(ActorGuids.Num())
2126   Перебор — for (const FGuid& ActorGuid : ActorGuids)
2128     Если (FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstance(ActorGuid))
2130       Если (FSceneOutlinerTreeItemPtr ItemPtr = SceneOutliner->GetTreeItem(FActorDescTreeItem::ComputeTreeItemID(ActorDescInstance->GetGuid(), ActorDescInstance->GetContainerInstance())))
2132         Вызывает ItemsToSelect.Add(ItemPtr)
2137   Если (ItemsToSelect.Num())
2139     Вызывает SceneOutliner->SetItemSelection(ItemsToSelect, true)
2140     Вызывает SceneOutliner->ScrollItemIntoView(ItemsToSelect.Last())
2142     Если (const FActorDescTreeItem* ActorDescItem = ItemsToSelect.Last()->CastTo<FActorDescTreeItem>())
2144       Вызывает ActorDescItem->FocusActorBounds()
```

<a id="sym-176392"></a>

## FObjectMixerOutlinerMode::OnActorDescInstanceRemoved

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2150 · function

```
void FObjectMixerOutlinerMode::OnActorDescInstanceRemoved(FWorldPartitionActorDescInstance * InActorDescInstance)
```

Передаёт управление ApplicableUnloadedActors.Remove с аргументами InActorDescInstance. Сам вызов записан как отдельная инструкция.

AST · строки 2150–2153

```
2152 Вызывает ApplicableUnloadedActors.Remove(InActorDescInstance)
```

<a id="sym-176393"></a>

## FObjectMixerOutlinerMode::OnItemSelectionChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2155 · function

```
void FObjectMixerOutlinerMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr TreeItem,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

AST · строки 2155–2172

```
2157 Если (ShouldSyncSelectionToEditor())
2159   Вызывает SynchronizeAllSelectionsToEditor()
2162 Вызывает SelectedIDs.Empty()
2164 Вызывает Algo::TransformIf( SceneOutliner->GetSelection().SelectedItems, SelectedIDs, [](const TWeakPtr<ISceneOutlinerTreeItem>& Item) -> bool { return Item.IsValid(); }, [](const TWeakPtr<ISceneOutlinerTreeItem>& Item) -> FSceneOutlinerTreeItemID { return Item.Pin()->GetID(); } )
2171 Записывает в bShouldTemporarilyForceSelectionSyncToEditor значение false
```

<a id="sym-176394"></a>

## FObjectMixerOutlinerMode::OnItemSelectionChanged::__anondf2f8b2a3002

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2167 · function

```
bool FObjectMixerOutlinerMode::OnItemSelectionChanged::__anondf2f8b2a3002(const TWeakPtr<ISceneOutlinerTreeItem>& Item)
```

Лямбда AST · строки 2167–2167

```
2167 Захват лямбды — []
2167 Возвращает Item.IsValid()
```

<a id="sym-176395"></a>

## FObjectMixerOutlinerMode::OnItemSelectionChanged::__anondf2f8b2a3102

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2168 · function

```
FSceneOutlinerTreeItemID FObjectMixerOutlinerMode::OnItemSelectionChanged::__anondf2f8b2a3102(const TWeakPtr<ISceneOutlinerTreeItem>& Item)
```

Лямбда AST · строки 2168–2168

```
2168 Захват лямбды — []
2168 Возвращает Item.Pin()->GetID()
```

<a id="sym-176396"></a>

## FObjectMixerOutlinerMode::OnItemDoubleClick

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2174 · function

```
void FObjectMixerOutlinerMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 2174–2214

```
2177 Объявляет — TWeakObjectPtr<AActor> Actor = nullptr;
2178 Объявляет — constexpr ObjectMixerOutliner::FWeakActorSelectorAcceptingComponents Selector;
2179 Вызывает Selector(Item, Actor)
2181 Если (Actor.IsValid())
2183   Объявляет — ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Actor.Get());
2184   Если (LevelInstance && FSlateApplication::Get().GetModifierKeys().IsAltDown())
2186     Если (LevelInstance->CanEnterEdit())
2188       Вызывает LevelInstance->EnterEdit()
2190     Иначе
2190       Если (LevelInstance->CanExitEdit())
2192         Вызывает LevelInstance->ExitEdit()
2195   Иначе
2195     Если (Item->CanInteract())
2197       Объявляет — FSceneOutlinerItemSelection Selection(SceneOutliner->GetSelection());
2198       Если (Selection.Has<FActorTreeItem>())
2200         Объявляет — const bool bActiveViewportOnly = false;
2201         Вызывает GEditor->MoveViewportCamerasToActor(Selection.GetData<AActor*>(ObjectMixerOutliner::FActorSelector(this)), bActiveViewportOnly)
2204     Иначе
2206       Объявляет — const bool bActiveViewportOnly = false;
2207       Вызывает GEditor->MoveViewportCamerasToActor(*Actor.Get(), bActiveViewportOnly)
2210 Иначе
2210   Если (const FActorDescTreeItem* ActorDescItem = Item->CastTo<FActorDescTreeItem>())
2212     Вызывает ActorDescItem->FocusActorBounds()
```

<a id="sym-176397"></a>

## FObjectMixerOutlinerMode::OnFilterTextCommited

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2216 · function

```
void FObjectMixerOutlinerMode::OnFilterTextCommited(FSceneOutlinerItemSelection & Selection,ETextCommit::Type CommitType)
```

AST · строки 2216–2236

```
2218 Объявляет — const TArray<AActor*> Actors = Selection.GetData<AActor*>(ObjectMixerOutliner::FActorSelector(this));
2220 Объявляет — constexpr bool bShouldSelect = true;
2221 Объявляет — constexpr bool bSelectEvenIfHidden = false;
2222 Если (ShouldSyncSelectionToEditor())
2224   Вызывает SelectActorsInEditor(Actors, bShouldSelect, bSelectEvenIfHidden)
2226 Иначе
2228   Вызывает SelectActorsInMixer(Actors, bShouldSelect, bSelectEvenIfHidden)
2233 Вызывает SceneOutliner->SetKeyboardFocus()
2235 Вызывает SetAsMostRecentOutliner()
```

<a id="sym-176398"></a>

## FObjectMixerOutlinerMode::OnItemPassesFilters

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2238 · function

```
void FObjectMixerOutlinerMode::OnItemPassesFilters(const ISceneOutlinerTreeItem & Item)
```

AST · строки 2238–2248

```
2240 Если (const FActorTreeItem* const ActorItem = Item.CastTo<FActorTreeItem>())
2242   Вызывает ApplicableActors.Add(ActorItem->Actor)
2244 Иначе
2244   Если (const FActorDescTreeItem* const ActorDescItem = Item.CastTo<FActorDescTreeItem>(); ActorDescItem && ActorDescItem->IsValid())
2246     Вызывает ApplicableUnloadedActors.Add(ActorDescItem->ActorDescHandle)
```

<a id="sym-176399"></a>

## FObjectMixerOutlinerMode::OnKeyDown

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2250 · function

```
FReply FObjectMixerOutlinerMode::OnKeyDown(const FKeyEvent & InKeyEvent)
```

AST · строки 2250–2324

```
2252 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
2255 Если (InKeyEvent.GetKey() == EKeys::F2)
2257   Если (Selection.Num() == 1)
2259     Объявляет — FSceneOutlinerTreeItemPtr ItemToRename = Selection.SelectedItems[0].Pin();
2261     Если (ItemToRename.IsValid() && CanRenameItem(*ItemToRename) && ItemToRename->CanInteract())
2263       Вызывает SceneOutliner->SetPendingRenameItem(ItemToRename)
2264       Вызывает SceneOutliner->ScrollItemIntoView(ItemToRename)
2267     Возвращает FReply::Handled()
2272 Иначе
2272   Если (InKeyEvent.GetKey() == EKeys::F5)
2274     Вызывает SceneOutliner->FullRefresh()
2275     Возвращает FReply::Handled()
2280   Иначе
2280     Если (InKeyEvent.GetKey() == EKeys::Delete || InKeyEvent.GetKey() == EKeys::BackSpace)
2282       Если (SceneOutliner->GetSharedData().CustomDelete.IsBound())
2284         Вызывает SceneOutliner->GetSharedData().CustomDelete.Execute(Selection.SelectedItems)
2286       Иначе
2288         Если (RepresentingWorld.IsValid())
2290           Вызывает GUnrealEd->Exec(RepresentingWorld.Get(), TEXT("DELETE"))
2293       Возвращает FReply::Handled()
2300     Иначе
2302       Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
2303       Объявляет — const FInputChord CheckChord( InKeyEvent.GetKey(), EModifierKey::FromBools(ModifierKeys.IsControlDown(), ModifierKeys.IsAltDown(), ModifierKeys.IsShiftDown(), ModifierKeys.IsCommandDown()) );
2306       Если (FEditorViewportCommands::Get().FocusViewportToSelection->HasActiveChord(CheckChord))
2308         Если (Selection.Num() == 1)
2310           Объявляет — FSceneOutlinerTreeItemPtr ItemToFocus = Selection.SelectedItems[0].Pin();
2312           Если (ItemToFocus.IsValid())
2314             Вызывает SceneOutliner->ScrollItemIntoView(ItemToFocus)
2318           Возвращает FReply::Unhandled()
2323 Возвращает FReply::Unhandled()
```

<a id="sym-176400"></a>

## FObjectMixerOutlinerMode::CanDelete

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2326 · function

```
bool FObjectMixerOutlinerMode::CanDelete() const
```

AST · строки 2326–2331

```
2328 Объявляет — const FSceneOutlinerItemSelection ItemSelection = SceneOutliner->GetSelection();
2329 Объявляет — const uint32 NumberOfFolders = ItemSelection.Num<FFolderTreeItem>();
2330 Возвращает (NumberOfFolders > 0 && NumberOfFolders == ItemSelection.Num())
```

<a id="sym-176401"></a>

## FObjectMixerOutlinerMode::CanRename

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2333 · function

```
bool FObjectMixerOutlinerMode::CanRename() const
```

AST · строки 2333–2338

```
2335 Объявляет — const FSceneOutlinerItemSelection ItemSelection = SceneOutliner->GetSelection();
2336 Объявляет — const uint32 NumberOfFolders = ItemSelection.Num<FFolderTreeItem>();
2337 Возвращает (NumberOfFolders == 1 && NumberOfFolders == ItemSelection.Num())
```

<a id="sym-176402"></a>

## FObjectMixerOutlinerMode::CanRenameItem

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2340 · function

```
bool FObjectMixerOutlinerMode::CanRenameItem(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 2340–2344

```
2343 Возвращает (Item.IsValid() && (Item.IsA<FActorTreeItem>() || Item.IsA<FFolderTreeItem>()))
```

<a id="sym-176403"></a>

## FObjectMixerOutlinerMode::CanCut

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2346 · function

```
bool FObjectMixerOutlinerMode::CanCut() const
```

AST · строки 2346–2351

```
2348 Объявляет — const FSceneOutlinerItemSelection ItemSelection = SceneOutliner->GetSelection();
2349 Объявляет — const uint32 NumberOfFolders = ItemSelection.Num<FFolderTreeItem>();
2350 Возвращает (NumberOfFolders > 0 && NumberOfFolders == ItemSelection.Num())
```

<a id="sym-176404"></a>

## FObjectMixerOutlinerMode::CanCopy

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2353 · function

```
bool FObjectMixerOutlinerMode::CanCopy() const
```

AST · строки 2353–2358

```
2355 Объявляет — const FSceneOutlinerItemSelection ItemSelection = SceneOutliner->GetSelection();
2356 Объявляет — const uint32 NumberOfFolders = ItemSelection.Num<FFolderTreeItem>();
2357 Возвращает (NumberOfFolders > 0 && NumberOfFolders == ItemSelection.Num())
```

<a id="sym-176405"></a>

## FObjectMixerOutlinerMode::CanPaste

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2360 · function

```
bool FObjectMixerOutlinerMode::CanPaste() const
```

Возвращает результат CanPasteFoldersOnlyFromClipboard без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2360–2363

```
2362 Возвращает CanPasteFoldersOnlyFromClipboard()
```

<a id="sym-176406"></a>

## FObjectMixerOutlinerMode::HasErrors

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2365 · function

```
bool FObjectMixerOutlinerMode::HasErrors() const
```

AST · строки 2365–2386

```
2367 Если (RepresentingWorld.IsValid() && !bRepresentingWorldGameWorld && bRepresentingWorldPartitionedWorld)
2369   Если (UWorldPartition* const WorldPartition = RepresentingWorld->GetWorldPartition())
2371     Объявляет — bool bHasErrors = 0;
2373     Вызывает WorldPartition->ForEachActorDescContainerInstance([&bHasErrors](UActorDescContainerInstance* ActorDescContainerInstance) { if (ActorDescContainerInstance->GetContainer()->HasInvalidActors()) { bHasErrors = true; } })
2381     Возвращает bHasErrors
2385 Возвращает false
```

<a id="sym-176407"></a>

## FObjectMixerOutlinerMode::HasErrors::__anondf2f8b2a3202

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2374 · function

```
FObjectMixerOutlinerMode::HasErrors::__anondf2f8b2a3202(UActorDescContainerInstance* ActorDescContainerInstance)
```

Лямбда AST · строки 2374–2379

```
2373 Захват лямбды — [&bHasErrors]
2375 Если (ActorDescContainerInstance->GetContainer()->HasInvalidActors())
2377   Записывает в bHasErrors значение true
```

<a id="sym-176408"></a>

## FObjectMixerOutlinerMode::GetErrorsText

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2388 · function

```
FText FObjectMixerOutlinerMode::GetErrorsText() const
```

Возвращает результат LOCTEXT с аргументами "WorldHasInvalidActorFiles", "The world contains invalid actor files. Click the Repair button to repair them.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2388–2391

```
2390 Возвращает LOCTEXT("WorldHasInvalidActorFiles", "The world contains invalid actor files. Click the Repair button to repair them.")
```

<a id="sym-176409"></a>

## FObjectMixerOutlinerMode::RepairErrors

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2393 · function

```
void FObjectMixerOutlinerMode::RepairErrors() const
```

AST · строки 2393–2471

```
2395 Если (!bRepresentingWorldGameWorld && bRepresentingWorldPartitionedWorld)
2397   Если (UWorldPartition* const WorldPartition = RepresentingWorld->GetWorldPartition())
2399     Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
2400     Объявляет — ISourceControlProvider& SourceControlProvider = SourceControlModule.GetProvider();
2402     Объявляет — TArray<FAssetData> InvalidActorAssets;
2403     Вызывает WorldPartition->ForEachActorDescContainerInstance([&InvalidActorAssets](UActorDescContainerInstance* ActorDescContainerInstance) { for (const FAssetData& InvalidActor : ActorDescContainerInstance->GetContainer()->GetInvalidActors()) { InvalidActorAssets.Add(InvalidActor); } ActorDescContainerInstance->GetContainer()->ClearInvalidActors(); })
2412     Объявляет — TArray<FString> ActorFilesToDelete;
2413     Объявляет — TArray<FString> ActorFilesToRevert;
2415     Объявляет — FScopedSlowTask SlowTask(InvalidActorAssets.Num(), LOCTEXT("UpdatingSourceControlStatus", "Updating source control status..."));
2416     Вызывает SlowTask.MakeDialogDelayed(1.0f)
2418     Перебор — for (const FAssetData& InvalidActorAsset : InvalidActorAssets)
2420       Объявляет — FPackagePath PackagePath;
2421       Если (FPackagePath::TryFromPackageName(InvalidActorAsset.PackageName, PackagePath))
2423         Объявляет — const FString ActorFile = PackagePath.GetLocalFullPath();
2424         Объявляет — FSourceControlStatePtr SCState = SourceControlProvider.GetState(ActorFile, EStateCacheUsage::ForceUpdate);
2426         Если (SCState.IsValid() && SCState->IsSourceControlled())
2428           Если (SCState->IsAdded())
2430             Вызывает ActorFilesToRevert.Add(ActorFile)
2432           Иначе
2434             Если (SCState->IsCheckedOut())
2436               Вызывает ActorFilesToRevert.Add(ActorFile)
2439             Вызывает ActorFilesToDelete.Add(ActorFile)
2442         Иначе
2444           Вызывает IFileManager::Get().Delete(*ActorFile, false, true)
2448       Вызывает SlowTask.EnterProgressFrame(1)
2452     Если (ActorFilesToRevert.Num() || ActorFilesToDelete.Num())
2454       Объявляет — FScopedSlowTask SlowTask(ActorFilesToRevert.Num() + ActorFilesToDelete.Num(), LOCTEXT("DeletingFiles", "Deleting files..."));
2455       Вызывает SlowTask.MakeDialogDelayed(1.0f)
2457       Если (ActorFilesToRevert.Num())
2459         Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FRevert>(), ActorFilesToRevert)
2460         Вызывает SlowTask.EnterProgressFrame(ActorFilesToRevert.Num())
2463       Если (ActorFilesToDelete.Num())
2465         Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FDelete>(), ActorFilesToDelete)
2466         Вызывает SlowTask.EnterProgressFrame(ActorFilesToDelete.Num())
```

<a id="sym-176410"></a>

## FObjectMixerOutlinerMode::RepairErrors::__anondf2f8b2a3302

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2404 · function

```
FObjectMixerOutlinerMode::RepairErrors::__anondf2f8b2a3302(UActorDescContainerInstance* ActorDescContainerInstance)
```

Лямбда AST · строки 2404–2410

```
2403 Захват лямбды — [&InvalidActorAssets]
2405 Перебор — for (const FAssetData& InvalidActor : ActorDescContainerInstance->GetContainer()->GetInvalidActors())
2407   Вызывает InvalidActorAssets.Add(InvalidActor)
2409 Вызывает ActorDescContainerInstance->GetContainer()->ClearInvalidActors()
```

<a id="sym-176411"></a>

## FObjectMixerOutlinerMode::CanPasteFoldersOnlyFromClipboard

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2473 · function

```
bool FObjectMixerOutlinerMode::CanPasteFoldersOnlyFromClipboard() const
```

AST · строки 2473–2480

```
2477 Объявляет — FString PasteString;
2478 Вызывает FPlatformApplicationMisc::ClipboardPaste(PasteString)
2479 Возвращает PasteString.StartsWith("BEGIN FOLDERLIST")
```

<a id="sym-176412"></a>

## FObjectMixerOutlinerMode::GetFolderNamesFromPayload

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2482 · function

```
bool FObjectMixerOutlinerMode::GetFolderNamesFromPayload(const FSceneOutlinerDragDropPayload & InPayload,TArray<FName> & OutFolders,FFolder::FRootObject & OutCommonRootObject) const
```

AST · строки 2482–2485

```
2484 Возвращает FFolder::GetFolderPathsAndCommonRootObject(InPayload.GetData<FFolder>(ObjectMixerOutliner::FFolderPathSelector()), OutFolders, OutCommonRootObject)
```

<a id="sym-176413"></a>

## FObjectMixerOutlinerMode::CreateDragDropOperation

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2487 · function

```
TSharedPtr<FDragDropOperation> FObjectMixerOutlinerMode::CreateDragDropOperation(const FPointerEvent & MouseEvent,const TArray<FSceneOutlinerTreeItemPtr> & InTreeItems) const
```

AST · строки 2487–2519

```
2489 Объявляет — FSceneOutlinerDragDropPayload DraggedObjects(InTreeItems);
2492 Если (DraggedObjects.Has<FActorTreeItem>() && !DraggedObjects.Has<FComponentTreeItem>() && !DraggedObjects.Has<FFolderTreeItem>())
2494   Возвращает FActorDragDropGraphEdOp::New(DraggedObjects.GetData<TWeakObjectPtr<AActor>>(ObjectMixerOutliner::FWeakActorSelector()))
2497 Объявляет — TSharedPtr<FSceneOutlinerDragDropOp> OutlinerOp = MakeShareable(new FSceneOutlinerDragDropOp());
2499 Если (DraggedObjects.Has<FActorTreeItem>() || DraggedObjects.Has<FComponentTreeItem>())
2501   Объявляет — TSharedPtr<FActorDragDropOp> ActorOperation = MakeShareable(new FActorDragDropGraphEdOp);
2502   Вызывает ActorOperation->Init(DraggedObjects.GetData<TWeakObjectPtr<AActor>>(ObjectMixerOutliner::FWeakActorSelectorAcceptingComponents()))
2503   Вызывает OutlinerOp->AddSubOp(ActorOperation)
2506 Если (DraggedObjects.Has<FFolderTreeItem>())
2508   Объявляет — FFolder::FRootObject CommonRootObject;
2509   Объявляет — TArray<FName> DraggedFolders;
2510   Если (GetFolderNamesFromPayload(DraggedObjects, DraggedFolders, CommonRootObject))
2512     Объявляет — TSharedPtr<FFolderDragDropOp> FolderOperation = MakeShareable(new FFolderDragDropOp);
2513     Вызывает FolderOperation->Init(DraggedFolders, RepresentingWorld.Get(), CommonRootObject)
2514     Вызывает OutlinerOp->AddSubOp(FolderOperation)
2517 Вызывает OutlinerOp->Construct()
2518 Возвращает OutlinerOp
```

<a id="sym-176414"></a>

## FObjectMixerOutlinerMode::ParseDragDrop

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2521 · function

```
bool FObjectMixerOutlinerMode::ParseDragDrop(FSceneOutlinerDragDropPayload & OutPayload,const FDragDropOperation & Operation) const
```

AST · строки 2521–2552

```
2523 Если (Operation.IsOfType<FSceneOutlinerDragDropOp>())
2525   Объявляет — const auto& OutlinerOp = static_cast<const FSceneOutlinerDragDropOp&>(Operation);
2526   Если (const auto& FolderOp = OutlinerOp.GetSubOp<FFolderDragDropOp>())
2528     Перебор — for (const auto& Folder : FolderOp->Folders)
2530       Вызывает OutPayload.DraggedItems.Add(SceneOutliner->GetTreeItem(FFolder(FolderOp->RootObject, Folder)))
2533   Если (const auto& ActorOp = OutlinerOp.GetSubOp<FActorDragDropOp>())
2535     Перебор — for (const auto& Actor : ActorOp->Actors)
2537       Вызывает OutPayload.DraggedItems.Add(SceneOutliner->GetTreeItem(Actor.Get()))
2540   Возвращает true
2542 Иначе
2542   Если (Operation.IsOfType<FActorDragDropOp>())
2544     Перебор — for (const TWeakObjectPtr<AActor>& Actor : static_cast<const FActorDragDropOp&>(Operation).Actors)
2546       Вызывает OutPayload.DraggedItems.Add(SceneOutliner->GetTreeItem(Actor.Get()))
2548     Возвращает true
2551 Возвращает false
```

<a id="sym-176415"></a>

## FObjectMixerOutlinerMode::GetWorldDefaultRootFolder

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2554 · function

```
FFolder FObjectMixerOutlinerMode::GetWorldDefaultRootFolder() const
```

AST · строки 2554–2557

```
2556 Возвращает FFolder::GetWorldRootFolder(RepresentingWorld.Get())
```

<a id="sym-176416"></a>

## FObjectMixerOutlinerMode::SynchronizeComponentAndActorSelection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2559 · function

```
void FObjectMixerOutlinerMode::SynchronizeComponentAndActorSelection()
```

AST · строки 2559–2655

```
2563 Объявляет — TArray<UActorComponent*> SelectedComponents = GetSelectedComponentsInEditor();
2566 Объявляет — const FSceneOutlinerItemSelection Selection(SceneOutliner->GetSelection());
2567 Объявляет — auto DeselectComponents = [this, &SelectedComponents](FComponentTreeItem& Item) { if (!Item.Component.IsValid() || !SelectedComponents.Contains(Item.Component.Get())) { SceneOutliner->SetItemSelection(Item.AsShared(), false); return; } };
2575 Вызывает Selection.ForEachItem<FComponentTreeItem>(DeselectComponents)
2577 Объявляет — TArray<AActor*> SelectedActors = GetSelectedActorsInEditor();
2582 Перебор — for (UActorComponent* Component : SelectedComponents)
2584   Если (Component)
2586     Вызывает SelectedActors.Remove(Component->GetOwner())
2591 Объявляет — auto DeselectActors = [this, &SelectedActors](FActorTreeItem& Item) { if (!Item.Actor.IsValid() || !SelectedActors.Contains(Item.Actor.Get())) { SceneOutliner->SetItemSelection(Item.AsShared(), false); } };
2598 Вызывает Selection.ForEachItem<FActorTreeItem>(DeselectActors)
2601 Объявляет — bool bSelectorInSelectionSet = false;
2603 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems;
2604 Перебор — for (UActorComponent* Component : SelectedComponents)
2606   Если (FSceneOutlinerTreeItemPtr ComponentItem = SceneOutliner->GetTreeItem(Component))
2608     Если (!bSelectorInSelectionSet && SceneOutliner->HasSelectorFocus(ComponentItem))
2610       Записывает в bSelectorInSelectionSet значение true
2613     Вызывает SelectedItems.Add(ComponentItem)
2617 Вызывает Selection.ForEachItem<FObjectMixerEditorListRowUObject>([this, &SelectedActors](FObjectMixerEditorListRowUObject& Item) { if (UObject* Object = Item.ObjectSoftPtr.Get()) { if (AActor* Actor = Object->GetTypedOuter<AActor>()) { if (!SelectedActors.Contains(Actor)) { // If there is a subobject currently selected whose parent is not in the selection being synced, deselect it SceneOutliner->SetItemSelection(Item.AsShared(), false); } else { // Otherwise, don't reselect the parent actor as one of its subobjects is already selected, to avoid multi-select issues SelectedActors.Remove(Actor); } } } })
2637 Перебор — for (AActor* Actor : SelectedActors)
2639   Если (FSceneOutlinerTreeItemPtr ActorItem = SceneOutliner->GetTreeItem(Actor))
2641     Если (!bSelectorInSelectionSet && SceneOutliner->HasSelectorFocus(ActorItem))
2643       Записывает в bSelectorInSelectionSet значение true
2646     Вызывает SelectedItems.Add(ActorItem)
2651 Объявляет — ESelectInfo::Type SelectInfo = bSelectorInSelectionSet ? ESelectInfo::Direct : ESelectInfo::OnMouseClick;
2652 Вызывает SceneOutliner->AddToSelection(SelectedItems, SelectInfo)
2654 Вызывает FSceneOutlinerDelegates::Get().SelectionChanged.Broadcast()
```

<a id="sym-176417"></a>

## FObjectMixerOutlinerMode::SynchronizeComponentAndActorSelection::__anondf2f8b2a3402

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2568 · function

```
FObjectMixerOutlinerMode::SynchronizeComponentAndActorSelection::__anondf2f8b2a3402(FComponentTreeItem& Item)
```

Лямбда AST · строки 2568–2574

```
2567 Захват лямбды — [this, &SelectedComponents]
2569 Если (!Item.Component.IsValid() || !SelectedComponents.Contains(Item.Component.Get()))
2571   Вызывает SceneOutliner->SetItemSelection(Item.AsShared(), false)
2572   Завершает вызов без значения
```

<a id="sym-176418"></a>

## FObjectMixerOutlinerMode::SynchronizeComponentAndActorSelection::__anondf2f8b2a3502

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2592 · function

```
FObjectMixerOutlinerMode::SynchronizeComponentAndActorSelection::__anondf2f8b2a3502(FActorTreeItem& Item)
```

Лямбда AST · строки 2592–2597

```
2591 Захват лямбды — [this, &SelectedActors]
2593 Если (!Item.Actor.IsValid() || !SelectedActors.Contains(Item.Actor.Get()))
2595   Вызывает SceneOutliner->SetItemSelection(Item.AsShared(), false)
```

<a id="sym-176419"></a>

## FObjectMixerOutlinerMode::SynchronizeComponentAndActorSelection::__anondf2f8b2a3602

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2618 · function

```
FObjectMixerOutlinerMode::SynchronizeComponentAndActorSelection::__anondf2f8b2a3602(FObjectMixerEditorListRowUObject& Item)
```

Лямбда AST · строки 2618–2635

```
2617 Захват лямбды — [this, &SelectedActors]
2619 Если (UObject* Object = Item.ObjectSoftPtr.Get())
2621   Если (AActor* Actor = Object->GetTypedOuter<AActor>())
2623     Если (!SelectedActors.Contains(Actor))
2626       Вызывает SceneOutliner->SetItemSelection(Item.AsShared(), false)
2628     Иначе
2631       Вызывает SelectedActors.Remove(Actor)
```

<a id="sym-176420"></a>

## FObjectMixerOutlinerMode::SynchronizeSelectedActorDescs

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2657 · function

```
void FObjectMixerOutlinerMode::SynchronizeSelectedActorDescs()
```

AST · строки 2657–2670

```
2659 Если (UWorldPartitionSubsystem* WorldPartitionSubsystem = UWorld::GetSubsystem<UWorldPartitionSubsystem>(RepresentingWorld.Get()))
2661   Объявляет — const FSceneOutlinerItemSelection Selection = SceneOutliner->GetSelection();
2662   Объявляет — TArray<FWorldPartitionHandle> SelectedActorHandles = Selection.GetData<FWorldPartitionHandle>(ObjectMixerOutliner::FActorHandleSelector());
2664   Вызывает WorldPartitionSubsystem->SelectedActorHandles.Empty()
2665   Перебор — for (const FWorldPartitionHandle& ActorHandle : SelectedActorHandles)
2667     Вызывает WorldPartitionSubsystem->SelectedActorHandles.Add(ActorHandle)
```

<a id="sym-176421"></a>

## FObjectMixerOutlinerMode::SynchronizeSubObjectSelection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2672 · function

```
void FObjectMixerOutlinerMode::SynchronizeSubObjectSelection()
```

AST · строки 2672–2728

```
2674 Объявляет — TArray<UObject*> SelectedSubObjects = GetSelectedSubObjectsInEditor();
2676 Если (SelectedSubObjects.IsEmpty())
2678   Завершает вызов без значения
2681 Объявляет — const FSceneOutlinerItemSelection Selection = SceneOutliner->GetSelection();
2684 Вызывает Selection.ForEachItem<FObjectMixerEditorListRowUObject>([this, &SelectedSubObjects](FObjectMixerEditorListRowUObject& Item) { if (!Item.ObjectSoftPtr.IsValid() || !SelectedSubObjects.Contains(Item.ObjectSoftPtr.Get())) { SceneOutliner->SetItemSelection(Item.AsShared(), false); } })
2693 Объявляет — TArray<AActor*> OwningActors;
2694 Вызывает Algo::Transform(SelectedSubObjects, OwningActors, [](const UObject* Object) { return Object->GetTypedOuter<AActor>(); })
2699 Вызывает Selection.ForEachItem<FActorTreeItem>([this, &OwningActors](FActorTreeItem& Item) { if (Item.Actor.IsValid() && OwningActors.Contains(Item.Actor.Get())) { SceneOutliner->SetItemSelection(Item.AsShared(), false); } })
2707 Объявляет — bool bSelectorInSelectionSet = false;
2709 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems;
2710 Перебор — for (UObject* SubObject : SelectedSubObjects)
2712   Если (FSceneOutlinerTreeItemPtr ObjectItem = SceneOutliner->GetTreeItem(SubObject))
2714     Если (!bSelectorInSelectionSet && SceneOutliner->HasSelectorFocus(ObjectItem))
2716       Записывает в bSelectorInSelectionSet значение true
2719     Вызывает SelectedItems.Add(ObjectItem)
2724 Объявляет — ESelectInfo::Type SelectInfo = bSelectorInSelectionSet ? ESelectInfo::Direct : ESelectInfo::OnMouseClick;
2725 Вызывает SceneOutliner->AddToSelection(SelectedItems, SelectInfo)
2727 Вызывает FSceneOutlinerDelegates::Get().SelectionChanged.Broadcast()
```

<a id="sym-176422"></a>

## FObjectMixerOutlinerMode::SynchronizeSubObjectSelection::__anondf2f8b2a3702

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2685 · function

```
FObjectMixerOutlinerMode::SynchronizeSubObjectSelection::__anondf2f8b2a3702(FObjectMixerEditorListRowUObject& Item)
```

Лямбда AST · строки 2685–2690

```
2684 Захват лямбды — [this, &SelectedSubObjects]
2686 Если (!Item.ObjectSoftPtr.IsValid() || !SelectedSubObjects.Contains(Item.ObjectSoftPtr.Get()))
2688   Вызывает SceneOutliner->SetItemSelection(Item.AsShared(), false)
```

<a id="sym-176423"></a>

## FObjectMixerOutlinerMode::SynchronizeSubObjectSelection::__anondf2f8b2a3802

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2695 · function

```
FObjectMixerOutlinerMode::SynchronizeSubObjectSelection::__anondf2f8b2a3802(const UObject* Object)
```

Лямбда AST · строки 2695–2697

```
2694 Захват лямбды — []
2696 Возвращает Object->GetTypedOuter<AActor>()
```

<a id="sym-176424"></a>

## FObjectMixerOutlinerMode::SynchronizeSubObjectSelection::__anondf2f8b2a3902

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2700 · function

```
FObjectMixerOutlinerMode::SynchronizeSubObjectSelection::__anondf2f8b2a3902(FActorTreeItem& Item)
```

Лямбда AST · строки 2700–2705

```
2699 Захват лямбды — [this, &OwningActors]
2701 Если (Item.Actor.IsValid() && OwningActors.Contains(Item.Actor.Get()))
2703   Вызывает SceneOutliner->SetItemSelection(Item.AsShared(), false)
```

<a id="sym-176425"></a>

## FObjectMixerOutlinerMode::ValidateDrop

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 2730 · function

```
FSceneOutlinerDragValidationInfo FObjectMixerOutlinerMode::ValidateDrop(const ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

AST · строки 2730–3029

```
2732 Если (const UObjectMixerObjectFilter* Filter = GetListModelPtr().Pin()->GetMainObjectFilterInstance())
2734   Если (Filter->HasCustomDropHandling(DropTarget))
2736     Возвращает Filter->ValidateDrop(DropTarget, Payload)
2740 Если (Payload.Has<FFolderTreeItem>())
2742   Объявляет — FFolder::FRootObject TargetRootObject = DropTarget.GetRootObject();
2743   Объявляет — FFolder::FRootObject CommonPayloadFoldersRootObject;
2744   Объявляет — TArray<FName> PayloadFolders;
2745   Объявляет — const bool bHasCommonRootObject = GetFolderNamesFromPayload(Payload, PayloadFolders, CommonPayloadFoldersRootObject);
2746   Если (!bHasCommonRootObject)
2748     Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("CantMoveFoldersWithMultipleRoots", "Cannot move folders with multiple roots"))
2750   Иначе
2750     Если (CommonPayloadFoldersRootObject != TargetRootObject)
2752       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("CantChangeFoldersRoot", "Cannot change folders root"))
2756 Если (const FActorTreeItem* ActorItem = DropTarget.CastTo<FActorTreeItem>())
2758   Объявляет — const AActor* ActorTarget = ActorItem->Actor.Get();
2759   Если (!ActorTarget)
2761     Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText())
2764   Объявляет — const ILevelInstanceInterface* LevelInstanceTarget = Cast<ILevelInstanceInterface>(ActorTarget);
2765   Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>();
2766   Если (LevelInstanceTarget)
2768     Вызывает check(LevelInstanceSubsystem)
2769     Если (!LevelInstanceTarget->IsEditing())
2771       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("Error_AttachToClosedLevelInstance", "Cannot attach to LevelInstance which is not being edited"))
2774   Иначе
2776     Если (Payload.Has<FFolderTreeItem>())
2778       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("FoldersOnActorError", "Cannot attach folders to actors"))
2781     Если (!Payload.Has<FActorTreeItem>())
2783       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText())
2787   Объявляет — FText AttachErrorMsg;
2788   Объявляет — bool bCanAttach = true;
2789   Объявляет — bool bDraggedOntoAttachmentParent = true;
2790   Объявляет — const auto& DragActors = Payload.GetData<TWeakObjectPtr<AActor>>(ObjectMixerOutliner::FWeakActorSelector());
2791   Перебор — for (const auto& DragActorPtr : DragActors)
2793     Объявляет — AActor* DragActor = DragActorPtr.Get();
2794     Если (DragActor)
2796       Если (bCanAttach)
2798         Если (LevelInstanceSubsystem)
2801           Если (const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(DragActor))
2803             Если (!ParentLevelInstance->IsEditing())
2805               Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("Error_RemoveEditingLevelInstance", "Cannot detach from a LevelInstance which is not being edited"))
2809           Если (!LevelInstanceSubsystem->CanMoveActorToLevel(DragActor, &AttachErrorMsg))
2811             Записывает в bCanAttach значение bDraggedOntoAttachmentParent = false
2812             Выходит из ближайшего цикла или switch — break;
2816         Если (DragActor->IsChildActor())
2818           Записывает в AttachErrorMsg значение FText::Format(LOCTEXT("Error_AttachChildActor", "Cannot move {0} as it is a child actor."), FText::FromString(DragActor->GetActorLabel()))
2819           Записывает в bCanAttach значение bDraggedOntoAttachmentParent = false
2820           Выходит из ближайшего цикла или switch — break;
2822         Если (!LevelInstanceTarget && !GEditor->CanParentActors(ActorTarget, DragActor, &AttachErrorMsg))
2824           Записывает в bCanAttach значение false
2828       Если (DragActor->GetSceneOutlinerParent() != ActorTarget)
2830         Записывает в bDraggedOntoAttachmentParent значение false
2835   Объявляет — const FText ActorLabel = FText::FromString(ActorTarget->GetActorLabel());
2836   Если (bDraggedOntoAttachmentParent)
2838     Если (DragActors.Num() == 1)
2840       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleDetach, ActorLabel)
2842     Иначе
2844       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleMultipleDetach, ActorLabel)
2847   Иначе
2847     Если (bCanAttach)
2849       Если (DragActors.Num() == 1)
2851         Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleAttach, ActorLabel)
2853       Иначе
2855         Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleMultipleAttach, ActorLabel)
2858     Иначе
2860       Если (DragActors.Num() == 1)
2862         Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, AttachErrorMsg)
2864       Иначе
2866         Объявляет — const FText ReasonText = FText::Format(LOCTEXT("DropOntoText", "{0}. {1}"), ActorLabel, AttachErrorMsg);
2867         Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleMultipleAttach, ReasonText)
2871 Иначе
2871   Если (DropTarget.IsA<FFolderTreeItem>() || DropTarget.IsA<FWorldTreeItem>() || DropTarget.IsA<FLevelTreeItem>())
2873     Объявляет — const FFolderTreeItem* FolderItem = DropTarget.CastTo<FFolderTreeItem>();
2874     Объявляет — const FLevelTreeItem* LevelItem = DropTarget.CastTo<FLevelTreeItem>();
2876     Объявляет — const FFolder DestinationPath = FolderItem ? FolderItem->GetFolder() : (LevelItem ? FFolder(FFolder::GetOptionalFolderRootObject(LevelItem->Level.Get()).Get(FFolder::GetInvalidRootObject())) : GetWorldDefaultRootFolder());
2877     Объявляет — const FFolder::FRootObject& DestinationRootObject = DestinationPath.GetRootObject();
2878     Объявляет — ILevelInstanceInterface* LevelInstanceTarget = Cast<ILevelInstanceInterface>(DestinationPath.GetRootObjectPtr());
2879     Если (LevelInstanceTarget && !LevelInstanceTarget->IsEditing())
2881       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("Error_DragInNonEditingLevelInstance", "Cannot drag into a LevelInstance which is not being edited"))
2884     Если (Payload.Has<FFolderTreeItem>())
2886       Объявляет — FFolder::FRootObject CommonFolderRootObject;
2887       Объявляет — TArray<FName> DraggedFolders;
2888       Если (GetFolderNamesFromPayload(Payload, DraggedFolders, CommonFolderRootObject))
2891         Перебор — for (const FName& DraggedFolder : DraggedFolders)
2893           Объявляет — const FName Leaf = FEditorFolderUtils::GetLeafName(DraggedFolder);
2894           Объявляет — const FName Parent = FEditorFolderUtils::GetParentPath(DraggedFolder);
2896           Если ((CommonFolderRootObject != DestinationRootObject) && FFolder::IsRootObjectValid(CommonFolderRootObject) && FFolder::IsRootObjectValid(DestinationRootObject))
2898             Объявляет — FFormatNamedArguments Args;
2899             Вызывает Args.Add(TEXT("SourceName"), FText::FromName(Leaf))
2900             Объявляет — FText Text = FText::Format(LOCTEXT("CantChangeFolderRoot", "Cannot change {SourceName} folder root"), Args);
2901             Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, Text)
2904           Если (Parent == DestinationPath.GetPath())
2906             Объявляет — FFormatNamedArguments Args;
2907             Вызывает Args.Add(TEXT("SourceName"), FText::FromName(Leaf))
2909             Объявляет — FText Text;
2910             Если (DestinationPath.IsNone())
2912               Записывает в Text значение FText::Format(LOCTEXT("FolderAlreadyAssignedRoot", "{SourceName} is already assigned to root"), Args)
2914             Иначе
2916               Вызывает Args.Add(TEXT("DestPath"), FText::FromName(DestinationPath.GetPath()))
2917               Записывает в Text значение FText::Format(LOCTEXT("FolderAlreadyAssigned", "{SourceName} is already assigned to {DestPath}"), Args)
2920             Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, Text)
2923           Объявляет — const FString DragFolderPath = DraggedFolder.ToString();
2924           Объявляет — const FString LeafName = Leaf.ToString();
2925           Объявляет — const FString DstFolderPath = DestinationPath.IsNone() ? FString() : DestinationPath.ToString();
2926           Объявляет — const FString NewPath = DstFolderPath / LeafName;
2928           Если (FActorFolders::Get().ContainsFolder(*RepresentingWorld, FFolder(DestinationRootObject, FName(*NewPath))))
2931             Объявляет — FFormatNamedArguments Args;
2932             Вызывает Args.Add(TEXT("DragName"), FText::FromString(LeafName))
2933             Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText::Format(LOCTEXT("FolderAlreadyExistsRoot", "A folder called \"{DragName}\" already exists at this level"), Args))
2936           Иначе
2936             Если (DragFolderPath == DstFolderPath || DstFolderPath.StartsWith(DragFolderPath + "/"))
2939               Объявляет — FFormatNamedArguments Args;
2940               Вызывает Args.Add(TEXT("FolderPath"), FText::FromName(DraggedFolder))
2941               Возвращает FSceneOutlinerDragValidationInfo( ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText::Format(LOCTEXT("ChildOfItself", "Cannot move \"{FolderPath}\" to be a child of itself"), Args))
2949     Если (Payload.Has<FActorTreeItem>())
2951       Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>();
2953       Перебор — for (const TWeakObjectPtr<AActor>& WeakActor : Payload.GetData<TWeakObjectPtr<AActor>>(ObjectMixerOutliner::FWeakActorSelector()))
2955         Объявляет — const AActor* Actor = WeakActor.Get();
2957         Объявляет — bool bActorContainedInLevelInstance = false;
2958         Если (LevelInstanceSubsystem)
2960           Если (const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(Actor))
2962             Если (!ParentLevelInstance->IsEditing())
2964               Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, LOCTEXT("Error_RemoveEditingLevelInstance", "Cannot detach from a LevelInstance which is not being edited"))
2966             Записывает в bActorContainedInLevelInstance значение true
2969           Если (const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Actor))
2971             Объявляет — FText Reason;
2972             Если (!LevelInstanceSubsystem->CanMoveActorToLevel(Actor, &Reason))
2974               Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, Reason)
2979         Если (Actor->IsChildActor())
2981           Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText::Format(LOCTEXT("Error_AttachChildActor", "Cannot move {0} as it is a child actor."), FText::FromString(Actor->GetActorLabel())))
2983         Иначе
2983           Если ((Actor->GetFolderRootObject() != DestinationRootObject) && FFolder::IsRootObjectValid(Actor->GetFolderRootObject()) && FFolder::IsRootObjectValid(DestinationRootObject))
2985             Объявляет — FFormatNamedArguments Args;
2986             Вызывает Args.Add(TEXT("SourceName"), FText::FromString(Actor->GetActorLabel()))
2987             Объявляет — FText Text = FText::Format(LOCTEXT("CantChangeActorRoot", "Cannot change {SourceName} folder root"), Args);
2988             Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, Text)
2990           Иначе
2990             Если (Actor->GetFolder() == DestinationPath && !Actor->GetSceneOutlinerParent() && !bActorContainedInLevelInstance)
2992               Объявляет — FFormatNamedArguments Args;
2993               Вызывает Args.Add(TEXT("SourceName"), FText::FromString(Actor->GetActorLabel()))
2995               Объявляет — FText Text;
2996               Если (DestinationPath.IsNone())
2998                 Записывает в Text значение FText::Format(LOCTEXT("FolderAlreadyAssignedRoot", "{SourceName} is already assigned to root"), Args)
3000               Иначе
3002                 Вызывает Args.Add(TEXT("DestPath"), FText::FromName(DestinationPath.GetPath()))
3003                 Записывает в Text значение FText::Format(LOCTEXT("FolderAlreadyAssigned", "{SourceName} is already assigned to {DestPath}"), Args)
3006               Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, Text)
3012     Если (DestinationPath.IsNone())
3014       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, LOCTEXT("MoveToRoot", "Move to root"))
3016     Иначе
3018       Объявляет — FFormatNamedArguments Args;
3019       Вызывает Args.Add(TEXT("DestPath"), FText::FromName(DestinationPath.GetPath()))
3020       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FText::Format(LOCTEXT("MoveInto", "Move into \"{DestPath}\""), Args))
3023   Иначе
3023     Если (DropTarget.IsA<FComponentTreeItem>())
3026       Возвращает FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FText())
3028 Возвращает FSceneOutlinerDragValidationInfo::Invalid()
```

<a id="sym-176426"></a>

## FObjectMixerOutlinerMode::OnDrop

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3031 · function

```
void FObjectMixerOutlinerMode::OnDrop(ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

AST · строки 3031–3306

```
3033 Если (const UObjectMixerObjectFilter* Filter = GetListModelPtr().Pin()->GetMainObjectFilterInstance())
3035   Если (Filter->HasCustomDropHandling(DropTarget))
3037     Вызывает Filter->OnDrop(DropTarget, Payload, ValidationInfo)
3038     Завершает вызов без значения
3042 Если (const FActorTreeItem* ActorItem = DropTarget.CastTo<FActorTreeItem>())
3044   Объявляет — AActor* DropActor = ActorItem->Actor.Get();
3045   Если (!DropActor)
3047     Завершает вызов без значения
3050   Объявляет — FMessageLog EditorErrors("EditorErrors");
3051   Вызывает EditorErrors.NewPage(LOCTEXT("ActorAttachmentsPageLabel", "Actor attachment"))
3053   Если (ValidationInfo.CompatibilityType == ESceneOutlinerDropCompatibility::CompatibleMultipleDetach || ValidationInfo.CompatibilityType == ESceneOutlinerDropCompatibility::CompatibleDetach)
3055     Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_DetachActors", "Detach actors"));
3057     Объявляет — TArray<TWeakObjectPtr<AActor>> DraggedActors = Payload.GetData<TWeakObjectPtr<AActor>>(ObjectMixerOutliner::FWeakActorSelector());
3058     Перебор — for (const auto& WeakActor : DraggedActors)
3060       Если (auto* DragActor = WeakActor.Get())
3063         Объявляет — USceneComponent* RootComp = DragActor->GetRootComponent();
3064         Если (RootComp && RootComp->GetAttachParent())
3066           Объявляет — AActor* OldParent = RootComp->GetAttachParent()->GetOwner();
3068           Вызывает OldParent->Modify(/*bAlwaysMarkDirty=*/false)
3069           Вызывает RootComp->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
3071           Вызывает DragActor->SetFolderPath_Recursively(OldParent->GetFolderPath())
3076   Иначе
3076     Если (ValidationInfo.CompatibilityType == ESceneOutlinerDropCompatibility::CompatibleMultipleAttach || ValidationInfo.CompatibilityType == ESceneOutlinerDropCompatibility::CompatibleAttach)
3080       Если (ILevelInstanceInterface* TargetLevelInstance = Cast<ILevelInstanceInterface>(DropActor))
3082         Вызывает check(TargetLevelInstance->IsEditing())
3083         Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_MoveActorsToLevelInstance", "Move actors to LevelInstance"));
3085         Объявляет — const FFolder DestinationPath = FFolder(FFolder::FRootObject(DropActor));
3086         Объявляет — auto MoveToDestination = [&DestinationPath](FFolderTreeItem& Item) { Item.MoveTo(DestinationPath); };
3090         Вызывает Payload.ForEachItem<FFolderTreeItem>(MoveToDestination)
3093         Объявляет — TArray<AActor*> DraggedActors = Payload.GetData<AActor*>(ObjectMixerOutliner::FActorSelector(this));
3094         Перебор — for (auto& Actor : DraggedActors)
3096           Вызывает Actor->SetFolderPath_Recursively(FName())
3099         Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>();
3100         Вызывает check(LevelInstanceSubsystem)
3101         Вызывает LevelInstanceSubsystem->MoveActorsTo(TargetLevelInstance, DraggedActors)
3103       Иначе
3105         Объявляет — auto PerformAttachment = [](FName SocketName, TWeakObjectPtr<AActor> Parent, const TArray<TWeakObjectPtr<AActor>> NewAttachments) { AActor* ParentActor = Parent.Get(); if (ParentActor) { // modify parent and child const FScopedTransaction Transaction(LOCTEXT("UndoAction_PerformAttachment", "Attach actors")); // Attach each child for (auto& Child : NewAttachments) { AActor* ChildActor = Child.Get(); if (GEditor->CanParentActors(ParentActor, ChildActor)) { GEditor->ParentActors(ParentActor, ChildActor, SocketName); ChildActor->SetFolderPath_Recursively(ParentActor->GetFolderPath()); } } } };
3127         Объявляет — TArray<TWeakObjectPtr<AActor>> DraggedActors = Payload.GetData<TWeakObjectPtr<AActor>>(ObjectMixerOutliner::FWeakActorSelector());
3130         Объявляет — USceneComponent* Component = DropActor->GetRootComponent();
3131         Если ((Component != NULL) && (Component->HasAnySockets()))
3134           Вызывает UE_LOGF(LogObjectMixerEditor, Warning, "%s: Todo: SSocketChooserPopup", __FUNCTION__)
3145         Иначе
3147           Вызывает PerformAttachment(NAME_None, DropActor, MoveTemp(DraggedActors))
3153   Вызывает EditorErrors.Notify(NSLOCTEXT("ActorAttachmentError", "AttachmentsFailed", "Attachments Failed!"))
3155 Иначе
3155   Если (DropTarget.IsA<FFolderTreeItem>() || DropTarget.IsA<FWorldTreeItem>() || DropTarget.IsA<FLevelTreeItem>())
3157     Объявляет — const FFolderTreeItem* FolderItem = DropTarget.CastTo<FFolderTreeItem>();
3158     Объявляет — const FLevelTreeItem* LevelItem = DropTarget.CastTo<FLevelTreeItem>();
3160     Объявляет — const FFolder DestinationPath = FolderItem ? FolderItem->GetFolder() : (LevelItem ? FFolder(FFolder::GetOptionalFolderRootObject(LevelItem->Level.Get()).Get(FFolder::GetInvalidRootObject())) : GetWorldDefaultRootFolder());
3162     Объявляет — const FScopedTransaction Transaction(LOCTEXT("MoveOutlinerItems", "Move World Outliner Items"));
3164     Объявляет — auto MoveToDestination = [&DestinationPath](FFolderTreeItem& Item) { Item.MoveTo(DestinationPath); };
3168     Вызывает Payload.ForEachItem<FFolderTreeItem>(MoveToDestination)
3171     Если (Payload.Has<FActorTreeItem>())
3173       Объявляет — TSet<const AActor*> ParentActors;
3174       Объявляет — TSet<const AActor*> ChildActors;
3176       Объявляет — TArray<AActor*> MovingActorsToValidRootObject;
3177       Вызывает Payload.ForEachItem<FActorTreeItem>([&DestinationPath, &ParentActors, &ChildActors, &MovingActorsToValidRootObject](const FActorTreeItem& ActorItem) { AActor* Actor = ActorItem.Actor.Get(); if (Actor) { // First mark this object as a parent, then set its children's path ParentActors.Add(Actor); const FFolder SrcFolder = Actor->GetFolder(); // If the folder root object changes, 1st pass will put actors at root. 2nd pass will set the destination path. FName NewPath = (SrcFolder.GetRootObject() == DestinationPath.GetRootObject()) ? DestinationPath.GetPath() : NAME_None; Actor->SetFolderPath(NewPath); FActorEditorUtils::TraverseActorTree_ParentFirst(Actor, [&](AActor* InActor) { ChildActors.Add(InActor); InActor->SetFolderPath(NewPath); return true; }, false); if ((Actor->GetFolderRootObject() != DestinationPath.GetRootObject()) && SrcFolder.IsRootObjectPersistentLevel() && (DestinationPath.IsRootObjectValid() && !DestinationPath.IsRootObjectPersistentLevel())) { MovingActorsToValidRootObject.Add(Actor); } } })
3205       Перебор — for (const AActor* Parent : ParentActors)
3207         Объявляет — auto* RootComp = Parent->GetRootComponent();
3210         Если (RootComp && RootComp->GetAttachParent() && !ChildActors.Contains(Parent))
3212           Если (AActor* OldParentActor = RootComp->GetAttachParent()->GetOwner())
3215             Вызывает OldParentActor->Modify(/*bAlwaysMarkDirty=*/false)
3217           Вызывает RootComp->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
3221       Объявляет — auto MoveActorsToLevel = [](const TArray<AActor*>& InActorsToMove, ULevel* InDestLevel, const FName& InDestinationPath) { // We are moving actors to another level const bool bWarnAboutReferences = true; const bool bWarnAboutRenaming = true; const bool bMoveAllOrFail = true; TArray<AActor*> MovedActors; if (!EditorLevelUtils::MoveActorsToLevel(InActorsToMove, InDestLevel, bWarnAboutReferences, bWarnAboutRenaming, bMoveAllOrFail, &MovedActors)) { UE_LOGF(LogObjectMixerEditor, Warning, "Failed to move actors because not all actors could be moved"); } // Once moved, update actors folder path for (AActor* Actor : MovedActors) { Actor->SetFolderPath_Recursively(InDestinationPath); } };
3239       Если (DestinationPath.IsRootObjectPersistentLevel())
3241         Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>();
3242         Вызывает check(LevelInstanceSubsystem)
3243         Объявляет — ULevel* DestinationLevel = RepresentingWorld->PersistentLevel;
3244         Вызывает check(DestinationLevel)
3246         Объявляет — TArray<AActor*> LevelInstanceActorsToMove;
3247         Объявляет — TArray<AActor*> ActorsToMoveToPersistentLevel;
3248         Вызывает Payload.ForEachItem<FActorTreeItem>([LevelInstanceSubsystem, &LevelInstanceActorsToMove, &ActorsToMoveToPersistentLevel](const FActorTreeItem& ActorItem) { AActor* Actor = ActorItem.Actor.Get(); if (const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(Actor)) { check(ParentLevelInstance->IsEditing()); LevelInstanceActorsToMove.Add(Actor); } else { const FFolder ActorSrcFolder = Actor->GetFolder(); if (ActorSrcFolder.IsRootObjectValid() && !ActorSrcFolder.IsRootObjectPersistentLevel()) { ActorsToMoveToPersistentLevel.Add(Actor); } } })
3267         Если (LevelInstanceActorsToMove.Num() > 0)
3269           Объявляет — TArray<AActor*> MovedActors;
3270           Вызывает LevelInstanceSubsystem->MoveActorsToLevel(LevelInstanceActorsToMove, DestinationLevel, &MovedActors)
3272           Перебор — for (AActor* Actor : MovedActors)
3274             Вызывает Actor->SetFolderPath_Recursively(DestinationPath.GetPath())
3277         Если (ActorsToMoveToPersistentLevel.Num() > 0)
3279           Вызывает MoveActorsToLevel(ActorsToMoveToPersistentLevel, DestinationLevel, DestinationPath.GetPath())
3282       Иначе
3282         Если (MovingActorsToValidRootObject.Num())
3284           Если (ILevelInstanceInterface* TargetLevelInstance = Cast<ILevelInstanceInterface>(DestinationPath.GetRootObjectPtr()))
3287             Вызывает check(TargetLevelInstance->IsEditing())
3289             Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = RepresentingWorld->GetSubsystem<ULevelInstanceSubsystem>();
3290             Вызывает check(LevelInstanceSubsystem)
3291             Объявляет — TArray<AActor*> MovedActors;
3292             Вызывает LevelInstanceSubsystem->MoveActorsTo(TargetLevelInstance, MovingActorsToValidRootObject, &MovedActors)
3294             Перебор — for (AActor* Actor : MovedActors)
3296               Вызывает Actor->SetFolderPath_Recursively(DestinationPath.GetPath())
3299           Иначе
3299             Если (ULevel* DestinationLevel = Cast<ULevel>(DestinationPath.GetRootObjectPtr()))
3301               Вызывает MoveActorsToLevel(MovingActorsToValidRootObject, DestinationLevel, DestinationPath.GetPath())
```

<a id="sym-176427"></a>

## FObjectMixerOutlinerMode::OnDrop::__anondf2f8b2a3a02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3087 · function

```
FObjectMixerOutlinerMode::OnDrop::__anondf2f8b2a3a02(FFolderTreeItem& Item)
```

Лямбда AST · строки 3087–3089

```
3086 Захват лямбды — [&DestinationPath]
3088 Вызывает Item.MoveTo(DestinationPath)
```

<a id="sym-176428"></a>

## FObjectMixerOutlinerMode::OnDrop::__anondf2f8b2a3b02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3106 · function

```
FObjectMixerOutlinerMode::OnDrop::__anondf2f8b2a3b02(FName SocketName, TWeakObjectPtr<AActor> Parent, const TArray<TWeakObjectPtr<AActor>> NewAttachments)
```

Лямбда AST · строки 3106–3125

```
3105 Захват лямбды — []
3107 Объявляет — AActor* ParentActor = Parent.Get();
3108 Если (ParentActor)
3111   Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_PerformAttachment", "Attach actors"));
3114   Перебор — for (auto& Child : NewAttachments)
3116     Объявляет — AActor* ChildActor = Child.Get();
3117     Если (GEditor->CanParentActors(ParentActor, ChildActor))
3119       Вызывает GEditor->ParentActors(ParentActor, ChildActor, SocketName)
3121       Вызывает ChildActor->SetFolderPath_Recursively(ParentActor->GetFolderPath())
```

<a id="sym-176429"></a>

## FObjectMixerOutlinerMode::OnDrop::__anondf2f8b2a3c02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3165 · function

```
FObjectMixerOutlinerMode::OnDrop::__anondf2f8b2a3c02(FFolderTreeItem& Item)
```

Лямбда AST · строки 3165–3167

```
3164 Захват лямбды — [&DestinationPath]
3166 Вызывает Item.MoveTo(DestinationPath)
```

<a id="sym-176430"></a>

## FObjectMixerOutlinerMode::OnDrop::__anondf2f8b2a3d02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3178 · function

```
FObjectMixerOutlinerMode::OnDrop::__anondf2f8b2a3d02(const FActorTreeItem& ActorItem)
```

Лямбда AST · строки 3178–3202

```
3177 Захват лямбды — [&DestinationPath, &ParentActors, &ChildActors, &MovingActorsToValidRootObject]
3179 Объявляет — AActor* Actor = ActorItem.Actor.Get();
3180 Если (Actor)
3183   Вызывает ParentActors.Add(Actor)
3185   Объявляет — const FFolder SrcFolder = Actor->GetFolder();
3188   Объявляет — FName NewPath = (SrcFolder.GetRootObject() == DestinationPath.GetRootObject()) ? DestinationPath.GetPath() : NAME_None;
3190   Вызывает Actor->SetFolderPath(NewPath)
3191   Вызывает FActorEditorUtils::TraverseActorTree_ParentFirst(Actor, [&](AActor* InActor) { ChildActors.Add(InActor); InActor->SetFolderPath(NewPath); return true; }, false)
3197   Если ((Actor->GetFolderRootObject() != DestinationPath.GetRootObject()) && SrcFolder.IsRootObjectPersistentLevel() && (DestinationPath.IsRootObjectValid() && !DestinationPath.IsRootObjectPersistentLevel()))
3199     Вызывает MovingActorsToValidRootObject.Add(Actor)
```

<a id="sym-176431"></a>

## FObjectMixerOutlinerMode::OnDrop::__anondf2f8b2a3d02::__anondf2f8b2a3e02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3191 · function

```
FObjectMixerOutlinerMode::OnDrop::__anondf2f8b2a3d02::__anondf2f8b2a3e02(AActor* InActor)
```

Лямбда AST · строки 3191–3195

```
3191 Захват лямбды — [&]
3192 Вызывает ChildActors.Add(InActor)
3193 Вызывает InActor->SetFolderPath(NewPath)
3194 Возвращает true
```

<a id="sym-176432"></a>

## FObjectMixerOutlinerMode::OnDrop::__anondf2f8b2a3f02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3222 · function

```
FObjectMixerOutlinerMode::OnDrop::__anondf2f8b2a3f02(const TArray<AActor*>& InActorsToMove, ULevel* InDestLevel, const FName& InDestinationPath)
```

Лямбда AST · строки 3222–3237

```
3221 Захват лямбды — []
3224 Объявляет — const bool bWarnAboutReferences = true;
3225 Объявляет — const bool bWarnAboutRenaming = true;
3226 Объявляет — const bool bMoveAllOrFail = true;
3227 Объявляет — TArray<AActor*> MovedActors;
3228 Если (!EditorLevelUtils::MoveActorsToLevel(InActorsToMove, InDestLevel, bWarnAboutReferences, bWarnAboutRenaming, bMoveAllOrFail, &MovedActors))
3230   Вызывает UE_LOGF(LogObjectMixerEditor, Warning, "Failed to move actors because not all actors could be moved")
3233 Перебор — for (AActor* Actor : MovedActors)
3235   Вызывает Actor->SetFolderPath_Recursively(InDestinationPath)
```

<a id="sym-176433"></a>

## FObjectMixerOutlinerMode::OnDrop::__anondf2f8b2a4002

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3249 · function

```
FObjectMixerOutlinerMode::OnDrop::__anondf2f8b2a4002(const FActorTreeItem& ActorItem)
```

Лямбда AST · строки 3249–3264

```
3248 Захват лямбды — [LevelInstanceSubsystem, &LevelInstanceActorsToMove, &ActorsToMoveToPersistentLevel]
3250 Объявляет — AActor* Actor = ActorItem.Actor.Get();
3251 Если (const ILevelInstanceInterface* ParentLevelInstance = LevelInstanceSubsystem->GetParentLevelInstance(Actor))
3253   Вызывает check(ParentLevelInstance->IsEditing())
3254   Вызывает LevelInstanceActorsToMove.Add(Actor)
3256 Иначе
3258   Объявляет — const FFolder ActorSrcFolder = Actor->GetFolder();
3259   Если (ActorSrcFolder.IsRootObjectValid() && !ActorSrcFolder.IsRootObjectPersistentLevel())
3261     Вызывает ActorsToMoveToPersistentLevel.Add(Actor)
```

<a id="sym-176434"></a>

## FObjectMixerOutlinerMode::CreateNewFolder

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3308 · function

```
FFolder FObjectMixerOutlinerMode::CreateNewFolder()
```

AST · строки 3308–3316

```
3310 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_CreateFolder", "Create Folder"));
3311 Объявляет — TArray<FFolder> SelectedFolders = SceneOutliner->GetSelection().GetData<FFolder>(ObjectMixerOutliner::FFolderPathSelector());
3312 Объявляет — const FFolder NewFolderName = FActorFolders::Get().GetDefaultFolderForSelection(*RepresentingWorld, &SelectedFolders);
3313 Вызывает FActorFolders::Get().CreateFolderContainingSelection(*RepresentingWorld, NewFolderName)
3315 Возвращает NewFolderName
```

<a id="sym-176435"></a>

## FObjectMixerOutlinerMode::GetFolder

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3318 · function

```
FFolder FObjectMixerOutlinerMode::GetFolder(const FFolder & ParentPath,const FName & LeafName)
```

AST · строки 3318–3322

```
3321 Возвращает FActorFolders::Get().GetFolderName(*RepresentingWorld, ParentPath, LeafName)
```

<a id="sym-176436"></a>

## FObjectMixerOutlinerMode::CreateFolder

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3324 · function

```
bool FObjectMixerOutlinerMode::CreateFolder(const FFolder & NewPath)
```

AST · строки 3324–3327

```
3326 Возвращает FActorFolders::Get().CreateFolder(*RepresentingWorld, NewPath)
```

<a id="sym-176437"></a>

## FObjectMixerOutlinerMode::ReparentItemToFolder

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3329 · function

```
bool FObjectMixerOutlinerMode::ReparentItemToFolder(const FFolder & FolderPath,const FSceneOutlinerTreeItemPtr & Item)
```

AST · строки 3329–3341

```
3331 Если (FActorTreeItem* ActorItem = Item->CastTo<FActorTreeItem>())
3334   Если (ActorItem->Actor->GetFolderRootObject() == FolderPath.GetRootObject())
3336     Вызывает ActorItem->Actor->SetFolderPath_Recursively(FolderPath.GetPath())
3337     Возвращает true
3340 Возвращает false
```

<a id="sym-176438"></a>

## ObjectMixerActorBrowsingModeUtils::RecursiveFolderExpandChildren

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3345 · function

```
void ObjectMixerActorBrowsingModeUtils::RecursiveFolderExpandChildren(SSceneOutliner * SceneOutliner,const FSceneOutlinerTreeItemPtr & Item)
```

AST · строки 3345–3356

```
3347 Если (Item.IsValid())
3349   Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Child : Item->GetChildren())
3351     Объявляет — FSceneOutlinerTreeItemPtr ChildPtr = Child.Pin();
3352     Вызывает SceneOutliner->SetItemExpansion(ChildPtr, true)
3353     Вызывает RecursiveFolderExpandChildren(SceneOutliner, ChildPtr)
```

<a id="sym-176439"></a>

## ObjectMixerActorBrowsingModeUtils::RecursiveGetActorsToSelect

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3360 · function

```
void ObjectMixerActorBrowsingModeUtils::RecursiveGetActorsToSelect(SSceneOutliner * SceneOutliner,const FSceneOutlinerTreeItemPtr & Item,bool bSelectImmediateChildrenOnly,TArray<AActor * > & OutActorsToSelect)
```

AST · строки 3360–3400

```
3362 Если (Item.IsValid())
3365   Если (FActorTreeItem* ActorItem = Item->CastTo<FActorTreeItem>())
3367     Если (AActor* Actor = ActorItem->Actor.Get())
3369       Вызывает OutActorsToSelect.AddUnique(Actor)
3373   Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Child : Item->GetChildren())
3375     Объявляет — FSceneOutlinerTreeItemPtr ChildPtr = Child.Pin();
3376     Если (ChildPtr.IsValid())
3378       Если (FActorTreeItem* ActorItem = ChildPtr->CastTo<FActorTreeItem>())
3380         Если (AActor* Actor = ActorItem->Actor.Get())
3382           Вызывает OutActorsToSelect.AddUnique(Actor)
3385       Иначе
3385         Если (FFolderTreeItem* FolderItem = ChildPtr->CastTo<FFolderTreeItem>())
3387           Вызывает SceneOutliner->SetItemSelection(FolderItem->AsShared(), true)
3390       Если (!bSelectImmediateChildrenOnly)
3392         Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Grandchild : ChildPtr->GetChildren())
3394           Вызывает RecursiveGetActorsToSelect(SceneOutliner, Grandchild.Pin(), bSelectImmediateChildrenOnly, OutActorsToSelect)
```

<a id="sym-176440"></a>

## ObjectMixerActorBrowsingModeUtils::RecursiveAddItemsToActorGuidList

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3402 · function

```
void ObjectMixerActorBrowsingModeUtils::RecursiveAddItemsToActorGuidList(const TArray<FSceneOutlinerTreeItemPtr> & Items,TArray<FGuid> & List,bool bSearchForHiddenUnloadedActors)
```

AST · строки 3402–3455

```
3405 Объявляет — TMap<UWorld*, TSet<FName>> UnloadedActorsFolderPaths;
3407 Перебор — for (const FSceneOutlinerTreeItemPtr& Item : Items)
3409   Если (const FActorDescTreeItem* const ActorDescTreeItem = Item->CastTo<FActorDescTreeItem>())
3411     Вызывает List.Add(ActorDescTreeItem->GetGuid())
3413   Иначе
3413     Если (const FActorTreeItem* const ActorTreeItem = Item->CastTo<FActorTreeItem>())
3415       Если (ActorTreeItem->Actor.IsValid())
3417         Вызывает List.Add(ActorTreeItem->Actor->GetActorGuid())
3420     Иначе
3420       Если (const FActorFolderTreeItem* const ActorFolderTreeItem = Item->CastTo<FActorFolderTreeItem>(); ActorFolderTreeItem && bSearchForHiddenUnloadedActors)
3422         Если (UWorld* FolderWorld = ActorFolderTreeItem->World.Get())
3424           Вызывает UnloadedActorsFolderPaths.FindOrAdd(FolderWorld).Add(ActorFolderTreeItem->GetPath())
3428   Объявляет — TArray<FSceneOutlinerTreeItemPtr> ChildrenItems;
3429   Перебор — for (const auto& Child : Item->GetChildren())
3431     Если (Child.IsValid())
3433       Вызывает ChildrenItems.Add(Child.Pin())
3437   Если (ChildrenItems.Num())
3439     Вызывает RecursiveAddItemsToActorGuidList(ChildrenItems, List, bSearchForHiddenUnloadedActors)
3444 Перебор — for (const TTuple<UWorld*, TSet<FName>>& Pair : UnloadedActorsFolderPaths)
3446   Вызывает FActorFolders::ForEachActorDescInstanceInFolders(*Pair.Key, Pair.Value, [&List](const FWorldPartitionActorDescInstance* ActorDescInstance) { if (!ActorDescInstance->IsLoaded()) { List.Add(ActorDescInstance->GetGuid()); } return true; })
```

<a id="sym-176441"></a>

## ObjectMixerActorBrowsingModeUtils::RecursiveAddItemsToActorGuidList::__anondf2f8b2a4102

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3447 · function

```
ObjectMixerActorBrowsingModeUtils::RecursiveAddItemsToActorGuidList::__anondf2f8b2a4102(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 3447–3453

```
3446 Захват лямбды — [&List]
3448 Если (!ActorDescInstance->IsLoaded())
3450   Вызывает List.Add(ActorDescInstance->GetGuid())
3452 Возвращает true
```

<a id="sym-176442"></a>

## ObjectMixerActorBrowsingModeUtils::CanChangePinnedStates

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3457 · function

```
bool ObjectMixerActorBrowsingModeUtils::CanChangePinnedStates(const TArray<FSceneOutlinerTreeItemPtr> & InItems)
```

AST · строки 3457–3472

```
3459 Перебор — for (const FSceneOutlinerTreeItemPtr& Item : InItems)
3461   Если (Item->ShouldShowPinnedState())
3463     Возвращает true
3465   Иначе
3465     Если (const FActorFolderTreeItem* FolderItem = Item->CastTo<FActorFolderTreeItem>(); FolderItem && FolderItem->CanChangeChildrenPinnedState())
3467       Возвращает true
3471 Возвращает false
```

<a id="sym-176443"></a>

## FObjectMixerOutlinerMode::SelectFoldersDescendants

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3475 · function

```
void FObjectMixerOutlinerMode::SelectFoldersDescendants(const TArray<FFolderTreeItem * > & FolderItems,bool bSelectImmediateChildrenOnly)
```

AST · строки 3475–3505

```
3478 Перебор — for (FFolderTreeItem* Folder : FolderItems)
3480   Объявляет — FSceneOutlinerTreeItemPtr FolderPtr = Folder->AsShared();
3481   Вызывает SceneOutliner->SetItemExpansion(FolderPtr, true)
3482   Если (!bSelectImmediateChildrenOnly)
3484     Вызывает ObjectMixerActorBrowsingModeUtils::RecursiveFolderExpandChildren(SceneOutliner, FolderPtr)
3489 Объявляет — TArray<AActor*> ActorsToSelect;
3490 Перебор — for (FFolderTreeItem* Folder : FolderItems)
3492   Вызывает ObjectMixerActorBrowsingModeUtils::RecursiveGetActorsToSelect(SceneOutliner, Folder->AsShared(), bSelectImmediateChildrenOnly, ActorsToSelect)
3495 Объявляет — constexpr bool bShouldSelect = true;
3496 Объявляет — constexpr bool bSelectEvenIfHidden = true;
3497 Если (ShouldSyncSelectionToEditor())
3499   Вызывает SelectActorsInEditor(ActorsToSelect, bShouldSelect, bSelectEvenIfHidden)
3501 Иначе
3503   Вызывает SelectActorsInMixer(ActorsToSelect, bShouldSelect, bSelectEvenIfHidden)
```

<a id="sym-176444"></a>

## FObjectMixerOutlinerMode::CanPinItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3507 · function

```
bool FObjectMixerOutlinerMode::CanPinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems) const
```

Возвращает результат ObjectMixerActorBrowsingModeUtils::CanChangePinnedStates с аргументами InItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3507–3510

```
3509 Возвращает ObjectMixerActorBrowsingModeUtils::CanChangePinnedStates(InItems)
```

<a id="sym-176445"></a>

## FObjectMixerOutlinerMode::PinItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3512 · function

```
void FObjectMixerOutlinerMode::PinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems)
```

AST · строки 3512–3554

```
3514 Объявляет — UWorldPartition* const WorldPartition = RepresentingWorld->GetWorldPartition();
3515 Если (!WorldPartition)
3517   Завершает вызов без значения
3520 Объявляет — TArray<FGuid> ActorsGuidsToPin;
3522 Объявляет — const bool bSearchForHiddenUnloadedActors = bHideUnloadedActors;
3523 Вызывает ObjectMixerActorBrowsingModeUtils::RecursiveAddItemsToActorGuidList(InItems, ActorsGuidsToPin, bSearchForHiddenUnloadedActors)
3525 Если (ActorsGuidsToPin.Num())
3527   Вызывает WorldPartition->PinActors(ActorsGuidsToPin)
3529   Объявляет — TArray<AActor*> ActorsToPin;
3530   Вызывает ActorsToPin.Reserve(ActorsGuidsToPin.Num())
3532   Объявляет — AActor* LastPinnedActor = nullptr;
3533   Перебор — for (const FGuid& ActorGuid : ActorsGuidsToPin)
3535     Если (FWorldPartitionHandle ActorHandle(WorldPartition, ActorGuid); ActorHandle.IsValid())
3537       Если (AActor* PinnedActor = ActorHandle.GetActor())
3539         Вызывает ActorsToPin.Add(PinnedActor)
3540         Записывает в LastPinnedActor значение PinnedActor
3545   Объявляет — constexpr bool bShouldSelect = true;
3546   Объявляет — constexpr bool bSelectEvenIfHidden = true;
3547   Вызывает SelectActorsInEditor(ActorsToPin, bShouldSelect, bSelectEvenIfHidden)
3549   Если (LastPinnedActor)
3551     Вызывает SceneOutliner->OnItemAdded(LastPinnedActor, SceneOutliner::ENewItemAction::ScrollIntoView)
```

<a id="sym-176446"></a>

## FObjectMixerOutlinerMode::CanUnpinItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3556 · function

```
bool FObjectMixerOutlinerMode::CanUnpinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems) const
```

Возвращает результат ObjectMixerActorBrowsingModeUtils::CanChangePinnedStates с аргументами InItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3556–3559

```
3558 Возвращает ObjectMixerActorBrowsingModeUtils::CanChangePinnedStates(InItems)
```

<a id="sym-176447"></a>

## FObjectMixerOutlinerMode::UnpinItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3561 · function

```
void FObjectMixerOutlinerMode::UnpinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems)
```

AST · строки 3561–3596

```
3563 Объявляет — UWorldPartition* const WorldPartition = RepresentingWorld->GetWorldPartition();
3564 Если (!WorldPartition)
3566   Завершает вызов без значения
3569 Объявляет — TArray<FGuid> ActorGuidsToUnpin;
3571 Объявляет — const bool bSearchForHiddenUnloadedActors = false;
3572 Вызывает ObjectMixerActorBrowsingModeUtils::RecursiveAddItemsToActorGuidList(InItems, ActorGuidsToUnpin, bSearchForHiddenUnloadedActors)
3574 Если (ActorGuidsToUnpin.Num())
3576   Объявляет — TArray<AActor*> ActorsToUnpin;
3577   Вызывает ActorsToUnpin.Reserve(ActorGuidsToUnpin.Num())
3579   Перебор — for (const FGuid& ActorGuid : ActorGuidsToUnpin)
3581     Если (FWorldPartitionHandle ActorHandle(WorldPartition, ActorGuid); ActorHandle.IsValid())
3583       Если (AActor* PinnedActor = ActorHandle.GetActor())
3585         Вызывает ActorsToUnpin.Add(PinnedActor)
3590   Объявляет — constexpr bool bShouldSelect = false;
3591   Объявляет — constexpr bool bSelectEvenIfHidden = true;
3592   Вызывает SelectActorsInEditor(ActorsToUnpin, bShouldSelect, bSelectEvenIfHidden)
3594   Вызывает WorldPartition->UnpinActors(ActorGuidsToUnpin)
```

<a id="sym-176448"></a>

## FObjectMixerOutlinerMode::SynchronizeSelection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3598 · function

```
void FObjectMixerOutlinerMode::SynchronizeSelection()
```

AST · строки 3598–3623

```
3600 Если (ShouldSyncSelectionFromEditor())
3602   Вызывает SynchronizeComponentAndActorSelection()
3603   Вызывает SynchronizeSelectedActorDescs()
3604   Вызывает SynchronizeSubObjectSelection()
3606 Иначе
3608   Вызывает SceneOutliner->ClearSelection()
3610   Перебор — for (const FSceneOutlinerTreeItemID& TreeItemID : SelectedIDs)
3612     Объявляет — const FSceneOutlinerTreeItemPtr Item = SceneOutliner->GetTreeItem(TreeItemID);
3613     Если (Item.IsValid())
3615       Вызывает SceneOutliner->SetItemSelection(Item, true)
3620 Вызывает StaticCast<SObjectMixerEditorList*>(SceneOutliner)->GetOnSelectionSynchronized().Broadcast()
3622 Записывает в bShouldTemporarilyForceSelectionSyncFromEditor значение false
```

<a id="sym-176449"></a>

## FObjectMixerOutlinerMode::CreateFolderPickerMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3625 · function

```
FCreateSceneOutlinerMode FObjectMixerOutlinerMode::CreateFolderPickerMode(const FFolder::FRootObject & InRootObject) const
```

AST · строки 3625–3657

```
3627 Объявляет — auto MoveSelectionTo = [this, InRootObject](const FSceneOutlinerTreeItemRef& NewParent) { if (FWorldTreeItem* WorldItem = NewParent->CastTo<FWorldTreeItem>()) { SceneOutliner->MoveSelectionTo(GetWorldDefaultRootFolder()); } else if (FFolderTreeItem* FolderItem = NewParent->CastTo<FFolderTreeItem>()) { SceneOutliner->MoveSelectionTo(FolderItem->GetFolder()); } else if (FActorTreeItem* ActorItem = NewParent->CastTo<FActorTreeItem>()) { if (FFolder::IsRootObjectValid(InRootObject)) { SceneOutliner->MoveSelectionTo(FFolder(InRootObject)); } } else if (FLevelTreeItem* LevelItem = NewParent->CastTo<FLevelTreeItem>()) { if (FFolder::IsRootObjectValid(InRootObject)) { SceneOutliner->MoveSelectionTo(FFolder(InRootObject)); } } };
3653 Возвращает FCreateSceneOutlinerMode::CreateLambda([this, MoveSelectionTo, InRootObject](SSceneOutliner* Outliner) { return new FActorFolderPickingMode(Outliner, FOnSceneOutlinerItemPicked::CreateLambda(MoveSelectionTo), nullptr, InRootObject); })
```

<a id="sym-176450"></a>

## FObjectMixerOutlinerMode::CreateFolderPickerMode::__anondf2f8b2a4202

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3628 · function

```
FObjectMixerOutlinerMode::CreateFolderPickerMode::__anondf2f8b2a4202(const FSceneOutlinerTreeItemRef& NewParent)
```

Лямбда AST · строки 3628–3651

```
3627 Захват лямбды — [this, InRootObject]
3629 Если (FWorldTreeItem* WorldItem = NewParent->CastTo<FWorldTreeItem>())
3631   Вызывает SceneOutliner->MoveSelectionTo(GetWorldDefaultRootFolder())
3633 Иначе
3633   Если (FFolderTreeItem* FolderItem = NewParent->CastTo<FFolderTreeItem>())
3635     Вызывает SceneOutliner->MoveSelectionTo(FolderItem->GetFolder())
3637   Иначе
3637     Если (FActorTreeItem* ActorItem = NewParent->CastTo<FActorTreeItem>())
3639       Если (FFolder::IsRootObjectValid(InRootObject))
3641         Вызывает SceneOutliner->MoveSelectionTo(FFolder(InRootObject))
3644     Иначе
3644       Если (FLevelTreeItem* LevelItem = NewParent->CastTo<FLevelTreeItem>())
3646         Если (FFolder::IsRootObjectValid(InRootObject))
3648           Вызывает SceneOutliner->MoveSelectionTo(FFolder(InRootObject))
```

<a id="sym-176451"></a>

## FObjectMixerOutlinerMode::CreateFolderPickerMode::__anondf2f8b2a4302

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3654 · function

```
FObjectMixerOutlinerMode::CreateFolderPickerMode::__anondf2f8b2a4302(SSceneOutliner* Outliner)
```

Лямбда AST · строки 3654–3656

```
3653 Захват лямбды — [this, MoveSelectionTo, InRootObject]
3655 Возвращает new FActorFolderPickingMode(Outliner, FOnSceneOutlinerItemPicked::CreateLambda(MoveSelectionTo), nullptr, InRootObject)
```

<a id="sym-176452"></a>

## FObjectMixerOutlinerMode::OnDuplicateSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3659 · function

```
void FObjectMixerOutlinerMode::OnDuplicateSelected()
```

AST · строки 3659–3662

```
3661 Вызывает GUnrealEd->Exec(RepresentingWorld.Get(), TEXT("DUPLICATE"))
```

<a id="sym-176453"></a>

## FObjectMixerOutlinerMode::OnEditCutActorsBegin

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3664 · function

```
void FObjectMixerOutlinerMode::OnEditCutActorsBegin()
```

AST · строки 3664–3669

```
3667 Вызывает SceneOutliner->CopyFoldersBegin()
3668 Вызывает SceneOutliner->DeleteFoldersBegin()
```

<a id="sym-176454"></a>

## FObjectMixerOutlinerMode::OnEditCutActorsEnd

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3671 · function

```
void FObjectMixerOutlinerMode::OnEditCutActorsEnd()
```

AST · строки 3671–3676

```
3674 Вызывает SceneOutliner->CopyFoldersEnd()
3675 Вызывает SceneOutliner->DeleteFoldersEnd()
```

<a id="sym-176455"></a>

## FObjectMixerOutlinerMode::OnEditCopyActorsBegin

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3678 · function

```
void FObjectMixerOutlinerMode::OnEditCopyActorsBegin()
```

Передаёт управление SceneOutliner->CopyFoldersBegin без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3678–3682

```
3681 Вызывает SceneOutliner->CopyFoldersBegin()
```

<a id="sym-176456"></a>

## FObjectMixerOutlinerMode::OnEditCopyActorsEnd

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3684 · function

```
void FObjectMixerOutlinerMode::OnEditCopyActorsEnd()
```

Передаёт управление SceneOutliner->CopyFoldersEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3684–3688

```
3687 Вызывает SceneOutliner->CopyFoldersEnd()
```

<a id="sym-176457"></a>

## FObjectMixerOutlinerMode::OnEditPasteActorsBegin

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3690 · function

```
void FObjectMixerOutlinerMode::OnEditPasteActorsBegin()
```

AST · строки 3690–3695

```
3693 Объявляет — const TArray<FName> FolderPaths = SceneOutliner->GetClipboardPasteFolders();
3694 Вызывает SceneOutliner->PasteFoldersBegin(FolderPaths)
```

<a id="sym-176458"></a>

## FObjectMixerOutlinerMode::OnEditPasteActorsEnd

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3697 · function

```
void FObjectMixerOutlinerMode::OnEditPasteActorsEnd()
```

Передаёт управление SceneOutliner->PasteFoldersEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3697–3701

```
3700 Вызывает SceneOutliner->PasteFoldersEnd()
```

<a id="sym-176459"></a>

## FObjectMixerOutlinerMode::OnDuplicateActorsBegin

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3703 · function

```
void FObjectMixerOutlinerMode::OnDuplicateActorsBegin()
```

AST · строки 3703–3710

```
3706 Объявляет — FFolder::FRootObject CommonRootObject;
3707 Объявляет — TArray<FName> SelectedFolderPaths;
3708 Вызывает FFolder::GetFolderPathsAndCommonRootObject(SceneOutliner->GetSelection().GetData<FFolder>(ObjectMixerOutliner::FFolderPathSelector()), SelectedFolderPaths, CommonRootObject)
3709 Вызывает SceneOutliner->PasteFoldersBegin(SelectedFolderPaths)
```

<a id="sym-176460"></a>

## FObjectMixerOutlinerMode::OnDuplicateActorsEnd

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3712 · function

```
void FObjectMixerOutlinerMode::OnDuplicateActorsEnd()
```

Передаёт управление SceneOutliner->PasteFoldersEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3712–3716

```
3715 Вызывает SceneOutliner->PasteFoldersEnd()
```

<a id="sym-176461"></a>

## FObjectMixerOutlinerMode::OnDeleteActorsBegin

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3718 · function

```
void FObjectMixerOutlinerMode::OnDeleteActorsBegin()
```

Передаёт управление SceneOutliner->DeleteFoldersBegin без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3718–3721

```
3720 Вызывает SceneOutliner->DeleteFoldersBegin()
```

<a id="sym-176462"></a>

## FObjectMixerOutlinerMode::OnDeleteActorsEnd

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3723 · function

```
void FObjectMixerOutlinerMode::OnDeleteActorsEnd()
```

Передаёт управление SceneOutliner->DeleteFoldersEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3723–3726

```
3725 Вызывает SceneOutliner->DeleteFoldersEnd()
```

<a id="sym-176463"></a>

## FObjectMixerOutlinerMode::ShouldAllowHybridRows

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3728 · function

```
bool FObjectMixerOutlinerMode::ShouldAllowHybridRows() const
```

AST · строки 3728–3739

```
3730 Если (const TSharedPtr<FObjectMixerEditorList> PinnedList = GetListModelPtr().Pin())
3732   Если (const UObjectMixerObjectFilter* ObjectFilter = PinnedList->GetMainObjectFilterInstance())
3734     Возвращает ObjectFilter->ShouldAllowHybridRows()
3738 Возвращает true
```

<a id="sym-176464"></a>

## FObjectMixerOutlinerMode::GetMutableConfig

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3741 · function

```
FObjectMixerOutlinerModeConfig * FObjectMixerOutlinerMode::GetMutableConfig() const
```

AST · строки 3741–3751

```
3743 Объявляет — FName OutlinerIdentifier = SceneOutliner->GetOutlinerIdentifier();
3745 Если (OutlinerIdentifier.IsNone())
3747   Возвращает nullptr
3750 Возвращает &GetMutableDefault<UObjectMixerOutlinerModeEditorConfig>()->Browsers.FindOrAdd(OutlinerIdentifier)
```

<a id="sym-176465"></a>

## FObjectMixerOutlinerMode::GetConstConfig

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3754 · function

```
const FObjectMixerOutlinerModeConfig * FObjectMixerOutlinerMode::GetConstConfig() const
```

AST · строки 3754–3764

```
3756 Объявляет — FName OutlinerIdentifier = SceneOutliner->GetOutlinerIdentifier();
3758 Если (OutlinerIdentifier.IsNone())
3760   Возвращает nullptr
3763 Возвращает GetDefault<UObjectMixerOutlinerModeEditorConfig>()->Browsers.Find(OutlinerIdentifier)
```

<a id="sym-176466"></a>

## FObjectMixerOutlinerMode::SaveConfig

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3766 · function

```
void FObjectMixerOutlinerMode::SaveConfig()
```

AST · строки 3766–3769

```
3768 Вызывает GetMutableDefault<UObjectMixerOutlinerModeEditorConfig>()->SaveEditorConfig()
```

<a id="sym-176467"></a>

## FObjectMixerOutlinerMode::CompareItemWithClassName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/ObjectMixerOutlinerMode.cpp, строка 3771 · function

```
bool FObjectMixerOutlinerMode::CompareItemWithClassName(SceneOutliner::FilterBarType InItem,const TSet<FTopLevelAssetPath> & AssetClassPaths) const
```

AST · строки 3771–3804

```
3774 Если (const FActorTreeItem* ActorItem = InItem.CastTo<FActorTreeItem>())
3776   Объявляет — AActor* Actor = ActorItem->Actor.Get();
3778   Если (!Actor)
3780     Возвращает false
3783   Объявляет — FTopLevelAssetPath AssetClassPath = Actor->GetClass()->GetClassPathName();
3786   Если (UBlueprint* ClassBP = UBlueprint::GetBlueprintFromClass(Actor->GetClass()))
3788     Возвращает AssetClassPaths.Contains(ClassBP->GetClass()->GetClassPathName()) || AssetClassPaths.Contains(AssetClassPath)
3791   Возвращает AssetClassPaths.Contains(AssetClassPath)
3793 Иначе
3793   Если (const FActorDescTreeItem* ActorDescItem = InItem.CastTo<FActorDescTreeItem>())
3795     Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle)
3798       Объявляет — FTopLevelAssetPath ClassPath = ActorDescInstance->GetNativeClass();
3799       Возвращает AssetClassPaths.Contains(ClassPath)
3803 Возвращает CompareItemWithClassName(InItem, AssetClassPaths)
```

<a id="sym-176468"></a>

## FObjectMixerOutlinerVisibilityColumn::ConstructRowWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.cpp, строка 17 · function

```
const TSharedRef<SWidget> FObjectMixerOutlinerVisibilityColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 17–25

```
19 Если (FObjectMixerUtils::AsActorRow(TreeItem) || FObjectMixerUtils::AsFolderRow(TreeItem))
21   Возвращает FSceneOutlinerGutter::ConstructRowWidget(TreeItem, Row)
24 Возвращает SNullWidget::NullWidget
```

<a id="sym-176469"></a>

## FObjectMixerOutlinerSoloColumn::GetID

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.cpp, строка 27 · function

```
FName FObjectMixerOutlinerSoloColumn::GetID()
```

AST · строки 27–31

```
29 Объявляет — static FName ColumnName("Object Mixer Solo");
30 Возвращает ColumnName
```

<a id="sym-176470"></a>

## FObjectMixerOutlinerSoloColumn::GetLocalizedColumnName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.cpp, строка 33 · function

```
FText FObjectMixerOutlinerSoloColumn::GetLocalizedColumnName()
```

Возвращает результат LOCTEXT с аргументами "SoloColumnName", "Solo". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает LOCTEXT("SoloColumnName", "Solo")
```

<a id="sym-176471"></a>

## FObjectMixerOutlinerSoloColumn::ConstructHeaderRowColumn

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.cpp, строка 38 · function

```
SHeaderRow::FColumn::FArguments FObjectMixerOutlinerSoloColumn::ConstructHeaderRowColumn()
```

AST · строки 38–58

```
40 Возвращает SHeaderRow::Column(GetColumnID()) .FixedWidth(24.f) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultTooltip(LOCTEXT("SoloColumnTooltip", "Solo Objects")) .HeaderComboVisibility(EHeaderComboVisibility::Never) .HeaderContentPadding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FObjectMixerEditorStyle::Get().GetBrush("ObjectMixer.Solo")) ] .MenuContent() [ StaticCastSharedPtr<SObjectMixerEditorList>(WeakOutliner.Pin())->GenerateHeaderRowContextMenu() ]
```

<a id="sym-176472"></a>

## FObjectMixerOutlinerSoloColumn::ConstructRowWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.cpp, строка 60 · function

```
const TSharedRef<SWidget> FObjectMixerOutlinerSoloColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 60–93

```
62 Если (FObjectMixerUtils::AsActorRow(TreeItem) || FObjectMixerUtils::AsFolderRow(TreeItem))
64   Объявляет — TWeakPtr<ISceneOutlinerTreeItem> WeakTreeItem = TreeItem;
66   Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility(EVisibility::SelfHitTestInvisible) .Padding(FMargin(2,0,0,0)) [ SNew(SImage) .ColorAndOpacity_Raw(this, &FObjectMixerOutlinerSoloColumn::GetForegroundColor, TreeItem, &Row) .Image(FObjectMixerEditorStyle::Get().GetBrush("ObjectMixer.Solo")) .OnMouseButtonDown_Lambda( [this, WeakTreeItem] (const FGeometry&, const FPointerEvent&) { if (WeakTreeItem.IsValid()) { OnClickSoloIcon(WeakTreeItem.Pin().ToSharedRef()); return FReply::Handled(); } return FReply::Unhandled(); } ) ]
92 Возвращает SNullWidget::NullWidget
```

<a id="sym-176473"></a>

## FObjectMixerOutlinerSoloColumn::ConstructRowWidget::__anon064370c80102

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.cpp, строка 77 · function

```
FObjectMixerOutlinerSoloColumn::ConstructRowWidget::__anon064370c80102(const FGeometry&, const FPointerEvent&)
```

Лямбда AST · строки 77–86

```
76 Захват лямбды — [this, WeakTreeItem]
78 Если (WeakTreeItem.IsValid())
80   Вызывает OnClickSoloIcon(WeakTreeItem.Pin().ToSharedRef())
82   Возвращает FReply::Handled()
85 Возвращает FReply::Unhandled()
```

<a id="sym-176474"></a>

## FObjectMixerOutlinerSoloColumn::SortItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.cpp, строка 95 · function

```
void FObjectMixerOutlinerSoloColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & RootItems,const EColumnSortMode::Type SortMode) const
```

AST · строки 95–103

```
97 Вызывает FSceneOutlinerSortHelper<int32, bool>() /** Sort by type first */ .Primary([this](const ISceneOutlinerTreeItem& Item){ return WeakOutliner.Pin()->GetMode()->GetTypeSortPriority(Item); }, SortMode) /** Then by solo state */ .Secondary([](const ISceneOutlinerTreeItem& Item) {return FSceneOutlinerVisibilityCache().GetVisibility(Item); }, SortMode) .Sort(RootItems)
```

<a id="sym-176475"></a>

## FObjectMixerOutlinerSoloColumn::SortItems::__anon064370c80202

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.cpp, строка 99 · function

```
FObjectMixerOutlinerSoloColumn::SortItems::__anon064370c80202(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — [this]
99 Возвращает WeakOutliner.Pin()->GetMode()->GetTypeSortPriority(Item)
```

<a id="sym-176476"></a>

## FObjectMixerOutlinerSoloColumn::SortItems::__anon064370c80302

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.cpp, строка 101 · function

```
FObjectMixerOutlinerSoloColumn::SortItems::__anon064370c80302(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — []
101 Возвращает FSceneOutlinerVisibilityCache().GetVisibility(Item)
```

<a id="sym-176477"></a>

## FObjectMixerOutlinerSoloColumn::GetForegroundColor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.cpp, строка 105 · function

```
FSlateColor FObjectMixerOutlinerSoloColumn::GetForegroundColor(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> * Row) const
```

AST · строки 105–122

```
108 Если (FObjectMixerEditorListRowData* RowData = FObjectMixerUtils::GetRowData(TreeItem))
110   Если (RowData->GetIsSelected(TreeItem) || RowData->GetRowSoloState())
112     Возвращает FSlateColor::UseForeground()
115   Если (Row->IsHovered())
117     Возвращает FStyleColors::ForegroundHover
121 Возвращает FLinearColor::Transparent
```

<a id="sym-176478"></a>

## FObjectMixerOutlinerSoloColumn::OnClickSoloIcon

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.cpp, строка 124 · function

```
void FObjectMixerOutlinerSoloColumn::OnClickSoloIcon(const FSceneOutlinerTreeItemRef RowPtr)
```

AST · строки 124–175

```
126 Если (FObjectMixerEditorListRowData* RowData = FObjectMixerUtils::GetRowData(RowPtr))
128   Если (TSharedPtr<SObjectMixerEditorList> ListView = RowData->GetListView().Pin())
130     Объявляет — const bool bNewSolo = !RowData->GetRowSoloState();
132     Операция — using LambdaType = void(*)(const TSharedPtr<ISceneOutlinerTreeItem>&, const bool);
134     Объявляет — static LambdaType SetSoloPerRowRecursively = [](const TSharedPtr<ISceneOutlinerTreeItem>& RowPtr, const bool bNewSolo) { if (FObjectMixerEditorListRowData* RowData = FObjectMixerUtils::GetRowData(RowPtr)) { if (bNewSolo) { RowData->SetUserHiddenInEditor(false); } RowData->SetRowSoloState(bNewSolo); for (const TWeakPtr<ISceneOutlinerTreeItem>& SelectedItem : RowPtr->GetChildren()) { if (SelectedItem.IsValid()) { SetSoloPerRowRecursively(SelectedItem.Pin(), bNewSolo); } } } };
156     Если (ListView->GetSelectedTreeViewItemCount() > 0 && RowData->GetIsSelected(RowPtr))
158       Перебор — for (const TSharedPtr<ISceneOutlinerTreeItem>& SelectedItem : ListView->GetSelectedTreeViewItems())
160         Вызывает SetSoloPerRowRecursively(SelectedItem, bNewSolo)
163     Иначе
165       Вызывает SetSoloPerRowRecursively(RowPtr, bNewSolo)
169     Объявляет — FScopedTransaction SoloObject(LOCTEXT("ChangeSoloState", "Solo Object"));
170     Вызывает ListView->EvaluateAndSetEditorVisibilityPerRow()
```

<a id="sym-176479"></a>

## FObjectMixerOutlinerSoloColumn::OnClickSoloIcon::__anon064370c80402

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.cpp, строка 136 · function

```
FObjectMixerOutlinerSoloColumn::OnClickSoloIcon::__anon064370c80402(const TSharedPtr<ISceneOutlinerTreeItem>& RowPtr, const bool bNewSolo)
```

Лямбда AST · строки 136–154

```
135 Захват лямбды — []
137 Если (FObjectMixerEditorListRowData* RowData = FObjectMixerUtils::GetRowData(RowPtr))
139   Если (bNewSolo)
141     Вызывает RowData->SetUserHiddenInEditor(false)
144   Вызывает RowData->SetRowSoloState(bNewSolo)
146   Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& SelectedItem : RowPtr->GetChildren())
148     Если (SelectedItem.IsValid())
150       Вызывает SetSoloPerRowRecursively(SelectedItem.Pin(), bNewSolo)
```

<a id="sym-176480"></a>

## FObjectMixerOutlinerPropertyColumn::GetID

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.cpp, строка 177 · function

```
FName FObjectMixerOutlinerPropertyColumn::GetID(const FProperty * InProperty)
```

AST · строки 177–180

```
179 Возвращает FName("FObjectMixerOutlinerPropertyColumn_" + InProperty->GetName())
```

<a id="sym-176481"></a>

## FObjectMixerOutlinerPropertyColumn::GetDisplayNameText

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.cpp, строка 182 · function

```
FText FObjectMixerOutlinerPropertyColumn::GetDisplayNameText(const FProperty * InProperty)
```

AST · строки 182–190

```
184 Если (InProperty)
186   Возвращает InProperty->GetDisplayNameText()
189 Возвращает FText::GetEmpty()
```

<a id="sym-176482"></a>

## FObjectMixerOutlinerPropertyColumn::ConstructHeaderRowColumn

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.cpp, строка 192 · function

```
SHeaderRow::FColumn::FArguments FObjectMixerOutlinerPropertyColumn::ConstructHeaderRowColumn()
```

AST · строки 192–208

```
194 Объявляет — const FText DisplayName = GetDisplayNameText(Property);
196 Возвращает SHeaderRow::Column(GetColumnID()) .HAlignHeader(HAlign_Left) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Center) .VAlignCell(VAlign_Center) .DefaultTooltip(DisplayName) .HeaderContentPadding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .ColorAndOpacity(FSlateColor::UseForeground()) .Text(DisplayName) ]
```

<a id="sym-176483"></a>

## FObjectMixerOutlinerPropertyColumn::ConstructRowWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.cpp, строка 210 · function

```
const TSharedRef<SWidget> FObjectMixerOutlinerPropertyColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 210–223

```
212 Объявляет — const TWeakPtr<ISceneOutlinerTreeItem> WeakRowPtr = TreeItem;
214 Возвращает SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Visibility(EVisibility::SelfHitTestInvisible) [ SNew(SInlinePropertyCellWidget, Property->GetFName(), TreeItem) .OnPropertyValueChanged(this, &FObjectMixerOutlinerPropertyColumn::OnPropertyChanged, WeakRowPtr) ]
```

<a id="sym-176484"></a>

## FObjectMixerOutlinerPropertyColumn::OnPropertyChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/Modes/OutlinerColumns/ObjectMixerOutlinerColumns.cpp, строка 225 · function

```
void FObjectMixerOutlinerPropertyColumn::OnPropertyChanged(const FPropertyChangedEvent & Event,TWeakPtr<ISceneOutlinerTreeItem> WeakRowPtr) const
```

AST · строки 225–260

```
227 Если (const TSharedPtr<ISceneOutlinerTreeItem> TreeItem = WeakRowPtr.Pin())
229   Если (FObjectMixerEditorListRowData* RowData = FObjectMixerUtils::GetRowData(TreeItem))
231     Если (const TSharedPtr<SObjectMixerEditorList> ListView = RowData->GetListView().Pin())
234       Если (ListView->GetSelectedTreeViewItemCount() < 2)
236         Завершает вызов без значения
239       Объявляет — const EPropertyValueSetFlags::Type Flag = Event.ChangeType & EPropertyChangeType::Interactive ? EPropertyValueSetFlags::InteractiveChange : EPropertyValueSetFlags::DefaultFlags;
243       Объявляет — FObjectMixerEditorListRowData::FPropertyPropagationInfo PropagationInfo;
244       Записывает в PropagationInfo.RowIdentifier значение TreeItem->GetID()
245       Записывает в PropagationInfo.PropertyName значение Property->GetFName()
246       Записывает в PropagationInfo.PropertyValueSetFlags значение Flag
248       Если (Flag == EPropertyValueSetFlags::InteractiveChange)
250         Вызывает RowData->PropagateChangesToSimilarSelectedRowProperties(TreeItem.ToSharedRef(), PropagationInfo)
252       Иначе
255         Вызывает ListView->AddToPendingPropertyPropagations(PropagationInfo)
```

<a id="sym-176485"></a>

## FObjectMixerEditorList::Initialize

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 20 · function

```
void FObjectMixerEditorList::Initialize()
```

AST · строки 20–32

```
22 Вызывает RegisterAndMapContextMenuCommands()
24 Вызывает BindRefreshDelegates()
28 Записывает в OnBlueprintFilterCompiledHandle значение FObjectMixerEditorModule::Get().OnBlueprintFilterCompiled().AddLambda([this]() { CacheAndRebuildFilters(true); })
```

<a id="sym-176486"></a>

## FObjectMixerEditorList::Initialize::__anon76b652cf0102

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 29 · function

```
FObjectMixerEditorList::Initialize::__anon76b652cf0102()
```

Лямбда AST · строки 29–31

```
28 Захват лямбды — [this]
30 Вызывает CacheAndRebuildFilters(true)
```

<a id="sym-176487"></a>

## FObjectMixerEditorList::RegisterAndMapContextMenuCommands

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 34 · function

```
void FObjectMixerEditorList::RegisterAndMapContextMenuCommands()
```

AST · строки 34–61

```
36 Записывает в ObjectMixerElementEditCommands значение MakeShared<FUICommandList>()
38 Вызывает ObjectMixerElementEditCommands->MapAction(FGenericCommands::Get().Cut, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::ExecuteExecCommand, FString( TEXT("EDIT CUT") ) ), FCanExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::Cut_CanExecute ) )
42 Вызывает ObjectMixerElementEditCommands->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::ExecuteExecCommand, FString( TEXT("EDIT COPY") ) ), FCanExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::Copy_CanExecute ) )
46 Вызывает ObjectMixerElementEditCommands->MapAction(FGenericCommands::Get().Paste, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::ExecuteExecCommand, FString( TEXT("EDIT PASTE") ) ), FCanExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::Paste_CanExecute ) )
50 Вызывает ObjectMixerElementEditCommands->MapAction(FGenericCommands::Get().Duplicate, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::ExecuteExecCommand, FString( TEXT("DUPLICATE") ) ), FCanExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::Duplicate_CanExecute ) )
54 Вызывает ObjectMixerElementEditCommands->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::ExecuteExecCommand, FString( TEXT("DELETE") ) ), FCanExecuteAction::CreateStatic( &FLevelEditorActionCallbacks::Delete_CanExecute ) )
58 Вызывает ObjectMixerElementEditCommands->MapAction(FGenericCommands::Get().Rename, FUIAction(FExecuteAction::CreateRaw(this, &FObjectMixerEditorList::OnRenameCommand)) )
```

<a id="sym-176488"></a>

## FObjectMixerEditorList::RebuildCollectionSelector

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 63 · function

```
void FObjectMixerEditorList::RebuildCollectionSelector()
```

Передаёт управление ListWidget->RebuildCollectionSelector без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает ListWidget->RebuildCollectionSelector()
```

<a id="sym-176489"></a>

## FObjectMixerEditorList::SetDefaultFilterClass

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 68 · function

```
void FObjectMixerEditorList::SetDefaultFilterClass(UClass * InNewClass)
```

AST · строки 68–72

```
70 Записывает в DefaultFilterClass значение InNewClass
71 Вызывает AddObjectFilterClass(InNewClass, false)
```

<a id="sym-176490"></a>

## FObjectMixerEditorList::IsClassSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 74 · function

```
bool FObjectMixerEditorList::IsClassSelected(UClass * InClass) const
```

AST · строки 74–77

```
76 Возвращает GetObjectFilterClasses().Contains(InClass)
```

<a id="sym-176491"></a>

## FObjectMixerEditorList::GetObjectFilterInstances

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 79 · function

```
const TArray<TObjectPtr<UObjectMixerObjectFilter>> & FObjectMixerEditorList::GetObjectFilterInstances()
```

Границы Ctags · строки 79–87

```
81 Если (ObjectFilterInstances.Num() == 0)
83   Вызывает CacheObjectFilterInstances()
86 Возвращает ObjectFilterInstances
```

<a id="sym-176492"></a>

## FObjectMixerEditorList::GetMainObjectFilterInstance

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 89 · function

```
const UObjectMixerObjectFilter * FObjectMixerEditorList::GetMainObjectFilterInstance()
```

AST · строки 89–92

```
91 Возвращает GetObjectFilterInstances().Num() > 0 ? GetObjectFilterInstances()[0].Get() : nullptr
```

<a id="sym-176493"></a>

## FObjectMixerEditorList::CacheObjectFilterInstances

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 94 · function

```
void FObjectMixerEditorList::CacheObjectFilterInstances()
```

AST · строки 94–108

```
96 Вызывает ObjectFilterInstances.Reset()
98 Если (ObjectFilterClasses.Num() > 0)
100   Перебор — for (const TSubclassOf<UObjectMixerObjectFilter>& Class : ObjectFilterClasses)
102     Объявляет — UObjectMixerObjectFilter* NewInstance = NewObject<UObjectMixerObjectFilter>(GetTransientPackage(), Class);
103     Вызывает ObjectFilterInstances.Add(TObjectPtr<UObjectMixerObjectFilter>(NewInstance))
106   Вызывает BuildPerformanceCache()
```

<a id="sym-176494"></a>

## FObjectMixerEditorList::ForceGetObjectClassesToFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 110 · function

```
TSet<UClass * > FObjectMixerEditorList::ForceGetObjectClassesToFilter()
```

AST · строки 110–119

```
112 Объявляет — TSet<UClass*> ReturnValue;
113 Перебор — for (const TObjectPtr<UObjectMixerObjectFilter>& Filter : GetObjectFilterInstances())
115   Вызывает ReturnValue.Append(Filter->GetObjectClassesToFilter())
118 Возвращает ReturnValue
```

<a id="sym-176495"></a>

## FObjectMixerEditorList::ForceGetObjectClassesToPlace

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 121 · function

```
TSet<TSubclassOf<AActor>> FObjectMixerEditorList::ForceGetObjectClassesToPlace()
```

AST · строки 121–131

```
123 Объявляет — TSet<TSubclassOf<AActor>> ReturnValue;
125 Перебор — for (const TObjectPtr<UObjectMixerObjectFilter>& Filter : GetObjectFilterInstances())
127   Вызывает ReturnValue.Append(Filter->GetObjectClassesToPlace())
130 Возвращает ReturnValue
```

<a id="sym-176496"></a>

## FObjectMixerEditorList::AddObjectFilterClass

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 133 · function

```
void FObjectMixerEditorList::AddObjectFilterClass(UClass * InObjectFilterClass,const bool bShouldRebuild)
```

AST · строки 133–146

```
135 Если (ensureAlwaysMsgf(InObjectFilterClass->IsChildOf(UObjectMixerObjectFilter::StaticClass()), TEXT("%hs: Class '%s' is not a child of UObjectMixerObjectFilter."), __FUNCTION__, *InObjectFilterClass->GetName()))
137   Вызывает ObjectFilterClasses.AddUnique(InObjectFilterClass)
139   Вызывает CacheObjectFilterInstances()
141   Если (bShouldRebuild)
143     Вызывает RequestRebuildList()
```

<a id="sym-176497"></a>

## FObjectMixerEditorList::RemoveObjectFilterClass

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 148 · function

```
void FObjectMixerEditorList::RemoveObjectFilterClass(UClass * InObjectFilterClass,const bool bCacheAndRebuild)
```

AST · строки 148–154

```
150 Если (ObjectFilterClasses.Remove(InObjectFilterClass) > 0 && bCacheAndRebuild)
152   Вызывает CacheAndRebuildFilters()
```

<a id="sym-176498"></a>

## FObjectMixerEditorList::GetModulePtr

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 156 · function

```
FObjectMixerEditorModule * FObjectMixerEditorList::GetModulePtr() const
```

AST · строки 156–159

```
158 Возвращает FModuleManager::GetModulePtr<FObjectMixerEditorModule>(GetModuleName())
```

<a id="sym-176499"></a>

## FObjectMixerEditorList::GetSerializedData

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 161 · function

```
UObjectMixerEditorSerializedData * FObjectMixerEditorList::GetSerializedData() const
```

AST · строки 161–164

```
163 Возвращает GetMutableDefault<UObjectMixerEditorSerializedData>()
```

<a id="sym-176500"></a>

## FObjectMixerEditorList::RequestAddObjectsToCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 166 · function

```
bool FObjectMixerEditorList::RequestAddObjectsToCollection(const FName & CollectionName,const TSet<FSoftObjectPath> & ObjectsToAdd) const
```

AST · строки 166–187

```
168 Если (UObjectMixerEditorSerializedData* SerializedData = GetSerializedData())
170   Если (auto It = GetObjectFilterClasses().CreateConstIterator(); It)
172     Объявляет — const TSubclassOf<UObjectMixerObjectFilter>& Class = *It;
173     Объявляет — const FName FilterName = Class->GetFName();
174     Если (SerializedData->AddObjectsToCollection(FilterName, CollectionName, ObjectsToAdd))
176       Если (IsCollectionSelected(CollectionName))
178         Вызывает RequestRebuildList()
180       Возвращает true
182     Возвращает false
186 Возвращает false
```

<a id="sym-176501"></a>

## FObjectMixerEditorList::RequestRemoveObjectsFromCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 189 · function

```
bool FObjectMixerEditorList::RequestRemoveObjectsFromCollection(const FName & CollectionName,const TSet<FSoftObjectPath> & ObjectsToRemove) const
```

AST · строки 189–212

```
191 Если (UObjectMixerEditorSerializedData* SerializedData = GetSerializedData())
193   Перебор — for (const TSubclassOf<UObjectMixerObjectFilter>& Class : GetObjectFilterClasses())
195     Объявляет — const FName FilterName = Class->GetFName();
196     Если (SerializedData->DoesCollectionExist(FilterName, CollectionName))
198       Если (SerializedData->RemoveObjectsFromCollection(FilterName, CollectionName, ObjectsToRemove))
200         Если (IsCollectionSelected(CollectionName))
202           Вызывает RequestRebuildList()
204         Возвращает true
206       Возвращает false
211 Возвращает false
```

<a id="sym-176502"></a>

## FObjectMixerEditorList::RequestRemoveCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 214 · function

```
bool FObjectMixerEditorList::RequestRemoveCollection(const FName & CollectionName) const
```

AST · строки 214–229

```
216 Если (UObjectMixerEditorSerializedData* SerializedData = GetSerializedData())
218   Перебор — for (const TSubclassOf<UObjectMixerObjectFilter>& Class : GetObjectFilterClasses())
220     Объявляет — const FName FilterName = Class->GetFName();
221     Если (SerializedData->DoesCollectionExist(FilterName, CollectionName))
223       Возвращает SerializedData->RemoveCollection(FilterName, CollectionName)
228 Возвращает false
```

<a id="sym-176503"></a>

## FObjectMixerEditorList::RequestDuplicateCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 231 · function

```
bool FObjectMixerEditorList::RequestDuplicateCollection(const FName & CollectionToDuplicateName,FName & DesiredDuplicateName) const
```

AST · строки 231–246

```
233 Если (UObjectMixerEditorSerializedData* SerializedData = GetSerializedData())
235   Перебор — for (const TSubclassOf<UObjectMixerObjectFilter>& Class : GetObjectFilterClasses())
237     Объявляет — const FName FilterName = Class->GetFName();
238     Если (SerializedData->DoesCollectionExist(FilterName, CollectionToDuplicateName))
240       Возвращает SerializedData->DuplicateCollection(FilterName, CollectionToDuplicateName, DesiredDuplicateName)
245 Возвращает false
```

<a id="sym-176504"></a>

## FObjectMixerEditorList::RequestReorderCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 248 · function

```
bool FObjectMixerEditorList::RequestReorderCollection(const FName & CollectionToMoveName,const FName & CollectionInsertBeforeName) const
```

AST · строки 248–263

```
250 Если (UObjectMixerEditorSerializedData* SerializedData = GetSerializedData())
252   Перебор — for (const TSubclassOf<UObjectMixerObjectFilter>& Class : GetObjectFilterClasses())
254     Объявляет — const FName FilterName = Class->GetFName();
255     Если (SerializedData->DoesCollectionExist(FilterName, CollectionToMoveName))
257       Возвращает SerializedData->ReorderCollection(FilterName, CollectionToMoveName, CollectionInsertBeforeName)
262 Возвращает false
```

<a id="sym-176505"></a>

## FObjectMixerEditorList::RequestRenameCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 265 · function

```
bool FObjectMixerEditorList::RequestRenameCollection(const FName & CollectionNameToRename,const FName & NewCollectionName) const
```

AST · строки 265–281

```
268 Если (UObjectMixerEditorSerializedData* SerializedData = GetSerializedData())
270   Перебор — for (const TSubclassOf<UObjectMixerObjectFilter>& Class : GetObjectFilterClasses())
272     Объявляет — const FName FilterName = Class->GetFName();
273     Если (SerializedData->DoesCollectionExist(FilterName, CollectionNameToRename))
275       Возвращает SerializedData->RenameCollection(FilterName, CollectionNameToRename, NewCollectionName)
280 Возвращает false
```

<a id="sym-176506"></a>

## FObjectMixerEditorList::DoesCollectionExist

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 283 · function

```
bool FObjectMixerEditorList::DoesCollectionExist(const FName & CollectionName) const
```

AST · строки 283–298

```
285 Если (UObjectMixerEditorSerializedData* SerializedData = GetSerializedData())
287   Перебор — for (const TSubclassOf<UObjectMixerObjectFilter>& Class : GetObjectFilterClasses())
289     Объявляет — const FName FilterName = Class->GetFName();
290     Если (SerializedData->DoesCollectionExist(FilterName, CollectionName))
292       Возвращает true
297 Возвращает false
```

<a id="sym-176507"></a>

## FObjectMixerEditorList::IsObjectInCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 300 · function

```
bool FObjectMixerEditorList::IsObjectInCollection(const FName & CollectionName,const FSoftObjectPath & InObject) const
```

AST · строки 300–315

```
302 Если (UObjectMixerEditorSerializedData* SerializedData = GetSerializedData())
304   Перебор — for (const TSubclassOf<UObjectMixerObjectFilter>& Class : GetObjectFilterClasses())
306     Объявляет — const FName FilterName = Class->GetFName();
307     Если (SerializedData->DoesCollectionExist(FilterName, CollectionName))
309       Возвращает SerializedData->IsObjectInCollection(FilterName, CollectionName, InObject)
314 Возвращает false
```

<a id="sym-176508"></a>

## FObjectMixerEditorList::GetCollectionsForObject

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 317 · function

```
TSet<FName> FObjectMixerEditorList::GetCollectionsForObject(const FSoftObjectPath & InObject) const
```

AST · строки 317–330

```
319 Объявляет — TSet<FName> ReturnValue;
320 Если (UObjectMixerEditorSerializedData* SerializedData = GetSerializedData())
322   Перебор — for (const TSubclassOf<UObjectMixerObjectFilter>& Class : GetObjectFilterClasses())
324     Объявляет — const FName FilterName = Class->GetFName();
325     Вызывает ReturnValue.Append(SerializedData->GetCollectionsForObject(FilterName, InObject))
329 Возвращает ReturnValue
```

<a id="sym-176509"></a>

## FObjectMixerEditorList::GetAllCollectionNames

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 332 · function

```
TArray<FName> FObjectMixerEditorList::GetAllCollectionNames() const
```

AST · строки 332–345

```
334 Объявляет — TArray<FName> ReturnValue;
335 Если (UObjectMixerEditorSerializedData* SerializedData = GetSerializedData())
337   Перебор — for (const TSubclassOf<UObjectMixerObjectFilter>& Class : GetObjectFilterClasses())
339     Объявляет — const FName FilterName = Class->GetFName();
340     Вызывает ReturnValue.Append(SerializedData->GetAllCollectionNames(FilterName))
344 Возвращает ReturnValue
```

<a id="sym-176510"></a>

## FObjectMixerEditorList::GetDefaultFilterClass

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 347 · function

```
const TSubclassOf<UObjectMixerObjectFilter> & FObjectMixerEditorList::GetDefaultFilterClass() const
```

Границы Ctags · строки 347–350

```
349 Возвращает DefaultFilterClass
```

<a id="sym-176511"></a>

## FObjectMixerEditorList::FObjectMixerEditorList

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 352 · function

```
FObjectMixerEditorList::FObjectMixerEditorList(const FName InModuleName,TSharedPtr<IObjectMixerSelectionInterface> InSelectionInterface)
```

AST · строки 352–360

```
354 Записывает в ModuleName значение InModuleName
355 Записывает в SelectionInterface значение InSelectionInterface.IsValid() ? InSelectionInterface.ToSharedRef() : MakeShared<FLevelEditorObjectMixerSelectionInterface>()
359 Вызывает OnPostFilterChangeDelegate.AddRaw(this, &FObjectMixerEditorList::OnPostFilterChange)
```

<a id="sym-176512"></a>

## FObjectMixerEditorList::~FObjectMixerEditorList

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 362 · function

```
FObjectMixerEditorList::~FObjectMixerEditorList()
```

AST · строки 362–372

```
364 Вызывает FlushWidget()
366 Вызывает UnbindRefreshDelegates()
368 Если (FObjectMixerEditorModule* ObjectMixerEditorModule = FModuleManager::GetModulePtr<FObjectMixerEditorModule>("ObjectMixer"))
370   Вызывает ObjectMixerEditorModule->OnBlueprintFilterCompiled().Remove(OnBlueprintFilterCompiledHandle)
```

<a id="sym-176513"></a>

## FObjectMixerEditorList::FlushWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 374 · function

```
void FObjectMixerEditorList::FlushWidget()
```

AST · строки 374–380

```
376 Вызывает OnPreFilterChangeDelegate.RemoveAll(this)
377 Вызывает OnPostFilterChangeDelegate.RemoveAll(this)
379 Вызывает ListWidget.Reset()
```

<a id="sym-176514"></a>

## FObjectMixerEditorList::GetOrCreateWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 382 · function

```
TSharedRef<SWidget> FObjectMixerEditorList::GetOrCreateWidget()
```

AST · строки 382–392

```
384 Если (!ListWidget.IsValid())
386   Вызывает CreateWidget()
389 Вызывает RequestRebuildList()
391 Возвращает ListWidget.ToSharedRef()
```

<a id="sym-176515"></a>

## FObjectMixerEditorList::CreateWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 394 · function

```
TSharedRef<SWidget> FObjectMixerEditorList::CreateWidget()
```

AST · строки 394–397

```
396 Возвращает SAssignNew(ListWidget, SObjectMixerEditorList, SharedThis(this))
```

<a id="sym-176516"></a>

## FObjectMixerEditorList::RequestRegenerateListWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 399 · function

```
void FObjectMixerEditorList::RequestRegenerateListWidget()
```

AST · строки 399–405

```
401 Если (FObjectMixerEditorModule* Module = GetModulePtr())
403   Вызывает Module->RegenerateListWidget()
```

<a id="sym-176517"></a>

## FObjectMixerEditorList::OnPostFilterChange

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 407 · function

```
void FObjectMixerEditorList::OnPostFilterChange()
```

Передаёт управление RequestRebuildList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 407–410

```
409 Вызывает RequestRebuildList()
```

<a id="sym-176518"></a>

## FObjectMixerEditorList::RequestRebuildList

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 412 · function

```
void FObjectMixerEditorList::RequestRebuildList() const
```

AST · строки 412–418

```
414 Если (ListWidget.IsValid())
416   Вызывает ListWidget->RequestRebuildList()
```

<a id="sym-176519"></a>

## FObjectMixerEditorList::RefreshList

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 420 · function

```
void FObjectMixerEditorList::RefreshList() const
```

AST · строки 420–426

```
422 Если (ListWidget.IsValid())
424   Вызывает ListWidget->RefreshList()
```

<a id="sym-176520"></a>

## FObjectMixerEditorList::BuildPerformanceCache

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 428 · function

```
void FObjectMixerEditorList::BuildPerformanceCache()
```

AST · строки 428–501

```
430 Объявляет — TSet<UClass*> LocalObjectClassesToFilterCache;
431 Объявляет — TSet<FName> LocalColumnsToShowByDefaultCache;
432 Объявляет — TSet<FName> LocalColumnsToExcludeCache;
433 Объявляет — TSet<FName> LocalForceAddedColumnsCache;
435 Записывает в bShouldIncludeUnsupportedPropertiesCache значение false
436 Записывает в bShouldShowTransientObjectsCache значение false
439 Перебор — for (const TObjectPtr<UObjectMixerObjectFilter>& FilterInstance : GetObjectFilterInstances())
441   Если (!FilterInstance)
443     Вызывает UE_LOGF(LogObjectMixerEditor, Display, "%s: UObjectMixerObjectFilter instance not valid.", __FUNCTION__)
444     Переходит к следующей итерации — continue;
447   Вызывает LocalObjectClassesToFilterCache.Append(FilterInstance->GetObjectClassesToFilter())
448   Вызывает LocalColumnsToShowByDefaultCache.Append(FilterInstance->GetColumnsToShowByDefault())
449   Вызывает LocalColumnsToExcludeCache.Append(FilterInstance->GetColumnsToExclude())
450   Вызывает LocalForceAddedColumnsCache.Append(FilterInstance->GetForceAddedColumns())
453   Если (!bShouldIncludeUnsupportedPropertiesCache)
455     Записывает в bShouldIncludeUnsupportedPropertiesCache значение FilterInstance->ShouldIncludeUnsupportedProperties()
457   Если (!bShouldShowTransientObjectsCache)
459     Записывает в bShouldShowTransientObjectsCache значение FilterInstance->GetShowTransientObjects()
463 Если (LocalObjectClassesToFilterCache.Difference(ObjectClassesToFilterCache).Num() > 0 || ObjectClassesToFilterCache.Difference(LocalObjectClassesToFilterCache).Num() > 0)
466   Записывает в ObjectClassesToFilterCache значение LocalObjectClassesToFilterCache
469 Если (LocalColumnsToShowByDefaultCache.Difference(ColumnsToShowByDefaultCache).Num() > 0 || ColumnsToShowByDefaultCache.Difference(LocalColumnsToShowByDefaultCache).Num() > 0)
472   Записывает в ColumnsToShowByDefaultCache значение LocalColumnsToShowByDefaultCache
475 Если (LocalColumnsToExcludeCache.Difference(ColumnsToExcludeCache).Num() > 0 || ColumnsToExcludeCache.Difference(LocalColumnsToExcludeCache).Num() > 0)
478   Записывает в ColumnsToExcludeCache значение LocalColumnsToExcludeCache
481 Если (LocalForceAddedColumnsCache.Difference(ForceAddedColumnsCache).Num() > 0 || ForceAddedColumnsCache.Difference(LocalForceAddedColumnsCache).Num() > 0)
484   Записывает в ForceAddedColumnsCache значение LocalForceAddedColumnsCache
488 Если (const UObjectMixerObjectFilter* FilterInstance = GetMainObjectFilterInstance())
490   Если (const EObjectMixerInheritanceInclusionOptions PropertyInheritanceInclusionOptions = FilterInstance->GetObjectMixerPropertyInheritanceInclusionOptions(); PropertyInheritanceInclusionOptions != PropertyInheritanceInclusionOptionsCache)
494     Записывает в PropertyInheritanceInclusionOptionsCache значение PropertyInheritanceInclusionOptions
497 Иначе
499   Вызывает UE_LOGF(LogObjectMixerEditor, Display, "%s: No Main UObjectMixerObjectFilter instance found.", __FUNCTION__)
```

<a id="sym-176521"></a>

## FObjectMixerEditorList::ShouldShowTransientObjects

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 503 · function

```
bool FObjectMixerEditorList::ShouldShowTransientObjects() const
```

AST · строки 503–506

```
505 Возвращает bShouldShowTransientObjectsCache
```

<a id="sym-176522"></a>

## FObjectMixerEditorList::OnRenameCommand

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 508 · function

```
void FObjectMixerEditorList::OnRenameCommand()
```

AST · строки 508–514

```
510 Если (ListWidget.IsValid())
512   Вызывает ListWidget->OnRenameCommand()
512   Операция — ;
```

<a id="sym-176523"></a>

## FObjectMixerEditorList::GetSelectedTreeViewItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 516 · function

```
TArray<TSharedPtr<ISceneOutlinerTreeItem>> FObjectMixerEditorList::GetSelectedTreeViewItems() const
```

AST · строки 516–524

```
518 Если (ListWidget.IsValid())
520   Возвращает ListWidget->GetSelectedTreeViewItems()
523 Возвращает {}
```

<a id="sym-176524"></a>

## FObjectMixerEditorList::GetSelectedTreeViewItemCount

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 526 · function

```
int32 FObjectMixerEditorList::GetSelectedTreeViewItemCount() const
```

AST · строки 526–534

```
528 Если (ListWidget.IsValid())
530   Возвращает ListWidget->GetSelectedTreeViewItemCount()
533 Возвращает INDEX_NONE
```

<a id="sym-176525"></a>

## FObjectMixerEditorList::GetSoloRows

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 536 · function

```
TSet<TSharedPtr<ISceneOutlinerTreeItem>> FObjectMixerEditorList::GetSoloRows() const
```

AST · строки 536–544

```
538 Если (ListWidget.IsValid())
540   Возвращает ListWidget->GetSoloRows()
543 Возвращает {}
```

<a id="sym-176526"></a>

## FObjectMixerEditorList::ClearSoloRows

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 546 · function

```
void FObjectMixerEditorList::ClearSoloRows()
```

AST · строки 546–552

```
548 Если (ListWidget.IsValid())
550   Вызывает ListWidget->ClearSoloRows()
```

<a id="sym-176527"></a>

## FObjectMixerEditorList::IsListInSoloState

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 554 · function

```
bool FObjectMixerEditorList::IsListInSoloState() const
```

AST · строки 554–562

```
556 Если (ListWidget.IsValid())
558   Возвращает ListWidget->IsListInSoloState()
561 Возвращает false
```

<a id="sym-176528"></a>

## FObjectMixerEditorList::EvaluateAndSetEditorVisibilityPerRow

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 564 · function

```
void FObjectMixerEditorList::EvaluateAndSetEditorVisibilityPerRow()
```

AST · строки 564–570

```
566 Если (ListWidget.IsValid())
568   Вызывает ListWidget->EvaluateAndSetEditorVisibilityPerRow()
```

<a id="sym-176529"></a>

## FObjectMixerEditorList::GetSelectedCollections

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 572 · function

```
const TSet<FName> & FObjectMixerEditorList::GetSelectedCollections() const
```

Границы Ctags · строки 572–575

```
574 Возвращает SelectedCollections
```

<a id="sym-176530"></a>

## FObjectMixerEditorList::IsCollectionSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 577 · function

```
bool FObjectMixerEditorList::IsCollectionSelected(const FName & CollectionName) const
```

AST · строки 577–580

```
579 Возвращает GetSelectedCollections().Contains(CollectionName)
```

<a id="sym-176531"></a>

## FObjectMixerEditorList::SetSelectedCollections

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 582 · function

```
void FObjectMixerEditorList::SetSelectedCollections(const TSet<FName> InSelectedCollections)
```

Выполняет присваивание SelectedCollections из InSelectedCollections. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 582–585

```
584 Записывает в SelectedCollections значение InSelectedCollections
```

<a id="sym-176532"></a>

## FObjectMixerEditorList::SetCollectionSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 587 · function

```
void FObjectMixerEditorList::SetCollectionSelected(const FName & CollectionName,const bool bNewSelected)
```

AST · строки 587–609

```
589 Если (UObjectMixerEditorSerializedData* SerializedData = GetMutableDefault<UObjectMixerEditorSerializedData>())
591   Перебор — for (const TSubclassOf<UObjectMixerObjectFilter>& Class : GetObjectFilterClasses())
593     Объявляет — const FName FilterName = Class->GetFName();
594     Если (SerializedData->DoesCollectionExist(FilterName, CollectionName))
596       Если (bNewSelected)
598         Вызывает SelectedCollections.Add(CollectionName)
600       Иначе
602         Вызывает SelectedCollections.Remove(CollectionName)
605       Завершает вызов без значения
```

<a id="sym-176533"></a>

## FObjectMixerEditorList::BindRefreshDelegates

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 611 · function

```
void FObjectMixerEditorList::BindRefreshDelegates()
```

AST · строки 611–706

```
613 Вызывает check(GEngine && GEditor)
614 Вызывает DelegateHandles.Add(GEngine->OnLevelActorListChanged().AddLambda([this]() { RequestRebuildList(); }))
619 Вызывает DelegateHandles.Add(GEngine->OnActorFolderAdded().AddLambda([this](UActorFolder*) { RequestRebuildList(); }))
624 Вызывает DelegateHandles.Add(GEngine->OnActorFoldersUpdatedEvent().AddLambda([this](ULevel*) { RequestRebuildList(); }))
629 Вызывает DelegateHandles.Add(GEngine->OnLevelActorFolderChanged().AddLambda([this](const AActor*, FName) { RequestRebuildList(); }))
634 Вызывает DelegateHandles.Add(GEngine->OnLevelActorAttached().AddLambda([this](AActor*, const AActor*) { RequestRebuildList(); }))
639 Вызывает DelegateHandles.Add(GEngine->OnLevelActorDetached().AddLambda([this](AActor*, const AActor*) { RequestRebuildList(); }))
644 Вызывает DelegateHandles.Add(GEditor->OnLevelActorAdded().AddLambda([this](AActor*) { RequestRebuildList(); }))
649 Вызывает DelegateHandles.Add(GEditor->OnLevelActorDeleted().AddLambda([this](AActor*) { RequestRebuildList(); }))
654 Вызывает DelegateHandles.Add(FEditorDelegates::MapChange.AddLambda([this](uint32) { RequestRebuildList(); }))
659 Вызывает DelegateHandles.Add(FEditorDelegates::PostUndoRedo.AddLambda([this]() { RequestRebuildList(); // Because we can undo/redo collection adds and removes, we need to save the data after each GetMutableDefault<UObjectMixerEditorSerializedData>()->SaveConfig(); }))
667 Вызывает DelegateHandles.Add(FCoreUObjectDelegates::OnObjectTransacted.AddLambda([this](UObject*, const FTransactionObjectEvent& Event) { if (Event.GetEventType() == ETransactionObjectEventType::Finalized) { if (Event.HasNameChange()) { RequestRebuildList(); } else if (const TSet<FName> PropertiesThatRequireRefresh = GetPropertiesThatRequireRefresh(); PropertiesThatRequireRefresh.Num() > 0) { const TSet<FName> ChangedPropertyNames = TSet<FName>(Event.GetChangedProperties()); if (ChangedPropertyNames.Intersect(PropertiesThatRequireRefresh).Num() > 0) { RequestRebuildList(); } } } }))
687 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
688 Вызывает DelegateHandles.Add(LevelEditorModule.OnComponentsEdited().AddLambda([this]() { RequestRebuildList(); }))
693 Вызывает DelegateHandles.Add(FLevelEditorSequencerIntegration::Get().GetOnSequencersChanged().AddLambda([this] { RequestRebuildList(); }))
698 Вызывает DelegateHandles.Add(GetMutableDefault<UObjectMixerEditorSettings>()->OnSettingChanged().AddLambda( [this](UObject*, FPropertyChangedEvent& Event) { if (UObjectMixerEditorSettings::DoesPropertyChangeRequireListRebuild(Event)) { RequestRebuildList(); } }))
```

<a id="sym-176534"></a>

## FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0202

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 615 · function

```
FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0202()
```

Лямбда AST · строки 615–617

```
614 Захват лямбды — [this]
616 Вызывает RequestRebuildList()
```

<a id="sym-176535"></a>

## FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0302

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 620 · function

```
FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0302(UActorFolder*)
```

Лямбда AST · строки 620–622

```
619 Захват лямбды — [this]
621 Вызывает RequestRebuildList()
```

<a id="sym-176536"></a>

## FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0402

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 625 · function

```
FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0402(ULevel*)
```

Лямбда AST · строки 625–627

```
624 Захват лямбды — [this]
626 Вызывает RequestRebuildList()
```

<a id="sym-176537"></a>

## FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0502

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 630 · function

```
FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0502(const AActor*, FName)
```

Лямбда AST · строки 630–632

```
629 Захват лямбды — [this]
631 Вызывает RequestRebuildList()
```

<a id="sym-176538"></a>

## FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0602

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 635 · function

```
FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0602(AActor*, const AActor*)
```

Лямбда AST · строки 635–637

```
634 Захват лямбды — [this]
636 Вызывает RequestRebuildList()
```

<a id="sym-176539"></a>

## FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0702

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 640 · function

```
FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0702(AActor*, const AActor*)
```

Лямбда AST · строки 640–642

```
639 Захват лямбды — [this]
641 Вызывает RequestRebuildList()
```

<a id="sym-176540"></a>

## FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0802

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 645 · function

```
FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0802(AActor*)
```

Лямбда AST · строки 645–647

```
644 Захват лямбды — [this]
646 Вызывает RequestRebuildList()
```

<a id="sym-176541"></a>

## FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0902

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 650 · function

```
FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0902(AActor*)
```

Лямбда AST · строки 650–652

```
649 Захват лямбды — [this]
651 Вызывает RequestRebuildList()
```

<a id="sym-176542"></a>

## FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0a02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 655 · function

```
FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0a02(uint32)
```

Лямбда AST · строки 655–657

```
654 Захват лямбды — [this]
656 Вызывает RequestRebuildList()
```

<a id="sym-176543"></a>

## FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0b02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 660 · function

```
FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0b02()
```

Лямбда AST · строки 660–665

```
659 Захват лямбды — [this]
661 Вызывает RequestRebuildList()
664 Вызывает GetMutableDefault<UObjectMixerEditorSerializedData>()->SaveConfig()
```

<a id="sym-176544"></a>

## FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0c02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 668 · function

```
FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0c02(UObject*, const FTransactionObjectEvent& Event)
```

Лямбда AST · строки 668–685

```
667 Захват лямбды — [this]
669 Если (Event.GetEventType() == ETransactionObjectEventType::Finalized)
671   Если (Event.HasNameChange())
673     Вызывает RequestRebuildList()
675   Иначе
675     Если (const TSet<FName> PropertiesThatRequireRefresh = GetPropertiesThatRequireRefresh(); PropertiesThatRequireRefresh.Num() > 0)
677       Объявляет — const TSet<FName> ChangedPropertyNames = TSet<FName>(Event.GetChangedProperties());
679       Если (ChangedPropertyNames.Intersect(PropertiesThatRequireRefresh).Num() > 0)
681         Вызывает RequestRebuildList()
```

<a id="sym-176545"></a>

## FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0d02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 689 · function

```
FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0d02()
```

Лямбда AST · строки 689–691

```
688 Захват лямбды — [this]
690 Вызывает RequestRebuildList()
```

<a id="sym-176546"></a>

## FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0e02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 694 · function

```
FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0e02
```

Лямбда AST · строки 694–696

```
693 Захват лямбды — [this]
695 Вызывает RequestRebuildList()
```

<a id="sym-176547"></a>

## FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0f02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 700 · function

```
FObjectMixerEditorList::BindRefreshDelegates::__anon76b652cf0f02(UObject*, FPropertyChangedEvent& Event)
```

Лямбда AST · строки 700–705

```
699 Захват лямбды — [this]
701 Если (UObjectMixerEditorSettings::DoesPropertyChangeRequireListRebuild(Event))
703   Вызывает RequestRebuildList()
```

<a id="sym-176548"></a>

## FObjectMixerEditorList::UnbindRefreshDelegates

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 708 · function

```
void FObjectMixerEditorList::UnbindRefreshDelegates()
```

AST · строки 708–754

```
711 Если (GEngine)
713   Вызывает GEngine->OnLevelActorFolderChanged().RemoveAll(this)
714   Вызывает GEngine->OnLevelActorListChanged().RemoveAll(this)
715   Вызывает GEngine->OnActorFolderAdded().RemoveAll(this)
716   Вызывает GEngine->OnLevelActorDetached().RemoveAll(this)
717   Вызывает GEngine->OnLevelActorAttached().RemoveAll(this)
718   Вызывает GEngine->OnActorFolderAdded().RemoveAll(this)
719   Вызывает GEngine->OnActorFoldersUpdatedEvent().RemoveAll(this)
722 Если (GEditor)
724   Вызывает GEditor->OnLevelActorAdded().RemoveAll(this)
725   Вызывает GEditor->OnLevelActorDeleted().RemoveAll(this)
726   Вызывает GEditor->GetSelectedActors()->SelectionChangedEvent.RemoveAll(this)
729 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
730 Вызывает FEditorDelegates::PostUndoRedo.RemoveAll(this)
731 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
732 Вызывает FCoreUObjectDelegates::OnObjectTransacted.RemoveAll(this)
734 Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
736   Вызывает LevelEditorModule->OnComponentsEdited().RemoveAll(this)
739 Вызывает FLevelEditorSequencerIntegration::Get().GetOnSequencersChanged().RemoveAll(this)
741 Если (FModuleManager::Get().IsModuleLoaded(TEXT("ObjectMixer")))
743   Если (UObjectMixerEditorSettings* Settings = GetMutableDefault<UObjectMixerEditorSettings>())
745     Вызывает Settings->OnSettingChanged().RemoveAll(this)
749 Перебор — for (FDelegateHandle& Delegate : DelegateHandles)
751   Вызывает Delegate.Reset()
753 Вызывает DelegateHandles.Empty()
```

<a id="sym-176549"></a>

## FObjectMixerEditorList::GetPropertiesThatRequireRefresh

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorList.cpp, строка 756 · function

```
TSet<FName> FObjectMixerEditorList::GetPropertiesThatRequireRefresh()
```

AST · строки 756–766

```
758 Объявляет — TSet<FName> ReturnValue;
760 Перебор — for (const TObjectPtr<UObjectMixerObjectFilter>& Instance : GetObjectFilterInstances())
762   Вызывает ReturnValue.Append(Instance->GetPropertiesThatRequireListRefresh())
765 Возвращает ReturnValue
```

<a id="sym-176550"></a>

## FObjectMixerEditorListRowData::GetObjectFilterInstances

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorListRowData.cpp, строка 13 · function

```
const TArray<TObjectPtr<UObjectMixerObjectFilter>> & FObjectMixerEditorListRowData::GetObjectFilterInstances() const
```

Границы Ctags · строки 13–22

```
15 Объявляет — TSharedPtr<SObjectMixerEditorList> ListView = GetListView().Pin();
16 Вызывает check (ListView.IsValid())
18 Объявляет — const TSharedPtr<FObjectMixerEditorList> PinnedListModel = ListView->GetListModelPtr().Pin();
19 Вызывает check (PinnedListModel)
21 Возвращает PinnedListModel->GetObjectFilterInstances()
```

<a id="sym-176551"></a>

## FObjectMixerEditorListRowData::GetMainObjectFilterInstance

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorListRowData.cpp, строка 24 · function

```
const UObjectMixerObjectFilter * FObjectMixerEditorListRowData::GetMainObjectFilterInstance() const
```

AST · строки 24–35

```
26 Если (TSharedPtr<SObjectMixerEditorList> ListView = GetListView().Pin(); ListView.IsValid())
28   Если (const TSharedPtr<FObjectMixerEditorList> PinnedListModel = ListView->GetListModelPtr().Pin())
30     Возвращает PinnedListModel->GetMainObjectFilterInstance()
34 Возвращает nullptr
```

<a id="sym-176552"></a>

## FObjectMixerEditorListRowData::GetIsTreeViewItemExpanded

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorListRowData.cpp, строка 37 · function

```
bool FObjectMixerEditorListRowData::GetIsTreeViewItemExpanded(const TSharedRef<ISceneOutlinerTreeItem> InRow)
```

AST · строки 37–45

```
39 Если (TSharedPtr<SObjectMixerEditorList> ListView = GetListView().Pin(); ListView.IsValid())
41   Возвращает ListView->IsTreeViewItemExpanded(InRow)
44 Возвращает false
```

<a id="sym-176553"></a>

## FObjectMixerEditorListRowData::SetIsTreeViewItemExpanded

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorListRowData.cpp, строка 47 · function

```
void FObjectMixerEditorListRowData::SetIsTreeViewItemExpanded(const TSharedRef<ISceneOutlinerTreeItem> InRow,const bool bNewExpanded)
```

AST · строки 47–53

```
49 Если (TSharedPtr<SObjectMixerEditorList> ListView = GetListView().Pin(); ListView.IsValid())
51   Вызывает ListView->SetTreeViewItemExpanded(InRow, bNewExpanded)
```

<a id="sym-176554"></a>

## FObjectMixerEditorListRowData::GetIsSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorListRowData.cpp, строка 55 · function

```
bool FObjectMixerEditorListRowData::GetIsSelected(const TSharedRef<ISceneOutlinerTreeItem> InRow)
```

AST · строки 55–63

```
57 Если (TSharedPtr<SObjectMixerEditorList> ListView = GetListView().Pin(); ListView.IsValid())
59   Возвращает ListView->IsTreeViewItemSelected(InRow)
62 Возвращает false
```

<a id="sym-176555"></a>

## FObjectMixerEditorListRowData::SetIsSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorListRowData.cpp, строка 65 · function

```
void FObjectMixerEditorListRowData::SetIsSelected(const TSharedRef<ISceneOutlinerTreeItem> InRow,const bool bNewSelected)
```

AST · строки 65–71

```
67 Если (TSharedPtr<SObjectMixerEditorList> ListView = GetListView().Pin(); ListView.IsValid())
69   Возвращает ListView->SetTreeViewItemSelected(InRow, bNewSelected)
```

<a id="sym-176556"></a>

## FObjectMixerEditorListRowData::HasAtLeastOneChildThatIsNotSolo

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorListRowData.cpp, строка 73 · function

```
bool FObjectMixerEditorListRowData::HasAtLeastOneChildThatIsNotSolo(const TSharedRef<ISceneOutlinerTreeItem> InRow,const bool bRecursive) const
```

AST · строки 73–92

```
75 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& ChildRow : InRow->GetChildren())
77   Если (const TSharedPtr<ISceneOutlinerTreeItem> PinnedChildRow = ChildRow.Pin())
79     Если (!FObjectMixerUtils::GetRowData(PinnedChildRow)->GetRowSoloState())
81       Возвращает true
84     Если (bRecursive && FObjectMixerUtils::GetRowData(PinnedChildRow)->HasAtLeastOneChildThatIsNotSolo(PinnedChildRow.ToSharedRef(), true))
86       Возвращает true
91 Возвращает false
```

<a id="sym-176557"></a>

## FObjectMixerEditorListRowData::GetListView

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorListRowData.cpp, строка 94 · function

```
TWeakPtr<SObjectMixerEditorList> FObjectMixerEditorListRowData::GetListView() const
```

AST · строки 94–102

```
96 Если (SceneOutlinerPtr.IsValid())
98   Возвращает StaticCastSharedPtr<SObjectMixerEditorList>(SceneOutlinerPtr.Pin())
101 Возвращает nullptr
```

<a id="sym-176558"></a>

## FObjectMixerEditorListRowData::GetSelectedTreeViewItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorListRowData.cpp, строка 104 · function

```
TArray<TSharedPtr<ISceneOutlinerTreeItem>> FObjectMixerEditorListRowData::GetSelectedTreeViewItems() const
```

AST · строки 104–112

```
106 Если (TSharedPtr<SObjectMixerEditorList> ListView = GetListView().Pin(); ListView.IsValid())
108   Возвращает ListView->GetSelectedTreeViewItems()
111 Возвращает {}
```

<a id="sym-176559"></a>

## FObjectMixerEditorListRowData::OnChangeVisibility

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorListRowData.cpp, строка 114 · function

```
void FObjectMixerEditorListRowData::OnChangeVisibility(const FSceneOutlinerTreeItemRef TreeItem,const bool bNewVisible)
```

AST · строки 114–125

```
116 Если (FObjectMixerEditorListRowData* RowData = FObjectMixerUtils::GetRowData(TreeItem))
118   Если (TSharedPtr<SObjectMixerEditorList> ListView = GetListView().Pin(); ListView.IsValid())
120     Вызывает ListView->ClearSoloRows()
123   Вызывает RowData->SetUserHiddenInEditor(!bNewVisible)
```

<a id="sym-176560"></a>

## FObjectMixerEditorListRowData::IsUserSetHiddenInEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorListRowData.cpp, строка 127 · function

```
bool FObjectMixerEditorListRowData::IsUserSetHiddenInEditor() const
```

AST · строки 127–130

```
129 Возвращает VisibilityRules.bShouldBeHiddenInEditor
```

<a id="sym-176561"></a>

## FObjectMixerEditorListRowData::SetUserHiddenInEditor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorListRowData.cpp, строка 132 · function

```
void FObjectMixerEditorListRowData::SetUserHiddenInEditor(const bool bNewHidden)
```

Выполняет присваивание VisibilityRules.bShouldBeHiddenInEditor из bNewHidden. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в VisibilityRules.bShouldBeHiddenInEditor значение bNewHidden
```

<a id="sym-176562"></a>

## FObjectMixerEditorListRowData::GetRowSoloState

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorListRowData.cpp, строка 137 · function

```
bool FObjectMixerEditorListRowData::GetRowSoloState() const
```

AST · строки 137–140

```
139 Возвращает VisibilityRules.bShouldBeSolo
```

<a id="sym-176563"></a>

## FObjectMixerEditorListRowData::SetRowSoloState

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorListRowData.cpp, строка 142 · function

```
void FObjectMixerEditorListRowData::SetRowSoloState(const bool bNewSolo)
```

Выполняет присваивание VisibilityRules.bShouldBeSolo из bNewSolo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–145

```
144 Записывает в VisibilityRules.bShouldBeSolo значение bNewSolo
```

<a id="sym-176564"></a>

## FObjectMixerEditorListRowData::ClearSoloRows

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorListRowData.cpp, строка 147 · function

```
void FObjectMixerEditorListRowData::ClearSoloRows() const
```

AST · строки 147–153

```
149 Если (TSharedPtr<SObjectMixerEditorList> ListView = GetListView().Pin(); ListView.IsValid())
151   Вызывает ListView->ClearSoloRows()
```

<a id="sym-176565"></a>

## SetValueOnSelectedItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorListRowData.cpp, строка 155 · function

```
void SetValueOnSelectedItems(const FString & ValueAsString,const TArray<TSharedPtr<ISceneOutlinerTreeItem>> & OtherSelectedItems,const FName & PropertyName,const TSharedPtr<ISceneOutlinerTreeItem> PinnedItem,const EPropertyValueSetFlags::Type InFlags)
```

AST · строки 155–262

```
160 Если (!ValueAsString.IsEmpty())
163   Объявляет — const bool bShouldTransact = !(InFlags & EPropertyValueSetFlags::NotTransactable) && !(InFlags & EPropertyValueSetFlags::InteractiveChange);
165   Если (bShouldTransact && GEditor->CanTransact() && !GEditor->IsTransactionActive())
167     Вызывает GEditor->BeginTransaction( NSLOCTEXT("ObjectMixerEditor","BulkOnPropertyChangedTransaction", "Object Mixer - Bulk Edit Selected Row Properties"))
171   Перебор — for (const TSharedPtr<ISceneOutlinerTreeItem>& SelectedRow : OtherSelectedItems)
173     Если (SelectedRow == PinnedItem)
175       Переходит к следующей итерации — continue;
179     Если (FObjectMixerUtils::AsFolderRow(SelectedRow))
181       Переходит к следующей итерации — continue;
184     Объявляет — UObject* ObjectToModify = FObjectMixerUtils::GetRowObject(SelectedRow, true);
186     Если (!IsValid(ObjectToModify))
188       Вызывает UE_LOGF(LogObjectMixerEditor, Warning, "%s: Row '%ls' has no valid associated object to modify.", __FUNCTION__, *SelectedRow->GetDisplayString())
189       Переходит к следующей итерации — continue;
193     Если (FObjectMixerEditorListRowData* RowData = FObjectMixerUtils::GetRowData(SelectedRow))
196       Если (const TWeakPtr<IPropertyHandle>* SelectedHandlePtr = RowData->PropertyNamesToHandles.Find(PropertyName))
198         Если (SelectedHandlePtr->IsValid())
200           Объявляет — bool bShouldProceed = true;
204           Если (bShouldTransact)
206             Объявляет — TArray<UObject*> OuterObjects;
207             Вызывает SelectedHandlePtr->Pin()->GetOuterObjects(OuterObjects)
208             Записывает в bShouldProceed значение OuterObjects.Contains(ObjectToModify)
211           Если (bShouldProceed)
213             Вызывает SelectedHandlePtr->Pin()->SetValueFromFormattedString(ValueAsString, InFlags)
214             Переходит к следующей итерации — continue;
221     Если (FProperty* PropertyToChange = FindFProperty<FProperty>(ObjectToModify->GetClass(), PropertyName))
223       Если (void* ValuePtr = PropertyToChange->ContainerPtrToValuePtr<void>(ObjectToModify))
225         Если (bShouldTransact)
227           Вызывает ObjectToModify->Modify()
231         Объявляет — EPropertyChangeType::Type ChangeType = InFlags == EPropertyValueSetFlags::InteractiveChange ? EPropertyChangeType::Interactive : EPropertyChangeType::ValueSet;
237         Вызывает PropertyToChange->ImportText_Direct(*ValueAsString, ValuePtr, ObjectToModify, PPF_None)
239         Объявляет — TArray<UObject*> ObjectsToModify = {ObjectToModify};
240         Объявляет — UObject* Outer = ObjectToModify->GetOuter();
241         Цикл с условием — while (Outer)
243           Вызывает ObjectsToModify.Add(Outer)
245           Записывает в Outer значение Outer->GetOuter()
248         Объявляет — FPropertyChangedEvent ChangeEvent( PropertyToChange, ChangeType, MakeArrayView(ObjectsToModify));
252         Вызывает ObjectToModify->PostEditChangeProperty(ChangeEvent)
257   Если (bShouldTransact)
259     Вызывает GEditor->EndTransaction()
```

<a id="sym-176566"></a>

## FObjectMixerEditorListRowData::PropagateChangesToSimilarSelectedRowProperties

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorListRowData.cpp, строка 264 · function

```
bool FObjectMixerEditorListRowData::PropagateChangesToSimilarSelectedRowProperties(const TSharedRef<ISceneOutlinerTreeItem> InRow,const FPropertyPropagationInfo PropertyPropagationInfo)
```

AST · строки 264–296

```
267 Если (PropertyPropagationInfo.PropertyName == NAME_None)
269   Возвращает true
272 Если (!GetIsSelected(InRow))
274   Возвращает true
277 Объявляет — FObjectMixerEditorListRowData* RowData = FObjectMixerUtils::GetRowData(InRow);
279 Объявляет — const TWeakPtr<IPropertyHandle>* HandlePtr = RowData->PropertyNamesToHandles.Find(PropertyPropagationInfo.PropertyName);
280 Если (HandlePtr && HandlePtr->IsValid())
282   Объявляет — const TArray<TSharedPtr<ISceneOutlinerTreeItem>> OtherSelectedItems = RowData->GetSelectedTreeViewItems();
283   Если (OtherSelectedItems.Num())
285     Объявляет — FString ValueAsString;
286     Вызывает (*HandlePtr).Pin()->GetValueAsFormattedString(ValueAsString)
288     Вызывает SetValueOnSelectedItems( ValueAsString, OtherSelectedItems, PropertyPropagationInfo.PropertyName, InRow, PropertyPropagationInfo.PropertyValueSetFlags)
292   Возвращает true
295 Возвращает false
```

<a id="sym-176567"></a>

## FObjectMixerEditorListRowData::GetVisibilityRules

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorListRowData.cpp, строка 298 · function

```
const FObjectMixerEditorListRowData::FTransientEditorVisibilityRules & FObjectMixerEditorListRowData::GetVisibilityRules() const
```

Границы Ctags · строки 298–301

```
300 Возвращает VisibilityRules
```

<a id="sym-176568"></a>

## FObjectMixerEditorListRowData::SetVisibilityRules

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerEditorListRowData.cpp, строка 303 · function

```
void FObjectMixerEditorListRowData::SetVisibilityRules(const FTransientEditorVisibilityRules & InVisibilityRules)
```

Выполняет присваивание VisibilityRules из InVisibilityRules. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 303–306

```
305 Записывает в VisibilityRules значение InVisibilityRules
```

<a id="sym-176569"></a>

## FObjectMixerUtils::AsFolderRow

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerUtils.cpp, строка 12 · function

```
FObjectMixerEditorListRowFolder * FObjectMixerUtils::AsFolderRow(TSharedPtr<ISceneOutlinerTreeItem> InTreeItem)
```

AST · строки 12–16

```
14 Вызывает check (InTreeItem)
15 Возвращает InTreeItem->CastTo<FObjectMixerEditorListRowFolder>()
```

<a id="sym-176570"></a>

## FObjectMixerUtils::AsActorRow

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerUtils.cpp, строка 18 · function

```
FObjectMixerEditorListRowActor * FObjectMixerUtils::AsActorRow(TSharedPtr<ISceneOutlinerTreeItem> InTreeItem)
```

AST · строки 18–22

```
20 Вызывает check (InTreeItem)
21 Возвращает InTreeItem->CastTo<FObjectMixerEditorListRowActor>()
```

<a id="sym-176571"></a>

## FObjectMixerUtils::AsComponentRow

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerUtils.cpp, строка 24 · function

```
FObjectMixerEditorListRowComponent * FObjectMixerUtils::AsComponentRow(TSharedPtr<ISceneOutlinerTreeItem> InTreeItem)
```

AST · строки 24–28

```
26 Вызывает check (InTreeItem)
27 Возвращает InTreeItem->CastTo<FObjectMixerEditorListRowComponent>()
```

<a id="sym-176572"></a>

## FObjectMixerUtils::AsObjectRow

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerUtils.cpp, строка 30 · function

```
FObjectMixerEditorListRowUObject * FObjectMixerUtils::AsObjectRow(TSharedPtr<ISceneOutlinerTreeItem> InTreeItem)
```

AST · строки 30–34

```
32 Вызывает check (InTreeItem)
33 Возвращает InTreeItem->CastTo<FObjectMixerEditorListRowUObject>()
```

<a id="sym-176573"></a>

## FObjectMixerUtils::GetRowData

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerUtils.cpp, строка 36 · function

```
FObjectMixerEditorListRowData * FObjectMixerUtils::GetRowData(TSharedPtr<ISceneOutlinerTreeItem> InTreeItem)
```

AST · строки 36–71

```
38 Если (FObjectMixerEditorListRowFolder* AsFolder = AsFolderRow(InTreeItem))
40   Если (AsFolder->RowData.IsValid())
42     Возвращает &AsFolder->RowData
46 Если (FObjectMixerEditorListRowActor* AsActor = AsActorRow(InTreeItem))
48   Если (AsActor->RowData.IsValid())
50     Возвращает &AsActor->RowData
54 Если (FObjectMixerEditorListRowComponent* AsComponent = AsComponentRow(InTreeItem))
56   Если (AsComponent->RowData.IsValid())
58     Возвращает &AsComponent->RowData
62 Если (FObjectMixerEditorListRowUObject* AsObject = AsObjectRow(InTreeItem))
64   Если (AsObject->RowData.IsValid())
66     Возвращает &AsObject->RowData
70 Возвращает nullptr
```

<a id="sym-176574"></a>

## FObjectMixerUtils::GetRowObject

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerUtils.cpp, строка 73 · function

```
UObject * FObjectMixerUtils::GetRowObject(TSharedPtr<ISceneOutlinerTreeItem> InTreeItem,const bool bGetHybridRowComponent)
```

AST · строки 73–106

```
75 Если (const FObjectMixerEditorListRowActor* ActorRow = AsActorRow(InTreeItem))
77   Если (bGetHybridRowComponent && ActorRow->RowData.GetIsHybridRow())
79     Возвращает ActorRow->RowData.GetHybridComponent()
82   Если (ActorRow->Actor.IsValid() && !ActorRow->Actor.IsStale())
84     Возвращает ActorRow->Actor.Get()
87   Возвращает ActorRow->OriginalObjectSoftPtr.Get()
90 Если (const FObjectMixerEditorListRowComponent* ComponentRow = AsComponentRow(InTreeItem))
92   Если (ComponentRow->Component.IsValid() && !ComponentRow->Component.IsStale())
94     Возвращает ComponentRow->Component.Get()
97   Возвращает ComponentRow->OriginalObjectSoftPtr.Get()
100 Если (const FObjectMixerEditorListRowUObject* ObjectRow = AsObjectRow(InTreeItem))
102   Возвращает ObjectRow->ObjectSoftPtr.Get()
105 Возвращает nullptr
```

<a id="sym-176575"></a>

## FObjectMixerUtils::GetSelfOrOuterAsActor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerUtils.cpp, строка 108 · function

```
AActor * FObjectMixerUtils::GetSelfOrOuterAsActor(TSharedPtr<ISceneOutlinerTreeItem> InTreeItem)
```

AST · строки 108–123

```
110 Если (UObject* Object = GetRowObject(InTreeItem))
112   Объявляет — AActor* Actor = Cast<AActor>(Object);
114   Если (!Actor)
116     Записывает в Actor значение Object->GetTypedOuter<AActor>()
119   Возвращает Actor
122 Возвращает nullptr
```

<a id="sym-176576"></a>

## FObjectMixerUtils::IsObjectRefInCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerUtils.cpp, строка 125 · function

```
bool FObjectMixerUtils::IsObjectRefInCollection(const FName & CollectionName,const UObject * Object,const TSharedPtr<FObjectMixerEditorList> ListModel)
```

AST · строки 125–138

```
127 Если (Object)
129   Если (CollectionName == UObjectMixerEditorSerializedData::AllCollectionName)
131     Возвращает true
134   Возвращает ListModel->IsObjectInCollection(CollectionName, Object)
137 Возвращает false
```

<a id="sym-176577"></a>

## FObjectMixerUtils::IsObjectRefInCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerUtils.cpp, строка 140 · function

```
bool FObjectMixerUtils::IsObjectRefInCollection(const FName & CollectionName,TSharedPtr<ISceneOutlinerTreeItem> InTreeItem)
```

AST · строки 140–154

```
142 Если (const UObject* Object = GetRowObject(InTreeItem))
144   Если (TSharedPtr<SObjectMixerEditorList> ListView = GetRowData(InTreeItem)->GetListView().Pin())
146     Если (const TSharedPtr<FObjectMixerEditorList> ListModel = ListView->GetListModelPtr().Pin())
148       Возвращает IsObjectRefInCollection(CollectionName, Object, ListModel)
153 Возвращает false
```

<a id="sym-176578"></a>

## FObjectMixerUtils::SetChildRowsSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/ObjectMixerUtils.cpp, строка 156 · function

```
void FObjectMixerUtils::SetChildRowsSelected(TSharedPtr<ISceneOutlinerTreeItem> InTreeItem,const bool bNewSelected,const bool bRecursive)
```

AST · строки 156–172

```
159 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& ChildRow : InTreeItem->GetChildren())
161   Если (const TSharedPtr<ISceneOutlinerTreeItem> PinnedChildRow = ChildRow.Pin())
164     Если (bRecursive)
166       Вызывает SetChildRowsSelected(PinnedChildRow, bNewSelected, bRecursive)
169     Вызывает GetRowData(PinnedChildRow)->SetIsSelected(PinnedChildRow.ToSharedRef(), bNewSelected)
```

<a id="sym-176579"></a>

## FObjectMixerEditorListRowActor::OnVisibilityChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowActor.cpp, строка 12 · function

```
void FObjectMixerEditorListRowActor::OnVisibilityChanged(const bool bNewVisibility)
```

AST · строки 12–20

```
14 Вызывает RowData.OnChangeVisibility(SharedThis(this), bNewVisibility)
16 Если (TSharedPtr<SObjectMixerEditorList> ListView = RowData.GetListView().Pin())
18   Вызывает ListView->EvaluateAndSetEditorVisibilityPerRow()
```

<a id="sym-176580"></a>

## FObjectMixerEditorListRowActor::GetID

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowActor.cpp, строка 22 · function

```
FSceneOutlinerTreeItemID FObjectMixerEditorListRowActor::GetID() const
```

AST · строки 22–31

```
24 Если (!OverrideParent.IsValid())
26   Возвращает FActorTreeItem::GetID()
30 Возвращает FSceneOutlinerTreeItemID(FGuid::Combine(GetGuid(), OverrideParent.Get()->GetActorGuid()))
```

<a id="sym-176581"></a>

## FObjectMixerEditorListRowContainer::FObjectMixerEditorListRowContainer

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowContainer.cpp, строка 14 · function

```
FObjectMixerEditorListRowContainer::FObjectMixerEditorListRowContainer(UObject * InPropertyOwner,FName InPropertyName,SSceneOutliner * InSceneOutliner)
```

AST · строки 14–24

```
15 Инициализирует — : ISceneOutlinerTreeItem(Type)
17 Записывает в PropertyOwner значение InPropertyOwner
19 Если (PropertyOwner.IsValid())
21   Записывает в Property значение PropertyOwner->GetClass()->FindPropertyByName(InPropertyName)
22   Записывает в UniqueId значение HashCombineFast(GetTypeHash(InPropertyOwner), GetTypeHash(InPropertyName))
```

<a id="sym-176582"></a>

## FObjectMixerEditorListRowContainer::GetDisplayString

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowContainer.cpp, строка 26 · function

```
FString FObjectMixerEditorListRowContainer::GetDisplayString() const
```

AST · строки 26–34

```
28 Если (!IsValid())
30   Возвращает TEXT("")
33 Возвращает Property->GetDisplayNameText().ToString()
```

<a id="sym-176583"></a>

## SContainerTreeLabel::SLATE_BEGIN_ARGS

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowContainer.cpp, строка 39 · function

```
SContainerTreeLabel::SLATE_BEGIN_ARGS(SContainerTreeLabel)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-176584"></a>

## SContainerTreeLabel::SLATE_END_ARGS

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowContainer.cpp, строка 40 · function

```
SContainerTreeLabel::SLATE_END_ARGS()
```

Границы Ctags · строки 40–88

```
44 Записывает в WeakSceneOutliner значение StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared())
46 Записывает в TreeItemPtr значение StaticCastSharedRef<FObjectMixerEditorListRowContainer>(ContainerItem.AsShared())
48 Объявляет — const bool bShouldUseMiddleEllipsis = GetDefault<UEditorStyleSettings>()->bEnableMiddleEllipsis;
50 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FSceneOutlinerDefaultTreeItemMetrics::IconPadding()) [ SNew(SBox) .WidthOverride(static_cast<float>(FSceneOutlinerDefaultTreeItemMetrics::IconSize())) .HeightOverride(static_cast<float>(FSceneOutlinerDefaultTreeItemMetrics::IconSize())) [ SNew(SImage) .Image(this, &SContainerTreeLabel::GetIcon) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SContainerTreeLabel::GetDisplayText) .ToolTipText(this, &SContainerTreeLabel::GetTooltipText) .HighlightText(SceneOutliner.GetFilterHighlightText()) .ColorAndOpacity(this, &SContainerTreeLabel::GetTextForegroundColor) .OverflowPolicy(bShouldUseMiddleEllipsis ? ETextOverflowPolicy::MiddleEllipsis : TOptional<ETextOverflowPolicy>()) ] ] ]
```

<a id="sym-176585"></a>

## SContainerTreeLabel::GetDisplayText

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowContainer.cpp, строка 91 · function

```
FText SContainerTreeLabel::GetDisplayText() const
```

AST · строки 91–99

```
93 Если (const TSharedPtr<FObjectMixerEditorListRowContainer> TreeItem = TreeItemPtr.Pin())
95   Возвращает FText::FromString(TreeItem->GetDisplayString())
98 Возвращает FText()
```

<a id="sym-176586"></a>

## SContainerTreeLabel::GetTooltipText

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowContainer.cpp, строка 101 · function

```
FText SContainerTreeLabel::GetTooltipText() const
```

AST · строки 101–109

```
103 Если (const TSharedPtr<FObjectMixerEditorListRowContainer> TreeItem = TreeItemPtr.Pin())
105   Возвращает FText::FromString(TreeItem->GetDisplayString())
108 Возвращает FText()
```

<a id="sym-176587"></a>

## SContainerTreeLabel::GetIcon

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowContainer.cpp, строка 111 · function

```
const FSlateBrush * SContainerTreeLabel::GetIcon() const
```

AST · строки 111–120

```
113 Объявляет — const FSlateBrush* DefaultIcon = nullptr;
114 Если (const TSharedPtr<FObjectMixerEditorListRowContainer> TreeItem = TreeItemPtr.Pin())
116   Возвращает TreeItem->PropertyIconOverride.Get(DefaultIcon)
119 Возвращает DefaultIcon
```

<a id="sym-176588"></a>

## SContainerTreeLabel::GetTextForegroundColor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowContainer.cpp, строка 122 · function

```
FSlateColor SContainerTreeLabel::GetTextForegroundColor() const
```

AST · строки 122–131

```
124 Объявляет — auto TreeItem = TreeItemPtr.Pin();
125 Если (auto BaseColor = FSceneOutlinerCommonLabelData::GetForegroundColor(*TreeItem))
127   Возвращает BaseColor.GetValue()
130 Возвращает FSlateColor::UseForeground()
```

<a id="sym-176589"></a>

## FObjectMixerEditorListRowContainer::GenerateLabelWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowContainer.cpp, строка 137 · function

```
TSharedRef<SWidget> FObjectMixerEditorListRowContainer::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

Возвращает результат SNew с аргументами SContainerTreeLabel, *this, Outliner, InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает SNew(SContainerTreeLabel, *this, Outliner, InRow)
```

<a id="sym-176590"></a>

## FObjectMixerEditorListRowFolder::OnVisibilityChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowFolder.cpp, строка 9 · function

```
void FObjectMixerEditorListRowFolder::OnVisibilityChanged(const bool bNewVisibility)
```

AST · строки 9–17

```
11 Вызывает RowData.OnChangeVisibility(SharedThis(this), bNewVisibility)
13 Если (TSharedPtr<SObjectMixerEditorList> ListView = RowData.GetListView().Pin())
15   Вызывает ListView->EvaluateAndSetEditorVisibilityPerRow()
```

<a id="sym-176591"></a>

## FObjectMixerEditorListRowUObject::GetDisplayString

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowUObject.cpp, строка 12 · function

```
FString FObjectMixerEditorListRowUObject::GetDisplayString() const
```

AST · строки 12–20

```
14 Если (!RowData.GetDisplayNameOverride().IsEmptyOrWhitespace())
16   Возвращает RowData.GetDisplayNameOverride().ToString()
19 Возвращает IsValid() && ObjectSoftPtr.IsValid() ? ObjectSoftPtr.Get()->GetName() : FString()
```

<a id="sym-176592"></a>

## SObjectTreeLabel::SLATE_BEGIN_ARGS

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowUObject.cpp, строка 25 · function

```
SObjectTreeLabel::SLATE_BEGIN_ARGS(SObjectTreeLabel)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-176593"></a>

## SObjectTreeLabel::SLATE_END_ARGS

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowUObject.cpp, строка 26 · function

```
SObjectTreeLabel::SLATE_END_ARGS()
```

Границы Ctags · строки 26–76

```
30 Записывает в WeakSceneOutliner значение StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared())
32 Записывает в TreeItemPtr значение StaticCastSharedRef<FObjectMixerEditorListRowUObject>(ObjectItem.AsShared())
33 Записывает в ObjectPtr значение ObjectItem.ObjectSoftPtr.Get()
35 Объявляет — const bool bShouldUseMiddleEllipsis = GetDefault<UEditorStyleSettings>()->bEnableMiddleEllipsis;
37 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FSceneOutlinerDefaultTreeItemMetrics::IconPadding()) [ SNew(SBox) .WidthOverride(static_cast<float>(FSceneOutlinerDefaultTreeItemMetrics::IconSize())) .HeightOverride(static_cast<float>(FSceneOutlinerDefaultTreeItemMetrics::IconSize())) [ SNew(SImage) .Image(this, &SObjectTreeLabel::GetIcon) .ToolTipText(this, &SObjectTreeLabel::GetIconTooltip) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SObjectTreeLabel::GetDisplayText) .ToolTipText(this, &SObjectTreeLabel::GetTooltipText) .HighlightText(SceneOutliner.GetFilterHighlightText()) .ColorAndOpacity(this, &SObjectTreeLabel::GetTextForegroundColor) .OverflowPolicy(bShouldUseMiddleEllipsis ? ETextOverflowPolicy::MiddleEllipsis : TOptional<ETextOverflowPolicy>()) ] ] ]
```

<a id="sym-176594"></a>

## SObjectTreeLabel::GetDisplayText

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowUObject.cpp, строка 79 · function

```
FText SObjectTreeLabel::GetDisplayText() const
```

AST · строки 79–87

```
81 Если (const FSceneOutlinerTreeItemPtr TreeItem = TreeItemPtr.Pin())
83   Возвращает FText::FromString(TreeItem->GetDisplayString())
86 Возвращает FText()
```

<a id="sym-176595"></a>

## SObjectTreeLabel::GetTooltipText

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowUObject.cpp, строка 89 · function

```
FText SObjectTreeLabel::GetTooltipText() const
```

AST · строки 89–97

```
91 Если (const FSceneOutlinerTreeItemPtr TreeItem = TreeItemPtr.Pin())
93   Возвращает FText::FromString(TreeItem->GetDisplayString())
96 Возвращает FText()
```

<a id="sym-176596"></a>

## SObjectTreeLabel::GetIcon

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowUObject.cpp, строка 99 · function

```
const FSlateBrush * SObjectTreeLabel::GetIcon() const
```

AST · строки 99–127

```
101 Если (const UObject* Object = ObjectPtr.Get())
103   Если (WeakSceneOutliner.IsValid())
105     Объявляет — const FSlateBrush* CachedBrush = WeakSceneOutliner.Pin()->GetCachedIconForClass(Object->GetClass()->GetFName());
106     Если (CachedBrush != nullptr)
108       Возвращает CachedBrush
110     Иначе
113       Объявляет — const FSlateBrush* FoundSlateBrush = FSlateIconFinder::FindIconForClass(Object->GetClass()).GetIcon();
114       Вызывает WeakSceneOutliner.Pin()->CacheIconForClass(Object->GetClass()->GetFName(), FoundSlateBrush)
115       Возвращает FoundSlateBrush
118   Иначе
120     Возвращает nullptr
123 Иначе
125   Возвращает FSlateIconFinder::FindIconForClass(UObject::StaticClass()).GetOptionalIcon()
```

<a id="sym-176597"></a>

## SObjectTreeLabel::GetIconTooltip

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowUObject.cpp, строка 129 · function

```
FText SObjectTreeLabel::GetIconTooltip() const
```

AST · строки 129–144

```
131 Объявляет — auto TreeItem = TreeItemPtr.Pin();
132 Если (!TreeItem.IsValid())
134   Возвращает FText()
137 Объявляет — FText ToolTipText;
138 Если (UObject* Object = ObjectPtr.Get())
140   Записывает в ToolTipText значение FText::FromString(Object->GetClass()->GetName())
143 Возвращает ToolTipText
```

<a id="sym-176598"></a>

## SObjectTreeLabel::GetTextForegroundColor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowUObject.cpp, строка 146 · function

```
FSlateColor SObjectTreeLabel::GetTextForegroundColor() const
```

AST · строки 146–155

```
148 Объявляет — auto TreeItem = TreeItemPtr.Pin();
149 Если (auto BaseColor = FSceneOutlinerCommonLabelData::GetForegroundColor(*TreeItem))
151   Возвращает BaseColor.GetValue()
154 Возвращает FSlateColor::UseForeground()
```

<a id="sym-176599"></a>

## FObjectMixerEditorListRowUObject::GenerateLabelWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/RowTypes/ObjectMixerEditorListRowUObject.cpp, строка 162 · function

```
TSharedRef<SWidget> FObjectMixerEditorListRowUObject::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

Возвращает результат SNew с аргументами SObjectTreeLabel, *this, Outliner, InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает SNew(SObjectTreeLabel, *this, Outliner, InRow)
```

<a id="sym-176600"></a>

## CloseAllMenus

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 52 · function

```
void CloseAllMenus()
```

AST · строки 52–55

```
54 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-176601"></a>

## SObjectMixerEditorList::Construct

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 57 · function

```
void SObjectMixerEditorList::Construct(const FArguments & InArgs,TSharedRef<FObjectMixerEditorList> ListModel)
```

AST · строки 57–98

```
59 Записывает в ListModelPtr значение ListModel
61 Объявляет — FSceneOutlinerInitializationOptions InitOptions;
62 Записывает в InitOptions.bShowSearchBox значение true
63 Записывает в InitOptions.bFocusSearchBoxWhenOpened значение true
64 Записывает в InitOptions.bShowCreateNewFolder значение true
65 Записывает в InitOptions.bShowParentTree значение true
66 Записывает в InitOptions.bShowTransient значение ListModel->ShouldShowTransientObjects()
67 Записывает в InitOptions.OutlinerIdentifier значение ListModel->GetModuleName()
70 Записывает в InitOptions.ModeFactory значение FCreateSceneOutlinerMode::CreateLambda([this](SSceneOutliner* InOutliner) { return new FObjectMixerOutlinerMode( FObjectMixerOutlinerModeParams( InOutliner, nullptr, false, false, true, true ), ListModelPtr.Pin().ToSharedRef() ); })
82 Записывает в InitOptions.bShowHeaderRow значение true
83 Записывает в InitOptions.bCanSelectGeneratedColumns значение false
85 Вызывает SetupColumns(InitOptions)
86 Вызывает SSceneOutliner::Construct(InArgs, InitOptions)
88 Вызывает InsertCollectionSelector()
90 Если (UObjectMixerEditorSerializedData* SerializedData = GetMutableDefault<UObjectMixerEditorSerializedData>())
92   Вызывает SerializedData->OnObjectMixerCollectionMapChanged.AddSP(this, &SObjectMixerEditorList::RebuildCollectionSelector)
95 Вызывает RebuildCollectionSelector()
97 Вызывает SetSingleCollectionSelection()
```

<a id="sym-176602"></a>

## SObjectMixerEditorList::Construct::__anon459fe2620102

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 71 · function

```
SObjectMixerEditorList::Construct::__anon459fe2620102(SSceneOutliner* InOutliner)
```

Лямбда AST · строки 71–79

```
70 Захват лямбды — [this]
72 Возвращает new FObjectMixerOutlinerMode( FObjectMixerOutlinerModeParams( InOutliner, nullptr, false, false, true, true ), ListModelPtr.Pin().ToSharedRef() )
```

<a id="sym-176603"></a>

## SObjectMixerEditorList::~SObjectMixerEditorList

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 100 · function

```
SObjectMixerEditorList::~SObjectMixerEditorList()
```

Передаёт управление HeaderRowContextMenuWidget.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает HeaderRowContextMenuWidget.Reset()
```

<a id="sym-176604"></a>

## SObjectMixerEditorList::OnKeyDown

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 105 · function

```
FReply SObjectMixerEditorList::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 105–118

```
109 Если (FSlateApplication::Get().IsNormalExecution())
111   Если (GetListModelPtr().Pin()->ObjectMixerElementEditCommands->ProcessCommandBindings(InKeyEvent))
113     Возвращает FReply::Handled()
117 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-176605"></a>

## SObjectMixerEditorList::CanCreateFolder

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 120 · function

```
bool SObjectMixerEditorList::CanCreateFolder() const
```

AST · строки 120–123

```
122 Возвращает GetSelectedTreeViewItemCount() > 0
```

<a id="sym-176606"></a>

## SObjectMixerEditorList::OnGenerateAddObjectButtonMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 125 · function

```
TSharedRef<SWidget> SObjectMixerEditorList::OnGenerateAddObjectButtonMenu() const
```

AST · строки 125–164

```
127 Объявляет — TSet<UClass*> ClassesToPlace;
128 Перебор — for (const TObjectPtr<UObjectMixerObjectFilter>& Instance : ListModelPtr.Pin()->GetObjectFilterInstances())
130   Объявляет — const TSet<TSubclassOf<AActor>> SubclassesOfActor = Instance->GetObjectClassesToPlace();
131   Если (SubclassesOfActor.Num() > 0)
133     Вызывает ClassesToPlace.Append( Instance->GetParentAndChildClassesFromSpecifiedClasses( SubclassesOfActor, Instance->GetObjectMixerPlacementClassInclusionOptions() ) )
142 Если (ClassesToPlace.Num() > 0)
144   Объявляет — FMenuBuilder AddObjectButtonMenuBuilder = FMenuBuilder(true, nullptr);
146   Перебор — for (UClass* Class : ClassesToPlace)
148     Объявляет — TSharedPtr<FPlaceableItem> Item = MakeShared<FPlaceableItem>(GEditor->FindActorFactoryForActorClass(Class), FAssetData(Class));
149     Вызывает AddObjectButtonMenuBuilder.AddWidget(SNew(SObjectMixerPlacementAssetMenuEntry, Item), FText::GetEmpty())
152   Возвращает AddObjectButtonMenuBuilder.MakeWidget()
155 Возвращает SNew(SBox) .Padding(5) [ SNew(STextBlock) .Text(LOCTEXT("NoPlaceableActorsDefinedWarning", "Please define some placeable actors in the\nfilter class by overriding ForceGetObjectClassesToPlace.")) .Font(FAppStyle::Get().GetFontStyle("NormalFontItalic")) ]
```

<a id="sym-176607"></a>

## SObjectMixerEditorList::SetSingleCollectionSelection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 166 · function

```
void SObjectMixerEditorList::SetSingleCollectionSelection(const FName & CollectionToEnableName)
```

AST · строки 166–170

```
169 Вызывает GetListModelPtr().Pin()->SetSelectedCollections({CollectionToEnableName})
```

<a id="sym-176608"></a>

## SObjectMixerEditorList::GetTreeViewMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 173 · function

```
EObjectMixerTreeViewMode SObjectMixerEditorList::GetTreeViewMode()
```

AST · строки 173–176

```
175 Возвращает ListModelPtr.Pin()->GetTreeViewMode()
```

<a id="sym-176609"></a>

## SObjectMixerEditorList::SetTreeViewMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 178 · function

```
void SObjectMixerEditorList::SetTreeViewMode(EObjectMixerTreeViewMode InViewMode)
```

AST · строки 178–181

```
180 Вызывает ListModelPtr.Pin()->SetTreeViewMode(InViewMode)
```

<a id="sym-176610"></a>

## SObjectMixerEditorList::GetSelectedCollections

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 183 · function

```
const TSet<FName> & SObjectMixerEditorList::GetSelectedCollections()
```

Границы Ctags · строки 183–186

```
185 Возвращает GetListModelPtr().Pin()->GetSelectedCollections()
```

<a id="sym-176611"></a>

## SObjectMixerEditorList::IsCollectionSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 188 · function

```
bool SObjectMixerEditorList::IsCollectionSelected(const FName & CollectionName)
```

AST · строки 188–191

```
190 Возвращает GetListModelPtr().Pin()->IsCollectionSelected(CollectionName)
```

<a id="sym-176612"></a>

## SObjectMixerEditorList::RebuildCollectionSelector

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 193 · function

```
void SObjectMixerEditorList::RebuildCollectionSelector()
```

AST · строки 193–225

```
197 Вызывает CollectionSelectorBox->ClearChildren()
198 Вызывает CollectionSelectorBox->SetVisibility(EVisibility::Collapsed)
200 Объявляет — auto CreateCollectionFilterAndAddToCollectionSelector = [this](const FName& InCollectionName) { CollectionSelectorBox->AddSlot() [ SNew(SCollectionSelectionButton, SharedThis(this), InCollectionName) ]; };
209 Объявляет — TArray<FName> AllCollectionNames = ListModelPtr.Pin()->GetAllCollectionNames();
213 Если (AllCollectionNames.Num())
215   Вызывает CreateCollectionFilterAndAddToCollectionSelector(UObjectMixerEditorSerializedData::AllCollectionName)
218 Перебор — for (const FName& CollectionName : AllCollectionNames)
221   Вызывает CreateCollectionFilterAndAddToCollectionSelector(CollectionName)
224 Вызывает CollectionSelectorBox->SetVisibility(EVisibility::Visible)
```

<a id="sym-176613"></a>

## SObjectMixerEditorList::RebuildCollectionSelector::__anon459fe2620202

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 202 · function

```
SObjectMixerEditorList::RebuildCollectionSelector::__anon459fe2620202(const FName& InCollectionName)
```

Лямбда AST · строки 202–207

```
201 Захват лямбды — [this]
203 Операция — CollectionSelectorBox->AddSlot() [ SNew(SCollectionSelectionButton, SharedThis(this), InCollectionName) ]
```

<a id="sym-176614"></a>

## SObjectMixerEditorList::RequestRemoveCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 227 · function

```
bool SObjectMixerEditorList::RequestRemoveCollection(const FName & CollectionName)
```

AST · строки 227–239

```
229 Если (ListModelPtr.Pin()->RequestRemoveCollection(CollectionName))
231   Вызывает OnCollectionCheckedStateChanged(true, UObjectMixerEditorSerializedData::AllCollectionName)
233   Вызывает RebuildCollectionSelector()
235   Возвращает true
238 Возвращает false
```

<a id="sym-176615"></a>

## SObjectMixerEditorList::RequestDuplicateCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 241 · function

```
bool SObjectMixerEditorList::RequestDuplicateCollection(const FName & CollectionToDuplicateName,FName & DesiredDuplicateName) const
```

AST · строки 241–244

```
243 Возвращает ListModelPtr.Pin()->RequestDuplicateCollection(CollectionToDuplicateName, DesiredDuplicateName)
```

<a id="sym-176616"></a>

## SObjectMixerEditorList::RequestRenameCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 246 · function

```
bool SObjectMixerEditorList::RequestRenameCollection(const FName & CollectionNameToRename,const FName & NewCollectionName)
```

AST · строки 246–251

```
250 Возвращает ListModelPtr.Pin()->RequestRenameCollection(CollectionNameToRename, NewCollectionName)
```

<a id="sym-176617"></a>

## SObjectMixerEditorList::DoesCollectionExist

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 253 · function

```
bool SObjectMixerEditorList::DoesCollectionExist(const FName & CollectionName) const
```

AST · строки 253–256

```
255 Возвращает ListModelPtr.Pin()->DoesCollectionExist(CollectionName)
```

<a id="sym-176618"></a>

## SObjectMixerEditorList::OnCollectionCheckedStateChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 258 · function

```
void SObjectMixerEditorList::OnCollectionCheckedStateChanged(bool bShouldBeChecked,FName CollectionName)
```

AST · строки 258–293

```
260 Вызывает GetListModelPtr().Pin()->OnPreFilterChangeDelegate.Broadcast()
262 Объявляет — const bool bIsAllCollection = CollectionName.IsEqual(UObjectMixerEditorSerializedData::AllCollectionName);
264 Если (FSlateApplication::Get().GetModifierKeys().IsControlDown())
266   Если (bIsAllCollection)
269     Завершает вызов без значения
272   Вызывает GetListModelPtr().Pin()->SetCollectionSelected(CollectionName, bShouldBeChecked)
274   Если (!bShouldBeChecked && GetSelectedCollections().Num() == 0)
277     Вызывает SetSingleCollectionSelection()
280 Иначе
282   Если (!bShouldBeChecked && bIsAllCollection)
285     Вызывает SetSingleCollectionSelection()
289   Вызывает SetSingleCollectionSelection(CollectionName)
292 Вызывает GetListModelPtr().Pin()->OnPostFilterChangeDelegate.Broadcast()
```

<a id="sym-176619"></a>

## SObjectMixerEditorList::GetCollectionCheckedState

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 295 · function

```
ECheckBoxState SObjectMixerEditorList::GetCollectionCheckedState(FName CollectionName) const
```

AST · строки 295–298

```
297 Возвращает GetListModelPtr().Pin()->IsCollectionSelected(CollectionName) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-176620"></a>

## SObjectMixerEditorList::GetCastedMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 300 · function

```
FObjectMixerOutlinerMode * SObjectMixerEditorList::GetCastedMode() const
```

AST · строки 300–303

```
302 Возвращает StaticCast<FObjectMixerOutlinerMode*>(Mode)
```

<a id="sym-176621"></a>

## SObjectMixerEditorList::GetWorld

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 305 · function

```
UWorld * SObjectMixerEditorList::GetWorld() const
```

AST · строки 305–316

```
307 Если (FObjectMixerOutlinerMode* CastedMode = GetCastedMode())
309   Если (UWorld* UserChosenWorld = CastedMode->GetRepresentingWorld())
311     Возвращает UserChosenWorld
315 Возвращает FObjectMixerEditorModule::Get().GetWorld()
```

<a id="sym-176622"></a>

## SObjectMixerEditorList::RebuildList

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 318 · function

```
void SObjectMixerEditorList::RebuildList()
```

AST · строки 318–324

```
320 Записывает в bIsRebuildRequested значение false
322 Вызывает Mode->Rebuild()
323 Вызывает RebuildCollectionSelector()
```

<a id="sym-176623"></a>

## SObjectMixerEditorList::RefreshList

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 326 · function

```
void SObjectMixerEditorList::RefreshList()
```

AST · строки 326–329

```
328 Вызывает GetTreeView()->RequestListRefresh()
```

<a id="sym-176624"></a>

## SObjectMixerEditorList::RequestRebuildList

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 331 · function

```
void SObjectMixerEditorList::RequestRebuildList(const FString & InItemToScrollTo)
```

Выполняет присваивание bIsRebuildRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 331–334

```
333 Записывает в bIsRebuildRequested значение true
```

<a id="sym-176625"></a>

## SObjectMixerEditorList::InsertCollectionSelector

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 336 · function

```
void SObjectMixerEditorList::InsertCollectionSelector()
```

AST · строки 336–365

```
338 Если (const TSharedPtr<SHorizontalBox> PinnedToolbar = ToolbarPtr.Pin())
340   Если (TSharedPtr<SVerticalBox> VerticalBoxParent = StaticCastSharedPtr<SVerticalBox>(PinnedToolbar->GetParentWidget()))
342     Объявляет — int32 InsertAt = 2;
344     Цикл — for (int32 SlotItr = 0; SlotItr < VerticalBoxParent->NumSlots(); SlotItr++)
346       Если (VerticalBoxParent->IsValidSlotIndex(SlotItr))
348         Если (VerticalBoxParent->GetSlot(SlotItr).GetWidget() == PinnedToolbar)
350           Записывает в InsertAt значение SlotItr + 1
355     Операция — VerticalBoxParent->InsertSlot(InsertAt) .Padding(8, 2, 8, 7) .AutoHeight() [ SAssignNew(CollectionSelectorBox, SWrapBox) .UseAllottedSize(true) .InnerSlotPadding(FVector2D(4,4)) ]
```

<a id="sym-176626"></a>

## SObjectMixerEditorList::OnRenameCommand

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 367 · function

```
void SObjectMixerEditorList::OnRenameCommand()
```

AST · строки 367–370

```
368 Пустое тело функции.
```

<a id="sym-176627"></a>

## SObjectMixerEditorList::AddToPendingPropertyPropagations

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 372 · function

```
void SObjectMixerEditorList::AddToPendingPropertyPropagations(const FObjectMixerEditorListRowData::FPropertyPropagationInfo & InPropagationInfo)
```

Передаёт управление PendingPropertyPropagations.Add с аргументами InPropagationInfo. Сам вызов записан как отдельная инструкция.

AST · строки 372–376

```
375 Вызывает PendingPropertyPropagations.Add(InPropagationInfo)
```

<a id="sym-176628"></a>

## SObjectMixerEditorList::GetSelectedTreeViewItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 378 · function

```
TArray<TSharedPtr<ISceneOutlinerTreeItem>> SObjectMixerEditorList::GetSelectedTreeViewItems() const
```

AST · строки 378–386

```
380 Если (const TSharedPtr<SSceneOutlinerTreeView> Tree = GetTreeView())
382   Возвращает Tree->GetSelectedItems()
385 Возвращает {}
```

<a id="sym-176629"></a>

## SObjectMixerEditorList::GetSelectedTreeViewItemCount

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 388 · function

```
int32 SObjectMixerEditorList::GetSelectedTreeViewItemCount() const
```

AST · строки 388–396

```
390 Если (const TSharedPtr<SSceneOutlinerTreeView> Tree = GetTreeView())
392   Возвращает Tree->GetSelectedItems().Num()
395 Возвращает INDEX_NONE
```

<a id="sym-176630"></a>

## SObjectMixerEditorList::SetTreeViewItemSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 398 · function

```
void SObjectMixerEditorList::SetTreeViewItemSelected(TSharedRef<ISceneOutlinerTreeItem> Item,const bool bNewSelected)
```

AST · строки 398–404

```
400 Если (const TSharedPtr<SSceneOutlinerTreeView> Tree = GetTreeView())
402   Вызывает Tree->SetItemSelection(Item, bNewSelected)
```

<a id="sym-176631"></a>

## SObjectMixerEditorList::IsTreeViewItemSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 406 · function

```
bool SObjectMixerEditorList::IsTreeViewItemSelected(TSharedPtr<ISceneOutlinerTreeItem> Item)
```

AST · строки 406–414

```
408 Если (const TSharedPtr<SSceneOutlinerTreeView> Tree = GetTreeView())
410   Возвращает Tree->IsItemSelected(Item)
413 Возвращает false
```

<a id="sym-176632"></a>

## SObjectMixerEditorList::GetSoloRows

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 416 · function

```
TSet<TSharedPtr<ISceneOutlinerTreeItem>> SObjectMixerEditorList::GetSoloRows() const
```

AST · строки 416–447

```
418 Объявляет — TSet<TSharedPtr<ISceneOutlinerTreeItem>> SoloRows;
420 Операция — using LambdaType = void(*)(const TSharedPtr<ISceneOutlinerTreeItem>&, TSet<TSharedPtr<ISceneOutlinerTreeItem>>&);
421 Объявляет — static LambdaType GetSoloRowsRecursively = [](const TSharedPtr<ISceneOutlinerTreeItem>& InRow, TSet<TSharedPtr<ISceneOutlinerTreeItem>>& SoloRows) { if (FObjectMixerEditorListRowData* RowData = FObjectMixerUtils::GetRowData(InRow)) { if (RowData->GetRowSoloState()) { SoloRows.Add(InRow); } } for (const TWeakPtr<ISceneOutlinerTreeItem>& Child : InRow->GetChildren()) { if (Child.IsValid()) { GetSoloRowsRecursively(Child.Pin(), SoloRows); } } };
441 Перебор — for (const TSharedPtr<ISceneOutlinerTreeItem>& RootRow : GetTreeRootItems())
443   Вызывает GetSoloRowsRecursively(RootRow, SoloRows)
446 Возвращает SoloRows
```

<a id="sym-176633"></a>

## SObjectMixerEditorList::GetSoloRows::__anon459fe2620302

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 423 · function

```
SObjectMixerEditorList::GetSoloRows::__anon459fe2620302(const TSharedPtr<ISceneOutlinerTreeItem>& InRow, TSet<TSharedPtr<ISceneOutlinerTreeItem>>& SoloRows)
```

Лямбда AST · строки 423–439

```
422 Захват лямбды — []
424 Если (FObjectMixerEditorListRowData* RowData = FObjectMixerUtils::GetRowData(InRow))
426   Если (RowData->GetRowSoloState())
428     Вызывает SoloRows.Add(InRow)
432 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Child : InRow->GetChildren())
434   Если (Child.IsValid())
436     Вызывает GetSoloRowsRecursively(Child.Pin(), SoloRows)
```

<a id="sym-176634"></a>

## SObjectMixerEditorList::GetTreeRootItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 449 · function

```
TSet<TSharedPtr<ISceneOutlinerTreeItem>> SObjectMixerEditorList::GetTreeRootItems() const
```

AST · строки 449–457

```
451 Если (GetTree().GetRootItems().Num())
453   Возвращает {GetTree().GetRootItems()[0]}
456 Возвращает {}
```

<a id="sym-176635"></a>

## SObjectMixerEditorList::GetWeakTreeRootItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 459 · function

```
TSet<TWeakPtr<ISceneOutlinerTreeItem>> SObjectMixerEditorList::GetWeakTreeRootItems() const
```

AST · строки 459–467

```
461 Если (GetTree().GetRootItems().Num())
463   Возвращает {GetTree().GetRootItems()[0]}
466 Возвращает {}
```

<a id="sym-176636"></a>

## SObjectMixerEditorList::ClearSoloRows

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 469 · function

```
void SObjectMixerEditorList::ClearSoloRows()
```

AST · строки 469–492

```
471 Операция — using LambdaType = void(*)(const TSharedPtr<ISceneOutlinerTreeItem>&);
472 Объявляет — static LambdaType ClearSoloRowsRecursively = [](const TSharedPtr<ISceneOutlinerTreeItem>& InRow) { if (FObjectMixerEditorListRowData* RowData = FObjectMixerUtils::GetRowData(InRow)) { RowData->SetRowSoloState(false); } for (const TWeakPtr<ISceneOutlinerTreeItem>& Child : InRow->GetChildren()) { if (Child.IsValid()) { ClearSoloRowsRecursively(Child.Pin()); } } };
488 Перебор — for (const TSharedPtr<ISceneOutlinerTreeItem>& RootItem : GetTreeRootItems())
490   Вызывает ClearSoloRowsRecursively(RootItem)
```

<a id="sym-176637"></a>

## SObjectMixerEditorList::ClearSoloRows::__anon459fe2620402

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 473 · function

```
SObjectMixerEditorList::ClearSoloRows::__anon459fe2620402(const TSharedPtr<ISceneOutlinerTreeItem>& InRow)
```

Лямбда AST · строки 473–486

```
472 Захват лямбды — []
474 Если (FObjectMixerEditorListRowData* RowData = FObjectMixerUtils::GetRowData(InRow))
476   Вызывает RowData->SetRowSoloState(false)
479 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Child : InRow->GetChildren())
481   Если (Child.IsValid())
483     Вызывает ClearSoloRowsRecursively(Child.Pin())
```

<a id="sym-176638"></a>

## SObjectMixerEditorList::IsListInSoloState

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 494 · function

```
bool SObjectMixerEditorList::IsListInSoloState() const
```

AST · строки 494–530

```
496 Операция — using LambdaType = bool(*)(const TSharedPtr<ISceneOutlinerTreeItem>&);
497 Объявляет — static LambdaType GetSoloRowsRecursively = [](const TSharedPtr<ISceneOutlinerTreeItem>& InRow) { if (FObjectMixerEditorListRowData* RowData = FObjectMixerUtils::GetRowData(InRow)) { if (RowData->GetRowSoloState()) { return true; } } for (const TWeakPtr<ISceneOutlinerTreeItem>& Child : InRow->GetChildren()) { if (Child.IsValid()) { if (GetSoloRowsRecursively(Child.Pin())) { return true; } } } return false; };
521 Перебор — for (const TSharedPtr<ISceneOutlinerTreeItem>& RootItem : GetTreeRootItems())
523   Если (GetSoloRowsRecursively(RootItem))
525     Возвращает true
529 Возвращает false
```

<a id="sym-176639"></a>

## SObjectMixerEditorList::IsListInSoloState::__anon459fe2620502

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 498 · function

```
SObjectMixerEditorList::IsListInSoloState::__anon459fe2620502(const TSharedPtr<ISceneOutlinerTreeItem>& InRow)
```

Лямбда AST · строки 498–519

```
497 Захват лямбды — []
499 Если (FObjectMixerEditorListRowData* RowData = FObjectMixerUtils::GetRowData(InRow))
501   Если (RowData->GetRowSoloState())
503     Возвращает true
507 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Child : InRow->GetChildren())
509   Если (Child.IsValid())
511     Если (GetSoloRowsRecursively(Child.Pin()))
513       Возвращает true
518 Возвращает false
```

<a id="sym-176640"></a>

## SObjectMixerEditorList::EvaluateAndSetEditorVisibilityPerRow

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 532 · function

```
void SObjectMixerEditorList::EvaluateAndSetEditorVisibilityPerRow()
```

AST · строки 532–573

```
534 Операция — using LambdaType = void(*)(const TSharedPtr<ISceneOutlinerTreeItem>&, const bool);
535 Объявляет — static LambdaType EvaluateEditorVisibilityRecursively = [](const TSharedPtr<ISceneOutlinerTreeItem>& InRow, const bool bIsListInSoloState) { if (const FObjectMixerEditorListRowActor* ActorRow = FObjectMixerUtils::AsActorRow(InRow)) { bool bShouldBeHidden = ActorRow->RowData.IsUserSetHiddenInEditor(); if (bIsListInSoloState) { bShouldBeHidden = !ActorRow->RowData.GetRowSoloState(); } // Only create a transaction in the case of a change if (bShouldBeHidden != ActorRow->Actor->IsTemporarilyHiddenInEditor()) { // Save the actor to the transaction buffer to support undo/redo, but do // not call Modify, as we do not want to dirty the actor's package and
				// we're only editing temporary, transient values SaveToTransactionBuffer(ActorRow->Actor.Get(), false); ActorRow->Actor->SetIsTemporarilyHiddenInEditor(bShouldBeHidden); } } for (const TWeakPtr<ISceneOutlinerTreeItem>& Child : InRow->GetChildren()) { if (Child.IsValid()) { EvaluateEditorVisibilityRecursively(Child.Pin(), bIsListInSoloState); } } };
567 Объявляет — const bool bIsListInSoloState = IsListInSoloState();
569 Перебор — for (const TSharedPtr<ISceneOutlinerTreeItem>& RootItem : GetTreeRootItems())
571   Вызывает EvaluateEditorVisibilityRecursively(RootItem, bIsListInSoloState)
```

<a id="sym-176641"></a>

## SObjectMixerEditorList::EvaluateAndSetEditorVisibilityPerRow::__anon459fe2620602

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 537 · function

```
SObjectMixerEditorList::EvaluateAndSetEditorVisibilityPerRow::__anon459fe2620602(const TSharedPtr<ISceneOutlinerTreeItem>& InRow, const bool bIsListInSoloState)
```

Лямбда AST · строки 537–565

```
536 Захват лямбды — []
538 Если (const FObjectMixerEditorListRowActor* ActorRow = FObjectMixerUtils::AsActorRow(InRow))
540   Объявляет — bool bShouldBeHidden = ActorRow->RowData.IsUserSetHiddenInEditor();
542   Если (bIsListInSoloState)
544     Записывает в bShouldBeHidden значение !ActorRow->RowData.GetRowSoloState()
548   Если (bShouldBeHidden != ActorRow->Actor->IsTemporarilyHiddenInEditor())
553     Вызывает SaveToTransactionBuffer(ActorRow->Actor.Get(), false)
554     Вызывает ActorRow->Actor->SetIsTemporarilyHiddenInEditor(bShouldBeHidden)
558 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Child : InRow->GetChildren())
560   Если (Child.IsValid())
562     Вызывает EvaluateEditorVisibilityRecursively(Child.Pin(), bIsListInSoloState)
```

<a id="sym-176642"></a>

## SObjectMixerEditorList::IsTreeViewItemExpanded

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 575 · function

```
bool SObjectMixerEditorList::IsTreeViewItemExpanded(const TSharedPtr<ISceneOutlinerTreeItem> & Row) const
```

AST · строки 575–578

```
577 Возвращает GetTree().IsItemExpanded(Row)
```

<a id="sym-176643"></a>

## SObjectMixerEditorList::SetTreeViewItemExpanded

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 580 · function

```
void SObjectMixerEditorList::SetTreeViewItemExpanded(const TSharedPtr<ISceneOutlinerTreeItem> & RowToExpand,const bool bNewExpansion) const
```

AST · строки 580–583

```
582 Вызывает GetTreeView()->SetItemExpansion(RowToExpand, bNewExpansion)
```

<a id="sym-176644"></a>

## SObjectMixerEditorList::GetColumnInfoByPropertyName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 585 · function

```
FObjectMixerSceneOutlinerColumnInfo * SObjectMixerEditorList::GetColumnInfoByPropertyName(const FName & InPropertyName)
```

AST · строки 585–592

```
587 Возвращает Algo::FindByPredicate(HeaderColumnInfos, [InPropertyName] (const FObjectMixerSceneOutlinerColumnInfo& ColumnInfo) { return ColumnInfo.PropertyName.IsEqual(InPropertyName); })
```

<a id="sym-176645"></a>

## SObjectMixerEditorList::GetColumnInfoByPropertyName::__anon459fe2620702

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 589 · function

```
SObjectMixerEditorList::GetColumnInfoByPropertyName::__anon459fe2620702(const FObjectMixerSceneOutlinerColumnInfo& ColumnInfo)
```

Лямбда AST · строки 589–591

```
588 Захват лямбды — [InPropertyName]
590 Возвращает ColumnInfo.PropertyName.IsEqual(InPropertyName)
```

<a id="sym-176646"></a>

## SObjectMixerEditorList::RestoreDefaultPropertyColumns

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 594 · function

```
void SObjectMixerEditorList::RestoreDefaultPropertyColumns()
```

AST · строки 594–600

```
596 Перебор — for (const FObjectMixerSceneOutlinerColumnInfo& ColumnInfo : HeaderColumnInfos)
598   Вызывает SetColumnVisibility(ColumnInfo.ColumnID, ColumnInfo.bIsDesiredToBeShownByDefault)
```

<a id="sym-176647"></a>

## SObjectMixerEditorList::CustomAddToToolbar

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 602 · function

```
void SObjectMixerEditorList::CustomAddToToolbar(TSharedPtr<SHorizontalBox> Toolbar)
```

AST · строки 602–651

```
604 Записывает в ToolbarPtr значение Toolbar
607 Операция — Toolbar->InsertSlot(0) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(0, 4, 8, 4)) [ SNew(SPositiveActionButton) .Text(LOCTEXT("AddObject", "Add")) .OnGetMenuContent(FOnGetContent::CreateRaw(this, &SObjectMixerEditorList::OnGenerateAddObjectButtonMenu)) ]
619 Операция — Toolbar->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(8.f, 1.f, 0.f, 1.f) [ SNew(SCheckBox ) .Padding(4.f) .ToolTipText(LOCTEXT("SyncSelectionButton_Tooltip", "Sync Selection\nIf enabled, clicking an item in the mixer list will also select the item in the Scene Outliner.\nAlt + Click to select items in mixer without selecting the item in the Scene outliner.\nIf disabled, selections will not sync unless Alt is held. Effectively, this is the opposite behavior.")) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox")) .IsChecked_Lambda([]() { if (const UObjectMixerEditorSettings* Settings = GetDefault<UObjectMixerEditorSettings>()) { return Settings->bSyncSelection ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Undetermined; }) .OnCheckStateChanged_Lambda([](ECheckBoxState InNewState) { if (UObjectMixerEditorSettings* Settings = GetMutableDefault<UObjectMixerEditorSettings>()) { Settings->bSyncSelection = InNewState == ECheckBoxState::Checked ? true : false; } }) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image( FAppStyle::Get().GetBrush("FoliageEditMode.SelectAll") ) ] ]
```

<a id="sym-176648"></a>

## SObjectMixerEditorList::CustomAddToToolbar::__anon459fe2620802

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 630 · function

```
SObjectMixerEditorList::CustomAddToToolbar::__anon459fe2620802()
```

Лямбда AST · строки 630–637

```
629 Захват лямбды — []
631 Если (const UObjectMixerEditorSettings* Settings = GetDefault<UObjectMixerEditorSettings>())
633   Возвращает Settings->bSyncSelection ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
636 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-176649"></a>

## SObjectMixerEditorList::CustomAddToToolbar::__anon459fe2620902

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 639 · function

```
SObjectMixerEditorList::CustomAddToToolbar::__anon459fe2620902(ECheckBoxState InNewState)
```

Лямбда AST · строки 639–644

```
638 Захват лямбды — []
640 Если (UObjectMixerEditorSettings* Settings = GetMutableDefault<UObjectMixerEditorSettings>())
642   Записывает в Settings->bSyncSelection значение InNewState == ECheckBoxState::Checked ? true : false
```

<a id="sym-176650"></a>

## SObjectMixerEditorList::Tick

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 653 · function

```
void SObjectMixerEditorList::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 653–671

```
656 Вызывает SSceneOutliner::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
658 Если (bIsRebuildRequested)
660   Вызывает RebuildList()
663 Если (PendingPropertyPropagations.Num() > 0)
665   Вызывает PropagatePropertyChangesToSelectedRows()
666   Если (PendingPropertyPropagations.Num() == 0)
668     Вызывает RequestRebuildList()
```

<a id="sym-176651"></a>

## SObjectMixerEditorList::GenerateHeaderRowContextMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 673 · function

```
TSharedRef<SWidget> SObjectMixerEditorList::GenerateHeaderRowContextMenu()
```

AST · строки 673–762

```
675 Объявляет — TSharedPtr<FObjectMixerEditorList> PinnedListModel = ListModelPtr.Pin();
676 Вызывает check(PinnedListModel)
678 Если (const UObjectMixerObjectFilter* Filter = PinnedListModel->GetMainObjectFilterInstance())
680   Если (!Filter->ShouldAllowColumnCustomizationByUser())
682     Возвращает SNullWidget::NullWidget
686 Если (!HeaderRowContextMenuWidget)
688   Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
690   Вызывает MenuBuilder.AddSearchWidget()
692   Вызывает MenuBuilder.BeginSection(TEXT("Actions"), LOCTEXT("ContextMenuActions", "Actions"))
694   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RestoreDefaultPropertyColumns", "Restore Default Columns"), LOCTEXT("RestoreDefaultPropertyColumnsTooltip", "Restore property columns to built-in columns and those as defined in GetColumnsToShowByDefault() in your object filters."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { CloseAllMenus(); RestoreDefaultPropertyColumns(); }) ) )
707   Вызывает MenuBuilder.EndSection()
709   Объявляет — FName LastPropertyCategoryName = NAME_None;
711   Перебор — for (const FObjectMixerSceneOutlinerColumnInfo& ColumnInfo : HeaderColumnInfos)
713     Объявляет — const FName& PropertyCategoryName = ColumnInfo.PropertyCategoryName;
715     Если (!PropertyCategoryName.IsEqual(LastPropertyCategoryName))
717       Записывает в LastPropertyCategoryName значение PropertyCategoryName
719       Вызывает MenuBuilder.EndSection()
720       Вызывает MenuBuilder.BeginSection(LastPropertyCategoryName, FText::FromName(LastPropertyCategoryName))
723     Объявляет — const FName& ColumnID = ColumnInfo.ColumnID;
725     Объявляет — const FText Tooltip = ColumnInfo.PropertyRef ? ColumnInfo.PropertyRef->GetToolTipText() : ColumnInfo.PropertyDisplayText;
728     Объявляет — const bool bCanSelectColumn = ColumnInfo.bCanBeHidden;
730     Объявляет — const FName Hook = ColumnInfo.PropertyType == EListViewColumnType::BuiltIn ? "Builtin" : "GeneratedProperties";
732     Вызывает MenuBuilder.AddMenuEntry( ColumnInfo.PropertyDisplayText, Tooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, ColumnID]() { TSharedPtr<FObjectMixerEditorList> PinnedListModel = ListModelPtr.Pin(); TSharedPtr<SHeaderRow> PinnedHeaderRow = GetTree().GetHeaderRow(); check(PinnedHeaderRow); const bool bNewColumnEnabled = !PinnedHeaderRow->IsColumnVisible(ColumnID); PinnedHeaderRow->SetShowGeneratedColumn(ColumnID, bNewColumnEnabled); }), FCanExecuteAction::CreateLambda([bCanSelectColumn](){return bCanSelectColumn;}), FIsActionChecked::CreateLambda([this, ColumnID]() { return GetTree().GetHeaderRow()->IsColumnVisible(ColumnID); }) ), Hook, EUserInterfaceActionType::ToggleButton )
758   Записывает в HeaderRowContextMenuWidget значение MenuBuilder.MakeWidget()
761 Возвращает HeaderRowContextMenuWidget.ToSharedRef()
```

<a id="sym-176652"></a>

## SObjectMixerEditorList::GenerateHeaderRowContextMenu::__anon459fe2620a02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 700 · function

```
SObjectMixerEditorList::GenerateHeaderRowContextMenu::__anon459fe2620a02()
```

Лямбда AST · строки 700–703

```
699 Захват лямбды — [this]
701 Вызывает CloseAllMenus()
702 Вызывает RestoreDefaultPropertyColumns()
```

<a id="sym-176653"></a>

## SObjectMixerEditorList::GenerateHeaderRowContextMenu::__anon459fe2620b02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 738 · function

```
SObjectMixerEditorList::GenerateHeaderRowContextMenu::__anon459fe2620b02()
```

Лямбда AST · строки 738–746

```
737 Захват лямбды — [this, ColumnID]
739 Объявляет — TSharedPtr<FObjectMixerEditorList> PinnedListModel = ListModelPtr.Pin();
740 Объявляет — TSharedPtr<SHeaderRow> PinnedHeaderRow = GetTree().GetHeaderRow();
741 Вызывает check(PinnedHeaderRow)
743 Объявляет — const bool bNewColumnEnabled = !PinnedHeaderRow->IsColumnVisible(ColumnID);
745 Вызывает PinnedHeaderRow->SetShowGeneratedColumn(ColumnID, bNewColumnEnabled)
```

<a id="sym-176654"></a>

## SObjectMixerEditorList::GenerateHeaderRowContextMenu::__anon459fe2620c02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 747 · function

```
SObjectMixerEditorList::GenerateHeaderRowContextMenu::__anon459fe2620c02()
```

Лямбда AST · строки 747–747

```
747 Захват лямбды — [bCanSelectColumn]
747 Возвращает bCanSelectColumn
```

<a id="sym-176655"></a>

## SObjectMixerEditorList::GenerateHeaderRowContextMenu::__anon459fe2620d02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 749 · function

```
SObjectMixerEditorList::GenerateHeaderRowContextMenu::__anon459fe2620d02()
```

Лямбда AST · строки 749–751

```
748 Захват лямбды — [this, ColumnID]
750 Возвращает GetTree().GetHeaderRow()->IsColumnVisible(ColumnID)
```

<a id="sym-176656"></a>

## SObjectMixerEditorList::AddUniquePropertyColumnInfo

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 764 · function

```
bool SObjectMixerEditorList::AddUniquePropertyColumnInfo(FProperty * Property,const bool bForceIncludeProperty,const TSet<FName> & PropertySkipList)
```

AST · строки 764–832

```
769 Если (!ensureAlwaysMsgf(Property, TEXT("%hs: Invalid property passed in. Please ensure only valid properties are passed to this function."), __FUNCTION__))
771   Возвращает false
774 Объявляет — bool bShouldIncludeProperty = bForceIncludeProperty;
776 Если (!bShouldIncludeProperty)
778   Объявляет — const bool bIsPropertyBlueprintEditable = (Property->GetPropertyFlags() & CPF_Edit) != 0;
781   Объявляет — const bool bDoesPropertyHaveSupportedClass = !Property->IsA(FMapProperty::StaticClass()) && !Property->IsA(FArrayProperty::StaticClass()) && !Property->IsA(FSetProperty::StaticClass()) && !Property->IsA(FStructProperty::StaticClass());
787   Записывает в bShouldIncludeProperty значение bIsPropertyBlueprintEditable && bDoesPropertyHaveSupportedClass
790 Если (bShouldIncludeProperty)
792   Объявляет — const bool bIsPropertyExplicitlySkipped = PropertySkipList.Num() && PropertySkipList.Contains(Property->GetFName());
795   Записывает в bShouldIncludeProperty значение !bIsPropertyExplicitlySkipped
798 Если (bShouldIncludeProperty)
800   Объявляет — const FName PropertyName = Property->GetFName();
803   Если (!Algo::FindByPredicate(HeaderColumnInfos, [&PropertyName] (const FObjectMixerSceneOutlinerColumnInfo& ListViewColumn) { return ListViewColumn.PropertyName.IsEqual(PropertyName); }) )
810     Объявляет — FString PropertyCategoryName = "Generated Properties";
811     Если (const FString* CategoryMeta = Property->FindMetaData("Category"))
813       Записывает в PropertyCategoryName значение *CategoryMeta
816     Вызывает HeaderColumnInfos.Add( { Property, PropertyName, FObjectMixerOutlinerPropertyColumn::GetID(Property), Property->GetDisplayNameText(), EListViewColumnType::PropertyGenerated, *PropertyCategoryName, true, bForceIncludeProperty ? true : GetListModelPtr().Pin()->ColumnsToShowByDefaultCache.Contains(PropertyName) } )
827     Возвращает true
831 Возвращает false
```

<a id="sym-176657"></a>

## SObjectMixerEditorList::AddUniquePropertyColumnInfo::__anon459fe2620e02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 805 · function

```
SObjectMixerEditorList::AddUniquePropertyColumnInfo::__anon459fe2620e02(const FObjectMixerSceneOutlinerColumnInfo& ListViewColumn)
```

Лямбда AST · строки 805–807

```
804 Захват лямбды — [&PropertyName]
806 Возвращает ListViewColumn.PropertyName.IsEqual(PropertyName)
```

<a id="sym-176658"></a>

## SObjectMixerEditorList::GetLevelColumnName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 835 · function

```
FText SObjectMixerEditorList::GetLevelColumnName() const
```

AST · строки 835–844

```
837 Объявляет — const UWorld* WorldPtr = GetWorld();
838 Если (WorldPtr && WorldPtr->IsPartitionedWorld())
840   Возвращает FSceneOutlinerBuiltInColumnTypes::PackageShortName_Localized()
843 Возвращает FSceneOutlinerBuiltInColumnTypes::Level_Localized()
```

<a id="sym-176659"></a>

## SObjectMixerEditorList::CreateActorTextInfoColumns

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 846 · function

```
void SObjectMixerEditorList::CreateActorTextInfoColumns(FSceneOutlinerInitializationOptions & OutInitOptions)
```

AST · строки 846–1132

```
848 Объявляет — FGetTextForItem LayerInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item) -> FString { FString Result; if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { AActor* Actor = ActorItem->Actor.Get(); if (!Actor) { return FString(); } for (const auto& Layer : Actor->Layers) { if (Result.Len()) { Result += TEXT(", "); } Result += Layer.ToString(); } } return Result; });
874 Объявляет — FGetTextForItem DataLayerInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item) -> FString { TStringBuilder<128> Builder; TSet<FString> DataLayerShortNames; auto BuildDataLayers = [&Builder, &DataLayerShortNames](const auto& DataLayerInstances, bool bPartOfOtherLevel) { for (const UDataLayerInstance* DataLayerInstance : DataLayerInstances) { bool bIsAlreadyInSet = false; DataLayerShortNames.Add(DataLayerInstance->GetDataLayerShortName(), &bIsAlreadyInSet); if (!bIsAlreadyInSet) { if (Builder.Len()) { Builder += TEXT(", "); } // Put a '*' in front of DataLayers that are not part of of the main world if (bPartOfOtherLevel) { Builder += "*"; } Builder += DataLayerInstance->GetDataLayerShortName(); } } }; auto BuildDataLayersWithContext = [BuildDataLayers](const ISceneOutlinerTreeItem& Item, bool bUseLevelContext) { if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { if (AActor* Actor = ActorItem->Actor.Get()) { BuildDataLayers(bUseLevelContext ? Actor->GetDataLayerInstancesForLevel() : Actor->GetDataLayerInstances(), bUseLevelContext); } } else if (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>()) { if (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle; ActorDescInstance && !ActorDescInstance->GetDataLayerInstanceNames().IsEmpty()) { if (const UActorDescContainerInstance* ActorDescContainerInstance = ActorDescInstance->GetContainerInstance()) { const UWorld* OwningWorld = ActorDescContainerInstance->GetOuterWorldPartition()->GetWorld(); if (const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(OwningWorld)) { TSet<const UDataLayerInstance*> DataLayerInstances; DataLayerInstances.Append(DataLayerManager->GetDataLayerInstances(ActorDescInstance->GetDataLayerInstanceNames().ToArray())); if (ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(OwningWorld)) { UWorld* OuterWorld = ActorDescContainerInstance->GetTypedOuter<UWorld>(); // Add parent container Data Layer Instances AActor* CurrentActor = OuterWorld ? Cast<AActor>(LevelInstanceSubsystem->GetOwningLevelInstance(OuterWorld->PersistentLevel)) : nullptr; while (CurrentActor) { DataLayerInstances.Append(bUseLevelContext ? CurrentActor->GetDataLayerInstancesForLevel() : CurrentActor->GetDataLayerInstances()); CurrentActor = Cast<AActor>(LevelInstanceSubsystem->GetParentLevelInstance(CurrentActor)); }; } BuildDataLayers(DataLayerInstances, bUseLevelContext); } } } } }; // List Actor's DataLayers part of the owning world, then those only part of the actor level BuildDataLayersWithContext(Item, false); BuildDataLayersWithContext(Item, true); return Builder.ToString(); });
946 Объявляет — FGetTextForItem ContentBundleInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item)->FString { UContentBundleEngineSubsystem* ContentBundleEngineSubsystem = UContentBundleEngineSubsystem::Get(); if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { if (AActor* Actor = ActorItem->Actor.Get()) { if (const UContentBundleDescriptor * Descriptor = ContentBundleEngineSubsystem->GetContentBundleDescriptor(Actor->GetContentBundleGuid())) { return Descriptor->GetDisplayName(); } } } else if (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>()) { if (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle) { if (const UContentBundleDescriptor* Descriptor = ContentBundleEngineSubsystem->GetContentBundleDescriptor(ActorDescInstance->GetContentBundleGuid())) { return Descriptor->GetDisplayName(); } } } return TEXT(""); });
973 Объявляет — FGetTextForItem SubPackageInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item) -> FString { if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { if (AActor* Actor = ActorItem->Actor.Get()) { if (const ILevelInstanceInterface* ActorAsLevelInstance = Cast<ILevelInstanceInterface>(Actor)) { return ActorAsLevelInstance->GetWorldAssetPackage(); } } } else if (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>()) { if (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle) { if (FName LevelPackage = ActorDescInstance->GetChildContainerPackage(); !LevelPackage.IsNone()) { return ActorDescInstance->GetChildContainerPackage().ToString(); } } } return FString(); });
999 Объявляет — FGetTextForItem SocketInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item) -> FString { if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { AActor* Actor = ActorItem->Actor.Get(); if (Actor) { return Actor->GetAttachParentSocketName().ToString(); } } return FString(); });
1014 Объявляет — FGetTextForItem InternalNameInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item) -> FString { if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { if (AActor* Actor = ActorItem->Actor.Get()) { return Actor->GetFName().ToString(); } } else if (const FComponentTreeItem* ComponentItem = Item.CastTo<FComponentTreeItem>()) { if (UActorComponent* Component = ComponentItem->Component.Get()) { return Component->GetFName().ToString(); } } else if (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>()) { if (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle) { return ActorDescInstance->GetActorName().ToString(); } } else if (const FActorFolderTreeItem* ActorFolderItem = Item.CastTo<FActorFolderTreeItem>()) { if (const UActorFolder* ActorFolder = Cast<UActorFolder>(ActorFolderItem->GetActorFolder())) { return ActorFolder->GetFName().ToString(); } } return FString(); });
1048 Объявляет — FGetTextForItem LevelInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item) -> FString { if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { if (AActor* Actor = ActorItem->Actor.Get()) { return FPackageName::GetShortName(Actor->GetPackage()->GetName()); } } else if (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>()) { if (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle) { return FPackageName::GetShortName(ActorDescInstance->GetActorPackage()); } } else if (const FActorFolderTreeItem* ActorFolderItem = Item.CastTo<FActorFolderTreeItem>()) { if (const UActorFolder* ActorFolder = Cast<UActorFolder>(ActorFolderItem->GetActorFolder())) { return FPackageName::GetShortName(ActorFolder->GetPackage()->GetName()); } } return FString(); });
1075 Объявляет — FGetTextForItem UncachedLightsInfoText = FGetTextForItem::CreateLambda([](const ISceneOutlinerTreeItem& Item) -> FString { if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { AActor* Actor = ActorItem->Actor.Get(); if (Actor) { return FString::Printf(TEXT("%7d"), Actor->GetNumUncachedStaticLightingInteractions()); } } return FString(); });
1088 Объявляет — TSharedPtr<FObjectMixerEditorList> PinnedListModel = ListModelPtr.Pin();
1090 Объявляет — auto AddTextInfoColumn = [this, PinnedListModel, &OutInitOptions](FName ColumnID, TAttribute<FText> ColumnName, FGetTextForItem ColumnInfo) { bool bShouldShowColumn = false; OutInitOptions.ColumnMap.Add( ColumnID, FSceneOutlinerColumnInfo( bShouldShowColumn ? ESceneOutlinerColumnVisibility::Visible : ESceneOutlinerColumnVisibility::Invisible, 20, FCreateSceneOutlinerColumn::CreateLambda([ColumnID, ColumnName, ColumnInfo](ISceneOutliner& Outliner) { return TSharedRef<FObjectMixerOutlinerTextInfoColumn>( MakeShared<FObjectMixerOutlinerTextInfoColumn>(Outliner, ColumnID, ColumnInfo, FText::GetEmpty())); } ), true, TOptional<float>(), ColumnName, EHeaderComboVisibility::Never, FOnGetContent::CreateRaw(this, &SObjectMixerEditorList::GenerateHeaderRowContextMenu) ) ); HeaderColumnInfos.Add( { nullptr, ColumnID, ColumnID, ColumnName.Get(FText::GetEmpty()), EListViewColumnType::BuiltIn, TEXT("Built-In"), true, bShouldShowColumn } ); };
1124 Вызывает AddTextInfoColumn(FSceneOutlinerBuiltInColumnTypes::Level(), TAttribute<FText>::CreateSP(this, &SObjectMixerEditorList::GetLevelColumnName), LevelInfoText)
1125 Вызывает AddTextInfoColumn(FSceneOutlinerBuiltInColumnTypes::Layer(), FSceneOutlinerBuiltInColumnTypes::Layer_Localized(), LayerInfoText)
1126 Вызывает AddTextInfoColumn(FSceneOutlinerBuiltInColumnTypes::DataLayer(), FSceneOutlinerBuiltInColumnTypes::DataLayer_Localized(), DataLayerInfoText)
1127 Вызывает AddTextInfoColumn(FSceneOutlinerBuiltInColumnTypes::ContentBundle(), FSceneOutlinerBuiltInColumnTypes::ContentBundle_Localized(), ContentBundleInfoText)
1128 Вызывает AddTextInfoColumn(FSceneOutlinerBuiltInColumnTypes::SubPackage(), FSceneOutlinerBuiltInColumnTypes::SubPackage_Localized(), SubPackageInfoText)
1129 Вызывает AddTextInfoColumn(FSceneOutlinerBuiltInColumnTypes::Socket(), FSceneOutlinerBuiltInColumnTypes::Socket_Localized(), SocketInfoText)
1130 Вызывает AddTextInfoColumn(FSceneOutlinerBuiltInColumnTypes::IDName(), FSceneOutlinerBuiltInColumnTypes::IDName_Localized(), InternalNameInfoText)
1131 Вызывает AddTextInfoColumn(FSceneOutlinerBuiltInColumnTypes::UncachedLights(), FSceneOutlinerBuiltInColumnTypes::UncachedLights_Localized(), UncachedLightsInfoText)
```

<a id="sym-176660"></a>

## SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2620f02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 849 · function

```
FString SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2620f02(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 849–872

```
848 Захват лямбды — []
850 Объявляет — FString Result;
852 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
854   Объявляет — AActor* Actor = ActorItem->Actor.Get();
855   Если (!Actor)
857     Возвращает FString()
860   Перебор — for (const auto& Layer : Actor->Layers)
862     Если (Result.Len())
864       Обновляет Result операцией += с TEXT(", ")
867     Обновляет Result операцией += с Layer.ToString()
871 Возвращает Result
```

<a id="sym-176661"></a>

## SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621002

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 875 · function

```
FString SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621002(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 875–944

```
874 Захват лямбды — []
876 Объявляет — TStringBuilder<128> Builder;
877 Объявляет — TSet<FString> DataLayerShortNames;
879 Объявляет — auto BuildDataLayers = [&Builder, &DataLayerShortNames](const auto& DataLayerInstances, bool bPartOfOtherLevel) { for (const UDataLayerInstance* DataLayerInstance : DataLayerInstances) { bool bIsAlreadyInSet = false; DataLayerShortNames.Add(DataLayerInstance->GetDataLayerShortName(), &bIsAlreadyInSet); if (!bIsAlreadyInSet) { if (Builder.Len()) { Builder += TEXT(", "); } // Put a '*' in front of DataLayers that are not part of of the main world if (bPartOfOtherLevel) { Builder += "*"; } Builder += DataLayerInstance->GetDataLayerShortName(); } } };
901 Объявляет — auto BuildDataLayersWithContext = [BuildDataLayers](const ISceneOutlinerTreeItem& Item, bool bUseLevelContext) { if (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>()) { if (AActor* Actor = ActorItem->Actor.Get()) { BuildDataLayers(bUseLevelContext ? Actor->GetDataLayerInstancesForLevel() : Actor->GetDataLayerInstances(), bUseLevelContext); } } else if (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>()) { if (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle; ActorDescInstance && !ActorDescInstance->GetDataLayerInstanceNames().IsEmpty()) { if (const UActorDescContainerInstance* ActorDescContainerInstance = ActorDescInstance->GetContainerInstance()) { const UWorld* OwningWorld = ActorDescContainerInstance->GetOuterWorldPartition()->GetWorld(); if (const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(OwningWorld)) { TSet<const UDataLayerInstance*> DataLayerInstances; DataLayerInstances.Append(DataLayerManager->GetDataLayerInstances(ActorDescInstance->GetDataLayerInstanceNames().ToArray())); if (ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(OwningWorld)) { UWorld* OuterWorld = ActorDescContainerInstance->GetTypedOuter<UWorld>(); // Add parent container Data Layer Instances AActor* CurrentActor = OuterWorld ? Cast<AActor>(LevelInstanceSubsystem->GetOwningLevelInstance(OuterWorld->PersistentLevel)) : nullptr; while (CurrentActor) { DataLayerInstances.Append(bUseLevelContext ? CurrentActor->GetDataLayerInstancesForLevel() : CurrentActor->GetDataLayerInstances()); CurrentActor = Cast<AActor>(LevelInstanceSubsystem->GetParentLevelInstance(CurrentActor)); }; } BuildDataLayers(DataLayerInstances, bUseLevelContext); } } } } };
940 Вызывает BuildDataLayersWithContext(Item, false)
941 Вызывает BuildDataLayersWithContext(Item, true)
943 Возвращает Builder.ToString()
```

<a id="sym-176662"></a>

## SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621002::__anon459fe2621102

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 880 · function

```
SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621002::__anon459fe2621102(const auto& DataLayerInstances, bool bPartOfOtherLevel)
```

Лямбда AST · строки 880–899

```
879 Захват лямбды — [&Builder, &DataLayerShortNames]
881 Перебор — for (const UDataLayerInstance* DataLayerInstance : DataLayerInstances)
883   Объявляет — bool bIsAlreadyInSet = false;
884   Вызывает DataLayerShortNames.Add(DataLayerInstance->GetDataLayerShortName(), &bIsAlreadyInSet)
885   Если (!bIsAlreadyInSet)
887     Если (Builder.Len())
889       Обновляет Builder операцией += с TEXT(", ")
892     Если (bPartOfOtherLevel)
894       Обновляет Builder операцией += с "*"
896     Обновляет Builder операцией += с DataLayerInstance->GetDataLayerShortName()
```

<a id="sym-176663"></a>

## SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621002::__anon459fe2621202

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 902 · function

```
SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621002::__anon459fe2621202(const ISceneOutlinerTreeItem& Item, bool bUseLevelContext)
```

Лямбда AST · строки 902–937

```
901 Захват лямбды — [BuildDataLayers]
903 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
905   Если (AActor* Actor = ActorItem->Actor.Get())
907     Вызывает BuildDataLayers(bUseLevelContext ? Actor->GetDataLayerInstancesForLevel() : Actor->GetDataLayerInstances(), bUseLevelContext)
910 Иначе
910   Если (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>())
912     Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle; ActorDescInstance && !ActorDescInstance->GetDataLayerInstanceNames().IsEmpty())
914       Если (const UActorDescContainerInstance* ActorDescContainerInstance = ActorDescInstance->GetContainerInstance())
916         Объявляет — const UWorld* OwningWorld = ActorDescContainerInstance->GetOuterWorldPartition()->GetWorld();
917         Если (const UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(OwningWorld))
919           Объявляет — TSet<const UDataLayerInstance*> DataLayerInstances;
920           Вызывает DataLayerInstances.Append(DataLayerManager->GetDataLayerInstances(ActorDescInstance->GetDataLayerInstanceNames().ToArray()))
921           Если (ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(OwningWorld))
923             Объявляет — UWorld* OuterWorld = ActorDescContainerInstance->GetTypedOuter<UWorld>();
925             Объявляет — AActor* CurrentActor = OuterWorld ? Cast<AActor>(LevelInstanceSubsystem->GetOwningLevelInstance(OuterWorld->PersistentLevel)) : nullptr;
926             Цикл с условием — while (CurrentActor)
928               Вызывает DataLayerInstances.Append(bUseLevelContext ? CurrentActor->GetDataLayerInstancesForLevel() : CurrentActor->GetDataLayerInstances())
929               Записывает в CurrentActor значение Cast<AActor>(LevelInstanceSubsystem->GetParentLevelInstance(CurrentActor))
930             Операция — ;
932           Вызывает BuildDataLayers(DataLayerInstances, bUseLevelContext)
```

<a id="sym-176664"></a>

## SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621302

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 947 · function

```
FString SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621302(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 947–971

```
946 Захват лямбды — []
948 Объявляет — UContentBundleEngineSubsystem* ContentBundleEngineSubsystem = UContentBundleEngineSubsystem::Get();
949 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
951   Если (AActor* Actor = ActorItem->Actor.Get())
953     Если (const UContentBundleDescriptor * Descriptor = ContentBundleEngineSubsystem->GetContentBundleDescriptor(Actor->GetContentBundleGuid()))
955       Возвращает Descriptor->GetDisplayName()
959 Иначе
959   Если (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>())
961     Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle)
963       Если (const UContentBundleDescriptor* Descriptor = ContentBundleEngineSubsystem->GetContentBundleDescriptor(ActorDescInstance->GetContentBundleGuid()))
965         Возвращает Descriptor->GetDisplayName()
970 Возвращает TEXT("")
```

<a id="sym-176665"></a>

## SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621402

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 974 · function

```
FString SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621402(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 974–997

```
973 Захват лямбды — []
975 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
977   Если (AActor* Actor = ActorItem->Actor.Get())
979     Если (const ILevelInstanceInterface* ActorAsLevelInstance = Cast<ILevelInstanceInterface>(Actor))
981       Возвращает ActorAsLevelInstance->GetWorldAssetPackage()
985 Иначе
985   Если (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>())
987     Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle)
989       Если (FName LevelPackage = ActorDescInstance->GetChildContainerPackage(); !LevelPackage.IsNone())
991         Возвращает ActorDescInstance->GetChildContainerPackage().ToString()
996 Возвращает FString()
```

<a id="sym-176666"></a>

## SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621502

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 1000 · function

```
FString SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621502(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 1000–1012

```
999 Захват лямбды — []
1001 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
1003   Объявляет — AActor* Actor = ActorItem->Actor.Get();
1005   Если (Actor)
1007     Возвращает Actor->GetAttachParentSocketName().ToString()
1011 Возвращает FString()
```

<a id="sym-176667"></a>

## SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621602

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 1015 · function

```
FString SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621602(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 1015–1046

```
1014 Захват лямбды — []
1016 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
1018   Если (AActor* Actor = ActorItem->Actor.Get())
1020     Возвращает Actor->GetFName().ToString()
1023 Иначе
1023   Если (const FComponentTreeItem* ComponentItem = Item.CastTo<FComponentTreeItem>())
1025     Если (UActorComponent* Component = ComponentItem->Component.Get())
1027       Возвращает Component->GetFName().ToString()
1030   Иначе
1030     Если (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>())
1032       Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle)
1034         Возвращает ActorDescInstance->GetActorName().ToString()
1037     Иначе
1037       Если (const FActorFolderTreeItem* ActorFolderItem = Item.CastTo<FActorFolderTreeItem>())
1039         Если (const UActorFolder* ActorFolder = Cast<UActorFolder>(ActorFolderItem->GetActorFolder()))
1041           Возвращает ActorFolder->GetFName().ToString()
1045 Возвращает FString()
```

<a id="sym-176668"></a>

## SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621702

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 1049 · function

```
FString SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621702(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 1049–1073

```
1048 Захват лямбды — []
1050 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
1052   Если (AActor* Actor = ActorItem->Actor.Get())
1054     Возвращает FPackageName::GetShortName(Actor->GetPackage()->GetName())
1057 Иначе
1057   Если (const FActorDescTreeItem* ActorDescItem = Item.CastTo<FActorDescTreeItem>())
1059     Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorDescItem->ActorDescHandle)
1061       Возвращает FPackageName::GetShortName(ActorDescInstance->GetActorPackage())
1064   Иначе
1064     Если (const FActorFolderTreeItem* ActorFolderItem = Item.CastTo<FActorFolderTreeItem>())
1066       Если (const UActorFolder* ActorFolder = Cast<UActorFolder>(ActorFolderItem->GetActorFolder()))
1068         Возвращает FPackageName::GetShortName(ActorFolder->GetPackage()->GetName())
1072 Возвращает FString()
```

<a id="sym-176669"></a>

## SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621802

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 1076 · function

```
FString SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621802(const ISceneOutlinerTreeItem& Item)
```

Лямбда AST · строки 1076–1086

```
1075 Захват лямбды — []
1077 Если (const FActorTreeItem* ActorItem = Item.CastTo<FActorTreeItem>())
1079   Объявляет — AActor* Actor = ActorItem->Actor.Get();
1080   Если (Actor)
1082     Возвращает FString::Printf(TEXT("%7d"), Actor->GetNumUncachedStaticLightingInteractions())
1085 Возвращает FString()
```

<a id="sym-176670"></a>

## SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621902

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 1091 · function

```
SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621902(FName ColumnID, TAttribute<FText> ColumnName, FGetTextForItem ColumnInfo)
```

Лямбда AST · строки 1091–1122

```
1090 Захват лямбды — [this, PinnedListModel, &OutInitOptions]
1092 Объявляет — bool bShouldShowColumn = false;
1094 Вызывает OutInitOptions.ColumnMap.Add( ColumnID, FSceneOutlinerColumnInfo( bShouldShowColumn ? ESceneOutlinerColumnVisibility::Visible : ESceneOutlinerColumnVisibility::Invisible, 20, FCreateSceneOutlinerColumn::CreateLambda([ColumnID, ColumnName, ColumnInfo](ISceneOutliner& Outliner) { return TSharedRef<FObjectMixerOutlinerTextInfoColumn>( MakeShared<FObjectMixerOutlinerTextInfoColumn>(Outliner, ColumnID, ColumnInfo, FText::GetEmpty())); } ), true, TOptional<float>(), ColumnName, EHeaderComboVisibility::Never, FOnGetContent::CreateRaw(this, &SObjectMixerEditorList::GenerateHeaderRowContextMenu) ) )
1113 Вызывает HeaderColumnInfos.Add( { nullptr, ColumnID, ColumnID, ColumnName.Get(FText::GetEmpty()), EListViewColumnType::BuiltIn, TEXT("Built-In"), true, bShouldShowColumn } )
```

<a id="sym-176671"></a>

## SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621902::__anon459fe2621a02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 1100 · function

```
SObjectMixerEditorList::CreateActorTextInfoColumns::__anon459fe2621902::__anon459fe2621a02(ISceneOutliner& Outliner)
```

Лямбда AST · строки 1100–1103

```
1099 Захват лямбды — [ColumnID, ColumnName, ColumnInfo]
1101 Возвращает TSharedRef<FObjectMixerOutlinerTextInfoColumn>( MakeShared<FObjectMixerOutlinerTextInfoColumn>(Outliner, ColumnID, ColumnInfo, FText::GetEmpty()))
```

<a id="sym-176672"></a>

## SObjectMixerEditorList::SetupColumns

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 1134 · function

```
void SObjectMixerEditorList::SetupColumns(FSceneOutlinerInitializationOptions & OutInitOptions)
```

AST · строки 1134–1309

```
1136 Объявляет — TSharedPtr<FObjectMixerEditorList> PinnedListModel = ListModelPtr.Pin();
1137 Вызывает check(PinnedListModel)
1139 Вызывает HeaderColumnInfos.Empty(HeaderColumnInfos.Num())
1143 Объявляет — auto AddBuiltInColumn = [&]( ESceneOutlinerColumnVisibility InDefaultVisibility, int32 InPriorityIndex, const FName ColumnID, const FText DisplayText, const bool bCanBeHidden, FCreateSceneOutlinerColumn CreationDelegate = FCreateSceneOutlinerColumn(), TOptional<float> FillSize = TOptional<float>()) { OutInitOptions.ColumnMap.Add(ColumnID, FSceneOutlinerColumnInfo( InDefaultVisibility, InPriorityIndex, CreationDelegate, bCanBeHidden, FillSize, DisplayText, EHeaderComboVisibility::Never, FOnGetContent::CreateRaw(this, &SObjectMixerEditorList::GenerateHeaderRowContextMenu))); HeaderColumnInfos.Add( { nullptr, ColumnID, ColumnID, DisplayText, EListViewColumnType::BuiltIn, TEXT("Built-In"), bCanBeHidden, InDefaultVisibility == ESceneOutlinerColumnVisibility::Visible ? true : false } ); };
1166 Вызывает AddBuiltInColumn( ESceneOutlinerColumnVisibility::Visible, 2, FObjectMixerOutlinerVisibilityColumn::GetID(), FSceneOutlinerBuiltInColumnTypes::Gutter_Localized(), true, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShared<FObjectMixerOutlinerVisibilityColumn>(InSceneOutliner); } ) )
1176 Вызывает AddBuiltInColumn( ESceneOutlinerColumnVisibility::Visible, 3, FObjectMixerOutlinerSoloColumn::GetID(), FObjectMixerOutlinerSoloColumn::GetLocalizedColumnName(), true, FCreateSceneOutlinerColumn::CreateLambda([](ISceneOutliner& InSceneOutliner) { return MakeShared<FObjectMixerOutlinerSoloColumn>(InSceneOutliner); } ) )
1186 Вызывает AddBuiltInColumn( ESceneOutlinerColumnVisibility::Visible, 10, FSceneOutlinerBuiltInColumnTypes::Label(), FSceneOutlinerBuiltInColumnTypes::Label_Localized(), false )
1191 Вызывает AddBuiltInColumn( ESceneOutlinerColumnVisibility::Visible, 11, FSceneOutlinerBuiltInColumnTypes::ActorInfo(), FSceneOutlinerBuiltInColumnTypes::ActorInfo_Localized(), true )
1197 Если (FObjectMixerEditorModule::Get().GetSequencers().Num() > 0)
1199   Объявляет — const FText SpawnableDisplayText = LOCTEXT("SpawnableColumnName", "Spawnable");
1200   Объявляет — const FText SequencerInfoDisplayText = LOCTEXT("SequencerColumnName", "Sequencer");
1202   Вызывает AddBuiltInColumn( ESceneOutlinerColumnVisibility::Visible, 12, SequencerSpawnableColumnName, SpawnableDisplayText, true, FCreateSceneOutlinerColumn::CreateRaw( &FLevelEditorSequencerIntegration::Get(), &FLevelEditorSequencerIntegration::CreateSequencerSpawnableColumn) )
1208   Вызывает AddBuiltInColumn( ESceneOutlinerColumnVisibility::Visible, 13, SequencerInfoColumnName, SequencerInfoDisplayText, true, FCreateSceneOutlinerColumn::CreateRaw( &FLevelEditorSequencerIntegration::Get(), &FLevelEditorSequencerIntegration::CreateSequencerInfoColumn) )
1215 Объявляет — ESceneOutlinerColumnVisibility UnsavedColumnVisibility = ESceneOutlinerColumnVisibility::Invisible;
1217 Если (UWorld* WorldPtr = GetWorld())
1219   Вызывает CreateActorTextInfoColumns(OutInitOptions)
1221   Если (WorldPtr->IsPartitionedWorld())
1224     Вызывает AddBuiltInColumn( ESceneOutlinerColumnVisibility::Visible, 0, FSceneOutlinerBuiltInColumnTypes::Pinned(), FSceneOutlinerBuiltInColumnTypes::Pinned_Localized(), true )
1230     Записывает в UnsavedColumnVisibility значение ESceneOutlinerColumnVisibility::Visible
1234 Вызывает AddBuiltInColumn( UnsavedColumnVisibility, 1, FSceneOutlinerBuiltInColumnTypes::Unsaved(), FSceneOutlinerBuiltInColumnTypes::Unsaved_Localized(), true )
1242 Объявляет — TSet<UClass*> SpecifiedClasses;
1243 Перебор — for (const TObjectPtr<UObjectMixerObjectFilter>& Instance : PinnedListModel->GetObjectFilterInstances())
1245   Вызывает SpecifiedClasses.Append( Instance->GetParentAndChildClassesFromSpecifiedClasses( PinnedListModel->ObjectClassesToFilterCache, PinnedListModel->PropertyInheritanceInclusionOptionsCache ) )
1252 Перебор — for (const UClass* Class : SpecifiedClasses)
1254   Цикл — for (TFieldIterator<FProperty> FieldIterator(Class, EFieldIterationFlags::None); FieldIterator; ++FieldIterator)
1256     Если (FProperty* Property = *FieldIterator)
1258       Вызывает AddUniquePropertyColumnInfo(Property, PinnedListModel->bShouldIncludeUnsupportedPropertiesCache, PinnedListModel->ColumnsToExcludeCache)
1263   Перебор — for (const FName& PropertyName : PinnedListModel->ForceAddedColumnsCache)
1265     Если (FProperty* Property = FindFProperty<FProperty>(Class, PropertyName))
1267       Вызывает AddUniquePropertyColumnInfo(Property, true)
1273 Вызывает SortColumnsForHeaderContextMenu()
1277 Перебор — for (const FObjectMixerSceneOutlinerColumnInfo& ColumnInfo : HeaderColumnInfos)
1280   Если (ColumnInfo.PropertyType == EListViewColumnType::BuiltIn)
1282     Переходит к следующей итерации — continue;
1285   Объявляет — const FText PropertyName = ColumnInfo.PropertyDisplayText;
1287   Если (PropertyName.IsEmpty())
1289     Переходит к следующей итерации — continue;
1292   Вызывает OutInitOptions.ColumnMap.Add( ColumnInfo.ColumnID, FSceneOutlinerColumnInfo( ColumnInfo.bIsDesiredToBeShownByDefault ? ESceneOutlinerColumnVisibility::Visible : ESceneOutlinerColumnVisibility::Invisible, 30, FCreateSceneOutlinerColumn::CreateLambda([Property = ColumnInfo.PropertyRef](ISceneOutliner& InSceneOutliner) { return MakeShared<FObjectMixerOutlinerPropertyColumn>(InSceneOutliner, Property); }), true, TOptional<float>(), PropertyName, EHeaderComboVisibility::Never, FOnGetContent::CreateRaw(this, &SObjectMixerEditorList::GenerateHeaderRowContextMenu) ) )
```

<a id="sym-176673"></a>

## SObjectMixerEditorList::SetupColumns::__anon459fe2621b02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 1147 · function

```
SObjectMixerEditorList::SetupColumns::__anon459fe2621b02( ESceneOutlinerColumnVisibility InDefaultVisibility, int32 InPriorityIndex, const FName ColumnID, const FText DisplayText, const bool bCanBeHidden, FCreateSceneOutlinerColumn CreationDelegate = FCreateSceneOutlinerColumn(), TOptional<float> FillSize = TOptional<float>())
```

Лямбда AST · строки 1147–1164

```
1143 Захват лямбды — [&]
1148 Вызывает OutInitOptions.ColumnMap.Add(ColumnID, FSceneOutlinerColumnInfo( InDefaultVisibility, InPriorityIndex, CreationDelegate, bCanBeHidden, FillSize, DisplayText, EHeaderComboVisibility::Never, FOnGetContent::CreateRaw(this, &SObjectMixerEditorList::GenerateHeaderRowContextMenu)))
1154 Вызывает HeaderColumnInfos.Add( { nullptr, ColumnID, ColumnID, DisplayText, EListViewColumnType::BuiltIn, TEXT("Built-In"), bCanBeHidden, InDefaultVisibility == ESceneOutlinerColumnVisibility::Visible ? true : false } )
```

<a id="sym-176674"></a>

## SObjectMixerEditorList::SetupColumns::__anon459fe2621c02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 1170 · function

```
SObjectMixerEditorList::SetupColumns::__anon459fe2621c02(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 1170–1172

```
1169 Захват лямбды — []
1171 Возвращает MakeShared<FObjectMixerOutlinerVisibilityColumn>(InSceneOutliner)
```

<a id="sym-176675"></a>

## SObjectMixerEditorList::SetupColumns::__anon459fe2621d02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 1180 · function

```
SObjectMixerEditorList::SetupColumns::__anon459fe2621d02(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 1180–1182

```
1179 Захват лямбды — []
1181 Возвращает MakeShared<FObjectMixerOutlinerSoloColumn>(InSceneOutliner)
```

<a id="sym-176676"></a>

## SObjectMixerEditorList::SetupColumns::__anon459fe2621e02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 1297 · function

```
SObjectMixerEditorList::SetupColumns::__anon459fe2621e02(ISceneOutliner& InSceneOutliner)
```

Лямбда AST · строки 1297–1299

```
1296 Захват лямбды — [Property = ColumnInfo.PropertyRef]
1298 Возвращает MakeShared<FObjectMixerOutlinerPropertyColumn>(InSceneOutliner, Property)
```

<a id="sym-176677"></a>

## SObjectMixerEditorList::SortColumnsForHeaderContextMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 1311 · function

```
void SObjectMixerEditorList::SortColumnsForHeaderContextMenu()
```

AST · строки 1311–1330

```
1314 Вызывает HeaderColumnInfos.StableSort([](const FObjectMixerSceneOutlinerColumnInfo& A, const FObjectMixerSceneOutlinerColumnInfo& B) { return A.PropertyDisplayText.ToString() < B.PropertyDisplayText.ToString(); })
1320 Вызывает HeaderColumnInfos.StableSort([](const FObjectMixerSceneOutlinerColumnInfo& A, const FObjectMixerSceneOutlinerColumnInfo& B) { return A.PropertyCategoryName.LexicalLess(B.PropertyCategoryName); })
1326 Вызывает HeaderColumnInfos.StableSort([](const FObjectMixerSceneOutlinerColumnInfo& A, const FObjectMixerSceneOutlinerColumnInfo& B) { return A.PropertyType < B.PropertyType; })
```

<a id="sym-176678"></a>

## SObjectMixerEditorList::SortColumnsForHeaderContextMenu::__anon459fe2621f02

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 1315 · function

```
SObjectMixerEditorList::SortColumnsForHeaderContextMenu::__anon459fe2621f02(const FObjectMixerSceneOutlinerColumnInfo& A, const FObjectMixerSceneOutlinerColumnInfo& B)
```

Лямбда AST · строки 1315–1317

```
1314 Захват лямбды — []
1316 Возвращает A.PropertyDisplayText.ToString() < B.PropertyDisplayText.ToString()
```

<a id="sym-176679"></a>

## SObjectMixerEditorList::SortColumnsForHeaderContextMenu::__anon459fe2622002

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 1321 · function

```
SObjectMixerEditorList::SortColumnsForHeaderContextMenu::__anon459fe2622002(const FObjectMixerSceneOutlinerColumnInfo& A, const FObjectMixerSceneOutlinerColumnInfo& B)
```

Лямбда AST · строки 1321–1323

```
1320 Захват лямбды — []
1322 Возвращает A.PropertyCategoryName.LexicalLess(B.PropertyCategoryName)
```

<a id="sym-176680"></a>

## SObjectMixerEditorList::SortColumnsForHeaderContextMenu::__anon459fe2622102

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 1327 · function

```
SObjectMixerEditorList::SortColumnsForHeaderContextMenu::__anon459fe2622102(const FObjectMixerSceneOutlinerColumnInfo& A, const FObjectMixerSceneOutlinerColumnInfo& B)
```

Лямбда AST · строки 1327–1329

```
1326 Захват лямбды — []
1328 Возвращает A.PropertyType < B.PropertyType
```

<a id="sym-176681"></a>

## SObjectMixerEditorList::PropagatePropertyChangesToSelectedRows

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 1332 · function

```
void SObjectMixerEditorList::PropagatePropertyChangesToSelectedRows()
```

AST · строки 1332–1379

```
1334 Операция — using LambdaType = void(*)(const TSet<TWeakPtr<ISceneOutlinerTreeItem>>&, TSharedPtr<STreeView<TSharedPtr<ISceneOutlinerTreeItem>>>, TSet<FObjectMixerEditorListRowData::FPropertyPropagationInfo>&);
1338 Объявляет — static LambdaType RecursivelyPropagatePropertyChangesToSelectedRows = []( const TSet<TWeakPtr<ISceneOutlinerTreeItem>>& InObjects, TSharedPtr<STreeView<TSharedPtr<ISceneOutlinerTreeItem>>> InTreeViewPtr, TSet<FObjectMixerEditorListRowData::FPropertyPropagationInfo>& InPendingPropagations) { for (const TWeakPtr<ISceneOutlinerTreeItem>& TreeViewItem : InObjects) { if (TSharedPtr<ISceneOutlinerTreeItem> PinnedItem = TreeViewItem.Pin()) { if (FObjectMixerEditorListRowData* RowData = FObjectMixerUtils::GetRowData(PinnedItem)) { const FSceneOutlinerTreeItemID TreeItemUniqueIdentifier = PinnedItem->GetID(); if (const FObjectMixerEditorListRowData::FPropertyPropagationInfo* Match = Algo::FindByPredicate( InPendingPropagations, [&TreeItemUniqueIdentifier](const FObjectMixerEditorListRowData::FPropertyPropagationInfo& Other) { return Other.RowIdentifier == TreeItemUniqueIdentifier; })) { if (RowData->PropagateChangesToSimilarSelectedRowProperties(PinnedItem.ToSharedRef(), *Match)) { // Only remove this propagation from the list if it was successfully propagated (or there is no work to do) InPendingPropagations.Remove(*Match); } } } RecursivelyPropagatePropertyChangesToSelectedRows( PinnedItem->GetChildren(), InTreeViewPtr, InPendingPropagations); } } };
1374 Если (GetSelectedTreeViewItemCount() > 1)
1376   Вызывает RecursivelyPropagatePropertyChangesToSelectedRows( GetWeakTreeRootItems(), GetTreeView(), PendingPropertyPropagations)
```

<a id="sym-176682"></a>

## SObjectMixerEditorList::PropagatePropertyChangesToSelectedRows::__anon459fe2622202

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 1342 · function

```
SObjectMixerEditorList::PropagatePropertyChangesToSelectedRows::__anon459fe2622202( const TSet<TWeakPtr<ISceneOutlinerTreeItem>>& InObjects, TSharedPtr<STreeView<TSharedPtr<ISceneOutlinerTreeItem>>> InTreeViewPtr, TSet<FObjectMixerEditorListRowData::FPropertyPropagationInfo>& InPendingPropagations)
```

Лямбда AST · строки 1342–1372

```
1338 Захват лямбды — []
1343 Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& TreeViewItem : InObjects)
1345   Если (TSharedPtr<ISceneOutlinerTreeItem> PinnedItem = TreeViewItem.Pin())
1347     Если (FObjectMixerEditorListRowData* RowData = FObjectMixerUtils::GetRowData(PinnedItem))
1349       Объявляет — const FSceneOutlinerTreeItemID TreeItemUniqueIdentifier = PinnedItem->GetID();
1351       Если (const FObjectMixerEditorListRowData::FPropertyPropagationInfo* Match = Algo::FindByPredicate( InPendingPropagations, [&TreeItemUniqueIdentifier](const FObjectMixerEditorListRowData::FPropertyPropagationInfo& Other) { return Other.RowIdentifier == TreeItemUniqueIdentifier; }))
1360         Если (RowData->PropagateChangesToSimilarSelectedRowProperties(PinnedItem.ToSharedRef(), *Match))
1363           Вызывает InPendingPropagations.Remove(*Match)
1368     Вызывает RecursivelyPropagatePropertyChangesToSelectedRows( PinnedItem->GetChildren(), InTreeViewPtr, InPendingPropagations)
```

<a id="sym-176683"></a>

## SObjectMixerEditorList::PropagatePropertyChangesToSelectedRows::__anon459fe2622202::__anon459fe2622302

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/List/SObjectMixerEditorList.cpp, строка 1355 · function

```
SObjectMixerEditorList::PropagatePropertyChangesToSelectedRows::__anon459fe2622202::__anon459fe2622302(const FObjectMixerEditorListRowData::FPropertyPropagationInfo& Other)
```

Лямбда AST · строки 1355–1357

```
1354 Захват лямбды — [&TreeItemUniqueIdentifier]
1356 Возвращает Other.RowIdentifier == TreeItemUniqueIdentifier
```

<a id="sym-176684"></a>

## UObjectMixerEditorListMenuContext::DoesSelectionHaveType

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 26 · function

```
bool UObjectMixerEditorListMenuContext::DoesSelectionHaveType(const FObjectMixerEditorListMenuContextData & InData,UClass * Type)
```

AST · строки 26–40

```
28 Если (const TSharedPtr<ISceneOutlinerTreeItem>* Match = Algo::FindByPredicate( InData.SelectedItems, [Type](const TSharedPtr<ISceneOutlinerTreeItem>& SelectedItem) { const UObject* Object = FObjectMixerUtils::GetRowObject(SelectedItem); return Object && Object->IsA(Type); }))
36   Возвращает true
39 Возвращает false
```

<a id="sym-176685"></a>

## UObjectMixerEditorListMenuContext::DoesSelectionHaveType::__anon3be081e40102

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 31 · function

```
UObjectMixerEditorListMenuContext::DoesSelectionHaveType::__anon3be081e40102(const TSharedPtr<ISceneOutlinerTreeItem>& SelectedItem)
```

Лямбда AST · строки 31–34

```
30 Захват лямбды — [Type]
32 Объявляет — const UObject* Object = FObjectMixerUtils::GetRowObject(SelectedItem);
33 Возвращает Object && Object->IsA(Type)
```

<a id="sym-176686"></a>

## UObjectMixerEditorListMenuContext::RegisterFoldersOnlyContextMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 42 · function

```
void UObjectMixerEditorListMenuContext::RegisterFoldersOnlyContextMenu()
```

AST · строки 42–78

```
44 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
45 Если (ToolMenus->IsMenuRegistered("ObjectMixer.FoldersOnlyContextMenu"))
47   Завершает вызов без значения
50 Объявляет — UToolMenu* Menu = ToolMenus->RegisterMenu("ObjectMixer.FoldersOnlyContextMenu");
51 Вызывает Menu->AddDynamicSection("FolderContextMenuDynamic", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { // Ensure proper context UObjectMixerEditorListMenuContext* Context = InMenu->FindContext<UObjectMixerEditorListMenuContext>(); if (!Context || Context->Data.SelectedItems.Num() == 0) { return; } const FObjectMixerEditorListMenuContextData& ContextData = Context->Data; // For future CL // { // FToolMenuSection& Section = InMenu->AddSection("ElementEditActions"); // Section.AddSubMenu( // "EditSubMenu", // LOCTEXT("EditSubMenu", "Edit"), // FText::GetEmpty(), // FNewToolMenuDelegate::CreateLambda([ContextData](UToolMenu* InMenu) // { // FToolMenuSection& Section = InMenu->AddSection("Section"); // Section.AddEntry(MakeCustomEditMenu(ContextData)); // }), // false, // default value // FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit")); // } }))
```

<a id="sym-176687"></a>

## UObjectMixerEditorListMenuContext::RegisterFoldersOnlyContextMenu::__anon3be081e40202

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 52 · function

```
UObjectMixerEditorListMenuContext::RegisterFoldersOnlyContextMenu::__anon3be081e40202(UToolMenu* InMenu)
```

Лямбда AST · строки 52–77

```
51 Захват лямбды — []
54 Объявляет — UObjectMixerEditorListMenuContext* Context = InMenu->FindContext<UObjectMixerEditorListMenuContext>();
55 Если (!Context || Context->Data.SelectedItems.Num() == 0)
57   Завершает вызов без значения
60 Объявляет — const FObjectMixerEditorListMenuContextData& ContextData = Context->Data;
```

<a id="sym-176688"></a>

## UObjectMixerEditorListMenuContext::AddCollectionsMenuItem

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 80 · function

```
void UObjectMixerEditorListMenuContext::AddCollectionsMenuItem(UToolMenu * InMenu,const FObjectMixerEditorListMenuContextData & ContextData)
```

AST · строки 80–91

```
82 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("ObjectMixerCollections");
83 Записывает в Section.Label значение LOCTEXT("ObjectMixerCollectionsSectionName", "Mixer Collections")
85 Вызывает Section.AddSubMenu( "SelectCollectionsSubMenu", LOCTEXT("SelectCollectionsSubmenu", "Select or Add Collection"), LOCTEXT("SelectCollectionsSubmenu_Tooltip", "Select the collection to which you wish to assign this object."), FNewToolMenuDelegate::CreateStatic(&UObjectMixerEditorListMenuContext::CreateSelectCollectionsSubMenu, ContextData) )
```

<a id="sym-176689"></a>

## UObjectMixerEditorListMenuContext::RegisterObjectMixerDynamicCollectionsContextMenuExtension

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 93 · function

```
void UObjectMixerEditorListMenuContext::RegisterObjectMixerDynamicCollectionsContextMenuExtension(const FName & MenuName)
```

AST · строки 93–114

```
95 Если (UToolMenu* ActorContextMenu = UToolMenus::Get()->ExtendMenu(MenuName))
97   Вызывает ActorContextMenu->AddDynamicSection("DynamicCollectionsSection", FNewToolMenuDelegate::CreateLambda( [](UToolMenu* InMenu) { // Ensure proper context UObjectMixerEditorListMenuContext* Context = InMenu->FindContext<UObjectMixerEditorListMenuContext>(); if (!Context || Context->Data.SelectedItems.Num() == 0) { return; } const FObjectMixerEditorListMenuContextData& ContextData = Context->Data; AddCollectionsMenuItem(InMenu, ContextData); }), FToolMenuInsert(NAME_None,EToolMenuInsertType::First) )
```

<a id="sym-176690"></a>

## UObjectMixerEditorListMenuContext::RegisterObjectMixerDynamicCollectionsContextMenuExtension::__anon3be081e40302

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 99 · function

```
UObjectMixerEditorListMenuContext::RegisterObjectMixerDynamicCollectionsContextMenuExtension::__anon3be081e40302(UToolMenu* InMenu)
```

Лямбда AST · строки 99–110

```
98 Захват лямбды — []
101 Объявляет — UObjectMixerEditorListMenuContext* Context = InMenu->FindContext<UObjectMixerEditorListMenuContext>();
102 Если (!Context || Context->Data.SelectedItems.Num() == 0)
104   Завершает вызов без значения
107 Объявляет — const FObjectMixerEditorListMenuContextData& ContextData = Context->Data;
109 Вызывает AddCollectionsMenuItem(InMenu, ContextData)
```

<a id="sym-176691"></a>

## UObjectMixerEditorListMenuContext::AddCollectionWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 116 · function

```
void UObjectMixerEditorListMenuContext::AddCollectionWidget(const FName & Key,const FObjectMixerEditorListMenuContextData & ContextData,UToolMenu * Menu)
```

AST · строки 116–142

```
118 Объявляет — const FText KeyText = FText::FromName(Key);
120 Объявляет — TSharedRef<SHorizontalBox> Widget = SNew(SHorizontalBox);
122 Операция — Widget->AddSlot() .Padding(FMargin(8, 0)) .AutoWidth() [ SNew(SCheckBox) .OnCheckStateChanged_Lambda([Key, ContextData](ECheckBoxState) { OnCollectionMenuEntryCheckStateChanged(Key, ContextData); }) .IsChecked_Static(&UObjectMixerEditorListMenuContext::GetCheckStateForCollection, Key, ContextData) ]
134 Операция — Widget->AddSlot() .AutoWidth() [ SNew(STextBlock) .Text(KeyText) ]
141 Вызывает Menu->AddMenuEntry(Key, FToolMenuEntry::InitWidget(Key, Widget, FText(), true))
```

<a id="sym-176692"></a>

## UObjectMixerEditorListMenuContext::AddCollectionWidget::__anon3be081e40402

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 128 · function

```
UObjectMixerEditorListMenuContext::AddCollectionWidget::__anon3be081e40402(ECheckBoxState)
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [Key, ContextData]
129 Вызывает OnCollectionMenuEntryCheckStateChanged(Key, ContextData)
```

<a id="sym-176693"></a>

## UObjectMixerEditorListMenuContext::CreateSelectCollectionsSubMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 144 · function

```
void UObjectMixerEditorListMenuContext::CreateSelectCollectionsSubMenu(UToolMenu * Menu,FObjectMixerEditorListMenuContextData ContextData)
```

AST · строки 144–184

```
146 Объявляет — FToolMenuEntry Args;
147 Записывает в Args.Type значение EMultiBlockType::Widget
148 Вызывает Args.MakeCustomWidget.BindLambda( [ContextData](const FToolMenuContext&, const FToolMenuCustomWidgetContext&) { return SNew(SBox) .MinDesiredWidth(200) .Padding(8, 0) [ SNew(SEditableTextBox) .HintText(LOCTEXT("NewCollectionEditableHintText", "Enter a new collection name...")) .OnTextCommitted_Static(&UObjectMixerEditorListMenuContext::OnTextCommitted, ContextData) ] ; } )
163 Вызывает Menu->AddMenuEntry("NewCollectionInput", Args)
165 Если (const TSharedPtr<FObjectMixerEditorList> List = ContextData.ListModelPtr.Pin())
167   Если (TArray<FName> Collections = List->GetAllCollectionNames(); Collections.Num() > 0)
169     Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("Collections");
170     Объявляет — FToolMenuEntry& Separator = Section.AddSeparator("CollectionsSeparator");
171     Записывает в Separator.Label значение LOCTEXT("CollectionsSeparatorLabel", "Collections")
173     Вызывает Collections.StableSort([](const FName& A, const FName B) { return A.LexicalLess(B); })
178     Перебор — for (const FName& Key : Collections)
180       Вызывает AddCollectionWidget(Key, ContextData, Menu)
```

<a id="sym-176694"></a>

## UObjectMixerEditorListMenuContext::CreateSelectCollectionsSubMenu::__anon3be081e40502

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 150 · function

```
UObjectMixerEditorListMenuContext::CreateSelectCollectionsSubMenu::__anon3be081e40502(const FToolMenuContext&, const FToolMenuCustomWidgetContext&)
```

Лямбда AST · строки 150–161

```
149 Захват лямбды — [ContextData]
151 Возвращает SNew(SBox) .MinDesiredWidth(200) .Padding(8, 0) [ SNew(SEditableTextBox) .HintText(LOCTEXT("NewCollectionEditableHintText", "Enter a new collection name...")) .OnTextCommitted_Static(&UObjectMixerEditorListMenuContext::OnTextCommitted, ContextData) ]
```

<a id="sym-176695"></a>

## UObjectMixerEditorListMenuContext::CreateSelectCollectionsSubMenu::__anon3be081e40602

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 174 · function

```
UObjectMixerEditorListMenuContext::CreateSelectCollectionsSubMenu::__anon3be081e40602(const FName& A, const FName B)
```

Лямбда AST · строки 174–176

```
173 Захват лямбды — []
175 Возвращает A.LexicalLess(B)
```

<a id="sym-176696"></a>

## UObjectMixerEditorListMenuContext::OnTextCommitted

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 186 · function

```
void UObjectMixerEditorListMenuContext::OnTextCommitted(const FText & InText,ETextCommit::Type InCommitType,const FObjectMixerEditorListMenuContextData ContextData)
```

AST · строки 186–192

```
188 Если (InCommitType == ETextCommit::OnEnter)
190   Вызывает AddObjectsToCollection(*InText.ToString(), ContextData)
```

<a id="sym-176697"></a>

## UObjectMixerEditorListMenuContext::OnCollectionMenuEntryCheckStateChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 194 · function

```
void UObjectMixerEditorListMenuContext::OnCollectionMenuEntryCheckStateChanged(const FName Key,const FObjectMixerEditorListMenuContextData ContextData)
```

AST · строки 194–204

```
196 Если (AreAllObjectsInCollection(Key, ContextData))
198   Вызывает RemoveObjectsFromCollection(Key, ContextData)
200 Иначе
202   Вызывает AddObjectsToCollection(Key, ContextData)
```

<a id="sym-176698"></a>

## UObjectMixerEditorListMenuContext::AddObjectsToCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 206 · function

```
void UObjectMixerEditorListMenuContext::AddObjectsToCollection(const FName Key,const FObjectMixerEditorListMenuContextData ContextData)
```

AST · строки 206–222

```
208 Если (const TSharedPtr<FObjectMixerEditorList> List = ContextData.ListModelPtr.Pin())
210   Объявляет — TSet<FSoftObjectPath> ObjectPaths;
212   Перебор — for (const TSharedPtr<ISceneOutlinerTreeItem>& Item : ContextData.SelectedItems)
214     Если (const UObject* Object = FObjectMixerUtils::GetRowObject(Item))
216       Вызывает ObjectPaths.Add(Object)
220   Вызывает List->RequestAddObjectsToCollection(Key, ObjectPaths)
```

<a id="sym-176699"></a>

## UObjectMixerEditorListMenuContext::RemoveObjectsFromCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 224 · function

```
void UObjectMixerEditorListMenuContext::RemoveObjectsFromCollection(const FName Key,const FObjectMixerEditorListMenuContextData ContextData)
```

AST · строки 224–240

```
226 Если (const TSharedPtr<FObjectMixerEditorList> List = ContextData.ListModelPtr.Pin())
228   Объявляет — TSet<FSoftObjectPath> ObjectPaths;
230   Перебор — for (const TSharedPtr<ISceneOutlinerTreeItem>& Item : ContextData.SelectedItems)
232     Если (const UObject* Object = FObjectMixerUtils::GetRowObject(Item))
234       Вызывает ObjectPaths.Add(Object)
238   Вызывает List->RequestRemoveObjectsFromCollection(Key, ObjectPaths)
```

<a id="sym-176700"></a>

## UObjectMixerEditorListMenuContext::AreAllObjectsInCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 242 · function

```
bool UObjectMixerEditorListMenuContext::AreAllObjectsInCollection(const FName Key,const FObjectMixerEditorListMenuContextData ContextData)
```

AST · строки 242–263

```
244 Объявляет — bool bAreAllSelectedObjectsInCollection = false;
246 Если (const TSharedPtr<FObjectMixerEditorList> List = ContextData.ListModelPtr.Pin())
248   Перебор — for (const TSharedPtr<ISceneOutlinerTreeItem>& Item : ContextData.SelectedItems)
250     Если (const UObject* Object = FObjectMixerUtils::GetRowObject(Item))
252       Записывает в bAreAllSelectedObjectsInCollection значение List->IsObjectInCollection(Key, Object)
254       Если (!bAreAllSelectedObjectsInCollection)
256         Возвращает false
262 Возвращает bAreAllSelectedObjectsInCollection
```

<a id="sym-176701"></a>

## UObjectMixerEditorListMenuContext::GetCheckStateForCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 265 · function

```
ECheckBoxState UObjectMixerEditorListMenuContext::GetCheckStateForCollection(const FName Key,const FObjectMixerEditorListMenuContextData ContextData)
```

AST · строки 265–302

```
268 Объявляет — const int32 ItemCount = ContextData.SelectedItems.Num();
269 Объявляет — int32 ItemsInCollection = 0;
270 Объявляет — int32 ItemsNotInCollection = 0;
272 Если (const TSharedPtr<FObjectMixerEditorList> List = ContextData.ListModelPtr.Pin())
274   Перебор — for (const TSharedPtr<ISceneOutlinerTreeItem>& Item : ContextData.SelectedItems)
276     Если (const UObject* Object = FObjectMixerUtils::GetRowObject(Item))
278       Если (List->IsObjectInCollection(Key, Object))
280         Операция — ItemsInCollection++
282       Иначе
284         Операция — ItemsNotInCollection++
290 Объявляет — ECheckBoxState ReturnValue = ECheckBoxState::Undetermined;
292 Если (ItemsInCollection == ItemCount)
294   Записывает в ReturnValue значение ECheckBoxState::Checked
296 Иначе
296   Если (ItemsNotInCollection == ItemCount)
298     Записывает в ReturnValue значение ECheckBoxState::Unchecked
301 Возвращает ReturnValue
```

<a id="sym-176702"></a>

## UObjectMixerEditorListMenuContext::MakeCustomEditMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 304 · function

```
FToolMenuEntry UObjectMixerEditorListMenuContext::MakeCustomEditMenu(const FObjectMixerEditorListMenuContextData & ContextData)
```

AST · строки 304–337

```
306 Объявляет — FToolMenuEntry Entry;
307 Записывает в Entry.Name значение TEXT("ObjectMixerGenericCommands")
308 Записывает в Entry.Type значение EMultiBlockType::Widget
309 Объявляет — FToolMenuEntryWidgetData WidgetData;
310 Записывает в WidgetData.bNoIndent значение true
311 Записывает в WidgetData.bNoPadding значение true
312 Записывает в Entry.WidgetData значение WidgetData
313 Вызывает Entry.MakeCustomWidget.BindLambda( [ContextData](const FToolMenuContext&, const FToolMenuCustomWidgetContext&) { if (TSharedPtr<FObjectMixerEditorList> PinnedList = ContextData.ListModelPtr.Pin()) { // Add options with our mapped command list to an FMenuBuilder FMenuBuilder Builder(true, PinnedList->ObjectMixerElementEditCommands); { Builder.AddMenuEntry( FGenericCommands::Get().Cut); Builder.AddMenuEntry( FGenericCommands::Get().Copy); Builder.AddMenuEntry( FGenericCommands::Get().Paste); Builder.AddMenuEntry( FGenericCommands::Get().Duplicate); Builder.AddMenuEntry( FGenericCommands::Get().Delete); Builder.AddMenuEntry( FGenericCommands::Get().Rename); } return Builder.MakeWidget(); } return SNullWidget::NullWidget; } )
336 Возвращает Entry
```

<a id="sym-176703"></a>

## UObjectMixerEditorListMenuContext::MakeCustomEditMenu::__anon3be081e40702

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 315 · function

```
UObjectMixerEditorListMenuContext::MakeCustomEditMenu::__anon3be081e40702(const FToolMenuContext&, const FToolMenuCustomWidgetContext&)
```

Лямбда AST · строки 315–333

```
314 Захват лямбды — [ContextData]
316 Если (TSharedPtr<FObjectMixerEditorList> PinnedList = ContextData.ListModelPtr.Pin())
319   Объявляет — FMenuBuilder Builder(true, PinnedList->ObjectMixerElementEditCommands);
321   Вызывает Builder.AddMenuEntry( FGenericCommands::Get().Cut)
322   Вызывает Builder.AddMenuEntry( FGenericCommands::Get().Copy)
323   Вызывает Builder.AddMenuEntry( FGenericCommands::Get().Paste)
324   Вызывает Builder.AddMenuEntry( FGenericCommands::Get().Duplicate)
325   Вызывает Builder.AddMenuEntry( FGenericCommands::Get().Delete)
326   Вызывает Builder.AddMenuEntry( FGenericCommands::Get().Rename)
329   Возвращает Builder.MakeWidget()
332 Возвращает SNullWidget::NullWidget
```

<a id="sym-176704"></a>

## UObjectMixerEditorListMenuContext::ReplaceEditSubMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorListMenuContext.cpp, строка 339 · function

```
void UObjectMixerEditorListMenuContext::ReplaceEditSubMenu(const FObjectMixerEditorListMenuContextData & ContextData)
```

AST · строки 339–358

```
341 Если (UToolMenu* EditSubMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorSceneOutliner.ContextMenu.ElementEditActions"))
344   Объявляет — FCustomizedToolMenu* MenuCustomization = EditSubMenu->AddMenuCustomization();
346   Записывает в MenuCustomization->AddEntry(TEXT("Cut"))->Visibility значение ECustomizedToolMenuVisibility::Hidden
347   Записывает в MenuCustomization->AddEntry(TEXT("Copy"))->Visibility значение ECustomizedToolMenuVisibility::Hidden
348   Записывает в MenuCustomization->AddEntry(TEXT("Paste"))->Visibility значение ECustomizedToolMenuVisibility::Hidden
349   Записывает в MenuCustomization->AddEntry(TEXT("Duplicate"))->Visibility значение ECustomizedToolMenuVisibility::Hidden
350   Записывает в MenuCustomization->AddEntry(TEXT("Delete"))->Visibility значение ECustomizedToolMenuVisibility::Hidden
351   Записывает в MenuCustomization->AddEntry(TEXT("Rename"))->Visibility значение ECustomizedToolMenuVisibility::Hidden
356   Вызывает EditSubMenu->AddMenuEntry(NAME_None, MakeCustomEditMenu(ContextData))
```

<a id="sym-176705"></a>

## UObjectMixerEditorUWidget::GetPaletteCategory

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorUWidget.cpp, строка 15 · function

```
const FText UObjectMixerEditorUWidget::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Editor", "Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает LOCTEXT("Editor", "Editor")
```

<a id="sym-176706"></a>

## UObjectMixerEditorUWidget::RebuildWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/ObjectMixerEditorUWidget.cpp, строка 20 · function

```
TSharedRef<SWidget> UObjectMixerEditorUWidget::RebuildWidget()
```

AST · строки 20–47

```
22 Объявляет — TSharedRef<SBorder> Border = SNew(SBorder) .Padding(0.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .BorderImage(FAppStyle::GetBrush("NoBorder")) ;
29 Если (GEditor)
31   Если (!GEditor->IsPlayingSessionInEditor())
33     Объявляет — const TSharedPtr<SWidget> Widget = FObjectMixerEditorModule::Get().MakeObjectMixerDialog(ObjectMixerWidgetUserConfig.DefaultFilterClass);
35     Вызывает Border->SetContent(Widget.IsValid() ? Widget.ToSharedRef() : SNullWidget::NullWidget)
37     Возвращает Border
41 Вызывает Border->SetContent( SNew(STextBlock) .Text(LOCTEXT("EditorWidget", "Editor Only")) )
46 Возвращает Border
```

<a id="sym-176707"></a>

## FCollectionSelectionButtonDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SCollectionSelectionButton.cpp, строка 20 · prototype

```
FCollectionSelectionButtonDragDropOp::DRAG_DROP_OPERATOR_TYPE(FCollectionSelectionButtonDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-176708"></a>

## FCollectionSelectionButtonDragDropOp::New

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SCollectionSelectionButton.cpp, строка 26 · function

```
TSharedRef<FCollectionSelectionButtonDragDropOp> FCollectionSelectionButtonDragDropOp::New(const FName DraggedItem)
```

AST · строки 26–42

```
28 Объявляет — TSharedRef<FCollectionSelectionButtonDragDropOp> Operation = MakeShareable( new FCollectionSelectionButtonDragDropOp());
30 Если (DraggedItem != NAME_None)
32   Записывает в Operation->DraggedItem значение DraggedItem
34   Записывает в Operation->DefaultHoverIcon значение FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.Error")
36   Записывает в Operation->DefaultHoverText значение LOCTEXT("DefaultCollectionButtonHoverText","Drop onto another Collection Button to set a custom order.")
38   Вызывает Operation->Construct()
41 Возвращает Operation
```

<a id="sym-176709"></a>

## SCollectionSelectionButton::Construct

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SCollectionSelectionButton.cpp, строка 45 · function

```
void SCollectionSelectionButton::Construct(const FArguments & InArgs,const TSharedRef<SObjectMixerEditorList> ListWidget,const FName InCollectionName)
```

AST · строки 45–72

```
50 Записывает в ListWidgetPtr значение ListWidget
51 Записывает в CollectionName значение InCollectionName
53 Операция — ChildSlot [ SAssignNew(MenuAnchor, SMenuAnchor) .OnGetMenuContent(this, &SCollectionSelectionButton::GetContextMenu) [ SNew(SBorder) .Padding(FMargin(16, 4)) .BorderImage(this, &SCollectionSelectionButton::GetBorderBrush) .ForegroundColor(this, &SCollectionSelectionButton::GetBorderForeground) [ SAssignNew(EditableTextBlock, SInlineEditableTextBlock) .Style(&FAppStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("InlineEditableTextBlockSmallStyle")) .Text(FText::FromName(CollectionName)) .Visibility(EVisibility::HitTestInvisible) .ColorAndOpacity(FSlateColor::UseForeground()) .OnTextCommitted(this, &SCollectionSelectionButton::OnEditableTextCommitted) ] ] ]
```

<a id="sym-176710"></a>

## SCollectionSelectionButton::GetContextMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SCollectionSelectionButton.cpp, строка 74 · function

```
TSharedRef<SWidget> SCollectionSelectionButton::GetContextMenu() const
```

AST · строки 74–110

```
76 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
78 Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("DeleteCollectionButtonMenuEntry", "Delete '{0}'"), FText::FromName(CollectionName)), LOCTEXT("DeleteCollectionButtonMenuEntryTooltip", "Remove this collection. This operation can be undone."), FGenericCommands::Get().Delete->GetIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { ListWidgetPtr.Pin()->RequestRemoveCollection(CollectionName); })) )
88 Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("DuplicateCollectionButtonMenuEntry", "Duplicate '{0}'"), FText::FromName(CollectionName)), LOCTEXT("DuplicateCollectionButtonMenuEntryTooltip", "Duplicate this collection. This operation can be undone."), FGenericCommands::Get().Duplicate->GetIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { FName DuplicateName = CollectionName; ListWidgetPtr.Pin()->RequestDuplicateCollection(CollectionName, DuplicateName); })) )
99 Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("RenameCollectionButtonMenuEntry", "Rename '{0}'"), FText::FromName(CollectionName)), LOCTEXT("RenameCollectionButtonMenuEntryTooltip", "Rename this collection. This operation can be undone."), FGenericCommands::Get().Rename->GetIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { EditableTextBlock->EnterEditingMode(); })) )
109 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-176711"></a>

## SCollectionSelectionButton::GetContextMenu::__anon1354426c0102

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SCollectionSelectionButton.cpp, строка 83 · function

```
SCollectionSelectionButton::GetContextMenu::__anon1354426c0102()
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [this]
84 Вызывает ListWidgetPtr.Pin()->RequestRemoveCollection(CollectionName)
```

<a id="sym-176712"></a>

## SCollectionSelectionButton::GetContextMenu::__anon1354426c0202

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SCollectionSelectionButton.cpp, строка 93 · function

```
SCollectionSelectionButton::GetContextMenu::__anon1354426c0202()
```

Лямбда AST · строки 93–96

```
92 Захват лямбды — [this]
94 Объявляет — FName DuplicateName = CollectionName;
95 Вызывает ListWidgetPtr.Pin()->RequestDuplicateCollection(CollectionName, DuplicateName)
```

<a id="sym-176713"></a>

## SCollectionSelectionButton::GetContextMenu::__anon1354426c0302

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SCollectionSelectionButton.cpp, строка 104 · function

```
SCollectionSelectionButton::GetContextMenu::__anon1354426c0302()
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [this]
105 Вызывает EditableTextBlock->EnterEditingMode()
```

<a id="sym-176714"></a>

## SCollectionSelectionButton::OnEditableTextCommitted

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SCollectionSelectionButton.cpp, строка 112 · function

```
void SCollectionSelectionButton::OnEditableTextCommitted(const FText & Text,ETextCommit::Type Type)
```

AST · строки 112–119

```
114 Если (Type == ETextCommit::OnEnter)
116   Объявляет — const FName NewCollectionName = *Text.ToString();
117   Вызывает ListWidgetPtr.Pin()->RequestRenameCollection(CollectionName, NewCollectionName)
```

<a id="sym-176715"></a>

## SCollectionSelectionButton::OnMouseButtonDown

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SCollectionSelectionButton.cpp, строка 121 · function

```
FReply SCollectionSelectionButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 121–129

```
123 Записывает в bIsPressed значение true
124 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
126   Возвращает FReply::Handled().DetectDrag( SharedThis(this), EKeys::LeftMouseButton )
128 Возвращает FReply::Handled()
```

<a id="sym-176716"></a>

## SCollectionSelectionButton::OnMouseButtonUp

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SCollectionSelectionButton.cpp, строка 131 · function

```
FReply SCollectionSelectionButton::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 131–146

```
133 Записывает в bIsPressed значение false
134 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
136   Вызывает ListWidgetPtr.Pin()->OnCollectionCheckedStateChanged(!GetIsSelected(), CollectionName)
138 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
140   Если (CollectionName != UObjectMixerEditorSerializedData::AllCollectionName && CollectionName != NAME_None)
142     Вызывает MenuAnchor->SetIsOpen(true)
145 Возвращает FReply::Handled()
```

<a id="sym-176717"></a>

## SCollectionSelectionButton::OnDragDetected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SCollectionSelectionButton.cpp, строка 148 · function

```
FReply SCollectionSelectionButton::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 148–163

```
150 Если (CollectionName != UObjectMixerEditorSerializedData::AllCollectionName && CollectionName != NAME_None)
152   Объявляет — TSharedRef<FCollectionSelectionButtonDragDropOp> OperationFromCollection = FCollectionSelectionButtonDragDropOp::New(CollectionName);
155   Вызывает OperationFromCollection->ResetToDefaultToolTip()
157   Записывает в bDropIsValid значение false
159   Возвращает FReply::Handled().BeginDragDrop(OperationFromCollection)
162 Возвращает FReply::Handled()
```

<a id="sym-176718"></a>

## SCollectionSelectionButton::OnDragEnter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SCollectionSelectionButton.cpp, строка 165 · function

```
void SCollectionSelectionButton::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 165–204

```
167 Если (TSharedPtr<FSceneOutlinerDragDropOp> SceneOutlinerOperation = DragDropEvent.GetOperationAs<FSceneOutlinerDragDropOp>())
169   Если (CollectionName != UObjectMixerEditorSerializedData::AllCollectionName && CollectionName != NAME_None)
171     Вызывает SceneOutlinerOperation->SetToolTip( LOCTEXT("DropRowItemsOntoCollectionButtonCTA","Add selected items to this collection"), FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.OK"))
175     Записывает в bDropIsValid значение true
178 Иначе
178   Если (TSharedPtr<FActorDragDropGraphEdOp> ActorOnlyOperation = DragDropEvent.GetOperationAs<FActorDragDropGraphEdOp>())
180     Если (CollectionName != UObjectMixerEditorSerializedData::AllCollectionName && CollectionName != NAME_None)
182       Вызывает ActorOnlyOperation->SetToolTip( FActorDragDropGraphEdOp::ToolTip_Compatible, LOCTEXT("DropRowActorsOntoCollectionButtonCTA","Add selected actors to this collection"))
186       Записывает в bDropIsValid значение true
189   Иначе
189     Если (TSharedPtr<FCollectionSelectionButtonDragDropOp> OperationFromCollection = DragDropEvent.GetOperationAs<FCollectionSelectionButtonDragDropOp>())
192       Если (CollectionName != UObjectMixerEditorSerializedData::AllCollectionName && CollectionName != NAME_None && CollectionName != OperationFromCollection->DraggedItem)
195         Вызывает OperationFromCollection->SetToolTip( FText::Format( LOCTEXT("DropCollectionButtonOntoCollectionButtonCTA_Format","Reorder {0} before {1}"), FText::FromName(OperationFromCollection->DraggedItem), FText::FromName(CollectionName)), FAppStyle::Get().GetBrush("Graph.ConnectorFeedback.OK"))
201         Записывает в bDropIsValid значение true
```

<a id="sym-176719"></a>

## SCollectionSelectionButton::OnDragLeave

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SCollectionSelectionButton.cpp, строка 206 · function

```
void SCollectionSelectionButton::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 206–226

```
208 Записывает в bIsPressed значение false
209 Записывает в bDropIsValid значение false
211 Если (TSharedPtr<FSceneOutlinerDragDropOp> OperationFromRow = DragDropEvent.GetOperationAs<FSceneOutlinerDragDropOp>())
214   Вызывает OperationFromRow->ResetToDefaultToolTip()
216 Иначе
216   Если (TSharedPtr<FActorDragDropGraphEdOp> ActorOperation = DragDropEvent.GetOperationAs<FActorDragDropGraphEdOp>())
219     Вызывает ActorOperation->ResetToDefaultToolTip()
221   Иначе
221     Если (TSharedPtr<FCollectionSelectionButtonDragDropOp> OperationFromCollection = DragDropEvent.GetOperationAs<FCollectionSelectionButtonDragDropOp>())
224       Вызывает OperationFromCollection->ResetToDefaultToolTip()
```

<a id="sym-176720"></a>

## SCollectionSelectionButton::OnDrop

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SCollectionSelectionButton.cpp, строка 228 · function

```
FReply SCollectionSelectionButton::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 228–290

```
230 Записывает в bIsPressed значение false
231 Записывает в bDropIsValid значение false
233 Если (TSharedPtr<FSceneOutlinerDragDropOp> OperationFromRow = DragDropEvent.GetOperationAs<FSceneOutlinerDragDropOp>())
236   Если (CollectionName != UObjectMixerEditorSerializedData::AllCollectionName && CollectionName != NAME_None)
238     Если (const TSharedPtr<FObjectMixerEditorList> ListModel = ListWidgetPtr.Pin()->GetListModelPtr().Pin())
240       Объявляет — TSet<FSoftObjectPath> ObjectPaths;
242       Перебор — for (TWeakObjectPtr<AActor> Item : OperationFromRow->GetSubOp<FActorDragDropOp>()->Actors)
244         Если (Item.IsValid())
246           Вызывает ObjectPaths.Add(Item.Get())
250       Вызывает ListModel->RequestAddObjectsToCollection(CollectionName, ObjectPaths)
254 Иначе
254   Если (TSharedPtr<FActorDragDropGraphEdOp> ActorOperation = DragDropEvent.GetOperationAs<FActorDragDropGraphEdOp>())
257     Если (CollectionName != UObjectMixerEditorSerializedData::AllCollectionName && CollectionName != NAME_None)
259       Если (const TSharedPtr<FObjectMixerEditorList> ListModel = ListWidgetPtr.Pin()->GetListModelPtr().Pin())
261         Объявляет — TSet<FSoftObjectPath> ObjectPaths;
263         Перебор — for (TWeakObjectPtr<AActor> Item : ActorOperation->Actors)
265           Если (Item.IsValid())
267             Вызывает ObjectPaths.Add(Item.Get())
271         Вызывает ListModel->RequestAddObjectsToCollection(CollectionName, ObjectPaths)
275   Иначе
275     Если (TSharedPtr<FCollectionSelectionButtonDragDropOp> OperationFromCollection = DragDropEvent.GetOperationAs<FCollectionSelectionButtonDragDropOp>())
278       Если (CollectionName != UObjectMixerEditorSerializedData::AllCollectionName && CollectionName != NAME_None && CollectionName != OperationFromCollection->DraggedItem)
281         Если (const TSharedPtr<FObjectMixerEditorList> ListModel = ListWidgetPtr.Pin()->GetListModelPtr().Pin())
283           Вызывает ListModel->RequestReorderCollection( OperationFromCollection->DraggedItem, CollectionName)
289 Возвращает FReply::Handled()
```

<a id="sym-176721"></a>

## SCollectionSelectionButton::GetBorderBrush

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SCollectionSelectionButton.cpp, строка 292 · function

```
const FSlateBrush * SCollectionSelectionButton::GetBorderBrush() const
```

AST · строки 292–319

```
294 Если (GetIsSelected())
296   Если (bIsPressed)
298     Возвращает &CheckedPressedImage
300   Иначе
300     Если (IsHovered())
302       Возвращает &CheckedHoveredImage
305   Возвращает &CheckedImage
308 Если (bIsPressed)
310   Возвращает &UncheckedPressedImage
312 Иначе
312   Если (IsHovered())
314     Возвращает &UncheckedHoveredImage
317 Возвращает &UncheckedImage
```

<a id="sym-176722"></a>

## SCollectionSelectionButton::GetBorderForeground

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SCollectionSelectionButton.cpp, строка 321 · function

```
FSlateColor SCollectionSelectionButton::GetBorderForeground() const
```

AST · строки 321–329

```
323 Если (GetIsSelected() || bIsPressed || IsHovered())
325   Возвращает FStyleColors::White
328 Возвращает FStyleColors::Foreground
```

<a id="sym-176723"></a>

## SCollectionSelectionButton::GetIsSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SCollectionSelectionButton.cpp, строка 331 · function

```
bool SCollectionSelectionButton::GetIsSelected() const
```

AST · строки 331–334

```
333 Возвращает ListWidgetPtr.Pin()->IsCollectionSelected(CollectionName)
```

<a id="sym-176724"></a>

## UE::ObjectMixer::CreateKey

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SInlinePropertyCellWidget.cpp, строка 24 · function

```
void UE::ObjectMixer::CreateKey(UObject * InObject,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 24–41

```
26 Если (!IsValid(InObject) || !InPropertyHandle.IsValid() || !InPropertyHandle->IsValidHandle())
28   Завершает вызов без значения
31 Перебор — for (TWeakPtr<ISequencer> Sequencer : FObjectMixerEditorModule::Get().GetSequencers())
33   Если (!Sequencer.IsValid())
35     Переходит к следующей итерации — continue;
38   Объявляет — const FKeyPropertyParams KeyPropertyParams({InObject}, *InPropertyHandle, ESequencerKeyMode::ManualKeyForced);
39   Вызывает Sequencer.Pin()->KeyProperty(KeyPropertyParams)
```

<a id="sym-176725"></a>

## SInlinePropertyCellWidget::Construct

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SInlinePropertyCellWidget.cpp, строка 44 · function

```
void SInlinePropertyCellWidget::Construct(const FArguments & InArgs,const FName InColumnName,const TSharedRef<ISceneOutlinerTreeItem> RowPtr)
```

AST · строки 44–108

```
47 Объявляет — const bool bGetHybridComponent = true;
48 Объявляет — UObject* ObjectRef = FObjectMixerUtils::GetRowObject(RowPtr, bGetHybridComponent);
49 Если (!ObjectRef || InColumnName.IsEqual(NAME_None))
51   Завершает вызов без значения
54 Записывает в ColumnName значение InColumnName
55 Записывает в WeakRowPtr значение RowPtr
57 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
58 Объявляет — FSinglePropertyParams Params;
59 Записывает в Params.NamePlacement значение EPropertyNamePlacement::Hidden
61 Объявляет — const TSharedPtr<ISinglePropertyView> SinglePropertyView = PropertyEditorModule.CreateSingleProperty(ObjectRef, InColumnName, Params );
65 Если (SinglePropertyView)
67   Объявляет — const TSharedPtr<IPropertyHandle> Handle = SinglePropertyView->GetPropertyHandle();
69   Если (Handle && Handle->IsValidHandle())
71     Вызывает FObjectMixerUtils::GetRowData(RowPtr)->PropertyNamesToHandles.Add(InColumnName, Handle)
74     Если (InArgs._OnPropertyValueChanged.IsBound())
76       Вызывает Handle->SetOnPropertyValueChangedWithData(InArgs._OnPropertyValueChanged)
77       Вызывает Handle->SetOnChildPropertyValueChangedWithData(InArgs._OnPropertyValueChanged)
80     Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SinglePropertyView.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSimpleButton) .ToolTipText(LOCTEXT("CreateKeyToolTip", "Add a keyframe for this property.")) .OnClicked_Lambda([ObjectRef, Handle]() { UE::ObjectMixer::CreateKey(ObjectRef, Handle); return FReply::Handled(); }) .Visibility(FObjectMixerEditorModule::Get().GetSequencers().Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed) .Icon(FAppStyle::Get().GetBrush("Sequencer.AddKey.Details")) ] ]
```

<a id="sym-176726"></a>

## SInlinePropertyCellWidget::Construct::__anonda3c16e60102

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SInlinePropertyCellWidget.cpp, строка 98 · function

```
SInlinePropertyCellWidget::Construct::__anonda3c16e60102()
```

Лямбда AST · строки 98–101

```
97 Захват лямбды — [ObjectRef, Handle]
99 Вызывает UE::ObjectMixer::CreateKey(ObjectRef, Handle)
100 Возвращает FReply::Handled()
```

<a id="sym-176727"></a>

## SInlinePropertyCellWidget::OnMouseButtonUp

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SInlinePropertyCellWidget.cpp, строка 110 · function

```
FReply SInlinePropertyCellWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 110–118

```
112 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
114   Возвращает MakePropertyContextMenu(MouseEvent)
117 Возвращает SCompoundWidget::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-176728"></a>

## SInlinePropertyCellWidget::MakePropertyContextMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SInlinePropertyCellWidget.cpp, строка 120 · function

```
FReply SInlinePropertyCellWidget::MakePropertyContextMenu(const FPointerEvent & MouseEvent)
```

AST · строки 120–157

```
122 Объявляет — FMenuBuilder MenuBuilder(true, nullptr, nullptr, true);
124 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyProperty", "Copy"), LOCTEXT("CopyProperty_ToolTip", "Copy this property value"), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), FExecuteAction::CreateRaw(this, &SInlinePropertyCellWidget::CopyPropertyValue))
130 Объявляет — FUIAction PasteAction = FUIAction( FExecuteAction::CreateRaw(this, &SInlinePropertyCellWidget::PastePropertyValue), FCanExecuteAction::CreateRaw(this, &SInlinePropertyCellWidget::CanPaste) ) ;
137 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PasteProperty", "Paste"), LOCTEXT("PasteProperty_ToolTip", "Paste the copied value here"), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Paste"), PasteAction)
143 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyPropertyDisplayName", "Copy Display Name"), LOCTEXT("CopyPropertyDisplayName_ToolTip", "Copy this property display name"), FSlateIcon(FCoreStyle::Get().GetStyleSetName(), "GenericCommands.Copy"), FExecuteAction::CreateRaw(this, &SInlinePropertyCellWidget::CopyPropertyName))
149 Объявляет — const FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
151 Вызывает FSlateApplication::Get().PushMenu( AsShared(), WidgetPath, MenuBuilder.MakeWidget(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect::ContextMenu )
156 Возвращает FReply::Handled()
```

<a id="sym-176729"></a>

## SInlinePropertyCellWidget::CopyPropertyValue

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SInlinePropertyCellWidget.cpp, строка 159 · function

```
void SInlinePropertyCellWidget::CopyPropertyValue() const
```

AST · строки 159–173

```
161 Вызывает check(WeakRowPtr.IsValid())
163 Объявляет — const TWeakPtr<IPropertyHandle>* PropertyHandle = FObjectMixerUtils::GetRowData(WeakRowPtr.Pin())->PropertyNamesToHandles.Find(ColumnName);
164 Если (PropertyHandle && PropertyHandle->IsValid())
166   Объявляет — FString Value;
167   Объявляет — const TSharedPtr<IPropertyHandle> PinnedHandle = PropertyHandle->Pin();
168   Если (PinnedHandle->GetValueAsFormattedString(Value, PPF_Copy) == FPropertyAccess::Success)
170     Вызывает FPlatformApplicationMisc::ClipboardCopy(*Value)
```

<a id="sym-176730"></a>

## SInlinePropertyCellWidget::PastePropertyValue

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SInlinePropertyCellWidget.cpp, строка 175 · function

```
void SInlinePropertyCellWidget::PastePropertyValue() const
```

AST · строки 175–187

```
177 Вызывает check(WeakRowPtr.IsValid())
179 Объявляет — FString ClipboardContent;
180 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
182 Объявляет — const TWeakPtr<IPropertyHandle>* PropertyHandle = FObjectMixerUtils::GetRowData(WeakRowPtr.Pin())->PropertyNamesToHandles.Find(ColumnName);
183 Если (!ClipboardContent.IsEmpty() && PropertyHandle && PropertyHandle->IsValid())
185   Вызывает (*PropertyHandle).Pin()->SetValueFromFormattedString(ClipboardContent, EPropertyValueSetFlags::InstanceObjects)
```

<a id="sym-176731"></a>

## SInlinePropertyCellWidget::CanPaste

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SInlinePropertyCellWidget.cpp, строка 189 · function

```
bool SInlinePropertyCellWidget::CanPaste() const
```

AST · строки 189–206

```
191 Вызывает check(WeakRowPtr.IsValid())
193 Объявляет — FString ClipboardContent;
195 Объявляет — const TWeakPtr<IPropertyHandle>* PropertyHandle = FObjectMixerUtils::GetRowData(WeakRowPtr.Pin())->PropertyNamesToHandles.Find(ColumnName);
196 Если (PropertyHandle && PropertyHandle->IsValid())
198   Если ((*PropertyHandle).Pin()->IsEditConst())
200     Возвращает false
204 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
205 Возвращает !ClipboardContent.IsEmpty()
```

<a id="sym-176732"></a>

## SInlinePropertyCellWidget::CopyPropertyName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SInlinePropertyCellWidget.cpp, строка 208 · function

```
void SInlinePropertyCellWidget::CopyPropertyName() const
```

AST · строки 208–221

```
210 Вызывает check(WeakRowPtr.IsValid())
212 Объявляет — const TWeakPtr<IPropertyHandle>* PropertyHandle = FObjectMixerUtils::GetRowData(WeakRowPtr.Pin())->PropertyNamesToHandles.Find(ColumnName);
213 Если (PropertyHandle && PropertyHandle->IsValid())
215   Объявляет — const FString Value = (*PropertyHandle).Pin()->GetPropertyDisplayName().ToString();
216   Если (!Value.IsEmpty())
218     Вызывает FPlatformApplicationMisc::ClipboardCopy(*Value)
```

<a id="sym-176733"></a>

## SObjectMixerPlacementAssetMenuEntry::Construct

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SObjectMixerPlacementAssetMenuEntry.cpp, строка 17 · function

```
void SObjectMixerPlacementAssetMenuEntry::Construct(const FArguments & InArgs,const TSharedPtr<const FPlaceableItem> & InItem)
```

AST · строки 17–120

```
19 Записывает в bIsPressed значение false
21 Вызывает check(InItem.IsValid())
23 Записывает в Item значение InItem
25 Записывает в AssetImage значение nullptr
27 Объявляет — TSharedPtr< SHorizontalBox > ActorType = SNew( SHorizontalBox );
29 Объявляет — const bool bIsClass = Item->AssetData.GetClass() == UClass::StaticClass();
30 Объявляет — const bool bIsActor = bIsClass ? CastChecked<UClass>(Item->AssetData.GetAsset())->IsChildOf(AActor::StaticClass()) : false;
32 Объявляет — AActor* DefaultActor = nullptr;
33 Если (Item->Factory != nullptr)
35   Записывает в DefaultActor значение Item->Factory->GetDefaultActor(Item->AssetData)
37 Иначе
37   Если (bIsActor)
39     Записывает в DefaultActor значение CastChecked<AActor>(CastChecked<UClass>(Item->AssetData.GetAsset())->GetDefaultObject(false))
42 Объявляет — UClass* DocClass = nullptr;
43 Объявляет — TSharedPtr<IToolTip> AssetEntryToolTip;
44 Если (DefaultActor != nullptr)
46   Записывает в DocClass значение DefaultActor->GetClass()
47   Записывает в AssetEntryToolTip значение FEditorClassUtils::GetTooltip(DefaultActor->GetClass())
50 Если (!AssetEntryToolTip.IsValid())
52   Записывает в AssetEntryToolTip значение FSlateApplicationBase::Get().MakeToolTip(Item->DisplayName)
55 Объявляет — const FButtonStyle& ButtonStyle = FAppStyle::Get().GetWidgetStyle<FButtonStyle>( "Menu.Button" );
56 Объявляет — const float MenuIconSize = FAppStyle::Get().GetFloat("Menu.MenuIconSize");
58 Записывает в Style значение &ButtonStyle
61 Объявляет — TSharedRef<SWidget> DocWidget = SNew(SSpacer);
62 Если (DocClass != NULL)
64   Записывает в DocWidget значение FEditorClassUtils::GetDocumentationLinkWidget(DocClass)
65   Вызывает DocWidget->SetCursor( EMouseCursor::Default )
68 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage( this, &SObjectMixerPlacementAssetMenuEntry::GetBorder ) .Cursor( EMouseCursor::GrabHand ) .ToolTip( AssetEntryToolTip ) .Padding(FMargin(5.f, 3.f, 5.f, 3.f)) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .Padding(10.0f, 0.f, 10.f, 0.0f) .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(MenuIconSize) .HeightOverride(MenuIconSize) [ SNew(SImage) .Image(this, &SObjectMixerPlacementAssetMenuEntry::GetIcon) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(1.f, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew( STextBlock ) .ColorAndOpacity(FSlateColor::UseForeground()) .Text( Item->DisplayName ) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FAppStyle::Get().GetBrush("Icons.DragHandle")) ] ] ]
```

<a id="sym-176734"></a>

## SObjectMixerPlacementAssetMenuEntry::GetIcon

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SObjectMixerPlacementAssetMenuEntry.cpp, строка 123 · function

```
const FSlateBrush * SObjectMixerPlacementAssetMenuEntry::GetIcon() const
```

AST · строки 123–141

```
126 Если (AssetImage != nullptr)
128   Возвращает AssetImage
131 Если (Item->ClassIconBrushOverride != NAME_None)
133   Записывает в AssetImage значение FSlateIconFinder::FindCustomIconBrushForClass(nullptr, TEXT("ClassIcon"), Item->ClassIconBrushOverride)
135 Иначе
137   Записывает в AssetImage значение FSlateIconFinder::FindIconBrushForClass(FClassIconFinder::GetIconClassForAssetData(Item->AssetData))
140 Возвращает AssetImage
```

<a id="sym-176735"></a>

## SObjectMixerPlacementAssetMenuEntry::OnMouseButtonDown

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SObjectMixerPlacementAssetMenuEntry.cpp, строка 144 · function

```
FReply SObjectMixerPlacementAssetMenuEntry::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 144–154

```
146 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
148   Записывает в bIsPressed значение true
150   Возвращает FReply::Handled().DetectDrag( SharedThis( this ), MouseEvent.GetEffectingButton() )
153 Возвращает FReply::Unhandled()
```

<a id="sym-176736"></a>

## SObjectMixerPlacementAssetMenuEntry::OnMouseButtonUp

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SObjectMixerPlacementAssetMenuEntry.cpp, строка 156 · function

```
FReply SObjectMixerPlacementAssetMenuEntry::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 156–195

```
158 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
160   Записывает в bIsPressed значение false
162   Объявляет — AActor* NewActor = nullptr;
163   Объявляет — UActorFactory* Factory = Item->Factory;
164   Если (!Item->Factory)
167     Объявляет — UClass* AssetClass = Item->AssetData.GetClass();
168     Если (AssetClass)
170       Объявляет — UObject* ClassObject = AssetClass->GetDefaultObject();
171       Вызывает FActorFactoryAssetProxy::GetFactoryForAssetObject(ClassObject)
174   Записывает в NewActor значение FLevelEditorActionCallbacks::AddActor(Factory, Item->AssetData, nullptr)
175   Если (NewActor && GCurrentLevelEditingViewportClient)
177     Вызывает GEditor->MoveActorInFrontOfCamera(*NewActor, GCurrentLevelEditingViewportClient->GetViewLocation(), GCurrentLevelEditingViewportClient->GetViewRotation().Vector() )
183   Если (!MouseEvent.IsControlDown())
185     Вызывает FSlateApplication::Get().DismissAllMenus()
188   Вызывает GEditor->SelectNone(true, true, false)
189   Вызывает GEditor->SelectActor(NewActor, true, true)
191   Возвращает FReply::Handled()
194 Возвращает FReply::Unhandled()
```

<a id="sym-176737"></a>

## SObjectMixerPlacementAssetMenuEntry::OnDragDetected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SObjectMixerPlacementAssetMenuEntry.cpp, строка 197 · function

```
FReply SObjectMixerPlacementAssetMenuEntry::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 197–217

```
199 Записывает в bIsPressed значение false
201 Если (FEditorDelegates::OnAssetDragStarted.IsBound())
203   Объявляет — TArray<FAssetData> DraggedAssetDatas;
204   Вызывает DraggedAssetDatas.Add( Item->AssetData )
205   Вызывает FEditorDelegates::OnAssetDragStarted.Broadcast( DraggedAssetDatas, Item->Factory )
206   Возвращает FReply::Handled()
209 Если ( MouseEvent.IsMouseButtonDown( EKeys::LeftMouseButton ) )
211   Возвращает FReply::Handled().BeginDragDrop(FAssetDragDropOp::New(Item->AssetData, Item->Factory))
213 Иначе
215   Возвращает FReply::Handled()
```

<a id="sym-176738"></a>

## SObjectMixerPlacementAssetMenuEntry::IsPressed

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SObjectMixerPlacementAssetMenuEntry.cpp, строка 219 · function

```
bool SObjectMixerPlacementAssetMenuEntry::IsPressed() const
```

AST · строки 219–222

```
221 Возвращает bIsPressed
```

<a id="sym-176739"></a>

## SObjectMixerPlacementAssetMenuEntry::GetBorder

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SObjectMixerPlacementAssetMenuEntry.cpp, строка 224 · function

```
const FSlateBrush * SObjectMixerPlacementAssetMenuEntry::GetBorder() const
```

AST · строки 224–238

```
226 Если ( IsPressed() )
228   Возвращает &(Style->Pressed)
230 Иначе
230   Если ( IsHovered() )
232     Возвращает &(Style->Hovered)
234   Иначе
236     Возвращает &(Style->Normal)
```

<a id="sym-176740"></a>

## SObjectMixerPlacementAssetMenuEntry::GetForegroundColor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SObjectMixerPlacementAssetMenuEntry.cpp, строка 240 · function

```
FSlateColor SObjectMixerPlacementAssetMenuEntry::GetForegroundColor() const
```

AST · строки 240–254

```
242 Если (IsPressed())
244   Возвращает Style->PressedForeground
246 Иначе
246   Если (IsHovered())
248     Возвращает Style->HoveredForeground
250   Иначе
252     Возвращает Style->NormalForeground
```

<a id="sym-176741"></a>

## SObjectMixerPlacementAssetMenuEntry::SLATE_BEGIN_ARGS

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SObjectMixerPlacementAssetMenuEntry.h, строка 13 · function

```
SObjectMixerPlacementAssetMenuEntry::SLATE_BEGIN_ARGS(SObjectMixerPlacementAssetMenuEntry)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-176742"></a>

## SObjectMixerPlacementAssetMenuEntry::SLATE_END_ARGS

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SObjectMixerPlacementAssetMenuEntry.h, строка 14 · prototype

```
SObjectMixerPlacementAssetMenuEntry::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-176743"></a>

## SObjectMixerPlacementAssetMenuEntry::OnMouseButtonDown

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SObjectMixerPlacementAssetMenuEntry.h, строка 18 · prototype

```
FReply SObjectMixerPlacementAssetMenuEntry::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0177.md#sym-176735)

<a id="sym-176744"></a>

## SObjectMixerPlacementAssetMenuEntry::OnMouseButtonUp

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SObjectMixerPlacementAssetMenuEntry.h, строка 19 · prototype

```
FReply SObjectMixerPlacementAssetMenuEntry::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0177.md#sym-176736)

<a id="sym-176745"></a>

## SObjectMixerPlacementAssetMenuEntry::OnDragDetected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SObjectMixerPlacementAssetMenuEntry.h, строка 20 · prototype

```
FReply SObjectMixerPlacementAssetMenuEntry::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0177.md#sym-176737)

<a id="sym-176746"></a>

## SObjectMixerPlacementAssetMenuEntry::IsPressed

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SObjectMixerPlacementAssetMenuEntry.h, строка 22 · prototype

```
bool SObjectMixerPlacementAssetMenuEntry::IsPressed() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176738)

<a id="sym-176747"></a>

## SObjectMixerPlacementAssetMenuEntry::GetForegroundColor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SObjectMixerPlacementAssetMenuEntry.h, строка 26 · prototype

```
FSlateColor SObjectMixerPlacementAssetMenuEntry::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176740)

<a id="sym-176748"></a>

## SObjectMixerPlacementAssetMenuEntry::GetBorder

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SObjectMixerPlacementAssetMenuEntry.h, строка 29 · prototype

```
const FSlateBrush * SObjectMixerPlacementAssetMenuEntry::GetBorder() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176739)

<a id="sym-176749"></a>

## SObjectMixerPlacementAssetMenuEntry::GetIcon

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Private/Views/Widgets/SObjectMixerPlacementAssetMenuEntry.h, строка 30 · prototype

```
const FSlateBrush * SObjectMixerPlacementAssetMenuEntry::GetIcon() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176734)

<a id="sym-176750"></a>

## UObjectMixerObjectFilter::UObjectMixerObjectFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 59 · prototype

```
UObjectMixerObjectFilter::UObjectMixerObjectFilter()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-176751"></a>

## UObjectMixerObjectFilter::PostCDOCompiled

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 62 · prototype

```
UE_API void UObjectMixerObjectFilter::PostCDOCompiled(const FPostCDOCompiledContext & Context)
```

[Разбор связанной реализации](symbols-0177.md#sym-176140)

Комментарий исходника

```
Begin UObject overrides
```

<a id="sym-176752"></a>

## UObjectMixerObjectFilter::GetObjectClassesToFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 71 · function

```
TSet<UClass * > UObjectMixerObjectFilter::GetObjectClassesToFilter() const
```

AST · строки 71–71

```
71 Возвращает {}
```

<a id="sym-176753"></a>

## UObjectMixerObjectFilter::GetObjectClassesToPlace

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 78 · function

```
TSet<TSubclassOf<AActor>> UObjectMixerObjectFilter::GetObjectClassesToPlace() const
```

AST · строки 78–78

```
78 Возвращает {}
```

<a id="sym-176754"></a>

## UObjectMixerObjectFilter::GetShowTransientObjects

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 83 · prototype

```
UE_API bool UObjectMixerObjectFilter::GetShowTransientObjects() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176141)

Комментарий исходника

```
Determines if transient objects (such as Sequencer Spawnables) should be shown in the list. False by default.
```

<a id="sym-176755"></a>

## UObjectMixerObjectFilter::ShouldAllowHybridRows

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 88 · prototype

```
UE_API bool UObjectMixerObjectFilter::ShouldAllowHybridRows() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176142)

Комментарий исходника

```
Determines if hybrid rows should be used when enabled in user settings. True by default.
```

<a id="sym-176756"></a>

## UObjectMixerObjectFilter::ShouldAllowColumnCustomizationByUser

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 93 · prototype

```
UE_API bool UObjectMixerObjectFilter::ShouldAllowColumnCustomizationByUser() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176143)

Комментарий исходника

```
Determines if the user should be able to change which columns are displayed. True by default.
```

<a id="sym-176757"></a>

## UObjectMixerObjectFilter::GetColumnsToShowByDefault

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 100 · prototype

```
UE_API TSet<FName> UObjectMixerObjectFilter::GetColumnsToShowByDefault() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176144)

Комментарий исходника

```
Specify a list of property names corresponding to columns you want to show by default.
For example, you can specify "Intensity" and "LightColor" to show only those property columns by default in the UI.
Columns not specified will not be shown by default but can be enabled by the user in the UI.
```

<a id="sym-176758"></a>

## UObjectMixerObjectFilter::GetColumnsToExclude

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 107 · prototype

```
UE_API TSet<FName> UObjectMixerObjectFilter::GetColumnsToExclude() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176145)

Комментарий исходника

```
Specify a list of property names corresponding to columns you don't want to ever show.
For example, you can specify "Intensity" and "LightColor" to ensure that they can't be enabled or shown in the UI.
Columns not specified can be enabled by the user in the UI.
```

<a id="sym-176759"></a>

## UObjectMixerObjectFilter::GetForceAddedColumns

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 119 · function

```
TSet<FName> UObjectMixerObjectFilter::GetForceAddedColumns() const
```

AST · строки 119–119

```
119 Возвращает {}
```

<a id="sym-176760"></a>

## UObjectMixerObjectFilter::GetObjectMixerPropertyInheritanceInclusionOptions

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 126 · prototype

```
UE_API EObjectMixerInheritanceInclusionOptions UObjectMixerObjectFilter::GetObjectMixerPropertyInheritanceInclusionOptions() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176146)

Комментарий исходника

```
Specify whether we should return only the properties of the specified classes or the properties of parent and child classes.
Defaults to 'None' which only considers the properties of the specified classes.
If you're not seeing all the properties you expected, try overloading this function.
```

<a id="sym-176761"></a>

## UObjectMixerObjectFilter::GetObjectMixerPlacementClassInclusionOptions

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 132 · prototype

```
UE_API EObjectMixerInheritanceInclusionOptions UObjectMixerObjectFilter::GetObjectMixerPlacementClassInclusionOptions() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176147)

Комментарий исходника

```
Specify whether we should return only the specified classes or the parent and child classes in placement mode.
Defaults to 'None' which only considers the specified classes.
```

<a id="sym-176762"></a>

## UObjectMixerObjectFilter::ShouldIncludeUnsupportedProperties

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 138 · prototype

```
UE_API bool UObjectMixerObjectFilter::ShouldIncludeUnsupportedProperties() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176148)

Комментарий исходника

```
If true, properties that are not visible in the details panel and properties not supported by SSingleProperty will be selectable.
Defaults to false.
```

<a id="sym-176763"></a>

## UObjectMixerObjectFilter::GetPropertiesThatRequireListRefresh

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 144 · prototype

```
UE_API TSet<FName> UObjectMixerObjectFilter::GetPropertiesThatRequireListRefresh() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176149)

Комментарий исходника

```
If a property is changed that has a name found in this set, the panel will be refreshed.
Add a property name to this list if you expect the list to change in some way after changing that property.
```

<a id="sym-176764"></a>

## UObjectMixerObjectFilter::FindAssociatedActors

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 149 · prototype

```
UE_API TArray<AActor * > UObjectMixerObjectFilter::FindAssociatedActors(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176150)

Комментарий исходника

```
Fills OutAssociatedActors with additional actors to include as children in the ObjectMixer hierarchy for the given actor.
```

<a id="sym-176765"></a>

## UObjectMixerObjectFilter::IsActorAssociated

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 155 · prototype

```
UE_API bool UObjectMixerObjectFilter::IsActorAssociated(AActor * Actor,AActor * AssociatedActor) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176151)

Комментарий исходника

```
Returns true if AssociatedActor is associated with Actor.
This should return true if the actor would be included in FindAssociatedActors, but is a separate function to avoid allocating an array every time.
```

<a id="sym-176766"></a>

## UObjectMixerObjectFilter::GetActorSubObjects

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 160 · prototype

```
UE_API TArray<FObjectMixerEditorActorSubObject> UObjectMixerObjectFilter::GetActorSubObjects(AActor * InActor) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176152)

Комментарий исходника

```
Gets a list of subobjects to add to the outliner under the specified actor
```

<a id="sym-176767"></a>

## UObjectMixerObjectFilter::HasCustomDropHandling

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 165 · prototype

```
UE_API bool UObjectMixerObjectFilter::HasCustomDropHandling(const ISceneOutlinerTreeItem & DropTarget) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176153)

Комментарий исходника

```
Returns true if the given tree item should override the Object Mixer's standard handling for drop operations (ValidateDrop/OnDrop)
```

<a id="sym-176768"></a>

## UObjectMixerObjectFilter::ValidateDrop

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 168 · prototype

```
UE_API FSceneOutlinerDragValidationInfo UObjectMixerObjectFilter::ValidateDrop(const ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176154)

Комментарий исходника

```
Test whether the specified payload can be dropped onto a tree item
```

<a id="sym-176769"></a>

## UObjectMixerObjectFilter::OnDrop

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 171 · prototype

```
UE_API void UObjectMixerObjectFilter::OnDrop(ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176155)

Комментарий исходника

```
Called when a payload is dropped onto a target
```

<a id="sym-176770"></a>

## UObjectMixerObjectFilter::OnContextMenuContextCreated

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 174 · function

```
void UObjectMixerObjectFilter::OnContextMenuContextCreated(FToolMenuContext & Context) const
```

AST · строки 174–174

```
174 Пустое тело функции.
```

<a id="sym-176771"></a>

## UObjectMixerObjectFilter::GetParentAndChildClassesFromSpecifiedClasses

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 176 · prototype

```
UE_API TSet<UClass * > UObjectMixerObjectFilter::GetParentAndChildClassesFromSpecifiedClasses(const TSet<UClass * > & InSpecifiedClasses,EObjectMixerInheritanceInclusionOptions Options)
```

[Разбор связанной реализации](symbols-0177.md#sym-176156)

<a id="sym-176772"></a>

## UObjectMixerObjectFilter::GetParentAndChildClassesFromSpecifiedClasses

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 179 · prototype

```
UE_API TSet<UClass * > UObjectMixerObjectFilter::GetParentAndChildClassesFromSpecifiedClasses(const TSet<TSubclassOf<AActor>> & InSpecifiedClasses,EObjectMixerInheritanceInclusionOptions Options)
```

[Разбор связанной реализации](symbols-0177.md#sym-176158)

<a id="sym-176773"></a>

## UObjectMixerBlueprintObjectFilter::GetObjectClassesToFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 200 · prototype

```
UE_API TSet<UClass * > UObjectMixerBlueprintObjectFilter::GetObjectClassesToFilter() const
```

Явное объявление · строки 200–200

```
200 Событие UObjectMixerBlueprintObjectFilter::GetObjectClassesToFilter допускает переопределение в Blueprint. Нативная точка реализации — GetObjectClassesToFilter_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0177.md#sym-176774)

<a id="sym-176774"></a>

## UObjectMixerBlueprintObjectFilter::GetObjectClassesToFilter_Implementation

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 202 · function

```
TSet<UClass * > UObjectMixerBlueprintObjectFilter::GetObjectClassesToFilter_Implementation() const
```

Возвращает результат Super::GetObjectClassesToFilter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает Super::GetObjectClassesToFilter()
```

<a id="sym-176775"></a>

## UObjectMixerBlueprintObjectFilter::GetObjectClassesToPlace

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 213 · prototype

```
UE_API TSet<TSubclassOf<AActor>> UObjectMixerBlueprintObjectFilter::GetObjectClassesToPlace() const
```

Явное объявление · строки 213–213

```
213 Событие UObjectMixerBlueprintObjectFilter::GetObjectClassesToPlace допускает переопределение в Blueprint. Нативная точка реализации — GetObjectClassesToPlace_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0177.md#sym-176776)

<a id="sym-176776"></a>

## UObjectMixerBlueprintObjectFilter::GetObjectClassesToPlace_Implementation

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 215 · function

```
TSet<TSubclassOf<AActor>> UObjectMixerBlueprintObjectFilter::GetObjectClassesToPlace_Implementation() const
```

Возвращает результат Super::GetObjectClassesToPlace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает Super::GetObjectClassesToPlace()
```

<a id="sym-176777"></a>

## UObjectMixerBlueprintObjectFilter::GetShowTransientObjects

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 224 · prototype

```
UE_API bool UObjectMixerBlueprintObjectFilter::GetShowTransientObjects() const
```

Явное объявление · строки 224–224

```
224 Событие UObjectMixerBlueprintObjectFilter::GetShowTransientObjects допускает переопределение в Blueprint. Нативная точка реализации — GetShowTransientObjects_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0177.md#sym-176778)

<a id="sym-176778"></a>

## UObjectMixerBlueprintObjectFilter::GetShowTransientObjects_Implementation

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 226 · function

```
bool UObjectMixerBlueprintObjectFilter::GetShowTransientObjects_Implementation() const
```

Возвращает результат Super::GetShowTransientObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает Super::GetShowTransientObjects()
```

<a id="sym-176779"></a>

## UObjectMixerBlueprintObjectFilter::GetColumnsToShowByDefault

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 237 · prototype

```
UE_API TSet<FName> UObjectMixerBlueprintObjectFilter::GetColumnsToShowByDefault() const
```

Явное объявление · строки 237–237

```
237 Событие UObjectMixerBlueprintObjectFilter::GetColumnsToShowByDefault допускает переопределение в Blueprint. Нативная точка реализации — GetColumnsToShowByDefault_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0177.md#sym-176780)

<a id="sym-176780"></a>

## UObjectMixerBlueprintObjectFilter::GetColumnsToShowByDefault_Implementation

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 239 · function

```
TSet<FName> UObjectMixerBlueprintObjectFilter::GetColumnsToShowByDefault_Implementation() const
```

Возвращает результат Super::GetColumnsToShowByDefault без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает Super::GetColumnsToShowByDefault()
```

<a id="sym-176781"></a>

## UObjectMixerBlueprintObjectFilter::GetColumnsToExclude

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 250 · prototype

```
UE_API TSet<FName> UObjectMixerBlueprintObjectFilter::GetColumnsToExclude() const
```

Явное объявление · строки 250–250

```
250 Событие UObjectMixerBlueprintObjectFilter::GetColumnsToExclude допускает переопределение в Blueprint. Нативная точка реализации — GetColumnsToExclude_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0177.md#sym-176782)

<a id="sym-176782"></a>

## UObjectMixerBlueprintObjectFilter::GetColumnsToExclude_Implementation

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 252 · function

```
TSet<FName> UObjectMixerBlueprintObjectFilter::GetColumnsToExclude_Implementation() const
```

Возвращает результат Super::GetColumnsToExclude без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает Super::GetColumnsToExclude()
```

<a id="sym-176783"></a>

## UObjectMixerBlueprintObjectFilter::GetForceAddedColumns

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 267 · prototype

```
UE_API TSet<FName> UObjectMixerBlueprintObjectFilter::GetForceAddedColumns() const
```

Явное объявление · строки 267–267

```
267 Событие UObjectMixerBlueprintObjectFilter::GetForceAddedColumns допускает переопределение в Blueprint. Нативная точка реализации — GetForceAddedColumns_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0177.md#sym-176784)

<a id="sym-176784"></a>

## UObjectMixerBlueprintObjectFilter::GetForceAddedColumns_Implementation

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 269 · function

```
TSet<FName> UObjectMixerBlueprintObjectFilter::GetForceAddedColumns_Implementation() const
```

Возвращает результат Super::GetForceAddedColumns без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает Super::GetForceAddedColumns()
```

<a id="sym-176785"></a>

## UObjectMixerBlueprintObjectFilter::GetObjectMixerPropertyInheritanceInclusionOptions

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 280 · prototype

```
UE_API EObjectMixerInheritanceInclusionOptions UObjectMixerBlueprintObjectFilter::GetObjectMixerPropertyInheritanceInclusionOptions() const
```

Явное объявление · строки 280–280

```
280 Событие UObjectMixerBlueprintObjectFilter::GetObjectMixerPropertyInheritanceInclusionOptions допускает переопределение в Blueprint. Нативная точка реализации — GetObjectMixerPropertyInheritanceInclusionOptions_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0177.md#sym-176786)

<a id="sym-176786"></a>

## UObjectMixerBlueprintObjectFilter::GetObjectMixerPropertyInheritanceInclusionOptions_Implementation

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 282 · function

```
EObjectMixerInheritanceInclusionOptions UObjectMixerBlueprintObjectFilter::GetObjectMixerPropertyInheritanceInclusionOptions_Implementation() const
```

Возвращает результат Super::GetObjectMixerPropertyInheritanceInclusionOptions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает Super::GetObjectMixerPropertyInheritanceInclusionOptions()
```

<a id="sym-176787"></a>

## UObjectMixerBlueprintObjectFilter::GetObjectMixerPlacementClassInclusionOptions

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 292 · prototype

```
UE_API EObjectMixerInheritanceInclusionOptions UObjectMixerBlueprintObjectFilter::GetObjectMixerPlacementClassInclusionOptions() const
```

Явное объявление · строки 292–292

```
292 Событие UObjectMixerBlueprintObjectFilter::GetObjectMixerPlacementClassInclusionOptions допускает переопределение в Blueprint. Нативная точка реализации — GetObjectMixerPlacementClassInclusionOptions_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0177.md#sym-176788)

<a id="sym-176788"></a>

## UObjectMixerBlueprintObjectFilter::GetObjectMixerPlacementClassInclusionOptions_Implementation

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 294 · function

```
EObjectMixerInheritanceInclusionOptions UObjectMixerBlueprintObjectFilter::GetObjectMixerPlacementClassInclusionOptions_Implementation() const
```

Возвращает результат Super::GetObjectMixerPlacementClassInclusionOptions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает Super::GetObjectMixerPlacementClassInclusionOptions()
```

<a id="sym-176789"></a>

## UObjectMixerBlueprintObjectFilter::ShouldIncludeUnsupportedProperties

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 304 · prototype

```
UE_API bool UObjectMixerBlueprintObjectFilter::ShouldIncludeUnsupportedProperties() const
```

Явное объявление · строки 304–304

```
304 Событие UObjectMixerBlueprintObjectFilter::ShouldIncludeUnsupportedProperties допускает переопределение в Blueprint. Нативная точка реализации — ShouldIncludeUnsupportedProperties_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0177.md#sym-176790)

<a id="sym-176790"></a>

## UObjectMixerBlueprintObjectFilter::ShouldIncludeUnsupportedProperties_Implementation

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 306 · function

```
bool UObjectMixerBlueprintObjectFilter::ShouldIncludeUnsupportedProperties_Implementation() const
```

Возвращает результат Super::ShouldIncludeUnsupportedProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает Super::ShouldIncludeUnsupportedProperties()
```

<a id="sym-176791"></a>

## UObjectMixerBlueprintObjectFilter::GetPropertiesThatRequireListRefresh

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 316 · prototype

```
UE_API TSet<FName> UObjectMixerBlueprintObjectFilter::GetPropertiesThatRequireListRefresh() const
```

Явное объявление · строки 316–316

```
316 Событие UObjectMixerBlueprintObjectFilter::GetPropertiesThatRequireListRefresh допускает переопределение в Blueprint. Нативная точка реализации — GetPropertiesThatRequireListRefresh_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0177.md#sym-176792)

<a id="sym-176792"></a>

## UObjectMixerBlueprintObjectFilter::GetPropertiesThatRequireListRefresh_Implementation

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectFilter/ObjectMixerEditorObjectFilter.h, строка 318 · function

```
TSet<FName> UObjectMixerBlueprintObjectFilter::GetPropertiesThatRequireListRefresh_Implementation() const
```

Возвращает результат Super::GetPropertiesThatRequireListRefresh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает Super::GetPropertiesThatRequireListRefresh()
```

<a id="sym-176793"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogObjectMixerEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-176794"></a>

## FObjectMixerEditorModule::StartupModule

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 19 · prototype

```
UE_API void FObjectMixerEditorModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-176795"></a>

## FObjectMixerEditorModule::ShutdownModule

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 20 · prototype

```
UE_API void FObjectMixerEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0177.md#sym-176160)

<a id="sym-176796"></a>

## FObjectMixerEditorModule::GetWorld

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 23 · prototype

```
UE_API UWorld * FObjectMixerEditorModule::GetWorld()
```

[Разбор связанной реализации](symbols-0177.md#sym-176161)

<a id="sym-176797"></a>

## FObjectMixerEditorModule::Initialize

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 25 · prototype

```
UE_API void FObjectMixerEditorModule::Initialize()
```

[Разбор связанной реализации](symbols-0177.md#sym-176162)

<a id="sym-176798"></a>

## FObjectMixerEditorModule::Teardown

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 26 · prototype

```
UE_API void FObjectMixerEditorModule::Teardown()
```

[Разбор связанной реализации](symbols-0177.md#sym-176163)

<a id="sym-176799"></a>

## FObjectMixerEditorModule::Get

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 28 · prototype

```
UE_API FObjectMixerEditorModule & FObjectMixerEditorModule::Get()
```

[Разбор связанной реализации](symbols-0177.md#sym-176164)

<a id="sym-176800"></a>

## FObjectMixerEditorModule::OpenProjectSettings

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 30 · prototype

```
UE_API void FObjectMixerEditorModule::OpenProjectSettings()
```

[Разбор связанной реализации](symbols-0177.md#sym-176165)

<a id="sym-176801"></a>

## FObjectMixerEditorModule::GetModuleName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 32 · prototype

```
UE_API FName FObjectMixerEditorModule::GetModuleName() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176166)

<a id="sym-176802"></a>

## FObjectMixerEditorModule::MakeObjectMixerDialog

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 34 · prototype

```
UE_API TSharedPtr<SWidget> FObjectMixerEditorModule::MakeObjectMixerDialog(TSubclassOf<UObjectMixerObjectFilter> InDefaultFilterClass={})
```

[Разбор связанной реализации](symbols-0177.md#sym-176167)

<a id="sym-176803"></a>

## FObjectMixerEditorModule::GetSequencers

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 38 · prototype

```
UE_API TArray<TWeakPtr<ISequencer>> FObjectMixerEditorModule::GetSequencers() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176168)

Комментарий исходника

```
Get a list of sequencers that are currently active in the editor.
```

<a id="sym-176804"></a>

## FObjectMixerEditorModule::FindNomadTab

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 44 · prototype

```
UE_API TSharedPtr<SDockTab> FObjectMixerEditorModule::FindNomadTab()
```

[Разбор связанной реализации](symbols-0177.md#sym-176169)

Комментарий исходника

```
Tries to find the nomad tab assigned to this instance of Object Mixer.
If DockTab is not set, will try to find the tab using GetTabSpawnerId().
```

<a id="sym-176805"></a>

## FObjectMixerEditorModule::RegenerateListWidget

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 50 · prototype

```
UE_API bool FObjectMixerEditorModule::RegenerateListWidget()
```

[Разбор связанной реализации](symbols-0177.md#sym-176170)

Комментарий исходника

```
Build the List widget from scratch. If DockTab is not set, will try to find the tab using GetTabSpawnerId().
@return True if the widget was regenerated. False if the DockTab was invalid and could not be found.
```

<a id="sym-176806"></a>

## FObjectMixerEditorModule::OnRenameCommand

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 53 · prototype

```
UE_API void FObjectMixerEditorModule::OnRenameCommand()
```

[Разбор связанной реализации](symbols-0177.md#sym-176171)

Комментарий исходника

```
Called when the Rename command is executed from the UI or hotkey.
```

<a id="sym-176807"></a>

## FObjectMixerEditorModule::RegisterMenuGroup

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 55 · prototype

```
UE_API void FObjectMixerEditorModule::RegisterMenuGroup()
```

[Разбор связанной реализации](symbols-0177.md#sym-176172)

<a id="sym-176808"></a>

## FObjectMixerEditorModule::UnregisterMenuGroup

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 56 · prototype

```
UE_API void FObjectMixerEditorModule::UnregisterMenuGroup()
```

[Разбор связанной реализации](symbols-0177.md#sym-176173)

<a id="sym-176809"></a>

## FObjectMixerEditorModule::SetupMenuItemVariables

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 57 · prototype

```
UE_API void FObjectMixerEditorModule::SetupMenuItemVariables()
```

[Разбор связанной реализации](symbols-0177.md#sym-176174)

<a id="sym-176810"></a>

## FObjectMixerEditorModule::RegisterTabSpawner

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 58 · prototype

```
UE_API void FObjectMixerEditorModule::RegisterTabSpawner()
```

[Разбор связанной реализации](symbols-0177.md#sym-176175)

<a id="sym-176811"></a>

## FObjectMixerEditorModule::GetTabSpawnerId

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 59 · prototype

```
UE_API FName FObjectMixerEditorModule::GetTabSpawnerId()
```

[Разбор связанной реализации](symbols-0177.md#sym-176176)

<a id="sym-176812"></a>

## FObjectMixerEditorModule::RegisterItemInMenuGroup

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 65 · prototype

```
UE_API bool FObjectMixerEditorModule::RegisterItemInMenuGroup(FWorkspaceItem & InItem)
```

[Разбор связанной реализации](symbols-0177.md#sym-176177)

Комментарий исходника

```
Add a tab spawner to the Object Mixer menu group.
@return If adding the item to the menu was successful
```

<a id="sym-176813"></a>

## FObjectMixerEditorModule::UnregisterTabSpawner

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 67 · prototype

```
UE_API void FObjectMixerEditorModule::UnregisterTabSpawner()
```

[Разбор связанной реализации](symbols-0177.md#sym-176178)

<a id="sym-176814"></a>

## FObjectMixerEditorModule::RegisterSettings

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 68 · prototype

```
UE_API void FObjectMixerEditorModule::RegisterSettings() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176179)

<a id="sym-176815"></a>

## FObjectMixerEditorModule::UnregisterSettings

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 69 · prototype

```
UE_API void FObjectMixerEditorModule::UnregisterSettings() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176180)

<a id="sym-176816"></a>

## FObjectMixerEditorModule::SpawnTab

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 71 · prototype

```
UE_API TSharedRef<SDockTab> FObjectMixerEditorModule::SpawnTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0177.md#sym-176181)

<a id="sym-176817"></a>

## FObjectMixerEditorModule::GetWorkspaceGroup

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 73 · prototype

```
UE_API TSharedPtr<FWorkspaceItem> FObjectMixerEditorModule::GetWorkspaceGroup()
```

[Разбор связанной реализации](symbols-0177.md#sym-176182)

<a id="sym-176818"></a>

## FObjectMixerEditorModule::GetDefaultFilterClass

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 79 · prototype

```
UE_API const TSubclassOf<UObjectMixerObjectFilter> & FObjectMixerEditorModule::GetDefaultFilterClass() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176183)

Комментарий исходника

```
This is the filter class used to initialize the ListModel.
This filter class cannot be turned off by the end user.
```

<a id="sym-176819"></a>

## FObjectMixerEditorModule::DECLARE_MULTICAST_DELEGATE

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 83 · prototype

```
FObjectMixerEditorModule::DECLARE_MULTICAST_DELEGATE(FOnBlueprintFilterCompiled)
```

Явное объявление · строки 83–83

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBlueprintFilterCompiled). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-176820"></a>

## FObjectMixerEditorModule::OnBlueprintFilterCompiled

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorModule.h, строка 84 · function

```
FOnBlueprintFilterCompiled & FObjectMixerEditorModule::OnBlueprintFilterCompiled()
```

Границы Ctags · строки 84–87

```
86 Возвращает OnBlueprintFilterCompiledDelegate
```

<a id="sym-176821"></a>

## FObjectMixerCollectionObjectData::operator ==

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 20 · function

```
bool FObjectMixerCollectionObjectData::operator ==(const FObjectMixerCollectionObjectData & Other) const
```

Результат определяет оператор == для левого операнда ObjectPath и правого операнда Other.ObjectPath.

AST · строки 20–23

```
22 Возвращает ObjectPath == Other.ObjectPath
```

<a id="sym-176822"></a>

## GetTypeHash

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 25 · function

```
uint32 GetTypeHash(const FObjectMixerCollectionObjectData & Other)
```

Возвращает результат GetTypeHash с аргументами Other.ObjectPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает GetTypeHash(Other.ObjectPath)
```

<a id="sym-176823"></a>

## FObjectMixerCollectionObjectSet::operator ==

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 43 · function

```
bool FObjectMixerCollectionObjectSet::operator ==(const FObjectMixerCollectionObjectSet & Other) const
```

Возвращает результат CollectionName.IsEqual с аргументами Other.CollectionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает CollectionName.IsEqual(Other.CollectionName)
```

<a id="sym-176824"></a>

## GetTypeHash

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 48 · function

```
uint32 GetTypeHash(const FObjectMixerCollectionObjectSet & Other)
```

Возвращает результат GetTypeHash с аргументами Other.CollectionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает GetTypeHash(Other.CollectionName)
```

<a id="sym-176825"></a>

## FObjectMixerColumnData::operator ==

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 65 · function

```
bool FObjectMixerColumnData::operator ==(const FObjectMixerColumnData & Other) const
```

Возвращает результат ColumnName.IsEqual с аргументами Other.ColumnName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает ColumnName.IsEqual(Other.ColumnName)
```

<a id="sym-176826"></a>

## GetTypeHash

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 70 · function

```
uint32 GetTypeHash(const FObjectMixerColumnData & Other)
```

Возвращает результат GetTypeHash с аргументами Other.ColumnName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает GetTypeHash(Other.ColumnName)
```

<a id="sym-176827"></a>

## FObjectMixerSerializationDataPerFilter::operator ==

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 90 · function

```
bool FObjectMixerSerializationDataPerFilter::operator ==(const FObjectMixerSerializationDataPerFilter & Other) const
```

Возвращает результат FilterClassName.IsEqual с аргументами Other.FilterClassName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает FilterClassName.IsEqual(Other.FilterClassName)
```

<a id="sym-176828"></a>

## GetTypeHash

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 95 · function

```
uint32 GetTypeHash(const FObjectMixerSerializationDataPerFilter & Other)
```

Возвращает результат GetTypeHash с аргументами Other.FilterClassName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает GetTypeHash(Other.FilterClassName)
```

<a id="sym-176829"></a>

## UObjectMixerEditorSerializedData::UObjectMixerEditorSerializedData

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 107 · function

```
UObjectMixerEditorSerializedData::UObjectMixerEditorSerializedData(const FObjectInitializer & ObjectInitializer)
```

Передаёт управление SetFlags с аргументами RF_Transactional. Сам вызов записан как отдельная инструкция.

AST · строки 107–111

```
110 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-176830"></a>

## UObjectMixerEditorSerializedData::FindSerializationDataByFilterClassName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 116 · prototype

```
UE_API FObjectMixerSerializationDataPerFilter * UObjectMixerEditorSerializedData::FindSerializationDataByFilterClassName(const FName & FilterClassName)
```

[Разбор связанной реализации](symbols-0177.md#sym-176184)

<a id="sym-176831"></a>

## UObjectMixerEditorSerializedData::AddObjectsToCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 118 · prototype

```
UE_API bool UObjectMixerEditorSerializedData::AddObjectsToCollection(const FName & FilterClassName,const FName & CollectionName,const TSet<FSoftObjectPath> & ObjectsToAdd)
```

[Разбор связанной реализации](symbols-0177.md#sym-176186)

<a id="sym-176832"></a>

## UObjectMixerEditorSerializedData::RemoveObjectsFromCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 120 · prototype

```
UE_API bool UObjectMixerEditorSerializedData::RemoveObjectsFromCollection(const FName & FilterClassName,const FName & CollectionName,const TSet<FSoftObjectPath> & ObjectsToRemove)
```

[Разбор связанной реализации](symbols-0177.md#sym-176189)

<a id="sym-176833"></a>

## UObjectMixerEditorSerializedData::RemoveCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 122 · prototype

```
UE_API bool UObjectMixerEditorSerializedData::RemoveCollection(const FName & FilterClassName,const FName & CollectionName)
```

[Разбор связанной реализации](symbols-0177.md#sym-176192)

<a id="sym-176834"></a>

## UObjectMixerEditorSerializedData::DuplicateCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 124 · prototype

```
UE_API bool UObjectMixerEditorSerializedData::DuplicateCollection(const FName & FilterClassName,const FName & CollectionToDuplicateName,FName & DesiredDuplicateName)
```

[Разбор связанной реализации](symbols-0177.md#sym-176194)

<a id="sym-176835"></a>

## UObjectMixerEditorSerializedData::ReorderCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 126 · prototype

```
UE_API bool UObjectMixerEditorSerializedData::ReorderCollection(const FName & FilterClassName,const FName & CollectionToMoveName,const FName & CollectionInsertBeforeName)
```

[Разбор связанной реализации](symbols-0177.md#sym-176196)

<a id="sym-176836"></a>

## UObjectMixerEditorSerializedData::RenameCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 128 · prototype

```
UE_API bool UObjectMixerEditorSerializedData::RenameCollection(const FName & FilterClassName,const FName CollectionNameToRename,const FName NewCollectionName)
```

[Разбор связанной реализации](symbols-0177.md#sym-176199)

<a id="sym-176837"></a>

## UObjectMixerEditorSerializedData::DoesCollectionExist

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 130 · prototype

```
UE_API bool UObjectMixerEditorSerializedData::DoesCollectionExist(const FName & FilterClassName,const FName & CollectionName)
```

[Разбор связанной реализации](symbols-0177.md#sym-176201)

<a id="sym-176838"></a>

## UObjectMixerEditorSerializedData::IsObjectInCollection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 132 · prototype

```
UE_API bool UObjectMixerEditorSerializedData::IsObjectInCollection(const FName & FilterClassName,const FName & CollectionName,const FSoftObjectPath & InObject)
```

[Разбор связанной реализации](symbols-0177.md#sym-176203)

<a id="sym-176839"></a>

## UObjectMixerEditorSerializedData::GetCollectionsForObject

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 134 · prototype

```
UE_API TSet<FName> UObjectMixerEditorSerializedData::GetCollectionsForObject(const FName & FilterClassName,const FSoftObjectPath & InObject)
```

[Разбор связанной реализации](symbols-0177.md#sym-176206)

<a id="sym-176840"></a>

## UObjectMixerEditorSerializedData::GetAllCollectionNames

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 136 · prototype

```
UE_API TArray<FName> UObjectMixerEditorSerializedData::GetAllCollectionNames(const FName & FilterClassName)
```

[Разбор связанной реализации](symbols-0177.md#sym-176207)

<a id="sym-176841"></a>

## UObjectMixerEditorSerializedData::SetShouldShowColumn

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 138 · prototype

```
UE_API void UObjectMixerEditorSerializedData::SetShouldShowColumn(const FName & FilterClassName,const FName & ColumnName,const bool bNewShouldShowColumn)
```

[Разбор связанной реализации](symbols-0177.md#sym-176208)

<a id="sym-176842"></a>

## UObjectMixerEditorSerializedData::IsColumnDataSerialized

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 140 · prototype

```
UE_API bool UObjectMixerEditorSerializedData::IsColumnDataSerialized(const FName & FilterClassName,const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0177.md#sym-176210)

<a id="sym-176843"></a>

## UObjectMixerEditorSerializedData::ShouldShowColumn

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSerializedData.h, строка 142 · prototype

```
UE_API bool UObjectMixerEditorSerializedData::ShouldShowColumn(const FName & FilterClassName,const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0177.md#sym-176212)

<a id="sym-176844"></a>

## UObjectMixerEditorSettings::DoesPropertyChangeRequireListRebuild

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSettings.h, строка 24 · function

```
bool UObjectMixerEditorSettings::DoesPropertyChangeRequireListRebuild(const FPropertyChangedEvent & Event)
```

AST · строки 24–27

```
26 Возвращает Event.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UObjectMixerEditorSettings, HybridRowPolicy)
```

<a id="sym-176845"></a>

## UObjectMixerEditorSettings::IsHybridRowModeEnabled

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorSettings.h, строка 29 · function

```
bool UObjectMixerEditorSettings::IsHybridRowModeEnabled() const
```

Результат определяет оператор != для левого операнда HybridRowPolicy и правого операнда EObjectMixerHybridMode::HybridNone.

AST · строки 29–32

```
31 Возвращает HybridRowPolicy != EObjectMixerHybridMode::HybridNone
```

<a id="sym-176846"></a>

## FObjectMixerEditorStyle::Initialize

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorStyle.h, строка 13 · prototype

```
UE_API void FObjectMixerEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0177.md#sym-176214)

<a id="sym-176847"></a>

## FObjectMixerEditorStyle::Shutdown

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorStyle.h, строка 15 · prototype

```
UE_API void FObjectMixerEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0177.md#sym-176215)

<a id="sym-176848"></a>

## FObjectMixerEditorStyle::ReloadTextures

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorStyle.h, строка 17 · prototype

```
UE_API void FObjectMixerEditorStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0177.md#sym-176216)

<a id="sym-176849"></a>

## FObjectMixerEditorStyle::Get

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorStyle.h, строка 19 · prototype

```
UE_API const ISlateStyle & FObjectMixerEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0177.md#sym-176217)

<a id="sym-176850"></a>

## FObjectMixerEditorStyle::GetStyleSetName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorStyle.h, строка 21 · prototype

```
UE_API const FName & FObjectMixerEditorStyle::GetStyleSetName() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176218)

<a id="sym-176851"></a>

## FObjectMixerEditorStyle::GetBrush

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorStyle.h, строка 23 · prototype

```
UE_API const FSlateBrush * FObjectMixerEditorStyle::GetBrush(const FName PropertyName,const ANSICHAR * Specifier=nullptr,const ISlateStyle * RequestingStyle=nullptr) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176219)

<a id="sym-176852"></a>

## FObjectMixerEditorStyle::GetWidgetStyle

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorStyle.h, строка 26 · function

```
const WidgetStyleType & FObjectMixerEditorStyle::GetWidgetStyle(FName PropertyName,const ANSICHAR * Specifier=nullptr)
```

Границы Ctags · строки 26–29

```
28 Возвращает StyleInstance->GetWidgetStyle<WidgetStyleType>(PropertyName, Specifier)
```

<a id="sym-176853"></a>

## FObjectMixerEditorStyle::GetExternalPluginContent

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorStyle.h, строка 33 · prototype

```
UE_API FString FObjectMixerEditorStyle::GetExternalPluginContent(const FString & PluginName,const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0177.md#sym-176220)

<a id="sym-176854"></a>

## FObjectMixerEditorStyle::Create

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerEditorStyle.h, строка 35 · prototype

```
UE_API TSharedRef<FSlateStyleSet> FObjectMixerEditorStyle::Create()
```

[Разбор связанной реализации](symbols-0177.md#sym-176221)

<a id="sym-176855"></a>

## UObjectMixerBlueprintFilterFactory::UObjectMixerBlueprintFilterFactory

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerFilterFactory.h, строка 16 · prototype

```
UE_API UObjectMixerBlueprintFilterFactory::UObjectMixerBlueprintFilterFactory()
```

[Разбор связанной реализации](symbols-0177.md#sym-176222)

<a id="sym-176856"></a>

## UObjectMixerBlueprintFilterFactory::GetDisplayName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerFilterFactory.h, строка 23 · prototype

```
UE_API FText UObjectMixerBlueprintFilterFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176223)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-176857"></a>

## UObjectMixerBlueprintFilterFactory::FactoryCreateNew

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerFilterFactory.h, строка 24 · prototype

```
UE_API UObject * UObjectMixerBlueprintFilterFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0177.md#sym-176224)

<a id="sym-176858"></a>

## UObjectMixerBlueprintFilterFactory::GetDefaultNewAssetName

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerFilterFactory.h, строка 25 · prototype

```
UE_API FString UObjectMixerBlueprintFilterFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176225)

<a id="sym-176859"></a>

## UObjectMixerBlueprintFilterFactory::GetMenuCategories

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerFilterFactory.h, строка 26 · prototype

```
UE_API uint32 UObjectMixerBlueprintFilterFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176226)

<a id="sym-176860"></a>

## UObjectMixerBlueprintFilterFactory::GetToolTip

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerFilterFactory.h, строка 27 · prototype

```
UE_API FText UObjectMixerBlueprintFilterFactory::GetToolTip() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176227)

<a id="sym-176861"></a>

## UObjectMixerBlueprintFilterFactory::GetToolTipDocumentationExcerpt

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerFilterFactory.h, строка 28 · prototype

```
UE_API FString UObjectMixerBlueprintFilterFactory::GetToolTipDocumentationExcerpt() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176228)

<a id="sym-176862"></a>

## UObjectMixerBlueprintFilterFactory::GetAssetMenuPathsForCategory

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/ObjectMixerFilterFactory.h, строка 29 · prototype

```
UE_API TArray<FAssetCategoryPath> UObjectMixerBlueprintFilterFactory::GetAssetMenuPathsForCategory(FName InCategory) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176229)

<a id="sym-176863"></a>

## IObjectMixerSelectionInterface::DECLARE_MULTICAST_DELEGATE

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/SelectionInterface/IObjectMixerSelectionInterface.h, строка 18 · prototype

```
IObjectMixerSelectionInterface::DECLARE_MULTICAST_DELEGATE(FOnSelectionChanged)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSelectionChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-176864"></a>

## IObjectMixerSelectionInterface::~IObjectMixerSelectionInterface

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/SelectionInterface/IObjectMixerSelectionInterface.h, строка 21 · prototype

```
IObjectMixerSelectionInterface::~IObjectMixerSelectionInterface()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-176865"></a>

## IObjectMixerSelectionInterface::SelectActors

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/SelectionInterface/IObjectMixerSelectionInterface.h, строка 29 · prototype

```
void IObjectMixerSelectionInterface::SelectActors(const TArray<AActor * > & InSelectedActors,bool bShouldSelect,bool bSelectEvenIfHidden)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-176866"></a>

## IObjectMixerSelectionInterface::SelectComponents

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/SelectionInterface/IObjectMixerSelectionInterface.h, строка 37 · prototype

```
void IObjectMixerSelectionInterface::SelectComponents(const TArray<UActorComponent * > & InSelectedComponents,bool bShouldSelect,bool bSelectEvenIfHidden)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-176867"></a>

## IObjectMixerSelectionInterface::SelectSubObjects

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/SelectionInterface/IObjectMixerSelectionInterface.h, строка 45 · prototype

```
void IObjectMixerSelectionInterface::SelectSubObjects(const TArray<UObject * > & InSelectedSubObjects,bool bShouldSelect,bool bSelectEvenIfHidden)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-176868"></a>

## IObjectMixerSelectionInterface::GetSelectedActors

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/SelectionInterface/IObjectMixerSelectionInterface.h, строка 48 · prototype

```
TArray<AActor * > IObjectMixerSelectionInterface::GetSelectedActors() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-176869"></a>

## IObjectMixerSelectionInterface::GetSelectedComponents

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/SelectionInterface/IObjectMixerSelectionInterface.h, строка 51 · prototype

```
TArray<UActorComponent * > IObjectMixerSelectionInterface::GetSelectedComponents() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-176870"></a>

## IObjectMixerSelectionInterface::GetSelectedSubObjects

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/SelectionInterface/IObjectMixerSelectionInterface.h, строка 54 · prototype

```
TArray<UObject * > IObjectMixerSelectionInterface::GetSelectedSubObjects() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-176871"></a>

## IObjectMixerSelectionInterface::OnSelectionChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/SelectionInterface/IObjectMixerSelectionInterface.h, строка 57 · prototype

```
FOnSelectionChanged & IObjectMixerSelectionInterface::OnSelectionChanged()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-176872"></a>

## FLevelEditorObjectMixerSelectionInterface::FLevelEditorObjectMixerSelectionInterface

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/SelectionInterface/LevelEditorObjectMixerSelectionInterface.h, строка 16 · prototype

```
UE_API FLevelEditorObjectMixerSelectionInterface::FLevelEditorObjectMixerSelectionInterface()
```

[Разбор связанной реализации](symbols-0177.md#sym-176230)

<a id="sym-176873"></a>

## FLevelEditorObjectMixerSelectionInterface::~FLevelEditorObjectMixerSelectionInterface

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/SelectionInterface/LevelEditorObjectMixerSelectionInterface.h, строка 17 · prototype

```
UE_API FLevelEditorObjectMixerSelectionInterface::~FLevelEditorObjectMixerSelectionInterface()
```

[Разбор связанной реализации](symbols-0177.md#sym-176231)

<a id="sym-176874"></a>

## FLevelEditorObjectMixerSelectionInterface::SelectActors

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/SelectionInterface/LevelEditorObjectMixerSelectionInterface.h, строка 20 · prototype

```
UE_API void FLevelEditorObjectMixerSelectionInterface::SelectActors(const TArray<AActor * > & InSelectedActors,bool bShouldSelect,bool bSelectEvenIfHidden)
```

[Разбор связанной реализации](symbols-0177.md#sym-176232)

Комментарий исходника

```
~ Begin IObjectMixerSelectionInterface interface
```

<a id="sym-176875"></a>

## FLevelEditorObjectMixerSelectionInterface::SelectComponents

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/SelectionInterface/LevelEditorObjectMixerSelectionInterface.h, строка 21 · prototype

```
UE_API void FLevelEditorObjectMixerSelectionInterface::SelectComponents(const TArray<UActorComponent * > & InSelectedComponents,bool bShouldSelect,bool bSelectEvenIfHidden)
```

[Разбор связанной реализации](symbols-0177.md#sym-176233)

<a id="sym-176876"></a>

## FLevelEditorObjectMixerSelectionInterface::SelectSubObjects

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/SelectionInterface/LevelEditorObjectMixerSelectionInterface.h, строка 22 · function

```
void FLevelEditorObjectMixerSelectionInterface::SelectSubObjects(const TArray<UObject * > & InSelectedSubObjects,bool bShouldSelect,bool bSelectEvenIfHidden)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-176877"></a>

## FLevelEditorObjectMixerSelectionInterface::GetSelectedActors

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/SelectionInterface/LevelEditorObjectMixerSelectionInterface.h, строка 23 · prototype

```
UE_API TArray<AActor * > FLevelEditorObjectMixerSelectionInterface::GetSelectedActors() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176234)

<a id="sym-176878"></a>

## FLevelEditorObjectMixerSelectionInterface::GetSelectedComponents

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/SelectionInterface/LevelEditorObjectMixerSelectionInterface.h, строка 24 · prototype

```
UE_API TArray<UActorComponent * > FLevelEditorObjectMixerSelectionInterface::GetSelectedComponents() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176235)

<a id="sym-176879"></a>

## FLevelEditorObjectMixerSelectionInterface::GetSelectedSubObjects

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/SelectionInterface/LevelEditorObjectMixerSelectionInterface.h, строка 25 · function

```
TArray<UObject * > FLevelEditorObjectMixerSelectionInterface::GetSelectedSubObjects() const
```

AST · строки 25–25

```
25 Возвращает { }
```

<a id="sym-176880"></a>

## FLevelEditorObjectMixerSelectionInterface::OnSelectionChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/SelectionInterface/LevelEditorObjectMixerSelectionInterface.h, строка 26 · function

```
FOnSelectionChanged & FLevelEditorObjectMixerSelectionInterface::OnSelectionChanged()
```

Границы Ctags · строки 26–26

```
26 Возвращает SelectionChanged
```

<a id="sym-176881"></a>

## FLevelEditorObjectMixerSelectionInterface::OnLevelSelectionChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/SelectionInterface/LevelEditorObjectMixerSelectionInterface.h, строка 30 · prototype

```
UE_API void FLevelEditorObjectMixerSelectionInterface::OnLevelSelectionChanged(UObject * Obj)
```

[Разбор связанной реализации](symbols-0177.md#sym-176236)

<a id="sym-176882"></a>

## FObjectMixerOutlinerHierarchy::~FObjectMixerOutlinerHierarchy

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 17 · prototype

```
FObjectMixerOutlinerHierarchy::~FObjectMixerOutlinerHierarchy()
```

[Разбор связанной реализации](symbols-0177.md#sym-176241)

<a id="sym-176883"></a>

## FObjectMixerOutlinerHierarchy::Create

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 19 · prototype

```
TUniquePtr<FObjectMixerOutlinerHierarchy> FObjectMixerOutlinerHierarchy::Create(class ISceneOutlinerMode * Mode,const TWeakObjectPtr<UWorld> & World)
```

[Разбор связанной реализации](symbols-0177.md#sym-176237)

<a id="sym-176884"></a>

## FObjectMixerOutlinerHierarchy::GetCastedMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 21 · prototype

```
FObjectMixerOutlinerMode * FObjectMixerOutlinerHierarchy::GetCastedMode() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176238)

<a id="sym-176885"></a>

## FObjectMixerOutlinerHierarchy::GetObjectFilter

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 22 · prototype

```
const UObjectMixerObjectFilter * FObjectMixerOutlinerHierarchy::GetObjectFilter() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176239)

<a id="sym-176886"></a>

## FObjectMixerOutlinerHierarchy::CreateItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 25 · prototype

```
void FObjectMixerOutlinerHierarchy::CreateItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176255)

Комментарий исходника

```
Create a linearization of all applicable items in the hierarchy
```

<a id="sym-176887"></a>

## FObjectMixerOutlinerHierarchy::CreateChildren

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 27 · prototype

```
void FObjectMixerOutlinerHierarchy::CreateChildren(const FSceneOutlinerTreeItemPtr & Item,TArray<FSceneOutlinerTreeItemPtr> & OutChildren) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176256)

Комментарий исходника

```
Create a linearization of all direct and indirect children of a given item in the hierarchy
```

<a id="sym-176888"></a>

## FObjectMixerOutlinerHierarchy::FindOrCreateParentItem

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 29 · prototype

```
FSceneOutlinerTreeItemPtr FObjectMixerOutlinerHierarchy::FindOrCreateParentItem(const ISceneOutlinerTreeItem & Item,const TMap<FSceneOutlinerTreeItemID,FSceneOutlinerTreeItemPtr> & Items,bool bCreate=false)
```

[Разбор связанной реализации](symbols-0177.md#sym-176242)

Комментарий исходника

```
Forcibly create a parent item for a given tree item
```

<a id="sym-176889"></a>

## FObjectMixerOutlinerHierarchy::SetShowingComponents

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 31 · function

```
void FObjectMixerOutlinerHierarchy::SetShowingComponents(bool bInShowingComponents)
```

Выполняет присваивание bShowingComponents из bInShowingComponents. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в bShowingComponents значение bInShowingComponents
```

<a id="sym-176890"></a>

## FObjectMixerOutlinerHierarchy::SetShowingOnlyActorWithValidComponents

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 32 · function

```
void FObjectMixerOutlinerHierarchy::SetShowingOnlyActorWithValidComponents(bool bInShowingOnlyActorWithValidComponents)
```

Выполняет присваивание bShowingOnlyActorWithValidComponents из bInShowingOnlyActorWithValidComponents. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–32

```
32 Записывает в bShowingOnlyActorWithValidComponents значение bInShowingOnlyActorWithValidComponents
```

<a id="sym-176891"></a>

## FObjectMixerOutlinerHierarchy::SetShowingLevelInstances

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 33 · function

```
void FObjectMixerOutlinerHierarchy::SetShowingLevelInstances(bool bInShowingLevelInstances)
```

Выполняет присваивание bShowingLevelInstances из bInShowingLevelInstances. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в bShowingLevelInstances значение bInShowingLevelInstances
```

<a id="sym-176892"></a>

## FObjectMixerOutlinerHierarchy::SetShowingUnloadedActors

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 34 · function

```
void FObjectMixerOutlinerHierarchy::SetShowingUnloadedActors(bool bInShowingUnloadedActors)
```

Выполняет присваивание bShowingUnloadedActors из bInShowingUnloadedActors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в bShowingUnloadedActors значение bInShowingUnloadedActors
```

<a id="sym-176893"></a>

## FObjectMixerOutlinerHierarchy::SetShowingEmptyFolders

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 35 · function

```
void FObjectMixerOutlinerHierarchy::SetShowingEmptyFolders(bool bInShowingEmptyFolders)
```

Выполняет присваивание bShowingEmptyFolders из bInShowingEmptyFolders. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в bShowingEmptyFolders значение bInShowingEmptyFolders
```

<a id="sym-176894"></a>

## FObjectMixerOutlinerHierarchy::DoesWorldObjectHaveAcceptableClass

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 39 · prototype

```
bool FObjectMixerOutlinerHierarchy::DoesWorldObjectHaveAcceptableClass(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176243)

<a id="sym-176895"></a>

## FObjectMixerOutlinerHierarchy::CreateFolderChild

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 41 · prototype

```
void FObjectMixerOutlinerHierarchy::CreateFolderChild(const FFolder & Folder,UWorld * World,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176244)

<a id="sym-176896"></a>

## FObjectMixerOutlinerHierarchy::ForEachActorInLevel

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 43 · prototype

```
void FObjectMixerOutlinerHierarchy::ForEachActorInLevel(AActor * Actor,const ULevelInstanceSubsystem * LevelInstanceSubsystem,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176245)

<a id="sym-176897"></a>

## FObjectMixerOutlinerHierarchy::CreateWorldChildren

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 46 · prototype

```
void FObjectMixerOutlinerHierarchy::CreateWorldChildren(UWorld * World,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176246)

Комментарий исходника

```
Adds all the direct and indirect children of a world to OutItems
```

<a id="sym-176898"></a>

## FObjectMixerOutlinerHierarchy::CreateComponentItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 52 · prototype

```
bool FObjectMixerOutlinerHierarchy::CreateComponentItems(AActor * Actor,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176251)

Комментарий исходника

```
Create all component items for an actor if we are showing components and place them in OutItems. Items not added if filtered out.
@return true if any items would have been returned before filtering
```

<a id="sym-176899"></a>

## FObjectMixerOutlinerHierarchy::CreateAssociatedActorItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 58 · prototype

```
bool FObjectMixerOutlinerHierarchy::CreateAssociatedActorItems(AActor * Actor,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176252)

Комментарий исходника

```
Create all associated actor items for an actor and place them in OutItems. Items not added if filtered out.
@return true if any items would have been returned before filtering
```

<a id="sym-176900"></a>

## FObjectMixerOutlinerHierarchy::CreateSubObjectItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 66 · prototype

```
bool FObjectMixerOutlinerHierarchy::CreateSubObjectItems(AActor * Actor,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176253)

Комментарий исходника

```
Create all subobject items for an actor and place them in OutItems.
@param Actor The actor to get subobjects for
@param OutItems The resulting list of tree items
@return true if any items would have been returned before filtering
```

<a id="sym-176901"></a>

## FObjectMixerOutlinerHierarchy::ConditionallyCreateActorAndComponentItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 72 · prototype

```
TArray<FSceneOutlinerTreeItemPtr> FObjectMixerOutlinerHierarchy::ConditionallyCreateActorAndComponentItems(AActor * Actor) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176254)

Комментарий исходника

```
Create all component items for an actor if we are showing components and place them in OutItems. Items not added if filtered out.
If components are returned or would be returned before filters, the Actor will be added at the beginning of the array.
```

<a id="sym-176902"></a>

## FObjectMixerOutlinerHierarchy::OnWorldPartitionCreated

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 75 · prototype

```
void FObjectMixerOutlinerHierarchy::OnWorldPartitionCreated(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0177.md#sym-176262)

Комментарий исходника

```
Update the hierarchy when actor or world changing events occur
```

<a id="sym-176903"></a>

## FObjectMixerOutlinerHierarchy::OnLevelActorAdded

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 77 · prototype

```
void FObjectMixerOutlinerHierarchy::OnLevelActorAdded(AActor * InActor)
```

[Разбор связанной реализации](symbols-0177.md#sym-176263)

<a id="sym-176904"></a>

## FObjectMixerOutlinerHierarchy::OnLevelActorDeleted

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 78 · prototype

```
void FObjectMixerOutlinerHierarchy::OnLevelActorDeleted(AActor * InActor)
```

[Разбор связанной реализации](symbols-0177.md#sym-176264)

<a id="sym-176905"></a>

## FObjectMixerOutlinerHierarchy::OnLevelActorAttached

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 80 · prototype

```
void FObjectMixerOutlinerHierarchy::OnLevelActorAttached(AActor * InActor,const AActor * InParent)
```

[Разбор связанной реализации](symbols-0177.md#sym-176265)

<a id="sym-176906"></a>

## FObjectMixerOutlinerHierarchy::OnLevelActorDetached

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 81 · prototype

```
void FObjectMixerOutlinerHierarchy::OnLevelActorDetached(AActor * InActor,const AActor * InParent)
```

[Разбор связанной реализации](symbols-0177.md#sym-176266)

<a id="sym-176907"></a>

## FObjectMixerOutlinerHierarchy::OnLevelActorFolderChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 83 · prototype

```
void FObjectMixerOutlinerHierarchy::OnLevelActorFolderChanged(const AActor * InActor,FName OldPath)
```

[Разбор связанной реализации](symbols-0177.md#sym-176281)

<a id="sym-176908"></a>

## FObjectMixerOutlinerHierarchy::OnLoadedActorAdded

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 85 · prototype

```
void FObjectMixerOutlinerHierarchy::OnLoadedActorAdded(AActor & InActor)
```

[Разбор связанной реализации](symbols-0177.md#sym-176267)

<a id="sym-176909"></a>

## FObjectMixerOutlinerHierarchy::OnLoadedActorRemoved

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 86 · prototype

```
void FObjectMixerOutlinerHierarchy::OnLoadedActorRemoved(AActor & InActor)
```

[Разбор связанной реализации](symbols-0177.md#sym-176268)

<a id="sym-176910"></a>

## FObjectMixerOutlinerHierarchy::OnActorDescInstanceRemoved

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 88 · prototype

```
void FObjectMixerOutlinerHierarchy::OnActorDescInstanceRemoved(FWorldPartitionActorDescInstance * ActorDescInstance)
```

[Разбор связанной реализации](symbols-0177.md#sym-176269)

<a id="sym-176911"></a>

## FObjectMixerOutlinerHierarchy::OnComponentsUpdated

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 90 · prototype

```
void FObjectMixerOutlinerHierarchy::OnComponentsUpdated()
```

[Разбор связанной реализации](symbols-0177.md#sym-176272)

<a id="sym-176912"></a>

## FObjectMixerOutlinerHierarchy::OnLevelActorListChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 92 · prototype

```
void FObjectMixerOutlinerHierarchy::OnLevelActorListChanged()
```

[Разбор связанной реализации](symbols-0177.md#sym-176273)

<a id="sym-176913"></a>

## FObjectMixerOutlinerHierarchy::OnActorFolderAdded

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 94 · prototype

```
void FObjectMixerOutlinerHierarchy::OnActorFolderAdded(UActorFolder * InActorFolder)
```

[Разбор связанной реализации](symbols-0177.md#sym-176275)

<a id="sym-176914"></a>

## FObjectMixerOutlinerHierarchy::OnActorFoldersUpdatedEvent

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 95 · prototype

```
void FObjectMixerOutlinerHierarchy::OnActorFoldersUpdatedEvent(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-0177.md#sym-176274)

<a id="sym-176915"></a>

## FObjectMixerOutlinerHierarchy::OnLevelAdded

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 97 · prototype

```
void FObjectMixerOutlinerHierarchy::OnLevelAdded(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0177.md#sym-176276)

<a id="sym-176916"></a>

## FObjectMixerOutlinerHierarchy::OnLevelRemoved

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 98 · prototype

```
void FObjectMixerOutlinerHierarchy::OnLevelRemoved(ULevel * InLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0177.md#sym-176277)

<a id="sym-176917"></a>

## FObjectMixerOutlinerHierarchy::OnWorldPartitionInitialized

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 100 · prototype

```
void FObjectMixerOutlinerHierarchy::OnWorldPartitionInitialized(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-0177.md#sym-176270)

<a id="sym-176918"></a>

## FObjectMixerOutlinerHierarchy::OnWorldPartitionUninitialized

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 101 · prototype

```
void FObjectMixerOutlinerHierarchy::OnWorldPartitionUninitialized(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-0177.md#sym-176271)

<a id="sym-176919"></a>

## FObjectMixerOutlinerHierarchy::OnBroadcastFolderCreate

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 104 · prototype

```
void FObjectMixerOutlinerHierarchy::OnBroadcastFolderCreate(UWorld & InWorld,const FFolder & InNewFolder)
```

[Разбор связанной реализации](symbols-0177.md#sym-176278)

Комментарий исходника

```
Called when a folder is to be created
```

<a id="sym-176920"></a>

## FObjectMixerOutlinerHierarchy::OnBroadcastFolderMove

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 107 · prototype

```
void FObjectMixerOutlinerHierarchy::OnBroadcastFolderMove(UWorld & InWorld,const FFolder & InOldFolder,const FFolder & InNewFolder)
```

[Разбор связанной реализации](symbols-0177.md#sym-176279)

Комментарий исходника

```
Called when a folder is to be moved
```

<a id="sym-176921"></a>

## FObjectMixerOutlinerHierarchy::OnBroadcastFolderDelete

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 110 · prototype

```
void FObjectMixerOutlinerHierarchy::OnBroadcastFolderDelete(UWorld & InWorld,const FFolder & InFolder)
```

[Разбор связанной реализации](symbols-0177.md#sym-176280)

Комментарий исходника

```
Called when a folder is to be deleted
```

<a id="sym-176922"></a>

## FObjectMixerOutlinerHierarchy::FullRefreshEvent

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 113 · prototype

```
void FObjectMixerOutlinerHierarchy::FullRefreshEvent()
```

[Разбор связанной реализации](symbols-0177.md#sym-176261)

Комментарий исходника

```
Send a an event indicating a full refresh of the hierarchy is required
```

<a id="sym-176923"></a>

## FObjectMixerOutlinerHierarchy::FObjectMixerOutlinerHierarchy

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerHierarchy.h, строка 123 · prototype

```
FObjectMixerOutlinerHierarchy::FObjectMixerOutlinerHierarchy(ISceneOutlinerMode * Mode,const TWeakObjectPtr<UWorld> & Worlds)
```

[Разбор связанной реализации](symbols-0177.md#sym-176240)

<a id="sym-176924"></a>

## ObjectMixerOutliner::FHybridRowSelector::FHybridRowSelector

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 27 · prototype

```
ObjectMixerOutliner::FHybridRowSelector::FHybridRowSelector(const FObjectMixerOutlinerMode * Mode)
```

[Разбор связанной реализации](symbols-0177.md#sym-176282)

<a id="sym-176925"></a>

## ObjectMixerOutliner::FHybridRowSelector::ShouldAllowHybridRows

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 29 · function

```
bool ObjectMixerOutliner::FHybridRowSelector::ShouldAllowHybridRows() const
```

AST · строки 29–29

```
29 Возвращает bAllowHybridRows
```

<a id="sym-176926"></a>

## ObjectMixerOutliner::FWeakActorSelectorAcceptingComponents::operator ()

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 37 · prototype

```
bool ObjectMixerOutliner::FWeakActorSelectorAcceptingComponents::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,TWeakObjectPtr<AActor> & DataOut) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176283)

<a id="sym-176927"></a>

## ObjectMixerOutliner::FComponentSelector::operator ()

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 44 · prototype

```
bool ObjectMixerOutliner::FComponentSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,UActorComponent * & DataOut) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176284)

<a id="sym-176928"></a>

## ObjectMixerOutliner::FWeakActorSelector::operator ()

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 50 · prototype

```
bool ObjectMixerOutliner::FWeakActorSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,TWeakObjectPtr<AActor> & DataOut) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176285)

<a id="sym-176929"></a>

## ObjectMixerOutliner::FActorSelector::operator ()

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 58 · prototype

```
bool ObjectMixerOutliner::FActorSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,AActor * & ActorPtrOut) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176286)

<a id="sym-176930"></a>

## ObjectMixerOutliner::FActorHandleSelector::operator ()

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 64 · prototype

```
bool ObjectMixerOutliner::FActorHandleSelector::operator ()(const TWeakPtr<ISceneOutlinerTreeItem> & Item,FWorldPartitionHandle & ActorHandleOut) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176287)

<a id="sym-176931"></a>

## ObjectMixerOutliner::FFolderPathSelector::operator ()

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 69 · prototype

```
bool ObjectMixerOutliner::FFolderPathSelector::operator ()(TWeakPtr<ISceneOutlinerTreeItem> Item,FFolder & DataOut) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176288)

<a id="sym-176932"></a>

## ObjectMixerOutliner::FObjectSelector::operator ()

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 74 · prototype

```
bool ObjectMixerOutliner::FObjectSelector::operator ()(TWeakPtr<ISceneOutlinerTreeItem> Item,UObject * & OutObject)
```

[Разбор связанной реализации](symbols-0177.md#sym-176289)

<a id="sym-176933"></a>

## UObjectMixerOutlinerModeEditorConfig::Initialize

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 131 · function

```
void UObjectMixerOutlinerModeEditorConfig::Initialize()
```

AST · строки 131–138

```
133 Если (!Instance)
135   Записывает в Instance значение NewObject<UObjectMixerOutlinerModeEditorConfig>()
136   Вызывает Instance->AddToRoot()
```

<a id="sym-176934"></a>

## FObjectMixerOutlinerModeParams::FObjectMixerOutlinerModeParams

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 150 · function

```
FObjectMixerOutlinerModeParams::FObjectMixerOutlinerModeParams()
```

AST · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-176935"></a>

## FObjectMixerOutlinerModeParams::FObjectMixerOutlinerModeParams

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 152 · function

```
FObjectMixerOutlinerModeParams::FObjectMixerOutlinerModeParams(SSceneOutliner * InSceneOutliner,const TWeakObjectPtr<UWorld> & InSpecifiedWorldToDisplay=nullptr,bool bInHideComponents=true,bool bInHideLevelInstanceHierarchy=true,bool bInHideUnloadedActors=true,bool bInHideEmptyFolders=true,bool bInHideActorWithNoComponent=true)
```

AST · строки 152–160

```
157 Инициализирует — : FActorModeParams(InSceneOutliner, InSpecifiedWorldToDisplay, bInHideComponents, bInHideLevelInstanceHierarchy, bInHideUnloadedActors, bInHideEmptyFolders)
159 Записывает в bHideActorWithNoComponent значение bInHideActorWithNoComponent
```

<a id="sym-176936"></a>

## FObjectMixerOutlinerMode::FObjectMixerOutlinerMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 173 · prototype

```
UE_API FObjectMixerOutlinerMode::FObjectMixerOutlinerMode(const FObjectMixerOutlinerModeParams & Params,const TSharedRef<FObjectMixerEditorList> InListModel)
```

[Разбор связанной реализации](symbols-0177.md#sym-176290)

<a id="sym-176937"></a>

## FObjectMixerOutlinerMode::~FObjectMixerOutlinerMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 174 · prototype

```
UE_API FObjectMixerOutlinerMode::~FObjectMixerOutlinerMode()
```

[Разбор связанной реализации](symbols-0177.md#sym-176306)

<a id="sym-176938"></a>

## FObjectMixerOutlinerMode::GetListModelPtr

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 176 · function

```
TWeakPtr<FObjectMixerEditorList> FObjectMixerOutlinerMode::GetListModelPtr() const
```

AST · строки 176–179

```
178 Возвращает ListModelPtr
```

<a id="sym-176939"></a>

## FObjectMixerOutlinerMode::GetSceneOutliner

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 181 · function

```
SSceneOutliner * FObjectMixerOutlinerMode::GetSceneOutliner() const
```

AST · строки 181–184

```
183 Возвращает SceneOutliner
```

<a id="sym-176940"></a>

## FObjectMixerOutlinerMode::GetTreeViewMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 189 · prototype

```
UE_API EObjectMixerTreeViewMode FObjectMixerOutlinerMode::GetTreeViewMode() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176347)

Комментарий исходника

```
Determines the style of the tree (flat list or hierarchy)
```

<a id="sym-176941"></a>

## FObjectMixerOutlinerMode::SetTreeViewMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 193 · prototype

```
UE_API void FObjectMixerOutlinerMode::SetTreeViewMode(EObjectMixerTreeViewMode InViewMode)
```

[Разбор связанной реализации](symbols-0177.md#sym-176348)

Комментарий исходника

```
Determine the style of the tree (flat list or hierarchy)
```

<a id="sym-176942"></a>

## FObjectMixerOutlinerMode::GetRepresentingWorld

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 195 · prototype

```
UE_API UWorld * FObjectMixerOutlinerMode::GetRepresentingWorld()
```

[Разбор связанной реализации](symbols-0177.md#sym-176333)

<a id="sym-176943"></a>

## FObjectMixerOutlinerMode::IsInteractive

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 198 · function

```
bool FObjectMixerOutlinerMode::IsInteractive() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 198–198

```
198 Возвращает true
```

<a id="sym-176944"></a>

## FObjectMixerOutlinerMode::CreateHierarchy

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 199 · prototype

```
UE_API TUniquePtr<ISceneOutlinerHierarchy> FObjectMixerOutlinerMode::CreateHierarchy()
```

[Разбор связанной реализации](symbols-0177.md#sym-176334)

<a id="sym-176945"></a>

## FObjectMixerOutlinerMode::Rebuild

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 200 · prototype

```
UE_API void FObjectMixerOutlinerMode::Rebuild()
```

[Разбор связанной реализации](symbols-0177.md#sym-176335)

<a id="sym-176946"></a>

## FObjectMixerOutlinerMode::GetTypeSortPriority

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 201 · prototype

```
UE_API int32 FObjectMixerOutlinerMode::GetTypeSortPriority(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176336)

<a id="sym-176947"></a>

## FObjectMixerOutlinerMode::CreateFolderPickerMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 202 · prototype

```
UE_API FCreateSceneOutlinerMode FObjectMixerOutlinerMode::CreateFolderPickerMode(const FFolder::FRootObject & InRootObject=FFolder::GetInvalidRootObject ()) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176449)

<a id="sym-176948"></a>

## FObjectMixerOutlinerMode::CreateViewContent

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 203 · prototype

```
UE_API void FObjectMixerOutlinerMode::CreateViewContent(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0177.md#sym-176349)

<a id="sym-176949"></a>

## FObjectMixerOutlinerMode::CreateDragDropOperation

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 204 · prototype

```
UE_API TSharedPtr<FDragDropOperation> FObjectMixerOutlinerMode::CreateDragDropOperation(const FPointerEvent & MouseEvent,const TArray<FSceneOutlinerTreeItemPtr> & InTreeItems) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176413)

<a id="sym-176950"></a>

## FObjectMixerOutlinerMode::ParseDragDrop

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 205 · prototype

```
UE_API bool FObjectMixerOutlinerMode::ParseDragDrop(FSceneOutlinerDragDropPayload & OutPayload,const FDragDropOperation & Operation) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176414)

<a id="sym-176951"></a>

## FObjectMixerOutlinerMode::ValidateDrop

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 206 · prototype

```
UE_API FSceneOutlinerDragValidationInfo FObjectMixerOutlinerMode::ValidateDrop(const ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176425)

<a id="sym-176952"></a>

## FObjectMixerOutlinerMode::CreateContextMenu

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 207 · prototype

```
UE_API TSharedPtr<SWidget> FObjectMixerOutlinerMode::CreateContextMenu()
```

[Разбор связанной реализации](symbols-0177.md#sym-176386)

<a id="sym-176953"></a>

## FObjectMixerOutlinerMode::OnItemAdded

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 208 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnItemAdded(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-0177.md#sym-176387)

<a id="sym-176954"></a>

## FObjectMixerOutlinerMode::OnItemRemoved

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 209 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnItemRemoved(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-0177.md#sym-176388)

<a id="sym-176955"></a>

## FObjectMixerOutlinerMode::OnItemSelectionChanged

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 210 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr Item,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

[Разбор связанной реализации](symbols-0177.md#sym-176393)

<a id="sym-176956"></a>

## FObjectMixerOutlinerMode::OnItemDoubleClick

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 211 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-0177.md#sym-176396)

<a id="sym-176957"></a>

## FObjectMixerOutlinerMode::OnFilterTextCommited

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 212 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnFilterTextCommited(FSceneOutlinerItemSelection & Selection,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0177.md#sym-176397)

<a id="sym-176958"></a>

## FObjectMixerOutlinerMode::OnItemPassesFilters

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 213 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnItemPassesFilters(const ISceneOutlinerTreeItem & Item)
```

[Разбор связанной реализации](symbols-0177.md#sym-176398)

<a id="sym-176959"></a>

## FObjectMixerOutlinerMode::OnKeyDown

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 214 · prototype

```
UE_API FReply FObjectMixerOutlinerMode::OnKeyDown(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0177.md#sym-176399)

<a id="sym-176960"></a>

## FObjectMixerOutlinerMode::OnDuplicateSelected

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 215 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnDuplicateSelected()
```

[Разбор связанной реализации](symbols-0177.md#sym-176452)

<a id="sym-176961"></a>

## FObjectMixerOutlinerMode::OnDrop

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 216 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnDrop(ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176426)

<a id="sym-176962"></a>

## FObjectMixerOutlinerMode::CanRenameItem

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 217 · prototype

```
UE_API bool FObjectMixerOutlinerMode::CanRenameItem(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176402)

<a id="sym-176963"></a>

## FObjectMixerOutlinerMode::GetStatusText

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 218 · prototype

```
UE_API FText FObjectMixerOutlinerMode::GetStatusText() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176337)

<a id="sym-176964"></a>

## FObjectMixerOutlinerMode::GetStatusTextColor

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 219 · prototype

```
UE_API FSlateColor FObjectMixerOutlinerMode::GetStatusTextColor() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176338)

<a id="sym-176965"></a>

## FObjectMixerOutlinerMode::GetSelectionMode

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 220 · function

```
ESelectionMode::Type FObjectMixerOutlinerMode::GetSelectionMode() const
```

AST · строки 220–220

```
220 Возвращает ESelectionMode::Multi
```

<a id="sym-176966"></a>

## FObjectMixerOutlinerMode::SupportsKeyboardFocus

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 221 · function

```
bool FObjectMixerOutlinerMode::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 221–221

```
221 Возвращает true
```

<a id="sym-176967"></a>

## FObjectMixerOutlinerMode::ShouldShowFolders

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 222 · function

```
bool FObjectMixerOutlinerMode::ShouldShowFolders() const
```

AST · строки 222–222

```
222 Возвращает GetTreeViewMode() == EObjectMixerTreeViewMode::Folders
```

<a id="sym-176968"></a>

## FObjectMixerOutlinerMode::SupportsCreateNewFolder

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 223 · function

```
bool FObjectMixerOutlinerMode::SupportsCreateNewFolder() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 223–223

```
223 Возвращает true
```

<a id="sym-176969"></a>

## FObjectMixerOutlinerMode::ShowStatusBar

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 224 · function

```
bool FObjectMixerOutlinerMode::ShowStatusBar() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 224–224

```
224 Возвращает true
```

<a id="sym-176970"></a>

## FObjectMixerOutlinerMode::ShowViewButton

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 225 · function

```
bool FObjectMixerOutlinerMode::ShowViewButton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 225–225

```
225 Возвращает true
```

<a id="sym-176971"></a>

## FObjectMixerOutlinerMode::ShowFilterOptions

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 226 · function

```
bool FObjectMixerOutlinerMode::ShowFilterOptions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 226–226

```
226 Возвращает true
```

<a id="sym-176972"></a>

## FObjectMixerOutlinerMode::CanDelete

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 227 · prototype

```
UE_API bool FObjectMixerOutlinerMode::CanDelete() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176400)

<a id="sym-176973"></a>

## FObjectMixerOutlinerMode::CanRename

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 228 · prototype

```
UE_API bool FObjectMixerOutlinerMode::CanRename() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176401)

<a id="sym-176974"></a>

## FObjectMixerOutlinerMode::CanCut

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 229 · prototype

```
UE_API bool FObjectMixerOutlinerMode::CanCut() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176403)

<a id="sym-176975"></a>

## FObjectMixerOutlinerMode::CanCopy

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 230 · prototype

```
UE_API bool FObjectMixerOutlinerMode::CanCopy() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176404)

<a id="sym-176976"></a>

## FObjectMixerOutlinerMode::CanPaste

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 231 · prototype

```
UE_API bool FObjectMixerOutlinerMode::CanPaste() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176405)

<a id="sym-176977"></a>

## FObjectMixerOutlinerMode::CanSupportDragAndDrop

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 232 · function

```
bool FObjectMixerOutlinerMode::CanSupportDragAndDrop() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 232–232

```
232 Возвращает true
```

<a id="sym-176978"></a>

## FObjectMixerOutlinerMode::CanCustomizeToolbar

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 233 · function

```
bool FObjectMixerOutlinerMode::CanCustomizeToolbar() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 233–233

```
233 Возвращает true
```

<a id="sym-176979"></a>

## FObjectMixerOutlinerMode::HasErrors

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 234 · prototype

```
UE_API bool FObjectMixerOutlinerMode::HasErrors() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176406)

<a id="sym-176980"></a>

## FObjectMixerOutlinerMode::GetErrorsText

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 235 · prototype

```
UE_API FText FObjectMixerOutlinerMode::GetErrorsText() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176408)

<a id="sym-176981"></a>

## FObjectMixerOutlinerMode::RepairErrors

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 236 · prototype

```
UE_API void FObjectMixerOutlinerMode::RepairErrors() const
```

[Разбор связанной реализации](symbols-0177.md#sym-176409)

<a id="sym-176982"></a>

## FObjectMixerOutlinerMode::CreateNewFolder

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 237 · prototype

```
UE_API FFolder FObjectMixerOutlinerMode::CreateNewFolder()
```

[Разбор связанной реализации](symbols-0177.md#sym-176434)

<a id="sym-176983"></a>

## FObjectMixerOutlinerMode::GetFolder

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 238 · prototype

```
UE_API FFolder FObjectMixerOutlinerMode::GetFolder(const FFolder & ParentPath,const FName & LeafName)
```

[Разбор связанной реализации](symbols-0177.md#sym-176435)

<a id="sym-176984"></a>

## FObjectMixerOutlinerMode::CreateFolder

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 239 · prototype

```
UE_API bool FObjectMixerOutlinerMode::CreateFolder(const FFolder & NewFolder)
```

[Разбор связанной реализации](symbols-0177.md#sym-176436)

<a id="sym-176985"></a>

## FObjectMixerOutlinerMode::ReparentItemToFolder

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 240 · prototype

```
UE_API bool FObjectMixerOutlinerMode::ReparentItemToFolder(const FFolder & FolderPath,const FSceneOutlinerTreeItemPtr & Item)
```

[Разбор связанной реализации](symbols-0177.md#sym-176437)

<a id="sym-176986"></a>

## FObjectMixerOutlinerMode::SelectFoldersDescendants

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 241 · prototype

```
UE_API void FObjectMixerOutlinerMode::SelectFoldersDescendants(const TArray<FFolderTreeItem * > & FolderItems,bool bSelectImmediateChildrenOnly)
```

[Разбор связанной реализации](symbols-0177.md#sym-176443)

<a id="sym-176987"></a>

## FObjectMixerOutlinerMode::PinItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 242 · prototype

```
UE_API void FObjectMixerOutlinerMode::PinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems)
```

[Разбор связанной реализации](symbols-0177.md#sym-176445)

<a id="sym-176988"></a>

## FObjectMixerOutlinerMode::UnpinItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 243 · prototype

```
UE_API void FObjectMixerOutlinerMode::UnpinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems)
```

[Разбор связанной реализации](symbols-0177.md#sym-176447)

<a id="sym-176989"></a>

## FObjectMixerOutlinerMode::CanPinItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 244 · prototype

```
UE_API bool FObjectMixerOutlinerMode::CanPinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176444)

<a id="sym-176990"></a>

## FObjectMixerOutlinerMode::CanUnpinItems

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 245 · prototype

```
UE_API bool FObjectMixerOutlinerMode::CanUnpinItems(const TArray<FSceneOutlinerTreeItemPtr> & InItems) const
```

[Разбор связанной реализации](symbols-0177.md#sym-176446)

<a id="sym-176991"></a>

## FObjectMixerOutlinerMode::SynchronizeSelection

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 246 · prototype

```
UE_API void FObjectMixerOutlinerMode::SynchronizeSelection()
```

[Разбор связанной реализации](symbols-0177.md#sym-176448)

<a id="sym-176992"></a>

## FObjectMixerOutlinerMode::OnComponentsUpdated

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 252 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnComponentsUpdated()
```

[Разбор связанной реализации](symbols-0177.md#sym-176389)

Комментарий исходника

```
Called by the engine when a component is updated
```

<a id="sym-176993"></a>

## FObjectMixerOutlinerMode::OnLevelActorDeleted

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 254 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnLevelActorDeleted(AActor * Actor)
```

[Разбор связанной реализации](symbols-0177.md#sym-176390)

Комментарий исходника

```
Called by the engine when an actor is deleted
```

<a id="sym-176994"></a>

## FObjectMixerOutlinerMode::OnSelectUnloadedActors

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 257 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnSelectUnloadedActors(const TArray<FGuid> & ActorGuids)
```

[Разбор связанной реализации](symbols-0177.md#sym-176391)

Комментарий исходника

```
Called by the editor to allow selection of unloaded actors
```

<a id="sym-176995"></a>

## FObjectMixerOutlinerMode::OnActorDescInstanceRemoved

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 260 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnActorDescInstanceRemoved(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-0177.md#sym-176392)

Комментарий исходника

```
Called when an actor desc instance is removed
```

<a id="sym-176996"></a>

## FObjectMixerOutlinerMode::OnActorDescRemoved

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 263 · function

```
void FObjectMixerOutlinerMode::OnActorDescRemoved(FWorldPartitionActorDesc * InActorDesc)
```

AST · строки 263–263

```
263 Пустое тело функции.
```

<a id="sym-176997"></a>

## FObjectMixerOutlinerMode::OnEditCutActorsBegin

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 266 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnEditCutActorsBegin()
```

[Разбор связанной реализации](symbols-0177.md#sym-176453)

Комментарий исходника

```
Called by engine when edit cut actors begins
```

<a id="sym-176998"></a>

## FObjectMixerOutlinerMode::OnEditCutActorsEnd

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 269 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnEditCutActorsEnd()
```

[Разбор связанной реализации](symbols-0177.md#sym-176454)

Комментарий исходника

```
Called by engine when edit cut actors ends
```

<a id="sym-176999"></a>

## FObjectMixerOutlinerMode::OnEditCopyActorsBegin

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 272 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnEditCopyActorsBegin()
```

[Разбор связанной реализации](symbols-0177.md#sym-176455)

Комментарий исходника

```
Called by engine when edit copy actors begins
```

<a id="sym-177000"></a>

## FObjectMixerOutlinerMode::OnEditCopyActorsEnd

Plugins/Editor/ObjectMixer/ObjectMixer/Source/ObjectMixer/Public/Views/List/Modes/ObjectMixerOutlinerMode.h, строка 275 · prototype

```
UE_API void FObjectMixerOutlinerMode::OnEditCopyActorsEnd()
```

[Разбор связанной реализации](symbols-0177.md#sym-176456)

Комментарий исходника

```
Called by engine when edit copy actors ends
```

