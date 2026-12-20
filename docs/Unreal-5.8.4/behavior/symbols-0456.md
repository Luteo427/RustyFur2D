# Записи 455001–456000

[По модулям](README.md) · [Предыдущий том](symbols-0455.md) · [Следующий том](symbols-0457.md)

<a id="sym-455001"></a>

## SMediaProfileDetailsPanel::OnCaptureButtonPressed

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.cpp, строка 236 · function

```
void SMediaProfileDetailsPanel::OnCaptureButtonPressed()
```

AST · строки 236–321

```
238 Объявляет — TStrongObjectPtr<UMediaProfile> PinnedMediaProfile = MediaProfile.Pin();
239 Если (!PinnedMediaProfile.IsValid())
241   Завершает вызов без значения
244 Объявляет — bool bIsCapturing = false;
245 Перебор — for (int32 OutputIndex : SelectedMediaOutputs)
247   Если (UMediaOutput* MediaOutput = PinnedMediaProfile->GetMediaOutput(OutputIndex))
249     Если (PinnedMediaProfile->GetPlaybackManager()->IsOutputCapturing(MediaOutput))
251       Записывает в bIsCapturing значение true
252       Выходит из ближайшего цикла или switch — break;
257 Если (bIsCapturing)
259   Перебор — for (int32 OutputIndex : SelectedMediaOutputs)
261     Если (UMediaOutput* MediaOutput = PinnedMediaProfile->GetMediaOutput(OutputIndex))
263       Вызывает PinnedMediaProfile->GetPlaybackManager()->CloseOutput(MediaOutput)
267 Иначе
269   Объявляет — UMediaProfileEditorCaptureSettings* MediaCaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings();
270   Если (!IsValid(MediaCaptureSettings))
272     Завершает вызов без значения
275   Перебор — for (int32 OutputIndex : SelectedMediaOutputs)
277     Если (UMediaOutput* MediaOutput = PinnedMediaProfile->GetMediaOutput(OutputIndex))
279       Объявляет — using namespace UE::MediaFrameworkWorldSettings::Helpers;
281       Если (FMediaFrameworkCaptureCurrentViewportOutputInfo* CurrentViewportCapture = FindFirstOutputInfoForMediaOutput<FMediaFrameworkCaptureCurrentViewportOutputInfo>(MediaCaptureSettings, MediaOutput))
284         Вызывает PinnedMediaProfile->GetPlaybackManager()->OpenActiveViewportOutput(MediaOutput, CurrentViewportCapture->CaptureOptions, MediaCaptureSettings->bAutoRestartCaptureOnChange)
285         Переходит к следующей итерации — continue;
288       Если (FMediaFrameworkCaptureCameraViewportCameraOutputInfo* ViewportCapture = FindFirstOutputInfoForMediaOutput<FMediaFrameworkCaptureCameraViewportCameraOutputInfo>(MediaCaptureSettings, MediaOutput))
292         Объявляет — TSharedPtr<FViewportClient> ViewportClient = PinnedMediaProfile->GetPlaybackManager()->GetOrCreateManagedViewport(MediaOutput, ViewportCapture->ViewMode);
293         Если (ViewportClient.IsValid())
295           Вызывает PinnedMediaProfile->GetPlaybackManager()->OpenManagedViewportOutput(MediaOutput, ViewportCapture->CaptureOptions, MediaCaptureSettings->bAutoRestartCaptureOnChange)
297         Переходит к следующей итерации — continue;
300       Если (FMediaFrameworkCaptureRenderTargetCameraOutputInfo* RenderTargetCapture = FindFirstOutputInfoForMediaOutput<FMediaFrameworkCaptureRenderTargetCameraOutputInfo>(MediaCaptureSettings, MediaOutput))
303         Вызывает PinnedMediaProfile->GetPlaybackManager()->OpenRenderTargetOutput(MediaOutput, RenderTargetCapture->RenderTarget, RenderTargetCapture->CaptureOptions, MediaCaptureSettings->bAutoRestartCaptureOnChange)
306       Если (FMediaFrameworkCaptureMediaTextureOutputInfo* MediaTextureCapture = FindFirstOutputInfoForMediaOutput<FMediaFrameworkCaptureMediaTextureOutputInfo>(MediaCaptureSettings, MediaOutput))
310         Объявляет — int32 MediaSourceIndex = INDEX_NONE;
311         Если (PinnedMediaProfile->GetPlaybackManager()->IsValidSourceMediaTexture(MediaTextureCapture->MediaTexture, MediaSourceIndex))
313           Вызывает PinnedMediaProfile->GetPlaybackManager()->OpenSourceFromIndex(MediaSourceIndex, OwningEditor.Pin().Get())
316         Вызывает PinnedMediaProfile->GetPlaybackManager()->OpenMediaTextureOutput(MediaOutput, MediaTextureCapture->MediaTexture, MediaTextureCapture->CaptureOptions, MediaTextureCapture->Transform, MediaCaptureSettings->bAutoRestartCaptureOnChange)
```

<a id="sym-455002"></a>

## SMediaProfileDetailsPanel::GetCaptureButtonImage

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.cpp, строка 323 · function

```
const FSlateBrush * SMediaProfileDetailsPanel::GetCaptureButtonImage() const
```

AST · строки 323–345

```
325 Объявляет — TStrongObjectPtr<UMediaProfile> PinnedMediaProfile = MediaProfile.Pin();
326 Если (!PinnedMediaProfile.IsValid())
328   Возвращает nullptr
331 Объявляет — bool bIsCapturing = false;
332 Перебор — for (int32 OutputIndex : SelectedMediaOutputs)
334   Если (UMediaOutput* MediaOutput = PinnedMediaProfile->GetMediaOutput(OutputIndex))
336     Если (PinnedMediaProfile->GetPlaybackManager()->IsOutputCapturing(MediaOutput))
338       Записывает в bIsCapturing значение true
339       Выходит из ближайшего цикла или switch — break;
344 Возвращает !bIsCapturing ? FMediaFrameworkUtilitiesEditorStyle::Get().GetBrush("MediaCapture.Capture") : FAppStyle::GetBrush("Icons.Toolbar.Stop")
```

<a id="sym-455003"></a>

## SMediaProfileDetailsPanel::GetCaptureButtonText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.cpp, строка 347 · function

```
FText SMediaProfileDetailsPanel::GetCaptureButtonText() const
```

AST · строки 347–369

```
349 Объявляет — TStrongObjectPtr<UMediaProfile> PinnedMediaProfile = MediaProfile.Pin();
350 Если (!PinnedMediaProfile.IsValid())
352   Возвращает FText::GetEmpty()
355 Объявляет — bool bIsCapturing = false;
356 Перебор — for (int32 OutputIndex : SelectedMediaOutputs)
358   Если (UMediaOutput* MediaOutput = PinnedMediaProfile->GetMediaOutput(OutputIndex))
360     Если (PinnedMediaProfile->GetPlaybackManager()->IsOutputCapturing(MediaOutput))
362       Записывает в bIsCapturing значение true
363       Выходит из ближайшего цикла или switch — break;
368 Возвращает !bIsCapturing ? LOCTEXT("MediaOutputStartCapture", "Start Capture") : LOCTEXT("MediaOutputStopCapture", "Stop Capture")
```

<a id="sym-455004"></a>

## SMediaProfileDetailsPanel::GetCaptureButtonVisibility

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.cpp, строка 371 · function

```
EVisibility SMediaProfileDetailsPanel::GetCaptureButtonVisibility() const
```

AST · строки 371–396

```
373 Объявляет — TSharedPtr<FMediaProfileEditor> PinnedEditor = OwningEditor.Pin();
374 Если (!PinnedEditor.IsValid())
376   Возвращает EVisibility::Collapsed
379 Объявляет — TStrongObjectPtr<UMediaProfile> PinnedMediaProfile = MediaProfile.Pin();
380 Если (!PinnedMediaProfile.IsValid())
382   Возвращает EVisibility::Collapsed
385 Объявляет — bool bHasMediaOutputs = false;
386 Перебор — for (int32 OutputIndex : SelectedMediaOutputs)
388   Если (OutputIndex > INDEX_NONE && OutputIndex < PinnedMediaProfile->NumMediaOutputs())
390     Записывает в bHasMediaOutputs значение true
391     Выходит из ближайшего цикла или switch — break;
395 Возвращает bHasMediaOutputs ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-455005"></a>

## SMediaProfileDetailsPanel::IsCaptureButtonEnabled

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.cpp, строка 398 · function

```
bool SMediaProfileDetailsPanel::IsCaptureButtonEnabled() const
```

AST · строки 398–431

```
400 Объявляет — TSharedPtr<FMediaProfileEditor> PinnedEditor = OwningEditor.Pin();
401 Если (!PinnedEditor.IsValid())
403   Возвращает false
406 Объявляет — TStrongObjectPtr<UMediaProfile> PinnedMediaProfile = MediaProfile.Pin();
407 Если (!PinnedMediaProfile.IsValid())
409   Возвращает false
412 Объявляет — bool bIsCapturing = false;
413 Объявляет — bool bIsInvalidCaptureConfig = false;
414 Перебор — for (int32 OutputIndex : SelectedMediaOutputs)
416   Если (UMediaOutput* MediaOutput = PinnedMediaProfile->GetMediaOutput(OutputIndex))
418     Если (PinnedMediaProfile->GetPlaybackManager()->IsOutputCapturing(MediaOutput))
420       Записывает в bIsCapturing значение true
423     Если (!PinnedEditor->CanMediaOutputCapture(MediaOutput))
425       Записывает в bIsInvalidCaptureConfig значение true
430 Возвращает bIsCapturing || !bIsInvalidCaptureConfig
```

<a id="sym-455006"></a>

## SMediaProfileDetailsPanel::DECLARE_DELEGATE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.h, строка 19 · prototype

```
SMediaProfileDetailsPanel::DECLARE_DELEGATE(FOnDetailsChanged)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDetailsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-455007"></a>

## SMediaProfileDetailsPanel::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.h, строка 23 · function

```
SMediaProfileDetailsPanel::SLATE_BEGIN_ARGS(SMediaProfileDetailsPanel)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-455008"></a>

## SMediaProfileDetailsPanel::SLATE_EVENT

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.h, строка 24 · prototype

```
SMediaProfileDetailsPanel::SLATE_EVENT(FOnDetailsChanged,OnDetailsChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-455009"></a>

## SMediaProfileDetailsPanel::SetSelectedMediaItems

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.h, строка 35 · prototype

```
void SMediaProfileDetailsPanel::SetSelectedMediaItems(const TArray<int32> & InSelectedMediaSourceIndices,const TArray<int32> & InSelectedMediaOutputIndices)
```

[Разбор связанной реализации](symbols-0455.md#sym-454999)

Комментарий исходника

```
Sets the media items in the media profile to display in the details panel
@param InSelectedMediaSourceIndices A list of indices of the media sources in the media profile to display
@param InSelectedMediaOutputIndices A list of indices of the media outputs in the media profile to display
```

<a id="sym-455010"></a>

## SMediaProfileDetailsPanel::RefreshDetailsView

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.h, строка 38 · prototype

```
void SMediaProfileDetailsPanel::RefreshDetailsView()
```

[Разбор связанной реализации](symbols-0455.md#sym-455000)

<a id="sym-455011"></a>

## SMediaProfileDetailsPanel::OnCaptureButtonPressed

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.h, строка 41 · prototype

```
void SMediaProfileDetailsPanel::OnCaptureButtonPressed()
```

[Разбор связанной реализации](symbols-0456.md#sym-455001)

Комментарий исходника

```
Raised when the Start/Stop Capture button is pressed
```

<a id="sym-455012"></a>

## SMediaProfileDetailsPanel::GetCaptureButtonImage

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.h, строка 44 · prototype

```
const FSlateBrush * SMediaProfileDetailsPanel::GetCaptureButtonImage() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455002)

Комментарий исходника

```
Gets the icon to display in the capture button, depending on if there is a live capture or not
```

<a id="sym-455013"></a>

## SMediaProfileDetailsPanel::GetCaptureButtonText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.h, строка 47 · prototype

```
FText SMediaProfileDetailsPanel::GetCaptureButtonText() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455003)

Комментарий исходника

```
Gets the text to display in the capture button, depending on if there is a live capture or not
```

<a id="sym-455014"></a>

## SMediaProfileDetailsPanel::GetCaptureButtonVisibility

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.h, строка 50 · prototype

```
EVisibility SMediaProfileDetailsPanel::GetCaptureButtonVisibility() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455004)

Комментарий исходника

```
Gets the visibility of the capture button, depending on the types of the objects being displayed in the details panel
```

<a id="sym-455015"></a>

## SMediaProfileDetailsPanel::IsCaptureButtonEnabled

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileDetailsPanel.h, строка 53 · prototype

```
bool SMediaProfileDetailsPanel::IsCaptureButtonEnabled() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455005)

Комментарий исходника

```
Gets whether the capture button is enabled, depending on whether the selected outputs are properly configured to capture
```

<a id="sym-455016"></a>

## SMediaProfileMediaSourceDisplay::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 27 · function

```
void SMediaProfileMediaSourceDisplay::Construct(const FArguments & InArgs,const TSharedPtr<SMediaProfileViewport> & InOwningViewport)
```

AST · строки 27–61

```
29 Объявляет — SMediaProfileMediaItemDisplayBase::FArguments BaseArgs;
30 Вызывает BaseArgs.MediaProfileEditor(InArgs._MediaProfileEditor)
31 Вызывает BaseArgs.PanelIndex(InArgs._PanelIndex)
32 Вызывает BaseArgs.MediaItemIndex(InArgs._MediaItemIndex)
33 Вызывает SMediaProfileMediaItemDisplayBase::Construct(BaseArgs, InOwningViewport)
35 Операция — Overlay->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) .Padding(16.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 16.0f, 0.0f) [ SNew(STextBlock) .Text(this, &SMediaProfileMediaSourceDisplay::GetTimeDurationText) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SMediaProfileMediaSourceDisplay::GetFramerateText) ] ]
```

<a id="sym-455017"></a>

## SMediaProfileMediaSourceDisplay::ConfigureMediaImage

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 63 · function

```
void SMediaProfileMediaSourceDisplay::ConfigureMediaImage()
```

AST · строки 63–140

```
67 Вызывает TeardownTileVisibilityProvider()
71 Вызывает MediaImage.Reset()
73 Объявляет — UMediaSource* MediaSource = GetMediaItem();
74 Если (!MediaSource)
76   Вызывает MediaImageContainer->SetContent( SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock) .Text(LOCTEXT("MediaSourceNotConfiguredLabel", "Media Source not configured")) ])
85   Завершает вызов без значения
88 Объявляет — UMediaProfile* MediaProfile = GetMediaProfile();
89 Если (!MediaProfile)
91   Вызывает MediaImageContainer->SetContent(SNullWidget::NullWidget)
92   Завершает вызов без значения
95 Объявляет — UMediaProfilePlaybackManager* PlaybackManager = MediaProfile->GetPlaybackManager();
96 Объявляет — UMediaTexture* MediaTexture = PlaybackManager->GetSourceMediaTextureFromIndex(MediaItemIndex);
99 Если (MediaTexture)
101   Вызывает SetupTileVisibilityProvider(MediaTexture)
105 Если (!PlaybackManager->IsSourceOpenFromIndex(MediaItemIndex))
108   Вызывает PlaybackManager->OpenSourceFromIndex(MediaItemIndex, MediaProfileEditor.Pin().Get())
111 Если (!MediaTexture)
113   Вызывает MediaImageContainer->SetContent( SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock) .Text(LOCTEXT("CouldNotPlayMediaSourceLabel", "Could not play Media Source")) ])
122   Завершает вызов без значения
125 Объявляет — const FVector2D TextureSize = FVector2D(MediaTexture->GetSurfaceWidth(), MediaTexture->GetSurfaceHeight());
126 Вызывает MediaImageContainer->SetContent( SNew(SBox) .MinAspectRatio(this, &SMediaProfileMediaSourceDisplay::GetSourceAspectRatio) .MaxAspectRatio(this, &SMediaProfileMediaSourceDisplay::GetSourceAspectRatio) [ SAssignNew(MediaImage, SMaskedMediaImage, MediaTexture) .IsAlphaPremultiplied(false) .ChannelMask(this, &SMediaProfileMediaSourceDisplay::GetChannelMask) .InvertAlphaChannel(this, &SMediaProfileMediaSourceDisplay::GetInvertAlphaChannelMask) .DrawCheckerboard(this, &SMediaProfileMediaSourceDisplay::GetDrawAlphaBlendedCheckerboard) .ImageSize(TextureSize) .Rotation(this, &SMediaProfileMediaSourceDisplay::GetRotationValue, false) .Scale(this, &SMediaProfileMediaSourceDisplay::GetScale) ])
```

<a id="sym-455018"></a>

## SMediaProfileMediaSourceDisplay::GetMediaItem

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 142 · function

```
UMediaSource * SMediaProfileMediaSourceDisplay::GetMediaItem() const
```

AST · строки 142–151

```
144 Объявляет — UMediaProfile* MediaProfile = GetMediaProfile();
145 Если (!MediaProfile)
147   Возвращает nullptr
150 Возвращает MediaProfile->GetMediaSource(MediaItemIndex)
```

<a id="sym-455019"></a>

## SMediaProfileMediaSourceDisplay::GetMediaItemLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 153 · function

```
FText SMediaProfileMediaSourceDisplay::GetMediaItemLabel() const
```

AST · строки 153–162

```
155 Объявляет — UMediaProfile* MediaProfile = GetMediaProfile();
156 Если (!MediaProfile)
158   Возвращает FText::GetEmpty()
161 Возвращает FText::FromString(MediaProfile->GetLabelForMediaSource(MediaItemIndex))
```

<a id="sym-455020"></a>

## SMediaProfileMediaSourceDisplay::GetBaseMediaTypeLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 164 · function

```
FText SMediaProfileMediaSourceDisplay::GetBaseMediaTypeLabel() const
```

Возвращает результат LOCTEXT с аргументами "MediaSourceBaseTypeLabel", "Media Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает LOCTEXT("MediaSourceBaseTypeLabel", "Media Source")
```

<a id="sym-455021"></a>

## SMediaProfileMediaSourceDisplay::CanTransformMediaItem

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 169 · function

```
bool SMediaProfileMediaSourceDisplay::CanTransformMediaItem() const
```

AST · строки 169–172

```
171 Возвращает GetMediaItem() != nullptr
```

<a id="sym-455022"></a>

## SMediaProfileMediaSourceDisplay::GetMediaTexture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 174 · function

```
UMediaTexture * SMediaProfileMediaSourceDisplay::GetMediaTexture() const
```

AST · строки 174–183

```
176 Объявляет — UMediaProfile* MediaProfile = GetMediaProfile();
177 Если (!MediaProfile)
179   Возвращает nullptr
182 Возвращает MediaProfile->GetPlaybackManager()->GetSourceMediaTextureFromIndex(MediaItemIndex)
```

<a id="sym-455023"></a>

## SMediaProfileMediaSourceDisplay::GetSourceImageSize

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 185 · function

```
FVector2D SMediaProfileMediaSourceDisplay::GetSourceImageSize() const
```

AST · строки 185–193

```
187 Если (UMediaTexture* MediaTexture = GetMediaTexture())
189   Возвращает FVector2D(MediaTexture->GetSurfaceWidth(), MediaTexture->GetSurfaceHeight())
192 Возвращает FVector2D::ZeroVector
```

<a id="sym-455024"></a>

## SMediaProfileMediaSourceDisplay::GetSourceAspectRatio

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 195 · function

```
FOptionalSize SMediaProfileMediaSourceDisplay::GetSourceAspectRatio() const
```

AST · строки 195–204

```
197 Объявляет — const float Rotation = GetRotationValue();
198 Объявляет — const FVector2D ImageSize = GetSourceImageSize();
199 Объявляет — const FVector2D RotatedImageSize = FVector2D( ImageSize.X * FMath::Abs(FMath::Cos(Rotation)) + ImageSize.Y * FMath::Abs(FMath::Sin(Rotation)), ImageSize.X * FMath::Abs(FMath::Sin(Rotation)) + ImageSize.Y * FMath::Abs(FMath::Cos(Rotation)));
203 Возвращает (RotatedImageSize.X > 0 && RotatedImageSize.Y > 0) ? FOptionalSize(RotatedImageSize.X / RotatedImageSize.Y) : FOptionalSize()
```

<a id="sym-455025"></a>

## SMediaProfileMediaSourceDisplay::GetTimeDurationText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 206 · function

```
FText SMediaProfileMediaSourceDisplay::GetTimeDurationText() const
```

AST · строки 206–226

```
208 Объявляет — UMediaTexture* MediaTexture = GetMediaTexture();
209 Если (!MediaTexture)
211   Возвращает FText::GetEmpty()
214 Объявляет — UMediaPlayer* MediaPlayer = MediaTexture->GetMediaPlayer();
215 Если (!MediaPlayer)
217   Возвращает FText::GetEmpty()
220 Объявляет — FTimespan Time = MediaPlayer->GetTime();
221 Объявляет — FTimespan Duration = MediaPlayer->GetDuration();
223 Возвращает FText::Format(LOCTEXT("MediaSourceTimeDurationFormat", "{0} / {1}"), FText::FromString(Time.ToString(TEXT("%h:%m:%s.%f"))), Duration == Duration.MaxValue() ? LOCTEXT("InfinitySymbol", "\u221E") : FText::FromString(Duration.ToString(TEXT("%h:%m:%s.%f"))))
```

<a id="sym-455026"></a>

## SMediaProfileMediaSourceDisplay::GetFramerateText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 228 · function

```
FText SMediaProfileMediaSourceDisplay::GetFramerateText() const
```

AST · строки 228–243

```
230 Объявляет — UMediaTexture* MediaTexture = GetMediaTexture();
231 Если (!MediaTexture)
233   Возвращает FText::GetEmpty()
236 Объявляет — UMediaPlayer* MediaPlayer = MediaTexture->GetMediaPlayer();
237 Если (!MediaPlayer)
239   Возвращает FText::GetEmpty()
242 Возвращает FText::Format(LOCTEXT("MediaSourceFramerateFormat", "{0} fps"), MediaPlayer->GetVideoTrackFrameRate(INDEX_NONE, INDEX_NONE))
```

<a id="sym-455027"></a>

## SMediaProfileMediaSourceDisplay::~SMediaProfileMediaSourceDisplay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 245 · function

```
SMediaProfileMediaSourceDisplay::~SMediaProfileMediaSourceDisplay()
```

Передаёт управление TeardownTileVisibilityProvider без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает TeardownTileVisibilityProvider()
```

<a id="sym-455028"></a>

## SMediaProfileMediaSourceDisplay::Tick

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 250 · function

```
void SMediaProfileMediaSourceDisplay::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 250–272

```
252 Вызывает SMediaProfileMediaItemDisplayBase::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
254 Если (TileVisibilityProvider.IsValid())
259   Объявляет — FVector2D AbsSize = FVector2D(AllottedGeometry.GetAbsoluteSize());
260   Если (MediaImage.IsValid())
262     Объявляет — const FVector2D ChildSize = FVector2D(MediaImage->GetTickSpaceGeometry().GetAbsoluteSize());
263     Если (ChildSize.X > 0.0 && ChildSize.Y > 0.0)
265       Записывает в AbsSize значение ChildSize
268   Вызывает TileVisibilityProvider->SetDisplaySizePx(FIntPoint( FMath::CeilToInt32(AbsSize.X), FMath::CeilToInt32(AbsSize.Y)))
```

<a id="sym-455029"></a>

## SMediaProfileMediaSourceDisplay::SetupTileVisibilityProvider

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 274 · function

```
void SMediaProfileMediaSourceDisplay::SetupTileVisibilityProvider(UMediaTexture * InMediaTexture)
```

AST · строки 274–294

```
276 Если (!InMediaTexture)
278   Завершает вызов без значения
281 Если (!TileVisibilityProvider.IsValid())
283   Записывает в TileVisibilityProvider значение MakeShared<UE::MediaPlayerEditor::FViewportTileVisibilityProvider, ESPMode::ThreadSafe>()
286 Если (!TextureTrackerObject.IsValid())
288   Записывает в TextureTrackerObject значение MakeShared<FMediaTextureTrackerObject, ESPMode::ThreadSafe>()
290 Записывает в TextureTrackerObject->TileVisibilityProvider значение TileVisibilityProvider
292 Записывает в RegisteredMediaTexture значение InMediaTexture
293 Вызывает FMediaTextureTracker::Get().RegisterTexture(TextureTrackerObject, InMediaTexture)
```

<a id="sym-455030"></a>

## SMediaProfileMediaSourceDisplay::TeardownTileVisibilityProvider

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 296 · function

```
void SMediaProfileMediaSourceDisplay::TeardownTileVisibilityProvider()
```

AST · строки 296–309

```
298 Если (TextureTrackerObject.IsValid())
300   Если (UMediaTexture* Texture = RegisteredMediaTexture.Get())
302     Вызывает FMediaTextureTracker::Get().UnregisterTexture(TextureTrackerObject, Texture)
304   Вызывает TextureTrackerObject->TileVisibilityProvider.Reset()
305   Вызывает TextureTrackerObject.Reset()
307 Вызывает RegisteredMediaTexture.Reset()
308 Вызывает TileVisibilityProvider.Reset()
```

<a id="sym-455031"></a>

## SMediaCaptureImageBase::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 315 · function

```
SMediaCaptureImageBase::SLATE_BEGIN_ARGS(SMediaCaptureImageBase)
```

AST · строки 315–315

```
315 Пустое тело функции.
```

<a id="sym-455032"></a>

## SMediaCaptureImageBase::SLATE_ATTRIBUTE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 316 · function

```
SMediaCaptureImageBase::SLATE_ATTRIBUTE(TOptional<EMediaCaptureState>,MediaCaptureState)
```

Границы Ctags · строки 316–364

```
322 Записывает в MediaCaptureState значение InArgs._MediaCaptureState
324 Операция — ChildSlot [ SNew(SBox) .MinAspectRatio(InArgs._AspectRatio) .MaxAspectRatio(InArgs._AspectRatio) [ SNew(SOverlay) +SOverlay::Slot() [ GetContentWidget() ] +SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .Padding(16) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 8.0f, 0.0f) [ SNew(SImage).Image(this, &SMediaCaptureImageBase::GetLiveCaptureIcon) .ColorAndOpacity(this, &SMediaCaptureImageBase::GetLiveCaptureIconColor) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock).Text(this, &SMediaCaptureImageBase::GetLiveCaptureText) ] ] ] ]
```

<a id="sym-455033"></a>

## SMediaCaptureImageBase::SetChannelMask

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 367 · function

```
void SMediaCaptureImageBase::SetChannelMask(EColorChannelMask InChannelMask)
```

AST · строки 367–367

```
367 Пустое тело функции.
```

<a id="sym-455034"></a>

## SMediaCaptureImageBase::SetAlphaInverted

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 370 · function

```
void SMediaCaptureImageBase::SetAlphaInverted(bool bInAlphaInverted)
```

AST · строки 370–370

```
370 Пустое тело функции.
```

<a id="sym-455035"></a>

## SMediaCaptureImageBase::SetDrawAlphaBlendedCheckerboard

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 373 · function

```
void SMediaCaptureImageBase::SetDrawAlphaBlendedCheckerboard(bool bInDrawAlphaBlendedCheckerboard)
```

AST · строки 373–373

```
373 Пустое тело функции.
```

<a id="sym-455036"></a>

## SMediaCaptureImageBase::GetContentWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 376 · function

```
TSharedRef<SWidget> SMediaCaptureImageBase::GetContentWidget()
```

AST · строки 376–376

```
376 Возвращает SNullWidget::NullWidget
```

<a id="sym-455037"></a>

## SMediaCaptureImageBase::GetLiveCaptureIcon

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 378 · function

```
const FSlateBrush * SMediaCaptureImageBase::GetLiveCaptureIcon() const
```

AST · строки 378–397

```
380 Объявляет — TOptional<EMediaCaptureState> State = MediaCaptureState.Get();
381 Выбор ветви — switch (State.Get(EMediaCaptureState::Stopped))
383   Ветка EMediaCaptureState::Capturing
384     Возвращает FMediaFrameworkUtilitiesEditorStyle::Get().GetBrush("MediaCapture.Capture")
386   Ветка EMediaCaptureState::Error
387     Возвращает FAppStyle::Get().GetBrush("Icons.XCircle")
389   Ветка EMediaCaptureState::Preparing
390   Ветка EMediaCaptureState::StopRequested
391     Возвращает FAppStyle::Get().GetBrush("Icons.AlertCircle")
393   Ветка EMediaCaptureState::Stopped
394   Ветка default
395     Возвращает FAppStyle::GetBrush("Icons.Toolbar.Stop")
```

<a id="sym-455038"></a>

## SMediaCaptureImageBase::GetLiveCaptureIconColor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 399 · function

```
FSlateColor SMediaCaptureImageBase::GetLiveCaptureIconColor() const
```

AST · строки 399–416

```
401 Объявляет — TOptional<EMediaCaptureState> State = MediaCaptureState.Get();
402 Выбор ветви — switch (State.Get(EMediaCaptureState::Stopped))
404   Ветка EMediaCaptureState::Capturing
405   Ветка EMediaCaptureState::Preparing
406   Ветка EMediaCaptureState::Stopped
407   Ветка default
408     Возвращает FSlateColor::UseForeground()
410   Ветка EMediaCaptureState::Error
411     Возвращает FStyleColors::Error
413   Ветка EMediaCaptureState::StopRequested
414     Возвращает FStyleColors::Warning
```

<a id="sym-455039"></a>

## SMediaCaptureImageBase::GetLiveCaptureText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 418 · function

```
FText SMediaCaptureImageBase::GetLiveCaptureText() const
```

AST · строки 418–439

```
420 Объявляет — TOptional<EMediaCaptureState> State = MediaCaptureState.Get();
421 Выбор ветви — switch (State.Get(EMediaCaptureState::Stopped))
423   Ветка EMediaCaptureState::Capturing
424     Возвращает LOCTEXT("CapturingLabel", "Capturing")
426   Ветка EMediaCaptureState::Error
427     Возвращает LOCTEXT("ErrorCapturingLabel", "Error occured while capturing")
429   Ветка EMediaCaptureState::StopRequested
430     Возвращает LOCTEXT("StoppingCaptureLabel", "Stopping capture...")
432   Ветка EMediaCaptureState::Preparing
433     Возвращает LOCTEXT("PreparingCaptureLabel", "Preparing capture...")
435   Ветка EMediaCaptureState::Stopped
436   Ветка default
437     Возвращает LOCTEXT("NotCapturingLabel", "Not Capturing")
```

<a id="sym-455040"></a>

## SActiveEditorViewportRenderer::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 450 · function

```
SActiveEditorViewportRenderer::SLATE_BEGIN_ARGS(SActiveEditorViewportRenderer)
```

AST · строки 450–450

```
450 Пустое тело функции.
```

<a id="sym-455041"></a>

## SActiveEditorViewportRenderer::SLATE_ATTRIBUTE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 451 · function

```
SActiveEditorViewportRenderer::SLATE_ATTRIBUTE(TWeakPtr<FSceneViewport>,ActiveEditorViewport)
```

Границы Ctags · строки 451–469

```
456 Записывает в ActiveEditorViewport значение InArgs._ActiveEditorViewport
458 Операция — ChildSlot [ SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock) .Text(LOCTEXT("NoActiveEditorViewportLabel", "No active editor viewports found")) ] ]
```

<a id="sym-455042"></a>

## SActiveEditorViewportRenderer::OnPaint

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 471 · function

```
int32 SActiveEditorViewportRenderer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 471–488

```
473 Объявляет — TSharedPtr<FSceneViewport> Viewport = ActiveEditorViewport.IsSet() ? ActiveEditorViewport.Get().Pin() : nullptr;
474 Если (!Viewport.IsValid() || Viewport->GetViewportRenderTargetTexture() == nullptr)
477   Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled)
480 Объявляет — ESlateDrawEffect DrawEffects = ESlateDrawEffect::None;
481 Обновляет DrawEffects операцией |= с ESlateDrawEffect::IgnoreTextureAlpha
482 Обновляет DrawEffects операцией |= с ESlateDrawEffect::NoGamma
483 Обновляет DrawEffects операцией |= с ESlateDrawEffect::NoBlending
485 Вызывает FSlateDrawElement::MakeViewport(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), Viewport, DrawEffects)
487 Возвращает LayerId + 1
```

<a id="sym-455043"></a>

## SMediaCaptureEditorViewportImage::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 502 · function

```
SMediaCaptureEditorViewportImage::SLATE_BEGIN_ARGS(SMediaCaptureEditorViewportImage)
```

AST · строки 502–502

```
502 Пустое тело функции.
```

<a id="sym-455044"></a>

## SMediaCaptureEditorViewportImage::SLATE_ATTRIBUTE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 503 · function

```
SMediaCaptureEditorViewportImage::SLATE_ATTRIBUTE(TOptional<EMediaCaptureState>,MediaCaptureState)
```

Границы Ctags · строки 503–518

```
509 Записывает в MediaProfile значение InMediaProfile
510 Записывает в MediaOutputIndex значение MediaProfile->FindMediaOutputIndex(OutputInfo.MediaOutput)
511 Записывает в AspectRatio значение InArgs._AspectRatio
513 Объявляет — SMediaCaptureImageBase::FArguments BaseArgs;
514 Вызывает BaseArgs.MediaCaptureState(InArgs._MediaCaptureState)
515 Вызывает BaseArgs.AspectRatio(this, &SMediaCaptureEditorViewportImage::GetAspectRatio)
517 Вызывает SMediaCaptureImageBase::Construct(BaseArgs)
```

<a id="sym-455045"></a>

## SMediaCaptureEditorViewportImage::SetChannelMask

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 520 · function

```
void SMediaCaptureEditorViewportImage::SetChannelMask(EColorChannelMask InChannelMask)
```

AST · строки 520–531

```
522 Объявляет — TWeakPtr<FSceneViewport> Viewport = GetActiveEditorViewport();
523 Если (TSharedPtr<FSceneViewport> PinnedViewport = Viewport.Pin())
525   Если (FEditorViewportClient* EditorViewportClient = static_cast<FEditorViewportClient*>(PinnedViewport->GetClient()))
527     Записывает в EditorViewportClient->ChannelMaskParams.ColorChannelMask значение InChannelMask
528     Вызывает EditorViewportClient->Invalidate()
```

<a id="sym-455046"></a>

## SMediaCaptureEditorViewportImage::SetAlphaInverted

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 533 · function

```
void SMediaCaptureEditorViewportImage::SetAlphaInverted(bool bInAlphaInverted)
```

AST · строки 533–550

```
535 Объявляет — TWeakPtr<FSceneViewport> Viewport = GetActiveEditorViewport();
536 Если (TSharedPtr<FSceneViewport> PinnedViewport = Viewport.Pin())
538   Если (FEditorViewportClient* EditorViewportClient = static_cast<FEditorViewportClient*>(PinnedViewport->GetClient()))
540     Записывает в EditorViewportClient->ChannelMaskParams.bInvertAlphaChannelMask значение bInAlphaInverted
542     Если (!bInAlphaInverted)
544       Записывает в EditorViewportClient->ChannelMaskParams.bDrawAlphaBlendedCheckerboard значение false
547     Вызывает EditorViewportClient->Invalidate()
```

<a id="sym-455047"></a>

## SMediaCaptureEditorViewportImage::SetDrawAlphaBlendedCheckerboard

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 552 · function

```
void SMediaCaptureEditorViewportImage::SetDrawAlphaBlendedCheckerboard(bool bInDrawAlphaBlendedCheckerboard)
```

AST · строки 552–563

```
554 Объявляет — TWeakPtr<FSceneViewport> Viewport = GetActiveEditorViewport();
555 Если (TSharedPtr<FSceneViewport> PinnedViewport = Viewport.Pin())
557   Если (FEditorViewportClient* EditorViewportClient = static_cast<FEditorViewportClient*>(PinnedViewport->GetClient()))
559     Записывает в EditorViewportClient->ChannelMaskParams.bDrawAlphaBlendedCheckerboard значение bInDrawAlphaBlendedCheckerboard
560     Вызывает EditorViewportClient->Invalidate()
```

<a id="sym-455048"></a>

## SMediaCaptureEditorViewportImage::SetMediaItemConfigSettings

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 565 · function

```
void SMediaCaptureEditorViewportImage::SetMediaItemConfigSettings(FMediaProfileEditorPerMediaItemSettings * InMediaItemSettings)
```

AST · строки 565–577

```
567 Объявляет — TWeakPtr<FSceneViewport> Viewport = GetActiveEditorViewport();
568 Если (TSharedPtr<FSceneViewport> PinnedViewport = Viewport.Pin())
570   Если (FEditorViewportClient* EditorViewportClient = static_cast<FEditorViewportClient*>(PinnedViewport->GetClient()))
572     Записывает в InMediaItemSettings->ColorChannelMask значение (int32)EditorViewportClient->ChannelMaskParams.ColorChannelMask
573     Записывает в InMediaItemSettings->bInvertAlphaChannelMask значение EditorViewportClient->ChannelMaskParams.bInvertAlphaChannelMask
574     Записывает в InMediaItemSettings->bDrawAlphaBlendedCheckerboard значение EditorViewportClient->ChannelMaskParams.bDrawAlphaBlendedCheckerboard
```

<a id="sym-455049"></a>

## SMediaCaptureEditorViewportImage::GetContentWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 580 · function

```
TSharedRef<SWidget> SMediaCaptureEditorViewportImage::GetContentWidget()
```

AST · строки 580–584

```
582 Возвращает SNew(SActiveEditorViewportRenderer) .ActiveEditorViewport(this, &SMediaCaptureEditorViewportImage::GetActiveEditorViewport)
```

<a id="sym-455050"></a>

## SMediaCaptureEditorViewportImage::GetActiveEditorViewport

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 587 · function

```
TWeakPtr<FSceneViewport> SMediaCaptureEditorViewportImage::GetActiveEditorViewport() const
```

AST · строки 587–595

```
589 Если (TStrongObjectPtr<UMediaProfile> PinnedMediaProfile = MediaProfile.Pin())
591   Возвращает PinnedMediaProfile->GetPlaybackManager()->GetActiveViewportFromIndex(MediaOutputIndex)
594 Возвращает nullptr
```

<a id="sym-455051"></a>

## SMediaCaptureEditorViewportImage::GetAspectRatio

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 597 · function

```
FOptionalSize SMediaCaptureEditorViewportImage::GetAspectRatio() const
```

AST · строки 597–616

```
601 Объявляет — const EMediaCaptureState State = MediaCaptureState.IsSet() ? MediaCaptureState.Get().Get(EMediaCaptureState::Stopped) : EMediaCaptureState::Stopped;
602 Если (State == EMediaCaptureState::Capturing)
604   Возвращает AspectRatio.Get(FOptionalSize())
607 Если (TStrongObjectPtr<UMediaProfile> PinnedMediaProfile = MediaProfile.Pin())
609   Если (TSharedPtr<FSceneViewport> Viewport = PinnedMediaProfile->GetPlaybackManager()->GetActiveViewportFromIndex(MediaOutputIndex))
611     Возвращает Viewport->GetDesiredAspectRatio()
615 Возвращает FOptionalSize()
```

<a id="sym-455052"></a>

## SMediaCaptureViewportImage::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 633 · function

```
SMediaCaptureViewportImage::SLATE_BEGIN_ARGS(SMediaCaptureViewportImage)
```

AST · строки 633–633

```
633 Пустое тело функции.
```

<a id="sym-455053"></a>

## SMediaCaptureViewportImage::SLATE_ATTRIBUTE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 634 · function

```
SMediaCaptureViewportImage::SLATE_ATTRIBUTE(TOptional<EMediaCaptureState>,MediaCaptureState)
```

Границы Ctags · строки 634–647

```
640 Если (TStrongObjectPtr<UMediaProfile> PinnedMediaProfile = MediaProfile.Pin())
642   Вызывает PinnedMediaProfile->GetPlaybackManager()->ReleaseManagedViewportFromIndex(MediaOutputIndex, this)
645 Вызывает FEditorDelegates::PrePIEEnded.RemoveAll(this)
646 Вызывает FEditorDelegates::PostPIEStarted.RemoveAll(this)
```

<a id="sym-455054"></a>

## SMediaCaptureViewportImage::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 649 · function

```
void SMediaCaptureViewportImage::Construct(const FArguments & InArgs,UMediaProfile * InMediaProfile,const FMediaFrameworkCaptureCameraViewportCameraOutputInfo & OutputInfo)
```

AST · строки 649–671

```
651 Записывает в MediaProfile значение InMediaProfile
652 Записывает в MediaOutputIndex значение MediaProfile->FindMediaOutputIndex(OutputInfo.MediaOutput)
654 Объявляет — IMediaProfileModule& MediaProfileModule = FModuleManager::GetModuleChecked<IMediaProfileModule>("MediaProfile");
655 Объявляет — TSharedPtr<FViewportClient> ManagedViewport = InMediaProfile->GetPlaybackManager()->GetOrCreateManagedViewportFromIndex(MediaOutputIndex, OutputInfo.ViewMode, this);
656 Если (ManagedViewport.IsValid() && MediaProfileModule.CanCaptureWithLevelEditorViewportClients())
658   Записывает в ViewportClient значение StaticCastSharedPtr<FLevelEditorViewportClient>(ManagedViewport)
661 Вызывает FEditorDelegates::PostPIEStarted.AddSP(this, &SMediaCaptureViewportImage::OnPostPIEStarted)
662 Вызывает FEditorDelegates::PrePIEEnded.AddSP(this, &SMediaCaptureViewportImage::OnPrePIEEnded)
664 Объявляет — SMediaCaptureImageBase::FArguments BaseArgs;
665 Вызывает BaseArgs.MediaCaptureState(InArgs._MediaCaptureState)
666 Вызывает BaseArgs.AspectRatio(InArgs._AspectRatio)
668 Вызывает SMediaCaptureImageBase::Construct(BaseArgs)
670 Вызывает Refresh(OutputInfo.Cameras)
```

<a id="sym-455055"></a>

## SMediaCaptureViewportImage::Tick

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 673 · function

```
void SMediaCaptureViewportImage::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 673–684

```
675 Если (PendingViewportSizeChange.IsSet())
677   Если (FSceneViewport* SceneViewport = GetSceneViewport())
679     Объявляет — const FIntPoint Size = PendingViewportSizeChange.GetValue();
680     Вызывает SceneViewport->SetFixedViewportSize(Size.X, Size.Y)
681     Вызывает PendingViewportSizeChange.Reset()
```

<a id="sym-455056"></a>

## SMediaCaptureViewportImage::SetChannelMask

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 686 · function

```
void SMediaCaptureViewportImage::SetChannelMask(EColorChannelMask InChannelMask)
```

AST · строки 686–695

```
688 Если (!ViewportClient.IsValid())
690   Завершает вызов без значения
693 Записывает в ViewportClient->ChannelMaskParams.ColorChannelMask значение InChannelMask
694 Вызывает ViewportClient->Invalidate()
```

<a id="sym-455057"></a>

## SMediaCaptureViewportImage::SetAlphaInverted

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 697 · function

```
void SMediaCaptureViewportImage::SetAlphaInverted(bool bInAlphaInverted)
```

AST · строки 697–712

```
699 Если (!ViewportClient.IsValid())
701   Завершает вызов без значения
704 Записывает в ViewportClient->ChannelMaskParams.bInvertAlphaChannelMask значение bInAlphaInverted
706 Если (!bInAlphaInverted)
708   Записывает в ViewportClient->ChannelMaskParams.bDrawAlphaBlendedCheckerboard значение false
711 Вызывает ViewportClient->Invalidate()
```

<a id="sym-455058"></a>

## SMediaCaptureViewportImage::SetDrawAlphaBlendedCheckerboard

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 714 · function

```
void SMediaCaptureViewportImage::SetDrawAlphaBlendedCheckerboard(bool bInDrawAlphaBlendedCheckerboard)
```

AST · строки 714–723

```
716 Если (!ViewportClient.IsValid())
718   Завершает вызов без значения
721 Записывает в ViewportClient->ChannelMaskParams.bDrawAlphaBlendedCheckerboard значение bInDrawAlphaBlendedCheckerboard
722 Вызывает ViewportClient->Invalidate()
```

<a id="sym-455059"></a>

## SMediaCaptureViewportImage::Refresh

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 726 · function

```
void SMediaCaptureViewportImage::Refresh(const TArray<TSoftObjectPtr<AActor>> & InLockedActors)
```

AST · строки 726–747

```
728 Вызывает LockedActors.Empty()
729 Вызывает LockedActors.Reserve(InLockedActors.Num())
730 Перебор — for (const TSoftObjectPtr<AActor>& ActorRef : InLockedActors)
732   Объявляет — AActor* Actor = ActorRef.Get();
733   Если (Actor)
735     Вызывает LockedActors.Add(Actor)
739 Если (LockedActors.Num())
741   Вызывает SetLockedActor(0)
743 Иначе
745   Вызывает SetLockedActor(INDEX_NONE)
```

<a id="sym-455060"></a>

## SMediaCaptureViewportImage::SetLockedActor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 750 · function

```
void SMediaCaptureViewportImage::SetLockedActor(int32 InLockedActorIndex)
```

AST · строки 750–784

```
752 Записывает в CurrentLockedActor значение InLockedActorIndex
754 Если (!ViewportClient.IsValid())
756   Завершает вызов без значения
759 Объявляет — AActor* ActorToLockTo = nullptr;
760 Если (LockedActors.IsValidIndex(CurrentLockedActor))
762   Если (!LockedActors[CurrentLockedActor].IsValid())
765     Записывает в CurrentLockedActor значение INDEX_NONE
766     Завершает вызов без значения
769   Объявляет — AActor* Actor = LockedActors[CurrentLockedActor].Get();
770   Записывает в ActorToLockTo значение Actor
773   Если (GEditor->PlayWorld)
775     Объявляет — const bool bIsAlreadyPIEActor = Actor->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor);
776     Если (!bIsAlreadyPIEActor)
778       Записывает в ActorToLockTo значение EditorUtilities::GetSimWorldCounterpartActor(Actor)
783 Вызывает ViewportClient->SetActorLock(ActorToLockTo)
```

<a id="sym-455061"></a>

## SMediaCaptureViewportImage::QueueViewportSizeChange

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 787 · function

```
void SMediaCaptureViewportImage::QueueViewportSizeChange(FIntPoint InDesiredViewportSize)
```

Выполняет присваивание PendingViewportSizeChange из InDesiredViewportSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 787–790

```
789 Записывает в PendingViewportSizeChange значение InDesiredViewportSize
```

<a id="sym-455062"></a>

## SMediaCaptureViewportImage::GetViewportClient

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 793 · function

```
TSharedPtr<FLevelEditorViewportClient> SMediaCaptureViewportImage::GetViewportClient() const
```

AST · строки 793–793

```
793 Возвращает ViewportClient
```

<a id="sym-455063"></a>

## SMediaCaptureViewportImage::GetContentWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 796 · function

```
TSharedRef<SWidget> SMediaCaptureViewportImage::GetContentWidget()
```

AST · строки 796–814

```
798 Если (FSceneViewport* SceneViewport = GetSceneViewport())
800   Если (TSharedPtr<SViewport> ViewportWidget = SceneViewport->GetViewportWidget().Pin())
802     Возвращает ViewportWidget.ToSharedRef()
806 Возвращает SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock) .Text(LOCTEXT("ViewportNotConfiguredLabel", "Viewport output not configured for Media Output Capture")) ]
```

<a id="sym-455064"></a>

## SMediaCaptureViewportImage::GetSceneViewport

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 817 · function

```
FSceneViewport * SMediaCaptureViewportImage::GetSceneViewport()
```

AST · строки 817–830

```
819 Если (!ViewportClient.IsValid())
821   Возвращает nullptr
824 Если (FViewport* Viewport = ViewportClient->Viewport)
826   Возвращает Viewport->AsSceneViewport()
829 Возвращает nullptr
```

<a id="sym-455065"></a>

## SMediaCaptureViewportImage::OnPostPIEStarted

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 833 · function

```
void SMediaCaptureViewportImage::OnPostPIEStarted(bool bIsSimulating)
```

Передаёт управление SetLockedActor с аргументами CurrentLockedActor. Сам вызов записан как отдельная инструкция.

AST · строки 833–836

```
835 Вызывает SetLockedActor(CurrentLockedActor)
```

<a id="sym-455066"></a>

## SMediaCaptureViewportImage::OnPrePIEEnded

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 839 · function

```
void SMediaCaptureViewportImage::OnPrePIEEnded(bool bIsSimulating)
```

Передаёт управление SetLockedActor с аргументами CurrentLockedActor. Сам вызов записан как отдельная инструкция.

AST · строки 839–842

```
841 Вызывает SetLockedActor(CurrentLockedActor)
```

<a id="sym-455067"></a>

## SMediaCaptureRenderTargetImage::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 872 · function

```
SMediaCaptureRenderTargetImage::SLATE_BEGIN_ARGS(SMediaCaptureRenderTargetImage)
```

AST · строки 872–872

```
872 Пустое тело функции.
```

<a id="sym-455068"></a>

## SMediaCaptureRenderTargetImage::SLATE_ATTRIBUTE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 873 · function

```
SMediaCaptureRenderTargetImage::SLATE_ATTRIBUTE(TOptional<EMediaCaptureState>,MediaCaptureState)
```

Границы Ctags · строки 873–893

```
882 Записывает в ChannelMaskAttr значение InArgs._ChannelMask
883 Записывает в InvertAlphaChannelAttr значение InArgs._InvertAlphaChannel
884 Записывает в DrawCheckerboardAttr значение InArgs._DrawCheckerboard
886 Объявляет — SMediaCaptureImageBase::FArguments BaseArgs;
887 Вызывает BaseArgs.MediaCaptureState(InArgs._MediaCaptureState)
888 Вызывает BaseArgs.AspectRatio(InArgs._AspectRatio)
890 Вызывает SMediaCaptureImageBase::Construct(BaseArgs)
892 Вызывает Refresh(InRenderTarget)
```

<a id="sym-455069"></a>

## SMediaCaptureRenderTargetImage::Refresh

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 896 · function

```
void SMediaCaptureRenderTargetImage::Refresh(UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 896–929

```
898 Если (RenderTarget.IsValid() && RenderTarget.Get() == InRenderTarget)
900   Завершает вызов без значения
903 Записывает в RenderTarget значение InRenderTarget
904 Если (InRenderTarget)
906   Вызывает Container->SetContent ( SNew(SMaskedMediaImage, InRenderTarget) .IsAlphaPremultiplied(true) .ChannelMask(ChannelMaskAttr) .InvertAlphaChannel(InvertAlphaChannelAttr) .DrawCheckerboard(DrawCheckerboardAttr) )
915 Иначе
917   Вызывает Container->SetContent ( SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock) .Text(LOCTEXT("NoRenderTargetLabel", "No Render Target set for Media Output Capture")) ] )
```

<a id="sym-455070"></a>

## SMediaCaptureRenderTargetImage::GetContentWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 932 · function

```
TSharedRef<SWidget> SMediaCaptureRenderTargetImage::GetContentWidget()
```

Возвращает результат SAssignNew с аргументами Container, SBox. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 932–935

```
934 Возвращает SAssignNew(Container, SBox)
```

<a id="sym-455071"></a>

## SMediaCaptureMediaTextureImage::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 958 · function

```
SMediaCaptureMediaTextureImage::SLATE_BEGIN_ARGS(SMediaCaptureMediaTextureImage)
```

AST · строки 958–958

```
958 Пустое тело функции.
```

<a id="sym-455072"></a>

## SMediaCaptureMediaTextureImage::SLATE_ATTRIBUTE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 959 · function

```
SMediaCaptureMediaTextureImage::SLATE_ATTRIBUTE(TOptional<EMediaCaptureState>,MediaCaptureState)
```

Границы Ctags · строки 959–983

```
970 Записывает в ChannelMaskAttr значение InArgs._ChannelMask
971 Записывает в InvertAlphaChannelAttr значение InArgs._InvertAlphaChannel
972 Записывает в DrawCheckerboardAttr значение InArgs._DrawCheckerboard
973 Записывает в RotationAttr значение InArgs._Rotation
974 Записывает в ScaleAttr значение InArgs._Scale
976 Объявляет — SMediaCaptureImageBase::FArguments BaseArgs;
977 Вызывает BaseArgs.MediaCaptureState(InArgs._MediaCaptureState)
978 Вызывает BaseArgs.AspectRatio(InArgs._AspectRatio)
980 Вызывает SMediaCaptureImageBase::Construct(BaseArgs)
982 Вызывает Refresh(InMediaTexture)
```

<a id="sym-455073"></a>

## SMediaCaptureMediaTextureImage::Refresh

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 986 · function

```
void SMediaCaptureMediaTextureImage::Refresh(UMediaTexture * InMediaTexture)
```

AST · строки 986–1021

```
988 Если (MediaTexture.IsValid() && MediaTexture.Get() == InMediaTexture)
990   Завершает вызов без значения
993 Записывает в MediaTexture значение InMediaTexture
994 Если (InMediaTexture)
996   Вызывает Container->SetContent ( SNew(SMaskedMediaImage, InMediaTexture) .IsAlphaPremultiplied(true) .ChannelMask(ChannelMaskAttr) .InvertAlphaChannel(InvertAlphaChannelAttr) .DrawCheckerboard(DrawCheckerboardAttr) .Rotation(RotationAttr) .Scale(ScaleAttr) )
1007 Иначе
1009   Вызывает Container->SetContent ( SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock) .Text(LOCTEXT("NoMediaTextureLabel", "No Media Texture set for Media Output Capture")) ] )
```

<a id="sym-455074"></a>

## SMediaCaptureMediaTextureImage::GetContentWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1024 · function

```
TSharedRef<SWidget> SMediaCaptureMediaTextureImage::GetContentWidget()
```

Возвращает результат SAssignNew с аргументами Container, SBox. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1024–1027

```
1026 Возвращает SAssignNew(Container, SBox)
```

<a id="sym-455075"></a>

## SMediaProfileMediaOutputDisplay::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1052 · function

```
void SMediaProfileMediaOutputDisplay::Construct(const FArguments & InArgs,const TSharedPtr<SMediaProfileViewport> & InOwningViewport)
```

AST · строки 1052–1066

```
1054 Записывает в ShowFlagsCommandList значение MakeShared<FUICommandList>()
1056 Объявляет — SMediaProfileMediaItemDisplayBase::FArguments BaseArgs;
1057 Вызывает BaseArgs.MediaProfileEditor(InArgs._MediaProfileEditor)
1058 Вызывает BaseArgs.PanelIndex(InArgs._PanelIndex)
1059 Вызывает BaseArgs.MediaItemIndex(InArgs._MediaItemIndex)
1060 Вызывает SMediaProfileMediaItemDisplayBase::Construct(BaseArgs, InOwningViewport)
1062 Если (MediaProfileEditor.IsValid())
1064   Вызывает MediaProfileEditor.Pin()->GetOnCaptureMethodChanged().AddSP(this, &SMediaProfileMediaOutputDisplay::OnCaptureMethodChanged)
```

<a id="sym-455076"></a>

## SMediaProfileMediaOutputDisplay::~SMediaProfileMediaOutputDisplay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1068 · function

```
SMediaProfileMediaOutputDisplay::~SMediaProfileMediaOutputDisplay()
```

AST · строки 1068–1074

```
1070 Если (MediaProfileEditor.IsValid())
1072   Вызывает MediaProfileEditor.Pin()->GetOnCaptureMethodChanged().RemoveAll(this)
```

<a id="sym-455077"></a>

## SMediaProfileMediaOutputDisplay::ConfigureMediaImage

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1076 · function

```
void SMediaProfileMediaOutputDisplay::ConfigureMediaImage()
```

AST · строки 1076–1231

```
1078 Вызывает ImageWidget.Reset()
1079 Записывает в CaptureType значение ECaptureType::None
1080 Записывает в CaptureIndex значение INDEX_NONE
1083 Перебор — for (const FShowFlagMenuCommands::FShowFlagCommand& FlagCommand : FShowFlagMenuCommands::Get().GetCommands())
1085   Вызывает ShowFlagsCommandList->UnmapAction(FlagCommand.ShowMenuItem)
1087 Записывает в bDisplayShowFlags значение false
1089 Объявляет — UMediaProfile* MediaProfile = GetMediaProfile();
1090 Если (!MediaProfile)
1092   Вызывает MediaImageContainer->SetContent(SNullWidget::NullWidget)
1093   Завершает вызов без значения
1096 Объявляет — UMediaOutput* MediaOutput = GetMediaItem();
1097 Если (!MediaOutput)
1099   Вызывает MediaImageContainer->SetContent( SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock).Text(LOCTEXT("MediaOutputNotConfiguredLabel", "Media Output not configured")) ])
1107   Завершает вызов без значения
1110 Если (UMediaProfileEditorCaptureSettings* CaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings())
1112   Если (CaptureSettings->CurrentViewportMediaOutput.MediaOutput == MediaOutput)
1114     Записывает в CaptureType значение ECaptureType::ActiveViewport
1116     Объявляет — TSharedPtr<SMediaCaptureEditorViewportImage> CurrentViewportImage;
1117     Вызывает MediaImageContainer->SetContent( SAssignNew(CurrentViewportImage, SMediaCaptureEditorViewportImage, MediaProfile, CaptureSettings->CurrentViewportMediaOutput) .MediaCaptureState(this, &SMediaProfileMediaOutputDisplay::GetMediaOutputCaptureState) .AspectRatio(this, &SMediaProfileMediaOutputDisplay::GetMediaOutputDesiredAspectRatio) )
1123     Записывает в ImageWidget значение CurrentViewportImage
1127     Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
1129       Вызывает CurrentViewportImage->SetMediaItemConfigSettings(MediaItemSettings)
1132     Завершает вызов без значения
1135   Записывает в CaptureIndex значение CaptureSettings->ViewportCaptures.IndexOfByPredicate( [MediaOutput](const FMediaFrameworkCaptureCameraViewportCameraOutputInfo& OutputInfo) { return OutputInfo.MediaOutput == MediaOutput; })
1141   Если (CaptureSettings->ViewportCaptures.IsValidIndex(CaptureIndex))
1143     Записывает в CaptureType значение ECaptureType::Viewport
1145     Объявляет — TSharedPtr<SMediaCaptureViewportImage> ViewportImage;
1146     Вызывает MediaImageContainer->SetContent( SAssignNew(ViewportImage, SMediaCaptureViewportImage, MediaProfile, CaptureSettings->ViewportCaptures[CaptureIndex]) .MediaCaptureState(this, &SMediaProfileMediaOutputDisplay::GetMediaOutputCaptureState) .AspectRatio(this, &SMediaProfileMediaOutputDisplay::GetMediaOutputDesiredAspectRatio) )
1152     Объявляет — FIntPoint TargetSize = MediaOutput->GetRequestedSize();
1153     Если (TargetSize == UMediaOutput::RequestCaptureSourceSize)
1155       Записывает в TargetSize значение GetMutableDefault<UMediaFrameworkMediaCaptureSettings>()->DefaultViewportCaptureSize
1158     Вызывает ViewportImage->QueueViewportSizeChange(TargetSize)
1159     Записывает в ImageWidget значение ViewportImage
1161     Если (TSharedPtr<FLevelEditorViewportClient> ViewportClient = ViewportImage->GetViewportClient())
1163       Вызывает FShowFlagMenuCommands::Get().BindCommands(*ShowFlagsCommandList.Get(), ViewportClient)
1164       Записывает в bDisplayShowFlags значение true
1168     Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
1170       Вызывает ViewportImage->SetChannelMask((EColorChannelMask)MediaItemSettings->ColorChannelMask)
1171       Вызывает ViewportImage->SetAlphaInverted(MediaItemSettings->bInvertAlphaChannelMask)
1172       Вызывает ViewportImage->SetDrawAlphaBlendedCheckerboard(MediaItemSettings->bDrawAlphaBlendedCheckerboard)
1175     Завершает вызов без значения
1178   Записывает в CaptureIndex значение CaptureSettings->RenderTargetCaptures.IndexOfByPredicate( [MediaOutput](const FMediaFrameworkCaptureRenderTargetCameraOutputInfo& OutputInfo) { return OutputInfo.MediaOutput == MediaOutput; })
1184   Если (CaptureSettings->RenderTargetCaptures.IsValidIndex(CaptureIndex))
1186     Записывает в CaptureType значение ECaptureType::RenderTarget
1188     Вызывает MediaImageContainer->SetContent( SAssignNew(ImageWidget, SMediaCaptureRenderTargetImage, CaptureSettings->RenderTargetCaptures[CaptureIndex].RenderTarget) .MediaCaptureState(this, &SMediaProfileMediaOutputDisplay::GetMediaOutputCaptureState) .AspectRatio(this, &SMediaProfileMediaOutputDisplay::GetMediaOutputDesiredAspectRatio) .ChannelMask(this, &SMediaProfileMediaOutputDisplay::GetChannelMask) .InvertAlphaChannel(this, &SMediaProfileMediaOutputDisplay::GetInvertAlphaChannelMask) .DrawCheckerboard(this, &SMediaProfileMediaOutputDisplay::GetDrawAlphaBlendedCheckerboard) )
1196     Завершает вызов без значения
1199   Записывает в CaptureIndex значение CaptureSettings->MediaTextureCaptures.IndexOfByPredicate( [MediaOutput](const FMediaFrameworkCaptureMediaTextureOutputInfo& OutputInfo) { return OutputInfo.MediaOutput == MediaOutput; })
1205   Если (CaptureSettings->MediaTextureCaptures.IsValidIndex(CaptureIndex))
1207     Записывает в CaptureType значение ECaptureType::MediaTexture
1209     Вызывает MediaImageContainer->SetContent( SAssignNew(ImageWidget, SMediaCaptureMediaTextureImage, CaptureSettings->MediaTextureCaptures[CaptureIndex].MediaTexture) .MediaCaptureState(this, &SMediaProfileMediaOutputDisplay::GetMediaOutputCaptureState) .AspectRatio(this, &SMediaProfileMediaOutputDisplay::GetMediaOutputDesiredAspectRatio) .ChannelMask(this, &SMediaProfileMediaOutputDisplay::GetChannelMask) .InvertAlphaChannel(this, &SMediaProfileMediaOutputDisplay::GetInvertAlphaChannelMask) .DrawCheckerboard(this, &SMediaProfileMediaOutputDisplay::GetDrawAlphaBlendedCheckerboard) .Rotation(this, &SMediaProfileMediaOutputDisplay::GetRotationValue, false) .Scale(this, &SMediaProfileMediaOutputDisplay::GetScale) )
1219     Завершает вызов без значения
1223 Вызывает MediaImageContainer->SetContent( SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock).Text(LOCTEXT("MediaCaptureNotConfiguredLabel", "Media capture not configured")) ])
```

<a id="sym-455078"></a>

## SMediaProfileMediaOutputDisplay::ConfigureMediaImage::__anonccc9b6180102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1137 · function

```
SMediaProfileMediaOutputDisplay::ConfigureMediaImage::__anonccc9b6180102(const FMediaFrameworkCaptureCameraViewportCameraOutputInfo& OutputInfo)
```

Лямбда AST · строки 1137–1139

```
1136 Захват лямбды — [MediaOutput]
1138 Возвращает OutputInfo.MediaOutput == MediaOutput
```

<a id="sym-455079"></a>

## SMediaProfileMediaOutputDisplay::ConfigureMediaImage::__anonccc9b6180202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1180 · function

```
SMediaProfileMediaOutputDisplay::ConfigureMediaImage::__anonccc9b6180202(const FMediaFrameworkCaptureRenderTargetCameraOutputInfo& OutputInfo)
```

Лямбда AST · строки 1180–1182

```
1179 Захват лямбды — [MediaOutput]
1181 Возвращает OutputInfo.MediaOutput == MediaOutput
```

<a id="sym-455080"></a>

## SMediaProfileMediaOutputDisplay::ConfigureMediaImage::__anonccc9b6180302

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1201 · function

```
SMediaProfileMediaOutputDisplay::ConfigureMediaImage::__anonccc9b6180302(const FMediaFrameworkCaptureMediaTextureOutputInfo& OutputInfo)
```

Лямбда AST · строки 1201–1203

```
1200 Захват лямбды — [MediaOutput]
1202 Возвращает OutputInfo.MediaOutput == MediaOutput
```

<a id="sym-455081"></a>

## SMediaProfileMediaOutputDisplay::GetMediaItem

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1233 · function

```
UMediaOutput * SMediaProfileMediaOutputDisplay::GetMediaItem() const
```

AST · строки 1233–1242

```
1235 Объявляет — UMediaProfile* MediaProfile = GetMediaProfile();
1236 Если (!MediaProfile)
1238   Возвращает nullptr
1241 Возвращает MediaProfile->GetMediaOutput(MediaItemIndex)
```

<a id="sym-455082"></a>

## SMediaProfileMediaOutputDisplay::GetMediaItemLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1244 · function

```
FText SMediaProfileMediaOutputDisplay::GetMediaItemLabel() const
```

AST · строки 1244–1253

```
1246 Объявляет — UMediaProfile* MediaProfile = GetMediaProfile();
1247 Если (!MediaProfile)
1249   Возвращает FText::GetEmpty()
1252 Возвращает FText::FromString(MediaProfile->GetLabelForMediaOutput(MediaItemIndex))
```

<a id="sym-455083"></a>

## SMediaProfileMediaOutputDisplay::GetBaseMediaTypeLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1255 · function

```
FText SMediaProfileMediaOutputDisplay::GetBaseMediaTypeLabel() const
```

Возвращает результат LOCTEXT с аргументами "MediaOutputBaseTypeLabel", "Media Output". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1255–1258

```
1257 Возвращает LOCTEXT("MediaOutputBaseTypeLabel", "Media Output")
```

<a id="sym-455084"></a>

## SMediaProfileMediaOutputDisplay::CanTransformMediaItem

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1260 · function

```
bool SMediaProfileMediaOutputDisplay::CanTransformMediaItem() const
```

AST · строки 1260–1275

```
1262 Если (CaptureType == ECaptureType::MediaTexture)
1264   Если (UMediaProfileEditorCaptureSettings* CaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings())
1266     Если (CaptureSettings->MediaTextureCaptures.IsValidIndex(CaptureIndex) && CaptureSettings->MediaTextureCaptures[CaptureIndex].MediaOutput == GetMediaItem())
1269       Возвращает true
1274 Возвращает SMediaProfileMediaItemDisplayBase<UMediaOutput>::CanTransformMediaItem()
```

<a id="sym-455085"></a>

## SMediaProfileMediaOutputDisplay::GetRotation

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1277 · function

```
EMediaImageRotation SMediaProfileMediaOutputDisplay::GetRotation()
```

AST · строки 1277–1292

```
1279 Если (CaptureType == ECaptureType::MediaTexture)
1281   Если (UMediaProfileEditorCaptureSettings* CaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings())
1283     Если (CaptureSettings->MediaTextureCaptures.IsValidIndex(CaptureIndex) && CaptureSettings->MediaTextureCaptures[CaptureIndex].MediaOutput == GetMediaItem())
1286       Возвращает (EMediaImageRotation)CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.Rotation
1291 Возвращает SMediaProfileMediaItemDisplayBase<UMediaOutput>::GetRotation()
```

<a id="sym-455086"></a>

## SMediaProfileMediaOutputDisplay::GetRotationCheckState

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1294 · function

```
ECheckBoxState SMediaProfileMediaOutputDisplay::GetRotationCheckState(EMediaImageRotation InRotation)
```

AST · строки 1294–1309

```
1296 Если (CaptureType == ECaptureType::MediaTexture)
1298   Если (UMediaProfileEditorCaptureSettings* CaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings())
1300     Если (CaptureSettings->MediaTextureCaptures.IsValidIndex(CaptureIndex) && CaptureSettings->MediaTextureCaptures[CaptureIndex].MediaOutput == GetMediaItem())
1303       Возвращает (EMediaImageRotation)CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.Rotation == InRotation ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1308 Возвращает SMediaProfileMediaItemDisplayBase<UMediaOutput>::GetRotationCheckState(InRotation)
```

<a id="sym-455087"></a>

## SMediaProfileMediaOutputDisplay::GetRotationValue

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1311 · function

```
float SMediaProfileMediaOutputDisplay::GetRotationValue(bool bInDegrees) const
```

AST · строки 1311–1326

```
1313 Если (CaptureType == ECaptureType::MediaTexture)
1315   Если (UMediaProfileEditorCaptureSettings* CaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings())
1317     Если (CaptureSettings->MediaTextureCaptures.IsValidIndex(CaptureIndex) && CaptureSettings->MediaTextureCaptures[CaptureIndex].MediaOutput == GetMediaItem())
1320       Возвращает CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.GetRotationValue(bInDegrees)
1325 Возвращает SMediaProfileMediaItemDisplayBase<UMediaOutput>::GetRotationValue(bInDegrees)
```

<a id="sym-455088"></a>

## SMediaProfileMediaOutputDisplay::SetRotation

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1328 · function

```
void SMediaProfileMediaOutputDisplay::SetRotation(EMediaImageRotation InRotation)
```

AST · строки 1328–1354

```
1330 Если (CaptureType == ECaptureType::MediaTexture)
1332   Если (UMediaProfileEditorCaptureSettings* CaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings())
1334     Если (CaptureSettings->MediaTextureCaptures.IsValidIndex(CaptureIndex) && CaptureSettings->MediaTextureCaptures[CaptureIndex].MediaOutput == GetMediaItem())
1337       Записывает в CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.Rotation значение (EMediaCaptureRotation)InRotation
1338       Если (CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.Rotation != EMediaCaptureRotation::None)
1340         Записывает в CaptureSettings->MediaTextureCaptures[CaptureIndex].CaptureOptions.ResizeMethod значение EMediaCaptureResizeMethod::ResizeInRenderPass
1343       Если (TSharedPtr<FMediaProfileEditor> PinnedMediaProfileEditor = MediaProfileEditor.Pin())
1345         Вызывает PinnedMediaProfileEditor->RestartActiveMediaCaptures(GetMediaItem())
1348       Завершает вызов без значения
1353 Вызывает SMediaProfileMediaItemDisplayBase<UMediaOutput>::SetRotation(InRotation)
```

<a id="sym-455089"></a>

## SMediaProfileMediaOutputDisplay::GetFlipState

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1356 · function

```
void SMediaProfileMediaOutputDisplay::GetFlipState(bool & bOutFlipHorizontal,bool & bOutFlipVertical)
```

AST · строки 1356–1373

```
1358 Если (CaptureType == ECaptureType::MediaTexture)
1360   Если (UMediaProfileEditorCaptureSettings* CaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings())
1362     Если (CaptureSettings->MediaTextureCaptures.IsValidIndex(CaptureIndex) && CaptureSettings->MediaTextureCaptures[CaptureIndex].MediaOutput == GetMediaItem())
1365       Записывает в bOutFlipHorizontal значение CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.bFlipHorizontal
1366       Записывает в bOutFlipVertical значение CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.bFlipVertical
1367       Завершает вызов без значения
1372 Вызывает SMediaProfileMediaItemDisplayBase<UMediaOutput>::GetFlipState(bOutFlipHorizontal, bOutFlipVertical)
```

<a id="sym-455090"></a>

## SMediaProfileMediaOutputDisplay::GetFlipHorizontalCheckState

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1375 · function

```
ECheckBoxState SMediaProfileMediaOutputDisplay::GetFlipHorizontalCheckState()
```

AST · строки 1375–1390

```
1377 Если (CaptureType == ECaptureType::MediaTexture)
1379   Если (UMediaProfileEditorCaptureSettings* CaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings())
1381     Если (CaptureSettings->MediaTextureCaptures.IsValidIndex(CaptureIndex) && CaptureSettings->MediaTextureCaptures[CaptureIndex].MediaOutput == GetMediaItem())
1384       Возвращает CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.bFlipHorizontal ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1389 Возвращает SMediaProfileMediaItemDisplayBase<UMediaOutput>::GetFlipHorizontalCheckState()
```

<a id="sym-455091"></a>

## SMediaProfileMediaOutputDisplay::GetFlipVerticalCheckState

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1392 · function

```
ECheckBoxState SMediaProfileMediaOutputDisplay::GetFlipVerticalCheckState()
```

AST · строки 1392–1407

```
1394 Если (CaptureType == ECaptureType::MediaTexture)
1396   Если (UMediaProfileEditorCaptureSettings* CaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings())
1398     Если (CaptureSettings->MediaTextureCaptures.IsValidIndex(CaptureIndex) && CaptureSettings->MediaTextureCaptures[CaptureIndex].MediaOutput == GetMediaItem())
1401       Возвращает CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.bFlipVertical ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1406 Возвращает SMediaProfileMediaItemDisplayBase<UMediaOutput>::GetFlipVerticalCheckState()
```

<a id="sym-455092"></a>

## SMediaProfileMediaOutputDisplay::ToggleFlipHorizontal

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1409 · function

```
void SMediaProfileMediaOutputDisplay::ToggleFlipHorizontal()
```

AST · строки 1409–1431

```
1411 Если (CaptureType == ECaptureType::MediaTexture)
1413   Если (UMediaProfileEditorCaptureSettings* CaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings())
1415     Если (CaptureSettings->MediaTextureCaptures.IsValidIndex(CaptureIndex) && CaptureSettings->MediaTextureCaptures[CaptureIndex].MediaOutput == GetMediaItem())
1418       Записывает в CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.bFlipHorizontal значение !CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.bFlipHorizontal
1420       Если (TSharedPtr<FMediaProfileEditor> PinnedMediaProfileEditor = MediaProfileEditor.Pin())
1422         Вызывает PinnedMediaProfileEditor->RestartActiveMediaCaptures(GetMediaItem())
1425       Завершает вызов без значения
1430 Вызывает SMediaProfileMediaItemDisplayBase<UMediaOutput>::ToggleFlipHorizontal()
```

<a id="sym-455093"></a>

## SMediaProfileMediaOutputDisplay::ToggleFlipVertical

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1433 · function

```
void SMediaProfileMediaOutputDisplay::ToggleFlipVertical()
```

AST · строки 1433–1455

```
1435 Если (CaptureType == ECaptureType::MediaTexture)
1437   Если (UMediaProfileEditorCaptureSettings* CaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings())
1439     Если (CaptureSettings->MediaTextureCaptures.IsValidIndex(CaptureIndex) && CaptureSettings->MediaTextureCaptures[CaptureIndex].MediaOutput == GetMediaItem())
1442       Записывает в CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.bFlipVertical значение !CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.bFlipVertical
1444       Если (TSharedPtr<FMediaProfileEditor> PinnedMediaProfileEditor = MediaProfileEditor.Pin())
1446         Вызывает PinnedMediaProfileEditor->RestartActiveMediaCaptures(GetMediaItem())
1449       Завершает вызов без значения
1454 Вызывает SMediaProfileMediaItemDisplayBase<UMediaOutput>::ToggleFlipVertical()
```

<a id="sym-455094"></a>

## SMediaProfileMediaOutputDisplay::GetScale

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1457 · function

```
FVector2f SMediaProfileMediaOutputDisplay::GetScale() const
```

AST · строки 1457–1470

```
1459 Если (UMediaProfileEditorCaptureSettings* CaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings())
1461   Если (CaptureType == ECaptureType::MediaTexture && CaptureSettings->MediaTextureCaptures.IsValidIndex(CaptureIndex) && CaptureSettings->MediaTextureCaptures[CaptureIndex].MediaOutput == GetMediaItem())
1465     Возвращает CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.GetScaleValue()
1469 Возвращает SMediaProfileMediaItemDisplayBase<UMediaOutput>::GetScale()
```

<a id="sym-455095"></a>

## SMediaProfileMediaOutputDisplay::ResetTransform

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1472 · function

```
void SMediaProfileMediaOutputDisplay::ResetTransform()
```

AST · строки 1472–1494

```
1474 Если (UMediaProfileEditorCaptureSettings* CaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings())
1476   Если (CaptureType == ECaptureType::MediaTexture && CaptureSettings->MediaTextureCaptures.IsValidIndex(CaptureIndex) && CaptureSettings->MediaTextureCaptures[CaptureIndex].MediaOutput == GetMediaItem())
1480     Записывает в CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.Rotation значение EMediaCaptureRotation::None
1481     Записывает в CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.bFlipHorizontal значение false
1482     Записывает в CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.bFlipVertical значение false
1484     Если (TSharedPtr<FMediaProfileEditor> PinnedMediaProfileEditor = MediaProfileEditor.Pin())
1486       Вызывает PinnedMediaProfileEditor->RestartActiveMediaCaptures(GetMediaItem())
1489     Завершает вызов без значения
1493 Вызывает SMediaProfileMediaItemDisplayBase<UMediaOutput>::ResetTransform()
```

<a id="sym-455096"></a>

## SMediaProfileMediaOutputDisplay::CanResetTransform

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1496 · function

```
bool SMediaProfileMediaOutputDisplay::CanResetTransform() const
```

AST · строки 1496–1512

```
1498 Если (UMediaProfileEditorCaptureSettings* CaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings())
1500   Если (CaptureType == ECaptureType::MediaTexture && CaptureSettings->MediaTextureCaptures.IsValidIndex(CaptureIndex) && CaptureSettings->MediaTextureCaptures[CaptureIndex].MediaOutput == GetMediaItem())
1504     Возвращает CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.Rotation != EMediaCaptureRotation::None || CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.bFlipHorizontal || CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.bFlipVertical
1511 Возвращает false
```

<a id="sym-455097"></a>

## SMediaProfileMediaOutputDisplay::SetChannelMask

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1514 · function

```
void SMediaProfileMediaOutputDisplay::SetChannelMask(EColorChannelMask InChannelMask)
```

AST · строки 1514–1522

```
1516 Вызывает SMediaProfileMediaItemDisplayBase::SetChannelMask(InChannelMask)
1518 Если (TSharedPtr<SMediaCaptureImageBase> CaptureImageWidget = StaticCastSharedPtr<SMediaCaptureImageBase>(ImageWidget))
1520   Вызывает CaptureImageWidget->SetChannelMask(InChannelMask)
```

<a id="sym-455098"></a>

## SMediaProfileMediaOutputDisplay::SetInvertAlphaChannelMask

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1524 · function

```
void SMediaProfileMediaOutputDisplay::SetInvertAlphaChannelMask(bool bInInvertAlphaChannelMask)
```

AST · строки 1524–1532

```
1526 Вызывает SMediaProfileMediaItemDisplayBase::SetInvertAlphaChannelMask(bInInvertAlphaChannelMask)
1528 Если (TSharedPtr<SMediaCaptureImageBase> CaptureImageWidget = StaticCastSharedPtr<SMediaCaptureImageBase>(ImageWidget))
1530   Вызывает CaptureImageWidget->SetAlphaInverted(bInInvertAlphaChannelMask)
```

<a id="sym-455099"></a>

## SMediaProfileMediaOutputDisplay::SetDrawAlphaBlendedCheckerboard

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1534 · function

```
void SMediaProfileMediaOutputDisplay::SetDrawAlphaBlendedCheckerboard(bool bInDrawAlphaBlendedCheckerboard)
```

AST · строки 1534–1542

```
1536 Вызывает SMediaProfileMediaItemDisplayBase::SetDrawAlphaBlendedCheckerboard(bInDrawAlphaBlendedCheckerboard)
1538 Если (TSharedPtr<SMediaCaptureImageBase> CaptureImageWidget = StaticCastSharedPtr<SMediaCaptureImageBase>(ImageWidget))
1540   Возвращает CaptureImageWidget->SetDrawAlphaBlendedCheckerboard(bInDrawAlphaBlendedCheckerboard)
```

<a id="sym-455100"></a>

## SMediaProfileMediaOutputDisplay::IsDrawAlphaBlendedCheckerboardEnabled

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1544 · function

```
bool SMediaProfileMediaOutputDisplay::IsDrawAlphaBlendedCheckerboardEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1544–1548

```
1547 Возвращает false
```

<a id="sym-455101"></a>

## SMediaProfileMediaOutputDisplay::CanShowAlphaCheckerboard

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1550 · function

```
bool SMediaProfileMediaOutputDisplay::CanShowAlphaCheckerboard() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1550–1554

```
1553 Возвращает false
```

<a id="sym-455102"></a>

## SMediaProfileMediaOutputDisplay::AddToolbarEntries

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1556 · function

```
void SMediaProfileMediaOutputDisplay::AddToolbarEntries(FToolMenuSection & Section)
```

AST · строки 1556–1565

```
1558 Объявляет — FToolMenuEntry& ShowSubmenuEntry = Section.AddEntry(UE::UnrealEd::CreateShowSubmenu( FNewToolMenuDelegate::CreateLambda([](UToolMenu* Submenu) { FShowFlagMenuCommands::Get().BuildShowFlagsMenu(Submenu); })));
1564 Записывает в ShowSubmenuEntry.Visibility значение TAttribute<bool>::CreateLambda([this] { return bDisplayShowFlags; })
```

<a id="sym-455103"></a>

## SMediaProfileMediaOutputDisplay::AddToolbarEntries::__anonccc9b6180402

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1560 · function

```
SMediaProfileMediaOutputDisplay::AddToolbarEntries::__anonccc9b6180402(UToolMenu* Submenu)
```

Лямбда AST · строки 1560–1562

```
1559 Захват лямбды — []
1561 Вызывает FShowFlagMenuCommands::Get().BuildShowFlagsMenu(Submenu)
```

<a id="sym-455104"></a>

## SMediaProfileMediaOutputDisplay::AddToolbarEntries::__anonccc9b6180502

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1564 · function

```
SMediaProfileMediaOutputDisplay::AddToolbarEntries::__anonccc9b6180502
```

Лямбда AST · строки 1564–1564

```
1564 Захват лямбды — [this]
1564 Возвращает bDisplayShowFlags
```

<a id="sym-455105"></a>

## SMediaProfileMediaOutputDisplay::AppendToolbarCommandList

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1567 · function

```
void SMediaProfileMediaOutputDisplay::AppendToolbarCommandList(FToolMenuContext & Context)
```

Передаёт управление Context.AppendCommandList с аргументами ShowFlagsCommandList. Сам вызов записан как отдельная инструкция.

AST · строки 1567–1570

```
1569 Вызывает Context.AppendCommandList(ShowFlagsCommandList)
```

<a id="sym-455106"></a>

## SMediaProfileMediaOutputDisplay::OnObjectPropertyChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1572 · function

```
void SMediaProfileMediaOutputDisplay::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 1572–1669

```
1574 Вызывает SMediaProfileMediaItemDisplayBase::OnObjectPropertyChanged(InObject, InPropertyChangedEvent)
1576 Если (UMediaProfileEditorCaptureSettings* CaptureSettings = Cast<UMediaProfileEditorCaptureSettings>(InObject))
1578   Если (CaptureSettings != FMediaProfileEditor::GetMediaFrameworkCaptureSettings())
1580     Завершает вызов без значения
1583   Объявляет — const FName PropertyName = InPropertyChangedEvent.GetPropertyName();
1584   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FMediaFrameworkCaptureRenderTargetCameraOutputInfo, RenderTarget))
1586     Если (CaptureType != ECaptureType::RenderTarget || !CaptureSettings->RenderTargetCaptures.IsValidIndex(CaptureIndex))
1588       Завершает вызов без значения
1591     Объявляет — TSharedPtr<SMediaCaptureRenderTargetImage> RenderTargetImageWidget = StaticCastSharedPtr<SMediaCaptureRenderTargetImage>(ImageWidget);
1592     Если (!RenderTargetImageWidget.IsValid())
1594       Завершает вызов без значения
1597     Вызывает RenderTargetImageWidget->Refresh(CaptureSettings->RenderTargetCaptures[CaptureIndex].RenderTarget)
1598     Завершает вызов без значения
1601   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FMediaFrameworkCaptureCameraViewportCameraOutputInfo, Cameras))
1603     Если (CaptureType != ECaptureType::Viewport || !CaptureSettings->ViewportCaptures.IsValidIndex(CaptureIndex))
1605       Завершает вызов без значения
1608     Объявляет — TSharedPtr<SMediaCaptureViewportImage> ViewportImageWidget = StaticCastSharedPtr<SMediaCaptureViewportImage>(ImageWidget);
1609     Если (!ViewportImageWidget.IsValid())
1611       Завершает вызов без значения
1614     Вызывает ViewportImageWidget->Refresh(CaptureSettings->ViewportCaptures[CaptureIndex].Cameras)
1615     Завершает вызов без значения
1618   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FMediaFrameworkCaptureMediaTextureOutputInfo, MediaTexture))
1620     Если (CaptureType != ECaptureType::MediaTexture || !CaptureSettings->MediaTextureCaptures.IsValidIndex(CaptureIndex))
1622       Завершает вызов без значения
1625     Объявляет — TSharedPtr<SMediaCaptureMediaTextureImage> MediaTextureImageWidget = StaticCastSharedPtr<SMediaCaptureMediaTextureImage>(ImageWidget);
1626     Если (!MediaTextureImageWidget.IsValid())
1628       Завершает вызов без значения
1631     Вызывает MediaTextureImageWidget->Refresh(CaptureSettings->MediaTextureCaptures[CaptureIndex].MediaTexture)
1632     Завершает вызов без значения
1637   Если (PropertyName == TEXT("MediaOutput") || PropertyName == GET_MEMBER_NAME_CHECKED(UMediaFrameworkWorldSettingsAssetUserData, ViewportCaptures) || PropertyName == GET_MEMBER_NAME_CHECKED(UMediaFrameworkWorldSettingsAssetUserData, RenderTargetCaptures) || PropertyName == GET_MEMBER_NAME_CHECKED(UMediaFrameworkWorldSettingsAssetUserData, MediaTextureCaptures))
1642     Объявляет — bool bResetMediaImage = false;
1643     Если (CaptureType == ECaptureType::Viewport)
1645       Записывает в bResetMediaImage значение !CaptureSettings->ViewportCaptures.IsValidIndex(CaptureIndex) || CaptureSettings->ViewportCaptures[CaptureIndex].MediaOutput != GetMediaItem()
1648     Иначе
1648       Если (CaptureType == ECaptureType::RenderTarget)
1650         Записывает в bResetMediaImage значение !CaptureSettings->RenderTargetCaptures.IsValidIndex(CaptureIndex) || CaptureSettings->RenderTargetCaptures[CaptureIndex].MediaOutput != GetMediaItem()
1653       Иначе
1653         Если (CaptureType == ECaptureType::MediaTexture)
1655           Записывает в bResetMediaImage значение !CaptureSettings->MediaTextureCaptures.IsValidIndex(CaptureIndex) || CaptureSettings->MediaTextureCaptures[CaptureIndex].MediaOutput != GetMediaItem()
1658         Иначе
1658           Если (CaptureType == ECaptureType::ActiveViewport)
1660             Записывает в bResetMediaImage значение CaptureSettings->CurrentViewportMediaOutput.MediaOutput != GetMediaItem()
1663     Если (bResetMediaImage)
1665       Вызывает ConfigureMediaImage()
```

<a id="sym-455107"></a>

## SMediaProfileMediaOutputDisplay::GetMediaOutputCaptureState

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1671 · function

```
TOptional<EMediaCaptureState> SMediaProfileMediaOutputDisplay::GetMediaOutputCaptureState() const
```

AST · строки 1671–1683

```
1673 Объявляет — UMediaProfile* MediaProfile = GetMediaProfile();
1674 Если (!MediaProfile)
1676   Возвращает TOptional<EMediaCaptureState>()
1679 Объявляет — bool bHasError = false;
1680 Объявляет — TOptional<EMediaCaptureState> CaptureState = MediaProfile->GetPlaybackManager()->GetOutputCaptureStateFromIndex(MediaItemIndex, bHasError);
1682 Возвращает bHasError ? EMediaCaptureState::Error : CaptureState
```

<a id="sym-455108"></a>

## SMediaProfileMediaOutputDisplay::GetMediaOutputDesiredAspectRatio

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1685 · function

```
FOptionalSize SMediaProfileMediaOutputDisplay::GetMediaOutputDesiredAspectRatio() const
```

AST · строки 1685–1726

```
1687 Объявляет — UMediaOutput* MediaOutput = GetMediaItem();
1688 Если (!MediaOutput)
1690   Возвращает FOptionalSize()
1693 Объявляет — FIntPoint TargetSize = MediaOutput->GetRequestedSize();
1694 Если (TargetSize == UMediaOutput::RequestCaptureSourceSize)
1696   Записывает в TargetSize значение GetMutableDefault<UMediaFrameworkMediaCaptureSettings>()->DefaultViewportCaptureSize
1699 Если (CaptureType == ECaptureType::MediaTexture)
1701   Если (UMediaProfileEditorCaptureSettings* CaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings())
1703     Если (CaptureSettings->MediaTextureCaptures.IsValidIndex(CaptureIndex) && CaptureSettings->MediaTextureCaptures[CaptureIndex].MediaOutput == GetMediaItem() && CaptureSettings->MediaTextureCaptures[CaptureIndex].MediaTexture)
1709       Объявляет — FIntPoint MediaTextureSize = FIntPoint( CaptureSettings->MediaTextureCaptures[CaptureIndex].MediaTexture->GetWidth(), CaptureSettings->MediaTextureCaptures[CaptureIndex].MediaTexture->GetHeight());
1713       Объявляет — float Rotation = CaptureSettings->MediaTextureCaptures[CaptureIndex].Transform.GetRotationValue();
1715       Объявляет — const FVector2D RotatedSize = FVector2D( MediaTextureSize.X * FMath::Abs(FMath::Cos(Rotation)) + MediaTextureSize.Y * FMath::Abs(FMath::Sin(Rotation)), MediaTextureSize.X * FMath::Abs(FMath::Sin(Rotation)) + MediaTextureSize.Y * FMath::Abs(FMath::Cos(Rotation)));
1719       Записывает в TargetSize значение FIntPoint(FMath::CeilToInt(RotatedSize.X), FMath::CeilToInt(RotatedSize.Y))
1724 Объявляет — const float AspectRatio = (TargetSize.X > 0 && TargetSize.Y > 0) ? (float)TargetSize.X / (float)TargetSize.Y : 1.77777777f;
1725 Возвращает AspectRatio
```

<a id="sym-455109"></a>

## SMediaProfileMediaOutputDisplay::OnCaptureMethodChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1728 · function

```
void SMediaProfileMediaOutputDisplay::OnCaptureMethodChanged(UMediaOutput * MediaOutput)
```

AST · строки 1728–1736

```
1730 Если (MediaOutput != GetMediaItem())
1732   Завершает вызов без значения
1735 Вызывает ConfigureMediaImage()
```

<a id="sym-455110"></a>

## SMediaProfileDummyDisplay::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1738 · function

```
void SMediaProfileDummyDisplay::Construct(const FArguments & InArgs,const TSharedPtr<SMediaProfileViewport> & InOwningViewport)
```

AST · строки 1738–1745

```
1740 Объявляет — SMediaProfileMediaItemDisplayBase::FArguments BaseArgs;
1741 Вызывает BaseArgs.MediaProfileEditor(InArgs._MediaProfileEditor)
1742 Вызывает BaseArgs.PanelIndex(InArgs._PanelIndex)
1743 Вызывает BaseArgs.MediaItemIndex(INDEX_NONE)
1744 Вызывает SMediaProfileMediaItemDisplayBase::Construct(BaseArgs, InOwningViewport)
```

<a id="sym-455111"></a>

## SMediaProfileDummyDisplay::ConfigureMediaImage

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1747 · function

```
void SMediaProfileDummyDisplay::ConfigureMediaImage()
```

AST · строки 1747–1759

```
1749 Вызывает MediaImageContainer->SetContent( SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock) .Text(LOCTEXT("NoMediaItemSelectedLabel", "No Media Item selected")) ] )
```

<a id="sym-455112"></a>

## SMediaProfileDummyDisplay::GetActiveMediaItemLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1761 · function

```
FText SMediaProfileDummyDisplay::GetActiveMediaItemLabel() const
```

Возвращает результат LOCTEXT с аргументами "NoMediaItemSelectedLabel", "No Media Item selected". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1761–1764

```
1763 Возвращает LOCTEXT("NoMediaItemSelectedLabel", "No Media Item selected")
```

<a id="sym-455113"></a>

## SMediaProfileDummyDisplay::ChangeActiveMediaItem

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.cpp, строка 1766 · function

```
void SMediaProfileDummyDisplay::ChangeActiveMediaItem(UClass * InMediaItemClass,int32 InMediaItemIndex)
```

AST · строки 1766–1770

```
1768 Объявляет — constexpr bool bRefreshDisplay = true;
1769 Вызывает ChangePanelContents(InMediaItemClass, InMediaItemIndex, bRefreshDisplay)
```

<a id="sym-455114"></a>

## UMediaProfileMediaItemDisplayContext::GetDisplayWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 49 · function

```
TSharedPtr<T> UMediaProfileMediaItemDisplayContext::GetDisplayWidget() const
```

AST · строки 49–57

```
51 Если (DisplayWidget.IsValid())
53   Возвращает StaticCastSharedPtr<T>(DisplayWidget.Pin())
56 Возвращает nullptr
```

<a id="sym-455115"></a>

## UMediaProfileMediaItemDisplayContext::SetDisplayWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 60 · function

```
void UMediaProfileMediaItemDisplayContext::SetDisplayWidget(const TSharedPtr<T> & InDisplayWidget)
```

Выполняет присваивание DisplayWidget из InDisplayWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в DisplayWidget значение InDisplayWidget
```

<a id="sym-455116"></a>

## SMediaProfileMediaItemDisplayBase::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 76 · function

```
SMediaProfileMediaItemDisplayBase::SLATE_BEGIN_ARGS(SMediaProfileMediaItemDisplayBase)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-455117"></a>

## SMediaProfileMediaItemDisplayBase::SLATE_ARGUMENT

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 77 · function

```
SMediaProfileMediaItemDisplayBase::SLATE_ARGUMENT(TWeakPtr<FMediaProfileEditor>,MediaProfileEditor)
```

Границы Ctags · строки 77–132

```
84 Записывает в OwningViewport значение InOwningViewport
85 Записывает в MediaProfileEditor значение InArgs._MediaProfileEditor
86 Записывает в MediaItemIndex значение InArgs._MediaItemIndex
87 Записывает в PanelIndex значение InArgs._PanelIndex
89 Записывает в TimecodeGenlockToolMenuEntry значение MakeShared<FMediaFrameworkTimecodeGenlockToolMenuEntry>(GetMediaProfile())
91 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &SMediaProfileMediaItemDisplayBase::OnObjectPropertyChanged)
93 Записывает в CommandList значение MakeShared<FUICommandList>()
94 Вызывает BindCommands()
96 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.0f) [ CreateToolbar() ] ] ] +SVerticalBox::Slot() [ SAssignNew(Overlay, SOverlay) +SOverlay::Slot() [ SAssignNew(MediaImageContainer, SBorder) .BorderBackgroundColor(FLinearColor::Black) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) ] ] ]
131 Вызывает ConfigureMediaImage()
```

<a id="sym-455118"></a>

## SMediaProfileMediaItemDisplayBase::~SMediaProfileMediaItemDisplayBase

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 134 · function

```
SMediaProfileMediaItemDisplayBase::~SMediaProfileMediaItemDisplayBase()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-455119"></a>

## SMediaProfileMediaItemDisplayBase::OnKeyDown

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 139 · function

```
FReply SMediaProfileMediaItemDisplayBase::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 139–147

```
141 Если (CommandList->ProcessCommandBindings(InKeyEvent))
143   Возвращает FReply::Handled()
146 Возвращает FReply::Unhandled()
```

<a id="sym-455120"></a>

## SMediaProfileMediaItemDisplayBase::SupportsKeyboardFocus

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 149 · function

```
bool SMediaProfileMediaItemDisplayBase::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 149–149

```
149 Возвращает true
```

<a id="sym-455121"></a>

## SMediaProfileMediaItemDisplayBase::ConfigureMediaImage

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 153 · prototype

```
void SMediaProfileMediaItemDisplayBase::ConfigureMediaImage()
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-455122"></a>

## SMediaProfileMediaItemDisplayBase::GetMediaItem

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 156 · prototype

```
TMediaItem * SMediaProfileMediaItemDisplayBase::GetMediaItem() const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-455123"></a>

## SMediaProfileMediaItemDisplayBase::GetMediaItemLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 159 · prototype

```
FText SMediaProfileMediaItemDisplayBase::GetMediaItemLabel() const
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-455124"></a>

## SMediaProfileMediaItemDisplayBase::GetBaseMediaTypeLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 162 · prototype

```
FText SMediaProfileMediaItemDisplayBase::GetBaseMediaTypeLabel() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-455125"></a>

## SMediaProfileMediaItemDisplayBase::GetMediaProfile

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 164 · function

```
UMediaProfile * SMediaProfileMediaItemDisplayBase::GetMediaProfile() const
```

AST · строки 164–173

```
166 Объявляет — UMediaProfile* MediaProfile = nullptr;
167 Если (MediaProfileEditor.IsValid())
169   Записывает в MediaProfile значение MediaProfileEditor.Pin()->GetMediaProfile()
172 Возвращает MediaProfile
```

<a id="sym-455126"></a>

## SMediaProfileMediaItemDisplayBase::AddToolbarEntries

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 176 · function

```
void SMediaProfileMediaItemDisplayBase::AddToolbarEntries(FToolMenuSection & Section)
```

AST · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-455127"></a>

## SMediaProfileMediaItemDisplayBase::AppendToolbarCommandList

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 179 · function

```
void SMediaProfileMediaItemDisplayBase::AppendToolbarCommandList(FToolMenuContext & Context)
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-455128"></a>

## SMediaProfileMediaItemDisplayBase::BindCommands

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 182 · function

```
void SMediaProfileMediaItemDisplayBase::BindCommands()
```

AST · строки 182–273

```
184 Вызывает CommandList->MapAction( FLevelViewportCommands::Get().ToggleImmersive, FUIAction( FExecuteAction::CreateLambda([this]() { TSharedPtr<SMediaProfileViewport> PinnedOwningViewport = OwningViewport.Pin(); if (!PinnedOwningViewport.IsValid()) { return; } if (!IsImmersive()) { PinnedOwningViewport->SetImmersivePanel(); } else { PinnedOwningViewport->ClearImmersivePanel(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this] { return IsImmersive(); }) ))
208 Вызывает CommandList->MapAction(FLevelViewportCommands::Get().ToggleMaximize, FUIAction( FExecuteAction::CreateLambda([this]() { TSharedPtr<SMediaProfileViewport> PinnedOwningViewport = OwningViewport.Pin(); if (!PinnedOwningViewport.IsValid()) { return; } if (!IsMaximized()) { PinnedOwningViewport->MaximizePanel(PanelIndex); } else { PinnedOwningViewport->RestorePreviousLayout(); } }), FCanExecuteAction::CreateLambda([this]() { TSharedPtr<SMediaProfileViewport> PinnedOwningViewport = OwningViewport.Pin(); if (!PinnedOwningViewport.IsValid()) { return false; } return IsMaximized() ? PinnedOwningViewport->CanRestorePreviousLayout() : PinnedOwningViewport->CanMaximizePanel(PanelIndex); }) ))
239 Вызывает CommandList->MapAction(FEditorViewportCommands::Get().AllChannelsMask, FUIAction( FExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::SetChannelMask, EColorChannelMask::All), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMediaProfileMediaItemDisplayBase::IsChannelBeingMasked, EColorChannelMask::All) ))
246 Вызывает CommandList->MapAction(FEditorViewportCommands::Get().RedChannelMask, FUIAction( FExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::SetChannelMask, EColorChannelMask::Red), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMediaProfileMediaItemDisplayBase::IsChannelBeingMasked, EColorChannelMask::Red) ))
253 Вызывает CommandList->MapAction(FEditorViewportCommands::Get().GreenChannelMask, FUIAction( FExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::SetChannelMask, EColorChannelMask::Green), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMediaProfileMediaItemDisplayBase::IsChannelBeingMasked, EColorChannelMask::Green) ))
260 Вызывает CommandList->MapAction(FEditorViewportCommands::Get().BlueChannelMask, FUIAction( FExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::SetChannelMask, EColorChannelMask::Blue), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMediaProfileMediaItemDisplayBase::IsChannelBeingMasked, EColorChannelMask::Blue) ))
267 Вызывает CommandList->MapAction(FEditorViewportCommands::Get().AlphaChannelMask, FUIAction( FExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::SetChannelMask, EColorChannelMask::Alpha), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMediaProfileMediaItemDisplayBase::IsChannelBeingMasked, EColorChannelMask::Alpha) ))
```

<a id="sym-455129"></a>

## SMediaProfileMediaItemDisplayBase::BindCommands::__anon6146793d0102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 188 · function

```
SMediaProfileMediaItemDisplayBase::BindCommands::__anon6146793d0102()
```

Лямбда AST · строки 188–203

```
187 Захват лямбды — [this]
189 Объявляет — TSharedPtr<SMediaProfileViewport> PinnedOwningViewport = OwningViewport.Pin();
190 Если (!PinnedOwningViewport.IsValid())
192   Завершает вызов без значения
195 Если (!IsImmersive())
197   Вызывает PinnedOwningViewport->SetImmersivePanel()
199 Иначе
201   Вызывает PinnedOwningViewport->ClearImmersivePanel()
```

<a id="sym-455130"></a>

## SMediaProfileMediaItemDisplayBase::BindCommands::__anon6146793d0202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 205 · function

```
SMediaProfileMediaItemDisplayBase::BindCommands::__anon6146793d0202
```

Лямбда AST · строки 205–205

```
205 Захват лямбды — [this]
205 Возвращает IsImmersive()
```

<a id="sym-455131"></a>

## SMediaProfileMediaItemDisplayBase::BindCommands::__anon6146793d0302

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 211 · function

```
SMediaProfileMediaItemDisplayBase::BindCommands::__anon6146793d0302()
```

Лямбда AST · строки 211–226

```
210 Захват лямбды — [this]
212 Объявляет — TSharedPtr<SMediaProfileViewport> PinnedOwningViewport = OwningViewport.Pin();
213 Если (!PinnedOwningViewport.IsValid())
215   Завершает вызов без значения
218 Если (!IsMaximized())
220   Вызывает PinnedOwningViewport->MaximizePanel(PanelIndex)
222 Иначе
224   Вызывает PinnedOwningViewport->RestorePreviousLayout()
```

<a id="sym-455132"></a>

## SMediaProfileMediaItemDisplayBase::BindCommands::__anon6146793d0402

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 228 · function

```
SMediaProfileMediaItemDisplayBase::BindCommands::__anon6146793d0402()
```

Лямбда AST · строки 228–236

```
227 Захват лямбды — [this]
229 Объявляет — TSharedPtr<SMediaProfileViewport> PinnedOwningViewport = OwningViewport.Pin();
230 Если (!PinnedOwningViewport.IsValid())
232   Возвращает false
235 Возвращает IsMaximized() ? PinnedOwningViewport->CanRestorePreviousLayout() : PinnedOwningViewport->CanMaximizePanel(PanelIndex)
```

<a id="sym-455133"></a>

## SMediaProfileMediaItemDisplayBase::CreateToolbar

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 276 · function

```
TSharedRef<SWidget> SMediaProfileMediaItemDisplayBase::CreateToolbar()
```

AST · строки 276–360

```
278 Объявляет — const FName ViewportToolbarName = "MediaProfileEditor.ViewportToolbar";
280 Если (!UToolMenus::Get()->IsMenuRegistered(ViewportToolbarName))
282   Объявляет — UToolMenu* ToolbarMenu = UToolMenus::Get()->RegisterMenu(ViewportToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
283   Записывает в ToolbarMenu->StyleName значение "ViewportToolbar"
286   Объявляет — FToolMenuSection& LeftSection = ToolbarMenu->AddSection("Left");
287   Записывает в LeftSection.Alignment значение EToolMenuSectionAlign::First
289   Вызывает LeftSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { UMediaProfileMediaItemDisplayContext* Context = Section.FindContext<UMediaProfileMediaItemDisplayContext>(); TSharedPtr<SMediaProfileMediaItemDisplayBase<TMediaItem>> ContextWidget = Context->GetDisplayWidget<SMediaProfileMediaItemDisplayBase<TMediaItem>>(); if (!ContextWidget.IsValid()) { return; } FToolMenuEntry TimecodeEntry = ContextWidget->TimecodeGenlockToolMenuEntry->CreateTimecodeToolMenuEntry(TAttribute<bool>::CreateLambda([] { if (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>()) { return UserSettings->bShowTimecodeInViewportToolbar; } return true; })); //TODO: Hidden for now until per-source timecode can be figured out (see UE-UE-305891) //Section.AddEntry(TimecodeEntry); FToolMenuEntry GenlockEntry = ContextWidget->TimecodeGenlockToolMenuEntry->CreateGenlockToolMenuEntry(TAttribute<bool>::CreateLambda([] { if (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>()) { return UserSettings->bShowGenlockInViewportToolbar; } return true; })); //TODO: Hidden for now until per-source genlock can be figured out (see UE-UE-305891) //Section.AddEntry(GenlockEntry); }))
326   Объявляет — FToolMenuSection& RightSection = ToolbarMenu->AddSection("Right");
327   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
329   Вызывает RightSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { UMediaProfileMediaItemDisplayContext* Context = Section.FindContext<UMediaProfileMediaItemDisplayContext>(); TSharedPtr<SMediaProfileMediaItemDisplayBase<TMediaItem>> ContextWidget = Context->GetDisplayWidget<SMediaProfileMediaItemDisplayBase<TMediaItem>>(); if (!ContextWidget.IsValid()) { return; } Section.AddEntry(ContextWidget->CreateMediaItemsComboButton()); Section.AddEntry(ContextWidget->CreateChannelsButton()); ContextWidget->AddToolbarEntries(Section); Section.AddEntry(ContextWidget->CreateViewportArrangementMenu()); //TODO: Hidden for now until per-source timecode/genlock can be figured out (see UE-UE-305891) //Section.AddEntry(ContextWidget->CreateSettingsMenu()); }))
349 Объявляет — FToolMenuContext Context;
351 Вызывает Context.AppendCommandList(CommandList)
352 Вызывает AppendToolbarCommandList(Context)
354 Объявляет — UMediaProfileMediaItemDisplayContext* ContextObject = NewObject<UMediaProfileMediaItemDisplayContext>();
355 Вызывает ContextObject->SetDisplayWidget<SMediaProfileMediaItemDisplayBase<TMediaItem>>(SharedThis(this))
356 Вызывает Context.AddObject(ContextObject)
359 Возвращает UToolMenus::Get()->GenerateWidget(ViewportToolbarName, Context)
```

<a id="sym-455134"></a>

## SMediaProfileMediaItemDisplayBase::CreateToolbar::__anon6146793d0502

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 290 · function

```
SMediaProfileMediaItemDisplayBase::CreateToolbar::__anon6146793d0502(FToolMenuSection& Section)
```

Лямбда AST · строки 290–324

```
289 Захват лямбды — []
291 Объявляет — UMediaProfileMediaItemDisplayContext* Context = Section.FindContext<UMediaProfileMediaItemDisplayContext>();
292 Объявляет — TSharedPtr<SMediaProfileMediaItemDisplayBase<TMediaItem>> ContextWidget = Context->GetDisplayWidget<SMediaProfileMediaItemDisplayBase<TMediaItem>>();
294 Если (!ContextWidget.IsValid())
296   Завершает вызов без значения
299 Объявляет — FToolMenuEntry TimecodeEntry = ContextWidget->TimecodeGenlockToolMenuEntry->CreateTimecodeToolMenuEntry(TAttribute<bool>::CreateLambda([] { if (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>()) { return UserSettings->bShowTimecodeInViewportToolbar; } return true; }));
312 Объявляет — FToolMenuEntry GenlockEntry = ContextWidget->TimecodeGenlockToolMenuEntry->CreateGenlockToolMenuEntry(TAttribute<bool>::CreateLambda([] { if (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>()) { return UserSettings->bShowGenlockInViewportToolbar; } return true; }));
```

<a id="sym-455135"></a>

## SMediaProfileMediaItemDisplayBase::CreateToolbar::__anon6146793d0502::__anon6146793d0602

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 300 · function

```
SMediaProfileMediaItemDisplayBase::CreateToolbar::__anon6146793d0502::__anon6146793d0602
```

Лямбда AST · строки 300–307

```
299 Захват лямбды — []
301 Если (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>())
303   Возвращает UserSettings->bShowTimecodeInViewportToolbar
306 Возвращает true
```

<a id="sym-455136"></a>

## SMediaProfileMediaItemDisplayBase::CreateToolbar::__anon6146793d0502::__anon6146793d0702

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 313 · function

```
SMediaProfileMediaItemDisplayBase::CreateToolbar::__anon6146793d0502::__anon6146793d0702
```

Лямбда AST · строки 313–320

```
312 Захват лямбды — []
314 Если (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>())
316   Возвращает UserSettings->bShowGenlockInViewportToolbar
319 Возвращает true
```

<a id="sym-455137"></a>

## SMediaProfileMediaItemDisplayBase::CreateToolbar::__anon6146793d0802

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 330 · function

```
SMediaProfileMediaItemDisplayBase::CreateToolbar::__anon6146793d0802(FToolMenuSection& Section)
```

Лямбда AST · строки 330–346

```
329 Захват лямбды — []
331 Объявляет — UMediaProfileMediaItemDisplayContext* Context = Section.FindContext<UMediaProfileMediaItemDisplayContext>();
332 Объявляет — TSharedPtr<SMediaProfileMediaItemDisplayBase<TMediaItem>> ContextWidget = Context->GetDisplayWidget<SMediaProfileMediaItemDisplayBase<TMediaItem>>();
334 Если (!ContextWidget.IsValid())
336   Завершает вызов без значения
339 Вызывает Section.AddEntry(ContextWidget->CreateMediaItemsComboButton())
340 Вызывает Section.AddEntry(ContextWidget->CreateChannelsButton())
341 Вызывает ContextWidget->AddToolbarEntries(Section)
342 Вызывает Section.AddEntry(ContextWidget->CreateViewportArrangementMenu())
```

<a id="sym-455138"></a>

## SMediaProfileMediaItemDisplayBase::CreateMediaItemsComboButton

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 363 · function

```
FToolMenuEntry SMediaProfileMediaItemDisplayBase::CreateMediaItemsComboButton()
```

AST · строки 363–372

```
365 Возвращает FToolMenuEntry::InitSubMenu( TEXT("ActiveMediaItem"), TAttribute<FText>::CreateSP(this, &SMediaProfileMediaItemDisplayBase::GetActiveMediaItemLabel), TAttribute<FText>(), FNewToolMenuDelegate::CreateSP(this, &SMediaProfileMediaItemDisplayBase::GetMediaItemsDropdownContent), false, TAttribute<FSlateIcon>::CreateSP(this, &SMediaProfileMediaItemDisplayBase::GetActiveMediaItemIcon))
```

<a id="sym-455139"></a>

## SMediaProfileMediaItemDisplayBase::GetMediaItemsDropdownContent

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 375 · function

```
void SMediaProfileMediaItemDisplayBase::GetMediaItemsDropdownContent(UToolMenu * ToolMenu)
```

AST · строки 375–452

```
377 Объявляет — UMediaProfile* MediaProfile = GetMediaProfile();
379 Объявляет — FToolMenuSection& MediaSourcesSection = ToolMenu->AddSection(TEXT("MediaSourcesSection"), LOCTEXT("MediaSourcesSectionLabel", "Media Sources"));
380 Цикл — for (int32 Index = 0; Index < MediaProfile->NumMediaSources(); ++Index)
382   Объявляет — UMediaSource* MediaSource = MediaProfile->GetMediaSource(Index);
383   Объявляет — UClass* Class = MediaSource ? MediaSource->GetClass() : UMediaSource::StaticClass();
385   Объявляет — const FText MediaSourceLabel = MediaSource ? FText::FromString(MediaProfile->GetLabelForMediaSource(Index)) : LOCTEXT("NoMediaSourceLabel", "No Media Source Set");
387   Вызывает MediaSourcesSection.AddMenuEntry( FName(FString::Format(TEXT("MediaSourceEntry_{0}"), { Index })), FText::Format(LOCTEXT("MediaItemMenuEntryFormat", "{0}: {1}"), Index + 1, MediaSourceLabel), TAttribute<FText>(), MediaSource ? FSlateIconFinder::FindIconForClass(Class) : FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase<TMediaItem>::ChangeActiveMediaItem, Class, Index), FCanExecuteAction::CreateLambda([bIsMediaSourceSet = MediaSource != nullptr]() { return bIsMediaSourceSet; })))
400 Объявляет — FToolMenuSection& MediaOutputsSection = ToolMenu->AddSection(TEXT("MediaOutputsSection"), LOCTEXT("MediaOutputsSectionLabel", "Media Outputs"));
401 Цикл — for (int32 Index = 0; Index < MediaProfile->NumMediaSources(); ++Index)
403   Объявляет — UMediaOutput* MediaOutput = MediaProfile->GetMediaOutput(Index);
404   Объявляет — UClass* Class = MediaOutput ? MediaOutput->GetClass() : UMediaOutput::StaticClass();
406   Объявляет — const FText MediaOutputLabel = MediaOutput ? FText::FromString(MediaProfile->GetLabelForMediaOutput(Index)) : LOCTEXT("NoMediaOutputLabel", "No Media Output Set");
407   Вызывает MediaOutputsSection.AddMenuEntry( FName(FString::Format(TEXT("MediaOutputEntry_{0}"), { Index })), FText::Format(LOCTEXT("MediaItemMenuEntryFormat", "{0}: {1}"), Index + 1, MediaOutputLabel), TAttribute<FText>(), MediaOutput ? FSlateIconFinder::FindIconForClass(Class) : FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase<TMediaItem>::ChangeActiveMediaItem, Class, Index), FCanExecuteAction::CreateLambda([bIsMediaOutputSet = MediaOutput != nullptr]() { return bIsMediaOutputSet; })) )
421 Объявляет — FToolMenuSection& LockPanelSection = ToolMenu->AddSection(TEXT("LockPanelSection"));
422 Вызывает LockPanelSection.AddSeparator(NAME_None)
424 Объявляет — FToolMenuEntry& LockButton = LockPanelSection.AddMenuEntry( TEXT("LockDisplayButton"), LOCTEXT("LockDisplayLabel", "Lock Display"), LOCTEXT("LockDisplayTooltip", "Locks this display to the current media item"), TAttribute<FSlateIcon>::CreateSP(this, &SMediaProfileMediaItemDisplayBase::GetLockIcon), FUIAction( FExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::OnPanelLockToggled), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMediaProfileMediaItemDisplayBase::IsPanelLocked)), EUserInterfaceActionType::ToggleButton);
435 Вызывает LockButton.SetShowInToolbarTopLevel(true)
436 Записывает в LockButton.ToolBarData.ResizeParams.AllowClipping значение false
438 Объявляет — FToolMenuSection& TransformSection = ToolMenu->AddSection(TEXT("TransformSection"), LOCTEXT("TransformSectionLabel", "Transform"));
439 Вызывает TransformSection.AddEntry(CreateRotationSubmenu())
440 Вызывает TransformSection.AddEntry(CreateFlipSubmenu())
441 Вызывает TransformSection.AddMenuEntry( "ResetTransform", LOCTEXT("ResetTransformLabel", "Reset Transform"), LOCTEXT("ResetTransformToolTip", "Resets all transforms on the media item"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Undo"), FUIAction( FExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::ResetTransform), FCanExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::CanResetTransform)))
450 Объявляет — FToolMenuSection& ChannelsSection = ToolMenu->AddSection(TEXT("ChannelsSection"), LOCTEXT("ChannelsSectionLabel", "Channels"));
451 Вызывает ChannelsSection.AddEntry(CreateChannelsSubmenu(true))
```

<a id="sym-455140"></a>

## SMediaProfileMediaItemDisplayBase::GetMediaItemsDropdownContent::__anon6146793d0902

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 395 · function

```
SMediaProfileMediaItemDisplayBase::GetMediaItemsDropdownContent::__anon6146793d0902()
```

Лямбда AST · строки 395–397

```
394 Захват лямбды — [bIsMediaSourceSet = MediaSource != nullptr]
396 Возвращает bIsMediaSourceSet
```

<a id="sym-455141"></a>

## SMediaProfileMediaItemDisplayBase::GetMediaItemsDropdownContent::__anon6146793d0a02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 415 · function

```
SMediaProfileMediaItemDisplayBase::GetMediaItemsDropdownContent::__anon6146793d0a02()
```

Лямбда AST · строки 415–417

```
414 Захват лямбды — [bIsMediaOutputSet = MediaOutput != nullptr]
416 Возвращает bIsMediaOutputSet
```

<a id="sym-455142"></a>

## SMediaProfileMediaItemDisplayBase::CreateRotationSubmenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 454 · function

```
FToolMenuEntry SMediaProfileMediaItemDisplayBase::CreateRotationSubmenu()
```

AST · строки 454–496

```
456 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "Rotation", TAttribute<FText>::CreateLambda([this] { const EMediaImageRotation Rotation = GetRotation(); return FText::Format(LOCTEXT("RotationMenu_LabelFormat", "Rotation ({0})"), StaticEnum<EMediaImageRotation>()->GetDisplayNameTextByValue((int64)Rotation)); }), LOCTEXT("RotationMenu_ToolTip", "The rotation of the media item in the viewport"), FNewToolMenuDelegate::CreateLambda([this](UToolMenu* InMenu) { FToolMenuSection& RotationSubMenuSection = InMenu->AddSection("RotationSubMenuSection", LOCTEXT("RotationSubMenuSectionHeader", "Rotation")); auto CreateRotationMenuEntry = [this, &RotationSubMenuSection](EMediaImageRotation InRotation) { RotationSubMenuSection.AddMenuEntry( "", StaticEnum<EMediaImageRotation>()->GetDisplayNameTextByValue((int64)InRotation), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::SetRotation, InRotation), FCanExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::CanTransformMediaItem), FGetActionCheckState::CreateSP(this, &SMediaProfileMediaItemDisplayBase::GetRotationCheckState, InRotation) ), EUserInterfaceActionType::Check ); }; CreateRotationMenuEntry(EMediaImageRotation::CCW90); CreateRotationMenuEntry(EMediaImageRotation::None); CreateRotationMenuEntry(EMediaImageRotation::CW90); CreateRotationMenuEntry(EMediaImageRotation::CW180); }), /*bInOpenSubMenuOnClick=*/false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.RotateMode"), /*bInShouldCloseWindowAfterMenuSelection=*/false );
495 Возвращает Entry
```

<a id="sym-455143"></a>

## SMediaProfileMediaItemDisplayBase::CreateRotationSubmenu::__anon6146793d0b02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 459 · function

```
SMediaProfileMediaItemDisplayBase::CreateRotationSubmenu::__anon6146793d0b02
```

Лямбда AST · строки 459–462

```
458 Захват лямбды — [this]
460 Объявляет — const EMediaImageRotation Rotation = GetRotation();
461 Возвращает FText::Format(LOCTEXT("RotationMenu_LabelFormat", "Rotation ({0})"), StaticEnum<EMediaImageRotation>()->GetDisplayNameTextByValue((int64)Rotation))
```

<a id="sym-455144"></a>

## SMediaProfileMediaItemDisplayBase::CreateRotationSubmenu::__anon6146793d0c02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 465 · function

```
SMediaProfileMediaItemDisplayBase::CreateRotationSubmenu::__anon6146793d0c02(UToolMenu* InMenu)
```

Лямбда AST · строки 465–489

```
464 Захват лямбды — [this]
466 Объявляет — FToolMenuSection& RotationSubMenuSection = InMenu->AddSection("RotationSubMenuSection", LOCTEXT("RotationSubMenuSectionHeader", "Rotation"));
469 Объявляет — auto CreateRotationMenuEntry = [this, &RotationSubMenuSection](EMediaImageRotation InRotation) { RotationSubMenuSection.AddMenuEntry( "", StaticEnum<EMediaImageRotation>()->GetDisplayNameTextByValue((int64)InRotation), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::SetRotation, InRotation), FCanExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::CanTransformMediaItem), FGetActionCheckState::CreateSP(this, &SMediaProfileMediaItemDisplayBase::GetRotationCheckState, InRotation) ), EUserInterfaceActionType::Check ); };
485 Вызывает CreateRotationMenuEntry(EMediaImageRotation::CCW90)
486 Вызывает CreateRotationMenuEntry(EMediaImageRotation::None)
487 Вызывает CreateRotationMenuEntry(EMediaImageRotation::CW90)
488 Вызывает CreateRotationMenuEntry(EMediaImageRotation::CW180)
```

<a id="sym-455145"></a>

## SMediaProfileMediaItemDisplayBase::CreateRotationSubmenu::__anon6146793d0c02::__anon6146793d0d02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 470 · function

```
SMediaProfileMediaItemDisplayBase::CreateRotationSubmenu::__anon6146793d0c02::__anon6146793d0d02(EMediaImageRotation InRotation)
```

Лямбда AST · строки 470–483

```
469 Захват лямбды — [this, &RotationSubMenuSection]
471 Вызывает RotationSubMenuSection.AddMenuEntry( "", StaticEnum<EMediaImageRotation>()->GetDisplayNameTextByValue((int64)InRotation), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::SetRotation, InRotation), FCanExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::CanTransformMediaItem), FGetActionCheckState::CreateSP(this, &SMediaProfileMediaItemDisplayBase::GetRotationCheckState, InRotation) ), EUserInterfaceActionType::Check )
```

<a id="sym-455146"></a>

## SMediaProfileMediaItemDisplayBase::CreateFlipSubmenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 498 · function

```
FToolMenuEntry SMediaProfileMediaItemDisplayBase::CreateFlipSubmenu()
```

AST · строки 498–563

```
500 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "Flip", TAttribute<FText>::CreateLambda([this] { bool bFlipHorizontal, bFlipVertical; GetFlipState(bFlipHorizontal, bFlipVertical); FText FlipText = LOCTEXT("FlipNone", "None"); if (bFlipHorizontal) { if (bFlipVertical) { FlipText = LOCTEXT("FlipBoth", "Both"); } else { FlipText = LOCTEXT("FlipHorizontal", "Horizontal"); } } else if (bFlipVertical) { FlipText = LOCTEXT("FlipVertical", "Vertical"); } return FText::Format(LOCTEXT("FlipMenu_LabelFormat", "Flip ({0})"), FlipText); }), LOCTEXT("FlipMenu_ToolTip", "The horizontal and vertical flip of the media item in the viewport"), FNewToolMenuDelegate::CreateLambda([this](UToolMenu* InMenu) { FToolMenuSection& FlipSubMenuSection = InMenu->AddSection("FlipSubMenuSection", LOCTEXT("FlipSubMenuSectionHeader", "Flip")); FlipSubMenuSection.AddMenuEntry( "FlipHorizontal", LOCTEXT("FlipHorizontalEntry", "Flip Horizontal"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FlipHorizontal"), FUIAction( FExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::ToggleFlipHorizontal), FCanExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::CanTransformMediaItem), FGetActionCheckState::CreateSP(this, &SMediaProfileMediaItemDisplayBase::GetFlipHorizontalCheckState) ), EUserInterfaceActionType::Check ); FlipSubMenuSection.AddMenuEntry( "FlipVertical", LOCTEXT("FlipVerticalEntry", "Flip Vertical"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FlipVertical"), FUIAction( FExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::ToggleFlipVertical), FCanExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::CanTransformMediaItem), FGetActionCheckState::CreateSP(this, &SMediaProfileMediaItemDisplayBase::GetFlipVerticalCheckState) ), EUserInterfaceActionType::Check ); }), /*bInOpenSubMenuOnClick=*/false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FlipVertical"), /*bInShouldCloseWindowAfterMenuSelection=*/false );
562 Возвращает Entry
```

<a id="sym-455147"></a>

## SMediaProfileMediaItemDisplayBase::CreateFlipSubmenu::__anon6146793d0e02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 503 · function

```
SMediaProfileMediaItemDisplayBase::CreateFlipSubmenu::__anon6146793d0e02
```

Лямбда AST · строки 503–524

```
502 Захват лямбды — [this]
504 Объявляет — bool bFlipHorizontal, bFlipVertical;
505 Вызывает GetFlipState(bFlipHorizontal, bFlipVertical)
506 Объявляет — FText FlipText = LOCTEXT("FlipNone", "None");
507 Если (bFlipHorizontal)
509   Если (bFlipVertical)
511     Записывает в FlipText значение LOCTEXT("FlipBoth", "Both")
513   Иначе
515     Записывает в FlipText значение LOCTEXT("FlipHorizontal", "Horizontal")
518 Иначе
518   Если (bFlipVertical)
520     Записывает в FlipText значение LOCTEXT("FlipVertical", "Vertical")
523 Возвращает FText::Format(LOCTEXT("FlipMenu_LabelFormat", "Flip ({0})"), FlipText)
```

<a id="sym-455148"></a>

## SMediaProfileMediaItemDisplayBase::CreateFlipSubmenu::__anon6146793d0f02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 527 · function

```
SMediaProfileMediaItemDisplayBase::CreateFlipSubmenu::__anon6146793d0f02(UToolMenu* InMenu)
```

Лямбда AST · строки 527–556

```
526 Захват лямбды — [this]
528 Объявляет — FToolMenuSection& FlipSubMenuSection = InMenu->AddSection("FlipSubMenuSection", LOCTEXT("FlipSubMenuSectionHeader", "Flip"));
531 Вызывает FlipSubMenuSection.AddMenuEntry( "FlipHorizontal", LOCTEXT("FlipHorizontalEntry", "Flip Horizontal"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FlipHorizontal"), FUIAction( FExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::ToggleFlipHorizontal), FCanExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::CanTransformMediaItem), FGetActionCheckState::CreateSP(this, &SMediaProfileMediaItemDisplayBase::GetFlipHorizontalCheckState) ), EUserInterfaceActionType::Check )
544 Вызывает FlipSubMenuSection.AddMenuEntry( "FlipVertical", LOCTEXT("FlipVerticalEntry", "Flip Vertical"), FText::GetEmpty(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FlipVertical"), FUIAction( FExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::ToggleFlipVertical), FCanExecuteAction::CreateSP(this, &SMediaProfileMediaItemDisplayBase::CanTransformMediaItem), FGetActionCheckState::CreateSP(this, &SMediaProfileMediaItemDisplayBase::GetFlipVerticalCheckState) ), EUserInterfaceActionType::Check )
```

<a id="sym-455149"></a>

## SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 565 · function

```
FToolMenuEntry SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu(bool bUseFullLabel)
```

AST · строки 565–684

```
567 Объявляет — static FText ChannelLabels[] = { LOCTEXT("ChannelRGB_Label", "RGB"), LOCTEXT("ChannelRed_Label", "Red"), LOCTEXT("ChannelGreen_Label", "Green"), LOCTEXT("ChannelBlue_Label", "Blue"), LOCTEXT("ChannelAlpha_Label", "Alpha") };
576 Объявляет — static FName ChannelIcons[] = { "EditorViewport.AllChannelsMask", "EditorViewport.RedChannelMask", "EditorViewport.GreenChannelMask", "EditorViewport.BlueChannelMask", "EditorViewport.AlphaChannelMask" };
585 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "Channels", TAttribute<FText>::CreateLambda([this, bUseFullLabel] { const int8 ChannelMaskIndex = (int8)GetChannelMask(); return bUseFullLabel ? FText::Format(LOCTEXT("ChannelsMenu_LabelFormat", "Channels ({0})"), ChannelLabels[ChannelMaskIndex + 1]) : ChannelLabels[ChannelMaskIndex + 1]; }), LOCTEXT("ChannelsMenu_ToolTip", "Display specific color channels in this media source/output"), FNewToolMenuDelegate::CreateLambda([this](UToolMenu* InMenu) { FToolMenuSection& ChannelsSubMenuSection = InMenu->AddSection("ChannelsSubMenuSection", LOCTEXT("ChannelsSubMenuSectionHeader", "Channels")); ChannelsSubMenuSection.AddMenuEntry(FEditorViewportCommands::Get().AllChannelsMask); ChannelsSubMenuSection.AddMenuEntry(FEditorViewportCommands::Get().RedChannelMask); ChannelsSubMenuSection.AddMenuEntry(FEditorViewportCommands::Get().GreenChannelMask); ChannelsSubMenuSection.AddMenuEntry(FEditorViewportCommands::Get().BlueChannelMask); ChannelsSubMenuSection.AddMenuEntry(FEditorViewportCommands::Get().AlphaChannelMask); FToolMenuSection& OptionsSubMenuSection = InMenu->AddSection("OptionsSubMenuSection", LOCTEXT("OptionsSubMenuSectionHeader", "Options")); OptionsSubMenuSection.AddMenuEntry( "ShowChannelsInViewportToolbar", LOCTEXT("ShowChannelsInToolbarLabel", "Show Channels in Viewport Toolbar"), LOCTEXT("ShowChannelsInToolbarToolTip", "Show the channel selector in the viewport toolbar"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (UMediaProfileEditorUserSettings* UserSettings = GetMutableDefault<UMediaProfileEditorUserSettings>()) { UserSettings->bShowChannelsInViewportToolbar = !UserSettings->bShowChannelsInViewportToolbar; } }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([]() { return GetDefault<UMediaProfileEditorUserSettings>()->bShowChannelsInViewportToolbar ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), EUserInterfaceActionType::ToggleButton ); FToolMenuEntry& InvertAlphaEntry = OptionsSubMenuSection.AddMenuEntry( "InvertAlpha", LOCTEXT("InvertAlphaLabel", "View Alpha as Inverted"), LOCTEXT("InvertAlphaToolTip", "Invert the alpha value displayed when viewing the alpha channel"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { SetInvertAlphaChannelMask(!GetInvertAlphaChannelMask()); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this] { return GetInvertAlphaChannelMask() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), EUserInterfaceActionType::ToggleButton ); InvertAlphaEntry.Visibility = TAttribute<bool>::CreateSP(this, &SMediaProfileMediaItemDisplayBase::CanInvertAlphaChannelMask); FToolMenuEntry& AlphaCheckerboardEntry = OptionsSubMenuSection.AddMenuEntry( "VisualizeAlphaWithCheckerboard", LOCTEXT("VisualizeWithCheckerboardLabel", "Visualize Alpha with Checkerboard"), LOCTEXT("VisualizeWithCheckerboardToolTip", "Displays a checkerboard underneath the viewport to help visualize the alpha channel"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { SetDrawAlphaBlendedCheckerboard(!GetDrawAlphaBlendedCheckerboard()); }), FCanExecuteAction::CreateLambda([this] { return IsDrawAlphaBlendedCheckerboardEnabled(); }), FGetActionCheckState::CreateLambda([this] { return GetDrawAlphaBlendedCheckerboard() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), EUserInterfaceActionType::ToggleButton ); AlphaCheckerboardEntry.Visibility = TAttribute<bool>::CreateSP(this, &SMediaProfileMediaItemDisplayBase::CanShowAlphaCheckerboard); }), /*bInOpenSubMenuOnClick=*/false, TAttribute<FSlateIcon>::CreateLambda( [this] { const int8 ChannelMaskIndex = (int8)GetChannelMask(); return FSlateIcon(FAppStyle::GetAppStyleSetName(), ChannelIcons[ChannelMaskIndex + 1]); }) );
683 Возвращает Entry
```

<a id="sym-455150"></a>

## SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu::__anon6146793d1002

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 588 · function

```
SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu::__anon6146793d1002
```

Лямбда AST · строки 588–593

```
587 Захват лямбды — [this, bUseFullLabel]
589 Объявляет — const int8 ChannelMaskIndex = (int8)GetChannelMask();
590 Возвращает bUseFullLabel ? FText::Format(LOCTEXT("ChannelsMenu_LabelFormat", "Channels ({0})"), ChannelLabels[ChannelMaskIndex + 1]) : ChannelLabels[ChannelMaskIndex + 1]
```

<a id="sym-455151"></a>

## SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu::__anon6146793d1102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 596 · function

```
SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu::__anon6146793d1102(UToolMenu* InMenu)
```

Лямбда AST · строки 596–673

```
595 Захват лямбды — [this]
597 Объявляет — FToolMenuSection& ChannelsSubMenuSection = InMenu->AddSection("ChannelsSubMenuSection", LOCTEXT("ChannelsSubMenuSectionHeader", "Channels"));
600 Вызывает ChannelsSubMenuSection.AddMenuEntry(FEditorViewportCommands::Get().AllChannelsMask)
601 Вызывает ChannelsSubMenuSection.AddMenuEntry(FEditorViewportCommands::Get().RedChannelMask)
602 Вызывает ChannelsSubMenuSection.AddMenuEntry(FEditorViewportCommands::Get().GreenChannelMask)
603 Вызывает ChannelsSubMenuSection.AddMenuEntry(FEditorViewportCommands::Get().BlueChannelMask)
604 Вызывает ChannelsSubMenuSection.AddMenuEntry(FEditorViewportCommands::Get().AlphaChannelMask)
606 Объявляет — FToolMenuSection& OptionsSubMenuSection = InMenu->AddSection("OptionsSubMenuSection", LOCTEXT("OptionsSubMenuSectionHeader", "Options"));
609 Вызывает OptionsSubMenuSection.AddMenuEntry( "ShowChannelsInViewportToolbar", LOCTEXT("ShowChannelsInToolbarLabel", "Show Channels in Viewport Toolbar"), LOCTEXT("ShowChannelsInToolbarToolTip", "Show the channel selector in the viewport toolbar"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([]() { if (UMediaProfileEditorUserSettings* UserSettings = GetMutableDefault<UMediaProfileEditorUserSettings>()) { UserSettings->bShowChannelsInViewportToolbar = !UserSettings->bShowChannelsInViewportToolbar; } }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([]() { return GetDefault<UMediaProfileEditorUserSettings>()->bShowChannelsInViewportToolbar ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), EUserInterfaceActionType::ToggleButton )
631 Объявляет — FToolMenuEntry& InvertAlphaEntry = OptionsSubMenuSection.AddMenuEntry( "InvertAlpha", LOCTEXT("InvertAlphaLabel", "View Alpha as Inverted"), LOCTEXT("InvertAlphaToolTip", "Invert the alpha value displayed when viewing the alpha channel"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { SetInvertAlphaChannelMask(!GetInvertAlphaChannelMask()); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this] { return GetInvertAlphaChannelMask() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), EUserInterfaceActionType::ToggleButton );
649 Записывает в InvertAlphaEntry.Visibility значение TAttribute<bool>::CreateSP(this, &SMediaProfileMediaItemDisplayBase::CanInvertAlphaChannelMask)
651 Объявляет — FToolMenuEntry& AlphaCheckerboardEntry = OptionsSubMenuSection.AddMenuEntry( "VisualizeAlphaWithCheckerboard", LOCTEXT("VisualizeWithCheckerboardLabel", "Visualize Alpha with Checkerboard"), LOCTEXT("VisualizeWithCheckerboardToolTip", "Displays a checkerboard underneath the viewport to help visualize the alpha channel"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { SetDrawAlphaBlendedCheckerboard(!GetDrawAlphaBlendedCheckerboard()); }), FCanExecuteAction::CreateLambda([this] { return IsDrawAlphaBlendedCheckerboardEnabled(); }), FGetActionCheckState::CreateLambda([this] { return GetDrawAlphaBlendedCheckerboard() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), EUserInterfaceActionType::ToggleButton );
672 Записывает в AlphaCheckerboardEntry.Visibility значение TAttribute<bool>::CreateSP(this, &SMediaProfileMediaItemDisplayBase::CanShowAlphaCheckerboard)
```

<a id="sym-455152"></a>

## SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu::__anon6146793d1102::__anon6146793d1202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 616 · function

```
SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu::__anon6146793d1102::__anon6146793d1202()
```

Лямбда AST · строки 616–621

```
615 Захват лямбды — []
617 Если (UMediaProfileEditorUserSettings* UserSettings = GetMutableDefault<UMediaProfileEditorUserSettings>())
619   Записывает в UserSettings->bShowChannelsInViewportToolbar значение !UserSettings->bShowChannelsInViewportToolbar
```

<a id="sym-455153"></a>

## SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu::__anon6146793d1102::__anon6146793d1302

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 624 · function

```
SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu::__anon6146793d1102::__anon6146793d1302()
```

Лямбда AST · строки 624–626

```
623 Захват лямбды — []
625 Возвращает GetDefault<UMediaProfileEditorUserSettings>()->bShowChannelsInViewportToolbar ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-455154"></a>

## SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu::__anon6146793d1102::__anon6146793d1402

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 638 · function

```
SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu::__anon6146793d1102::__anon6146793d1402
```

Лямбда AST · строки 638–640

```
637 Захват лямбды — [this]
639 Вызывает SetInvertAlphaChannelMask(!GetInvertAlphaChannelMask())
```

<a id="sym-455155"></a>

## SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu::__anon6146793d1102::__anon6146793d1502

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 643 · function

```
SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu::__anon6146793d1102::__anon6146793d1502
```

Лямбда AST · строки 643–645

```
642 Захват лямбды — [this]
644 Возвращает GetInvertAlphaChannelMask() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-455156"></a>

## SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu::__anon6146793d1102::__anon6146793d1602

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 658 · function

```
SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu::__anon6146793d1102::__anon6146793d1602
```

Лямбда AST · строки 658–660

```
657 Захват лямбды — [this]
659 Вызывает SetDrawAlphaBlendedCheckerboard(!GetDrawAlphaBlendedCheckerboard())
```

<a id="sym-455157"></a>

## SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu::__anon6146793d1102::__anon6146793d1702

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 662 · function

```
SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu::__anon6146793d1102::__anon6146793d1702
```

Лямбда AST · строки 662–664

```
661 Захват лямбды — [this]
663 Возвращает IsDrawAlphaBlendedCheckerboardEnabled()
```

<a id="sym-455158"></a>

## SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu::__anon6146793d1102::__anon6146793d1802

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 666 · function

```
SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu::__anon6146793d1102::__anon6146793d1802
```

Лямбда AST · строки 666–668

```
665 Захват лямбды — [this]
667 Возвращает GetDrawAlphaBlendedCheckerboard() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-455159"></a>

## SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu::__anon6146793d1902

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 677 · function

```
SMediaProfileMediaItemDisplayBase::CreateChannelsSubmenu::__anon6146793d1902
```

Лямбда AST · строки 677–680

```
676 Захват лямбды — [this]
678 Объявляет — const int8 ChannelMaskIndex = (int8)GetChannelMask();
679 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), ChannelIcons[ChannelMaskIndex + 1])
```

<a id="sym-455160"></a>

## SMediaProfileMediaItemDisplayBase::CreateChannelsButton

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 686 · function

```
FToolMenuEntry SMediaProfileMediaItemDisplayBase::CreateChannelsButton()
```

AST · строки 686–708

```
688 Возвращает FToolMenuEntry::InitDynamicEntry( "Channels", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& InDynamicSection) -> void { if (UMediaProfileMediaItemDisplayContext* Context = InDynamicSection.FindContext<UMediaProfileMediaItemDisplayContext>()) { TSharedPtr<SMediaProfileMediaItemDisplayBase<TMediaItem>> ContextWidget = Context->GetDisplayWidget<SMediaProfileMediaItemDisplayBase<TMediaItem>>(); constexpr bool bUseFullLabel = false; FToolMenuEntry& Entry = InDynamicSection.AddEntry(ContextWidget->CreateChannelsSubmenu(false)); Entry.Visibility = TAttribute<bool>::CreateLambda([] { return GetDefault<UMediaProfileEditorUserSettings>()->bShowChannelsInViewportToolbar; }); Entry.ToolBarData.ResizeParams.ClippingPriority = 800; } } ) )
```

<a id="sym-455161"></a>

## SMediaProfileMediaItemDisplayBase::CreateChannelsButton::__anon6146793d1a02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 692 · function

```
void SMediaProfileMediaItemDisplayBase::CreateChannelsButton::__anon6146793d1a02(FToolMenuSection& InDynamicSection)
```

Лямбда AST · строки 692–705

```
691 Захват лямбды — []
693 Если (UMediaProfileMediaItemDisplayContext* Context = InDynamicSection.FindContext<UMediaProfileMediaItemDisplayContext>())
695   Объявляет — TSharedPtr<SMediaProfileMediaItemDisplayBase<TMediaItem>> ContextWidget = Context->GetDisplayWidget<SMediaProfileMediaItemDisplayBase<TMediaItem>>();
697   Объявляет — constexpr bool bUseFullLabel = false;
698   Объявляет — FToolMenuEntry& Entry = InDynamicSection.AddEntry(ContextWidget->CreateChannelsSubmenu(false));
699   Записывает в Entry.Visibility значение TAttribute<bool>::CreateLambda([] { return GetDefault<UMediaProfileEditorUserSettings>()->bShowChannelsInViewportToolbar; })
703   Записывает в Entry.ToolBarData.ResizeParams.ClippingPriority значение 800
```

<a id="sym-455162"></a>

## SMediaProfileMediaItemDisplayBase::CreateChannelsButton::__anon6146793d1a02::__anon6146793d1b02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 700 · function

```
SMediaProfileMediaItemDisplayBase::CreateChannelsButton::__anon6146793d1a02::__anon6146793d1b02
```

Лямбда AST · строки 700–702

```
699 Захват лямбды — []
701 Возвращает GetDefault<UMediaProfileEditorUserSettings>()->bShowChannelsInViewportToolbar
```

<a id="sym-455163"></a>

## SMediaProfileMediaItemDisplayBase::CreateViewportArrangementMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 711 · function

```
FToolMenuEntry SMediaProfileMediaItemDisplayBase::CreateViewportArrangementMenu()
```

AST · строки 711–786

```
713 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "ViewportArrangementMenu", LOCTEXT("ViewportDropdownLabel", "..."), LOCTEXT("ViewportArrangementTooltip", "Viewport arrangements"), FNewToolMenuDelegate::CreateLambda([this](UToolMenu* Submenu) { TSharedPtr<SMediaProfileViewport> PinnedOwningViewport = OwningViewport.Pin(); if (!PinnedOwningViewport) { return; } auto AddLayoutSectionFn = [Submenu, CommandList = PinnedOwningViewport->GetCommandList()](const FName& SectionName, const FText& SectionLabel, const TArray<TSharedPtr<FUICommandInfo>>& Commands) { FToolMenuSection& Section = Submenu->AddSection(SectionName, SectionLabel); FSlimHorizontalToolBarBuilder ToolbarBuilder(CommandList, FMultiBoxCustomization::None); ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed); ToolbarBuilder.SetStyle(&FAppStyle::Get(), "ViewportLayoutToolbar"); for (const TSharedPtr<FUICommandInfo>& Command : Commands) { ToolbarBuilder.AddToolBarButton(Command); } TSharedRef<SWidget> Widget = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ ToolbarBuilder.MakeWidget() ] +SHorizontalBox::Slot() .FillWidth(1) [ SNullWidget::NullWidget ]; const FText Label = FText::GetEmpty(); constexpr bool bNoIndent = true; Section.AddEntry(FToolMenuEntry::InitWidget(SectionName, Widget, Label, bNoIndent)); }; FLevelViewportCommands& Commands = FLevelViewportCommands::Get(); AddLayoutSectionFn(TEXT("ViewportOnePaneConfigs"), LOCTEXT("OnePaneConfigHeader", "One Pane"), { Commands.ViewportConfig_OnePane }); AddLayoutSectionFn(TEXT("ViewportTwoPaneConfigs"), LOCTEXT("TwoPaneConfigHeader", "Two Panes"), { Commands.ViewportConfig_TwoPanesH, Commands.ViewportConfig_TwoPanesV }); AddLayoutSectionFn(TEXT("ViewportThreePaneConfigs"), LOCTEXT("ThreePaneConfigHeader", "Three Panes"), { Commands.ViewportConfig_ThreePanesLeft, Commands.ViewportConfig_ThreePanesRight, Commands.ViewportConfig_ThreePanesTop, Commands.ViewportConfig_ThreePanesBottom}); AddLayoutSectionFn(TEXT("ViewportFourPaneConfigs"), LOCTEXT("FourPaneConfigHeader", "Four Panes"), { Commands.ViewportConfig_FourPanes2x2, Commands.ViewportConfig_FourPanesLeft, Commands.ViewportConfig_FourPanesRight, Commands.ViewportConfig_FourPanesTop, Commands.ViewportConfig_FourPanesBottom}); FToolMenuSection& MaximizeSection = Submenu->FindOrAddSection("MaximizeSection"); MaximizeSection.AddSeparator("MaximizeSeparator"); MaximizeSection.AddEntry(FToolMenuEntry::InitMenuEntry(FLevelViewportCommands::Get().ToggleImmersive)); MaximizeSection.AddEntry(CreateMaximizeViewportButton()); }));
780 Записывает в Entry.StyleNameOverride значение FName("ViewportToolbarViewportSizingSubmenu")
781 Записывает в Entry.InsertPosition.Position значение EToolMenuInsertType::Last
782 Записывает в Entry.ToolBarData.LabelOverride значение FText()
783 Записывает в Entry.ToolBarData.ResizeParams.AllowClipping значение false
785 Возвращает Entry
```

<a id="sym-455164"></a>

## SMediaProfileMediaItemDisplayBase::CreateViewportArrangementMenu::__anon6146793d1c02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 718 · function

```
SMediaProfileMediaItemDisplayBase::CreateViewportArrangementMenu::__anon6146793d1c02(UToolMenu* Submenu)
```

Лямбда AST · строки 718–778

```
717 Захват лямбды — [this]
719 Объявляет — TSharedPtr<SMediaProfileViewport> PinnedOwningViewport = OwningViewport.Pin();
720 Если (!PinnedOwningViewport)
722   Завершает вызов без значения
725 Объявляет — auto AddLayoutSectionFn = [Submenu, CommandList = PinnedOwningViewport->GetCommandList()](const FName& SectionName, const FText& SectionLabel, const TArray<TSharedPtr<FUICommandInfo>>& Commands) { FToolMenuSection& Section = Submenu->AddSection(SectionName, SectionLabel); FSlimHorizontalToolBarBuilder ToolbarBuilder(CommandList, FMultiBoxCustomization::None); ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed); ToolbarBuilder.SetStyle(&FAppStyle::Get(), "ViewportLayoutToolbar"); for (const TSharedPtr<FUICommandInfo>& Command : Commands) { ToolbarBuilder.AddToolBarButton(Command); } TSharedRef<SWidget> Widget = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ ToolbarBuilder.MakeWidget() ] +SHorizontalBox::Slot() .FillWidth(1) [ SNullWidget::NullWidget ]; const FText Label = FText::GetEmpty(); constexpr bool bNoIndent = true; Section.AddEntry(FToolMenuEntry::InitWidget(SectionName, Widget, Label, bNoIndent)); };
756 Объявляет — FLevelViewportCommands& Commands = FLevelViewportCommands::Get();
758 Вызывает AddLayoutSectionFn(TEXT("ViewportOnePaneConfigs"), LOCTEXT("OnePaneConfigHeader", "One Pane"), { Commands.ViewportConfig_OnePane })
759 Вызывает AddLayoutSectionFn(TEXT("ViewportTwoPaneConfigs"), LOCTEXT("TwoPaneConfigHeader", "Two Panes"), { Commands.ViewportConfig_TwoPanesH, Commands.ViewportConfig_TwoPanesV })
760 Вызывает AddLayoutSectionFn(TEXT("ViewportThreePaneConfigs"), LOCTEXT("ThreePaneConfigHeader", "Three Panes"), { Commands.ViewportConfig_ThreePanesLeft, Commands.ViewportConfig_ThreePanesRight, Commands.ViewportConfig_ThreePanesTop, Commands.ViewportConfig_ThreePanesBottom})
765 Вызывает AddLayoutSectionFn(TEXT("ViewportFourPaneConfigs"), LOCTEXT("FourPaneConfigHeader", "Four Panes"), { Commands.ViewportConfig_FourPanes2x2, Commands.ViewportConfig_FourPanesLeft, Commands.ViewportConfig_FourPanesRight, Commands.ViewportConfig_FourPanesTop, Commands.ViewportConfig_FourPanesBottom})
773 Объявляет — FToolMenuSection& MaximizeSection = Submenu->FindOrAddSection("MaximizeSection");
775 Вызывает MaximizeSection.AddSeparator("MaximizeSeparator")
776 Вызывает MaximizeSection.AddEntry(FToolMenuEntry::InitMenuEntry(FLevelViewportCommands::Get().ToggleImmersive))
777 Вызывает MaximizeSection.AddEntry(CreateMaximizeViewportButton())
```

<a id="sym-455165"></a>

## SMediaProfileMediaItemDisplayBase::CreateViewportArrangementMenu::__anon6146793d1c02::__anon6146793d1d02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 726 · function

```
SMediaProfileMediaItemDisplayBase::CreateViewportArrangementMenu::__anon6146793d1c02::__anon6146793d1d02(const FName& SectionName, const FText& SectionLabel, const TArray<TSharedPtr<FUICommandInfo>>& Commands)
```

Лямбда AST · строки 726–754

```
725 Захват лямбды — [Submenu, CommandList = PinnedOwningViewport->GetCommandList()]
727 Объявляет — FToolMenuSection& Section = Submenu->AddSection(SectionName, SectionLabel);
729 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(CommandList, FMultiBoxCustomization::None);
730 Вызывает ToolbarBuilder.SetLabelVisibility(EVisibility::Collapsed)
731 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), "ViewportLayoutToolbar")
733 Перебор — for (const TSharedPtr<FUICommandInfo>& Command : Commands)
735   Вызывает ToolbarBuilder.AddToolBarButton(Command)
738 Объявляет — TSharedRef<SWidget> Widget = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ ToolbarBuilder.MakeWidget() ] +SHorizontalBox::Slot() .FillWidth(1) [ SNullWidget::NullWidget ];
751 Объявляет — const FText Label = FText::GetEmpty();
752 Объявляет — constexpr bool bNoIndent = true;
753 Вызывает Section.AddEntry(FToolMenuEntry::InitWidget(SectionName, Widget, Label, bNoIndent))
```

<a id="sym-455166"></a>

## SMediaProfileMediaItemDisplayBase::CreateMaximizeViewportButton

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 789 · function

```
FToolMenuEntry SMediaProfileMediaItemDisplayBase::CreateMaximizeViewportButton()
```

AST · строки 789–817

```
791 Объявляет — FToolMenuEntry MaximizeRestoreEntry = FToolMenuEntry::InitMenuEntry(FLevelViewportCommands::Get().ToggleMaximize, TAttribute<FText>::CreateLambda([this]() { return IsMaximized() ? LOCTEXT("MaximizeRestoreLabel_Restore", "Restore All Viewports") : LOCTEXT("MaximizeRestoreLabel_Maximize", "Maximize Viewport"); }), TAttribute<FText>::CreateLambda([this]() { return IsMaximized() ? LOCTEXT("MaximizeRestoreTooltip_Restore", "Restores the layout to show all viewports") : LOCTEXT("MaximizeRestoreTooltip_Maximize", "Maximizes this viewport"); }), TAttribute<FSlateIcon>::CreateLambda([this]() { return IsMaximized() ? FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewportToolBar.Maximize.Checked") : FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewportToolBar.Maximize.Normal"); }) );
812 Вызывает MaximizeRestoreEntry.SetShowInToolbarTopLevel(true)
813 Записывает в MaximizeRestoreEntry.ToolBarData.ResizeParams.AllowClipping значение false
814 Записывает в MaximizeRestoreEntry.StyleNameOverride значение FName("ViewportToolbarViewportSizingSubmenu")
816 Возвращает MaximizeRestoreEntry
```

<a id="sym-455167"></a>

## SMediaProfileMediaItemDisplayBase::CreateMaximizeViewportButton::__anon6146793d1e02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 793 · function

```
SMediaProfileMediaItemDisplayBase::CreateMaximizeViewportButton::__anon6146793d1e02()
```

Лямбда AST · строки 793–797

```
792 Захват лямбды — [this]
794 Возвращает IsMaximized() ? LOCTEXT("MaximizeRestoreLabel_Restore", "Restore All Viewports") : LOCTEXT("MaximizeRestoreLabel_Maximize", "Maximize Viewport")
```

<a id="sym-455168"></a>

## SMediaProfileMediaItemDisplayBase::CreateMaximizeViewportButton::__anon6146793d1f02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 799 · function

```
SMediaProfileMediaItemDisplayBase::CreateMaximizeViewportButton::__anon6146793d1f02()
```

Лямбда AST · строки 799–803

```
798 Захват лямбды — [this]
800 Возвращает IsMaximized() ? LOCTEXT("MaximizeRestoreTooltip_Restore", "Restores the layout to show all viewports") : LOCTEXT("MaximizeRestoreTooltip_Maximize", "Maximizes this viewport")
```

<a id="sym-455169"></a>

## SMediaProfileMediaItemDisplayBase::CreateMaximizeViewportButton::__anon6146793d2002

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 805 · function

```
SMediaProfileMediaItemDisplayBase::CreateMaximizeViewportButton::__anon6146793d2002()
```

Лямбда AST · строки 805–809

```
804 Захват лямбды — [this]
806 Возвращает IsMaximized() ? FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewportToolBar.Maximize.Checked") : FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewportToolBar.Maximize.Normal")
```

<a id="sym-455170"></a>

## SMediaProfileMediaItemDisplayBase::CreateSettingsMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 819 · function

```
FToolMenuEntry SMediaProfileMediaItemDisplayBase::CreateSettingsMenu()
```

AST · строки 819–885

```
821 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "SettingsMenu", TAttribute<FText>(), TAttribute<FText>(), FNewToolMenuDelegate::CreateLambda([this](UToolMenu* Submenu) { FToolMenuSection& TimecodeGenlockSection = Submenu->AddSection("TimecodeGenlockSettingsSection", LOCTEXT("TimecodeGenlockSettingsSectionLabel", "Timecode & Genlock")); TimecodeGenlockSection.AddMenuEntry( "ShowTimecodeInToolbar", LOCTEXT("ShowTimecodeInToolbarLabel", "Show Timecode in Viewport Toolbar"), LOCTEXT("ShowTimecodeInToolbarTooltip", "Whether to show the timecode in the viewport toolbar"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([] { if (UMediaProfileEditorUserSettings* UserSettings = GetMutableDefault<UMediaProfileEditorUserSettings>()) { UserSettings->bShowTimecodeInViewportToolbar = !UserSettings->bShowTimecodeInViewportToolbar; UserSettings->SaveConfig(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([] { if (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>()) { return UserSettings->bShowTimecodeInViewportToolbar; } return true; })), EUserInterfaceActionType::ToggleButton); TimecodeGenlockSection.AddMenuEntry( "ShowGenlockInToolbar", LOCTEXT("ShowGenlockInToolbarLabel", "Show Genlock in Viewport Toolbar"), LOCTEXT("ShowGenlockInToolbarTooltip", "Whether to show the genlock status in the viewport toolbar"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([] { if (UMediaProfileEditorUserSettings* UserSettings = GetMutableDefault<UMediaProfileEditorUserSettings>()) { UserSettings->bShowGenlockInViewportToolbar = !UserSettings->bShowGenlockInViewportToolbar; UserSettings->SaveConfig(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([] { if (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>()) { return UserSettings->bShowGenlockInViewportToolbar; } return true; })), EUserInterfaceActionType::ToggleButton); }), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.GameSettings") );
884 Возвращает Entry
```

<a id="sym-455171"></a>

## SMediaProfileMediaItemDisplayBase::CreateSettingsMenu::__anon6146793d2102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 826 · function

```
SMediaProfileMediaItemDisplayBase::CreateSettingsMenu::__anon6146793d2102(UToolMenu* Submenu)
```

Лямбда AST · строки 826–879

```
825 Захват лямбды — [this]
827 Объявляет — FToolMenuSection& TimecodeGenlockSection = Submenu->AddSection("TimecodeGenlockSettingsSection", LOCTEXT("TimecodeGenlockSettingsSectionLabel", "Timecode & Genlock"));
828 Вызывает TimecodeGenlockSection.AddMenuEntry( "ShowTimecodeInToolbar", LOCTEXT("ShowTimecodeInToolbarLabel", "Show Timecode in Viewport Toolbar"), LOCTEXT("ShowTimecodeInToolbarTooltip", "Whether to show the timecode in the viewport toolbar"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([] { if (UMediaProfileEditorUserSettings* UserSettings = GetMutableDefault<UMediaProfileEditorUserSettings>()) { UserSettings->bShowTimecodeInViewportToolbar = !UserSettings->bShowTimecodeInViewportToolbar; UserSettings->SaveConfig(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([] { if (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>()) { return UserSettings->bShowTimecodeInViewportToolbar; } return true; })), EUserInterfaceActionType::ToggleButton)
854 Вызывает TimecodeGenlockSection.AddMenuEntry( "ShowGenlockInToolbar", LOCTEXT("ShowGenlockInToolbarLabel", "Show Genlock in Viewport Toolbar"), LOCTEXT("ShowGenlockInToolbarTooltip", "Whether to show the genlock status in the viewport toolbar"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([] { if (UMediaProfileEditorUserSettings* UserSettings = GetMutableDefault<UMediaProfileEditorUserSettings>()) { UserSettings->bShowGenlockInViewportToolbar = !UserSettings->bShowGenlockInViewportToolbar; UserSettings->SaveConfig(); } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([] { if (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>()) { return UserSettings->bShowGenlockInViewportToolbar; } return true; })), EUserInterfaceActionType::ToggleButton)
```

<a id="sym-455172"></a>

## SMediaProfileMediaItemDisplayBase::CreateSettingsMenu::__anon6146793d2102::__anon6146793d2202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 835 · function

```
SMediaProfileMediaItemDisplayBase::CreateSettingsMenu::__anon6146793d2102::__anon6146793d2202
```

Лямбда AST · строки 835–841

```
834 Захват лямбды — []
836 Если (UMediaProfileEditorUserSettings* UserSettings = GetMutableDefault<UMediaProfileEditorUserSettings>())
838   Записывает в UserSettings->bShowTimecodeInViewportToolbar значение !UserSettings->bShowTimecodeInViewportToolbar
839   Вызывает UserSettings->SaveConfig()
```

<a id="sym-455173"></a>

## SMediaProfileMediaItemDisplayBase::CreateSettingsMenu::__anon6146793d2102::__anon6146793d2302

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 844 · function

```
SMediaProfileMediaItemDisplayBase::CreateSettingsMenu::__anon6146793d2102::__anon6146793d2302
```

Лямбда AST · строки 844–851

```
843 Захват лямбды — []
845 Если (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>())
847   Возвращает UserSettings->bShowTimecodeInViewportToolbar
850 Возвращает true
```

<a id="sym-455174"></a>

## SMediaProfileMediaItemDisplayBase::CreateSettingsMenu::__anon6146793d2102::__anon6146793d2402

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 861 · function

```
SMediaProfileMediaItemDisplayBase::CreateSettingsMenu::__anon6146793d2102::__anon6146793d2402
```

Лямбда AST · строки 861–867

```
860 Захват лямбды — []
862 Если (UMediaProfileEditorUserSettings* UserSettings = GetMutableDefault<UMediaProfileEditorUserSettings>())
864   Записывает в UserSettings->bShowGenlockInViewportToolbar значение !UserSettings->bShowGenlockInViewportToolbar
865   Вызывает UserSettings->SaveConfig()
```

<a id="sym-455175"></a>

## SMediaProfileMediaItemDisplayBase::CreateSettingsMenu::__anon6146793d2102::__anon6146793d2502

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 870 · function

```
SMediaProfileMediaItemDisplayBase::CreateSettingsMenu::__anon6146793d2102::__anon6146793d2502
```

Лямбда AST · строки 870–877

```
869 Захват лямбды — []
871 Если (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>())
873   Возвращает UserSettings->bShowGenlockInViewportToolbar
876 Возвращает true
```

<a id="sym-455176"></a>

## SMediaProfileMediaItemDisplayBase::GetActiveMediaItemLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 888 · function

```
FText SMediaProfileMediaItemDisplayBase::GetActiveMediaItemLabel() const
```

AST · строки 888–896

```
890 Если (GetMediaItem())
892   Возвращает FText::Format(LOCTEXT("ActiveMediaItemLabelFormat", "{0} {1}: {2}"), GetBaseMediaTypeLabel(), MediaItemIndex + 1, GetMediaItemLabel())
895 Возвращает FText::Format(LOCTEXT("ActiveMediaItemLabelFormat", "{0} {1}: {2}"), GetBaseMediaTypeLabel(), MediaItemIndex + 1, LOCTEXT("MediaNotConfiguredLabel", "Media not configured"))
```

<a id="sym-455177"></a>

## SMediaProfileMediaItemDisplayBase::GetActiveMediaItemIcon

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 899 · function

```
FSlateIcon SMediaProfileMediaItemDisplayBase::GetActiveMediaItemIcon() const
```

AST · строки 899–907

```
901 Если (TMediaItem* MediaItem = GetMediaItem())
903   Возвращает FSlateIconFinder::FindIconForClass(MediaItem->GetClass())
906 Возвращает FSlateIconFinder::FindIconForClass(TMediaItem::StaticClass())
```

<a id="sym-455178"></a>

## SMediaProfileMediaItemDisplayBase::ChangeActiveMediaItem

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 910 · function

```
void SMediaProfileMediaItemDisplayBase::ChangeActiveMediaItem(UClass * InMediaItemClass,int32 InMediaItemIndex)
```

AST · строки 910–922

```
912 Объявляет — bool bRefreshDisplay = true;
913 Если (InMediaItemClass->IsChildOf(TMediaItem::StaticClass()))
916   Записывает в MediaItemIndex значение InMediaItemIndex
917   Вызывает ConfigureMediaImage()
918   Записывает в bRefreshDisplay значение false
921 Вызывает ChangePanelContents(InMediaItemClass, InMediaItemIndex, bRefreshDisplay)
```

<a id="sym-455179"></a>

## SMediaProfileMediaItemDisplayBase::CanTransformMediaItem

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 925 · function

```
bool SMediaProfileMediaItemDisplayBase::CanTransformMediaItem() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 925–928

```
927 Возвращает false
```

<a id="sym-455180"></a>

## SMediaProfileMediaItemDisplayBase::GetRotation

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 931 · function

```
EMediaImageRotation SMediaProfileMediaItemDisplayBase::GetRotation()
```

AST · строки 931–939

```
933 Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
935   Возвращает MediaItemSettings->Rotation
938 Возвращает EMediaImageRotation::None
```

<a id="sym-455181"></a>

## SMediaProfileMediaItemDisplayBase::GetRotationValue

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 942 · function

```
float SMediaProfileMediaItemDisplayBase::GetRotationValue(bool bInDegrees=false) const
```

AST · строки 942–968

```
944 Объявляет — float RotationInDegrees = 0.0f;
945 Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
947   Выбор ветви — switch (MediaItemSettings->Rotation)
949     Ветка EMediaImageRotation::CW90
950       Записывает в RotationInDegrees значение -90.0f
951       Выходит из ближайшего цикла или switch — break;
953     Ветка EMediaImageRotation::CCW90
954       Записывает в RotationInDegrees значение 90.0f
955       Выходит из ближайшего цикла или switch — break;
957     Ветка EMediaImageRotation::CW180
958       Записывает в RotationInDegrees значение 180.0f
959       Выходит из ближайшего цикла или switch — break;
961     Ветка default
962       Записывает в RotationInDegrees значение 0.0f
963       Выходит из ближайшего цикла или switch — break;
967 Возвращает bInDegrees ? RotationInDegrees : FMath::DegreesToRadians(RotationInDegrees)
```

<a id="sym-455182"></a>

## SMediaProfileMediaItemDisplayBase::GetRotationCheckState

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 971 · function

```
ECheckBoxState SMediaProfileMediaItemDisplayBase::GetRotationCheckState(EMediaImageRotation InRotation)
```

AST · строки 971–979

```
973 Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
975   Возвращает MediaItemSettings->Rotation == InRotation ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
978 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-455183"></a>

## SMediaProfileMediaItemDisplayBase::SetRotation

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 982 · function

```
void SMediaProfileMediaItemDisplayBase::SetRotation(EMediaImageRotation InRotation)
```

AST · строки 982–988

```
984 Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
986   Записывает в MediaItemSettings->Rotation значение InRotation
```

<a id="sym-455184"></a>

## SMediaProfileMediaItemDisplayBase::GetFlipState

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 991 · function

```
void SMediaProfileMediaItemDisplayBase::GetFlipState(bool & bOutFlipHorizontal,bool & bOutFlipVertical)
```

AST · строки 991–1001

```
993 Записывает в bOutFlipHorizontal значение false
994 Записывает в bOutFlipVertical значение false
996 Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
998   Записывает в bOutFlipHorizontal значение MediaItemSettings->bFlipHorizontal
999   Записывает в bOutFlipVertical значение MediaItemSettings->bFlipVertical
```

<a id="sym-455185"></a>

## SMediaProfileMediaItemDisplayBase::GetFlipHorizontalCheckState

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1004 · function

```
ECheckBoxState SMediaProfileMediaItemDisplayBase::GetFlipHorizontalCheckState()
```

AST · строки 1004–1012

```
1006 Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
1008   Возвращает MediaItemSettings->bFlipHorizontal ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1011 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-455186"></a>

## SMediaProfileMediaItemDisplayBase::GetFlipVerticalCheckState

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1015 · function

```
ECheckBoxState SMediaProfileMediaItemDisplayBase::GetFlipVerticalCheckState()
```

AST · строки 1015–1023

```
1017 Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
1019   Возвращает MediaItemSettings->bFlipVertical ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1022 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-455187"></a>

## SMediaProfileMediaItemDisplayBase::ToggleFlipHorizontal

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1026 · function

```
void SMediaProfileMediaItemDisplayBase::ToggleFlipHorizontal()
```

AST · строки 1026–1032

```
1028 Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
1030   Записывает в MediaItemSettings->bFlipHorizontal значение !MediaItemSettings->bFlipHorizontal
```

<a id="sym-455188"></a>

## SMediaProfileMediaItemDisplayBase::ToggleFlipVertical

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1035 · function

```
void SMediaProfileMediaItemDisplayBase::ToggleFlipVertical()
```

AST · строки 1035–1041

```
1037 Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
1039   Записывает в MediaItemSettings->bFlipVertical значение !MediaItemSettings->bFlipVertical
```

<a id="sym-455189"></a>

## SMediaProfileMediaItemDisplayBase::GetScale

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1044 · function

```
FVector2f SMediaProfileMediaItemDisplayBase::GetScale() const
```

AST · строки 1044–1061

```
1046 Объявляет — FVector2f Scale = FVector2f::UnitVector;
1047 Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
1049   Если (MediaItemSettings->bFlipHorizontal)
1051     Обновляет Scale.X операцией *= с -1.0f
1054   Если (MediaItemSettings->bFlipVertical)
1056     Обновляет Scale.Y операцией *= с -1.0f
1060 Возвращает Scale
```

<a id="sym-455190"></a>

## SMediaProfileMediaItemDisplayBase::ResetTransform

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1064 · function

```
void SMediaProfileMediaItemDisplayBase::ResetTransform()
```

AST · строки 1064–1072

```
1066 Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
1068   Записывает в MediaItemSettings->Rotation значение EMediaImageRotation::None
1069   Записывает в MediaItemSettings->bFlipHorizontal значение false
1070   Записывает в MediaItemSettings->bFlipVertical значение false
```

<a id="sym-455191"></a>

## SMediaProfileMediaItemDisplayBase::CanResetTransform

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1075 · function

```
bool SMediaProfileMediaItemDisplayBase::CanResetTransform() const
```

AST · строки 1075–1085

```
1077 Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
1079   Возвращает MediaItemSettings->Rotation != EMediaImageRotation::None || MediaItemSettings->bFlipHorizontal || MediaItemSettings->bFlipVertical
1084 Возвращает false
```

<a id="sym-455192"></a>

## SMediaProfileMediaItemDisplayBase::GetChannelMask

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1088 · function

```
EColorChannelMask SMediaProfileMediaItemDisplayBase::GetChannelMask() const
```

AST · строки 1088–1096

```
1090 Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
1092   Возвращает (EColorChannelMask)MediaItemSettings->ColorChannelMask
1095 Возвращает EColorChannelMask::All
```

<a id="sym-455193"></a>

## SMediaProfileMediaItemDisplayBase::SetChannelMask

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1099 · function

```
void SMediaProfileMediaItemDisplayBase::SetChannelMask(EColorChannelMask InChannelMask)
```

AST · строки 1099–1105

```
1101 Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
1103   Записывает в MediaItemSettings->ColorChannelMask значение (int32)InChannelMask
```

<a id="sym-455194"></a>

## SMediaProfileMediaItemDisplayBase::IsChannelBeingMasked

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1108 · function

```
bool SMediaProfileMediaItemDisplayBase::IsChannelBeingMasked(EColorChannelMask InChannelMask)
```

AST · строки 1108–1116

```
1110 Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
1112   Возвращает (EColorChannelMask)MediaItemSettings->ColorChannelMask == InChannelMask
1115 Возвращает false
```

<a id="sym-455195"></a>

## SMediaProfileMediaItemDisplayBase::GetInvertAlphaChannelMask

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1119 · function

```
bool SMediaProfileMediaItemDisplayBase::GetInvertAlphaChannelMask() const
```

AST · строки 1119–1127

```
1121 Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
1123   Возвращает MediaItemSettings->bInvertAlphaChannelMask
1126 Возвращает false
```

<a id="sym-455196"></a>

## SMediaProfileMediaItemDisplayBase::SetInvertAlphaChannelMask

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1130 · function

```
void SMediaProfileMediaItemDisplayBase::SetInvertAlphaChannelMask(bool bInInvertAlphaChannelMask)
```

AST · строки 1130–1136

```
1132 Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
1134   Записывает в MediaItemSettings->bInvertAlphaChannelMask значение bInInvertAlphaChannelMask
```

<a id="sym-455197"></a>

## SMediaProfileMediaItemDisplayBase::CanInvertAlphaChannelMask

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1139 · function

```
bool SMediaProfileMediaItemDisplayBase::CanInvertAlphaChannelMask() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1139–1142

```
1141 Возвращает false
```

<a id="sym-455198"></a>

## SMediaProfileMediaItemDisplayBase::GetDrawAlphaBlendedCheckerboard

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1145 · function

```
bool SMediaProfileMediaItemDisplayBase::GetDrawAlphaBlendedCheckerboard() const
```

AST · строки 1145–1153

```
1147 Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
1149   Возвращает MediaItemSettings->bDrawAlphaBlendedCheckerboard
1152 Возвращает false
```

<a id="sym-455199"></a>

## SMediaProfileMediaItemDisplayBase::SetDrawAlphaBlendedCheckerboard

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1156 · function

```
void SMediaProfileMediaItemDisplayBase::SetDrawAlphaBlendedCheckerboard(bool bInDrawAlphaBlendedCheckerboard)
```

AST · строки 1156–1162

```
1158 Если (FMediaProfileEditorPerMediaItemSettings* MediaItemSettings = GetMediaItemSettings())
1160   Записывает в MediaItemSettings->bDrawAlphaBlendedCheckerboard значение bInDrawAlphaBlendedCheckerboard
```

<a id="sym-455200"></a>

## SMediaProfileMediaItemDisplayBase::IsDrawAlphaBlendedCheckerboardEnabled

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1164 · function

```
bool SMediaProfileMediaItemDisplayBase::IsDrawAlphaBlendedCheckerboardEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1164–1167

```
1166 Возвращает true
```

<a id="sym-455201"></a>

## SMediaProfileMediaItemDisplayBase::CanShowAlphaCheckerboard

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1170 · function

```
bool SMediaProfileMediaItemDisplayBase::CanShowAlphaCheckerboard() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1170–1173

```
1172 Возвращает true
```

<a id="sym-455202"></a>

## SMediaProfileMediaItemDisplayBase::IsMaximized

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1176 · function

```
bool SMediaProfileMediaItemDisplayBase::IsMaximized() const
```

AST · строки 1176–1185

```
1178 Объявляет — TSharedPtr<SMediaProfileViewport> PinnedOwningViewport = OwningViewport.Pin();
1179 Если (!PinnedOwningViewport.IsValid())
1181   Возвращает false
1184 Возвращает PinnedOwningViewport->IsPanelMaximized(PanelIndex)
```

<a id="sym-455203"></a>

## SMediaProfileMediaItemDisplayBase::IsImmersive

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1188 · function

```
bool SMediaProfileMediaItemDisplayBase::IsImmersive() const
```

AST · строки 1188–1197

```
1190 Объявляет — TSharedPtr<SMediaProfileViewport> PinnedOwningViewport = OwningViewport.Pin();
1191 Если (!PinnedOwningViewport.IsValid())
1193   Возвращает false
1196 Возвращает PinnedOwningViewport->IsPanelImmersive()
```

<a id="sym-455204"></a>

## SMediaProfileMediaItemDisplayBase::ChangePanelContents

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1200 · function

```
void SMediaProfileMediaItemDisplayBase::ChangePanelContents(UClass * InMediaItemClass,int32 InMediaItemIndex,bool bRefreshDisplay)
```

AST · строки 1200–1209

```
1202 Объявляет — TSharedPtr<SMediaProfileViewport> PinnedOwningViewport = OwningViewport.Pin();
1203 Если (!PinnedOwningViewport.IsValid())
1205   Завершает вызов без значения
1208 Вызывает PinnedOwningViewport->SetPanelContents(PanelIndex, InMediaItemClass, InMediaItemIndex, bRefreshDisplay)
```

<a id="sym-455205"></a>

## SMediaProfileMediaItemDisplayBase::OnPanelLockToggled

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1212 · function

```
void SMediaProfileMediaItemDisplayBase::OnPanelLockToggled()
```

AST · строки 1212–1221

```
1214 Объявляет — TSharedPtr<SMediaProfileViewport> PinnedOwningViewport = OwningViewport.Pin();
1215 Если (!PinnedOwningViewport.IsValid())
1217   Завершает вызов без значения
1220 Вызывает PinnedOwningViewport->SetPanelLocked(PanelIndex, !IsPanelLocked())
```

<a id="sym-455206"></a>

## SMediaProfileMediaItemDisplayBase::IsPanelLocked

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1224 · function

```
bool SMediaProfileMediaItemDisplayBase::IsPanelLocked() const
```

AST · строки 1224–1227

```
1226 Возвращает OwningViewport.IsValid() && OwningViewport.Pin()->IsPanelLocked(PanelIndex)
```

<a id="sym-455207"></a>

## SMediaProfileMediaItemDisplayBase::GetLockIcon

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1230 · function

```
FSlateIcon SMediaProfileMediaItemDisplayBase::GetLockIcon() const
```

AST · строки 1230–1235

```
1232 Возвращает IsPanelLocked() ? FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("PropertyWindow.Locked")) : FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("PropertyWindow.Unlocked"))
```

<a id="sym-455208"></a>

## SMediaProfileMediaItemDisplayBase::GetMediaItemSettings

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1237 · function

```
FMediaProfileEditorPerMediaItemSettings * SMediaProfileMediaItemDisplayBase::GetMediaItemSettings() const
```

AST · строки 1237–1254

```
1239 Если (UMediaProfileEditorUserSettings* UserSettings = GetMutableDefault<UMediaProfileEditorUserSettings>())
1241   Если (TMediaItem* MediaItem = GetMediaItem())
1243     Объявляет — FName MediaItemName = MediaItem->GetFName();
1244     Если (!UserSettings->PerMediaItemSettings.Contains(MediaItemName))
1246       Вызывает UserSettings->PerMediaItemSettings.Add(MediaItemName, FMediaProfileEditorPerMediaItemSettings())
1249     Возвращает &UserSettings->PerMediaItemSettings[MediaItemName]
1253 Возвращает nullptr
```

<a id="sym-455209"></a>

## SMediaProfileMediaItemDisplayBase::OnObjectPropertyChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1257 · function

```
void SMediaProfileMediaItemDisplayBase::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 1257–1268

```
1259 Если (!InObject)
1261   Завершает вызов без значения
1264 Если (InObject == GetMediaItem())
1266   Вызывает ConfigureMediaImage()
```

<a id="sym-455210"></a>

## SMediaProfileMediaSourceDisplay::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1297 · function

```
SMediaProfileMediaSourceDisplay::SLATE_BEGIN_ARGS(SMediaProfileMediaSourceDisplay)
```

AST · строки 1297–1297

```
1297 Пустое тело функции.
```

<a id="sym-455211"></a>

## SMediaProfileMediaSourceDisplay::SLATE_ARGUMENT

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1298 · prototype

```
SMediaProfileMediaSourceDisplay::SLATE_ARGUMENT(TWeakPtr<FMediaProfileEditor>,MediaProfileEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-455212"></a>

## SMediaProfileMediaSourceDisplay::Tick

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1308 · prototype

```
void SMediaProfileMediaSourceDisplay::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0456.md#sym-455028)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-455213"></a>

## SMediaProfileMediaSourceDisplay::ConfigureMediaImage

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1312 · prototype

```
void SMediaProfileMediaSourceDisplay::ConfigureMediaImage()
```

[Разбор связанной реализации](symbols-0456.md#sym-455017)

<a id="sym-455214"></a>

## SMediaProfileMediaSourceDisplay::GetMediaItem

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1314 · prototype

```
UMediaSource * SMediaProfileMediaSourceDisplay::GetMediaItem() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455018)

<a id="sym-455215"></a>

## SMediaProfileMediaSourceDisplay::GetMediaItemLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1315 · prototype

```
FText SMediaProfileMediaSourceDisplay::GetMediaItemLabel() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455019)

<a id="sym-455216"></a>

## SMediaProfileMediaSourceDisplay::GetBaseMediaTypeLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1316 · prototype

```
FText SMediaProfileMediaSourceDisplay::GetBaseMediaTypeLabel() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455020)

<a id="sym-455217"></a>

## SMediaProfileMediaSourceDisplay::CanTransformMediaItem

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1317 · prototype

```
bool SMediaProfileMediaSourceDisplay::CanTransformMediaItem() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455021)

<a id="sym-455218"></a>

## SMediaProfileMediaSourceDisplay::GetMediaTexture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1320 · prototype

```
UMediaTexture * SMediaProfileMediaSourceDisplay::GetMediaTexture() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455022)

<a id="sym-455219"></a>

## SMediaProfileMediaSourceDisplay::GetSourceImageSize

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1321 · prototype

```
FVector2D SMediaProfileMediaSourceDisplay::GetSourceImageSize() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455023)

<a id="sym-455220"></a>

## SMediaProfileMediaSourceDisplay::GetSourceAspectRatio

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1322 · prototype

```
FOptionalSize SMediaProfileMediaSourceDisplay::GetSourceAspectRatio() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455024)

<a id="sym-455221"></a>

## SMediaProfileMediaSourceDisplay::GetTimeDurationText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1324 · prototype

```
FText SMediaProfileMediaSourceDisplay::GetTimeDurationText() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455025)

<a id="sym-455222"></a>

## SMediaProfileMediaSourceDisplay::GetFramerateText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1325 · prototype

```
FText SMediaProfileMediaSourceDisplay::GetFramerateText() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455026)

<a id="sym-455223"></a>

## SMediaProfileMediaSourceDisplay::SetupTileVisibilityProvider

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1328 · prototype

```
void SMediaProfileMediaSourceDisplay::SetupTileVisibilityProvider(UMediaTexture * InMediaTexture)
```

[Разбор связанной реализации](symbols-0456.md#sym-455029)

Комментарий исходника

```
Register a tile-visibility provider for InMediaTexture. Must be called before opening the media source.
```

<a id="sym-455224"></a>

## SMediaProfileMediaSourceDisplay::TeardownTileVisibilityProvider

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1331 · prototype

```
void SMediaProfileMediaSourceDisplay::TeardownTileVisibilityProvider()
```

[Разбор связанной реализации](symbols-0456.md#sym-455030)

Комментарий исходника

```
Symmetric counterpart to SetupTileVisibilityProvider. Idempotent; safe to call when nothing is registered.
```

<a id="sym-455225"></a>

## SMediaProfileMediaOutputDisplay::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1360 · function

```
SMediaProfileMediaOutputDisplay::SLATE_BEGIN_ARGS(SMediaProfileMediaOutputDisplay)
```

AST · строки 1360–1360

```
1360 Пустое тело функции.
```

<a id="sym-455226"></a>

## SMediaProfileMediaOutputDisplay::SLATE_ARGUMENT

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1361 · prototype

```
SMediaProfileMediaOutputDisplay::SLATE_ARGUMENT(TWeakPtr<FMediaProfileEditor>,MediaProfileEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-455227"></a>

## SMediaProfileMediaOutputDisplay::ConfigureMediaImage

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1371 · prototype

```
void SMediaProfileMediaOutputDisplay::ConfigureMediaImage()
```

[Разбор связанной реализации](symbols-0456.md#sym-455077)

<a id="sym-455228"></a>

## SMediaProfileMediaOutputDisplay::GetMediaItem

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1373 · prototype

```
UMediaOutput * SMediaProfileMediaOutputDisplay::GetMediaItem() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455081)

<a id="sym-455229"></a>

## SMediaProfileMediaOutputDisplay::GetMediaItemLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1374 · prototype

```
FText SMediaProfileMediaOutputDisplay::GetMediaItemLabel() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455082)

<a id="sym-455230"></a>

## SMediaProfileMediaOutputDisplay::GetBaseMediaTypeLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1375 · prototype

```
FText SMediaProfileMediaOutputDisplay::GetBaseMediaTypeLabel() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455083)

<a id="sym-455231"></a>

## SMediaProfileMediaOutputDisplay::CanTransformMediaItem

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1377 · prototype

```
bool SMediaProfileMediaOutputDisplay::CanTransformMediaItem() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455084)

<a id="sym-455232"></a>

## SMediaProfileMediaOutputDisplay::GetRotation

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1378 · prototype

```
EMediaImageRotation SMediaProfileMediaOutputDisplay::GetRotation()
```

[Разбор связанной реализации](symbols-0456.md#sym-455085)

<a id="sym-455233"></a>

## SMediaProfileMediaOutputDisplay::GetRotationCheckState

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1379 · prototype

```
ECheckBoxState SMediaProfileMediaOutputDisplay::GetRotationCheckState(EMediaImageRotation InRotation)
```

[Разбор связанной реализации](symbols-0456.md#sym-455086)

<a id="sym-455234"></a>

## SMediaProfileMediaOutputDisplay::GetRotationValue

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1380 · prototype

```
float SMediaProfileMediaOutputDisplay::GetRotationValue(bool bInDegrees=false) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455087)

<a id="sym-455235"></a>

## SMediaProfileMediaOutputDisplay::SetRotation

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1381 · prototype

```
void SMediaProfileMediaOutputDisplay::SetRotation(EMediaImageRotation InRotation)
```

[Разбор связанной реализации](symbols-0456.md#sym-455088)

<a id="sym-455236"></a>

## SMediaProfileMediaOutputDisplay::GetFlipState

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1382 · prototype

```
void SMediaProfileMediaOutputDisplay::GetFlipState(bool & bOutFlipHorizontal,bool & bOutFlipVertical)
```

[Разбор связанной реализации](symbols-0456.md#sym-455089)

<a id="sym-455237"></a>

## SMediaProfileMediaOutputDisplay::GetFlipHorizontalCheckState

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1383 · prototype

```
ECheckBoxState SMediaProfileMediaOutputDisplay::GetFlipHorizontalCheckState()
```

[Разбор связанной реализации](symbols-0456.md#sym-455090)

<a id="sym-455238"></a>

## SMediaProfileMediaOutputDisplay::GetFlipVerticalCheckState

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1384 · prototype

```
ECheckBoxState SMediaProfileMediaOutputDisplay::GetFlipVerticalCheckState()
```

[Разбор связанной реализации](symbols-0456.md#sym-455091)

<a id="sym-455239"></a>

## SMediaProfileMediaOutputDisplay::ToggleFlipHorizontal

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1385 · prototype

```
void SMediaProfileMediaOutputDisplay::ToggleFlipHorizontal()
```

[Разбор связанной реализации](symbols-0456.md#sym-455092)

<a id="sym-455240"></a>

## SMediaProfileMediaOutputDisplay::ToggleFlipVertical

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1386 · prototype

```
void SMediaProfileMediaOutputDisplay::ToggleFlipVertical()
```

[Разбор связанной реализации](symbols-0456.md#sym-455093)

<a id="sym-455241"></a>

## SMediaProfileMediaOutputDisplay::GetScale

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1387 · prototype

```
FVector2f SMediaProfileMediaOutputDisplay::GetScale() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455094)

<a id="sym-455242"></a>

## SMediaProfileMediaOutputDisplay::ResetTransform

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1388 · prototype

```
void SMediaProfileMediaOutputDisplay::ResetTransform()
```

[Разбор связанной реализации](symbols-0456.md#sym-455095)

<a id="sym-455243"></a>

## SMediaProfileMediaOutputDisplay::CanResetTransform

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1389 · prototype

```
bool SMediaProfileMediaOutputDisplay::CanResetTransform() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455096)

<a id="sym-455244"></a>

## SMediaProfileMediaOutputDisplay::SetChannelMask

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1391 · prototype

```
void SMediaProfileMediaOutputDisplay::SetChannelMask(EColorChannelMask InChannelMask)
```

[Разбор связанной реализации](symbols-0456.md#sym-455097)

<a id="sym-455245"></a>

## SMediaProfileMediaOutputDisplay::SetInvertAlphaChannelMask

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1392 · prototype

```
void SMediaProfileMediaOutputDisplay::SetInvertAlphaChannelMask(bool bInInvertAlphaChannelMask)
```

[Разбор связанной реализации](symbols-0456.md#sym-455098)

<a id="sym-455246"></a>

## SMediaProfileMediaOutputDisplay::CanInvertAlphaChannelMask

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1393 · function

```
bool SMediaProfileMediaOutputDisplay::CanInvertAlphaChannelMask() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1393–1393

```
1393 Возвращает true
```

<a id="sym-455247"></a>

## SMediaProfileMediaOutputDisplay::SetDrawAlphaBlendedCheckerboard

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1394 · prototype

```
void SMediaProfileMediaOutputDisplay::SetDrawAlphaBlendedCheckerboard(bool bInDrawAlphaBlendedCheckerboard)
```

[Разбор связанной реализации](symbols-0456.md#sym-455099)

<a id="sym-455248"></a>

## SMediaProfileMediaOutputDisplay::IsDrawAlphaBlendedCheckerboardEnabled

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1395 · prototype

```
bool SMediaProfileMediaOutputDisplay::IsDrawAlphaBlendedCheckerboardEnabled() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455100)

<a id="sym-455249"></a>

## SMediaProfileMediaOutputDisplay::CanShowAlphaCheckerboard

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1396 · prototype

```
bool SMediaProfileMediaOutputDisplay::CanShowAlphaCheckerboard() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455101)

<a id="sym-455250"></a>

## SMediaProfileMediaOutputDisplay::AddToolbarEntries

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1398 · prototype

```
void SMediaProfileMediaOutputDisplay::AddToolbarEntries(FToolMenuSection & Section)
```

[Разбор связанной реализации](symbols-0456.md#sym-455102)

<a id="sym-455251"></a>

## SMediaProfileMediaOutputDisplay::AppendToolbarCommandList

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1399 · prototype

```
void SMediaProfileMediaOutputDisplay::AppendToolbarCommandList(FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-0456.md#sym-455105)

<a id="sym-455252"></a>

## SMediaProfileMediaOutputDisplay::OnObjectPropertyChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1401 · prototype

```
void SMediaProfileMediaOutputDisplay::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0456.md#sym-455106)

<a id="sym-455253"></a>

## SMediaProfileMediaOutputDisplay::GetMediaOutputCaptureState

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1404 · prototype

```
TOptional<EMediaCaptureState> SMediaProfileMediaOutputDisplay::GetMediaOutputCaptureState() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455107)

<a id="sym-455254"></a>

## SMediaProfileMediaOutputDisplay::GetMediaOutputDesiredAspectRatio

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1405 · prototype

```
FOptionalSize SMediaProfileMediaOutputDisplay::GetMediaOutputDesiredAspectRatio() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455108)

<a id="sym-455255"></a>

## SMediaProfileMediaOutputDisplay::OnCaptureMethodChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1407 · prototype

```
void SMediaProfileMediaOutputDisplay::OnCaptureMethodChanged(UMediaOutput * MediaOutput)
```

[Разбор связанной реализации](symbols-0456.md#sym-455109)

<a id="sym-455256"></a>

## SMediaProfileDummyDisplay::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1421 · function

```
SMediaProfileDummyDisplay::SLATE_BEGIN_ARGS(SMediaProfileDummyDisplay)
```

AST · строки 1421–1421

```
1421 Пустое тело функции.
```

<a id="sym-455257"></a>

## SMediaProfileDummyDisplay::SLATE_ARGUMENT

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1422 · prototype

```
SMediaProfileDummyDisplay::SLATE_ARGUMENT(TWeakPtr<FMediaProfileEditor>,MediaProfileEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-455258"></a>

## SMediaProfileDummyDisplay::ConfigureMediaImage

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1429 · prototype

```
void SMediaProfileDummyDisplay::ConfigureMediaImage()
```

[Разбор связанной реализации](symbols-0456.md#sym-455111)

<a id="sym-455259"></a>

## SMediaProfileDummyDisplay::GetMediaItem

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1431 · function

```
UObject * SMediaProfileDummyDisplay::GetMediaItem() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1431–1431

```
1431 Возвращает nullptr
```

<a id="sym-455260"></a>

## SMediaProfileDummyDisplay::GetMediaItemLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1432 · function

```
FText SMediaProfileDummyDisplay::GetMediaItemLabel() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1432–1432

```
1432 Возвращает FText::GetEmpty()
```

<a id="sym-455261"></a>

## SMediaProfileDummyDisplay::GetBaseMediaTypeLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1433 · function

```
FText SMediaProfileDummyDisplay::GetBaseMediaTypeLabel() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1433–1433

```
1433 Возвращает FText::GetEmpty()
```

<a id="sym-455262"></a>

## SMediaProfileDummyDisplay::GetActiveMediaItemLabel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1435 · prototype

```
FText SMediaProfileDummyDisplay::GetActiveMediaItemLabel() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455112)

<a id="sym-455263"></a>

## SMediaProfileDummyDisplay::GetActiveMediaItemIcon

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1436 · function

```
FSlateIcon SMediaProfileDummyDisplay::GetActiveMediaItemIcon() const
```

Возвращает результат FSlateIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1436–1436

```
1436 Возвращает FSlateIcon()
```

<a id="sym-455264"></a>

## SMediaProfileDummyDisplay::ChangeActiveMediaItem

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileMediaItemDisplay.h, строка 1437 · prototype

```
void SMediaProfileDummyDisplay::ChangeActiveMediaItem(UClass * InMediaItemClass,int32 InMediaItemIndex)
```

[Разбор связанной реализации](symbols-0456.md#sym-455113)

<a id="sym-455265"></a>

## MediaSourcesTreeView::TrySaveMediaProfileSettings

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 42 · function

```
void MediaSourcesTreeView::TrySaveMediaProfileSettings()
```

AST · строки 42–60

```
45 Объявляет — const bool bUpdated = GetMutableDefault<UMediaProfileSettings>()->TryUpdateDefaultConfigFile();
48 Если (!bUpdated)
50   Объявляет — const FString RelativeConfigFilePath = GetMutableDefault<UMediaProfileSettings>()->GetDefaultConfigFilename();
51   Объявляет — const FString TargetFilePath = FPaths::ConvertRelativePathToFull(RelativeConfigFilePath);
53   Объявляет — constexpr bool bForceSourceControlUpdate = false;
54   Объявляет — constexpr bool bShowErrorInNotification = true;
55   Если (SettingsHelpers::CheckOutOrAddFile(TargetFilePath, bForceSourceControlUpdate, bShowErrorInNotification))
57     Вызывает GetMutableDefault<UMediaProfileSettings>()->TryUpdateDefaultConfigFile()
```

<a id="sym-455266"></a>

## SMediaTreeItemRow::FMediaDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 71 · function

```
SMediaTreeItemRow::FMediaDragDropOp::DRAG_DROP_OPERATOR_TYPE(FMediaDragDropOp,FDecoratedDragDropOp)
```

Границы Ctags · строки 71–79

```
75 Объявляет — TSharedRef<FMediaDragDropOp> Operation = MakeShared<FMediaDragDropOp>();
76 Записывает в Operation->DraggedItem значение InDraggedItem
77 Вызывает Operation->Construct()
78 Возвращает Operation
```

<a id="sym-455267"></a>

## SMediaTreeItemRow::FMediaDragDropOp::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 81 · function

```
void SMediaTreeItemRow::FMediaDragDropOp::Construct()
```

AST · строки 81–89

```
83 Если (DraggedItem.IsValid())
85   Вызывает SetToolTip(DraggedItem.Pin()->Label, DraggedItem.Pin()->Icon)
88 Вызывает FDecoratedDragDropOp::Construct()
```

<a id="sym-455268"></a>

## SMediaTreeItemRow::DECLARE_DELEGATE_TwoParams

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 96 · function

```
SMediaTreeItemRow::DECLARE_DELEGATE_TwoParams(FOnMoveMediaItem,SMediaProfileSourcesTreeView::FMediaTreeItemPtr,int32)
```

Границы Ctags · строки 96–98

```
98 Пустое тело функции.
```

<a id="sym-455269"></a>

## SMediaTreeItemRow::SLATE_EVENT

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 99 · function

```
SMediaTreeItemRow::SLATE_EVENT(FOnMoveMediaItem,OnMoveMediaItem)
```

Границы Ctags · строки 99–114

```
104 Записывает в TreeItem значение InTreeItem
105 Записывает в OnMoveMediaItem значение InArgs._OnMoveMediaItem
107 Объявляет — STableRow<SMediaProfileSourcesTreeView::FMediaTreeItemPtr>::FArguments Args = FSuperRowType::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow")) .OnDragDetected(this, &SMediaTreeItemRow::HandleDragDetected) .OnCanAcceptDrop(this, &SMediaTreeItemRow::HandleCanAcceptDrop) .OnAcceptDrop(this, &SMediaTreeItemRow::HandleAcceptDrop);
113 Вызывает SMultiColumnTableRow<SMediaProfileSourcesTreeView::FMediaTreeItemPtr>::Construct(Args, InOwnerTableView)
```

<a id="sym-455270"></a>

## SMediaTreeItemRow::GenerateWidgetForColumn

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 116 · function

```
TSharedRef<SWidget> SMediaTreeItemRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 116–208

```
118 Объявляет — SMediaProfileSourcesTreeView::FMediaTreeItemPtr PinnedTreeItem = TreeItem.Pin();
119 Если (!PinnedTreeItem.IsValid())
121   Возвращает SNullWidget::NullWidget
124 Объявляет — auto CreateColumnWidget = [](const FText& InLabel, const FSlateBrush* InIcon) { TSharedPtr<SWidget> LabelWidget = SNullWidget::NullWidget; if (!InLabel.IsEmptyOrWhitespace()) { LabelWidget = SNew(STextBlock).Text(InLabel); } TSharedPtr<SWidget> IconWidget = SNullWidget::NullWidget; if (InIcon) { IconWidget = SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) [ SNew(SImage).Image(InIcon) ]; } const FMargin LeftMargin = InIcon ? FMargin(6.0f, 1.0f, 6.0f, 1.0f) : FMargin(); return SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(LeftMargin) .AutoWidth() [ IconWidget.ToSharedRef() ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ LabelWidget.ToSharedRef() ]; };
161 Если (ColumnName == SMediaProfileSourcesTreeView::Column_Index)
163   Если (PinnedTreeItem->IsLeaf())
165     Возвращает CreateColumnWidget(FText::Format(LOCTEXT("MediaSourceIndexLabelFormat", "{0}"), PinnedTreeItem->Index + 1), nullptr)
169 Если (ColumnName == SMediaProfileSourcesTreeView::Column_ItemLabel)
171   Возвращает SNew(SBox) .MinDesiredHeight(20.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(6.f, 0.f, 0.f, 0.f) [ SNew(SExpanderArrow, SharedThis(this)).IndentAmount(12) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ CreateColumnWidget(PinnedTreeItem->Label, PinnedTreeItem->Icon) ] ]
191 Если (ColumnName == SMediaProfileSourcesTreeView::Column_ItemType)
193   Если (PinnedTreeItem->IsLeaf())
195     Возвращает CreateColumnWidget(PinnedTreeItem->Type, PinnedTreeItem->Icon)
199 Если (ColumnName == SMediaProfileSourcesTreeView::Column_Configuration)
201   Если (PinnedTreeItem->IsLeaf())
203     Возвращает CreateColumnWidget(PinnedTreeItem->Configuration, nullptr)
207 Возвращает SNullWidget::NullWidget
```

<a id="sym-455271"></a>

## SMediaTreeItemRow::GenerateWidgetForColumn::__anonbd7414c20102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 125 · function

```
SMediaTreeItemRow::GenerateWidgetForColumn::__anonbd7414c20102(const FText& InLabel, const FSlateBrush* InIcon)
```

Лямбда AST · строки 125–159

```
124 Захват лямбды — []
126 Объявляет — TSharedPtr<SWidget> LabelWidget = SNullWidget::NullWidget;
127 Если (!InLabel.IsEmptyOrWhitespace())
129   Записывает в LabelWidget значение SNew(STextBlock).Text(InLabel)
132 Объявляет — TSharedPtr<SWidget> IconWidget = SNullWidget::NullWidget;
133 Если (InIcon)
135   Записывает в IconWidget значение SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) [ SNew(SImage).Image(InIcon) ]
143 Объявляет — const FMargin LeftMargin = InIcon ? FMargin(6.0f, 1.0f, 6.0f, 1.0f) : FMargin();
144 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(LeftMargin) .AutoWidth() [ IconWidget.ToSharedRef() ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ LabelWidget.ToSharedRef() ]
```

<a id="sym-455272"></a>

## SMediaTreeItemRow::HandleDragDetected

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 211 · function

```
FReply SMediaTreeItemRow::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 211–230

```
213 Если (!TreeItem.IsValid())
215   Возвращает FReply::Unhandled()
218 Если (!TreeItem.Pin()->IsLeaf())
220   Возвращает FReply::Unhandled()
223 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
225   Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = FMediaDragDropOp::New(TreeItem.Pin());
226   Возвращает FReply::Handled().BeginDragDrop(DragDropOp.ToSharedRef())
229 Возвращает FReply::Unhandled()
```

<a id="sym-455273"></a>

## SMediaTreeItemRow::HandleCanAcceptDrop

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 232 · function

```
TOptional<EItemDropZone> SMediaTreeItemRow::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone,SMediaProfileSourcesTreeView::FMediaTreeItemPtr InTreeItem)
```

AST · строки 232–253

```
234 Объявляет — TSharedPtr<FMediaDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FMediaDragDropOp>();
236 Если (!DragDropOp.IsValid() || !DragDropOp->DraggedItem.IsValid())
238   Возвращает TOptional<EItemDropZone>()
241 Объявляет — SMediaProfileSourcesTreeView::FMediaTreeItemPtr DraggedItem = DragDropOp->DraggedItem.Pin();
242 Если (DraggedItem->BackingClass == InTreeItem->BackingClass)
244   Если (!InTreeItem->IsLeaf())
246     Возвращает EItemDropZone::BelowItem
249   Возвращает InItemDropZone == EItemDropZone::OntoItem ? EItemDropZone::AboveItem : InItemDropZone
252 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-455274"></a>

## SMediaTreeItemRow::HandleAcceptDrop

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 256 · function

```
FReply SMediaTreeItemRow::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone InItemDropZone,SMediaProfileSourcesTreeView::FMediaTreeItemPtr InTreeItem)
```

AST · строки 256–281

```
258 Объявляет — TSharedPtr<FMediaDragDropOp> DragDropOp = DragDropEvent.GetOperationAs<FMediaDragDropOp>();
260 Если (!DragDropOp.IsValid() || !DragDropOp->DraggedItem.IsValid())
262   Возвращает FReply::Unhandled()
265 Если (OnMoveMediaItem.IsBound())
267   Объявляет — int32 DestIndex = InItemDropZone == EItemDropZone::AboveItem ? InTreeItem->Index: InTreeItem->Index + 1;
271   Если (InTreeItem->Index > DragDropOp->DraggedItem.Pin()->Index)
273     Операция — --DestIndex
276   Вызывает OnMoveMediaItem.Execute(DragDropOp->DraggedItem.Pin(), DestIndex)
277   Возвращает FReply::Handled()
280 Возвращает FReply::Unhandled()
```

<a id="sym-455275"></a>

## SMediaSourcesFilterBar::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 303 · function

```
SMediaSourcesFilterBar::SLATE_BEGIN_ARGS(SMediaSourcesFilterBar)
```

AST · строки 303–304

```
304 Пустое тело функции.
```

<a id="sym-455276"></a>

## SMediaSourcesFilterBar::SLATE_EVENT

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 305 · function

```
SMediaSourcesFilterBar::SLATE_EVENT(SMediaSourcesFilterBar<TFilterType>::FOnFilterChanged,OnFilterChanged)
```

Границы Ctags · строки 305–317

```
311 Объявляет — typename SBasicFilterBar<TFilterType>::FArguments Args;
312 Записывает в Args._OnFilterChanged значение InArgs._OnFilterChanged
313 Записывает в Args._CustomFilters значение InArgs._CustomFilters
314 Записывает в Args._UseSectionsForCategories значение true
316 Вызывает SBasicFilterBar<TFilterType>::Construct(Args.FilterPillStyle(EFilterPillStyle::Basic))
```

<a id="sym-455277"></a>

## SMediaSourcesFilterBar::MakeAddFilterMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 320 · function

```
TSharedRef<SWidget> SMediaSourcesFilterBar::MakeAddFilterMenu()
```

AST · строки 320–348

```
322 Объявляет — const FName FilterMenuName = "MediaSourcesFilterBar.FilterMenu";
323 Если (!UToolMenus::Get()->IsMenuRegistered(FilterMenuName))
325   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(FilterMenuName);
326   Записывает в Menu->bShouldCloseWindowAfterMenuSelection значение true
327   Записывает в Menu->bCloseSelfOnly значение true
329   Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (UFilterBarContext* Context = InMenu->FindContext<UFilterBarContext>()) { Context->PopulateFilterMenu.ExecuteIfBound(InMenu); Context->OnExtendAddFilterMenu.ExecuteIfBound(InMenu); } }))
339 Объявляет — UFilterBarContext* FilterBarContext = NewObject<UFilterBarContext>();
340 Записывает в FilterBarContext->PopulateFilterMenu значение FOnPopulateAddFilterMenu::CreateLambda([this](UToolMenu* Menu) { Super::PopulateCommonFilterSections(Menu); Super::PopulateCustomFilters(Menu); })
345 Объявляет — FToolMenuContext ToolMenuContext(FilterBarContext);
347 Возвращает UToolMenus::Get()->GenerateWidget(FilterMenuName, ToolMenuContext)
```

<a id="sym-455278"></a>

## SMediaSourcesFilterBar::MakeAddFilterMenu::__anonbd7414c20202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 330 · function

```
SMediaSourcesFilterBar::MakeAddFilterMenu::__anonbd7414c20202(UToolMenu* InMenu)
```

Лямбда AST · строки 330–336

```
329 Захват лямбды — []
331 Если (UFilterBarContext* Context = InMenu->FindContext<UFilterBarContext>())
333   Вызывает Context->PopulateFilterMenu.ExecuteIfBound(InMenu)
334   Вызывает Context->OnExtendAddFilterMenu.ExecuteIfBound(InMenu)
```

<a id="sym-455279"></a>

## SMediaSourcesFilterBar::MakeAddFilterMenu::__anonbd7414c20302

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 341 · function

```
SMediaSourcesFilterBar::MakeAddFilterMenu::__anonbd7414c20302(UToolMenu* Menu)
```

Лямбда AST · строки 341–344

```
340 Захват лямбды — [this]
342 Вызывает Super::PopulateCommonFilterSections(Menu)
343 Вызывает Super::PopulateCustomFilters(Menu)
```

<a id="sym-455280"></a>

## SMediaProfileSourcesToolbar::DECLARE_DELEGATE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 360 · function

```
FOnFilterChanged SMediaProfileSourcesToolbar::DECLARE_DELEGATE(FOnMediaSourceAdded)
```

Границы Ctags · строки 360–363

```
363 Пустое тело функции.
```

<a id="sym-455281"></a>

## SMediaProfileSourcesToolbar::SLATE_EVENT

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 364 · function

```
SMediaProfileSourcesToolbar::SLATE_EVENT(FOnFilterChanged,OnFilterChanged)
```

Границы Ctags · строки 364–445

```
371 Записывает в MediaProfile значение InMediaProfile
372 Записывает в OnFilterChanged значение InArgs._OnFilterChanged
373 Записывает в OnMediaSourceAdded значение InArgs._OnMediaSourceAdded
374 Записывает в OnMediaOutputAdded значение InArgs._OnMediaOutputAdded
376 Вызывает InitializeFilters()
378 Записывает в FilterBar значение SNew(SMediaSourcesFilterBar<FFilterType>) .CustomFilters(CustomFilters) .OnFilterChanged(this, &SMediaProfileSourcesToolbar::FilterChanged)
382 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 4.0f, 0.0f) [ SNew(SPositiveActionButton) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddMediaButtonLabel", "Add")) .ToolTipText(LOCTEXT("AddMediaButtonToolTip", "Add new media source or media output")) .OnGetMenuContent(this, &SMediaProfileSourcesToolbar::GetAddMediaMenuContent) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 0.0f) .AutoWidth() [ SMediaSourcesFilterBar<FFilterType>::MakeAddFilterButton(FilterBar.ToSharedRef()) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SFilterSearchBox) .HintText(LOCTEXT("FilterSearch", "Search...")) .ToolTipText(LOCTEXT("FilterSearchHint", "Type here to search for specific media sources or outputs")) .OnTextChanged_Lambda([this](const FText& InText) { MediaTreeTextFilter->SetRawFilterText(InText); }) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButtonWithIcon") //.OnGetMenuContent( this, &SSceneOutliner::GetViewButtonContent, Mode->ShowFilterOptions()) .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] ] ] +SVerticalBox::Slot() .AutoHeight() [ FilterBar.ToSharedRef() ] ]
```

<a id="sym-455282"></a>

## SMediaProfileSourcesToolbar::SLATE_EVENT::__anonbd7414c20402

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 417 · function

```
SMediaProfileSourcesToolbar::SLATE_EVENT::__anonbd7414c20402(const FText& InText)
```

Лямбда AST · строки 417–419

```
416 Захват лямбды — [this]
418 Вызывает MediaTreeTextFilter->SetRawFilterText(InText)
```

<a id="sym-455283"></a>

## SMediaProfileSourcesToolbar::ItemPassesFilters

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 447 · function

```
bool SMediaProfileSourcesToolbar::ItemPassesFilters(const FFilterType & InItem) const
```

AST · строки 447–471

```
450 Объявляет — auto PassesAnyFilterBarFilter = [this](const FFilterType& InItem) { TSharedPtr<TFilterCollection<FFilterType>> FilterCollection = FilterBar->GetAllActiveFilters(); const int32 NumFilters = FilterCollection->Num(); if (NumFilters == 0) { return true; } for (const TSharedPtr<IFilter<FFilterType>>& Filter : *FilterCollection.Get()) { if (Filter->PassesFilter(InItem)) { return true; } } return false; };
470 Возвращает MediaTreeTextFilter->PassesFilter(InItem) && PassesAnyFilterBarFilter(InItem)
```

<a id="sym-455284"></a>

## SMediaProfileSourcesToolbar::ItemPassesFilters::__anonbd7414c20502

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 451 · function

```
SMediaProfileSourcesToolbar::ItemPassesFilters::__anonbd7414c20502(const FFilterType& InItem)
```

Лямбда AST · строки 451–468

```
450 Захват лямбды — [this]
452 Объявляет — TSharedPtr<TFilterCollection<FFilterType>> FilterCollection = FilterBar->GetAllActiveFilters();
453 Объявляет — const int32 NumFilters = FilterCollection->Num();
454 Если (NumFilters == 0)
456   Возвращает true
459 Перебор — for (const TSharedPtr<IFilter<FFilterType>>& Filter : *FilterCollection.Get())
461   Если (Filter->PassesFilter(InItem))
463     Возвращает true
467 Возвращает false
```

<a id="sym-455285"></a>

## SMediaProfileSourcesToolbar::InitializeFilters

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 475 · function

```
void SMediaProfileSourcesToolbar::InitializeFilters()
```

AST с фрагментами · строки 475–590

```
479 Объявляет — TSharedPtr<FFilterCategory> BasicFiltersCategory = MakeShared<FFilterCategory>(LOCTEXT("BasicFiltersCategory", "Basic"), FText::GetEmpty());
481 Объявляет — TSharedPtr<FGenericFilter<FFilterType>> MediaSourcesFilter = MakeShared<FGenericFilter<FFilterType>>( BasicFiltersCategory, TEXT("MediaSourcesFilter"), LOCTEXT("MediaSourcesFilterName", "Sources"), FGenericFilter<FFilterType>::FOnItemFiltered::CreateLambda([](FFilterType InItem) { if (!InItem.IsValid()) { return false; } return InItem->BackingObject.IsValid() && InItem->BackingObject->IsA<UMediaSource>(); }));
495 Вызывает MediaSourcesFilter->SetToolTipText(LOCTEXT("MediaSourcesFilter", "Only show media sources"))
496 Вызывает CustomFilters.Add(MediaSourcesFilter.ToSharedRef())
498 Объявляет — TSharedPtr<FGenericFilter<FFilterType>> MediaOutputsFilter = MakeShared<FGenericFilter<FFilterType>>( BasicFiltersCategory, TEXT("MediaOutputsFilter"), LOCTEXT("MediaOutputsFilterName", "Outputs"), FGenericFilter<FFilterType>::FOnItemFiltered::CreateLambda([](FFilterType InItem) { if (!InItem.IsValid()) { return false; } return InItem->BackingObject.IsValid() && InItem->BackingObject->IsA<UMediaOutput>(); }));
512 Вызывает MediaOutputsFilter->SetToolTipText(LOCTEXT("MediaOutputsFilter", "Only show media outputs"))
513 Вызывает CustomFilters.Add(MediaOutputsFilter.ToSharedRef())
518 Объявляет — TSharedPtr<FFilterCategory> SourceFiltersCategory = MakeShared<FFilterCategory>(LOCTEXT("SourceFiltersCategory", "Media Sources"), FText::GetEmpty());
520 Объявляет — TArray<UClass*> ChildClasses;
521 Вызывает GetDerivedClasses(UMediaSource::StaticClass(), ChildClasses)
523 Перебор — for (UClass* ChildClass : ChildClasses)
525   Если (ChildClass->HasAnyClassFlags(CLASS_Abstract))
527     Переходит к следующей итерации — continue;
530   Объявляет — TSharedPtr<FGenericFilter<FFilterType>> MediaSourceSubclassFilter = MakeShared<FGenericFilter<FFilterType>>( SourceFiltersCategory, FString::Format(TEXT("{0}ClassFilter"), { ChildClass->GetName() }), FText::Format(LOCTEXT("MediaSourceSubclassFilterName", "{0}"), ChildClass->GetDisplayNameText()), FGenericFilter<FFilterType>::FOnItemFiltered::CreateLambda([ChildClass](FFilterType InItem) { if (!InItem.IsValid()) { return false; } return InItem->BackingObject.IsValid() && InItem->BackingObject->IsA(ChildClass); }));
544   Вызывает CustomFilters.Add(MediaSourceSubclassFilter.ToSharedRef())
550 Объявляет — TSharedPtr<FFilterCategory> OutputFiltersCategory = MakeShared<FFilterCategory>(LOCTEXT("OutputFiltersCategory", "Media Outputs"), FText::GetEmpty());
552 Объявляет — TArray<UClass*> ChildClasses;
553 Вызывает GetDerivedClasses(UMediaOutput::StaticClass(), ChildClasses)
555 Перебор — for (UClass* ChildClass : ChildClasses)
557   Если (ChildClass->HasAnyClassFlags(CLASS_Abstract))
559     Переходит к следующей итерации — continue;
562   Объявляет — TSharedPtr<FGenericFilter<FFilterType>> MediaOutputSubclassFilter = MakeShared<FGenericFilter<FFilterType>>( OutputFiltersCategory, FString::Format(TEXT("{0}ClassFilter"), { ChildClass->GetName() }), FText::Format(LOCTEXT("MediaOutputSubclassFilterName", "{0}"), ChildClass->GetDisplayNameText()), FGenericFilter<FFilterType>::FOnItemFiltered::CreateLambda([ChildClass](FFilterType InItem) { if (!InItem.IsValid()) { return false; } return InItem->BackingObject.IsValid() && InItem->BackingObject->IsA(ChildClass); }));
576   Вызывает CustomFilters.Add(MediaOutputSubclassFilter.ToSharedRef())
580 Записывает в MediaTreeTextFilter значение MakeShared<FMediaTreeFilter>(FMediaTreeFilter::FItemToStringArray::CreateLambda([](const FFilterType& InItem, OUT TArray<FString>& OutStrings) { if (InItem.IsValid()) { OutStrings.Add(InItem->Label.ToString()); OutStrings.Add(InItem->Type.ToString()); OutStrings.Add(InItem->Configuration.ToString()); } }))
589 Вызывает MediaTreeTextFilter->OnChanged().AddSP(this, &SMediaProfileSourcesToolbar::FilterChanged)
```

<a id="sym-455286"></a>

## SMediaProfileSourcesToolbar::InitializeFilters::__anonbd7414c20602

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 486 · function

```
SMediaProfileSourcesToolbar::InitializeFilters::__anonbd7414c20602(FFilterType InItem)
```

Лямбда AST · строки 486–493

```
485 Захват лямбды — []
487 Если (!InItem.IsValid())
489   Возвращает false
492 Возвращает InItem->BackingObject.IsValid() && InItem->BackingObject->IsA<UMediaSource>()
```

<a id="sym-455287"></a>

## SMediaProfileSourcesToolbar::InitializeFilters::__anonbd7414c20702

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 503 · function

```
SMediaProfileSourcesToolbar::InitializeFilters::__anonbd7414c20702(FFilterType InItem)
```

Лямбда AST · строки 503–510

```
502 Захват лямбды — []
504 Если (!InItem.IsValid())
506   Возвращает false
509 Возвращает InItem->BackingObject.IsValid() && InItem->BackingObject->IsA<UMediaOutput>()
```

<a id="sym-455288"></a>

## SMediaProfileSourcesToolbar::InitializeFilters::__anonbd7414c20802

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 535 · function

```
SMediaProfileSourcesToolbar::InitializeFilters::__anonbd7414c20802(FFilterType InItem)
```

Лямбда AST · строки 535–542

```
534 Захват лямбды — [ChildClass]
536 Если (!InItem.IsValid())
538   Возвращает false
541 Возвращает InItem->BackingObject.IsValid() && InItem->BackingObject->IsA(ChildClass)
```

<a id="sym-455289"></a>

## SMediaProfileSourcesToolbar::InitializeFilters::__anonbd7414c20902

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 567 · function

```
SMediaProfileSourcesToolbar::InitializeFilters::__anonbd7414c20902(FFilterType InItem)
```

Лямбда AST · строки 567–574

```
566 Захват лямбды — [ChildClass]
568 Если (!InItem.IsValid())
570   Возвращает false
573 Возвращает InItem->BackingObject.IsValid() && InItem->BackingObject->IsA(ChildClass)
```

<a id="sym-455290"></a>

## SMediaProfileSourcesToolbar::InitializeFilters::__anonbd7414c20a02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 581 · function

```
SMediaProfileSourcesToolbar::InitializeFilters::__anonbd7414c20a02(const FFilterType& InItem, OUT TArray<FString>& OutStrings)
```

Лямбда AST · строки 581–588

```
580 Захват лямбды — []
582 Если (InItem.IsValid())
584   Вызывает OutStrings.Add(InItem->Label.ToString())
585   Вызывает OutStrings.Add(InItem->Type.ToString())
586   Вызывает OutStrings.Add(InItem->Configuration.ToString())
```

<a id="sym-455291"></a>

## SMediaProfileSourcesToolbar::GetAddMediaMenuContent

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 592 · function

```
TSharedRef<SWidget> SMediaProfileSourcesToolbar::GetAddMediaMenuContent()
```

AST · строки 592–610

```
594 Объявляет — constexpr bool bCloseMenuAfterSelection = true;
595 Объявляет — FMenuBuilder MenuBuilder(bCloseMenuAfterSelection, nullptr);
597 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddMediaSourceMenuLabel", "Add Media Source"), LOCTEXT("AddMediaSourceMenuToolTip", "Add a new media source to the profile"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { OnMediaSourceAdded.ExecuteIfBound(); })))
603 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddMediaOutputMenuLabel", "Add Media Output"), LOCTEXT("AddMediaOutputMenuToolTip", "Add a new media output to the profile"), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { OnMediaOutputAdded.ExecuteIfBound(); })))
609 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-455292"></a>

## SMediaProfileSourcesToolbar::GetAddMediaMenuContent::__anonbd7414c20b02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 601 · function

```
SMediaProfileSourcesToolbar::GetAddMediaMenuContent::__anonbd7414c20b02()
```

Лямбда AST · строки 601–601

```
601 Захват лямбды — [this]
601 Вызывает OnMediaSourceAdded.ExecuteIfBound()
```

<a id="sym-455293"></a>

## SMediaProfileSourcesToolbar::GetAddMediaMenuContent::__anonbd7414c20c02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 607 · function

```
SMediaProfileSourcesToolbar::GetAddMediaMenuContent::__anonbd7414c20c02()
```

Лямбда AST · строки 607–607

```
607 Захват лямбды — [this]
607 Вызывает OnMediaOutputAdded.ExecuteIfBound()
```

<a id="sym-455294"></a>

## SMediaProfileSourcesToolbar::FilterChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 612 · function

```
void SMediaProfileSourcesToolbar::FilterChanged()
```

Передаёт управление OnFilterChanged.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 612–615

```
614 Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-455295"></a>

## SMediaProfileSourcesTreeView::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 629 · function

```
void SMediaProfileSourcesTreeView::Construct(const FArguments & InArgs,UMediaProfile * InMediaProfile)
```

AST · строки 629–694

```
631 Записывает в MediaProfile значение InMediaProfile
632 Записывает в OnMediaItemDeleted значение InArgs._OnMediaItemDeleted
633 Записывает в OnSelectedMediaItemsChanged значение InArgs._OnSelectedMediaItemsChanged
635 Записывает в CommandList значение MakeShared<FUICommandList>()
636 Вызывает BindCommands()
638 Вызывает FillMediaTree()
640 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 8.0f, 8.0f, 4.0f) [ SAssignNew(Toolbar, SMediaProfileSourcesToolbar, InMediaProfile) .OnFilterChanged(this, &SMediaProfileSourcesTreeView::OnFilterChanged) .OnMediaSourceAdded(this, &SMediaProfileSourcesTreeView::AddNewMediaSource) .OnMediaOutputAdded(this, &SMediaProfileSourcesTreeView::AddNewMediaOutput) ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(MediaTreeView, STreeView<FMediaTreeItemPtr>) .TreeItemsSource(&MediaTreeItems) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(Column_Index) .DefaultLabel(LOCTEXT("IndexColumnLabel", "#")) .ManualWidth(20.0f) +SHeaderRow::Column(Column_ItemLabel) .DefaultLabel(LOCTEXT("ItemLabelColumnLabel", "Item Label")) .FillWidth(0.33f) +SHeaderRow::Column(Column_ItemType) .DefaultLabel(LOCTEXT("ItemTypeColumnLabel", "Item Type")) .FillWidth(0.33f) +SHeaderRow::Column(Column_Configuration) .DefaultLabel(LOCTEXT("ConfigurationColumnLabel", "Configuration")) .FillWidth(0.33f) ) .OnGetChildren(this, &SMediaProfileSourcesTreeView::GetTreeItemChildren) .OnGenerateRow(this, &SMediaProfileSourcesTreeView::GenerateTreeItemRow) .OnContextMenuOpening(this, &SMediaProfileSourcesTreeView::CreateContextMenu) .OnSelectionChanged(this, &SMediaProfileSourcesTreeView::OnMediaTreeSelectionChanged) ] ]
687 Перебор — for (const FMediaTreeItemPtr& TreeItem : MediaTreeItems)
689   Вызывает MediaTreeView->SetItemExpansion(TreeItem, true)
692 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &SMediaProfileSourcesTreeView::OnObjectPropertyChanged)
693 Вызывает GEditor->RegisterForUndo(this)
```

<a id="sym-455296"></a>

## SMediaProfileSourcesTreeView::~SMediaProfileSourcesTreeView

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 696 · function

```
SMediaProfileSourcesTreeView::~SMediaProfileSourcesTreeView()
```

AST · строки 696–700

```
698 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
699 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-455297"></a>

## SMediaProfileSourcesTreeView::OnKeyDown

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 702 · function

```
FReply SMediaProfileSourcesTreeView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 702–710

```
704 Если (this->CommandList->ProcessCommandBindings(InKeyEvent))
706   Возвращает FReply::Handled()
709 Возвращает FReply::Unhandled()
```

<a id="sym-455298"></a>

## SMediaProfileSourcesTreeView::PostUndo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 712 · function

```
void SMediaProfileSourcesTreeView::PostUndo(bool bSuccess)
```

AST · строки 712–718

```
715 Объявляет — constexpr bool bSilent = true;
716 Вызывает GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaSourceProxies(MediaProfile->NumMediaSources(), bSilent)
717 Вызывает GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaOutputProxies(MediaProfile->NumMediaOutputs(), bSilent)
```

<a id="sym-455299"></a>

## SMediaProfileSourcesTreeView::PostRedo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 720 · function

```
void SMediaProfileSourcesTreeView::PostRedo(bool bSuccess)
```

Передаёт управление PostUndo с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 720–723

```
722 Вызывает PostUndo(bSuccess)
```

<a id="sym-455300"></a>

## SMediaProfileSourcesTreeView::BindCommands

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 725 · function

```
void SMediaProfileSourcesTreeView::BindCommands()
```

AST · строки 725–746

```
727 Вызывает CommandList->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SMediaProfileSourcesTreeView::CopySelectedMedia), FCanExecuteAction::CreateSP(this, &SMediaProfileSourcesTreeView::CanCopySelectedMedia))
731 Вызывает CommandList->MapAction(FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &SMediaProfileSourcesTreeView::CutSelectedMedia), FCanExecuteAction::CreateSP(this, &SMediaProfileSourcesTreeView::CanCutSelectedMedia))
735 Вызывает CommandList->MapAction(FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &SMediaProfileSourcesTreeView::PasteSelectedMedia), FCanExecuteAction::CreateSP(this, &SMediaProfileSourcesTreeView::CanPasteSelectedMedia))
739 Вызывает CommandList->MapAction(FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &SMediaProfileSourcesTreeView::DuplicateSelectedMedia), FCanExecuteAction::CreateSP(this, &SMediaProfileSourcesTreeView::CanDuplicateSelectedMedia))
743 Вызывает CommandList->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SMediaProfileSourcesTreeView::DeleteSelectedMedia), FCanExecuteAction::CreateSP(this, &SMediaProfileSourcesTreeView::CanDeleteSelectedMedia))
```

<a id="sym-455301"></a>

## SMediaProfileSourcesTreeView::CopySelectedMedia

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 748 · function

```
void SMediaProfileSourcesTreeView::CopySelectedMedia()
```

AST · строки 748–770

```
750 Объявляет — TArray<UObject*> ObjectsToCopy;
751 Перебор — for (const FMediaTreeItemPtr& SelectedItem : MediaTreeView->GetSelectedItems())
753   Если (SelectedItem->BackingObject.IsValid())
755     Вызывает ObjectsToCopy.Add(SelectedItem->BackingObject.Get())
759 Вызывает UnMarkAllObjects(EObjectMark(OBJECTMARK_TagExp | OBJECTMARK_TagImp))
761 Объявляет — FStringOutputDevice Archive;
762 Объявляет — const FExportObjectInnerContext Context;
764 Перебор — for (UObject* Object : ObjectsToCopy)
766   Вызывает UExporter::ExportToOutputDevice(&Context, Object, nullptr, Archive, TEXT("copy"), 0, PPF_ExportsNotFullyQualified | PPF_Copy | PPF_Delimited, false, nullptr)
769 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Archive)
```

<a id="sym-455302"></a>

## SMediaProfileSourcesTreeView::CanCopySelectedMedia

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 772 · function

```
bool SMediaProfileSourcesTreeView::CanCopySelectedMedia() const
```

AST · строки 772–785

```
774 Объявляет — TArray<FMediaTreeItemPtr> SelectedItems = MediaTreeView->GetSelectedItems();
775 Перебор — for (const FMediaTreeItemPtr& SelectedItem : SelectedItems)
778   Если (SelectedItem->IsLeaf() && SelectedItem->BackingObject.IsValid())
780     Возвращает true
784 Возвращает false
```

<a id="sym-455303"></a>

## SMediaProfileSourcesTreeView::CutSelectedMedia

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 787 · function

```
void SMediaProfileSourcesTreeView::CutSelectedMedia()
```

AST · строки 787–791

```
789 Вызывает CopySelectedMedia()
790 Вызывает DeleteSelectedMedia()
```

<a id="sym-455304"></a>

## SMediaProfileSourcesTreeView::CanCutSelectedMedia

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 793 · function

```
bool SMediaProfileSourcesTreeView::CanCutSelectedMedia() const
```

AST · строки 793–796

```
795 Возвращает CanCopySelectedMedia() && CanDeleteSelectedMedia()
```

<a id="sym-455305"></a>

## FMediaObjectTextFactory::FMediaObjectTextFactory

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 802 · function

```
FMediaObjectTextFactory::FMediaObjectTextFactory()
```

AST · строки 802–802

```
802 Инициализирует — : FCustomizableTextObjectFactory(GWarn)
802 Пустое тело функции.
```

<a id="sym-455306"></a>

## FMediaObjectTextFactory::CanCreateClass

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 804 · function

```
bool FMediaObjectTextFactory::CanCreateClass(UClass * ObjectClass,bool & bOmitSubObjs) const
```

AST · строки 804–810

```
806 Объявляет — const bool bIsMediaSource = ObjectClass->IsChildOf(UMediaSource::StaticClass());
807 Объявляет — const bool bIsMediaOutput = ObjectClass->IsChildOf(UMediaOutput::StaticClass());
809 Возвращает bIsMediaSource || bIsMediaOutput
```

<a id="sym-455307"></a>

## FMediaObjectTextFactory::ProcessConstructedObject

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 812 · function

```
void FMediaObjectTextFactory::ProcessConstructedObject(UObject * NewObject)
```

AST · строки 812–824

```
814 Вызывает check(NewObject)
816 Если (UMediaSource* MediaSource = Cast<UMediaSource>(NewObject))
818   Вызывает MediaSources.Add(MediaSource)
820 Иначе
820   Если (UMediaOutput* MediaOutput = Cast<UMediaOutput>(NewObject))
822     Вызывает MediaOutputs.Add(MediaOutput)
```

<a id="sym-455308"></a>

## SMediaProfileSourcesTreeView::PasteSelectedMedia

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 831 · function

```
void SMediaProfileSourcesTreeView::PasteSelectedMedia()
```

AST · строки 831–878

```
833 Если (!MediaProfile.IsValid())
835   Завершает вызов без значения
838 Объявляет — FScopedTransaction PasteMediaTransaction(LOCTEXT("PasteMediaTransaction", "Paste Media"));
839 Вызывает MediaProfile->Modify()
841 Объявляет — FString ClipboardContent;
842 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
844 Объявляет — FMediaObjectTextFactory Factory;
845 Вызывает Factory.ProcessBuffer(GetTransientPackage(), RF_Transactional, ClipboardContent)
847 Объявляет — int32 NumSourcesAdded = 0;
848 Перебор — for (UMediaSource* MediaSourceToCopy : Factory.MediaSources)
850   Объявляет — UMediaSource* MediaSource = DuplicateObject(MediaSourceToCopy, MediaProfile.Get());
851   Вызывает MediaProfile->AddMediaSource(MediaSource)
852   Операция — ++NumSourcesAdded
855 Объявляет — int32 NumOutputsAdded = 0;
856 Перебор — for (UMediaOutput* MediaOutputToCopy : Factory.MediaOutputs)
858   Объявляет — UMediaOutput* MediaOutput = DuplicateObject(MediaOutputToCopy, MediaProfile.Get());
859   Вызывает MediaProfile->AddMediaOutput(MediaOutput)
860   Операция — ++NumOutputsAdded
864 Объявляет — constexpr bool bSilent = true;
865 Если (NumSourcesAdded > 0)
867   Вызывает GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaSourceProxies(MediaProfile->NumMediaSources(), bSilent)
870 Если (NumOutputsAdded > 0)
872   Вызывает GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaOutputProxies(MediaProfile->NumMediaOutputs(), bSilent)
875 Вызывает MediaSourcesTreeView::TrySaveMediaProfileSettings()
877 Вызывает FillMediaTree()
```

<a id="sym-455309"></a>

## SMediaProfileSourcesTreeView::CanPasteSelectedMedia

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 880 · function

```
bool SMediaProfileSourcesTreeView::CanPasteSelectedMedia() const
```

AST · строки 880–893

```
883 Объявляет — FString ClipboardContent;
884 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
885 Если (!ClipboardContent.IsEmpty())
887   Объявляет — FMediaObjectTextFactory Factory;
888   Вызывает Factory.ProcessBuffer(GetTransientPackage(), RF_Transactional, ClipboardContent)
889   Возвращает Factory.MediaSources.Num() > 0 || Factory.MediaOutputs.Num() > 0
892 Возвращает false
```

<a id="sym-455310"></a>

## SMediaProfileSourcesTreeView::DuplicateSelectedMedia

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 895 · function

```
void SMediaProfileSourcesTreeView::DuplicateSelectedMedia()
```

AST · строки 895–899

```
897 Вызывает CopySelectedMedia()
898 Вызывает PasteSelectedMedia()
```

<a id="sym-455311"></a>

## SMediaProfileSourcesTreeView::CanDuplicateSelectedMedia

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 901 · function

```
bool SMediaProfileSourcesTreeView::CanDuplicateSelectedMedia() const
```

Возвращает результат CanCopySelectedMedia без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 901–904

```
903 Возвращает CanCopySelectedMedia()
```

<a id="sym-455312"></a>

## SMediaProfileSourcesTreeView::DeleteSelectedMedia

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 906 · function

```
void SMediaProfileSourcesTreeView::DeleteSelectedMedia()
```

AST · строки 906–987

```
908 Если (!MediaProfile.IsValid())
910   Завершает вызов без значения
913 Объявляет — TArray<FMediaTreeItemPtr> SelectedItems = MediaTreeView->GetSelectedItems();
915 Объявляет — TArray<int32> SourcesToRemove;
916 Объявляет — TArray<int32> OutputsToRemove;
917 Перебор — for (const FMediaTreeItemPtr& SelectedItem : SelectedItems)
919   Если (SelectedItem->BackingClass.IsValid())
921     Если (SelectedItem->BackingClass.Get() == UMediaSource::StaticClass())
923       Вызывает SourcesToRemove.Add(SelectedItem->Index)
925     Иначе
925       Если (SelectedItem->BackingClass.Get() == UMediaOutput::StaticClass())
927         Вызывает OutputsToRemove.Add(SelectedItem->Index)
932 Если (SourcesToRemove.Num() == 0 && OutputsToRemove.Num() == 0)
934   Завершает вызов без значения
937 Вызывает MediaTreeView->ClearSelection()
939 Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteMediaTransaction", "Delete Media"));
940 Вызывает MediaProfile->Modify()
944 Вызывает SourcesToRemove.Sort()
945 Цикл — for (int32 Index = SourcesToRemove.Num() - 1; Index >= 0; --Index)
947   Вызывает OnMediaItemDeleted.ExecuteIfBound(UMediaSource::StaticClass(), SourcesToRemove[Index])
948   Вызывает MediaProfile->RemoveMediaSource(SourcesToRemove[Index])
951 Объявляет — UMediaProfileEditorCaptureSettings* MediaCaptureSettings = FMediaProfileEditor::GetMediaFrameworkCaptureSettings();
953 Объявляет — auto RemoveMediaCaptures = [MediaCaptureSettings](UMediaOutput* MediaOutput) { if (MediaCaptureSettings && MediaOutput) { MediaCaptureSettings->ViewportCaptures.RemoveAll([MediaOutput](const FMediaFrameworkCaptureCameraViewportCameraOutputInfo& ViewportOutputInfo) { return ViewportOutputInfo.MediaOutput == MediaOutput; }); MediaCaptureSettings->RenderTargetCaptures.RemoveAll([MediaOutput](const FMediaFrameworkCaptureRenderTargetCameraOutputInfo& RenderTargetOutputInfo) { return RenderTargetOutputInfo.MediaOutput == MediaOutput; }); MediaCaptureSettings->SaveConfig(); } };
971 Вызывает OutputsToRemove.Sort()
972 Цикл — for (int32 Index = OutputsToRemove.Num() - 1; Index >= 0; --Index)
974   Вызывает OnMediaItemDeleted.ExecuteIfBound(UMediaOutput::StaticClass(), OutputsToRemove[Index])
975   Вызывает RemoveMediaCaptures(MediaProfile->GetMediaOutput(Index))
976   Вызывает MediaProfile->RemoveMediaOutput(OutputsToRemove[Index])
980 Объявляет — constexpr bool bSilent = true;
981 Вызывает GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaSourceProxies(MediaProfile->NumMediaSources(), bSilent)
982 Вызывает GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaOutputProxies(MediaProfile->NumMediaOutputs(), bSilent)
984 Вызывает MediaSourcesTreeView::TrySaveMediaProfileSettings()
986 Вызывает FillMediaTree()
```

<a id="sym-455313"></a>

## SMediaProfileSourcesTreeView::DeleteSelectedMedia::__anonbd7414c20d02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 954 · function

```
SMediaProfileSourcesTreeView::DeleteSelectedMedia::__anonbd7414c20d02(UMediaOutput* MediaOutput)
```

Лямбда AST · строки 954–969

```
953 Захват лямбды — [MediaCaptureSettings]
955 Если (MediaCaptureSettings && MediaOutput)
957   Вызывает MediaCaptureSettings->ViewportCaptures.RemoveAll([MediaOutput](const FMediaFrameworkCaptureCameraViewportCameraOutputInfo& ViewportOutputInfo) { return ViewportOutputInfo.MediaOutput == MediaOutput; })
962   Вызывает MediaCaptureSettings->RenderTargetCaptures.RemoveAll([MediaOutput](const FMediaFrameworkCaptureRenderTargetCameraOutputInfo& RenderTargetOutputInfo) { return RenderTargetOutputInfo.MediaOutput == MediaOutput; })
967   Вызывает MediaCaptureSettings->SaveConfig()
```

<a id="sym-455314"></a>

## SMediaProfileSourcesTreeView::DeleteSelectedMedia::__anonbd7414c20d02::__anonbd7414c20e02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 958 · function

```
SMediaProfileSourcesTreeView::DeleteSelectedMedia::__anonbd7414c20d02::__anonbd7414c20e02(const FMediaFrameworkCaptureCameraViewportCameraOutputInfo& ViewportOutputInfo)
```

Лямбда AST · строки 958–960

```
957 Захват лямбды — [MediaOutput]
959 Возвращает ViewportOutputInfo.MediaOutput == MediaOutput
```

<a id="sym-455315"></a>

## SMediaProfileSourcesTreeView::DeleteSelectedMedia::__anonbd7414c20d02::__anonbd7414c20f02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 963 · function

```
SMediaProfileSourcesTreeView::DeleteSelectedMedia::__anonbd7414c20d02::__anonbd7414c20f02(const FMediaFrameworkCaptureRenderTargetCameraOutputInfo& RenderTargetOutputInfo)
```

Лямбда AST · строки 963–965

```
962 Захват лямбды — [MediaOutput]
964 Возвращает RenderTargetOutputInfo.MediaOutput == MediaOutput
```

<a id="sym-455316"></a>

## SMediaProfileSourcesTreeView::CanDeleteSelectedMedia

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 989 · function

```
bool SMediaProfileSourcesTreeView::CanDeleteSelectedMedia() const
```

AST · строки 989–1000

```
991 Перебор — for (const FMediaTreeItemPtr& SelectedItem : MediaTreeView->GetSelectedItems())
993   Если (SelectedItem->IsLeaf() && SelectedItem->BackingClass.IsValid())
995     Возвращает true
999 Возвращает false
```

<a id="sym-455317"></a>

## SMediaProfileSourcesTreeView::AddNewMediaSource

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 1002 · function

```
void SMediaProfileSourcesTreeView::AddNewMediaSource()
```

AST · строки 1002–1026

```
1004 Если (MediaProfile.IsValid())
1006   Объявляет — const int32 NumSources = MediaProfile->NumMediaSources();
1007   Если (NumSources >= 16)
1009     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("MaxMediaSourcesMessage", "Media profile only supports having up to 16 media sources"))
1010     Завершает вызов без значения
1014   Объявляет — FScopedTransaction AddMediaSourceTransaction(LOCTEXT("AddMediaSourceTransaction", "Add new Media Source"));
1015   Вызывает MediaProfile->Modify()
1016   Вызывает MediaProfile->AddMediaSource(nullptr)
1018   Вызывает GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaSourceProxies(NumSources + 1)
1020   Вызывает MediaSourcesTreeView::TrySaveMediaProfileSettings()
1022   Объявляет — TOptional<TArray<int32>> MediaSourcesToSelect = TArray<int32> { NumSources };
1023   Объявляет — TOptional<TArray<int32>> MediaOutputsToSelect = TOptional<TArray<int32>>();
1024   Вызывает FillMediaTree(MediaSourcesToSelect, MediaOutputsToSelect)
```

<a id="sym-455318"></a>

## SMediaProfileSourcesTreeView::AddNewMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 1028 · function

```
void SMediaProfileSourcesTreeView::AddNewMediaOutput()
```

AST · строки 1028–1052

```
1030 Если (MediaProfile.IsValid())
1032   Объявляет — const int32 NumOutputs = MediaProfile->NumMediaOutputs();
1033   Если (NumOutputs >= 16)
1035     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("MaxMediaOutputsMessage", "Media profile only supports having up to 16 media outputs"))
1036     Завершает вызов без значения
1040   Объявляет — FScopedTransaction AddMediaOutputTransaction(LOCTEXT("AddMediaOutputTransaction", "Add new Media Output"));
1041   Вызывает MediaProfile->Modify()
1042   Вызывает MediaProfile->AddMediaOutput(nullptr)
1044   Вызывает GetMutableDefault<UMediaProfileSettings>()->FillDefaultMediaOutputProxies(NumOutputs + 1)
1046   Вызывает MediaSourcesTreeView::TrySaveMediaProfileSettings()
1048   Объявляет — TOptional<TArray<int32>> MediaSourcesToSelect = TOptional<TArray<int32>>();
1049   Объявляет — TOptional<TArray<int32>> MediaOutputsToSelect = TArray<int32> { NumOutputs };
1050   Вызывает FillMediaTree(MediaSourcesToSelect, MediaOutputsToSelect)
```

<a id="sym-455319"></a>

## SMediaProfileSourcesTreeView::FillMediaTree

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 1054 · function

```
void SMediaProfileSourcesTreeView::FillMediaTree(const TOptional<TArray<int32>> & InMediaSourcesToSelect,const TOptional<TArray<int32>> & InMediaOutputsToSelect)
```

AST · строки 1054–1190

```
1058 Объявляет — TArray<int32> SelectedMediaSources;
1059 Объявляет — TArray<int32> SelectedMediaOutputs;
1060 Вызывает GetSelectedMediaIndexes(SelectedMediaSources, SelectedMediaOutputs, true)
1062 Вызывает MediaTreeItems.Empty()
1064 Если (MediaTreeView.IsValid())
1066   Вызывает MediaTreeView->ClearSelection()
1069 Если (MediaProfile.IsValid())
1071   Объявляет — FMediaTreeItemPtr MediaSourcesTreeItem = MakeShared<FMediaTreeItem>();
1072   Записывает в MediaSourcesTreeItem->Label значение LOCTEXT("MediaSourcesTreeItemLabel", "Media Sources")
1073   Записывает в MediaSourcesTreeItem->BackingClass значение UMediaSource::StaticClass()
1075   Цикл — for (int32 Index = 0; Index < MediaProfile->NumMediaSources(); ++Index)
1077     Объявляет — UMediaSource* MediaSource = MediaProfile->GetMediaSource(Index);
1078     Объявляет — FMediaTreeItemPtr MediaSourceTreeItem = MakeShared<FMediaTreeItem>();
1079     Записывает в MediaSourceTreeItem->BackingClass значение UMediaSource::StaticClass()
1080     Записывает в MediaSourceTreeItem->BackingObject значение MediaSource
1081     Записывает в MediaSourceTreeItem->Index значение Index
1084     Объявляет — bool bIsProxy = false;
1085     Если (UProxyMediaSource* ProxyMediaSource = Cast<UProxyMediaSource>(MediaSource))
1087       Записывает в MediaSource значение ProxyMediaSource->GetLeafMediaSource()
1088       Записывает в bIsProxy значение true
1091     Если (MediaSource)
1093       Записывает в MediaSourceTreeItem->Label значение FText::FromString(MediaProfile->GetLabelForMediaSource(Index))
1094       Записывает в MediaSourceTreeItem->Type значение MediaSource->GetClass()->GetDisplayNameText()
1095       Записывает в MediaSourceTreeItem->Icon значение FSlateIconFinder::FindIconForClass(MediaSource->GetClass()).GetIcon()
1096       Записывает в MediaSourceTreeItem->Configuration значение FText::FromString(MediaSource->GetDescriptionString())
1097       Записывает в MediaSourceTreeItem->bFilteredOut значение Toolbar.IsValid() ? !Toolbar->ItemPassesFilters(MediaSourcesTreeItem) : false
1099     Иначе
1101       Записывает в MediaSourceTreeItem->Label значение bIsProxy ? LOCTEXT("UnconfiguredProxyMediaSourceLabel", "Proxy Media Source not set") : LOCTEXT("NoMediaSourceSetLabel", "No Media Source Set")
1106     Вызывает MediaSourcesTreeItem->Children.Add(MediaSourceTreeItem)
1109   Вызывает MediaTreeItems.Add(MediaSourcesTreeItem)
1111   Объявляет — FMediaTreeItemPtr MediaOutputsTreeItem = MakeShared<FMediaTreeItem>();
1112   Записывает в MediaOutputsTreeItem->Label значение LOCTEXT("MediaOutputsTreeItemLabel", "Media Outputs")
1113   Записывает в MediaOutputsTreeItem->BackingClass значение UMediaOutput::StaticClass()
1115   Цикл — for (int32 Index = 0; Index < MediaProfile->NumMediaOutputs(); ++Index)
1117     Объявляет — UMediaOutput* MediaOutput = MediaProfile->GetMediaOutput(Index);
1118     Объявляет — FMediaTreeItemPtr MediaOutputTreeItem = MakeShared<FMediaTreeItem>();
1119     Записывает в MediaOutputTreeItem->BackingClass значение UMediaOutput::StaticClass()
1120     Записывает в MediaOutputTreeItem->BackingObject значение MediaOutput
1121     Записывает в MediaOutputTreeItem->Index значение Index
1124     Объявляет — bool bIsProxy = false;
1125     Если (UProxyMediaOutput* ProxyMediaOutput = Cast<UProxyMediaOutput>(MediaOutput))
1127       Записывает в MediaOutput значение ProxyMediaOutput->GetLeafMediaOutput()
1128       Записывает в bIsProxy значение true
1131     Если (MediaOutput)
1133       Записывает в MediaOutputTreeItem->Label значение FText::FromString(MediaProfile->GetLabelForMediaOutput(Index))
1134       Записывает в MediaOutputTreeItem->Type значение MediaOutput->GetClass()->GetDisplayNameText()
1135       Записывает в MediaOutputTreeItem->Icon значение FSlateIconFinder::FindIconForClass(MediaOutput->GetClass()).GetIcon()
1136       Записывает в MediaOutputTreeItem->Configuration значение FText::FromString(MediaOutput->GetDescriptionString())
1137       Записывает в MediaOutputTreeItem->bFilteredOut значение Toolbar.IsValid() ? !Toolbar->ItemPassesFilters(MediaSourcesTreeItem) : false
1139     Иначе
1141       Записывает в MediaOutputTreeItem->Label значение bIsProxy ? LOCTEXT("UnconfiguredProxyMediaOutputLabel", "Proxy Media Output not set") : LOCTEXT("NoMediaOutputSetLabel", "No Media Output Set")
1146     Вызывает MediaOutputsTreeItem->Children.Add(MediaOutputTreeItem)
1149   Вызывает MediaTreeItems.Add(MediaOutputsTreeItem)
1152 Если (MediaTreeView.IsValid())
1154   Вызывает MediaTreeView->RequestTreeRefresh()
1156   Перебор — for (const FMediaTreeItemPtr& TreeItem : MediaTreeItems)
1158     Вызывает MediaTreeView->SetItemExpansion(TreeItem, true)
1161   Если (MediaTreeItems.Num() > 0)
1163     Объявляет — const TArray<int32>& SourcesToSelect = InMediaSourcesToSelect.IsSet() ? InMediaSourcesToSelect.GetValue() : SelectedMediaSources;
1164     Перебор — for (int32 SourceIndex : SourcesToSelect)
1166       Если (SourceIndex == INDEX_NONE)
1168         Вызывает MediaTreeView->SetItemSelection(MediaTreeItems[0], true)
1170       Иначе
1170         Если (MediaTreeItems[0]->Children.IsValidIndex(SourceIndex))
1172           Вызывает MediaTreeView->SetItemSelection(MediaTreeItems[0]->Children[SourceIndex], true)
1176     Объявляет — const TArray<int32>& OutputsToSelect = InMediaOutputsToSelect.IsSet() ? InMediaOutputsToSelect.GetValue() : SelectedMediaOutputs;
1177     Перебор — for (int32 OutputIndex : OutputsToSelect)
1179       Если (OutputIndex == INDEX_NONE)
1181         Вызывает MediaTreeView->SetItemSelection(MediaTreeItems[1], true)
1183       Иначе
1183         Если (MediaTreeItems[1]->Children.IsValidIndex(OutputIndex))
1185           Вызывает MediaTreeView->SetItemSelection(MediaTreeItems[1]->Children[OutputIndex], true)
```

<a id="sym-455320"></a>

## SMediaProfileSourcesTreeView::GetSelectedMediaIndexes

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 1192 · function

```
void SMediaProfileSourcesTreeView::GetSelectedMediaIndexes(TArray<int32> & OutSelectedMediaSources,TArray<int32> & OutSelectedMediaOutputs,bool bIncludeGroupIndex)
```

AST · строки 1192–1222

```
1194 Если (!MediaTreeView.IsValid())
1196   Завершает вызов без значения
1199 Объявляет — TArray<FMediaTreeItemPtr> SelectedItems = MediaTreeView->GetSelectedItems();
1201 Перебор — for (const FMediaTreeItemPtr& Item : SelectedItems)
1203   Если (!Item.IsValid())
1205     Переходит к следующей итерации — continue;
1208   Если (!Item->IsLeaf() && !bIncludeGroupIndex)
1210     Переходит к следующей итерации — continue;
1213   Если (Item->BackingClass->IsChildOf<UMediaSource>())
1215     Вызывает OutSelectedMediaSources.Add(Item->Index)
1217   Иначе
1217     Если (Item->BackingClass->IsChildOf<UMediaOutput>())
1219       Вызывает OutSelectedMediaOutputs.Add(Item->Index)
```

<a id="sym-455321"></a>

## SMediaProfileSourcesTreeView::GetTreeItemChildren

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 1224 · function

```
void SMediaProfileSourcesTreeView::GetTreeItemChildren(FMediaTreeItemPtr InTreeItem,TArray<FMediaTreeItemPtr> & OutChildren) const
```

AST · строки 1224–1236

```
1226 Если (InTreeItem.IsValid())
1228   Перебор — for (FMediaTreeItemPtr& Child : InTreeItem->Children)
1230     Если (Child.IsValid() && !Child->bFilteredOut)
1232       Вызывает OutChildren.Add(Child)
```

<a id="sym-455322"></a>

## SMediaProfileSourcesTreeView::GenerateTreeItemRow

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 1238 · function

```
TSharedRef<ITableRow> SMediaProfileSourcesTreeView::GenerateTreeItemRow(FMediaTreeItemPtr InTreeItem,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 1238–1242

```
1240 Возвращает SNew(SMediaTreeItemRow, InOwnerTableView, InTreeItem) .OnMoveMediaItem(this, &SMediaProfileSourcesTreeView::OnMoveMediaItem)
```

<a id="sym-455323"></a>

## SMediaProfileSourcesTreeView::CreateContextMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 1244 · function

```
TSharedPtr<SWidget> SMediaProfileSourcesTreeView::CreateContextMenu()
```

AST · строки 1244–1262

```
1246 Объявляет — const int32 NumItems = MediaTreeView->GetNumItemsSelected();
1247 Если (NumItems >= 1)
1249   Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
1250   Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
1252   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
1253   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
1254   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
1255   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
1256   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
1258   Возвращает MenuBuilder.MakeWidget()
1261 Возвращает SNullWidget::NullWidget
```

<a id="sym-455324"></a>

## SMediaProfileSourcesTreeView::OnObjectPropertyChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 1264 · function

```
void SMediaProfileSourcesTreeView::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 1264–1304

```
1266 Если (!MediaProfile.IsValid())
1268   Завершает вызов без значения
1271 Если (!InObject)
1273   Завершает вызов без значения
1276 Если (MediaProfile != InObject)
1280   Объявляет — bool bFoundMediaItem = false;
1281   Если (UMediaSource* MediaSource = Cast<UMediaSource>(InObject))
1283     Если (MediaProfile->FindMediaSourceIndex(MediaSource) != INDEX_NONE)
1285       Записывает в bFoundMediaItem значение true
1289   Если (UMediaOutput* MediaOutput = Cast<UMediaOutput>(InObject))
1291     Если (MediaProfile->FindMediaOutputIndex(MediaOutput) != INDEX_NONE)
1293       Записывает в bFoundMediaItem значение true
1297   Если (!bFoundMediaItem)
1299     Завершает вызов без значения
1303 Вызывает FillMediaTree()
```

<a id="sym-455325"></a>

## SMediaProfileSourcesTreeView::OnFilterChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 1306 · function

```
void SMediaProfileSourcesTreeView::OnFilterChanged()
```

AST · строки 1306–1325

```
1308 Перебор — for (FMediaTreeItemPtr& TreeItem : MediaTreeItems)
1310   Перебор — for (FMediaTreeItemPtr& ChildItem : TreeItem->Children)
1312     Записывает в ChildItem->bFilteredOut значение !Toolbar->ItemPassesFilters(ChildItem)
1316 Если (MediaTreeView.IsValid())
1318   Вызывает MediaTreeView->RequestTreeRefresh()
1320   Перебор — for (const FMediaTreeItemPtr& TreeItem : MediaTreeItems)
1322     Вызывает MediaTreeView->SetItemExpansion(TreeItem, true)
```

<a id="sym-455326"></a>

## SMediaProfileSourcesTreeView::OnMoveMediaItem

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 1327 · function

```
void SMediaProfileSourcesTreeView::OnMoveMediaItem(TSharedPtr<FMediaTreeItem> InTreeItem,int32 InIndex)
```

AST · строки 1327–1365

```
1329 Если (!MediaProfile.IsValid())
1331   Завершает вызов без значения
1334 Объявляет — const bool bIsMediaSource = InTreeItem->BackingClass->IsChildOf<UMediaSource>();
1335 Объявляет — const FText TransactionText = bIsMediaSource ? LOCTEXT("MoveMediaSourceTransaction", "Move Media Source") : LOCTEXT("MoveMediaOutputTransaction", "Move Media Output");
1337 Объявляет — FScopedTransaction MoveMediaItemTransaction(TransactionText);
1338 Вызывает MediaProfile->Modify()
1340 Объявляет — bool bSuccessful = false;
1341 Если (bIsMediaSource)
1343   Записывает в bSuccessful значение MediaProfile->MoveMediaSource(InTreeItem->Index, InIndex)
1345 Иначе
1347   Записывает в bSuccessful значение MediaProfile->MoveMediaOutput(InTreeItem->Index, InIndex)
1350 Вызывает FillMediaTree()
1353 Если (MediaTreeView.IsValid() && bSuccessful)
1355   Вызывает MediaTreeView->ClearSelection()
1356   Если (bIsMediaSource)
1358     Вызывает MediaTreeView->SetItemSelection(MediaTreeItems[0]->Children[InIndex], true)
1360   Иначе
1362     Вызывает MediaTreeView->SetItemSelection(MediaTreeItems[1]->Children[InIndex], true)
```

<a id="sym-455327"></a>

## SMediaProfileSourcesTreeView::OnMediaTreeSelectionChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.cpp, строка 1367 · function

```
void SMediaProfileSourcesTreeView::OnMediaTreeSelectionChanged(TSharedPtr<FMediaTreeItem> SelectedItem,ESelectInfo::Type SelectionType)
```

AST · строки 1367–1374

```
1369 Объявляет — TArray<int32> SelectedMediaSources;
1370 Объявляет — TArray<int32> SelectedMediaOutputs;
1371 Вызывает GetSelectedMediaIndexes(SelectedMediaSources, SelectedMediaOutputs)
1373 Вызывает OnSelectedMediaItemsChanged.ExecuteIfBound(SelectedMediaSources, SelectedMediaOutputs)
```

<a id="sym-455328"></a>

## SMediaProfileSourcesTreeView::DECLARE_DELEGATE_TwoParams

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 21 · prototype

```
SMediaProfileSourcesTreeView::DECLARE_DELEGATE_TwoParams(FOnMediaItemDeleted,UClass *,int32)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMediaItemDeleted,UClass *,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-455329"></a>

## SMediaProfileSourcesTreeView::FMediaTreeItem::IsLeaf

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 39 · function

```
bool SMediaProfileSourcesTreeView::FMediaTreeItem::IsLeaf() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 39–39

```
39 Возвращает Index != INDEX_NONE
```

<a id="sym-455330"></a>

## SMediaProfileSourcesTreeView::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 50 · function

```
SMediaProfileSourcesTreeView::SLATE_BEGIN_ARGS(SMediaProfileSourcesTreeView)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-455331"></a>

## SMediaProfileSourcesTreeView::SLATE_EVENT

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 51 · prototype

```
SMediaProfileSourcesTreeView::SLATE_EVENT(FOnMediaItemDeleted,OnMediaItemDeleted)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-455332"></a>

## SMediaProfileSourcesTreeView::OnKeyDown

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 59 · prototype

```
FReply SMediaProfileSourcesTreeView::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0456.md#sym-455297)

Комментарий исходника

```
SWidget interface
```

<a id="sym-455333"></a>

## SMediaProfileSourcesTreeView::PostUndo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 63 · prototype

```
void SMediaProfileSourcesTreeView::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0456.md#sym-455298)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-455334"></a>

## SMediaProfileSourcesTreeView::PostRedo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 64 · prototype

```
void SMediaProfileSourcesTreeView::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0456.md#sym-455299)

<a id="sym-455335"></a>

## SMediaProfileSourcesTreeView::BindCommands

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 69 · prototype

```
void SMediaProfileSourcesTreeView::BindCommands()
```

[Разбор связанной реализации](symbols-0456.md#sym-455300)

Комментарий исходника

```
Initializes and binds the command list to event handlers
```

<a id="sym-455336"></a>

## SMediaProfileSourcesTreeView::CopySelectedMedia

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 72 · prototype

```
void SMediaProfileSourcesTreeView::CopySelectedMedia()
```

[Разбор связанной реализации](symbols-0456.md#sym-455301)

Комментарий исходника

```
Tree item context menu handlers
```

<a id="sym-455337"></a>

## SMediaProfileSourcesTreeView::CanCopySelectedMedia

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 73 · prototype

```
bool SMediaProfileSourcesTreeView::CanCopySelectedMedia() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455302)

<a id="sym-455338"></a>

## SMediaProfileSourcesTreeView::CutSelectedMedia

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 74 · prototype

```
void SMediaProfileSourcesTreeView::CutSelectedMedia()
```

[Разбор связанной реализации](symbols-0456.md#sym-455303)

<a id="sym-455339"></a>

## SMediaProfileSourcesTreeView::CanCutSelectedMedia

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 75 · prototype

```
bool SMediaProfileSourcesTreeView::CanCutSelectedMedia() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455304)

<a id="sym-455340"></a>

## SMediaProfileSourcesTreeView::PasteSelectedMedia

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 76 · prototype

```
void SMediaProfileSourcesTreeView::PasteSelectedMedia()
```

[Разбор связанной реализации](symbols-0456.md#sym-455308)

<a id="sym-455341"></a>

## SMediaProfileSourcesTreeView::CanPasteSelectedMedia

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 77 · prototype

```
bool SMediaProfileSourcesTreeView::CanPasteSelectedMedia() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455309)

<a id="sym-455342"></a>

## SMediaProfileSourcesTreeView::DuplicateSelectedMedia

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 78 · prototype

```
void SMediaProfileSourcesTreeView::DuplicateSelectedMedia()
```

[Разбор связанной реализации](symbols-0456.md#sym-455310)

<a id="sym-455343"></a>

## SMediaProfileSourcesTreeView::CanDuplicateSelectedMedia

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 79 · prototype

```
bool SMediaProfileSourcesTreeView::CanDuplicateSelectedMedia() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455311)

<a id="sym-455344"></a>

## SMediaProfileSourcesTreeView::DeleteSelectedMedia

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 80 · prototype

```
void SMediaProfileSourcesTreeView::DeleteSelectedMedia()
```

[Разбор связанной реализации](symbols-0456.md#sym-455312)

<a id="sym-455345"></a>

## SMediaProfileSourcesTreeView::CanDeleteSelectedMedia

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 81 · prototype

```
bool SMediaProfileSourcesTreeView::CanDeleteSelectedMedia() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455316)

<a id="sym-455346"></a>

## SMediaProfileSourcesTreeView::AddNewMediaSource

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 84 · prototype

```
void SMediaProfileSourcesTreeView::AddNewMediaSource()
```

[Разбор связанной реализации](symbols-0456.md#sym-455317)

Комментарий исходника

```
Adds a new empty media source to the media profile
```

<a id="sym-455347"></a>

## SMediaProfileSourcesTreeView::AddNewMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 87 · prototype

```
void SMediaProfileSourcesTreeView::AddNewMediaOutput()
```

[Разбор связанной реализации](symbols-0456.md#sym-455318)

Комментарий исходника

```
Adds a new empty media output to the media profile
```

<a id="sym-455348"></a>

## SMediaProfileSourcesTreeView::FillMediaTree

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 90 · prototype

```
void SMediaProfileSourcesTreeView::FillMediaTree(const TOptional<TArray<int32>> & InMediaSourcesToSelect=TOptional<TArray<int32>> (),const TOptional<TArray<int32>> & InMediaOutputsToSelect=TOptional<TArray<int32>> ())
```

[Разбор связанной реализации](symbols-0456.md#sym-455319)

Комментарий исходника

```
Recreates the tree view's source list from the current media profile's list of sources and outputs
```

<a id="sym-455349"></a>

## SMediaProfileSourcesTreeView::GetSelectedMediaIndexes

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 93 · prototype

```
void SMediaProfileSourcesTreeView::GetSelectedMediaIndexes(TArray<int32> & OutSelectedMediaSources,TArray<int32> & OutSelectedMediaOutputs,bool bIncludeGroupIndex=false)
```

[Разбор связанной реализации](symbols-0456.md#sym-455320)

Комментарий исходника

```
Converts the selected tree items to a list of indexes of the selected media sources and outputs in the media profile
```

<a id="sym-455350"></a>

## SMediaProfileSourcesTreeView::GetTreeItemChildren

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 96 · prototype

```
void SMediaProfileSourcesTreeView::GetTreeItemChildren(FMediaTreeItemPtr InTreeItem,TArray<FMediaTreeItemPtr> & OutChildren) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455321)

Комментарий исходника

```
TreeView event handlers
```

<a id="sym-455351"></a>

## SMediaProfileSourcesTreeView::GenerateTreeItemRow

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 97 · prototype

```
TSharedRef<ITableRow> SMediaProfileSourcesTreeView::GenerateTreeItemRow(FMediaTreeItemPtr InTreeItem,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0456.md#sym-455322)

<a id="sym-455352"></a>

## SMediaProfileSourcesTreeView::CreateContextMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 98 · prototype

```
TSharedPtr<SWidget> SMediaProfileSourcesTreeView::CreateContextMenu()
```

[Разбор связанной реализации](symbols-0456.md#sym-455323)

<a id="sym-455353"></a>

## SMediaProfileSourcesTreeView::OnObjectPropertyChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 101 · prototype

```
void SMediaProfileSourcesTreeView::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0456.md#sym-455324)

Комментарий исходника

```
Raised when an object property is changed. Used to monitor changes to the media profile and update the media tree view accordingly
```

<a id="sym-455354"></a>

## SMediaProfileSourcesTreeView::OnFilterChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 104 · prototype

```
void SMediaProfileSourcesTreeView::OnFilterChanged()
```

[Разбор связанной реализации](symbols-0456.md#sym-455325)

Комментарий исходника

```
Raised when the filter has changed in the toolbar, updates the tree view's source list to show only filtered items
```

<a id="sym-455355"></a>

## SMediaProfileSourcesTreeView::OnMoveMediaItem

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 107 · prototype

```
void SMediaProfileSourcesTreeView::OnMoveMediaItem(TSharedPtr<FMediaTreeItem> InTreeItem,int32 InIndex)
```

[Разбор связанной реализации](symbols-0456.md#sym-455326)

Комментарий исходника

```
Raised when a media tree item is moved
```

<a id="sym-455356"></a>

## SMediaProfileSourcesTreeView::OnMediaTreeSelectionChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileSourcesTreeView.h, строка 109 · prototype

```
void SMediaProfileSourcesTreeView::OnMediaTreeSelectionChanged(TSharedPtr<FMediaTreeItem> SelectedItem,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0456.md#sym-455327)

<a id="sym-455357"></a>

## SMediaProfileViewport::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 18 · function

```
void SMediaProfileViewport::Construct(const FArguments & InArgs,const TSharedPtr<FMediaProfileEditor> InOwningEditor)
```

AST · строки 18–28

```
20 Записывает в MediaProfileEditor значение InOwningEditor
22 Вызывает BindCommands()
24 Операция — ChildSlot [ SAssignNew(LayoutContainer, SOverlay) ]
```

<a id="sym-455358"></a>

## SMediaProfileViewport::SetSelectedMediaItems

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 30 · function

```
void SMediaProfileViewport::SetSelectedMediaItems(const TArray<int32> & InSelectedMediaSourceIndices,const TArray<int32> & InSelectedMediaOutputIndices)
```

AST · строки 30–152

```
32 Объявляет — UMediaProfile* MediaProfile = nullptr;
33 Если (MediaProfileEditor.IsValid())
35   Записывает в MediaProfile значение MediaProfileEditor.Pin()->GetMediaProfile()
38 Если (!MediaProfile)
40   Завершает вызов без значения
43 Объявляет — TArray<int32> MediaSourceIndices = InSelectedMediaSourceIndices;
44 Объявляет — TArray<int32> MediaOutputIndices = InSelectedMediaOutputIndices;
48 Перебор — for (const FPanelContent& Panel : PanelContents)
50   Если (Panel.bIsLocked)
52     Если (Panel.MediaType->IsChildOf(UMediaSource::StaticClass()))
54       Вызывает MediaSourceIndices.Remove(Panel.MediaItemIndex)
56     Иначе
56       Если (Panel.MediaType->IsChildOf(UMediaOutput::StaticClass()))
58         Вызывает MediaOutputIndices.Remove(Panel.MediaItemIndex)
63 Объявляет — constexpr int32 MaxNumPanels = 4;
64 Объявляет — const int NumMediaItems = MediaSourceIndices.Num() + MediaOutputIndices.Num();
65 Объявляет — int32 PanelIndex = 0;
67 Цикл — for (int32 Index = 0; Index < NumMediaItems; ++Index)
69   Цикл с условием — while (PanelIndex < PanelContents.Num() && PanelContents[PanelIndex].bIsLocked)
71     Операция — ++PanelIndex
74   Если (PanelIndex >= MaxNumPanels)
76     Выходит из ближайшего цикла или switch — break;
79   Объявляет — const int32 MediaItemIndex = Index < MediaSourceIndices.Num() ? MediaSourceIndices[Index] : MediaOutputIndices[Index - MediaSourceIndices.Num()];
81   Объявляет — UClass* MediaType;
82   Если (Index < MediaSourceIndices.Num())
84     Если (UMediaSource* MediaSource = MediaProfile->GetMediaSource(MediaItemIndex))
86       Записывает в MediaType значение MediaSource->GetClass()
88     Иначе
90       Записывает в MediaType значение UMediaSource::StaticClass()
93   Иначе
95     Если (UMediaOutput* MediaOutput = MediaProfile->GetMediaOutput(MediaItemIndex))
97       Записывает в MediaType значение MediaOutput->GetClass()
99     Иначе
101       Записывает в MediaType значение UMediaOutput::StaticClass()
105   Если (PanelIndex >= PanelContents.Num())
107     Объявляет — FPanelContent NewPanel;
108     Записывает в NewPanel.MediaItemIndex значение MediaItemIndex
109     Записывает в NewPanel.MediaType значение MediaType
110     Записывает в NewPanel.Widget значение nullptr
111     Вызывает PanelContents.Add(NewPanel)
113   Иначе
115     Записывает в PanelContents[PanelIndex].MediaItemIndex значение MediaItemIndex
116     Записывает в PanelContents[PanelIndex].MediaType значение MediaType
117     Записывает в PanelContents[PanelIndex].Widget значение nullptr
120   Операция — ++PanelIndex
124 Объявляет — bool bFoundLockedPanel = false;
125 Цикл — for (int32 Index = FMath::Min(PanelContents.Num(), MaxNumPanels) - 1; Index >= PanelIndex; --Index)
127   Если (PanelContents[Index].bIsLocked)
129     Записывает в bFoundLockedPanel значение true
130     Переходит к следующей итерации — continue;
135   Если (bFoundLockedPanel)
137     Записывает в PanelContents[Index].MediaItemIndex значение INDEX_NONE
138     Записывает в PanelContents[Index].MediaType значение nullptr
139     Записывает в PanelContents[PanelIndex].Widget значение nullptr
141   Иначе
143     Вызывает PanelContents.RemoveAt(Index)
147 Записывает в CurrentLayout значение PanelContents.Num() >= 4 ? EViewportLayout::QuadPanel : (EViewportLayout)(PanelContents.Num() - 1)
148 Записывает в CurrentOrientation значение EViewportOrientation::Left
149 Записывает в MaximizedPanelIndex значение INDEX_NONE
151 Вызывает UpdateDisplays()
```

<a id="sym-455359"></a>

## SMediaProfileViewport::ForceClearMediaItem

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 154 · function

```
void SMediaProfileViewport::ForceClearMediaItem(UClass * InMediaType,int32 InMediaItemIndex)
```

AST · строки 154–167

```
156 Перебор — for (FPanelContent& PanelContent : PanelContents)
158   Если (PanelContent.MediaType && PanelContent.MediaType->IsChildOf(InMediaType) && PanelContent.MediaItemIndex == InMediaItemIndex)
160     Записывает в PanelContent.MediaType значение nullptr
161     Записывает в PanelContent.MediaItemIndex значение INDEX_NONE
162     Записывает в PanelContent.bIsLocked значение false
166 Вызывает UpdateDisplays()
```

<a id="sym-455360"></a>

## SMediaProfileViewport::SetPanelContents

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 169 · function

```
void SMediaProfileViewport::SetPanelContents(int32 InPanelIndex,UClass * InMediaItemClass,int32 InMediaItemIndex,bool bRefreshDisplay)
```

AST · строки 169–184

```
171 Если (!PanelContents.IsValidIndex(InPanelIndex))
173   Завершает вызов без значения
176 Записывает в PanelContents[InPanelIndex].MediaItemIndex значение InMediaItemIndex
177 Записывает в PanelContents[InPanelIndex].MediaType значение InMediaItemClass
179 Если (bRefreshDisplay)
181   Записывает в PanelContents[InPanelIndex].Widget значение nullptr
182   Вызывает UpdateDisplays()
```

<a id="sym-455361"></a>

## SMediaProfileViewport::SetPanelLocked

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 186 · function

```
void SMediaProfileViewport::SetPanelLocked(int32 InPanelIndex,bool bInIsLocked)
```

AST · строки 186–194

```
188 Если (!PanelContents.IsValidIndex(InPanelIndex))
190   Завершает вызов без значения
193 Записывает в PanelContents[InPanelIndex].bIsLocked значение bInIsLocked
```

<a id="sym-455362"></a>

## SMediaProfileViewport::IsPanelLocked

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 196 · function

```
bool SMediaProfileViewport::IsPanelLocked(int32 InPanelIndex) const
```

AST · строки 196–204

```
198 Если (!PanelContents.IsValidIndex(InPanelIndex))
200   Возвращает false
203 Возвращает PanelContents[InPanelIndex].bIsLocked
```

<a id="sym-455363"></a>

## SMediaProfileViewport::CanMaximizePanel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 206 · function

```
bool SMediaProfileViewport::CanMaximizePanel(int32 InPanelIndex) const
```

AST · строки 206–211

```
208 Возвращает MaximizedPanelIndex == INDEX_NONE && PanelContents.Num() > 1 && PanelContents.IsValidIndex(InPanelIndex)
```

<a id="sym-455364"></a>

## SMediaProfileViewport::MaximizePanel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 213 · function

```
void SMediaProfileViewport::MaximizePanel(int32 InPanelIndex)
```

AST · строки 213–231

```
215 Записывает в MaximizedPanelIndex значение InPanelIndex
217 Записывает в SavedLayout значение CurrentLayout
218 Записывает в SavedOrientation значение CurrentOrientation
219 Записывает в CurrentLayout значение EViewportLayout::OnePanel
220 Записывает в CurrentOrientation значение EViewportOrientation::Left
222 Вызывает UpdateDisplays()
226 Если (PanelContents.IsValidIndex(MaximizedPanelIndex))
228   Вызывает FSlateApplication::Get().ClearKeyboardFocus()
229   Вызывает FSlateApplication::Get().SetKeyboardFocus(PanelContents[MaximizedPanelIndex].Widget, EFocusCause::SetDirectly)
```

<a id="sym-455365"></a>

## SMediaProfileViewport::IsPanelMaximized

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 233 · function

```
bool SMediaProfileViewport::IsPanelMaximized(int32 InPanelIndex) const
```

AST · строки 233–236

```
235 Возвращает MaximizedPanelIndex != INDEX_NONE && MaximizedPanelIndex == InPanelIndex
```

<a id="sym-455366"></a>

## SMediaProfileViewport::CanRestorePreviousLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 238 · function

```
bool SMediaProfileViewport::CanRestorePreviousLayout() const
```

AST · строки 238–242

```
240 Возвращает MaximizedPanelIndex != INDEX_NONE && PanelContents.Num() > 1
```

<a id="sym-455367"></a>

## SMediaProfileViewport::RestorePreviousLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 244 · function

```
void SMediaProfileViewport::RestorePreviousLayout()
```

AST · строки 244–260

```
246 Объявляет — const int32 PreviousMaximizedPanelIndex = MaximizedPanelIndex;
247 Записывает в MaximizedPanelIndex значение INDEX_NONE
248 Записывает в CurrentLayout значение SavedLayout
249 Записывает в CurrentOrientation значение SavedOrientation
251 Вызывает UpdateDisplays()
255 Если (PanelContents.IsValidIndex(PreviousMaximizedPanelIndex))
257   Вызывает FSlateApplication::Get().ClearKeyboardFocus()
258   Вызывает FSlateApplication::Get().SetKeyboardFocus(PanelContents[PreviousMaximizedPanelIndex].Widget)
```

<a id="sym-455368"></a>

## SMediaProfileViewport::SetImmersivePanel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 262 · function

```
void SMediaProfileViewport::SetImmersivePanel()
```

AST · строки 262–283

```
264 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
265 Если (!ParentWindow.IsValid())
267   Завершает вызов без значения
271 Если (PanelContents.IsEmpty())
273   Завершает вызов без значения
276 Записывает в bImmersive значение true
277 Вызывает ParentWindow->SetFullWindowOverlayContent(LayoutContainer)
281 Вызывает FSlateApplication::Get().ClearKeyboardFocus()
282 Вызывает FSlateApplication::Get().SetKeyboardFocus(PanelContents[0].Widget)
```

<a id="sym-455369"></a>

## SMediaProfileViewport::IsPanelImmersive

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 285 · function

```
bool SMediaProfileViewport::IsPanelImmersive() const
```

AST · строки 285–288

```
287 Возвращает bImmersive
```

<a id="sym-455370"></a>

## SMediaProfileViewport::ClearImmersivePanel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 290 · function

```
void SMediaProfileViewport::ClearImmersivePanel()
```

AST · строки 290–308

```
292 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
293 Если (!ParentWindow.IsValid())
295   Завершает вызов без значения
298 Записывает в bImmersive значение false
299 Вызывает ParentWindow->SetFullWindowOverlayContent(nullptr)
301 Если (!PanelContents.IsEmpty())
305   Вызывает FSlateApplication::Get().ClearKeyboardFocus()
306   Вызывает FSlateApplication::Get().SetKeyboardFocus(PanelContents[0].Widget)
```

<a id="sym-455371"></a>

## SMediaProfileViewport::SaveLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 310 · function

```
void SMediaProfileViewport::SaveLayout(FMediaProfileEditorLayoutSettings & InOutLayoutSettings)
```

AST · строки 310–343

```
312 Объявляет — UMediaProfile* MediaProfile = nullptr;
313 Если (MediaProfileEditor.IsValid())
315   Записывает в MediaProfile значение MediaProfileEditor.Pin()->GetMediaProfile()
318 Если (!MediaProfile)
320   Завершает вызов без значения
323 Записывает в InOutLayoutSettings.ViewportLayout значение (uint8)CurrentLayout
324 Записывает в InOutLayoutSettings.ViewportOrientation значение (uint8)CurrentOrientation
326 Вызывает InOutLayoutSettings.Panels.Empty()
327 Перебор — for (const FPanelContent& Panel : PanelContents)
329   Объявляет — FMediaProfileEditorLayoutPanelSettings PanelSettings;
330   Если (Panel.MediaType->IsChildOf(UMediaSource::StaticClass()))
332     Записывает в PanelSettings.MediaItemName значение MediaProfile->GetLabelForMediaSource(Panel.MediaItemIndex)
333     Записывает в PanelSettings.bMediaSource значение true
335   Иначе
337     Записывает в PanelSettings.MediaItemName значение MediaProfile->GetLabelForMediaOutput(Panel.MediaItemIndex)
338     Записывает в PanelSettings.bMediaSource значение false
341   Вызывает InOutLayoutSettings.Panels.Add(PanelSettings)
```

<a id="sym-455372"></a>

## SMediaProfileViewport::LoadLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 345 · function

```
void SMediaProfileViewport::LoadLayout(const FMediaProfileEditorLayoutSettings & InLayoutSettings)
```

AST · строки 345–399

```
347 Объявляет — UMediaProfile* MediaProfile = nullptr;
348 Если (MediaProfileEditor.IsValid())
350   Записывает в MediaProfile значение MediaProfileEditor.Pin()->GetMediaProfile()
353 Если (!MediaProfile)
355   Завершает вызов без значения
358 Записывает в CurrentLayout значение (EViewportLayout)InLayoutSettings.ViewportLayout
359 Записывает в CurrentOrientation значение (EViewportOrientation)InLayoutSettings.ViewportOrientation
361 Вызывает PanelContents.Empty()
362 Перебор — for (const FMediaProfileEditorLayoutPanelSettings& PanelSettings : InLayoutSettings.Panels)
364   Объявляет — FPanelContent Panel;
366   Если (PanelSettings.bMediaSource)
368     Записывает в Panel.MediaItemIndex значение MediaProfile->FindMediaSourceIndexByLabel(PanelSettings.MediaItemName)
370     Если (UMediaSource* MediaSource = MediaProfile->GetMediaSource(Panel.MediaItemIndex))
372       Записывает в Panel.MediaType значение MediaSource->GetClass()
374     Иначе
376       Записывает в Panel.MediaType значение UMediaSource::StaticClass()
379   Иначе
381     Записывает в Panel.MediaItemIndex значение MediaProfile->FindMediaOutputIndexByLabel(PanelSettings.MediaItemName)
383     Если (UMediaOutput* MediaOutput = MediaProfile->GetMediaOutput(Panel.MediaItemIndex))
385       Записывает в Panel.MediaType значение MediaOutput->GetClass()
387     Иначе
389       Записывает в Panel.MediaType значение UMediaOutput::StaticClass()
393   Записывает в Panel.bIsLocked значение true
395   Вызывает PanelContents.Add(Panel)
398 Вызывает UpdateDisplays()
```

<a id="sym-455373"></a>

## SMediaProfileViewport::ClearLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 401 · function

```
void SMediaProfileViewport::ClearLayout()
```

AST · строки 401–409

```
403 Записывает в CurrentLayout значение EViewportLayout::OnePanel
404 Записывает в CurrentOrientation значение EViewportOrientation::Left
406 Вызывает PanelContents.Empty()
408 Вызывает UpdateDisplays()
```

<a id="sym-455374"></a>

## SMediaProfileViewport::OnKeyDown

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 411 · function

```
FReply SMediaProfileViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 411–420

```
413 Объявляет — FReply Reply = FReply::Unhandled();
414 Если (CommandList->ProcessCommandBindings(InKeyEvent))
416   Записывает в Reply значение FReply::Handled()
419 Возвращает Reply
```

<a id="sym-455375"></a>

## SMediaProfileViewport::BindCommands

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 422 · function

```
void SMediaProfileViewport::BindCommands()
```

AST · строки 422–499

```
424 Записывает в CommandList значение MakeShared<FUICommandList>()
426 Объявляет — const FLevelViewportCommands& Commands = FLevelViewportCommands::Get();
428 Вызывает CommandList->MapAction( Commands.ViewportConfig_OnePane, FExecuteAction::CreateSP(this, &SMediaProfileViewport::SetViewportLayout, EViewportLayout::OnePanel, EViewportOrientation::Left), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMediaProfileViewport::IsViewportLayoutSet, EViewportLayout::OnePanel, EViewportOrientation::Left))
434 Вызывает CommandList->MapAction( Commands.ViewportConfig_TwoPanesH, FExecuteAction::CreateSP(this, &SMediaProfileViewport::SetViewportLayout, EViewportLayout::TwoPanel, EViewportOrientation::Left), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMediaProfileViewport::IsViewportLayoutSet, EViewportLayout::TwoPanel, EViewportOrientation::Left))
440 Вызывает CommandList->MapAction( Commands.ViewportConfig_TwoPanesV, FExecuteAction::CreateSP(this, &SMediaProfileViewport::SetViewportLayout, EViewportLayout::TwoPanel, EViewportOrientation::Top), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMediaProfileViewport::IsViewportLayoutSet, EViewportLayout::TwoPanel, EViewportOrientation::Top))
446 Вызывает CommandList->MapAction( Commands.ViewportConfig_ThreePanesLeft, FExecuteAction::CreateSP(this, &SMediaProfileViewport::SetViewportLayout, EViewportLayout::ThreePanel, EViewportOrientation::Left), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMediaProfileViewport::IsViewportLayoutSet, EViewportLayout::ThreePanel, EViewportOrientation::Left))
452 Вызывает CommandList->MapAction( Commands.ViewportConfig_ThreePanesTop, FExecuteAction::CreateSP(this, &SMediaProfileViewport::SetViewportLayout, EViewportLayout::ThreePanel, EViewportOrientation::Top), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMediaProfileViewport::IsViewportLayoutSet, EViewportLayout::ThreePanel, EViewportOrientation::Top))
458 Вызывает CommandList->MapAction( Commands.ViewportConfig_ThreePanesRight, FExecuteAction::CreateSP(this, &SMediaProfileViewport::SetViewportLayout, EViewportLayout::ThreePanel, EViewportOrientation::Right), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMediaProfileViewport::IsViewportLayoutSet, EViewportLayout::ThreePanel, EViewportOrientation::Right))
464 Вызывает CommandList->MapAction( Commands.ViewportConfig_ThreePanesBottom, FExecuteAction::CreateSP(this, &SMediaProfileViewport::SetViewportLayout, EViewportLayout::ThreePanel, EViewportOrientation::Bottom), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMediaProfileViewport::IsViewportLayoutSet, EViewportLayout::ThreePanel, EViewportOrientation::Bottom))
470 Вызывает CommandList->MapAction( Commands.ViewportConfig_FourPanesLeft, FExecuteAction::CreateSP(this, &SMediaProfileViewport::SetViewportLayout, EViewportLayout::OneAndThreePanel, EViewportOrientation::Left), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMediaProfileViewport::IsViewportLayoutSet, EViewportLayout::OneAndThreePanel, EViewportOrientation::Left))
476 Вызывает CommandList->MapAction( Commands.ViewportConfig_FourPanesTop, FExecuteAction::CreateSP(this, &SMediaProfileViewport::SetViewportLayout, EViewportLayout::OneAndThreePanel, EViewportOrientation::Top), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMediaProfileViewport::IsViewportLayoutSet, EViewportLayout::OneAndThreePanel, EViewportOrientation::Top))
482 Вызывает CommandList->MapAction( Commands.ViewportConfig_FourPanesRight, FExecuteAction::CreateSP(this, &SMediaProfileViewport::SetViewportLayout, EViewportLayout::OneAndThreePanel, EViewportOrientation::Right), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMediaProfileViewport::IsViewportLayoutSet, EViewportLayout::OneAndThreePanel, EViewportOrientation::Right))
488 Вызывает CommandList->MapAction( Commands.ViewportConfig_FourPanesBottom, FExecuteAction::CreateSP(this, &SMediaProfileViewport::SetViewportLayout, EViewportLayout::OneAndThreePanel, EViewportOrientation::Bottom), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMediaProfileViewport::IsViewportLayoutSet, EViewportLayout::OneAndThreePanel, EViewportOrientation::Bottom))
494 Вызывает CommandList->MapAction( Commands.ViewportConfig_FourPanes2x2, FExecuteAction::CreateSP(this, &SMediaProfileViewport::SetViewportLayout, EViewportLayout::QuadPanel, EViewportOrientation::Left), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SMediaProfileViewport::IsViewportLayoutSet, EViewportLayout::QuadPanel, EViewportOrientation::Left))
```

<a id="sym-455376"></a>

## SMediaProfileViewport::UpdateDisplays

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 501 · function

```
void SMediaProfileViewport::UpdateDisplays()
```

AST · строки 501–538

```
503 Вызывает LayoutContainer->ClearChildren()
505 Объявляет — UMediaProfile* MediaProfile = nullptr;
506 Если (MediaProfileEditor.IsValid())
508   Записывает в MediaProfile значение MediaProfileEditor.Pin()->GetMediaProfile()
511 Если (!MediaProfile)
513   Завершает вызов без значения
516 Если (PanelContents.Num() <= 0)
518   Операция — LayoutContainer->AddSlot() [ SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .BorderBackgroundColor(FLinearColor::Black) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) [ SNew(STextBlock) .Text(LOCTEXT("NoMediaItemSelectedLabel", "No media item selected")) ] ]
531   Завершает вызов без значения
534 Операция — LayoutContainer->AddSlot() [ ConstructViewportLayout() ]
```

<a id="sym-455377"></a>

## SMediaProfileViewport::ConstructPanelWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 540 · function

```
TSharedRef<SWidget> SMediaProfileViewport::ConstructPanelWidget(int32 InPanelIndex)
```

AST · строки 540–574

```
542 Если (InPanelIndex >= PanelContents.Num())
546   Вызывает PanelContents.AddDefaulted(InPanelIndex + 1 - PanelContents.Num())
549 Объявляет — FPanelContent& PanelContent = PanelContents[InPanelIndex];
550 Если (PanelContent.Widget.IsValid())
552   Возвращает PanelContent.Widget.ToSharedRef()
555 Если (PanelContent.MediaType && PanelContent.MediaType->IsChildOf<UMediaSource>())
557   Возвращает SAssignNew(PanelContent.Widget, SMediaProfileMediaSourceDisplay, SharedThis(this)) .MediaProfileEditor(MediaProfileEditor) .PanelIndex(InPanelIndex) .MediaItemIndex(PanelContent.MediaItemIndex)
563 Если (PanelContent.MediaType && PanelContent.MediaType->IsChildOf<UMediaOutput>())
565   Возвращает SAssignNew(PanelContent.Widget, SMediaProfileMediaOutputDisplay, SharedThis(this)) .MediaProfileEditor(MediaProfileEditor) .PanelIndex(InPanelIndex) .MediaItemIndex(PanelContent.MediaItemIndex)
571 Возвращает SAssignNew(PanelContent.Widget, SMediaProfileDummyDisplay, SharedThis(this)) .MediaProfileEditor(MediaProfileEditor) .PanelIndex(InPanelIndex)
```

<a id="sym-455378"></a>

## SMediaProfileViewport::ConstructViewportLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 576 · function

```
TSharedRef<SWidget> SMediaProfileViewport::ConstructViewportLayout()
```

AST · строки 576–701

```
578 Объявляет — UMediaProfile* MediaProfile = nullptr;
579 Если (MediaProfileEditor.IsValid())
581   Записывает в MediaProfile значение MediaProfileEditor.Pin()->GetMediaProfile()
584 Если (!MediaProfile)
586   Возвращает SNullWidget::NullWidget
589 Если (CurrentLayout == EViewportLayout::OnePanel)
591   Объявляет — const bool bIsMaximizingPanel = MaximizedPanelIndex != INDEX_NONE && PanelContents.IsValidIndex(MaximizedPanelIndex);
592   Возвращает ConstructPanelWidget(bIsMaximizingPanel ? MaximizedPanelIndex : 0)
595 Если (CurrentLayout == EViewportLayout::TwoPanel)
597   Объявляет — const bool bIsHorizontal = CurrentOrientation == EViewportOrientation::Left || CurrentOrientation == EViewportOrientation::Right;
598   Возвращает SNew(SSplitter) .Orientation(bIsHorizontal ? Orient_Horizontal : Orient_Vertical) +SSplitter::Slot() [ ConstructPanelWidget(0) ] +SSplitter::Slot() [ ConstructPanelWidget(1) ]
612 Если (CurrentLayout == EViewportLayout::ThreePanel)
614   Объявляет — const bool bIsHorizontal = CurrentOrientation == EViewportOrientation::Left || CurrentOrientation == EViewportOrientation::Right;
615   Объявляет — const bool bIsTopLeft = CurrentOrientation == EViewportOrientation::Left || CurrentOrientation == EViewportOrientation::Top;
616   Объявляет — TSharedRef<SSplitter> SecondarySplitter = SNew(SSplitter) .Orientation(bIsHorizontal ? Orient_Vertical : Orient_Horizontal) +SSplitter::Slot() [ ConstructPanelWidget(1) ] +SSplitter::Slot() [ ConstructPanelWidget(2) ];
629   Возвращает SNew(SSplitter) .Orientation(bIsHorizontal ? Orient_Horizontal : Orient_Vertical) +SSplitter::Slot() [ bIsTopLeft ? ConstructPanelWidget(0) : SecondarySplitter ] +SSplitter::Slot() [ bIsTopLeft ? SecondarySplitter : ConstructPanelWidget(0) ]
643 Если (CurrentLayout == EViewportLayout::OneAndThreePanel)
645   Объявляет — const bool bIsHorizontal = CurrentOrientation == EViewportOrientation::Left || CurrentOrientation == EViewportOrientation::Right;
646   Объявляет — const bool bIsTopLeft = CurrentOrientation == EViewportOrientation::Left || CurrentOrientation == EViewportOrientation::Top;
647   Объявляет — TSharedRef<SSplitter> SecondarySplitter = SNew(SSplitter) .Orientation(bIsHorizontal ? Orient_Vertical : Orient_Horizontal) +SSplitter::Slot() [ ConstructPanelWidget(1) ] +SSplitter::Slot() [ ConstructPanelWidget(2) ] +SSplitter::Slot() [ ConstructPanelWidget(3) ];
663   Операция — ;
665   Возвращает SNew(SSplitter) .Orientation(bIsHorizontal ? Orient_Horizontal : Orient_Vertical) +SSplitter::Slot() [ bIsTopLeft ? ConstructPanelWidget(0) : SecondarySplitter ] +SSplitter::Slot() [ bIsTopLeft ? SecondarySplitter : ConstructPanelWidget(0) ]
679 Если (CurrentLayout == EViewportLayout::QuadPanel)
681   Возвращает SNew(SSplitter2x2) .TopLeft() [ ConstructPanelWidget(0) ] .BottomLeft() [ ConstructPanelWidget(2) ] .TopRight() [ ConstructPanelWidget(1) ] .BottomRight() [ ConstructPanelWidget(3) ]
700 Возвращает SNullWidget::NullWidget
```

<a id="sym-455379"></a>

## SMediaProfileViewport::SetViewportLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 703 · function

```
void SMediaProfileViewport::SetViewportLayout(EViewportLayout InViewportLayout,EViewportOrientation InViewportOrientation)
```

AST · строки 703–712

```
705 Записывает в CurrentLayout значение InViewportLayout
706 Записывает в CurrentOrientation значение InViewportOrientation
707 Записывает в MaximizedPanelIndex значение INDEX_NONE
709 Вызывает UpdateDisplays()
711 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-455380"></a>

## SMediaProfileViewport::IsViewportLayoutSet

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.cpp, строка 714 · function

```
bool SMediaProfileViewport::IsViewportLayoutSet(EViewportLayout InViewportLayout,EViewportOrientation InViewportOrientation) const
```

AST · строки 714–717

```
716 Возвращает CurrentLayout == InViewportLayout && CurrentOrientation == InViewportOrientation
```

<a id="sym-455381"></a>

## SMediaProfileViewport::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 47 · function

```
SMediaProfileViewport::SLATE_BEGIN_ARGS(SMediaProfileViewport)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-455382"></a>

## SMediaProfileViewport::SLATE_END_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 48 · prototype

```
SMediaProfileViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-455383"></a>

## SMediaProfileViewport::OnKeyDown

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 52 · prototype

```
FReply SMediaProfileViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0456.md#sym-455374)

<a id="sym-455384"></a>

## SMediaProfileViewport::SupportsKeyboardFocus

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 53 · function

```
bool SMediaProfileViewport::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-455385"></a>

## SMediaProfileViewport::SetSelectedMediaItems

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 56 · prototype

```
void SMediaProfileViewport::SetSelectedMediaItems(const TArray<int32> & InSelectedMediaSourceIndices,const TArray<int32> & InSelectedMediaOutputIndices)
```

[Разбор связанной реализации](symbols-0456.md#sym-455358)

Комментарий исходника

```
Displays the selected media items in a viewport panel arrangement
```

<a id="sym-455386"></a>

## SMediaProfileViewport::ForceClearMediaItem

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 59 · prototype

```
void SMediaProfileViewport::ForceClearMediaItem(UClass * InMediaType,int32 InMediaItemIndex)
```

[Разбор связанной реализации](symbols-0456.md#sym-455359)

Комментарий исходника

```
Removes all panels that contain the specified media item, even if the panels are locked
```

<a id="sym-455387"></a>

## SMediaProfileViewport::SetPanelContents

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 62 · prototype

```
void SMediaProfileViewport::SetPanelContents(int32 InPanelIndex,UClass * InMediaItemClass,int32 InMediaItemIndex,bool bRefreshDisplay)
```

[Разбор связанной реализации](symbols-0456.md#sym-455360)

Комментарий исходника

```
Sets the contents of the specified panel to the specified media type and media index
```

<a id="sym-455388"></a>

## SMediaProfileViewport::SetPanelLocked

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 65 · prototype

```
void SMediaProfileViewport::SetPanelLocked(int32 InPanelIndex,bool bInIsLocked)
```

[Разбор связанной реализации](symbols-0456.md#sym-455361)

Комментарий исходника

```
Sets the lock status the specified panel
```

<a id="sym-455389"></a>

## SMediaProfileViewport::IsPanelLocked

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 68 · prototype

```
bool SMediaProfileViewport::IsPanelLocked(int32 InPanelIndex) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455362)

Комментарий исходника

```
Gets whether the specified panel is locked or not
```

<a id="sym-455390"></a>

## SMediaProfileViewport::CanMaximizePanel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 71 · prototype

```
bool SMediaProfileViewport::CanMaximizePanel(int32 InPanelIndex) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455363)

Комментарий исходника

```
Gets whether the specified panel can be maximized right now or not
```

<a id="sym-455391"></a>

## SMediaProfileViewport::MaximizePanel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 74 · prototype

```
void SMediaProfileViewport::MaximizePanel(int32 InPanelIndex)
```

[Разбор связанной реализации](symbols-0456.md#sym-455364)

Комментарий исходника

```
Maximizes the contents in the specified panel index, moving them to the first panel and changing the arrangement to single panel
```

<a id="sym-455392"></a>

## SMediaProfileViewport::IsPanelMaximized

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 77 · prototype

```
bool SMediaProfileViewport::IsPanelMaximized(int32 InPanelIndex) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455365)

Комментарий исходника

```
Gets whether the specified panel is currently maximized
```

<a id="sym-455393"></a>

## SMediaProfileViewport::CanRestorePreviousLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 80 · prototype

```
bool SMediaProfileViewport::CanRestorePreviousLayout() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455366)

Комментарий исходника

```
Gets whether there is a previous layout that can be restored
```

<a id="sym-455394"></a>

## SMediaProfileViewport::RestorePreviousLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 83 · prototype

```
void SMediaProfileViewport::RestorePreviousLayout()
```

[Разбор связанной реализации](symbols-0456.md#sym-455367)

Комментарий исходника

```
Restores the previous multi-panel layout from a maximized state, if one is saved
```

<a id="sym-455395"></a>

## SMediaProfileViewport::SetImmersivePanel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 86 · prototype

```
void SMediaProfileViewport::SetImmersivePanel()
```

[Разбор связанной реализации](symbols-0456.md#sym-455368)

Комментарий исходника

```
Sets the panel layout to display as immersive fullscreen
```

<a id="sym-455396"></a>

## SMediaProfileViewport::IsPanelImmersive

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 89 · prototype

```
bool SMediaProfileViewport::IsPanelImmersive() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455369)

Комментарий исходника

```
Gets whether the panel layout is being displayed in immersive view
```

<a id="sym-455397"></a>

## SMediaProfileViewport::ClearImmersivePanel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 92 · prototype

```
void SMediaProfileViewport::ClearImmersivePanel()
```

[Разбор связанной реализации](symbols-0456.md#sym-455370)

Комментарий исходника

```
Clears any immersive panel being displayed
```

<a id="sym-455398"></a>

## SMediaProfileViewport::SaveLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 95 · prototype

```
void SMediaProfileViewport::SaveLayout(FMediaProfileEditorLayoutSettings & InOutLayoutSettings)
```

[Разбор связанной реализации](symbols-0456.md#sym-455371)

Комментарий исходника

```
Saves the current layout of the viewport's panels into the specified named layout
```

<a id="sym-455399"></a>

## SMediaProfileViewport::LoadLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 98 · prototype

```
void SMediaProfileViewport::LoadLayout(const FMediaProfileEditorLayoutSettings & InLayoutSettings)
```

[Разбор связанной реализации](symbols-0456.md#sym-455372)

Комментарий исходника

```
Loads the panel configuration from the specified named layout into the viewport's panels
```

<a id="sym-455400"></a>

## SMediaProfileViewport::ClearLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 101 · prototype

```
void SMediaProfileViewport::ClearLayout()
```

[Разбор связанной реализации](symbols-0456.md#sym-455373)

Комментарий исходника

```
Clears the current panel layout back to default
```

<a id="sym-455401"></a>

## SMediaProfileViewport::GetCommandList

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 104 · function

```
TSharedPtr<FUICommandList> SMediaProfileViewport::GetCommandList()
```

AST · строки 104–104

```
104 Возвращает CommandList
```

<a id="sym-455402"></a>

## SMediaProfileViewport::BindCommands

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 108 · prototype

```
void SMediaProfileViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0456.md#sym-455375)

Комментарий исходника

```
Binds commands in this widget's command list to actions
```

<a id="sym-455403"></a>

## SMediaProfileViewport::UpdateDisplays

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 111 · prototype

```
void SMediaProfileViewport::UpdateDisplays()
```

[Разбор связанной реализации](symbols-0456.md#sym-455376)

Комментарий исходника

```
Updates the current media item displays to match the selected media items
```

<a id="sym-455404"></a>

## SMediaProfileViewport::ConstructPanelWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 114 · prototype

```
TSharedRef<SWidget> SMediaProfileViewport::ConstructPanelWidget(int32 InPanelIndex)
```

[Разбор связанной реализации](symbols-0456.md#sym-455377)

Комментарий исходника

```
Constructs the widget to display the contents of the specified panel
```

<a id="sym-455405"></a>

## SMediaProfileViewport::ConstructViewportLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 117 · prototype

```
TSharedRef<SWidget> SMediaProfileViewport::ConstructViewportLayout()
```

[Разбор связанной реализации](symbols-0456.md#sym-455378)

Комментарий исходника

```
Creates and lays out the panels for the viewport based on the currently set layout, orientation, and panel contents
```

<a id="sym-455406"></a>

## SMediaProfileViewport::SetViewportLayout

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 120 · prototype

```
void SMediaProfileViewport::SetViewportLayout(EViewportLayout InViewportLayout,EViewportOrientation InViewportOrientation)
```

[Разбор связанной реализации](symbols-0456.md#sym-455379)

Комментарий исходника

```
Sets the viewport panel layout to the specified layout and orientation
```

<a id="sym-455407"></a>

## SMediaProfileViewport::IsViewportLayoutSet

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/AssetEditor/SMediaProfileViewport.h, строка 123 · prototype

```
bool SMediaProfileViewport::IsViewportLayoutSet(EViewportLayout InViewportLayout,EViewportOrientation InViewportOrientation) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455380)

Комментарий исходника

```
Returns whether the current viewport panel layout matches the specified layout and orientation
```

<a id="sym-455408"></a>

## UMediaFrameworkCapturePanel::StartCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/MediaFrameworkCapturePanelBlueprintLibrary.cpp, строка 10 · function

```
void UMediaFrameworkCapturePanel::StartCapture()
```

AST · строки 10–17

```
12 Объявляет — TSharedPtr<SMediaFrameworkCapture> Panel = SMediaFrameworkCapture::GetPanelInstance();
13 Если (Panel.IsValid())
15   Вызывает Panel->EnabledCapture(true)
```

<a id="sym-455409"></a>

## UMediaFrameworkCapturePanel::StopCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/MediaFrameworkCapturePanelBlueprintLibrary.cpp, строка 19 · function

```
void UMediaFrameworkCapturePanel::StopCapture()
```

AST · строки 19–26

```
21 Объявляет — TSharedPtr<SMediaFrameworkCapture> Panel = SMediaFrameworkCapture::GetPanelInstance();
22 Если (Panel.IsValid())
24   Вызывает Panel->EnabledCapture(false)
```

<a id="sym-455410"></a>

## UMediaFrameworkCapturePanel::EmptyRenderTargetCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/MediaFrameworkCapturePanelBlueprintLibrary.cpp, строка 28 · function

```
void UMediaFrameworkCapturePanel::EmptyRenderTargetCapture()
```

AST · строки 28–39

```
30 Объявляет — TSharedPtr<SMediaFrameworkCapture> Panel = SMediaFrameworkCapture::GetPanelInstance();
31 Если (Panel.IsValid())
33   Объявляет — UMediaFrameworkWorldSettingsAssetUserData* UserData = Panel->FindOrAddMediaFrameworkAssetUserData();
34   Если (UserData)
36     Вызывает UserData->RenderTargetCaptures.Empty()
```

<a id="sym-455411"></a>

## UMediaFrameworkCapturePanel::AddRenderTargetCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/MediaFrameworkCapturePanelBlueprintLibrary.cpp, строка 41 · function

```
void UMediaFrameworkCapturePanel::AddRenderTargetCapture(UMediaOutput * MediaOutput,UTextureRenderTarget2D * RenderTarget,FMediaCaptureOptions CaptureOptions)
```

AST · строки 41–62

```
43 Если (MediaOutput == nullptr || RenderTarget == nullptr)
45   Вызывает UE_LOGF(LogMediaFrameworkUtilitiesEditor, Warning, "Invalid media output or render target.")
46   Завершает вызов без значения
49 Объявляет — TSharedPtr<SMediaFrameworkCapture> Panel = SMediaFrameworkCapture::GetPanelInstance();
50 Если (Panel.IsValid())
52   Объявляет — UMediaFrameworkWorldSettingsAssetUserData* UserData = Panel->FindOrAddMediaFrameworkAssetUserData();
53   Если (UserData)
55     Объявляет — FMediaFrameworkCaptureRenderTargetCameraOutputInfo Data;
56     Записывает в Data.MediaOutput значение MediaOutput
57     Записывает в Data.RenderTarget значение RenderTarget
58     Записывает в Data.CaptureOptions значение CaptureOptions
59     Вызывает UserData->RenderTargetCaptures.Add(Data)
```

<a id="sym-455412"></a>

## UMediaFrameworkCapturePanel::EmptyViewportCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/MediaFrameworkCapturePanelBlueprintLibrary.cpp, строка 64 · function

```
void UMediaFrameworkCapturePanel::EmptyViewportCapture()
```

AST · строки 64–75

```
66 Объявляет — TSharedPtr<SMediaFrameworkCapture> Panel = SMediaFrameworkCapture::GetPanelInstance();
67 Если (Panel.IsValid())
69   Объявляет — UMediaFrameworkWorldSettingsAssetUserData* UserData = Panel->FindOrAddMediaFrameworkAssetUserData();
70   Если (UserData)
72     Вызывает UserData->ViewportCaptures.Empty()
```

<a id="sym-455413"></a>

## UMediaFrameworkCapturePanel::AddViewportCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/MediaFrameworkCapturePanelBlueprintLibrary.cpp, строка 77 · function

```
void UMediaFrameworkCapturePanel::AddViewportCapture(UMediaOutput * MediaOutput,AActor * Camera,FMediaCaptureOptions CaptureOptions,EViewModeIndex ViewMode)
```

AST · строки 77–99

```
79 Если (MediaOutput == nullptr || Camera == nullptr)
81   Вызывает UE_LOGF(LogMediaFrameworkUtilitiesEditor, Warning, "Invalid media output or camera actor.")
82   Завершает вызов без значения
85 Объявляет — TSharedPtr<SMediaFrameworkCapture> Panel = SMediaFrameworkCapture::GetPanelInstance();
86 Если (Panel.IsValid())
88   Объявляет — UMediaFrameworkWorldSettingsAssetUserData* UserData = Panel->FindOrAddMediaFrameworkAssetUserData();
89   Если (UserData)
91     Объявляет — FMediaFrameworkCaptureCameraViewportCameraOutputInfo Data;
92     Записывает в Data.MediaOutput значение MediaOutput
93     Вызывает Data.Cameras.Add(Camera)
94     Записывает в Data.CaptureOptions значение CaptureOptions
95     Записывает в Data.ViewMode значение ViewMode
96     Вызывает UserData->ViewportCaptures.Emplace(MoveTemp(Data))
```

<a id="sym-455414"></a>

## UMediaFrameworkCapturePanel::SetCurrentViewportCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/MediaFrameworkCapturePanelBlueprintLibrary.cpp, строка 102 · function

```
void UMediaFrameworkCapturePanel::SetCurrentViewportCapture(UMediaOutput * MediaOutput,FMediaCaptureOptions CaptureOptions,EViewModeIndex ViewMode)
```

AST · строки 102–115

```
104 Объявляет — TSharedPtr<SMediaFrameworkCapture> Panel = SMediaFrameworkCapture::GetPanelInstance();
105 Если (Panel.IsValid())
107   Объявляет — UMediaFrameworkWorldSettingsAssetUserData* UserData = Panel->FindOrAddMediaFrameworkAssetUserData();
108   Если (UserData)
110     Записывает в UserData->CurrentViewportMediaOutput.MediaOutput значение MediaOutput
111     Записывает в UserData->CurrentViewportMediaOutput.CaptureOptions значение CaptureOptions
112     Записывает в UserData->CurrentViewportMediaOutput.ViewMode значение ViewMode
```

<a id="sym-455415"></a>

## UMediaFrameworkCapturePanelBlueprintLibrary::GetMediaCapturePanel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/MediaFrameworkCapturePanelBlueprintLibrary.cpp, строка 118 · function

```
UMediaFrameworkCapturePanel * UMediaFrameworkCapturePanelBlueprintLibrary::GetMediaCapturePanel()
```

AST · строки 118–121

```
120 Возвращает GetMutableDefault<UMediaFrameworkCapturePanel>()
```

<a id="sym-455416"></a>

## UMediaFrameworkCapturePanel::StartCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/MediaFrameworkCapturePanelBlueprintLibrary.h, строка 30 · prototype

```
void UMediaFrameworkCapturePanel::StartCapture()
```

[Разбор связанной реализации](symbols-0456.md#sym-455408)

Комментарий исходника

```
Capture the camera's viewport and the render target.
```

<a id="sym-455417"></a>

## UMediaFrameworkCapturePanel::StopCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/MediaFrameworkCapturePanelBlueprintLibrary.h, строка 36 · prototype

```
void UMediaFrameworkCapturePanel::StopCapture()
```

[Разбор связанной реализации](symbols-0456.md#sym-455409)

Комментарий исходника

```
Stop the current capture.
```

<a id="sym-455418"></a>

## UMediaFrameworkCapturePanel::EmptyRenderTargetCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/MediaFrameworkCapturePanelBlueprintLibrary.h, строка 42 · prototype

```
void UMediaFrameworkCapturePanel::EmptyRenderTargetCapture()
```

[Разбор связанной реализации](symbols-0456.md#sym-455410)

Комментарий исходника

```
Clear all the render target captures.
```

<a id="sym-455419"></a>

## UMediaFrameworkCapturePanel::AddRenderTargetCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/MediaFrameworkCapturePanelBlueprintLibrary.h, строка 48 · prototype

```
void UMediaFrameworkCapturePanel::AddRenderTargetCapture(UMediaOutput * MediaOutput,UTextureRenderTarget2D * RenderTarget,FMediaCaptureOptions CaptureOptions)
```

[Разбор связанной реализации](symbols-0456.md#sym-455411)

Комментарий исходника

```
Add a render target 2d to be captured.
```

<a id="sym-455420"></a>

## UMediaFrameworkCapturePanel::EmptyViewportCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/MediaFrameworkCapturePanelBlueprintLibrary.h, строка 54 · prototype

```
void UMediaFrameworkCapturePanel::EmptyViewportCapture()
```

[Разбор связанной реализации](symbols-0456.md#sym-455412)

Комментарий исходника

```
Clear all the viewport captures.
```

<a id="sym-455421"></a>

## UMediaFrameworkCapturePanel::AddViewportCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/MediaFrameworkCapturePanelBlueprintLibrary.h, строка 60 · prototype

```
void UMediaFrameworkCapturePanel::AddViewportCapture(UMediaOutput * MediaOutput,AActor * Camera,FMediaCaptureOptions CaptureOptions,EViewModeIndex ViewMode=VMI_Unknown)
```

[Разбор связанной реализации](symbols-0456.md#sym-455413)

Комментарий исходника

```
Add a camera to be used when capturing the current viewport.
```

<a id="sym-455422"></a>

## UMediaFrameworkCapturePanel::SetCurrentViewportCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/MediaFrameworkCapturePanelBlueprintLibrary.h, строка 66 · prototype

```
void UMediaFrameworkCapturePanel::SetCurrentViewportCapture(UMediaOutput * MediaOutput,FMediaCaptureOptions CaptureOptions,EViewModeIndex ViewMode=VMI_Unknown)
```

[Разбор связанной реализации](symbols-0456.md#sym-455414)

Комментарий исходника

```
Change the setting for capturing the current viewport.
```

<a id="sym-455423"></a>

## UMediaFrameworkCapturePanelBlueprintLibrary::GetMediaCapturePanel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/MediaFrameworkCapturePanelBlueprintLibrary.h, строка 80 · prototype

```
UMediaFrameworkCapturePanel * UMediaFrameworkCapturePanelBlueprintLibrary::GetMediaCapturePanel()
```

[Разбор связанной реализации](symbols-0456.md#sym-455415)

Комментарий исходника

```
Get Media Capture panel instance.
```

<a id="sym-455424"></a>

## MediaFrameworkUtilities::CreateMediaFrameworkCaptureCameraViewportTab

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 34 · function

```
TSharedRef<SDockTab> MediaFrameworkUtilities::CreateMediaFrameworkCaptureCameraViewportTab(const FSpawnTabArgs & Args)
```

AST · строки 34–41

```
36 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SMediaFrameworkCapture) ]
```

<a id="sym-455425"></a>

## MediaFrameworkUtilities::SCaptureVerticalBox::AddCaptureWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 50 · function

```
void MediaFrameworkUtilities::SCaptureVerticalBox::AddCaptureWidget(const TSharedPtr<SMediaFrameworkCaptureOutputWidget> & InWidget)
```

AST · строки 50–59

```
52 Операция — AddSlot() .Padding(FMargin(0.0f, CaptureVerticalBoxPadding, 0.0f, 0.0f)) [ InWidget.ToSharedRef() ]
58 Вызывает CaptureOutputWidget.Add(InWidget)
```

<a id="sym-455426"></a>

## MediaFrameworkUtilities::SCaptureVerticalBox::RemoveCaptureWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 61 · function

```
void MediaFrameworkUtilities::SCaptureVerticalBox::RemoveCaptureWidget(const TSharedPtr<SMediaFrameworkCaptureOutputWidget> & InWidget)
```

AST · строки 61–65

```
63 Вызывает RemoveSlot(InWidget.ToSharedRef())
64 Вызывает CaptureOutputWidget.RemoveSingleSwap(InWidget)
```

<a id="sym-455427"></a>

## MediaFrameworkUtilities::SCaptureVerticalBox::ComputeDesiredSize

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 67 · function

```
FVector2D MediaFrameworkUtilities::SCaptureVerticalBox::ComputeDesiredSize(float Scale) const
```

AST · строки 67–78

```
69 Объявляет — FVector2D SuperComputeDesiredSize = SVerticalBox::ComputeDesiredSize(Scale);
70 Объявляет — float ChildComputeDesiredSizeY = 0.f;
71 Перебор — for(TSharedPtr<SMediaFrameworkCaptureOutputWidget> Widget : CaptureOutputWidget)
73   Объявляет — const FVector2D& CurChildDesiredSize = Widget->GetDesiredSize();
74   Обновляет ChildComputeDesiredSizeY операцией += с CurChildDesiredSize.Y
75   Обновляет ChildComputeDesiredSizeY операцией += с CaptureVerticalBoxPadding
77 Возвращает FVector2D(SuperComputeDesiredSize.X, FMath::Max(SuperComputeDesiredSize.Y, ChildComputeDesiredSizeY))
```

<a id="sym-455428"></a>

## MediaFrameworkUtilities::SCaptureVerticalBox::OnPrePIE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 80 · function

```
void MediaFrameworkUtilities::SCaptureVerticalBox::OnPrePIE()
```

AST · строки 80–89

```
82 Перебор — for (const auto& OutputWidget : CaptureOutputWidget)
84   Если (OutputWidget.IsValid())
86     Вызывает OutputWidget->OnPrePIE()
```

<a id="sym-455429"></a>

## MediaFrameworkUtilities::SCaptureVerticalBox::OnPostPIEStarted

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 91 · function

```
void MediaFrameworkUtilities::SCaptureVerticalBox::OnPostPIEStarted()
```

AST · строки 91–100

```
93 Перебор — for (const auto& OutputWidget : CaptureOutputWidget)
95   Если (OutputWidget.IsValid())
97     Вызывает OutputWidget->OnPostPIEStarted()
```

<a id="sym-455430"></a>

## MediaFrameworkUtilities::SCaptureVerticalBox::OnPrePIEEnded

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 102 · function

```
void MediaFrameworkUtilities::SCaptureVerticalBox::OnPrePIEEnded()
```

AST · строки 102–111

```
104 Перебор — for (const auto& OutputWidget : CaptureOutputWidget)
106   Если (OutputWidget.IsValid())
108     Вызывает OutputWidget->OnPrePIEEnded()
```

<a id="sym-455431"></a>

## SMediaFrameworkCapture::RegisterNomadTabSpawner

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 117 · function

```
void SMediaFrameworkCapture::RegisterNomadTabSpawner(TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

AST · строки 117–140

```
119 Объявляет — auto RegisterTabSpawner = [InWorkspaceItem]() { FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(MediaFrameworkUtilities::LevelEditorModuleName); TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager(); LevelEditorTabManager->RegisterTabSpawner(MediaFrameworkUtilities::MediaFrameworkUtilitiesApp, FOnSpawnTab::CreateStatic(&MediaFrameworkUtilities::CreateMediaFrameworkCaptureCameraViewportTab)) .SetDisplayName(LOCTEXT("TabTitle", "Media Capture")) .SetTooltipText(LOCTEXT("TooltipText", "Displays Capture Camera Viewport and Render Target.")) .SetGroup(InWorkspaceItem) .SetIcon(FSlateIcon(FMediaFrameworkUtilitiesEditorStyle::GetStyleSetName(), "TabIcons.MediaCapture.Small")); };
131 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
132 Если (LevelEditorModule.GetLevelEditorTabManager())
134   Вызывает RegisterTabSpawner()
136 Иначе
138   Записывает в LevelEditorTabManagerChangedHandle значение LevelEditorModule.OnTabManagerChanged().AddLambda(RegisterTabSpawner)
```

<a id="sym-455432"></a>

## SMediaFrameworkCapture::RegisterNomadTabSpawner::__anon469164080102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 120 · function

```
SMediaFrameworkCapture::RegisterNomadTabSpawner::__anon469164080102()
```

Лямбда AST · строки 120–129

```
119 Захват лямбды — [InWorkspaceItem]
121 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(MediaFrameworkUtilities::LevelEditorModuleName);
122 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
124 Вызывает LevelEditorTabManager->RegisterTabSpawner(MediaFrameworkUtilities::MediaFrameworkUtilitiesApp, FOnSpawnTab::CreateStatic(&MediaFrameworkUtilities::CreateMediaFrameworkCaptureCameraViewportTab)) .SetDisplayName(LOCTEXT("TabTitle", "Media Capture")) .SetTooltipText(LOCTEXT("TooltipText", "Displays Capture Camera Viewport and Render Target.")) .SetGroup(InWorkspaceItem) .SetIcon(FSlateIcon(FMediaFrameworkUtilitiesEditorStyle::GetStyleSetName(), "TabIcons.MediaCapture.Small"))
```

<a id="sym-455433"></a>

## SMediaFrameworkCapture::UnregisterNomadTabSpawner

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 142 · function

```
void SMediaFrameworkCapture::UnregisterNomadTabSpawner()
```

AST · строки 142–159

```
144 Если (FSlateApplication::IsInitialized() && FModuleManager::Get().IsModuleLoaded(MediaFrameworkUtilities::LevelEditorModuleName))
146   Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(MediaFrameworkUtilities::LevelEditorModuleName);
147   Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager;
148   Если (LevelEditorModule)
150     Записывает в LevelEditorTabManager значение LevelEditorModule->GetLevelEditorTabManager()
151     Вызывает LevelEditorModule->OnTabManagerChanged().Remove(LevelEditorTabManagerChangedHandle)
154   Если (LevelEditorTabManager.IsValid())
156     Вызывает LevelEditorTabManager->UnregisterTabSpawner(MediaFrameworkUtilities::MediaFrameworkUtilitiesApp)
```

<a id="sym-455434"></a>

## SMediaFrameworkCapture::GetPanelInstance

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 161 · function

```
TSharedPtr<SMediaFrameworkCapture> SMediaFrameworkCapture::GetPanelInstance()
```

Возвращает результат SMediaFrameworkCapture::WidgetInstance.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает SMediaFrameworkCapture::WidgetInstance.Pin()
```

<a id="sym-455435"></a>

## SMediaFrameworkCapture::~SMediaFrameworkCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 166 · function

```
SMediaFrameworkCapture::~SMediaFrameworkCapture()
```

AST · строки 166–185

```
168 Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.RemoveAll(this)
169 Вызывает FEditorDelegates::OnAssetsDeleted.RemoveAll(this)
170 Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
171 Вызывает FEditorDelegates::MapChange.RemoveAll(this)
172 Вызывает FEditorDelegates::PrePIEEnded.RemoveAll(this)
173 Вызывает FEditorDelegates::PostPIEStarted.RemoveAll(this)
174 Вызывает FEditorDelegates::PreBeginPIE.RemoveAll(this)
175 Вызывает EnabledCapture(false)
177 Перебор — for (const TWeakObjectPtr<UMediaOutput>& WeakMediaOutput : MediaOutputsWithDelegates)
179   Если (UMediaOutput* MediaOutput = WeakMediaOutput.Get())
181     Вызывает MediaOutput->OnOutputModified().RemoveAll(this)
184 Вызывает MediaOutputsWithDelegates.Reset()
```

<a id="sym-455436"></a>

## SMediaFrameworkCapture::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 188 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMediaFrameworkCapture::Construct(const FArguments & InArgs)
```

AST · строки 188–267

```
190 Записывает в WidgetInstance значение StaticCastSharedRef<SMediaFrameworkCapture>(AsShared())
192 Записывает в bIsCapturing значение false
193 Записывает в bIsInPIESession значение false
195 Если (GEditor != nullptr)
197   Записывает в bIsInPIESession значение GEditor->PlayWorld != nullptr || GIsPlayInEditorWorld
200 Вызывает FEditorDelegates::PreBeginPIE.AddSP(this, &SMediaFrameworkCapture::OnPrePIE)
201 Вызывает FEditorDelegates::PostPIEStarted.AddSP(this, &SMediaFrameworkCapture::OnPostPIEStarted)
202 Вызывает FEditorDelegates::PrePIEEnded.AddSP(this, &SMediaFrameworkCapture::OnPrePIEEnded)
203 Вызывает FEditorDelegates::MapChange.AddSP(this, &SMediaFrameworkCapture::OnMapChange)
204 Вызывает GEngine->OnLevelActorDeleted().AddSP(this, &SMediaFrameworkCapture::OnLevelActorsRemoved)
205 Вызывает FEditorDelegates::OnAssetsDeleted.AddSP(this, &SMediaFrameworkCapture::OnAssetsDeleted)
206 Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.AddRaw(this, &SMediaFrameworkCapture::OnObjectPreEditChange)
208 Объявляет — UMediaFrameworkWorldSettingsAssetUserData* AssetUserData = FindOrAddMediaFrameworkAssetUserData();
210 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
211 Объявляет — FDetailsViewArgs DetailsViewArgs;
212 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
213 Записывает в DetailsViewArgs.bLockable значение false
214 Записывает в DetailsViewArgs.bAllowSearch значение false
215 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
216 Записывает в DetailsViewArgs.bShowOptions значение false
217 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
218 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
219 Записывает в DetailsViewArgs.ViewIdentifier значение "MediaFrameworkUtilitites"
220 Записывает в DetailView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
221 Вызывает DetailView->SetIsPropertyReadOnlyDelegate(FIsPropertyReadOnly::CreateSP(this, &SMediaFrameworkCapture::IsPropertyReadOnly))
222 Вызывает DetailView->SetObject(AssetUserData)
224 Вызывает SAssignNew(CaptureBoxes, MediaFrameworkUtilities::SCaptureVerticalBox)
225 Записывает в CaptureBoxes->Owner значение StaticCastSharedRef<SMediaFrameworkCapture>(AsShared())
227 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(2.f)) [ MakeToolBar() ] + SVerticalBox::Slot() .FillHeight(1.f) .Padding(FMargin(2.f)) [ SAssignNew(Splitter, SSplitter) .Orientation(GetDefault<UMediaFrameworkMediaCaptureSettings>()->bIsVerticalSplitterOrientation ? EOrientation::Orient_Vertical : EOrientation::Orient_Horizontal) + SSplitter::Slot() [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .IsEnabled_Lambda([this]() { return !IsCapturing(); }) [ DetailView.ToSharedRef() ] ] + SSplitter::Slot() [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SScrollBox) + SScrollBox::Slot() [ CaptureBoxes.ToSharedRef() ] ] ] ] ]
```

<a id="sym-455437"></a>

## SMediaFrameworkCapture::Construct::__anon469164080202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 247 · function

```
SMediaFrameworkCapture::Construct::__anon469164080202()
```

Лямбда AST · строки 247–247

```
247 Захват лямбды — [this]
247 Возвращает !IsCapturing()
```

<a id="sym-455438"></a>

## SMediaFrameworkCapture::MakeToolBar

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 270 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<class SWidget> SMediaFrameworkCapture::MakeToolBar()
```

AST · строки 270–338

```
272 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(TSharedPtr<FUICommandList>(), FMultiBoxCustomization::None);
273 Вызывает ToolBarBuilder.BeginSection(TEXT("Player"))
275 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([this] { EnabledCapture(true); }), FCanExecuteAction::CreateLambda([this] { return CanEnableViewport() && !IsCapturing(); })), NAME_None, LOCTEXT("Output_Label", "Capture"), LOCTEXT("Output_ToolTip", "Capture the camera's viewport and the render target."), FSlateIcon(FMediaFrameworkUtilitiesEditorStyle::GetStyleSetName(), "MediaCapture.Capture") )
290 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([this] { EnabledCapture(false); }), FCanExecuteAction::CreateLambda([this] { return IsCapturing(); }) ), NAME_None, LOCTEXT("Stop_Label", "Stop"), LOCTEXT("Stop_ToolTip", "Stop the capturing of the camera's viewport and the render target."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Stop") )
307 Вызывает ToolBarBuilder.EndSection()
309 Объявляет — FSlimHorizontalToolBarBuilder RightToolBarBuilder(TSharedPtr<FUICommandList>(), FMultiBoxCustomization::None);
311 Вызывает RightToolBarBuilder.BeginSection("Options")
313 Объявляет — FUIAction OpenSettingsMenuAction;
314 Записывает в OpenSettingsMenuAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([this] { return !IsCapturing(); })
316 Вызывает RightToolBarBuilder.AddComboButton( OpenSettingsMenuAction, FOnGetContent::CreateRaw(this, &SMediaFrameworkCapture::CreateSettingsMenu), LOCTEXT("Settings_Label", "Settings"), LOCTEXT("Settings_ToolTip", "Settings"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Settings") )
324 Вызывает RightToolBarBuilder.EndSection()
327 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() [ ToolBarBuilder.MakeWidget() ] +SHorizontalBox::Slot() .AutoWidth() [ RightToolBarBuilder.MakeWidget() ]
```

<a id="sym-455439"></a>

## SMediaFrameworkCapture::MakeToolBar::__anon469164080302

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 278 · function

```
SMediaFrameworkCapture::MakeToolBar::__anon469164080302
```

Лямбда AST · строки 278–280

```
277 Захват лямбды — [this]
279 Вызывает EnabledCapture(true)
```

<a id="sym-455440"></a>

## SMediaFrameworkCapture::MakeToolBar::__anon469164080402

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 282 · function

```
SMediaFrameworkCapture::MakeToolBar::__anon469164080402
```

Лямбда AST · строки 282–284

```
281 Захват лямбды — [this]
283 Возвращает CanEnableViewport() && !IsCapturing()
```

<a id="sym-455441"></a>

## SMediaFrameworkCapture::MakeToolBar::__anon469164080502

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 293 · function

```
SMediaFrameworkCapture::MakeToolBar::__anon469164080502
```

Лямбда AST · строки 293–295

```
292 Захват лямбды — [this]
294 Вызывает EnabledCapture(false)
```

<a id="sym-455442"></a>

## SMediaFrameworkCapture::MakeToolBar::__anon469164080602

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 297 · function

```
SMediaFrameworkCapture::MakeToolBar::__anon469164080602
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — [this]
298 Возвращает IsCapturing()
```

<a id="sym-455443"></a>

## SMediaFrameworkCapture::MakeToolBar::__anon469164080702

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 314 · function

```
SMediaFrameworkCapture::MakeToolBar::__anon469164080702
```

Лямбда AST · строки 314–314

```
314 Захват лямбды — [this]
314 Возвращает !IsCapturing()
```

<a id="sym-455444"></a>

## SMediaFrameworkCapture::CreateSettingsMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 340 · function

```
TSharedRef<SWidget> SMediaFrameworkCapture::CreateSettingsMenu()
```

AST · строки 340–441

```
342 Объявляет — FMenuBuilder SettingsMenuBuilder(true, nullptr);
345 Вызывает SettingsMenuBuilder.AddMenuEntry( LOCTEXT("SplitterOrientation_Label", "Vertical Split"), LOCTEXT("SplitterOrientation_Tooltip", "Split the captures vertically or horizontally."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { const FScopedTransaction Transaction(LOCTEXT("CaptureSplitterOrientation", "Capture Splitter Orientation")); GetMutableDefault<UMediaFrameworkMediaCaptureSettings>()->Modify(); GetMutableDefault<UMediaFrameworkMediaCaptureSettings>()->bIsVerticalSplitterOrientation = !GetDefault<UMediaFrameworkMediaCaptureSettings>()->bIsVerticalSplitterOrientation; Splitter->SetOrientation(GetDefault<UMediaFrameworkMediaCaptureSettings>()->bIsVerticalSplitterOrientation ? EOrientation::Orient_Vertical : EOrientation::Orient_Horizontal); GetMutableDefault<UMediaFrameworkMediaCaptureSettings>()->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this] { return GetDefault<UMediaFrameworkMediaCaptureSettings>()->bIsVerticalSplitterOrientation; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
368 Вызывает SettingsMenuBuilder.AddMenuEntry( LOCTEXT("SaveCaptureSetingsInWorld_Label", "Capture Settings Per Level"), LOCTEXT("SaveCaptureSetingsInWorld_Tooltip", "Should the Capture Setting be saved with the level or should they be saved in the editor settings (and be the same in every level)."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { const FScopedTransaction Transaction(LOCTEXT("CaptureSettingPerLevel", "Capture Settings Per World")); GetMutableDefault<UMediaFrameworkEditorCaptureSettings>()->Modify(); GetMutableDefault<UMediaFrameworkEditorCaptureSettings>()->bSaveCaptureSetingsInWorld = !GetDefault<UMediaFrameworkEditorCaptureSettings>()->bSaveCaptureSetingsInWorld; DetailView->SetObject(FindOrAddMediaFrameworkAssetUserData()); GetMutableDefault<UMediaFrameworkEditorCaptureSettings>()->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this] { return GetDefault<UMediaFrameworkEditorCaptureSettings>()->bSaveCaptureSetingsInWorld; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
391 Вызывает SettingsMenuBuilder.AddMenuEntry( LOCTEXT("AutoRestartCaptureOnChange_Label", "Auto Restart On Change"), LOCTEXT("AutoRestartCaptureOnChange_Tooltip", "Should the capture be restarted if the media output is modified."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { const FScopedTransaction Transaction(LOCTEXT("AutoRestartCaptureOnChange", "Auto Restart Capture On Change")); GetMutableDefault<UMediaFrameworkEditorCaptureSettings>()->Modify(); GetMutableDefault<UMediaFrameworkEditorCaptureSettings>()->bAutoRestartCaptureOnChange = !GetDefault<UMediaFrameworkEditorCaptureSettings>()->bAutoRestartCaptureOnChange; DetailView->SetObject(FindOrAddMediaFrameworkAssetUserData()); GetMutableDefault<UMediaFrameworkEditorCaptureSettings>()->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this] { return GetDefault<UMediaFrameworkEditorCaptureSettings>()->bAutoRestartCaptureOnChange; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
414 Вызывает SettingsMenuBuilder.BeginSection("ViewportCaptureSection", LOCTEXT("ViewportCaptureSectionHeader", "Viewport Capture"))
416 Операция — typedef SNumericVectorInputBox<int32, FIntPoint, 2> SNumericVectorInputBoxInt2;
418 Объявляет — const TSharedRef<SWidget> InputBox = SNew(SNumericVectorInputBoxInt2) .Font(FAppStyle::Get().GetFontStyle("PropertyWindow.NormalFont")) .AllowSpin(false) .bColorAxisLabels(false) .X(this, &SMediaFrameworkCapture::GetDefaultViewportSize, 0) .OnXChanged(this, &SMediaFrameworkCapture::DefaultViewportSizeChanged, 0) .OnXCommitted(this, &SMediaFrameworkCapture::DefaultViewportSizeCommitted, 0) .Y(this, &SMediaFrameworkCapture::GetDefaultViewportSize, 1) .OnYChanged(this, &SMediaFrameworkCapture::DefaultViewportSizeChanged, 1) .OnYCommitted(this, &SMediaFrameworkCapture::DefaultViewportSizeCommitted, 1);
429 Вызывает SettingsMenuBuilder.AddWidget(InputBox, LOCTEXT("DefaultViewportCaptureSize_Label", "Default Size"), false /*bInNoIndent*/, true /*bInSearchable*/, LOCTEXT("DefaultViewportCaptureSize_Tooltip", "Default resolution to use for viewport capture if it is not specified by the media output.") )
437 Вызывает SettingsMenuBuilder.EndSection()
440 Возвращает SettingsMenuBuilder.MakeWidget()
```

<a id="sym-455445"></a>

## SMediaFrameworkCapture::CreateSettingsMenu::__anon469164080802

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 351 · function

```
SMediaFrameworkCapture::CreateSettingsMenu::__anon469164080802
```

Лямбда AST · строки 351–357

```
350 Захват лямбды — [this]
352 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CaptureSplitterOrientation", "Capture Splitter Orientation"));
353 Вызывает GetMutableDefault<UMediaFrameworkMediaCaptureSettings>()->Modify()
354 Записывает в GetMutableDefault<UMediaFrameworkMediaCaptureSettings>()->bIsVerticalSplitterOrientation значение !GetDefault<UMediaFrameworkMediaCaptureSettings>()->bIsVerticalSplitterOrientation
355 Вызывает Splitter->SetOrientation(GetDefault<UMediaFrameworkMediaCaptureSettings>()->bIsVerticalSplitterOrientation ? EOrientation::Orient_Vertical : EOrientation::Orient_Horizontal)
356 Вызывает GetMutableDefault<UMediaFrameworkMediaCaptureSettings>()->SaveConfig()
```

<a id="sym-455446"></a>

## SMediaFrameworkCapture::CreateSettingsMenu::__anon469164080902

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 360 · function

```
SMediaFrameworkCapture::CreateSettingsMenu::__anon469164080902
```

Лямбда AST · строки 360–362

```
359 Захват лямбды — [this]
361 Возвращает GetDefault<UMediaFrameworkMediaCaptureSettings>()->bIsVerticalSplitterOrientation
```

<a id="sym-455447"></a>

## SMediaFrameworkCapture::CreateSettingsMenu::__anon469164080a02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 374 · function

```
SMediaFrameworkCapture::CreateSettingsMenu::__anon469164080a02
```

Лямбда AST · строки 374–380

```
373 Захват лямбды — [this]
375 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CaptureSettingPerLevel", "Capture Settings Per World"));
376 Вызывает GetMutableDefault<UMediaFrameworkEditorCaptureSettings>()->Modify()
377 Записывает в GetMutableDefault<UMediaFrameworkEditorCaptureSettings>()->bSaveCaptureSetingsInWorld значение !GetDefault<UMediaFrameworkEditorCaptureSettings>()->bSaveCaptureSetingsInWorld
378 Вызывает DetailView->SetObject(FindOrAddMediaFrameworkAssetUserData())
379 Вызывает GetMutableDefault<UMediaFrameworkEditorCaptureSettings>()->SaveConfig()
```

<a id="sym-455448"></a>

## SMediaFrameworkCapture::CreateSettingsMenu::__anon469164080b02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 383 · function

```
SMediaFrameworkCapture::CreateSettingsMenu::__anon469164080b02
```

Лямбда AST · строки 383–385

```
382 Захват лямбды — [this]
384 Возвращает GetDefault<UMediaFrameworkEditorCaptureSettings>()->bSaveCaptureSetingsInWorld
```

<a id="sym-455449"></a>

## SMediaFrameworkCapture::CreateSettingsMenu::__anon469164080c02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 397 · function

```
SMediaFrameworkCapture::CreateSettingsMenu::__anon469164080c02
```

Лямбда AST · строки 397–403

```
396 Захват лямбды — [this]
398 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AutoRestartCaptureOnChange", "Auto Restart Capture On Change"));
399 Вызывает GetMutableDefault<UMediaFrameworkEditorCaptureSettings>()->Modify()
400 Записывает в GetMutableDefault<UMediaFrameworkEditorCaptureSettings>()->bAutoRestartCaptureOnChange значение !GetDefault<UMediaFrameworkEditorCaptureSettings>()->bAutoRestartCaptureOnChange
401 Вызывает DetailView->SetObject(FindOrAddMediaFrameworkAssetUserData())
402 Вызывает GetMutableDefault<UMediaFrameworkEditorCaptureSettings>()->SaveConfig()
```

<a id="sym-455450"></a>

## SMediaFrameworkCapture::CreateSettingsMenu::__anon469164080d02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 406 · function

```
SMediaFrameworkCapture::CreateSettingsMenu::__anon469164080d02
```

Лямбда AST · строки 406–408

```
405 Захват лямбды — [this]
407 Возвращает GetDefault<UMediaFrameworkEditorCaptureSettings>()->bAutoRestartCaptureOnChange
```

<a id="sym-455451"></a>

## SMediaFrameworkCapture::GetDefaultViewportSize

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 443 · function

```
TOptional<int32> SMediaFrameworkCapture::GetDefaultViewportSize(int32 InValueIndex) const
```

AST · строки 443–450

```
445 Если (InValueIndex >= 0 && InValueIndex < 2)
447   Возвращает GetMutableDefault<UMediaFrameworkMediaCaptureSettings>()->DefaultViewportCaptureSize(InValueIndex)
449 Возвращает TOptional<int32>()
```

<a id="sym-455452"></a>

## SMediaFrameworkCapture::DefaultViewportSizeChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 452 · function

```
void SMediaFrameworkCapture::DefaultViewportSizeChanged(int32 InValue,int32 InValueIndex)
```

AST · строки 452–458

```
454 Если (InValueIndex >= 0 && InValueIndex < 2)
456   Записывает в GetMutableDefault<UMediaFrameworkMediaCaptureSettings>()->DefaultViewportCaptureSize(InValueIndex) значение InValue
```

<a id="sym-455453"></a>

## SMediaFrameworkCapture::DefaultViewportSizeCommitted

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 460 · function

```
void SMediaFrameworkCapture::DefaultViewportSizeCommitted(int32 InValue,ETextCommit::Type InCommitInfo,int32 InValueIndex)
```

AST · строки 460–472

```
462 Если (InCommitInfo == ETextCommit::OnEnter || InCommitInfo == ETextCommit::OnUserMovedFocus)
464   Если (InValueIndex >= 0 && InValueIndex < 2)
466     Объявляет — const FScopedTransaction Transaction(LOCTEXT("DefaultViewportCaptureSize_Transaction", "Default Viewport Capture Size"));
467     Вызывает GetMutableDefault<UMediaFrameworkMediaCaptureSettings>()->Modify()
468     Записывает в GetMutableDefault<UMediaFrameworkMediaCaptureSettings>()->DefaultViewportCaptureSize(InValueIndex) значение InValue
469     Вызывает GetMutableDefault<UMediaFrameworkMediaCaptureSettings>()->SaveConfig()
```

<a id="sym-455454"></a>

## SMediaFrameworkCapture::CanEnableViewport

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 474 · function

```
bool SMediaFrameworkCapture::CanEnableViewport() const
```

AST · строки 474–508

```
476 Объявляет — UMediaFrameworkWorldSettingsAssetUserData* AssetUserData = FindMediaFrameworkAssetUserData();
477 Объявляет — bool bEnabled = AssetUserData && (AssetUserData->ViewportCaptures.Num() || AssetUserData->RenderTargetCaptures.Num() || AssetUserData->CurrentViewportMediaOutput.MediaOutput != nullptr);
478 Если (bEnabled)
480   Перебор — for (const FMediaFrameworkCaptureCameraViewportCameraOutputInfo& Info : AssetUserData->ViewportCaptures)
482     Записывает в bEnabled значение Info.MediaOutput && Info.Cameras.Num() > 0
483     Перебор — for (const TSoftObjectPtr<AActor>& CameraActorRef : Info.Cameras)
485       Записывает в bEnabled значение bEnabled && CameraActorRef.IsValid()
488     Если (!bEnabled)
490       Выходит из ближайшего цикла или switch — break;
494   Если (bEnabled)
496     Перебор — for (const FMediaFrameworkCaptureRenderTargetCameraOutputInfo& Info : AssetUserData->RenderTargetCaptures)
498       Записывает в bEnabled значение Info.MediaOutput && Info.RenderTarget
500       Если (!bEnabled)
502         Выходит из ближайшего цикла или switch — break;
507 Возвращает bEnabled
```

<a id="sym-455455"></a>

## SMediaFrameworkCapture::EnabledCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 510 · function

```
void SMediaFrameworkCapture::EnabledCapture(bool bEnabled)
```

AST · строки 510–616

```
512 Если (bEnabled)
514   Записывает в bEnabled значение CanEnableViewport()
517 Если (bEnabled)
519   Если (bIsCapturing)
521     Вызывает EnabledCapture(false)
522     Перебор — for (const TWeakObjectPtr<UMediaOutput>& WeakMediaOutput : MediaOutputsWithDelegates)
524       Если (UMediaOutput* MediaOutput = WeakMediaOutput.Get())
526         Вызывает MediaOutput->OnOutputModified().RemoveAll(this)
530     Вызывает MediaOutputsWithDelegates.Reset()
533   Объявляет — UMediaFrameworkWorldSettingsAssetUserData* AssetUserData = FindOrAddMediaFrameworkAssetUserData();
534   Вызывает check(AssetUserData)
535   Перебор — for (const FMediaFrameworkCaptureCameraViewportCameraOutputInfo& Info : AssetUserData->ViewportCaptures)
537     Объявляет — TArray<TWeakObjectPtr<AActor>> InfoPreviewActors;
538     Вызывает InfoPreviewActors.Reserve(Info.Cameras.Num())
539     Перебор — for (const TSoftObjectPtr<AActor>& ActorRef : Info.Cameras)
541       Объявляет — AActor* Actor = ActorRef.Get();
542       Если (Actor)
544         Вызывает InfoPreviewActors.Add(Actor)
548     Объявляет — TSharedPtr<SMediaFrameworkCaptureCameraViewportWidget> CaptureCameraViewport = SNew(SMediaFrameworkCaptureCameraViewportWidget) .Owner(SharedThis(this)) .PreviewActors(InfoPreviewActors) .MediaOutput(Info.MediaOutput) .CaptureOptions(Info.CaptureOptions) .ViewMode(Info.ViewMode);
555     Вызывает Info.MediaOutput->OnOutputModified().AddSP(this, &SMediaFrameworkCapture::OnOutputModified)
556     Вызывает MediaOutputsWithDelegates.Add(Info.MediaOutput)
558     Вызывает CaptureBoxes->AddCaptureWidget(CaptureCameraViewport)
559     Вызывает CaptureCameraViewport->StartOutput()
560     Вызывает CaptureCameraViewports.Add(CaptureCameraViewport)
563   Перебор — for (const FMediaFrameworkCaptureRenderTargetCameraOutputInfo& Info : AssetUserData->RenderTargetCaptures)
565     Объявляет — TSharedPtr<SMediaFrameworkCaptureRenderTargetWidget> CaptureRenderTarget = SNew(SMediaFrameworkCaptureRenderTargetWidget) .Owner(SharedThis(this)) .MediaOutput(Info.MediaOutput) .CaptureOptions(Info.CaptureOptions) .RenderTarget(Info.RenderTarget);
571     Вызывает Info.MediaOutput->OnOutputModified().AddSP(this, &SMediaFrameworkCapture::OnOutputModified)
572     Вызывает MediaOutputsWithDelegates.Add(Info.MediaOutput)
574     Вызывает CaptureBoxes->AddCaptureWidget(CaptureRenderTarget)
575     Вызывает CaptureRenderTarget->StartOutput()
576     Вызывает CaptureRenderTargets.Add(CaptureRenderTarget)
579   Если (AssetUserData->CurrentViewportMediaOutput.MediaOutput != nullptr)
581     Вызывает SAssignNew(CaptureCurrentViewport, SMediaFrameworkCaptureCurrentViewportWidget) .Owner(SharedThis(this)) .MediaOutput(AssetUserData->CurrentViewportMediaOutput.MediaOutput) .CaptureOptions(AssetUserData->CurrentViewportMediaOutput.CaptureOptions) .ViewMode(AssetUserData->CurrentViewportMediaOutput.ViewMode)
587     Вызывает AssetUserData->CurrentViewportMediaOutput.MediaOutput->OnOutputModified().AddSP(this, &SMediaFrameworkCapture::OnOutputModified)
588     Вызывает MediaOutputsWithDelegates.Add(AssetUserData->CurrentViewportMediaOutput.MediaOutput)
590     Вызывает CaptureBoxes->AddCaptureWidget(CaptureCurrentViewport)
591     Вызывает CaptureCurrentViewport->StartOutput()
594 Иначе
596   Перебор — for (TSharedPtr<SMediaFrameworkCaptureCameraViewportWidget> CaptureCameraViewport : CaptureCameraViewports)
598     Вызывает CaptureBoxes->RemoveCaptureWidget(CaptureCameraViewport.ToSharedRef())
600   Вызывает CaptureCameraViewports.Reset()
602   Перебор — for (TSharedPtr<SMediaFrameworkCaptureRenderTargetWidget> CaptureRenderTarget : CaptureRenderTargets)
604     Вызывает CaptureBoxes->RemoveCaptureWidget(CaptureRenderTarget.ToSharedRef())
606   Вызывает CaptureRenderTargets.Reset()
608   Если (CaptureCurrentViewport.IsValid())
610     Вызывает CaptureBoxes->RemoveCaptureWidget(CaptureCurrentViewport)
612   Вызывает CaptureCurrentViewport.Reset()
615 Записывает в bIsCapturing значение CaptureCameraViewports.Num() > 0 || CaptureRenderTargets.Num() > 0 || CaptureCurrentViewport.IsValid()
```

<a id="sym-455456"></a>

## SMediaFrameworkCapture::FindMediaFrameworkAssetUserData

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 618 · function

```
UMediaFrameworkWorldSettingsAssetUserData * SMediaFrameworkCapture::FindMediaFrameworkAssetUserData() const
```

AST · строки 618–640

```
620 Объявляет — UMediaFrameworkWorldSettingsAssetUserData* Result = nullptr;
622 Если (GetDefault<UMediaFrameworkEditorCaptureSettings>()->bSaveCaptureSetingsInWorld)
624   Объявляет — UWorld* World = GEditor ? GEditor->GetEditorWorldContext(false).World() : nullptr;
625   Если (World)
627     Объявляет — AWorldSettings* WorldSetting = World ? World->GetWorldSettings() : nullptr;
628     Если (WorldSetting)
630       Записывает в Result значение CastChecked<UMediaFrameworkWorldSettingsAssetUserData>(WorldSetting->GetAssetUserDataOfClass(UMediaFrameworkWorldSettingsAssetUserData::StaticClass()), ECastCheckedType::NullAllowed)
634 Иначе
636   Записывает в Result значение GetMutableDefault<UMediaFrameworkEditorCaptureSettings>()
639 Возвращает Result
```

<a id="sym-455457"></a>

## SMediaFrameworkCapture::FindOrAddMediaFrameworkAssetUserData

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 642 · function

```
UMediaFrameworkWorldSettingsAssetUserData * SMediaFrameworkCapture::FindOrAddMediaFrameworkAssetUserData()
```

AST · строки 642–670

```
644 Объявляет — UMediaFrameworkWorldSettingsAssetUserData* Result = nullptr;
646 Если (GetDefault<UMediaFrameworkEditorCaptureSettings>()->bSaveCaptureSetingsInWorld)
648   Объявляет — UWorld* World = GEditor ? GEditor->GetEditorWorldContext(false).World() : nullptr;
649   Если (World)
651     Объявляет — AWorldSettings* WorldSetting = World ? World->GetWorldSettings() : nullptr;
652     Если (WorldSetting)
654       Записывает в Result значение CastChecked<UMediaFrameworkWorldSettingsAssetUserData>(WorldSetting->GetAssetUserDataOfClass(UMediaFrameworkWorldSettingsAssetUserData::StaticClass()), ECastCheckedType::NullAllowed)
656       Если (!Result)
658         Записывает в Result значение NewObject<UMediaFrameworkWorldSettingsAssetUserData>(WorldSetting)
659         Вызывает WorldSetting->AddAssetUserData(Result)
664 Иначе
666   Записывает в Result значение GetMutableDefault<UMediaFrameworkEditorCaptureSettings>()
669 Возвращает Result
```

<a id="sym-455458"></a>

## SMediaFrameworkCapture::NotifyPostChange

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 672 · function

```
void SMediaFrameworkCapture::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 672–678

```
674 Если (GetDefault<UMediaFrameworkEditorCaptureSettings>()->bSaveCaptureSetingsInWorld)
676   Вызывает GetMutableDefault<UMediaFrameworkEditorCaptureSettings>()->SaveConfig()
```

<a id="sym-455459"></a>

## SMediaFrameworkCapture::IsPropertyReadOnly

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 680 · function

```
bool SMediaFrameworkCapture::IsPropertyReadOnly(const FPropertyAndParent & PropertyAndParent) const
```

AST · строки 680–683

```
682 Возвращает !GetDefault<UMediaFrameworkEditorCaptureSettings>()->bSaveCaptureSetingsInWorld && PropertyAndParent.Property.GetFName() == GET_MEMBER_NAME_CHECKED(UMediaFrameworkWorldSettingsAssetUserData, ViewportCaptures)
```

<a id="sym-455460"></a>

## SMediaFrameworkCapture::OnMapChange

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 685 · function

```
void SMediaFrameworkCapture::OnMapChange(uint32 MapFlags)
```

AST · строки 685–690

```
687 Объявляет — UMediaFrameworkWorldSettingsAssetUserData* AssetUserData = FindOrAddMediaFrameworkAssetUserData();
688 Вызывает DetailView->SetObject(AssetUserData)
689 Вызывает EnabledCapture(false)
```

<a id="sym-455461"></a>

## SMediaFrameworkCapture::OnLevelActorsRemoved

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 692 · function

```
void SMediaFrameworkCapture::OnLevelActorsRemoved(AActor * InActor)
```

AST · строки 692–706

```
694 Объявляет — UMediaFrameworkWorldSettingsAssetUserData* AssetUserData = FindMediaFrameworkAssetUserData();
695 Если (AssetUserData)
697   Перебор — for (const FMediaFrameworkCaptureCameraViewportCameraOutputInfo& Info : AssetUserData->ViewportCaptures)
699     Если (Info.Cameras.Contains(InActor))
701       Вызывает EnabledCapture(false)
702       Завершает вызов без значения
```

<a id="sym-455462"></a>

## SMediaFrameworkCapture::OnAssetsDeleted

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 708 · function

```
void SMediaFrameworkCapture::OnAssetsDeleted(const TArray<UClass * > & DeletedAssetClasses)
```

AST · строки 708–734

```
710 Если (bIsCapturing)
712   Объявляет — bool bCheck = false;
713   Перебор — for(UClass* AssetClass : DeletedAssetClasses)
715     Если (AssetClass->IsChildOf<UTextureRenderTarget2D>())
717       Записывает в bCheck значение true
718       Выходит из ближайшего цикла или switch — break;
722   Если (bCheck)
724     Перебор — for(const TSharedPtr<SMediaFrameworkCaptureRenderTargetWidget>& Capture : CaptureRenderTargets)
726       Если (!Capture->IsValid())
728         Вызывает EnabledCapture(false)
729         Завершает вызов без значения
```

<a id="sym-455463"></a>

## SMediaFrameworkCapture::OnObjectPreEditChange

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 736 · function

```
void SMediaFrameworkCapture::OnObjectPreEditChange(UObject * Object,const FEditPropertyChain & PropertyChain)
```

AST · строки 736–743

```
738 Объявляет — UMediaFrameworkWorldSettingsAssetUserData* AssetUserData = FindMediaFrameworkAssetUserData();
739 Если (Object == AssetUserData)
741   Вызывает EnabledCapture(false)
```

<a id="sym-455464"></a>

## SMediaFrameworkCapture::OnOutputModified

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 745 · function

```
void SMediaFrameworkCapture::OnOutputModified(UMediaOutput * Output)
```

AST · строки 745–781

```
747 Если (bIsCapturing)
749   Если (GetDefault<UMediaFrameworkEditorCaptureSettings>()->bAutoRestartCaptureOnChange)
752     Если (!NextTickTimerHandle.IsValid())
754       Перебор — for (const TSharedPtr<SMediaFrameworkCaptureCameraViewportWidget>& CaptureWidget : CaptureCameraViewports)
756         Вызывает CaptureWidget->StopOutput()
759       Перебор — for (const TSharedPtr<SMediaFrameworkCaptureRenderTargetWidget>& CaptureWidget : CaptureRenderTargets)
761         Вызывает CaptureWidget->StopOutput()
764       Если (CaptureCurrentViewport)
766         Вызывает CaptureCurrentViewport->StopOutput()
769       Записывает в NextTickTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateLambda( []() mutable { if (TSharedPtr<SMediaFrameworkCapture> Capture = WidgetInstance.Pin()) { Capture->EnabledCapture(true); Capture->NextTickTimerHandle.Invalidate(); } }))
```

<a id="sym-455465"></a>

## SMediaFrameworkCapture::OnOutputModified::__anon469164080e02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 771 · function

```
SMediaFrameworkCapture::OnOutputModified::__anon469164080e02()
```

Лямбда AST · строки 771–777

```
770 Захват лямбды — []
772 Если (TSharedPtr<SMediaFrameworkCapture> Capture = WidgetInstance.Pin())
774   Вызывает Capture->EnabledCapture(true)
775   Вызывает Capture->NextTickTimerHandle.Invalidate()
```

<a id="sym-455466"></a>

## SMediaFrameworkCapture::OnPrePIE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 783 · function

```
void SMediaFrameworkCapture::OnPrePIE(bool)
```

AST · строки 783–789

```
785 Если (CaptureBoxes.IsValid())
787   Вызывает CaptureBoxes->OnPrePIE()
```

<a id="sym-455467"></a>

## SMediaFrameworkCapture::OnPostPIEStarted

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 791 · function

```
void SMediaFrameworkCapture::OnPostPIEStarted(bool)
```

AST · строки 791–799

```
793 Записывает в bIsInPIESession значение true
795 Если (CaptureBoxes.IsValid())
797   Вызывает CaptureBoxes->OnPostPIEStarted()
```

<a id="sym-455468"></a>

## SMediaFrameworkCapture::OnPrePIEEnded

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.cpp, строка 801 · function

```
void SMediaFrameworkCapture::OnPrePIEEnded(bool)
```

AST · строки 801–809

```
803 Записывает в bIsInPIESession значение false
805 Если (CaptureBoxes.IsValid())
807   Вызывает CaptureBoxes->OnPrePIEEnded()
```

<a id="sym-455469"></a>

## SMediaFrameworkCapture::RegisterNomadTabSpawner

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 68 · prototype

```
void SMediaFrameworkCapture::RegisterNomadTabSpawner(TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

[Разбор связанной реализации](symbols-0456.md#sym-455431)

<a id="sym-455470"></a>

## SMediaFrameworkCapture::UnregisterNomadTabSpawner

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 69 · prototype

```
void SMediaFrameworkCapture::UnregisterNomadTabSpawner()
```

[Разбор связанной реализации](symbols-0456.md#sym-455433)

<a id="sym-455471"></a>

## SMediaFrameworkCapture::GetPanelInstance

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 70 · prototype

```
TSharedPtr<SMediaFrameworkCapture> SMediaFrameworkCapture::GetPanelInstance()
```

[Разбор связанной реализации](symbols-0456.md#sym-455434)

<a id="sym-455472"></a>

## SMediaFrameworkCapture::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 76 · function

```
SMediaFrameworkCapture::SLATE_BEGIN_ARGS(SMediaFrameworkCapture)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-455473"></a>

## SMediaFrameworkCapture::~SMediaFrameworkCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 79 · prototype

```
SLATE_END_ARGS () SMediaFrameworkCapture::~SMediaFrameworkCapture()
```

Реализация для этой записи пока не установлена.

<a id="sym-455474"></a>

## SMediaFrameworkCapture::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 81 · prototype

```
void SMediaFrameworkCapture::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-455475"></a>

## SMediaFrameworkCapture::IsCapturing

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 83 · function

```
bool SMediaFrameworkCapture::IsCapturing() const
```

AST · строки 83–83

```
83 Возвращает bIsCapturing
```

<a id="sym-455476"></a>

## SMediaFrameworkCapture::EnabledCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 84 · prototype

```
void SMediaFrameworkCapture::EnabledCapture(bool bEnabled)
```

[Разбор связанной реализации](symbols-0456.md#sym-455455)

<a id="sym-455477"></a>

## SMediaFrameworkCapture::FindOrAddMediaFrameworkAssetUserData

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 85 · prototype

```
UMediaFrameworkWorldSettingsAssetUserData * SMediaFrameworkCapture::FindOrAddMediaFrameworkAssetUserData()
```

[Разбор связанной реализации](symbols-0456.md#sym-455457)

<a id="sym-455478"></a>

## SMediaFrameworkCapture::NotifyPostChange

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 88 · prototype

```
void SMediaFrameworkCapture::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0456.md#sym-455458)

<a id="sym-455479"></a>

## SMediaFrameworkCapture::IsPropertyReadOnly

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 89 · prototype

```
bool SMediaFrameworkCapture::IsPropertyReadOnly(const FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455459)

<a id="sym-455480"></a>

## SMediaFrameworkCapture::OnMapChange

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 91 · prototype

```
void SMediaFrameworkCapture::OnMapChange(uint32 InMapFlags)
```

[Разбор связанной реализации](symbols-0456.md#sym-455460)

<a id="sym-455481"></a>

## SMediaFrameworkCapture::OnLevelActorsRemoved

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 92 · prototype

```
void SMediaFrameworkCapture::OnLevelActorsRemoved(AActor * InActor)
```

[Разбор связанной реализации](symbols-0456.md#sym-455461)

<a id="sym-455482"></a>

## SMediaFrameworkCapture::OnAssetsDeleted

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 93 · prototype

```
void SMediaFrameworkCapture::OnAssetsDeleted(const TArray<UClass * > & DeletedAssetClasses)
```

[Разбор связанной реализации](symbols-0456.md#sym-455462)

<a id="sym-455483"></a>

## SMediaFrameworkCapture::OnObjectPreEditChange

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 94 · prototype

```
void SMediaFrameworkCapture::OnObjectPreEditChange(UObject * Object,const FEditPropertyChain & PropertyChain)
```

[Разбор связанной реализации](symbols-0456.md#sym-455463)

<a id="sym-455484"></a>

## SMediaFrameworkCapture::OnOutputModified

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 95 · prototype

```
void SMediaFrameworkCapture::OnOutputModified(UMediaOutput * Output)
```

[Разбор связанной реализации](symbols-0456.md#sym-455464)

<a id="sym-455485"></a>

## SMediaFrameworkCapture::MakeToolBar

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 97 · prototype

```
TSharedRef<class SWidget> SMediaFrameworkCapture::MakeToolBar()
```

Реализация для этой записи пока не установлена.

<a id="sym-455486"></a>

## SMediaFrameworkCapture::CreateSettingsMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 98 · prototype

```
TSharedRef<SWidget> SMediaFrameworkCapture::CreateSettingsMenu()
```

[Разбор связанной реализации](symbols-0456.md#sym-455444)

<a id="sym-455487"></a>

## SMediaFrameworkCapture::GetDefaultViewportSize

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 100 · prototype

```
TOptional<int32> SMediaFrameworkCapture::GetDefaultViewportSize(int32 InValueIndex) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455451)

<a id="sym-455488"></a>

## SMediaFrameworkCapture::DefaultViewportSizeChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 101 · prototype

```
void SMediaFrameworkCapture::DefaultViewportSizeChanged(int32 InValue,int32 InValueIndex)
```

[Разбор связанной реализации](symbols-0456.md#sym-455452)

<a id="sym-455489"></a>

## SMediaFrameworkCapture::DefaultViewportSizeCommitted

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 102 · prototype

```
void SMediaFrameworkCapture::DefaultViewportSizeCommitted(int32 InValue,ETextCommit::Type InCommitInfo,int32 InValueIndex)
```

[Разбор связанной реализации](symbols-0456.md#sym-455453)

<a id="sym-455490"></a>

## SMediaFrameworkCapture::CanEnableViewport

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 104 · prototype

```
bool SMediaFrameworkCapture::CanEnableViewport() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455454)

<a id="sym-455491"></a>

## SMediaFrameworkCapture::FindMediaFrameworkAssetUserData

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 105 · prototype

```
UMediaFrameworkWorldSettingsAssetUserData * SMediaFrameworkCapture::FindMediaFrameworkAssetUserData() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455456)

<a id="sym-455492"></a>

## SMediaFrameworkCapture::OnPrePIE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 107 · prototype

```
void SMediaFrameworkCapture::OnPrePIE(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0456.md#sym-455466)

<a id="sym-455493"></a>

## SMediaFrameworkCapture::OnPostPIEStarted

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 108 · prototype

```
void SMediaFrameworkCapture::OnPostPIEStarted(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0456.md#sym-455467)

<a id="sym-455494"></a>

## SMediaFrameworkCapture::OnPrePIEEnded

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCapture.h, строка 109 · prototype

```
void SMediaFrameworkCapture::OnPrePIEEnded(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0456.md#sym-455468)

<a id="sym-455495"></a>

## MediaFrameworkUtilities::GetTargetSize

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 39 · function

```
FIntPoint MediaFrameworkUtilities::GetTargetSize(const TWeakObjectPtr<UMediaOutput> & InMediaOutputWeak)
```

AST · строки 39–50

```
41 Если (const UMediaOutput* MediaOutputPtr = InMediaOutputWeak.Get())
43   Объявляет — const FIntPoint TargetSize = MediaOutputPtr->GetRequestedSize();
44   Если (TargetSize != UMediaOutput::RequestCaptureSourceSize)
46     Возвращает TargetSize
49 Возвращает GetMutableDefault<UMediaFrameworkMediaCaptureSettings>()->DefaultViewportCaptureSize
```

<a id="sym-455496"></a>

## MediaFrameworkUtilities::GetWidthOverride

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 52 · function

```
float MediaFrameworkUtilities::GetWidthOverride(const TWeakObjectPtr<UMediaOutput> InMediaOutputWeak)
```

AST · строки 52–61

```
54 Объявляет — float Ratio = 1.77777777f;
55 Объявляет — const FIntPoint TargetSize = GetTargetSize(InMediaOutputWeak);
56 Если (TargetSize.X > 0 && TargetSize.Y > 0)
58   Записывает в Ratio значение (float)TargetSize.X / (float)TargetSize.Y
60 Возвращает ViewportBoxDesiredSizeY * Ratio
```

<a id="sym-455497"></a>

## MediaFrameworkUtilities::FMediaFrameworkCaptureLevelEditorViewportClient::FMediaFrameworkCaptureLevelEditorViewportClient

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 73 · function

```
MediaFrameworkUtilities::FMediaFrameworkCaptureLevelEditorViewportClient::FMediaFrameworkCaptureLevelEditorViewportClient(const TSharedPtr<class SLevelViewport> & InLevelViewport,EViewModeIndex InViewModeIndex)
```

AST · строки 73–76

```
74 Инициализирует — : FLevelEditorViewportClient(InLevelViewport) , ViewModeIndex(InViewModeIndex)
76 Пустое тело функции.
```

<a id="sym-455498"></a>

## MediaFrameworkUtilities::FMediaFrameworkCaptureLevelEditorViewportClient::~FMediaFrameworkCaptureLevelEditorViewportClient

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 77 · function

```
MediaFrameworkUtilities::FMediaFrameworkCaptureLevelEditorViewportClient::~FMediaFrameworkCaptureLevelEditorViewportClient()
```

AST · строки 77–87

```
79 Если (GEditor)
81   Объявляет — FWorldContext* PIEWorldContext = GEditor->GetPIEWorldContext();
82   Если (PIEWorldContext)
84     Вызывает RemoveReferenceToWorldContext(*PIEWorldContext)
```

<a id="sym-455499"></a>

## MediaFrameworkUtilities::FMediaFrameworkCaptureLevelEditorViewportClient::GetWorld

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 89 · function

```
UWorld * MediaFrameworkUtilities::FMediaFrameworkCaptureLevelEditorViewportClient::GetWorld() const
```

AST · строки 89–96

```
91 Если (GEditor->PlayWorld)
93   Возвращает GEditor->PlayWorld
95 Возвращает Super::GetWorld()
```

<a id="sym-455500"></a>

## MediaFrameworkUtilities::FMediaFrameworkCaptureLevelEditorViewportClient::SetPIE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 98 · function

```
void MediaFrameworkUtilities::FMediaFrameworkCaptureLevelEditorViewportClient::SetPIE(bool bInIsPIE)
```

AST · строки 98–119

```
100 Объявляет — FWorldContext* PIEWorldContext = GEditor->GetPIEWorldContext();
101 Если (bInIsPIE)
103   Если (PIEWorldContext)
105     Вызывает RemoveReferenceToWorldContext(GEditor->GetEditorWorldContext())
106     Вызывает SetReferenceToWorldContext(*PIEWorldContext)
109 Иначе
111   Если (PIEWorldContext)
113     Вызывает RemoveReferenceToWorldContext(*PIEWorldContext)
115   Вызывает SetReferenceToWorldContext(GEditor->GetEditorWorldContext())
117 Вызывает SetViewMode(ViewModeIndex)
118 Вызывает SetRealtime(true)
```

<a id="sym-455501"></a>

## MediaFrameworkUtilities::FMediaFrameworkCaptureLevelEditorViewportClient::AutoSetPIE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 121 · function

```
void MediaFrameworkUtilities::FMediaFrameworkCaptureLevelEditorViewportClient::AutoSetPIE()
```

AST · строки 121–132

```
123 Если (GEditor->PlayWorld)
125   Вызывает SetPIE(true)
127 Иначе
129   Вызывает SetViewMode(ViewModeIndex)
130   Вызывает SetRealtime(true)
```

<a id="sym-455502"></a>

## SMediaFrameworkCaptureOutputWidget::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 143 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMediaFrameworkCaptureOutputWidget::Construct(const FArguments & InArgs)
```

AST · строки 143–148

```
145 Записывает в Owner значение InArgs._Owner
146 Записывает в MediaOutput значение InArgs._MediaOutput
147 Записывает в CaptureOptions значение InArgs._CaptureOptions
```

<a id="sym-455503"></a>

## SMediaFrameworkCaptureOutputWidget::StopOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 151 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMediaFrameworkCaptureOutputWidget::StopOutput()
```

AST · строки 151–158

```
153 Если (MediaCapture.IsValid())
155   Вызывает MediaCapture->StopCapture(false)
156   Вызывает MediaCapture.Reset()
```

<a id="sym-455504"></a>

## SMediaFrameworkCaptureOutputWidget::BuildBaseWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 160 · function

```
TSharedRef<SWidget> SMediaFrameworkCaptureOutputWidget::BuildBaseWidget(TSharedRef<SWidget> InnerWidget,const FString & CaptureType)
```

AST · строки 160–207

```
162 Объявляет — const FMargin SourceTextPadding(6.f, 2.f, 0.f, 2.f);
164 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f, 0.0f) .FillHeight(1.0f) .VAlign(EVerticalAlignment::VAlign_Top) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(this, &SMediaFrameworkCaptureOutputWidget::HandleIconText) .ColorAndOpacity(this, &SMediaFrameworkCaptureOutputWidget::HandleIconColorAndOpacity) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(SourceTextPadding) [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle(TEXT("NormalText"))) .Text(FText::FromString(CaptureType + TEXT(" - ") + MediaOutput->GetName())) ] ] + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .AutoHeight() [ // Live view of the Source SNew(SBox) .Visibility(EVisibility::HitTestInvisible) .WidthOverride(MakeAttributeLambda([this] { return FOptionalSize(MediaFrameworkUtilities::GetWidthOverride(MediaOutput)); })) .HeightOverride(MediaFrameworkUtilities::ViewportBoxDesiredSizeY) [ InnerWidget ] ]
```

<a id="sym-455505"></a>

## SMediaFrameworkCaptureOutputWidget::BuildBaseWidget::__anon67ca537d0102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 199 · function

```
SMediaFrameworkCaptureOutputWidget::BuildBaseWidget::__anon67ca537d0102
```

Лямбда AST · строки 199–201

```
198 Захват лямбды — [this]
200 Возвращает FOptionalSize(MediaFrameworkUtilities::GetWidthOverride(MediaOutput))
```

<a id="sym-455506"></a>

## SMediaFrameworkCaptureOutputWidget::HandleIconColorAndOpacity

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 209 · function

```
FSlateColor SMediaFrameworkCaptureOutputWidget::HandleIconColorAndOpacity() const
```

AST · строки 209–231

```
211 Объявляет — FSlateColor Result = FLinearColor::Red;
212 Если (MediaCapture.IsValid())
214   Объявляет — EMediaCaptureState State = MediaCapture->GetState();
215   Выбор ветви — switch (State)
217     Ветка EMediaCaptureState::Error
218     Ветка EMediaCaptureState::Stopped
219       Записывает в Result значение FLinearColor::Red
220       Выходит из ближайшего цикла или switch — break;
221     Ветка EMediaCaptureState::Capturing
222       Записывает в Result значение FLinearColor::Green
223       Выходит из ближайшего цикла или switch — break;
224     Ветка EMediaCaptureState::Preparing
225     Ветка EMediaCaptureState::StopRequested
226       Записывает в Result значение FLinearColor::Yellow
227       Выходит из ближайшего цикла или switch — break;
230 Возвращает Result
```

<a id="sym-455507"></a>

## SMediaFrameworkCaptureOutputWidget::HandleIconText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 233 · function

```
FText SMediaFrameworkCaptureOutputWidget::HandleIconText() const
```

AST · строки 233–259

```
235 Объявляет — FText Result = FEditorFontGlyphs::Ban;
236 Если (MediaCapture.IsValid())
238   Объявляет — static FText Video_Slash = FText::FromString(FString(TEXT("\xf4e2")));
240   Объявляет — EMediaCaptureState State = MediaCapture->GetState();
241   Выбор ветви — switch (State)
243     Ветка EMediaCaptureState::Error
244     Ветка EMediaCaptureState::Stopped
245       Записывает в Result значение Video_Slash
246       Выходит из ближайшего цикла или switch — break;
247     Ветка EMediaCaptureState::StopRequested
248       Записывает в Result значение FEditorFontGlyphs::Exclamation
249       Выходит из ближайшего цикла или switch — break;
250     Ветка EMediaCaptureState::Capturing
251       Записывает в Result значение FEditorFontGlyphs::Video_Camera
252       Выходит из ближайшего цикла или switch — break;
253     Ветка EMediaCaptureState::Preparing
254       Записывает в Result значение FEditorFontGlyphs::Hourglass_O
255       Выходит из ближайшего цикла или switch — break;
258 Возвращает Result
```

<a id="sym-455508"></a>

## SMediaFrameworkCaptureOutputWidget::IsValid

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 261 · function

```
bool SMediaFrameworkCaptureOutputWidget::IsValid() const
```

AST · строки 261–264

```
263 Возвращает MediaOutput.IsValid() && MediaCapture.IsValid()
```

<a id="sym-455509"></a>

## SMediaFrameworkCaptureCameraViewportWidget::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 270 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMediaFrameworkCaptureCameraViewportWidget::Construct(const FArguments & InArgs)
```

AST · строки 270–372

```
272 Записывает в PreviewActors значение InArgs._PreviewActors
273 Записывает в ViewMode значение InArgs._ViewMode
274 Записывает в CurrentLockCameraIndex значение 0
276 Объявляет — SMediaFrameworkCaptureOutputWidget::FArguments BaseArguments;
277 Записывает в BaseArguments._Owner значение InArgs._Owner
278 Записывает в BaseArguments._MediaOutput значение InArgs._MediaOutput
279 Записывает в BaseArguments._CaptureOptions значение InArgs._CaptureOptions
280 Вызывает SMediaFrameworkCaptureOutputWidget::Construct(BaseArguments)
282 Записывает в LevelViewportClient значение MakeShareable(new MediaFrameworkUtilities::FMediaFrameworkCaptureLevelEditorViewportClient(TSharedPtr<class SLevelViewport>(), ViewMode))
285 Записывает в LevelViewportClient->bSetListenerPosition значение false
288 Записывает в LevelViewportClient->EngineShowFlags значение FEngineShowFlags(ESFIM_Game)
289 Записывает в LevelViewportClient->LastEngineShowFlags значение FEngineShowFlags(ESFIM_Editor)
291 Записывает в LevelViewportClient->ViewportType значение LVT_Perspective
292 Записывает в LevelViewportClient->bDrawAxes значение false
293 Записывает в LevelViewportClient->bDisableInput значение true
294 Вызывает LevelViewportClient->SetAllowCinematicControl(false)
295 Вызывает LevelViewportClient->VisibilityDelegate.BindLambda([] {return true; })
296 Вызывает LevelViewportClient->AutoSetPIE()
299 Вызывает UpdateActivePreviewList(GEditor->PlayWorld != nullptr)
300 Вызывает LevelViewportClient->UpdateViewForLockedActor()
302 Записывает в ViewportWidget значение SNew(SViewport) .RenderDirectlyToWindow(false) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute()) .EnableGammaCorrection(false) // Scene rendering handles gamma correction .EnableBlending(false)
308 Записывает в SceneViewport значение FSceneViewport::Create(LevelViewportClient, ViewportWidget)
311 Объявляет — TSharedPtr<SWidget> GridPanelWidget = SNullWidget::NullWidget;
312 Объявляет — const int32 CameraNum = PreviewActors.Num();
313 Если (CameraNum > 1)
315   Объявляет — TSharedPtr<SGridPanel> GridPanel = SNew(SGridPanel);
316   Записывает в GridPanelWidget значение GridPanel
318   Объявляет — const int32 MaxCameraPerRow = 5;
320   Объявляет — int32 CameraIndexY = 0;
321   Объявляет — int32 CameraCounter = 0;
322   Цикл с условием — while (CameraCounter < CameraNum)
324     Цикл — for (int32 IndexX = 0; IndexX < MaxCameraPerRow && CameraCounter < CameraNum; ++CameraCounter, ++IndexX)
326       Операция — GridPanel->AddSlot(IndexX, CameraIndexY) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(FText::FromString(PreviewActors[CameraCounter]->GetActorLabel())) .OnClicked(FOnClicked::CreateLambda([this, CameraCounter]() { SetActorLock(CameraCounter); return FReply::Handled(); })) .IsEnabled_Lambda([this, CameraCounter]() { if (ActivePreviewActors.IsValidIndex(CameraCounter)) { return ActivePreviewActors[CameraCounter].IsValid(); } return false; }) ]
348     Операция — ++CameraIndexY
352 Операция — this->ChildSlot [ SNew(SBorder) .Padding(MediaFrameworkUtilities::Padding) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ GridPanelWidget.ToSharedRef() ] + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) .AutoHeight() [ BuildBaseWidget(ViewportWidget.ToSharedRef(), TEXT("Viewport Capture")) ] ] ]
```

<a id="sym-455510"></a>

## SMediaFrameworkCaptureCameraViewportWidget::Construct::__anon67ca537d0202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 295 · function

```
SMediaFrameworkCaptureCameraViewportWidget::Construct::__anon67ca537d0202
```

Лямбда AST · строки 295–295

```
295 Захват лямбды — []
295 Возвращает true
```

<a id="sym-455511"></a>

## SMediaFrameworkCaptureCameraViewportWidget::Construct::__anon67ca537d0302

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 333 · function

```
SMediaFrameworkCaptureCameraViewportWidget::Construct::__anon67ca537d0302()
```

Лямбда AST · строки 333–336

```
332 Захват лямбды — [this, CameraCounter]
334 Вызывает SetActorLock(CameraCounter)
335 Возвращает FReply::Handled()
```

<a id="sym-455512"></a>

## SMediaFrameworkCaptureCameraViewportWidget::Construct::__anon67ca537d0402

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 338 · function

```
SMediaFrameworkCaptureCameraViewportWidget::Construct::__anon67ca537d0402()
```

Лямбда AST · строки 338–345

```
337 Захват лямбды — [this, CameraCounter]
339 Если (ActivePreviewActors.IsValidIndex(CameraCounter))
341   Возвращает ActivePreviewActors[CameraCounter].IsValid()
344 Возвращает false
```

<a id="sym-455513"></a>

## SMediaFrameworkCaptureCameraViewportWidget::~SMediaFrameworkCaptureCameraViewportWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 375 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION SMediaFrameworkCaptureCameraViewportWidget::~SMediaFrameworkCaptureCameraViewportWidget()
```

Передаёт управление StopOutput без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 375–378

```
377 Вызывает StopOutput()
```

<a id="sym-455514"></a>

## SMediaFrameworkCaptureCameraViewportWidget::StartOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 380 · function

```
void SMediaFrameworkCaptureCameraViewportWidget::StartOutput()
```

AST · строки 380–393

```
382 Объявляет — UMediaOutput* MediaOutputPtr = MediaOutput.Get();
383 Если (MediaOutputPtr && SceneViewport.IsValid())
385   Вызывает MediaCapture.Reset(MediaOutputPtr->CreateMediaCapture())
386   Если (MediaCapture.IsValid())
388     Объявляет — const FIntPoint TargetSize = MediaFrameworkUtilities::GetTargetSize(MediaOutput);
389     Вызывает SceneViewport->SetFixedViewportSize(TargetSize.X, TargetSize.Y)
390     Вызывает MediaCapture->CaptureSceneViewport(SceneViewport, CaptureOptions)
```

<a id="sym-455515"></a>

## SMediaFrameworkCaptureCameraViewportWidget::StopOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 395 · function

```
void SMediaFrameworkCaptureCameraViewportWidget::StopOutput()
```

AST · строки 395–405

```
397 Вызывает Super::StopOutput()
399 Если (LevelViewportClient.IsValid())
401   Вызывает LevelViewportClient.Reset()
402   Вызывает ViewportWidget.Reset()
403   Вызывает SceneViewport.Reset()
```

<a id="sym-455516"></a>

## SMediaFrameworkCaptureCameraViewportWidget::OnPostPIEStarted

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 407 · function

```
void SMediaFrameworkCaptureCameraViewportWidget::OnPostPIEStarted()
```

AST · строки 407–416

```
409 Объявляет — const bool bIsPIE = true;
410 Если (LevelViewportClient.IsValid())
412   Вызывает LevelViewportClient->SetPIE(bIsPIE)
415 Вызывает UpdateActivePreviewList(bIsPIE)
```

<a id="sym-455517"></a>

## SMediaFrameworkCaptureCameraViewportWidget::OnPrePIEEnded

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 418 · function

```
void SMediaFrameworkCaptureCameraViewportWidget::OnPrePIEEnded()
```

AST · строки 418–427

```
420 Объявляет — const bool bIsPIE = false;
421 Вызывает UpdateActivePreviewList(bIsPIE)
423 Если (LevelViewportClient.IsValid())
425   Вызывает LevelViewportClient->SetPIE(bIsPIE)
```

<a id="sym-455518"></a>

## SMediaFrameworkCaptureCameraViewportWidget::SetActorLock

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 429 · function

```
void SMediaFrameworkCaptureCameraViewportWidget::SetActorLock(int32 CameraIndex)
```

AST · строки 429–440

```
431 Записывает в CurrentLockCameraIndex значение CameraIndex
432 Если (ActivePreviewActors.IsValidIndex(CurrentLockCameraIndex))
434   Вызывает LevelViewportClient->SetActorLock(ActivePreviewActors[CurrentLockCameraIndex].Get())
436 Иначе
438   Вызывает LevelViewportClient->SetActorLock(nullptr)
```

<a id="sym-455519"></a>

## SMediaFrameworkCaptureCameraViewportWidget::UpdateActivePreviewList

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 442 · function

```
void SMediaFrameworkCaptureCameraViewportWidget::UpdateActivePreviewList(bool bIsPIE)
```

AST · строки 442–474

```
444 Если (bIsPIE)
446   Вызывает ActivePreviewActors.Empty()
447   Перебор — for (TWeakObjectPtr<AActor> PreviewActor : PreviewActors)
449     Объявляет — AActor* PreviewActorPtr = PreviewActor.Get();
450     Если (PreviewActorPtr != nullptr)
452       Объявляет — const bool bIsAlreadyPIEActor = PreviewActorPtr->GetOutermost()->HasAnyPackageFlags(PKG_PlayInEditor);
453       Если (!bIsAlreadyPIEActor)
455         Объявляет — AActor* CounterpartActor = EditorUtilities::GetSimWorldCounterpartActor(PreviewActorPtr);
456         Если (CounterpartActor != nullptr)
458           Вызывает ActivePreviewActors.Add(CounterpartActor)
461       Иначе
463         Вызывает ActivePreviewActors.Add(PreviewActor)
468 Иначе
470   Записывает в ActivePreviewActors значение PreviewActors
473 Вызывает SetActorLock(CurrentLockCameraIndex)
```

<a id="sym-455520"></a>

## SMediaFrameworkCaptureRenderTargetWidget::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 480 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMediaFrameworkCaptureRenderTargetWidget::Construct(const FArguments & InArgs)
```

AST · строки 480–506

```
482 Записывает в RenderTarget значение InArgs._RenderTarget
484 Объявляет — SMediaFrameworkCaptureOutputWidget::FArguments BaseArguments;
485 Записывает в BaseArguments._Owner значение InArgs._Owner
486 Записывает в BaseArguments._MediaOutput значение InArgs._MediaOutput
487 Записывает в BaseArguments._CaptureOptions значение InArgs._CaptureOptions
488 Вызывает SMediaFrameworkCaptureOutputWidget::Construct(BaseArguments)
490 Объявляет — TSharedRef<SWidget> PictureBox = SNew(SMediaImage, RenderTarget.Get());
492 Операция — this->ChildSlot [ SNew(SBorder) .Padding(MediaFrameworkUtilities::Padding) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) [ BuildBaseWidget(PictureBox, TEXT("Render Target Capture")) ] ] ]
```

<a id="sym-455521"></a>

## SMediaFrameworkCaptureRenderTargetWidget::~SMediaFrameworkCaptureRenderTargetWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 509 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION SMediaFrameworkCaptureRenderTargetWidget::~SMediaFrameworkCaptureRenderTargetWidget()
```

Передаёт управление StopOutput без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 509–512

```
511 Вызывает StopOutput()
```

<a id="sym-455522"></a>

## SMediaFrameworkCaptureRenderTargetWidget::StartOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 514 · function

```
void SMediaFrameworkCaptureRenderTargetWidget::StartOutput()
```

AST · строки 514–526

```
516 Объявляет — UMediaOutput* MediaOutputPtr = MediaOutput.Get();
517 Объявляет — UTextureRenderTarget2D* RenderTargetPtr = RenderTarget.Get();
518 Если (MediaOutputPtr && RenderTargetPtr)
520   Вызывает MediaCapture.Reset(MediaOutputPtr->CreateMediaCapture())
521   Если (MediaCapture.IsValid())
523     Вызывает MediaCapture->CaptureTextureRenderTarget2D(RenderTargetPtr, CaptureOptions)
```

<a id="sym-455523"></a>

## SMediaFrameworkCaptureRenderTargetWidget::IsValid

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 528 · function

```
bool SMediaFrameworkCaptureRenderTargetWidget::IsValid() const
```

Возвращает результат RenderTarget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–531

```
530 Возвращает RenderTarget.IsValid()
```

<a id="sym-455524"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::FPreviousViewportClientFlags::FPreviousViewportClientFlags

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 536 · function

```
SMediaFrameworkCaptureCurrentViewportWidget::FPreviousViewportClientFlags::FPreviousViewportClientFlags()
```

Границы Ctags · строки 536–545

```
544 Пустое тело функции.
```

<a id="sym-455525"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 548 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMediaFrameworkCaptureCurrentViewportWidget::Construct(const FArguments & InArgs)
```

AST · строки 548–572

```
550 Записывает в ViewMode значение InArgs._ViewMode
552 Объявляет — SMediaFrameworkCaptureOutputWidget::FArguments BaseArguments;
553 Записывает в BaseArguments._Owner значение InArgs._Owner
554 Записывает в BaseArguments._MediaOutput значение InArgs._MediaOutput
555 Записывает в BaseArguments._CaptureOptions значение InArgs._CaptureOptions
556 Вызывает SMediaFrameworkCaptureOutputWidget::Construct(BaseArguments)
558 Операция — this->ChildSlot [ SNew(SBorder) .Padding(MediaFrameworkUtilities::Padding) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) [ BuildBaseWidget(SNullWidget::NullWidget, TEXT("Current Viewport Capture")) ] ] ]
```

<a id="sym-455526"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::~SMediaFrameworkCaptureCurrentViewportWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 575 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION SMediaFrameworkCaptureCurrentViewportWidget::~SMediaFrameworkCaptureCurrentViewportWidget()
```

Передаёт управление StopOutput без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 575–578

```
577 Вызывает StopOutput()
```

<a id="sym-455527"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::StartOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 580 · function

```
void SMediaFrameworkCaptureCurrentViewportWidget::StartOutput()
```

AST · строки 580–651

```
582 Вызывает ShutdownViewport()
584 Объявляет — UMediaOutput* MediaOutputPtr = MediaOutput.Get();
585 Если (MediaOutputPtr)
587   Вызывает MediaCapture.Reset(MediaOutputPtr->CreateMediaCapture())
588   Если (MediaCapture.IsValid())
590     Объявляет — TSharedPtr<FSceneViewport> SceneViewport;
593     Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
595       Если (Context.WorldType == EWorldType::PIE)
597         Объявляет — UEditorEngine* EditorEngine = CastChecked<UEditorEngine>(GEngine);
598         Объявляет — FSlatePlayInEditorInfo& Info = EditorEngine->SlatePlayInEditorMap.FindChecked(Context.ContextHandle);
599         Если (Info.SlatePlayInEditorWindowViewport.IsValid())
601           Записывает в SceneViewport значение Info.SlatePlayInEditorWindowViewport
606     Если (!SceneViewport.IsValid())
609       Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::Get().GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
610       Объявляет — TSharedPtr<IAssetViewport> ViewportInterface = LevelEditorModule.GetFirstActiveViewport();
611       Если (ViewportInterface.IsValid())
613         Записывает в LevelViewport значение ViewportInterface
614         Записывает в SceneViewport значение ViewportInterface->GetSharedActiveViewport()
616         Объявляет — FEditorViewportClient& ViewportClient = ViewportInterface->GetAssetViewportClient();
619         Записывает в ViewportClientFlags.bRealTime значение ViewportClient.IsRealtime()
620         Записывает в ViewportClientFlags.bSetListenerPosition значение ViewportClient.bSetListenerPosition
621         Записывает в ViewportClientFlags.bDrawAxes значение ViewportClient.bDrawAxes
622         Записывает в ViewportClientFlags.bDisableInput значение ViewportClient.bDisableInput
623         Записывает в ViewportClientFlags.bAllowCinematicControl значение ViewportClient.AllowsCinematicControl()
624         Записывает в ViewportClientFlags.VisibilityDelegate значение ViewportClient.VisibilityDelegate
627         Вызывает ViewportClient.SetRealtime(true)
628         Записывает в ViewportClient.bSetListenerPosition значение false
629         Записывает в ViewportClient.bDrawAxes значение false
632         Записывает в ViewportClient.bDisableInput значение CaptureOptions.ResizeMethod != EMediaCaptureResizeMethod::ResizeInRenderPass ? true : ViewportClient.bDisableInput
633         Вызывает ViewportClient.SetAllowCinematicControl(false)
634         Вызывает ViewportClient.VisibilityDelegate.BindLambda([] { return true; })
638     Если (SceneViewport.IsValid())
640       Вызывает GEditor->OnLevelViewportClientListChanged().AddSP(this, &SMediaFrameworkCaptureCurrentViewportWidget::OnLevelViewportClientListChanged)
641       Записывает в EditorSceneViewport значение SceneViewport
642       Вызывает MediaCapture->OnStateChangedNative.AddSP(this, &SMediaFrameworkCaptureCurrentViewportWidget::OnMediaCaptureStateChanged)
644       Если (!MediaCapture->CaptureSceneViewport(SceneViewport, CaptureOptions))
646         Вызывает ShutdownViewport()
```

<a id="sym-455528"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::StartOutput::__anon67ca537d0502

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 634 · function

```
SMediaFrameworkCaptureCurrentViewportWidget::StartOutput::__anon67ca537d0502
```

Лямбда AST · строки 634–634

```
634 Захват лямбды — []
634 Возвращает true
```

<a id="sym-455529"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::StopOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 653 · function

```
void SMediaFrameworkCaptureCurrentViewportWidget::StopOutput()
```

AST · строки 653–660

```
655 Если (MediaCapture.IsValid())
657   Вызывает MediaCapture->StopCapture(false)
659 Вызывает ShutdownViewport()
```

<a id="sym-455530"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::OnLevelViewportClientListChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 662 · function

```
void SMediaFrameworkCaptureCurrentViewportWidget::OnLevelViewportClientListChanged()
```

AST · строки 662–682

```
664 Объявляет — bool bFound = false;
665 Объявляет — TSharedPtr<FSceneViewport> EditorSceneViewportPtr = EditorSceneViewport.Pin();
666 Если (EditorSceneViewportPtr.IsValid())
668   Перебор — for (FLevelEditorViewportClient* ViewportClient : GEditor->GetLevelViewportClients())
670     Если (ViewportClient->Viewport == EditorSceneViewportPtr.Get())
672       Записывает в bFound значение true
673       Выходит из ближайшего цикла или switch — break;
678 Если (!bFound)
680   Вызывает ShutdownViewport()
```

<a id="sym-455531"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::OnMediaCaptureStateChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 684 · function

```
void SMediaFrameworkCaptureCurrentViewportWidget::OnMediaCaptureStateChanged()
```

AST · строки 684–694

```
686 Если (MediaCapture.IsValid())
688   Объявляет — EMediaCaptureState State = MediaCapture->GetState();
689   Если (State != EMediaCaptureState::Capturing && State != EMediaCaptureState::Preparing)
691     Вызывает ShutdownViewport()
```

<a id="sym-455532"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::OnPrePIE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 696 · function

```
void SMediaFrameworkCaptureCurrentViewportWidget::OnPrePIE()
```

Передаёт управление StopOutput без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 696–699

```
698 Вызывает StopOutput()
```

<a id="sym-455533"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::OnPrePIEEnded

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 701 · function

```
void SMediaFrameworkCaptureCurrentViewportWidget::OnPrePIEEnded()
```

Передаёт управление StopOutput без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 701–704

```
703 Вызывает StopOutput()
```

<a id="sym-455534"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::ShutdownViewport

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.cpp, строка 706 · function

```
void SMediaFrameworkCaptureCurrentViewportWidget::ShutdownViewport()
```

AST · строки 706–728

```
708 Вызывает GEditor->OnLevelViewportClientListChanged().RemoveAll(this)
710 Объявляет — TSharedPtr<FSceneViewport> EditorSceneViewportPin = EditorSceneViewport.Pin();
711 Объявляет — TSharedPtr<IAssetViewport> LevelViewportPin = LevelViewport.Pin();
712 Если (LevelViewportPin.IsValid() && LevelViewportPin->GetSharedActiveViewport() == EditorSceneViewportPin)
714   Объявляет — FEditorViewportClient& ViewportClient = LevelViewportPin->GetAssetViewportClient();
717   Вызывает ViewportClient.SetRealtime(ViewportClientFlags.bRealTime)
718   Записывает в ViewportClient.bSetListenerPosition значение ViewportClientFlags.bSetListenerPosition
719   Записывает в ViewportClient.bDrawAxes значение ViewportClientFlags.bDrawAxes
720   Записывает в ViewportClient.bDisableInput значение ViewportClientFlags.bDisableInput
721   Вызывает ViewportClient.SetAllowCinematicControl(ViewportClientFlags.bAllowCinematicControl)
722   Записывает в ViewportClient.VisibilityDelegate значение ViewportClientFlags.VisibilityDelegate
725 Вызывает LevelViewport.Reset()
726 Вызывает EditorSceneViewport.Reset()
727 Вызывает MediaCapture.Reset()
```

<a id="sym-455535"></a>

## SMediaFrameworkCaptureOutputWidget::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 34 · function

```
SMediaFrameworkCaptureOutputWidget::SLATE_BEGIN_ARGS(SMediaFrameworkCaptureOutputWidget)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-455536"></a>

## SMediaFrameworkCaptureOutputWidget::SLATE_ARGUMENT

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 35 · prototype

```
SMediaFrameworkCaptureOutputWidget::SLATE_ARGUMENT(TWeakPtr<SMediaFrameworkCapture>,Owner)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-455537"></a>

## SMediaFrameworkCaptureOutputWidget::StopOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 42 · prototype

```
void SMediaFrameworkCaptureOutputWidget::StopOutput()
```

Реализация для этой записи пока не установлена.

<a id="sym-455538"></a>

## SMediaFrameworkCaptureOutputWidget::BuildBaseWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 44 · prototype

```
TSharedRef<SWidget> SMediaFrameworkCaptureOutputWidget::BuildBaseWidget(TSharedRef<SWidget> InnerWidget,const FString & CaptureType)
```

[Разбор связанной реализации](symbols-0456.md#sym-455504)

<a id="sym-455539"></a>

## SMediaFrameworkCaptureOutputWidget::HandleIconColorAndOpacity

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 46 · prototype

```
FSlateColor SMediaFrameworkCaptureOutputWidget::HandleIconColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455506)

<a id="sym-455540"></a>

## SMediaFrameworkCaptureOutputWidget::HandleIconImage

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 47 · prototype

```
const FSlateBrush * SMediaFrameworkCaptureOutputWidget::HandleIconImage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-455541"></a>

## SMediaFrameworkCaptureOutputWidget::HandleIconText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 48 · prototype

```
FText SMediaFrameworkCaptureOutputWidget::HandleIconText() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455507)

<a id="sym-455542"></a>

## SMediaFrameworkCaptureOutputWidget::IsValid

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 49 · prototype

```
bool SMediaFrameworkCaptureOutputWidget::IsValid() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455508)

<a id="sym-455543"></a>

## SMediaFrameworkCaptureOutputWidget::OnPrePIE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 51 · function

```
void SMediaFrameworkCaptureOutputWidget::OnPrePIE()
```

Границы Ctags · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-455544"></a>

## SMediaFrameworkCaptureOutputWidget::OnPostPIEStarted

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 52 · function

```
void SMediaFrameworkCaptureOutputWidget::OnPostPIEStarted()
```

Границы Ctags · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-455545"></a>

## SMediaFrameworkCaptureOutputWidget::OnPrePIEEnded

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 53 · function

```
void SMediaFrameworkCaptureOutputWidget::OnPrePIEEnded()
```

Границы Ctags · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-455546"></a>

## SMediaFrameworkCaptureCameraViewportWidget::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 71 · function

```
SMediaFrameworkCaptureCameraViewportWidget::SLATE_BEGIN_ARGS(SMediaFrameworkCaptureCameraViewportWidget)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-455547"></a>

## SMediaFrameworkCaptureCameraViewportWidget::SLATE_ARGUMENT

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 72 · prototype

```
SMediaFrameworkCaptureCameraViewportWidget::SLATE_ARGUMENT(TWeakPtr<SMediaFrameworkCapture>,Owner)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-455548"></a>

## SMediaFrameworkCaptureCameraViewportWidget::~SMediaFrameworkCaptureCameraViewportWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 80 · prototype

```
SMediaFrameworkCaptureCameraViewportWidget::~SMediaFrameworkCaptureCameraViewportWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-455549"></a>

## SMediaFrameworkCaptureCameraViewportWidget::StartOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 82 · prototype

```
void SMediaFrameworkCaptureCameraViewportWidget::StartOutput()
```

[Разбор связанной реализации](symbols-0456.md#sym-455514)

<a id="sym-455550"></a>

## SMediaFrameworkCaptureCameraViewportWidget::StopOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 83 · prototype

```
void SMediaFrameworkCaptureCameraViewportWidget::StopOutput()
```

[Разбор связанной реализации](symbols-0456.md#sym-455515)

<a id="sym-455551"></a>

## SMediaFrameworkCaptureCameraViewportWidget::OnPostPIEStarted

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 85 · prototype

```
void SMediaFrameworkCaptureCameraViewportWidget::OnPostPIEStarted()
```

[Разбор связанной реализации](symbols-0456.md#sym-455516)

<a id="sym-455552"></a>

## SMediaFrameworkCaptureCameraViewportWidget::OnPrePIEEnded

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 86 · prototype

```
void SMediaFrameworkCaptureCameraViewportWidget::OnPrePIEEnded()
```

[Разбор связанной реализации](symbols-0456.md#sym-455517)

<a id="sym-455553"></a>

## SMediaFrameworkCaptureCameraViewportWidget::SetActorLock

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 89 · prototype

```
void SMediaFrameworkCaptureCameraViewportWidget::SetActorLock(int32 CameraIndex)
```

[Разбор связанной реализации](symbols-0456.md#sym-455518)

<a id="sym-455554"></a>

## SMediaFrameworkCaptureCameraViewportWidget::UpdateActivePreviewList

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 90 · prototype

```
void SMediaFrameworkCaptureCameraViewportWidget::UpdateActivePreviewList(bool bIsPIE)
```

[Разбор связанной реализации](symbols-0456.md#sym-455519)

<a id="sym-455555"></a>

## SMediaFrameworkCaptureRenderTargetWidget::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 111 · function

```
SMediaFrameworkCaptureRenderTargetWidget::SLATE_BEGIN_ARGS(SMediaFrameworkCaptureRenderTargetWidget)
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-455556"></a>

## SMediaFrameworkCaptureRenderTargetWidget::SLATE_ARGUMENT

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 112 · prototype

```
SMediaFrameworkCaptureRenderTargetWidget::SLATE_ARGUMENT(TWeakPtr<SMediaFrameworkCapture>,Owner)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-455557"></a>

## SMediaFrameworkCaptureRenderTargetWidget::~SMediaFrameworkCaptureRenderTargetWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 119 · prototype

```
SMediaFrameworkCaptureRenderTargetWidget::~SMediaFrameworkCaptureRenderTargetWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-455558"></a>

## SMediaFrameworkCaptureRenderTargetWidget::StartOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 121 · prototype

```
void SMediaFrameworkCaptureRenderTargetWidget::StartOutput()
```

[Разбор связанной реализации](symbols-0456.md#sym-455522)

<a id="sym-455559"></a>

## SMediaFrameworkCaptureRenderTargetWidget::IsValid

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 123 · prototype

```
bool SMediaFrameworkCaptureRenderTargetWidget::IsValid() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455523)

<a id="sym-455560"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 140 · function

```
SMediaFrameworkCaptureCurrentViewportWidget::SLATE_BEGIN_ARGS(SMediaFrameworkCaptureCurrentViewportWidget)
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-455561"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::SLATE_ARGUMENT

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 141 · prototype

```
SMediaFrameworkCaptureCurrentViewportWidget::SLATE_ARGUMENT(TWeakPtr<SMediaFrameworkCapture>,Owner)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-455562"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::~SMediaFrameworkCaptureCurrentViewportWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 148 · prototype

```
SMediaFrameworkCaptureCurrentViewportWidget::~SMediaFrameworkCaptureCurrentViewportWidget()
```

Реализация для этой записи пока не установлена.

<a id="sym-455563"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::StopOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 149 · prototype

```
void SMediaFrameworkCaptureCurrentViewportWidget::StopOutput()
```

[Разбор связанной реализации](symbols-0456.md#sym-455529)

<a id="sym-455564"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::StartOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 151 · prototype

```
void SMediaFrameworkCaptureCurrentViewportWidget::StartOutput()
```

[Разбор связанной реализации](symbols-0456.md#sym-455527)

<a id="sym-455565"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::OnPrePIE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 153 · prototype

```
void SMediaFrameworkCaptureCurrentViewportWidget::OnPrePIE()
```

[Разбор связанной реализации](symbols-0456.md#sym-455532)

<a id="sym-455566"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::OnPrePIEEnded

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 154 · prototype

```
void SMediaFrameworkCaptureCurrentViewportWidget::OnPrePIEEnded()
```

[Разбор связанной реализации](symbols-0456.md#sym-455533)

<a id="sym-455567"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::FPreviousViewportClientFlags::FPreviousViewportClientFlags

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 158 · prototype

```
SMediaFrameworkCaptureCurrentViewportWidget::FPreviousViewportClientFlags::FPreviousViewportClientFlags()
```

[Разбор связанной реализации](symbols-0456.md#sym-455524)

<a id="sym-455568"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::ShutdownViewport

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 170 · prototype

```
void SMediaFrameworkCaptureCurrentViewportWidget::ShutdownViewport()
```

[Разбор связанной реализации](symbols-0456.md#sym-455534)

<a id="sym-455569"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::OnLevelViewportClientListChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 171 · prototype

```
void SMediaFrameworkCaptureCurrentViewportWidget::OnLevelViewportClientListChanged()
```

[Разбор связанной реализации](symbols-0456.md#sym-455530)

<a id="sym-455570"></a>

## SMediaFrameworkCaptureCurrentViewportWidget::OnMediaCaptureStateChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/CaptureTab/SMediaFrameworkCaptureOutputWidget.h, строка 172 · prototype

```
void SMediaFrameworkCaptureCurrentViewportWidget::OnMediaCaptureStateChanged()
```

[Разбор связанной реализации](symbols-0456.md#sym-455531)

<a id="sym-455571"></a>

## FMediaBundleActorDetails::MakeInstance

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleActorDetails.cpp, строка 14 · function

```
TSharedRef<IDetailCustomization> FMediaBundleActorDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами  new FMediaBundleActorDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает MakeShareable( new FMediaBundleActorDetails)
```

<a id="sym-455572"></a>

## FMediaBundleActorDetails::CustomizeDetails

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleActorDetails.cpp, строка 19 · function

```
void FMediaBundleActorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 19–107

```
21 Объявляет — IDetailCategoryBuilder& MediaBundleCategory = DetailBuilder.EditCategory( "MediaBundle" );
23 Объявляет — const bool bForAdvanced = false;
24 Объявляет — const FText PlayTextString = LOCTEXT("PlayMedia", "Request Play Media");
25 Объявляет — const FText CloseTextString = LOCTEXT("CloseMedia", "Request Close Media");
27 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
28 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
30 Объявляет — TSharedPtr<TArray<TWeakObjectPtr<AMediaBundleActorBase>>> ActorsListPtr = MakeShared<TArray<TWeakObjectPtr<AMediaBundleActorBase>>>();
31 Вызывает ActorsListPtr->Reserve(Objects.Num())
32 Перебор — for(TWeakObjectPtr<UObject>& Obj : Objects)
34   Объявляет — TWeakObjectPtr<AMediaBundleActorBase> ActorPtr = Cast<AMediaBundleActorBase>(Obj.Get());
35   Если (ActorPtr.IsValid())
37     Вызывает ActorsListPtr->Add(ActorPtr)
42 Операция — MediaBundleCategory.AddCustomRow(PlayTextString, bForAdvanced ) .NameContent() [ SNullWidget::NullWidget ] .ValueContent() .VAlign(VAlign_Center) .MaxDesiredWidth(250) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .VAlign(VAlign_Center) .Text(PlayTextString) .IsEnabled_Lambda([ActorsListPtr]() { return ActorsListPtr->ContainsByPredicate([&](const TWeakObjectPtr<AMediaBundleActorBase>& Other) { return (Other.IsValid() ? !Other->IsPlayRequested() : false); }); }) .OnClicked_Lambda([ActorsListPtr]() -> FReply { for(auto& ActorPtr : *ActorsListPtr) { if (AMediaBundleActorBase* Actor = ActorPtr.Get()) { Actor->RequestOpenMediaSource(); } } return FReply::Handled(); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4, 0, 0, 0) [ SNew(SButton) .VAlign(VAlign_Center) .Text(CloseTextString) .IsEnabled_Lambda([ActorsListPtr]() { return ActorsListPtr->ContainsByPredicate([&](const TWeakObjectPtr<AMediaBundleActorBase>& Other) { return (Other.IsValid() ? Other->IsPlayRequested() : false); }); }) .OnClicked(FOnClicked::CreateLambda([ActorsListPtr]() { for (auto& ActorPtr : *ActorsListPtr) { if (AMediaBundleActorBase* Actor = ActorPtr.Get()) { Actor->RequestCloseMediaSource(); } } return FReply::Handled(); })) ] ]
```

<a id="sym-455573"></a>

## FMediaBundleActorDetails::CustomizeDetails::__anon050d5d320102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleActorDetails.cpp, строка 60 · function

```
FMediaBundleActorDetails::CustomizeDetails::__anon050d5d320102()
```

Лямбда AST · строки 60–65

```
59 Захват лямбды — [ActorsListPtr]
61 Возвращает ActorsListPtr->ContainsByPredicate([&](const TWeakObjectPtr<AMediaBundleActorBase>& Other) { return (Other.IsValid() ? !Other->IsPlayRequested() : false); })
```

<a id="sym-455574"></a>

## FMediaBundleActorDetails::CustomizeDetails::__anon050d5d320102::__anon050d5d320202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleActorDetails.cpp, строка 62 · function

```
FMediaBundleActorDetails::CustomizeDetails::__anon050d5d320102::__anon050d5d320202(const TWeakObjectPtr<AMediaBundleActorBase>& Other)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [&]
63 Возвращает (Other.IsValid() ? !Other->IsPlayRequested() : false)
```

<a id="sym-455575"></a>

## FMediaBundleActorDetails::CustomizeDetails::__anon050d5d320302

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleActorDetails.cpp, строка 67 · function

```
FReply FMediaBundleActorDetails::CustomizeDetails::__anon050d5d320302()
```

Лямбда AST · строки 67–76

```
66 Захват лямбды — [ActorsListPtr]
68 Перебор — for(auto& ActorPtr : *ActorsListPtr)
70   Если (AMediaBundleActorBase* Actor = ActorPtr.Get())
72     Вызывает Actor->RequestOpenMediaSource()
75 Возвращает FReply::Handled()
```

<a id="sym-455576"></a>

## FMediaBundleActorDetails::CustomizeDetails::__anon050d5d320402

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleActorDetails.cpp, строка 88 · function

```
FMediaBundleActorDetails::CustomizeDetails::__anon050d5d320402()
```

Лямбда AST · строки 88–93

```
87 Захват лямбды — [ActorsListPtr]
89 Возвращает ActorsListPtr->ContainsByPredicate([&](const TWeakObjectPtr<AMediaBundleActorBase>& Other) { return (Other.IsValid() ? Other->IsPlayRequested() : false); })
```

<a id="sym-455577"></a>

## FMediaBundleActorDetails::CustomizeDetails::__anon050d5d320402::__anon050d5d320502

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleActorDetails.cpp, строка 90 · function

```
FMediaBundleActorDetails::CustomizeDetails::__anon050d5d320402::__anon050d5d320502(const TWeakObjectPtr<AMediaBundleActorBase>& Other)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [&]
91 Возвращает (Other.IsValid() ? Other->IsPlayRequested() : false)
```

<a id="sym-455578"></a>

## FMediaBundleActorDetails::CustomizeDetails::__anon050d5d320602

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleActorDetails.cpp, строка 95 · function

```
FMediaBundleActorDetails::CustomizeDetails::__anon050d5d320602()
```

Лямбда AST · строки 95–104

```
94 Захват лямбды — [ActorsListPtr]
96 Перебор — for (auto& ActorPtr : *ActorsListPtr)
98   Если (AMediaBundleActorBase* Actor = ActorPtr.Get())
100     Вызывает Actor->RequestCloseMediaSource()
103 Возвращает FReply::Handled()
```

<a id="sym-455579"></a>

## FMediaBundleActorDetails::MakeInstance

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleActorDetails.h, строка 13 · prototype

```
TSharedRef<IDetailCustomization> FMediaBundleActorDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0456.md#sym-455571)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-455580"></a>

## FMediaBundleActorDetails::CustomizeDetails

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleActorDetails.h, строка 16 · prototype

```
void FMediaBundleActorDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0456.md#sym-455572)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-455581"></a>

## UMediaBundleFactoryNew::UMediaBundleFactoryNew

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleFactoryNew.cpp, строка 17 · function

```
UMediaBundleFactoryNew::UMediaBundleFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–23

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в SupportedClass значение UMediaBundle::StaticClass()
21 Записывает в bCreateNew значение true
22 Записывает в bEditAfterNew значение true
```

<a id="sym-455582"></a>

## UMediaBundleFactoryNew::FactoryCreateNew

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleFactoryNew.cpp, строка 35 · function

```
UObject * UMediaBundleFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 35–46

```
37 Объявляет — UMediaBundle* NewMediaBundle = NewObject<UMediaBundle>(InParent, InClass, InName, Flags);
38 Вызывает NewMediaBundle->CreateInternalsEditor()
40 Если (FEngineAnalytics::IsAvailable())
42   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("MediaFramework.CreateNewMediaBundle"))
45 Возвращает NewMediaBundle
```

<a id="sym-455583"></a>

## UMediaBundleFactoryNew::GetMenuCategories

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleFactoryNew.cpp, строка 48 · function

```
uint32 UMediaBundleFactoryNew::GetMenuCategories() const
```

AST · строки 48–51

```
50 Возвращает EAssetTypeCategories::Media
```

<a id="sym-455584"></a>

## UMediaBundleFactoryNew::ShouldShowInNewMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleFactoryNew.cpp, строка 53 · function

```
bool UMediaBundleFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–56

```
55 Возвращает true
```

<a id="sym-455585"></a>

## UActorFactoryMediaBundle::UActorFactoryMediaBundle

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleFactoryNew.cpp, строка 61 · function

```
UActorFactoryMediaBundle::UActorFactoryMediaBundle(const FObjectInitializer & ObjectInitializer)
```

AST · строки 61–67

```
62 Инициализирует — : Super(ObjectInitializer)
64 Записывает в DisplayName значение LOCTEXT("FactoryMediaBundleDisplayName", "Media Bundle Actor")
65 Записывает в NewActorClass значение AMediaBundleActorBase::StaticClass()
66 Записывает в bUseSurfaceOrientation значение false
```

<a id="sym-455586"></a>

## UActorFactoryMediaBundle::CanCreateActorFrom

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleFactoryNew.cpp, строка 72 · function

```
bool UActorFactoryMediaBundle::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

AST · строки 72–81

```
74 Если (!AssetData.IsValid() || !AssetData.GetClass()->IsChildOf(UMediaBundle::StaticClass()))
76   Записывает в OutErrorMsg значение LOCTEXT("NoMediaBundle", "A valid Media Bundle must be specified.")
77   Возвращает false
80 Возвращает true
```

<a id="sym-455587"></a>

## UActorFactoryMediaBundle::PostSpawnActor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleFactoryNew.cpp, строка 83 · function

```
void UActorFactoryMediaBundle::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

AST · строки 83–99

```
85 Вызывает Super::PostSpawnActor(Asset, NewActor)
87 Объявляет — UMediaBundle* MediaBundle = CastChecked<UMediaBundle>(Asset);
88 Объявляет — AMediaBundleActorBase* MediaBundleActor = CastChecked<AMediaBundleActorBase>(NewActor);
90 Объявляет — FProperty* MediaBundleProperty = FindFieldChecked<FProperty>(AMediaBundleActorBase::StaticClass(), "MediaBundle");
91 Объявляет — FEditPropertyChain PropertyChain;
92 Вызывает PropertyChain.AddHead(MediaBundleProperty)
93 Вызывает static_cast<UObject*>(NewActor)->PreEditChange(PropertyChain)
95 Записывает в MediaBundleActor->MediaBundle значение MediaBundle
97 Объявляет — FPropertyChangedEvent PropertyEvent(MediaBundleProperty);
98 Вызывает NewActor->PostEditChangeProperty(PropertyEvent)
```

<a id="sym-455588"></a>

## UActorFactoryMediaBundle::GetAssetFromActorInstance

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleFactoryNew.cpp, строка 101 · function

```
UObject * UActorFactoryMediaBundle::GetAssetFromActorInstance(AActor * ActorInstance)
```

AST · строки 101–107

```
103 Вызывает check(ActorInstance->IsA(NewActorClass))
104 Объявляет — AMediaBundleActorBase* MBA = CastChecked<AMediaBundleActorBase>(ActorInstance);
106 Возвращает MBA->GetMediaBundle()
```

<a id="sym-455589"></a>

## UActorFactoryMediaBundle::GetDefaultActor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleFactoryNew.cpp, строка 109 · function

```
AActor * UActorFactoryMediaBundle::GetDefaultActor(const FAssetData & AssetData)
```

AST · строки 109–119

```
111 Если (UMediaBundle* Bundle = Cast<UMediaBundle>(AssetData.GetAsset()))
113   Если (UClass* ActorClass = Bundle->MediaBundleActorClass.Get())
115     Возвращает ActorClass->GetDefaultObject<AActor>()
118 Возвращает Super::GetDefaultActor(AssetData)
```

<a id="sym-455590"></a>

## UMediaBundleFactoryNew::FactoryCreateNew

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleFactoryNew.h, строка 22 · prototype

```
UObject * UMediaBundleFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0456.md#sym-455582)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-455591"></a>

## UMediaBundleFactoryNew::GetMenuCategories

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleFactoryNew.h, строка 23 · prototype

```
uint32 UMediaBundleFactoryNew::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455583)

<a id="sym-455592"></a>

## UMediaBundleFactoryNew::ShouldShowInNewMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleFactoryNew.h, строка 24 · prototype

```
bool UMediaBundleFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455584)

<a id="sym-455593"></a>

## UActorFactoryMediaBundle::CanCreateActorFrom

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleFactoryNew.h, строка 35 · prototype

```
bool UActorFactoryMediaBundle::CanCreateActorFrom(const FAssetData & AssetData,FText & OutErrorMsg)
```

[Разбор связанной реализации](symbols-0456.md#sym-455586)

Комментарий исходника

```
~ Begin UActorFactory Interface
```

<a id="sym-455594"></a>

## UActorFactoryMediaBundle::PostSpawnActor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleFactoryNew.h, строка 36 · prototype

```
void UActorFactoryMediaBundle::PostSpawnActor(UObject * Asset,AActor * NewActor)
```

[Разбор связанной реализации](symbols-0456.md#sym-455587)

<a id="sym-455595"></a>

## UActorFactoryMediaBundle::GetAssetFromActorInstance

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleFactoryNew.h, строка 37 · prototype

```
UObject * UActorFactoryMediaBundle::GetAssetFromActorInstance(AActor * ActorInstance)
```

[Разбор связанной реализации](symbols-0456.md#sym-455588)

<a id="sym-455596"></a>

## UActorFactoryMediaBundle::GetDefaultActor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaBundleFactoryNew.h, строка 38 · prototype

```
AActor * UActorFactoryMediaBundle::GetDefaultActor(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0456.md#sym-455589)

<a id="sym-455597"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesEditorModule.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY(LogMediaFrameworkUtilitiesEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-455598"></a>

## FMediaFrameworkUtilitiesEditorModule::StartupModule

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesEditorModule.cpp, строка 43 · function

```
void FMediaFrameworkUtilitiesEditorModule::StartupModule()
```

AST · строки 43–101

```
45 Если (GEditor)
47   Вызывает FMediaProfileCommands::Register()
48   Вызывает FMediaFrameworkUtilitiesEditorStyle::Register()
50   Записывает в ActorFactoryMediaBundle значение TStrongObjectPtr<UActorFactoryMediaBundle>(NewObject<UActorFactoryMediaBundle>())
52   Вызывает GEditor->ActorFactories.Add(ActorFactoryMediaBundle.Get())
53   Если (UPlacementSubsystem* PlacementSubsystem = GEditor->GetEditorSubsystem<UPlacementSubsystem>())
55     Вызывает PlacementSubsystem->RegisterAssetFactory(ActorFactoryMediaBundle.Get())
58   Вызывает FMediaFrameworkUtilitiesPlacement::RegisterPlacement()
61   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
62   Вызывает PropertyModule.RegisterCustomClassLayout(AMediaBundleActorBase::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FMediaBundleActorDetails::MakeInstance))
63   Вызывает PropertyModule.RegisterCustomClassLayout(UMediaProfile::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FMediaProfileCustomization::MakeInstance))
64   Вызывает PropertyModule.RegisterCustomClassLayout(UMediaProfileSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FMediaProfileSettingsCustomization::MakeInstance))
66   Вызывает RegisterSection(PropertyModule, UMediaProfile::StaticClass(), TEXT("TimecodeProvider"), LOCTEXT("TimecodeProviderSection", "Timecode Provider"), TArray<FName> { TEXT("Timecode Provider") })
72   Вызывает RegisterSection(PropertyModule, UMediaProfile::StaticClass(), TEXT("Genlock"), LOCTEXT("GenlockSection", "Genlock"), TArray<FName> { TEXT("Genlock") })
79   Объявляет — const IWorkspaceMenuStructure& MenuStructure = WorkspaceMenu::GetMenuStructure();
80   Объявляет — TSharedRef<FWorkspaceItem> MediaBrowserGroup = MenuStructure.GetLevelEditorMediaCategory();
82   Вызывает SMediaFrameworkCapture::RegisterNomadTabSpawner(MediaBrowserGroup)
83   Вызывает SMediaFrameworkVideoInput::RegisterNomadTabSpawner(MediaBrowserGroup)
85   Вызывает FMediaProfileMenuEntry::Register()
88   Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor");
89   Если (LevelEditorModule != nullptr)
91     Объявляет — FLevelEditorModule::FTitleBarItem Item;
92     Записывает в Item.Label значение LOCTEXT("MediaProfileLabel", "MediaProfile: ")
93     Записывает в Item.Value значение MakeAttributeLambda([]() { UObject* MediaProfile = UMediaProfileBlueprintLibrary::GetMediaProfile(); return MediaProfile ? FText::FromName(MediaProfile->GetFName()) : FText::GetEmpty(); })
94     Записывает в Item.Visibility значение MakeAttributeLambda([]() { return GetDefault<UMediaProfileEditorSettings>()->bDisplayInMainEditor ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed; })
95     Вызывает LevelEditorModule->AddTitleBarItem(NotificationBarIdentifier, Item)
99   Вызывает UE::MediaFrameworkUtilities::Menus::ExtendMediaProfileDropdownMenu()
```

<a id="sym-455599"></a>

## FMediaFrameworkUtilitiesEditorModule::StartupModule::__anon1afbcad00102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesEditorModule.cpp, строка 93 · function

```
FMediaFrameworkUtilitiesEditorModule::StartupModule::__anon1afbcad00102()
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — []
93 Объявляет — UObject* MediaProfile = UMediaProfileBlueprintLibrary::GetMediaProfile();
93 Возвращает MediaProfile ? FText::FromName(MediaProfile->GetFName()) : FText::GetEmpty()
```

<a id="sym-455600"></a>

## FMediaFrameworkUtilitiesEditorModule::StartupModule::__anon1afbcad00202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesEditorModule.cpp, строка 94 · function

```
FMediaFrameworkUtilitiesEditorModule::StartupModule::__anon1afbcad00202()
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — []
94 Возвращает GetDefault<UMediaProfileEditorSettings>()->bDisplayInMainEditor ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-455601"></a>

## FMediaFrameworkUtilitiesEditorModule::ShutdownModule

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesEditorModule.cpp, строка 103 · function

```
void FMediaFrameworkUtilitiesEditorModule::ShutdownModule()
```

AST · строки 103–134

```
105 Если (!IsEngineExitRequested() && GEditor && UObjectInitialized())
107   Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor");
108   Если (LevelEditorModule != nullptr)
110     Вызывает LevelEditorModule->RemoveTitleBarItem(NotificationBarIdentifier)
113   Вызывает FMediaProfileMenuEntry::Unregister()
114   Вызывает SMediaFrameworkVideoInput::UnregisterNomadTabSpawner()
115   Вызывает SMediaFrameworkCapture::UnregisterNomadTabSpawner()
117   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
118   Вызывает PropertyModule.UnregisterCustomClassLayout(UMediaProfileSettings::StaticClass()->GetFName())
119   Вызывает PropertyModule.UnregisterCustomClassLayout(UMediaProfile::StaticClass()->GetFName())
120   Вызывает PropertyModule.UnregisterCustomClassLayout(AMediaBundleActorBase::StaticClass()->GetFName())
122   Вызывает FMediaFrameworkUtilitiesPlacement::UnregisterPlacement()
124   Вызывает GEditor->ActorFactories.RemoveAll([](const UActorFactory* ActorFactory) { return ActorFactory->IsA<UActorFactoryMediaBundle>(); })
126   Если (UPlacementSubsystem* PlacementSubsystem = GEditor->GetEditorSubsystem<UPlacementSubsystem>())
128     Вызывает PlacementSubsystem->UnregisterAssetFactory(ActorFactoryMediaBundle.Get())
131   Вызывает FMediaFrameworkUtilitiesEditorStyle::Unregister()
132   Вызывает FMediaProfileCommands::Unregister()
```

<a id="sym-455602"></a>

## FMediaFrameworkUtilitiesEditorModule::ShutdownModule::__anon1afbcad00302

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesEditorModule.cpp, строка 124 · function

```
FMediaFrameworkUtilitiesEditorModule::ShutdownModule::__anon1afbcad00302(const UActorFactory* ActorFactory)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — []
124 Возвращает ActorFactory->IsA<UActorFactoryMediaBundle>()
```

<a id="sym-455603"></a>

## FMediaFrameworkUtilitiesEditorModule::RegisterSection

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesEditorModule.cpp, строка 137 · function

```
void FMediaFrameworkUtilitiesEditorModule::RegisterSection(FPropertyEditorModule & PropertyModule,UClass * InClass,FName InSectionName,FText InSectionLabel,const TArray<FName> & InCategoriesInSection)
```

AST · строки 137–144

```
139 Объявляет — const TSharedPtr<FPropertySection> Section = PropertyModule.FindOrCreateSection(InClass->GetFName(), InSectionName,InSectionLabel);
140 Перебор — for (const FName& Category : InCategoriesInSection)
142   Вызывает Section->AddCategory(Category)
```

<a id="sym-455604"></a>

## IMPLEMENT_MODULE

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesEditorModule.cpp, строка 152 · prototype

```
IMPLEMENT_MODULE(FMediaFrameworkUtilitiesEditorModule,MediaFrameworkUtilitiesEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-455605"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesEditorModule.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMediaFrameworkUtilitiesEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-455606"></a>

## FMediaPlacementListItem::FMediaPlacementListItem

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesPlacement.cpp, строка 25 · prototype

```
FMediaPlacementListItem::FMediaPlacementListItem()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-455607"></a>

## FMediaPlacementListItem::IsValid

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesPlacement.cpp, строка 27 · function

```
bool FMediaPlacementListItem::IsValid() const
```

Возвращает результат MediaBundle.IsUAsset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает MediaBundle.IsUAsset()
```

<a id="sym-455608"></a>

## SMediaPlacementListView::SupportsKeyboardFocus

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesPlacement.cpp, строка 40 · function

```
bool SMediaPlacementListView::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–43

```
42 Возвращает false
```

<a id="sym-455609"></a>

## SMediaPlacementListView::OnKeyDown

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesPlacement.cpp, строка 44 · function

```
FReply SMediaPlacementListView::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FReply::Unhandled()
```

<a id="sym-455610"></a>

## SMediaPlacementPalette::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesPlacement.cpp, строка 54 · function

```
SMediaPlacementPalette::SLATE_BEGIN_ARGS(SMediaPlacementPalette)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-455611"></a>

## SMediaPlacementPalette::SLATE_END_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesPlacement.cpp, строка 55 · prototype

```
SMediaPlacementPalette::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-455612"></a>

## SMediaPlacementPalette::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesPlacement.cpp, строка 58 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMediaPlacementPalette::Construct(const FArguments & InArgs)
```

AST · строки 58–76

```
60 Вызывает BuildList()
62 Объявляет — TSharedRef<SMediaPlacementListView> ListViewWidget = SNew(SMediaPlacementListView) .SelectionMode(ESelectionMode::Single) .ListItemsSource(&PlacementList) .OnGenerateRow(this, &SMediaPlacementPalette::MakeListViewWidget) .OnSelectionChanged(this, &SMediaPlacementPalette::OnSelectionChanged);
69 Операция — ChildSlot [ SNew(SScrollBorder, ListViewWidget) [ ListViewWidget ] ]
```

<a id="sym-455613"></a>

## SMediaPlacementPalette::MakeListViewWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesPlacement.cpp, строка 79 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<ITableRow> SMediaPlacementPalette::MakeListViewWidget(TSharedPtr<FMediaPlacementListItem> MediaPlacement,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 79–155

```
81 Если (!MediaPlacement.IsValid() || !MediaPlacement->IsValid())
83   Возвращает SNew(STableRow<TSharedPtr<FMediaPlacementListItem>>, OwnerTable)
86 Объявляет — TSharedRef< STableRow<TSharedPtr<FMediaPlacementListItem>> > TableRowWidget = SNew(STableRow<TSharedPtr<FMediaPlacementListItem>>, OwnerTable) .Style(FAppStyle::Get(), "PlacementBrowser.PlaceableItemRow") .OnDragDetected(this, &SMediaPlacementPalette::OnDraggingListViewWidget);
92 Объявляет — FAssetData ThumbnailAssetData = MediaPlacement->MediaBundle;
93 Если (MediaPlacement->MediaBundle.IsAssetLoaded())
95   Объявляет — UMediaBundle* MediaBundle = Cast<UMediaBundle>(MediaPlacement->MediaBundle.GetAsset());
96   Если (MediaBundle)
98     Записывает в ThumbnailAssetData значение FAssetData(MediaBundle->MediaSource)
101 Объявляет — TSharedPtr<FAssetThumbnail> Thumbnail = MakeShareable(new FAssetThumbnail(ThumbnailAssetData, 32, 32, UThumbnailManager::Get().GetSharedThumbnailPool()));
104 Объявляет — TSharedRef<SWidget> Content = SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("NoBorder")) .Padding(0) .Cursor(EMouseCursor::GrabHand) [ SNew(SHorizontalBox) // Icon + SHorizontalBox::Slot() .Padding(0) .AutoWidth() [ SNew(SBorder) .Padding(4.0f) .BorderImage(FAppStyle::GetBrush("ContentBrowser.ThumbnailShadow")) [ SNew(SBox) .WidthOverride(35.0f) .HeightOverride(35.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ContentBrowser.ThumbnailShadow")) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ Thumbnail->MakeThumbnailWidget() ] ] ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2, 0, 4, 0) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0, 0, 0, 1) .AutoHeight() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "PlacementBrowser.Asset.Name") .Text(MediaPlacement->DisplayName) ] ] ];
151 Вызывает TableRowWidget->SetContent(Content)
153 Возвращает TableRowWidget
```

<a id="sym-455614"></a>

## SMediaPlacementPalette::OnSelectionChanged

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesPlacement.cpp, строка 157 · function

```
void SMediaPlacementPalette::OnSelectionChanged(TSharedPtr<FMediaPlacementListItem> MediaPlacement,ESelectInfo::Type SelectionType)
```

Выполняет присваивание SelectedMediaPlacement из MediaPlacement. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–160

```
159 Записывает в SelectedMediaPlacement значение MediaPlacement
```

<a id="sym-455615"></a>

## SMediaPlacementPalette::OnDraggingListViewWidget

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesPlacement.cpp, строка 162 · function

```
FReply SMediaPlacementPalette::OnDraggingListViewWidget(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 162–176

```
164 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
166   Если (SelectedMediaPlacement.IsValid())
169     Объявляет — TArray<FAssetData> InAssetData;
170     Вызывает InAssetData.Add(SelectedMediaPlacement->MediaBundle)
171     Возвращает FReply::Handled().BeginDragDrop(FAssetDragDropOp::New(InAssetData))
175 Возвращает FReply::Unhandled()
```

<a id="sym-455616"></a>

## SMediaPlacementPalette::BuildList

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesPlacement.cpp, строка 178 · function

```
void SMediaPlacementPalette::BuildList()
```

AST · строки 178–193

```
180 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
182 Объявляет — TArray<FAssetData> AssetDatas;
183 Вызывает AssetRegistryModule.Get().GetAssetsByClass(FTopLevelAssetPath(TEXT("/Script/MediaFrameworkUtilities"), TEXT("MediaBundle")), AssetDatas, true)
184 Вызывает PlacementList.Reset(AssetDatas.Num())
186 Перебор — for (const FAssetData& AssetData : AssetDatas)
188   Объявляет — TSharedPtr<FMediaPlacementListItem> NewItem = MakeShared<FMediaPlacementListItem>();
189   Записывает в NewItem->DisplayName значение FText::FromName(AssetData.AssetName)
190   Записывает в NewItem->MediaBundle значение AssetData
191   Вызывает PlacementList.Add(NewItem)
```

<a id="sym-455617"></a>

## FMediaFrameworkUtilitiesPlacement::RegisterPlacement

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesPlacement.cpp, строка 199 · function

```
void FMediaFrameworkUtilitiesPlacement::RegisterPlacement()
```

AST · строки 199–206

```
201 Объявляет — IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
202 Объявляет — FName CategoryName = "Media";
203 Объявляет — FPlacementCategoryInfo CategoryInfo(LOCTEXT("PlacementMode_Media", "Media"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), TEXT("SequenceRecorder.TabIcon")), CategoryName, TEXT("PMMedia"), 35);
204 Записывает в CategoryInfo.CustomGenerator значение []() -> TSharedRef<SWidget> { return SNew(SMediaPlacementPalette); }
205 Вызывает PlacementModeModule.RegisterPlacementCategory(CategoryInfo)
```

<a id="sym-455618"></a>

## FMediaFrameworkUtilitiesPlacement::RegisterPlacement::__anon489033dc0102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesPlacement.cpp, строка 204 · function

```
TSharedRef<SWidget> FMediaFrameworkUtilitiesPlacement::RegisterPlacement::__anon489033dc0102()
```

Лямбда AST · строки 204–204

```
204 Захват лямбды — []
204 Возвращает SNew(SMediaPlacementPalette)
```

<a id="sym-455619"></a>

## FMediaFrameworkUtilitiesPlacement::UnregisterPlacement

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesPlacement.cpp, строка 208 · function

```
void FMediaFrameworkUtilitiesPlacement::UnregisterPlacement()
```

AST · строки 208–212

```
210 Объявляет — IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
211 Вызывает PlacementModeModule.UnregisterPlacementCategory(TEXT("PMMedia"))
```

<a id="sym-455620"></a>

## FMediaFrameworkUtilitiesPlacement::RegisterPlacement

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesPlacement.h, строка 9 · prototype

```
void FMediaFrameworkUtilitiesPlacement::RegisterPlacement()
```

[Разбор связанной реализации](symbols-0456.md#sym-455617)

<a id="sym-455621"></a>

## FMediaFrameworkUtilitiesPlacement::UnregisterPlacement

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkUtilitiesPlacement.h, строка 10 · prototype

```
void FMediaFrameworkUtilitiesPlacement::UnregisterPlacement()
```

[Разбор связанной реализации](symbols-0456.md#sym-455619)

<a id="sym-455622"></a>

## FMediaFrameworkCaptureCurrentViewportOutputInfo::FMediaFrameworkCaptureCurrentViewportOutputInfo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 9 · function

```
FMediaFrameworkCaptureCurrentViewportOutputInfo::FMediaFrameworkCaptureCurrentViewportOutputInfo()
```

AST · строки 9–13

```
10 Инициализирует — : MediaOutput(nullptr) , ViewMode(VMI_Unknown)
12 Пустое тело функции.
```

<a id="sym-455623"></a>

## FMediaFrameworkCaptureCameraViewportCameraOutputInfo::FMediaFrameworkCaptureCameraViewportCameraOutputInfo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 16 · function

```
FMediaFrameworkCaptureCameraViewportCameraOutputInfo::FMediaFrameworkCaptureCameraViewportCameraOutputInfo()
```

AST · строки 16–20

```
17 Инициализирует — : MediaOutput(nullptr) , ViewMode(VMI_Unknown)
19 Пустое тело функции.
```

<a id="sym-455624"></a>

## FMediaFrameworkCaptureCameraViewportCameraOutputInfo::Serialize

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 22 · function

```
bool FMediaFrameworkCaptureCameraViewportCameraOutputInfo::Serialize(FArchive & Ar)
```

AST · строки 22–26

```
24 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
25 Возвращает false
```

<a id="sym-455625"></a>

## FMediaFrameworkCaptureCameraViewportCameraOutputInfo::PostSerialize

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 30 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FMediaFrameworkCaptureCameraViewportCameraOutputInfo::PostSerialize(const FArchive & Ar)
```

AST · строки 30–43

```
32 Объявляет — const int32 CustomVersion = Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID);
33 Если (Ar.IsLoading() && CustomVersion < FUE5ReleaseStreamObjectVersion::MediaProfilePluginCaptureCameraSoftPtr)
36   Перебор — for (const TLazyObjectPtr<AActor>& LazyActor : LockedActors_DEPRECATED)
38     Вызывает Cameras.Add(LazyActor.Get())
41   Вызывает LockedActors_DEPRECATED.Empty()
```

<a id="sym-455626"></a>

## FMediaFrameworkCaptureRenderTargetCameraOutputInfo::FMediaFrameworkCaptureRenderTargetCameraOutputInfo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 47 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FMediaFrameworkCaptureRenderTargetCameraOutputInfo::FMediaFrameworkCaptureRenderTargetCameraOutputInfo()
```

AST · строки 47–51

```
48 Инициализирует — : RenderTarget(nullptr) , MediaOutput(nullptr)
50 Пустое тело функции.
```

<a id="sym-455627"></a>

## FMediaFrameworkCaptureMediaTextureOutputInfo::FMediaFrameworkCaptureMediaTextureOutputInfo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 53 · function

```
FMediaFrameworkCaptureMediaTextureOutputInfo::FMediaFrameworkCaptureMediaTextureOutputInfo()
```

AST · строки 53–59

```
54 Инициализирует — : MediaTexture(nullptr) , MediaOutput(nullptr)
57 Записывает в CaptureOptions.bApplyLinearToSRGBConversion значение true
58 Записывает в CaptureOptions.ResizeMethod значение EMediaCaptureResizeMethod::ResizeInRenderPass
```

<a id="sym-455628"></a>

## UMediaFrameworkWorldSettingsAssetUserData::UMediaFrameworkWorldSettingsAssetUserData

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 61 · function

```
UMediaFrameworkWorldSettingsAssetUserData::UMediaFrameworkWorldSettingsAssetUserData()
```

Выполняет присваивание CurrentViewportMediaOutput.CaptureOptions.ResizeMethod из EMediaCaptureResizeMethod::ResizeSource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–64

```
63 Записывает в CurrentViewportMediaOutput.CaptureOptions.ResizeMethod значение EMediaCaptureResizeMethod::ResizeSource
```

<a id="sym-455629"></a>

## UMediaFrameworkWorldSettingsAssetUserData::Serialize

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 68 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UMediaFrameworkWorldSettingsAssetUserData::Serialize(FArchive & Ar)
```

AST · строки 68–90

```
70 Вызывает Super::Serialize(Ar)
72 Вызывает Ar.UsingCustomVersion(FEnterpriseObjectVersion::GUID)
73 Если (Ar.IsLoading() && FEnterpriseObjectVersion::MediaFrameworkUserDataLazyObject > Ar.CustomVer(FEnterpriseObjectVersion::GUID))
75   Перебор — for (FMediaFrameworkCaptureCameraViewportCameraOutputInfo& OutputInfo : ViewportCaptures)
77     Если (OutputInfo.LockedCameraActors_DEPRECATED.Num() > 0)
79       Перебор — for (AActor* Actor : OutputInfo.LockedCameraActors_DEPRECATED)
81         Если (Actor)
83           Вызывает OutputInfo.Cameras.Add(Actor)
86       Вызывает OutputInfo.LockedCameraActors_DEPRECATED.Empty()
```

<a id="sym-455630"></a>

## UE::MediaFrameworkWorldSettings::Helpers::HasAnyOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 92 · function

```
bool UE::MediaFrameworkWorldSettings::Helpers::HasAnyOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

Границы Ctags · строки 92–99

```
94 Возвращает FindFirstOutputInfoForMediaOutput<FMediaFrameworkCaptureCurrentViewportOutputInfo>(InSettings, InMediaOutput) || FindFirstOutputInfoForMediaOutput<FMediaFrameworkCaptureCameraViewportCameraOutputInfo>(InSettings, InMediaOutput) || FindFirstOutputInfoForMediaOutput<FMediaFrameworkCaptureRenderTargetCameraOutputInfo>(InSettings, InMediaOutput) || FindFirstOutputInfoForMediaOutput<FMediaFrameworkCaptureMediaTextureOutputInfo>(InSettings, InMediaOutput)
```

<a id="sym-455631"></a>

## UE::MediaFrameworkWorldSettings::Helpers::FindFirstOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 104 · function

```
FMediaFrameworkCaptureCurrentViewportOutputInfo * UE::MediaFrameworkWorldSettings::Helpers::FindFirstOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

AST · строки 104–117

```
108 Если (InSettings != nullptr)
110   Если (InSettings->CurrentViewportMediaOutput.MediaOutput == InMediaOutput)
112     Возвращает &InSettings->CurrentViewportMediaOutput
116 Возвращает nullptr
```

<a id="sym-455632"></a>

## UE::MediaFrameworkWorldSettings::Helpers::FindFirstOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 120 · function

```
FMediaFrameworkCaptureCameraViewportCameraOutputInfo * UE::MediaFrameworkWorldSettings::Helpers::FindFirstOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

AST · строки 120–136

```
124 Если (InSettings != nullptr)
126   Перебор — for (FMediaFrameworkCaptureCameraViewportCameraOutputInfo& OutputInfo : InSettings->ViewportCaptures)
128     Если (OutputInfo.MediaOutput == InMediaOutput)
130       Возвращает &OutputInfo
135 Возвращает nullptr
```

<a id="sym-455633"></a>

## UE::MediaFrameworkWorldSettings::Helpers::FindFirstOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 139 · function

```
FMediaFrameworkCaptureRenderTargetCameraOutputInfo * UE::MediaFrameworkWorldSettings::Helpers::FindFirstOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

AST · строки 139–155

```
143 Если (InSettings != nullptr)
145   Перебор — for (FMediaFrameworkCaptureRenderTargetCameraOutputInfo& OutputInfo : InSettings->RenderTargetCaptures)
147     Если (OutputInfo.MediaOutput == InMediaOutput)
149       Возвращает &OutputInfo
154 Возвращает nullptr
```

<a id="sym-455634"></a>

## UE::MediaFrameworkWorldSettings::Helpers::FindFirstOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 158 · function

```
FMediaFrameworkCaptureMediaTextureOutputInfo * UE::MediaFrameworkWorldSettings::Helpers::FindFirstOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

AST · строки 158–174

```
162 Если (InSettings != nullptr)
164   Перебор — for (FMediaFrameworkCaptureMediaTextureOutputInfo& OutputInfo : InSettings->MediaTextureCaptures)
166     Если (OutputInfo.MediaOutput == InMediaOutput)
168       Возвращает &OutputInfo
173 Возвращает nullptr
```

<a id="sym-455635"></a>

## UE::MediaFrameworkWorldSettings::Helpers::FindAllOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 177 · function

```
TArray<FMediaFrameworkCaptureCurrentViewportOutputInfo> UE::MediaFrameworkWorldSettings::Helpers::FindAllOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

AST · строки 177–191

```
181 Объявляет — TArray<FMediaFrameworkCaptureCurrentViewportOutputInfo> OutputInfos;
182 Если (InSettings != nullptr)
184   Если (InSettings->CurrentViewportMediaOutput.MediaOutput == InMediaOutput)
186     Вызывает OutputInfos.Add(InSettings->CurrentViewportMediaOutput)
190 Возвращает OutputInfos
```

<a id="sym-455636"></a>

## UE::MediaFrameworkWorldSettings::Helpers::FindAllOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 194 · function

```
TArray<FMediaFrameworkCaptureCameraViewportCameraOutputInfo> UE::MediaFrameworkWorldSettings::Helpers::FindAllOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

AST · строки 194–211

```
198 Объявляет — TArray<FMediaFrameworkCaptureCameraViewportCameraOutputInfo> OutputInfos;
199 Если (InSettings != nullptr)
201   Перебор — for (const FMediaFrameworkCaptureCameraViewportCameraOutputInfo& OutputInfo : InSettings->ViewportCaptures)
203     Если (OutputInfo.MediaOutput == InMediaOutput)
205       Вызывает OutputInfos.Add(OutputInfo)
210 Возвращает OutputInfos
```

<a id="sym-455637"></a>

## UE::MediaFrameworkWorldSettings::Helpers::FindAllOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 214 · function

```
TArray<FMediaFrameworkCaptureRenderTargetCameraOutputInfo> UE::MediaFrameworkWorldSettings::Helpers::FindAllOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

AST · строки 214–231

```
218 Объявляет — TArray<FMediaFrameworkCaptureRenderTargetCameraOutputInfo> OutputInfos;
219 Если (InSettings != nullptr)
221   Перебор — for (const FMediaFrameworkCaptureRenderTargetCameraOutputInfo& OutputInfo : InSettings->RenderTargetCaptures)
223     Если (OutputInfo.MediaOutput == InMediaOutput)
225       Вызывает OutputInfos.Add(OutputInfo)
230 Возвращает OutputInfos
```

<a id="sym-455638"></a>

## UE::MediaFrameworkWorldSettings::Helpers::FindAllOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 234 · function

```
TArray<FMediaFrameworkCaptureMediaTextureOutputInfo> UE::MediaFrameworkWorldSettings::Helpers::FindAllOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

AST · строки 234–251

```
238 Объявляет — TArray<FMediaFrameworkCaptureMediaTextureOutputInfo> OutputInfos;
239 Если (InSettings != nullptr)
241   Перебор — for (const FMediaFrameworkCaptureMediaTextureOutputInfo& OutputInfo : InSettings->MediaTextureCaptures)
243     Если (OutputInfo.MediaOutput == InMediaOutput)
245       Вызывает OutputInfos.Add(OutputInfo)
250 Возвращает OutputInfos
```

<a id="sym-455639"></a>

## UE::MediaFrameworkWorldSettings::Helpers::ForEachOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 254 · function

```
void UE::MediaFrameworkWorldSettings::Helpers::ForEachOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput,TFunction<void (FMediaFrameworkCaptureCurrentViewportOutputInfo &)> ForEachFunc)
```

AST · строки 254–266

```
258 Объявляет — TArray<FMediaFrameworkCaptureCurrentViewportOutputInfo> OutputInfos;
259 Если (InSettings != nullptr)
261   Если (InSettings->CurrentViewportMediaOutput.MediaOutput == InMediaOutput)
263     Вызывает ForEachFunc(InSettings->CurrentViewportMediaOutput)
```

<a id="sym-455640"></a>

## UE::MediaFrameworkWorldSettings::Helpers::ForEachOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 269 · function

```
void UE::MediaFrameworkWorldSettings::Helpers::ForEachOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput,TFunction<void (FMediaFrameworkCaptureCameraViewportCameraOutputInfo &)> ForEachFunc)
```

AST · строки 269–284

```
273 Объявляет — TArray<FMediaFrameworkCaptureCameraViewportCameraOutputInfo> OutputInfos;
274 Если (InSettings != nullptr)
276   Перебор — for (FMediaFrameworkCaptureCameraViewportCameraOutputInfo& OutputInfo : InSettings->ViewportCaptures)
278     Если (OutputInfo.MediaOutput == InMediaOutput)
280       Вызывает ForEachFunc(OutputInfo)
```

<a id="sym-455641"></a>

## UE::MediaFrameworkWorldSettings::Helpers::ForEachOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 287 · function

```
void UE::MediaFrameworkWorldSettings::Helpers::ForEachOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput,TFunction<void (FMediaFrameworkCaptureRenderTargetCameraOutputInfo &)> ForEachFunc)
```

AST · строки 287–302

```
291 Объявляет — TArray<FMediaFrameworkCaptureRenderTargetCameraOutputInfo> OutputInfos;
292 Если (InSettings != nullptr)
294   Перебор — for (FMediaFrameworkCaptureRenderTargetCameraOutputInfo& OutputInfo : InSettings->RenderTargetCaptures)
296     Если (OutputInfo.MediaOutput == InMediaOutput)
298       Вызывает ForEachFunc(OutputInfo)
```

<a id="sym-455642"></a>

## UE::MediaFrameworkWorldSettings::Helpers::ForEachOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 305 · function

```
void UE::MediaFrameworkWorldSettings::Helpers::ForEachOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput,TFunction<void (FMediaFrameworkCaptureMediaTextureOutputInfo &)> ForEachFunc)
```

AST · строки 305–320

```
309 Объявляет — TArray<FMediaFrameworkCaptureMediaTextureOutputInfo> OutputInfos;
310 Если (InSettings != nullptr)
312   Перебор — for (FMediaFrameworkCaptureMediaTextureOutputInfo& OutputInfo : InSettings->MediaTextureCaptures)
314     Если (OutputInfo.MediaOutput == InMediaOutput)
316       Вызывает ForEachFunc(OutputInfo)
```

<a id="sym-455643"></a>

## UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 323 · function

```
int32 UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

AST · строки 323–333

```
326 Если (InSettings->CurrentViewportMediaOutput.MediaOutput == InMediaOutput)
328   Записывает в InSettings->CurrentViewportMediaOutput.MediaOutput значение nullptr
329   Возвращает 1
332 Возвращает 0
```

<a id="sym-455644"></a>

## UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 336 · function

```
int32 UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

AST · строки 336–343

```
339 Возвращает InSettings->ViewportCaptures.RemoveAll([InMediaOutput](const FMediaFrameworkCaptureCameraViewportCameraOutputInfo& OutputInfo) { return OutputInfo.MediaOutput == InMediaOutput; })
```

<a id="sym-455645"></a>

## UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput::__anonbf13c5390102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 340 · function

```
UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput::__anonbf13c5390102(const FMediaFrameworkCaptureCameraViewportCameraOutputInfo& OutputInfo)
```

Лямбда AST · строки 340–342

```
339 Захват лямбды — [InMediaOutput]
341 Возвращает OutputInfo.MediaOutput == InMediaOutput
```

<a id="sym-455646"></a>

## UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 346 · function

```
int32 UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

AST · строки 346–353

```
349 Возвращает InSettings->RenderTargetCaptures.RemoveAll([InMediaOutput](const FMediaFrameworkCaptureRenderTargetCameraOutputInfo& OutputInfo) { return OutputInfo.MediaOutput == InMediaOutput; })
```

<a id="sym-455647"></a>

## UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput::__anonbf13c5390202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 350 · function

```
UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput::__anonbf13c5390202(const FMediaFrameworkCaptureRenderTargetCameraOutputInfo& OutputInfo)
```

Лямбда AST · строки 350–352

```
349 Захват лямбды — [InMediaOutput]
351 Возвращает OutputInfo.MediaOutput == InMediaOutput
```

<a id="sym-455648"></a>

## UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 356 · function

```
int32 UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

AST · строки 356–363

```
359 Возвращает InSettings->MediaTextureCaptures.RemoveAll([InMediaOutput](const FMediaFrameworkCaptureMediaTextureOutputInfo& OutputInfo) { return OutputInfo.MediaOutput == InMediaOutput; })
```

<a id="sym-455649"></a>

## UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput::__anonbf13c5390302

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.cpp, строка 360 · function

```
UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput::__anonbf13c5390302(const FMediaFrameworkCaptureMediaTextureOutputInfo& OutputInfo)
```

Лямбда AST · строки 360–362

```
359 Захват лямбды — [InMediaOutput]
361 Возвращает OutputInfo.MediaOutput == InMediaOutput
```

<a id="sym-455650"></a>

## FMediaFrameworkCaptureCurrentViewportOutputInfo::FMediaFrameworkCaptureCurrentViewportOutputInfo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 24 · prototype

```
FMediaFrameworkCaptureCurrentViewportOutputInfo::FMediaFrameworkCaptureCurrentViewportOutputInfo()
```

[Разбор связанной реализации](symbols-0456.md#sym-455622)

<a id="sym-455651"></a>

## FMediaFrameworkCaptureCameraViewportCameraOutputInfo::FMediaFrameworkCaptureCameraViewportCameraOutputInfo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 44 · prototype

```
FMediaFrameworkCaptureCameraViewportCameraOutputInfo::FMediaFrameworkCaptureCameraViewportCameraOutputInfo()
```

[Разбор связанной реализации](symbols-0456.md#sym-455623)

<a id="sym-455652"></a>

## FMediaFrameworkCaptureCameraViewportCameraOutputInfo::~FMediaFrameworkCaptureCameraViewportCameraOutputInfo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 49 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FMediaFrameworkCaptureCameraViewportCameraOutputInfo::~FMediaFrameworkCaptureCameraViewportCameraOutputInfo()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-455653"></a>

## FMediaFrameworkCaptureCameraViewportCameraOutputInfo::FMediaFrameworkCaptureCameraViewportCameraOutputInfo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 50 · prototype

```
FMediaFrameworkCaptureCameraViewportCameraOutputInfo::FMediaFrameworkCaptureCameraViewportCameraOutputInfo(const FMediaFrameworkCaptureCameraViewportCameraOutputInfo &)
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-455654"></a>

## FMediaFrameworkCaptureCameraViewportCameraOutputInfo::FMediaFrameworkCaptureCameraViewportCameraOutputInfo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 51 · prototype

```
FMediaFrameworkCaptureCameraViewportCameraOutputInfo::FMediaFrameworkCaptureCameraViewportCameraOutputInfo(FMediaFrameworkCaptureCameraViewportCameraOutputInfo &&)
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-455655"></a>

## FMediaFrameworkCaptureCameraViewportCameraOutputInfo::operator =

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 52 · prototype

```
FMediaFrameworkCaptureCameraViewportCameraOutputInfo & FMediaFrameworkCaptureCameraViewportCameraOutputInfo::operator =(const FMediaFrameworkCaptureCameraViewportCameraOutputInfo &)
```

Явное объявление · строки 52–52

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-455656"></a>

## FMediaFrameworkCaptureCameraViewportCameraOutputInfo::operator =

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 53 · prototype

```
FMediaFrameworkCaptureCameraViewportCameraOutputInfo & FMediaFrameworkCaptureCameraViewportCameraOutputInfo::operator =(FMediaFrameworkCaptureCameraViewportCameraOutputInfo &&)
```

Явное объявление · строки 53–53

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-455657"></a>

## FMediaFrameworkCaptureCameraViewportCameraOutputInfo::Serialize

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 72 · prototype

```
bool FMediaFrameworkCaptureCameraViewportCameraOutputInfo::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0456.md#sym-455624)

<a id="sym-455658"></a>

## FMediaFrameworkCaptureCameraViewportCameraOutputInfo::PostSerialize

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 75 · prototype

```
void FMediaFrameworkCaptureCameraViewportCameraOutputInfo::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0456.md#sym-455625)

<a id="sym-455659"></a>

## FMediaFrameworkCaptureRenderTargetCameraOutputInfo::FMediaFrameworkCaptureRenderTargetCameraOutputInfo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 105 · prototype

```
FMediaFrameworkCaptureRenderTargetCameraOutputInfo::FMediaFrameworkCaptureRenderTargetCameraOutputInfo()
```

[Разбор связанной реализации](symbols-0456.md#sym-455626)

<a id="sym-455660"></a>

## FMediaFrameworkCaptureMediaTextureOutputInfo::FMediaFrameworkCaptureMediaTextureOutputInfo

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 122 · prototype

```
FMediaFrameworkCaptureMediaTextureOutputInfo::FMediaFrameworkCaptureMediaTextureOutputInfo()
```

[Разбор связанной реализации](symbols-0456.md#sym-455627)

<a id="sym-455661"></a>

## UMediaFrameworkWorldSettingsAssetUserData::UMediaFrameworkWorldSettingsAssetUserData

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 146 · prototype

```
UMediaFrameworkWorldSettingsAssetUserData::UMediaFrameworkWorldSettingsAssetUserData()
```

[Разбор связанной реализации](symbols-0456.md#sym-455628)

<a id="sym-455662"></a>

## UMediaFrameworkWorldSettingsAssetUserData::Serialize

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 166 · prototype

```
void UMediaFrameworkWorldSettingsAssetUserData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0456.md#sym-455629)

<a id="sym-455663"></a>

## UE::MediaFrameworkWorldSettings::Helpers::HasAnyOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 177 · prototype

```
bool UE::MediaFrameworkWorldSettings::Helpers::HasAnyOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0456.md#sym-455630)

Комментарий исходника

```
Gets whether there is output info of any type for the specified media output in the capture settings
@param InSettings The capture settings to search in
@param InMediaOutput The media output to look for references for
@return true if there is valid output info for the media output; otherwise, false
```

<a id="sym-455664"></a>

## UE::MediaFrameworkWorldSettings::Helpers::FindFirstOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 187 · function

```
TOutputInfo * UE::MediaFrameworkWorldSettings::Helpers::FindFirstOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 187–187

```
187 Возвращает nullptr
```

<a id="sym-455665"></a>

## UE::MediaFrameworkWorldSettings::Helpers::FindFirstOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 191 · prototype

```
FMediaFrameworkCaptureCurrentViewportOutputInfo * UE::MediaFrameworkWorldSettings::Helpers::FindFirstOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0456.md#sym-455631)

<a id="sym-455666"></a>

## UE::MediaFrameworkWorldSettings::Helpers::FindFirstOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 192 · prototype

```
FMediaFrameworkCaptureCameraViewportCameraOutputInfo * UE::MediaFrameworkWorldSettings::Helpers::FindFirstOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0456.md#sym-455632)

<a id="sym-455667"></a>

## UE::MediaFrameworkWorldSettings::Helpers::FindFirstOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 193 · prototype

```
FMediaFrameworkCaptureRenderTargetCameraOutputInfo * UE::MediaFrameworkWorldSettings::Helpers::FindFirstOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0456.md#sym-455633)

<a id="sym-455668"></a>

## UE::MediaFrameworkWorldSettings::Helpers::FindFirstOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 194 · prototype

```
FMediaFrameworkCaptureMediaTextureOutputInfo * UE::MediaFrameworkWorldSettings::Helpers::FindFirstOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0456.md#sym-455634)

<a id="sym-455669"></a>

## UE::MediaFrameworkWorldSettings::Helpers::FindAllOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 204 · function

```
TArray<TOutputInfo> UE::MediaFrameworkWorldSettings::Helpers::FindAllOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

AST · строки 204–204

```
204 Возвращает TArray<TOutputInfo>()
```

<a id="sym-455670"></a>

## UE::MediaFrameworkWorldSettings::Helpers::FindAllOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 208 · prototype

```
TArray<FMediaFrameworkCaptureCurrentViewportOutputInfo> UE::MediaFrameworkWorldSettings::Helpers::FindAllOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0456.md#sym-455635)

<a id="sym-455671"></a>

## UE::MediaFrameworkWorldSettings::Helpers::FindAllOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 209 · prototype

```
TArray<FMediaFrameworkCaptureCameraViewportCameraOutputInfo> UE::MediaFrameworkWorldSettings::Helpers::FindAllOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0456.md#sym-455636)

<a id="sym-455672"></a>

## UE::MediaFrameworkWorldSettings::Helpers::FindAllOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 210 · prototype

```
TArray<FMediaFrameworkCaptureRenderTargetCameraOutputInfo> UE::MediaFrameworkWorldSettings::Helpers::FindAllOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0456.md#sym-455637)

<a id="sym-455673"></a>

## UE::MediaFrameworkWorldSettings::Helpers::FindAllOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 211 · prototype

```
TArray<FMediaFrameworkCaptureMediaTextureOutputInfo> UE::MediaFrameworkWorldSettings::Helpers::FindAllOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0456.md#sym-455638)

<a id="sym-455674"></a>

## UE::MediaFrameworkWorldSettings::Helpers::ForEachOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 221 · function

```
void UE::MediaFrameworkWorldSettings::Helpers::ForEachOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput,TFunction<void (TOutputInfo &)> ForEachFunc)
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-455675"></a>

## UE::MediaFrameworkWorldSettings::Helpers::ForEachOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 225 · prototype

```
void UE::MediaFrameworkWorldSettings::Helpers::ForEachOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput,TFunction<void (FMediaFrameworkCaptureCurrentViewportOutputInfo &)> ForEachFunc)
```

[Разбор связанной реализации](symbols-0456.md#sym-455639)

<a id="sym-455676"></a>

## UE::MediaFrameworkWorldSettings::Helpers::ForEachOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 227 · prototype

```
void UE::MediaFrameworkWorldSettings::Helpers::ForEachOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput,TFunction<void (FMediaFrameworkCaptureCameraViewportCameraOutputInfo &)> ForEachFunc)
```

[Разбор связанной реализации](symbols-0456.md#sym-455640)

<a id="sym-455677"></a>

## UE::MediaFrameworkWorldSettings::Helpers::ForEachOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 229 · prototype

```
void UE::MediaFrameworkWorldSettings::Helpers::ForEachOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput,TFunction<void (FMediaFrameworkCaptureRenderTargetCameraOutputInfo &)> ForEachFunc)
```

[Разбор связанной реализации](symbols-0456.md#sym-455641)

<a id="sym-455678"></a>

## UE::MediaFrameworkWorldSettings::Helpers::ForEachOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 231 · prototype

```
void UE::MediaFrameworkWorldSettings::Helpers::ForEachOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput,TFunction<void (FMediaFrameworkCaptureMediaTextureOutputInfo &)> ForEachFunc)
```

[Разбор связанной реализации](symbols-0456.md#sym-455642)

<a id="sym-455679"></a>

## UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 236 · function

```
int32 UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

AST · строки 236–236

```
236 Возвращает 0
```

<a id="sym-455680"></a>

## UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 240 · prototype

```
int32 UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0456.md#sym-455643) · [вариант 2](symbols-0456.md#sym-455644) · [вариант 3](symbols-0456.md#sym-455646) · [вариант 4](symbols-0456.md#sym-455648) · [вариант 5](symbols-0456.md#sym-455679)

<a id="sym-455681"></a>

## UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 242 · prototype

```
int32 UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0456.md#sym-455643) · [вариант 2](symbols-0456.md#sym-455644) · [вариант 3](symbols-0456.md#sym-455646) · [вариант 4](symbols-0456.md#sym-455648) · [вариант 5](symbols-0456.md#sym-455679)

<a id="sym-455682"></a>

## UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 244 · prototype

```
int32 UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0456.md#sym-455643) · [вариант 2](symbols-0456.md#sym-455644) · [вариант 3](symbols-0456.md#sym-455646) · [вариант 4](symbols-0456.md#sym-455648) · [вариант 5](symbols-0456.md#sym-455679)

<a id="sym-455683"></a>

## UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaFrameworkWorldSettingsAssetUserData.h, строка 246 · prototype

```
int32 UE::MediaFrameworkWorldSettings::Helpers::RemoveAllOutputInfoForMediaOutput(UMediaFrameworkWorldSettingsAssetUserData * InSettings,UMediaOutput * InMediaOutput)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0456.md#sym-455643) · [вариант 2](symbols-0456.md#sym-455644) · [вариант 3](symbols-0456.md#sym-455646) · [вариант 4](symbols-0456.md#sym-455648) · [вариант 5](symbols-0456.md#sym-455679)

<a id="sym-455684"></a>

## UE::MediaFrameworkUtilities::Private::IsMediaCapturing

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaProfileCaptureMenuExtension.cpp, строка 18 · function

```
bool UE::MediaFrameworkUtilities::Private::IsMediaCapturing(int32 InMediaOutputIndex)
```

AST · строки 18–27

```
20 Объявляет — UMediaProfile* CurrentMediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile();
21 Если (!CurrentMediaProfile)
23   Возвращает false
26 Возвращает CurrentMediaProfile->GetPlaybackManager()->IsOutputCapturingFromIndex(InMediaOutputIndex)
```

<a id="sym-455685"></a>

## UE::MediaFrameworkUtilities::Private::ToggleMediaCapture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaProfileCaptureMenuExtension.cpp, строка 29 · function

```
void UE::MediaFrameworkUtilities::Private::ToggleMediaCapture(int32 InMediaOutputIndex)
```

AST · строки 29–94

```
31 Объявляет — UMediaProfileEditorCaptureSettings* CaptureSettings = GetMutableDefault<UMediaProfileEditorCaptureSettings>();
32 Объявляет — UMediaProfile* CurrentMediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile();
33 Если (!CaptureSettings || !CurrentMediaProfile)
35   Завершает вызов без значения
38 Объявляет — UMediaOutput* MediaOutput = CurrentMediaProfile->GetMediaOutput(InMediaOutputIndex);
39 Если (!MediaOutput)
41   Завершает вызов без значения
44 Объявляет — UMediaProfilePlaybackManager* PlaybackManager = CurrentMediaProfile->GetPlaybackManager();
45 Если (!PlaybackManager)
47   Завершает вызов без значения
50 Объявляет — using namespace UE::MediaFrameworkWorldSettings::Helpers;
52 Если (!PlaybackManager->IsOutputCapturing(MediaOutput))
54   Если (FMediaFrameworkCaptureCurrentViewportOutputInfo* CurrentViewportOutputInfo = FindFirstOutputInfoForMediaOutput<FMediaFrameworkCaptureCurrentViewportOutputInfo>(CaptureSettings, MediaOutput))
57     Вызывает PlaybackManager->OpenActiveViewportOutput(MediaOutput, CurrentViewportOutputInfo->CaptureOptions, CaptureSettings->bAutoRestartCaptureOnChange)
60   Если (FMediaFrameworkCaptureCameraViewportCameraOutputInfo* ViewportCapture = FindFirstOutputInfoForMediaOutput<FMediaFrameworkCaptureCameraViewportCameraOutputInfo>(CaptureSettings, MediaOutput))
64     Объявляет — TSharedPtr<FViewportClient> ViewportClient = PlaybackManager->GetOrCreateManagedViewport(MediaOutput, ViewportCapture->ViewMode);
65     Если (ViewportClient.IsValid())
67       Вызывает PlaybackManager->OpenManagedViewportOutput(MediaOutput, ViewportCapture->CaptureOptions, CaptureSettings->bAutoRestartCaptureOnChange)
71   Если (FMediaFrameworkCaptureRenderTargetCameraOutputInfo* RenderTargetCapture = FindFirstOutputInfoForMediaOutput<FMediaFrameworkCaptureRenderTargetCameraOutputInfo>(CaptureSettings, MediaOutput))
74     Вызывает PlaybackManager->OpenRenderTargetOutput(MediaOutput, RenderTargetCapture->RenderTarget, RenderTargetCapture->CaptureOptions, CaptureSettings->bAutoRestartCaptureOnChange)
77   Если (FMediaFrameworkCaptureMediaTextureOutputInfo* MediaTextureCapture = FindFirstOutputInfoForMediaOutput<FMediaFrameworkCaptureMediaTextureOutputInfo>(CaptureSettings, MediaOutput))
81     Объявляет — int32 MediaSourceIndex = INDEX_NONE;
82     Если (PlaybackManager->IsValidSourceMediaTexture(MediaTextureCapture->MediaTexture, MediaSourceIndex))
84       Вызывает PlaybackManager->OpenSourceFromIndex(MediaSourceIndex, CurrentMediaProfile)
87     Вызывает PlaybackManager->OpenMediaTextureOutput(MediaOutput, MediaTextureCapture->MediaTexture, MediaTextureCapture->CaptureOptions, MediaTextureCapture->Transform, CaptureSettings->bAutoRestartCaptureOnChange)
90 Иначе
92   Вызывает PlaybackManager->CloseOutputFromIndex(InMediaOutputIndex)
```

<a id="sym-455686"></a>

## UE::MediaFrameworkUtilities::Private::AddMediaCaptureMenuEntries

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaProfileCaptureMenuExtension.cpp, строка 97 · function

```
void UE::MediaFrameworkUtilities::Private::AddMediaCaptureMenuEntries(FMenuBuilder & InMenuBuilder)
```

AST · строки 97–130

```
99 Объявляет — UMediaProfileEditorCaptureSettings* CaptureSettings = GetMutableDefault<UMediaProfileEditorCaptureSettings>();
100 Объявляет — UMediaProfile* CurrentMediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile();
101 Если (!CaptureSettings || !CurrentMediaProfile)
103   Завершает вызов без значения
106 Вызывает InMenuBuilder.BeginSection("Capture", LOCTEXT("CaptureSection", "Capture"))
108 Объявляет — const int32 NumOutputs = CurrentMediaProfile->NumMediaOutputs();
109 Цикл — for (int32 Index = 0; Index < NumOutputs; ++Index)
111   Если (UMediaOutput* MediaOutput = CurrentMediaProfile->GetMediaOutput(Index))
113     Если (UE::MediaFrameworkWorldSettings::Helpers::HasAnyOutputInfoForMediaOutput(CaptureSettings, MediaOutput))
115       Вызывает InMenuBuilder.AddMenuEntry( FText::FromString(CurrentMediaProfile->GetLabelForMediaOutput(Index)), FText::GetEmpty(), FSlateIconFinder::FindIconForClass(MediaOutput->GetClass()), FUIAction( FExecuteAction::CreateStatic(&ToggleMediaCapture, Index), FCanExecuteAction(), FIsActionChecked::CreateStatic(&IsMediaCapturing, Index)), NAME_None, EUserInterfaceActionType::ToggleButton)
129 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-455687"></a>

## UE::MediaFrameworkUtilities::Menus::ExtendMediaProfileDropdownMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaProfileCaptureMenuExtension.cpp, строка 133 · function

```
void UE::MediaFrameworkUtilities::Menus::ExtendMediaProfileDropdownMenu()
```

Границы Ctags · строки 133–136

```
135 Вызывает IMediaProfileEditorModule::Get().GetMediaProfileMenuExtender()->AddMenuExtension("MediaProfile", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateStatic(&Private::AddMediaCaptureMenuEntries))
```

<a id="sym-455688"></a>

## UE::MediaFrameworkUtilities::Menus::ExtendMediaProfileDropdownMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/MediaProfileCaptureMenuExtension.h, строка 8 · prototype

```
void UE::MediaFrameworkUtilities::Menus::ExtendMediaProfileDropdownMenu()
```

[Разбор связанной реализации](symbols-0456.md#sym-455687)

Комментарий исходника

```
Extends the media profile toolbar/dropdown menu to add media capture options
```

<a id="sym-455689"></a>

## FMediaProfileCustomization::MakeInstance

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileCustomization.cpp, строка 18 · function

```
TSharedRef<IDetailCustomization> FMediaProfileCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMediaProfileCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает MakeShareable(new FMediaProfileCustomization)
```

<a id="sym-455690"></a>

## FMediaProfileCustomization::CustomizeDetails

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileCustomization.cpp, строка 24 · function

```
void FMediaProfileCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 24–59

```
26 Вызывает Super::CustomizeDetails(DetailLayout)
28 Объявляет — const TArray<UProxyMediaSource*> SourceProxies = IMediaProfileManager::Get().GetAllMediaSourceProxy();
29 Объявляет — const TArray<UProxyMediaOutput*> OutputProxies = IMediaProfileManager::Get().GetAllMediaOutputProxy();
31 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = DetailLayout.GetSelectedObjects();
32 Перебор — for (const TWeakObjectPtr<UObject>& CurrentWeakObject : SelectedObjects)
34   Если (UMediaProfile* MediaProfile = Cast<UMediaProfile>(CurrentWeakObject.Get()))
36     Вызывает MediaProfile->FixNumSourcesAndOutputs()
40 Цикл — for(int32 Index = 0; Index < SourceProxies.Num(); ++Index)
42   Если (UProxyMediaSource* Proxy = SourceProxies[Index])
44     Объявляет — FName PropertyName = *FString::Printf(TEXT("MediaSources[%d]"), Index);
45     Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = DetailLayout.GetProperty(PropertyName);
46     Вызывает PropertyHandle->SetPropertyDisplayName(FText::FromName(Proxy->GetFName()))
50 Цикл — for (int32 Index = 0; Index < OutputProxies.Num(); ++Index)
52   Если (UProxyMediaOutput* Proxy = OutputProxies[Index])
54     Объявляет — FName PropertyName = *FString::Printf(TEXT("MediaOutputs[%d]"), Index);
55     Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = DetailLayout.GetProperty(PropertyName);
56     Вызывает PropertyHandle->SetPropertyDisplayName(FText::FromName(Proxy->GetFName()))
```

<a id="sym-455691"></a>

## FMediaProfileCustomization::MakeInstance

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileCustomization.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FMediaProfileCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0456.md#sym-455689)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-455692"></a>

## FMediaProfileCustomization::CustomizeDetails

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileCustomization.h, строка 23 · prototype

```
void FMediaProfileCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0456.md#sym-455690)

Комментарий исходника

```
~ Begin IDetailCustomization Interface
```

<a id="sym-455693"></a>

## FMediaProfileSettingsCustomization::MakeInstance

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileSettingsCustomization.cpp, строка 35 · function

```
TSharedRef<IDetailCustomization> FMediaProfileSettingsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMediaProfileSettingsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает MakeShareable(new FMediaProfileSettingsCustomization)
```

<a id="sym-455694"></a>

## FMediaProfileSettingsCustomization::CustomizeDetails

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileSettingsCustomization.cpp, строка 41 · function

```
void FMediaProfileSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 41–153

```
43 Объявляет — const UMediaProfileSettings* MediaProfileSettings = GetDefault<UMediaProfileSettings>();
44 Вызывает check(MediaProfileSettings)
46 Объявляет — const TArray<UProxyMediaOutput*> OutputProxies = MediaProfileSettings->LoadMediaOutputProxies();
47 Объявляет — const TArray<UProxyMediaSource*> SourceProxies = MediaProfileSettings->LoadMediaSourceProxies();
49 Записывает в bNotConfigured значение OutputProxies.Num() == 0 && SourceProxies.Num() == 0
50 Записывает в bNeedFixup значение false
51 Перебор — for (const UProxyMediaSource* Proxy : SourceProxies)
53   Если (Proxy == nullptr)
55     Записывает в bNeedFixup значение true
56     Выходит из ближайшего цикла или switch — break;
60 Если (!bNeedFixup)
62   Перебор — for (const UProxyMediaOutput* Proxy : OutputProxies)
64     Если (Proxy == nullptr)
66       Записывает в bNeedFixup значение true
67       Выходит из ближайшего цикла или switch — break;
72 Если (bNotConfigured || bNeedFixup)
74   Объявляет — FText MessageText = bNotConfigured ? LOCTEXT("ConfigureText", "The project doesn't have the media proxies configured.") : LOCTEXT("FixupText", "The media proxies exist but are not configured properly.");
78   Объявляет — TSharedRef<SWidget> Button = SNullWidget::NullWidget;
79   Если (bNotConfigured)
81     Вызывает SAssignNew(Button, SButton) .OnClicked(FOnClicked::CreateRaw(this, &FMediaProfileSettingsCustomization::OnConfigureClicked)) .Text(LOCTEXT("ConfigureButton", "Configure Now"))
86   Объявляет — IDetailCategoryBuilder& MediaProfileCategory = DetailLayout.EditCategory(TEXT("MediaProfile"));
87   Операция — MediaProfileCategory.AddCustomRow(LOCTEXT("Warning", "Warning"), false) .WholeRowWidget [ SNew(SBorder) .BorderBackgroundColor(this, &FMediaProfileSettingsCustomization::GetBorderColor) .BorderImage(FAppStyle::GetBrush("ToolPanel.LightGroupBorder")) .Padding(8.0f) [ SNew(SWidgetSwitcher) .WidgetIndex(this, &FMediaProfileSettingsCustomization::GetConfigurationStateAsInt) + SWidgetSwitcher::Slot() [ SNew(SHorizontalBox) .ToolTipText(MessageText) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("SettingsEditor.WarningIcon")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(16.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::White) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D::UnitVector) .Text(MessageText) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ Button ] ] + SWidgetSwitcher::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("SettingsEditor.GoodIcon")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(16.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity(FLinearColor::White) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D::UnitVector) .Text(LOCTEXT("MediaProfileValidTooltip", "The media profile proxies are configured.")) ] ] ] ]
```

<a id="sym-455695"></a>

## FMediaProfileSettingsCustomization::OnConfigureClicked

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileSettingsCustomization.cpp, строка 156 · function

```
FReply FMediaProfileSettingsCustomization::OnConfigureClicked()
```

AST · строки 156–191

```
159 Объявляет — TSharedPtr<SWindow> ParentWindow;
160 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
162   Если (IMainFrameModule* MainFramePtr = FModuleManager::GetModulePtr<IMainFrameModule>("MainFrame"))
164     Записывает в ParentWindow значение MainFramePtr->GetParentWindow()
168 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("MediaProfileTitle", "Media Profile Configuration")) .SizingRule(ESizingRule::Autosized);
172 Объявляет — TSharedPtr<SMediaProfileSettingsOptionsWindow> OptionsWindow;
173 Вызывает Window->SetContent ( SAssignNew(OptionsWindow, SMediaProfileSettingsOptionsWindow) .WidgetWindow(Window) )
179 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
182 Объявляет — FMediaProfileSettingsCustomizationOptions SettingOptions;
183 Если (OptionsWindow->ShouldConfigure(SettingOptions))
185   Вызывает Configure(SettingOptions)
186   Записывает в bNotConfigured значение false
187   Записывает в bNeedFixup значение false
190 Возвращает FReply::Handled()
```

<a id="sym-455696"></a>

## FMediaProfileSettingsCustomization::GetBorderColor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileSettingsCustomization.cpp, строка 194 · function

```
FSlateColor FMediaProfileSettingsCustomization::GetBorderColor() const
```

AST · строки 194–205

```
196 Если (bNotConfigured)
198   Возвращает FLinearColor::Red
200 Иначе
200   Если (bNeedFixup)
202     Возвращает FLinearColor::Yellow
204 Возвращает FLinearColor::Green
```

<a id="sym-455697"></a>

## FMediaProfileSettingsCustomization::GetConfigurationStateAsInt

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileSettingsCustomization.cpp, строка 208 · function

```
int32 FMediaProfileSettingsCustomization::GetConfigurationStateAsInt() const
```

AST · строки 208–211

```
210 Возвращает (bNotConfigured || bNeedFixup) ? 0 : 1
```

<a id="sym-455698"></a>

## MediaProfileSettingsCustomization::CreateAssets

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileSettingsCustomization.cpp, строка 217 · function

```
TArray<T * > MediaProfileSettingsCustomization::CreateAssets(int InNumberOfProxies,const TCHAR * InAssetStr,const FString & InPath,TArray<UPackage * > & OutPackagesToSave)
```

AST · строки 217–236

```
219 Объявляет — IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
220 Объявляет — TArray<T*> Results;
222 Цикл — for (int32 Index = 0; Index < InNumberOfProxies; ++Index)
224   Объявляет — FString DesiredName = FString::Printf(TEXT("%s/%s-%02d"), *InPath, InAssetStr, Index + 1);
225   Объявляет — FString PackageName;
226   Объявляет — FString AssetName;
227   Вызывает AssetTools.CreateUniqueAssetName(DesiredName, TEXT(""), PackageName, AssetName)
228   Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
229   Объявляет — T* Result = Cast<T>(AssetTools.CreateAsset(AssetName, PackagePath, T::StaticClass(), nullptr));
231   Вызывает Results.Add(Result)
232   Вызывает OutPackagesToSave.Add(Result->GetOutermost())
235 Возвращает Results
```

<a id="sym-455699"></a>

## FMediaProfileSettingsCustomization::Configure

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileSettingsCustomization.cpp, строка 240 · function

```
void FMediaProfileSettingsCustomization::Configure(const FMediaProfileSettingsCustomizationOptions & SettingOptions)
```

AST · строки 240–311

```
242 Если (SettingOptions.IsValid())
244   Объявляет — TArray<UPackage*> PackagesToSave;
246   Объявляет — FScopedSlowTask Progress(100.0f, LOCTEXT("StartWork", "Configure Media Profile"));
247   Вызывает Progress.MakeDialog(true)
250   Объявляет — TArray<UProxyMediaSource*> SourceProxies;
252   Вызывает Progress.EnterProgressFrame(25.f)
253   Записывает в SourceProxies значение MediaProfileSettingsCustomization::CreateAssets<UProxyMediaSource>(SettingOptions.NumberOfSourceProxies, TEXT("MediaSource"), SettingOptions.ProxiesLocation.Path, PackagesToSave)
254   Вызывает GetMutableDefault<UMediaProfileSettings>()->SetMediaSourceProxy(SourceProxies)
258   Объявляет — TArray<UProxyMediaOutput*> OutputProxies;
260   Вызывает Progress.EnterProgressFrame(25.f)
261   Записывает в OutputProxies значение MediaProfileSettingsCustomization::CreateAssets<UProxyMediaOutput>(SettingOptions.NumberOfOutputProxies, TEXT("MediaOutput"), SettingOptions.ProxiesLocation.Path, PackagesToSave)
262   Вызывает GetMutableDefault<UMediaProfileSettings>()->SetMediaOutputProxy(OutputProxies)
266   Если (SettingOptions.bShouldCreateBundle)
268     Вызывает Progress.EnterProgressFrame(25.f)
269     Объявляет — TArray<UMediaBundle*> MediaBundles = MediaProfileSettingsCustomization::CreateAssets<UMediaBundle>(SettingOptions.NumberOfSourceProxies, TEXT("MediaBundle"), SettingOptions.BundlesLocation.Path, PackagesToSave);
271     Вызывает check(MediaBundles.Num() == SourceProxies.Num())
272     Цикл — for (int32 Index = 0; Index < SettingOptions.NumberOfSourceProxies; ++Index)
274       Объявляет — UMediaBundle* MediaBundle = MediaBundles[Index];
275       Объявляет — UProxyMediaSource* BundleProxy = NewObject<UProxyMediaSource>(MediaBundle);
276       Вызывает BundleProxy->SetMediaSource(SourceProxies[Index])
277       Записывает в MediaBundle->MediaSource значение BundleProxy
278       Вызывает PackagesToSave.Append(MediaBundle->CreateInternalsEditor())
284   Вызывает Progress.EnterProgressFrame(25.f)
285   Объявляет — bool bOnlyIfIsDirty = false;
286   Вызывает UEditorLoadingAndSavingUtils::SavePackages(PackagesToSave, bOnlyIfIsDirty)
289   Объявляет — const bool bUpdated = GetMutableDefault<UMediaProfileSettings>()->TryUpdateDefaultConfigFile();
292   Если (!bUpdated)
294     Объявляет — const FString RelativeConfigFilePath = GetMutableDefault<UMediaProfileSettings>()->GetDefaultConfigFilename();
295     Объявляет — const FString TargetFilePath = FPaths::ConvertRelativePathToFull(RelativeConfigFilePath);
297     Объявляет — constexpr bool bForceSourceControlUpdate = false;
298     Объявляет — constexpr bool bShowErrorInNotification = true;
299     Если (SettingsHelpers::CheckOutOrAddFile(TargetFilePath, bForceSourceControlUpdate, bShowErrorInNotification))
301       Вызывает GetMutableDefault<UMediaProfileSettings>()->TryUpdateDefaultConfigFile()
306   Объявляет — UMediaProfile* MediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile();
307   Вызывает IMediaProfileManager::Get().SetCurrentMediaProfile(nullptr)
308   Вызывает IMediaProfileManager::Get().SetCurrentMediaProfile(MediaProfile)
```

<a id="sym-455700"></a>

## FMediaProfileSettingsCustomization::MakeInstance

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileSettingsCustomization.h, строка 22 · prototype

```
TSharedRef<IDetailCustomization> FMediaProfileSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0456.md#sym-455693)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-455701"></a>

## FMediaProfileSettingsCustomization::CustomizeDetails

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileSettingsCustomization.h, строка 25 · prototype

```
void FMediaProfileSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0456.md#sym-455694)

Комментарий исходника

```
~ Begin IDetailCustomization Interface
```

<a id="sym-455702"></a>

## FMediaProfileSettingsCustomization::OnConfigureClicked

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileSettingsCustomization.h, строка 30 · prototype

```
FReply FMediaProfileSettingsCustomization::OnConfigureClicked()
```

[Разбор связанной реализации](symbols-0456.md#sym-455695)

Комментарий исходника

```
Setup the proxies for the media profile
```

<a id="sym-455703"></a>

## FMediaProfileSettingsCustomization::GetBorderColor

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileSettingsCustomization.h, строка 32 · prototype

```
FSlateColor FMediaProfileSettingsCustomization::GetBorderColor() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455696)

<a id="sym-455704"></a>

## FMediaProfileSettingsCustomization::GetConfigurationStateAsInt

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileSettingsCustomization.h, строка 33 · prototype

```
int32 FMediaProfileSettingsCustomization::GetConfigurationStateAsInt() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455697)

<a id="sym-455705"></a>

## FMediaProfileSettingsCustomization::Configure

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileSettingsCustomization.h, строка 35 · prototype

```
void FMediaProfileSettingsCustomization::Configure(const FMediaProfileSettingsCustomizationOptions & SettingOptions)
```

[Разбор связанной реализации](symbols-0456.md#sym-455699)

<a id="sym-455706"></a>

## FMediaProfileSettingsCustomizationOptions::FMediaProfileSettingsCustomizationOptions

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileSettingsCustomizationOptions.cpp, строка 6 · function

```
FMediaProfileSettingsCustomizationOptions::FMediaProfileSettingsCustomizationOptions()
```

AST · строки 6–13

```
8 Записывает в ProxiesLocation.Path значение TEXT("/Game/Media/Proxies/")
9 Записывает в NumberOfSourceProxies значение 2
10 Записывает в NumberOfOutputProxies значение 1
11 Записывает в bShouldCreateBundle значение true
12 Записывает в BundlesLocation.Path значение TEXT("/Game/Media/Bundles")
```

<a id="sym-455707"></a>

## FMediaProfileSettingsCustomizationOptions::IsValid

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileSettingsCustomizationOptions.cpp, строка 16 · function

```
bool FMediaProfileSettingsCustomizationOptions::IsValid() const
```

AST · строки 16–21

```
18 Возвращает !ProxiesLocation.Path.IsEmpty() && (NumberOfSourceProxies > 0 || NumberOfOutputProxies > 0) && (!bShouldCreateBundle || !BundlesLocation.Path.IsEmpty())
```

<a id="sym-455708"></a>

## FMediaProfileSettingsCustomizationOptions::FMediaProfileSettingsCustomizationOptions

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileSettingsCustomizationOptions.h, строка 16 · prototype

```
FMediaProfileSettingsCustomizationOptions::FMediaProfileSettingsCustomizationOptions()
```

[Разбор связанной реализации](symbols-0456.md#sym-455706)

<a id="sym-455709"></a>

## FMediaProfileSettingsCustomizationOptions::IsValid

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/MediaProfileSettingsCustomizationOptions.h, строка 38 · prototype

```
bool FMediaProfileSettingsCustomizationOptions::IsValid() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455707)

<a id="sym-455710"></a>

## SMediaProfileSettingsOptionsWindow::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/SMediaProfileSettingsOptionsWindow.cpp, строка 19 · function

```
void SMediaProfileSettingsOptionsWindow::Construct(const FArguments & InArgs)
```

AST · строки 19–81

```
21 Записывает в Window значение InArgs._WidgetWindow
22 Записывает в bConfigure значение false
24 Объявляет — TSharedPtr<FStructOnScope> StructScope = MakeShared<FStructOnScope>(FMediaProfileSettingsCustomizationOptions::StaticStruct(), reinterpret_cast<uint8*>(&Options));
26 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
27 Объявляет — FDetailsViewArgs DetailsViewArgs;
28 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
29 Записывает в DetailsViewArgs.bLockable значение false
30 Записывает в DetailsViewArgs.bAllowSearch значение false
31 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
32 Записывает в DetailsViewArgs.bShowOptions значение false
33 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
34 Записывает в DetailsViewArgs.bShowKeyablePropertiesOption значение false
35 Записывает в DetailsViewArgs.bShowAnimatedPropertiesOption значение false
36 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
37 Записывает в DetailsViewArgs.ViewIdentifier значение "MediaProfileSettings"
38 Объявляет — FStructureDetailsViewArgs StructDetailView;
40 Записывает в DetailView значение PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructDetailView, StructScope)
41 Вызывает DetailView->SetStructureData(StructScope)
43 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f, 10.0f) .AutoHeight() [ DetailView->GetWidget().ToSharedRef() ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .AutoHeight() [ SNew(SUniformGridPanel) .SlotPadding(2) + SUniformGridPanel::Slot(0, 0) .HAlign(HAlign_Right) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("Configure", "Configure")) .ToolTipText(LOCTEXT("Configure_ToolTip", "Configure the media profile proxies.")) .OnClicked(this, &SMediaProfileSettingsOptionsWindow::OnConfigure) .IsEnabled(MakeAttributeRaw(this, &SMediaProfileSettingsOptionsWindow::CanConfigure)) ] + SUniformGridPanel::Slot(1, 0) .HAlign(HAlign_Right) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("Cancel", "Cancel")) .ToolTipText(LOCTEXT("Cancel_ToolTip", "Cancel the configuration process.")) .OnClicked(this, &SMediaProfileSettingsOptionsWindow::OnCancel) ] ] ]
```

<a id="sym-455711"></a>

## SMediaProfileSettingsOptionsWindow::SupportsKeyboardFocus

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/SMediaProfileSettingsOptionsWindow.cpp, строка 84 · function

```
bool SMediaProfileSettingsOptionsWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–87

```
86 Возвращает true
```

<a id="sym-455712"></a>

## SMediaProfileSettingsOptionsWindow::OnKeyDown

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/SMediaProfileSettingsOptionsWindow.cpp, строка 90 · function

```
FReply SMediaProfileSettingsOptionsWindow::OnKeyDown(const FGeometry & InMyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 90–98

```
92 Если (InKeyEvent.GetKey() == EKeys::Escape)
94   Возвращает OnCancel()
97 Возвращает FReply::Unhandled()
```

<a id="sym-455713"></a>

## SMediaProfileSettingsOptionsWindow::ShouldConfigure

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/SMediaProfileSettingsOptionsWindow.cpp, строка 101 · function

```
bool SMediaProfileSettingsOptionsWindow::ShouldConfigure(FMediaProfileSettingsCustomizationOptions & OutSettingsOptions) const
```

AST · строки 101–105

```
103 Записывает в OutSettingsOptions значение Options
104 Возвращает bConfigure
```

<a id="sym-455714"></a>

## SMediaProfileSettingsOptionsWindow::OnConfigure

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/SMediaProfileSettingsOptionsWindow.cpp, строка 108 · function

```
FReply SMediaProfileSettingsOptionsWindow::OnConfigure()
```

AST · строки 108–118

```
110 Записывает в bConfigure значение true
112 Объявляет — TSharedPtr<SWindow> SharedWindow = Window.Pin();
113 Если (SharedWindow.IsValid())
115   Вызывает SharedWindow->RequestDestroyWindow()
117 Возвращает FReply::Handled()
```

<a id="sym-455715"></a>

## SMediaProfileSettingsOptionsWindow::OnCancel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/SMediaProfileSettingsOptionsWindow.cpp, строка 121 · function

```
FReply SMediaProfileSettingsOptionsWindow::OnCancel()
```

AST · строки 121–131

```
123 Записывает в bConfigure значение false
125 Объявляет — TSharedPtr<SWindow> SharedWindow = Window.Pin();
126 Если (SharedWindow.IsValid())
128   Вызывает SharedWindow->RequestDestroyWindow()
130 Возвращает FReply::Handled()
```

<a id="sym-455716"></a>

## SMediaProfileSettingsOptionsWindow::CanConfigure

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/SMediaProfileSettingsOptionsWindow.cpp, строка 134 · function

```
bool SMediaProfileSettingsOptionsWindow::CanConfigure() const
```

Возвращает результат Options.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает Options.IsValid()
```

<a id="sym-455717"></a>

## SMediaProfileSettingsOptionsWindow::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/SMediaProfileSettingsOptionsWindow.h, строка 19 · function

```
SMediaProfileSettingsOptionsWindow::SLATE_BEGIN_ARGS(SMediaProfileSettingsOptionsWindow)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-455718"></a>

## SMediaProfileSettingsOptionsWindow::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/SMediaProfileSettingsOptionsWindow.h, строка 24 · prototype

```
void SMediaProfileSettingsOptionsWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0456.md#sym-455710)

<a id="sym-455719"></a>

## SMediaProfileSettingsOptionsWindow::SupportsKeyboardFocus

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/SMediaProfileSettingsOptionsWindow.h, строка 26 · prototype

```
bool SMediaProfileSettingsOptionsWindow::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455711)

<a id="sym-455720"></a>

## SMediaProfileSettingsOptionsWindow::OnKeyDown

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/SMediaProfileSettingsOptionsWindow.h, строка 27 · prototype

```
FReply SMediaProfileSettingsOptionsWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-0456.md#sym-455712)

<a id="sym-455721"></a>

## SMediaProfileSettingsOptionsWindow::ShouldConfigure

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/SMediaProfileSettingsOptionsWindow.h, строка 30 · prototype

```
bool SMediaProfileSettingsOptionsWindow::ShouldConfigure(FMediaProfileSettingsCustomizationOptions & OutSettingsOptions) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455713)

<a id="sym-455722"></a>

## SMediaProfileSettingsOptionsWindow::OnConfigure

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/SMediaProfileSettingsOptionsWindow.h, строка 33 · prototype

```
FReply SMediaProfileSettingsOptionsWindow::OnConfigure()
```

[Разбор связанной реализации](symbols-0456.md#sym-455714)

<a id="sym-455723"></a>

## SMediaProfileSettingsOptionsWindow::OnCancel

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/SMediaProfileSettingsOptionsWindow.h, строка 34 · prototype

```
FReply SMediaProfileSettingsOptionsWindow::OnCancel()
```

[Разбор связанной реализации](symbols-0456.md#sym-455715)

<a id="sym-455724"></a>

## SMediaProfileSettingsOptionsWindow::CanConfigure

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/Profile/SMediaProfileSettingsOptionsWindow.h, строка 35 · prototype

```
bool SMediaProfileSettingsOptionsWindow::CanConfigure() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455716)

<a id="sym-455725"></a>

## FMediaFrameworkTimecodeGenlockToolMenuEntry::CreateTimecodeToolMenuEntry

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkTimecodeGenlockToolMenuEntry.cpp, строка 18 · function

```
FToolMenuEntry FMediaFrameworkTimecodeGenlockToolMenuEntry::CreateTimecodeToolMenuEntry(const TAttribute<bool> & InEntryVisibleAttribute)
```

AST · строки 18–31

```
20 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( TEXT("ActiveTimecodeEntry"), TAttribute<FText>::CreateSP(this, &FMediaFrameworkTimecodeGenlockToolMenuEntry::GetTimecodeEntryText), LOCTEXT("ActiveTimecodeEntryTooltip", "Shows the active timecode"), FNewToolMenuDelegate::CreateSP(this, &FMediaFrameworkTimecodeGenlockToolMenuEntry::GetTimecodeDropdownContent), false, FSlateIcon(FMediaFrameworkUtilitiesEditorStyle::GetStyleSetName(), TEXT("ToolbarIcon.Timecode")));
28 Записывает в Entry.Visibility значение InEntryVisibleAttribute
30 Возвращает Entry
```

<a id="sym-455726"></a>

## FMediaFrameworkTimecodeGenlockToolMenuEntry::CreateGenlockToolMenuEntry

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkTimecodeGenlockToolMenuEntry.cpp, строка 33 · function

```
FToolMenuEntry FMediaFrameworkTimecodeGenlockToolMenuEntry::CreateGenlockToolMenuEntry(const TAttribute<bool> & InEntryVisibleAttribute)
```

AST · строки 33–46

```
35 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( TEXT("ActiveGenlockEntry"), TAttribute<FText>(), LOCTEXT("ActiveGenlockEntryTooltip", "Shows if there is an active custom time step and if it is currently synchronized"), FNewToolMenuDelegate::CreateSP(this, &FMediaFrameworkTimecodeGenlockToolMenuEntry::GetGenlockDropdownContent), false, TAttribute<FSlateIcon>::CreateSP(this, &FMediaFrameworkTimecodeGenlockToolMenuEntry::GetGenlockEntryIcon));
43 Записывает в Entry.Visibility значение InEntryVisibleAttribute
45 Возвращает Entry
```

<a id="sym-455727"></a>

## FMediaFrameworkTimecodeGenlockToolMenuEntry::GetTimecodeEntryText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkTimecodeGenlockToolMenuEntry.cpp, строка 48 · function

```
FText FMediaFrameworkTimecodeGenlockToolMenuEntry::GetTimecodeEntryText() const
```

AST · строки 48–71

```
50 Объявляет — const FText NullTimecodeText = FText::FromString(FTimecode().ToString());
52 Объявляет — TStrongObjectPtr<UMediaProfile> PinnedMediaProfile = MediaProfile.Pin();
53 Если (!PinnedMediaProfile.IsValid())
55   Возвращает NullTimecodeText
58 Объявляет — UTimecodeProvider* TimecodeProvider = PinnedMediaProfile->GetTimecodeProvider();
59 Если (!TimecodeProvider)
61   Возвращает NullTimecodeText
64 Объявляет — const ETimecodeProviderSynchronizationState SyncState = TimecodeProvider->GetSynchronizationState();
65 Если (SyncState != ETimecodeProviderSynchronizationState::Synchronized && SyncState != ETimecodeProviderSynchronizationState::Synchronizing)
67   Возвращает NullTimecodeText
70 Возвращает FText::FromString(TimecodeProvider->GetTimecode().ToString())
```

<a id="sym-455728"></a>

## FMediaFrameworkTimecodeGenlockToolMenuEntry::GetGenlockEntryIcon

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkTimecodeGenlockToolMenuEntry.cpp, строка 73 · function

```
FSlateIcon FMediaFrameworkTimecodeGenlockToolMenuEntry::GetGenlockEntryIcon() const
```

AST · строки 73–94

```
75 Объявляет — TStrongObjectPtr<UMediaProfile> PinnedMediaProfile = MediaProfile.Pin();
76 Если (!PinnedMediaProfile.IsValid())
78   Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.WarningWithColor"))
81 Объявляет — UEngineCustomTimeStep* CustomTimeStep = PinnedMediaProfile->GetCustomTimeStep();
82 Если (!CustomTimeStep)
84   Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.WarningWithColor"))
87 Объявляет — const ECustomTimeStepSynchronizationState SyncState = CustomTimeStep->GetSynchronizationState();
88 Если (SyncState != ECustomTimeStepSynchronizationState::Synchronized && SyncState != ECustomTimeStepSynchronizationState::Synchronizing)
90   Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.WarningWithColor"))
93 Возвращает FSlateIcon(FMediaFrameworkUtilitiesEditorStyle::GetStyleSetName(), TEXT("ToolbarIcon.Genlock"))
```

<a id="sym-455729"></a>

## FMediaFrameworkTimecodeGenlockToolMenuEntry::GetTimecodeDropdownContent

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkTimecodeGenlockToolMenuEntry.cpp, строка 96 · function

```
void FMediaFrameworkTimecodeGenlockToolMenuEntry::GetTimecodeDropdownContent(UToolMenu * ToolMenu)
```

AST · строки 96–117

```
98 Объявляет — FText TimecodeDisplayText = LOCTEXT("TimecodeProviderNotConfiguredText", "Timecode Provider not configured");
99 Объявляет — FSlateIcon TimecodeIcon = FSlateIcon();
101 Объявляет — TStrongObjectPtr<UMediaProfile> PinnedMediaProfile = MediaProfile.Pin();
102 Если (PinnedMediaProfile.IsValid())
104   Если (UTimecodeProvider* TimecodeProvider = PinnedMediaProfile->GetTimecodeProvider())
106     Записывает в TimecodeDisplayText значение TimecodeProvider->GetClass()->GetDisplayNameText()
107     Записывает в TimecodeIcon значение FSlateIconFinder::FindIconForClass(TimecodeProvider->GetClass())
111 Объявляет — FToolMenuSection& TimecodeProviderSection = ToolMenu->AddSection(TEXT("TimecodeProvider"), LOCTEXT("TimecodeProviderSectionLabel", "Timecode Provider"));
112 Вызывает TimecodeProviderSection.AddMenuEntry("TimecodeProvider", TimecodeDisplayText, TAttribute<FText>(), TimecodeIcon, FUIAction(FExecuteAction(), FCanExecuteAction::CreateLambda([] { return false; })))
```

<a id="sym-455730"></a>

## FMediaFrameworkTimecodeGenlockToolMenuEntry::GetTimecodeDropdownContent::__anonec52a5060102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkTimecodeGenlockToolMenuEntry.cpp, строка 116 · function

```
FMediaFrameworkTimecodeGenlockToolMenuEntry::GetTimecodeDropdownContent::__anonec52a5060102
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — []
116 Возвращает false
```

<a id="sym-455731"></a>

## FMediaFrameworkTimecodeGenlockToolMenuEntry::GetGenlockDropdownContent

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkTimecodeGenlockToolMenuEntry.cpp, строка 119 · function

```
void FMediaFrameworkTimecodeGenlockToolMenuEntry::GetGenlockDropdownContent(UToolMenu * ToolMenu)
```

AST · строки 119–140

```
121 Объявляет — FText GenlockDisplayText = LOCTEXT("GenlockNotConfiguredText", "Genlock not configured");
122 Объявляет — FSlateIcon GenlockIcon = FSlateIcon();
124 Объявляет — TStrongObjectPtr<UMediaProfile> PinnedMediaProfile = MediaProfile.Pin();
125 Если (PinnedMediaProfile.IsValid())
127   Если (UEngineCustomTimeStep* CustomTimeStep = PinnedMediaProfile->GetCustomTimeStep())
129     Записывает в GenlockDisplayText значение FText::FromString(CustomTimeStep->GetDisplayName())
130     Записывает в GenlockIcon значение FSlateIconFinder::FindIconForClass(CustomTimeStep->GetClass())
134 Объявляет — FToolMenuSection& GenlockSection = ToolMenu->AddSection(TEXT("GenlockSection"), LOCTEXT("GenlockSectionLabel", "Genlock"));
135 Вызывает GenlockSection.AddMenuEntry("Genlock", GenlockDisplayText, TAttribute<FText>(), GenlockIcon, FUIAction(FExecuteAction(), FCanExecuteAction::CreateLambda([] { return false; })))
```

<a id="sym-455732"></a>

## FMediaFrameworkTimecodeGenlockToolMenuEntry::GetGenlockDropdownContent::__anonec52a5060202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkTimecodeGenlockToolMenuEntry.cpp, строка 139 · function

```
FMediaFrameworkTimecodeGenlockToolMenuEntry::GetGenlockDropdownContent::__anonec52a5060202
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — []
139 Возвращает false
```

<a id="sym-455733"></a>

## FMediaFrameworkTimecodeGenlockToolMenuEntry::FMediaFrameworkTimecodeGenlockToolMenuEntry

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkTimecodeGenlockToolMenuEntry.h, строка 16 · function

```
FMediaFrameworkTimecodeGenlockToolMenuEntry::FMediaFrameworkTimecodeGenlockToolMenuEntry(TWeakObjectPtr<UMediaProfile> InMediaProfile)
```

AST · строки 16–18

```
17 Инициализирует — : MediaProfile(InMediaProfile)
18 Пустое тело функции.
```

<a id="sym-455734"></a>

## FMediaFrameworkTimecodeGenlockToolMenuEntry::CreateTimecodeToolMenuEntry

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkTimecodeGenlockToolMenuEntry.h, строка 21 · prototype

```
FToolMenuEntry FMediaFrameworkTimecodeGenlockToolMenuEntry::CreateTimecodeToolMenuEntry(const TAttribute<bool> & InEntryVisibleAttribute)
```

[Разбор связанной реализации](symbols-0456.md#sym-455725)

Комментарий исходника

```
Creates the timecode tool menu entry that can be added to toolbars
```

<a id="sym-455735"></a>

## FMediaFrameworkTimecodeGenlockToolMenuEntry::CreateGenlockToolMenuEntry

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkTimecodeGenlockToolMenuEntry.h, строка 24 · prototype

```
FToolMenuEntry FMediaFrameworkTimecodeGenlockToolMenuEntry::CreateGenlockToolMenuEntry(const TAttribute<bool> & InEntryVisibleAttribute)
```

[Разбор связанной реализации](symbols-0456.md#sym-455726)

Комментарий исходника

```
Creates the genlock tool menu entry that can be added to toolbars
```

<a id="sym-455736"></a>

## FMediaFrameworkTimecodeGenlockToolMenuEntry::GetTimecodeEntryText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkTimecodeGenlockToolMenuEntry.h, строка 28 · prototype

```
FText FMediaFrameworkTimecodeGenlockToolMenuEntry::GetTimecodeEntryText() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455727)

Комментарий исходника

```
Gets the text for the timecode toolbar entry
```

<a id="sym-455737"></a>

## FMediaFrameworkTimecodeGenlockToolMenuEntry::GetGenlockEntryIcon

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkTimecodeGenlockToolMenuEntry.h, строка 31 · prototype

```
FSlateIcon FMediaFrameworkTimecodeGenlockToolMenuEntry::GetGenlockEntryIcon() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455728)

Комментарий исходника

```
Gets the icon for the genlock toolbar entry
```

<a id="sym-455738"></a>

## FMediaFrameworkTimecodeGenlockToolMenuEntry::GetTimecodeDropdownContent

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkTimecodeGenlockToolMenuEntry.h, строка 34 · prototype

```
void FMediaFrameworkTimecodeGenlockToolMenuEntry::GetTimecodeDropdownContent(UToolMenu * ToolMenu)
```

[Разбор связанной реализации](symbols-0456.md#sym-455729)

Комментарий исходника

```
Fills the dropdown menu for the timecode toolbar entry
```

<a id="sym-455739"></a>

## FMediaFrameworkTimecodeGenlockToolMenuEntry::GetGenlockDropdownContent

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkTimecodeGenlockToolMenuEntry.h, строка 37 · prototype

```
void FMediaFrameworkTimecodeGenlockToolMenuEntry::GetGenlockDropdownContent(UToolMenu * ToolMenu)
```

[Разбор связанной реализации](symbols-0456.md#sym-455731)

Комментарий исходника

```
Fills the dropdown menu for the genlock toolbar entry
```

<a id="sym-455740"></a>

## FMediaFrameworkUtilitiesEditorStyle::Register

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkUtilitiesEditorStyle.cpp, строка 28 · function

```
void FMediaFrameworkUtilitiesEditorStyle::Register()
```

AST · строки 28–74

```
30 Записывает в MediaFrameworkUtilitiesStyle::StyleInstance значение MakeUnique<FSlateStyleSet>(MediaFrameworkUtilitiesStyle::NAME_StyleName)
31 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->SetCoreContentRoot(FPaths::EngineContentDir())
32 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Media/MediaFrameworkUtilities/Content/Editor/Icons/"))
34 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("ClassThumbnail.MediaBundle", new IMAGE_BRUSH("MediaBundle_64x", MediaFrameworkUtilitiesStyle::Icon64x64))
35 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("ClassIcon.MediaBundle", new IMAGE_BRUSH("MediaBundle_20x", MediaFrameworkUtilitiesStyle::Icon20x20))
36 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("ClassThumbnail.ProxyMediaOutput", new IMAGE_BRUSH("ProxyMediaOutput_64x", MediaFrameworkUtilitiesStyle::Icon64x64))
37 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("ClassIcon.ProxyMediaOutput", new IMAGE_BRUSH("ProxyMediaOutput_16x", MediaFrameworkUtilitiesStyle::Icon16x16))
38 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("ClassThumbnail.ProxyMediaSource", new IMAGE_BRUSH("ProxyMediaSource_64x", MediaFrameworkUtilitiesStyle::Icon64x64))
39 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("ClassIcon.ProxyMediaSource", new IMAGE_BRUSH("ProxyMediaSource_16x", MediaFrameworkUtilitiesStyle::Icon16x16))
40 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("ClassThumbnail.MediaProfile", new IMAGE_BRUSH("MediaProfile_64x", MediaFrameworkUtilitiesStyle::Icon64x64))
41 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("ClassIcon.MediaProfile", new IMAGE_BRUSH_SVG("MediaProfile", MediaFrameworkUtilitiesStyle::Icon20x20))
43 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("ToolbarIcon.Edit", new IMAGE_BRUSH_SVG("MediaProfile", MediaFrameworkUtilitiesStyle::Icon40x40))
44 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("ToolbarIcon.Apply", new IMAGE_BRUSH("Apply_40x", MediaFrameworkUtilitiesStyle::Icon40x40))
45 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("ToolbarIcon.ClearCurrentMediaProfile", new IMAGE_BRUSH_SVG("MediaProfile", MediaFrameworkUtilitiesStyle::Icon16x16))
46 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("ToolbarIcon.SaveLayout", new CORE_IMAGE_BRUSH_SVG("Editor/Slate/Starship/Common/LayoutSave", MediaFrameworkUtilitiesStyle::Icon16x16))
47 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("ToolbarIcon.SaveLayoutAs", new CORE_IMAGE_BRUSH_SVG( "Editor/Slate/Starship/Common/SaveCurrentAs", MediaFrameworkUtilitiesStyle::Icon16x16))
48 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("ToolbarIcon.LoadLayout", new CORE_IMAGE_BRUSH_SVG( "Editor/Slate/Starship/Common/LayoutLoad", MediaFrameworkUtilitiesStyle::Icon16x16))
49 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("ToolbarIcon.RemoveLayout", new CORE_IMAGE_BRUSH_SVG( "Editor/Slate/Starship/Common/LayoutRemove", MediaFrameworkUtilitiesStyle::Icon16x16))
50 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("ToolbarIcon.ToggleFullscreen", new CORE_IMAGE_BRUSH_SVG("Editor/Slate/Starship/Common/EnableFullscreen", MediaFrameworkUtilitiesStyle::Icon16x16))
52 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("TabIcons.MediaCapture.Small", new IMAGE_BRUSH_SVG("MediaCapture", MediaFrameworkUtilitiesStyle::Icon16x16))
53 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("MediaCapture.Capture", new IMAGE_BRUSH("PlayControlsRecord", MediaFrameworkUtilitiesStyle::Icon20x20))
54 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("MediaCapture.Stop", new IMAGE_BRUSH("CaptureCameraViewport_Stop_40x", MediaFrameworkUtilitiesStyle::Icon40x40))
55 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("MediaCapture.Settings", new IMAGE_BRUSH("Settings_40x", MediaFrameworkUtilitiesStyle::Icon40x40))
57 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("TabIcons.VideoInput.Small", new IMAGE_BRUSH_SVG("MediaPlayback", MediaFrameworkUtilitiesStyle::Icon16x16))
58 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("VideoInput.Play", new IMAGE_BRUSH("MediaSource_Play_40x", MediaFrameworkUtilitiesStyle::Icon40x40))
59 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("VideoInput.Stop", new IMAGE_BRUSH("CaptureCameraViewport_Stop_40x", MediaFrameworkUtilitiesStyle::Icon40x40))
60 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("VideoInput.Settings", new IMAGE_BRUSH("Settings_40x", MediaFrameworkUtilitiesStyle::Icon40x40))
62 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("ToolbarIcon.Timecode", new IMAGE_BRUSH_SVG("Timecode", MediaFrameworkUtilitiesStyle::Icon16x16))
63 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("ToolbarIcon.Genlock", new IMAGE_BRUSH_SVG("Genlock", MediaFrameworkUtilitiesStyle::Icon16x16))
65 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("ToolbarIcon.Refresh", new CORE_IMAGE_BRUSH_SVG("Slate/Starship/Common/Update", MediaFrameworkUtilitiesStyle::Icon16x16))
68 Объявляет — const FString EngineContentPath = FPaths::EngineContentDir() / TEXT("Editor/Slate/Icons/AssetIcons/MaterialInstanceConstant_64x.png");
69 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("MaterialEditor", new FSlateImageBrush(EngineContentPath, MediaFrameworkUtilitiesStyle::Icon40x40))
70 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance->Set("MaterialEditor.Small", new FSlateImageBrush(EngineContentPath, MediaFrameworkUtilitiesStyle::Icon20x20))
73 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*MediaFrameworkUtilitiesStyle::StyleInstance.Get())
```

<a id="sym-455741"></a>

## FMediaFrameworkUtilitiesEditorStyle::Unregister

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkUtilitiesEditorStyle.cpp, строка 76 · function

```
void FMediaFrameworkUtilitiesEditorStyle::Unregister()
```

AST · строки 76–80

```
78 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*MediaFrameworkUtilitiesStyle::StyleInstance.Get())
79 Вызывает MediaFrameworkUtilitiesStyle::StyleInstance.Reset()
```

<a id="sym-455742"></a>

## FMediaFrameworkUtilitiesEditorStyle::GetStyleSetName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkUtilitiesEditorStyle.cpp, строка 82 · function

```
FName FMediaFrameworkUtilitiesEditorStyle::GetStyleSetName()
```

AST · строки 82–85

```
84 Возвращает MediaFrameworkUtilitiesStyle::NAME_StyleName
```

<a id="sym-455743"></a>

## FMediaFrameworkUtilitiesEditorStyle::Get

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkUtilitiesEditorStyle.cpp, строка 87 · function

```
const ISlateStyle & FMediaFrameworkUtilitiesEditorStyle::Get()
```

Границы Ctags · строки 87–91

```
89 Вызывает check(MediaFrameworkUtilitiesStyle::StyleInstance.IsValid())
90 Возвращает *MediaFrameworkUtilitiesStyle::StyleInstance.Get()
```

<a id="sym-455744"></a>

## FMediaFrameworkUtilitiesEditorStyle::Register

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkUtilitiesEditorStyle.h, строка 16 · prototype

```
void FMediaFrameworkUtilitiesEditorStyle::Register()
```

[Разбор связанной реализации](symbols-0456.md#sym-455740)

<a id="sym-455745"></a>

## FMediaFrameworkUtilitiesEditorStyle::Unregister

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkUtilitiesEditorStyle.h, строка 17 · prototype

```
void FMediaFrameworkUtilitiesEditorStyle::Unregister()
```

[Разбор связанной реализации](symbols-0456.md#sym-455741)

<a id="sym-455746"></a>

## FMediaFrameworkUtilitiesEditorStyle::GetStyleSetName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkUtilitiesEditorStyle.h, строка 19 · prototype

```
FName FMediaFrameworkUtilitiesEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0456.md#sym-455742)

<a id="sym-455747"></a>

## FMediaFrameworkUtilitiesEditorStyle::Get

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaFrameworkUtilitiesEditorStyle.h, строка 21 · prototype

```
const ISlateStyle & FMediaFrameworkUtilitiesEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0456.md#sym-455743)

<a id="sym-455748"></a>

## FMediaProfileMenuEntryImpl::FMediaProfileMenuEntryImpl

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaProfileMenuEntry.cpp, строка 31 · function

```
FMediaProfileMenuEntryImpl::FMediaProfileMenuEntryImpl()
```

AST · строки 31–108

```
33 Объявляет — TSharedPtr<FUICommandList> Actions = MakeShared<FUICommandList>();
36 Вызывает Actions->MapAction(FMediaProfileCommands::Get().Edit, FExecuteAction::CreateStatic(&UE::MediaProfile::Menus::OpenExistingOrCreateNewMediaProfile))
39 Объявляет — FString ButtonAlignmentString;
46 Вызывает GConfig->GetString(TEXT("MediaProfile"), TEXT("ButtonMenu"), ToolbarMenu, GEngineIni)
47 Вызывает GConfig->GetString(TEXT("MediaProfile"), TEXT("ButtonAlignment"), ButtonAlignmentString, GEngineIni)
49 Если (ToolbarMenu.IsEmpty())
51   Записывает в ToolbarMenu значение TEXT("LevelEditor.LevelEditorToolBar.User")
54 Объявляет — EToolMenuSectionAlign ButtonAlignment = EToolMenuSectionAlign::Default;
55 Если (!ButtonAlignmentString.IsEmpty())
57   Записывает в ButtonAlignment значение static_cast<EToolMenuSectionAlign>(StaticEnum<EToolMenuSectionAlign>()->GetValueByName(*ButtonAlignmentString))
60 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu(*ToolbarMenu);
61 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("MediaProfile");
62 Записывает в Section.Alignment значение ButtonAlignment
64 Объявляет — auto ButtonTooltipLambda = [this]() -> FText { bool bUseTransientProfile = false; GConfig->GetBool(TEXT("MediaProfile"), TEXT("bUseTransientProfile"), bUseTransientProfile, GEngineIni); // In transient mode (e.g. LLH) always show a generic tooltip since the // internal object name (MediaProfile_0) is meaningless to the user. if (bUseTransientProfile) { return LOCTEXT("TransientMediaProfile_ToolTip", "Open the Media Profile editor"); } UMediaProfile* MediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile(); if (MediaProfile == nullptr) { return LOCTEXT("EmptyMediaProfile_ToolTip", "Create a new media profile"); } return FText::Format(LOCTEXT("MediaProfile_ToolTip", "Edit '{0}'") , FText::FromName(MediaProfile->GetFName())); };
86 Объявляет — FToolMenuEntry MediaProfileButtonEntry = FToolMenuEntry::InitToolBarButton( FMediaProfileCommands::Get().Edit, LOCTEXT("MediaProfile_Label", "Media Profile"), MakeAttributeLambda(ButtonTooltipLambda), FSlateIcon(FMediaFrameworkUtilitiesEditorStyle::GetStyleSetName(), TEXT("ToolbarIcon.Edit")) );
92 Вызывает MediaProfileButtonEntry.SetCommandList(Actions)
93 Записывает в MediaProfileButtonEntry.ToolBarData.LabelOverride значение FText::GetEmpty()
95 Объявляет — FToolMenuEntry MediaProfileMenuEntry = FToolMenuEntry::InitComboButton( "MediaProfileMenu", FUIAction(), FOnGetContent::CreateStatic(&UE::MediaProfile::Menus::GenerateMediaProfileDropdownMenu), LOCTEXT("LevelEditorToolbarMediaProfileButtonLabel", "MediaProfile"), LOCTEXT("LevelEditorToolbarMediaProfileButtonTooltip", "Configure current MediaProfile"), FSlateIcon(), true //bInSimpleComboBox );
105 Записывает в MediaProfileMenuEntry.StyleNameOverride значение "CalloutToolbar"
106 Вызывает Section.AddEntry(MediaProfileButtonEntry)
107 Вызывает Section.AddEntry(MediaProfileMenuEntry)
```

<a id="sym-455749"></a>

## FMediaProfileMenuEntryImpl::FMediaProfileMenuEntryImpl::__anonc6bf079e0102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaProfileMenuEntry.cpp, строка 65 · function

```
FText FMediaProfileMenuEntryImpl::FMediaProfileMenuEntryImpl::__anonc6bf079e0102()
```

Лямбда AST · строки 65–83

```
64 Захват лямбды — [this]
66 Объявляет — bool bUseTransientProfile = false;
67 Вызывает GConfig->GetBool(TEXT("MediaProfile"), TEXT("bUseTransientProfile"), bUseTransientProfile, GEngineIni)
71 Если (bUseTransientProfile)
73   Возвращает LOCTEXT("TransientMediaProfile_ToolTip", "Open the Media Profile editor")
76 Объявляет — UMediaProfile* MediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile();
77 Если (MediaProfile == nullptr)
79   Возвращает LOCTEXT("EmptyMediaProfile_ToolTip", "Create a new media profile")
81 Возвращает FText::Format(LOCTEXT("MediaProfile_ToolTip", "Edit '{0}'") , FText::FromName(MediaProfile->GetFName()))
```

<a id="sym-455750"></a>

## FMediaProfileMenuEntryImpl::~FMediaProfileMenuEntryImpl

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaProfileMenuEntry.cpp, строка 110 · function

```
FMediaProfileMenuEntryImpl::~FMediaProfileMenuEntryImpl()
```

AST · строки 110–116

```
112 Если (!IsEngineExitRequested() && UObjectInitialized())
114   Вызывает UToolMenus::Get()->RemoveSection(*ToolbarMenu, "MediaProfile")
```

<a id="sym-455751"></a>

## FMediaProfileMenuEntry::Register

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaProfileMenuEntry.cpp, строка 126 · function

```
void FMediaProfileMenuEntry::Register()
```

AST · строки 126–132

```
128 Если (!IsRunningCommandlet() && GetDefault<UMediaProfileEditorSettings>()->bDisplayInToolbar)
130   Записывает в FMediaProfileMenuEntryImpl::Implementation значение MakeUnique<FMediaProfileMenuEntryImpl>()
```

<a id="sym-455752"></a>

## FMediaProfileMenuEntry::Unregister

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaProfileMenuEntry.cpp, строка 134 · function

```
void FMediaProfileMenuEntry::Unregister()
```

Передаёт управление FMediaProfileMenuEntryImpl::Implementation.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает FMediaProfileMenuEntryImpl::Implementation.Reset()
```

<a id="sym-455753"></a>

## FMediaProfileMenuEntry::Register

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaProfileMenuEntry.h, строка 12 · prototype

```
void FMediaProfileMenuEntry::Register()
```

[Разбор связанной реализации](symbols-0456.md#sym-455751)

<a id="sym-455754"></a>

## FMediaProfileMenuEntry::Unregister

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/MediaProfileMenuEntry.h, строка 13 · prototype

```
void FMediaProfileMenuEntry::Unregister()
```

[Разбор связанной реализации](symbols-0456.md#sym-455752)

<a id="sym-455755"></a>

## SMediaFrameworkTimecodeGenlockHeader::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockHeader.cpp, строка 18 · function

```
void SMediaFrameworkTimecodeGenlockHeader::Construct(const FArguments & InArgs)
```

AST · строки 18–88

```
20 Записывает в ShowTimecodeAttr значение InArgs._ShowTimecode
21 Записывает в ShowGenlockAttr значение InArgs._ShowGenlock
22 Записывает в OnOpenTimecodeTab значение InArgs._OnOpenTimecodeTab
24 Объявляет — TSharedRef<SWidget> ButtonContent = SNew(SHorizontalBox) .ToolTipText(this, &SMediaFrameworkTimecodeGenlockHeader::GetTooltipText) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(8.0f) [ SNew(STextBlock) .Text(this, &SMediaFrameworkTimecodeGenlockHeader::GetTimecodeText) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 10)) .Visibility(this, &SMediaFrameworkTimecodeGenlockHeader::GetElementVisibility, true, false) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Orientation(EOrientation::Orient_Vertical) .Thickness(2) .Visibility(this, &SMediaFrameworkTimecodeGenlockHeader::GetElementVisibility, true, true) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(8.0) [ SNew(SImage) .Image(this, &SMediaFrameworkTimecodeGenlockHeader::GetGenlockIcon) .DesiredSizeOverride(FVector2D(20, 20)) .Visibility(this, &SMediaFrameworkTimecodeGenlockHeader::GetElementVisibility, false, true) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(8.0f) [ SNew(STextBlock) .Text(this, &SMediaFrameworkTimecodeGenlockHeader::GetGenlockText) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 10)) .Visibility(this, &SMediaFrameworkTimecodeGenlockHeader::GetElementVisibility, false, true) ];
72 Объявляет — TSharedRef<SWidget> ChildContent = ButtonContent;
73 Если (InArgs._IsButton)
75   Записывает в ChildContent значение SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(0.0f) .OnClicked(this, &SMediaFrameworkTimecodeGenlockHeader::OnButtonClicked) [ ButtonContent ]
84 Операция — ChildSlot [ ChildContent ]
```

<a id="sym-455756"></a>

## SMediaFrameworkTimecodeGenlockHeader::GetTooltipText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockHeader.cpp, строка 90 · function

```
FText SMediaFrameworkTimecodeGenlockHeader::GetTooltipText() const
```

AST · строки 90–112

```
92 Объявляет — UTimecodeProvider* TimecodeProvider = GEngine->GetTimecodeProvider();
93 Если (!TimecodeProvider)
95   Возвращает LOCTEXT("NoTimecodeProviderTextFormat", "Timecode not configured")
98 Объявляет — FText SourceName = LOCTEXT("EngineSourceText", "Engine");
99 Объявляет — FText SourceType = LOCTEXT("EngineSourceTypeText", "Engine");
101 Если (UMediaProfile* ActiveMediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile())
103   Если (ActiveMediaProfile->GetTimecodeProvider() == TimecodeProvider)
105     Записывает в SourceName значение FText::FromString(ActiveMediaProfile->GetName())
106     Записывает в SourceType значение LOCTEXT("MediaProfileTypeText", "Media Profile")
110 Объявляет — const FText TimecodeProviderName = TimecodeProvider->GetClass()->GetDisplayNameText();
111 Возвращает FText::Format(LOCTEXT("TooltipTextFormat", "Timecode Provider: {0}\nSet by: {1} ({2})"), TimecodeProviderName, SourceName, SourceType)
```

<a id="sym-455757"></a>

## SMediaFrameworkTimecodeGenlockHeader::GetTimecodeText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockHeader.cpp, строка 114 · function

```
FText SMediaFrameworkTimecodeGenlockHeader::GetTimecodeText() const
```

AST · строки 114–131

```
116 Объявляет — const FText NullTimecodeText = FText::FromString(FTimecode().ToString());
118 Объявляет — UTimecodeProvider* TimecodeProvider = GEngine->GetTimecodeProvider();
119 Если (!TimecodeProvider)
121   Возвращает NullTimecodeText
124 Объявляет — const ETimecodeProviderSynchronizationState SyncState = TimecodeProvider->GetSynchronizationState();
125 Если (SyncState != ETimecodeProviderSynchronizationState::Synchronized && SyncState != ETimecodeProviderSynchronizationState::Synchronizing)
127   Возвращает NullTimecodeText
130 Возвращает FText::FromString(TimecodeProvider->GetTimecode().ToString())
```

<a id="sym-455758"></a>

## SMediaFrameworkTimecodeGenlockHeader::GetGenlockIcon

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockHeader.cpp, строка 133 · function

```
const FSlateBrush * SMediaFrameworkTimecodeGenlockHeader::GetGenlockIcon() const
```

AST · строки 133–150

```
135 Объявляет — const FSlateBrush* WarningIcon = FAppStyle::GetBrush("Icons.WarningWithColor");
137 Объявляет — UEngineCustomTimeStep* CustomTimeStep = GEngine->GetCustomTimeStep();
138 Если (!CustomTimeStep)
140   Возвращает WarningIcon
143 Объявляет — const ECustomTimeStepSynchronizationState SyncState = CustomTimeStep->GetSynchronizationState();
144 Если (SyncState != ECustomTimeStepSynchronizationState::Synchronized && SyncState != ECustomTimeStepSynchronizationState::Synchronizing)
146   Возвращает WarningIcon
149 Возвращает nullptr
```

<a id="sym-455759"></a>

## SMediaFrameworkTimecodeGenlockHeader::GetGenlockText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockHeader.cpp, строка 152 · function

```
FText SMediaFrameworkTimecodeGenlockHeader::GetGenlockText() const
```

AST · строки 152–161

```
154 Объявляет — UEngineCustomTimeStep* CustomTimeStep = GEngine->GetCustomTimeStep();
155 Если (!CustomTimeStep)
157   Возвращает LOCTEXT("NoCustomTimeStepLabel", "No custom time step configured")
160 Возвращает FText::FromString(CustomTimeStep->GetDisplayName())
```

<a id="sym-455760"></a>

## SMediaFrameworkTimecodeGenlockHeader::OnButtonClicked

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockHeader.cpp, строка 163 · function

```
FReply SMediaFrameworkTimecodeGenlockHeader::OnButtonClicked()
```

AST · строки 163–167

```
165 Вызывает OnOpenTimecodeTab.ExecuteIfBound()
166 Возвращает FReply::Handled()
```

<a id="sym-455761"></a>

## SMediaFrameworkTimecodeGenlockHeader::GetElementVisibility

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockHeader.cpp, строка 169 · function

```
EVisibility SMediaFrameworkTimecodeGenlockHeader::GetElementVisibility(bool bTimecode,bool bGenlock) const
```

AST · строки 169–188

```
171 Объявляет — const bool bShowTimecode = ShowTimecodeAttr.Get(true);
172 Объявляет — const bool bShowGenlock = ShowGenlockAttr.Get(true);
174 Если (bTimecode && bGenlock)
176   Возвращает (bShowTimecode && bShowGenlock) ? EVisibility::Visible : EVisibility::Collapsed
178 Если (bTimecode)
180   Возвращает bShowTimecode ? EVisibility::Visible : EVisibility::Collapsed
182 Если (bGenlock)
184   Возвращает bShowGenlock ? EVisibility::Visible : EVisibility::Collapsed
187 Возвращает EVisibility::Collapsed
```

<a id="sym-455762"></a>

## SMediaFrameworkTimecodeGenlockHeader::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockHeader.h, строка 15 · function

```
SMediaFrameworkTimecodeGenlockHeader::SLATE_BEGIN_ARGS(SMediaFrameworkTimecodeGenlockHeader)
```

AST · строки 15–19

```
16 Инициализирует — : _IsButton(false) , _ShowTimecode(true) , _ShowGenlock(true)
19 Пустое тело функции.
```

<a id="sym-455763"></a>

## SMediaFrameworkTimecodeGenlockHeader::SLATE_ARGUMENT

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockHeader.h, строка 20 · prototype

```
SMediaFrameworkTimecodeGenlockHeader::SLATE_ARGUMENT(bool,IsButton)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-455764"></a>

## SMediaFrameworkTimecodeGenlockHeader::GetTooltipText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockHeader.h, строка 31 · prototype

```
FText SMediaFrameworkTimecodeGenlockHeader::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455756)

Комментарий исходника

```
Gets the text to display in the tooltip for the widget
```

<a id="sym-455765"></a>

## SMediaFrameworkTimecodeGenlockHeader::GetTimecodeText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockHeader.h, строка 34 · prototype

```
FText SMediaFrameworkTimecodeGenlockHeader::GetTimecodeText() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455757)

Комментарий исходника

```
Gets the text to display for the timecode
```

<a id="sym-455766"></a>

## SMediaFrameworkTimecodeGenlockHeader::GetGenlockIcon

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockHeader.h, строка 37 · prototype

```
const FSlateBrush * SMediaFrameworkTimecodeGenlockHeader::GetGenlockIcon() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455758)

Комментарий исходника

```
Gets the icon to display for the genlock
```

<a id="sym-455767"></a>

## SMediaFrameworkTimecodeGenlockHeader::GetGenlockText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockHeader.h, строка 40 · prototype

```
FText SMediaFrameworkTimecodeGenlockHeader::GetGenlockText() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455759)

Комментарий исходника

```
Gets the text to display for the genlock
```

<a id="sym-455768"></a>

## SMediaFrameworkTimecodeGenlockHeader::OnButtonClicked

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockHeader.h, строка 43 · prototype

```
FReply SMediaFrameworkTimecodeGenlockHeader::OnButtonClicked()
```

[Разбор связанной реализации](symbols-0456.md#sym-455760)

Комментарий исходника

```
Raised when the toolbar button is clicked
```

<a id="sym-455769"></a>

## SMediaFrameworkTimecodeGenlockHeader::GetElementVisibility

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockHeader.h, строка 46 · prototype

```
EVisibility SMediaFrameworkTimecodeGenlockHeader::GetElementVisibility(bool bTimecode,bool bGenlock) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455761)

Комментарий исходника

```
Gets whether certain elements of the toolbar entry should be visible
```

<a id="sym-455770"></a>

## FMediaProfileTimecodeGenlockDetailsCustomization::CustomizeDetails

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockPanel.cpp, строка 28 · function

```
void FMediaProfileTimecodeGenlockDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 28–92

```
30 Вызывает DetailBuilder.HideCategory(TEXT("Inputs"))
31 Вызывает DetailBuilder.HideCategory(TEXT("Outputs"))
33 Объявляет — IDetailCategoryBuilder& TimecodeCategory = DetailBuilder.EditCategory(TEXT("Timecode Provider"));
35 Операция — TimecodeCategory.AddCustomRow(LOCTEXT("ShowTimecodeFilterString", "Show Timecode")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ShowTimecodeLabel", "Show Timecode in Toolbar")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .IsChecked_Lambda([]() { if (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>()) { return UserSettings->bShowTimecodeInEditorToolbar ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Checked; }) .OnCheckStateChanged_Lambda([](ECheckBoxState CheckBoxState) { if (UMediaProfileEditorUserSettings* UserSettings = GetMutableDefault<UMediaProfileEditorUserSettings>()) { UserSettings->bShowTimecodeInEditorToolbar = CheckBoxState == ECheckBoxState::Checked; } }) ]
63 Объявляет — IDetailCategoryBuilder& GenlockCategory = DetailBuilder.EditCategory(TEXT("Genlock"));
65 Операция — GenlockCategory.AddCustomRow(LOCTEXT("ShowGenlockFilterString", "Show Genlock")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ShowGenlockLabel", "Show Genlock in Toolbar")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .IsChecked_Lambda([]() { if (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>()) { return UserSettings->bShowGenlockInEditorToolbar ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } return ECheckBoxState::Checked; }) .OnCheckStateChanged_Lambda([](ECheckBoxState CheckBoxState) { if (UMediaProfileEditorUserSettings* UserSettings = GetMutableDefault<UMediaProfileEditorUserSettings>()) { UserSettings->bShowGenlockInEditorToolbar = CheckBoxState == ECheckBoxState::Checked; } }) ]
```

<a id="sym-455771"></a>

## FMediaProfileTimecodeGenlockDetailsCustomization::CustomizeDetails::__anonb50c12040102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockPanel.cpp, строка 46 · function

```
FMediaProfileTimecodeGenlockDetailsCustomization::CustomizeDetails::__anonb50c12040102()
```

Лямбда AST · строки 46–53

```
45 Захват лямбды — []
47 Если (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>())
49   Возвращает UserSettings->bShowTimecodeInEditorToolbar ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
52 Возвращает ECheckBoxState::Checked
```

<a id="sym-455772"></a>

## FMediaProfileTimecodeGenlockDetailsCustomization::CustomizeDetails::__anonb50c12040202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockPanel.cpp, строка 55 · function

```
FMediaProfileTimecodeGenlockDetailsCustomization::CustomizeDetails::__anonb50c12040202(ECheckBoxState CheckBoxState)
```

Лямбда AST · строки 55–60

```
54 Захват лямбды — []
56 Если (UMediaProfileEditorUserSettings* UserSettings = GetMutableDefault<UMediaProfileEditorUserSettings>())
58   Записывает в UserSettings->bShowTimecodeInEditorToolbar значение CheckBoxState == ECheckBoxState::Checked
```

<a id="sym-455773"></a>

## FMediaProfileTimecodeGenlockDetailsCustomization::CustomizeDetails::__anonb50c12040302

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockPanel.cpp, строка 76 · function

```
FMediaProfileTimecodeGenlockDetailsCustomization::CustomizeDetails::__anonb50c12040302()
```

Лямбда AST · строки 76–83

```
75 Захват лямбды — []
77 Если (const UMediaProfileEditorUserSettings* UserSettings = GetDefault<UMediaProfileEditorUserSettings>())
79   Возвращает UserSettings->bShowGenlockInEditorToolbar ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
82 Возвращает ECheckBoxState::Checked
```

<a id="sym-455774"></a>

## FMediaProfileTimecodeGenlockDetailsCustomization::CustomizeDetails::__anonb50c12040402

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockPanel.cpp, строка 85 · function

```
FMediaProfileTimecodeGenlockDetailsCustomization::CustomizeDetails::__anonb50c12040402(ECheckBoxState CheckBoxState)
```

Лямбда AST · строки 85–90

```
84 Захват лямбды — []
86 Если (UMediaProfileEditorUserSettings* UserSettings = GetMutableDefault<UMediaProfileEditorUserSettings>())
88   Записывает в UserSettings->bShowGenlockInEditorToolbar значение CheckBoxState == ECheckBoxState::Checked
```

<a id="sym-455775"></a>

## SMediaFrameworkTimecodeGenlockPanel::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockPanel.cpp, строка 95 · function

```
void SMediaFrameworkTimecodeGenlockPanel::Construct(const FArguments & InArgs)
```

AST · строки 95–172

```
97 Записывает в MediaProfile значение InArgs._MediaProfile
99 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
100 Объявляет — FDetailsViewArgs DetailsArgs;
101 Записывает в DetailsArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
102 Записывает в DetailsArgs.bCustomNameAreaLocation значение true
103 Записывает в DetailsArgs.bCustomFilterAreaLocation значение true
104 Записывает в DetailsArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
105 Записывает в DetailsArgs.bShowSectionSelector значение true
106 Записывает в DetailsArgs.NotifyHook значение this
108 Записывает в DetailsView значение PropertyModule.CreateDetailView(DetailsArgs)
110 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UMediaProfile::StaticClass(), FOnGetDetailCustomizationInstance::CreateLambda([this] { return MakeShared<FMediaProfileTimecodeGenlockDetailsCustomization>(); }))
115 Если (MediaProfile.IsValid())
117   Вызывает DetailsView->SetObject(MediaProfile.Get())
120 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SMediaFrameworkTimecodeGenlockHeader) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Orientation(EOrientation::Orient_Horizontal) .Thickness(2) ] +SVerticalBox::Slot() .AutoHeight() [ DetailsView->GetFilterAreaWidget().ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(6.0f) [ SNew(SPositiveActionButton) .Icon(FMediaFrameworkUtilitiesEditorStyle::Get().GetBrush("ToolbarIcon.Refresh")) .Text(LOCTEXT("RefreshButtonLabel", "Refresh Timecode/Genlock")) .ToolTipText(LOCTEXT("RefreshButtonTooltip", "Refreshes the currently active timecode/genlock to match the settings")) .Visibility_Lambda([this] { return MediaProfile.IsValid() ? EVisibility::Visible : EVisibility::Hidden; }) .OnClicked_Lambda([this] { constexpr bool bRefreshTimecode = true; constexpr bool bRefreshGenlock = true; RefreshTimecodeGenlock(bRefreshTimecode, bRefreshGenlock); return FReply::Handled(); }) ] +SVerticalBox::Slot() [ DetailsView.ToSharedRef() ] ]
```

<a id="sym-455776"></a>

## SMediaFrameworkTimecodeGenlockPanel::Construct::__anonb50c12040502

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockPanel.cpp, строка 111 · function

```
SMediaFrameworkTimecodeGenlockPanel::Construct::__anonb50c12040502
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [this]
112 Возвращает MakeShared<FMediaProfileTimecodeGenlockDetailsCustomization>()
```

<a id="sym-455777"></a>

## SMediaFrameworkTimecodeGenlockPanel::Construct::__anonb50c12040602

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockPanel.cpp, строка 154 · function

```
SMediaFrameworkTimecodeGenlockPanel::Construct::__anonb50c12040602
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [this]
155 Возвращает MediaProfile.IsValid() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-455778"></a>

## SMediaFrameworkTimecodeGenlockPanel::Construct::__anonb50c12040702

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockPanel.cpp, строка 158 · function

```
SMediaFrameworkTimecodeGenlockPanel::Construct::__anonb50c12040702
```

Лямбда AST · строки 158–164

```
157 Захват лямбды — [this]
159 Объявляет — constexpr bool bRefreshTimecode = true;
160 Объявляет — constexpr bool bRefreshGenlock = true;
161 Вызывает RefreshTimecodeGenlock(bRefreshTimecode, bRefreshGenlock)
163 Возвращает FReply::Handled()
```

<a id="sym-455779"></a>

## SMediaFrameworkTimecodeGenlockPanel::NotifyPostChange

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockPanel.cpp, строка 174 · function

```
void SMediaFrameworkTimecodeGenlockPanel::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FEditPropertyChain * PropertyThatChanged)
```

AST · строки 174–195

```
176 Объявляет — FProperty* HeadProperty = PropertyThatChanged->GetHead()->GetValue();
177 Если (!HeadProperty)
179   Завершает вызов без значения
182 Объявляет — bool bRefreshTimecode = false;
183 Если (HeadProperty->GetFName() == TEXT("TimecodeProvider") || HeadProperty->GetFName() == TEXT("bOverrideTimecodeProvider"))
185   Записывает в bRefreshTimecode значение true
188 Объявляет — bool bRefreshGenlock = false;
189 Если (HeadProperty->GetFName() == TEXT("CustomTimeStep") || HeadProperty->GetFName() == TEXT("bOverrideCustomTimeStep"))
191   Записывает в bRefreshGenlock значение true
194 Вызывает RefreshTimecodeGenlock(bRefreshTimecode, bRefreshGenlock)
```

<a id="sym-455780"></a>

## SMediaFrameworkTimecodeGenlockPanel::RefreshTimecodeGenlock

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockPanel.cpp, строка 197 · function

```
void SMediaFrameworkTimecodeGenlockPanel::RefreshTimecodeGenlock(bool bRefreshTimecode,bool bRefreshGenlock)
```

AST · строки 197–214

```
199 Объявляет — TStrongObjectPtr<UMediaProfile> PinnedMediaProfile = MediaProfile.Pin();
200 Если (!PinnedMediaProfile.IsValid())
202   Завершает вызов без значения
205 Если (bRefreshTimecode)
207   Вызывает PinnedMediaProfile->ApplyTimecodeProvider()
210 Если (bRefreshGenlock)
212   Вызывает PinnedMediaProfile->ApplyCustomTimeStep()
```

<a id="sym-455781"></a>

## SMediaFrameworkTimecodeGenlockPanel::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockPanel.h, строка 18 · function

```
SMediaFrameworkTimecodeGenlockPanel::SLATE_BEGIN_ARGS(SMediaFrameworkTimecodeGenlockPanel)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-455782"></a>

## SMediaFrameworkTimecodeGenlockPanel::SLATE_ARGUMENT

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockPanel.h, строка 19 · prototype

```
SMediaFrameworkTimecodeGenlockPanel::SLATE_ARGUMENT(TWeakObjectPtr<UMediaProfile>,MediaProfile)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-455783"></a>

## SMediaFrameworkTimecodeGenlockPanel::NotifyPostChange

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockPanel.h, строка 25 · prototype

```
void SMediaFrameworkTimecodeGenlockPanel::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FEditPropertyChain * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0456.md#sym-455779)

Комментарий исходника

```
~ Begin FNotifyHook Interface
```

<a id="sym-455784"></a>

## SMediaFrameworkTimecodeGenlockPanel::RefreshTimecodeGenlock

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/UI/SMediaFrameworkTimecodeGenlockPanel.h, строка 30 · prototype

```
void SMediaFrameworkTimecodeGenlockPanel::RefreshTimecodeGenlock(bool bRefreshTimecode,bool bRefreshGenlock)
```

[Разбор связанной реализации](symbols-0456.md#sym-455780)

Комментарий исходника

```
Refreshes the timecode and genlock to match the settings in the current media profile
```

<a id="sym-455785"></a>

## MediaFrameworkVideoInputUtils::CreateMediaFrameworkVideoInputTab

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 32 · function

```
TSharedRef<SDockTab> MediaFrameworkVideoInputUtils::CreateMediaFrameworkVideoInputTab(const FSpawnTabArgs & Args)
```

AST · строки 32–39

```
34 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SMediaFrameworkVideoInput) ]
```

<a id="sym-455786"></a>

## MediaFrameworkVideoInputUtils::GetVideoInputSettings

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 41 · function

```
UMediaFrameworkVideoInputSettings * MediaFrameworkVideoInputUtils::GetVideoInputSettings()
```

AST · строки 41–44

```
43 Возвращает GetMutableDefault<UMediaFrameworkVideoInputSettings>()
```

<a id="sym-455787"></a>

## MediaFrameworkVideoInputUtils::AreSettingsDependentOn

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 50 · function

```
bool MediaFrameworkVideoInputUtils::AreSettingsDependentOn(const TArray<UObject * > & Objects)
```

AST · строки 50–98

```
52 Объявляет — UMediaFrameworkVideoInputSettings* UserSettings = GetVideoInputSettings();
54 Перебор — for (TSoftObjectPtr<UMediaBundle>& SoftMediaBundlePtr : UserSettings->MediaBundles)
56   Объявляет — bool bSettingDependantOnObject = true;
58   Объявляет — UMediaBundle* MediaBundle = SoftMediaBundlePtr.LoadSynchronous();
59   Если (MediaBundle && !Objects.Contains(MediaBundle) && !Objects.Contains(MediaBundle->GetMediaPlayer()) && !Objects.Contains(MediaBundle->GetMediaTexture()) && !Objects.Contains(MediaBundle->GetMediaSource()))
65     Записывает в bSettingDependantOnObject значение false
68   Если (bSettingDependantOnObject)
70     Возвращает true
73 Перебор — for (const FMediaFrameworkVideoInputSourceSettings& Media : UserSettings->MediaSources)
75   Объявляет — bool bSettingDependantOnObject = true;
77   Объявляет — UMediaSource* MediaSource = Media.MediaSource.LoadSynchronous();
78   Если (MediaSource && !Objects.Contains(MediaSource))
80     Записывает в bSettingDependantOnObject значение false
83   Объявляет — UMediaTexture* MediaTexture = Media.MediaTexture.LoadSynchronous();
84   Если (MediaTexture && !Objects.Contains(MediaTexture) && !Objects.Contains(MediaTexture->GetMediaPlayer()))
88     Записывает в bSettingDependantOnObject значение false
91   Если (bSettingDependantOnObject)
93     Возвращает true
97 Возвращает false
```

<a id="sym-455788"></a>

## MediaFrameworkVideoInputUtils::SVideoInputDisplayVerticalBox::~SVideoInputDisplayVerticalBox

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 108 · function

```
MediaFrameworkVideoInputUtils::SVideoInputDisplayVerticalBox::~SVideoInputDisplayVerticalBox()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает Empty()
```

<a id="sym-455789"></a>

## MediaFrameworkVideoInputUtils::SVideoInputDisplayVerticalBox::DisplayVideoInput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 113 · function

```
void MediaFrameworkVideoInputUtils::SVideoInputDisplayVerticalBox::DisplayVideoInput(UMediaBundle * InMediaBundle)
```

AST · строки 113–122

```
115 Вызывает check(InMediaBundle)
117 Объявляет — TSharedRef<SMediaFrameworkVideoInputDisplay> VideoInputDisplay = SNew(SMediaFrameworkVideoInputMediaBundleDisplay) .MediaBundle(MakeWeakObjectPtr(InMediaBundle));
121 Вызывает Add(VideoInputDisplay)
```

<a id="sym-455790"></a>

## MediaFrameworkVideoInputUtils::SVideoInputDisplayVerticalBox::DisplayVideoInput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 124 · function

```
void MediaFrameworkVideoInputUtils::SVideoInputDisplayVerticalBox::DisplayVideoInput(UMediaSource * InMediaSource,UMediaTexture * InMediaTexture)
```

AST · строки 124–134

```
126 Вызывает check(InMediaSource)
128 Объявляет — TSharedRef<SMediaFrameworkVideoInputDisplay> VideoInputDisplay = SNew(SMediaFrameworkVideoInputMediaSourceDisplay) .MediaSource(MakeWeakObjectPtr(InMediaSource)) .MediaTexture(MakeWeakObjectPtr(InMediaTexture));
133 Вызывает Add(VideoInputDisplay)
```

<a id="sym-455791"></a>

## MediaFrameworkVideoInputUtils::SVideoInputDisplayVerticalBox::Empty

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 136 · function

```
void MediaFrameworkVideoInputUtils::SVideoInputDisplayVerticalBox::Empty()
```

AST · строки 136–144

```
139 Перебор — for (const TSharedRef<SMediaFrameworkVideoInputDisplay>& VideoInputDisplay : VideoInputDisplays)
141   Вызывает RemoveSlot(VideoInputDisplay)
143 Вызывает VideoInputDisplays.Empty()
```

<a id="sym-455792"></a>

## MediaFrameworkVideoInputUtils::SVideoInputDisplayVerticalBox::Add

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 147 · function

```
void MediaFrameworkVideoInputUtils::SVideoInputDisplayVerticalBox::Add(TSharedRef<SMediaFrameworkVideoInputDisplay> & InVideoInputViewport)
```

AST · строки 147–156

```
149 Операция — AddSlot() .Padding(0.f, PaddingTopForViewportBox, 0.f, 0.f) [ InVideoInputViewport ]
155 Вызывает VideoInputDisplays.Add(InVideoInputViewport)
```

<a id="sym-455793"></a>

## SMediaFrameworkVideoInput::RegisterNomadTabSpawner

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 165 · function

```
void SMediaFrameworkVideoInput::RegisterNomadTabSpawner(TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

AST · строки 165–188

```
167 Объявляет — auto RegisterTabSpawner = [InWorkspaceItem]() { FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(MediaFrameworkVideoInputUtils::LevelEditorModuleName); TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager(); LevelEditorTabManager->RegisterTabSpawner(MediaFrameworkVideoInputUtils::MediaFrameworkUtilitiesApp, FOnSpawnTab::CreateStatic(&MediaFrameworkVideoInputUtils::CreateMediaFrameworkVideoInputTab)) .SetDisplayName(LOCTEXT("TabTitle", "Media Playback")) .SetTooltipText(LOCTEXT("TabTooltipText", "Tool to open diverse video sources.")) .SetGroup(InWorkspaceItem) .SetIcon(FSlateIcon(FMediaFrameworkUtilitiesEditorStyle::GetStyleSetName(), "TabIcons.VideoInput.Small")); };
179 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(MediaFrameworkVideoInputUtils::LevelEditorModuleName);
180 Если (LevelEditorModule.GetLevelEditorTabManager())
182   Вызывает RegisterTabSpawner()
184 Иначе
186   Записывает в LevelEditorTabManagerChangedHandle значение LevelEditorModule.OnTabManagerChanged().AddLambda(RegisterTabSpawner)
```

<a id="sym-455794"></a>

## SMediaFrameworkVideoInput::RegisterNomadTabSpawner::__anon797ec02e0102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 168 · function

```
SMediaFrameworkVideoInput::RegisterNomadTabSpawner::__anon797ec02e0102()
```

Лямбда AST · строки 168–177

```
167 Захват лямбды — [InWorkspaceItem]
169 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(MediaFrameworkVideoInputUtils::LevelEditorModuleName);
170 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
172 Вызывает LevelEditorTabManager->RegisterTabSpawner(MediaFrameworkVideoInputUtils::MediaFrameworkUtilitiesApp, FOnSpawnTab::CreateStatic(&MediaFrameworkVideoInputUtils::CreateMediaFrameworkVideoInputTab)) .SetDisplayName(LOCTEXT("TabTitle", "Media Playback")) .SetTooltipText(LOCTEXT("TabTooltipText", "Tool to open diverse video sources.")) .SetGroup(InWorkspaceItem) .SetIcon(FSlateIcon(FMediaFrameworkUtilitiesEditorStyle::GetStyleSetName(), "TabIcons.VideoInput.Small"))
```

<a id="sym-455795"></a>

## SMediaFrameworkVideoInput::UnregisterNomadTabSpawner

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 190 · function

```
void SMediaFrameworkVideoInput::UnregisterNomadTabSpawner()
```

AST · строки 190–207

```
192 Если (FSlateApplication::IsInitialized() && FModuleManager::Get().IsModuleLoaded(MediaFrameworkVideoInputUtils::LevelEditorModuleName))
194   Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(MediaFrameworkVideoInputUtils::LevelEditorModuleName);
195   Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager;
196   Если (LevelEditorModule)
198     Записывает в LevelEditorTabManager значение LevelEditorModule->GetLevelEditorTabManager()
199     Вызывает LevelEditorModule->OnTabManagerChanged().Remove(LevelEditorTabManagerChangedHandle)
202   Если (LevelEditorTabManager.IsValid())
204     Вызывает LevelEditorTabManager->UnregisterTabSpawner(MediaFrameworkVideoInputUtils::MediaFrameworkUtilitiesApp)
```

<a id="sym-455796"></a>

## SMediaFrameworkVideoInput::~SMediaFrameworkVideoInput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 209 · function

```
SMediaFrameworkVideoInput::~SMediaFrameworkVideoInput()
```

AST · строки 209–215

```
211 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
212 Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.RemoveAll(this)
213 Вызывает FEditorDelegates::OnAssetsPreDelete.RemoveAll(this)
214 Вызывает Stop()
```

<a id="sym-455797"></a>

## SMediaFrameworkVideoInput::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 218 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMediaFrameworkVideoInput::Construct(const FArguments & InArgs)
```

AST · строки 218–284

```
220 Записывает в bIsPlaying значение false
222 Вызывает FEditorDelegates::OnAssetsPreDelete.AddRaw(this, &SMediaFrameworkVideoInput::OnAssetsPreDelete)
223 Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.AddRaw(this, &SMediaFrameworkVideoInput::OnObjectPreEditChange)
224 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &SMediaFrameworkVideoInput::OnObjectPostEditChange)
226 Объявляет — UMediaFrameworkVideoInputSettings* UserSettings = MediaFrameworkVideoInputUtils::GetVideoInputSettings();
228 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
229 Объявляет — FDetailsViewArgs DetailsViewArgs;
230 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
231 Записывает в DetailsViewArgs.bLockable значение false
232 Записывает в DetailsViewArgs.bAllowSearch значение false
233 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение false
234 Записывает в DetailsViewArgs.bShowOptions значение false
235 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
236 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
237 Записывает в DetailsViewArgs.ViewIdentifier значение "MediaFrameworkUtilitites"
238 Записывает в DetailView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
239 Вызывает DetailView->SetObject(UserSettings)
242 Записывает в VideosViewport значение SNew(MediaFrameworkVideoInputUtils::SVideoInputDisplayVerticalBox)
244 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(2.f)) [ MakeToolBar() ] + SVerticalBox::Slot() .FillHeight(1.f) .Padding(FMargin(2.f)) [ SAssignNew(Splitter, SSplitter) .Orientation(MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bIsVerticalSplitterOrientation ? EOrientation::Orient_Vertical : EOrientation::Orient_Horizontal) + SSplitter::Slot() [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .IsEnabled_Lambda([this]() { return !IsPlaying(); }) [ DetailView.ToSharedRef() ] ] + SSplitter::Slot() [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SScrollBox) + SScrollBox::Slot() [ VideosViewport.ToSharedRef() ] ] ] ] ]
```

<a id="sym-455798"></a>

## SMediaFrameworkVideoInput::Construct::__anon797ec02e0202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 264 · function

```
SMediaFrameworkVideoInput::Construct::__anon797ec02e0202()
```

Лямбда AST · строки 264–264

```
264 Захват лямбды — [this]
264 Возвращает !IsPlaying()
```

<a id="sym-455799"></a>

## SMediaFrameworkVideoInput::MakeToolBar

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 287 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<class SWidget> SMediaFrameworkVideoInput::MakeToolBar()
```

AST · строки 287–355

```
289 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(TSharedPtr<FUICommandList>(), FMultiBoxCustomization::None);
290 Вызывает ToolBarBuilder.BeginSection(TEXT("Player"))
292 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([this] { Play(); }), FCanExecuteAction::CreateLambda([this] { return CanPlay() && !bIsPlaying; })), NAME_None, LOCTEXT("Play_Label", "Play"), LOCTEXT("Play_ToolTip", "Open the video feeds"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Play") )
308 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateLambda([this] { Stop(); }), FCanExecuteAction::CreateLambda([this] { return bIsPlaying; }) ), NAME_None, LOCTEXT("Stop_Label", "Stop"), LOCTEXT("Stop_ToolTip", "Stop playing the video feeds"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Stop") )
325 Вызывает ToolBarBuilder.EndSection()
328 Объявляет — FSlimHorizontalToolBarBuilder RightToolBarBuilder(TSharedPtr<FUICommandList>(), FMultiBoxCustomization::None);
329 Вызывает RightToolBarBuilder.BeginSection("Options")
331 Объявляет — FUIAction OpenSettingsMenuAction;
332 Записывает в OpenSettingsMenuAction.CanExecuteAction значение FCanExecuteAction::CreateLambda([this] { return !bIsPlaying; })
334 Вызывает RightToolBarBuilder.AddComboButton( OpenSettingsMenuAction, FOnGetContent::CreateRaw(this, &SMediaFrameworkVideoInput::CreateSettingsMenu), LOCTEXT("Settings_Label", "Settings"), LOCTEXT("Settings_ToolTip", "Settings"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Settings") )
342 Вызывает RightToolBarBuilder.EndSection()
344 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() [ ToolBarBuilder.MakeWidget() ] +SHorizontalBox::Slot() .AutoWidth() [ RightToolBarBuilder.MakeWidget() ]
```

<a id="sym-455800"></a>

## SMediaFrameworkVideoInput::MakeToolBar::__anon797ec02e0302

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 295 · function

```
SMediaFrameworkVideoInput::MakeToolBar::__anon797ec02e0302
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — [this]
296 Вызывает Play()
```

<a id="sym-455801"></a>

## SMediaFrameworkVideoInput::MakeToolBar::__anon797ec02e0402

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 299 · function

```
SMediaFrameworkVideoInput::MakeToolBar::__anon797ec02e0402
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — [this]
300 Возвращает CanPlay() && !bIsPlaying
```

<a id="sym-455802"></a>

## SMediaFrameworkVideoInput::MakeToolBar::__anon797ec02e0502

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 311 · function

```
SMediaFrameworkVideoInput::MakeToolBar::__anon797ec02e0502
```

Лямбда AST · строки 311–313

```
310 Захват лямбды — [this]
312 Вызывает Stop()
```

<a id="sym-455803"></a>

## SMediaFrameworkVideoInput::MakeToolBar::__anon797ec02e0602

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 315 · function

```
SMediaFrameworkVideoInput::MakeToolBar::__anon797ec02e0602
```

Лямбда AST · строки 315–317

```
314 Захват лямбды — [this]
316 Возвращает bIsPlaying
```

<a id="sym-455804"></a>

## SMediaFrameworkVideoInput::MakeToolBar::__anon797ec02e0702

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 332 · function

```
SMediaFrameworkVideoInput::MakeToolBar::__anon797ec02e0702
```

Лямбда AST · строки 332–332

```
332 Захват лямбды — [this]
332 Возвращает !bIsPlaying
```

<a id="sym-455805"></a>

## SMediaFrameworkVideoInput::CanPlay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 358 · function

```
bool SMediaFrameworkVideoInput::CanPlay() const
```

AST · строки 358–385

```
360 Объявляет — const UMediaFrameworkVideoInputSettings* UserSettings = MediaFrameworkVideoInputUtils::GetVideoInputSettings();
361 Объявляет — bool bCanPlay = (UserSettings->MediaBundles.Num() || UserSettings->MediaSources.Num()) && !bIsPlaying;
363 Если (bCanPlay)
366   Перебор — for (const TSoftObjectPtr<UMediaBundle>& SoftMediaBundlePtr : UserSettings->MediaBundles)
368     Записывает в bCanPlay значение SoftMediaBundlePtr.LoadSynchronous() != nullptr
369     Если (!bCanPlay)
371       Возвращает bCanPlay
374   Перебор — for (const FMediaFrameworkVideoInputSourceSettings& Media : UserSettings->MediaSources)
376     Записывает в bCanPlay значение Media.MediaSource.LoadSynchronous() != nullptr && Media.MediaTexture.LoadSynchronous() != nullptr
377     Если (!bCanPlay)
379       Возвращает bCanPlay
384 Возвращает bCanPlay
```

<a id="sym-455806"></a>

## SMediaFrameworkVideoInput::Play

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 387 · function

```
void SMediaFrameworkVideoInput::Play()
```

AST · строки 387–421

```
389 Объявляет — bool bCanPlay = !bIsPlaying;
391 Если (bCanPlay)
393   Записывает в bCanPlay значение CanPlay()
396 Если (bCanPlay)
398   Объявляет — UMediaFrameworkVideoInputSettings* UserSettings = MediaFrameworkVideoInputUtils::GetVideoInputSettings();
400   Перебор — for (TSoftObjectPtr<UMediaBundle>& SoftMediaBundlePtr : UserSettings->MediaBundles)
402     Объявляет — UMediaBundle* MediaBundle = SoftMediaBundlePtr.LoadSynchronous();
403     Если (MediaBundle)
405       Вызывает VideosViewport->DisplayVideoInput(MediaBundle)
409   Перебор — for (const FMediaFrameworkVideoInputSourceSettings& Media : UserSettings->MediaSources)
411     Объявляет — UMediaSource* MediaSource = Media.MediaSource.LoadSynchronous();
412     Объявляет — UMediaTexture* MediaTexture = Media.MediaTexture.LoadSynchronous();
413     Если (MediaSource && MediaTexture)
415       Вызывает VideosViewport->DisplayVideoInput(MediaSource, MediaTexture)
419   Записывает в bIsPlaying значение true
```

<a id="sym-455807"></a>

## SMediaFrameworkVideoInput::Stop

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 423 · function

```
void SMediaFrameworkVideoInput::Stop()
```

AST · строки 423–430

```
425 Если (bIsPlaying)
427   Вызывает VideosViewport->Empty()
428   Записывает в bIsPlaying значение false
```

<a id="sym-455808"></a>

## SMediaFrameworkVideoInput::CreateSettingsMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 432 · function

```
TSharedRef<SWidget> SMediaFrameworkVideoInput::CreateSettingsMenu()
```

AST · строки 432–504

```
434 Объявляет — FMenuBuilder SettingsMenuBuilder(true, nullptr);
437 Вызывает SettingsMenuBuilder.AddMenuEntry( LOCTEXT("AutoBundleRestart_Label", "Auto re-open Media Bundle"), LOCTEXT("AutoBundleRestart_Tooltip", "When a Media Bundle close by error, re-open it if the option is not enabled on the Bundle."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bReopenMediaBundles = !MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bReopenMediaBundles; MediaFrameworkVideoInputUtils::GetVideoInputSettings()->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this] { return MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bReopenMediaBundles; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
457 Вызывает SettingsMenuBuilder.AddMenuEntry( LOCTEXT("AutoSourceRestart_Label", "Auto re-open Media Source"), LOCTEXT("AutoSourceRestart_Tooltip", "When a Media Source close by error, re-open it."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bReopenMediaSources = !MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bReopenMediaSources; MediaFrameworkVideoInputUtils::GetVideoInputSettings()->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this] { return MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bReopenMediaSources; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
478 Вызывает SettingsMenuBuilder.AddMenuSeparator()
481 Вызывает SettingsMenuBuilder.AddMenuEntry( LOCTEXT("SplitterOrientation_Label", "Vertical Split"), LOCTEXT("SplitterOrientation_Tooltip", "Split the sources vertically or horizontally."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bIsVerticalSplitterOrientation = !MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bIsVerticalSplitterOrientation; Splitter->SetOrientation(MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bIsVerticalSplitterOrientation ? EOrientation::Orient_Vertical : EOrientation::Orient_Horizontal); MediaFrameworkVideoInputUtils::GetVideoInputSettings()->SaveConfig(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this] { return MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bIsVerticalSplitterOrientation; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
503 Возвращает SettingsMenuBuilder.MakeWidget()
```

<a id="sym-455809"></a>

## SMediaFrameworkVideoInput::CreateSettingsMenu::__anon797ec02e0802

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 443 · function

```
SMediaFrameworkVideoInput::CreateSettingsMenu::__anon797ec02e0802
```

Лямбда AST · строки 443–446

```
442 Захват лямбды — [this]
444 Записывает в MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bReopenMediaBundles значение !MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bReopenMediaBundles
445 Вызывает MediaFrameworkVideoInputUtils::GetVideoInputSettings()->SaveConfig()
```

<a id="sym-455810"></a>

## SMediaFrameworkVideoInput::CreateSettingsMenu::__anon797ec02e0902

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 449 · function

```
SMediaFrameworkVideoInput::CreateSettingsMenu::__anon797ec02e0902
```

Лямбда AST · строки 449–451

```
448 Захват лямбды — [this]
450 Возвращает MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bReopenMediaBundles
```

<a id="sym-455811"></a>

## SMediaFrameworkVideoInput::CreateSettingsMenu::__anon797ec02e0a02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 463 · function

```
SMediaFrameworkVideoInput::CreateSettingsMenu::__anon797ec02e0a02
```

Лямбда AST · строки 463–466

```
462 Захват лямбды — [this]
464 Записывает в MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bReopenMediaSources значение !MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bReopenMediaSources
465 Вызывает MediaFrameworkVideoInputUtils::GetVideoInputSettings()->SaveConfig()
```

<a id="sym-455812"></a>

## SMediaFrameworkVideoInput::CreateSettingsMenu::__anon797ec02e0b02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 469 · function

```
SMediaFrameworkVideoInput::CreateSettingsMenu::__anon797ec02e0b02
```

Лямбда AST · строки 469–471

```
468 Захват лямбды — [this]
470 Возвращает MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bReopenMediaSources
```

<a id="sym-455813"></a>

## SMediaFrameworkVideoInput::CreateSettingsMenu::__anon797ec02e0c02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 487 · function

```
SMediaFrameworkVideoInput::CreateSettingsMenu::__anon797ec02e0c02
```

Лямбда AST · строки 487–491

```
486 Захват лямбды — [this]
488 Записывает в MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bIsVerticalSplitterOrientation значение !MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bIsVerticalSplitterOrientation
489 Вызывает Splitter->SetOrientation(MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bIsVerticalSplitterOrientation ? EOrientation::Orient_Vertical : EOrientation::Orient_Horizontal)
490 Вызывает MediaFrameworkVideoInputUtils::GetVideoInputSettings()->SaveConfig()
```

<a id="sym-455814"></a>

## SMediaFrameworkVideoInput::CreateSettingsMenu::__anon797ec02e0d02

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 494 · function

```
SMediaFrameworkVideoInput::CreateSettingsMenu::__anon797ec02e0d02
```

Лямбда AST · строки 494–496

```
493 Захват лямбды — [this]
495 Возвращает MediaFrameworkVideoInputUtils::GetVideoInputSettings()->bIsVerticalSplitterOrientation
```

<a id="sym-455815"></a>

## SMediaFrameworkVideoInput::OnAssetsPreDelete

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 506 · function

```
void SMediaFrameworkVideoInput::OnAssetsPreDelete(const TArray<UObject * > & Objects)
```

AST · строки 506–522

```
508 Объявляет — bool bCheck = false;
509 Перебор — for (UObject* Object : Objects)
511   Если (Cast<UMediaBundle>(Object) || Cast<UMediaPlayer>(Object) || Cast<UMediaSource>(Object) || Cast<UMediaTexture>(Object) || Cast<UMediaPlayer>(Object))
513     Записывает в bCheck значение true
514     Выходит из ближайшего цикла или switch — break;
518 Если (bCheck && MediaFrameworkVideoInputUtils::AreSettingsDependentOn(Objects))
520   Вызывает Stop()
```

<a id="sym-455816"></a>

## SMediaFrameworkVideoInput::OnObjectPreEditChange

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 524 · function

```
void SMediaFrameworkVideoInput::OnObjectPreEditChange(UObject * Object,const FEditPropertyChain & PropertyChain)
```

AST · строки 524–531

```
526 Объявляет — UMediaFrameworkVideoInputSettings* UserSettings = MediaFrameworkVideoInputUtils::GetVideoInputSettings();
527 Если (Object == UserSettings)
529   Вызывает Stop()
```

<a id="sym-455817"></a>

## SMediaFrameworkVideoInput::OnObjectPostEditChange

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.cpp, строка 533 · function

```
void SMediaFrameworkVideoInput::OnObjectPostEditChange(UObject * Object,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 533–540

```
535 Объявляет — UMediaFrameworkVideoInputSettings* UserSettings = MediaFrameworkVideoInputUtils::GetVideoInputSettings();
536 Если (UserSettings == Object)
538   Вызывает Object->SaveConfig()
```

<a id="sym-455818"></a>

## SMediaFrameworkVideoInput::RegisterNomadTabSpawner

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.h, строка 28 · prototype

```
void SMediaFrameworkVideoInput::RegisterNomadTabSpawner(TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

[Разбор связанной реализации](symbols-0456.md#sym-455793)

<a id="sym-455819"></a>

## SMediaFrameworkVideoInput::UnregisterNomadTabSpawner

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.h, строка 29 · prototype

```
void SMediaFrameworkVideoInput::UnregisterNomadTabSpawner()
```

[Разбор связанной реализации](symbols-0456.md#sym-455795)

<a id="sym-455820"></a>

## SMediaFrameworkVideoInput::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.h, строка 32 · function

```
SMediaFrameworkVideoInput::SLATE_BEGIN_ARGS(SMediaFrameworkVideoInput)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-455821"></a>

## SMediaFrameworkVideoInput::~SMediaFrameworkVideoInput

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.h, строка 35 · prototype

```
SLATE_END_ARGS () SMediaFrameworkVideoInput::~SMediaFrameworkVideoInput()
```

Реализация для этой записи пока не установлена.

<a id="sym-455822"></a>

## SMediaFrameworkVideoInput::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.h, строка 37 · prototype

```
void SMediaFrameworkVideoInput::Construct(const FArguments & InArgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-455823"></a>

## SMediaFrameworkVideoInput::IsPlaying

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.h, строка 42 · function

```
bool SMediaFrameworkVideoInput::IsPlaying() const
```

AST · строки 42–42

```
42 Возвращает bIsPlaying
```

<a id="sym-455824"></a>

## SMediaFrameworkVideoInput::MakeToolBar

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.h, строка 45 · prototype

```
TSharedRef<class SWidget> SMediaFrameworkVideoInput::MakeToolBar()
```

Реализация для этой записи пока не установлена.

<a id="sym-455825"></a>

## SMediaFrameworkVideoInput::CanPlay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.h, строка 50 · prototype

```
bool SMediaFrameworkVideoInput::CanPlay() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455805)

Комментарий исходника

```
Determinate if the video input player can play it's video sources
```

<a id="sym-455826"></a>

## SMediaFrameworkVideoInput::Play

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.h, строка 55 · prototype

```
void SMediaFrameworkVideoInput::Play()
```

[Разбор связанной реализации](symbols-0456.md#sym-455806)

Комментарий исходника

```
If it can, start playing and displaying the video sources
```

<a id="sym-455827"></a>

## SMediaFrameworkVideoInput::Stop

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.h, строка 60 · prototype

```
void SMediaFrameworkVideoInput::Stop()
```

[Разбор связанной реализации](symbols-0456.md#sym-455807)

Комментарий исходника

```
Stop playing and displaying the video sources
```

<a id="sym-455828"></a>

## SMediaFrameworkVideoInput::CreateSettingsMenu

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.h, строка 65 · prototype

```
TSharedRef<SWidget> SMediaFrameworkVideoInput::CreateSettingsMenu()
```

[Разбор связанной реализации](symbols-0456.md#sym-455808)

Комментарий исходника

```
Create the settings menu
```

<a id="sym-455829"></a>

## SMediaFrameworkVideoInput::OnAssetsPreDelete

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.h, строка 67 · prototype

```
void SMediaFrameworkVideoInput::OnAssetsPreDelete(const TArray<UObject * > & Objects)
```

[Разбор связанной реализации](symbols-0456.md#sym-455815)

<a id="sym-455830"></a>

## SMediaFrameworkVideoInput::OnObjectPreEditChange

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.h, строка 68 · prototype

```
void SMediaFrameworkVideoInput::OnObjectPreEditChange(UObject * Object,const FEditPropertyChain & PropertyChain)
```

[Разбор связанной реализации](symbols-0456.md#sym-455816)

<a id="sym-455831"></a>

## SMediaFrameworkVideoInput::OnObjectPostEditChange

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInput.h, строка 69 · prototype

```
void SMediaFrameworkVideoInput::OnObjectPostEditChange(UObject * Object,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0456.md#sym-455817)

<a id="sym-455832"></a>

## VideoInputDisplayUtilities::CalculateWitdhForDisplay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 36 · function

```
float VideoInputDisplayUtilities::CalculateWitdhForDisplay(UMediaTexture * PreviewTextutre)
```

AST · строки 36–43

```
38 Если (PreviewTextutre)
40   Возвращает VideoPreviewDesiredSizeY * PreviewTextutre->GetAspectRatio()
42 Возвращает VideoPreviewDesiredSizeY
```

<a id="sym-455833"></a>

## VideoInputDisplayUtilities::ConstructDefaultVideoDisplay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 45 · function

```
TSharedRef<SWidget> VideoInputDisplayUtilities::ConstructDefaultVideoDisplay()
```

AST · строки 45–55

```
47 Возвращает SNew(SBox) .HeightOverride(VideoPreviewDesiredSizeY) .WidthOverride(VideoPreviewDesiredSizeY) [ SNew(SImage) .Image(FAppStyle::GetDefaultBrush()) ]
```

<a id="sym-455834"></a>

## UMediaFrameworkVideoInputDisplayCallback::OnMediaClosed

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 61 · function

```
void UMediaFrameworkVideoInputDisplayCallback::OnMediaClosed()
```

AST · строки 61–68

```
63 Объявляет — TSharedPtr<SMediaFrameworkVideoInputDisplay> OwnerPtr = Owner.Pin();
64 Если (OwnerPtr.IsValid())
66   Вызывает OwnerPtr->OnMediaClosed()
```

<a id="sym-455835"></a>

## SMediaFrameworkVideoInputDisplay::SMediaFrameworkVideoInputDisplay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 73 · function

```
SMediaFrameworkVideoInputDisplay::SMediaFrameworkVideoInputDisplay()
```

AST · строки 73–78

```
74 Инициализирует — : Collector(this) , Material(nullptr) , MediaPlayerCallback(nullptr) , MaterialBrush(nullptr)
78 Пустое тело функции.
```

<a id="sym-455836"></a>

## SMediaFrameworkVideoInputDisplay::~SMediaFrameworkVideoInputDisplay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 80 · function

```
SMediaFrameworkVideoInputDisplay::~SMediaFrameworkVideoInputDisplay()
```

AST · строки 80–91

```
82 Если (MediaPlayerCallback)
84   Вызывает MediaPlayerCallback->MarkAsGarbage()
87 Если (GEditor && RestartPlayerTimerHandle.IsValid())
89   Вызывает GEditor->GetTimerManager()->ClearTimer(RestartPlayerTimerHandle)
```

<a id="sym-455837"></a>

## SMediaFrameworkVideoInputDisplay::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 93 · function

```
void SMediaFrameworkVideoInputDisplay::Construct(const FString & SourceName)
```

AST · строки 93–119

```
95 Операция — ChildSlot [ SNew(SBorder) .Padding(VideoInputDisplayUtilities::PaddingTop) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ ConstructVideoStateDisplay(SourceName) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Center) [ ConstructVideoDisplay() ] ] ] ]
```

<a id="sym-455838"></a>

## SMediaFrameworkVideoInputDisplay::AddReferencedObjects

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 121 · function

```
void SMediaFrameworkVideoInputDisplay::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 121–125

```
123 Вызывает InCollector.AddReferencedObject(Material)
124 Вызывает InCollector.AddReferencedObject(MediaPlayerCallback)
```

<a id="sym-455839"></a>

## SMediaFrameworkVideoInputDisplay::ConstructVideoStateDisplay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 127 · function

```
TSharedRef<SWidget> SMediaFrameworkVideoInputDisplay::ConstructVideoStateDisplay(const FString & SourceName)
```

AST · строки 127–150

```
129 Объявляет — const FMargin SourceTextPadding(6.f, 2.f, 0.f, 2.f);
131 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(this, &SMediaFrameworkVideoInputDisplay::HandleSourceStateText) .ColorAndOpacity(this, &SMediaFrameworkVideoInputDisplay::HandleSourceStateColorAndOpacity) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(SourceTextPadding) [ SNew(STextBlock) .Font(FCoreStyle::Get().GetFontStyle(TEXT("NormalText"))) .Text(FText::FromString(SourceName)) ]
```

<a id="sym-455840"></a>

## SMediaFrameworkVideoInputDisplay::AttachCallback

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 152 · function

```
void SMediaFrameworkVideoInputDisplay::AttachCallback()
```

AST · строки 152–163

```
154 Объявляет — UMediaPlayer* MediaPlayer = GetMediaPlayer();
155 Если (MediaPlayer)
157   Записывает в MediaPlayerCallback значение NewObject<UMediaFrameworkVideoInputDisplayCallback>()
158   Объявляет — TSharedRef<SMediaFrameworkVideoInputDisplay> SharedRef = StaticCastSharedRef<SMediaFrameworkVideoInputDisplay>(AsShared());
159   Записывает в MediaPlayerCallback->Owner значение StaticCastSharedRef<SMediaFrameworkVideoInputDisplay>(AsShared())
161   Вызывает MediaPlayer->OnMediaClosed.AddUniqueDynamic(MediaPlayerCallback, &UMediaFrameworkVideoInputDisplayCallback::OnMediaClosed)
```

<a id="sym-455841"></a>

## SMediaFrameworkVideoInputDisplay::DetachCallback

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 165 · function

```
void SMediaFrameworkVideoInputDisplay::DetachCallback()
```

AST · строки 165–173

```
167 Объявляет — UMediaPlayer* MediaPlayer = GetMediaPlayer();
168 Если (MediaPlayer && MediaPlayerCallback)
170   Вызывает MediaPlayer->OnMediaClosed.RemoveAll(MediaPlayerCallback)
172 Записывает в MediaPlayerCallback значение nullptr
```

<a id="sym-455842"></a>

## SMediaFrameworkVideoInputDisplay::OnMediaClosed

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 175 · function

```
void SMediaFrameworkVideoInputDisplay::OnMediaClosed()
```

AST · строки 175–226

```
177 Объявляет — UMediaTexture* MediaTexture = GetMediaTexture();
178 Объявляет — UMediaPlayer* MediaPlayer = GetMediaPlayer();
179 Если (MediaPlayer && MediaTexture)
181   Объявляет — const EMediaState MediaState = MediaPlayer->GetPlayerFacade()->GetPlayer().IsValid() ? MediaPlayer->GetPlayerFacade()->GetPlayer()->GetControls().GetState() : EMediaState::Closed;
182   Если (MediaState == EMediaState::Closed || MediaState == EMediaState::Error)
185     Объявляет — const double TimeNow = FPlatformTime::Seconds();
186     Объявляет — const double TimeBetweenWarningsInSeconds = 3.0;
187     Если (TimeNow - VideoInputDisplayUtilities::PreviousWarningTime > TimeBetweenWarningsInSeconds)
189       Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("MediaOpenFailedError", "A Media Player failed. Check Output Log for details."));
190       Записывает в NotificationInfo.ExpireDuration значение 2.0f
191       Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
192       Записывает в VideoInputDisplayUtilities::PreviousWarningTime значение TimeNow
195     Если (MediaPlayer == MediaTexture->GetMediaPlayer())
197       Вызывает UE_LOGF(LogMediaFrameworkUtilitiesEditor, Warning, "The MediaTexture '%ls' doesn't reference the MediaPlayer '%ls' anymore.", *MediaTexture->GetName(), *MediaPlayer->GetName())
200     Если (GEditor)
202       Объявляет — auto RestartPlayerLambda = [this]() { RestartPlayerTimerHandle.Invalidate(); UMediaPlayer* MediaPlayer = GetMediaPlayer(); if (MediaPlayer) { const EMediaState MediaState = MediaPlayer->GetPlayerFacade()->GetPlayer().IsValid() ? MediaPlayer->GetPlayerFacade()->GetPlayer()->GetControls().GetState() : EMediaState::Closed; if (MediaState == EMediaState::Closed || MediaState == EMediaState::Error) { RestartPlayer(); } } };
217       Объявляет — const float TimerRate = GetDefault<UMediaFrameworkVideoInputSettings>()->ReopenDelay;
218       Вызывает GEditor->GetTimerManager()->SetTimer(RestartPlayerTimerHandle, RestartPlayerLambda, TimerRate, false)
220     Иначе
222       Вызывает RestartPlayer()
```

<a id="sym-455843"></a>

## SMediaFrameworkVideoInputDisplay::OnMediaClosed::__anon4365d6a40102

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 203 · function

```
SMediaFrameworkVideoInputDisplay::OnMediaClosed::__anon4365d6a40102()
```

Лямбда AST · строки 203–215

```
202 Захват лямбды — [this]
204 Вызывает RestartPlayerTimerHandle.Invalidate()
206 Объявляет — UMediaPlayer* MediaPlayer = GetMediaPlayer();
207 Если (MediaPlayer)
209   Объявляет — const EMediaState MediaState = MediaPlayer->GetPlayerFacade()->GetPlayer().IsValid() ? MediaPlayer->GetPlayerFacade()->GetPlayer()->GetControls().GetState() : EMediaState::Closed;
210   Если (MediaState == EMediaState::Closed || MediaState == EMediaState::Error)
212     Вызывает RestartPlayer()
```

<a id="sym-455844"></a>

## SMediaFrameworkVideoInputDisplay::ConstructVideoDisplay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 228 · function

```
TSharedRef<SWidget> SMediaFrameworkVideoInputDisplay::ConstructVideoDisplay()
```

AST · строки 228–246

```
230 Объявляет — UMediaTexture* MediaTexture = GetMediaTexture();
231 Если (MediaTexture)
233   Возвращает SNew(SBox) .HeightOverride(VideoInputDisplayUtilities::VideoPreviewDesiredSizeY) .WidthOverride_Lambda([this]() { return VideoInputDisplayUtilities::CalculateWitdhForDisplay(GetMediaTexture()); }) [ SNew(SMediaImage, MediaTexture) ]
245 Возвращает VideoInputDisplayUtilities::ConstructDefaultVideoDisplay()
```

<a id="sym-455845"></a>

## SMediaFrameworkVideoInputDisplay::ConstructVideoDisplay::__anon4365d6a40202

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 237 · function

```
SMediaFrameworkVideoInputDisplay::ConstructVideoDisplay::__anon4365d6a40202()
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — [this]
238 Возвращает VideoInputDisplayUtilities::CalculateWitdhForDisplay(GetMediaTexture())
```

<a id="sym-455846"></a>

## SMediaFrameworkVideoInputDisplay::HandleSourceStateColorAndOpacity

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 248 · function

```
FSlateColor SMediaFrameworkVideoInputDisplay::HandleSourceStateColorAndOpacity() const
```

AST · строки 248–268

```
250 Объявляет — UMediaPlayer* MediaPlayer = GetMediaPlayer();
251 Если (MediaPlayer)
253   Если (MediaPlayer->IsPlaying())
255     Возвращает FLinearColor::Green
257   Иначе
257     Если (MediaPlayer->IsPreparing() || MediaPlayer->IsBuffering() || MediaPlayer->IsConnecting())
259       Возвращает FLinearColor::Yellow
261     Иначе
261       Если (MediaPlayer->HasError())
263         Возвращает FLinearColor::Red
267 Возвращает FLinearColor::Red
```

<a id="sym-455847"></a>

## SMediaFrameworkVideoInputDisplay::HandleSourceStateText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 270 · function

```
FText SMediaFrameworkVideoInputDisplay::HandleSourceStateText() const
```

AST · строки 270–293

```
272 Объявляет — UMediaPlayer* MediaPlayer = GetMediaPlayer();
273 Если (MediaPlayer)
275   Если (MediaPlayer->IsPlaying())
277     Возвращает FEditorFontGlyphs::Play
279   Иначе
279     Если (MediaPlayer->IsPaused())
281       Возвращает FEditorFontGlyphs::Pause
283     Иначе
283       Если (MediaPlayer->IsPreparing() || MediaPlayer->IsBuffering() || MediaPlayer->IsConnecting())
285         Возвращает FEditorFontGlyphs::Hourglass_O
287       Иначе
287         Если (MediaPlayer->HasError())
289           Возвращает FEditorFontGlyphs::Ban
292 Возвращает FEditorFontGlyphs::Ban
```

<a id="sym-455848"></a>

## SMediaFrameworkVideoInputMediaBundleDisplay::SMediaFrameworkVideoInputMediaBundleDisplay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 298 · function

```
SMediaFrameworkVideoInputMediaBundleDisplay::SMediaFrameworkVideoInputMediaBundleDisplay()
```

AST · строки 298–301

```
299 Инициализирует — : MediaBundle(nullptr) , bDidMediaBundleOpen(false)
301 Пустое тело функции.
```

<a id="sym-455849"></a>

## SMediaFrameworkVideoInputMediaBundleDisplay::~SMediaFrameworkVideoInputMediaBundleDisplay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 303 · function

```
SMediaFrameworkVideoInputMediaBundleDisplay::~SMediaFrameworkVideoInputMediaBundleDisplay()
```

AST · строки 303–309

```
305 Если (MediaBundle && bDidMediaBundleOpen)
307   Вызывает MediaBundle->CloseMediaSource()
```

<a id="sym-455850"></a>

## SMediaFrameworkVideoInputMediaBundleDisplay::AddReferencedObjects

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 311 · function

```
void SMediaFrameworkVideoInputMediaBundleDisplay::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 311–316

```
313 Вызывает Super::AddReferencedObjects(InCollector)
315 Вызывает InCollector.AddReferencedObject(MediaBundle)
```

<a id="sym-455851"></a>

## SMediaFrameworkVideoInputMediaBundleDisplay::GetMediaPlayer

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 318 · function

```
UMediaPlayer * SMediaFrameworkVideoInputMediaBundleDisplay::GetMediaPlayer() const
```

AST · строки 318–321

```
320 Возвращает MediaBundle ? MediaBundle->GetMediaPlayer() : nullptr
```

<a id="sym-455852"></a>

## SMediaFrameworkVideoInputMediaBundleDisplay::GetMediaTexture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 323 · function

```
UMediaTexture * SMediaFrameworkVideoInputMediaBundleDisplay::GetMediaTexture() const
```

AST · строки 323–326

```
325 Возвращает MediaBundle ? MediaBundle->GetMediaTexture() : nullptr
```

<a id="sym-455853"></a>

## SMediaFrameworkVideoInputMediaBundleDisplay::RestartPlayer

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 328 · function

```
void SMediaFrameworkVideoInputMediaBundleDisplay::RestartPlayer()
```

AST · строки 328–335

```
330 Если (MediaBundle && bDidMediaBundleOpen && !MediaBundle->bReopenSourceOnError)
332   Вызывает MediaBundle->CloseMediaSource()
333   Записывает в bDidMediaBundleOpen значение MediaBundle->OpenMediaSource()
```

<a id="sym-455854"></a>

## SMediaFrameworkVideoInputMediaBundleDisplay::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 337 · function

```
void SMediaFrameworkVideoInputMediaBundleDisplay::Construct(const FArguments & InArgs)
```

AST · строки 337–350

```
339 Записывает в MediaBundle значение InArgs._MediaBundle.Get()
340 Если (MediaBundle)
342   Если (!MediaBundle->bReopenSourceOnError && GetDefault<UMediaFrameworkVideoInputSettings>()->bReopenMediaBundles)
344     Вызывает AttachCallback()
346   Записывает в bDidMediaBundleOpen значение MediaBundle->OpenMediaSource()
348   Вызывает SMediaFrameworkVideoInputDisplay::Construct(MediaBundle->GetName())
```

<a id="sym-455855"></a>

## SMediaFrameworkVideoInputMediaSourceDisplay::SMediaFrameworkVideoInputMediaSourceDisplay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 355 · function

```
SMediaFrameworkVideoInputMediaSourceDisplay::SMediaFrameworkVideoInputMediaSourceDisplay()
```

AST · строки 355–360

```
356 Инициализирует — : SMediaFrameworkVideoInputDisplay() , MediaSource(nullptr) , MediaPlayer(nullptr) , MediaTexture(nullptr)
360 Пустое тело функции.
```

<a id="sym-455856"></a>

## SMediaFrameworkVideoInputMediaSourceDisplay::~SMediaFrameworkVideoInputMediaSourceDisplay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 362 · function

```
SMediaFrameworkVideoInputMediaSourceDisplay::~SMediaFrameworkVideoInputMediaSourceDisplay()
```

AST · строки 362–368

```
364 Если (MediaPlayer)
366   Вызывает MediaPlayer->Close()
```

<a id="sym-455857"></a>

## SMediaFrameworkVideoInputMediaSourceDisplay::AddReferencedObjects

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 370 · function

```
void SMediaFrameworkVideoInputMediaSourceDisplay::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 370–376

```
372 Вызывает Super::AddReferencedObjects(InCollector)
373 Вызывает InCollector.AddReferencedObject(MediaSource)
374 Вызывает InCollector.AddReferencedObject(MediaPlayer)
375 Вызывает InCollector.AddReferencedObject(MediaTexture)
```

<a id="sym-455858"></a>

## SMediaFrameworkVideoInputMediaSourceDisplay::GetMediaPlayer

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 378 · function

```
UMediaPlayer * SMediaFrameworkVideoInputMediaSourceDisplay::GetMediaPlayer() const
```

AST · строки 378–381

```
380 Возвращает MediaPlayer
```

<a id="sym-455859"></a>

## SMediaFrameworkVideoInputMediaSourceDisplay::GetMediaTexture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 383 · function

```
UMediaTexture * SMediaFrameworkVideoInputMediaSourceDisplay::GetMediaTexture() const
```

AST · строки 383–386

```
385 Возвращает MediaTexture
```

<a id="sym-455860"></a>

## SMediaFrameworkVideoInputMediaSourceDisplay::RestartPlayer

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 388 · function

```
void SMediaFrameworkVideoInputMediaSourceDisplay::RestartPlayer()
```

AST · строки 388–395

```
390 Если (MediaPlayer && MediaTexture && MediaSource)
392   Вызывает MediaPlayer->OpenSource(MediaSource)
393   Вызывает MediaPlayer->Play()
```

<a id="sym-455861"></a>

## SMediaFrameworkVideoInputMediaSourceDisplay::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.cpp, строка 397 · function

```
void SMediaFrameworkVideoInputMediaSourceDisplay::Construct(const FArguments & InArgs)
```

AST · строки 397–441

```
399 Если (InArgs._MediaSource.IsValid() && InArgs._MediaTexture.IsValid())
401   Записывает в MediaSource значение InArgs._MediaSource.Get()
402   Вызывает check(MediaSource)
404   Записывает в MediaTexture значение InArgs._MediaTexture.Get()
405   Вызывает check(MediaTexture)
408 Объявляет — bool bOpened = false;
410 Если (MediaSource && MediaTexture)
412   Записывает в MediaPlayer значение MediaTexture->GetMediaPlayer()
414   Если (MediaPlayer)
416     Если (MediaPlayer->AffectedByPIEHandling)
418       Вызывает UE_LOGF(LogMediaFrameworkUtilitiesEditor, Warning, "The MediaPlayer '%ls' will be closed when a PIE session starts or stop. You should uncheck 'Affected By PIE Handling' on the MediaPlayer.", *MediaPlayer->GetName())
421     Если (GetDefault<UMediaFrameworkVideoInputSettings>()->bReopenMediaSources)
423       Вызывает AttachCallback()
425     Записывает в bOpened значение MediaPlayer->OpenSource(MediaSource)
426     Записывает в bOpened значение bOpened && MediaPlayer->Play()
428   Иначе
430     Вызывает UE_LOGF(LogMediaFrameworkUtilitiesEditor, Error, "There is not MediaPlayer associated with the MediaTexture '%ls'.", *MediaTexture->GetName())
433   Вызывает SMediaFrameworkVideoInputDisplay::Construct(MediaSource->GetName())
435   Если (!bOpened)
437     Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("MediaOpenFailedError", "A Media Player failed. Check Output Log for details."));
438     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-455862"></a>

## UMediaFrameworkVideoInputDisplayCallback::OnMediaClosed

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 30 · prototype

```
void UMediaFrameworkVideoInputDisplayCallback::OnMediaClosed()
```

[Разбор связанной реализации](symbols-0456.md#sym-455834)

<a id="sym-455863"></a>

## SMediaFrameworkVideoInputDisplay::SMediaFrameworkVideoInputDisplay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 41 · prototype

```
SMediaFrameworkVideoInputDisplay::SMediaFrameworkVideoInputDisplay()
```

[Разбор связанной реализации](symbols-0456.md#sym-455835)

<a id="sym-455864"></a>

## SMediaFrameworkVideoInputDisplay::~SMediaFrameworkVideoInputDisplay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 42 · prototype

```
SMediaFrameworkVideoInputDisplay::~SMediaFrameworkVideoInputDisplay()
```

[Разбор связанной реализации](symbols-0456.md#sym-455836)

<a id="sym-455865"></a>

## SMediaFrameworkVideoInputDisplay::Construct

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 44 · prototype

```
void SMediaFrameworkVideoInputDisplay::Construct(const FString & SourceName)
```

[Разбор связанной реализации](symbols-0456.md#sym-455837)

<a id="sym-455866"></a>

## SMediaFrameworkVideoInputDisplay::AddReferencedObjects

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 46 · prototype

```
void SMediaFrameworkVideoInputDisplay::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0456.md#sym-455838)

<a id="sym-455867"></a>

## SMediaFrameworkVideoInputDisplay::GetMediaPlayer

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 47 · prototype

```
UMediaPlayer * SMediaFrameworkVideoInputDisplay::GetMediaPlayer() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-455868"></a>

## SMediaFrameworkVideoInputDisplay::GetMediaTexture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 48 · prototype

```
UMediaTexture * SMediaFrameworkVideoInputDisplay::GetMediaTexture() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-455869"></a>

## SMediaFrameworkVideoInputDisplay::RestartPlayer

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 49 · prototype

```
void SMediaFrameworkVideoInputDisplay::RestartPlayer()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-455870"></a>

## SMediaFrameworkVideoInputDisplay::AttachCallback

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 51 · prototype

```
void SMediaFrameworkVideoInputDisplay::AttachCallback()
```

[Разбор связанной реализации](symbols-0456.md#sym-455840)

<a id="sym-455871"></a>

## SMediaFrameworkVideoInputDisplay::DetachCallback

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 52 · prototype

```
void SMediaFrameworkVideoInputDisplay::DetachCallback()
```

[Разбор связанной реализации](symbols-0456.md#sym-455841)

<a id="sym-455872"></a>

## SMediaFrameworkVideoInputDisplay::OnMediaClosed

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 53 · prototype

```
void SMediaFrameworkVideoInputDisplay::OnMediaClosed()
```

[Разбор связанной реализации](symbols-0456.md#sym-455842)

<a id="sym-455873"></a>

## SMediaFrameworkVideoInputDisplay::ConstructVideoDisplay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 57 · prototype

```
TSharedRef<SWidget> SMediaFrameworkVideoInputDisplay::ConstructVideoDisplay()
```

[Разбор связанной реализации](symbols-0456.md#sym-455844)

<a id="sym-455874"></a>

## SMediaFrameworkVideoInputDisplay::ConstructVideoStateDisplay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 58 · prototype

```
TSharedRef<SWidget> SMediaFrameworkVideoInputDisplay::ConstructVideoStateDisplay(const FString & SourceName)
```

[Разбор связанной реализации](symbols-0456.md#sym-455839)

<a id="sym-455875"></a>

## SMediaFrameworkVideoInputDisplay::HandleSourceStateColorAndOpacity

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 60 · prototype

```
FSlateColor SMediaFrameworkVideoInputDisplay::HandleSourceStateColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455846)

<a id="sym-455876"></a>

## SMediaFrameworkVideoInputDisplay::HandleSourceStateText

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 61 · prototype

```
FText SMediaFrameworkVideoInputDisplay::HandleSourceStateText() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455847)

<a id="sym-455877"></a>

## SMediaFrameworkVideoInputDisplay::FInternalReferenceCollector::FInternalReferenceCollector

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 66 · function

```
SMediaFrameworkVideoInputDisplay::FInternalReferenceCollector::FInternalReferenceCollector(SMediaFrameworkVideoInputDisplay * InObject)
```

AST · строки 66–68

```
67 Инициализирует — : Object(InObject)
68 Пустое тело функции.
```

<a id="sym-455878"></a>

## SMediaFrameworkVideoInputDisplay::FInternalReferenceCollector::AddReferencedObjects

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 71 · function

```
void SMediaFrameworkVideoInputDisplay::FInternalReferenceCollector::AddReferencedObjects(FReferenceCollector & InCollector)
```

Передаёт управление Object->AddReferencedObjects с аргументами InCollector. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает Object->AddReferencedObjects(InCollector)
```

<a id="sym-455879"></a>

## SMediaFrameworkVideoInputDisplay::FInternalReferenceCollector::GetReferencerName

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 75 · function

```
FString SMediaFrameworkVideoInputDisplay::FInternalReferenceCollector::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SMediaFrameworkVideoInputDisplay::FInternalReferenceCollector". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает TEXT("SMediaFrameworkVideoInputDisplay::FInternalReferenceCollector")
```

<a id="sym-455880"></a>

## SMediaFrameworkVideoInputMediaBundleDisplay::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 110 · function

```
SMediaFrameworkVideoInputMediaBundleDisplay::SLATE_BEGIN_ARGS(SMediaFrameworkVideoInputMediaBundleDisplay)
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-455881"></a>

## SMediaFrameworkVideoInputMediaBundleDisplay::SLATE_ARGUMENT

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 111 · prototype

```
SMediaFrameworkVideoInputMediaBundleDisplay::SLATE_ARGUMENT(TWeakObjectPtr<UMediaBundle>,MediaBundle)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-455882"></a>

## SMediaFrameworkVideoInputMediaBundleDisplay::SMediaFrameworkVideoInputMediaBundleDisplay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 116 · prototype

```
SMediaFrameworkVideoInputMediaBundleDisplay::SMediaFrameworkVideoInputMediaBundleDisplay()
```

[Разбор связанной реализации](symbols-0456.md#sym-455848)

<a id="sym-455883"></a>

## SMediaFrameworkVideoInputMediaBundleDisplay::~SMediaFrameworkVideoInputMediaBundleDisplay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 117 · prototype

```
SMediaFrameworkVideoInputMediaBundleDisplay::~SMediaFrameworkVideoInputMediaBundleDisplay()
```

[Разбор связанной реализации](symbols-0456.md#sym-455849)

<a id="sym-455884"></a>

## SMediaFrameworkVideoInputMediaBundleDisplay::AddReferencedObjects

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 120 · prototype

```
void SMediaFrameworkVideoInputMediaBundleDisplay::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0456.md#sym-455850)

<a id="sym-455885"></a>

## SMediaFrameworkVideoInputMediaBundleDisplay::GetMediaPlayer

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 121 · prototype

```
UMediaPlayer * SMediaFrameworkVideoInputMediaBundleDisplay::GetMediaPlayer() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455851)

<a id="sym-455886"></a>

## SMediaFrameworkVideoInputMediaBundleDisplay::GetMediaTexture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 122 · prototype

```
UMediaTexture * SMediaFrameworkVideoInputMediaBundleDisplay::GetMediaTexture() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455852)

<a id="sym-455887"></a>

## SMediaFrameworkVideoInputMediaBundleDisplay::RestartPlayer

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 123 · prototype

```
void SMediaFrameworkVideoInputMediaBundleDisplay::RestartPlayer()
```

[Разбор связанной реализации](symbols-0456.md#sym-455853)

<a id="sym-455888"></a>

## SMediaFrameworkVideoInputMediaSourceDisplay::SLATE_BEGIN_ARGS

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 138 · function

```
SMediaFrameworkVideoInputMediaSourceDisplay::SLATE_BEGIN_ARGS(SMediaFrameworkVideoInputMediaSourceDisplay)
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-455889"></a>

## SMediaFrameworkVideoInputMediaSourceDisplay::SLATE_ARGUMENT

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 139 · prototype

```
SMediaFrameworkVideoInputMediaSourceDisplay::SLATE_ARGUMENT(TWeakObjectPtr<UMediaSource>,MediaSource)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-455890"></a>

## SMediaFrameworkVideoInputMediaSourceDisplay::SMediaFrameworkVideoInputMediaSourceDisplay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 145 · prototype

```
SMediaFrameworkVideoInputMediaSourceDisplay::SMediaFrameworkVideoInputMediaSourceDisplay()
```

[Разбор связанной реализации](symbols-0456.md#sym-455855)

<a id="sym-455891"></a>

## SMediaFrameworkVideoInputMediaSourceDisplay::~SMediaFrameworkVideoInputMediaSourceDisplay

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 146 · prototype

```
SMediaFrameworkVideoInputMediaSourceDisplay::~SMediaFrameworkVideoInputMediaSourceDisplay()
```

[Разбор связанной реализации](symbols-0456.md#sym-455856)

<a id="sym-455892"></a>

## SMediaFrameworkVideoInputMediaSourceDisplay::AddReferencedObjects

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 149 · prototype

```
void SMediaFrameworkVideoInputMediaSourceDisplay::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0456.md#sym-455857)

<a id="sym-455893"></a>

## SMediaFrameworkVideoInputMediaSourceDisplay::GetMediaPlayer

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 150 · prototype

```
UMediaPlayer * SMediaFrameworkVideoInputMediaSourceDisplay::GetMediaPlayer() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455858)

<a id="sym-455894"></a>

## SMediaFrameworkVideoInputMediaSourceDisplay::GetMediaTexture

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 151 · prototype

```
UMediaTexture * SMediaFrameworkVideoInputMediaSourceDisplay::GetMediaTexture() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455859)

<a id="sym-455895"></a>

## SMediaFrameworkVideoInputMediaSourceDisplay::RestartPlayer

Plugins/Media/MediaFrameworkUtilities/Source/MediaFrameworkUtilitiesEditor/Private/VideoInputTab/SMediaFrameworkVideoInputDisplay.h, строка 152 · prototype

```
void SMediaFrameworkVideoInputMediaSourceDisplay::RestartPlayer()
```

[Разбор связанной реализации](symbols-0456.md#sym-455860)

<a id="sym-455896"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Plugins/Media/MediaIOFramework/Shaders/MediaIO.usf, строка 7 · prototype

```
Input SCREEN_PASS_TEXTURE_VIEWPORT(Output)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-455897"></a>

## UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::Init_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D11TextureTransfer.cpp, строка 14 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::Init_Impl()
```

AST · строки 14–18

```
16 Записывает в D3DDevice значение GetID3D11DynamicRHI()->RHIGetDevice()
17 Возвращает dvpInitD3D11Device(D3DDevice, 0)
```

<a id="sym-455898"></a>

## UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::GetConstants_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D11TextureTransfer.cpp, строка 20 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::GetConstants_Impl(uint32 * OutBufferAddrAlignment,uint32 * OutBufferGPUStrideAlignment,uint32 * OutSemaphoreAddrAlignment,uint32 * OutSemaphoreAllocSize,uint32 * OutSemaphorePayloadOffset,uint32 * OutSemaphorePayloadSize) const
```

AST · строки 20–29

```
22 Если (!D3DDevice)
24   Возвращает DVP_STATUS_ERROR
27 Возвращает dvpGetRequiredConstantsD3D11Device(OutBufferAddrAlignment, OutBufferGPUStrideAlignment, OutSemaphoreAddrAlignment, OutSemaphoreAllocSize, OutSemaphorePayloadOffset, OutSemaphorePayloadSize, D3DDevice)
```

<a id="sym-455899"></a>

## UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::CloseDevice_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D11TextureTransfer.cpp, строка 31 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::CloseDevice_Impl() const
```

AST · строки 31–39

```
33 Если (!D3DDevice)
35   Возвращает DVP_STATUS_ERROR
38 Возвращает dvpCloseD3D11Device(D3DDevice)
```

<a id="sym-455900"></a>

## UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::BindBuffer_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D11TextureTransfer.cpp, строка 41 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::BindBuffer_Impl(DVPBufferHandle InBufferHandle) const
```

AST · строки 41–49

```
43 Если (!D3DDevice)
45   Возвращает DVP_STATUS_ERROR
48 Возвращает dvpBindToD3D11Device(InBufferHandle, D3DDevice)
```

<a id="sym-455901"></a>

## UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::CreateGPUResource_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D11TextureTransfer.cpp, строка 51 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::CreateGPUResource_Impl(const FRegisterDMATextureArgs & InArgs,FTextureInfo * OutTextureInfo) const
```

AST · строки 51–60

```
53 Если (!OutTextureInfo || !D3DDevice)
55   Возвращает DVP_STATUS_ERROR
58 Записывает в OutTextureInfo->External.Handle значение nullptr
59 Возвращает dvpCreateGPUD3D11Resource((ID3D11Resource*)InArgs.RHITexture->GetNativeResource(), &OutTextureInfo->DVPHandle)
```

<a id="sym-455902"></a>

## UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::UnbindBuffer_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D11TextureTransfer.cpp, строка 62 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::UnbindBuffer_Impl(DVPBufferHandle InBufferHandle) const
```

AST · строки 62–70

```
64 Если (!D3DDevice)
66   Возвращает DVP_STATUS_ERROR
69 Возвращает dvpUnbindFromD3D11Device(InBufferHandle, D3DDevice)
```

<a id="sym-455903"></a>

## UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::Init_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D11TextureTransfer.h, строка 15 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::Init_Impl()
```

[Разбор связанной реализации](symbols-0456.md#sym-455897)

<a id="sym-455904"></a>

## UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::GetConstants_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D11TextureTransfer.h, строка 16 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::GetConstants_Impl(uint32 * OutBufferAddrAlignment,uint32 * OutBufferGPUStrideAlignment,uint32 * OutSemaphoreAddrAlignment,uint32 * OutSemaphoreAllocSize,uint32 * OutSemaphorePayloadOffset,uint32 * OutSemaphorePayloadSize) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455898)

<a id="sym-455905"></a>

## UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::BindBuffer_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D11TextureTransfer.h, строка 17 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::BindBuffer_Impl(DVPBufferHandle InBufferHandle) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455900)

<a id="sym-455906"></a>

## UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::CreateGPUResource_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D11TextureTransfer.h, строка 18 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::CreateGPUResource_Impl(const FRegisterDMATextureArgs & InArgs,FTextureInfo * OutTextureInfo) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455901)

<a id="sym-455907"></a>

## UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::UnbindBuffer_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D11TextureTransfer.h, строка 19 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::UnbindBuffer_Impl(DVPBufferHandle InBufferHandle) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455902)

<a id="sym-455908"></a>

## UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::CloseDevice_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D11TextureTransfer.h, строка 20 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D11TextureTransfer::CloseDevice_Impl() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455899)

<a id="sym-455909"></a>

## UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::Init_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D12TextureTransfer.cpp, строка 14 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::Init_Impl()
```

AST · строки 14–22

```
16 Объявляет — ID3D12DynamicRHI* D3D12RHI = GetID3D12DynamicRHI();
18 Записывает в D3DDevice значение D3D12RHI->RHIGetDevice_NoMGPU()
19 Записывает в D3DCommandQueue значение D3D12RHI->RHIGetCommandQueue()
21 Возвращает dvpInitD3D12Device(D3DDevice, 0)
```

<a id="sym-455910"></a>

## UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::GetConstants_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D12TextureTransfer.cpp, строка 24 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::GetConstants_Impl(uint32 * OutBufferAddrAlignment,uint32 * OutBufferGPUStrideAlignment,uint32 * OutSemaphoreAddrAlignment,uint32 * OutSemaphoreAllocSize,uint32 * OutSemaphorePayloadOffset,uint32 * OutSemaphorePayloadSize) const
```

AST · строки 24–33

```
26 Если (!D3DDevice)
28   Возвращает DVP_STATUS_ERROR
31 Возвращает dvpGetRequiredConstantsD3D12Device(OutBufferAddrAlignment, OutBufferGPUStrideAlignment, OutSemaphoreAddrAlignment, OutSemaphoreAllocSize, OutSemaphorePayloadOffset, OutSemaphorePayloadSize, D3DDevice)
```

<a id="sym-455911"></a>

## UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::CloseDevice_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D12TextureTransfer.cpp, строка 35 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::CloseDevice_Impl() const
```

AST · строки 35–43

```
37 Если (!D3DDevice)
39   Возвращает DVP_STATUS_ERROR
42 Возвращает dvpCloseD3D12Device(D3DDevice)
```

<a id="sym-455912"></a>

## UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::BindBuffer_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D12TextureTransfer.cpp, строка 45 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::BindBuffer_Impl(DVPBufferHandle InBufferHandle) const
```

AST · строки 45–53

```
47 Если (!D3DDevice)
49   Возвращает DVP_STATUS_ERROR
52 Возвращает dvpBindToD3D12Device(InBufferHandle, D3DDevice)
```

<a id="sym-455913"></a>

## UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::CreateGPUResource_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D12TextureTransfer.cpp, строка 55 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::CreateGPUResource_Impl(const FRegisterDMATextureArgs & InArgs,FTextureTransferBase::FTextureInfo * OutTextureInfo) const
```

AST · строки 55–81

```
57 Если (!OutTextureInfo || !D3DDevice || !InArgs.Stride)
59   Возвращает DVP_STATUS_ERROR
62 Объявляет — ID3D12Resource* D3D12Texture = (ID3D12Resource*) InArgs.RHITexture->GetNativeResource();
63 Объявляет — D3D12_RESOURCE_DESC ResourceDesc = D3D12Texture->GetDesc();
65 Объявляет — HRESULT Res = D3DDevice->CreateSharedHandle(D3D12Texture, NULL, GENERIC_ALL, NULL, &OutTextureInfo->External.Handle);
66 Если (FAILED(Res))
68   Возвращает DVP_STATUS_ERROR
71 Объявляет — DVPGpuExternalResourceDesc Desc;
72 Записывает в Desc.width значение (uint32) InArgs.Width
73 Записывает в Desc.height значение (uint32) InArgs.Height
74 Записывает в Desc.size значение InArgs.Stride * Desc.height
75 Записывает в Desc.format значение InArgs.PixelFormat == EPixelFormat::PF_8Bit ? DVP_BGRA : DVP_RGBA_INTEGER
76 Записывает в Desc.type значение InArgs.PixelFormat == EPixelFormat::PF_8Bit ? DVP_UNSIGNED_BYTE : DVP_INT
77 Записывает в Desc.handleType значение DVP_OPAQUE_WIN32
78 Записывает в Desc.external.handle значение OutTextureInfo->External.Handle
80 Возвращает dvpCreateGPUExternalResourceD3D12Device(D3DDevice, &Desc, &OutTextureInfo->DVPHandle)
```

<a id="sym-455914"></a>

## UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::UnbindBuffer_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D12TextureTransfer.cpp, строка 83 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::UnbindBuffer_Impl(DVPBufferHandle InBufferHandle) const
```

AST · строки 83–91

```
85 Если (!D3DDevice)
87   Возвращает DVP_STATUS_ERROR
90 Возвращает dvpUnbindFromD3D12Device(InBufferHandle, D3DDevice)
```

<a id="sym-455915"></a>

## UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::MapBufferWaitAPI_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D12TextureTransfer.cpp, строка 93 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::MapBufferWaitAPI_Impl(DVPBufferHandle InHandle) const
```

AST · строки 93–101

```
95 Если (!D3DDevice)
97   Возвращает DVP_STATUS_ERROR
100 Возвращает (dvpMapBufferWaitD3D12(InHandle, D3DCommandQueue))
```

<a id="sym-455916"></a>

## UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::MapBufferEndAPI_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D12TextureTransfer.cpp, строка 103 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::MapBufferEndAPI_Impl(DVPBufferHandle InHandle) const
```

AST · строки 103–111

```
105 Если (!D3DDevice)
107   Возвращает DVP_STATUS_ERROR
110 Возвращает (dvpMapBufferEndD3D12(InHandle, D3DCommandQueue))
```

<a id="sym-455917"></a>

## UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::Init_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D12TextureTransfer.h, строка 17 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::Init_Impl()
```

[Разбор связанной реализации](symbols-0456.md#sym-455909)

<a id="sym-455918"></a>

## UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::GetConstants_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D12TextureTransfer.h, строка 18 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::GetConstants_Impl(uint32 * OutBufferAddrAlignment,uint32 * OutBufferGPUStrideAlignment,uint32 * OutSemaphoreAddrAlignment,uint32 * OutSemaphoreAllocSize,uint32 * OutSemaphorePayloadOffset,uint32 * OutSemaphorePayloadSize) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455910)

<a id="sym-455919"></a>

## UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::BindBuffer_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D12TextureTransfer.h, строка 19 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::BindBuffer_Impl(DVPBufferHandle InBufferHandle) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455912)

<a id="sym-455920"></a>

## UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::CreateGPUResource_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D12TextureTransfer.h, строка 20 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::CreateGPUResource_Impl(const FRegisterDMATextureArgs & InArgs,FTextureInfo * OutTextureInfo) const
```

Реализация для этой записи пока не установлена.

<a id="sym-455921"></a>

## UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::UnbindBuffer_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D12TextureTransfer.h, строка 21 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::UnbindBuffer_Impl(DVPBufferHandle InBufferHandle) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455914)

<a id="sym-455922"></a>

## UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::CloseDevice_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D12TextureTransfer.h, строка 22 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::CloseDevice_Impl() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455911)

<a id="sym-455923"></a>

## UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::MapBufferWaitAPI_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D12TextureTransfer.h, строка 23 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::MapBufferWaitAPI_Impl(DVPBufferHandle InHandle) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455915)

<a id="sym-455924"></a>

## UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::MapBufferEndAPI_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/D3D12TextureTransfer.h, строка 24 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FD3D12TextureTransfer::MapBufferEndAPI_Impl(DVPBufferHandle InHandle) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455916)

<a id="sym-455925"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/GPUTextureTransferModule.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY(LogGPUTextureTransfer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-455926"></a>

## __anonccfe5a8e0111::__anonccfe5a8e0202

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/GPUTextureTransferModule.cpp, строка 43 · function

```
__anonccfe5a8e0111::__anonccfe5a8e0202(ERHIInterfaceType RHI)
```

Лямбда AST · строки 43–51

```
42 Захват лямбды — []
44 Выбор ветви — switch (RHI)
46   Ветка ERHIInterfaceType::D3D11
46     Возвращает UE::GPUTextureTransfer::ERHI::D3D11
47   Ветка ERHIInterfaceType::D3D12
47     Возвращает UE::GPUTextureTransfer::ERHI::D3D12
48   Ветка ERHIInterfaceType::Vulkan
48     Возвращает UE::GPUTextureTransfer::ERHI::Vulkan
49   Ветка default
49     Возвращает UE::GPUTextureTransfer::ERHI::Invalid
```

<a id="sym-455927"></a>

## FGPUTextureTransferModule::IsAvailable

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/GPUTextureTransferModule.cpp, строка 54 · function

```
bool FGPUTextureTransferModule::IsAvailable()
```

AST · строки 54–61

```
56 Ветка препроцессора — #if DVP_SUPPORTED_PLATFORM
57   Возвращает FGPUTextureTransferModule::Get().IsInitialized() && FGPUTextureTransferModule::Get().IsEnabled()
58   Ветка препроцессора — #else
59     Возвращает false
```

<a id="sym-455928"></a>

## FGPUTextureTransferModule::StartupModule

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/GPUTextureTransferModule.cpp, строка 63 · function

```
void FGPUTextureTransferModule::StartupModule()
```

AST · строки 63–78

```
65 Если (CVarMediaIOEnableGPUDirect.GetValueOnAnyThread())
67   Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.AddRaw(this, &FGPUTextureTransferModule::Initialize)
70 Вызывает CVarMediaIOEnableGPUDirect.AsVariable()->OnChangedDelegate().AddRaw(this, &FGPUTextureTransferModule::OnEnableGPUDirectCVarChange)
73 Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([this]() { // Cache this information since GetGPUDriverInfo has to be called on game thread because of a call to GetValueOnGameThread. CachedDriverInfo = FPlatformMisc::GetGPUDriverInfo(GRHIAdapterName); })
```

<a id="sym-455929"></a>

## FGPUTextureTransferModule::StartupModule::__anonccfe5a8e0302

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/GPUTextureTransferModule.cpp, строка 74 · function

```
FGPUTextureTransferModule::StartupModule::__anonccfe5a8e0302()
```

Лямбда AST · строки 74–77

```
73 Захват лямбды — [this]
76 Записывает в CachedDriverInfo значение FPlatformMisc::GetGPUDriverInfo(GRHIAdapterName)
```

<a id="sym-455930"></a>

## FGPUTextureTransferModule::ShutdownModule

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/GPUTextureTransferModule.cpp, строка 80 · function

```
void FGPUTextureTransferModule::ShutdownModule()
```

AST · строки 80–86

```
82 Если (bInitialized)
84   Вызывает UninitializeTextureTransfer()
```

<a id="sym-455931"></a>

## FGPUTextureTransferModule::Initialize

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/GPUTextureTransferModule.cpp, строка 88 · function

```
void FGPUTextureTransferModule::Initialize()
```

AST · строки 88–99

```
90 Если (FApp::CanEverRender())
92   Если (LoadGPUDirectBinary())
94     Вызывает TransferObjects.AddDefaulted(RHI_MAX)
96     Вызывает InitializeTextureTransfer()
```

<a id="sym-455932"></a>

## FGPUTextureTransferModule::GetTextureTransfer

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/GPUTextureTransferModule.cpp, строка 101 · function

```
UE::GPUTextureTransfer::TextureTransferPtr FGPUTextureTransferModule::GetTextureTransfer()
```

AST · строки 101–133

```
103 Ветка препроцессора — #if DVP_SUPPORTED_PLATFORM
104   Если (!IsInitialized())
106     Вызывает UE_LOGF(LogGPUTextureTransfer, Warning, "GetTextureTransfer was called without initializing the library. This will cause a hitch since we have to block while waiting for the library to finish initializing.")
107     Вызывает Initialize()
110     Вызывает FlushRenderingCommands()
115 Если (FApp::CanEverRender())
117   Ветка препроцессора — #if DVP_SUPPORTED_PLATFORM
118     Объявляет — UE::GPUTextureTransfer::ERHI SupportedRHI = ConvertRHI(RHIGetInterfaceType());
119     Если (SupportedRHI == UE::GPUTextureTransfer::ERHI::Invalid)
121       Вызывает UE_LOGF(LogGPUTextureTransfer, Error, "The current RHI is not supported with GPU Texture Transfer.")
122       Возвращает nullptr
125     Объявляет — const uint8 RHIIndex = static_cast<uint8>(SupportedRHI);
126     Если (TransferObjects[RHIIndex])
128       Возвращает TransferObjects[RHIIndex]
132 Возвращает nullptr
```

<a id="sym-455933"></a>

## FGPUTextureTransferModule::IsInitialized

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/GPUTextureTransferModule.cpp, строка 135 · function

```
bool FGPUTextureTransferModule::IsInitialized() const
```

AST · строки 135–142

```
137 Ветка препроцессора — #if DVP_SUPPORTED_PLATFORM
138   Возвращает bInitialized
139   Ветка препроцессора — #else
140     Возвращает false
```

<a id="sym-455934"></a>

## FGPUTextureTransferModule::IsEnabled

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/GPUTextureTransferModule.cpp, строка 144 · function

```
bool FGPUTextureTransferModule::IsEnabled() const
```

Возвращает результат CVarMediaIOEnableGPUDirect.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает CVarMediaIOEnableGPUDirect.GetValueOnAnyThread()
```

<a id="sym-455935"></a>

## FGPUTextureTransferModule::Get

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/GPUTextureTransferModule.cpp, строка 149 · function

```
FGPUTextureTransferModule & FGPUTextureTransferModule::Get()
```

Границы Ctags · строки 149–152

```
151 Возвращает FModuleManager::LoadModuleChecked<FGPUTextureTransferModule>("GPUTextureTransfer")
```

<a id="sym-455936"></a>

## FGPUTextureTransferModule::LoadGPUDirectBinary

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/GPUTextureTransferModule.cpp, строка 154 · function

```
bool FGPUTextureTransferModule::LoadGPUDirectBinary()
```

AST · строки 154–176

```
156 Ветка препроцессора — #if DVP_SUPPORTED_PLATFORM
157   Объявляет — FString GPUDirectPath = FPaths::Combine(FPaths::EngineDir(), TEXT("Binaries/ThirdParty/NVIDIA/GPUDirect"), FPlatformProcess::GetBinariesSubdirectory());
158   Вызывает FPlatformProcess::PushDllDirectory(*GPUDirectPath)
160   Объявляет — FString DVPDll;
162   Записывает в DVPDll значение TEXT("dvp.dll")
164   Записывает в DVPDll значение FPaths::Combine(GPUDirectPath, DVPDll)
166   Записывает в TextureTransferHandle значение FPlatformProcess::GetDllHandle(*DVPDll)
167   Если (TextureTransferHandle == nullptr)
169     Вызывает UE_LOGF(LogGPUTextureTransfer, Display, "Failed to load required library %ls. GPU Texture transfer will not be functional.", *DVPDll)
172   Вызывает FPlatformProcess::PopDllDirectory(*GPUDirectPath)
175 Возвращает !!TextureTransferHandle
```

<a id="sym-455937"></a>

## FGPUTextureTransferModule::InitializeTextureTransfer

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/GPUTextureTransferModule.cpp, строка 179 · function

```
void FGPUTextureTransferModule::InitializeTextureTransfer()
```

AST с фрагментами · строки 179–256

```
181 Ветка препроцессора — #if DVP_SUPPORTED_PLATFORM
183   Объявляет — bool bInitializationSuccess = true;
185   Объявляет — static const TArray<FString> SupportedGPUPrefixes = { TEXT("RTX A4"), TEXT("RTX A5"), TEXT("RTX A6"), TEXT("Quadro") };
192   Записывает в bInitializationSuccess значение CachedDriverInfo.IsNVIDIA() && !CachedDriverInfo.DeviceDescription.Contains(TEXT("Tesla"))
194   Объявляет — const bool bRenderDocAttached = FParse::Param(FCommandLine::Get(), TEXT("AttachRenderDoc"));
195   Если (bRenderDocAttached)
197     Записывает в bInitializationSuccess значение false
199     Вызывает UE_LOGF(LogGPUTextureTransfer, Display, "GPU Texture Transfer disabled because render is attached.")
202   Если (bInitializationSuccess)
204     Записывает в bInitializationSuccess значение false
205     Перебор — for (const FString& GPUPrefix : SupportedGPUPrefixes)
207       Если (CachedDriverInfo.DeviceDescription.Contains(GPUPrefix))
209         Записывает в bInitializationSuccess значение true
210         Выходит из ближайшего цикла или switch — break;
214   Если (!bInitializationSuccess)
216     Завершает вызов без значения
219   Если (!GDynamicRHI)
221     Завершает вызов без значения
224   Вызывает ENQUEUE_RENDER_COMMAND(InitializeTextureTransfer)([this](FRHICommandListImmediate&) { UE::GPUTextureTransfer::TextureTransferPtr TextureTransfer; UE::GPUTextureTransfer::ERHI RHI = ConvertRHI(RHIGetInterfaceType()); switch (RHI) { case UE::GPUTextureTransfer::ERHI::D3D11: TextureTransfer = MakeShared<UE::GPUTextureTransfer::Private::FD3D11TextureTransfer>(); break; case UE::GPUTextureTransfer::ERHI::D3D12: TextureTransfer = MakeShared<UE::GPUTextureTransfer::Private::FD3D12TextureTransfer>(); break; case UE::GPUTextureTransfer::ERHI::Vulkan: TextureTransfer = MakeShared<UE::GPUTextureTransfer::Private::FVulkanTextureTransfer>(); break; default: ensureAlways(false); break; } const uint8 RHIIndex = static_cast<uint8>(RHI); UE_LOGF(LogGPUTextureTransfer, Display, "Initializing GPU Texture transfer"); if (TextureTransfer->Initialize()) { TransferObjects[RHIIndex] = TextureTransfer; } bInitialized = true; })
```

<a id="sym-455938"></a>

## FGPUTextureTransferModule::InitializeTextureTransfer::__anonccfe5a8e0402

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/GPUTextureTransferModule.cpp, строка 225 · function

```
FGPUTextureTransferModule::InitializeTextureTransfer::__anonccfe5a8e0402(FRHICommandListImmediate&)
```

Лямбда AST · строки 225–254

```
224 Захват лямбды — [this]
226 Объявляет — UE::GPUTextureTransfer::TextureTransferPtr TextureTransfer;
228 Объявляет — UE::GPUTextureTransfer::ERHI RHI = ConvertRHI(RHIGetInterfaceType());
230 Выбор ветви — switch (RHI)
232   Ветка UE::GPUTextureTransfer::ERHI::D3D11
233     Записывает в TextureTransfer значение MakeShared<UE::GPUTextureTransfer::Private::FD3D11TextureTransfer>()
234     Выходит из ближайшего цикла или switch — break;
235   Ветка UE::GPUTextureTransfer::ERHI::D3D12
236     Записывает в TextureTransfer значение MakeShared<UE::GPUTextureTransfer::Private::FD3D12TextureTransfer>()
237     Выходит из ближайшего цикла или switch — break;
238   Ветка UE::GPUTextureTransfer::ERHI::Vulkan
239     Записывает в TextureTransfer значение MakeShared<UE::GPUTextureTransfer::Private::FVulkanTextureTransfer>()
240     Выходит из ближайшего цикла или switch — break;
241   Ветка default
242     Вызывает ensureAlways(false)
243     Выходит из ближайшего цикла или switch — break;
246 Объявляет — const uint8 RHIIndex = static_cast<uint8>(RHI);
247 Вызывает UE_LOGF(LogGPUTextureTransfer, Display, "Initializing GPU Texture transfer")
248 Если (TextureTransfer->Initialize())
250   Записывает в TransferObjects[RHIIndex] значение TextureTransfer
253 Записывает в bInitialized значение true
```

<a id="sym-455939"></a>

## FGPUTextureTransferModule::UninitializeTextureTransfer

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/GPUTextureTransferModule.cpp, строка 258 · function

```
void FGPUTextureTransferModule::UninitializeTextureTransfer()
```

AST · строки 258–269

```
260 Ветка препроцессора — #if DVP_SUPPORTED_PLATFORM
261   Цикл — for (uint8 RhiIt = 1; RhiIt < RHI_MAX; RhiIt++)
263     Если (const UE::GPUTextureTransfer::TextureTransferPtr& TextureTransfer = TransferObjects[RhiIt])
265       Вызывает TextureTransfer->Uninitialize()
```

<a id="sym-455940"></a>

## FGPUTextureTransferModule::OnEnableGPUDirectCVarChange

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/GPUTextureTransferModule.cpp, строка 271 · function

```
void FGPUTextureTransferModule::OnEnableGPUDirectCVarChange(IConsoleVariable * ConsoleVariable)
```

AST · строки 271–277

```
273 Если (ConsoleVariable->GetBool() && !IsInitialized())
275   Вызывает Initialize()
```

<a id="sym-455941"></a>

## IMPLEMENT_MODULE

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/GPUTextureTransferModule.cpp, строка 279 · prototype

```
IMPLEMENT_MODULE(FGPUTextureTransferModule,GPUTextureTransfer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-455942"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::DVPSync::DVPSync

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 37 · function

```
UE::GPUTextureTransfer::Private::FTextureTransferBase::DVPSync::DVPSync(uint32 SemaphoreAllocSize,uint32 SemaphoreAlignment)
```

Границы Ctags · строки 37–50

```
40 Записывает в Semaphore значение (uint32*)FMemory::Malloc(SemaphoreAllocSize, SemaphoreAlignment)
41 Если (Semaphore)
43   Записывает в *Semaphore значение 0
46 Объявляет — DVPSyncObjectDesc Description = { 0 };
47 Записывает в Description.sem значение const_cast<uint32*>(Semaphore)
49 Вызывает DVP_CALL(dvpImportSyncObject(&Description, &DVPSyncObject))
```

<a id="sym-455943"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::DVPSync::~DVPSync

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 52 · function

```
UE::GPUTextureTransfer::Private::FTextureTransferBase::DVPSync::~DVPSync()
```

Границы Ctags · строки 52–56

```
54 Вызывает DVP_CALL(dvpFreeSyncObject(DVPSyncObject))
55 Вызывает FMemory::Free((void*)Semaphore)
```

<a id="sym-455944"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::DVPSync::SetValue

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 58 · function

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::DVPSync::SetValue(uint32 Value)
```

Границы Ctags · строки 58–61

```
60 Записывает в *(volatile uint32*)(Semaphore) значение Value
```

<a id="sym-455945"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::Initialize

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 63 · function

```
bool UE::GPUTextureTransfer::Private::FTextureTransferBase::Initialize()
```

AST · строки 63–83

```
65 Объявляет — FScopeLock ScopeLock{ &CriticalSection };
67 Если (bInitialized)
69   Возвращает false
72 Если (Init_Impl() != DVP_STATUS_OK)
74   Вызывает UE_LOGF(LogGPUTextureTransfer, Display, "GPU Direct failed to initialize.")
75   Возвращает false
78 Вызывает DVP_CALL(GetConstants_Impl(&BufferAddressAlignment, &BufferGpuStrideAlignment, &SemaphoreAddressAlignment, &SemaphoreAllocSize, &SemaphorePayloadOffset, &SemaphorePayloadSize))
81 Записывает в bInitialized значение true
82 Возвращает true
```

<a id="sym-455946"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::Uninitialize

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 85 · function

```
bool UE::GPUTextureTransfer::Private::FTextureTransferBase::Uninitialize()
```

AST · строки 85–100

```
87 Объявляет — FScopeLock ScopeLock{ &CriticalSection };
88 Если (!bInitialized)
90   Возвращает false
93 Вызывает ClearRegisteredTextures()
94 Вызывает ClearRegisteredBuffers()
96 Вызывает CloseDevice_Impl()
98 Записывает в bInitialized значение false
99 Возвращает true
```

<a id="sym-455947"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::WaitForGPU

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 102 · function

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::WaitForGPU(FRHITexture * InRHITexture)
```

AST с фрагментами · строки 102–114

```
104 Объявляет — FTextureInfo* TextureInfo = nullptr;
106 Объявляет — FScopeLock ScopeLock{ &CriticalSection };
107 Записывает в TextureInfo значение RegisteredTextures.Find(InRHITexture)
110 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("GPUDirect::WaitForGPU (%" UINT64_FMT ")"), TextureInfo->DVPHandle))
111 Вызывает DVP_CALL(dvpBegin())
112 Вызывает DVP_CALL(dvpMapBufferWaitDVP(TextureInfo->DVPHandle))
113 Вызывает DVP_CALL(dvpEnd())
```

<a id="sym-455948"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::ThreadPrep

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 116 · function

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::ThreadPrep()
```

AST · строки 116–120

```
118 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(dvpBegin)
119 Вызывает DVP_CALL(dvpBegin())
```

<a id="sym-455949"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::ThreadCleanup

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 122 · function

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::ThreadCleanup()
```

AST · строки 122–126

```
124 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(dvpEnd)
125 Вызывает DVP_CALL(dvpEnd())
```

<a id="sym-455950"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::BeginSync

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 128 · function

```
bool UE::GPUTextureTransfer::Private::FTextureTransferBase::BeginSync(void * InBuffer,ETransferDirection TransferDirection)
```

AST с фрагментами · строки 128–169

```
130 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BeginSync)
131 Объявляет — bool bSuccess = true;
132 Вызывает LOG_PERF(BeginSync)
134 Объявляет — FExternalBufferInfo* Info = nullptr;
136 Объявляет — FScopeLock ScopeLock{ &CriticalSection };
137 Записывает в Info значение RegisteredBuffers.Find(InBuffer)
140 Если (ensureAlways(Info))
142   Если (Info->GPUMemorySync && Info->SystemMemorySync)
144     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("BeginSync Texture: %" UINT64_FMT ", Buffer %" UINT64_FMT), Info->PendingTextureHandle, Info->DVPHandle))
145     Операция — Info->GPUMemorySync->AcquireValue++
147     Операция — Info->SystemMemorySync->ReleaseValue++
149     Если (TransferDirection == ETransferDirection::GPU_TO_CPU)
151       Объявляет — constexpr uint64 NanosecondsToWait = 500000000;
152       Объявляет — DVPStatus SyncStatus = dvpSyncObjClientWaitPartial(Info->GPUMemorySync->DVPSyncObject, Info->GPUMemorySync->AcquireValue, NanosecondsToWait);
153       Если (SyncStatus != DVP_STATUS_OK)
155         Записывает в bSuccess значение false
156         Вызывает UE_LOGF(LogGPUTextureTransfer, Error, "GPU Direct failed to sync.")
160   Иначе
162     Записывает в bSuccess значение false
163     Вызывает UE_LOGF(LogGPUTextureTransfer, Error, "Sync info was cleared prematurely while performing a GPU DMA Transfer sync")
167 Возвращает bSuccess
```

<a id="sym-455951"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::EndSync

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 171 · function

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::EndSync(void * InBuffer)
```

AST · строки 171–185

```
173 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EndSync)
175 Объявляет — FScopeLock ScopeLock{ &CriticalSection };
176 Если (FExternalBufferInfo* Info = RegisteredBuffers.Find(InBuffer))
178   Если (Info->SystemMemorySync)
180     Вызывает Info->SystemMemorySync->SetValue(Info->SystemMemorySync->ReleaseValue)
183   Записывает в Info->PendingTextureHandle значение 0
```

<a id="sym-455952"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::TransferTexture

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 187 · function

```
bool UE::GPUTextureTransfer::Private::FTextureTransferBase::TransferTexture(void * InBuffer,FRHITexture * InRHITexture,ETransferDirection TransferDirection)
```

AST с фрагментами · строки 187–255

```
189 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TransferTexture)
191 Объявляет — FScopeLock ScopeLock{ &CriticalSection };
193 Объявляет — FExternalBufferInfo* BufferInfo = RegisteredBuffers.Find(InBuffer);
194 Объявляет — FTextureInfo* TextureInfo = RegisteredTextures.Find(InRHITexture);
196 Если (!BufferInfo)
198   Вызывает UE_LOG(LogGPUTextureTransfer, Error, TEXT("Error while performing a GPU transfer texture, CPU Buffer %" UPTRINT_FMT " was not registered."), reinterpret_cast<uintptr_t>(InBuffer))
199   Возвращает false
202 Если (!TextureInfo)
204   Вызывает UE_LOG(LogGPUTextureTransfer, Error, TEXT("Error while performing a GPU transfer texture, texture %" UPTRINT_FMT " was not registered."), reinterpret_cast<uintptr_t>(InRHITexture))
205   Возвращает false
208 Если (BufferInfo->GPUMemorySync && BufferInfo->SystemMemorySync)
212   Операция — BufferInfo->GPUMemorySync->ReleaseValue++
213   Записывает в BufferInfo->PendingTextureHandle значение TextureInfo->DVPHandle
215   Объявляет — DVPStatus Status = DVP_STATUS_OK;
218   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("dvpMemcpy2D (%" UINT64_FMT ")"), TextureInfo->DVPHandle))
220   Если (TransferDirection == ETransferDirection::GPU_TO_CPU)
222     Записывает в Status значение dvpMemcpy2D(TextureInfo->DVPHandle, BufferInfo->SystemMemorySync->DVPSyncObject, BufferInfo->SystemMemorySync->AcquireValue, DVP_TIMEOUT_IGNORED, BufferInfo->DVPHandle, BufferInfo->GPUMemorySync->DVPSyncObject, BufferInfo->GPUMemorySync->ReleaseValue, 0, 0, BufferInfo->Height, BufferInfo->Width)
226   Иначе
228     Записывает в Status значение dvpMemcpy2D(BufferInfo->DVPHandle, BufferInfo->SystemMemorySync->DVPSyncObject, BufferInfo->SystemMemorySync->AcquireValue, DVP_TIMEOUT_IGNORED, TextureInfo->DVPHandle, BufferInfo->GPUMemorySync->DVPSyncObject, BufferInfo->GPUMemorySync->ReleaseValue, 0, 0, BufferInfo->Height, BufferInfo->Width)
234   Операция — BufferInfo->SystemMemorySync->AcquireValue++
237   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("dvpMapBufferEndDVP (%" UINT64_FMT ")"), TextureInfo->DVPHandle))
238   Вызывает DVP_CALL(dvpMapBufferEndDVP(TextureInfo->DVPHandle))
241   Если (Status != DVP_STATUS_OK)
243     Вызывает UE_LOGF(LogGPUTextureTransfer, Error, "Error while performing a GPU transfer texture. Error: '%d'.", Status)
244     Возвращает false
247   Возвращает true
249 Иначе
251   Вызывает UE_LOGF(LogGPUTextureTransfer, Warning, "Error while performing a GPU transfer texture: A sync object was not found.")
254 Возвращает false
```

<a id="sym-455953"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::RegisterBuffer

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 257 · function

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::RegisterBuffer(const FRegisterDMABufferArgs & Args)
```

AST · строки 257–293

```
259 Объявляет — FScopeLock ScopeLock{ &CriticalSection };
260 Если (!Args.Buffer)
262   Завершает вызов без значения
265 Если (!RegisteredBuffers.Contains(Args.Buffer))
269   Объявляет — FExternalBufferInfo BufferInfo;
270   Записывает в BufferInfo.Width значение Args.Width
271   Записывает в BufferInfo.Stride значение Args.Stride
272   Записывает в BufferInfo.Height значение Args.Height
273   Записывает в BufferInfo.SystemMemorySync значение MakeUnique<DVPSync>(SemaphoreAllocSize, SemaphoreAddressAlignment)
274   Записывает в BufferInfo.GPUMemorySync значение MakeUnique<DVPSync>(SemaphoreAllocSize, SemaphoreAddressAlignment)
279   Объявляет — DVPSysmemBufferDesc SystemMemoryBuffersDesc;
280   Записывает в SystemMemoryBuffersDesc.width значение Args.Width
281   Записывает в SystemMemoryBuffersDesc.height значение Args.Height
282   Записывает в SystemMemoryBuffersDesc.stride значение Args.Stride
283   Записывает в SystemMemoryBuffersDesc.size значение 0
284   Записывает в SystemMemoryBuffersDesc.format значение Args.PixelFormat == EPixelFormat::PF_8Bit ? DVP_BGRA : DVP_RGBA_INTEGER
285   Записывает в SystemMemoryBuffersDesc.type значение Args.PixelFormat == EPixelFormat::PF_8Bit ? DVP_UNSIGNED_BYTE : DVP_INT
286   Записывает в SystemMemoryBuffersDesc.bufAddr значение Args.Buffer
288   Вызывает DVP_CALL(dvpCreateBuffer(&SystemMemoryBuffersDesc, &BufferInfo.DVPHandle))
289   Вызывает DVP_CALL(BindBuffer_Impl(BufferInfo.DVPHandle))
291   Вызывает RegisteredBuffers.Add({ Args.Buffer, MoveTemp(BufferInfo) })
```

<a id="sym-455954"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::UnregisterBuffer

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 295 · function

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::UnregisterBuffer(void * InBuffer)
```

AST · строки 295–305

```
297 Объявляет — FScopeLock ScopeLock{ &CriticalSection };
298 Если (FExternalBufferInfo* BufferInfo = RegisteredBuffers.Find(InBuffer))
300   Объявляет — const uint32 BufferSize = BufferInfo->Height * BufferInfo->Stride;
301   Вызывает ClearBufferInfo(*BufferInfo)
303   Вызывает RegisteredBuffers.Remove(InBuffer)
```

<a id="sym-455955"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::RegisterTexture

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 307 · function

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::RegisterTexture(const FRegisterDMATextureArgs & Args)
```

AST · строки 307–318

```
309 Объявляет — FScopeLock ScopeLock{ &CriticalSection };
311 Если (!RegisteredTextures.Contains(Args.RHITexture))
313   Объявляет — FTextureInfo Info;
314   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CreateGPUResource_Impl)
315   Вызывает DVP_CALL(CreateGPUResource_Impl(Args, &Info))
316   Вызывает RegisteredTextures.Add({ Args.RHITexture, std::move(Info) })
```

<a id="sym-455956"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::UnregisterTexture

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 320 · function

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::UnregisterTexture(FRHITexture * InRHITexture)
```

AST · строки 320–334

```
322 Объявляет — FScopeLock ScopeLock{ &CriticalSection };
323 Если (FTextureInfo* TextureInfo = RegisteredTextures.Find(InRHITexture))
325   Вызывает DVP_CALL(dvpFreeBuffer(TextureInfo->DVPHandle))
326   Если (TextureInfo->External.Handle)
328     Ветка препроцессора — #if DVP_SUPPORTED_PLATFORM
329       Вызывает ::CloseHandle(TextureInfo->External.Handle)
332   Вызывает RegisteredTextures.Remove(InRHITexture)
```

<a id="sym-455957"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::ClearRegisteredTextures

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 336 · function

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::ClearRegisteredTextures()
```

AST · строки 336–353

```
338 Цикл — for (auto It = RegisteredTextures.CreateConstIterator(); It; ++It)
340   Если (It.Value().DVPHandle)
342     Вызывает dvpFreeBuffer(It.Value().DVPHandle)
343     Если (It.Value().External.Handle)
345       Ветка препроцессора — #if DVP_SUPPORTED_PLATFORM
346         Вызывает ::CloseHandle(It.Value().External.Handle)
352 Вызывает RegisteredTextures.Reset()
```

<a id="sym-455958"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::ClearRegisteredBuffers

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 355 · function

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::ClearRegisteredBuffers()
```

AST · строки 355–365

```
357 Перебор — for (TPair<void*, FExternalBufferInfo>& Pair : RegisteredBuffers)
359   Объявляет — const uint32 BufferSize = Pair.Value.Height * Pair.Value.Stride;
361   Вызывает ClearBufferInfo(Pair.Value)
364 Вызывает RegisteredBuffers.Reset()
```

<a id="sym-455959"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::LockTexture

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 367 · function

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::LockTexture(FRHITexture * InRHITexture)
```

AST с фрагментами · строки 367–377

```
369 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TEXT("LockTexture"))
370 Объявляет — FScopeLock ScopeLock{ &CriticalSection };
372 Если (FTextureInfo* TextureInfo = RegisteredTextures.Find(InRHITexture))
374   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("MapBufferWaitAPI_Impl (%" UINT64_FMT ")"), TextureInfo->DVPHandle))
375   Вызывает DVP_CALL(MapBufferWaitAPI_Impl(TextureInfo->DVPHandle))
```

<a id="sym-455960"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::UnlockTexture

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 379 · function

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::UnlockTexture(FRHITexture * InRHITexture)
```

AST с фрагментами · строки 379–390

```
381 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TEXT("UnlockTexture"))
382 Вызывает LOG_PERF(UnlockTexture)
384 Объявляет — FScopeLock ScopeLock{ &CriticalSection };
385 Если (FTextureInfo* TextureInfo = RegisteredTextures.Find(InRHITexture))
387   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("MapBufferEndAPI_Impl (%" UINT64_FMT ")"), TextureInfo->DVPHandle))
388   Вызывает DVP_CALL(MapBufferEndAPI_Impl(TextureInfo->DVPHandle))
```

<a id="sym-455961"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::GetBufferAlignment

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 392 · function

```
uint32 UE::GPUTextureTransfer::Private::FTextureTransferBase::GetBufferAlignment() const
```

AST · строки 392–395

```
394 Возвращает BufferAddressAlignment
```

<a id="sym-455962"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::GetTextureStride

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 397 · function

```
uint32 UE::GPUTextureTransfer::Private::FTextureTransferBase::GetTextureStride() const
```

AST · строки 397–400

```
399 Возвращает BufferGpuStrideAlignment
```

<a id="sym-455963"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::ClearBufferInfo

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 402 · function

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::ClearBufferInfo(FExternalBufferInfo & BufferInfo)
```

AST · строки 402–408

```
404 Вызывает DVP_CALL(UnbindBuffer_Impl(BufferInfo.DVPHandle))
405 Вызывает DVP_CALL(dvpDestroyBuffer(BufferInfo.DVPHandle))
406 Вызывает BufferInfo.SystemMemorySync.Reset()
407 Вызывает BufferInfo.GPUMemorySync.Reset()
```

<a id="sym-455964"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::MapBufferWaitAPI_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 410 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FTextureTransferBase::MapBufferWaitAPI_Impl(DVPBufferHandle Handle) const
```

AST с фрагментами · строки 410–414

```
412 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("dvpMapBufferWaitAPI (%" UINT64_FMT ")"), Handle))
413 Возвращает dvpMapBufferWaitAPI(Handle)
```

<a id="sym-455965"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::MapBufferEndAPI_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.cpp, строка 416 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FTextureTransferBase::MapBufferEndAPI_Impl(DVPBufferHandle Handle) const
```

AST с фрагментами · строки 416–420

```
418 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("dvpMapBufferEndAPI (%" UINT64_FMT ")"), Handle))
419 Возвращает dvpMapBufferEndAPI(Handle)
```

<a id="sym-455966"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::~FTextureTransferBase

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 19 · prototype

```
UE::GPUTextureTransfer::Private::FTextureTransferBase::~FTextureTransferBase()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-455967"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::WaitForGPU

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 22 · prototype

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::WaitForGPU(FRHITexture * InRHITexture)
```

[Разбор связанной реализации](symbols-0456.md#sym-455947)

Комментарий исходника

```
~ Begin ITextureTransfer interface
```

<a id="sym-455968"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::ThreadPrep

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 23 · prototype

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::ThreadPrep()
```

[Разбор связанной реализации](symbols-0456.md#sym-455948)

<a id="sym-455969"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::ThreadCleanup

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 24 · prototype

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::ThreadCleanup()
```

[Разбор связанной реализации](symbols-0456.md#sym-455949)

<a id="sym-455970"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::BeginSync

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 25 · prototype

```
bool UE::GPUTextureTransfer::Private::FTextureTransferBase::BeginSync(void * InBuffer,ETransferDirection TransferDirection)
```

[Разбор связанной реализации](symbols-0456.md#sym-455950)

<a id="sym-455971"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::EndSync

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 26 · prototype

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::EndSync(void * InBuffer)
```

[Разбор связанной реализации](symbols-0456.md#sym-455951)

<a id="sym-455972"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::TransferTexture

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 27 · prototype

```
bool UE::GPUTextureTransfer::Private::FTextureTransferBase::TransferTexture(void * InBuffer,FRHITexture * InRHITexture,ETransferDirection TransferDirection)
```

[Разбор связанной реализации](symbols-0456.md#sym-455952)

<a id="sym-455973"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::RegisterBuffer

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 28 · prototype

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::RegisterBuffer(const FRegisterDMABufferArgs & Args)
```

[Разбор связанной реализации](symbols-0456.md#sym-455953)

<a id="sym-455974"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::UnregisterBuffer

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 29 · prototype

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::UnregisterBuffer(void * InBuffer)
```

[Разбор связанной реализации](symbols-0456.md#sym-455954)

<a id="sym-455975"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::RegisterTexture

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 30 · prototype

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::RegisterTexture(const FRegisterDMATextureArgs & Args)
```

[Разбор связанной реализации](symbols-0456.md#sym-455955)

<a id="sym-455976"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::UnregisterTexture

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 31 · prototype

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::UnregisterTexture(FRHITexture * InRHITexture)
```

[Разбор связанной реализации](symbols-0456.md#sym-455956)

<a id="sym-455977"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::GetBufferAlignment

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 32 · prototype

```
uint32 UE::GPUTextureTransfer::Private::FTextureTransferBase::GetBufferAlignment() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455961)

<a id="sym-455978"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::GetTextureStride

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 33 · prototype

```
uint32 UE::GPUTextureTransfer::Private::FTextureTransferBase::GetTextureStride() const
```

[Разбор связанной реализации](symbols-0456.md#sym-455962)

<a id="sym-455979"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::LockTexture

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 34 · prototype

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::LockTexture(FRHITexture * InRHITexture)
```

[Разбор связанной реализации](symbols-0456.md#sym-455959)

<a id="sym-455980"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::UnlockTexture

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 35 · prototype

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::UnlockTexture(FRHITexture * InRHITexture)
```

[Разбор связанной реализации](symbols-0456.md#sym-455960)

<a id="sym-455981"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::Initialize

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 38 · prototype

```
bool UE::GPUTextureTransfer::Private::FTextureTransferBase::Initialize()
```

[Разбор связанной реализации](symbols-0456.md#sym-455945)

<a id="sym-455982"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::Uninitialize

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 39 · prototype

```
bool UE::GPUTextureTransfer::Private::FTextureTransferBase::Uninitialize()
```

[Разбор связанной реализации](symbols-0456.md#sym-455946)

<a id="sym-455983"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::DVPSync::DVPSync

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 45 · prototype

```
UE::GPUTextureTransfer::Private::FTextureTransferBase::DVPSync::DVPSync(uint32 SemaphoreAllocSize,uint32 SemaphoreAlignment)
```

[Разбор связанной реализации](symbols-0456.md#sym-455942)

<a id="sym-455984"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::DVPSync::~DVPSync

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 46 · prototype

```
UE::GPUTextureTransfer::Private::FTextureTransferBase::DVPSync::~DVPSync()
```

[Разбор связанной реализации](symbols-0456.md#sym-455943)

<a id="sym-455985"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::DVPSync::SetValue

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 53 · prototype

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::DVPSync::SetValue(uint32 Value)
```

[Разбор связанной реализации](symbols-0456.md#sym-455944)

<a id="sym-455986"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::Init_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 81 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FTextureTransferBase::Init_Impl()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-455987"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::GetConstants_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 82 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FTextureTransferBase::GetConstants_Impl(uint32 * OutBufferAddrAlignment,uint32 * OutBufferGPUStrideAlignment,uint32 * OutSemaphoreAddrAlignment,uint32 * OutSemaphoreAllocSize,uint32 * OutSemaphorePayloadOffset,uint32 * OutSemaphorePayloadSize) const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-455988"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::BindBuffer_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 83 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FTextureTransferBase::BindBuffer_Impl(DVPBufferHandle InBufferHandle) const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-455989"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::CreateGPUResource_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 84 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FTextureTransferBase::CreateGPUResource_Impl(const FRegisterDMATextureArgs & InArgs,FTextureInfo * OutTextureInfo) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-455990"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::UnbindBuffer_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 85 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FTextureTransferBase::UnbindBuffer_Impl(DVPBufferHandle InBufferHandle) const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-455991"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::CloseDevice_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 86 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FTextureTransferBase::CloseDevice_Impl() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-455992"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::MapBufferWaitAPI_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 87 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FTextureTransferBase::MapBufferWaitAPI_Impl(DVPBufferHandle InHandle) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455964)

<a id="sym-455993"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::MapBufferEndAPI_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 88 · prototype

```
DVPStatus UE::GPUTextureTransfer::Private::FTextureTransferBase::MapBufferEndAPI_Impl(DVPBufferHandle InHandle) const
```

[Разбор связанной реализации](symbols-0456.md#sym-455965)

<a id="sym-455994"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::ClearBufferInfo

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 91 · prototype

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::ClearBufferInfo(FExternalBufferInfo & BufferInfo)
```

[Разбор связанной реализации](symbols-0456.md#sym-455963)

<a id="sym-455995"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::ClearRegisteredTextures

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 92 · prototype

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::ClearRegisteredTextures()
```

[Разбор связанной реализации](symbols-0456.md#sym-455957)

<a id="sym-455996"></a>

## UE::GPUTextureTransfer::Private::FTextureTransferBase::ClearRegisteredBuffers

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/TextureTransferBase.h, строка 93 · prototype

```
void UE::GPUTextureTransfer::Private::FTextureTransferBase::ClearRegisteredBuffers()
```

[Разбор связанной реализации](symbols-0456.md#sym-455958)

<a id="sym-455997"></a>

## UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::Init_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/VulkanTextureTransfer.cpp, строка 15 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::Init_Impl()
```

AST · строки 15–26

```
17 Объявляет — IVulkanDynamicRHI* VulkanRHI = GetIVulkanDynamicRHI();
19 Записывает в VulkanDevice значение VulkanRHI->RHIGetVkDevice()
20 Записывает в VulkanQueue значение VulkanRHI->RHIGetGraphicsVkQueue()
22 Объявляет — uint8 RHIDeviceUUID[16] {};
23 Вызывает FMemory::Memcpy(RHIDeviceUUID, VulkanRHI->RHIGetVulkanDeviceUUID(), 16)
25 Возвращает dvpInitVkDevice(VulkanDevice, 0, RHIDeviceUUID)
```

<a id="sym-455998"></a>

## UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::GetConstants_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/VulkanTextureTransfer.cpp, строка 28 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::GetConstants_Impl(uint32 * OutBufferAddrAlignment,uint32 * OutBufferGPUStrideAlignment,uint32 * OutSemaphoreAddrAlignment,uint32 * OutSemaphoreAllocSize,uint32 * OutSemaphorePayloadOffset,uint32 * OutSemaphorePayloadSize) const
```

AST · строки 28–37

```
30 Если (!VulkanDevice)
32   Возвращает DVP_STATUS_ERROR
35 Возвращает dvpGetRequiredConstantsVkDevice(OutBufferAddrAlignment, OutBufferGPUStrideAlignment, OutSemaphoreAddrAlignment, OutSemaphoreAllocSize, OutSemaphorePayloadOffset, OutSemaphorePayloadSize, VulkanDevice)
```

<a id="sym-455999"></a>

## UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::CloseDevice_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/VulkanTextureTransfer.cpp, строка 39 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::CloseDevice_Impl() const
```

AST · строки 39–47

```
41 Если (!VulkanDevice)
43   Возвращает DVP_STATUS_ERROR
46 Возвращает dvpCloseVkDevice(VulkanDevice)
```

<a id="sym-456000"></a>

## UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::BindBuffer_Impl

Plugins/Media/MediaIOFramework/Source/GPUTextureTransfer/Private/VulkanTextureTransfer.cpp, строка 49 · function

```
DVPStatus UE::GPUTextureTransfer::Private::FVulkanTextureTransfer::BindBuffer_Impl(DVPBufferHandle InBufferHandle) const
```

AST · строки 49–57

```
51 Если (!VulkanDevice)
53   Возвращает DVP_STATUS_ERROR
56 Возвращает dvpBindToVkDevice(InBufferHandle, VulkanDevice)
```

