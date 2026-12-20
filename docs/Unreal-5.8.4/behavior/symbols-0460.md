# Записи 459001–460000

[По модулям](README.md) · [Предыдущий том](symbols-0459.md) · [Следующий том](symbols-0461.md)

<a id="sym-459001"></a>

## SMediaPlayerEditorMediaDetails::GetMediaTexture

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorMediaDetails.h, строка 47 · prototype

```
UE_API UMediaTexture * SMediaPlayerEditorMediaDetails::GetMediaTexture() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458746)

Комментарий исходника

```
Accessor for the media texture.
```

<a id="sym-459002"></a>

## SMediaPlayerEditorMediaDetails::UpdateDetails

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorMediaDetails.h, строка 54 · prototype

```
void SMediaPlayerEditorMediaDetails::UpdateDetails()
```

[Разбор связанной реализации](symbols-0459.md#sym-458747)

Комментарий исходника

```
Updates our widgets to reflect the current state.
```

<a id="sym-459003"></a>

## SMediaPlayerEditorViewer::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 37 · function

```
SMediaPlayerEditorViewer::SLATE_BEGIN_ARGS(SMediaPlayerEditorViewer)
```

AST · строки 37–39

```
38 Инициализирует — : _bShowUrl(true)
39 Пустое тело функции.
```

<a id="sym-459004"></a>

## SMediaPlayerEditorViewer::SMediaPlayerEditorViewer

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 51 · prototype

```
UE_API SMediaPlayerEditorViewer::SMediaPlayerEditorViewer()
```

[Разбор связанной реализации](symbols-0459.md#sym-458806)

Комментарий исходника

```
Default constructor.
```

<a id="sym-459005"></a>

## SMediaPlayerEditorViewer::~SMediaPlayerEditorViewer

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 54 · prototype

```
UE_API SMediaPlayerEditorViewer::~SMediaPlayerEditorViewer()
```

[Разбор связанной реализации](symbols-0459.md#sym-458807)

Комментарий исходника

```
Destructor.
```

<a id="sym-459006"></a>

## SMediaPlayerEditorViewer::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 67 · prototype

```
UE_API void SMediaPlayerEditorViewer::Construct(const FArguments & InArgs,UMediaPlayer & InMediaPlayer,UMediaTexture * InMediaTexture,const TSharedRef<ISlateStyle> & InStyle,bool bInIsSoundEnabled)
```

[Разбор связанной реализации](symbols-0459.md#sym-458808)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
@param InMediaPlayer The UMediaPlayer asset to show the details for.
@param InMediaTexture The UMediaTexture asset to output video to. If nullptr then use our own.
@param InStyle The style set to use.
@param bInIsSoundEnabled If true then produce sound.
```

<a id="sym-459007"></a>

## SMediaPlayerEditorViewer::GetMediaPlayer

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 71 · prototype

```
UE_API UMediaPlayer * SMediaPlayerEditorViewer::GetMediaPlayer() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458822)

<a id="sym-459008"></a>

## SMediaPlayerEditorViewer::EnableMouseControl

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 76 · prototype

```
UE_API void SMediaPlayerEditorViewer::EnableMouseControl(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-0459.md#sym-458823)

Комментарий исходника

```
Enables/disables using the mouse to control the viewport.
```

<a id="sym-459009"></a>

## SMediaPlayerEditorViewer::GetChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 81 · prototype

```
UE_API MediaPlayerEditor::MediaImage::ETextureChannelMask SMediaPlayerEditorViewer::GetChannelMask() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458824)

Комментарий исходника

```
Returns the active mask.
```

<a id="sym-459010"></a>

## SMediaPlayerEditorViewer::IsChannelMasked

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 86 · prototype

```
bool SMediaPlayerEditorViewer::IsChannelMasked(MediaPlayerEditor::MediaImage::ETextureChannelMask InChannel) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458825)

Комментарий исходника

```
Returns true if all the given channel mask is enabled.
```

<a id="sym-459011"></a>

## SMediaPlayerEditorViewer::SetChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 95 · prototype

```
UE_API void SMediaPlayerEditorViewer::SetChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask InMask)
```

[Разбор связанной реализации](symbols-0459.md#sym-458826)

Комментарий исходника

```
Sets a channel-based mask for the image.

If only a single channel is displayed, it will show in greyscale.

@param InMask to display.
```

<a id="sym-459012"></a>

## SMediaPlayerEditorViewer::ToggleChannelMask

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 100 · prototype

```
void SMediaPlayerEditorViewer::ToggleChannelMask(MediaPlayerEditor::MediaImage::ETextureChannelMask InChannelToToggle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458827)

Комментарий исходника

```
Toggles the given mask in the channel mask.
```

<a id="sym-459013"></a>

## SMediaPlayerEditorViewer::OnDragEnter

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 106 · prototype

```
UE_API void SMediaPlayerEditorViewer::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0459.md#sym-458828)

<a id="sym-459014"></a>

## SMediaPlayerEditorViewer::OnDragLeave

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 107 · prototype

```
UE_API void SMediaPlayerEditorViewer::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0459.md#sym-458829)

<a id="sym-459015"></a>

## SMediaPlayerEditorViewer::OnDragOver

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 108 · prototype

```
UE_API FReply SMediaPlayerEditorViewer::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0459.md#sym-458830)

<a id="sym-459016"></a>

## SMediaPlayerEditorViewer::OnDrop

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 109 · prototype

```
UE_API FReply SMediaPlayerEditorViewer::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0459.md#sym-458831)

<a id="sym-459017"></a>

## SMediaPlayerEditorViewer::MakeCaptureDeviceMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 119 · prototype

```
UE_API void SMediaPlayerEditorViewer::MakeCaptureDeviceMenu(TArray<FMediaCaptureDeviceInfo> & DeviceInfos,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0459.md#sym-458832)

Комментарий исходника

```
Populate a menu from the given capture device information.

@param DeviceInfos The capture device information.
@param MenuBuilder The builder for the menu.
```

<a id="sym-459018"></a>

## SMediaPlayerEditorViewer::OpenUrl

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 122 · prototype

```
UE_API void SMediaPlayerEditorViewer::OpenUrl(const FText & TextUrl)
```

[Разбор связанной реализации](symbols-0459.md#sym-458834)

Комментарий исходника

```
Open the specified media URL.
```

<a id="sym-459019"></a>

## SMediaPlayerEditorViewer::SetDesiredPlayerName

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 125 · prototype

```
UE_API void SMediaPlayerEditorViewer::SetDesiredPlayerName(FName PlayerName)
```

[Разбор связанной реализации](symbols-0459.md#sym-458835)

Комментарий исходника

```
Set the name of the desired native media player.
```

<a id="sym-459020"></a>

## SMediaPlayerEditorViewer::HandleAudioCaptureDevicesMenuNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 130 · prototype

```
UE_API void SMediaPlayerEditorViewer::HandleAudioCaptureDevicesMenuNewMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0459.md#sym-458836)

Комментарий исходника

```
Callback for creating the audio capture devices sub-menu.
```

<a id="sym-459021"></a>

## SMediaPlayerEditorViewer::HandleDecoderMenuNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 133 · prototype

```
UE_API void SMediaPlayerEditorViewer::HandleDecoderMenuNewMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0459.md#sym-458837)

Комментарий исходника

```
Callback for creating the player sub-menu.
```

<a id="sym-459022"></a>

## SMediaPlayerEditorViewer::HandleFpsTextBlockText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 136 · prototype

```
UE_API FText SMediaPlayerEditorViewer::HandleFpsTextBlockText() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458847)

Комментарий исходника

```
Callback for getting the text of the FPS text block.
```

<a id="sym-459023"></a>

## SMediaPlayerEditorViewer::HandleFormatMenuNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 139 · prototype

```
UE_API void SMediaPlayerEditorViewer::HandleFormatMenuNewMenu(FMenuBuilder & MenuBuilder,EMediaPlayerTrack TrackType)
```

[Разбор связанной реализации](symbols-0459.md#sym-458844)

Комментарий исходника

```
Callback for creating a track format sub-menu.
```

<a id="sym-459024"></a>

## SMediaPlayerEditorViewer::HandleMediaPlayerMediaEvent

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 142 · prototype

```
UE_API void SMediaPlayerEditorViewer::HandleMediaPlayerMediaEvent(EMediaEvent Event)
```

[Разбор связанной реализации](symbols-0459.md#sym-458848)

Комментарий исходника

```
Callback for media player events.
```

<a id="sym-459025"></a>

## SMediaPlayerEditorViewer::HandleScaleMenuNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 145 · prototype

```
UE_API void SMediaPlayerEditorViewer::HandleScaleMenuNewMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0459.md#sym-458849)

Комментарий исходника

```
Callback for creating the Scale sub-menu.
```

<a id="sym-459026"></a>

## SMediaPlayerEditorViewer::HandleTimerTextBlockText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 148 · prototype

```
UE_API FText SMediaPlayerEditorViewer::HandleTimerTextBlockText() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458861)

Комментарий исходника

```
Callback for getting the text of the timer text block.
```

<a id="sym-459027"></a>

## SMediaPlayerEditorViewer::HandleTimerTextBlockToolTipText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 151 · prototype

```
UE_API FText SMediaPlayerEditorViewer::HandleTimerTextBlockToolTipText() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458862)

Комментарий исходника

```
Callback for getting the tool tip of the timer text block.
```

<a id="sym-459028"></a>

## SMediaPlayerEditorViewer::HandleBackgroundMenuNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 154 · prototype

```
UE_API void SMediaPlayerEditorViewer::HandleBackgroundMenuNewMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0459.md#sym-458863)

Комментарий исходника

```
Callback for creating the Background sub-menu.
```

<a id="sym-459029"></a>

## SMediaPlayerEditorViewer::HandleTimerUnitMenuNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 157 · prototype

```
UE_API void SMediaPlayerEditorViewer::HandleTimerUnitMenuNewMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0459.md#sym-458856)

Комментарий исходника

```
Callback for creating the timer units sub-menu.
```

<a id="sym-459030"></a>

## SMediaPlayerEditorViewer::HandleTrackMenuNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 160 · prototype

```
UE_API void SMediaPlayerEditorViewer::HandleTrackMenuNewMenu(FMenuBuilder & MenuBuilder,EMediaPlayerTrack TrackType)
```

[Разбор связанной реализации](symbols-0459.md#sym-458868)

Комментарий исходника

```
Callback for creating a track sub-menu.
```

<a id="sym-459031"></a>

## SMediaPlayerEditorViewer::HandleUrlBoxKeyDown

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 163 · prototype

```
UE_API FReply SMediaPlayerEditorViewer::HandleUrlBoxKeyDown(const FGeometry &,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-0459.md#sym-458873)

Комментарий исходника

```
Callback for handling key down events in the URL text box.
```

<a id="sym-459032"></a>

## SMediaPlayerEditorViewer::HandleVideoCaptureDevicesMenuNewMenu

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 166 · prototype

```
UE_API void SMediaPlayerEditorViewer::HandleVideoCaptureDevicesMenuNewMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0459.md#sym-458874)

Комментарий исходника

```
Callback for creating the video capture devices sub-menu.
```

<a id="sym-459033"></a>

## SMediaPlayerEditorViewer::CreatePlayerControls

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlayerEditorViewer.h, строка 169 · prototype

```
UE_API TSharedRef<SWidget> SMediaPlayerEditorViewer::CreatePlayerControls()
```

[Разбор связанной реализации](symbols-0459.md#sym-458875)

Комментарий исходника

```
Creates controls for the media
```

<a id="sym-459034"></a>

## SMediaPlaylistEditorTracks::SLATE_BEGIN_ARGS

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlaylistEditorTracks.h, строка 22 · function

```
SMediaPlaylistEditorTracks::SLATE_BEGIN_ARGS(SMediaPlaylistEditorTracks)
```

AST · строки 22–24

```
23 Инициализирует — : _ShowAddEntryButton(false)
24 Пустое тело функции.
```

<a id="sym-459035"></a>

## SMediaPlaylistEditorTracks::Construct

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlaylistEditorTracks.h, строка 38 · prototype

```
UE_API void SMediaPlaylistEditorTracks::Construct(const FArguments & InArgs,UMediaPlaylist * InMediaPlaylist,const TSharedRef<ISlateStyle> & InStyle)
```

[Разбор связанной реализации](symbols-0459.md#sym-458939)

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
@param InMediaPlaylist The MediaPlaylist asset to show the details for.
@param InStyleSet The style set to use.
```

<a id="sym-459036"></a>

## SMediaPlaylistEditorTracks::~SMediaPlaylistEditorTracks

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlaylistEditorTracks.h, строка 39 · prototype

```
UE_API SMediaPlaylistEditorTracks::~SMediaPlaylistEditorTracks()
```

[Разбор связанной реализации](symbols-0459.md#sym-458941)

<a id="sym-459037"></a>

## SMediaPlaylistEditorTracks::RefreshPlaylist

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlaylistEditorTracks.h, строка 57 · prototype

```
UE_API void SMediaPlaylistEditorTracks::RefreshPlaylist()
```

[Разбор связанной реализации](symbols-0459.md#sym-458942)

Комментарий исходника

```
This should be called when the playlist changes so we can update the UI.
```

<a id="sym-459038"></a>

## SMediaPlaylistEditorTracks::AddToPlaylist

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlaylistEditorTracks.h, строка 62 · prototype

```
UE_API void SMediaPlaylistEditorTracks::AddToPlaylist()
```

[Разбор связанной реализации](symbols-0459.md#sym-458946)

Комментарий исходника

```
Adds a blank entry to the playlist.
```

<a id="sym-459039"></a>

## SMediaPlaylistEditorTracks::GetMediaSourcePath

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlaylistEditorTracks.h, строка 69 · prototype

```
UE_API FString SMediaPlaylistEditorTracks::GetMediaSourcePath(int32 Index) const
```

[Разбор связанной реализации](symbols-0459.md#sym-458947)

Комментарий исходника

```
Gets the object path for the media source object.

@param	Index		Index in the playlist of the media source object.
```

<a id="sym-459040"></a>

## SMediaPlaylistEditorTracks::OnMediaSourceChanged

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlaylistEditorTracks.h, строка 77 · prototype

```
UE_API void SMediaPlaylistEditorTracks::OnMediaSourceChanged(const FAssetData & AssetData,int32 Index)
```

[Разбор связанной реализации](symbols-0459.md#sym-458948)

Комментарий исходника

```
Called when the media source widget changes.

@param	AssetData	The media source.
@param	Index		Index in the playlist of the media source object.
```

<a id="sym-459041"></a>

## SMediaPlaylistEditorTracks::OnObjectTransacted

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlaylistEditorTracks.h, строка 80 · prototype

```
UE_API void SMediaPlaylistEditorTracks::OnObjectTransacted(UObject * Object,const FTransactionObjectEvent & TransactionObjectEvent)
```

[Разбор связанной реализации](symbols-0459.md#sym-458949)

Комментарий исходника

```
Engine callback to detect when the media is changed.
```

<a id="sym-459042"></a>

## SMediaPlaylistEditorTracks::GetAddEntryButtonVisibility

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlaylistEditorTracks.h, строка 83 · prototype

```
UE_API EVisibility SMediaPlaylistEditorTracks::GetAddEntryButtonVisibility() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458950)

Комментарий исходника

```
Returns the current visibility for the button used to add items to the currently selected Playlist, if any
```

<a id="sym-459043"></a>

## SMediaPlaylistEditorTracks::GetSourcesContainerHeaderTextVisibility

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlaylistEditorTracks.h, строка 86 · prototype

```
UE_API EVisibility SMediaPlaylistEditorTracks::GetSourcesContainerHeaderTextVisibility() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458951)

Комментарий исходника

```
Returns the current visibility of the header area (before or in place of the current Playlist items)
```

<a id="sym-459044"></a>

## SMediaPlaylistEditorTracks::GetSourcesContainerHeaderText

Plugins/Media/MediaPlayerEditor/Source/MediaPlayerEditor/Public/Widgets/SMediaPlaylistEditorTracks.h, строка 89 · prototype

```
UE_API FText SMediaPlaylistEditorTracks::GetSourcesContainerHeaderText() const
```

[Разбор связанной реализации](symbols-0459.md#sym-458952)

Комментарий исходника

```
Returns the text to be displayed in the header area (before or in place of the current Playlist items)
```

<a id="sym-459045"></a>

## UProxyMediaOutput::UProxyMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaOutput.cpp, строка 11 · function

```
UProxyMediaOutput::UProxyMediaOutput()
```

AST · строки 11–17

```
12 Инициализирует — : bLeafMediaOutput(false) , bValidateGuard(false) , bRequestedSizeGuard(false) , bRequestedPixelFormatGuard(false) , bCreateMediaCaptureImplGuard(false)
17 Пустое тело функции.
```

<a id="sym-459046"></a>

## UProxyMediaOutput::Validate

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaOutput.cpp, строка 24 · function

```
bool UProxyMediaOutput::Validate(FString & OutFailureReason) const
```

AST · строки 24–43

```
27 Если (bValidateGuard)
29   Вызывает UE_LOGF(LogMediaProfile, Warning, "UProxyMediaOutput::Validate - Reentrant calls are not supported. Asset: %ls", *GetPathName())
30   Записывает в OutFailureReason значение TEXT("Reentrant calls")
31   Возвращает false
33 Объявляет — TGuardValue<bool> ValidatingGuard(bValidateGuard, true);
35 Объявляет — UMediaOutput* CurrentProxy = GetMediaOutput();
36 Если (CurrentProxy != nullptr)
38   Возвращает CurrentProxy->Validate(OutFailureReason)
41 Записывает в OutFailureReason значение FString::Printf(TEXT("There is no proxy for MediaOutput '%s'."), *GetName())
42 Возвращает false
```

<a id="sym-459047"></a>

## UProxyMediaOutput::GetRequestedSize

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaOutput.cpp, строка 46 · function

```
FIntPoint UProxyMediaOutput::GetRequestedSize() const
```

AST · строки 46–58

```
49 Если (bRequestedSizeGuard)
51   Вызывает UE_LOGF(LogMediaProfile, Warning, "UProxyMediaOutput::GetRequestedSize - Reentrant calls are not supported. Asset: %ls", *GetPathName())
52   Возвращает FIntPoint::ZeroValue
54 Объявляет — TGuardValue<bool> GettingUrlGuard(bRequestedSizeGuard, true);
56 Объявляет — UMediaOutput* CurrentProxy = GetMediaOutput();
57 Возвращает (CurrentProxy != nullptr) ? CurrentProxy->GetRequestedSize() : FIntPoint::ZeroValue
```

<a id="sym-459048"></a>

## UProxyMediaOutput::GetRequestedPixelFormat

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaOutput.cpp, строка 61 · function

```
EPixelFormat UProxyMediaOutput::GetRequestedPixelFormat() const
```

AST · строки 61–73

```
64 Если (bRequestedPixelFormatGuard)
66   Вызывает UE_LOGF(LogMediaProfile, Warning, "UProxyMediaOutput::GetRequestedPixelFormat - Reentrant calls are not supported. Asset: %ls", *GetPathName())
67   Возвращает EPixelFormat::PF_Unknown
69 Объявляет — TGuardValue<bool> GettingUrlGuard(bRequestedPixelFormatGuard, true);
71 Объявляет — UMediaOutput* CurrentProxy = GetMediaOutput();
72 Возвращает (CurrentProxy != nullptr) ? CurrentProxy->GetRequestedPixelFormat() : EPixelFormat::PF_Unknown
```

<a id="sym-459049"></a>

## UProxyMediaOutput::GetConversionOperation

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaOutput.cpp, строка 76 · function

```
EMediaCaptureConversionOperation UProxyMediaOutput::GetConversionOperation(EMediaCaptureSourceType InSourceType) const
```

AST · строки 76–88

```
79 Если (bRequestedPixelFormatGuard)
81   Вызывает UE_LOGF(LogMediaProfile, Warning, "UProxyMediaOutput::GetConversionOperation - Reentrant calls are not supported. Asset: %ls", *GetPathName())
82   Возвращает EMediaCaptureConversionOperation::NONE
84 Объявляет — TGuardValue<bool> GettingUrlGuard(bRequestedPixelFormatGuard, true);
86 Объявляет — UMediaOutput* CurrentProxy = GetMediaOutput();
87 Возвращает (CurrentProxy != nullptr) ? CurrentProxy->GetConversionOperation(InSourceType) : EMediaCaptureConversionOperation::NONE
```

<a id="sym-459050"></a>

## UProxyMediaOutput::GetDescriptionString

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaOutput.cpp, строка 91 · function

```
FString UProxyMediaOutput::GetDescriptionString() const
```

AST · строки 91–103

```
94 Если (bConfigurationTextGuard)
96   Вызывает UE_LOGF(LogMediaProfile, Warning, "UProxyMediaOutput::GetConfigurationDisplayText - Reentrant calls are not supported. Asset: %ls", *GetPathName())
97   Возвращает FString()
99 Объявляет — TGuardValue<bool> Guard(bConfigurationTextGuard, true);
101 Объявляет — UMediaOutput* CurrentProxy = GetMediaOutput();
102 Возвращает (CurrentProxy != nullptr) ? CurrentProxy->GetDescriptionString() : FString()
```

<a id="sym-459051"></a>

## UProxyMediaOutput::GetDetailsPanelInfoElements

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaOutput.cpp, строка 105 · function

```
void UProxyMediaOutput::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

AST · строки 105–120

```
108 Если (bGetInfoElementsGuard)
110   Вызывает UE_LOGF(LogMediaProfile, Warning, "UProxyMediaOutput::GetDetailsPanelInfoElements - Reentrant calls are not supported. Asset: %ls", *GetPathName())
111   Завершает вызов без значения
113 Объявляет — TGuardValue<bool> Guard(bGetInfoElementsGuard, true);
115 Объявляет — UMediaOutput* CurrentProxy = GetMediaOutput();
116 Если (CurrentProxy != nullptr)
118   Вызывает CurrentProxy->GetDetailsPanelInfoElements(OutInfoElements)
```

<a id="sym-459052"></a>

## UProxyMediaOutput::CreateMediaCaptureImpl

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaOutput.cpp, строка 123 · function

```
UMediaCapture * UProxyMediaOutput::CreateMediaCaptureImpl()
```

AST · строки 123–135

```
126 Если (bCreateMediaCaptureImplGuard)
128   Вызывает UE_LOGF(LogMediaProfile, Warning, "UProxyMediaOutput::CreateMediaCaptureImpl - Reentrant calls are not supported. Asset: %ls", *GetPathName())
129   Возвращает nullptr
131 Объявляет — TGuardValue<bool> GettingUrlGuard(bCreateMediaCaptureImplGuard, true);
133 Объявляет — UMediaOutput* CurrentProxy = GetMediaOutput();
134 Возвращает (CurrentProxy != nullptr) ? CurrentProxy->CreateMediaCapture() : nullptr
```

<a id="sym-459053"></a>

## UProxyMediaOutput::GetMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaOutput.cpp, строка 141 · function

```
UMediaOutput * UProxyMediaOutput::GetMediaOutput() const
```

Выбирает возвращаемое выражение по условию DynamicProxy. При истинном условии вычисляется DynamicProxy, при ложном — Proxy.

AST · строки 141–144

```
143 Возвращает DynamicProxy ? DynamicProxy : Proxy
```

<a id="sym-459054"></a>

## UProxyMediaOutput::GetLeafMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaOutput.cpp, строка 147 · function

```
UMediaOutput * UProxyMediaOutput::GetLeafMediaOutput() const
```

AST · строки 147–163

```
150 Если (bLeafMediaOutput)
152   Вызывает UE_LOGF(LogMediaProfile, Warning, "UMediaSourceProxy::GetLeafMediaOutput - Reentrant calls are not supported. Asset: %ls", *GetPathName())
153   Возвращает nullptr
155 Объявляет — TGuardValue<bool> ValidatingGuard(bLeafMediaOutput, true);
157 Объявляет — UMediaOutput* MediaOutput = GetMediaOutput();
158 Если (UProxyMediaOutput* ProxyMediaOutput = Cast<UProxyMediaOutput>(MediaOutput))
160   Записывает в MediaOutput значение ProxyMediaOutput->GetLeafMediaOutput()
162 Возвращает MediaOutput
```

<a id="sym-459055"></a>

## UProxyMediaOutput::IsProxyValid

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaOutput.cpp, строка 166 · function

```
bool UProxyMediaOutput::IsProxyValid() const
```

AST · строки 166–169

```
168 Возвращает GetLeafMediaOutput() != nullptr
```

<a id="sym-459056"></a>

## UProxyMediaOutput::SetDynamicMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaOutput.cpp, строка 172 · function

```
void UProxyMediaOutput::SetDynamicMediaOutput(UMediaOutput * InProxy)
```

Выполняет присваивание DynamicProxy из InProxy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–175

```
174 Записывает в DynamicProxy значение InProxy
```

<a id="sym-459057"></a>

## UProxyMediaOutput::SetMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaOutput.cpp, строка 179 · function

```
void UProxyMediaOutput::SetMediaOutput(UMediaOutput * InProxy)
```

Выполняет присваивание Proxy из InProxy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 179–182

```
181 Записывает в Proxy значение InProxy
```

<a id="sym-459058"></a>

## UProxyMediaSource::UProxyMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaSource.cpp, строка 11 · function

```
UProxyMediaSource::UProxyMediaSource()
```

AST · строки 11–16

```
12 Инициализирует — : bUrlGuard(false) , bValidateGuard(false) , bLeafMediaSource(false) , bMediaOptionGuard(false)
16 Пустое тело функции.
```

<a id="sym-459059"></a>

## UProxyMediaSource::GetUrl

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaSource.cpp, строка 23 · function

```
FString UProxyMediaSource::GetUrl() const
```

AST · строки 23–35

```
26 Если (bUrlGuard)
28   Вызывает UE_LOGF(LogMediaProfile, Warning, "UMediaSourceProxy::GetUrl - Reentrant calls are not supported. Asset: %ls", *GetPathName())
29   Возвращает FString()
31 Объявляет — TGuardValue<bool> GettingUrlGuard(bUrlGuard, true);
33 Объявляет — UMediaSource* CurrentProxy = GetMediaSource();
34 Возвращает (CurrentProxy != nullptr) ? CurrentProxy->GetUrl() : FString()
```

<a id="sym-459060"></a>

## UProxyMediaSource::Validate

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaSource.cpp, строка 38 · function

```
bool UProxyMediaSource::Validate() const
```

AST · строки 38–50

```
41 Если (bValidateGuard)
43   Вызывает UE_LOGF(LogMediaProfile, Warning, "UMediaSourceProxy::Validate - Reentrant calls are not supported. Asset: %ls", *GetPathName())
44   Возвращает false
46 Объявляет — TGuardValue<bool> ValidatingGuard(bValidateGuard, true);
48 Объявляет — UMediaSource* CurrentProxy = GetMediaSource();
49 Возвращает (CurrentProxy != nullptr) ? CurrentProxy->Validate() : false
```

<a id="sym-459061"></a>

## UProxyMediaSource::GetDescriptionString

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaSource.cpp, строка 53 · function

```
FString UProxyMediaSource::GetDescriptionString() const
```

AST · строки 53–65

```
56 Если (bConfigurationTextGuard)
58   Вызывает UE_LOGF(LogMediaProfile, Warning, "UMediaSourceProxy::GetConfigurationDisplayText - Reentrant calls are not supported. Asset: %ls", *GetPathName())
59   Возвращает FString()
61 Объявляет — TGuardValue<bool> Guard(bConfigurationTextGuard, true);
63 Объявляет — UMediaSource* CurrentProxy = GetMediaSource();
64 Возвращает (CurrentProxy != nullptr) ? CurrentProxy->GetDescriptionString() : FString()
```

<a id="sym-459062"></a>

## UProxyMediaSource::GetDetailsPanelInfoElements

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaSource.cpp, строка 67 · function

```
void UProxyMediaSource::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

AST · строки 67–82

```
70 Если (bGetInfoElementsGuard)
72   Вызывает UE_LOGF(LogMediaProfile, Warning, "UMediaSourceProxy::GetDetailsPanelInfoElements - Reentrant calls are not supported. Asset: %ls", *GetPathName())
73   Завершает вызов без значения
75 Объявляет — TGuardValue<bool> Guard(bGetInfoElementsGuard, true);
77 Объявляет — UMediaSource* CurrentProxy = GetMediaSource();
78 Если (CurrentProxy != nullptr)
80   Вызывает CurrentProxy->GetDetailsPanelInfoElements(OutInfoElements)
```

<a id="sym-459063"></a>

## UProxyMediaSource::GetMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaSource.cpp, строка 88 · function

```
UMediaSource * UProxyMediaSource::GetMediaSource() const
```

Выбирает возвращаемое выражение по условию DynamicProxy. При истинном условии вычисляется DynamicProxy, при ложном — Proxy.

AST · строки 88–91

```
90 Возвращает DynamicProxy ? DynamicProxy : Proxy
```

<a id="sym-459064"></a>

## UProxyMediaSource::GetLeafMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaSource.cpp, строка 94 · function

```
UMediaSource * UProxyMediaSource::GetLeafMediaSource() const
```

AST · строки 94–110

```
97 Если (bLeafMediaSource)
99   Вызывает UE_LOGF(LogMediaProfile, Warning, "UMediaSourceProxy::GetLeafMediaSource - Reentrant calls are not supported. Asset: %ls", *GetPathName())
100   Возвращает nullptr
102 Объявляет — TGuardValue<bool> ValidatingGuard(bLeafMediaSource, true);
104 Объявляет — UMediaSource* MediaSource = GetMediaSource();
105 Если (UProxyMediaSource* ProxyMediaSource = Cast<UProxyMediaSource>(MediaSource))
107   Записывает в MediaSource значение ProxyMediaSource->GetLeafMediaSource()
109 Возвращает MediaSource
```

<a id="sym-459065"></a>

## UProxyMediaSource::IsProxyValid

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaSource.cpp, строка 113 · function

```
bool UProxyMediaSource::IsProxyValid() const
```

AST · строки 113–116

```
115 Возвращает GetLeafMediaSource() != nullptr
```

<a id="sym-459066"></a>

## UProxyMediaSource::SetDynamicMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaSource.cpp, строка 119 · function

```
void UProxyMediaSource::SetDynamicMediaSource(UMediaSource * InProxy)
```

Выполняет присваивание DynamicProxy из InProxy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–122

```
121 Записывает в DynamicProxy значение InProxy
```

<a id="sym-459067"></a>

## UProxyMediaSource::SetMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaSource.cpp, строка 126 · function

```
void UProxyMediaSource::SetMediaSource(UMediaSource * InProxy)
```

Выполняет присваивание Proxy из InProxy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–129

```
128 Записывает в Proxy значение InProxy
```

<a id="sym-459068"></a>

## UProxyMediaSource::GetMediaOption

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaSource.cpp, строка 136 · function

```
bool UProxyMediaSource::GetMediaOption(const FName & Key,bool DefaultValue) const
```

AST · строки 136–153

```
139 Если (bMediaOptionGuard)
141   Вызывает UE_LOGF(LogMediaProfile, Warning, "UMediaSourceProxy::GetMediaOption - Reentrant calls are not supported. Asset: %ls", *GetPathName())
142   Возвращает DefaultValue
144 Объявляет — TGuardValue<bool> GettingOptionGuard(bMediaOptionGuard, true);
146 Объявляет — UMediaSource* CurrentProxy = GetMediaSource();
147 Если (CurrentProxy != nullptr)
149   Возвращает CurrentProxy->GetMediaOption(Key, DefaultValue)
152 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-459069"></a>

## UProxyMediaSource::GetMediaOption

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaSource.cpp, строка 156 · function

```
double UProxyMediaSource::GetMediaOption(const FName & Key,double DefaultValue) const
```

AST · строки 156–173

```
159 Если (bMediaOptionGuard)
161   Вызывает UE_LOGF(LogMediaProfile, Warning, "UMediaSourceProxy::GetMediaOption - Reentrant calls are not supported. Asset: %ls", *GetPathName())
162   Возвращает DefaultValue
164 Объявляет — TGuardValue<bool> GettingOptionGuard(bMediaOptionGuard, true);
166 Объявляет — UMediaSource* CurrentProxy = GetMediaSource();
167 Если (CurrentProxy != nullptr)
169   Возвращает CurrentProxy->GetMediaOption(Key, DefaultValue)
172 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-459070"></a>

## UProxyMediaSource::GetMediaOption

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaSource.cpp, строка 176 · function

```
int64 UProxyMediaSource::GetMediaOption(const FName & Key,int64 DefaultValue) const
```

AST · строки 176–193

```
179 Если (bMediaOptionGuard)
181   Вызывает UE_LOGF(LogMediaProfile, Warning, "UMediaSourceProxy::GetMediaOption - Reentrant calls are not supported. Asset: %ls", *GetPathName())
182   Возвращает DefaultValue
184 Объявляет — TGuardValue<bool> GettingOptionGuard(bMediaOptionGuard, true);
186 Объявляет — UMediaSource* CurrentProxy = GetMediaSource();
187 Если (CurrentProxy != nullptr)
189   Возвращает CurrentProxy->GetMediaOption(Key, DefaultValue)
192 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-459071"></a>

## UProxyMediaSource::GetMediaOption

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaSource.cpp, строка 196 · function

```
FString UProxyMediaSource::GetMediaOption(const FName & Key,const FString & DefaultValue) const
```

AST · строки 196–213

```
199 Если (bMediaOptionGuard)
201   Вызывает UE_LOGF(LogMediaProfile, Warning, "UMediaSourceProxy::GetMediaOption - Reentrant calls are not supported. Asset: %ls", *GetPathName())
202   Возвращает DefaultValue
204 Объявляет — TGuardValue<bool> GettingOptionGuard(bMediaOptionGuard, true);
206 Объявляет — UMediaSource* CurrentProxy = GetMediaSource();
207 Если (CurrentProxy != nullptr)
209   Возвращает CurrentProxy->GetMediaOption(Key, DefaultValue)
212 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-459072"></a>

## UProxyMediaSource::GetMediaOption

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaSource.cpp, строка 216 · function

```
FText UProxyMediaSource::GetMediaOption(const FName & Key,const FText & DefaultValue) const
```

AST · строки 216–233

```
219 Если (bMediaOptionGuard)
221   Вызывает UE_LOGF(LogMediaProfile, Warning, "UMediaSourceProxy::GetMediaOption - Reentrant calls are not supported. Asset: %ls", *GetPathName())
222   Возвращает DefaultValue
224 Объявляет — TGuardValue<bool> GettingOptionGuard(bMediaOptionGuard, true);
226 Объявляет — UMediaSource* CurrentProxy = GetMediaSource();
227 Если (CurrentProxy != nullptr)
229   Возвращает CurrentProxy->GetMediaOption(Key, DefaultValue)
232 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-459073"></a>

## UProxyMediaSource::GetMediaOption

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaSource.cpp, строка 235 · function

```
TSharedPtr<IMediaOptions::FDataContainer,ESPMode::ThreadSafe> UProxyMediaSource::GetMediaOption(const FName & Key,const TSharedPtr<FDataContainer,ESPMode::ThreadSafe> & DefaultValue) const
```

AST · строки 235–252

```
238 Если (bMediaOptionGuard)
240   Вызывает UE_LOGF(LogMediaProfile, Warning, "UMediaSourceProxy::GetMediaOption - Reentrant calls are not supported. Asset: %ls", *GetPathName())
241   Возвращает DefaultValue
243 Объявляет — TGuardValue<bool> GettingOptionGuard(bMediaOptionGuard, true);
245 Объявляет — UMediaSource* CurrentProxy = GetMediaSource();
246 Если (CurrentProxy != nullptr)
248   Возвращает CurrentProxy->GetMediaOption(Key, DefaultValue)
251 Возвращает Super::GetMediaOption(Key, DefaultValue)
```

<a id="sym-459074"></a>

## UProxyMediaSource::HasMediaOption

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaAssets/ProxyMediaSource.cpp, строка 255 · function

```
bool UProxyMediaSource::HasMediaOption(const FName & Key) const
```

AST · строки 255–272

```
258 Если (bMediaOptionGuard)
260   Вызывает UE_LOGF(LogMediaProfile, Warning, "UMediaSourceProxy::HasMediaOption - Reentrant calls are not supported. Asset: %ls", *GetPathName())
261   Возвращает false
263 Объявляет — TGuardValue<bool> HasOptionGuard(bMediaOptionGuard, true);
265 Объявляет — UMediaSource* CurrentProxy = GetMediaSource();
266 Если (CurrentProxy != nullptr)
268   Возвращает CurrentProxy->HasMediaOption(Key)
271 Возвращает Super::HasMediaOption(Key)
```

<a id="sym-459075"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY(LogMediaProfile)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-459076"></a>

## __anon9241a4570102

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.cpp, строка 37 · function

```
__anon9241a4570102(const TArray<FString>& Args)
```

Лямбда AST · строки 37–70

```
36 Захват лямбды — []
38 Если (Args.Num() == 0)
41   Если (IMediaProfileModule* Module = FModuleManager::GetModulePtr<IMediaProfileModule>("MediaProfile"))
43     Вызывает Module->GetProfileManager().SetCurrentMediaProfile(nullptr)
44     Вызывает UE_LOGF(LogMediaProfile, Display, "Cleared Media Profile")
46   Завершает вызов без значения
49 Объявляет — const FString& ProfilePath = Args[0];
51 Если (UObject* Object = StaticLoadObject(UMediaProfile::StaticClass(), nullptr, *ProfilePath))
53   Если (UMediaProfile* MediaProfile = Cast<UMediaProfile>(Object))
55     Если (IMediaProfileModule* Module = FModuleManager::GetModulePtr<IMediaProfileModule>("MediaProfile"))
57       Вызывает Module->GetProfileManager().SetCurrentMediaProfile(MediaProfile)
58       Вызывает UE_LOGF(LogMediaProfile, Display, "Applied Media Profile: %ls", *ProfilePath)
61   Иначе
63     Вызывает UE_LOGF(LogMediaProfile, Error, "Object at path '%ls' is not a Media Profile", *ProfilePath)
66 Иначе
68   Вызывает UE_LOGF(LogMediaProfile, Error, "Failed to load Media Profile from path: %ls", *ProfilePath)
```

<a id="sym-459077"></a>

## __anon9241a4570202

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.cpp, строка 77 · function

```
__anon9241a4570202()
```

Лямбда AST · строки 77–83

```
76 Захват лямбды — []
78 Если (IMediaProfileModule* Module = FModuleManager::GetModulePtr<IMediaProfileModule>("MediaProfile"))
80   Вызывает Module->GetProfileManager().SetCurrentMediaProfile(nullptr)
81   Вызывает UE_LOGF(LogMediaProfile, Display, "Cleared Media Profile")
```

<a id="sym-459078"></a>

## UE::MediaProfile::Private::FixupConfig

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.cpp, строка 94 · function

```
void UE::MediaProfile::Private::FixupConfig(const UClass * InConfigClass,const FName & InOldPackageName)
```

AST · строки 94–119

```
96 Если (!GConfig)
98   Завершает вызов без значения
101 Объявляет — const FString ConfigFilename = InConfigClass->GetConfigName();
102 Если (ConfigFilename.IsEmpty())
104   Завершает вызов без значения
107 Объявляет — const FString OldSectionName = InOldPackageName.ToString() + TEXT(".") + InConfigClass->GetName();
108 Объявляет — const FConfigSection* LegacySection = GConfig->GetSection(*OldSectionName, false, ConfigFilename);
109 Если (!LegacySection)
111   Завершает вызов без значения
114 Объявляет — const FString NewSectionName = InConfigClass->GetPathName();
115 Цикл — for (FConfigSection::TConstIterator It(*LegacySection); It; ++It)
117   Вызывает GConfig->AddUniqueToSection(*NewSectionName, It.Key(), It.Value().GetSavedValue(), ConfigFilename)
```

<a id="sym-459079"></a>

## FMediaProfileModule::StartupModule

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.cpp, строка 122 · function

```
void FMediaProfileModule::StartupModule()
```

AST · строки 122–140

```
124 Вызывает RegisterSettings()
125 Вызывает ApplyStartupMediaProfile()
127 Ветка препроцессора — #if WITH_EDITOR
128   Если (GIsEditor && FModuleManager::Get().IsModuleLoaded("LevelEditor"))
130     Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>("LevelEditor");
131     Записывает в bIsLevelEditorInitialized значение LevelEditorModule.GetFirstLevelEditor().IsValid()
132     Записывает в OnLevelEditorCreatedHandle значение LevelEditorModule.OnLevelEditorCreated().AddLambda( [this](TSharedPtr<ILevelEditor> InLevelEditor) { bIsLevelEditorInitialized = true; } )
```

<a id="sym-459080"></a>

## FMediaProfileModule::StartupModule::__anon9241a4570302

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.cpp, строка 134 · function

```
FMediaProfileModule::StartupModule::__anon9241a4570302(TSharedPtr<ILevelEditor> InLevelEditor)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [this]
135 Записывает в bIsLevelEditorInitialized значение true
```

<a id="sym-459081"></a>

## FMediaProfileModule::ShutdownModule

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.cpp, строка 142 · function

```
void FMediaProfileModule::ShutdownModule()
```

AST · строки 142–157

```
144 Вызывает UnregisterSettings()
145 Вызывает RemoveStartupMediaProfile()
147 Ветка препроцессора — #if WITH_EDITOR
148   Записывает в bIsLevelEditorInitialized значение false
149   Если (GIsEditor && OnLevelEditorCreatedHandle.IsValid())
151     Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
153       Вызывает LevelEditorModule->OnLevelEditorCreated().Remove(OnLevelEditorCreatedHandle)
```

<a id="sym-459082"></a>

## FMediaProfileModule::RegisterSettings

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.cpp, строка 159 · function

```
void FMediaProfileModule::RegisterSettings()
```

AST · строки 159–182

```
161 Ветка препроцессора — #if WITH_EDITOR
162   Если (GIsEditor)
165     Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
166     Если (SettingsModule != nullptr)
168       Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "MediaProfile", LOCTEXT("MediaProfilesSettingsName", "Media Profile"), LOCTEXT("MediaProfilesDescription", "Configure the Media Profile."), GetMutableDefault<UMediaProfileSettings>() )
174       Вызывает SettingsModule->RegisterSettings("Editor", "General", "MediaProfile", LOCTEXT("MediaProfilesSettingsName", "Media Profile"), LOCTEXT("MediaProfilesDescription", "Configure the Media Profile."), GetMutableDefault<UMediaProfileEditorSettings>() )
```

<a id="sym-459083"></a>

## FMediaProfileModule::UnregisterSettings

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.cpp, строка 184 · function

```
void FMediaProfileModule::UnregisterSettings()
```

AST · строки 184–198

```
186 Ветка препроцессора — #if WITH_EDITOR
187   Если (GIsEditor)
190     Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
191     Если (SettingsModule != nullptr)
193       Вызывает SettingsModule->UnregisterSettings("Project", "Media", "MediaProfile")
194       Вызывает SettingsModule->UnregisterSettings("Editor", "Media", "MediaProfile")
```

<a id="sym-459084"></a>

## FMediaProfileModule::ApplyStartupMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.cpp, строка 200 · function

```
void FMediaProfileModule::ApplyStartupMediaProfile()
```

AST · строки 200–260

```
202 Объявляет — auto ApplyMediaProfile = [this]() { UMediaProfile* MediaProfile = nullptr; // Try to load from CVar { const FString MediaProfileName = CVarMediaUtilsStartupProfile.GetValueOnGameThread(); if (MediaProfileName.Len()) { if (UObject* Object = StaticLoadObject(UMediaProfile::StaticClass(), nullptr, *MediaProfileName)) { MediaProfile = CastChecked<UMediaProfile>(Object); } if (MediaProfile) { UE_LOGF(LogMediaProfile, Display, "Loading Media Profile specified in CVar MediaUtils.StartupProfile: '%ls'", *MediaProfileName); } } } #if WITH_EDITOR // Try to load from User Settings if (MediaProfile == nullptr) { MediaProfile = GetDefault<UMediaProfileEditorSettings>()->GetUserMediaProfile(); } #endif // Try to load from Game Settings if (MediaProfile == nullptr) { MediaProfile = GetDefault<UMediaProfileSettings>()->GetStartupMediaProfile(); } #if WITH_EDITOR if (MediaProfile) { GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaSourceProxies(MediaProfile->NumMediaSources(), true); GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaOutputProxies(MediaProfile->NumMediaOutputs(), false); } #endif // Only override the current profile if we found a startup profile to load. // If no startup profile is configured, leave whatever is already set (e.g. a // transient profile created by another system) alone. if (MediaProfile) { MediaProfileManager.SetCurrentMediaProfile(MediaProfile); } };
255 Если (FApp::CanEverRender() || GetDefault<UMediaProfileSettings>()->bApplyInCommandlet)
257   Вызывает check(!(GEngine && GEngine->IsInitialized()))
258   Записывает в InitHandle значение FCoreDelegates::OnFEngineLoopInitComplete.AddLambda(ApplyMediaProfile)
```

<a id="sym-459085"></a>

## FMediaProfileModule::ApplyStartupMediaProfile::__anon9241a4570402

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.cpp, строка 203 · function

```
FMediaProfileModule::ApplyStartupMediaProfile::__anon9241a4570402()
```

Лямбда AST · строки 203–253

```
202 Захват лямбды — [this]
204 Объявляет — UMediaProfile* MediaProfile = nullptr;
208 Объявляет — const FString MediaProfileName = CVarMediaUtilsStartupProfile.GetValueOnGameThread();
210 Если (MediaProfileName.Len())
212   Если (UObject* Object = StaticLoadObject(UMediaProfile::StaticClass(), nullptr, *MediaProfileName))
214     Записывает в MediaProfile значение CastChecked<UMediaProfile>(Object)
217   Если (MediaProfile)
219     Вызывает UE_LOGF(LogMediaProfile, Display, "Loading Media Profile specified in CVar MediaUtils.StartupProfile: '%ls'", *MediaProfileName)
225 Ветка препроцессора — #if WITH_EDITOR
227   Если (MediaProfile == nullptr)
229     Записывает в MediaProfile значение GetDefault<UMediaProfileEditorSettings>()->GetUserMediaProfile()
234 Если (MediaProfile == nullptr)
236   Записывает в MediaProfile значение GetDefault<UMediaProfileSettings>()->GetStartupMediaProfile()
239 Ветка препроцессора — #if WITH_EDITOR
240   Если (MediaProfile)
242     Вызывает GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaSourceProxies(MediaProfile->NumMediaSources(), true)
243     Вызывает GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaOutputProxies(MediaProfile->NumMediaOutputs(), false)
249 Если (MediaProfile)
251   Вызывает MediaProfileManager.SetCurrentMediaProfile(MediaProfile)
```

<a id="sym-459086"></a>

## FMediaProfileModule::RemoveStartupMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.cpp, строка 262 · function

```
void FMediaProfileModule::RemoveStartupMediaProfile()
```

AST · строки 262–273

```
264 Если (InitHandle.IsValid())
266   Вызывает FCoreDelegates::OnFEngineLoopInitComplete.Remove(InitHandle)
269 Если (!IsEngineExitRequested())
271   Вызывает MediaProfileManager.SetCurrentMediaProfile(nullptr)
```

<a id="sym-459087"></a>

## FMediaProfileModule::FixupRedirectedConfigs

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.cpp, строка 275 · function

```
void FMediaProfileModule::FixupRedirectedConfigs()
```

AST · строки 275–287

```
277 Объявляет — static const TArray<UClass*> ConfigClassesToRedirect = { UMediaProfileSettings::StaticClass(), UMediaProfileEditorSettings::StaticClass() };
283 Перебор — for (const UClass* Class : ConfigClassesToRedirect)
285   Вызывает UE::MediaProfile::Private::FixupConfig(Class, IMediaProfileModule::LegacyPackageName)
```

<a id="sym-459088"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMediaProfile,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-459089"></a>

## FMediaProfileModule::StartupModule

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.h, строка 16 · prototype

```
void FMediaProfileModule::StartupModule()
```

[Разбор связанной реализации](symbols-0460.md#sym-459079)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-459090"></a>

## FMediaProfileModule::ShutdownModule

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.h, строка 17 · prototype

```
void FMediaProfileModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0460.md#sym-459081)

<a id="sym-459091"></a>

## FMediaProfileModule::GetProfileManager

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.h, строка 19 · function

```
IMediaProfileManager & FMediaProfileModule::GetProfileManager()
```

Границы Ctags · строки 19–19

```
19 Возвращает MediaProfileManager
```

<a id="sym-459092"></a>

## FMediaProfileModule::CanCaptureWithLevelEditorViewportClients

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.h, строка 20 · function

```
bool FMediaProfileModule::CanCaptureWithLevelEditorViewportClients()
```

AST · строки 20–20

```
20 Возвращает bIsLevelEditorInitialized
```

<a id="sym-459093"></a>

## FMediaProfileModule::RegisterSettings

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.h, строка 23 · prototype

```
void FMediaProfileModule::RegisterSettings()
```

[Разбор связанной реализации](symbols-0460.md#sym-459082)

<a id="sym-459094"></a>

## FMediaProfileModule::UnregisterSettings

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.h, строка 24 · prototype

```
void FMediaProfileModule::UnregisterSettings()
```

[Разбор связанной реализации](symbols-0460.md#sym-459083)

<a id="sym-459095"></a>

## FMediaProfileModule::ApplyStartupMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.h, строка 26 · prototype

```
void FMediaProfileModule::ApplyStartupMediaProfile()
```

[Разбор связанной реализации](symbols-0460.md#sym-459084)

<a id="sym-459096"></a>

## FMediaProfileModule::RemoveStartupMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.h, строка 27 · prototype

```
void FMediaProfileModule::RemoveStartupMediaProfile()
```

[Разбор связанной реализации](symbols-0460.md#sym-459086)

<a id="sym-459097"></a>

## FMediaProfileModule::FixupRedirectedConfigs

Plugins/Media/MediaProfile/Source/MediaProfile/Private/MediaProfileModule.h, строка 30 · prototype

```
void FMediaProfileModule::FixupRedirectedConfigs()
```

[Разбор связанной реализации](symbols-0460.md#sym-459087)

Комментарий исходника

```
Fixes up all saved config properties for UMediaProfileSettings and UMediaProfileUserSettings which may still be saved under the old MFU package name
```

<a id="sym-459098"></a>

## MediaProfileAnalytics::__anonb1126bf10102

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 26 · function

```
FString MediaProfileAnalytics::__anonb1126bf10102(const TArray<ObjectType*>& InObjects)
```

Лямбда AST · строки 26–43

```
25 Захват лямбды — []
27 Объявляет — TArray<FString> SourceNames;
28 Вызывает Algo::TransformIf( InObjects, SourceNames, [](ObjectType* Object) { return !!Object; }, [](ObjectType* Object) { return Object->GetName(); })
40 Объявляет — TStringBuilder<64> StringBuilder;
41 Вызывает StringBuilder.Join(SourceNames, TEXT(","))
42 Возвращает FString(StringBuilder)
```

<a id="sym-459099"></a>

## MediaProfileAnalytics::__anonb1126bf10102::__anonb1126bf10202

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 32 · function

```
MediaProfileAnalytics::__anonb1126bf10102::__anonb1126bf10202(ObjectType* Object)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — []
33 Возвращает !!Object
```

<a id="sym-459100"></a>

## MediaProfileAnalytics::__anonb1126bf10102::__anonb1126bf10302

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 36 · function

```
MediaProfileAnalytics::__anonb1126bf10102::__anonb1126bf10302(ObjectType* Object)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — []
37 Возвращает Object->GetName()
```

<a id="sym-459101"></a>

## UE::MediaProfile::Private::GetUniqueName

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 48 · function

```
FString UE::MediaProfile::Private::GetUniqueName(const FString & InDesiredName,const TArray<FString> & ExistingNames)
```

AST · строки 48–58

```
50 Объявляет — FString CurrentName = InDesiredName;
51 Объявляет — int32 Index = 1;
52 Цикл с условием — while (ExistingNames.Contains(CurrentName))
54   Записывает в CurrentName значение InDesiredName + TEXT("_") + FString::FromInt(Index)
57 Возвращает CurrentName
```

<a id="sym-459102"></a>

## UMediaProfile::UMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 62 · function

```
UMediaProfile::UMediaProfile(const FObjectInitializer & ObjectInitializer)
```

AST · строки 62–65

```
64 Записывает в PlaybackManager значение CreateDefaultSubobject<UMediaProfilePlaybackManager>(TEXT("PlaybackManager"), true)
```

<a id="sym-459103"></a>

## UMediaProfile::GetMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 67 · function

```
UMediaSource * UMediaProfile::GetMediaSource(int32 Index) const
```

AST · строки 67–74

```
69 Если (MediaSources.IsValidIndex(Index))
71   Возвращает MediaSources[Index]
73 Возвращает nullptr
```

<a id="sym-459104"></a>

## UMediaProfile::SetMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 76 · function

```
void UMediaProfile::SetMediaSource(int32 Index,UMediaSource * InMediaSource)
```

AST · строки 76–95

```
78 Если (MediaSources.IsValidIndex(Index))
80   Объявляет — FString CurrentMediaSourceName = MediaSources[Index] ? MediaSources[Index]->GetName() : TEXT("");
81   Записывает в MediaSources[Index] значение InMediaSource
83   Ветка препроцессора — #if WITH_EDITOR
84     Объявляет — FPropertyChangedEvent PropertyChangedEvent(StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMediaProfile, MediaSources)), EPropertyChangeType::ValueSet);
85     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(this, PropertyChangedEvent)
89     Если (!MediaSourceLabels.IsValidIndex(Index) || GetLabelForMediaSource(Index) == CurrentMediaSourceName)
91       Вызывает SetLabelForMediaSource(Index, InMediaSource->GetName())
```

<a id="sym-459105"></a>

## UMediaProfile::NumMediaSources

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 97 · function

```
int32 UMediaProfile::NumMediaSources() const
```

Возвращает результат MediaSources.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает MediaSources.Num()
```

<a id="sym-459106"></a>

## UMediaProfile::FindMediaSourceIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 102 · function

```
int32 UMediaProfile::FindMediaSourceIndex(UMediaSource * MediaSource) const
```

Возвращает результат MediaSources.Find с аргументами MediaSource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает MediaSources.Find(MediaSource)
```

<a id="sym-459107"></a>

## UMediaProfile::FindMediaSourceIndexByLabel

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 108 · function

```
int32 UMediaProfile::FindMediaSourceIndexByLabel(const FString & InLabel) const
```

AST · строки 108–118

```
110 Объявляет — int32 Index = MediaSourceLabels.Find(InLabel);
112 Если (MediaSources.IsValidIndex(Index))
114   Возвращает Index
117 Возвращает INDEX_NONE
```

<a id="sym-459108"></a>

## UMediaProfile::AddMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 121 · function

```
void UMediaProfile::AddMediaSource(UMediaSource * MediaSource)
```

AST · строки 121–148

```
123 Вызывает MediaSources.Add(MediaSource)
125 Ветка препроцессора — #if WITH_EDITOR
126   Если (MediaSourceLabels.Num() < MediaSources.Num())
128     Цикл — for (int32 Index = MediaSourceLabels.Num(); Index < MediaSources.Num(); ++Index)
130       Объявляет — FString Name = MediaSources[Index] ? MediaSources[Index]->GetName() : TEXT("");
131       Вызывает MediaSourceLabels.Add(Name)
134   Иначе
136     Объявляет — FString Name = MediaSource ? MediaSource->GetName() : TEXT("");
137     Объявляет — const int32 Index = MediaSources.Num() - 1;
138     Если (MediaSourceLabels.IsValidIndex(Index))
140       Записывает в MediaSourceLabels[Index] значение Name
142     Иначе
144       Вызывает MediaSourceLabels.Add(Name)
```

<a id="sym-459109"></a>

## UMediaProfile::RemoveMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 150 · function

```
bool UMediaProfile::RemoveMediaSource(int32 Index)
```

AST · строки 150–168

```
152 Если (!MediaSources.IsValidIndex(Index))
154   Возвращает false
157 Вызывает PlaybackManager->ChangeMediaSourceIndex(Index, INDEX_NONE)
158 Вызывает MediaSources.RemoveAt(Index, EAllowShrinking::No)
160 Ветка препроцессора — #if WITH_EDITOR
161   Если (MediaSourceLabels.IsValidIndex(Index))
163     Вызывает MediaSourceLabels.RemoveAt(Index, EAllowShrinking::No)
167 Возвращает true
```

<a id="sym-459110"></a>

## UMediaProfile::MoveMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 170 · function

```
bool UMediaProfile::MoveMediaSource(int32 CurrentIndex,int32 DestIndex)
```

AST · строки 170–192

```
172 Если (!MediaSources.IsValidIndex(CurrentIndex) || !MediaSources.IsValidIndex(DestIndex))
174   Возвращает false
177 Вызывает PlaybackManager->ChangeMediaSourceIndex(CurrentIndex, DestIndex)
178 Объявляет — TObjectPtr<UMediaSource> MediaSource = MediaSources[CurrentIndex];
179 Вызывает MediaSources.RemoveAt(CurrentIndex, EAllowShrinking::No)
180 Вызывает MediaSources.Insert(MediaSource, DestIndex)
182 Ветка препроцессора — #if WITH_EDITOR
183   Если (MediaSourceLabels.IsValidIndex(CurrentIndex))
185     Объявляет — FString Label = MediaSourceLabels[CurrentIndex];
186     Вызывает MediaSourceLabels.RemoveAt(CurrentIndex, EAllowShrinking::No)
187     Вызывает MediaSourceLabels.Insert(Label, DestIndex)
191 Возвращает true
```

<a id="sym-459111"></a>

## UMediaProfile::GetLabelForMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 195 · function

```
FString UMediaProfile::GetLabelForMediaSource(int32 Index)
```

AST · строки 195–215

```
197 Если (!MediaSourceLabels.IsValidIndex(Index))
199   Если (MediaSources.IsValidIndex(Index))
201     Если (MediaSources[Index])
203       Возвращает MediaSources[Index]->GetName()
205     Иначе
207       Возвращает TEXT("")
211   Возвращает TEXT("")
214 Возвращает MediaSourceLabels[Index]
```

<a id="sym-459112"></a>

## UMediaProfile::SetLabelForMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 217 · function

```
void UMediaProfile::SetLabelForMediaSource(int32 Index,const FString & NewLabel)
```

AST · строки 217–245

```
219 Если (!MediaSourceLabels.IsValidIndex(Index))
221   Если (!MediaSources.IsValidIndex(Index))
223     Завершает вызов без значения
228   Цикл — for (int32 MissingIdx = MediaSourceLabels.Num(); MissingIdx < MediaSources.Num(); ++MissingIdx)
230     Если (MediaSources[MissingIdx])
232       Вызывает MediaSourceLabels.Add(MediaSources[MissingIdx]->GetName())
234     Иначе
236       Вызывает MediaSourceLabels.Add(TEXT(""))
241 Записывает в MediaSourceLabels[Index] значение UE::MediaProfile::Private::GetUniqueName(NewLabel, MediaSourceLabels)
243 Объявляет — FPropertyChangedEvent PropertyChangedEvent(StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMediaProfile, MediaSourceLabels)), EPropertyChangeType::ValueSet);
244 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(this, PropertyChangedEvent)
```

<a id="sym-459113"></a>

## UMediaProfile::GetMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 248 · function

```
UMediaOutput * UMediaProfile::GetMediaOutput(int32 Index) const
```

AST · строки 248–255

```
250 Если (MediaOutputs.IsValidIndex(Index))
252   Возвращает MediaOutputs[Index]
254 Возвращает nullptr
```

<a id="sym-459114"></a>

## UMediaProfile::SetMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 257 · function

```
void UMediaProfile::SetMediaOutput(int32 Index,UMediaOutput * InMediaOutput)
```

AST · строки 257–276

```
259 Если (MediaOutputs.IsValidIndex(Index))
261   Объявляет — FString CurrentMediaOutputName = MediaOutputs[Index] ? MediaOutputs[Index]->GetName() : TEXT("");
262   Записывает в MediaOutputs[Index] значение InMediaOutput
264   Ветка препроцессора — #if WITH_EDITOR
265     Объявляет — FPropertyChangedEvent PropertyChangedEvent(StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMediaProfile, MediaOutputs)), EPropertyChangeType::ValueSet);
266     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(this, PropertyChangedEvent)
270     Если (!MediaOutputLabels.IsValidIndex(Index) ||GetLabelForMediaOutput(Index) == CurrentMediaOutputName)
272       Вызывает SetLabelForMediaOutput(Index, InMediaOutput->GetName())
```

<a id="sym-459115"></a>

## UMediaProfile::NumMediaOutputs

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 278 · function

```
int32 UMediaProfile::NumMediaOutputs() const
```

Возвращает результат MediaOutputs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает MediaOutputs.Num()
```

<a id="sym-459116"></a>

## UMediaProfile::FindMediaOutputIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 283 · function

```
int32 UMediaProfile::FindMediaOutputIndex(UMediaOutput * MediaOutput) const
```

Возвращает результат MediaOutputs.Find с аргументами MediaOutput. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает MediaOutputs.Find(MediaOutput)
```

<a id="sym-459117"></a>

## UMediaProfile::FindMediaOutputIndexByLabel

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 289 · function

```
int32 UMediaProfile::FindMediaOutputIndexByLabel(const FString & InLabel) const
```

AST · строки 289–299

```
291 Объявляет — int32 Index = MediaOutputLabels.Find(InLabel);
293 Если (MediaOutputs.IsValidIndex(Index))
295   Возвращает Index
298 Возвращает INDEX_NONE
```

<a id="sym-459118"></a>

## UMediaProfile::AddMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 302 · function

```
void UMediaProfile::AddMediaOutput(UMediaOutput * MediaOutput)
```

AST · строки 302–329

```
304 Вызывает MediaOutputs.Add(MediaOutput)
306 Ветка препроцессора — #if WITH_EDITOR
307   Если (MediaOutputLabels.Num() < MediaOutputs.Num())
309     Цикл — for (int32 Index = MediaOutputLabels.Num(); Index < MediaOutputs.Num(); ++Index)
311       Объявляет — FString Name = MediaOutputs[Index] ? MediaOutputs[Index]->GetName() : TEXT("");
312       Вызывает MediaOutputLabels.Add(Name)
315   Иначе
317     Объявляет — FString Name = MediaOutput ? MediaOutput->GetName() : TEXT("");
318     Объявляет — const int32 Index = MediaOutputs.Num() - 1;
319     Если (MediaOutputLabels.IsValidIndex(Index))
321       Записывает в MediaOutputLabels[Index] значение Name
323     Иначе
325       Вызывает MediaOutputLabels.Add(Name)
```

<a id="sym-459119"></a>

## UMediaProfile::RemoveMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 331 · function

```
bool UMediaProfile::RemoveMediaOutput(int32 Index)
```

AST · строки 331–349

```
333 Если (!MediaOutputs.IsValidIndex(Index))
335   Возвращает false
338 Вызывает PlaybackManager->ChangeMediaOutputIndex(Index, INDEX_NONE)
339 Вызывает MediaOutputs.RemoveAt(Index, EAllowShrinking::No)
341 Ветка препроцессора — #if WITH_EDITOR
342   Если (MediaOutputLabels.IsValidIndex(Index))
344     Вызывает MediaOutputLabels.RemoveAt(Index, EAllowShrinking::No)
348 Возвращает true
```

<a id="sym-459120"></a>

## UMediaProfile::MoveMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 351 · function

```
bool UMediaProfile::MoveMediaOutput(int32 CurrentIndex,int32 DestIndex)
```

AST · строки 351–373

```
353 Если (!MediaOutputs.IsValidIndex(CurrentIndex) || !MediaOutputs.IsValidIndex(DestIndex))
355   Возвращает false
358 Вызывает PlaybackManager->ChangeMediaOutputIndex(CurrentIndex, DestIndex)
359 Объявляет — TObjectPtr<UMediaOutput> MediaOutput = MediaOutputs[CurrentIndex];
360 Вызывает MediaOutputs.RemoveAt(CurrentIndex, EAllowShrinking::No)
361 Вызывает MediaOutputs.Insert(MediaOutput, DestIndex)
363 Ветка препроцессора — #if WITH_EDITOR
364   Если (MediaOutputLabels.IsValidIndex(CurrentIndex))
366     Объявляет — FString OutputLabel = MediaOutputLabels[CurrentIndex];
367     Вызывает MediaOutputLabels.RemoveAt(CurrentIndex, EAllowShrinking::No)
368     Вызывает MediaOutputLabels.Insert(OutputLabel, DestIndex)
372 Возвращает true
```

<a id="sym-459121"></a>

## UMediaProfile::GetLabelForMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 376 · function

```
FString UMediaProfile::GetLabelForMediaOutput(int32 Index)
```

AST · строки 376–396

```
378 Если (!MediaOutputLabels.IsValidIndex(Index))
380   Если (MediaOutputs.IsValidIndex(Index))
382     Если (MediaOutputs[Index])
384       Возвращает MediaOutputs[Index]->GetName()
386     Иначе
388       Возвращает TEXT("")
392   Возвращает TEXT("")
395 Возвращает MediaOutputLabels[Index]
```

<a id="sym-459122"></a>

## UMediaProfile::SetLabelForMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 398 · function

```
void UMediaProfile::SetLabelForMediaOutput(int32 Index,const FString & NewLabel)
```

AST · строки 398–426

```
400 Если (!MediaOutputLabels.IsValidIndex(Index))
402   Если (!MediaOutputs.IsValidIndex(Index))
404     Завершает вызов без значения
409   Цикл — for (int32 MissingIdx = MediaOutputLabels.Num(); MissingIdx < MediaOutputs.Num(); ++MissingIdx)
411     Если (MediaOutputs[MissingIdx])
413       Вызывает MediaOutputLabels.Add(MediaOutputs[MissingIdx]->GetName())
415     Иначе
417       Вызывает MediaOutputLabels.Add(TEXT(""))
422 Записывает в MediaOutputLabels[Index] значение UE::MediaProfile::Private::GetUniqueName(NewLabel, MediaOutputLabels)
424 Объявляет — FPropertyChangedEvent PropertyChangedEvent(StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMediaProfile, MediaOutputLabels)), EPropertyChangeType::ValueSet);
425 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(this, PropertyChangedEvent)
```

<a id="sym-459123"></a>

## UMediaProfile::GetTimecodeProvider

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 429 · function

```
UTimecodeProvider * UMediaProfile::GetTimecodeProvider() const
```

Выбирает возвращаемое выражение по условию bOverrideTimecodeProvider. При истинном условии вычисляется TimecodeProvider, при ложном — nullptr.

AST · строки 429–432

```
431 Возвращает bOverrideTimecodeProvider ? TimecodeProvider : nullptr
```

<a id="sym-459124"></a>

## UMediaProfile::GetCustomTimeStep

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 435 · function

```
UEngineCustomTimeStep * UMediaProfile::GetCustomTimeStep() const
```

Выбирает возвращаемое выражение по условию bOverrideCustomTimeStep. При истинном условии вычисляется CustomTimeStep, при ложном — nullptr.

AST · строки 435–438

```
437 Возвращает bOverrideCustomTimeStep ? CustomTimeStep : nullptr
```

<a id="sym-459125"></a>

## UMediaProfile::ApplyTimecodeProvider

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 440 · function

```
void UMediaProfile::ApplyTimecodeProvider()
```

AST · строки 440–462

```
442 Вызывает ResetTimecodeProvider()
443 Если (bOverrideTimecodeProvider)
445   Записывает в bTimecodeProvideWasApplied значение true
446   Записывает в AppliedTimecodeProvider значение TimecodeProvider
447   Записывает в PreviousTimecodeProvider значение GEngine->GetTimecodeProvider()
449   Если (PreviousTimecodeProvider && AppliedTimecodeProvider && PreviousTimecodeProvider->GetClass() == AppliedTimecodeProvider->GetClass())
451     Вызывает GEngine->SetTimecodeProvider(nullptr)
453     Вызывает FPlatformProcess::Sleep(0.2f)
456   Объявляет — bool bResult = GEngine->SetTimecodeProvider(TimecodeProvider);
457   Если (!bResult && TimecodeProvider)
459     Вызывает UE_LOGF(LogMediaProfile, Warning, "The Timecode Provider '%ls' could not be initialized.", *TimecodeProvider->GetName())
```

<a id="sym-459126"></a>

## UMediaProfile::ApplyCustomTimeStep

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 464 · function

```
void UMediaProfile::ApplyCustomTimeStep()
```

AST · строки 464–478

```
466 Вызывает ResetCustomTimeStep()
467 Если (bOverrideCustomTimeStep)
469   Записывает в bCustomTimeStepWasApplied значение true
470   Записывает в AppliedCustomTimeStep значение CustomTimeStep
471   Записывает в PreviousCustomTimeStep значение GEngine->GetCustomTimeStep()
472   Объявляет — bool bResult = GEngine->SetCustomTimeStep(CustomTimeStep);
473   Если (!bResult && CustomTimeStep)
475     Вызывает UE_LOGF(LogMediaProfile, Warning, "The Custom Time Step '%ls' could not be initialized.", *CustomTimeStep->GetName())
```

<a id="sym-459127"></a>

## UMediaProfile::Apply

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 480 · function

```
void UMediaProfile::Apply()
```

AST · строки 480–525

```
482 Ветка препроцессора — #if WITH_EDITORONLY_DATA
483   Записывает в bNeedToBeReapplied значение false
486 Если (GEngine == nullptr)
488   Вызывает UE_LOGF(LogMediaProfile, Error, "The MediaProfile '%ls' could not be applied. The Engine is not initialized.", *GetName())
489   Завершает вызов без значения
493 Вызывает FixNumSourcesAndOutputs()
496 Объявляет — TArray<UProxyMediaSource*> SourceProxies = IMediaProfileManager::Get().GetAllMediaSourceProxy();
497 Вызывает check(SourceProxies.Num() == MediaSources.Num())
498 Цикл — for (int32 Index = 0; Index < MediaSources.Num(); ++Index)
500   Объявляет — UProxyMediaSource* Proxy = SourceProxies[Index];
501   Если (Proxy)
503     Вызывает Proxy->SetDynamicMediaSource(MediaSources[Index])
509 Объявляет — TArray<UProxyMediaOutput*> OutputProxies = IMediaProfileManager::Get().GetAllMediaOutputProxy();
510 Вызывает check(OutputProxies.Num() == MediaOutputs.Num())
511 Цикл — for (int32 Index = 0; Index < MediaOutputs.Num(); ++Index)
513   Объявляет — UProxyMediaOutput* Proxy = OutputProxies[Index];
514   Если (Proxy)
516     Вызывает Proxy->SetDynamicMediaOutput(MediaOutputs[Index])
521 Вызывает ApplyTimecodeProvider()
522 Вызывает ApplyCustomTimeStep()
524 Вызывает SendAnalytics()
```

<a id="sym-459128"></a>

## UMediaProfile::Reset

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 528 · function

```
void UMediaProfile::Reset()
```

AST · строки 528–565

```
530 Если (GEngine == nullptr)
532   Вызывает UE_LOGF(LogMediaProfile, Error, "The MediaProfile '%ls' could not be reset. The Engine is not initialized.", *GetName())
533   Завершает вызов без значения
538 Объявляет — TArray<UProxyMediaSource*> SourceProxies = IMediaProfileManager::Get().GetAllMediaSourceProxy();
539 Перебор — for (UProxyMediaSource* Proxy : SourceProxies)
541   Если (Proxy)
543     Вызывает Proxy->SetDynamicMediaSource(nullptr)
550 Объявляет — TArray<UProxyMediaOutput*> OutputProxies = IMediaProfileManager::Get().GetAllMediaOutputProxy();
551 Перебор — for (UProxyMediaOutput* Proxy : OutputProxies)
553   Если (Proxy)
555     Вызывает Proxy->SetDynamicMediaOutput(nullptr)
561 Вызывает ResetTimecodeProvider()
564 Вызывает ResetCustomTimeStep()
```

<a id="sym-459129"></a>

## UMediaProfile::ResetTimecodeProvider

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 567 · function

```
void UMediaProfile::ResetTimecodeProvider()
```

AST · строки 567–645

```
569 Если (!bTimecodeProvideWasApplied)
571   Завершает вызов без значения
575 Вызывает ensure(IsInGameThread())
577 Если (!GEngine)
579   Вызывает UE_LOGF(LogMediaProfile, Warning, "Cannot reset TimecodeProvider: GEngine is null.")
580   Завершает вызов без значения
583 Объявляет — auto GetNameSafe = [](const UObject* Obj) -> FString { return (Obj && IsValid(Obj)) ? Obj->GetName() : TEXT("None"); };
588 Объявляет — UTimecodeProvider* const CurrentProvider = GEngine->GetTimecodeProvider();
591 Объявляет — const bool bAppliedValid = (AppliedTimecodeProvider && IsValid(AppliedTimecodeProvider));
592 Объявляет — const bool bWeStillOwn = (bAppliedValid && AppliedTimecodeProvider == CurrentProvider);
594 Объявляет — bool bRestored = false;
596 Если (bWeStillOwn)
599   Если (PreviousTimecodeProvider && !IsValid(PreviousTimecodeProvider))
601     Вызывает UE_LOGF(LogMediaProfile, Warning, "Previous TimecodeProvider is no longer valid. Resetting to null.")
602     Записывает в PreviousTimecodeProvider значение nullptr
605   Записывает в bRestored значение GEngine->SetTimecodeProvider(PreviousTimecodeProvider)
607   Если (!bRestored)
609     Если (PreviousTimecodeProvider && IsValid(PreviousTimecodeProvider))
611       Вызывает UE_LOGF(LogMediaProfile, Warning, "The TimecodeProvider '%ls' could not be initialized.", *PreviousTimecodeProvider->GetName())
615     Иначе
617       Вызывает UE_LOGF(LogMediaProfile, Warning, "Could not clear the TimecodeProvider.")
622 Иначе
625   Если (!bAppliedValid && AppliedTimecodeProvider)
627     Вызывает UE_LOGF(LogMediaProfile, Warning, "Previously applied TimecodeProvider is no longer valid. Not restoring.")
630   Иначе
632     Вызывает UE_LOGF(LogMediaProfile, Warning, "TimecodeProvider changed externally (current: '%ls', previously applied: '%ls'). Not restoring.", *GetNameSafe(CurrentProvider), *GetNameSafe(AppliedTimecodeProvider))
639 Если (bRestored || !bWeStillOwn)
641   Записывает в PreviousTimecodeProvider значение nullptr
642   Записывает в AppliedTimecodeProvider значение nullptr
643   Записывает в bTimecodeProvideWasApplied значение false
```

<a id="sym-459130"></a>

## UMediaProfile::ResetTimecodeProvider::__anonb1126bf10402

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 584 · function

```
FString UMediaProfile::ResetTimecodeProvider::__anonb1126bf10402(const UObject* Obj)
```

Лямбда AST · строки 584–586

```
583 Захват лямбды — []
585 Возвращает (Obj && IsValid(Obj)) ? Obj->GetName() : TEXT("None")
```

<a id="sym-459131"></a>

## UMediaProfile::ResetCustomTimeStep

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 648 · function

```
void UMediaProfile::ResetCustomTimeStep()
```

AST · строки 648–726

```
650 Если (!bCustomTimeStepWasApplied)
652   Завершает вызов без значения
656 Вызывает ensure(IsInGameThread())
658 Если (!GEngine)
660   Вызывает UE_LOGF(LogMediaProfile, Warning, "Cannot reset CustomTimeStep: GEngine is null.")
661   Завершает вызов без значения
664 Объявляет — auto GetNameSafe = [](const UObject* Obj) -> FString { return (Obj && IsValid(Obj)) ? Obj->GetName() : TEXT("None"); };
670 Объявляет — UEngineCustomTimeStep* const CurrentCTS = GEngine->GetCustomTimeStep();
671 Объявляет — const bool bAppliedValid = (AppliedCustomTimeStep && IsValid(AppliedCustomTimeStep));
672 Объявляет — const bool bWeStillOwn = (bAppliedValid && AppliedCustomTimeStep == CurrentCTS);
674 Объявляет — bool bRestored = false;
676 Если (bWeStillOwn)
679   Если (PreviousCustomTimeStep && !IsValid(PreviousCustomTimeStep))
681     Вызывает UE_LOGF(LogMediaProfile, Warning, "Previous Custom Time Step is no longer valid. Resetting to null.")
683     Записывает в PreviousCustomTimeStep значение nullptr
686   Записывает в bRestored значение GEngine->SetCustomTimeStep(PreviousCustomTimeStep)
688   Если (!bRestored)
690     Если (PreviousCustomTimeStep && IsValid(PreviousCustomTimeStep))
692       Вызывает UE_LOGF(LogMediaProfile, Warning, "The Custom Time Step '%ls' could not be initialized.", *PreviousCustomTimeStep->GetName())
696     Иначе
698       Вызывает UE_LOGF(LogMediaProfile, Warning, "Could not clear the Custom Time Step.")
703 Иначе
706   Если (!bAppliedValid && AppliedCustomTimeStep)
708     Вызывает UE_LOGF(LogMediaProfile, Warning, "Previously applied Custom Time Step is no longer valid. Not restoring.")
711   Иначе
713     Вызывает UE_LOGF(LogMediaProfile, Warning, "Custom Time Step changed externally (current: '%ls', previously applied: '%ls'). Not restoring.", *GetNameSafe(CurrentCTS), *GetNameSafe(AppliedCustomTimeStep))
720 Если (bRestored || !bWeStillOwn)
722   Записывает в PreviousCustomTimeStep значение nullptr
723   Записывает в AppliedCustomTimeStep значение nullptr
724   Записывает в bCustomTimeStepWasApplied значение false
```

<a id="sym-459132"></a>

## UMediaProfile::ResetCustomTimeStep::__anonb1126bf10502

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 665 · function

```
FString UMediaProfile::ResetCustomTimeStep::__anonb1126bf10502(const UObject* Obj)
```

Лямбда AST · строки 665–667

```
664 Захват лямбды — []
666 Возвращает (Obj && IsValid(Obj)) ? Obj->GetName() : TEXT("None")
```

<a id="sym-459133"></a>

## UMediaProfile::SendAnalytics

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 735 · function

```
void UMediaProfile::SendAnalytics() const
```

AST · строки 735–752

```
737 Ветка препроцессора — #if WITH_EDITOR
738   Если (FEngineAnalytics::IsAvailable())
740     Объявляет — const FString TimecodeProviderName = GetTimecodeProvider() ? GetTimecodeProvider()->GetName() : TEXT("None");
741     Объявляет — const FString CustomTimestepName = GetCustomTimeStep() ? GetCustomTimeStep()->GetName() : TEXT("None");
743     Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
744     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Inputs"), MediaProfileAnalytics::JoinObjectNames<UMediaSource>(MediaSources)))
745     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Outputs"), MediaProfileAnalytics::JoinObjectNames<UMediaOutput>(MediaOutputs)))
746     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("TimecodeProvider"), TimecodeProviderName))
747     Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("CustomTimeStep"), CustomTimestepName))
749     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("MediaFramework.ApplyMediaProfile"), EventAttributes)
```

<a id="sym-459134"></a>

## UMediaProfile::FixNumSourcesAndOutputs

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 754 · function

```
void UMediaProfile::FixNumSourcesAndOutputs()
```

AST · строки 754–786

```
756 Объявляет — const int32 NumSourceProxies = IMediaProfileManager::Get().GetAllMediaSourceProxy().Num();
757 Объявляет — const int32 NumOutputProxies = IMediaProfileManager::Get().GetAllMediaOutputProxy().Num();
759 Объявляет — const bool bResizeMediaSources = MediaSources.Num() != NumSourceProxies;
760 Объявляет — const bool bResizeMediaOutputs = MediaOutputs.Num() != NumOutputProxies;
762 Если (bResizeMediaSources || bResizeMediaOutputs)
764   Вызывает Modify()
767 Если (bResizeMediaSources)
769   Вызывает MediaSources.SetNumZeroed(NumSourceProxies)
771   Ветка препроцессора — #if WITH_EDITOR
772     Объявляет — FPropertyChangedEvent PropertyChangedEvent(StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMediaProfile, MediaSources)), EPropertyChangeType::ArrayAdd);
773     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(this, PropertyChangedEvent)
777 Если (bResizeMediaOutputs)
779   Вызывает MediaOutputs.SetNumZeroed(NumOutputProxies)
781   Ветка препроцессора — #if WITH_EDITOR
782     Объявляет — FPropertyChangedEvent PropertyChangedEvent(StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMediaProfile, MediaOutputs)), EPropertyChangeType::ArrayAdd);
783     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(this, PropertyChangedEvent)
```

<a id="sym-459135"></a>

## UMediaProfile::GetPlaybackManager

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfile.cpp, строка 788 · function

```
UMediaProfilePlaybackManager * UMediaProfile::GetPlaybackManager() const
```

AST · строки 788–791

```
790 Возвращает PlaybackManager
```

<a id="sym-459136"></a>

## IMediaProfileManager::Get

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileManager.cpp, строка 14 · function

```
IMediaProfileManager & IMediaProfileManager::Get()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static FName NAME_MediaProfileModule = TEXT("MediaProfile");
17 Возвращает FModuleManager::GetModuleChecked<IMediaProfileModule>(NAME_MediaProfileModule).GetProfileManager()
```

<a id="sym-459137"></a>

## FMediaProfileManager::FMediaProfileManager

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileManager.cpp, строка 21 · function

```
FMediaProfileManager::FMediaProfileManager()
```

AST · строки 21–36

```
22 Инициализирует — : CurrentMediaProfile(nullptr)
24 Если (UObjectInitialized())
26   Если (FApp::CanEverRender() && GEngine && GEngine->IsInitialized())
28     Записывает в MediaSourceProxies значение ObjectPtrWrap(GetDefault<UMediaProfileSettings>()->LoadMediaSourceProxies())
29     Записывает в MediaOutputProxies значение ObjectPtrWrap(GetDefault<UMediaProfileSettings>()->LoadMediaOutputProxies())
32   Ветка препроцессора — #if WITH_EDITOR
33     Вызывает GetMutableDefault<UMediaProfileSettings>()->OnMediaProxiesChanged.AddRaw(this, &FMediaProfileManager::OnMediaProxiesChanged)
```

<a id="sym-459138"></a>

## FMediaProfileManager::~FMediaProfileManager

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileManager.cpp, строка 39 · function

```
FMediaProfileManager::~FMediaProfileManager()
```

AST · строки 39–47

```
41 Ветка препроцессора — #if WITH_EDITOR
42   Если (UObjectInitialized())
44     Вызывает GetMutableDefault<UMediaProfileSettings>()->OnMediaProxiesChanged.RemoveAll(this)
```

<a id="sym-459139"></a>

## FMediaProfileManager::AddReferencedObjects

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileManager.cpp, строка 50 · function

```
void FMediaProfileManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 50–55

```
52 Вызывает Collector.AddReferencedObject(CurrentMediaProfile)
53 Вызывает Collector.AddReferencedObjects(MediaSourceProxies)
54 Вызывает Collector.AddReferencedObjects(MediaOutputProxies)
```

<a id="sym-459140"></a>

## FMediaProfileManager::GetCurrentMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileManager.cpp, строка 58 · function

```
UMediaProfile * FMediaProfileManager::GetCurrentMediaProfile() const
```

AST · строки 58–61

```
60 Возвращает CurrentMediaProfile
```

<a id="sym-459141"></a>

## FMediaProfileManager::GetAllMediaSourceProxy

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileManager.cpp, строка 64 · function

```
TArray<UProxyMediaSource * > FMediaProfileManager::GetAllMediaSourceProxy() const
```

Возвращает результат ObjectPtrDecay с аргументами MediaSourceProxies. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает ObjectPtrDecay(MediaSourceProxies)
```

<a id="sym-459142"></a>

## FMediaProfileManager::GetAllMediaOutputProxy

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileManager.cpp, строка 70 · function

```
TArray<UProxyMediaOutput * > FMediaProfileManager::GetAllMediaOutputProxy() const
```

Возвращает результат ObjectPtrDecay с аргументами MediaOutputProxies. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает ObjectPtrDecay(MediaOutputProxies)
```

<a id="sym-459143"></a>

## FMediaProfileManager::SetCurrentMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileManager.cpp, строка 76 · function

```
void FMediaProfileManager::SetCurrentMediaProfile(UMediaProfile * InMediaProfile)
```

AST · строки 76–97

```
78 Записывает в MediaSourceProxies значение ObjectPtrWrap(GetDefault<UMediaProfileSettings>()->LoadMediaSourceProxies())
79 Записывает в MediaOutputProxies значение ObjectPtrWrap(GetDefault<UMediaProfileSettings>()->LoadMediaOutputProxies())
81 Объявляет — UMediaProfile* Previous = CurrentMediaProfile;
82 Если (InMediaProfile != Previous)
84   Если (Previous)
86     Вызывает Previous->Reset()
89   Если (InMediaProfile)
91     Вызывает InMediaProfile->Apply()
94   Записывает в CurrentMediaProfile значение InMediaProfile
95   Вызывает MediaProfileChangedDelegate.Broadcast(Previous, InMediaProfile)
```

<a id="sym-459144"></a>

## FMediaProfileManager::OnMediaProfileChanged

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileManager.cpp, строка 100 · function

```
FMediaProfileManager::FOnMediaProfileChanged & FMediaProfileManager::OnMediaProfileChanged()
```

Границы Ctags · строки 100–103

```
102 Возвращает MediaProfileChangedDelegate
```

<a id="sym-459145"></a>

## FMediaProfileManager::OnMediaProxiesChanged

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileManager.cpp, строка 107 · function

```
void FMediaProfileManager::OnMediaProxiesChanged()
```

AST · строки 107–117

```
109 Записывает в MediaSourceProxies значение ObjectPtrWrap(GetDefault<UMediaProfileSettings>()->LoadMediaSourceProxies())
110 Записывает в MediaOutputProxies значение ObjectPtrWrap(GetDefault<UMediaProfileSettings>()->LoadMediaOutputProxies())
112 Если (CurrentMediaProfile)
114   Вызывает CurrentMediaProfile->Reset()
115   Вызывает CurrentMediaProfile->Apply()
```

<a id="sym-459146"></a>

## FMediaProfileManager::FMediaProfileManager

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileManager.h, строка 15 · prototype

```
FMediaProfileManager::FMediaProfileManager()
```

[Разбор связанной реализации](symbols-0460.md#sym-459137)

<a id="sym-459147"></a>

## FMediaProfileManager::~FMediaProfileManager

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileManager.h, строка 16 · prototype

```
FMediaProfileManager::~FMediaProfileManager()
```

[Разбор связанной реализации](symbols-0460.md#sym-459138)

<a id="sym-459148"></a>

## FMediaProfileManager::GetCurrentMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileManager.h, строка 19 · prototype

```
UMediaProfile * FMediaProfileManager::GetCurrentMediaProfile() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459140)

Комментарий исходника

```
~ Begin IMediaProfileManager Interface
```

<a id="sym-459149"></a>

## FMediaProfileManager::SetCurrentMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileManager.h, строка 20 · prototype

```
void FMediaProfileManager::SetCurrentMediaProfile(UMediaProfile * InMediaProfile)
```

[Разбор связанной реализации](symbols-0460.md#sym-459143)

<a id="sym-459150"></a>

## FMediaProfileManager::GetAllMediaSourceProxy

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileManager.h, строка 21 · prototype

```
TArray<UProxyMediaSource * > FMediaProfileManager::GetAllMediaSourceProxy() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459141)

<a id="sym-459151"></a>

## FMediaProfileManager::GetAllMediaOutputProxy

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileManager.h, строка 22 · prototype

```
TArray<UProxyMediaOutput * > FMediaProfileManager::GetAllMediaOutputProxy() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459142)

<a id="sym-459152"></a>

## FMediaProfileManager::OnMediaProfileChanged

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileManager.h, строка 23 · prototype

```
FOnMediaProfileChanged & FMediaProfileManager::OnMediaProfileChanged()
```

[Разбор связанной реализации](symbols-0460.md#sym-459144)

<a id="sym-459153"></a>

## FMediaProfileManager::AddReferencedObjects

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileManager.h, строка 27 · prototype

```
void FMediaProfileManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0460.md#sym-459139)

Комментарий исходника

```
~ Begin FGCObject Interface
```

<a id="sym-459154"></a>

## FMediaProfileManager::GetReferencerName

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileManager.h, строка 28 · function

```
FString FMediaProfileManager::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMediaProfileManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает TEXT("FMediaProfileManager")
```

<a id="sym-459155"></a>

## FMediaProfileManager::OnMediaProxiesChanged

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileManager.h, строка 36 · prototype

```
void FMediaProfileManager::OnMediaProxiesChanged()
```

[Разбор связанной реализации](symbols-0460.md#sym-459145)

<a id="sym-459156"></a>

## MediaProfilePlaybackManager::IMediaCaptureViewportClient::~IMediaCaptureViewportClient

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 40 · prototype

```
MediaProfilePlaybackManager::IMediaCaptureViewportClient::~IMediaCaptureViewportClient()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-459157"></a>

## MediaProfilePlaybackManager::IMediaCaptureViewportClient::SetPIE

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 42 · prototype

```
void MediaProfilePlaybackManager::IMediaCaptureViewportClient::SetPIE(bool bInIsPIE)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-459158"></a>

## MediaProfilePlaybackManager::IMediaCaptureViewportClient::AsViewportClient

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 43 · prototype

```
TSharedRef<FViewportClient> MediaProfilePlaybackManager::IMediaCaptureViewportClient::AsViewportClient()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-459159"></a>

## MediaProfilePlaybackManager::FMediaCaptureEditorViewportClient::FMediaCaptureEditorViewportClient

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 53 · function

```
MediaProfilePlaybackManager::FMediaCaptureEditorViewportClient::FMediaCaptureEditorViewportClient(EViewModeIndex InViewModeIndex)
```

AST · строки 53–69

```
54 Инициализирует — : FLevelEditorViewportClient(nullptr) , ViewModeIndex(InViewModeIndex)
57 Записывает в bSetListenerPosition значение false
60 Записывает в EngineShowFlags значение FEngineShowFlags(ESFIM_Game)
61 Записывает в LastEngineShowFlags значение FEngineShowFlags(ESFIM_Editor)
63 Записывает в ViewportType значение LVT_Perspective
64 Записывает в bDrawAxes значение false
65 Записывает в bDisableInput значение true
66 Вызывает SetAllowCinematicControl(false)
67 Вызывает VisibilityDelegate.BindLambda([] { return true; })
68 Вызывает AutoSetPIE()
```

<a id="sym-459160"></a>

## MediaProfilePlaybackManager::FMediaCaptureEditorViewportClient::FMediaCaptureEditorViewportClient::__anonde782a930102

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 67 · function

```
MediaProfilePlaybackManager::FMediaCaptureEditorViewportClient::FMediaCaptureEditorViewportClient::__anonde782a930102
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — []
67 Возвращает true
```

<a id="sym-459161"></a>

## MediaProfilePlaybackManager::FMediaCaptureEditorViewportClient::~FMediaCaptureEditorViewportClient

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 71 · function

```
MediaProfilePlaybackManager::FMediaCaptureEditorViewportClient::~FMediaCaptureEditorViewportClient()
```

AST · строки 71–81

```
73 Если (GEditor)
75   Объявляет — FWorldContext* PIEWorldContext = GEditor->GetPIEWorldContext();
76   Если (PIEWorldContext)
78     Вызывает RemoveReferenceToWorldContext(*PIEWorldContext)
```

<a id="sym-459162"></a>

## MediaProfilePlaybackManager::FMediaCaptureEditorViewportClient::GetWorld

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 83 · function

```
UWorld * MediaProfilePlaybackManager::FMediaCaptureEditorViewportClient::GetWorld() const
```

AST · строки 83–90

```
85 Если (GEditor->PlayWorld)
87   Возвращает GEditor->PlayWorld
89 Возвращает Super::GetWorld()
```

<a id="sym-459163"></a>

## MediaProfilePlaybackManager::FMediaCaptureEditorViewportClient::SetPIE

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 92 · function

```
void MediaProfilePlaybackManager::FMediaCaptureEditorViewportClient::SetPIE(bool bInIsPIE)
```

AST · строки 92–113

```
94 Объявляет — FWorldContext* PIEWorldContext = GEditor->GetPIEWorldContext();
95 Если (bInIsPIE)
97   Если (PIEWorldContext)
99     Вызывает RemoveReferenceToWorldContext(GEditor->GetEditorWorldContext())
100     Вызывает SetReferenceToWorldContext(*PIEWorldContext)
103 Иначе
105   Если (PIEWorldContext)
107     Вызывает RemoveReferenceToWorldContext(*PIEWorldContext)
109   Вызывает SetReferenceToWorldContext(GEditor->GetEditorWorldContext())
111 Вызывает SetViewMode(ViewModeIndex)
112 Вызывает SetRealtime(true)
```

<a id="sym-459164"></a>

## MediaProfilePlaybackManager::FMediaCaptureEditorViewportClient::AutoSetPIE

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 115 · function

```
void MediaProfilePlaybackManager::FMediaCaptureEditorViewportClient::AutoSetPIE()
```

AST · строки 115–126

```
117 Если (GEditor->PlayWorld)
119   Вызывает SetPIE(true)
121 Иначе
123   Вызывает SetViewMode(ViewModeIndex)
124   Вызывает SetRealtime(true)
```

<a id="sym-459165"></a>

## MediaProfilePlaybackManager::FMediaCaptureEditorViewportClient::AsViewportClient

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 128 · function

```
TSharedRef<FViewportClient> MediaProfilePlaybackManager::FMediaCaptureEditorViewportClient::AsViewportClient()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает SharedThis(this)
```

<a id="sym-459166"></a>

## MediaProfilePlaybackManager::FMediaCaptureGameViewportClient::SetPIE

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 141 · function

```
void MediaProfilePlaybackManager::FMediaCaptureGameViewportClient::SetPIE(bool bInIsPIE)
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-459167"></a>

## MediaProfilePlaybackManager::FMediaCaptureGameViewportClient::AsViewportClient

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 142 · function

```
TSharedRef<FViewportClient> MediaProfilePlaybackManager::FMediaCaptureGameViewportClient::AsViewportClient()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает SharedThis(this)
```

<a id="sym-459168"></a>

## MediaProfilePlaybackManager::FManagedViewport::FManagedViewport

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 166 · function

```
MediaProfilePlaybackManager::FManagedViewport::FManagedViewport(UMediaOutput * InMediaOutput)
```

AST · строки 166–168

```
167 Инициализирует — : MediaOutput(InMediaOutput)
168 Пустое тело функции.
```

<a id="sym-459169"></a>

## MediaProfilePlaybackManager::CreateManagedViewport

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 172 · function

```
TSharedPtr<FManagedViewport> MediaProfilePlaybackManager::CreateManagedViewport(UMediaOutput * InMediaOutput,EViewModeIndex InViewMode)
```

AST с фрагментами · строки 172–203

```
174 Объявляет — TSharedPtr<FManagedViewport> ManagedViewport = MakeShared<FManagedViewport>(InMediaOutput);
176 Ветка препроцессора — #if WITH_EDITOR
177   Объявляет — IMediaProfileModule& MediaProfileModule = FModuleManager::GetModuleChecked<IMediaProfileModule>("MediaProfile");
178   Если (MediaProfileModule.CanCaptureWithLevelEditorViewportClients())
180     Объявляет — TSharedPtr<FMediaCaptureEditorViewportClient> ViewportClient = MakeShared<FMediaCaptureEditorViewportClient>(InViewMode);
182     Записывает в ManagedViewport->ViewportClient значение ViewportClient
183     Записывает в ManagedViewport->ViewportWidget значение SNew(SViewport) .RenderDirectlyToWindow(false) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .EnableGammaCorrection(false) .EnableBlending(false)
189     Записывает в ManagedViewport->Viewport значение FSceneViewport::Create(ViewportClient, ManagedViewport->ViewportWidget)
191     Записывает в ViewportClient->Viewport значение ManagedViewport->Viewport.Get()
193   Фрагмент с неоднозначным синтаксисом — else
196 Объявляет — TSharedPtr<FMediaCaptureGameViewportClient> ViewportClient = MakeShared<FMediaCaptureGameViewportClient>();
198 Записывает в ManagedViewport->ViewportClient значение ViewportClient
199 Записывает в ManagedViewport->Viewport значение FSceneViewport::Create(ViewportClient, nullptr)
202 Возвращает ManagedViewport
```

<a id="sym-459170"></a>

## MediaProfilePlaybackManager::FindActiveViewport

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 206 · function

```
TSharedPtr<FSceneViewport> MediaProfilePlaybackManager::FindActiveViewport()
```

AST · строки 206–227

```
208 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
210   Ветка препроцессора — #if WITH_EDITOR
212     Если (Context.WorldType == EWorldType::PIE)
214       Объявляет — UEditorEngine* EditorEngine = CastChecked<UEditorEngine>(GEngine);
215       Объявляет — FSlatePlayInEditorInfo& Info = EditorEngine->SlatePlayInEditorMap.FindChecked(Context.ContextHandle);
216       Если (Info.SlatePlayInEditorWindowViewport.IsValid())
218         Возвращает Info.SlatePlayInEditorWindowViewport
226 Возвращает nullptr
```

<a id="sym-459171"></a>

## MediaProfilePlaybackManager::FindActiveViewportInterface

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 231 · function

```
TSharedPtr<IAssetViewport> MediaProfilePlaybackManager::FindActiveViewportInterface()
```

AST · строки 231–235

```
233 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
234 Возвращает LevelEditorModule.GetFirstActiveViewport()
```

<a id="sym-459172"></a>

## MediaProfilePlaybackManager::FActiveViewport::FActiveViewport

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 242 · function

```
MediaProfilePlaybackManager::FActiveViewport::FActiveViewport(UMediaOutput * InMediaOutput,const FMediaCaptureOptions & InCaptureOptions)
```

AST · строки 242–296

```
243 Инициализирует — : MediaOutput(InMediaOutput)
245 Записывает в Viewport значение FindActiveViewport()
247 Ветка препроцессора — #if WITH_EDITOR
248   Если (!Viewport.IsValid())
250     Если (TSharedPtr<IAssetViewport> ActiveViewportInterface = FindActiveViewportInterface())
252       Записывает в ViewportInterface значение ActiveViewportInterface
254       Объявляет — FEditorViewportClient& ViewportClient = ActiveViewportInterface->GetAssetViewportClient();
257       Записывает в CachedViewportFlags.bRealTime значение ViewportClient.IsRealtime()
258       Записывает в CachedViewportFlags.bSetListenerPosition значение ViewportClient.bSetListenerPosition
259       Записывает в CachedViewportFlags.bDrawAxes значение ViewportClient.bDrawAxes
260       Записывает в CachedViewportFlags.bAllowCinematicControl значение ViewportClient.AllowsCinematicControl()
261       Записывает в CachedViewportFlags.bDrawAlphaBlendedCheckerboard значение ViewportClient.ChannelMaskParams.bDrawAlphaBlendedCheckerboard
262       Записывает в CachedViewportFlags.VisibilityDelegate значение ViewportClient.VisibilityDelegate
264       Вызывает ViewportClient.SetRealtime(true)
265       Записывает в ViewportClient.bSetListenerPosition значение false
266       Записывает в ViewportClient.bDrawAxes значение false
267       Вызывает ViewportClient.SetAllowCinematicControl(false)
268       Записывает в ViewportClient.ChannelMaskParams.bDrawAlphaBlendedCheckerboard значение false
269       Вызывает ViewportClient.VisibilityDelegate.BindLambda([] { return true; })
271       Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
272       Вызывает LevelEditorModule.OnGetVisualizeCheckerboardEnabled().BindLambda([] { return false; })
274       Если (InCaptureOptions.ResizeMethod == EMediaCaptureResizeMethod::ResizeSource)
276         Если (TSharedPtr<FSceneViewport> LevelViewport = ActiveViewportInterface->GetSharedActiveViewport())
278           Если (LevelViewport->HasFixedSize())
280             Записывает в CachedViewportFlags.ViewportSize значение LevelViewport->GetSize()
283           Объявляет — FIntPoint TargetSize = MediaOutput->GetRequestedSize();
284           Если (TargetSize == UMediaOutput::RequestCaptureSourceSize)
286             Записывает в TargetSize значение FIntPoint(1920, 1080)
289           Вызывает LevelViewport->SetFixedViewportSize(TargetSize.X, TargetSize.Y)
290           Вызывает LevelViewport->InvalidateHitProxy()
```

<a id="sym-459173"></a>

## MediaProfilePlaybackManager::FActiveViewport::FActiveViewport::__anonde782a930202

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 269 · function

```
MediaProfilePlaybackManager::FActiveViewport::FActiveViewport::__anonde782a930202
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — []
269 Возвращает true
```

<a id="sym-459174"></a>

## MediaProfilePlaybackManager::FActiveViewport::FActiveViewport::__anonde782a930302

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 272 · function

```
MediaProfilePlaybackManager::FActiveViewport::FActiveViewport::__anonde782a930302
```

Лямбда AST · строки 272–272

```
272 Захват лямбды — []
272 Возвращает false
```

<a id="sym-459175"></a>

## MediaProfilePlaybackManager::FActiveViewport::~FActiveViewport

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 298 · function

```
MediaProfilePlaybackManager::FActiveViewport::~FActiveViewport()
```

AST · строки 298–323

```
300 Ветка препроцессора — #if WITH_EDITOR
301   Если (TSharedPtr<IAssetViewport> PinnedViewportInterface = ViewportInterface.Pin())
303     Объявляет — FEditorViewportClient& ViewportClient = PinnedViewportInterface->GetAssetViewportClient();
306     Вызывает ViewportClient.SetRealtime(CachedViewportFlags.bRealTime)
307     Записывает в ViewportClient.bSetListenerPosition значение CachedViewportFlags.bSetListenerPosition
308     Записывает в ViewportClient.bDrawAxes значение CachedViewportFlags.bDrawAxes
309     Вызывает ViewportClient.SetAllowCinematicControl(CachedViewportFlags.bAllowCinematicControl)
310     Записывает в ViewportClient.ChannelMaskParams.bDrawAlphaBlendedCheckerboard значение CachedViewportFlags.bDrawAlphaBlendedCheckerboard
311     Записывает в ViewportClient.VisibilityDelegate значение CachedViewportFlags.VisibilityDelegate
313     Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
314     Вызывает LevelEditorModule.OnGetVisualizeCheckerboardEnabled().Unbind()
316     Если (TSharedPtr<FSceneViewport> LevelViewport = PinnedViewportInterface->GetSharedActiveViewport())
318       Вызывает LevelViewport->SetFixedViewportSize(CachedViewportFlags.ViewportSize.X, CachedViewportFlags.ViewportSize.Y)
319       Вызывает LevelViewport->InvalidateHitProxy()
```

<a id="sym-459176"></a>

## MediaProfilePlaybackManager::FActiveViewport::GetSceneViewport

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 325 · function

```
TSharedPtr<FSceneViewport> MediaProfilePlaybackManager::FActiveViewport::GetSceneViewport() const
```

AST · строки 325–340

```
327 Если (TSharedPtr<FSceneViewport> PinnedActiveViewport = Viewport.Pin())
329   Возвращает PinnedActiveViewport
332 Ветка препроцессора — #if WITH_EDITOR
333   Если (TSharedPtr<IAssetViewport> PinnedViewportInterface = ViewportInterface.Pin())
335     Возвращает PinnedViewportInterface->GetSharedActiveViewport()
339 Возвращает nullptr
```

<a id="sym-459177"></a>

## MediaProfilePlaybackManager::FMediaTextureCapture::FMediaTextureCapture

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 372 · function

```
MediaProfilePlaybackManager::FMediaTextureCapture::FMediaTextureCapture(UMediaOutput * InMediaOutput)
```

AST · строки 372–374

```
373 Инициализирует — : MediaOutput(InMediaOutput)
374 Пустое тело функции.
```

<a id="sym-459178"></a>

## MediaProfilePlaybackManager::FMediaTextureCapture::UpdateMediaTexture

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 377 · function

```
void MediaProfilePlaybackManager::FMediaTextureCapture::UpdateMediaTexture(UMediaTexture * InMediaTexture,const FMediaCaptureOptions & InCaptureOptions,const FMediaCaptureTransform & InCaptureTransform,bool bInAutoRestartCapture)
```

AST · строки 377–388

```
379 Записывает в MediaTexture значение InMediaTexture
380 Записывает в CaptureOptions значение InCaptureOptions
381 Записывает в CaptureTransform значение InCaptureTransform
382 Записывает в bAutoRestartCapture значение bInAutoRestartCapture
384 Если (MediaTexture.IsValid())
386   Записывает в LastMediaTextureSize значение FIntPoint(MediaTexture->GetWidth(), MediaTexture->GetHeight())
```

<a id="sym-459179"></a>

## MediaProfilePlaybackManager::FMediaTextureCapture::NeedsCaptureRestart

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 391 · function

```
bool MediaProfilePlaybackManager::FMediaTextureCapture::NeedsCaptureRestart()
```

AST · строки 391–402

```
393 Если (!MediaOutput.IsValid() || !MediaTexture.IsValid())
395   Возвращает false
398 Объявляет — const FIntPoint MediaTextureSize = FIntPoint(MediaTexture->GetWidth(), MediaTexture->GetHeight());
399 Объявляет — const bool bTextureSizeChanged = MediaTextureSize != LastMediaTextureSize;
400 Записывает в LastMediaTextureSize значение MediaTextureSize
401 Возвращает bTextureSizeChanged && bAutoRestartCapture
```

<a id="sym-459180"></a>

## MediaProfilePlaybackManager::IsActiveViewportCaptureAllowed

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 424 · function

```
bool MediaProfilePlaybackManager::IsActiveViewportCaptureAllowed()
```

AST · строки 424–435

```
426 Объявляет — static TOptional<bool> bAllowActiveViewportCapture;
427 Если (!bAllowActiveViewportCapture.IsSet())
430   Объявляет — bool bConfigValue = true;
431   Вызывает GConfig->GetBool(TEXT("MediaProfile"), TEXT("bAllowActiveViewportCapture"), bConfigValue, GEngineIni)
432   Записывает в bAllowActiveViewportCapture значение bConfigValue
434 Возвращает bAllowActiveViewportCapture.Get(true)
```

<a id="sym-459181"></a>

## MediaProfilePlaybackManager::IsManagedViewportCaptureAllowed

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 437 · function

```
bool MediaProfilePlaybackManager::IsManagedViewportCaptureAllowed()
```

AST · строки 437–448

```
439 Объявляет — static TOptional<bool> bAllowManagedViewportCapture;
440 Если (!bAllowManagedViewportCapture.IsSet())
443   Объявляет — bool bConfigValue = true;
444   Вызывает GConfig->GetBool(TEXT("MediaProfile"), TEXT("bAllowManagedViewportCapture"), bConfigValue, GEngineIni)
445   Записывает в bAllowManagedViewportCapture значение bConfigValue
447 Возвращает bAllowManagedViewportCapture.Get(true)
```

<a id="sym-459182"></a>

## UMediaProfilePlaybackManager::UMediaProfilePlaybackManager

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 450 · function

```
UMediaProfilePlaybackManager::UMediaProfilePlaybackManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 450–478

```
451 Инициализирует — : Super(ObjectInitializer)
453 Объявляет — constexpr int32 NumMediaTextures = 16;
454 Цикл — for (int32 TextureIndex = 1; TextureIndex <= NumMediaTextures; ++TextureIndex)
456   Объявляет — const FString IndexStr = TextureIndex > 9 ? FString::FromInt(TextureIndex) : TEXT("0") + FString::FromInt(TextureIndex);
457   Объявляет — const FString TextureAssetName = FString::Format(TEXT("{0}_{1}"), { MediaProfilePlaybackManager::DefaultMediaTextureName, IndexStr });
461   Объявляет — const FString Path = FString::Format(TEXT("{0}/{1}.{1}"), { MediaProfilePlaybackManager::DefaultMediaTexturesPath, TextureAssetName });
465   Вызывает MediaSourceTextures.Add(TSoftObjectPtr<UMediaTexture>(FSoftObjectPath(Path)))
470 Ветка препроцессора — #if WITH_EDITOR
471   Если (GEditor && !IsTemplate())
473     Вызывает GEditor->OnEditorClose().AddUObject(this, &UMediaProfilePlaybackManager::Cleanup)
475   Ветка препроцессора — #else
476     Вызывает FCoreDelegates::OnEnginePreExit.AddUObject(this, &UMediaProfilePlaybackManager::Cleanup)
```

<a id="sym-459183"></a>

## UMediaProfilePlaybackManager::~UMediaProfilePlaybackManager

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 480 · function

```
UMediaProfilePlaybackManager::~UMediaProfilePlaybackManager()
```

AST · строки 480–490

```
482 Ветка препроцессора — #if WITH_EDITOR
483   Если (GEditor && !IsTemplate())
485     Вызывает GEditor->OnEditorClose().RemoveAll(this)
487   Ветка препроцессора — #else
488     Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
```

<a id="sym-459184"></a>

## UMediaProfilePlaybackManager::Tick

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 492 · function

```
void UMediaProfilePlaybackManager::Tick(float DeltaTime)
```

AST · строки 492–519

```
494 Объявляет — using namespace MediaProfilePlaybackManager;
496 Объявляет — TArray<TSharedPtr<FMediaTextureCapture>> ChangedMediaTextures;
497 Перебор — for (TSharedPtr<FMediaTextureCapture>& MediaTextureCapture : MediaTextureCaptures)
499   Если (!MediaTextureCapture.IsValid())
501     Переходит к следующей итерации — continue;
504   Если (MediaTextureCapture->NeedsCaptureRestart())
506     Вызывает ChangedMediaTextures.Add(MediaTextureCapture)
510 Перебор — for (TSharedPtr<FMediaTextureCapture>& ChangedMediaTexture : ChangedMediaTextures)
512   Вызывает RestartMediaTextureOutput( ChangedMediaTexture->MediaOutput.Get(), ChangedMediaTexture->MediaTexture.Get(), ChangedMediaTexture->CaptureOptions, ChangedMediaTexture->CaptureTransform, ChangedMediaTexture->bAutoRestartCapture)
```

<a id="sym-459185"></a>

## UMediaProfilePlaybackManager::GetTickableTickType

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 521 · function

```
ETickableTickType UMediaProfilePlaybackManager::GetTickableTickType() const
```

AST · строки 521–524

```
523 Возвращает HasAnyFlags(RF_ClassDefaultObject) ? ETickableTickType::Never : ETickableTickType::Conditional
```

<a id="sym-459186"></a>

## UMediaProfilePlaybackManager::IsTickable

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 526 · function

```
bool UMediaProfilePlaybackManager::IsTickable() const
```

AST · строки 526–531

```
530 Возвращает !MediaTextureCaptures.IsEmpty()
```

<a id="sym-459187"></a>

## UMediaProfilePlaybackManager::GetTickableGameObjectWorld

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 533 · function

```
UWorld * UMediaProfilePlaybackManager::GetTickableGameObjectWorld() const
```

Возвращает результат GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–536

```
535 Возвращает GetWorld()
```

<a id="sym-459188"></a>

## UMediaProfilePlaybackManager::GetStatId

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 538 · function

```
TStatId UMediaProfilePlaybackManager::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UMediaProfilePlaybackManager, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 538–541

```
540 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UMediaProfilePlaybackManager, STATGROUP_Tickables)
```

<a id="sym-459189"></a>

## UMediaProfilePlaybackManager::GetSourceMediaTextureFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 543 · function

```
UMediaTexture * UMediaProfilePlaybackManager::GetSourceMediaTextureFromIndex(int32 InMediaSourceIndex) const
```

AST · строки 543–562

```
545 Если (!MediaSourceTextures.IsValidIndex(InMediaSourceIndex))
547   Возвращает nullptr
550 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
551 Если (!MediaProfile)
553   Возвращает nullptr
556 Если (InMediaSourceIndex >= MediaProfile->NumMediaSources())
558   Возвращает nullptr
561 Возвращает GIsRunning ? MediaSourceTextures[InMediaSourceIndex].LoadSynchronous() : nullptr
```

<a id="sym-459190"></a>

## UMediaProfilePlaybackManager::GetSourceMediaTexture

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 564 · function

```
UMediaTexture * UMediaProfilePlaybackManager::GetSourceMediaTexture(UMediaSource * InMediaSource) const
```

AST · строки 564–574

```
566 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
567 Если (!MediaProfile)
569   Возвращает nullptr
572 Объявляет — int32 MediaSourceIndex = MediaProfile->FindMediaSourceIndex(InMediaSource);
573 Возвращает GetSourceMediaTextureFromIndex(MediaSourceIndex)
```

<a id="sym-459191"></a>

## UMediaProfilePlaybackManager::IsValidSourceMediaTexture

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 576 · function

```
bool UMediaProfilePlaybackManager::IsValidSourceMediaTexture(UMediaTexture * InMediaTexture,int32 & OutMediaSourceIndex) const
```

AST · строки 576–597

```
578 Записывает в OutMediaSourceIndex значение INDEX_NONE
580 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
581 Если (!MediaProfile)
583   Возвращает false
586 Объявляет — int32 MediaSourceIndex;
587 Если (MediaSourceTextures.Find(InMediaTexture, MediaSourceIndex))
589   Если (MediaProfile->NumMediaSources() > MediaSourceIndex)
591     Записывает в OutMediaSourceIndex значение MediaSourceIndex
592     Возвращает true
596 Возвращает false
```

<a id="sym-459192"></a>

## UMediaProfilePlaybackManager::OpenSourceFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 599 · function

```
UMediaTexture * UMediaProfilePlaybackManager::OpenSourceFromIndex(int32 InMediaSourceIndex,void * InConsumer)
```

AST · строки 599–655

```
601 Если (!MediaSourceTextures.IsValidIndex(InMediaSourceIndex))
603   Возвращает nullptr
606 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
607 Если (!MediaProfile)
609   Возвращает nullptr
612 Если (InMediaSourceIndex < 0 || InMediaSourceIndex >= MediaProfile->NumMediaSources())
614   Возвращает nullptr
617 Объявляет — UMediaTexture* MediaTexture = GetSourceMediaTextureFromIndex(InMediaSourceIndex);
618 Если (!MediaTexture)
620   Возвращает nullptr
623 Объявляет — UMediaSource* MediaSource = MediaProfile->GetMediaSource(InMediaSourceIndex);
624 Если (!MediaSource)
626   Возвращает nullptr
629 Объявляет — UMediaPlayer* MediaSourcePlayer = FindOrCreateMediaPlayerForIndex(InMediaSourceIndex);
631 Вызывает MediaTexture->SetMediaPlayer(MediaSourcePlayer)
633 Если (!MediaSourcePlayer->IsClosed())
636   Если (MediaSourcePlayer->GetUrl() == MediaSource->GetUrl())
638     Вызывает RegisterMediaSourceConsumer(MediaSourcePlayer, InConsumer)
639     Возвращает MediaTexture
643 Объявляет — FMediaPlayerOptions Options;
644 Записывает в Options.PlayOnOpen значение EMediaPlayerOptionBooleanOverride::Enabled
645 Записывает в Options.Loop значение EMediaPlayerOptionBooleanOverride::Enabled
647 Если (MediaSourcePlayer->OpenSourceWithOptions(MediaSource, Options))
649   Вызывает RegisterMediaSourceConsumer(MediaSourcePlayer, InConsumer)
650   Возвращает MediaTexture
654 Возвращает nullptr
```

<a id="sym-459193"></a>

## UMediaProfilePlaybackManager::OpenSource

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 657 · function

```
UMediaTexture * UMediaProfilePlaybackManager::OpenSource(UMediaSource * InMediaSource,void * InConsumer)
```

AST · строки 657–667

```
659 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
660 Если (!MediaProfile)
662   Возвращает nullptr
665 Объявляет — int32 MediaSourceIndex = MediaProfile->FindMediaSourceIndex(InMediaSource);
666 Возвращает OpenSourceFromIndex(MediaSourceIndex, InConsumer)
```

<a id="sym-459194"></a>

## UMediaProfilePlaybackManager::IsSourceOpenFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 669 · function

```
bool UMediaProfilePlaybackManager::IsSourceOpenFromIndex(int32 InMediaSourceIndex,void * InConsumer) const
```

AST · строки 669–707

```
671 Если (!MediaSourceTextures.IsValidIndex(InMediaSourceIndex))
673   Возвращает false
676 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
677 Если (!MediaProfile)
679   Возвращает false
682 Если (InMediaSourceIndex < 0 || InMediaSourceIndex >= MediaProfile->NumMediaSources())
684   Возвращает false
687 Если (!MediaSourcePlayers.Contains(InMediaSourceIndex))
689   Возвращает false
692 Объявляет — const TObjectPtr<UMediaPlayer>& MediaPlayer = MediaSourcePlayers[InMediaSourceIndex];
693 Если (!MediaPlayer->GetPlayerFacade()->GetPlayer().IsValid())
695   Возвращает false
698 Объявляет — const bool bIsOpen = !MediaPlayer->IsClosed();
700 Если (InConsumer != nullptr)
702   Объявляет — const bool bHasConsumer = SourceConsumers.Contains(MediaPlayer) && SourceConsumers[MediaPlayer].Contains(InConsumer);
703   Возвращает bIsOpen && bHasConsumer
706 Возвращает bIsOpen
```

<a id="sym-459195"></a>

## UMediaProfilePlaybackManager::IsSourceOpen

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 709 · function

```
bool UMediaProfilePlaybackManager::IsSourceOpen(UMediaSource * InMediaSource,void * InConsumer) const
```

AST · строки 709–719

```
711 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
712 Если (!MediaProfile)
714   Возвращает false
717 Объявляет — int32 MediaSourceIndex = MediaProfile->FindMediaSourceIndex(InMediaSource);
718 Возвращает IsSourceOpenFromIndex(MediaSourceIndex, InConsumer)
```

<a id="sym-459196"></a>

## UMediaProfilePlaybackManager::CloseSourceFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 721 · function

```
void UMediaProfilePlaybackManager::CloseSourceFromIndex(int32 InMediaSourceIndex,const FCloseSourceArgs & InArgs)
```

AST · строки 721–746

```
723 Если (!MediaSourcePlayers.Contains(InMediaSourceIndex))
725   Завершает вызов без значения
728 Объявляет — UMediaPlayer* MediaPlayer = MediaSourcePlayers[InMediaSourceIndex];
729 Вызывает UnregisterMediaSourceConsumer(MediaPlayer, InArgs.Consumer)
731 Объявляет — const bool bStillHasConsumers = GetMediaSourceConsumerCount(MediaPlayer) > 0;
732 Если ((!bStillHasConsumers && !InArgs.bSoftClose) || InArgs.bForceClose)
734   Вызывает MediaPlayer->Close()
735   Если (UMediaTexture* MediaTexture = GetSourceMediaTextureFromIndex(InMediaSourceIndex))
737     Вызывает MediaTexture->SetMediaPlayer(nullptr)
740   Если (InArgs.bDestroyMediaPlayer)
742     Вызывает SourceConsumers.Remove(MediaSourcePlayers[InMediaSourceIndex])
743     Вызывает MediaSourcePlayers.Remove(InMediaSourceIndex)
```

<a id="sym-459197"></a>

## UMediaProfilePlaybackManager::CloseSource

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 748 · function

```
void UMediaProfilePlaybackManager::CloseSource(UMediaSource * InMediaSource,const FCloseSourceArgs & InArgs)
```

AST · строки 748–758

```
750 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
751 Если (!MediaProfile)
753   Завершает вызов без значения
756 Объявляет — int32 MediaSourceIndex = MediaProfile->FindMediaSourceIndex(InMediaSource);
757 Вызывает CloseSourceFromIndex(MediaSourceIndex, InArgs)
```

<a id="sym-459198"></a>

## UMediaProfilePlaybackManager::CloseSourcesForConsumer

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 760 · function

```
void UMediaProfilePlaybackManager::CloseSourcesForConsumer(const FCloseSourceArgs & InArgs)
```

AST · строки 760–778

```
762 Объявляет — TArray<TObjectPtr<UMediaPlayer>> MediaPlayersUsedByConsumer;
763 Перебор — for (const TPair<TObjectPtr<UMediaPlayer>, TSet<void*>>& Pair : SourceConsumers)
765   Если (Pair.Value.Contains(InArgs.Consumer))
767     Вызывает MediaPlayersUsedByConsumer.Add(Pair.Key)
771 Перебор — for (const TObjectPtr<UMediaPlayer>& MediaPlayer : MediaPlayersUsedByConsumer)
773   Если (const int32* MediaSourceIndex = MediaSourcePlayers.FindKey(MediaPlayer))
775     Вызывает CloseSourceFromIndex(*MediaSourceIndex, InArgs)
```

<a id="sym-459199"></a>

## UMediaProfilePlaybackManager::GetOrCreateManagedViewportFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 780 · function

```
TSharedPtr<FViewportClient> UMediaProfilePlaybackManager::GetOrCreateManagedViewportFromIndex(int32 InMediaOutputIndex,EViewModeIndex InViewMode,void * Consumer)
```

AST · строки 780–834

```
782 Объявляет — using namespace MediaProfilePlaybackManager;
784 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
785 Если (!MediaProfile)
787   Возвращает nullptr
790 Объявляет — UMediaOutput* MediaOutput = MediaProfile->GetMediaOutput(InMediaOutputIndex);
791 Если (!IsValid(MediaOutput))
793   Возвращает nullptr
796 Если (!IsManagedViewportCaptureAllowed())
798   Возвращает nullptr
801 Объявляет — int32 ExistingViewportIndex = ManagedOutputViewports.IndexOfByPredicate([MediaOutput](const TSharedPtr<FManagedViewport>& InManagedViewport) { return InManagedViewport->MediaOutput == MediaOutput; });
806 Если (ExistingViewportIndex != INDEX_NONE)
808   Если (Consumer != nullptr)
810     Вызывает ManagedOutputViewports[ExistingViewportIndex]->Consumers.Add(Consumer)
813   Возвращает ManagedOutputViewports[ExistingViewportIndex]->ViewportClient->AsViewportClient()
816 Ветка препроцессора — #if WITH_EDITOR
817   Если (ManagedOutputViewports.IsEmpty())
819     Вызывает FEditorDelegates::PostPIEStarted.AddUObject(this, &UMediaProfilePlaybackManager::OnPostPIEStarted)
820     Вызывает FEditorDelegates::PrePIEEnded.AddUObject(this, &UMediaProfilePlaybackManager::OnPrePIEEnded)
824 Объявляет — TSharedPtr<FManagedViewport> NewManagedViewport = CreateManagedViewport(MediaOutput, InViewMode);
826 Если (Consumer != nullptr)
828   Вызывает NewManagedViewport->Consumers.Add(Consumer)
831 Вызывает ManagedOutputViewports.Add(NewManagedViewport)
833 Возвращает NewManagedViewport->ViewportClient->AsViewportClient()
```

<a id="sym-459200"></a>

## UMediaProfilePlaybackManager::GetOrCreateManagedViewportFromIndex::__anonde782a930502

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 802 · function

```
UMediaProfilePlaybackManager::GetOrCreateManagedViewportFromIndex::__anonde782a930502(const TSharedPtr<FManagedViewport>& InManagedViewport)
```

Лямбда AST · строки 802–804

```
801 Захват лямбды — [MediaOutput]
803 Возвращает InManagedViewport->MediaOutput == MediaOutput
```

<a id="sym-459201"></a>

## UMediaProfilePlaybackManager::GetOrCreateManagedViewport

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 836 · function

```
TSharedPtr<FViewportClient> UMediaProfilePlaybackManager::GetOrCreateManagedViewport(UMediaOutput * InMediaOutput,EViewModeIndex InViewMode,void * Consumer)
```

AST · строки 836–846

```
838 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
839 Если (!MediaProfile)
841   Возвращает nullptr
844 Объявляет — int32 MediaOutputIndex = MediaProfile->FindMediaOutputIndex(InMediaOutput);
845 Возвращает GetOrCreateManagedViewportFromIndex(MediaOutputIndex, InViewMode, Consumer)
```

<a id="sym-459202"></a>

## UMediaProfilePlaybackManager::ReleaseManagedViewportFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 848 · function

```
void UMediaProfilePlaybackManager::ReleaseManagedViewportFromIndex(int32 InMediaOutputIndex,void * Consumer)
```

AST · строки 848–885

```
850 Объявляет — using namespace MediaProfilePlaybackManager;
852 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
853 Если (!MediaProfile)
855   Завершает вызов без значения
858 Объявляет — UMediaOutput* MediaOutput = MediaProfile->GetMediaOutput(InMediaOutputIndex);
859 Если (!IsValid(MediaOutput))
861   Завершает вызов без значения
864 Объявляет — int32 ExistingViewportIndex = ManagedOutputViewports.IndexOfByPredicate([MediaOutput](const TSharedPtr<FManagedViewport>& InManagedViewport) { return InManagedViewport->MediaOutput == MediaOutput; });
869 Если (ExistingViewportIndex != INDEX_NONE)
871   Вызывает ManagedOutputViewports[ExistingViewportIndex]->Consumers.Remove(Consumer)
872   Если (ManagedOutputViewports[ExistingViewportIndex]->Consumers.IsEmpty() && !IsOutputCapturingFromIndex(InMediaOutputIndex))
874     Вызывает ManagedOutputViewports.RemoveAt(ExistingViewportIndex)
876     Ветка препроцессора — #if WITH_EDITOR
877       Если (ManagedOutputViewports.IsEmpty())
879         Вызывает FEditorDelegates::PostPIEStarted.RemoveAll(this)
880         Вызывает FEditorDelegates::PrePIEEnded.RemoveAll(this)
```

<a id="sym-459203"></a>

## UMediaProfilePlaybackManager::ReleaseManagedViewportFromIndex::__anonde782a930602

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 865 · function

```
UMediaProfilePlaybackManager::ReleaseManagedViewportFromIndex::__anonde782a930602(const TSharedPtr<FManagedViewport>& InManagedViewport)
```

Лямбда AST · строки 865–867

```
864 Захват лямбды — [MediaOutput]
866 Возвращает InManagedViewport->MediaOutput == MediaOutput
```

<a id="sym-459204"></a>

## UMediaProfilePlaybackManager::ReleaseManagedViewport

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 887 · function

```
void UMediaProfilePlaybackManager::ReleaseManagedViewport(UMediaOutput * InMediaOutput,void * Consumer)
```

AST · строки 887–897

```
889 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
890 Если (!MediaProfile)
892   Завершает вызов без значения
895 Объявляет — int32 MediaOutputIndex = MediaProfile->FindMediaOutputIndex(InMediaOutput);
896 Возвращает ReleaseManagedViewportFromIndex(MediaOutputIndex, Consumer)
```

<a id="sym-459205"></a>

## UMediaProfilePlaybackManager::OpenManagedViewportOutputFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 899 · function

```
UMediaCapture * UMediaProfilePlaybackManager::OpenManagedViewportOutputFromIndex(int32 InMediaOutputIndex,const FMediaCaptureOptions & InCaptureOptions,bool bAutoRestartCapture)
```

AST · строки 899–961

```
901 Объявляет — using namespace MediaProfilePlaybackManager;
903 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
904 Если (!MediaProfile)
906   Возвращает nullptr
909 Объявляет — UMediaOutput* MediaOutput = MediaProfile->GetMediaOutput(InMediaOutputIndex);
910 Если (!IsValid(MediaOutput))
912   Возвращает nullptr
915 Если (!IsManagedViewportCaptureAllowed())
917   Возвращает nullptr
920 Объявляет — int32 ManagedViewportIndex = ManagedOutputViewports.IndexOfByPredicate([MediaOutput](const TSharedPtr<FManagedViewport>& InManagedViewport) { return InManagedViewport->MediaOutput == MediaOutput; });
925 Если (ManagedViewportIndex == INDEX_NONE)
927   Вызывает checkf(false, TEXT("A managed viewport must have been registered prior to attempting the capture"))
928   Возвращает nullptr
931 Объявляет — UMediaCapture* MediaCapture = FindOrCreateMediaCaptureForIndex(InMediaOutputIndex);
932 Если (!IsValid(MediaCapture))
934   Возвращает nullptr
938 Объявляет — EMediaCaptureState CaptureState = MediaCapture->GetState();
939 Если (CaptureState == EMediaCaptureState::Capturing || CaptureState == EMediaCaptureState::Preparing)
941   Возвращает MediaCapture
942 Операция — ;
944 Если (MediaCapture->CaptureSceneViewport(ManagedOutputViewports[ManagedViewportIndex]->Viewport, InCaptureOptions))
946   Ветка препроцессора — #if WITH_EDITOR
947     Если (bAutoRestartCapture)
949       Вызывает MediaOutput->OnOutputModified().AddUObject(this, &UMediaProfilePlaybackManager::RestartManagedViewportOutput, InCaptureOptions, bAutoRestartCapture)
953   Возвращает MediaCapture
957 Вызывает CapturesWithError.Add(MediaCapture)
958 Вызывает CleanUpCaptureResources(MediaOutput)
960 Возвращает MediaCapture
```

<a id="sym-459206"></a>

## UMediaProfilePlaybackManager::OpenManagedViewportOutputFromIndex::__anonde782a930702

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 921 · function

```
UMediaProfilePlaybackManager::OpenManagedViewportOutputFromIndex::__anonde782a930702(const TSharedPtr<FManagedViewport>& InManagedViewport)
```

Лямбда AST · строки 921–923

```
920 Захват лямбды — [MediaOutput]
922 Возвращает InManagedViewport->MediaOutput == MediaOutput
```

<a id="sym-459207"></a>

## UMediaProfilePlaybackManager::OpenManagedViewportOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 963 · function

```
UMediaCapture * UMediaProfilePlaybackManager::OpenManagedViewportOutput(UMediaOutput * InMediaOutput,const FMediaCaptureOptions & InCaptureOptions,bool bAutoRestartCapture)
```

AST · строки 963–973

```
965 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
966 Если (!MediaProfile)
968   Возвращает nullptr
971 Объявляет — int32 MediaOutputIndex = MediaProfile->FindMediaOutputIndex(InMediaOutput);
972 Возвращает OpenManagedViewportOutputFromIndex(MediaOutputIndex, InCaptureOptions, bAutoRestartCapture)
```

<a id="sym-459208"></a>

## UMediaProfilePlaybackManager::GetActiveViewportFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 975 · function

```
TSharedPtr<FSceneViewport> UMediaProfilePlaybackManager::GetActiveViewportFromIndex(int32 InMediaOutputIndex) const
```

AST · строки 975–1021

```
977 Объявляет — using namespace MediaProfilePlaybackManager;
979 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
980 Если (!MediaProfile)
982   Возвращает nullptr
985 Объявляет — UMediaOutput* MediaOutput = MediaProfile->GetMediaOutput(InMediaOutputIndex);
986 Если (!IsValid(MediaOutput))
988   Возвращает nullptr
991 Если (!IsActiveViewportCaptureAllowed())
993   Возвращает nullptr
997 Объявляет — int32 ActiveViewportIndex = ActiveOutputViewports.IndexOfByPredicate([MediaOutput](const TSharedPtr<FActiveViewport>& InViewport) { return InViewport->MediaOutput == MediaOutput; });
1002 Если (ActiveViewportIndex != INDEX_NONE)
1004   Возвращает ActiveOutputViewports[ActiveViewportIndex]->GetSceneViewport()
1008 Если (TSharedPtr<FSceneViewport> ActiveViewport = FindActiveViewport())
1010   Возвращает ActiveViewport
1013 Ветка препроцессора — #if WITH_EDITOR
1014   Если (TSharedPtr<IAssetViewport> ActiveViewportInterface = FindActiveViewportInterface())
1016     Возвращает ActiveViewportInterface->GetSharedActiveViewport()
1020 Возвращает nullptr
```

<a id="sym-459209"></a>

## UMediaProfilePlaybackManager::GetActiveViewportFromIndex::__anonde782a930802

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 998 · function

```
UMediaProfilePlaybackManager::GetActiveViewportFromIndex::__anonde782a930802(const TSharedPtr<FActiveViewport>& InViewport)
```

Лямбда AST · строки 998–1000

```
997 Захват лямбды — [MediaOutput]
999 Возвращает InViewport->MediaOutput == MediaOutput
```

<a id="sym-459210"></a>

## UMediaProfilePlaybackManager::GetActiveViewport

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1023 · function

```
TSharedPtr<FSceneViewport> UMediaProfilePlaybackManager::GetActiveViewport(UMediaOutput * InMediaOutput) const
```

AST · строки 1023–1033

```
1025 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
1026 Если (!MediaProfile)
1028   Возвращает nullptr
1031 Объявляет — int32 MediaOutputIndex = MediaProfile->FindMediaOutputIndex(InMediaOutput);
1032 Возвращает GetActiveViewportFromIndex(MediaOutputIndex)
```

<a id="sym-459211"></a>

## UMediaProfilePlaybackManager::OpenActiveViewportOutputFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1035 · function

```
UMediaCapture * UMediaProfilePlaybackManager::OpenActiveViewportOutputFromIndex(int32 InMediaOutputIndex,const FMediaCaptureOptions & InCaptureOptions,bool bAutoRestartCapture)
```

AST · строки 1035–1107

```
1037 Объявляет — using namespace MediaProfilePlaybackManager;
1039 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
1040 Если (!MediaProfile)
1042   Возвращает nullptr
1045 Объявляет — UMediaOutput* MediaOutput = MediaProfile->GetMediaOutput(InMediaOutputIndex);
1046 Если (!IsValid(MediaOutput))
1048   Возвращает nullptr
1051 Если (!IsActiveViewportCaptureAllowed())
1053   Возвращает nullptr
1056 Объявляет — UMediaCapture* MediaCapture = FindOrCreateMediaCaptureForIndex(InMediaOutputIndex);
1057 Если (!IsValid(MediaCapture))
1059   Возвращает nullptr
1063 Объявляет — EMediaCaptureState CaptureState = MediaCapture->GetState();
1064 Если (CaptureState != EMediaCaptureState::Stopped && CaptureState != EMediaCaptureState::StopRequested && CaptureState != EMediaCaptureState::Error)
1066   Возвращает MediaCapture
1067 Операция — ;
1069 Объявляет — int32 ActiveViewportIndex = ActiveOutputViewports.IndexOfByPredicate([MediaOutput](const TSharedPtr<FActiveViewport>& InViewport) { return InViewport->MediaOutput == MediaOutput; });
1074 Если (ActiveViewportIndex == INDEX_NONE)
1076   Ветка препроцессора — #if WITH_EDITOR
1077     Если (ActiveOutputViewports.IsEmpty())
1079       Если (GEditor)
1081         Вызывает GEditor->OnLevelViewportClientListChanged().AddUObject(this, &UMediaProfilePlaybackManager::OnLevelViewportClientListChanged)
1086   Записывает в ActiveViewportIndex значение ActiveOutputViewports.Add(MakeShared<FActiveViewport>(MediaOutput, InCaptureOptions))
1089 Объявляет — TSharedPtr<FSceneViewport> ActiveViewport = ActiveOutputViewports[ActiveViewportIndex]->GetSceneViewport();
1090 Если (MediaCapture->CaptureSceneViewport(ActiveViewport, InCaptureOptions))
1092   Ветка препроцессора — #if WITH_EDITOR
1093     Если (bAutoRestartCapture)
1095       Вызывает MediaOutput->OnOutputModified().AddUObject(this, &UMediaProfilePlaybackManager::RestartActiveViewportOutput, InCaptureOptions, bAutoRestartCapture)
1099   Возвращает MediaCapture
1103 Вызывает CapturesWithError.Add(MediaCapture)
1104 Вызывает CleanUpCaptureResources(MediaOutput)
1106 Возвращает MediaCapture
```

<a id="sym-459212"></a>

## UMediaProfilePlaybackManager::OpenActiveViewportOutputFromIndex::__anonde782a930902

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1070 · function

```
UMediaProfilePlaybackManager::OpenActiveViewportOutputFromIndex::__anonde782a930902(const TSharedPtr<FActiveViewport>& InViewport)
```

Лямбда AST · строки 1070–1072

```
1069 Захват лямбды — [MediaOutput]
1071 Возвращает InViewport->MediaOutput == MediaOutput
```

<a id="sym-459213"></a>

## UMediaProfilePlaybackManager::OpenActiveViewportOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1109 · function

```
UMediaCapture * UMediaProfilePlaybackManager::OpenActiveViewportOutput(UMediaOutput * InMediaOutput,const FMediaCaptureOptions & InCaptureOptions,bool bAutoRestartCapture)
```

AST · строки 1109–1119

```
1111 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
1112 Если (!MediaProfile)
1114   Возвращает nullptr
1117 Объявляет — int32 MediaOutputIndex = MediaProfile->FindMediaOutputIndex(InMediaOutput);
1118 Возвращает OpenActiveViewportOutputFromIndex(MediaOutputIndex, InCaptureOptions, bAutoRestartCapture)
```

<a id="sym-459214"></a>

## UMediaProfilePlaybackManager::OpenRenderTargetOutputFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1121 · function

```
UMediaCapture * UMediaProfilePlaybackManager::OpenRenderTargetOutputFromIndex(int32 InMediaOutputIndex,UTextureRenderTarget2D * InRenderTarget,const FMediaCaptureOptions & InCaptureOptions,bool bAutoRestartCapture)
```

AST · строки 1121–1165

```
1123 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
1124 Если (!MediaProfile)
1126   Возвращает nullptr
1129 Объявляет — UMediaOutput* MediaOutput = MediaProfile->GetMediaOutput(InMediaOutputIndex);
1130 Если (!IsValid(MediaOutput))
1132   Возвращает nullptr
1135 Объявляет — UMediaCapture* MediaCapture = FindOrCreateMediaCaptureForIndex(InMediaOutputIndex);
1136 Если (!IsValid(MediaCapture))
1138   Возвращает nullptr
1142 Объявляет — EMediaCaptureState CaptureState = MediaCapture->GetState();
1143 Если (CaptureState != EMediaCaptureState::Stopped && CaptureState != EMediaCaptureState::StopRequested && CaptureState != EMediaCaptureState::Error)
1145   Возвращает MediaCapture
1146 Операция — ;
1148 Если (MediaCapture->CaptureTextureRenderTarget2D(InRenderTarget, InCaptureOptions))
1150   Ветка препроцессора — #if WITH_EDITOR
1151     Если (bAutoRestartCapture)
1153       Вызывает MediaOutput->OnOutputModified().AddUObject(this, &UMediaProfilePlaybackManager::RestartRenderTargetOutput, InRenderTarget, InCaptureOptions, bAutoRestartCapture)
1157   Возвращает MediaCapture
1161 Вызывает CapturesWithError.Add(MediaCapture)
1162 Вызывает CleanUpCaptureResources(MediaOutput)
1164 Возвращает MediaCapture
```

<a id="sym-459215"></a>

## UMediaProfilePlaybackManager::OpenRenderTargetOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1167 · function

```
UMediaCapture * UMediaProfilePlaybackManager::OpenRenderTargetOutput(UMediaOutput * InMediaOutput,UTextureRenderTarget2D * InRenderTarget,const FMediaCaptureOptions & InCaptureOptions,bool bAutoRestartCapture)
```

AST · строки 1167–1177

```
1169 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
1170 Если (!MediaProfile)
1172   Возвращает nullptr
1175 Объявляет — int32 MediaOutputIndex = MediaProfile->FindMediaOutputIndex(InMediaOutput);
1176 Возвращает OpenRenderTargetOutputFromIndex(MediaOutputIndex, InRenderTarget, InCaptureOptions, bAutoRestartCapture)
```

<a id="sym-459216"></a>

## UMediaProfilePlaybackManager::OpenMediaTextureOutputFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1179 · function

```
UMediaCapture * UMediaProfilePlaybackManager::OpenMediaTextureOutputFromIndex(int32 InMediaOutputIndex,UMediaTexture * InMediaTexture,const FMediaCaptureOptions & InCaptureOptions,const FMediaCaptureTransform & InTransform,bool bAutoRestartCapture)
```

AST · строки 1179–1235

```
1181 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
1182 Если (!MediaProfile)
1184   Возвращает nullptr
1187 Объявляет — UMediaOutput* MediaOutput = MediaProfile->GetMediaOutput(InMediaOutputIndex);
1188 Если (!MediaOutput)
1190   Возвращает nullptr
1193 Объявляет — UMediaCapture* MediaCapture = FindOrCreateMediaCaptureForIndex(InMediaOutputIndex);
1194 Если (!MediaCapture)
1196   Возвращает nullptr
1200 Объявляет — EMediaCaptureState CaptureState = MediaCapture->GetState();
1201 Если (CaptureState != EMediaCaptureState::Stopped && CaptureState != EMediaCaptureState::StopRequested && CaptureState != EMediaCaptureState::Error)
1203   Возвращает MediaCapture
1204 Операция — ;
1206 Если (MediaCapture->CaptureMediaTexture(InMediaTexture, InCaptureOptions, InTransform.GetRotationValue(true), InTransform.GetScaleValue()))
1208   Объявляет — int32 MediaTextureCaptureIndex = MediaTextureCaptures.IndexOfByPredicate([MediaOutput](const TSharedPtr<MediaProfilePlaybackManager::FMediaTextureCapture>& InOutputMediaTexture) { return InOutputMediaTexture->MediaOutput == MediaOutput; });
1213   Если (MediaTextureCaptureIndex == INDEX_NONE)
1215     Записывает в MediaTextureCaptureIndex значение MediaTextureCaptures.Add(MakeShared<MediaProfilePlaybackManager::FMediaTextureCapture>(MediaOutput))
1218   Вызывает MediaTextureCaptures[MediaTextureCaptureIndex]->UpdateMediaTexture(InMediaTexture, InCaptureOptions, InTransform, bAutoRestartCapture)
1220   Ветка препроцессора — #if WITH_EDITOR
1221     Если (bAutoRestartCapture)
1223       Вызывает MediaOutput->OnOutputModified().AddUObject(this, &UMediaProfilePlaybackManager::RestartMediaTextureOutput, InMediaTexture, InCaptureOptions, InTransform, bAutoRestartCapture)
1227   Возвращает MediaCapture
1231 Вызывает CapturesWithError.Add(MediaCapture)
1232 Вызывает CleanUpCaptureResources(MediaOutput)
1234 Возвращает MediaCapture
```

<a id="sym-459217"></a>

## UMediaProfilePlaybackManager::OpenMediaTextureOutputFromIndex::__anonde782a930a02

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1209 · function

```
UMediaProfilePlaybackManager::OpenMediaTextureOutputFromIndex::__anonde782a930a02(const TSharedPtr<MediaProfilePlaybackManager::FMediaTextureCapture>& InOutputMediaTexture)
```

Лямбда AST · строки 1209–1211

```
1208 Захват лямбды — [MediaOutput]
1210 Возвращает InOutputMediaTexture->MediaOutput == MediaOutput
```

<a id="sym-459218"></a>

## UMediaProfilePlaybackManager::OpenMediaTextureOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1237 · function

```
UMediaCapture * UMediaProfilePlaybackManager::OpenMediaTextureOutput(UMediaOutput * InMediaOutput,UMediaTexture * InMediaTexture,const FMediaCaptureOptions & InCaptureOptions,const FMediaCaptureTransform & InTransform,bool bAutoRestartCapture)
```

AST · строки 1237–1247

```
1239 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
1240 Если (!MediaProfile)
1242   Возвращает nullptr
1245 Объявляет — int32 MediaOutputIndex = MediaProfile->FindMediaOutputIndex(InMediaOutput);
1246 Возвращает OpenMediaTextureOutputFromIndex(MediaOutputIndex, InMediaTexture, InCaptureOptions, InTransform, bAutoRestartCapture)
```

<a id="sym-459219"></a>

## UMediaProfilePlaybackManager::RestartActiveViewportOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1249 · function

```
void UMediaProfilePlaybackManager::RestartActiveViewportOutput(UMediaOutput * InMediaOutput,FMediaCaptureOptions InCaptureOptions,bool bAutoRestartCapture)
```

AST · строки 1249–1262

```
1251 Объявляет — TWeakObjectPtr<UMediaOutput> WeakMediaOutput = InMediaOutput;
1252 Объявляет — auto Callback = [WeakMediaOutput, InCaptureOptions, bAutoRestartCapture](UMediaProfilePlaybackManager* Manager) { TStrongObjectPtr<UMediaOutput> MediaOutput = WeakMediaOutput.Pin(); if (Manager && MediaOutput) { Manager->OpenActiveViewportOutput(MediaOutput.Get(), InCaptureOptions, bAutoRestartCapture); } };
1261 Вызывает QueueRestartCapture(InMediaOutput, Callback)
```

<a id="sym-459220"></a>

## UMediaProfilePlaybackManager::RestartActiveViewportOutput::__anonde782a930b02

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1253 · function

```
UMediaProfilePlaybackManager::RestartActiveViewportOutput::__anonde782a930b02(UMediaProfilePlaybackManager* Manager)
```

Лямбда AST · строки 1253–1260

```
1252 Захват лямбды — [WeakMediaOutput, InCaptureOptions, bAutoRestartCapture]
1254 Объявляет — TStrongObjectPtr<UMediaOutput> MediaOutput = WeakMediaOutput.Pin();
1256 Если (Manager && MediaOutput)
1258   Вызывает Manager->OpenActiveViewportOutput(MediaOutput.Get(), InCaptureOptions, bAutoRestartCapture)
```

<a id="sym-459221"></a>

## UMediaProfilePlaybackManager::RestartManagedViewportOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1264 · function

```
void UMediaProfilePlaybackManager::RestartManagedViewportOutput(UMediaOutput * InMediaOutput,FMediaCaptureOptions InCaptureOptions,bool bAutoRestartCapture)
```

AST · строки 1264–1277

```
1266 Объявляет — TWeakObjectPtr<UMediaOutput> WeakMediaOutput = InMediaOutput;
1267 Объявляет — auto Callback = [WeakMediaOutput, InCaptureOptions, bAutoRestartCapture](UMediaProfilePlaybackManager* Manager) { TStrongObjectPtr<UMediaOutput> MediaOutput = WeakMediaOutput.Pin(); if (Manager && MediaOutput) { Manager->OpenManagedViewportOutput(MediaOutput.Get(), InCaptureOptions, bAutoRestartCapture); } };
1276 Вызывает QueueRestartCapture(InMediaOutput, Callback)
```

<a id="sym-459222"></a>

## UMediaProfilePlaybackManager::RestartManagedViewportOutput::__anonde782a930c02

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1268 · function

```
UMediaProfilePlaybackManager::RestartManagedViewportOutput::__anonde782a930c02(UMediaProfilePlaybackManager* Manager)
```

Лямбда AST · строки 1268–1275

```
1267 Захват лямбды — [WeakMediaOutput, InCaptureOptions, bAutoRestartCapture]
1269 Объявляет — TStrongObjectPtr<UMediaOutput> MediaOutput = WeakMediaOutput.Pin();
1271 Если (Manager && MediaOutput)
1273   Вызывает Manager->OpenManagedViewportOutput(MediaOutput.Get(), InCaptureOptions, bAutoRestartCapture)
```

<a id="sym-459223"></a>

## UMediaProfilePlaybackManager::RestartRenderTargetOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1279 · function

```
void UMediaProfilePlaybackManager::RestartRenderTargetOutput(UMediaOutput * InMediaOutput,UTextureRenderTarget2D * InRenderTarget,FMediaCaptureOptions InCaptureOptions,bool bAutoRestartCapture)
```

AST · строки 1279–1294

```
1281 Объявляет — TWeakObjectPtr<UTextureRenderTarget2D> WeakRenderTarget = InRenderTarget;
1282 Объявляет — TWeakObjectPtr<UMediaOutput> WeakMediaOutput = InMediaOutput;
1283 Объявляет — auto Callback = [WeakRenderTarget, WeakMediaOutput, InCaptureOptions, bAutoRestartCapture](UMediaProfilePlaybackManager* Manager) { TStrongObjectPtr<UTextureRenderTarget2D> RenderTarget = WeakRenderTarget.Pin(); TStrongObjectPtr<UMediaOutput> MediaOutput = WeakMediaOutput.Pin(); if (Manager && RenderTarget && MediaOutput) { Manager->OpenRenderTargetOutput(MediaOutput.Get(), RenderTarget.Get(), InCaptureOptions, bAutoRestartCapture); } };
1293 Вызывает QueueRestartCapture(InMediaOutput, Callback)
```

<a id="sym-459224"></a>

## UMediaProfilePlaybackManager::RestartRenderTargetOutput::__anonde782a930d02

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1284 · function

```
UMediaProfilePlaybackManager::RestartRenderTargetOutput::__anonde782a930d02(UMediaProfilePlaybackManager* Manager)
```

Лямбда AST · строки 1284–1292

```
1283 Захват лямбды — [WeakRenderTarget, WeakMediaOutput, InCaptureOptions, bAutoRestartCapture]
1285 Объявляет — TStrongObjectPtr<UTextureRenderTarget2D> RenderTarget = WeakRenderTarget.Pin();
1286 Объявляет — TStrongObjectPtr<UMediaOutput> MediaOutput = WeakMediaOutput.Pin();
1288 Если (Manager && RenderTarget && MediaOutput)
1290   Вызывает Manager->OpenRenderTargetOutput(MediaOutput.Get(), RenderTarget.Get(), InCaptureOptions, bAutoRestartCapture)
```

<a id="sym-459225"></a>

## UMediaProfilePlaybackManager::RestartMediaTextureOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1296 · function

```
void UMediaProfilePlaybackManager::RestartMediaTextureOutput(UMediaOutput * InMediaOutput,UMediaTexture * InMediaTexture,FMediaCaptureOptions InCaptureOptions,FMediaCaptureTransform InTransform,bool bAutoRestartCapture)
```

AST · строки 1296–1311

```
1298 Объявляет — TWeakObjectPtr<UMediaTexture> WeakMediaTexture = InMediaTexture;
1299 Объявляет — TWeakObjectPtr<UMediaOutput> WeakMediaOutput = InMediaOutput;
1300 Объявляет — auto Callback = [WeakMediaTexture, WeakMediaOutput, InCaptureOptions, InTransform, bAutoRestartCapture](UMediaProfilePlaybackManager* Manager) { TStrongObjectPtr<UMediaTexture> MediaTexture = WeakMediaTexture.Pin(); TStrongObjectPtr<UMediaOutput> MediaOutput = WeakMediaOutput.Pin(); if (Manager && MediaTexture && MediaOutput) { Manager->OpenMediaTextureOutput(MediaOutput.Get(), MediaTexture.Get(), InCaptureOptions, InTransform, bAutoRestartCapture); } };
1310 Вызывает QueueRestartCapture(InMediaOutput, Callback)
```

<a id="sym-459226"></a>

## UMediaProfilePlaybackManager::RestartMediaTextureOutput::__anonde782a930e02

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1301 · function

```
UMediaProfilePlaybackManager::RestartMediaTextureOutput::__anonde782a930e02(UMediaProfilePlaybackManager* Manager)
```

Лямбда AST · строки 1301–1309

```
1300 Захват лямбды — [WeakMediaTexture, WeakMediaOutput, InCaptureOptions, InTransform, bAutoRestartCapture]
1302 Объявляет — TStrongObjectPtr<UMediaTexture> MediaTexture = WeakMediaTexture.Pin();
1303 Объявляет — TStrongObjectPtr<UMediaOutput> MediaOutput = WeakMediaOutput.Pin();
1305 Если (Manager && MediaTexture && MediaOutput)
1307   Вызывает Manager->OpenMediaTextureOutput(MediaOutput.Get(), MediaTexture.Get(), InCaptureOptions, InTransform, bAutoRestartCapture)
```

<a id="sym-459227"></a>

## UMediaProfilePlaybackManager::IsOutputCapturingFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1313 · function

```
bool UMediaProfilePlaybackManager::IsOutputCapturingFromIndex(int32 InMediaOutputIndex) const
```

AST · строки 1313–1339

```
1315 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
1316 Если (!MediaProfile)
1318   Возвращает false
1321 Объявляет — UMediaOutput* MediaOutput = MediaProfile->GetMediaOutput(InMediaOutputIndex);
1322 Если (!IsValid(MediaOutput))
1324   Возвращает false
1327 Если (!MediaOutputCaptures.Contains(InMediaOutputIndex))
1329   Возвращает false
1332 Объявляет — UMediaCapture* MediaCapture = MediaOutputCaptures[InMediaOutputIndex];
1333 Если (MediaCapture->GetState() == EMediaCaptureState::Stopped || MediaCapture->GetState() == EMediaCaptureState::Error)
1335   Возвращает false
1338 Возвращает MediaCapture->GetMediaOutputName() == MediaOutput->GetName()
```

<a id="sym-459228"></a>

## UMediaProfilePlaybackManager::IsOutputCapturing

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1341 · function

```
bool UMediaProfilePlaybackManager::IsOutputCapturing(UMediaOutput * InMediaOutput) const
```

AST · строки 1341–1351

```
1343 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
1344 Если (!MediaProfile)
1346   Возвращает false
1349 Объявляет — int32 MediaOutputIndex = MediaProfile->FindMediaOutputIndex(InMediaOutput);
1350 Возвращает IsOutputCapturingFromIndex(MediaOutputIndex)
```

<a id="sym-459229"></a>

## UMediaProfilePlaybackManager::GetOutputCaptureStateFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1353 · function

```
TOptional<EMediaCaptureState> UMediaProfilePlaybackManager::GetOutputCaptureStateFromIndex(int32 InMediaOutputIndex,bool & bOutHasError) const
```

AST · строки 1353–1370

```
1355 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
1356 Если (!MediaProfile)
1358   Возвращает TOptional<EMediaCaptureState>()
1361 Если (!MediaOutputCaptures.Contains(InMediaOutputIndex))
1363   Возвращает TOptional<EMediaCaptureState>()
1366 Объявляет — UMediaCapture* MediaCapture = MediaOutputCaptures[InMediaOutputIndex];
1368 Записывает в bOutHasError значение CapturesWithError.Contains(MediaCapture)
1369 Возвращает MediaCapture->GetState()
```

<a id="sym-459230"></a>

## UMediaProfilePlaybackManager::GetOutputCaptureState

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1372 · function

```
TOptional<EMediaCaptureState> UMediaProfilePlaybackManager::GetOutputCaptureState(UMediaOutput * InMediaOutput,bool & bOutHasError) const
```

AST · строки 1372–1382

```
1374 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
1375 Если (!MediaProfile)
1377   Возвращает TOptional<EMediaCaptureState>()
1380 Объявляет — int32 MediaOutputIndex = MediaProfile->FindMediaOutputIndex(InMediaOutput);
1381 Возвращает GetOutputCaptureStateFromIndex(MediaOutputIndex, bOutHasError)
```

<a id="sym-459231"></a>

## UMediaProfilePlaybackManager::CloseOutputFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1384 · function

```
void UMediaProfilePlaybackManager::CloseOutputFromIndex(int32 InMediaOutputIndex,const FCloseOutputArgs & InArgs)
```

AST · строки 1384–1409

```
1386 Объявляет — using namespace MediaProfilePlaybackManager;
1388 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
1389 Если (!MediaProfile)
1391   Завершает вызов без значения
1394 Объявляет — UMediaOutput* MediaOutput = MediaProfile->GetMediaOutput(InMediaOutputIndex);
1395 Если (!IsValid(MediaOutput))
1397   Завершает вызов без значения
1400 Если (!MediaOutputCaptures.Contains(InMediaOutputIndex))
1402   Завершает вызов без значения
1405 Объявляет — UMediaCapture* MediaCapture = MediaOutputCaptures[InMediaOutputIndex];
1407 Объявляет — constexpr bool bAllowPendingFrameToBeProcessed = false;
1408 Вызывает MediaCapture->StopCapture_Callback(bAllowPendingFrameToBeProcessed, FSimpleDelegate::CreateUObject(this, &UMediaProfilePlaybackManager::PostStopCapture, InMediaOutputIndex, InArgs))
```

<a id="sym-459232"></a>

## UMediaProfilePlaybackManager::PostStopCapture

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1411 · function

```
void UMediaProfilePlaybackManager::PostStopCapture(int32 InMediaOutputIndex,FCloseOutputArgs InArgs)
```

AST · строки 1411–1445

```
1413 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
1414 Если (!MediaProfile)
1416   Завершает вызов без значения
1419 Объявляет — UMediaOutput* MediaOutput = MediaProfile->GetMediaOutput(InMediaOutputIndex);
1420 Если (!IsValid(MediaOutput))
1422   Завершает вызов без значения
1425 Если (!MediaOutputCaptures.Contains(InMediaOutputIndex))
1427   Завершает вызов без значения
1430 Объявляет — UMediaCapture* MediaCapture = MediaOutputCaptures[InMediaOutputIndex];
1432 Если (InArgs.bDestroyCaptureObjects)
1434   Вызывает CleanUpCaptureResources(MediaOutput)
1436   Вызывает MediaCapture->OnStateChangedNative.RemoveAll(this)
1437   Вызывает MediaOutputCaptures.Remove(InMediaOutputIndex)
1440 Ветка препроцессора — #if WITH_EDITOR
1441   Вызывает MediaOutput->OnOutputModified().RemoveAll(this)
1444 Вызывает InArgs.Callback.ExecuteIfBound()
```

<a id="sym-459233"></a>

## UMediaProfilePlaybackManager::CloseOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1447 · function

```
void UMediaProfilePlaybackManager::CloseOutput(UMediaOutput * InMediaOutput,const FCloseOutputArgs & InArgs)
```

AST · строки 1447–1457

```
1449 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
1450 Если (!MediaProfile)
1452   Завершает вызов без значения
1455 Объявляет — int32 MediaOutputIndex = MediaProfile->FindMediaOutputIndex(InMediaOutput);
1456 Вызывает CloseOutputFromIndex(MediaOutputIndex, InArgs)
```

<a id="sym-459234"></a>

## UMediaProfilePlaybackManager::FindOrCreateMediaPlayerForIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1459 · function

```
UMediaPlayer * UMediaProfilePlaybackManager::FindOrCreateMediaPlayerForIndex(int32 InMediaSourceIndex)
```

AST · строки 1459–1484

```
1461 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
1462 Если (!MediaProfile)
1464   Возвращает nullptr
1467 Если (InMediaSourceIndex < 0 || InMediaSourceIndex >= MediaProfile->NumMediaSources())
1469   Возвращает nullptr
1472 Если (!MediaSourcePlayers.Contains(InMediaSourceIndex))
1474   Объявляет — UMediaPlayer* NewMediaPlayer = NewObject<UMediaPlayer>(this);
1476   Ветка препроцессора — #if WITH_EDITOR
1477     Записывает в NewMediaPlayer->AffectedByPIEHandling значение false
1480   Вызывает MediaSourcePlayers.Add(InMediaSourceIndex, NewMediaPlayer)
1483 Возвращает MediaSourcePlayers[InMediaSourceIndex]
```

<a id="sym-459235"></a>

## UMediaProfilePlaybackManager::ChangeMediaSourceIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1486 · function

```
void UMediaProfilePlaybackManager::ChangeMediaSourceIndex(int32 InOriginalMediaSourceIndex,int32 InNewMediaSourceIndex)
```

AST · строки 1486–1556

```
1488 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
1489 Если (!MediaProfile)
1491   Завершает вызов без значения
1494 Если (InOriginalMediaSourceIndex == InNewMediaSourceIndex)
1496   Завершает вызов без значения
1500 Объявляет — UMediaPlayer* MediaPlayer = nullptr;
1501 Если (InOriginalMediaSourceIndex != INDEX_NONE)
1503   Записывает в MediaPlayer значение MediaSourcePlayers.Contains(InOriginalMediaSourceIndex) ? MediaSourcePlayers[InOriginalMediaSourceIndex] : nullptr
1504   Объявляет — int32 LastIndex = INDEX_NONE;
1505   Цикл — for (int32 Index = InOriginalMediaSourceIndex + 1; Index < MediaProfile->NumMediaSources(); ++Index)
1507     Если (MediaSourcePlayers.Contains(Index))
1509       Вызывает MediaSourcePlayers.Add(Index - 1, MediaSourcePlayers[Index])
1510       Записывает в LastIndex значение Index
1514   Если (LastIndex != INDEX_NONE)
1516     Вызывает MediaSourcePlayers.Remove(LastIndex)
1521 Если (InNewMediaSourceIndex != INDEX_NONE)
1523   Цикл — for (int32 Index = MediaProfile->NumMediaSources() - 1; Index >= InNewMediaSourceIndex; --Index)
1525     Если (MediaSourcePlayers.Contains(Index))
1527       Вызывает MediaSourcePlayers.Add(Index + 1, MediaSourcePlayers[Index])
1531   Если (MediaPlayer)
1533     Вызывает MediaSourcePlayers.Add(InNewMediaSourceIndex, MediaPlayer)
1536 Иначе
1538   Вызывает SourceConsumers.Remove(MediaPlayer)
1542 Цикл — for (int32 Index = 0; Index < MediaSourceTextures.Num(); ++Index)
1544   Если (UMediaTexture* MediaTexture = GetSourceMediaTextureFromIndex(Index))
1546     Если (MediaSourcePlayers.Contains(Index))
1548       Вызывает MediaTexture->SetMediaPlayer(MediaSourcePlayers[Index])
1550     Иначе
1552       Вызывает MediaTexture->SetMediaPlayer(nullptr)
```

<a id="sym-459236"></a>

## UMediaProfilePlaybackManager::GetOwningMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1558 · function

```
UMediaProfile * UMediaProfilePlaybackManager::GetOwningMediaProfile() const
```

AST · строки 1558–1561

```
1560 Возвращает GetTypedOuter<UMediaProfile>()
```

<a id="sym-459237"></a>

## UMediaProfilePlaybackManager::RegisterMediaSourceConsumer

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1563 · function

```
void UMediaProfilePlaybackManager::RegisterMediaSourceConsumer(UMediaPlayer * InMediaPlayer,void * InConsumer)
```

AST · строки 1563–1576

```
1565 Если (InConsumer)
1567   Если (SourceConsumers.Contains(InMediaPlayer))
1569     Вызывает SourceConsumers[InMediaPlayer].Add(InConsumer)
1571   Иначе
1573     Вызывает SourceConsumers.Add(InMediaPlayer, TSet<void*> { InConsumer })
```

<a id="sym-459238"></a>

## UMediaProfilePlaybackManager::UnregisterMediaSourceConsumer

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1578 · function

```
void UMediaProfilePlaybackManager::UnregisterMediaSourceConsumer(UMediaPlayer * InMediaPlayer,void * InConsumer)
```

AST · строки 1578–1587

```
1580 Если (InConsumer)
1582   Если (SourceConsumers.Contains(InMediaPlayer))
1584     Вызывает SourceConsumers[InMediaPlayer].Remove(InConsumer)
```

<a id="sym-459239"></a>

## UMediaProfilePlaybackManager::GetMediaSourceConsumerCount

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1589 · function

```
int32 UMediaProfilePlaybackManager::GetMediaSourceConsumerCount(UMediaPlayer * InMediaPlayer) const
```

AST · строки 1589–1597

```
1591 Если (SourceConsumers.Contains(InMediaPlayer))
1593   Возвращает SourceConsumers[InMediaPlayer].Num()
1596 Возвращает 0
```

<a id="sym-459240"></a>

## UMediaProfilePlaybackManager::FindOrCreateMediaCaptureForIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1599 · function

```
UMediaCapture * UMediaProfilePlaybackManager::FindOrCreateMediaCaptureForIndex(int32 InMediaOutputIndex)
```

AST · строки 1599–1627

```
1601 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
1602 Если (!MediaProfile)
1604   Возвращает nullptr
1607 Объявляет — UMediaOutput* MediaOutput = MediaProfile->GetMediaOutput(InMediaOutputIndex);
1608 Если (!IsValid(MediaOutput))
1610   Возвращает nullptr
1613 Если (!MediaOutputCaptures.Contains(InMediaOutputIndex))
1615   Объявляет — UMediaCapture* NewMediaCapture = MediaOutput->CreateMediaCapture();
1616   Если (!IsValid(NewMediaCapture))
1618     Возвращает nullptr
1621   Вызывает NewMediaCapture->OnStateChangedNative.AddUObject(this, &UMediaProfilePlaybackManager::OnCaptureStateChanged, NewMediaCapture)
1623   Вызывает MediaOutputCaptures.Add(InMediaOutputIndex, NewMediaCapture)
1626 Возвращает MediaOutputCaptures[InMediaOutputIndex]
```

<a id="sym-459241"></a>

## UMediaProfilePlaybackManager::ChangeMediaOutputIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1629 · function

```
void UMediaProfilePlaybackManager::ChangeMediaOutputIndex(int32 InOriginalMediaOutputIndex,int32 InNewMediaOutputIndex)
```

AST · строки 1629–1679

```
1631 Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
1632 Если (!MediaProfile)
1634   Завершает вызов без значения
1637 Если (InOriginalMediaOutputIndex == InNewMediaOutputIndex)
1639   Завершает вызов без значения
1643 Объявляет — UMediaCapture* MediaCapture = nullptr;
1644 Если (InOriginalMediaOutputIndex != INDEX_NONE)
1646   Записывает в MediaCapture значение MediaOutputCaptures.Contains(InOriginalMediaOutputIndex) ? MediaOutputCaptures[InOriginalMediaOutputIndex] : nullptr
1647   Объявляет — int32 LastIndex = INDEX_NONE;
1648   Цикл — for (int32 Index = InOriginalMediaOutputIndex + 1; Index < MediaProfile->NumMediaOutputs(); ++Index)
1650     Если (MediaOutputCaptures.Contains(Index))
1652       Вызывает MediaOutputCaptures.Add(Index - 1, MediaOutputCaptures[Index])
1653       Записывает в LastIndex значение Index
1657   Если (LastIndex != INDEX_NONE)
1659     Вызывает MediaOutputCaptures.Remove(LastIndex)
1664 Если (InNewMediaOutputIndex != INDEX_NONE)
1666   Цикл — for (int32 Index = MediaProfile->NumMediaOutputs() - 1; Index >= InNewMediaOutputIndex; --Index)
1668     Если (MediaOutputCaptures.Contains(Index))
1670       Вызывает MediaOutputCaptures.Add(Index + 1, MediaOutputCaptures[Index])
1674   Если (MediaCapture)
1676     Вызывает MediaOutputCaptures.Add(InNewMediaOutputIndex, MediaCapture)
```

<a id="sym-459242"></a>

## UMediaProfilePlaybackManager::OnCaptureStateChanged

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1681 · function

```
void UMediaProfilePlaybackManager::OnCaptureStateChanged(UMediaCapture * InMediaCapture)
```

AST · строки 1681–1714

```
1683 Если (InMediaCapture->GetState() == EMediaCaptureState::Error)
1685   Вызывает CapturesWithError.Add(InMediaCapture)
1687 Иначе
1687   Если (InMediaCapture->GetState() == EMediaCaptureState::Preparing)
1689     Вызывает CapturesWithError.Remove(InMediaCapture)
1691   Иначе
1691     Если (InMediaCapture->GetState() == EMediaCaptureState::Stopped)
1694       Если (CapturesWithError.Contains(InMediaCapture))
1696         Если (const int32* MediaOutputIndex = MediaOutputCaptures.FindKey(InMediaCapture))
1698           Объявляет — UMediaProfile* MediaProfile = GetOwningMediaProfile();
1699           Если (!MediaProfile)
1701             Завершает вызов без значения
1704           Объявляет — UMediaOutput* MediaOutput = MediaProfile->GetMediaOutput(*MediaOutputIndex);
1705           Если (!IsValid(MediaOutput))
1707             Завершает вызов без значения
1710           Вызывает CleanUpCaptureResources(MediaOutput)
```

<a id="sym-459243"></a>

## UMediaProfilePlaybackManager::QueueRestartCapture

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1716 · function

```
void UMediaProfilePlaybackManager::QueueRestartCapture(UMediaOutput * InMediaOutput,FRecaptureFunc InRestartCaptureFunc)
```

AST · строки 1716–1727

```
1718 Вызывает RestartCaptureFuncs.Add(InRestartCaptureFunc)
1720 Объявляет — constexpr bool bDestroyCaptureObjects = false;
1722 Объявляет — FCloseOutputArgs Args;
1723 Записывает в Args.bDestroyCaptureObjects значение false
1724 Записывает в Args.Callback значение FSimpleDelegate::CreateUObject(this, &UMediaProfilePlaybackManager::DeferredRestart)
1726 Вызывает CloseOutput(InMediaOutput, MoveTemp(Args))
```

<a id="sym-459244"></a>

## UMediaProfilePlaybackManager::DeferredRestart

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1729 · function

```
void UMediaProfilePlaybackManager::DeferredRestart()
```

AST с фрагментами · строки 1729–1747

```
1733 Если (!RestartCapturesTimerHandle.IsValid())
1735   Ветка препроцессора — #if WITH_EDITOR
1736     Если (GEditor)
1738       Записывает в RestartCapturesTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateUObject(this, &UMediaProfilePlaybackManager::RestartCaptures))
1740     Фрагмент с неоднозначным синтаксисом — else
1742   Если (UWorld* World = GetWorld())
1744     Записывает в RestartCapturesTimerHandle значение World->GetTimerManager().SetTimerForNextTick(FTimerDelegate::CreateUObject(this, &UMediaProfilePlaybackManager::RestartCaptures))
```

<a id="sym-459245"></a>

## UMediaProfilePlaybackManager::RestartCaptures

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1749 · function

```
void UMediaProfilePlaybackManager::RestartCaptures()
```

AST · строки 1749–1758

```
1751 Перебор — for (FRecaptureFunc& RestartCaptureFunc : RestartCaptureFuncs)
1753   Вызывает RestartCaptureFunc(this)
1756 Вызывает RestartCaptureFuncs.Empty()
1757 Вызывает RestartCapturesTimerHandle.Invalidate()
```

<a id="sym-459246"></a>

## UMediaProfilePlaybackManager::Cleanup

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1760 · function

```
void UMediaProfilePlaybackManager::Cleanup()
```

AST · строки 1760–1793

```
1762 Объявляет — TArray<int32> OpenSources;
1763 Вызывает MediaSourcePlayers.GetKeys(OpenSources)
1764 Перебор — for (int32 MediaSourceIndex : OpenSources)
1766   Объявляет — FCloseSourceArgs Args;
1767   Записывает в Args.bForceClose значение true
1768   Записывает в Args.bDestroyMediaPlayer значение true
1770   Вызывает CloseSourceFromIndex(MediaSourceIndex, Args)
1773 Объявляет — TArray<int32> OpenOutputs;
1774 Вызывает MediaOutputCaptures.GetKeys(OpenOutputs)
1775 Перебор — for (int32 MediaOutputIndex : OpenOutputs)
1777   Вызывает CloseOutputFromIndex(MediaOutputIndex)
1780 Вызывает ManagedOutputViewports.Empty()
1781 Вызывает ActiveOutputViewports.Empty()
1782 Вызывает MediaTextureCaptures.Empty()
1784 Ветка препроцессора — #if WITH_EDITOR
1785   Вызывает FEditorDelegates::PostPIEStarted.RemoveAll(this)
1786   Вызывает FEditorDelegates::PrePIEEnded.RemoveAll(this)
1788   Если (GEditor)
1790     Вызывает GEditor->OnLevelViewportClientListChanged().RemoveAll(this)
```

<a id="sym-459247"></a>

## UMediaProfilePlaybackManager::CleanUpCaptureResources

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1795 · function

```
void UMediaProfilePlaybackManager::CleanUpCaptureResources(UMediaOutput * InMediaOutput)
```

AST · строки 1795–1827

```
1797 Вызывает ManagedOutputViewports.RemoveAll([InMediaOutput](const TSharedPtr<MediaProfilePlaybackManager::FManagedViewport>& InManagedViewport) { return InManagedViewport->MediaOutput == InMediaOutput && InManagedViewport->Consumers.IsEmpty(); })
1802 Вызывает ActiveOutputViewports.RemoveAll([InMediaOutput](const TSharedPtr<MediaProfilePlaybackManager::FActiveViewport>& InViewport) { return InViewport->MediaOutput == InMediaOutput; })
1807 Вызывает MediaTextureCaptures.RemoveAll([InMediaOutput](const TSharedPtr<MediaProfilePlaybackManager::FMediaTextureCapture>& InMediaTextureCapture) { return !InMediaTextureCapture.IsValid() || InMediaTextureCapture->MediaOutput.Get() == InMediaOutput; })
1812 Ветка препроцессора — #if WITH_EDITOR
1813   Если (ManagedOutputViewports.IsEmpty())
1815     Вызывает FEditorDelegates::PostPIEStarted.RemoveAll(this)
1816     Вызывает FEditorDelegates::PrePIEEnded.RemoveAll(this)
1819   Если (ActiveOutputViewports.IsEmpty())
1821     Если (GEditor)
1823       Вызывает GEditor->OnLevelViewportClientListChanged().RemoveAll(this)
```

<a id="sym-459248"></a>

## UMediaProfilePlaybackManager::CleanUpCaptureResources::__anonde782a930f02

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1798 · function

```
UMediaProfilePlaybackManager::CleanUpCaptureResources::__anonde782a930f02(const TSharedPtr<MediaProfilePlaybackManager::FManagedViewport>& InManagedViewport)
```

Лямбда AST · строки 1798–1800

```
1797 Захват лямбды — [InMediaOutput]
1799 Возвращает InManagedViewport->MediaOutput == InMediaOutput && InManagedViewport->Consumers.IsEmpty()
```

<a id="sym-459249"></a>

## UMediaProfilePlaybackManager::CleanUpCaptureResources::__anonde782a931002

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1803 · function

```
UMediaProfilePlaybackManager::CleanUpCaptureResources::__anonde782a931002(const TSharedPtr<MediaProfilePlaybackManager::FActiveViewport>& InViewport)
```

Лямбда AST · строки 1803–1805

```
1802 Захват лямбды — [InMediaOutput]
1804 Возвращает InViewport->MediaOutput == InMediaOutput
```

<a id="sym-459250"></a>

## UMediaProfilePlaybackManager::CleanUpCaptureResources::__anonde782a931102

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1808 · function

```
UMediaProfilePlaybackManager::CleanUpCaptureResources::__anonde782a931102(const TSharedPtr<MediaProfilePlaybackManager::FMediaTextureCapture>& InMediaTextureCapture)
```

Лямбда AST · строки 1808–1810

```
1807 Захват лямбды — [InMediaOutput]
1809 Возвращает !InMediaTextureCapture.IsValid() || InMediaTextureCapture->MediaOutput.Get() == InMediaOutput
```

<a id="sym-459251"></a>

## UMediaProfilePlaybackManager::OnPostPIEStarted

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1830 · function

```
void UMediaProfilePlaybackManager::OnPostPIEStarted(bool bIsSimulating)
```

AST · строки 1830–1841

```
1832 Объявляет — using namespace MediaProfilePlaybackManager;
1834 Перебор — for (const TSharedPtr<FManagedViewport>& ManagedViewport : ManagedOutputViewports)
1836   Если (ManagedViewport->ViewportClient.IsValid())
1838     Вызывает ManagedViewport->ViewportClient->SetPIE(true)
```

<a id="sym-459252"></a>

## UMediaProfilePlaybackManager::OnPrePIEEnded

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1843 · function

```
void UMediaProfilePlaybackManager::OnPrePIEEnded(bool bIsSimulating)
```

AST · строки 1843–1854

```
1845 Объявляет — using namespace MediaProfilePlaybackManager;
1847 Перебор — for (const TSharedPtr<FManagedViewport>& ManagedViewport : ManagedOutputViewports)
1849   Если (ManagedViewport->ViewportClient.IsValid())
1851     Вызывает ManagedViewport->ViewportClient->SetPIE(false)
```

<a id="sym-459253"></a>

## UMediaProfilePlaybackManager::OnLevelViewportClientListChanged

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfilePlaybackManager.cpp, строка 1856 · function

```
void UMediaProfilePlaybackManager::OnLevelViewportClientListChanged()
```

AST · строки 1856–1885

```
1858 Объявляет — using namespace MediaProfilePlaybackManager;
1860 Если (!GEditor)
1862   Завершает вызов без значения
1865 Перебор — for (const TSharedPtr<FActiveViewport>& ActiveViewport : ActiveOutputViewports)
1867   Объявляет — bool bStillActive = false;
1868   Если (TSharedPtr<FSceneViewport> Viewport = ActiveViewport->GetSceneViewport())
1870     Перебор — for (FLevelEditorViewportClient* ViewportClient : GEditor->GetLevelViewportClients())
1872       Если (ViewportClient->Viewport == Viewport.Get())
1874         Записывает в bStillActive значение true
1875         Выходит из ближайшего цикла или switch — break;
1880   Если (!bStillActive)
1882     Вызывает CloseOutput(ActiveViewport->MediaOutput.Get())
```

<a id="sym-459254"></a>

## UMediaProfileSettings::LoadMediaSourceProxies

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileSettings.cpp, строка 17 · function

```
TArray<UProxyMediaSource * > UMediaProfileSettings::LoadMediaSourceProxies() const
```

AST · строки 17–27

```
19 Объявляет — TArray<UProxyMediaSource*> MediaSourceProxyPtr;
20 Вызывает MediaSourceProxyPtr.Reset(MediaSourceProxy.Num())
22 Перебор — for (const TSoftObjectPtr<UProxyMediaSource>& Proxy : MediaSourceProxy)
24   Вызывает MediaSourceProxyPtr.Add(Proxy.LoadSynchronous())
26 Возвращает MediaSourceProxyPtr
```

<a id="sym-459255"></a>

## UMediaProfileSettings::LoadMediaOutputProxies

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileSettings.cpp, строка 30 · function

```
TArray<UProxyMediaOutput * > UMediaProfileSettings::LoadMediaOutputProxies() const
```

AST · строки 30–40

```
32 Объявляет — TArray<UProxyMediaOutput*> MediaOutputProxyPtr;
33 Вызывает MediaOutputProxyPtr.Reset(MediaOutputProxy.Num())
35 Перебор — for (const TSoftObjectPtr<UProxyMediaOutput>& Proxy : MediaOutputProxy)
37   Вызывает MediaOutputProxyPtr.Add(Proxy.LoadSynchronous())
39 Возвращает MediaOutputProxyPtr
```

<a id="sym-459256"></a>

## UMediaProfileSettings::GetStartupMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileSettings.cpp, строка 43 · function

```
UMediaProfile * UMediaProfileSettings::GetStartupMediaProfile() const
```

Возвращает результат StartupMediaProfile.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает StartupMediaProfile.LoadSynchronous()
```

<a id="sym-459257"></a>

## UMediaProfileSettings::SetMediaSourceProxy

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileSettings.cpp, строка 50 · function

```
void UMediaProfileSettings::SetMediaSourceProxy(const TArray<UProxyMediaSource * > & InProxies)
```

AST · строки 50–58

```
52 Вызывает MediaSourceProxy.Reset()
53 Перебор — for (UProxyMediaSource* Proxy : InProxies)
55   Вызывает MediaSourceProxy.Add(Proxy)
57 Вызывает OnMediaProxiesChanged.Broadcast()
```

<a id="sym-459258"></a>

## UMediaProfileSettings::FillDefaultMediaSourceProxies

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileSettings.cpp, строка 60 · function

```
void UMediaProfileSettings::FillDefaultMediaSourceProxies(int32 NumSources,bool bSilent)
```

AST · строки 60–77

```
62 Вызывает MediaSourceProxy.Reset(NumSources)
63 Цикл — for (int32 Index = 1; Index <= NumSources; ++Index)
65   Объявляет — FString IndexStr = Index > 9 ? FString::FromInt(Index) : TEXT("0") + FString::FromInt(Index);
66   Объявляет — FSoftObjectPath ProxyPath(FString::Format(TEXT("{0}/{1}_{2}"), { MediaProfileSettings::DefaultProxiesPath, MediaProfileSettings::DefaultMediaProxySourceName, IndexStr }));
67   Объявляет — UProxyMediaSource* DefaultProxySource = Cast<UProxyMediaSource>(ProxyPath.TryLoad());
68   Вызывает check(DefaultProxySource)
70   Вызывает MediaSourceProxy.Add(DefaultProxySource)
73 Если (!bSilent)
75   Вызывает OnMediaProxiesChanged.Broadcast()
```

<a id="sym-459259"></a>

## UMediaProfileSettings::SetMediaOutputProxy

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileSettings.cpp, строка 79 · function

```
void UMediaProfileSettings::SetMediaOutputProxy(const TArray<UProxyMediaOutput * > & InProxies)
```

AST · строки 79–87

```
81 Вызывает MediaOutputProxy.Reset()
82 Перебор — for (UProxyMediaOutput* Proxy : InProxies)
84   Вызывает MediaOutputProxy.Add(Proxy)
86 Вызывает OnMediaProxiesChanged.Broadcast()
```

<a id="sym-459260"></a>

## UMediaProfileSettings::FillDefaultMediaOutputProxies

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileSettings.cpp, строка 89 · function

```
void UMediaProfileSettings::FillDefaultMediaOutputProxies(int32 NumOutputs,bool bSilent)
```

AST · строки 89–106

```
91 Вызывает MediaOutputProxy.Reset(NumOutputs)
92 Цикл — for (int32 Index = 1; Index <= NumOutputs; ++Index)
94   Объявляет — FString IndexStr = Index > 9 ? FString::FromInt(Index) : TEXT("0") + FString::FromInt(Index);
95   Объявляет — FSoftObjectPath ProxyPath(FString::Format(TEXT("{0}/{1}_{2}"), { MediaProfileSettings::DefaultProxiesPath, MediaProfileSettings::DefaultMediaProxyOutputName, IndexStr }));
96   Объявляет — UProxyMediaOutput* DefaultProxyOutput = Cast<UProxyMediaOutput>(ProxyPath.TryLoad());
97   Вызывает check(DefaultProxyOutput)
99   Вызывает MediaOutputProxy.Add(DefaultProxyOutput)
102 Если (!bSilent)
104   Вызывает OnMediaProxiesChanged.Broadcast()
```

<a id="sym-459261"></a>

## UMediaProfileSettings::PostEditChangeProperty

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileSettings.cpp, строка 108 · function

```
void UMediaProfileSettings::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 108–118

```
110 Если (GET_MEMBER_NAME_CHECKED(ThisClass, MediaOutputProxy) == InPropertyChangedEvent.GetPropertyName() || GET_MEMBER_NAME_CHECKED(ThisClass, MediaSourceProxy) == InPropertyChangedEvent.GetPropertyName())
114   Вызывает OnMediaProxiesChanged.Broadcast()
117 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
```

<a id="sym-459262"></a>

## UMediaProfileEditorSettings::UMediaProfileEditorSettings

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileSettings.cpp, строка 122 · function

```
UMediaProfileEditorSettings::UMediaProfileEditorSettings()
```

Границы Ctags · строки 122–128

```
127 Пустое тело функции.
```

<a id="sym-459263"></a>

## UMediaProfileEditorSettings::GetUserMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileSettings.cpp, строка 131 · function

```
UMediaProfile * UMediaProfileEditorSettings::GetUserMediaProfile() const
```

AST · строки 131–139

```
133 Ветка препроцессора — #if WITH_EDITOR
134   Возвращает UserMediaProfile.LoadSynchronous()
135   Ветка препроцессора — #else
136     Возвращает nullptr
```

<a id="sym-459264"></a>

## UMediaProfileEditorSettings::SetUserMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/Private/Profile/MediaProfileSettings.cpp, строка 142 · function

```
void UMediaProfileEditorSettings::SetUserMediaProfile(UMediaProfile * InMediaProfile)
```

AST · строки 142–148

```
144 Ветка препроцессора — #if WITH_EDITOR
145   Записывает в UserMediaProfile значение InMediaProfile
146   Вызывает SaveConfig()
```

<a id="sym-459265"></a>

## IMediaProfileModule::GetProfileManager

Plugins/Media/MediaProfile/Source/MediaProfile/Public/IMediaProfileModule.h, строка 18 · prototype

```
IMediaProfileManager & IMediaProfileModule::GetProfileManager()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-459266"></a>

## IMediaProfileModule::CanCaptureWithLevelEditorViewportClients

Plugins/Media/MediaProfile/Source/MediaProfile/Public/IMediaProfileModule.h, строка 21 · prototype

```
bool IMediaProfileModule::CanCaptureWithLevelEditorViewportClients()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-459267"></a>

## UProxyMediaOutput::UProxyMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaOutput.h, строка 19 · prototype

```
UProxyMediaOutput::UProxyMediaOutput()
```

[Разбор связанной реализации](symbols-0460.md#sym-459045)

<a id="sym-459268"></a>

## UProxyMediaOutput::GetMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaOutput.h, строка 38 · prototype

```
UMediaOutput * UProxyMediaOutput::GetMediaOutput() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459053)

Комментарий исходника

```
Get the media output proxy.

@return The media output, or nullptr if not set.
```

<a id="sym-459269"></a>

## UProxyMediaOutput::GetLeafMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaOutput.h, строка 45 · prototype

```
UMediaOutput * UProxyMediaOutput::GetLeafMediaOutput() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459054)

Комментарий исходника

```
Get the last element of the media output chain that is not a proxy media output.

@return The media output, or nullptr if not set.
```

<a id="sym-459270"></a>

## UProxyMediaOutput::IsProxyValid

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaOutput.h, строка 53 · prototype

```
bool UProxyMediaOutput::IsProxyValid() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459055)

Комментарий исходника

```
Is the media proxy has a valid proxy.

@return true if the proxy is valid.
```

<a id="sym-459271"></a>

## UProxyMediaOutput::SetDynamicMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaOutput.h, строка 60 · prototype

```
void UProxyMediaOutput::SetDynamicMediaOutput(UMediaOutput * InProxy)
```

[Разбор связанной реализации](symbols-0460.md#sym-459056)

Комментарий исходника

```
Set the dynamic media output proxy.

@param InProxy The proxy to use.
```

<a id="sym-459272"></a>

## UProxyMediaOutput::SetMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaOutput.h, строка 69 · prototype

```
void UProxyMediaOutput::SetMediaOutput(UMediaOutput * InProxy)
```

[Разбор связанной реализации](symbols-0460.md#sym-459057)

Комментарий исходника

```
Set the media output proxy.

@param InProxy The proxy to use.
```

<a id="sym-459273"></a>

## UProxyMediaOutput::Validate

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaOutput.h, строка 75 · prototype

```
bool UProxyMediaOutput::Validate(FString & OutFailureReason) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459046)

Комментарий исходника

```
~ UMediaOutput interface
```

<a id="sym-459274"></a>

## UProxyMediaOutput::GetRequestedSize

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaOutput.h, строка 76 · prototype

```
FIntPoint UProxyMediaOutput::GetRequestedSize() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459047)

<a id="sym-459275"></a>

## UProxyMediaOutput::GetRequestedPixelFormat

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaOutput.h, строка 77 · prototype

```
EPixelFormat UProxyMediaOutput::GetRequestedPixelFormat() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459048)

<a id="sym-459276"></a>

## UProxyMediaOutput::GetConversionOperation

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaOutput.h, строка 78 · prototype

```
EMediaCaptureConversionOperation UProxyMediaOutput::GetConversionOperation(EMediaCaptureSourceType InSourceType) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459049)

<a id="sym-459277"></a>

## UProxyMediaOutput::GetDescriptionString

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaOutput.h, строка 81 · prototype

```
FString UProxyMediaOutput::GetDescriptionString() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459050)

<a id="sym-459278"></a>

## UProxyMediaOutput::GetDetailsPanelInfoElements

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaOutput.h, строка 82 · prototype

```
void UProxyMediaOutput::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459051)

<a id="sym-459279"></a>

## UProxyMediaOutput::CreateMediaCaptureImpl

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaOutput.h, строка 87 · prototype

```
UMediaCapture * UProxyMediaOutput::CreateMediaCaptureImpl()
```

[Разбор связанной реализации](symbols-0460.md#sym-459052)

<a id="sym-459280"></a>

## UProxyMediaSource::UProxyMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaSource.h, строка 19 · prototype

```
UProxyMediaSource::UProxyMediaSource()
```

[Разбор связанной реализации](symbols-0460.md#sym-459058)

<a id="sym-459281"></a>

## UProxyMediaSource::GetMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaSource.h, строка 38 · prototype

```
UMediaSource * UProxyMediaSource::GetMediaSource() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459063)

Комментарий исходника

```
Get the media source proxy.

@return The media source, or nullptr if not set.
```

<a id="sym-459282"></a>

## UProxyMediaSource::GetLeafMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaSource.h, строка 45 · prototype

```
UMediaSource * UProxyMediaSource::GetLeafMediaSource() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459064)

Комментарий исходника

```
Get the last element of the media source chain that is not a proxy media source.

@return The media source, or nullptr if not set.
```

<a id="sym-459283"></a>

## UProxyMediaSource::IsProxyValid

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaSource.h, строка 53 · prototype

```
bool UProxyMediaSource::IsProxyValid() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459065)

Комментарий исходника

```
Is the media proxy has a valid proxy.

@return true if the proxy is valid.
```

<a id="sym-459284"></a>

## UProxyMediaSource::SetDynamicMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaSource.h, строка 60 · prototype

```
void UProxyMediaSource::SetDynamicMediaSource(UMediaSource * InProxy)
```

[Разбор связанной реализации](symbols-0460.md#sym-459066)

Комментарий исходника

```
Set the dynamic media source proxy.

@param InProxy The proxy to use.
```

<a id="sym-459285"></a>

## UProxyMediaSource::SetMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaSource.h, строка 68 · prototype

```
void UProxyMediaSource::SetMediaSource(UMediaSource * InProxy)
```

[Разбор связанной реализации](symbols-0460.md#sym-459067)

Комментарий исходника

```
Set the media source proxy.

@param InProxy The proxy to set.
```

<a id="sym-459286"></a>

## UProxyMediaSource::GetUrl

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaSource.h, строка 75 · prototype

```
FString UProxyMediaSource::GetUrl() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459059)

<a id="sym-459287"></a>

## UProxyMediaSource::Validate

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaSource.h, строка 76 · prototype

```
bool UProxyMediaSource::Validate() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459060)

<a id="sym-459288"></a>

## UProxyMediaSource::GetDescriptionString

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaSource.h, строка 79 · prototype

```
FString UProxyMediaSource::GetDescriptionString() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459061)

<a id="sym-459289"></a>

## UProxyMediaSource::GetDetailsPanelInfoElements

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaSource.h, строка 80 · prototype

```
void UProxyMediaSource::GetDetailsPanelInfoElements(TArray<FInfoElement> & OutInfoElements) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459062)

<a id="sym-459290"></a>

## UProxyMediaSource::GetMediaOption

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaSource.h, строка 87 · prototype

```
bool UProxyMediaSource::GetMediaOption(const FName & Key,bool DefaultValue) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459068)

<a id="sym-459291"></a>

## UProxyMediaSource::GetMediaOption

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaSource.h, строка 88 · prototype

```
double UProxyMediaSource::GetMediaOption(const FName & Key,double DefaultValue) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459069)

<a id="sym-459292"></a>

## UProxyMediaSource::GetMediaOption

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaSource.h, строка 89 · prototype

```
int64 UProxyMediaSource::GetMediaOption(const FName & Key,int64 DefaultValue) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459070)

<a id="sym-459293"></a>

## UProxyMediaSource::GetMediaOption

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaSource.h, строка 90 · prototype

```
FString UProxyMediaSource::GetMediaOption(const FName & Key,const FString & DefaultValue) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459071)

<a id="sym-459294"></a>

## UProxyMediaSource::GetMediaOption

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaSource.h, строка 91 · prototype

```
FText UProxyMediaSource::GetMediaOption(const FName & Key,const FText & DefaultValue) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459072)

<a id="sym-459295"></a>

## UProxyMediaSource::GetMediaOption

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaSource.h, строка 92 · prototype

```
TSharedPtr<IMediaOptions::FDataContainer,ESPMode::ThreadSafe> UProxyMediaSource::GetMediaOption(const FName & Key,const TSharedPtr<FDataContainer,ESPMode::ThreadSafe> & DefaultValue) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459073)

<a id="sym-459296"></a>

## UProxyMediaSource::HasMediaOption

Plugins/Media/MediaProfile/Source/MediaProfile/Public/MediaAssets/ProxyMediaSource.h, строка 93 · prototype

```
bool UProxyMediaSource::HasMediaOption(const FName & Key) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459074)

<a id="sym-459297"></a>

## IMediaProfileManager::Get

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/IMediaProfileManager.h, строка 14 · prototype

```
IMediaProfileManager & IMediaProfileManager::Get()
```

[Разбор связанной реализации](symbols-0460.md#sym-459136)

<a id="sym-459298"></a>

## IMediaProfileManager::~IMediaProfileManager

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/IMediaProfileManager.h, строка 17 · function

```
IMediaProfileManager::~IMediaProfileManager()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-459299"></a>

## IMediaProfileManager::GetCurrentMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/IMediaProfileManager.h, строка 20 · prototype

```
UMediaProfile * IMediaProfileManager::GetCurrentMediaProfile() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-459300"></a>

## IMediaProfileManager::SetCurrentMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/IMediaProfileManager.h, строка 23 · prototype

```
void IMediaProfileManager::SetCurrentMediaProfile(UMediaProfile * InMediaProfile)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-459301"></a>

## IMediaProfileManager::GetAllMediaSourceProxy

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/IMediaProfileManager.h, строка 26 · prototype

```
TArray<UProxyMediaSource * > IMediaProfileManager::GetAllMediaSourceProxy() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-459302"></a>

## IMediaProfileManager::GetAllMediaOutputProxy

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/IMediaProfileManager.h, строка 29 · prototype

```
TArray<UProxyMediaOutput * > IMediaProfileManager::GetAllMediaOutputProxy() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-459303"></a>

## IMediaProfileManager::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/IMediaProfileManager.h, строка 32 · prototype

```
IMediaProfileManager::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMediaProfileChanged,UMediaProfile *,UMediaProfile *)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMediaProfileChanged,UMediaProfile *,UMediaProfile *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-459304"></a>

## IMediaProfileManager::OnMediaProfileChanged

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/IMediaProfileManager.h, строка 35 · prototype

```
FOnMediaProfileChanged & IMediaProfileManager::OnMediaProfileChanged()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-459305"></a>

## UMediaProfile::UMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 26 · prototype

```
UMediaProfile::UMediaProfile(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0460.md#sym-459102)

<a id="sym-459306"></a>

## UMediaProfile::GetMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 80 · prototype

```
UMediaSource * UMediaProfile::GetMediaSource(int32 Index) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459103)

Комментарий исходника

```
Get the media source for the selected proxy.

@return The media source, or nullptr if not set.
```

<a id="sym-459307"></a>

## UMediaProfile::SetMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 87 · prototype

```
void UMediaProfile::SetMediaSource(int32 Index,UMediaSource * InMediaSource)
```

[Разбор связанной реализации](symbols-0460.md#sym-459104)

Комментарий исходника

```
Sets the media source at the specified index in the profile's list of sources
@param Index The index of the source to set
@param InMediaSource The new media source to set
```

<a id="sym-459308"></a>

## UMediaProfile::NumMediaSources

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 92 · prototype

```
int32 UMediaProfile::NumMediaSources() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459105)

Комментарий исходника

```
Get the number of media source.
```

<a id="sym-459309"></a>

## UMediaProfile::FindMediaSourceIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 99 · prototype

```
int32 UMediaProfile::FindMediaSourceIndex(UMediaSource * MediaSource) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459106)

Комментарий исходника

```
Gets the index of the specified media source if it was found in the media profile's list of sources
@param MediaSource The media source to get the index of
@return The index of the source in the profile's sources list, or INDEX_NONE if it was not found
```

<a id="sym-459310"></a>

## UMediaProfile::FindMediaSourceIndexByLabel

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 107 · prototype

```
int32 UMediaProfile::FindMediaSourceIndexByLabel(const FString & InLabel) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459107)

Комментарий исходника

```
Gets the index of a media source whose label matches the specified label if it was found in the media profile's list of sources
@param InLabel The label of the media source to find
@return The index of the source in the profile's sources list, or INDEX_NONE if it was not found
```

<a id="sym-459311"></a>

## UMediaProfile::AddMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 114 · prototype

```
void UMediaProfile::AddMediaSource(UMediaSource * MediaSource)
```

[Разбор связанной реализации](symbols-0460.md#sym-459108)

Комментарий исходника

```
Adds the specified media source to the profile's list of media sources
@param MediaSource The media source to add
```

<a id="sym-459312"></a>

## UMediaProfile::RemoveMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 121 · prototype

```
bool UMediaProfile::RemoveMediaSource(int32 Index)
```

[Разбор связанной реализации](symbols-0460.md#sym-459109)

Комментарий исходника

```
Removes the specified media source from the profile's list of sources
@param Index The index of the media source to remove
@return true if the media source was removed
```

<a id="sym-459313"></a>

## UMediaProfile::MoveMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 129 · prototype

```
bool UMediaProfile::MoveMediaSource(int32 CurrentIndex,int32 DestIndex)
```

[Разбор связанной реализации](symbols-0460.md#sym-459110)

Комментарий исходника

```
Moves the media source at the specified index to the destination index, shifting other media sources down to accommodate
@param CurrentIndex The current index of the media source to move
@param DestIndex The index to put the media source at
@return true if the move occurred, otherwise false
```

<a id="sym-459314"></a>

## UMediaProfile::GetLabelForMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 137 · prototype

```
FString UMediaProfile::GetLabelForMediaSource(int32 Index)
```

[Разбор связанной реализации](symbols-0460.md#sym-459111)

Комментарий исходника

```
Gets the label for a media source
@param Index The index of the media source
@return The label that has been set for the media source
```

<a id="sym-459315"></a>

## UMediaProfile::SetLabelForMediaSource

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 144 · prototype

```
void UMediaProfile::SetLabelForMediaSource(int32 Index,const FString & NewLabel)
```

[Разбор связанной реализации](symbols-0460.md#sym-459112)

Комментарий исходника

```
Sets the label for a media source
@param Index The index of the media source
@param NewLabel The label to set for the media source
```

<a id="sym-459316"></a>

## UMediaProfile::GetMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 152 · prototype

```
UMediaOutput * UMediaProfile::GetMediaOutput(int32 Index) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459113)

Комментарий исходника

```
Get the media output for the selected proxy.

@return The media output, or nullptr if not set.
```

<a id="sym-459317"></a>

## UMediaProfile::SetMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 159 · prototype

```
void UMediaProfile::SetMediaOutput(int32 Index,UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0460.md#sym-459114)

Комментарий исходника

```
Sets the media output at the specified index in the profile's list of outputs
@param Index The index of the output to set
@param InMediaOutput The new media output to set
```

<a id="sym-459318"></a>

## UMediaProfile::NumMediaOutputs

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 164 · prototype

```
int32 UMediaProfile::NumMediaOutputs() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459115)

Комментарий исходника

```
Get the number of media output.
```

<a id="sym-459319"></a>

## UMediaProfile::FindMediaOutputIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 171 · prototype

```
int32 UMediaProfile::FindMediaOutputIndex(UMediaOutput * MediaOutput) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459116)

Комментарий исходника

```
Gets the index of the specified media output if it was found in the media profile's list of outputs
@param MediaOutput The media output to get the index of
@return The index of the output in the profile's output list, or INDEX_NONE if it was not found
```

<a id="sym-459320"></a>

## UMediaProfile::FindMediaOutputIndexByLabel

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 179 · prototype

```
int32 UMediaProfile::FindMediaOutputIndexByLabel(const FString & InLabel) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459117)

Комментарий исходника

```
Gets the index of a media output with the specified label if it was found in the media profile's list of outputs
@param InLabel The label of the media output to find
@return The index of the output in the profile's output list, or INDEX_NONE if it was not found
```

<a id="sym-459321"></a>

## UMediaProfile::AddMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 186 · prototype

```
void UMediaProfile::AddMediaOutput(UMediaOutput * MediaOutput)
```

[Разбор связанной реализации](symbols-0460.md#sym-459118)

Комментарий исходника

```
Adds the specified media output to the profile's list of media outputs
@param MediaOutput The media output to add
```

<a id="sym-459322"></a>

## UMediaProfile::RemoveMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 193 · prototype

```
bool UMediaProfile::RemoveMediaOutput(int32 Index)
```

[Разбор связанной реализации](symbols-0460.md#sym-459119)

Комментарий исходника

```
Removes the specified media output from the profile's list of outputs
@param Index The index of the media output to remove
@return true if the media output was removed
```

<a id="sym-459323"></a>

## UMediaProfile::MoveMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 201 · prototype

```
bool UMediaProfile::MoveMediaOutput(int32 CurrentIndex,int32 DestIndex)
```

[Разбор связанной реализации](symbols-0460.md#sym-459120)

Комментарий исходника

```
Moves the media output at the specified index to the destination index, shifting other media outputs down to accommodate
@param CurrentIndex The current index of the media output to move
@param DestIndex The index to put the media output at
@return true if the move occurred, otherwise false
```

<a id="sym-459324"></a>

## UMediaProfile::GetLabelForMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 209 · prototype

```
FString UMediaProfile::GetLabelForMediaOutput(int32 Index)
```

[Разбор связанной реализации](symbols-0460.md#sym-459121)

Комментарий исходника

```
Gets the label for a media output
@param Index The index of the media output
@return The label that has been set for the media output
```

<a id="sym-459325"></a>

## UMediaProfile::SetLabelForMediaOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 216 · prototype

```
void UMediaProfile::SetLabelForMediaOutput(int32 Index,const FString & NewLabel)
```

[Разбор связанной реализации](symbols-0460.md#sym-459122)

Комментарий исходника

```
Sets the label for a media output
@param Index The index of the media output
@param NewLabel The label to set for the media output
```

<a id="sym-459326"></a>

## UMediaProfile::GetTimecodeProvider

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 224 · prototype

```
UTimecodeProvider * UMediaProfile::GetTimecodeProvider() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459123)

Комментарий исходника

```
Get the timecode provider.

@return The timecode provider, or nullptr if not set.
```

<a id="sym-459327"></a>

## UMediaProfile::GetCustomTimeStep

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 231 · prototype

```
UEngineCustomTimeStep * UMediaProfile::GetCustomTimeStep() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459124)

Комментарий исходника

```
Get the custom time step.

@return The custom time step, or nullptr if not set.
```

<a id="sym-459328"></a>

## UMediaProfile::ApplyTimecodeProvider

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 234 · prototype

```
void UMediaProfile::ApplyTimecodeProvider()
```

[Разбор связанной реализации](symbols-0460.md#sym-459125)

Комментарий исходника

```
Resets and applies the media profile's timecode to the engine if it is set to override the project settings timecode
```

<a id="sym-459329"></a>

## UMediaProfile::ApplyCustomTimeStep

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 237 · prototype

```
void UMediaProfile::ApplyCustomTimeStep()
```

[Разбор связанной реализации](symbols-0460.md#sym-459126)

Комментарий исходника

```
Resets and applies the media profile's custom time step to the engine if it is set to override the project settings timecode
```

<a id="sym-459330"></a>

## UMediaProfile::Apply

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 245 · prototype

```
void UMediaProfile::Apply()
```

[Разбор связанной реализации](symbols-0460.md#sym-459127)

Комментарий исходника

```
Apply the media profile.
Will change the engine's timecode provider & custom time step and redirect the media profile source/output proxy for the correct media source/output.
```

<a id="sym-459331"></a>

## UMediaProfile::Reset

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 251 · prototype

```
void UMediaProfile::Reset()
```

[Разбор связанной реализации](symbols-0460.md#sym-459128)

Комментарий исходника

```
Reset the media profile.
Will reset the engine's timecode provider & custom time step and redirect the media profile source/output proxy for no media source/output.
```

<a id="sym-459332"></a>

## UMediaProfile::FixNumSourcesAndOutputs

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 256 · prototype

```
void UMediaProfile::FixNumSourcesAndOutputs()
```

[Разбор связанной реализации](symbols-0460.md#sym-459134)

Комментарий исходника

```
Update the number of sources and outputs to the number to proxies.
```

<a id="sym-459333"></a>

## UMediaProfile::GetPlaybackManager

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 259 · prototype

```
UMediaProfilePlaybackManager * UMediaProfile::GetPlaybackManager() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459135)

Комментарий исходника

```
Gets the playback manager to use for playback of this profile's media sources and outputs
```

<a id="sym-459334"></a>

## UMediaProfile::ResetTimecodeProvider

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 263 · prototype

```
void UMediaProfile::ResetTimecodeProvider()
```

[Разбор связанной реализации](symbols-0460.md#sym-459129)

<a id="sym-459335"></a>

## UMediaProfile::ResetCustomTimeStep

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 264 · prototype

```
void UMediaProfile::ResetCustomTimeStep()
```

[Разбор связанной реализации](symbols-0460.md#sym-459131)

<a id="sym-459336"></a>

## UMediaProfile::SendAnalytics

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfile.h, строка 265 · prototype

```
void UMediaProfile::SendAnalytics() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459133)

<a id="sym-459337"></a>

## MediaProfilePlaybackManager::IsActiveViewportCaptureAllowed

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 36 · prototype

```
bool MediaProfilePlaybackManager::IsActiveViewportCaptureAllowed()
```

[Разбор связанной реализации](symbols-0460.md#sym-459180)

Комментарий исходника

```
Queries a config property (MediaProfile.bAllowActiveViewportCapture, in DefaultEngine.ini) to determine if active viewport capture is allowed.
If disabled, attempting to start active viewport captures in the playback manager will fail.
```

<a id="sym-459338"></a>

## MediaProfilePlaybackManager::IsManagedViewportCaptureAllowed

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 42 · prototype

```
bool MediaProfilePlaybackManager::IsManagedViewportCaptureAllowed()
```

[Разбор связанной реализации](symbols-0460.md#sym-459181)

Комментарий исходника

```
Queries a config property (MediaProfile.bAllowManagedViewportCapture, in DefaultEngine.ini) to determine if managed viewport capture is allowed.
If disabled, attempting to start managed viewport captures in the playback manager will fail.
```

<a id="sym-459339"></a>

## UMediaProfilePlaybackManager::UMediaProfilePlaybackManager

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 55 · prototype

```
UMediaProfilePlaybackManager::UMediaProfilePlaybackManager(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0460.md#sym-459182)

<a id="sym-459340"></a>

## UMediaProfilePlaybackManager::Tick

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 60 · prototype

```
void UMediaProfilePlaybackManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0460.md#sym-459184)

Комментарий исходника

```
~ Begin FTickableGameObject
```

<a id="sym-459341"></a>

## UMediaProfilePlaybackManager::GetTickableTickType

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 61 · prototype

```
ETickableTickType UMediaProfilePlaybackManager::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459185)

<a id="sym-459342"></a>

## UMediaProfilePlaybackManager::IsTickable

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 62 · prototype

```
bool UMediaProfilePlaybackManager::IsTickable() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459186)

<a id="sym-459343"></a>

## UMediaProfilePlaybackManager::GetTickableGameObjectWorld

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 63 · prototype

```
UWorld * UMediaProfilePlaybackManager::GetTickableGameObjectWorld() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459187)

<a id="sym-459344"></a>

## UMediaProfilePlaybackManager::GetStatId

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 64 · prototype

```
TStatId UMediaProfilePlaybackManager::GetStatId() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459188)

<a id="sym-459345"></a>

## UMediaProfilePlaybackManager::IsTickableInEditor

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 65 · function

```
bool UMediaProfilePlaybackManager::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-459346"></a>

## UMediaProfilePlaybackManager::IsTickableWhenPaused

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 66 · function

```
bool UMediaProfilePlaybackManager::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–66

```
66 Возвращает true
```

<a id="sym-459347"></a>

## UMediaProfilePlaybackManager::GetSourceMediaTextureFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 74 · prototype

```
UMediaTexture * UMediaProfilePlaybackManager::GetSourceMediaTextureFromIndex(int32 InMediaSourceIndex) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459189)

Комментарий исходника

```
Gets the media texture that is outputting the specified media source
@param InMediaSourceIndex The index of the media source within the media profile
@return The media texture for the specified media source, or null if no media source exists at the specified index
```

<a id="sym-459348"></a>

## UMediaProfilePlaybackManager::GetSourceMediaTexture

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 81 · prototype

```
UMediaTexture * UMediaProfilePlaybackManager::GetSourceMediaTexture(UMediaSource * InMediaSource) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459190)

Комментарий исходника

```
Gets the media texture that is outputting the specified media source
@param InMediaSource The media source within the media profile
@return The media texture for the specified media source, or null if the media source is not a valid member of the media profile
```

<a id="sym-459349"></a>

## UMediaProfilePlaybackManager::IsValidSourceMediaTexture

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 89 · prototype

```
bool UMediaProfilePlaybackManager::IsValidSourceMediaTexture(UMediaTexture * InMediaTexture,int32 & OutMediaSourceIndex) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459191)

Комментарий исходника

```
Checks the specified media texture to see if it is being used by the media profile to play one of its media sources
@param InMediaTexture The media texture to test
@param OutMediaSourceIndex The media source index in the media profile that is using the texture, or INDEX_NONE if there is none
@return true if the media texture is being used by the active media profile; otherwise false
```

<a id="sym-459350"></a>

## UMediaProfilePlaybackManager::OpenSourceFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 97 · prototype

```
UMediaTexture * UMediaProfilePlaybackManager::OpenSourceFromIndex(int32 InMediaSourceIndex,void * InConsumer=nullptr)
```

[Разбор связанной реализации](symbols-0460.md#sym-459192)

Комментарий исходника

```
Opens and begins playing the specified media source 
@param InMediaSourceIndex The index of the media source within the media profile
@param InConsumer If not null, this consumer will be added to the list of consumers using the open media source
@return The media texture that is outputting the media source, or null if no media source exists at the specified index
```

<a id="sym-459351"></a>

## UMediaProfilePlaybackManager::OpenSource

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 105 · prototype

```
UMediaTexture * UMediaProfilePlaybackManager::OpenSource(UMediaSource * InMediaSource,void * InConsumer=nullptr)
```

[Разбор связанной реализации](symbols-0460.md#sym-459193)

Комментарий исходника

```
Opens and begins playing the specified media source 
@param InMediaSource The media source within the media profile
@param InConsumer If not null, this consumer will be added to the list of consumers using the open media source
@return The media texture that is outputting the media source, or null if the media source is not a valid member of the media profile
```

<a id="sym-459352"></a>

## UMediaProfilePlaybackManager::IsSourceOpenFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 113 · prototype

```
bool UMediaProfilePlaybackManager::IsSourceOpenFromIndex(int32 InMediaSourceIndex,void * InConsumer=nullptr) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459194)

Комментарий исходника

```
Gets whether a media source is currently open
@param InMediaSourceIndex The index of the media source within the media profile
@param InConsumer If not null, additionally checks if the specified consumer is using the media source
@return true if the media source is open (and being used by InConsumer, if provided); otherwise false
```

<a id="sym-459353"></a>

## UMediaProfilePlaybackManager::IsSourceOpen

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 121 · prototype

```
bool UMediaProfilePlaybackManager::IsSourceOpen(UMediaSource * InMediaSource,void * InConsumer=nullptr) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459195)

Комментарий исходника

```
Gets whether a media source is currently open
@param InMediaSource The media source within the media profile
@param InConsumer If not null, additionally checks if the specified consumer is using the media source
@return true if the media source is open (and being used by InConsumer, if provided); otherwise false
```

<a id="sym-459354"></a>

## UMediaProfilePlaybackManager::FCloseSourceArgs::FCloseSourceArgs

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 138 · function

```
UMediaProfilePlaybackManager::FCloseSourceArgs::FCloseSourceArgs()
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-459355"></a>

## UMediaProfilePlaybackManager::CloseSourceFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 146 · prototype

```
void UMediaProfilePlaybackManager::CloseSourceFromIndex(int32 InMediaSourceIndex,const FCloseSourceArgs & InArgs=FCloseSourceArgs ())
```

[Разбор связанной реализации](symbols-0460.md#sym-459196)

Комментарий исходника

```
Closes the specified media source, and optionally destroys the media player that was playing the source
@param InMediaSourceIndex The index of the media source within the media profile
@param InArgs Arguments that control what happens when the media source is closed
```

<a id="sym-459356"></a>

## UMediaProfilePlaybackManager::CloseSource

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 153 · prototype

```
void UMediaProfilePlaybackManager::CloseSource(UMediaSource * InMediaSource,const FCloseSourceArgs & InArgs=FCloseSourceArgs ())
```

[Разбор связанной реализации](symbols-0460.md#sym-459197)

Комментарий исходника

```
Closes the specified media source, and optionally destroys the media player that was playing the source
@param InMediaSource The media source within the media profile
@param InArgs Arguments that control what happens when the media source is closed
```

<a id="sym-459357"></a>

## UMediaProfilePlaybackManager::CloseSourcesForConsumer

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 159 · prototype

```
void UMediaProfilePlaybackManager::CloseSourcesForConsumer(const FCloseSourceArgs & InArgs)
```

[Разбор связанной реализации](symbols-0460.md#sym-459198)

Комментарий исходника

```
Closes all media sources that are being played by a specified consumer
@param InArgs Arguments that control what happens when the media source is closed
```

<a id="sym-459358"></a>

## UMediaProfilePlaybackManager::GetOrCreateManagedViewportFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 168 · prototype

```
TSharedPtr<FViewportClient> UMediaProfilePlaybackManager::GetOrCreateManagedViewportFromIndex(int32 InMediaOutputIndex,EViewModeIndex InViewMode,void * Consumer=nullptr)
```

[Разбор связанной реализации](symbols-0460.md#sym-459199)

Комментарий исходника

```
Finds an existing or creates a new viewport to use for capture for a specified media output
@param InMediaOutputIndex The index of the media output in the media profile
@param InViewMode The view mode to create the viewport with
@param Consumer Optional pointer to a consumer of the viewport, which ensures the viewport is not destroyed when the capture is closed
@return The viewport client of the viewport of one was found or created; otherwise, null
```

<a id="sym-459359"></a>

## UMediaProfilePlaybackManager::GetOrCreateManagedViewport

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 177 · prototype

```
TSharedPtr<FViewportClient> UMediaProfilePlaybackManager::GetOrCreateManagedViewport(UMediaOutput * InMediaOutput,EViewModeIndex InViewMode,void * Consumer=nullptr)
```

[Разбор связанной реализации](symbols-0460.md#sym-459201)

Комментарий исходника

```
Finds an existing or creates a new viewport to use for capture for a specified media output
@param InMediaOutput The media output in the media profile
@param InViewMode The view mode to create the viewport with
@param Consumer Optional pointer to a consumer of the viewport, which ensures the viewport is not destroyed when the capture is closed
@return The viewport client of the viewport of one was found or created; otherwise, null
```

<a id="sym-459360"></a>

## UMediaProfilePlaybackManager::ReleaseManagedViewportFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 184 · prototype

```
void UMediaProfilePlaybackManager::ReleaseManagedViewportFromIndex(int32 InMediaOutputIndex,void * Consumer)
```

[Разбор связанной реализации](symbols-0460.md#sym-459202)

Комментарий исходника

```
Releases a use of the managed viewport for the specified media output,which may destroy the managed viewport if it is not actively being used
@param InMediaOutputIndex The index of the media output in the media profile
@param Consumer The pointer of the consumer that is releasing its reference of the managed viewport
```

<a id="sym-459361"></a>

## UMediaProfilePlaybackManager::ReleaseManagedViewport

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 191 · prototype

```
void UMediaProfilePlaybackManager::ReleaseManagedViewport(UMediaOutput * InMediaOutput,void * Consumer)
```

[Разбор связанной реализации](symbols-0460.md#sym-459204)

Комментарий исходника

```
Releases a use of the managed viewport for the specified media output,which may destroy the managed viewport if it is not actively being used
@param InMediaOutput The media output in the media profile
@param Consumer The pointer of the consumer that is releasing its reference of the managed viewport
```

<a id="sym-459362"></a>

## UMediaProfilePlaybackManager::OpenManagedViewportOutputFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 200 · prototype

```
UMediaCapture * UMediaProfilePlaybackManager::OpenManagedViewportOutputFromIndex(int32 InMediaOutputIndex,const FMediaCaptureOptions & InCaptureOptions,bool bAutoRestartCapture=false)
```

[Разбор связанной реализации](symbols-0460.md#sym-459205)

Комментарий исходника

```
Starts a capture of a managed viewport for a specified media output
@param InMediaOutputIndex The index of the media output in the media profile
@param InCaptureOptions The capture options to capture with
@param bAutoRestartCapture Indicates that this capture will automatically restart if any modifications to the media output are detected
@return The media capture object, if the capture was started successfully; otherwise, null
```

<a id="sym-459363"></a>

## UMediaProfilePlaybackManager::OpenManagedViewportOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 209 · prototype

```
UMediaCapture * UMediaProfilePlaybackManager::OpenManagedViewportOutput(UMediaOutput * InMediaOutput,const FMediaCaptureOptions & InCaptureOptions,bool bAutoRestartCapture=false)
```

[Разбор связанной реализации](symbols-0460.md#sym-459207)

Комментарий исходника

```
Starts a capture of a managed viewport for a specified media output
@param InMediaOutput The media output in the media profile
@param InCaptureOptions The capture options to capture with
@param bAutoRestartCapture Indicates that this capture will automatically restart if any modifications to the media output are detected
@return The media capture object, if the capture was started successfully; otherwise, null
```

<a id="sym-459364"></a>

## UMediaProfilePlaybackManager::GetActiveViewportFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 216 · prototype

```
TSharedPtr<FSceneViewport> UMediaProfilePlaybackManager::GetActiveViewportFromIndex(int32 InMediaOutputIndex) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459208)

Комментарий исходника

```
Gets an existing viewport in the engine that is or can be captured for the specified media output
@param InMediaOutputIndex The index of the media output in the media profile
@return A reference to the existing viewport, if one was found; otherwise, null
```

<a id="sym-459365"></a>

## UMediaProfilePlaybackManager::GetActiveViewport

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 223 · prototype

```
TSharedPtr<FSceneViewport> UMediaProfilePlaybackManager::GetActiveViewport(UMediaOutput * InMediaOutput) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459210)

Комментарий исходника

```
Gets an existing viewport in the engine that is or can be captured for the specified media output
@param InMediaOutput The media output in the media profile
@return A reference to the existing viewport, if one was found; otherwise, null
```

<a id="sym-459366"></a>

## UMediaProfilePlaybackManager::OpenActiveViewportOutputFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 232 · prototype

```
UMediaCapture * UMediaProfilePlaybackManager::OpenActiveViewportOutputFromIndex(int32 InMediaOutputIndex,const FMediaCaptureOptions & InCaptureOptions,bool bAutoRestartCapture=false)
```

[Разбор связанной реализации](symbols-0460.md#sym-459211)

Комментарий исходника

```
Starts a capture of an existing engine viewport for a specified media output
@param InMediaOutputIndex The index of the media output in the media profile
@param InCaptureOptions The capture options to capture with
@param bAutoRestartCapture Indicates that this capture will automatically restart if any modifications to the media output are detected
@return The media capture object, if the capture was started successfully; otherwise, null
```

<a id="sym-459367"></a>

## UMediaProfilePlaybackManager::OpenActiveViewportOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 241 · prototype

```
UMediaCapture * UMediaProfilePlaybackManager::OpenActiveViewportOutput(UMediaOutput * InMediaOutput,const FMediaCaptureOptions & InCaptureOptions,bool bAutoRestartCapture=false)
```

[Разбор связанной реализации](symbols-0460.md#sym-459213)

Комментарий исходника

```
Starts a capture of an existing engine viewport for a specified media output
@param InMediaOutput The media output in the media profile
@param InCaptureOptions The capture options to capture with
@param bAutoRestartCapture Indicates that this capture will automatically restart if any modifications to the media output are detected
@return The media capture object, if the capture was started successfully; otherwise, null
```

<a id="sym-459368"></a>

## UMediaProfilePlaybackManager::OpenRenderTargetOutputFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 251 · prototype

```
UMediaCapture * UMediaProfilePlaybackManager::OpenRenderTargetOutputFromIndex(int32 InMediaOutputIndex,UTextureRenderTarget2D * InRenderTarget,const FMediaCaptureOptions & InCaptureOptions,bool bAutoRestartCapture=false)
```

[Разбор связанной реализации](symbols-0460.md#sym-459214)

Комментарий исходника

```
Starts a capture of a render target for a specified media output
@param InMediaOutputIndex The index of the media output in the media profile
@param InRenderTarget The render target to capture
@param InCaptureOptions The capture options to capture with
@param bAutoRestartCapture Indicates that this capture will automatically restart if any modifications to the media output are detected
@return The media capture object, if the capture was started successfully; otherwise, null
```

<a id="sym-459369"></a>

## UMediaProfilePlaybackManager::OpenRenderTargetOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 261 · prototype

```
UMediaCapture * UMediaProfilePlaybackManager::OpenRenderTargetOutput(UMediaOutput * InMediaOutput,UTextureRenderTarget2D * InRenderTarget,const FMediaCaptureOptions & InCaptureOptions,bool bAutoRestartCapture=false)
```

[Разбор связанной реализации](symbols-0460.md#sym-459215)

Комментарий исходника

```
Starts a capture of a render target for a specified media output
@param InMediaOutput The media output in the media profile
@param InRenderTarget The render target to capture
@param InCaptureOptions The capture options to capture with
@param bAutoRestartCapture Indicates that this capture will automatically restart if any modifications to the media output are detected
@return The media capture object, if the capture was started successfully; otherwise, null
```

<a id="sym-459370"></a>

## UMediaProfilePlaybackManager::OpenMediaTextureOutputFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 272 · prototype

```
UMediaCapture * UMediaProfilePlaybackManager::OpenMediaTextureOutputFromIndex(int32 InMediaOutputIndex,UMediaTexture * InMediaTexture,const FMediaCaptureOptions & InCaptureOptions,const FMediaCaptureTransform & InTransform,bool bAutoRestartCapture=false)
```

[Разбор связанной реализации](symbols-0460.md#sym-459216)

Комментарий исходника

```
Starts a capture of a media texture for a specified media output
@param InMediaOutputIndex The index of the media output in the media profile
@param InMediaTexture The media texture to capture
@param InCaptureOptions The capture options to capture with
@param InTransform The transform to apply to the media texture on output
@param bAutoRestartCapture Indicates that this capture will automatically restart if any modifications to the media output are detected
@return The media capture object, if the capture was started successfully; otherwise, null
```

<a id="sym-459371"></a>

## UMediaProfilePlaybackManager::OpenMediaTextureOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 283 · prototype

```
UMediaCapture * UMediaProfilePlaybackManager::OpenMediaTextureOutput(UMediaOutput * InMediaOutput,UMediaTexture * InMediaTexture,const FMediaCaptureOptions & InCaptureOptions,const FMediaCaptureTransform & InTransform,bool bAutoRestartCapture=false)
```

[Разбор связанной реализации](symbols-0460.md#sym-459218)

Комментарий исходника

```
Starts a capture of a media texture for a specified media output
@param InMediaOutput The media output in the media profile
@param InMediaTexture The media texture to capture
@param InCaptureOptions The capture options to capture with
@param InTransform The transform to apply to the media texture on output
@param bAutoRestartCapture Indicates that this capture will automatically restart if any modifications to the media output are detected
@return The media capture object, if the capture was started successfully; otherwise, null
```

<a id="sym-459372"></a>

## UMediaProfilePlaybackManager::RestartActiveViewportOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 291 · prototype

```
void UMediaProfilePlaybackManager::RestartActiveViewportOutput(UMediaOutput * InMediaOutput,FMediaCaptureOptions InCaptureOptions,bool bAutoRestartCapture=false)
```

[Разбор связанной реализации](symbols-0460.md#sym-459219)

Комментарий исходника

```
Restarts a capture of an existing engine viewport for a specified media output
@param InMediaOutput The media output in the media profile
@param InCaptureOptions The capture options to capture with
@param bAutoRestartCapture Indicates that this capture will automatically restart if any modifications to the media output are detected
```

<a id="sym-459373"></a>

## UMediaProfilePlaybackManager::RestartManagedViewportOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 299 · prototype

```
void UMediaProfilePlaybackManager::RestartManagedViewportOutput(UMediaOutput * InMediaOutput,FMediaCaptureOptions InCaptureOptions,bool bAutoRestartCapture=false)
```

[Разбор связанной реализации](symbols-0460.md#sym-459221)

Комментарий исходника

```
Restarts a capture of a managed viewport for a specified media output
@param InMediaOutput The media output in the media profile
@param InCaptureOptions The capture options to capture with
@param bAutoRestartCapture Indicates that this capture will automatically restart if any modifications to the media output are detected
```

<a id="sym-459374"></a>

## UMediaProfilePlaybackManager::RestartRenderTargetOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 308 · prototype

```
void UMediaProfilePlaybackManager::RestartRenderTargetOutput(UMediaOutput * InMediaOutput,UTextureRenderTarget2D * InRenderTarget,FMediaCaptureOptions InCaptureOptions,bool bAutoRestartCapture=false)
```

[Разбор связанной реализации](symbols-0460.md#sym-459223)

Комментарий исходника

```
Restarts a capture of a render target for a specified media output
@param InMediaOutput The media output in the media profile
@param InRenderTarget The render target to capture
@param InCaptureOptions The capture options to capture with
@param bAutoRestartCapture Indicates that this capture will automatically restart if any modifications to the media output are detected
```

<a id="sym-459375"></a>

## UMediaProfilePlaybackManager::RestartMediaTextureOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 318 · prototype

```
void UMediaProfilePlaybackManager::RestartMediaTextureOutput(UMediaOutput * InMediaOutput,UMediaTexture * InMediaTexture,FMediaCaptureOptions InCaptureOptions,FMediaCaptureTransform InTransform,bool bAutoRestartCapture=false)
```

[Разбор связанной реализации](symbols-0460.md#sym-459225)

Комментарий исходника

```
Restarts a capture of a media texture for a specified media output
@param InMediaOutput The media output in the media profile
@param InMediaTexture The media texture to capture
@param InCaptureOptions The capture options to capture with
@param InTransform The transform to apply to the media texture on output
@param bAutoRestartCapture Indicates that this capture will automatically restart if any modifications to the media output are detected
```

<a id="sym-459376"></a>

## UMediaProfilePlaybackManager::IsOutputCapturingFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 325 · prototype

```
bool UMediaProfilePlaybackManager::IsOutputCapturingFromIndex(int32 InMediaOutputIndex) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459227)

Комментарий исходника

```
Gets whether there is an active capture for the specified media output index
@param InMediaOutputIndex The index of the media output within the media profile to check
@return true if the media output is actively being captured; otherwise false
```

<a id="sym-459377"></a>

## UMediaProfilePlaybackManager::IsOutputCapturing

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 332 · prototype

```
bool UMediaProfilePlaybackManager::IsOutputCapturing(UMediaOutput * InMediaOutput) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459228)

Комментарий исходника

```
Gets whether there is an active capture for the specified media output
@param InMediaOutput The media output within the media profile to check
@return true if the media output is actively being captured; otherwise false
```

<a id="sym-459378"></a>

## UMediaProfilePlaybackManager::GetOutputCaptureStateFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 340 · prototype

```
TOptional<EMediaCaptureState> UMediaProfilePlaybackManager::GetOutputCaptureStateFromIndex(int32 InMediaOutputIndex,bool & bOutHasError) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459229)

Комментарий исходника

```
Gets the capture state of the specified media output, or null of there is no active capture of the media output
@param InMediaOutputIndex The index of the media output within the media profile to check
@param bOutHasError Indicates that the capture state experienced an error at some point and is stopped
@return The capture state of the media output, or a null TOptional if there is no active capture of the media output
```

<a id="sym-459379"></a>

## UMediaProfilePlaybackManager::GetOutputCaptureState

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 348 · prototype

```
TOptional<EMediaCaptureState> UMediaProfilePlaybackManager::GetOutputCaptureState(UMediaOutput * InMediaOutput,bool & bOutHasError) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459230)

Комментарий исходника

```
Gets the capture state of the specified media output, or null of there is no active capture of the media output
@param InMediaOutput The media output within the media profile to check
@param bOutHasError Indicates that the capture state experienced an error at some point and is stopped
@return The capture state of the media output, or a null TOptional if there is no active capture of the media output
```

<a id="sym-459380"></a>

## UMediaProfilePlaybackManager::FCloseOutputArgs::FCloseOutputArgs

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 359 · function

```
UMediaProfilePlaybackManager::FCloseOutputArgs::FCloseOutputArgs()
```

AST · строки 359–362

```
360 Инициализирует — : bDestroyCaptureObjects(true)
361 Пустое тело функции.
```

<a id="sym-459381"></a>

## UMediaProfilePlaybackManager::CloseOutputFromIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 370 · prototype

```
void UMediaProfilePlaybackManager::CloseOutputFromIndex(int32 InMediaOutputIndex,const FCloseOutputArgs & InArgs=FCloseOutputArgs ())
```

[Разбор связанной реализации](symbols-0460.md#sym-459231)

Комментарий исходника

```
Closes the capture of the specified media output
@param InMediaOutputIndex The index of the media output within the media profile
@param InArgs Arguments that control what happens when the output is stopped.
```

<a id="sym-459382"></a>

## UMediaProfilePlaybackManager::CloseOutput

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 377 · prototype

```
void UMediaProfilePlaybackManager::CloseOutput(UMediaOutput * InMediaOutput,const FCloseOutputArgs & InArgs=FCloseOutputArgs ())
```

[Разбор связанной реализации](symbols-0460.md#sym-459233)

Комментарий исходника

```
Closes the capture of the specified media output
@param InMediaOutput The media output in the media profile to close
@param InArgs Arguments that control what happens when the output is stopped.
```

<a id="sym-459383"></a>

## UMediaProfilePlaybackManager::FindOrCreateMediaPlayerForIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 385 · prototype

```
UMediaPlayer * UMediaProfilePlaybackManager::FindOrCreateMediaPlayerForIndex(int32 InMediaSourceIndex)
```

[Разбор связанной реализации](symbols-0460.md#sym-459234)

Комментарий исходника

```
Attempts to find an existing media player for the specified source, and creates one if an existing one is not found
@param InMediaSourceIndex The index of the media source within the media profile
@return The media player for the media source, or null if no media source exists at the specified index
```

<a id="sym-459384"></a>

## UMediaProfilePlaybackManager::ChangeMediaSourceIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 392 · prototype

```
void UMediaProfilePlaybackManager::ChangeMediaSourceIndex(int32 InOriginalMediaSourceIndex,int32 InNewMediaSourceIndex)
```

[Разбор связанной реализации](symbols-0460.md#sym-459235)

Комментарий исходника

```
Processes a change to a media source's slot index, moving any existing media players around to the correct media textures
@param InOriginalMediaSourceIndex The original index of the media source, or INDEX_NONE if we are processing an insert
@param InNewMediaSourceIndex The new index of the media source, or INDEX_NONE if we are processing a delete
```

<a id="sym-459385"></a>

## UMediaProfilePlaybackManager::GetOwningMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 395 · prototype

```
UMediaProfile * UMediaProfilePlaybackManager::GetOwningMediaProfile() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459236)

Комментарий исходника

```
Gets the media profile that owns this playback manager
```

<a id="sym-459386"></a>

## UMediaProfilePlaybackManager::RegisterMediaSourceConsumer

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 398 · prototype

```
void UMediaProfilePlaybackManager::RegisterMediaSourceConsumer(UMediaPlayer * InMediaPlayer,void * InConsumer)
```

[Разбор связанной реализации](symbols-0460.md#sym-459237)

Комментарий исходника

```
Registers a consumer with a specific media player
```

<a id="sym-459387"></a>

## UMediaProfilePlaybackManager::UnregisterMediaSourceConsumer

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 401 · prototype

```
void UMediaProfilePlaybackManager::UnregisterMediaSourceConsumer(UMediaPlayer * InMediaPlayer,void * InConsumer)
```

[Разбор связанной реализации](symbols-0460.md#sym-459238)

Комментарий исходника

```
Unregisters a consumer with a sepcific media player
```

<a id="sym-459388"></a>

## UMediaProfilePlaybackManager::GetMediaSourceConsumerCount

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 404 · prototype

```
int32 UMediaProfilePlaybackManager::GetMediaSourceConsumerCount(UMediaPlayer * InMediaPlayer) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459239)

Комментарий исходника

```
Gets the number of consumers that have registered as using the specified media player
```

<a id="sym-459389"></a>

## UMediaProfilePlaybackManager::FindOrCreateMediaCaptureForIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 407 · prototype

```
UMediaCapture * UMediaProfilePlaybackManager::FindOrCreateMediaCaptureForIndex(int32 InMediaOutputIndex)
```

[Разбор связанной реализации](symbols-0460.md#sym-459240)

Комментарий исходника

```
Attempts to find an existing valid capture or creates a new capture for the specified media output index
```

<a id="sym-459390"></a>

## UMediaProfilePlaybackManager::ChangeMediaOutputIndex

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 414 · prototype

```
void UMediaProfilePlaybackManager::ChangeMediaOutputIndex(int32 InOriginalMediaOutputIndex,int32 InNewMediaOutputIndex)
```

[Разбор связанной реализации](symbols-0460.md#sym-459241)

Комментарий исходника

```
Processes a change to a media output's slot index, moving any existing media captures around
@param InOriginalMediaOutputIndex The original index of the media output, or INDEX_NONE if we are processing an insert
@param InNewMediaOutputIndex The new index of the media output, or INDEX_NONE if we are processing a delete
```

<a id="sym-459391"></a>

## UMediaProfilePlaybackManager::OnCaptureStateChanged

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 417 · prototype

```
void UMediaProfilePlaybackManager::OnCaptureStateChanged(UMediaCapture * InMediaCapture)
```

[Разбор связанной реализации](symbols-0460.md#sym-459242)

Комментарий исходника

```
Raised when the capture state of the specified media capture has changed. Used to keep track of which captures may have errored
```

<a id="sym-459392"></a>

## UMediaProfilePlaybackManager::QueueRestartCapture

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 420 · prototype

```
void UMediaProfilePlaybackManager::QueueRestartCapture(UMediaOutput * InMediaOutput,FRecaptureFunc InRestartCaptureFunc)
```

[Разбор связанной реализации](symbols-0460.md#sym-459243)

Комментарий исходника

```
Raised when a change to the specified media output has been detected and the capture shout be auto-restarted
```

<a id="sym-459393"></a>

## UMediaProfilePlaybackManager::DeferredRestart

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 423 · prototype

```
void UMediaProfilePlaybackManager::DeferredRestart()
```

[Разбор связанной реализации](symbols-0460.md#sym-459244)

Комментарий исходника

```
Invoked through QueueRestartCapture when the StopCapture implementation is done.
```

<a id="sym-459394"></a>

## UMediaProfilePlaybackManager::RestartCaptures

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 426 · prototype

```
void UMediaProfilePlaybackManager::RestartCaptures()
```

[Разбор связанной реализации](symbols-0460.md#sym-459245)

Комментарий исходника

```
Called on the next available tick, restarts any captures that have been queued to auto-restart
```

<a id="sym-459395"></a>

## UMediaProfilePlaybackManager::Cleanup

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 429 · prototype

```
void UMediaProfilePlaybackManager::Cleanup()
```

[Разбор связанной реализации](symbols-0460.md#sym-459246)

Комментарий исходника

```
Cleans up all open sources and outputs, and deletes any managed state
```

<a id="sym-459396"></a>

## UMediaProfilePlaybackManager::CleanUpCaptureResources

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 432 · prototype

```
void UMediaProfilePlaybackManager::CleanUpCaptureResources(UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0460.md#sym-459247)

Комментарий исходника

```
Cleans up any managed resources used by the specified media output, such as active viewports or managed viewports
```

<a id="sym-459397"></a>

## UMediaProfilePlaybackManager::PostStopCapture

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 435 · prototype

```
void UMediaProfilePlaybackManager::PostStopCapture(int32 InMediaOutputIndex,FCloseOutputArgs InArgs)
```

[Разбор связанной реализации](symbols-0460.md#sym-459232)

Комментарий исходника

```
Handles cleaning up resources and invoking the post StopCapture callback.
```

<a id="sym-459398"></a>

## UMediaProfilePlaybackManager::OnPostPIEStarted

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 439 · prototype

```
void UMediaProfilePlaybackManager::OnPostPIEStarted(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0460.md#sym-459251)

Комментарий исходника

```
Raised when a PIE session has started
```

<a id="sym-459399"></a>

## UMediaProfilePlaybackManager::OnPrePIEEnded

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 442 · prototype

```
void UMediaProfilePlaybackManager::OnPrePIEEnded(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0460.md#sym-459252)

Комментарий исходника

```
Raised when a PIE session is ending
```

<a id="sym-459400"></a>

## UMediaProfilePlaybackManager::OnLevelViewportClientListChanged

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfilePlaybackManager.h, строка 445 · prototype

```
void UMediaProfilePlaybackManager::OnLevelViewportClientListChanged()
```

[Разбор связанной реализации](symbols-0460.md#sym-459253)

Комментарий исходника

```
Raised when the level editor's list of viewports has changed
```

<a id="sym-459401"></a>

## UMediaProfileSettings::LoadMediaSourceProxies

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfileSettings.h, строка 67 · prototype

```
TArray<UProxyMediaSource * > UMediaProfileSettings::LoadMediaSourceProxies() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459254)

Комментарий исходника

```
Get all the media source proxy.

@return The an array of the media source proxy.
```

<a id="sym-459402"></a>

## UMediaProfileSettings::LoadMediaOutputProxies

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfileSettings.h, строка 74 · prototype

```
TArray<UProxyMediaOutput * > UMediaProfileSettings::LoadMediaOutputProxies() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459255)

Комментарий исходника

```
Get all the media output proxy.

@return The an array of the media output proxy.
```

<a id="sym-459403"></a>

## UMediaProfileSettings::GetStartupMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfileSettings.h, строка 81 · prototype

```
UMediaProfile * UMediaProfileSettings::GetStartupMediaProfile() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459256)

Комментарий исходника

```
Get the media profile used by the engine.

@return The media profile, or nullptr if not set.
```

<a id="sym-459404"></a>

## UMediaProfileSettings::SetMediaSourceProxy

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfileSettings.h, строка 85 · prototype

```
void UMediaProfileSettings::SetMediaSourceProxy(const TArray<UProxyMediaSource * > & Proxies)
```

[Разбор связанной реализации](symbols-0460.md#sym-459257)

Комментарий исходника

```
Set the media proxies used by the engine.
```

<a id="sym-459405"></a>

## UMediaProfileSettings::FillDefaultMediaSourceProxies

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfileSettings.h, строка 88 · prototype

```
void UMediaProfileSettings::FillDefaultMediaSourceProxies(int32 NumSources,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0460.md#sym-459258)

Комментарий исходника

```
Fills the list of proxy sources with the default proxy assets stored in the media framework plugin
```

<a id="sym-459406"></a>

## UMediaProfileSettings::SetMediaOutputProxy

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfileSettings.h, строка 91 · prototype

```
void UMediaProfileSettings::SetMediaOutputProxy(const TArray<UProxyMediaOutput * > & Proxies)
```

[Разбор связанной реализации](symbols-0460.md#sym-459259)

Комментарий исходника

```
Set the media proxies used by the engine.
```

<a id="sym-459407"></a>

## UMediaProfileSettings::FillDefaultMediaOutputProxies

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfileSettings.h, строка 94 · prototype

```
void UMediaProfileSettings::FillDefaultMediaOutputProxies(int32 NumOutputs,bool bSilent=false)
```

[Разбор связанной реализации](symbols-0460.md#sym-459260)

Комментарий исходника

```
Fills the list of proxy outputs with the default proxy assets stored in the media framework plugin
```

<a id="sym-459408"></a>

## UMediaProfileSettings::PostEditChangeProperty

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfileSettings.h, строка 96 · prototype

```
void UMediaProfileSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0460.md#sym-459261)

<a id="sym-459409"></a>

## UMediaProfileEditorSettings::UMediaProfileEditorSettings

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfileSettings.h, строка 114 · prototype

```
UMediaProfileEditorSettings::UMediaProfileEditorSettings()
```

[Разбор связанной реализации](symbols-0460.md#sym-459262)

<a id="sym-459410"></a>

## UMediaProfileEditorSettings::GetUserMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfileSettings.h, строка 146 · prototype

```
UMediaProfile * UMediaProfileEditorSettings::GetUserMediaProfile() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459263)

Комментарий исходника

```
Get the media profile used by the engine when in the editor & standalone.

@return The media profile, or nullptr if not set.
```

<a id="sym-459411"></a>

## UMediaProfileEditorSettings::SetUserMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfile/Public/Profile/MediaProfileSettings.h, строка 149 · prototype

```
void UMediaProfileEditorSettings::SetUserMediaProfile(UMediaProfile * InMediaProfile)
```

[Разбор связанной реализации](symbols-0460.md#sym-459264)

Комментарий исходника

```
Set the media profile used by the engine when in the editor & standalone.
```

<a id="sym-459412"></a>

## UAssetDefinition_ProxyMediaOutput::GetAssetDisplayName

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/AssetDefinition/AssetDefinition_ProxyMediaOutput.h, строка 14 · function

```
FText UAssetDefinition_ProxyMediaOutput::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_ProxyMediaOutput", "Proxy Media Output". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_ProxyMediaOutput", "Proxy Media Output")
```

<a id="sym-459413"></a>

## UAssetDefinition_ProxyMediaOutput::GetAssetClass

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/AssetDefinition/AssetDefinition_ProxyMediaOutput.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ProxyMediaOutput::GetAssetClass() const
```

Возвращает результат UProxyMediaOutput::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает UProxyMediaOutput::StaticClass()
```

<a id="sym-459414"></a>

## UAssetDefinition_ProxyMediaOutput::GetAssetCategories

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/AssetDefinition/AssetDefinition_ProxyMediaOutput.h, строка 16 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ProxyMediaOutput::GetAssetCategories() const
```

AST · строки 16–20

```
18 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Media, NSLOCTEXT("AssetDefinition", "AssetDefinition_ProxyMediaOutputSubMenu", "Media Sources + Outputs"), ECategoryMenuType::Section) };
19 Возвращает Categories
```

<a id="sym-459415"></a>

## UAssetDefinition_ProxyMediaSource::GetAssetDisplayName

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/AssetDefinition/AssetDefinition_ProxyMediaSource.h, строка 14 · function

```
FText UAssetDefinition_ProxyMediaSource::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_ProxyMediaSource", "Proxy Media Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_ProxyMediaSource", "Proxy Media Source")
```

<a id="sym-459416"></a>

## UAssetDefinition_ProxyMediaSource::GetAssetClass

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/AssetDefinition/AssetDefinition_ProxyMediaSource.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ProxyMediaSource::GetAssetClass() const
```

Возвращает результат UProxyMediaSource::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает UProxyMediaSource::StaticClass()
```

<a id="sym-459417"></a>

## UAssetDefinition_ProxyMediaSource::GetAssetCategories

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/AssetDefinition/AssetDefinition_ProxyMediaSource.h, строка 16 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ProxyMediaSource::GetAssetCategories() const
```

AST · строки 16–20

```
18 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Media, NSLOCTEXT("AssetDefinition", "AssetDefinition_ProxyMediaSourceSubMenu", "Media Sources + Outputs"), ECategoryMenuType::Section) };
19 Возвращает Categories
```

<a id="sym-459418"></a>

## UMediaProfileFactoryNew::UMediaProfileFactoryNew

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/MediaProfileFactoryNew.cpp, строка 11 · function

```
UMediaProfileFactoryNew::UMediaProfileFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в SupportedClass значение UMediaProfile::StaticClass()
15 Записывает в bCreateNew значение true
16 Записывает в bEditAfterNew значение true
```

<a id="sym-459419"></a>

## UMediaProfileFactoryNew::FactoryCreateNew

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/MediaProfileFactoryNew.cpp, строка 23 · function

```
UObject * UMediaProfileFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 23–26

```
25 Возвращает NewObject<UMediaProfile>(InParent, InClass, InName, Flags)
```

<a id="sym-459420"></a>

## UMediaProfileFactoryNew::GetMenuCategories

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/MediaProfileFactoryNew.cpp, строка 29 · function

```
uint32 UMediaProfileFactoryNew::GetMenuCategories() const
```

AST · строки 29–32

```
31 Возвращает EAssetTypeCategories::Media
```

<a id="sym-459421"></a>

## UMediaProfileFactoryNew::ShouldShowInNewMenu

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/MediaProfileFactoryNew.cpp, строка 35 · function

```
bool UMediaProfileFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-459422"></a>

## UMediaProfileFactoryNew::FactoryCreateNew

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/MediaProfileFactoryNew.h, строка 21 · prototype

```
UObject * UMediaProfileFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0460.md#sym-459419)

<a id="sym-459423"></a>

## UMediaProfileFactoryNew::GetMenuCategories

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/MediaProfileFactoryNew.h, строка 22 · prototype

```
uint32 UMediaProfileFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459420)

<a id="sym-459424"></a>

## UMediaProfileFactoryNew::ShouldShowInNewMenu

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/MediaProfileFactoryNew.h, строка 23 · prototype

```
bool UMediaProfileFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459421)

<a id="sym-459425"></a>

## UProxyMediaOutputFactoryNew::UProxyMediaOutputFactoryNew

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/ProxyMediaOutputFactoryNew.cpp, строка 11 · function

```
UProxyMediaOutputFactoryNew::UProxyMediaOutputFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в SupportedClass значение UProxyMediaOutput::StaticClass()
15 Записывает в bCreateNew значение true
16 Записывает в bEditAfterNew значение true
```

<a id="sym-459426"></a>

## UProxyMediaOutputFactoryNew::FactoryCreateNew

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/ProxyMediaOutputFactoryNew.cpp, строка 23 · function

```
UObject * UProxyMediaOutputFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 23–26

```
25 Возвращает NewObject<UProxyMediaOutput>(InParent, InClass, InName, Flags)
```

<a id="sym-459427"></a>

## UProxyMediaOutputFactoryNew::GetMenuCategories

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/ProxyMediaOutputFactoryNew.cpp, строка 29 · function

```
uint32 UProxyMediaOutputFactoryNew::GetMenuCategories() const
```

AST · строки 29–32

```
31 Возвращает EAssetTypeCategories::Media
```

<a id="sym-459428"></a>

## UProxyMediaOutputFactoryNew::ShouldShowInNewMenu

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/ProxyMediaOutputFactoryNew.cpp, строка 35 · function

```
bool UProxyMediaOutputFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-459429"></a>

## UProxyMediaOutputFactoryNew::FactoryCreateNew

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/ProxyMediaOutputFactoryNew.h, строка 21 · prototype

```
UObject * UProxyMediaOutputFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0460.md#sym-459426)

<a id="sym-459430"></a>

## UProxyMediaOutputFactoryNew::GetMenuCategories

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/ProxyMediaOutputFactoryNew.h, строка 22 · prototype

```
uint32 UProxyMediaOutputFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459427)

<a id="sym-459431"></a>

## UProxyMediaOutputFactoryNew::ShouldShowInNewMenu

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/ProxyMediaOutputFactoryNew.h, строка 23 · prototype

```
bool UProxyMediaOutputFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459428)

<a id="sym-459432"></a>

## UProxyMediaSourceFactoryNew::UProxyMediaSourceFactoryNew

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/ProxyMediaSourceFactoryNew.cpp, строка 11 · function

```
UProxyMediaSourceFactoryNew::UProxyMediaSourceFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–17

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в SupportedClass значение UProxyMediaSource::StaticClass()
15 Записывает в bCreateNew значение true
16 Записывает в bEditAfterNew значение true
```

<a id="sym-459433"></a>

## UProxyMediaSourceFactoryNew::FactoryCreateNew

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/ProxyMediaSourceFactoryNew.cpp, строка 23 · function

```
UObject * UProxyMediaSourceFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 23–26

```
25 Возвращает NewObject<UProxyMediaSource>(InParent, InClass, InName, Flags)
```

<a id="sym-459434"></a>

## UProxyMediaSourceFactoryNew::GetMenuCategories

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/ProxyMediaSourceFactoryNew.cpp, строка 29 · function

```
uint32 UProxyMediaSourceFactoryNew::GetMenuCategories() const
```

AST · строки 29–32

```
31 Возвращает EAssetTypeCategories::Media
```

<a id="sym-459435"></a>

## UProxyMediaSourceFactoryNew::ShouldShowInNewMenu

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/ProxyMediaSourceFactoryNew.cpp, строка 35 · function

```
bool UProxyMediaSourceFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-459436"></a>

## UProxyMediaSourceFactoryNew::FactoryCreateNew

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/ProxyMediaSourceFactoryNew.h, строка 21 · prototype

```
UObject * UProxyMediaSourceFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0460.md#sym-459433)

<a id="sym-459437"></a>

## UProxyMediaSourceFactoryNew::GetMenuCategories

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/ProxyMediaSourceFactoryNew.h, строка 22 · prototype

```
uint32 UProxyMediaSourceFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459434)

<a id="sym-459438"></a>

## UProxyMediaSourceFactoryNew::ShouldShowInNewMenu

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/Factories/ProxyMediaSourceFactoryNew.h, строка 23 · prototype

```
bool UProxyMediaSourceFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459435)

<a id="sym-459439"></a>

## FMediaProfileEditorModule::StartupModule

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileEditorModule.cpp, строка 10 · function

```
void FMediaProfileEditorModule::StartupModule()
```

AST · строки 10–15

```
12 Записывает в MediaProfileMenuExtender значение MakeShared<FExtender>()
14 Вызывает FMediaProfileEditorStyle::Get().Register()
```

<a id="sym-459440"></a>

## FMediaProfileEditorModule::ShutdownModule

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileEditorModule.cpp, строка 17 · function

```
void FMediaProfileEditorModule::ShutdownModule()
```

AST · строки 17–20

```
19 Вызывает FMediaProfileEditorStyle::Get().Unregister()
```

<a id="sym-459441"></a>

## FMediaProfileEditorModule::StartupModule

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileEditorModule.h, строка 12 · prototype

```
void FMediaProfileEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0460.md#sym-459439)

<a id="sym-459442"></a>

## FMediaProfileEditorModule::ShutdownModule

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileEditorModule.h, строка 13 · prototype

```
void FMediaProfileEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0460.md#sym-459440)

<a id="sym-459443"></a>

## FMediaProfileEditorModule::GetMediaProfileMenuExtender

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileEditorModule.h, строка 15 · function

```
TSharedPtr<FExtender> FMediaProfileEditorModule::GetMediaProfileMenuExtender() const
```

AST · строки 15–15

```
15 Возвращает MediaProfileMenuExtender
```

<a id="sym-459444"></a>

## UE::MediaProfile::Private::SMediaProfileToolBarButton::SLATE_BEGIN_ARGS

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileMenus.cpp, строка 34 · function

```
UE::MediaProfile::Private::SMediaProfileToolBarButton::SLATE_BEGIN_ARGS(SMediaProfileToolBarButton)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-459445"></a>

## UE::MediaProfile::Private::SMediaProfileToolBarButton::SLATE_ARGUMENT

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileMenus.cpp, строка 35 · function

```
UE::MediaProfile::Private::SMediaProfileToolBarButton::SLATE_ARGUMENT(FText,ToolTipText)
```

Границы Ctags · строки 35–87

```
40 Объявляет — const FToolBarStyle& ToolbarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("SlimToolbar");
42 Вызывает SetToolTipText(InArgs._ToolTipText)
44 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage(this, &SMediaProfileToolBarButton::GetButtonBorderImage) .Padding(0.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(Button, SButton) .ContentPadding(0.f) .ButtonStyle(&ToolbarStyle.SettingsComboButton.ButtonStyle) .OnClicked(this, &SMediaProfileToolBarButton::OnButtonClicked) [ SNew(SImage) .Image(FMediaProfileEditorStyle::Get().GetBrush(TEXT("ClassIcon.MediaProfile"))) .DesiredSizeOverride(FVector2D(16.0f, 16.0f)) ] ] ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage(this, &SMediaProfileToolBarButton::GetDropdownBorderImage) .Padding(0.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(Dropdown, SComboButton) .ContentPadding(0.f) .ComboButtonStyle(&ToolbarStyle.SettingsComboButton) .OnGetMenuContent_Static(&Menus::GenerateMediaProfileDropdownMenu) ] ] ]
```

<a id="sym-459446"></a>

## UE::MediaProfile::Private::SMediaProfileToolBarButton::OnButtonClicked

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileMenus.cpp, строка 90 · function

```
FReply UE::MediaProfile::Private::SMediaProfileToolBarButton::OnButtonClicked()
```

AST · строки 90–94

```
92 Вызывает Menus::OpenExistingOrCreateNewMediaProfile()
93 Возвращает FReply::Handled()
```

<a id="sym-459447"></a>

## UE::MediaProfile::Private::SMediaProfileToolBarButton::GetButtonBorderImage

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileMenus.cpp, строка 96 · function

```
const FSlateBrush * UE::MediaProfile::Private::SMediaProfileToolBarButton::GetButtonBorderImage() const
```

AST · строки 96–109

```
98 Если (Button->IsHovered())
100   Возвращает FAppStyle::Get().GetBrush("ToolbarSettingsRegion.LeftHover")
103 Если (Dropdown->IsHovered())
105   Возвращает FAppStyle::Get().GetBrush("ToolbarSettingsRegion.Left")
108 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-459448"></a>

## UE::MediaProfile::Private::SMediaProfileToolBarButton::GetDropdownBorderImage

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileMenus.cpp, строка 111 · function

```
const FSlateBrush * UE::MediaProfile::Private::SMediaProfileToolBarButton::GetDropdownBorderImage() const
```

AST · строки 111–124

```
113 Если (Dropdown->IsHovered())
115   Возвращает FAppStyle::Get().GetBrush("ToolbarSettingsRegion.RightHover")
118 Если (Button->IsHovered())
120   Возвращает FAppStyle::Get().GetBrush("ToolbarSettingsRegion.Right")
123 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-459449"></a>

## UE::MediaProfile::Private::ShouldUseTransientProfile

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileMenus.cpp, строка 133 · function

```
bool UE::MediaProfile::Private::ShouldUseTransientProfile()
```

AST · строки 133–143

```
135 Объявляет — static TOptional<bool> CachedValue;
136 Если (!CachedValue.IsSet())
138   Объявляет — bool bUseTransientProfile = false;
139   Вызывает GConfig->GetBool(TEXT("MediaProfile"), TEXT("bUseTransientProfile"), bUseTransientProfile, GEngineIni)
140   Записывает в CachedValue значение bUseTransientProfile
142 Возвращает CachedValue.GetValue()
```

<a id="sym-459450"></a>

## UE::MediaProfile::Private::CreateNewMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileMenus.cpp, строка 145 · function

```
void UE::MediaProfile::Private::CreateNewMediaProfile()
```

AST · строки 145–173

```
150 Если (ShouldUseTransientProfile())
152   Объявляет — UMediaProfile* ExistingProfile = IMediaProfileManager::Get().GetCurrentMediaProfile();
153   Если (ExistingProfile && ExistingProfile->GetPackage() == GetTransientPackage())
155     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ExistingProfile)
156     Завершает вызов без значения
159   Объявляет — UMediaProfile* TransientProfile = NewObject<UMediaProfile>(GetTransientPackage());
160   Вызывает IMediaProfileManager::Get().SetCurrentMediaProfile(TransientProfile)
161   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(TransientProfile)
162   Завершает вызов без значения
165 Объявляет — UMediaProfileFactoryNew* FactoryInstance = DuplicateObject<UMediaProfileFactoryNew>(GetDefault<UMediaProfileFactoryNew>(), GetTransientPackage());
166 Объявляет — UMediaProfile* NewAsset = Cast<UMediaProfile>(FAssetToolsModule::GetModule().Get().CreateAssetWithDialog(UMediaProfile::StaticClass(), FactoryInstance));
167 Если (NewAsset != nullptr)
169   Вызывает GetMutableDefault<UMediaProfileEditorSettings>()->SetUserMediaProfile(NewAsset)
170   Вызывает IMediaProfileManager::Get().SetCurrentMediaProfile(NewAsset)
171   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewAsset)
```

<a id="sym-459451"></a>

## UE::MediaProfile::Private::SelectExistingMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileMenus.cpp, строка 175 · function

```
void UE::MediaProfile::Private::SelectExistingMediaProfile(const FAssetData & AssetData)
```

AST · строки 175–185

```
177 Вызывает FSlateApplication::Get().DismissAllMenus()
179 Вызывает GWarn->BeginSlowTask(LOCTEXT("MediaProfileLoadPackage", "Loading Media Profile"), true, false)
180 Объявляет — UMediaProfile* Asset = Cast<UMediaProfile>(AssetData.GetAsset());
181 Вызывает GWarn->EndSlowTask()
183 Вызывает GetMutableDefault<UMediaProfileEditorSettings>()->SetUserMediaProfile(Asset)
184 Вызывает IMediaProfileManager::Get().SetCurrentMediaProfile(Asset)
```

<a id="sym-459452"></a>

## UE::MediaProfile::Private::GenerateExistingMediaProfilesSubMenu

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileMenus.cpp, строка 187 · function

```
void UE::MediaProfile::Private::GenerateExistingMediaProfilesSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 187–256

```
191 Вызывает MenuBuilder.SetSearchable(false)
193 Объявляет — UMediaProfile* CurrentMediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile();
194 Объявляет — const FAssetData CurrentAssetData = CurrentMediaProfile ? FAssetData(CurrentMediaProfile) : FAssetData();
196 Если (CurrentMediaProfile)
198   Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("CurrentAssetOperationsHeader", "Current Asset"))
200   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EditAsset", "Edit"), LOCTEXT("EditAsset_Tooltip", "Edit this asset"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"), FUIAction(FExecuteAction::CreateLambda([]() { if (UMediaProfile* Profile = IMediaProfileManager::Get().GetCurrentMediaProfile()) { GEditor->EditObject(Profile); } })) )
213   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearAsset", "Clear"), LOCTEXT("ClearAsset_ToolTip", "Clears the current Media Profile"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Delete"), FUIAction(FExecuteAction::CreateLambda([]() { GetMutableDefault<UMediaProfileEditorSettings>()->SetUserMediaProfile(nullptr); IMediaProfileManager::Get().SetCurrentMediaProfile(nullptr); })) )
224   Вызывает MenuBuilder.EndSection()
227 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("BrowseHeader", "Browse"))
229 Объявляет — FAssetPickerConfig AssetPickerConfig;
230 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UMediaProfile::StaticClass()->GetClassPathName())
232 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(FTopLevelAssetPath(IMediaProfileModule::LegacyPackageName, UMediaProfile::StaticClass()->GetFName()))
233 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
234 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateStatic(&SelectExistingMediaProfile)
235 Записывает в AssetPickerConfig.OnShouldFilterAsset значение FOnShouldFilterAsset::CreateLambda([CurrentAssetData](const FAssetData& InAssetData){ return InAssetData == CurrentAssetData; })
236 Записывает в AssetPickerConfig.InitialAssetSelection значение CurrentAssetData
237 Записывает в AssetPickerConfig.bAllowDragging значение false
238 Записывает в AssetPickerConfig.bAllowNullSelection значение false
239 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
240 Записывает в AssetPickerConfig.SaveSettingsName значение TEXT("MediaProfilePicker")
242 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
244 Вызывает MenuBuilder.AddWidget( SNew(SBox) .WidthOverride(320.0f) .HeightOverride(450.0f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ], FText::GetEmpty(), true )
255 Вызывает MenuBuilder.EndSection()
```

<a id="sym-459453"></a>

## UE::MediaProfile::Private::GenerateExistingMediaProfilesSubMenu::__anon0ff7a4200102

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileMenus.cpp, строка 205 · function

```
UE::MediaProfile::Private::GenerateExistingMediaProfilesSubMenu::__anon0ff7a4200102()
```

Лямбда AST · строки 205–210

```
204 Захват лямбды — []
206 Если (UMediaProfile* Profile = IMediaProfileManager::Get().GetCurrentMediaProfile())
208   Вызывает GEditor->EditObject(Profile)
```

<a id="sym-459454"></a>

## UE::MediaProfile::Private::GenerateExistingMediaProfilesSubMenu::__anon0ff7a4200202

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileMenus.cpp, строка 218 · function

```
UE::MediaProfile::Private::GenerateExistingMediaProfilesSubMenu::__anon0ff7a4200202()
```

Лямбда AST · строки 218–221

```
217 Захват лямбды — []
219 Вызывает GetMutableDefault<UMediaProfileEditorSettings>()->SetUserMediaProfile(nullptr)
220 Вызывает IMediaProfileManager::Get().SetCurrentMediaProfile(nullptr)
```

<a id="sym-459455"></a>

## UE::MediaProfile::Private::GenerateExistingMediaProfilesSubMenu::__anon0ff7a4200302

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileMenus.cpp, строка 235 · function

```
UE::MediaProfile::Private::GenerateExistingMediaProfilesSubMenu::__anon0ff7a4200302(const FAssetData& InAssetData)
```

Лямбда AST · строки 235–235

```
235 Захват лямбды — [CurrentAssetData]
235 Возвращает InAssetData == CurrentAssetData
```

<a id="sym-459456"></a>

## UE::MediaProfile::Menus::OpenExistingOrCreateNewMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileMenus.cpp, строка 259 · function

```
void UE::MediaProfile::Menus::OpenExistingOrCreateNewMediaProfile()
```

Границы Ctags · строки 259–269

```
261 Если (UMediaProfile* MediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile())
263   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(MediaProfile)
265 Иначе
267   Вызывает Private::CreateNewMediaProfile()
```

<a id="sym-459457"></a>

## UE::MediaProfile::Menus::GenerateMediaProfileDropdownMenu

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileMenus.cpp, строка 271 · function

```
TSharedRef<SWidget> UE::MediaProfile::Menus::GenerateMediaProfileDropdownMenu()
```

Границы Ctags · строки 271–327

```
273 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
274 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr, IMediaProfileEditorModule::Get().GetMediaProfileMenuExtender());
276 Объявляет — const bool bTransientMode = Private::ShouldUseTransientProfile();
278 Вызывает MenuBuilder.BeginSection("NewMediaProfile", LOCTEXT("NewMediaProfileSection", "New"))
281 Вызывает MenuBuilder.AddMenuEntry( bTransientMode ? LOCTEXT("OpenMediaProfileLabel", "Open Media Profile") : LOCTEXT("CreateMenuLabel", "Create Media Profile"), bTransientMode ? LOCTEXT("OpenMediaProfileTooltip", "Open the Media Profile editor.") : LOCTEXT("CreateMenuTooltip", "Create a new Media Profile asset."), FSlateIcon(FMediaProfileEditorStyle::Get().GetStyleSetName(), TEXT("ClassIcon.MediaProfile")), FUIAction( FExecuteAction::CreateStatic(&Private::CreateNewMediaProfile) ) )
290 Вызывает MenuBuilder.EndSection()
293 Если (!bTransientMode)
295   Вызывает MenuBuilder.BeginSection("MediaProfile", LOCTEXT("MediaProfileSection", "Media Profile"))
297   Объявляет — UMediaProfile* Profile = IMediaProfileManager::Get().GetCurrentMediaProfile();
299   Вызывает MenuBuilder.AddSubMenu( TAttribute<FText>::CreateLambda([] { if (UMediaProfile* Profile = IMediaProfileManager::Get().GetCurrentMediaProfile()) { return FText::FromName(Profile->GetFName()); } return LOCTEXT("SelectMenuLabel", "Select a Media Profile"); }), LOCTEXT("SelectMenuTooltip", "Select the current profile for this editor."), FNewMenuDelegate::CreateStatic(&Private::GenerateExistingMediaProfilesSubMenu), FUIAction( FExecuteAction(), FCanExecuteAction(), FIsActionChecked::CreateLambda([] { return IMediaProfileManager::Get().GetCurrentMediaProfile() != nullptr; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
323   Вызывает MenuBuilder.EndSection()
326 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-459458"></a>

## UE::MediaProfile::Menus::GenerateMediaProfileDropdownMenu::__anon0ff7a4200402

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileMenus.cpp, строка 301 · function

```
UE::MediaProfile::Menus::GenerateMediaProfileDropdownMenu::__anon0ff7a4200402
```

Лямбда AST · строки 301–308

```
300 Захват лямбды — []
302 Если (UMediaProfile* Profile = IMediaProfileManager::Get().GetCurrentMediaProfile())
304   Возвращает FText::FromName(Profile->GetFName())
307 Возвращает LOCTEXT("SelectMenuLabel", "Select a Media Profile")
```

<a id="sym-459459"></a>

## UE::MediaProfile::Menus::GenerateMediaProfileDropdownMenu::__anon0ff7a4200502

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileMenus.cpp, строка 315 · function

```
UE::MediaProfile::Menus::GenerateMediaProfileDropdownMenu::__anon0ff7a4200502
```

Лямбда AST · строки 315–317

```
314 Захват лямбды — []
316 Возвращает IMediaProfileManager::Get().GetCurrentMediaProfile() != nullptr
```

<a id="sym-459460"></a>

## UE::MediaProfile::Menus::CreateMediaProfileToolBarButton

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/MediaProfileMenus.cpp, строка 329 · function

```
TSharedRef<SWidget> UE::MediaProfile::Menus::CreateMediaProfileToolBarButton(const FText & InToolTipText)
```

Границы Ctags · строки 329–333

```
331 Возвращает SNew(Private::SMediaProfileToolBarButton) .ToolTipText(InToolTipText)
```

<a id="sym-459461"></a>

## SMediaProfileSourceTexturePicker::Construct

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/SMediaProfileSourceTexturePicker.cpp, строка 22 · function

```
void SMediaProfileSourceTexturePicker::Construct(const FArguments & InArgs)
```

AST · строки 22–83

```
24 Записывает в TexturePropertyHandle значение InArgs._TexturePropertyHandle
25 Записывает в OnMediaSourceSelected значение InArgs._OnMediaSourceSelected
27 Объявляет — UClass* EffectiveAllowedClass = InArgs._AllowedClass ? InArgs._AllowedClass : UMediaTexture::StaticClass();
28 Объявляет — const FOnShouldFilterAsset FilterDelegate = InArgs._OnShouldFilterAsset.IsBound() ? InArgs._OnShouldFilterAsset : FOnShouldFilterAsset::CreateLambda([EffectiveAllowedClass](FAssetData const& AssetData) { if (UClass* AssetClass = AssetData.GetClass()) { return !AssetClass->IsChildOf(EffectiveAllowedClass); } return true; });
39 Объявляет — TSharedRef<SHorizontalBox> ButtonsBox = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .HasDownArrow(true) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .ToolTipText(LOCTEXT("MediaProfileSourceSelectorToolTip", "Select media texture from a media source in the active Media Profile")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnGetMenuContent(this, &SMediaProfileSourceTexturePicker::GetMediaProfileSourceSelectorMenu) .IsEnabled(this, &SMediaProfileSourceTexturePicker::HasActiveMediaProfile) .ButtonContent() [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.0f, 16.0f)) .Image(FMediaProfileEditorStyle::Get().GetBrush("ClassIcon.MediaProfile")) ] ];
60 Если (InArgs._AdditionalContent.Widget != SNullWidget::NullWidget)
62   Объявляет — const int32 SlotIndex = InArgs._AdditionalContentBeforeMediaButton ? 0 : INDEX_NONE;
63   Операция — ButtonsBox->InsertSlot(SlotIndex) .AutoWidth() [ InArgs._AdditionalContent.Widget ]
70 Объявляет — SObjectPropertyEntryBox::FArguments BaseArgs;
71 Операция — BaseArgs .PropertyHandle(TexturePropertyHandle) .AllowedClass(EffectiveAllowedClass) .AllowCreate(true) .ThumbnailPool(InArgs._ThumbnailPool) .OnShouldFilterAsset(FilterDelegate) .CustomContentSlot() [ ButtonsBox ]
82 Вызывает SObjectPropertyEntryBox::Construct(BaseArgs)
```

<a id="sym-459462"></a>

## SMediaProfileSourceTexturePicker::Construct::__anon560a666b0102

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/SMediaProfileSourceTexturePicker.cpp, строка 31 · function

```
SMediaProfileSourceTexturePicker::Construct::__anon560a666b0102(FAssetData const& AssetData)
```

Лямбда AST · строки 31–37

```
30 Захват лямбды — [EffectiveAllowedClass]
32 Если (UClass* AssetClass = AssetData.GetClass())
34   Возвращает !AssetClass->IsChildOf(EffectiveAllowedClass)
36 Возвращает true
```

<a id="sym-459463"></a>

## SMediaProfileSourceTexturePicker::GetMediaProfileSourceSelectorMenu

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/SMediaProfileSourceTexturePicker.cpp, строка 85 · function

```
TSharedRef<SWidget> SMediaProfileSourceTexturePicker::GetMediaProfileSourceSelectorMenu()
```

AST · строки 85–138

```
87 Объявляет — UMediaProfile* ActiveMediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile();
88 Если (!ActiveMediaProfile)
90   Возвращает SNullWidget::NullWidget
93 Объявляет — const bool bCloseAfterSelection = true;
94 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr);
96 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("MediaProfileSourcesSectionLabel", "Texture from Media Profile"))
98 Объявляет — bool bNoMediaSources = true;
99 Цикл — for (int32 Index = 0; Index < ActiveMediaProfile->NumMediaSources(); ++Index)
101   Если (UMediaSource* MediaSource = ActiveMediaProfile->GetMediaSource(Index))
103     Записывает в bNoMediaSources значение false
105     Вызывает MenuBuilder.AddMenuEntry( FText::FromString(ActiveMediaProfile->GetLabelForMediaSource(Index)), FText::GetEmpty(), FSlateIconFinder::FindIconForClass(MediaSource->GetClass()), FUIAction(FExecuteAction::CreateSP(this, &SMediaProfileSourceTexturePicker::SetTextureToMediaProfileSource, Index)) )
114 Если (bNoMediaSources)
116   Объявляет — TSharedRef<SWidget> TextBlock = SNew(STextBlock) .Text(LOCTEXT("NoMediaSources", "No Media Sources")) .Font(FCoreStyle::GetDefaultFontStyle("Italic", 10));
120   Вызывает MenuBuilder.AddWidget(TextBlock,FText::GetEmpty())
123 Вызывает MenuBuilder.EndSection()
125 Вызывает MenuBuilder.AddSeparator()
126 Вызывает MenuBuilder.BeginSection(NAME_None)
128 Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("OpenActiveMediaProfileLabelFormat", "Open {0}"), FText::FromString(ActiveMediaProfile->GetName())), FText::GetEmpty(), FSlateIconFinder::FindIconForClass(ActiveMediaProfile->StaticClass()), FUIAction(FExecuteAction::CreateSP(this, &SMediaProfileSourceTexturePicker::OpenMediaProfile)) )
135 Вызывает MenuBuilder.EndSection()
137 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-459464"></a>

## SMediaProfileSourceTexturePicker::HasActiveMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/SMediaProfileSourceTexturePicker.cpp, строка 140 · function

```
bool SMediaProfileSourceTexturePicker::HasActiveMediaProfile() const
```

AST · строки 140–144

```
142 Объявляет — UMediaProfile* ActiveMediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile();
143 Возвращает IsValid(ActiveMediaProfile)
```

<a id="sym-459465"></a>

## SMediaProfileSourceTexturePicker::SetTextureToMediaProfileSource

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/SMediaProfileSourceTexturePicker.cpp, строка 146 · function

```
void SMediaProfileSourceTexturePicker::SetTextureToMediaProfileSource(int32 InMediaSourceIndex)
```

AST · строки 146–164

```
148 Объявляет — UMediaProfile* ActiveMediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile();
149 Если (!ActiveMediaProfile)
151   Завершает вызов без значения
154 Объявляет — UMediaSource* MediaSource = ActiveMediaProfile->GetMediaSource(InMediaSourceIndex);
155 Если (MediaSource == nullptr)
157   Завершает вызов без значения
160 Объявляет — UMediaTexture* MediaTexture = ActiveMediaProfile->GetPlaybackManager()->GetSourceMediaTextureFromIndex(InMediaSourceIndex);
161 Вызывает TexturePropertyHandle->SetValue(MediaTexture)
163 Вызывает OnMediaSourceSelected.ExecuteIfBound(ActiveMediaProfile, InMediaSourceIndex)
```

<a id="sym-459466"></a>

## SMediaProfileSourceTexturePicker::OpenMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/SMediaProfileSourceTexturePicker.cpp, строка 166 · function

```
void SMediaProfileSourceTexturePicker::OpenMediaProfile()
```

AST · строки 166–175

```
168 Объявляет — UMediaProfile* ActiveMediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile();
169 Если (!ActiveMediaProfile)
171   Завершает вызов без значения
174 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ActiveMediaProfile)
```

<a id="sym-459467"></a>

## FMediaProfileEditorStyle::Get

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/UI/MediaProfileEditorStyle.cpp, строка 12 · function

```
FMediaProfileEditorStyle & FMediaProfileEditorStyle::Get()
```

Границы Ctags · строки 12–16

```
14 Объявляет — static FMediaProfileEditorStyle Instance;
15 Возвращает Instance
```

<a id="sym-459468"></a>

## FMediaProfileEditorStyle::Register

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/UI/MediaProfileEditorStyle.cpp, строка 18 · function

```
void FMediaProfileEditorStyle::Register()
```

AST · строки 18–21

```
20 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-459469"></a>

## FMediaProfileEditorStyle::Unregister

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/UI/MediaProfileEditorStyle.cpp, строка 23 · function

```
void FMediaProfileEditorStyle::Unregister()
```

AST · строки 23–26

```
25 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-459470"></a>

## FMediaProfileEditorStyle::FMediaProfileEditorStyle

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/UI/MediaProfileEditorStyle.cpp, строка 28 · function

```
FMediaProfileEditorStyle::FMediaProfileEditorStyle()
```

AST · строки 28–46

```
29 Инициализирует — : FSlateStyleSet("MediaProfileEditorStyle")
31 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
32 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
33 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
34 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
36 Объявляет — const FString ContentDir = FPaths::EnginePluginsDir() / TEXT("Media/MediaProfile/Resources");
37 Вызывает FSlateStyleSet::SetContentRoot(ContentDir)
38 Вызывает FSlateStyleSet::SetCoreContentRoot(FPaths::EngineContentDir())
40 Вызывает Set("ClassThumbnail.ProxyMediaOutput", new IMAGE_BRUSH("ProxyMediaOutput_64x", Icon64x64))
41 Вызывает Set("ClassIcon.ProxyMediaOutput", new IMAGE_BRUSH("ProxyMediaOutput_16x", Icon16x16))
42 Вызывает Set("ClassThumbnail.ProxyMediaSource", new IMAGE_BRUSH("ProxyMediaSource_64x", Icon64x64))
43 Вызывает Set("ClassIcon.ProxyMediaSource", new IMAGE_BRUSH("ProxyMediaSource_16x", Icon16x16))
44 Вызывает Set("ClassThumbnail.MediaProfile", new IMAGE_BRUSH("MediaProfile_64x", Icon64x64))
45 Вызывает Set("ClassIcon.MediaProfile", new IMAGE_BRUSH_SVG("MediaProfile", Icon20x20))
```

<a id="sym-459471"></a>

## FMediaProfileEditorStyle::Get

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/UI/MediaProfileEditorStyle.h, строка 10 · prototype

```
FMediaProfileEditorStyle & FMediaProfileEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0460.md#sym-459467)

<a id="sym-459472"></a>

## FMediaProfileEditorStyle::Register

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/UI/MediaProfileEditorStyle.h, строка 12 · prototype

```
void FMediaProfileEditorStyle::Register()
```

[Разбор связанной реализации](symbols-0460.md#sym-459468)

<a id="sym-459473"></a>

## FMediaProfileEditorStyle::Unregister

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/UI/MediaProfileEditorStyle.h, строка 13 · prototype

```
void FMediaProfileEditorStyle::Unregister()
```

[Разбор связанной реализации](symbols-0460.md#sym-459469)

<a id="sym-459474"></a>

## FMediaProfileEditorStyle::FMediaProfileEditorStyle

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Private/UI/MediaProfileEditorStyle.h, строка 16 · prototype

```
FMediaProfileEditorStyle::FMediaProfileEditorStyle()
```

[Разбор связанной реализации](symbols-0460.md#sym-459470)

<a id="sym-459475"></a>

## IMediaProfileEditorModule::Get

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Public/IMediaProfileEditorModule.h, строка 13 · function

```
IMediaProfileEditorModule & IMediaProfileEditorModule::Get()
```

Границы Ctags · строки 13–17

```
15 Объявляет — static FName ModuleName("MediaProfileEditor");
16 Возвращает FModuleManager::LoadModuleChecked<IMediaProfileEditorModule>(ModuleName)
```

<a id="sym-459476"></a>

## IMediaProfileEditorModule::GetMediaProfileMenuExtender

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Public/IMediaProfileEditorModule.h, строка 20 · prototype

```
TSharedPtr<FExtender> IMediaProfileEditorModule::GetMediaProfileMenuExtender() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-459477"></a>

## UE::MediaProfile::Menus::OpenExistingOrCreateNewMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Public/MediaProfileMenus.h, строка 18 · prototype

```
UE_API void UE::MediaProfile::Menus::OpenExistingOrCreateNewMediaProfile()
```

[Разбор связанной реализации](symbols-0460.md#sym-459456)

Комментарий исходника

```
If there is an existing media profile set as the current profile, opens that media profile in the media profile editor.
Otherwise, opens the asset creation dialog box to allow users to create a new media profile asset
```

<a id="sym-459478"></a>

## UE::MediaProfile::Menus::GenerateMediaProfileDropdownMenu

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Public/MediaProfileMenus.h, строка 21 · prototype

```
UE_API TSharedRef<SWidget> UE::MediaProfile::Menus::GenerateMediaProfileDropdownMenu()
```

[Разбор связанной реализации](symbols-0460.md#sym-459457)

Комментарий исходника

```
Creates a dropdown menu widget populated with contents related to the current media profile
```

<a id="sym-459479"></a>

## UE::MediaProfile::Menus::CreateMediaProfileToolBarButton

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Public/MediaProfileMenus.h, строка 24 · prototype

```
UE_API TSharedRef<SWidget> UE::MediaProfile::Menus::CreateMediaProfileToolBarButton(const FText & InToolTipText=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0460.md#sym-459460)

Комментарий исходника

```
Creates a toolbar dropdown button widget populated with contents related to the current media profile
```

<a id="sym-459480"></a>

## SMediaProfileSourceTexturePicker::DECLARE_DELEGATE_TwoParams

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Public/SMediaProfileSourceTexturePicker.h, строка 17 · prototype

```
SMediaProfileSourceTexturePicker::DECLARE_DELEGATE_TwoParams(FOnMediaSourceSelected,UMediaProfile *,int32)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMediaSourceSelected,UMediaProfile *,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-459481"></a>

## SMediaProfileSourceTexturePicker::SLATE_BEGIN_ARGS

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Public/SMediaProfileSourceTexturePicker.h, строка 20 · function

```
SMediaProfileSourceTexturePicker::SLATE_BEGIN_ARGS(SMediaProfileSourceTexturePicker)
```

AST · строки 20–22

```
21 Инициализирует — : _AllowedClass(nullptr)
22 Пустое тело функции.
```

<a id="sym-459482"></a>

## SMediaProfileSourceTexturePicker::SLATE_ARGUMENT

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Public/SMediaProfileSourceTexturePicker.h, строка 23 · prototype

```
SMediaProfileSourceTexturePicker::SLATE_ARGUMENT(TSharedPtr<IPropertyHandle>,TexturePropertyHandle)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-459483"></a>

## SMediaProfileSourceTexturePicker::GetMediaProfileSourceSelectorMenu

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Public/SMediaProfileSourceTexturePicker.h, строка 41 · prototype

```
TSharedRef<SWidget> SMediaProfileSourceTexturePicker::GetMediaProfileSourceSelectorMenu()
```

[Разбор связанной реализации](symbols-0460.md#sym-459463)

Комментарий исходника

```
Constructs the dropdown menu that shows all the media sources in the active media profile
```

<a id="sym-459484"></a>

## SMediaProfileSourceTexturePicker::HasActiveMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Public/SMediaProfileSourceTexturePicker.h, строка 44 · prototype

```
bool SMediaProfileSourceTexturePicker::HasActiveMediaProfile() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459464)

Комментарий исходника

```
Gets whether there is a valid active media profile
```

<a id="sym-459485"></a>

## SMediaProfileSourceTexturePicker::SetTextureToMediaProfileSource

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Public/SMediaProfileSourceTexturePicker.h, строка 47 · prototype

```
void SMediaProfileSourceTexturePicker::SetTextureToMediaProfileSource(int32 InMediaSourceIndex)
```

[Разбор связанной реализации](symbols-0460.md#sym-459465)

Комментарий исходника

```
Raised when the user has selected a media source whose media texture should be used from the media sources dropdown
```

<a id="sym-459486"></a>

## SMediaProfileSourceTexturePicker::OpenMediaProfile

Plugins/Media/MediaProfile/Source/MediaProfileEditor/Public/SMediaProfileSourceTexturePicker.h, строка 50 · prototype

```
void SMediaProfileSourceTexturePicker::OpenMediaProfile()
```

[Разбор связанной реализации](symbols-0460.md#sym-459466)

Комментарий исходника

```
Opens the active media profile in the media profile editor
```

<a id="sym-459487"></a>

## UE::MediaViewer::Private::MakeRandomColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.cpp, строка 17 · function

```
FLinearColor UE::MediaViewer::Private::MakeRandomColor()
```

AST · строки 17–21

```
20 Возвращает FLinearColor::Red
```

<a id="sym-459488"></a>

## UE::MediaViewer::Private::FColorImageViewer::FFactory::SupportsItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.cpp, строка 31 · function

```
bool UE::MediaViewer::Private::FColorImageViewer::FFactory::SupportsItemType(FName InItemType) const
```

Результат определяет оператор == для левого операнда InItemType и правого операнда FColorImageViewer::ItemTypeName.

Границы Ctags · строки 31–34

```
33 Возвращает InItemType == FColorImageViewer::ItemTypeName
```

<a id="sym-459489"></a>

## UE::MediaViewer::Private::FColorImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.cpp, строка 36 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FColorImageViewer::FFactory::CreateLibraryItem(const FMediaViewerLibraryItem & InSavedItem) const
```

Границы Ctags · строки 36–39

```
38 Возвращает MakeShared<FColorImageViewer::FItem>(FPrivateToken(), InSavedItem)
```

<a id="sym-459490"></a>

## UE::MediaViewer::Private::FColorImageViewer::FItem::LoadFromString

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.cpp, строка 41 · function

```
FLinearColor UE::MediaViewer::Private::FColorImageViewer::FItem::LoadFromString(const FString & InString)
```

Границы Ctags · строки 41–51

```
43 Объявляет — FLinearColor Color = FLinearColor::Black;
45 Если (!InString.IsEmpty())
47   Вызывает Color.InitFromString(InString)
50 Возвращает Color
```

<a id="sym-459491"></a>

## UE::MediaViewer::Private::FColorImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.cpp, строка 53 · function

```
UE::MediaViewer::Private::FColorImageViewer::FItem::FItem(const FText & InName,const FText & InToolTip,const FLinearColor & InColor)
```

Границы Ctags · строки 53–56

```
55 Пустое тело функции.
```

<a id="sym-459492"></a>

## UE::MediaViewer::Private::FColorImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.cpp, строка 58 · function

```
UE::MediaViewer::Private::FColorImageViewer::FItem::FItem(const FGuid & InId,const FText & InName,const FText & InToolTip,const FLinearColor & InColor)
```

Границы Ctags · строки 58–61

```
60 Пустое тело функции.
```

<a id="sym-459493"></a>

## UE::MediaViewer::Private::FColorImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.cpp, строка 63 · function

```
UE::MediaViewer::Private::FColorImageViewer::FItem::FItem(FPrivateToken && InPrivateToken,const FMediaViewerLibraryItem & InItem)
```

Границы Ctags · строки 63–66

```
65 Пустое тело функции.
```

<a id="sym-459494"></a>

## UE::MediaViewer::Private::FColorImageViewer::FItem::GetItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.cpp, строка 68 · function

```
FName UE::MediaViewer::Private::FColorImageViewer::FItem::GetItemType() const
```

Границы Ctags · строки 68–71

```
70 Возвращает FColorImageViewer::ItemTypeName
```

<a id="sym-459495"></a>

## UE::MediaViewer::Private::FColorImageViewer::FItem::GetItemTypeDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.cpp, строка 73 · function

```
FText UE::MediaViewer::Private::FColorImageViewer::FItem::GetItemTypeDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "Color", "Color". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 73–76

```
75 Возвращает LOCTEXT("Color", "Color")
```

<a id="sym-459496"></a>

## UE::MediaViewer::Private::FColorImageViewer::FItem::CreateThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.cpp, строка 78 · function

```
TSharedPtr<FSlateBrush> UE::MediaViewer::Private::FColorImageViewer::FItem::CreateThumbnail()
```

Границы Ctags · строки 78–88

```
80 Если (StringValue.IsEmpty())
82   Возвращает nullptr
85 Объявляет — TSharedRef<FSlateColorBrush> ThumbnailBrush = MakeShared<FSlateColorBrush>(LoadFromString(StringValue));
87 Возвращает ThumbnailBrush
```

<a id="sym-459497"></a>

## UE::MediaViewer::Private::FColorImageViewer::FItem::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.cpp, строка 90 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FColorImageViewer::FItem::CreateImageViewer() const
```

Границы Ctags · строки 90–103

```
92 Если (StringValue.IsEmpty())
94   Возвращает nullptr
97 Если (Id.IsValid())
99   Возвращает MakeShared<FColorImageViewer>(Id, LoadFromString(StringValue), Name)
102 Возвращает MakeShared<FColorImageViewer>(LoadFromString(StringValue), Name)
```

<a id="sym-459498"></a>

## UE::MediaViewer::Private::FColorImageViewer::FItem::Clone

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.cpp, строка 105 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FColorImageViewer::FItem::Clone() const
```

Границы Ctags · строки 105–108

```
107 Возвращает MakeShared<FColorImageViewer::FItem>(FPrivateToken(), *this)
```

<a id="sym-459499"></a>

## UE::MediaViewer::Private::FColorImageViewer::FColorImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.cpp, строка 110 · function

```
UE::MediaViewer::Private::FColorImageViewer::FColorImageViewer()
```

AST · строки 110–113

```
111 Инициализирует — : FColorImageViewer(UE::MediaViewer::Private::MakeRandomColor(), LOCTEXT("Color", "Color"))
112 Пустое тело функции.
```

<a id="sym-459500"></a>

## UE::MediaViewer::Private::FColorImageViewer::FColorImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.cpp, строка 115 · function

```
UE::MediaViewer::Private::FColorImageViewer::FColorImageViewer(const FLinearColor & InColor,const FText & InDisplayName)
```

AST · строки 115–118

```
116 Инициализирует — : FColorImageViewer(FGuid::NewGuid(), InColor, InDisplayName)
117 Пустое тело функции.
```

<a id="sym-459501"></a>

## UE::MediaViewer::Private::FColorImageViewer::FColorImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.cpp, строка 120 · function

```
UE::MediaViewer::Private::FColorImageViewer::FColorImageViewer(const FGuid & InId,const FLinearColor & InColor,const FText & InDisplayName)
```

AST · строки 120–130

```
121 Инициализирует — : FMediaImageViewer({ InId, {UE::MediaViewer::Private::BlockSize, UE::MediaViewer::Private::BlockSize}, 1, InDisplayName })
128 Записывает в Brush значение ColorBrush
129 Записывает в GetPaintSettings().Tint значение InColor
```

<a id="sym-459502"></a>

## UE::MediaViewer::Private::FColorImageViewer::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.cpp, строка 132 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FColorImageViewer::CreateLibraryItem() const
```

AST · строки 132–135

```
134 Возвращает MakeShared<FColorImageViewer::FItem>(ImageInfo.Id, ImageInfo.DisplayName, ImageInfo.DisplayName, GetPaintSettings().Tint)
```

<a id="sym-459503"></a>

## UE::MediaViewer::Private::FColorImageViewer::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.cpp, строка 137 · function

```
TOptional<TVariant<FColor,FLinearColor>> UE::MediaViewer::Private::FColorImageViewer::GetPixelColor(const FIntPoint & InPixelCoords,int32 InMipLevel) const
```

AST · строки 137–149

```
139 Объявляет — using namespace UE::MediaViewer::Private;
141 Если (InPixelCoords.X >= 0 && InPixelCoords.Y >= 0 && InPixelCoords.X < BlockSize && InPixelCoords.Y < BlockSize)
143   Объявляет — TVariant<FColor, FLinearColor> ColorVariant;
144   Вызывает ColorVariant.Set<FLinearColor>(GetPaintSettings().Tint)
145   Возвращает ColorVariant
148 Возвращает {}
```

<a id="sym-459504"></a>

## UE::MediaViewer::Private::FColorImageViewer::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.cpp, строка 151 · function

```
FString UE::MediaViewer::Private::FColorImageViewer::GetReferencerName() const
```

AST · строки 151–155

```
153 Объявляет — static const FString ReferencerName = TEXT("FColorImageViewer");
154 Возвращает ReferencerName
```

<a id="sym-459505"></a>

## UE::MediaViewer::Private::FColorImageViewer::FFactory::FFactory

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 20 · function

```
UE::MediaViewer::Private::FColorImageViewer::FFactory::FFactory()
```

Выполняет присваивание Priority из 10000. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в Priority значение 10000
```

<a id="sym-459506"></a>

## UE::MediaViewer::Private::FColorImageViewer::FFactory::SupportsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 25 · function

```
bool UE::MediaViewer::Private::FColorImageViewer::FFactory::SupportsAsset(const FAssetData & InAssetData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-459507"></a>

## UE::MediaViewer::Private::FColorImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 26 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FColorImageViewer::FFactory::CreateImageViewer(const FAssetData & InAssetData) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 26–26

```
26 Возвращает nullptr
```

<a id="sym-459508"></a>

## UE::MediaViewer::Private::FColorImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 27 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FColorImageViewer::FFactory::CreateLibraryItem(const FAssetData & InAssetData) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 27–27

```
27 Возвращает nullptr
```

<a id="sym-459509"></a>

## UE::MediaViewer::Private::FColorImageViewer::FFactory::SupportsObject

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 29 · function

```
bool UE::MediaViewer::Private::FColorImageViewer::FFactory::SupportsObject(TNotNull<UObject * > InObject) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-459510"></a>

## UE::MediaViewer::Private::FColorImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 30 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FColorImageViewer::FFactory::CreateImageViewer(TNotNull<UObject * > InObject) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 30–30

```
30 Возвращает nullptr
```

<a id="sym-459511"></a>

## UE::MediaViewer::Private::FColorImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 31 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FColorImageViewer::FFactory::CreateLibraryItem(TNotNull<UObject * > InObject) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 31–31

```
31 Возвращает nullptr
```

<a id="sym-459512"></a>

## UE::MediaViewer::Private::FColorImageViewer::FFactory::SupportsItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 33 · prototype

```
bool UE::MediaViewer::Private::FColorImageViewer::FFactory::SupportsItemType(FName InItemType) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459488)

<a id="sym-459513"></a>

## UE::MediaViewer::Private::FColorImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 34 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FColorImageViewer::FFactory::CreateLibraryItem(const FMediaViewerLibraryItem & InSavedItem) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459489)

<a id="sym-459514"></a>

## UE::MediaViewer::Private::FColorImageViewer::FItem::LoadFromString

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 39 · prototype

```
FLinearColor UE::MediaViewer::Private::FColorImageViewer::FItem::LoadFromString(const FString & InString)
```

[Разбор связанной реализации](symbols-0460.md#sym-459490)

<a id="sym-459515"></a>

## UE::MediaViewer::Private::FColorImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 41 · prototype

```
UE::MediaViewer::Private::FColorImageViewer::FItem::FItem(const FText & InName,const FText & InToolTip,const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0460.md#sym-459491)

<a id="sym-459516"></a>

## UE::MediaViewer::Private::FColorImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 43 · prototype

```
UE::MediaViewer::Private::FColorImageViewer::FItem::FItem(const FGuid & InId,const FText & InName,const FText & InToolTip,const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-0460.md#sym-459492)

<a id="sym-459517"></a>

## UE::MediaViewer::Private::FColorImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 45 · prototype

```
UE::MediaViewer::Private::FColorImageViewer::FItem::FItem(FPrivateToken && InPrivateToken,const FMediaViewerLibraryItem & InItem)
```

[Разбор связанной реализации](symbols-0460.md#sym-459493)

<a id="sym-459518"></a>

## UE::MediaViewer::Private::FColorImageViewer::FItem::~FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 47 · prototype

```
UE::MediaViewer::Private::FColorImageViewer::FItem::~FItem()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-459519"></a>

## UE::MediaViewer::Private::FColorImageViewer::FItem::GetItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 50 · prototype

```
FName UE::MediaViewer::Private::FColorImageViewer::FItem::GetItemType() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459494)

Комментарий исходника

```
~ Begin FMediaViewerLibraryItem
```

<a id="sym-459520"></a>

## UE::MediaViewer::Private::FColorImageViewer::FItem::GetItemTypeDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 51 · prototype

```
FText UE::MediaViewer::Private::FColorImageViewer::FItem::GetItemTypeDisplayName() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459495)

<a id="sym-459521"></a>

## UE::MediaViewer::Private::FColorImageViewer::FItem::CreateThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 52 · prototype

```
TSharedPtr<FSlateBrush> UE::MediaViewer::Private::FColorImageViewer::FItem::CreateThumbnail()
```

[Разбор связанной реализации](symbols-0460.md#sym-459496)

<a id="sym-459522"></a>

## UE::MediaViewer::Private::FColorImageViewer::FItem::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 53 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FColorImageViewer::FItem::CreateImageViewer() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459497)

<a id="sym-459523"></a>

## UE::MediaViewer::Private::FColorImageViewer::FItem::Clone

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 54 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FColorImageViewer::FItem::Clone() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459498)

<a id="sym-459524"></a>

## UE::MediaViewer::Private::FColorImageViewer::FColorImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 60 · prototype

```
UE::MediaViewer::Private::FColorImageViewer::FColorImageViewer()
```

[Разбор связанной реализации](symbols-0460.md#sym-459499)

<a id="sym-459525"></a>

## UE::MediaViewer::Private::FColorImageViewer::FColorImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 61 · prototype

```
UE::MediaViewer::Private::FColorImageViewer::FColorImageViewer(const FLinearColor & InColor,const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-0460.md#sym-459500)

<a id="sym-459526"></a>

## UE::MediaViewer::Private::FColorImageViewer::FColorImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 62 · prototype

```
UE::MediaViewer::Private::FColorImageViewer::FColorImageViewer(const FGuid & InId,const FLinearColor & InColor,const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-0460.md#sym-459501)

<a id="sym-459527"></a>

## UE::MediaViewer::Private::FColorImageViewer::~FColorImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 64 · prototype

```
UE::MediaViewer::Private::FColorImageViewer::~FColorImageViewer()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-459528"></a>

## UE::MediaViewer::Private::FColorImageViewer::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 67 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FColorImageViewer::CreateLibraryItem() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459502)

Комментарий исходника

```
~ Begin FMediaImageViewer
```

<a id="sym-459529"></a>

## UE::MediaViewer::Private::FColorImageViewer::SupportsMip

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 68 · function

```
bool UE::MediaViewer::Private::FColorImageViewer::SupportsMip() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-459530"></a>

## UE::MediaViewer::Private::FColorImageViewer::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 69 · prototype

```
TOptional<TVariant<FColor,FLinearColor>> UE::MediaViewer::Private::FColorImageViewer::GetPixelColor(const FIntPoint & InPixelCoords,int32 InMipLevel) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459503)

<a id="sym-459531"></a>

## UE::MediaViewer::Private::FColorImageViewer::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/ColorImageViewer.h, строка 73 · prototype

```
FString UE::MediaViewer::Private::FColorImageViewer::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459504)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-459532"></a>

## UE::MediaViewer::Private::LevelEditorViewport::GetTabIndex

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 29 · function

```
int32 UE::MediaViewer::Private::LevelEditorViewport::GetTabIndex(const FString & InValue)
```

AST · строки 29–38

```
31 Если (InValue.Len() > 1 && InValue[1] == TEXT('_') && InValue[0] >= TEXT('0') && InValue[0] <= TEXT('3'))
34   Возвращает InValue[0] - TEXT('0')
37 Возвращает 0
```

<a id="sym-459533"></a>

## UE::MediaViewer::Private::LevelEditorViewport::GetViewportIndex

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 40 · function

```
int32 UE::MediaViewer::Private::LevelEditorViewport::GetViewportIndex(const FString & InValue)
```

AST · строки 40–63

```
42 Объявляет — const int32 LastIndex = InValue.Len() - 1;
44 Цикл — for (int32 Index = LastIndex; Index >= 0; --Index)
46   Если (InValue[Index] >= TEXT('0') && InValue[Index] <= TEXT('9'))
48     Переходит к следующей итерации — continue;
52   Если (Index == LastIndex)
54     Возвращает 0
58   Возвращает FCString::Atoi(*InValue.Mid(Index + 1))
62 Возвращает FCString::Atoi(*InValue)
```

<a id="sym-459534"></a>

## UE::MediaViewer::Private::ConfigKeyToStringValue

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 70 · function

```
FString UE::MediaViewer::Private::ConfigKeyToStringValue(const FString & InConfigKey)
```

AST · строки 70–73

```
72 Возвращает InConfigKey
```

<a id="sym-459535"></a>

## UE::MediaViewer::Private::GetViewportDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 76 · function

```
FText UE::MediaViewer::Private::GetViewportDisplayName(const FString & InViewportValue)
```

AST · строки 76–86

```
78 Объявляет — using namespace LevelEditorViewport;
80 Объявляет — const int32 TabIndex = GetTabIndex(InViewportValue);
81 Объявляет — const int32 ViewportIndex = GetViewportIndex(InViewportValue);
83 Возвращает FText::FromString(FString(TEXT("Tab")) + FString::FromInt(TabIndex + 1) + TEXT(":") + FString(TEXT("Viewport")) + FString::FromInt(ViewportIndex + 1))
```

<a id="sym-459536"></a>

## UE::MediaViewer::Private::GetViewportTooltip

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 88 · function

```
FText UE::MediaViewer::Private::GetViewportTooltip(const FString & InViewportValue)
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает FText::GetEmpty()
```

<a id="sym-459537"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::SupportsItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 95 · function

```
bool UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::SupportsItemType(FName InItemType) const
```

Результат определяет оператор == для левого операнда InItemType и правого операнда ItemTypeName.

Границы Ctags · строки 95–98

```
97 Возвращает InItemType == ItemTypeName
```

<a id="sym-459538"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 100 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::CreateLibraryItem(const FMediaViewerLibraryItem & InSavedItem) const
```

Границы Ctags · строки 100–103

```
102 Возвращает MakeShared<FLevelEditorViewportImageViewer::FItem>(FPrivateToken(), InSavedItem)
```

<a id="sym-459539"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetIdForViewport

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 105 · function

```
FGuid UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetIdForViewport(const FString & InConfigKey,bool bCreateIfInvalid)
```

Границы Ctags · строки 105–131

```
107 Если (!InConfigKey.IsEmpty())
109   Объявляет — using namespace LevelEditorViewport;
111   Объявляет — const int32 TabIndex = FMath::Clamp(GetTabIndex(InConfigKey), 0, 3);
112   Объявляет — const int32 ViewportIndex = FMath::Clamp(GetViewportIndex(InConfigKey), 0, 3);
114   Если (TabIndex == 0)
116     Возвращает ViewportGuids[ViewportIndex]
119   Объявляет — FGuid ViewportGuid = ViewportGuids[ViewportIndex];
120   Обновляет ViewportGuid.D операцией += с TabIndex
122   Возвращает ViewportGuid
125 Если (bCreateIfInvalid)
127   Возвращает FGuid::NewGuid()
130 Возвращает FGuid()
```

<a id="sym-459540"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetViewportFromConfigKey

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 133 · function

```
TSharedPtr<FSceneViewport> UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetViewportFromConfigKey(const FString & InConfigKey)
```

Границы Ctags · строки 133–136

```
135 Возвращает GetViewportFromStringValue(ConfigKeyToStringValue(InConfigKey))
```

<a id="sym-459541"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetViewportFromStringValue

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 138 · function

```
TSharedPtr<FSceneViewport> UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetViewportFromStringValue(const FString & InStringValue)
```

Границы Ctags · строки 138–172

```
140 Если (InStringValue.IsEmpty())
142   Возвращает nullptr
145 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().GetModuleChecked<FLevelEditorModule>("LevelEditor");
147 Объявляет — TSharedPtr<ILevelEditor> LevelEditor = LevelEditorModule.GetFirstLevelEditor();
149 Если (!LevelEditor.IsValid())
151   Возвращает nullptr
154 Объявляет — TMap<int32, TArray<TSharedPtr<SLevelViewport>>> Viewports = LevelEditor->GetViewportsByTab();
156 Объявляет — using namespace LevelEditorViewport;
158 Объявляет — const int32 TabIndex = GetTabIndex(InStringValue);
159 Объявляет — const int32 ViewportIndex = GetViewportIndex(InStringValue);
161 Если (!Viewports.Contains(TabIndex))
163   Возвращает nullptr
166 Если (!Viewports[TabIndex].IsValidIndex(ViewportIndex))
168   Возвращает nullptr
171 Возвращает Viewports[TabIndex][ViewportIndex]->GetSharedActiveViewport()
```

<a id="sym-459542"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 174 · function

```
UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::FItem(const FString & InConfigKey)
```

Границы Ctags · строки 174–177

```
176 Пустое тело функции.
```

<a id="sym-459543"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 179 · function

```
UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::FItem(const FGuid & InId,const FString & InConfigKey)
```

Границы Ctags · строки 179–182

```
181 Пустое тело функции.
```

<a id="sym-459544"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 184 · function

```
UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::FItem(FPrivateToken && InPrivateToken,const FMediaViewerLibraryItem & InItem)
```

Границы Ctags · строки 184–187

```
186 Пустое тело функции.
```

<a id="sym-459545"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 189 · function

```
FName UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetItemType() const
```

Границы Ctags · строки 189–192

```
191 Возвращает FLevelEditorViewportImageViewer::ItemTypeName
```

<a id="sym-459546"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetItemTypeColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 194 · function

```
FSlateColor UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetItemTypeColor() const
```

Границы Ctags · строки 194–197

```
196 Возвращает GetClassColor(UWorld::StaticClass())
```

<a id="sym-459547"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetItemTypeDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 199 · function

```
FText UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetItemTypeDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "LevelEditorViewport", "Level Editor Viewport". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 199–202

```
201 Возвращает LOCTEXT("LevelEditorViewport", "Level Editor Viewport")
```

<a id="sym-459548"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::CreateRenderTargetThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 204 · function

```
UTextureRenderTarget2D * UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::CreateRenderTargetThumbnail()
```

Границы Ctags · строки 204–229

```
206 Если (StringValue.IsEmpty())
208   Возвращает nullptr
211 Объявляет — TSharedPtr<FSceneViewport> Viewport = GetViewportFromStringValue(StringValue);
213 Если (!Viewport.IsValid())
215   Возвращает nullptr
218 Объявляет — const FIntPoint RenderTargetSize = {128, 128};
219 Объявляет — UTextureRenderTarget2D* RenderTarget = FMediaViewerUtils::CreateRenderTarget(RenderTargetSize, /* Transparent */ false);
221 Вызывает RenderViewport( TNotNull<FViewport*>(Viewport.Get()), TNotNull<UTextureRenderTarget2D*>(RenderTarget), FRenderComplete(), /* Resize render target */ true )
228 Возвращает RenderTarget
```

<a id="sym-459549"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::CreateThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 231 · function

```
TSharedPtr<FSlateBrush> UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::CreateThumbnail()
```

Границы Ctags · строки 231–243

```
233 Объявляет — UTextureRenderTarget2D* RenderTarget = CreateRenderTargetThumbnail();
235 Если (!RenderTarget)
237   Возвращает nullptr
240 Объявляет — TSharedRef<FSlateImageBrush> ThumbnailBrush = MakeShared<FStrongSlateImageBrush>(RenderTarget, FVector2D(RenderTarget->GetSurfaceWidth(), RenderTarget->GetSurfaceDepth()));
242 Возвращает ThumbnailBrush
```

<a id="sym-459550"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 245 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::CreateImageViewer() const
```

Границы Ctags · строки 245–258

```
247 Если (StringValue.IsEmpty())
249   Возвращает nullptr
252 Если (Id.IsValid())
254   Возвращает MakeShared<FLevelEditorViewportImageViewer>(Id, StringValue)
257 Возвращает MakeShared<FLevelEditorViewportImageViewer>(StringValue)
```

<a id="sym-459551"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::Clone

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 260 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::Clone() const
```

Границы Ctags · строки 260–268

```
262 Если (StringValue.IsEmpty())
264   Возвращает nullptr
267 Возвращает MakeShared<FLevelEditorViewportImageViewer::FItem>(FPrivateToken(), *this)
```

<a id="sym-459552"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FLevelEditorViewportImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 270 · function

```
UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FLevelEditorViewportImageViewer(const FString & InViewportValue)
```

AST · строки 270–273

```
271 Инициализирует — : FLevelEditorViewportImageViewer(FItem::GetIdForViewport(InViewportValue, /* Create id if invalid */ true), InViewportValue)
272 Пустое тело функции.
```

<a id="sym-459553"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FLevelEditorViewportImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 275 · function

```
UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FLevelEditorViewportImageViewer(const FGuid & InId,const FString & InViewportValue)
```

AST · строки 275–279

```
276 Инициализирует — : FSceneViewportImageViewer(InId, FItem::GetViewportFromConfigKey(InViewportValue), GetViewportDisplayName(InViewportValue)) , StringValue(ConfigKeyToStringValue(InViewportValue))
278 Пустое тело функции.
```

<a id="sym-459554"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 281 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FLevelEditorViewportImageViewer::CreateLibraryItem() const
```

AST · строки 281–284

```
283 Возвращает MakeShared<FItem>(ImageInfo.Id, StringValue)
```

<a id="sym-459555"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::PaintImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.cpp, строка 286 · function

```
void UE::MediaViewer::Private::FLevelEditorViewportImageViewer::PaintImage(FMediaImageSlatePaintParams & InPaintParams,const FMediaImageSlatePaintGeometry & InPaintGeometry)
```

AST · строки 286–306

```
288 Если (ViewportSettings.bRealTime && !ViewportWeak.IsValid())
290   Если (StringValue.IsEmpty())
292     Завершает вызов без значения
295   Объявляет — TSharedPtr<FSceneViewport> NewViewport = FItem::GetViewportFromStringValue(StringValue);
297   Если (!NewViewport.IsValid())
299     Завершает вызов без значения
302   Записывает в ViewportWeak значение NewViewport
305 Вызывает FSceneViewportImageViewer::PaintImage(InPaintParams, InPaintGeometry)
```

<a id="sym-459556"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::FFactory

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 17 · function

```
UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::FFactory()
```

Выполняет присваивание Priority из 5000. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в Priority значение 5000
```

<a id="sym-459557"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::SupportsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 22 · function

```
bool UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::SupportsAsset(const FAssetData & InAssetData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–22

```
22 Возвращает false
```

<a id="sym-459558"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 23 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::CreateImageViewer(const FAssetData & InAssetData) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 23–23

```
23 Возвращает nullptr
```

<a id="sym-459559"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 24 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::CreateLibraryItem(const FAssetData & InAssetData) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 24–24

```
24 Возвращает nullptr
```

<a id="sym-459560"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::SupportsObject

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 26 · function

```
bool UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::SupportsObject(TNotNull<UObject * > InObject) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-459561"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 27 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::CreateImageViewer(TNotNull<UObject * > InObject) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 27–27

```
27 Возвращает nullptr
```

<a id="sym-459562"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 28 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::CreateLibraryItem(TNotNull<UObject * > InObject) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 28–28

```
28 Возвращает nullptr
```

<a id="sym-459563"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::SupportsItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 30 · prototype

```
bool UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::SupportsItemType(FName InItemType) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459537)

<a id="sym-459564"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 31 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FFactory::CreateLibraryItem(const FMediaViewerLibraryItem & InSavedItem) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459538)

<a id="sym-459565"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetIdForViewport

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 36 · prototype

```
FGuid UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetIdForViewport(const FString & InConfigKey,bool bCreateIfInvalid)
```

[Разбор связанной реализации](symbols-0460.md#sym-459539)

<a id="sym-459566"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetViewportFromConfigKey

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 37 · prototype

```
TSharedPtr<FSceneViewport> UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetViewportFromConfigKey(const FString & InConfigKey)
```

[Разбор связанной реализации](symbols-0460.md#sym-459540)

<a id="sym-459567"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetViewportFromStringValue

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 38 · prototype

```
TSharedPtr<FSceneViewport> UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetViewportFromStringValue(const FString & InStringValue)
```

[Разбор связанной реализации](symbols-0460.md#sym-459541)

<a id="sym-459568"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 40 · prototype

```
UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::FItem(const FString & InConfigKey)
```

[Разбор связанной реализации](symbols-0460.md#sym-459542)

<a id="sym-459569"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 42 · prototype

```
UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::FItem(const FGuid & InId,const FString & InConfigKey)
```

[Разбор связанной реализации](symbols-0460.md#sym-459543)

<a id="sym-459570"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 44 · prototype

```
UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::FItem(FPrivateToken && InPrivateToken,const FMediaViewerLibraryItem & InItem)
```

[Разбор связанной реализации](symbols-0460.md#sym-459544)

<a id="sym-459571"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::~FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 46 · prototype

```
UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::~FItem()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-459572"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 49 · prototype

```
FName UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetItemType() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459545)

Комментарий исходника

```
~ Begin FMediaViewerLibraryItem
```

<a id="sym-459573"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetItemTypeDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 50 · prototype

```
FText UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetItemTypeDisplayName() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459547)

<a id="sym-459574"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetItemTypeColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 51 · prototype

```
FSlateColor UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::GetItemTypeColor() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459546)

<a id="sym-459575"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::CreateThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 52 · prototype

```
TSharedPtr<FSlateBrush> UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::CreateThumbnail()
```

[Разбор связанной реализации](symbols-0460.md#sym-459549)

<a id="sym-459576"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 53 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::CreateImageViewer() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459550)

<a id="sym-459577"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::Clone

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 54 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::Clone() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459551)

<a id="sym-459578"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::CreateRenderTargetThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 58 · prototype

```
UTextureRenderTarget2D * UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FItem::CreateRenderTargetThumbnail()
```

[Разбор связанной реализации](symbols-0460.md#sym-459548)

<a id="sym-459579"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FLevelEditorViewportImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 64 · prototype

```
UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FLevelEditorViewportImageViewer(const FString & InStringValue)
```

[Разбор связанной реализации](symbols-0460.md#sym-459552)

Комментарий исходника

```
InStringValue should be Viewport0 to Viewport3
```

<a id="sym-459580"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FLevelEditorViewportImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 65 · prototype

```
UE::MediaViewer::Private::FLevelEditorViewportImageViewer::FLevelEditorViewportImageViewer(const FGuid & InId,const FString & InStringValue)
```

[Разбор связанной реализации](symbols-0460.md#sym-459553)

<a id="sym-459581"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 68 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FLevelEditorViewportImageViewer::CreateLibraryItem() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459554)

Комментарий исходника

```
~ Begin FMediaImageViewer
```

<a id="sym-459582"></a>

## UE::MediaViewer::Private::FLevelEditorViewportImageViewer::PaintImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/LevelEditorViewportImageViewer.h, строка 75 · prototype

```
void UE::MediaViewer::Private::FLevelEditorViewportImageViewer::PaintImage(FMediaImageSlatePaintParams & InPaintParams,const FMediaImageSlatePaintGeometry & InPaintGeometry)
```

[Разбор связанной реализации](symbols-0460.md#sym-459555)

Комментарий исходника

```
~ Begin FMediaImageViewer
```

<a id="sym-459583"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::SupportsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 29 · function

```
bool UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::SupportsAsset(const FAssetData & InAssetData) const
```

Границы Ctags · строки 29–64

```
31 Если (InAssetData.AssetClassPath == UMaterial::StaticClass()->GetClassPathName())
33   Возвращает InAssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UMaterial, MaterialDomain)) == TEXT("MD_UI")
35 Иначе
35   Если (InAssetData.AssetClassPath == UMaterialInstanceConstant::StaticClass()->GetClassPathName() || InAssetData.AssetClassPath == UMaterialInstanceDynamic::StaticClass()->GetClassPathName())
38     Объявляет — FAssetRegistryModule& AssetRegistry = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
39     Объявляет — FAssetData CurrentData = InAssetData;
40     Объявляет — int32 ParentCount = 0;
41     Объявляет — constexpr int32 MaxParentCheck = 20;
43     Цикл с условием — while (CurrentData.IsValid() && CurrentData.AssetClassPath != UMaterial::StaticClass()->GetClassPathName())
45       Объявляет — FName Parent = CurrentData.GetTagValueRef<FName>(GET_MEMBER_NAME_CHECKED(UMaterialInstance, Parent));
46       Записывает в CurrentData значение AssetRegistry.Get().GetAssetByObjectPath(FSoftObjectPath(Parent.ToString()))
48       Операция — ++ParentCount
50       Если (ParentCount >= MaxParentCheck)
52         Вызывает UE_LOGF(LogMediaViewer, Error, "Unable to resolve material parent for \"%ls\".", *InAssetData.GetObjectPathString())
53         Выходит из ближайшего цикла или switch — break;
57     Если (CurrentData.IsValid())
59       Возвращает CurrentData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UMaterial, MaterialDomain)) == TEXT("MD_UI")
63 Возвращает false
```

<a id="sym-459584"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 66 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::CreateImageViewer(const FAssetData & InAssetData) const
```

Границы Ctags · строки 66–74

```
68 Если (UObject* Object = InAssetData.GetAsset())
70   Возвращает CreateImageViewer(TNotNull<UObject*>(Object))
73 Возвращает nullptr
```

<a id="sym-459585"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 76 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::CreateLibraryItem(const FAssetData & InAssetData) const
```

Границы Ctags · строки 76–84

```
78 Если (UObject* Object = InAssetData.GetAsset())
80   Возвращает CreateLibraryItem(TNotNull<UObject*>(Object))
83 Возвращает nullptr
```

<a id="sym-459586"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::SupportsObject

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 86 · function

```
bool UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::SupportsObject(TNotNull<UObject * > InObject) const
```

Границы Ctags · строки 86–94

```
88 Если (UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(InObject))
90   Возвращает MaterialInterface->IsUIMaterial()
93 Возвращает false
```

<a id="sym-459587"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 96 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::CreateImageViewer(TNotNull<UObject * > InObject) const
```

Границы Ctags · строки 96–104

```
98 Если (UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(InObject))
100   Возвращает MakeShared<FMaterialInterfaceImageViewer>(MaterialInterface)
103 Возвращает nullptr
```

<a id="sym-459588"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 106 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::CreateLibraryItem(TNotNull<UObject * > InObject) const
```

Границы Ctags · строки 106–119

```
108 Если (UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(InObject))
110   Возвращает MakeShared<FMaterialInterfaceImageViewer::FItem>( FMediaImageViewer::GetObjectDisplayName(MaterialInterface), FText::Format(LOCTEXT("ToolTipFromat", "{0} [Material]"), FText::FromString(MaterialInterface->GetPathName())), MaterialInterface->HasAnyFlags(EObjectFlags::RF_Transient) || MaterialInterface->IsIn(GetTransientPackage()), MaterialInterface )
118 Возвращает nullptr
```

<a id="sym-459589"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::SupportsItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 121 · function

```
bool UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::SupportsItemType(FName InItemType) const
```

Результат определяет оператор == для левого операнда InItemType и правого операнда FMaterialInterfaceImageViewer::ItemTypeName.

Границы Ctags · строки 121–124

```
123 Возвращает InItemType == FMaterialInterfaceImageViewer::ItemTypeName
```

<a id="sym-459590"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 126 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::CreateLibraryItem(const FMediaViewerLibraryItem & InSavedItem) const
```

Границы Ctags · строки 126–136

```
128 Объявляет — FAssetData AssetData;
130 Если (IAssetRegistry::Get()->TryGetAssetByObjectPath(InSavedItem.GetStringValue(), AssetData) == UE::AssetRegistry::EExists::Exists)
132   Возвращает MakeShared<FMaterialInterfaceImageViewer::FItem>(FPrivateToken(), InSavedItem)
135 Возвращает nullptr
```

<a id="sym-459591"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 138 · function

```
UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::FItem(const FText & InName,const FText & InToolTip,bool bInTransient,TNotNull<UMaterialInterface * > InMaterial)
```

Границы Ctags · строки 138–141

```
140 Пустое тело функции.
```

<a id="sym-459592"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 143 · function

```
UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::FItem(const FGuid & InId,const FText & InName,const FText & InToolTip,bool bInTransient,TNotNull<UMaterialInterface * > InMaterial)
```

Границы Ctags · строки 143–147

```
146 Пустое тело функции.
```

<a id="sym-459593"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 149 · function

```
UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::FItem(FPrivateToken && InPrivateToken,const FMediaViewerLibraryItem & InItem)
```

Границы Ctags · строки 149–152

```
151 Пустое тело функции.
```

<a id="sym-459594"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::GetItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 154 · function

```
FName UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::GetItemType() const
```

Границы Ctags · строки 154–157

```
156 Возвращает FMaterialInterfaceImageViewer::ItemTypeName
```

<a id="sym-459595"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::GetItemTypeColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 159 · function

```
FSlateColor UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::GetItemTypeColor() const
```

Границы Ctags · строки 159–162

```
161 Возвращает GetClassColor(UMaterial::StaticClass())
```

<a id="sym-459596"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::GetItemTypeDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 164 · function

```
FText UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::GetItemTypeDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "Material", "Material". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 164–167

```
166 Возвращает LOCTEXT("Material", "Material")
```

<a id="sym-459597"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::CreateRenderTargetThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 169 · function

```
UTextureRenderTarget2D * UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::CreateRenderTargetThumbnail()
```

Границы Ctags · строки 169–184

```
171 Если (StringValue.IsEmpty())
173   Возвращает nullptr
176 Объявляет — UMaterialInterface* MaterialInterface = LoadAssetFromString<UMaterialInterface>(StringValue);
178 Если (!MaterialInterface)
180   Возвращает nullptr
183 Возвращает FMediaViewerUtils::RenderMaterial(MaterialInterface)
```

<a id="sym-459598"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::Clone

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 186 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::Clone() const
```

Границы Ctags · строки 186–194

```
188 Если (StringValue.IsEmpty())
190   Возвращает nullptr
193 Возвращает MakeShared<FMaterialInterfaceImageViewer::FItem>(FPrivateToken(), *this)
```

<a id="sym-459599"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::AsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 196 · function

```
TOptional<FAssetData> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::AsAsset() const
```

Границы Ctags · строки 196–207

```
198 Если (UMaterialInterface* MaterialInterface = LoadAssetFromString<UMaterialInterface>(StringValue))
200   Если (MaterialInterface->IsAsset())
202     Возвращает FAssetData(MaterialInterface)
206 Возвращает {}
```

<a id="sym-459600"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::CreateThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 209 · function

```
TSharedPtr<FSlateBrush> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::CreateThumbnail()
```

Границы Ctags · строки 209–226

```
211 Если (StringValue.IsEmpty())
213   Возвращает nullptr
216 Объявляет — UTextureRenderTarget2D* RenderTarget = CreateRenderTargetThumbnail();
218 Если (!RenderTarget)
220   Возвращает nullptr
223 Объявляет — TSharedRef<FSlateImageBrush> ThumbnailBrush = MakeShared<FStrongSlateImageBrush>(RenderTarget, FVector2D(RenderTarget->GetSurfaceWidth(), RenderTarget->GetSurfaceDepth()));
225 Возвращает ThumbnailBrush
```

<a id="sym-459601"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 228 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::CreateImageViewer() const
```

Границы Ctags · строки 228–248

```
230 Если (StringValue.IsEmpty())
232   Возвращает nullptr
235 Объявляет — UMaterialInterface* MaterialInterface = LoadAssetFromString<UMaterialInterface>(StringValue);
237 Если (!MaterialInterface)
239   Возвращает nullptr
242 Если (Id.IsValid())
244   Возвращает MakeShared<FMaterialInterfaceImageViewer>(Id, MaterialInterface)
247 Возвращает MakeShared<FMaterialInterfaceImageViewer>(MaterialInterface)
```

<a id="sym-459602"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FMaterialInterfaceImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 250 · function

```
UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FMaterialInterfaceImageViewer(TNotNull<UMaterialInterface * > InMaterialInterface)
```

AST · строки 250–253

```
251 Инициализирует — : FMaterialInterfaceImageViewer(FGuid::NewGuid(), InMaterialInterface)
252 Пустое тело функции.
```

<a id="sym-459603"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FMaterialInterfaceImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 255 · function

```
UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FMaterialInterfaceImageViewer(const FGuid & InId,TNotNull<UMaterialInterface * > InMaterialInterface)
```

AST · строки 255–270

```
256 Инициализирует — : FMediaImageViewer({ InId, FIntPoint(1, 1), 1, FMediaImageViewer::GetObjectDisplayName(InMaterialInterface) })
263 Обновляет DrawEffects операцией |= с ESlateDrawEffect::PreMultipliedAlpha | ESlateDrawEffect::NoGamma
265 Записывает в MaterialSettings.MaterialInterface значение InMaterialInterface
267 Вызывает CreateBrush()
269 Вызывает UMaterial::OnMaterialCompilationFinished().AddRaw(this, &FMaterialInterfaceImageViewer::OnMaterialCompiled)
```

<a id="sym-459604"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::~FMaterialInterfaceImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 272 · function

```
UE::MediaViewer::Private::FMaterialInterfaceImageViewer::~FMaterialInterfaceImageViewer()
```

AST · строки 272–278

```
274 Если (UObjectInitialized())
276   Вызывает UMaterial::OnMaterialCompilationFinished().RemoveAll(this)
```

<a id="sym-459605"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 280 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::CreateLibraryItem() const
```

AST · строки 280–296

```
282 Объявляет — UMaterialInterface* MaterialInterface = MaterialSettings.MaterialInterface;
284 Если (!MaterialInterface)
286   Возвращает nullptr
289 Возвращает MakeShared<FItem>( ImageInfo.Id, FMediaImageViewer::GetObjectDisplayName(MaterialInterface), FText::Format(LOCTEXT("ToolTipFromat", "{0} [Material]"), FText::FromString(MaterialInterface->GetPathName())), MaterialInterface->HasAnyFlags(EObjectFlags::RF_Transient) || MaterialInterface->IsIn(GetTransientPackage()), MaterialInterface )
```

<a id="sym-459606"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 298 · function

```
TOptional<TVariant<FColor,FLinearColor>> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::GetPixelColor(const FIntPoint & InPixelCoords,int32 InMipLevel) const
```

AST · строки 298–338

```
300 Если (!SampleCache.IsValid() || !SampleCache->IsValid())
302   Возвращает {}
305 Если (InPixelCoords.X < 0 || InPixelCoords.Y < 0)
307   Вызывает SampleCache->Invalidate()
308   Возвращает {}
311 Если (InPixelCoords.X >= ImageInfo.Size.X || InPixelCoords.Y >= ImageInfo.Size.Y)
313   Вызывает SampleCache->Invalidate()
314   Возвращает {}
317 Объявляет — FIntPoint MirroredPixelCoords = InPixelCoords;
319 Если (EnumHasAllFlags(static_cast<EMediaImageMirrorPlane>(PaintSettings.MirrorPlanes), EMediaImageMirrorPlane::Horizontal))
321   Записывает в MirroredPixelCoords.X значение ImageInfo.Size.X - InPixelCoords.X - 1
324 Если (EnumHasAllFlags(static_cast<EMediaImageMirrorPlane>(PaintSettings.MirrorPlanes), EMediaImageMirrorPlane::Vertical))
326   Записывает в MirroredPixelCoords.Y значение ImageInfo.Size.Y - InPixelCoords.Y - 1
329 Если (const FLinearColor* PixelColor = SampleCache->GetPixelColor(MirroredPixelCoords))
331   Объявляет — TVariant<FColor, FLinearColor> PixelColorVariant;
332   Вызывает PixelColorVariant.Set<FLinearColor>(FMediaViewerUtils::CorrectGamma(*PixelColor))
334   Возвращает PixelColorVariant
337 Возвращает {}
```

<a id="sym-459607"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::GetCustomSettingsOnScope

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 340 · function

```
TSharedPtr<FStructOnScope> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::GetCustomSettingsOnScope() const
```

AST · строки 340–346

```
342 Возвращает MakeShared<FStructOnScope>( FMaterialInterfaceImageViewerSettings::StaticStruct(), reinterpret_cast<uint8*>(&const_cast<FMaterialInterfaceImageViewerSettings&>(MaterialSettings)) )
```

<a id="sym-459608"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::PaintImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 348 · function

```
void UE::MediaViewer::Private::FMaterialInterfaceImageViewer::PaintImage(FMediaImageSlatePaintParams & InPaintParams,const FMediaImageSlatePaintGeometry & InPaintGeometry)
```

AST · строки 348–356

```
350 Если (MaterialSettings.bRealTime)
352   Вызывает RenderMaterial()
355 Вызывает FMediaImageViewer::PaintImage(InPaintParams, InPaintGeometry)
```

<a id="sym-459609"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::NotifyPostChange

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 358 · function

```
void UE::MediaViewer::Private::FMaterialInterfaceImageViewer::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

AST · строки 358–372

```
360 Вызывает FMediaImageViewer::NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
362 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
364 Если (MemberName == GET_MEMBER_NAME_CHECKED(FMaterialInterfaceImageViewerSettings, RenderTargetSize))
366   Вызывает CreateBrush()
368 Иначе
368   Если (MemberName == GET_MEMBER_NAME_CHECKED(FMediaImagePaintSettings, MirrorPlanes))
370     Вызывает OnMirrored()
```

<a id="sym-459610"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::OnMirrored

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 374 · function

```
void UE::MediaViewer::Private::FMaterialInterfaceImageViewer::OnMirrored()
```

AST · строки 374–380

```
376 Если (SampleCache.IsValid())
378   Вызывает SampleCache->Invalidate()
```

<a id="sym-459611"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 382 · function

```
FString UE::MediaViewer::Private::FMaterialInterfaceImageViewer::GetReferencerName() const
```

AST · строки 382–386

```
384 Объявляет — static const FString ReferencerName = TEXT("FMaterialInterfaceImageViewer");
385 Возвращает ReferencerName
```

<a id="sym-459612"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 388 · function

```
void UE::MediaViewer::Private::FMaterialInterfaceImageViewer::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 388–396

```
390 Вызывает FMediaImageViewer::AddReferencedObjects(InCollector)
392 Вызывает InCollector.AddPropertyReferencesWithStructARO( FMaterialInterfaceImageViewerSettings::StaticStruct(), &MaterialSettings )
```

<a id="sym-459613"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::CreateBrush

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 398 · function

```
void UE::MediaViewer::Private::FMaterialInterfaceImageViewer::CreateBrush()
```

AST · строки 398–409

```
400 Записывает в ImageInfo.Size.X значение MaterialSettings.RenderTargetSize
401 Записывает в ImageInfo.Size.Y значение MaterialSettings.RenderTargetSize
403 Объявляет — UTextureRenderTarget2D* RenderTarget = FMediaViewerUtils::RenderMaterial(MaterialSettings.MaterialInterface);
404 Записывает в MaterialSettings.RenderTarget значение RenderTarget
406 Записывает в Brush значение MakeShared<FSlateImageBrush>(RenderTarget, FVector2D(ImageInfo.Size.X, ImageInfo.Size.Y))
408 Записывает в SampleCache значение MakeShared<FTextureSampleCache>(RenderTarget, RenderTarget->GetFormat())
```

<a id="sym-459614"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::RenderMaterial

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 411 · function

```
void UE::MediaViewer::Private::FMaterialInterfaceImageViewer::RenderMaterial()
```

AST · строки 411–424

```
413 Если (::IsValid(MaterialSettings.MaterialInterface) && ::IsValid(MaterialSettings.RenderTarget))
415   Записывает в bInvalidatedMipTexture значение true
417   Вызывает FMediaViewerUtils::RenderMaterial(MaterialSettings.MaterialInterface, MaterialSettings.RenderTarget)
419   Если (SampleCache.IsValid())
421     Вызывает SampleCache->MarkDirty()
```

<a id="sym-459615"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::OnMaterialCompiled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 426 · function

```
void UE::MediaViewer::Private::FMaterialInterfaceImageViewer::OnMaterialCompiled(UMaterialInterface * InMaterialInterface)
```

AST · строки 426–469

```
429 Если (MaterialSettings.bRealTime)
431   Завершает вызов без значения
434 Объявляет — UMaterialInterface* MyMaterial = MaterialSettings.MaterialInterface;
436 Если (!::IsValid(MyMaterial))
438   Завершает вызов без значения
441 Объявляет — bool bNeedsRender = false;
443 Если (InMaterialInterface == MyMaterial)
445   Записывает в bNeedsRender значение true
448 Если (UMaterialInstance* MaterialInstance = Cast<UMaterialInstance>(InMaterialInterface))
450   Если (MaterialInstance->GetMaterial() == MyMaterial)
452     Записывает в bNeedsRender значение true
456 Если (!bNeedsRender)
458   Завершает вызов без значения
461 Если (::IsValid(MaterialSettings.RenderTarget))
463   Вызывает RenderMaterial()
465 Иначе
467   Вызывает CreateBrush()
```

<a id="sym-459616"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::OnOwnerCleanup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.cpp, строка 471 · function

```
bool UE::MediaViewer::Private::FMaterialInterfaceImageViewer::OnOwnerCleanup(UObject * InObject)
```

AST · строки 471–487

```
473 Если (InObject && MaterialSettings.MaterialInterface && (MaterialSettings.MaterialInterface == InObject || MaterialSettings.MaterialInterface->IsIn(InObject)))
476   Вызывает SampleCache.Reset()
478   Если (Brush.IsValid())
480     Вызывает Brush->SetResourceObject(nullptr)
483   Возвращает true
486 Возвращает false
```

<a id="sym-459617"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::FFactory

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 45 · function

```
UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::FFactory()
```

Выполняет присваивание Priority из 5000. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–48

```
47 Записывает в Priority значение 5000
```

<a id="sym-459618"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::SupportsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 50 · prototype

```
bool UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::SupportsAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459583)

<a id="sym-459619"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 51 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::CreateImageViewer(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459584)

<a id="sym-459620"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 52 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::CreateLibraryItem(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459585)

<a id="sym-459621"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::SupportsObject

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 54 · prototype

```
bool UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::SupportsObject(TNotNull<UObject * > InObject) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459586)

<a id="sym-459622"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 55 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::CreateImageViewer(TNotNull<UObject * > InObject) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459587)

<a id="sym-459623"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 56 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::CreateLibraryItem(TNotNull<UObject * > InObject) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459588)

<a id="sym-459624"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::SupportsItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 58 · prototype

```
bool UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::SupportsItemType(FName InItemType) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459589)

<a id="sym-459625"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 59 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FFactory::CreateLibraryItem(const FMediaViewerLibraryItem & InSavedItem) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459590)

<a id="sym-459626"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 64 · prototype

```
UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::FItem(const FText & InName,const FText & InToolTip,bool bInTransient,TNotNull<UMaterialInterface * > InMaterial)
```

[Разбор связанной реализации](symbols-0460.md#sym-459591)

<a id="sym-459627"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 66 · prototype

```
UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::FItem(const FGuid & InId,const FText & InName,const FText & InToolTip,bool bInTransient,TNotNull<UMaterialInterface * > InMaterial)
```

[Разбор связанной реализации](symbols-0460.md#sym-459592)

<a id="sym-459628"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 68 · prototype

```
UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::FItem(FPrivateToken && InPrivateToken,const FMediaViewerLibraryItem & InItem)
```

[Разбор связанной реализации](symbols-0460.md#sym-459593)

<a id="sym-459629"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::~FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 70 · prototype

```
UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::~FItem()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-459630"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::GetItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 73 · prototype

```
FName UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::GetItemType() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459594)

Комментарий исходника

```
~ Begin FMediaViewerLibraryItem
```

<a id="sym-459631"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::GetItemTypeDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 74 · prototype

```
FText UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::GetItemTypeDisplayName() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459596)

<a id="sym-459632"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::GetItemTypeColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 75 · prototype

```
FSlateColor UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::GetItemTypeColor() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459595)

<a id="sym-459633"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::CreateThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 76 · prototype

```
TSharedPtr<FSlateBrush> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::CreateThumbnail()
```

[Разбор связанной реализации](symbols-0460.md#sym-459600)

<a id="sym-459634"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 77 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::CreateImageViewer() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459601)

<a id="sym-459635"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::Clone

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 78 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::Clone() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459598)

<a id="sym-459636"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::AsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 79 · prototype

```
TOptional<FAssetData> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::AsAsset() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459599)

<a id="sym-459637"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::CreateRenderTargetThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 83 · prototype

```
UTextureRenderTarget2D * UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FItem::CreateRenderTargetThumbnail()
```

[Разбор связанной реализации](symbols-0460.md#sym-459597)

<a id="sym-459638"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FMaterialInterfaceImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 88 · prototype

```
UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FMaterialInterfaceImageViewer(TNotNull<UMaterialInterface * > InMaterialInterface)
```

[Разбор связанной реализации](symbols-0460.md#sym-459602)

<a id="sym-459639"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FMaterialInterfaceImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 89 · prototype

```
UE::MediaViewer::Private::FMaterialInterfaceImageViewer::FMaterialInterfaceImageViewer(const FGuid & InId,TNotNull<UMaterialInterface * > InMaterialInterface)
```

[Разбор связанной реализации](symbols-0460.md#sym-459603)

<a id="sym-459640"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 94 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::CreateLibraryItem() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459605)

Комментарий исходника

```
~ Begin FMediaImageViewer
```

<a id="sym-459641"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::OnOwnerCleanup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 95 · prototype

```
bool UE::MediaViewer::Private::FMaterialInterfaceImageViewer::OnOwnerCleanup(UObject * InObject)
```

[Разбор связанной реализации](symbols-0460.md#sym-459616)

<a id="sym-459642"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 96 · prototype

```
TOptional<TVariant<FColor,FLinearColor>> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::GetPixelColor(const FIntPoint & InPixelCoords,int32 InMipLevel) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459606)

<a id="sym-459643"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::GetCustomSettingsOnScope

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 97 · prototype

```
TSharedPtr<FStructOnScope> UE::MediaViewer::Private::FMaterialInterfaceImageViewer::GetCustomSettingsOnScope() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459607)

<a id="sym-459644"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::OnMirrored

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 98 · prototype

```
void UE::MediaViewer::Private::FMaterialInterfaceImageViewer::OnMirrored()
```

[Разбор связанной реализации](symbols-0460.md#sym-459610)

<a id="sym-459645"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::PaintImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 99 · prototype

```
void UE::MediaViewer::Private::FMaterialInterfaceImageViewer::PaintImage(FMediaImageSlatePaintParams & InPaintParams,const FMediaImageSlatePaintGeometry & InPaintGeometry)
```

[Разбор связанной реализации](symbols-0460.md#sym-459608)

<a id="sym-459646"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::NotifyPostChange

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 103 · prototype

```
void UE::MediaViewer::Private::FMaterialInterfaceImageViewer::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0460.md#sym-459609)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-459647"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 107 · prototype

```
FString UE::MediaViewer::Private::FMaterialInterfaceImageViewer::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459611)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-459648"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 108 · prototype

```
void UE::MediaViewer::Private::FMaterialInterfaceImageViewer::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0460.md#sym-459612)

<a id="sym-459649"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::CreateBrush

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 115 · prototype

```
void UE::MediaViewer::Private::FMaterialInterfaceImageViewer::CreateBrush()
```

[Разбор связанной реализации](symbols-0460.md#sym-459613)

<a id="sym-459650"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::RenderMaterial

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 117 · prototype

```
void UE::MediaViewer::Private::FMaterialInterfaceImageViewer::RenderMaterial()
```

[Разбор связанной реализации](symbols-0460.md#sym-459614)

<a id="sym-459651"></a>

## UE::MediaViewer::Private::FMaterialInterfaceImageViewer::OnMaterialCompiled

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MaterialInterfaceImageViewer.h, строка 119 · prototype

```
void UE::MediaViewer::Private::FMaterialInterfaceImageViewer::OnMaterialCompiled(UMaterialInterface * InMaterialInterface)
```

[Разбор связанной реализации](symbols-0460.md#sym-459615)

<a id="sym-459652"></a>

## UE::MediaViewer::FMediaImageViewer::BackgroundColorBrush

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 24 · prototype

```
const FSlateColorBrush UE::MediaViewer::FMediaImageViewer::BackgroundColorBrush(FLinearColor::White)
```

Реализация для этой записи пока не установлена.

<a id="sym-459653"></a>

## UE::MediaViewer::FMediaImageViewer::GetObjectDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 26 · function

```
FText UE::MediaViewer::FMediaImageViewer::GetObjectDisplayName(const UObject * InObject)
```

AST · строки 26–46

```
28 Если (!InObject)
30   Возвращает FText::GetEmpty()
33 Если (AActor* Actor = InObject->GetTypedOuter<AActor>())
35   Объявляет — const FString ActorLabel = Actor->GetActorLabel(/* Create if none */ false);
37   Если (ActorLabel.IsEmpty())
39     Возвращает FText::FromName(Actor->GetFName())
42   Возвращает FText::FromString(ActorLabel)
45 Возвращает FText::FromName(InObject->GetFName())
```

<a id="sym-459654"></a>

## UE::MediaViewer::FMediaImageViewer::FMediaImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 48 · function

```
UE::MediaViewer::FMediaImageViewer::FMediaImageViewer(const FMediaImageViewerInfo & InImageInfo)
```

AST · строки 48–53

```
49 Инициализирует — : ImageInfo(InImageInfo) , BackgroundImageBrush(static_cast<UObject*>(nullptr), FVector2D(1)) , Brush(nullptr)
52 Пустое тело функции.
```

<a id="sym-459655"></a>

## UE::MediaViewer::FMediaImageViewer::UpdateId

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 55 · function

```
void UE::MediaViewer::FMediaImageViewer::UpdateId(const FGuid & InId)
```

Выполняет присваивание ImageInfo.Id из InId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в ImageInfo.Id значение InId
```

<a id="sym-459656"></a>

## UE::MediaViewer::FMediaImageViewer::NotifyPostChange

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 60 · function

```
void UE::MediaViewer::FMediaImageViewer::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

AST · строки 60–71

```
62 Вызывает InitBackgroundTexture()
64 Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(FMediaImagePaintSettings, MipOverride) || InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(FMediaImagePaintSettings, bAutoFilteringEnabled) || InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(FMediaImagePaintSettings, AutoFilteringThreshold))
69   Записывает в bInvalidatedMipTexture значение true
```

<a id="sym-459657"></a>

## UE::MediaViewer::FMediaImageViewer::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 73 · function

```
void UE::MediaViewer::FMediaImageViewer::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 73–93

```
75 Если (Brush.IsValid())
77   Если (UObject* Object = Brush->GetResourceObject())
79     Вызывает InCollector.AddPropertyReferencesWithStructARO( FSlateBrush::StaticStruct(), Brush.Get() )
86 Если (UObject* Object = BackgroundImageBrush.GetResourceObject())
88   Вызывает InCollector.AddPropertyReferencesWithStructARO( FSlateBrush::StaticStruct(), &BackgroundImageBrush )
```

<a id="sym-459658"></a>

## UE::MediaViewer::FMediaImageViewer::IsMirrored

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 95 · function

```
bool UE::MediaViewer::FMediaImageViewer::IsMirrored(EMediaImageMirrorPlane InPlane) const
```

AST · строки 95–98

```
97 Возвращает EnumHasAllFlags(static_cast<EMediaImageMirrorPlane>(PaintSettings.MirrorPlanes), InPlane)
```

<a id="sym-459659"></a>

## UE::MediaViewer::FMediaImageViewer::SetMirrored

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 100 · function

```
void UE::MediaViewer::FMediaImageViewer::SetMirrored(EMediaImageMirrorPlane InPlane,bool bInSet)
```

AST · строки 100–117

```
102 Если (IsMirrored(InPlane) == bInSet)
104   Завершает вызов без значения
107 Если (bInSet)
109   Записывает в PaintSettings.MirrorPlanes значение PaintSettings.MirrorPlanes | static_cast<uint8>(InPlane)
111 Иначе
113   Записывает в PaintSettings.MirrorPlanes значение PaintSettings.MirrorPlanes & ~static_cast<uint8>(InPlane)
116 Вызывает OnMirrored()
```

<a id="sym-459660"></a>

## UE::MediaViewer::FMediaImageViewer::GetViewerCenter

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 119 · function

```
FVector2D UE::MediaViewer::FMediaImageViewer::GetViewerCenter(const FVector2D & InViewerSize) const
```

AST · строки 119–122

```
121 Возвращает InViewerSize * 0.5
```

<a id="sym-459661"></a>

## UE::MediaViewer::FMediaImageViewer::GetPaintOffsetForViewerCenter

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 124 · function

```
FVector2D UE::MediaViewer::FMediaImageViewer::GetPaintOffsetForViewerCenter(const FVector2D & InViewerSize) const
```

AST · строки 124–127

```
126 Возвращает GetViewerCenter(InViewerSize) - (FVector2D(ImageInfo.Size.X, ImageInfo.Size.Y) * 0.5 * GetPaintSettings().Scale)
```

<a id="sym-459662"></a>

## UE::MediaViewer::FMediaImageViewer::GetPaintOffset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 129 · function

```
FVector2D UE::MediaViewer::FMediaImageViewer::GetPaintOffset(const FVector2D & InViewerSize,const FVector2D & InViewerPosition) const
```

AST · строки 129–132

```
131 Возвращает GetPaintOffsetForViewerCenter(InViewerSize) + (FVector2D(GetPaintSettings().Offset)) + InViewerPosition
```

<a id="sym-459663"></a>

## UE::MediaViewer::FMediaImageViewer::GetPaintSize

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 134 · function

```
FVector2D UE::MediaViewer::FMediaImageViewer::GetPaintSize() const
```

AST · строки 134–137

```
136 Возвращает FVector2D(ImageInfo.Size.X, ImageInfo.Size.Y) * GetPaintSettings().Scale
```

<a id="sym-459664"></a>

## UE::MediaViewer::FMediaImageViewer::UpdateMipBrush

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 139 · function

```
bool UE::MediaViewer::FMediaImageViewer::UpdateMipBrush()
```

AST · строки 139–226

```
141 Если (!Brush.IsValid())
143   Возвращает false
146 Объявляет — UTexture* BrushTexture = Cast<UTexture>(Brush->GetResourceObject());
148 Если (!BrushTexture)
150   Возвращает false
153 Если (!MipAdjustedMaterial.IsValid())
155   Объявляет — UMaterial* MipAdjustedMaterialBase = LoadObject<UMaterial>(nullptr, Private::FMediaViewerUtils::MipRenderMaterialPath);
156   Вызывает MipAdjustedMaterial.Reset(UMaterialInstanceDynamic::Create(MipAdjustedMaterialBase, GetTransientPackage()))
158   Если (!MipAdjustedMaterial.IsValid())
160     Возвращает false
163   Записывает в bInvalidatedMipTexture значение true
167 Объявляет — const FVector2D RequiredSizeDouble = FVector2D(ImageInfo.Size.X, ImageInfo.Size.Y) / FMath::Max( 1.0, static_cast<float>(FMath::Pow(2.0, PaintSettings.GetMipLevel()) ) );
175 Объявляет — const FIntPoint RequiredSize = { static_cast<int32>(FMath::CeilToInt(RequiredSizeDouble.X)), static_cast<int32>(FMath::CeilToInt(RequiredSizeDouble.Y)) };
180 Если (!MipAdjustedRenderTarget.IsValid())
182   Вызывает MipAdjustedRenderTarget.Reset(Private::FMediaViewerUtils::CreateRenderTarget(RequiredSize, /* Transparent */ true))
184   Если (!MipAdjustedRenderTarget.IsValid())
186     Возвращает false
189   Записывает в MipAdjustedRenderTarget->Filter значение TextureFilter::TF_Nearest
190   Записывает в bInvalidatedMipTexture значение true
193 Иначе
193   Если (MipAdjustedRenderTarget->SizeX != RequiredSize.X || MipAdjustedRenderTarget->SizeY != RequiredSize.Y)
195     Вызывает MipAdjustedRenderTarget->ResizeTarget(RequiredSize.X, RequiredSize.Y)
196     Записывает в bInvalidatedMipTexture значение true
199 Если (!MipAdjustedBrush.IsValid())
201   Записывает в MipAdjustedBrush значение MakeShared<FSlateImageBrush>(MipAdjustedRenderTarget.Get(), RequiredSizeDouble)
204 Иначе
204   Если (!FMath::IsNearlyEqual(MipAdjustedBrush->ImageSize.X, RequiredSize.X) || !FMath::IsNearlyEqual(MipAdjustedBrush->ImageSize.Y, RequiredSize.Y))
207     Вызывает MipAdjustedBrush->SetImageSize(RequiredSizeDouble)
210 Вызывает MipAdjustedMaterial->SetTextureParameterValue(TEXT("Texture"), BrushTexture)
211 Вызывает MipAdjustedMaterial->SetScalarParameterValue(TEXT("MipLevel"), static_cast<float>(PaintSettings.GetMipLevel()))
213 Если (bInvalidatedMipTexture)
216   Объявляет — constexpr Private::EShaderCompileFlags ShaderCompileFlags = Private::EShaderCompileFlags::None;
217   Если (!Private::FMediaViewerUtils::RenderMaterial(MipAdjustedMaterial.Get(), MipAdjustedRenderTarget.Get(), ShaderCompileFlags))
219     Возвращает false
222   Записывает в bInvalidatedMipTexture значение false
225 Возвращает true
```

<a id="sym-459665"></a>

## UE::MediaViewer::FMediaImageViewer::CreateSlateClippingZone

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 228 · function

```
FSlateClippingZone UE::MediaViewer::FMediaImageViewer::CreateSlateClippingZone(const FSlateRect & InCullingRect,float InDPIScale,const FVector2D & InViewerPosition,EOrientation InOrientation,const FFloatRange & InUVRange) const
```

AST · строки 228–268

```
231 Объявляет — constexpr float WindowBorderPadding = 4.f;
233 Объявляет — const float Left = InCullingRect.Left + InViewerPosition.X * InDPIScale + WindowBorderPadding;
234 Объявляет — const float Right = InCullingRect.Right - WindowBorderPadding;
235 Объявляет — const float Top = InCullingRect.Top + InViewerPosition.Y * InDPIScale + WindowBorderPadding;
236 Объявляет — const float Bottom = InCullingRect.Bottom - WindowBorderPadding;
238 Объявляет — FSlateClippingZone ClippingZone;
240 Выбор ветви — switch (InOrientation)
242   Ветка Orient_Horizontal
243     Записывает в ClippingZone.TopLeft.Y значение Top
244     Записывает в ClippingZone.TopRight.Y значение Top
245     Записывает в ClippingZone.BottomLeft.Y значение Bottom
246     Записывает в ClippingZone.BottomRight.Y значение Bottom
248     Записывает в ClippingZone.TopLeft.X значение FMath::Lerp(Left, Right, InUVRange.GetLowerBound().GetValue())
249     Записывает в ClippingZone.TopRight.X значение FMath::Lerp(Left, Right, InUVRange.GetUpperBound().GetValue())
250     Записывает в ClippingZone.BottomLeft.X значение ClippingZone.TopLeft.X
251     Записывает в ClippingZone.BottomRight.X значение ClippingZone.TopRight.X
252     Выходит из ближайшего цикла или switch — break;
254   Ветка Orient_Vertical
255     Записывает в ClippingZone.TopLeft.Y значение FMath::Lerp(Top, Bottom, InUVRange.GetLowerBound().GetValue())
256     Записывает в ClippingZone.BottomLeft.Y значение FMath::Lerp(Top, Bottom, InUVRange.GetUpperBound().GetValue())
257     Записывает в ClippingZone.TopRight.Y значение ClippingZone.TopLeft.Y
258     Записывает в ClippingZone.BottomRight.Y значение ClippingZone.BottomLeft.Y
260     Записывает в ClippingZone.TopLeft.X значение Left
261     Записывает в ClippingZone.BottomLeft.X значение Left
262     Записывает в ClippingZone.TopRight.X значение Right
263     Записывает в ClippingZone.BottomRight.X значение Right
264     Выходит из ближайшего цикла или switch — break;
267 Возвращает ClippingZone
```

<a id="sym-459666"></a>

## UE::MediaViewer::FMediaImageViewer::InitBackgroundTexture

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 270 · function

```
void UE::MediaViewer::FMediaImageViewer::InitBackgroundTexture()
```

AST · строки 270–282

```
272 Если (UTexture* Texture = PanelSettings.BackgroundTexture.LoadSynchronous())
274   Вызывает BackgroundImageBrush.SetResourceObject(Texture)
275   Записывает в BackgroundImageBrush.ImageSize.X значение Texture->GetSurfaceWidth()
276   Записывает в BackgroundImageBrush.ImageSize.Y значение Texture->GetSurfaceHeight()
278 Иначе
280   Вызывает BackgroundImageBrush.SetResourceObject(nullptr)
```

<a id="sym-459667"></a>

## UE::MediaViewer::FMediaImageViewer::Paint

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 284 · function

```
void UE::MediaViewer::FMediaImageViewer::Paint(FMediaImageSlatePaintParams & InPaintParams)
```

AST · строки 284–311

```
286 Объявляет — FVector2D PaintOffset = GetPaintOffset(InPaintParams.ViewerSize, InPaintParams.ViewerPosition);
287 Объявляет — FVector2D PaintSize = GetPaintSize();
288 Объявляет — FPaintGeometry PaintGeometry = InPaintParams.AllottedGeometry.ToPaintGeometry(PaintSize, FSlateLayoutTransform(PaintOffset));
290 Объявляет — const FMediaImageSlatePaintGeometry Geometry = { MoveTemp(PaintOffset), MoveTemp(PaintSize), MoveTemp(PaintGeometry) };
296 Объявляет — const FSlateClippingZone ClippingZone = CreateSlateClippingZone( InPaintParams.MyCullingRect, InPaintParams.DPIScale, InPaintParams.ViewerPosition, InPaintParams.Orientation, InPaintParams.UVRange );
304 Вызывает InPaintParams.DrawElements.PushClip(ClippingZone)
306 Вызывает PaintPanel(InPaintParams, Geometry)
307 Вызывает PaintImage(InPaintParams, Geometry)
308 Вызывает PaintPixelGrid(InPaintParams, Geometry)
310 Вызывает InPaintParams.DrawElements.PopClip()
```

<a id="sym-459668"></a>

## UE::MediaViewer::FMediaImageViewer::PaintPanel

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 313 · function

```
void UE::MediaViewer::FMediaImageViewer::PaintPanel(FMediaImageSlatePaintParams & InPaintParams,const FMediaImageSlatePaintGeometry & InPaintGeometry)
```

AST · строки 313–344

```
315 Объявляет — const FLinearColor AlphaTint = FLinearColor(1.f, 1.f, 1.f, InPaintParams.ImageOpacity);
317 Если (PanelSettings.BackgroundColor.IsSet())
319   Вызывает FSlateDrawElement::MakeBox( InPaintParams.DrawElements, InPaintParams.LayerId, InPaintGeometry.Geometry, &BackgroundColorBrush, ESlateDrawEffect::NoPixelSnapping, PanelSettings.BackgroundColor.GetValue() * AlphaTint )
328   Операция — ++InPaintParams.LayerId
331 Если (BackgroundImageBrush.GetResourceObject())
333   Вызывает FSlateDrawElement::MakeBox( InPaintParams.DrawElements, InPaintParams.LayerId, InPaintGeometry.Geometry, &BackgroundImageBrush, ESlateDrawEffect::NoPixelSnapping, AlphaTint )
342   Операция — ++InPaintParams.LayerId
```

<a id="sym-459669"></a>

## UE::MediaViewer::FMediaImageViewer::PaintImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 346 · function

```
void UE::MediaViewer::FMediaImageViewer::PaintImage(FMediaImageSlatePaintParams & InPaintParams,const FMediaImageSlatePaintGeometry & InPaintGeometry)
```

AST · строки 346–400

```
348 Объявляет — TSharedPtr<FSlateBrush> BrushToUse = Brush;
349 Объявляет — ESlateDrawEffect DrawEffectsToUse = DrawEffects;
351 Объявляет — const bool bShouldDisableFiltering = PaintSettings.bAutoFilteringEnabled && (PaintSettings.Scale >= PaintSettings.AutoFilteringThreshold);
354 Если (SupportsMip() && (PaintSettings.bEnableMipOverride || bShouldDisableFiltering))
356   Если (UpdateMipBrush())
358     Записывает в BrushToUse значение MipAdjustedBrush
359     Записывает в DrawEffectsToUse значение ESlateDrawEffect::NoPixelSnapping | ESlateDrawEffect::NoGamma
363 Если (!BrushToUse.IsValid() || !BrushToUse->GetResourceObject())
365   Завершает вызов без значения
368 Выбор ветви — switch (PaintSettings.MirrorPlanes & static_cast<uint8>(EMediaImageMirrorPlane::TwoDim))
370   Ветка static_cast<uint8>(EMediaImageMirrorPlane::None)
371     Записывает в BrushToUse->Mirroring значение ESlateBrushMirrorType::NoMirror
372     Выходит из ближайшего цикла или switch — break;
374   Ветка static_cast<uint8>(EMediaImageMirrorPlane::Horizontal)
375     Записывает в BrushToUse->Mirroring значение ESlateBrushMirrorType::Horizontal
376     Выходит из ближайшего цикла или switch — break;
378   Ветка static_cast<uint8>(EMediaImageMirrorPlane::Vertical)
379     Записывает в BrushToUse->Mirroring значение ESlateBrushMirrorType::Vertical
380     Выходит из ближайшего цикла или switch — break;
382   Ветка static_cast<uint8>(EMediaImageMirrorPlane::Horizontal | EMediaImageMirrorPlane::Vertical)
383     Записывает в BrushToUse->Mirroring значение ESlateBrushMirrorType::Both
384     Выходит из ближайшего цикла или switch — break;
387 Вызывает FSlateDrawElement::MakeRotatedBox( InPaintParams.DrawElements, InPaintParams.LayerId, InPaintGeometry.Geometry, BrushToUse.Get(), DrawEffectsToUse, GetPaintSettings().Rotation.Yaw * 2.f * PI / 360.f, {}, FSlateDrawElement::ERotationSpace::RelativeToElement, GetPaintSettings().Tint * FLinearColor(1.f, 1.f, 1.f, InPaintParams.ImageOpacity) )
399 Операция — ++InPaintParams.LayerId
```

<a id="sym-459670"></a>

## UE::MediaViewer::FMediaImageViewer::PaintPixelGrid

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 402 · function

```
void UE::MediaViewer::FMediaImageViewer::PaintPixelGrid(FMediaImageSlatePaintParams & InPaintParams,const FMediaImageSlatePaintGeometry & InPaintGeometry)
```

AST · строки 402–466

```
406 Объявляет — const int32 MipLevel = static_cast<int32>(PaintSettings.GetMipLevel());
407 Объявляет — const float CellSize = PaintSettings.Scale * static_cast<float>(1 << MipLevel);
410 Объявляет — const bool bShouldShowGrid = PaintSettings.bPixelGridEnabled && PaintSettings.bAutoFilteringEnabled && (CellSize >= PaintSettings.PixelGridThreshold);
414 Если (!bShouldShowGrid)
416   Завершает вызов без значения
418 Объявляет — const int32 MipWidth = FMath::Max(1, ImageInfo.Size.X >> MipLevel);
419 Объявляет — const int32 MipHeight = FMath::Max(1, ImageInfo.Size.Y >> MipLevel);
421 Объявляет — const FVector2D& Position = InPaintGeometry.Position;
424 Объявляет — const float ClipLeft = FMath::Max(Position.X, InPaintParams.ViewerPosition.X);
425 Объявляет — const float ClipTop = FMath::Max(Position.Y, InPaintParams.ViewerPosition.Y);
426 Объявляет — const float ClipRight = FMath::Min(Position.X + InPaintGeometry.Size.X, InPaintParams.ViewerPosition.X + InPaintParams.ViewerSize.X);
427 Объявляет — const float ClipBottom = FMath::Min(Position.Y + InPaintGeometry.Size.Y, InPaintParams.ViewerPosition.Y + InPaintParams.ViewerSize.Y);
429 Если (ClipLeft >= ClipRight || ClipTop >= ClipBottom)
431   Завершает вызов без значения
435 Объявляет — const int32 FirstCol = FMath::Max(0, FMath::FloorToInt((ClipLeft - Position.X) / CellSize));
436 Объявляет — const int32 LastCol = FMath::Min(MipWidth, FMath::CeilToInt((ClipRight - Position.X) / CellSize));
437 Объявляет — const int32 FirstRow = FMath::Max(0, FMath::FloorToInt((ClipTop - Position.Y) / CellSize));
438 Объявляет — const int32 LastRow = FMath::Min(MipHeight, FMath::CeilToInt((ClipBottom - Position.Y) / CellSize));
440 Объявляет — const FLinearColor GridColor(0.f, 0.f, 0.f, 0.4f);
441 Объявляет — const FPaintGeometry FullGeometry = InPaintParams.AllottedGeometry.ToPaintGeometry();
442 Объявляет — constexpr ESlateDrawEffect DrawEffect = ESlateDrawEffect::NoPixelSnapping;
444 Объявляет — TArray<FVector2D> LinePoints;
445 Вызывает LinePoints.SetNumUninitialized(2)
448 Цикл — for (int32 Col = FirstCol; Col <= LastCol; ++Col)
450   Объявляет — const float X = Position.X + Col * CellSize;
451   Записывает в LinePoints[0] значение FVector2D(X, ClipTop)
452   Записывает в LinePoints[1] значение FVector2D(X, ClipBottom)
453   Вызывает FSlateDrawElement::MakeLines(InPaintParams.DrawElements, InPaintParams.LayerId, FullGeometry, LinePoints, DrawEffect, GridColor, false, 1.f)
457 Цикл — for (int32 Row = FirstRow; Row <= LastRow; ++Row)
459   Объявляет — const float Y = Position.Y + Row * CellSize;
460   Записывает в LinePoints[0] значение FVector2D(ClipLeft, Y)
461   Записывает в LinePoints[1] значение FVector2D(ClipRight, Y)
462   Вызывает FSlateDrawElement::MakeLines(InPaintParams.DrawElements, InPaintParams.LayerId, FullGeometry, LinePoints, DrawEffect, GridColor, false, 1.f)
465 Операция — ++InPaintParams.LayerId
```

<a id="sym-459671"></a>

## UE::MediaViewer::FMediaImageViewer::Paint

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 468 · function

```
void UE::MediaViewer::FMediaImageViewer::Paint(const FMediaImageCanvasPaintParams & InPaintParams)
```

AST · строки 468–482

```
470 Объявляет — const FVector2D CanvasSize = { static_cast<double>(InPaintParams.Canvas->SizeX), static_cast<double>(InPaintParams.Canvas->SizeY) };
475 Объявляет — const FMediaImageCanvasPaintGeometry PaintGeometry = { GetPaintOffset(CanvasSize, FVector2D::ZeroVector), GetPaintSize() };
480 Вызывает PaintPanel(InPaintParams, PaintGeometry)
481 Вызывает PaintImage(InPaintParams, PaintGeometry)
```

<a id="sym-459672"></a>

## UE::MediaViewer::FMediaImageViewer::PaintPanel

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 484 · function

```
void UE::MediaViewer::FMediaImageViewer::PaintPanel(const FMediaImageCanvasPaintParams & InPaintParams,const FMediaImageCanvasPaintGeometry & InPaintGeometry)
```

AST · строки 484–524

```
486 Объявляет — const FLinearColor AlphaTint = FLinearColor(1.f, 1.f, 1.f, InPaintParams.ImageOpacity);
488 Если (PanelSettings.BackgroundColor.IsSet())
490   Объявляет — static TSoftObjectPtr<UTexture> WhiteTexturePtr = TSoftObjectPtr<UTexture>(FSoftObjectPath(TEXT("/Script/Engine.Texture2D'/Engine/EngineResources/WhiteSquareTexture.WhiteSquareTexture'")));
491   Объявляет — UTexture* WhiteTexture = WhiteTexturePtr.LoadSynchronous();
493   Вызывает InPaintParams.Canvas->SetLinearDrawColor(PanelSettings.BackgroundColor.GetValue() * AlphaTint)
495   Вызывает InPaintParams.Canvas->DrawTile( WhiteTexture, InPaintGeometry.Position.X, InPaintGeometry.Position.Y, InPaintGeometry.Size.X, InPaintGeometry.Size.Y, 0, 0, WhiteTexture->GetSurfaceWidth(), WhiteTexture->GetSurfaceHeight() )
507   Вызывает InPaintParams.Canvas->SetLinearDrawColor(FLinearColor::White)
510 Если (UTexture* BackgroundTexture = Cast<UTexture>(BackgroundImageBrush.GetResourceObject()))
512   Вызывает InPaintParams.Canvas->DrawTile( BackgroundTexture, InPaintGeometry.Position.X, InPaintGeometry.Position.Y, InPaintGeometry.Size.X, InPaintGeometry.Size.Y, 0, 0, BackgroundTexture->GetSurfaceWidth(), BackgroundTexture->GetSurfaceHeight() )
```

<a id="sym-459673"></a>

## UE::MediaViewer::FMediaImageViewer::PaintImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaImageViewer.cpp, строка 526 · function

```
void UE::MediaViewer::FMediaImageViewer::PaintImage(const FMediaImageCanvasPaintParams & InPaintParams,const FMediaImageCanvasPaintGeometry & InPaintGeometry)
```

AST · строки 526–653

```
528 Объявляет — TSharedPtr<FSlateBrush> BrushToUse = Brush;
530 Если (SupportsMip() && PaintSettings.bEnableMipOverride)
532   Если (UpdateMipBrush())
534     Записывает в BrushToUse значение MipAdjustedBrush
538 Если (!BrushToUse.IsValid())
540   Завершает вызов без значения
543 Объявляет — const FVector2D CanvasUVRange = FVector2D(0, 1);
545 Выбор ветви — switch (InPaintParams.Orientation)
547   Ветка EOrientation::Orient_Horizontal
549     Объявляет — const FVector2D ImageCanvasUVRange = FVector2D( -InPaintGeometry.Position.X / InPaintGeometry.Size.X, (InPaintParams.Canvas->SizeX - InPaintGeometry.Position.X) / InPaintGeometry.Size.X );
555     Объявляет — const float ImageUVRangeMinX = FMath::Clamp(FMath::GetMappedRangeValueUnclamped( CanvasUVRange, ImageCanvasUVRange, InPaintParams.UVRange.GetLowerBound().GetValue() ), 0, 1);
561     Объявляет — const float ImageUVRangeMaxX = FMath::Clamp(FMath::GetMappedRangeValueUnclamped( CanvasUVRange, ImageCanvasUVRange, InPaintParams.UVRange.GetUpperBound().GetValue() ), 0, 1);
567     Объявляет — const float ImageUVRangeSize = ImageUVRangeMaxX - ImageUVRangeMinX;
569     Объявляет — const float PositionX = InPaintGeometry.Position.X + (ImageUVRangeMinX * InPaintGeometry.Size.X);
570     Объявляет — const float SizeX = InPaintGeometry.Size.X * ImageUVRangeSize;
572     Если (UTexture* ForegroundTexture = Cast<UTexture>(BrushToUse->GetResourceObject()))
574       Вызывает InPaintParams.Canvas->K2_DrawTexture( ForegroundTexture, { PositionX, InPaintGeometry.Position.Y }, { SizeX, InPaintGeometry.Size.Y }, FVector2D(ImageUVRangeMinX, 0), FVector2D(ImageUVRangeSize, 1), GetPaintSettings().Tint * FLinearColor(1.f, 1.f, 1.f, InPaintParams.ImageOpacity), BLEND_Translucent, GetPaintSettings().Rotation.Yaw )
585     Иначе
585       Если (UMaterialInterface* ForegroundMaterial = Cast<UMaterialInterface>(BrushToUse->GetResourceObject()))
587         Вызывает InPaintParams.Canvas->K2_DrawMaterial( ForegroundMaterial, { PositionX, InPaintGeometry.Position.Y }, { SizeX, InPaintGeometry.Size.Y }, FVector2D(ImageUVRangeMinX, 0), FVector2D(ImageUVRangeSize, 1), GetPaintSettings().Rotation.Yaw )
597     Выходит из ближайшего цикла или switch — break;
600   Ветка EOrientation::Orient_Vertical
602     Объявляет — const FVector2D ImageCanvasUVRange = FVector2D( -InPaintGeometry.Position.Y / InPaintGeometry.Size.Y, (InPaintParams.Canvas->SizeY - InPaintGeometry.Position.Y) / InPaintGeometry.Size.Y );
608     Объявляет — const float ImageUVRangeMinY = FMath::Clamp(FMath::GetMappedRangeValueUnclamped( CanvasUVRange, ImageCanvasUVRange, InPaintParams.UVRange.GetLowerBound().GetValue() ), 0, 1);
614     Объявляет — const float ImageUVRangeMaxY = FMath::Clamp(FMath::GetMappedRangeValueUnclamped( CanvasUVRange, ImageCanvasUVRange, InPaintParams.UVRange.GetUpperBound().GetValue() ), 0, 1);
620     Объявляет — const float ImageUVRangeSize = ImageUVRangeMaxY - ImageUVRangeMinY;
622     Объявляет — const float PositionY = InPaintGeometry.Position.Y + (ImageUVRangeMinY * InPaintGeometry.Size.Y);
623     Объявляет — const float SizeY = InPaintGeometry.Size.Y * ImageUVRangeSize;
625     Если (UTexture* ForegroundTexture = Cast<UTexture>(BrushToUse->GetResourceObject()))
627       Вызывает InPaintParams.Canvas->K2_DrawTexture( ForegroundTexture, { InPaintGeometry.Position.X, PositionY }, { InPaintGeometry.Size.X, SizeY }, FVector2D(0, ImageUVRangeMinY), FVector2D(1, ImageUVRangeSize), GetPaintSettings().Tint * FLinearColor(1.f, 1.f, 1.f, InPaintParams.ImageOpacity), BLEND_Translucent, GetPaintSettings().Rotation.Yaw )
638     Иначе
638       Если (UMaterialInterface* ForegroundMaterial = Cast<UMaterialInterface>(BrushToUse->GetResourceObject()))
640         Вызывает InPaintParams.Canvas->K2_DrawMaterial( ForegroundMaterial, { InPaintGeometry.Position.X, PositionY }, { InPaintGeometry.Size.X, SizeY }, FVector2D(0, ImageUVRangeMinY), FVector2D(1, ImageUVRangeSize), GetPaintSettings().Rotation.Yaw )
650     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-459674"></a>

## UE::MediaViewer::Private::GetMediaSourceThumbnailTexture

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 40 · function

```
UTexture2D * UE::MediaViewer::Private::GetMediaSourceThumbnailTexture()
```

AST · строки 40–43

```
42 Возвращает LoadObject<UTexture2D>(GetTransientPackage(), MediaSourceThumbnailTexturePath)
```

<a id="sym-459675"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::SupportsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 48 · function

```
bool UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::SupportsAsset(const FAssetData & InAssetData) const
```

Границы Ctags · строки 48–56

```
50 Если (UClass* Class = InAssetData.GetClass(EResolveClass::Yes))
52   Возвращает Class->IsChildOf<UMediaSource>()
55 Возвращает false
```

<a id="sym-459676"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 58 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::CreateImageViewer(const FAssetData & InAssetData) const
```

Границы Ctags · строки 58–66

```
60 Если (UObject* Object = InAssetData.GetAsset())
62   Возвращает CreateImageViewer(TNotNull<UObject*>(Object))
65 Возвращает nullptr
```

<a id="sym-459677"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 68 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::CreateLibraryItem(const FAssetData & InAssetData) const
```

Границы Ctags · строки 68–76

```
70 Если (UObject* Object = InAssetData.GetAsset())
72   Возвращает CreateLibraryItem(TNotNull<UObject*>(Object))
75 Возвращает nullptr
```

<a id="sym-459678"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::SupportsObject

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 78 · function

```
bool UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::SupportsObject(TNotNull<UObject * > InObject) const
```

Границы Ctags · строки 78–81

```
80 Возвращает InObject->IsA<UMediaSource>()
```

<a id="sym-459679"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 83 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::CreateImageViewer(TNotNull<UObject * > InObject) const
```

Границы Ctags · строки 83–91

```
85 Если (UMediaSource* MediaSource = Cast<UMediaSource>(InObject))
87   Возвращает MakeShared<FMediaSourceImageViewer>(MediaSource, FMediaImageViewer::GetObjectDisplayName(MediaSource))
90 Возвращает nullptr
```

<a id="sym-459680"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 93 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::CreateLibraryItem(TNotNull<UObject * > InObject) const
```

Границы Ctags · строки 93–106

```
95 Если (UMediaSource* MediaSource = Cast<UMediaSource>(InObject))
97   Возвращает MakeShared<FMediaSourceImageViewer::FAssetItem>( FMediaImageViewer::GetObjectDisplayName(MediaSource), FText::Format(LOCTEXT("FactoryToolTipFormat", "{0} [Media Source]"), FText::FromString(MediaSource->GetPathName())), MediaSource->HasAnyFlags(EObjectFlags::RF_Transient) || MediaSource->IsIn(GetTransientPackage()), MediaSource )
105 Возвращает nullptr
```

<a id="sym-459681"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::SupportsItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 108 · function

```
bool UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::SupportsItemType(FName InItemType) const
```

Результат определяет оператор == для левого операнда InItemType и правого операнда FMediaSourceImageViewer::ItemTypeName_Asset.

Границы Ctags · строки 108–111

```
110 Возвращает InItemType == FMediaSourceImageViewer::ItemTypeName_Asset
```

<a id="sym-459682"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 113 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::CreateLibraryItem(const FMediaViewerLibraryItem & InSavedItem) const
```

Границы Ctags · строки 113–124

```
115 Объявляет — FAssetData AssetData;
117 Если (IAssetRegistry::Get()->TryGetAssetByObjectPath(InSavedItem.GetStringValue(), AssetData) == UE::AssetRegistry::EExists::Exists)
119   Возвращает MakeShared<FMediaSourceImageViewer::FAssetItem>(FPrivateToken(), InSavedItem)
122 Возвращает nullptr
```

<a id="sym-459683"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 126 · function

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::FItem(const FText & InName,const FText & InToolTip,bool bInTransient,const FString & InStringValue)
```

Границы Ctags · строки 126–130

```
128 Пустое тело функции.
```

<a id="sym-459684"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 132 · function

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::FItem(const FGuid & InId,const FText & InName,const FText & InToolTip,bool bInTransient,const FString & InStringValue)
```

Границы Ctags · строки 132–136

```
134 Пустое тело функции.
```

<a id="sym-459685"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::CreateThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 138 · function

```
TSharedPtr<FSlateBrush> UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::CreateThumbnail()
```

Границы Ctags · строки 138–147

```
141 Объявляет — TSharedRef<FSlateImageBrush> ThumbnailBrush = MakeShared<FSlateImageBrush>( GetMediaSourceThumbnailTexture(), FVector2D(64.0, 64.0) );
146 Возвращает ThumbnailBrush
```

<a id="sym-459686"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 149 · function

```
FString UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::GetReferencerName() const
```

Границы Ctags · строки 149–153

```
151 Объявляет — static const FString ReferencerName = TEXT("FMediaSourceImageViewer::FItem");
152 Возвращает ReferencerName
```

<a id="sym-459687"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 155 · function

```
void UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::AddReferencedObjects(FReferenceCollector & InCollector)
```

Границы Ctags · строки 155–161

```
157 Если (Texture)
159   Вызывает InCollector.AddReferencedObject(Texture)
```

<a id="sym-459688"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::FAssetItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 163 · function

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::FAssetItem(const FText & InName,const FText & InToolTip,bool bInTransient,TNotNull<UMediaSource * > InMediaSource)
```

Границы Ctags · строки 163–166

```
165 Пустое тело функции.
```

<a id="sym-459689"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::FAssetItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 168 · function

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::FAssetItem(const FGuid & InId,const FText & InName,const FText & InToolTip,bool bInTransient,TNotNull<UMediaSource * > InMediaSource)
```

Границы Ctags · строки 168–172

```
171 Пустое тело функции.
```

<a id="sym-459690"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::FAssetItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 174 · function

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::FAssetItem(FPrivateToken && InPrivateToken,const FMediaViewerLibraryItem & InItem)
```

Границы Ctags · строки 174–177

```
176 Пустое тело функции.
```

<a id="sym-459691"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::GetItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 179 · function

```
FName UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::GetItemType() const
```

Границы Ctags · строки 179–182

```
181 Возвращает FMediaSourceImageViewer::ItemTypeName_Asset
```

<a id="sym-459692"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::GetItemTypeColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 184 · function

```
FSlateColor UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::GetItemTypeColor() const
```

Границы Ctags · строки 184–187

```
186 Возвращает GetClassColor(UFileMediaSource::StaticClass())
```

<a id="sym-459693"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::GetItemTypeDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 189 · function

```
FText UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::GetItemTypeDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaSource", "Media Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 189–192

```
191 Возвращает LOCTEXT("MediaSource", "Media Asset")
```

<a id="sym-459694"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 194 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::CreateImageViewer() const
```

Границы Ctags · строки 194–211

```
196 Объявляет — UMediaSource* MediaSource = LoadAssetFromString<UMediaSource>(StringValue);
198 Если (!MediaSource)
200   Возвращает nullptr
203 Объявляет — const FText DisplayName = FMediaImageViewer::GetObjectDisplayName(MediaSource);
205 Если (Id.IsValid())
207   Возвращает MakeShared<FMediaSourceImageViewer>(Id, MediaSource, DisplayName)
210 Возвращает MakeShared<FMediaSourceImageViewer>(MediaSource, DisplayName)
```

<a id="sym-459695"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::Clone

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 213 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::Clone() const
```

Границы Ctags · строки 213–221

```
215 Если (StringValue.IsEmpty())
217   Возвращает nullptr
220 Возвращает MakeShared<FMediaSourceImageViewer::FAssetItem>(FPrivateToken(), *this)
```

<a id="sym-459696"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::AsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 223 · function

```
TOptional<FAssetData> UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::AsAsset() const
```

Границы Ctags · строки 223–234

```
225 Если (UMediaSource* MediaSource = LoadAssetFromString<UMediaSource>(StringValue))
227   Если (MediaSource->IsAsset())
229     Возвращает FAssetData(MediaSource)
233 Возвращает {}
```

<a id="sym-459697"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::FExternalItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 236 · function

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::FExternalItem(const FText & InName,const FText & InToolTip,const FString & InFilePath)
```

Границы Ctags · строки 236–239

```
238 Пустое тело функции.
```

<a id="sym-459698"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::FExternalItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 241 · function

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::FExternalItem(const FGuid & InId,const FText & InName,const FText & InToolTip,const FString & InFilePath)
```

Границы Ctags · строки 241–244

```
243 Пустое тело функции.
```

<a id="sym-459699"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::FExternalItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 246 · function

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::FExternalItem(FPrivateToken && InPrivateToken,const FMediaViewerLibraryItem & InItem)
```

Границы Ctags · строки 246–249

```
248 Пустое тело функции.
```

<a id="sym-459700"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::GetItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 251 · function

```
FName UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::GetItemType() const
```

Границы Ctags · строки 251–254

```
253 Возвращает FMediaSourceImageViewer::ItemTypeName_File
```

<a id="sym-459701"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::GetItemTypeDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 256 · function

```
FText UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::GetItemTypeDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaFile", "Media File". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 256–259

```
258 Возвращает LOCTEXT("MediaFile", "Media File")
```

<a id="sym-459702"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 261 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::CreateImageViewer() const
```

Границы Ctags · строки 261–274

```
263 Объявляет — UFileMediaSource* FileMediaSource = NewObject<UFileMediaSource>(GetTransientPackage());
264 Вызывает FileMediaSource->SetFilePath(StringValue)
266 Объявляет — const FText DisplayName = FText::FromString(StringValue);
268 Если (Id.IsValid())
270   Возвращает MakeShared<FMediaSourceImageViewer>(Id, FileMediaSource, DisplayName)
273 Возвращает MakeShared<FMediaSourceImageViewer>(FileMediaSource, DisplayName)
```

<a id="sym-459703"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::Clone

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 276 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::Clone() const
```

Границы Ctags · строки 276–284

```
278 Если (StringValue.IsEmpty())
280   Возвращает nullptr
283 Возвращает MakeShared<FMediaSourceImageViewer::FExternalItem>(FPrivateToken(), *this)
```

<a id="sym-459704"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FMediaSourceImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 286 · function

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FMediaSourceImageViewer(TNotNull<UMediaSource * > InMediaSource,const FText & InDisplayName)
```

AST · строки 286–289

```
287 Инициализирует — : FMediaSourceImageViewer(FGuid::NewGuid(), InMediaSource, InDisplayName)
288 Пустое тело функции.
```

<a id="sym-459705"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FMediaSourceImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 291 · function

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FMediaSourceImageViewer(const FGuid & InId,TNotNull<UMediaSource * > InMediaSource,const FText & InDisplayName)
```

AST · строки 291–376

```
292 Инициализирует — : FMediaImageViewer({ InId, FIntPoint(1, 1), 1, InDisplayName })
299 Записывает в MediaSourceSettings.MediaSource значение InMediaSource
301 Записывает в MediaStream значение NewObject<UMediaStream>(GetTransientPackage())
303 Объявляет — TSoftObjectPtr<UObject> SoftPtr(InMediaSource);
304 Объявляет — FMediaStreamSource Source = UMediaStreamSourceBlueprintLibrary::MakeMediaSourceFromAsset(MediaStream, SoftPtr);
306 Если (UMediaStreamSourceBlueprintLibrary::IsValidMediaSource(Source))
309   Объявляет — TSharedPtr<FViewerTileVisibilityProvider, ESPMode::ThreadSafe> LocalProvider;
310   Объявляет — TSharedPtr<FMediaTextureTrackerObject, ESPMode::ThreadSafe> LocalTrackerObject;
311   Объявляет — TWeakObjectPtr<UMediaTexture> LocalRegisteredTexture;
313   Объявляет — const FDelegateHandle PreSourceChangeHandle = MediaStream->GetOnPreSourceChange().AddLambda( [&LocalProvider, &LocalTrackerObject, &LocalRegisteredTexture](UMediaStream* InMediaStream) { if (!InMediaStream) { return; } const TScriptInterface<IMediaStreamPlayer> Player = InMediaStream->GetPlayer(); UMediaTexture* MediaTexture = Player ? Player->GetMediaTexture() : nullptr; if (!MediaTexture) { return; } LocalProvider = MakeShared<FViewerTileVisibilityProvider, ESPMode::ThreadSafe>(); LocalTrackerObject = MakeShared<FMediaTextureTrackerObject, ESPMode::ThreadSafe>(); LocalTrackerObject->TileVisibilityProvider = LocalProvider; LocalRegisteredTexture = MediaTexture; FMediaTextureTracker::Get().RegisterTexture(LocalTrackerObject, MediaTexture); });
337   Вызывает MediaStream->SetSource(Source)
340   Вызывает MediaStream->GetOnPreSourceChange().Remove(PreSourceChangeHandle)
343   Записывает в TileVisibilityProvider значение MoveTemp(LocalProvider)
344   Записывает в TextureTrackerObject значение MoveTemp(LocalTrackerObject)
345   Записывает в RegisteredMediaTexture значение LocalRegisteredTexture
347   Если (TScriptInterface<IMediaStreamPlayer> Player = MediaStream->GetPlayer())
349     Объявляет — FMediaStreamTextureConfig TextureConfig = Player->GetTextureConfig();
350     Записывает в TextureConfig.bEnableMipGen значение true
352     Вызывает Player->SetTextureConfig(TextureConfig)
354     Если (UMediaTexture* MediaTexture = Player->GetMediaTexture())
356       Записывает в MediaTexture->MipGenSettings значение TextureMipGenSettings::TMGS_Unfiltered
358       Записывает в ImageInfo.Size.X значение MediaTexture->GetSurfaceWidth()
359       Записывает в ImageInfo.Size.Y значение MediaTexture->GetSurfaceHeight()
361       Объявляет — FMediaStreamPlayerConfig Config = Player->GetPlayerConfig();
362       Записывает в Config.bPlayOnOpen значение true
363       Записывает в Config.bLooping значение true
364       Вызывает Player->SetPlayerConfig(Config)
366       Записывает в Brush значение MakeShared<FSlateImageBrush>(MediaTexture, FVector2D(ImageInfo.Size.X, ImageInfo.Size.Y))
369       Вызывает MediaTexture->AddAssetUserData(NewObject<UMediaViewerUserData>(MediaTexture))
372       Записывает в SampleCache значение MakeShared<FTextureSampleCache>(MediaTexture, PF_Unknown)
```

<a id="sym-459706"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FMediaSourceImageViewer::__anon41b9b91f0102

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 315 · function

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FMediaSourceImageViewer::__anon41b9b91f0102(UMediaStream* InMediaStream)
```

Лямбда AST · строки 315–335

```
314 Захват лямбды — [&LocalProvider, &LocalTrackerObject, &LocalRegisteredTexture]
316 Если (!InMediaStream)
318   Завершает вызов без значения
321 Объявляет — const TScriptInterface<IMediaStreamPlayer> Player = InMediaStream->GetPlayer();
322 Объявляет — UMediaTexture* MediaTexture = Player ? Player->GetMediaTexture() : nullptr;
323 Если (!MediaTexture)
325   Завершает вызов без значения
328 Записывает в LocalProvider значение MakeShared<FViewerTileVisibilityProvider, ESPMode::ThreadSafe>()
330 Записывает в LocalTrackerObject значение MakeShared<FMediaTextureTrackerObject, ESPMode::ThreadSafe>()
331 Записывает в LocalTrackerObject->TileVisibilityProvider значение LocalProvider
333 Записывает в LocalRegisteredTexture значение MediaTexture
334 Вызывает FMediaTextureTracker::Get().RegisterTexture(LocalTrackerObject, MediaTexture)
```

<a id="sym-459707"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::~FMediaSourceImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 378 · function

```
UE::MediaViewer::Private::FMediaSourceImageViewer::~FMediaSourceImageViewer()
```

AST · строки 378–392

```
380 Если (UObjectInitialized() && MediaStream)
382   Вызывает MediaStream->Close()
385 Если (TextureTrackerObject.IsValid())
388   Вызывает FMediaTextureTracker::Get().UnregisterTexture(TextureTrackerObject, RegisteredMediaTexture.Get())
389   Вызывает TextureTrackerObject.Reset()
391 Вызывает TileVisibilityProvider.Reset()
```

<a id="sym-459708"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::GetMediaStream

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 394 · function

```
UMediaStream * UE::MediaViewer::Private::FMediaSourceImageViewer::GetMediaStream() const
```

AST · строки 394–397

```
396 Возвращает MediaStream
```

<a id="sym-459709"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::UpdateTileVisibilityViewport

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 399 · function

```
void UE::MediaViewer::Private::FMediaSourceImageViewer::UpdateTileVisibilityViewport(FIntPoint InDisplayRectPx,float InDPIScale)
```

AST · строки 399–442

```
401 Если (!TileVisibilityProvider.IsValid())
403   Завершает вызов без значения
405 Если (InDisplayRectPx.X <= 0 || InDisplayRectPx.Y <= 0 || ImageInfo.Size.X <= 0 || ImageInfo.Size.Y <= 0)
408   Завершает вызов без значения
411 Объявляет — const FMediaImagePaintSettings& Paint = GetPaintSettings();
414 Объявляет — const double DPI = InDPIScale > 0.0f ? static_cast<double>(InDPIScale) : 1.0;
415 Объявляет — const double ZoomScale = static_cast<double>(FMath::Max(Paint.Scale, KINDA_SMALL_NUMBER));
416 Объявляет — const FVector2D SourceDim(ImageInfo.Size);
417 Объявляет — const FVector2D PaintSizePx = SourceDim * ZoomScale * DPI;
418 Объявляет — const FVector2D UserOffsetPx(Paint.Offset.X * DPI, Paint.Offset.Y * DPI);
423 Объявляет — const FVector2D PanelCenter = FVector2D(InDisplayRectPx) * 0.5;
424 Объявляет — const FVector2D PaintTopLeft = PanelCenter - PaintSizePx * 0.5 + UserOffsetPx;
427 Объявляет — const FVector2D UvMin( FMath::Clamp((0.0 - PaintTopLeft.X) / PaintSizePx.X, 0.0, 1.0), FMath::Clamp((0.0 - PaintTopLeft.Y) / PaintSizePx.Y, 0.0, 1.0));
430 Объявляет — const FVector2D UvMax( FMath::Clamp((static_cast<double>(InDisplayRectPx.X) - PaintTopLeft.X) / PaintSizePx.X, 0.0, 1.0), FMath::Clamp((static_cast<double>(InDisplayRectPx.Y) - PaintTopLeft.Y) / PaintSizePx.Y, 0.0, 1.0));
434 Объявляет — FViewerTileVisibilityProvider::FUpdateInputs Inputs;
435 Записывает в Inputs.VisibleSourceRect значение FBox2D(UvMin * SourceDim, UvMax * SourceDim)
436 Записывает в Inputs.DisplayedSizePx значение (UvMax - UvMin) * PaintSizePx
437 Если (const TOptional<uint8> PaintMipOverride = Paint.GetMipOverride())
439   Записывает в Inputs.MipOverride значение *PaintMipOverride
441 Вызывает TileVisibilityProvider->Update(Inputs)
```

<a id="sym-459710"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 444 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaSourceImageViewer::CreateLibraryItem() const
```

AST · строки 444–473

```
446 Объявляет — UMediaSource* MediaSource = MediaSourceSettings.MediaSource;
448 Если (!MediaSource)
450   Возвращает nullptr
453 Объявляет — const bool bIsTransient = MediaSource->HasAnyFlags(EObjectFlags::RF_Transient) || MediaSource->IsIn(GetTransientPackage());
454 Объявляет — UFileMediaSource* FileMediaSource = Cast<UFileMediaSource>(MediaSource);
456 Если (!bIsTransient || !FileMediaSource)
458   Возвращает MakeShared<FAssetItem>( ImageInfo.Id, FMediaImageViewer::GetObjectDisplayName(MediaSource), FText::Format(LOCTEXT("LibraryToolTipFormat", "{0} [Media Texture - {1}x{2}]"), FText::FromString(MediaSource->GetPathName()), FText::AsNumber(ImageInfo.Size.X), FText::AsNumber(ImageInfo.Size.Y)), bIsTransient, MediaSource )
467 Возвращает MakeShared<FExternalItem>( ImageInfo.Id, FText::FromString(FileMediaSource->GetFilePath()), FText::Format(LOCTEXT("LibraryToolTipFormat", "{0} [Media Texture - {1}x{2}]"), FText::FromString(FileMediaSource->GetFilePath()), FText::AsNumber(ImageInfo.Size.X), FText::AsNumber(ImageInfo.Size.Y)), FileMediaSource->GetFilePath() )
```

<a id="sym-459711"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 475 · function

```
TOptional<TVariant<FColor,FLinearColor>> UE::MediaViewer::Private::FMediaSourceImageViewer::GetPixelColor(const FIntPoint & InPixelCoords,int32 InMipLevel) const
```

AST · строки 475–547

```
477 Если (!SampleCache.IsValid() || !SampleCache->IsValid())
479   Возвращает {}
482 Если (InPixelCoords.X < 0 || InPixelCoords.Y < 0)
484   Вызывает SampleCache->Invalidate()
485   Возвращает {}
488 Если (InPixelCoords.X >= ImageInfo.Size.X || InPixelCoords.Y >= ImageInfo.Size.Y)
490   Вызывает SampleCache->Invalidate()
491   Возвращает {}
494 Объявляет — FIntPoint MirroredPixelCoords = InPixelCoords;
496 Если (EnumHasAllFlags(static_cast<EMediaImageMirrorPlane>(PaintSettings.MirrorPlanes), EMediaImageMirrorPlane::Horizontal))
498   Записывает в MirroredPixelCoords.X значение ImageInfo.Size.X - InPixelCoords.X - 1
501 Если (EnumHasAllFlags(static_cast<EMediaImageMirrorPlane>(PaintSettings.MirrorPlanes), EMediaImageMirrorPlane::Vertical))
503   Записывает в MirroredPixelCoords.Y значение ImageInfo.Size.Y - InPixelCoords.Y - 1
506 Если (!MediaStream)
508   Вызывает SampleCache->Invalidate()
509   Возвращает {}
512 Объявляет — IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface();
514 Если (!MediaStreamPlayer)
516   Вызывает SampleCache->Invalidate()
517   Возвращает {}
520 Если (UMediaPlayer* Player = MediaStreamPlayer->GetPlayer())
522   Объявляет — const FTimespan PlayerTime = Player->GetTime();
527   Объявляет — uint8 SampleMipLevel = static_cast<uint8>(FMath::Max(0, InMipLevel));
528   Если (TileVisibilityProvider.IsValid())
530     Объявляет — const int32 ProviderMip = TileVisibilityProvider->GetDisplayedMipFloor();
531     Если (ProviderMip != INDEX_NONE)
533       Записывает в SampleMipLevel значение static_cast<uint8>(FMath::Clamp(ProviderMip, 0, MAX_uint8))
537   Если (const FLinearColor* PixelColor = SampleCache->GetPixelColor(MirroredPixelCoords, SampleMipLevel, PlayerTime))
539     Объявляет — TVariant<FColor, FLinearColor> PixelColorVariant;
540     Вызывает PixelColorVariant.Set<FLinearColor>(*PixelColor)
542     Возвращает PixelColorVariant
546 Возвращает {}
```

<a id="sym-459712"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::GetCustomSettingsOnScope

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 549 · function

```
TSharedPtr<FStructOnScope> UE::MediaViewer::Private::FMediaSourceImageViewer::GetCustomSettingsOnScope() const
```

AST · строки 549–555

```
551 Возвращает MakeShared<FStructOnScope>( FMediaSourceImageViewerSettings::StaticStruct(), reinterpret_cast<uint8*>(&const_cast<FMediaSourceImageViewerSettings&>(MediaSourceSettings)) )
```

<a id="sym-459713"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 557 · function

```
void UE::MediaViewer::Private::FMediaSourceImageViewer::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 557–570

```
559 Вызывает FMediaImageViewer::AddReferencedObjects(InCollector)
561 Вызывает InCollector.AddPropertyReferencesWithStructARO( FMediaSourceImageViewerSettings::StaticStruct(), &MediaSourceSettings )
566 Если (MediaStream)
568   Вызывает InCollector.AddReferencedObject(MediaStream)
```

<a id="sym-459714"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::NotifyPostChange

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 572 · function

```
void UE::MediaViewer::Private::FMediaSourceImageViewer::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

AST · строки 572–580

```
574 Вызывает FMediaImageViewer::NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
576 Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(FMediaImagePaintSettings, MirrorPlanes))
578   Вызывает OnMirrored()
```

<a id="sym-459715"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::OnMirrored

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 582 · function

```
void UE::MediaViewer::Private::FMediaSourceImageViewer::OnMirrored()
```

AST · строки 582–588

```
584 Если (SampleCache.IsValid())
586   Вызывает SampleCache->Invalidate()
```

<a id="sym-459716"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::GetOverlayWidget

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 590 · function

```
TSharedPtr<SWidget> UE::MediaViewer::Private::FMediaSourceImageViewer::GetOverlayWidget(EMediaImageViewerPosition InPosition,const TSharedPtr<FMediaViewerDelegates> & InDelegates)
```

AST · строки 590–599

```
592 Возвращает SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) .Padding(5.f) [ SNew(SMediaSourceOverlay, SharedThis(this), InPosition, InDelegates) ]
```

<a id="sym-459717"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::ExtendStatusBar

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 601 · function

```
void UE::MediaViewer::Private::FMediaSourceImageViewer::ExtendStatusBar(UE::MediaViewer::FMediaImageStatusBarExtender & InOutStatusBarExtender)
```

AST · строки 601–609

```
603 Вызывает InOutStatusBarExtender.AddExtension( UE::MediaViewer::StatusBarSections::StatusBarCenter, EExtensionHook::Before, nullptr, UE::MediaViewer::FMediaImageStatusBarExtension::FDelegate::CreateSP(this, &FMediaSourceImageViewer::AddPlayerName) )
```

<a id="sym-459718"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::AddPlayerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 611 · function

```
void UE::MediaViewer::Private::FMediaSourceImageViewer::AddPlayerName(const TSharedRef<SHorizontalBox> & InStatusBar)
```

AST · строки 611–648

```
613 Если (!MediaStream)
615   Завершает вызов без значения
618 Объявляет — IMediaStreamPlayer* MediaStreamPlayer = MediaStream->GetPlayer().GetInterface();
620 Если (!MediaStreamPlayer)
622   Завершает вызов без значения
625 Объявляет — UMediaPlayer* MediaPlayer = MediaStreamPlayer->GetPlayer();
627 Если (!MediaPlayer)
629   Завершает вызов без значения
632 Объявляет — const FName PlayerName = MediaPlayer->GetPlayerName();
634 Если (PlayerName.IsNone())
636   Завершает вызов без значения
639 Операция — InStatusBar->AddSlot() .AutoWidth() .Padding(2.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromName(PlayerName)) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-459719"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::OnOwnerCleanup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 650 · function

```
bool UE::MediaViewer::Private::FMediaSourceImageViewer::OnOwnerCleanup(UObject * InObject)
```

AST · строки 650–679

```
652 Объявляет — bool bInvalidate = false;
654 Если (InObject)
656   Если (MediaSourceSettings.MediaSource && (MediaSourceSettings.MediaSource == InObject || MediaSourceSettings.MediaSource->IsIn(InObject)))
659     Записывает в bInvalidate значение true
662   Если (MediaStream && (MediaStream == InObject || MediaStream->IsIn(InObject)))
664     Записывает в bInvalidate значение true
668 Если (bInvalidate)
670   Вызывает SampleCache.Reset()
672   Если (Brush.IsValid())
674     Вызывает Brush->SetResourceObject(nullptr)
678 Возвращает bInvalidate
```

<a id="sym-459720"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 681 · function

```
FString UE::MediaViewer::Private::FMediaSourceImageViewer::GetReferencerName() const
```

AST · строки 681–685

```
683 Объявляет — static const FString ReferencerName = TEXT("FMediaSourceImageViewer");
684 Возвращает ReferencerName
```

<a id="sym-459721"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::PaintImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.cpp, строка 687 · function

```
void UE::MediaViewer::Private::FMediaSourceImageViewer::PaintImage(FMediaImageSlatePaintParams & InPaintParams,const FMediaImageSlatePaintGeometry & InPaintGeometry)
```

AST · строки 687–717

```
689 Если (TScriptInterface<IMediaStreamPlayer> Player = MediaStream->GetPlayer())
691   Если (UMediaTexture* MediaTexture = Player->GetMediaTexture())
693     Записывает в ImageInfo.Size.X значение MediaTexture->GetSurfaceWidth()
694     Записывает в ImageInfo.Size.Y значение MediaTexture->GetSurfaceHeight()
696     Записывает в MediaTexture->MipGenSettings значение MediaSourceSettings.MipGenType
706 Объявляет — const float DPI = InPaintParams.DPIScale > 0.0f ? InPaintParams.DPIScale : 1.0f;
707 Объявляет — const FIntPoint DisplayRectPx( FMath::Max(0, FMath::CeilToInt32(InPaintParams.ViewerSize.X * DPI)), FMath::Max(0, FMath::CeilToInt32(InPaintParams.ViewerSize.Y * DPI)));
710 Вызывает UpdateTileVisibilityViewport(DisplayRectPx, DPI)
714 Записывает в bInvalidatedMipTexture значение true
716 Вызывает FMediaImageViewer::PaintImage(InPaintParams, InPaintGeometry)
```

<a id="sym-459722"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::FFactory

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 46 · function

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::FFactory()
```

Выполняет присваивание Priority из 5000. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в Priority значение 5000
```

<a id="sym-459723"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::SupportsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 51 · prototype

```
bool UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::SupportsAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459675)

<a id="sym-459724"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 52 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::CreateImageViewer(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459676)

<a id="sym-459725"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 53 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::CreateLibraryItem(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459677)

<a id="sym-459726"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::SupportsObject

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 55 · prototype

```
bool UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::SupportsObject(TNotNull<UObject * > InObject) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459678)

<a id="sym-459727"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 56 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::CreateImageViewer(TNotNull<UObject * > InObject) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459679)

<a id="sym-459728"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 57 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::CreateLibraryItem(TNotNull<UObject * > InObject) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459680)

<a id="sym-459729"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::SupportsItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 59 · prototype

```
bool UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::SupportsItemType(FName InItemType) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459681)

<a id="sym-459730"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 60 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaSourceImageViewer::FFactory::CreateLibraryItem(const FMediaViewerLibraryItem & InSavedItem) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459682)

<a id="sym-459731"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 67 · prototype

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::FItem(const FText & InName,const FText & InToolTip,bool bInTransient,const FString & InStringValue)
```

[Разбор связанной реализации](symbols-0460.md#sym-459683)

<a id="sym-459732"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 69 · prototype

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::FItem(const FGuid & InId,const FText & InName,const FText & InToolTip,bool bInTransient,const FString & InStringValue)
```

[Разбор связанной реализации](symbols-0460.md#sym-459684)

<a id="sym-459733"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::GetItemTypeColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 72 · prototype

```
FSlateColor UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::GetItemTypeColor() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459692)

Комментарий исходника

```
~ Begin FMediaViewerLibraryItem
```

<a id="sym-459734"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::CreateThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 73 · prototype

```
TSharedPtr<FSlateBrush> UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::CreateThumbnail()
```

[Разбор связанной реализации](symbols-0460.md#sym-459685)

<a id="sym-459735"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 77 · prototype

```
FString UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459686)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-459736"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 78 · prototype

```
void UE::MediaViewer::Private::FMediaSourceImageViewer::FItem::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0460.md#sym-459687)

<a id="sym-459737"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::FAssetItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 84 · prototype

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::FAssetItem(const FText & InName,const FText & InToolTip,bool bInTransient,TNotNull<UMediaSource * > InMediaSource)
```

[Разбор связанной реализации](symbols-0460.md#sym-459688)

<a id="sym-459738"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::FAssetItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 86 · prototype

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::FAssetItem(const FGuid & InId,const FText & InName,const FText & InToolTip,bool bInTransient,TNotNull<UMediaSource * > InMediaSource)
```

[Разбор связанной реализации](symbols-0460.md#sym-459689)

<a id="sym-459739"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::FAssetItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 88 · prototype

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::FAssetItem(FPrivateToken && InPrivateToken,const FMediaViewerLibraryItem & InItem)
```

[Разбор связанной реализации](symbols-0460.md#sym-459690)

<a id="sym-459740"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::~FAssetItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 90 · prototype

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::~FAssetItem()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-459741"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::GetItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 93 · prototype

```
FName UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::GetItemType() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459691)

Комментарий исходника

```
~ Begin FMediaViewerLibraryItem
```

<a id="sym-459742"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::GetItemTypeDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 94 · prototype

```
FText UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::GetItemTypeDisplayName() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459693)

<a id="sym-459743"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 95 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::CreateImageViewer() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459694)

<a id="sym-459744"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::Clone

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 96 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::Clone() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459695)

<a id="sym-459745"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::AsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 97 · prototype

```
TOptional<FAssetData> UE::MediaViewer::Private::FMediaSourceImageViewer::FAssetItem::AsAsset() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459696)

<a id="sym-459746"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::FExternalItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 103 · prototype

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::FExternalItem(const FText & InName,const FText & InToolTip,const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0460.md#sym-459697)

<a id="sym-459747"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::FExternalItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 105 · prototype

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::FExternalItem(const FGuid & InId,const FText & InName,const FText & InToolTip,const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0460.md#sym-459698)

<a id="sym-459748"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::FExternalItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 107 · prototype

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::FExternalItem(FPrivateToken && InPrivateToken,const FMediaViewerLibraryItem & InItem)
```

[Разбор связанной реализации](symbols-0460.md#sym-459699)

<a id="sym-459749"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::~FExternalItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 109 · prototype

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::~FExternalItem()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-459750"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::GetItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 112 · prototype

```
FName UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::GetItemType() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459700)

Комментарий исходника

```
~ Begin FMediaViewerLibraryItem
```

<a id="sym-459751"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::GetItemTypeDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 113 · prototype

```
FText UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::GetItemTypeDisplayName() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459701)

<a id="sym-459752"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 114 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::CreateImageViewer() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459702)

<a id="sym-459753"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::Clone

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 115 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaSourceImageViewer::FExternalItem::Clone() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459703)

<a id="sym-459754"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FMediaSourceImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 122 · prototype

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FMediaSourceImageViewer(TNotNull<UMediaSource * > InMediaSource,const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-0460.md#sym-459704)

<a id="sym-459755"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::FMediaSourceImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 123 · prototype

```
UE::MediaViewer::Private::FMediaSourceImageViewer::FMediaSourceImageViewer(const FGuid & InId,TNotNull<UMediaSource * > InMediaSource,const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-0460.md#sym-459705)

<a id="sym-459756"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::GetMediaStream

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 127 · prototype

```
UMediaStream * UE::MediaViewer::Private::FMediaSourceImageViewer::GetMediaStream() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459708)

<a id="sym-459757"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::UpdateTileVisibilityViewport

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 137 · prototype

```
void UE::MediaViewer::Private::FMediaSourceImageViewer::UpdateTileVisibilityViewport(FIntPoint InDisplayRectPx,float InDPIScale)
```

[Разбор связанной реализации](symbols-0460.md#sym-459709)

Комментарий исходника

```
Push the latest panel viewport state to the tile-visibility provider so that the
underlying tiled-media reader (e.g. ImgMedia EXR) requests only the tiles needed
for what's actually visible on screen. Called by SMediaSourceOverlay::Tick.

@param InDisplayRectPx Image area in absolute (post-DPI) screen pixels.
@param InDPIScale      Slate-to-physical DPI scale of the panel.
```

<a id="sym-459758"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 140 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaSourceImageViewer::CreateLibraryItem() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459710)

Комментарий исходника

```
~ Begin FMediaImageViewer
```

<a id="sym-459759"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::OnOwnerCleanup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 141 · prototype

```
bool UE::MediaViewer::Private::FMediaSourceImageViewer::OnOwnerCleanup(UObject * InObject)
```

[Разбор связанной реализации](symbols-0460.md#sym-459719)

<a id="sym-459760"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 142 · prototype

```
TOptional<TVariant<FColor,FLinearColor>> UE::MediaViewer::Private::FMediaSourceImageViewer::GetPixelColor(const FIntPoint & InPixelCoords,int32 InMipLevel) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459711)

<a id="sym-459761"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::GetCustomSettingsOnScope

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 143 · prototype

```
TSharedPtr<FStructOnScope> UE::MediaViewer::Private::FMediaSourceImageViewer::GetCustomSettingsOnScope() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459712)

<a id="sym-459762"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::OnMirrored

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 144 · prototype

```
void UE::MediaViewer::Private::FMediaSourceImageViewer::OnMirrored()
```

[Разбор связанной реализации](symbols-0460.md#sym-459715)

<a id="sym-459763"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::GetOverlayWidget

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 145 · prototype

```
TSharedPtr<SWidget> UE::MediaViewer::Private::FMediaSourceImageViewer::GetOverlayWidget(EMediaImageViewerPosition InPosition,const TSharedPtr<FMediaViewerDelegates> & InDelegates)
```

[Разбор связанной реализации](symbols-0460.md#sym-459716)

<a id="sym-459764"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::ExtendStatusBar

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 146 · prototype

```
void UE::MediaViewer::Private::FMediaSourceImageViewer::ExtendStatusBar(UE::MediaViewer::FMediaImageStatusBarExtender & InOutStatusBarExtender)
```

[Разбор связанной реализации](symbols-0460.md#sym-459717)

<a id="sym-459765"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 150 · prototype

```
FString UE::MediaViewer::Private::FMediaSourceImageViewer::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459720)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-459766"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 151 · prototype

```
void UE::MediaViewer::Private::FMediaSourceImageViewer::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0460.md#sym-459713)

<a id="sym-459767"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::NotifyPostChange

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 155 · prototype

```
void UE::MediaViewer::Private::FMediaSourceImageViewer::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0460.md#sym-459714)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-459768"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::AddPlayerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 172 · prototype

```
void UE::MediaViewer::Private::FMediaSourceImageViewer::AddPlayerName(const TSharedRef<SHorizontalBox> & InStatusBar)
```

[Разбор связанной реализации](symbols-0460.md#sym-459718)

<a id="sym-459769"></a>

## UE::MediaViewer::Private::FMediaSourceImageViewer::PaintImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaSourceImageViewer.h, строка 175 · prototype

```
void UE::MediaViewer::Private::FMediaSourceImageViewer::PaintImage(FMediaImageSlatePaintParams & InPaintParams,const FMediaImageSlatePaintGeometry & InPaintGeometry)
```

[Разбор связанной реализации](symbols-0460.md#sym-459721)

Комментарий исходника

```
~ Begin FMediaImageViewer
```

<a id="sym-459770"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::SupportsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 25 · function

```
bool UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::SupportsAsset(const FAssetData & InAssetData) const
```

Границы Ctags · строки 25–33

```
27 Если (UClass* Class = InAssetData.GetClass(EResolveClass::Yes))
29   Возвращает Class->IsChildOf<UMediaTexture>()
32 Возвращает false
```

<a id="sym-459771"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 35 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::CreateImageViewer(const FAssetData & InAssetData) const
```

Границы Ctags · строки 35–43

```
37 Если (UObject* Object = InAssetData.GetAsset())
39   Возвращает CreateImageViewer(TNotNull<UObject*>(Object))
42 Возвращает nullptr
```

<a id="sym-459772"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 45 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::CreateLibraryItem(const FAssetData & InAssetData) const
```

Границы Ctags · строки 45–53

```
47 Если (UObject* Object = InAssetData.GetAsset())
49   Возвращает CreateLibraryItem(TNotNull<UObject*>(Object))
52 Возвращает nullptr
```

<a id="sym-459773"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::SupportsObject

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 55 · function

```
bool UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::SupportsObject(TNotNull<UObject * > InObject) const
```

Границы Ctags · строки 55–58

```
57 Возвращает InObject->IsA<UMediaTexture>()
```

<a id="sym-459774"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 60 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::CreateImageViewer(TNotNull<UObject * > InObject) const
```

Границы Ctags · строки 60–68

```
62 Если (UMediaTexture* MediaTexture = Cast<UMediaTexture>(InObject))
64   Возвращает MakeShared<FMediaTextureImageViewer>(MediaTexture)
67 Возвращает nullptr
```

<a id="sym-459775"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 70 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::CreateLibraryItem(TNotNull<UObject * > InObject) const
```

Границы Ctags · строки 70–83

```
72 Если (UMediaTexture* MediaTexture = Cast<UMediaTexture>(InObject))
74   Возвращает MakeShared<FMediaTextureImageViewer::FItem>( FMediaImageViewer::GetObjectDisplayName(InObject), FText::Format(LOCTEXT("ToolTipFromat", "{0} [Media Texture - {1}x{2}]"), FText::FromString(MediaTexture->GetPathName()), FText::AsNumber(MediaTexture->GetSurfaceWidth()), FText::AsNumber(MediaTexture->GetSurfaceHeight())), MediaTexture->HasAnyFlags(EObjectFlags::RF_Transient) || MediaTexture->IsIn(GetTransientPackage()), MediaTexture )
82 Возвращает nullptr
```

<a id="sym-459776"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::SupportsItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 85 · function

```
bool UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::SupportsItemType(FName InItemType) const
```

Результат определяет оператор == для левого операнда InItemType и правого операнда FMediaTextureImageViewer::ItemTypeName.

Границы Ctags · строки 85–88

```
87 Возвращает InItemType == FMediaTextureImageViewer::ItemTypeName
```

<a id="sym-459777"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 90 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::CreateLibraryItem(const FMediaViewerLibraryItem & InSavedItem) const
```

Границы Ctags · строки 90–100

```
92 Объявляет — FAssetData AssetData;
94 Если (IAssetRegistry::Get()->TryGetAssetByObjectPath(InSavedItem.GetStringValue(), AssetData) == UE::AssetRegistry::EExists::Exists)
96   Возвращает MakeShared<FMediaTextureImageViewer::FItem>(FPrivateToken(), InSavedItem)
99 Возвращает nullptr
```

<a id="sym-459778"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 102 · function

```
UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::FItem(const FText & InName,const FText & InToolTip,bool bInTransient,TNotNull<UMediaTexture * > InMediaTexture)
```

Границы Ctags · строки 102–105

```
104 Пустое тело функции.
```

<a id="sym-459779"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 107 · function

```
UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::FItem(const FGuid & InId,const FText & InName,const FText & InToolTip,bool bInTransient,TNotNull<UMediaTexture * > InMediaTexture)
```

Границы Ctags · строки 107–111

```
110 Пустое тело функции.
```

<a id="sym-459780"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 113 · function

```
UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::FItem(FPrivateToken && InPrivateToken,const FMediaViewerLibraryItem & InItem)
```

Границы Ctags · строки 113–116

```
115 Пустое тело функции.
```

<a id="sym-459781"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::GetItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 118 · function

```
FName UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::GetItemType() const
```

Границы Ctags · строки 118–121

```
120 Возвращает FMediaTextureImageViewer::ItemTypeName
```

<a id="sym-459782"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::GetItemTypeDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 123 · function

```
FText UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::GetItemTypeDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "MediaTexture", "Media Texture". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 123–126

```
125 Возвращает LOCTEXT("MediaTexture", "Media Texture")
```

<a id="sym-459783"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::GetItemTypeColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 128 · function

```
FSlateColor UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::GetItemTypeColor() const
```

Границы Ctags · строки 128–131

```
130 Возвращает GetClassColor(UMediaTexture::StaticClass())
```

<a id="sym-459784"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::CreateThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 133 · function

```
TSharedPtr<FSlateBrush> UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::CreateThumbnail()
```

Границы Ctags · строки 133–145

```
135 Объявляет — UMediaTexture* MediaTexture = LoadAssetFromString<UMediaTexture>(StringValue);
137 Если (!MediaTexture)
139   Возвращает nullptr
142 Объявляет — TSharedRef<FSlateImageBrush> ThumbnailBrush = MakeShared<FSlateImageBrush>(MediaTexture, FVector2D(MediaTexture->GetSurfaceWidth(), MediaTexture->GetSurfaceDepth()));
144 Возвращает ThumbnailBrush
```

<a id="sym-459785"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 147 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::CreateImageViewer() const
```

Границы Ctags · строки 147–162

```
149 Объявляет — UMediaTexture* MediaTexture = LoadAssetFromString<UMediaTexture>(StringValue);
151 Если (!MediaTexture)
153   Возвращает nullptr
156 Если (Id.IsValid())
158   Возвращает MakeShared<FMediaTextureImageViewer>(Id, MediaTexture)
161 Возвращает MakeShared<FMediaTextureImageViewer>(MediaTexture)
```

<a id="sym-459786"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::Clone

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 164 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::Clone() const
```

Границы Ctags · строки 164–172

```
166 Если (StringValue.IsEmpty())
168   Возвращает nullptr
171 Возвращает MakeShared<FMediaTextureImageViewer::FItem>(FPrivateToken(), *this)
```

<a id="sym-459787"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::AsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 174 · function

```
TOptional<FAssetData> UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::AsAsset() const
```

Границы Ctags · строки 174–185

```
176 Если (UMediaTexture* MediaTexture = LoadAssetFromString<UMediaTexture>(StringValue))
178   Если (MediaTexture->IsAsset())
180     Возвращает FAssetData(MediaTexture)
184 Возвращает {}
```

<a id="sym-459788"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FMediaTextureImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 187 · function

```
UE::MediaViewer::Private::FMediaTextureImageViewer::FMediaTextureImageViewer(TNotNull<UMediaTexture * > InMediaTexture)
```

AST · строки 187–190

```
188 Инициализирует — : FMediaTextureImageViewer(FGuid::NewGuid(), InMediaTexture)
189 Пустое тело функции.
```

<a id="sym-459789"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FMediaTextureImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 192 · function

```
UE::MediaViewer::Private::FMediaTextureImageViewer::FMediaTextureImageViewer(const FGuid & InId,TNotNull<UMediaTexture * > InMediaTexture)
```

AST · строки 192–214

```
193 Инициализирует — : FMediaImageViewer({ InId, FIntPoint(InMediaTexture->GetSurfaceWidth(), InMediaTexture->GetSurfaceHeight()), InMediaTexture->GetTextureNumMips(), FMediaImageViewer::GetObjectDisplayName(InMediaTexture) })
200 Записывает в MediaTextureSettings.MediaTexture значение InMediaTexture
202 Если (ImageInfo.Size.X < 2 || ImageInfo.Size.Y < 2)
204   Завершает вызов без значения
207 Записывает в Brush значение MakeShared<FSlateImageBrush>( InMediaTexture, FVector2D(ImageInfo.Size.X, ImageInfo.Size.Y) )
213 Записывает в SampleCache значение MakeShared<FTextureSampleCache>(InMediaTexture, PF_Unknown)
```

<a id="sym-459790"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 216 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaTextureImageViewer::CreateLibraryItem() const
```

AST · строки 216–232

```
218 Объявляет — UMediaTexture* MediaTexture = MediaTextureSettings.MediaTexture;
220 Если (!MediaTexture)
222   Возвращает nullptr
225 Возвращает MakeShared<FItem>( ImageInfo.Id, FMediaImageViewer::GetObjectDisplayName(MediaTexture), FText::Format(LOCTEXT("ToolTipFromat", "{0} [Media Texture - {1}x{2}]"), FText::FromString(MediaTexture->GetPathName()), FText::AsNumber(MediaTexture->GetSurfaceWidth()), FText::AsNumber(MediaTexture->GetSurfaceHeight())), MediaTexture->HasAnyFlags(EObjectFlags::RF_Transient) || MediaTexture->IsIn(GetTransientPackage()), MediaTexture )
```

<a id="sym-459791"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 234 · function

```
TOptional<TVariant<FColor,FLinearColor>> UE::MediaViewer::Private::FMediaTextureImageViewer::GetPixelColor(const FIntPoint & InPixelCoords,int32 InMipLevel) const
```

AST · строки 234–277

```
236 Если (!SampleCache.IsValid() || !SampleCache->IsValid())
238   Возвращает {}
242 Вызывает SampleCache->MarkDirty()
244 Если (InPixelCoords.X < 0 || InPixelCoords.Y < 0)
246   Вызывает SampleCache->Invalidate()
247   Возвращает {}
250 Если (InPixelCoords.X >= ImageInfo.Size.X || InPixelCoords.Y >= ImageInfo.Size.Y)
252   Вызывает SampleCache->Invalidate()
253   Возвращает {}
256 Объявляет — FIntPoint MirroredPixelCoords = InPixelCoords;
258 Если (EnumHasAllFlags(static_cast<EMediaImageMirrorPlane>(PaintSettings.MirrorPlanes), EMediaImageMirrorPlane::Horizontal))
260   Записывает в MirroredPixelCoords.X значение ImageInfo.Size.X - InPixelCoords.X - 1
263 Если (EnumHasAllFlags(static_cast<EMediaImageMirrorPlane>(PaintSettings.MirrorPlanes), EMediaImageMirrorPlane::Vertical))
265   Записывает в MirroredPixelCoords.Y значение ImageInfo.Size.Y - InPixelCoords.Y - 1
268 Если (const FLinearColor* PixelColor = SampleCache->GetPixelColor(MirroredPixelCoords))
270   Объявляет — TVariant<FColor, FLinearColor> PixelColorVariant;
271   Вызывает PixelColorVariant.Set<FLinearColor>(FMediaViewerUtils::CorrectGamma(*PixelColor))
273   Возвращает PixelColorVariant
276 Возвращает {}
```

<a id="sym-459792"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::GetCustomSettingsOnScope

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 279 · function

```
TSharedPtr<FStructOnScope> UE::MediaViewer::Private::FMediaTextureImageViewer::GetCustomSettingsOnScope() const
```

AST · строки 279–285

```
281 Возвращает MakeShared<FStructOnScope>( FMediaTextureImageViewerSettings::StaticStruct(), reinterpret_cast<uint8*>(&const_cast<FMediaTextureImageViewerSettings&>(MediaTextureSettings)) )
```

<a id="sym-459793"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 287 · function

```
void UE::MediaViewer::Private::FMediaTextureImageViewer::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 287–295

```
289 Вызывает FMediaImageViewer::AddReferencedObjects(InCollector)
291 Вызывает InCollector.AddPropertyReferencesWithStructARO( FMediaTextureImageViewerSettings::StaticStruct(), &MediaTextureSettings )
```

<a id="sym-459794"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::NotifyPostChange

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 297 · function

```
void UE::MediaViewer::Private::FMediaTextureImageViewer::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

AST · строки 297–305

```
299 Вызывает FMediaImageViewer::NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
301 Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(FMediaImagePaintSettings, MirrorPlanes))
303   Вызывает OnMirrored()
```

<a id="sym-459795"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::OnMirrored

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 307 · function

```
void UE::MediaViewer::Private::FMediaTextureImageViewer::OnMirrored()
```

AST · строки 307–313

```
309 Если (SampleCache.IsValid())
311   Вызывает SampleCache->Invalidate()
```

<a id="sym-459796"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::OnOwnerCleanup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 315 · function

```
bool UE::MediaViewer::Private::FMediaTextureImageViewer::OnOwnerCleanup(UObject * InObject)
```

AST · строки 315–331

```
317 Если (InObject && MediaTextureSettings.MediaTexture && (MediaTextureSettings.MediaTexture == InObject || MediaTextureSettings.MediaTexture->IsIn(InObject)))
320   Вызывает SampleCache.Reset()
322   Если (Brush.IsValid())
324     Вызывает Brush->SetResourceObject(nullptr)
327   Возвращает true
330 Возвращает false
```

<a id="sym-459797"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 333 · function

```
FString UE::MediaViewer::Private::FMediaTextureImageViewer::GetReferencerName() const
```

AST · строки 333–337

```
335 Объявляет — static const FString ReferencerName = TEXT("FMediaTextureImageViewer");
336 Возвращает ReferencerName
```

<a id="sym-459798"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::PaintImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.cpp, строка 339 · function

```
void UE::MediaViewer::Private::FMediaTextureImageViewer::PaintImage(FMediaImageSlatePaintParams & InPaintParams,const FMediaImageSlatePaintGeometry & InPaintGeometry)
```

AST · строки 339–345

```
342 Записывает в bInvalidatedMipTexture значение true
344 Вызывает FMediaImageViewer::PaintImage(InPaintParams, InPaintGeometry)
```

<a id="sym-459799"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::FFactory

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 36 · function

```
UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::FFactory()
```

Выполняет присваивание Priority из 5000. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в Priority значение 5000
```

<a id="sym-459800"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::SupportsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 41 · prototype

```
bool UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::SupportsAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459770)

<a id="sym-459801"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 42 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::CreateImageViewer(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459771)

<a id="sym-459802"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 43 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::CreateLibraryItem(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459772)

<a id="sym-459803"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::SupportsObject

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 45 · prototype

```
bool UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::SupportsObject(TNotNull<UObject * > InObject) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459773)

<a id="sym-459804"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 46 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::CreateImageViewer(TNotNull<UObject * > InObject) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459774)

<a id="sym-459805"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 47 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::CreateLibraryItem(TNotNull<UObject * > InObject) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459775)

<a id="sym-459806"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::SupportsItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 49 · prototype

```
bool UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::SupportsItemType(FName InItemType) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459776)

<a id="sym-459807"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 50 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaTextureImageViewer::FFactory::CreateLibraryItem(const FMediaViewerLibraryItem & InSavedItem) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459777)

<a id="sym-459808"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 55 · prototype

```
UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::FItem(const FText & InName,const FText & InToolTip,bool bInTransient,TNotNull<UMediaTexture * > InMediaTexture)
```

[Разбор связанной реализации](symbols-0460.md#sym-459778)

<a id="sym-459809"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 57 · prototype

```
UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::FItem(const FGuid & InId,const FText & InName,const FText & InToolTip,bool bInTransient,TNotNull<UMediaTexture * > InMediaTexture)
```

[Разбор связанной реализации](symbols-0460.md#sym-459779)

<a id="sym-459810"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 59 · prototype

```
UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::FItem(FPrivateToken && InPrivateToken,const FMediaViewerLibraryItem & InItem)
```

[Разбор связанной реализации](symbols-0460.md#sym-459780)

<a id="sym-459811"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::~FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 61 · prototype

```
UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::~FItem()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-459812"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::GetItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 64 · prototype

```
FName UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::GetItemType() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459781)

Комментарий исходника

```
~ Begin FMediaViewerLibraryItem
```

<a id="sym-459813"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::GetItemTypeDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 65 · prototype

```
FText UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::GetItemTypeDisplayName() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459782)

<a id="sym-459814"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::GetItemTypeColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 66 · prototype

```
FSlateColor UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::GetItemTypeColor() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459783)

<a id="sym-459815"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::CreateThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 67 · prototype

```
TSharedPtr<FSlateBrush> UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::CreateThumbnail()
```

[Разбор связанной реализации](symbols-0460.md#sym-459784)

<a id="sym-459816"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 68 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::CreateImageViewer() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459785)

<a id="sym-459817"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::Clone

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 69 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::Clone() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459786)

<a id="sym-459818"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::AsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 70 · prototype

```
TOptional<FAssetData> UE::MediaViewer::Private::FMediaTextureImageViewer::FItem::AsAsset() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459787)

<a id="sym-459819"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FMediaTextureImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 76 · prototype

```
UE::MediaViewer::Private::FMediaTextureImageViewer::FMediaTextureImageViewer(TNotNull<UMediaTexture * > InMediaTexture)
```

[Разбор связанной реализации](symbols-0460.md#sym-459788)

<a id="sym-459820"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::FMediaTextureImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 77 · prototype

```
UE::MediaViewer::Private::FMediaTextureImageViewer::FMediaTextureImageViewer(const FGuid & InId,TNotNull<UMediaTexture * > InMediaTexture)
```

[Разбор связанной реализации](symbols-0460.md#sym-459789)

<a id="sym-459821"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::~FMediaTextureImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 79 · prototype

```
UE::MediaViewer::Private::FMediaTextureImageViewer::~FMediaTextureImageViewer()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-459822"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 82 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FMediaTextureImageViewer::CreateLibraryItem() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459790)

Комментарий исходника

```
~ Begin FMediaImageViewer
```

<a id="sym-459823"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::OnOwnerCleanup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 83 · prototype

```
bool UE::MediaViewer::Private::FMediaTextureImageViewer::OnOwnerCleanup(UObject * InObject)
```

[Разбор связанной реализации](symbols-0460.md#sym-459796)

<a id="sym-459824"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 84 · prototype

```
TOptional<TVariant<FColor,FLinearColor>> UE::MediaViewer::Private::FMediaTextureImageViewer::GetPixelColor(const FIntPoint & InPixelCoords,int32 InMipLevel) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459791)

<a id="sym-459825"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::GetCustomSettingsOnScope

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 85 · prototype

```
TSharedPtr<FStructOnScope> UE::MediaViewer::Private::FMediaTextureImageViewer::GetCustomSettingsOnScope() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459792)

<a id="sym-459826"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::OnMirrored

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 86 · prototype

```
void UE::MediaViewer::Private::FMediaTextureImageViewer::OnMirrored()
```

[Разбор связанной реализации](symbols-0460.md#sym-459795)

<a id="sym-459827"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 90 · prototype

```
FString UE::MediaViewer::Private::FMediaTextureImageViewer::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459797)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-459828"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 91 · prototype

```
void UE::MediaViewer::Private::FMediaTextureImageViewer::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0460.md#sym-459793)

<a id="sym-459829"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::NotifyPostChange

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 95 · prototype

```
void UE::MediaViewer::Private::FMediaTextureImageViewer::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0460.md#sym-459794)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-459830"></a>

## UE::MediaViewer::Private::FMediaTextureImageViewer::PaintImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/MediaTextureImageViewer.h, строка 100 · prototype

```
void UE::MediaViewer::Private::FMediaTextureImageViewer::PaintImage(FMediaImageSlatePaintParams & InPaintParams,const FMediaImageSlatePaintGeometry & InPaintGeometry)
```

[Разбор связанной реализации](symbols-0460.md#sym-459798)

Комментарий исходника

```
~ Begin FMediaImageViewer
```

<a id="sym-459831"></a>

## UE::MediaViewer::Private::FNullImageViewer::GetNullImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/NullImageViewer.cpp, строка 15 · function

```
TSharedRef<FNullImageViewer> UE::MediaViewer::Private::FNullImageViewer::GetNullImageViewer()
```

AST · строки 15–19

```
17 Объявляет — static TSharedRef<FNullImageViewer> NullImageViewer = MakeShared<FNullImageViewer>();
18 Возвращает NullImageViewer
```

<a id="sym-459832"></a>

## UE::MediaViewer::Private::FNullImageViewer::FNullImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/NullImageViewer.cpp, строка 21 · function

```
UE::MediaViewer::Private::FNullImageViewer::FNullImageViewer()
```

AST · строки 21–29

```
22 Инициализирует — : FMediaImageViewer({ FGuid(), FIntPoint::ZeroValue, 0, LOCTEXT("Null", "-") })
28 Пустое тело функции.
```

<a id="sym-459833"></a>

## UE::MediaViewer::Private::FNullImageViewer::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/NullImageViewer.cpp, строка 31 · function

```
TOptional<TVariant<FColor,FLinearColor>> UE::MediaViewer::Private::FNullImageViewer::GetPixelColor(const FIntPoint & InPixelCoords,int32 InMipLevel) const
```

AST · строки 31–34

```
33 Возвращает {}
```

<a id="sym-459834"></a>

## UE::MediaViewer::Private::FNullImageViewer::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/NullImageViewer.cpp, строка 36 · function

```
FString UE::MediaViewer::Private::FNullImageViewer::GetReferencerName() const
```

AST · строки 36–40

```
38 Объявляет — static const FString ReferencerName = TEXT("FNullImageViewer");
39 Возвращает ReferencerName
```

<a id="sym-459835"></a>

## UE::MediaViewer::Private::FNullImageViewer::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/NullImageViewer.cpp, строка 42 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FNullImageViewer::CreateLibraryItem() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 42–45

```
44 Возвращает nullptr
```

<a id="sym-459836"></a>

## UE::MediaViewer::Private::FNullImageViewer::PaintImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/NullImageViewer.cpp, строка 47 · function

```
void UE::MediaViewer::Private::FNullImageViewer::PaintImage(FMediaImageSlatePaintParams & InPaintParams,const FMediaImageSlatePaintGeometry & InPaintGeometry)
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-459837"></a>

## UE::MediaViewer::Private::FNullImageViewer::GetNullImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/NullImageViewer.h, строка 13 · prototype

```
TSharedRef<FNullImageViewer> UE::MediaViewer::Private::FNullImageViewer::GetNullImageViewer()
```

[Разбор связанной реализации](symbols-0460.md#sym-459831)

<a id="sym-459838"></a>

## UE::MediaViewer::Private::FNullImageViewer::FNullImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/NullImageViewer.h, строка 15 · prototype

```
UE::MediaViewer::Private::FNullImageViewer::FNullImageViewer()
```

[Разбор связанной реализации](symbols-0460.md#sym-459832)

<a id="sym-459839"></a>

## UE::MediaViewer::Private::FNullImageViewer::~FNullImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/NullImageViewer.h, строка 16 · prototype

```
UE::MediaViewer::Private::FNullImageViewer::~FNullImageViewer()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-459840"></a>

## UE::MediaViewer::Private::FNullImageViewer::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/NullImageViewer.h, строка 19 · prototype

```
TOptional<TVariant<FColor,FLinearColor>> UE::MediaViewer::Private::FNullImageViewer::GetPixelColor(const FIntPoint & InPixelCoords,int32 InMipLevel) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459833)

Комментарий исходника

```
~ Begin FMediaImageViewer
```

<a id="sym-459841"></a>

## UE::MediaViewer::Private::FNullImageViewer::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/NullImageViewer.h, строка 23 · prototype

```
FString UE::MediaViewer::Private::FNullImageViewer::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459834)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-459842"></a>

## UE::MediaViewer::Private::FNullImageViewer::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/NullImageViewer.h, строка 28 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FNullImageViewer::CreateLibraryItem() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459835)

Комментарий исходника

```
~ Begin FMediaImageViewer
```

<a id="sym-459843"></a>

## UE::MediaViewer::Private::FNullImageViewer::PaintImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/NullImageViewer.h, строка 29 · prototype

```
void UE::MediaViewer::Private::FNullImageViewer::PaintImage(FMediaImageSlatePaintParams & InPaintParams,const FMediaImageSlatePaintGeometry & InPaintGeometry)
```

[Разбор связанной реализации](symbols-0460.md#sym-459836)

<a id="sym-459844"></a>

## UE::MediaViewer::Private::FSceneViewportImageViewer::FSceneViewportImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/SceneViewportImageViewer.cpp, строка 10 · function

```
UE::MediaViewer::Private::FSceneViewportImageViewer::FSceneViewportImageViewer(const TSharedPtr<FSceneViewport> & InViewport,const FText & InDisplayName)
```

AST · строки 10–13

```
11 Инициализирует — : FSceneViewportImageViewer(FGuid::NewGuid(), InViewport, InDisplayName)
12 Пустое тело функции.
```

<a id="sym-459845"></a>

## UE::MediaViewer::Private::FSceneViewportImageViewer::FSceneViewportImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/SceneViewportImageViewer.cpp, строка 15 · function

```
UE::MediaViewer::Private::FSceneViewportImageViewer::FSceneViewportImageViewer(const FGuid & InId,const TSharedPtr<FSceneViewport> & InViewport,const FText & InDisplayName)
```

AST · строки 15–25

```
16 Инициализирует — : FViewportImageViewer({ InId, InViewport.IsValid() ? InViewport->GetSize() : FIntPoint(0, 0), /* Mip Count */ 1, InDisplayName }) , ViewportWeak(InViewport)
24 Вызывает CreateBrush()
```

<a id="sym-459846"></a>

## UE::MediaViewer::Private::FSceneViewportImageViewer::GetViewport

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/SceneViewportImageViewer.cpp, строка 27 · function

```
FViewport * UE::MediaViewer::Private::FSceneViewportImageViewer::GetViewport() const
```

AST · строки 27–30

```
29 Возвращает ViewportWeak.Pin().Get()
```

<a id="sym-459847"></a>

## UE::MediaViewer::Private::FSceneViewportImageViewer::FSceneViewportImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/SceneViewportImageViewer.h, строка 15 · prototype

```
UE::MediaViewer::Private::FSceneViewportImageViewer::FSceneViewportImageViewer(const TSharedPtr<FSceneViewport> & InViewport,const FText & InName)
```

[Разбор связанной реализации](symbols-0460.md#sym-459844)

<a id="sym-459848"></a>

## UE::MediaViewer::Private::FSceneViewportImageViewer::FSceneViewportImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/SceneViewportImageViewer.h, строка 16 · prototype

```
UE::MediaViewer::Private::FSceneViewportImageViewer::FSceneViewportImageViewer(const FGuid & InId,const TSharedPtr<FSceneViewport> & InViewport,const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-0460.md#sym-459845)

<a id="sym-459849"></a>

## UE::MediaViewer::Private::FSceneViewportImageViewer::GetViewport

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/SceneViewportImageViewer.h, строка 22 · prototype

```
FViewport * UE::MediaViewer::Private::FSceneViewportImageViewer::GetViewport() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459846)

Комментарий исходника

```
~ Begin FViewportImageViewer
```

<a id="sym-459850"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::SupportsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 25 · function

```
bool UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::SupportsAsset(const FAssetData & InAssetData) const
```

Границы Ctags · строки 25–33

```
27 Если (UClass* Class = InAssetData.GetClass(EResolveClass::Yes))
29   Возвращает Class->IsChildOf<UTexture2D>()
32 Возвращает false
```

<a id="sym-459851"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 35 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::CreateImageViewer(const FAssetData & InAssetData) const
```

Границы Ctags · строки 35–43

```
37 Если (UObject* Object = InAssetData.GetAsset())
39   Возвращает CreateImageViewer(TNotNull<UObject*>(Object))
42 Возвращает nullptr
```

<a id="sym-459852"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 45 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::CreateLibraryItem(const FAssetData & InAssetData) const
```

Границы Ctags · строки 45–53

```
47 Если (UObject* Object = InAssetData.GetAsset())
49   Возвращает CreateLibraryItem(TNotNull<UObject*>(Object))
52 Возвращает nullptr
```

<a id="sym-459853"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::SupportsObject

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 55 · function

```
bool UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::SupportsObject(TNotNull<UObject * > InObject) const
```

Границы Ctags · строки 55–58

```
57 Возвращает InObject->IsA<UTexture2D>()
```

<a id="sym-459854"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 60 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::CreateImageViewer(TNotNull<UObject * > InObject) const
```

Границы Ctags · строки 60–68

```
62 Если (UTexture2D* Texture = Cast<UTexture2D>(InObject))
64   Возвращает MakeShared<FTexture2DImageViewer>(Texture)
67 Возвращает nullptr
```

<a id="sym-459855"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 70 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::CreateLibraryItem(TNotNull<UObject * > InObject) const
```

Границы Ctags · строки 70–83

```
72 Если (UTexture2D* Texture = Cast<UTexture2D>(InObject))
74   Возвращает MakeShared<FTexture2DImageViewer::FItem>( FMediaImageViewer::GetObjectDisplayName(Texture), FText::Format(LOCTEXT("ToolTipFromat", "{0} [Texture 2D - {1}x{2}]"), FText::FromString(Texture->GetPathName()), FText::AsNumber(Texture->GetSurfaceWidth()), FText::AsNumber(Texture->GetSurfaceHeight())), Texture->HasAnyFlags(EObjectFlags::RF_Transient) || Texture->IsIn(GetTransientPackage()), Texture )
82 Возвращает nullptr
```

<a id="sym-459856"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::SupportsItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 85 · function

```
bool UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::SupportsItemType(FName InItemType) const
```

Результат определяет оператор == для левого операнда InItemType и правого операнда FTexture2DImageViewer::ItemTypeName.

Границы Ctags · строки 85–88

```
87 Возвращает InItemType == FTexture2DImageViewer::ItemTypeName
```

<a id="sym-459857"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 90 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::CreateLibraryItem(const FMediaViewerLibraryItem & InSavedItem) const
```

Границы Ctags · строки 90–100

```
92 Объявляет — FAssetData AssetData;
94 Если (IAssetRegistry::Get()->TryGetAssetByObjectPath(InSavedItem.GetStringValue(), AssetData) == UE::AssetRegistry::EExists::Exists)
96   Возвращает MakeShared<FTexture2DImageViewer::FItem>(FPrivateToken(), InSavedItem)
99 Возвращает nullptr
```

<a id="sym-459858"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 102 · function

```
UE::MediaViewer::Private::FTexture2DImageViewer::FItem::FItem(const FText & InName,const FText & InToolTip,bool bInTransient,TNotNull<UTexture2D * > InTexture)
```

Границы Ctags · строки 102–105

```
104 Пустое тело функции.
```

<a id="sym-459859"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 107 · function

```
UE::MediaViewer::Private::FTexture2DImageViewer::FItem::FItem(const FGuid & InId,const FText & InName,const FText & InToolTip,bool bInTransient,TNotNull<UTexture2D * > InTexture)
```

Границы Ctags · строки 107–111

```
110 Пустое тело функции.
```

<a id="sym-459860"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 113 · function

```
UE::MediaViewer::Private::FTexture2DImageViewer::FItem::FItem(FPrivateToken && InPrivateToken,const FMediaViewerLibraryItem & InItem)
```

Границы Ctags · строки 113–116

```
115 Пустое тело функции.
```

<a id="sym-459861"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::GetItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 118 · function

```
FName UE::MediaViewer::Private::FTexture2DImageViewer::FItem::GetItemType() const
```

Границы Ctags · строки 118–121

```
120 Возвращает FTexture2DImageViewer::ItemTypeName
```

<a id="sym-459862"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::GetItemTypeDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 123 · function

```
FText UE::MediaViewer::Private::FTexture2DImageViewer::FItem::GetItemTypeDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "Texture2D", "Texture 2D". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 123–126

```
125 Возвращает LOCTEXT("Texture2D", "Texture 2D")
```

<a id="sym-459863"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::GetItemTypeColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 128 · function

```
FSlateColor UE::MediaViewer::Private::FTexture2DImageViewer::FItem::GetItemTypeColor() const
```

Границы Ctags · строки 128–131

```
130 Возвращает GetClassColor(UTexture2D::StaticClass())
```

<a id="sym-459864"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::CreateThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 133 · function

```
TSharedPtr<FSlateBrush> UE::MediaViewer::Private::FTexture2DImageViewer::FItem::CreateThumbnail()
```

Границы Ctags · строки 133–153

```
135 Если (StringValue.IsEmpty())
137   Возвращает nullptr
140 Если (!Texture)
142   Записывает в Texture значение LoadObject<UTexture2D>(GetTransientPackage(), *StringValue)
144   Если (!Texture)
146     Возвращает nullptr
150 Объявляет — TSharedRef<FSlateImageBrush> ThumbnailBrush = MakeShared<FSlateImageBrush>(Texture, FVector2D(Texture->GetSurfaceWidth(), Texture->GetSurfaceDepth()));
152 Возвращает ThumbnailBrush
```

<a id="sym-459865"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 155 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FTexture2DImageViewer::FItem::CreateImageViewer() const
```

Границы Ctags · строки 155–178

```
157 Если (StringValue.IsEmpty())
159   Возвращает nullptr
162 Если (!Texture)
164   Записывает в Texture значение LoadAssetFromString<UTexture2D>(StringValue)
166   Если (!Texture)
168     Возвращает nullptr
172 Если (Id.IsValid())
174   Возвращает MakeShared<FTexture2DImageViewer>(Id, Texture)
177 Возвращает MakeShared<FTexture2DImageViewer>(Texture)
```

<a id="sym-459866"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::Clone

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 180 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FTexture2DImageViewer::FItem::Clone() const
```

Границы Ctags · строки 180–188

```
182 Если (StringValue.IsEmpty())
184   Возвращает nullptr
187 Возвращает MakeShared<FTexture2DImageViewer::FItem>(FPrivateToken(), *this)
```

<a id="sym-459867"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::AsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 190 · function

```
TOptional<FAssetData> UE::MediaViewer::Private::FTexture2DImageViewer::FItem::AsAsset() const
```

Границы Ctags · строки 190–201

```
192 Если (::IsValid(Texture))
194   Если (Texture->IsAsset())
196     Возвращает FAssetData(Texture)
200 Возвращает {}
```

<a id="sym-459868"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 203 · function

```
FString UE::MediaViewer::Private::FTexture2DImageViewer::FItem::GetReferencerName() const
```

Границы Ctags · строки 203–207

```
205 Объявляет — static const FString ReferencerName = TEXT("FTexture2DImageViewer::FItem");
206 Возвращает ReferencerName
```

<a id="sym-459869"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 209 · function

```
void UE::MediaViewer::Private::FTexture2DImageViewer::FItem::AddReferencedObjects(FReferenceCollector & InCollector)
```

Границы Ctags · строки 209–215

```
211 Если (Texture)
213   Вызывает InCollector.AddReferencedObject(Texture)
```

<a id="sym-459870"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FTexture2DImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 217 · function

```
UE::MediaViewer::Private::FTexture2DImageViewer::FTexture2DImageViewer(TNotNull<UTexture2D * > InTexture)
```

AST · строки 217–220

```
218 Инициализирует — : FTexture2DImageViewer(FGuid::NewGuid(), InTexture)
219 Пустое тело функции.
```

<a id="sym-459871"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FTexture2DImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 222 · function

```
UE::MediaViewer::Private::FTexture2DImageViewer::FTexture2DImageViewer(TNotNull<UTexture2D * > InTexture,const FText & InDisplayName)
```

AST · строки 222–226

```
223 Инициализирует — : FTexture2DImageViewer(InTexture)
225 Записывает в ImageInfo.DisplayName значение InDisplayName
```

<a id="sym-459872"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FTexture2DImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 228 · function

```
UE::MediaViewer::Private::FTexture2DImageViewer::FTexture2DImageViewer(const FGuid & InId,TNotNull<UTexture2D * > InTexture)
```

AST · строки 228–249

```
229 Инициализирует — : FMediaImageViewer({ InId, FIntPoint(InTexture->GetSurfaceWidth(), InTexture->GetSurfaceHeight()), InTexture->GetPlatformData()->Mips.Num(), FMediaImageViewer::GetObjectDisplayName(InTexture) }) , SampleCache(MakeShared<FTextureSampleCache>(InTexture, InTexture->GetPixelFormat())) , bValidImageSize(false)
238 Записывает в TextureSettings.Texture значение InTexture
239 Объявляет — FVector2D ImageSize = FVector2D::ZeroVector;
241 Если (TOptional<FIntPoint> TextureSize = GetTextureSize())
243   Записывает в ImageSize.X значение TextureSize->X
244   Записывает в ImageSize.Y значение TextureSize->Y
245   Записывает в bValidImageSize значение true
248 Записывает в Brush значение MakeShared<FSlateImageBrush>(InTexture, ImageSize)
```

<a id="sym-459873"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 251 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FTexture2DImageViewer::CreateLibraryItem() const
```

AST · строки 251–267

```
253 Объявляет — UTexture2D* Texture = TextureSettings.Texture;
255 Если (!Texture)
257   Возвращает nullptr
260 Возвращает MakeShared<FItem>( ImageInfo.Id, FMediaImageViewer::GetObjectDisplayName(Texture), FText::Format(LOCTEXT("ToolTipFromat", "{0} [Texture 2D - {1}x{2}]"), FText::FromString(Texture->GetPathName()), FText::AsNumber(Texture->GetSurfaceWidth()), FText::AsNumber(Texture->GetSurfaceHeight())), Texture->HasAnyFlags(EObjectFlags::RF_Transient) || Texture->IsIn(GetTransientPackage()), Texture )
```

<a id="sym-459874"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 269 · function

```
TOptional<TVariant<FColor,FLinearColor>> UE::MediaViewer::Private::FTexture2DImageViewer::GetPixelColor(const FIntPoint & InPixelCoords,int32 InMipLevel) const
```

AST · строки 269–307

```
271 Если (!SampleCache.IsValid() || !SampleCache->IsValid())
273   Возвращает {}
276 Если (InPixelCoords.X < 0 || InPixelCoords.Y < 0)
278   Возвращает {}
281 Если (InPixelCoords.X >= ImageInfo.Size.X || InPixelCoords.Y >= ImageInfo.Size.Y)
283   Возвращает {}
286 Объявляет — FIntPoint MirroredPixelCoords = InPixelCoords;
288 Если (EnumHasAllFlags(static_cast<EMediaImageMirrorPlane>(PaintSettings.MirrorPlanes), EMediaImageMirrorPlane::Horizontal))
290   Записывает в MirroredPixelCoords.X значение ImageInfo.Size.X - InPixelCoords.X - 1
293 Если (EnumHasAllFlags(static_cast<EMediaImageMirrorPlane>(PaintSettings.MirrorPlanes), EMediaImageMirrorPlane::Vertical))
295   Записывает в MirroredPixelCoords.Y значение ImageInfo.Size.Y - InPixelCoords.Y - 1
298 Если (const FLinearColor* PixelColor = SampleCache->GetPixelColor(MirroredPixelCoords))
300   Объявляет — TVariant<FColor, FLinearColor> PixelColorVariant;
301   Вызывает PixelColorVariant.Set<FLinearColor>(FMediaViewerUtils::CorrectGamma(*PixelColor))
303   Возвращает PixelColorVariant
306 Возвращает {}
```

<a id="sym-459875"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::GetCustomSettingsOnScope

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 309 · function

```
TSharedPtr<FStructOnScope> UE::MediaViewer::Private::FTexture2DImageViewer::GetCustomSettingsOnScope() const
```

AST · строки 309–315

```
311 Возвращает MakeShared<FStructOnScope>( FTexture2DImageViewerSettings::StaticStruct(), reinterpret_cast<uint8*>(&const_cast<FTexture2DImageViewerSettings&>(TextureSettings)) )
```

<a id="sym-459876"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 317 · function

```
void UE::MediaViewer::Private::FTexture2DImageViewer::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 317–325

```
319 Вызывает FMediaImageViewer::AddReferencedObjects(InCollector)
321 Вызывает InCollector.AddPropertyReferencesWithStructARO( FTexture2DImageViewerSettings::StaticStruct(), &TextureSettings )
```

<a id="sym-459877"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::NotifyPostChange

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 327 · function

```
void UE::MediaViewer::Private::FTexture2DImageViewer::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

AST · строки 327–335

```
329 Вызывает FMediaImageViewer::NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
331 Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(FMediaImagePaintSettings, MirrorPlanes))
333   Вызывает OnMirrored()
```

<a id="sym-459878"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::OnMirrored

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 337 · function

```
void UE::MediaViewer::Private::FTexture2DImageViewer::OnMirrored()
```

AST · строки 337–343

```
339 Если (SampleCache.IsValid())
341   Вызывает SampleCache->Invalidate()
```

<a id="sym-459879"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::GetTextureSize

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 345 · function

```
TOptional<FIntPoint> UE::MediaViewer::Private::FTexture2DImageViewer::GetTextureSize() const
```

AST · строки 345–368

```
347 Если (!TextureSettings.Texture)
349   Возвращает {}
352 Объявляет — FTexturePlatformData* PlatformData = TextureSettings.Texture->GetPlatformData();
354 Если (!PlatformData)
356   Возвращает {}
359 Если (FTextureResource* TextureResource = TextureSettings.Texture->GetResource())
361   Если (TextureResource->IsProxy())
363     Возвращает {}
367 Возвращает FIntPoint(TextureSettings.Texture->GetSurfaceWidth(), TextureSettings.Texture->GetSurfaceHeight())
```

<a id="sym-459880"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::OnOwnerCleanup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 370 · function

```
bool UE::MediaViewer::Private::FTexture2DImageViewer::OnOwnerCleanup(UObject * InObject)
```

AST · строки 370–386

```
372 Если (InObject && TextureSettings.Texture && (TextureSettings.Texture == InObject || TextureSettings.Texture->IsIn(InObject)))
375   Вызывает SampleCache.Reset()
377   Если (Brush.IsValid())
379     Вызывает Brush->SetResourceObject(nullptr)
382   Возвращает true
385 Возвращает false
```

<a id="sym-459881"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::PaintImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 388 · function

```
void UE::MediaViewer::Private::FTexture2DImageViewer::PaintImage(FMediaImageSlatePaintParams & InPaintParams,const FMediaImageSlatePaintGeometry & InPaintGeometry)
```

AST · строки 388–409

```
390 Если (!bValidImageSize)
392   Если (TOptional<FIntPoint> TextureSize = GetTextureSize())
394     Записывает в ImageInfo.Size.X значение TextureSettings.Texture->GetSurfaceWidth()
395     Записывает в ImageInfo.Size.Y значение TextureSettings.Texture->GetSurfaceHeight()
396     Записывает в bValidImageSize значение true
398     Если (Brush.IsValid())
400       Вызывает Brush->SetImageSize(FVector2D( TextureSettings.Texture->GetSurfaceWidth(), TextureSettings.Texture->GetSurfaceHeight() ))
408 Вызывает FMediaImageViewer::PaintImage(InPaintParams, InPaintGeometry)
```

<a id="sym-459882"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.cpp, строка 411 · function

```
FString UE::MediaViewer::Private::FTexture2DImageViewer::GetReferencerName() const
```

AST · строки 411–415

```
413 Объявляет — static const FString ReferencerName = TEXT("FTexture2DImageViewer");
414 Возвращает ReferencerName
```

<a id="sym-459883"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::FFactory

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 35 · function

```
UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::FFactory()
```

Выполняет присваивание Priority из 5000. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в Priority значение 5000
```

<a id="sym-459884"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::SupportsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 40 · prototype

```
bool UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::SupportsAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459850)

<a id="sym-459885"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 41 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::CreateImageViewer(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459851)

<a id="sym-459886"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 42 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::CreateLibraryItem(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459852)

<a id="sym-459887"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::SupportsObject

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 44 · prototype

```
bool UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::SupportsObject(TNotNull<UObject * > InObject) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459853)

<a id="sym-459888"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 45 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::CreateImageViewer(TNotNull<UObject * > InObject) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459854)

<a id="sym-459889"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 46 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::CreateLibraryItem(TNotNull<UObject * > InObject) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459855)

<a id="sym-459890"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::SupportsItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 48 · prototype

```
bool UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::SupportsItemType(FName InItemType) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459856)

<a id="sym-459891"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 49 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FTexture2DImageViewer::FFactory::CreateLibraryItem(const FMediaViewerLibraryItem & InSavedItem) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459857)

<a id="sym-459892"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 56 · prototype

```
UE::MediaViewer::Private::FTexture2DImageViewer::FItem::FItem(const FText & InName,const FText & InToolTip,bool bInTransient,TNotNull<UTexture2D * > InTexture)
```

[Разбор связанной реализации](symbols-0460.md#sym-459858)

<a id="sym-459893"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 58 · prototype

```
UE::MediaViewer::Private::FTexture2DImageViewer::FItem::FItem(const FGuid & InId,const FText & InName,const FText & InToolTip,bool bInTransient,TNotNull<UTexture2D * > InTexture)
```

[Разбор связанной реализации](symbols-0460.md#sym-459859)

<a id="sym-459894"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 60 · prototype

```
UE::MediaViewer::Private::FTexture2DImageViewer::FItem::FItem(FPrivateToken && InPrivateToken,const FMediaViewerLibraryItem & InItem)
```

[Разбор связанной реализации](symbols-0460.md#sym-459860)

<a id="sym-459895"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::~FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 62 · prototype

```
UE::MediaViewer::Private::FTexture2DImageViewer::FItem::~FItem()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-459896"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::GetItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 65 · prototype

```
FName UE::MediaViewer::Private::FTexture2DImageViewer::FItem::GetItemType() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459861)

Комментарий исходника

```
~ Begin FMediaViewerLibraryItem
```

<a id="sym-459897"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::GetItemTypeDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 66 · prototype

```
FText UE::MediaViewer::Private::FTexture2DImageViewer::FItem::GetItemTypeDisplayName() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459862)

<a id="sym-459898"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::GetItemTypeColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 67 · prototype

```
FSlateColor UE::MediaViewer::Private::FTexture2DImageViewer::FItem::GetItemTypeColor() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459863)

<a id="sym-459899"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::CreateThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 68 · prototype

```
TSharedPtr<FSlateBrush> UE::MediaViewer::Private::FTexture2DImageViewer::FItem::CreateThumbnail()
```

[Разбор связанной реализации](symbols-0460.md#sym-459864)

<a id="sym-459900"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 69 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FTexture2DImageViewer::FItem::CreateImageViewer() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459865)

<a id="sym-459901"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::Clone

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 70 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FTexture2DImageViewer::FItem::Clone() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459866)

<a id="sym-459902"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::AsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 71 · prototype

```
TOptional<FAssetData> UE::MediaViewer::Private::FTexture2DImageViewer::FItem::AsAsset() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459867)

<a id="sym-459903"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 75 · prototype

```
FString UE::MediaViewer::Private::FTexture2DImageViewer::FItem::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459868)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-459904"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FItem::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 76 · prototype

```
void UE::MediaViewer::Private::FTexture2DImageViewer::FItem::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0460.md#sym-459869)

<a id="sym-459905"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FTexture2DImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 82 · prototype

```
UE::MediaViewer::Private::FTexture2DImageViewer::FTexture2DImageViewer(TNotNull<UTexture2D * > InTexture)
```

[Разбор связанной реализации](symbols-0460.md#sym-459870)

<a id="sym-459906"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FTexture2DImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 83 · prototype

```
UE::MediaViewer::Private::FTexture2DImageViewer::FTexture2DImageViewer(const FGuid & InId,TNotNull<UTexture2D * > InTexture)
```

[Разбор связанной реализации](symbols-0460.md#sym-459872)

<a id="sym-459907"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::FTexture2DImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 91 · prototype

```
UE::MediaViewer::Private::FTexture2DImageViewer::FTexture2DImageViewer(TNotNull<UTexture2D * > InTexture,const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-0460.md#sym-459871)

Комментарий исходника

```
Constructs a viewer for InTexture but overrides the display name shown in the viewer
UI with InDisplayName. Use this when the texture's UObject name (which cannot contain
dots or other characters allowed in file names) does not match the label the user
expects to see.
```

<a id="sym-459908"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::~FTexture2DImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 93 · prototype

```
UE::MediaViewer::Private::FTexture2DImageViewer::~FTexture2DImageViewer()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-459909"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 96 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FTexture2DImageViewer::CreateLibraryItem() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459873)

Комментарий исходника

```
~ Begin FMediaImageViewer
```

<a id="sym-459910"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::OnOwnerCleanup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 97 · prototype

```
bool UE::MediaViewer::Private::FTexture2DImageViewer::OnOwnerCleanup(UObject * InObject)
```

[Разбор связанной реализации](symbols-0460.md#sym-459880)

<a id="sym-459911"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 98 · prototype

```
TOptional<TVariant<FColor,FLinearColor>> UE::MediaViewer::Private::FTexture2DImageViewer::GetPixelColor(const FIntPoint & InPixelCoords,int32 InMipLevel) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459874)

<a id="sym-459912"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::GetCustomSettingsOnScope

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 99 · prototype

```
TSharedPtr<FStructOnScope> UE::MediaViewer::Private::FTexture2DImageViewer::GetCustomSettingsOnScope() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459875)

<a id="sym-459913"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::OnMirrored

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 100 · prototype

```
void UE::MediaViewer::Private::FTexture2DImageViewer::OnMirrored()
```

[Разбор связанной реализации](symbols-0460.md#sym-459878)

<a id="sym-459914"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 104 · prototype

```
FString UE::MediaViewer::Private::FTexture2DImageViewer::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459882)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-459915"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 105 · prototype

```
void UE::MediaViewer::Private::FTexture2DImageViewer::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0460.md#sym-459876)

<a id="sym-459916"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::NotifyPostChange

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 109 · prototype

```
void UE::MediaViewer::Private::FTexture2DImageViewer::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0460.md#sym-459877)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-459917"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::GetTextureSize

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 117 · prototype

```
TOptional<FIntPoint> UE::MediaViewer::Private::FTexture2DImageViewer::GetTextureSize() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459879)

<a id="sym-459918"></a>

## UE::MediaViewer::Private::FTexture2DImageViewer::PaintImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/Texture2DImageViewer.h, строка 120 · prototype

```
void UE::MediaViewer::Private::FTexture2DImageViewer::PaintImage(FMediaImageSlatePaintParams & InPaintParams,const FMediaImageSlatePaintGeometry & InPaintGeometry)
```

[Разбор связанной реализации](symbols-0460.md#sym-459881)

Комментарий исходника

```
~ Begin FMediaImageViewer
```

<a id="sym-459919"></a>

## UE::MediaViewer::Private::FTextureMipCache::FTextureMipCache

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureMipCache.cpp, строка 10 · function

```
UE::MediaViewer::Private::FTextureMipCache::FTextureMipCache()
```

Передаёт управление Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает Invalidate()
```

<a id="sym-459920"></a>

## UE::MediaViewer::Private::FTextureMipCache::FTextureMipCache

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureMipCache.cpp, строка 15 · function

```
UE::MediaViewer::Private::FTextureMipCache::FTextureMipCache(TNotNull<UTexture * > InTexture)
```

AST · строки 15–25

```
17 Если (!InTexture->Source.IsValid())
19   Вызывает Invalidate()
20   Завершает вызов без значения
23 Записывает в TextureWeak значение InTexture
24 Вызывает Mips.SetNumZeroed(InTexture->Source.GetNumMips())
```

<a id="sym-459921"></a>

## UE::MediaViewer::Private::FTextureMipCache::GetMipImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureMipCache.cpp, строка 27 · function

```
const FImage * UE::MediaViewer::Private::FTextureMipCache::GetMipImage(int32 InMipLevel) const
```

AST · строки 27–45

```
29 Если (!Mips.IsValidIndex(InMipLevel))
31   Возвращает nullptr
34 Если (Mips[InMipLevel].State == EMipState::NotCached)
36   Вызывает const_cast<FTextureMipCache*>(this)->CreateMipImage(InMipLevel)
39 Если (Mips[InMipLevel].State == EMipState::Failed)
41   Возвращает nullptr
44 Возвращает &Mips[InMipLevel].Image
```

<a id="sym-459922"></a>

## UE::MediaViewer::Private::FTextureMipCache::Invalidate

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureMipCache.cpp, строка 47 · function

```
void UE::MediaViewer::Private::FTextureMipCache::Invalidate()
```

AST · строки 47–58

```
49 Объявляет — UTexture* Texture = TextureWeak.Get();
51 Если (!Texture)
53   Вызывает Mips.SetNum(0)
54   Завершает вызов без значения
57 Вызывает Mips.SetNumZeroed(Texture->Source.GetNumMips())
```

<a id="sym-459923"></a>

## UE::MediaViewer::Private::FTextureMipCache::CreateMipImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureMipCache.cpp, строка 60 · function

```
void UE::MediaViewer::Private::FTextureMipCache::CreateMipImage(int32 InMipLevel)
```

AST · строки 60–73

```
62 Объявляет — UTexture* Texture = TextureWeak.Get();
64 Если (!Texture)
66   Записывает в Mips[InMipLevel].State значение EMipState::Failed
67   Завершает вызов без значения
70 Записывает в Mips[InMipLevel].State значение Texture->Source.GetMipImage(Mips[InMipLevel].Image, InMipLevel) ? EMipState::Cached : EMipState::Failed
```

<a id="sym-459924"></a>

## UE::MediaViewer::Private::FTextureMipCache::FTextureMipCache

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureMipCache.h, строка 32 · prototype

```
UE::MediaViewer::Private::FTextureMipCache::FTextureMipCache()
```

[Разбор связанной реализации](symbols-0460.md#sym-459919)

<a id="sym-459925"></a>

## UE::MediaViewer::Private::FTextureMipCache::FTextureMipCache

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureMipCache.h, строка 33 · prototype

```
UE::MediaViewer::Private::FTextureMipCache::FTextureMipCache(TNotNull<UTexture * > InTexture)
```

[Разбор связанной реализации](symbols-0460.md#sym-459920)

<a id="sym-459926"></a>

## UE::MediaViewer::Private::FTextureMipCache::GetMipImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureMipCache.h, строка 35 · prototype

```
const FImage * UE::MediaViewer::Private::FTextureMipCache::GetMipImage(int32 InMipLevel) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459921)

<a id="sym-459927"></a>

## UE::MediaViewer::Private::FTextureMipCache::Invalidate

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureMipCache.h, строка 37 · prototype

```
void UE::MediaViewer::Private::FTextureMipCache::Invalidate()
```

[Разбор связанной реализации](symbols-0460.md#sym-459922)

<a id="sym-459928"></a>

## UE::MediaViewer::Private::FTextureMipCache::CreateMipImage

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureMipCache.h, строка 43 · prototype

```
void UE::MediaViewer::Private::FTextureMipCache::CreateMipImage(int32 InMipLevel)
```

[Разбор связанной реализации](symbols-0460.md#sym-459923)

<a id="sym-459929"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::SupportsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 22 · function

```
bool UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::SupportsAsset(const FAssetData & InAssetData) const
```

Границы Ctags · строки 22–30

```
24 Если (UClass* Class = InAssetData.GetClass(EResolveClass::Yes))
26   Возвращает Class->IsChildOf<UTextureRenderTarget2D>()
29 Возвращает false
```

<a id="sym-459930"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 32 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::CreateImageViewer(const FAssetData & InAssetData) const
```

Границы Ctags · строки 32–40

```
34 Если (UObject* Object = InAssetData.GetAsset())
36   Возвращает CreateImageViewer(TNotNull<UObject*>(Object))
39 Возвращает nullptr
```

<a id="sym-459931"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 42 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::CreateLibraryItem(const FAssetData & InAssetData) const
```

Границы Ctags · строки 42–50

```
44 Если (UObject* Object = InAssetData.GetAsset())
46   Возвращает CreateLibraryItem(TNotNull<UObject*>(Object))
49 Возвращает nullptr
```

<a id="sym-459932"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::SupportsObject

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 52 · function

```
bool UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::SupportsObject(TNotNull<UObject * > InObject) const
```

Границы Ctags · строки 52–55

```
54 Возвращает InObject->IsA<UTextureRenderTarget2D>()
```

<a id="sym-459933"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 57 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::CreateImageViewer(TNotNull<UObject * > InObject) const
```

Границы Ctags · строки 57–65

```
59 Если (UTextureRenderTarget2D* RenderTarget = Cast<UTextureRenderTarget2D>(InObject))
61   Возвращает MakeShared<FTextureRenderTarget2DImageViewer>(RenderTarget)
64 Возвращает nullptr
```

<a id="sym-459934"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 67 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::CreateLibraryItem(TNotNull<UObject * > InObject) const
```

Границы Ctags · строки 67–80

```
69 Если (UTextureRenderTarget2D* RenderTarget = Cast<UTextureRenderTarget2D>(InObject))
71   Возвращает MakeShared<FTextureRenderTarget2DImageViewer::FItem>( FMediaImageViewer::GetObjectDisplayName(RenderTarget), FText::Format(LOCTEXT("ToolTipFromat", "{0} [Render Target 2D - {1}x{2}]"), FText::FromString(RenderTarget->GetPathName()), FText::AsNumber(RenderTarget->GetSurfaceWidth()), FText::AsNumber(RenderTarget->GetSurfaceHeight())), RenderTarget->HasAnyFlags(EObjectFlags::RF_Transient) || RenderTarget->IsIn(GetTransientPackage()), RenderTarget )
79 Возвращает nullptr
```

<a id="sym-459935"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::SupportsItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 82 · function

```
bool UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::SupportsItemType(FName InItemType) const
```

Результат определяет оператор == для левого операнда InItemType и правого операнда FTextureRenderTarget2DImageViewer::ItemTypeName.

Границы Ctags · строки 82–85

```
84 Возвращает InItemType == FTextureRenderTarget2DImageViewer::ItemTypeName
```

<a id="sym-459936"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 87 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::CreateLibraryItem(const FMediaViewerLibraryItem & InSavedItem) const
```

Границы Ctags · строки 87–98

```
90 Объявляет — FAssetData AssetData;
92 Если (IAssetRegistry::Get()->TryGetAssetByObjectPath(InSavedItem.GetStringValue(), AssetData) == UE::AssetRegistry::EExists::Exists)
94   Возвращает MakeShared<FTextureRenderTarget2DImageViewer::FItem>(FPrivateToken(), InSavedItem)
97 Возвращает nullptr
```

<a id="sym-459937"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 100 · function

```
UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::FItem(const FText & InName,const FText & InToolTip,bool bInTransient,TNotNull<UTextureRenderTarget2D * > InRenderTarget)
```

Границы Ctags · строки 100–103

```
102 Пустое тело функции.
```

<a id="sym-459938"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 105 · function

```
UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::FItem(const FGuid & InId,const FText & InName,const FText & InToolTip,bool bInTransient,TNotNull<UTextureRenderTarget2D * > InRenderTarget)
```

Границы Ctags · строки 105–109

```
108 Пустое тело функции.
```

<a id="sym-459939"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 111 · function

```
UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::FItem(FPrivateToken && InPrivateToken,const FMediaViewerLibraryItem & InItem)
```

Границы Ctags · строки 111–114

```
113 Пустое тело функции.
```

<a id="sym-459940"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::GetItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 116 · function

```
FName UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::GetItemType() const
```

Границы Ctags · строки 116–119

```
118 Возвращает FTextureRenderTarget2DImageViewer::ItemTypeName
```

<a id="sym-459941"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::GetItemTypeDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 121 · function

```
FText UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::GetItemTypeDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TextureRenderTarget2D", "Render Target 2D". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 121–124

```
123 Возвращает LOCTEXT("TextureRenderTarget2D", "Render Target 2D")
```

<a id="sym-459942"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::GetItemTypeColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 126 · function

```
FSlateColor UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::GetItemTypeColor() const
```

Границы Ctags · строки 126–129

```
128 Возвращает GetClassColor(UTextureRenderTarget2D::StaticClass())
```

<a id="sym-459943"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::CreateThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 131 · function

```
TSharedPtr<FSlateBrush> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::CreateThumbnail()
```

Границы Ctags · строки 131–143

```
133 Объявляет — UTextureRenderTarget2D* RenderTarget = LoadAssetFromString<UTextureRenderTarget2D>(StringValue);
135 Если (!RenderTarget)
137   Возвращает nullptr
140 Объявляет — TSharedRef<FSlateImageBrush> ThumbnailBrush = MakeShared<FSlateImageBrush>(RenderTarget, FVector2D(RenderTarget->GetSurfaceWidth(), RenderTarget->GetSurfaceDepth()));
142 Возвращает ThumbnailBrush
```

<a id="sym-459944"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 145 · function

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::CreateImageViewer() const
```

Границы Ctags · строки 145–160

```
147 Объявляет — UTextureRenderTarget2D* RenderTarget = LoadAssetFromString<UTextureRenderTarget2D>(StringValue);
149 Если (!RenderTarget)
151   Возвращает nullptr
154 Если (Id.IsValid())
156   Возвращает MakeShared<FTextureRenderTarget2DImageViewer>(Id, RenderTarget)
159 Возвращает MakeShared<FTextureRenderTarget2DImageViewer>(RenderTarget)
```

<a id="sym-459945"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::Clone

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 162 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::Clone() const
```

Границы Ctags · строки 162–170

```
164 Если (StringValue.IsEmpty())
166   Возвращает nullptr
169 Возвращает MakeShared<FTextureRenderTarget2DImageViewer::FItem>(FPrivateToken(), *this)
```

<a id="sym-459946"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::AsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 172 · function

```
TOptional<FAssetData> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::AsAsset() const
```

Границы Ctags · строки 172–183

```
174 Если (UTextureRenderTarget2D* RenderTarget = LoadAssetFromString<UTextureRenderTarget2D>(StringValue))
176   Если (RenderTarget->IsAsset())
178     Возвращает FAssetData(RenderTarget)
182 Возвращает {}
```

<a id="sym-459947"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FTextureRenderTarget2DImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 185 · function

```
UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FTextureRenderTarget2DImageViewer(TNotNull<UTextureRenderTarget2D * > InRenderTarget)
```

AST · строки 185–188

```
186 Инициализирует — : FTextureRenderTarget2DImageViewer(FGuid::NewGuid(), InRenderTarget)
187 Пустое тело функции.
```

<a id="sym-459948"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FTextureRenderTarget2DImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 190 · function

```
UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FTextureRenderTarget2DImageViewer(const FGuid & InId,TNotNull<UTextureRenderTarget2D * > InRenderTarget)
```

AST · строки 190–208

```
191 Инициализирует — : FMediaImageViewer({ InId, FIntPoint(InRenderTarget->GetSurfaceWidth(), InRenderTarget->GetSurfaceHeight()), InRenderTarget->GetNumMips(), FMediaImageViewer::GetObjectDisplayName(InRenderTarget) })
198 Обновляет DrawEffects операцией |= с ESlateDrawEffect::PreMultipliedAlpha
200 Записывает в RenderTargetSettings.RenderTarget значение InRenderTarget
202 Записывает в Brush значение MakeShared<FSlateImageBrush>( InRenderTarget, FVector2D(InRenderTarget->GetSurfaceWidth(), InRenderTarget->GetSurfaceHeight()) )
207 Записывает в SampleCache значение MakeShared<FTextureSampleCache>(InRenderTarget, InRenderTarget->GetFormat())
```

<a id="sym-459949"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 210 · function

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::CreateLibraryItem() const
```

AST · строки 210–226

```
212 Объявляет — UTextureRenderTarget2D* RenderTarget = RenderTargetSettings.RenderTarget;
214 Если (!RenderTarget)
216   Возвращает nullptr
219 Возвращает MakeShared<FItem>( ImageInfo.Id, FMediaImageViewer::GetObjectDisplayName(RenderTarget), FText::Format(LOCTEXT("ToolTipFromat", "{0} [Render Target 2D - {1}x{2}]"), FText::FromString(RenderTarget->GetPathName()), FText::AsNumber(RenderTarget->GetSurfaceWidth()), FText::AsNumber(RenderTarget->GetSurfaceHeight())), RenderTarget->HasAnyFlags(EObjectFlags::RF_Transient) || RenderTarget->IsIn(GetTransientPackage()), RenderTarget )
```

<a id="sym-459950"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 228 · function

```
TOptional<TVariant<FColor,FLinearColor>> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::GetPixelColor(const FIntPoint & InPixelCoords,int32 InMipLevel) const
```

AST · строки 228–271

```
230 Если (!SampleCache.IsValid() || !SampleCache->IsValid())
232   Возвращает {}
236 Вызывает SampleCache->MarkDirty()
238 Если (InPixelCoords.X < 0 || InPixelCoords.Y < 0)
240   Вызывает SampleCache->Invalidate()
241   Возвращает {}
244 Если (InPixelCoords.X >= ImageInfo.Size.X || InPixelCoords.Y >= ImageInfo.Size.Y)
246   Вызывает SampleCache->Invalidate()
247   Возвращает {}
250 Объявляет — FIntPoint MirroredPixelCoords = InPixelCoords;
252 Если (EnumHasAllFlags(static_cast<EMediaImageMirrorPlane>(PaintSettings.MirrorPlanes), EMediaImageMirrorPlane::Horizontal))
254   Записывает в MirroredPixelCoords.X значение ImageInfo.Size.X - InPixelCoords.X - 1
257 Если (EnumHasAllFlags(static_cast<EMediaImageMirrorPlane>(PaintSettings.MirrorPlanes), EMediaImageMirrorPlane::Vertical))
259   Записывает в MirroredPixelCoords.Y значение ImageInfo.Size.Y - InPixelCoords.Y - 1
262 Если (const FLinearColor* PixelColor = SampleCache->GetPixelColor(MirroredPixelCoords))
264   Объявляет — TVariant<FColor, FLinearColor> PixelColorVariant;
265   Вызывает PixelColorVariant.Set<FLinearColor>(FMediaViewerUtils::CorrectGamma(*PixelColor))
267   Возвращает PixelColorVariant
270 Возвращает {}
```

<a id="sym-459951"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::GetCustomSettingsOnScope

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 273 · function

```
TSharedPtr<FStructOnScope> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::GetCustomSettingsOnScope() const
```

AST · строки 273–279

```
275 Возвращает MakeShared<FStructOnScope>( FTextureRenderTarget2DImageViewerSettings::StaticStruct(), reinterpret_cast<uint8*>(&const_cast<FTextureRenderTarget2DImageViewerSettings&>(RenderTargetSettings)) )
```

<a id="sym-459952"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 281 · function

```
void UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 281–289

```
283 Вызывает FMediaImageViewer::AddReferencedObjects(InCollector)
285 Вызывает InCollector.AddPropertyReferencesWithStructARO( FTextureRenderTarget2DImageViewerSettings::StaticStruct(), &RenderTargetSettings )
```

<a id="sym-459953"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::NotifyPostChange

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 291 · function

```
void UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

AST · строки 291–299

```
293 Вызывает FMediaImageViewer::NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
295 Если (InPropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(FMediaImagePaintSettings, MirrorPlanes))
297   Вызывает OnMirrored()
```

<a id="sym-459954"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::OnMirrored

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 301 · function

```
void UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::OnMirrored()
```

AST · строки 301–307

```
303 Если (SampleCache.IsValid())
305   Вызывает SampleCache->Invalidate()
```

<a id="sym-459955"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::OnOwnerCleanup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 309 · function

```
bool UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::OnOwnerCleanup(UObject * InObject)
```

AST · строки 309–325

```
311 Если (InObject && RenderTargetSettings.RenderTarget && (RenderTargetSettings.RenderTarget == InObject || RenderTargetSettings.RenderTarget->IsIn(InObject)))
314   Вызывает SampleCache.Reset()
316   Если (Brush.IsValid())
318     Вызывает Brush->SetResourceObject(nullptr)
321   Возвращает true
324 Возвращает false
```

<a id="sym-459956"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.cpp, строка 327 · function

```
FString UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::GetReferencerName() const
```

AST · строки 327–331

```
329 Объявляет — static const FString ReferencerName = TEXT("FTextureRenderTarget2DImageViewer");
330 Возвращает ReferencerName
```

<a id="sym-459957"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::FFactory

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 33 · function

```
UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::FFactory()
```

Выполняет присваивание Priority из 4000. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–36

```
35 Записывает в Priority значение 4000
```

<a id="sym-459958"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::SupportsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 38 · prototype

```
bool UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::SupportsAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459929)

<a id="sym-459959"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 39 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::CreateImageViewer(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459930)

<a id="sym-459960"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 40 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::CreateLibraryItem(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459931)

<a id="sym-459961"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::SupportsObject

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 42 · prototype

```
bool UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::SupportsObject(TNotNull<UObject * > InObject) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459932)

<a id="sym-459962"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 43 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::CreateImageViewer(TNotNull<UObject * > InObject) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459933)

<a id="sym-459963"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 44 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::CreateLibraryItem(TNotNull<UObject * > InObject) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459934)

<a id="sym-459964"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::SupportsItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 46 · prototype

```
bool UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::SupportsItemType(FName InItemType) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459935)

<a id="sym-459965"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 47 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FFactory::CreateLibraryItem(const FMediaViewerLibraryItem & InSavedItem) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459936)

<a id="sym-459966"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 52 · prototype

```
UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::FItem(const FText & InName,const FText & InToolTip,bool bInTransient,TNotNull<UTextureRenderTarget2D * > InRenderTarget)
```

[Разбор связанной реализации](symbols-0460.md#sym-459937)

<a id="sym-459967"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 54 · prototype

```
UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::FItem(const FGuid & InId,const FText & InName,const FText & InToolTip,bool bInTransient,TNotNull<UTextureRenderTarget2D * > InRenderTarget)
```

[Разбор связанной реализации](symbols-0460.md#sym-459938)

<a id="sym-459968"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 56 · prototype

```
UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::FItem(FPrivateToken && InPrivateToken,const FMediaViewerLibraryItem & InItem)
```

[Разбор связанной реализации](symbols-0460.md#sym-459939)

<a id="sym-459969"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::~FItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 58 · prototype

```
UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::~FItem()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-459970"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::GetItemType

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 61 · prototype

```
FName UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::GetItemType() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459940)

Комментарий исходника

```
~ Begin FMediaViewerLibraryItem
```

<a id="sym-459971"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::GetItemTypeDisplayName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 62 · prototype

```
FText UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::GetItemTypeDisplayName() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459941)

<a id="sym-459972"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::GetItemTypeColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 63 · prototype

```
FSlateColor UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::GetItemTypeColor() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459942)

<a id="sym-459973"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::CreateThumbnail

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 64 · prototype

```
TSharedPtr<FSlateBrush> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::CreateThumbnail()
```

[Разбор связанной реализации](symbols-0460.md#sym-459943)

<a id="sym-459974"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::CreateImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 65 · prototype

```
TSharedPtr<FMediaImageViewer> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::CreateImageViewer() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459944)

<a id="sym-459975"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::Clone

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 66 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::Clone() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459945)

<a id="sym-459976"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::AsAsset

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 67 · prototype

```
TOptional<FAssetData> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FItem::AsAsset() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459946)

<a id="sym-459977"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FTextureRenderTarget2DImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 73 · prototype

```
UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FTextureRenderTarget2DImageViewer(TNotNull<UTextureRenderTarget2D * > InTextureRenderTarget2D)
```

[Разбор связанной реализации](symbols-0460.md#sym-459947)

<a id="sym-459978"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FTextureRenderTarget2DImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 74 · prototype

```
UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::FTextureRenderTarget2DImageViewer(const FGuid & InId,TNotNull<UTextureRenderTarget2D * > InTextureRenderTarget2D)
```

[Разбор связанной реализации](symbols-0460.md#sym-459948)

<a id="sym-459979"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::~FTextureRenderTarget2DImageViewer

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 76 · prototype

```
UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::~FTextureRenderTarget2DImageViewer()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-459980"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::CreateLibraryItem

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 79 · prototype

```
TSharedPtr<FMediaViewerLibraryItem> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::CreateLibraryItem() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459949)

Комментарий исходника

```
~ Begin FMediaImageViewer
```

<a id="sym-459981"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::OnOwnerCleanup

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 80 · prototype

```
bool UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::OnOwnerCleanup(UObject * InObject)
```

[Разбор связанной реализации](symbols-0460.md#sym-459955)

<a id="sym-459982"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::GetPixelColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 81 · prototype

```
TOptional<TVariant<FColor,FLinearColor>> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::GetPixelColor(const FIntPoint & InPixelCoords,int32 InMipLevel) const
```

[Разбор связанной реализации](symbols-0460.md#sym-459950)

<a id="sym-459983"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::GetCustomSettingsOnScope

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 82 · prototype

```
TSharedPtr<FStructOnScope> UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::GetCustomSettingsOnScope() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459951)

<a id="sym-459984"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::OnMirrored

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 83 · prototype

```
void UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::OnMirrored()
```

[Разбор связанной реализации](symbols-0460.md#sym-459954)

<a id="sym-459985"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::GetReferencerName

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 87 · prototype

```
FString UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0460.md#sym-459956)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-459986"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::AddReferencedObjects

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 88 · prototype

```
void UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0460.md#sym-459952)

<a id="sym-459987"></a>

## UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::NotifyPostChange

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureRenderTarget2DImageViewer.h, строка 92 · prototype

```
void UE::MediaViewer::Private::FTextureRenderTarget2DImageViewer::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0460.md#sym-459953)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-459988"></a>

## UE::MediaViewer::Private::FMediaViewerTextureSampleResource::ShouldSample

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 54 · function

```
bool UE::MediaViewer::Private::FMediaViewerTextureSampleResource::ShouldSample(const FIntPoint & InCoordinates,uint8 InMipLevel,const TOptional<FTimespan> & InTime) const
```

AST · строки 54–60

```
56 Объявляет — FScopeLock Lock(&SampleCS);
57 Возвращает bDirty || !CachedSample.IsSet() || InCoordinates != CachedSample->Coordinates || InMipLevel != CachedSample->MipLevel || (InTime.IsSet() && (CachedSample->Time != InTime.GetValue()))
```

<a id="sym-459989"></a>

## UE::MediaViewer::Private::FMediaViewerTextureSampleResource::TryGetCachedColor

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 62 · function

```
const FLinearColor * UE::MediaViewer::Private::FMediaViewerTextureSampleResource::TryGetCachedColor() const
```

AST · строки 62–66

```
64 Объявляет — FScopeLock Lock(&SampleCS);
65 Возвращает CachedSample.IsSet() ? &CachedSample->Color : nullptr
```

<a id="sym-459990"></a>

## UE::MediaViewer::Private::FMediaViewerTextureSampleResource::MarkDirty

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 68 · function

```
void UE::MediaViewer::Private::FMediaViewerTextureSampleResource::MarkDirty()
```

AST · строки 68–72

```
70 Объявляет — FScopeLock Lock(&SampleCS);
71 Записывает в bDirty значение true
```

<a id="sym-459991"></a>

## UE::MediaViewer::Private::FMediaViewerTextureSampleResource::Invalidate

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 74 · function

```
void UE::MediaViewer::Private::FMediaViewerTextureSampleResource::Invalidate()
```

AST · строки 74–81

```
76 Объявляет — FScopeLock Lock(&SampleCS);
77 Вызывает CachedSample.Reset()
80 Записывает в bDirty значение true
```

<a id="sym-459992"></a>

## UE::MediaViewer::Private::FMediaViewerTextureSampleResource::TryReservePump

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 88 · function

```
bool UE::MediaViewer::Private::FMediaViewerTextureSampleResource::TryReservePump()
```

AST · строки 88–91

```
90 Возвращает !bPumpQueued.exchange(true, std::memory_order_acq_rel)
```

<a id="sym-459993"></a>

## UE::MediaViewer::Private::FMediaViewerTextureSampleResource::Init_RenderThread

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 95 · function

```
void UE::MediaViewer::Private::FMediaViewerTextureSampleResource::Init_RenderThread()
```

AST · строки 95–99

```
97 Вызывает check(IsInRenderingThread())
98 Записывает в Readback значение MakeUnique<FRHIGPUTextureReadback>(TEXT("MediaViewerColorPickerReadback"))
```

<a id="sym-459994"></a>

## UE::MediaViewer::Private::FMediaViewerTextureSampleResource::ReleasePumpReservation_RenderThread

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 101 · function

```
void UE::MediaViewer::Private::FMediaViewerTextureSampleResource::ReleasePumpReservation_RenderThread()
```

AST · строки 101–105

```
103 Вызывает check(IsInRenderingThread())
104 Вызывает bPumpQueued.store(false, std::memory_order_release)
```

<a id="sym-459995"></a>

## UE::MediaViewer::Private::FMediaViewerTextureSampleResource::Pump_RenderThread

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 107 · function

```
void UE::MediaViewer::Private::FMediaViewerTextureSampleResource::Pump_RenderThread(FRHICommandListImmediate & InRHICmdList,UTexture * InSource,UTextureRenderTarget2D * InIntermediate,const FIntPoint & InCoordinates,uint8 InMipLevel,const TOptional<FTimespan> & InTime)
```

AST · строки 107–219

```
109 Вызывает check(IsInRenderingThread())
112 Объявляет — const bool bIsMediaTexture = InSource->HasRuntimeVariableSRGB();
117 Если (bReadbackInFlight && Readback->IsReady())
119   Объявляет — int32 RowPitchInPixels = 0;
120   Если (void* Data = Readback->Lock(RowPitchInPixels))
122     Объявляет — const FFloat16Color* Pixel = static_cast<const FFloat16Color*>(Data);
123     Объявляет — const FLinearColor RawColor(*Pixel);
126     Объявляет — const FLinearColor Color = bIsMediaTexture ? UE::Color::Encode(UE::Color::EEncoding::sRGB, RawColor) : RawColor;
129     Объявляет — FScopeLock Lock(&SampleCS);
130     Записывает в CachedSample значение { PendingCoordinates, PendingMipLevel, PendingTime, Color }
131     Записывает в bDirty значение false
134     Вызывает Readback->Unlock()
137   Записывает в bReadbackInFlight значение false
141 Если (bReadbackInFlight)
143   Завершает вызов без значения
146 Объявляет — FTextureResource* SourceResource = InSource->GetResource();
148 Если (!SourceResource || !SourceResource->TextureRHI.IsValid())
150   Завершает вызов без значения
153 Объявляет — constexpr uint32 MinDimension = 3;
155 Если (SourceResource->GetSizeX() < MinDimension || SourceResource->GetSizeY() < MinDimension)
157   Завершает вызов без значения
160 Объявляет — FTextureResource* IntermediateResource = InIntermediate->GetResource();
162 Если (!IntermediateResource || !IntermediateResource->TextureRHI.IsValid())
164   Завершает вызов без значения
170 Объявляет — const uint32 NumMips = FMath::Max<uint32>(1, SourceResource->TextureRHI->GetNumMips());
171 Объявляет — const uint8 ClampedMipLevel = static_cast<uint8>(FMath::Min<uint32>(InMipLevel, NumMips - 1));
176 Объявляет — const FIntPoint Mip0Coords( FMath::Clamp(InCoordinates.X, 0, static_cast<int32>(SourceResource->GetSizeX()) - 1), FMath::Clamp(InCoordinates.Y, 0, static_cast<int32>(SourceResource->GetSizeY()) - 1) );
181 Объявляет — const FIntPoint MipCoords( Mip0Coords.X >> ClampedMipLevel, Mip0Coords.Y >> ClampedMipLevel );
188 Объявляет — FRDGBuilder GraphBuilder(InRHICmdList);
190 Объявляет — FRDGTexture* InputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceResource->TextureRHI, TEXT("MediaViewerSampleSource")));
191 Объявляет — FRDGTexture* OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(IntermediateResource->TextureRHI, TEXT("MediaViewerSampleIntermediate")));
193 Объявляет — FRDGDrawTextureInfo DrawInfo;
194 Записывает в DrawInfo.Size значение FIntPoint(1, 1)
195 Записывает в DrawInfo.SourcePosition значение MipCoords
196 Записывает в DrawInfo.DestPosition значение FIntPoint(0, 0)
197 Записывает в DrawInfo.SourceMipIndex значение ClampedMipLevel
199 Объявляет — const FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
200 Вызывает AddDrawTexturePass(GraphBuilder, GlobalShaderMap, InputTexture, OutputTexture, DrawInfo)
202 Вызывает GraphBuilder.Execute()
205 Вызывает Readback->EnqueueCopy( InRHICmdList, IntermediateResource->TextureRHI, FIntVector(0, 0, 0), /* SourceSlice */ 0, FIntVector(1, 1, 1) )
213 Записывает в bReadbackInFlight значение true
216 Записывает в PendingCoordinates значение Mip0Coords
217 Записывает в PendingMipLevel значение ClampedMipLevel
218 Записывает в PendingTime значение InTime
```

<a id="sym-459996"></a>

## UE::MediaViewer::Private::FMediaViewerTextureSampleResource::CancelInFlight_RenderThread

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 221 · function

```
void UE::MediaViewer::Private::FMediaViewerTextureSampleResource::CancelInFlight_RenderThread()
```

AST · строки 221–238

```
223 Вызывает check(IsInRenderingThread())
227 Записывает в bReadbackInFlight значение false
228 Записывает в PendingCoordinates значение FIntPoint::ZeroValue
229 Записывает в PendingMipLevel значение 0
230 Вызывает PendingTime.Reset()
235 Объявляет — FScopeLock Lock(&SampleCS);
236 Вызывает CachedSample.Reset()
237 Записывает в bDirty значение true
```

<a id="sym-459997"></a>

## UE::MediaViewer::Private::FTextureSampleCache::FTextureSampleCache

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 260 · function

```
UE::MediaViewer::Private::FTextureSampleCache::FTextureSampleCache(TNotNull<UTexture * > InTexture,EPixelFormat InPixelFormat)
```

AST · строки 260–276

```
261 Инициализирует — : TextureWeak(InTexture) , RenderTarget(nullptr) , SampleResource(MakeShared<FMediaViewerTextureSampleResource>())
265 Вызывает check(IsInGameThread())
270 Вызывает ENQUEUE_RENDER_COMMAND(MediaViewerInitSampleResource)( [Resource = SampleResource](FRHICommandListImmediate&) { Resource->Init_RenderThread(); } )
```

<a id="sym-459998"></a>

## UE::MediaViewer::Private::FTextureSampleCache::FTextureSampleCache::__anon615643000102

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 272 · function

```
UE::MediaViewer::Private::FTextureSampleCache::FTextureSampleCache::__anon615643000102(FRHICommandListImmediate&)
```

Лямбда AST · строки 272–274

```
271 Захват лямбды — [Resource = SampleResource]
273 Вызывает Resource->Init_RenderThread()
```

<a id="sym-459999"></a>

## UE::MediaViewer::Private::FTextureSampleCache::~FTextureSampleCache

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 278 · function

```
UE::MediaViewer::Private::FTextureSampleCache::~FTextureSampleCache()
```

AST · строки 278–294

```
280 Вызывает check(IsInGameThread())
282 Если (SampleResource)
287   Вызывает ENQUEUE_RENDER_COMMAND(MediaViewerDeleteSampleResource)( [Resource = MoveTemp(SampleResource)](FRHICommandListImmediate&) mutable { Resource.Reset(); } )
```

<a id="sym-460000"></a>

## UE::MediaViewer::Private::FTextureSampleCache::~FTextureSampleCache::__anon615643000202

Plugins/Media/MediaViewer/Source/MediaViewer/Private/ImageViewers/TextureSampleCache.cpp, строка 289 · function

```
UE::MediaViewer::Private::FTextureSampleCache::~FTextureSampleCache::__anon615643000202(FRHICommandListImmediate&)
```

Лямбда AST · строки 289–291

```
288 Захват лямбды — [Resource = MoveTemp(SampleResource)]
290 Вызывает Resource.Reset()
```

