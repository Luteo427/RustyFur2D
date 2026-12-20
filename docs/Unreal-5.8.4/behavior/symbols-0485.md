# Записи 484001–485000

[По модулям](README.md) · [Предыдущий том](symbols-0484.md) · [Следующий том](symbols-0486.md)

<a id="sym-484001"></a>

## FMetaHumanToolkitBase::SetMediaTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 104 · prototype

```
UE_API void FMetaHumanToolkitBase::SetMediaTrack(EMediaTrackType InTrackType,TSubclassOf<class UMetaHumanMovieSceneMediaTrack> InTrackClass,class UImgMediaSource * InImageSequence,FTimecode InTimecode,FFrameNumber InStartFrameOffset=0)
```

[Разбор связанной реализации](symbols-0484.md#sym-483803)

Комментарий исходника

```
Set or create a media track with the given image sequence
```

<a id="sym-484002"></a>

## FMetaHumanToolkitBase::SetMediaTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 105 · prototype

```
UE_API void FMetaHumanToolkitBase::SetMediaTrack(TSubclassOf<class UMovieSceneAudioTrack> InTrackClass,class USoundBase * InAudio,FTimecode InTimecode,FFrameNumber InStartFrameOffset=0)
```

[Разбор связанной реализации](symbols-0484.md#sym-483805)

<a id="sym-484003"></a>

## FMetaHumanToolkitBase::ClearMediaTracks

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 108 · prototype

```
UE_API void FMetaHumanToolkitBase::ClearMediaTracks()
```

[Разбор связанной реализации](symbols-0484.md#sym-483806)

Комментарий исходника

```
Removes all media tracks from sequencer
```

<a id="sym-484004"></a>

## FMetaHumanToolkitBase::ChannelContainsKey

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 111 · prototype

```
UE_API bool FMetaHumanToolkitBase::ChannelContainsKey(class UMetaHumanMovieSceneMediaTrack * InMediaTrack,const FFrameNumber & InFrameTime) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483807)

Комментарий исходника

```
Returns true if the given media track has a key in the given frame time
```

<a id="sym-484005"></a>

## FMetaHumanToolkitBase::HandleSequencerGlobalTimeChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 114 · prototype

```
UE_API void FMetaHumanToolkitBase::HandleSequencerGlobalTimeChanged()
```

[Разбор связанной реализации](symbols-0484.md#sym-483808)

Комментарий исходника

```
Called when the global time in sequencer changes
```

<a id="sym-484006"></a>

## FMetaHumanToolkitBase::HandleSequencerMovieSceneDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 117 · function

```
void FMetaHumanToolkitBase::HandleSequencerMovieSceneDataChanged(EMovieSceneDataChangeType InDataChangeType)
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-484007"></a>

## FMetaHumanToolkitBase::HandleSequencerKeyAdded

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 120 · function

```
void FMetaHumanToolkitBase::HandleSequencerKeyAdded(struct FMovieSceneChannel * InChannel,const TArray<struct FKeyAddOrDeleteEventItem> & InItems)
```

AST · строки 120–120

```
120 Пустое тело функции.
```

<a id="sym-484008"></a>

## FMetaHumanToolkitBase::HandleSequencerKeyRemoved

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 123 · function

```
void FMetaHumanToolkitBase::HandleSequencerKeyRemoved(struct FMovieSceneChannel * InChannel,const TArray<struct FKeyAddOrDeleteEventItem> & InItems)
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-484009"></a>

## FMetaHumanToolkitBase::HandleFootageDepthDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 126 · function

```
void FMetaHumanToolkitBase::HandleFootageDepthDataChanged(float InNear,float InFar)
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-484010"></a>

## FMetaHumanToolkitBase::HandleMeshDepthDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 129 · function

```
void FMetaHumanToolkitBase::HandleMeshDepthDataChanged(float InNear,float InFar)
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-484011"></a>

## FMetaHumanToolkitBase::HandleDepthMapVisibilityChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 132 · prototype

```
UE_API void FMetaHumanToolkitBase::HandleDepthMapVisibilityChanged(bool bInDepthMapVisibility)
```

[Разбор связанной реализации](symbols-0484.md#sym-483804)

Комментарий исходника

```
Called when mesh depth map visibility changes.
```

<a id="sym-484012"></a>

## FMetaHumanToolkitBase::HandleUndoOrRedoTransaction

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 137 · function

```
void FMetaHumanToolkitBase::HandleUndoOrRedoTransaction(const class FTransaction * InTransaction)
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-484013"></a>

## FMetaHumanToolkitBase::CreateDepthMeshComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 140 · prototype

```
UE_API void FMetaHumanToolkitBase::CreateDepthMeshComponent(class UCameraCalibration * InCameraCalibration)
```

[Разбор связанной реализации](symbols-0484.md#sym-483810)

Комментарий исходника

```
Creates the depth mesh visualization component using the information from the given camera calibration
```

<a id="sym-484014"></a>

## FMetaHumanToolkitBase::SetDepthMeshTexture

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 143 · prototype

```
UE_API void FMetaHumanToolkitBase::SetDepthMeshTexture(class UTexture * InDepthTexture)
```

[Разбор связанной реализации](symbols-0484.md#sym-483813)

Комментарий исходника

```
Uses the given texture as input for the depth mesh component
```

<a id="sym-484015"></a>

## FMetaHumanToolkitBase::DestroyDepthMeshComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 146 · prototype

```
UE_API void FMetaHumanToolkitBase::DestroyDepthMeshComponent()
```

[Разбор связанной реализации](symbols-0484.md#sym-483814)

Комментарий исходника

```
Destroys the depth mesh component
```

<a id="sym-484016"></a>

## FMetaHumanToolkitBase::HandleDepthMeshMaterialCompiled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 149 · prototype

```
UE_API void FMetaHumanToolkitBase::HandleDepthMeshMaterialCompiled(UMaterialInterface * InMaterialInterface)
```

[Разбор связанной реализации](symbols-0484.md#sym-483811)

Комментарий исходника

```
Called when depth mesh material is compiled. Used to invalidate the scene capture components
```

<a id="sym-484017"></a>

## FMetaHumanToolkitBase::HandleMapChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 152 · prototype

```
UE_API void FMetaHumanToolkitBase::HandleMapChanged(UWorld * InNewWorld,EMapChangeType InMapChangeType)
```

[Разбор связанной реализации](symbols-0484.md#sym-483812)

Комментарий исходника

```
Called when level is changed
```

<a id="sym-484018"></a>

## FMetaHumanToolkitBase::CreatePreviewScene

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 157 · prototype

```
UE_API void FMetaHumanToolkitBase::CreatePreviewScene()
```

[Разбор связанной реализации](symbols-0484.md#sym-483815)

Комментарий исходника

```
Creates the preview scene that will be displayed in the viewport
```

<a id="sym-484019"></a>

## FMetaHumanToolkitBase::CreateSequencerTimeline

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 160 · prototype

```
UE_API void FMetaHumanToolkitBase::CreateSequencerTimeline()
```

[Разбор связанной реализации](symbols-0484.md#sym-483816)

Комментарий исходника

```
Creates the sequencer objects
```

<a id="sym-484020"></a>

## FMetaHumanToolkitBase::GetMetaHumanEditorViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 163 · prototype

```
UE_API TSharedRef<class FMetaHumanEditorViewportClient> FMetaHumanToolkitBase::GetMetaHumanEditorViewportClient() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483818)

Комментарий исходника

```
Returns the viewport client as a FMetaHumanEditorViewportClient
```

<a id="sym-484021"></a>

## FMetaHumanToolkitBase::RatchetMovieSceneDisplayRate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 215 · prototype

```
UE_API void FMetaHumanToolkitBase::RatchetMovieSceneDisplayRate(FFrameRate InFrameRate)
```

[Разбор связанной реализации](symbols-0484.md#sym-483819)

Комментарий исходника

```
Increases the display rate of the movie scene if the supplied rate is higher
```

<a id="sym-484022"></a>

## FMetaHumanToolkitBase::ResetMovieSceneDisplayRate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitBase.h, строка 221 · prototype

```
UE_API void FMetaHumanToolkitBase::ResetMovieSceneDisplayRate()
```

[Разбор связанной реализации](symbols-0484.md#sym-483820)

Комментарий исходника

```
Resets the display rate of the movie scene to a low value, so that the ratcheting 
function will increase the value as new tracks get added
```

<a id="sym-484023"></a>

## FMetaHumanToolkitCommands::FMetaHumanToolkitCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitCommands.h, строка 14 · prototype

```
FMetaHumanToolkitCommands::FMetaHumanToolkitCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-484024"></a>

## FMetaHumanToolkitCommands::RegisterCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitCommands.h, строка 17 · prototype

```
void FMetaHumanToolkitCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0484.md#sym-483822)

Комментарий исходника

```
~Begin TCommands<> interface
```

<a id="sym-484025"></a>

## FMetaHumanToolkitStyle::Get

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitStyle.h, строка 13 · prototype

```
UE_API FMetaHumanToolkitStyle & FMetaHumanToolkitStyle::Get()
```

[Разбор связанной реализации](symbols-0484.md#sym-483828)

<a id="sym-484026"></a>

## FMetaHumanToolkitStyle::Register

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitStyle.h, строка 15 · prototype

```
UE_API void FMetaHumanToolkitStyle::Register()
```

[Разбор связанной реализации](symbols-0484.md#sym-483826)

<a id="sym-484027"></a>

## FMetaHumanToolkitStyle::Unregister

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitStyle.h, строка 16 · prototype

```
UE_API void FMetaHumanToolkitStyle::Unregister()
```

[Разбор связанной реализации](symbols-0484.md#sym-483827)

<a id="sym-484028"></a>

## FMetaHumanToolkitStyle::FMetaHumanToolkitStyle

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/MetaHumanToolkitStyle.h, строка 19 · prototype

```
UE_API FMetaHumanToolkitStyle::FMetaHumanToolkitStyle()
```

[Разбор связанной реализации](symbols-0484.md#sym-483825)

<a id="sym-484029"></a>

## SMetaHumanEditorViewport::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewport.h, строка 22 · function

```
SMetaHumanEditorViewport::SLATE_BEGIN_ARGS(SMetaHumanEditorViewport)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-484030"></a>

## SMetaHumanEditorViewport::SLATE_DEFAULT_SLOT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewport.h, строка 25 · prototype

```
SMetaHumanEditorViewport::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

Комментарий исходника

```
Extra content to display in the bottom of the viewport
```

<a id="sym-484031"></a>

## SMetaHumanEditorViewport::GetTrackerImageViewer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewport.h, строка 41 · prototype

```
UE_API TSharedRef<SMetaHumanOverlayWidget<STrackerImageViewer>> SMetaHumanEditorViewport::GetTrackerImageViewer() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483831)

Комментарий исходника

```
Returns a reference to the STrackerImageViewer we are controlling
```

<a id="sym-484032"></a>

## SMetaHumanEditorViewport::Tick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewport.h, строка 44 · prototype

```
UE_API void SMetaHumanEditorViewport::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0484.md#sym-483832)

Комментарий исходника

```
~Begin SAssetEditorViewport interface
```

<a id="sym-484033"></a>

## SMetaHumanEditorViewport::BindCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewport.h, строка 45 · prototype

```
UE_API void SMetaHumanEditorViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0484.md#sym-483833)

<a id="sym-484034"></a>

## SMetaHumanEditorViewport::PopulateViewportOverlays

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewport.h, строка 46 · prototype

```
UE_API void SMetaHumanEditorViewport::PopulateViewportOverlays(TSharedRef<SOverlay> InOverlay)
```

[Разбор связанной реализации](symbols-0484.md#sym-483834)

<a id="sym-484035"></a>

## SMetaHumanEditorViewport::OnFocusViewportToSelection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewport.h, строка 47 · prototype

```
UE_API void SMetaHumanEditorViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0484.md#sym-483835)

<a id="sym-484036"></a>

## SMetaHumanEditorViewport::OnKeyDown

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewport.h, строка 48 · prototype

```
UE_API FReply SMetaHumanEditorViewport::OnKeyDown(const FGeometry & InMyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0484.md#sym-483836)

<a id="sym-484037"></a>

## SMetaHumanEditorViewport::IsShowingCurvesForCurrentView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewport.h, строка 53 · prototype

```
UE_API bool SMetaHumanEditorViewport::IsShowingCurvesForCurrentView() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483837)

<a id="sym-484038"></a>

## SMetaHumanEditorViewport::IsShowingPointsForCurrentView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewport.h, строка 54 · prototype

```
UE_API bool SMetaHumanEditorViewport::IsShowingPointsForCurrentView() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483838)

<a id="sym-484039"></a>

## SMetaHumanEditorViewport::GetMetaHumanViewportClient

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewport.h, строка 56 · prototype

```
UE_API TSharedRef<class FMetaHumanEditorViewportClient> SMetaHumanEditorViewport::GetMetaHumanViewportClient() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483839)

<a id="sym-484040"></a>

## DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 19 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCamSpeedChanged,int32)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCamSpeedChanged,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-484041"></a>

## DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 20 · prototype

```
DECLARE_DELEGATE_OneParam(FOnCamSpeedScalarChanged,float)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCamSpeedScalarChanged,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-484042"></a>

## SMetaHumanEditorViewportToolBar::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 27 · function

```
SMetaHumanEditorViewportToolBar::SLATE_BEGIN_ARGS(SMetaHumanEditorViewportToolBar)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-484043"></a>

## SMetaHumanEditorViewportToolBar::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 29 · prototype

```
SMetaHumanEditorViewportToolBar::SLATE_ARGUMENT(TSharedPtr<class FUICommandList>,ViewportCommandList)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-484044"></a>

## SMetaHumanEditorViewportToolBar::GetShowAVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 41 · prototype

```
UE_API EVisibility SMetaHumanEditorViewportToolBar::GetShowAVisibility() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483856)

<a id="sym-484045"></a>

## SMetaHumanEditorViewportToolBar::GetShowBVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 42 · prototype

```
UE_API EVisibility SMetaHumanEditorViewportToolBar::GetShowBVisibility() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483857)

<a id="sym-484046"></a>

## SMetaHumanEditorViewportToolBar::CreateViewMenuWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 45 · prototype

```
UE_API TSharedRef<SWidget> SMetaHumanEditorViewportToolBar::CreateViewMenuWidget(EABImageViewMode InViewMode)
```

[Разбор связанной реализации](symbols-0484.md#sym-483858)

<a id="sym-484047"></a>

## SMetaHumanEditorViewportToolBar::CreateViewMixToggleWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 46 · prototype

```
UE_API TSharedRef<SWidget> SMetaHumanEditorViewportToolBar::CreateViewMixToggleWidget()
```

[Разбор связанной реализации](symbols-0484.md#sym-483852)

<a id="sym-484048"></a>

## SMetaHumanEditorViewportToolBar::CreateABToggleWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 47 · prototype

```
UE_API TSharedRef<SWidget> SMetaHumanEditorViewportToolBar::CreateABToggleWidget()
```

[Разбор связанной реализации](symbols-0484.md#sym-483859)

<a id="sym-484049"></a>

## SMetaHumanEditorViewportToolBar::CreateCameraOptionsToolbarButtonWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 48 · prototype

```
UE_API TSharedRef<SWidget> SMetaHumanEditorViewportToolBar::CreateCameraOptionsToolbarButtonWidget()
```

[Разбор связанной реализации](symbols-0484.md#sym-483866)

<a id="sym-484050"></a>

## SMetaHumanEditorViewportToolBar::FillDisplayOptionsForViewMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 49 · prototype

```
UE_API TSharedRef<SWidget> SMetaHumanEditorViewportToolBar::FillDisplayOptionsForViewMenu(EABImageViewMode InViewMode)
```

[Разбор связанной реализации](symbols-0484.md#sym-483865)

<a id="sym-484051"></a>

## SMetaHumanEditorViewportToolBar::EnterSingleScreenView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 52 · function

```
void SMetaHumanEditorViewportToolBar::EnterSingleScreenView()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-484052"></a>

## SMetaHumanEditorViewportToolBar::EnterMultiScreenView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 53 · function

```
void SMetaHumanEditorViewportToolBar::EnterMultiScreenView()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-484053"></a>

## SMetaHumanEditorViewportToolBar::EnterSplitScreenView

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 54 · function

```
void SMetaHumanEditorViewportToolBar::EnterSplitScreenView()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-484054"></a>

## SMetaHumanEditorViewportToolBar::MultiScreenViewIsChecked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 56 · function

```
bool SMetaHumanEditorViewportToolBar::MultiScreenViewIsChecked() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-484055"></a>

## SMetaHumanEditorViewportToolBar::SplitScreenViewIsChecked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 57 · function

```
bool SMetaHumanEditorViewportToolBar::SplitScreenViewIsChecked() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-484056"></a>

## SMetaHumanEditorViewportToolBar::SingleViewIsChecked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 58 · function

```
bool SMetaHumanEditorViewportToolBar::SingleViewIsChecked() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 58–58

```
58 Возвращает false
```

<a id="sym-484057"></a>

## SMetaHumanEditorViewportToolBar::CanChangeFOV

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 61 · prototype

```
UE_API bool SMetaHumanEditorViewportToolBar::CanChangeFOV() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483867)

Комментарий исходника

```
Field of View options
```

<a id="sym-484058"></a>

## SMetaHumanEditorViewportToolBar::GetFOVValue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 62 · prototype

```
UE_API TOptional<float> SMetaHumanEditorViewportToolBar::GetFOVValue() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483868)

<a id="sym-484059"></a>

## SMetaHumanEditorViewportToolBar::HandleFOVValueChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 63 · prototype

```
UE_API void SMetaHumanEditorViewportToolBar::HandleFOVValueChanged(float InNewValue)
```

[Разбор связанной реализации](symbols-0484.md#sym-483869)

<a id="sym-484060"></a>

## SMetaHumanEditorViewportToolBar::CanChangeFootageDepthData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 66 · prototype

```
UE_API bool SMetaHumanEditorViewportToolBar::CanChangeFootageDepthData() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483870)

Комментарий исходника

```
Depth data
```

<a id="sym-484061"></a>

## SMetaHumanEditorViewportToolBar::GetFootageDepthDataNear

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 67 · prototype

```
UE_API TOptional<float> SMetaHumanEditorViewportToolBar::GetFootageDepthDataNear() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483871)

<a id="sym-484062"></a>

## SMetaHumanEditorViewportToolBar::HandleFootageDepthDataNearChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 68 · prototype

```
UE_API void SMetaHumanEditorViewportToolBar::HandleFootageDepthDataNearChanged(float InNewValue)
```

[Разбор связанной реализации](symbols-0484.md#sym-483872)

<a id="sym-484063"></a>

## SMetaHumanEditorViewportToolBar::GetFootageDepthDataFar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 69 · prototype

```
UE_API TOptional<float> SMetaHumanEditorViewportToolBar::GetFootageDepthDataFar() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483873)

<a id="sym-484064"></a>

## SMetaHumanEditorViewportToolBar::HandleFootageDepthDataFarChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 70 · prototype

```
UE_API void SMetaHumanEditorViewportToolBar::HandleFootageDepthDataFarChanged(float InNewValue)
```

[Разбор связанной реализации](symbols-0484.md#sym-483874)

<a id="sym-484065"></a>

## SMetaHumanEditorViewportToolBar::GetCameraSpeedLabel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 84 · prototype

```
UE_API FText SMetaHumanEditorViewportToolBar::GetCameraSpeedLabel() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483876)

Комментарий исходника

```
Camera speed Label callback
```

<a id="sym-484066"></a>

## SMetaHumanEditorViewportToolBar::CreateCameraOptionsDropDownMenuWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 87 · prototype

```
UE_API TSharedRef<SWidget> SMetaHumanEditorViewportToolBar::CreateCameraOptionsDropDownMenuWidget()
```

[Разбор связанной реализации](symbols-0484.md#sym-483875)

Комментарий исходника

```
Creates the widget to display the camera controls
```

<a id="sym-484067"></a>

## SMetaHumanEditorViewportToolBar::GetABToggleButtonATooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 95 · prototype

```
UE_API FText SMetaHumanEditorViewportToolBar::GetABToggleButtonATooltip() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483862)

<a id="sym-484068"></a>

## SMetaHumanEditorViewportToolBar::GetABToggleButtonBTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 96 · prototype

```
UE_API FText SMetaHumanEditorViewportToolBar::GetABToggleButtonBTooltip() const
```

[Разбор связанной реализации](symbols-0484.md#sym-483863)

<a id="sym-484069"></a>

## SMetaHumanEditorViewportToolBar::GetABToggleButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanToolkit/Public/SMetaHumanEditorViewportToolBar.h, строка 97 · prototype

```
UE_API FText SMetaHumanEditorViewportToolBar::GetABToggleButtonTooltip(FText InDefaultTooltipText) const
```

[Разбор связанной реализации](symbols-0484.md#sym-483864)

<a id="sym-484070"></a>

## FMetaHumanAreaOfInterest::GetSlateRect

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/MetaHumanAreaOfInterest.cpp, строка 5 · function

```
FSlateRect FMetaHumanAreaOfInterest::GetSlateRect() const
```

Возвращает результат FSlateRect с аргументами TopLeft, BottomRight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5–8

```
7 Возвращает FSlateRect(TopLeft, BottomRight)
```

<a id="sym-484071"></a>

## FMetaHumanAreaOfInterest::SetFromSlateRect

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/MetaHumanAreaOfInterest.cpp, строка 10 · function

```
void FMetaHumanAreaOfInterest::SetFromSlateRect(const FSlateRect & InSlateRect)
```

AST · строки 10–14

```
12 Записывает в TopLeft значение InSlateRect.GetTopLeft()
13 Записывает в BottomRight значение InSlateRect.GetBottomRight()
```

<a id="sym-484072"></a>

## FMetaHumanAreaOfInterest::GetBox2D

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/MetaHumanAreaOfInterest.cpp, строка 16 · function

```
FBox2D FMetaHumanAreaOfInterest::GetBox2D() const
```

Возвращает результат FBox2D с аргументами TopLeft, BottomRight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает FBox2D(TopLeft, BottomRight)
```

<a id="sym-484073"></a>

## FMetaHumanAreaOfInterest::SetFromBox2D

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/MetaHumanAreaOfInterest.cpp, строка 21 · function

```
void FMetaHumanAreaOfInterest::SetFromBox2D(const FBox2D & InBox)
```

AST · строки 21–25

```
23 Записывает в TopLeft значение InBox.Min
24 Записывает в BottomRight значение InBox.Max
```

<a id="sym-484074"></a>

## UMetaHumanCalibrationSelector::SelectCalibration_Implementation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Selectors/MetaHumanCalibrationSelector.cpp, строка 8 · function

```
UCameraCalibration * UMetaHumanCalibrationSelector::SelectCalibration_Implementation(UFootageCaptureData * InCaptureData,const TArray<UCameraCalibration * > & InCameraCalibrations) const
```

AST · строки 8–18

```
10 Объявляет — TArray<UCameraCalibration*> OrderedCalibration = OrderCalibrations(InCaptureData, InCameraCalibrations);
11 Если (OrderedCalibration.IsEmpty())
13   Возвращает nullptr
17 Возвращает OrderedCalibration[0]
```

<a id="sym-484075"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Selectors/MetaHumanTimecodeBasedSelector.cpp, строка 11 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogTimecodeBasedCalibrationSelector,Log,All)
```

Границы Ctags · строки 11–131

```
15 Объявляет — TArray<UCameraCalibration*> OrderedArray;
17 Если (!InCaptureData)
19   Вызывает UE_LOGF(LogTimecodeBasedCalibrationSelector, Error, "Footage Capture Data isn't provided")
20   Возвращает OrderedArray
23 Если (InCaptureData->ImageSequences.IsEmpty())
25   Вызывает UE_LOGF(LogTimecodeBasedCalibrationSelector, Error, "No image sequences found in the Footage Capture Data [%ls]", *InCaptureData->GetName())
26   Возвращает OrderedArray
29 Если (!InCaptureData->ImageSequences[0])
31   Вызывает UE_LOGF(LogTimecodeBasedCalibrationSelector, Error, "Image sequences can't be null in the Footage Capture Data [%ls]", *InCaptureData->GetName())
32   Возвращает OrderedArray
35 Объявляет — FTimecode Timecode = InCaptureData->ImageSequences[0]->StartTimecode;
36 Объявляет — FFrameRate FrameRate = InCaptureData->ImageSequences[0]->FrameRateOverride;
38 Если (!Timecode.IsValid() || !FrameRate.IsValid() || FrameRate.Numerator == 0)
40   Вызывает UE_LOGF(LogTimecodeBasedCalibrationSelector, Error, "Footage Capture Data [%ls] doesn't contain valid Timecode or Frame Rate information", *InCaptureData->GetName())
41   Возвращает OrderedArray
44 Объявляет — int64 FootageRecordingTimestamp = Timecode.ToTimespan(FrameRate).GetTicks();
46 Объявляет — TArray<TPair<int64, UCameraCalibration*>> OrderedMap;
48 Перебор — for (UCameraCalibration* CameraCalibration : InCameraCalibrations)
50   Если (!CameraCalibration)
53     Переходит к следующей итерации — continue;
56   Объявляет — UCameraCalibrationMetadata* Metadata = UCameraCalibrationMetadata::GetCameraCalibrationMetadata(CameraCalibration);
58   Если (!Metadata)
60     Вызывает UE_LOGF(LogTimecodeBasedCalibrationSelector, Warning, "Ignoring calibration asset [%ls] due to missing metadata.", *CameraCalibration->GetName())
61     Переходит к следующей итерации — continue;
68   Объявляет — static constexpr double MaxReprojectionRMSError = 1.0;
69   Если (FMath::IsNearlyZero(Metadata->ReprojectionRMSError) || Metadata->ReprojectionRMSError > MaxReprojectionRMSError)
71     Вызывает UE_LOGF(LogTimecodeBasedCalibrationSelector, Warning, "Ignoring calibration asset [%ls] due to a high reprojection RMS error (%lf).", *CameraCalibration->GetName(), Metadata->ReprojectionRMSError)
73     Переходит к следующей итерации — continue;
80   Объявляет — static constexpr int32 MinNumberOfFrames = 5;
81   Если (Metadata->SelectedFrames.Num() < MinNumberOfFrames)
83     Вызывает UE_LOGF(LogTimecodeBasedCalibrationSelector, Warning, "Ignoring calibration asset [%ls] due to a low number of frames (%d) used to generate calibration.", *CameraCalibration->GetName(), Metadata->SelectedFrames.Num())
85     Переходит к следующей итерации — continue;
88   Если (!Metadata->GenerationTimecode.IsValid() || !Metadata->GenerationFrameRate.IsValid() || Metadata->GenerationFrameRate.Numerator == 0)
90     Вызывает UE_LOGF(LogTimecodeBasedCalibrationSelector, Warning, "Ignoring calibration asset [%ls] due to invalid timecode (%ls) and frame rate information.", *CameraCalibration->GetName(), *Metadata->GenerationTimecode.ToString())
92     Переходит к следующей итерации — continue;
95   Объявляет — int64 CalibrationRecordingTimestamp = Metadata->GenerationTimecode.ToTimespan(Metadata->GenerationFrameRate).GetTicks();
97   Объявляет — int64 Diff = FMath::Abs(FootageRecordingTimestamp - CalibrationRecordingTimestamp);
99   Вызывает OrderedMap.Add({ Diff, CameraCalibration })
102 Если (!OrderedMap.IsEmpty())
104   Вызывает OrderedMap.Sort([](const TPair<int64, UCameraCalibration*>& InLeft, const TPair<int64, UCameraCalibration*>& InRight) { return TLess<int64>()(InLeft.Key, InRight.Key); })
109   Вызывает Algo::Transform(OrderedMap, OrderedArray, [](const TPair<int64, UCameraCalibration*>& InElem) { return InElem.Value; })
114   Объявляет — UCameraCalibrationMetadata* Metadata = UCameraCalibrationMetadata::GetCameraCalibrationMetadata(OrderedArray[0]);
115   Вызывает check(Metadata)
117   Вызывает UE_LOGF(LogTimecodeBasedCalibrationSelector, Display, "Selected camera calibration [%ls] for Footage Capture Data [%ls] based on closest timecode match: footage [%ls] vs calibration [%ls].", *OrderedArray[0]->GetName(), *InCaptureData->GetName(), *Timecode.ToString(), *Metadata->GenerationTimecode.ToString() )
125 Иначе
127   Вызывает UE_LOGF(LogTimecodeBasedCalibrationSelector, Error, "Failed to find calibration assets for Footage Capture Data [%ls]", *InCaptureData->GetName())
130 Возвращает OrderedArray
```

<a id="sym-484076"></a>

## DEFINE_LOG_CATEGORY_STATIC::__anona5eb99a10102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Selectors/MetaHumanTimecodeBasedSelector.cpp, строка 105 · function

```
DEFINE_LOG_CATEGORY_STATIC::__anona5eb99a10102(const TPair<int64, UCameraCalibration*>& InLeft, const TPair<int64, UCameraCalibration*>& InRight)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — []
106 Возвращает TLess<int64>()(InLeft.Key, InRight.Key)
```

<a id="sym-484077"></a>

## DEFINE_LOG_CATEGORY_STATIC::__anona5eb99a10202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Selectors/MetaHumanTimecodeBasedSelector.cpp, строка 110 · function

```
DEFINE_LOG_CATEGORY_STATIC::__anona5eb99a10202(const TPair<int64, UCameraCalibration*>& InElem)
```

Лямбда AST · строки 110–112

```
109 Захват лямбды — []
111 Возвращает InElem.Value
```

<a id="sym-484078"></a>

## UMetaHumanTimecodeBasedSelector::GetSettingsClass_Implementation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Selectors/MetaHumanTimecodeBasedSelector.cpp, строка 133 · function

```
TSubclassOf<UMetaHumanCalibrationSelectorSettings> UMetaHumanTimecodeBasedSelector::GetSettingsClass_Implementation() const
```

Возвращает результат UMetaHumanCalibrationSelectorSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает UMetaHumanCalibrationSelectorSettings::StaticClass()
```

<a id="sym-484079"></a>

## FMetaHumanCalibrationStyle::FMetaHumanCalibrationStyle

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Style/MetaHumanCalibrationStyle.cpp, строка 15 · function

```
FMetaHumanCalibrationStyle::FMetaHumanCalibrationStyle()
```

AST · строки 15–44

```
16 Инициализирует — : FSlateStyleSet("MetaHumanCalibrationStyle")
18 Вызывает SetContentRoot(IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetContentDir())
21 Вызывает Set("MetaHumanCalibration.Scrubber", FSliderStyle() .SetNormalBarImage(FSlateColorBrush(FColor::White)) .SetDisabledBarImage(FSlateColorBrush(FLinearColor::Gray)) .SetNormalThumbImage(IMAGE_BRUSH("Icons/Scrubber", FVector2D(3.0f, 12.0f))) .SetHoveredThumbImage(IMAGE_BRUSH("Icons/Scrubber", FVector2D(3.0f, 12.0f))) .SetDisabledThumbImage(IMAGE_BRUSH("Icons/Scrubber", FVector2D(3.0f, 12.0f))) .SetBarThickness(4.0f) )
30 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
31 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
33 Вызывает Set("MetaHumanCalibration.Generator.Icon", new IMAGE_BRUSH_SVG("Icons/CalibrationGenerator_16", Icon16x16))
34 Вызывает Set("MetaHumanCalibration.Generator.Run", new IMAGE_BRUSH_SVG("Icons/RunCalibration_20", Icon20x20))
35 Вызывает Set("MetaHumanCalibration.Generator.AutoFrameSelection", new IMAGE_BRUSH_SVG("Icons/RunAutoFrame_20", Icon20x20))
36 Вызывает Set("MetaHumanCalibration.Generator.Config", new IMAGE_BRUSH_SVG("Icons/Config_20", Icon20x20))
37 Вызывает Set("MetaHumanCalibration.Generator.Add", new IMAGE_BRUSH_SVG("Icons/Plus_20", Icon20x20))
38 Вызывает Set("MetaHumanCalibration.Generator.Delete", new IMAGE_BRUSH_SVG("Icons/Delete_20", Icon20x20))
39 Вызывает Set("MetaHumanCalibration.Generator.Reset", new IMAGE_BRUSH_SVG("Icons/Reset_20", Icon20x20))
41 Вызывает Set("MetaHumanCalibration.Diagnostics.Icon", new IMAGE_BRUSH_SVG("Icons/DetectFeatures_16", Icon16x16))
43 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-484080"></a>

## FMetaHumanCalibrationStyle::~FMetaHumanCalibrationStyle

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Style/MetaHumanCalibrationStyle.cpp, строка 46 · function

```
FMetaHumanCalibrationStyle::~FMetaHumanCalibrationStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-484081"></a>

## FMetaHumanCalibrationStyle::Get

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Style/MetaHumanCalibrationStyle.cpp, строка 51 · function

```
FMetaHumanCalibrationStyle & FMetaHumanCalibrationStyle::Get()
```

Границы Ctags · строки 51–55

```
53 Объявляет — static FMetaHumanCalibrationStyle Style;
54 Возвращает Style
```

<a id="sym-484082"></a>

## UE::MetaHuman::Private::CreateCameraDescriptor

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestMetaHumanCalibrationFrameResolver.cpp, строка 16 · function

```
FMetaHumanCalibrationFrameResolver::FCameraDescriptor UE::MetaHuman::Private::CreateCameraDescriptor(FString InTimecode,double InFrameRate,int32 InNumberOfTestData)
```

AST · строки 16–27

```
18 Объявляет — TArray<FString> TestData;
19 Цикл — for (int32 Index = 0; Index < InNumberOfTestData; ++Index)
21   Вызывает TestData.Add(FString::FromInt(Index))
24 Возвращает FMetaHumanCalibrationFrameResolver::FCameraDescriptor(MoveTemp(TestData), ParseTimecode(InTimecode), ConvertFrameRate(InFrameRate))
```

<a id="sym-484083"></a>

## UE::MetaHuman::FCalibrationFrameResolverTimecodeDiff::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestMetaHumanCalibrationFrameResolver.cpp, строка 32 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCalibrationFrameResolverTimecodeDiff,"MetaHuman.Calibration.FrameResolver.DifferentTimecode.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::MetaHuman::FCalibrationFrameResolverTimecodeDiff::RunTest(const FString & InParameters)
```

AST · строки 32–81

```
35 Объявляет — static constexpr int32 NumberOfTestData = 5;
36 Объявляет — FMetaHumanCalibrationFrameResolver::FCameraDescriptor Camera1 = Private::CreateCameraDescriptor(TEXT("00:00:00:01"), 60.0, NumberOfTestData);
39 Объявляет — FMetaHumanCalibrationFrameResolver::FCameraDescriptor Camera2 = Private::CreateCameraDescriptor(TEXT("00:00:00:00"), 60.0, NumberOfTestData);
42 Объявляет — FMetaHumanCalibrationFrameResolver Resolver(Camera1, Camera2);
44 Объявляет — TArray<FString> Camera1Data;
45 Вызывает UTEST_TRUE(TEXT("Camera 1 valid"), Resolver.GetFramePathsForCameraIndex(0, Camera1Data))
47 Объявляет — TArray<FString> Camera2Data;
48 Вызывает UTEST_TRUE(TEXT("Camera 2 valid"), Resolver.GetFramePathsForCameraIndex(1, Camera2Data))
50 Объявляет — static constexpr int32 ExpectedNumberOfTestData = 4;
51 Вызывает UTEST_EQUAL(TEXT("Camera 1 Num"), Camera1Data.Num(), ExpectedNumberOfTestData)
52 Вызывает UTEST_EQUAL(TEXT("Camera 2 Num"), Camera2Data.Num(), ExpectedNumberOfTestData)
54 Объявляет — TArray<FMetaHumanCalibrationFramePaths> ExpectedStereoFramePaths;
55 Вызывает ExpectedStereoFramePaths.AddDefaulted(ExpectedNumberOfTestData)
56 Записывает в ExpectedStereoFramePaths[0].FirstCamera значение TEXT("0")
57 Записывает в ExpectedStereoFramePaths[0].SecondCamera значение TEXT("1")
59 Записывает в ExpectedStereoFramePaths[1].FirstCamera значение TEXT("1")
60 Записывает в ExpectedStereoFramePaths[1].SecondCamera значение TEXT("2")
62 Записывает в ExpectedStereoFramePaths[2].FirstCamera значение TEXT("2")
63 Записывает в ExpectedStereoFramePaths[2].SecondCamera значение TEXT("3")
65 Записывает в ExpectedStereoFramePaths[3].FirstCamera значение TEXT("3")
66 Записывает в ExpectedStereoFramePaths[3].SecondCamera значение TEXT("4")
68 Цикл — for (int32 Index = 0; Index < ExpectedNumberOfTestData; ++Index)
70   Объявляет — FMetaHumanCalibrationFramePaths StereoFramePaths;
71   Вызывает UTEST_TRUE(TEXT("Valid Frame"), Resolver.GetCalibrationFramePathsForFrameIndex(Index, StereoFramePaths))
74   Вызывает TestEqual(FString::Printf(TEXT("Frame %d"), Index), StereoFramePaths.FirstCamera, ExpectedStereoFramePaths[Index].FirstCamera)
76   Вызывает TestEqual(FString::Printf(TEXT("Frame %d"), Index), StereoFramePaths.SecondCamera, ExpectedStereoFramePaths[Index].SecondCamera)
80 Возвращает true
```

<a id="sym-484084"></a>

## UE::MetaHuman::FCalibrationFrameResolverTimecodeSame::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestMetaHumanCalibrationFrameResolver.cpp, строка 84 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCalibrationFrameResolverTimecodeSame,"MetaHuman.Calibration.FrameResolver.SameTimecode.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::MetaHuman::FCalibrationFrameResolverTimecodeSame::RunTest(const FString & InParameters)
```

AST · строки 84–128

```
87 Объявляет — static constexpr int32 NumberOfTestData = 5;
88 Объявляет — FMetaHumanCalibrationFrameResolver::FCameraDescriptor Camera1 = Private::CreateCameraDescriptor(TEXT("00:00:00:00"), 60.0, NumberOfTestData);
91 Объявляет — FMetaHumanCalibrationFrameResolver::FCameraDescriptor Camera2 = Private::CreateCameraDescriptor(TEXT("00:00:00:00"), 60.0, NumberOfTestData);
94 Объявляет — FMetaHumanCalibrationFrameResolver Resolver(Camera1, Camera2);
96 Объявляет — TArray<FString> Camera1Data;
97 Вызывает UTEST_TRUE(TEXT("Camera 1 valid"), Resolver.GetFramePathsForCameraIndex(0, Camera1Data))
99 Объявляет — TArray<FString> Camera2Data;
100 Вызывает UTEST_TRUE(TEXT("Camera 2 valid"), Resolver.GetFramePathsForCameraIndex(1, Camera2Data))
102 Объявляет — static constexpr int32 ExpectedNumberOfTestData = NumberOfTestData;
103 Вызывает UTEST_EQUAL(TEXT("Camera 1 Num"), Camera1Data.Num(), ExpectedNumberOfTestData)
104 Вызывает UTEST_EQUAL(TEXT("Camera 2 Num"), Camera2Data.Num(), ExpectedNumberOfTestData)
106 Объявляет — TArray<FMetaHumanCalibrationFramePaths> ExpectedStereoFramePaths;
107 Вызывает ExpectedStereoFramePaths.AddDefaulted(ExpectedNumberOfTestData)
109 Цикл — for (int32 Index = 0; Index < NumberOfTestData; ++Index)
111   Записывает в ExpectedStereoFramePaths[Index].FirstCamera значение FString::FromInt(Index)
112   Записывает в ExpectedStereoFramePaths[Index].SecondCamera значение FString::FromInt(Index)
115 Цикл — for (int32 Index = 0; Index < ExpectedNumberOfTestData; ++Index)
117   Объявляет — FMetaHumanCalibrationFramePaths StereoFramePaths;
118   Вызывает UTEST_TRUE(TEXT("Valid Frame"), Resolver.GetCalibrationFramePathsForFrameIndex(Index, StereoFramePaths))
121   Вызывает TestEqual(FString::Printf(TEXT("Frame %d"), Index), StereoFramePaths.FirstCamera, ExpectedStereoFramePaths[Index].FirstCamera)
123   Вызывает TestEqual(FString::Printf(TEXT("Frame %d"), Index), StereoFramePaths.SecondCamera, ExpectedStereoFramePaths[Index].SecondCamera)
127 Возвращает true
```

<a id="sym-484085"></a>

## UE::MetaHuman::FCalibrationFrameResolverTimecodeAndFrameRateDiff::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestMetaHumanCalibrationFrameResolver.cpp, строка 131 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCalibrationFrameResolverTimecodeAndFrameRateDiff,"MetaHuman.Calibration.FrameResolver.DifferentTimecodeAndFrameRate.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::MetaHuman::FCalibrationFrameResolverTimecodeAndFrameRateDiff::RunTest(const FString & InParameters)
```

AST · строки 131–174

```
134 Объявляет — static constexpr int32 NumberOfTestData = 5;
135 Объявляет — FMetaHumanCalibrationFrameResolver::FCameraDescriptor Camera1 = Private::CreateCameraDescriptor(TEXT("00:00:00:01"), 60.0, NumberOfTestData);
138 Объявляет — FMetaHumanCalibrationFrameResolver::FCameraDescriptor Camera2 = Private::CreateCameraDescriptor(TEXT("00:00:00:00"), 30.0, NumberOfTestData);
141 Объявляет — FMetaHumanCalibrationFrameResolver Resolver(Camera1, Camera2);
143 Объявляет — TArray<FString> Camera1Data;
144 Вызывает UTEST_TRUE(TEXT("Camera 1 valid"), Resolver.GetFramePathsForCameraIndex(0, Camera1Data))
146 Объявляет — TArray<FString> Camera2Data;
147 Вызывает UTEST_TRUE(TEXT("Camera 2 valid"), Resolver.GetFramePathsForCameraIndex(1, Camera2Data))
149 Объявляет — static constexpr int32 ExpectedNumberOfTestData = 2;
150 Вызывает UTEST_EQUAL(TEXT("Camera 1 Num"), Camera1Data.Num(), ExpectedNumberOfTestData)
151 Вызывает UTEST_EQUAL(TEXT("Camera 2 Num"), Camera2Data.Num(), ExpectedNumberOfTestData)
153 Объявляет — TArray<FMetaHumanCalibrationFramePaths> ExpectedStereoFramePaths;
154 Вызывает ExpectedStereoFramePaths.AddDefaulted(ExpectedNumberOfTestData)
155 Записывает в ExpectedStereoFramePaths[0].FirstCamera значение TEXT("1")
156 Записывает в ExpectedStereoFramePaths[0].SecondCamera значение TEXT("1")
158 Записывает в ExpectedStereoFramePaths[1].FirstCamera значение TEXT("3")
159 Записывает в ExpectedStereoFramePaths[1].SecondCamera значение TEXT("2")
161 Цикл — for (int32 Index = 0; Index < ExpectedNumberOfTestData; ++Index)
163   Объявляет — FMetaHumanCalibrationFramePaths StereoFramePaths;
164   Вызывает UTEST_TRUE(TEXT("Valid Frame"), Resolver.GetCalibrationFramePathsForFrameIndex(Index, StereoFramePaths))
167   Вызывает TestEqual(FString::Printf(TEXT("Frame %d"), Index), StereoFramePaths.FirstCamera, ExpectedStereoFramePaths[Index].FirstCamera)
169   Вызывает TestEqual(FString::Printf(TEXT("Frame %d"), Index), StereoFramePaths.SecondCamera, ExpectedStereoFramePaths[Index].SecondCamera)
173 Возвращает true
```

<a id="sym-484086"></a>

## UE::MetaHuman::FCalibrationFrameResolver_SameTimecodeAndDiffFrameRate::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestMetaHumanCalibrationFrameResolver.cpp, строка 177 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCalibrationFrameResolver_SameTimecodeAndDiffFrameRate,"MetaHuman.Calibration.FrameResolver.SameTimecodeAndFrameRate.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::MetaHuman::FCalibrationFrameResolver_SameTimecodeAndDiffFrameRate::RunTest(const FString & InParameters)
```

AST · строки 177–221

```
180 Объявляет — static constexpr int32 NumberOfTestData = 5;
181 Объявляет — FMetaHumanCalibrationFrameResolver::FCameraDescriptor Camera1 = Private::CreateCameraDescriptor(TEXT("00:00:00:00"), 60.0, NumberOfTestData);
184 Объявляет — FMetaHumanCalibrationFrameResolver::FCameraDescriptor Camera2 = Private::CreateCameraDescriptor(TEXT("00:00:00:00"), 30.0, NumberOfTestData);
187 Объявляет — FMetaHumanCalibrationFrameResolver Resolver(Camera1, Camera2);
189 Объявляет — TArray<FString> Camera1Data;
190 Вызывает UTEST_TRUE(TEXT("Camera 1 valid"), Resolver.GetFramePathsForCameraIndex(0, Camera1Data))
192 Объявляет — TArray<FString> Camera2Data;
193 Вызывает UTEST_TRUE(TEXT("Camera 2 valid"), Resolver.GetFramePathsForCameraIndex(1, Camera2Data))
195 Объявляет — static constexpr int32 ExpectedNumberOfTestData = 3;
196 Вызывает UTEST_EQUAL(TEXT("Camera 1 Num"), Camera1Data.Num(), ExpectedNumberOfTestData)
197 Вызывает UTEST_EQUAL(TEXT("Camera 2 Num"), Camera2Data.Num(), ExpectedNumberOfTestData)
199 Объявляет — TArray<FMetaHumanCalibrationFramePaths> ExpectedStereoFramePaths;
200 Вызывает ExpectedStereoFramePaths.AddDefaulted(ExpectedNumberOfTestData)
202 Цикл — for (int32 Index = 0; Index < ExpectedNumberOfTestData; ++Index)
204   Записывает в ExpectedStereoFramePaths[Index].FirstCamera значение FString::FromInt(Index * 2)
205   Записывает в ExpectedStereoFramePaths[Index].SecondCamera значение FString::FromInt(Index)
208 Цикл — for (int32 Index = 0; Index < ExpectedNumberOfTestData; ++Index)
210   Объявляет — FMetaHumanCalibrationFramePaths StereoFramePaths;
211   Вызывает UTEST_TRUE(TEXT("Valid Frame"), Resolver.GetCalibrationFramePathsForFrameIndex(Index, StereoFramePaths))
214   Вызывает TestEqual(FString::Printf(TEXT("Frame %d"), Index), StereoFramePaths.FirstCamera, ExpectedStereoFramePaths[Index].FirstCamera)
216   Вызывает TestEqual(FString::Printf(TEXT("Frame %d"), Index), StereoFramePaths.SecondCamera, ExpectedStereoFramePaths[Index].SecondCamera)
220 Возвращает true
```

<a id="sym-484087"></a>

## UE::MetaHuman::FCalibrationFrameResolverTimecodeAndFrameRateDiff_FrameNumberTest::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestMetaHumanCalibrationFrameResolver.cpp, строка 224 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCalibrationFrameResolverTimecodeAndFrameRateDiff_FrameNumberTest,"MetaHuman.Calibration.FrameResolver.DifferentTimecodeAndFrameRate.FrameNumber.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::MetaHuman::FCalibrationFrameResolverTimecodeAndFrameRateDiff_FrameNumberTest::RunTest(const FString & InParameters)
```

AST · строки 224–267

```
227 Объявляет — static constexpr int32 NumberOfTestData = 5;
228 Объявляет — FMetaHumanCalibrationFrameResolver::FCameraDescriptor Camera1 = Private::CreateCameraDescriptor(TEXT("00:00:00:41"), 60.0, NumberOfTestData);
231 Объявляет — FMetaHumanCalibrationFrameResolver::FCameraDescriptor Camera2 = Private::CreateCameraDescriptor(TEXT("00:00:00:20"), 30.0, NumberOfTestData);
234 Объявляет — FMetaHumanCalibrationFrameResolver Resolver(Camera1, Camera2);
236 Объявляет — TArray<FString> Camera1Data;
237 Вызывает UTEST_TRUE(TEXT("Camera 1 valid"), Resolver.GetFramePathsForCameraIndex(0, Camera1Data))
239 Объявляет — TArray<FString> Camera2Data;
240 Вызывает UTEST_TRUE(TEXT("Camera 2 valid"), Resolver.GetFramePathsForCameraIndex(1, Camera2Data))
242 Объявляет — static constexpr int32 ExpectedNumberOfTestData = 2;
243 Вызывает UTEST_EQUAL(TEXT("Camera 1 Num"), Camera1Data.Num(), ExpectedNumberOfTestData)
244 Вызывает UTEST_EQUAL(TEXT("Camera 2 Num"), Camera2Data.Num(), ExpectedNumberOfTestData)
246 Объявляет — TArray<FMetaHumanCalibrationFramePaths> ExpectedStereoFramePaths;
247 Вызывает ExpectedStereoFramePaths.AddDefaulted(ExpectedNumberOfTestData)
248 Записывает в ExpectedStereoFramePaths[0].FirstCamera значение TEXT("1")
249 Записывает в ExpectedStereoFramePaths[0].SecondCamera значение TEXT("1")
251 Записывает в ExpectedStereoFramePaths[1].FirstCamera значение TEXT("3")
252 Записывает в ExpectedStereoFramePaths[1].SecondCamera значение TEXT("2")
254 Цикл — for (int32 Index = 0; Index < ExpectedNumberOfTestData; ++Index)
256   Объявляет — FMetaHumanCalibrationFramePaths StereoFramePaths;
257   Вызывает UTEST_TRUE(TEXT("Valid Frame"), Resolver.GetCalibrationFramePathsForFrameIndex(Index, StereoFramePaths))
260   Вызывает TestEqual(FString::Printf(TEXT("Frame %d"), Index), StereoFramePaths.FirstCamera, ExpectedStereoFramePaths[Index].FirstCamera)
262   Вызывает TestEqual(FString::Printf(TEXT("Frame %d"), Index), StereoFramePaths.SecondCamera, ExpectedStereoFramePaths[Index].SecondCamera)
266 Возвращает true
```

<a id="sym-484088"></a>

## UE::MetaHuman::FCalibrationFrameResolverTimecodeAndFrameRateDiff_SameFrameNumberTest::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestMetaHumanCalibrationFrameResolver.cpp, строка 270 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCalibrationFrameResolverTimecodeAndFrameRateDiff_SameFrameNumberTest,"MetaHuman.Calibration.FrameResolver.SameTimecodeAndFrameRate.SameFrameNumber.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::MetaHuman::FCalibrationFrameResolverTimecodeAndFrameRateDiff_SameFrameNumberTest::RunTest(const FString & InParameters)
```

AST · строки 270–314

```
273 Объявляет — static constexpr int32 NumberOfTestData = 5;
274 Объявляет — FMetaHumanCalibrationFrameResolver::FCameraDescriptor Camera1 = Private::CreateCameraDescriptor(TEXT("00:00:00:40"), 60.0, NumberOfTestData);
277 Объявляет — FMetaHumanCalibrationFrameResolver::FCameraDescriptor Camera2 = Private::CreateCameraDescriptor(TEXT("00:00:00:20"), 30.0, NumberOfTestData);
280 Объявляет — FMetaHumanCalibrationFrameResolver Resolver(Camera1, Camera2);
282 Объявляет — TArray<FString> Camera1Data;
283 Вызывает UTEST_TRUE(TEXT("Camera 1 valid"), Resolver.GetFramePathsForCameraIndex(0, Camera1Data))
285 Объявляет — TArray<FString> Camera2Data;
286 Вызывает UTEST_TRUE(TEXT("Camera 2 valid"), Resolver.GetFramePathsForCameraIndex(1, Camera2Data))
288 Объявляет — static constexpr int32 ExpectedNumberOfTestData = 3;
289 Вызывает UTEST_EQUAL(TEXT("Camera 1 Num"), Camera1Data.Num(), ExpectedNumberOfTestData)
290 Вызывает UTEST_EQUAL(TEXT("Camera 2 Num"), Camera2Data.Num(), ExpectedNumberOfTestData)
292 Объявляет — TArray<FMetaHumanCalibrationFramePaths> ExpectedStereoFramePaths;
293 Вызывает ExpectedStereoFramePaths.AddDefaulted(ExpectedNumberOfTestData)
295 Цикл — for (int32 Index = 0; Index < ExpectedNumberOfTestData; ++Index)
297   Записывает в ExpectedStereoFramePaths[Index].FirstCamera значение FString::FromInt(Index * 2)
298   Записывает в ExpectedStereoFramePaths[Index].SecondCamera значение FString::FromInt(Index)
301 Цикл — for (int32 Index = 0; Index < ExpectedNumberOfTestData; ++Index)
303   Объявляет — FMetaHumanCalibrationFramePaths StereoFramePaths;
304   Вызывает UTEST_TRUE(TEXT("Valid Frame"), Resolver.GetCalibrationFramePathsForFrameIndex(Index, StereoFramePaths))
307   Вызывает TestEqual(FString::Printf(TEXT("Frame %d"), Index), StereoFramePaths.FirstCamera, ExpectedStereoFramePaths[Index].FirstCamera)
309   Вызывает TestEqual(FString::Printf(TEXT("Frame %d"), Index), StereoFramePaths.SecondCamera, ExpectedStereoFramePaths[Index].SecondCamera)
313 Возвращает true
```

<a id="sym-484089"></a>

## UE::MetaHuman::Private::TimecodeBasedSelectorTestUtils::CreateFootageCaptureData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 23 · function

```
UFootageCaptureData * UE::MetaHuman::Private::TimecodeBasedSelectorTestUtils::CreateFootageCaptureData(const FTimecode & InTimecode,const FFrameRate & InFrameRate)
```

AST · строки 23–34

```
25 Объявляет — UFootageCaptureData* CaptureData = NewObject<UFootageCaptureData>();
27 Объявляет — UImgMediaSource* ImageSequence = NewObject<UImgMediaSource>(CaptureData);
28 Записывает в ImageSequence->StartTimecode значение InTimecode
29 Записывает в ImageSequence->FrameRateOverride значение InFrameRate
31 Вызывает CaptureData->ImageSequences.Add(ImageSequence)
33 Возвращает CaptureData
```

<a id="sym-484090"></a>

## UE::MetaHuman::Private::TimecodeBasedSelectorTestUtils::CreateCalibrationWithMetadata

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 39 · function

```
UCameraCalibration * UE::MetaHuman::Private::TimecodeBasedSelectorTestUtils::CreateCalibrationWithMetadata(const FTimecode & InGenerationTimecode,const FFrameRate & InGenerationFrameRate,double InReprojectionRMSError,int32 InNumSelectedFrames)
```

AST · строки 39–61

```
45 Объявляет — UCameraCalibration* Calibration = NewObject<UCameraCalibration>();
47 Объявляет — UCameraCalibrationMetadata* Metadata = NewObject<UCameraCalibrationMetadata>();
48 Записывает в Metadata->GenerationTimecode значение InGenerationTimecode
49 Записывает в Metadata->GenerationFrameRate значение InGenerationFrameRate
50 Записывает в Metadata->ReprojectionRMSError значение InReprojectionRMSError
52 Вызывает Metadata->SelectedFrames.SetNum(InNumSelectedFrames)
53 Цикл — for (int32 Idx = 0; Idx < InNumSelectedFrames; ++Idx)
55   Записывает в Metadata->SelectedFrames[Idx] значение Idx
58 Вызывает UCameraCalibrationMetadata::SetCameraCalibrationMetadata(Calibration, Metadata)
60 Возвращает Calibration
```

<a id="sym-484091"></a>

## UE::MetaHuman::Private::TimecodeBasedSelectorTestUtils::RunSelector

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 66 · function

```
TArray<UCameraCalibration * > UE::MetaHuman::Private::TimecodeBasedSelectorTestUtils::RunSelector(UFootageCaptureData * InCaptureData,const TArray<UCameraCalibration * > & InCalibrations)
```

AST · строки 66–70

```
68 Объявляет — UMetaHumanTimecodeBasedSelector* Selector = NewObject<UMetaHumanTimecodeBasedSelector>();
69 Возвращает Selector->OrderCalibrations(InCaptureData, InCalibrations)
```

<a id="sym-484092"></a>

## UE::MetaHuman::Private::FTimecodeBasedSelectorTest_NullCaptureData::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 83 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTimecodeBasedSelectorTest_NullCaptureData,"MetaHuman.Calibration.TimecodeBasedSelector.NullCaptureData",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FTimecodeBasedSelectorTest_NullCaptureData::RunTest(const FString & InParameters)
```

AST · строки 83–91

```
85 Записывает в bSuppressLogs значение true
87 Объявляет — TArray<UCameraCalibration*> Calibrations;
88 Объявляет — TArray<UCameraCalibration*> Result = TimecodeBasedSelectorTestUtils::RunSelector(nullptr, Calibrations);
89 Вызывает UTEST_TRUE("Result is empty when CaptureData is null", Result.IsEmpty())
90 Возвращает true
```

<a id="sym-484093"></a>

## UE::MetaHuman::Private::FTimecodeBasedSelectorTest_EmptyImageSequences::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 98 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTimecodeBasedSelectorTest_EmptyImageSequences,"MetaHuman.Calibration.TimecodeBasedSelector.EmptyImageSequences",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FTimecodeBasedSelectorTest_EmptyImageSequences::RunTest(const FString & InParameters)
```

AST · строки 98–108

```
100 Записывает в bSuppressLogs значение true
102 Объявляет — UFootageCaptureData* CaptureData = NewObject<UFootageCaptureData>();
104 Объявляет — TArray<UCameraCalibration*> Calibrations;
105 Объявляет — TArray<UCameraCalibration*> Result = TimecodeBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations);
106 Вызывает UTEST_TRUE("Result is empty when ImageSequences is empty", Result.IsEmpty())
107 Возвращает true
```

<a id="sym-484094"></a>

## UE::MetaHuman::Private::FTimecodeBasedSelectorTest_NullFirstImageSequence::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 115 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTimecodeBasedSelectorTest_NullFirstImageSequence,"MetaHuman.Calibration.TimecodeBasedSelector.NullFirstImageSequence",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FTimecodeBasedSelectorTest_NullFirstImageSequence::RunTest(const FString & InParameters)
```

AST · строки 115–126

```
117 Записывает в bSuppressLogs значение true
119 Объявляет — UFootageCaptureData* CaptureData = NewObject<UFootageCaptureData>();
120 Вызывает CaptureData->ImageSequences.Add(nullptr)
122 Объявляет — TArray<UCameraCalibration*> Calibrations;
123 Объявляет — TArray<UCameraCalibration*> Result = TimecodeBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations);
124 Вызывает UTEST_TRUE("Result is empty when first ImageSequence is null", Result.IsEmpty())
125 Возвращает true
```

<a id="sym-484095"></a>

## UE::MetaHuman::Private::FTimecodeBasedSelectorTest_InvalidTimecode::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 133 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTimecodeBasedSelectorTest_InvalidTimecode,"MetaHuman.Calibration.TimecodeBasedSelector.InvalidTimecode",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FTimecodeBasedSelectorTest_InvalidTimecode::RunTest(const FString & InParameters)
```

AST · строки 133–148

```
135 Записывает в bSuppressLogs значение true
139 Объявляет — FTimecode InvalidTimecode;
140 Записывает в InvalidTimecode.Minutes значение 60
142 Объявляет — UFootageCaptureData* CaptureData = TimecodeBasedSelectorTestUtils::CreateFootageCaptureData(InvalidTimecode, FFrameRate(30, 1));
144 Объявляет — TArray<UCameraCalibration*> Calibrations;
145 Объявляет — TArray<UCameraCalibration*> Result = TimecodeBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations);
146 Вызывает UTEST_TRUE("Result is empty when Timecode is invalid", Result.IsEmpty())
147 Возвращает true
```

<a id="sym-484096"></a>

## UE::MetaHuman::Private::FTimecodeBasedSelectorTest_InvalidFrameRate::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 155 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTimecodeBasedSelectorTest_InvalidFrameRate,"MetaHuman.Calibration.TimecodeBasedSelector.InvalidFrameRate",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FTimecodeBasedSelectorTest_InvalidFrameRate::RunTest(const FString & InParameters)
```

AST · строки 155–170

```
157 Записывает в bSuppressLogs значение true
159 Объявляет — FTimecode ValidTimecode(1, 0, 0, 0, false);
162 Объявляет — FFrameRate InvalidFrameRate(0, 0);
164 Объявляет — UFootageCaptureData* CaptureData = TimecodeBasedSelectorTestUtils::CreateFootageCaptureData(ValidTimecode, InvalidFrameRate);
166 Объявляет — TArray<UCameraCalibration*> Calibrations;
167 Объявляет — TArray<UCameraCalibration*> Result = TimecodeBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations);
168 Вызывает UTEST_TRUE("Result is empty when FrameRate denominator is zero", Result.IsEmpty())
169 Возвращает true
```

<a id="sym-484097"></a>

## UE::MetaHuman::Private::FTimecodeBasedSelectorTest_ZeroFrameRate::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 177 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTimecodeBasedSelectorTest_ZeroFrameRate,"MetaHuman.Calibration.TimecodeBasedSelector.ZeroFrameRate",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FTimecodeBasedSelectorTest_ZeroFrameRate::RunTest(const FString & InParameters)
```

AST · строки 177–190

```
179 Записывает в bSuppressLogs значение true
181 Объявляет — FTimecode ValidTimecode(1, 0, 0, 0, false);
182 Объявляет — FFrameRate ZeroFrameRate(0, 1);
184 Объявляет — UFootageCaptureData* CaptureData = TimecodeBasedSelectorTestUtils::CreateFootageCaptureData(ValidTimecode, ZeroFrameRate);
186 Объявляет — TArray<UCameraCalibration*> Calibrations;
187 Объявляет — TArray<UCameraCalibration*> Result = TimecodeBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations);
188 Вызывает UTEST_TRUE("Result is empty when FrameRate numerator is zero", Result.IsEmpty())
189 Возвращает true
```

<a id="sym-484098"></a>

## UE::MetaHuman::Private::FTimecodeBasedSelectorTest_EmptyCalibrations::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 197 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTimecodeBasedSelectorTest_EmptyCalibrations,"MetaHuman.Calibration.TimecodeBasedSelector.EmptyCalibrations",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FTimecodeBasedSelectorTest_EmptyCalibrations::RunTest(const FString & InParameters)
```

AST · строки 197–210

```
199 Записывает в bSuppressLogs значение true
201 Объявляет — FTimecode FootageTimecode(1, 0, 0, 0, false);
202 Объявляет — FFrameRate FrameRate(30, 1);
204 Объявляет — UFootageCaptureData* CaptureData = TimecodeBasedSelectorTestUtils::CreateFootageCaptureData(FootageTimecode, FrameRate);
206 Объявляет — TArray<UCameraCalibration*> Calibrations;
207 Объявляет — TArray<UCameraCalibration*> Result = TimecodeBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations);
208 Вызывает UTEST_TRUE("Result is empty when calibrations array is empty", Result.IsEmpty())
209 Возвращает true
```

<a id="sym-484099"></a>

## UE::MetaHuman::Private::FTimecodeBasedSelectorTest_NullCalibrationSkipped::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 221 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTimecodeBasedSelectorTest_NullCalibrationSkipped,"MetaHuman.Calibration.TimecodeBasedSelector.NullCalibrationSkipped",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FTimecodeBasedSelectorTest_NullCalibrationSkipped::RunTest(const FString & InParameters)
```

AST · строки 221–237

```
223 Записывает в bSuppressLogs значение true
225 Объявляет — FTimecode FootageTimecode(1, 0, 0, 0, false);
226 Объявляет — FFrameRate FrameRate(30, 1);
228 Объявляет — UFootageCaptureData* CaptureData = TimecodeBasedSelectorTestUtils::CreateFootageCaptureData(FootageTimecode, FrameRate);
230 Объявляет — TArray<UCameraCalibration*> Calibrations;
231 Вызывает Calibrations.Add(nullptr)
232 Вызывает Calibrations.Add(nullptr)
234 Объявляет — TArray<UCameraCalibration*> Result = TimecodeBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations);
235 Вызывает UTEST_TRUE("Result is empty when all calibrations are null", Result.IsEmpty())
236 Возвращает true
```

<a id="sym-484100"></a>

## UE::MetaHuman::Private::FTimecodeBasedSelectorTest_MissingMetadataSkipped::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 244 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTimecodeBasedSelectorTest_MissingMetadataSkipped,"MetaHuman.Calibration.TimecodeBasedSelector.MissingMetadataSkipped",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FTimecodeBasedSelectorTest_MissingMetadataSkipped::RunTest(const FString & InParameters)
```

AST · строки 244–260

```
246 Записывает в bSuppressLogs значение true
248 Объявляет — FTimecode FootageTimecode(1, 0, 0, 0, false);
249 Объявляет — FFrameRate FrameRate(30, 1);
251 Объявляет — UFootageCaptureData* CaptureData = TimecodeBasedSelectorTestUtils::CreateFootageCaptureData(FootageTimecode, FrameRate);
254 Объявляет — UCameraCalibration* Calibration = NewObject<UCameraCalibration>();
256 Объявляет — TArray<UCameraCalibration*> Calibrations = { Calibration };
257 Объявляет — TArray<UCameraCalibration*> Result = TimecodeBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations);
258 Вызывает UTEST_TRUE("Result is empty when calibration has no metadata", Result.IsEmpty())
259 Возвращает true
```

<a id="sym-484101"></a>

## UE::MetaHuman::Private::FTimecodeBasedSelectorTest_ZeroReprojectionRMSSkipped::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 267 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTimecodeBasedSelectorTest_ZeroReprojectionRMSSkipped,"MetaHuman.Calibration.TimecodeBasedSelector.ZeroReprojectionRMSSkipped",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FTimecodeBasedSelectorTest_ZeroReprojectionRMSSkipped::RunTest(const FString & InParameters)
```

AST · строки 267–285

```
269 Записывает в bSuppressLogs значение true
271 Объявляет — FTimecode FootageTimecode(1, 0, 0, 0, false);
272 Объявляет — FFrameRate FrameRate(30, 1);
274 Объявляет — UFootageCaptureData* CaptureData = TimecodeBasedSelectorTestUtils::CreateFootageCaptureData(FootageTimecode, FrameRate);
276 Объявляет — UCameraCalibration* Calibration = TimecodeBasedSelectorTestUtils::CreateCalibrationWithMetadata( FTimecode(1, 0, 0, 0, false), FFrameRate(30, 1), 0.0, // Zero RMS error → should be filtered 10);
281 Объявляет — TArray<UCameraCalibration*> Calibrations = { Calibration };
282 Объявляет — TArray<UCameraCalibration*> Result = TimecodeBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations);
283 Вызывает UTEST_TRUE("Result is empty when ReprojectionRMSError is zero", Result.IsEmpty())
284 Возвращает true
```

<a id="sym-484102"></a>

## UE::MetaHuman::Private::FTimecodeBasedSelectorTest_HighReprojectionRMSSkipped::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 292 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTimecodeBasedSelectorTest_HighReprojectionRMSSkipped,"MetaHuman.Calibration.TimecodeBasedSelector.HighReprojectionRMSSkipped",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FTimecodeBasedSelectorTest_HighReprojectionRMSSkipped::RunTest(const FString & InParameters)
```

AST · строки 292–310

```
294 Записывает в bSuppressLogs значение true
296 Объявляет — FTimecode FootageTimecode(1, 0, 0, 0, false);
297 Объявляет — FFrameRate FrameRate(30, 1);
299 Объявляет — UFootageCaptureData* CaptureData = TimecodeBasedSelectorTestUtils::CreateFootageCaptureData(FootageTimecode, FrameRate);
301 Объявляет — UCameraCalibration* Calibration = TimecodeBasedSelectorTestUtils::CreateCalibrationWithMetadata( FTimecode(1, 0, 0, 0, false), FFrameRate(30, 1), 1.5, // RMS error > 1.0 → should be filtered 10);
306 Объявляет — TArray<UCameraCalibration*> Calibrations = { Calibration };
307 Объявляет — TArray<UCameraCalibration*> Result = TimecodeBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations);
308 Вызывает UTEST_TRUE("Result is empty when ReprojectionRMSError exceeds 1.0", Result.IsEmpty())
309 Возвращает true
```

<a id="sym-484103"></a>

## UE::MetaHuman::Private::FTimecodeBasedSelectorTest_TooFewFramesSkipped::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 317 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTimecodeBasedSelectorTest_TooFewFramesSkipped,"MetaHuman.Calibration.TimecodeBasedSelector.TooFewFramesSkipped",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FTimecodeBasedSelectorTest_TooFewFramesSkipped::RunTest(const FString & InParameters)
```

AST · строки 317–335

```
319 Записывает в bSuppressLogs значение true
321 Объявляет — FTimecode FootageTimecode(1, 0, 0, 0, false);
322 Объявляет — FFrameRate FrameRate(30, 1);
324 Объявляет — UFootageCaptureData* CaptureData = TimecodeBasedSelectorTestUtils::CreateFootageCaptureData(FootageTimecode, FrameRate);
326 Объявляет — UCameraCalibration* Calibration = TimecodeBasedSelectorTestUtils::CreateCalibrationWithMetadata( FTimecode(1, 0, 0, 0, false), FFrameRate(30, 1), 0.5, 4);
331 Объявляет — TArray<UCameraCalibration*> Calibrations = { Calibration };
332 Объявляет — TArray<UCameraCalibration*> Result = TimecodeBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations);
333 Вызывает UTEST_TRUE("Result is empty when SelectedFrames count is below 5", Result.IsEmpty())
334 Возвращает true
```

<a id="sym-484104"></a>

## UE::MetaHuman::Private::FTimecodeBasedSelectorTest_InvalidGenerationTimecodeSkipped::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 342 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTimecodeBasedSelectorTest_InvalidGenerationTimecodeSkipped,"MetaHuman.Calibration.TimecodeBasedSelector.InvalidGenerationTimecodeSkipped",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FTimecodeBasedSelectorTest_InvalidGenerationTimecodeSkipped::RunTest(const FString & InParameters)
```

AST · строки 342–364

```
344 Записывает в bSuppressLogs значение true
346 Объявляет — FTimecode FootageTimecode(1, 0, 0, 0, false);
347 Объявляет — FFrameRate FrameRate(30, 1);
349 Объявляет — UFootageCaptureData* CaptureData = TimecodeBasedSelectorTestUtils::CreateFootageCaptureData(FootageTimecode, FrameRate);
352 Объявляет — FTimecode InvalidTimecode;
353 Записывает в InvalidTimecode.Minutes значение 60
355 Объявляет — UCameraCalibration* Calibration = TimecodeBasedSelectorTestUtils::CreateCalibrationWithMetadata( InvalidTimecode, FFrameRate(30, 1), 0.5, 10);
360 Объявляет — TArray<UCameraCalibration*> Calibrations = { Calibration };
361 Объявляет — TArray<UCameraCalibration*> Result = TimecodeBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations);
362 Вызывает UTEST_TRUE("Result is empty when calibration has invalid generation timecode", Result.IsEmpty())
363 Возвращает true
```

<a id="sym-484105"></a>

## UE::MetaHuman::Private::FTimecodeBasedSelectorTest_InvalidGenerationFrameRateSkipped::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 371 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTimecodeBasedSelectorTest_InvalidGenerationFrameRateSkipped,"MetaHuman.Calibration.TimecodeBasedSelector.InvalidGenerationFrameRateSkipped",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FTimecodeBasedSelectorTest_InvalidGenerationFrameRateSkipped::RunTest(const FString & InParameters)
```

AST · строки 371–394

```
373 Записывает в bSuppressLogs значение true
375 Объявляет — FTimecode FootageTimecode(1, 0, 0, 0, false);
376 Объявляет — FFrameRate FrameRate(30, 1);
378 Объявляет — UFootageCaptureData* CaptureData = TimecodeBasedSelectorTestUtils::CreateFootageCaptureData(FootageTimecode, FrameRate);
380 Объявляет — FTimecode GenerationTimecode(1, 0, 0, 0, false);
383 Объявляет — FFrameRate InvalidFrameRate(0, 0);
385 Объявляет — UCameraCalibration* Calibration = TimecodeBasedSelectorTestUtils::CreateCalibrationWithMetadata( GenerationTimecode, InvalidFrameRate, 0.5, 10);
390 Объявляет — TArray<UCameraCalibration*> Calibrations = { Calibration };
391 Объявляет — TArray<UCameraCalibration*> Result = TimecodeBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations);
392 Вызывает UTEST_TRUE("Result is empty when calibration generation FrameRate denominator is zero", Result.IsEmpty())
393 Возвращает true
```

<a id="sym-484106"></a>

## UE::MetaHuman::Private::FTimecodeBasedSelectorTest_ZeroGenerationFrameRateSkipped::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 401 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTimecodeBasedSelectorTest_ZeroGenerationFrameRateSkipped,"MetaHuman.Calibration.TimecodeBasedSelector.ZeroGenerationFrameRateSkipped",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FTimecodeBasedSelectorTest_ZeroGenerationFrameRateSkipped::RunTest(const FString & InParameters)
```

AST · строки 401–422

```
403 Записывает в bSuppressLogs значение true
405 Объявляет — FTimecode FootageTimecode(1, 0, 0, 0, false);
406 Объявляет — FFrameRate FrameRate(30, 1);
408 Объявляет — UFootageCaptureData* CaptureData = TimecodeBasedSelectorTestUtils::CreateFootageCaptureData(FootageTimecode, FrameRate);
410 Объявляет — FTimecode GenerationTimecode(1, 0, 0, 0, false);
411 Объявляет — FFrameRate ZeroFrameRate(0, 1);
413 Объявляет — UCameraCalibration* Calibration = TimecodeBasedSelectorTestUtils::CreateCalibrationWithMetadata( GenerationTimecode, ZeroFrameRate, 0.5, 10);
418 Объявляет — TArray<UCameraCalibration*> Calibrations = { Calibration };
419 Объявляет — TArray<UCameraCalibration*> Result = TimecodeBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations);
420 Вызывает UTEST_TRUE("Result is empty when calibration generation FrameRate numerator is zero", Result.IsEmpty())
421 Возвращает true
```

<a id="sym-484107"></a>

## UE::MetaHuman::Private::FTimecodeBasedSelectorTest_SingleValidCalibration::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 433 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTimecodeBasedSelectorTest_SingleValidCalibration,"MetaHuman.Calibration.TimecodeBasedSelector.SingleValidCalibration",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FTimecodeBasedSelectorTest_SingleValidCalibration::RunTest(const FString & InParameters)
```

AST · строки 433–452

```
435 Записывает в bSuppressLogs значение true
437 Объявляет — FTimecode FootageTimecode(1, 0, 0, 0, false);
438 Объявляет — FFrameRate FrameRate(30, 1);
440 Объявляет — UFootageCaptureData* CaptureData = TimecodeBasedSelectorTestUtils::CreateFootageCaptureData(FootageTimecode, FrameRate);
442 Объявляет — UCameraCalibration* Calibration = TimecodeBasedSelectorTestUtils::CreateCalibrationWithMetadata( FTimecode(1, 0, 5, 0, false), FFrameRate(30, 1), 0.5, 10);
447 Объявляет — TArray<UCameraCalibration*> Calibrations = { Calibration };
448 Объявляет — TArray<UCameraCalibration*> Result = TimecodeBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations);
449 Вызывает UTEST_EQUAL("Result contains exactly one calibration", Result.Num(), 1)
450 Вызывает UTEST_EQUAL("Result contains the expected calibration", Result[0], Calibration)
451 Возвращает true
```

<a id="sym-484108"></a>

## UE::MetaHuman::Private::FTimecodeBasedSelectorTest_OrderedByTimecodeProximity::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 459 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTimecodeBasedSelectorTest_OrderedByTimecodeProximity,"MetaHuman.Calibration.TimecodeBasedSelector.OrderedByTimecodeProximity",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FTimecodeBasedSelectorTest_OrderedByTimecodeProximity::RunTest(const FString & InParameters)
```

AST · строки 459–496

```
461 Записывает в bSuppressLogs значение true
464 Объявляет — FTimecode FootageTimecode(1, 0, 0, 0, false);
465 Объявляет — FFrameRate FrameRate(30, 1);
467 Объявляет — UFootageCaptureData* CaptureData = TimecodeBasedSelectorTestUtils::CreateFootageCaptureData(FootageTimecode, FrameRate);
470 Объявляет — UCameraCalibration* CalibrationFar = TimecodeBasedSelectorTestUtils::CreateCalibrationWithMetadata( FTimecode(2, 0, 0, 0, false), FFrameRate(30, 1), 0.5, 10);
476 Объявляет — UCameraCalibration* CalibrationClose = TimecodeBasedSelectorTestUtils::CreateCalibrationWithMetadata( FTimecode(1, 0, 10, 0, false), FFrameRate(30, 1), 0.5, 10);
482 Объявляет — UCameraCalibration* CalibrationClosest = TimecodeBasedSelectorTestUtils::CreateCalibrationWithMetadata( FTimecode(1, 0, 1, 0, false), FFrameRate(30, 1), 0.5, 10);
488 Объявляет — TArray<UCameraCalibration*> Calibrations = { CalibrationFar, CalibrationClose, CalibrationClosest };
489 Объявляет — TArray<UCameraCalibration*> Result = TimecodeBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations);
491 Вызывает UTEST_EQUAL("Result contains all three calibrations", Result.Num(), 3)
492 Вызывает UTEST_EQUAL("First result is closest calibration", Result[0], CalibrationClosest)
493 Вызывает UTEST_EQUAL("Second result is close calibration", Result[1], CalibrationClose)
494 Вызывает UTEST_EQUAL("Third result is far calibration", Result[2], CalibrationFar)
495 Возвращает true
```

<a id="sym-484109"></a>

## UE::MetaHuman::Private::FTimecodeBasedSelectorTest_MixedValidAndInvalid::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Tests/TestTimecodeBasedSelector.cpp, строка 503 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FTimecodeBasedSelectorTest_MixedValidAndInvalid,"MetaHuman.Calibration.TimecodeBasedSelector.MixedValidAndInvalid",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::Private::FTimecodeBasedSelectorTest_MixedValidAndInvalid::RunTest(const FString & InParameters)
```

AST · строки 503–550

```
505 Записывает в bSuppressLogs значение true
508 Объявляет — FTimecode FootageTimecode(1, 0, 0, 0, false);
509 Объявляет — FFrameRate FrameRate(30, 1);
511 Объявляет — UFootageCaptureData* CaptureData = TimecodeBasedSelectorTestUtils::CreateFootageCaptureData(FootageTimecode, FrameRate);
514 Объявляет — UCameraCalibration* ValidFar = TimecodeBasedSelectorTestUtils::CreateCalibrationWithMetadata( FTimecode(2, 0, 0, 0, false), FFrameRate(30, 1), 0.5, 10);
520 Объявляет — UCameraCalibration* InvalidHighRMS = TimecodeBasedSelectorTestUtils::CreateCalibrationWithMetadata( FTimecode(1, 0, 0, 5, false), FFrameRate(30, 1), 2.0, // Too high 10);
526 Объявляет — UCameraCalibration* ValidClose = TimecodeBasedSelectorTestUtils::CreateCalibrationWithMetadata( FTimecode(1, 0, 5, 0, false), FFrameRate(30, 1), 0.3, 8);
532 Объявляет — UCameraCalibration* InvalidFewFrames = TimecodeBasedSelectorTestUtils::CreateCalibrationWithMetadata( FTimecode(1, 0, 0, 1, false), FFrameRate(30, 1), 0.5, 3);
538 Объявляет — UCameraCalibration* NullEntry = nullptr;
541 Объявляет — UCameraCalibration* NoMetadata = NewObject<UCameraCalibration>();
543 Объявляет — TArray<UCameraCalibration*> Calibrations = { ValidFar, InvalidHighRMS, ValidClose, InvalidFewFrames, NullEntry, NoMetadata };
544 Объявляет — TArray<UCameraCalibration*> Result = TimecodeBasedSelectorTestUtils::RunSelector(CaptureData, Calibrations);
546 Вызывает UTEST_EQUAL("Result contains only the two valid calibrations", Result.Num(), 2)
547 Вызывает UTEST_EQUAL("First result is the closer valid calibration", Result[0], ValidClose)
548 Вызывает UTEST_EQUAL("Second result is the farther valid calibration", Result[1], ValidFar)
549 Возвращает true
```

<a id="sym-484110"></a>

## FMetaHumanCalibrationAreaSelection::OnStart

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationAreaSelection.cpp, строка 5 · function

```
void FMetaHumanCalibrationAreaSelection::OnStart(const FVector2D & InStartingPosition)
```

Выполняет присваивание StartingPosition из InStartingPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5–8

```
7 Записывает в StartingPosition значение InStartingPosition
```

<a id="sym-484111"></a>

## FMetaHumanCalibrationAreaSelection::OnUpdate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationAreaSelection.cpp, строка 10 · function

```
void FMetaHumanCalibrationAreaSelection::OnUpdate(const FVector2D & InNewPosition)
```

AST · строки 10–18

```
12 Записывает в AreaOfInterest значение FSlateRect( FMath::Min(StartingPosition.X, InNewPosition.X), FMath::Min(StartingPosition.Y, InNewPosition.Y), FMath::Max(StartingPosition.X, InNewPosition.X), FMath::Max(StartingPosition.Y, InNewPosition.Y) )
```

<a id="sym-484112"></a>

## FMetaHumanCalibrationAreaSelection::OnEnd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationAreaSelection.cpp, строка 20 · function

```
FSlateRect FMetaHumanCalibrationAreaSelection::OnEnd(const FVector2D & InLastPosition)
```

AST · строки 20–34

```
22 Записывает в AreaOfInterest значение FSlateRect( FMath::Min(StartingPosition.X, InLastPosition.X), FMath::Min(StartingPosition.Y, InLastPosition.Y), FMath::Max(StartingPosition.X, InLastPosition.X), FMath::Max(StartingPosition.Y, InLastPosition.Y) )
29 Объявляет — FSlateRect LastAreaOfInterest = AreaOfInterest;
31 Записывает в AreaOfInterest значение FSlateRect()
33 Возвращает LastAreaOfInterest
```

<a id="sym-484113"></a>

## FMetaHumanCalibrationAreaSelection::OnDraw

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationAreaSelection.cpp, строка 36 · function

```
void FMetaHumanCalibrationAreaSelection::OnDraw(const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 InPaintOnLayerId) const
```

AST · строки 36–50

```
38 Если (AreaOfInterest.IsValid())
40   Объявляет — FVector2D ToDrawTopLeft = FVector2D::Clamp(AreaOfInterest.GetTopLeft(), FVector2D::ZeroVector, InAllottedGeometry.GetLocalSize());
41   Объявляет — FVector2D ToDrawBotRight = FVector2D::Clamp(AreaOfInterest.GetBottomRight(), FVector2D::ZeroVector, InAllottedGeometry.GetLocalSize());
43   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, InPaintOnLayerId, InAllottedGeometry.ToPaintGeometry(ToDrawBotRight - ToDrawTopLeft, FSlateLayoutTransform(ToDrawTopLeft)), FAppStyle::GetBrush(TEXT("MarqueeSelection")) )
```

<a id="sym-484114"></a>

## UE::MetaHuman::Private::GetCameraDescriptor

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationFrameResolver.cpp, строка 15 · function

```
FMetaHumanCalibrationFrameResolver::FCameraDescriptor UE::MetaHuman::Private::GetCameraDescriptor(TNotNull<UImgMediaSource * > InMediaSource)
```

AST · строки 15–26

```
17 Вызывает check(IsValid(InMediaSource))
19 Объявляет — TArray<FString> CameraPaths = Image::GetImagePaths(InMediaSource);
20 Объявляет — FTimecode Timecode = InMediaSource->StartTimecode;
21 Объявляет — FFrameRate FrameRate = InMediaSource->FrameRateOverride;
23 Возвращает FMetaHumanCalibrationFrameResolver::FCameraDescriptor(MoveTemp(CameraPaths), MoveTemp(Timecode), MoveTemp(FrameRate))
```

<a id="sym-484115"></a>

## UE::MetaHuman::Private::GetTimecodedFrames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationFrameResolver.cpp, строка 28 · function

```
TArray<TPair<FString,FString>> UE::MetaHuman::Private::GetTimecodedFrames(const TArray<FString> & InCameraPaths,const FTimecode & InTimecode,const FFrameRate & InFrameRate,const FFrameRate & InTargetFrameRate)
```

AST · строки 28–52

```
33 Объявляет — TArray<TPair<FString, FString>> CameraTimecodedFrame;
34 Объявляет — TArray<FString> SeenTimecode;
36 Объявляет — FFrameNumberTransformer Transformer(InTargetFrameRate, InFrameRate);
37 Объявляет — FFrameNumber StartingFrameNumber = InTimecode.ToFrameNumber(InFrameRate);
39 Цикл — for (int32 Index = 0; Index < InCameraPaths.Num(); ++Index)
41   Объявляет — int32 FrameNumber = Transformer.Transform(StartingFrameNumber.Value + Index);
42   Объявляет — FTimecode NewTimecode = FTimecode::FromFrameNumber(FrameNumber, InTargetFrameRate);
44   Если (!SeenTimecode.Contains(NewTimecode.ToString()))
46     Вызывает SeenTimecode.Add(NewTimecode.ToString())
47     Вызывает CameraTimecodedFrame.Add(TPair<FString, FString>(NewTimecode.ToString(), InCameraPaths[Index]))
51 Возвращает CameraTimecodedFrame
```

<a id="sym-484116"></a>

## UE::MetaHuman::Private::GetStereoFramePaths

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationFrameResolver.cpp, строка 54 · function

```
TArray<FMetaHumanCalibrationFramePaths> UE::MetaHuman::Private::GetStereoFramePaths(const FMetaHumanCalibrationFrameResolver::FCameraDescriptor & InFirstCamera,const FMetaHumanCalibrationFrameResolver::FCameraDescriptor & InSecondCamera)
```

AST · строки 54–115

```
57 Объявляет — FFrameRate FirstFrameRate = InFirstCamera.GetFrameRate();
58 Объявляет — FFrameRate SecondFrameRate = InSecondCamera.GetFrameRate();
60 Объявляет — bool bFirstFrameRateValid = FirstFrameRate.IsValid() && !FMath::IsNearlyZero(FirstFrameRate.AsDecimal());
61 Объявляет — bool bSecondFrameRateValid = SecondFrameRate.IsValid() && !FMath::IsNearlyZero(SecondFrameRate.AsDecimal());
63 Если (!bFirstFrameRateValid && bSecondFrameRateValid)
65   Записывает в FirstFrameRate значение SecondFrameRate
67 Иначе
67   Если (bFirstFrameRateValid && !bSecondFrameRateValid)
69     Записывает в SecondFrameRate значение FirstFrameRate
71   Иначе
71     Если (!bFirstFrameRateValid && !bSecondFrameRateValid)
73       Записывает в FirstFrameRate значение FFrameRate(60, 1)
74       Записывает в SecondFrameRate значение FFrameRate(60, 1)
77 Если (!FrameRatesAreCompatible(FirstFrameRate, SecondFrameRate))
79   Возвращает TArray<FMetaHumanCalibrationFramePaths>()
82 Объявляет — FFrameRate TargetFrameRate = FirstFrameRate.AsDecimal() < SecondFrameRate.AsDecimal() ? SecondFrameRate : FirstFrameRate;
86 Объявляет — TArray<TPair<FString, FString>> FirstCameraTimecodedFrames = GetTimecodedFrames(InFirstCamera.GetImagePaths(), InFirstCamera.GetTimecode(), FirstFrameRate, TargetFrameRate);
91 Объявляет — TArray<TPair<FString, FString>> SecondCameraTimecodedFrames = GetTimecodedFrames(InSecondCamera.GetImagePaths(), InSecondCamera.GetTimecode(), SecondFrameRate, TargetFrameRate);
96 Объявляет — TArray<FMetaHumanCalibrationFramePaths> Result;
97 Перебор — for (const TPair<FString, FString>& FirstCameraFrame : FirstCameraTimecodedFrames)
99   Перебор — for (const TPair<FString, FString>& SecondCameraFrame : SecondCameraTimecodedFrames)
101     Если (FirstCameraFrame.Key == SecondCameraFrame.Key)
103       Объявляет — FMetaHumanCalibrationFramePaths StereoFramePaths;
104       Записывает в StereoFramePaths.FirstCamera значение FirstCameraFrame.Value
105       Записывает в StereoFramePaths.SecondCamera значение SecondCameraFrame.Value
107       Вызывает Result.Add(MoveTemp(StereoFramePaths))
109       Выходит из ближайшего цикла или switch — break;
114 Возвращает Result
```

<a id="sym-484117"></a>

## UE::MetaHuman::Private::GetStereoFramePaths

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationFrameResolver.cpp, строка 117 · function

```
TArray<FMetaHumanCalibrationFramePaths> UE::MetaHuman::Private::GetStereoFramePaths(const UFootageCaptureData * InCaptureData)
```

AST · строки 117–125

```
119 Объявляет — FMetaHumanCalibrationFrameResolver::FCameraDescriptor FirstCamera = GetCameraDescriptor(InCaptureData->ImageSequences[0]);
121 Объявляет — FMetaHumanCalibrationFrameResolver::FCameraDescriptor SecondCamera = GetCameraDescriptor(InCaptureData->ImageSequences[1]);
124 Возвращает GetStereoFramePaths(FirstCamera, SecondCamera)
```

<a id="sym-484118"></a>

## FMetaHumanCalibrationFrameResolver::FCameraDescriptor::FCameraDescriptor

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationFrameResolver.cpp, строка 129 · function

```
FMetaHumanCalibrationFrameResolver::FCameraDescriptor::FCameraDescriptor(TArray<FString> InImagePaths,FTimecode InTimecode,FFrameRate InFrameRate)
```

Границы Ctags · строки 129–136

```
135 Пустое тело функции.
```

<a id="sym-484119"></a>

## FMetaHumanCalibrationFrameResolver::FCameraDescriptor::GetImagePaths

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationFrameResolver.cpp, строка 138 · function

```
const TArray<FString> & FMetaHumanCalibrationFrameResolver::FCameraDescriptor::GetImagePaths() const
```

Границы Ctags · строки 138–141

```
140 Возвращает ImagePaths
```

<a id="sym-484120"></a>

## FMetaHumanCalibrationFrameResolver::FCameraDescriptor::GetTimecode

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationFrameResolver.cpp, строка 143 · function

```
FTimecode FMetaHumanCalibrationFrameResolver::FCameraDescriptor::GetTimecode() const
```

Границы Ctags · строки 143–146

```
145 Возвращает Timecode
```

<a id="sym-484121"></a>

## FMetaHumanCalibrationFrameResolver::FCameraDescriptor::GetFrameRate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationFrameResolver.cpp, строка 148 · function

```
FFrameRate FMetaHumanCalibrationFrameResolver::FCameraDescriptor::GetFrameRate() const
```

Границы Ctags · строки 148–151

```
150 Возвращает FrameRate
```

<a id="sym-484122"></a>

## FMetaHumanCalibrationFrameResolver::CreateFromCaptureData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationFrameResolver.cpp, строка 153 · function

```
TOptional<FMetaHumanCalibrationFrameResolver> FMetaHumanCalibrationFrameResolver::CreateFromCaptureData(const UFootageCaptureData * InCaptureData)
```

AST · строки 153–164

```
155 Если (IsValid(InCaptureData) && InCaptureData->ImageSequences.Num() >= 2)
157   Если (IsValid(InCaptureData->ImageSequences[0]) && IsValid(InCaptureData->ImageSequences[1]))
159     Возвращает FMetaHumanCalibrationFrameResolver(InCaptureData)
163 Возвращает {}
```

<a id="sym-484123"></a>

## FMetaHumanCalibrationFrameResolver::FMetaHumanCalibrationFrameResolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationFrameResolver.cpp, строка 166 · function

```
FMetaHumanCalibrationFrameResolver::FMetaHumanCalibrationFrameResolver(const UFootageCaptureData * InCaptureData)
```

AST · строки 166–171

```
168 Вызывает check(InCaptureData->ImageSequences.Num() >= 2)
170 Записывает в CalibrationFramePaths значение UE::MetaHuman::Private::GetStereoFramePaths(InCaptureData)
```

<a id="sym-484124"></a>

## FMetaHumanCalibrationFrameResolver::FMetaHumanCalibrationFrameResolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationFrameResolver.cpp, строка 173 · function

```
FMetaHumanCalibrationFrameResolver::FMetaHumanCalibrationFrameResolver(const FCameraDescriptor & InFirstCamera,const FCameraDescriptor & InSecondCamera)
```

AST · строки 173–177

```
176 Записывает в CalibrationFramePaths значение UE::MetaHuman::Private::GetStereoFramePaths(InFirstCamera, InSecondCamera)
```

<a id="sym-484125"></a>

## FMetaHumanCalibrationFrameResolver::GetFramePathsForCameraIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationFrameResolver.cpp, строка 179 · function

```
bool FMetaHumanCalibrationFrameResolver::GetFramePathsForCameraIndex(int32 InCameraIndex,TArray<FString> & OutFramePaths) const
```

AST · строки 179–199

```
181 Вызывает Algo::Transform(CalibrationFramePaths, OutFramePaths, [InCameraIndex](const FMetaHumanCalibrationFramePaths& InStereoFramePaths) -> FString { if (InCameraIndex == 0) { return InStereoFramePaths.FirstCamera; } else { return InStereoFramePaths.SecondCamera; } })
193 Если (OutFramePaths.IsEmpty())
195   Возвращает false
198 Возвращает true
```

<a id="sym-484126"></a>

## FMetaHumanCalibrationFrameResolver::GetFramePathsForCameraIndex::__anonf76b96b90102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationFrameResolver.cpp, строка 182 · function

```
FString FMetaHumanCalibrationFrameResolver::GetFramePathsForCameraIndex::__anonf76b96b90102(const FMetaHumanCalibrationFramePaths& InStereoFramePaths)
```

Лямбда AST · строки 182–191

```
181 Захват лямбды — [InCameraIndex]
183 Если (InCameraIndex == 0)
185   Возвращает InStereoFramePaths.FirstCamera
187 Иначе
189   Возвращает InStereoFramePaths.SecondCamera
```

<a id="sym-484127"></a>

## FMetaHumanCalibrationFrameResolver::GetCalibrationFramePathsForFrameIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationFrameResolver.cpp, строка 201 · function

```
bool FMetaHumanCalibrationFrameResolver::GetCalibrationFramePathsForFrameIndex(int32 InFrameIndex,FMetaHumanCalibrationFramePaths & OutCalibrationFrame) const
```

AST · строки 201–210

```
203 Если (!CalibrationFramePaths.IsValidIndex(InFrameIndex))
205   Возвращает false
208 Записывает в OutCalibrationFrame значение CalibrationFramePaths[InFrameIndex]
209 Возвращает true
```

<a id="sym-484128"></a>

## FMetaHumanCalibrationFrameResolver::GetCalibrationFramePaths

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationFrameResolver.cpp, строка 212 · function

```
TArray<FMetaHumanCalibrationFramePaths> FMetaHumanCalibrationFrameResolver::GetCalibrationFramePaths() const
```

AST · строки 212–215

```
214 Возвращает CalibrationFramePaths
```

<a id="sym-484129"></a>

## FMetaHumanCalibrationFrameResolver::HasFrames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationFrameResolver.cpp, строка 217 · function

```
bool FMetaHumanCalibrationFrameResolver::HasFrames() const
```

AST · строки 217–220

```
219 Возвращает !CalibrationFramePaths.IsEmpty()
```

<a id="sym-484130"></a>

## FMetaHumanCalibrationNotificationManager::NotificationOnBegin

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationNotificationManager.cpp, строка 12 · function

```
void FMetaHumanCalibrationNotificationManager::NotificationOnBegin(const FText & InInfoText)
```

AST · строки 12–25

```
14 Если (IsInGameThread())
16   Вызывает NotificationOnBegin_GameThread(InInfoText)
18 Иначе
20   Вызывает ExecuteOnGameThread(TEXT("CalibrationNotificationOnBegin"), [This = AsShared(), InInfoText]() { This->NotificationOnBegin_GameThread(InInfoText); })
```

<a id="sym-484131"></a>

## FMetaHumanCalibrationNotificationManager::NotificationOnBegin::__anona8454d7e0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationNotificationManager.cpp, строка 21 · function

```
FMetaHumanCalibrationNotificationManager::NotificationOnBegin::__anona8454d7e0102()
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — [This = AsShared(), InInfoText]
22 Вызывает This->NotificationOnBegin_GameThread(InInfoText)
```

<a id="sym-484132"></a>

## FMetaHumanCalibrationNotificationManager::NotificationOnEnd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationNotificationManager.cpp, строка 27 · function

```
void FMetaHumanCalibrationNotificationManager::NotificationOnEnd(bool bIsSuccess,TOptional<FText> InSubInfoText)
```

AST · строки 27–40

```
29 Если (IsInGameThread())
31   Вызывает NotificationOnEnd_GameThread(bIsSuccess, MoveTemp(InSubInfoText))
33 Иначе
35   Вызывает ExecuteOnGameThread(TEXT("CalibrationNotificationOnEnd"), [This = AsShared(), bIsSuccess, SubText = MoveTemp(InSubInfoText)]() mutable { This->NotificationOnEnd_GameThread(bIsSuccess, MoveTemp(SubText)); })
```

<a id="sym-484133"></a>

## FMetaHumanCalibrationNotificationManager::NotificationOnEnd::__anona8454d7e0202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationNotificationManager.cpp, строка 36 · function

```
FMetaHumanCalibrationNotificationManager::NotificationOnEnd::__anona8454d7e0202()
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [This = AsShared(), bIsSuccess, SubText = MoveTemp(InSubInfoText)]
37 Вызывает This->NotificationOnEnd_GameThread(bIsSuccess, MoveTemp(SubText))
```

<a id="sym-484134"></a>

## FMetaHumanCalibrationNotificationManager::NotificationOnBegin_GameThread

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationNotificationManager.cpp, строка 42 · function

```
void FMetaHumanCalibrationNotificationManager::NotificationOnBegin_GameThread(const FText & InInfoText)
```

AST · строки 42–56

```
44 Объявляет — FNotificationInfo Info(InInfoText);
45 Записывает в Info.bFireAndForget значение false
46 Записывает в Info.ExpireDuration значение 1.0f
48 Объявляет — FScopeLock Lock(&Mutex);
49 Вызывает checkf(!CurrentNotification.IsValid(), TEXT("Missing NotificationOnEnd call"))
51 Записывает в CurrentNotification значение FSlateNotificationManager::Get().AddNotification(Info)
52 Если (CurrentNotification)
54   Вызывает CurrentNotification->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-484135"></a>

## FMetaHumanCalibrationNotificationManager::NotificationOnEnd_GameThread

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationNotificationManager.cpp, строка 58 · function

```
void FMetaHumanCalibrationNotificationManager::NotificationOnEnd_GameThread(bool bIsSuccess,TOptional<FText> InSubInfoText)
```

AST · строки 58–86

```
60 Объявляет — FScopeLock Lock(&Mutex);
61 Вызывает checkf(CurrentNotification.IsValid(), TEXT("Missing NotificationOnBegin call"))
63 Если (!bIsSuccess)
65   Вызывает CurrentNotification->SetHyperlink(FSimpleDelegate::CreateLambda([]() { FOutputLogModule& OutputLogModule = FModuleManager::Get().LoadModuleChecked<FOutputLogModule>("OutputLog"); OutputLogModule.FocusOutputLog(); }), LOCTEXT("CalibrationOpenLog", "Open Output Log"))
71   Вызывает CurrentNotification->SetExpireDuration(5.0f)
72   Вызывает CurrentNotification->SetCompletionState(SNotificationItem::CS_Fail)
74 Иначе
76   Если (InSubInfoText.IsSet())
78     Вызывает CurrentNotification->SetSubText(InSubInfoText.GetValue())
81   Вызывает CurrentNotification->SetCompletionState(SNotificationItem::CS_Success)
84 Вызывает CurrentNotification->ExpireAndFadeout()
85 Записывает в CurrentNotification значение nullptr
```

<a id="sym-484136"></a>

## FMetaHumanCalibrationNotificationManager::NotificationOnEnd_GameThread::__anona8454d7e0302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationNotificationManager.cpp, строка 66 · function

```
FMetaHumanCalibrationNotificationManager::NotificationOnEnd_GameThread::__anona8454d7e0302()
```

Лямбда AST · строки 66–69

```
65 Захват лямбды — []
67 Объявляет — FOutputLogModule& OutputLogModule = FModuleManager::Get().LoadModuleChecked<FOutputLogModule>("OutputLog");
68 Вызывает OutputLogModule.FocusOutputLog()
```

<a id="sym-484137"></a>

## UE::MetaHuman::Image::Private::ConvertBGRAToGrayscale

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationUtils.cpp, строка 29 · function

```
FImage UE::MetaHuman::Image::Private::ConvertBGRAToGrayscale(const FImageView & InSource)
```

AST · строки 29–60

```
31 Объявляет — FImage Dest;
32 Вызывает Dest.Init(InSource.SizeX, InSource.SizeY, ERawImageFormat::G8, InSource.GammaSpace)
34 Если (InSource.Format == ERawImageFormat::BGRA8)
36   Объявляет — const int64 NumTexels = InSource.GetNumPixels();
37   Объявляет — int64 TexelsPerJob;
38   Объявляет — int32 NumJobs = ImageParallelForComputeNumJobsForPixels(TexelsPerJob, NumTexels);
40   Объявляет — const FColor* SrcColors = (const FColor*) InSource.RawData;
41   Объявляет — uint8* DestLum = Dest.RawData.GetData();
43   Вызывает ParallelFor(TEXT("ConvertBGRAToGrayscale"), NumJobs, 1, [=](int64 JobIndex) { const int64 StartIndex = JobIndex * TexelsPerJob; const int64 EndIndex = FMath::Min(StartIndex + TexelsPerJob, NumTexels); for (int64 TexelIndex = StartIndex; TexelIndex < EndIndex; ++TexelIndex) { double Gray = 0.114 * SrcColors[TexelIndex].B + 0.587 * SrcColors[TexelIndex].G + 0.299 * SrcColors[TexelIndex].R; DestLum[TexelIndex] = FMath::RoundToInt32(Gray); } }, EParallelForFlags::Unbalanced)
56   Возвращает Dest
59 Возвращает Dest
```

<a id="sym-484138"></a>

## UE::MetaHuman::Image::Private::ConvertBGRAToGrayscale::__anon2df1802d0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationUtils.cpp, строка 44 · function

```
UE::MetaHuman::Image::Private::ConvertBGRAToGrayscale::__anon2df1802d0102(int64 JobIndex)
```

Лямбда AST · строки 44–54

```
43 Захват лямбды — [=]
45 Объявляет — const int64 StartIndex = JobIndex * TexelsPerJob;
46 Объявляет — const int64 EndIndex = FMath::Min(StartIndex + TexelsPerJob, NumTexels);
48 Цикл — for (int64 TexelIndex = StartIndex; TexelIndex < EndIndex; ++TexelIndex)
50   Объявляет — double Gray = 0.114 * SrcColors[TexelIndex].B + 0.587 * SrcColors[TexelIndex].G + 0.299 * SrcColors[TexelIndex].R;
51   Записывает в DestLum[TexelIndex] значение FMath::RoundToInt32(Gray)
```

<a id="sym-484139"></a>

## UE::MetaHuman::Image::GetImagePaths

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationUtils.cpp, строка 64 · function

```
TArray<FString> UE::MetaHuman::Image::GetImagePaths(TObjectPtr<UImgMediaSource> InImgMediaSource)
```

AST · строки 64–77

```
66 Объявляет — FString ImageDirectoryPath;
67 Объявляет — TArray<FString> ImageNames;
68 Объявляет — TArray<FString> ImagePaths;
69 Вызывает FImageSequenceUtils::GetImageSequencePathAndFilesFromAsset(InImgMediaSource, ImageDirectoryPath, ImageNames)
71 Перебор — for (FString ImageName : ImageNames)
73   Вызывает ImagePaths.Add(FPaths::Combine(ImageDirectoryPath, ImageName))
76 Возвращает ImagePaths
```

<a id="sym-484140"></a>

## UE::MetaHuman::Image::GetStringFromTimespan

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationUtils.cpp, строка 79 · function

```
FString UE::MetaHuman::Image::GetStringFromTimespan(const FTimespan & InTimespan)
```

AST · строки 79–95

```
81 Объявляет — FString Result;
82 Если (InTimespan.GetHours() == 0)
84   Записывает в Result значение InTimespan.ToString(TEXT("%m:%s.%f"))
86 Иначе
88   Записывает в Result значение InTimespan.ToString()
92 Вызывает Result.RemoveAt(0, 1)
94 Возвращает Result
```

<a id="sym-484141"></a>

## UE::MetaHuman::Image::GetGrayscaleImage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationUtils.cpp, строка 97 · function

```
TOptional<FImage> UE::MetaHuman::Image::GetGrayscaleImage(const FString & InFullImagePath)
```

AST · строки 97–119

```
99 Объявляет — TOptional<FImage> ImageOpt = GetImage(InFullImagePath);
101 Если (!ImageOpt.IsSet())
103   Возвращает {}
106 Объявляет — FImage Image = MoveTemp(ImageOpt.GetValue());
108 Объявляет — FImage Grayscale;
109 Если (Image.Format == ERawImageFormat::BGRA8)
111   Записывает в Grayscale значение Private::ConvertBGRAToGrayscale(Image)
113 Иначе
115   Вызывает Image.CopyTo(Grayscale, ERawImageFormat::G8, Image.GammaSpace)
118 Возвращает Grayscale
```

<a id="sym-484142"></a>

## UE::MetaHuman::Image::GetGrayscaleImageData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationUtils.cpp, строка 121 · function

```
TArray64<uint8> UE::MetaHuman::Image::GetGrayscaleImageData(const FString & InFullImagePath)
```

AST · строки 121–151

```
123 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::Get().LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
126 Объявляет — EImageFormat ImageFormat = ImageWrapperModule.GetImageFormatFromExtension(*InFullImagePath);
127 Если (ImageFormat == EImageFormat::Invalid)
129   Возвращает TArray64<uint8>()
132 Объявляет — TArray<uint8> RawFileData;
133 Если (!FFileHelper::LoadFileToArray(RawFileData, *InFullImagePath))
135   Возвращает TArray64<uint8>()
138 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(ImageFormat);
139 Вызывает ImageWrapper->SetCompressed(RawFileData.GetData(), RawFileData.Num())
141 Объявляет — TArray64<uint8> ImageData;
142 Объявляет — static constexpr int32 BitDepth = 8;
143 Вызывает ImageWrapper->GetRaw(ERGBFormat::Gray, BitDepth, ImageData)
145 Если (ImageData.IsEmpty())
147   Возвращает TArray64<uint8>()
150 Возвращает ImageData
```

<a id="sym-484143"></a>

## UE::MetaHuman::Image::GetImage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationUtils.cpp, строка 153 · function

```
TOptional<FImage> UE::MetaHuman::Image::GetImage(const FString & InFullImagePath)
```

AST · строки 153–168

```
155 Объявляет — FImage Image;
156 Объявляет — bool bSuccess = FImageUtils::LoadImage(*InFullImagePath, Image);
157 Если (!bSuccess)
159   Возвращает {}
162 Если (Image.Format != ERawImageFormat::BGRA8)
164   Вызывает Image.ChangeFormat(ERawImageFormat::BGRA8, EGammaSpace::sRGB)
167 Возвращает Image
```

<a id="sym-484144"></a>

## UE::MetaHuman::Image::GetImageData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationUtils.cpp, строка 170 · function

```
TArray64<uint8> UE::MetaHuman::Image::GetImageData(const FString & InFullImagePath)
```

AST · строки 170–179

```
172 Объявляет — TOptional<FImage> MaybeImage = GetImage(InFullImagePath);
173 Если (MaybeImage.IsSet())
175   Возвращает MaybeImage.GetValue().RawData
178 Возвращает TArray64<uint8>()
```

<a id="sym-484145"></a>

## UE::MetaHuman::Image::FilterFramePaths

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationUtils.cpp, строка 181 · function

```
TPair<TArray<FString>,TArray<FString>> UE::MetaHuman::Image::FilterFramePaths(const UFootageCaptureData * InCaptureData,FFilteringPredicate InPredicate)
```

AST · строки 181–216

```
183 Вызывает check(InPredicate.IsBound())
185 Объявляет — FString FirstCameraName = InCaptureData->ImageSequences[0]->GetName();
186 Объявляет — FString SecondCameraName = InCaptureData->ImageSequences[1]->GetName();
188 Объявляет — TArray<FString> FirstCameraImageNames;
189 Объявляет — TArray<FString> SecondCameraImageNames;
190 Вызывает FImageSequenceUtils::GetImageSequenceFilesFromPath(InCaptureData->ImageSequences[0]->GetFullPath(), FirstCameraImageNames)
191 Вызывает FImageSequenceUtils::GetImageSequenceFilesFromPath(InCaptureData->ImageSequences[1]->GetFullPath(), SecondCameraImageNames)
193 Вызывает check(FirstCameraImageNames.Num() == SecondCameraImageNames.Num())
195 Объявляет — TArray<FString> FirstCameraImagePaths;
196 Объявляет — TArray<FString> SecondCameraImagePaths;
197 Цикл — for (int32 FrameIndex = 0; FrameIndex < FirstCameraImageNames.Num(); ++FrameIndex)
199   Если (InPredicate.Execute(FrameIndex))
201     Объявляет — FString FirstCameraImagePath = FPaths::Combine(InCaptureData->ImageSequences[0]->GetFullPath(), FirstCameraImageNames[FrameIndex]);
202     Объявляет — FString SecondCameraImagePath = FPaths::Combine(InCaptureData->ImageSequences[1]->GetFullPath(), SecondCameraImageNames[FrameIndex]);
204     Вызывает FirstCameraImagePaths.Add(MoveTemp(FirstCameraImagePath))
205     Вызывает SecondCameraImagePaths.Add(MoveTemp(SecondCameraImagePath))
209 Объявляет — TPair<TArray<FString>, TArray<FString>> Output;
210 Записывает в Output.Key значение MoveTemp(FirstCameraImagePaths)
211 Записывает в Output.Value значение MoveTemp(SecondCameraImagePaths)
213 Вызывает check(Output.Key.Num() == Output.Value.Num())
215 Возвращает Output
```

<a id="sym-484146"></a>

## UE::MetaHuman::Image::FilterFramePaths

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationUtils.cpp, строка 218 · function

```
TPair<TArray<FString>,TArray<FString>> UE::MetaHuman::Image::FilterFramePaths(const TPair<TArray<FString>,TArray<FString>> & InImagePaths,FFilteringPredicate InPredicate)
```

AST · строки 218–241

```
221 Объявляет — const auto& [FirstCameraImagePaths, SecondCameraImagePaths] = InImagePaths;
223 Объявляет — TArray<FString> FilteredFirstCameraPaths;
224 Объявляет — TArray<FString> FilteredSecondCameraPaths;
225 Цикл — for (int32 FrameIndex = 0; FrameIndex < FirstCameraImagePaths.Num(); ++FrameIndex)
227   Если (InPredicate.Execute(FrameIndex))
229     Вызывает FilteredFirstCameraPaths.Add(FirstCameraImagePaths[FrameIndex])
230     Вызывает FilteredSecondCameraPaths.Add(SecondCameraImagePaths[FrameIndex])
234 Объявляет — TPair<TArray<FString>, TArray<FString>> Output;
235 Записывает в Output.Key значение MoveTemp(FilteredFirstCameraPaths)
236 Записывает в Output.Value значение MoveTemp(FilteredSecondCameraPaths)
238 Вызывает check(Output.Key.Num() == Output.Value.Num())
240 Возвращает Output
```

<a id="sym-484147"></a>

## UE::MetaHuman::Image::FilterFrameIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationUtils.cpp, строка 243 · function

```
TArray<int32> UE::MetaHuman::Image::FilterFrameIndices(const TPair<TArray<FString>,TArray<FString>> & InImagePaths,FFilteringPredicate InPredicate)
```

AST · строки 243–260

```
246 Объявляет — const auto& [FirstCameraImagePaths, SecondCameraImagePaths] = InImagePaths;
248 Вызывает check(FirstCameraImagePaths.Num() == SecondCameraImagePaths.Num())
250 Объявляет — TArray<int32> FrameIndices;
251 Цикл — for (int32 FrameIndex = 0; FrameIndex < FirstCameraImagePaths.Num(); ++FrameIndex)
253   Если (InPredicate.Execute(FrameIndex))
255     Вызывает FrameIndices.Add(FrameIndex)
259 Возвращает FrameIndices
```

<a id="sym-484148"></a>

## UE::MetaHuman::Image::GetCameraId

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationUtils.cpp, строка 262 · function

```
FString UE::MetaHuman::Image::GetCameraId(TObjectPtr<const UObject> InObject)
```

AST · строки 262–278

```
264 Вызывает check(InObject)
265 Объявляет — UPackage* Package = InObject->GetPackage();
267 Вызывает check(Package)
269 Объявляет — FMetaData& Metadata = Package->GetMetaData();
270 Объявляет — FName CameraIdTag = GET_MEMBER_NAME_CHECKED(UCaptureMetadata, CameraId);
272 Если (Metadata.HasValue(InObject, CameraIdTag))
274   Возвращает Metadata.GetValue(InObject, CameraIdTag)
277 Возвращает InObject->GetName()
```

<a id="sym-484149"></a>

## UE::MetaHuman::Points::ScalePointsInPlace

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationUtils.cpp, строка 284 · function

```
void UE::MetaHuman::Points::ScalePointsInPlace(TArray<FVector2D> & InPoints,float InScale)
```

AST · строки 284–290

```
286 Перебор — for (FVector2D& Point : InPoints)
288   Записывает в Point значение Point / InScale
```

<a id="sym-484150"></a>

## UE::MetaHuman::Points::MapTexturePointToLocalWidgetSpace

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationUtils.cpp, строка 292 · function

```
FVector2D UE::MetaHuman::Points::MapTexturePointToLocalWidgetSpace(const FVector2D & InPoint,const FVector2D & InTextureSize,const FBox2D & InUV,const FVector2D & InWidgetSize)
```

AST · строки 292–304

```
297 Объявляет — FVector2D UVMin = InUV.Min;
298 Объявляет — FVector2D UVSize = InUV.GetSize();
300 Объявляет — FVector2D NormalizedUV = InPoint / InTextureSize;
301 Объявляет — FVector2D RelativeUV = (NormalizedUV - UVMin) / UVSize;
303 Возвращает RelativeUV * InWidgetSize
```

<a id="sym-484151"></a>

## UE::MetaHuman::Points::MapWidgetPointToTextureSpace

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationUtils.cpp, строка 306 · function

```
FVector2D UE::MetaHuman::Points::MapWidgetPointToTextureSpace(const FVector2D & InWidgetPoint,const FVector2D & InWidgetSize,const FBox2D & InUV,const FVector2D & InTextureSize)
```

AST · строки 306–318

```
311 Объявляет — FVector2D UVMin = InUV.Min;
312 Объявляет — FVector2D UVSize = InUV.GetSize();
314 Объявляет — FVector2D NormalizedUV = InWidgetPoint / InWidgetSize;
315 Объявляет — FVector2D RelativeUV = (NormalizedUV * UVSize) + UVMin;
317 Возвращает RelativeUV * InTextureSize
```

<a id="sym-484152"></a>

## UE::MetaHuman::Points::MapTextureSizeToLocalWidgetSize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationUtils.cpp, строка 320 · function

```
FVector2D UE::MetaHuman::Points::MapTextureSizeToLocalWidgetSize(const FVector2D & InBeginPoint,const FVector2D & InCurrentSize,const FVector2D & InTextureSize,const FBox2D & InUV,const FVector2D & InWidgetSize)
```

AST · строки 320–333

```
326 Объявляет — FVector2D BeginPoint = MapTexturePointToLocalWidgetSpace(InBeginPoint, InTextureSize, InUV, InWidgetSize);
327 Объявляет — FVector2D EndPoint = MapTexturePointToLocalWidgetSpace(InBeginPoint + InCurrentSize, InTextureSize, InUV, InWidgetSize);
329 Записывает в BeginPoint значение FVector2D::Clamp(BeginPoint, FVector2D(0.0, 0.0), InWidgetSize)
330 Записывает в EndPoint значение FVector2D::Clamp(EndPoint, FVector2D(0.0, 0.0), InWidgetSize)
332 Возвращает EndPoint - BeginPoint
```

<a id="sym-484153"></a>

## UE::MetaHuman::Points::MapRealTextureSizeToLocalWidgetSize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationUtils.cpp, строка 335 · function

```
FVector2D UE::MetaHuman::Points::MapRealTextureSizeToLocalWidgetSize(const FVector2D & InBeginPoint,const FVector2D & InCurrentSize,const FVector2D & InTextureSize,const FBox2D & InUV,const FVector2D & InWidgetSize)
```

AST · строки 335–345

```
341 Объявляет — FVector2D BeginPoint = MapTexturePointToLocalWidgetSpace(InBeginPoint, InTextureSize, InUV, InWidgetSize);
342 Объявляет — FVector2D EndPoint = MapTexturePointToLocalWidgetSpace(InBeginPoint + InCurrentSize, InTextureSize, InUV, InWidgetSize);
344 Возвращает EndPoint - BeginPoint
```

<a id="sym-484154"></a>

## UE::MetaHuman::Points::IsOutsideWidgetBounds

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanCalibrationUtils.cpp, строка 347 · function

```
bool UE::MetaHuman::Points::IsOutsideWidgetBounds(const FVector2D & ScaledPoint,const FVector2D & WidgetSize)
```

AST · строки 347–351

```
349 Возвращает ScaledPoint.X < 0.0f || ScaledPoint.Y < 0.0f || ScaledPoint.X > WidgetSize.X || ScaledPoint.Y > WidgetSize.Y
```

<a id="sym-484155"></a>

## FMetaHumanChessboardPointCounter::FMetaHumanChessboardPointCounter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanChessboardPointCounter.cpp, строка 5 · function

```
FMetaHumanChessboardPointCounter::FMetaHumanChessboardPointCounter(const FVector2D & InCoverageMapSize,const TPair<FString,FString> & InCameraNames,const TPair<FIntVector2,FIntVector2> & InImageSizes)
```

AST · строки 5–14

```
8 Инициализирует — : CoverageMapSize(InCoverageMapSize) , CameraNames(InCameraNames) , ImageSizes(InImageSizes)
13 Вызывает Invalidate()
```

<a id="sym-484156"></a>

## FMetaHumanChessboardPointCounter::Invalidate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanChessboardPointCounter.cpp, строка 16 · function

```
void FMetaHumanChessboardPointCounter::Invalidate(TOptional<FVector2D> InCoverageMapSize)
```

AST · строки 16–28

```
18 Если (InCoverageMapSize.IsSet())
20   Записывает в CoverageMapSize значение InCoverageMapSize.GetValue()
23 Вызывает ArrayOfBlocks.Empty()
24 Вызывает NumberOfPointsPerBlock.Empty()
26 Вызывает InvalidateForCamera(CameraNames.Key, ImageSizes.Key)
27 Вызывает InvalidateForCamera(CameraNames.Value, ImageSizes.Value)
```

<a id="sym-484157"></a>

## FMetaHumanChessboardPointCounter::Invalidate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanChessboardPointCounter.cpp, строка 30 · function

```
void FMetaHumanChessboardPointCounter::Invalidate(const FFramePerCameraPointsArray & InFrameArray,TOptional<FVector2D> InCoverageMapSize)
```

AST · строки 30–34

```
32 Вызывает Invalidate(MoveTemp(InCoverageMapSize))
33 Вызывает Update(InFrameArray)
```

<a id="sym-484158"></a>

## FMetaHumanChessboardPointCounter::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanChessboardPointCounter.cpp, строка 36 · function

```
void FMetaHumanChessboardPointCounter::Update(const FString & InCameraName,const FPoints & InPoints)
```

AST · строки 36–53

```
38 Вызывает check(ArrayOfBlocks.Contains(InCameraName))
40 Объявляет — const TArray<FBox2D>& ArrayOfBlocksForCamera = ArrayOfBlocks[InCameraName];
42 Перебор — for (const FVector2D& Point : InPoints)
44   Цикл — for (int32 Index = 0; Index < ArrayOfBlocksForCamera.Num(); ++Index)
46     Если (ArrayOfBlocksForCamera[Index].IsInside(Point))
48       Операция — ++NumberOfPointsPerBlock[InCameraName][Index]
49       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-484159"></a>

## FMetaHumanChessboardPointCounter::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanChessboardPointCounter.cpp, строка 55 · function

```
void FMetaHumanChessboardPointCounter::Update(const FString & InCameraName,const FFramePointsMap & InFramePointsMap)
```

AST · строки 55–61

```
57 Перебор — for (const TPair<int32, FPoints>& FramePointsPair : InFramePointsMap)
59   Вызывает Update(InCameraName, FramePointsPair.Value)
```

<a id="sym-484160"></a>

## FMetaHumanChessboardPointCounter::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanChessboardPointCounter.cpp, строка 63 · function

```
void FMetaHumanChessboardPointCounter::Update(const FFramePerCameraPoints & InFramePerCameraPoints)
```

AST · строки 63–81

```
65 Перебор — for (const TPair<FString, FPoints>& FramePerCameraPointsPair : InFramePerCameraPoints)
67   Объявляет — const TArray<FBox2D>& ArrayOfBlocksForCamera = ArrayOfBlocks[FramePerCameraPointsPair.Key];
69   Перебор — for (const FVector2D& Point : FramePerCameraPointsPair.Value)
71     Цикл — for (int32 Index = 0; Index < ArrayOfBlocksForCamera.Num(); ++Index)
73       Если (ArrayOfBlocksForCamera[Index].IsInside(Point))
75         Операция — ++NumberOfPointsPerBlock[FramePerCameraPointsPair.Key][Index]
76         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-484161"></a>

## FMetaHumanChessboardPointCounter::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanChessboardPointCounter.cpp, строка 83 · function

```
void FMetaHumanChessboardPointCounter::Update(const FFramePerCameraPointsArray & InFramePerCameraArray)
```

AST · строки 83–89

```
85 Перебор — for (const FFramePerCameraPoints& FramePerCameraPoints : InFramePerCameraArray)
87   Вызывает Update(FramePerCameraPoints)
```

<a id="sym-484162"></a>

## FMetaHumanChessboardPointCounter::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanChessboardPointCounter.cpp, строка 91 · function

```
void FMetaHumanChessboardPointCounter::Update(const FFramePerCameraPointsMap & InFramePerCameraMap)
```

AST · строки 91–97

```
93 Перебор — for (const TPair<int32, FFramePerCameraPoints>& FramePerCameraPointsPair : InFramePerCameraMap)
95   Вызывает Update(FramePerCameraPointsPair.Value)
```

<a id="sym-484163"></a>

## FMetaHumanChessboardPointCounter::GetBlockIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanChessboardPointCounter.cpp, строка 99 · function

```
TArray<int32> FMetaHumanChessboardPointCounter::GetBlockIndices(const FString & InCameraName)
```

AST · строки 99–112

```
101 Вызывает check(ArrayOfBlocks.Contains(InCameraName))
103 Объявляет — const TArray<FBox2D>& ArrayOfBlocksForCamera = ArrayOfBlocks[InCameraName];
105 Объявляет — TArray<int32> BlockIndices;
106 Цикл — for (int32 Index = 0; Index < ArrayOfBlocksForCamera.Num(); ++Index)
108   Вызывает BlockIndices.Add(Index)
111 Возвращает BlockIndices
```

<a id="sym-484164"></a>

## FMetaHumanChessboardPointCounter::GetOccupiedBlockIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanChessboardPointCounter.cpp, строка 114 · function

```
TArray<int32> FMetaHumanChessboardPointCounter::GetOccupiedBlockIndices(const FString & InCameraName,int32 InOccupancyThreshold)
```

AST · строки 114–131

```
116 Вызывает check(ArrayOfBlocks.Contains(InCameraName))
118 Объявляет — const TArray<FBox2D>& ArrayOfBlocksForCamera = ArrayOfBlocks[InCameraName];
120 Объявляет — TArray<int32> BlockIndices;
121 Цикл — for (int32 Index = 0; Index < ArrayOfBlocksForCamera.Num(); ++Index)
123   Объявляет — TOptional<int32> CountForBlock = GetCountForBlock(InCameraName, Index);
124   Если (CountForBlock.IsSet() && CountForBlock.GetValue() > InOccupancyThreshold)
126     Вызывает BlockIndices.Add(Index)
130 Возвращает BlockIndices
```

<a id="sym-484165"></a>

## FMetaHumanChessboardPointCounter::GetOccupiedBlockIndicesAndCount

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanChessboardPointCounter.cpp, строка 133 · function

```
TMap<int32,int32> FMetaHumanChessboardPointCounter::GetOccupiedBlockIndicesAndCount(const FString & InCameraName,int32 InOccupancyThreshold)
```

AST · строки 133–150

```
135 Вызывает check(ArrayOfBlocks.Contains(InCameraName))
137 Объявляет — const TArray<FBox2D>& ArrayOfBlocksForCamera = ArrayOfBlocks[InCameraName];
139 Объявляет — TMap<int32, int32> BlockIndicesAndCount;
140 Цикл — for (int32 Index = 0; Index < ArrayOfBlocksForCamera.Num(); ++Index)
142   Объявляет — TOptional<int32> CountForBlock = GetCountForBlock(InCameraName, Index);
143   Если (CountForBlock.IsSet() && CountForBlock.GetValue() > InOccupancyThreshold)
145     Вызывает BlockIndicesAndCount.Add(Index, CountForBlock.GetValue())
149 Возвращает BlockIndicesAndCount
```

<a id="sym-484166"></a>

## FMetaHumanChessboardPointCounter::GetCountForBlock

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanChessboardPointCounter.cpp, строка 152 · function

```
TOptional<int32> FMetaHumanChessboardPointCounter::GetCountForBlock(const FString & InCameraName,int32 InBlockIndex) const
```

AST · строки 152–160

```
154 Если (NumberOfPointsPerBlock[InCameraName].IsValidIndex(InBlockIndex))
156   Возвращает NumberOfPointsPerBlock[InCameraName][InBlockIndex]
159 Возвращает {}
```

<a id="sym-484167"></a>

## FMetaHumanChessboardPointCounter::GetBlockSize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanChessboardPointCounter.cpp, строка 162 · function

```
FVector2D FMetaHumanChessboardPointCounter::GetBlockSize() const
```

AST · строки 162–165

```
164 Возвращает FVector2D(ImageSizes.Key) / CoverageMapSize
```

<a id="sym-484168"></a>

## FMetaHumanChessboardPointCounter::GetBlock

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanChessboardPointCounter.cpp, строка 167 · function

```
FBox2D FMetaHumanChessboardPointCounter::GetBlock(const FString & InCameraName,int32 InBlockIndex)
```

AST · строки 167–173

```
169 Вызывает check(ArrayOfBlocks.Contains(InCameraName))
170 Вызывает check(ArrayOfBlocks[InCameraName].IsValidIndex(InBlockIndex))
172 Возвращает ArrayOfBlocks[InCameraName][InBlockIndex]
```

<a id="sym-484169"></a>

## FMetaHumanChessboardPointCounter::InvalidateForCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Utils/MetaHumanChessboardPointCounter.cpp, строка 175 · function

```
void FMetaHumanChessboardPointCounter::InvalidateForCamera(const FString & InCamera,const FIntVector2 & InImageSize)
```

AST · строки 175–192

```
177 Объявляет — int32 XSize = InImageSize.X / CoverageMapSize.X;
178 Объявляет — int32 YSize = InImageSize.Y / CoverageMapSize.Y;
180 Объявляет — TArray<FBox2D>& CameraBlocks = ArrayOfBlocks.Add(InCamera);
182 Цикл — for (int32 YIndex = 0; YIndex < CoverageMapSize.Y; ++YIndex)
184   Цикл — for (int32 XIndex = 0; XIndex < CoverageMapSize.X; ++XIndex)
186     Объявляет — FBox2D Block(FVector2D(XIndex * XSize, YIndex * YSize), FVector2D((XIndex + 1) * XSize, (YIndex + 1) * YSize));
187     Вызывает CameraBlocks.Add(MoveTemp(Block))
191 Вызывает NumberOfPointsPerBlock.Add(InCamera).AddZeroed(CameraBlocks.Num())
```

<a id="sym-484170"></a>

## Private::GetColorForFrameState

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 18 · function

```
FLinearColor Private::GetColorForFrameState(EFrameState::Type InState)
```

AST · строки 18–30

```
20 Выбор ветви — switch (InState)
22   Ветка EFrameState::Ok
23     Возвращает FLinearColor(0.07059f, 0.32941f, 0.07059f)
24   Ветка EFrameState::Bad
25     Возвращает FLinearColor(0.32941f, 0.07059f, 0.07059f)
26   Ветка EFrameState::Neutral
27   Ветка default
28     Возвращает FLinearColor::White
```

<a id="sym-484171"></a>

## SMetaHumanImageViewerStateVisualizer::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 38 · function

```
SMetaHumanImageViewerStateVisualizer::SLATE_BEGIN_ARGS(SMetaHumanImageViewerStateVisualizer)
```

AST · строки 38–42

```
39 Инициализирует — : _ProgressBarHeight(10.0f) , _FrameStateProvider(nullptr)
41 Пустое тело функции.
```

<a id="sym-484172"></a>

## SMetaHumanImageViewerStateVisualizer::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 44 · function

```
SMetaHumanImageViewerStateVisualizer::SLATE_ARGUMENT(float,ProgressBarHeight)
```

Границы Ctags · строки 44–53

```
51 Записывает в ProgressBarHeight значение InArguments._ProgressBarHeight
52 Записывает в FrameStateProvider значение InArguments._FrameStateProvider
```

<a id="sym-484173"></a>

## SMetaHumanImageViewerStateVisualizer::ComputeDesiredSize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 55 · function

```
FVector2D SMetaHumanImageViewerStateVisualizer::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 0.0, ProgressBarHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FVector2D(0.0, ProgressBarHeight)
```

<a id="sym-484174"></a>

## SMetaHumanImageViewerStateVisualizer::OnPaint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 62 · function

```
int32 SMetaHumanImageViewerStateVisualizer::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 62–116

```
70 Если (!FrameStateProvider)
72   Возвращает InLayerId
75 Объявляет — const TMap<int32, EFrameState::Type>& FrameStates = FrameStateProvider->GetFrameStates();
76 Объявляет — int32 NumberOfFrames = FrameStateProvider->GetNumberOfFrames();
78 Если (FrameStates.IsEmpty() || NumberOfFrames == 0)
80   Возвращает InLayerId
83 Операция — ++InLayerId
85 Объявляет — float BlockSize = InAllottedGeometry.Size.X / NumberOfFrames;
87 Перебор — for (const TPair<int32, EFrameState::Type>& FrameStatePair : FrameStates)
89   Объявляет — FLinearColor Color = Private::GetColorForFrameState(FrameStatePair.Value);
91   Объявляет — float ActualDrawSize = BlockSize;
92   Если (FrameStatePair.Key == 0 || FrameStatePair.Key == NumberOfFrames)
94     Обновляет ActualDrawSize операцией *= с 0.5
97   Объявляет — float DrawLocationX = BlockSize * FrameStatePair.Key;
98   Если (FrameStatePair.Key != 0)
100     Обновляет DrawLocationX операцией -= с BlockSize / 2
103   Записывает в DrawLocationX значение FMath::Clamp(DrawLocationX, 0.0f, InAllottedGeometry.Size.X)
105   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, InLayerId, InAllottedGeometry.ToPaintGeometry(FVector2f(ActualDrawSize, ProgressBarHeight), FSlateLayoutTransform(FVector2f(DrawLocationX, 0.0))), FCoreStyle::Get().GetBrush("WhiteBrush"), ESlateDrawEffect::NoPixelSnapping, Color )
115 Возвращает InLayerId
```

<a id="sym-484175"></a>

## SMetaHumanImageViewerScrubber::Construct

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 122 · function

```
void SMetaHumanImageViewerScrubber::Construct(const FArguments & InArgs)
```

AST · строки 122–210

```
124 Записывает в FrameRate значение FMath::IsNearlyZero(InArgs._FrameRate) ? 60.0 : InArgs._FrameRate
126 Объявляет — TSharedRef<SOverlay> OverlayWidget = SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Center) [ SAssignNew(Scrubber, SSlider) .ToolTipText(InArgs._ToolTipText) .Style(InArgs._Style) .OnValueChanged(InArgs._OnValueChanged) .SliderBarColor(FLinearColor::Black) .IsEnabled(true) .IsFocusable(false) .MouseUsesStep(true) .StepSize(1.f) .Value(0.f) .MinValue(0.f) .MaxValue(0.f) .Orientation(Orient_Horizontal) .PreventThrottling(true) ];
147 Если (InArgs._AllowVisualization)
149   Операция — OverlayWidget->AddSlot() .Padding(2.0f, 0.0f, 2.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SMetaHumanImageViewerStateVisualizer) .ProgressBarHeight(InArgs._Style->BarThickness) .FrameStateProvider(this) ]
159 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Bottom) [ OverlayWidget ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(8.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SMetaHumanImageViewerScrubber::HandleTimerTextBlock) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(12.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SMetaHumanImageViewerScrubber::HandleFrameTextBlock) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(12.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SMetaHumanImageViewerScrubber::HandleFrameRateBlock) ] ] ]
```

<a id="sym-484176"></a>

## SMetaHumanImageViewerScrubber::SetFrameStates

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 212 · function

```
void SMetaHumanImageViewerScrubber::SetFrameStates(const TMap<int32,EFrameState::Type> & InFrameState)
```

Выполняет присваивание FrameStates из InFrameState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 212–215

```
214 Записывает в FrameStates значение InFrameState
```

<a id="sym-484177"></a>

## SMetaHumanImageViewerScrubber::SetFrameState

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 217 · function

```
void SMetaHumanImageViewerScrubber::SetFrameState(int32 InFrameNumber,EFrameState::Type InFrameState)
```

Передаёт управление FrameStates.Add с аргументами InFrameNumber, InFrameState. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает FrameStates.Add(InFrameNumber, InFrameState)
```

<a id="sym-484178"></a>

## SMetaHumanImageViewerScrubber::RemoveFrameState

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 222 · function

```
void SMetaHumanImageViewerScrubber::RemoveFrameState(int32 InFrameNumber)
```

Передаёт управление FrameStates.Remove с аргументами InFrameNumber. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает FrameStates.Remove(InFrameNumber)
```

<a id="sym-484179"></a>

## SMetaHumanImageViewerScrubber::RemoveFrameStates

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 227 · function

```
void SMetaHumanImageViewerScrubber::RemoveFrameStates()
```

Передаёт управление FrameStates.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает FrameStates.Empty()
```

<a id="sym-484180"></a>

## SMetaHumanImageViewerScrubber::GetValue

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 232 · function

```
float SMetaHumanImageViewerScrubber::GetValue() const
```

Возвращает результат Scrubber->GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает Scrubber->GetValue()
```

<a id="sym-484181"></a>

## SMetaHumanImageViewerScrubber::SetValue

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 237 · function

```
void SMetaHumanImageViewerScrubber::SetValue(float InValue)
```

AST · строки 237–241

```
239 Объявляет — float ClampedValue = FMath::Clamp(InValue, Scrubber->GetMinValue(), Scrubber->GetMaxValue());
240 Вызывает Scrubber->SetValue(ClampedValue)
```

<a id="sym-484182"></a>

## SMetaHumanImageViewerScrubber::SetMinAndMaxValues

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 243 · function

```
void SMetaHumanImageViewerScrubber::SetMinAndMaxValues(float InMinValue,float InMaxValue)
```

Передаёт управление Scrubber->SetMinAndMaxValues с аргументами InMinValue, InMaxValue. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает Scrubber->SetMinAndMaxValues(InMinValue, InMaxValue)
```

<a id="sym-484183"></a>

## SMetaHumanImageViewerScrubber::GetNumberOfFrames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 248 · function

```
int32 SMetaHumanImageViewerScrubber::GetNumberOfFrames() const
```

AST · строки 248–251

```
250 Возвращает Scrubber->GetMaxValue() - Scrubber->GetMinValue()
```

<a id="sym-484184"></a>

## SMetaHumanImageViewerScrubber::GetFrameStates

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 253 · function

```
const TMap<int32,EFrameState::Type> & SMetaHumanImageViewerScrubber::GetFrameStates() const
```

Границы Ctags · строки 253–256

```
255 Возвращает FrameStates
```

<a id="sym-484185"></a>

## SMetaHumanImageViewerScrubber::OnMouseButtonDown

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 258 · function

```
FReply SMetaHumanImageViewerScrubber::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат Scrubber->OnMouseButtonDown с аргументами InGeometry, InMouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает Scrubber->OnMouseButtonDown(InGeometry, InMouseEvent)
```

<a id="sym-484186"></a>

## SMetaHumanImageViewerScrubber::OnMouseButtonUp

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 263 · function

```
FReply SMetaHumanImageViewerScrubber::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат Scrubber->OnMouseButtonUp с аргументами InGeometry, InMouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает Scrubber->OnMouseButtonUp(InGeometry, InMouseEvent)
```

<a id="sym-484187"></a>

## SMetaHumanImageViewerScrubber::OnMouseCaptureLost

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 268 · function

```
void SMetaHumanImageViewerScrubber::OnMouseCaptureLost(const FCaptureLostEvent & InCaptureLostEvent)
```

Передаёт управление Scrubber->OnMouseCaptureLost с аргументами InCaptureLostEvent. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает Scrubber->OnMouseCaptureLost(InCaptureLostEvent)
```

<a id="sym-484188"></a>

## SMetaHumanImageViewerScrubber::OnMouseMove

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 273 · function

```
FReply SMetaHumanImageViewerScrubber::OnMouseMove(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат Scrubber->OnMouseMove с аргументами InGeometry, InMouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает Scrubber->OnMouseMove(InGeometry, InMouseEvent)
```

<a id="sym-484189"></a>

## SMetaHumanImageViewerScrubber::HandleTimerTextBlock

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 278 · function

```
FText SMetaHumanImageViewerScrubber::HandleTimerTextBlock() const
```

AST · строки 278–297

```
280 Объявляет — using namespace UE::MetaHuman::Image;
282 Объявляет — FFrameNumber FrameNumber(FMath::FloorToInt(GetValue()));
283 Объявляет — FFrameNumber LastFrameNumber(FMath::FloorToInt(Scrubber->GetMaxValue()));
285 Объявляет — FFrameRate ConvertedFrameRate = ConvertFrameRate(FrameRate);
287 Объявляет — const double NumberOfSeconds = FrameNumber.Value * ConvertedFrameRate.AsInterval();
288 Объявляет — FTimespan CurrentTime = FTimespan::FromSeconds(NumberOfSeconds);
290 Объявляет — const double DurationInSeconds = LastFrameNumber.Value * ConvertedFrameRate.AsInterval();
291 Объявляет — FTimespan Duration = FTimespan::FromSeconds(DurationInSeconds);
293 Объявляет — FString CurrentTimeString = GetStringFromTimespan(CurrentTime);
294 Объявляет — FString DurationString = GetStringFromTimespan(Duration);
296 Возвращает FText::Format(LOCTEXT("TimerTextBlock", "{0} / {1}"), FText::FromString(CurrentTimeString), FText::FromString(DurationString))
```

<a id="sym-484190"></a>

## SMetaHumanImageViewerScrubber::HandleFrameTextBlock

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 299 · function

```
FText SMetaHumanImageViewerScrubber::HandleFrameTextBlock() const
```

AST · строки 299–305

```
301 Объявляет — FFrameNumber FrameNumber(FMath::FloorToInt(GetValue()));
302 Объявляет — FFrameNumber LastFrameNumber(FMath::FloorToInt(Scrubber->GetMaxValue()));
304 Возвращает FText::Format(LOCTEXT("FrameTextBlock", "{0} / {1}"), FText::AsNumber(FrameNumber.Value), FText::AsNumber(LastFrameNumber.Value))
```

<a id="sym-484191"></a>

## SMetaHumanImageViewerScrubber::HandleFrameRateBlock

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanImageViewerScrubber.cpp, строка 307 · function

```
FText SMetaHumanImageViewerScrubber::HandleFrameRateBlock() const
```

AST · строки 307–310

```
309 Возвращает ConvertFrameRate(FrameRate).ToPrettyText()
```

<a id="sym-484192"></a>

## UE::MetaHuman::Private::CopyImageToTexture

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanSingleImageViewer.cpp, строка 14 · function

```
void UE::MetaHuman::Private::CopyImageToTexture(const FImage & InImage,UTexture2D * InOutTexture)
```

AST с фрагментами · строки 14–29

```
16 Объявляет — ERawImageFormat::Type PixelFormatRawFormat;
17 Вызывает FImageCoreUtils::GetPixelFormatForRawImageFormat(InImage.Format, &PixelFormatRawFormat)
19 Объявляет — uint8* MipData = static_cast<uint8*>(InOutTexture->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_WRITE));
20 Вызывает check(MipData != nullptr)
21 Операция — ON_SCOPE_EXIT { InOutTexture->GetPlatformData()->Mips[0].BulkData.Unlock(); }
23 Объявляет — const int64 MipDataSize = InOutTexture->GetPlatformData()->Mips[0].BulkData.GetBulkDataSize();
25 Объявляет — FImageView MipImage(MipData, InImage.SizeX, InImage.SizeY, 1, PixelFormatRawFormat, InImage.GammaSpace);
26 Вызывает check(MipImage.GetImageSizeBytes() <= MipDataSize)
28 Вызывает FImageCore::CopyImage(InImage, MipImage)
```

<a id="sym-484193"></a>

## SMetaHumanCalibrationSingleImageViewer::Construct

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanSingleImageViewer.cpp, строка 33 · function

```
void SMetaHumanCalibrationSingleImageViewer::Construct(const FArguments & InArgs)
```

AST · строки 33–50

```
35 Вызывает SMetaHumanImageViewer::Construct(SMetaHumanImageViewer::FArguments())
37 Записывает в Images значение InArgs._Images
38 Записывает в OnAddOverlays значение InArgs._OnAddOverlays
39 Записывает в OnImageClick значение InArgs._OnImageClick
41 Вызывает SetImage(&CameraImageViewerBrush)
42 Вызывает SetNonConstBrush(&CameraImageViewerBrush)
43 Вызывает CameraImageViewerBrush.SetUVRegion(FBox2f{ FVector2f{ 0.0f, 0.0f }, FVector2f{ 1.0f, 1.0f } })
44 Вызывает OnViewChanged.AddLambda([&](FBox2f InUV) { CameraImageViewerBrush.SetUVRegion(InUV); })
49 Вызывает ShowImage(0)
```

<a id="sym-484194"></a>

## SMetaHumanCalibrationSingleImageViewer::Construct::__anon46823d440102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanSingleImageViewer.cpp, строка 45 · function

```
SMetaHumanCalibrationSingleImageViewer::Construct::__anon46823d440102(FBox2f InUV)
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [&]
46 Вызывает CameraImageViewerBrush.SetUVRegion(InUV)
```

<a id="sym-484195"></a>

## SMetaHumanCalibrationSingleImageViewer::SetImages

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanSingleImageViewer.cpp, строка 52 · function

```
void SMetaHumanCalibrationSingleImageViewer::SetImages(TArray<FString> InImages)
```

AST · строки 52–57

```
54 Записывает в Images значение MoveTemp(InImages)
56 Вызывает ShowImage(0)
```

<a id="sym-484196"></a>

## SMetaHumanCalibrationSingleImageViewer::ShowImage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanSingleImageViewer.cpp, строка 59 · function

```
void SMetaHumanCalibrationSingleImageViewer::ShowImage(int32 InImageIndex)
```

AST · строки 59–119

```
61 Если (!Images.IsValidIndex(InImageIndex))
63   Завершает вызов без значения
66 Объявляет — TOptional<FImage> MaybeImage = UE::MetaHuman::Image::GetImage(Images[InImageIndex]);
67 Если (!MaybeImage.IsSet())
69   Завершает вызов без значения
72 Объявляет — const FImage& Image = MaybeImage.GetValue();
74 Объявляет — bool bShouldCreateNewTexture = true;
76 Если (CameraImageTexture)
78   Объявляет — ERawImageFormat::Type PixelFormatRawFormat;
79   Объявляет — EPixelFormat ExpectedPixelFormat = FImageCoreUtils::GetPixelFormatForRawImageFormat(Image.Format, &PixelFormatRawFormat);
81   Если (Image.SizeX == CameraImageTexture->GetSizeX() && Image.SizeY == CameraImageTexture->GetSizeY() && ExpectedPixelFormat == CameraImageTexture->GetPixelFormat())
85     Вызывает UE::MetaHuman::Private::CopyImageToTexture(Image, CameraImageTexture.Get())
86     Вызывает CameraImageTexture->UpdateResource()
88     Записывает в bShouldCreateNewTexture значение false
90   Иначе
93     Вызывает CameraImageViewerBrush.SetResourceObject(nullptr)
94     Вызывает CameraImageTexture->MarkAsGarbage()
95     Вызывает CameraImageTexture.Reset()
99 Если (bShouldCreateNewTexture)
101   Объявляет — UTexture2D* Texture = FImageUtils::CreateTexture2DFromImage(Image);
103   Если (!Texture)
105     Завершает вызов без значения
108   Вызывает CameraImageTexture.Reset(Texture)
111 Вызывает CameraImageViewerBrush.SetResourceObject(CameraImageTexture.Get())
112 Вызывает CameraImageViewerBrush.SetImageSize(FVector2D(CameraImageTexture->GetSizeX(), CameraImageTexture->GetSizeY()))
113 Записывает в CameraImageViewerBrush.DrawAs значение ESlateBrushDrawType::Image
115 Если (bShouldCreateNewTexture)
117   Вызывает ResetView()
```

<a id="sym-484197"></a>

## SMetaHumanCalibrationSingleImageViewer::GetImageSize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanSingleImageViewer.cpp, строка 121 · function

```
FIntVector2 SMetaHumanCalibrationSingleImageViewer::GetImageSize() const
```

AST · строки 121–129

```
123 Если (CameraImageTexture)
125   Возвращает { CameraImageTexture->GetSizeX(), CameraImageTexture->GetSizeY() }
128 Возвращает FIntVector2()
```

<a id="sym-484198"></a>

## SMetaHumanCalibrationSingleImageViewer::GetImageNum

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanSingleImageViewer.cpp, строка 131 · function

```
int32 SMetaHumanCalibrationSingleImageViewer::GetImageNum() const
```

Возвращает результат Images.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает Images.Num()
```

<a id="sym-484199"></a>

## SMetaHumanCalibrationSingleImageViewer::GetImagePath

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanSingleImageViewer.cpp, строка 136 · function

```
FString SMetaHumanCalibrationSingleImageViewer::GetImagePath(int32 InImageIndex) const
```

AST · строки 136–144

```
138 Если (Images.IsValidIndex(InImageIndex))
140   Возвращает Images[InImageIndex]
143 Возвращает FString()
```

<a id="sym-484200"></a>

## SMetaHumanCalibrationSingleImageViewer::GetImagePaths

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanSingleImageViewer.cpp, строка 146 · function

```
const TArray<FString> & SMetaHumanCalibrationSingleImageViewer::GetImagePaths() const
```

Границы Ctags · строки 146–149

```
148 Возвращает Images
```

<a id="sym-484201"></a>

## SMetaHumanCalibrationSingleImageViewer::StartSelecting

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanSingleImageViewer.cpp, строка 151 · function

```
void SMetaHumanCalibrationSingleImageViewer::StartSelecting(FAreaSelectionEnded InOnSelectionEnded)
```

AST · строки 151–154

```
153 Записывает в OnSelectionEnded значение MoveTemp(InOnSelectionEnded)
```

<a id="sym-484202"></a>

## SMetaHumanCalibrationSingleImageViewer::IsSelecting

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanSingleImageViewer.cpp, строка 156 · function

```
bool SMetaHumanCalibrationSingleImageViewer::IsSelecting() const
```

Возвращает результат OnSelectionEnded.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает OnSelectionEnded.IsBound()
```

<a id="sym-484203"></a>

## SMetaHumanCalibrationSingleImageViewer::OnMouseButtonDown

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanSingleImageViewer.cpp, строка 161 · function

```
FReply SMetaHumanCalibrationSingleImageViewer::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 161–184

```
163 Если (!OnSelectionEnded.IsBound())
165   Возвращает SMetaHumanImageViewer::OnMouseButtonDown(InGeometry, InMouseEvent)
168 Если (InMouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
170   Записывает в OnSelectionEnded значение nullptr
171   Возвращает SMetaHumanImageViewer::OnMouseButtonDown(InGeometry, InMouseEvent)
174 Записывает в DraggingArea значение FMetaHumanCalibrationAreaSelection(InGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition()), EKeys::LeftMouseButton)
176 Объявляет — FReply Reply = FReply::Handled();
178 Если (Reply.IsEventHandled())
180   Вызывает Reply.CaptureMouse(SharedThis(this))
183 Возвращает Reply
```

<a id="sym-484204"></a>

## SMetaHumanCalibrationSingleImageViewer::OnMouseMove

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanSingleImageViewer.cpp, строка 186 · function

```
FReply SMetaHumanCalibrationSingleImageViewer::OnMouseMove(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 186–208

```
188 Если (!OnSelectionEnded.IsBound())
190   Возвращает SMetaHumanImageViewer::OnMouseMove(InGeometry, InMouseEvent)
193 Если (!DraggingArea.IsSet())
195   Возвращает SMetaHumanImageViewer::OnMouseMove(InGeometry, InMouseEvent)
198 Объявляет — FVector2D LocalMouse = InGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
200 Если (!DraggingArea->IsDragging() && DraggingArea->AttemptDragStart(InMouseEvent))
202   Вызывает DraggingArea->OnStart(LocalMouse)
205 Вызывает DraggingArea->OnUpdate(LocalMouse)
207 Возвращает FReply::Handled()
```

<a id="sym-484205"></a>

## SMetaHumanCalibrationSingleImageViewer::OnMouseButtonUp

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanSingleImageViewer.cpp, строка 210 · function

```
FReply SMetaHumanCalibrationSingleImageViewer::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST с фрагментами · строки 210–270

```
212 Если (!OnSelectionEnded.IsBound())
214   Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
216     Объявляет — FVector2D LocalMouse = InGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
217     Объявляет — FBox2d UvRegion = CameraImageViewerBrush.GetUVRegion();
218     Объявляет — FVector2D WidgetSize = InGeometry.GetLocalSize();
220     Вызывает OnImageClick.ExecuteIfBound(MoveTemp(LocalMouse), MoveTemp(UvRegion), MoveTemp(WidgetSize))
221     Возвращает FReply::Handled()
224   Возвращает SMetaHumanImageViewer::OnMouseButtonUp(InGeometry, InMouseEvent)
227 Если (InMouseEvent.GetEffectingButton() != EKeys::LeftMouseButton)
229   Возвращает SMetaHumanImageViewer::OnMouseButtonUp(InGeometry, InMouseEvent)
232 Операция — ON_SCOPE_EXIT { OnSelectionEnded = nullptr; }
237 Если (!DraggingArea.IsSet())
239   Возвращает SMetaHumanImageViewer::OnMouseButtonUp(InGeometry, InMouseEvent)
242 Операция — ON_SCOPE_EXIT { DraggingArea.Reset(); }
247 Если (!DraggingArea->IsDragging())
249   Возвращает SMetaHumanImageViewer::OnMouseButtonUp(InGeometry, InMouseEvent)
252 Объявляет — FVector2D LocalMouse = InGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
254 Объявляет — FSlateRect AreaSelected = DraggingArea->OnEnd(LocalMouse);
256 Объявляет — FBox2d UvRegion = CameraImageViewerBrush.GetUVRegion();
257 Объявляет — FVector2D WidgetSize = InGeometry.GetLocalSize();
259 Вызывает check(OnSelectionEnded.IsBound())
260 Вызывает OnSelectionEnded.Execute(MoveTemp(AreaSelected), MoveTemp(UvRegion), MoveTemp(WidgetSize))
262 Объявляет — FReply Reply = FReply::Handled();
264 Если (Reply.IsEventHandled())
266   Вызывает Reply.ReleaseMouseCapture()
269 Возвращает Reply
```

<a id="sym-484206"></a>

## SMetaHumanCalibrationSingleImageViewer::OnPaint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Private/Widgets/SMetaHumanSingleImageViewer.cpp, строка 272 · function

```
int32 SMetaHumanCalibrationSingleImageViewer::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 272–289

```
276 Объявляет — int32 NewLayerId = SMetaHumanImageViewer::OnPaint(InArgs, InAllottedGeometry, InCullingRect, OutDrawElements, InLayerId, InWidgetStyle, bInParentEnabled);
278 Если (DraggingArea.IsSet() && DraggingArea->IsDragging())
280   Операция — ++NewLayerId
281   Вызывает DraggingArea->OnDraw(InAllottedGeometry, OutDrawElements, NewLayerId)
283 Иначе
285   Вызывает OnAddOverlays.ExecuteIfBound(CameraImageViewerBrush.GetUVRegion(), InAllottedGeometry, OutDrawElements, NewLayerId)
288 Возвращает NewLayerId
```

<a id="sym-484207"></a>

## FMetaHumanAreaOfInterest::GetSlateRect

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/MetaHumanAreaOfInterest.h, строка 26 · prototype

```
UE_API FSlateRect FMetaHumanAreaOfInterest::GetSlateRect() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484070)

<a id="sym-484208"></a>

## FMetaHumanAreaOfInterest::SetFromSlateRect

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/MetaHumanAreaOfInterest.h, строка 27 · prototype

```
UE_API void FMetaHumanAreaOfInterest::SetFromSlateRect(const FSlateRect & InSlateRect)
```

[Разбор связанной реализации](symbols-0485.md#sym-484071)

<a id="sym-484209"></a>

## FMetaHumanAreaOfInterest::GetBox2D

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/MetaHumanAreaOfInterest.h, строка 28 · prototype

```
UE_API FBox2D FMetaHumanAreaOfInterest::GetBox2D() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484072)

<a id="sym-484210"></a>

## FMetaHumanAreaOfInterest::SetFromBox2D

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/MetaHumanAreaOfInterest.h, строка 29 · prototype

```
UE_API void FMetaHumanAreaOfInterest::SetFromBox2D(const FBox2D & InBox)
```

[Разбор связанной реализации](symbols-0485.md#sym-484073)

<a id="sym-484211"></a>

## UMetaHumanCalibrationSelector::SelectCalibration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Selectors/MetaHumanCalibrationSelector.h, строка 30 · prototype

```
UCameraCalibration * UMetaHumanCalibrationSelector::SelectCalibration(UFootageCaptureData * CaptureData,const TArray<UCameraCalibration * > & CameraCalibrations) const
```

Явное объявление · строки 30–30

```
30 Событие UMetaHumanCalibrationSelector::SelectCalibration допускает переопределение в Blueprint. Нативная точка реализации — SelectCalibration_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0485.md#sym-484074)

<a id="sym-484212"></a>

## UMetaHumanCalibrationSelector::OrderCalibrations

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Selectors/MetaHumanCalibrationSelector.h, строка 33 · prototype

```
TArray<UCameraCalibration * > UMetaHumanCalibrationSelector::OrderCalibrations(UFootageCaptureData * CaptureData,const TArray<UCameraCalibration * > & CameraCalibrations) const
```

Явное объявление · строки 33–33

```
33 Событие UMetaHumanCalibrationSelector::OrderCalibrations допускает переопределение в Blueprint. Нативная точка реализации — OrderCalibrations_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-484213"></a>

## UMetaHumanCalibrationSelector::GetSettingsClass

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Selectors/MetaHumanCalibrationSelector.h, строка 36 · prototype

```
TSubclassOf<UMetaHumanCalibrationSelectorSettings> UMetaHumanCalibrationSelector::GetSettingsClass() const
```

Явное объявление · строки 36–36

```
36 Событие UMetaHumanCalibrationSelector::GetSettingsClass допускает переопределение в Blueprint. Нативная точка реализации — GetSettingsClass_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-484214"></a>

## UMetaHumanCalibrationSelector::SetSettings

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Selectors/MetaHumanCalibrationSelector.h, строка 39 · function

```
void UMetaHumanCalibrationSelector::SetSettings(UMetaHumanCalibrationSelectorSettings * Settings)
```

AST · строки 39–39

```
39 Записывает в SelectorSettings значение MoveTemp(Settings)
```

<a id="sym-484215"></a>

## UMetaHumanCalibrationSelector::SelectCalibration_Implementation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Selectors/MetaHumanCalibrationSelector.h, строка 43 · prototype

```
UCameraCalibration * UMetaHumanCalibrationSelector::SelectCalibration_Implementation(UFootageCaptureData * InCaptureData,const TArray<UCameraCalibration * > & InCameraCalibrations) const
```

[Разбор связанной реализации](symbols-0485.md#sym-484074)

<a id="sym-484216"></a>

## UMetaHumanCalibrationSelector::OrderCalibrations_Implementation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Selectors/MetaHumanCalibrationSelector.h, строка 45 · prototype

```
TArray<UCameraCalibration * > UMetaHumanCalibrationSelector::OrderCalibrations_Implementation(UFootageCaptureData * InCaptureData,const TArray<UCameraCalibration * > & InCameraCalibrations) const
```

Явное объявление · строки 45–45

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-484217"></a>

## UMetaHumanCalibrationSelector::GetSettingsClass_Implementation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Selectors/MetaHumanCalibrationSelector.h, строка 47 · prototype

```
TSubclassOf<UMetaHumanCalibrationSelectorSettings> UMetaHumanCalibrationSelector::GetSettingsClass_Implementation() const
```

Явное объявление · строки 47–47

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-484218"></a>

## UMetaHumanCalibrationSelector::GetSettings

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Selectors/MetaHumanCalibrationSelector.h, строка 54 · function

```
requires UE::CDerivedFrom<T,UMetaHumanCalibrationSelectorSettings> const T * UMetaHumanCalibrationSelector::GetSettings() const
```

AST · строки 54–54

```
54 Возвращает Cast<T>(SelectorSettings)
```

<a id="sym-484219"></a>

## UMetaHumanCalibrationSelector::GetSettings

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Selectors/MetaHumanCalibrationSelector.h, строка 58 · function

```
requires UE::CDerivedFrom<T,UMetaHumanCalibrationSelectorSettings> T * UMetaHumanCalibrationSelector::GetSettings()
```

AST · строки 58–58

```
58 Возвращает Cast<T>(SelectorSettings)
```

<a id="sym-484220"></a>

## UMetaHumanTimecodeBasedSelector::OrderCalibrations_Implementation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Selectors/MetaHumanTimecodeBasedSelector.h, строка 17 · prototype

```
TArray<UCameraCalibration * > UMetaHumanTimecodeBasedSelector::OrderCalibrations_Implementation(UFootageCaptureData * InCaptureData,const TArray<UCameraCalibration * > & InCameraCalibrations) const
```

Реализация для этой записи пока не установлена.

<a id="sym-484221"></a>

## UMetaHumanTimecodeBasedSelector::GetSettingsClass_Implementation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Selectors/MetaHumanTimecodeBasedSelector.h, строка 18 · prototype

```
TSubclassOf<UMetaHumanCalibrationSelectorSettings> UMetaHumanTimecodeBasedSelector::GetSettingsClass_Implementation() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484078)

<a id="sym-484222"></a>

## FMetaHumanCalibrationStyle::FMetaHumanCalibrationStyle

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Style/MetaHumanCalibrationStyle.h, строка 13 · prototype

```
UE_API FMetaHumanCalibrationStyle::FMetaHumanCalibrationStyle()
```

[Разбор связанной реализации](symbols-0485.md#sym-484079)

<a id="sym-484223"></a>

## FMetaHumanCalibrationStyle::~FMetaHumanCalibrationStyle

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Style/MetaHumanCalibrationStyle.h, строка 14 · prototype

```
UE_API FMetaHumanCalibrationStyle::~FMetaHumanCalibrationStyle()
```

[Разбор связанной реализации](symbols-0485.md#sym-484080)

<a id="sym-484224"></a>

## FMetaHumanCalibrationStyle::Get

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Style/MetaHumanCalibrationStyle.h, строка 16 · prototype

```
UE_API FMetaHumanCalibrationStyle & FMetaHumanCalibrationStyle::Get()
```

[Разбор связанной реализации](symbols-0485.md#sym-484081)

<a id="sym-484225"></a>

## FMetaHumanCalibrationAreaSelection::OnStart

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationAreaSelection.h, строка 16 · prototype

```
UE_API void FMetaHumanCalibrationAreaSelection::OnStart(const FVector2D & InStartingPosition)
```

[Разбор связанной реализации](symbols-0485.md#sym-484110)

<a id="sym-484226"></a>

## FMetaHumanCalibrationAreaSelection::OnUpdate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationAreaSelection.h, строка 17 · prototype

```
UE_API void FMetaHumanCalibrationAreaSelection::OnUpdate(const FVector2D & InNewPosition)
```

[Разбор связанной реализации](symbols-0485.md#sym-484111)

<a id="sym-484227"></a>

## FMetaHumanCalibrationAreaSelection::OnEnd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationAreaSelection.h, строка 18 · prototype

```
UE_API FSlateRect FMetaHumanCalibrationAreaSelection::OnEnd(const FVector2D & InLastPosition)
```

[Разбор связанной реализации](symbols-0485.md#sym-484112)

<a id="sym-484228"></a>

## FMetaHumanCalibrationAreaSelection::OnDraw

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationAreaSelection.h, строка 20 · prototype

```
UE_API void FMetaHumanCalibrationAreaSelection::OnDraw(const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 InPaintOnLayerId) const
```

[Разбор связанной реализации](symbols-0485.md#sym-484113)

<a id="sym-484229"></a>

## FMetaHumanCalibrationFrameResolver::FCameraDescriptor::FCameraDescriptor

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationFrameResolver.h, строка 25 · prototype

```
UE_API FMetaHumanCalibrationFrameResolver::FCameraDescriptor::FCameraDescriptor(TArray<FString> InImagePaths,FTimecode InTimecode,FFrameRate InFrameRate)
```

[Разбор связанной реализации](symbols-0485.md#sym-484118)

<a id="sym-484230"></a>

## FMetaHumanCalibrationFrameResolver::FCameraDescriptor::GetImagePaths

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationFrameResolver.h, строка 27 · prototype

```
UE_API const TArray<FString> & FMetaHumanCalibrationFrameResolver::FCameraDescriptor::GetImagePaths() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484119)

<a id="sym-484231"></a>

## FMetaHumanCalibrationFrameResolver::FCameraDescriptor::GetTimecode

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationFrameResolver.h, строка 28 · prototype

```
UE_API FTimecode FMetaHumanCalibrationFrameResolver::FCameraDescriptor::GetTimecode() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484120)

<a id="sym-484232"></a>

## FMetaHumanCalibrationFrameResolver::FCameraDescriptor::GetFrameRate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationFrameResolver.h, строка 29 · prototype

```
UE_API FFrameRate FMetaHumanCalibrationFrameResolver::FCameraDescriptor::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484121)

<a id="sym-484233"></a>

## FMetaHumanCalibrationFrameResolver::CreateFromCaptureData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationFrameResolver.h, строка 37 · prototype

```
UE_API TOptional<FMetaHumanCalibrationFrameResolver> FMetaHumanCalibrationFrameResolver::CreateFromCaptureData(const UFootageCaptureData * InCaptureData)
```

[Разбор связанной реализации](symbols-0485.md#sym-484122)

<a id="sym-484234"></a>

## FMetaHumanCalibrationFrameResolver::FMetaHumanCalibrationFrameResolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationFrameResolver.h, строка 39 · prototype

```
UE_API FMetaHumanCalibrationFrameResolver::FMetaHumanCalibrationFrameResolver(const FCameraDescriptor & InFirstCamera,const FCameraDescriptor & InSecondCamera)
```

[Разбор связанной реализации](symbols-0485.md#sym-484124)

<a id="sym-484235"></a>

## FMetaHumanCalibrationFrameResolver::GetFramePathsForCameraIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationFrameResolver.h, строка 46 · prototype

```
UE_API bool FMetaHumanCalibrationFrameResolver::GetFramePathsForCameraIndex(int32 InCameraIndex,TArray<FString> & OutFramePaths) const
```

[Разбор связанной реализации](symbols-0485.md#sym-484125)

Комментарий исходника

```
@brief Gets the paths to all the frames for the specified camera index.
@returns true if the camera index is valid and false otherwise.
```

<a id="sym-484236"></a>

## FMetaHumanCalibrationFrameResolver::GetCalibrationFramePathsForFrameIndex

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationFrameResolver.h, строка 52 · prototype

```
UE_API bool FMetaHumanCalibrationFrameResolver::GetCalibrationFramePathsForFrameIndex(int32 InFrameIndex,FMetaHumanCalibrationFramePaths & OutCalibrationFrame) const
```

[Разбор связанной реализации](symbols-0485.md#sym-484127)

Комментарий исходника

```
@brief Gets the calibration frame paths for the specified frame index.
@returns true if the frame index is valid and false otherwise.
```

<a id="sym-484237"></a>

## FMetaHumanCalibrationFrameResolver::GetCalibrationFramePaths

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationFrameResolver.h, строка 55 · prototype

```
UE_API TArray<FMetaHumanCalibrationFramePaths> FMetaHumanCalibrationFrameResolver::GetCalibrationFramePaths() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484128)

Комментарий исходника

```
@brief Gets the calibration frame paths for every frame
```

<a id="sym-484238"></a>

## FMetaHumanCalibrationFrameResolver::HasFrames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationFrameResolver.h, строка 58 · prototype

```
UE_API bool FMetaHumanCalibrationFrameResolver::HasFrames() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484129)

Комментарий исходника

```
@returns true if the resolver has frames.
```

<a id="sym-484239"></a>

## FMetaHumanCalibrationFrameResolver::FMetaHumanCalibrationFrameResolver

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationFrameResolver.h, строка 62 · prototype

```
FMetaHumanCalibrationFrameResolver::FMetaHumanCalibrationFrameResolver(const UFootageCaptureData * InCaptureData)
```

[Разбор связанной реализации](symbols-0485.md#sym-484123)

<a id="sym-484240"></a>

## FMetaHumanCalibrationNotificationManager::NotificationOnBegin

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationNotificationManager.h, строка 15 · prototype

```
UE_API void FMetaHumanCalibrationNotificationManager::NotificationOnBegin(const FText & InInfoText)
```

[Разбор связанной реализации](symbols-0485.md#sym-484130)

<a id="sym-484241"></a>

## FMetaHumanCalibrationNotificationManager::NotificationOnEnd

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationNotificationManager.h, строка 16 · prototype

```
UE_API void FMetaHumanCalibrationNotificationManager::NotificationOnEnd(bool bIsSuccess,TOptional<FText> InSubInfoText=TOptional<FText> ())
```

[Разбор связанной реализации](symbols-0485.md#sym-484132)

<a id="sym-484242"></a>

## FMetaHumanCalibrationNotificationManager::NotificationOnBegin_GameThread

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationNotificationManager.h, строка 20 · prototype

```
void FMetaHumanCalibrationNotificationManager::NotificationOnBegin_GameThread(const FText & InInfoText)
```

[Разбор связанной реализации](symbols-0485.md#sym-484134)

<a id="sym-484243"></a>

## FMetaHumanCalibrationNotificationManager::NotificationOnEnd_GameThread

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationNotificationManager.h, строка 21 · prototype

```
void FMetaHumanCalibrationNotificationManager::NotificationOnEnd_GameThread(bool bIsSuccess,TOptional<FText> InSubInfoText)
```

[Разбор связанной реализации](symbols-0485.md#sym-484135)

<a id="sym-484244"></a>

## UE::MetaHuman::Image::DECLARE_DELEGATE_RetVal_OneParam

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationUtils.h, строка 20 · prototype

```
UE::MetaHuman::Image::DECLARE_DELEGATE_RetVal_OneParam(bool,FFilteringPredicate,int32)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FFilteringPredicate,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-484245"></a>

## UE::MetaHuman::Image::GetImagePaths

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationUtils.h, строка 22 · prototype

```
UE_API TArray<FString> UE::MetaHuman::Image::GetImagePaths(TObjectPtr<UImgMediaSource> InImgMediaSource)
```

[Разбор связанной реализации](symbols-0485.md#sym-484139)

<a id="sym-484246"></a>

## UE::MetaHuman::Image::GetStringFromTimespan

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationUtils.h, строка 23 · prototype

```
UE_API FString UE::MetaHuman::Image::GetStringFromTimespan(const FTimespan & InTimespan)
```

[Разбор связанной реализации](symbols-0485.md#sym-484140)

<a id="sym-484247"></a>

## UE::MetaHuman::Image::GetGrayscaleImage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationUtils.h, строка 24 · prototype

```
UE_API TOptional<FImage> UE::MetaHuman::Image::GetGrayscaleImage(const FString & InFullImagePath)
```

[Разбор связанной реализации](symbols-0485.md#sym-484141)

<a id="sym-484248"></a>

## UE::MetaHuman::Image::GetGrayscaleImageData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationUtils.h, строка 25 · prototype

```
UE_API TArray64<uint8> UE::MetaHuman::Image::GetGrayscaleImageData(const FString & InFullImagePath)
```

[Разбор связанной реализации](symbols-0485.md#sym-484142)

<a id="sym-484249"></a>

## UE::MetaHuman::Image::GetImage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationUtils.h, строка 26 · prototype

```
UE_API TOptional<FImage> UE::MetaHuman::Image::GetImage(const FString & InFullImagePath)
```

[Разбор связанной реализации](symbols-0485.md#sym-484143)

<a id="sym-484250"></a>

## UE::MetaHuman::Image::GetImageData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationUtils.h, строка 27 · prototype

```
UE_API TArray64<uint8> UE::MetaHuman::Image::GetImageData(const FString & InFullImagePath)
```

[Разбор связанной реализации](symbols-0485.md#sym-484144)

<a id="sym-484251"></a>

## UE::MetaHuman::Image::FilterFramePaths

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationUtils.h, строка 29 · prototype

```
UE_API TPair<TArray<FString>,TArray<FString>> UE::MetaHuman::Image::FilterFramePaths(const UFootageCaptureData * InCaptureData,FFilteringPredicate InPredicate)
```

[Разбор связанной реализации](symbols-0485.md#sym-484145)

<a id="sym-484252"></a>

## UE::MetaHuman::Image::FilterFramePaths

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationUtils.h, строка 30 · prototype

```
UE_API TPair<TArray<FString>,TArray<FString>> UE::MetaHuman::Image::FilterFramePaths(const TPair<TArray<FString>,TArray<FString>> & InImagePaths,FFilteringPredicate InPredicate)
```

[Разбор связанной реализации](symbols-0485.md#sym-484146)

<a id="sym-484253"></a>

## UE::MetaHuman::Image::FilterFrameIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationUtils.h, строка 32 · prototype

```
UE_API TArray<int32> UE::MetaHuman::Image::FilterFrameIndices(const TPair<TArray<FString>,TArray<FString>> & InImagePaths,FFilteringPredicate InPredicate)
```

[Разбор связанной реализации](symbols-0485.md#sym-484147)

<a id="sym-484254"></a>

## UE::MetaHuman::Image::FilterFramePaths

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationUtils.h, строка 36 · function

```
TPair<TArray<FString>,TArray<FString>> UE::MetaHuman::Image::FilterFramePaths(const UFootageCaptureData * InCaptureData,Predicate && InPredicate)
```

AST · строки 36–39

```
38 Возвращает FilterFramePaths(InCaptureData, FFilteringPredicate::CreateLambda(MoveTemp(InPredicate)))
```

<a id="sym-484255"></a>

## UE::MetaHuman::Image::FilterFramePaths

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationUtils.h, строка 42 · function

```
TPair<TArray<FString>,TArray<FString>> UE::MetaHuman::Image::FilterFramePaths(const TPair<TArray<FString>,TArray<FString>> & InImagePaths,Predicate && InPredicate)
```

AST · строки 42–46

```
45 Возвращает FilterFramePaths(InImagePaths, FFilteringPredicate::CreateLambda(MoveTemp(InPredicate)))
```

<a id="sym-484256"></a>

## UE::MetaHuman::Image::FilterFrameIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationUtils.h, строка 49 · function

```
TArray<int32> UE::MetaHuman::Image::FilterFrameIndices(const TPair<TArray<FString>,TArray<FString>> & InImagePaths,Predicate && InPredicate)
```

AST · строки 49–53

```
52 Возвращает FilterFrameIndices(InImagePaths, FFilteringPredicate::CreateLambda(MoveTemp(InPredicate)))
```

<a id="sym-484257"></a>

## UE::MetaHuman::Image::GetCameraId

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationUtils.h, строка 55 · prototype

```
UE_API FString UE::MetaHuman::Image::GetCameraId(TObjectPtr<const UObject> InObject)
```

[Разбор связанной реализации](symbols-0485.md#sym-484148)

<a id="sym-484258"></a>

## UE::MetaHuman::Points::ScalePointsInPlace

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationUtils.h, строка 62 · prototype

```
UE_API void UE::MetaHuman::Points::ScalePointsInPlace(TArray<FVector2D> & InPoints,float InScale)
```

[Разбор связанной реализации](symbols-0485.md#sym-484149)

<a id="sym-484259"></a>

## UE::MetaHuman::Points::MapTexturePointToLocalWidgetSpace

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationUtils.h, строка 64 · prototype

```
UE_API FVector2D UE::MetaHuman::Points::MapTexturePointToLocalWidgetSpace(const FVector2D & InPoint,const FVector2D & InTextureSize,const FBox2D & InUV,const FVector2D & InWidgetSize)
```

[Разбор связанной реализации](symbols-0485.md#sym-484150)

<a id="sym-484260"></a>

## UE::MetaHuman::Points::MapWidgetPointToTextureSpace

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationUtils.h, строка 69 · prototype

```
UE_API FVector2D UE::MetaHuman::Points::MapWidgetPointToTextureSpace(const FVector2D & InWidgetPoint,const FVector2D & InWidgetSize,const FBox2D & InUV,const FVector2D & InTextureSize)
```

[Разбор связанной реализации](symbols-0485.md#sym-484151)

<a id="sym-484261"></a>

## UE::MetaHuman::Points::MapTextureSizeToLocalWidgetSize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationUtils.h, строка 74 · prototype

```
UE_API FVector2D UE::MetaHuman::Points::MapTextureSizeToLocalWidgetSize(const FVector2D & InBeginPoint,const FVector2D & InCurrentSize,const FVector2D & InTextureSize,const FBox2D & InUV,const FVector2D & InWidgetSize)
```

[Разбор связанной реализации](symbols-0485.md#sym-484152)

<a id="sym-484262"></a>

## UE::MetaHuman::Points::MapRealTextureSizeToLocalWidgetSize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationUtils.h, строка 80 · prototype

```
UE_API FVector2D UE::MetaHuman::Points::MapRealTextureSizeToLocalWidgetSize(const FVector2D & InBeginPoint,const FVector2D & InCurrentSize,const FVector2D & InTextureSize,const FBox2D & InUV,const FVector2D & InWidgetSize)
```

[Разбор связанной реализации](symbols-0485.md#sym-484153)

<a id="sym-484263"></a>

## UE::MetaHuman::Points::IsOutsideWidgetBounds

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanCalibrationUtils.h, строка 86 · prototype

```
UE_API bool UE::MetaHuman::Points::IsOutsideWidgetBounds(const FVector2D & ScaledPoint,const FVector2D & WidgetSize)
```

[Разбор связанной реализации](symbols-0485.md#sym-484154)

<a id="sym-484264"></a>

## FMetaHumanChessboardPointCounter::FMetaHumanChessboardPointCounter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanChessboardPointCounter.h, строка 23 · prototype

```
UE_API FMetaHumanChessboardPointCounter::FMetaHumanChessboardPointCounter(const FVector2D & InCoverageMapSize,const TPair<FString,FString> & InCameraNames,const TPair<FIntVector2,FIntVector2> & InImageSizes)
```

[Разбор связанной реализации](symbols-0485.md#sym-484155)

<a id="sym-484265"></a>

## FMetaHumanChessboardPointCounter::Invalidate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanChessboardPointCounter.h, строка 27 · prototype

```
UE_API void FMetaHumanChessboardPointCounter::Invalidate(TOptional<FVector2D> InCoverageMapSize=TOptional<FVector2D> ())
```

[Разбор связанной реализации](symbols-0485.md#sym-484156)

<a id="sym-484266"></a>

## FMetaHumanChessboardPointCounter::Invalidate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanChessboardPointCounter.h, строка 28 · prototype

```
UE_API void FMetaHumanChessboardPointCounter::Invalidate(const FFramePerCameraPointsArray & InFrameArray,TOptional<FVector2D> InCoverageMapSize=TOptional<FVector2D> ())
```

[Разбор связанной реализации](symbols-0485.md#sym-484157)

<a id="sym-484267"></a>

## FMetaHumanChessboardPointCounter::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanChessboardPointCounter.h, строка 30 · prototype

```
UE_API void FMetaHumanChessboardPointCounter::Update(const FString & InCameraName,const FPoints & InFramePoints)
```

[Разбор связанной реализации](symbols-0485.md#sym-484158)

<a id="sym-484268"></a>

## FMetaHumanChessboardPointCounter::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanChessboardPointCounter.h, строка 31 · prototype

```
UE_API void FMetaHumanChessboardPointCounter::Update(const FString & InCameraName,const FFramePointsMap & InFramePointsMap)
```

[Разбор связанной реализации](symbols-0485.md#sym-484159)

<a id="sym-484269"></a>

## FMetaHumanChessboardPointCounter::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanChessboardPointCounter.h, строка 32 · prototype

```
UE_API void FMetaHumanChessboardPointCounter::Update(const FFramePerCameraPoints & InFramePerCameraPoints)
```

[Разбор связанной реализации](symbols-0485.md#sym-484160)

<a id="sym-484270"></a>

## FMetaHumanChessboardPointCounter::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanChessboardPointCounter.h, строка 33 · prototype

```
UE_API void FMetaHumanChessboardPointCounter::Update(const FFramePerCameraPointsArray & InFramePerCameraArray)
```

[Разбор связанной реализации](symbols-0485.md#sym-484161)

<a id="sym-484271"></a>

## FMetaHumanChessboardPointCounter::Update

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanChessboardPointCounter.h, строка 34 · prototype

```
UE_API void FMetaHumanChessboardPointCounter::Update(const FFramePerCameraPointsMap & InFramePerCameraMap)
```

[Разбор связанной реализации](symbols-0485.md#sym-484162)

<a id="sym-484272"></a>

## FMetaHumanChessboardPointCounter::GetBlockIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanChessboardPointCounter.h, строка 36 · prototype

```
UE_API TArray<int32> FMetaHumanChessboardPointCounter::GetBlockIndices(const FString & InCameraName)
```

[Разбор связанной реализации](symbols-0485.md#sym-484163)

<a id="sym-484273"></a>

## FMetaHumanChessboardPointCounter::GetOccupiedBlockIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanChessboardPointCounter.h, строка 37 · prototype

```
UE_API TArray<int32> FMetaHumanChessboardPointCounter::GetOccupiedBlockIndices(const FString & InCameraName,int32 InOccupancyThreshold=0)
```

[Разбор связанной реализации](symbols-0485.md#sym-484164)

<a id="sym-484274"></a>

## FMetaHumanChessboardPointCounter::GetOccupiedBlockIndicesAndCount

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanChessboardPointCounter.h, строка 38 · prototype

```
UE_API TMap<int32,int32> FMetaHumanChessboardPointCounter::GetOccupiedBlockIndicesAndCount(const FString & InCameraName,int32 InOccupancyThreshold=0)
```

[Разбор связанной реализации](symbols-0485.md#sym-484165)

<a id="sym-484275"></a>

## FMetaHumanChessboardPointCounter::GetCountForBlock

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanChessboardPointCounter.h, строка 40 · prototype

```
UE_API TOptional<int32> FMetaHumanChessboardPointCounter::GetCountForBlock(const FString & InCameraName,int32 InBlockIndex) const
```

[Разбор связанной реализации](symbols-0485.md#sym-484166)

<a id="sym-484276"></a>

## FMetaHumanChessboardPointCounter::GetBlockSize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanChessboardPointCounter.h, строка 41 · prototype

```
UE_API FVector2D FMetaHumanChessboardPointCounter::GetBlockSize() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484167)

<a id="sym-484277"></a>

## FMetaHumanChessboardPointCounter::GetBlock

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanChessboardPointCounter.h, строка 42 · prototype

```
UE_API FBox2D FMetaHumanChessboardPointCounter::GetBlock(const FString & InCameraName,int32 InBlockIndex)
```

[Разбор связанной реализации](symbols-0485.md#sym-484168)

<a id="sym-484278"></a>

## FMetaHumanChessboardPointCounter::InvalidateForCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Utils/MetaHumanChessboardPointCounter.h, строка 46 · prototype

```
void FMetaHumanChessboardPointCounter::InvalidateForCamera(const FString & InCamera,const FIntVector2 & InImageSize)
```

[Разбор связанной реализации](symbols-0485.md#sym-484169)

<a id="sym-484279"></a>

## SMetaHumanCalibrationObjectWidget::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanCalibrationObjectWidget.h, строка 18 · prototype

```
SMetaHumanCalibrationObjectWidget::DECLARE_DELEGATE_OneParam(FOnObjectChanged,const FPropertyChangedEvent &)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnObjectChanged,const FPropertyChangedEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-484280"></a>

## SMetaHumanCalibrationObjectWidget::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanCalibrationObjectWidget.h, строка 20 · function

```
SMetaHumanCalibrationObjectWidget::SLATE_BEGIN_ARGS(SMetaHumanCalibrationObjectWidget)
```

AST · строки 20–24

```
21 Инициализирует — : _Object(nullptr) , _OnObjectChanged(nullptr)
23 Пустое тело функции.
```

<a id="sym-484281"></a>

## SMetaHumanCalibrationObjectWidget::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanCalibrationObjectWidget.h, строка 26 · function

```
SMetaHumanCalibrationObjectWidget::SLATE_ARGUMENT(TWeakObjectPtr<FObjectType>,Object)
```

Границы Ctags · строки 26–57

```
32 Вызывает check(InArgs._Object.Get())
33 Записывает в OnObjectChanged значение InArgs._OnObjectChanged
35 Объявляет — FDetailsViewArgs DetailsViewArgs;
36 Записывает в DetailsViewArgs.bLockable значение false
37 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
38 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::ENameAreaSettings::HideNameArea
39 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
40 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
42 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
44 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
46 Операция — ChildSlot [ SNew(SScrollBox) + SScrollBox::Slot() [ DetailsView->AsShared() ] ]
55 Вызывает DetailsView->SetObject(InArgs._Object.Get())
56 Вызывает DetailsView->OnFinishedChangingProperties().AddSP(this, &SMetaHumanCalibrationObjectWidget::OnDetailsPropertyChanged)
```

<a id="sym-484282"></a>

## SMetaHumanCalibrationObjectWidget::Reset

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanCalibrationObjectWidget.h, строка 59 · function

```
void SMetaHumanCalibrationObjectWidget::Reset(TWeakObjectPtr<FObjectType> InObject)
```

AST · строки 59–64

```
61 Вызывает DetailsView->SetObject(InObject.Get())
63 Вызывает DetailsView->ForceRefresh()
```

<a id="sym-484283"></a>

## SMetaHumanCalibrationObjectWidget::Refresh

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanCalibrationObjectWidget.h, строка 66 · function

```
void SMetaHumanCalibrationObjectWidget::Refresh()
```

Передаёт управление DetailsView->ForceRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает DetailsView->ForceRefresh()
```

<a id="sym-484284"></a>

## SMetaHumanCalibrationObjectWidget::OnDetailsPropertyChanged

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanCalibrationObjectWidget.h, строка 73 · function

```
void SMetaHumanCalibrationObjectWidget::OnDetailsPropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

Передаёт управление OnObjectChanged.ExecuteIfBound с аргументами InPropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает OnObjectChanged.ExecuteIfBound(InPropertyChangedEvent)
```

<a id="sym-484285"></a>

## IFrameStateProvider::~IFrameStateProvider

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 28 · prototype

```
IFrameStateProvider::~IFrameStateProvider()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-484286"></a>

## IFrameStateProvider::GetFrameStates

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 29 · prototype

```
const TMap<int32,EFrameState::Type> & IFrameStateProvider::GetFrameStates() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484287"></a>

## IFrameStateProvider::GetNumberOfFrames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 30 · prototype

```
int32 IFrameStateProvider::GetNumberOfFrames() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484288"></a>

## SMetaHumanImageViewerScrubber::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 37 · function

```
SMetaHumanImageViewerScrubber::SLATE_BEGIN_ARGS(SMetaHumanImageViewerScrubber)
```

AST · строки 37–44

```
38 Инициализирует — : _OnValueChanged() , _Style() , _NumberOfFrames(0) , _FrameRate(0.0) , _AllowVisualization(true)
43 Пустое тело функции.
```

<a id="sym-484289"></a>

## SMetaHumanImageViewerScrubber::SLATE_EVENT

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 46 · prototype

```
SMetaHumanImageViewerScrubber::SLATE_EVENT(FOnFloatValueChanged,OnValueChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-484290"></a>

## SMetaHumanImageViewerScrubber::SetFrameStates

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 56 · prototype

```
UE_API void SMetaHumanImageViewerScrubber::SetFrameStates(const TMap<int32,EFrameState::Type> & InFrameStates)
```

[Разбор связанной реализации](symbols-0485.md#sym-484176)

<a id="sym-484291"></a>

## SMetaHumanImageViewerScrubber::SetFrameState

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 57 · prototype

```
UE_API void SMetaHumanImageViewerScrubber::SetFrameState(int32 InFrameNumber,EFrameState::Type InFrameState)
```

[Разбор связанной реализации](symbols-0485.md#sym-484177)

<a id="sym-484292"></a>

## SMetaHumanImageViewerScrubber::RemoveFrameState

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 58 · prototype

```
UE_API void SMetaHumanImageViewerScrubber::RemoveFrameState(int32 InFrameNumber)
```

[Разбор связанной реализации](symbols-0485.md#sym-484178)

<a id="sym-484293"></a>

## SMetaHumanImageViewerScrubber::RemoveFrameStates

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 59 · prototype

```
UE_API void SMetaHumanImageViewerScrubber::RemoveFrameStates()
```

[Разбор связанной реализации](symbols-0485.md#sym-484179)

<a id="sym-484294"></a>

## SMetaHumanImageViewerScrubber::GetValue

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 62 · prototype

```
UE_API float SMetaHumanImageViewerScrubber::GetValue() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484180)

Комментарий исходника

```
SSlider API
```

<a id="sym-484295"></a>

## SMetaHumanImageViewerScrubber::SetValue

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 63 · prototype

```
UE_API void SMetaHumanImageViewerScrubber::SetValue(float InValue)
```

[Разбор связанной реализации](symbols-0485.md#sym-484181)

<a id="sym-484296"></a>

## SMetaHumanImageViewerScrubber::SetMinAndMaxValues

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 64 · prototype

```
UE_API void SMetaHumanImageViewerScrubber::SetMinAndMaxValues(float InMinValue,float InMaxValue)
```

[Разбор связанной реализации](symbols-0485.md#sym-484182)

<a id="sym-484297"></a>

## SMetaHumanImageViewerScrubber::GetNumberOfFrames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 66 · prototype

```
UE_API int32 SMetaHumanImageViewerScrubber::GetNumberOfFrames() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484183)

<a id="sym-484298"></a>

## SMetaHumanImageViewerScrubber::GetFrameStates

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 67 · prototype

```
UE_API const TMap<int32,EFrameState::Type> & SMetaHumanImageViewerScrubber::GetFrameStates() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484184)

<a id="sym-484299"></a>

## SMetaHumanImageViewerScrubber::OnMouseButtonDown

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 71 · prototype

```
UE_API FReply SMetaHumanImageViewerScrubber::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0485.md#sym-484185)

<a id="sym-484300"></a>

## SMetaHumanImageViewerScrubber::OnMouseButtonUp

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 72 · prototype

```
UE_API FReply SMetaHumanImageViewerScrubber::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0485.md#sym-484186)

<a id="sym-484301"></a>

## SMetaHumanImageViewerScrubber::OnMouseCaptureLost

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 73 · prototype

```
UE_API void SMetaHumanImageViewerScrubber::OnMouseCaptureLost(const FCaptureLostEvent & InCaptureLostEvent)
```

[Разбор связанной реализации](symbols-0485.md#sym-484187)

<a id="sym-484302"></a>

## SMetaHumanImageViewerScrubber::OnMouseMove

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 74 · prototype

```
UE_API FReply SMetaHumanImageViewerScrubber::OnMouseMove(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0485.md#sym-484188)

<a id="sym-484303"></a>

## SMetaHumanImageViewerScrubber::HandleTimerTextBlock

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 77 · prototype

```
FText SMetaHumanImageViewerScrubber::HandleTimerTextBlock() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484189)

<a id="sym-484304"></a>

## SMetaHumanImageViewerScrubber::HandleFrameTextBlock

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 78 · prototype

```
FText SMetaHumanImageViewerScrubber::HandleFrameTextBlock() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484190)

<a id="sym-484305"></a>

## SMetaHumanImageViewerScrubber::HandleFrameRateBlock

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanImageViewerScrubber.h, строка 79 · prototype

```
FText SMetaHumanImageViewerScrubber::HandleFrameRateBlock() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484191)

<a id="sym-484306"></a>

## SMetaHumanCalibrationSingleImageViewer::DECLARE_DELEGATE_FourParams

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanSingleImageViewer.h, строка 16 · prototype

```
SMetaHumanCalibrationSingleImageViewer::DECLARE_DELEGATE_FourParams(FOnAddOverlays,FBox2d,const FGeometry &,FSlateWindowElementList &,int32 &)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAddOverlays,FBox2d,const FGeometry &,FSlateWindowElementList &,int32 &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-484307"></a>

## SMetaHumanCalibrationSingleImageViewer::DECLARE_DELEGATE_ThreeParams

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanSingleImageViewer.h, строка 17 · prototype

```
SMetaHumanCalibrationSingleImageViewer::DECLARE_DELEGATE_ThreeParams(FOnImageClick,FVector2D,FBox2d,FVector2D)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnImageClick,FVector2D,FBox2d,FVector2D). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-484308"></a>

## SMetaHumanCalibrationSingleImageViewer::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanSingleImageViewer.h, строка 19 · function

```
SMetaHumanCalibrationSingleImageViewer::SLATE_BEGIN_ARGS(SMetaHumanCalibrationSingleImageViewer)
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-484309"></a>

## SMetaHumanCalibrationSingleImageViewer::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanSingleImageViewer.h, строка 23 · prototype

```
SMetaHumanCalibrationSingleImageViewer::SLATE_ARGUMENT(TArray<FString>,Images)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-484310"></a>

## SMetaHumanCalibrationSingleImageViewer::SetImages

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanSingleImageViewer.h, строка 30 · prototype

```
UE_API void SMetaHumanCalibrationSingleImageViewer::SetImages(TArray<FString> InImages)
```

[Разбор связанной реализации](symbols-0485.md#sym-484195)

<a id="sym-484311"></a>

## SMetaHumanCalibrationSingleImageViewer::ShowImage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanSingleImageViewer.h, строка 31 · prototype

```
UE_API void SMetaHumanCalibrationSingleImageViewer::ShowImage(int32 InImageIndex)
```

[Разбор связанной реализации](symbols-0485.md#sym-484196)

<a id="sym-484312"></a>

## SMetaHumanCalibrationSingleImageViewer::GetImageSize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanSingleImageViewer.h, строка 33 · prototype

```
UE_API FIntVector2 SMetaHumanCalibrationSingleImageViewer::GetImageSize() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484197)

<a id="sym-484313"></a>

## SMetaHumanCalibrationSingleImageViewer::GetImageNum

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanSingleImageViewer.h, строка 34 · prototype

```
UE_API int32 SMetaHumanCalibrationSingleImageViewer::GetImageNum() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484198)

<a id="sym-484314"></a>

## SMetaHumanCalibrationSingleImageViewer::GetImagePath

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanSingleImageViewer.h, строка 35 · prototype

```
UE_API FString SMetaHumanCalibrationSingleImageViewer::GetImagePath(int32 InImageIndex) const
```

[Разбор связанной реализации](symbols-0485.md#sym-484199)

<a id="sym-484315"></a>

## SMetaHumanCalibrationSingleImageViewer::GetImagePaths

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanSingleImageViewer.h, строка 36 · prototype

```
UE_API const TArray<FString> & SMetaHumanCalibrationSingleImageViewer::GetImagePaths() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484200)

<a id="sym-484316"></a>

## SMetaHumanCalibrationSingleImageViewer::DECLARE_DELEGATE_ThreeParams

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanSingleImageViewer.h, строка 38 · prototype

```
SMetaHumanCalibrationSingleImageViewer::DECLARE_DELEGATE_ThreeParams(FAreaSelectionEnded,FSlateRect,FBox2d,FVector2D)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FAreaSelectionEnded,FSlateRect,FBox2d,FVector2D). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-484317"></a>

## SMetaHumanCalibrationSingleImageViewer::StartSelecting

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanSingleImageViewer.h, строка 39 · prototype

```
UE_API void SMetaHumanCalibrationSingleImageViewer::StartSelecting(FAreaSelectionEnded InOnSelectionEnded)
```

[Разбор связанной реализации](symbols-0485.md#sym-484201)

<a id="sym-484318"></a>

## SMetaHumanCalibrationSingleImageViewer::IsSelecting

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanSingleImageViewer.h, строка 41 · prototype

```
UE_API bool SMetaHumanCalibrationSingleImageViewer::IsSelecting() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484202)

<a id="sym-484319"></a>

## SMetaHumanCalibrationSingleImageViewer::OnMouseButtonDown

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanSingleImageViewer.h, строка 45 · prototype

```
UE_API FReply SMetaHumanCalibrationSingleImageViewer::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0485.md#sym-484203)

<a id="sym-484320"></a>

## SMetaHumanCalibrationSingleImageViewer::OnMouseMove

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanSingleImageViewer.h, строка 46 · prototype

```
UE_API FReply SMetaHumanCalibrationSingleImageViewer::OnMouseMove(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0485.md#sym-484204)

<a id="sym-484321"></a>

## SMetaHumanCalibrationSingleImageViewer::OnMouseButtonUp

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanSingleImageViewer.h, строка 47 · prototype

```
UE_API FReply SMetaHumanCalibrationSingleImageViewer::OnMouseButtonUp(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0485.md#sym-484205)

<a id="sym-484322"></a>

## SMetaHumanCalibrationSingleImageViewer::OnPaint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationCore/Public/Widgets/SMetaHumanSingleImageViewer.h, строка 50 · prototype

```
UE_API int32 SMetaHumanCalibrationSingleImageViewer::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0485.md#sym-484206)

Комментарий исходника

```
Paint callback
```

<a id="sym-484323"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationAutoFrameSelector.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMetaHumanCalibrationAutoFrameSelector,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-484324"></a>

## UMetaHumanCalibrationAutoFrameSelector::Run

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationAutoFrameSelector.cpp, строка 25 · function

```
TArray<int32> UMetaHumanCalibrationAutoFrameSelector::Run(const UFootageCaptureData * InCaptureData,const UMetaHumanCalibrationGeneratorConfig * InConfig,const UMetaHumanCalibrationGeneratorOptions * InOptions)
```

AST с фрагментами · строки 25–278

```
29 Объявляет — using namespace UE::MetaHuman::Image;
31 Если (!IsValid(InCaptureData))
33   Вызывает UE_LOGF(LogMetaHumanCalibrationAutoFrameSelector, Error, "Invalid Capture Data asset provided")
34   Возвращает TArray<int32>()
37 Если (!IsValid(InConfig))
39   Вызывает UE_LOGF(LogMetaHumanCalibrationAutoFrameSelector, Error, "Invalid Config object provided")
40   Возвращает TArray<int32>()
43 Объявляет — TValueOrError<void, FString> ConfigValid = InConfig->CheckConfigValidity();
44 Если (ConfigValid.HasError())
46   Вызывает UE_LOGF(LogMetaHumanCalibrationAutoFrameSelector, Error, "Config doesn't pass validity check: %ls", *ConfigValid.GetError())
47   Возвращает TArray<int32>()
50 Если (!IsValid(InOptions))
52   Вызывает UE_LOGF(LogMetaHumanCalibrationAutoFrameSelector, Error, "Invalid Options object provided")
53   Возвращает TArray<int32>()
56 Если (InCaptureData->ImageSequences.Num() < 2)
58   Вызывает UE_LOGF(LogMetaHumanCalibrationAutoFrameSelector, Error, "Stereo calibration process expects 2 cameras, but found %d", InCaptureData->ImageSequences.Num())
59   Возвращает TArray<int32>()
62 Объявляет — FMetaHumanCalibrationPatternDetector::FPatternInfo PatternInfo = { .Width = InConfig->BoardPatternWidth - 1, .Height = InConfig->BoardPatternHeight - 1, .SquareSize = InConfig->BoardSquareSize };
68 Объявляет — TArray<FMetaHumanCalibrationPatternDetector::FCameraInfo> Cameras;
69 Перебор — for (const UImgMediaSource* ImageSource : InCaptureData->ImageSequences)
71   Если (!IsValid(ImageSource))
73     Вызывает UE_LOGF(LogMetaHumanCalibrationAutoFrameSelector, Error, "Invalid Image Media Source asset provided")
74     Возвращает TArray<int32>()
77   Объявляет — FIntVector2 ImageDimensions;
78   Объявляет — int32 NumberOfImages = 0;
79   Вызывает FImageSequenceUtils::GetImageSequenceInfoFromAsset(ImageSource, ImageDimensions, NumberOfImages)
81   Объявляет — FMetaHumanCalibrationPatternDetector::FCameraInfo CameraInfo = { .Name = ImageSource->GetName(), .Dimensions = ImageDimensions };
87   Вызывает Cameras.Add(MoveTemp(CameraInfo))
90 Объявляет — const UMetaHumanCalibrationGeneratorSettings* Settings = GetDefault<UMetaHumanCalibrationGeneratorSettings>();
92 Объявляет — TUniquePtr<FMetaHumanCalibrationPatternDetector> PatternDetector = FMetaHumanCalibrationPatternDetector::CreateFromNew(PatternInfo, Cameras, Settings->ScaleFactor);
95 Операция — using FFrameCameraPaths = TPair<TArray<FString>, TArray<FString>>;
96 Объявляет — FFrameCameraPaths CameraPaths;
98 Объявляет — TOptional<FMetaHumanCalibrationFrameResolver> ResolverOpt = FMetaHumanCalibrationFrameResolver::CreateFromCaptureData(InCaptureData);
99 Если (!ResolverOpt.IsSet())
101   Вызывает UE_LOGF(LogMetaHumanCalibrationAutoFrameSelector, Error, "Frame Resolver is NOT valid.")
102   Возвращает TArray<int32>()
105 Объявляет — FMetaHumanCalibrationFrameResolver Resolver = MoveTemp(ResolverOpt.GetValue());
107 Если (!Resolver.HasFrames())
109   Вызывает UE_LOGF(LogMetaHumanCalibrationAutoFrameSelector, Error, "No matching frames found.")
110   Возвращает TArray<int32>()
113 Вызывает Resolver.GetFramePathsForCameraIndex(0, CameraPaths.Key)
114 Вызывает Resolver.GetFramePathsForCameraIndex(1, CameraPaths.Value)
116 Объявляет — TArray<int32> FilteredFrameIndices;
118 Объявляет — TPair<TArray<FString>, TArray<FString>> FilteredFramePaths = FilterFramePaths(CameraPaths, [&FilteredFrameIndices, SampleRate = Settings->AutomaticFrameSelectionSampleRate](int32 InFrame) { if (InFrame % SampleRate == 0) { FilteredFrameIndices.Add(InFrame); return true; } return false; });
130 Объявляет — TPair<FString, FString> CameraPair;
131 Записывает в CameraPair.Key значение Cameras[0].Name
132 Записывает в CameraPair.Value значение Cameras[1].Name
134 Объявляет — TPair<FIntVector2, FIntVector2> DimensionsPair;
135 Записывает в DimensionsPair.Key значение Cameras[0].Dimensions
136 Записывает в DimensionsPair.Value значение Cameras[1].Dimensions
138 Объявляет — FScopedSlowTask AutoFrameSelectionTask(FilteredFrameIndices.Num(), LOCTEXT("AutoFrameSelection_TaskMessage", "Running automatic frame selection process"));
139 Вызывает AutoFrameSelectionTask.MakeDialog(true)
141 Операция — using FDetectedFrame = FMetaHumanCalibrationPatternDetector::FDetectedFrame;
142 Операция — using FDetectedFrames = FMetaHumanCalibrationPatternDetector::FDetectedFrames;
143 Операция — using FFramePaths = FMetaHumanCalibrationPatternDetector::FFramePaths;
145 Объявляет — using namespace UE::CaptureManager;
148 Объявляет — TMonitor<TArray<int32>> ScopedFrameIndicesMonitor(MoveTemp(FilteredFrameIndices));
150 Объявляет — auto FailureFrameProviderLambda = [&CameraPaths, FilteredFramePaths, &ScopedFrameIndicesMonitor](const FFramePaths& InFailedPaths, int32 InTry) -> TOptional<FFramePaths> { int32 FirstCameraPathIndex = CameraPaths.Key.IndexOfByKey(InFailedPaths.Key); int32 SecondCameraPathIndex = CameraPaths.Value.IndexOfByKey(InFailedPaths.Value); check(FirstCameraPathIndex == SecondCameraPathIndex); int32 Index = FirstCameraPathIndex; if (Index == INDEX_NONE) { return {}; } const int32 PathIndex = Index + InTry; FString NewFirstCameraPath; FString NewSecondCameraPath; if (CameraPaths.Key.IsValidIndex(PathIndex) && CameraPaths.Value.IsValidIndex(PathIndex)) { NewFirstCameraPath = CameraPaths.Key[PathIndex]; NewSecondCameraPath = CameraPaths.Value[PathIndex]; } if (NewFirstCameraPath.IsEmpty() || NewSecondCameraPath.IsEmpty()) { return {}; } if (FilteredFramePaths.Key.Contains(NewFirstCameraPath) || FilteredFramePaths.Value.Contains(NewSecondCameraPath)) { return {}; } { TMonitor<TArray<int32>>::FHelper ScopeSelectedLock = ScopedFrameIndicesMonitor.Lock(); int32 IndexToFind = FirstCameraPathIndex + InTry - 1; int32 IndexOfChanged = ScopeSelectedLock->Find(IndexToFind); ScopeSelectedLock->operator[](IndexOfChanged) = PathIndex; } FFramePaths NewFrame = { MoveTemp(NewFirstCameraPath), MoveTemp(NewSecondCameraPath) }; return NewFrame; };
200 Объявляет — std::atomic_int Progress = 0;
201 Объявляет — auto ProgressReporter = [&Progress](double) { ++Progress; };
206 Объявляет — UE::CaptureManager::FStopRequester StopRequest;
207 Объявляет — static constexpr int32 NumberOfThreads = 8;
208 Вызывает PatternDetector->SetMaximumNumberOfThreads(NumberOfThreads)
209 Вызывает PatternDetector->SetOnProgressReporter(FMetaHumanCalibrationPatternDetector::FProgressReporter::CreateLambda(MoveTemp(ProgressReporter)))
210 Вызывает PatternDetector->SetStopToken(StopRequest.CreateToken())
212 Объявляет — TPromise<FDetectedFrames> Promise;
213 Объявляет — TFuture<FDetectedFrames> Future = Promise.GetFuture();
214 Объявляет — auto Task = [this, InOptions, CameraNames = CameraPair, FilteredFramePaths = MoveTemp(FilteredFramePaths), FailureFrameProviderLambda = MoveTemp(FailureFrameProviderLambda), PatternDetector = MoveTemp(PatternDetector), &Promise]() mutable { FDetectedFrames DetectedFramesFromPattern = PatternDetector->DetectPatterns(CameraNames, FilteredFramePaths, InOptions->SharpnessThreshold, FMetaHumanCalibrationPatternDetector::FOnFailureFrameProvider::CreateLambda(MoveTemp(FailureFrameProviderLambda))); Promise.SetValue(MoveTemp(DetectedFramesFromPattern)); };
231 Объявляет — using namespace UE::Tasks;
232 Вызывает Launch(UE_SOURCE_LOCATION, MoveTemp(Task), ETaskPriority::BackgroundNormal)
234 Цикл с условием — while (!Future.WaitFor(FTimespan::FromMilliseconds(50)))
236   Если (AutoFrameSelectionTask.ShouldCancel())
238     Вызывает StopRequest.RequestStop()
239     Выходит из ближайшего цикла или switch — break;
242   Объявляет — int32 CurrentProgress = Progress.exchange(0);
243   Вызывает AutoFrameSelectionTask.EnterProgressFrame(CurrentProgress)
246 Объявляет — FDetectedFrames DetectedFramesFromPattern = Future.Get();
249 Вызывает AutoFrameSelectionTask.EnterProgressFrame(Progress.load())
251 Если (StopRequest.IsStopRequested())
253   Возвращает TArray<int32>()
257 Записывает в FilteredFrameIndices значение ScopedFrameIndicesMonitor.Claim()
259 Объявляет — TMap<int32, FDetectedFrame> DetectedFrames;
260 Перебор — for (const auto& [Index, DetectedFrame] : DetectedFramesFromPattern)
262   Вызывает DetectedFrames.Add(FilteredFrameIndices[Index], DetectedFrame)
265 Объявляет — TPair<FBox2D, FBox2D> AreaOfInterestPair;
266 Записывает в AreaOfInterestPair.Key значение FBox2D(FVector2D::ZeroVector, FVector2D(DimensionsPair.Key))
267 Записывает в AreaOfInterestPair.Value значение FBox2D(FVector2D::ZeroVector, FVector2D(DimensionsPair.Value))
269 Если (InOptions->AreaOfInterestsForCameras.Num() > 2)
271   Записывает в AreaOfInterestPair.Key значение InOptions->AreaOfInterestsForCameras[0].GetBox2D()
272   Записывает в AreaOfInterestPair.Value значение InOptions->AreaOfInterestsForCameras[1].GetBox2D()
275 Объявляет — FMetaHumanCalibrationAutoFrameSelection FrameSelector(MoveTemp(CameraPair), MoveTemp(DimensionsPair), MoveTemp(AreaOfInterestPair));
277 Возвращает FrameSelector.RunSelection(PatternInfo, DetectedFrames)
```

<a id="sym-484325"></a>

## UMetaHumanCalibrationAutoFrameSelector::Run::__anondbfe375f0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationAutoFrameSelector.cpp, строка 120 · function

```
UMetaHumanCalibrationAutoFrameSelector::Run::__anondbfe375f0102(int32 InFrame)
```

Лямбда AST · строки 120–128

```
119 Захват лямбды — [&FilteredFrameIndices, SampleRate = Settings->AutomaticFrameSelectionSampleRate]
121 Если (InFrame % SampleRate == 0)
123   Вызывает FilteredFrameIndices.Add(InFrame)
124   Возвращает true
127 Возвращает false
```

<a id="sym-484326"></a>

## UMetaHumanCalibrationAutoFrameSelector::Run::__anondbfe375f0202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationAutoFrameSelector.cpp, строка 152 · function

```
TOptional<FFramePaths> UMetaHumanCalibrationAutoFrameSelector::Run::__anondbfe375f0202(const FFramePaths& InFailedPaths, int32 InTry)
```

Лямбда AST с фрагментами · строки 152–198

```
151 Захват лямбды — [&CameraPaths, FilteredFramePaths, &ScopedFrameIndicesMonitor]
153 Объявляет — int32 FirstCameraPathIndex = CameraPaths.Key.IndexOfByKey(InFailedPaths.Key);
154 Объявляет — int32 SecondCameraPathIndex = CameraPaths.Value.IndexOfByKey(InFailedPaths.Value);
156 Вызывает check(FirstCameraPathIndex == SecondCameraPathIndex)
158 Объявляет — int32 Index = FirstCameraPathIndex;
160 Если (Index == INDEX_NONE)
162   Возвращает {}
165 Объявляет — const int32 PathIndex = Index + InTry;
167 Объявляет — FString NewFirstCameraPath;
168 Объявляет — FString NewSecondCameraPath;
170 Если (CameraPaths.Key.IsValidIndex(PathIndex) && CameraPaths.Value.IsValidIndex(PathIndex))
172   Записывает в NewFirstCameraPath значение CameraPaths.Key[PathIndex]
173   Записывает в NewSecondCameraPath значение CameraPaths.Value[PathIndex]
176 Если (NewFirstCameraPath.IsEmpty() || NewSecondCameraPath.IsEmpty())
178   Возвращает {}
181 Если (FilteredFramePaths.Key.Contains(NewFirstCameraPath) || FilteredFramePaths.Value.Contains(NewSecondCameraPath))
184   Возвращает {}
188 Объявляет — TMonitor<TArray<int32>>::FHelper ScopeSelectedLock = ScopedFrameIndicesMonitor.Lock();
190 Объявляет — int32 IndexToFind = FirstCameraPathIndex + InTry - 1;
192 Объявляет — int32 IndexOfChanged = ScopeSelectedLock->Find(IndexToFind);
193 Записывает в ScopeSelectedLock->operator[](IndexOfChanged) значение PathIndex
196 Объявляет — FFramePaths NewFrame = { MoveTemp(NewFirstCameraPath), MoveTemp(NewSecondCameraPath) };
197 Возвращает NewFrame
```

<a id="sym-484327"></a>

## UMetaHumanCalibrationAutoFrameSelector::Run::__anondbfe375f0302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationAutoFrameSelector.cpp, строка 202 · function

```
UMetaHumanCalibrationAutoFrameSelector::Run::__anondbfe375f0302(double)
```

Лямбда AST · строки 202–204

```
201 Захват лямбды — [&Progress]
203 Операция — ++Progress
```

<a id="sym-484328"></a>

## UMetaHumanCalibrationAutoFrameSelector::Run::__anondbfe375f0402

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationAutoFrameSelector.cpp, строка 221 · function

```
UMetaHumanCalibrationAutoFrameSelector::Run::__anondbfe375f0402()
```

Лямбда AST · строки 221–229

```
214 Захват лямбды — [this, InOptions, CameraNames = CameraPair, FilteredFramePaths = MoveTemp(FilteredFramePaths), FailureFrameProviderLambda = MoveTemp(FailureFrameProviderLambda), PatternDetector = MoveTemp(PatternDetector), &Promise]
222 Объявляет — FDetectedFrames DetectedFramesFromPattern = PatternDetector->DetectPatterns(CameraNames, FilteredFramePaths, InOptions->SharpnessThreshold, FMetaHumanCalibrationPatternDetector::FOnFailureFrameProvider::CreateLambda(MoveTemp(FailureFrameProviderLambda)));
228 Вызывает Promise.SetValue(MoveTemp(DetectedFramesFromPattern))
```

<a id="sym-484329"></a>

## UMetaHumanCalibrationAutoFrameSelector::Run

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationAutoFrameSelector.h, строка 20 · prototype

```
TArray<int32> UMetaHumanCalibrationAutoFrameSelector::Run(const UFootageCaptureData * InCaptureData,const UMetaHumanCalibrationGeneratorConfig * InConfig,const UMetaHumanCalibrationGeneratorOptions * InOptions)
```

[Разбор связанной реализации](symbols-0485.md#sym-484324)

<a id="sym-484330"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibrary.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMetaHumanCalibrationBatch,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-484331"></a>

## UMetaHumanCalibrationBatchLibrary::ConstructDefaultOptionsForCaptureData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibrary.cpp, строка 20 · function

```
UMetaHumanCalibrationGeneratorOptions * UMetaHumanCalibrationBatchLibrary::ConstructDefaultOptionsForCaptureData(const UFootageCaptureData * InCaptureData)
```

AST · строки 20–71

```
23 Если (!InCaptureData)
25   Вызывает UE_LOGF(LogMetaHumanCalibrationBatch, Error, "ConstructDefaultOptionsForCaptureData: InCaptureData is null.")
26   Возвращает nullptr
29 Объявляет — UMetaHumanCalibrationGeneratorOptions* Options = NewObject<UMetaHumanCalibrationGeneratorOptions>();
31 Записывает в Options->AssetName значение FString::Printf(TEXT("CC_%s"), *InCaptureData->GetName())
35 Записывает в Options->PackagePath.Path значение FPackageName::GetLongPackagePath(InCaptureData->GetPackage()->GetName())
37 Записывает в Options->bAutoSaveAssets значение true
38 Записывает в Options->SharpnessThreshold значение 5.0f
41 Перебор — for (const UImgMediaSource* ImageSource : InCaptureData->ImageSequences)
43   Объявляет — FMetaHumanAreaOfInterest AOI;
45   Если (IsValid(ImageSource))
47     Объявляет — FIntVector2 Dimensions;
48     Объявляет — int32 NumImages = 0;
49     Если (FImageSequenceUtils::GetImageSequenceInfoFromAsset(ImageSource, Dimensions, NumImages))
51       Записывает в AOI.BottomRight значение FVector2D(Dimensions.X, Dimensions.Y)
53     Иначе
55       Вызывает UE_LOGF(LogMetaHumanCalibrationBatch, Warning, "ConstructDefaultOptionsForCaptureData: Failed to get image sequence info for '%ls' in '%ls' - AOI will default to zero bounds.", *ImageSource->GetName(), *InCaptureData->GetName())
60   Иначе
62     Вызывает UE_LOGF(LogMetaHumanCalibrationBatch, Warning, "ConstructDefaultOptionsForCaptureData: ImageSequence entry is null or invalid in '%ls' - AOI will default to zero bounds.", *InCaptureData->GetName())
67   Вызывает Options->AreaOfInterestsForCameras.Add(AOI)
70 Возвращает Options
```

<a id="sym-484332"></a>

## UMetaHumanCalibrationBatchLibrary::BatchGenerateCalibration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibrary.cpp, строка 73 · function

```
TArray<FMetaHumanCalibrationBatchResult> UMetaHumanCalibrationBatchLibrary::BatchGenerateCalibration(const TArray<UFootageCaptureData * > & InCaptureDataAssets,const UMetaHumanCalibrationGeneratorConfig * InBoardConfig)
```

AST · строки 73–104

```
77 Если (InCaptureDataAssets.IsEmpty())
79   Возвращает {}
83 Объявляет — TArray<UMetaHumanCalibrationGeneratorOptions*> OptionsPerAsset;
84 Вызывает OptionsPerAsset.Reserve(InCaptureDataAssets.Num())
86 Перебор — for (UFootageCaptureData* CaptureData : InCaptureDataAssets)
88   Вызывает OptionsPerAsset.Add(ConstructDefaultOptionsForCaptureData(CaptureData))
91 Объявляет — TArray<FMetaHumanCalibrationBatchResult> Results = BatchGenerateCalibrationWithOptions(InCaptureDataAssets, InBoardConfig, OptionsPerAsset);
95 Перебор — for (UMetaHumanCalibrationGeneratorOptions* Opts : OptionsPerAsset)
97   Если (Opts)
99     Вызывает Opts->MarkAsGarbage()
103 Возвращает Results
```

<a id="sym-484333"></a>

## UMetaHumanCalibrationBatchLibrary::BatchGenerateCalibrationWithOptions

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibrary.cpp, строка 106 · function

```
TArray<FMetaHumanCalibrationBatchResult> UMetaHumanCalibrationBatchLibrary::BatchGenerateCalibrationWithOptions(const TArray<UFootageCaptureData * > & InCaptureDataAssets,const UMetaHumanCalibrationGeneratorConfig * InBoardConfig,const TArray<UMetaHumanCalibrationGeneratorOptions * > & InOptionsPerAsset)
```

AST с фрагментами · строки 106–259

```
111 Объявляет — TArray<FMetaHumanCalibrationBatchResult> Results;
113 Если (InCaptureDataAssets.IsEmpty())
115   Возвращает Results
118 Если (!InBoardConfig)
120   Вызывает UE_LOGF(LogMetaHumanCalibrationBatch, Error, "BatchGenerateCalibrationWithOptions: InBoardConfig must not be null.")
121   Возвращает Results
124 Если (InCaptureDataAssets.Num() != InOptionsPerAsset.Num())
126   Вызывает UE_LOGF(LogMetaHumanCalibrationBatch, Error, "BatchGenerateCalibrationWithOptions: InCaptureDataAssets (%d) and InOptionsPerAsset (%d) must be the same length.", InCaptureDataAssets.Num(), InOptionsPerAsset.Num())
129   Возвращает Results
134 Объявляет — TValueOrError<void, FString> ConfigValid = InBoardConfig->CheckConfigValidity();
135 Если (ConfigValid.HasError())
137   Вызывает UE_LOGF(LogMetaHumanCalibrationBatch, Error, "BatchGenerateCalibrationWithOptions: Board config is invalid: %ls", *ConfigValid.GetError())
140   Возвращает Results
144 Объявляет — const int32 NumAssets = InCaptureDataAssets.Num();
145 Вызывает Results.Reserve(NumAssets)
147 Объявляет — FScopedSlowTask BatchProgress( static_cast<float>(NumAssets), LOCTEXT("BatchCalibProgressTitle", "Generating Calibrations..."));
150 Вызывает BatchProgress.MakeDialog(true)
153 Цикл — for (int32 Index = 0; Index < NumAssets; ++Index)
155   Если (BatchProgress.ShouldCancel() || IsEngineExitRequested())
157     Вызывает UE_LOGF(LogMetaHumanCalibrationBatch, Warning, "BatchGenerateCalibrationWithOptions: Cancelled by user after %d/%d assets.", Index, NumAssets)
160     Цикл — for (int32 Remaining = Index; Remaining < NumAssets; ++Remaining)
162       Объявляет — FMetaHumanCalibrationBatchResult& Cancelled = Results.AddDefaulted_GetRef();
163       Записывает в Cancelled.CaptureData значение InCaptureDataAssets[Remaining]
164       Записывает в Cancelled.ErrorMessage значение TEXT("Batch cancelled by user.")
166     Выходит из ближайшего цикла или switch — break;
169   Объявляет — UFootageCaptureData* CaptureData = InCaptureDataAssets[Index];
170   Объявляет — const int32 AssetNumber = Index + 1;
171   Объявляет — FMetaHumanCalibrationBatchResult& Result = Results.AddDefaulted_GetRef();
172   Записывает в Result.CaptureData значение CaptureData
174   Если (!CaptureData)
176     Записывает в Result.ErrorMessage значение TEXT("CaptureData asset is null - skipped.")
177     Вызывает BatchProgress.EnterProgressFrame(1.f, FText::Format(LOCTEXT("BatchCalibSkipped", "Skipping null asset ({0}/{1})"), FText::AsNumber(AssetNumber), FText::AsNumber(NumAssets)))
180     Переходит к следующей итерации — continue;
183   Если (!InOptionsPerAsset[Index])
185     Записывает в Result.ErrorMessage значение TEXT("Options object is null - skipped.")
186     Вызывает BatchProgress.EnterProgressFrame(1.f, FText::Format(LOCTEXT("BatchCalibSkippedOptions", "Skipping null options ({0}/{1})"), FText::AsNumber(AssetNumber), FText::AsNumber(NumAssets)))
189     Переходит к следующей итерации — continue;
192   Вызывает BatchProgress.EnterProgressFrame(1.f, FText::Format(LOCTEXT("BatchCalibProcessing", "Processing {0} ({1}/{2})"), FText::FromString(CaptureData->GetName()), FText::AsNumber(AssetNumber), FText::AsNumber(NumAssets)))
198   Объявляет — UMetaHumanCalibrationGeneratorOptions* AssetOptions = InOptionsPerAsset[Index];
201   Если (AssetOptions->SelectedFrames.IsEmpty())
203     Объявляет — UMetaHumanCalibrationAutoFrameSelector* FrameSelector = NewObject<UMetaHumanCalibrationAutoFrameSelector>();
205     Операция — ON_SCOPE_EXIT { FrameSelector->MarkAsGarbage(); }
207     Объявляет — TArray<int32> SelectedFrames = FrameSelector->Run(CaptureData, InBoardConfig, AssetOptions);
209     Если (SelectedFrames.IsEmpty())
211       Записывает в Result.ErrorMessage значение TEXT("Auto frame selection returned no usable frames.")
212       Вызывает UE_LOGF(LogMetaHumanCalibrationBatch, Warning, "BatchGenerateCalibrationWithOptions: No frames selected for '%ls'.", *CaptureData->GetName())
215       Переходит к следующей итерации — continue;
218     Записывает в AssetOptions->SelectedFrames значение MoveTemp(SelectedFrames)
223   Объявляет — UMetaHumanCalibrationGenerator* Generator = NewObject<UMetaHumanCalibrationGenerator>();
224   Операция — ON_SCOPE_EXIT { Generator->MarkAsGarbage(); }
226   Если (!Generator->Init(InBoardConfig))
228     Записывает в Result.ErrorMessage значение Generator->GetLastError()
229     Вызывает UE_LOGF(LogMetaHumanCalibrationBatch, Warning, "BatchGenerateCalibrationWithOptions: Init failed for '%ls': %ls", *CaptureData->GetName(), *Result.ErrorMessage)
232     Переходит к следующей итерации — continue;
235   Объявляет — const bool bProcessOk = Generator->Process(CaptureData, AssetOptions);
236   Записывает в Result.bSuccess значение bProcessOk
237   Записывает в Result.RMSError значение Generator->GetLastRMSError()
239   Если (bProcessOk)
241     Если (!CaptureData->CameraCalibrations.IsEmpty())
243       Если (const UCameraCalibration* CreatedAsset = CaptureData->CameraCalibrations.Last())
245         Записывает в Result.CalibrationAssetPath значение CreatedAsset->GetPackage()->GetName()
249   Иначе
251     Записывает в Result.ErrorMessage значение Generator->GetLastError()
252     Вызывает UE_LOGF(LogMetaHumanCalibrationBatch, Warning, "BatchGenerateCalibrationWithOptions: Process failed for '%ls': %ls", *CaptureData->GetName(), *Result.ErrorMessage)
258 Возвращает Results
```

<a id="sym-484334"></a>

## UMetaHumanCalibrationBatchLibrary::ConstructDefaultOptionsForCaptureData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibrary.h, строка 73 · prototype

```
UMetaHumanCalibrationGeneratorOptions * UMetaHumanCalibrationBatchLibrary::ConstructDefaultOptionsForCaptureData(const UFootageCaptureData * CaptureData)
```

[Разбор связанной реализации](symbols-0485.md#sym-484331)

<a id="sym-484335"></a>

## UMetaHumanCalibrationBatchLibrary::BatchGenerateCalibration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibrary.h, строка 90 · prototype

```
TArray<FMetaHumanCalibrationBatchResult> UMetaHumanCalibrationBatchLibrary::BatchGenerateCalibration(const TArray<UFootageCaptureData * > & CaptureDataAssets,const UMetaHumanCalibrationGeneratorConfig * BoardConfig)
```

[Разбор связанной реализации](symbols-0485.md#sym-484332)

<a id="sym-484336"></a>

## UMetaHumanCalibrationBatchLibrary::BatchGenerateCalibrationWithOptions

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibrary.h, строка 109 · prototype

```
TArray<FMetaHumanCalibrationBatchResult> UMetaHumanCalibrationBatchLibrary::BatchGenerateCalibrationWithOptions(const TArray<UFootageCaptureData * > & CaptureDataAssets,const UMetaHumanCalibrationGeneratorConfig * BoardConfig,const TArray<UMetaHumanCalibrationGeneratorOptions * > & OptionsPerAsset)
```

[Разбор связанной реализации](symbols-0485.md#sym-484333)

<a id="sym-484337"></a>

## UE::MetaHuman::CalibrationBatch::Tests::MakeDefaultBoardConfig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 47 · function

```
UMetaHumanCalibrationGeneratorConfig * UE::MetaHuman::CalibrationBatch::Tests::MakeDefaultBoardConfig()
```

AST · строки 47–54

```
49 Объявляет — UMetaHumanCalibrationGeneratorConfig* Config = NewObject<UMetaHumanCalibrationGeneratorConfig>();
50 Записывает в Config->BoardPatternWidth значение 11
51 Записывает в Config->BoardPatternHeight значение 16
52 Записывает в Config->BoardSquareSize значение 0.75f
53 Возвращает Config
```

<a id="sym-484338"></a>

## UE::MetaHuman::CalibrationBatch::Tests::MakeDefaultOptions

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 56 · function

```
UMetaHumanCalibrationGeneratorOptions * UE::MetaHuman::CalibrationBatch::Tests::MakeDefaultOptions()
```

AST · строки 56–63

```
58 Объявляет — UMetaHumanCalibrationGeneratorOptions* Options = NewObject<UMetaHumanCalibrationGeneratorOptions>();
59 Записывает в Options->PackagePath.Path значение TEXT("/Game/Test/BatchLibTest")
60 Записывает в Options->AssetName значение TEXT("CC_Test")
61 Записывает в Options->bAutoSaveAssets значение false
62 Возвращает Options
```

<a id="sym-484339"></a>

## UE::MetaHuman::CalibrationBatch::Tests::MakeEmptyCaptureData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 65 · function

```
UFootageCaptureData * UE::MetaHuman::CalibrationBatch::Tests::MakeEmptyCaptureData()
```

AST · строки 65–68

```
67 Возвращает NewObject<UFootageCaptureData>()
```

<a id="sym-484340"></a>

## UE::MetaHuman::CalibrationBatch::Tests::WriteSyntheticPNG

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 71 · function

```
bool UE::MetaHuman::CalibrationBatch::Tests::WriteSyntheticPNG(const FString & FilePath,int32 Width,int32 Height)
```

AST · строки 71–89

```
73 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(TEXT("ImageWrapper"));
77 Объявляет — FImage Image;
78 Вызывает Image.Init(Width, Height, ERawImageFormat::G8, EGammaSpace::sRGB)
79 Вызывает FMemory::Memset(Image.RawData.GetData(), 128, Image.RawData.Num())
81 Объявляет — TArray64<uint8> CompressedPNG;
82 Если (!ImageWrapperModule.CompressImage(CompressedPNG, EImageFormat::PNG, Image))
84   Возвращает false
87 Возвращает FFileHelper::SaveArrayToFile( TArrayView64<const uint8>(CompressedPNG.GetData(), CompressedPNG.Num()), *FilePath)
```

<a id="sym-484341"></a>

## UE::MetaHuman::CalibrationBatch::Tests::MakeSyntheticImageSource

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 105 · function

```
UImgMediaSource * UE::MetaHuman::CalibrationBatch::Tests::MakeSyntheticImageSource(const FString & BaseDir,const FString & SubDirName,int32 Width,int32 Height,int32 NumFrames=3)
```

AST · строки 105–125

```
109 Объявляет — const FString SequenceDir = BaseDir / SubDirName;
110 Вызывает IFileManager::Get().MakeDirectory(*SequenceDir, true)
112 Цикл — for (int32 Index = 0; Index < NumFrames; ++Index)
114   Объявляет — const FString FileName = FString::Printf(TEXT("frame_%04d.png"), Index);
115   Если (!WriteSyntheticPNG(SequenceDir / FileName, Width, Height))
117     Возвращает nullptr
121 Объявляет — UImgMediaSource* Source = NewObject<UImgMediaSource>();
122 Вызывает Source->SetSequencePath(SequenceDir)
123 Записывает в Source->FrameRateOverride значение FFrameRate(30, 1)
124 Возвращает Source
```

<a id="sym-484342"></a>

## UE::MetaHuman::CalibrationBatch::Tests::FBatchSimple_EmptyInput::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 135 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FBatchSimple_EmptyInput,"MetaHuman.Calibration.Batch.Simple.EmptyInput",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::CalibrationBatch::Tests::FBatchSimple_EmptyInput::RunTest(const FString & Parameters)
```

AST · строки 135–143

```
137 Объявляет — TArray<FMetaHumanCalibrationBatchResult> Results = UMetaHumanCalibrationBatchLibrary::BatchGenerateCalibration( {}, MakeDefaultBoardConfig());
141 Вызывает TestEqual(TEXT("Empty input returns empty results"), Results.Num(), 0)
142 Возвращает true
```

<a id="sym-484343"></a>

## UE::MetaHuman::CalibrationBatch::Tests::FBatchSimple_NullConfig::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 149 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FBatchSimple_NullConfig,"MetaHuman.Calibration.Batch.Simple.NullConfig",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::CalibrationBatch::Tests::FBatchSimple_NullConfig::RunTest(const FString & Parameters)
```

AST · строки 149–161

```
151 Объявляет — TArray<UFootageCaptureData*> Assets = { MakeEmptyCaptureData() };
153 Вызывает AddExpectedError(TEXT("InBoardConfig must not be null"), EAutomationExpectedErrorFlags::Contains)
155 Объявляет — TArray<FMetaHumanCalibrationBatchResult> Results = UMetaHumanCalibrationBatchLibrary::BatchGenerateCalibration( Assets, nullptr);
159 Вызывает TestEqual(TEXT("Null config returns empty results"), Results.Num(), 0)
160 Возвращает true
```

<a id="sym-484344"></a>

## UE::MetaHuman::CalibrationBatch::Tests::FBatchWithOptions_EmptyInput::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 171 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FBatchWithOptions_EmptyInput,"MetaHuman.Calibration.Batch.WithOptions.EmptyInput",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::CalibrationBatch::Tests::FBatchWithOptions_EmptyInput::RunTest(const FString & Parameters)
```

AST · строки 171–179

```
173 Объявляет — TArray<FMetaHumanCalibrationBatchResult> Results = UMetaHumanCalibrationBatchLibrary::BatchGenerateCalibrationWithOptions( {}, MakeDefaultBoardConfig(), {});
177 Вызывает TestEqual(TEXT("Empty input returns empty results"), Results.Num(), 0)
178 Возвращает true
```

<a id="sym-484345"></a>

## UE::MetaHuman::CalibrationBatch::Tests::FBatchWithOptions_NullConfig::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 185 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FBatchWithOptions_NullConfig,"MetaHuman.Calibration.Batch.WithOptions.NullConfig",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::CalibrationBatch::Tests::FBatchWithOptions_NullConfig::RunTest(const FString & Parameters)
```

AST · строки 185–198

```
187 Объявляет — TArray<UFootageCaptureData*> Assets = { MakeEmptyCaptureData() };
188 Объявляет — TArray<UMetaHumanCalibrationGeneratorOptions*> Options = { MakeDefaultOptions() };
190 Вызывает AddExpectedError(TEXT("InBoardConfig must not be null"), EAutomationExpectedErrorFlags::Contains)
192 Объявляет — TArray<FMetaHumanCalibrationBatchResult> Results = UMetaHumanCalibrationBatchLibrary::BatchGenerateCalibrationWithOptions( Assets, nullptr, Options);
196 Вызывает TestEqual(TEXT("Null config returns empty results"), Results.Num(), 0)
197 Возвращает true
```

<a id="sym-484346"></a>

## UE::MetaHuman::CalibrationBatch::Tests::FBatchWithOptions_MismatchedArrayLengths::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 204 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FBatchWithOptions_MismatchedArrayLengths,"MetaHuman.Calibration.Batch.WithOptions.MismatchedArrayLengths",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::CalibrationBatch::Tests::FBatchWithOptions_MismatchedArrayLengths::RunTest(const FString & Parameters)
```

AST · строки 204–224

```
206 Объявляет — TArray<UFootageCaptureData*> Assets = { MakeEmptyCaptureData(), MakeEmptyCaptureData(), MakeEmptyCaptureData() };
211 Объявляет — TArray<UMetaHumanCalibrationGeneratorOptions*> Options = { MakeDefaultOptions(), MakeDefaultOptions() };
216 Вызывает AddExpectedError(TEXT("must be the same length"), EAutomationExpectedErrorFlags::Contains)
218 Объявляет — TArray<FMetaHumanCalibrationBatchResult> Results = UMetaHumanCalibrationBatchLibrary::BatchGenerateCalibrationWithOptions( Assets, MakeDefaultBoardConfig(), Options);
222 Вызывает TestEqual(TEXT("Mismatched arrays return empty results"), Results.Num(), 0)
223 Возвращает true
```

<a id="sym-484347"></a>

## UE::MetaHuman::CalibrationBatch::Tests::FBatchWithOptions_NullCaptureData::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 230 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FBatchWithOptions_NullCaptureData,"MetaHuman.Calibration.Batch.WithOptions.NullCaptureData",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::CalibrationBatch::Tests::FBatchWithOptions_NullCaptureData::RunTest(const FString & Parameters)
```

AST · строки 230–244

```
232 Объявляет — TArray<UFootageCaptureData*> Assets = { nullptr };
233 Объявляет — TArray<UMetaHumanCalibrationGeneratorOptions*> Options = { MakeDefaultOptions() };
235 Объявляет — TArray<FMetaHumanCalibrationBatchResult> Results = UMetaHumanCalibrationBatchLibrary::BatchGenerateCalibrationWithOptions( Assets, MakeDefaultBoardConfig(), Options);
239 Вызывает TestEqual(TEXT("Returns one result"), Results.Num(), 1)
240 Вызывает TestFalse(TEXT("Result is not success"), Results[0].bSuccess)
241 Вызывает TestTrue(TEXT("Error message mentions null"), Results[0].ErrorMessage.Contains(TEXT("null")))
243 Возвращает true
```

<a id="sym-484348"></a>

## UE::MetaHuman::CalibrationBatch::Tests::FBatchWithOptions_NullOptions::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 250 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FBatchWithOptions_NullOptions,"MetaHuman.Calibration.Batch.WithOptions.NullOptions",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::CalibrationBatch::Tests::FBatchWithOptions_NullOptions::RunTest(const FString & Parameters)
```

AST · строки 250–264

```
252 Объявляет — TArray<UFootageCaptureData*> Assets = { MakeEmptyCaptureData() };
253 Объявляет — TArray<UMetaHumanCalibrationGeneratorOptions*> Options = { nullptr };
255 Объявляет — TArray<FMetaHumanCalibrationBatchResult> Results = UMetaHumanCalibrationBatchLibrary::BatchGenerateCalibrationWithOptions( Assets, MakeDefaultBoardConfig(), Options);
259 Вызывает TestEqual(TEXT("Returns one result"), Results.Num(), 1)
260 Вызывает TestFalse(TEXT("Result is not success"), Results[0].bSuccess)
261 Вызывает TestTrue(TEXT("Error message mentions null"), Results[0].ErrorMessage.Contains(TEXT("null")))
263 Возвращает true
```

<a id="sym-484349"></a>

## UE::MetaHuman::CalibrationBatch::Tests::FBatchWithOptions_NullAmongValid::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 270 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FBatchWithOptions_NullAmongValid,"MetaHuman.Calibration.Batch.WithOptions.NullAmongValidAssets",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::CalibrationBatch::Tests::FBatchWithOptions_NullAmongValid::RunTest(const FString & Parameters)
```

AST · строки 270–310

```
274 Объявляет — TArray<UFootageCaptureData*> Assets = { MakeEmptyCaptureData(), nullptr, MakeEmptyCaptureData() };
279 Объявляет — TArray<UMetaHumanCalibrationGeneratorOptions*> Options = { MakeDefaultOptions(), MakeDefaultOptions(), MakeDefaultOptions() };
286 Вызывает AddExpectedError(TEXT("expects 2 cameras"), EAutomationExpectedErrorFlags::Contains, 2)
287 Вызывает AddExpectedError(TEXT("No frames selected"), EAutomationExpectedErrorFlags::Contains, 2)
289 Объявляет — TArray<FMetaHumanCalibrationBatchResult> Results = UMetaHumanCalibrationBatchLibrary::BatchGenerateCalibrationWithOptions( Assets, MakeDefaultBoardConfig(), Options);
293 Вызывает TestEqual(TEXT("Returns three results"), Results.Num(), 3)
296 Вызывает TestFalse(TEXT("Null entry is not success"), Results[1].bSuccess)
297 Вызывает TestTrue(TEXT("Null entry error mentions null"), Results[1].ErrorMessage.Contains(TEXT("null")))
302 Вызывает TestFalse(TEXT("First entry is not success (no image sequences)"), Results[0].bSuccess)
303 Вызывает TestFalse(TEXT("Third entry is not success (no image sequences)"), Results[2].bSuccess)
304 Вызывает TestFalse(TEXT("First entry error is not about null"), Results[0].ErrorMessage.Contains(TEXT("null")))
306 Вызывает TestFalse(TEXT("Third entry error is not about null"), Results[2].ErrorMessage.Contains(TEXT("null")))
309 Возвращает true
```

<a id="sym-484350"></a>

## UE::MetaHuman::CalibrationBatch::Tests::FBatchWithOptions_InvalidBoardConfig::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 316 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FBatchWithOptions_InvalidBoardConfig,"MetaHuman.Calibration.Batch.WithOptions.InvalidBoardConfig",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::CalibrationBatch::Tests::FBatchWithOptions_InvalidBoardConfig::RunTest(const FString & Parameters)
```

AST · строки 316–333

```
318 Объявляет — UFootageCaptureData* CD = MakeEmptyCaptureData();
319 Объявляет — UMetaHumanCalibrationGeneratorOptions* Opts = MakeDefaultOptions();
322 Объявляет — UMetaHumanCalibrationGeneratorConfig* BadConfig = MakeDefaultBoardConfig();
323 Записывает в BadConfig->BoardPatternWidth значение 0
325 Вызывает AddExpectedError(TEXT("Board config is invalid"), EAutomationExpectedErrorFlags::Contains)
327 Объявляет — TArray<FMetaHumanCalibrationBatchResult> Results = UMetaHumanCalibrationBatchLibrary::BatchGenerateCalibrationWithOptions( { CD }, BadConfig, { Opts });
331 Вызывает TestEqual(TEXT("Invalid config returns empty results"), Results.Num(), 0)
332 Возвращает true
```

<a id="sym-484351"></a>

## UE::MetaHuman::CalibrationBatch::Tests::FConstructOptions_NullInput::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 343 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FConstructOptions_NullInput,"MetaHuman.Calibration.Batch.ConstructOptions.NullInput",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::CalibrationBatch::Tests::FConstructOptions_NullInput::RunTest(const FString & Parameters)
```

AST · строки 343–352

```
345 Вызывает AddExpectedError(TEXT("InCaptureData is null"), EAutomationExpectedErrorFlags::Contains)
347 Объявляет — UMetaHumanCalibrationGeneratorOptions* Result = UMetaHumanCalibrationBatchLibrary::ConstructDefaultOptionsForCaptureData(nullptr);
350 Вызывает TestNull(TEXT("Null input returns nullptr"), Result)
351 Возвращает true
```

<a id="sym-484352"></a>

## UE::MetaHuman::CalibrationBatch::Tests::FConstructOptions_AssetNameDerived::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 358 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FConstructOptions_AssetNameDerived,"MetaHuman.Calibration.Batch.ConstructOptions.AssetNameDerived",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::CalibrationBatch::Tests::FConstructOptions_AssetNameDerived::RunTest(const FString & Parameters)
```

AST · строки 358–371

```
360 Объявляет — UFootageCaptureData* CD = MakeEmptyCaptureData();
362 Объявляет — UMetaHumanCalibrationGeneratorOptions* Options = UMetaHumanCalibrationBatchLibrary::ConstructDefaultOptionsForCaptureData(CD);
365 Вызывает TestNotNull(TEXT("Options created"), Options)
366 Вызывает TestTrue(TEXT("AssetName starts with CC_ prefix"), Options->AssetName.StartsWith(TEXT("CC_")))
368 Вызывает TestTrue(TEXT("AssetName contains the CaptureData object name"), Options->AssetName.Contains(CD->GetName()))
370 Возвращает true
```

<a id="sym-484353"></a>

## UE::MetaHuman::CalibrationBatch::Tests::FConstructOptions_PackagePathDerived::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 377 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FConstructOptions_PackagePathDerived,"MetaHuman.Calibration.Batch.ConstructOptions.PackagePathDerived",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::CalibrationBatch::Tests::FConstructOptions_PackagePathDerived::RunTest(const FString & Parameters)
```

AST · строки 377–390

```
379 Объявляет — UFootageCaptureData* CD = MakeEmptyCaptureData();
381 Объявляет — UMetaHumanCalibrationGeneratorOptions* Options = UMetaHumanCalibrationBatchLibrary::ConstructDefaultOptionsForCaptureData(CD);
384 Вызывает TestNotNull(TEXT("Options created"), Options)
386 Объявляет — const FString ExpectedPath = FPackageName::GetLongPackagePath(CD->GetPackage()->GetName());
387 Вызывает TestEqual(TEXT("PackagePath matches CaptureData parent directory"), Options->PackagePath.Path, ExpectedPath)
389 Возвращает true
```

<a id="sym-484354"></a>

## UE::MetaHuman::CalibrationBatch::Tests::FConstructOptions_MultipleAssets::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 396 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FConstructOptions_MultipleAssets,"MetaHuman.Calibration.Batch.ConstructOptions.MultipleAssetsIndependent",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::CalibrationBatch::Tests::FConstructOptions_MultipleAssets::RunTest(const FString & Parameters)
```

AST · строки 396–421

```
398 Объявляет — UFootageCaptureData* CD_A = MakeEmptyCaptureData();
399 Объявляет — UFootageCaptureData* CD_B = MakeEmptyCaptureData();
401 Объявляет — UMetaHumanCalibrationGeneratorOptions* Opts_A = UMetaHumanCalibrationBatchLibrary::ConstructDefaultOptionsForCaptureData(CD_A);
403 Объявляет — UMetaHumanCalibrationGeneratorOptions* Opts_B = UMetaHumanCalibrationBatchLibrary::ConstructDefaultOptionsForCaptureData(CD_B);
406 Вызывает TestNotNull(TEXT("Options A created"), Opts_A)
407 Вызывает TestNotNull(TEXT("Options B created"), Opts_B)
410 Вызывает TestTrue(TEXT("A AssetName contains CD_A name"), Opts_A->AssetName.Contains(CD_A->GetName()))
411 Вызывает TestTrue(TEXT("B AssetName contains CD_B name"), Opts_B->AssetName.Contains(CD_B->GetName()))
414 Вызывает TestFalse(TEXT("AssetNames are different"), Opts_A->AssetName == Opts_B->AssetName)
418 Вызывает TestTrue(TEXT("Not aliased  - different UObject pointers"), Opts_A != Opts_B)
420 Возвращает true
```

<a id="sym-484355"></a>

## UE::MetaHuman::CalibrationBatch::Tests::FConstructOptions_AOI_MatchesImageDimensions::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 431 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FConstructOptions_AOI_MatchesImageDimensions,"MetaHuman.Calibration.Batch.ConstructOptions.AOI.MatchesImageDimensions",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::CalibrationBatch::Tests::FConstructOptions_AOI_MatchesImageDimensions::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 431–462

```
433 Объявляет — const FString TestDir = FPaths::AutomationTransientDir() / TEXT("MHCalibBatchTest_AOIDimensions");
434 Операция — ON_SCOPE_EXIT { IFileManager::Get().DeleteDirectory(*TestDir, false, true); }
436 Объявляет — UImgMediaSource* SourceA = MakeSyntheticImageSource(TestDir, TEXT("CameraA"), 1920, 1080);
437 Объявляет — UImgMediaSource* SourceB = MakeSyntheticImageSource(TestDir, TEXT("CameraB"), 1920, 1080);
438 Вызывает UTEST_NOT_NULL(TEXT("SourceA created"), SourceA)
439 Вызывает UTEST_NOT_NULL(TEXT("SourceB created"), SourceB)
441 Объявляет — UFootageCaptureData* CD = MakeEmptyCaptureData();
442 Вызывает CD->ImageSequences.Add(SourceA)
443 Вызывает CD->ImageSequences.Add(SourceB)
445 Объявляет — UMetaHumanCalibrationGeneratorOptions* Options = UMetaHumanCalibrationBatchLibrary::ConstructDefaultOptionsForCaptureData(CD);
448 Вызывает UTEST_NOT_NULL(TEXT("Options created"), Options)
449 Вызывает UTEST_EQUAL(TEXT("AOI count matches camera count"), Options->AreaOfInterestsForCameras.Num(), 2)
452 Цикл — for (int32 Index = 0; Index < 2; ++Index)
454   Объявляет — const FMetaHumanAreaOfInterest& AOI = Options->AreaOfInterestsForCameras[Index];
455   Вызывает TestEqual(FString::Printf(TEXT("Camera %d AOI TopLeft.X"), Index), AOI.TopLeft.X, 0.0)
456   Вызывает TestEqual(FString::Printf(TEXT("Camera %d AOI TopLeft.Y"), Index), AOI.TopLeft.Y, 0.0)
457   Вызывает TestEqual(FString::Printf(TEXT("Camera %d AOI BottomRight.X"), Index), AOI.BottomRight.X, 1920.0)
458   Вызывает TestEqual(FString::Printf(TEXT("Camera %d AOI BottomRight.Y"), Index), AOI.BottomRight.Y, 1080.0)
461 Возвращает true
```

<a id="sym-484356"></a>

## UE::MetaHuman::CalibrationBatch::Tests::FConstructOptions_AOI_DifferentResolutions::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 468 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FConstructOptions_AOI_DifferentResolutions,"MetaHuman.Calibration.Batch.ConstructOptions.AOI.DifferentResolutions",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::CalibrationBatch::Tests::FConstructOptions_AOI_DifferentResolutions::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 468–503

```
470 Объявляет — const FString TestDir = FPaths::AutomationTransientDir() / TEXT("MHCalibBatchTest_AOIDiffRes");
471 Операция — ON_SCOPE_EXIT { IFileManager::Get().DeleteDirectory(*TestDir, false, true); }
473 Объявляет — UImgMediaSource* SourceA = MakeSyntheticImageSource(TestDir, TEXT("CameraA"), 1920, 1080);
474 Объявляет — UImgMediaSource* SourceB = MakeSyntheticImageSource(TestDir, TEXT("CameraB"), 1280, 720);
475 Вызывает UTEST_NOT_NULL(TEXT("SourceA created"), SourceA)
476 Вызывает UTEST_NOT_NULL(TEXT("SourceB created"), SourceB)
478 Объявляет — UFootageCaptureData* CD = MakeEmptyCaptureData();
479 Вызывает CD->ImageSequences.Add(SourceA)
480 Вызывает CD->ImageSequences.Add(SourceB)
482 Объявляет — UMetaHumanCalibrationGeneratorOptions* Options = UMetaHumanCalibrationBatchLibrary::ConstructDefaultOptionsForCaptureData(CD);
485 Вызывает UTEST_NOT_NULL(TEXT("Options created"), Options)
486 Вызывает UTEST_EQUAL(TEXT("AOI count matches camera count"), Options->AreaOfInterestsForCameras.Num(), 2)
489 Вызывает TestEqual(TEXT("CamA AOI BottomRight.X"), Options->AreaOfInterestsForCameras[0].BottomRight.X, 1920.0)
490 Вызывает TestEqual(TEXT("CamA AOI BottomRight.Y"), Options->AreaOfInterestsForCameras[0].BottomRight.Y, 1080.0)
493 Вызывает TestEqual(TEXT("CamB AOI BottomRight.X"), Options->AreaOfInterestsForCameras[1].BottomRight.X, 1280.0)
494 Вызывает TestEqual(TEXT("CamB AOI BottomRight.Y"), Options->AreaOfInterestsForCameras[1].BottomRight.Y, 720.0)
497 Вызывает TestEqual(TEXT("CamA AOI TopLeft.X"), Options->AreaOfInterestsForCameras[0].TopLeft.X, 0.0)
498 Вызывает TestEqual(TEXT("CamA AOI TopLeft.Y"), Options->AreaOfInterestsForCameras[0].TopLeft.Y, 0.0)
499 Вызывает TestEqual(TEXT("CamB AOI TopLeft.X"), Options->AreaOfInterestsForCameras[1].TopLeft.X, 0.0)
500 Вызывает TestEqual(TEXT("CamB AOI TopLeft.Y"), Options->AreaOfInterestsForCameras[1].TopLeft.Y, 0.0)
502 Возвращает true
```

<a id="sym-484357"></a>

## UE::MetaHuman::CalibrationBatch::Tests::FConstructOptions_AOI_NullImageSequenceAmongValid::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 509 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FConstructOptions_AOI_NullImageSequenceAmongValid,"MetaHuman.Calibration.Batch.ConstructOptions.AOI.NullImageSequenceAmongValid",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::CalibrationBatch::Tests::FConstructOptions_AOI_NullImageSequenceAmongValid::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 509–548

```
511 Объявляет — const FString TestDir = FPaths::AutomationTransientDir() / TEXT("MHCalibBatchTest_AOINullAmong");
512 Операция — ON_SCOPE_EXIT { IFileManager::Get().DeleteDirectory(*TestDir, false, true); }
514 Объявляет — UImgMediaSource* SourceA = MakeSyntheticImageSource(TestDir, TEXT("CameraA"), 640, 480);
515 Объявляет — UImgMediaSource* SourceC = MakeSyntheticImageSource(TestDir, TEXT("CameraC"), 800, 600);
516 Вызывает UTEST_NOT_NULL(TEXT("SourceA created"), SourceA)
517 Вызывает UTEST_NOT_NULL(TEXT("SourceC created"), SourceC)
519 Объявляет — UFootageCaptureData* CD = MakeEmptyCaptureData();
520 Вызывает CD->ImageSequences.Add(SourceA)
521 Вызывает CD->ImageSequences.Add(nullptr)
522 Вызывает CD->ImageSequences.Add(SourceC)
525 Вызывает AddExpectedError(TEXT("ImageSequence entry is null or invalid"), EAutomationExpectedErrorFlags::Contains)
527 Объявляет — UMetaHumanCalibrationGeneratorOptions* Options = UMetaHumanCalibrationBatchLibrary::ConstructDefaultOptionsForCaptureData(CD);
530 Вызывает UTEST_NOT_NULL(TEXT("Options created"), Options)
531 Вызывает UTEST_EQUAL(TEXT("AOI count matches ImageSequences count"), Options->AreaOfInterestsForCameras.Num(), 3)
534 Вызывает TestEqual(TEXT("Cam0 AOI BottomRight.X"), Options->AreaOfInterestsForCameras[0].BottomRight.X, 640.0)
535 Вызывает TestEqual(TEXT("Cam0 AOI BottomRight.Y"), Options->AreaOfInterestsForCameras[0].BottomRight.Y, 480.0)
538 Вызывает TestEqual(TEXT("Null cam AOI TopLeft.X"), Options->AreaOfInterestsForCameras[1].TopLeft.X, 0.0)
539 Вызывает TestEqual(TEXT("Null cam AOI TopLeft.Y"), Options->AreaOfInterestsForCameras[1].TopLeft.Y, 0.0)
540 Вызывает TestEqual(TEXT("Null cam AOI BottomRight.X"), Options->AreaOfInterestsForCameras[1].BottomRight.X, 0.0)
541 Вызывает TestEqual(TEXT("Null cam AOI BottomRight.Y"), Options->AreaOfInterestsForCameras[1].BottomRight.Y, 0.0)
544 Вызывает TestEqual(TEXT("Cam2 AOI BottomRight.X"), Options->AreaOfInterestsForCameras[2].BottomRight.X, 800.0)
545 Вызывает TestEqual(TEXT("Cam2 AOI BottomRight.Y"), Options->AreaOfInterestsForCameras[2].BottomRight.Y, 600.0)
547 Возвращает true
```

<a id="sym-484358"></a>

## UE::MetaHuman::CalibrationBatch::Tests::FConstructOptions_AOI_EmptyImageSequenceDir::RunTest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationBatchLibraryTest.cpp, строка 554 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FConstructOptions_AOI_EmptyImageSequenceDir,"MetaHuman.Calibration.Batch.ConstructOptions.AOI.EmptyImageSequenceDir",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter)bool UE::MetaHuman::CalibrationBatch::Tests::FConstructOptions_AOI_EmptyImageSequenceDir::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 554–586

```
556 Объявляет — const FString TestDir = FPaths::AutomationTransientDir() / TEXT("MHCalibBatchTest_AOIEmptyDir");
557 Операция — ON_SCOPE_EXIT { IFileManager::Get().DeleteDirectory(*TestDir, false, true); }
560 Объявляет — const FString EmptyDir = TestDir / TEXT("EmptyCamera");
561 Вызывает IFileManager::Get().MakeDirectory(*EmptyDir, true)
563 Объявляет — UImgMediaSource* Source = NewObject<UImgMediaSource>();
564 Вызывает Source->SetSequencePath(EmptyDir)
565 Записывает в Source->FrameRateOverride значение FFrameRate(30, 1)
567 Объявляет — UFootageCaptureData* CD = MakeEmptyCaptureData();
568 Вызывает CD->ImageSequences.Add(Source)
571 Вызывает AddExpectedError(TEXT("Failed to get image sequence info"), EAutomationExpectedErrorFlags::Contains)
573 Объявляет — UMetaHumanCalibrationGeneratorOptions* Options = UMetaHumanCalibrationBatchLibrary::ConstructDefaultOptionsForCaptureData(CD);
576 Вызывает UTEST_NOT_NULL(TEXT("Options created"), Options)
577 Вызывает UTEST_EQUAL(TEXT("AOI count is 1"), Options->AreaOfInterestsForCameras.Num(), 1)
580 Вызывает TestEqual(TEXT("AOI TopLeft.X"), Options->AreaOfInterestsForCameras[0].TopLeft.X, 0.0)
581 Вызывает TestEqual(TEXT("AOI TopLeft.Y"), Options->AreaOfInterestsForCameras[0].TopLeft.Y, 0.0)
582 Вызывает TestEqual(TEXT("AOI BottomRight.X"), Options->AreaOfInterestsForCameras[0].BottomRight.X, 0.0)
583 Вызывает TestEqual(TEXT("AOI BottomRight.Y"), Options->AreaOfInterestsForCameras[0].BottomRight.Y, 0.0)
585 Возвращает true
```

<a id="sym-484359"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMetaHumanCalibrationGenerator,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-484360"></a>

## UE::MetaHuman::Private::CreateCameraCalibrationAsset

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.cpp, строка 37 · function

```
UCameraCalibration * UE::MetaHuman::Private::CreateCameraCalibrationAsset(const FString & InTargetPackagePath,const FString & InDesiredAssetName)
```

AST · строки 37–55

```
39 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
40 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>(TEXT("AssetTools")).Get();
42 Объявляет — FString AssetName = InDesiredAssetName;
43 Объявляет — FString ObjectPathToCheck = InTargetPackagePath / (AssetName + FString(TEXT(".")) + AssetName);
44 Объявляет — FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(ObjectPathToCheck));
46 Объявляет — int32 Counter = 1;
47 Цикл с условием — while (AssetData.IsValid())
49   Записывает в AssetName значение InDesiredAssetName + TEXT("_") + FString::FromInt(Counter++)
50   Записывает в ObjectPathToCheck значение InTargetPackagePath / (AssetName + FString(TEXT(".")) + AssetName)
51   Записывает в AssetData значение AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(ObjectPathToCheck))
54 Возвращает Cast<UCameraCalibration>(AssetTools.CreateAsset(AssetName, InTargetPackagePath, UCameraCalibration::StaticClass(), nullptr))
```

<a id="sym-484361"></a>

## UE::MetaHuman::Private::SaveCalibrationProcessCreatedAssets

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.cpp, строка 57 · function

```
void UE::MetaHuman::Private::SaveCalibrationProcessCreatedAssets(const FString & InAssetPath)
```

AST · строки 57–81

```
59 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>(TEXT("AssetTools")).Get();
60 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
62 Объявляет — TArray<FAssetData> AssetsData;
63 Вызывает AssetRegistry.GetAssetsByPath(FName{ *InAssetPath }, AssetsData, true, false)
65 Если (AssetsData.IsEmpty())
67   Завершает вызов без значения
70 Объявляет — TArray<UPackage*> Packages;
71 Перебор — for (const FAssetData& AssetData : AssetsData)
73   Объявляет — UPackage* Package = AssetData.GetAsset()->GetPackage();
74   Если (!Packages.Contains(Package))
76     Вызывает Packages.Add(Package)
80 Вызывает UEditorLoadingAndSavingUtils::SavePackages(Packages, true)
```

<a id="sym-484362"></a>

## UE::MetaHuman::Private::MatchImageSequenceWithCalibration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.cpp, строка 83 · function

```
TArray<FCameraCalibration> UE::MetaHuman::Private::MatchImageSequenceWithCalibration(const TArray<UImgMediaSource * > InImageSequences,const TArray<FCameraCalibration> & InCameraCalibrations)
```

AST · строки 83–106

```
86 Объявляет — TArray<FCameraCalibration> MatchedCameraCalibrations;
88 Перебор — for (UImgMediaSource* ImgMediaSource : InImageSequences)
90   Объявляет — FString CameraName = UE::MetaHuman::Image::GetCameraId(ImgMediaSource);
92   Объявляет — const FCameraCalibration* Match = InCameraCalibrations.FindByPredicate([CameraName](const FCameraCalibration& InCameraCalibration) { return CameraName == InCameraCalibration.CameraId; });
97   Вызывает check(Match)
99   Если (Match)
101     Вызывает MatchedCameraCalibrations.Add(*Match)
105 Возвращает MatchedCameraCalibrations
```

<a id="sym-484363"></a>

## UE::MetaHuman::Private::MatchImageSequenceWithCalibration::__anon486393c10102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.cpp, строка 93 · function

```
UE::MetaHuman::Private::MatchImageSequenceWithCalibration::__anon486393c10102(const FCameraCalibration& InCameraCalibration)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [CameraName]
94 Возвращает CameraName == InCameraCalibration.CameraId
```

<a id="sym-484364"></a>

## UE::MetaHuman::Private::AddMetadataInformation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.cpp, строка 108 · function

```
void UE::MetaHuman::Private::AddMetadataInformation(TStrongObjectPtr<const UMetaHumanCalibrationGenerator> InOwner,TStrongObjectPtr<const UMetaHumanCalibrationGeneratorOptions> InOptions,TStrongObjectPtr<const UFootageCaptureData> InCaptureData,TObjectPtr<UCameraCalibration> OutCameraCalibration)
```

AST · строки 108–127

```
113 Объявляет — UCameraCalibrationMetadata* Metadata = NewObject<UCameraCalibrationMetadata>();
115 Записывает в Metadata->ReprojectionRMSError значение InOwner->GetLastRMSError()
117 Вызывает check(!InCaptureData->ImageSequences.IsEmpty())
118 Вызывает check(InCaptureData->ImageSequences[0])
120 Объявляет — TObjectPtr<UImgMediaSource> ImageMediaSource = InCaptureData->ImageSequences[0];
122 Записывает в Metadata->GenerationTimecode значение ImageMediaSource->StartTimecode
123 Записывает в Metadata->GenerationFrameRate значение ImageMediaSource->FrameRateOverride
124 Записывает в Metadata->SelectedFrames значение InOptions->SelectedFrames
126 Вызывает UE::SetMetadataObject<UCameraCalibrationMetadata>(OutCameraCalibration, Metadata)
```

<a id="sym-484365"></a>

## UE::MetaHuman::Private::CreateCalibrationAsset_GameThread

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.cpp, строка 129 · function

```
void UE::MetaHuman::Private::CreateCalibrationAsset_GameThread(TStrongObjectPtr<const UMetaHumanCalibrationGenerator> InOwner,TStrongObjectPtr<const UMetaHumanCalibrationGeneratorOptions> InOptions,TArray<FCameraCalibration> InCameraCalibrations,TSharedPtr<FMetaHumanCalibrationNotificationManager> InNotificationManager,TStrongObjectPtr<UFootageCaptureData> OutCaptureData)
```

AST · строки 129–155

```
135 Объявляет — TArray<FCameraCalibration> MatchedCalibrations = MatchImageSequenceWithCalibration(OutCaptureData->ImageSequences, InCameraCalibrations);
138 Объявляет — TObjectPtr<UCameraCalibration> CalibrationAsset = UE::MetaHuman::Private::CreateCameraCalibrationAsset(InOptions->PackagePath.Path, InOptions->AssetName);
141 Вызывает CalibrationAsset->CameraCalibrations.Reset()
142 Вызывает CalibrationAsset->StereoPairs.Reset()
143 Вызывает CalibrationAsset->ConvertFromTrackerNodeCameraModels(MatchedCalibrations, false)
145 Вызывает OutCaptureData->CameraCalibrations.Add(MoveTemp(CalibrationAsset))
147 Вызывает OutCaptureData->MarkPackageDirty()
149 Вызывает AddMetadataInformation(InOwner, InOptions, OutCaptureData, CalibrationAsset)
151 Если (InOptions->bAutoSaveAssets)
153   Вызывает SaveCalibrationProcessCreatedAssets(InOptions->PackagePath.Path)
```

<a id="sym-484366"></a>

## UE::MetaHuman::Private::CreateCalibrationAssetOnGameThread

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.cpp, строка 157 · function

```
void UE::MetaHuman::Private::CreateCalibrationAssetOnGameThread(TStrongObjectPtr<const UMetaHumanCalibrationGenerator> InOwner,TStrongObjectPtr<const UMetaHumanCalibrationGeneratorOptions> InOptions,TArray<FCameraCalibration> InCameraCalibrations,TSharedPtr<FMetaHumanCalibrationNotificationManager> InNotificationManager,TStrongObjectPtr<UFootageCaptureData> OutCaptureData)
```

AST · строки 157–190

```
163 Если (IsInGameThread())
165   Вызывает CreateCalibrationAsset_GameThread( MoveTemp(InOwner), MoveTemp(InOptions), MoveTemp(InCameraCalibrations), MoveTemp(InNotificationManager), MoveTemp(OutCaptureData))
172 Иначе
175   Вызывает ExecuteOnGameThread(TEXT("CalibrationAssetCreation"), [Owner = MoveTemp(InOwner), Options = MoveTemp(InOptions), CaptureData = MoveTemp(OutCaptureData), CameraCalibrations = MoveTemp(InCameraCalibrations), NotificationManager = MoveTemp(InNotificationManager)]() mutable { CreateCalibrationAsset_GameThread( MoveTemp(Owner), MoveTemp(Options), MoveTemp(CameraCalibrations), MoveTemp(NotificationManager), MoveTemp(CaptureData)); })
```

<a id="sym-484367"></a>

## UE::MetaHuman::Private::CreateCalibrationAssetOnGameThread::__anon486393c10202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.cpp, строка 181 · function

```
UE::MetaHuman::Private::CreateCalibrationAssetOnGameThread::__anon486393c10202()
```

Лямбда AST · строки 181–188

```
176 Захват лямбды — [Owner = MoveTemp(InOwner), Options = MoveTemp(InOptions), CaptureData = MoveTemp(OutCaptureData), CameraCalibrations = MoveTemp(InCameraCalibrations), NotificationManager = MoveTemp(InNotificationManager)]
182 Вызывает CreateCalibrationAsset_GameThread( MoveTemp(Owner), MoveTemp(Options), MoveTemp(CameraCalibrations), MoveTemp(NotificationManager), MoveTemp(CaptureData))
```

<a id="sym-484368"></a>

## UMetaHumanCalibrationGenerator::UMetaHumanCalibrationGenerator

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.cpp, строка 194 · function

```
UMetaHumanCalibrationGenerator::UMetaHumanCalibrationGenerator()
```

AST · строки 194–197

```
195 Инициализирует — : StereoCalibrator(MakeShared<UE::Wrappers::FMetaHumanStereoCalibrator>())
196 Пустое тело функции.
```

<a id="sym-484369"></a>

## UMetaHumanCalibrationGenerator::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.cpp, строка 199 · function

```
bool UMetaHumanCalibrationGenerator::Init(const UMetaHumanCalibrationGeneratorConfig * InConfig)
```

AST · строки 199–213

```
201 Объявляет — TValueOrError<void, FString> ConfigValidity = InConfig->CheckConfigValidity();
203 Если (ConfigValidity.HasError())
205   Записывает в ErrorMessage значение FString::Printf(TEXT("Invalid config for stereo calibration process: %s"), *ConfigValidity.GetError())
207   Вызывает UE_LOGF(LogMetaHumanCalibrationGenerator, Error, "%ls", *ErrorMessage)
208   Возвращает false
211 Записывает в bInitialized значение StereoCalibrator->Init(InConfig->BoardPatternWidth - 1, InConfig->BoardPatternHeight - 1, InConfig->BoardSquareSize)
212 Возвращает bInitialized
```

<a id="sym-484370"></a>

## UMetaHumanCalibrationGenerator::ConfigureCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.cpp, строка 215 · function

```
bool UMetaHumanCalibrationGenerator::ConfigureCameras(const UFootageCaptureData * InCaptureData)
```

AST · строки 215–256

```
217 Записывает в bCamerasConfigured значение false
219 Если (InCaptureData->ImageSequences.Num() < 2)
221   Записывает в ErrorMessage значение FString::Printf(TEXT("Stereo calibration process expects 2 cameras, but found %d"), InCaptureData->ImageSequences.Num())
223   Вызывает UE_LOGF(LogMetaHumanCalibrationGenerator, Error, "%ls", *ErrorMessage)
224   Возвращает false
227 Объявляет — const UImgMediaSource* FirstCameraImageSource = InCaptureData->ImageSequences[0];
228 Объявляет — const UImgMediaSource* SecondCameraImageSource = InCaptureData->ImageSequences[1];
230 Если (!IsValid(FirstCameraImageSource) || !IsValid(SecondCameraImageSource))
232   Записывает в ErrorMessage значение TEXT("No valid cameras found")
234   Вызывает UE_LOGF(LogMetaHumanCalibrationGenerator, Error, "%ls", *ErrorMessage)
235   Возвращает false
238 Объявляет — FString FirstCameraName = UE::MetaHuman::Image::GetCameraId(FirstCameraImageSource);
239 Объявляет — FString SecondCameraName = UE::MetaHuman::Image::GetCameraId(SecondCameraImageSource);
241 Объявляет — FIntVector2 FirstCameraImageDimensions;
242 Объявляет — int32 NumberOfImages = 0;
243 Вызывает FImageSequenceUtils::GetImageSequenceInfoFromAsset(FirstCameraImageSource, FirstCameraImageDimensions, NumberOfImages)
245 Объявляет — FIntVector2 SecondCameraImageDimensions;
246 Вызывает FImageSequenceUtils::GetImageSequenceInfoFromAsset(SecondCameraImageSource, SecondCameraImageDimensions, NumberOfImages)
248 Вызывает UE_LOGF(LogMetaHumanCalibrationGenerator, Display, "Adding %ls camera with image size %dx%d", *FirstCameraName, FirstCameraImageDimensions.X, FirstCameraImageDimensions.Y)
249 Вызывает StereoCalibrator->AddCamera(FirstCameraName, FirstCameraImageDimensions.X, FirstCameraImageDimensions.Y)
251 Вызывает UE_LOGF(LogMetaHumanCalibrationGenerator, Display, "Adding %ls camera with image size %dx%d", *SecondCameraName, SecondCameraImageDimensions.X, SecondCameraImageDimensions.Y)
252 Вызывает StereoCalibrator->AddCamera(SecondCameraName, SecondCameraImageDimensions.X, SecondCameraImageDimensions.Y)
254 Записывает в bCamerasConfigured значение true
255 Возвращает bCamerasConfigured
```

<a id="sym-484371"></a>

## UMetaHumanCalibrationGenerator::Process

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.cpp, строка 258 · function

```
bool UMetaHumanCalibrationGenerator::Process(UFootageCaptureData * InCaptureData,const UMetaHumanCalibrationGeneratorOptions * InOptions)
```

AST с фрагментами · строки 258–444

```
260 Объявляет — using namespace UE::MetaHuman::Private;
261 Объявляет — using namespace UE::MetaHuman::Image;
262 Объявляет — using namespace UE::CaptureManager;
264 Если (!bInitialized)
267   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UMetaHumanCalibrationGeneratorConfig* Config = NewObject<UMetaHumanCalibrationGeneratorConfig>();
269   Записывает в Config->BoardPatternHeight значение InOptions->BoardPatternHeight_DEPRECATED + 1
270   Записывает в Config->BoardPatternWidth значение InOptions->BoardPatternWidth_DEPRECATED + 1
271   Записывает в Config->BoardSquareSize значение InOptions->BoardSquareSize_DEPRECATED
272   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Init(Config);
277 Объявляет — TValueOrError<void, FString> OptionsValidity = InOptions->CheckOptionsValidity();
278 Если (OptionsValidity.HasError())
280   Записывает в ErrorMessage значение FString::Printf(TEXT("Invalid options for stereo calibration process: %s"), *OptionsValidity.GetError())
282   Вызывает UE_LOGF(LogMetaHumanCalibrationGenerator, Error, "%ls", *ErrorMessage)
283   Возвращает false
286 Если (!bCamerasConfigured)
288   Объявляет — bool bConfigured = ConfigureCameras(InCaptureData);
289   Если (!bConfigured)
291     Возвращает false
295 Объявляет — TOptional<FMetaHumanCalibrationFrameResolver> ResolverOpt = FMetaHumanCalibrationFrameResolver::CreateFromCaptureData(InCaptureData);
296 Если (!ResolverOpt.IsSet())
298   Записывает в ErrorMessage значение TEXT("Frame Resolver is NOT valid.")
300   Вызывает UE_LOGF(LogMetaHumanCalibrationGenerator, Error, "%ls", *ErrorMessage)
301   Возвращает false
304 Объявляет — FMetaHumanCalibrationFrameResolver Resolver = MoveTemp(ResolverOpt.GetValue());
306 Если (!Resolver.HasFrames())
308   Записывает в ErrorMessage значение TEXT("No matching frames found.")
310   Вызывает UE_LOGF(LogMetaHumanCalibrationGenerator, Error, "%ls", *ErrorMessage)
311   Возвращает false
314 Объявляет — FString FirstCameraName = GetCameraId(InCaptureData->ImageSequences[0]);
315 Объявляет — FString SecondCameraName = GetCameraId(InCaptureData->ImageSequences[1]);
317 Операция — using FFrameCameraPaths = TPair<TArray<FString>, TArray<FString>>;
319 Объявляет — FFrameCameraPaths AllFramePaths;
320 Вызывает Resolver.GetFramePathsForCameraIndex(0, AllFramePaths.Key)
321 Вызывает Resolver.GetFramePathsForCameraIndex(1, AllFramePaths.Value)
323 Объявляет — TSharedPtr<FMetaHumanCalibrationNotificationManager> NotificationManager = MakeShared<FMetaHumanCalibrationNotificationManager>();
325 Вызывает NotificationManager->NotificationOnBegin(LOCTEXT("CalibrationDetectionInProgress", "MetaHumanCalibrationGenerator: Waiting for chessboard pattern detection..."))
327 Объявляет — FFrameCameraPaths SelectedFramePaths;
328 Если (!InOptions->SelectedFrames.IsEmpty())
330   Записывает в SelectedFramePaths значение FilterFramePaths(AllFramePaths, [&](int32 InFrameIndex) -> bool { return InOptions->SelectedFrames.Contains(InFrameIndex); })
335 Иначе
337   Записывает в SelectedFramePaths значение FilterFramePaths(AllFramePaths, [&](int32 InFrameIndex) -> bool { PRAGMA_DISABLE_DEPRECATION_WARNINGS bool bShouldIncludeFrame = (InFrameIndex % InOptions->SampleRate_DEPRECATED) == 0; PRAGMA_ENABLE_DEPRECATION_WARNINGS return bShouldIncludeFrame; })
347 Объявляет — TUniquePtr<FMetaHumanCalibrationPatternDetector> PatternDetector = FMetaHumanCalibrationPatternDetector::CreateFromExistingCalibrator(StereoCalibrator);
350 Объявляет — auto OnFailureLambda = [AllFramePaths = MoveTemp(AllFramePaths), &SelectedFramePaths](const FMetaHumanCalibrationPatternDetector::FFramePaths& InFailedPaths, int32 InTry) -> TOptional<FMetaHumanCalibrationPatternDetector::FFramePaths> { int32 FirstCameraPathIndex = AllFramePaths.Key.IndexOfByKey(InFailedPaths.Key); int32 SecondCameraPathIndex = AllFramePaths.Value.IndexOfByKey(InFailedPaths.Value); check(FirstCameraPathIndex == SecondCameraPathIndex); const int32 FrameIndex = FirstCameraPathIndex; if (FrameIndex == INDEX_NONE) { return {}; } const int32 NewFrameIndex = FrameIndex + InTry; FString NewFirstCameraPath; FString NewSecondCameraPath; if (AllFramePaths.Key.IsValidIndex(NewFrameIndex) && AllFramePaths.Value.IsValidIndex(NewFrameIndex)) { NewFirstCameraPath = AllFramePaths.Key[NewFrameIndex]; NewSecondCameraPath = AllFramePaths.Value[NewFrameIndex]; } if (NewFirstCameraPath.IsEmpty() || NewSecondCameraPath.IsEmpty()) { return {}; } if (SelectedFramePaths.Key.Contains(NewFirstCameraPath) || SelectedFramePaths.Value.Contains(NewSecondCameraPath)) { return {}; } FMetaHumanCalibrationPatternDetector::FFramePaths NewFrame = { MoveTemp(NewFirstCameraPath), MoveTemp(NewSecondCameraPath) }; return NewFrame; };
392 Объявляет — FMetaHumanCalibrationPatternDetector::FOnFailureFrameProvider OnFailureFrameProvider = FMetaHumanCalibrationPatternDetector::FOnFailureFrameProvider::CreateLambda(MoveTemp(OnFailureLambda));
395 Объявляет — FMetaHumanCalibrationPatternDetector::FDetectedFrames DetectedFrames = PatternDetector->DetectPatterns({ FirstCameraName, SecondCameraName }, SelectedFramePaths, InOptions->SharpnessThreshold, MoveTemp(OnFailureFrameProvider));
398 Записывает в PatternDetector значение nullptr
400 Объявляет — static constexpr int32 MinimumRequiredFrames = 3;
401 Объявляет — bool bDetectionSuccess = !DetectedFrames.IsEmpty() && (DetectedFrames.Num() >= MinimumRequiredFrames);
403 Вызывает NotificationManager->NotificationOnEnd(bDetectionSuccess)
405 Если (!bDetectionSuccess)
407   Записывает в ErrorMessage значение FString::Printf(TEXT("Not enough valid frames detected to run calibration (Minimum is %d)"), MinimumRequiredFrames)
409   Вызывает UE_LOGF(LogMetaHumanCalibrationGenerator, Error, "%ls", *ErrorMessage)
410   Возвращает false
413 Вызывает NotificationManager->NotificationOnBegin(LOCTEXT("CalibrationInProgress", "MetaHumanCalibrationGenerator: Waiting for calibration..."))
414 Объявляет — TArray<FCameraCalibration> CameraCalibrations;
415 Объявляет — double OutReprojectionError = 0.0f;
417 Объявляет — TArray<FMetaHumanCalibrationPatternDetector::FDetectedFrame> DetectedFramesArray;
418 Вызывает DetectedFrames.GenerateValueArray(DetectedFramesArray)
420 Объявляет — bool bResult = StereoCalibrator->Calibrate(DetectedFramesArray, CameraCalibrations, OutReprojectionError);
422 Объявляет — TOptional<FText> NewMessage = bResult ? FText::Format(LOCTEXT("CalibrationSuccess", "Calibrated Successfully {0}"), OutReprojectionError) : TOptional<FText>();
423 Вызывает NotificationManager->NotificationOnEnd(bResult, MoveTemp(NewMessage))
425 Если (!bResult)
427   Записывает в ErrorMessage значение TEXT("Failed to calibrate the footage")
429   Вызывает UE_LOGF(LogMetaHumanCalibrationGenerator, Error, "%ls", *ErrorMessage)
430   Возвращает false
433 Вызывает UE_LOGF(LogMetaHumanCalibrationGenerator, Display, "Successfully calibrated with reprojection error of %lf", OutReprojectionError)
435 Записывает в LastRMSError значение OutReprojectionError
437 Вызывает CreateCalibrationAssetOnGameThread(TStrongObjectPtr<const UMetaHumanCalibrationGenerator>(this), TStrongObjectPtr<const UMetaHumanCalibrationGeneratorOptions>(InOptions), MoveTemp(CameraCalibrations), MoveTemp(NotificationManager), TStrongObjectPtr<UFootageCaptureData>(InCaptureData))
443 Возвращает true
```

<a id="sym-484372"></a>

## UMetaHumanCalibrationGenerator::Process::__anon486393c10302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.cpp, строка 331 · function

```
bool UMetaHumanCalibrationGenerator::Process::__anon486393c10302(int32 InFrameIndex)
```

Лямбда AST · строки 331–333

```
330 Захват лямбды — [&]
332 Возвращает InOptions->SelectedFrames.Contains(InFrameIndex)
```

<a id="sym-484373"></a>

## UMetaHumanCalibrationGenerator::Process::__anon486393c10402

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.cpp, строка 338 · function

```
bool UMetaHumanCalibrationGenerator::Process::__anon486393c10402(int32 InFrameIndex)
```

Лямбда AST с фрагментами · строки 338–344

```
337 Захват лямбды — [&]
339 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bool bShouldIncludeFrame = (InFrameIndex % InOptions->SampleRate_DEPRECATED) == 0;
341 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return bShouldIncludeFrame;
```

<a id="sym-484374"></a>

## UMetaHumanCalibrationGenerator::Process::__anon486393c10502

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.cpp, строка 352 · function

```
TOptional<FMetaHumanCalibrationPatternDetector::FFramePaths> UMetaHumanCalibrationGenerator::Process::__anon486393c10502(const FMetaHumanCalibrationPatternDetector::FFramePaths& InFailedPaths, int32 InTry)
```

Лямбда AST · строки 352–390

```
350 Захват лямбды — [AllFramePaths = MoveTemp(AllFramePaths), &SelectedFramePaths]
353 Объявляет — int32 FirstCameraPathIndex = AllFramePaths.Key.IndexOfByKey(InFailedPaths.Key);
354 Объявляет — int32 SecondCameraPathIndex = AllFramePaths.Value.IndexOfByKey(InFailedPaths.Value);
356 Вызывает check(FirstCameraPathIndex == SecondCameraPathIndex)
358 Объявляет — const int32 FrameIndex = FirstCameraPathIndex;
360 Если (FrameIndex == INDEX_NONE)
362   Возвращает {}
365 Объявляет — const int32 NewFrameIndex = FrameIndex + InTry;
367 Объявляет — FString NewFirstCameraPath;
368 Объявляет — FString NewSecondCameraPath;
370 Если (AllFramePaths.Key.IsValidIndex(NewFrameIndex) && AllFramePaths.Value.IsValidIndex(NewFrameIndex))
373   Записывает в NewFirstCameraPath значение AllFramePaths.Key[NewFrameIndex]
374   Записывает в NewSecondCameraPath значение AllFramePaths.Value[NewFrameIndex]
377 Если (NewFirstCameraPath.IsEmpty() || NewSecondCameraPath.IsEmpty())
379   Возвращает {}
382 Если (SelectedFramePaths.Key.Contains(NewFirstCameraPath) || SelectedFramePaths.Value.Contains(NewSecondCameraPath))
385   Возвращает {}
388 Объявляет — FMetaHumanCalibrationPatternDetector::FFramePaths NewFrame = { MoveTemp(NewFirstCameraPath), MoveTemp(NewSecondCameraPath) };
389 Возвращает NewFrame
```

<a id="sym-484375"></a>

## UMetaHumanCalibrationGenerator::GetLastRMSError

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.cpp, строка 446 · function

```
double UMetaHumanCalibrationGenerator::GetLastRMSError() const
```

AST · строки 446–449

```
448 Возвращает LastRMSError
```

<a id="sym-484376"></a>

## UMetaHumanCalibrationGenerator::GetLastError

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.cpp, строка 451 · function

```
FString UMetaHumanCalibrationGenerator::GetLastError()
```

AST · строки 451–457

```
453 Объявляет — FString CurrentErrorMessage = ErrorMessage;
454 Вызывает ErrorMessage.Reset()
456 Возвращает CurrentErrorMessage
```

<a id="sym-484377"></a>

## UMetaHumanCalibrationGenerator::Reset

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.cpp, строка 459 · function

```
bool UMetaHumanCalibrationGenerator::Reset(const UMetaHumanCalibrationGeneratorConfig * InConfig,const UFootageCaptureData * InCaptureData)
```

AST · строки 459–473

```
461 Записывает в StereoCalibrator значение MakeShared<UE::Wrappers::FMetaHumanStereoCalibrator>()
463 Объявляет — bool bSuccess = Init(InConfig);
465 Если (!bSuccess)
467   Возвращает false
470 Записывает в bSuccess значение ConfigureCameras(InCaptureData)
472 Возвращает bSuccess
```

<a id="sym-484378"></a>

## UMetaHumanCalibrationGenerator::ExportCalibration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.cpp, строка 475 · function

```
bool UMetaHumanCalibrationGenerator::ExportCalibration(UCameraCalibration * InCameraCalibration,const FDirectoryPath & InPath)
```

AST · строки 475–512

```
477 Если (!InCameraCalibration)
479   Вызывает UE_LOGF(LogMetaHumanCalibrationGenerator, Error, "Invalid camera calibration provided")
480   Возвращает false
483 Если (InPath.Path.IsEmpty())
485   Вызывает UE_LOGF(LogMetaHumanCalibrationGenerator, Error, "Invalid path provided")
486   Возвращает false
489 Объявляет — TSharedRef<UE::Wrappers::FMetaHumanStereoCalibrator> StereoCalibrator = MakeShared<UE::Wrappers::FMetaHumanStereoCalibrator>();
492 Объявляет — TArray<FCameraCalibration> Calibrations;
493 Объявляет — TArray<TPair<FString, FString>> StereoReconstructionPairs;
494 Вызывает InCameraCalibration->ConvertToTrackerNodeCameraModels(Calibrations, StereoReconstructionPairs)
496 Объявляет — static constexpr FStringView CalibFileName = TEXT("calib.json");
497 Объявляет — const FString BaseDirectory = InPath.Path / InCameraCalibration->GetName();
499 Объявляет — IFileManager& FileManager = IFileManager::Get();
500 Если (!FileManager.DirectoryExists(*BaseDirectory))
502   Объявляет — bool bSuccess = FileManager.MakeDirectory(*BaseDirectory, true);
503   Если (!bSuccess)
505     Вызывает UE_LOGF(LogMetaHumanCalibrationGenerator, Error, "Failed to create a directory: %ls", *BaseDirectory)
506     Возвращает false
510 Объявляет — const FString FullFilePath = BaseDirectory / FString(CalibFileName);
511 Возвращает StereoCalibrator->ExportCalibrations(Calibrations, FullFilePath)
```

<a id="sym-484379"></a>

## UMetaHumanCalibrationGenerator::UMetaHumanCalibrationGenerator

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.h, строка 22 · prototype

```
UMetaHumanCalibrationGenerator::UMetaHumanCalibrationGenerator()
```

[Разбор связанной реализации](symbols-0485.md#sym-484368)

<a id="sym-484380"></a>

## UMetaHumanCalibrationGenerator::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.h, строка 25 · prototype

```
bool UMetaHumanCalibrationGenerator::Init(const UMetaHumanCalibrationGeneratorConfig * InConfig)
```

[Разбор связанной реализации](symbols-0485.md#sym-484369)

<a id="sym-484381"></a>

## UMetaHumanCalibrationGenerator::ConfigureCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.h, строка 28 · prototype

```
bool UMetaHumanCalibrationGenerator::ConfigureCameras(const UFootageCaptureData * InCaptureData)
```

[Разбор связанной реализации](symbols-0485.md#sym-484370)

<a id="sym-484382"></a>

## UMetaHumanCalibrationGenerator::Process

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.h, строка 31 · prototype

```
bool UMetaHumanCalibrationGenerator::Process(UFootageCaptureData * InCaptureData,const UMetaHumanCalibrationGeneratorOptions * InOptions)
```

[Разбор связанной реализации](symbols-0485.md#sym-484371)

<a id="sym-484383"></a>

## UMetaHumanCalibrationGenerator::GetLastRMSError

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.h, строка 34 · prototype

```
double UMetaHumanCalibrationGenerator::GetLastRMSError() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484375)

<a id="sym-484384"></a>

## UMetaHumanCalibrationGenerator::GetLastError

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.h, строка 37 · prototype

```
FString UMetaHumanCalibrationGenerator::GetLastError()
```

[Разбор связанной реализации](symbols-0485.md#sym-484376)

<a id="sym-484385"></a>

## UMetaHumanCalibrationGenerator::Reset

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.h, строка 39 · prototype

```
bool UMetaHumanCalibrationGenerator::Reset(const UMetaHumanCalibrationGeneratorConfig * InConfig,const UFootageCaptureData * InCaptureData)
```

[Разбор связанной реализации](symbols-0485.md#sym-484377)

<a id="sym-484386"></a>

## UMetaHumanCalibrationGenerator::ExportCalibration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGenerator.h, строка 42 · prototype

```
bool UMetaHumanCalibrationGenerator::ExportCalibration(UCameraCalibration * InCameraCalibration,const FDirectoryPath & InPath)
```

[Разбор связанной реализации](symbols-0485.md#sym-484378)

<a id="sym-484387"></a>

## UMetaHumanCalibrationGeneratorConfig::CheckConfigValidity

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGeneratorConfig.cpp, строка 5 · function

```
TValueOrError<void,FString> UMetaHumanCalibrationGeneratorConfig::CheckConfigValidity() const
```

AST · строки 5–23

```
7 Если (BoardPatternHeight <= 0)
9   Возвращает MakeError(TEXT("Chessboard pattern height is 0"))
12 Если (BoardPatternWidth <= 0)
14   Возвращает MakeError(TEXT("Chessboard pattern width is 0"))
17 Если (FMath::IsNearlyZero(BoardSquareSize) || BoardSquareSize < 0.0f)
19   Возвращает MakeError(TEXT("Chessboard square size is 0.0"))
22 Возвращает MakeValue()
```

<a id="sym-484388"></a>

## UMetaHumanCalibrationGeneratorConfig::CheckConfigValidity

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGeneratorConfig.h, строка 34 · prototype

```
TValueOrError<void,FString> UMetaHumanCalibrationGeneratorConfig::CheckConfigValidity() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484387)

<a id="sym-484389"></a>

## FMetaHumanCalibrationGeneratorModule::StartupModule

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGeneratorModule.cpp, строка 30 · function

```
void FMetaHumanCalibrationGeneratorModule::StartupModule()
```

AST · строки 30–81

```
32 Вызывает RegisterSettings()
34 Вызывает RegisterTabSpawner()
36 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UFootageCaptureData::StaticClass());
37 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
38 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([this](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { const TAttribute<FText> Label = LOCTEXT("GenerateCalibration", "Generate Calibration"); const TAttribute<FText> ToolTip = LOCTEXT("GenerateCalibration_Tooltip", "Generate calibration lens files for the stereo camera pair"); const FSlateIcon Icon(FMetaHumanCalibrationStyle::Get().GetStyleSetName(), "MetaHumanCalibration.Generator.Icon"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext); if (Context) { UFootageCaptureData* FootageCaptureData = Context->LoadFirstSelectedObject<UFootageCaptureData>(); if (IsValid(FootageCaptureData)) { if (FootageCaptureData->ImageSequences.Num() < 2) { FText Text = LOCTEXT("GenerateCalibration_InvalidInput", "Could not run Generate Calibration. At least 2 Image Sequences required in the Footage Capture Data asset."); FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, Text); } else if (!IsValid(FootageCaptureData->ImageSequences[0]) || !IsValid(FootageCaptureData->ImageSequences[1])) { FText Text = LOCTEXT("GenerateCalibration_NullImageSequences", "Could not run Generate Calibration. Image Sequences in the Footage Capture Data cannot be null."); FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, Text); } else { TSharedPtr<SDockTab> DockTab = FGlobalTabmanager::Get()->TryInvokeTab(TabName); if (DockTab) { DockTab->SetContent( SNew(SMetaHumanCalibrationGeneratorWindow, DockTab->GetParentWindow(), DockTab.ToSharedRef()) .CaptureData(FootageCaptureData)); } } } } }); InSection.AddMenuEntry("GenerateFootageCaptureDataCalibration", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-484390"></a>

## FMetaHumanCalibrationGeneratorModule::StartupModule::__anone44371070102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGeneratorModule.cpp, строка 39 · function

```
FMetaHumanCalibrationGeneratorModule::StartupModule::__anone44371070102(FToolMenuSection& InSection)
```

Лямбда AST · строки 39–80

```
38 Захват лямбды — [this]
40 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
42   Объявляет — const TAttribute<FText> Label = LOCTEXT("GenerateCalibration", "Generate Calibration");
43   Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("GenerateCalibration_Tooltip", "Generate calibration lens files for the stereo camera pair");
44   Объявляет — const FSlateIcon Icon(FMetaHumanCalibrationStyle::Get().GetStyleSetName(), "MetaHumanCalibration.Generator.Icon");
46   Объявляет — FToolUIAction UIAction;
47   Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateLambda([this](const FToolMenuContext& InContext) { const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext); if (Context) { UFootageCaptureData* FootageCaptureData = Context->LoadFirstSelectedObject<UFootageCaptureData>(); if (IsValid(FootageCaptureData)) { if (FootageCaptureData->ImageSequences.Num() < 2) { FText Text = LOCTEXT("GenerateCalibration_InvalidInput", "Could not run Generate Calibration. At least 2 Image Sequences required in the Footage Capture Data asset."); FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, Text); } else if (!IsValid(FootageCaptureData->ImageSequences[0]) || !IsValid(FootageCaptureData->ImageSequences[1])) { FText Text = LOCTEXT("GenerateCalibration_NullImageSequences", "Could not run Generate Calibration. Image Sequences in the Footage Capture Data cannot be null."); FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, Text); } else { TSharedPtr<SDockTab> DockTab = FGlobalTabmanager::Get()->TryInvokeTab(TabName); if (DockTab) { DockTab->SetContent( SNew(SMetaHumanCalibrationGeneratorWindow, DockTab->GetParentWindow(), DockTab.ToSharedRef()) .CaptureData(FootageCaptureData)); } } } } })
78   Вызывает InSection.AddMenuEntry("GenerateFootageCaptureDataCalibration", Label, ToolTip, Icon, UIAction)
```

<a id="sym-484391"></a>

## FMetaHumanCalibrationGeneratorModule::StartupModule::__anone44371070102::__anone44371070202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGeneratorModule.cpp, строка 48 · function

```
FMetaHumanCalibrationGeneratorModule::StartupModule::__anone44371070102::__anone44371070202(const FToolMenuContext& InContext)
```

Лямбда AST · строки 48–77

```
47 Захват лямбды — [this]
49 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
50 Если (Context)
52   Объявляет — UFootageCaptureData* FootageCaptureData = Context->LoadFirstSelectedObject<UFootageCaptureData>();
53   Если (IsValid(FootageCaptureData))
55     Если (FootageCaptureData->ImageSequences.Num() < 2)
57       Объявляет — FText Text = LOCTEXT("GenerateCalibration_InvalidInput", "Could not run Generate Calibration. At least 2 Image Sequences required in the Footage Capture Data asset.");
58       Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, Text)
60     Иначе
60       Если (!IsValid(FootageCaptureData->ImageSequences[0]) || !IsValid(FootageCaptureData->ImageSequences[1]))
62         Объявляет — FText Text = LOCTEXT("GenerateCalibration_NullImageSequences", "Could not run Generate Calibration. Image Sequences in the Footage Capture Data cannot be null.");
63         Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, Text)
65       Иначе
67         Объявляет — TSharedPtr<SDockTab> DockTab = FGlobalTabmanager::Get()->TryInvokeTab(TabName);
68         Если (DockTab)
70           Вызывает DockTab->SetContent( SNew(SMetaHumanCalibrationGeneratorWindow, DockTab->GetParentWindow(), DockTab.ToSharedRef()) .CaptureData(FootageCaptureData))
```

<a id="sym-484392"></a>

## FMetaHumanCalibrationGeneratorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGeneratorModule.cpp, строка 83 · function

```
void FMetaHumanCalibrationGeneratorModule::ShutdownModule()
```

AST · строки 83–86

```
85 Вызывает FGlobalTabmanager::Get()->UnregisterTabSpawner(TabName)
```

<a id="sym-484393"></a>

## FMetaHumanCalibrationGeneratorModule::RegisterTabSpawner

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGeneratorModule.cpp, строка 90 · function

```
void FMetaHumanCalibrationGeneratorModule::RegisterTabSpawner()
```

AST · строки 90–107

```
92 Объявляет — auto SpawnMainTab = [this](const FSpawnTabArgs& Args) -> TSharedRef<SDockTab> { const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("MainTabTitle", "Calibration Generator")) .TabRole(ETabRole::MajorTab) .OnTabClosed_Raw(this, &FMetaHumanCalibrationGeneratorModule::OnClose); return DockTab; };
102 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(TabName, FOnSpawnTab::CreateLambda(MoveTemp(SpawnMainTab))) .SetDisplayName(LOCTEXT("MainTabTitle", "Calibration Generator")) .SetTooltipText(LOCTEXT("CalibrationGeneratorToolTip", "Generate calibration from the calibration footage")) .SetAutoGenerateMenuEntry(false) .SetMenuType(ETabSpawnerMenuType::Hidden)
```

<a id="sym-484394"></a>

## FMetaHumanCalibrationGeneratorModule::RegisterTabSpawner::__anone44371070302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGeneratorModule.cpp, строка 93 · function

```
TSharedRef<SDockTab> FMetaHumanCalibrationGeneratorModule::RegisterTabSpawner::__anone44371070302(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 93–100

```
92 Захват лямбды — [this]
94 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("MainTabTitle", "Calibration Generator")) .TabRole(ETabRole::MajorTab) .OnTabClosed_Raw(this, &FMetaHumanCalibrationGeneratorModule::OnClose);
99 Возвращает DockTab
```

<a id="sym-484395"></a>

## FMetaHumanCalibrationGeneratorModule::RegisterSettings

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGeneratorModule.cpp, строка 109 · function

```
void FMetaHumanCalibrationGeneratorModule::RegisterSettings()
```

AST · строки 109–120

```
111 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
112 Если (SettingsModule != nullptr)
114   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "MetaHuman Calibration Generator", LOCTEXT("MHCalibrationGeneratorSettingsName", "MetaHuman Calibration Generator"), LOCTEXT("MHCalibrationGeneratorSettingsDescription", "Settings for MetaHuman Calibration Generator plugin"), GetMutableDefault<UMetaHumanCalibrationGeneratorSettings>())
```

<a id="sym-484396"></a>

## FMetaHumanCalibrationGeneratorModule::UnregisterSettings

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGeneratorModule.cpp, строка 122 · function

```
void FMetaHumanCalibrationGeneratorModule::UnregisterSettings()
```

AST · строки 122–130

```
124 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
126 Если (SettingsModule != nullptr)
128   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "MetaHuman Calibration Generator")
```

<a id="sym-484397"></a>

## FMetaHumanCalibrationGeneratorModule::OnClose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGeneratorModule.cpp, строка 132 · function

```
void FMetaHumanCalibrationGeneratorModule::OnClose(TSharedRef<SDockTab> InClosingTab)
```

AST · строки 132–141

```
134 Объявляет — TSharedPtr<SMetaHumanCalibrationGeneratorWindow> Window = StaticCastSharedPtr<SMetaHumanCalibrationGeneratorWindow>(InClosingTab->GetContent().ToSharedPtr());
137 Если (Window)
139   Вызывает Window->OnClose()
```

<a id="sym-484398"></a>

## UMetaHumanCalibrationGeneratorOptions::CheckOptionsValidity

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGeneratorOptions.cpp, строка 7 · function

```
TValueOrError<void,FString> UMetaHumanCalibrationGeneratorOptions::CheckOptionsValidity() const
```

AST · строки 7–15

```
9 Если (PackagePath.Path.IsEmpty())
11   Возвращает MakeError(TEXT("Package path is empty"))
14 Возвращает MakeValue()
```

<a id="sym-484399"></a>

## UMetaHumanCalibrationGeneratorOptions::SetSelectedFrames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGeneratorOptions.cpp, строка 17 · function

```
void UMetaHumanCalibrationGeneratorOptions::SetSelectedFrames(TArray<int32> InSelectedFrames)
```

AST · строки 17–20

```
19 Записывает в SelectedFrames значение MoveTemp(InSelectedFrames)
```

<a id="sym-484400"></a>

## UMetaHumanCalibrationGeneratorOptions::IsSelectedFramesEmpty

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGeneratorOptions.cpp, строка 22 · function

```
bool UMetaHumanCalibrationGeneratorOptions::IsSelectedFramesEmpty() const
```

Возвращает результат SelectedFrames.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает SelectedFrames.IsEmpty()
```

<a id="sym-484401"></a>

## UMetaHumanCalibrationGeneratorOptions::CheckOptionsValidity

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGeneratorOptions.h, строка 73 · prototype

```
TValueOrError<void,FString> UMetaHumanCalibrationGeneratorOptions::CheckOptionsValidity() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484398)

<a id="sym-484402"></a>

## UMetaHumanCalibrationGeneratorOptions::SetSelectedFrames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGeneratorOptions.h, строка 78 · prototype

```
void UMetaHumanCalibrationGeneratorOptions::SetSelectedFrames(TArray<int32> InSelectedFrames)
```

[Разбор связанной реализации](symbols-0485.md#sym-484399)

<a id="sym-484403"></a>

## UMetaHumanCalibrationGeneratorOptions::IsSelectedFramesEmpty

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationGeneratorOptions.h, строка 81 · prototype

```
bool UMetaHumanCalibrationGeneratorOptions::IsSelectedFramesEmpty() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484400)

<a id="sym-484404"></a>

## FMetaHumanCalibrationPatternDetector::CreateFromExistingCalibrator

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationPatternDetector.cpp, строка 14 · function

```
TUniquePtr<FMetaHumanCalibrationPatternDetector> FMetaHumanCalibrationPatternDetector::CreateFromExistingCalibrator(TSharedPtr<UE::Wrappers::FMetaHumanStereoCalibrator> InStereoCalibrator)
```

AST · строки 14–17

```
16 Возвращает MakeUnique<FMetaHumanCalibrationPatternDetector>(FPrivateToken(), MoveTemp(InStereoCalibrator))
```

<a id="sym-484405"></a>

## FMetaHumanCalibrationPatternDetector::CreateFromNew

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationPatternDetector.cpp, строка 20 · function

```
TUniquePtr<FMetaHumanCalibrationPatternDetector> FMetaHumanCalibrationPatternDetector::CreateFromNew(const FPatternInfo & InBoardInfo,const TArray<FCameraInfo> & InCameras,float InScale)
```

AST · строки 20–44

```
24 Объявляет — TSharedPtr<UE::Wrappers::FMetaHumanStereoCalibrator> StereoCalibrator = MakeShared<UE::Wrappers::FMetaHumanStereoCalibrator>();
27 Объявляет — bool bResult = StereoCalibrator->Init(InBoardInfo.Width, InBoardInfo.Height, InBoardInfo.SquareSize);
28 Если (!bResult)
30   Возвращает nullptr
33 Перебор — for (const FCameraInfo& Camera : InCameras)
35   Обновляет bResult операцией &= с StereoCalibrator->AddCamera(Camera.Name, Camera.Dimensions.X * InScale, Camera.Dimensions.Y * InScale)
38 Если (!bResult)
40   Возвращает nullptr
43 Возвращает MakeUnique<FMetaHumanCalibrationPatternDetector>(FPrivateToken(), MoveTemp(StereoCalibrator), InScale)
```

<a id="sym-484406"></a>

## FMetaHumanCalibrationPatternDetector::FMetaHumanCalibrationPatternDetector

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationPatternDetector.cpp, строка 46 · function

```
FMetaHumanCalibrationPatternDetector::FMetaHumanCalibrationPatternDetector(FPrivateToken,TSharedPtr<UE::Wrappers::FMetaHumanStereoCalibrator> InStereoCalibrator,TOptional<float> InScale)
```

AST · строки 46–53

```
50 Инициализирует — : StereoCalibrator(MoveTemp(InStereoCalibrator)) , Scale(MoveTemp(InScale))
52 Пустое тело функции.
```

<a id="sym-484407"></a>

## FMetaHumanCalibrationPatternDetector::SetOnProgressReporter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationPatternDetector.cpp, строка 55 · function

```
void FMetaHumanCalibrationPatternDetector::SetOnProgressReporter(FProgressReporter InProgressReporter)
```

AST · строки 55–58

```
57 Записывает в ProgressReporter значение MoveTemp(InProgressReporter)
```

<a id="sym-484408"></a>

## FMetaHumanCalibrationPatternDetector::SetMaximumNumberOfThreads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationPatternDetector.cpp, строка 60 · function

```
void FMetaHumanCalibrationPatternDetector::SetMaximumNumberOfThreads(int32 InMaximumNumberOfThreads)
```

AST · строки 60–71

```
62 Если (!GThreadPool)
64   Завершает вызов без значения
67 Если (InMaximumNumberOfThreads > 0 && InMaximumNumberOfThreads < GThreadPool->GetNumThreads())
69   Записывает в MaximumNumberOfThreads значение InMaximumNumberOfThreads
```

<a id="sym-484409"></a>

## FMetaHumanCalibrationPatternDetector::SetStopToken

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationPatternDetector.cpp, строка 73 · function

```
void FMetaHumanCalibrationPatternDetector::SetStopToken(UE::CaptureManager::FStopToken InStopToken)
```

AST · строки 73–76

```
75 Записывает в StopToken значение MoveTemp(InStopToken)
```

<a id="sym-484410"></a>

## FMetaHumanCalibrationPatternDetector::DetectPatterns

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationPatternDetector.cpp, строка 79 · function

```
FMetaHumanCalibrationPatternDetector::FDetectedFrames FMetaHumanCalibrationPatternDetector::DetectPatterns(const TPair<FString,FString> & InCameraNames,const TPair<TArray<FString>,TArray<FString>> & InFilteredFrames,float InSharpnessThreshold,FOnFailureFrameProvider InOnFailureFrameProvider)
```

AST · строки 79–187

```
84 Объявляет — using namespace UE::CaptureManager;
85 Объявляет — using namespace UE::Wrappers;
87 Объявляет — TMonitor<FDetectedFrames> ValidFrames;
89 Объявляет — const FString& FirstCameraName = InCameraNames.Key;
90 Объявляет — const FString& SecondCameraName = InCameraNames.Value;
92 Если (InFilteredFrames.Key.IsEmpty() || InFilteredFrames.Value.IsEmpty())
94   Возвращает FDetectedFrames()
97 Если (InFilteredFrames.Key.Num() != InFilteredFrames.Value.Num())
99   Возвращает FDetectedFrames()
102 Объявляет — const int32 TotalNumberOfImages = InFilteredFrames.Key.Num();
104 Объявляет — int32 NumberOfThreadsActuallyUsed = MaximumNumberOfThreads > TotalNumberOfImages ? TotalNumberOfImages : MaximumNumberOfThreads;
106 Объявляет — const int32 NumberOfImagesPerThread = InFilteredFrames.Key.Num() / NumberOfThreadsActuallyUsed;
108 Объявляет — TSharedPtr<FTaskProgress> TaskProgress;
109 Если (ProgressReporter.IsBound())
111   Записывает в TaskProgress значение MakeShared<FTaskProgress>(NumberOfThreadsActuallyUsed, FTaskProgress::FProgressReporter::CreateLambda([this](double InProgress) { ProgressReporter.Execute(InProgress); }))
118 Вызывает ParallelFor(NumberOfThreadsActuallyUsed, [&](int32 InChunkIndex) { FTaskProgress::FTask Task = TaskProgress ? TaskProgress->StartTask() : FTaskProgress::FTask(); int32 StartIndex = InChunkIndex * NumberOfImagesPerThread; if (StartIndex > TotalNumberOfImages) { return; } int32 NumberOfFrames = (StartIndex + NumberOfImagesPerThread) <= TotalNumberOfImages ? NumberOfImagesPerThread : FMath::Min(TotalNumberOfImages - NumberOfImagesPerThread, 0); const int32 Left = TotalNumberOfImages - (StartIndex + NumberOfImagesPerThread); if (Left < NumberOfImagesPerThread) { NumberOfFrames += Left; } for (int32 Index = StartIndex; Index < StartIndex + NumberOfFrames; ++Index) { if (StopToken.IsSet() && StopToken->IsStopRequested()) { // Interrupt early return; } FFramePaths CurrentFrame = { InFilteredFrames.Key[Index], InFilteredFrames.Value[Index] }; TOptional<FDetectedFrame> DetectedFrame = DetectPattern({ FirstCameraName, SecondCameraName }, CurrentFrame, InSharpnessThreshold); if (!DetectedFrame.IsSet() && InOnFailureFrameProvider.IsBound()) { for (int32 Try = 1; Try <= 5; ++Try) { if (StopToken.IsSet() && StopToken->IsStopRequested()) { // Interrupt early return; } TOptional<FFramePaths> NewFrame = InOnFailureFrameProvider.Execute(CurrentFrame, Try); if (!NewFrame.IsSet()) { break; } DetectedFrame = DetectPattern({ FirstCameraName, SecondCameraName }, NewFrame.GetValue(), InSharpnessThreshold); if (DetectedFrame.IsSet()) { break; } } } Task.Update(1.0 / (StartIndex + NumberOfFrames)); if (DetectedFrame.IsSet()) { TMonitor<FDetectedFrames>::FHelper Helper = ValidFrames.Lock(); Helper->Emplace(Index, MoveTemp(DetectedFrame.GetValue())); } } })
186 Возвращает ValidFrames.Claim()
```

<a id="sym-484411"></a>

## FMetaHumanCalibrationPatternDetector::DetectPatterns::__anon351282120102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationPatternDetector.cpp, строка 113 · function

```
FMetaHumanCalibrationPatternDetector::DetectPatterns::__anon351282120102(double InProgress)
```

Лямбда AST · строки 113–115

```
112 Захват лямбды — [this]
114 Вызывает ProgressReporter.Execute(InProgress)
```

<a id="sym-484412"></a>

## FMetaHumanCalibrationPatternDetector::DetectPatterns::__anon351282120202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationPatternDetector.cpp, строка 119 · function

```
FMetaHumanCalibrationPatternDetector::DetectPatterns::__anon351282120202(int32 InChunkIndex)
```

Лямбда AST · строки 119–184

```
118 Захват лямбды — [&]
120 Объявляет — FTaskProgress::FTask Task = TaskProgress ? TaskProgress->StartTask() : FTaskProgress::FTask();
121 Объявляет — int32 StartIndex = InChunkIndex * NumberOfImagesPerThread;
123 Если (StartIndex > TotalNumberOfImages)
125   Завершает вызов без значения
128 Объявляет — int32 NumberOfFrames = (StartIndex + NumberOfImagesPerThread) <= TotalNumberOfImages ? NumberOfImagesPerThread : FMath::Min(TotalNumberOfImages - NumberOfImagesPerThread, 0);
131 Объявляет — const int32 Left = TotalNumberOfImages - (StartIndex + NumberOfImagesPerThread);
132 Если (Left < NumberOfImagesPerThread)
134   Обновляет NumberOfFrames операцией += с Left
137 Цикл — for (int32 Index = StartIndex; Index < StartIndex + NumberOfFrames; ++Index)
139   Если (StopToken.IsSet() && StopToken->IsStopRequested())
142     Завершает вызов без значения
145   Объявляет — FFramePaths CurrentFrame = { InFilteredFrames.Key[Index], InFilteredFrames.Value[Index] };
146   Объявляет — TOptional<FDetectedFrame> DetectedFrame = DetectPattern({ FirstCameraName, SecondCameraName }, CurrentFrame, InSharpnessThreshold);
149   Если (!DetectedFrame.IsSet() && InOnFailureFrameProvider.IsBound())
151     Цикл — for (int32 Try = 1; Try <= 5; ++Try)
153       Если (StopToken.IsSet() && StopToken->IsStopRequested())
156         Завершает вызов без значения
159       Объявляет — TOptional<FFramePaths> NewFrame = InOnFailureFrameProvider.Execute(CurrentFrame, Try);
161       Если (!NewFrame.IsSet())
163         Выходит из ближайшего цикла или switch — break;
166       Записывает в DetectedFrame значение DetectPattern({ FirstCameraName, SecondCameraName }, NewFrame.GetValue(), InSharpnessThreshold)
169       Если (DetectedFrame.IsSet())
171         Выходит из ближайшего цикла или switch — break;
176   Вызывает Task.Update(1.0 / (StartIndex + NumberOfFrames))
178   Если (DetectedFrame.IsSet())
180     Объявляет — TMonitor<FDetectedFrames>::FHelper Helper = ValidFrames.Lock();
181     Вызывает Helper->Emplace(Index, MoveTemp(DetectedFrame.GetValue()))
```

<a id="sym-484413"></a>

## FMetaHumanCalibrationPatternDetector::DetectPattern

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationPatternDetector.cpp, строка 190 · function

```
TOptional<FMetaHumanCalibrationPatternDetector::FDetectedFrame> FMetaHumanCalibrationPatternDetector::DetectPattern(const TPair<FString,FString> & InCameraNames,const TPair<FString,FString> & InFramePath,float InSharpnessThreshold)
```

AST · строки 190–253

```
194 Объявляет — using namespace UE::Wrappers;
195 Объявляет — using namespace UE::MetaHuman;
197 Объявляет — FString FirstCameraImagePath = InFramePath.Key;
198 Объявляет — TOptional<FImage> FirstCameraImageOpt = Image::GetGrayscaleImage(FirstCameraImagePath);
199 Если (!FirstCameraImageOpt.IsSet())
201   Возвращает {}
204 Объявляет — FString SecondCameraImagePath = InFramePath.Value;
205 Объявляет — TOptional<FImage> SecondCameraImageOpt = Image::GetGrayscaleImage(SecondCameraImagePath);
206 Если (!SecondCameraImageOpt.IsSet())
208   Возвращает {}
211 Объявляет — FImage FirstCameraImage = MoveTemp(FirstCameraImageOpt.GetValue());
212 Объявляет — FImage SecondCameraImage = MoveTemp(SecondCameraImageOpt.GetValue());
214 Объявляет — float SharpnessThreshold = InSharpnessThreshold;
216 Если (Scale.IsSet())
218   Объявляет — float ScaleValue = Scale.GetValue();
220   Вызывает FImageCore::ResizeImageInPlace(FirstCameraImage, FirstCameraImage.SizeX * ScaleValue, FirstCameraImage.SizeY * ScaleValue)
221   Вызывает FImageCore::ResizeImageInPlace(SecondCameraImage, SecondCameraImage.SizeX * ScaleValue, SecondCameraImage.SizeY * ScaleValue)
223   Обновляет SharpnessThreshold операцией *= с ScaleValue
226 Объявляет — TArray<FVector2D> FirstCameraImageCornerPoints;
227 Объявляет — double FirstCameraImageChessboardSharpness;
228 Объявляет — bool bFirstCameraDetectResult = StereoCalibrator->DetectPattern(InCameraNames.Key, FirstCameraImage.RawData.GetData(), FirstCameraImageCornerPoints, FirstCameraImageChessboardSharpness);
230 Объявляет — TArray<FVector2D> SecondCameraImageCornerPoints;
231 Объявляет — double SecondCameraImageChessboardSharpness;
232 Объявляет — bool bSecondCameraDetectResult = StereoCalibrator->DetectPattern(InCameraNames.Value, SecondCameraImage.RawData.GetData(), SecondCameraImageCornerPoints, SecondCameraImageChessboardSharpness);
234 Если (bFirstCameraDetectResult && bSecondCameraDetectResult && FirstCameraImageChessboardSharpness < SharpnessThreshold && SecondCameraImageChessboardSharpness < SharpnessThreshold)
239   Если (Scale.IsSet())
241     Вызывает Points::ScalePointsInPlace(FirstCameraImageCornerPoints, Scale.GetValue())
242     Вызывает Points::ScalePointsInPlace(SecondCameraImageCornerPoints, Scale.GetValue())
245   Объявляет — FDetectedFrame ValidFrame;
246   Вызывает ValidFrame.Emplace(InCameraNames.Key, FirstCameraImageCornerPoints)
247   Вызывает ValidFrame.Emplace(InCameraNames.Value, SecondCameraImageCornerPoints)
249   Возвращает ValidFrame
252 Возвращает {}
```

<a id="sym-484414"></a>

## FMetaHumanCalibrationPatternDetector::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationPatternDetector.h, строка 37 · prototype

```
FMetaHumanCalibrationPatternDetector::DECLARE_DELEGATE_OneParam(FProgressReporter,double)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (FProgressReporter,double). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-484415"></a>

## FMetaHumanCalibrationPatternDetector::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationPatternDetector.h, строка 40 · prototype

```
FMetaHumanCalibrationPatternDetector::DECLARE_DELEGATE_RetVal_TwoParams(TOptional<FFramePaths>,FOnFailureFrameProvider,const FFramePaths &,int32)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<FFramePaths>,FOnFailureFrameProvider,const FFramePaths &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-484416"></a>

## FMetaHumanCalibrationPatternDetector::CreateFromExistingCalibrator

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationPatternDetector.h, строка 42 · prototype

```
TUniquePtr<FMetaHumanCalibrationPatternDetector> FMetaHumanCalibrationPatternDetector::CreateFromExistingCalibrator(TSharedPtr<UE::Wrappers::FMetaHumanStereoCalibrator> InStereoCalibrator)
```

[Разбор связанной реализации](symbols-0485.md#sym-484404)

<a id="sym-484417"></a>

## FMetaHumanCalibrationPatternDetector::CreateFromNew

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationPatternDetector.h, строка 43 · prototype

```
TUniquePtr<FMetaHumanCalibrationPatternDetector> FMetaHumanCalibrationPatternDetector::CreateFromNew(const FPatternInfo & InBoardInfo,const TArray<FCameraInfo> & InCameras,float InScale)
```

[Разбор связанной реализации](symbols-0485.md#sym-484405)

<a id="sym-484418"></a>

## FMetaHumanCalibrationPatternDetector::FMetaHumanCalibrationPatternDetector

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationPatternDetector.h, строка 45 · prototype

```
FMetaHumanCalibrationPatternDetector::FMetaHumanCalibrationPatternDetector(FPrivateToken,TSharedPtr<UE::Wrappers::FMetaHumanStereoCalibrator> InStereoCalibrator,TOptional<float> InScale={})
```

[Разбор связанной реализации](symbols-0485.md#sym-484406)

<a id="sym-484419"></a>

## FMetaHumanCalibrationPatternDetector::SetOnProgressReporter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationPatternDetector.h, строка 47 · prototype

```
void FMetaHumanCalibrationPatternDetector::SetOnProgressReporter(FProgressReporter InProgressReporter)
```

[Разбор связанной реализации](symbols-0485.md#sym-484407)

<a id="sym-484420"></a>

## FMetaHumanCalibrationPatternDetector::SetMaximumNumberOfThreads

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationPatternDetector.h, строка 48 · prototype

```
void FMetaHumanCalibrationPatternDetector::SetMaximumNumberOfThreads(int32 InMaximumNumberOfThreads)
```

[Разбор связанной реализации](symbols-0485.md#sym-484408)

<a id="sym-484421"></a>

## FMetaHumanCalibrationPatternDetector::SetStopToken

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationPatternDetector.h, строка 49 · prototype

```
void FMetaHumanCalibrationPatternDetector::SetStopToken(UE::CaptureManager::FStopToken InStopToken)
```

[Разбор связанной реализации](symbols-0485.md#sym-484409)

<a id="sym-484422"></a>

## FMetaHumanCalibrationPatternDetector::DetectPatterns

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationPatternDetector.h, строка 51 · prototype

```
FDetectedFrames FMetaHumanCalibrationPatternDetector::DetectPatterns(const TPair<FString,FString> & InCameraNames,const TPair<TArray<FString>,TArray<FString>> & InFilteredFrames,float InSharpnessThreshold,FOnFailureFrameProvider InOnFailureFrameProvider=nullptr)
```

[Разбор связанной реализации](symbols-0485.md#sym-484410)

<a id="sym-484423"></a>

## FMetaHumanCalibrationPatternDetector::DetectPattern

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/MetaHumanCalibrationPatternDetector.h, строка 56 · prototype

```
TOptional<FDetectedFrame> FMetaHumanCalibrationPatternDetector::DetectPattern(const TPair<FString,FString> & InCameraNames,const TPair<FString,FString> & InFramePath,float InSharpnessThreshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-484424"></a>

## UMetaHumanCalibrationGeneratorSettings::DECLARE_MULTICAST_DELEGATE

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Settings/MetaHumanCalibrationGeneratorSettings.h, строка 20 · prototype

```
UMetaHumanCalibrationGeneratorSettings::DECLARE_MULTICAST_DELEGATE(FCoverageMapChanged)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FCoverageMapChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-484425"></a>

## UMetaHumanCalibrationGeneratorSettings::OnCoverageMapChanged

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Settings/MetaHumanCalibrationGeneratorSettings.h, строка 54 · function

```
FCoverageMapChanged & UMetaHumanCalibrationGeneratorSettings::OnCoverageMapChanged()
```

Границы Ctags · строки 54–57

```
56 Возвращает CoverageMapChanged
```

<a id="sym-484426"></a>

## UMetaHumanCalibrationGeneratorSettings::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Settings/MetaHumanCalibrationGeneratorSettings.h, строка 61 · function

```
void UMetaHumanCalibrationGeneratorSettings::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 61–67

```
63 Если (!InPropertyChangedEvent.MemberProperty || InPropertyChangedEvent.MemberProperty->GetName() == GET_MEMBER_NAME_CHECKED(UMetaHumanCalibrationGeneratorSettings, CoverageMap))
65   Вызывает CoverageMapChanged.Broadcast()
```

<a id="sym-484427"></a>

## UE::MetaHuman::Private::CalculateAngleBetween

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 28 · function

```
double UE::MetaHuman::Private::CalculateAngleBetween(const cv::Mat & InRotation1,const cv::Mat & InRotation2)
```

AST · строки 28–34

```
30 Объявляет — cv::Mat RelativeRotation = InRotation2 * InRotation1.t();
31 Объявляет — cv::Vec3d RotationVector;
32 Вызывает cv::Rodrigues(RelativeRotation, RotationVector)
33 Возвращает cv::norm(RotationVector)
```

<a id="sym-484428"></a>

## UE::MetaHuman::Private::CalculateDistanceBetween

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 36 · function

```
double UE::MetaHuman::Private::CalculateDistanceBetween(const cv::Mat & InTranslation1,const cv::Mat & InTranslation2)
```

Возвращает результат cv::norm с аргументами InTranslation1 - InTranslation2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает cv::norm(InTranslation1 - InTranslation2)
```

<a id="sym-484429"></a>

## UE::MetaHuman::Private::IsPoseValid

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 41 · function

```
bool UE::MetaHuman::Private::IsPoseValid(const cv::Mat & InR,const cv::Mat & InT,const std::vector<cv::Point3d> & InObjectPoints,const cv::Mat & InCameraMatrix)
```

AST · строки 41–58

```
43 Объявляет — cv::Mat P = InCameraMatrix * (cv::Mat_<double>(3, 4) << InR.at<double>(0, 0), InR.at<double>(0, 1), InR.at<double>(0, 2), InT.at<double>(0), InR.at<double>(1, 0), InR.at<double>(1, 1), InR.at<double>(1, 2), InT.at<double>(1), InR.at<double>(2, 0), InR.at<double>(2, 1), InR.at<double>(2, 2), InT.at<double>(2));
48 Перебор — for (const cv::Point3d& Point : InObjectPoints)
50   Объявляет — cv::Mat PointMat = (cv::Mat_<double>(4, 1) << Point.x, Point.y, Point.z, 1.0);
51   Объявляет — cv::Mat PointCalc = P * PointMat;
52   Если (PointCalc.at<double>(2, 0) <= 0)
54     Возвращает false
57 Возвращает true
```

<a id="sym-484430"></a>

## FMetaHumanCalibrationAutoFrameSelection::FImpl::FImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 66 · prototype

```
FMetaHumanCalibrationAutoFrameSelection::FImpl::FImpl(TPair<FString,FString> InCameraNames,TPair<FIntVector2,FIntVector2> InImageSizes,TPair<FBox2D,FBox2D> InAreaOfInterest)
```

[Разбор связанной реализации](symbols-0485.md#sym-484437)

<a id="sym-484431"></a>

## FMetaHumanCalibrationAutoFrameSelection::FImpl::RunSelection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 70 · prototype

```
TArray<int32> FMetaHumanCalibrationAutoFrameSelection::FImpl::RunSelection(const FPatternInfo & InPattern,const TMap<int32,FDetectedFrame> & InDetectedFrames)
```

[Разбор связанной реализации](symbols-0485.md#sym-484438)

<a id="sym-484432"></a>

## FMetaHumanCalibrationAutoFrameSelection::FImpl::RunCoverageFrameSelection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 75 · prototype

```
TArray<int32> FMetaHumanCalibrationAutoFrameSelection::FImpl::RunCoverageFrameSelection(const FPatternInfo & InPattern,const TMap<int32,FDetectedFrame> & InDetectedFrames)
```

[Разбор связанной реализации](symbols-0485.md#sym-484440)

<a id="sym-484433"></a>

## FMetaHumanCalibrationAutoFrameSelection::FImpl::RunCoverageFrameSelectionForCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 78 · prototype

```
TArray<int32> FMetaHumanCalibrationAutoFrameSelection::FImpl::RunCoverageFrameSelectionForCamera(const FString & InCamera,const FIntVector2 & InImageSize,const FPatternInfo & InPattern,const TMap<int32,FDetectedFrame> & InDetectedFrames,const FBox2D & InAreaOfInterest)
```

[Разбор связанной реализации](symbols-0485.md#sym-484441)

<a id="sym-484434"></a>

## FMetaHumanCalibrationAutoFrameSelection::FImpl::RunPoseDiversityFrameSelection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 84 · prototype

```
TArray<int32> FMetaHumanCalibrationAutoFrameSelection::FImpl::RunPoseDiversityFrameSelection(const FPatternInfo & InPattern,const TMap<int32,FDetectedFrame> & InDetectedFrames)
```

[Разбор связанной реализации](symbols-0485.md#sym-484445)

<a id="sym-484435"></a>

## FMetaHumanCalibrationAutoFrameSelection::FImpl::GenerateObjectPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 87 · prototype

```
std::vector<cv::Point3d> FMetaHumanCalibrationAutoFrameSelection::FImpl::GenerateObjectPoints(int32 InPatternWidth,int32 InPatternHeight,float InSquareSizeMillimeters)
```

[Разбор связанной реализации](symbols-0485.md#sym-484447)

<a id="sym-484436"></a>

## FMetaHumanCalibrationAutoFrameSelection::FImpl::ConvertVector2DToCv

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 91 · prototype

```
std::vector<cv::Point2d> FMetaHumanCalibrationAutoFrameSelection::FImpl::ConvertVector2DToCv(const TArray<FVector2D> & InPoints)
```

[Разбор связанной реализации](symbols-0485.md#sym-484448)

<a id="sym-484437"></a>

## FMetaHumanCalibrationAutoFrameSelection::FImpl::FImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 98 · function

```
FMetaHumanCalibrationAutoFrameSelection::FImpl::FImpl(TPair<FString,FString> InCameraNames,TPair<FIntVector2,FIntVector2> InImageSizes,TPair<FBox2D,FBox2D> InAreaOfInterest)
```

Границы Ctags · строки 98–105

```
104 Пустое тело функции.
```

<a id="sym-484438"></a>

## FMetaHumanCalibrationAutoFrameSelection::FImpl::RunSelection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 107 · function

```
TArray<int32> FMetaHumanCalibrationAutoFrameSelection::FImpl::RunSelection(const FPatternInfo & InPattern,const TMap<int32,FDetectedFrame> & InDetectedFrames)
```

Границы Ctags · строки 107–133

```
110 Объявляет — TArray<int32> DiverseSelectedFrames = RunPoseDiversityFrameSelection(InPattern, InDetectedFrames);
112 Объявляет — const TMap<int32, FDetectedFrame> DiversityDetectedFrames = InDetectedFrames.FilterByPredicate([DiverseSelectedFrames](const TPair<int32, FDetectedFrame>& InElem) { return DiverseSelectedFrames.Contains(InElem.Key); });
118 Объявляет — TArray<int32> SelectedFrames = RunCoverageFrameSelection(InPattern, DiversityDetectedFrames);
120 Объявляет — const UMetaHumanCalibrationGeneratorSettings* Settings = GetDefault<UMetaHumanCalibrationGeneratorSettings>();
126 Объявляет — int32 MaximumFrames = Settings->TargetNumberOfFrames;
127 Если (SelectedFrames.Num() > MaximumFrames)
129   Вызывает SelectedFrames.RemoveAt(MaximumFrames, SelectedFrames.Num() - MaximumFrames)
132 Возвращает SelectedFrames
```

<a id="sym-484439"></a>

## FMetaHumanCalibrationAutoFrameSelection::FImpl::RunSelection::__anon2f9631040102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 114 · function

```
FMetaHumanCalibrationAutoFrameSelection::FImpl::RunSelection::__anon2f9631040102(const TPair<int32, FDetectedFrame>& InElem)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [DiverseSelectedFrames]
115 Возвращает DiverseSelectedFrames.Contains(InElem.Key)
```

<a id="sym-484440"></a>

## FMetaHumanCalibrationAutoFrameSelection::FImpl::RunCoverageFrameSelection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 135 · function

```
TArray<int32> FMetaHumanCalibrationAutoFrameSelection::FImpl::RunCoverageFrameSelection(const FPatternInfo & InPattern,const TMap<int32,FDetectedFrame> & InDetectedFrames)
```

Границы Ctags · строки 135–152

```
138 Объявляет — TArray<int32> SelectedFrames;
140 Объявляет — TArray<int32> SelectedFrames1 = RunCoverageFrameSelectionForCamera(CameraNames.Key, ImageSizes.Key, InPattern, InDetectedFrames, AreaOfInterest.Key);
141 Объявляет — TArray<int32> SelectedFrames2 = RunCoverageFrameSelectionForCamera(CameraNames.Value, ImageSizes.Value, InPattern, InDetectedFrames, AreaOfInterest.Value);
143 Перебор — for (int32 FrameIndex : SelectedFrames1)
145   Если (SelectedFrames2.Contains(FrameIndex))
147     Вызывает SelectedFrames.Add(FrameIndex)
151 Возвращает SelectedFrames
```

<a id="sym-484441"></a>

## FMetaHumanCalibrationAutoFrameSelection::FImpl::RunCoverageFrameSelectionForCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 154 · function

```
TArray<int32> FMetaHumanCalibrationAutoFrameSelection::FImpl::RunCoverageFrameSelectionForCamera(const FString & InCamera,const FIntVector2 & InImageSize,const FPatternInfo & InPattern,const TMap<int32,FDetectedFrame> & InDetectedFrames,const FBox2D & InAreaOfInterest)
```

Границы Ctags · строки 154–295

```
160 Объявляет — const UMetaHumanCalibrationGeneratorSettings* Settings = GetDefault<UMetaHumanCalibrationGeneratorSettings>();
163 Объявляет — FScopedSlowTask AutoFrameSelectionTask(InDetectedFrames.Num(), LOCTEXT("AutoFrameSelection_CheckingCoverage", "Checking frame coverage"));
164 Вызывает AutoFrameSelectionTask.MakeDialog(true)
166 Объявляет — FVector2D CoverageMap = FVector2D(Settings->AutomaticFrameSelectionCoverageMap);
169 Если (CoverageMap.X == 0.0 || CoverageMap.Y == 0.0)
171   Объявляет — int32 GCD = FMath::GreatestCommonDivisor(InImageSize.X, InImageSize.Y);
173   Записывает в CoverageMap значение FVector2D(InImageSize) / GCD
176 Объявляет — FMetaHumanChessboardPointCounter GlobalCounter(CoverageMap, CameraNames, ImageSizes);
177 Вызывает GlobalCounter.Update(InDetectedFrames)
179 Объявляет — TArray<int32> GlobalBlockIndices = GlobalCounter.GetBlockIndices(InCamera);
181 Объявляет — TArray<float> BlockWeights;
182 Вызывает BlockWeights.Reserve(GlobalBlockIndices.Num())
184 Объявляет — TArray<int32> MaxNumberOfPointsPerBlock;
185 Вызывает MaxNumberOfPointsPerBlock.AddZeroed(GlobalBlockIndices.Num())
187 Если (InAreaOfInterest.Min == FVector2D::ZeroVector && InAreaOfInterest.Max == FVector2D(InImageSize))
196   Объявляет — static constexpr float Alpha = 4.0f;
197   Цикл — for (int32 Y = 0; Y < CoverageMap.Y; ++Y)
199     Цикл — for (int32 X = 0; X < CoverageMap.X; ++X)
201       Объявляет — float Dx = 2.0f * (X + 0.5f) / CoverageMap.X - 1.0f;
202       Объявляет — float Dy = 2.0f * (Y + 0.5f) / CoverageMap.Y - 1.0f;
203       Объявляет — float D = Dx * Dx + Dy * Dy;
204       Объявляет — float Weight = FMath::Exp(-Alpha * D);
205       Вызывает BlockWeights.Add(Weight)
209 Иначе
221   Цикл — for (int32 Y = 0; Y < CoverageMap.Y; ++Y)
223     Цикл — for (int32 X = 0; X < CoverageMap.X; ++X)
225       Объявляет — int32 Index = Y * CoverageMap.X + X;
226       Объявляет — FBox2D Block = GlobalCounter.GetBlock(InCamera, Index);
228       Объявляет — FBox2D Intersection = InAreaOfInterest.Overlap(Block);
229       Если (!Intersection.bIsValid)
231         Вызывает BlockWeights.Add(0.0f)
232         Переходит к следующей итерации — continue;
235       Вызывает BlockWeights.Add(Intersection.GetArea() / Block.GetArea())
246 Объявляет — auto FrameScore = [this, CoverageMap, InCamera, BlockWeights, &GlobalCounter, Settings](int32 InFrameIndex, const TArray<FVector2D>& InPoints) -> float { FMetaHumanChessboardPointCounter Counter(CoverageMap, CameraNames, ImageSizes); Counter.Update(InCamera, InPoints); TMap<int32, int32> BlockCount = Counter.GetOccupiedBlockIndicesAndCount(InCamera, Settings->MinimumPointsPerBlock); float Score = 0.0f; for (const TPair<int32, int32>& BlockCountPair : BlockCount) { int32 GlobalBlockCount = GlobalCounter.GetCountForBlock(InCamera, BlockCountPair.Key).GetValue(); check(GlobalBlockCount > 0); Score += (static_cast<float>(BlockCountPair.Value) / GlobalBlockCount) * BlockWeights[BlockCountPair.Key]; } return Score; };
266 Объявляет — TMap<int32, float> AllFrameScores;
267 Перебор — for (const TPair<int32, FDetectedFrame>& DetectedFramePair : InDetectedFrames)
269   Объявляет — float Score = FrameScore(DetectedFramePair.Key, DetectedFramePair.Value[InCamera]);
270   Вызывает AllFrameScores.Add(DetectedFramePair.Key, Score)
272   Вызывает AutoFrameSelectionTask.EnterProgressFrame()
275 Вызывает AllFrameScores.ValueSort(TGreater<>())
277 Объявляет — float MinimumBlockWeight = *Algo::MinElementBy(BlockWeights, [](float InValue) { return InValue > 0.0f; });
285 Объявляет — float MinimumFrameScore = (static_cast<float>(Settings->MinimumPointsPerBlock) / Settings->NumberOfPointsThreshold) * MinimumBlockWeight * BlockWeights.Num();
286 Объявляет — TMap<int32, float> FrameScores = AllFrameScores.FilterByPredicate([MinimumFrameScore](const TPair<int32, float>& InFrameScore) { return InFrameScore.Key > MinimumFrameScore; });
291 Объявляет — TArray<int32> Selected;
292 Вызывает FrameScores.GetKeys(Selected)
294 Возвращает Selected
```

<a id="sym-484442"></a>

## FMetaHumanCalibrationAutoFrameSelection::FImpl::RunCoverageFrameSelectionForCamera::__anon2f9631040202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 247 · function

```
float FMetaHumanCalibrationAutoFrameSelection::FImpl::RunCoverageFrameSelectionForCamera::__anon2f9631040202(int32 InFrameIndex, const TArray<FVector2D>& InPoints)
```

Лямбда AST · строки 247–264

```
246 Захват лямбды — [this, CoverageMap, InCamera, BlockWeights, &GlobalCounter, Settings]
248 Объявляет — FMetaHumanChessboardPointCounter Counter(CoverageMap, CameraNames, ImageSizes);
249 Вызывает Counter.Update(InCamera, InPoints)
251 Объявляет — TMap<int32, int32> BlockCount = Counter.GetOccupiedBlockIndicesAndCount(InCamera, Settings->MinimumPointsPerBlock);
253 Объявляет — float Score = 0.0f;
255 Перебор — for (const TPair<int32, int32>& BlockCountPair : BlockCount)
257   Объявляет — int32 GlobalBlockCount = GlobalCounter.GetCountForBlock(InCamera, BlockCountPair.Key).GetValue();
258   Вызывает check(GlobalBlockCount > 0)
260   Обновляет Score операцией += с (static_cast<float>(BlockCountPair.Value) / GlobalBlockCount) * BlockWeights[BlockCountPair.Key]
263 Возвращает Score
```

<a id="sym-484443"></a>

## FMetaHumanCalibrationAutoFrameSelection::FImpl::RunCoverageFrameSelectionForCamera::__anon2f9631040302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 278 · function

```
FMetaHumanCalibrationAutoFrameSelection::FImpl::RunCoverageFrameSelectionForCamera::__anon2f9631040302(float InValue)
```

Лямбда AST · строки 278–280

```
277 Захват лямбды — []
279 Возвращает InValue > 0.0f
```

<a id="sym-484444"></a>

## FMetaHumanCalibrationAutoFrameSelection::FImpl::RunCoverageFrameSelectionForCamera::__anon2f9631040402

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 287 · function

```
FMetaHumanCalibrationAutoFrameSelection::FImpl::RunCoverageFrameSelectionForCamera::__anon2f9631040402(const TPair<int32, float>& InFrameScore)
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [MinimumFrameScore]
288 Возвращает InFrameScore.Key > MinimumFrameScore
```

<a id="sym-484445"></a>

## FMetaHumanCalibrationAutoFrameSelection::FImpl::RunPoseDiversityFrameSelection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 297 · function

```
TArray<int32> FMetaHumanCalibrationAutoFrameSelection::FImpl::RunPoseDiversityFrameSelection(const FPatternInfo & InPattern,const TMap<int32,FDetectedFrame> & InDetectedFrames)
```

Границы Ctags · строки 297–392

```
300 Объявляет — TArray<int32> SelectedFrames;
302 Объявляет — using namespace UE::MetaHuman::Private;
304 Объявляет — std::vector<FChessboardPose> CurrentPoses1;
305 Объявляет — std::vector<FChessboardPose> CurrentPoses2;
307 Объявляет — static constexpr double MinAngleRad = 0.1;
308 Объявляет — static constexpr double MinTranslation = 0.1;
310 Объявляет — const std::vector<cv::Point3d> ObjectPoints = GenerateObjectPoints(InPattern.Width, InPattern.Height, InPattern.SquareSize);
313 Объявляет — auto CreateRoughIntrinsics = [this]() -> cv::Mat { return ( cv::Mat_<double>(3, 3) << ImageSizes.Key.X, 0, (double) ImageSizes.Key.X / 2, 0, ImageSizes.Key.X, (double) ImageSizes.Key.Y / 2, 0, 0, 1 ); };
323 Объявляет — TPair<cv::Mat, cv::Mat> RoughCameraIntrinsics;
324 Записывает в RoughCameraIntrinsics значение { CreateRoughIntrinsics(), CreateRoughIntrinsics() }
326 Объявляет — FScopedSlowTask AutoFrameSelectionTask(InDetectedFrames.Num(), LOCTEXT("AutoFrameSelection_CheckingFrames", "Checking chessboard orientation and location"));
327 Вызывает AutoFrameSelectionTask.MakeDialog(true)
329 Перебор — for (const TPair<int32, FDetectedFrame>& DetectedFramePair : InDetectedFrames)
331   Если (AutoFrameSelectionTask.ShouldCancel())
333     Возвращает TArray<int32>()
336   Объявляет — int32 ValidIndex = INDEX_NONE;
338   Объявляет — std::vector<cv::Mat> R1s, R2s, Ns;
339   Объявляет — std::vector<cv::Mat> T1s, T2s;
341   Объявляет — std::vector<cv::Point2d> CvDetectedPoints1 = ConvertVector2DToCv(DetectedFramePair.Value[CameraNames.Key]);
342   Объявляет — std::vector<cv::Point2d> CvDetectedPoints2 = ConvertVector2DToCv(DetectedFramePair.Value[CameraNames.Value]);
344   Объявляет — cv::Mat H1 = cv::findHomography(ObjectPoints, CvDetectedPoints1);
345   Объявляет — cv::Mat H2 = cv::findHomography(ObjectPoints, CvDetectedPoints2);
347   Объявляет — int32 NumberOfSolutions1 = cv::decomposeHomographyMat(H1, RoughCameraIntrinsics.Key, R1s, T1s, Ns);
348   Объявляет — int32 NumberOfSolutions2 = cv::decomposeHomographyMat(H2, RoughCameraIntrinsics.Value, R2s, T2s, Ns);
350   Цикл — for (int32 Index = 0; Index < std::min(NumberOfSolutions1, NumberOfSolutions2); ++Index)
352     Если (IsPoseValid(R1s[Index], T1s[Index], ObjectPoints, RoughCameraIntrinsics.Key))
354       Записывает в ValidIndex значение Index
355       Выходит из ближайшего цикла или switch — break;
359   Если (ValidIndex == INDEX_NONE)
361     Переходит к следующей итерации — continue;
364   Объявляет — bool bShouldAdd = true;
365   Цикл — for (int32 Index = 0; Index < CurrentPoses1.size(); ++Index)
367     Объявляет — double Angle1 = CalculateAngleBetween(R1s[ValidIndex], CurrentPoses1[Index].Rotation);
368     Объявляет — double Distance1 = CalculateDistanceBetween(T1s[ValidIndex], CurrentPoses1[Index].Translation);
370     Объявляет — double Angle2 = CalculateAngleBetween(R2s[ValidIndex], CurrentPoses2[Index].Rotation);
371     Объявляет — double Distance2 = CalculateDistanceBetween(T2s[ValidIndex], CurrentPoses2[Index].Translation);
373     Если (Angle1 < MinAngleRad && Angle2 < MinAngleRad && Distance1 < MinTranslation && Distance2 < MinTranslation)
376       Записывает в bShouldAdd значение false
377       Выходит из ближайшего цикла или switch — break;
381   Если (bShouldAdd)
383     Вызывает CurrentPoses1.emplace_back(R1s[ValidIndex], T1s[ValidIndex])
384     Вызывает CurrentPoses2.emplace_back(R2s[ValidIndex], T2s[ValidIndex])
385     Вызывает SelectedFrames.Add(DetectedFramePair.Key)
388   Вызывает AutoFrameSelectionTask.EnterProgressFrame()
391 Возвращает SelectedFrames
```

<a id="sym-484446"></a>

## FMetaHumanCalibrationAutoFrameSelection::FImpl::RunPoseDiversityFrameSelection::__anon2f9631040502

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 314 · function

```
cv::Mat FMetaHumanCalibrationAutoFrameSelection::FImpl::RunPoseDiversityFrameSelection::__anon2f9631040502()
```

Лямбда AST · строки 314–321

```
313 Захват лямбды — [this]
315 Возвращает ( cv::Mat_<double>(3, 3) << ImageSizes.Key.X, 0, (double) ImageSizes.Key.X / 2, 0, ImageSizes.Key.X, (double) ImageSizes.Key.Y / 2, 0, 0, 1 )
```

<a id="sym-484447"></a>

## FMetaHumanCalibrationAutoFrameSelection::FImpl::GenerateObjectPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 394 · function

```
std::vector<cv::Point3d> FMetaHumanCalibrationAutoFrameSelection::FImpl::GenerateObjectPoints(int32 InPatternWidth,int32 InPatternHeight,float InSquareSizeMillimeters)
```

Границы Ctags · строки 394–410

```
398 Объявляет — std::vector<cv::Point3d> Points;
399 Вызывает Points.reserve(InPatternWidth * InPatternHeight)
401 Цикл — for (int32 X = 0; X < InPatternWidth; X++)
403   Цикл — for (int32 Y = 0; Y < InPatternHeight; Y++)
405     Вызывает Points.push_back(cv::Point3d(X * InSquareSizeMillimeters, Y * InSquareSizeMillimeters, 0))
409 Возвращает Points
```

<a id="sym-484448"></a>

## FMetaHumanCalibrationAutoFrameSelection::FImpl::ConvertVector2DToCv

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 412 · function

```
std::vector<cv::Point2d> FMetaHumanCalibrationAutoFrameSelection::FImpl::ConvertVector2DToCv(const TArray<FVector2D> & InArray)
```

Границы Ctags · строки 412–423

```
414 Объявляет — std::vector<cv::Point2d> OutputArray;
415 Вызывает OutputArray.reserve(InArray.Num())
417 Перебор — for (const FVector2D& Point : InArray)
419   Вызывает OutputArray.emplace_back(Point.X, Point.Y)
422 Возвращает OutputArray
```

<a id="sym-484449"></a>

## FMetaHumanCalibrationAutoFrameSelection::FMetaHumanCalibrationAutoFrameSelection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 425 · function

```
FMetaHumanCalibrationAutoFrameSelection::FMetaHumanCalibrationAutoFrameSelection(TPair<FString,FString> InCameraNames,TPair<FIntVector2,FIntVector2> InImageSize,TPair<FBox2D,FBox2D> InAreaOfInterest)
```

AST · строки 425–430

```
428 Инициализирует — : Impl(MakePimpl<FImpl>(MoveTemp(InCameraNames), MoveTemp(InImageSize), MoveTemp(InAreaOfInterest)))
429 Пустое тело функции.
```

<a id="sym-484450"></a>

## FMetaHumanCalibrationAutoFrameSelection::RunSelection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.cpp, строка 432 · function

```
TArray<int32> FMetaHumanCalibrationAutoFrameSelection::RunSelection(const FPatternInfo & InPattern,const TMap<int32,FDetectedFrame> & InDetectedFrames)
```

Возвращает результат Impl->RunSelection с аргументами InPattern, InDetectedFrames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–436

```
435 Возвращает Impl->RunSelection(InPattern, InDetectedFrames)
```

<a id="sym-484451"></a>

## FMetaHumanCalibrationAutoFrameSelection::FMetaHumanCalibrationAutoFrameSelection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.h, строка 19 · prototype

```
FMetaHumanCalibrationAutoFrameSelection::FMetaHumanCalibrationAutoFrameSelection(TPair<FString,FString> InCameraNames,TPair<FIntVector2,FIntVector2> InImageSizes,TPair<FBox2D,FBox2D> InAreasOfInterest)
```

[Разбор связанной реализации](symbols-0485.md#sym-484449)

<a id="sym-484452"></a>

## FMetaHumanCalibrationAutoFrameSelection::RunSelection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Utils/MetaHumanCalibrationAutoFrameSelection.h, строка 23 · prototype

```
TArray<int32> FMetaHumanCalibrationAutoFrameSelection::RunSelection(const FPatternInfo & InPattern,const TMap<int32,FDetectedFrame> & InDetectedFrames)
```

[Разбор связанной реализации](symbols-0485.md#sym-484450)

<a id="sym-484453"></a>

## UE::MetaHuman::Private::ConfigToJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 44 · function

```
TSharedRef<FJsonObject> UE::MetaHuman::Private::ConfigToJson(const UMetaHumanCalibrationGeneratorConfig * InConfig)
```

AST · строки 44–50

```
46 Объявляет — TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>();
47 Вызывает FJsonObjectConverter::UStructToJsonObject(UMetaHumanCalibrationGeneratorConfig::StaticClass(), InConfig, JsonObject)
49 Возвращает JsonObject
```

<a id="sym-484454"></a>

## UE::MetaHuman::Private::JsonToConfig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 52 · function

```
UMetaHumanCalibrationGeneratorConfig * UE::MetaHuman::Private::JsonToConfig(TSharedRef<FJsonObject> InJsonObject)
```

AST · строки 52–58

```
54 Объявляет — UMetaHumanCalibrationGeneratorConfig* OutConfigData = NewObject<UMetaHumanCalibrationGeneratorConfig>(GetTransientPackage());
55 Вызывает FJsonObjectConverter::JsonObjectToUStruct(InJsonObject, UMetaHumanCalibrationGeneratorConfig::StaticClass(), OutConfigData)
57 Возвращает OutConfigData
```

<a id="sym-484455"></a>

## UE::MetaHuman::Private::ConfigToString

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 60 · function

```
FString UE::MetaHuman::Private::ConfigToString(const UMetaHumanCalibrationGeneratorConfig * InConfig)
```

AST · строки 60–67

```
62 Объявляет — FString JsonObject;
64 Вызывает FJsonObjectConverter::UStructToJsonObjectString(UMetaHumanCalibrationGeneratorConfig::StaticClass(), InConfig, JsonObject, 0, 0, 0, nullptr, false)
66 Возвращает JsonObject
```

<a id="sym-484456"></a>

## UE::MetaHuman::Private::StringToConfig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 69 · function

```
UMetaHumanCalibrationGeneratorConfig * UE::MetaHuman::Private::StringToConfig(const FString & InConfig)
```

AST · строки 69–76

```
71 Объявляет — UMetaHumanCalibrationGeneratorConfig* OutConfigData = NewObject<UMetaHumanCalibrationGeneratorConfig>(GetTransientPackage());
73 Вызывает FJsonObjectConverter::JsonObjectStringToUStruct(InConfig, OutConfigData)
75 Возвращает OutConfigData
```

<a id="sym-484457"></a>

## UE::MetaHuman::Private::SaveConfig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 78 · function

```
void UE::MetaHuman::Private::SaveConfig(const UMetaHumanCalibrationGeneratorConfig * InConfig,const FString & InPath)
```

AST · строки 78–90

```
80 Объявляет — const TUniquePtr<FArchive> Archive(IFileManager::Get().CreateFileWriter(*InPath));
81 Если (Archive)
83   Объявляет — const TSharedPtr<FJsonObject> JsonObject = UE::MetaHuman::Private::ConfigToJson(InConfig);
85   Объявляет — const TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(Archive.Get(), 0);
86   Вызывает FJsonSerializer::Serialize(JsonObject.ToSharedRef(), JsonWriter)
88   Вызывает ensure(Archive->Close())
```

<a id="sym-484458"></a>

## UE::MetaHuman::Private::OpenConfig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 92 · function

```
UMetaHumanCalibrationGeneratorConfig * UE::MetaHuman::Private::OpenConfig(const FString & InPath)
```

AST · строки 92–110

```
94 Если (IFileManager::Get().FileExists(*InPath))
96   Объявляет — const TUniquePtr<FArchive> Archive(IFileManager::Get().CreateFileReader(*InPath));
97   Если (Archive)
99     Объявляет — const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(Archive.Get());
101     Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
102     Если (FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid())
104       Возвращает JsonToConfig(JsonObject.ToSharedRef())
109 Возвращает nullptr
```

<a id="sym-484459"></a>

## SMetaHumanCalibrationGeneratorWindow::SMetaHumanCalibrationGeneratorWindow

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 120 · function

```
SMetaHumanCalibrationGeneratorWindow::SMetaHumanCalibrationGeneratorWindow()
```

AST · строки 120–124

```
121 Инициализирует — : CaptureData(nullptr) , ToolkitUICommandList(MakeShared<FUICommandList>())
123 Пустое тело функции.
```

<a id="sym-484460"></a>

## SMetaHumanCalibrationGeneratorWindow::Construct

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 126 · function

```
void SMetaHumanCalibrationGeneratorWindow::Construct(const FArguments & InArgs,const TSharedPtr<SWindow> & OwningWindow,const TSharedRef<class SDockTab> & OwningTab)
```

AST · строки 126–235

```
128 Записывает в CaptureData значение TStrongObjectPtr<UFootageCaptureData>(InArgs._CaptureData)
130 Вызывает Engine.Reset(NewObject<UMetaHumanCalibrationGenerator>())
131 Записывает в State значение MakeShared<FMetaHumanCalibrationGeneratorState>()
133 Объявляет — FString LastConfig = GetDefault<UMetaHumanCalibrationGeneratorSettings>()->LastConfigUsed;
134 Если (LastConfig.IsEmpty())
136   Вызывает State->Config.Reset(NewObject<UMetaHumanCalibrationGeneratorConfig>())
138 Иначе
140   Вызывает State->Config.Reset(UE::MetaHuman::Private::StringToConfig(LastConfig))
143 Вызывает State->Options.Reset(NewObject<UMetaHumanCalibrationGeneratorOptions>())
145 Вызывает Engine->Init(State->Config.Get())
147 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(OwningTab)
149 Объявляет — const TSharedRef<FWorkspaceItem> TargetSetsWorkspaceMenuCategory = TabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("CalibrationGeneratorWorkspaceMenuCategory", "Calibration Generator"));
151 Вызывает RegisterImageViewerTabSpawner(TabManager.ToSharedRef(), TargetSetsWorkspaceMenuCategory)
152 Вызывает RegisterOptionsTabSpawner(TabManager.ToSharedRef(), TargetSetsWorkspaceMenuCategory)
153 Вызывает RegisterConfigTabSpawner(TabManager.ToSharedRef(), TargetSetsWorkspaceMenuCategory)
155 Объявляет — const auto& PersistLayout = [](const TSharedRef<FTabManager::FLayout>& LayoutToSave) { FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, LayoutToSave); };
160 Вызывает TabManager->SetOnPersistLayout(FTabManager::FOnPersistLayout::CreateLambda(PersistLayout))
162 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("CalibrationGenerator") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetHideTabWell(false) ->SetSizeCoefficient(0.75) ->AddTab(UE::MetaHuman::Private::ImageViewerTabName, ETabState::OpenedTab) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.25) ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5) ->SetHideTabWell(false) ->AddTab(UE::MetaHuman::Private::ConfigTabName, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5) ->SetHideTabWell(false) ->AddTab(UE::MetaHuman::Private::OptionsTabName, ETabState::OpenedTab) ) ) );
196 Вызывает FMetaHumanCalibrationWindowCommands::Register()
198 Вызывает RegisterCommandHandlers()
200 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
201 Объявляет — UToolMenu* ToolbarMenu = ToolMenus->FindMenu(CalibrationMainMenuName);
202 Если (!ToolbarMenu)
205   Записывает в ToolbarMenu значение ToolMenus->RegisterMenu(CalibrationMainMenuName, NAME_None, EMultiBoxType::SlimHorizontalToolBar)
210 Вызывает check(ToolbarMenu)
212 Записывает в ToolbarMenu->bToolBarForceSmallIcons значение false
213 Записывает в ToolbarMenu->bToolBarIsFocusable значение false
215 Вызывает RegisterToolbar(ToolbarMenu)
216 Записывает в Toolbar значение GenerateToolbarWidget(ToolbarMenu)
218 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0, 0.0, 0.0, 4.0) [ Toolbar.ToSharedRef() ] + SVerticalBox::Slot() .FillHeight(1.0f) [ TabManager->RestoreFrom(Layout, OwningWindow).ToSharedRef() ] ]
234 Вызывает ResetState()
```

<a id="sym-484461"></a>

## SMetaHumanCalibrationGeneratorWindow::Construct::__anon882baa720102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 156 · function

```
SMetaHumanCalibrationGeneratorWindow::Construct::__anon882baa720102(const TSharedRef<FTabManager::FLayout>& LayoutToSave)
```

Лямбда AST · строки 156–158

```
155 Захват лямбды — []
157 Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, LayoutToSave)
```

<a id="sym-484462"></a>

## SMetaHumanCalibrationGeneratorWindow::ResetState

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 237 · function

```
void SMetaHumanCalibrationGeneratorWindow::ResetState()
```

AST · строки 237–245

```
239 Вызывает Engine->ConfigureCameras(CaptureData.Get())
241 Записывает в State->Options->AssetName значение GetDefaultAssetName()
242 Записывает в State->Options->PackagePath.Path значение GetDefaultPackagePath()
244 Вызывает OptionsTab->Refresh()
```

<a id="sym-484463"></a>

## SMetaHumanCalibrationGeneratorWindow::OnClose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 247 · function

```
void SMetaHumanCalibrationGeneratorWindow::OnClose()
```

AST · строки 247–252

```
249 Вызывает ImageViewer->OnClose()
251 Вызывает FMetaHumanCalibrationWindowCommands::Unregister()
```

<a id="sym-484464"></a>

## SMetaHumanCalibrationGeneratorWindow::GetDefaultPackagePath

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 254 · function

```
FString SMetaHumanCalibrationGeneratorWindow::GetDefaultPackagePath() const
```

AST · строки 254–258

```
256 Объявляет — const FString PackagePath = FPaths::GetPath(CaptureData->GetOuter()->GetName());
257 Возвращает PackagePath
```

<a id="sym-484465"></a>

## SMetaHumanCalibrationGeneratorWindow::GetDefaultAssetName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 260 · function

```
FString SMetaHumanCalibrationGeneratorWindow::GetDefaultAssetName() const
```

AST · строки 260–264

```
262 Объявляет — const FString AssetName = TEXT("CC_") + CaptureData->GetName();
263 Возвращает AssetName
```

<a id="sym-484466"></a>

## SMetaHumanCalibrationGeneratorWindow::OnFrameSelectionChanged

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 266 · function

```
void SMetaHumanCalibrationGeneratorWindow::OnFrameSelectionChanged(int32 InFrame)
```

Передаёт управление OptionsTab->Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 266–269

```
268 Вызывает OptionsTab->Refresh()
```

<a id="sym-484467"></a>

## SMetaHumanCalibrationGeneratorWindow::RegisterToolbar

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 271 · function

```
void SMetaHumanCalibrationGeneratorWindow::RegisterToolbar(UToolMenu * InToolbarMenu)
```

AST · строки 271–340

```
273 Объявляет — FMetaHumanCalibrationWindowCommands& Commands = FMetaHumanCalibrationWindowCommands::Get();
275 Объявляет — FToolMenuSection& ConfigSection = InToolbarMenu->AddSection(TEXT("Config"));
277 Вызывает ConfigSection.AddEntry(FToolMenuEntry::InitComboButton( "Config", FUIAction(), FNewToolMenuDelegate::CreateLambda([this](UToolMenu* InNewToolMenu) { FMetaHumanCalibrationWindowCommands& Commands = FMetaHumanCalibrationWindowCommands::Get(); FToolMenuSection& ConfigSection = InNewToolMenu->AddSection(TEXT("Config")); ConfigSection.AddEntry(FToolMenuEntry::InitMenuEntry( Commands.OpenConfig, Commands.OpenConfig->GetLabel(), Commands.OpenConfig->GetDescription(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "MainFrame.OpenCurrentProjectDirectory") )); ConfigSection.AddEntry(FToolMenuEntry::InitMenuEntry( Commands.SaveConfig, Commands.SaveConfig->GetLabel(), Commands.SaveConfig->GetDescription(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "MainFrame.AutoSaveImage") )); }), LOCTEXT("CalibrationGenerator_ConfigLabel", "Config"), LOCTEXT("CalibrationGenerator_ConfigTooltip", "Opens config commands"), FSlateIcon(FMetaHumanCalibrationStyle::Get().GetStyleSetName(), "MetaHumanCalibration.Generator.Config") ))
304 Вызывает ConfigSection.AddSeparator(NAME_None)
307 Объявляет — FToolMenuSection& ProcessSection = InToolbarMenu->AddSection(TEXT("Process"));
309 Вызывает ProcessSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.RunAutoFrameSelection, Commands.RunAutoFrameSelection->GetLabel(), Commands.RunAutoFrameSelection->GetDescription(), FSlateIcon(FMetaHumanCalibrationStyle::Get().GetStyleSetName(), "MetaHumanCalibration.Generator.AutoFrameSelection") ))
316 Вызывает ProcessSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.RunCalibration, Commands.RunCalibration->GetLabel(), Commands.RunCalibration->GetDescription(), FSlateIcon(FMetaHumanCalibrationStyle::Get().GetStyleSetName(), "MetaHumanCalibration.Generator.Run") ))
323 Вызывает ProcessSection.AddSeparator(NAME_None)
326 Если (FGlobalTabmanager::Get()->GetTabPermissionList()->PassesFilter("ProjectSettings"))
328   Объявляет — FToolMenuSection& SettingsSection = InToolbarMenu->AddSection(TEXT("Settings"));
330   Вызывает SettingsSection.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.OpenSettings, Commands.OpenSettings->GetLabel(), Commands.OpenSettings->GetDescription(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ProjectSettings.TabIcon") ))
337   Записывает в SettingsSection.Alignment значение EToolMenuSectionAlign::Last
```

<a id="sym-484468"></a>

## SMetaHumanCalibrationGeneratorWindow::RegisterToolbar::__anon882baa720202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 281 · function

```
SMetaHumanCalibrationGeneratorWindow::RegisterToolbar::__anon882baa720202(UToolMenu* InNewToolMenu)
```

Лямбда AST · строки 281–298

```
280 Захват лямбды — [this]
282 Объявляет — FMetaHumanCalibrationWindowCommands& Commands = FMetaHumanCalibrationWindowCommands::Get();
283 Объявляет — FToolMenuSection& ConfigSection = InNewToolMenu->AddSection(TEXT("Config"));
285 Вызывает ConfigSection.AddEntry(FToolMenuEntry::InitMenuEntry( Commands.OpenConfig, Commands.OpenConfig->GetLabel(), Commands.OpenConfig->GetDescription(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "MainFrame.OpenCurrentProjectDirectory") ))
292 Вызывает ConfigSection.AddEntry(FToolMenuEntry::InitMenuEntry( Commands.SaveConfig, Commands.SaveConfig->GetLabel(), Commands.SaveConfig->GetDescription(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "MainFrame.AutoSaveImage") ))
```

<a id="sym-484469"></a>

## SMetaHumanCalibrationGeneratorWindow::GenerateToolbarWidget

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 342 · function

```
TSharedPtr<SWidget> SMetaHumanCalibrationGeneratorWindow::GenerateToolbarWidget(UToolMenu * InToolbarMenu)
```

AST · строки 342–357

```
344 Объявляет — FToolMenuContext MenuContext(ToolkitUICommandList);
345 Объявляет — UMetaHumanCalibrationMenuContext* ContextObject = NewObject<UMetaHumanCalibrationMenuContext>();
346 Записывает в ContextObject->Widget значение SharedThis(this)
347 Вызывает MenuContext.AddObject(ContextObject)
349 Объявляет — UToolMenu* GeneratedMenu = UToolMenus::Get()->GenerateMenu(CalibrationMainMenuName, MenuContext);
351 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0) [ UToolMenus::Get()->GenerateWidget(GeneratedMenu) ]
```

<a id="sym-484470"></a>

## SMetaHumanCalibrationGeneratorWindow::RegisterCommandHandlers

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 359 · function

```
void SMetaHumanCalibrationGeneratorWindow::RegisterCommandHandlers()
```

AST · строки 359–378

```
361 Объявляет — FMetaHumanCalibrationWindowCommands& Commands = FMetaHumanCalibrationWindowCommands::Get();
363 Вызывает ToolkitUICommandList->MapAction(Commands.OpenConfig, FExecuteAction::CreateSP(this, &SMetaHumanCalibrationGeneratorWindow::OpenConfig), nullptr)
365 Вызывает ToolkitUICommandList->MapAction(Commands.SaveConfig, FExecuteAction::CreateSP(this, &SMetaHumanCalibrationGeneratorWindow::SaveConfig), nullptr)
368 Вызывает ToolkitUICommandList->MapAction(Commands.RunAutoFrameSelection, FExecuteAction::CreateSP(this, &SMetaHumanCalibrationGeneratorWindow::RunAutomaticFrameSelection), FCanExecuteAction::CreateSP(this, &SMetaHumanCalibrationGeneratorWindow::CanRunCalibration))
372 Вызывает ToolkitUICommandList->MapAction(Commands.RunCalibration, FExecuteAction::CreateSP(this, &SMetaHumanCalibrationGeneratorWindow::RunCalibration), FCanExecuteAction::CreateSP(this, &SMetaHumanCalibrationGeneratorWindow::CanRunCalibration))
376 Вызывает ToolkitUICommandList->MapAction(Commands.OpenSettings, FExecuteAction::CreateSP(this, &SMetaHumanCalibrationGeneratorWindow::OpenSettings), nullptr)
```

<a id="sym-484471"></a>

## SMetaHumanCalibrationGeneratorWindow::SetConfig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 380 · function

```
void SMetaHumanCalibrationGeneratorWindow::SetConfig(UMetaHumanCalibrationGeneratorConfig * InConfig)
```

AST · строки 380–397

```
382 Вызывает State->Config.Reset(InConfig)
384 Если (CaptureData)
386   Вызывает Engine->Reset(InConfig, CaptureData.Get())
388 Иначе
390   Вызывает Engine->Init(InConfig)
393 Если (ConfigTab)
395   Вызывает ConfigTab->Reset(InConfig)
```

<a id="sym-484472"></a>

## SMetaHumanCalibrationGeneratorWindow::OpenConfig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 399 · function

```
void SMetaHumanCalibrationGeneratorWindow::OpenConfig()
```

AST · строки 399–430

```
401 Объявляет — TArray<FString> OpenFileNames;
403 Объявляет — const FString FileDescription = TEXT("MetaHuman Calibration Generator Config");
404 Объявляет — const FString Extensions = TEXT("json");
405 Объявляет — const FString FileTypes = FString::Printf(TEXT("%s (*.%s)|*.%s"), *FileDescription, *Extensions, *Extensions);
407 Объявляет — const FString DefaultFile = TEXT("MetaHumanCalibrationConfig");
409 Объявляет — FString DefaultOpenPath = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_OPEN);
411 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
412 Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
413 Объявляет — const bool bFileSelected = DesktopPlatform->OpenFileDialog( ParentWindowWindowHandle, LOCTEXT("MetaHumanCalibrationOpenTitle", "Open").ToString(), DefaultOpenPath, DefaultFile, FileTypes, EFileDialogFlags::None, OpenFileNames);
422 Если (bFileSelected && OpenFileNames.Num() > 0)
424   Объявляет — UMetaHumanCalibrationGeneratorConfig* NewConfig = UE::MetaHuman::Private::OpenConfig(OpenFileNames[0]);
425   Если (NewConfig)
427     Вызывает SetConfig(NewConfig)
```

<a id="sym-484473"></a>

## SMetaHumanCalibrationGeneratorWindow::SaveConfig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 432 · function

```
void SMetaHumanCalibrationGeneratorWindow::SaveConfig()
```

AST · строки 432–458

```
434 Объявляет — const FString FileDescription = TEXT("MetaHuman Calibration Generator Config");
435 Объявляет — const FString Extensions = TEXT("json");
436 Объявляет — const FString FileTypes = FString::Printf(TEXT("%s (*.%s)|*.%s"), *FileDescription, *Extensions, *Extensions);
438 Объявляет — const FString DefaultFile = TEXT("MetaHumanCalibrationConfig");
440 Объявляет — TArray<FString> SaveFileNames;
442 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
443 Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
445 Объявляет — const bool bFileSelected = DesktopPlatform->SaveFileDialog( ParentWindowWindowHandle, LOCTEXT("MetaHumanCalibrationSaveAsTitle", "Save As").ToString(), FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_SAVE), DefaultFile, FileTypes, EFileDialogFlags::None, SaveFileNames);
454 Если (bFileSelected && SaveFileNames.Num() > 0)
456   Вызывает UE::MetaHuman::Private::SaveConfig(State->Config.Get(), SaveFileNames[0])
```

<a id="sym-484474"></a>

## SMetaHumanCalibrationGeneratorWindow::RunCalibration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 460 · function

```
void SMetaHumanCalibrationGeneratorWindow::RunCalibration()
```

AST · строки 460–507

```
462 Если (State->Options->SelectedFrames.IsEmpty())
464   Объявляет — FTextBuilder TextBuilder;
465   Вызывает TextBuilder.AppendLine(LOCTEXT("RunCalibration_NoFramesWarning", "No frames are currently selected for the calibration process."))
466   Вызывает TextBuilder.AppendLine()
467   Вызывает TextBuilder.AppendLine(LOCTEXT("RunCalibration_Question", "Do you want to run the Automatic Frame Selection?"))
469   Объявляет — EAppReturnType::Type Result = FMessageDialog::Open(EAppMsgCategory::Warning, EAppMsgType::YesNo, TextBuilder.ToText(), LOCTEXT("RunCalibration_WarningTitle", "No frames selected"));
473   Если (Result == EAppReturnType::Yes)
475     Вызывает RunAutomaticFrameSelection()
479 Если (State->Options->SelectedFrames.IsEmpty())
481   Завершает вызов без значения
484 Записывает в bIsProcessing значение true
486 Объявляет — auto Task = [WeakPtr = AsWeakSubobject<SMetaHumanCalibrationGeneratorWindow>(this)]() { TSharedPtr<SMetaHumanCalibrationGeneratorWindow> This = WeakPtr.Pin(); if (This) { bool bSuccess = This->Engine->Process(This->CaptureData.Get(), This->State->Options.Get()); UMetaHumanCalibrationGeneratorSettings* Settings = GetMutableDefault<UMetaHumanCalibrationGeneratorSettings>(); Settings->LastConfigUsed = UE::MetaHuman::Private::ConfigToString(This->State->Config.Get()); Settings->SaveConfig(); This->ShowCalibrationRMS(bSuccess); This->bIsProcessing = false; } };
505 Объявляет — using namespace UE::Tasks;
506 Вызывает Launch(UE_SOURCE_LOCATION, MoveTemp(Task), ETaskPriority::BackgroundNormal)
```

<a id="sym-484475"></a>

## SMetaHumanCalibrationGeneratorWindow::RunCalibration::__anon882baa720302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 487 · function

```
SMetaHumanCalibrationGeneratorWindow::RunCalibration::__anon882baa720302()
```

Лямбда AST · строки 487–503

```
486 Захват лямбды — [WeakPtr = AsWeakSubobject<SMetaHumanCalibrationGeneratorWindow>(this)]
488 Объявляет — TSharedPtr<SMetaHumanCalibrationGeneratorWindow> This = WeakPtr.Pin();
490 Если (This)
492   Объявляет — bool bSuccess = This->Engine->Process(This->CaptureData.Get(), This->State->Options.Get());
494   Объявляет — UMetaHumanCalibrationGeneratorSettings* Settings = GetMutableDefault<UMetaHumanCalibrationGeneratorSettings>();
496   Записывает в Settings->LastConfigUsed значение UE::MetaHuman::Private::ConfigToString(This->State->Config.Get())
497   Вызывает Settings->SaveConfig()
499   Вызывает This->ShowCalibrationRMS(bSuccess)
501   Записывает в This->bIsProcessing значение false
```

<a id="sym-484476"></a>

## SMetaHumanCalibrationGeneratorWindow::CanRunCalibration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 509 · function

```
bool SMetaHumanCalibrationGeneratorWindow::CanRunCalibration() const
```

Возвращает результат применения оператора ! к bIsProcessing.

AST · строки 509–512

```
511 Возвращает !bIsProcessing
```

<a id="sym-484477"></a>

## SMetaHumanCalibrationGeneratorWindow::ShowCalibrationRMS

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 514 · function

```
void SMetaHumanCalibrationGeneratorWindow::ShowCalibrationRMS(bool bInSuccess)
```

AST · строки 514–543

```
516 Вызывает ExecuteOnGameThread(TEXT("CalibrationSuccessDialog"), [WeakPtr = AsWeakSubobject<SMetaHumanCalibrationGeneratorWindow>(this), bInSuccess]() { TSharedPtr<SMetaHumanCalibrationGeneratorWindow> This = WeakPtr.Pin(); if (!This) { return; } if (bInSuccess) { FTextBuilder TextBuilder; TextBuilder.AppendLineFormat( LOCTEXT("SuccessfullCalibration", "Calibration process has completed with the RMS (Root Mean Squared) reprojection error of {0}."), This->Engine->GetLastRMSError()); FMessageDialog::Open(EAppMsgCategory::Success, EAppMsgType::Ok, TextBuilder.ToText()); } else { FTextBuilder TextBuilder; TextBuilder.AppendLineFormat( LOCTEXT("FailedCalibration", "Calibration process has failed to complete.\n\nReason: {0}."), FText::FromString(This->Engine->GetLastError())); FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, TextBuilder.ToText()); } })
```

<a id="sym-484478"></a>

## SMetaHumanCalibrationGeneratorWindow::ShowCalibrationRMS::__anon882baa720402

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 518 · function

```
SMetaHumanCalibrationGeneratorWindow::ShowCalibrationRMS::__anon882baa720402()
```

Лямбда AST · строки 518–542

```
517 Захват лямбды — [WeakPtr = AsWeakSubobject<SMetaHumanCalibrationGeneratorWindow>(this), bInSuccess]
519 Объявляет — TSharedPtr<SMetaHumanCalibrationGeneratorWindow> This = WeakPtr.Pin();
521 Если (!This)
523   Завершает вызов без значения
526 Если (bInSuccess)
528   Объявляет — FTextBuilder TextBuilder;
529   Вызывает TextBuilder.AppendLineFormat( LOCTEXT("SuccessfullCalibration", "Calibration process has completed with the RMS (Root Mean Squared) reprojection error of {0}."), This->Engine->GetLastRMSError())
532   Вызывает FMessageDialog::Open(EAppMsgCategory::Success, EAppMsgType::Ok, TextBuilder.ToText())
534 Иначе
536   Объявляет — FTextBuilder TextBuilder;
537   Вызывает TextBuilder.AppendLineFormat( LOCTEXT("FailedCalibration", "Calibration process has failed to complete.\n\nReason: {0}."), FText::FromString(This->Engine->GetLastError()))
540   Вызывает FMessageDialog::Open(EAppMsgCategory::Error, EAppMsgType::Ok, TextBuilder.ToText())
```

<a id="sym-484479"></a>

## SMetaHumanCalibrationGeneratorWindow::RunAutomaticFrameSelection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 545 · function

```
void SMetaHumanCalibrationGeneratorWindow::RunAutomaticFrameSelection()
```

AST с фрагментами · строки 545–743

```
547 Объявляет — using namespace UE::MetaHuman::Image;
548 Операция — using FDetectedFrame = FMetaHumanCalibrationPatternDetector::FDetectedFrame;
550 Объявляет — SMetaHumanCalibrationImageViewer::FPairArray FramePaths = ImageViewer->GetFramePaths();
552 Объявляет — const UMetaHumanCalibrationGeneratorSettings* Settings = GetDefault<UMetaHumanCalibrationGeneratorSettings>();
555 Объявляет — TArray<int32> FilteredFrameIndices;
557 Объявляет — TPair<TArray<FString>, TArray<FString>> FilteredFramePaths = FilterFramePaths(FramePaths, [&FilteredFrameIndices, SampleRate = Settings->AutomaticFrameSelectionSampleRate](int32 InFrame) { if (InFrame % SampleRate == 0) { FilteredFrameIndices.Add(InFrame); return true; } return false; });
569 Объявляет — SMetaHumanCalibrationImageViewer::FPairString CameraNames = ImageViewer->GetCameraNames();
570 Объявляет — SMetaHumanCalibrationImageViewer::FPairVector Dimensions = ImageViewer->GetFrameDimensions();
572 Объявляет — TArray<FMetaHumanCalibrationPatternDetector::FCameraInfo> Cameras;
573 Вызывает Cameras.Add({ CameraNames.Key, Dimensions.Key })
574 Вызывает Cameras.Add({ CameraNames.Value, Dimensions.Value })
576 Объявляет — FMetaHumanCalibrationPatternDetector::FPatternInfo PatternInfo = { .Width = State->Config->BoardPatternWidth - 1, .Height = State->Config->BoardPatternHeight - 1, .SquareSize = State->Config->BoardSquareSize };
583 Объявляет — FScopedSlowTask AutoFrameSelectionTask(FilteredFrameIndices.Num(), LOCTEXT("AutoFrameSelection_TaskMessage", "Running automatic frame selection process"));
584 Вызывает AutoFrameSelectionTask.MakeDialog(true)
586 Объявляет — TUniquePtr<FMetaHumanCalibrationPatternDetector> PatternDetector = FMetaHumanCalibrationPatternDetector::CreateFromNew(PatternInfo, Cameras, GetDefault<UMetaHumanCalibrationGeneratorSettings>()->ScaleFactor);
589 Операция — using FFramePaths = FMetaHumanCalibrationPatternDetector::FFramePaths;
591 Объявляет — using namespace UE::CaptureManager;
594 Объявляет — TMonitor<TArray<int32>> ScopedFrameIndicesMonitor(MoveTemp(FilteredFrameIndices));
596 Объявляет — auto FailureFrameProviderLambda = [&FramePaths, FilteredFramePaths, &ScopedFrameIndicesMonitor](const FFramePaths& InFailedPaths, int32 InTry) -> TOptional<FFramePaths> { int32 FirstCameraPathIndex = FramePaths.Key.IndexOfByKey(InFailedPaths.Key); int32 SecondCameraPathIndex = FramePaths.Value.IndexOfByKey(InFailedPaths.Value); check(FirstCameraPathIndex == SecondCameraPathIndex); int32 Index = FirstCameraPathIndex; if (Index == INDEX_NONE) { return {}; } const int32 PathIndex = Index + InTry; FString NewFirstCameraPath; FString NewSecondCameraPath; if (FramePaths.Key.IsValidIndex(PathIndex) && FramePaths.Value.IsValidIndex(PathIndex)) { NewFirstCameraPath = FramePaths.Key[PathIndex]; NewSecondCameraPath = FramePaths.Value[PathIndex]; } if (NewFirstCameraPath.IsEmpty() || NewSecondCameraPath.IsEmpty()) { return {}; } if (FilteredFramePaths.Key.Contains(NewFirstCameraPath) || FilteredFramePaths.Value.Contains(NewSecondCameraPath)) { return {}; } { TMonitor<TArray<int32>>::FHelper ScopeSelectedLock = ScopedFrameIndicesMonitor.Lock(); int32 IndexToFind = FirstCameraPathIndex + InTry - 1; int32 IndexOfChanged = ScopeSelectedLock->Find(IndexToFind); ScopeSelectedLock->operator[](IndexOfChanged) = PathIndex; } FMetaHumanCalibrationPatternDetector::FFramePaths NewFrame = { MoveTemp(NewFirstCameraPath), MoveTemp(NewSecondCameraPath) }; return NewFrame; };
646 Объявляет — std::atomic_int Progress = 0;
647 Объявляет — auto ProgressReporter = [&Progress](double) { ++Progress; };
652 Объявляет — UE::CaptureManager::FStopRequester StopRequest;
653 Объявляет — static constexpr int32 NumberOfThreads = 8;
654 Вызывает PatternDetector->SetMaximumNumberOfThreads(NumberOfThreads)
655 Вызывает PatternDetector->SetOnProgressReporter(FMetaHumanCalibrationPatternDetector::FProgressReporter::CreateLambda(MoveTemp(ProgressReporter)))
656 Вызывает PatternDetector->SetStopToken(StopRequest.CreateToken())
658 Объявляет — TPromise<FMetaHumanCalibrationPatternDetector::FDetectedFrames> Promise;
659 Объявляет — TFuture<FMetaHumanCalibrationPatternDetector::FDetectedFrames> Future = Promise.GetFuture();
660 Объявляет — auto Task = [this, CameraNames = MoveTemp(CameraNames), FilteredFramePaths = MoveTemp(FilteredFramePaths), FailureFrameProviderLambda = MoveTemp(FailureFrameProviderLambda), PatternDetector = MoveTemp(PatternDetector), &Promise]() mutable { FMetaHumanCalibrationPatternDetector::FDetectedFrames DetectedFramesFromPattern = PatternDetector->DetectPatterns(CameraNames, FilteredFramePaths, State->Options->SharpnessThreshold, FMetaHumanCalibrationPatternDetector::FOnFailureFrameProvider::CreateLambda(MoveTemp(FailureFrameProviderLambda))); Promise.SetValue(MoveTemp(DetectedFramesFromPattern)); };
676 Объявляет — using namespace UE::Tasks;
677 Вызывает Launch(UE_SOURCE_LOCATION, MoveTemp(Task), ETaskPriority::BackgroundNormal)
679 Цикл с условием — while (!Future.WaitFor(FTimespan::FromMilliseconds(50)))
681   Если (AutoFrameSelectionTask.ShouldCancel())
683     Вызывает StopRequest.RequestStop()
684     Выходит из ближайшего цикла или switch — break;
687   Объявляет — int32 CurrentProgress = Progress.exchange(0);
688   Вызывает AutoFrameSelectionTask.EnterProgressFrame(CurrentProgress)
691 Объявляет — FMetaHumanCalibrationPatternDetector::FDetectedFrames DetectedFramesFromPattern = Future.Get();
694 Вызывает AutoFrameSelectionTask.EnterProgressFrame(Progress.load())
696 Если (StopRequest.IsStopRequested())
698   Завершает вызов без значения
702 Записывает в FilteredFrameIndices значение ScopedFrameIndicesMonitor.Claim()
704 Объявляет — TMap<int32, FDetectedFrame> DetectedFrames;
705 Перебор — for (const auto& [Index, DetectedFrame] : DetectedFramesFromPattern)
707   Вызывает DetectedFrames.Add(FilteredFrameIndices[Index], DetectedFrame)
710 Объявляет — TPair<FBox2D, FBox2D> AreaOfInterest = { State->Options->AreaOfInterestsForCameras[0].GetBox2D(), State->Options->AreaOfInterestsForCameras[1].GetBox2D() };
715 Объявляет — FMetaHumanCalibrationAutoFrameSelection AutoFrameSelector(ImageViewer->GetCameraNames(), ImageViewer->GetFrameDimensions(), MoveTemp(AreaOfInterest));
719 Объявляет — TArray<int32> SelectedFrames = AutoFrameSelector.RunSelection(PatternInfo, DetectedFrames);
720 Вызывает SelectedFrames.Sort()
722 Перебор — for (int32 FrameIndex : SelectedFrames)
724   Вызывает ImageViewer->SetDetectedPointsForFrame(FrameIndex, DetectedFrames[FrameIndex])
727 Объявляет — const int32 NumberOfSelectedFrames = SelectedFrames.Num();
729 Если (NumberOfSelectedFrames < Settings->TargetNumberOfFrames)
731   Объявляет — FTextBuilder TextBuilder;
732   Вызывает TextBuilder.AppendLineFormat( LOCTEXT("InsufficientNumberOfFrames", "The number of frames ({0}) selected after automatic frame selection is lower than the specified Target Frames threshold of ({1})."), NumberOfSelectedFrames, Settings->TargetNumberOfFrames)
736   Вызывает TextBuilder.AppendLine()
737   Вызывает TextBuilder.AppendLine(LOCTEXT("InsufficientNumberOfFramesAdvice", "Consider manually adding additional frames or decreasing the automatic frame selection sample rate"))
739   Вызывает FMessageDialog::Open(EAppMsgType::Ok, TextBuilder.ToText())
742 Записывает в State->Options->SelectedFrames значение MoveTemp(SelectedFrames)
```

<a id="sym-484480"></a>

## SMetaHumanCalibrationGeneratorWindow::RunAutomaticFrameSelection::__anon882baa720502

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 559 · function

```
SMetaHumanCalibrationGeneratorWindow::RunAutomaticFrameSelection::__anon882baa720502(int32 InFrame)
```

Лямбда AST · строки 559–567

```
558 Захват лямбды — [&FilteredFrameIndices, SampleRate = Settings->AutomaticFrameSelectionSampleRate]
560 Если (InFrame % SampleRate == 0)
562   Вызывает FilteredFrameIndices.Add(InFrame)
563   Возвращает true
566 Возвращает false
```

<a id="sym-484481"></a>

## SMetaHumanCalibrationGeneratorWindow::RunAutomaticFrameSelection::__anon882baa720602

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 598 · function

```
TOptional<FFramePaths> SMetaHumanCalibrationGeneratorWindow::RunAutomaticFrameSelection::__anon882baa720602(const FFramePaths& InFailedPaths, int32 InTry)
```

Лямбда AST с фрагментами · строки 598–644

```
597 Захват лямбды — [&FramePaths, FilteredFramePaths, &ScopedFrameIndicesMonitor]
599 Объявляет — int32 FirstCameraPathIndex = FramePaths.Key.IndexOfByKey(InFailedPaths.Key);
600 Объявляет — int32 SecondCameraPathIndex = FramePaths.Value.IndexOfByKey(InFailedPaths.Value);
602 Вызывает check(FirstCameraPathIndex == SecondCameraPathIndex)
604 Объявляет — int32 Index = FirstCameraPathIndex;
606 Если (Index == INDEX_NONE)
608   Возвращает {}
611 Объявляет — const int32 PathIndex = Index + InTry;
613 Объявляет — FString NewFirstCameraPath;
614 Объявляет — FString NewSecondCameraPath;
616 Если (FramePaths.Key.IsValidIndex(PathIndex) && FramePaths.Value.IsValidIndex(PathIndex))
618   Записывает в NewFirstCameraPath значение FramePaths.Key[PathIndex]
619   Записывает в NewSecondCameraPath значение FramePaths.Value[PathIndex]
622 Если (NewFirstCameraPath.IsEmpty() || NewSecondCameraPath.IsEmpty())
624   Возвращает {}
627 Если (FilteredFramePaths.Key.Contains(NewFirstCameraPath) || FilteredFramePaths.Value.Contains(NewSecondCameraPath))
630   Возвращает {}
634 Объявляет — TMonitor<TArray<int32>>::FHelper ScopeSelectedLock = ScopedFrameIndicesMonitor.Lock();
636 Объявляет — int32 IndexToFind = FirstCameraPathIndex + InTry - 1;
638 Объявляет — int32 IndexOfChanged = ScopeSelectedLock->Find(IndexToFind);
639 Записывает в ScopeSelectedLock->operator[](IndexOfChanged) значение PathIndex
642 Объявляет — FMetaHumanCalibrationPatternDetector::FFramePaths NewFrame = { MoveTemp(NewFirstCameraPath), MoveTemp(NewSecondCameraPath) };
643 Возвращает NewFrame
```

<a id="sym-484482"></a>

## SMetaHumanCalibrationGeneratorWindow::RunAutomaticFrameSelection::__anon882baa720702

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 648 · function

```
SMetaHumanCalibrationGeneratorWindow::RunAutomaticFrameSelection::__anon882baa720702(double)
```

Лямбда AST · строки 648–650

```
647 Захват лямбды — [&Progress]
649 Операция — ++Progress
```

<a id="sym-484483"></a>

## SMetaHumanCalibrationGeneratorWindow::RunAutomaticFrameSelection::__anon882baa720802

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 666 · function

```
SMetaHumanCalibrationGeneratorWindow::RunAutomaticFrameSelection::__anon882baa720802()
```

Лямбда AST · строки 666–674

```
660 Захват лямбды — [this, CameraNames = MoveTemp(CameraNames), FilteredFramePaths = MoveTemp(FilteredFramePaths), FailureFrameProviderLambda = MoveTemp(FailureFrameProviderLambda), PatternDetector = MoveTemp(PatternDetector), &Promise]
667 Объявляет — FMetaHumanCalibrationPatternDetector::FDetectedFrames DetectedFramesFromPattern = PatternDetector->DetectPatterns(CameraNames, FilteredFramePaths, State->Options->SharpnessThreshold, FMetaHumanCalibrationPatternDetector::FOnFailureFrameProvider::CreateLambda(MoveTemp(FailureFrameProviderLambda)));
673 Вызывает Promise.SetValue(MoveTemp(DetectedFramesFromPattern))
```

<a id="sym-484484"></a>

## SMetaHumanCalibrationGeneratorWindow::OpenSettings

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 745 · function

```
void SMetaHumanCalibrationGeneratorWindow::OpenSettings()
```

AST · строки 745–749

```
747 Объявляет — ISettingsModule& SettingsModule = FModuleManager::GetModuleChecked<ISettingsModule>("Settings");
748 Вызывает SettingsModule.ShowViewer("Project", "Plugins", "MetaHuman Calibration Generator")
```

<a id="sym-484485"></a>

## SMetaHumanCalibrationGeneratorWindow::DetectForFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 752 · function

```
FMetaHumanCalibrationPatternDetector::FDetectedFrame SMetaHumanCalibrationGeneratorWindow::DetectForFrame(int32 InFrame)
```

AST · строки 752–781

```
755 Объявляет — FMetaHumanCalibrationPatternDetector::FPatternInfo PatternInfo = { .Width = State->Config->BoardPatternWidth - 1, .Height = State->Config->BoardPatternHeight - 1, .SquareSize = State->Config->BoardSquareSize };
762 Объявляет — SMetaHumanCalibrationImageViewer::FPairString CameraNames = ImageViewer->GetCameraNames();
763 Объявляет — SMetaHumanCalibrationImageViewer::FPairVector Dimensions = ImageViewer->GetFrameDimensions();
765 Объявляет — TArray<FMetaHumanCalibrationPatternDetector::FCameraInfo> Cameras;
766 Вызывает Cameras.Add({ CameraNames.Key, Dimensions.Key })
767 Вызывает Cameras.Add({ CameraNames.Value, Dimensions.Value})
769 Объявляет — TUniquePtr<FMetaHumanCalibrationPatternDetector> PatternDetector = FMetaHumanCalibrationPatternDetector::CreateFromNew(PatternInfo, Cameras, GetDefault<UMetaHumanCalibrationGeneratorSettings>()->ScaleFactor);
772 Объявляет — TOptional<FMetaHumanCalibrationPatternDetector::FDetectedFrame> FrameOpt = PatternDetector->DetectPattern(CameraNames, ImageViewer->GetFramePath(InFrame), State->Options->SharpnessThreshold);
775 Если (FrameOpt.IsSet())
777   Возвращает FrameOpt.GetValue()
780 Возвращает FMetaHumanCalibrationPatternDetector::FDetectedFrame()
```

<a id="sym-484486"></a>

## SMetaHumanCalibrationGeneratorWindow::DetectForFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 784 · function

```
FMetaHumanCalibrationPatternDetector::FDetectedFrame SMetaHumanCalibrationGeneratorWindow::DetectForFrame(const TArray<FMetaHumanCalibrationPatternDetector::FCameraInfo> & InCameras,const TPair<FString,FString> & InPath)
```

AST · строки 784–811

```
786 Объявляет — FMetaHumanCalibrationPatternDetector::FPatternInfo PatternInfo = { .Width = State->Config->BoardPatternWidth - 1, .Height = State->Config->BoardPatternHeight - 1, .SquareSize = State->Config->BoardSquareSize };
793 Объявляет — TUniquePtr<FMetaHumanCalibrationPatternDetector> PatternDetector = FMetaHumanCalibrationPatternDetector::CreateFromNew(PatternInfo, InCameras, GetDefault<UMetaHumanCalibrationGeneratorSettings>()->ScaleFactor);
796 Вызывает check(InCameras.Num() == 2)
798 Объявляет — TPair<FString, FString> CameraNames;
799 Записывает в CameraNames.Key значение InCameras[0].Name
800 Записывает в CameraNames.Value значение InCameras[1].Name
802 Объявляет — TOptional< FMetaHumanCalibrationPatternDetector::FDetectedFrame> FrameOpt = PatternDetector->DetectPattern(CameraNames, InPath, State->Options->SharpnessThreshold);
805 Если (FrameOpt.IsSet())
807   Возвращает FrameOpt.GetValue()
810 Возвращает FMetaHumanCalibrationPatternDetector::FDetectedFrame()
```

<a id="sym-484487"></a>

## SMetaHumanCalibrationGeneratorWindow::OnDetailsPropertyChanged

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 813 · function

```
void SMetaHumanCalibrationGeneratorWindow::OnDetailsPropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 813–822

```
815 Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMetaHumanCalibrationGeneratorConfig, BoardPatternWidth) || InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMetaHumanCalibrationGeneratorConfig, BoardPatternHeight) || InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMetaHumanCalibrationGeneratorConfig, BoardSquareSize))
819   Вызывает Engine->Reset(State->Config.Get(), CaptureData.Get())
820   Вызывает ImageViewer->ResetState()
```

<a id="sym-484488"></a>

## SMetaHumanCalibrationGeneratorWindow::RegisterImageViewerTabSpawner

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 824 · function

```
void SMetaHumanCalibrationGeneratorWindow::RegisterImageViewerTabSpawner(TSharedRef<FTabManager> InTabManager,const TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

AST · строки 824–853

```
826 Объявляет — const auto& ImageViewerTabSpawner = [this](const FSpawnTabArgs& SpawnTabArgs) -> TSharedRef<SDockTab> { const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("ImageViewerTabLabel", "Image Viewer")) .CanEverClose(false) .OnCanCloseTab_Lambda([]() { return false; }); ImageViewer = SNew(SMetaHumanCalibrationImageViewer, SpawnTabArgs.GetOwnerWindow(), DockTab) .FootageCaptureData(CaptureData.Get()) .State(State.ToWeakPtr()) .FrameSelected(this, &SMetaHumanCalibrationGeneratorWindow::OnFrameSelectionChanged) .DetectForFrame(this, &SMetaHumanCalibrationGeneratorWindow::DetectForFrame); DockTab->SetContent( ImageViewer.ToSharedRef() ); return DockTab; };
849 Объявляет — FTabSpawnerEntry& TabSpawnerEntry = InTabManager->RegisterTabSpawner(UE::MetaHuman::Private::ImageViewerTabName, FOnSpawnTab::CreateLambda(ImageViewerTabSpawner)) .SetDisplayName(LOCTEXT("ImageViewerTabSpawner", "Image Viewer"));
852 Вызывает InWorkspaceItem->AddItem(TabSpawnerEntry.AsShared())
```

<a id="sym-484489"></a>

## SMetaHumanCalibrationGeneratorWindow::RegisterImageViewerTabSpawner::__anon882baa720902

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 827 · function

```
TSharedRef<SDockTab> SMetaHumanCalibrationGeneratorWindow::RegisterImageViewerTabSpawner::__anon882baa720902(const FSpawnTabArgs& SpawnTabArgs)
```

Лямбда AST · строки 827–847

```
826 Захват лямбды — [this]
828 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("ImageViewerTabLabel", "Image Viewer")) .CanEverClose(false) .OnCanCloseTab_Lambda([]() { return false; });
836 Записывает в ImageViewer значение SNew(SMetaHumanCalibrationImageViewer, SpawnTabArgs.GetOwnerWindow(), DockTab) .FootageCaptureData(CaptureData.Get()) .State(State.ToWeakPtr()) .FrameSelected(this, &SMetaHumanCalibrationGeneratorWindow::OnFrameSelectionChanged) .DetectForFrame(this, &SMetaHumanCalibrationGeneratorWindow::DetectForFrame)
842 Вызывает DockTab->SetContent( ImageViewer.ToSharedRef() )
846 Возвращает DockTab
```

<a id="sym-484490"></a>

## SMetaHumanCalibrationGeneratorWindow::RegisterImageViewerTabSpawner::__anon882baa720902::__anon882baa720a02

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 832 · function

```
SMetaHumanCalibrationGeneratorWindow::RegisterImageViewerTabSpawner::__anon882baa720902::__anon882baa720a02()
```

Лямбда AST · строки 832–834

```
831 Захват лямбды — []
833 Возвращает false
```

<a id="sym-484491"></a>

## SMetaHumanCalibrationGeneratorWindow::RegisterOptionsTabSpawner

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 855 · function

```
void SMetaHumanCalibrationGeneratorWindow::RegisterOptionsTabSpawner(TSharedRef<FTabManager> InTabManager,const TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

AST · строки 855–881

```
857 Объявляет — const auto& OptionsTabSpawner = [this](const FSpawnTabArgs& SpawnTabArgs) -> TSharedRef<SDockTab> { const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("OptionsTabLabel", "Options")) .CanEverClose(false) .OnCanCloseTab_Lambda([]() { return false; }); OptionsTab = SNew(SMetaHumanCalibrationOptionsWidget) .Object(State->Options.Get()); DockTab->SetContent( OptionsTab.ToSharedRef() ); return DockTab; };
877 Объявляет — FTabSpawnerEntry& TabSpawnerEntry = InTabManager->RegisterTabSpawner(UE::MetaHuman::Private::OptionsTabName, FOnSpawnTab::CreateLambda(OptionsTabSpawner)) .SetDisplayName(LOCTEXT("OptionsTabSpawner", "Options"));
880 Вызывает InWorkspaceItem->AddItem(TabSpawnerEntry.AsShared())
```

<a id="sym-484492"></a>

## SMetaHumanCalibrationGeneratorWindow::RegisterOptionsTabSpawner::__anon882baa720b02

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 858 · function

```
TSharedRef<SDockTab> SMetaHumanCalibrationGeneratorWindow::RegisterOptionsTabSpawner::__anon882baa720b02(const FSpawnTabArgs& SpawnTabArgs)
```

Лямбда AST · строки 858–875

```
857 Захват лямбды — [this]
859 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("OptionsTabLabel", "Options")) .CanEverClose(false) .OnCanCloseTab_Lambda([]() { return false; });
867 Записывает в OptionsTab значение SNew(SMetaHumanCalibrationOptionsWidget) .Object(State->Options.Get())
870 Вызывает DockTab->SetContent( OptionsTab.ToSharedRef() )
874 Возвращает DockTab
```

<a id="sym-484493"></a>

## SMetaHumanCalibrationGeneratorWindow::RegisterOptionsTabSpawner::__anon882baa720b02::__anon882baa720c02

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 863 · function

```
SMetaHumanCalibrationGeneratorWindow::RegisterOptionsTabSpawner::__anon882baa720b02::__anon882baa720c02()
```

Лямбда AST · строки 863–865

```
862 Захват лямбды — []
864 Возвращает false
```

<a id="sym-484494"></a>

## SMetaHumanCalibrationGeneratorWindow::RegisterConfigTabSpawner

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 883 · function

```
void SMetaHumanCalibrationGeneratorWindow::RegisterConfigTabSpawner(TSharedRef<FTabManager> InTabManager,const TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

AST · строки 883–910

```
885 Объявляет — const auto& ConfigTabSpawner = [this](const FSpawnTabArgs& SpawnTabArgs) -> TSharedRef<SDockTab> { const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("ConfigTabLabel", "Config")) .CanEverClose(false) .OnCanCloseTab_Lambda([]() { return false; }); ConfigTab = SNew(SMetaHumanCalibrationConfigWidget) .Object(State->Config.Get()) .OnObjectChanged(this, &SMetaHumanCalibrationGeneratorWindow::OnDetailsPropertyChanged); DockTab->SetContent( ConfigTab.ToSharedRef() ); return DockTab; };
906 Объявляет — FTabSpawnerEntry& TabSpawnerEntry = InTabManager->RegisterTabSpawner(UE::MetaHuman::Private::ConfigTabName, FOnSpawnTab::CreateLambda(ConfigTabSpawner)) .SetDisplayName(LOCTEXT("ConfigTabSpawner", "Config"));
909 Вызывает InWorkspaceItem->AddItem(TabSpawnerEntry.AsShared())
```

<a id="sym-484495"></a>

## SMetaHumanCalibrationGeneratorWindow::RegisterConfigTabSpawner::__anon882baa720d02

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 886 · function

```
TSharedRef<SDockTab> SMetaHumanCalibrationGeneratorWindow::RegisterConfigTabSpawner::__anon882baa720d02(const FSpawnTabArgs& SpawnTabArgs)
```

Лямбда AST · строки 886–904

```
885 Захват лямбды — [this]
887 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("ConfigTabLabel", "Config")) .CanEverClose(false) .OnCanCloseTab_Lambda([]() { return false; });
895 Записывает в ConfigTab значение SNew(SMetaHumanCalibrationConfigWidget) .Object(State->Config.Get()) .OnObjectChanged(this, &SMetaHumanCalibrationGeneratorWindow::OnDetailsPropertyChanged)
899 Вызывает DockTab->SetContent( ConfigTab.ToSharedRef() )
903 Возвращает DockTab
```

<a id="sym-484496"></a>

## SMetaHumanCalibrationGeneratorWindow::RegisterConfigTabSpawner::__anon882baa720d02::__anon882baa720e02

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 891 · function

```
SMetaHumanCalibrationGeneratorWindow::RegisterConfigTabSpawner::__anon882baa720d02::__anon882baa720e02()
```

Лямбда AST · строки 891–893

```
890 Захват лямбды — []
892 Возвращает false
```

<a id="sym-484497"></a>

## SMetaHumanCalibrationGeneratorWindow::OnKeyDown

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 912 · function

```
FReply SMetaHumanCalibrationGeneratorWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 912–940

```
914 Если (InKeyEvent.IsShiftDown())
916   Объявляет — double Step = FMath::IsNearlyZero(CaptureData->Metadata.FrameRate) ? 60.0 : CaptureData->Metadata.FrameRate;
918   Если (InKeyEvent.GetKey() == EKeys::A)
920     Вызывает ImageViewer->PreviousFrame(Step)
922   Иначе
922     Если (InKeyEvent.GetKey() == EKeys::D)
924       Вызывает ImageViewer->NextFrame(Step)
927 Иначе
929   Если (InKeyEvent.GetKey() == EKeys::A)
931     Вызывает ImageViewer->PreviousFrame()
933   Иначе
933     Если (InKeyEvent.GetKey() == EKeys::D)
935       Вызывает ImageViewer->NextFrame()
939 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-484498"></a>

## SMetaHumanCalibrationGeneratorWindow::OnKeyUp

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.cpp, строка 942 · function

```
FReply SMetaHumanCalibrationGeneratorWindow::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 942–954

```
944 Если (InKeyEvent.GetKey() == EKeys::SpaceBar)
946   Вызывает ImageViewer->SelectCurrentFrame()
948 Иначе
948   Если (InKeyEvent.GetKey() == EKeys::F)
950     Вызывает ImageViewer->ResetView()
953 Возвращает SCompoundWidget::OnKeyUp(MyGeometry, InKeyEvent)
```

<a id="sym-484499"></a>

## FMetaHumanCalibrationWindowCommands::FMetaHumanCalibrationWindowCommands

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 33 · function

```
FMetaHumanCalibrationWindowCommands::FMetaHumanCalibrationWindowCommands()
```

AST · строки 33–40

```
34 Инициализирует — : TCommands<FMetaHumanCalibrationWindowCommands>( "MetaHumanCalibration", NSLOCTEXT("Contexts", "MetaHumanCalibration", "MetaHuman Calibration"), NAME_None, FAppStyle::GetAppStyleSetName() )
39 Пустое тело функции.
```

<a id="sym-484500"></a>

## FMetaHumanCalibrationWindowCommands::RegisterCommands

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 45 · function

```
void FMetaHumanCalibrationWindowCommands::RegisterCommands()
```

AST · строки 45–54

```
47 Вызывает UI_COMMAND(OpenConfig, "Open Config", "Open an existing config", EUserInterfaceActionType::Button, FInputChord())
48 Вызывает UI_COMMAND(SaveConfig, "Save Config", "Save config", EUserInterfaceActionType::Button, FInputChord())
50 Вызывает UI_COMMAND(RunCalibration, "Run Calibration", "Runs the calibration process", EUserInterfaceActionType::Button, FInputChord())
51 Вызывает UI_COMMAND(RunAutoFrameSelection, "Run Auto Frame Selection", "Runs the automatic frame selection", EUserInterfaceActionType::Button, FInputChord())
53 Вызывает UI_COMMAND(OpenSettings, "Project Settings", "Opens project settings for the calibration generator", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-484501"></a>

## SMetaHumanCalibrationGeneratorWindow::SMetaHumanCalibrationGeneratorWindow

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 91 · prototype

```
SMetaHumanCalibrationGeneratorWindow::SMetaHumanCalibrationGeneratorWindow()
```

[Разбор связанной реализации](symbols-0485.md#sym-484459)

<a id="sym-484502"></a>

## SMetaHumanCalibrationGeneratorWindow::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 93 · function

```
SMetaHumanCalibrationGeneratorWindow::SLATE_BEGIN_ARGS(SMetaHumanCalibrationGeneratorWindow)
```

AST · строки 93–96

```
94 Инициализирует — : _CaptureData(nullptr)
95 Пустое тело функции.
```

<a id="sym-484503"></a>

## SMetaHumanCalibrationGeneratorWindow::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 98 · prototype

```
SMetaHumanCalibrationGeneratorWindow::SLATE_ARGUMENT(UFootageCaptureData *,CaptureData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-484504"></a>

## SMetaHumanCalibrationGeneratorWindow::OnClose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 104 · prototype

```
void SMetaHumanCalibrationGeneratorWindow::OnClose()
```

[Разбор связанной реализации](symbols-0485.md#sym-484463)

<a id="sym-484505"></a>

## SMetaHumanCalibrationGeneratorWindow::ResetState

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 107 · prototype

```
void SMetaHumanCalibrationGeneratorWindow::ResetState()
```

[Разбор связанной реализации](symbols-0485.md#sym-484462)

<a id="sym-484506"></a>

## SMetaHumanCalibrationGeneratorWindow::GetDefaultPackagePath

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 109 · prototype

```
FString SMetaHumanCalibrationGeneratorWindow::GetDefaultPackagePath() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484464)

<a id="sym-484507"></a>

## SMetaHumanCalibrationGeneratorWindow::GetDefaultAssetName

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 110 · prototype

```
FString SMetaHumanCalibrationGeneratorWindow::GetDefaultAssetName() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484465)

<a id="sym-484508"></a>

## SMetaHumanCalibrationGeneratorWindow::OnFrameSelectionChanged

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 111 · prototype

```
void SMetaHumanCalibrationGeneratorWindow::OnFrameSelectionChanged(int32 InFrame)
```

[Разбор связанной реализации](symbols-0485.md#sym-484466)

<a id="sym-484509"></a>

## SMetaHumanCalibrationGeneratorWindow::RegisterToolbar

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 113 · prototype

```
void SMetaHumanCalibrationGeneratorWindow::RegisterToolbar(class UToolMenu * InToolbarMenu)
```

[Разбор связанной реализации](symbols-0485.md#sym-484467)

<a id="sym-484510"></a>

## SMetaHumanCalibrationGeneratorWindow::GenerateToolbarWidget

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 114 · prototype

```
TSharedPtr<SWidget> SMetaHumanCalibrationGeneratorWindow::GenerateToolbarWidget(class UToolMenu * InToolbarMenu)
```

[Разбор связанной реализации](symbols-0485.md#sym-484469)

<a id="sym-484511"></a>

## SMetaHumanCalibrationGeneratorWindow::RegisterCommandHandlers

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 115 · prototype

```
void SMetaHumanCalibrationGeneratorWindow::RegisterCommandHandlers()
```

[Разбор связанной реализации](symbols-0485.md#sym-484470)

<a id="sym-484512"></a>

## SMetaHumanCalibrationGeneratorWindow::SetConfig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 117 · prototype

```
void SMetaHumanCalibrationGeneratorWindow::SetConfig(UMetaHumanCalibrationGeneratorConfig * InConfig)
```

[Разбор связанной реализации](symbols-0485.md#sym-484471)

<a id="sym-484513"></a>

## SMetaHumanCalibrationGeneratorWindow::OpenConfig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 118 · prototype

```
void SMetaHumanCalibrationGeneratorWindow::OpenConfig()
```

[Разбор связанной реализации](symbols-0485.md#sym-484472)

<a id="sym-484514"></a>

## SMetaHumanCalibrationGeneratorWindow::SaveConfig

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 119 · prototype

```
void SMetaHumanCalibrationGeneratorWindow::SaveConfig()
```

[Разбор связанной реализации](symbols-0485.md#sym-484473)

<a id="sym-484515"></a>

## SMetaHumanCalibrationGeneratorWindow::RunCalibration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 120 · prototype

```
void SMetaHumanCalibrationGeneratorWindow::RunCalibration()
```

[Разбор связанной реализации](symbols-0485.md#sym-484474)

<a id="sym-484516"></a>

## SMetaHumanCalibrationGeneratorWindow::CanRunCalibration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 121 · prototype

```
bool SMetaHumanCalibrationGeneratorWindow::CanRunCalibration() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484476)

<a id="sym-484517"></a>

## SMetaHumanCalibrationGeneratorWindow::ShowCalibrationRMS

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 122 · prototype

```
void SMetaHumanCalibrationGeneratorWindow::ShowCalibrationRMS(bool bInSuccess)
```

[Разбор связанной реализации](symbols-0485.md#sym-484477)

<a id="sym-484518"></a>

## SMetaHumanCalibrationGeneratorWindow::RunAutomaticFrameSelection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 123 · prototype

```
void SMetaHumanCalibrationGeneratorWindow::RunAutomaticFrameSelection()
```

[Разбор связанной реализации](symbols-0485.md#sym-484479)

<a id="sym-484519"></a>

## SMetaHumanCalibrationGeneratorWindow::OpenSettings

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 124 · prototype

```
void SMetaHumanCalibrationGeneratorWindow::OpenSettings()
```

[Разбор связанной реализации](symbols-0485.md#sym-484484)

<a id="sym-484520"></a>

## SMetaHumanCalibrationGeneratorWindow::DetectForFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 126 · prototype

```
FMetaHumanCalibrationPatternDetector::FDetectedFrame SMetaHumanCalibrationGeneratorWindow::DetectForFrame(int32 InFrame)
```

[Разбор связанной реализации](symbols-0485.md#sym-484485)

<a id="sym-484521"></a>

## SMetaHumanCalibrationGeneratorWindow::DetectForFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 127 · prototype

```
FMetaHumanCalibrationPatternDetector::FDetectedFrame SMetaHumanCalibrationGeneratorWindow::DetectForFrame(const TArray<FMetaHumanCalibrationPatternDetector::FCameraInfo> & InCameras,const TPair<FString,FString> & InPath)
```

[Разбор связанной реализации](symbols-0485.md#sym-484486)

<a id="sym-484522"></a>

## SMetaHumanCalibrationGeneratorWindow::OnDetailsPropertyChanged

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 130 · prototype

```
void SMetaHumanCalibrationGeneratorWindow::OnDetailsPropertyChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0485.md#sym-484487)

<a id="sym-484523"></a>

## SMetaHumanCalibrationGeneratorWindow::RegisterImageViewerTabSpawner

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 132 · prototype

```
void SMetaHumanCalibrationGeneratorWindow::RegisterImageViewerTabSpawner(TSharedRef<FTabManager> InTabManager,const TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

[Разбор связанной реализации](symbols-0485.md#sym-484488)

<a id="sym-484524"></a>

## SMetaHumanCalibrationGeneratorWindow::RegisterOptionsTabSpawner

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 133 · prototype

```
void SMetaHumanCalibrationGeneratorWindow::RegisterOptionsTabSpawner(TSharedRef<FTabManager> InTabManager,const TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

[Разбор связанной реализации](symbols-0485.md#sym-484491)

<a id="sym-484525"></a>

## SMetaHumanCalibrationGeneratorWindow::RegisterConfigTabSpawner

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 134 · prototype

```
void SMetaHumanCalibrationGeneratorWindow::RegisterConfigTabSpawner(TSharedRef<FTabManager> InTabManager,const TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

[Разбор связанной реализации](symbols-0485.md#sym-484494)

<a id="sym-484526"></a>

## SMetaHumanCalibrationGeneratorWindow::OnKeyDown

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 136 · prototype

```
FReply SMetaHumanCalibrationGeneratorWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0485.md#sym-484497)

<a id="sym-484527"></a>

## SMetaHumanCalibrationGeneratorWindow::OnKeyUp

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationGeneratorWindow.h, строка 137 · prototype

```
FReply SMetaHumanCalibrationGeneratorWindow::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0485.md#sym-484498)

<a id="sym-484528"></a>

## SMetaHumanCalibrationImageViewer::Construct

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 40 · function

```
void SMetaHumanCalibrationImageViewer::Construct(const FArguments & InArgs,const TSharedPtr<SWindow> & OwningWindow,const TSharedRef<class SDockTab> & OwningTab)
```

AST · строки 40–236

```
42 Объявляет — using namespace UE::MetaHuman;
44 Записывает в FrameSelected значение InArgs._FrameSelected
46 Записывает в State значение InArgs._State
47 Вызывает check(State.Pin())
48 Записывает в DetectForFrame значение InArgs._DetectForFrame
50 Вызывает check(InArgs._FootageCaptureData)
51 Записывает в CaptureData значение InArgs._FootageCaptureData
53 Вызывает FMetaHumanCalibrationViewCommands::Register()
55 Объявляет — TSharedPtr<FMetaHumanCalibrationGeneratorState> SharedState = State.Pin();
56 Вызывает SharedState->Options->AreaOfInterestsForCameras.AddUninitialized(Private::ExpectedNumberOfCameras)
58 Объявляет — TOptional<FMetaHumanCalibrationFrameResolver> ResolverOpt = FMetaHumanCalibrationFrameResolver::CreateFromCaptureData(CaptureData.Get());
60 Объявляет — TSharedPtr<SHorizontalBox> ImageViewerBox = SNew(SHorizontalBox);
61 Если (ResolverOpt.IsSet())
63   Объявляет — FMetaHumanCalibrationFrameResolver Resolver = MoveTemp(ResolverOpt.GetValue());
65   Цикл — for (int32 Index = 0; Index < Private::ExpectedNumberOfCameras; ++Index)
67     Объявляет — TArray<FString> CameraImagePaths;
68     Вызывает Resolver.GetFramePathsForCameraIndex(Index, CameraImagePaths)
70     Объявляет — TSharedPtr<SMetaHumanCalibrationSingleImageViewer> CameraImageViewer = SNew(SMetaHumanCalibrationSingleImageViewer) .Images(MoveTemp(CameraImagePaths)) .OnAddOverlays(this, &SMetaHumanCalibrationImageViewer::AddOverlay, Index);
75     Вызывает SingleImageViewers.Add(MoveTemp(CameraImageViewer))
76     Вызывает CameraToolkitCommands.Add(Index, MakeShared<FUICommandList>())
78     Операция — ImageViewerBox->AddSlot() .FillWidth(0.5f) [ SNew(SOverlay) + SOverlay::Slot() [ SingleImageViewers[Index].ToSharedRef() ] + SOverlay::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Center) [ GetViewToolbarWidget(Index).ToSharedRef() ] ]
94     Объявляет — FIntVector2 ImageSize = SingleImageViewers[Index]->GetImageSize();
95     Объявляет — FBox2D InitialArea(FVector2D::ZeroVector, FVector2D(ImageSize));
97     Вызывает SharedState->Options->AreaOfInterestsForCameras[Index].SetFromBox2D(InitialArea)
101 Объявляет — double FrameRate = FMath::IsNearlyZero(CaptureData->Metadata.FrameRate) ? 60.0 : CaptureData->Metadata.FrameRate;
103 Вызывает RegisterCommandHandlers()
105 Объявляет — TSharedPtr<SVerticalBox> MainWidget = SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SBox) .Padding(FMargin(4.f)) [ SNew(SBorder) .Padding(FMargin(0)) .BorderImage(FAppStyle::GetBrush("Brushes.Recessed")) [ ImageViewerBox.ToSharedRef() ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .ForegroundColor(FLinearColor::Gray) .Padding(2.0f) [ SAssignNew(ScrubberSlider, SMetaHumanImageViewerScrubber) .Style(&FMetaHumanCalibrationStyle::Get().GetWidgetStyle<FSliderStyle>("MetaHumanCalibration.Scrubber")) .OnValueChanged(this, &SMetaHumanCalibrationImageViewer::OnScrubberValueChanged) .AllowVisualization(true) .FrameRate(FrameRate) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .BorderBackgroundColor(FSlateColor(EStyleColor::ForegroundHeader)) .Padding(0.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "DetailsView.NameAreaButton") .Text(LOCTEXT("SelectFrame", "Select")) .HAlign(HAlign_Center) .OnClicked(this, &SMetaHumanCalibrationImageViewer::OnFrameSelectedClicked) [ SNew(SImage) .Image(this, &SMetaHumanCalibrationImageViewer::GetSelectFrameButtonImage) ] ] + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "DetailsView.NameAreaButton") .Text(LOCTEXT("PreviousSelectedFrame", "Previous")) .ToolTipText(LOCTEXT("PreviousSelectedFrame_Tooltip", "Jumps to the previous selected frame")) .HAlign(HAlign_Center) .OnClicked(this, &SMetaHumanCalibrationImageViewer::OnPreviousSelectedFrameClicked) .IsEnabled(this, &SMetaHumanCalibrationImageViewer::IsPreviousNextButtonEnabled) [ SNew(SImage) .Image(FAppStyle::GetBrush("Animation.Backward_End")) ] ] + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "DetailsView.NameAreaButton") .Text(LOCTEXT("NextSelectedFrame", "Next")) .ToolTipText(LOCTEXT("NextSelectedFrame_Tooltip", "Jumps to the next selected frame")) .HAlign(HAlign_Center) .OnClicked(this, &SMetaHumanCalibrationImageViewer::OnNextSelectedFrameClicked) .IsEnabled(this, &SMetaHumanCalibrationImageViewer::IsPreviousNextButtonEnabled) [ SNew(SImage) .Image(FAppStyle::GetBrush("Animation.Forward_End")) ] ] + SHorizontalBox::Slot() .Padding(2.0f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "DetailsView.NameAreaButton") .Text(LOCTEXT("ResetCurrentState", "Reset State")) .ToolTipText(LOCTEXT("ResetCurrentState_Tooltip", "Resets the current state")) .HAlign(HAlign_Center) .OnClicked(this, &SMetaHumanCalibrationImageViewer::OnResetButtonClicked) [ SNew(SImage) .Image(FMetaHumanCalibrationStyle::Get().GetBrush("MetaHumanCalibration.Generator.Reset")) ] ] ] ];
216 Операция — ChildSlot [ MainWidget.ToSharedRef() ]
221 Вызывает SetCanTick(true)
223 Объявляет — UMetaHumanCalibrationGeneratorSettings* Settings = GetMutableDefault<UMetaHumanCalibrationGeneratorSettings>();
226 Если (!SingleImageViewers.IsEmpty())
228   Вызывает ScrubberSlider->SetMinAndMaxValues(0.f, SingleImageViewers[0]->GetImageNum() - 1)
229   Записывает в PendingValueChange значение 0
230   Вызывает ScrubberSlider->SetValue(PendingValueChange.GetValue())
232   Вызывает ChessboardPointCounter.Reset(new FMetaHumanChessboardPointCounter(FVector2D(Settings->CoverageMap), GetCameraNames(), GetFrameDimensions()))
235 Вызывает Settings->OnCoverageMapChanged().AddSP(this, &SMetaHumanCalibrationImageViewer::InvalidateCounter)
```

<a id="sym-484529"></a>

## SMetaHumanCalibrationImageViewer::OnClose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 238 · function

```
void SMetaHumanCalibrationImageViewer::OnClose()
```

Передаёт управление FMetaHumanCalibrationViewCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает FMetaHumanCalibrationViewCommands::Unregister()
```

<a id="sym-484530"></a>

## SMetaHumanCalibrationImageViewer::ResetView

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 243 · function

```
void SMetaHumanCalibrationImageViewer::ResetView()
```

AST · строки 243–249

```
245 Перебор — for (TSharedPtr<SMetaHumanCalibrationSingleImageViewer>& SingleImageViewer : SingleImageViewers)
247   Вызывает SingleImageViewer->ResetView()
```

<a id="sym-484531"></a>

## SMetaHumanCalibrationImageViewer::ResetState

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 251 · function

```
void SMetaHumanCalibrationImageViewer::ResetState()
```

Передаёт управление OnResetButtonClicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает OnResetButtonClicked()
```

<a id="sym-484532"></a>

## SMetaHumanCalibrationImageViewer::SelectCurrentFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 256 · function

```
void SMetaHumanCalibrationImageViewer::SelectCurrentFrame()
```

Передаёт управление OnFrameSelectedClicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 256–259

```
258 Вызывает OnFrameSelectedClicked()
```

<a id="sym-484533"></a>

## SMetaHumanCalibrationImageViewer::NextFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 261 · function

```
void SMetaHumanCalibrationImageViewer::NextFrame(int32 InStep)
```

AST · строки 261–268

```
263 Объявляет — int32 CurrentFrame = FMath::Floor(ScrubberSlider->GetValue());
264 Обновляет CurrentFrame операцией += с InStep
266 Вызывает ScrubberSlider->SetValue(CurrentFrame)
267 Записывает в PendingValueChange значение ScrubberSlider->GetValue()
```

<a id="sym-484534"></a>

## SMetaHumanCalibrationImageViewer::PreviousFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 270 · function

```
void SMetaHumanCalibrationImageViewer::PreviousFrame(int32 InStep)
```

AST · строки 270–277

```
272 Объявляет — int32 CurrentFrame = FMath::Floor(ScrubberSlider->GetValue());
273 Обновляет CurrentFrame операцией -= с InStep
275 Вызывает ScrubberSlider->SetValue(CurrentFrame)
276 Записывает в PendingValueChange значение ScrubberSlider->GetValue()
```

<a id="sym-484535"></a>

## SMetaHumanCalibrationImageViewer::SetDetectedPointsForFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 279 · function

```
void SMetaHumanCalibrationImageViewer::SetDetectedPointsForFrame(int32 InFrame,FMetaHumanCalibrationPatternDetector::FDetectedFrame InDetectedFrame)
```

AST · строки 279–289

```
281 Если (DetectedPointsForSelectedFrames.Contains(InFrame))
283   Завершает вызов без значения
286 Вызывает ChessboardPointCounter->Update(InDetectedFrame)
287 Вызывает DetectedPointsForSelectedFrames.Add(InFrame, MoveTemp(InDetectedFrame))
288 Вызывает ScrubberSlider->SetFrameState(InFrame, EFrameState::Ok)
```

<a id="sym-484536"></a>

## SMetaHumanCalibrationImageViewer::GetCameraNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 291 · function

```
SMetaHumanCalibrationImageViewer::FPairString SMetaHumanCalibrationImageViewer::GetCameraNames() const
```

AST · строки 291–298

```
293 Объявляет — FPairString Cameras;
294 Записывает в Cameras.Key значение CaptureData->ImageSequences[0]->GetName()
295 Записывает в Cameras.Value значение CaptureData->ImageSequences[1]->GetName()
297 Возвращает Cameras
```

<a id="sym-484537"></a>

## SMetaHumanCalibrationImageViewer::GetFrameDimensions

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 300 · function

```
SMetaHumanCalibrationImageViewer::FPairVector SMetaHumanCalibrationImageViewer::GetFrameDimensions() const
```

AST · строки 300–307

```
302 Объявляет — FPairVector Dimensions;
303 Записывает в Dimensions.Key значение SingleImageViewers[0]->GetImageSize()
304 Записывает в Dimensions.Value значение SingleImageViewers[1]->GetImageSize()
306 Возвращает Dimensions
```

<a id="sym-484538"></a>

## SMetaHumanCalibrationImageViewer::GetFramePath

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 309 · function

```
SMetaHumanCalibrationImageViewer::FPairString SMetaHumanCalibrationImageViewer::GetFramePath(int32 InFrame) const
```

AST · строки 309–316

```
311 Объявляет — FPairString Frame;
312 Записывает в Frame.Key значение SingleImageViewers[0]->GetImagePath(InFrame)
313 Записывает в Frame.Value значение SingleImageViewers[1]->GetImagePath(InFrame)
315 Возвращает Frame
```

<a id="sym-484539"></a>

## SMetaHumanCalibrationImageViewer::GetFramePaths

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 318 · function

```
SMetaHumanCalibrationImageViewer::FPairArray SMetaHumanCalibrationImageViewer::GetFramePaths() const
```

AST · строки 318–325

```
320 Объявляет — FPairArray Frames;
321 Записывает в Frames.Key значение SingleImageViewers[0]->GetImagePaths()
322 Записывает в Frames.Value значение SingleImageViewers[1]->GetImagePaths()
324 Возвращает Frames
```

<a id="sym-484540"></a>

## SMetaHumanCalibrationImageViewer::Tick

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 327 · function

```
void SMetaHumanCalibrationImageViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 327–334

```
329 Если (PendingValueChange.IsSet())
331   Вызывает UpdateImages(PendingValueChange.GetValue())
332   Вызывает PendingValueChange.Reset()
```

<a id="sym-484541"></a>

## SMetaHumanCalibrationImageViewer::InvalidateCounter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 336 · function

```
void SMetaHumanCalibrationImageViewer::InvalidateCounter()
```

AST · строки 336–348

```
338 Объявляет — const UMetaHumanCalibrationGeneratorSettings* Settings = GetDefault<UMetaHumanCalibrationGeneratorSettings>();
340 Вызывает ChessboardPointCounter->Invalidate(FVector2D(Settings->CoverageMap))
342 Если (!DetectedPointsForSelectedFrames.IsEmpty())
344   Объявляет — TArray<FMetaHumanCalibrationPatternDetector::FDetectedFrame> DetectedFrames;
345   Вызывает DetectedPointsForSelectedFrames.GenerateValueArray(DetectedFrames)
346   Вызывает ChessboardPointCounter->Update(DetectedFrames)
```

<a id="sym-484542"></a>

## SMetaHumanCalibrationImageViewer::AddOverlay

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 350 · function

```
void SMetaHumanCalibrationImageViewer::AddOverlay(FBox2d InUVRegion,const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & OutLayerId,int32 InCameraIndex)
```

AST · строки 350–380

```
352 Если (!SingleImageViewers.IsValidIndex(InCameraIndex))
354   Завершает вызов без значения
357 Если (EnumHasAnyFlags(ShowViewOptions[InCameraIndex], EViewOptions::Coverage))
359   Операция — ++OutLayerId
360   Вызывает ShowCoverage(InUVRegion, InAllottedGeometry, OutDrawElements, OutLayerId, InCameraIndex)
363 Если (EnumHasAnyFlags(ShowViewOptions[InCameraIndex], EViewOptions::DetectedPoints))
365   Объявляет — int32 CurrentFrame = FMath::Floor(ScrubberSlider->GetValue());
367   Если (DetectedPointsForSelectedFrames.Contains(CurrentFrame))
369     Операция — ++OutLayerId
370     Вызывает ShowSingleFrameDetectedPoints(DetectedPointsForSelectedFrames[CurrentFrame], InUVRegion, InAllottedGeometry, OutDrawElements, OutLayerId, InCameraIndex)
375 Если (EnumHasAnyFlags(ShowViewOptions[InCameraIndex], EViewOptions::AreaOfInterest))
377   Операция — ++OutLayerId
378   Вызывает ShowAreaOfInterest(InUVRegion, InAllottedGeometry, OutDrawElements, OutLayerId, InCameraIndex)
```

<a id="sym-484543"></a>

## SMetaHumanCalibrationImageViewer::ShowCoverage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 382 · function

```
void SMetaHumanCalibrationImageViewer::ShowCoverage(FBox2d InUVRegion,const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & OutLayerId,int32 InCameraIndex)
```

AST · строки 382–477

```
388 Объявляет — using namespace UE::MetaHuman::Points;
390 Объявляет — const FVector2D WidgetSize = InAllottedGeometry.GetLocalSize();
391 Объявляет — const FVector2D ImageSize = FVector2D(SingleImageViewers[InCameraIndex]->GetImageSize());
393 Объявляет — const FString& Name = CaptureData->ImageSequences[InCameraIndex]->GetName();
395 Объявляет — const UMetaHumanCalibrationGeneratorSettings* Settings = GetDefault<UMetaHumanCalibrationGeneratorSettings>();
397 Объявляет — const FVector2D CellSize = ChessboardPointCounter->GetBlockSize();
399 Цикл — for (int32 Y = 0; Y < Settings->CoverageMap.Y; ++Y)
401   Цикл — for (int32 X = 0; X < Settings->CoverageMap.X; ++X)
403     Объявляет — int32 Index = Y * Settings->CoverageMap.X + X;
405     Объявляет — TOptional<int32> NumberOfPointsForBlockOpt = ChessboardPointCounter->GetCountForBlock(Name, Index);
406     Если (!NumberOfPointsForBlockOpt.IsSet())
408       Переходит к следующей итерации — continue;
411     Объявляет — int32 NumberOfPointsForBlock = NumberOfPointsForBlockOpt.GetValue();
412     Если (NumberOfPointsForBlock == 0)
414       Переходит к следующей итерации — continue;
417     Объявляет — float Value = static_cast<float>(NumberOfPointsForBlock) / Settings->NumberOfPointsThreshold;
418     Записывает в Value значение FMath::Clamp(Value, 0.f, 1.f)
419     Объявляет — FLinearColor Color = FLinearColor::LerpUsingHSV(FLinearColor::Red, FLinearColor::Green, Value);
420     Записывает в Color.A значение 0.2f
422     Объявляет — FVector2D BeginCellPoint = FVector2D(X, Y) * CellSize;
424     Объявляет — FVector2D ActualCellSize = MapTextureSizeToLocalWidgetSize(BeginCellPoint, CellSize, ImageSize, InUVRegion, WidgetSize);
427     Объявляет — FVector2D RealCellSize = MapRealTextureSizeToLocalWidgetSize(BeginCellPoint, CellSize, ImageSize, InUVRegion, WidgetSize);
430     Записывает в BeginCellPoint значение MapTexturePointToLocalWidgetSpace(BeginCellPoint, ImageSize, InUVRegion, WidgetSize)
433     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, OutLayerId, InAllottedGeometry.ToPaintGeometry(ActualCellSize, FSlateLayoutTransform(FVector2D::Clamp(BeginCellPoint, FVector2D(0.0, 0.0), WidgetSize))), FCoreStyle::Get().GetBrush("WhiteBrush"), ESlateDrawEffect::NoPixelSnapping, Color )
442     Объявляет — static FNumberFormattingOptions NumberFormattingOptions;
443     Записывает в NumberFormattingOptions.MaximumFractionalDigits значение 1
444     Записывает в NumberFormattingOptions.MinimumFractionalDigits значение 1
446     Объявляет — FText TextValue = FText::Format(FText::FromString(TEXT("{0} %")), FText::AsNumber(Value * 100, &NumberFormattingOptions));
449     Объявляет — float Size = 8;
450     Объявляет — FFontOutlineSettings FontSettings(0, FLinearColor::White);
451     Записывает в Color.A значение 1.0
452     Объявляет — FSlateFontInfo FontInfo = FCoreStyle::GetDefaultFontStyle("Regular", Size, FontSettings);
454     Объявляет — FVector2D FontLocation = BeginCellPoint + (RealCellSize / 2);
456     Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
459     Объявляет — FVector2D FontSize = FontMeasure->Measure(TextValue, FontInfo);
461     Обновляет FontLocation.X операцией -= с FontSize.X / 2
462     Обновляет FontLocation.Y операцией -= с FontSize.Y / 2
464     Если (!IsOutsideWidgetBounds(FontLocation, WidgetSize) && !IsOutsideWidgetBounds(FontLocation + FontSize, WidgetSize))
467       Вызывает FSlateDrawElement::MakeText(OutDrawElements, OutLayerId, InAllottedGeometry.ToPaintGeometry(InAllottedGeometry.Size, FSlateLayoutTransform(FontLocation)), TextValue, FontInfo, ESlateDrawEffect::NoPixelSnapping, Color)
```

<a id="sym-484544"></a>

## SMetaHumanCalibrationImageViewer::ShowSingleFrameDetectedPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 479 · function

```
void SMetaHumanCalibrationImageViewer::ShowSingleFrameDetectedPoints(const FMetaHumanCalibrationPatternDetector::FDetectedFrame & InDetectedFrame,FBox2d InUVRegion,const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & OutLayerId,int32 InCameraIndex)
```

AST · строки 479–532

```
486 Объявляет — using namespace UE::MetaHuman::Points;
488 Объявляет — const FVector2D WidgetSize = InAllottedGeometry.GetLocalSize();
489 Объявляет — const FIntVector2 ImageSize = SingleImageViewers[InCameraIndex]->GetImageSize();
491 Объявляет — const FVector2D ImageSizeVector(ImageSize.X, ImageSize.Y);
493 Если (ImageSizeVector.IsZero())
495   Завершает вызов без значения
498 Объявляет — const TArray<FVector2D>& DetectedPoints = InDetectedFrame[CaptureData->ImageSequences[InCameraIndex]->GetName()];
500 Объявляет — TArray<FVector2D> LinePoints;
501 Цикл — for (int32 PointIndex = 0; PointIndex < DetectedPoints.Num(); ++PointIndex)
503   Объявляет — FVector2D ScaledCameraPoint = MapTexturePointToLocalWidgetSpace(DetectedPoints[PointIndex], ImageSizeVector, InUVRegion, WidgetSize);
505   Если (IsOutsideWidgetBounds(ScaledCameraPoint, WidgetSize))
507     Переходит к следующей итерации — continue;
510   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, OutLayerId, InAllottedGeometry.ToPaintGeometry(FVector2D(3.0f), FSlateLayoutTransform(ScaledCameraPoint)), FCoreStyle::Get().GetBrush("WhiteBrush"), ESlateDrawEffect::None, FColor::Green )
519   Вызывает LinePoints.Add(MoveTemp(ScaledCameraPoint))
522 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, OutLayerId, InAllottedGeometry.ToPaintGeometry(), LinePoints, ESlateDrawEffect::None, FColor::Turquoise, true, 1.0 )
```

<a id="sym-484545"></a>

## SMetaHumanCalibrationImageViewer::ShowAreaOfInterest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 534 · function

```
void SMetaHumanCalibrationImageViewer::ShowAreaOfInterest(FBox2d InUVRegion,const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & OutLayerId,int32 InCameraIndex)
```

AST · строки 534–579

```
537 Объявляет — using namespace UE::MetaHuman::Points;
539 Объявляет — const FVector2D WidgetSize = InAllottedGeometry.GetLocalSize();
540 Объявляет — const FIntVector2 ImageSize = SingleImageViewers[InCameraIndex]->GetImageSize();
542 Объявляет — const FVector2D ImageSizeVector(ImageSize.X, ImageSize.Y);
544 Если (ImageSizeVector.IsZero())
546   Завершает вызов без значения
549 Объявляет — TSharedPtr<FMetaHumanCalibrationGeneratorState> SharedState = State.Pin();
550 Если (!SharedState)
552   Завершает вызов без значения
555 Объявляет — FBox2D AreaOfInterest = SharedState->Options->AreaOfInterestsForCameras[InCameraIndex].GetBox2D();
558 Если (AreaOfInterest.Min == FVector2D::ZeroVector && AreaOfInterest.Max == ImageSizeVector)
561   Завершает вызов без значения
564 Объявляет — FVector2D ActualCellSize = MapTextureSizeToLocalWidgetSize(AreaOfInterest.Min, AreaOfInterest.GetSize(), ImageSizeVector, InUVRegion, WidgetSize);
567 Объявляет — FVector2D TopLeft = MapTexturePointToLocalWidgetSpace(AreaOfInterest.Min, ImageSizeVector, InUVRegion, WidgetSize);
570 Записывает в TopLeft значение FVector2D::Clamp(TopLeft, FVector2D::ZeroVector, WidgetSize)
572 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, OutLayerId, InAllottedGeometry.ToPaintGeometry(ActualCellSize, FSlateLayoutTransform(TopLeft)), FAppStyle::GetBrush(TEXT("MarqueeSelection")), ESlateDrawEffect::NoPixelSnapping )
```

<a id="sym-484546"></a>

## SMetaHumanCalibrationImageViewer::UpdateImages

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 581 · function

```
void SMetaHumanCalibrationImageViewer::UpdateImages(const int32 InFrameNumber)
```

AST · строки 581–587

```
583 Перебор — for (TSharedPtr<SMetaHumanCalibrationSingleImageViewer> ImageViewer : SingleImageViewers)
585   Вызывает ImageViewer->ShowImage(InFrameNumber)
```

<a id="sym-484547"></a>

## SMetaHumanCalibrationImageViewer::OnScrubberValueChanged

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 589 · function

```
void SMetaHumanCalibrationImageViewer::OnScrubberValueChanged(float InValue)
```

AST · строки 589–593

```
591 Объявляет — int32 Value = FMath::Floor(InValue);
592 Записывает в PendingValueChange значение Value
```

<a id="sym-484548"></a>

## SMetaHumanCalibrationImageViewer::OnFrameSelectedClicked

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 595 · function

```
FReply SMetaHumanCalibrationImageViewer::OnFrameSelectedClicked()
```

AST · строки 595–607

```
597 Объявляет — int32 CurrentFrame = FMath::Floor(ScrubberSlider->GetValue());
599 Если (CurrentFrame < 0)
601   Возвращает FReply::Handled()
604 Вызывает SelectFrame(CurrentFrame)
606 Возвращает FReply::Handled()
```

<a id="sym-484549"></a>

## SMetaHumanCalibrationImageViewer::SelectFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 609 · function

```
void SMetaHumanCalibrationImageViewer::SelectFrame(int32 InFrame)
```

AST · строки 609–644

```
611 Если (TSharedPtr<FMetaHumanCalibrationGeneratorState> SharedState = State.Pin())
613   Если (SharedState->Options->SelectedFrames.Contains(InFrame))
615     Вызывает SharedState->Options->SelectedFrames.Remove(InFrame)
616     Вызывает DetectedPointsForSelectedFrames.Remove(InFrame)
618     Объявляет — TArray<FMetaHumanCalibrationPatternDetector::FDetectedFrame> DetectedFrames;
619     Вызывает DetectedPointsForSelectedFrames.GenerateValueArray(DetectedFrames)
621     Вызывает ChessboardPointCounter->Invalidate(DetectedFrames)
623     Вызывает ScrubberSlider->RemoveFrameState(InFrame)
625   Иначе
627     Объявляет — FMetaHumanCalibrationPatternDetector::FDetectedFrame DetectedPattern = RunDetectForFrame(InFrame);
628     Если (!DetectedPattern.IsEmpty())
630       Вызывает ChessboardPointCounter->Update(DetectedPattern)
631       Вызывает DetectedPointsForSelectedFrames.Add(InFrame, MoveTemp(DetectedPattern))
632       Вызывает SharedState->Options->SelectedFrames.AddUnique(InFrame)
634       Вызывает ScrubberSlider->SetFrameState(InFrame, EFrameState::Ok)
636     Иначе
638       Вызывает ScrubberSlider->SetFrameState(InFrame, EFrameState::Bad)
642   Вызывает FrameSelected.ExecuteIfBound(InFrame)
```

<a id="sym-484550"></a>

## SMetaHumanCalibrationImageViewer::RunDetectForFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 646 · function

```
FMetaHumanCalibrationPatternDetector::FDetectedFrame SMetaHumanCalibrationImageViewer::RunDetectForFrame(int32 InFrame)
```

AST · строки 646–654

```
648 Если (!DetectForFrame.IsBound())
650   Возвращает FMetaHumanCalibrationPatternDetector::FDetectedFrame()
653 Возвращает DetectForFrame.Execute(InFrame)
```

<a id="sym-484551"></a>

## SMetaHumanCalibrationImageViewer::GetSelectFrameButtonImage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 656 · function

```
const FSlateBrush * SMetaHumanCalibrationImageViewer::GetSelectFrameButtonImage() const
```

AST · строки 656–669

```
658 Если (TSharedPtr<FMetaHumanCalibrationGeneratorState> SharedState = State.Pin())
660   Объявляет — int32 CurrentFrame = FMath::Floor(ScrubberSlider->GetValue());
662   Если (SharedState->Options->SelectedFrames.Contains(CurrentFrame))
664     Возвращает FMetaHumanCalibrationStyle::Get().GetBrush("MetaHumanCalibration.Generator.Delete")
668 Возвращает FMetaHumanCalibrationStyle::Get().GetBrush("MetaHumanCalibration.Generator.Add")
```

<a id="sym-484552"></a>

## SMetaHumanCalibrationImageViewer::OnNextSelectedFrameClicked

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 671 · function

```
FReply SMetaHumanCalibrationImageViewer::OnNextSelectedFrameClicked()
```

AST · строки 671–692

```
673 Если (TSharedPtr<FMetaHumanCalibrationGeneratorState> SharedState = State.Pin())
675   Объявляет — int32 CurrentFrame = FMath::Floor(ScrubberSlider->GetValue());
677   Объявляет — TArray<int32> SelectedItems = SharedState->Options->SelectedFrames;
678   Вызывает SelectedItems.Sort()
680   Объявляет — int32* Found = SelectedItems.FindByPredicate([CurrentFrame](int32 InSelectedItem) { return CurrentFrame < InSelectedItem; });
684   Если (Found)
686     Записывает в PendingValueChange значение *Found
687     Вызывает ScrubberSlider->SetValue(*Found)
691 Возвращает FReply::Handled()
```

<a id="sym-484553"></a>

## SMetaHumanCalibrationImageViewer::OnNextSelectedFrameClicked::__anonabfad8680102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 681 · function

```
SMetaHumanCalibrationImageViewer::OnNextSelectedFrameClicked::__anonabfad8680102(int32 InSelectedItem)
```

Лямбда AST · строки 681–683

```
680 Захват лямбды — [CurrentFrame]
682 Возвращает CurrentFrame < InSelectedItem
```

<a id="sym-484554"></a>

## SMetaHumanCalibrationImageViewer::OnPreviousSelectedFrameClicked

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 694 · function

```
FReply SMetaHumanCalibrationImageViewer::OnPreviousSelectedFrameClicked()
```

AST · строки 694–714

```
696 Если (TSharedPtr<FMetaHumanCalibrationGeneratorState> SharedState = State.Pin())
698   Объявляет — int32 CurrentFrame = FMath::Floor(ScrubberSlider->GetValue());
700   Объявляет — TArray<int32> SelectedItems = SharedState->Options->SelectedFrames;
701   Вызывает SelectedItems.Sort(TGreater<>())
703   Объявляет — int32* Found = SelectedItems.FindByPredicate([CurrentFrame](int32 InSelectedItem) { return CurrentFrame > InSelectedItem; });
707   Если (Found)
709     Записывает в PendingValueChange значение *Found
710     Вызывает ScrubberSlider->SetValue(*Found)
713 Возвращает FReply::Handled()
```

<a id="sym-484555"></a>

## SMetaHumanCalibrationImageViewer::OnPreviousSelectedFrameClicked::__anonabfad8680202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 704 · function

```
SMetaHumanCalibrationImageViewer::OnPreviousSelectedFrameClicked::__anonabfad8680202(int32 InSelectedItem)
```

Лямбда AST · строки 704–706

```
703 Захват лямбды — [CurrentFrame]
705 Возвращает CurrentFrame > InSelectedItem
```

<a id="sym-484556"></a>

## SMetaHumanCalibrationImageViewer::IsPreviousNextButtonEnabled

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 716 · function

```
bool SMetaHumanCalibrationImageViewer::IsPreviousNextButtonEnabled() const
```

AST · строки 716–724

```
718 Если (TSharedPtr<FMetaHumanCalibrationGeneratorState> SharedState = State.Pin())
720   Возвращает !SharedState->Options->SelectedFrames.IsEmpty()
723 Возвращает false
```

<a id="sym-484557"></a>

## SMetaHumanCalibrationImageViewer::OnResetButtonClicked

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 726 · function

```
FReply SMetaHumanCalibrationImageViewer::OnResetButtonClicked()
```

AST · строки 726–742

```
728 Если (TSharedPtr<FMetaHumanCalibrationGeneratorState> SharedState = State.Pin())
730   Вызывает SharedState->Options->SelectedFrames.Empty()
731   Вызывает DetectedPointsForSelectedFrames.Empty()
733   Если (ChessboardPointCounter)
735     Вызывает ChessboardPointCounter->Invalidate()
738   Вызывает ScrubberSlider->RemoveFrameStates()
741 Возвращает FReply::Handled()
```

<a id="sym-484558"></a>

## SMetaHumanCalibrationImageViewer::GetViewToolbarWidget

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 744 · function

```
TSharedPtr<SWidget> SMetaHumanCalibrationImageViewer::GetViewToolbarWidget(int32 InCameraIndex)
```

AST · строки 744–767

```
746 Вызывает check(CaptureData->ImageSequences.IsValidIndex(InCameraIndex))
748 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(CameraToolkitCommands[InCameraIndex], FMultiBoxCustomization::None);
749 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), TEXT("EditorViewportToolBar"))
750 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Visible)
752 Объявляет — const FText ViewTextName = InCameraIndex == 0 ? LOCTEXT("ViewA", "A") : LOCTEXT("ViewB", "B");
753 Объявляет — const FName ViewName = *ViewTextName.ToString();
755 Вызывает ToolbarBuilder.BeginSection(ViewName)
757 Объявляет — TSharedRef<SEditorViewportToolbarMenu> ViewDisplayOptionsDropdownMenu = SNew(SEditorViewportToolbarMenu) .ToolTipText(FText::Format(LOCTEXT("CalibViewDisplayOptionsMenuToolTip", "Display Options for View {0}"), { ViewTextName })) .Label(FText::Format(LOCTEXT("CalibViewDisplayOptionsMenu", "{0}"), { ViewTextName })) .OnGetMenuContent(this, &SMetaHumanCalibrationImageViewer::FillDisplayOptionsForViewMenu, InCameraIndex);
762 Вызывает ToolbarBuilder.AddWidget(ViewDisplayOptionsDropdownMenu)
764 Вызывает ToolbarBuilder.EndSection()
766 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-484559"></a>

## SMetaHumanCalibrationImageViewer::RegisterCommandHandlers

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 769 · function

```
void SMetaHumanCalibrationImageViewer::RegisterCommandHandlers()
```

AST · строки 769–803

```
771 Если (CameraToolkitCommands.IsEmpty())
773   Завершает вызов без значения
776 Объявляет — FMetaHumanCalibrationViewCommands& Commands = FMetaHumanCalibrationViewCommands::Get();
778 Цикл — for (int32 Index = 0; Index < UE::MetaHuman::Private::ExpectedNumberOfCameras; ++Index)
780   Вызывает CameraToolkitCommands[Index]->MapAction(Commands.SelectAreaOfInterest, FExecuteAction::CreateSP(this, &SMetaHumanCalibrationImageViewer::StartAreaOfInterestSelection, Index))
783   Вызывает CameraToolkitCommands[Index]->MapAction(Commands.ResetView, FExecuteAction::CreateSP(this, &SMetaHumanCalibrationImageViewer::ResetView, Index))
786   Вызывает CameraToolkitCommands[Index]->MapAction(Commands.ToggleCoverage, FExecuteAction::CreateSP(this, &SMetaHumanCalibrationImageViewer::ToggleView, Index, EViewOptions::Coverage), nullptr, FGetActionCheckState::CreateSP(this, &SMetaHumanCalibrationImageViewer::IsViewToggled, Index, EViewOptions::Coverage))
791   Вызывает CameraToolkitCommands[Index]->MapAction(Commands.ToggleDetectedPoints, FExecuteAction::CreateSP(this, &SMetaHumanCalibrationImageViewer::ToggleView, Index, EViewOptions::DetectedPoints), nullptr, FGetActionCheckState::CreateSP(this, &SMetaHumanCalibrationImageViewer::IsViewToggled, Index, EViewOptions::DetectedPoints))
796   Вызывает CameraToolkitCommands[Index]->MapAction(Commands.ToggleAreaOfInterest, FExecuteAction::CreateSP(this, &SMetaHumanCalibrationImageViewer::ToggleView, Index, EViewOptions::AreaOfInterest), nullptr, FGetActionCheckState::CreateSP(this, &SMetaHumanCalibrationImageViewer::IsViewToggled, Index, EViewOptions::AreaOfInterest))
801   Вызывает ShowViewOptions.Add(Index, EViewOptions::All)
```

<a id="sym-484560"></a>

## SMetaHumanCalibrationImageViewer::StartAreaOfInterestSelection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 805 · function

```
void SMetaHumanCalibrationImageViewer::StartAreaOfInterestSelection(int32 InCameraIndex)
```

AST · строки 805–812

```
807 Вызывает check(SingleImageViewers.IsValidIndex(InCameraIndex))
809 Объявляет — SMetaHumanCalibrationSingleImageViewer::FAreaSelectionEnded SelectionEnded = SMetaHumanCalibrationSingleImageViewer::FAreaSelectionEnded::CreateSP(this, &SMetaHumanCalibrationImageViewer::UpdateAfterSelection, InCameraIndex);
811 Вызывает SingleImageViewers[InCameraIndex]->StartSelecting(MoveTemp(SelectionEnded))
```

<a id="sym-484561"></a>

## SMetaHumanCalibrationImageViewer::UpdateAfterSelection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 814 · function

```
void SMetaHumanCalibrationImageViewer::UpdateAfterSelection(FSlateRect InSlateRect,FBox2d InUvRegion,FVector2D InWidgetSize,int32 InCameraIndex)
```

AST · строки 814–836

```
818 Объявляет — using namespace UE::MetaHuman::Points;
820 Если (TSharedPtr<FMetaHumanCalibrationGeneratorState> SharedState = State.Pin())
822   Вызывает check(SharedState->Options->AreaOfInterestsForCameras.IsValidIndex(InCameraIndex))
823   Вызывает check(SingleImageViewers.IsValidIndex(InCameraIndex))
825   Объявляет — FVector2D TextureSize = FVector2D(SingleImageViewers[InCameraIndex]->GetImageSize());
827   Объявляет — FVector2D TopLeft = MapWidgetPointToTextureSpace(InSlateRect.GetTopLeft(), InWidgetSize, InUvRegion, TextureSize);
828   Объявляет — FVector2D BottomRight = MapWidgetPointToTextureSpace(InSlateRect.GetBottomRight(), InWidgetSize, InUvRegion, TextureSize);
830   Записывает в TopLeft значение FVector2D::Clamp(TopLeft, FVector2D::ZeroVector, TextureSize)
831   Записывает в BottomRight значение FVector2D::Clamp(BottomRight, FVector2D::ZeroVector, TextureSize)
833   Записывает в SharedState->Options->AreaOfInterestsForCameras[InCameraIndex].TopLeft значение MoveTemp(TopLeft)
834   Записывает в SharedState->Options->AreaOfInterestsForCameras[InCameraIndex].BottomRight значение MoveTemp(BottomRight)
```

<a id="sym-484562"></a>

## SMetaHumanCalibrationImageViewer::ResetView

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 838 · function

```
void SMetaHumanCalibrationImageViewer::ResetView(int32 InCameraIndex)
```

AST · строки 838–843

```
840 Вызывает check(SingleImageViewers.IsValidIndex(InCameraIndex))
842 Вызывает SingleImageViewers[InCameraIndex]->ResetView()
```

<a id="sym-484563"></a>

## SMetaHumanCalibrationImageViewer::ToggleView

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 845 · function

```
void SMetaHumanCalibrationImageViewer::ToggleView(int32 InIndex,EViewOptions InView)
```

AST · строки 845–855

```
847 Если (EnumHasAnyFlags(ShowViewOptions[InIndex], InView))
849   Вызывает EnumRemoveFlags(ShowViewOptions[InIndex], InView)
851 Иначе
853   Вызывает EnumAddFlags(ShowViewOptions[InIndex], InView)
```

<a id="sym-484564"></a>

## SMetaHumanCalibrationImageViewer::IsViewToggled

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 857 · function

```
ECheckBoxState SMetaHumanCalibrationImageViewer::IsViewToggled(int32 InIndex,EViewOptions InView) const
```

AST · строки 857–860

```
859 Возвращает EnumHasAnyFlags(ShowViewOptions[InIndex], InView) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-484565"></a>

## SMetaHumanCalibrationImageViewer::FillDisplayOptionsForViewMenu

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.cpp, строка 862 · function

```
TSharedRef<SWidget> SMetaHumanCalibrationImageViewer::FillDisplayOptionsForViewMenu(int32 InCameraIndex)
```

AST · строки 862–887

```
864 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
865 Объявляет — TSharedPtr<FUICommandList> CommandList = CameraToolkitCommands[InCameraIndex];
866 Объявляет — FMenuBuilder MenuBuilder{ bShouldCloseWindowAfterMenuSelection, CommandList };
868 Объявляет — const FMetaHumanCalibrationViewCommands& Commands = FMetaHumanCalibrationViewCommands::Get();
870 Вызывает MenuBuilder.BeginSection(TEXT("ViewControlExtensionSection"), LOCTEXT("ViewControlExtensionSectionLabel", "Control"))
872 Вызывает MenuBuilder.AddMenuEntry(Commands.SelectAreaOfInterest)
873 Вызывает MenuBuilder.AddMenuEntry(Commands.ResetView)
875 Вызывает MenuBuilder.EndSection()
877 Вызывает MenuBuilder.BeginSection(TEXT("DiagnosticsExtensionSection"), LOCTEXT("DiagnosticsExtensionSectionLabel", "Diagnostics"))
880 Вызывает MenuBuilder.AddMenuEntry(Commands.ToggleCoverage)
881 Вызывает MenuBuilder.AddMenuEntry(Commands.ToggleDetectedPoints)
882 Вызывает MenuBuilder.AddMenuEntry(Commands.ToggleAreaOfInterest)
884 Вызывает MenuBuilder.EndSection()
886 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-484566"></a>

## FMetaHumanCalibrationViewCommands::FMetaHumanCalibrationViewCommands

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 30 · function

```
FMetaHumanCalibrationViewCommands::FMetaHumanCalibrationViewCommands()
```

AST · строки 30–37

```
31 Инициализирует — : TCommands<FMetaHumanCalibrationViewCommands>( "MetaHumanCalibrationView", NSLOCTEXT("Contexts", "MetaHumanCalibrationView", "MetaHuman Calibration View"), NAME_None, FAppStyle::GetAppStyleSetName() )
36 Пустое тело функции.
```

<a id="sym-484567"></a>

## FMetaHumanCalibrationViewCommands::RegisterCommands

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 42 · function

```
void FMetaHumanCalibrationViewCommands::RegisterCommands()
```

AST · строки 42–49

```
44 Вызывает UI_COMMAND(SelectAreaOfInterest, "Select Area of Interest", "Selects area of interest for a view", EUserInterfaceActionType::Button, FInputChord())
45 Вызывает UI_COMMAND(ResetView, "Reset View", "Resets the view to default", EUserInterfaceActionType::Button, FInputChord())
46 Вызывает UI_COMMAND(ToggleCoverage, "Toggle Coverage", "Toggle coverage of the selected frames", EUserInterfaceActionType::ToggleButton, FInputChord())
47 Вызывает UI_COMMAND(ToggleDetectedPoints, "Toggle Detected Points", "Toggle detect points for the current frame", EUserInterfaceActionType::ToggleButton, FInputChord())
48 Вызывает UI_COMMAND(ToggleAreaOfInterest, "Toggle Area of Interest", "Toggle the area of interest rectangle", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-484568"></a>

## SMetaHumanCalibrationImageViewer::DECLARE_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 73 · prototype

```
SMetaHumanCalibrationImageViewer::DECLARE_DELEGATE_OneParam(FFrameSelected,int32)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (FFrameSelected,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-484569"></a>

## SMetaHumanCalibrationImageViewer::DECLARE_DELEGATE_RetVal_OneParam

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 78 · function

```
SMetaHumanCalibrationImageViewer::DECLARE_DELEGATE_RetVal_OneParam(FMetaHumanCalibrationPatternDetector::FDetectedFrame,FDetectForFrame,int32)
```

Границы Ctags · строки 78–83

```
82 Пустое тело функции.
```

<a id="sym-484570"></a>

## SMetaHumanCalibrationImageViewer::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 85 · prototype

```
SMetaHumanCalibrationImageViewer::SLATE_ARGUMENT(UFootageCaptureData *,FootageCaptureData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-484571"></a>

## SMetaHumanCalibrationImageViewer::OnClose

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 93 · prototype

```
void SMetaHumanCalibrationImageViewer::OnClose()
```

[Разбор связанной реализации](symbols-0485.md#sym-484529)

<a id="sym-484572"></a>

## SMetaHumanCalibrationImageViewer::ResetView

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 95 · prototype

```
void SMetaHumanCalibrationImageViewer::ResetView()
```

[Разбор связанной реализации](symbols-0485.md#sym-484530)

<a id="sym-484573"></a>

## SMetaHumanCalibrationImageViewer::ResetState

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 96 · prototype

```
void SMetaHumanCalibrationImageViewer::ResetState()
```

[Разбор связанной реализации](symbols-0485.md#sym-484531)

<a id="sym-484574"></a>

## SMetaHumanCalibrationImageViewer::SelectCurrentFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 98 · prototype

```
void SMetaHumanCalibrationImageViewer::SelectCurrentFrame()
```

[Разбор связанной реализации](symbols-0485.md#sym-484532)

<a id="sym-484575"></a>

## SMetaHumanCalibrationImageViewer::NextFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 99 · prototype

```
void SMetaHumanCalibrationImageViewer::NextFrame(int32 InStep=1)
```

[Разбор связанной реализации](symbols-0485.md#sym-484533)

<a id="sym-484576"></a>

## SMetaHumanCalibrationImageViewer::PreviousFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 100 · prototype

```
void SMetaHumanCalibrationImageViewer::PreviousFrame(int32 InStep=1)
```

[Разбор связанной реализации](symbols-0485.md#sym-484534)

<a id="sym-484577"></a>

## SMetaHumanCalibrationImageViewer::SetDetectedPointsForFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 102 · prototype

```
void SMetaHumanCalibrationImageViewer::SetDetectedPointsForFrame(int32 InFrame,FMetaHumanCalibrationPatternDetector::FDetectedFrame InDetectedFrame)
```

[Разбор связанной реализации](symbols-0485.md#sym-484535)

<a id="sym-484578"></a>

## SMetaHumanCalibrationImageViewer::GetCameraNames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 104 · prototype

```
FPairString SMetaHumanCalibrationImageViewer::GetCameraNames() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484536)

<a id="sym-484579"></a>

## SMetaHumanCalibrationImageViewer::GetFrameDimensions

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 105 · prototype

```
FPairVector SMetaHumanCalibrationImageViewer::GetFrameDimensions() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484537)

<a id="sym-484580"></a>

## SMetaHumanCalibrationImageViewer::GetFramePath

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 106 · prototype

```
FPairString SMetaHumanCalibrationImageViewer::GetFramePath(int32 InFrame) const
```

[Разбор связанной реализации](symbols-0485.md#sym-484538)

<a id="sym-484581"></a>

## SMetaHumanCalibrationImageViewer::GetFramePaths

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 107 · prototype

```
FPairArray SMetaHumanCalibrationImageViewer::GetFramePaths() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484539)

<a id="sym-484582"></a>

## SMetaHumanCalibrationImageViewer::InvalidateCounter

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 110 · prototype

```
void SMetaHumanCalibrationImageViewer::InvalidateCounter()
```

[Разбор связанной реализации](symbols-0485.md#sym-484541)

<a id="sym-484583"></a>

## SMetaHumanCalibrationImageViewer::AddOverlay

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 112 · prototype

```
void SMetaHumanCalibrationImageViewer::AddOverlay(FBox2d InUVRegion,const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & OutLayerId,int32 InCameraIndex)
```

[Разбор связанной реализации](symbols-0485.md#sym-484542)

<a id="sym-484584"></a>

## SMetaHumanCalibrationImageViewer::ShowCoverage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 113 · prototype

```
void SMetaHumanCalibrationImageViewer::ShowCoverage(FBox2d InUVRegion,const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & OutLayerId,int32 InCameraIndex)
```

[Разбор связанной реализации](symbols-0485.md#sym-484543)

<a id="sym-484585"></a>

## SMetaHumanCalibrationImageViewer::ShowSingleFrameDetectedPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 115 · prototype

```
void SMetaHumanCalibrationImageViewer::ShowSingleFrameDetectedPoints(const FMetaHumanCalibrationPatternDetector::FDetectedFrame & InDetectedFrame,FBox2d InUVRegion,const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & OutLayerId,int32 InCameraIndex)
```

[Разбор связанной реализации](symbols-0485.md#sym-484544)

<a id="sym-484586"></a>

## SMetaHumanCalibrationImageViewer::ShowAreaOfInterest

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 118 · prototype

```
void SMetaHumanCalibrationImageViewer::ShowAreaOfInterest(FBox2d InUVRegion,const FGeometry & InAllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 & OutLayerId,int32 InCameraIndex)
```

[Разбор связанной реализации](symbols-0485.md#sym-484545)

<a id="sym-484587"></a>

## SMetaHumanCalibrationImageViewer::Tick

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 121 · prototype

```
void SMetaHumanCalibrationImageViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0485.md#sym-484540)

<a id="sym-484588"></a>

## SMetaHumanCalibrationImageViewer::UpdateImages

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 123 · prototype

```
void SMetaHumanCalibrationImageViewer::UpdateImages(const int32 InFrameNumber)
```

[Разбор связанной реализации](symbols-0485.md#sym-484546)

<a id="sym-484589"></a>

## SMetaHumanCalibrationImageViewer::OnScrubberValueChanged

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 125 · prototype

```
void SMetaHumanCalibrationImageViewer::OnScrubberValueChanged(float InValue)
```

[Разбор связанной реализации](symbols-0485.md#sym-484547)

<a id="sym-484590"></a>

## SMetaHumanCalibrationImageViewer::OnFrameSelectedClicked

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 127 · prototype

```
FReply SMetaHumanCalibrationImageViewer::OnFrameSelectedClicked()
```

[Разбор связанной реализации](symbols-0485.md#sym-484548)

<a id="sym-484591"></a>

## SMetaHumanCalibrationImageViewer::SelectFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 128 · prototype

```
void SMetaHumanCalibrationImageViewer::SelectFrame(int32 InFrame)
```

[Разбор связанной реализации](symbols-0485.md#sym-484549)

<a id="sym-484592"></a>

## SMetaHumanCalibrationImageViewer::RunDetectForFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 129 · prototype

```
FMetaHumanCalibrationPatternDetector::FDetectedFrame SMetaHumanCalibrationImageViewer::RunDetectForFrame(int32 InFrame)
```

[Разбор связанной реализации](symbols-0485.md#sym-484550)

<a id="sym-484593"></a>

## SMetaHumanCalibrationImageViewer::GetSelectFrameButtonImage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 130 · prototype

```
const FSlateBrush * SMetaHumanCalibrationImageViewer::GetSelectFrameButtonImage() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484551)

<a id="sym-484594"></a>

## SMetaHumanCalibrationImageViewer::OnNextSelectedFrameClicked

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 132 · prototype

```
FReply SMetaHumanCalibrationImageViewer::OnNextSelectedFrameClicked()
```

[Разбор связанной реализации](symbols-0485.md#sym-484552)

<a id="sym-484595"></a>

## SMetaHumanCalibrationImageViewer::OnPreviousSelectedFrameClicked

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 133 · prototype

```
FReply SMetaHumanCalibrationImageViewer::OnPreviousSelectedFrameClicked()
```

[Разбор связанной реализации](symbols-0485.md#sym-484554)

<a id="sym-484596"></a>

## SMetaHumanCalibrationImageViewer::IsPreviousNextButtonEnabled

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 134 · prototype

```
bool SMetaHumanCalibrationImageViewer::IsPreviousNextButtonEnabled() const
```

[Разбор связанной реализации](symbols-0485.md#sym-484556)

<a id="sym-484597"></a>

## SMetaHumanCalibrationImageViewer::OnResetButtonClicked

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 135 · prototype

```
FReply SMetaHumanCalibrationImageViewer::OnResetButtonClicked()
```

[Разбор связанной реализации](symbols-0485.md#sym-484557)

<a id="sym-484598"></a>

## SMetaHumanCalibrationImageViewer::GetViewToolbarWidget

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 137 · prototype

```
TSharedPtr<SWidget> SMetaHumanCalibrationImageViewer::GetViewToolbarWidget(int32 InCameraIndex)
```

[Разбор связанной реализации](symbols-0485.md#sym-484558)

<a id="sym-484599"></a>

## SMetaHumanCalibrationImageViewer::RegisterCommandHandlers

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 138 · prototype

```
void SMetaHumanCalibrationImageViewer::RegisterCommandHandlers()
```

[Разбор связанной реализации](symbols-0485.md#sym-484559)

<a id="sym-484600"></a>

## SMetaHumanCalibrationImageViewer::StartAreaOfInterestSelection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 150 · prototype

```
void SMetaHumanCalibrationImageViewer::StartAreaOfInterestSelection(int32 InCameraIndex)
```

[Разбор связанной реализации](symbols-0485.md#sym-484560)

<a id="sym-484601"></a>

## SMetaHumanCalibrationImageViewer::UpdateAfterSelection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 151 · prototype

```
void SMetaHumanCalibrationImageViewer::UpdateAfterSelection(FSlateRect InSlateRect,FBox2d InUvRegion,FVector2D InWidgetSize,int32 InCameraIndex)
```

[Разбор связанной реализации](symbols-0485.md#sym-484561)

<a id="sym-484602"></a>

## SMetaHumanCalibrationImageViewer::ResetView

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 152 · prototype

```
void SMetaHumanCalibrationImageViewer::ResetView(int32 InCameraIndex)
```

[Разбор связанной реализации](symbols-0485.md#sym-484562)

<a id="sym-484603"></a>

## SMetaHumanCalibrationImageViewer::ToggleView

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 153 · prototype

```
void SMetaHumanCalibrationImageViewer::ToggleView(int32 InIndex,EViewOptions InView)
```

[Разбор связанной реализации](symbols-0485.md#sym-484563)

<a id="sym-484604"></a>

## SMetaHumanCalibrationImageViewer::IsViewToggled

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 154 · prototype

```
ECheckBoxState SMetaHumanCalibrationImageViewer::IsViewToggled(int32 InIndex,EViewOptions InView) const
```

[Разбор связанной реализации](symbols-0485.md#sym-484564)

<a id="sym-484605"></a>

## SMetaHumanCalibrationImageViewer::FillDisplayOptionsForViewMenu

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 156 · prototype

```
TSharedRef<SWidget> SMetaHumanCalibrationImageViewer::FillDisplayOptionsForViewMenu(int32 InCameraIndex)
```

[Разбор связанной реализации](symbols-0485.md#sym-484565)

<a id="sym-484606"></a>

## SMetaHumanCalibrationImageViewer::FRIEND_ENUM_CLASS_FLAGS

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationGenerator/Private/Widgets/SMetaHumanCalibrationImageViewer.h, строка 173 · prototype

```
SMetaHumanCalibrationImageViewer::FRIEND_ENUM_CLASS_FLAGS(EViewOptions)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-484607"></a>

## FMetaHumanCalibrationLibModule::GetVersion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/MetaHumanCalibrationLib.cpp, строка 12 · function

```
FString FMetaHumanCalibrationLibModule::GetVersion()
```

Возвращает результат TitanLibVersionAsEngineVersion.ToString с аргументами EVersionComponent::Patch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает TitanLibVersionAsEngineVersion.ToString(EVersionComponent::Patch)
```

<a id="sym-484608"></a>

## UE::Wrappers::Private::PointsVectorToTArrayPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/MetaHumanRobustFeatureMatcher.cpp, строка 16 · function

```
TArray<FVector2D> UE::Wrappers::Private::PointsVectorToTArrayPoints(const std::vector<double> & InPoints)
```

AST · строки 16–32

```
18 Объявляет — TArray<FVector2D> Points;
20 Объявляет — std::size_t PointsSize = InPoints.size() / 2;
21 Вызывает Points.Reserve(PointsSize)
23 Цикл — for (std::size_t PointIndex = 0; PointIndex < PointsSize; ++PointIndex)
25   Объявляет — double X = InPoints[PointIndex * 2];
26   Объявляет — double Y = InPoints[PointIndex * 2 + 1];
28   Вызывает Points.Emplace(X, Y)
31 Возвращает Points
```

<a id="sym-484609"></a>

## UE::Wrappers::Private::PointsVectorToTArray3dPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/MetaHumanRobustFeatureMatcher.cpp, строка 34 · function

```
TArray<FVector> UE::Wrappers::Private::PointsVectorToTArray3dPoints(const std::vector<double> & InPoints)
```

AST · строки 34–51

```
36 Объявляет — TArray<FVector> Points;
38 Объявляет — std::size_t PointsSize = InPoints.size() / 3;
39 Вызывает Points.Reserve(PointsSize)
41 Цикл — for (std::size_t PointIndex = 0; PointIndex < PointsSize; ++PointIndex)
43   Объявляет — double X = InPoints[PointIndex * 3];
44   Объявляет — double Y = InPoints[PointIndex * 3 + 1];
45   Объявляет — double Z = InPoints[PointIndex * 3 + 2];
47   Вызывает Points.Emplace(X, Y, Z)
50 Возвращает Points
```

<a id="sym-484610"></a>

## UE::Wrappers::FMetaHumanRobustFeatureMatcher::FMetaHumanRobustFeatureMatcher

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/MetaHumanRobustFeatureMatcher.cpp, строка 60 · function

```
UE::Wrappers::FMetaHumanRobustFeatureMatcher::FMetaHumanRobustFeatureMatcher()
```

AST · строки 60–63

```
61 Инициализирует — : ImplPtr(MakePimpl<FPrivate>())
62 Пустое тело функции.
```

<a id="sym-484611"></a>

## UE::Wrappers::FMetaHumanRobustFeatureMatcher::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/MetaHumanRobustFeatureMatcher.cpp, строка 65 · function

```
bool UE::Wrappers::FMetaHumanRobustFeatureMatcher::Init(const TArray<FCameraCalibration> & InCameraCalibrations,double InReprojectionThreshold,double InRatioThreshold)
```

AST · строки 65–73

```
69 Объявляет — std::map<std::string, TITAN_API_NAMESPACE::OpenCVCameraD> CameraCalibrations;
70 Вызывает SetCamerasHelper(InCameraCalibrations, CameraCalibrations)
72 Возвращает ImplPtr->API.Init(CameraCalibrations, InReprojectionThreshold, InRatioThreshold)
```

<a id="sym-484612"></a>

## UE::Wrappers::FMetaHumanRobustFeatureMatcher::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/MetaHumanRobustFeatureMatcher.cpp, строка 75 · function

```
bool UE::Wrappers::FMetaHumanRobustFeatureMatcher::Init(const FString & InCameraCalibrationFile,double InReprojectionThreshold,double InRatioThreshold)
```

AST · строки 75–80

```
79 Возвращает ImplPtr->API.Init(TCHAR_TO_ANSI(*InCameraCalibrationFile), InReprojectionThreshold, InRatioThreshold)
```

<a id="sym-484613"></a>

## UE::Wrappers::FMetaHumanRobustFeatureMatcher::AddCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/MetaHumanRobustFeatureMatcher.cpp, строка 82 · function

```
bool UE::Wrappers::FMetaHumanRobustFeatureMatcher::AddCamera(const FString & InCameraName,int32 InWidth,int32 InHeight)
```

AST · строки 82–85

```
84 Возвращает ImplPtr->API.AddCamera(TCHAR_TO_ANSI(*InCameraName), InWidth, InHeight)
```

<a id="sym-484614"></a>

## UE::Wrappers::FMetaHumanRobustFeatureMatcher::DetectFeatures

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/MetaHumanRobustFeatureMatcher.cpp, строка 87 · function

```
bool UE::Wrappers::FMetaHumanRobustFeatureMatcher::DetectFeatures(int64 InFrame,const TArray<const unsigned char * > & InImages)
```

AST · строки 87–99

```
90 Объявляет — std::vector<const unsigned char*> Images;
91 Вызывает Images.reserve(InImages.Num())
93 Перебор — for (const unsigned char* Image : InImages)
95   Вызывает Images.push_back(Image)
98 Возвращает ImplPtr->API.DetectFeatures(InFrame, Images)
```

<a id="sym-484615"></a>

## UE::Wrappers::FMetaHumanRobustFeatureMatcher::GetFeatures

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/MetaHumanRobustFeatureMatcher.cpp, строка 101 · function

```
bool UE::Wrappers::FMetaHumanRobustFeatureMatcher::GetFeatures(int64 InFrame,TArray<FVector> & OutPoints3d,TArray<TArray<FVector2D>> & OutCameraPoints,TArray<TArray<FVector2D>> & OutPoints3dReprojected)
```

AST · строки 101–135

```
106 Объявляет — std::vector<double> Points3d;
107 Объявляет — std::vector<std::vector<double>> CameraPoints;
108 Объявляет — std::vector<std::vector<double>> Points3dReprojected;
109 Объявляет — std::vector<std::vector<bool>> Visibility;
111 Объявляет — bool bFoundFeatures = ImplPtr->API.GetDetectedFeatures(InFrame, Points3d, CameraPoints, Points3dReprojected, Visibility);
113 Если (!bFoundFeatures)
115   Возвращает false
118 Вызывает OutPoints3d.Reserve(Points3d.size())
119 Вызывает OutCameraPoints.Reserve(CameraPoints.size())
120 Вызывает OutPoints3dReprojected.Reserve(Points3dReprojected.size())
122 Записывает в OutPoints3d значение Private::PointsVectorToTArray3dPoints(Points3d)
124 Перебор — for (const std::vector<double>& Points : CameraPoints)
126   Вызывает OutCameraPoints.Add(Private::PointsVectorToTArrayPoints(Points))
129 Перебор — for (const std::vector<double>& Points : Points3dReprojected)
131   Вызывает OutPoints3dReprojected.Add(Private::PointsVectorToTArrayPoints(Points))
134 Возвращает true
```

<a id="sym-484616"></a>

## UE::Wrappers::PointsVectorToTArrayPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/MetaHumanStereoCalibrator.cpp, строка 12 · function

```
void UE::Wrappers::PointsVectorToTArrayPoints(const std::vector<double> & InPoints,TArray<FVector2D> & OutPoints)
```

AST · строки 12–24

```
14 Объявляет — std::size_t PointsSize = InPoints.size() / 2;
15 Вызывает OutPoints.Reserve(PointsSize)
17 Цикл — for (std::size_t PointIndex = 0; PointIndex < PointsSize; ++PointIndex)
19   Объявляет — double x = InPoints[PointIndex * 2];
20   Объявляет — double y = InPoints[PointIndex * 2 + 1];
22   Вызывает OutPoints.Emplace(FVector2D(x,y))
```

<a id="sym-484617"></a>

## UE::Wrappers::TArrayToPointsVector

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/MetaHumanStereoCalibrator.cpp, строка 26 · function

```
void UE::Wrappers::TArrayToPointsVector(const TArray<FVector2D> & InPoints,std::vector<double> & OutPoints)
```

AST · строки 26–34

```
28 Вызывает OutPoints.reserve(InPoints.Num() * 2)
29 Цикл — for (int32 PointIndex = 0; PointIndex < InPoints.Num(); PointIndex++)
31   Вызывает OutPoints.push_back(InPoints[PointIndex].X)
32   Вызывает OutPoints.push_back(InPoints[PointIndex].Y)
```

<a id="sym-484618"></a>

## UE::Wrappers::FMetaHumanStereoCalibrator::FMetaHumanStereoCalibrator

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/MetaHumanStereoCalibrator.cpp, строка 41 · function

```
UE::Wrappers::FMetaHumanStereoCalibrator::FMetaHumanStereoCalibrator()
```

AST · строки 41–44

```
43 Записывает в Impl значение MakePimpl<Private>()
```

<a id="sym-484619"></a>

## UE::Wrappers::FMetaHumanStereoCalibrator::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/MetaHumanStereoCalibrator.cpp, строка 46 · function

```
bool UE::Wrappers::FMetaHumanStereoCalibrator::Init(uint32 PatternWidth,uint32 PatternHeight,float SquareSize)
```

Возвращает результат Impl->API.Init с аргументами PatternWidth, PatternHeight, SquareSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает Impl->API.Init(PatternWidth, PatternHeight, SquareSize)
```

<a id="sym-484620"></a>

## UE::Wrappers::FMetaHumanStereoCalibrator::AddCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/MetaHumanStereoCalibrator.cpp, строка 51 · function

```
bool UE::Wrappers::FMetaHumanStereoCalibrator::AddCamera(const FString & InCameraName,uint32 InWidth,uint32 InHeight)
```

AST · строки 51–54

```
53 Возвращает Impl->API.AddCamera(TCHAR_TO_ANSI(*InCameraName), InWidth, InHeight)
```

<a id="sym-484621"></a>

## UE::Wrappers::FMetaHumanStereoCalibrator::DetectPattern

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/MetaHumanStereoCalibrator.cpp, строка 56 · function

```
bool UE::Wrappers::FMetaHumanStereoCalibrator::DetectPattern(const FString & InCameraName,const unsigned char * InImage,TArray<FVector2D> & OutCornerPoints,double & OutChessboardSharpness)
```

AST · строки 56–65

```
58 Объявляет — std::vector<double> DetectedPoints;
60 Объявляет — bool DetectionSucessful = Impl->API.DetectPattern(TCHAR_TO_ANSI(*InCameraName), InImage, DetectedPoints, OutChessboardSharpness);
62 Вызывает PointsVectorToTArrayPoints(DetectedPoints, OutCornerPoints)
64 Возвращает DetectionSucessful
```

<a id="sym-484622"></a>

## UE::Wrappers::FMetaHumanStereoCalibrator::Calibrate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/MetaHumanStereoCalibrator.cpp, строка 67 · function

```
bool UE::Wrappers::FMetaHumanStereoCalibrator::Calibrate(const TArray<TMap<FString,TArray<FVector2D>>> & InPointsPerCameraPerFrame,TArray<FCameraCalibration> & OutCalibrations,double & OutMse)
```

AST · строки 67–90

```
69 Объявляет — std::vector<std::map<std::string, std::vector<double>>> PointsVectorPerCameraPerFrame;
70 Объявляет — std::map<std::string, TITAN_API_NAMESPACE::OpenCVCameraD> Calibrations;
72 Перебор — for (const TMap<FString, TArray<FVector2D>>& PointsPerCamera : InPointsPerCameraPerFrame)
74   Объявляет — std::map<std::string, std::vector<double>>& PointsVectorPerCamera = PointsVectorPerCameraPerFrame.emplace_back();
75   Перебор — for (const TPair<FString, TArray<FVector2D>>& Points: PointsPerCamera)
77     Записывает в PointsVectorPerCamera[TCHAR_TO_ANSI(*Points.Key)] значение std::vector<double>()
78     Вызывает TArrayToPointsVector(Points.Value, PointsVectorPerCamera[TCHAR_TO_ANSI(*Points.Key)])
82 Объявляет — bool CalibrationSucessful = Impl->API.Calibrate(PointsVectorPerCameraPerFrame, Calibrations, OutMse);
84 Если (CalibrationSucessful)
86   Вызывает GetCalibrationsHelper(Calibrations, OutCalibrations)
89 Возвращает CalibrationSucessful
```

<a id="sym-484623"></a>

## UE::Wrappers::FMetaHumanStereoCalibrator::ExportCalibrations

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/MetaHumanStereoCalibrator.cpp, строка 92 · function

```
bool UE::Wrappers::FMetaHumanStereoCalibrator::ExportCalibrations(const TArray<FCameraCalibration> & InCalibrations,const FString & ExportFilepath)
```

AST · строки 92–97

```
94 Объявляет — std::map<std::string, TITAN_API_NAMESPACE::OpenCVCameraD> OpenCVCameras;
95 Вызывает SetCamerasHelper(InCalibrations, OpenCVCameras)
96 Возвращает Impl->API.ExportCalibrations(OpenCVCameras, TCHAR_TO_ANSI(*ExportFilepath))
```

<a id="sym-484624"></a>

## UE::Wrappers::SetCamerasHelper

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/SetCamerasHelper.cpp, строка 9 · function

```
void UE::Wrappers::SetCamerasHelper(const TArray<FCameraCalibration> & InCalibrations,std::map<std::string,TITAN_API_NAMESPACE::OpenCVCameraD> & OutCameras)
```

AST · строки 9–39

```
11 Вызывает OutCameras.clear()
13 Перебор — for (const FCameraCalibration& Calibration : InCalibrations)
15   Объявляет — TITAN_API_NAMESPACE::OpenCVCameraD Camera;
16   Записывает в Camera.width значение Calibration.ImageSize.X
17   Записывает в Camera.height значение Calibration.ImageSize.Y
18   Записывает в Camera.fx значение Calibration.FocalLength.X
19   Записывает в Camera.fy значение Calibration.FocalLength.Y
20   Записывает в Camera.cx значение Calibration.PrincipalPoint.X
21   Записывает в Camera.cy значение Calibration.PrincipalPoint.Y
22   Записывает в Camera.k1 значение Calibration.K1
23   Записывает в Camera.k2 значение Calibration.K2
24   Записывает в Camera.k3 значение Calibration.K3
25   Записывает в Camera.p1 значение Calibration.P1
26   Записывает в Camera.p2 значение Calibration.P2
29   Цикл — for (int32 Row = 0; Row < 4; Row++)
31     Цикл — for (int32 Col = 0; Col < 4; Col++)
33       Записывает в Camera.Extrinsics[Row * 4 + Col] значение Calibration.Transform.M[Row][Col]
37   Записывает в OutCameras[TCHAR_TO_ANSI(*Calibration.CameraId)] значение Camera
```

<a id="sym-484625"></a>

## UE::Wrappers::GetCalibrationsHelper

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/SetCamerasHelper.cpp, строка 41 · function

```
void UE::Wrappers::GetCalibrationsHelper(const std::map<std::string,TITAN_API_NAMESPACE::OpenCVCameraD> & InCameras,TArray<FCameraCalibration> & OutCalibrations)
```

AST · строки 41–67

```
43 Вызывает OutCalibrations.Empty()
44 Перебор — for (const std::pair<const std::string, TITAN_API_NAMESPACE::OpenCVCameraD>& InCamera : InCameras)
46   Объявляет — FCameraCalibration Calibration;
47   Записывает в Calibration.CameraId значение FString(InCamera.first.c_str())
48   Записывает в Calibration.CameraType значение FCameraCalibration::EType::Video
49   Записывает в Calibration.ImageSize значение FVector2D(InCamera.second.width, InCamera.second.height)
50   Записывает в Calibration.FocalLength значение FVector2D(InCamera.second.fx, InCamera.second.fx)
51   Записывает в Calibration.PrincipalPoint значение FVector2D(InCamera.second.cx, InCamera.second.cy)
52   Записывает в Calibration.K1 значение InCamera.second.k1
53   Записывает в Calibration.K2 значение InCamera.second.k2
54   Записывает в Calibration.K3 значение InCamera.second.k3
55   Записывает в Calibration.P1 значение InCamera.second.p1
56   Записывает в Calibration.P2 значение InCamera.second.p2
58   Цикл — for (int32 Col = 0; Col < 4; Col++)
60     Цикл — for (int32 Row = 0; Row < 4; Row++)
62       Записывает в Calibration.Transform.M[Row][Col] значение InCamera.second.Extrinsics[Col * 4 + Row]
62       Операция — ;
65   Вызывает OutCalibrations.Add(Calibration)
```

<a id="sym-484626"></a>

## UE::Wrappers::SetCamerasHelper

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/SetCamerasHelper.h, строка 20 · prototype

```
void UE::Wrappers::SetCamerasHelper(const TArray<FCameraCalibration> & InCalibrations,std::map<std::string,TITAN_API_NAMESPACE::OpenCVCameraD> & OutCameras)
```

[Разбор связанной реализации](symbols-0485.md#sym-484624)

Комментарий исходника

```
Convert the array of camera calibrations into the form required to pass to the titan API
@param[in] InCalibration An array of camera calibrations.
@param[out] OutCameras The cameras in the form required by the titan API
```

<a id="sym-484627"></a>

## UE::Wrappers::GetCalibrationsHelper

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/SetCamerasHelper.h, строка 27 · prototype

```
void UE::Wrappers::GetCalibrationsHelper(const std::map<std::string,TITAN_API_NAMESPACE::OpenCVCameraD> & InCameras,TArray<FCameraCalibration> & OutCalibrations)
```

[Разбор связанной реализации](symbols-0485.md#sym-484625)

Комментарий исходника

```
Convert a map of the titan API cameras to an array of camera calibrations
@param[in] InCameras A map of the cameras in form given by the titan API
@param[out] OutCalibrations An array of camera calibrations
```

<a id="sym-484628"></a>

## TITAN_API_NAMESPACE::CameraUndistortion::CameraUndistortion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/CameraUndistortion.cpp, строка 25 · function

```
TITAN_API_NAMESPACE::CameraUndistortion::CameraUndistortion()
```

AST · строки 25–27

```
26 Инициализирует — : m(new Private)
27 Пустое тело функции.
```

<a id="sym-484629"></a>

## TITAN_API_NAMESPACE::CameraUndistortion::~CameraUndistortion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/CameraUndistortion.cpp, строка 29 · function

```
TITAN_API_NAMESPACE::CameraUndistortion::~CameraUndistortion()
```

AST · строки 29–36

```
31 Если (m)
33   Операция — delete m
34   Записывает в m значение nullptr
```

<a id="sym-484630"></a>

## TITAN_API_NAMESPACE::CameraUndistortion::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/CameraUndistortion.cpp, строка 38 · function

```
bool TITAN_API_NAMESPACE::CameraUndistortion::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-484631"></a>

## TITAN_API_NAMESPACE::CameraUndistortion::Reset

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/CameraUndistortion.cpp, строка 40 · function

```
void TITAN_API_NAMESPACE::CameraUndistortion::Reset()
```

AST · строки 40–44

```
42 Вызывает m->cameras.clear()
43 Вызывает m->undistortionMaps.clear()
```

<a id="sym-484632"></a>

## TITAN_API_NAMESPACE::CameraUndistortion::AddCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/CameraUndistortion.cpp, строка 46 · function

```
void TITAN_API_NAMESPACE::CameraUndistortion::AddCamera(const char * InCameraName,const OpenCVCamera & InCameraParameters)
```

AST с фрагментами · строки 46–58

```
48 Операция — TITAN_RESET_ERROR
49 Вызывает TITAN_CHECK_OR_RETURN(InCameraName, , "invalid filename")
50 Объявляет — MetaShapeCamera<float> camera = OpenCVCamera2MetaShapeCamera<float>(InCameraName, InCameraParameters);
51 Вызывает m->cameras.emplace(camera.Label(), std::move(camera))
53 Объявляет — auto undistortionMapIt = m->undistortionMaps.find(InCameraName);
54 Если (undistortionMapIt != m->undistortionMaps.end())
56   Вызывает m->undistortionMaps.erase(undistortionMapIt)
```

<a id="sym-484633"></a>

## TITAN_API_NAMESPACE::CameraUndistortion::UndistortImage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/CameraUndistortion.cpp, строка 60 · function

```
bool TITAN_API_NAMESPACE::CameraUndistortion::UndistortImage(const char * InCameraName,const unsigned char * ImageDataIn,unsigned char * ImageDataOut)
```

AST · строки 60–118

```
62 Операция — TITAN_RESET_ERROR
63 Вызывает TITAN_CHECK_OR_RETURN(InCameraName, false, "invalid camera name")
64 Вызывает TITAN_CHECK_OR_RETURN(ImageDataIn, false, "invalid image data")
65 Вызывает TITAN_CHECK_OR_RETURN(ImageDataOut, false, "invalid image data")
67 Объявляет — auto cameraIt = m->cameras.find(InCameraName);
68 Вызывает TITAN_CHECK_OR_RETURN(cameraIt != m->cameras.end(), false, "camera {} does not exist", InCameraName)
70 Объявляет — const MetaShapeCamera<float>& camera = cameraIt->second;
72 Объявляет — auto undistortionMapIt = m->undistortionMaps.find(InCameraName);
73 Если (undistortionMapIt == m->undistortionMaps.end())
75   Объявляет — Eigen::Matrix<Eigen::Vector2f, -1, -1> undistortionMap(camera.Width(), camera.Height());
76   Цикл — for (int y = 0; y < camera.Height(); ++y)
78     Цикл — for (int x = 0; x < camera.Width(); ++x)
80       Объявляет — Eigen::Vector2f distortedPixelPosition = camera.Distort(Eigen::Vector2f(x + 0.5f, y + 0.5f)) - Eigen::Vector2f(0.5f, 0.5f);
82       Записывает в undistortionMap(x, y) значение distortedPixelPosition
83       Записывает в undistortionMap(x, y)[0] значение std::clamp<float>(undistortionMap(x, y)[0], 0, camera.Width() - 1.001f)
84       Записывает в undistortionMap(x, y)[1] значение std::clamp<float>(undistortionMap(x, y)[1], 0, camera.Height() - 1.001f)
88   Записывает в undistortionMapIt значение m->undistortionMaps.emplace(camera.Label(), std::move(undistortionMap)).first
91 Объявляет — const Eigen::Matrix<Eigen::Vector2f, -1, -1>& undistortionMap = undistortionMapIt->second;
92 Объявляет — const int numChannels = 4;
94 Цикл — for (int y = 0; y < camera.Height(); ++y)
96   Цикл — for (int x = 0; x < camera.Width(); ++x)
98     Объявляет — const Eigen::Vector2f pix = undistortionMap(x, y);
99     Объявляет — const int tx = int(pix[0]);
100     Объявляет — const int ty = int(pix[1]);
101     Объявляет — const float wx1 = pix[0] - float(tx);
102     Объявляет — const float wy1 = pix[1] - float(ty);
103     Объявляет — const float wx0 = float(1) - wx1;
104     Объявляет — const float wy0 = float(1) - wy1;
105     Цикл — for (int k = 0; k < 4; ++k)
107       Объявляет — float v00 = float(ImageDataIn[((ty + 0) * camera.Width() + tx + 0) * numChannels + k]);
108       Объявляет — float v01 = float(ImageDataIn[((ty + 0) * camera.Width() + tx + 1) * numChannels + k]);
109       Объявляет — float v10 = float(ImageDataIn[((ty + 1) * camera.Width() + tx + 0) * numChannels + k]);
110       Объявляет — float v11 = float(ImageDataIn[((ty + 1) * camera.Width() + tx + 1) * numChannels + k]);
111       Объявляет — float output = wx0 * wy0 * v00 + wx1 * wy0 * v01 + wx0 * wy1 * v10 + wx1 * wy1 * v11;
112       Записывает в ImageDataOut[(y * camera.Width() + x) * numChannels + k] значение uint8_t(output)
117 Возвращает true
```

<a id="sym-484634"></a>

## TITAN_API_NAMESPACE::CameraUndistortion::UndistortPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/CameraUndistortion.cpp, строка 120 · function

```
bool TITAN_API_NAMESPACE::CameraUndistortion::UndistortPoints(const char * InCameraName,int32_t InNumPoints,const float * InPointsData,float * OutPointsData) const
```

AST · строки 120–141

```
122 Операция — TITAN_RESET_ERROR
123 Вызывает TITAN_CHECK_OR_RETURN(InCameraName, false, "invalid camera name")
124 Вызывает TITAN_CHECK_OR_RETURN(InNumPoints >= 0, false, "invalid number of points")
125 Вызывает TITAN_CHECK_OR_RETURN(InPointsData, false, "invalid points data")
126 Вызывает TITAN_CHECK_OR_RETURN(OutPointsData, false, "invalid points data")
128 Объявляет — auto cameraIt = m->cameras.find(InCameraName);
129 Вызывает TITAN_CHECK_OR_RETURN(cameraIt != m->cameras.end(), false, "camera {} does not exist", InCameraName)
131 Объявляет — const MetaShapeCamera<float>& camera = cameraIt->second;
132 Объявляет — Eigen::Map<const Eigen::Matrix<float, 2, -1>> inPoints(InPointsData, 2, InNumPoints);
133 Объявляет — Eigen::Map<Eigen::Matrix<float, 2, -1>> outPoints(OutPointsData, 2, InNumPoints);
135 Цикл — for (int32_t i = 0; i < InNumPoints; ++i)
137   Записывает в outPoints.col(i) значение camera.Undistort(inPoints.col(i))
140 Возвращает true
```

<a id="sym-484635"></a>

## TITAN_API_NAMESPACE::CameraUndistortion::CameraUndistortion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/CameraUndistortion.h, строка 15 · prototype

```
TITAN_API_NAMESPACE::CameraUndistortion::CameraUndistortion()
```

[Разбор связанной реализации](symbols-0485.md#sym-484628)

<a id="sym-484636"></a>

## TITAN_API_NAMESPACE::CameraUndistortion::~CameraUndistortion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/CameraUndistortion.h, строка 16 · prototype

```
TITAN_API_NAMESPACE::CameraUndistortion::~CameraUndistortion()
```

[Разбор связанной реализации](symbols-0485.md#sym-484629)

<a id="sym-484637"></a>

## TITAN_API_NAMESPACE::CameraUndistortion::CameraUndistortion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/CameraUndistortion.h, строка 17 · prototype

```
TITAN_API_NAMESPACE::CameraUndistortion::CameraUndistortion(CameraUndistortion &&)
```

Явное объявление · строки 17–17

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-484638"></a>

## TITAN_API_NAMESPACE::CameraUndistortion::CameraUndistortion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/CameraUndistortion.h, строка 18 · prototype

```
TITAN_API_NAMESPACE::CameraUndistortion::CameraUndistortion(const CameraUndistortion &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-484639"></a>

## TITAN_API_NAMESPACE::CameraUndistortion::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/CameraUndistortion.h, строка 19 · prototype

```
CameraUndistortion & TITAN_API_NAMESPACE::CameraUndistortion::operator =(CameraUndistortion &&)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-484640"></a>

## TITAN_API_NAMESPACE::CameraUndistortion::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/CameraUndistortion.h, строка 20 · prototype

```
CameraUndistortion & TITAN_API_NAMESPACE::CameraUndistortion::operator =(const CameraUndistortion &)
```

Явное объявление · строки 20–20

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-484641"></a>

## TITAN_API_NAMESPACE::CameraUndistortion::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/CameraUndistortion.h, строка 26 · prototype

```
bool TITAN_API_NAMESPACE::CameraUndistortion::Init()
```

[Разбор связанной реализации](symbols-0485.md#sym-484630)

Комментарий исходника

```
Initialize camera undistortion.
@returns True if initialization is successful, False otherwise.
```

<a id="sym-484642"></a>

## TITAN_API_NAMESPACE::CameraUndistortion::Reset

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/CameraUndistortion.h, строка 31 · prototype

```
void TITAN_API_NAMESPACE::CameraUndistortion::Reset()
```

[Разбор связанной реализации](symbols-0485.md#sym-484631)

Комментарий исходника

```
Remove all cameras.
```

<a id="sym-484643"></a>

## TITAN_API_NAMESPACE::CameraUndistortion::AddCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/CameraUndistortion.h, строка 36 · prototype

```
void TITAN_API_NAMESPACE::CameraUndistortion::AddCamera(const char * InCameraName,const OpenCVCamera & InCameraParameters)
```

[Разбор связанной реализации](symbols-0485.md#sym-484632)

Комментарий исходника

```
Add a camera with name @p InCameraName and camera parameters @p InCameraParameters
```

<a id="sym-484644"></a>

## TITAN_API_NAMESPACE::CameraUndistortion::UndistortImage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/CameraUndistortion.h, строка 43 · prototype

```
bool TITAN_API_NAMESPACE::CameraUndistortion::UndistortImage(const char * InCameraName,const unsigned char * InImageData,unsigned char * OutImageData)
```

[Разбор связанной реализации](symbols-0485.md#sym-484633)

Комментарий исходника

```
Undistorts the image @p InImageData using the parameters of camera @p InCameraName and saves it to @p OutImageData.
The images need have format RGBA uint8, though each channel is interpolated independently including the alpha channel.
@returns True if image was undistorted, False if @p InCameraName was not added via AddCamera().
```

<a id="sym-484645"></a>

## TITAN_API_NAMESPACE::CameraUndistortion::UndistortPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/CameraUndistortion.h, строка 49 · prototype

```
bool TITAN_API_NAMESPACE::CameraUndistortion::UndistortPoints(const char * InCameraName,int32_t InNumPoints,const float * InPointsData,float * OutPointsData) const
```

[Разбор связанной реализации](symbols-0485.md#sym-484634)

Комментарий исходника

```
Undistort the @p InNumPoints number of points @p InPointsData using the parameters of camera @p InCameraName and outputs it to @p OutPointsData
@returns True if the points were undistorted, False if @p InCameraName was not added via AddCamera().
```

<a id="sym-484646"></a>

## TITAN_API_NAMESPACE::PointsVectorToEigen

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 18 · function

```
Eigen::MatrixX<double> TITAN_API_NAMESPACE::PointsVectorToEigen(const std::vector<double> & InPoints)
```

AST · строки 18–32

```
20 Объявляет — Eigen::MatrixX<double> OutPoints;
22 Объявляет — size_t PointsSize = InPoints.size() / 2;
23 Вызывает OutPoints.resize(PointsSize, 2)
25 Цикл — for (size_t Index = 0; Index < PointsSize; ++Index)
27   Записывает в OutPoints(Index, 0) значение InPoints[(Index * 2)]
28   Записывает в OutPoints(Index, 1) значение InPoints[(Index * 2) + 1]
31 Возвращает OutPoints
```

<a id="sym-484647"></a>

## TITAN_API_NAMESPACE::PointsVectorToEigenVector

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 34 · function

```
std::vector<Eigen::Vector2<double>> TITAN_API_NAMESPACE::PointsVectorToEigenVector(const std::vector<double> & InPoints)
```

AST · строки 34–48

```
36 Объявляет — std::vector<Eigen::Vector2<double>> OutPoints;
38 Объявляет — size_t PointsSize = InPoints.size() / 2;
39 Вызывает OutPoints.resize(PointsSize)
41 Цикл — for (size_t Index = 0; Index < PointsSize; ++Index)
43   Записывает в OutPoints[Index](0) значение InPoints[(Index * 2)]
44   Записывает в OutPoints[Index](1) значение InPoints[(Index * 2) + 1]
47 Возвращает OutPoints
```

<a id="sym-484648"></a>

## TITAN_API_NAMESPACE::Points3dVectorToEigen

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 50 · function

```
Eigen::MatrixX<double> TITAN_API_NAMESPACE::Points3dVectorToEigen(const std::vector<double> & InPoints)
```

AST · строки 50–65

```
52 Объявляет — Eigen::MatrixX<double> OutPoints;
54 Объявляет — size_t PointsSize = InPoints.size() / 3;
55 Вызывает OutPoints.resize(PointsSize, 3)
57 Цикл — for (size_t Index = 0; Index < PointsSize; ++Index)
59   Записывает в OutPoints(Index, 0) значение InPoints[(Index * 3)]
60   Записывает в OutPoints(Index, 1) значение InPoints[(Index * 3) + 1]
61   Записывает в OutPoints(Index, 2) значение InPoints[(Index * 3) + 2]
64 Возвращает OutPoints
```

<a id="sym-484649"></a>

## TITAN_API_NAMESPACE::PrepackBundleAdjustmentParameters

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 67 · function

```
void TITAN_API_NAMESPACE::PrepackBundleAdjustmentParameters(const std::map<size_t,std::vector<double>> & InPoints3d,const std::map<size_t,std::vector<std::vector<double>>> & InCameraPoints,const std::map<size_t,std::vector<std::vector<bool>>> & InVisibility,const FBBundleAdjustmentParameters & InParams,std::vector<Eigen::MatrixX<double>> & OutPoints3d,std::vector<std::vector<Eigen::MatrixX<double>>> & OutImagePoints,std::vector<std::vector<std::vector<bool>>> & OutVisibility,calib::FBBAParams & OutParams)
```

AST · строки 67–134

```
76 Записывает в OutParams.iterations значение InParams.Iterations
77 Записывает в OutParams.frameNum значение InParams.NumberOfFrames
78 Записывает в OutParams.fixedIntrinsicIndices значение InParams.FixedIntrinsicIndices
79 Записывает в OutParams.fixedDistortionIndices значение InParams.FixedDistortionIndices
80 Записывает в OutParams.fixedScale значение InParams.bFixedScale && !InParams.ReferencePoints.empty()
81 Записывает в OutParams.referenceDistance значение InParams.ReferenceDistance
83 Вызывает std::transform(InParams.ReferencePoints.begin(), InParams.ReferencePoints.end(), std::back_inserter(OutParams.referencePoints), [](const std::vector<std::vector<double>>& InPerFrameReferencePoints) { std::vector<std::vector<Eigen::Vector2<double>>> CameraReferencePoints; for (const std::vector<double>& VectorCameraPoints : InPerFrameReferencePoints) { CameraReferencePoints.push_back(PointsVectorToEigenVector(VectorCameraPoints)); } return CameraReferencePoints; })
98 Вызывает std::transform(InPoints3d.begin(), InPoints3d.end(), std::back_inserter(OutPoints3d), [](const std::pair<size_t, std::vector<double>>& InPoint3dPair) { return Points3dVectorToEigen(InPoint3dPair.second); })
106 Вызывает std::transform(InCameraPoints.begin(), InCameraPoints.end(), std::back_inserter(OutImagePoints), [](const std::pair<size_t, std::vector<std::vector<double>>>& InPerCameraPointsPair) { std::vector<Eigen::MatrixX<double>> CameraPoints; for (const std::vector<double>& VectorCameraPoints : InPerCameraPointsPair.second) { CameraPoints.push_back(PointsVectorToEigen(VectorCameraPoints)); } return CameraPoints; })
121 Вызывает std::transform(InVisibility.begin(), InVisibility.end(), std::back_inserter(OutVisibility), [](const std::pair<size_t, std::vector<std::vector<bool>>>& InPerCameraVisibilityPair) { std::vector<std::vector<bool>> PerCameraVisibility; for (const std::vector<bool>& VectorCameraVisibility : InPerCameraVisibilityPair.second) { PerCameraVisibility.push_back(VectorCameraVisibility); } return PerCameraVisibility; })
```

<a id="sym-484650"></a>

## TITAN_API_NAMESPACE::PrepackBundleAdjustmentParameters::__anon5cfb548c0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 87 · function

```
TITAN_API_NAMESPACE::PrepackBundleAdjustmentParameters::__anon5cfb548c0102(const std::vector<std::vector<double>>& InPerFrameReferencePoints)
```

Лямбда AST · строки 87–96

```
86 Захват лямбды — []
88 Объявляет — std::vector<std::vector<Eigen::Vector2<double>>> CameraReferencePoints;
90 Перебор — for (const std::vector<double>& VectorCameraPoints : InPerFrameReferencePoints)
92   Вызывает CameraReferencePoints.push_back(PointsVectorToEigenVector(VectorCameraPoints))
95 Возвращает CameraReferencePoints
```

<a id="sym-484651"></a>

## TITAN_API_NAMESPACE::PrepackBundleAdjustmentParameters::__anon5cfb548c0202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 102 · function

```
TITAN_API_NAMESPACE::PrepackBundleAdjustmentParameters::__anon5cfb548c0202(const std::pair<size_t, std::vector<double>>& InPoint3dPair)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — []
103 Возвращает Points3dVectorToEigen(InPoint3dPair.second)
```

<a id="sym-484652"></a>

## TITAN_API_NAMESPACE::PrepackBundleAdjustmentParameters::__anon5cfb548c0302

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 110 · function

```
TITAN_API_NAMESPACE::PrepackBundleAdjustmentParameters::__anon5cfb548c0302(const std::pair<size_t, std::vector<std::vector<double>>>& InPerCameraPointsPair)
```

Лямбда AST · строки 110–119

```
109 Захват лямбды — []
111 Объявляет — std::vector<Eigen::MatrixX<double>> CameraPoints;
113 Перебор — for (const std::vector<double>& VectorCameraPoints : InPerCameraPointsPair.second)
115   Вызывает CameraPoints.push_back(PointsVectorToEigen(VectorCameraPoints))
118 Возвращает CameraPoints
```

<a id="sym-484653"></a>

## TITAN_API_NAMESPACE::PrepackBundleAdjustmentParameters::__anon5cfb548c0402

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 124 · function

```
TITAN_API_NAMESPACE::PrepackBundleAdjustmentParameters::__anon5cfb548c0402(const std::pair<size_t, std::vector<std::vector<bool>>>& InPerCameraVisibilityPair)
```

Лямбда AST · строки 124–133

```
123 Захват лямбды — []
125 Объявляет — std::vector<std::vector<bool>> PerCameraVisibility;
127 Перебор — for (const std::vector<bool>& VectorCameraVisibility : InPerCameraVisibilityPair.second)
129   Вызывает PerCameraVisibility.push_back(VectorCameraVisibility)
132 Возвращает PerCameraVisibility
```

<a id="sym-484654"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::Private::UnpackCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 140 · prototype

```
void TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::Private::UnpackCameras(std::vector<Eigen::Matrix3<double>> & OutIntrisicsVector,std::vector<Eigen::VectorX<double>> & OutDistortionVector,std::vector<Eigen::Matrix4<double>> & OutExtrinsicsVector)
```

[Разбор связанной реализации](symbols-0485.md#sym-484656)

<a id="sym-484655"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::Private::PackCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 144 · prototype

```
void TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::Private::PackCameras(const std::vector<Eigen::Matrix3<double>> & InIntrisicsVector,const std::vector<Eigen::VectorX<double>> & InDistortionVector,const std::vector<Eigen::Matrix4<double>> & InExtrinsicsVector)
```

[Разбор связанной реализации](symbols-0485.md#sym-484657)

<a id="sym-484656"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::Private::UnpackCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 149 · function

```
void TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::Private::UnpackCameras(std::vector<Eigen::Matrix3<double>> & OutIntrisicsVector,std::vector<Eigen::VectorX<double>> & OutDistortionVector,std::vector<Eigen::Matrix4<double>> & OutExtrinsicsVector)
```

Границы Ctags · строки 149–168

```
153 Цикл — for (size_t Index = 0; Index < MetaShapeCalibrationInformation.size(); ++Index)
155   Объявляет — Eigen::Matrix3<double> Intrisics;
156   Объявляет — Eigen::VectorX<double> Distortion;
157   Объявляет — Eigen::Matrix4<double> Extrinsics;
159   Объявляет — const MetaShapeCamera<double>& Camera = MetaShapeCalibrationInformation[Index];
161   Вызывает calib::rfm::adjustNlsCamera(Camera, Intrisics, Distortion)
162   Записывает в Extrinsics значение Camera.Extrinsics().Matrix()
164   Вызывает OutIntrisicsVector.push_back(std::move(Intrisics))
165   Вызывает OutDistortionVector.push_back(std::move(Distortion))
166   Вызывает OutExtrinsicsVector.push_back(std::move(Extrinsics))
```

<a id="sym-484657"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::Private::PackCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 170 · function

```
void TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::Private::PackCameras(const std::vector<Eigen::Matrix3<double>> & InIntrisicsVector,const std::vector<Eigen::VectorX<double>> & InDistortionVector,const std::vector<Eigen::Matrix4<double>> & InExtrinsicsVector)
```

Границы Ctags · строки 170–182

```
174 Цикл — for (size_t Index = 0; Index < MetaShapeCalibrationInformation.size(); ++Index)
176   Объявляет — MetaShapeCamera<double>& Camera = MetaShapeCalibrationInformation[Index];
178   Вызывает Camera.SetIntrinsics(InIntrisicsVector[Index])
179   Вызывает Camera.SetRadialDistortion(InDistortionVector[Index])
180   Вызывает Camera.SetExtrinsics(InExtrinsicsVector[Index])
```

<a id="sym-484658"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::FeatureBasedBundleAdjustment

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 184 · function

```
TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::FeatureBasedBundleAdjustment()
```

AST · строки 184–187

```
185 Инициализирует — : pImpl(new Private())
186 Пустое тело функции.
```

<a id="sym-484659"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::~FeatureBasedBundleAdjustment

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 189 · function

```
TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::~FeatureBasedBundleAdjustment()
```

AST · строки 189–196

```
191 Если (pImpl)
193   Операция — delete pImpl
194   Записывает в pImpl значение nullptr
```

<a id="sym-484660"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::FeatureBasedBundleAdjustment

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 198 · function

```
TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::FeatureBasedBundleAdjustment(FeatureBasedBundleAdjustment && InOther)
```

AST · строки 198–202

```
199 Инициализирует — : pImpl(InOther.pImpl)
201 Записывает в InOther.pImpl значение nullptr
```

<a id="sym-484661"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 204 · function

```
FeatureBasedBundleAdjustment & TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::operator =(FeatureBasedBundleAdjustment && InOther)
```

Границы Ctags · строки 204–221

```
206 Если (this == &InOther)
208   Возвращает *this
211 Если (pImpl)
213   Операция — delete pImpl
214   Записывает в pImpl значение nullptr
217 Записывает в pImpl значение InOther.pImpl
218 Записывает в InOther.pImpl значение nullptr
220 Возвращает *this
```

<a id="sym-484662"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 223 · function

```
bool TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::Init(const std::map<std::string,OpenCVCameraD> & InCalibrationInformation)
```

AST · строки 223–239

```
225 Если (InCalibrationInformation.empty())
227   Возвращает false
230 Вызывает std::transform(InCalibrationInformation.begin(), InCalibrationInformation.end(), std::back_inserter(pImpl->MetaShapeCalibrationInformation), [](const std::pair<std::string, OpenCVCameraD>& InElem) { return OpenCVCamera2MetaShapeCamera<double, double>(InElem.first.c_str(), InElem.second); })
238 Возвращает true
```

<a id="sym-484663"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::Init::__anon5cfb548c0502

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 234 · function

```
TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::Init::__anon5cfb548c0502(const std::pair<std::string, OpenCVCameraD>& InElem)
```

Лямбда AST · строки 234–236

```
233 Захват лямбды — []
235 Возвращает OpenCVCamera2MetaShapeCamera<double, double>(InElem.first.c_str(), InElem.second)
```

<a id="sym-484664"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::BundleAdjustment

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 241 · function

```
bool TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::BundleAdjustment(const std::map<size_t,std::vector<double>> & InPoints3d,const std::map<size_t,std::vector<std::vector<double>>> & InCameraPoints,const std::map<size_t,std::vector<std::vector<bool>>> & InVisibility,const FBFullBundleAdjustmentParameters & InParams,double & OutMse)
```

AST · строки 241–288

```
247 Если (InParams.NumberOfFrames == 0)
249   Возвращает false
252 Защищённый блок — try
254   Операция — TITAN_RESET_ERROR
256   Объявляет — std::vector<Eigen::Matrix3<double>> IntrisicsVector;
257   Объявляет — std::vector<Eigen::VectorX<double>> DistortionVector;
258   Объявляет — std::vector<Eigen::Matrix4<double>> ExtrinsicsVector;
259   Вызывает pImpl->UnpackCameras(IntrisicsVector, DistortionVector, ExtrinsicsVector)
261   Объявляет — calib::FBBAParams Params;
262   Объявляет — std::vector<Eigen::MatrixX<double>> Points3d;
263   Объявляет — std::vector<std::vector<Eigen::MatrixX<double>>> ImagePoints;
264   Объявляет — std::vector<std::vector<std::vector<bool>>> Visibility;
266   Вызывает PrepackBundleAdjustmentParameters(InPoints3d, InCameraPoints, InVisibility, InParams, Points3d, ImagePoints, Visibility, Params)
269   Записывает в Params.optimizeIntrinsics значение InParams.bOptimizeIntrinsics
270   Записывает в Params.optimizeDistortion значение InParams.bOptimizeDistortion
271   Записывает в Params.optimizePoints значение InParams.bOptimizePoints
273   Объявляет — std::optional<double> Mse = calib::featureBundleAdjustment(Points3d, ImagePoints, Visibility, IntrisicsVector, ExtrinsicsVector, DistortionVector, Params);
274   Если (!Mse.has_value())
276     Возвращает false
279   Записывает в OutMse значение Mse.value()
280   Вызывает pImpl->PackCameras(IntrisicsVector, DistortionVector, ExtrinsicsVector)
282   Возвращает true
284   Обработчик исключения — catch (const std::exception& InException)
286     Вызывает TITAN_HANDLE_EXCEPTION("Failed to do the bundle adjustment: {}", InException.what())
```

<a id="sym-484665"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::RunPipeline

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 290 · function

```
bool TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::RunPipeline(const std::map<size_t,std::vector<double>> & InPoints3d,const std::map<size_t,std::vector<std::vector<double>>> & InCameraPoints,const std::map<size_t,std::vector<std::vector<bool>>> & InVisibility,const FBBundleAdjustmentParameters & InParams,double & OutMse)
```

AST · строки 290–367

```
296 Если (InParams.NumberOfFrames == 0)
298   Возвращает false
301 Защищённый блок — try
303   Операция — TITAN_RESET_ERROR
305   Объявляет — std::vector<Eigen::Matrix3<double>> IntrisicsVector;
306   Объявляет — std::vector<Eigen::VectorX<double>> DistortionVector;
307   Объявляет — std::vector<Eigen::Matrix4<double>> ExtrinsicsVector;
308   Вызывает pImpl->UnpackCameras(IntrisicsVector, DistortionVector, ExtrinsicsVector)
310   Объявляет — calib::FBBAParams Params;
311   Объявляет — std::vector<Eigen::MatrixX<double>> Points3d;
312   Объявляет — std::vector<std::vector<Eigen::MatrixX<double>>> ImagePoints;
313   Объявляет — std::vector<std::vector<std::vector<bool>>> Visibility;
315   Вызывает PrepackBundleAdjustmentParameters(InPoints3d, InCameraPoints, InVisibility, InParams, Points3d, ImagePoints, Visibility, Params)
318   Объявляет — bool fixedScale = Params.fixedScale;
321   Записывает в Params.optimizeIntrinsics значение false
322   Записывает в Params.optimizeDistortion значение false
323   Записывает в Params.optimizePoints значение true
326   Записывает в Params.fixedScale значение false
328   Объявляет — std::optional<double> Mse = calib::featureBundleAdjustment(Points3d, ImagePoints, Visibility, IntrisicsVector, ExtrinsicsVector, DistortionVector, Params);
329   Если (!Mse.has_value())
331     Возвращает false
335   Записывает в Params.optimizeIntrinsics значение true
336   Записывает в Params.optimizeDistortion значение true
337   Записывает в Params.optimizePoints значение false
338   Записывает в Params.fixedScale значение fixedScale
340   Записывает в Mse значение calib::featureBundleAdjustment(Points3d, ImagePoints, Visibility, IntrisicsVector, ExtrinsicsVector, DistortionVector, Params)
341   Если (!Mse.has_value())
343     Возвращает false
347   Записывает в Params.optimizeIntrinsics значение true
348   Записывает в Params.optimizeDistortion значение true
349   Записывает в Params.optimizePoints значение true
350   Записывает в Params.fixedScale значение fixedScale
352   Записывает в Mse значение calib::featureBundleAdjustment(Points3d, ImagePoints, Visibility, IntrisicsVector, ExtrinsicsVector, DistortionVector, Params)
353   Если (!Mse.has_value())
355     Возвращает false
358   Записывает в OutMse значение Mse.value()
359   Вызывает pImpl->PackCameras(IntrisicsVector, DistortionVector, ExtrinsicsVector)
361   Возвращает true
363   Обработчик исключения — catch (const std::exception& InException)
365     Вызывает TITAN_HANDLE_EXCEPTION("Failed to do the bundle adjustment: {}", InException.what())
```

<a id="sym-484666"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::GetCalibrationInfo

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 369 · function

```
bool TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::GetCalibrationInfo(std::map<std::string,OpenCVCameraD> & OutCalibrationInformation)
```

AST · строки 369–385

```
371 Если (pImpl->MetaShapeCalibrationInformation.empty())
373   Возвращает false
376 Вызывает std::transform(pImpl->MetaShapeCalibrationInformation.begin(), pImpl->MetaShapeCalibrationInformation.end(), std::inserter(OutCalibrationInformation, OutCalibrationInformation.end()), [](const MetaShapeCamera<double>& InCamera) { return MetaShape2OpenCVCamera<double, double>(InCamera); })
384 Возвращает true
```

<a id="sym-484667"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::GetCalibrationInfo::__anon5cfb548c0602

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.cpp, строка 380 · function

```
TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::GetCalibrationInfo::__anon5cfb548c0602(const MetaShapeCamera<double>& InCamera)
```

Лямбда AST · строки 380–382

```
379 Захват лямбды — []
381 Возвращает MetaShape2OpenCVCamera<double, double>(InCamera)
```

<a id="sym-484668"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::FeatureBasedBundleAdjustment

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.h, строка 42 · prototype

```
TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::FeatureBasedBundleAdjustment()
```

[Разбор связанной реализации](symbols-0485.md#sym-484658)

<a id="sym-484669"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::~FeatureBasedBundleAdjustment

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.h, строка 43 · prototype

```
TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::~FeatureBasedBundleAdjustment()
```

[Разбор связанной реализации](symbols-0485.md#sym-484659)

<a id="sym-484670"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::FeatureBasedBundleAdjustment

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.h, строка 45 · prototype

```
TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::FeatureBasedBundleAdjustment(FeatureBasedBundleAdjustment && InOther)
```

[Разбор связанной реализации](symbols-0485.md#sym-484660)

<a id="sym-484671"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.h, строка 46 · prototype

```
FeatureBasedBundleAdjustment & TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::operator =(FeatureBasedBundleAdjustment && InOther)
```

[Разбор связанной реализации](symbols-0485.md#sym-484661)

<a id="sym-484672"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::FeatureBasedBundleAdjustment

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.h, строка 48 · prototype

```
TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::FeatureBasedBundleAdjustment(const FeatureBasedBundleAdjustment &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-484673"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.h, строка 49 · prototype

```
FeatureBasedBundleAdjustment & TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::operator =(const FeatureBasedBundleAdjustment &)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-484674"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.h, строка 56 · prototype

```
bool TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::Init(const std::map<std::string,OpenCVCameraD> & InCalibrationInformation)
```

[Разбор связанной реализации](symbols-0485.md#sym-484662)

Комментарий исходника

```
Initializes Feature Based Bundle Adjustment using calibration information from each camera
@param[in] InCalibrationInformation A map of calibration information for each camera
@returns True if initialization is successful, False otherwise.
```

<a id="sym-484675"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::BundleAdjustment

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.h, строка 67 · prototype

```
bool TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::BundleAdjustment(const std::map<size_t,std::vector<double>> & InPoints3d,const std::map<size_t,std::vector<std::vector<double>>> & InCameraPoints,const std::map<size_t,std::vector<std::vector<bool>>> & InVisibility,const FBFullBundleAdjustmentParameters & InParams,double & OutMse)
```

[Разбор связанной реализации](symbols-0485.md#sym-484664)

Комментарий исходника

```
Runs the bundle adjustment process using the detected features (check RobustFeatureMatcher)
@param[in] InPoints3d 3D points per frame
@param[in] InCameraPoints Camera points per frame
@param[in] InVisibility Visibility of camera points per frame
@param[in] InParams FeatureBased Bundle Adjustment parameters with flexibility of specifying what to optimize
@param[out] OutMse MSE calculated after bundle adjustment process
@returns True if initialization is successful, False otherwise.
```

<a id="sym-484676"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::RunPipeline

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.h, строка 82 · prototype

```
bool TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::RunPipeline(const std::map<size_t,std::vector<double>> & InPoints3d,const std::map<size_t,std::vector<std::vector<double>>> & InCameraPoints,const std::map<size_t,std::vector<std::vector<bool>>> & InVisibility,const FBBundleAdjustmentParameters & InParams,double & OutMse)
```

[Разбор связанной реализации](symbols-0485.md#sym-484665)

Комментарий исходника

```
Runs the 3 stage pipeline process using the detected features (check RobustFeatureMatcher)
@param[in] InPoints3d 3D points per frame
@param[in] InCameraPoints Camera points per frame
@param[in] InVisibility Visibility of camera points per frame
@param[in] InParams FeatureBased Bundle Adjustment parameters
@param[out] OutMse MSE calculated after bundle adjustment process
@returns True if initialization is successful, False otherwise.
```

<a id="sym-484677"></a>

## TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::GetCalibrationInfo

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/FBBundleAdjustment.h, строка 93 · prototype

```
bool TITAN_API_NAMESPACE::FeatureBasedBundleAdjustment::GetCalibrationInfo(std::map<std::string,OpenCVCameraD> & OutCalibrationInformation)
```

[Разбор связанной реализации](symbols-0485.md#sym-484666)

Комментарий исходника

```
Provides the current map of calibration information for each camera
@param[out] OutCalibrationInformation A map of calibration information for each camera
@returns True if initialization is successful, False otherwise.
```

<a id="sym-484678"></a>

## TITAN_API_NAMESPACE::OpenCVCamera2MetaShapeCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/Internals/OpenCVCamera2MetaShapeCamera.h, строка 14 · function

```
TITAN_NAMESPACE::MetaShapeCamera<T> TITAN_API_NAMESPACE::OpenCVCamera2MetaShapeCamera(const char * InCameraName,const OpenCVCameraTemplate<C> & InCameraParameters)
```

AST · строки 14–33

```
16 Объявляет — TITAN_NAMESPACE::MetaShapeCamera<T> camera;
17 Вызывает camera.SetLabel(InCameraName)
18 Вызывает camera.SetWidth(InCameraParameters.width)
19 Вызывает camera.SetHeight(InCameraParameters.height)
20 Объявляет — Eigen::Matrix<T, 3, 3> intrinsics = Eigen::Matrix3<T>::Identity();
21 Записывает в intrinsics(0, 0) значение T(InCameraParameters.fx)
22 Записывает в intrinsics(1, 1) значение T(InCameraParameters.fy)
23 Записывает в intrinsics(0, 2) значение T(InCameraParameters.cx)
24 Записывает в intrinsics(1, 2) значение T(InCameraParameters.cy)
25 Вызывает camera.SetIntrinsics(intrinsics)
26 Объявляет — const Eigen::Matrix4<T> extrinsics = Eigen::Map<const Eigen::Matrix4<C>>(InCameraParameters.Extrinsics).template cast<T>();
27 Вызывает camera.SetExtrinsics(extrinsics)
28 Вызывает camera.SetRadialDistortion(Eigen::Vector4<C>(InCameraParameters.k1, InCameraParameters.k2, InCameraParameters.k3, 0.0).template cast<T>())
30 Вызывает camera.SetTangentialDistortion(Eigen::Vector4<C>(InCameraParameters.p2, InCameraParameters.p1, 0.0, 0.0).template cast<T>())
32 Возвращает camera
```

<a id="sym-484679"></a>

## TITAN_API_NAMESPACE::MetaShape2OpenCVCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/Internals/OpenCVCamera2MetaShapeCamera.h, строка 36 · function

```
std::pair<std::string,OpenCVCameraTemplate<C>> TITAN_API_NAMESPACE::MetaShape2OpenCVCamera(const TITAN_NAMESPACE::MetaShapeCamera<T> & InCamera)
```

AST · строки 36–56

```
38 Объявляет — OpenCVCameraTemplate<C> camera;
39 Записывает в camera.fx значение C(InCamera.Intrinsics()(0, 0))
40 Записывает в camera.fy значение C(InCamera.Intrinsics()(1, 1))
41 Записывает в camera.cx значение C(InCamera.Intrinsics()(0, 2))
42 Записывает в camera.cy значение C(InCamera.Intrinsics()(1, 2))
43 Записывает в camera.width значение InCamera.Width()
44 Записывает в camera.height значение InCamera.Height()
45 Записывает в camera.k1 значение C(InCamera.RadialDistortion()[0])
46 Записывает в camera.k2 значение C(InCamera.RadialDistortion()[1])
47 Записывает в camera.k3 значение C(InCamera.RadialDistortion()[2])
50 Записывает в camera.p1 значение C(InCamera.TangentialDistortion()[1])
51 Записывает в camera.p2 значение C(InCamera.TangentialDistortion()[0])
53 Объявляет — Eigen::Map<Eigen::Matrix4<C>> mappedExtrinsics(camera.Extrinsics);
54 Записывает в mappedExtrinsics значение InCamera.Extrinsics().Matrix().template cast<C>()
55 Возвращает std::make_pair(InCamera.Label(), camera)
```

<a id="sym-484680"></a>

## TITAN_API_NAMESPACE::EigenToPointsVector

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.cpp, строка 32 · function

```
void TITAN_API_NAMESPACE::EigenToPointsVector(const Eigen::MatrixX<double> & InPoints,std::vector<double> & OutPoints)
```

AST · строки 32–42

```
34 Объявляет — int pointsSize = (int)InPoints.size() / 2;
35 Цикл — for (int pointIndex = 0; pointIndex < pointsSize; ++pointIndex)
37   Объявляет — double x = InPoints(pointIndex);
38   Объявляет — double y = InPoints(pointIndex + pointsSize);
39   Вызывает OutPoints.push_back(x)
40   Вызывает OutPoints.push_back(y)
```

<a id="sym-484681"></a>

## TITAN_API_NAMESPACE::PointsVectorToEigen

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.cpp, строка 44 · function

```
void TITAN_API_NAMESPACE::PointsVectorToEigen(const std::vector<double> & InPoints,Eigen::MatrixX<double> & OutPoints)
```

AST · строки 44–53

```
46 Объявляет — int pointsSize = static_cast<int>(InPoints.size()) / 2;
47 Вызывает OutPoints.resize(pointsSize, 2)
48 Цикл — for (int i = 0; i < pointsSize; i++)
50   Записывает в OutPoints(i, 0) значение InPoints[(i * 2)]
51   Записывает в OutPoints(i, 1) значение InPoints[(i * 2) + 1]
```

<a id="sym-484682"></a>

## TITAN_API_NAMESPACE::PointsVectorToCvPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.cpp, строка 55 · function

```
void TITAN_API_NAMESPACE::PointsVectorToCvPoints(const std::vector<double> & InPoints,std::vector<cv::Point2d> & OutPoints)
```

AST · строки 55–64

```
57 Объявляет — int NumPoints = static_cast<int>(InPoints.size()) / 2;
58 Цикл — for (int i = 0; i < NumPoints; i++)
60   Объявляет — double x = InPoints[(i * 2)];
61   Объявляет — double y = InPoints[(i * 2) + 1];
62   Вызывает OutPoints.push_back(cv::Point2d(x, y))
```

<a id="sym-484683"></a>

## TITAN_API_NAMESPACE::GetOpenCvCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.cpp, строка 67 · function

```
std::map<std::string,OpenCVCameraTemplate<T>> TITAN_API_NAMESPACE::GetOpenCvCameras(const std::vector<TITAN_NAMESPACE::calib::Camera * > & InCameras)
```

AST · строки 67–114

```
69 Объявляет — std::map<std::string, OpenCVCameraTemplate<T>> OpenCVCameras;
71 Объявляет — bool setOriginInFirstCamera = true;
72 Перебор — for (const auto* calibCamera : InCameras)
74   Объявляет — Eigen::Matrix<real_t, 4, 4> transform44 = calibCamera->getWorldPosition().inverse().template cast<real_t>();
75   Если (setOriginInFirstCamera)
77     Записывает в transform44 значение transform44 * InCameras[0]->getWorldPosition().template cast<real_t>()
79   Объявляет — Eigen::Matrix<real_t, 3, 4> transform = transform44.template block<3, 4>(0, 0);
80   Объявляет — const Eigen::Matrix3<real_t> K = calibCamera->getCameraModel()->getIntrinsicMatrix().template cast<real_t>();
81   Объявляет — const Eigen::Vector<real_t, 5> D = calibCamera->getCameraModel()->getDistortionParams().template cast<real_t>();
83   Объявляет — const int cameraWidth = static_cast<int>(calibCamera->getCameraModel()->getFrameWidth());
84   Объявляет — const int cameraHeight = static_cast<int>(calibCamera->getCameraModel()->getFrameHeight());
85   Объявляет — const std::string cameraTag = calibCamera->getTag();
87   Объявляет — OpenCVCameraTemplate<T> openCVCamera;
88   Записывает в openCVCamera.width значение cameraWidth
89   Записывает в openCVCamera.height значение cameraHeight
90   Записывает в openCVCamera.fx значение (T)K(0, 0)
91   Записывает в openCVCamera.fy значение (T)K(1, 1)
92   Записывает в openCVCamera.cx значение (T)K(0, 2)
93   Записывает в openCVCamera.cy значение (T)K(1, 2)
94   Записывает в openCVCamera.k1 значение (T)D(0)
95   Записывает в openCVCamera.k2 значение (T)D(1)
96   Записывает в openCVCamera.p1 значение (T)D(2)
97   Записывает в openCVCamera.p2 значение (T)D(3)
98   Записывает в openCVCamera.k3 значение (T)D(4)
100   Объявляет — Eigen::Matrix<real_t, 4, 4> aff = Eigen::Matrix<real_t, 4, 4>::Identity();
101   Записывает в aff.topLeftCorner(3, 4) значение transform
102   Цикл — for (int i = 0, row = 0; row < 4; ++row)
104     Цикл — for (int column = 0; column < 4; ++column)
106       Записывает в openCVCamera.Extrinsics[i++] значение (T)aff(row, column)
110   Записывает в OpenCVCameras[cameraTag] значение openCVCamera
113 Возвращает OpenCVCameras
```

<a id="sym-484684"></a>

## TITAN_API_NAMESPACE::ImageImpl::ImageImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.cpp, строка 122 · function

```
TITAN_API_NAMESPACE::ImageImpl::ImageImpl(std::string cameraName,size_t frameId,const cv::Mat & image)
```

AST · строки 122–126

```
123 Инициализирует — : cameraName(cameraName) , frameId(frameId) , image(image)
126 Пустое тело функции.
```

<a id="sym-484685"></a>

## TITAN_API_NAMESPACE::ImageImpl::getModelTag

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.cpp, строка 128 · function

```
const char * TITAN_API_NAMESPACE::ImageImpl::getModelTag() const
```

Возвращает результат cameraName.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает cameraName.c_str()
```

<a id="sym-484686"></a>

## TITAN_API_NAMESPACE::ImageImpl::getCameraTag

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.cpp, строка 133 · function

```
const char * TITAN_API_NAMESPACE::ImageImpl::getCameraTag() const
```

Возвращает результат cameraName.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает cameraName.c_str()
```

<a id="sym-484687"></a>

## TITAN_API_NAMESPACE::ImageImpl::getFrameId

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.cpp, строка 138 · function

```
size_t TITAN_API_NAMESPACE::ImageImpl::getFrameId() const
```

AST · строки 138–141

```
140 Возвращает frameId
```

<a id="sym-484688"></a>

## TITAN_API_NAMESPACE::ImageImpl::getPixels

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.cpp, строка 143 · function

```
std::optional<Eigen::MatrixX<double>> TITAN_API_NAMESPACE::ImageImpl::getPixels()
```

AST · строки 143–151

```
145 Объявляет — cv::Mat outImage;
146 Вызывает image.convertTo(outImage, CV_64F)
147 Объявляет — Eigen::MatrixX<real_t> outPixels;
148 Вызывает cv::cv2eigen(outImage, outPixels)
150 Возвращает std::optional<Eigen::MatrixX<real_t>>{ outPixels }
```

<a id="sym-484689"></a>

## TITAN_API_NAMESPACE::MultiCameraCalibration::MultiCameraCalibration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.cpp, строка 163 · function

```
TITAN_API_NAMESPACE::MultiCameraCalibration::MultiCameraCalibration()
```

AST · строки 163–165

```
164 Инициализирует — : m(new Private)
165 Пустое тело функции.
```

<a id="sym-484690"></a>

## TITAN_API_NAMESPACE::MultiCameraCalibration::~MultiCameraCalibration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.cpp, строка 167 · function

```
TITAN_API_NAMESPACE::MultiCameraCalibration::~MultiCameraCalibration()
```

AST · строки 167–174

```
169 Если (m)
171   Операция — delete m
172   Записывает в m значение nullptr
```

<a id="sym-484691"></a>

## TITAN_API_NAMESPACE::MultiCameraCalibration::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.cpp, строка 176 · function

```
bool TITAN_API_NAMESPACE::MultiCameraCalibration::Init(size_t InPatternWidth,size_t InPatternHeight,double InPatternSquareSize)
```

AST · строки 176–197

```
178 Защищённый блок — try
180   Операция — TITAN_RESET_ERROR
182   Объявляет — std::optional<CalibContext*> maybeScene = CalibContext::create();
183   Вызывает TITAN_CHECK_OR_RETURN(maybeScene.has_value(), false, "could not create calibration context")
185   Объявляет — std::unique_ptr<CalibContext> calibContext(maybeScene.value());
186   Записывает в m->calibContext значение std::move(calibContext)
188   Объявляет — std::unique_ptr<ObjectPlane> objectPlane(m->calibContext->addObjectPlane(InPatternWidth, InPatternHeight, InPatternSquareSize).value());
189   Записывает в m->objectPlane значение std::move(objectPlane)
191   Возвращает true
193   Обработчик исключения — catch (std::exception& e)
195     Вызывает TITAN_HANDLE_EXCEPTION("failure to initialize: {}", e.what())
```

<a id="sym-484692"></a>

## TITAN_API_NAMESPACE::MultiCameraCalibration::AddCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.cpp, строка 199 · function

```
bool TITAN_API_NAMESPACE::MultiCameraCalibration::AddCamera(const std::string & InCameraName,int32_t InWidth,int32_t InHeight)
```

AST · строки 199–218

```
201 Защищённый блок — try
203   Операция — TITAN_RESET_ERROR
204   Объявляет — std::optional<CameraModel*> model = CameraModel::create(InCameraName.c_str(), InWidth, InHeight);
205   Вызывает TITAN_CHECK_OR_RETURN(model, false, "could not create camera model")
207   Вызывает m->cameraModels.insert({ InCameraName, std::unique_ptr<CameraModel>(model.value()) })
209   Вызывает m->calibContext->addCameraModel(m->cameraModels[InCameraName].get())
210   Вызывает m->calibContext->addCamera(InCameraName.c_str(), m->cameraModels.size() - 1)
212   Возвращает true
214   Обработчик исключения — catch (std::exception& e)
216     Вызывает TITAN_HANDLE_EXCEPTION("failure to add camera: {}", e.what())
```

<a id="sym-484693"></a>

## TITAN_API_NAMESPACE::MultiCameraCalibration::DetectPattern

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.cpp, строка 220 · function

```
bool TITAN_API_NAMESPACE::MultiCameraCalibration::DetectPattern(const std::string & InCameraName,const unsigned char * InImage,std::vector<double> & OutPoints,double & OutChessboardSharpness) const
```

AST · строки 220–271

```
225 Защищённый блок — try
227   Операция — TITAN_RESET_ERROR
229   Вызывает TITAN_CHECK_OR_RETURN(m->objectPlane, false, "object plane not initialized")
230   Вызывает TITAN_CHECK_OR_RETURN(m->cameraModels.count(InCameraName), false, "camera model does not exist for view")
232   Объявляет — int width = static_cast<int>(m->cameraModels.at(InCameraName)->getFrameWidth());
233   Объявляет — int height = static_cast<int>(m->cameraModels.at(InCameraName)->getFrameHeight());
235   Объявляет — cv::Mat cvImage(height, width, CV_8U, (void*)InImage);
236   Объявляет — ImageImpl calibImage(InCameraName, 0, cvImage);
238   Объявляет — Object* intrObject = Object::create();
239   Вызывает TITAN_CHECK_OR_RETURN(intrObject, false, "could not create object")
240   Вызывает intrObject->addObjectPlane(m->objectPlane.get())
243   Объявляет — ObjectDetector* detector = ObjectDetector::create(&calibImage, intrObject, calib::DETECT_DEEP);
244   Объявляет — std::optional<std::vector<ObjectPlaneProjection*>> maybeProjections = detector->tryDetect();
246   Если (maybeProjections.value().empty())
248     Возвращает false
251   Перебор — for (auto projection : maybeProjections.value())
253     Объявляет — Eigen::MatrixX<double> projectionPoints = projection->getProjectionPoints();
254     Вызывает EigenToPointsVector(projectionPoints, OutPoints)
257   Объявляет — std::vector<cv::Point2d> cvPoints;
258   Вызывает PointsVectorToCvPoints(OutPoints, cvPoints)
259   Вызывает cv::normalize(cvImage, cvImage, 255, 0, cv::NORM_MINMAX, CV_8U)
261   Объявляет — int patternWidth = m->objectPlane->getPatternShape()(0, 0);
262   Объявляет — int patternHeight = m->objectPlane->getPatternShape()(1, 0);
263   Записывает в OutChessboardSharpness значение cv::estimateChessboardSharpness(cvImage, cv::Size(patternWidth, patternHeight), cvPoints)[0]
265   Возвращает true
267   Обработчик исключения — catch (std::exception& e)
269     Вызывает TITAN_HANDLE_EXCEPTION("failure to detect pattern: {}", e.what())
```

<a id="sym-484694"></a>

## TITAN_API_NAMESPACE::MultiCameraCalibration::Calibrate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.cpp, строка 273 · function

```
bool TITAN_API_NAMESPACE::MultiCameraCalibration::Calibrate(const std::vector<std::map<std::string,std::vector<double>>> & InCornerPointsPerCameraPerFrame,std::map<std::string,OpenCVCameraD> & OutCalibrations,double & OutMSE)
```

AST · строки 273–330

```
276 Защищённый блок — try
278   Операция — TITAN_RESET_ERROR
279   Вызывает TITAN_CHECK_OR_RETURN(m->calibContext, false, "calib context not initialised")
280   Вызывает TITAN_CHECK_OR_RETURN(!InCornerPointsPerCameraPerFrame.empty(), false, "no input corner points for calibration")
282   Объявляет — std::vector<ObjectPlaneProjection*> projections;
283   Объявляет — std::list<ImageImpl> calibImages;
285   Цикл — for (size_t frameNumber = 0; frameNumber < InCornerPointsPerCameraPerFrame.size(); frameNumber++)
287     Объявляет — const auto& InCornerPointsPerCamera = InCornerPointsPerCameraPerFrame[frameNumber];
289     Перебор — for (const auto& [cameraName, cornerPoints] : InCornerPointsPerCamera)
291       Вызывает calibImages.emplace_back(cameraName, frameNumber, cv::Mat())
292       Объявляет — Image* image = &(calibImages.back());
293       Объявляет — Eigen::MatrixX<double> projectionPoints;
294       Вызывает PointsVectorToEigen(cornerPoints, projectionPoints)
295       Объявляет — ObjectPlaneProjection* projection = ObjectPlaneProjection::create(m->objectPlane.get(), image, projectionPoints);
296       Вызывает projections.push_back(projection)
300   Вызывает TITAN_CHECK_OR_RETURN(!projections.empty(), false, "no projections set for calibration")
302   Перебор — for (const auto& model : m->calibContext->getCameraModels())
304     Вызывает model->setProjectionData(projections)
307   Вызывает m->calibContext->setCalibrationType(calib::FIXED_PROJECTIONS)
309   Объявляет — calib::BAParams params;
310   Записывает в params.iterations значение size_t(50)
311   Записывает в params.frameNum значение InCornerPointsPerCameraPerFrame.size()
312   Записывает в params.optimizeIntrinsics значение false
313   Записывает в params.fixedIntrinsicIndices значение std::vector<int>{ 1, 2 }
314   Вызывает m->calibContext->setBundleAdjustOptimParams(params)
316   Объявляет — bool calibSucess = m->calibContext->calibrateScene();
318   Если (calibSucess)
320     Записывает в OutCalibrations значение GetOpenCvCameras<real_t>(m->calibContext->getCameras())
321     Записывает в OutMSE значение m->calibContext->getMse()
324   Возвращает calibSucess
326   Обработчик исключения — catch (std::exception& e)
328     Вызывает TITAN_HANDLE_EXCEPTION("failure to calibrate: {}", e.what())
```

<a id="sym-484695"></a>

## TITAN_API_NAMESPACE::MultiCameraCalibration::Calibrate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.cpp, строка 332 · function

```
bool TITAN_API_NAMESPACE::MultiCameraCalibration::Calibrate(const std::vector<std::map<std::string,const unsigned char * >> & InImagePerCameraPerFrame,std::map<std::string,OpenCVCameraD> & OutCalibrations,double & OutMSE)
```

AST · строки 332–388

```
335 Защищённый блок — try
337   Операция — TITAN_RESET_ERROR
338   Вызывает TITAN_CHECK_OR_RETURN(m->calibContext, false, "calib context not initialised")
339   Вызывает TITAN_CHECK_OR_RETURN(!InImagePerCameraPerFrame.empty(), false, "no input images for calibration")
341   Объявляет — std::vector<std::map<std::string, ImageImpl>> calibrationImages;
342   Вызывает calibrationImages.reserve(InImagePerCameraPerFrame.size())
344   Цикл — for (size_t frameNumber = 0; frameNumber < InImagePerCameraPerFrame.size(); frameNumber++)
346     Объявляет — std::map<std::string, ImageImpl>& calibImagesPerCamera = calibrationImages.emplace_back();
348     Перебор — for (const auto& [cameraName, imagePtr] : InImagePerCameraPerFrame[frameNumber])
350       Объявляет — int width = static_cast<int>(m->cameraModels.at(cameraName)->getFrameWidth());
351       Объявляет — int height = static_cast<int>(m->cameraModels.at(cameraName)->getFrameHeight());
353       Объявляет — cv::Mat cvImage(height, width, CV_8U, (void*)imagePtr);
354       Вызывает calibImagesPerCamera.insert({ cameraName, ImageImpl(cameraName, frameNumber, cvImage) })
358   Цикл — for (size_t frameNumber = 0; frameNumber < calibrationImages.size(); frameNumber++)
360     Перебор — for (auto& [cameraName, calibImage] : calibrationImages[frameNumber])
362       Вызывает m->calibContext->addImage(&calibImage)
366   Вызывает m->calibContext->setPatternDetectorType(calib::DETECT_DEEP)
367   Объявляет — calib::BAParams params;
368   Записывает в params.iterations значение size_t(50)
369   Записывает в params.frameNum значение calibrationImages.size()
370   Записывает в params.optimizeIntrinsics значение false
371   Записывает в params.fixedIntrinsicIndices значение std::vector<int>{ 1, 2 }
372   Вызывает m->calibContext->setBundleAdjustOptimParams(params)
374   Объявляет — bool calibSucess = m->calibContext->calibrateScene();
376   Если (calibSucess)
378     Записывает в OutCalibrations значение GetOpenCvCameras<real_t>(m->calibContext->getCameras())
379     Записывает в OutMSE значение m->calibContext->getMse()
382   Возвращает calibSucess
384   Обработчик исключения — catch (const std::exception& e)
386     Вызывает TITAN_HANDLE_EXCEPTION("failure to calibrate: {}", e.what())
```

<a id="sym-484696"></a>

## TITAN_API_NAMESPACE::MultiCameraCalibration::ExportCalibrations

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.cpp, строка 390 · function

```
bool TITAN_API_NAMESPACE::MultiCameraCalibration::ExportCalibrations(const std::map<std::string,OpenCVCameraD> & InCalibrations,const std::string & InExportFilepath) const
```

AST · строки 390–442

```
392 Защищённый блок — try
394   Операция — TITAN_RESET_ERROR
395   Вызывает TITAN_CHECK_OR_RETURN(!InCalibrations.empty(), false, "camera calibrations empty")
397   Объявляет — std::vector<TITAN_NAMESPACE::CameraModelOpenCV<real_t>> carbonCameras;
398   Перебор — for (const auto& [cameraName, openCVCamera] : InCalibrations)
400     Объявляет — Eigen::Vector<real_t, 5> distortionParams;
401     Записывает в distortionParams(0) значение openCVCamera.k1
402     Записывает в distortionParams(1) значение openCVCamera.k2
403     Записывает в distortionParams(2) значение openCVCamera.p1
404     Записывает в distortionParams(3) значение openCVCamera.p2
405     Записывает в distortionParams(4) значение openCVCamera.k3
407     Объявляет — Eigen::Matrix3<real_t> intrinsics = Eigen::Matrix3<real_t>::Identity();
408     Записывает в intrinsics(0, 0) значение openCVCamera.fx
409     Записывает в intrinsics(1, 1) значение openCVCamera.fy
410     Записывает в intrinsics(0, 2) значение openCVCamera.cx
411     Записывает в intrinsics(1, 2) значение openCVCamera.cy
413     Объявляет — Eigen::Matrix<real_t, 4, 4> transform44;
414     Цикл — for (int i = 0, column = 0; column < 4; ++column)
416       Цикл — for (int row = 0; row < 4; ++row)
418         Записывает в transform44(row, column) значение openCVCamera.Extrinsics[i++]
421     Объявляет — Eigen::Matrix<real_t, 3, 4> transform = transform44.block<3, 4>(0, 0);
423     Объявляет — TITAN_NAMESPACE::CameraModelOpenCV<real_t> cameraToWrite;
425     Вызывает cameraToWrite.SetDistortionParams(distortionParams)
426     Вызывает cameraToWrite.SetIntrinsics(intrinsics)
427     Вызывает cameraToWrite.SetExtrinsics(transform)
428     Вызывает cameraToWrite.SetWidth(openCVCamera.width)
429     Вызывает cameraToWrite.SetHeight(openCVCamera.height)
430     Вызывает cameraToWrite.SetLabel(cameraName.c_str())
431     Вызывает cameraToWrite.SetModel(cameraName.c_str())
432     Вызывает carbonCameras.push_back(cameraToWrite)
435   Вызывает TITAN_NAMESPACE::WriteOpenCvModelJson<real_t>(InExportFilepath, carbonCameras)
436   Возвращает true
438   Обработчик исключения — catch (const std::exception& e)
440     Вызывает TITAN_HANDLE_EXCEPTION("failure to write calib json: {}", e.what())
```

<a id="sym-484697"></a>

## TITAN_API_NAMESPACE::MultiCameraCalibration::MultiCameraCalibration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.h, строка 19 · prototype

```
TITAN_API_NAMESPACE::MultiCameraCalibration::MultiCameraCalibration()
```

[Разбор связанной реализации](symbols-0485.md#sym-484689)

<a id="sym-484698"></a>

## TITAN_API_NAMESPACE::MultiCameraCalibration::~MultiCameraCalibration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.h, строка 20 · prototype

```
TITAN_API_NAMESPACE::MultiCameraCalibration::~MultiCameraCalibration()
```

[Разбор связанной реализации](symbols-0485.md#sym-484690)

<a id="sym-484699"></a>

## TITAN_API_NAMESPACE::MultiCameraCalibration::MultiCameraCalibration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.h, строка 21 · prototype

```
TITAN_API_NAMESPACE::MultiCameraCalibration::MultiCameraCalibration(MultiCameraCalibration &&)
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-484700"></a>

## TITAN_API_NAMESPACE::MultiCameraCalibration::MultiCameraCalibration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.h, строка 22 · prototype

```
TITAN_API_NAMESPACE::MultiCameraCalibration::MultiCameraCalibration(const MultiCameraCalibration &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-484701"></a>

## TITAN_API_NAMESPACE::MultiCameraCalibration::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.h, строка 23 · prototype

```
MultiCameraCalibration & TITAN_API_NAMESPACE::MultiCameraCalibration::operator =(MultiCameraCalibration &&)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-484702"></a>

## TITAN_API_NAMESPACE::MultiCameraCalibration::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.h, строка 24 · prototype

```
MultiCameraCalibration & TITAN_API_NAMESPACE::MultiCameraCalibration::operator =(const MultiCameraCalibration &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-484703"></a>

## TITAN_API_NAMESPACE::MultiCameraCalibration::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.h, строка 33 · prototype

```
bool TITAN_API_NAMESPACE::MultiCameraCalibration::Init(size_t InPatternWidth,size_t InPatternHeight,double InPatternSquareSize)
```

[Разбор связанной реализации](symbols-0485.md#sym-484691)

Комментарий исходника

```
Initialize multi camera calibration.
@param[in] InPatternWidth The number of inner corners on the chessboard pattern wide
@param[in] InPatternHeight The number of inner corners on the chessboard pattern high
@param[in] InPatternSquareSize The size of the square on the chessboard pattern in cm
@returns True if initialization is successful, False otherwise.
```

<a id="sym-484704"></a>

## TITAN_API_NAMESPACE::MultiCameraCalibration::AddCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.h, строка 42 · prototype

```
bool TITAN_API_NAMESPACE::MultiCameraCalibration::AddCamera(const std::string & InCameraName,int32_t InWidth,int32_t InHeight)
```

[Разбор связанной реализации](symbols-0485.md#sym-484692)

Комментарий исходника

```
Adds a camera view used for calibration
@param[in] InCameraName The name of the camera view
@param[in] InWidth The width of the camera image in pixels
@param[in] InHeight The height of the camera image in pixels
@returns True if successful, false upon any error.
```

<a id="sym-484705"></a>

## TITAN_API_NAMESPACE::MultiCameraCalibration::DetectPattern

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.h, строка 52 · prototype

```
bool TITAN_API_NAMESPACE::MultiCameraCalibration::DetectPattern(const std::string & InCameraName,const unsigned char * InImage,std::vector<double> & OutPoints,double & OutChessboardSharpness) const
```

[Разбор связанной реализации](symbols-0485.md#sym-484693)

Комментарий исходника

```
Detects the corner points in the image of a chessboard pattern. Calculates an average sharpness of the corner points in the image
@param[in] InCameraName The name of the camera view
@param[in] InImage The image of the chessboard pattern
@param[out] OutPoints The corner points detected in the image
@param[out] OutChessboardSharpness The estimated sharpness of the corner points in the image points detected in the image
@returns True if successful, false if chessboard pattern is not detected.
```

<a id="sym-484706"></a>

## TITAN_API_NAMESPACE::MultiCameraCalibration::Calibrate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.h, строка 61 · prototype

```
bool TITAN_API_NAMESPACE::MultiCameraCalibration::Calibrate(const std::vector<std::map<std::string,std::vector<double>>> & InCornerPointsPerCameraPerFrame,std::map<std::string,OpenCVCameraD> & OutCalibrations,double & OutMSE)
```

[Разбор связанной реализации](symbols-0485.md#sym-484694)

Комментарий исходника

```
Calibrates the intrinsics and extrinsics of the added cameras
@param[in] InCornerPointsPerCameraPerFrame The detected corner points per camera per frame
@param[out] OutCalibrations The calibrated cameras
@param[out] OutMSE The reprojection error from the calibration
@returns True if successful, false upon any error.
```

<a id="sym-484707"></a>

## TITAN_API_NAMESPACE::MultiCameraCalibration::Calibrate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.h, строка 72 · prototype

```
bool TITAN_API_NAMESPACE::MultiCameraCalibration::Calibrate(const std::vector<std::map<std::string,const unsigned char * >> & InImagePerCameraPerFrame,std::map<std::string,OpenCVCameraD> & OutCalibrations,double & OutMSE)
```

[Разбор связанной реализации](symbols-0485.md#sym-484695)

Комментарий исходника

```
Calibrates the intrinsics and extrinsics of the added cameras
@param[in] InImagePerCameraPerFrame The images per camera per frame
@param[out] OutCalibrations The calibrated cameras
@param[out] OutMSE The reprojection error from the calibration
@returns True if successful, false upon any error.
```

<a id="sym-484708"></a>

## TITAN_API_NAMESPACE::MultiCameraCalibration::ExportCalibrations

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/MultiCameraCalibration.h, строка 82 · prototype

```
bool TITAN_API_NAMESPACE::MultiCameraCalibration::ExportCalibrations(const std::map<std::string,OpenCVCameraD> & InCalibrations,const std::string & InExportFilepath) const
```

[Разбор связанной реализации](symbols-0485.md#sym-484696)

Комментарий исходника

```
Exports the results of Calibrate to a json file
@param[in] InCalibrations The camera calibrations to be exported
@param[in] InExportFilepath The filepath the calibration json will be written to
@returns True if successful, false upon any error.
```

<a id="sym-484709"></a>

## TITAN_API_NAMESPACE::EigenToPointsVector

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.cpp, строка 16 · function

```
std::vector<double> TITAN_API_NAMESPACE::EigenToPointsVector(const Eigen::MatrixX<double> & InPoints)
```

AST · строки 16–28

```
18 Объявляет — std::vector<double> Points;
19 Цикл — for (Eigen::MatrixX<double>::Index Row = 0; Row < InPoints.rows(); ++Row)
21   Объявляет — double X = InPoints(Row, 0);
22   Объявляет — double Y = InPoints(Row, 1);
23   Вызывает Points.push_back(X)
24   Вызывает Points.push_back(Y)
27 Возвращает Points
```

<a id="sym-484710"></a>

## TITAN_API_NAMESPACE::EigenTo3dPointsVector

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.cpp, строка 30 · function

```
std::vector<double> TITAN_API_NAMESPACE::EigenTo3dPointsVector(const Eigen::MatrixX<double> & InPoints)
```

AST · строки 30–44

```
32 Объявляет — std::vector<double> Points;
33 Цикл — for (Eigen::MatrixX<double>::Index Row = 0; Row < InPoints.rows(); ++Row)
35   Объявляет — double X = InPoints(Row, 0);
36   Объявляет — double Y = InPoints(Row, 1);
37   Объявляет — double Z = InPoints(Row, 2);
38   Вызывает Points.push_back(X)
39   Вызывает Points.push_back(Y)
40   Вызывает Points.push_back(Z)
43 Возвращает Points
```

<a id="sym-484711"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::RobustFeatureMatcher

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.cpp, строка 53 · function

```
TITAN_API_NAMESPACE::RobustFeatureMatcher::RobustFeatureMatcher()
```

AST · строки 53–56

```
54 Инициализирует — : pImpl(new Private())
55 Пустое тело функции.
```

<a id="sym-484712"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::~RobustFeatureMatcher

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.cpp, строка 58 · function

```
TITAN_API_NAMESPACE::RobustFeatureMatcher::~RobustFeatureMatcher()
```

AST · строки 58–65

```
60 Если (pImpl)
62   Операция — delete pImpl
63   Записывает в pImpl значение nullptr
```

<a id="sym-484713"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::RobustFeatureMatcher

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.cpp, строка 67 · function

```
TITAN_API_NAMESPACE::RobustFeatureMatcher::RobustFeatureMatcher(RobustFeatureMatcher && InOther)
```

AST · строки 67–71

```
68 Инициализирует — : pImpl(InOther.pImpl)
70 Записывает в InOther.pImpl значение nullptr
```

<a id="sym-484714"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.cpp, строка 73 · function

```
RobustFeatureMatcher & TITAN_API_NAMESPACE::RobustFeatureMatcher::operator =(RobustFeatureMatcher && InOther)
```

Границы Ctags · строки 73–90

```
75 Если (this == &InOther)
77   Возвращает *this
80 Если (pImpl)
82   Операция — delete pImpl
83   Записывает в pImpl значение nullptr
86 Записывает в pImpl значение InOther.pImpl
87 Записывает в InOther.pImpl значение nullptr
89 Возвращает *this
```

<a id="sym-484715"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.cpp, строка 92 · function

```
bool TITAN_API_NAMESPACE::RobustFeatureMatcher::Init(const std::string & InCalibrationFilePath,double InReprojectionThreshold,double InRatioThreshold,FeatureDetectorType InFeatureDetectorType)
```

AST · строки 92–105

```
97 Вызывает pImpl->Params.setMetaShapeCamerasFromFile(InCalibrationFilePath)
98 Вызывает pImpl->Params.setReprojectionThreshold(InReprojectionThreshold)
99 Вызывает pImpl->Params.setRatioThreshold(InRatioThreshold)
100 Вызывает pImpl->Params.setFeatureDetectorType(static_cast<int>(InFeatureDetectorType))
102 Вызывает pImpl->Context.setFeatureNumThreshold(100000)
104 Возвращает true
```

<a id="sym-484716"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.cpp, строка 107 · function

```
bool TITAN_API_NAMESPACE::RobustFeatureMatcher::Init(const std::map<std::string,OpenCVCameraD> & InCalibrationInformation,double InReprojectionThreshold,double InRatioThreshold,FeatureDetectorType InFeatureDetectorType)
```

AST · строки 107–128

```
112 Объявляет — std::vector<MetaShapeCamera<double>> MetaShapeCalibrationInformation;
114 Вызывает std::transform(InCalibrationInformation.begin(), InCalibrationInformation.end(), std::back_inserter(MetaShapeCalibrationInformation), [](const std::pair<std::string, OpenCVCameraD>& InElem) { return OpenCVCamera2MetaShapeCamera<double, double>(InElem.first.c_str(), InElem.second); })
120 Вызывает pImpl->Params.setMetaShapeCameras(MetaShapeCalibrationInformation)
121 Вызывает pImpl->Params.setReprojectionThreshold(InReprojectionThreshold)
122 Вызывает pImpl->Params.setRatioThreshold(InRatioThreshold)
123 Вызывает pImpl->Params.setFeatureDetectorType(static_cast<int>(InFeatureDetectorType))
125 Вызывает pImpl->Context.setFeatureNumThreshold(100000)
127 Возвращает true
```

<a id="sym-484717"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::Init::__anon31f1921a0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.cpp, строка 116 · function

```
TITAN_API_NAMESPACE::RobustFeatureMatcher::Init::__anon31f1921a0102(const std::pair<std::string, OpenCVCameraD>& InElem)
```

Лямбда AST · строки 116–118

```
115 Захват лямбды — []
117 Возвращает OpenCVCamera2MetaShapeCamera<double, double>(InElem.first.c_str(), InElem.second)
```

<a id="sym-484718"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::AddCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.cpp, строка 130 · function

```
bool TITAN_API_NAMESPACE::RobustFeatureMatcher::AddCamera(const std::string & InCameraName,int32_t InWidth,int32_t InHeight)
```

AST · строки 130–140

```
132 Объявляет — RobustFeatureMatcherParams::Camera Camera;
133 Записывает в Camera.name значение InCameraName
134 Записывает в Camera.width значение InWidth
135 Записывает в Camera.height значение InHeight
137 Вызывает pImpl->Params.addCamera(Camera)
139 Возвращает true
```

<a id="sym-484719"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::GetDetectedFeatures

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.cpp, строка 142 · function

```
bool TITAN_API_NAMESPACE::RobustFeatureMatcher::GetDetectedFeatures(size_t InFrame,std::vector<double> & OutPoints3d,std::vector<std::vector<double>> & OutCameraPoints,std::vector<std::vector<double>> & OutPoints3dReprojected,std::vector<std::vector<bool>> & OutVisibility)
```

AST · строки 142–176

```
148 Защищённый блок — try
150   Операция — TITAN_RESET_ERROR
152   Объявляет — Eigen::MatrixX<double> Points3d;
153   Объявляет — std::vector<std::vector<bool>> Visibility;
154   Объявляет — std::vector<Eigen::MatrixX<double>> CameraPoints;
155   Объявляет — std::vector<Eigen::MatrixX<double>> Points3dReprojected;
156   Вызывает pImpl->Context.getScene(InFrame, Points3d, Visibility, CameraPoints, Points3dReprojected)
158   Записывает в OutPoints3d значение EigenTo3dPointsVector(Points3d)
160   Объявляет — auto TransformLambda = [](const Eigen::MatrixX<double>& InElem) { return EigenToPointsVector(InElem); };
165   Вызывает std::transform(CameraPoints.begin(), CameraPoints.end(), std::inserter(OutCameraPoints, OutCameraPoints.end()), TransformLambda)
166   Вызывает std::transform(Points3dReprojected.begin(), Points3dReprojected.end(), std::inserter(OutPoints3dReprojected, OutPoints3dReprojected.end()), TransformLambda)
168   Записывает в OutVisibility значение std::move(Visibility)
170   Возвращает true
172   Обработчик исключения — catch (const std::exception& InException)
174     Вызывает TITAN_HANDLE_EXCEPTION("Failed to obtain the detected features: {}", InException.what())
```

<a id="sym-484720"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::GetDetectedFeatures::__anon31f1921a0202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.cpp, строка 161 · function

```
TITAN_API_NAMESPACE::RobustFeatureMatcher::GetDetectedFeatures::__anon31f1921a0202(const Eigen::MatrixX<double>& InElem)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — []
162 Возвращает EigenToPointsVector(InElem)
```

<a id="sym-484721"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::GetDetectedFeatures

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.cpp, строка 178 · function

```
bool TITAN_API_NAMESPACE::RobustFeatureMatcher::GetDetectedFeatures(const std::vector<size_t> & InFrames,std::map<size_t,std::vector<double>> & OutPoints3d,std::map<size_t,std::vector<std::vector<double>>> & OutCameraPoints,std::map<size_t,std::vector<std::vector<double>>> & OutPoints3dReprojected,std::map<size_t,std::vector<std::vector<bool>>> & OutVisibility)
```

AST · строки 178–195

```
184 Перебор — for (size_t Frame : InFrames)
186   Объявляет — bool bSuccess = GetDetectedFeatures(Frame, OutPoints3d[Frame], OutCameraPoints[Frame], OutPoints3dReprojected[Frame], OutVisibility[Frame]);
188   Если (!bSuccess)
190     Возвращает false
194 Возвращает true
```

<a id="sym-484722"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::DetectFeatures

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.cpp, строка 197 · function

```
bool TITAN_API_NAMESPACE::RobustFeatureMatcher::DetectFeatures(size_t InFrame,const std::vector<const unsigned char * > & InImages)
```

AST · строки 197–214

```
200 Защищённый блок — try
202   Операция — TITAN_RESET_ERROR
204   Вызывает pImpl->Context.setParams(pImpl->Params)
205   Вызывает pImpl->Context.computeFeaturesAndMatches(InFrame, InImages)
206   Вызывает pImpl->Context.createScene(InFrame)
208   Возвращает true
210   Обработчик исключения — catch (const std::exception& InException)
212     Вызывает TITAN_HANDLE_EXCEPTION("Failed to create a scene: {}", InException.what())
```

<a id="sym-484723"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::DetectFeatures

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.cpp, строка 216 · function

```
bool TITAN_API_NAMESPACE::RobustFeatureMatcher::DetectFeatures(const std::map<size_t,std::vector<const unsigned char * >> & InImages)
```

AST · строки 216–229

```
218 Перебор — for (const auto& ImagePair : InImages)
220   Объявляет — bool bSuccess = DetectFeatures(ImagePair.first, ImagePair.second);
222   Если (!bSuccess)
224     Возвращает false
228 Возвращает true
```

<a id="sym-484724"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::RobustFeatureMatcher

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.h, строка 30 · prototype

```
TITAN_API_NAMESPACE::RobustFeatureMatcher::RobustFeatureMatcher()
```

[Разбор связанной реализации](symbols-0485.md#sym-484711)

<a id="sym-484725"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::~RobustFeatureMatcher

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.h, строка 31 · prototype

```
TITAN_API_NAMESPACE::RobustFeatureMatcher::~RobustFeatureMatcher()
```

[Разбор связанной реализации](symbols-0485.md#sym-484712)

<a id="sym-484726"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::RobustFeatureMatcher

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.h, строка 33 · prototype

```
TITAN_API_NAMESPACE::RobustFeatureMatcher::RobustFeatureMatcher(RobustFeatureMatcher && InOther)
```

[Разбор связанной реализации](symbols-0485.md#sym-484713)

<a id="sym-484727"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.h, строка 34 · prototype

```
RobustFeatureMatcher & TITAN_API_NAMESPACE::RobustFeatureMatcher::operator =(RobustFeatureMatcher && InOther)
```

[Разбор связанной реализации](symbols-0485.md#sym-484714)

<a id="sym-484728"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::RobustFeatureMatcher

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.h, строка 36 · prototype

```
TITAN_API_NAMESPACE::RobustFeatureMatcher::RobustFeatureMatcher(const RobustFeatureMatcher &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-484729"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.h, строка 37 · prototype

```
RobustFeatureMatcher & TITAN_API_NAMESPACE::RobustFeatureMatcher::operator =(const RobustFeatureMatcher &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-484730"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.h, строка 47 · prototype

```
bool TITAN_API_NAMESPACE::RobustFeatureMatcher::Init(const std::string & InCalibrationFilePath,double InReprojectionThreshold,double InRatioThreshold,FeatureDetectorType InFeatureDetectorType=FeatureDetectorType::SlowPrecise)
```

[Разбор связанной реализации](symbols-0485.md#sym-484715)

Комментарий исходника

```
Initializes Robust Feature Matcher using calibration json file path
@param[in] InCalibrationFilePath Absolute path to the calibration json file
@param[in] InReprojectionThreshold Reprojection threshold
@param[in] InRatioThreshold Ratio threshold
@param[in] InFeatureDetectorType SlowPrecise (SIFT) or FastLessPrecise (AKAZE)
@returns True if initialization is successful, False otherwise.
```

<a id="sym-484731"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::Init

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.h, строка 60 · prototype

```
bool TITAN_API_NAMESPACE::RobustFeatureMatcher::Init(const std::map<std::string,OpenCVCameraD> & InCalibrationInformation,double InReprojectionThreshold,double InRatioThreshold,FeatureDetectorType InFeatureDetectorType=FeatureDetectorType::SlowPrecise)
```

[Разбор связанной реализации](symbols-0485.md#sym-484716)

Комментарий исходника

```
Initializes Robust Feature Matcher using calibration information from each camera
@param[in] InCalibrationInformation A map of calibration information for each camera
@param[in] InReprojectionThreshold Reprojection threshold
@param[in] InRatioThreshold Ratio threshold
@param[in] InFeatureDetectorType SlowPrecise (SIFT) or FastLessPrecise (AKAZE)
@returns True if initialization is successful, False otherwise.
```

<a id="sym-484732"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::AddCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.h, строка 72 · prototype

```
bool TITAN_API_NAMESPACE::RobustFeatureMatcher::AddCamera(const std::string & InCameraName,int32_t InWidth,int32_t InHeight)
```

[Разбор связанной реализации](symbols-0485.md#sym-484718)

Комментарий исходника

```
Adds camera information
@param[in] InCameraName Camera name/label/user id
@param[in] InWidth Image width
@param[in] InHeight Image height
@returns True if successful, False otherwise
```

<a id="sym-484733"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::GetDetectedFeatures

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.h, строка 83 · prototype

```
bool TITAN_API_NAMESPACE::RobustFeatureMatcher::GetDetectedFeatures(size_t InFrame,std::vector<double> & OutPoints3d,std::vector<std::vector<double>> & OutCameraPoints,std::vector<std::vector<double>> & OutPoints3dReprojected,std::vector<std::vector<bool>> & OutVisibility)
```

[Разбор связанной реализации](symbols-0485.md#sym-484719)

Комментарий исходника

```
Provides the detected feature for a specific frame
@param[in] InFrame Frame Id
@param[out] OutPoints3d 3D points
@param[out] OutCameraPoints Camera points
@param[out] OutPoints3dReprojected Reprojected camera points
@param[out] OutVisibility Visibility of camera points
@returns True if successful, False otherwise
```

<a id="sym-484734"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::GetDetectedFeatures

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.h, строка 98 · prototype

```
bool TITAN_API_NAMESPACE::RobustFeatureMatcher::GetDetectedFeatures(const std::vector<size_t> & InFrames,std::map<size_t,std::vector<double>> & OutPoints3d,std::map<size_t,std::vector<std::vector<double>>> & OutCameraPoints,std::map<size_t,std::vector<std::vector<double>>> & OutPoints3dReprojected,std::map<size_t,std::vector<std::vector<bool>>> & OutVisibility)
```

[Разбор связанной реализации](symbols-0485.md#sym-484721)

Комментарий исходника

```
Provides the detected feature for an array of frames
@param[in] InFrames Frames
@param[out] OutPoints3d 3D points
@param[out] OutCameraPoints Camera points
@param[out] OutPoints3dReprojected Reprojected camera points
@param[out] OutVisibility Visibility of camera points
@returns True if successful, False otherwise
```

<a id="sym-484735"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::DetectFeatures

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.h, строка 110 · prototype

```
bool TITAN_API_NAMESPACE::RobustFeatureMatcher::DetectFeatures(size_t InFrame,const std::vector<const unsigned char * > & InImages)
```

[Разбор связанной реализации](symbols-0485.md#sym-484722)

Комментарий исходника

```
Detects the matching features for a single frame
@param[in] InFrame Frame Id
@param[in] InImages An array of stereo pair frame data
@returns True if successful, False otherwise
```

<a id="sym-484736"></a>

## TITAN_API_NAMESPACE::RobustFeatureMatcher::DetectFeatures

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/api/RobustFeatureMatcher.h, строка 118 · prototype

```
bool TITAN_API_NAMESPACE::RobustFeatureMatcher::DetectFeatures(const std::map<size_t,std::vector<const unsigned char * >> & InImages)
```

[Разбор связанной реализации](symbols-0485.md#sym-484723)

Комментарий исходника

```
Detects the matching features an array of stereo pair frames
@param[in] InImages Map containing all the frame Ids and stereo pair frame data
@returns True if successful, False otherwise
```

<a id="sym-484737"></a>

## BundleAdjustmentPerformer::bundleAdjustScene

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/BundleAdjustmentPerformer.h, строка 53 · prototype

```
std::optional<real_t> BundleAdjustmentPerformer::bundleAdjustScene(Object * object,std::vector<Camera * > & cameras,BAParams & params)
```

[Разбор связанной реализации](symbols-0485.md#sym-484914)

Комментарий исходника

```
@brief Bundle adjust scene
Perform bundle adjust algorithm on created scene in order to reduce reprojection error
between the observed and predicted image points.

@param object
Pointer to calibration Object object existing on the scene.

@param params
BAParams object - Set of bundle adjustment params that are leading the optimization process.

@param cameras
Array of Camera objects existing on the scene.

@return
Reprojection error after optimization (in pixels).
```

<a id="sym-484738"></a>

## CalibContext::~CalibContext

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 31 · prototype

```
CalibContext::~CalibContext()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-484739"></a>

## CalibContext::getCameraModels

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 44 · prototype

```
std::vector<CameraModel * > CalibContext::getCameraModels() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484740"></a>

## CalibContext::getCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 53 · prototype

```
std::vector<Camera * > CalibContext::getCameras() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484741"></a>

## CalibContext::getImages

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 62 · prototype

```
std::vector<Image * > CalibContext::getImages() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484742"></a>

## CalibContext::getObject

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 71 · prototype

```
Object * CalibContext::getObject() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484743"></a>

## CalibContext::setPatternDetectorType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 80 · prototype

```
void CalibContext::setPatternDetectorType(PatternDetect type)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484744"></a>

## CalibContext::setCalibrationType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 89 · prototype

```
void CalibContext::setCalibrationType(SceneCalibrationType type)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484745"></a>

## CalibContext::calibrateScene

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 105 · prototype

```
bool CalibContext::calibrateScene()
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484746"></a>

## CalibContext::setBundleAdjustOptimParams

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 114 · prototype

```
void CalibContext::setBundleAdjustOptimParams(const BAParams & params)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484747"></a>

## CalibContext::getMse

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 123 · prototype

```
real_t CalibContext::getMse() const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484748"></a>

## CalibContext::addCameraModel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 147 · prototype

```
std::optional<CameraModel * > CalibContext::addCameraModel(const char * camModelTag,size_t imgW,size_t imgH,const std::vector<ObjectPlaneProjection * > & projections=std::vector<ObjectPlaneProjection * > (),const Eigen::Matrix3<real_t> & initK=Eigen::Matrix3<real_t>::Identity ())
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484749"></a>

## CalibContext::addCameraModel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 154 · prototype

```
void CalibContext::addCameraModel(CameraModel * model)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484750"></a>

## CalibContext::addCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 174 · prototype

```
std::optional<Camera * > CalibContext::addCamera(const char * camTag,size_t modelIndex,const Eigen::Matrix4<real_t> & position=Eigen::Matrix4<real_t>::Identity ())
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484751"></a>

## CalibContext::addCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 177 · prototype

```
void CalibContext::addCamera(Camera * camera)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484752"></a>

## CalibContext::addImage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 195 · prototype

```
std::optional<Image * > CalibContext::addImage(const char * path,const char * modelTag,const char * camTag,int frameId,ImageLoadType loadType)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484753"></a>

## CalibContext::addImage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 197 · prototype

```
void CalibContext::addImage(Image * image)
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484754"></a>

## CalibContext::addObjectPlane

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 212 · prototype

```
std::optional<ObjectPlane * > CalibContext::addObjectPlane(size_t pWidth,size_t pHeight,real_t squareSize)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484755"></a>

## CalibContext::addObjectPlane

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 214 · prototype

```
void CalibContext::addObjectPlane(ObjectPlane * plane)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484756"></a>

## CalibContext::setObject

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 216 · prototype

```
void CalibContext::setObject(Object * object)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484757"></a>

## CalibContext::setMetricUnit

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 218 · prototype

```
void CalibContext::setMetricUnit(const char * metricUnit)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484758"></a>

## CalibContext::getMetricUnit

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 220 · prototype

```
const char * CalibContext::getMetricUnit() const
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484759"></a>

## CalibContext::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 230 · prototype

```
std::optional<CalibContext * > CalibContext::create()
```

[Разбор связанной реализации](symbols-0485.md#sym-484949)

<a id="sym-484760"></a>

## CalibContext::destructor::operator ()

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CalibContext.h, строка 245 · prototype

```
void CalibContext::destructor::operator ()(CalibContext * scene)
```

[Разбор связанной реализации](symbols-0485.md#sym-484950)

<a id="sym-484761"></a>

## checkFrameReliability

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Calibration.h, строка 142 · prototype

```
ImageReliability checkFrameReliability(const Eigen::MatrixX<real_t> & image,int patternWidth,int patternHeight,double sharpnessThreshold)
```

[Разбор связанной реализации](symbols-0485.md#sym-484957)

<a id="sym-484762"></a>

## loadImage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Calibration.h, строка 144 · prototype

```
std::optional<Eigen::MatrixX<real_t>> loadImage(const char * path)
```

[Разбор связанной реализации](symbols-0485.md#sym-484958)

<a id="sym-484763"></a>

## detectPattern

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Calibration.h, строка 175 · prototype

```
std::optional<Eigen::MatrixX<real_t>> detectPattern(const Eigen::MatrixX<real_t> & image,std::size_t p_w,std::size_t p_h,real_t sq_size,PatternDetect type)
```

[Разбор связанной реализации](symbols-0485.md#sym-484959)

<a id="sym-484764"></a>

## detectMultiplePatterns

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Calibration.h, строка 204 · prototype

```
std::vector<Eigen::MatrixX<real_t>> detectMultiplePatterns(const Eigen::MatrixX<real_t> & image,const std::vector<std::size_t> & p_w,const std::vector<std::size_t> & p_h,const std::vector<real_t> & sq_size,PatternDetect type)
```

[Разбор связанной реализации](symbols-0485.md#sym-484960)

<a id="sym-484765"></a>

## calibrateIntrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Calibration.h, строка 253 · prototype

```
std::optional<real_t> calibrateIntrinsics(const std::vector<Eigen::MatrixX<real_t>> & points2d,const std::vector<Eigen::MatrixX<real_t>> & points3d,Eigen::Matrix3<real_t> & intrinsics,Eigen::VectorX<real_t> & distortion,std::size_t im_w,std::size_t im_h,IntrinsicEstimation type)
```

[Разбор связанной реализации](symbols-0485.md#sym-484961)

<a id="sym-484766"></a>

## calibrateIntrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Calibration.h, строка 305 · prototype

```
std::optional<real_t> calibrateIntrinsics(const std::vector<Eigen::MatrixX<real_t>> & points2d,const Eigen::MatrixX<real_t> & points3d,Eigen::Matrix3<real_t> & intrinsics,Eigen::VectorX<real_t> & distortion,std::size_t im_w,std::size_t im_h)
```

[Разбор связанной реализации](symbols-0485.md#sym-484963)

<a id="sym-484767"></a>

## calibrateIntrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Calibration.h, строка 326 · prototype

```
std::optional<real_t> calibrateIntrinsics(const std::vector<Eigen::MatrixX<real_t>> & points2d,const std::vector<Eigen::MatrixX<real_t>> & points3d,Eigen::Matrix3<real_t> & intrinsics,Eigen::VectorX<real_t> & distortion,std::size_t im_w,std::size_t im_h)
```

[Разбор связанной реализации](symbols-0485.md#sym-484962)

<a id="sym-484768"></a>

## calibrateIntrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Calibration.h, строка 347 · prototype

```
std::optional<real_t> calibrateIntrinsics(const std::vector<Eigen::MatrixX<real_t>> & points2d,const std::vector<Eigen::MatrixX<real_t>> & points3d,const Eigen::VectorX<std::size_t> & p_idx,Eigen::Matrix3<real_t> & intrinsics,Eigen::VectorX<real_t> & distortion,std::size_t im_w,std::size_t im_h)
```

[Разбор связанной реализации](symbols-0485.md#sym-484964)

<a id="sym-484769"></a>

## calibrateExtrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Calibration.h, строка 393 · prototype

```
std::optional<real_t> calibrateExtrinsics(const Eigen::MatrixX<real_t> & points2d,const Eigen::MatrixX<real_t> & points3d,const Eigen::Matrix3<real_t> & intrinsics,const Eigen::VectorX<real_t> & distortion,Eigen::Matrix4<real_t> & T)
```

[Разбор связанной реализации](symbols-0485.md#sym-484965)

<a id="sym-484770"></a>

## calibrateStereoExtrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Calibration.h, строка 446 · prototype

```
std::optional<real_t> calibrateStereoExtrinsics(const std::vector<Eigen::MatrixX<real_t>> & points2d_1,const std::vector<Eigen::MatrixX<real_t>> & points2d_2,const std::vector<Eigen::MatrixX<real_t>> & points3d,const Eigen::Matrix3<real_t> & intrinsics,const Eigen::VectorX<real_t> & distortion,Eigen::Matrix4<real_t> & T,std::size_t im_w,std::size_t im_h)
```

[Разбор связанной реализации](symbols-0485.md#sym-484966)

<a id="sym-484771"></a>

## calibrateStereoExtrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Calibration.h, строка 511 · prototype

```
std::optional<real_t> calibrateStereoExtrinsics(const std::vector<Eigen::MatrixX<real_t>> & points2d_1,const std::vector<Eigen::MatrixX<real_t>> & points2d_2,const std::vector<Eigen::MatrixX<real_t>> & points3d,const Eigen::Matrix3<real_t> & intrinsics_1,const Eigen::VectorX<real_t> & distortion_1,const Eigen::Matrix3<real_t> & intrinsics_2,const Eigen::VectorX<real_t> & distortion_2,Eigen::Matrix4<real_t> & T,std::size_t im_w,std::size_t im_h)
```

[Разбор связанной реализации](symbols-0485.md#sym-484967)

<a id="sym-484772"></a>

## generate3dPatternPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Calibration.h, строка 544 · prototype

```
Eigen::MatrixX<real_t> generate3dPatternPoints(std::size_t p_w,std::size_t p_h,real_t sq_size)
```

[Разбор связанной реализации](symbols-0485.md#sym-484968)

<a id="sym-484773"></a>

## estimateRelativePatternTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Calibration.h, строка 583 · prototype

```
bool estimateRelativePatternTransform(const Eigen::MatrixX<real_t> & p1_points_2d,const Eigen::MatrixX<real_t> & p1_points_3d,const Eigen::MatrixX<real_t> & p2_points_2d,const Eigen::MatrixX<real_t> & p2_points_3d,const Eigen::Matrix3<real_t> & intrinsics,const Eigen::VectorX<real_t> & distortion,Eigen::Matrix4<real_t> & T)
```

[Разбор связанной реализации](symbols-0485.md#sym-484969)

<a id="sym-484774"></a>

## projectPointOnImagePlane

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Calibration.h, строка 613 · prototype

```
Eigen::Vector2<real_t> projectPointOnImagePlane(const Eigen::VectorX<real_t> & point3d,const Eigen::Matrix3<real_t> & intrinsics,const Eigen::VectorX<real_t> & distortion,const Eigen::Matrix4<real_t> & T)
```

[Разбор связанной реализации](symbols-0485.md#sym-484970)

<a id="sym-484775"></a>

## projectPointsOnImagePlane

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Calibration.h, строка 641 · prototype

```
void projectPointsOnImagePlane(const Eigen::MatrixX<real_t> & points3d,const Eigen::Matrix3<real_t> & intrinsics,const Eigen::VectorX<real_t> & distortion,const Eigen::Matrix4<real_t> & T,Eigen::MatrixX<real_t> & outPoints2d)
```

[Разбор связанной реализации](symbols-0485.md#sym-484971)

<a id="sym-484776"></a>

## bundleAdjustment

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Calibration.h, строка 679 · prototype

```
std::optional<real_t> bundleAdjustment(const Eigen::MatrixX<real_t> & points,std::vector<Eigen::Matrix4<real_t>> & objTransform,const std::vector<std::vector<Eigen::MatrixX<real_t>>> & imagePoints,const std::vector<std::vector<bool>> & visibility,std::vector<Eigen::Matrix3<real_t>> & cameraMatrix,std::vector<Eigen::Matrix4<real_t>> & cameraTransform,std::vector<Eigen::VectorX<real_t>> & distCoeffs,const BAParams & params)
```

[Разбор связанной реализации](symbols-0485.md#sym-484896)

<a id="sym-484777"></a>

## triangulatePointsForFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Calibration.h, строка 688 · prototype

```
Eigen::MatrixX<real_t> triangulatePointsForFrame(const std::vector<std::vector<Eigen::Vector2<real_t>>> & referencePoints,const std::vector<Eigen::Matrix3<real_t>> & cameraMatrix,const std::vector<Eigen::Matrix4<real_t>> & cameraTransform)
```

[Разбор связанной реализации](symbols-0485.md#sym-484901)

<a id="sym-484778"></a>

## featureBundleAdjustment

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Calibration.h, строка 723 · prototype

```
std::optional<real_t> featureBundleAdjustment(std::vector<Eigen::MatrixX<real_t>> & points,const std::vector<std::vector<Eigen::MatrixX<real_t>>> & imagePoints,const std::vector<std::vector<std::vector<bool>>> & visibility,std::vector<Eigen::Matrix3<real_t>> & cameraMatrix,std::vector<Eigen::Matrix4<real_t>> & cameraTransform,std::vector<Eigen::VectorX<real_t>> & distCoeffs,const FBBAParams & params)
```

[Разбор связанной реализации](symbols-0485.md#sym-484902)

Комментарий исходника

```
CALIB_API TODO this is the core module which is a static library, external APIs should be done separately. Is this correct?
```

<a id="sym-484779"></a>

## CameraManager::groupCamerasByPattern

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraManager.h, строка 44 · prototype

```
std::vector<Camera * > CameraManager::groupCamerasByPattern(ObjectPlane * plane,const std::vector<Camera * > & input_cameras)
```

Реализация для этой записи пока не установлена.

<a id="sym-484780"></a>

## CameraModel::~CameraModel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 47 · prototype

```
CameraModel::~CameraModel()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-484781"></a>

## CameraModel::calibrateIntrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 60 · prototype

```
std::optional<real_t> CameraModel::calibrateIntrinsics()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484782"></a>

## CameraModel::getIntrinsicMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 68 · prototype

```
const Eigen::Matrix3<real_t> & CameraModel::getIntrinsicMatrix() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484783"></a>

## CameraModel::getDistortionParams

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 76 · prototype

```
const Eigen::VectorX<real_t> & CameraModel::getDistortionParams() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484784"></a>

## CameraModel::setProjectionData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 91 · prototype

```
void CameraModel::setProjectionData(const std::vector<ObjectPlaneProjection * > & projections)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484785"></a>

## CameraModel::setIntrinsicMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 106 · prototype

```
void CameraModel::setIntrinsicMatrix(const Eigen::Matrix3<real_t> & K)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484786"></a>

## CameraModel::setDistortionParams

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 121 · prototype

```
void CameraModel::setDistortionParams(const Eigen::VectorX<real_t> & D)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484787"></a>

## CameraModel::getProjectionData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 133 · prototype

```
const std::vector<ObjectPlaneProjection * > & CameraModel::getProjectionData() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484788"></a>

## CameraModel::getTag

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 142 · prototype

```
const char * CameraModel::getTag() const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484789"></a>

## CameraModel::getFrameWidth

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 151 · prototype

```
size_t CameraModel::getFrameWidth() const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484790"></a>

## CameraModel::getFrameHeight

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 160 · prototype

```
size_t CameraModel::getFrameHeight() const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484791"></a>

## CameraModel::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 192 · prototype

```
std::optional<CameraModel * > CameraModel::create(const char * camModelTag,size_t imgW,size_t imgH,const std::vector<ObjectPlaneProjection * > & projections=std::vector<ObjectPlaneProjection * > (),const Eigen::Matrix3<real_t> & initK=Eigen::Matrix3<real_t>::Identity ())
```

[Разбор связанной реализации](symbols-0485.md#sym-484998)

<a id="sym-484792"></a>

## CameraModel::destructor::operator ()

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 211 · prototype

```
void CameraModel::destructor::operator ()(CameraModel * model)
```

[Разбор связанной реализации](symbols-0485.md#sym-484999)

<a id="sym-484793"></a>

## Camera::~Camera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 219 · prototype

```
Camera::~Camera()
```

Явное объявление · строки 219–219

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-484794"></a>

## Camera::getCameraModel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 235 · prototype

```
CameraModel * Camera::getCameraModel() const
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484795"></a>

## Camera::getTag

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 244 · prototype

```
const char * Camera::getTag() const
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484796"></a>

## Camera::calibrateExtrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 253 · prototype

```
bool Camera::calibrateExtrinsics()
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484797"></a>

## Camera::calibrateExtrinsicsStereo

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 268 · prototype

```
Eigen::Matrix4<real_t> Camera::calibrateExtrinsicsStereo(Camera * other)
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484798"></a>

## Camera::setCameraModel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 270 · prototype

```
void Camera::setCameraModel(CameraModel & model)
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484799"></a>

## Camera::setWorldPosition

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 284 · prototype

```
void Camera::setWorldPosition(const Eigen::Matrix4<real_t> & transform)
```

Явное объявление · строки 284–284

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484800"></a>

## Camera::isPlaneVisible

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 298 · prototype

```
int Camera::isPlaneVisible(ObjectPlane & plane) const
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484801"></a>

## Camera::isPlaneVisibleOnFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 299 · prototype

```
int Camera::isPlaneVisibleOnFrame(ObjectPlane & plane,size_t frame) const
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484802"></a>

## Camera::getWorldPosition

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 309 · prototype

```
const Eigen::Matrix4<real_t> & Camera::getWorldPosition() const
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484803"></a>

## Camera::getProjectionData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 321 · prototype

```
const std::vector<ObjectPlaneProjection * > & Camera::getProjectionData() const
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484804"></a>

## Camera::destructor::operator ()

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CameraModel.h, строка 367 · prototype

```
void Camera::destructor::operator ()(Camera * camera)
```

[Разбор связанной реализации](symbols-0486.md#sym-485019)

<a id="sym-484805"></a>

## CoordinateSystemAligner::~CoordinateSystemAligner

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CoordinateSystemAligner.h, строка 27 · prototype

```
CoordinateSystemAligner::~CoordinateSystemAligner()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-484806"></a>

## CoordinateSystemAligner::alignCoordinateSystems

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CoordinateSystemAligner.h, строка 49 · prototype

```
void CoordinateSystemAligner::alignCoordinateSystems(ObjectPlane * ref,ObjectPlane * al,std::vector<Camera * > & cameras)
```

[Разбор связанной реализации](symbols-0486.md#sym-485030)

<a id="sym-484807"></a>

## CoordinateSystemAligner::neighborhoodCheck

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CoordinateSystemAligner.h, строка 67 · prototype

```
bool CoordinateSystemAligner::neighborhoodCheck(ObjectPlane * ref,ObjectPlane * al,std::vector<Camera * > & cameras)
```

[Разбор связанной реализации](symbols-0486.md#sym-485029)

<a id="sym-484808"></a>

## CoordinateSystemAligner::transformCamerasGlobal

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CoordinateSystemAligner.h, строка 82 · prototype

```
void CoordinateSystemAligner::transformCamerasGlobal(ObjectPlane * plane,std::vector<Camera * > & cameras)
```

[Разбор связанной реализации](symbols-0486.md#sym-485028)

<a id="sym-484809"></a>

## estimatePatternTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/CoordinateSystemAligner.h, строка 86 · prototype

```
Eigen::Matrix4<real_t> estimatePatternTransform(Camera * referent,ObjectPlane * plane,size_t refFrame,size_t alFrame)
```

[Разбор связанной реализации](symbols-0486.md#sym-485023)

<a id="sym-484810"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/DHInputOutput.h, строка 10 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::calib)
```

[Разбор связанной реализации](symbols-0486.md#sym-485031)

<a id="sym-484811"></a>

## loadCamerasXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/DHInputOutput.h, строка 16 · prototype

```
std::vector<Camera * > loadCamerasXml(const std::string & path)
```

[Разбор связанной реализации](symbols-0486.md#sym-485037)

<a id="sym-484812"></a>

## writeCamerasJson

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/DHInputOutput.h, строка 19 · prototype

```
void writeCamerasJson(const std::string & path,const std::vector<Camera * > & cameras,bool setOriginInFirstCamera)
```

[Разбор связанной реализации](symbols-0486.md#sym-485040)

<a id="sym-484813"></a>

## writeCamerasXml

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/DHInputOutput.h, строка 22 · prototype

```
void writeCamerasXml(const std::string & path,const std::vector<Camera * > & cameras,bool setOriginInFirstCamera)
```

[Разбор связанной реализации](symbols-0486.md#sym-485043)

<a id="sym-484814"></a>

## writeCamerasRealityCapture

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/DHInputOutput.h, строка 25 · prototype

```
void writeCamerasRealityCapture(const std::string & path,const std::vector<TITAN_NAMESPACE::MetaShapeCamera<T>> & cameras,int type)
```

[Разбор связанной реализации](symbols-0486.md#sym-485032)

<a id="sym-484815"></a>

## writeCameraRealityCapture

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/DHInputOutput.h, строка 28 · prototype

```
void writeCameraRealityCapture(const std::string & path,const TITAN_NAMESPACE::MetaShapeCamera<T> & camera,int type)
```

[Разбор связанной реализации](symbols-0486.md#sym-485033)

<a id="sym-484816"></a>

## calibPrintLastError

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Error.h, строка 14 · prototype

```
void calibPrintLastError(const char * message)
```

[Разбор связанной реализации](symbols-0486.md#sym-485046)

<a id="sym-484817"></a>

## calibGetLastErrorMessage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Error.h, строка 16 · prototype

```
const char * calibGetLastErrorMessage()
```

[Разбор связанной реализации](symbols-0486.md#sym-485047)

<a id="sym-484818"></a>

## calibGetLastErrorCode

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Error.h, строка 18 · prototype

```
CalibStatus calibGetLastErrorCode()
```

[Разбор связанной реализации](symbols-0486.md#sym-485048)

<a id="sym-484819"></a>

## Image::~Image

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Image.h, строка 36 · prototype

```
Image::~Image()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-484820"></a>

## Image::getPixels

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Image.h, строка 55 · prototype

```
std::optional<Eigen::MatrixX<real_t>> Image::getPixels()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484821"></a>

## Image::getModelTag

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Image.h, строка 64 · prototype

```
const char * Image::getModelTag() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484822"></a>

## Image::getCameraTag

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Image.h, строка 73 · prototype

```
const char * Image::getCameraTag() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484823"></a>

## Image::getFrameId

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Image.h, строка 82 · prototype

```
size_t Image::getFrameId() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484824"></a>

## Image::loadRaw

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Image.h, строка 107 · prototype

```
std::optional<Image * > Image::loadRaw(const char * path,const char * modelTag,const char * camTag,size_t frameId)
```

[Разбор связанной реализации](symbols-0486.md#sym-485058)

<a id="sym-484825"></a>

## Image::loadProxy

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Image.h, строка 129 · prototype

```
std::optional<Image * > Image::loadProxy(const char * path,const char * modelTag,const char * camTag,size_t frameId)
```

[Разбор связанной реализации](symbols-0486.md#sym-485059)

<a id="sym-484826"></a>

## Image::destructor::operator ()

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Image.h, строка 144 · prototype

```
void Image::destructor::operator ()(Image * image)
```

[Разбор связанной реализации](symbols-0486.md#sym-485060)

<a id="sym-484827"></a>

## ObjectPlane::~ObjectPlane

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 31 · prototype

```
ObjectPlane::~ObjectPlane()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-484828"></a>

## ObjectPlane::getPatternShape

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 48 · prototype

```
Eigen::Vector2i ObjectPlane::getPatternShape() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484829"></a>

## ObjectPlane::getLocalPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 61 · prototype

```
const Eigen::MatrixX<real_t> & ObjectPlane::getLocalPoints() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484830"></a>

## ObjectPlane::hasProjections

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 74 · prototype

```
bool ObjectPlane::hasProjections() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484831"></a>

## ObjectPlane::getGlobalPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 86 · prototype

```
Eigen::MatrixX<real_t> ObjectPlane::getGlobalPoints(size_t atFrame=0) const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484832"></a>

## ObjectPlane::getSquareSize

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 97 · prototype

```
real_t ObjectPlane::getSquareSize() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484833"></a>

## ObjectPlane::setTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 111 · prototype

```
void ObjectPlane::setTransform(const Eigen::Matrix4<real_t> & transform,size_t atFrame=0)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484834"></a>

## ObjectPlane::setNumberOfFrames

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 113 · prototype

```
void ObjectPlane::setNumberOfFrames(size_t numberOfFrames)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484835"></a>

## ObjectPlane::getTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 124 · prototype

```
const Eigen::Matrix4<real_t> & ObjectPlane::getTransform(size_t atFrame=0) const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484836"></a>

## ObjectPlane::isInternalType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 135 · function

```
bool ObjectPlane::isInternalType() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 135–135

```
135 Возвращает false
```

<a id="sym-484837"></a>

## ObjectPlane::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 157 · prototype

```
std::optional<ObjectPlane * > ObjectPlane::create(size_t pWidth,size_t pHeight,real_t squareSize)
```

[Разбор связанной реализации](symbols-0486.md#sym-485077)

<a id="sym-484838"></a>

## ObjectPlane::destructor::operator ()

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 172 · prototype

```
void ObjectPlane::destructor::operator ()(ObjectPlane * objectPlane)
```

[Разбор связанной реализации](symbols-0486.md#sym-485078)

<a id="sym-484839"></a>

## Object::~Object

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 180 · prototype

```
Object::~Object()
```

Явное объявление · строки 180–180

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-484840"></a>

## Object::getPlaneCount

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 195 · prototype

```
size_t Object::getPlaneCount() const
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484841"></a>

## Object::addObjectPlane

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 209 · prototype

```
void Object::addObjectPlane(ObjectPlane * plane)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484842"></a>

## Object::getObjectPlane

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 223 · prototype

```
ObjectPlane * Object::getObjectPlane(size_t planeId) const
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484843"></a>

## Object::sortPlanes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 237 · prototype

```
void Object::sortPlanes()
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484844"></a>

## Object::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 253 · prototype

```
Object * Object::create(const Eigen::Matrix4<real_t> & transform=Eigen::Matrix4<real_t>::Identity ())
```

[Разбор связанной реализации](symbols-0486.md#sym-485089)

<a id="sym-484845"></a>

## Object::destructor::operator ()

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 268 · prototype

```
void Object::destructor::operator ()(Object * object)
```

[Разбор связанной реализации](symbols-0486.md#sym-485090)

<a id="sym-484846"></a>

## ObjectPlaneProjection::~ObjectPlaneProjection

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 276 · prototype

```
ObjectPlaneProjection::~ObjectPlaneProjection()
```

Явное объявление · строки 276–276

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-484847"></a>

## ObjectPlaneProjection::getObjectPlane

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 292 · prototype

```
ObjectPlane * ObjectPlaneProjection::getObjectPlane() const
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484848"></a>

## ObjectPlaneProjection::setProjectionPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 307 · prototype

```
void ObjectPlaneProjection::setProjectionPoints(const Eigen::MatrixX<real_t> & points)
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484849"></a>

## ObjectPlaneProjection::getProjectionPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 319 · prototype

```
const Eigen::MatrixX<real_t> & ObjectPlaneProjection::getProjectionPoints() const
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484850"></a>

## ObjectPlaneProjection::setImage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 333 · prototype

```
void ObjectPlaneProjection::setImage(Image * image)
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484851"></a>

## ObjectPlaneProjection::getImage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 345 · prototype

```
Image * ObjectPlaneProjection::getImage() const
```

Явное объявление · строки 345–345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484852"></a>

## ObjectPlaneProjection::getTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 356 · prototype

```
const Eigen::Matrix4<real_t> ObjectPlaneProjection::getTransform() const
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484853"></a>

## ObjectPlaneProjection::setTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 367 · prototype

```
void ObjectPlaneProjection::setTransform(const Eigen::Matrix4<real_t> & transform)
```

Явное объявление · строки 367–367

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484854"></a>

## ObjectPlaneProjection::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 391 · prototype

```
ObjectPlaneProjection * ObjectPlaneProjection::create(ObjectPlane * plane,Image * image=nullptr,const Eigen::MatrixX<real_t> & points=Eigen::Matrix2<real_t>::Zero ())
```

[Разбор связанной реализации](symbols-0486.md#sym-485104)

<a id="sym-484855"></a>

## ObjectPlaneProjection::destructor::operator ()

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Object.h, строка 407 · prototype

```
void ObjectPlaneProjection::destructor::operator ()(ObjectPlaneProjection * objectPlaneProj)
```

[Разбор связанной реализации](symbols-0486.md#sym-485105)

<a id="sym-484856"></a>

## ObjectDetector::~ObjectDetector

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/ObjectDetector.h, строка 41 · prototype

```
ObjectDetector::~ObjectDetector()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-484857"></a>

## ObjectDetector::tryDetect

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/ObjectDetector.h, строка 63 · prototype

```
std::optional<std::vector<ObjectPlaneProjection * >> ObjectDetector::tryDetect()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-484858"></a>

## ObjectDetector::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/ObjectDetector.h, строка 86 · prototype

```
ObjectDetector * ObjectDetector::create(Image * image,Object * object,PatternDetect type)
```

[Разбор связанной реализации](symbols-0486.md#sym-485111)

<a id="sym-484859"></a>

## ObjectDetector::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/ObjectDetector.h, строка 105 · prototype

```
ObjectDetector * ObjectDetector::create(const std::vector<Image * > & images,Object * object,PatternDetect type)
```

[Разбор связанной реализации](symbols-0486.md#sym-485112)

<a id="sym-484860"></a>

## ObjectDetector::destructor::operator ()

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/ObjectDetector.h, строка 120 · prototype

```
void ObjectDetector::destructor::operator ()(ObjectDetector * detector)
```

[Разбор связанной реализации](symbols-0486.md#sym-485113)

<a id="sym-484861"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Utilities.h, строка 15 · prototype

```
CARBON_DISABLE_EIGEN_WARNINGS CARBON_RENABLE_WARNINGS CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::calib)
```

[Разбор связанной реализации](symbols-0486.md#sym-485116)

<a id="sym-484862"></a>

## inverseGeometricTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Utilities.h, строка 47 · prototype

```
void inverseGeometricTransform(Eigen::Matrix4<real_t> & transformation)
```

[Разбор связанной реализации](symbols-0486.md#sym-485118)

<a id="sym-484863"></a>

## pointFromRow3dHomogenious

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Utilities.h, строка 64 · prototype

```
bool pointFromRow3dHomogenious(const Eigen::MatrixX<real_t> & matrix,size_t row,Eigen::Vector4<real_t> & point)
```

[Разбор связанной реализации](symbols-0486.md#sym-485119)

<a id="sym-484864"></a>

## pointFromRow3d

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Utilities.h, строка 83 · prototype

```
void pointFromRow3d(const Eigen::MatrixX<real_t> & matrix,size_t row,Eigen::Vector3<real_t> & point)
```

[Разбор связанной реализации](symbols-0486.md#sym-485120)

<a id="sym-484865"></a>

## rowFromPoint3d

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Utilities.h, строка 102 · prototype

```
void rowFromPoint3d(Eigen::MatrixX<real_t> & matrix,size_t row,const Eigen::VectorX<real_t> & point)
```

[Разбор связанной реализации](symbols-0486.md#sym-485121)

<a id="sym-484866"></a>

## pointFromRow2dHomogenious

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Utilities.h, строка 121 · prototype

```
void pointFromRow2dHomogenious(const Eigen::MatrixX<real_t> & matrix,size_t row,Eigen::Vector3<real_t> & point)
```

[Разбор связанной реализации](symbols-0486.md#sym-485122)

<a id="sym-484867"></a>

## pointFromRow2d

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Utilities.h, строка 140 · prototype

```
void pointFromRow2d(const Eigen::MatrixX<real_t> & matrix,size_t row,Eigen::Vector2<real_t> & point)
```

[Разбор связанной реализации](symbols-0486.md#sym-485123)

<a id="sym-484868"></a>

## rowFromPoint2d

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Utilities.h, строка 159 · prototype

```
void rowFromPoint2d(Eigen::MatrixX<real_t> & matrix,size_t row,const Eigen::VectorX<real_t> & point)
```

[Разбор связанной реализации](symbols-0486.md#sym-485124)

<a id="sym-484869"></a>

## makeTransformationMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Utilities.h, строка 179 · prototype

```
Eigen::Matrix4<real_t> makeTransformationMatrix(const Eigen::Matrix3<real_t> & rotation,const Eigen::Vector3<real_t> & translation)
```

[Разбор связанной реализации](symbols-0486.md#sym-485125)

<a id="sym-484870"></a>

## rotationMatrixToQuaternion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Utilities.h, строка 192 · prototype

```
Eigen::Vector4<real_t> rotationMatrixToQuaternion(const Eigen::Matrix3<real_t> & rotation)
```

[Разбор связанной реализации](symbols-0486.md#sym-485127)

<a id="sym-484871"></a>

## quaternionToRotationMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Utilities.h, строка 205 · prototype

```
Eigen::Matrix3<real_t> quaternionToRotationMatrix(const Eigen::Vector4<real_t> & quaternion)
```

[Разбор связанной реализации](symbols-0486.md#sym-485130)

<a id="sym-484872"></a>

## quaternionToNormQuat

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Utilities.h, строка 218 · prototype

```
Eigen::Vector3<real_t> quaternionToNormQuat(const Eigen::Vector4<real_t> & quat)
```

[Разбор связанной реализации](symbols-0486.md#sym-485128)

<a id="sym-484873"></a>

## normQuatToQuaternion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Utilities.h, строка 231 · prototype

```
Eigen::Vector4<real_t> normQuatToQuaternion(const Eigen::Vector3<real_t> & normQuat)
```

[Разбор связанной реализации](symbols-0486.md#sym-485129)

<a id="sym-484874"></a>

## vectorToQuaternion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Utilities.h, строка 244 · prototype

```
Eigen::Vector4<real_t> vectorToQuaternion(const Eigen::Vector3<real_t> & vec)
```

[Разбор связанной реализации](symbols-0486.md#sym-485132)

<a id="sym-484875"></a>

## averageTransformationMatrices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Utilities.h, строка 257 · prototype

```
Eigen::Matrix4<real_t> averageTransformationMatrices(const std::vector<Eigen::Matrix4<real_t>> & transformations)
```

[Разбор связанной реализации](symbols-0486.md#sym-485131)

<a id="sym-484876"></a>

## quaternionMultFast

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Utilities.h, строка 273 · prototype

```
Eigen::Vector4<real_t> quaternionMultFast(const Eigen::Vector4<real_t> & q1,const Eigen::Vector4<real_t> & q2)
```

[Разбор связанной реализации](symbols-0486.md#sym-485133)

<a id="sym-484877"></a>

## triangulatePoint

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Utilities.h, строка 300 · prototype

```
std::optional<Eigen::MatrixX<real_t>> triangulatePoint(const Eigen::Vector2<real_t> & p2d1,const Eigen::Vector2<real_t> & p2d2,const Eigen::Matrix3<real_t> & K1,const Eigen::Matrix3<real_t> & K2,const Eigen::Matrix4<real_t> & T1,const Eigen::Matrix4<real_t> & T2)
```

[Разбор связанной реализации](symbols-0486.md#sym-485134)

<a id="sym-484878"></a>

## triangulatePoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Utilities.h, строка 327 · prototype

```
std::optional<Eigen::MatrixX<real_t>> triangulatePoints(const Eigen::MatrixX<real_t> & p2d1,const Eigen::MatrixX<real_t> & p2d2,const Eigen::Matrix3<real_t> & K1,const Eigen::Matrix3<real_t> & K2,const Eigen::Matrix4<real_t> & T1,const Eigen::Matrix4<real_t> & T2)
```

[Разбор связанной реализации](symbols-0486.md#sym-485135)

<a id="sym-484879"></a>

## calculateMeanSquaredError

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Utilities.h, строка 341 · prototype

```
std::optional<real_t> calculateMeanSquaredError(const Eigen::MatrixX<real_t> & lhs,const Eigen::MatrixX<real_t> & rhs)
```

[Разбор связанной реализации](symbols-0486.md#sym-485136)

<a id="sym-484880"></a>

## transformPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/include/calib/Utilities.h, строка 343 · prototype

```
void transformPoints(Eigen::MatrixX<real_t> & points,const Eigen::Matrix4<real_t> & transform)
```

[Разбор связанной реализации](symbols-0486.md#sym-485137)

<a id="sym-484881"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 29 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::calib)
```

Границы Ctags · строки 29–37

```
33 Объявляет — Affine<real_t, 3, 3> transform;
34 Вызывает transform.SetLinear(rot)
35 Вызывает transform.SetTranslation(tvec)
36 Возвращает transform
```

<a id="sym-484882"></a>

## DiffDataCamera::DiffDataCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 43 · function

```
DiffDataCamera::DiffDataCamera(const DiffDataAffine<T,3,3> & diffDataAffine,const DiffData<T> & K,const DiffData<T> & D)
```

AST · строки 43–45

```
43 Инициализирует — : m_diffDataAffine( diffDataAffine.Clone()), m_diffIntrinsics(K.Clone()), m_diffDistortion(D.Clone())
45 Пустое тело функции.
```

<a id="sym-484883"></a>

## DiffDataCamera::Project

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 47 · function

```
DiffDataMatrix<T,2,-1> DiffDataCamera::Project(const DiffDataMatrix<T,3,-1> & points) const
```

AST · строки 47–94

```
50 Объявляет — DiffDataMatrix<T, 3, -1> pointsInCameraSpace = m_diffDataAffine.Transform(points);
52 Объявляет — const size_t numVertices = pointsInCameraSpace.Cols();
53 Объявляет — std::vector<DiffScalar<T>> diffScalars;
54 Вызывает diffScalars.reserve(numVertices * size_t(2))
56 Цикл — for (int i = 0; i < (int)numVertices; ++i)
58   Объявляет — DiffScalar<T> vx = ExtractScalar<T>(pointsInCameraSpace, 3 * i + 0);
59   Объявляет — DiffScalar<T> vy = ExtractScalar<T>(pointsInCameraSpace, 3 * i + 1);
60   Объявляет — DiffScalar<T> vz = ExtractScalar<T>(pointsInCameraSpace, 3 * i + 2);
63   Объявляет — DiffScalar<T> x = vx / vz;
64   Объявляет — DiffScalar<T> y = vy / vz;
65   Объявляет — DiffScalar<T> xx = x * x;
66   Объявляет — DiffScalar<T> xy = x * y;
67   Объявляет — DiffScalar<T> yy = y * y;
68   Объявляет — DiffScalar<T> r2 = xx + yy;
69   Объявляет — DiffScalar<T> r4 = r2 * r2;
70   Объявляет — DiffScalar<T> r6 = r4 * r2;
71   Объявляет — DiffScalar<T> K1 = ExtractScalar<T>(m_diffDistortion, 0);
72   Объявляет — DiffScalar<T> K2 = ExtractScalar<T>(m_diffDistortion, 1);
73   Объявляет — DiffScalar<T> K3 = ExtractScalar<T>(m_diffDistortion, 4);
74   Объявляет — DiffScalar<T> radial = (T(1) + K1 * r2 + K2 * r4 + K3 * r6);
75   Объявляет — DiffScalar<T> P1 = ExtractScalar<T>(m_diffDistortion, 2);
76   Объявляет — DiffScalar<T> P2 = ExtractScalar<T>(m_diffDistortion, 3);
77   Объявляет — DiffScalar<T> tangentialX = P1 * (r2 + T(2) * xx) + T(2) * P2 * xy;
78   Объявляет — DiffScalar<T> tangentialY = P2 * (r2 + T(2) * yy) + T(2) * P1 * xy;
79   Объявляет — DiffScalar<T> xdash = x * radial + tangentialX;
80   Объявляет — DiffScalar<T> ydash = y * radial + tangentialY;
85   Объявляет — DiffScalar<T> f = ExtractScalar<T>(m_diffIntrinsics, 0);
86   Объявляет — DiffScalar<T> cx = ExtractScalar<T>(m_diffIntrinsics, 1);
87   Объявляет — DiffScalar<T> cy = ExtractScalar<T>(m_diffIntrinsics, 2);
88   Объявляет — DiffScalar<T> u = f * xdash + cx;
89   Объявляет — DiffScalar<T> v = f * ydash + cy;
90   Вызывает diffScalars.emplace_back(u)
91   Вызывает diffScalars.emplace_back(v)
93 Возвращает DiffDataMatrix<T, 2, -1>(2, static_cast<int>(numVertices), AssembleDiffData<T>(diffScalars))
```

<a id="sym-484884"></a>

## CameraVariable::SetCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 106 · function

```
void CameraVariable::SetCamera(const Eigen::Matrix3<T> & K,const Eigen::VectorX<T> & D,const Eigen::Matrix3<T> & R,const Eigen::Vector3<T> & t)
```

AST · строки 106–115

```
108 Объявляет — Eigen::Vector3<T> Kvec;
110 Операция — Kvec << K(0, 0), K(0, 2), K(1, 2)
112 Записывает в m_intrinsics значение std::make_unique<VectorVariable<T>>(Kvec)
113 Записывает в m_distortion значение std::make_unique<VectorVariable<T>>(D)
114 Вызывает m_varAffine.SetAffine(Eigen2Affine(R, t))
```

<a id="sym-484885"></a>

## CameraVariable::getIntrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 117 · function

```
Eigen::Matrix3<T> CameraVariable::getIntrinsics()
```

AST · строки 117–125

```
119 Объявляет — auto Kvec = m_intrinsics->Value();
120 Объявляет — Eigen::Matrix3<T> K;
121 Операция — K << Kvec(0), T(0), Kvec(1), T(0), Kvec(0), Kvec(2), T(0), T(0), T(1)
124 Возвращает K
```

<a id="sym-484886"></a>

## CameraVariable::getDistortion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 127 · function

```
Eigen::VectorX<T> CameraVariable::getDistortion()
```

Возвращает результат m_distortion->Value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает m_distortion->Value()
```

<a id="sym-484887"></a>

## CameraVariable::getRotation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 129 · function

```
Eigen::Matrix3<T> CameraVariable::getRotation()
```

AST · строки 129–129

```
129 Возвращает m_varAffine.Affine().Linear()
```

<a id="sym-484888"></a>

## CameraVariable::getTranslation

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 131 · function

```
Eigen::Vector3<T> CameraVariable::getTranslation()
```

AST · строки 131–131

```
131 Возвращает m_varAffine.Affine().Translation()
```

<a id="sym-484889"></a>

## CameraVariable::Evaluate

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 133 · function

```
DiffDataCamera<T> CameraVariable::Evaluate(Context<T> * context)
```

AST · строки 133–138

```
135 Возвращает DiffDataCamera<T>(m_varAffine.EvaluateAffine(context), m_intrinsics->Evaluate(context), m_distortion->Evaluate(context))
```

<a id="sym-484890"></a>

## CameraVariable::IndividualConstantIndices

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 140 · function

```
void CameraVariable::IndividualConstantIndices(const std::vector<int> & intrConst,const std::vector<int> & distConst)
```

AST · строки 140–144

```
142 Вызывает m_intrinsics->MakeIndividualIndicesConstant(intrConst)
143 Вызывает m_distortion->MakeIndividualIndicesConstant(distConst)
```

<a id="sym-484891"></a>

## CameraVariable::MakeConstant

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 146 · function

```
void CameraVariable::MakeConstant()
```

AST · строки 146–151

```
148 Вызывает m_varAffine.MakeConstant(true, true)
149 Вызывает m_distortion->MakeConstant()
150 Вызывает m_intrinsics->MakeConstant()
```

<a id="sym-484892"></a>

## CameraVariable::FixIntrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 153 · function

```
void CameraVariable::FixIntrinsics()
```

Передаёт управление m_intrinsics->MakeConstant без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 153–153

```
153 Вызывает m_intrinsics->MakeConstant()
```

<a id="sym-484893"></a>

## CameraVariable::FixDistortion

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 155 · function

```
void CameraVariable::FixDistortion()
```

Передаёт управление m_distortion->MakeConstant без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–155

```
155 Вызывает m_distortion->MakeConstant()
```

<a id="sym-484894"></a>

## calculateReprojectionError

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 164 · function

```
real_t calculateReprojectionError(const Eigen::MatrixX<real_t> & points,const std::vector<Eigen::Matrix4<real_t>> & objTransforms,const std::vector<std::vector<Eigen::MatrixX<real_t>>> & imagePoints,const std::vector<std::vector<bool>> & visibility,const std::vector<Eigen::Matrix3<real_t>> & cameraMatrix,const std::vector<Eigen::Matrix4<real_t>> & transform,const std::vector<Eigen::VectorX<real_t>> & distCoeffs)
```

AST · строки 164–197

```
172 Объявляет — const size_t numFrames = objTransforms.size();
173 Объявляет — const size_t numCameras = cameraMatrix.size();
174 Объявляет — real_t globalMse = 0;
176 Цикл — for (size_t i = 0; i < numCameras; i++)
178   Цикл — for (size_t j = 0; j < numFrames; j++)
180     Если (!visibility[i][j])
182       Переходит к следующей итерации — continue;
184     Объявляет — Eigen::MatrixX<real_t> curr3d = points;
185     Объявляет — Eigen::MatrixX<real_t> curr2d = imagePoints[i][j];
187     Вызывает transformPoints(curr3d, objTransforms[j])
189     Объявляет — Eigen::MatrixX<real_t> reproj2d;
190     Вызывает projectPointsOnImagePlane(curr3d, cameraMatrix[i], distCoeffs[i], transform[i], reproj2d)
191     Объявляет — real_t localMse = calculateMeanSquaredError(curr2d, reproj2d).value();
192     Обновляет globalMse операцией += с localMse
196 Возвращает sqrt(globalMse / (real_t(numFrames) * real_t(numCameras)))
```

<a id="sym-484895"></a>

## fbCalculateReprojectionError

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 199 · function

```
real_t fbCalculateReprojectionError(const std::vector<Eigen::MatrixX<real_t>> & points,const std::vector<std::vector<Eigen::MatrixX<real_t>>> & imagePoints,const std::vector<std::vector<std::vector<bool>>> & visibility,const std::vector<Eigen::Matrix3<real_t>> & cameraMatrix,const std::vector<Eigen::Matrix4<real_t>> & transform,const std::vector<Eigen::VectorX<real_t>> & distCoeffs)
```

AST · строки 199–234

```
206 Объявляет — const size_t numFrames = imagePoints.size();
207 Объявляет — const size_t numCameras = cameraMatrix.size();
208 Объявляет — real_t globalMse = 0;
209 Цикл — for (size_t j = 0; j < numFrames; j++)
211   Цикл — for (size_t i = 0; i < numCameras; i++)
213     Объявляет — real_t frameMse = 0;
215     Объявляет — size_t numPoints = imagePoints[j][i].rows();
216     Операция — std::cout << numPoints << std::endl
217     Цикл — for (size_t k = 0; k < numPoints; k++)
219       Если (visibility[j][i][k])
221         Объявляет — Eigen::Vector3<real_t> curr3d = points[j].row(k);
222         Объявляет — Eigen::Vector2<real_t> curr2d = imagePoints[j][i].row(k);
223         Объявляет — Eigen::MatrixX<real_t> reproj2d;
224         Записывает в reproj2d значение projectPointOnImagePlane(curr3d, cameraMatrix[i], distCoeffs[i], transform[i])
225         Объявляет — real_t localMse = (curr2d(0) - reproj2d(0)) * (curr2d(0) - reproj2d(0)) + (curr2d(1) - reproj2d(1)) * (curr2d(1) - reproj2d(1));
227         Обновляет frameMse операцией += с localMse
230     Обновляет globalMse операцией += с frameMse / numPoints
233 Возвращает sqrt(globalMse / (real_t(numFrames) * real_t(numCameras)))
```

<a id="sym-484896"></a>

## bundleAdjustment

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 236 · function

```
std::optional<real_t> bundleAdjustment(const Eigen::MatrixX<real_t> & points,std::vector<Eigen::Matrix4<real_t>> & objTransform,const std::vector<std::vector<Eigen::MatrixX<real_t>>> & imagePoints,const std::vector<std::vector<bool>> & visibility,std::vector<Eigen::Matrix3<real_t>> & cameraMatrix,std::vector<Eigen::Matrix4<real_t>> & cameraTransform,std::vector<Eigen::VectorX<real_t>> & distCoeffs,const BAParams & params)
```

AST · строки 236–373

```
245 Вызывает CARBON_ASSERT((cameraMatrix.size() == cameraTransform.size()) && (cameraTransform.size() == distCoeffs.size()) && (distCoeffs.size() == visibility.size()), "Error in input size vectors R,T... in bundleAdjustment")
249 Цикл — for (size_t i = 0; i < cameraMatrix.size(); i++)
251   Вызывает CARBON_ASSERT(distCoeffs[i].size() == 5, "Error in distortion coeff (must be 1x5 or 5x1) in bundleAdjustment")
254 Объявляет — const size_t frameCount = objTransform.size();
255 Объявляет — const size_t cameraCount = cameraTransform.size();
256 Объявляет — std::vector<AffineVariable<QuaternionVariable<real_t>>> object2worldTransformsVariables(frameCount);
258 Цикл — for (size_t frameNumber = 0; frameNumber < frameCount; frameNumber++)
260   Объявляет — Eigen::Matrix3<real_t> objRot;
261   Объявляет — Eigen::Vector3<real_t> objTrans;
262   Вызывает splitRotationAndTranslation(objTransform[frameNumber], objRot, objTrans)
264   Объявляет — Affine<real_t, 3, 3> currentObjectTransform = Eigen2Affine(objRot, objTrans);
265   Вызывает object2worldTransformsVariables[frameNumber].SetAffine(currentObjectTransform)
268 Объявляет — std::vector<CameraVariable<real_t>> cameraVariables(cameraCount);
270 Цикл — for (size_t cameraNumber = 0; cameraNumber < cameraCount; cameraNumber++)
272   Объявляет — Eigen::Matrix3<real_t> cameraRot;
273   Объявляет — Eigen::Vector3<real_t> cameraTrans;
274   Вызывает splitRotationAndTranslation(cameraTransform[cameraNumber], cameraRot, cameraTrans)
275   Вызывает cameraVariables[cameraNumber].SetCamera(cameraMatrix[cameraNumber], distCoeffs[cameraNumber], cameraRot, cameraTrans)
276   Вызывает cameraVariables[cameraNumber].IndividualConstantIndices(params.fixedIntrinsicIndices, params.fixedDistortionIndices)
277   Если (!params.optimizeIntrinsics)
279     Вызывает cameraVariables[cameraNumber].FixIntrinsics()
281   Если (!params.optimizeDistortion)
283     Вызывает cameraVariables[cameraNumber].FixDistortion()
287 Объявляет — DiffDataMatrix<real_t, 3, -1> diffObjectPoints(Eigen::Map<const Eigen::Matrix<real_t, 3, -1, Eigen::RowMajor>>( (const real_t*)points.data(), 3, points.rows()).template cast<real_t>());
292 Объявляет — std::function<DiffData<real_t>(Context<real_t>*)> evaluationFunction = [&](Context<real_t>* context) { Cost<real_t> cost; for (size_t cameraNumber = 0; cameraNumber < cameraCount; cameraNumber++) { CameraVariable<real_t>& cameraVariable = cameraVariables[cameraNumber]; DiffDataCamera<real_t> diffCamera = cameraVariable.Evaluate(context); for (size_t frameNumber = 0; frameNumber < frameCount; frameNumber++) { /* *INDENT-OFF* */ DiffDataAffine<real_t, 3, 3> diffObject2WorldTransform = object2worldTransformsVariables[frameNumber].EvaluateAffine(context); DiffDataMatrix<real_t, 3, -1> diffObjectPointsTransformedToWorld = diffObject2WorldTransform.Transform(diffObjectPoints); auto currentImagePoints = Eigen::Map<const Eigen::Matrix<real_t, 2, -1, Eigen::RowMajor>>( (const real_t*)imagePoints[cameraNumber][frameNumber].data(), 2, points.rows()).template cast<real_t>(); /* *INDENT-ON* */ DiffDataMatrix<real_t, 2, -1> diffProjection = diffCamera.Project( diffObjectPointsTransformedToWorld); if (visibility[cameraNumber][frameNumber]) { Eigen::VectorX<real_t> weights = Eigen::VectorX<real_t>::Ones(currentImagePoints.cols()); cost.Add(PointPointConstraintFunction<real_t, 2>::Evaluate(diffProjection, currentImagePoints, weights, real_t(1)), real_t(1)); } } } return cost.CostToDiffData(); };
333 Объявляет — GaussNewtonSolver<real_t> solver;
335 Объявляет — DiffData<real_t> initialResult = evaluationFunction(nullptr);
336 Объявляет — const real_t startEnergy = initialResult.Value().squaredNorm();
338 Если (!solver.Solve(evaluationFunction, static_cast<int>(params.iterations)))
340   Вызывает LOG_WARNING("Bundle adjustment error: Cannot solve bundle adjustment problem.")
341   Возвращает std::nullopt
343 Объявляет — DiffData<real_t> finalResult = evaluationFunction(nullptr);
344 Объявляет — const real_t finalEnergy = finalResult.Value().squaredNorm();
345 Операция — std::cout << startEnergy << " " << finalEnergy << std::endl
346 Если (finalEnergy > startEnergy)
348   Вызывает LOG_WARNING("Bundle adjustment error: Final energy larger than starting energy.")
349   Возвращает std::nullopt
352 Цикл — for (size_t cameraNumber = 0; cameraNumber < cameraCount; cameraNumber++)
354   Объявляет — Eigen::Matrix3<real_t> estCamRot = cameraVariables[cameraNumber].getRotation();
355   Объявляет — Eigen::Vector3<real_t> estCamTrans = cameraVariables[cameraNumber].getTranslation();
356   Объявляет — Eigen::Matrix4<real_t> newCameraTransform = makeTransformationMatrix(estCamRot, estCamTrans);
357   Объявляет — Eigen::Matrix3<real_t> newCameraMatrix = cameraVariables[cameraNumber].getIntrinsics();
358   Объявляет — Eigen::VectorX<real_t> newDistortionCoeffs = cameraVariables[cameraNumber].getDistortion();
359   Записывает в cameraTransform[cameraNumber] значение newCameraTransform
360   Записывает в cameraMatrix[cameraNumber] значение newCameraMatrix
361   Записывает в distCoeffs[cameraNumber] значение newDistortionCoeffs
363   Цикл — for (size_t frameNumber = 0; frameNumber < frameCount; frameNumber++)
365     Объявляет — Affine<real_t, 3, 3> objTransformAffine = object2worldTransformsVariables[frameNumber].Affine();
366     Объявляет — Eigen::Matrix4<real_t> newObjectTransform = makeTransformationMatrix(objTransformAffine.Linear(), objTransformAffine.Translation());
368     Записывает в objTransform[frameNumber] значение newObjectTransform
372 Возвращает calculateReprojectionError(points, objTransform, imagePoints, visibility, cameraMatrix, cameraTransform, distCoeffs)
```

<a id="sym-484897"></a>

## bundleAdjustment::__anon39ce749c0102

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 293 · function

```
bundleAdjustment::__anon39ce749c0102(Context<real_t>* context)
```

Лямбда AST · строки 293–331

```
293 Захват лямбды — [&]
294 Объявляет — Cost<real_t> cost;
295 Цикл — for (size_t cameraNumber = 0; cameraNumber < cameraCount; cameraNumber++)
297   Объявляет — CameraVariable<real_t>& cameraVariable = cameraVariables[cameraNumber];
298   Объявляет — DiffDataCamera<real_t> diffCamera = cameraVariable.Evaluate(context);
300   Цикл — for (size_t frameNumber = 0; frameNumber < frameCount; frameNumber++)
303     Объявляет — DiffDataAffine<real_t, 3, 3> diffObject2WorldTransform = object2worldTransformsVariables[frameNumber].EvaluateAffine(context);
306     Объявляет — DiffDataMatrix<real_t, 3, -1> diffObjectPointsTransformedToWorld = diffObject2WorldTransform.Transform(diffObjectPoints);
309     Объявляет — auto currentImagePoints = Eigen::Map<const Eigen::Matrix<real_t, 2, -1, Eigen::RowMajor>>( (const real_t*)imagePoints[cameraNumber][frameNumber].data(), 2, points.rows()).template cast<real_t>();
315     Объявляет — DiffDataMatrix<real_t, 2, -1> diffProjection = diffCamera.Project( diffObjectPointsTransformedToWorld);
318     Если (visibility[cameraNumber][frameNumber])
320       Объявляет — Eigen::VectorX<real_t> weights = Eigen::VectorX<real_t>::Ones(currentImagePoints.cols());
321       Вызывает cost.Add(PointPointConstraintFunction<real_t, 2>::Evaluate(diffProjection, currentImagePoints, weights, real_t(1)), real_t(1))
330 Возвращает cost.CostToDiffData()
```

<a id="sym-484898"></a>

## countNonZero

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 375 · function

```
int countNonZero(const std::vector<bool> & array)
```

AST · строки 375–386

```
377 Объявляет — int count = 0;
378 Цикл — for (size_t i = 0; i < array.size(); i++)
380   Если (array[i] != 0)
382     Операция — count++
385 Возвращает count
```

<a id="sym-484899"></a>

## reorganizeByVisibility

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 388 · function

```
void reorganizeByVisibility(Eigen::MatrixX<real_t> & points,Eigen::MatrixX<real_t> & imagePoints,const std::vector<bool> & vis)
```

AST · строки 388–405

```
390 Объявляет — int visSize = countNonZero(vis);
391 Объявляет — Eigen::MatrixX<real_t> newProjPoints(visSize, 3);
392 Объявляет — Eigen::MatrixX<real_t> newImgPoints(visSize, 2);
393 Объявляет — int counter = 0;
394 Цикл — for (size_t i = 0; i < vis.size(); i++)
396   Если (vis[i] == 1)
398     Записывает в newProjPoints.row(counter) значение points.row(i)
399     Записывает в newImgPoints.row(counter) значение imagePoints.row(i)
400     Операция — counter++
403 Записывает в points значение newProjPoints
404 Записывает в imagePoints значение newImgPoints
```

<a id="sym-484900"></a>

## visibilityToWeights

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 407 · function

```
Eigen::VectorX<real_t> visibilityToWeights(const std::vector<bool> & vis)
```

AST · строки 407–419

```
409 Объявляет — Eigen::VectorX<real_t> w = Eigen::VectorX<real_t>::Zero((vis.size()));
410 Цикл — for (size_t i = 0; i < vis.size(); ++i)
412   Если (vis[i])
414     Записывает в w[i] значение 1.0
418 Возвращает w
```

<a id="sym-484901"></a>

## triangulatePointsForFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 421 · function

```
Eigen::MatrixX<real_t> triangulatePointsForFrame(const std::vector<std::vector<Eigen::Vector2<real_t>>> & referencePoints,const std::vector<Eigen::Matrix3<real_t>> & cameraMatrix,const std::vector<Eigen::Matrix4<real_t>> & cameraTransform)
```

AST · строки 421–460

```
425 Вызывает CALIB_CRITICAL(referencePoints.size() != cameraMatrix.size(), "Reference points for preserving scale must be provided for all cameras")
427 Объявляет — std::vector<Eigen::Matrix3<real_t>> Ks;
428 Объявляет — std::vector<Eigen::Matrix4<real_t>> Ts;
429 Объявляет — std::vector<Eigen::MatrixX<real_t>> referencePointsVector;
431 Цикл — for (size_t cameraIndex = 0; cameraIndex < referencePoints.size(); ++cameraIndex)
433   Вызывает CALIB_CRITICAL(referencePoints[cameraIndex].size() != 2, "For calculating distance we need two points per camera for every frame")
435   Объявляет — Eigen::MatrixX<real_t> cameraPoints(referencePoints[cameraIndex].size(), 2);
436   Цикл — for (size_t pointIndex = 0; pointIndex < referencePoints[cameraIndex].size(); ++pointIndex)
438     Вызывает rowFromPoint2d(cameraPoints, pointIndex, referencePoints[cameraIndex][pointIndex])
441   Объявляет — const Eigen::Matrix3<real_t>& intrinsics = cameraMatrix[cameraIndex];
442   Объявляет — const Eigen::Matrix4<real_t>& extrinsics = cameraTransform[cameraIndex];
444   Вызывает Ks.push_back(intrinsics)
445   Вызывает Ts.push_back(extrinsics)
446   Вызывает referencePointsVector.push_back(std::move(cameraPoints))
449 Объявляет — std::optional<Eigen::MatrixX<real_t>> triangulatedPointsOpt = triangulatePoints(referencePointsVector[0], referencePointsVector[1], Ks[0], Ks[1], Ts[0], Ts[1]);
452 Если (!triangulatedPointsOpt.has_value())
454   Вызывает CALIB_CRITICAL(false, "Failed to triangulate the points necessary for preserving scale")
457 Объявляет — Eigen::MatrixX<real_t> triangulatedPoints = std::move(triangulatedPointsOpt.value());
459 Возвращает triangulatedPoints
```

<a id="sym-484902"></a>

## featureBundleAdjustment

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 462 · function

```
std::optional<real_t> featureBundleAdjustment(std::vector<Eigen::MatrixX<real_t>> & points,const std::vector<std::vector<Eigen::MatrixX<real_t>>> & imagePoints,const std::vector<std::vector<std::vector<bool>>> & visibility,std::vector<Eigen::Matrix3<real_t>> & cameraMatrix,std::vector<Eigen::Matrix4<real_t>> & cameraTransform,std::vector<Eigen::VectorX<real_t>> & distCoeffs,const FBBAParams & params)
```

AST · строки 462–656

```
470 Объявляет — real_t initMse = fbCalculateReprojectionError(points, imagePoints, visibility, cameraMatrix, cameraTransform, distCoeffs);
471 Операция — std::cout << "initMse: " << initMse << std::endl
473 Если ((cameraMatrix.size() != cameraTransform.size()) || cameraTransform.size() != distCoeffs.size())
475   Вызывает CALIB_CRITICAL(false, "Error in input size vectors R,T... in bundleAdjustment")
478 Цикл — for (size_t i = 0; i < cameraMatrix.size(); i++)
480   Вызывает CALIB_CRITICAL(distCoeffs[i].size() != 5, "Error in distortion coeff  (must be 1x5 or 5x1) in bundleAdjustment")
483 Объявляет — const size_t frameCount = params.frameNum;
484 Объявляет — const size_t cameraCount = static_cast<size_t>(cameraTransform.size());
486 Объявляет — std::vector<CameraVariable<real_t>> cameraVariables(cameraCount);
487 Цикл — for (size_t cameraNumber = 0; cameraNumber < cameraCount; cameraNumber++)
489   Объявляет — Eigen::Matrix3<real_t> cameraRot;
490   Объявляет — Eigen::Vector3<real_t> cameraTrans;
491   Вызывает splitRotationAndTranslation(cameraTransform[cameraNumber], cameraRot, cameraTrans)
492   Вызывает cameraVariables[cameraNumber].SetCamera(cameraMatrix[cameraNumber], distCoeffs[cameraNumber], cameraRot, cameraTrans)
493   Вызывает cameraVariables[cameraNumber].IndividualConstantIndices(params.fixedIntrinsicIndices, params.fixedDistortionIndices)
494   Если (!params.optimizeIntrinsics)
496     Вызывает cameraVariables[cameraNumber].FixIntrinsics()
498   Если (!params.optimizeDistortion)
500     Вызывает cameraVariables[cameraNumber].FixDistortion()
504 Объявляет — std::vector<VectorVariable<real_t>> pointsVariable;
505 Цикл — for (size_t frameNumber = 0; frameNumber < frameCount; ++frameNumber)
507   Объявляет — Eigen::Matrix<real_t, 3, -1> objectPoints(Eigen::Map<const Eigen::Matrix<real_t, 3, -1, Eigen::RowMajor>>( (const real_t*)points[frameNumber].data(), 3, points[frameNumber].rows()).template cast<real_t>());
511   Объявляет — Eigen::VectorX<real_t> pointsVec = Eigen::Map<const Eigen::VectorX<real_t>, Eigen::ColMajor>(objectPoints.data(), points[frameNumber].size());
513   Объявляет — VectorVariable<real_t> variable(static_cast<int>(points[frameNumber].size()));
514   Вызывает variable.Set(pointsVec)
516   Если (!params.optimizePoints)
518     Вызывает variable.MakeConstant()
521   Вызывает pointsVariable.push_back(std::move(variable))
524 Объявляет — std::vector<MatrixVariable<real_t, 3, 2>> triangulatedPointsVars;
526 Если (params.fixedScale)
528   Вызывает CALIB_CRITICAL(params.referencePoints.empty(), "Reference points are not provided")
529   Вызывает CALIB_CRITICAL(params.referencePoints.size() != frameCount, "Number of reference points must be provided for every frame")
531   Перебор — for (const std::vector<std::vector<Eigen::Vector2<real_t>>>& Points : params.referencePoints)
533     Объявляет — Eigen::MatrixX<real_t> triangulatedPoints = calib::triangulatePointsForFrame(Points, cameraMatrix, cameraTransform);
535     Объявляет — Eigen::Vector3<real_t> triangulatedPoint1, triangulatedPoint2;
536     Вызывает calib::pointFromRow3d(triangulatedPoints, 0, triangulatedPoint1)
537     Вызывает calib::pointFromRow3d(triangulatedPoints, 1, triangulatedPoint2)
539     Объявляет — Eigen::Matrix<real_t, 3, 2> triangulatedPointsMatrix;
540     Записывает в triangulatedPointsMatrix.col(0) значение std::move(triangulatedPoint1)
541     Записывает в triangulatedPointsMatrix.col(1) значение std::move(triangulatedPoint2)
543     Объявляет — MatrixVariable<real_t, 3, 2> triangulatedPointsVar;
544     Вызывает triangulatedPointsVar.SetMatrix(triangulatedPointsMatrix)
546     Вызывает triangulatedPointsVars.push_back(std::move(triangulatedPointsVar))
550 Объявляет — std::function<DiffData<real_t>(Context<real_t>*)> evaluationFunction = [&](Context<real_t>* context) { Cost<real_t> cost; for (size_t frameNumber = 0; frameNumber < frameCount; frameNumber++) { DiffDataMatrix<real_t, 3, -1> diffObjectPoints(3, static_cast<int>(points[frameNumber].rows()), pointsVariable[frameNumber].Evaluate(context)); for (size_t cameraNumber = 0; cameraNumber < cameraCount; cameraNumber++) { CameraVariable<real_t>& cameraVariable = cameraVariables[cameraNumber]; DiffDataCamera<real_t> diffCamera = cameraVariable.Evaluate(context); auto weights = visibilityToWeights(visibility[frameNumber][cameraNumber]); auto currentImagePoints = Eigen::Map<const Eigen::Matrix<real_t, 2, -1, Eigen::RowMajor>>( (const real_t*)imagePoints[frameNumber][cameraNumber].data(), 2, points[frameNumber].rows()).template cast<real_t>(); DiffDataMatrix<real_t, 2, -1> diffProjection = diffCamera.Project(diffObjectPoints); cost.Add(PointPointConstraintFunction<real_t, 2>::Evaluate(diffProjection, currentImagePoints, weights, real_t(1)), real_t(1)); } if (params.fixedScale) { DiffDataMatrix<real_t, 3, -1> diffPoints(3, 2, triangulatedPointsVars[frameNumber].EvaluateMatrix(context)); DiffDataMatrix<real_t, 3, -1> diffPt0(3, 1, GatherFunction<real_t>::template GatherColumns<3, 1, -1>(diffPoints, Eigen::VectorXi::Constant(1, 0))); DiffDataMatrix<real_t, 3, -1> diffPt1(3, 1, GatherFunction<real_t>::template GatherColumns<3, 1, -1>(diffPoints, Eigen::VectorXi::Constant(1, 1))); for (size_t cameraNumber = 0; cameraNumber < cameraCount; cameraNumber++) { CameraVariable<real_t>& cameraVariable = cameraVariables[cameraNumber]; DiffDataCamera<real_t> diffCamera = cameraVariable.Evaluate(context); Eigen::Vector2<real_t> targetPt0 = params.referencePoints[frameNumber][cameraNumber][0]; Eigen::Vector2<real_t> targetPt1 = params.referencePoints[frameNumber][cameraNumber][1]; DiffDataMatrix<real_t, 2, -1> projPt0 = diffCamera.Project(diffPt0); DiffDataMatrix<real_t, 2, -1> projPt1 = diffCamera.Project(diffPt1); Eigen::VectorX<real_t> weights = Eigen::VectorX<real_t>::Ones(1); cost.Add(PointPointConstraintFunction<real_t, 2>::Evaluate(projPt0, targetPt0, weights, real_t(1)), real_t(1)); cost.Add(PointPointConstraintFunction<real_t, 2>::Evaluate(projPt1, targetPt1, weights, real_t(1)), real_t(1)); } std::vector<std::vector<int>> lines = { { 0, 1 } }; Eigen::VectorX<real_t> targetLengths(1); targetLengths(0) = params.referenceDistance; cost.Add(LengthConstraintFunction<real_t, 3>::Evaluate(diffPoints, lines, targetLengths, real_t(1)), real_t(100)); } } return cost.CostToDiffData(); };
612 Объявляет — LMSolver<real_t> solver;
613 Объявляет — DiffData<real_t> initialResult = evaluationFunction(nullptr);
614 Объявляет — const real_t startEnergy = initialResult.Value().squaredNorm();
616 Если (!solver.Solve(evaluationFunction, static_cast<int>(params.iterations)))
618   Вызывает LOG_WARNING("Bundle adjustment error: Cannot solve bundle adjustment problem.")
619   Возвращает std::nullopt
621 Объявляет — DiffData<real_t> finalResult = evaluationFunction(nullptr);
622 Объявляет — const real_t finalEnergy = finalResult.Value().squaredNorm();
624 Если (finalEnergy > startEnergy)
626   Вызывает LOG_WARNING("Bundle adjustment error: Final energy larger than starting energy.")
627   Возвращает std::nullopt
630 Операция — std::cout << "Bundle adjustment start energy: " << startEnergy << std::endl
631 Операция — std::cout << "Bundle adjustment final energy: " << finalEnergy << std::endl
633 Цикл — for (size_t frameNumber = 0; frameNumber < pointsVariable.size(); ++frameNumber)
635   Объявляет — const VectorVariable<real_t>& variable = pointsVariable[frameNumber];
637   Объявляет — Eigen::MatrixX<real_t> pointsPerFrame = Eigen::Map<const Eigen::Matrix<real_t, -1, 3, Eigen::RowMajor>>( (const real_t*)variable.Value().data(), points[frameNumber].rows(), 3).template cast<real_t>();
642   Записывает в points[frameNumber] значение std::move(pointsPerFrame)
645 Цикл — for (size_t cameraNumber = 0; cameraNumber < cameraCount; cameraNumber++)
647   Объявляет — const Eigen::Matrix3<real_t> estCamRot = cameraVariables[cameraNumber].getRotation();
648   Объявляет — const Eigen::Vector3<real_t> estCamTrans = cameraVariables[cameraNumber].getTranslation();
649   Объявляет — const Eigen::Matrix4<real_t> newCameraTransform = makeTransformationMatrix(estCamRot, estCamTrans);
650   Записывает в cameraMatrix[cameraNumber] значение cameraVariables[cameraNumber].getIntrinsics()
651   Записывает в distCoeffs[cameraNumber] значение cameraVariables[cameraNumber].getDistortion()
652   Записывает в cameraTransform[cameraNumber] значение newCameraTransform
655 Возвращает fbCalculateReprojectionError(points, imagePoints, visibility, cameraMatrix, cameraTransform, distCoeffs)
```

<a id="sym-484903"></a>

## featureBundleAdjustment::__anon39ce749c0202

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustment.cpp, строка 551 · function

```
featureBundleAdjustment::__anon39ce749c0202(Context<real_t>* context)
```

Лямбда AST · строки 551–609

```
551 Захват лямбды — [&]
552 Объявляет — Cost<real_t> cost;
554 Цикл — for (size_t frameNumber = 0; frameNumber < frameCount; frameNumber++)
556   Объявляет — DiffDataMatrix<real_t, 3, -1> diffObjectPoints(3, static_cast<int>(points[frameNumber].rows()), pointsVariable[frameNumber].Evaluate(context));
558   Цикл — for (size_t cameraNumber = 0; cameraNumber < cameraCount; cameraNumber++)
560     Объявляет — CameraVariable<real_t>& cameraVariable = cameraVariables[cameraNumber];
561     Объявляет — DiffDataCamera<real_t> diffCamera = cameraVariable.Evaluate(context);
563     Объявляет — auto weights = visibilityToWeights(visibility[frameNumber][cameraNumber]);
564     Объявляет — auto currentImagePoints = Eigen::Map<const Eigen::Matrix<real_t, 2, -1, Eigen::RowMajor>>( (const real_t*)imagePoints[frameNumber][cameraNumber].data(), 2, points[frameNumber].rows()).template cast<real_t>();
569     Объявляет — DiffDataMatrix<real_t, 2, -1> diffProjection = diffCamera.Project(diffObjectPoints);
570     Вызывает cost.Add(PointPointConstraintFunction<real_t, 2>::Evaluate(diffProjection, currentImagePoints, weights, real_t(1)), real_t(1))
574   Если (params.fixedScale)
576     Объявляет — DiffDataMatrix<real_t, 3, -1> diffPoints(3, 2, triangulatedPointsVars[frameNumber].EvaluateMatrix(context));
578     Объявляет — DiffDataMatrix<real_t, 3, -1> diffPt0(3, 1, GatherFunction<real_t>::template GatherColumns<3, 1, -1>(diffPoints, Eigen::VectorXi::Constant(1, 0)));
579     Объявляет — DiffDataMatrix<real_t, 3, -1> diffPt1(3, 1, GatherFunction<real_t>::template GatherColumns<3, 1, -1>(diffPoints, Eigen::VectorXi::Constant(1, 1)));
581     Цикл — for (size_t cameraNumber = 0; cameraNumber < cameraCount; cameraNumber++)
583       Объявляет — CameraVariable<real_t>& cameraVariable = cameraVariables[cameraNumber];
584       Объявляет — DiffDataCamera<real_t> diffCamera = cameraVariable.Evaluate(context);
586       Объявляет — Eigen::Vector2<real_t> targetPt0 = params.referencePoints[frameNumber][cameraNumber][0];
587       Объявляет — Eigen::Vector2<real_t> targetPt1 = params.referencePoints[frameNumber][cameraNumber][1];
589       Объявляет — DiffDataMatrix<real_t, 2, -1> projPt0 = diffCamera.Project(diffPt0);
590       Объявляет — DiffDataMatrix<real_t, 2, -1> projPt1 = diffCamera.Project(diffPt1);
592       Объявляет — Eigen::VectorX<real_t> weights = Eigen::VectorX<real_t>::Ones(1);
593       Вызывает cost.Add(PointPointConstraintFunction<real_t, 2>::Evaluate(projPt0, targetPt0, weights, real_t(1)), real_t(1))
595       Вызывает cost.Add(PointPointConstraintFunction<real_t, 2>::Evaluate(projPt1, targetPt1, weights, real_t(1)), real_t(1))
599     Объявляет — std::vector<std::vector<int>> lines = { { 0, 1 } };
600     Объявляет — Eigen::VectorX<real_t> targetLengths(1);
601     Записывает в targetLengths(0) значение params.referenceDistance
603     Вызывает cost.Add(LengthConstraintFunction<real_t, 3>::Evaluate(diffPoints, lines, targetLengths, real_t(1)), real_t(100))
608 Возвращает cost.CostToDiffData()
```

<a id="sym-484904"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustmentPerformer.cpp, строка 10 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::calib)
```

Границы Ctags · строки 10–20

```
14 Объявляет — size_t count = 0;
15 Цикл — for (size_t i = 0; i < object->getPlaneCount(); i++)
17   Обновляет count операцией += с object->getObjectPlane(i)->getLocalPoints().rows()
19 Возвращает count
```

<a id="sym-484905"></a>

## objectPointsCount

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustmentPerformer.cpp, строка 22 · function

```
size_t objectPointsCount(ObjectPlane * plane)
```

AST · строки 22–22

```
22 Возвращает plane->getLocalPoints().rows()
```

<a id="sym-484906"></a>

## calculateObjectPlaneTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustmentPerformer.cpp, строка 24 · function

```
Eigen::Matrix4<real_t> calculateObjectPlaneTransform(ObjectPlane * plane,const std::vector<Camera * > & cameras,size_t frameNum)
```

AST · строки 24–39

```
26 Цикл — for (size_t k = 0; k < cameras.size(); k++)
28   Объявляет — int isVisibleCurrFrame = cameras[k]->isPlaneVisibleOnFrame(*plane, frameNum);
29   Объявляет — int isVisibleFirstFrame = cameras[k]->isPlaneVisibleOnFrame(*plane, 0);
30   Если ((isVisibleCurrFrame != -1) && (isVisibleFirstFrame != -1))
32     Объявляет — Eigen::Matrix4<real_t> objectTransform = estimatePatternTransform(cameras[k], plane, 0, frameNum);
33     Вызывает inverseGeometricTransform(objectTransform)
35     Возвращает objectTransform
38 Возвращает Eigen::Matrix4<real_t>::Identity()
```

<a id="sym-484907"></a>

## objectPlanePointsFromCameraFrame

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustmentPerformer.cpp, строка 41 · function

```
std::pair<bool,Eigen::MatrixX<real_t>> objectPlanePointsFromCameraFrame(Camera * camera,ObjectPlane * plane,int frameNum)
```

AST · строки 41–60

```
43 Объявляет — int isVisible = camera->isPlaneVisibleOnFrame(*plane, frameNum);
44 Объявляет — Eigen::MatrixX<real_t> planePoints;
45 Объявляет — bool visibility;
47 Если (isVisible != -1)
49   Записывает в planePoints значение camera->getProjectionData()[isVisible]->getProjectionPoints()
50   Записывает в visibility значение true
52 Иначе
54   Объявляет — size_t planePointsCount = objectPointsCount(plane);
55   Записывает в planePoints значение Eigen::MatrixX<real_t>::Zero(planePointsCount, 2)
56   Записывает в visibility значение false
59 Возвращает std::pair<bool, Eigen::MatrixX<real_t>>(visibility, planePoints)
```

<a id="sym-484908"></a>

## encodeObject

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustmentPerformer.cpp, строка 62 · function

```
void encodeObject(const std::vector<Camera * > & cameras,Object * object,size_t frameCount,Eigen::MatrixX<real_t> & p3d,std::vector<Eigen::Matrix4<real_t>> & objectTransforms)
```

AST · строки 62–81

```
64 Цикл — for (size_t planeNum = 0; planeNum < object->getPlaneCount(); planeNum++)
66   Объявляет — ObjectPlane* currPlane = object->getObjectPlane(planeNum);
67   Цикл — for (size_t frameNum = 0; frameNum < frameCount; frameNum++)
69     Если ((frameNum == 0) && (planeNum == 0))
71       Вызывает objectTransforms.push_back(Eigen::Matrix4<real_t>::Identity())
72       Записывает в p3d значение currPlane->getGlobalPoints()
74     Иначе
76       Объявляет — Eigen::Matrix4<real_t> transform = calculateObjectPlaneTransform(currPlane, cameras, frameNum);
77       Вызывает objectTransforms.push_back(transform)
```

<a id="sym-484909"></a>

## decodeObject

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustmentPerformer.cpp, строка 83 · function

```
void decodeObject(Object * object,size_t frameCount,const Eigen::MatrixX<real_t> &,const std::vector<Eigen::Matrix4<real_t>> & transforms)
```

AST · строки 83–96

```
86 Объявляет — const size_t planeCount = object->getPlaneCount();
88 Цикл — for (size_t planeNum = 0; planeNum < planeCount; planeNum++)
90   Вызывает object->getObjectPlane(planeNum)->setNumberOfFrames(frameCount)
91   Цикл — for (size_t frameNum = 0; frameNum < frameCount; frameNum++)
93     Вызывает object->getObjectPlane(planeNum)->setTransform(transforms[frameCount * planeNum + frameNum], frameNum)
```

<a id="sym-484910"></a>

## encodeCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustmentPerformer.cpp, строка 98 · function

```
void encodeCamera(Camera * camera,Object * object,size_t frameCount,Eigen::Matrix3<real_t> & K,Eigen::VectorX<real_t> & D,Eigen::Matrix4<real_t> & T,std::vector<Eigen::MatrixX<real_t>> & p2d,std::vector<bool> & vis)
```

AST · строки 98–122

```
107 Записывает в K значение camera->getCameraModel()->getIntrinsicMatrix()
108 Записывает в D значение camera->getCameraModel()->getDistortionParams()
109 Записывает в T значение camera->getWorldPosition()
111 Вызывает inverseGeometricTransform(T)
113 Цикл — for (size_t planeNum = 0; planeNum < object->getPlaneCount(); planeNum++)
115   Цикл — for (size_t frameNum = 0; frameNum < frameCount; frameNum++)
117     Объявляет — auto points = objectPlanePointsFromCameraFrame(camera, object->getObjectPlane(planeNum), static_cast<int>(frameNum));
118     Вызывает vis.push_back(points.first)
119     Вызывает p2d.push_back(points.second)
```

<a id="sym-484911"></a>

## encodeCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustmentPerformer.cpp, строка 124 · function

```
void encodeCameras(const std::vector<Camera * > & cameras,size_t frameNum,Object * object,std::vector<Eigen::Matrix3<real_t>> & Ks,std::vector<Eigen::VectorX<real_t>> & Ds,std::vector<Eigen::Matrix4<real_t>> & Ts,std::vector<std::vector<Eigen::MatrixX<real_t>>> & p2d,std::vector<std::vector<bool>> & vis)
```

AST · строки 124–148

```
133 Цикл — for (size_t i = 0; i < cameras.size(); i++)
135   Объявляет — Eigen::Matrix3<real_t> K;
136   Объявляет — Eigen::Matrix4<real_t> T;
137   Объявляет — std::vector<Eigen::MatrixX<real_t>> cp2d;
138   Объявляет — std::vector<bool> cVis;
139   Объявляет — Eigen::VectorX<real_t> D;
140   Вызывает encodeCamera(cameras[i], object, frameNum, K, D, T, cp2d, cVis)
142   Вызывает Ks.push_back(K)
143   Вызывает Ds.push_back(D)
144   Вызывает Ts.push_back(T)
145   Вызывает p2d.push_back(cp2d)
146   Вызывает vis.push_back(cVis)
```

<a id="sym-484912"></a>

## decodeCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustmentPerformer.cpp, строка 150 · function

```
void decodeCamera(Camera * camera,const Eigen::Matrix3<real_t> & K,const Eigen::VectorX<real_t> & D,const Eigen::Matrix4<real_t> & T)
```

AST · строки 150–159

```
152 Объявляет — CameraModel* model = camera->getCameraModel();
153 Объявляет — Eigen::Matrix4<real_t> camT = T;
155 Вызывает inverseGeometricTransform(camT)
156 Вызывает camera->setWorldPosition(camT)
157 Вызывает model->setIntrinsicMatrix(K)
158 Вызывает model->setDistortionParams(D)
```

<a id="sym-484913"></a>

## decodeCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustmentPerformer.cpp, строка 161 · function

```
void decodeCameras(std::vector<Camera * > & cameras,const std::vector<Eigen::Matrix3<real_t>> & Ks,const std::vector<Eigen::VectorX<real_t>> & Ds,const std::vector<Eigen::Matrix4<real_t>> & Ts)
```

AST · строки 161–171

```
164 Цикл — for (size_t i = 0; i < cameras.size(); i++)
166   Вызывает decodeCamera(cameras[i], Ks[i], Ds[i], Ts[i])
```

<a id="sym-484914"></a>

## BundleAdjustmentPerformer::bundleAdjustScene

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/BundleAdjustmentPerformer.cpp, строка 173 · function

```
std::optional<real_t> BundleAdjustmentPerformer::bundleAdjustScene(Object * object,std::vector<Camera * > & cameras,BAParams & params)
```

AST · строки 173–198

```
175 Объявляет — std::vector<Eigen::Matrix3<real_t>> Ks;
176 Объявляет — std::vector<Eigen::Matrix4<real_t>> Ts;
177 Объявляет — std::vector<Eigen::VectorX<real_t>> Ds;
178 Объявляет — std::vector<std::vector<Eigen::MatrixX<real_t>>> p2d;
179 Объявляет — size_t frameNum = params.frameNum;
181 Объявляет — std::vector<std::vector<bool>> vis;
182 Объявляет — std::vector<Eigen::Matrix4<real_t>> objectTransforms;
183 Объявляет — Eigen::MatrixX<real_t> p3d;
185 Вызывает encodeObject(cameras, object, frameNum, p3d, objectTransforms)
186 Вызывает encodeCameras(cameras, frameNum, object, Ks, Ds, Ts, p2d, vis)
188 Объявляет — std::optional<real_t> maybeMse = bundleAdjustment(p3d, objectTransforms, p2d, vis, Ks, Ts, Ds, params);
189 Если (!maybeMse.has_value())
191   Вызывает LOG_WARNING("Bundle adjustment optimization failed.")
192   Возвращает std::nullopt
194 Вызывает decodeObject(object, frameNum, p3d, objectTransforms)
195 Вызывает decodeCameras(cameras, Ks, Ds, Ts)
197 Возвращает maybeMse
```

<a id="sym-484915"></a>

## CalibContextImpl::CalibContextImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 28 · function

```
CalibContextImpl::CalibContextImpl()
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-484916"></a>

## CalibContextImpl::CalibContextImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 31 · prototype

```
CalibContextImpl::CalibContextImpl(const CalibContextImpl &)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-484917"></a>

## CalibContextImpl::CalibContextImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 32 · prototype

```
CalibContextImpl::CalibContextImpl(CalibContextImpl &&)
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-484918"></a>

## CalibContextImpl::~CalibContextImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 34 · prototype

```
CalibContextImpl::~CalibContextImpl()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-484919"></a>

## CalibContextImpl::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 36 · prototype

```
CalibContextImpl & CalibContextImpl::operator =(const CalibContextImpl &)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-484920"></a>

## CalibContextImpl::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 37 · prototype

```
CalibContextImpl & CalibContextImpl::operator =(CalibContextImpl &&)
```

Явное объявление · строки 37–37

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-484921"></a>

## CalibContextImpl::getCameraModels

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 39 · function

```
std::vector<CameraModel * > CalibContextImpl::getCameraModels() const
```

AST · строки 39–42

```
41 Возвращает models
```

<a id="sym-484922"></a>

## CalibContextImpl::getCameras

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 44 · function

```
std::vector<Camera * > CalibContextImpl::getCameras() const
```

AST · строки 44–47

```
46 Возвращает cameras
```

<a id="sym-484923"></a>

## CalibContextImpl::getImages

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 49 · function

```
std::vector<Image * > CalibContextImpl::getImages() const
```

AST · строки 49–52

```
51 Возвращает images
```

<a id="sym-484924"></a>

## CalibContextImpl::getObject

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 54 · function

```
Object * CalibContextImpl::getObject() const
```

AST · строки 54–57

```
56 Возвращает object
```

<a id="sym-484925"></a>

## CalibContextImpl::setBundleAdjustOptimParams

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 59 · function

```
void CalibContextImpl::setBundleAdjustOptimParams(const BAParams & curParams)
```

Выполняет присваивание this->params из curParams. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в this->params значение curParams
```

<a id="sym-484926"></a>

## CalibContextImpl::getMse

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 64 · function

```
real_t CalibContextImpl::getMse() const
```

AST · строки 64–67

```
66 Возвращает this->mse
```

<a id="sym-484927"></a>

## CalibContextImpl::setPatternDetectorType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 69 · function

```
void CalibContextImpl::setPatternDetectorType(PatternDetect type)
```

Выполняет присваивание this->patternDetectType из type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–72

```
71 Записывает в this->patternDetectType значение type
```

<a id="sym-484928"></a>

## CalibContextImpl::setCalibrationType

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 74 · function

```
void CalibContextImpl::setCalibrationType(SceneCalibrationType type)
```

Выполняет присваивание this->calibType из type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в this->calibType значение type
```

<a id="sym-484929"></a>

## CalibContextImpl::prepareObjectPlanes

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 79 · function

```
void CalibContextImpl::prepareObjectPlanes(ObjectPlane * ref,std::vector<ObjectPlane * > & neighbor,std::vector<ObjectPlane * > & parallel)
```

AST · строки 79–95

```
81 Цикл — for (size_t i = 0; i < object->getPlaneCount(); i++)
83   Если ((object->getObjectPlane(i) != ref) && object->getObjectPlane(i)->hasProjections())
85     Если (CoordinateSystemAligner::neighborhoodCheck(ref, object->getObjectPlane(i), cameras))
87       Вызывает neighbor.push_back(object->getObjectPlane(i))
89     Иначе
91       Вызывает parallel.push_back(object->getObjectPlane(i))
```

<a id="sym-484930"></a>

## CalibContextImpl::detectCalibrationObject

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 97 · function

```
bool CalibContextImpl::detectCalibrationObject()
```

AST · строки 97–107

```
99 Объявляет — ObjectDetector* detector = ObjectDetector::create(images, object, patternDetectType);
100 Объявляет — std::optional<std::vector<ObjectPlaneProjection*>> maybeProjections = detector->tryDetect();
101 Если (!maybeProjections.has_value())
103   Возвращает false
105 Записывает в projections значение maybeProjections.value()
106 Возвращает true
```

<a id="sym-484931"></a>

## CalibContextImpl::collectProjections

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 109 · function

```
void CalibContextImpl::collectProjections() const
```

AST · строки 109–116

```
111 Объявляет — const size_t num_of_models = models.size();
112 Цикл — for (size_t i = 0; i < num_of_models; i++)
114   Вызывает models[i]->setProjectionData(projections)
```

<a id="sym-484932"></a>

## CalibContextImpl::calibrateIntrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 118 · function

```
bool CalibContextImpl::calibrateIntrinsics() const
```

AST · строки 118–129

```
120 Перебор — for (auto model : models)
122   Объявляет — std::optional<real_t> intrMse = model->calibrateIntrinsics();
123   Если (!intrMse.has_value())
125     Возвращает false
128 Возвращает true
```

<a id="sym-484933"></a>

## CalibContextImpl::calibrateExtrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 131 · function

```
bool CalibContextImpl::calibrateExtrinsics() const
```

AST · строки 131–150

```
133 Перебор — for (auto camera : cameras)
135   Если (!camera->calibrateExtrinsics())
137     Операция — std::cout << "Estimation of external camera parameters failed." << std::endl
138     Возвращает false
140   Объявляет — ObjectPlane* refplane = object->getObjectPlane(0);
141   Объявляет — int projId = camera->isPlaneVisibleOnFrame(*refplane, 0);
142   Если (projId == -1)
144     Операция — std::cout << "Referent object plane not visible in first frame." << std::endl
145     Возвращает false
147   Вызывает camera->setWorldPosition(camera->getProjectionData()[projId]->getTransform().inverse())
149 Возвращает true
```

<a id="sym-484934"></a>

## CalibContextImpl::alignScene

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 152 · function

```
void CalibContextImpl::alignScene()
```

AST · строки 152–170

```
154 Объявляет — std::vector<ObjectPlane*> neighbor, parallel;
155 Объявляет — ObjectPlane* ref = cameras[0]->getProjectionData()[0]->getObjectPlane();
156 Вызывает this->prepareObjectPlanes(ref, neighbor, parallel)
157 Вызывает CoordinateSystemAligner::transformCamerasGlobal(ref, cameras)
158 Объявляет — ObjectPlane* to_be_aligned;
160 Цикл — for (size_t i = 0; i < neighbor.size(); i++)
162   Записывает в to_be_aligned значение neighbor[i]
163   Вызывает CoordinateSystemAligner::alignCoordinateSystems(ref, to_be_aligned, cameras)
165 Цикл — for (size_t j = 0; j < parallel.size(); j++)
167   Записывает в to_be_aligned значение parallel[j]
168   Вызывает CoordinateSystemAligner::alignCoordinateSystems(ref, to_be_aligned, cameras)
```

<a id="sym-484935"></a>

## CalibContextImpl::bundleAdjustment

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 172 · function

```
std::optional<real_t> CalibContextImpl::bundleAdjustment()
```

AST · строки 172–176

```
174 Объявляет — std::optional<real_t> maybeMse = BundleAdjustmentPerformer::bundleAdjustScene(object, cameras, params);
175 Возвращает maybeMse
```

<a id="sym-484936"></a>

## CalibContextImpl::createObject

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 178 · function

```
void CalibContextImpl::createObject()
```

AST · строки 178–186

```
180 Объявляет — Object* maybeObject = Object::create();
181 Записывает в object значение maybeObject
182 Цикл — for (size_t i = 0; i < planes.size(); i++)
184   Вызывает object->addObjectPlane(planes[i])
```

<a id="sym-484937"></a>

## CalibContextImpl::calibrateScene

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 188 · function

```
bool CalibContextImpl::calibrateScene()
```

AST · строки 188–228

```
190 Вызывает this->createObject()
192 Если (calibType != SceneCalibrationType::FIXED_PROJECTIONS)
194   Объявляет — bool detectObject = this->detectCalibrationObject();
195   Если (!detectObject)
197     Операция — std::cout << "Object detection failed" << std::endl
198     Возвращает false
200   Вызывает this->collectProjections()
203 Если (calibType != SceneCalibrationType::FIXED_INTRINSICS)
205   Объявляет — bool calibIntr = this->calibrateIntrinsics();
206   Если (!calibIntr)
208     Операция — std::cout << "Internal camera calibration failed." << std::endl
209     Возвращает false
213 Объявляет — bool calibExtr = this->calibrateExtrinsics();
214 Если (!calibExtr)
216   Возвращает false
219 Вызывает this->alignScene()
220 Объявляет — std::optional<real_t> bundleAdjustErr = this->bundleAdjustment();
221 Если (!bundleAdjustErr.has_value())
223   Операция — std::cout << "Bundle adjustment failed." << std::endl
224   Возвращает false
226 Записывает в mse значение bundleAdjustErr.value()
227 Возвращает true
```

<a id="sym-484938"></a>

## CalibContextImpl::addImage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 230 · function

```
void CalibContextImpl::addImage(Image * image)
```

Передаёт управление images.push_back с аргументами image. Сам вызов записан как отдельная инструкция.

AST · строки 230–233

```
232 Вызывает images.push_back(image)
```

<a id="sym-484939"></a>

## CalibContextImpl::addCameraModel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 235 · function

```
void CalibContextImpl::addCameraModel(CameraModel * model)
```

Передаёт управление models.push_back с аргументами model. Сам вызов записан как отдельная инструкция.

AST · строки 235–238

```
237 Вызывает models.push_back(model)
```

<a id="sym-484940"></a>

## CalibContextImpl::addCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 240 · function

```
void CalibContextImpl::addCamera(Camera * camera)
```

Передаёт управление cameras.push_back с аргументами camera. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает cameras.push_back(camera)
```

<a id="sym-484941"></a>

## CalibContextImpl::addObjectPlane

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 245 · function

```
void CalibContextImpl::addObjectPlane(ObjectPlane * plane)
```

Передаёт управление object->addObjectPlane с аргументами plane. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает object->addObjectPlane(plane)
```

<a id="sym-484942"></a>

## CalibContextImpl::setObject

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 250 · function

```
void CalibContextImpl::setObject(Object * curObject)
```

Выполняет присваивание this->object из curObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 250–253

```
252 Записывает в this->object значение curObject
```

<a id="sym-484943"></a>

## CalibContextImpl::addImage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 255 · function

```
std::optional<Image * > CalibContextImpl::addImage(const char * path,const char * modelTag,const char * camTag,int frameId,ImageLoadType loadType=ImageLoadType::LOAD_RAW)
```

AST · строки 255–278

```
258 Объявляет — Image* image = nullptr;
259 Если (loadType == ImageLoadType::LOAD_RAW)
261   Объявляет — std::optional<Image*> maybeImage = Image::loadRaw(path, modelTag, camTag, frameId);
262   Записывает в image значение maybeImage.value()
264 Иначе
264   Если (loadType == ImageLoadType::LOAD_PROXY)
266     Объявляет — std::optional<Image*> maybeImage = Image::loadProxy(path, modelTag, camTag, frameId);
267     Записывает в image значение maybeImage.value()
269   Иначе
271     Вызывает LOG_WARNING("Unsupported load type")
272     Возвращает std::nullopt
275 Вызывает images.push_back(image)
277 Возвращает image
```

<a id="sym-484944"></a>

## CalibContextImpl::addCameraModel

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 280 · function

```
std::optional<CameraModel * > CalibContextImpl::addCameraModel(const char * camModelTag,size_t imgW,size_t imgH,const std::vector<ObjectPlaneProjection * > & curProjections,const Eigen::Matrix3<real_t> & initK)
```

AST · строки 280–292

```
286 Объявляет — std::optional<CameraModel*> maybeModel = CameraModel::create(camModelTag, imgW, imgH, curProjections, initK);
287 Если (maybeModel.has_value())
289   Вызывает models.push_back(maybeModel.value())
291 Возвращает maybeModel
```

<a id="sym-484945"></a>

## CalibContextImpl::addCamera

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 294 · function

```
std::optional<Camera * > CalibContextImpl::addCamera(const char * camTag,size_t modelIndex,const Eigen::Matrix4<real_t> &)
```

AST · строки 294–302

```
296 Объявляет — std::optional<Camera*> maybeCamera = Camera::create(camTag, models[modelIndex]);
297 Если (maybeCamera.has_value())
299   Вызывает cameras.push_back(maybeCamera.value())
301 Возвращает maybeCamera
```

<a id="sym-484946"></a>

## CalibContextImpl::addObjectPlane

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 304 · function

```
std::optional<ObjectPlane * > CalibContextImpl::addObjectPlane(size_t pWidth,size_t pHeight,real_t squareSize)
```

AST · строки 304–313

```
306 Объявляет — std::optional<ObjectPlane*> maybePlane = ObjectPlane::create(pWidth, pHeight, squareSize);
307 Если (maybePlane.has_value())
309   Вызывает planes.push_back(maybePlane.value())
312 Возвращает maybePlane
```

<a id="sym-484947"></a>

## CalibContextImpl::setMetricUnit

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 315 · function

```
void CalibContextImpl::setMetricUnit(const char * curMetricUnit)
```

Выполняет присваивание this->metricUnit из curMetricUnit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 315–318

```
317 Записывает в this->metricUnit значение curMetricUnit
```

<a id="sym-484948"></a>

## CalibContextImpl::getMetricUnit

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 320 · function

```
const char * CalibContextImpl::getMetricUnit() const
```

AST · строки 320–324

```
322 Объявляет — const char* curMetricUnit = this->metricUnit;
323 Возвращает curMetricUnit
```

<a id="sym-484949"></a>

## CalibContext::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 328 · function

```
std::optional<CalibContext * > CalibContext::create()
```

AST · строки 328–331

```
330 Возвращает new CalibContextImpl()
```

<a id="sym-484950"></a>

## CalibContext::destructor::operator ()

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CalibContext.cpp, строка 333 · function

```
void CalibContext::destructor::operator ()(CalibContext * scene)
```

Границы Ctags · строки 333–336

```
335 Операция — delete scene
```

<a id="sym-484951"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 19 · prototype

```
CARBON_DISABLE_EIGEN_WARNINGS CARBON_RENABLE_WARNINGS CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::calib)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-484952"></a>

## getNitroPoint2D

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 26 · prototype

```
cv::Point2f getNitroPoint2D(int l,const Eigen::MatrixX<real_t> & m)
```

[Разбор связанной реализации](symbols-0485.md#sym-484974)

<a id="sym-484953"></a>

## getNitroPoint3D

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 27 · prototype

```
cv::Point3f getNitroPoint3D(int l,const Eigen::MatrixX<real_t> & m)
```

[Разбор связанной реализации](symbols-0485.md#sym-484975)

<a id="sym-484954"></a>

## maskDetectedPattern

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 28 · prototype

```
void maskDetectedPattern(cv::Mat & inputOutput,const std::vector<cv::Point2f> & corner_points)
```

[Разбор связанной реализации](symbols-0485.md#sym-484973)

<a id="sym-484955"></a>

## nitroToCvPoints2

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 29 · prototype

```
std::vector<cv::Point2f> nitroToCvPoints2(const Eigen::MatrixX<real_t> & m)
```

[Разбор связанной реализации](symbols-0485.md#sym-484977)

<a id="sym-484956"></a>

## nitroToCvPoints3

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 30 · prototype

```
std::vector<cv::Point3f> nitroToCvPoints3(const Eigen::MatrixX<real_t> & m)
```

[Разбор связанной реализации](symbols-0485.md#sym-484976)

<a id="sym-484957"></a>

## checkFrameReliability

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 33 · function

```
ImageReliability checkFrameReliability(const Eigen::MatrixX<real_t> & image,int patternWidth,int patternHeight,double sharpnessThreshold)
```

AST · строки 33–52

```
35 Объявляет — cv::Mat cv_image;
36 Вызывает cv::eigen2cv(image, cv_image)
37 Вызывает cv::normalize(cv_image, cv_image, 255, 0, cv::NORM_MINMAX, CV_8U)
39 Объявляет — std::vector<cv::Point2f> points;
41 Если (cv::findChessboardCorners(cv_image, cv::Size(patternWidth, patternHeight), points, cv::CALIB_CB_ADAPTIVE_THRESH))
43   Объявляет — cv::Scalar sharpness = cv::estimateChessboardSharpness(cv_image, cv::Size((int)patternWidth, (int)patternHeight), points);
44   Если (sharpness[0] <= sharpnessThreshold)
46     Возвращает ImageReliability::IMAGE_RELIABLE
48   Возвращает ImageReliability::BLURRY_GRID
51 Возвращает ImageReliability::NO_GRID_DETECTED
```

<a id="sym-484958"></a>

## loadImage

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 54 · function

```
std::optional<Eigen::MatrixX<real_t>> loadImage(const char * path)
```

AST · строки 54–73

```
56 Объявляет — cv::Mat image;
58 Вызывает CV_CALL_CATCH(image = cv::imread(path, cv::IMREAD_GRAYSCALE), std::runtime_error("Loading image at " + std::string(path) + " failed."))
60 Если (image.empty())
62   Операция — std::cout << "Loading image at " + std::string(path) + " failed." << std::endl
63   Возвращает std::nullopt
66 Вызывает CARBON_ASSERT(image.channels() == 1, "Input must have 1 channel.")
68 Вызывает image.convertTo(image, CV_REAL)
69 Объявляет — Eigen::MatrixX<real_t> out;
70 Вызывает cv::cv2eigen(image, out)
72 Возвращает out
```

<a id="sym-484959"></a>

## detectPattern

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 75 · function

```
std::optional<Eigen::MatrixX<real_t>> detectPattern(const Eigen::MatrixX<real_t> & image,std::size_t p_w,std::size_t p_h,real_t,PatternDetect type)
```

AST · строки 75–130

```
77 Вызывает CARBON_ASSERT(image.size() != 0, "Input image container is empty.")
79 Объявляет — int pref_size = 1500;
80 Объявляет — float scale = 1;
81 Объявляет — cv::Mat cv_image;
82 Вызывает cv::eigen2cv(image, cv_image)
83 Вызывает cv::normalize(cv_image, cv_image, 0, 255, cv::NORM_MINMAX, CV_8U)
85 Объявляет — cv::Mat cv_image_r_s;
86 Объявляет — std::vector<cv::Point2f> points_cv;
88 Объявляет — int d_value = std::min(cv_image.cols, cv_image.rows);
89 Если (d_value > pref_size)
91   Записывает в scale значение (float)pref_size / (float)d_value
92   Вызывает CV_CALL_CATCH(cv::resize(cv_image, cv_image_r_s, cv::Size((int)((float)cv_image.cols * scale), (int)((float)cv_image.rows * scale)), cv::INTER_CUBIC), std::runtime_error("Input image resize failed."))
97 Иначе
99   Записывает в cv_image_r_s значение cv_image
101 Объявляет — int detect_alg;
102 Если (type == DETECT_FAST)
104   Записывает в detect_alg значение cv::CALIB_CB_FAST_CHECK
106 Иначе
108   Записывает в detect_alg значение cv::CALIB_CB_ADAPTIVE_THRESH
110 Объявляет — bool board_found;
111 Вызывает CV_CALL_CATCH(board_found = cv::findChessboardCorners(cv_image_r_s, cv::Size((int)p_w, (int)p_h), points_cv, detect_alg), std::runtime_error("Pattern detection failed."))
113 Если (!board_found)
115   Вызывает LOG_INFO("Board not found")
116   Возвращает std::nullopt
119 Цикл — for (size_t i = 0; i < points_cv.size(); i++) //-V621 //-V654
121   Обновляет points_cv[i].x операцией /= с scale
122   Обновляет points_cv[i].y операцией /= с scale
125 Вызывает CV_CALL_CATCH(cv::cornerSubPix(cv_image, points_cv, cv::Size(5, 5), cv::Size(-1, -1), cv::TermCriteria(cv::TermCriteria::EPS + cv::TermCriteria::MAX_ITER, 10000, 10e-6)), std::runtime_error("Subpixel corner refinement failed."))
128 Объявляет — Eigen::MatrixX<real_t> output = convertPointVectorX2Matrix(points_cv);
129 Возвращает output
```

<a id="sym-484960"></a>

## detectMultiplePatterns

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 132 · function

```
std::vector<Eigen::MatrixX<real_t>> detectMultiplePatterns(const Eigen::MatrixX<real_t> & image,const std::vector<std::size_t> & p_w,const std::vector<std::size_t> & p_h,const std::vector<real_t> & sq_size,PatternDetect type)
```

AST · строки 132–169

```
138 Объявляет — std::vector<Eigen::MatrixX<real_t>> detected_internal;
139 Объявляет — const std::size_t pattern_count = sq_size.size();
140 Объявляет — Eigen::MatrixX<real_t> image_tmp = image;
142 Цикл — for (size_t i = 0; i < pattern_count; i++)
144   Объявляет — std::optional<Eigen::MatrixX<real_t>> maybe_detected = detectPattern(image_tmp, p_w[i], p_h[i], sq_size[i], type);
150   Если (!maybe_detected.has_value())
152     Переходит к следующей итерации — continue;
154   Иначе
156     Объявляет — std::vector<cv::Point2f> mask_points(4);
157     Записывает в mask_points[0] значение getNitroPoint2D(0, maybe_detected.value())
158     Записывает в mask_points[1] значение getNitroPoint2D((int)p_w[i] - 1, maybe_detected.value())
159     Записывает в mask_points[2] значение getNitroPoint2D((int)p_w[i] * (int)p_h[i] - 1, maybe_detected.value())
160     Записывает в mask_points[3] значение getNitroPoint2D((int)p_w[i] * (int)p_h[i] - (int)p_w[i], maybe_detected.value())
161     Объявляет — cv::Mat image_cv;
162     Вызывает cv::eigen2cv(image, image_cv)
163     Вызывает maskDetectedPattern(image_cv, mask_points)
164     Вызывает detected_internal.push_back(maybe_detected.value())
165     Вызывает cv::cv2eigen(image_cv, image_tmp)
168 Возвращает detected_internal
```

<a id="sym-484961"></a>

## calibrateIntrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 171 · function

```
std::optional<real_t> calibrateIntrinsics(const std::vector<Eigen::MatrixX<real_t>> & points2d,const std::vector<Eigen::MatrixX<real_t>> & points3d,Eigen::Matrix3<real_t> & intrinsics,Eigen::VectorX<real_t> & distortion,std::size_t im_w,std::size_t im_h,IntrinsicEstimation type)
```

AST · строки 171–252

```
179 Объявляет — real_t mse;
180 Вызывает CARBON_ASSERT(points2d.size() == points3d.size(), "Given correspondent points are not of the same size.")
182 Объявляет — cv::Mat K;
183 Объявляет — cv::Mat D;
184 Объявляет — cv::Mat r, t, E, F;
185 Объявляет — cv::TermCriteria criteria;
186 Объявляет — std::vector<cv::Mat> r1vec, t1vec;
187 Объявляет — int USE_INTRINSIC_GUESS = 0;
189 Если ((intrinsics(2, 2) != 1) || (intrinsics(2, 1) != 0) || (intrinsics(2, 0) != 0))
191   Записывает в K значение cv::Mat::eye(3, 3, CV_32F)
193 Иначе
195   Вызывает cv::eigen2cv(intrinsics, K)
196   Записывает в USE_INTRINSIC_GUESS значение cv::CALIB_USE_INTRINSIC_GUESS
199 Если ((distortion.rows() != 5) || (distortion.cols() != 1))
201   Записывает в D значение cv::Mat::zeros(5, 1, CV_32F)
203 Иначе
205   Вызывает cv::eigen2cv(distortion, D)
207 Если (K.at<float>(2, 0) == 0)
209   Записывает в USE_INTRINSIC_GUESS значение 0
212 Объявляет — std::vector<std::vector<cv::Point2f>> image_points;
213 Объявляет — std::vector<std::vector<cv::Point3f>> object_points;
215 Цикл — for (size_t i = 0; i < points2d.size(); i++)
217   Вызывает image_points.push_back(nitroToCvPoints2(points2d[i]))
218   Вызывает object_points.push_back(nitroToCvPoints3(points3d[i]))
220 Объявляет — int flags = USE_INTRINSIC_GUESS + cv::CALIB_FIX_ASPECT_RATIO + cv::CALIB_FIX_K4 + cv::CALIB_FIX_K5 + cv::CALIB_FIX_K6 + cv::CALIB_FIX_TAUX_TAUY + cv::CALIB_FIX_S1_S2_S3_S4;
224 Выбор ветви — switch (type)
226   Ветка K_MATRIX
227     Обновляет flags операцией += с cv::CALIB_FIX_K1 + cv::CALIB_FIX_K2 + cv::CALIB_ZERO_TANGENT_DIST + cv::CALIB_FIX_K3
229     Выходит из ближайшего цикла или switch — break;
231   Ветка D_PARAMETERS
232     Обновляет flags операцией += с cv::CALIB_FIX_INTRINSIC + cv::CALIB_ZERO_TANGENT_DIST + cv::CALIB_FIX_K3
234     Выходит из ближайшего цикла или switch — break;
236   Ветка D_PARAMETERS_FULL
237     Обновляет flags операцией += с cv::CALIB_FIX_INTRINSIC
238     Выходит из ближайшего цикла или switch — break;
240   Ветка K_AND_D
241     Обновляет flags операцией += с cv::CALIB_ZERO_TANGENT_DIST + cv::CALIB_FIX_K3
243     Выходит из ближайшего цикла или switch — break;
246 Вызывает CV_CALL_CATCH(mse = cv::calibrateCamera(object_points, image_points, cv::Size((int)im_w, (int)im_h), K, D, r1vec, t1vec, flags), std::runtime_error("Internal camera calibration failed."))
249 Вызывает cv::cv2eigen(K, intrinsics)
250 Вызывает cv::cv2eigen(D, distortion)
251 Возвращает mse
```

<a id="sym-484962"></a>

## calibrateIntrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 254 · function

```
std::optional<real_t> calibrateIntrinsics(const std::vector<Eigen::MatrixX<real_t>> & points2d,const std::vector<Eigen::MatrixX<real_t>> & points3d,Eigen::Matrix3<real_t> & intrinsics,Eigen::VectorX<real_t> & distortion,std::size_t im_w,std::size_t im_h)
```

AST · строки 254–269

```
261 Объявляет — IntrinsicEstimation type = K_AND_D;
262 Объявляет — real_t mse;
264 Вызывает CARBON_ASSERT(points2d.size() == points3d.size(), "Given correspondent points are not of the same size.")
266 Объявляет — std::optional<real_t> maybeMse = calibrateIntrinsics(points2d, points3d, intrinsics, distortion, im_w, im_h, type);
267 Записывает в mse значение maybeMse.value()
268 Возвращает mse
```

<a id="sym-484963"></a>

## calibrateIntrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 271 · function

```
std::optional<real_t> calibrateIntrinsics(const std::vector<Eigen::MatrixX<real_t>> & points2d,const Eigen::MatrixX<real_t> & points3d,Eigen::Matrix3<real_t> & intrinsics,Eigen::VectorX<real_t> & distortion,std::size_t im_w,std::size_t im_h)
```

AST · строки 271–288

```
274 Объявляет — const std::size_t points_count = points2d.size();
275 Объявляет — std::vector<Eigen::MatrixX<real_t>> points3d_l;
276 Цикл — for (size_t i = 0; i < points_count; i++)
278   Вызывает points3d_l.push_back(points3d)
280 Объявляет — std::optional<real_t> mse = calibrateIntrinsics(points2d, points3d_l, intrinsics, distortion, im_w, im_h);
287 Возвращает mse
```

<a id="sym-484964"></a>

## calibrateIntrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 290 · function

```
std::optional<real_t> calibrateIntrinsics(const std::vector<Eigen::MatrixX<real_t>> & points2d,const std::vector<Eigen::MatrixX<real_t>> & points3d,const Eigen::VectorX<std::size_t> & p_idx,Eigen::Matrix3<real_t> & intrinsics,Eigen::VectorX<real_t> & distortion,std::size_t im_w,std::size_t im_h)
```

AST · строки 290–313

```
298 Объявляет — const std::size_t points_count = points2d.size();
299 Объявляет — std::vector<Eigen::MatrixX<real_t>> points3d_l;
300 Цикл — for (size_t i = 0; i < points_count; i++)
302   Вызывает points3d_l.push_back(points3d[p_idx[i]])
305 Объявляет — std::optional<real_t> mse = calibrateIntrinsics(points2d, points3d_l, intrinsics, distortion, im_w, im_h);
312 Возвращает mse
```

<a id="sym-484965"></a>

## calibrateExtrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 315 · function

```
std::optional<real_t> calibrateExtrinsics(const Eigen::MatrixX<real_t> & points2d,const Eigen::MatrixX<real_t> & points3d,const Eigen::Matrix3<real_t> & intrinsics,const Eigen::VectorX<real_t> & distortion,Eigen::Matrix4<real_t> & T)
```

AST · строки 315–348

```
318 Объявляет — real_t mse = 0;
319 Вызывает CARBON_ASSERT(points2d.rows() == points3d.rows(), "Given correspondent points are not of the same size.")
320 Объявляет — cv::Mat R, t, Rr, objectPosition, K, D;
321 Объявляет — std::vector<cv::Point2f> image_points = nitroToCvPoints2(points2d);
322 Объявляет — std::vector<cv::Point3f> object_points = nitroToCvPoints3(points3d);
324 Вызывает cv::eigen2cv(intrinsics, K)
325 Вызывает cv::eigen2cv(distortion, D)
326 Вызывает CV_CALL_CATCH(cv::solvePnP(object_points, image_points, K, D, R, t), std::runtime_error("Calibration of extrinsic camera parameters failed."))
328 Вызывает cv::Rodrigues(R, Rr)
329 Объявляет — Eigen::MatrixX<real_t> rot, trans;
330 Вызывает cv::cv2eigen(Rr, rot)
331 Вызывает cv::cv2eigen(t, trans)
333 Объявляет — Eigen::MatrixX<real_t> transform = makeTransformationMatrix(rot, trans);
334 Записывает в T значение transform
336 Объявляет — Eigen::MatrixX<real_t> projPoints;
337 Вызывает projectPointsOnImagePlane(points3d, intrinsics, distortion, T, projPoints)
338 Объявляет — std::optional<real_t> maybeMse = calculateMeanSquaredError(points2d, projPoints);
340 Если (!maybeMse.has_value())
342   Вызывает LOG_WARNING("Mean squared error is not valid.")
343   Возвращает std::nullopt
345 Записывает в mse значение maybeMse.value()
347 Возвращает mse
```

<a id="sym-484966"></a>

## calibrateStereoExtrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 350 · function

```
std::optional<real_t> calibrateStereoExtrinsics(const std::vector<Eigen::MatrixX<real_t>> & points2d_1,const std::vector<Eigen::MatrixX<real_t>> & points2d_2,const std::vector<Eigen::MatrixX<real_t>> & points3d,const Eigen::Matrix3<real_t> & intrinsics,const Eigen::VectorX<real_t> & distortion,Eigen::Matrix4<real_t> & T,std::size_t im_w,std::size_t im_h)
```

AST · строки 350–370

```
359 Объявляет — std::optional<real_t> mse = calibrateStereoExtrinsics(points2d_1, points2d_2, points3d, intrinsics, distortion, intrinsics, distortion, T, im_w, im_h);
369 Возвращает mse.value()
```

<a id="sym-484967"></a>

## calibrateStereoExtrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 372 · function

```
std::optional<real_t> calibrateStereoExtrinsics(const std::vector<Eigen::MatrixX<real_t>> & points2d_1,const std::vector<Eigen::MatrixX<real_t>> & points2d_2,const std::vector<Eigen::MatrixX<real_t>> & points3d,const Eigen::Matrix3<real_t> & intrinsics_1,const Eigen::VectorX<real_t> & distortion_1,const Eigen::Matrix3<real_t> & intrinsics_2,const Eigen::VectorX<real_t> & distortion_2,Eigen::Matrix4<real_t> & T,std::size_t im_w,std::size_t im_h)
```

AST · строки 372–440

```
383 Объявляет — real_t mse;
384 Объявляет — cv::Mat K1, D1, K2, D2;
385 Объявляет — cv::Mat R, t, Rr, E, F, Q;
388 Вызывает CARBON_ASSERT(points2d_1.size() == points3d.size(), "Given correspondent points are not of the same size.")
389 Вызывает CARBON_ASSERT(points2d_2.size() == points3d.size(), "Given correspondent points are not of the same size.")
390 Вызывает CARBON_ASSERT(intrinsics_1.rows() == intrinsics_1.cols() && intrinsics_1.rows() == 3 && intrinsics_2.rows() == intrinsics_2.cols() && intrinsics_2.rows() == 3, "Some of given K matrix is not of correct shape.")
394 Вызывает cv::eigen2cv(intrinsics_1, K1)
395 Вызывает cv::eigen2cv(intrinsics_2, K2)
397 Вызывает CARBON_ASSERT((distortion_1.rows() == 5) && (distortion_1.cols() == 1) && (distortion_2.rows() == 5) && (distortion_2.cols() == 1), "Some of given D vector(matrix) is not of correct shape.")
400 Вызывает cv::eigen2cv(distortion_1, D1)
401 Вызывает cv::eigen2cv(distortion_2, D2)
403 Объявляет — std::vector<std::vector<cv::Point2f>> image_points_c1, image_points_c2;
404 Объявляет — std::vector<std::vector<cv::Point3f>> object_points;
406 Цикл — for (size_t i = 0; i < points3d.size(); i++)
408   Вызывает image_points_c1.push_back(nitroToCvPoints2(points2d_1[i]))
409   Вызывает image_points_c2.push_back(nitroToCvPoints2(points2d_2[i]))
410   Вызывает object_points.push_back(nitroToCvPoints3(points3d[i]))
413 Вызывает CV_CALL_CATCH(mse = cv::stereoCalibrate(object_points, image_points_c1, image_points_c2, K1, D1, K2, D2, cv::Size((int)im_w, (int)im_h), R, t, E, F, cv::CALIB_FIX_INTRINSIC), std::runtime_error("Calibration of camera external parameters failed."))
427 Если (isnan(mse))
429   Вызывает LOG_WARNING("Stereo camera calibration failed. Mean squared error is NaN.")
430   Возвращает std::nullopt
432 Объявляет — Eigen::MatrixX<real_t> rot, trans;
433 Вызывает cv::cv2eigen(R, rot)
434 Вызывает cv::cv2eigen(t, trans)
435 Объявляет — Eigen::MatrixX<real_t> maybeTransform = makeTransformationMatrix(rot, trans);
437 Записывает в T значение maybeTransform
439 Возвращает mse
```

<a id="sym-484968"></a>

## generate3dPatternPoints

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 442 · function

```
Eigen::MatrixX<real_t> generate3dPatternPoints(std::size_t p_w,std::size_t p_h,real_t sq_size)
```

AST · строки 442–456

```
444 Объявляет — Eigen::MatrixX<real_t> points = Eigen::MatrixX<real_t>(p_w * p_h, 3);
446 Цикл — for (size_t j = 0; j < p_h; j++)
448   Цикл — for (size_t i = 0; i < p_w; i++)
450     Записывает в points(j * p_w + i, 0) значение i * sq_size
451     Записывает в points(j * p_w + i, 1) значение j * sq_size
452     Записывает в points(j * p_w + i, 2) значение 0.0
455 Возвращает points
```

<a id="sym-484969"></a>

## estimateRelativePatternTransform

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 458 · function

```
bool estimateRelativePatternTransform(const Eigen::MatrixX<real_t> & p1_points_2d,const Eigen::MatrixX<real_t> & p1_points_3d,const Eigen::MatrixX<real_t> & p2_points_2d,const Eigen::MatrixX<real_t> & p2_points_3d,const Eigen::Matrix3<real_t> & intrinsics,const Eigen::VectorX<real_t> & distortion,Eigen::Matrix4<real_t> & T)
```

AST · строки 458–490

```
466 Объявляет — Eigen::Matrix4<real_t> transform_p1, transform_p1i;
467 Объявляет — std::optional<real_t> mse1 = calibrateExtrinsics(p1_points_2d, p1_points_3d, intrinsics, distortion, transform_p1);
468 Если (!mse1.has_value())
470   Возвращает false
472 Объявляет — Eigen::Matrix4<real_t> transform_p2, transform_p2i;
473 Объявляет — std::optional<real_t> mse2 = calibrateExtrinsics(p2_points_2d, p2_points_3d, intrinsics, distortion, transform_p2);
474 Если (!mse2.has_value())
476   Возвращает false
479 Записывает в transform_p1i значение transform_p1.inverse()
480 Записывает в transform_p2i значение transform_p2.inverse()
482 Объявляет — cv::Mat t1_cv, t2_cv;
483 Вызывает cv::eigen2cv(transform_p1i, t1_cv)
484 Вызывает cv::eigen2cv(transform_p2i, t2_cv)
485 Объявляет — cv::Mat t2t1_cv = t2_cv * t1_cv.inv();
486 Вызывает cv::cv2eigen(t2t1_cv, T)
489 Возвращает true
```

<a id="sym-484970"></a>

## projectPointOnImagePlane

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 492 · function

```
Eigen::Vector2<real_t> projectPointOnImagePlane(const Eigen::VectorX<real_t> & point3d,const Eigen::Matrix3<real_t> & intrinsics,const Eigen::VectorX<real_t> & distortion,const Eigen::Matrix4<real_t> & T)
```

AST · строки 492–542

```
495 Объявляет — Eigen::Vector4<real_t> p_h;
496 Записывает в p_h(0) значение point3d[0]
497 Записывает в p_h(1) значение point3d[1]
498 Записывает в p_h(2) значение point3d[2]
499 Записывает в p_h(3) значение 1.
501 Объявляет — cv::Mat pCV, tCV;
502 Вызывает cv::eigen2cv(p_h, pCV)
503 Вызывает cv::eigen2cv(T, tCV)
504 Объявляет — cv::Mat pTransfCV = tCV * pCV;
505 Вызывает cv::cv2eigen(pTransfCV, p_h)
507 Объявляет — real_t vx = p_h(0);
508 Объявляет — real_t vy = p_h(1);
509 Объявляет — real_t vz = p_h(2);
511 Объявляет — real_t k1 = distortion(0);
512 Объявляет — real_t k2 = distortion(1);
513 Объявляет — real_t k3 = distortion(4);
514 Объявляет — real_t p1 = distortion(2);
515 Объявляет — real_t p2 = distortion(3);
517 Объявляет — real_t fx = intrinsics(0, 0);
518 Объявляет — real_t fy = intrinsics(1, 1);
519 Объявляет — real_t cx = intrinsics(0, 2);
520 Объявляет — real_t cy = intrinsics(1, 2);
523 Объявляет — real_t x = vx / vz;
524 Объявляет — real_t y = vy / vz;
525 Объявляет — real_t xx = x * x;
526 Объявляет — real_t xy = x * y;
527 Объявляет — real_t yy = y * y;
528 Объявляет — real_t r2 = xx + yy;
529 Объявляет — real_t r4 = r2 * r2;
530 Объявляет — real_t r6 = r4 * r2;
531 Объявляет — real_t radial = (real_t(1) + k1 * r2 + k2 * r4 + k3 * r6);
532 Объявляет — real_t tangentialX = p1 * (r2 + real_t(2) * xx) + real_t(2) * p2 * xy;
533 Объявляет — real_t tangentialY = p2 * (r2 + real_t(2) * yy) + real_t(2) * p1 * xy;
534 Объявляет — real_t xdash = x * radial + tangentialX;
535 Объявляет — real_t ydash = y * radial + tangentialY;
537 Объявляет — Eigen::Vector2<real_t> img_p;
538 Записывает в img_p[0] значение fx * xdash + cx
539 Записывает в img_p[1] значение fy * ydash + cy
541 Возвращает img_p
```

<a id="sym-484971"></a>

## projectPointsOnImagePlane

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 544 · function

```
void projectPointsOnImagePlane(const Eigen::MatrixX<real_t> & points3d,const Eigen::Matrix3<real_t> & intrinsics,const Eigen::VectorX<real_t> & distortion,const Eigen::Matrix4<real_t> & T,Eigen::MatrixX<real_t> & outPoints2d)
```

AST · строки 544–567

```
550 Объявляет — Eigen::Vector3<real_t> point3d;
551 Объявляет — Eigen::Vector2<real_t> point2d;
552 Вызывает CARBON_ASSERT((distortion.rows() == 5) && (distortion.cols() == 1), "Given camera distortion parameters is not of correct shape.")
553 Вызывает CARBON_ASSERT(points3d.cols() == 3, "Input points are not of correct shape.")
555 Записывает в outPoints2d значение Eigen::MatrixX<real_t>(points3d.rows(), 2)
557 Цикл — for (int i = 0; i < points3d.rows(); i++)
559   Записывает в point3d[0] значение points3d(i, 0)
560   Записывает в point3d[1] значение points3d(i, 1)
561   Записывает в point3d[2] значение points3d(i, 2)
563   Записывает в point2d значение projectPointOnImagePlane(point3d, intrinsics, distortion, T)
564   Записывает в outPoints2d(i, 0) значение point2d(0)
565   Записывает в outPoints2d(i, 1) значение point2d(1)
```

<a id="sym-484972"></a>

## convertPointVectorX2Matrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 570 · function

```
Eigen::MatrixX<real_t> convertPointVectorX2Matrix(const std::vector<cv::Point2f> & points)
```

AST · строки 570–580

```
572 Объявляет — Eigen::MatrixX<real_t> output = Eigen::MatrixX<real_t>(points.size(), 2);
573 Цикл — for (size_t i = 0; i < points.size(); i++)
575   Записывает в output(i, 0) значение points[i].x
576   Записывает в output(i, 1) значение points[i].y
579 Возвращает output
```

<a id="sym-484973"></a>

## maskDetectedPattern

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 582 · function

```
void maskDetectedPattern(cv::Mat & inputOutput,const std::vector<cv::Point2f> & corner_points)
```

AST · строки 582–602

```
584 Вызывает CARBON_ASSERT(!inputOutput.empty() && (corner_points.size() == 4), "Input arguments are invalid.")
586 Объявляет — std::size_t width = inputOutput.cols;
587 Объявляет — std::size_t height = inputOutput.rows;
588 Объявляет — cv::Mat black = cv::Mat::zeros((int)height, (int)width, inputOutput.type());
589 Объявляет — std::vector<std::vector<cv::Point>> contour_coords(1);
590 Вызывает contour_coords[0].resize(corner_points.size())
591 Записывает в contour_coords[0][0] значение (cv::Point)corner_points[0]
592 Записывает в contour_coords[0][1] значение (cv::Point)corner_points[1]
593 Записывает в contour_coords[0][2] значение (cv::Point)corner_points[2]
594 Записывает в contour_coords[0][3] значение (cv::Point)corner_points[3]
595 Объявляет — cv::Mat mask10((int)height, (int)width, CV_8U, cv::Scalar(0));
596 Объявляет — cv::Mat mask0((int)height, (int)width, CV_8U, cv::Scalar(0));
597 Вызывает drawContours(mask10, contour_coords, 0, cv::Scalar(255), cv::FILLED)
598 Вызывает bitwise_not(mask10, mask0)
599 Объявляет — cv::Mat excluded = inputOutput.clone();
600 Вызывает black.copyTo(excluded, mask10)
601 Записывает в inputOutput значение excluded
```

<a id="sym-484974"></a>

## getNitroPoint2D

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 604 · function

```
cv::Point2f getNitroPoint2D(int l,const Eigen::MatrixX<real_t> & m)
```

AST · строки 604–604

```
604 Возвращает cv::Point2f((float)m(l, 0), (float)m(l, 1))
```

<a id="sym-484975"></a>

## getNitroPoint3D

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 606 · function

```
cv::Point3f getNitroPoint3D(int l,const Eigen::MatrixX<real_t> & m)
```

AST · строки 606–606

```
606 Возвращает cv::Point3f((float)m(l, 0), (float)m(l, 1), (float)m(l, 2))
```

<a id="sym-484976"></a>

## nitroToCvPoints3

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 608 · function

```
std::vector<cv::Point3f> nitroToCvPoints3(const Eigen::MatrixX<real_t> & m)
```

AST · строки 608–616

```
610 Объявляет — std::vector<cv::Point3f> points;
611 Цикл — for (int i = 0; i < m.rows(); i++)
613   Вызывает points.push_back(getNitroPoint3D(i, m))
615 Возвращает points
```

<a id="sym-484977"></a>

## nitroToCvPoints2

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 618 · function

```
std::vector<cv::Point2f> nitroToCvPoints2(const Eigen::MatrixX<real_t> & m)
```

AST · строки 618–626

```
620 Объявляет — std::vector<cv::Point2f> points;
621 Цикл — for (int i = 0; i < m.rows(); i++)
623   Вызывает points.push_back(getNitroPoint2D(i, m))
625 Возвращает points
```

<a id="sym-484978"></a>

## nitroToCvPoints2const

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/Calibration.cpp, строка 628 · function

```
std::vector<cv::Point2f> nitroToCvPoints2const(const Eigen::MatrixX<real_t> & m)
```

AST · строки 628–636

```
630 Объявляет — std::vector<cv::Point2f> points;
631 Цикл — for (int i = 0; i < m.rows(); i++)
633   Вызывает points.push_back(getNitroPoint2D(i, m))
635 Возвращает points
```

<a id="sym-484979"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraManager.cpp, строка 5 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::calib)
```

Границы Ctags · строки 5–25

```
9 Объявляет — std::vector<Camera*> output_cameras;
10 Объявляет — const size_t camera_count = input_cameras.size();
12 Цикл — for (size_t i = 0; i < camera_count; i++)
14   Объявляет — size_t proj_count = input_cameras[i]->getProjectionData().size();
15   Цикл — for (size_t j = 0; j < proj_count; j++)
17     Если (plane == input_cameras[i]->getProjectionData()[j]->getObjectPlane())
19       Вызывает output_cameras.push_back(input_cameras[i])
24 Возвращает output_cameras
```

<a id="sym-484980"></a>

## CameraModelImpl::CameraModelImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 19 · function

```
CameraModelImpl::CameraModelImpl(const char * camModelTag,Eigen::Matrix3<real_t> initIntrinsic,const std::vector<ObjectPlaneProjection * > & projections,size_t imgW,size_t imgH)
```

AST · строки 19–26

```
21 Записывает в this->modelTag значение camModelTag
22 Записывает в this->intrinsicMatrix значение initIntrinsic
23 Вызывает this->extractModelData(projections)
24 Записывает в this->imageHeight значение imgH
25 Записывает в this->imageWidth значение imgW
```

<a id="sym-484981"></a>

## CameraModelImpl::CameraModelImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 28 · prototype

```
CameraModelImpl::CameraModelImpl(const CameraModelImpl &)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-484982"></a>

## CameraModelImpl::CameraModelImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 29 · prototype

```
CameraModelImpl::CameraModelImpl(CameraModelImpl &&)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-484983"></a>

## CameraModelImpl::~CameraModelImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 31 · prototype

```
CameraModelImpl::~CameraModelImpl()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-484984"></a>

## CameraModelImpl::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 33 · prototype

```
CameraModelImpl & CameraModelImpl::operator =(const CameraModelImpl &)
```

Явное объявление · строки 33–33

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-484985"></a>

## CameraModelImpl::operator =

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 34 · prototype

```
CameraModelImpl & CameraModelImpl::operator =(CameraModelImpl &&)
```

Явное объявление · строки 34–34

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-484986"></a>

## CameraModelImpl::getIntrinsicMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 37 · function

```
const Eigen::Matrix3<real_t> & CameraModelImpl::getIntrinsicMatrix() const
```

Границы Ctags · строки 37–40

```
39 Возвращает intrinsicMatrix
```

<a id="sym-484987"></a>

## CameraModelImpl::extractModelData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 42 · function

```
void CameraModelImpl::extractModelData(const std::vector<ObjectPlaneProjection * > & curProjections)
```

AST · строки 42–55

```
44 Объявляет — size_t projections_count = curProjections.size();
45 Объявляет — std::vector<ObjectPlaneProjection*> modelProjections;
47 Цикл — for (size_t i = 0; i < projections_count; i++)
49   Если (std::string(curProjections[i]->getImage()->getModelTag()) == this->modelTag)
51     Вызывает modelProjections.push_back(curProjections[i])
54 Записывает в this->projections значение modelProjections
```

<a id="sym-484988"></a>

## CameraModelImpl::packDataForCalibration

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 57 · function

```
void CameraModelImpl::packDataForCalibration(std::vector<Eigen::MatrixX<real_t>> & points2d,std::vector<Eigen::MatrixX<real_t>> & points3d)
```

AST · строки 57–66

```
59 Объявляет — const size_t proj_count = projections.size();
61 Цикл — for (size_t i = 0; i < proj_count; i++)
63   Вызывает points2d.push_back(projections[i]->getProjectionPoints())
64   Вызывает points3d.push_back(projections[i]->getObjectPlane()->getLocalPoints())
```

<a id="sym-484989"></a>

## CameraModelImpl::setProjectionData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 68 · function

```
void CameraModelImpl::setProjectionData(const std::vector<ObjectPlaneProjection * > & curProjections)
```

AST · строки 68–72

```
70 Вызывает CARBON_ASSERT(!curProjections.empty(), "Projection array is empty.")
71 Вызывает this->extractModelData(curProjections)
```

<a id="sym-484990"></a>

## CameraModelImpl::setIntrinsicMatrix

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 74 · function

```
void CameraModelImpl::setIntrinsicMatrix(const Eigen::Matrix3<real_t> & K)
```

Выполняет присваивание this->intrinsicMatrix из K. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в this->intrinsicMatrix значение K
```

<a id="sym-484991"></a>

## CameraModelImpl::setDistortionParams

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 79 · function

```
void CameraModelImpl::setDistortionParams(const Eigen::VectorX<real_t> & D)
```

AST · строки 79–83

```
81 Вызывает CARBON_ASSERT((D.rows() == 5) && (D.cols() == 1), "D params shape is not valid.")
82 Записывает в this->distortionParams значение D
```

<a id="sym-484992"></a>

## CameraModelImpl::getProjectionData

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 85 · function

```
const std::vector<ObjectPlaneProjection * > & CameraModelImpl::getProjectionData() const
```

Границы Ctags · строки 85–88

```
87 Возвращает projections
```

<a id="sym-484993"></a>

## CameraModelImpl::getDistortionParams

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 90 · function

```
const Eigen::VectorX<real_t> & CameraModelImpl::getDistortionParams() const
```

Границы Ctags · строки 90–93

```
92 Возвращает distortionParams
```

<a id="sym-484994"></a>

## CameraModelImpl::calibrateIntrinsics

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 95 · function

```
std::optional<real_t> CameraModelImpl::calibrateIntrinsics()
```

AST · строки 95–107

```
97 Объявляет — std::vector<Eigen::MatrixX<real_t>> points2d;
98 Объявляет — std::vector<Eigen::MatrixX<real_t>> points3d;
99 Вызывает packDataForCalibration(points2d, points3d)
100 Объявляет — std::optional<real_t> mse = TITAN_NAMESPACE::calib::calibrateIntrinsics(points2d, points3d, intrinsicMatrix, distortionParams, imageWidth, imageHeight);
106 Возвращает mse
```

<a id="sym-484995"></a>

## CameraModelImpl::getTag

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 109 · function

```
const char * CameraModelImpl::getTag() const
```

AST · строки 109–113

```
111 Объявляет — const char* tag = this->modelTag.c_str();
112 Возвращает tag
```

<a id="sym-484996"></a>

## CameraModelImpl::getFrameWidth

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 115 · function

```
size_t CameraModelImpl::getFrameWidth() const
```

AST · строки 115–118

```
117 Возвращает imageWidth
```

<a id="sym-484997"></a>

## CameraModelImpl::getFrameHeight

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 120 · function

```
size_t CameraModelImpl::getFrameHeight() const
```

AST · строки 120–123

```
122 Возвращает imageHeight
```

<a id="sym-484998"></a>

## CameraModel::create

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 126 · function

```
std::optional<CameraModel * > CameraModel::create(const char * camModelTag,size_t imgW,size_t imgH,const std::vector<ObjectPlaneProjection * > & projections,const Eigen::Matrix3<real_t> & initMatrix)
```

AST · строки 126–135

```
132 Объявляет — CameraModelImpl* model = new CameraModelImpl(camModelTag, initMatrix, projections, imgW, imgH);
134 Возвращает model
```

<a id="sym-484999"></a>

## CameraModel::destructor::operator ()

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 137 · function

```
void CameraModel::destructor::operator ()(CameraModel * model)
```

Границы Ctags · строки 137–137

```
137 Операция — delete model
```

<a id="sym-485000"></a>

## CameraImpl::CameraImpl

Plugins/MetaHuman/MetaHumanCalibrationProcessing/Source/MetaHumanCalibrationLib/Private/calib/src/CameraModel.cpp, строка 149 · function

```
CameraImpl::CameraImpl(const char * camTag,CameraModel * cameraModel,const Eigen::Matrix4<real_t> & position)
```

AST · строки 149–156

```
151 Записывает в this->cameraModel значение cameraModel
152 Записывает в this->worldPosition значение position
153 Записывает в this->camTag значение camTag
154 Записывает в this->projections значение std::vector<ObjectPlaneProjection*>()
155 Записывает в this->hasWorldPosition значение false
```

