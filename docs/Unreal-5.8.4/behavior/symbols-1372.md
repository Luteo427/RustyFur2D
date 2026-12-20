# Записи 1371001–1372000

[По модулям](README.md) · [Предыдущий том](symbols-1371.md) · [Следующий том](symbols-1373.md)

<a id="sym-1371001"></a>

## FImageUtils::ThumbnailCompressImageArray

Source/Runtime/Engine/Public/ImageUtils.h, строка 316 · prototype

```
void FImageUtils::ThumbnailCompressImageArray(int32 ImageWidth,int32 ImageHeight,const TArray<FColor> & SrcData,TArray<uint8> & DstData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329161)

Комментарий исходника

```
Compress image to thumbnail enabled format (png or jpg) uint8 array.

@param ImageHeight		Source image width.
@param ImageWidth		Source image height.
@param SrcData			Raw image array.
@param DstData			compressed image array.
```

<a id="sym-1371002"></a>

## FImageUtils::CompressImageArray

Source/Runtime/Engine/Public/ImageUtils.h, строка 319 · function

```
void FImageUtils::CompressImageArray(int32 ImageWidth,int32 ImageHeight,const TArray<FColor> & SrcData,TArray<uint8> & DstData)
```

Передаёт управление ThumbnailCompressImageArray с аргументами ImageWidth,ImageHeight,SrcData,DstData. Сам вызов записан как отдельная инструкция.

AST · строки 319–322

```
321 Вызывает ThumbnailCompressImageArray(ImageWidth,ImageHeight,SrcData,DstData)
```

<a id="sym-1371003"></a>

## FImageUtils::PNGCompressImageArray

Source/Runtime/Engine/Public/ImageUtils.h, строка 334 · prototype

```
void FImageUtils::PNGCompressImageArray(int32 ImageWidth,int32 ImageHeight,const TArrayView64<const FColor> & SrcData,TArray64<uint8> & DstData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329162)

Комментарий исходника

```
Compress image to PNG format uint8 array.
deprecated, use CompressImage instead

@param ImageHeight		Source image width.
@param ImageWidth		Source image height.
@param SrcData			Raw image array.
@param DstData			compressed image array.
```

<a id="sym-1371004"></a>

## FImageUtils::CreateCheckerboardTexture

Source/Runtime/Engine/Public/ImageUtils.h, строка 344 · prototype

```
UTexture2D * FImageUtils::CreateCheckerboardTexture(FColor ColorOne=FColor (64,64,64),FColor ColorTwo=FColor (128,128,128),int32 CheckerSize=32)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329163)

Комментарий исходника

```
Creates a new UTexture2D with a checkerboard pattern.

@param ColorOne		The color of half of the squares.
@param ColorTwo		The color of the other half of the squares.
@param CheckerSize	The size in pixels of each side of the texture.
```

<a id="sym-1371005"></a>

## FImageUtils::CreateCheckerboardTexture2DArray

Source/Runtime/Engine/Public/ImageUtils.h, строка 355 · prototype

```
UTexture2DArray * FImageUtils::CreateCheckerboardTexture2DArray(FColor ColorOne=FColor (64,64,64),FColor ColorTwo=FColor (128,128,128),int32 CheckerSize=32,int32 ArraySize=1)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329164)

Комментарий исходника

```
Creates a new UTexture2DArray with a checkerboard pattern.

@param ColorOne		The color of half of the squares.
@param ColorTwo		The color of the other half of the squares.
@param CheckerSize	The size in pixels of each side of the texture.
@param ArraySize		The number of elements in the array.
```

<a id="sym-1371006"></a>

## FImageUtils::CreateCheckerboardCubeTexture

Source/Runtime/Engine/Public/ImageUtils.h, строка 365 · prototype

```
UTextureCube * FImageUtils::CreateCheckerboardCubeTexture(FColor ColorOne=FColor (64,64,64),FColor ColorTwo=FColor (128,128,128),int32 CheckerSize=32)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329165)

Комментарий исходника

```
Creates a new UTextureCube with a checkerboard pattern.

@param ColorOne		The color of half of the squares.
@param ColorTwo		The color of the other half of the squares.
@param CheckerSize	The size in pixels of each side of the texture.
```

<a id="sym-1371007"></a>

## FImageUtils::CreateCheckerboardTextureCubeArray

Source/Runtime/Engine/Public/ImageUtils.h, строка 376 · prototype

```
UTextureCubeArray * FImageUtils::CreateCheckerboardTextureCubeArray(FColor ColorOne=FColor (64,64,64),FColor ColorTwo=FColor (128,128,128),int32 CheckerSize=32,int32 ArraySize=1)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329166)

Комментарий исходника

```
Creates a new UTextureCubeArray with a checkerboard pattern.

@param ColorOne		The color of half of the squares.
@param ColorTwo		The color of the other half of the squares.
@param CheckerSize	The size in pixels of each side of the texture.
@param ArraySize		The number of elements in the array.
```

<a id="sym-1371008"></a>

## FImageUtils::CreateCheckerboardVolumeTexture

Source/Runtime/Engine/Public/ImageUtils.h, строка 386 · prototype

```
UVolumeTexture * FImageUtils::CreateCheckerboardVolumeTexture(FColor ColorOne=FColor (64,64,64),FColor ColorTwo=FColor (128,128,128),int32 CheckerSize=16)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329167)

Комментарий исходника

```
Creates a new UVolumeTexture with a checkerboard pattern.

@param ColorOne		The color of half of the squares.
@param ColorTwo		The color of the other half of the squares.
@param CheckerSize	The size in pixels of each side of the texture.
```

<a id="sym-1371009"></a>

## FImageUtils::ExportRenderTarget2DAsHDR

Source/Runtime/Engine/Public/ImageUtils.h, строка 398 · prototype

```
bool FImageUtils::ExportRenderTarget2DAsHDR(UTextureRenderTarget2D * TexRT,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329174)

Комментарий исходника

```
Exports a UTextureRenderTarget2D as an HDR image on the disk.
HDR is very low quality, prefer EXR or PNG instead
Deprecated.  Prefer GetRenderTargetImage.

@param TexRT		The render target to export
@param Ar			Archive to fill with data.
@return			Export operation success or failure.
```

<a id="sym-1371010"></a>

## FImageUtils::ExportRenderTarget2DAsEXR

Source/Runtime/Engine/Public/ImageUtils.h, строка 409 · prototype

```
bool FImageUtils::ExportRenderTarget2DAsEXR(UTextureRenderTarget2D * TexRT,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329176)

Комментарий исходника

```
Exports a UTextureRenderTarget2D as a EXR image on the disk.
Deprecated.  Prefer GetRenderTargetImage.

@param TexRT		The render target to export
@param Ar		Archive to fill with data.
@return			Export operation success or failure.
```

<a id="sym-1371011"></a>

## FImageUtils::ExportRenderTarget2DAsPNG

Source/Runtime/Engine/Public/ImageUtils.h, строка 420 · prototype

```
bool FImageUtils::ExportRenderTarget2DAsPNG(UTextureRenderTarget2D * TexRT,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329175)

Комментарий исходника

```
Exports a UTextureRenderTarget2D as a PNG image on the disk.
Deprecated.  Prefer GetRenderTargetImage.

@param TexRT		The render target to export
@param Ar		Archive to fill with data.
@return			Export operation success or failure.
```

<a id="sym-1371012"></a>

## FImageUtils::ExportTexture2DAsHDR

Source/Runtime/Engine/Public/ImageUtils.h, строка 432 · prototype

```
bool FImageUtils::ExportTexture2DAsHDR(UTexture2D * TexRT,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329177)

Комментарий исходника

```
Exports a UTexture2D as an HDR image on the disk.
Deprecated.  Prefer GetTexture2DSourceImage + SaveImage. 
HDR is very low quality, prefer EXR or PNG instead

@param TexRT		The texture to export
@param Ar			Archive to fill with data.
@return			Export operation success or failure.
```

<a id="sym-1371013"></a>

## FImageUtils::ImportFileAsTexture2D

Source/Runtime/Engine/Public/ImageUtils.h, строка 440 · prototype

```
UTexture2D * FImageUtils::ImportFileAsTexture2D(const FString & Filename)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329179)

Комментарий исходника

```
Imports a texture file from disk and creates Texture2D from it

note this make a Transient / PlatformData only Texture (no TextureSource)
```

<a id="sym-1371014"></a>

## FImageUtils::ImportBufferAsTexture2D

Source/Runtime/Engine/Public/ImageUtils.h, строка 448 · prototype

```
UTexture2D * FImageUtils::ImportBufferAsTexture2D(TArrayView64<const uint8> Buffer)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329180)

Комментарий исходника

```
Imports a texture a buffer and creates Texture2D from it

note this make a Transient / PlatformData only Texture (no TextureSource)
```

<a id="sym-1371015"></a>

## FImageUtils::ImportBufferAsTexture2D

Source/Runtime/Engine/Public/ImageUtils.h, строка 449 · prototype

```
UTexture2D * FImageUtils::ImportBufferAsTexture2D(const TArray<uint8> & Buffer)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329182)

<a id="sym-1371016"></a>

## FImageUtils::ExportRenderTargetCubeAsHDR

Source/Runtime/Engine/Public/ImageUtils.h, строка 460 · prototype

```
bool FImageUtils::ExportRenderTargetCubeAsHDR(UTextureRenderTargetCube * TexRT,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329183)

Комментарий исходника

```
Exports a UTextureRenderTargetCube as an HDR image on the disk.
this does GenerateLongLatUnwrap

@param TexRT		The render target cube to export
@param Ar			Archive to fill with data.
@return			Export operation success or failure.
```

<a id="sym-1371017"></a>

## FImageUtils::ExportTextureCubeAsHDR

Source/Runtime/Engine/Public/ImageUtils.h, строка 471 · prototype

```
bool FImageUtils::ExportTextureCubeAsHDR(UTextureCube * TexRT,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329184)

Комментарий исходника

```
Exports a UTextureCube as an HDR image on the disk.
this does GenerateLongLatUnwrap

@param TexRT		The texture cube to export
@param Ar			Archive to fill with data.
@return			Export operation success or failure.
```

<a id="sym-1371018"></a>

## FImageUtils::GetRawData

Source/Runtime/Engine/Public/ImageUtils.h, строка 474 · prototype

```
bool FImageUtils::GetRawData(UTextureRenderTarget2D * TexRT,TArray64<uint8> & RawData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329151)

<a id="sym-1371019"></a>

## FImageUtils::GetRenderTargetImage

Source/Runtime/Engine/Public/ImageUtils.h, строка 484 · prototype

```
bool FImageUtils::GetRenderTargetImage(UTextureRenderTarget * TexRT,FImage & OutImage)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329152)

Комментарий исходника

```
Get the contents of a RenderTarget into an Image

@param TexRT		The texture rendertarget to copy from
@param OutImage	Filled with the image, allocated as needed

Works for Cubes, Volumes, etc.  (fills Image slices)
```

<a id="sym-1371020"></a>

## FImageUtils::GetRenderTargetImage

Source/Runtime/Engine/Public/ImageUtils.h, строка 485 · prototype

```
bool FImageUtils::GetRenderTargetImage(UTextureRenderTarget * TexRT,FImage & OutImage,const FIntRect & Rect)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329153)

<a id="sym-1371021"></a>

## FInGameCycleHistory::FInGameCycleHistory

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 10 · function

```
FInGameCycleHistory::FInGameCycleHistory()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает Reset()
```

<a id="sym-1371022"></a>

## FInGameCycleHistory::FInGameCycleHistory

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 15 · function

```
FInGameCycleHistory::FInGameCycleHistory(int32 InNumSamples)
```

AST · строки 15–19

```
17 Вызывает FrameCycles.SetNumZeroed(InNumSamples)
18 Вызывает Reset()
```

<a id="sym-1371023"></a>

## FInGameCycleHistory::Reset

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 21 · function

```
void FInGameCycleHistory::Reset()
```

AST · строки 21–30

```
23 Записывает в CurrFrameCycles значение 0
24 Объявляет — int32 NumSamples = FrameCycles.Num();
25 Вызывает FrameCycles.Reset(NumSamples)
26 Вызывает FrameCycles.SetNumZeroed(NumSamples)
27 Записывает в TotalCycles значение 0
28 Записывает в CachedAverageCycles значение 0
29 Записывает в FrameIdx значение 0
```

<a id="sym-1371024"></a>

## FInGameCycleHistory::AddCycles

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 46 · function

```
void FInGameCycleHistory::AddCycles(uint64 NewCycles)
```

AST · строки 46–49

```
48 Обновляет CurrFrameCycles операцией += с NewCycles
```

<a id="sym-1371025"></a>

## FInGameCycleHistory::GetAverageCycles

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 51 · function

```
uint64 FInGameCycleHistory::GetAverageCycles() const
```

Возвращает результат CachedAverageCycles.Load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает CachedAverageCycles.Load()
```

<a id="sym-1371026"></a>

## FInGameCycleHistory::NextFrame

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 57 · prototype

```
void FInGameCycleHistory::NextFrame()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329199)

Комментарий исходника

```
Places the current data on the history and advances to the next frame index. Not thread safe.
```

<a id="sym-1371027"></a>

## FInGamePerformanceTracker::FInGamePerformanceTracker

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 78 · prototype

```
FInGamePerformanceTracker::FInGamePerformanceTracker()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329200)

<a id="sym-1371028"></a>

## FInGamePerformanceTracker::FInGamePerformanceTracker

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 79 · prototype

```
FInGamePerformanceTracker::FInGamePerformanceTracker(uint32 FrameHistorySize)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329201)

<a id="sym-1371029"></a>

## FInGamePerformanceTracker::Tick

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 81 · prototype

```
void FInGamePerformanceTracker::Tick()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329202)

<a id="sym-1371030"></a>

## FInGamePerformanceTracker::AddCycles

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 84 · function

```
void FInGamePerformanceTracker::AddCycles(uint32 Cycles)
```

Возвращает результат History.AddCycles с аргументами Cycles. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает History.AddCycles(Cycles)
```

<a id="sym-1371031"></a>

## FInGamePerformanceTracker::GetAverageTimeSeconds

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 89 · function

```
double FInGamePerformanceTracker::GetAverageTimeSeconds() const
```

AST · строки 89–92

```
91 Возвращает FPlatformTime::ToSeconds64(History.GetAverageCycles())
```

<a id="sym-1371032"></a>

## FInGamePerformanceTracker::EnterTimedSection

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 95 · prototype

```
void FInGamePerformanceTracker::EnterTimedSection()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329203)

Комментарий исходника

```
Enters a timed section of code. Can be re-entrant and will take the first entry point time. Only callable from game thread.
```

<a id="sym-1371033"></a>

## FInGamePerformanceTracker::ExitTimedSection

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 98 · prototype

```
void FInGamePerformanceTracker::ExitTimedSection()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329204)

Комментарий исходника

```
Enters a timed section of code. Can be re-entrant and will take the final exit point time. Only callable from game thread.
```

<a id="sym-1371034"></a>

## FInGameCycleCounter::FInGameCycleCounter

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 112 · function

```
FInGameCycleCounter::FInGameCycleCounter(FInGamePerformanceTracker * InTracker)
```

AST · строки 112–116

```
113 Инициализирует — : Tracker(InTracker) , BeginCycles(0)
115 Пустое тело функции.
```

<a id="sym-1371035"></a>

## FInGameCycleCounter::Begin

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 118 · function

```
void FInGameCycleCounter::Begin()
```

AST · строки 118–132

```
120 Если (Tracker && FInGamePerformanceTracker::CachedEnabled)
122   Если (IsInGameThread())
124     Вызывает Tracker->EnterTimedSection()
126   Иначе
129     Записывает в BeginCycles значение FPlatformTime::Cycles()
```

<a id="sym-1371036"></a>

## FInGameCycleCounter::End

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 133 · function

```
void FInGameCycleCounter::End()
```

AST · строки 133–149

```
135 Если (Tracker && FInGamePerformanceTracker::CachedEnabled)
137   Если (IsInGameThread())
139     Вызывает Tracker->ExitTimedSection()
141   Иначе
144     Объявляет — uint32 Cycles = FPlatformTime::Cycles() - BeginCycles;
145     Вызывает Tracker->AddCycles(Cycles)
146     Записывает в BeginCycles значение 0
```

<a id="sym-1371037"></a>

## FInGameScopedCycleCounter::FInGameScopedCycleCounter

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 172 · prototype

```
FInGameScopedCycleCounter::FInGameScopedCycleCounter(class UWorld * InWorld,EInGamePerfTrackers Tracker,EInGamePerfTrackerThreads TrackerThread,bool bEnabled)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329205)

<a id="sym-1371038"></a>

## FInGameScopedCycleCounter::~FInGameScopedCycleCounter

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 173 · prototype

```
FInGameScopedCycleCounter::~FInGameScopedCycleCounter()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329206)

<a id="sym-1371039"></a>

## FWorldInGamePerformanceTrackers::FWorldInGamePerformanceTrackers

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 184 · prototype

```
FWorldInGamePerformanceTrackers::FWorldInGamePerformanceTrackers()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329207)

<a id="sym-1371040"></a>

## FWorldInGamePerformanceTrackers::~FWorldInGamePerformanceTrackers

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 185 · prototype

```
FWorldInGamePerformanceTrackers::~FWorldInGamePerformanceTrackers()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329208)

<a id="sym-1371041"></a>

## FWorldInGamePerformanceTrackers::GetInGamePerformanceTracker

Source/Runtime/Engine/Public/InGamePerformanceTracker.h, строка 187 · function

```
FInGamePerformanceTracker & FWorldInGamePerformanceTrackers::GetInGamePerformanceTracker(EInGamePerfTrackers InTracker,EInGamePerfTrackerThreads InThread)
```

Границы Ctags · строки 187–195

```
190 Объявляет — int32 Tracker = (int32)InTracker;
191 Объявляет — int32 Thread = (int32)InThread;
192 Вызывает check(Tracker >= 0 && Tracker < (int32)EInGamePerfTrackers::Num)
193 Вызывает check(Thread >= 0 && Thread < (int32)EInGamePerfTrackerThreads::Num)
194 Возвращает InGamePerformanceTrackers[Tracker][Thread]
```

<a id="sym-1371042"></a>

## FInputKeyEventArgs::FInputKeyEventArgs

Source/Runtime/Engine/Public/InputKeyEventArgs.h, строка 25 · prototype

```
FInputKeyEventArgs::FInputKeyEventArgs()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1371043"></a>

## FInputKeyEventArgs::FInputKeyEventArgs

Source/Runtime/Engine/Public/InputKeyEventArgs.h, строка 40 · prototype

```
FInputKeyEventArgs::FInputKeyEventArgs(FViewport * InViewport,const FInputDeviceId InInputDevice,const FKey & InKey,const EInputEvent InEvent,const float InAmountDepressed,const bool bInIsTouchEvent,const uint64 InEventTimestamp)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329277)

Комментарий исходника

```
Construct a FInputKeyEventArgs based on data acquired from the Slate input events.
These event args are used to translate from Slate input event arguments into a
standardized form for the ViewportClient and then the rest of the gameplay framework.

@param InViewport		The viewport which the axis movement is from.
@param InInputDevice		The input device that triggered this axis movement
@param InKey				The name of the axis which moved.
@param InEvent			The key event that these args represent.
@param InAmountDepressed	For axis events, the amount that the key is depressed
@param bInIsTouchEvent	True if this event represents a touch input
@param InEventTimestamp	The timestamp of when this input event was originally polled in the form of CPU cycles.
```

<a id="sym-1371044"></a>

## FInputKeyEventArgs::FInputKeyEventArgs

Source/Runtime/Engine/Public/InputKeyEventArgs.h, строка 60 · function

```
FInputKeyEventArgs::FInputKeyEventArgs(FViewport * InViewport,const FInputDeviceId InInputDevice,const FKey & InKey,const EInputEvent InEvent,const uint64 InEventTimestamp)
```

AST · строки 60–75

```
66 Инициализирует — : FInputKeyEventArgs( InViewport, InInputDevice, InKey, InEvent, /*AmountDepressed*/1.0f, /*bIsTouch*/ false, InEventTimestamp)
74 Пустое тело функции.
```

<a id="sym-1371045"></a>

## FInputKeyEventArgs::FInputKeyEventArgs

Source/Runtime/Engine/Public/InputKeyEventArgs.h, строка 88 · function

```
FInputKeyEventArgs::FInputKeyEventArgs(FViewport * InViewport,const FInputDeviceId InInputDevice,const FKey & InKey,const float InDelta,const float InDeltaTime,const int32 InNumSamples,const uint64 InEventTimestamp)
```

AST · строки 88–107

```
96 Инициализирует — : FInputKeyEventArgs( InViewport, InInputDevice, InKey, IE_Axis, /*AmountDepressed*/InDelta, /*bIsTouchEvent*/ false, InEventTimestamp)
105 Записывает в DeltaTime значение InDeltaTime
106 Записывает в NumSamples значение InNumSamples
```

<a id="sym-1371046"></a>

## FInputKeyEventArgs::FInputKeyEventArgs

Source/Runtime/Engine/Public/InputKeyEventArgs.h, строка 118 · function

```
FInputKeyEventArgs::FInputKeyEventArgs(const FInputDeviceId InInputDevice,const FKey & InKey,const EInputEvent InEvent,const FVector2D & InAmountDepressed2D,const uint64 InEventTimestamp)
```

AST · строки 118–134

```
124 Инициализирует — : FInputKeyEventArgs( /*Viewport*/ nullptr, InInputDevice, InKey, InEvent, /*AmountDepressed*/ 0.0f, /*bIsTouchEvent*/ false, InEventTimestamp)
133 Записывает в AmountDepressed2D значение InAmountDepressed2D
```

<a id="sym-1371047"></a>

## FInputKeyEventArgs::CreateSimulated

Source/Runtime/Engine/Public/InputKeyEventArgs.h, строка 136 · prototype

```
FInputKeyEventArgs FInputKeyEventArgs::CreateSimulated(const FKey & InKey,const EInputEvent InEvent,const float AmountDepressed,const int32 InNumSamplesOverride=-1,const FInputDeviceId InputDevice=INPUTDEVICEID_NONE,const bool bIsTouchEvent=false,FViewport * Viewport=nullptr)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329278)

<a id="sym-1371048"></a>

## FInputKeyEventArgs::IsGamepad

Source/Runtime/Engine/Public/InputKeyEventArgs.h, строка 151 · function

```
bool FInputKeyEventArgs::IsGamepad() const
```

Возвращает результат Key.IsGamepadKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает Key.IsGamepadKey()
```

<a id="sym-1371049"></a>

## FInputKeyEventArgs::IsSimulatedInput

Source/Runtime/Engine/Public/InputKeyEventArgs.h, строка 153 · function

```
bool FInputKeyEventArgs::IsSimulatedInput() const
```

AST · строки 153–153

```
153 Возвращает bIsSimulatedInput
```

<a id="sym-1371050"></a>

## FInputKeyEventArgs::GetPlatformUser

Source/Runtime/Engine/Public/InputKeyEventArgs.h, строка 158 · prototype

```
FPlatformUserId FInputKeyEventArgs::GetPlatformUser() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329279)

Комментарий исходника

```
@return The platform user which this input event originated from based on its input device.
```

<a id="sym-1371051"></a>

## InstanceDataManagerSourceInterface::InstanceDataManagerMarkDirty

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 51 · prototype

```
void InstanceDataManagerSourceInterface::InstanceDataManagerMarkDirty(FDirtyType DirtyFlags)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371052"></a>

## InstanceDataManagerSourceInterface::GetInstanceDataSourceDesc

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 56 · prototype

```
FInstanceDataManagerSourceDataDesc InstanceDataManagerSourceInterface::GetInstanceDataSourceDesc()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371053"></a>

## FInstanceDataManager::FInstanceDataManager

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 71 · prototype

```
FInstanceDataManager::FInstanceDataManager(UPrimitiveComponent * InPrimitiveComponent)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329293)

Комментарий исходника

```
ENGINE_API FInstanceDataManager(IInstanceDataProvider* InInstanceDataProvider);
```

<a id="sym-1371054"></a>

## FInstanceDataManager::Add

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 92 · prototype

```
FPrimitiveInstanceId FInstanceDataManager::Add(int32 InInstanceAddAtIndex)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329294)

<a id="sym-1371055"></a>

## FInstanceDataManager::RemoveAtSwap

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 93 · prototype

```
void FInstanceDataManager::RemoveAtSwap(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329295)

<a id="sym-1371056"></a>

## FInstanceDataManager::RemoveAt

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 94 · prototype

```
void FInstanceDataManager::RemoveAt(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329296)

<a id="sym-1371057"></a>

## FInstanceDataManager::TransformChanged

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 96 · prototype

```
void FInstanceDataManager::TransformChanged(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329297)

<a id="sym-1371058"></a>

## FInstanceDataManager::TransformChanged

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 97 · prototype

```
void FInstanceDataManager::TransformChanged(FPrimitiveInstanceId InstanceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329298)

<a id="sym-1371059"></a>

## FInstanceDataManager::TransformsChangedAll

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 98 · prototype

```
void FInstanceDataManager::TransformsChangedAll()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329299)

<a id="sym-1371060"></a>

## FInstanceDataManager::CustomDataChanged

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 100 · prototype

```
void FInstanceDataManager::CustomDataChanged(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329300)

<a id="sym-1371061"></a>

## FInstanceDataManager::SkinningDataChanged

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 102 · prototype

```
void FInstanceDataManager::SkinningDataChanged(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329301)

<a id="sym-1371062"></a>

## FInstanceDataManager::BakedLightingDataChanged

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 104 · prototype

```
void FInstanceDataManager::BakedLightingDataChanged(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329302)

<a id="sym-1371063"></a>

## FInstanceDataManager::BakedLightingDataChangedAll

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 105 · prototype

```
void FInstanceDataManager::BakedLightingDataChangedAll()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329303)

<a id="sym-1371064"></a>

## FInstanceDataManager::NumCustomDataChanged

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 107 · prototype

```
void FInstanceDataManager::NumCustomDataChanged()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329304)

<a id="sym-1371065"></a>

## FInstanceDataManager::EditorDataChangedAll

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 110 · prototype

```
void FInstanceDataManager::EditorDataChangedAll()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329305)

<a id="sym-1371066"></a>

## FInstanceDataManager::PrimitiveTransformChanged

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 113 · prototype

```
void FInstanceDataManager::PrimitiveTransformChanged()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329306)

<a id="sym-1371067"></a>

## FInstanceDataManager::ClearInstances

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 115 · prototype

```
void FInstanceDataManager::ClearInstances()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329307)

<a id="sym-1371068"></a>

## FInstanceDataManager::HasAnyInstanceChanges

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 117 · prototype

```
bool FInstanceDataManager::HasAnyInstanceChanges() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329308)

<a id="sym-1371069"></a>

## FInstanceDataManager::HasAnyChanges

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 123 · function

```
bool FInstanceDataManager::HasAnyChanges() const
```

AST · строки 123–123

```
123 Возвращает GetState() != ETrackingState::Disabled && (GetState() != ETrackingState::Tracked || HasAnyInstanceChanges())
```

<a id="sym-1371070"></a>

## FInstanceDataManager::FlushChanges

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 129 · prototype

```
bool FInstanceDataManager::FlushChanges(FInstanceDataManagerSourceDataDesc && ComponentData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329315)

Комментарий исходника

```
Queries the tracker for changes and builds an update build command to enqueue to the render thread. 
The ComponentData supplies source data through a callback as needed.
```

<a id="sym-1371071"></a>

## FInstanceDataManager::ClearChangeTracking

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 134 · prototype

```
void FInstanceDataManager::ClearChangeTracking()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329319)

Комментарий исходника

```
Clear all tracked changes (will result in a full update when next one is flushed)
```

<a id="sym-1371072"></a>

## FInstanceDataManager::GetMaxAllocatedInstanceId

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 136 · prototype

```
int32 FInstanceDataManager::GetMaxAllocatedInstanceId() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329320)

<a id="sym-1371073"></a>

## FInstanceDataManager::GetState

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 138 · function

```
ETrackingState FInstanceDataManager::GetState() const
```

AST · строки 138–138

```
138 Возвращает TrackingState
```

<a id="sym-1371074"></a>

## FInstanceDataManager::GetOrCreateProxy

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 140 · prototype

```
TSharedPtr<FInstanceDataSceneProxy,ESPMode::ThreadSafe> FInstanceDataManager::GetOrCreateProxy()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329328)

<a id="sym-1371075"></a>

## FInstanceDataManager::GetProxy

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 141 · prototype

```
TSharedPtr<FInstanceDataSceneProxy,ESPMode::ThreadSafe> FInstanceDataManager::GetProxy()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329329)

<a id="sym-1371076"></a>

## FInstanceDataManager::ValidateMapping

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 144 · prototype

```
void FInstanceDataManager::ValidateMapping() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329330)

<a id="sym-1371077"></a>

## FInstanceDataManager::ValidateMapping

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 146 · function

```
void FInstanceDataManager::ValidateMapping() const
```

Границы Ctags · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-1371078"></a>

## FInstanceDataManager::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 150 · prototype

```
void FInstanceDataManager::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform,FInstanceDataManagerSourceDataDesc && ComponentData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329334)

<a id="sym-1371079"></a>

## FInstanceDataManager::WriteCookedRenderData

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 151 · prototype

```
void FInstanceDataManager::WriteCookedRenderData(FArchive & Ar,FInstanceDataManagerSourceDataDesc && ComponentData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329338)

<a id="sym-1371080"></a>

## FInstanceDataManager::ReadCookedRenderData

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 153 · prototype

```
void FInstanceDataManager::ReadCookedRenderData(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329339)

<a id="sym-1371081"></a>

## FInstanceDataManager::Serialize

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 157 · prototype

```
void FInstanceDataManager::Serialize(FArchive & Ar,bool bCooked)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329340)

<a id="sym-1371082"></a>

## FInstanceDataManager::Optimize

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 164 · prototype

```
TArray<int32> FInstanceDataManager::Optimize(FInstanceDataManagerSourceDataDesc && ComponentData,bool bShouldRetainIdMap)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329341)

Комментарий исходника

```
Compute the instance order used to build the instance hierarchy (spatial hashes) and return the reordering needed for this.
This should be used by the data source (i.e., UComponent etc) to reorder the source instance buffers.
Returns a reordering table where each index stores the old index for the given new index.
```

<a id="sym-1371083"></a>

## FInstanceDataManager::GetAllocatedSize

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 168 · prototype

```
SIZE_T FInstanceDataManager::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329331)

<a id="sym-1371084"></a>

## FInstanceDataManager::ShouldUsePrecomputed

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 171 · prototype

```
bool FInstanceDataManager::ShouldUsePrecomputed()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329332)

<a id="sym-1371085"></a>

## FInstanceDataManager::CreateExplicitIdentityMapping

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 173 · prototype

```
void FInstanceDataManager::CreateExplicitIdentityMapping()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329321)

<a id="sym-1371086"></a>

## FInstanceDataManager::MarkChangeHelper

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 178 · prototype

```
void FInstanceDataManager::MarkChangeHelper(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329322)

<a id="sym-1371087"></a>

## FInstanceDataManager::MarkChangeHelper

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 180 · prototype

```
void FInstanceDataManager::MarkChangeHelper(FPrimitiveInstanceId InstanceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329323)

<a id="sym-1371088"></a>

## FInstanceDataManager::MarkComponentRenderInstancesDirty

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 182 · prototype

```
void FInstanceDataManager::MarkComponentRenderInstancesDirty()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329324)

<a id="sym-1371089"></a>

## FInstanceDataManager::HasIdentityMapping

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 184 · prototype

```
bool FInstanceDataManager::HasIdentityMapping() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329325)

<a id="sym-1371090"></a>

## FInstanceDataManager::FreeInstanceId

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 186 · prototype

```
void FInstanceDataManager::FreeInstanceId(FPrimitiveInstanceId InstanceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329326)

<a id="sym-1371091"></a>

## FInstanceDataManager::GatherDefaultData

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 189 · prototype

```
void FInstanceDataManager::GatherDefaultData(const FInstanceDataManagerSourceDataDesc & ComponentData,FInstanceUpdateChangeSet & ChangeSet) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329312)

<a id="sym-1371092"></a>

## FInstanceDataManager::InitChangeSet

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 194 · prototype

```
void FInstanceDataManager::InitChangeSet(const FInstanceDataManagerSourceDataDesc & ComponentData,FInstanceUpdateChangeSet & ChangeSet) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329313)

Комментарий исходника

```
Initialize a chage set from the component data & manager state but not using any delta information or updating tracked state.
```

<a id="sym-1371093"></a>

## FInstanceDataManager::InitChangeSet

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 196 · prototype

```
void FInstanceDataManager::InitChangeSet(const struct FChangeDesc2 & ChangeDesc,const FInstanceDataManagerSourceDataDesc & ComponentData,FInstanceUpdateChangeSet & ChangeSet)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329314)

<a id="sym-1371094"></a>

## FInstanceDataManager::ShouldWriteCookedData

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 200 · prototype

```
bool FInstanceDataManager::ShouldWriteCookedData(const ITargetPlatform * TargetPlatform,int32 NumInstancesToBuildFor)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329333)

Комментарий исходника

```
TODO: implement
```

<a id="sym-1371095"></a>

## FInstanceDataManager::PrecomputeOptimizationData

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 205 · prototype

```
FPrecomputedInstanceSpatialHashData FInstanceDataManager::PrecomputeOptimizationData(FInstanceDataManagerSourceDataDesc && ComponentData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329335)

Комментарий исходника

```
Build precomputed data from the ComponentData.
```

<a id="sym-1371096"></a>

## FInstanceDataManager::PrecomputeOptimizationData

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 210 · prototype

```
FPrecomputedInstanceSpatialHashData FInstanceDataManager::PrecomputeOptimizationData(FInstanceUpdateChangeSet & ChangeSet)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329336)

Комментарий исходника

```
Build precomputed data from a ChangeSet.
```

<a id="sym-1371097"></a>

## FInstanceDataManager::GetOrCreateProxyInternal

Source/Runtime/Engine/Public/InstanceData/InstanceDataManager.h, строка 213 · prototype

```
TSharedPtr<class FUpdatableInstanceDataSceneProxy,ESPMode::ThreadSafe> FInstanceDataManager::GetOrCreateProxyInternal()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329327)

<a id="sym-1371098"></a>

## FIdentityDeltaRange::FIdentityDeltaRange

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 18 · function

```
FIdentityDeltaRange::FIdentityDeltaRange(int32 InNum)
```

AST · строки 18–18

```
18 Инициализирует — : NumItems(InNum)
18 Пустое тело функции.
```

<a id="sym-1371099"></a>

## FIdentityDeltaRange::IsEmpty

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 22 · function

```
bool FIdentityDeltaRange::IsEmpty() const
```

Результат определяет оператор == для левого операнда NumItems и правого операнда 0.

AST · строки 22–22

```
22 Возвращает NumItems == 0
```

<a id="sym-1371100"></a>

## FIdentityDeltaRange::IsDelta

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 26 · function

```
bool FIdentityDeltaRange::IsDelta() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-1371101"></a>

## FIdentityDeltaRange::GetNumItems

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 31 · function

```
int32 FIdentityDeltaRange::GetNumItems() const
```

AST · строки 31–31

```
31 Возвращает NumItems
```

<a id="sym-1371102"></a>

## FIdentityDeltaRange::FConstIterator::FConstIterator

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 40 · function

```
FIdentityDeltaRange::FConstIterator::FConstIterator(int32 InIndex,int32 InMaxNum)
```

AST · строки 40–44

```
41 Инициализирует — : ItemIndex(InIndex), MaxNum(InMaxNum)
43 Пустое тело функции.
```

<a id="sym-1371103"></a>

## FIdentityDeltaRange::FConstIterator::operator ++

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 46 · function

```
void FIdentityDeltaRange::FConstIterator::operator ++()
```

AST · строки 46–46

```
46 Операция — ++ItemIndex
```

<a id="sym-1371104"></a>

## FIdentityDeltaRange::FConstIterator::GetIndex

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 51 · function

```
int32 FIdentityDeltaRange::FConstIterator::GetIndex() const
```

AST · строки 51–51

```
51 Возвращает ItemIndex
```

<a id="sym-1371105"></a>

## FIdentityDeltaRange::FConstIterator::GetItemIndex

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 56 · function

```
int32 FIdentityDeltaRange::FConstIterator::GetItemIndex() const
```

AST · строки 56–56

```
56 Возвращает ItemIndex
```

<a id="sym-1371106"></a>

## FIdentityDeltaRange::FConstIterator::operator bool

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 58 · function

```
FIdentityDeltaRange::FConstIterator::operator bool() const
```

Результат определяет оператор < для левого операнда ItemIndex и правого операнда MaxNum.

Границы Ctags · строки 58–58

```
58 Возвращает ItemIndex < MaxNum
```

<a id="sym-1371107"></a>

## FIdentityDeltaRange::GetIterator

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 61 · function

```
FConstIterator FIdentityDeltaRange::GetIterator() const
```

Возвращает результат FConstIterator с аргументами 0, NumItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает FConstIterator(0, NumItems)
```

<a id="sym-1371108"></a>

## TDeltaSetup::FWriter::Gather

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 90 · function

```
void TDeltaSetup::FWriter::Gather(TFunctionRef<FElement (int32)> DataSourceFunc)
```

AST · строки 90–111

```
92 Если (!Setup.bIsEnabled)
94   Завершает вызов без значения
97 Если (Setup.Delta.IsEmpty())
99   Вызывает Setup.DeltaDataArray.Reset()
101 Иначе
103   Вызывает Setup.DeltaDataArray.Reset(Setup.Delta.GetNumItems())
104   Цикл — for (auto It = Setup.Delta.GetIterator(); It; ++It)
106     Вызывает check(Setup.DeltaDataArray.Num() < Setup.Delta.GetNumItems())
107     Вызывает check(Setup.DeltaDataArray.Num() == It.GetItemIndex())
108     Вызывает Setup.DeltaDataArray.Emplace(DataSourceFunc(It.GetIndex()))
```

<a id="sym-1371109"></a>

## TDeltaSetup::FWriter::Gather

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 114 · function

```
void TDeltaSetup::FWriter::Gather(const TArrayView<InElementType> SourceData,int32 InElementStride=1)
```

AST · строки 114–147

```
116 Если (!Setup.bIsEnabled)
118   Завершает вызов без значения
121 Если (Setup.Delta.IsEmpty())
123   Вызывает Setup.DeltaDataArray.Reset()
126 Иначе
128   Вызывает check(InElementStride == Setup.ElementStride)
130   Объявляет — bool bIsFull = !Setup.Delta.IsDelta() || SourceData.Num() == Setup.Delta.GetNumItems() * Setup.ElementStride;
132   Если (bIsFull)
135     Записывает в Setup.DeltaDataArray значение SourceData
137   Иначе
139     Вызывает Setup.DeltaDataArray.Reset(Setup.Delta.GetNumItems() * Setup.ElementStride)
140     Цикл — for (auto It = Setup.Delta.GetIterator(); It; ++It)
142       Вызывает check(Setup.DeltaDataArray.Num() < Setup.Delta.GetNumItems() * Setup.ElementStride)
143       Вызывает Setup.DeltaDataArray.Append(&SourceData[It.GetIndex() * Setup.ElementStride], Setup.ElementStride)
```

<a id="sym-1371110"></a>

## TDeltaSetup::FWriter::Gather

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 149 · function

```
void TDeltaSetup::FWriter::Gather(const FElement & SingleSourceElement)
```

AST · строки 149–183

```
151 Если (!Setup.bIsEnabled)
153   Завершает вызов без значения
156 Если (Setup.Delta.IsEmpty())
158   Вызывает Setup.DeltaDataArray.Reset()
160 Иначе
162   Объявляет — const int32 TotalNumItems = Setup.Delta.GetNumItems() * Setup.ElementStride;
163   Объявляет — bool bIsFull = !Setup.Delta.IsDelta();
165   Если (bIsFull)
168     Вызывает Setup.DeltaDataArray.Init(SingleSourceElement, TotalNumItems)
170   Иначе
172     Вызывает Setup.DeltaDataArray.Reset()
173     Цикл — for (auto It = Setup.Delta.GetIterator(); It; ++It)
175       Вызывает check(Setup.DeltaDataArray.Num() + Setup.ElementStride <= TotalNumItems)
176       Цикл — for (int32 i = 0; i < Setup.ElementStride; ++i)
178         Вызывает Setup.DeltaDataArray.Add(SingleSourceElement)
```

<a id="sym-1371111"></a>

## TDeltaSetup::FReader::Scatter

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 194 · function

```
void TDeltaSetup::FReader::Scatter(TArray<ElementType> & OutDataArray,const IndexRemapType & IndexRemap)
```

AST · строки 194–223

```
196 Операция — static_assert(std::is_same_v<decltype(OutDataArray), decltype(Setup.DeltaDataArray)>, "The types should match or it won't be able to use MoveTemp properly");
197 Если (!Setup.bIsEnabled)
199   Вызывает OutDataArray.Reset()
201 Иначе
203   Вызывает check(Setup.DeltaDataArray.Num() == Setup.Delta.GetNumItems() * Setup.ElementStride)
205   Объявляет — bool bIsFull = !Setup.Delta.IsDelta() || Setup.NumInstances * Setup.ElementStride == Setup.DeltaDataArray.Num();
205   Операция — ;
206   Если (bIsFull && IndexRemap.IsIdentity())
208     Вызывает check(Setup.DeltaDataArray.Num() == Setup.NumInstances * Setup.ElementStride)
209     Записывает в OutDataArray значение MoveTemp(Setup.DeltaDataArray)
211   Иначе
213     Вызывает OutDataArray.SetNumUninitialized(Setup.NumInstances * Setup.ElementStride)
214     Цикл — for (auto It = Setup.Delta.GetIterator(); It; ++It)
216       Объявляет — int32 ItemIndex = It.GetItemIndex();
217       Объявляет — int32 DestIndex = It.GetIndex();
218       Вызывает IndexRemap.Remap(ItemIndex, DestIndex)
219       Вызывает FMemory::Memcpy(&OutDataArray[DestIndex * Setup.ElementStride], &Setup.DeltaDataArray[ItemIndex * Setup.ElementStride], Setup.ElementStride * sizeof(FElement))
```

<a id="sym-1371112"></a>

## TDeltaSetup::FReader::Scatter

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 226 · function

```
void TDeltaSetup::FReader::Scatter(TArray<ElementType> & OutDataArray,ElementTransformFuncType ElementTransformFunc,const IndexRemapType & IndexRemap)
```

AST · строки 226–264

```
228 Операция — static_assert(std::is_same_v<decltype(OutDataArray), decltype(Setup.DeltaDataArray)>, "The types should match or it won't be able to use MoveTemp properly");
229 Если (!Setup.bIsEnabled)
231   Вызывает OutDataArray.Reset()
233 Иначе
235   Вызывает check(Setup.ElementStride == 1)
236   Объявляет — bool bIsFull = !Setup.Delta.IsDelta() || Setup.NumInstances * Setup.ElementStride == Setup.DeltaDataArray.Num();
236   Операция — ;
237   Если (bIsFull && IndexRemap.IsIdentity())
239     Вызывает check(Setup.DeltaDataArray.Num() == Setup.NumInstances * Setup.ElementStride)
241     Записывает в OutDataArray значение MoveTemp(Setup.DeltaDataArray)
243     Цикл — for (int32 Index = 0; Index < Setup.NumInstances; ++Index)
245       Вызывает ElementTransformFunc(OutDataArray[Index])
248   Иначе
250     Вызывает check(Setup.DeltaDataArray.Num() == Setup.Delta.GetNumItems() * Setup.ElementStride)
252     Вызывает OutDataArray.SetNumUninitialized(Setup.NumInstances)
253     Цикл — for (auto It = Setup.Delta.GetIterator(); It; ++It)
255       Объявляет — int32 ItemIndex = It.GetItemIndex();
256       Объявляет — int32 DestIndex = It.GetIndex();
257       Вызывает IndexRemap.Remap(ItemIndex, DestIndex)
258       Объявляет — ElementType Element = Setup.DeltaDataArray[ItemIndex];
259       Вызывает ElementTransformFunc(Element)
260       Записывает в OutDataArray[DestIndex] значение Element
```

<a id="sym-1371113"></a>

## TDeltaSetup::GetReader

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 267 · function

```
FReader TDeltaSetup::GetReader()
```

AST · строки 267–271

```
269 Вызывает check(!bIsEnabled || DeltaDataArray.Num() == Delta.GetNumItems() * ElementStride)
270 Возвращает FReader{ *this }
```

<a id="sym-1371114"></a>

## TDeltaSetup::GetWriter

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 273 · function

```
FWriter TDeltaSetup::GetWriter()
```

AST · строки 273–277

```
275 Вызывает check(!bIsEnabled || DeltaDataArray.IsEmpty())
276 Возвращает FWriter{ *this }
```

<a id="sym-1371115"></a>

## FInstanceUpdateChangeSet::FInstanceUpdateChangeSet

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 304 · function

```
FInstanceUpdateChangeSet::FInstanceUpdateChangeSet(int32 InNumSourceInstances,FInstanceDataFlags InFlags)
```

AST · строки 304–310

```
305 Инициализирует — : bNeedFullUpdate(true) , Flags(InFlags) , ForceFullFlags(InFlags) , NumSourceInstances(InNumSourceInstances)
309 Пустое тело функции.
```

<a id="sym-1371116"></a>

## FInstanceUpdateChangeSet::FInstanceUpdateChangeSet

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 315 · function

```
FInstanceUpdateChangeSet::FInstanceUpdateChangeSet(bool bInNeedFullUpdate,FInstanceAttributeTracker && InInstanceAttributeTracker,int32 InNumSourceInstances)
```

AST · строки 315–320

```
316 Инициализирует — : InstanceAttributeTracker(MoveTemp(InInstanceAttributeTracker)) , bNeedFullUpdate(bInNeedFullUpdate) , NumSourceInstances(InNumSourceInstances)
319 Пустое тело функции.
```

<a id="sym-1371117"></a>

## FInstanceUpdateChangeSet::GetDelta

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 323 · function

```
FInstanceAttributeTracker::FDeltaRange<Flag> FInstanceUpdateChangeSet::GetDelta(bool bForceEmpty,bool bForceFull=false) const
```

AST · строки 323–330

```
325 Если (bForceEmpty)
327   Возвращает FInstanceAttributeTracker::FDeltaRange<Flag>()
329 Возвращает InstanceAttributeTracker.GetDeltaRange<Flag>(IsFullUpdate() || bForceFull, NumSourceInstances)
```

<a id="sym-1371118"></a>

## FInstanceUpdateChangeSet::GetTransformDelta

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 332 · function

```
FInstanceAttributeTracker::FDeltaRange<FInstanceAttributeTracker::EFlag::TransformChanged> FInstanceUpdateChangeSet::GetTransformDelta() const
```

AST · строки 332–335

```
334 Возвращает GetDelta<FInstanceAttributeTracker::EFlag::TransformChanged>(false, bUpdateAllInstanceTransforms)
```

<a id="sym-1371119"></a>

## FInstanceUpdateChangeSet::GetIndexChangedDelta

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 337 · function

```
FInstanceAttributeTracker::FDeltaRange<FInstanceAttributeTracker::EFlag::IndexChanged> FInstanceUpdateChangeSet::GetIndexChangedDelta() const
```

AST · строки 337–340

```
339 Возвращает GetDelta<FInstanceAttributeTracker::EFlag::IndexChanged>(false)
```

<a id="sym-1371120"></a>

## FInstanceUpdateChangeSet::GetSetup

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 343 · function

```
TDeltaSetup<ElementType,FInstanceAttributeTracker::FDeltaRange<DeltaFlag>> FInstanceUpdateChangeSet::GetSetup(bool bEnabledFlag,bool bForceFullFlag,TArray<ElementType> & DataArray,int32 ElementStride=1)
```

AST · строки 343–347

```
345 Объявляет — FInstanceAttributeTracker::FDeltaRange<DeltaFlag> Delta = GetDelta<DeltaFlag>(!bEnabledFlag, bForceFullFlag);
346 Возвращает TDeltaSetup<ElementType, FInstanceAttributeTracker::FDeltaRange<DeltaFlag>>{ DataArray, Delta, ElementStride, bEnabledFlag, NumSourceInstances }
```

<a id="sym-1371121"></a>

## FInstanceUpdateChangeSet::GetSetup

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 350 · function

```
TDeltaSetup<ElementType,FIdentityDeltaRange> FInstanceUpdateChangeSet::GetSetup(bool bEnabledFlag,TArray<ElementType> & DataArray,int32 ElementStride=1)
```

AST · строки 350–354

```
352 Объявляет — FIdentityDeltaRange Delta = FIdentityDeltaRange(bEnabledFlag ? NumSourceInstances : 0);
353 Возвращает TDeltaSetup<ElementType, FIdentityDeltaRange>{ DataArray, Delta, ElementStride, bEnabledFlag, NumSourceInstances }
```

<a id="sym-1371122"></a>

## FInstanceUpdateChangeSet::GetTransformSetup

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 358 · function

```
auto FInstanceUpdateChangeSet::GetTransformSetup()
```

AST · строки 358–358

```
358 Возвращает GetSetup<FInstanceAttributeTracker::EFlag::TransformChanged>(true, bUpdateAllInstanceTransforms, Transforms)
```

<a id="sym-1371123"></a>

## FInstanceUpdateChangeSet::GetPrevTransformSetup

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 359 · function

```
auto FInstanceUpdateChangeSet::GetPrevTransformSetup()
```

AST · строки 359–359

```
359 Возвращает GetSetup<FInstanceAttributeTracker::EFlag::TransformChanged>(Flags.bHasPerInstanceDynamicData, bUpdateAllInstanceTransforms || ForceFullFlags.bHasPerInstanceDynamicData, PrevTransforms)
```

<a id="sym-1371124"></a>

## FInstanceUpdateChangeSet::GetCustomDataSetup

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 360 · function

```
auto FInstanceUpdateChangeSet::GetCustomDataSetup()
```

AST · строки 360–360

```
360 Возвращает GetSetup<FInstanceAttributeTracker::EFlag::CustomDataChanged>(Flags.bHasPerInstanceCustomData, ForceFullFlags.bHasPerInstanceCustomData, PerInstanceCustomData, NumCustomDataFloats)
```

<a id="sym-1371125"></a>

## FInstanceUpdateChangeSet::GetLocalBoundsSetup

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 361 · function

```
auto FInstanceUpdateChangeSet::GetLocalBoundsSetup()
```

AST · строки 361–361

```
361 Возвращает GetSetup<FInstanceAttributeTracker::EFlag::SkinningDataChanged>(Flags.bHasPerInstanceLocalBounds, ForceFullFlags.bHasPerInstanceLocalBounds, InstanceLocalBounds)
```

<a id="sym-1371126"></a>

## FInstanceUpdateChangeSet::GetSkinningDataSetup

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 362 · function

```
auto FInstanceUpdateChangeSet::GetSkinningDataSetup()
```

AST · строки 362–362

```
362 Возвращает GetSetup<FInstanceAttributeTracker::EFlag::SkinningDataChanged>(Flags.bHasPerInstanceSkinningData, ForceFullFlags.bHasPerInstanceSkinningData, InstanceSkinningData)
```

<a id="sym-1371127"></a>

## FInstanceUpdateChangeSet::GetTransformWriter

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 365 · function

```
auto FInstanceUpdateChangeSet::GetTransformWriter()
```

AST · строки 365–365

```
365 Возвращает GetTransformSetup().GetWriter()
```

<a id="sym-1371128"></a>

## FInstanceUpdateChangeSet::GetPrevTransformWriter

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 366 · function

```
auto FInstanceUpdateChangeSet::GetPrevTransformWriter()
```

AST · строки 366–366

```
366 Возвращает GetPrevTransformSetup().GetWriter()
```

<a id="sym-1371129"></a>

## FInstanceUpdateChangeSet::GetCustomDataWriter

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 367 · function

```
auto FInstanceUpdateChangeSet::GetCustomDataWriter()
```

AST · строки 367–367

```
367 Возвращает GetCustomDataSetup().GetWriter()
```

<a id="sym-1371130"></a>

## FInstanceUpdateChangeSet::GetLocalBoundsWriter

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 368 · function

```
auto FInstanceUpdateChangeSet::GetLocalBoundsWriter()
```

AST · строки 368–368

```
368 Возвращает GetLocalBoundsSetup().GetWriter()
```

<a id="sym-1371131"></a>

## FInstanceUpdateChangeSet::GetSkinningDataWriter

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 369 · function

```
auto FInstanceUpdateChangeSet::GetSkinningDataWriter()
```

AST · строки 369–369

```
369 Возвращает GetSkinningDataSetup().GetWriter()
```

<a id="sym-1371132"></a>

## FInstanceUpdateChangeSet::GetTransformReader

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 371 · function

```
auto FInstanceUpdateChangeSet::GetTransformReader()
```

AST · строки 371–371

```
371 Возвращает GetTransformSetup().GetReader()
```

<a id="sym-1371133"></a>

## FInstanceUpdateChangeSet::GetPrevTransformReader

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 372 · function

```
auto FInstanceUpdateChangeSet::GetPrevTransformReader()
```

AST · строки 372–372

```
372 Возвращает GetPrevTransformSetup().GetReader()
```

<a id="sym-1371134"></a>

## FInstanceUpdateChangeSet::GetCustomDataReader

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 373 · function

```
auto FInstanceUpdateChangeSet::GetCustomDataReader()
```

AST · строки 373–373

```
373 Возвращает GetCustomDataSetup().GetReader()
```

<a id="sym-1371135"></a>

## FInstanceUpdateChangeSet::GetLocalBoundsReader

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 374 · function

```
auto FInstanceUpdateChangeSet::GetLocalBoundsReader()
```

AST · строки 374–374

```
374 Возвращает GetLocalBoundsSetup().GetReader()
```

<a id="sym-1371136"></a>

## FInstanceUpdateChangeSet::GetSkinningDataReader

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 375 · function

```
auto FInstanceUpdateChangeSet::GetSkinningDataReader()
```

AST · строки 375–375

```
375 Возвращает GetSkinningDataSetup().GetReader()
```

<a id="sym-1371137"></a>

## FInstanceUpdateChangeSet::GetLightShadowUVBiasReader

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 377 · function

```
auto FInstanceUpdateChangeSet::GetLightShadowUVBiasReader()
```

AST · строки 377–377

```
377 Возвращает GetSetup(Flags.bHasPerInstanceLMSMUVBias, InstanceLightShadowUVBias).GetReader()
```

<a id="sym-1371138"></a>

## FInstanceUpdateChangeSet::GetEditorDataReader

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 380 · function

```
auto FInstanceUpdateChangeSet::GetEditorDataReader()
```

AST · строки 380–380

```
380 Возвращает GetSetup(Flags.bHasPerInstanceEditorData, InstanceEditorData).GetReader()
```

<a id="sym-1371139"></a>

## FInstanceUpdateChangeSet::SetEditorData

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 382 · prototype

```
void FInstanceUpdateChangeSet::SetEditorData(const TArray<TRefCountPtr<HHitProxy>> & HitProxies,const TBitArray<> & SelectedInstances)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329372)

Комментарий исходника

```
Set editor data
```

<a id="sym-1371140"></a>

## FInstanceUpdateChangeSet::SetSharedLocalBounds

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 388 · prototype

```
void FInstanceUpdateChangeSet::SetSharedLocalBounds(const FRenderBounds & Bounds)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329373)

Комментарий исходника

```
Used to set a single, shared, instance local bounds, only allowed when Flags.bHasPerInstanceLocalBounds is false.
```

<a id="sym-1371141"></a>

## FInstanceUpdateChangeSet::IsFullUpdate

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 390 · function

```
bool FInstanceUpdateChangeSet::IsFullUpdate() const
```

AST · строки 390–393

```
392 Возвращает bNeedFullUpdate
```

<a id="sym-1371142"></a>

## MakeOpaqueHitProxyContainer

Source/Runtime/Engine/Public/InstanceData/InstanceUpdateChangeSet.h, строка 450 · prototype

```
TPimplPtr<FOpaqueHitProxyContainer> MakeOpaqueHitProxyContainer(const TArray<TRefCountPtr<HHitProxy>> & InHitProxies)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329374)

<a id="sym-1371143"></a>

## FInstanceIdIndexMap::FInstanceIdIndexMap

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 17 · prototype

```
FInstanceIdIndexMap::FInstanceIdIndexMap()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1371144"></a>

## FInstanceIdIndexMap::IsIdentity

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 22 · function

```
bool FInstanceIdIndexMap::IsIdentity() const
```

Возвращает результат IndexToIdMap.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает IndexToIdMap.IsEmpty()
```

<a id="sym-1371145"></a>

## FInstanceIdIndexMap::GetMaxInstanceId

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 27 · function

```
int32 FInstanceIdIndexMap::GetMaxInstanceId() const
```

AST · строки 27–27

```
27 Возвращает IsIdentity() ? NumInstances : IdToIndexMap.Num()
```

<a id="sym-1371146"></a>

## FInstanceIdIndexMap::GetMaxInstanceIndex

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 32 · function

```
int32 FInstanceIdIndexMap::GetMaxInstanceIndex() const
```

AST · строки 32–32

```
32 Возвращает IsIdentity() ? NumInstances : IndexToIdMap.Num()
```

<a id="sym-1371147"></a>

## FInstanceIdIndexMap::IsValidId

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 37 · function

```
bool FInstanceIdIndexMap::IsValidId(FPrimitiveInstanceId InstanceId) const
```

AST · строки 37–37

```
37 Возвращает InstanceId.Id >= 0 && InstanceId.Id < GetMaxInstanceId() && (IsIdentity() || IdToIndexMap[InstanceId.Id] != INDEX_NONE)
```

<a id="sym-1371148"></a>

## FInstanceIdIndexMap::IdToIndex

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 41 · function

```
int32 FInstanceIdIndexMap::IdToIndex(FPrimitiveInstanceId InstanceId) const
```

AST · строки 41–44

```
43 Возвращает IsIdentity() ? InstanceId.Id : IdToIndexMap[InstanceId.Id]
```

<a id="sym-1371149"></a>

## FInstanceIdIndexMap::IndexToId

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 49 · function

```
FPrimitiveInstanceId FInstanceIdIndexMap::IndexToId(int32 InstanceIndex) const
```

AST · строки 49–53

```
51 Вызывает check(InstanceIndex < GetMaxInstanceIndex())
52 Возвращает IsIdentity() ? FPrimitiveInstanceId{ InstanceIndex } : IndexToIdMap[InstanceIndex]
```

<a id="sym-1371150"></a>

## FInstanceIdIndexMap::SetInvalid

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 58 · function

```
void FInstanceIdIndexMap::SetInvalid(FPrimitiveInstanceId InstanceId)
```

AST · строки 58–61

```
60 Записывает в IdToIndexMap[InstanceId.Id] значение INDEX_NONE
```

<a id="sym-1371151"></a>

## FInstanceIdIndexMap::Update

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 67 · function

```
void FInstanceIdIndexMap::Update(FPrimitiveInstanceId InstanceId,int32 InstanceIndex)
```

AST · строки 67–71

```
69 Записывает в IndexToIdMap[InstanceIndex] значение InstanceId
70 Записывает в IdToIndexMap[InstanceId.Id] значение InstanceIndex
```

<a id="sym-1371152"></a>

## FInstanceIdIndexMap::Reset

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 76 · prototype

```
void FInstanceIdIndexMap::Reset(int32 InNumInstances)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329375)

Комментарий исходника

```
Reset the mapping to an identity map of size InNumInstances.
```

<a id="sym-1371153"></a>

## FInstanceIdIndexMap::ResizeExplicit

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 81 · prototype

```
void FInstanceIdIndexMap::ResizeExplicit(int32 InNumInstances,int32 MaxInstanceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329376)

Комментарий исходника

```
Make sure the mapping is explicit and add enough space to accommodate the InNumInstances & MaxInstanceId.
```

<a id="sym-1371154"></a>

## FInstanceIdIndexMap::CreateExplicitIdentityMapping

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 87 · prototype

```
void FInstanceIdIndexMap::CreateExplicitIdentityMapping()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329377)

Комментарий исходника

```
Convert an implicit identity mapping to an explicit one, by filling in the mapping arrays. 
Not allowed to be called if the mapping is already explicit.
```

<a id="sym-1371155"></a>

## FInstanceIdIndexMap::Serialize

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 91 · prototype

```
void FInstanceIdIndexMap::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329378)

<a id="sym-1371156"></a>

## FInstanceIdIndexMap::RebuildFromIndexToIdMap

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 95 · prototype

```
void FInstanceIdIndexMap::RebuildFromIndexToIdMap(TArray<FPrimitiveInstanceId> && InIndexToIdMap,int32 MaxInstanceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329380)

<a id="sym-1371157"></a>

## FInstanceIdIndexMap::RebuildFromIndexToIdMap

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 101 · prototype

```
void FInstanceIdIndexMap::RebuildFromIndexToIdMap(int32 MaxInstanceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329379)

<a id="sym-1371158"></a>

## FInstanceEditorData::Pack

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 114 · function

```
uint32 FInstanceEditorData::Pack(const FColor & HitProxyColor,bool bSelected)
```

AST · строки 114–117

```
116 Возвращает uint32(HitProxyColor.R) | uint32(HitProxyColor.G) << 8u | uint32(HitProxyColor.B) << 16u | (bSelected ? 1u << 24u : 0u)
```

<a id="sym-1371159"></a>

## FInstanceEditorData::Unpack

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 119 · function

```
void FInstanceEditorData::Unpack(const uint32 Packed,FColor & OutHitProxyColor,bool & bOutSelected)
```

AST · строки 119–125

```
121 Записывает в OutHitProxyColor.R значение uint8((Packed >> 0u) & 0xFFu)
122 Записывает в OutHitProxyColor.G значение uint8((Packed >> 8u) & 0xFFu)
123 Записывает в OutHitProxyColor.B значение uint8((Packed >> 16u) & 0xFFu)
124 Записывает в bOutSelected значение (Packed >> 24u) != 0
```

<a id="sym-1371160"></a>

## FInstanceSceneDataBuffers::FInstanceSceneDataBuffers

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 137 · prototype

```
FInstanceSceneDataBuffers::FInstanceSceneDataBuffers()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329381)

<a id="sym-1371161"></a>

## FInstanceSceneDataBuffers::FInstanceSceneDataBuffers

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 138 · prototype

```
FInstanceSceneDataBuffers::FInstanceSceneDataBuffers(bool InbInstanceDataIsGPUOnly)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329382)

<a id="sym-1371162"></a>

## FInstanceSceneDataBuffers::FInstanceSceneDataBuffers

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 139 · prototype

```
FInstanceSceneDataBuffers::FInstanceSceneDataBuffers(FInstanceSceneDataBuffers && Other)
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1371163"></a>

## FInstanceSceneDataBuffers::FAccessTag::FAccessTag

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 148 · function

```
FInstanceSceneDataBuffers::FAccessTag::FAccessTag()
```

AST · строки 148–148

```
148 Инициализирует — : WriterTag(0), Kind(EKind::Reader)
148 Пустое тело функции.
```

<a id="sym-1371164"></a>

## FInstanceSceneDataBuffers::FAccessTag::FAccessTag

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 151 · function

```
FInstanceSceneDataBuffers::FAccessTag::FAccessTag(uint32 InWriterTag)
```

AST · строки 151–151

```
151 Инициализирует — : WriterTag(InWriterTag ? InWriterTag : ~0u), Kind(EKind::Writer)
151 Пустое тело функции.
```

<a id="sym-1371165"></a>

## FInstanceSceneDataBuffers::GetFlags

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 157 · function

```
const FInstanceDataFlags & FInstanceSceneDataBuffers::GetFlags() const
```

Границы Ctags · строки 157–157

```
157 Возвращает Flags
```

<a id="sym-1371166"></a>

## FInstanceSceneDataBuffers::GetNumInstances

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 159 · function

```
int32 FInstanceSceneDataBuffers::GetNumInstances(FAccessTag AccessTag=FAccessTag ()) const
```

AST · строки 159–159

```
159 Вызывает ValidateAccess(AccessTag)
159 Возвращает bInstanceDataIsGPUOnly ? NumInstancesGPUOnly : InstanceToPrimitiveRelative.Num()
```

<a id="sym-1371167"></a>

## FInstanceSceneDataBuffers::GetNumCustomDataFloats

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 160 · function

```
int32 FInstanceSceneDataBuffers::GetNumCustomDataFloats(FAccessTag AccessTag=FAccessTag ()) const
```

AST · строки 160–160

```
160 Вызывает ValidateAccess(AccessTag)
160 Возвращает NumCustomDataFloats
```

<a id="sym-1371168"></a>

## FInstanceSceneDataBuffers::CalcPayloadDataStride

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 162 · prototype

```
uint32 FInstanceSceneDataBuffers::CalcPayloadDataStride(FInstanceDataFlags Flags,int32 InNumCustomDataFloats,int32 InNumPayloadExtensionFloat4s)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329383)

<a id="sym-1371169"></a>

## FInstanceSceneDataBuffers::GetPayloadDataStride

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 165 · prototype

```
uint32 FInstanceSceneDataBuffers::GetPayloadDataStride(FAccessTag AccessTag=FAccessTag ()) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329384)

<a id="sym-1371170"></a>

## FInstanceSceneDataBuffers::GetInstanceLocalBounds

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 170 · prototype

```
FRenderBounds FInstanceSceneDataBuffers::GetInstanceLocalBounds(int32 InstanceIndex,FAccessTag AccessTag=FAccessTag ()) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329385)

Комментарий исходника

```
Clamps the index to the InstanceLocalBounds size (it is always 1:1 with the instance count or exactly 1).
```

<a id="sym-1371171"></a>

## FInstanceSceneDataBuffers::GetInstancePrimitiveRelativeBounds

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 177 · prototype

```
FRenderBounds FInstanceSceneDataBuffers::GetInstancePrimitiveRelativeBounds(int32 InstanceIndex,FAccessTag AccessTag=FAccessTag ()) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329386)

Комментарий исходника

```
Get the primitive-relative bounds for the instance. These are the local bounds transformed into Primitive relative space using InstanceToPrimitiveRelative transform.
Note that this may contain instance rotation which may possibly lead to expansion of the bounds that is less tight than a transformed sphere bounds.
Clamps the index to the InstanceLocalBounds size (it is always 1:1 with the instance count or exactly 1).
```

<a id="sym-1371172"></a>

## FInstanceSceneDataBuffers::GetInstanceWorldBounds

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 182 · prototype

```
FBoxSphereBounds FInstanceSceneDataBuffers::GetInstanceWorldBounds(int32 InstanceIndex,FAccessTag AccessTag=FAccessTag ()) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329387)

Комментарий исходника

```
Clamps the index to the InstanceLocalBounds size (it is always 1:1 with the instance count or exactly 1).
```

<a id="sym-1371173"></a>

## FInstanceSceneDataBuffers::GetInstanceToWorld

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 186 · prototype

```
FMatrix FInstanceSceneDataBuffers::GetInstanceToWorld(int32 InstanceIndex,FAccessTag AccessTag=FAccessTag ()) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329388)

<a id="sym-1371174"></a>

## FInstanceSceneDataBuffers::IsInstanceDataGPUOnly

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 189 · function

```
bool FInstanceSceneDataBuffers::IsInstanceDataGPUOnly(FAccessTag AccessTag=FAccessTag ()) const
```

AST · строки 189–189

```
189 Вызывает ValidateAccess(AccessTag)
189 Возвращает bInstanceDataIsGPUOnly
```

<a id="sym-1371175"></a>

## FInstanceSceneDataBuffers::GetInstanceToPrimitiveRelative

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 193 · function

```
FRenderTransform FInstanceSceneDataBuffers::GetInstanceToPrimitiveRelative(int32 InstanceIndex,FAccessTag AccessTag=FAccessTag ()) const
```

AST · строки 193–193

```
193 Вызывает ValidateAccess(AccessTag)
193 Возвращает InstanceToPrimitiveRelative[InstanceIndex]
```

<a id="sym-1371176"></a>

## FInstanceSceneDataBuffers::GetPrevInstanceToPrimitiveRelative

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 197 · function

```
FRenderTransform FInstanceSceneDataBuffers::GetPrevInstanceToPrimitiveRelative(int32 InstanceIndex,FAccessTag AccessTag=FAccessTag ()) const
```

AST · строки 197–197

```
197 Вызывает ValidateAccess(AccessTag)
197 Возвращает PrevInstanceToPrimitiveRelative.IsEmpty() ? InstanceToPrimitiveRelative[InstanceIndex] : PrevInstanceToPrimitiveRelative[InstanceIndex]
```

<a id="sym-1371177"></a>

## FInstanceSceneDataBuffers::GetPrimitiveWorldSpaceOffset

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 202 · function

```
const FVector & FInstanceSceneDataBuffers::GetPrimitiveWorldSpaceOffset(FAccessTag AccessTag=FAccessTag ()) const
```

Границы Ctags · строки 202–202

```
202 Вызывает ValidateAccess(AccessTag)
202 Возвращает PrimitiveWorldSpaceOffset
```

<a id="sym-1371178"></a>

## FInstanceSceneDataBuffers::GetInstanceVisible

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 204 · function

```
bool FInstanceSceneDataBuffers::GetInstanceVisible(int32 InstanceIndex,FAccessTag AccessTag=FAccessTag ()) const
```

AST · строки 204–204

```
204 Вызывает ValidateAccess(AccessTag)
204 Возвращает !Flags.bHasPerInstanceVisible || VisibleInstances[InstanceIndex]
```

<a id="sym-1371179"></a>

## FInstanceSceneDataBuffers::GetPrimitiveToRelativeWorld

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 206 · function

```
const FRenderTransform & FInstanceSceneDataBuffers::GetPrimitiveToRelativeWorld(FAccessTag AccessTag=FAccessTag ()) const
```

Границы Ctags · строки 206–206

```
206 Вызывает ValidateAccess(AccessTag)
206 Возвращает PrimitiveToRelativeWorld
```

<a id="sym-1371180"></a>

## FInstanceSceneDataBuffers::ComputeInstanceToPrimitiveRelative

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 208 · prototype

```
FRenderTransform FInstanceSceneDataBuffers::ComputeInstanceToPrimitiveRelative(const FMatrix44f & InstanceToPrimitive,FAccessTag AccessTag=FAccessTag ())
```

[Разбор связанной реализации](symbols-1330.md#sym-1329389)

<a id="sym-1371181"></a>

## FInstanceSceneDataBuffers::SetPrimitiveLocalToWorld

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 210 · prototype

```
void FInstanceSceneDataBuffers::SetPrimitiveLocalToWorld(const FMatrix & PrimitiveLocalToWorld,FAccessTag AccessTag=FAccessTag ())
```

[Разбор связанной реализации](symbols-1330.md#sym-1329390)

<a id="sym-1371182"></a>

## FInstanceSceneDataBuffers::GetHeader

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 212 · prototype

```
FInstanceDataBufferHeader FInstanceSceneDataBuffers::GetHeader(FAccessTag AccessTag=FAccessTag ()) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329391)

<a id="sym-1371183"></a>

## FInstanceSceneDataBuffers::ValidateData

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 214 · prototype

```
void FInstanceSceneDataBuffers::ValidateData() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329393)

<a id="sym-1371184"></a>

## FInstanceSceneDataBuffers::FCompressedSpatialHashItem::operator ==

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 218 · prototype

```
bool FInstanceSceneDataBuffers::FCompressedSpatialHashItem::operator ==(const FCompressedSpatialHashItem & Other) const
```

Явное объявление · строки 218–218

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1371185"></a>

## FInstanceSceneDataBuffers::operator <<

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 227 · function

```
FArchive & FInstanceSceneDataBuffers::operator <<(FArchive & Ar,FCompressedSpatialHashItem & Item)
```

Границы Ctags · строки 227–233

```
229 Операция — Ar << Item.Location
230 Операция — Ar << Item.NumInstances
231 Операция — Ar << Item.ExplicitBounds
232 Возвращает Ar
```

<a id="sym-1371186"></a>

## FInstanceSceneDataBuffers::BeginWriteAccess

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 261 · function

```
FWriteView FInstanceSceneDataBuffers::BeginWriteAccess(FAccessTag AccessTag)
```

AST с фрагментами · строки 261–291

```
263 Вызывает check(AccessTag.Kind == FAccessTag::EKind::Writer && AccessTag.WriterTag != 0u)
264 Объявляет — uint32 PrevTagValue = 0u;
265 Ветка препроцессора — #if DO_CHECK
266   Вызывает check(CurrentWriterTag.Value.compare_exchange_strong(PrevTagValue, AccessTag.WriterTag))
268 Возвращает FWriteView { AccessTag, PrimitiveToRelativeWorld, PrimitiveWorldSpaceOffset, InstanceLocalBounds, InstanceCustomData, InstanceRandomIDs, InstanceLightShadowUVBias, InstanceSkinningData, InstanceHierarchyOffset, InstancePayloadExtension, InstanceToPrimitiveRelative, PrevInstanceToPrimitiveRelative, #if WITH_EDITOR InstanceEditorData, SelectedInstances, #endif VisibleInstances, NumInstancesGPUOnly, NumCustomDataFloats, Flags }
```

<a id="sym-1371187"></a>

## FInstanceSceneDataBuffers::EndWriteAccess

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 292 · function

```
void FInstanceSceneDataBuffers::EndWriteAccess(FAccessTag AccessTag)
```

AST · строки 292–300

```
294 Вызывает check(bInstanceDataIsGPUOnly ? InstanceToPrimitiveRelative.IsEmpty() : (NumInstancesGPUOnly == 0))
295 Вызывает check(AccessTag.Kind == FAccessTag::EKind::Writer && AccessTag.WriterTag != 0u)
296 Объявляет — uint32 PrevTagValue = AccessTag.WriterTag;
297 Ветка препроцессора — #if DO_CHECK
298   Вызывает check(CurrentWriterTag.Value.compare_exchange_strong(PrevTagValue, 0U))
```

<a id="sym-1371188"></a>

## FInstanceSceneDataBuffers::GetReadView

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 328 · function

```
FReadView FInstanceSceneDataBuffers::GetReadView(FAccessTag AccessTag=FAccessTag ()) const
```

AST с фрагментами · строки 328–355

```
330 Вызывает check(AccessTag.Kind == FAccessTag::EKind::Reader && AccessTag.WriterTag == 0u)
331 Вызывает ValidateAccess(AccessTag)
332 Возвращает FReadView { PrimitiveToRelativeWorld, PrimitiveWorldSpaceOffset, InstanceLocalBounds, InstanceCustomData, InstanceRandomIDs, InstanceLightShadowUVBias, InstanceSkinningData, InstanceHierarchyOffset, InstancePayloadExtension, InstanceToPrimitiveRelative, PrevInstanceToPrimitiveRelative, #if WITH_EDITOR InstanceEditorData, SelectedInstances, #endif VisibleInstances, NumInstancesGPUOnly, NumCustomDataFloats, Flags, bInstanceDataIsGPUOnly }
```

<a id="sym-1371189"></a>

## FInstanceSceneDataBuffers::SetImmutable

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 357 · prototype

```
void FInstanceSceneDataBuffers::SetImmutable(FInstanceSceneDataImmutable && ImmutableData,FAccessTag AccessTag)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329394)

<a id="sym-1371190"></a>

## FInstanceSceneDataBuffers::GetImmutable

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 358 · function

```
FInstanceSceneDataImmutablePtr FInstanceSceneDataBuffers::GetImmutable() const
```

AST · строки 358–358

```
358 Возвращает Immutable
```

<a id="sym-1371191"></a>

## FInstanceSceneDataBuffers::FCurrentWriterTag::FCurrentWriterTag

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 388 · function

```
FInstanceSceneDataBuffers::FCurrentWriterTag::FCurrentWriterTag()
```

AST · строки 388–388

```
388 Пустое тело функции.
```

<a id="sym-1371192"></a>

## FInstanceSceneDataBuffers::FCurrentWriterTag::FCurrentWriterTag

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 389 · function

```
FInstanceSceneDataBuffers::FCurrentWriterTag::FCurrentWriterTag(FCurrentWriterTag && Other)
```

Передаёт управление check с аргументами Other.Value == 0u. Сам вызов записан как отдельная инструкция.

AST · строки 389–392

```
391 Вызывает check(Other.Value == 0u)
```

<a id="sym-1371193"></a>

## FInstanceSceneDataBuffers::ValidateAccess

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 398 · function

```
void FInstanceSceneDataBuffers::ValidateAccess(const FAccessTag & AccessTag) const
```

Передаёт управление check с аргументами AccessTag.Kind == FAccessTag::EKind::Reader && CurrentWriterTag.Value == 0u || AccessTag.Kind == FAccessTag::EKind::Writer && CurrentWriterTag.Value == AccessTag.WriterTag. Сам вызов записан как отдельная инструкция.

AST · строки 398–402

```
400 Вызывает check(AccessTag.Kind == FAccessTag::EKind::Reader && CurrentWriterTag.Value == 0u || AccessTag.Kind == FAccessTag::EKind::Writer && CurrentWriterTag.Value == AccessTag.WriterTag)
```

<a id="sym-1371194"></a>

## FInstanceSceneDataBuffers::ValidateAccess

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 404 · function

```
void FInstanceSceneDataBuffers::ValidateAccess(const FAccessTag & AccessTag) const
```

AST · строки 404–404

```
404 Пустое тело функции.
```

<a id="sym-1371195"></a>

## FInstanceSceneDataImmutable::FInstanceSceneDataImmutable

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 416 · function

```
FInstanceSceneDataImmutable::FInstanceSceneDataImmutable(const TArray<FInstanceSceneDataBuffers::FCompressedSpatialHashItem> & InCompressedInstanceSpatialHashes)
```

AST · строки 416–416

```
416 Инициализирует — : CompressedInstanceSpatialHashes(InCompressedInstanceSpatialHashes)
416 Пустое тело функции.
```

<a id="sym-1371196"></a>

## FInstanceSceneDataImmutable::GetCompressedInstanceSpatialHashes

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 418 · function

```
const TArray<FInstanceSceneDataBuffers::FCompressedSpatialHashItem> & FInstanceSceneDataImmutable::GetCompressedInstanceSpatialHashes() const
```

Границы Ctags · строки 418–418

```
418 Возвращает CompressedInstanceSpatialHashes
```

<a id="sym-1371197"></a>

## FSingleInstanceDataBuffers::FSingleInstanceDataBuffers

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 430 · prototype

```
FSingleInstanceDataBuffers::FSingleInstanceDataBuffers()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329395)

<a id="sym-1371198"></a>

## FSingleInstanceDataBuffers::UpdateDefaultInstance

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 433 · prototype

```
void FSingleInstanceDataBuffers::UpdateDefaultInstance(const FMatrix & PrimitiveLocalToWorld,const FRenderBounds LocalBounds)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329396)

<a id="sym-1371199"></a>

## FInstanceDataUpdateTaskInfo::GetHeader

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 446 · function

```
const FInstanceDataBufferHeader & FInstanceDataUpdateTaskInfo::GetHeader() const
```

Границы Ctags · строки 446–446

```
446 Возвращает InstanceDataBufferHeader
```

<a id="sym-1371200"></a>

## FInstanceDataUpdateTaskInfo::WaitForUpdateCompletion

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 451 · prototype

```
void FInstanceDataUpdateTaskInfo::WaitForUpdateCompletion()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329397)

Комментарий исходника

```
Must call this before accessing the majority of the data in the instance data buffers.
```

<a id="sym-1371201"></a>

## FInstanceDataSceneProxy::FInstanceDataSceneProxy

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 465 · prototype

```
FInstanceDataSceneProxy::FInstanceDataSceneProxy()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329398)

<a id="sym-1371202"></a>

## FInstanceDataSceneProxy::FInstanceDataSceneProxy

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 466 · prototype

```
FInstanceDataSceneProxy::FInstanceDataSceneProxy(FInstanceSceneDataBuffers && InInstanceSceneDataBuffers)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329399)

<a id="sym-1371203"></a>

## FInstanceDataSceneProxy::~FInstanceDataSceneProxy

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 467 · prototype

```
FInstanceDataSceneProxy::~FInstanceDataSceneProxy()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329400)

<a id="sym-1371204"></a>

## FInstanceDataSceneProxy::GeInstanceSceneDataBuffers

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 469 · function

```
const FInstanceSceneDataBuffers * FInstanceDataSceneProxy::GeInstanceSceneDataBuffers() const
```

Применяет унарный оператор & к InstanceSceneDataBuffers и возвращает результат.

AST · строки 469–469

```
469 Возвращает &InstanceSceneDataBuffers
```

<a id="sym-1371205"></a>

## FInstanceDataSceneProxy::GetUpdateTaskInfo

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 474 · function

```
FInstanceDataUpdateTaskInfo * FInstanceDataSceneProxy::GetUpdateTaskInfo()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 474–474

```
474 Возвращает nullptr
```

<a id="sym-1371206"></a>

## FInstanceDataSceneProxy::DebugDrawInstanceChanges

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 476 · function

```
void FInstanceDataSceneProxy::DebugDrawInstanceChanges(FPrimitiveDrawInterface * DebugPDI,ESceneDepthPriorityGroup SceneDepthPriorityGroup)
```

Границы Ctags · строки 476–476

```
476 Пустое тело функции.
```

<a id="sym-1371207"></a>

## FInstanceDataSceneProxy::GetLegacyInstanceBuffer

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 481 · function

```
FStaticMeshInstanceBuffer * FInstanceDataSceneProxy::GetLegacyInstanceBuffer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 481–481

```
481 Возвращает nullptr
```

<a id="sym-1371208"></a>

## FInstanceDataSceneProxy::IncStatCounters

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 484 · prototype

```
void FInstanceDataSceneProxy::IncStatCounters()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329401)

<a id="sym-1371209"></a>

## FInstanceDataSceneProxy::DecStatCounters

Source/Runtime/Engine/Public/InstanceDataSceneProxy.h, строка 485 · prototype

```
void FInstanceDataSceneProxy::DecStatCounters()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329402)

<a id="sym-1371210"></a>

## FPrimitiveInstanceId::IsValid

Source/Runtime/Engine/Public/InstanceDataTypes.h, строка 21 · function

```
bool FPrimitiveInstanceId::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда INDEX_NONE.

AST · строки 21–21

```
21 Возвращает Id != INDEX_NONE
```

<a id="sym-1371211"></a>

## FPrimitiveInstanceId::operator ==

Source/Runtime/Engine/Public/InstanceDataTypes.h, строка 22 · function

```
bool FPrimitiveInstanceId::operator ==(const FPrimitiveInstanceId & Other) const
```

Результат определяет оператор == для левого операнда Other.Id и правого операнда Id.

AST · строки 22–22

```
22 Возвращает Other.Id == Id
```

<a id="sym-1371212"></a>

## FPrimitiveInstanceId::GetAsIndex

Source/Runtime/Engine/Public/InstanceDataTypes.h, строка 24 · function

```
int32 FPrimitiveInstanceId::GetAsIndex() const
```

AST · строки 24–24

```
24 Возвращает Id
```

<a id="sym-1371213"></a>

## operator <<

Source/Runtime/Engine/Public/InstanceDataTypes.h, строка 26 · function

```
FArchive & operator <<(FArchive & Ar,FPrimitiveInstanceId & InstanceData)
```

Границы Ctags · строки 26–30

```
28 Операция — Ar << InstanceData.Id
29 Возвращает Ar
```

<a id="sym-1371214"></a>

## FInstanceDataFlags::operator ==

Source/Runtime/Engine/Public/InstanceDataTypes.h, строка 53 · function

```
bool FInstanceDataFlags::operator ==(FInstanceDataFlags Other) const
```

Результат определяет оператор == для левого операнда Packed и правого операнда Other.Packed.

AST · строки 53–53

```
53 Возвращает Packed == Other.Packed
```

<a id="sym-1371215"></a>

## FInstanceDataFlags::FInstanceDataFlags

Source/Runtime/Engine/Public/InstanceDataTypes.h, строка 55 · function

```
FInstanceDataFlags::FInstanceDataFlags()
```

Выполняет присваивание Packed из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в Packed значение 0
```

<a id="sym-1371216"></a>

## FInstanceDataBufferHeader::operator ==

Source/Runtime/Engine/Public/InstanceDataTypes.h, строка 71 · function

```
bool FInstanceDataBufferHeader::operator ==(const FInstanceDataBufferHeader & Other) const
```

AST · строки 71–74

```
73 Возвращает NumInstances == Other.NumInstances && PayloadDataStride == Other.PayloadDataStride && Flags == Other.Flags && bInstanceDataIsGPUOnly == Other.bInstanceDataIsGPUOnly
```

<a id="sym-1371217"></a>

## FInstanceSceneData::ComputeLocalToWorld

Source/Runtime/Engine/Public/InstanceUniformShaderParameters.h, строка 23 · function

```
FRenderTransform FInstanceSceneData::ComputeLocalToWorld(const FRenderTransform & PrimitiveToWorld) const
```

AST с фрагментами · строки 23–40

```
25 Объявляет — FRenderTransform LocalToWorld = LocalToPrimitive * PrimitiveToWorld;
29 Ветка препроцессора — #if 0
33   Если (PrimitiveToWorld.IsScaleNonUniform())
33     Операция — 
36 Вызывает LocalToWorld.Orthogonalize()
39 Возвращает LocalToWorld
```

<a id="sym-1371218"></a>

## FInstanceDynamicData::ComputePrevLocalToWorld

Source/Runtime/Engine/Public/InstanceUniformShaderParameters.h, строка 49 · function

```
FRenderTransform FInstanceDynamicData::ComputePrevLocalToWorld(const FRenderTransform & PrevPrimitiveToWorld) const
```

AST с фрагментами · строки 49–66

```
51 Объявляет — FRenderTransform PrevLocalToWorld = PrevLocalToPrimitive * PrevPrimitiveToWorld;
55 Ветка препроцессора — #if 0
59   Если (PrevPrimitiveToWorld.IsScaleNonUniform())
59     Операция — 
62 Вызывает PrevLocalToWorld.Orthogonalize()
65 Возвращает PrevLocalToWorld
```

<a id="sym-1371219"></a>

## FInstanceSceneShaderData::SupportsCompressedTransforms

Source/Runtime/Engine/Public/InstanceUniformShaderParameters.h, строка 78 · prototype

```
bool FInstanceSceneShaderData::SupportsCompressedTransforms()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329403)

<a id="sym-1371220"></a>

## FInstanceSceneShaderData::GetDataStrideInFloat4s

Source/Runtime/Engine/Public/InstanceUniformShaderParameters.h, строка 80 · prototype

```
uint32 FInstanceSceneShaderData::GetDataStrideInFloat4s()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329404)

<a id="sym-1371221"></a>

## FInstanceSceneShaderData::GetEffectiveNumBytes

Source/Runtime/Engine/Public/InstanceUniformShaderParameters.h, строка 82 · function

```
uint32 FInstanceSceneShaderData::GetEffectiveNumBytes()
```

AST · строки 82–85

```
84 Возвращает (GetDataStrideInFloat4s() * sizeof(FVector4f))
```

<a id="sym-1371222"></a>

## FInstanceSceneShaderData::FInstanceSceneShaderData

Source/Runtime/Engine/Public/InstanceUniformShaderParameters.h, строка 87 · function

```
FInstanceSceneShaderData::FInstanceSceneShaderData()
```

AST · строки 87–89

```
87 Инициализирует — : Data(InPlace, NoInit)
88 Пустое тело функции.
```

<a id="sym-1371223"></a>

## FInstanceSceneShaderData::Build

Source/Runtime/Engine/Public/InstanceUniformShaderParameters.h, строка 91 · prototype

```
void FInstanceSceneShaderData::Build(uint32 PrimitiveId,uint32 RelativeId,uint32 InstanceFlags,uint32 LastUpdateFrame,uint32 CustomDataCount,float RandomID,bool bIsVisible=true)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329405)

<a id="sym-1371224"></a>

## FInstanceSceneShaderData::Build

Source/Runtime/Engine/Public/InstanceUniformShaderParameters.h, строка 102 · prototype

```
void FInstanceSceneShaderData::Build(uint32 PrimitiveId,uint32 RelativeId,uint32 InstanceFlags,uint32 LastUpdateFrame,uint32 CustomDataCount,float RandomID,const FRenderTransform & LocalToPrimitive,const FRenderTransform & PrimitiveToWorld,bool bIsVisible=true)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329406)

<a id="sym-1371225"></a>

## FInstanceSceneShaderData::BuildInternal

Source/Runtime/Engine/Public/InstanceUniformShaderParameters.h, строка 115 · function

```
void FInstanceSceneShaderData::BuildInternal(uint32 PrimitiveId,uint32 RelativeId,uint32 InstanceFlags,uint32 LastUpdateFrame,uint32 CustomDataCount,float RandomID,const FRenderTransform & LocalToWorld,bool bIsVisible,bool bSupportsCompressedTransforms)
```

AST · строки 115–170

```
130 Объявляет — const float RotDeterminant = LocalToWorld.RotDeterminant();
131 Если (RotDeterminant < 0.0f)
133   Обновляет InstanceFlags операцией |= с INSTANCE_SCENE_DATA_FLAG_DETERMINANT_SIGN
135 Иначе
137   Обновляет InstanceFlags операцией &= с ~INSTANCE_SCENE_DATA_FLAG_DETERMINANT_SIGN
141 Если (!bIsVisible || RotDeterminant == 0.0f)
143   Обновляет InstanceFlags операцией |= с INSTANCE_SCENE_DATA_FLAG_HIDDEN
146 Вызывает checkSlow((PrimitiveId & 0x000FFFFF) == PrimitiveId)
147 Вызывает checkSlow((InstanceFlags & 0x00000FFF) == InstanceFlags)
148 Вызывает checkSlow((RelativeId & 0x00FFFFFF) == RelativeId)
149 Вызывает checkSlow((CustomDataCount & 0x000000FF) == CustomDataCount)
151 Объявляет — const uint32 Packed0 = (InstanceFlags << 20u) | PrimitiveId;
152 Объявляет — const uint32 Packed1 = (CustomDataCount << 24u) | RelativeId;
154 Записывает в Data[0].X значение *(const float*)&Packed0
155 Записывает в Data[0].Y значение *(const float*)&Packed1
156 Записывает в Data[0].Z значение *(const float*)&LastUpdateFrame
157 Записывает в Data[0].W значение *(const float*)&RandomID
159 Если (bSupportsCompressedTransforms)
161   Объявляет — FCompressedTransform CompressedLocalToWorld(LocalToWorld);
162   Записывает в Data[1] значение *(const FVector4f*)&CompressedLocalToWorld.Rotation[0]
163   Записывает в Data[2] значение *(const FVector3f*)&CompressedLocalToWorld.Translation
165 Иначе
168   Вызывает LocalToWorld.To3x4MatrixTranspose((float*)&Data[1])
```

<a id="sym-1371226"></a>

## FInstancedSkinnedMeshComponentHelper::GetComponentDesc

Source/Runtime/Engine/Public/InstancedSkinnedMeshComponentHelper.h, строка 16 · prototype

```
FInstanceDataManagerSourceDataDesc FInstancedSkinnedMeshComponentHelper::GetComponentDesc(T & InComponent,EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1372.md#sym-1371231)

<a id="sym-1371227"></a>

## FInstancedSkinnedMeshComponentHelper::CalcBounds

Source/Runtime/Engine/Public/InstancedSkinnedMeshComponentHelper.h, строка 19 · prototype

```
FBoxSphereBounds FInstancedSkinnedMeshComponentHelper::CalcBounds(const T & InComponent,const FTransform & LocalToWorld)
```

[Разбор связанной реализации](symbols-1372.md#sym-1371238)

<a id="sym-1371228"></a>

## FInstancedSkinnedMeshComponentHelper::CreateMeshObject

Source/Runtime/Engine/Public/InstancedSkinnedMeshComponentHelper.h, строка 22 · prototype

```
FSkeletalMeshObject * FInstancedSkinnedMeshComponentHelper::CreateMeshObject(const T & InComponent,const FInstancedSkinnedMeshSceneProxyDesc & InSceneProxyDesc)
```

[Разбор связанной реализации](symbols-1372.md#sym-1371240)

<a id="sym-1371229"></a>

## FInstancedSkinnedMeshComponentHelper::IsEnabled

Source/Runtime/Engine/Public/InstancedSkinnedMeshComponentHelper.h, строка 25 · prototype

```
bool FInstancedSkinnedMeshComponentHelper::IsEnabled(const T & InComponent)
```

[Разбор связанной реализации](symbols-1372.md#sym-1371241)

<a id="sym-1371230"></a>

## FInstancedSkinnedMeshComponentHelper::CreateSceneProxy

Source/Runtime/Engine/Public/InstancedSkinnedMeshComponentHelper.h, строка 28 · prototype

```
FPrimitiveSceneProxy * FInstancedSkinnedMeshComponentHelper::CreateSceneProxy(const T & InComponent,const FInstancedSkinnedMeshSceneProxyDesc & Desc)
```

[Разбор связанной реализации](symbols-1372.md#sym-1371242)

<a id="sym-1371231"></a>

## FInstancedSkinnedMeshComponentHelper::GetComponentDesc

Source/Runtime/Engine/Public/InstancedSkinnedMeshComponentHelper.h, строка 32 · function

```
FInstanceDataManagerSourceDataDesc FInstancedSkinnedMeshComponentHelper::GetComponentDesc(T & InComponent,EShaderPlatform ShaderPlatform)
```

AST · строки 32–156

```
34 Объявляет — FInstanceDataManagerSourceDataDesc ComponentDesc;
36 Записывает в ComponentDesc.PrimitiveMaterialDesc значение FPrimitiveComponentHelper::GetUsedMaterialPropertyDesc(InComponent, ShaderPlatform)
38 Объявляет — FInstanceDataFlags Flags;
39 Записывает в Flags.bHasPerInstanceRandom значение ComponentDesc.PrimitiveMaterialDesc.bAnyMaterialHasPerInstanceRandom
40 Записывает в Flags.bHasPerInstanceCustomData значение ComponentDesc.PrimitiveMaterialDesc.bAnyMaterialHasPerInstanceCustomData && InComponent.NumCustomDataFloats != 0
41 Ветка препроцессора — #if WITH_EDITOR
42   Если (bSupportHitProxies)
44     Записывает в Flags.bHasPerInstanceEditorData значение GIsEditor != 0 && InComponent.bHasPerInstanceHitProxies
48 Объявляет — const USkinnedAsset* SkinnedAsset = InComponent.GetSkinnedAsset();
49 Объявляет — const UTransformProviderData* TransformProvider = InComponent.GetTransformProvider();
50 Объявляет — const bool bForceRefPose = UInstancedSkinnedMeshComponent::ShouldForceRefPose();
51 Объявляет — const bool bValidTransformProvider = !bForceRefPose && TransformProvider != nullptr && TransformProvider->IsEnabled();
52 Объявляет — TConstArrayView<FTransform3f> InstancePrevTransforms = InComponent.GetInstancePrevTransforms();
54 Записывает в Flags.bHasPerInstanceHierarchyOffset значение false
55 Записывает в Flags.bHasPerInstanceLocalBounds значение TransformProvider ? TransformProvider->HasAnimationBounds() : false
56 Объявляет — const bool bHasCPUPrevTransforms = InstancePrevTransforms.Num() > 0 && InstancePrevTransforms.Num() == InComponent.GetInstanceCount();
57 Объявляет — bool bHasAttachmentParent = false;
58 Если (std::is_same_v<T, UInstancedSkinnedMeshComponent>)
60   Записывает в bHasAttachmentParent значение InComponent.HasBoneAttachmentParents()
62 Записывает в Flags.bHasPerInstanceDynamicData значение bHasCPUPrevTransforms || bHasAttachmentParent
63 Записывает в Flags.bHasPerInstanceSkinningData значение true
65 Записывает в Flags.bHasPerInstanceLMSMUVBias значение false
67 Записывает в ComponentDesc.Flags значение Flags
69 Объявляет — const FTransform& ComponentTransform = InComponent.GetComponentTransform();
70 Объявляет — const FVector3f Position(ComponentTransform.GetTranslation());
72 Записывает в ComponentDesc.MeshBounds значение SkinnedAsset ? FRenderBounds(SkinnedAsset->GetBounds()) : FRenderBounds(Position, Position)
73 Записывает в ComponentDesc.NumCustomDataFloats значение InComponent.NumCustomDataFloats
74 Записывает в ComponentDesc.NumInstances значение InComponent.InstanceData.Num()
76 Записывает в ComponentDesc.PrimitiveLocalToWorld значение InComponent.GetRenderMatrix()
77 Записывает в ComponentDesc.ComponentMobility значение InComponent.GetMobility()
79 Записывает в ComponentDesc.BuildChangeSet значение [ &InComponent, ComponentTransform, InstancePrevTransforms, TransformProvider = bValidTransformProvider ? TransformProvider : nullptr, MeshBounds = ComponentDesc.MeshBounds, bHasPerInstanceLocalBounds = Flags.bHasPerInstanceLocalBounds ] (FInstanceUpdateChangeSet& ChangeSet) { // publish data ChangeSet.GetTransformWriter().Gather([&InComponent](int32 InstanceIndex) -> FRenderTransform { return FRenderTransform(InComponent.InstanceData[InstanceIndex].Transform.ToMatrixWithScale()); }); if (InstancePrevTransforms.Num() == InComponent.GetInstanceCount()) { ChangeSet.GetPrevTransformWriter().Gather([InstancePrevTransforms](int32 InstanceIndex) -> FRenderTransform { return FRenderTransform(InstancePrevTransforms[InstanceIndex].ToMatrixWithScale()); }); } else if (ChangeSet.Flags.bHasPerInstanceDynamicData) { // No CPU previous transforms, but dynamic data is required (e.g., GPU-driven bone attachments). // Seed with current transforms so the first frame has no motion blur artifacts. ChangeSet.GetPrevTransformWriter().Gather([&InComponent](int32 InstanceIndex) -> FRenderTransform { return FRenderTransform(InComponent.InstanceData[InstanceIndex].Transform.ToMatrixWithScale()); }); } ChangeSet.GetCustomDataWriter().Gather(MakeArrayView(InComponent.InstanceCustomData), InComponent.NumCustomDataFloats); if (TransformProvider) { ChangeSet.GetSkinningDataWriter().Gather( [&InComponent, TransformProvider, ComponentTransform](int32 InstanceIndex)->uint32 { check(InComponent.InstanceData.IsValidIndex(InstanceIndex)); const FSkinnedMeshInstanceData& Instance = InComponent.InstanceData[InstanceIndex]; return TransformProvider->GetSkinningDataOffset(InstanceIndex, ComponentTransform, Instance); }); } else { ChangeSet.GetSkinningDataWriter().Gather(0u); } if (TransformProvider && bHasPerInstanceLocalBounds) { ChangeSet.GetLocalBoundsWriter().Gather( [&InComponent, TransformProvider, MeshBounds](int32 InstanceIndex) -> FRenderBounds { const uint32 AnimationIndex = InComponent.InstanceData[InstanceIndex].AnimationIndex; FRenderBounds AnimationBounds; if (TransformProvider->GetAnimationBounds(AnimationIndex, AnimationBounds)) { return AnimationBounds; } return MeshBounds; }); } else { ChangeSet.GetLocalBoundsWriter().Gather(MeshBounds); } #if WITH_EDITOR if constexpr (bSupportHitProxies) { if (ChangeSet.Flags.bHasPerInstanceEditorData) { // TODO: the way hit proxies are managed seems daft, why don't we just add them when needed and store them in an array alongside the instances? // this will always force us to update all the hit proxy data for every instances. TArray<TRefCountPtr<HHitProxy>> HitProxies; InComponent.CreateHitProxyData(HitProxies); ChangeSet.SetEditorData(HitProxies, InComponent.SelectedInstances); } } #endif }
155 Возвращает ComponentDesc
```

<a id="sym-1371232"></a>

## FInstancedSkinnedMeshComponentHelper::GetComponentDesc::__anon2db2f7c60102

Source/Runtime/Engine/Public/InstancedSkinnedMeshComponentHelper.h, строка 88 · function

```
FInstancedSkinnedMeshComponentHelper::GetComponentDesc::__anon2db2f7c60102(FInstanceUpdateChangeSet& ChangeSet)
```

Лямбда AST · строки 88–153

```
80 Захват лямбды — [ &InComponent, ComponentTransform, InstancePrevTransforms, TransformProvider = bValidTransformProvider ? TransformProvider : nullptr, MeshBounds = ComponentDesc.MeshBounds, bHasPerInstanceLocalBounds = Flags.bHasPerInstanceLocalBounds ]
90 Вызывает ChangeSet.GetTransformWriter().Gather([&InComponent](int32 InstanceIndex) -> FRenderTransform { return FRenderTransform(InComponent.InstanceData[InstanceIndex].Transform.ToMatrixWithScale()); })
92 Если (InstancePrevTransforms.Num() == InComponent.GetInstanceCount())
94   Вызывает ChangeSet.GetPrevTransformWriter().Gather([InstancePrevTransforms](int32 InstanceIndex) -> FRenderTransform { return FRenderTransform(InstancePrevTransforms[InstanceIndex].ToMatrixWithScale()); })
96 Иначе
96   Если (ChangeSet.Flags.bHasPerInstanceDynamicData)
100     Вызывает ChangeSet.GetPrevTransformWriter().Gather([&InComponent](int32 InstanceIndex) -> FRenderTransform { return FRenderTransform(InComponent.InstanceData[InstanceIndex].Transform.ToMatrixWithScale()); })
102 Вызывает ChangeSet.GetCustomDataWriter().Gather(MakeArrayView(InComponent.InstanceCustomData), InComponent.NumCustomDataFloats)
104 Если (TransformProvider)
106   Вызывает ChangeSet.GetSkinningDataWriter().Gather( [&InComponent, TransformProvider, ComponentTransform](int32 InstanceIndex)->uint32 { check(InComponent.InstanceData.IsValidIndex(InstanceIndex)); const FSkinnedMeshInstanceData& Instance = InComponent.InstanceData[InstanceIndex]; return TransformProvider->GetSkinningDataOffset(InstanceIndex, ComponentTransform, Instance); })
114 Иначе
116   Вызывает ChangeSet.GetSkinningDataWriter().Gather(0u)
119 Если (TransformProvider && bHasPerInstanceLocalBounds)
121   Вызывает ChangeSet.GetLocalBoundsWriter().Gather( [&InComponent, TransformProvider, MeshBounds](int32 InstanceIndex) -> FRenderBounds { const uint32 AnimationIndex = InComponent.InstanceData[InstanceIndex].AnimationIndex; FRenderBounds AnimationBounds; if (TransformProvider->GetAnimationBounds(AnimationIndex, AnimationBounds)) { return AnimationBounds; } return MeshBounds; })
133 Иначе
135   Вызывает ChangeSet.GetLocalBoundsWriter().Gather(MeshBounds)
138 Ветка препроцессора — #if WITH_EDITOR
139   Если (bSupportHitProxies)
141     Если (ChangeSet.Flags.bHasPerInstanceEditorData)
145       Объявляет — TArray<TRefCountPtr<HHitProxy>> HitProxies;
146       Вызывает InComponent.CreateHitProxyData(HitProxies)
147       Вызывает ChangeSet.SetEditorData(HitProxies, InComponent.SelectedInstances)
```

<a id="sym-1371233"></a>

## FInstancedSkinnedMeshComponentHelper::GetComponentDesc::__anon2db2f7c60102::__anon2db2f7c60202

Source/Runtime/Engine/Public/InstancedSkinnedMeshComponentHelper.h, строка 90 · function

```
FRenderTransform FInstancedSkinnedMeshComponentHelper::GetComponentDesc::__anon2db2f7c60102::__anon2db2f7c60202(int32 InstanceIndex)
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — [&InComponent]
90 Возвращает FRenderTransform(InComponent.InstanceData[InstanceIndex].Transform.ToMatrixWithScale())
```

<a id="sym-1371234"></a>

## FInstancedSkinnedMeshComponentHelper::GetComponentDesc::__anon2db2f7c60102::__anon2db2f7c60302

Source/Runtime/Engine/Public/InstancedSkinnedMeshComponentHelper.h, строка 94 · function

```
FRenderTransform FInstancedSkinnedMeshComponentHelper::GetComponentDesc::__anon2db2f7c60102::__anon2db2f7c60302(int32 InstanceIndex)
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — [InstancePrevTransforms]
94 Возвращает FRenderTransform(InstancePrevTransforms[InstanceIndex].ToMatrixWithScale())
```

<a id="sym-1371235"></a>

## FInstancedSkinnedMeshComponentHelper::GetComponentDesc::__anon2db2f7c60102::__anon2db2f7c60402

Source/Runtime/Engine/Public/InstancedSkinnedMeshComponentHelper.h, строка 100 · function

```
FRenderTransform FInstancedSkinnedMeshComponentHelper::GetComponentDesc::__anon2db2f7c60102::__anon2db2f7c60402(int32 InstanceIndex)
```

Лямбда AST · строки 100–100

```
100 Захват лямбды — [&InComponent]
100 Возвращает FRenderTransform(InComponent.InstanceData[InstanceIndex].Transform.ToMatrixWithScale())
```

<a id="sym-1371236"></a>

## FInstancedSkinnedMeshComponentHelper::GetComponentDesc::__anon2db2f7c60102::__anon2db2f7c60502

Source/Runtime/Engine/Public/InstancedSkinnedMeshComponentHelper.h, строка 108 · function

```
uint32 FInstancedSkinnedMeshComponentHelper::GetComponentDesc::__anon2db2f7c60102::__anon2db2f7c60502(int32 InstanceIndex)
```

Лямбда AST · строки 108–112

```
107 Захват лямбды — [&InComponent, TransformProvider, ComponentTransform]
109 Вызывает check(InComponent.InstanceData.IsValidIndex(InstanceIndex))
110 Объявляет — const FSkinnedMeshInstanceData& Instance = InComponent.InstanceData[InstanceIndex];
111 Возвращает TransformProvider->GetSkinningDataOffset(InstanceIndex, ComponentTransform, Instance)
```

<a id="sym-1371237"></a>

## FInstancedSkinnedMeshComponentHelper::GetComponentDesc::__anon2db2f7c60102::__anon2db2f7c60602

Source/Runtime/Engine/Public/InstancedSkinnedMeshComponentHelper.h, строка 123 · function

```
FRenderBounds FInstancedSkinnedMeshComponentHelper::GetComponentDesc::__anon2db2f7c60102::__anon2db2f7c60602(int32 InstanceIndex)
```

Лямбда AST · строки 123–131

```
122 Захват лямбды — [&InComponent, TransformProvider, MeshBounds]
124 Объявляет — const uint32 AnimationIndex = InComponent.InstanceData[InstanceIndex].AnimationIndex;
125 Объявляет — FRenderBounds AnimationBounds;
126 Если (TransformProvider->GetAnimationBounds(AnimationIndex, AnimationBounds))
128   Возвращает AnimationBounds
130 Возвращает MeshBounds
```

<a id="sym-1371238"></a>

## FInstancedSkinnedMeshComponentHelper::CalcBounds

Source/Runtime/Engine/Public/InstancedSkinnedMeshComponentHelper.h, строка 159 · function

```
FBoxSphereBounds FInstancedSkinnedMeshComponentHelper::CalcBounds(const T & InComponent,const FTransform & LocalToWorld)
```

AST · строки 159–258

```
164 Объявляет — auto UnionParentBounds = [&InComponent](FBoxSphereBounds InBounds) -> FBoxSphereBounds { if constexpr (std::is_same_v<T, UInstancedSkinnedMeshComponent>) { if (InComponent.BoneAttachmentSockets.Num() > 0) { const USkinnedAsset* ChildAsset = InComponent.GetSkinnedAsset(); const float ChildMeshExtent = ChildAsset ? ChildAsset->GetBounds().SphereRadius : 0.0f; for (const auto& Socket : InComponent.BoneAttachmentSockets) { if (Socket.Parent.IsValid()) { FBoxSphereBounds ExpandedParentBounds = Socket.Parent->Bounds; ExpandedParentBounds.SphereRadius += ChildMeshExtent; ExpandedParentBounds.BoxExtent += FVector(ChildMeshExtent); InBounds = InBounds + ExpandedParentBounds; } } } } return InBounds; };
188 Объявляет — const USkinnedAsset* SkinnedAssetPtr = InComponent.GetSkinnedAsset();
189 Если (SkinnedAssetPtr && InComponent.InstanceData.Num() > 0)
191   Объявляет — const FMatrix BoundTransformMatrix = LocalToWorld.ToMatrixWithScale();
193   Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
195   Объявляет — const bool bUseAnimationBounds = UInstancedSkinnedMeshComponent::ShouldUseAnimationBounds();
196   Объявляет — const UTransformProviderData* TransformProvider = InComponent.GetTransformProvider();
197   Если (TransformProvider != nullptr && TransformProvider->IsEnabled() && TransformProvider->HasAnimationBounds() && !TransformProvider->IsCompiling())
199     Объявляет — const uint32 AnimationCount = TransformProvider->GetUniqueAnimationCount();
202     Объявляет — const bool bFastBuild = false;
203     Если (bFastBuild)
205       Объявляет — FBox MergedBounds;
207       Цикл — for (uint32 AnimationIndex = 0; AnimationIndex < AnimationCount; ++AnimationIndex)
209         Объявляет — FRenderBounds AnimationBounds;
210         Если (TransformProvider->GetAnimationBounds(AnimationIndex, AnimationBounds))
212           Обновляет MergedBounds операцией += с AnimationBounds.ToBox()
216       Если (MergedBounds.IsValid)
218         Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InComponent.InstanceData.Num(); InstanceIndex++)
220           Объявляет — const FSkinnedMeshInstanceData& Instance = InComponent.InstanceData[InstanceIndex];
221           Обновляет BoundsBuilder операцией += с MergedBounds.TransformBy(FTransform(Instance.Transform) * LocalToWorld)
225     Иначе
227       Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InComponent.InstanceData.Num(); InstanceIndex++)
229         Объявляет — const FSkinnedMeshInstanceData& Instance = InComponent.InstanceData[InstanceIndex];
230         Объявляет — FRenderBounds AnimationBounds;
231         Если (TransformProvider->GetAnimationBounds(Instance.AnimationIndex, AnimationBounds))
233           Обновляет BoundsBuilder операцией += с AnimationBounds.ToBox().TransformBy(FTransform(Instance.Transform) * LocalToWorld)
239     Если (BoundsBuilder.IsValid())
241       Возвращает UnionParentBounds(BoundsBuilder)
245   Объявляет — const FBox InstanceBounds = SkinnedAssetPtr->GetBounds().GetBox();
246   Если (InstanceBounds.IsValid)
248     Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InComponent.InstanceData.Num(); InstanceIndex++)
250       Обновляет BoundsBuilder операцией += с InstanceBounds.TransformBy(FTransform(InComponent.InstanceData[InstanceIndex].Transform) * LocalToWorld)
253     Возвращает UnionParentBounds(BoundsBuilder)
257 Возвращает UnionParentBounds(InComponent.CalcMeshBound(FVector3f::ZeroVector, false, LocalToWorld))
```

<a id="sym-1371239"></a>

## FInstancedSkinnedMeshComponentHelper::CalcBounds::__anon2db2f7c60702

Source/Runtime/Engine/Public/InstancedSkinnedMeshComponentHelper.h, строка 165 · function

```
FBoxSphereBounds FInstancedSkinnedMeshComponentHelper::CalcBounds::__anon2db2f7c60702(FBoxSphereBounds InBounds)
```

Лямбда AST · строки 165–186

```
164 Захват лямбды — [&InComponent]
166 Если (std::is_same_v<T, UInstancedSkinnedMeshComponent>)
168   Если (InComponent.BoneAttachmentSockets.Num() > 0)
170     Объявляет — const USkinnedAsset* ChildAsset = InComponent.GetSkinnedAsset();
171     Объявляет — const float ChildMeshExtent = ChildAsset ? ChildAsset->GetBounds().SphereRadius : 0.0f;
173     Перебор — for (const auto& Socket : InComponent.BoneAttachmentSockets)
175       Если (Socket.Parent.IsValid())
177         Объявляет — FBoxSphereBounds ExpandedParentBounds = Socket.Parent->Bounds;
178         Обновляет ExpandedParentBounds.SphereRadius операцией += с ChildMeshExtent
179         Обновляет ExpandedParentBounds.BoxExtent операцией += с FVector(ChildMeshExtent)
180         Записывает в InBounds значение InBounds + ExpandedParentBounds
185 Возвращает InBounds
```

<a id="sym-1371240"></a>

## FInstancedSkinnedMeshComponentHelper::CreateMeshObject

Source/Runtime/Engine/Public/InstancedSkinnedMeshComponentHelper.h, строка 261 · function

```
FSkeletalMeshObject * FInstancedSkinnedMeshComponentHelper::CreateMeshObject(const T & InComponent,const FInstancedSkinnedMeshSceneProxyDesc & InSceneProxyDesc)
```

AST · строки 261–264

```
263 Возвращает FInstancedSkinnedMeshSceneProxyDesc::CreateMeshObject(InSceneProxyDesc, FSkinnedMeshComponentHelper::GetSkeletalMeshRenderData(InComponent), InComponent.GetScene()->GetFeatureLevel())
```

<a id="sym-1371241"></a>

## FInstancedSkinnedMeshComponentHelper::IsEnabled

Source/Runtime/Engine/Public/InstancedSkinnedMeshComponentHelper.h, строка 267 · function

```
bool FInstancedSkinnedMeshComponentHelper::IsEnabled(const T & InComponent)
```

AST · строки 267–276

```
269 Объявляет — USkeletalMesh* SkeletalMeshPtr = Cast<USkeletalMesh>(InComponent.GetSkinnedAsset());
270 Если (SkeletalMeshPtr && SkeletalMeshPtr->GetResourceForRendering())
272   Возвращает InComponent.GetInstanceCount() > 0
275 Возвращает false
```

<a id="sym-1371242"></a>

## FInstancedSkinnedMeshComponentHelper::CreateSceneProxy

Source/Runtime/Engine/Public/InstancedSkinnedMeshComponentHelper.h, строка 279 · function

```
FPrimitiveSceneProxy * FInstancedSkinnedMeshComponentHelper::CreateSceneProxy(const T & InComponent,const FInstancedSkinnedMeshSceneProxyDesc & InSceneProxyDesc)
```

AST · строки 279–284

```
281 Объявляет — const bool bShouldNaniteSkin = FSkinnedMeshComponentHelper::ShouldNaniteSkin(InComponent);
282 Объявляет — const bool bEnabled = FInstancedSkinnedMeshComponentHelper::IsEnabled(InComponent);
283 Возвращает FInstancedSkinnedMeshSceneProxyDesc::CreateSceneProxy(InSceneProxyDesc, InComponent.bHideSkin, bShouldNaniteSkin, bEnabled)
```

<a id="sym-1371243"></a>

## FInstancedSkinnedMeshSceneProxyDesc::CreateMeshObject

Source/Runtime/Engine/Public/InstancedSkinnedMeshSceneProxyDesc.h, строка 12 · prototype

```
FSkeletalMeshObject * FInstancedSkinnedMeshSceneProxyDesc::CreateMeshObject(const FInstancedSkinnedMeshSceneProxyDesc & Desc,FSkeletalMeshRenderData * InRenderData,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329535)

<a id="sym-1371244"></a>

## FInstancedSkinnedMeshSceneProxyDesc::CreateSceneProxy

Source/Runtime/Engine/Public/InstancedSkinnedMeshSceneProxyDesc.h, строка 13 · prototype

```
FPrimitiveSceneProxy * FInstancedSkinnedMeshSceneProxyDesc::CreateSceneProxy(const FInstancedSkinnedMeshSceneProxyDesc & Desc,bool bHideSkin,bool bShouldNaniteSkin,bool bIsEnabled)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329536)

<a id="sym-1371245"></a>

## FInstancedSkinnedMeshSceneProxyDesc::CreateSceneProxy

Source/Runtime/Engine/Public/InstancedSkinnedMeshSceneProxyDesc.h, строка 16 · function

```
FPrimitiveSceneProxy * FInstancedSkinnedMeshSceneProxyDesc::CreateSceneProxy(const FInstancedSkinnedMeshSceneProxyDesc & Desc,bool bHideSkin,bool bShouldNaniteSkin,bool bIsEnabled,int32 InClampedLODIndex)
```

AST · строки 16–21

```
18 Объявляет — FInstancedSkinnedMeshSceneProxyDesc CopyDesc = Desc;
19 Записывает в CopyDesc.MinLODLevel значение InClampedLODIndex
20 Возвращает CreateSceneProxy(CopyDesc, bHideSkin, bShouldNaniteSkin, bIsEnabled)
```

<a id="sym-1371246"></a>

## FInstancedSkinnedMeshSceneProxyDesc::FInstancedSkinnedMeshSceneProxyDesc

Source/Runtime/Engine/Public/InstancedSkinnedMeshSceneProxyDesc.h, строка 23 · prototype

```
FInstancedSkinnedMeshSceneProxyDesc::FInstancedSkinnedMeshSceneProxyDesc(const UInstancedSkinnedMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329537)

<a id="sym-1371247"></a>

## FInstancedSkinnedMeshSceneProxyDesc::FInstancedSkinnedMeshSceneProxyDesc

Source/Runtime/Engine/Public/InstancedSkinnedMeshSceneProxyDesc.h, строка 24 · prototype

```
FInstancedSkinnedMeshSceneProxyDesc::FInstancedSkinnedMeshSceneProxyDesc()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1371248"></a>

## FInstancedSkinnedMeshSceneProxyDesc::InitializeFromInstancedSkinnedMeshComponent

Source/Runtime/Engine/Public/InstancedSkinnedMeshSceneProxyDesc.h, строка 26 · prototype

```
void FInstancedSkinnedMeshSceneProxyDesc::InitializeFromInstancedSkinnedMeshComponent(const UInstancedSkinnedMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329538)

<a id="sym-1371249"></a>

## FPrimitiveInstanceDataManager::FPrimitiveInstanceDataManager

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 47 · prototype

```
FPrimitiveInstanceDataManager::FPrimitiveInstanceDataManager(UPrimitiveComponent * InPrimitiveComponent)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329796)

<a id="sym-1371250"></a>

## FPrimitiveInstanceDataManager::SetMode

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 69 · prototype

```
void FPrimitiveInstanceDataManager::SetMode(EMode InMode)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329797)

<a id="sym-1371251"></a>

## FPrimitiveInstanceDataManager::GetMode

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 73 · function

```
EMode FPrimitiveInstanceDataManager::GetMode() const
```

AST · строки 73–73

```
73 Возвращает Mode
```

<a id="sym-1371252"></a>

## FPrimitiveInstanceDataManager::Add

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 75 · prototype

```
void FPrimitiveInstanceDataManager::Add(int32 InInstanceAddAtIndex,bool bInsert)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329798)

<a id="sym-1371253"></a>

## FPrimitiveInstanceDataManager::RemoveAtSwap

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 77 · prototype

```
void FPrimitiveInstanceDataManager::RemoveAtSwap(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329799)

<a id="sym-1371254"></a>

## FPrimitiveInstanceDataManager::RemoveAt

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 79 · prototype

```
void FPrimitiveInstanceDataManager::RemoveAt(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329800)

<a id="sym-1371255"></a>

## FPrimitiveInstanceDataManager::TransformChanged

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 81 · prototype

```
void FPrimitiveInstanceDataManager::TransformChanged(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329801)

<a id="sym-1371256"></a>

## FPrimitiveInstanceDataManager::TransformChanged

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 82 · prototype

```
void FPrimitiveInstanceDataManager::TransformChanged(FPrimitiveInstanceId InstanceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329802)

<a id="sym-1371257"></a>

## FPrimitiveInstanceDataManager::TransformsChangedAll

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 84 · prototype

```
void FPrimitiveInstanceDataManager::TransformsChangedAll()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329803)

<a id="sym-1371258"></a>

## FPrimitiveInstanceDataManager::CustomDataChanged

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 86 · prototype

```
void FPrimitiveInstanceDataManager::CustomDataChanged(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329804)

<a id="sym-1371259"></a>

## FPrimitiveInstanceDataManager::BakedLightingDataChanged

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 88 · prototype

```
void FPrimitiveInstanceDataManager::BakedLightingDataChanged(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329805)

<a id="sym-1371260"></a>

## FPrimitiveInstanceDataManager::BakedLightingDataChangedAll

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 90 · prototype

```
void FPrimitiveInstanceDataManager::BakedLightingDataChangedAll()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329806)

<a id="sym-1371261"></a>

## FPrimitiveInstanceDataManager::NumCustomDataChanged

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 92 · prototype

```
void FPrimitiveInstanceDataManager::NumCustomDataChanged()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329807)

<a id="sym-1371262"></a>

## FPrimitiveInstanceDataManager::EditorDataChangedAll

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 95 · prototype

```
void FPrimitiveInstanceDataManager::EditorDataChangedAll()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329808)

<a id="sym-1371263"></a>

## FPrimitiveInstanceDataManager::PrimitiveTransformChanged

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 98 · prototype

```
void FPrimitiveInstanceDataManager::PrimitiveTransformChanged()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329809)

<a id="sym-1371264"></a>

## FPrimitiveInstanceDataManager::HasAnyInstanceChanges

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 100 · prototype

```
bool FPrimitiveInstanceDataManager::HasAnyInstanceChanges() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329810)

<a id="sym-1371265"></a>

## FPrimitiveInstanceDataManager::HasAnyChanges

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 108 · function

```
bool FPrimitiveInstanceDataManager::HasAnyChanges() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 108–108

```
108 Возвращает false
```

<a id="sym-1371266"></a>

## FPrimitiveInstanceDataManager::HasAnyChanges

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 114 · function

```
bool FPrimitiveInstanceDataManager::HasAnyChanges() const
```

AST · строки 114–114

```
114 Возвращает GetState() != ETrackingState::Disabled && (GetState() != ETrackingState::Tracked || HasAnyInstanceChanges())
```

<a id="sym-1371267"></a>

## FPrimitiveInstanceDataManager::FlushChanges

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 116 · prototype

```
bool FPrimitiveInstanceDataManager::FlushChanges(FInstanceUpdateComponentDesc && ComponentData,bool bNewPrimitiveProxy)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329813)

<a id="sym-1371268"></a>

## FPrimitiveInstanceDataManager::PostLoad

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 119 · prototype

```
void FPrimitiveInstanceDataManager::PostLoad(int32 InNumInstances)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329818)

<a id="sym-1371269"></a>

## FPrimitiveInstanceDataManager::ClearIdTracking

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 125 · prototype

```
void FPrimitiveInstanceDataManager::ClearIdTracking(int32 InNumInstances)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329819)

Комментарий исходника

```
Clear the ID/Index association and reset the mapping to identity & number of instances to the given number.
Also clears the change tracking state.
```

<a id="sym-1371270"></a>

## FPrimitiveInstanceDataManager::ClearChangeTracking

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 130 · prototype

```
void FPrimitiveInstanceDataManager::ClearChangeTracking()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329820)

Комментарий исходника

```
Clear all tracked changes (will result in a full update when next one is flushed)
```

<a id="sym-1371271"></a>

## FPrimitiveInstanceDataManager::GetMaxInstanceId

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 132 · prototype

```
int32 FPrimitiveInstanceDataManager::GetMaxInstanceId() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329821)

<a id="sym-1371272"></a>

## FPrimitiveInstanceDataManager::GetMaxInstanceIndex

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 134 · prototype

```
int32 FPrimitiveInstanceDataManager::GetMaxInstanceIndex() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329822)

<a id="sym-1371273"></a>

## FPrimitiveInstanceDataManager::CreateExplicitIdentityMapping

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 136 · prototype

```
void FPrimitiveInstanceDataManager::CreateExplicitIdentityMapping()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329823)

<a id="sym-1371274"></a>

## FPrimitiveInstanceDataManager::GetState

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 138 · function

```
ETrackingState FPrimitiveInstanceDataManager::GetState() const
```

AST · строки 138–138

```
138 Возвращает TrackingState
```

<a id="sym-1371275"></a>

## FPrimitiveInstanceDataManager::GetOrCreateProxy

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 140 · prototype

```
TSharedPtr<FISMCInstanceDataSceneProxy,ESPMode::ThreadSafe> FPrimitiveInstanceDataManager::GetOrCreateProxy(ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329829)

<a id="sym-1371276"></a>

## FPrimitiveInstanceDataManager::GetProxy

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 141 · function

```
const TSharedPtr<FISMCInstanceDataSceneProxy,ESPMode::ThreadSafe> & FPrimitiveInstanceDataManager::GetProxy() const
```

Границы Ctags · строки 141–141

```
141 Возвращает Proxy
```

<a id="sym-1371277"></a>

## FPrimitiveInstanceDataManager::Invalidate

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 142 · prototype

```
void FPrimitiveInstanceDataManager::Invalidate(int32 InNumInstances)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329830)

<a id="sym-1371278"></a>

## FPrimitiveInstanceDataManager::ValidateMapping

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 145 · prototype

```
void FPrimitiveInstanceDataManager::ValidateMapping() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329831)

<a id="sym-1371279"></a>

## FPrimitiveInstanceDataManager::ValidateMapping

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 147 · function

```
void FPrimitiveInstanceDataManager::ValidateMapping() const
```

Границы Ctags · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-1371280"></a>

## FPrimitiveInstanceDataManager::MarkForRebuildFromLegacy

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 153 · prototype

```
void FPrimitiveInstanceDataManager::MarkForRebuildFromLegacy(TUniquePtr<FStaticMeshInstanceData> && LegacyInstanceData,const TArray<int32> & InstanceReorderTable,const TArray<TRefCountPtr<HHitProxy>> & HitProxies)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329832)

Комментарий исходника

```
Call to mark the manager as needing a full rebuild & having an external driver for this.
```

<a id="sym-1371281"></a>

## FPrimitiveInstanceDataManager::GetAllocatedSize

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 157 · prototype

```
SIZE_T FPrimitiveInstanceDataManager::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329833)

<a id="sym-1371282"></a>

## FPrimitiveInstanceDataManager::ResetComponentDirtyTracking

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 160 · function

```
void FPrimitiveInstanceDataManager::ResetComponentDirtyTracking()
```

Выполняет присваивание bComponentMarkedDirty из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–160

```
160 Записывает в bComponentMarkedDirty значение false
```

<a id="sym-1371283"></a>

## FPrimitiveInstanceDataManager::OnRegister

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 167 · prototype

```
void FPrimitiveInstanceDataManager::OnRegister(int32 InNumInstances)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329834)

Комментарий исходника

```
Called by the corresponding function in the owner UPrimitiveComponent
Because of the multifarious ways the engine shoves data into the properties it is possible for the count to get out of sync. Also at this point we may assume that we have no idea of the state of individual members.
Thus, this function will reset tracking state to force a full update as well as, conditionally - if the counts are mismatched - reset the ID mapping.
```

<a id="sym-1371284"></a>

## FPrimitiveInstanceDataManager::ShouldWriteCookedData

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 171 · prototype

```
bool FPrimitiveInstanceDataManager::ShouldWriteCookedData(const ITargetPlatform * TargetPlatform,int32 NumInstancesToBuildFor)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329836)

Комментарий исходника

```
Early out test to save performance if no features are enabled that require BeginCacheForCookedPlatformData to be called
```

<a id="sym-1371285"></a>

## FPrimitiveInstanceDataManager::BeginCacheForCookedPlatformData

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 173 · prototype

```
void FPrimitiveInstanceDataManager::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform,FInstanceUpdateComponentDesc && ComponentData,TStridedView<FMatrix> InstanceTransforms)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329837)

<a id="sym-1371286"></a>

## FPrimitiveInstanceDataManager::WriteCookedRenderData

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 175 · prototype

```
void FPrimitiveInstanceDataManager::WriteCookedRenderData(FArchive & Ar,FInstanceUpdateComponentDesc && ComponentData,TStridedView<FMatrix> InstanceTransforms)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329840)

<a id="sym-1371287"></a>

## FPrimitiveInstanceDataManager::ReadCookedRenderData

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 177 · prototype

```
void FPrimitiveInstanceDataManager::ReadCookedRenderData(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329841)

<a id="sym-1371288"></a>

## FPrimitiveInstanceDataManager::ShouldUsePrecomputed

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 180 · prototype

```
bool FPrimitiveInstanceDataManager::ShouldUsePrecomputed()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329835)

<a id="sym-1371289"></a>

## FPrimitiveInstanceDataManager::MarkChangeHelper

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 185 · prototype

```
void FPrimitiveInstanceDataManager::MarkChangeHelper(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329824)

<a id="sym-1371290"></a>

## FPrimitiveInstanceDataManager::MarkChangeHelper

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 187 · prototype

```
void FPrimitiveInstanceDataManager::MarkChangeHelper(FPrimitiveInstanceId InstanceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329825)

<a id="sym-1371291"></a>

## FPrimitiveInstanceDataManager::MarkComponentRenderInstancesDirty

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 189 · prototype

```
void FPrimitiveInstanceDataManager::MarkComponentRenderInstancesDirty()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329826)

<a id="sym-1371292"></a>

## FPrimitiveInstanceDataManager::HasIdentityMapping

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 191 · prototype

```
bool FPrimitiveInstanceDataManager::HasIdentityMapping() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329827)

<a id="sym-1371293"></a>

## FPrimitiveInstanceDataManager::FreeInstanceId

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 193 · prototype

```
void FPrimitiveInstanceDataManager::FreeInstanceId(FPrimitiveInstanceId InstanceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329828)

<a id="sym-1371294"></a>

## FPrimitiveInstanceDataManager::InitChangeSet

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 195 · prototype

```
void FPrimitiveInstanceDataManager::InitChangeSet(const union FChangeDesc & ChangeDesc,const FInstanceUpdateComponentDesc & ComponentData,FISMInstanceUpdateChangeSet & ChangeSet)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 647](symbols-1330.md#sym-1329813)

<a id="sym-1371295"></a>

## FPrimitiveInstanceDataManager::PrecomputeOptimizationData

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataManager.h, строка 201 · prototype

```
FISMPrecomputedSpatialHashData FPrimitiveInstanceDataManager::PrecomputeOptimizationData(FInstanceUpdateComponentDesc && ComponentData,TStridedView<FMatrix> InstanceTransforms)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329838)

Комментарий исходника

```
Build precomputed data from the input.
```

<a id="sym-1371296"></a>

## FISMCInstanceDataSceneProxy::FISMCInstanceDataSceneProxy

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 38 · prototype

```
FISMCInstanceDataSceneProxy::FISMCInstanceDataSceneProxy(FStaticShaderPlatform InShaderPlatform,ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329843)

<a id="sym-1371297"></a>

## FISMCInstanceDataSceneProxy::GetData

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 40 · function

```
const FInstanceSceneDataBuffers & FISMCInstanceDataSceneProxy::GetData() const
```

Границы Ctags · строки 40–40

```
40 Возвращает InstanceSceneDataBuffers
```

<a id="sym-1371298"></a>

## FISMCInstanceDataSceneProxy::Update

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 47 · prototype

```
void FISMCInstanceDataSceneProxy::Update(FISMInstanceUpdateChangeSet && ChangeSet)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329859)

Комментарий исходника

```
Overridable functions to update / build proxy data from a change set.
```

<a id="sym-1371299"></a>

## FISMCInstanceDataSceneProxy::Build

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 48 · prototype

```
void FISMCInstanceDataSceneProxy::Build(FISMInstanceUpdateChangeSet && ChangeSet)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329857)

<a id="sym-1371300"></a>

## FISMCInstanceDataSceneProxy::BuildFromLegacyData

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 50 · function

```
void FISMCInstanceDataSceneProxy::BuildFromLegacyData(TUniquePtr<FStaticMeshInstanceData> && ExternalLegacyData,const FRenderBounds & InstanceLocalBounds,TArray<int32> && InLegacyInstanceReorderTable)
```

Границы Ctags · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-1371301"></a>

## FISMCInstanceDataSceneProxy::UpdatePrimitiveTransform

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 55 · function

```
void FISMCInstanceDataSceneProxy::UpdatePrimitiveTransform(FISMInstanceUpdateChangeSet && ChangeSet)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 55–55

```
55 Вызывает check(false)
```

<a id="sym-1371302"></a>

## FISMCInstanceDataSceneProxy::CheckPlatformFeatureLevel

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 60 · function

```
bool FISMCInstanceDataSceneProxy::CheckPlatformFeatureLevel(FStaticShaderPlatform InShaderPlatform,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 60–60

```
60 Возвращает ShaderPlatform == InShaderPlatform && InFeatureLevel == FeatureLevel
```

<a id="sym-1371303"></a>

## FISMCInstanceDataSceneProxy::GetUpdateTaskInfo

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 62 · function

```
FInstanceDataUpdateTaskInfo * FISMCInstanceDataSceneProxy::GetUpdateTaskInfo()
```

Применяет унарный оператор & к InstanceDataUpdateTaskInfo и возвращает результат.

AST · строки 62–62

```
62 Возвращает &InstanceDataUpdateTaskInfo
```

<a id="sym-1371304"></a>

## FISMCInstanceDataSceneProxy::DebugDrawInstanceChanges

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 64 · prototype

```
void FISMCInstanceDataSceneProxy::DebugDrawInstanceChanges(FPrimitiveDrawInterface * DebugPDI,ESceneDepthPriorityGroup SceneDepthPriorityGroup)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329860)

<a id="sym-1371305"></a>

## FISMCInstanceDataSceneProxy::GetLocalBoundsPadExtent

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 66 · prototype

```
FVector3f FISMCInstanceDataSceneProxy::GetLocalBoundsPadExtent(const FRenderTransform & LocalToWorld,float PadAmount)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329851)

<a id="sym-1371306"></a>

## FISMCInstanceDataSceneProxy::BuildFromOptimizedDataBuffers

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 73 · prototype

```
void FISMCInstanceDataSceneProxy::BuildFromOptimizedDataBuffers(FISMInstanceUpdateChangeSet & ChangeSet,FInstanceIdIndexMap & OutInstanceIdIndexMap,FInstanceSceneDataBuffers::FWriteView & OutData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329854)

Комментарий исходника

```
Build an optimized instance buffer, where the order is sorted such that instances with the same spatial hash are consecutive.
```

<a id="sym-1371307"></a>

## FISMCInstanceDataSceneProxy::UpdateIdMapping

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 77 · prototype

```
void FISMCInstanceDataSceneProxy::UpdateIdMapping(FISMInstanceUpdateChangeSet & ChangeSet,const IndexRemapType & IndexRemap)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329858)

Комментарий исходника

```
Update the InstanceIdIndexMap given the change set.
```

<a id="sym-1371308"></a>

## FISMCInstanceDataSceneProxy::ApplyDataChanges

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 80 · prototype

```
void FISMCInstanceDataSceneProxy::ApplyDataChanges(FISMInstanceUpdateChangeSet & ChangeSet,const IndexRemapType & IndexRemap,int32 PostUpdateNumInstances,FInstanceSceneDataBuffers::FWriteView & ProxyData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329853)

<a id="sym-1371309"></a>

## FISMCInstanceDataSceneProxy::ApplyAttributeChanges

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 83 · prototype

```
void FISMCInstanceDataSceneProxy::ApplyAttributeChanges(FISMInstanceUpdateChangeSet & ChangeSet,const IndexRemapType & IndexRemap,FInstanceSceneDataBuffers::FWriteView & ProxyData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329852)

<a id="sym-1371310"></a>

## FISMCInstanceDataSceneProxy::TestAndApplyInstanceBufferSizeFixup

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 85 · prototype

```
void FISMCInstanceDataSceneProxy::TestAndApplyInstanceBufferSizeFixup(int32 PostUpdateNumInstances)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329856)

<a id="sym-1371311"></a>

## FISMCInstanceDataSceneProxyLegacyReordered::FISMCInstanceDataSceneProxyLegacyReordered

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 117 · prototype

```
FISMCInstanceDataSceneProxyLegacyReordered::FISMCInstanceDataSceneProxyLegacyReordered(FStaticShaderPlatform InShaderPlatform,ERHIFeatureLevel::Type InFeatureLevel,bool bInLegacyReordered)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329861)

<a id="sym-1371312"></a>

## FISMCInstanceDataSceneProxyLegacyReordered::Update

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 119 · prototype

```
void FISMCInstanceDataSceneProxyLegacyReordered::Update(FISMInstanceUpdateChangeSet && ChangeSet)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329862)

<a id="sym-1371313"></a>

## FISMCInstanceDataSceneProxyLegacyReordered::Build

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 120 · prototype

```
void FISMCInstanceDataSceneProxyLegacyReordered::Build(FISMInstanceUpdateChangeSet && ChangeSet)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329863)

<a id="sym-1371314"></a>

## FISMCInstanceDataSceneProxyLegacyReordered::BuildFromLegacyData

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 121 · prototype

```
void FISMCInstanceDataSceneProxyLegacyReordered::BuildFromLegacyData(TUniquePtr<FStaticMeshInstanceData> && InExternalLegacyData,const FRenderBounds & InstanceLocalBounds,TArray<int32> && InLegacyInstanceReorderTable)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329864)

<a id="sym-1371315"></a>

## FISMCInstanceDataSceneProxyLegacyReordered::UpdatePrimitiveTransform

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 122 · prototype

```
void FISMCInstanceDataSceneProxyLegacyReordered::UpdatePrimitiveTransform(FISMInstanceUpdateChangeSet && ChangeSet)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329866)

<a id="sym-1371316"></a>

## FISMCInstanceDataSceneProxyLegacyReordered::UpdateInstancesTransforms

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 125 · prototype

```
void FISMCInstanceDataSceneProxyLegacyReordered::UpdateInstancesTransforms(FInstanceSceneDataBuffers::FWriteView & ProxyData,const FStaticMeshInstanceData & LegacyInstanceData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329865)

<a id="sym-1371317"></a>

## FISMCInstanceDataSceneProxyNoGPUScene::FISMCInstanceDataSceneProxyNoGPUScene

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 141 · prototype

```
FISMCInstanceDataSceneProxyNoGPUScene::FISMCInstanceDataSceneProxyNoGPUScene(FStaticShaderPlatform InShaderPlatform,ERHIFeatureLevel::Type InFeatureLevel,bool bInLegacyReordered)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329867)

<a id="sym-1371318"></a>

## FISMCInstanceDataSceneProxyNoGPUScene::~FISMCInstanceDataSceneProxyNoGPUScene

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 142 · prototype

```
FISMCInstanceDataSceneProxyNoGPUScene::~FISMCInstanceDataSceneProxyNoGPUScene()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329868)

<a id="sym-1371319"></a>

## FISMCInstanceDataSceneProxyNoGPUScene::ReleaseStaticMeshInstanceBuffer

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 147 · prototype

```
void FISMCInstanceDataSceneProxyNoGPUScene::ReleaseStaticMeshInstanceBuffer()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329875)

Комментарий исходника

```
Helper to pass the unique reference to LegacyInstanceBuffer to the render thread and call ReleaseResource() to clean up vertex buffers.
```

<a id="sym-1371320"></a>

## FISMCInstanceDataSceneProxyNoGPUScene::Update

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 149 · prototype

```
void FISMCInstanceDataSceneProxyNoGPUScene::Update(FISMInstanceUpdateChangeSet && ChangeSet)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329871)

<a id="sym-1371321"></a>

## FISMCInstanceDataSceneProxyNoGPUScene::Build

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 150 · prototype

```
void FISMCInstanceDataSceneProxyNoGPUScene::Build(FISMInstanceUpdateChangeSet && ChangeSet)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329872)

<a id="sym-1371322"></a>

## FISMCInstanceDataSceneProxyNoGPUScene::BuildFromLegacyData

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 151 · prototype

```
void FISMCInstanceDataSceneProxyNoGPUScene::BuildFromLegacyData(TUniquePtr<FStaticMeshInstanceData> && ExternalLegacyData,const FRenderBounds & InstanceLocalBounds,TArray<int32> && InLegacyInstanceReorderTable)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329873)

<a id="sym-1371323"></a>

## FISMCInstanceDataSceneProxyNoGPUScene::UpdatePrimitiveTransform

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 152 · prototype

```
void FISMCInstanceDataSceneProxyNoGPUScene::UpdatePrimitiveTransform(FISMInstanceUpdateChangeSet && ChangeSet)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329874)

<a id="sym-1371324"></a>

## FISMCInstanceDataSceneProxyNoGPUScene::ApplyDataChanges

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 155 · prototype

```
void FISMCInstanceDataSceneProxyNoGPUScene::ApplyDataChanges(FISMInstanceUpdateChangeSet & ChangeSet,const IndexRemapType & IndexRemap,int32 PostUpdateNumInstances,FInstanceSceneDataBuffers::FWriteView & ProxyData,FStaticMeshInstanceData & LegacyInstanceData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329869)

<a id="sym-1371325"></a>

## FISMCInstanceDataSceneProxyNoGPUScene::GetLegacyInstanceBuffer

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceDataSceneProxy.h, строка 159 · prototype

```
FStaticMeshInstanceBuffer * FISMCInstanceDataSceneProxyNoGPUScene::GetLegacyInstanceBuffer()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329870)

<a id="sym-1371326"></a>

## FISMInstanceUpdateChangeSet::GetCustomDataDelta

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceUpdateChangeSet.h, строка 18 · function

```
FInstanceAttributeTracker::FDeltaRange<FInstanceAttributeTracker::EFlag::CustomDataChanged> FISMInstanceUpdateChangeSet::GetCustomDataDelta() const
```

AST · строки 18–22

```
21 Возвращает GetDelta<FInstanceAttributeTracker::EFlag::CustomDataChanged>(NumCustomDataFloats == 0 || !Flags.bHasPerInstanceCustomData, ForceFullFlags.bHasPerInstanceCustomData)
```

<a id="sym-1371327"></a>

## FISMInstanceUpdateChangeSet::GetInstanceLightShadowUVBiasDelta

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceUpdateChangeSet.h, строка 24 · function

```
FIdentityDeltaRange FISMInstanceUpdateChangeSet::GetInstanceLightShadowUVBiasDelta() const
```

AST · строки 24–27

```
26 Возвращает FIdentityDeltaRange(InstanceLightShadowUVBias.Num())
```

<a id="sym-1371328"></a>

## FISMInstanceUpdateChangeSet::GetInstanceEditorDataDelta

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceUpdateChangeSet.h, строка 30 · function

```
FIdentityDeltaRange FISMInstanceUpdateChangeSet::GetInstanceEditorDataDelta() const
```

AST · строки 30–33

```
32 Возвращает FIdentityDeltaRange(InstanceEditorData.Num())
```

<a id="sym-1371329"></a>

## FISMInstanceUpdateChangeSet::AddInstanceLightShadowUVBias

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceUpdateChangeSet.h, строка 39 · function

```
void FISMInstanceUpdateChangeSet::AddInstanceLightShadowUVBias(const FVector4f & Value)
```

Передаёт управление InstanceLightShadowUVBias.Emplace с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает InstanceLightShadowUVBias.Emplace(Value)
```

<a id="sym-1371330"></a>

## FISMInstanceUpdateChangeSet::SetInstanceTransforms

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceUpdateChangeSet.h, строка 44 · prototype

```
void FISMInstanceUpdateChangeSet::SetInstanceTransforms(TStridedView<FMatrix> InInstanceTransforms,const FVector Offset)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329877)

<a id="sym-1371331"></a>

## FISMInstanceUpdateChangeSet::SetInstanceTransforms

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceUpdateChangeSet.h, строка 45 · prototype

```
void FISMInstanceUpdateChangeSet::SetInstanceTransforms(TStridedView<FMatrix> InInstanceTransforms)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329879)

<a id="sym-1371332"></a>

## FISMInstanceUpdateChangeSet::SetInstanceTransforms

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceUpdateChangeSet.h, строка 50 · prototype

```
void FISMInstanceUpdateChangeSet::SetInstanceTransforms(TStridedView<FMatrix> InInstanceTransforms,FBox const & InInstanceBounds,FBox & OutGatheredBounds)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329881)

Комментарий исходника

```
This version produces the bounds of the gathered transforms as a side-effect.
```

<a id="sym-1371333"></a>

## FISMInstanceUpdateChangeSet::SetInstancePrevTransforms

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceUpdateChangeSet.h, строка 52 · prototype

```
void FISMInstanceUpdateChangeSet::SetInstancePrevTransforms(TArrayView<FMatrix> InPrevInstanceTransforms,const FVector & Offset)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329883)

<a id="sym-1371334"></a>

## FISMInstanceUpdateChangeSet::SetInstancePrevTransforms

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceUpdateChangeSet.h, строка 53 · prototype

```
void FISMInstanceUpdateChangeSet::SetInstancePrevTransforms(TArrayView<FMatrix> InPrevInstanceTransforms)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329885)

<a id="sym-1371335"></a>

## FISMInstanceUpdateChangeSet::SetCustomData

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceUpdateChangeSet.h, строка 54 · prototype

```
void FISMInstanceUpdateChangeSet::SetCustomData(const TArrayView<const float> & InPerInstanceCustomData,int32 InNumCustomDataFloats)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329887)

<a id="sym-1371336"></a>

## FISMInstanceUpdateChangeSet::SetInstanceLocalBounds

Source/Runtime/Engine/Public/InstancedStaticMesh/ISMInstanceUpdateChangeSet.h, строка 57 · function

```
void FISMInstanceUpdateChangeSet::SetInstanceLocalBounds(const FRenderBounds & Bounds)
```

Передаёт управление SetSharedLocalBounds с аргументами Bounds. Сам вызов записан как отдельная инструкция.

AST · строки 57–57

```
57 Вызывает SetSharedLocalBounds(Bounds)
```

<a id="sym-1371337"></a>

## UE::InstanceAttributeTracker::Implementation::FBitManip::CountTrailingZeros

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 43 · prototype

```
uint32 UE::InstanceAttributeTracker::Implementation::FBitManip::CountTrailingZeros(ElementType Value)
```

Комментарий исходника

```
Make it possible to select the function based on the overloaded type for 32/64-bit use.
```

<a id="sym-1371338"></a>

## UE::InstanceAttributeTracker::Implementation::FBitManip::CountTrailingZeros

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 48 · function

```
uint32 UE::InstanceAttributeTracker::Implementation::FBitManip::CountTrailingZeros(uint32 Value)
```

Возвращает результат FMath::CountTrailingZeros с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает FMath::CountTrailingZeros(Value)
```

<a id="sym-1371339"></a>

## UE::InstanceAttributeTracker::Implementation::FBitManip::CountTrailingZeros

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 53 · function

```
uint32 UE::InstanceAttributeTracker::Implementation::FBitManip::CountTrailingZeros(uint64 Value)
```

AST · строки 53–56

```
55 Возвращает uint32(FMath::CountTrailingZeros64(Value))
```

<a id="sym-1371340"></a>

## FInstanceAttributeTracker::FInstanceAttributeTracker

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 102 · prototype

```
FInstanceAttributeTracker::FInstanceAttributeTracker()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329888)

<a id="sym-1371341"></a>

## FInstanceAttributeTracker::FInstanceAttributeTracker

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 106 · prototype

```
FInstanceAttributeTracker::FInstanceAttributeTracker(FInstanceAttributeTracker && Other)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329889)

<a id="sym-1371342"></a>

## FInstanceAttributeTracker::operator =

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 110 · prototype

```
void FInstanceAttributeTracker::operator =(FInstanceAttributeTracker && Other)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329890)

<a id="sym-1371343"></a>

## FInstanceAttributeTracker::Reset

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 114 · prototype

```
void FInstanceAttributeTracker::Reset()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329891)

<a id="sym-1371344"></a>

## FInstanceAttributeTracker::Move

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 118 · prototype

```
void FInstanceAttributeTracker::Move(FInstanceAttributeTracker & Dest,FInstanceAttributeTracker & Source)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329892)

<a id="sym-1371345"></a>

## FInstanceAttributeTracker::GetRemovedIterator

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 123 · prototype

```
TConstSetBitIterator<> FInstanceAttributeTracker::GetRemovedIterator() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329893)

Комментарий исходника

```
Get an iterator that iterates over the IDs (note, not index as they don't exist any more) of removed instances. The remove flag is not cleared when a new instances is added.
```

<a id="sym-1371346"></a>

## FInstanceAttributeTracker::MarkRemoved

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 129 · function

```
void FInstanceAttributeTracker::MarkRemoved(FPrimitiveInstanceId Id)
```

AST · строки 129–141

```
131 Записывает в FirstRemovedIdIndex значение FMath::Min(FirstRemovedIdIndex, Id.GetAsIndex())
133 Если (Id.GetAsIndex() >= Removed.Num())
137   Объявляет — int32 RemovedPadded = FMath::DivideAndRoundUp(Id.GetAsIndex() + 1, 32) * 32;
138   Вызывает Removed.SetNum(RemovedPadded, false)
140 Записывает в Removed[Id.GetAsIndex()] значение true
```

<a id="sym-1371347"></a>

## FInstanceAttributeTracker::RemoveAtSwap

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 147 · function

```
void FInstanceAttributeTracker::RemoveAtSwap(FPrimitiveInstanceId Id,int32 Index,int32 MaxInstanceIndex)
```

AST · строки 147–178

```
149 Вызывает Validate()
151 Вызывает SetNum(FMath::Max(Index, MaxInstanceIndex))
153 Вызывает MarkRemoved(Id)
156 Вызывает DecChangedCounts(Index)
159 Объявляет — int32 LastIndex = MaxIndex - 1;
160 Если (Index != LastIndex)
163   Объявляет — ElementType PrevFlags = GetFlags(LastIndex);
164   Если ((((FToBit<EFlag::IndexChanged>::Bit | FToBit<EFlag::Added>::Bit)) & PrevFlags) == 0u)
166     Вызывает check(NumChanged[uint32(EFlag::IndexChanged)] >= 0)
167     Обновляет NumChanged[uint32(EFlag::IndexChanged)] операцией += с 1
169   Вызывает SetMaskTo(Index, FToBit<EFlag::IndexChanged>::Bit | PrevFlags)
170   Записывает в FirstChangedIndex значение FMath::Min(FirstChangedIndex, Index)
171   Записывает в LastChangedIndex значение FMath::Max(LastChangedIndex, Index)
174 Вызывает ClearLastElement()
175 Обновляет MaxIndex операцией -= с 1
177 Вызывает Validate()
```

<a id="sym-1371348"></a>

## FInstanceAttributeTracker::RemoveAt

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 184 · function

```
void FInstanceAttributeTracker::RemoveAt(FPrimitiveInstanceId Id,int32 Index,int32 MaxInstanceIndex)
```

AST · строки 184–242

```
186 Вызывает Validate()
188 Вызывает SetNum(FMath::Max(Index, MaxInstanceIndex))
190 Вызывает MarkRemoved(Id)
192 Вызывает DecChangedCounts(Index)
195 Объявляет — int32 LastIndex = MaxIndex - 1;
196 Если (Index != LastIndex)
198   Объявляет — int32 FirstElementIndex = Index / MasksPerElement;
199   Объявляет — int32 LastElementIndex = LastIndex / MasksPerElement;
201   Объявляет — ElementType CurrentElement = Data[FirstElementIndex];
202   Объявляет — ElementType NextElement = LoadCountAndMask(FirstElementIndex + 1, FirstElementIndex != LastElementIndex);
205   Объявляет — uint32 ElementSubIndex = (Index % MasksPerElement);
207   Объявляет — uint32 NumMasksInElement = FMath::Min(MasksPerElement, MaxIndex - FirstElementIndex * MasksPerElement);
208   Вызывает CountMaskChanges(CurrentElement, ElementSubIndex + 1, NumMasksInElement)
209   Объявляет — ElementType CurrentElementResult = (CurrentElement >> uint32(EFlag::Num)) | IndexChangedElementMask;
210   Если (ElementSubIndex != 0u)
212     Объявляет — uint32 ElementSubShift = ElementSubIndex * uint32(EFlag::Num);
213     Объявляет — ElementType Mask = ~ElementType(0) << ElementSubShift;
215     Записывает в CurrentElementResult значение (CurrentElementResult & Mask) | (CurrentElement & (~Mask))
218   Обновляет CurrentElementResult операцией |= с NextElement << (MasksPerElement - 1u) * uint32(EFlag::Num)
219   Записывает в Data[FirstElementIndex] значение CurrentElementResult
222   Цикл — for (int32 ElementIndex = FirstElementIndex + 1; ElementIndex < LastElementIndex; ++ElementIndex)
224     Записывает в CurrentElement значение NextElement >> uint32(EFlag::Num)
225     Записывает в NextElement значение LoadCountAndMask(ElementIndex + 1, true)
226     Объявляет — ElementType CurrentElementResult = CurrentElement | NextElement << (MasksPerElement - 1u) * uint32(EFlag::Num);
227     Записывает в Data[ElementIndex] значение CurrentElementResult
230   Если (LastElementIndex != FirstElementIndex)
232     Записывает в Data[LastElementIndex] значение NextElement >> uint32(EFlag::Num)
235   Записывает в FirstChangedIndex значение FMath::Min(FirstChangedIndex, Index)
236   Записывает в LastChangedIndex значение FMath::Max(LastChangedIndex, LastIndex)
238 Вызывает ClearLastElement()
239 Обновляет MaxIndex операцией -= с 1
241 Вызывает Validate()
```

<a id="sym-1371349"></a>

## FInstanceAttributeTracker::MarkIndex

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 247 · function

```
void FInstanceAttributeTracker::MarkIndex(int32 Index,int32 MaxInstanceIndex)
```

AST · строки 247–276

```
249 Вызывает Validate()
252 Вызывает SetNum(FMath::Max(Index, MaxInstanceIndex))
254 Вызывает check(Index < MaxIndex)
256 Записывает в FirstChangedIndex значение FMath::Min(FirstChangedIndex, Index)
257 Записывает в LastChangedIndex значение FMath::Max(LastChangedIndex, Index)
259 Объявляет — uint32 ElementSubShift = (Index % MasksPerElement) * uint32(EFlag::Num);
261 Объявляет — ElementType SetMask = FToBit<Flag>::Bit << ElementSubShift;
263 Объявляет — int32 ElementIndex = Index / MasksPerElement;
265 Объявляет — ElementType PrevElement = Data[ElementIndex];
267 Если ((((FToBit<Flag>::Bit | FToBit<EFlag::Added>::Bit) << ElementSubShift) & PrevElement) == 0u)
269   Вызывает check(NumChanged[uint32(Flag)] >= 0)
270   Обновляет NumChanged[uint32(Flag)] операцией += с 1
273 Записывает в Data[ElementIndex] значение PrevElement | SetMask
275 Вызывает Validate()
```

<a id="sym-1371350"></a>

## FInstanceAttributeTracker::GetFlags

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 281 · function

```
ElementType FInstanceAttributeTracker::GetFlags(int32 Index) const
```

AST · строки 281–287

```
283 Вызывает check(Index < MaxIndex)
284 Объявляет — ElementType Element = Data[Index / MasksPerElement];
285 Объявляет — uint32 ElementSubShift = (Index % MasksPerElement) * uint32(EFlag::Num);
286 Возвращает (Element >> ElementSubShift) & AnyFlagMask
```

<a id="sym-1371351"></a>

## FInstanceAttributeTracker::TestFlag

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 293 · function

```
bool FInstanceAttributeTracker::TestFlag(int32 Index) const
```

AST · строки 293–296

```
295 Возвращает (GetFlags(Index) & FToBit<Flag>::Bit) != 0u
```

<a id="sym-1371352"></a>

## FInstanceAttributeTracker::SetNum

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 300 · function

```
void FInstanceAttributeTracker::SetNum(int32 InstanceIndexMax)
```

AST · строки 300–312

```
302 Вызывает Validate()
304 Объявляет — int32 ElementIndex = FMath::DivideAndRoundUp(InstanceIndexMax, int32(MasksPerElement));
306 Если (ElementIndex > Data.Num())
308   Вызывает Data.SetNumZeroed(ElementIndex)
310 Записывает в MaxIndex значение InstanceIndexMax
311 Вызывает Validate()
```

<a id="sym-1371353"></a>

## FInstanceAttributeTracker::FAnyValidIterator::FAnyValidIterator

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 321 · prototype

```
FInstanceAttributeTracker::FAnyValidIterator::FAnyValidIterator()
```

Явное объявление · строки 321–321

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1371354"></a>

## FInstanceAttributeTracker::FAnyValidIterator::FAnyValidIterator

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 322 · function

```
FInstanceAttributeTracker::FAnyValidIterator::FAnyValidIterator(const FInstanceAttributeTracker * InTracker,int32 StartIndex)
```

AST · строки 322–329

```
322 Инициализирует — : Tracker(InTracker)
324 Записывает в ElementIndex значение StartIndex / MasksPerElement
325 Записывает в ElementOffset значение StartIndex % MasksPerElement
326 Записывает в CurrentElement значение Tracker->Data.IsValidIndex(ElementIndex) ? (Tracker->Data[ElementIndex] & ElementMask) : 0
327 Обновляет CurrentElement операцией >>= с uint32(EFlag::Num) * ElementOffset
328 Вызывает AdvanceUntilAny()
```

<a id="sym-1371355"></a>

## FInstanceAttributeTracker::FAnyValidIterator::AdvanceUntilAny

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 331 · function

```
void FInstanceAttributeTracker::FAnyValidIterator::AdvanceUntilAny()
```

AST · строки 331–353

```
333 Цикл с условием — while(ElementIndex < Tracker->Data.Num())
336   Если (CurrentElement)
338     Объявляет — uint32 ZeroCount = FBitManip::CountTrailingZeros(CurrentElement);
339     Объявляет — uint32 Steps = ZeroCount / uint32(EFlag::Num);
340     Обновляет CurrentElement операцией >>= с uint32(EFlag::Num) * Steps
341     Обновляет ElementOffset операцией += с Steps
342     Завершает вызов без значения
344   Операция — ++ElementIndex
345   Записывает в ElementOffset значение 0
346   Если (ElementIndex >= Tracker->Data.Num())
348     Записывает в CurrentElement значение 0u
349     Завершает вызов без значения
351   Записывает в CurrentElement значение Tracker->Data[ElementIndex] & ElementMask
```

<a id="sym-1371356"></a>

## FInstanceAttributeTracker::FAnyValidIterator::AdvanceToNext

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 355 · function

```
void FInstanceAttributeTracker::FAnyValidIterator::AdvanceToNext()
```

AST · строки 355–360

```
358 Обновляет CurrentElement операцией &= с ~ElementType(Mask)
359 Вызывает AdvanceUntilAny()
```

<a id="sym-1371357"></a>

## FInstanceAttributeTracker::FAnyValidIterator::operator ++

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 362 · function

```
FAnyValidIterator & FInstanceAttributeTracker::FAnyValidIterator::operator ++()
```

Границы Ctags · строки 362–366

```
364 Вызывает AdvanceToNext()
365 Возвращает *this
```

<a id="sym-1371358"></a>

## FInstanceAttributeTracker::FAnyValidIterator::operator bool

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 368 · function

```
FInstanceAttributeTracker::FAnyValidIterator::operator bool() const
```

Границы Ctags · строки 368–371

```
370 Возвращает GetIndex() < FMath::Min(Tracker->MaxIndex, Tracker->LastChangedIndex + 1)
```

<a id="sym-1371359"></a>

## FInstanceAttributeTracker::FAnyValidIterator::GetIndex

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 373 · function

```
int32 FInstanceAttributeTracker::FAnyValidIterator::GetIndex() const
```

AST · строки 373–376

```
375 Возвращает ElementIndex * MasksPerElement + ElementOffset
```

<a id="sym-1371360"></a>

## FInstanceAttributeTracker::FAnyValidIterator::GetMask

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 382 · function

```
uint32 FInstanceAttributeTracker::FAnyValidIterator::GetMask() const
```

AST · строки 382–385

```
384 Возвращает CurrentElement
```

<a id="sym-1371361"></a>

## FInstanceAttributeTracker::FAnyValidIterator::TestFlag

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 388 · function

```
bool FInstanceAttributeTracker::FAnyValidIterator::TestFlag() const
```

AST · строки 388–391

```
390 Возвращает (CurrentElement & FToBit<Flag>::Bit) != 0u
```

<a id="sym-1371362"></a>

## FInstanceAttributeTracker::GetChangedIterator

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 401 · function

```
FAnyValidIterator<Mask> FInstanceAttributeTracker::GetChangedIterator() const
```

AST · строки 401–404

```
403 Возвращает FAnyValidIterator<Mask>(this, FMath::Min(MaxIndex, FirstChangedIndex))
```

<a id="sym-1371363"></a>

## FInstanceAttributeTracker::Validate

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 407 · prototype

```
void FInstanceAttributeTracker::Validate() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329894)

<a id="sym-1371364"></a>

## FInstanceAttributeTracker::Validate

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 409 · function

```
void FInstanceAttributeTracker::Validate() const
```

AST · строки 409–409

```
409 Пустое тело функции.
```

<a id="sym-1371365"></a>

## FInstanceAttributeTracker::FDeltaRange::FDeltaRange

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 422 · prototype

```
FInstanceAttributeTracker::FDeltaRange::FDeltaRange()
```

Явное объявление · строки 422–422

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1371366"></a>

## FInstanceAttributeTracker::FDeltaRange::FDeltaRange

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 424 · function

```
FInstanceAttributeTracker::FDeltaRange::FDeltaRange(bool bInFullUpdate,int32 InNumItems,const FInstanceAttributeTracker * InInstanceUpdateTracker)
```

AST · строки 424–435

```
425 Инициализирует — : bFullUpdate(bInFullUpdate) , NumItems(InNumItems) , Tracker(InInstanceUpdateTracker)
429 Объявляет — int32 NumAdded = Tracker->NumChanged[uint32(EFlag::Added)];
430 Записывает в bFullUpdate значение bFullUpdate || (NumAdded + Tracker->NumChanged[uint32(Flag)] == NumItems)
431 Если (!bFullUpdate)
433   Записывает в NumItems значение NumAdded + Tracker->NumChanged[uint32(Flag)]
```

<a id="sym-1371367"></a>

## FInstanceAttributeTracker::FDeltaRange::IsEmpty

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 439 · function

```
bool FInstanceAttributeTracker::FDeltaRange::IsEmpty() const
```

Результат определяет оператор == для левого операнда NumItems и правого операнда 0.

AST · строки 439–439

```
439 Возвращает NumItems == 0
```

<a id="sym-1371368"></a>

## FInstanceAttributeTracker::FDeltaRange::IsDelta

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 443 · function

```
bool FInstanceAttributeTracker::FDeltaRange::IsDelta() const
```

Возвращает результат применения оператора ! к bFullUpdate.

AST · строки 443–443

```
443 Возвращает !bFullUpdate
```

<a id="sym-1371369"></a>

## FInstanceAttributeTracker::FDeltaRange::GetNumItems

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 448 · function

```
int32 FInstanceAttributeTracker::FDeltaRange::GetNumItems() const
```

AST · строки 448–448

```
448 Возвращает NumItems
```

<a id="sym-1371370"></a>

## FInstanceAttributeTracker::FDeltaRange::FConstIterator::FConstIterator

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 462 · function

```
FInstanceAttributeTracker::FDeltaRange::FConstIterator::FConstIterator(int32 InIndex,int32 InMaxNum)
```

AST · строки 462–467

```
463 Инициализирует — : bUseIterator(false), ItemIndex(InIndex), MaxNum(InMaxNum)
466 Пустое тело функции.
```

<a id="sym-1371371"></a>

## FInstanceAttributeTracker::FDeltaRange::FConstIterator::FConstIterator

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 469 · function

```
FInstanceAttributeTracker::FDeltaRange::FConstIterator::FConstIterator(FAnyValidIterator<IteratorMask> && InIt)
```

AST · строки 469–475

```
470 Инициализирует — : bUseIterator(true), ItemIndex(0), MaxNum(), It(MoveTemp(InIt))
474 Пустое тело функции.
```

<a id="sym-1371372"></a>

## FInstanceAttributeTracker::FDeltaRange::FConstIterator::operator ++

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 477 · function

```
void FInstanceAttributeTracker::FDeltaRange::FConstIterator::operator ++()
```

AST · строки 477–484

```
479 Операция — ++ItemIndex
480 Если (bUseIterator)
482   Операция — ++It
```

<a id="sym-1371373"></a>

## FInstanceAttributeTracker::FDeltaRange::FConstIterator::GetIndex

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 489 · function

```
int32 FInstanceAttributeTracker::FDeltaRange::FConstIterator::GetIndex() const
```

AST · строки 489–496

```
491 Если (bUseIterator)
493   Возвращает It.GetIndex()
495 Возвращает ItemIndex
```

<a id="sym-1371374"></a>

## FInstanceAttributeTracker::FDeltaRange::FConstIterator::GetItemIndex

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 501 · function

```
int32 FInstanceAttributeTracker::FDeltaRange::FConstIterator::GetItemIndex() const
```

AST · строки 501–504

```
503 Возвращает ItemIndex
```

<a id="sym-1371375"></a>

## FInstanceAttributeTracker::FDeltaRange::FConstIterator::operator bool

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 506 · function

```
FInstanceAttributeTracker::FDeltaRange::FConstIterator::operator bool() const
```

Границы Ctags · строки 506–513

```
508 Если (bUseIterator)
510   Возвращает bool(It)
512 Возвращает ItemIndex < MaxNum
```

<a id="sym-1371376"></a>

## FInstanceAttributeTracker::FDeltaRange::GetIterator

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 516 · function

```
FConstIterator FInstanceAttributeTracker::FDeltaRange::GetIterator() const
```

AST · строки 516–523

```
518 Если (bFullUpdate)
520   Возвращает FConstIterator(0, NumItems)
522 Возвращает FConstIterator(Tracker->GetChangedIterator<IteratorMask>())
```

<a id="sym-1371377"></a>

## FInstanceAttributeTracker::GetDeltaRange

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 532 · function

```
FDeltaRange<Flag> FInstanceAttributeTracker::GetDeltaRange(bool bForceFullUpdate,int32 InNumItems) const
```

AST · строки 532–536

```
534 Возвращает FDeltaRange<Flag>(bForceFullUpdate, InNumItems, this)
```

<a id="sym-1371378"></a>

## FInstanceAttributeTracker::HasAnyChanges

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 538 · function

```
bool FInstanceAttributeTracker::HasAnyChanges() const
```

AST · строки 538–541

```
540 Возвращает MaxIndex > 0 || !Removed.IsEmpty()
```

<a id="sym-1371379"></a>

## FInstanceAttributeTracker::GetAllocatedSize

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 543 · function

```
SIZE_T FInstanceAttributeTracker::GetAllocatedSize() const
```

AST · строки 543–546

```
545 Возвращает Data.GetAllocatedSize() + Removed.GetAllocatedSize()
```

<a id="sym-1371380"></a>

## FInstanceAttributeTracker::SetMaskTo

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 552 · function

```
void FInstanceAttributeTracker::SetMaskTo(int32 Index,ElementType Mask)
```

AST · строки 552–563

```
554 Вызывает check(Index < MaxIndex)
555 Вызывает check(Mask <= AnyFlagMask)
557 Объявляет — const int32 ElementIndex = Index / MasksPerElement;
558 Объявляет — const uint32 ElementSubShift = (Index % MasksPerElement) * uint32(EFlag::Num);
560 Объявляет — ElementType CurrentElement = Data[ElementIndex] & ~(AnyFlagMask << ElementSubShift);
562 Записывает в Data[ElementIndex] значение CurrentElement | (Mask << ElementSubShift)
```

<a id="sym-1371381"></a>

## FInstanceAttributeTracker::ClearLastElement

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 568 · function

```
void FInstanceAttributeTracker::ClearLastElement()
```

AST · строки 568–584

```
570 Объявляет — int32 LastIndex = MaxIndex - 1;
571 Объявляет — const int32 ElementIndex = LastIndex / MasksPerElement;
572 Объявляет — const int32 SubIndex = LastIndex % MasksPerElement;
573 Если (SubIndex > 0)
575   Объявляет — const uint32 ElementSubShift = (MasksPerElement - (LastIndex % MasksPerElement)) * uint32(EFlag::Num) + PaddingBits;
577   Объявляет — ElementType CurrentElement = Data[ElementIndex] & ((~ElementType(0)) >> ElementSubShift);
578   Записывает в Data[ElementIndex] значение CurrentElement
580 Иначе
582   Записывает в Data[ElementIndex] значение ElementType(0)
```

<a id="sym-1371382"></a>

## FInstanceAttributeTracker::DecChangedCount

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 589 · function

```
void FInstanceAttributeTracker::DecChangedCount(uint32 Flags)
```

AST · строки 589–596

```
591 Если (Flags & FToBit<Flag>::Bit)
593   Обновляет NumChanged[uint32(Flag)] операцией -= с 1
594   Вызывает check(NumChanged[uint32(Flag)] >= 0)
```

<a id="sym-1371383"></a>

## FInstanceAttributeTracker::DecChangedCounts

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 600 · function

```
void FInstanceAttributeTracker::DecChangedCounts(int32 Index)
```

AST · строки 600–615

```
602 Объявляет — const uint32 PrevFlags = GetFlags(Index);
603 Если ((PrevFlags & FToBit<EFlag::Added>::Bit) == 0)
605   Вызывает DecChangedCount<EFlag::SkinningDataChanged>(PrevFlags)
606   Вызывает DecChangedCount<EFlag::CustomDataChanged>(PrevFlags)
607   Вызывает DecChangedCount<EFlag::TransformChanged>(PrevFlags)
608   Вызывает DecChangedCount<EFlag::IndexChanged>(PrevFlags)
610 Иначе
612   Обновляет NumChanged[uint32(EFlag::Added)] операцией -= с 1
613   Вызывает check(NumChanged[uint32(EFlag::Added)] >= 0)
```

<a id="sym-1371384"></a>

## FInstanceAttributeTracker::CountMaskChanges

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 619 · function

```
void FInstanceAttributeTracker::CountMaskChanges(ElementType Element,uint32 Offset,uint32 NumMasksInElement)
```

AST · строки 619–634

```
622 Если (Offset < MasksPerElement)
625   Объявляет — ElementType HasIndexChanged = (Element & IndexChangedElementMask);
627   Объявляет — ElementType HasAdded = (Element & AddedElementMask) << (uint32(EFlag::IndexChanged) - uint32(EFlag::Added));
628   Объявляет — ElementType CombinedMask = HasIndexChanged | HasAdded;
630   Объявляет — int32 Delta = NumMasksInElement - Offset - FMath::CountBits(CombinedMask >> (Offset * uint32(EFlag::Num)));
631   Вызывает check(Delta >= 0)
632   Обновляет NumChanged[uint32(EFlag::IndexChanged)] операцией += с Delta
```

<a id="sym-1371385"></a>

## FInstanceAttributeTracker::LoadCountAndMask

Source/Runtime/Engine/Public/InstancedStaticMesh/InstanceAttributeTracker.h, строка 638 · function

```
ElementType FInstanceAttributeTracker::LoadCountAndMask(int32 ElementIndex,bool bHasNextElement)
```

AST · строки 638–648

```
640 Если (bHasNextElement)
642   Объявляет — uint32 NumMasksInElement = FMath::Min(MasksPerElement, MaxIndex - ElementIndex * MasksPerElement);
643   Объявляет — ElementType Element = Data[ElementIndex];
644   Вызывает CountMaskChanges(Element, 0, NumMasksInElement)
645   Возвращает Element | IndexChangedElementMask
647 Возвращает ElementType(0)
```

<a id="sym-1371386"></a>

## FInstancedStaticMeshComponentHelper::CollectPSOPrecacheData

Source/Runtime/Engine/Public/InstancedStaticMeshComponentHelper.h, строка 21 · prototype

```
void FInstancedStaticMeshComponentHelper::CollectPSOPrecacheData(const T & Component,const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

[Разбор связанной реализации](symbols-1372.md#sym-1371392)

<a id="sym-1371387"></a>

## FInstancedStaticMeshComponentHelper::GetNavigationData

Source/Runtime/Engine/Public/InstancedStaticMeshComponentHelper.h, строка 24 · prototype

```
void FInstancedStaticMeshComponentHelper::GetNavigationData(const T & Component,FNavigationRelevantData & Data,const FNavDataPerInstanceTransformDelegate & Delegate)
```

[Разбор связанной реализации](symbols-1372.md#sym-1371394)

<a id="sym-1371388"></a>

## FInstancedStaticMeshComponentHelper::DoCustomNavigableGeometryExport

Source/Runtime/Engine/Public/InstancedStaticMeshComponentHelper.h, строка 27 · prototype

```
bool FInstancedStaticMeshComponentHelper::DoCustomNavigableGeometryExport(const T & Component,FNavigableGeometryExport & GeomExport,const FNavDataPerInstanceTransformDelegate & Delegate)
```

[Разбор связанной реализации](symbols-1372.md#sym-1371395)

<a id="sym-1371389"></a>

## FInstancedStaticMeshComponentHelper::GetNavigationPerInstanceTransforms

Source/Runtime/Engine/Public/InstancedStaticMeshComponentHelper.h, строка 30 · prototype

```
void FInstancedStaticMeshComponentHelper::GetNavigationPerInstanceTransforms(const T & Component,const FBox & AreaBox,TArray<FTransform> & InstanceData)
```

[Разбор связанной реализации](symbols-1372.md#sym-1371396)

<a id="sym-1371390"></a>

## FInstancedStaticMeshComponentHelper::GetInstanceNavigationBounds

Source/Runtime/Engine/Public/InstancedStaticMeshComponentHelper.h, строка 33 · prototype

```
FBox FInstancedStaticMeshComponentHelper::GetInstanceNavigationBounds(const T & Component)
```

[Разбор связанной реализации](symbols-1372.md#sym-1371398)

<a id="sym-1371391"></a>

## FInstancedStaticMeshComponentHelper::FDummyStaticMeshInstanceBuffer::FDummyStaticMeshInstanceBuffer

Source/Runtime/Engine/Public/InstancedStaticMeshComponentHelper.h, строка 40 · function

```
FInstancedStaticMeshComponentHelper::FDummyStaticMeshInstanceBuffer::FDummyStaticMeshInstanceBuffer()
```

AST · строки 40–44

```
41 Инициализирует — : FStaticMeshInstanceBuffer(GMaxRHIFeatureLevel, false /*InRequireCPUAccess*/)
43 Записывает в InstanceData значение MakeShared<FStaticMeshInstanceData, ESPMode::ThreadSafe>(GVertexElementTypeSupport.IsSupported(VET_Half2))
```

<a id="sym-1371392"></a>

## FInstancedStaticMeshComponentHelper::CollectPSOPrecacheData

Source/Runtime/Engine/Public/InstancedStaticMeshComponentHelper.h, строка 51 · function

```
void FInstancedStaticMeshComponentHelper::CollectPSOPrecacheData(const T & Component,const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & OutParams)
```

AST · строки 51–91

```
53 Если (DoesPlatformUseInstancedStaticMeshVertexFactory(GMaxRHIShaderPlatform))
55   Если (Component.GetStaticMesh() == nullptr || Component.GetStaticMesh()->GetRenderData() == nullptr)
57     Завершает вызов без значения
60   Объявляет — const bool bCanUseGPUScene = UseGPUScene(GMaxRHIShaderPlatform);
61   Объявляет — FStaticMeshInstanceBuffer* InstanceBuffer = bCanUseGPUScene ? nullptr : &FInstancedStaticMeshComponentHelper::DummyStaticMeshInstanceBuffer;
62   Объявляет — int32 LightMapCoordinateIndex = Component.GetStaticMesh()->GetLightMapCoordinateIndex();
64   Объявляет — auto ISMC_GetElements = [LightMapCoordinateIndex, InstanceBuffer, &Component](const FStaticMeshLODResources& LODRenderData, int32 LODIndex, bool bSupportsManualVertexFetch, FVertexDeclarationElementList& Elements) { FInstancedStaticMeshDataType InstanceData; FInstancedStaticMeshVertexFactory::FDataType Data; const FColorVertexBuffer* ColorVertexBuffer = LODRenderData.bHasColorVertexData ? &(LODRenderData.VertexBuffers.ColorVertexBuffer) : nullptr; if (Component.LODData.IsValidIndex(LODIndex) && Component.LODData[LODIndex].OverrideVertexColors) { ColorVertexBuffer = Component.LODData[LODIndex].OverrideVertexColors; } FInstancedStaticMeshVertexFactory::InitInstancedStaticMeshVertexFactoryComponents(LODRenderData.VertexBuffers, ColorVertexBuffer, InstanceBuffer, nullptr /*VertexFactory*/, LightMapCoordinateIndex, bSupportsManualVertexFetch, Data, InstanceData); FInstancedStaticMeshVertexFactory::GetVertexElements(GMaxRHIFeatureLevel, EVertexInputStreamType::Default, bSupportsManualVertexFetch, Data, InstanceData, Elements); };
77   Объявляет — Nanite::FMaterialAudit NaniteMaterials{};
78   Если (Nanite::FNaniteResourcesHelper::ShouldCreateNaniteProxy(Component, &NaniteMaterials))
80     Вызывает FStaticMeshComponentHelper::CollectPSOPrecacheDataImpl(Component, &FNaniteVertexFactory::StaticType, BasePrecachePSOParams, ISMC_GetElements, OutParams)
82   Иначе
84     Вызывает FStaticMeshComponentHelper::CollectPSOPrecacheDataImpl(Component, &FInstancedStaticMeshVertexFactory::StaticType, BasePrecachePSOParams, ISMC_GetElements, OutParams)
87 Иначе
89   Вызывает FStaticMeshComponentHelper::CollectPSOPrecacheData(Component, BasePrecachePSOParams, OutParams)
```

<a id="sym-1371393"></a>

## FInstancedStaticMeshComponentHelper::CollectPSOPrecacheData::__anonc796ddc20102

Source/Runtime/Engine/Public/InstancedStaticMeshComponentHelper.h, строка 65 · function

```
FInstancedStaticMeshComponentHelper::CollectPSOPrecacheData::__anonc796ddc20102(const FStaticMeshLODResources& LODRenderData, int32 LODIndex, bool bSupportsManualVertexFetch, FVertexDeclarationElementList& Elements)
```

Лямбда AST · строки 65–75

```
64 Захват лямбды — [LightMapCoordinateIndex, InstanceBuffer, &Component]
66 Объявляет — FInstancedStaticMeshDataType InstanceData;
67 Объявляет — FInstancedStaticMeshVertexFactory::FDataType Data;
68 Объявляет — const FColorVertexBuffer* ColorVertexBuffer = LODRenderData.bHasColorVertexData ? &(LODRenderData.VertexBuffers.ColorVertexBuffer) : nullptr;
69 Если (Component.LODData.IsValidIndex(LODIndex) && Component.LODData[LODIndex].OverrideVertexColors)
71   Записывает в ColorVertexBuffer значение Component.LODData[LODIndex].OverrideVertexColors
73 Вызывает FInstancedStaticMeshVertexFactory::InitInstancedStaticMeshVertexFactoryComponents(LODRenderData.VertexBuffers, ColorVertexBuffer, InstanceBuffer, nullptr /*VertexFactory*/, LightMapCoordinateIndex, bSupportsManualVertexFetch, Data, InstanceData)
74 Вызывает FInstancedStaticMeshVertexFactory::GetVertexElements(GMaxRHIFeatureLevel, EVertexInputStreamType::Default, bSupportsManualVertexFetch, Data, InstanceData, Elements)
```

<a id="sym-1371394"></a>

## FInstancedStaticMeshComponentHelper::GetNavigationData

Source/Runtime/Engine/Public/InstancedStaticMeshComponentHelper.h, строка 94 · function

```
void FInstancedStaticMeshComponentHelper::GetNavigationData(const T & Component,FNavigationRelevantData & Data,const FNavDataPerInstanceTransformDelegate & Delegate)
```

AST · строки 94–112

```
96 Вызывает FPrimitiveComponentHelper::AddNavigationModifier(Component, Data)
99 Объявляет — UStaticMesh* StaticMesh = Component.GetStaticMesh();
100 Если (StaticMesh && !StaticMesh->IsCompiling() && StaticMesh->GetNavCollision())
102   Объявляет — UNavCollisionBase* NavCollision = StaticMesh->GetNavCollision();
103   Если (Component.ShouldExportAsObstacle(*NavCollision))
105     Вызывает Data.Modifiers.MarkAsPerInstanceModifier()
106     Вызывает NavCollision->GetNavigationModifier(Data.Modifiers, FTransform::Identity)
109     Записывает в Data.NavDataPerInstanceTransformDelegate значение Delegate
```

<a id="sym-1371395"></a>

## FInstancedStaticMeshComponentHelper::DoCustomNavigableGeometryExport

Source/Runtime/Engine/Public/InstancedStaticMeshComponentHelper.h, строка 115 · function

```
bool FInstancedStaticMeshComponentHelper::DoCustomNavigableGeometryExport(const T & Component,FNavigableGeometryExport & GeomExport,const FNavDataPerInstanceTransformDelegate & Delegate)
```

AST · строки 115–145

```
117 Объявляет — UStaticMesh* StaticMesh = Component.GetStaticMesh();
118 Если (StaticMesh && StaticMesh->GetNavCollision())
120   Объявляет — UNavCollisionBase* NavCollision = StaticMesh->GetNavCollision();
121   Если (Component.ShouldExportAsObstacle(*NavCollision))
123     Возвращает false
126   Если (NavCollision->HasConvexGeometry())
128     Вызывает NavCollision->ExportGeometry(FTransform::Identity, GeomExport)
130   Иначе
132     Объявляет — UBodySetup* BodySetup = StaticMesh->GetBodySetup();
133     Если (BodySetup)
135       Вызывает GeomExport.ExportRigidBodySetup(*BodySetup, FTransform::Identity)
140   Вызывает GeomExport.SetNavDataPerInstanceTransformDelegate(Delegate)
144 Возвращает false
```

<a id="sym-1371396"></a>

## FInstancedStaticMeshComponentHelper::GetNavigationPerInstanceTransforms

Source/Runtime/Engine/Public/InstancedStaticMeshComponentHelper.h, строка 148 · function

```
void FInstancedStaticMeshComponentHelper::GetNavigationPerInstanceTransforms(const T & Component,const FBox & AreaBox,TArray<FTransform> & InstanceData)
```

AST · строки 148–167

```
150 Объявляет — const FBox InstanceBounds = FInstancedStaticMeshComponentHelper::GetInstanceNavigationBounds(Component);
151 Если (InstanceBounds.IsValid)
153   Объявляет — const FBox LocalAreaBox = AreaBox.InverseTransformBy(Component.GetComponentTransform());
154   Вызывает Component.ForEachInstanceMatrix([&Component, &InstanceBounds, &LocalAreaBox, &InstanceData](const FMatrix& InstanceTransform) { const FTransform InstanceToComponent(InstanceTransform); if (!InstanceToComponent.GetScale3D().IsZero()) { const FBoxSphereBounds TransformedInstanceBounds = InstanceBounds.TransformBy(InstanceTransform); if (LocalAreaBox.Intersect(TransformedInstanceBounds.GetBox())) { InstanceData.Add(InstanceToComponent * Component.GetComponentTransform()); } } })
```

<a id="sym-1371397"></a>

## FInstancedStaticMeshComponentHelper::GetNavigationPerInstanceTransforms::__anonc796ddc20202

Source/Runtime/Engine/Public/InstancedStaticMeshComponentHelper.h, строка 155 · function

```
FInstancedStaticMeshComponentHelper::GetNavigationPerInstanceTransforms::__anonc796ddc20202(const FMatrix& InstanceTransform)
```

Лямбда AST · строки 155–165

```
154 Захват лямбды — [&Component, &InstanceBounds, &LocalAreaBox, &InstanceData]
156 Объявляет — const FTransform InstanceToComponent(InstanceTransform);
157 Если (!InstanceToComponent.GetScale3D().IsZero())
159   Объявляет — const FBoxSphereBounds TransformedInstanceBounds = InstanceBounds.TransformBy(InstanceTransform);
160   Если (LocalAreaBox.Intersect(TransformedInstanceBounds.GetBox()))
162     Вызывает InstanceData.Add(InstanceToComponent * Component.GetComponentTransform())
```

<a id="sym-1371398"></a>

## FInstancedStaticMeshComponentHelper::GetInstanceNavigationBounds

Source/Runtime/Engine/Public/InstancedStaticMeshComponentHelper.h, строка 170 · function

```
FBox FInstancedStaticMeshComponentHelper::GetInstanceNavigationBounds(const T & Component)
```

AST · строки 170–180

```
172 Если (const UStaticMesh* Mesh = Component.GetStaticMesh())
174   Объявляет — const UNavCollisionBase* NavCollision = Mesh->GetNavCollision();
175   Объявляет — const FBox NavBounds = NavCollision ? NavCollision->GetBounds() : FBox();
176   Возвращает NavBounds.IsValid ? NavBounds : Mesh->GetBounds().GetBox()
179 Возвращает FBox()
```

<a id="sym-1371399"></a>

## FInstancedStaticMeshDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/InstancedStaticMeshDelegates.h, строка 50 · prototype

```
FInstancedStaticMeshDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnInstanceIndexUpdated,UInstancedStaticMeshComponent *,TArrayView<const FInstanceIndexUpdateData>)
```

Явное объявление · строки 50–50

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInstanceIndexUpdated,UInstancedStaticMeshComponent *,TArrayView<const FInstanceIndexUpdateData>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1371400"></a>

## FHierarchicalInstancedStaticMeshDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/InstancedStaticMeshDelegates.h, строка 59 · prototype

```
FHierarchicalInstancedStaticMeshDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnTreeBuilt,UHierarchicalInstancedStaticMeshComponent *,bool)
```

Явное объявление · строки 59–59

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTreeBuilt,UHierarchicalInstancedStaticMeshComponent *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1371401"></a>

## FInstancedStaticMeshSceneProxyDesc::FInstancedStaticMeshSceneProxyDesc

Source/Runtime/Engine/Public/InstancedStaticMeshSceneProxyDesc.h, строка 12 · prototype

```
FInstancedStaticMeshSceneProxyDesc::FInstancedStaticMeshSceneProxyDesc()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1371402"></a>

## FInstancedStaticMeshSceneProxyDesc::FInstancedStaticMeshSceneProxyDesc

Source/Runtime/Engine/Public/InstancedStaticMeshSceneProxyDesc.h, строка 13 · prototype

```
FInstancedStaticMeshSceneProxyDesc::FInstancedStaticMeshSceneProxyDesc(const UInstancedStaticMeshComponent *)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329592)

<a id="sym-1371403"></a>

## FInstancedStaticMeshSceneProxyDesc::InitializeFromInstancedStaticMeshComponent

Source/Runtime/Engine/Public/InstancedStaticMeshSceneProxyDesc.h, строка 15 · prototype

```
void FInstancedStaticMeshSceneProxyDesc::InitializeFromInstancedStaticMeshComponent(const UInstancedStaticMeshComponent *)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329593)

<a id="sym-1371404"></a>

## FInstancedStaticMeshSceneProxyDesc::InitializeFrom

Source/Runtime/Engine/Public/InstancedStaticMeshSceneProxyDesc.h, строка 18 · function

```
void FInstancedStaticMeshSceneProxyDesc::InitializeFrom(const UInstancedStaticMeshComponent * InComponent)
```

Передаёт управление InitializeFromInstancedStaticMeshComponent с аргументами InComponent. Сам вызов записан как отдельная инструкция.

AST · строки 18–18

```
18 Вызывает InitializeFromInstancedStaticMeshComponent(InComponent)
```

<a id="sym-1371405"></a>

## FPlacementInstance::GetInstanceWorldTransform

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 37 · prototype

```
FTransform FPlacementInstance::GetInstanceWorldTransform() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329896)

<a id="sym-1371406"></a>

## FPlacementInstance::SetInstanceWorldTransform

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 38 · prototype

```
void FPlacementInstance::SetInstanceWorldTransform(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329897)

<a id="sym-1371407"></a>

## FPlacementInstance::AlignToNormal

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 39 · prototype

```
void FPlacementInstance::AlignToNormal(const FVector & InNormal,int32 AlignMaxAngle=0)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329898)

<a id="sym-1371408"></a>

## UInstancedPlacemenClientSettings::PostEditChangeProperty

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 69 · prototype

```
void UInstancedPlacemenClientSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329899)

<a id="sym-1371409"></a>

## UInstancedPlacemenClientSettings::RegisterISMDescriptors

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 70 · prototype

```
void UInstancedPlacemenClientSettings::RegisterISMDescriptors(AInstancedPlacementPartitionActor * ParentPartitionActor,TSortedMap<int32,TArray<FTransform>> & ISMDefinition) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329900)

<a id="sym-1371410"></a>

## FClientPlacementInfo::FClientPlacementInfo

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 78 · prototype

```
FClientPlacementInfo::FClientPlacementInfo()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329901)

<a id="sym-1371411"></a>

## FClientPlacementInfo::Initialize

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 108 · prototype

```
bool FClientPlacementInfo::Initialize(const FGuid & InClientGuid,const FString & InClientDisplayName,AInstancedPlacementPartitionActor * InParentPartitionActor,FClientDescriptorFunc RegisterDescriptorFunc)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329903)

<a id="sym-1371412"></a>

## FClientPlacementInfo::Uninitialize

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 109 · prototype

```
void FClientPlacementInfo::Uninitialize()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329904)

<a id="sym-1371413"></a>

## FClientPlacementInfo::PostLoad

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 110 · prototype

```
void FClientPlacementInfo::PostLoad(AInstancedPlacementPartitionActor * InParentPartitionActor)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329905)

<a id="sym-1371414"></a>

## FClientPlacementInfo::PostSerialize

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 111 · prototype

```
void FClientPlacementInfo::PostSerialize(FArchive & Ar,AInstancedPlacementPartitionActor * InParentPartitionActor)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329906)

<a id="sym-1371415"></a>

## FClientPlacementInfo::IsInitialized

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 112 · prototype

```
bool FClientPlacementInfo::IsInitialized() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329907)

<a id="sym-1371416"></a>

## FClientPlacementInfo::PreEditUndo

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 113 · prototype

```
void FClientPlacementInfo::PreEditUndo()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329908)

<a id="sym-1371417"></a>

## FClientPlacementInfo::PostEditUndo

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 114 · prototype

```
void FClientPlacementInfo::PostEditUndo()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329909)

<a id="sym-1371418"></a>

## FClientPlacementInfo::AddInstances

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 115 · prototype

```
TArray<FSMInstanceId> FClientPlacementInfo::AddInstances(TArrayView<const FPlacementInstance> InWorldTransforms)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329910)

<a id="sym-1371419"></a>

## FClientPlacementInfo::RemoveInstancesFromPartitionActor

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 118 · prototype

```
void FClientPlacementInfo::RemoveInstancesFromPartitionActor(TArrayView<const FISMClientInstanceId> InstanceIds,bool bUpdateHISMTrees,TFunctionRef<void (int32)> RemoveFn)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329911)

<a id="sym-1371420"></a>

## FClientPlacementInfo::GetISMPartitionInstanceDisplayName

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 121 · prototype

```
FText FClientPlacementInfo::GetISMPartitionInstanceDisplayName(const FISMClientInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329912)

Комментарий исходника

```
~ IISMPartitionInstanceManager interface
```

<a id="sym-1371421"></a>

## FClientPlacementInfo::GetISMPartitionInstanceTooltip

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 122 · prototype

```
FText FClientPlacementInfo::GetISMPartitionInstanceTooltip(const FISMClientInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329913)

<a id="sym-1371422"></a>

## FClientPlacementInfo::CanEditISMPartitionInstance

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 123 · prototype

```
bool FClientPlacementInfo::CanEditISMPartitionInstance(const FISMClientInstanceId & InstanceId) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329914)

<a id="sym-1371423"></a>

## FClientPlacementInfo::CanMoveISMPartitionInstance

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 124 · prototype

```
bool FClientPlacementInfo::CanMoveISMPartitionInstance(const FISMClientInstanceId & InstanceId,const ETypedElementWorldType InWorldType) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329915)

<a id="sym-1371424"></a>

## FClientPlacementInfo::GetISMPartitionInstanceTransform

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 125 · prototype

```
bool FClientPlacementInfo::GetISMPartitionInstanceTransform(const FISMClientInstanceId & InstanceId,FTransform & OutInstanceTransform,bool bWorldSpace=false) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329916)

<a id="sym-1371425"></a>

## FClientPlacementInfo::SetISMPartitionInstanceTransform

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 126 · prototype

```
bool FClientPlacementInfo::SetISMPartitionInstanceTransform(const FISMClientInstanceId & InstanceId,const FTransform & InstanceTransform,bool bWorldSpace=false,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329917)

<a id="sym-1371426"></a>

## FClientPlacementInfo::NotifyISMPartitionInstanceMovementStarted

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 127 · prototype

```
void FClientPlacementInfo::NotifyISMPartitionInstanceMovementStarted(const FISMClientInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329918)

<a id="sym-1371427"></a>

## FClientPlacementInfo::NotifyISMPartitionInstanceMovementOngoing

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 128 · prototype

```
void FClientPlacementInfo::NotifyISMPartitionInstanceMovementOngoing(const FISMClientInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329919)

<a id="sym-1371428"></a>

## FClientPlacementInfo::NotifyISMPartitionInstanceMovementEnded

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 129 · prototype

```
void FClientPlacementInfo::NotifyISMPartitionInstanceMovementEnded(const FISMClientInstanceId & InstanceId)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329920)

<a id="sym-1371429"></a>

## FClientPlacementInfo::NotifyISMPartitionInstanceSelectionChanged

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 130 · prototype

```
void FClientPlacementInfo::NotifyISMPartitionInstanceSelectionChanged(const FISMClientInstanceId & InstanceId,const bool bIsSelected)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329921)

<a id="sym-1371430"></a>

## FClientPlacementInfo::DeleteISMPartitionInstances

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 131 · prototype

```
bool FClientPlacementInfo::DeleteISMPartitionInstances(TArrayView<const FISMClientInstanceId> InstanceIds)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329922)

<a id="sym-1371431"></a>

## FClientPlacementInfo::DuplicateISMPartitionInstances

Source/Runtime/Engine/Public/Instances/InstancedPlacementClientInfo.h, строка 132 · prototype

```
bool FClientPlacementInfo::DuplicateISMPartitionInstances(TArrayView<const FISMClientInstanceId> InstanceIds,TArray<FISMClientInstanceId> & OutNewInstanceIds)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329924)

<a id="sym-1371432"></a>

## FInstancedPlacementHash::FKey::FKey

Source/Runtime/Engine/Public/Instances/InstancedPlacementHash.h, строка 24 · prototype

```
FInstancedPlacementHash::FKey::FKey()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1371433"></a>

## FInstancedPlacementHash::FKey::FKey

Source/Runtime/Engine/Public/Instances/InstancedPlacementHash.h, строка 26 · function

```
FInstancedPlacementHash::FKey::FKey(int64 InX,int64 InY,int64 InZ)
```

AST · строки 26–27

```
27 Инициализирует — : X(InX), Y(InY), Z(InZ)
27 Пустое тело функции.
```

<a id="sym-1371434"></a>

## FInstancedPlacementHash::FKey::GetMinDistSquared

Source/Runtime/Engine/Public/Instances/InstancedPlacementHash.h, строка 30 · function

```
double FInstancedPlacementHash::FKey::GetMinDistSquared(const FVector & Position,const int32 LocalHashCellBits)
```

AST · строки 30–39

```
33 Объявляет — int32 CellSize = (1 << LocalHashCellBits);
34 Объявляет — int32 HalfCellSize = CellSize >> 1;
35 Объявляет — FVector CellCenter(static_cast<FVector::FReal>(X * CellSize + HalfCellSize), static_cast<FVector::FReal>(Y * CellSize + HalfCellSize), static_cast<FVector::FReal>(Z * CellSize + HalfCellSize));
36 Объявляет — FVector AbsRelativePosition = (Position - CellCenter).GetAbs();
37 Объявляет — FVector CubeDeltaVector = (AbsRelativePosition - HalfCellSize).ComponentMax(FVector::ZeroVector);
38 Возвращает CubeDeltaVector.SizeSquared()
```

<a id="sym-1371435"></a>

## FInstancedPlacementHash::FKey::operator ==

Source/Runtime/Engine/Public/Instances/InstancedPlacementHash.h, строка 41 · function

```
bool FInstancedPlacementHash::FKey::operator ==(const FKey & Other) const
```

AST · строки 41–44

```
43 Возвращает (X == Other.X) && (Y == Other.Y) && (Z == Other.Z)
```

<a id="sym-1371436"></a>

## FInstancedPlacementHash::GetTypeHash

Source/Runtime/Engine/Public/Instances/InstancedPlacementHash.h, строка 46 · function

```
uint32 FInstancedPlacementHash::GetTypeHash(const FKey & Key)
```

AST · строки 46–51

```
48 Объявляет — FHashBuilder HashBuilder;
49 Операция — HashBuilder << Key.X << Key.Y << Key.Z
50 Возвращает HashBuilder.GetHash()
```

<a id="sym-1371437"></a>

## FInstancedPlacementHash::operator <<

Source/Runtime/Engine/Public/Instances/InstancedPlacementHash.h, строка 53 · function

```
FArchive & FInstancedPlacementHash::operator <<(FArchive & Ar,FKey & Key)
```

Границы Ctags · строки 53–59

```
55 Операция — Ar << Key.X
56 Операция — Ar << Key.Y
57 Операция — Ar << Key.Z
58 Возвращает Ar
```

<a id="sym-1371438"></a>

## FInstancedPlacementHash::MakeKey

Source/Runtime/Engine/Public/Instances/InstancedPlacementHash.h, строка 65 · function

```
FKey FInstancedPlacementHash::MakeKey(const FVector & Location) const
```

AST · строки 65–68

```
67 Возвращает FKey(FMath::FloorToInt64(Location.X) >> HashCellBits, FMath::FloorToInt64(Location.Y) >> HashCellBits, FMath::FloorToInt64(Location.Z) >> HashCellBits)
```

<a id="sym-1371439"></a>

## FInstancedPlacementHash::MakeLocation

Source/Runtime/Engine/Public/Instances/InstancedPlacementHash.h, строка 70 · function

```
FVector FInstancedPlacementHash::MakeLocation(FKey CellKey) const
```

AST · строки 70–75

```
72 Возвращает FVector(static_cast<FVector::FReal>(CellKey.X << HashCellBits), static_cast<FVector::FReal>(CellKey.Y << HashCellBits), static_cast<FVector::FReal>(CellKey.Z << HashCellBits))
```

<a id="sym-1371440"></a>

## FInstancedPlacementHash::FInstancedPlacementHash

Source/Runtime/Engine/Public/Instances/InstancedPlacementHash.h, строка 78 · function

```
FInstancedPlacementHash::FInstancedPlacementHash(int32 InHashCellBits=MaxHashCellBits)
```

AST · строки 78–80

```
79 Инициализирует — : HashCellBits(InHashCellBits)
80 Пустое тело функции.
```

<a id="sym-1371441"></a>

## FInstancedPlacementHash::~FInstancedPlacementHash

Source/Runtime/Engine/Public/Instances/InstancedPlacementHash.h, строка 82 · prototype

```
FInstancedPlacementHash::~FInstancedPlacementHash()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1371442"></a>

## FInstancedPlacementHash::InsertInstance

Source/Runtime/Engine/Public/Instances/InstancedPlacementHash.h, строка 84 · function

```
void FInstancedPlacementHash::InsertInstance(const FVector & InstanceLocation,int32 InstanceIndex)
```

AST · строки 84–89

```
86 Объявляет — FKey Key = MakeKey(InstanceLocation);
88 Вызывает CellMap.FindOrAdd(Key).Add(InstanceIndex)
```

<a id="sym-1371443"></a>

## FInstancedPlacementHash::RemoveInstance

Source/Runtime/Engine/Public/Instances/InstancedPlacementHash.h, строка 91 · function

```
void FInstancedPlacementHash::RemoveInstance(const FVector & InstanceLocation,int32 InstanceIndex,bool bChecked=true)
```

AST · строки 91–104

```
93 Объявляет — FKey Key = MakeKey(InstanceLocation);
95 Если (bChecked)
97   Объявляет — int32 RemoveCount = CellMap.FindChecked(Key).Remove(InstanceIndex);
98   Вызывает check(RemoveCount == 1)
100 Иначе
100   Если (TSet<int32>* Value = CellMap.Find(Key))
102     Вызывает Value->Remove(InstanceIndex)
```

<a id="sym-1371444"></a>

## FInstancedPlacementHash::SwapInstance

Source/Runtime/Engine/Public/Instances/InstancedPlacementHash.h, строка 106 · function

```
void FInstancedPlacementHash::SwapInstance(const FVector & InstanceLocation,int32 OldIndex,int32 NewIndex,bool bCheckedRemoval=true)
```

AST · строки 106–110

```
108 Вызывает RemoveInstance(InstanceLocation, OldIndex, bCheckedRemoval)
109 Вызывает InsertInstance(InstanceLocation, NewIndex)
```

<a id="sym-1371445"></a>

## FInstancedPlacementHash::IsAnyInstanceInSphere

Source/Runtime/Engine/Public/Instances/InstancedPlacementHash.h, строка 113 · function

```
bool FInstancedPlacementHash::IsAnyInstanceInSphere(FunctionType InstanceLocationGetter,const FVector & SphereCenter,double SphereRadius)
```

AST · строки 113–172

```
115 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IsAnyInstanceInSphere)
117 Объявляет — double SphereRadiusSquared = SphereRadius * SphereRadius;
120 Объявляет — int32 CellSize = (1 << HashCellBits);
121 Объявляет — double SphereRadiusCells = SphereRadius / CellSize;
122 Объявляет — constexpr double SphereVolumeConstant = 4.0 / 3.0 * UE_PI;
123 Объявляет — double ApproxCellsToCheck = SphereVolumeConstant * (SphereRadiusCells * SphereRadiusCells * SphereRadiusCells);
124 Если (ApproxCellsToCheck > CellMap.Num())
127   Перебор — for (auto& Pair : CellMap)
129     Если (Pair.Key.GetMinDistSquared(SphereCenter, HashCellBits) <= SphereRadiusSquared)
131       Перебор — for (int32 InstanceIndex : Pair.Value)
133         Объявляет — double DistSquared = (InstanceLocationGetter(InstanceIndex) - SphereCenter).SizeSquared();
134         Если (DistSquared < SphereRadiusSquared)
136           Возвращает true
141   Возвращает false
145 Объявляет — FBox SphereBox = FBox::BuildAABB(SphereCenter, FVector(SphereRadius));
146 Объявляет — FKey MinKey = MakeKey(SphereBox.Min);
147 Объявляет — FKey MaxKey = MakeKey(SphereBox.Max);
148 Цикл — for (int64 z = MinKey.Z; z <= MaxKey.Z; ++z)
150   Цикл — for (int64 y = MinKey.Y; y <= MaxKey.Y; y++)
152     Цикл — for (int64 x = MinKey.X; x <= MaxKey.X; x++)
154       Объявляет — FKey Key(x, y, z);
155       Объявляет — auto* SetPtr = CellMap.Find(Key);
156       Если (SetPtr)
158         Перебор — for (int32 InstanceIndex : *SetPtr)
160           Объявляет — float DistSquared = (InstanceLocationGetter(InstanceIndex) - SphereCenter).SizeSquared();
161           Если (DistSquared < SphereRadiusSquared)
163             Возвращает true
171 Возвращает false
```

<a id="sym-1371446"></a>

## FInstancedPlacementHash::GetInstancesOverlappingBox

Source/Runtime/Engine/Public/Instances/InstancedPlacementHash.h, строка 174 · function

```
void FInstancedPlacementHash::GetInstancesOverlappingBox(const FBox & InBox,TArray<int32> & OutInstanceIndices) const
```

AST · строки 174–234

```
176 Объявляет — FKey MinKey = MakeKey(InBox.Min);
177 Объявляет — FKey MaxKey = MakeKey(InBox.Max);
180 Объявляет — double CellsX = static_cast<double>((MaxKey.X - MinKey.X + 1));
181 Объявляет — double CellsY = static_cast<double>((MaxKey.Y - MinKey.Y + 1));
182 Объявляет — double CellsZ = static_cast<double>((MaxKey.Z - MinKey.Z + 1));
183 Объявляет — double CellCount = CellsX * CellsY * CellsZ;
190 Объявляет — constexpr double RelativeCostOfCheckingPopulatedCells = 2.0;
191 Объявляет — double Threshold = RelativeCostOfCheckingPopulatedCells * CellMap.Num();
192 Если (CellCount > Threshold)
195   Перебор — for (auto& Pair : CellMap)
197     Если ((Pair.Key.X >= MinKey.X) && (Pair.Key.X <= MaxKey.X) && (Pair.Key.Y >= MinKey.Y) && (Pair.Key.Y <= MaxKey.Y) && (Pair.Key.Z >= MinKey.Z) && (Pair.Key.Z <= MaxKey.Z))
204       Вызывает OutInstanceIndices.Reserve(OutInstanceIndices.Num() + Pair.Value.Num())
205       Перебор — for (int32 InstanceIndex : Pair.Value)
207         Вызывает OutInstanceIndices.Add(InstanceIndex)
212 Иначе
215   Цикл — for (int64 z = MinKey.Z; z <= MaxKey.Z; ++z)
217     Цикл — for (int64 y = MinKey.Y; y <= MaxKey.Y; y++)
219       Цикл — for (int64 x = MinKey.X; x <= MaxKey.X; x++)
221         Объявляет — auto* SetPtr = CellMap.Find(FKey(x, y, z));
222         Если (SetPtr)
224           Вызывает OutInstanceIndices.Reserve(OutInstanceIndices.Num() + SetPtr->Num())
225           Перебор — for (int32 InstanceIndex : *SetPtr)
227             Вызывает OutInstanceIndices.Add(InstanceIndex)
```

<a id="sym-1371447"></a>

## FInstancedPlacementHash::GetInstancesOverlappingBox

Source/Runtime/Engine/Public/Instances/InstancedPlacementHash.h, строка 236 · function

```
TArray<int32> FInstancedPlacementHash::GetInstancesOverlappingBox(const FBox & InBox) const
```

AST · строки 236–241

```
238 Объявляет — TArray<int32> Result;
239 Вызывает GetInstancesOverlappingBox(InBox, Result)
240 Возвращает Result
```

<a id="sym-1371448"></a>

## FInstancedPlacementHash::CheckInstanceCount

Source/Runtime/Engine/Public/Instances/InstancedPlacementHash.h, строка 243 · function

```
void FInstancedPlacementHash::CheckInstanceCount(int32 InCount) const
```

AST · строки 243–252

```
245 Объявляет — int32 HashCount = 0;
246 Перебор — for (const auto& Pair : CellMap)
248   Обновляет HashCount операцией += с Pair.Value.Num()
251 Вызывает check(HashCount == InCount)
```

<a id="sym-1371449"></a>

## FInstancedPlacementHash::GetBounds

Source/Runtime/Engine/Public/Instances/InstancedPlacementHash.h, строка 254 · function

```
FBox FInstancedPlacementHash::GetBounds() const
```

AST · строки 254–263

```
256 Объявляет — FBox HashBounds(ForceInit);
257 Перебор — for (const auto& Pair : CellMap)
259   Обновляет HashBounds операцией += с MakeLocation(Pair.Key)
262 Возвращает HashBounds
```

<a id="sym-1371450"></a>

## FInstancedPlacementHash::Empty

Source/Runtime/Engine/Public/Instances/InstancedPlacementHash.h, строка 265 · function

```
void FInstancedPlacementHash::Empty()
```

Передаёт управление CellMap.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает CellMap.Empty()
```

<a id="sym-1371451"></a>

## operator <<

Source/Runtime/Engine/Public/Instances/InstancedPlacementHash.h, строка 270 · function

```
FArchive & operator <<(FArchive & Ar,FInstancedPlacementHash & Hash)
```

Границы Ctags · строки 270–274

```
272 Операция — Ar << Hash.CellMap
273 Возвращает Ar
```

<a id="sym-1371452"></a>

## AInstancedPlacementPartitionActor::Serialize

Source/Runtime/Engine/Public/Instances/InstancedPlacementPartitionActor.h, строка 22 · prototype

```
void AInstancedPlacementPartitionActor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329929)

<a id="sym-1371453"></a>

## AInstancedPlacementPartitionActor::PostLoad

Source/Runtime/Engine/Public/Instances/InstancedPlacementPartitionActor.h, строка 23 · prototype

```
void AInstancedPlacementPartitionActor::PostLoad()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329926)

<a id="sym-1371454"></a>

## AInstancedPlacementPartitionActor::PreEditUndo

Source/Runtime/Engine/Public/Instances/InstancedPlacementPartitionActor.h, строка 26 · prototype

```
void AInstancedPlacementPartitionActor::PreEditUndo()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329927)

<a id="sym-1371455"></a>

## AInstancedPlacementPartitionActor::PostEditUndo

Source/Runtime/Engine/Public/Instances/InstancedPlacementPartitionActor.h, строка 27 · prototype

```
void AInstancedPlacementPartitionActor::PostEditUndo()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329928)

<a id="sym-1371456"></a>

## AInstancedPlacementPartitionActor::GetDefaultGridSize

Source/Runtime/Engine/Public/Instances/InstancedPlacementPartitionActor.h, строка 28 · prototype

```
uint32 AInstancedPlacementPartitionActor::GetDefaultGridSize(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329930)

<a id="sym-1371457"></a>

## AInstancedPlacementPartitionActor::GetGridGuid

Source/Runtime/Engine/Public/Instances/InstancedPlacementPartitionActor.h, строка 29 · prototype

```
FGuid AInstancedPlacementPartitionActor::GetGridGuid() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329931)

<a id="sym-1371458"></a>

## AInstancedPlacementPartitionActor::SetGridGuid

Source/Runtime/Engine/Public/Instances/InstancedPlacementPartitionActor.h, строка 31 · prototype

```
void AInstancedPlacementPartitionActor::SetGridGuid(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329932)

<a id="sym-1371459"></a>

## AInstancedPlacementPartitionActor::PreAddClientInstances

Source/Runtime/Engine/Public/Instances/InstancedPlacementPartitionActor.h, строка 34 · prototype

```
FClientPlacementInfo * AInstancedPlacementPartitionActor::PreAddClientInstances(const FGuid & ClientGuid,const FString & InClientDisplayString,FClientDescriptorFunc RegisterDefinitionFunc)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329933)

<a id="sym-1371460"></a>

## AInstancedPlacementPartitionActor::PostAddClientInstances

Source/Runtime/Engine/Public/Instances/InstancedPlacementPartitionActor.h, строка 35 · prototype

```
void AInstancedPlacementPartitionActor::PostAddClientInstances()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329934)

<a id="sym-1371461"></a>

## AInstancedPlacementPartitionActor::NotifySettingsObjectChanged

Source/Runtime/Engine/Public/Instances/InstancedPlacementPartitionActor.h, строка 36 · prototype

```
void AInstancedPlacementPartitionActor::NotifySettingsObjectChanged(UInstancedPlacementClientSettings * InSettingsObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1371462"></a>

## FEnginePackageLocalizationCache::FEnginePackageLocalizationCache

Source/Runtime/Engine/Public/Internationalization/EnginePackageLocalizationCache.h, строка 14 · prototype

```
FEnginePackageLocalizationCache::FEnginePackageLocalizationCache()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329947)

<a id="sym-1371463"></a>

## FEnginePackageLocalizationCache::~FEnginePackageLocalizationCache

Source/Runtime/Engine/Public/Internationalization/EnginePackageLocalizationCache.h, строка 15 · prototype

```
FEnginePackageLocalizationCache::~FEnginePackageLocalizationCache()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329948)

<a id="sym-1371464"></a>

## FEnginePackageLocalizationCache::FindLocalizedPackages

Source/Runtime/Engine/Public/Internationalization/EnginePackageLocalizationCache.h, строка 19 · prototype

```
void FEnginePackageLocalizationCache::FindLocalizedPackages(const TMap<FString,TArray<FString>> & NewSourceToLocalizedPaths,TMap<FName,TArray<FName>> & InOutSourcePackagesToLocalizedPackages)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329949)

Комментарий исходника

```
~ FPackageLocalizationCache interface
```

<a id="sym-1371465"></a>

## FEnginePackageLocalizationCache::FindAssetGroupPackages

Source/Runtime/Engine/Public/Internationalization/EnginePackageLocalizationCache.h, строка 20 · prototype

```
void FEnginePackageLocalizationCache::FindAssetGroupPackages(const FName InAssetGroupName,const FTopLevelAssetPath & InAssetClassName)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329950)

<a id="sym-1371466"></a>

## FEnginePackageLocalizationCache::HandleAssetAdded

Source/Runtime/Engine/Public/Internationalization/EnginePackageLocalizationCache.h, строка 28 · prototype

```
void FEnginePackageLocalizationCache::HandleAssetAdded(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329951)

Комментарий исходника

```
Callback handler for when a new asset is added to the asset registry.

@param InAssetData		Data about the asset that was added.
```

<a id="sym-1371467"></a>

## FEnginePackageLocalizationCache::HandleAssetRemoved

Source/Runtime/Engine/Public/Internationalization/EnginePackageLocalizationCache.h, строка 35 · prototype

```
void FEnginePackageLocalizationCache::HandleAssetRemoved(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329952)

Комментарий исходника

```
Callback handler for when an existing asset is removed from the asset registry.

@param InAssetData		Data about the asset that was removed.
```

<a id="sym-1371468"></a>

## FEnginePackageLocalizationCache::HandleAssetRenamed

Source/Runtime/Engine/Public/Internationalization/EnginePackageLocalizationCache.h, строка 43 · prototype

```
void FEnginePackageLocalizationCache::HandleAssetRenamed(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329953)

Комментарий исходника

```
Callback handler for when an existing asset is renamed in the asset registry.

@param InAssetData		Data about the asset under its new name.
@param InOldObjectPath	The old name of the asset.
```

<a id="sym-1371469"></a>

## UE::StringTable::GatherForLocalization

Source/Runtime/Engine/Public/Internationalization/StringTable.h, строка 21 · prototype

```
void UE::StringTable::GatherForLocalization(const FString & SourceLocation,const FStringTableConstRef & StringTable,FPropertyLocalizationDataGatherer & PropertyLocalizationDataGatherer,const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329954)

Комментарий исходника

```
Utility to gather the string table data stored within an asset.
@note Primarily used internally by UStringTable, but may be used by any other assets that host a FStringTable and need to handle gathering it for localization via a FPropertyLocalizationDataGatherer.
```

<a id="sym-1371470"></a>

## UStringTable::UStringTable

Source/Runtime/Engine/Public/Internationalization/StringTable.h, строка 33 · prototype

```
UStringTable::UStringTable()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329980)

<a id="sym-1371471"></a>

## UStringTable::InitializeEngineBridge

Source/Runtime/Engine/Public/Internationalization/StringTable.h, строка 36 · prototype

```
void UStringTable::InitializeEngineBridge()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329981)

Комментарий исходника

```
Called during Engine init to initialize the engine bridge instance
```

<a id="sym-1371472"></a>

## UStringTable::FinishDestroy

Source/Runtime/Engine/Public/Internationalization/StringTable.h, строка 39 · prototype

```
void UStringTable::FinishDestroy()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329982)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1371473"></a>

## UStringTable::Serialize

Source/Runtime/Engine/Public/Internationalization/StringTable.h, строка 40 · prototype

```
void UStringTable::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329983)

<a id="sym-1371474"></a>

## UStringTable::PostLoad

Source/Runtime/Engine/Public/Internationalization/StringTable.h, строка 41 · prototype

```
void UStringTable::PostLoad()
```

[Разбор связанной реализации](symbols-1330.md#sym-1329984)

<a id="sym-1371475"></a>

## UStringTable::Rename

Source/Runtime/Engine/Public/Internationalization/StringTable.h, строка 42 · prototype

```
bool UStringTable::Rename(const TCHAR * NewName=nullptr,UObject * NewOuter=nullptr,ERenameFlags Flags=REN_None)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329985)

<a id="sym-1371476"></a>

## UStringTable::OnPluginUnloaded

Source/Runtime/Engine/Public/Internationalization/StringTable.h, строка 45 · prototype

```
void UStringTable::OnPluginUnloaded(FStringView PluginName)
```

[Разбор связанной реализации](symbols-1330.md#sym-1329986)

Комментарий исходника

```
Notifies that a plugin unmounted
```

<a id="sym-1371477"></a>

## UStringTable::GetStringTableId

Source/Runtime/Engine/Public/Internationalization/StringTable.h, строка 48 · prototype

```
FName UStringTable::GetStringTableId() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329987)

Комментарий исходника

```
Get the string table ID that should be used by this asset
```

<a id="sym-1371478"></a>

## UStringTable::GetStringTable

Source/Runtime/Engine/Public/Internationalization/StringTable.h, строка 51 · prototype

```
FStringTableConstRef UStringTable::GetStringTable() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329988)

Комментарий исходника

```
Get the underlying string table owned by this asset
```

<a id="sym-1371479"></a>

## UStringTable::GetMutableStringTable

Source/Runtime/Engine/Public/Internationalization/StringTable.h, строка 54 · prototype

```
FStringTableRef UStringTable::GetMutableStringTable() const
```

[Разбор связанной реализации](symbols-1330.md#sym-1329989)

Комментарий исходника

```
Get the underlying string table owned by this asset
```

<a id="sym-1371480"></a>

## FKeyState::FKeyState

Source/Runtime/Engine/Public/KeyState.h, строка 53 · function

```
FKeyState::FKeyState()
```

AST · строки 53–65

```
54 Инициализирует — : RawValue(0.f, 0.f, 0.f) , Value(0.f, 0.f, 0.f) , LastUpDownTransitionTime(0.f) , bDown(false) , bDownPrevious(false) , bConsumed(false) , bWasJustFlushed(false) , PairSampledAxes(0) , SampleCountAccumulator(0) , RawValueAccumulator(0.f, 0.f, 0.f)
64 Пустое тело функции.
```

<a id="sym-1371481"></a>

## ConfigureCollisionParams

Source/Runtime/Engine/Public/KismetTraceUtils.h, строка 12 · prototype

```
FCollisionQueryParams ConfigureCollisionParams(FName TraceTag,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,bool bIgnoreSelf,const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330992)

<a id="sym-1371482"></a>

## ConfigureCollisionObjectParams

Source/Runtime/Engine/Public/KismetTraceUtils.h, строка 14 · prototype

```
FCollisionObjectQueryParams ConfigureCollisionObjectParams(const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330993)

<a id="sym-1371483"></a>

## DrawDebugSweptSphere

Source/Runtime/Engine/Public/KismetTraceUtils.h, строка 18 · prototype

```
void DrawDebugSweptSphere(const UWorld * InWorld,FVector const & Start,FVector const & End,float Radius,FColor const & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330994)

<a id="sym-1371484"></a>

## DrawDebugSweptBox

Source/Runtime/Engine/Public/KismetTraceUtils.h, строка 19 · prototype

```
void DrawDebugSweptBox(const UWorld * InWorld,FVector const & Start,FVector const & End,FRotator const & Orientation,FVector const & HalfSize,FColor const & Color,bool bPersistentLines=false,float LifeTime=-1.f,uint8 DepthPriority=0)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330995)

<a id="sym-1371485"></a>

## DrawDebugLineTraceSingle

Source/Runtime/Engine/Public/KismetTraceUtils.h, строка 21 · prototype

```
void DrawDebugLineTraceSingle(const UWorld * World,const FVector & Start,const FVector & End,EDrawDebugTrace::Type DrawDebugType,bool bHit,const FHitResult & OutHit,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330996)

<a id="sym-1371486"></a>

## DrawDebugLineTraceMulti

Source/Runtime/Engine/Public/KismetTraceUtils.h, строка 22 · prototype

```
void DrawDebugLineTraceMulti(const UWorld * World,const FVector & Start,const FVector & End,EDrawDebugTrace::Type DrawDebugType,bool bHit,const TArray<FHitResult> & OutHits,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330997)

<a id="sym-1371487"></a>

## DrawDebugBoxTraceSingle

Source/Runtime/Engine/Public/KismetTraceUtils.h, строка 24 · prototype

```
void DrawDebugBoxTraceSingle(const UWorld * World,const FVector & Start,const FVector & End,const FVector HalfSize,const FRotator Orientation,EDrawDebugTrace::Type DrawDebugType,bool bHit,const FHitResult & OutHit,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330998)

<a id="sym-1371488"></a>

## DrawDebugBoxTraceMulti

Source/Runtime/Engine/Public/KismetTraceUtils.h, строка 25 · prototype

```
void DrawDebugBoxTraceMulti(const UWorld * World,const FVector & Start,const FVector & End,const FVector HalfSize,const FRotator Orientation,EDrawDebugTrace::Type DrawDebugType,bool bHit,const TArray<FHitResult> & OutHits,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330999)

<a id="sym-1371489"></a>

## DrawDebugSphereTraceSingle

Source/Runtime/Engine/Public/KismetTraceUtils.h, строка 27 · prototype

```
void DrawDebugSphereTraceSingle(const UWorld * World,const FVector & Start,const FVector & End,float Radius,EDrawDebugTrace::Type DrawDebugType,bool bHit,const FHitResult & OutHit,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

[Разбор связанной реализации](symbols-1331.md#sym-1331000)

<a id="sym-1371490"></a>

## DrawDebugSphereTraceMulti

Source/Runtime/Engine/Public/KismetTraceUtils.h, строка 28 · prototype

```
void DrawDebugSphereTraceMulti(const UWorld * World,const FVector & Start,const FVector & End,float Radius,EDrawDebugTrace::Type DrawDebugType,bool bHit,const TArray<FHitResult> & OutHits,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331001)

<a id="sym-1371491"></a>

## DrawDebugCapsuleTraceSingle

Source/Runtime/Engine/Public/KismetTraceUtils.h, строка 31 · prototype

```
void DrawDebugCapsuleTraceSingle(const UWorld * World,const FVector & Start,const FVector & End,float Radius,float HalfHeight,EDrawDebugTrace::Type DrawDebugType,bool bHit,const FHitResult & OutHit,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331002)

Комментарий исходника

```
Debug Drawing for single trace capsules using rotation FRotator::ZeroRotator.
```

<a id="sym-1371492"></a>

## DrawDebugCapsuleTraceMulti

Source/Runtime/Engine/Public/KismetTraceUtils.h, строка 33 · prototype

```
void DrawDebugCapsuleTraceMulti(const UWorld * World,const FVector & Start,const FVector & End,float Radius,float HalfHeight,EDrawDebugTrace::Type DrawDebugType,bool bHit,const TArray<FHitResult> & OutHits,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331004)

Комментарий исходника

```
Debug Drawing for multi trace capsules using rotation FRotator::ZeroRotator.
```

<a id="sym-1371493"></a>

## DrawDebugCapsuleTraceSingle

Source/Runtime/Engine/Public/KismetTraceUtils.h, строка 36 · prototype

```
void DrawDebugCapsuleTraceSingle(const UWorld * World,const FVector & Start,const FVector & End,float Radius,float HalfHeight,const FRotator & Orientation,EDrawDebugTrace::Type DrawDebugType,bool bHit,const FHitResult & OutHit,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331003)

Комментарий исходника

```
Debug Drawing for single trace capsules with orientation.
```

<a id="sym-1371494"></a>

## DrawDebugCapsuleTraceMulti

Source/Runtime/Engine/Public/KismetTraceUtils.h, строка 38 · prototype

```
void DrawDebugCapsuleTraceMulti(const UWorld * World,const FVector & Start,const FVector & End,float Radius,float HalfHeight,const FRotator & Orientation,EDrawDebugTrace::Type DrawDebugType,bool bHit,const TArray<FHitResult> & OutHits,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331005)

Комментарий исходника

```
Debug Drawing for multi trace capsules with orientation.
```

<a id="sym-1371495"></a>

## ILODSyncInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/Engine/Public/LODSyncInterface.h, строка 25 · prototype

```
ILODSyncInterface::GENERATED_IINTERFACE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-575)

<a id="sym-1371496"></a>

## ILODSyncInterface::GetBestAvailableLOD

Source/Runtime/Engine/Public/LODSyncInterface.h, строка 49 · prototype

```
int32 ILODSyncInterface::GetBestAvailableLOD() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371497"></a>

## ILODSyncInterface::GetNumSyncLODs

Source/Runtime/Engine/Public/LODSyncInterface.h, строка 56 · prototype

```
int32 ILODSyncInterface::GetNumSyncLODs() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371498"></a>

## ILODSyncInterface::SetForceStreamedLOD

Source/Runtime/Engine/Public/LODSyncInterface.h, строка 72 · prototype

```
void ILODSyncInterface::SetForceStreamedLOD(int32 LODIndex)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371499"></a>

## ILODSyncInterface::SetForceRenderedLOD

Source/Runtime/Engine/Public/LODSyncInterface.h, строка 83 · prototype

```
void ILODSyncInterface::SetForceRenderedLOD(int32 LODIndex)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371500"></a>

## ILODSyncInterface::SetSyncLOD

Source/Runtime/Engine/Public/LODSyncInterface.h, строка 86 · function

```
void ILODSyncInterface::SetSyncLOD(int32 LODIndex)
```

AST · строки 86–90

```
88 Вызывает SetForceStreamedLOD(LODIndex)
89 Вызывает SetForceRenderedLOD(LODIndex)
```

<a id="sym-1371501"></a>

## ILODSyncInterface::GetForceStreamedLOD

Source/Runtime/Engine/Public/LODSyncInterface.h, строка 100 · prototype

```
int32 ILODSyncInterface::GetForceStreamedLOD() const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371502"></a>

## ILODSyncInterface::GetForceRenderedLOD

Source/Runtime/Engine/Public/LODSyncInterface.h, строка 110 · prototype

```
int32 ILODSyncInterface::GetForceRenderedLOD() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371503"></a>

## ILODSyncInterface::GetCurrentSyncLOD

Source/Runtime/Engine/Public/LODSyncInterface.h, строка 113 · function

```
int32 ILODSyncInterface::GetCurrentSyncLOD() const
```

Возвращает результат GetForceRenderedLOD без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает GetForceRenderedLOD()
```

<a id="sym-1371504"></a>

## FLatentResponse::FExecutionInfo::FExecutionInfo

Source/Runtime/Engine/Public/LatentActions.h, строка 19 · function

```
FLatentResponse::FExecutionInfo::FExecutionInfo(FName InExecutionFunction,int32 InLinkID,FWeakObjectPtr InCallbackTarget)
```

AST · строки 19–24

```
20 Инициализирует — : ExecutionFunction(InExecutionFunction) , LinkID(InLinkID) , CallbackTarget(InCallbackTarget)
23 Пустое тело функции.
```

<a id="sym-1371505"></a>

## FLatentResponse::FExecutionInfo::FExecutionInfo

Source/Runtime/Engine/Public/LatentActions.h, строка 27 · function

```
FLatentResponse::FExecutionInfo::FExecutionInfo()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1371506"></a>

## FLatentResponse::FLatentResponse

Source/Runtime/Engine/Public/LatentActions.h, строка 40 · function

```
FLatentResponse::FLatentResponse(float InDeltaTime)
```

AST · строки 40–44

```
41 Инициализирует — : bRemoveAction(false) , DeltaTime(InDeltaTime)
43 Пустое тело функции.
```

<a id="sym-1371507"></a>

## FLatentResponse::DoneIf

Source/Runtime/Engine/Public/LatentActions.h, строка 46 · function

```
FLatentResponse & FLatentResponse::DoneIf(bool Condition)
```

Границы Ctags · строки 46–50

```
48 Записывает в bRemoveAction значение Condition
49 Возвращает *this
```

<a id="sym-1371508"></a>

## FLatentResponse::TriggerLink

Source/Runtime/Engine/Public/LatentActions.h, строка 52 · function

```
FLatentResponse & FLatentResponse::TriggerLink(FName ExecutionFunction,int32 LinkID,FWeakObjectPtr InCallbackTarget)
```

Границы Ctags · строки 52–56

```
54 Вызывает LinksToExecute.Add(FExecutionInfo(ExecutionFunction, LinkID, InCallbackTarget))
55 Возвращает *this
```

<a id="sym-1371509"></a>

## FLatentResponse::FinishAndTriggerIf

Source/Runtime/Engine/Public/LatentActions.h, строка 58 · function

```
FLatentResponse & FLatentResponse::FinishAndTriggerIf(bool Condition,FName ExecutionFunction,int32 LinkID,FWeakObjectPtr InCallbackTarget)
```

Границы Ctags · строки 58–66

```
60 Записывает в bRemoveAction значение Condition
61 Если (bRemoveAction)
63   Вызывает LinksToExecute.Add(FExecutionInfo(ExecutionFunction, LinkID, InCallbackTarget))
65 Возвращает *this
```

<a id="sym-1371510"></a>

## FLatentResponse::ElapsedTime

Source/Runtime/Engine/Public/LatentActions.h, строка 68 · function

```
float FLatentResponse::ElapsedTime() const
```

AST · строки 68–68

```
68 Возвращает DeltaTime
```

<a id="sym-1371511"></a>

## FPendingLatentAction::FPendingLatentAction

Source/Runtime/Engine/Public/LatentActions.h, строка 75 · function

```
FPendingLatentAction::FPendingLatentAction()
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-1371512"></a>

## FPendingLatentAction::~FPendingLatentAction

Source/Runtime/Engine/Public/LatentActions.h, строка 79 · prototype

```
FPendingLatentAction::~FPendingLatentAction()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1371513"></a>

## FPendingLatentAction::UpdateOperation

Source/Runtime/Engine/Public/LatentActions.h, строка 82 · function

```
void FPendingLatentAction::UpdateOperation(FLatentResponse & Response)
```

Передаёт управление Response.DoneIf с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает Response.DoneIf(true)
```

<a id="sym-1371514"></a>

## FPendingLatentAction::NotifyObjectDestroyed

Source/Runtime/Engine/Public/LatentActions.h, строка 92 · function

```
void FPendingLatentAction::NotifyObjectDestroyed()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1371515"></a>

## FPendingLatentAction::NotifyActionAborted

Source/Runtime/Engine/Public/LatentActions.h, строка 94 · function

```
void FPendingLatentAction::NotifyActionAborted()
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1371516"></a>

## FPendingLatentAction::GetDescription

Source/Runtime/Engine/Public/LatentActions.h, строка 97 · prototype

```
FString FPendingLatentAction::GetDescription() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331087)

Комментарий исходника

```
Returns a human readable description of the latent operation's current state
```

<a id="sym-1371517"></a>

## FLegacyScreenPercentageDriver::FLegacyScreenPercentageDriver

Source/Runtime/Engine/Public/LegacyScreenPercentageDriver.h, строка 15 · prototype

```
FLegacyScreenPercentageDriver::FLegacyScreenPercentageDriver(const FSceneViewFamily & InViewFamily,float InGlobalResolutionFraction)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331119)

<a id="sym-1371518"></a>

## FLegacyScreenPercentageDriver::FLegacyScreenPercentageDriver

Source/Runtime/Engine/Public/LegacyScreenPercentageDriver.h, строка 19 · prototype

```
FLegacyScreenPercentageDriver::FLegacyScreenPercentageDriver(const FSceneViewFamily & InViewFamily,float InGlobalResolutionFraction,float InGlobalResolutionFractionUpperBound)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331120)

<a id="sym-1371519"></a>

## FLegacyScreenPercentageDriver::GetCVarResolutionFraction

Source/Runtime/Engine/Public/LegacyScreenPercentageDriver.h, строка 25 · prototype

```
float FLegacyScreenPercentageDriver::GetCVarResolutionFraction()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331124)

Комментарий исходника

```
Gets the view rect fraction from the r.ScreenPercentage cvar.
```

<a id="sym-1371520"></a>

## FLegacyScreenPercentageDriver::GetResolutionFractionsUpperBound

Source/Runtime/Engine/Public/LegacyScreenPercentageDriver.h, строка 39 · prototype

```
DynamicRenderScaling::TMap<float> FLegacyScreenPercentageDriver::GetResolutionFractionsUpperBound() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331121)

Комментарий исходника

```
Implements ISceneViewFamilyScreenPercentage
```

<a id="sym-1371521"></a>

## FLegacyScreenPercentageDriver::GetResolutionFractions_RenderThread

Source/Runtime/Engine/Public/LegacyScreenPercentageDriver.h, строка 40 · prototype

```
DynamicRenderScaling::TMap<float> FLegacyScreenPercentageDriver::GetResolutionFractions_RenderThread() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331122)

<a id="sym-1371522"></a>

## FLegacyScreenPercentageDriver::Fork_GameThread

Source/Runtime/Engine/Public/LegacyScreenPercentageDriver.h, строка 41 · prototype

```
ISceneViewFamilyScreenPercentage * FLegacyScreenPercentageDriver::Fork_GameThread(const class FSceneViewFamily & ForkedViewFamily) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331123)

<a id="sym-1371523"></a>

## FStaticResolutionFractionHeuristic::FStaticResolutionFractionHeuristic

Source/Runtime/Engine/Public/LegacyScreenPercentageDriver.h, строка 83 · prototype

```
FStaticResolutionFractionHeuristic::FStaticResolutionFractionHeuristic()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1371524"></a>

## FStaticResolutionFractionHeuristic::FStaticResolutionFractionHeuristic

Source/Runtime/Engine/Public/LegacyScreenPercentageDriver.h, строка 86 · prototype

```
FStaticResolutionFractionHeuristic::FStaticResolutionFractionHeuristic(const FEngineShowFlags & EngineShowFlags)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331125)

<a id="sym-1371525"></a>

## FStaticResolutionFractionHeuristic::FUserSettings::EditorOverridePIESettings

Source/Runtime/Engine/Public/LegacyScreenPercentageDriver.h, строка 108 · prototype

```
bool FStaticResolutionFractionHeuristic::FUserSettings::EditorOverridePIESettings()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331126)

<a id="sym-1371526"></a>

## FStaticResolutionFractionHeuristic::FUserSettings::EditorOverridePIESettings

Source/Runtime/Engine/Public/LegacyScreenPercentageDriver.h, строка 110 · function

```
bool FStaticResolutionFractionHeuristic::FUserSettings::EditorOverridePIESettings()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–113

```
112 Возвращает false
```

<a id="sym-1371527"></a>

## FStaticResolutionFractionHeuristic::FUserSettings::PullRunTimeRenderingSettings

Source/Runtime/Engine/Public/LegacyScreenPercentageDriver.h, строка 117 · prototype

```
void FStaticResolutionFractionHeuristic::FUserSettings::PullRunTimeRenderingSettings(EViewStatusForScreenPercentage ViewStatus)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331127)

Комментарий исходника

```
Pulls the user settings from the gameplay runtime cvars.
```

<a id="sym-1371528"></a>

## FStaticResolutionFractionHeuristic::FUserSettings::PullEditorRenderingSettings

Source/Runtime/Engine/Public/LegacyScreenPercentageDriver.h, строка 120 · prototype

```
void FStaticResolutionFractionHeuristic::FUserSettings::PullEditorRenderingSettings(EViewStatusForScreenPercentage ViewStatus)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331129)

Комментарий исходника

```
Pulls the user settings from the editor cvars.
```

<a id="sym-1371529"></a>

## FStaticResolutionFractionHeuristic::FUserSettings::PullRunTimeRenderingSettings

Source/Runtime/Engine/Public/LegacyScreenPercentageDriver.h, строка 123 · prototype

```
void FStaticResolutionFractionHeuristic::FUserSettings::PullRunTimeRenderingSettings()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331128)

<a id="sym-1371530"></a>

## FStaticResolutionFractionHeuristic::FUserSettings::PullEditorRenderingSettings

Source/Runtime/Engine/Public/LegacyScreenPercentageDriver.h, строка 126 · prototype

```
void FStaticResolutionFractionHeuristic::FUserSettings::PullEditorRenderingSettings(bool bIsRealTime,bool bIsPathTraced)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331130)

<a id="sym-1371531"></a>

## FStaticResolutionFractionHeuristic::PullViewFamilyRenderingSettings

Source/Runtime/Engine/Public/LegacyScreenPercentageDriver.h, строка 141 · prototype

```
void FStaticResolutionFractionHeuristic::PullViewFamilyRenderingSettings(const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331131)

Комментарий исходника

```
Fetches rendering information from the ViewFamily.
```

<a id="sym-1371532"></a>

## FStaticResolutionFractionHeuristic::ResolveResolutionFraction

Source/Runtime/Engine/Public/LegacyScreenPercentageDriver.h, строка 143 · prototype

```
float FStaticResolutionFractionHeuristic::ResolveResolutionFraction() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331132)

<a id="sym-1371533"></a>

## ILevelInstanceEditorModule::~ILevelInstanceEditorModule

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 16 · prototype

```
ILevelInstanceEditorModule::~ILevelInstanceEditorModule()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1371534"></a>

## ILevelInstanceEditorModule::ActivateEditorMode

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 19 · function

```
void ILevelInstanceEditorModule::ActivateEditorMode()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1371535"></a>

## ILevelInstanceEditorModule::DeactivateEditorMode

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 21 · function

```
void ILevelInstanceEditorModule::DeactivateEditorMode()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1371536"></a>

## ILevelInstanceEditorModule::BroadcastTryExitEditorMode

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 23 · prototype

```
void ILevelInstanceEditorModule::BroadcastTryExitEditorMode()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371537"></a>

## ILevelInstanceEditorModule::DECLARE_EVENT

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 26 · prototype

```
ILevelInstanceEditorModule::DECLARE_EVENT(ILevelInstanceEditorModule,FExitEditorModeEvent)
```

Явное объявление · строки 26–26

```
Объявляет событие. Аргументы объявления — (ILevelInstanceEditorModule,FExitEditorModeEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1371538"></a>

## ILevelInstanceEditorModule::OnExitEditorMode

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 27 · prototype

```
FExitEditorModeEvent & ILevelInstanceEditorModule::OnExitEditorMode()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371539"></a>

## ILevelInstanceEditorModule::DECLARE_EVENT

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 29 · prototype

```
ILevelInstanceEditorModule::DECLARE_EVENT(ILevelInstanceEditorModule,FTryExitEditorModeEvent)
```

Явное объявление · строки 29–29

```
Объявляет событие. Аргументы объявления — (ILevelInstanceEditorModule,FTryExitEditorModeEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1371540"></a>

## ILevelInstanceEditorModule::OnTryExitEditorMode

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 30 · prototype

```
FTryExitEditorModeEvent & ILevelInstanceEditorModule::OnTryExitEditorMode()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371541"></a>

## ILevelInstanceEditorModule::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 39 · prototype

```
ILevelInstanceEditorModule::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnLevelInstanceEditModeChanged,ILevelInstanceInterface *,ELevelInstanceEditMode)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLevelInstanceEditModeChanged,ILevelInstanceInterface *,ELevelInstanceEditMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1371542"></a>

## ILevelInstanceEditorModule::OnLevelInstanceEditModeChanged

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 40 · prototype

```
FOnLevelInstanceEditModeChanged & ILevelInstanceEditorModule::OnLevelInstanceEditModeChanged()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371543"></a>

## ILevelInstanceEditorModule::BroadcastOnLevelInstanceEditModeChanged

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 41 · prototype

```
void ILevelInstanceEditorModule::BroadcastOnLevelInstanceEditModeChanged(ILevelInstanceInterface * LevelInstance,ELevelInstanceEditMode NewMode)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371544"></a>

## ILevelInstanceEditorModule::IsEditInPlaceStreamingEnabled

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 43 · prototype

```
bool ILevelInstanceEditorModule::IsEditInPlaceStreamingEnabled() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371545"></a>

## ILevelInstanceEditorModule::IsSubSelectionEnabled

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 44 · prototype

```
bool ILevelInstanceEditorModule::IsSubSelectionEnabled() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371546"></a>

## ILevelInstanceEditorModule::UpdateAllPackedLevelActorsForWorldAsset

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 46 · prototype

```
void ILevelInstanceEditorModule::UpdateAllPackedLevelActorsForWorldAsset(const TSoftObjectPtr<UWorld> & InWorldAsset,bool bInLoadedOnly=false)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371547"></a>

## ILevelInstanceEditorModule::UpdateEditorMode

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 53 · prototype

```
void ILevelInstanceEditorModule::UpdateEditorMode(bool bActivated)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371548"></a>

## ILevelInstanceEditorModule::IPropertyOverridePolicy::GetArchetypeForObject

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 59 · prototype

```
UObject * ILevelInstanceEditorModule::IPropertyOverridePolicy::GetArchetypeForObject(const UObject * Object) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371549"></a>

## ILevelInstanceEditorModule::IPropertyOverridePolicy::CanEditProperty

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 61 · prototype

```
bool ILevelInstanceEditorModule::IPropertyOverridePolicy::CanEditProperty(const FEditPropertyChain & PropertyChain,const UObject * Object) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371550"></a>

## ILevelInstanceEditorModule::IPropertyOverridePolicy::CanEditProperty

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 62 · prototype

```
bool ILevelInstanceEditorModule::IPropertyOverridePolicy::CanEditProperty(const FProperty * Property,const UObject * Object) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371551"></a>

## ILevelInstanceEditorModule::GetArchetype

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 65 · prototype

```
UObject * ILevelInstanceEditorModule::GetArchetype(const UObject * Object)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371552"></a>

## ILevelInstanceEditorModule::IsPropertyEditConst

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 67 · prototype

```
bool ILevelInstanceEditorModule::IsPropertyEditConst(const FEditPropertyChain & PropertyChain,UObject * Object)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371553"></a>

## ILevelInstanceEditorModule::IsPropertyEditConst

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 68 · prototype

```
bool ILevelInstanceEditorModule::IsPropertyEditConst(const FProperty * Property,UObject * Object)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371554"></a>

## ILevelInstanceEditorModule::SetPropertyOverridePolicy

Source/Runtime/Engine/Public/LevelInstance/ILevelInstanceEditorModule.h, строка 70 · prototype

```
void ILevelInstanceEditorModule::SetPropertyOverridePolicy(IPropertyOverridePolicy * Policy)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371555"></a>

## ALevelInstance::ALevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 23 · prototype

```
ALevelInstance::ALevelInstance()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331442)

<a id="sym-1371556"></a>

## ALevelInstance::GetLevelInstanceID

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 56 · prototype

```
const FLevelInstanceID & ALevelInstance::GetLevelInstanceID() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331450)

Комментарий исходника

```
Begin ILevelInstanceInterface
```

<a id="sym-1371557"></a>

## ALevelInstance::HasValidLevelInstanceID

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 57 · prototype

```
bool ALevelInstance::HasValidLevelInstanceID() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331451)

<a id="sym-1371558"></a>

## ALevelInstance::GetLevelInstanceGuid

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 58 · prototype

```
const FGuid & ALevelInstance::GetLevelInstanceGuid() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331452)

<a id="sym-1371559"></a>

## ALevelInstance::GetWorldAsset

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 59 · prototype

```
const TSoftObjectPtr<UWorld> & ALevelInstance::GetWorldAsset() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331449)

<a id="sym-1371560"></a>

## ALevelInstance::OnLevelInstanceLoaded

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 61 · prototype

```
void ALevelInstance::OnLevelInstanceLoaded()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331453)

<a id="sym-1371561"></a>

## ALevelInstance::IsLoadingEnabled

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 62 · prototype

```
bool ALevelInstance::IsLoadingEnabled() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331448)

<a id="sym-1371562"></a>

## ALevelInstance::PostRegisterAllComponents

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 65 · prototype

```
void ALevelInstance::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331446)

<a id="sym-1371563"></a>

## ALevelInstance::PostUnregisterAllComponents

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 66 · prototype

```
void ALevelInstance::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331447)

<a id="sym-1371564"></a>

## ALevelInstance::Serialize

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 67 · prototype

```
void ALevelInstance::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331443)

<a id="sym-1371565"></a>

## ALevelInstance::GetLifetimeReplicatedProps

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 68 · prototype

```
void ALevelInstance::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331444)

<a id="sym-1371566"></a>

## ALevelInstance::PostNetInit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 69 · prototype

```
void ALevelInstance::PostNetInit()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331445)

<a id="sym-1371567"></a>

## ALevelInstance::GetLevelInstanceComponent

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 73 · prototype

```
ULevelInstanceComponent * ALevelInstance::GetLevelInstanceComponent() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331455)

Комментарий исходника

```
Begin ILevelInstanceInterface
```

<a id="sym-1371568"></a>

## ALevelInstance::SetWorldAsset

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 74 · prototype

```
bool ALevelInstance::SetWorldAsset(TSoftObjectPtr<UWorld> WorldAsset)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331473)

<a id="sym-1371569"></a>

## ALevelInstance::GetDesiredRuntimeBehavior

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 75 · function

```
ELevelInstanceRuntimeBehavior ALevelInstance::GetDesiredRuntimeBehavior() const
```

AST · строки 75–75

```
75 Возвращает DesiredRuntimeBehavior
```

<a id="sym-1371570"></a>

## ALevelInstance::SetDesiredRuntimeBehavior

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 76 · prototype

```
void ALevelInstance::SetDesiredRuntimeBehavior(ELevelInstanceRuntimeBehavior NewBehavior)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331501)

<a id="sym-1371571"></a>

## ALevelInstance::GetDefaultRuntimeBehavior

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 77 · function

```
ELevelInstanceRuntimeBehavior ALevelInstance::GetDefaultRuntimeBehavior() const
```

AST · строки 77–77

```
77 Возвращает ELevelInstanceRuntimeBehavior::Partitioned
```

<a id="sym-1371572"></a>

## ALevelInstance::GetEditorPivotClass

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 78 · prototype

```
TSubclassOf<AActor> ALevelInstance::GetEditorPivotClass() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331456)

<a id="sym-1371573"></a>

## ALevelInstance::SupportsPartialEditorLoading

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 79 · prototype

```
bool ALevelInstance::SupportsPartialEditorLoading() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331457)

<a id="sym-1371574"></a>

## ALevelInstance::SupportsPropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 81 · prototype

```
bool ALevelInstance::SupportsPropertyOverrides() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331458)

<a id="sym-1371575"></a>

## ALevelInstance::GetPropertyOverrideAsset

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 82 · prototype

```
ULevelInstancePropertyOverrideAsset * ALevelInstance::GetPropertyOverrideAsset() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331459)

<a id="sym-1371576"></a>

## ALevelInstance::PreEditUndo

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 86 · prototype

```
void ALevelInstance::PreEditUndo()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331464)

Комментарий исходника

```
UObject overrides
```

<a id="sym-1371577"></a>

## ALevelInstance::PostEditUndo

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 87 · prototype

```
void ALevelInstance::PostEditUndo()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331468)

<a id="sym-1371578"></a>

## ALevelInstance::PostEditUndo

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 88 · prototype

```
void ALevelInstance::PostEditUndo(TSharedPtr<ITransactionObjectAnnotation> TransactionAnnotation)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331466)

<a id="sym-1371579"></a>

## ALevelInstance::PostLoad

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 89 · prototype

```
void ALevelInstance::PostLoad()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331461)

<a id="sym-1371580"></a>

## ALevelInstance::OnCookEvent

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 90 · prototype

```
void ALevelInstance::OnCookEvent(UE::Cook::ECookEvent CookEvent,UE::Cook::FCookEventContext & Context)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331462)

<a id="sym-1371581"></a>

## ALevelInstance::CanEditChange

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 91 · prototype

```
bool ALevelInstance::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331476)

<a id="sym-1371582"></a>

## ALevelInstance::PreEditChange

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 92 · prototype

```
void ALevelInstance::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331470)

<a id="sym-1371583"></a>

## ALevelInstance::PostEditChangeProperty

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 93 · prototype

```
void ALevelInstance::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331474)

<a id="sym-1371584"></a>

## ALevelInstance::PostEditImport

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 94 · prototype

```
void ALevelInstance::PostEditImport()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331479)

<a id="sym-1371585"></a>

## ALevelInstance::ResolveSubobject

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 95 · prototype

```
bool ALevelInstance::ResolveSubobject(const TCHAR * SubObjectPath,UObject * & OutObject,bool bLoadIfExists)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331478)

<a id="sym-1371586"></a>

## ALevelInstance::CanEditChangeComponent

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 98 · prototype

```
bool ALevelInstance::CanEditChangeComponent(const UActorComponent * InComponent,const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331477)

Комментарий исходника

```
AActor overrides
```

<a id="sym-1371587"></a>

## ALevelInstance::CheckForErrors

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 99 · prototype

```
void ALevelInstance::CheckForErrors()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331472)

<a id="sym-1371588"></a>

## ALevelInstance::CreateClassActorDesc

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 100 · prototype

```
TUniquePtr<class FWorldPartitionActorDesc> ALevelInstance::CreateClassActorDesc() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331460)

<a id="sym-1371589"></a>

## ALevelInstance::CanDeleteSelectedActor

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 101 · prototype

```
bool ALevelInstance::CanDeleteSelectedActor(FText & OutReason) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331481)

<a id="sym-1371590"></a>

## ALevelInstance::SetIsTemporarilyHiddenInEditor

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 102 · prototype

```
void ALevelInstance::SetIsTemporarilyHiddenInEditor(bool bIsHidden)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331482)

<a id="sym-1371591"></a>

## ALevelInstance::SetIsHiddenEdLayer

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 103 · prototype

```
bool ALevelInstance::SetIsHiddenEdLayer(bool bIsHiddenEdLayer)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331484)

<a id="sym-1371592"></a>

## ALevelInstance::EditorGetUnderlyingActors

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 104 · prototype

```
void ALevelInstance::EditorGetUnderlyingActors(TSet<AActor * > & OutUnderlyingActors) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331486)

<a id="sym-1371593"></a>

## ALevelInstance::PushSelectionToProxies

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 105 · prototype

```
void ALevelInstance::PushSelectionToProxies()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331497)

<a id="sym-1371594"></a>

## ALevelInstance::PushLevelInstanceEditingStateToProxies

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 106 · prototype

```
void ALevelInstance::PushLevelInstanceEditingStateToProxies(bool bInEditingState)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331498)

<a id="sym-1371595"></a>

## ALevelInstance::GetComponentsBoundingBox

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 107 · prototype

```
FBox ALevelInstance::GetComponentsBoundingBox(bool bNonColliding=false,bool bIncludeFromChildActors=false) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331496)

<a id="sym-1371596"></a>

## ALevelInstance::GetStreamingBounds

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 108 · prototype

```
void ALevelInstance::GetStreamingBounds(FBox & OutRuntimeBounds,FBox & OutEditorBounds) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331487)

<a id="sym-1371597"></a>

## ALevelInstance::IsLockLocation

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 109 · prototype

```
bool ALevelInstance::IsLockLocation() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331490)

<a id="sym-1371598"></a>

## ALevelInstance::IsActorLabelEditable

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 110 · prototype

```
bool ALevelInstance::IsActorLabelEditable() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331491)

<a id="sym-1371599"></a>

## ALevelInstance::GetReferencedContentObjects

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 111 · prototype

```
bool ALevelInstance::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331492)

<a id="sym-1371600"></a>

## ALevelInstance::GetSoftReferencedContentObjects

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 112 · prototype

```
bool ALevelInstance::GetSoftReferencedContentObjects(TArray<FSoftObjectPath> & SoftObjects) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331493)

<a id="sym-1371601"></a>

## ALevelInstance::OpenAssetEditor

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 113 · prototype

```
bool ALevelInstance::OpenAssetEditor()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331494)

<a id="sym-1371602"></a>

## ALevelInstance::EditorCanAttachFrom

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 114 · prototype

```
bool ALevelInstance::EditorCanAttachFrom(const AActor * InChild,FText & OutReason) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331495)

<a id="sym-1371603"></a>

## ALevelInstance::IsUserManaged

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 115 · prototype

```
bool ALevelInstance::IsUserManaged() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331488)

<a id="sym-1371604"></a>

## ALevelInstance::ShouldExport

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 116 · prototype

```
bool ALevelInstance::ShouldExport()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331489)

<a id="sym-1371605"></a>

## ALevelInstance::SupportsSubRootSelection

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 117 · function

```
bool ALevelInstance::SupportsSubRootSelection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 117–117

```
117 Возвращает true
```

<a id="sym-1371606"></a>

## ALevelInstance::IsHLODRelevant

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 118 · prototype

```
bool ALevelInstance::IsHLODRelevant() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331499)

<a id="sym-1371607"></a>

## ALevelInstance::HasHLODRelevantComponents

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 119 · prototype

```
bool ALevelInstance::HasHLODRelevantComponents() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331500)

<a id="sym-1371608"></a>

## ALevelInstance::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 122 · prototype

```
ALevelInstance::DECLARE_MULTICAST_DELEGATE_OneParam(FOnLevelInstanceActorPostLoad,ALevelInstance *)
```

Явное объявление · строки 122–122

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLevelInstanceActorPostLoad,ALevelInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1371609"></a>

## ALevelInstance::SetPropertyOverrideAsset

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 126 · prototype

```
void ALevelInstance::SetPropertyOverrideAsset(ULevelInstancePropertyOverrideAsset * InPropertyOverrideAsset)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331454)

<a id="sym-1371610"></a>

## ALevelInstance::ShouldCookWorldAsset

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 127 · prototype

```
bool ALevelInstance::ShouldCookWorldAsset() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331463)

<a id="sym-1371611"></a>

## DEFINE_ACTORDESC_TYPE

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActor.h, строка 131 · prototype

```
DEFINE_ACTORDESC_TYPE(ALevelInstance,FLevelInstanceActorDesc)
```

[Одноимённые определения макроса](macros.md#macro-388)

<a id="sym-1371612"></a>

## FLevelInstanceActorGuid::FLevelInstanceActorGuid

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorGuid.h, строка 17 · function

```
FLevelInstanceActorGuid::FLevelInstanceActorGuid()
```

AST · строки 17–17

```
17 Инициализирует — : FLevelInstanceActorGuid(nullptr)
17 Пустое тело функции.
```

<a id="sym-1371613"></a>

## FLevelInstanceActorGuid::FLevelInstanceActorGuid

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorGuid.h, строка 19 · function

```
FLevelInstanceActorGuid::FLevelInstanceActorGuid(AActor * InActor)
```

AST · строки 19–19

```
19 Инициализирует — : Actor(InActor)
19 Пустое тело функции.
```

<a id="sym-1371614"></a>

## FLevelInstanceActorGuid::AssignIfInvalid

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorGuid.h, строка 22 · prototype

```
void FLevelInstanceActorGuid::AssignIfInvalid()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331502)

<a id="sym-1371615"></a>

## FLevelInstanceActorGuid::IsValid

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorGuid.h, строка 25 · prototype

```
bool FLevelInstanceActorGuid::IsValid() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331503)

<a id="sym-1371616"></a>

## FLevelInstanceActorGuid::GetGuid

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorGuid.h, строка 26 · prototype

```
const FGuid & FLevelInstanceActorGuid::GetGuid() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331504)

<a id="sym-1371617"></a>

## FLevelInstanceActorGuid::GetGuid_Internal

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorGuid.h, строка 34 · prototype

```
const FGuid & FLevelInstanceActorGuid::GetGuid_Internal() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331505)

<a id="sym-1371618"></a>

## FLevelInstanceActorImpl::FLevelInstanceActorImpl

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 35 · function

```
FLevelInstanceActorImpl::FLevelInstanceActorImpl()
```

AST · строки 35–38

```
36 Инициализирует — : FLevelInstanceActorImpl(nullptr)
37 Пустое тело функции.
```

<a id="sym-1371619"></a>

## FLevelInstanceActorImpl::FLevelInstanceActorImpl

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 40 · function

```
FLevelInstanceActorImpl::FLevelInstanceActorImpl(ILevelInstanceInterface * InLevelInstance)
```

AST · строки 40–48

```
41 Инициализирует — : LevelInstance(InLevelInstance) #if WITH_EDITOR , bCachedIsTemporarilyHiddenInEditor(false) , bGuardLoadUnload(false) , bAllowPartialLoading(true)
47 Пустое тело функции.
```

<a id="sym-1371620"></a>

## FLevelInstanceActorImpl::~FLevelInstanceActorImpl

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 50 · prototype

```
FLevelInstanceActorImpl::~FLevelInstanceActorImpl()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1371621"></a>

## FLevelInstanceActorImpl::RegisterLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 52 · prototype

```
void FLevelInstanceActorImpl::RegisterLevelInstance()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331507)

<a id="sym-1371622"></a>

## FLevelInstanceActorImpl::UnregisterLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 53 · prototype

```
void FLevelInstanceActorImpl::UnregisterLevelInstance()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331508)

<a id="sym-1371623"></a>

## FLevelInstanceActorImpl::GetLevelInstanceID

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 59 · prototype

```
const FLevelInstanceID & FLevelInstanceActorImpl::GetLevelInstanceID() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331509)

Комментарий исходника

```
Begin ILevelInstanceInterface Implementaion
```

<a id="sym-1371624"></a>

## FLevelInstanceActorImpl::HasValidLevelInstanceID

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 60 · prototype

```
bool FLevelInstanceActorImpl::HasValidLevelInstanceID() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331510)

<a id="sym-1371625"></a>

## FLevelInstanceActorImpl::IsLoadingEnabled

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 61 · prototype

```
bool FLevelInstanceActorImpl::IsLoadingEnabled() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331511)

<a id="sym-1371626"></a>

## FLevelInstanceActorImpl::OnLevelInstanceLoaded

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 62 · prototype

```
void FLevelInstanceActorImpl::OnLevelInstanceLoaded()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331512)

<a id="sym-1371627"></a>

## FLevelInstanceActorImpl::SupportsPropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 65 · prototype

```
bool FLevelInstanceActorImpl::SupportsPropertyOverrides() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331515)

<a id="sym-1371628"></a>

## FLevelInstanceActorImpl::SupportsPartialEditorLoading

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 66 · prototype

```
bool FLevelInstanceActorImpl::SupportsPartialEditorLoading() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331516)

<a id="sym-1371629"></a>

## FLevelInstanceActorImpl::ResolveSubobject

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 67 · prototype

```
bool FLevelInstanceActorImpl::ResolveSubobject(const TCHAR * SubObjectPath,UObject * & OutObject,bool bLoadIfExists)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331514)

<a id="sym-1371630"></a>

## FLevelInstanceActorImpl::PreEditUndo

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 78 · prototype

```
void FLevelInstanceActorImpl::PreEditUndo(TFunctionRef<void ()> SuperCall)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331517)

<a id="sym-1371631"></a>

## FLevelInstanceActorImpl::PostEditUndo

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 79 · prototype

```
void FLevelInstanceActorImpl::PostEditUndo(TFunctionRef<void ()> SuperCall)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331519)

<a id="sym-1371632"></a>

## FLevelInstanceActorImpl::PostEditUndo

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 80 · prototype

```
void FLevelInstanceActorImpl::PostEditUndo(TSharedPtr<ITransactionObjectAnnotation> TransactionAnnotation,TFunctionRef<void (TSharedPtr<ITransactionObjectAnnotation> TransactionAnnotation)> SuperCall)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331518)

<a id="sym-1371633"></a>

## FLevelInstanceActorImpl::PostEditImport

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 81 · prototype

```
void FLevelInstanceActorImpl::PostEditImport(TFunctionRef<void ()> SuperCall)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331521)

<a id="sym-1371634"></a>

## FLevelInstanceActorImpl::CanEditChange

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 82 · prototype

```
bool FLevelInstanceActorImpl::CanEditChange(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331534)

<a id="sym-1371635"></a>

## FLevelInstanceActorImpl::CanEditChangeComponent

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 83 · prototype

```
bool FLevelInstanceActorImpl::CanEditChangeComponent(const UActorComponent * Component,const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331535)

<a id="sym-1371636"></a>

## FLevelInstanceActorImpl::PreEditChange

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 84 · prototype

```
void FLevelInstanceActorImpl::PreEditChange(FProperty * Property,bool bWorldAssetChange,TFunctionRef<void (FProperty *)> SuperCall)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331522)

<a id="sym-1371637"></a>

## FLevelInstanceActorImpl::PostEditChangeProperty

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 85 · prototype

```
void FLevelInstanceActorImpl::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent,bool bWorldAssetChange,TFunction<void (FPropertyChangedEvent &)> SuperCall)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331523)

<a id="sym-1371638"></a>

## FLevelInstanceActorImpl::CanDeleteSelectedActor

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 86 · prototype

```
bool FLevelInstanceActorImpl::CanDeleteSelectedActor(FText & OutReason) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331524)

<a id="sym-1371639"></a>

## FLevelInstanceActorImpl::SetIsTemporarilyHiddenInEditor

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 87 · prototype

```
void FLevelInstanceActorImpl::SetIsTemporarilyHiddenInEditor(bool bIsHidden,TFunctionRef<void (bool)> SuperCall)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331525)

<a id="sym-1371640"></a>

## FLevelInstanceActorImpl::SetIsHiddenEdLayer

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 88 · prototype

```
bool FLevelInstanceActorImpl::SetIsHiddenEdLayer(bool bIsHiddenEdLayer,TFunctionRef<bool (bool)> SuperCall)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331526)

<a id="sym-1371641"></a>

## FLevelInstanceActorImpl::EditorGetUnderlyingActors

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 89 · prototype

```
void FLevelInstanceActorImpl::EditorGetUnderlyingActors(TSet<AActor * > & OutUnderlyingActors) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331527)

<a id="sym-1371642"></a>

## FLevelInstanceActorImpl::IsLockLocation

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 90 · prototype

```
bool FLevelInstanceActorImpl::IsLockLocation() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331532)

<a id="sym-1371643"></a>

## FLevelInstanceActorImpl::IsActorLabelEditable

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 91 · prototype

```
bool FLevelInstanceActorImpl::IsActorLabelEditable() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331533)

<a id="sym-1371644"></a>

## FLevelInstanceActorImpl::IsUserManaged

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 92 · prototype

```
bool FLevelInstanceActorImpl::IsUserManaged() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331531)

<a id="sym-1371645"></a>

## FLevelInstanceActorImpl::ShouldExport

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 93 · prototype

```
bool FLevelInstanceActorImpl::ShouldExport() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331530)

<a id="sym-1371646"></a>

## FLevelInstanceActorImpl::GetBounds

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 94 · prototype

```
bool FLevelInstanceActorImpl::GetBounds(FBox & OutBounds) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331536)

<a id="sym-1371647"></a>

## FLevelInstanceActorImpl::GetEditorBounds

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 95 · prototype

```
bool FLevelInstanceActorImpl::GetEditorBounds(FBox & OutBounds) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331537)

<a id="sym-1371648"></a>

## FLevelInstanceActorImpl::PushSelectionToProxies

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 96 · prototype

```
void FLevelInstanceActorImpl::PushSelectionToProxies()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331538)

<a id="sym-1371649"></a>

## FLevelInstanceActorImpl::PushLevelInstanceEditingStateToProxies

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 97 · prototype

```
void FLevelInstanceActorImpl::PushLevelInstanceEditingStateToProxies(bool bInEditingState)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331540)

<a id="sym-1371650"></a>

## FLevelInstanceActorImpl::CheckForErrors

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 98 · prototype

```
void FLevelInstanceActorImpl::CheckForErrors()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331542)

<a id="sym-1371651"></a>

## FLevelInstanceActorImpl::IsLockedActor

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 101 · prototype

```
bool FLevelInstanceActorImpl::IsLockedActor() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331529)

<a id="sym-1371652"></a>

## FLevelInstanceActorImpl::PostEditUndoInternal

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceActorImpl.h, строка 102 · prototype

```
void FLevelInstanceActorImpl::PostEditUndoInternal()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331520)

<a id="sym-1371653"></a>

## ULevelInstanceComponent::Serialize

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 30 · prototype

```
void ULevelInstanceComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331544)

<a id="sym-1371654"></a>

## ULevelInstanceComponent::OnRegister

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 34 · prototype

```
void ULevelInstanceComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331545)

Комментарий исходника

```
Those are the methods that need overriding to be able to properly update the AttachComponent
```

<a id="sym-1371655"></a>

## ULevelInstanceComponent::PreEditUndo

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 35 · prototype

```
void ULevelInstanceComponent::PreEditUndo()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331550)

<a id="sym-1371656"></a>

## ULevelInstanceComponent::PostEditUndo

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 36 · prototype

```
void ULevelInstanceComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331551)

<a id="sym-1371657"></a>

## ULevelInstanceComponent::PreEditChange

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 37 · prototype

```
void ULevelInstanceComponent::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331552)

<a id="sym-1371658"></a>

## ULevelInstanceComponent::PostEditChangeProperty

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 38 · prototype

```
void ULevelInstanceComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331553)

<a id="sym-1371659"></a>

## ULevelInstanceComponent::OnUpdateTransform

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 39 · prototype

```
void ULevelInstanceComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331554)

<a id="sym-1371660"></a>

## ULevelInstanceComponent::UpdateEditorInstanceActor

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 41 · prototype

```
void ULevelInstanceComponent::UpdateEditorInstanceActor()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331555)

<a id="sym-1371661"></a>

## ULevelInstanceComponent::OnEdit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 42 · prototype

```
void ULevelInstanceComponent::OnEdit()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331557)

<a id="sym-1371662"></a>

## ULevelInstanceComponent::OnEditOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 43 · prototype

```
void ULevelInstanceComponent::OnEditOverrides()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331558)

<a id="sym-1371663"></a>

## ULevelInstanceComponent::OnCommit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 44 · prototype

```
void ULevelInstanceComponent::OnCommit()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331559)

<a id="sym-1371664"></a>

## ULevelInstanceComponent::OnCommitOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 45 · prototype

```
void ULevelInstanceComponent::OnCommitOverrides()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331560)

<a id="sym-1371665"></a>

## ULevelInstanceComponent::GetFilter

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 47 · function

```
const FWorldPartitionActorFilter & ULevelInstanceComponent::GetFilter() const
```

Границы Ctags · строки 47–47

```
47 Возвращает IsEditFilter() ? EditFilter : Filter
```

<a id="sym-1371666"></a>

## ULevelInstanceComponent::SetFilter

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 48 · prototype

```
void ULevelInstanceComponent::SetFilter(const FWorldPartitionActorFilter & InFilter,bool bNotify=true)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331546)

<a id="sym-1371667"></a>

## ULevelInstanceComponent::GetFilteredActorsPerContainer

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 49 · prototype

```
const TMap<FActorContainerID,TSet<FGuid>> & ULevelInstanceComponent::GetFilteredActorsPerContainer() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331564)

<a id="sym-1371668"></a>

## ULevelInstanceComponent::UpdateEditFilter

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 50 · prototype

```
void ULevelInstanceComponent::UpdateEditFilter()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331561)

<a id="sym-1371669"></a>

## ULevelInstanceComponent::ClearCachedFilter

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 51 · prototype

```
void ULevelInstanceComponent::ClearCachedFilter()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331562)

<a id="sym-1371670"></a>

## ULevelInstanceComponent::ShouldShowSpriteComponent

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 53 · prototype

```
bool ULevelInstanceComponent::ShouldShowSpriteComponent() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331549)

<a id="sym-1371671"></a>

## ULevelInstanceComponent::OnFilterChanged

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 54 · prototype

```
void ULevelInstanceComponent::OnFilterChanged()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331548)

<a id="sym-1371672"></a>

## ULevelInstanceComponent::SetActiveFilter

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 55 · prototype

```
void ULevelInstanceComponent::SetActiveFilter(const FWorldPartitionActorFilter & InFilter)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331547)

<a id="sym-1371673"></a>

## ULevelInstanceComponent::IsEditFilter

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceComponent.h, строка 56 · prototype

```
bool ULevelInstanceComponent::IsEditFilter() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331563)

<a id="sym-1371674"></a>

## ALevelInstanceEditorInstanceActor::Create

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorInstanceActor.h, строка 26 · prototype

```
ALevelInstanceEditorInstanceActor * ALevelInstanceEditorInstanceActor::Create(ILevelInstanceInterface * LevelInstance,ULevel * LoadedLevel)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331567)

<a id="sym-1371675"></a>

## ALevelInstanceEditorInstanceActor::SetLevelInstanceID

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorInstanceActor.h, строка 28 · function

```
void ALevelInstanceEditorInstanceActor::SetLevelInstanceID(const FLevelInstanceID & InLevelInstanceID)
```

Выполняет присваивание LevelInstanceID из InLevelInstanceID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в LevelInstanceID значение InLevelInstanceID
```

<a id="sym-1371676"></a>

## ALevelInstanceEditorInstanceActor::GetLevelInstanceID

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorInstanceActor.h, строка 29 · function

```
const FLevelInstanceID & ALevelInstanceEditorInstanceActor::GetLevelInstanceID() const
```

Границы Ctags · строки 29–29

```
29 Возвращает LevelInstanceID
```

<a id="sym-1371677"></a>

## ALevelInstanceEditorInstanceActor::IsSelectionParentOfAttachedActors

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorInstanceActor.h, строка 31 · function

```
bool ALevelInstanceEditorInstanceActor::IsSelectionParentOfAttachedActors() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-1371678"></a>

## ALevelInstanceEditorInstanceActor::IsSelectionChild

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorInstanceActor.h, строка 32 · function

```
bool ALevelInstanceEditorInstanceActor::IsSelectionChild() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 32–32

```
32 Возвращает true
```

<a id="sym-1371679"></a>

## ALevelInstanceEditorInstanceActor::GetSelectionParent

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorInstanceActor.h, строка 33 · prototype

```
AActor * ALevelInstanceEditorInstanceActor::GetSelectionParent() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331566)

<a id="sym-1371680"></a>

## ALevelInstanceEditorInstanceActor::ActorTypeIsMainWorldOnly

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorInstanceActor.h, строка 36 · function

```
bool ALevelInstanceEditorInstanceActor::ActorTypeIsMainWorldOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-1371681"></a>

## ALevelInstanceEditorInstanceActor::UpdateWorldTransform

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorInstanceActor.h, строка 38 · prototype

```
void ALevelInstanceEditorInstanceActor::UpdateWorldTransform(const FTransform & WorldTransform)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331568)

<a id="sym-1371682"></a>

## ULevelStreamingLevelInstanceEditor::ShowInLevelCollection

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorLevelStreaming.h, строка 21 · function

```
bool ULevelStreamingLevelInstanceEditor::ShowInLevelCollection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-1371683"></a>

## ULevelStreamingLevelInstanceEditor::IsUserManaged

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorLevelStreaming.h, строка 22 · function

```
bool ULevelStreamingLevelInstanceEditor::IsUserManaged() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–22

```
22 Возвращает false
```

<a id="sym-1371684"></a>

## ULevelStreamingLevelInstanceEditor::GetLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorLevelStreaming.h, строка 23 · prototype

```
ILevelInstanceInterface * ULevelStreamingLevelInstanceEditor::GetLevelInstance() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331571)

<a id="sym-1371685"></a>

## ULevelStreamingLevelInstanceEditor::GetLevelInstanceID

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorLevelStreaming.h, строка 24 · function

```
const FLevelInstanceID & ULevelStreamingLevelInstanceEditor::GetLevelInstanceID() const
```

Границы Ctags · строки 24–24

```
24 Возвращает LevelInstanceID
```

<a id="sym-1371686"></a>

## ULevelStreamingLevelInstanceEditor::GetBounds

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorLevelStreaming.h, строка 25 · prototype

```
FBox ULevelStreamingLevelInstanceEditor::GetBounds() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331579)

<a id="sym-1371687"></a>

## ULevelStreamingLevelInstanceEditor::GetFolderRootObject

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorLevelStreaming.h, строка 27 · prototype

```
TOptional<FFolder::FRootObject> ULevelStreamingLevelInstanceEditor::GetFolderRootObject() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331570)

<a id="sym-1371688"></a>

## ULevelStreamingLevelInstanceEditor::OnLevelActorAdded

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorLevelStreaming.h, строка 29 · prototype

```
void ULevelStreamingLevelInstanceEditor::OnLevelActorAdded(AActor * InActor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331576)

<a id="sym-1371689"></a>

## ULevelStreamingLevelInstanceEditor::OnLoadedActorsAddedToLevelPreEvent

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorLevelStreaming.h, строка 30 · prototype

```
void ULevelStreamingLevelInstanceEditor::OnLoadedActorsAddedToLevelPreEvent(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331575)

<a id="sym-1371690"></a>

## ULevelStreamingLevelInstanceEditor::OnPreInitializeContainerInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorLevelStreaming.h, строка 31 · prototype

```
void ULevelStreamingLevelInstanceEditor::OnPreInitializeContainerInstance(UActorDescContainerInstance::FInitializeParams & InInitParams,UActorDescContainerInstance * InContainerInstance)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331577)

<a id="sym-1371691"></a>

## ULevelStreamingLevelInstanceEditor::Load

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorLevelStreaming.h, строка 35 · prototype

```
ULevelStreamingLevelInstanceEditor * ULevelStreamingLevelInstanceEditor::Load(ILevelInstanceInterface * LevelInstance)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331572)

<a id="sym-1371692"></a>

## ULevelStreamingLevelInstanceEditor::Unload

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorLevelStreaming.h, строка 36 · prototype

```
void ULevelStreamingLevelInstanceEditor::Unload(ULevelStreamingLevelInstanceEditor * LevelStreaming)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331574)

<a id="sym-1371693"></a>

## ULevelStreamingLevelInstanceEditor::OnLevelLoadedChanged

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorLevelStreaming.h, строка 38 · prototype

```
void ULevelStreamingLevelInstanceEditor::OnLevelLoadedChanged(ULevel * Level)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331578)

<a id="sym-1371694"></a>

## FLevelInstanceEditorPivotHelper::Create

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorPivot.h, строка 18 · prototype

```
ILevelInstanceEditorPivotInterface * FLevelInstanceEditorPivotHelper::Create(ILevelInstanceInterface * LevelInstance,ULevelStreaming * LevelStreaming)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331598)

<a id="sym-1371695"></a>

## FLevelInstanceEditorPivotHelper::SetPivot

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorPivot.h, строка 19 · prototype

```
void FLevelInstanceEditorPivotHelper::SetPivot(ILevelInstanceEditorPivotInterface * PivotInterface,ELevelInstancePivotType PivotType,AActor * PivotToActor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331600)

<a id="sym-1371696"></a>

## FLevelInstanceEditorPivotHelper::GetPivot

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorPivot.h, строка 20 · prototype

```
FVector FLevelInstanceEditorPivotHelper::GetPivot(ILevelInstanceEditorPivotInterface * PivotInterface,ELevelInstancePivotType PivotType,AActor * PivotToActor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331601)

<a id="sym-1371697"></a>

## FLevelInstanceEditorPivotHelper::ShowPivotLocation

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorPivot.h, строка 21 · prototype

```
void FLevelInstanceEditorPivotHelper::ShowPivotLocation(const FVector & PivotLocation)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331599)

<a id="sym-1371698"></a>

## ALevelInstancePivot::CanDeleteSelectedActor

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorPivotActor.h, строка 19 · function

```
bool ALevelInstancePivot::CanDeleteSelectedActor(FText & OutReason) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–19

```
19 Возвращает false
```

<a id="sym-1371699"></a>

## ALevelInstancePivot::PostEditMove

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorPivotActor.h, строка 20 · prototype

```
void ALevelInstancePivot::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331603)

<a id="sym-1371700"></a>

## ALevelInstancePivot::PostEditChangeProperty

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorPivotActor.h, строка 21 · prototype

```
void ALevelInstancePivot::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331604)

<a id="sym-1371701"></a>

## ALevelInstancePivot::PostEditUndo

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorPivotActor.h, строка 22 · prototype

```
void ALevelInstancePivot::PostEditUndo()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331605)

<a id="sym-1371702"></a>

## ALevelInstancePivot::ShouldExport

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorPivotActor.h, строка 23 · function

```
bool ALevelInstancePivot::ShouldExport()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-1371703"></a>

## ALevelInstancePivot::ActorTypeSupportsDataLayer

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorPivotActor.h, строка 25 · function

```
bool ALevelInstancePivot::ActorTypeSupportsDataLayer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-1371704"></a>

## ALevelInstancePivot::ActorTypeSupportsExternalDataLayer

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorPivotActor.h, строка 26 · function

```
bool ALevelInstancePivot::ActorTypeSupportsExternalDataLayer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-1371705"></a>

## ILevelInstanceEditorPivotInterface::SetInitState

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorPivotInterface.h, строка 31 · function

```
void ILevelInstanceEditorPivotInterface::SetInitState(const FInitState & InInitState)
```

Выполняет присваивание InitState из InInitState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в InitState значение InInitState
```

<a id="sym-1371706"></a>

## ILevelInstanceEditorPivotInterface::GetLevelInstanceID

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorPivotInterface.h, строка 32 · function

```
const FLevelInstanceID & ILevelInstanceEditorPivotInterface::GetLevelInstanceID() const
```

Границы Ctags · строки 32–32

```
32 Возвращает InitState.LevelInstanceID
```

<a id="sym-1371707"></a>

## ILevelInstanceEditorPivotInterface::UpdateOffset

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceEditorPivotInterface.h, строка 34 · prototype

```
void ILevelInstanceEditorPivotInterface::UpdateOffset()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331597)

<a id="sym-1371708"></a>

## ILevelInstanceInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 34 · prototype

```
ILevelInstanceInterface::GENERATED_IINTERFACE_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-575)

<a id="sym-1371709"></a>

## ILevelInstanceInterface::HasValidLevelInstanceID

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 39 · prototype

```
bool ILevelInstanceInterface::HasValidLevelInstanceID() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371710"></a>

## ILevelInstanceInterface::GetLevelInstanceGuid

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 41 · prototype

```
const FGuid & ILevelInstanceInterface::GetLevelInstanceGuid() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371711"></a>

## ILevelInstanceInterface::GetWorldAsset

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 45 · prototype

```
const TSoftObjectPtr<UWorld> & ILevelInstanceInterface::GetWorldAsset() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371712"></a>

## ILevelInstanceInterface::IsLoadingEnabled

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 47 · prototype

```
bool ILevelInstanceInterface::IsLoadingEnabled() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371713"></a>

## ILevelInstanceInterface::SupportsPropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 50 · function

```
bool ILevelInstanceInterface::SupportsPropertyOverrides() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-1371714"></a>

## ILevelInstanceInterface::GetPropertyOverrideAsset

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 52 · function

```
ULevelInstancePropertyOverrideAsset * ILevelInstanceInterface::GetPropertyOverrideAsset() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 52–52

```
52 Возвращает nullptr
```

<a id="sym-1371715"></a>

## ILevelInstanceInterface::GetLevelInstanceComponent

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 54 · prototype

```
ULevelInstanceComponent * ILevelInstanceInterface::GetLevelInstanceComponent() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371716"></a>

## ILevelInstanceInterface::GetDesiredRuntimeBehavior

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 56 · prototype

```
ELevelInstanceRuntimeBehavior ILevelInstanceInterface::GetDesiredRuntimeBehavior() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371717"></a>

## ILevelInstanceInterface::GetDefaultRuntimeBehavior

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 58 · prototype

```
ELevelInstanceRuntimeBehavior ILevelInstanceInterface::GetDefaultRuntimeBehavior() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1371718"></a>

## ILevelInstanceInterface::SetDesiredRuntimeBehavior

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 61 · function

```
void ILevelInstanceInterface::SetDesiredRuntimeBehavior(ELevelInstanceRuntimeBehavior NewBehavior)
```

AST · строки 61–61

```
61 Вызывает checkf(false, TEXT("SetDesiredRuntimeBehavior should not be called on this child of ILevelInstanceInterface. Please implement an override if required."))
```

<a id="sym-1371719"></a>

## ILevelInstanceInterface::GetEditorPivotClass

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 63 · function

```
TSubclassOf<AActor> ILevelInstanceInterface::GetEditorPivotClass() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 63–63

```
63 Возвращает nullptr
```

<a id="sym-1371720"></a>

## ILevelInstanceInterface::AdjustPivotOnCreation

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 65 · function

```
void ILevelInstanceInterface::AdjustPivotOnCreation()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1371721"></a>

## ILevelInstanceInterface::SupportsPartialEditorLoading

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 67 · prototype

```
bool ILevelInstanceInterface::SupportsPartialEditorLoading() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331651)

<a id="sym-1371722"></a>

## ILevelInstanceInterface::OnLevelInstanceLoaded

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 71 · function

```
void ILevelInstanceInterface::OnLevelInstanceLoaded()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1371723"></a>

## ILevelInstanceInterface::GetWorldAssetPackage

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 73 · function

```
FString ILevelInstanceInterface::GetWorldAssetPackage() const
```

AST · строки 73–73

```
73 Возвращает GetWorldAsset().GetUniqueID().GetLongPackageName()
```

<a id="sym-1371724"></a>

## ILevelInstanceInterface::IsWorldAssetValid

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 75 · function

```
bool ILevelInstanceInterface::IsWorldAssetValid() const
```

AST · строки 75–75

```
75 Возвращает GetWorldAsset().GetUniqueID().IsValid()
```

<a id="sym-1371725"></a>

## ILevelInstanceInterface::GetLevelInstanceSubsystem

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 77 · prototype

```
ULevelInstanceSubsystem * ILevelInstanceInterface::GetLevelInstanceSubsystem() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331652)

<a id="sym-1371726"></a>

## ILevelInstanceInterface::IsLoaded

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 80 · prototype

```
bool ILevelInstanceInterface::IsLoaded() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331653)

<a id="sym-1371727"></a>

## ILevelInstanceInterface::LoadLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 83 · prototype

```
void ILevelInstanceInterface::LoadLevelInstance()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331654)

<a id="sym-1371728"></a>

## ILevelInstanceInterface::UnloadLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 86 · prototype

```
void ILevelInstanceInterface::UnloadLevelInstance()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331655)

<a id="sym-1371729"></a>

## ILevelInstanceInterface::IsInitiallyVisible

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 88 · function

```
bool ILevelInstanceInterface::IsInitiallyVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–88

```
88 Возвращает true
```

<a id="sym-1371730"></a>

## ILevelInstanceInterface::GetLevelStreaming

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 90 · prototype

```
ULevelStreamingLevelInstance * ILevelInstanceInterface::GetLevelStreaming() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331656)

<a id="sym-1371731"></a>

## ILevelInstanceInterface::GetLevelStreamingClass

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 92 · prototype

```
TSubclassOf<ULevelStreamingLevelInstance> ILevelInstanceInterface::GetLevelStreamingClass() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331657)

<a id="sym-1371732"></a>

## ILevelInstanceInterface::GetLoadedLevel

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 95 · prototype

```
ULevel * ILevelInstanceInterface::GetLoadedLevel() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331660)

<a id="sym-1371733"></a>

## ILevelInstanceInterface::OnEdit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 98 · prototype

```
void ILevelInstanceInterface::OnEdit()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331673)

<a id="sym-1371734"></a>

## ILevelInstanceInterface::OnEditPropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 99 · prototype

```
void ILevelInstanceInterface::OnEditPropertyOverrides()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331674)

<a id="sym-1371735"></a>

## ILevelInstanceInterface::OnEditChild

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 101 · function

```
void ILevelInstanceInterface::OnEditChild()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1371736"></a>

## ILevelInstanceInterface::OnCommit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 103 · prototype

```
void ILevelInstanceInterface::OnCommit(bool bChanged)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331680)

<a id="sym-1371737"></a>

## ILevelInstanceInterface::OnCommitPropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 104 · prototype

```
void ILevelInstanceInterface::OnCommitPropertyOverrides(bool bChanged)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331679)

<a id="sym-1371738"></a>

## ILevelInstanceInterface::OnCommitChild

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 106 · function

```
void ILevelInstanceInterface::OnCommitChild(bool bChanged)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1371739"></a>

## ILevelInstanceInterface::IsInAnyEditMode

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 108 · function

```
bool ILevelInstanceInterface::IsInAnyEditMode() const
```

AST · строки 108–108

```
108 Возвращает IsEditing() || IsEditingPropertyOverrides()
```

<a id="sym-1371740"></a>

## ILevelInstanceInterface::IsEditingPropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 110 · prototype

```
bool ILevelInstanceInterface::IsEditingPropertyOverrides() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331664)

<a id="sym-1371741"></a>

## ILevelInstanceInterface::IsEditing

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 112 · prototype

```
bool ILevelInstanceInterface::IsEditing() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331663)

<a id="sym-1371742"></a>

## ILevelInstanceInterface::HasChildEdit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 114 · prototype

```
bool ILevelInstanceInterface::HasChildEdit() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331665)

<a id="sym-1371743"></a>

## ILevelInstanceInterface::HasParentEdit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 116 · prototype

```
bool ILevelInstanceInterface::HasParentEdit() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331666)

<a id="sym-1371744"></a>

## ILevelInstanceInterface::IsDirty

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 118 · prototype

```
bool ILevelInstanceInterface::IsDirty() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331667)

<a id="sym-1371745"></a>

## ILevelInstanceInterface::HasDirtyChildren

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 120 · prototype

```
bool ILevelInstanceInterface::HasDirtyChildren() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331668)

<a id="sym-1371746"></a>

## ILevelInstanceInterface::CanEnterEdit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 122 · prototype

```
bool ILevelInstanceInterface::CanEnterEdit(FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331670)

<a id="sym-1371747"></a>

## ILevelInstanceInterface::CanEnterEditPropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 124 · prototype

```
bool ILevelInstanceInterface::CanEnterEditPropertyOverrides(FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331669)

<a id="sym-1371748"></a>

## ILevelInstanceInterface::EnterEdit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 126 · prototype

```
bool ILevelInstanceInterface::EnterEdit(AActor * ContextActor=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331672)

<a id="sym-1371749"></a>

## ILevelInstanceInterface::EnterEditPropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 128 · prototype

```
bool ILevelInstanceInterface::EnterEditPropertyOverrides(AActor * ContextActor=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331671)

<a id="sym-1371750"></a>

## ILevelInstanceInterface::CanExitEdit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 130 · prototype

```
bool ILevelInstanceInterface::CanExitEdit(bool bDiscardEdits=false,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331676)

<a id="sym-1371751"></a>

## ILevelInstanceInterface::CanExitEditPropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 132 · prototype

```
bool ILevelInstanceInterface::CanExitEditPropertyOverrides(bool bDiscardEdits=false,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331675)

<a id="sym-1371752"></a>

## ILevelInstanceInterface::ExitEdit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 134 · prototype

```
bool ILevelInstanceInterface::ExitEdit(bool bDiscardEdits=false)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331678)

<a id="sym-1371753"></a>

## ILevelInstanceInterface::ExitEditPropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 136 · prototype

```
bool ILevelInstanceInterface::ExitEditPropertyOverrides(bool bDiscardEdits=false)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331677)

<a id="sym-1371754"></a>

## ILevelInstanceInterface::SetCurrent

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 138 · prototype

```
bool ILevelInstanceInterface::SetCurrent()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331681)

<a id="sym-1371755"></a>

## ILevelInstanceInterface::MoveActorsTo

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 140 · prototype

```
bool ILevelInstanceInterface::MoveActorsTo(const TArray<AActor * > & ActorsToMove)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331682)

<a id="sym-1371756"></a>

## ILevelInstanceInterface::GetFilter

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 142 · prototype

```
const FWorldPartitionActorFilter & ILevelInstanceInterface::GetFilter() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331683)

<a id="sym-1371757"></a>

## ILevelInstanceInterface::GetFilteredActorsPerContainer

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 144 · prototype

```
const TMap<FActorContainerID,TSet<FGuid>> & ILevelInstanceInterface::GetFilteredActorsPerContainer() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331684)

<a id="sym-1371758"></a>

## ILevelInstanceInterface::SetFilter

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 146 · prototype

```
void ILevelInstanceInterface::SetFilter(const FWorldPartitionActorFilter & InFilter,bool bNotify=true)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331685)

<a id="sym-1371759"></a>

## ILevelInstanceInterface::OnFilterChanged

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 148 · function

```
void ILevelInstanceInterface::OnFilterChanged()
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-1371760"></a>

## ILevelInstanceInterface::GetLoadingFilterTypes

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 151 · prototype

```
EWorldPartitionActorFilterType ILevelInstanceInterface::GetLoadingFilterTypes() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331686)

Комментарий исходника

```
Return supported filter types when using filter for loading actors
```

<a id="sym-1371761"></a>

## ILevelInstanceInterface::GetDetailsFilterTypes

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 154 · prototype

```
EWorldPartitionActorFilterType ILevelInstanceInterface::GetDetailsFilterTypes() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331687)

Комментарий исходника

```
Return supported filter types when setting filter through details panel
```

<a id="sym-1371762"></a>

## ILevelInstanceInterface::IsLevelInstanceHLODRelevant

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 157 · prototype

```
bool ILevelInstanceInterface::IsLevelInstanceHLODRelevant() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331661)

Комментарий исходника

```
Whether the level instance is HLOD relevant. If not, all it's actors will be excluded from HLOD.
```

<a id="sym-1371763"></a>

## ILevelInstanceInterface::HasStandaloneHLOD

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 159 · prototype

```
bool ILevelInstanceInterface::HasStandaloneHLOD() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331662)

<a id="sym-1371764"></a>

## ILevelInstanceInterface::SetWorldAsset

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 164 · function

```
bool ILevelInstanceInterface::SetWorldAsset(TSoftObjectPtr<UWorld> WorldAsset)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 164–167

```
166 Возвращает false
```

<a id="sym-1371765"></a>

## ILevelInstanceInterface::UpdateLevelInstanceFromWorldAsset

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 169 · prototype

```
void ILevelInstanceInterface::UpdateLevelInstanceFromWorldAsset()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331658)

<a id="sym-1371766"></a>

## ILevelInstanceInterface::SetPropertyOverrideAsset

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceInterface.h, строка 174 · function

```
void ILevelInstanceInterface::SetPropertyOverrideAsset(ULevelInstancePropertyOverrideAsset * InPropertyOverride)
```

AST · строки 174–174

```
174 Пустое тело функции.
```

<a id="sym-1371767"></a>

## ULevelStreamingLevelInstance::GetLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceLevelStreaming.h, строка 25 · prototype

```
ILevelInstanceInterface * ULevelStreamingLevelInstance::GetLevelInstance() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331691)

<a id="sym-1371768"></a>

## ULevelStreamingLevelInstance::ShowInLevelCollection

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceLevelStreaming.h, строка 28 · function

```
bool ULevelStreamingLevelInstance::ShowInLevelCollection() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-1371769"></a>

## ULevelStreamingLevelInstance::IsUserManaged

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceLevelStreaming.h, строка 29 · function

```
bool ULevelStreamingLevelInstance::IsUserManaged() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-1371770"></a>

## ULevelStreamingLevelInstance::GetBounds

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceLevelStreaming.h, строка 31 · prototype

```
FBox ULevelStreamingLevelInstance::GetBounds() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331694)

<a id="sym-1371771"></a>

## ULevelStreamingLevelInstance::GetFolderRootObject

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceLevelStreaming.h, строка 33 · prototype

```
TOptional<FFolder::FRootObject> ULevelStreamingLevelInstance::GetFolderRootObject() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331693)

<a id="sym-1371772"></a>

## ULevelStreamingLevelInstance::LoadInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceLevelStreaming.h, строка 37 · prototype

```
ULevelStreamingLevelInstance * ULevelStreamingLevelInstance::LoadInstance(ILevelInstanceInterface * LevelInstanceActor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331705)

<a id="sym-1371773"></a>

## ULevelStreamingLevelInstance::UnloadInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceLevelStreaming.h, строка 38 · prototype

```
void ULevelStreamingLevelInstance::UnloadInstance(ULevelStreamingLevelInstance * LevelStreaming)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331708)

<a id="sym-1371774"></a>

## ULevelStreamingLevelInstance::OnLevelLoadedChanged

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceLevelStreaming.h, строка 40 · prototype

```
void ULevelStreamingLevelInstance::OnLevelLoadedChanged(ULevel * Level)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331710)

<a id="sym-1371775"></a>

## ULevelStreamingLevelInstance::GetLevelInstanceID

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceLevelStreaming.h, строка 44 · function

```
const FLevelInstanceID & ULevelStreamingLevelInstance::GetLevelInstanceID() const
```

Границы Ctags · строки 44–44

```
44 Возвращает LevelInstanceID
```

<a id="sym-1371776"></a>

## ULevelStreamingLevelInstance::ResetLevelInstanceLoaders

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceLevelStreaming.h, строка 47 · prototype

```
void ULevelStreamingLevelInstance::ResetLevelInstanceLoaders()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331701)

<a id="sym-1371777"></a>

## ULevelStreamingLevelInstance::OnLoadedActorsAddedToLevelPreEvent

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceLevelStreaming.h, строка 49 · prototype

```
void ULevelStreamingLevelInstance::OnLoadedActorsAddedToLevelPreEvent(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331696)

<a id="sym-1371778"></a>

## ULevelStreamingLevelInstance::OnLoadedActorsAddedToLevelPostEvent

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceLevelStreaming.h, строка 50 · prototype

```
void ULevelStreamingLevelInstance::OnLoadedActorsAddedToLevelPostEvent(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331700)

<a id="sym-1371779"></a>

## ULevelStreamingLevelInstance::OnLoadedActorsRemovedFromLevelPostEvent

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceLevelStreaming.h, строка 51 · prototype

```
void ULevelStreamingLevelInstance::OnLoadedActorsRemovedFromLevelPostEvent(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331703)

<a id="sym-1371780"></a>

## ULevelStreamingLevelInstance::OnCurrentStateChanged

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceLevelStreaming.h, строка 52 · prototype

```
void ULevelStreamingLevelInstance::OnCurrentStateChanged(ELevelStreamingState InPrevState,ELevelStreamingState InNewState)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331706)

<a id="sym-1371781"></a>

## ULevelStreamingLevelInstance::OnPreInitializeContainerInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceLevelStreaming.h, строка 53 · prototype

```
void ULevelStreamingLevelInstance::OnPreInitializeContainerInstance(UActorDescContainerInstance::FInitializeParams & InInitParams,UActorDescContainerInstance * InContainerInstance)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331704)

<a id="sym-1371782"></a>

## ULevelStreamingLevelInstance::InitializeActors

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceLevelStreaming.h, строка 54 · prototype

```
void ULevelStreamingLevelInstance::InitializeActors(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331698)

<a id="sym-1371783"></a>

## ULevelStreamingLevelInstance::OnActorReplacedEvent

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceLevelStreaming.h, строка 55 · prototype

```
void ULevelStreamingLevelInstance::OnActorReplacedEvent(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331695)

<a id="sym-1371784"></a>

## ULevelStreamingLevelInstance::ApplyPropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceLevelStreaming.h, строка 64 · prototype

```
void ULevelStreamingLevelInstance::ApplyPropertyOverrides(const TArray<AActor * > & InActor,bool bInAlreadyAppliedTransformOnActors,EApplyPropertieOverrideType InApplyPropertyOverrideType)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331697)

<a id="sym-1371785"></a>

## ULevelStreamingLevelInstance::IsEditorWorldMode

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceLevelStreaming.h, строка 66 · prototype

```
bool ULevelStreamingLevelInstance::IsEditorWorldMode() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331692)

<a id="sym-1371786"></a>

## FLevelInstanceActorPropertyOverride::FLevelInstanceActorPropertyOverride

Source/Runtime/Engine/Public/LevelInstance/LevelInstancePropertyOverrideAsset.h, строка 22 · function

```
FLevelInstanceActorPropertyOverride::FLevelInstanceActorPropertyOverride(const FLevelInstanceID & InLevelInstanceID,const FActorPropertyOverride * InActorPropertyOverride)
```

AST · строки 22–24

```
23 Инициализирует — : LevelInstanceID(InLevelInstanceID) , ActorPropertyOverride(InActorPropertyOverride)
24 Пустое тело функции.
```

<a id="sym-1371787"></a>

## ULevelInstancePropertyOverrideAsset::ULevelInstancePropertyOverrideAsset

Source/Runtime/Engine/Public/LevelInstance/LevelInstancePropertyOverrideAsset.h, строка 35 · function

```
ULevelInstancePropertyOverrideAsset::ULevelInstancePropertyOverrideAsset()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1371788"></a>

## ULevelInstancePropertyOverrideAsset::~ULevelInstancePropertyOverrideAsset

Source/Runtime/Engine/Public/LevelInstance/LevelInstancePropertyOverrideAsset.h, строка 36 · prototype

```
ULevelInstancePropertyOverrideAsset::~ULevelInstancePropertyOverrideAsset()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1371789"></a>

## ULevelInstancePropertyOverrideAsset::GetWorldAsset

Source/Runtime/Engine/Public/LevelInstance/LevelInstancePropertyOverrideAsset.h, строка 39 · function

```
const TSoftObjectPtr<UWorld> & ULevelInstancePropertyOverrideAsset::GetWorldAsset() const
```

Границы Ctags · строки 39–39

```
39 Возвращает WorldAsset
```

<a id="sym-1371790"></a>

## ULevelInstancePropertyOverrideAsset::RemoveContainerOverride

Source/Runtime/Engine/Public/LevelInstance/LevelInstancePropertyOverrideAsset.h, строка 42 · function

```
void ULevelInstancePropertyOverrideAsset::RemoveContainerOverride(const FActorContainerPath & InContainerPath)
```

Передаёт управление PropertyOverridesPerContainer.Remove с аргументами InContainerPath. Сам вызов записан как отдельная инструкция.

AST · строки 42–42

```
42 Вызывает PropertyOverridesPerContainer.Remove(InContainerPath)
```

<a id="sym-1371791"></a>

## ULevelInstancePropertyOverrideAsset::PruneStaleActorOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstancePropertyOverrideAsset.h, строка 46 · prototype

```
void ULevelInstancePropertyOverrideAsset::PruneStaleActorOverrides(const FActorContainerPath & InContainerPath,const TMap<FGuid,TSharedPtr<class FWorldPartitionActorDesc>> & InActorDescs)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331714)

Комментарий исходника

```
Remove ActorOverrides under InContainerPath whose actor GUIDs are not present in InActorDescs.
If pruning leaves no remaining ActorOverrides at the path, the container entry itself is removed.
```

<a id="sym-1371792"></a>

## ULevelInstancePropertyOverrideAsset::SerializeActorPropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstancePropertyOverrideAsset.h, строка 53 · prototype

```
bool ULevelInstancePropertyOverrideAsset::SerializeActorPropertyOverrides(ULevelStreamingLevelInstanceEditorPropertyOverride * InLevelStreaming,AActor * InActor,bool bForReset,FActorPropertyOverride & OutActorPropertyOverrides,const TMap<UObject *,UObject * > * InInstanceToArchetypeMap=nullptr,const TMap<UObject *,UObject * > * InArchetypeToInstanceMap=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331715)

<a id="sym-1371793"></a>

## ULevelInstancePropertyOverrideAsset::Initialize

Source/Runtime/Engine/Public/LevelInstance/LevelInstancePropertyOverrideAsset.h, строка 55 · function

```
void ULevelInstancePropertyOverrideAsset::Initialize(const TSoftObjectPtr<UWorld> InWorldAsset)
```

Выполняет присваивание WorldAsset из InWorldAsset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–55

```
55 Записывает в WorldAsset значение InWorldAsset
```

<a id="sym-1371794"></a>

## ULevelInstancePropertyOverrideAsset::SerializePropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstancePropertyOverrideAsset.h, строка 56 · prototype

```
void ULevelInstancePropertyOverrideAsset::SerializePropertyOverrides(ILevelInstanceInterface * InLevelInstanceOverrideOwner,ULevelStreamingLevelInstanceEditorPropertyOverride * InLevelStreamingInterface)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331721)

<a id="sym-1371795"></a>

## ULevelInstancePropertyOverrideAsset::ResetPropertyOverridesForActor

Source/Runtime/Engine/Public/LevelInstance/LevelInstancePropertyOverrideAsset.h, строка 57 · prototype

```
void ULevelInstancePropertyOverrideAsset::ResetPropertyOverridesForActor(ULevelStreamingLevelInstanceEditorPropertyOverride * InLevelStreamingInterface,AActor * InActor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331719)

<a id="sym-1371796"></a>

## ULevelInstancePropertyOverrideAsset::GetSourceAssetPtr

Source/Runtime/Engine/Public/LevelInstance/LevelInstancePropertyOverrideAsset.h, строка 60 · prototype

```
TSoftObjectPtr<ULevelInstancePropertyOverrideAsset> ULevelInstancePropertyOverrideAsset::GetSourceAssetPtr() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331716)

Комментарий исходника

```
Return non instanced SoftObjectPtr to this Object
```

<a id="sym-1371797"></a>

## ULevelInstancePropertyOverrideAsset::GetContainerPropertyOverridePath

Source/Runtime/Engine/Public/LevelInstance/LevelInstancePropertyOverrideAsset.h, строка 63 · prototype

```
FActorContainerPath ULevelInstancePropertyOverrideAsset::GetContainerPropertyOverridePath(ILevelInstanceInterface * InParent,ILevelInstanceInterface * InChild)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331717)

Комментарий исходника

```
Return FActorContainerPath to InChild relative to InParent
```

<a id="sym-1371798"></a>

## ULevelInstancePropertyOverridePolicy::ULevelInstancePropertyOverridePolicy

Source/Runtime/Engine/Public/LevelInstance/LevelInstancePropertyOverridePolicy.h, строка 16 · prototype

```
ULevelInstancePropertyOverridePolicy::ULevelInstancePropertyOverridePolicy(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331723)

<a id="sym-1371799"></a>

## ULevelInstancePropertyOverridePolicy::ULevelInstancePropertyOverridePolicy

Source/Runtime/Engine/Public/LevelInstance/LevelInstancePropertyOverridePolicy.h, строка 17 · prototype

```
ULevelInstancePropertyOverridePolicy::ULevelInstancePropertyOverridePolicy()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1371800"></a>

## ULevelInstancePropertyOverridePolicy::~ULevelInstancePropertyOverridePolicy

Source/Runtime/Engine/Public/LevelInstance/LevelInstancePropertyOverridePolicy.h, строка 18 · prototype

```
ULevelInstancePropertyOverridePolicy::~ULevelInstancePropertyOverridePolicy()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1371801"></a>

## ULevelInstancePropertyOverridePolicy::CanOverrideProperty

Source/Runtime/Engine/Public/LevelInstance/LevelInstancePropertyOverridePolicy.h, строка 21 · prototype

```
bool ULevelInstancePropertyOverridePolicy::CanOverrideProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331724)

<a id="sym-1371802"></a>

## ULevelInstancePropertyOverridePolicy::CanOverridePropertyImpl

Source/Runtime/Engine/Public/LevelInstance/LevelInstancePropertyOverridePolicy.h, строка 24 · function

```
bool ULevelInstancePropertyOverridePolicy::CanOverridePropertyImpl(const FProperty * InProperty) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-1371803"></a>

## ULevelInstanceSettings::ULevelInstanceSettings

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSettings.h, строка 18 · prototype

```
UE_API ULevelInstanceSettings::ULevelInstanceSettings()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331725)

<a id="sym-1371804"></a>

## ULevelInstanceSettings::Get

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSettings.h, строка 20 · function

```
ULevelInstanceSettings * ULevelInstanceSettings::Get()
```

AST · строки 20–20

```
20 Возвращает CastChecked<ULevelInstanceSettings>(ULevelInstanceSettings::StaticClass()->GetDefaultObject())
```

<a id="sym-1371805"></a>

## ULevelInstanceSettings::IsLevelInstancePropertyOverrideSettingEnabled

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSettings.h, строка 23 · prototype

```
UE_API bool ULevelInstanceSettings::IsLevelInstancePropertyOverrideSettingEnabled() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331726)

<a id="sym-1371806"></a>

## ULevelInstanceSettings::IsPropertyOverridePolicyDefined

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSettings.h, строка 24 · prototype

```
UE_API bool ULevelInstanceSettings::IsPropertyOverridePolicyDefined() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331727)

<a id="sym-1371807"></a>

## ULevelInstanceSettings::IsPropertyOverrideEnabled

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSettings.h, строка 25 · prototype

```
UE_API bool ULevelInstanceSettings::IsPropertyOverrideEnabled() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331728)

<a id="sym-1371808"></a>

## ULevelInstanceSettings::IsLevelInstanceEditCompatibleWithLandscapeEdit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSettings.h, строка 27 · prototype

```
UE_API bool ULevelInstanceSettings::IsLevelInstanceEditCompatibleWithLandscapeEdit() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331729)

<a id="sym-1371809"></a>

## ULevelInstanceSettings::DisableLevelInstanceSupport

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSettings.h, строка 30 · function

```
void ULevelInstanceSettings::DisableLevelInstanceSupport()
```

Выполняет присваивание bIsLevelInstanceDisabled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в bIsLevelInstanceDisabled значение true
```

<a id="sym-1371810"></a>

## ULevelInstanceSettings::SetIsLevelInstanceDisabled

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSettings.h, строка 31 · function

```
void ULevelInstanceSettings::SetIsLevelInstanceDisabled(bool bValue)
```

Выполняет присваивание bIsLevelInstanceDisabled из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в bIsLevelInstanceDisabled значение bValue
```

<a id="sym-1371811"></a>

## ULevelInstanceSettings::IsLevelInstanceDisabled

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSettings.h, строка 32 · function

```
bool ULevelInstanceSettings::IsLevelInstanceDisabled() const
```

AST · строки 32–32

```
32 Возвращает bIsLevelInstanceDisabled
```

<a id="sym-1371812"></a>

## ULevelInstanceSettings::UpdatePropertyOverridePolicy

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSettings.h, строка 37 · prototype

```
UE_API void ULevelInstanceSettings::UpdatePropertyOverridePolicy()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331730)

<a id="sym-1371813"></a>

## ULevelInstanceSettings::GetPropertyOverridePolicy

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSettings.h, строка 38 · function

```
ULevelInstancePropertyOverridePolicy * ULevelInstanceSettings::GetPropertyOverridePolicy() const
```

AST · строки 38–38

```
38 Возвращает PropertyOverridePolicy
```

<a id="sym-1371814"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 49 · prototype

```
ENUM_CLASS_FLAGS(ELevelInstanceBreakFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1371815"></a>

## ULevelInstanceSubsystem::ULevelInstanceSubsystem

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 60 · prototype

```
ULevelInstanceSubsystem::ULevelInstanceSubsystem()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331732)

<a id="sym-1371816"></a>

## ULevelInstanceSubsystem::~ULevelInstanceSubsystem

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 61 · prototype

```
ULevelInstanceSubsystem::~ULevelInstanceSubsystem()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331733)

<a id="sym-1371817"></a>

## ULevelInstanceSubsystem::AddReferencedObjects

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 64 · prototype

```
void ULevelInstanceSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331734)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1371818"></a>

## ULevelInstanceSubsystem::Initialize

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 68 · prototype

```
void ULevelInstanceSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331735)

Комментарий исходника

```
~ Begin USubsystem Interface.
```

<a id="sym-1371819"></a>

## ULevelInstanceSubsystem::Deinitialize

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 69 · prototype

```
void ULevelInstanceSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331736)

<a id="sym-1371820"></a>

## ULevelInstanceSubsystem::DoesSupportWorldType

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 70 · prototype

```
bool ULevelInstanceSubsystem::DoesSupportWorldType(EWorldType::Type WorldType) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331737)

<a id="sym-1371821"></a>

## ULevelInstanceSubsystem::OnUpdateStreamingState

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 74 · prototype

```
void ULevelInstanceSubsystem::OnUpdateStreamingState()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331747)

Комментарий исходника

```
~Begin IStreamingWorldSubsystemInterface
```

<a id="sym-1371822"></a>

## ULevelInstanceSubsystem::GetLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 77 · prototype

```
ILevelInstanceInterface * ULevelInstanceSubsystem::GetLevelInstance(const FLevelInstanceID & LevelInstanceID) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331738)

<a id="sym-1371823"></a>

## ULevelInstanceSubsystem::GetOwningLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 78 · prototype

```
ILevelInstanceInterface * ULevelInstanceSubsystem::GetOwningLevelInstance(const ULevel * Level) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331770)

<a id="sym-1371824"></a>

## ULevelInstanceSubsystem::RegisterLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 79 · prototype

```
FLevelInstanceID ULevelInstanceSubsystem::RegisterLevelInstance(ILevelInstanceInterface * LevelInstance)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331741)

<a id="sym-1371825"></a>

## ULevelInstanceSubsystem::GetOwningLevel

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 80 · prototype

```
ULevel * ULevelInstanceSubsystem::GetOwningLevel(const ULevel * Level,bool bFollowChainToNonLevelInstanceOwningLevel=false)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331771)

<a id="sym-1371826"></a>

## ULevelInstanceSubsystem::UnregisterLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 81 · prototype

```
void ULevelInstanceSubsystem::UnregisterLevelInstance(ILevelInstanceInterface * LevelInstance)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331742)

<a id="sym-1371827"></a>

## ULevelInstanceSubsystem::RequestLoadLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 82 · prototype

```
void ULevelInstanceSubsystem::RequestLoadLevelInstance(ILevelInstanceInterface * LevelInstance,bool bUpdate)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331743)

<a id="sym-1371828"></a>

## ULevelInstanceSubsystem::RequestUnloadLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 83 · prototype

```
void ULevelInstanceSubsystem::RequestUnloadLevelInstance(ILevelInstanceInterface * LevelInstance)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331744)

<a id="sym-1371829"></a>

## ULevelInstanceSubsystem::IsLoaded

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 84 · prototype

```
bool ULevelInstanceSubsystem::IsLoaded(const ILevelInstanceInterface * LevelInstance) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331745)

<a id="sym-1371830"></a>

## ULevelInstanceSubsystem::IsLoading

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 85 · prototype

```
bool ULevelInstanceSubsystem::IsLoading(const ILevelInstanceInterface * LevelInstance) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331746)

<a id="sym-1371831"></a>

## ULevelInstanceSubsystem::ForEachLevelInstanceAncestors

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 86 · prototype

```
void ULevelInstanceSubsystem::ForEachLevelInstanceAncestors(const AActor * Actor,TFunctionRef<bool (const ILevelInstanceInterface *)> Operation) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331769)

<a id="sym-1371832"></a>

## ULevelInstanceSubsystem::ForEachLevelInstanceAncestors

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 87 · prototype

```
void ULevelInstanceSubsystem::ForEachLevelInstanceAncestors(AActor * Actor,TFunctionRef<bool (ILevelInstanceInterface *)> Operation) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331768)

<a id="sym-1371833"></a>

## ULevelInstanceSubsystem::ForEachLevelInstanceAncestorsAndSelf

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 88 · prototype

```
void ULevelInstanceSubsystem::ForEachLevelInstanceAncestorsAndSelf(AActor * Actor,TFunctionRef<bool (ILevelInstanceInterface *)> Operation) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331765)

<a id="sym-1371834"></a>

## ULevelInstanceSubsystem::ForEachLevelInstanceAncestorsAndSelf

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 90 · prototype

```
void ULevelInstanceSubsystem::ForEachLevelInstanceAncestorsAndSelf(const AActor * Actor,TFunctionRef<bool (const ILevelInstanceInterface *)> Operation) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331766)

Комментарий исходника

```
Runs a lambda operation along the ancestors that own the LevelInstance. Primarily for capturing inclusive true/false by using lambda captures
```

<a id="sym-1371835"></a>

## ULevelInstanceSubsystem::GetLevelInstanceLevelStreaming

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 91 · prototype

```
ULevelStreamingLevelInstance * ULevelInstanceSubsystem::GetLevelInstanceLevelStreaming(const ILevelInstanceInterface * LevelInstance) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331767)

<a id="sym-1371836"></a>

## ULevelInstanceSubsystem::ForEachActorInLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 92 · prototype

```
void ULevelInstanceSubsystem::ForEachActorInLevelInstance(const ILevelInstanceInterface * LevelInstance,TFunctionRef<bool (AActor * LevelActor)> Operation) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331773)

<a id="sym-1371837"></a>

## ULevelInstanceSubsystem::GetLevelInstanceLevel

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 93 · prototype

```
ULevel * ULevelInstanceSubsystem::GetLevelInstanceLevel(const ILevelInstanceInterface * LevelInstance) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331750)

<a id="sym-1371838"></a>

## ULevelInstanceSubsystem::CanUseWorldAsset

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 95 · prototype

```
bool ULevelInstanceSubsystem::CanUseWorldAsset(const ILevelInstanceInterface * LevelInstance,TSoftObjectPtr<UWorld> WorldAsset,FString * OutReason)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331774)

Комментарий исходника

```
Checks if a WorldAsset can/should be used in a LevelInstance
```

<a id="sym-1371839"></a>

## ULevelInstanceSubsystem::CheckForLoop

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 101 · prototype

```
bool ULevelInstanceSubsystem::CheckForLoop(const ILevelInstanceInterface * LevelInstance,TSoftObjectPtr<UWorld> WorldAsset,TArray<TPair<FText,TSoftObjectPtr<UWorld>>> * LoopInfo=nullptr,const ILevelInstanceInterface ** LoopStart=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331775)

Комментарий исходника

```
Lambda expr format that checks ancestor owners of a LevelInstance.
Detects if the WorldAsset shares the same package as the current LevelInstance or any of its ancestors owning the LevelInstance.
Used in conjunction with ForEachLevelInstanceAncestorsAndSelf to find a loop using a boolean lambda capture.
```

<a id="sym-1371840"></a>

## ULevelInstanceSubsystem::Tick

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 104 · prototype

```
void ULevelInstanceSubsystem::Tick()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331777)

<a id="sym-1371841"></a>

## ULevelInstanceSubsystem::OnExitEditorMode

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 105 · prototype

```
void ULevelInstanceSubsystem::OnExitEditorMode()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331778)

<a id="sym-1371842"></a>

## ULevelInstanceSubsystem::OnTryExitEditorMode

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 106 · prototype

```
void ULevelInstanceSubsystem::OnTryExitEditorMode()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331779)

<a id="sym-1371843"></a>

## ULevelInstanceSubsystem::PackAllLoadedActors

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 109 · function

```
void ULevelInstanceSubsystem::PackAllLoadedActors()
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-1371844"></a>

## ULevelInstanceSubsystem::CanPackAllLoadedActors

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 111 · function

```
bool ULevelInstanceSubsystem::CanPackAllLoadedActors() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–111

```
111 Возвращает false
```

<a id="sym-1371845"></a>

## ULevelInstanceSubsystem::GetEditingLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 113 · prototype

```
ILevelInstanceInterface * ULevelInstanceSubsystem::GetEditingLevelInstance() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331841)

<a id="sym-1371846"></a>

## ULevelInstanceSubsystem::CanEditLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 114 · prototype

```
bool ULevelInstanceSubsystem::CanEditLevelInstance(const ILevelInstanceInterface * LevelInstance,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331845)

<a id="sym-1371847"></a>

## ULevelInstanceSubsystem::CanCommitLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 115 · prototype

```
bool ULevelInstanceSubsystem::CanCommitLevelInstance(const ILevelInstanceInterface * LevelInstance,bool bDiscardEdits=false,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331849)

<a id="sym-1371848"></a>

## ULevelInstanceSubsystem::EditLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 116 · prototype

```
void ULevelInstanceSubsystem::EditLevelInstance(ILevelInstanceInterface * LevelInstance,TWeakObjectPtr<AActor> ContextActorPtr=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331851)

<a id="sym-1371849"></a>

## ULevelInstanceSubsystem::CommitLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 117 · prototype

```
bool ULevelInstanceSubsystem::CommitLevelInstance(ILevelInstanceInterface * LevelInstance,bool bDiscardEdits=false,TSet<FName> * DirtyPackages=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331856)

<a id="sym-1371850"></a>

## ULevelInstanceSubsystem::IsEditingLevelInstanceDirty

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 118 · prototype

```
bool ULevelInstanceSubsystem::IsEditingLevelInstanceDirty(const ILevelInstanceInterface * LevelInstance) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331839)

<a id="sym-1371851"></a>

## ULevelInstanceSubsystem::IsEditingLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 119 · function

```
bool ULevelInstanceSubsystem::IsEditingLevelInstance(const ILevelInstanceInterface * LevelInstance) const
```

AST · строки 119–119

```
119 Возвращает GetLevelInstanceEdit(LevelInstance) != nullptr
```

<a id="sym-1371852"></a>

## ULevelInstanceSubsystem::GetLevelInstanceEditorBounds

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 121 · prototype

```
bool ULevelInstanceSubsystem::GetLevelInstanceEditorBounds(const ILevelInstanceInterface * LevelInstance,FBox & OutBounds) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331784)

<a id="sym-1371853"></a>

## ULevelInstanceSubsystem::GetLevelInstanceBounds

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 122 · prototype

```
bool ULevelInstanceSubsystem::GetLevelInstanceBounds(const ILevelInstanceInterface * LevelInstance,FBox & OutBounds) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331783)

<a id="sym-1371854"></a>

## ULevelInstanceSubsystem::GetLevelInstanceBoundsFromPackage

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 123 · prototype

```
bool ULevelInstanceSubsystem::GetLevelInstanceBoundsFromPackage(const FTransform & InstanceTransform,FName LevelPackage,FBox & OutBounds)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331786)

<a id="sym-1371855"></a>

## ULevelInstanceSubsystem::ForEachLevelInstanceChild

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 125 · prototype

```
void ULevelInstanceSubsystem::ForEachLevelInstanceChild(const ILevelInstanceInterface * LevelInstance,bool bRecursive,TFunctionRef<bool (const ILevelInstanceInterface *)> Operation) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331787)

<a id="sym-1371856"></a>

## ULevelInstanceSubsystem::ForEachLevelInstanceChild

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 126 · prototype

```
void ULevelInstanceSubsystem::ForEachLevelInstanceChild(ILevelInstanceInterface * LevelInstance,bool bRecursive,TFunctionRef<bool (ILevelInstanceInterface *)> Operation) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331790)

<a id="sym-1371857"></a>

## ULevelInstanceSubsystem::HasDirtyChildrenLevelInstances

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 127 · prototype

```
bool ULevelInstanceSubsystem::HasDirtyChildrenLevelInstances(const ILevelInstanceInterface * LevelInstance) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331793)

<a id="sym-1371858"></a>

## ULevelInstanceSubsystem::SetIsHiddenEdLayer

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 129 · prototype

```
void ULevelInstanceSubsystem::SetIsHiddenEdLayer(ILevelInstanceInterface * LevelInstance,bool bIsHiddenEdLayer)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331795)

<a id="sym-1371859"></a>

## ULevelInstanceSubsystem::SetIsTemporarilyHiddenInEditor

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 130 · prototype

```
void ULevelInstanceSubsystem::SetIsTemporarilyHiddenInEditor(ILevelInstanceInterface * LevelInstance,bool bIsHidden)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331797)

<a id="sym-1371860"></a>

## ULevelInstanceSubsystem::SetCurrent

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 132 · prototype

```
bool ULevelInstanceSubsystem::SetCurrent(ILevelInstanceInterface * LevelInstance) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331799)

<a id="sym-1371861"></a>

## ULevelInstanceSubsystem::IsCurrent

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 133 · prototype

```
bool ULevelInstanceSubsystem::IsCurrent(const ILevelInstanceInterface * LevelInstance) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331800)

<a id="sym-1371862"></a>

## ULevelInstanceSubsystem::CreateLevelInstanceFrom

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 134 · prototype

```
ILevelInstanceInterface * ULevelInstanceSubsystem::CreateLevelInstanceFrom(const TArray<AActor * > & ActorsToMove,const FNewLevelInstanceParams & CreationParams)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331806)

<a id="sym-1371863"></a>

## ULevelInstanceSubsystem::CanCreateLevelInstanceFrom

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 135 · prototype

```
bool ULevelInstanceSubsystem::CanCreateLevelInstanceFrom(const TArray<AActor * > & ActorsToMove,FText * OutReason=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331805)

<a id="sym-1371864"></a>

## ULevelInstanceSubsystem::MoveActorsToLevel

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 136 · prototype

```
bool ULevelInstanceSubsystem::MoveActorsToLevel(const TArray<AActor * > & ActorsToRemove,ULevel * DestinationLevel,TArray<AActor * > * OutActors=nullptr) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331801)

<a id="sym-1371865"></a>

## ULevelInstanceSubsystem::MoveActorsTo

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 137 · prototype

```
bool ULevelInstanceSubsystem::MoveActorsTo(ILevelInstanceInterface * LevelInstance,const TArray<AActor * > & ActorsToMove,TArray<AActor * > * OutActors=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331802)

<a id="sym-1371866"></a>

## ULevelInstanceSubsystem::BreakLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 138 · prototype

```
bool ULevelInstanceSubsystem::BreakLevelInstance(ILevelInstanceInterface * LevelInstance,uint32 Levels=1,TArray<AActor * > * OutMovedActors=nullptr,ELevelInstanceBreakFlags Flags=ELevelInstanceBreakFlags::None)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331813)

<a id="sym-1371867"></a>

## ULevelInstanceSubsystem::CanBreakLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 139 · prototype

```
bool ULevelInstanceSubsystem::CanBreakLevelInstance(const ILevelInstanceInterface * LevelInstance) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331812)

<a id="sym-1371868"></a>

## ULevelInstanceSubsystem::CanMoveActorToLevel

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 141 · prototype

```
bool ULevelInstanceSubsystem::CanMoveActorToLevel(const AActor * Actor,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331822)

<a id="sym-1371869"></a>

## ULevelInstanceSubsystem::OnActorDeleted

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 142 · prototype

```
void ULevelInstanceSubsystem::OnActorDeleted(AActor * Actor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331824)

<a id="sym-1371870"></a>

## ULevelInstanceSubsystem::LevelInstanceHasLevelScriptBlueprint

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 144 · prototype

```
bool ULevelInstanceSubsystem::LevelInstanceHasLevelScriptBlueprint(const ILevelInstanceInterface * LevelInstance) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331818)

<a id="sym-1371871"></a>

## ULevelInstanceSubsystem::GetParentLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 146 · prototype

```
ILevelInstanceInterface * ULevelInstanceSubsystem::GetParentLevelInstance(const AActor * Actor) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331860)

<a id="sym-1371872"></a>

## ULevelInstanceSubsystem::BlockLoadLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 147 · prototype

```
void ULevelInstanceSubsystem::BlockLoadLevelInstance(ILevelInstanceInterface * LevelInstance)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331862)

<a id="sym-1371873"></a>

## ULevelInstanceSubsystem::BlockUnloadLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 148 · prototype

```
void ULevelInstanceSubsystem::BlockUnloadLevelInstance(ILevelInstanceInterface * LevelInstance)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331863)

<a id="sym-1371874"></a>

## ULevelInstanceSubsystem::HasChildEdit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 150 · prototype

```
bool ULevelInstanceSubsystem::HasChildEdit(const ILevelInstanceInterface * LevelInstance) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331864)

<a id="sym-1371875"></a>

## ULevelInstanceSubsystem::HasParentEdit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 151 · prototype

```
bool ULevelInstanceSubsystem::HasParentEdit(const ILevelInstanceInterface * LevelInstance) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331865)

<a id="sym-1371876"></a>

## ULevelInstanceSubsystem::GetLevelInstances

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 153 · prototype

```
TArray<ILevelInstanceInterface * > ULevelInstanceSubsystem::GetLevelInstances(const FString & WorldAssetPackage) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331871)

<a id="sym-1371877"></a>

## ULevelInstanceSubsystem::ForEachLevelInstanceActorAncestors

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 156 · prototype

```
void ULevelInstanceSubsystem::ForEachLevelInstanceActorAncestors(const ULevel * Level,TFunctionRef<bool (AActor *)> Operation) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331873)

Комментарий исходника

```
Returns the upper chain of level instance actors for the specified level starting with the level instance referencing the level
```

<a id="sym-1371878"></a>

## ULevelInstanceSubsystem::GetParentLevelInstanceActors

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 157 · prototype

```
TArray<AActor * > ULevelInstanceSubsystem::GetParentLevelInstanceActors(const ULevel * Level) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331874)

<a id="sym-1371879"></a>

## ULevelInstanceSubsystem::PrefixWithParentLevelInstanceActorLabels

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 158 · prototype

```
FString ULevelInstanceSubsystem::PrefixWithParentLevelInstanceActorLabels(const FString & ActorLabel,const ULevel * Level) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331876)

<a id="sym-1371880"></a>

## ULevelInstanceSubsystem::CheckForLoop

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 160 · prototype

```
bool ULevelInstanceSubsystem::CheckForLoop(const ILevelInstanceInterface * LevelInstance,TArray<TPair<FText,TSoftObjectPtr<UWorld>>> * LoopInfo=nullptr,const ILevelInstanceInterface ** LoopStart=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331878)

<a id="sym-1371881"></a>

## ULevelInstanceSubsystem::CanUsePackage

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 163 · function

```
bool ULevelInstanceSubsystem::CanUsePackage(FName InPackageName)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 163–163

```
163 Возвращает true
```

<a id="sym-1371882"></a>

## ULevelInstanceSubsystem::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 166 · prototype

```
ULevelInstanceSubsystem::DECLARE_EVENT_OneParam(ULevelInstanceSubsystem,FLevelInstanceChanged,FName)
```

Явное объявление · строки 166–166

```
Объявляет событие. Аргументы объявления — (ULevelInstanceSubsystem,FLevelInstanceChanged,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1371883"></a>

## ULevelInstanceSubsystem::OnLevelInstanceChanged

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 167 · function

```
FLevelInstanceChanged & ULevelInstanceSubsystem::OnLevelInstanceChanged()
```

Границы Ctags · строки 167–167

```
167 Возвращает LevelInstanceChangedEvent
```

<a id="sym-1371884"></a>

## ULevelInstanceSubsystem::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 170 · prototype

```
ULevelInstanceSubsystem::DECLARE_EVENT_OneParam(ULevelInstanceSubsystem,FLevelInstancesUpdated,const TArray<ILevelInstanceInterface * > &)
```

Явное объявление · строки 170–170

```
Объявляет событие. Аргументы объявления — (ULevelInstanceSubsystem,FLevelInstancesUpdated,const TArray<ILevelInstanceInterface * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1371885"></a>

## ULevelInstanceSubsystem::OnLevelInstancesUpdated

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 171 · function

```
FLevelInstancesUpdated & ULevelInstanceSubsystem::OnLevelInstancesUpdated()
```

Границы Ctags · строки 171–171

```
171 Возвращает LevelInstancesUpdatedEvent
```

<a id="sym-1371886"></a>

## ULevelInstanceSubsystem::DECLARE_EVENT_TwoParams

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 173 · prototype

```
ULevelInstanceSubsystem::DECLARE_EVENT_TwoParams(ULevelInstanceSubsystem,FLevelInstanceEditCancelled,ILevelInstanceInterface *,bool)
```

Явное объявление · строки 173–173

```
Объявляет событие. Аргументы объявления — (ULevelInstanceSubsystem,FLevelInstanceEditCancelled,ILevelInstanceInterface *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1371887"></a>

## ULevelInstanceSubsystem::OnLevelInstanceEditCancelled

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 174 · function

```
FLevelInstanceEditCancelled & ULevelInstanceSubsystem::OnLevelInstanceEditCancelled()
```

Границы Ctags · строки 174–174

```
174 Возвращает LevelInstanceEditCancelled
```

<a id="sym-1371888"></a>

## ULevelInstanceSubsystem::ResetLoadersForWorldAsset

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 176 · prototype

```
void ULevelInstanceSubsystem::ResetLoadersForWorldAsset(const FString & WorldAsset)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331854)

<a id="sym-1371889"></a>

## ULevelInstanceSubsystem::PassLevelInstanceFilter

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 178 · prototype

```
bool ULevelInstanceSubsystem::PassLevelInstanceFilter(UWorld * World,const FWorldPartitionHandle & Actor) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331879)

<a id="sym-1371890"></a>

## ULevelInstanceSubsystem::IsEditingLevelInstancePropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 180 · prototype

```
bool ULevelInstanceSubsystem::IsEditingLevelInstancePropertyOverrides(const ILevelInstanceInterface * LevelInstance) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331884)

<a id="sym-1371891"></a>

## ULevelInstanceSubsystem::IsSubSelectionEnabled

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 182 · prototype

```
bool ULevelInstanceSubsystem::IsSubSelectionEnabled() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331846)

<a id="sym-1371892"></a>

## ULevelInstanceSubsystem::GetLevelInstances

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 195 · prototype

```
TArray<ILevelInstanceInterface * > ULevelInstanceSubsystem::GetLevelInstances(const TSoftObjectPtr<ULevelInstancePropertyOverrideAsset> & PropertyOverrideAsset) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331872)

Комментарий исходника

```
EditPropertyOverrides
```

<a id="sym-1371893"></a>

## ULevelInstanceSubsystem::HasParentPropertyOverridesEdit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 196 · prototype

```
bool ULevelInstanceSubsystem::HasParentPropertyOverridesEdit(const ILevelInstanceInterface * LevelInstance) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331867)

<a id="sym-1371894"></a>

## ULevelInstanceSubsystem::GetEditingPropertyOverridesLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 197 · prototype

```
ILevelInstanceInterface * ULevelInstanceSubsystem::GetEditingPropertyOverridesLevelInstance() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331894)

<a id="sym-1371895"></a>

## ULevelInstanceSubsystem::CanCommitLevelInstancePropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 198 · prototype

```
bool ULevelInstanceSubsystem::CanCommitLevelInstancePropertyOverrides(const ILevelInstanceInterface * LevelInstance,bool bDiscardEdits=false,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331850)

<a id="sym-1371896"></a>

## ULevelInstanceSubsystem::CanEditLevelInstancePropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 199 · prototype

```
bool ULevelInstanceSubsystem::CanEditLevelInstancePropertyOverrides(const ILevelInstanceInterface * LevelInstance,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331847)

<a id="sym-1371897"></a>

## ULevelInstanceSubsystem::EditLevelInstancePropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 200 · prototype

```
void ULevelInstanceSubsystem::EditLevelInstancePropertyOverrides(ILevelInstanceInterface * LevelInstance,AActor * ContextActor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331881)

<a id="sym-1371898"></a>

## ULevelInstanceSubsystem::CommitLevelInstancePropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 201 · prototype

```
bool ULevelInstanceSubsystem::CommitLevelInstancePropertyOverrides(ILevelInstanceInterface * LevelInstance,bool bDiscardEdits=false)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331885)

<a id="sym-1371899"></a>

## ULevelInstanceSubsystem::CanResetPropertyOverridesForActor

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 202 · prototype

```
bool ULevelInstanceSubsystem::CanResetPropertyOverridesForActor(AActor * Actor) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331882)

<a id="sym-1371900"></a>

## ULevelInstanceSubsystem::ResetPropertyOverridesForActor

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 203 · prototype

```
void ULevelInstanceSubsystem::ResetPropertyOverridesForActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331883)

<a id="sym-1371901"></a>

## ULevelInstanceSubsystem::CanResetPropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 204 · prototype

```
bool ULevelInstanceSubsystem::CanResetPropertyOverrides(ILevelInstanceInterface * LevelInstance) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331887)

<a id="sym-1371902"></a>

## ULevelInstanceSubsystem::ResetPropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 205 · prototype

```
void ULevelInstanceSubsystem::ResetPropertyOverrides(ILevelInstanceInterface * LevelInstance)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331888)

<a id="sym-1371903"></a>

## ULevelInstanceSubsystem::RegisterPrimitiveColorHandler

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 207 · prototype

```
void ULevelInstanceSubsystem::RegisterPrimitiveColorHandler()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331889)

<a id="sym-1371904"></a>

## ULevelInstanceSubsystem::UnregisterPrimitiveColorHandler

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 208 · prototype

```
void ULevelInstanceSubsystem::UnregisterPrimitiveColorHandler()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331892)

<a id="sym-1371905"></a>

## ULevelInstanceSubsystem::GetLevelInstanceBoundsInternal

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 210 · prototype

```
bool ULevelInstanceSubsystem::GetLevelInstanceBoundsInternal(const ILevelInstanceInterface * LevelInstance,bool bIsEditorBounds,FBox & OutBounds) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331785)

<a id="sym-1371906"></a>

## ULevelInstanceSubsystem::UpdateStreamingStateInternal

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 215 · prototype

```
void ULevelInstanceSubsystem::UpdateStreamingStateInternal()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331748)

<a id="sym-1371907"></a>

## ULevelInstanceSubsystem::BlockOnLoading

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 216 · prototype

```
void ULevelInstanceSubsystem::BlockOnLoading()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331861)

<a id="sym-1371908"></a>

## ULevelInstanceSubsystem::LoadLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 217 · prototype

```
void ULevelInstanceSubsystem::LoadLevelInstance(ILevelInstanceInterface * LevelInstance)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331761)

<a id="sym-1371909"></a>

## ULevelInstanceSubsystem::UnloadLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 218 · prototype

```
void ULevelInstanceSubsystem::UnloadLevelInstance(const FLevelInstanceID & LevelInstanceID)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331762)

<a id="sym-1371910"></a>

## ULevelInstanceSubsystem::ForEachActorInLevel

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 219 · prototype

```
void ULevelInstanceSubsystem::ForEachActorInLevel(ULevel * Level,TFunctionRef<bool (AActor * LevelActor)> Operation) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331764)

<a id="sym-1371911"></a>

## ULevelInstanceSubsystem::RegisterLoadedLevelStreamingLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 220 · prototype

```
void ULevelInstanceSubsystem::RegisterLoadedLevelStreamingLevelInstance(ULevelStreamingLevelInstance * LevelStreaming)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331749)

<a id="sym-1371912"></a>

## ULevelInstanceSubsystem::CreateNewStreamingLevelForWorld

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 223 · prototype

```
ULevelStreamingLevelInstanceEditor * ULevelInstanceSubsystem::CreateNewStreamingLevelForWorld(UWorld & InWorld,const EditorLevelUtils::FCreateNewStreamingLevelForWorldParams & InParams)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331803)

<a id="sym-1371913"></a>

## ULevelInstanceSubsystem::ResetLoadersForWorldAssetInternal

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 225 · prototype

```
void ULevelInstanceSubsystem::ResetLoadersForWorldAssetInternal(const FString & WorldAsset)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331855)

<a id="sym-1371914"></a>

## ULevelInstanceSubsystem::OnAssetsPreDelete

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 226 · prototype

```
void ULevelInstanceSubsystem::OnAssetsPreDelete(const TArray<UObject * > & Objects)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331751)

<a id="sym-1371915"></a>

## ULevelInstanceSubsystem::OnPreSaveWorldWithContext

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 227 · prototype

```
void ULevelInstanceSubsystem::OnPreSaveWorldWithContext(UWorld * InWorld,FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331752)

<a id="sym-1371916"></a>

## ULevelInstanceSubsystem::OnPreWorldRename

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 228 · prototype

```
void ULevelInstanceSubsystem::OnPreWorldRename(UWorld * InWorld,const TCHAR * InName,UObject * NewOuter,ERenameFlags Flags,bool & bShouldFailRename)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331753)

<a id="sym-1371917"></a>

## ULevelInstanceSubsystem::OnWorldCleanup

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 229 · prototype

```
void ULevelInstanceSubsystem::OnWorldCleanup(UWorld * InWorld,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331754)

<a id="sym-1371918"></a>

## ULevelInstanceSubsystem::RegisterLoadedLevelStreamingLevelInstanceEditor

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 231 · prototype

```
void ULevelInstanceSubsystem::RegisterLoadedLevelStreamingLevelInstanceEditor(ULevelStreamingLevelInstanceEditor * LevelStreaming)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331760)

<a id="sym-1371919"></a>

## ULevelInstanceSubsystem::OnEditChild

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 233 · prototype

```
void ULevelInstanceSubsystem::OnEditChild(const FLevelInstanceID & LevelInstanceID)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331870)

<a id="sym-1371920"></a>

## ULevelInstanceSubsystem::OnCommitChild

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 234 · prototype

```
void ULevelInstanceSubsystem::OnCommitChild(const FLevelInstanceID & LevelInstanceID,bool bChildChanged)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331869)

<a id="sym-1371921"></a>

## ULevelInstanceSubsystem::ForEachLevelInstanceChildImpl

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 236 · prototype

```
bool ULevelInstanceSubsystem::ForEachLevelInstanceChildImpl(const ILevelInstanceInterface * LevelInstance,bool bRecursive,TFunctionRef<bool (const ILevelInstanceInterface *)> Operation) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331788)

<a id="sym-1371922"></a>

## ULevelInstanceSubsystem::ForEachLevelInstanceChildImpl

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 237 · prototype

```
bool ULevelInstanceSubsystem::ForEachLevelInstanceChildImpl(ILevelInstanceInterface * LevelInstance,bool bRecursive,TFunctionRef<bool (ILevelInstanceInterface *)> Operation) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331791)

<a id="sym-1371923"></a>

## ULevelInstanceSubsystem::BreakLevelInstance_Impl

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 239 · prototype

```
void ULevelInstanceSubsystem::BreakLevelInstance_Impl(ILevelInstanceInterface * LevelInstance,uint32 Levels,TArray<AActor * > & OutMovedActors,ELevelInstanceBreakFlags Flags)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331814)

<a id="sym-1371924"></a>

## ULevelInstanceSubsystem::BroadcastOnLevelInstanceEditModeChanged

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 241 · prototype

```
void ULevelInstanceSubsystem::BroadcastOnLevelInstanceEditModeChanged(ILevelInstanceInterface * LevelInstance,ILevelInstanceEditorModule::ELevelInstanceEditMode NewMode)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331817)

<a id="sym-1371925"></a>

## ULevelInstanceSubsystem::ShouldIgnoreDirtyPackage

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 243 · prototype

```
bool ULevelInstanceSubsystem::ShouldIgnoreDirtyPackage(UPackage * DirtyPackage,const UWorld * EditingWorld)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331825)

<a id="sym-1371926"></a>

## ULevelInstanceSubsystem::FLevelInstanceEdit::FLevelInstanceEdit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 252 · prototype

```
ULevelInstanceSubsystem::FLevelInstanceEdit::FLevelInstanceEdit(ULevelStreamingLevelInstanceEditor * InLevelStreaming,ILevelInstanceInterface * InLevelInstance)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331827)

<a id="sym-1371927"></a>

## ULevelInstanceSubsystem::FLevelInstanceEdit::~FLevelInstanceEdit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 253 · prototype

```
ULevelInstanceSubsystem::FLevelInstanceEdit::~FLevelInstanceEdit()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331828)

<a id="sym-1371928"></a>

## ULevelInstanceSubsystem::FLevelInstanceEdit::GetEditWorld

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 255 · prototype

```
UWorld * ULevelInstanceSubsystem::FLevelInstanceEdit::GetEditWorld() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331829)

<a id="sym-1371929"></a>

## ULevelInstanceSubsystem::FLevelInstanceEdit::GetLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 256 · prototype

```
ILevelInstanceInterface * ULevelInstanceSubsystem::FLevelInstanceEdit::GetLevelInstance() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331830)

<a id="sym-1371930"></a>

## ULevelInstanceSubsystem::FLevelInstanceEdit::AddReferencedObjects

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 258 · prototype

```
void ULevelInstanceSubsystem::FLevelInstanceEdit::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331831)

<a id="sym-1371931"></a>

## ULevelInstanceSubsystem::FLevelInstanceEdit::GetPackagesToSave

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 260 · prototype

```
void ULevelInstanceSubsystem::FLevelInstanceEdit::GetPackagesToSave(TArray<UPackage * > & OutPackagesToSave) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331835)

<a id="sym-1371932"></a>

## ULevelInstanceSubsystem::FLevelInstanceEdit::CanDiscard

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 261 · prototype

```
bool ULevelInstanceSubsystem::FLevelInstanceEdit::CanDiscard(FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331832)

<a id="sym-1371933"></a>

## ULevelInstanceSubsystem::FLevelInstanceEdit::HasCommittedChanges

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 262 · prototype

```
bool ULevelInstanceSubsystem::FLevelInstanceEdit::HasCommittedChanges() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331833)

<a id="sym-1371934"></a>

## ULevelInstanceSubsystem::FLevelInstanceEdit::MarkCommittedChanges

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 263 · prototype

```
void ULevelInstanceSubsystem::FLevelInstanceEdit::MarkCommittedChanges()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331834)

<a id="sym-1371935"></a>

## ULevelInstanceSubsystem::FPropertyOverrideEdit::FPropertyOverrideEdit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 269 · prototype

```
ULevelInstanceSubsystem::FPropertyOverrideEdit::FPropertyOverrideEdit(ULevelStreamingLevelInstanceEditorPropertyOverride * InLevelStreaming)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331902)

<a id="sym-1371936"></a>

## ULevelInstanceSubsystem::FPropertyOverrideEdit::~FPropertyOverrideEdit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 270 · prototype

```
ULevelInstanceSubsystem::FPropertyOverrideEdit::~FPropertyOverrideEdit()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331903)

<a id="sym-1371937"></a>

## ULevelInstanceSubsystem::FPropertyOverrideEdit::GetLevelInstance

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 274 · prototype

```
ILevelInstanceInterface * ULevelInstanceSubsystem::FPropertyOverrideEdit::GetLevelInstance() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331904)

<a id="sym-1371938"></a>

## ULevelInstanceSubsystem::FPropertyOverrideEdit::CanDiscard

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 275 · function

```
bool ULevelInstanceSubsystem::FPropertyOverrideEdit::CanDiscard(FText * OutReason=nullptr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 275–275

```
275 Возвращает true
```

<a id="sym-1371939"></a>

## ULevelInstanceSubsystem::FPropertyOverrideEdit::IsDirty

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 276 · prototype

```
bool ULevelInstanceSubsystem::FPropertyOverrideEdit::IsDirty() const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331906)

<a id="sym-1371940"></a>

## ULevelInstanceSubsystem::FPropertyOverrideEdit::Save

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 277 · prototype

```
bool ULevelInstanceSubsystem::FPropertyOverrideEdit::Save(ILevelInstanceInterface * InLevelInstanceOverrideOwner) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331907)

<a id="sym-1371941"></a>

## ULevelInstanceSubsystem::GetLevelInstancePropertyOverridesContext

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 280 · prototype

```
FActorContainerID ULevelInstanceSubsystem::GetLevelInstancePropertyOverridesContext(ILevelInstanceInterface * LevelInstance) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331895)

<a id="sym-1371942"></a>

## ULevelInstanceSubsystem::HasEditableLevelInstancePropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 281 · prototype

```
bool ULevelInstanceSubsystem::HasEditableLevelInstancePropertyOverrides(TArray<FLevelInstanceActorPropertyOverride> & InPropertyOverrides) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331900)

<a id="sym-1371943"></a>

## ULevelInstanceSubsystem::GetLevelInstancePropertyOverridesForActor

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 282 · prototype

```
bool ULevelInstanceSubsystem::GetLevelInstancePropertyOverridesForActor(const AActor * Actor,FActorContainerID PropertyOverrideContext,TArray<FLevelInstanceActorPropertyOverride> & OutPropertyOverrides) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331901)

<a id="sym-1371944"></a>

## ULevelInstanceSubsystem::GetLevelInstancePropertyOverridesEditOwner

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 284 · prototype

```
ILevelInstanceInterface * ULevelInstanceSubsystem::GetLevelInstancePropertyOverridesEditOwner(ILevelInstanceInterface * LevelInstance) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331897)

<a id="sym-1371945"></a>

## ULevelInstanceSubsystem::GetLevelInstancePropertyOverridesEditOwner

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 285 · prototype

```
const ILevelInstanceInterface * ULevelInstanceSubsystem::GetLevelInstancePropertyOverridesEditOwner(const ILevelInstanceInterface * LevelInstance) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331899)

<a id="sym-1371946"></a>

## ULevelInstanceSubsystem::EditLevelInstanceInternal

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 287 · prototype

```
bool ULevelInstanceSubsystem::EditLevelInstanceInternal(ILevelInstanceInterface * LevelInstance,TWeakObjectPtr<AActor> ContextActorPtr,const FString & InActorNameToSelect,bool bRecursive)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331852)

<a id="sym-1371947"></a>

## ULevelInstanceSubsystem::CommitLevelInstanceInternal

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 288 · prototype

```
bool ULevelInstanceSubsystem::CommitLevelInstanceInternal(TUniquePtr<FLevelInstanceEdit> & LevelInstanceEdit,bool bDiscardEdits=false,bool bDiscardOnFailure=false,TSet<FName> * DirtyPackages=nullptr)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331857)

<a id="sym-1371948"></a>

## ULevelInstanceSubsystem::CommitLevelInstancePropertyOverridesInternal

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 289 · prototype

```
bool ULevelInstanceSubsystem::CommitLevelInstancePropertyOverridesInternal(TUniquePtr<FPropertyOverrideEdit> & InPropertyOverrideEdit,bool bDiscardEdits)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331886)

<a id="sym-1371949"></a>

## ULevelInstanceSubsystem::CanEditLevelInstanceCommon

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 290 · prototype

```
bool ULevelInstanceSubsystem::CanEditLevelInstanceCommon(const ILevelInstanceInterface * LevelInstance,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331844)

<a id="sym-1371950"></a>

## ULevelInstanceSubsystem::OnExitEditorModeInternal

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 292 · prototype

```
void ULevelInstanceSubsystem::OnExitEditorModeInternal(bool bForceExit)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331782)

<a id="sym-1371951"></a>

## ULevelInstanceSubsystem::TryCommitLevelInstanceEdit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 293 · prototype

```
bool ULevelInstanceSubsystem::TryCommitLevelInstanceEdit(bool bForceExit)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331780)

<a id="sym-1371952"></a>

## ULevelInstanceSubsystem::TryCommitLevelInstancePropertyOverrideEdit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 294 · prototype

```
bool ULevelInstanceSubsystem::TryCommitLevelInstancePropertyOverrideEdit(bool bForceExit)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331781)

<a id="sym-1371953"></a>

## ULevelInstanceSubsystem::GetLevelInstanceEdit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 296 · prototype

```
const FLevelInstanceEdit * ULevelInstanceSubsystem::GetLevelInstanceEdit(const ILevelInstanceInterface * LevelInstance) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 119](symbols-1372.md#sym-1371851)

<a id="sym-1371954"></a>

## ULevelInstanceSubsystem::IsLevelInstanceEditDirty

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 297 · prototype

```
bool ULevelInstanceSubsystem::IsLevelInstanceEditDirty(const FLevelInstanceEdit * LevelInstanceEdit) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331840)

<a id="sym-1371955"></a>

## ULevelInstanceSubsystem::PromptUserForCommit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 298 · prototype

```
bool ULevelInstanceSubsystem::PromptUserForCommit(const FLevelInstanceEdit * InLevelInstanceEdit,bool & bOutDiscard,bool bForceCommit=false) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331842)

<a id="sym-1371956"></a>

## ULevelInstanceSubsystem::PromptUserForCommitPropertyOverrides

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 299 · prototype

```
bool ULevelInstanceSubsystem::PromptUserForCommitPropertyOverrides(const FPropertyOverrideEdit * InPropertyOverrideEdit,bool & bOutDiscard,bool bForceCommit=false) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331843)

<a id="sym-1371957"></a>

## ULevelInstanceSubsystem::GetLevelInstancePropertyOverrideEdit

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 301 · prototype

```
const FPropertyOverrideEdit * ULevelInstanceSubsystem::GetLevelInstancePropertyOverrideEdit(const ILevelInstanceInterface * LevelInstance) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1371958"></a>

## ULevelInstanceSubsystem::RegisterLoadedLevelStreamingPropertyOverride

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 302 · prototype

```
void ULevelInstanceSubsystem::RegisterLoadedLevelStreamingPropertyOverride(ULevelStreamingLevelInstanceEditorPropertyOverride * LevelStreaming)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331905)

<a id="sym-1371959"></a>

## ULevelInstanceSubsystem::UpdateLevelInstancesFromPropertyOverrideAsset

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 303 · prototype

```
void ULevelInstanceSubsystem::UpdateLevelInstancesFromPropertyOverrideAsset(const TSoftObjectPtr<ULevelInstancePropertyOverrideAsset> & PreviousAssetPath,ULevelInstancePropertyOverrideAsset * NewAsset)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331893)

<a id="sym-1371960"></a>

## ULevelInstanceSubsystem::ForEachLevelStreaming

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 305 · prototype

```
void ULevelInstanceSubsystem::ForEachLevelStreaming(TFunctionRef<bool (ULevelStreaming *)> Operation) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331756)

<a id="sym-1371961"></a>

## ULevelInstanceSubsystem::GetActorNameToSelectFromContext

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 307 · prototype

```
FString ULevelInstanceSubsystem::GetActorNameToSelectFromContext(const ILevelInstanceInterface * LevelInstance,const AActor * ContextActor,const FString & DefaultName=FString ()) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331757)

<a id="sym-1371962"></a>

## ULevelInstanceSubsystem::SelectActorFromActorName

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 308 · prototype

```
void ULevelInstanceSubsystem::SelectActorFromActorName(ILevelInstanceInterface * LevelInstance,const FString & ActorName) const
```

[Разбор связанной реализации](symbols-1332.md#sym-1331759)

<a id="sym-1371963"></a>

## ULevelInstanceSubsystem::FLevelsToRemoveScope::FLevelsToRemoveScope

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 312 · prototype

```
ULevelInstanceSubsystem::FLevelsToRemoveScope::FLevelsToRemoveScope(ULevelInstanceSubsystem * InOwner)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331820)

<a id="sym-1371964"></a>

## ULevelInstanceSubsystem::FLevelsToRemoveScope::~FLevelsToRemoveScope

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 313 · prototype

```
ULevelInstanceSubsystem::FLevelsToRemoveScope::~FLevelsToRemoveScope()
```

[Разбор связанной реализации](symbols-1332.md#sym-1331821)

<a id="sym-1371965"></a>

## ULevelInstanceSubsystem::FLevelsToRemoveScope::IsValid

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 314 · function

```
bool ULevelInstanceSubsystem::FLevelsToRemoveScope::IsValid() const
```

Возвращает результат применения оператора ! к bIsBeingDestroyed.

AST · строки 314–314

```
314 Возвращает !bIsBeingDestroyed
```

<a id="sym-1371966"></a>

## ULevelInstanceSubsystem::RemoveLevelsFromWorld

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceSubsystem.h, строка 322 · prototype

```
void ULevelInstanceSubsystem::RemoveLevelsFromWorld(const TArray<ULevel * > & Levels,bool bResetTrans=true)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331819)

<a id="sym-1371967"></a>

## FLevelInstanceID::FLevelInstanceID

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceTypes.h, строка 15 · function

```
FLevelInstanceID::FLevelInstanceID()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1371968"></a>

## FLevelInstanceID::FLevelInstanceID

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceTypes.h, строка 16 · prototype

```
FLevelInstanceID::FLevelInstanceID(class ULevelInstanceSubsystem * LevelInstanceSubsystem,class ILevelInstanceInterface * LevelInstance)
```

[Разбор связанной реализации](symbols-1332.md#sym-1331739)

<a id="sym-1371969"></a>

## GetTypeHash

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceTypes.h, строка 18 · function

```
uint32 GetTypeHash(const FLevelInstanceID & Key)
```

AST · строки 18–21

```
20 Возвращает ::GetTypeHash(Key.GetHash())
```

<a id="sym-1371970"></a>

## FLevelInstanceID::operator !=

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceTypes.h, строка 23 · function

```
bool FLevelInstanceID::operator !=(const FLevelInstanceID & Other) const
```

AST · строки 23–26

```
25 Возвращает !(*this == Other)
```

<a id="sym-1371971"></a>

## FLevelInstanceID::operator ==

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceTypes.h, строка 28 · function

```
bool FLevelInstanceID::operator ==(const FLevelInstanceID & Other) const
```

AST · строки 28–31

```
30 Возвращает Hash == Other.Hash && ContainerID == Other.ContainerID && ActorName == Other.ActorName && PackageShortName == Other.PackageShortName
```

<a id="sym-1371972"></a>

## FLevelInstanceID::IsValid

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceTypes.h, строка 33 · function

```
bool FLevelInstanceID::IsValid() const
```

AST · строки 33–33

```
33 Возвращает !ContainerID.IsMainContainer()
```

<a id="sym-1371973"></a>

## FLevelInstanceID::GetHash

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceTypes.h, строка 35 · function

```
uint64 FLevelInstanceID::GetHash() const
```

AST · строки 35–35

```
35 Возвращает Hash
```

<a id="sym-1371974"></a>

## FLevelInstanceID::GetContainerID

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceTypes.h, строка 37 · function

```
const FActorContainerID & FLevelInstanceID::GetContainerID() const
```

Границы Ctags · строки 37–37

```
37 Возвращает ContainerID
```

<a id="sym-1371975"></a>

## FNewLevelInstanceParams::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceTypes.h, строка 86 · prototype

```
FNewLevelInstanceParams::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1371976"></a>

## FNewLevelInstanceParams::HideCreationType

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceTypes.h, строка 126 · function

```
void FNewLevelInstanceParams::HideCreationType()
```

Выполняет присваивание bHideCreationType из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 126–126

```
126 Записывает в bHideCreationType значение true
```

<a id="sym-1371977"></a>

## FNewLevelInstanceParams::SetForceExternalActors

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceTypes.h, строка 127 · function

```
void FNewLevelInstanceParams::SetForceExternalActors(bool bInForceExternalActors)
```

Выполняет присваивание bForceExternalActors из bInForceExternalActors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–127

```
127 Записывает в bForceExternalActors значение bInForceExternalActors
```

<a id="sym-1371978"></a>

## FNewLevelInstanceParams::SetExternalActors

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceTypes.h, строка 128 · function

```
void FNewLevelInstanceParams::SetExternalActors(bool bInExternalActors)
```

Выполняет присваивание bExternalActors из bInExternalActors. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–128

```
128 Записывает в bExternalActors значение bInExternalActors
```

<a id="sym-1371979"></a>

## FNewLevelInstanceParams::UseExternalActors

Source/Runtime/Engine/Public/LevelInstance/LevelInstanceTypes.h, строка 129 · function

```
bool FNewLevelInstanceParams::UseExternalActors() const
```

AST · строки 129–129

```
129 Возвращает bForceExternalActors || bExternalActors
```

<a id="sym-1371980"></a>

## FLevelUtils::FindStreamingLevel

Source/Runtime/Engine/Public/LevelUtils.h, строка 26 · prototype

```
ULevelStreaming * FLevelUtils::FindStreamingLevel(const ULevel * Level)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332151)

Комментарий исходника

```
Returns the streaming level corresponding to the specified ULevel, or NULL if none exists.

@param		Level		The level to query.
@return					The level's streaming level, or NULL if none exists.
```

<a id="sym-1371981"></a>

## FLevelUtils::FindStreamingLevel

Source/Runtime/Engine/Public/LevelUtils.h, строка 35 · prototype

```
ULevelStreaming * FLevelUtils::FindStreamingLevel(UWorld * InWorld,const FName PackageName)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332152)

Комментарий исходника

```
Returns the streaming level by package FName, or NULL if none exists.

@param		InWorld			World to look in for the streaming level
@param		PackageFName	FName of the package containing the ULevel to query
@return						The level's streaming level, or NULL if none exists.
```

<a id="sym-1371982"></a>

## FLevelUtils::FindStreamingLevel

Source/Runtime/Engine/Public/LevelUtils.h, строка 44 · prototype

```
ULevelStreaming * FLevelUtils::FindStreamingLevel(UWorld * InWorld,const TCHAR * PackageName)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332153)

Комментарий исходника

```
Returns the streaming level by package name, or NULL if none exists.

@param		InWorld			World to look in for the streaming level
@param		PackageName		Name of the package containing the ULevel to query
@return						The level's streaming level, or NULL if none exists.
```

<a id="sym-1371983"></a>

## FLevelUtils::IsValidStreamingLevel

Source/Runtime/Engine/Public/LevelUtils.h, строка 54 · prototype

```
bool FLevelUtils::IsValidStreamingLevel(UWorld * InWorld,const TCHAR * InPackageName)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332154)

Комментарий исходника

```
Returns whether the given package is referenced by one of the world streaming levels or not.

@param		InWorld			World to look in for the streaming level
@param		InPackageName	Name of the package containing the ULevel to query
@return						True if the given package is referenced by one of
							the world streaming levels, else False.
```

<a id="sym-1371984"></a>

## FLevelUtils::IsServerStreamingLevelVisible

Source/Runtime/Engine/Public/LevelUtils.h, строка 64 · prototype

```
bool FLevelUtils::IsServerStreamingLevelVisible(UWorld * InWorld,const FName & InPackageName)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332158)

Комментарий исходника

```
Returns whether the given package is part of the world server visible streaming levels or not.

@param		InWorld			World to look in for the streaming level
@param		InPackageName	Name of the package containing the ULevel to query
@return						True if the given package is referenced by one of
							the world server visible streaming levels, else False.
```

<a id="sym-1371985"></a>

## FLevelUtils::GetServerVisibleStreamingLevel

Source/Runtime/Engine/Public/LevelUtils.h, строка 73 · prototype

```
ULevelStreaming * FLevelUtils::GetServerVisibleStreamingLevel(UWorld * InWorld,const FName & InPackageName)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332159)

Комментарий исходника

```
Returns the streaming level by package name if visible on server, or NULL if none exists.

@param		InWorld			World to look in for the streaming level
@param		PackageName		Name of the package containing the ULevel to query
@return						The level's streaming level if visible on server, or NULL if none exists.
```

<a id="sym-1371986"></a>

## FLevelUtils::SupportsMakingVisibleTransactionRequests

Source/Runtime/Engine/Public/LevelUtils.h, строка 76 · prototype

```
bool FLevelUtils::SupportsMakingVisibleTransactionRequests(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332156)

Комментарий исходника

```
Returns whether the world supports for a client to use "making visible" transaction requests to the server.
```

<a id="sym-1371987"></a>

## FLevelUtils::SupportsMakingInvisibleTransactionRequests

Source/Runtime/Engine/Public/LevelUtils.h, строка 79 · prototype

```
bool FLevelUtils::SupportsMakingInvisibleTransactionRequests(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332157)

Комментарий исходника

```
Returns whether the world supports for a client to use "making invisible" transaction requests to the server.
```

<a id="sym-1371988"></a>

## FLevelUtils::IsLevelLocked

Source/Runtime/Engine/Public/LevelUtils.h, строка 91 · prototype

```
bool FLevelUtils::IsLevelLocked(ULevel * Level)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332160)

Комментарий исходника

```
Returns true if the specified level is locked for edit, false otherwise.

@param	Level		The level to query.
@return				true if the level is locked, false otherwise.
```

<a id="sym-1371989"></a>

## FLevelUtils::IsLevelLocked

Source/Runtime/Engine/Public/LevelUtils.h, строка 92 · prototype

```
bool FLevelUtils::IsLevelLocked(AActor * Actor)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332161)

<a id="sym-1371990"></a>

## FLevelUtils::ToggleLevelLock

Source/Runtime/Engine/Public/LevelUtils.h, строка 99 · prototype

```
void FLevelUtils::ToggleLevelLock(ULevel * Level)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332162)

Комментарий исходника

```
Sets a level's edit lock.

@param	Level		The level to modify.
```

<a id="sym-1371991"></a>

## FLevelUtils::IsLevelLoaded

Source/Runtime/Engine/Public/LevelUtils.h, строка 111 · prototype

```
bool FLevelUtils::IsLevelLoaded(ULevel * Level)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332163)

Комментарий исходника

```
Returns true if the level is currently loaded in the editor, false otherwise.

@param	Level		The level to query.
@return				true if the level is loaded, false otherwise.
```

<a id="sym-1371992"></a>

## FLevelUtils::IsStreamingLevelVisibleInEditor

Source/Runtime/Engine/Public/LevelUtils.h, строка 123 · prototype

```
bool FLevelUtils::IsStreamingLevelVisibleInEditor(const ULevelStreaming * StreamingLevel)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332164)

<a id="sym-1371993"></a>

## FLevelUtils::IsLevelVisible

Source/Runtime/Engine/Public/LevelUtils.h, строка 131 · prototype

```
bool FLevelUtils::IsLevelVisible(const ULevel * Level)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332165)

Комментарий исходника

```
Returns true if the specified level is visible in the editor, false otherwise.

@param	Level		The level to query.
```

<a id="sym-1371994"></a>

## FLevelUtils::FApplyLevelTransformParams::FApplyLevelTransformParams

Source/Runtime/Engine/Public/LevelUtils.h, строка 136 · function

```
FLevelUtils::FApplyLevelTransformParams::FApplyLevelTransformParams(ULevel * InLevel,const FTransform & InLevelTransform)
```

AST · строки 136–140

```
137 Инициализирует — : Level(InLevel) , LevelTransform(InLevelTransform)
139 Пустое тело функции.
```

<a id="sym-1371995"></a>

## FLevelUtils::ApplyLevelTransform

Source/Runtime/Engine/Public/LevelUtils.h, строка 161 · prototype

```
void FLevelUtils::ApplyLevelTransform(const FApplyLevelTransformParams & TransformParams)
```

Комментарий исходника

```
Transforms the level to a new world space
```

<a id="sym-1371996"></a>

## FLevelUtils::ApplyPostEditMove

Source/Runtime/Engine/Public/LevelUtils.h, строка 172 · prototype

```
void FLevelUtils::ApplyPostEditMove(ULevel * Level)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332169)

Комментарий исходника

```
Calls PostEditMove on all the actors in the level

@param	Level		The level.
```

<a id="sym-1371997"></a>

## FLevelUtils::SetEditorTransform

Source/Runtime/Engine/Public/LevelUtils.h, строка 181 · prototype

```
void FLevelUtils::SetEditorTransform(ULevelStreaming * StreamingLevel,const FTransform & Transform,bool bDoPostEditMove=true)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332166)

Комментарий исходника

```
Sets a new LevelEditorTransform on a streaming level .

@param	StreamingLevel		The level.
@param	Transform			The new transform.
@param	bDoPostEditMove		Whether to call PostEditMove on actors after transforming
```

<a id="sym-1371998"></a>

## FLevelUtils::ApplyEditorTransform

Source/Runtime/Engine/Public/LevelUtils.h, строка 190 · prototype

```
void FLevelUtils::ApplyEditorTransform(const ULevelStreaming * StreamingLevel,bool bDoPostEditMove=true,AActor * Actor=nullptr)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332167)

Комментарий исходника

```
Apply the LevelEditorTransform on a level.

@param	StreamingLevel		The level.
@param   bDoPostEditMove		Whether to call PostEditMove on actors after transforming
@param	Actor				Optional actor on which to apply the transform instead of the full level.
```

<a id="sym-1371999"></a>

## FLevelUtils::RemoveEditorTransform

Source/Runtime/Engine/Public/LevelUtils.h, строка 199 · prototype

```
void FLevelUtils::RemoveEditorTransform(const ULevelStreaming * StreamingLevel,bool bDoPostEditMove=true,AActor * Actor=nullptr)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332168)

Комментарий исходника

```
Remove the LevelEditorTransform from a level.

@param	StreamingLevel		The level.
@param	bDoPostEditMove		Whether to call PostEditMove on actors after transforming
@param	Actor				Optional actor on which to apply the transform instead of the full level.
```

<a id="sym-1372000"></a>

## FLevelUtils::IsMovingLevel

Source/Runtime/Engine/Public/LevelUtils.h, строка 204 · prototype

```
bool FLevelUtils::IsMovingLevel()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332170)

Комментарий исходника

```
Returns true if we are moving a level
```

