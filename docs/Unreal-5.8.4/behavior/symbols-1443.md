# Записи 1442001–1443000

[По модулям](README.md) · [Предыдущий том](symbols-1442.md) · [Следующий том](symbols-1444.md)

<a id="sym-1442001"></a>

## IImageWrapperModule::GetDefaultOutputFormat

Source/Runtime/ImageWrapper/Public/IImageWrapperModule.h, строка 120 · prototype

```
EImageFormat IImageWrapperModule::GetDefaultOutputFormat(ERawImageFormat::Type RawFormat)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442002"></a>

## IImageWrapperModule::ConvertRGBFormat

Source/Runtime/ImageWrapper/Public/IImageWrapperModule.h, строка 127 · prototype

```
ERawImageFormat::Type IImageWrapperModule::ConvertRGBFormat(ERGBFormat Format,int BitDepth,bool * bIsExactMatch=nullptr)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442003"></a>

## IImageWrapperModule::ConvertRawImageFormat

Source/Runtime/ImageWrapper/Public/IImageWrapperModule.h, строка 133 · prototype

```
void IImageWrapperModule::ConvertRawImageFormat(ERawImageFormat::Type RawFormat,ERGBFormat & OutFormat,int & OutBitDepth)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442004"></a>

## IImageWrapperModule::~IImageWrapperModule

Source/Runtime/ImageWrapper/Public/IImageWrapperModule.h, строка 138 · prototype

```
IImageWrapperModule::~IImageWrapperModule()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442005"></a>

## ImageWrapperHelper::GetFormatExtension

Source/Runtime/ImageWrapper/Public/ImageWrapperHelper.h, строка 14 · prototype

```
FStringView ImageWrapperHelper::GetFormatExtension(EImageFormat InImageFormat,bool bIncludeDot=false)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441900)

Комментарий исходника

```
deprecated, use IImageWrapperModule::GetExtension() instead
```

<a id="sym-1442006"></a>

## ImageWrapperHelper::GetImageFormat

Source/Runtime/ImageWrapper/Public/ImageWrapperHelper.h, строка 17 · prototype

```
EImageFormat ImageWrapperHelper::GetImageFormat(FStringView StringExtention)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441901)

Комментарий исходника

```
deprecated, use IImageWrapperModule::GetImageFormatFromExtension instead
```

<a id="sym-1442007"></a>

## ImageWrapperHelper::GetImageFilesFilterString

Source/Runtime/ImageWrapper/Public/ImageWrapperHelper.h, строка 19 · prototype

```
const FStringView ImageWrapperHelper::GetImageFilesFilterString(bool bIncludeAllFiles)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441902)

<a id="sym-1442008"></a>

## operator <<

Source/Runtime/ImageWrapper/Public/TgaImageSupport.h, строка 25 · function

```
FArchive & operator <<(FArchive & Ar,FTGAFileHeader & H)
```

Границы Ctags · строки 25–32

```
27 Операция — Ar << H.IdFieldLength << H.ColorMapType << H.ImageTypeCode
28 Операция — Ar << H.ColorMapOrigin << H.ColorMapLength << H.ColorMapEntrySize
29 Операция — Ar << H.XOrigin << H.YOrigin << H.Width << H.Height << H.BitsPerPixel
30 Операция — Ar << H.ImageDescriptor
31 Возвращает Ar
```

<a id="sym-1442009"></a>

## DecompressTGA_helper

Source/Runtime/ImageWrapper/Public/TgaImageSupport.h, строка 40 · prototype

```
bool DecompressTGA_helper(const FTGAFileHeader * TGA,const int64 TGABufferLength,uint32 * TextureData,const int64 TextureDataSize)
```

[Разбор связанной реализации](symbols-1442.md#sym-1441932)

Комментарий исходника

```
This helper allows to decompress TGA data in a pre-allocated memory block.
The pixel format is necessarily PF_A8R8G8B8.
```

<a id="sym-1442010"></a>

## ImageFormatFromDesired

Source/Runtime/ImageWriteQueue/Private/ImageWriteBlueprintLibrary.cpp, строка 16 · function

```
EImageFormat ImageFormatFromDesired(EDesiredImageFormat In)
```

AST · строки 16–27

```
18 Выбор ветви — switch (In)
20   Ветка EDesiredImageFormat::PNG
20     Возвращает EImageFormat::PNG
21   Ветка EDesiredImageFormat::JPG
21     Возвращает EImageFormat::JPEG
22   Ветка EDesiredImageFormat::BMP
22     Возвращает EImageFormat::BMP
23   Ветка EDesiredImageFormat::EXR
23     Возвращает EImageFormat::EXR
26 Возвращает EImageFormat::BMP
```

<a id="sym-1442011"></a>

## UImageWriteBlueprintLibrary::ResolvePixelData

Source/Runtime/ImageWriteQueue/Private/ImageWriteBlueprintLibrary.cpp, строка 30 · function

```
bool UImageWriteBlueprintLibrary::ResolvePixelData(UTexture * InTexture,const FOnPixelsReady & OnPixelsReady)
```

AST · строки 30–141

```
32 Если (!InTexture)
34   Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid texture supplied."), ELogVerbosity::Error)
35   Возвращает false
38 Объявляет — EPixelFormat Format = PF_Unknown;
40 Если (UTextureRenderTarget2D* RT2D = Cast<UTextureRenderTarget2D>(InTexture))
42   Записывает в Format значение RT2D->GetFormat()
44 Иначе
44   Если (UTexture2D* Texture2D = Cast<UTexture2D>(InTexture))
46     Записывает в Format значение Texture2D->GetPixelFormat()
49 Выбор ветви — switch (Format)
51   Ветка default
52     Вызывает FFrame::KismetExecutionMessage(TEXT("Unsupported texture format."), ELogVerbosity::Error)
53     Возвращает false
55   Ветка PF_FloatRGBA
56   Ветка PF_A32B32G32R32F
57   Ветка PF_R8G8B8A8
58   Ветка PF_B8G8R8A8
59     Выходит из ближайшего цикла или switch — break;
62 Объявляет — FTextureResource* TextureResource = InTexture->GetResource();
63 Вызывает ENQUEUE_RENDER_COMMAND(ResolvePixelData)( [TextureResource, OnPixelsReady](FRHICommandListImmediate& RHICmdList) { FTextureRHIRef Texture2D = TextureResource->TextureRHI ? TextureResource->TextureRHI->GetTexture2D() : nullptr; if (!Texture2D) { OnPixelsReady(nullptr); return; } FIntRect SourceRect(0, 0, Texture2D->GetDesc().Extent.X, Texture2D->GetDesc().Extent.Y); switch (Texture2D->GetFormat()) { case PF_FloatRGBA: { TArray<FFloat16Color> RawPixels; RawPixels.SetNum(SourceRect.Width() * SourceRect.Height()); RHICmdList.ReadSurfaceFloatData(Texture2D, SourceRect, RawPixels, (ECubeFace)0, 0, 0); TUniquePtr<TImagePixelData<FFloat16Color>> PixelData = MakeUnique<TImagePixelData<FFloat16Color>>(SourceRect.Size(), TArray64<FFloat16Color>(MoveTemp(RawPixels))); if (PixelData->IsDataWellFormed()) { OnPixelsReady(MoveTemp(PixelData)); return; } break; } case PF_A32B32G32R32F: { FReadSurfaceDataFlags ReadDataFlags(RCM_MinMax); ReadDataFlags.SetLinearToGamma(false); TArray<FLinearColor> RawPixels; RawPixels.SetNum(SourceRect.Width() * SourceRect.Height()); RHICmdList.ReadSurfaceData(Texture2D, SourceRect, RawPixels, ReadDataFlags); TUniquePtr<TImagePixelData<FLinearColor>> PixelData = MakeUnique<TImagePixelData<FLinearColor>>(SourceRect.Size(), TArray64<FLinearColor>(MoveTemp(RawPixels))); if (PixelData->IsDataWellFormed()) { OnPixelsReady(MoveTemp(PixelData)); return; } break; } case PF_R8G8B8A8: case PF_B8G8R8A8: { FReadSurfaceDataFlags ReadDataFlags; ReadDataFlags.SetLinearToGamma(false); TArray<FColor> RawPixels; RawPixels.SetNum(SourceRect.Width() * SourceRect.Height()); RHICmdList.ReadSurfaceData(Texture2D, SourceRect, RawPixels, ReadDataFlags); TUniquePtr<TImagePixelData<FColor>> PixelData = MakeUnique<TImagePixelData<FColor>>(SourceRect.Size(), TArray64<FColor>(MoveTemp(RawPixels))); if (PixelData->IsDataWellFormed()) { OnPixelsReady(MoveTemp(PixelData)); return; } break; } default: break; } OnPixelsReady(nullptr); } )
140 Возвращает true
```

<a id="sym-1442012"></a>

## UImageWriteBlueprintLibrary::ResolvePixelData::__anon959b738d0102

Source/Runtime/ImageWriteQueue/Private/ImageWriteBlueprintLibrary.cpp, строка 65 · function

```
UImageWriteBlueprintLibrary::ResolvePixelData::__anon959b738d0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 65–137

```
64 Захват лямбды — [TextureResource, OnPixelsReady]
66 Объявляет — FTextureRHIRef Texture2D = TextureResource->TextureRHI ? TextureResource->TextureRHI->GetTexture2D() : nullptr;
67 Если (!Texture2D)
69   Вызывает OnPixelsReady(nullptr)
70   Завершает вызов без значения
73 Объявляет — FIntRect SourceRect(0, 0, Texture2D->GetDesc().Extent.X, Texture2D->GetDesc().Extent.Y);
74 Выбор ветви — switch (Texture2D->GetFormat())
76   Ветка PF_FloatRGBA
78     Объявляет — TArray<FFloat16Color> RawPixels;
79     Вызывает RawPixels.SetNum(SourceRect.Width() * SourceRect.Height())
80     Вызывает RHICmdList.ReadSurfaceFloatData(Texture2D, SourceRect, RawPixels, (ECubeFace)0, 0, 0)
82     Объявляет — TUniquePtr<TImagePixelData<FFloat16Color>> PixelData = MakeUnique<TImagePixelData<FFloat16Color>>(SourceRect.Size(), TArray64<FFloat16Color>(MoveTemp(RawPixels)));
84     Если (PixelData->IsDataWellFormed())
86       Вызывает OnPixelsReady(MoveTemp(PixelData))
87       Завершает вызов без значения
90     Выходит из ближайшего цикла или switch — break;
93   Ветка PF_A32B32G32R32F
95     Объявляет — FReadSurfaceDataFlags ReadDataFlags(RCM_MinMax);
96     Вызывает ReadDataFlags.SetLinearToGamma(false)
99     Объявляет — TArray<FLinearColor> RawPixels;
100     Вызывает RawPixels.SetNum(SourceRect.Width() * SourceRect.Height())
101     Вызывает RHICmdList.ReadSurfaceData(Texture2D, SourceRect, RawPixels, ReadDataFlags)
102     Объявляет — TUniquePtr<TImagePixelData<FLinearColor>> PixelData = MakeUnique<TImagePixelData<FLinearColor>>(SourceRect.Size(), TArray64<FLinearColor>(MoveTemp(RawPixels)));
103     Если (PixelData->IsDataWellFormed())
105       Вызывает OnPixelsReady(MoveTemp(PixelData))
106       Завершает вызов без значения
109     Выходит из ближайшего цикла или switch — break;
112   Ветка PF_R8G8B8A8
113   Ветка PF_B8G8R8A8
115     Объявляет — FReadSurfaceDataFlags ReadDataFlags;
116     Вызывает ReadDataFlags.SetLinearToGamma(false)
118     Объявляет — TArray<FColor> RawPixels;
119     Вызывает RawPixels.SetNum(SourceRect.Width() * SourceRect.Height())
120     Вызывает RHICmdList.ReadSurfaceData(Texture2D, SourceRect, RawPixels, ReadDataFlags)
122     Объявляет — TUniquePtr<TImagePixelData<FColor>> PixelData = MakeUnique<TImagePixelData<FColor>>(SourceRect.Size(), TArray64<FColor>(MoveTemp(RawPixels)));
123     Если (PixelData->IsDataWellFormed())
125       Вызывает OnPixelsReady(MoveTemp(PixelData))
126       Завершает вызов без значения
129     Выходит из ближайшего цикла или switch — break;
132   Ветка default
133     Выходит из ближайшего цикла или switch — break;
136 Вызывает OnPixelsReady(nullptr)
```

<a id="sym-1442013"></a>

## UImageWriteBlueprintLibrary::ExportToDisk

Source/Runtime/ImageWriteQueue/Private/ImageWriteBlueprintLibrary.cpp, строка 144 · function

```
void UImageWriteBlueprintLibrary::ExportToDisk(UTexture * InTexture,const FString & InFilename,const FImageWriteOptions & InOptions)
```

AST · строки 144–275

```
153 Объявляет — TFunction<void(bool)> OnCompleteWrapper = [NativeCB = InOptions.NativeOnComplete, DynamicCB = InOptions.OnComplete](bool bSuccess) { if (NativeCB) { NativeCB(bSuccess); } DynamicCB.ExecuteIfBound(bSuccess); };
164 Если (!InTexture || !InTexture->GetResource() || !InTexture->GetResource()->TextureRHI)
166   Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid texture supplied."), ELogVerbosity::Error)
167   Вызывает AsyncTask(ENamedThreads::GameThread, [OnCompleteWrapper] { OnCompleteWrapper(false); })
168   Завершает вызов без значения
171 Объявляет — FTextureRHIRef Texture2D = InTexture->GetResource()->TextureRHI->GetTexture2D();
172 Если (!Texture2D)
174   Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid texture supplied."), ELogVerbosity::Error)
175   Вызывает AsyncTask(ENamedThreads::GameThread, [OnCompleteWrapper] { OnCompleteWrapper(false); })
176   Завершает вызов без значения
179 Выбор ветви — switch (Texture2D->GetFormat())
181   Ветка default
182     Вызывает FFrame::KismetExecutionMessage(TEXT("Unsupported texture format."), ELogVerbosity::Error)
183     Вызывает AsyncTask(ENamedThreads::GameThread, [OnCompleteWrapper] { OnCompleteWrapper(false); })
184     Завершает вызов без значения
186   Ветка PF_FloatRGBA
187   Ветка PF_A32B32G32R32F
188     Если (InOptions.Format != EDesiredImageFormat::EXR)
190       Вызывает FFrame::KismetExecutionMessage(TEXT("Only EXR export is currently supported for PF_FloatRGBA and PF_A32B32G32R32F formats."), ELogVerbosity::Error)
191       Вызывает AsyncTask(ENamedThreads::GameThread, [OnCompleteWrapper] { OnCompleteWrapper(false); })
192       Завершает вызов без значения
194     Выходит из ближайшего цикла или switch — break;
196   Ветка PF_R8G8B8A8
197   Ветка PF_B8G8R8A8
198     Выходит из ближайшего цикла или switch — break;
201 Операция — struct FCommandParameters { FCommandParameters() { ImageWriteQueue = &FModuleManager::Get().LoadModuleChecked<IImageWriteQueueModule>("ImageWriteQueue").GetWriteQueue(); } /** The filename to export to */ FString Filename; /** The image format to write as */ EDesiredImageFormat Format; /** A compression quality to use for the image (EImageCompressionQuality for EXRs, or a value between 0 and 100) */ int32 CompressionQuality; /** true to overwrite the file if it already exists, false otherwise */ bool bOverwriteFile; /** true for async, false to block until the file has been written out (will block both the render thread and the main thread until the render target has been fully exported) */ bool bAsync; /** Called when the image write task has completed */ TFunction<void(bool)> OnComplete; /** The image write queue to use for exporting the image */ IImageWriteQueue* ImageWriteQueue; /** A shared promise that will be set when the image task has been dispatched */ TSharedPtr<TPromise<void>, ESPMode::ThreadSafe> SharedPromise; }
228 Объявляет — FCommandParameters Params;
229 Записывает в Params.Filename значение InFilename
230 Записывает в Params.OnComplete значение MoveTemp(OnCompleteWrapper)
231 Записывает в Params.Format значение InOptions.Format
232 Записывает в Params.CompressionQuality значение InOptions.CompressionQuality
233 Записывает в Params.bOverwriteFile значение InOptions.bOverwriteFile
234 Записывает в Params.bAsync значение InOptions.bAsync
235 Если (!Params.bAsync)
237   Записывает в Params.SharedPromise значение MakeShared<TPromise<void>, ESPMode::ThreadSafe>()
240 Объявляет — auto ProcessPixels = [Params](TUniquePtr<FImagePixelData>&& PixelData) { TFuture<bool> DispatchedTask; if (PixelData.IsValid()) { TUniquePtr<FImageWriteTask> ImageTask = MakeUnique<FImageWriteTask>(); ImageTask->PixelData = MoveTemp(PixelData); ImageTask->Format = ImageFormatFromDesired(Params.Format); ImageTask->OnCompleted = Params.OnComplete; ImageTask->Filename = Params.Filename; ImageTask->bOverwriteFile = Params.bOverwriteFile; ImageTask->CompressionQuality = Params.CompressionQuality; DispatchedTask = Params.ImageWriteQueue->Enqueue(MoveTemp(ImageTask)); } // Wait for the task to finish if we're sync if (!Params.bAsync) { // If not async, wait for the dispatched task to complete, then set the outer promise so the calling thread can return the result if (DispatchedTask.IsValid()) { DispatchedTask.Wait(); } Params.SharedPromise->SetValue(); } };
271 Если (ResolvePixelData(InTexture, ProcessPixels) && !InOptions.bAsync)
273   Вызывает Params.SharedPromise->GetFuture().Wait()
```

<a id="sym-1442014"></a>

## UImageWriteBlueprintLibrary::ExportToDisk::__anon959b738d0202

Source/Runtime/ImageWriteQueue/Private/ImageWriteBlueprintLibrary.cpp, строка 154 · function

```
UImageWriteBlueprintLibrary::ExportToDisk::__anon959b738d0202(bool bSuccess)
```

Лямбда AST · строки 154–160

```
153 Захват лямбды — [NativeCB = InOptions.NativeOnComplete, DynamicCB = InOptions.OnComplete]
155 Если (NativeCB)
157   Вызывает NativeCB(bSuccess)
159 Вызывает DynamicCB.ExecuteIfBound(bSuccess)
```

<a id="sym-1442015"></a>

## UImageWriteBlueprintLibrary::ExportToDisk::__anon959b738d0302

Source/Runtime/ImageWriteQueue/Private/ImageWriteBlueprintLibrary.cpp, строка 167 · function

```
UImageWriteBlueprintLibrary::ExportToDisk::__anon959b738d0302
```

Лямбда AST · строки 167–167

```
167 Захват лямбды — [OnCompleteWrapper]
167 Вызывает OnCompleteWrapper(false)
```

<a id="sym-1442016"></a>

## UImageWriteBlueprintLibrary::ExportToDisk::__anon959b738d0402

Source/Runtime/ImageWriteQueue/Private/ImageWriteBlueprintLibrary.cpp, строка 175 · function

```
UImageWriteBlueprintLibrary::ExportToDisk::__anon959b738d0402
```

Лямбда AST · строки 175–175

```
175 Захват лямбды — [OnCompleteWrapper]
175 Вызывает OnCompleteWrapper(false)
```

<a id="sym-1442017"></a>

## UImageWriteBlueprintLibrary::ExportToDisk::__anon959b738d0502

Source/Runtime/ImageWriteQueue/Private/ImageWriteBlueprintLibrary.cpp, строка 183 · function

```
UImageWriteBlueprintLibrary::ExportToDisk::__anon959b738d0502
```

Лямбда AST · строки 183–183

```
183 Захват лямбды — [OnCompleteWrapper]
183 Вызывает OnCompleteWrapper(false)
```

<a id="sym-1442018"></a>

## UImageWriteBlueprintLibrary::ExportToDisk::__anon959b738d0602

Source/Runtime/ImageWriteQueue/Private/ImageWriteBlueprintLibrary.cpp, строка 191 · function

```
UImageWriteBlueprintLibrary::ExportToDisk::__anon959b738d0602
```

Лямбда AST · строки 191–191

```
191 Захват лямбды — [OnCompleteWrapper]
191 Вызывает OnCompleteWrapper(false)
```

<a id="sym-1442019"></a>

## UImageWriteBlueprintLibrary::ExportToDisk::FCommandParameters::FCommandParameters

Source/Runtime/ImageWriteQueue/Private/ImageWriteBlueprintLibrary.cpp, строка 203 · function

```
UImageWriteBlueprintLibrary::ExportToDisk::FCommandParameters::FCommandParameters()
```

AST · строки 203–206

```
205 Записывает в ImageWriteQueue значение &FModuleManager::Get().LoadModuleChecked<IImageWriteQueueModule>("ImageWriteQueue").GetWriteQueue()
```

<a id="sym-1442020"></a>

## UImageWriteBlueprintLibrary::ExportToDisk::__anon959b738d0702

Source/Runtime/ImageWriteQueue/Private/ImageWriteBlueprintLibrary.cpp, строка 241 · function

```
UImageWriteBlueprintLibrary::ExportToDisk::__anon959b738d0702(TUniquePtr<FImagePixelData>&& PixelData)
```

Лямбда AST · строки 241–269

```
240 Захват лямбды — [Params]
242 Объявляет — TFuture<bool> DispatchedTask;
244 Если (PixelData.IsValid())
246   Объявляет — TUniquePtr<FImageWriteTask> ImageTask = MakeUnique<FImageWriteTask>();
248   Записывает в ImageTask->PixelData значение MoveTemp(PixelData)
249   Записывает в ImageTask->Format значение ImageFormatFromDesired(Params.Format)
250   Записывает в ImageTask->OnCompleted значение Params.OnComplete
251   Записывает в ImageTask->Filename значение Params.Filename
252   Записывает в ImageTask->bOverwriteFile значение Params.bOverwriteFile
253   Записывает в ImageTask->CompressionQuality значение Params.CompressionQuality
255   Записывает в DispatchedTask значение Params.ImageWriteQueue->Enqueue(MoveTemp(ImageTask))
259 Если (!Params.bAsync)
262   Если (DispatchedTask.IsValid())
264     Вызывает DispatchedTask.Wait()
267   Вызывает Params.SharedPromise->SetValue()
```

<a id="sym-1442021"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogImageWriteQueue)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1442022"></a>

## FImageWriteFence::FImageWriteFence

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 36 · function

```
FImageWriteFence::FImageWriteFence(uint32 InID,uint32 InCount,TPromise<void> && InCompleted,TFunction<void ()> InOnCompleted)
```

AST · строки 36–42

```
37 Инициализирует — : ID(InID) , Count(InCount) , Completed(MoveTemp(InCompleted)) , OnCompleted(MoveTemp(InOnCompleted))
41 Пустое тело функции.
```

<a id="sym-1442023"></a>

## FImageWriteFence::FImageWriteFence

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 44 · prototype

```
FImageWriteFence::FImageWriteFence(FImageWriteFence &&)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442024"></a>

## FImageWriteFence::FImageWriteFence

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 45 · prototype

```
FImageWriteFence::FImageWriteFence(const FImageWriteFence &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1442025"></a>

## FImageWriteFence::operator =

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 47 · prototype

```
FImageWriteFence & FImageWriteFence::operator =(FImageWriteFence &&)
```

Явное объявление · строки 47–47

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1442026"></a>

## FImageWriteFence::operator =

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 48 · prototype

```
FImageWriteFence & FImageWriteFence::operator =(const FImageWriteFence &)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1442027"></a>

## FImageWriteQueue::FImageWriteQueue

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 68 · prototype

```
FImageWriteQueue::FImageWriteQueue()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442041)

<a id="sym-1442028"></a>

## FImageWriteQueue::~FImageWriteQueue

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 69 · prototype

```
FImageWriteQueue::~FImageWriteQueue()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442042)

<a id="sym-1442029"></a>

## FImageWriteQueue::Enqueue

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 74 · prototype

```
TFuture<bool> FImageWriteQueue::Enqueue(TUniquePtr<IImageWriteTaskBase> && InTask,bool bBlockIfAtCapacity=true)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442052)

Комментарий исходника

```
~ Begin IImageWriteQueue interface
```

<a id="sym-1442030"></a>

## FImageWriteQueue::CreateFence

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 75 · prototype

```
TFuture<void> FImageWriteQueue::CreateFence(const TFunction<void ()> & InOnFenceReached=TFunction<void ()> ())
```

[Разбор связанной реализации](symbols-1443.md#sym-1442050)

<a id="sym-1442031"></a>

## FImageWriteQueue::GetNumPendingTasks

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 76 · prototype

```
int32 FImageWriteQueue::GetNumPendingTasks() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442049)

<a id="sym-1442032"></a>

## FImageWriteQueue::OnTaskCompleted

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 86 · prototype

```
void FImageWriteQueue::OnTaskCompleted(uint32 FenceID)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442047)

Комментарий исходника

```
(thread-safe) Called from a task when it has been completed.

@param FenceID      The fence ID that the task was created under
```

<a id="sym-1442033"></a>

## FImageWriteQueue::BeginShutdown

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 92 · prototype

```
void FImageWriteQueue::BeginShutdown()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442048)

Комментарий исходника

```
(thread-safe) Called from the module when this queue should start shutting down.
Prevents any susequent tasks from being enqueued
```

<a id="sym-1442034"></a>

## FImageWriteQueue::OnCVarsChanged

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 99 · prototype

```
void FImageWriteQueue::OnCVarsChanged()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442043)

Комментарий исходника

```
Called when any cvar in the engine is changed. Causes a recreation of the thread pool if necessary.
```

<a id="sym-1442035"></a>

## FImageWriteQueue::RecreateThreadPool

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 104 · prototype

```
void FImageWriteQueue::RecreateThreadPool()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442044)

Комментарий исходника

```
Ensure that the thread pool is set up with the correct number of pooled threads
```

<a id="sym-1442036"></a>

## FImageWriteQueue::DecrementFence

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 111 · prototype

```
void FImageWriteQueue::DecrementFence(uint32 FenceID)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442045)

Комментарий исходника

```
(thread-safe) Decrement the number of tasks pending for any fence ID that is >= the fence specified

@param FenceID      The fence ID to decrement
```

<a id="sym-1442037"></a>

## FQueuedImageWrite::FQueuedImageWrite

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 156 · function

```
FQueuedImageWrite::FQueuedImageWrite(uint32 InFenceID,FImageWriteQueue * InOwner,TUniquePtr<IImageWriteTaskBase> && InTask,TPromise<bool> && InPromise)
```

AST · строки 156–161

```
157 Инициализирует — : FenceID(InFenceID) , Owner(InOwner) , Task(MoveTemp(InTask)) , Promise(MoveTemp(InPromise))
161 Пустое тело функции.
```

<a id="sym-1442038"></a>

## FQueuedImageWrite::RunTaskOnCurrentThread

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 164 · function

```
void FQueuedImageWrite::RunTaskOnCurrentThread()
```

AST · строки 164–174

```
167 Объявляет — bool bSuccess = Task->RunTask();
169 Вызывает Promise.SetValue(bSuccess)
172 Вызывает Owner->OnTaskCompleted(FenceID)
173 Операция — delete this
```

<a id="sym-1442039"></a>

## FQueuedImageWrite::DoThreadedWork

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 179 · function

```
void FQueuedImageWrite::DoThreadedWork()
```

Передаёт управление RunTaskOnCurrentThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает RunTaskOnCurrentThread()
```

<a id="sym-1442040"></a>

## FQueuedImageWrite::Abandon

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 184 · function

```
void FQueuedImageWrite::Abandon()
```

AST · строки 184–191

```
186 Вызывает Promise.SetValue(false)
189 Вызывает Owner->OnTaskCompleted(FenceID)
190 Операция — delete this
```

<a id="sym-1442041"></a>

## FImageWriteQueue::FImageWriteQueue

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 204 · function

```
FImageWriteQueue::FImageWriteQueue()
```

AST · строки 204–222

```
205 Инициализирует — : NumPendingTasks(0) , bOwnedThreadPool(false) , ThreadPool(nullptr) , CurrentFenceID(0) , CurrentFenceCount(0) , bPendingShutdown(false)
213 Вызывает FModuleManager::Get().LoadModuleChecked<IImageWrapperModule>("ImageWrapper")
216 Объявляет — bool bManualResetEvent = false;
217 Записывает в OnTaskCompletedEvent значение FPlatformProcess::GetSynchEventFromPool(bManualResetEvent)
220 Записывает в CVarSinkHandle значение IConsoleManager::Get().RegisterConsoleVariableSink_Handle(FConsoleCommandDelegate::CreateRaw(this, &FImageWriteQueue::OnCVarsChanged))
221 Вызывает OnCVarsChanged()
```

<a id="sym-1442042"></a>

## FImageWriteQueue::~FImageWriteQueue

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 224 · function

```
FImageWriteQueue::~FImageWriteQueue()
```

AST · строки 224–236

```
226 Вызывает check(bPendingShutdown && NumPendingTasks == 0)
227 Вызывает FPlatformProcess::ReturnSynchEventToPool(OnTaskCompletedEvent)
229 Вызывает IConsoleManager::Get().UnregisterConsoleVariableSink_Handle(CVarSinkHandle)
231 Если (bOwnedThreadPool)
233   Вызывает ThreadPool->Destroy()
234   Операция — delete ThreadPool
```

<a id="sym-1442043"></a>

## FImageWriteQueue::OnCVarsChanged

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 238 · function

```
void FImageWriteQueue::OnCVarsChanged()
```

AST · строки 238–243

```
240 Вызывает RecreateThreadPool()
241 Объявляет — const int32 ConfiguredMaxQueueSize = CVarImageWriteQueueMaxQueueSize.GetValueOnAnyThread();
242 Записывает в MaxQueueSize значение ConfiguredMaxQueueSize == -1 ? (ThreadPool ? ThreadPool->GetNumThreads() * 4 : 16) : ConfiguredMaxQueueSize
```

<a id="sym-1442044"></a>

## FImageWriteQueue::RecreateThreadPool

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 245 · function

```
void FImageWriteQueue::RecreateThreadPool()
```

AST · строки 245–302

```
247 Если (!FPlatformProcess::SupportsMultithreading())
249   Завершает вызов без значения
253 Объявляет — FScopeLock ScopeLock(&ThreadPoolMutex);
255 Ветка препроцессора — #if UE_IWQ_USE_GIOTHREADPOOL
257   Объявляет — const int32 MaxConcurrency = GIOThreadPool->GetNumThreads();
258   Ветка препроцессора — #else
259     Объявляет — const int32 ConfiguredMaxConcurrency = CVarImageWriteQueueMaxConcurrency.GetValueOnAnyThread();
260     Объявляет — const int32 MaxConcurrency = ConfiguredMaxConcurrency == -1 ? FPlatformMisc::NumberOfCores() : ConfiguredMaxConcurrency;
263 Если (ThreadPool && MaxConcurrency != ThreadPool->GetNumThreads())
265   Вызывает CreateFence().Wait()
267   Если (bOwnedThreadPool)
269     Вызывает ThreadPool->Destroy()
270     Операция — delete ThreadPool
271     Записывает в ThreadPool значение nullptr
273   Иначе
275     Вызывает check(ThreadPool == GIOThreadPool)
276     Записывает в ThreadPool значение nullptr
280 Если (!ThreadPool)
282   Если (MaxConcurrency == GIOThreadPool->GetNumThreads())
285     Записывает в bOwnedThreadPool значение false
286     Записывает в ThreadPool значение GIOThreadPool
288   Иначе
288     Если (GThreadPool)
291       Записывает в bOwnedThreadPool значение true
292       Записывает в ThreadPool значение new FQueuedThreadPoolWrapper(GThreadPool, MaxConcurrency)
294     Иначе
297       Записывает в bOwnedThreadPool значение true
298       Записывает в ThreadPool значение FQueuedThreadPool::Allocate()
299       Вызывает verify(ThreadPool->Create(MaxConcurrency, 5 * 1024))
```

<a id="sym-1442045"></a>

## FImageWriteQueue::DecrementFence

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 304 · function

```
void FImageWriteQueue::DecrementFence(uint32 FenceID)
```

AST · строки 304–360

```
306 Объявляет — FScopeLock FenceLock(&FenceMutex);
309 Если (FenceID == CurrentFenceID)
311   Операция — --CurrentFenceCount
312   Завершает вызов без значения
315 Объявляет — int32 LastCompletedFenceIndex = -1;
320 Цикл — for (int32 Index = 0; Index < PendingFences.Num(); ++Index)
322   Объявляет — FImageWriteFence& Fence = PendingFences[Index];
325   Если (Fence.ID > FenceID && Fence.Count > 0)
327     Выходит из ближайшего цикла или switch — break;
331   Если (Fence.ID == FenceID)
333     Операция — --Fence.Count
337   Если (Index == LastCompletedFenceIndex + 1 && Fence.Count == 0)
339     Операция — ++LastCompletedFenceIndex
344 Если (LastCompletedFenceIndex >= 0)
346   Цикл — for (int32 Index = 0; Index <= LastCompletedFenceIndex; ++Index)
348     Объявляет — FImageWriteFence& Fence = PendingFences[Index];
349     Вызывает check(Fence.Count == 0)
351     Вызывает Fence.Completed.SetValue()
352     Если (Fence.OnCompleted)
354       Вызывает AsyncTask(ENamedThreads::GameThread, [LocalOnCompleted = MoveTemp(Fence.OnCompleted)] { LocalOnCompleted(); })
358   Вызывает PendingFences.RemoveAt(0, LastCompletedFenceIndex+1, EAllowShrinking::No)
```

<a id="sym-1442046"></a>

## FImageWriteQueue::DecrementFence::__anona03732a80102

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 354 · function

```
FImageWriteQueue::DecrementFence::__anona03732a80102
```

Лямбда AST · строки 354–354

```
354 Захват лямбды — [LocalOnCompleted = MoveTemp(Fence.OnCompleted)]
354 Вызывает LocalOnCompleted()
```

<a id="sym-1442047"></a>

## FImageWriteQueue::OnTaskCompleted

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 362 · function

```
void FImageWriteQueue::OnTaskCompleted(uint32 FenceID)
```

AST · строки 362–368

```
364 Вызывает DecrementFence(FenceID)
366 Операция — --NumPendingTasks
367 Вызывает OnTaskCompletedEvent->Trigger()
```

<a id="sym-1442048"></a>

## FImageWriteQueue::BeginShutdown

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 370 · function

```
void FImageWriteQueue::BeginShutdown()
```

AST · строки 370–375

```
372 Записывает в bPendingShutdown значение true
374 Вызывает CreateFence().Wait()
```

<a id="sym-1442049"></a>

## FImageWriteQueue::GetNumPendingTasks

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 377 · function

```
int32 FImageWriteQueue::GetNumPendingTasks() const
```

AST · строки 377–380

```
379 Возвращает NumPendingTasks
```

<a id="sym-1442050"></a>

## FImageWriteQueue::CreateFence

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 382 · function

```
TFuture<void> FImageWriteQueue::CreateFence(const TFunction<void ()> & InOnFenceReached)
```

AST · строки 382–408

```
384 Объявляет — TPromise<void> Promise;
385 Объявляет — TFuture<void> Future = Promise.GetFuture();
387 Объявляет — FScopeLock FenceLock(&FenceMutex);
388 Если (PendingFences.Num() == 0 && CurrentFenceCount == 0)
391   Вызывает Promise.SetValue()
392   Если (InOnFenceReached)
394     Вызывает AsyncTask(ENamedThreads::GameThread, [InOnFenceReached] { InOnFenceReached(); })
397 Иначе
400   Вызывает PendingFences.Emplace(CurrentFenceID, CurrentFenceCount, MoveTemp(Promise), CopyTemp(InOnFenceReached))
403   Операция — ++CurrentFenceID
404   Записывает в CurrentFenceCount значение 0
407 Возвращает Future
```

<a id="sym-1442051"></a>

## FImageWriteQueue::CreateFence::__anona03732a80202

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 394 · function

```
FImageWriteQueue::CreateFence::__anona03732a80202
```

Лямбда AST · строки 394–394

```
394 Захват лямбды — [InOnFenceReached]
394 Вызывает InOnFenceReached()
```

<a id="sym-1442052"></a>

## FImageWriteQueue::Enqueue

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 410 · function

```
TFuture<bool> FImageWriteQueue::Enqueue(TUniquePtr<IImageWriteTaskBase> && InTask,bool bBlockIfAtCapacity)
```

AST с фрагментами · строки 410–464

```
412 Если (!ensureMsgf(!bPendingShutdown, TEXT("Cannot issue a new image write command while the queue is shutting down.")))
414   Возвращает TFuture<bool>()
418 Если (bBlockIfAtCapacity)
420   Цикл с условием — while (NumPendingTasks >= MaxQueueSize)
422     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FImageWriteQueue::EnqueueWait)
423     Вызывает OnTaskCompletedEvent->Wait()
426 Иначе
426   Если (NumPendingTasks >= MaxQueueSize)
428     Вызывает UE_LOGF(LogImageWriteQueue, Warning, "Cannot issue a new image write command because the Queue is at max capacity.")
429     Возвращает TFuture<bool>()
432 Объявляет — TPromise<bool> Promise;
433 Объявляет — TFuture<bool> Future = Promise.GetFuture();
436 Объявляет — uint32 ThisTaskFenceID;
438 Объявляет — FScopeLock FenceLock(&FenceMutex);
439 Записывает в ThisTaskFenceID значение CurrentFenceID
440 Операция — ++CurrentFenceCount
443 Объявляет — FQueuedImageWrite* NewTask = new FQueuedImageWrite(ThisTaskFenceID, this, MoveTemp(InTask), MoveTemp(Promise));
447 Если (!ThreadPool)
450   Вызывает NewTask->RunTaskOnCurrentThread()
454 Иначе
457   Объявляет — FScopeLock ThreadPoolLock(&ThreadPoolMutex);
458   Вызывает ThreadPool->AddQueuedWork(NewTask)
461 Операция — ++NumPendingTasks
463 Возвращает Future
```

<a id="sym-1442053"></a>

## FImageWriteQueueModule::StartupModule

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 468 · function

```
void FImageWriteQueueModule::StartupModule()
```

AST · строки 468–471

```
470 Записывает в Queue значение MakeUnique<FImageWriteQueue>()
```

<a id="sym-1442054"></a>

## FImageWriteQueueModule::PreUnloadCallback

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 473 · function

```
void FImageWriteQueueModule::PreUnloadCallback()
```

Передаёт управление Queue->BeginShutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 473–476

```
475 Вызывает Queue->BeginShutdown()
```

<a id="sym-1442055"></a>

## FImageWriteQueueModule::ShutdownModule

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 478 · function

```
void FImageWriteQueueModule::ShutdownModule()
```

AST · строки 478–482

```
480 Вызывает Queue->BeginShutdown()
481 Вызывает Queue.Reset()
```

<a id="sym-1442056"></a>

## FImageWriteQueueModule::GetWriteQueue

Source/Runtime/ImageWriteQueue/Private/ImageWriteQueue.cpp, строка 484 · function

```
IImageWriteQueue & FImageWriteQueueModule::GetWriteQueue()
```

Границы Ctags · строки 484–487

```
486 Возвращает *Queue
```

<a id="sym-1442057"></a>

## FImageStreamEndpoint::PipeImage

Source/Runtime/ImageWriteQueue/Private/ImageWriteStream.cpp, строка 6 · function

```
void FImageStreamEndpoint::PipeImage(TUniquePtr<FImagePixelData> && InOwnedImage)
```

AST · строки 6–9

```
8 Вызывает OnImageReceived(MoveTemp(InOwnedImage))
```

<a id="sym-1442058"></a>

## FImagePixelPipe::Push

Source/Runtime/ImageWriteQueue/Private/ImageWriteStream.cpp, строка 11 · function

```
void FImagePixelPipe::Push(TUniquePtr<FImagePixelData> && InImagePixelData)
```

AST · строки 11–34

```
13 Если (!InImagePixelData.IsValid())
15   Завершает вызов без значения
18 Объявляет — FScopeLock Lock(&EndPointLock);
21 Цикл — for (int32 Index = 0; Index < EndPoints.Num(); ++Index)
23   Если (Index == EndPoints.Num() - 1)
26     Вызывает EndPoints[Index]->PipeImage(MoveTemp(InImagePixelData))
29   Иначе
31     Вызывает EndPoints[Index]->PipeImage(InImagePixelData->CopyImageData())
```

<a id="sym-1442059"></a>

## FImagePixelPipe::AddEndpoint

Source/Runtime/ImageWriteQueue/Private/ImageWriteStream.cpp, строка 36 · function

```
void FImagePixelPipe::AddEndpoint(const TFunction<void (TUniquePtr<FImagePixelData> &&)> & InHandler)
```

AST · строки 36–52

```
38 Операция — typedef TFunction<void(TUniquePtr<FImagePixelData>&&)> FLocalHandler;
40 Операция — struct FFunctorEndpoint : FImageStreamEndpoint { FLocalHandler Handler; FFunctorEndpoint(const FLocalHandler& InLocalHandler) : Handler(InLocalHandler) {} virtual void OnImageReceived(TUniquePtr<FImagePixelData>&& InImageData) override { Handler(MoveTemp(InImageData)); } }
51 Вызывает AddEndpoint(MakeUnique<FFunctorEndpoint>(InHandler))
```

<a id="sym-1442060"></a>

## FImagePixelPipe::AddEndpoint::FFunctorEndpoint::FFunctorEndpoint

Source/Runtime/ImageWriteQueue/Private/ImageWriteStream.cpp, строка 43 · function

```
FImagePixelPipe::AddEndpoint::FFunctorEndpoint::FFunctorEndpoint(const FLocalHandler & InLocalHandler)
```

AST · строки 43–43

```
43 Инициализирует — : Handler(InLocalHandler)
43 Пустое тело функции.
```

<a id="sym-1442061"></a>

## FImagePixelPipe::AddEndpoint::FFunctorEndpoint::OnImageReceived

Source/Runtime/ImageWriteQueue/Private/ImageWriteStream.cpp, строка 45 · function

```
void FImagePixelPipe::AddEndpoint::FFunctorEndpoint::OnImageReceived(TUniquePtr<FImagePixelData> && InImageData)
```

AST · строки 45–48

```
47 Вызывает Handler(MoveTemp(InImageData))
```

<a id="sym-1442062"></a>

## FImagePixelPipe::AddEndpoint

Source/Runtime/ImageWriteQueue/Private/ImageWriteStream.cpp, строка 54 · function

```
void FImagePixelPipe::AddEndpoint(TUniquePtr<FImageStreamEndpoint> && InEndpoint)
```

AST · строки 54–60

```
56 Объявляет — FScopeLock Lock(&EndPointLock);
58 Вызывает check(InEndpoint)
59 Вызывает EndPoints.Add(MoveTemp(InEndpoint))
```

<a id="sym-1442063"></a>

## FImageWriteTask::RunTask

Source/Runtime/ImageWriteQueue/Private/ImageWriteTask.cpp, строка 15 · function

```
bool FImageWriteTask::RunTask()
```

AST · строки 15–25

```
17 Объявляет — bool bSuccess = WriteToDisk();
19 Если (OnCompleted)
21   Вызывает AsyncTask(ENamedThreads::GameThread, [bSuccess, LocalOnCompleted = MoveTemp(OnCompleted)] { LocalOnCompleted(bSuccess); })
24 Возвращает bSuccess
```

<a id="sym-1442064"></a>

## FImageWriteTask::RunTask::__anon718c88d60102

Source/Runtime/ImageWriteQueue/Private/ImageWriteTask.cpp, строка 21 · function

```
FImageWriteTask::RunTask::__anon718c88d60102
```

Лямбда AST · строки 21–21

```
21 Захват лямбды — [bSuccess, LocalOnCompleted = MoveTemp(OnCompleted)]
21 Вызывает LocalOnCompleted(bSuccess)
```

<a id="sym-1442065"></a>

## FImageWriteTask::OnAbandoned

Source/Runtime/ImageWriteQueue/Private/ImageWriteTask.cpp, строка 27 · function

```
void FImageWriteTask::OnAbandoned()
```

AST · строки 27–33

```
29 Если (OnCompleted)
31   Вызывает AsyncTask(ENamedThreads::GameThread, [LocalOnCompleted = MoveTemp(OnCompleted)] { LocalOnCompleted(false); })
```

<a id="sym-1442066"></a>

## FImageWriteTask::OnAbandoned::__anon718c88d60202

Source/Runtime/ImageWriteQueue/Private/ImageWriteTask.cpp, строка 31 · function

```
FImageWriteTask::OnAbandoned::__anon718c88d60202
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — [LocalOnCompleted = MoveTemp(OnCompleted)]
31 Вызывает LocalOnCompleted(false)
```

<a id="sym-1442067"></a>

## FImageWriteTask::PreProcess

Source/Runtime/ImageWriteQueue/Private/ImageWriteTask.cpp, строка 35 · function

```
void FImageWriteTask::PreProcess()
```

AST · строки 35–46

```
37 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ImageWriteTask.PreProcess)
39 Перебор — for (const FPixelPreProcessor& PreProcessor : PixelPreProcessors)
43   Объявляет — FImagePixelData* Data = PixelData.Get();
44   Вызывает PreProcessor(Data)
```

<a id="sym-1442068"></a>

## FImageWriteTask::WriteToDisk

Source/Runtime/ImageWriteQueue/Private/ImageWriteTask.cpp, строка 48 · function

```
bool FImageWriteTask::WriteToDisk()
```

AST · строки 48–110

```
50 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ImageWriteTask.WriteToDisk)
52 Объявляет — static FName ImageWrapperName("ImageWrapper");
53 Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(ImageWrapperName);
56 Если ( ImageWrapperModule.GetImageFormatFromExtension(*Filename) != Format )
58   Объявляет — const TCHAR* FormatExtension = ImageWrapperModule.GetExtension(Format);
59   Записывает в Filename значение FPaths::GetBaseFilename(Filename, false) + TEXT('.') + FormatExtension
62 Объявляет — bool bSuccess = EnsureWritableFile();
64 Если (bSuccess)
66   Вызывает PreProcess()
68   Объявляет — FImagePixelData* Data = PixelData.Get();
69   Объявляет — FImageView Image = Data->GetImageView();
70   Если ( Image.RawData == nullptr )
72     Вызывает UE_LOGF(LogImageWriteQueue, Error, "Failed to write image to '%ls'. Couldn't get pixels.", *Filename)
73     Возвращает false
76   Объявляет — TArray64<uint8> CompressedFile;
77   Если ( ! ImageWrapperModule.CompressImage(CompressedFile,Format,Image,CompressionQuality) )
79     Вызывает UE_LOGF(LogImageWriteQueue, Error, "Failed to write image to '%ls'. CompressImage failed.", *Filename)
80     Возвращает false
83   Объявляет — uint64 TotalNumberOfBytes, NumberOfFreeBytes;
84   Если (FPlatformMisc::GetDiskTotalAndFreeSpace(FPaths::GetPath(Filename), TotalNumberOfBytes, NumberOfFreeBytes))
86     Объявляет — const uint64 HeadRoom = 1024*1024;
87     Если (NumberOfFreeBytes < (uint64)CompressedFile.Num() + HeadRoom)
89       Вызывает UE_LOGF(LogImageWriteQueue, Error, "Failed to write image to '%ls'. There is not enough free space on the disk.", *Filename)
90       Возвращает false
93   Иначе
95     Объявляет — uint32 ErrorCode = FPlatformMisc::GetLastError();
96     Объявляет — TCHAR ErrorBuffer[1024];
97     Вызывает FPlatformMisc::GetSystemErrorMessage(ErrorBuffer, 1024, ErrorCode)
98     Вызывает UE_LOGF(LogImageWriteQueue, Warning, "Failed to check free space for %ls. Error: %u (%ls)", *FPaths::GetPath(Filename), ErrorCode, ErrorBuffer)
101   Записывает в bSuccess значение FFileHelper::SaveArrayToFile(CompressedFile, *Filename)
104 Если (!bSuccess)
106   Вызывает UE_LOGF(LogImageWriteQueue, Error, "Failed to write image to '%ls'. The pixel format may not be compatible with this image type, or there was an error writing to that filename.", *Filename)
109 Возвращает bSuccess
```

<a id="sym-1442069"></a>

## FImageWriteTask::EnsureWritableFile

Source/Runtime/ImageWriteQueue/Private/ImageWriteTask.cpp, строка 112 · function

```
bool FImageWriteTask::EnsureWritableFile()
```

AST · строки 112–143

```
114 Объявляет — FString Directory = FPaths::GetPath(Filename);
116 Если (!IFileManager::Get().DirectoryExists(*Directory))
118   Объявляет — const bool bRecursive = true;
119   Вызывает IFileManager::Get().MakeDirectory(*Directory, bRecursive)
123 Если (IFileManager::Get().FileSize(*Filename) == -1)
125   Возвращает true
128 Иначе
128   Если (bOverwriteFile && FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*Filename))
130     Возвращает true
133   Иначе
133     Если (bOverwriteFile)
135       Вызывает UE_LOGF(LogImageWriteQueue, Error, "Failed to write image to '%ls'. Should have overwritten the file, but we failed to delete it.", *Filename)
136       Возвращает false
138     Иначе
140       Вызывает UE_LOGF(LogImageWriteQueue, Error, "Failed to write image to '%ls'. Shouldn't overwrite the file and it already exists so we can't replace it.", *Filename)
141       Возвращает false
```

<a id="sym-1442070"></a>

## FImageWriteTask::AddPreProcessorToSetAlphaOpaque

Source/Runtime/ImageWriteQueue/Private/ImageWriteTask.cpp, строка 145 · function

```
void FImageWriteTask::AddPreProcessorToSetAlphaOpaque()
```

AST · строки 145–156

```
147 Операция — struct PreProcessorToSetAlphaOpaque { void operator()(FImagePixelData* InPixelData) { InPixelData->SetAlphaOpaque(); } }
155 Вызывает PixelPreProcessors.Emplace( PreProcessorToSetAlphaOpaque() )
```

<a id="sym-1442071"></a>

## FImageWriteTask::AddPreProcessorToSetAlphaOpaque::PreProcessorToSetAlphaOpaque::operator ()

Source/Runtime/ImageWriteQueue/Private/ImageWriteTask.cpp, строка 149 · function

```
void FImageWriteTask::AddPreProcessorToSetAlphaOpaque::PreProcessorToSetAlphaOpaque::operator ()(FImagePixelData * InPixelData)
```

Передаёт управление InPixelData->SetAlphaOpaque без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает InPixelData->SetAlphaOpaque()
```

<a id="sym-1442072"></a>

## IImagePixelDataPayload::~IImagePixelDataPayload

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 25 · prototype

```
IImagePixelDataPayload::~IImagePixelDataPayload()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442073"></a>

## FImagePixelData::~FImagePixelData

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 36 · prototype

```
FImagePixelData::~FImagePixelData()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442074"></a>

## FImagePixelData::GetType

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 44 · function

```
EImagePixelType FImagePixelData::GetType() const
```

AST · строки 44–47

```
46 Возвращает Type
```

<a id="sym-1442075"></a>

## FImagePixelData::GetSize

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 52 · function

```
FIntPoint FImagePixelData::GetSize() const
```

AST · строки 52–55

```
54 Возвращает Size
```

<a id="sym-1442076"></a>

## FImagePixelData::GetPixelLayout

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 60 · function

```
ERGBFormat FImagePixelData::GetPixelLayout() const
```

AST · строки 60–63

```
62 Возвращает PixelLayout
```

<a id="sym-1442077"></a>

## FImagePixelData::GetBitDepth

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 68 · function

```
uint8 FImagePixelData::GetBitDepth() const
```

AST · строки 68–71

```
70 Возвращает BitDepth
```

<a id="sym-1442078"></a>

## FImagePixelData::GetNumChannels

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 76 · function

```
uint8 FImagePixelData::GetNumChannels() const
```

AST · строки 76–79

```
78 Возвращает NumChannels
```

<a id="sym-1442079"></a>

## FImagePixelData::GetImageView

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 84 · function

```
FImageView FImagePixelData::GetImageView() const
```

AST · строки 84–125

```
86 Объявляет — const void* RawPtr = nullptr;
87 Объявляет — int64 SizeBytes = 0;
89 Объявляет — FImageView Ret;
91 Если ( ! GetRawData(RawPtr, SizeBytes) )
93   Возвращает FImageView()
96 Вызывает check( NumChannels == 4 )
98 Выбор ветви — switch(Type)
100   Ветка EImagePixelType::Color
101     Вызывает check(PixelLayout == ERGBFormat::BGRA )
102     Вызывает check(BitDepth == 8 )
103     Записывает в Ret значение FImageView( (const FColor *)RawPtr, Size.X, Size.Y, bSRGB ? EGammaSpace::sRGB : EGammaSpace::Linear )
104     Выходит из ближайшего цикла или switch — break;
106   Ветка EImagePixelType::Float16
107     Вызывает check(PixelLayout == ERGBFormat::RGBAF )
108     Вызывает check(BitDepth == 16 )
109     Записывает в Ret значение FImageView( (const FFloat16Color *)RawPtr, Size.X, Size.Y )
110     Выходит из ближайшего цикла или switch — break;
112   Ветка EImagePixelType::Float32
113     Вызывает check(PixelLayout == ERGBFormat::RGBAF )
114     Вызывает check(BitDepth == 32 )
115     Записывает в Ret значение FImageView( (const FLinearColor *)RawPtr, Size.X, Size.Y )
116     Выходит из ближайшего цикла или switch — break;
118   Ветка default
119     Вызывает check(0)
120     Возвращает FImageView()
123 Вызывает check( Ret.GetImageSizeBytes() == SizeBytes )
124 Возвращает Ret
```

<a id="sym-1442080"></a>

## FImagePixelData::SetAlphaOpaque

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 130 · function

```
void FImagePixelData::SetAlphaOpaque()
```

AST · строки 130–133

```
132 Вызывает FImageCore::SetAlphaOpaque( GetImageView() )
```

<a id="sym-1442081"></a>

## FImagePixelData::IsDataWellFormed

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 138 · function

```
bool FImagePixelData::IsDataWellFormed() const
```

AST · строки 138–144

```
140 Объявляет — const void* RawPtr = nullptr;
141 Объявляет — int64 SizeBytes = 0;
143 Возвращает GetRawData(RawPtr, SizeBytes)
```

<a id="sym-1442082"></a>

## FImagePixelData::GetRawData

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 149 · function

```
bool FImagePixelData::GetRawData(const void * & OutRawData,int64 & OutSizeBytes) const
```

AST · строки 149–164

```
151 Объявляет — const void* RawPtr = nullptr;
152 Объявляет — int64 SizeBytes = 0;
154 Вызывает RetrieveData(RawPtr, SizeBytes)
156 Объявляет — int64 FoundTotalSize = int64(Size.X)*int64(Size.Y)*int64(BitDepth / 8)*int64(NumChannels);
157 Если (RawPtr && SizeBytes == FoundTotalSize)
159   Записывает в OutRawData значение RawPtr
160   Записывает в OutSizeBytes значение SizeBytes
161   Возвращает true
163 Возвращает false
```

<a id="sym-1442083"></a>

## FImagePixelData::GetRawDataSizeInBytes

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 169 · function

```
int64 FImagePixelData::GetRawDataSizeInBytes() const
```

AST · строки 169–176

```
171 Объявляет — const void* RawPtr = nullptr;
172 Объявляет — int64 SizeBytes = 0;
174 Вызывает RetrieveData(RawPtr, SizeBytes)
175 Возвращает SizeBytes
```

<a id="sym-1442084"></a>

## FImagePixelData::CopyImageData

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 181 · function

```
TUniquePtr<FImagePixelData> FImagePixelData::CopyImageData() const
```

Возвращает результат Copy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает Copy()
```

<a id="sym-1442085"></a>

## FImagePixelData::MoveImageDataToNew

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 189 · function

```
TUniquePtr<FImagePixelData> FImagePixelData::MoveImageDataToNew()
```

Возвращает результат Move без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает Move()
```

<a id="sym-1442086"></a>

## FImagePixelData::GetPayload

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 198 · function

```
T * FImagePixelData::GetPayload()
```

AST · строки 198–198

```
198 Возвращает static_cast<T*>(Payload.Get())
```

<a id="sym-1442087"></a>

## FImagePixelData::GetPayload

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 204 · function

```
const T * FImagePixelData::GetPayload() const
```

AST · строки 204–204

```
204 Возвращает static_cast<T*>(Payload.Get())
```

<a id="sym-1442088"></a>

## FImagePixelData::SetPayload

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 209 · function

```
void FImagePixelData::SetPayload(FImagePixelPayloadPtr NewPayload)
```

Выполняет присваивание Payload из NewPayload. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 209–209

```
209 Записывает в Payload значение NewPayload
```

<a id="sym-1442089"></a>

## FImagePixelData::GetSRGB

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 211 · function

```
bool FImagePixelData::GetSRGB() const
```

AST · строки 211–211

```
211 Возвращает bSRGB
```

<a id="sym-1442090"></a>

## FImagePixelData::SetSRGB

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 212 · function

```
void FImagePixelData::SetSRGB(bool InSRGB)
```

Выполняет присваивание bSRGB из InSRGB. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 212–212

```
212 Записывает в bSRGB значение InSRGB
```

<a id="sym-1442091"></a>

## FImagePixelData::FImagePixelData

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 216 · function

```
FImagePixelData::FImagePixelData(const FIntPoint & InSize,EImagePixelType InPixelType,ERGBFormat InPixelLayout,uint8 InBitDepth,uint8 InNumChannels,FImagePixelPayloadPtr InPayload)
```

AST · строки 216–226

```
217 Инициализирует — : Size(InSize) , Type(InPixelType) , PixelLayout(InPixelLayout) , BitDepth(InBitDepth) , NumChannels(InNumChannels) , Payload(InPayload)
225 Записывает в bSRGB значение ( InPixelType == EImagePixelType::Color )
```

<a id="sym-1442092"></a>

## FImagePixelData::RetrieveData

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 233 · prototype

```
void FImagePixelData::RetrieveData(const void * & OutDataPtr,int64 & OutSizeBytes) const
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442093"></a>

## FImagePixelData::Copy

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 234 · prototype

```
TUniquePtr<FImagePixelData> FImagePixelData::Copy() const
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442094"></a>

## FImagePixelData::Move

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 235 · prototype

```
TUniquePtr<FImagePixelData> FImagePixelData::Move()
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442095"></a>

## TImagePixelData::TImagePixelData

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 267 · function

```
TImagePixelData::TImagePixelData(const FIntPoint & InSize)
```

AST · строки 267–269

```
268 Инициализирует — : FImagePixelData(InSize, TImagePixelDataTraits<PixelType>::PixelType, TImagePixelDataTraits<PixelType>::PixelLayout, TImagePixelDataTraits<PixelType>::BitDepth, TImagePixelDataTraits<PixelType>::NumChannels, nullptr)
269 Пустое тело функции.
```

<a id="sym-1442096"></a>

## TImagePixelData::TImagePixelData

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 271 · function

```
TImagePixelData::TImagePixelData(const FIntPoint & InSize,TArray64<PixelType> && InPixels)
```

AST · строки 271–274

```
272 Инициализирует — : FImagePixelData(InSize, TImagePixelDataTraits<PixelType>::PixelType, TImagePixelDataTraits<PixelType>::PixelLayout, TImagePixelDataTraits<PixelType>::BitDepth, TImagePixelDataTraits<PixelType>::NumChannels, nullptr) , Pixels(MoveTemp(InPixels))
274 Пустое тело функции.
```

<a id="sym-1442097"></a>

## TImagePixelData::TImagePixelData

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 276 · function

```
TImagePixelData::TImagePixelData(const FIntPoint & InSize,FImagePixelPayloadPtr InPayload)
```

AST · строки 276–278

```
277 Инициализирует — : FImagePixelData(InSize, TImagePixelDataTraits<PixelType>::PixelType, TImagePixelDataTraits<PixelType>::PixelLayout, TImagePixelDataTraits<PixelType>::BitDepth, TImagePixelDataTraits<PixelType>::NumChannels, InPayload)
278 Пустое тело функции.
```

<a id="sym-1442098"></a>

## TImagePixelData::TImagePixelData

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 280 · function

```
TImagePixelData::TImagePixelData(const FIntPoint & InSize,TArray64<PixelType> && InPixels,FImagePixelPayloadPtr InPayload)
```

AST · строки 280–283

```
281 Инициализирует — : FImagePixelData(InSize, TImagePixelDataTraits<PixelType>::PixelType, TImagePixelDataTraits<PixelType>::PixelLayout, TImagePixelDataTraits<PixelType>::BitDepth, TImagePixelDataTraits<PixelType>::NumChannels, InPayload) , Pixels(MoveTemp(InPixels))
283 Пустое тело функции.
```

<a id="sym-1442099"></a>

## TImagePixelData::Move

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 285 · function

```
TUniquePtr<FImagePixelData> TImagePixelData::Move()
```

AST · строки 285–288

```
287 Возвращает MakeUnique<TImagePixelData<PixelType>>(MoveTemp(*this))
```

<a id="sym-1442100"></a>

## TImagePixelData::Copy

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 290 · function

```
TUniquePtr<FImagePixelData> TImagePixelData::Copy() const
```

AST · строки 290–293

```
292 Возвращает MakeUnique<TImagePixelData<PixelType>>(*this)
```

<a id="sym-1442101"></a>

## TImagePixelData::RetrieveData

Source/Runtime/ImageWriteQueue/Public/ImagePixelData.h, строка 295 · function

```
void TImagePixelData::RetrieveData(const void * & OutDataPtr,int64 & OutSizeBytes) const
```

AST · строки 295–299

```
297 Записывает в OutDataPtr значение static_cast<const void*>(&Pixels[0])
298 Записывает в OutSizeBytes значение Pixels.Num() * sizeof(PixelType)
```

<a id="sym-1442102"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Runtime/ImageWriteQueue/Public/ImageWriteBlueprintLibrary.h, строка 14 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FOnImageWriteComplete,bool,bSuccess)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnImageWriteComplete,bool,bSuccess). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1442103"></a>

## FImageWriteOptions::FImageWriteOptions

Source/Runtime/ImageWriteQueue/Public/ImageWriteBlueprintLibrary.h, строка 24 · function

```
FImageWriteOptions::FImageWriteOptions()
```

AST · строки 24–30

```
25 Инициализирует — : Format(EDesiredImageFormat::EXR) , bOverwriteFile(true) , bAsync(true)
29 Записывает в CompressionQuality значение 0
```

<a id="sym-1442104"></a>

## UImageWriteBlueprintLibrary::ResolvePixelData

Source/Runtime/ImageWriteQueue/Public/ImageWriteBlueprintLibrary.h, строка 66 · prototype

```
bool UImageWriteBlueprintLibrary::ResolvePixelData(UTexture * Texture,const FOnPixelsReady & OnPixelsReady)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442011)

<a id="sym-1442105"></a>

## UImageWriteBlueprintLibrary::ExportToDisk

Source/Runtime/ImageWriteQueue/Public/ImageWriteBlueprintLibrary.h, строка 76 · prototype

```
void UImageWriteBlueprintLibrary::ExportToDisk(UTexture * Texture,const FString & Filename,const FImageWriteOptions & Options)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442013)

Комментарий исходника

```
Export the specified texture to disk

@param Texture         The texture or render target to export
@param Filename        The filename on disk to save as
@param Options         Parameters defining the various export options
```

<a id="sym-1442106"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/ImageWriteQueue/Public/ImageWriteQueue.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogImageWriteQueue,Warning,Warning)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1442107"></a>

## IImageWriteQueue::~IImageWriteQueue

Source/Runtime/ImageWriteQueue/Public/ImageWriteQueue.h, строка 30 · prototype

```
IImageWriteQueue::~IImageWriteQueue()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442108"></a>

## IImageWriteQueue::Enqueue

Source/Runtime/ImageWriteQueue/Public/ImageWriteQueue.h, строка 39 · prototype

```
TFuture<bool> IImageWriteQueue::Enqueue(TUniquePtr<IImageWriteTaskBase> && InTask,bool bInBlockIfAtCapacity=true)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442109"></a>

## IImageWriteQueue::CreateFence

Source/Runtime/ImageWriteQueue/Public/ImageWriteQueue.h, строка 49 · prototype

```
TFuture<void> IImageWriteQueue::CreateFence(const TFunction<void ()> & InOnFenceReached=TFunction<void ()> ())
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442110"></a>

## IImageWriteQueue::GetNumPendingTasks

Source/Runtime/ImageWriteQueue/Public/ImageWriteQueue.h, строка 55 · prototype

```
int32 IImageWriteQueue::GetNumPendingTasks() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442111"></a>

## IImageWriteQueueModule::GetWriteQueue

Source/Runtime/ImageWriteQueue/Public/ImageWriteQueue.h, строка 69 · prototype

```
IImageWriteQueue & IImageWriteQueueModule::GetWriteQueue()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442112"></a>

## FImagePixelPipe::FImagePixelPipe

Source/Runtime/ImageWriteQueue/Public/ImageWriteStream.h, строка 25 · function

```
FImagePixelPipe::FImagePixelPipe()
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-1442113"></a>

## FImagePixelPipe::FImagePixelPipe

Source/Runtime/ImageWriteQueue/Public/ImageWriteStream.h, строка 31 · function

```
FImagePixelPipe::FImagePixelPipe(const TFunction<void (TUniquePtr<FImagePixelData> &&)> & InEndpoint)
```

Передаёт управление AddEndpoint с аргументами InEndpoint. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает AddEndpoint(InEndpoint)
```

<a id="sym-1442114"></a>

## FImagePixelPipe::Push

Source/Runtime/ImageWriteQueue/Public/ImageWriteStream.h, строка 41 · prototype

```
void FImagePixelPipe::Push(TUniquePtr<FImagePixelData> && InImagePixelData)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442058)

Комментарий исходника

```
Push the specified pixel data onto this pipe

@param InImagePixelData         The data to push through this pipe
```

<a id="sym-1442115"></a>

## FImagePixelPipe::AddEndpoint

Source/Runtime/ImageWriteQueue/Public/ImageWriteStream.h, строка 48 · prototype

```
void FImagePixelPipe::AddEndpoint(TUniquePtr<FImageStreamEndpoint> && InEndpoint)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442062)

Комментарий исходника

```
Add a new end point handler to this pipe.

@param InEndpoint               The new endpoint to add. Potentially used on any thread.
```

<a id="sym-1442116"></a>

## FImagePixelPipe::AddEndpoint

Source/Runtime/ImageWriteQueue/Public/ImageWriteStream.h, строка 55 · prototype

```
void FImagePixelPipe::AddEndpoint(const TFunction<void (TUniquePtr<FImagePixelData> &&)> & InHandler)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442059)

Комментарий исходника

```
Add a new end point handler to this pipe as a functor.

@param InHandler                A handler function implemented as an anonymous functor. Potentially called on any thread.
```

<a id="sym-1442117"></a>

## FImagePixelPipe::GetEndPoints

Source/Runtime/ImageWriteQueue/Public/ImageWriteStream.h, строка 61 · function

```
TArrayView<const TUniquePtr<FImageStreamEndpoint>> FImagePixelPipe::GetEndPoints() const
```

AST · строки 61–64

```
63 Возвращает EndPoints
```

<a id="sym-1442118"></a>

## FImageStreamEndpoint::~FImageStreamEndpoint

Source/Runtime/ImageWriteQueue/Public/ImageWriteStream.h, строка 85 · prototype

```
FImageStreamEndpoint::~FImageStreamEndpoint()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442119"></a>

## FImageStreamEndpoint::PipeImage

Source/Runtime/ImageWriteQueue/Public/ImageWriteStream.h, строка 92 · prototype

```
void FImageStreamEndpoint::PipeImage(TUniquePtr<FImagePixelData> && InOwnedImage)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442057)

Комментарий исходника

```
Pipe the specified image data onto this end point

@param InOwnedImage       Image data to pass through this end point.
```

<a id="sym-1442120"></a>

## FImageStreamEndpoint::OnImageReceived

Source/Runtime/ImageWriteQueue/Public/ImageWriteStream.h, строка 99 · function

```
void FImageStreamEndpoint::OnImageReceived(TUniquePtr<FImagePixelData> && InOwnedImage)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1442121"></a>

## IImageWriteTaskBase::~IImageWriteTaskBase

Source/Runtime/ImageWriteQueue/Public/ImageWriteTask.h, строка 34 · prototype

```
IImageWriteTaskBase::~IImageWriteTaskBase()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442122"></a>

## IImageWriteTaskBase::RunTask

Source/Runtime/ImageWriteQueue/Public/ImageWriteTask.h, строка 39 · prototype

```
bool IImageWriteTaskBase::RunTask()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442123"></a>

## IImageWriteTaskBase::OnAbandoned

Source/Runtime/ImageWriteQueue/Public/ImageWriteTask.h, строка 44 · prototype

```
void IImageWriteTaskBase::OnAbandoned()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442124"></a>

## FImageWriteTask::FImageWriteTask

Source/Runtime/ImageWriteQueue/Public/ImageWriteTask.h, строка 73 · function

```
FImageWriteTask::FImageWriteTask()
```

AST · строки 73–77

```
74 Инициализирует — : Format(EImageFormat::BMP) , CompressionQuality((int32)EImageCompressionQuality::Default) , bOverwriteFile(true)
77 Пустое тело функции.
```

<a id="sym-1442125"></a>

## FImageWriteTask::RunTask

Source/Runtime/ImageWriteQueue/Public/ImageWriteTask.h, строка 81 · prototype

```
bool FImageWriteTask::RunTask()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442063)

<a id="sym-1442126"></a>

## FImageWriteTask::OnAbandoned

Source/Runtime/ImageWriteQueue/Public/ImageWriteTask.h, строка 82 · prototype

```
void FImageWriteTask::OnAbandoned()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442065)

<a id="sym-1442127"></a>

## FImageWriteTask::AddPreProcessorToSetAlphaOpaque

Source/Runtime/ImageWriteQueue/Public/ImageWriteTask.h, строка 84 · prototype

```
void FImageWriteTask::AddPreProcessorToSetAlphaOpaque()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442070)

<a id="sym-1442128"></a>

## FImageWriteTask::WriteToDisk

Source/Runtime/ImageWriteQueue/Public/ImageWriteTask.h, строка 93 · prototype

```
bool FImageWriteTask::WriteToDisk()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442068)

Комментарий исходника

```
Run the task, attempting to write out the raw data using the currently specified parameters

@return true on success, false on any failure
```

<a id="sym-1442129"></a>

## FImageWriteTask::EnsureWritableFile

Source/Runtime/ImageWriteQueue/Public/ImageWriteTask.h, строка 100 · prototype

```
bool FImageWriteTask::EnsureWritableFile()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442069)

Комментарий исходника

```
Ensures that the desired output filename is writable, deleting an existing file if bOverwriteFile is true

@return True if the file is writable and the task can proceed, false otherwise
```

<a id="sym-1442130"></a>

## FImageWriteTask::InitializeWrapper

Source/Runtime/ImageWriteQueue/Public/ImageWriteTask.h, строка 109 · prototype

```
bool FImageWriteTask::InitializeWrapper(IImageWrapper * InWrapper,EImageFormat WrapperFormat)
```

Комментарий исходника

```
Initialize the specified image wrapper with our raw data, ready for writing

@param InWrapper      The wrapper to initialize with our data
@param WrapperFormat  The desired image format to write out
@return true on success, false on any failure
```

<a id="sym-1442131"></a>

## FImageWriteTask::PreProcess

Source/Runtime/ImageWriteQueue/Public/ImageWriteTask.h, строка 115 · prototype

```
void FImageWriteTask::PreProcess()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442067)

Комментарий исходника

```
Run over all the processors for the pixel data
```

<a id="sym-1442132"></a>

## TAsyncAlphaWrite::TAsyncAlphaWrite

Source/Runtime/ImageWriteQueue/Public/ImageWriteTask.h, строка 130 · function

```
TAsyncAlphaWrite::TAsyncAlphaWrite(uint8 InAlpha)
```

AST · строки 130–130

```
130 Инициализирует — : Alpha(InAlpha)
130 Пустое тело функции.
```

<a id="sym-1442133"></a>

## TAsyncAlphaWrite::operator ()

Source/Runtime/ImageWriteQueue/Public/ImageWriteTask.h, строка 132 · function

```
void TAsyncAlphaWrite::operator ()(FImagePixelData * PixelData)
```

AST · строки 132–141

```
134 Вызывает check(PixelData->GetType() == EImagePixelType::Color)
136 Объявляет — TImagePixelData<FColor>* ColorData = static_cast<TImagePixelData<FColor>*>(PixelData);
137 Перебор — for (FColor& Pixel : static_cast<TImagePixelData<FColor>*>(PixelData)->Pixels)
139   Записывает в Pixel.A значение Alpha
```

<a id="sym-1442134"></a>

## TAsyncAlphaWrite::TAsyncAlphaWrite

Source/Runtime/ImageWriteQueue/Public/ImageWriteTask.h, строка 148 · function

```
TAsyncAlphaWrite::TAsyncAlphaWrite(float InAlpha)
```

AST · строки 148–148

```
148 Инициализирует — : Alpha(InAlpha)
148 Пустое тело функции.
```

<a id="sym-1442135"></a>

## TAsyncAlphaWrite::operator ()

Source/Runtime/ImageWriteQueue/Public/ImageWriteTask.h, строка 150 · function

```
void TAsyncAlphaWrite::operator ()(FImagePixelData * PixelData)
```

AST · строки 150–159

```
152 Вызывает check(PixelData->GetType() == EImagePixelType::Float16)
154 Объявляет — TImagePixelData<FFloat16Color>* Float16ColorData = static_cast<TImagePixelData<FFloat16Color>*>(PixelData);
155 Перебор — for (FFloat16Color& Pixel : Float16ColorData->Pixels)
157   Записывает в Pixel.A значение Alpha
```

<a id="sym-1442136"></a>

## TAsyncAlphaWrite::TAsyncAlphaWrite

Source/Runtime/ImageWriteQueue/Public/ImageWriteTask.h, строка 166 · function

```
TAsyncAlphaWrite::TAsyncAlphaWrite(float InAlpha)
```

AST · строки 166–166

```
166 Инициализирует — : Alpha(InAlpha)
166 Пустое тело функции.
```

<a id="sym-1442137"></a>

## TAsyncAlphaWrite::operator ()

Source/Runtime/ImageWriteQueue/Public/ImageWriteTask.h, строка 168 · function

```
void TAsyncAlphaWrite::operator ()(FImagePixelData * PixelData)
```

AST · строки 168–177

```
170 Вызывает check(PixelData->GetType() == EImagePixelType::Float32)
172 Объявляет — TImagePixelData<FLinearColor>* LinearColorData = static_cast<TImagePixelData<FLinearColor>*>(PixelData);
173 Перебор — for (FLinearColor& Pixel : LinearColorData->Pixels)
175   Записывает в Pixel.A значение Alpha
```

<a id="sym-1442138"></a>

## TAsyncAlphaInvert::operator ()

Source/Runtime/ImageWriteQueue/Public/ImageWriteTask.h, строка 191 · function

```
void TAsyncAlphaInvert::operator ()(FImagePixelData * PixelData)
```

AST · строки 191–200

```
193 Вызывает check(PixelData->GetType() == EImagePixelType::Color)
195 Объявляет — TImagePixelData<FColor>* ColorData = static_cast<TImagePixelData<FColor>*>(PixelData);
196 Перебор — for (FColor& Pixel : static_cast<TImagePixelData<FColor>*>(PixelData)->Pixels)
198   Записывает в Pixel.A значение 255 - Pixel.A
```

<a id="sym-1442139"></a>

## TAsyncAlphaInvert::operator ()

Source/Runtime/ImageWriteQueue/Public/ImageWriteTask.h, строка 206 · function

```
void TAsyncAlphaInvert::operator ()(FImagePixelData * PixelData)
```

AST · строки 206–215

```
208 Вызывает check(PixelData->GetType() == EImagePixelType::Float16)
210 Объявляет — TImagePixelData<FFloat16Color>* Float16ColorData = static_cast<TImagePixelData<FFloat16Color>*>(PixelData);
211 Перебор — for (FFloat16Color& Pixel : Float16ColorData->Pixels)
213   Записывает в Pixel.A значение FFloat16(1.f - Pixel.A.GetFloat())
```

<a id="sym-1442140"></a>

## TAsyncAlphaInvert::operator ()

Source/Runtime/ImageWriteQueue/Public/ImageWriteTask.h, строка 221 · function

```
void TAsyncAlphaInvert::operator ()(FImagePixelData * PixelData)
```

AST · строки 221–230

```
223 Вызывает check(PixelData->GetType() == EImagePixelType::Float32)
225 Объявляет — TImagePixelData<FLinearColor>* LinearColorData = static_cast<TImagePixelData<FLinearColor>*>(PixelData);
226 Перебор — for (FLinearColor& Pixel : LinearColorData->Pixels)
228   Записывает в Pixel.A значение 1.f - Pixel.A
```

<a id="sym-1442141"></a>

## ImageFormatFromDesired

Source/Runtime/ImageWriteQueue/Public/ImageWriteTypes.h, строка 18 · prototype

```
EImageFormat ImageFormatFromDesired(EDesiredImageFormat In)
```

Реализация для этой записи пока не установлена.

<a id="sym-1442142"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInput,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1442143"></a>

## FKey::FKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 53 · function

```
GENERATED_USTRUCT_BODY () FKey::FKey()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-1442144"></a>

## FKey::FKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 57 · function

```
FKey::FKey(const FName InName)
```

AST · строки 57–60

```
58 Инициализирует — : KeyName(InName)
59 Пустое тело функции.
```

<a id="sym-1442145"></a>

## FKey::FKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 62 · function

```
FKey::FKey(const TCHAR * InName)
```

AST · строки 62–65

```
63 Инициализирует — : KeyName(FName(InName))
64 Пустое тело функции.
```

<a id="sym-1442146"></a>

## FKey::FKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 67 · function

```
FKey::FKey(const ANSICHAR * InName)
```

AST · строки 67–70

```
68 Инициализирует — : KeyName(FName(InName))
69 Пустое тело функции.
```

<a id="sym-1442147"></a>

## FKey::IsValid

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 72 · prototype

```
bool FKey::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1442148"></a>

## FKey::IsModifierKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 73 · prototype

```
bool FKey::IsModifierKey() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442269)

<a id="sym-1442149"></a>

## FKey::IsGamepadKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 74 · prototype

```
bool FKey::IsGamepadKey() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442270)

<a id="sym-1442150"></a>

## FKey::IsTouch

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 75 · prototype

```
bool FKey::IsTouch() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442271)

<a id="sym-1442151"></a>

## FKey::IsMouseButton

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 76 · prototype

```
bool FKey::IsMouseButton() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442272)

<a id="sym-1442152"></a>

## FKey::IsButtonAxis

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 77 · prototype

```
bool FKey::IsButtonAxis() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442273)

<a id="sym-1442153"></a>

## FKey::IsAxis1D

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 78 · prototype

```
bool FKey::IsAxis1D() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442274)

<a id="sym-1442154"></a>

## FKey::IsAxis2D

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 79 · prototype

```
bool FKey::IsAxis2D() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442275)

<a id="sym-1442155"></a>

## FKey::IsAxis3D

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 80 · prototype

```
bool FKey::IsAxis3D() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442276)

<a id="sym-1442156"></a>

## FKey::IsDigital

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 81 · prototype

```
bool FKey::IsDigital() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442277)

<a id="sym-1442157"></a>

## FKey::IsAnalog

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 82 · prototype

```
bool FKey::IsAnalog() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442278)

<a id="sym-1442158"></a>

## FKey::IsVirtual

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 83 · prototype

```
bool FKey::IsVirtual() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442279)

<a id="sym-1442159"></a>

## FKey::IsBindableInBlueprints

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 84 · prototype

```
bool FKey::IsBindableInBlueprints() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442280)

<a id="sym-1442160"></a>

## FKey::ShouldUpdateAxisWithoutSamples

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 85 · prototype

```
bool FKey::ShouldUpdateAxisWithoutSamples() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442281)

<a id="sym-1442161"></a>

## FKey::IsBindableToActions

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 86 · prototype

```
bool FKey::IsBindableToActions() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442282)

<a id="sym-1442162"></a>

## FKey::IsDeprecated

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 87 · prototype

```
bool FKey::IsDeprecated() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442283)

<a id="sym-1442163"></a>

## FKey::IsGesture

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 88 · prototype

```
bool FKey::IsGesture() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442284)

<a id="sym-1442164"></a>

## FKey::GetDisplayName

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 89 · prototype

```
FText FKey::GetDisplayName(bool bLongDisplayName=true) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442286)

<a id="sym-1442165"></a>

## FKey::ToString

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 90 · prototype

```
FString FKey::ToString() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442267)

<a id="sym-1442166"></a>

## FKey::GetFName

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 91 · prototype

```
FName FKey::GetFName() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442268)

<a id="sym-1442167"></a>

## FKey::GetMenuCategory

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 92 · prototype

```
FName FKey::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442287)

<a id="sym-1442168"></a>

## FKey::GetPairedAxis

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 93 · prototype

```
EPairedAxis FKey::GetPairedAxis() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442288)

<a id="sym-1442169"></a>

## FKey::GetPairedAxisKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 94 · prototype

```
FKey FKey::GetPairedAxisKey() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442289)

<a id="sym-1442170"></a>

## FKey::GetVirtualKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 95 · prototype

```
FKey FKey::GetVirtualKey() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442290)

<a id="sym-1442171"></a>

## FKey::IsSameResolvedKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 101 · prototype

```
bool FKey::IsSameResolvedKey(const FKey & Other) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442292)

Комментарий исходника

```
@param Other		The key to compare against
@return			True if this FKey's name or its virtual key name (if it has one) is the same as the other.
```

<a id="sym-1442172"></a>

## FKey::SerializeFromMismatchedTag

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 103 · prototype

```
bool FKey::SerializeFromMismatchedTag(struct FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442293)

<a id="sym-1442173"></a>

## FKey::ExportTextItem

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 104 · prototype

```
bool FKey::ExportTextItem(FString & ValueStr,FKey const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442294)

<a id="sym-1442174"></a>

## FKey::ImportTextItem

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 105 · prototype

```
bool FKey::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442295)

<a id="sym-1442175"></a>

## FKey::PostSerialize

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 106 · prototype

```
void FKey::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442296)

<a id="sym-1442176"></a>

## FKey::PostScriptConstruct

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 107 · prototype

```
void FKey::PostScriptConstruct()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442297)

<a id="sym-1442177"></a>

## operator ==

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 109 · function

```
bool operator ==(const FKey & KeyA,const FKey & KeyB)
```

Результат определяет оператор == для левого операнда KeyA.KeyName и правого операнда KeyB.KeyName.

AST · строки 109–109

```
109 Возвращает KeyA.KeyName == KeyB.KeyName
```

<a id="sym-1442178"></a>

## operator !=

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 110 · function

```
bool operator !=(const FKey & KeyA,const FKey & KeyB)
```

Результат определяет оператор != для левого операнда KeyA.KeyName и правого операнда KeyB.KeyName.

AST · строки 110–110

```
110 Возвращает KeyA.KeyName != KeyB.KeyName
```

<a id="sym-1442179"></a>

## operator <

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 111 · function

```
bool operator <(const FKey & KeyA,const FKey & KeyB)
```

Возвращает результат KeyA.KeyName.LexicalLess с аргументами KeyB.KeyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает KeyA.KeyName.LexicalLess(KeyB.KeyName)
```

<a id="sym-1442180"></a>

## GetTypeHash

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 112 · function

```
uint32 GetTypeHash(const FKey & Key)
```

Возвращает результат GetTypeHash с аргументами Key.KeyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает GetTypeHash(Key.KeyName)
```

<a id="sym-1442181"></a>

## FKey::ConditionalLookupKeyDetails

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 125 · prototype

```
void FKey::ConditionalLookupKeyDetails() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442291)

<a id="sym-1442182"></a>

## FKey::ResetKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 126 · prototype

```
void FKey::ResetKey()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442298)

<a id="sym-1442183"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 143 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FText,FGetKeyDisplayNameSignature,const FKey)
```

Явное объявление · строки 143–143

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FGetKeyDisplayNameSignature,const FKey). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1442184"></a>

## FKeyDetails::FKeyDetails

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 178 · prototype

```
FKeyDetails::FKeyDetails(const FKey InKey,const TAttribute<FText> & InLongDisplayName,const uint32 InKeyFlags=0,const FName InMenuCategory=NAME_None,const TAttribute<FText> & InShortDisplayName=TAttribute<FText> ())
```

[Разбор связанной реализации](symbols-1443.md#sym-1442252)

<a id="sym-1442185"></a>

## FKeyDetails::FKeyDetails

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 179 · prototype

```
FKeyDetails::FKeyDetails(const FKey InKey,const TAttribute<FText> & InLongDisplayName,const TAttribute<FText> & InShortDisplayName,const uint32 InKeyFlags=0,const FName InMenuCategory=NAME_None)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442251)

<a id="sym-1442186"></a>

## FKeyDetails::IsModifierKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 181 · function

```
bool FKeyDetails::IsModifierKey() const
```

Результат определяет оператор != для левого операнда bIsModifierKey и правого операнда 0.

AST · строки 181–181

```
181 Возвращает bIsModifierKey != 0
```

<a id="sym-1442187"></a>

## FKeyDetails::IsGamepadKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 182 · function

```
bool FKeyDetails::IsGamepadKey() const
```

Результат определяет оператор != для левого операнда bIsGamepadKey и правого операнда 0.

AST · строки 182–182

```
182 Возвращает bIsGamepadKey != 0
```

<a id="sym-1442188"></a>

## FKeyDetails::IsTouch

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 183 · function

```
bool FKeyDetails::IsTouch() const
```

Результат определяет оператор != для левого операнда bIsTouch и правого операнда 0.

AST · строки 183–183

```
183 Возвращает bIsTouch != 0
```

<a id="sym-1442189"></a>

## FKeyDetails::IsMouseButton

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 184 · function

```
bool FKeyDetails::IsMouseButton() const
```

Результат определяет оператор != для левого операнда bIsMouseButton и правого операнда 0.

AST · строки 184–184

```
184 Возвращает bIsMouseButton != 0
```

<a id="sym-1442190"></a>

## FKeyDetails::IsAxis1D

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 185 · function

```
bool FKeyDetails::IsAxis1D() const
```

Результат определяет оператор == для левого операнда AxisType и правого операнда EInputAxisType::Axis1D.

AST · строки 185–185

```
185 Возвращает AxisType == EInputAxisType::Axis1D
```

<a id="sym-1442191"></a>

## FKeyDetails::IsAxis2D

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 186 · function

```
bool FKeyDetails::IsAxis2D() const
```

Результат определяет оператор == для левого операнда AxisType и правого операнда EInputAxisType::Axis2D.

AST · строки 186–186

```
186 Возвращает AxisType == EInputAxisType::Axis2D
```

<a id="sym-1442192"></a>

## FKeyDetails::IsAxis3D

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 187 · function

```
bool FKeyDetails::IsAxis3D() const
```

Результат определяет оператор == для левого операнда AxisType и правого операнда EInputAxisType::Axis3D.

AST · строки 187–187

```
187 Возвращает AxisType == EInputAxisType::Axis3D
```

<a id="sym-1442193"></a>

## FKeyDetails::IsButtonAxis

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 188 · function

```
bool FKeyDetails::IsButtonAxis() const
```

Результат определяет оператор == для левого операнда AxisType и правого операнда EInputAxisType::Button.

AST · строки 188–188

```
188 Возвращает AxisType == EInputAxisType::Button
```

<a id="sym-1442194"></a>

## FKeyDetails::IsAnalog

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 189 · function

```
bool FKeyDetails::IsAnalog() const
```

AST · строки 189–189

```
189 Возвращает IsAxis1D() || IsAxis2D() || IsAxis3D()
```

<a id="sym-1442195"></a>

## FKeyDetails::IsDigital

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 190 · function

```
bool FKeyDetails::IsDigital() const
```

AST · строки 190–190

```
190 Возвращает !IsAnalog()
```

<a id="sym-1442196"></a>

## FKeyDetails::IsBindableInBlueprints

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 191 · function

```
bool FKeyDetails::IsBindableInBlueprints() const
```

Результат определяет оператор != для левого операнда bIsBindableInBlueprints и правого операнда 0.

AST · строки 191–191

```
191 Возвращает bIsBindableInBlueprints != 0
```

<a id="sym-1442197"></a>

## FKeyDetails::ShouldUpdateAxisWithoutSamples

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 192 · function

```
bool FKeyDetails::ShouldUpdateAxisWithoutSamples() const
```

Результат определяет оператор != для левого операнда bShouldUpdateAxisWithoutSamples и правого операнда 0.

AST · строки 192–192

```
192 Возвращает bShouldUpdateAxisWithoutSamples != 0
```

<a id="sym-1442198"></a>

## FKeyDetails::IsBindableToActions

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 193 · function

```
bool FKeyDetails::IsBindableToActions() const
```

Результат определяет оператор != для левого операнда bIsBindableToActions и правого операнда 0.

AST · строки 193–193

```
193 Возвращает bIsBindableToActions != 0
```

<a id="sym-1442199"></a>

## FKeyDetails::IsGesture

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 194 · function

```
bool FKeyDetails::IsGesture() const
```

Результат определяет оператор != для левого операнда bIsGesture и правого операнда 0.

AST · строки 194–194

```
194 Возвращает bIsGesture != 0
```

<a id="sym-1442200"></a>

## FKeyDetails::IsDeprecated

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 195 · function

```
bool FKeyDetails::IsDeprecated() const
```

Результат определяет оператор != для левого операнда bIsDeprecated и правого операнда 0.

AST · строки 195–195

```
195 Возвращает bIsDeprecated != 0
```

<a id="sym-1442201"></a>

## FKeyDetails::IsVirtual

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 196 · function

```
bool FKeyDetails::IsVirtual() const
```

Результат определяет оператор != для левого операнда bIsVirtual и правого операнда 0.

AST · строки 196–196

```
196 Возвращает bIsVirtual != 0
```

<a id="sym-1442202"></a>

## FKeyDetails::GetMenuCategory

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 197 · function

```
FName FKeyDetails::GetMenuCategory() const
```

AST · строки 197–197

```
197 Возвращает MenuCategory
```

<a id="sym-1442203"></a>

## FKeyDetails::GetDisplayName

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 198 · prototype

```
FText FKeyDetails::GetDisplayName(const bool bLongDisplayName=true) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442285)

<a id="sym-1442204"></a>

## FKeyDetails::GetKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 199 · function

```
const FKey & FKeyDetails::GetKey() const
```

Границы Ctags · строки 199–199

```
199 Возвращает Key
```

<a id="sym-1442205"></a>

## FKeyDetails::GetPairedAxis

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 202 · function

```
EPairedAxis FKeyDetails::GetPairedAxis() const
```

AST · строки 202–202

```
202 Возвращает PairedAxis
```

<a id="sym-1442206"></a>

## FKeyDetails::GetPairedAxisKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 203 · function

```
const FKey & FKeyDetails::GetPairedAxisKey() const
```

Границы Ctags · строки 203–203

```
203 Возвращает PairedAxisKey
```

<a id="sym-1442207"></a>

## FKeyDetails::GetVirtualKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 208 · function

```
const FKey & FKeyDetails::GetVirtualKey() const
```

Выбирает возвращаемое выражение по условию bIsVirtual. При истинном условии вычисляется VirtualKeyValue, при ложном — Key.

Границы Ctags · строки 208–208

```
208 Возвращает bIsVirtual ? VirtualKeyValue : Key
```

<a id="sym-1442208"></a>

## FKeyDetails::CommonInit

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 213 · prototype

```
void FKeyDetails::CommonInit(const uint32 InKeyFlags)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442253)

<a id="sym-1442209"></a>

## FTouchId::FTouchId

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 287 · prototype

```
FTouchId::FTouchId()
```

Явное объявление · строки 287–287

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442210"></a>

## FTouchId::FTouchId

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 289 · function

```
FTouchId::FTouchId(const FInputDeviceId InDeviceId,const ETouchIndex::Type InTouchIndex)
```

AST · строки 289–293

```
290 Инициализирует — : DeviceId(InDeviceId) , TouchIndex(InTouchIndex)
292 Пустое тело функции.
```

<a id="sym-1442211"></a>

## FTouchId::GetDeviceId

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 295 · function

```
FInputDeviceId FTouchId::GetDeviceId() const
```

AST · строки 295–298

```
297 Возвращает DeviceId
```

<a id="sym-1442212"></a>

## FTouchId::GetIndex

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 300 · function

```
ETouchIndex::Type FTouchId::GetIndex() const
```

AST · строки 300–303

```
302 Возвращает TouchIndex
```

<a id="sym-1442213"></a>

## FTouchId::operator ==

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 305 · prototype

```
bool FTouchId::operator ==(const FTouchId & Other) const
```

Явное объявление · строки 305–305

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1442214"></a>

## FTouchId::operator !=

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 307 · prototype

```
bool FTouchId::operator !=(const FTouchId & Other) const
```

Явное объявление · строки 307–307

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1442215"></a>

## FTouchId::IsValid

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 309 · function

```
bool FTouchId::IsValid() const
```

Возвращает результат DeviceId.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает DeviceId.IsValid()
```

<a id="sym-1442216"></a>

## GetTypeHash

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 314 · function

```
uint32 GetTypeHash(const FTouchId & Id)
```

AST · строки 314–317

```
316 Возвращает HashCombine(GetTypeHash(Id.DeviceId), GetTypeHash(static_cast<int32>(Id.TouchIndex)))
```

<a id="sym-1442217"></a>

## EKeys::Initialize

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 767 · prototype

```
void EKeys::Initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1442218"></a>

## EKeys::AddKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 768 · prototype

```
void EKeys::AddKey(const FKeyDetails & KeyDetails)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 533](symbols-1443.md#sym-1442254) · [строка 1003](symbols-1443.md#sym-1442256) · [строка 1028](symbols-1443.md#sym-1442257) · [строка 1573](symbols-1443.md#sym-1442300)

<a id="sym-1442219"></a>

## EKeys::AddPairedKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 770 · prototype

```
void EKeys::AddPairedKey(const FKeyDetails & PairedKeyDetails,FKey KeyX,FKey KeyY)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442256)

Комментарий исходника

```
Map the two provided keys to the X and Y axes of the paired key
```

<a id="sym-1442220"></a>

## EKeys::AddVirtualKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 771 · prototype

```
void EKeys::AddVirtualKey(const FKeyDetails & VirtualKeyDetails,const FKey & VirtualKeyValue)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442257)

<a id="sym-1442221"></a>

## EKeys::GetAllKeys

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 772 · prototype

```
void EKeys::GetAllKeys(TArray<FKey> & OutKeys)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442258)

<a id="sym-1442222"></a>

## EKeys::GetKeyDetails

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 773 · prototype

```
TSharedPtr<FKeyDetails> EKeys::GetKeyDetails(const FKey Key)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442260)

<a id="sym-1442223"></a>

## EKeys::RemoveKeysWithCategory

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 774 · prototype

```
void EKeys::RemoveKeysWithCategory(const FName InCategory)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442259)

<a id="sym-1442224"></a>

## EKeys::IsModifierKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 777 · function

```
bool EKeys::IsModifierKey(FKey Key)
```

Возвращает результат Key.IsModifierKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 777–777

```
777 Возвращает Key.IsModifierKey()
```

<a id="sym-1442225"></a>

## EKeys::IsGamepadKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 778 · function

```
bool EKeys::IsGamepadKey(FKey Key)
```

Возвращает результат Key.IsGamepadKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 778–778

```
778 Возвращает Key.IsGamepadKey()
```

<a id="sym-1442226"></a>

## EKeys::IsAxis

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 779 · function

```
bool EKeys::IsAxis(FKey Key)
```

Возвращает результат Key.IsAxis1D без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–779

```
779 Возвращает Key.IsAxis1D()
```

<a id="sym-1442227"></a>

## EKeys::IsBindableInBlueprints

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 780 · function

```
bool EKeys::IsBindableInBlueprints(const FKey Key)
```

Возвращает результат Key.IsBindableInBlueprints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–780

```
780 Возвращает Key.IsBindableInBlueprints()
```

<a id="sym-1442228"></a>

## EKeys::SetConsoleForGamepadLabels

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 781 · function

```
void EKeys::SetConsoleForGamepadLabels(const EConsoleForGamepadLabels::Type Console)
```

Выполняет присваивание ConsoleForGamepadLabels из Console. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 781–781

```
781 Записывает в ConsoleForGamepadLabels значение Console
```

<a id="sym-1442229"></a>

## EKeys::GetGamepadDisplayName

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 784 · prototype

```
FText EKeys::GetGamepadDisplayName(const FKey Key)
```

Комментарий исходника

```
Function that provides remapping for some gamepad keys in display windows
```

<a id="sym-1442230"></a>

## EKeys::AddMenuCategoryDisplayInfo

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 786 · prototype

```
void EKeys::AddMenuCategoryDisplayInfo(const FName CategoryName,const FText DisplayName,const FName PaletteIcon)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442261)

<a id="sym-1442231"></a>

## EKeys::GetMenuCategoryDisplayName

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 787 · prototype

```
FText EKeys::GetMenuCategoryDisplayName(const FName CategoryName)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442262)

<a id="sym-1442232"></a>

## EKeys::GetMenuCategoryPaletteIcon

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 788 · prototype

```
FName EKeys::GetMenuCategoryPaletteIcon(const FName CategoryName)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442263)

<a id="sym-1442233"></a>

## EKeys::FPairedKeyDetails::FPairedKeyDetails

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 797 · function

```
EKeys::FPairedKeyDetails::FPairedKeyDetails(TSharedPtr<FKeyDetails> XDetails,TSharedPtr<FKeyDetails> YDetails)
```

AST · строки 797–800

```
798 Инициализирует — : XKeyDetails(XDetails) , YKeyDetails(YDetails)
800 Пустое тело функции.
```

<a id="sym-1442234"></a>

## EKeys::GetPairedKeyDetails

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 806 · prototype

```
FPairedKeyDetails * EKeys::GetPairedKeyDetails(const FKey & PairedKey)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442264)

<a id="sym-1442235"></a>

## FInputKeyManager::Get

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 850 · prototype

```
FInputKeyManager & FInputKeyManager::Get()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442299)

<a id="sym-1442236"></a>

## FInputKeyManager::GetCodesFromKey

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 852 · prototype

```
void FInputKeyManager::GetCodesFromKey(const FKey Key,const uint32 * & KeyCode,const uint32 * & CharCode) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442302)

<a id="sym-1442237"></a>

## FInputKeyManager::GetKeyFromCodes

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 858 · prototype

```
FKey FInputKeyManager::GetKeyFromCodes(const uint32 KeyCode,const uint32 CharCode) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442301)

Комментарий исходника

```
Retrieves the key mapped to the specified character code.
@param KeyCode	The key code to get the name for.
```

<a id="sym-1442238"></a>

## FInputKeyManager::InitKeyMappings

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 859 · prototype

```
void FInputKeyManager::InitKeyMappings()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442300)

<a id="sym-1442239"></a>

## FInputKeyManager::FInputKeyManager

Source/Runtime/InputCore/Classes/InputCoreTypes.h, строка 861 · function

```
FInputKeyManager::FInputKeyManager()
```

Передаёт управление InitKeyMappings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 861–864

```
863 Вызывает InitKeyMappings()
```

<a id="sym-1442240"></a>

## FAndroidPlatformInput::GetCharKeyMap

Source/Runtime/InputCore/Private/Android/AndroidPlatformInput.cpp, строка 7 · function

```
uint32 FAndroidPlatformInput::GetCharKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

AST · строки 7–137

```
9 Ветка препроцессора — #if USE_ANDROID_INPUT
11   Операция — #define ADDKEYMAP(KeyCode, KeyName) if (NumMappings<MaxMappings) { KeyCodes[NumMappings]=KeyCode; if(KeyNames) { KeyNames[NumMappings]=KeyName; } ++NumMappings; };
13   Объявляет — uint32 NumMappings = 0;
15   Если ( KeyCodes && (MaxMappings > 0) )
17     Вызывает ADDKEYMAP( AKEYCODE_0, TEXT("Zero") )
18     Вызывает ADDKEYMAP( AKEYCODE_1, TEXT("One") )
19     Вызывает ADDKEYMAP( AKEYCODE_2, TEXT("Two") )
20     Вызывает ADDKEYMAP( AKEYCODE_3, TEXT("Three") )
21     Вызывает ADDKEYMAP( AKEYCODE_4, TEXT("Four") )
22     Вызывает ADDKEYMAP( AKEYCODE_5, TEXT("Five") )
23     Вызывает ADDKEYMAP( AKEYCODE_6, TEXT("Six") )
24     Вызывает ADDKEYMAP( AKEYCODE_7, TEXT("Seven") )
25     Вызывает ADDKEYMAP( AKEYCODE_8, TEXT("Eight") )
26     Вызывает ADDKEYMAP( AKEYCODE_9, TEXT("Nine") )
28     Вызывает ADDKEYMAP( AKEYCODE_A, TEXT("A") )
29     Вызывает ADDKEYMAP( AKEYCODE_B, TEXT("B") )
30     Вызывает ADDKEYMAP( AKEYCODE_C, TEXT("C") )
31     Вызывает ADDKEYMAP( AKEYCODE_D, TEXT("D") )
32     Вызывает ADDKEYMAP( AKEYCODE_E, TEXT("E") )
33     Вызывает ADDKEYMAP( AKEYCODE_F, TEXT("F") )
34     Вызывает ADDKEYMAP( AKEYCODE_G, TEXT("G") )
35     Вызывает ADDKEYMAP( AKEYCODE_H, TEXT("H") )
36     Вызывает ADDKEYMAP( AKEYCODE_I, TEXT("I") )
37     Вызывает ADDKEYMAP( AKEYCODE_J, TEXT("J") )
38     Вызывает ADDKEYMAP( AKEYCODE_K, TEXT("K") )
39     Вызывает ADDKEYMAP( AKEYCODE_L, TEXT("L") )
40     Вызывает ADDKEYMAP( AKEYCODE_M, TEXT("M") )
41     Вызывает ADDKEYMAP( AKEYCODE_N, TEXT("N") )
42     Вызывает ADDKEYMAP( AKEYCODE_O, TEXT("O") )
43     Вызывает ADDKEYMAP( AKEYCODE_P, TEXT("P") )
44     Вызывает ADDKEYMAP( AKEYCODE_Q, TEXT("Q") )
45     Вызывает ADDKEYMAP( AKEYCODE_R, TEXT("R") )
46     Вызывает ADDKEYMAP( AKEYCODE_S, TEXT("S") )
47     Вызывает ADDKEYMAP( AKEYCODE_T, TEXT("T") )
48     Вызывает ADDKEYMAP( AKEYCODE_U, TEXT("U") )
49     Вызывает ADDKEYMAP( AKEYCODE_V, TEXT("V") )
50     Вызывает ADDKEYMAP( AKEYCODE_W, TEXT("W") )
51     Вызывает ADDKEYMAP( AKEYCODE_X, TEXT("X") )
52     Вызывает ADDKEYMAP( AKEYCODE_Y, TEXT("Y") )
53     Вызывает ADDKEYMAP( AKEYCODE_Z, TEXT("Z") )
55     Вызывает ADDKEYMAP( AKEYCODE_SEMICOLON, TEXT("Semicolon") )
56     Вызывает ADDKEYMAP( AKEYCODE_EQUALS, TEXT("Equals") )
57     Вызывает ADDKEYMAP( AKEYCODE_COMMA, TEXT("Comma") )
59     Вызывает ADDKEYMAP( AKEYCODE_PERIOD, TEXT("Period") )
60     Вызывает ADDKEYMAP( AKEYCODE_SLASH, TEXT("Slash") )
61     Вызывает ADDKEYMAP( AKEYCODE_GRAVE, TEXT("Tilde") )
62     Вызывает ADDKEYMAP( AKEYCODE_LEFT_BRACKET, TEXT("LeftBracket") )
63     Вызывает ADDKEYMAP( AKEYCODE_BACKSLASH, TEXT("Backslash") )
64     Вызывает ADDKEYMAP( AKEYCODE_RIGHT_BRACKET, TEXT("RightBracket") )
65     Вызывает ADDKEYMAP( AKEYCODE_APOSTROPHE, TEXT("Quote") )
66     Вызывает ADDKEYMAP( AKEYCODE_SPACE, TEXT("SpaceBar") )
75     Вызывает ADDKEYMAP( AKEYCODE_DEL, TEXT("BackSpace") )
76     Вызывает ADDKEYMAP( AKEYCODE_TAB, TEXT("Tab") )
77     Вызывает ADDKEYMAP( AKEYCODE_ENTER, TEXT("Enter") )
78     Вызывает ADDKEYMAP( AKEYCODE_BREAK, TEXT("Pause") )
81     Вызывает ADDKEYMAP( AKEYCODE_BACK, TEXT("Escape") )
82     Вызывает ADDKEYMAP( AKEYCODE_SPACE, TEXT("SpaceBar") )
83     Вызывает ADDKEYMAP( AKEYCODE_PAGE_UP, TEXT("PageUp") )
84     Вызывает ADDKEYMAP( AKEYCODE_PAGE_DOWN, TEXT("PageDown") )
94     Вызывает ADDKEYMAP( AKEYCODE_FORWARD_DEL, TEXT("Delete") )
96     Вызывает ADDKEYMAP( AKEYCODE_STAR, TEXT("Multiply") )
97     Вызывает ADDKEYMAP( AKEYCODE_PLUS, TEXT("Add") )
98     Вызывает ADDKEYMAP( AKEYCODE_MINUS, TEXT("Subtract") )
99     Вызывает ADDKEYMAP( AKEYCODE_COMMA, TEXT("Decimal") )
102     Вызывает ADDKEYMAP( AKEYCODE_F1, TEXT("F1") )
103     Вызывает ADDKEYMAP( AKEYCODE_F2, TEXT("F2") )
104     Вызывает ADDKEYMAP( AKEYCODE_F3, TEXT("F3") )
105     Вызывает ADDKEYMAP( AKEYCODE_F4, TEXT("F4") )
106     Вызывает ADDKEYMAP( AKEYCODE_F5, TEXT("F5") )
107     Вызывает ADDKEYMAP( AKEYCODE_F6, TEXT("F6") )
108     Вызывает ADDKEYMAP( AKEYCODE_F7, TEXT("F7") )
109     Вызывает ADDKEYMAP( AKEYCODE_F8, TEXT("F8") )
110     Вызывает ADDKEYMAP( AKEYCODE_F9, TEXT("F9") )
111     Вызывает ADDKEYMAP( AKEYCODE_F10, TEXT("F10") )
112     Вызывает ADDKEYMAP( AKEYCODE_F11, TEXT("F11") )
113     Вызывает ADDKEYMAP( AKEYCODE_F12, TEXT("F12") )
119     Вызывает ADDKEYMAP( AKEYCODE_SHIFT_LEFT, TEXT("LeftShift") )
120     Вызывает ADDKEYMAP( AKEYCODE_SHIFT_RIGHT, TEXT("RightShift") )
121     Вызывает ADDKEYMAP( AKEYCODE_CTRL_LEFT, TEXT("LeftControl") )
122     Вызывает ADDKEYMAP( AKEYCODE_CTRL_RIGHT, TEXT("RightControl") )
123     Вызывает ADDKEYMAP( AKEYCODE_ALT_LEFT, TEXT("LeftAlt") )
124     Вызывает ADDKEYMAP( AKEYCODE_ALT_RIGHT, TEXT("RightAlt") )
125     Вызывает ADDKEYMAP( AKEYCODE_META_LEFT, TEXT("LeftCommand") )
126     Вызывает ADDKEYMAP( AKEYCODE_META_RIGHT, TEXT("RightCommand") )
129   Вызывает check(NumMappings < MaxMappings)
130   Возвращает NumMappings
131   Операция — #undef ADDKEYMAP
133   Ветка препроцессора — #else
135     Возвращает FGenericPlatformInput::GetStandardPrintableKeyMap(KeyCodes, KeyNames, MaxMappings, true, true)
```

<a id="sym-1442241"></a>

## FAndroidPlatformInput::GetKeyMap

Source/Runtime/InputCore/Private/Android/AndroidPlatformInput.cpp, строка 139 · function

```
uint32 FAndroidPlatformInput::GetKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

AST · строки 139–278

```
141 Ветка препроцессора — #if USE_ANDROID_INPUT
143   Операция — #define ADDKEYMAP(KeyCode, KeyName) if (NumMappings<MaxMappings) { KeyCodes[NumMappings]=KeyCode; if(KeyNames) { KeyNames[NumMappings]=KeyName; } ++NumMappings; };
145   Объявляет — uint32 NumMappings = 0;
147   Если ( KeyCodes && (MaxMappings > 0) )
149     Вызывает ADDKEYMAP( AKEYCODE_0, TEXT("Zero") )
150     Вызывает ADDKEYMAP( AKEYCODE_1, TEXT("One") )
151     Вызывает ADDKEYMAP( AKEYCODE_2, TEXT("Two") )
152     Вызывает ADDKEYMAP( AKEYCODE_3, TEXT("Three") )
153     Вызывает ADDKEYMAP( AKEYCODE_4, TEXT("Four") )
154     Вызывает ADDKEYMAP( AKEYCODE_5, TEXT("Five") )
155     Вызывает ADDKEYMAP( AKEYCODE_6, TEXT("Six") )
156     Вызывает ADDKEYMAP( AKEYCODE_7, TEXT("Seven") )
157     Вызывает ADDKEYMAP( AKEYCODE_8, TEXT("Eight") )
158     Вызывает ADDKEYMAP( AKEYCODE_9, TEXT("Nine") )
160     Вызывает ADDKEYMAP( AKEYCODE_A, TEXT("A") )
161     Вызывает ADDKEYMAP( AKEYCODE_B, TEXT("B") )
162     Вызывает ADDKEYMAP( AKEYCODE_C, TEXT("C") )
163     Вызывает ADDKEYMAP( AKEYCODE_D, TEXT("D") )
164     Вызывает ADDKEYMAP( AKEYCODE_E, TEXT("E") )
165     Вызывает ADDKEYMAP( AKEYCODE_F, TEXT("F") )
166     Вызывает ADDKEYMAP( AKEYCODE_G, TEXT("G") )
167     Вызывает ADDKEYMAP( AKEYCODE_H, TEXT("H") )
168     Вызывает ADDKEYMAP( AKEYCODE_I, TEXT("I") )
169     Вызывает ADDKEYMAP( AKEYCODE_J, TEXT("J") )
170     Вызывает ADDKEYMAP( AKEYCODE_K, TEXT("K") )
171     Вызывает ADDKEYMAP( AKEYCODE_L, TEXT("L") )
172     Вызывает ADDKEYMAP( AKEYCODE_M, TEXT("M") )
173     Вызывает ADDKEYMAP( AKEYCODE_N, TEXT("N") )
174     Вызывает ADDKEYMAP( AKEYCODE_O, TEXT("O") )
175     Вызывает ADDKEYMAP( AKEYCODE_P, TEXT("P") )
176     Вызывает ADDKEYMAP( AKEYCODE_Q, TEXT("Q") )
177     Вызывает ADDKEYMAP( AKEYCODE_R, TEXT("R") )
178     Вызывает ADDKEYMAP( AKEYCODE_S, TEXT("S") )
179     Вызывает ADDKEYMAP( AKEYCODE_T, TEXT("T") )
180     Вызывает ADDKEYMAP( AKEYCODE_U, TEXT("U") )
181     Вызывает ADDKEYMAP( AKEYCODE_V, TEXT("V") )
182     Вызывает ADDKEYMAP( AKEYCODE_W, TEXT("W") )
183     Вызывает ADDKEYMAP( AKEYCODE_X, TEXT("X") )
184     Вызывает ADDKEYMAP( AKEYCODE_Y, TEXT("Y") )
185     Вызывает ADDKEYMAP( AKEYCODE_Z, TEXT("Z") )
187     Вызывает ADDKEYMAP( AKEYCODE_SEMICOLON, TEXT("Semicolon") )
188     Вызывает ADDKEYMAP( AKEYCODE_EQUALS, TEXT("Equals") )
189     Вызывает ADDKEYMAP( AKEYCODE_COMMA, TEXT("Comma") )
191     Вызывает ADDKEYMAP( AKEYCODE_PERIOD, TEXT("Period") )
192     Вызывает ADDKEYMAP( AKEYCODE_SLASH, TEXT("Slash") )
193     Вызывает ADDKEYMAP( AKEYCODE_GRAVE, TEXT("Tilde") )
194     Вызывает ADDKEYMAP( AKEYCODE_LEFT_BRACKET, TEXT("LeftBracket") )
195     Вызывает ADDKEYMAP( AKEYCODE_BACKSLASH, TEXT("Backslash") )
196     Вызывает ADDKEYMAP( AKEYCODE_RIGHT_BRACKET, TEXT("RightBracket") )
197     Вызывает ADDKEYMAP( AKEYCODE_APOSTROPHE, TEXT("Quote") )
198     Вызывает ADDKEYMAP( AKEYCODE_SPACE, TEXT("SpaceBar") )
204     Вызывает ADDKEYMAP( AKEYCODE_BUTTON_THUMBL, TEXT("ThumbMouseButton") )
205     Вызывает ADDKEYMAP( AKEYCODE_BUTTON_THUMBR, TEXT("ThumbMouseButton2") )
207     Вызывает ADDKEYMAP( AKEYCODE_DEL, TEXT("BackSpace") )
208     Вызывает ADDKEYMAP( AKEYCODE_TAB, TEXT("Tab") )
209     Вызывает ADDKEYMAP( AKEYCODE_ENTER, TEXT("Enter") )
213     Вызывает ADDKEYMAP( AKEYCODE_BACK, TEXT("Escape") )
214     Вызывает ADDKEYMAP( AKEYCODE_SPACE, TEXT("SpaceBar") )
215     Вызывает ADDKEYMAP( AKEYCODE_PAGE_UP, TEXT("PageUp") )
216     Вызывает ADDKEYMAP( AKEYCODE_PAGE_DOWN, TEXT("PageDown") )
220     Вызывает ADDKEYMAP( AKEYCODE_DPAD_LEFT, TEXT("Left") )
221     Вызывает ADDKEYMAP( AKEYCODE_DPAD_UP, TEXT("Up") )
222     Вызывает ADDKEYMAP( AKEYCODE_DPAD_RIGHT, TEXT("Right") )
223     Вызывает ADDKEYMAP( AKEYCODE_DPAD_DOWN, TEXT("Down") )
228     Вызывает ADDKEYMAP( AKEYCODE_AT, TEXT("At"))
229     Вызывает ADDKEYMAP( AKEYCODE_POUND, TEXT("Pound"))
231     Вызывает ADDKEYMAP( AKEYCODE_STAR, TEXT("Multiply") )
232     Вызывает ADDKEYMAP( AKEYCODE_PLUS, TEXT("Add") )
233     Вызывает ADDKEYMAP( AKEYCODE_MINUS, TEXT("Subtract") )
234     Вызывает ADDKEYMAP( AKEYCODE_COMMA, TEXT("Decimal") )
250     Вызывает ADDKEYMAP( AKEYCODE_NUM, TEXT("NumLock") )
254     Вызывает ADDKEYMAP( AKEYCODE_SHIFT_LEFT, TEXT("LeftShift") )
255     Вызывает ADDKEYMAP( AKEYCODE_SHIFT_RIGHT, TEXT("RightShift") )
256     Вызывает ADDKEYMAP( AKEYCODE_CTRL_LEFT, TEXT("LeftControl") )
257     Вызывает ADDKEYMAP( AKEYCODE_CTRL_RIGHT, TEXT("RightControl") )
258     Вызывает ADDKEYMAP( AKEYCODE_ALT_LEFT, TEXT("LeftAlt") )
259     Вызывает ADDKEYMAP( AKEYCODE_ALT_RIGHT, TEXT("RightAlt") )
263     Вызывает ADDKEYMAP(AKEYCODE_BACK, TEXT("Android_Back"))
264     Вызывает ADDKEYMAP(AKEYCODE_VOLUME_UP, TEXT("Android_Volume_Up"))
265     Вызывает ADDKEYMAP(AKEYCODE_VOLUME_DOWN, TEXT("Android_Volume_Down"))
266     Вызывает ADDKEYMAP(AKEYCODE_MENU, TEXT("Android_Menu"))
270   Вызывает check(NumMappings < MaxMappings)
271   Возвращает NumMappings
272   Операция — #undef ADDKEYMAP
274   Ветка препроцессора — #else
276     Возвращает 0
```

<a id="sym-1442242"></a>

## FGenericPlatformInput::GetStandardPrintableKeyMap

Source/Runtime/InputCore/Private/GenericPlatform/GenericPlatformInput.cpp, строка 5 · function

```
uint32 FGenericPlatformInput::GetStandardPrintableKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings,bool bMapUppercaseKeys,bool bMapLowercaseKeys)
```

AST · строки 5–116

```
7 Объявляет — uint32 NumMappings = 0;
9 Операция — #define ADDKEYMAP(KeyCode, KeyName) if (NumMappings<MaxMappings) { KeyCodes[NumMappings]=KeyCode; KeyNames[NumMappings]=KeyName; ++NumMappings; };
11 Вызывает ADDKEYMAP( '0', TEXT("Zero") )
12 Вызывает ADDKEYMAP( '1', TEXT("One") )
13 Вызывает ADDKEYMAP( '2', TEXT("Two") )
14 Вызывает ADDKEYMAP( '3', TEXT("Three") )
15 Вызывает ADDKEYMAP( '4', TEXT("Four") )
16 Вызывает ADDKEYMAP( '5', TEXT("Five") )
17 Вызывает ADDKEYMAP( '6', TEXT("Six") )
18 Вызывает ADDKEYMAP( '7', TEXT("Seven") )
19 Вызывает ADDKEYMAP( '8', TEXT("Eight") )
20 Вызывает ADDKEYMAP( '9', TEXT("Nine") )
23 Если (bMapUppercaseKeys)
25   Вызывает ADDKEYMAP( 'A', TEXT("A") )
26   Вызывает ADDKEYMAP( 'B', TEXT("B") )
27   Вызывает ADDKEYMAP( 'C', TEXT("C") )
28   Вызывает ADDKEYMAP( 'D', TEXT("D") )
29   Вызывает ADDKEYMAP( 'E', TEXT("E") )
30   Вызывает ADDKEYMAP( 'F', TEXT("F") )
31   Вызывает ADDKEYMAP( 'G', TEXT("G") )
32   Вызывает ADDKEYMAP( 'H', TEXT("H") )
33   Вызывает ADDKEYMAP( 'I', TEXT("I") )
34   Вызывает ADDKEYMAP( 'J', TEXT("J") )
35   Вызывает ADDKEYMAP( 'K', TEXT("K") )
36   Вызывает ADDKEYMAP( 'L', TEXT("L") )
37   Вызывает ADDKEYMAP( 'M', TEXT("M") )
38   Вызывает ADDKEYMAP( 'N', TEXT("N") )
39   Вызывает ADDKEYMAP( 'O', TEXT("O") )
40   Вызывает ADDKEYMAP( 'P', TEXT("P") )
41   Вызывает ADDKEYMAP( 'Q', TEXT("Q") )
42   Вызывает ADDKEYMAP( 'R', TEXT("R") )
43   Вызывает ADDKEYMAP( 'S', TEXT("S") )
44   Вызывает ADDKEYMAP( 'T', TEXT("T") )
45   Вызывает ADDKEYMAP( 'U', TEXT("U") )
46   Вызывает ADDKEYMAP( 'V', TEXT("V") )
47   Вызывает ADDKEYMAP( 'W', TEXT("W") )
48   Вызывает ADDKEYMAP( 'X', TEXT("X") )
49   Вызывает ADDKEYMAP( 'Y', TEXT("Y") )
50   Вызывает ADDKEYMAP( 'Z', TEXT("Z") )
53 Если (bMapLowercaseKeys)
55   Вызывает ADDKEYMAP( 'a', TEXT("A") )
56   Вызывает ADDKEYMAP( 'b', TEXT("B") )
57   Вызывает ADDKEYMAP( 'c', TEXT("C") )
58   Вызывает ADDKEYMAP( 'd', TEXT("D") )
59   Вызывает ADDKEYMAP( 'e', TEXT("E") )
60   Вызывает ADDKEYMAP( 'f', TEXT("F") )
61   Вызывает ADDKEYMAP( 'g', TEXT("G") )
62   Вызывает ADDKEYMAP( 'h', TEXT("H") )
63   Вызывает ADDKEYMAP( 'i', TEXT("I") )
64   Вызывает ADDKEYMAP( 'j', TEXT("J") )
65   Вызывает ADDKEYMAP( 'k', TEXT("K") )
66   Вызывает ADDKEYMAP( 'l', TEXT("L") )
67   Вызывает ADDKEYMAP( 'm', TEXT("M") )
68   Вызывает ADDKEYMAP( 'n', TEXT("N") )
69   Вызывает ADDKEYMAP( 'o', TEXT("O") )
70   Вызывает ADDKEYMAP( 'p', TEXT("P") )
71   Вызывает ADDKEYMAP( 'q', TEXT("Q") )
72   Вызывает ADDKEYMAP( 'r', TEXT("R") )
73   Вызывает ADDKEYMAP( 's', TEXT("S") )
74   Вызывает ADDKEYMAP( 't', TEXT("T") )
75   Вызывает ADDKEYMAP( 'u', TEXT("U") )
76   Вызывает ADDKEYMAP( 'v', TEXT("V") )
77   Вызывает ADDKEYMAP( 'w', TEXT("W") )
78   Вызывает ADDKEYMAP( 'x', TEXT("X") )
79   Вызывает ADDKEYMAP( 'y', TEXT("Y") )
80   Вызывает ADDKEYMAP( 'z', TEXT("Z") )
83 Вызывает ADDKEYMAP( ';', TEXT("Semicolon") )
84 Вызывает ADDKEYMAP( '=', TEXT("Equals") )
85 Вызывает ADDKEYMAP( ',', TEXT("Comma") )
86 Вызывает ADDKEYMAP( '-', TEXT("Hyphen") )
87 Вызывает ADDKEYMAP( '.', TEXT("Period") )
88 Вызывает ADDKEYMAP( '/', TEXT("Slash") )
89 Вызывает ADDKEYMAP( '`', TEXT("Tilde") )
90 Вызывает ADDKEYMAP( '[', TEXT("LeftBracket") )
91 Вызывает ADDKEYMAP( '\\', TEXT("Backslash") )
92 Вызывает ADDKEYMAP( ']', TEXT("RightBracket") )
93 Вызывает ADDKEYMAP( '\'', TEXT("Apostrophe") )
94 Вызывает ADDKEYMAP(' ', TEXT("SpaceBar"))
97 Вызывает ADDKEYMAP( '&', TEXT("Ampersand") )
98 Вызывает ADDKEYMAP( '*', TEXT("Asterix") )
99 Вызывает ADDKEYMAP( '^', TEXT("Caret") )
100 Вызывает ADDKEYMAP( ':', TEXT("Colon") )
101 Вызывает ADDKEYMAP( '$', TEXT("Dollar") )
102 Вызывает ADDKEYMAP( '!', TEXT("Exclamation") )
103 Вызывает ADDKEYMAP( '(', TEXT("LeftParantheses") )
104 Вызывает ADDKEYMAP( ')', TEXT("RightParantheses") )
105 Вызывает ADDKEYMAP( '"', TEXT("Quote") )
106 Вызывает ADDKEYMAP( '_', TEXT("Underscore") )
107 Вызывает ADDKEYMAP( 224, TEXT("A_AccentGrave") )
108 Вызывает ADDKEYMAP( 231, TEXT("C_Cedille") )
109 Вызывает ADDKEYMAP( 233, TEXT("E_AccentAigu") )
110 Вызывает ADDKEYMAP( 232, TEXT("E_AccentGrave") )
111 Вызывает ADDKEYMAP( 167, TEXT("Section") )
113 Операция — #undef ADDKEYMAP
115 Возвращает NumMappings
```

<a id="sym-1442243"></a>

## FIOSPlatformInput::GetKeyMap

Source/Runtime/InputCore/Private/IOS/IOSPlatformInput.cpp, строка 7 · function

```
uint32 FIOSPlatformInput::GetKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

AST · строки 7–82

```
9 Операция — #define ADDKEYMAP(KeyCode, KeyName) if (NumMappings<MaxMappings) { KeyCodes[NumMappings]=static_cast<uint32>(KeyCode); KeyNames[NumMappings]=KeyName; ++NumMappings; };
11 Объявляет — uint32 NumMappings = 0;
13 Объявляет — using namespace IOS;
15 Если (KeyCodes && KeyNames && (MaxMappings > 0))
17   Вызывает ADDKEYMAP(EUnrealKeyCode::Enter, TEXT("Enter"))
18   Вызывает ADDKEYMAP(EUnrealKeyCode::Backspace, TEXT("BackSpace"))
19   Вызывает ADDKEYMAP(EUnrealKeyCode::Escape, TEXT("Escape"))
20   Вызывает ADDKEYMAP(EUnrealKeyCode::SpaceBar, TEXT("SpaceBar"))
21   Вызывает ADDKEYMAP(EUnrealKeyCode::Tab, TEXT("Tab"))
23   Вызывает ADDKEYMAP(EUnrealKeyCode::Left, TEXT("Left"))
24   Вызывает ADDKEYMAP(EUnrealKeyCode::Right, TEXT("Right"))
25   Вызывает ADDKEYMAP(EUnrealKeyCode::Down, TEXT("Down"))
26   Вызывает ADDKEYMAP(EUnrealKeyCode::Up, TEXT("Up"))
28   Вызывает ADDKEYMAP(EUnrealKeyCode::LeftControl, TEXT("LeftControl"))
29   Вызывает ADDKEYMAP(EUnrealKeyCode::LeftShift, TEXT("LeftShift"))
30   Вызывает ADDKEYMAP(EUnrealKeyCode::LeftAlt, TEXT("LeftAlt"))
31   Вызывает ADDKEYMAP(EUnrealKeyCode::LeftCommand, TEXT("LeftCommand"))
32   Вызывает ADDKEYMAP(EUnrealKeyCode::CapsLock, TEXT("CapsLock"))
33   Вызывает ADDKEYMAP(EUnrealKeyCode::RightControl, TEXT("RightControl"))
34   Вызывает ADDKEYMAP(EUnrealKeyCode::RightShift, TEXT("RightShift"))
35   Вызывает ADDKEYMAP(EUnrealKeyCode::RightAlt, TEXT("RightAlt"))
36   Вызывает ADDKEYMAP(EUnrealKeyCode::RightCommand, TEXT("RightCommand"))
38   Вызывает ADDKEYMAP(EUnrealKeyCode::F1, TEXT("F1"))
39   Вызывает ADDKEYMAP(EUnrealKeyCode::F2, TEXT("F2"))
40   Вызывает ADDKEYMAP(EUnrealKeyCode::F3, TEXT("F3"))
41   Вызывает ADDKEYMAP(EUnrealKeyCode::F4, TEXT("F4"))
42   Вызывает ADDKEYMAP(EUnrealKeyCode::F5, TEXT("F5"))
43   Вызывает ADDKEYMAP(EUnrealKeyCode::F6, TEXT("F6"))
44   Вызывает ADDKEYMAP(EUnrealKeyCode::F7, TEXT("F7"))
45   Вызывает ADDKEYMAP(EUnrealKeyCode::F8, TEXT("F8"))
46   Вызывает ADDKEYMAP(EUnrealKeyCode::F9, TEXT("F9"))
47   Вызывает ADDKEYMAP(EUnrealKeyCode::F10, TEXT("F10"))
48   Вызывает ADDKEYMAP(EUnrealKeyCode::F11, TEXT("F11"))
49   Вызывает ADDKEYMAP(EUnrealKeyCode::F12, TEXT("F12"))
51   Вызывает ADDKEYMAP(EUnrealKeyCode::Pause, TEXT("Pause") )
52   Вызывает ADDKEYMAP(EUnrealKeyCode::NumLock, TEXT("NumLock") )
53   Вызывает ADDKEYMAP(EUnrealKeyCode::ScrollLock, TEXT("ScrollLock") )
55   Вызывает ADDKEYMAP(EUnrealKeyCode::PageUp, TEXT("PageUp") )
56   Вызывает ADDKEYMAP(EUnrealKeyCode::PageDown, TEXT("PageDown") )
57   Вызывает ADDKEYMAP(EUnrealKeyCode::End, TEXT("End") )
58   Вызывает ADDKEYMAP(EUnrealKeyCode::Home, TEXT("Home") )
59   Вызывает ADDKEYMAP(EUnrealKeyCode::Delete, TEXT("Delete") )
60   Вызывает ADDKEYMAP(EUnrealKeyCode::Insert, TEXT("Insert") )
62   Вызывает ADDKEYMAP(EUnrealKeyCode::NumPad0, TEXT("NumPadZero") )
63   Вызывает ADDKEYMAP(EUnrealKeyCode::NumPad1, TEXT("NumPadOne") )
64   Вызывает ADDKEYMAP(EUnrealKeyCode::NumPad2, TEXT("NumPadTwo") )
65   Вызывает ADDKEYMAP(EUnrealKeyCode::NumPad3, TEXT("NumPadThree") )
66   Вызывает ADDKEYMAP(EUnrealKeyCode::NumPad4, TEXT("NumPadFour") )
67   Вызывает ADDKEYMAP(EUnrealKeyCode::NumPad5, TEXT("NumPadFive") )
68   Вызывает ADDKEYMAP(EUnrealKeyCode::NumPad6, TEXT("NumPadSix") )
69   Вызывает ADDKEYMAP(EUnrealKeyCode::NumPad7, TEXT("NumPadSeven") )
70   Вызывает ADDKEYMAP(EUnrealKeyCode::NumPad8, TEXT("NumPadEight") )
71   Вызывает ADDKEYMAP(EUnrealKeyCode::NumPad9, TEXT("NumPadNine") )
73   Вызывает ADDKEYMAP(EUnrealKeyCode::Multiply, TEXT("Multiply") )
74   Вызывает ADDKEYMAP(EUnrealKeyCode::Add, TEXT("Add") )
75   Вызывает ADDKEYMAP(EUnrealKeyCode::Subtract, TEXT("Subtract") )
76   Вызывает ADDKEYMAP(EUnrealKeyCode::Decimal, TEXT("Decimal") )
77   Вызывает ADDKEYMAP(EUnrealKeyCode::Divide, TEXT("Divide") )
79 Возвращает NumMappings
81 Операция — #undef ADDKEYMAP
```

<a id="sym-1442244"></a>

## FIOSPlatformInput::GetCharKeyMap

Source/Runtime/InputCore/Private/IOS/IOSPlatformInput.cpp, строка 84 · function

```
uint32 FIOSPlatformInput::GetCharKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

Возвращает результат FGenericPlatformInput::GetStandardPrintableKeyMap с аргументами KeyCodes, KeyNames, MaxMappings, true, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FGenericPlatformInput::GetStandardPrintableKeyMap(KeyCodes, KeyNames, MaxMappings, true, true)
```

<a id="sym-1442245"></a>

## IMPLEMENT_MODULE

Source/Runtime/InputCore/Private/InputCore.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FInputCoreModule,InputCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1442246"></a>

## FInputCoreModule::StartupModule

Source/Runtime/InputCore/Private/InputCoreModule.cpp, строка 5 · function

```
void FInputCoreModule::StartupModule()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-1442247"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogInput)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1442248"></a>

## LLM_DEFINE_TAG

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 12 · prototype

```
LLM_DEFINE_TAG(InputCore_EKeys)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1442249"></a>

## LLM_DEFINE_TAG

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 13 · prototype

```
LLM_DEFINE_TAG(InputCore_KeyManager)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1442250"></a>

## EKeys::Invalid

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 414 · prototype

```
const FKey EKeys::Invalid(NAME_None)
```

Реализация для этой записи пока не установлена.

<a id="sym-1442251"></a>

## FKeyDetails::FKeyDetails

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 435 · function

```
FKeyDetails::FKeyDetails(const FKey InKey,const TAttribute<FText> & InLongDisplayName,const TAttribute<FText> & InShortDisplayName,const uint32 InKeyFlags,const FName InMenuCategory)
```

AST · строки 435–442

```
436 Инициализирует — : Key(InKey) , MenuCategory(InMenuCategory) , LongDisplayName(InLongDisplayName) , ShortDisplayName(InShortDisplayName)
441 Вызывает CommonInit(InKeyFlags)
```

<a id="sym-1442252"></a>

## FKeyDetails::FKeyDetails

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 444 · function

```
FKeyDetails::FKeyDetails(const FKey InKey,const TAttribute<FText> & InLongDisplayName,const uint32 InKeyFlags,const FName InMenuCategory,const TAttribute<FText> & InShortDisplayName)
```

AST · строки 444–451

```
445 Инициализирует — : Key(InKey) , MenuCategory(InMenuCategory) , LongDisplayName(InLongDisplayName) , ShortDisplayName(InShortDisplayName)
450 Вызывает CommonInit(InKeyFlags)
```

<a id="sym-1442253"></a>

## FKeyDetails::CommonInit

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 453 · function

```
void FKeyDetails::CommonInit(const uint32 InKeyFlags)
```

AST · строки 453–510

```
455 Записывает в bIsModifierKey значение ((InKeyFlags & EKeyFlags::ModifierKey) != 0)
456 Записывает в bIsGamepadKey значение ((InKeyFlags & EKeyFlags::GamepadKey) != 0)
457 Записывает в bIsTouch значение ((InKeyFlags & EKeyFlags::Touch) != 0)
458 Записывает в bIsMouseButton значение ((InKeyFlags & EKeyFlags::MouseButton) != 0)
459 Записывает в bIsBindableInBlueprints значение ((~InKeyFlags & EKeyFlags::NotBlueprintBindableKey) != 0) && ((~InKeyFlags & EKeyFlags::Deprecated) != 0)
460 Записывает в bShouldUpdateAxisWithoutSamples значение ((InKeyFlags & EKeyFlags::UpdateAxisWithoutSamples) != 0)
461 Записывает в bIsBindableToActions значение ((~InKeyFlags & EKeyFlags::NotActionBindableKey) != 0) && ((~InKeyFlags & EKeyFlags::Deprecated) != 0)
462 Записывает в bIsDeprecated значение ((InKeyFlags & EKeyFlags::Deprecated) != 0)
463 Записывает в bIsGesture значение ((InKeyFlags & EKeyFlags::Gesture) != 0)
464 Записывает в bIsVirtual значение ((InKeyFlags & EKeyFlags::Virtual) != 0)
466 Если ((InKeyFlags & EKeyFlags::ButtonAxis) != 0)
468   Вызывает ensure((InKeyFlags & (EKeyFlags::Axis1D | EKeyFlags::Axis2D | EKeyFlags::Axis3D)) == 0)
469   Записывает в AxisType значение EInputAxisType::Button
471 Иначе
471   Если ((InKeyFlags & EKeyFlags::Axis1D) != 0)
473     Вызывает ensure((InKeyFlags & (EKeyFlags::Axis2D | EKeyFlags::Axis3D)) == 0)
474     Записывает в AxisType значение EInputAxisType::Axis1D
476   Иначе
476     Если ((InKeyFlags & EKeyFlags::Axis2D) != 0)
478       Вызывает ensure((InKeyFlags & EKeyFlags::Axis3D) == 0)
479       Записывает в AxisType значение EInputAxisType::Axis2D
481     Иначе
481       Если ((InKeyFlags & EKeyFlags::Axis3D) != 0)
483         Записывает в AxisType значение EInputAxisType::Axis3D
485       Иначе
487         Записывает в AxisType значение EInputAxisType::None
491 Если (MenuCategory.IsNone())
493   Если (IsVirtual())
495     Записывает в MenuCategory значение EKeys::NAME_VirtualCategory
497   Иначе
497     Если (IsGamepadKey())
499       Записывает в MenuCategory значение EKeys::NAME_GamepadCategory
501     Иначе
501       Если (IsMouseButton())
503         Записывает в MenuCategory значение EKeys::NAME_MouseCategory
505       Иначе
507         Записывает в MenuCategory значение EKeys::NAME_KeyboardCategory
```

<a id="sym-1442254"></a>

## EKeys::Initialize

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 515 · function

```
UE_DISABLE_OPTIMIZATION_SHIP void EKeys::Initialize()
```

AST · строки 515–971

```
517 Если (bInitialized)
517   Завершает вызов без значения
519 Вызывает LLM_SCOPE_BYTAG(InputCore_EKeys)
521 Записывает в bInitialized значение true
523 Цикл — for (int32 TouchIndex = 0; TouchIndex < (EKeys::NUM_TOUCH_KEYS - 1); TouchIndex++)
525   Записывает в const_cast<FKey&>(EKeys::TouchKeys[TouchIndex]) значение FKey(*FString::Printf(TEXT("Touch%d"), TouchIndex + 1))
528 Вызывает AddMenuCategoryDisplayInfo(NAME_GamepadCategory, LOCTEXT("GamepadSubCategory", "Gamepad"), TEXT("GraphEditor.PadEvent_16x"))
529 Вызывает AddMenuCategoryDisplayInfo(NAME_VirtualCategory, LOCTEXT("VirtualSubCategory", "Virtual"), TEXT("GraphEditor.PadEvent_16x"))
530 Вызывает AddMenuCategoryDisplayInfo(NAME_MouseCategory, LOCTEXT("MouseSubCategory", "Mouse"), TEXT("GraphEditor.MouseEvent_16x"))
531 Вызывает AddMenuCategoryDisplayInfo(NAME_KeyboardCategory, LOCTEXT("KeyboardSubCategory", "Keyboard"), TEXT("GraphEditor.KeyEvent_16x"))
533 Вызывает AddKey(FKeyDetails(EKeys::AnyKey, LOCTEXT("AnyKey", "Any Key")))
535 Вызывает AddKey(FKeyDetails(EKeys::MouseX, LOCTEXT("MouseX", "Mouse X"), FKeyDetails::Axis1D | FKeyDetails::MouseButton | FKeyDetails::UpdateAxisWithoutSamples))
536 Вызывает AddKey(FKeyDetails(EKeys::MouseY, LOCTEXT("MouseY", "Mouse Y"), FKeyDetails::Axis1D | FKeyDetails::MouseButton | FKeyDetails::UpdateAxisWithoutSamples))
537 Вызывает AddPairedKey(FKeyDetails(EKeys::Mouse2D, LOCTEXT("Mouse2D", "Mouse XY 2D-Axis"), FKeyDetails::Axis2D | FKeyDetails::MouseButton | FKeyDetails::UpdateAxisWithoutSamples), EKeys::MouseX, EKeys::MouseY)
538 Вызывает AddKey(FKeyDetails(EKeys::MouseWheelAxis, LOCTEXT("MouseWheelAxis", "Mouse Wheel Axis"), FKeyDetails::Axis1D | FKeyDetails::MouseButton | FKeyDetails::UpdateAxisWithoutSamples))
539 Вызывает AddKey(FKeyDetails(EKeys::MouseScrollUp, LOCTEXT("MouseScrollUp", "Mouse Wheel Up"), FKeyDetails::MouseButton | FKeyDetails::ButtonAxis))
540 Вызывает AddKey(FKeyDetails(EKeys::MouseScrollDown, LOCTEXT("MouseScrollDown", "Mouse Wheel Down"), FKeyDetails::MouseButton | FKeyDetails::ButtonAxis))
542 Вызывает AddKey(FKeyDetails(EKeys::LeftMouseButton, LOCTEXT("LeftMouseButton", "Left Mouse Button"), FKeyDetails::MouseButton, NAME_None, LOCTEXT("LeftMouseButtonShort", "LMB")))
543 Вызывает AddKey(FKeyDetails(EKeys::RightMouseButton, LOCTEXT("RightMouseButton", "Right Mouse Button"), FKeyDetails::MouseButton, NAME_None, LOCTEXT("RightMouseButtonShort", "RMB")))
544 Вызывает AddKey(FKeyDetails(EKeys::MiddleMouseButton, LOCTEXT("MiddleMouseButton", "Middle Mouse Button"), FKeyDetails::MouseButton))
545 Вызывает AddKey(FKeyDetails(EKeys::ThumbMouseButton, LOCTEXT("ThumbMouseButton", "Thumb Mouse Button"), FKeyDetails::MouseButton))
546 Вызывает AddKey(FKeyDetails(EKeys::ThumbMouseButton2, LOCTEXT("ThumbMouseButton2", "Thumb Mouse Button 2"), FKeyDetails::MouseButton))
548 Вызывает AddKey(FKeyDetails(EKeys::Tab, LOCTEXT("Tab", "Tab")))
549 Вызывает AddKey(FKeyDetails(EKeys::Enter, LOCTEXT("Enter", "Enter")))
550 Вызывает AddKey(FKeyDetails(EKeys::Pause, LOCTEXT("Pause", "Pause")))
552 Вызывает AddKey(FKeyDetails(EKeys::CapsLock, LOCTEXT("CapsLock", "Caps Lock"), LOCTEXT("CapsLockShort", "Caps")))
553 Вызывает AddKey(FKeyDetails(EKeys::Escape, LOCTEXT("Escape", "Escape"), LOCTEXT("EscapeShort", "Esc")))
554 Вызывает AddKey(FKeyDetails(EKeys::SpaceBar, LOCTEXT("SpaceBar", "Space Bar"), LOCTEXT("SpaceBarShort", "Space")))
555 Вызывает AddKey(FKeyDetails(EKeys::PageUp, LOCTEXT("PageUp", "Page Up"), LOCTEXT("PageUpShort", "PgUp")))
556 Вызывает AddKey(FKeyDetails(EKeys::PageDown, LOCTEXT("PageDown", "Page Down"), LOCTEXT("PageDownShort", "PgDn")))
557 Вызывает AddKey(FKeyDetails(EKeys::End, LOCTEXT("End", "End")))
558 Вызывает AddKey(FKeyDetails(EKeys::Home, LOCTEXT("Home", "Home")))
560 Вызывает AddKey(FKeyDetails(EKeys::Left, LOCTEXT("Left", "Left")))
561 Вызывает AddKey(FKeyDetails(EKeys::Up, LOCTEXT("Up", "Up")))
562 Вызывает AddKey(FKeyDetails(EKeys::Right, LOCTEXT("Right", "Right")))
563 Вызывает AddKey(FKeyDetails(EKeys::Down, LOCTEXT("Down", "Down")))
565 Вызывает AddKey(FKeyDetails(EKeys::Insert, LOCTEXT("Insert", "Insert"), LOCTEXT("InsertShort", "Ins")))
567 Ветка препроцессора — #if PLATFORM_MAC
568   Вызывает AddKey(FKeyDetails(EKeys::BackSpace, LOCTEXT("Delete", "Delete"), LOCTEXT("DeleteShort", "Del")))
569   Вызывает AddKey(FKeyDetails(EKeys::Delete, LOCTEXT("ForwardDelete", "Fn+Delete")))
570   Ветка препроцессора — #else
571     Вызывает AddKey(FKeyDetails(EKeys::BackSpace, LOCTEXT("BackSpace", "Backspace")))
572     Вызывает AddKey(FKeyDetails(EKeys::Delete, LOCTEXT("Delete", "Delete"), LOCTEXT("DeleteShort", "Del")))
575 Вызывает AddKey(FKeyDetails(EKeys::Zero, FText::FromString("0")))
576 Вызывает AddKey(FKeyDetails(EKeys::One, FText::FromString("1")))
577 Вызывает AddKey(FKeyDetails(EKeys::Two, FText::FromString("2")))
578 Вызывает AddKey(FKeyDetails(EKeys::Three, FText::FromString("3")))
579 Вызывает AddKey(FKeyDetails(EKeys::Four, FText::FromString("4")))
580 Вызывает AddKey(FKeyDetails(EKeys::Five, FText::FromString("5")))
581 Вызывает AddKey(FKeyDetails(EKeys::Six, FText::FromString("6")))
582 Вызывает AddKey(FKeyDetails(EKeys::Seven, FText::FromString("7")))
583 Вызывает AddKey(FKeyDetails(EKeys::Eight, FText::FromString("8")))
584 Вызывает AddKey(FKeyDetails(EKeys::Nine, FText::FromString("9")))
586 Вызывает AddKey(FKeyDetails(EKeys::A, FText::FromString("A")))
587 Вызывает AddKey(FKeyDetails(EKeys::B, FText::FromString("B")))
588 Вызывает AddKey(FKeyDetails(EKeys::C, FText::FromString("C")))
589 Вызывает AddKey(FKeyDetails(EKeys::D, FText::FromString("D")))
590 Вызывает AddKey(FKeyDetails(EKeys::E, FText::FromString("E")))
591 Вызывает AddKey(FKeyDetails(EKeys::F, FText::FromString("F")))
592 Вызывает AddKey(FKeyDetails(EKeys::G, FText::FromString("G")))
593 Вызывает AddKey(FKeyDetails(EKeys::H, FText::FromString("H")))
594 Вызывает AddKey(FKeyDetails(EKeys::I, FText::FromString("I")))
595 Вызывает AddKey(FKeyDetails(EKeys::J, FText::FromString("J")))
596 Вызывает AddKey(FKeyDetails(EKeys::K, FText::FromString("K")))
597 Вызывает AddKey(FKeyDetails(EKeys::L, FText::FromString("L")))
598 Вызывает AddKey(FKeyDetails(EKeys::M, FText::FromString("M")))
599 Вызывает AddKey(FKeyDetails(EKeys::N, FText::FromString("N")))
600 Вызывает AddKey(FKeyDetails(EKeys::O, FText::FromString("O")))
601 Вызывает AddKey(FKeyDetails(EKeys::P, FText::FromString("P")))
602 Вызывает AddKey(FKeyDetails(EKeys::Q, FText::FromString("Q")))
603 Вызывает AddKey(FKeyDetails(EKeys::R, FText::FromString("R")))
604 Вызывает AddKey(FKeyDetails(EKeys::S, FText::FromString("S")))
605 Вызывает AddKey(FKeyDetails(EKeys::T, FText::FromString("T")))
606 Вызывает AddKey(FKeyDetails(EKeys::U, FText::FromString("U")))
607 Вызывает AddKey(FKeyDetails(EKeys::V, FText::FromString("V")))
608 Вызывает AddKey(FKeyDetails(EKeys::W, FText::FromString("W")))
609 Вызывает AddKey(FKeyDetails(EKeys::X, FText::FromString("X")))
610 Вызывает AddKey(FKeyDetails(EKeys::Y, FText::FromString("Y")))
611 Вызывает AddKey(FKeyDetails(EKeys::Z, FText::FromString("Z")))
613 Вызывает AddKey(FKeyDetails(EKeys::NumPadZero, LOCTEXT("NumPadZero", "Num 0")))
614 Вызывает AddKey(FKeyDetails(EKeys::NumPadOne, LOCTEXT("NumPadOne", "Num 1")))
615 Вызывает AddKey(FKeyDetails(EKeys::NumPadTwo, LOCTEXT("NumPadTwo", "Num 2")))
616 Вызывает AddKey(FKeyDetails(EKeys::NumPadThree, LOCTEXT("NumPadThree", "Num 3")))
617 Вызывает AddKey(FKeyDetails(EKeys::NumPadFour, LOCTEXT("NumPadFour", "Num 4")))
618 Вызывает AddKey(FKeyDetails(EKeys::NumPadFive, LOCTEXT("NumPadFive", "Num 5")))
619 Вызывает AddKey(FKeyDetails(EKeys::NumPadSix, LOCTEXT("NumPadSix", "Num 6")))
620 Вызывает AddKey(FKeyDetails(EKeys::NumPadSeven, LOCTEXT("NumPadSeven", "Num 7")))
621 Вызывает AddKey(FKeyDetails(EKeys::NumPadEight, LOCTEXT("NumPadEight", "Num 8")))
622 Вызывает AddKey(FKeyDetails(EKeys::NumPadNine, LOCTEXT("NumPadNine", "Num 9")))
624 Вызывает AddKey(FKeyDetails(EKeys::Multiply, LOCTEXT("Multiply", "Num *")))
625 Вызывает AddKey(FKeyDetails(EKeys::Add, LOCTEXT("Add", "Num +")))
626 Вызывает AddKey(FKeyDetails(EKeys::Subtract, LOCTEXT("Subtract", "Num -")))
627 Вызывает AddKey(FKeyDetails(EKeys::Decimal, LOCTEXT("Decimal", "Num .")))
628 Вызывает AddKey(FKeyDetails(EKeys::Divide, LOCTEXT("Divide", "Num /")))
630 Вызывает AddKey(FKeyDetails(EKeys::F1, LOCTEXT("F1", "F1")))
631 Вызывает AddKey(FKeyDetails(EKeys::F2, LOCTEXT("F2", "F2")))
632 Вызывает AddKey(FKeyDetails(EKeys::F3, LOCTEXT("F3", "F3")))
633 Вызывает AddKey(FKeyDetails(EKeys::F4, LOCTEXT("F4", "F4")))
634 Вызывает AddKey(FKeyDetails(EKeys::F5, LOCTEXT("F5", "F5")))
635 Вызывает AddKey(FKeyDetails(EKeys::F6, LOCTEXT("F6", "F6")))
636 Вызывает AddKey(FKeyDetails(EKeys::F7, LOCTEXT("F7", "F7")))
637 Вызывает AddKey(FKeyDetails(EKeys::F8, LOCTEXT("F8", "F8")))
638 Вызывает AddKey(FKeyDetails(EKeys::F9, LOCTEXT("F9", "F9")))
639 Вызывает AddKey(FKeyDetails(EKeys::F10, LOCTEXT("F10", "F10")))
640 Вызывает AddKey(FKeyDetails(EKeys::F11, LOCTEXT("F11", "F11")))
641 Вызывает AddKey(FKeyDetails(EKeys::F12, LOCTEXT("F12", "F12")))
643 Вызывает AddKey(FKeyDetails(EKeys::NumLock, LOCTEXT("NumLock", "Num Lock")))
644 Вызывает AddKey(FKeyDetails(EKeys::ScrollLock, LOCTEXT("ScrollLock", "Scroll Lock")))
646 Вызывает AddKey(FKeyDetails(EKeys::LeftShift, LOCTEXT("LeftShift", "Left Shift"), FKeyDetails::ModifierKey))
647 Вызывает AddKey(FKeyDetails(EKeys::RightShift, LOCTEXT("RightShift", "Right Shift"), FKeyDetails::ModifierKey))
648 Вызывает AddKey(FKeyDetails(EKeys::LeftControl, LOCTEXT("LeftControl", "Left Ctrl"), FKeyDetails::ModifierKey))
649 Вызывает AddKey(FKeyDetails(EKeys::RightControl, LOCTEXT("RightControl", "Right Ctrl"), FKeyDetails::ModifierKey))
650 Вызывает AddKey(FKeyDetails(EKeys::LeftAlt, LOCTEXT("LeftAlt", "Left Alt"), FKeyDetails::ModifierKey))
651 Вызывает AddKey(FKeyDetails(EKeys::RightAlt, LOCTEXT("RightAlt", "Right Alt"), FKeyDetails::ModifierKey))
652 Вызывает AddKey(FKeyDetails(EKeys::LeftCommand, LOCTEXT("LeftCommand", "Left Cmd"), FKeyDetails::ModifierKey))
653 Вызывает AddKey(FKeyDetails(EKeys::RightCommand, LOCTEXT("RightCommand", "Right Cmd"), FKeyDetails::ModifierKey))
655 Вызывает AddKey(FKeyDetails(EKeys::Semicolon, LOCTEXT("Semicolon", "Semicolon"), FText::FromString(";")))
656 Вызывает AddKey(FKeyDetails(EKeys::Equals, LOCTEXT("Equals", "Equals"), FText::FromString("=")))
657 Вызывает AddKey(FKeyDetails(EKeys::Comma, LOCTEXT("Comma", "Comma"), FText::FromString(",")))
658 Вызывает AddKey(FKeyDetails(EKeys::Hyphen, LOCTEXT("Hyphen", "Hyphen"), FText::FromString("-")))
659 Вызывает AddKey(FKeyDetails(EKeys::Underscore, LOCTEXT("Underscore", "Underscore"), FText::FromString("_")))
660 Вызывает AddKey(FKeyDetails(EKeys::Period, LOCTEXT("Period", "Period"), FText::FromString(".")))
661 Вызывает AddKey(FKeyDetails(EKeys::Slash, LOCTEXT("Slash", "Slash"), FText::FromString("/")))
662 Вызывает AddKey(FKeyDetails(EKeys::Tilde, FText::FromString("`")))
663 Вызывает AddKey(FKeyDetails(EKeys::LeftBracket, LOCTEXT("LeftBracket", "Left Bracket"), FText::FromString("[")))
664 Вызывает AddKey(FKeyDetails(EKeys::Backslash, LOCTEXT("Backslash", "Backslash"), FText::FromString("\\")))
665 Вызывает AddKey(FKeyDetails(EKeys::RightBracket, LOCTEXT("RightBracket", "Right Bracket"), FText::FromString("]")))
666 Вызывает AddKey(FKeyDetails(EKeys::Apostrophe, LOCTEXT("Apostrophe", "Apostrophe"), FText::FromString("'")))
667 Вызывает AddKey(FKeyDetails(EKeys::Quote, LOCTEXT("Quote", "Quote"), FText::FromString("\"")))
669 Вызывает AddKey(FKeyDetails(EKeys::LeftParantheses, LOCTEXT("LeftParantheses", "Left Parantheses"), FText::FromString("(")))
670 Вызывает AddKey(FKeyDetails(EKeys::RightParantheses, LOCTEXT("RightParantheses", "Right Parantheses"), FText::FromString(")")))
671 Вызывает AddKey(FKeyDetails(EKeys::Ampersand, LOCTEXT("Ampersand", "Ampersand"), FText::FromString("&")))
672 Вызывает AddKey(FKeyDetails(EKeys::Asterix, LOCTEXT("Asterix", "Asterisk"), FText::FromString("*")))
673 Вызывает AddKey(FKeyDetails(EKeys::Caret, LOCTEXT("Caret", "Caret"), FText::FromString("^")))
674 Вызывает AddKey(FKeyDetails(EKeys::Dollar, LOCTEXT("Dollar", "Dollar"), FText::FromString("$")))
675 Вызывает AddKey(FKeyDetails(EKeys::Exclamation, LOCTEXT("Exclamation", "Exclamation"), FText::FromString("!")))
676 Вызывает AddKey(FKeyDetails(EKeys::Colon, LOCTEXT("Colon", "Colon"), FText::FromString(":")))
678 Вызывает AddKey(FKeyDetails(EKeys::A_AccentGrave, FText::FromString(FString::Chr(224))))
679 Вызывает AddKey(FKeyDetails(EKeys::E_AccentGrave, FText::FromString(FString::Chr(232))))
680 Вызывает AddKey(FKeyDetails(EKeys::E_AccentAigu, FText::FromString(FString::Chr(233))))
681 Вызывает AddKey(FKeyDetails(EKeys::C_Cedille, FText::FromString(FString::Chr(231))))
682 Вызывает AddKey(FKeyDetails(EKeys::Section, FText::FromString(FString::Chr(167))))
686 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_LeftX, LOCTEXT("Gamepad_LeftX", "Gamepad Left Thumbstick X-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D))
687 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_LeftY, LOCTEXT("Gamepad_LeftY", "Gamepad Left Thumbstick Y-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D))
688 Вызывает AddPairedKey(FKeyDetails(EKeys::Gamepad_Left2D, LOCTEXT("Gamepad_Left2D", "Gamepad Left Thumbstick 2D-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis2D), EKeys::Gamepad_LeftX, EKeys::Gamepad_LeftY)
689 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_RightX, LOCTEXT("Gamepad_RightX", "Gamepad Right Thumbstick X-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D))
690 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_RightY, LOCTEXT("Gamepad_RightY", "Gamepad Right Thumbstick Y-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D))
691 Вызывает AddPairedKey(FKeyDetails(EKeys::Gamepad_Right2D, LOCTEXT("Gamepad_Right2D", "Gamepad Right Thumbstick 2D-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis2D), EKeys::Gamepad_RightX, EKeys::Gamepad_RightY)
693 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_DPad_Up, LOCTEXT("Gamepad_DPad_Up", "Gamepad D-pad Up"), FKeyDetails::GamepadKey))
694 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_DPad_Down, LOCTEXT("Gamepad_DPad_Down", "Gamepad D-pad Down"), FKeyDetails::GamepadKey))
695 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_DPad_Right, LOCTEXT("Gamepad_DPad_Right", "Gamepad D-pad Right"), FKeyDetails::GamepadKey))
696 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_DPad_Left, LOCTEXT("Gamepad_DPad_Left", "Gamepad D-pad Left"), FKeyDetails::GamepadKey))
699 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_LeftStick_Up, LOCTEXT("Gamepad_LeftStick_Up", "Gamepad Left Thumbstick Up"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis))
700 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_LeftStick_Down, LOCTEXT("Gamepad_LeftStick_Down", "Gamepad Left Thumbstick Down"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis))
701 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_LeftStick_Right, LOCTEXT("Gamepad_LeftStick_Right", "Gamepad Left Thumbstick Right"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis))
702 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_LeftStick_Left, LOCTEXT("Gamepad_LeftStick_Left", "Gamepad Left Thumbstick Left"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis))
704 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_RightStick_Up, LOCTEXT("Gamepad_RightStick_Up", "Gamepad Right Thumbstick Up"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis))
705 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_RightStick_Down, LOCTEXT("Gamepad_RightStick_Down", "Gamepad Right Thumbstick Down"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis))
706 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_RightStick_Right, LOCTEXT("Gamepad_RightStick_Right", "Gamepad Right Thumbstick Right"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis))
707 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_RightStick_Left, LOCTEXT("Gamepad_RightStick_Left", "Gamepad Right Thumbstick Left"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis))
709 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_Special_Left, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&EKeys::GetGamepadDisplayName, EKeys::Gamepad_Special_Left)), FKeyDetails::GamepadKey))
710 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_Special_Right, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&EKeys::GetGamepadDisplayName, EKeys::Gamepad_Special_Right)), FKeyDetails::GamepadKey))
711 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_FaceButton_Bottom, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&EKeys::GetGamepadDisplayName, EKeys::Gamepad_FaceButton_Bottom)), FKeyDetails::GamepadKey))
712 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_FaceButton_Right, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&EKeys::GetGamepadDisplayName, EKeys::Gamepad_FaceButton_Right)), FKeyDetails::GamepadKey))
713 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_FaceButton_Left, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&EKeys::GetGamepadDisplayName, EKeys::Gamepad_FaceButton_Left)), FKeyDetails::GamepadKey))
714 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_FaceButton_Top, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&EKeys::GetGamepadDisplayName, EKeys::Gamepad_FaceButton_Top)), FKeyDetails::GamepadKey))
716 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_LeftTriggerAxis, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&EKeys::GetGamepadDisplayName, EKeys::Gamepad_LeftTriggerAxis)), FKeyDetails::GamepadKey | FKeyDetails::Axis1D))
717 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_RightTriggerAxis, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&EKeys::GetGamepadDisplayName, EKeys::Gamepad_RightTriggerAxis)), FKeyDetails::GamepadKey | FKeyDetails::Axis1D))
719 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_LeftShoulder, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&EKeys::GetGamepadDisplayName, EKeys::Gamepad_LeftShoulder)), FKeyDetails::GamepadKey))
720 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_RightShoulder, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&EKeys::GetGamepadDisplayName, EKeys::Gamepad_RightShoulder)), FKeyDetails::GamepadKey))
721 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_LeftTrigger, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&EKeys::GetGamepadDisplayName, EKeys::Gamepad_LeftTrigger)), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis))
722 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_RightTrigger, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&EKeys::GetGamepadDisplayName, EKeys::Gamepad_RightTrigger)), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis))
724 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_LeftThumbstick, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&EKeys::GetGamepadDisplayName, EKeys::Gamepad_LeftThumbstick)), FKeyDetails::GamepadKey))
725 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_RightThumbstick, TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&EKeys::GetGamepadDisplayName, EKeys::Gamepad_RightThumbstick)), FKeyDetails::GamepadKey))
728 Вызывает AddVirtualKey(FKeyDetails(EKeys::Virtual_Gamepad_Accept, LOCTEXT("Virtual_Gamepad_Accept_Key", "Virtual Gamepad Accept"), FKeyDetails::GamepadKey | FKeyDetails::Virtual, EKeys::NAME_VirtualCategory), FPlatformInput::GetGamepadAcceptKey())
729 Вызывает AddVirtualKey(FKeyDetails(EKeys::Virtual_Gamepad_Back, LOCTEXT("Virtual_Gamepad_Back_Key", "Virtual Gamepad Back"), FKeyDetails::GamepadKey | FKeyDetails::Virtual, EKeys::NAME_VirtualCategory), FPlatformInput::GetGamepadBackKey())
731 Вызывает AddMenuCategoryDisplayInfo("Motion", LOCTEXT("MotionSubCateogry", "Motion"), TEXT("GraphEditor.KeyEvent_16x"))
733 Вызывает AddKey(FKeyDetails(EKeys::Tilt, LOCTEXT("Tilt", "Tilt"), FKeyDetails::Axis3D, "Motion"))
734 Вызывает AddKey(FKeyDetails(EKeys::RotationRate, LOCTEXT("RotationRate", "Rotation Rate"), FKeyDetails::Axis3D, "Motion"))
735 Вызывает AddKey(FKeyDetails(EKeys::Gravity, LOCTEXT("Gravity", "Gravity"), FKeyDetails::Axis3D, "Motion"))
736 Вызывает AddKey(FKeyDetails(EKeys::Acceleration, LOCTEXT("Acceleration", "Acceleration"), FKeyDetails::Axis3D, "Motion"))
739 Вызывает AddMenuCategoryDisplayInfo("Touch", LOCTEXT("TouchSubCateogry", "Touch"), TEXT("GraphEditor.TouchEvent_16x"))
741 Операция — static_assert(EKeys::NUM_TOUCH_KEYS == ETouchIndex::MAX_TOUCHES, "The number of touch keys should be equal to the max number of TouchIndexes");
742 Цикл — for (int TouchIndex = 0; TouchIndex < (EKeys::NUM_TOUCH_KEYS - 1); TouchIndex++)
744   Вызывает AddKey(FKeyDetails(EKeys::TouchKeys[TouchIndex], FText::Format(LOCTEXT("TouchFormat", "Touch {0}"), FText::AsNumber(TouchIndex + 1)), FKeyDetails::Touch, "Touch"))
748 Вызывает check(!EKeys::TouchKeys[(int32)ETouchIndex::CursorPointerIndex].IsValid())
751 Вызывает AddMenuCategoryDisplayInfo("Gesture", LOCTEXT("GestureSubCateogry", "Gesture"), TEXT("GraphEditor.KeyEvent_16x"))
753 Вызывает AddKey(FKeyDetails(EKeys::Gesture_Pinch, LOCTEXT("Gesture_Pinch", "Pinch"), FKeyDetails::Gesture | FKeyDetails::Axis1D, "Gesture"))
754 Вызывает AddKey(FKeyDetails(EKeys::Gesture_Flick, LOCTEXT("Gesture_Flick", "Flick"), FKeyDetails::Gesture | FKeyDetails::Axis1D, "Gesture"))
755 Вызывает AddKey(FKeyDetails(EKeys::Gesture_Rotate, LOCTEXT("Gesture_Rotate", "Rotate"), FKeyDetails::Gesture | FKeyDetails::Axis1D, "Gesture"))
756 Вызывает AddKey(FKeyDetails(EKeys::Gesture_Pan, LOCTEXT("Gesture_Pan", "Pan"), FKeyDetails::Gesture | FKeyDetails::Axis2D, "Gesture"))
757 Вызывает AddKey(FKeyDetails(EKeys::Gesture_Tap, LOCTEXT("Gesture_Tap", "Tap"), FKeyDetails::Gesture | FKeyDetails::Axis2D, "Gesture"))
758 Вызывает AddKey(FKeyDetails(EKeys::Gesture_LongPress, LOCTEXT("Gesture_LongPress", "Long Press"), FKeyDetails::Gesture | FKeyDetails::Axis2D, "Gesture"))
761 Вызывает AddMenuCategoryDisplayInfo("Special Gamepad", LOCTEXT("SpecialGamepadSubCategory", "SpecialGamepad"), TEXT("GraphEditor.PadEvent_16x"))
762 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_Special_Left_X, LOCTEXT("Gamepad_Special_Left_X", "Touchpad Button X Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D, "Special"))
763 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_Special_Left_Y, LOCTEXT("Gamepad_Special_Left_Y", "Touchpad Button Y Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D, "Special"))
764 Вызывает AddKey(FKeyDetails(EKeys::Gamepad_Special_Left_Touched, LOCTEXT("Gamepad_Special_Left_Touched", "Touchpad Touched"), FKeyDetails::GamepadKey, "Special"))
768 Вызывает AddMenuCategoryDisplayInfo("Steam", LOCTEXT("SteamSubCateogry", "Steam"), TEXT("GraphEditor.PadEvent_16x"))
770 Вызывает AddKey(FKeyDetails(EKeys::Steam_Touch_0, LOCTEXT("Steam_Touch_0", "Steam Touch 0"), FKeyDetails::GamepadKey, "Steam"))
771 Вызывает AddKey(FKeyDetails(EKeys::Steam_Touch_1, LOCTEXT("Steam_Touch_1", "Steam Touch 1"), FKeyDetails::GamepadKey, "Steam"))
772 Вызывает AddKey(FKeyDetails(EKeys::Steam_Touch_2, LOCTEXT("Steam_Touch_2", "Steam Touch 2"), FKeyDetails::GamepadKey, "Steam"))
773 Вызывает AddKey(FKeyDetails(EKeys::Steam_Touch_3, LOCTEXT("Steam_Touch_3", "Steam Touch 3"), FKeyDetails::GamepadKey, "Steam"))
774 Вызывает AddKey(FKeyDetails(EKeys::Steam_Back_Left, LOCTEXT("Steam_Back_Left", "Steam Back Left"), FKeyDetails::GamepadKey, "Steam"))
775 Вызывает AddKey(FKeyDetails(EKeys::Steam_Back_Right, LOCTEXT("Steam_Back_Right", "Steam Back Right"), FKeyDetails::GamepadKey, "Steam"))
778 Вызывает AddMenuCategoryDisplayInfo("XBoxOne", LOCTEXT("XBoxOneSubCateogry", "XBox One"), TEXT("GraphEditor.PadEvent_16x"))
780 Вызывает AddKey(FKeyDetails(EKeys::Global_Menu, LOCTEXT("Global_Menu", "Global Menu"), FKeyDetails::GamepadKey, "XBoxOne"))
781 Вызывает AddKey(FKeyDetails(EKeys::Global_View, LOCTEXT("Global_View", "Global View"), FKeyDetails::GamepadKey, "XBoxOne"))
782 Вызывает AddKey(FKeyDetails(EKeys::Global_Pause, LOCTEXT("Global_Pause", "Global Pause"), FKeyDetails::GamepadKey, "XBoxOne"))
783 Вызывает AddKey(FKeyDetails(EKeys::Global_Play, LOCTEXT("Global_Play", "Global Play"), FKeyDetails::GamepadKey, "XBoxOne"))
784 Вызывает AddKey(FKeyDetails(EKeys::Global_Back, LOCTEXT("Global_Back", "Global Back"), FKeyDetails::GamepadKey, "XBoxOne"))
787 Вызывает AddMenuCategoryDisplayInfo("Android", LOCTEXT("AndroidSubCateogry", "Android"), TEXT("GraphEditor.KeyEvent_16x"))
789 Вызывает AddKey(FKeyDetails(EKeys::Android_Back, LOCTEXT("Android_Back", "Android Back"), FKeyDetails::GamepadKey, "Android"))
790 Вызывает AddKey(FKeyDetails(EKeys::Android_Volume_Up, LOCTEXT("Android_Volume_Up", "Android Volume Up"), FKeyDetails::GamepadKey, "Android"))
791 Вызывает AddKey(FKeyDetails(EKeys::Android_Volume_Down, LOCTEXT("Android_Volume_Down", "Android Volume Down"), FKeyDetails::GamepadKey, "Android"))
792 Вызывает AddKey(FKeyDetails(EKeys::Android_Menu, LOCTEXT("Android_Menu", "Android Menu"), FKeyDetails::GamepadKey, "Android"))
795 Вызывает AddMenuCategoryDisplayInfo("Vive", LOCTEXT("ViveSubCategory", "HTC Vive"), TEXT("GraphEditor.PadEvent_16x"))
797 Вызывает AddKey(FKeyDetails(EKeys::Vive_Left_Grip_Click, LOCTEXT("Vive_Left_Grip_Click", "Vive (L) Grip"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "Vive"))
798 Вызывает AddKey(FKeyDetails(EKeys::Vive_Left_Menu_Click, LOCTEXT("Vive_Left_Menu_Click", "Vive (L) Menu"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "Vive"))
799 Вызывает AddKey(FKeyDetails(EKeys::Vive_Left_Trigger_Click, LOCTEXT("Vive_Left_Trigger_Click", "Vive (L) Trigger"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "Vive"))
800 Вызывает AddKey(FKeyDetails(EKeys::Vive_Left_Trigger_Axis, LOCTEXT("Vive_Left_Trigger_Axis", "Vive (L) Trigger Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "Vive"))
801 Вызывает AddKey(FKeyDetails(EKeys::Vive_Left_Trackpad_X, LOCTEXT("Vive_Left_Trackpad_X", "Vive (L) Trackpad X-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "Vive"))
802 Вызывает AddKey(FKeyDetails(EKeys::Vive_Left_Trackpad_Y, LOCTEXT("Vive_Left_Trackpad_Y", "Vive (L) Trackpad Y-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "Vive"))
803 Вызывает AddPairedKey(FKeyDetails(EKeys::Vive_Left_Trackpad_2D, LOCTEXT("Vive_Left_Trackpad_2D", "Vive (L) Trackpad 2D-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis2D | FKeyDetails::NotBlueprintBindableKey, "Vive"), EKeys::Vive_Left_Trackpad_X, EKeys::Vive_Left_Trackpad_Y)
804 Вызывает AddKey(FKeyDetails(EKeys::Vive_Left_Trackpad_Click, LOCTEXT("Vive_Left_Trackpad_Click", "Vive (L) Trackpad Button"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "Vive"))
805 Вызывает AddKey(FKeyDetails(EKeys::Vive_Left_Trackpad_Touch, LOCTEXT("Vive_Left_Trackpad_Touch", "Vive (L) Trackpad Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "Vive"))
806 Вызывает AddKey(FKeyDetails(EKeys::Vive_Left_Trackpad_Up, LOCTEXT("Vive_Left_Trackpad_Up", "Vive (L) Trackpad Up"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "Vive"))
807 Вызывает AddKey(FKeyDetails(EKeys::Vive_Left_Trackpad_Down, LOCTEXT("Vive_Left_Trackpad_Down", "Vive (L) Trackpad Down"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "Vive"))
808 Вызывает AddKey(FKeyDetails(EKeys::Vive_Left_Trackpad_Left, LOCTEXT("Vive_Left_Trackpad_Left", "Vive (L) Trackpad Left"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "Vive"))
809 Вызывает AddKey(FKeyDetails(EKeys::Vive_Left_Trackpad_Right, LOCTEXT("Vive_Left_Trackpad_Right", "Vive (L) Trackpad Right"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "Vive"))
810 Вызывает AddKey(FKeyDetails(EKeys::Vive_Right_Grip_Click, LOCTEXT("Vive_Right_Grip_Click", "Vive (R) Grip"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "Vive"))
811 Вызывает AddKey(FKeyDetails(EKeys::Vive_Right_Menu_Click, LOCTEXT("Vive_Right_Menu_Click", "Vive (R) Menu"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "Vive"))
812 Вызывает AddKey(FKeyDetails(EKeys::Vive_Right_Trigger_Click, LOCTEXT("Vive_Right_Trigger_Click", "Vive (R) Trigger"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "Vive"))
813 Вызывает AddKey(FKeyDetails(EKeys::Vive_Right_Trigger_Axis, LOCTEXT("Vive_Right_Trigger_Axis", "Vive (R) Trigger Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "Vive"))
814 Вызывает AddKey(FKeyDetails(EKeys::Vive_Right_Trackpad_X, LOCTEXT("Vive_Right_Trackpad_X", "Vive (R) Trackpad X-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "Vive"))
815 Вызывает AddKey(FKeyDetails(EKeys::Vive_Right_Trackpad_Y, LOCTEXT("Vive_Right_Trackpad_Y", "Vive (R) Trackpad Y-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "Vive"))
816 Вызывает AddPairedKey(FKeyDetails(EKeys::Vive_Right_Trackpad_2D, LOCTEXT("Vive_Right_Trackpad_2D", "Vive (R) Trackpad 2D-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis2D | FKeyDetails::NotBlueprintBindableKey, "Vive"), EKeys::Vive_Right_Trackpad_X, EKeys::Vive_Right_Trackpad_Y)
817 Вызывает AddKey(FKeyDetails(EKeys::Vive_Right_Trackpad_Click, LOCTEXT("Vive_Right_Trackpad_Click", "Vive (R) Trackpad Button"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "Vive"))
818 Вызывает AddKey(FKeyDetails(EKeys::Vive_Right_Trackpad_Touch, LOCTEXT("Vive_Right_Trackpad_Touch", "Vive (R) Trackpad Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "Vive"))
819 Вызывает AddKey(FKeyDetails(EKeys::Vive_Right_Trackpad_Up, LOCTEXT("Vive_Right_Trackpad_Up", "Vive (R) Trackpad Up"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "Vive"))
820 Вызывает AddKey(FKeyDetails(EKeys::Vive_Right_Trackpad_Down, LOCTEXT("Vive_Right_Trackpad_Down", "Vive (R) Trackpad Down"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "Vive"))
821 Вызывает AddKey(FKeyDetails(EKeys::Vive_Right_Trackpad_Left, LOCTEXT("Vive_Right_Trackpad_Left", "Vive (R) Trackpad Left"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "Vive"))
822 Вызывает AddKey(FKeyDetails(EKeys::Vive_Right_Trackpad_Right, LOCTEXT("Vive_Right_Trackpad_Right", "Vive (R) Trackpad Right"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "Vive"))
825 Вызывает AddMenuCategoryDisplayInfo("MixedReality", LOCTEXT("MixedRealitySubCategory", "Windows Mixed Reality"), TEXT("GraphEditor.PadEvent_16x"))
827 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Left_Menu_Click, LOCTEXT("MixedReality_Left_Menu_Click", "Mixed Reality (L) Menu"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
828 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Left_Grip_Click, LOCTEXT("MixedReality_Left_Grip_Click", "Mixed Reality (L) Grip"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
829 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Left_Trigger_Click, LOCTEXT("MixedReality_Left_Trigger_Click", "Mixed Reality (L) Trigger"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
830 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Left_Trigger_Axis, LOCTEXT("MixedReality_Left_Trigger_Axis", "Mixed Reality (L) Trigger Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
831 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Left_Thumbstick_X, LOCTEXT("MixedReality_Left_Thumbstick_X", "Mixed Reality (L) Thumbstick X-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
832 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Left_Thumbstick_Y, LOCTEXT("MixedReality_Left_Thumbstick_Y", "Mixed Reality (L) Thumbstick Y-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
833 Вызывает AddPairedKey(FKeyDetails(EKeys::MixedReality_Left_Thumbstick_2D, LOCTEXT("MixedReality_Left_Thumbstick_2D", "Mixed Reality (L) Thumbstick 2D-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis2D | FKeyDetails::NotBlueprintBindableKey, "MixedReality"), EKeys::MixedReality_Left_Thumbstick_X, EKeys::MixedReality_Left_Thumbstick_Y)
834 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Left_Thumbstick_Click, LOCTEXT("MixedReality_Left_Thumbstick_Click", "Mixed Reality (L) Thumbstick Button"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
835 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Left_Thumbstick_Up, LOCTEXT("MixedReality_Left_Thumbstick_Up", "Mixed Reality (L) Thumbstick Up"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
836 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Left_Thumbstick_Down, LOCTEXT("MixedReality_Left_Thumbstick_Down", "Mixed Reality (L) Thumbstick Down"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
837 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Left_Thumbstick_Left, LOCTEXT("MixedReality_Left_Thumbstick_Left", "Mixed Reality (L) Thumbstick Left"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
838 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Left_Thumbstick_Right, LOCTEXT("MixedReality_Left_Thumbstick_Right", "Mixed Reality (L) Thumbstick Right"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
839 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Left_Trackpad_X, LOCTEXT("MixedReality_Left_Trackpad_X", "Mixed Reality (L) Trackpad X"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
840 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Left_Trackpad_Y, LOCTEXT("MixedReality_Left_Trackpad_Y", "Mixed Reality (L) Trackpad Y"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
841 Вызывает AddPairedKey(FKeyDetails(EKeys::MixedReality_Left_Trackpad_2D, LOCTEXT("MixedReality_Left_Trackpad_2D", "Mixed Reality (L) Trackpad 2D-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis2D | FKeyDetails::NotBlueprintBindableKey, "MixedReality"), EKeys::MixedReality_Left_Trackpad_X, EKeys::MixedReality_Left_Trackpad_Y)
842 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Left_Trackpad_Click, LOCTEXT("MixedReality_Left_Trackpad_Click", "Mixed Reality (L) Trackpad Button"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
843 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Left_Trackpad_Touch, LOCTEXT("MixedReality_Left_Trackpad_Touch", "Mixed Reality (L) Trackpad Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
844 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Left_Trackpad_Up, LOCTEXT("MixedReality_Left_Trackpad_Up", "Mixed Reality (L) Trackpad Up"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
845 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Left_Trackpad_Down, LOCTEXT("MixedReality_Left_Trackpad_Down", "Mixed Reality (L) Trackpad Down"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
846 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Left_Trackpad_Left, LOCTEXT("MixedReality_Left_Trackpad_Left", "Mixed Reality (L) Trackpad Left"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
847 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Left_Trackpad_Right, LOCTEXT("MixedReality_Left_Trackpad_Right", "Mixed Reality (L) Trackpad Right"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
848 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Right_Menu_Click, LOCTEXT("MixedReality_Right_Menu_Click", "Mixed Reality (R) Menu"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
849 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Right_Grip_Click, LOCTEXT("MixedReality_Right_Grip_Click", "Mixed Reality (R) Grip"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
850 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Right_Trigger_Click, LOCTEXT("MixedReality_Right_Trigger_Click", "Mixed Reality (R) Trigger"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
851 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Right_Trigger_Axis, LOCTEXT("MixedReality_Right_Trigger_Axis", "Mixed Reality (R) Trigger Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
852 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Right_Thumbstick_X, LOCTEXT("MixedReality_Right_Thumbstick_X", "Mixed Reality (R) Thumbstick X-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
853 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Right_Thumbstick_Y, LOCTEXT("MixedReality_Right_Thumbstick_Y", "Mixed Reality (R) Thumbstick Y-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
854 Вызывает AddPairedKey(FKeyDetails(EKeys::MixedReality_Right_Thumbstick_2D, LOCTEXT("MixedReality_Right_Thumbstick_2D", "Mixed Reality (R) Thumbstick 2D-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis2D | FKeyDetails::NotBlueprintBindableKey, "MixedReality"), EKeys::MixedReality_Right_Thumbstick_X, EKeys::MixedReality_Right_Thumbstick_Y)
855 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Right_Thumbstick_Click, LOCTEXT("MixedReality_Right_Thumbstick_Click", "Mixed Reality (R) Thumbstick Button"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
856 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Right_Thumbstick_Up, LOCTEXT("MixedReality_Right_Thumbstick_Up", "Mixed Reality (R) Thumbstick Up"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
857 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Right_Thumbstick_Down, LOCTEXT("MixedReality_Right_Thumbstick_Down", "Mixed Reality (R) Thumbstick Down"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
858 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Right_Thumbstick_Left, LOCTEXT("MixedReality_Right_Thumbstick_Left", "Mixed Reality (R) Thumbstick Left"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
859 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Right_Thumbstick_Right, LOCTEXT("MixedReality_Right_Thumbstick_Right", "Mixed Reality (R) Thumbstick Right"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
860 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Right_Trackpad_X, LOCTEXT("MixedReality_Right_Trackpad_X", "Mixed Reality (R) Trackpad X"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
861 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Right_Trackpad_Y, LOCTEXT("MixedReality_Right_Trackpad_Y", "Mixed Reality (R) Trackpad Y"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
862 Вызывает AddPairedKey(FKeyDetails(EKeys::MixedReality_Right_Trackpad_2D, LOCTEXT("MixedReality_Right_Trackpad_2D", "Mixed Reality (R) Trackpad 2D-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis2D | FKeyDetails::NotBlueprintBindableKey, "MixedReality"), EKeys::MixedReality_Right_Trackpad_X, EKeys::MixedReality_Right_Trackpad_Y)
863 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Right_Trackpad_Click, LOCTEXT("MixedReality_Right_Trackpad_Click", "Mixed Reality (R) Trackpad Button"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
864 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Right_Trackpad_Touch, LOCTEXT("MixedReality_Right_Trackpad_Touch", "Mixed Reality (R) Trackpad Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
865 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Right_Trackpad_Up, LOCTEXT("MixedReality_Right_Trackpad_Up", "Mixed Reality (R) Trackpad Up"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
866 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Right_Trackpad_Down, LOCTEXT("MixedReality_Right_Trackpad_Down", "Mixed Reality (R) Trackpad Down"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
867 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Right_Trackpad_Left, LOCTEXT("MixedReality_Right_Trackpad_Left", "Mixed Reality (R) Trackpad Left"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
868 Вызывает AddKey(FKeyDetails(EKeys::MixedReality_Right_Trackpad_Right, LOCTEXT("MixedReality_Right_Trackpad_Right", "Mixed Reality (R) Trackpad Right"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "MixedReality"))
871 Вызывает AddMenuCategoryDisplayInfo("OculusTouch", LOCTEXT("OculusTouchSubCategory", "Oculus Touch"), TEXT("GraphEditor.PadEvent_16x"))
873 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Left_X_Click, LOCTEXT("OculusTouch_Left_X_Click", "Oculus Touch (L) X Press"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
874 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Left_Y_Click, LOCTEXT("OculusTouch_Left_Y_Click", "Oculus Touch (L) Y Press"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
875 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Left_X_Touch, LOCTEXT("OculusTouch_Left_X_Touch", "Oculus Touch (L) X Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
876 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Left_Y_Touch, LOCTEXT("OculusTouch_Left_Y_Touch", "Oculus Touch (L) Y Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
877 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Left_Menu_Click, LOCTEXT("OculusTouch_Left_Menu_Click", "Oculus Touch (L) Menu"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
878 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Left_Grip_Click, LOCTEXT("OculusTouch_Left_Grip_Click", "Oculus Touch (L) Grip"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
879 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Left_Grip_Axis, LOCTEXT("OculusTouch_Left_Grip_Axis", "Oculus Touch (L) Grip Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
880 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Left_Trigger_Click, LOCTEXT("OculusTouch_Left_Trigger_Click", "Oculus Touch (L) Trigger"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
881 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Left_Trigger_Axis, LOCTEXT("OculusTouch_Left_Trigger_Axis", "Oculus Touch (L) Trigger Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
882 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Left_Trigger_Touch, LOCTEXT("OculusTouch_Left_Trigger_Touch", "Oculus Touch (L) Trigger Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
883 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Left_Thumbstick_X, LOCTEXT("OculusTouch_Left_Thumbstick_X", "Oculus Touch (L) Thumbstick X-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
884 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Left_Thumbstick_Y, LOCTEXT("OculusTouch_Left_Thumbstick_Y", "Oculus Touch (L) Thumbstick Y-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
885 Вызывает AddPairedKey(FKeyDetails(EKeys::OculusTouch_Left_Thumbstick_2D, LOCTEXT("OculusTouch_Left_Thumbstick_2D", "Oculus Touch (L) Thumbstick 2D-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis2D | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"), EKeys::OculusTouch_Left_Thumbstick_X, EKeys::OculusTouch_Left_Thumbstick_Y)
886 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Left_Thumbstick_Click, LOCTEXT("OculusTouch_Left_Thumbstick_Click", "Oculus Touch (L) Thumbstick Button"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
887 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Left_Thumbstick_Touch, LOCTEXT("OculusTouch_Left_Thumbstick_Touch", "Oculus Touch (L) Thumbstick Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
888 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Left_Thumbstick_Up, LOCTEXT("OculusTouch_Left_Thumbstick_Up", "Oculus Touch (L) Thumbstick Up"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
889 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Left_Thumbstick_Down, LOCTEXT("OculusTouch_Left_Thumbstick_Down", "Oculus Touch (L) Thumbstick Down"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
890 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Left_Thumbstick_Left, LOCTEXT("OculusTouch_Left_Thumbstick_Left", "Oculus Touch (L) Thumbstick Left"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
891 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Left_Thumbstick_Right, LOCTEXT("OculusTouch_Left_Thumbstick_Right", "Oculus Touch (L) Thumbstick Right"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
892 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Right_A_Click, LOCTEXT("OculusTouch_Right_A_Click", "Oculus Touch (R) A Press"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
893 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Right_B_Click, LOCTEXT("OculusTouch_Right_B_Click", "Oculus Touch (R) B Press"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
894 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Right_A_Touch, LOCTEXT("OculusTouch_Right_A_Touch", "Oculus Touch (R) A Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
895 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Right_B_Touch, LOCTEXT("OculusTouch_Right_B_Touch", "Oculus Touch (R) B Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
896 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Right_Grip_Click, LOCTEXT("OculusTouch_Right_Grip_Click", "Oculus Touch (R) Grip"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
897 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Right_Grip_Axis, LOCTEXT("OculusTouch_Right_Grip_Axis", "Oculus Touch (R) Grip Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
898 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Right_Trigger_Click, LOCTEXT("OculusTouch_Right_Trigger_Click", "Oculus Touch (R) Trigger"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
899 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Right_Trigger_Axis, LOCTEXT("OculusTouch_Right_Trigger_Axis", "Oculus Touch (R) Trigger Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
900 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Right_Trigger_Touch, LOCTEXT("OculusTouch_Right_Trigger_Touch", "Oculus Touch (R) Trigger Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
901 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Right_Thumbstick_X, LOCTEXT("OculusTouch_Right_Thumbstick_X", "Oculus Touch (R) Thumbstick X-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
902 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Right_Thumbstick_Y, LOCTEXT("OculusTouch_Right_Thumbstick_Y", "Oculus Touch (R) Thumbstick Y-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
903 Вызывает AddPairedKey(FKeyDetails(EKeys::OculusTouch_Right_Thumbstick_2D, LOCTEXT("OculusTouch_Right_Thumbstick_2D", "Oculus Touch (R) Thumbstick 2D-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis2D | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"), EKeys::OculusTouch_Right_Thumbstick_X, EKeys::OculusTouch_Right_Thumbstick_Y)
904 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Right_Thumbstick_Click, LOCTEXT("OculusTouch_Right_Thumbstick_Click", "Oculus Touch (R) Thumbstick Button"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
905 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Right_Thumbstick_Touch, LOCTEXT("OculusTouch_Right_Thumbstick_Touch", "Oculus Touch (R) Thumbstick Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
906 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Right_Thumbstick_Up, LOCTEXT("OculusTouch_Right_Thumbstick_Up", "Oculus Touch (R) Thumbstick Up"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
907 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Right_Thumbstick_Down, LOCTEXT("OculusTouch_Right_Thumbstick_Down", "Oculus Touch (R) Thumbstick Down"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
908 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Right_Thumbstick_Left, LOCTEXT("OculusTouch_Right_Thumbstick_Left", "Oculus Touch (R) Thumbstick Left"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
909 Вызывает AddKey(FKeyDetails(EKeys::OculusTouch_Right_Thumbstick_Right, LOCTEXT("OculusTouch_Right_Thumbstick_Right", "Oculus Touch (R) Thumbstick Right"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "OculusTouch"))
912 Вызывает AddMenuCategoryDisplayInfo("ValveIndex", LOCTEXT("ValveIndexSubCategory", "Valve Index"), TEXT("GraphEditor.PadEvent_16x"))
914 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_A_Click, LOCTEXT("ValveIndex_Left_A_Click", "Valve Index (L) A Press"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
915 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_B_Click, LOCTEXT("ValveIndex_Left_B_Click", "Valve Index (L) B Press"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
916 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_A_Touch, LOCTEXT("ValveIndex_Left_A_Touch", "Valve Index (L) A Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
917 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_B_Touch, LOCTEXT("ValveIndex_Left_B_Touch", "Valve Index (L) B Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
918 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Grip_Axis, LOCTEXT("ValveIndex_Left_Grip_Axis", "Valve Index (L) Grip Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
919 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Grip_Force, LOCTEXT("ValveIndex_Left_Grip_Force", "Valve Index (L) Grip Force"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
920 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Trigger_Click, LOCTEXT("ValveIndex_Left_Trigger_Click", "Valve Index (L) Trigger"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
921 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Trigger_Axis, LOCTEXT("ValveIndex_Left_Trigger_Axis", "Valve Index (L) Trigger Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
922 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Trigger_Touch, LOCTEXT("ValveIndex_Left_Trigger_Touch", "Valve Index (L) Trigger Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
923 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Thumbstick_X, LOCTEXT("ValveIndex_Left_Thumbstick_X", "Valve Index (L) Thumbstick X-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
924 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Thumbstick_Y, LOCTEXT("ValveIndex_Left_Thumbstick_Y", "Valve Index (L) Thumbstick Y-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
925 Вызывает AddPairedKey(FKeyDetails(EKeys::ValveIndex_Left_Thumbstick_2D, LOCTEXT("ValveIndex_Left_Thumbstick_2D", "Valve Index (L) Thumbstick 2D-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis2D | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"), EKeys::ValveIndex_Left_Thumbstick_X, EKeys::ValveIndex_Left_Thumbstick_Y)
926 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Thumbstick_Click, LOCTEXT("ValveIndex_Left_Thumbstick_Click", "Valve Index (L) Thumbstick Button"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
927 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Thumbstick_Touch, LOCTEXT("ValveIndex_Left_Thumbstick_Touch", "Valve Index (L) Thumbstick Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
928 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Thumbstick_Up, LOCTEXT("ValveIndex_Left_Thumbstick_Up", "Valve Index (L) Thumbstick Up"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
929 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Thumbstick_Down, LOCTEXT("ValveIndex_Left_Thumbstick_Down", "Valve Index (L) Thumbstick Down"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
930 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Thumbstick_Left, LOCTEXT("ValveIndex_Left_Thumbstick_Left", "Valve Index (L) Thumbstick Left"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
931 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Thumbstick_Right, LOCTEXT("ValveIndex_Left_Thumbstick_Right", "Valve Index (L) Thumbstick Right"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
932 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Trackpad_X, LOCTEXT("ValveIndex_Left_Trackpad_X", "Valve Index (L) Trackpad X"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
933 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Trackpad_Y, LOCTEXT("ValveIndex_Left_Trackpad_Y", "Valve Index (L) Trackpad Y"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
934 Вызывает AddPairedKey(FKeyDetails(EKeys::ValveIndex_Left_Trackpad_2D, LOCTEXT("ValveIndex_Left_Trackpad_2D", "Valve Index (L) Trackpad 2D-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis2D | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"), EKeys::ValveIndex_Left_Trackpad_X, EKeys::ValveIndex_Left_Trackpad_Y)
935 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Trackpad_Force, LOCTEXT("ValveIndex_Left_Trackpad_Force", "Valve Index (L) Trackpad Force"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
936 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Trackpad_Touch, LOCTEXT("ValveIndex_Left_Trackpad_Touch", "Valve Index (L) Trackpad Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
937 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Trackpad_Up, LOCTEXT("ValveIndex_Left_Trackpad_Up", "Valve Index (L) Trackpad Up"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
938 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Trackpad_Down, LOCTEXT("ValveIndex_Left_Trackpad_Down", "Valve Index (L) Trackpad Down"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
939 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Trackpad_Left, LOCTEXT("ValveIndex_Left_Trackpad_Left", "Valve Index (L) Trackpad Left"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
940 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Left_Trackpad_Right, LOCTEXT("ValveIndex_Left_Trackpad_Right", "Valve Index (L) Trackpad Right"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
941 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_A_Click, LOCTEXT("ValveIndex_Right_A_Click", "Valve Index (R) A Press"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
942 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_B_Click, LOCTEXT("ValveIndex_Right_B_Click", "Valve Index (R) B Press"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
943 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_A_Touch, LOCTEXT("ValveIndex_Right_A_Touch", "Valve Index (R) A Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
944 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_B_Touch, LOCTEXT("ValveIndex_Right_B_Touch", "Valve Index (R) B Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
945 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Grip_Axis, LOCTEXT("ValveIndex_Right_Grip_Axis", "Valve Index (R) Grip Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
946 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Grip_Force, LOCTEXT("ValveIndex_Right_Grip_Force", "Valve Index (R) Grip Force"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
947 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Trigger_Click, LOCTEXT("ValveIndex_Right_Trigger_Click", "Valve Index (R) Trigger"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
948 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Trigger_Axis, LOCTEXT("ValveIndex_Right_Trigger_Axis", "Valve Index (R) Trigger Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
949 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Trigger_Touch, LOCTEXT("ValveIndex_Right_Trigger_Touch", "Valve Index (R) Trigger Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
950 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Thumbstick_X, LOCTEXT("ValveIndex_Right_Thumbstick_X", "Valve Index (R) Thumbstick X-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
951 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Thumbstick_Y, LOCTEXT("ValveIndex_Right_Thumbstick_Y", "Valve Index (R) Thumbstick Y-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
952 Вызывает AddPairedKey(FKeyDetails(EKeys::ValveIndex_Right_Thumbstick_2D, LOCTEXT("ValveIndex_Right_Thumbstick_2D", "Valve Index (R) Thumbstick 2D-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis2D | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"), EKeys::ValveIndex_Right_Thumbstick_X, EKeys::ValveIndex_Right_Thumbstick_Y)
953 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Thumbstick_Click, LOCTEXT("ValveIndex_Right_Thumbstick_Click", "Valve Index (R) Thumbstick Button"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
954 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Thumbstick_Touch, LOCTEXT("ValveIndex_Right_Thumbstick_Touch", "Valve Index (R) Thumbstick Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
955 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Thumbstick_Up, LOCTEXT("ValveIndex_Right_Thumbstick_Up", "Valve Index (R) Thumbstick Up"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
956 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Thumbstick_Down, LOCTEXT("ValveIndex_Right_Thumbstick_Down", "Valve Index (R) Thumbstick Down"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
957 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Thumbstick_Left, LOCTEXT("ValveIndex_Right_Thumbstick_Left", "Valve Index (R) Thumbstick Left"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
958 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Thumbstick_Right, LOCTEXT("ValveIndex_Right_Thumbstick_Right", "Valve Index (R) Thumbstick Right"), FKeyDetails::GamepadKey | FKeyDetails::ButtonAxis | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
959 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Trackpad_X, LOCTEXT("ValveIndex_Right_Trackpad_X", "Valve Index (R) Trackpad X"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
960 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Trackpad_Y, LOCTEXT("ValveIndex_Right_Trackpad_Y", "Valve Index (R) Trackpad Y"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
961 Вызывает AddPairedKey(FKeyDetails(EKeys::ValveIndex_Right_Trackpad_2D, LOCTEXT("ValveIndex_Right_Trackpad_2D", "Valve Index (R) Trackpad 2D-Axis"), FKeyDetails::GamepadKey | FKeyDetails::Axis2D | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"), EKeys::ValveIndex_Right_Trackpad_X, EKeys::ValveIndex_Right_Trackpad_Y)
962 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Trackpad_Force, LOCTEXT("ValveIndex_Right_Trackpad_Force", "Valve Index (R) Trackpad Force"), FKeyDetails::GamepadKey | FKeyDetails::Axis1D | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
963 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Trackpad_Touch, LOCTEXT("ValveIndex_Right_Trackpad_Touch", "Valve Index (R) Trackpad Touch"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
964 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Trackpad_Up, LOCTEXT("ValveIndex_Right_Trackpad_Up", "Valve Index (R) Trackpad Up"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
965 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Trackpad_Down, LOCTEXT("ValveIndex_Right_Trackpad_Down", "Valve Index (R) Trackpad Down"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
966 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Trackpad_Left, LOCTEXT("ValveIndex_Right_Trackpad_Left", "Valve Index (R) Trackpad Left"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
967 Вызывает AddKey(FKeyDetails(EKeys::ValveIndex_Right_Trackpad_Right, LOCTEXT("ValveIndex_Right_Trackpad_Right", "Valve Index (R) Trackpad Right"), FKeyDetails::GamepadKey | FKeyDetails::NotBlueprintBindableKey, "ValveIndex"))
970 Вызывает FInputKeyManager::Get()
```

<a id="sym-1442255"></a>

## EKeys::AddKey

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 976 · function

```
UE_ENABLE_OPTIMIZATION_SHIP void EKeys::AddKey(const FKeyDetails & KeyDetails)
```

AST · строки 976–984

```
978 Вызывает LLM_SCOPE_BYTAG(InputCore_EKeys)
980 Объявляет — const FKey& Key = KeyDetails.GetKey();
981 Вызывает ensureMsgf(!InputKeys.Contains(Key), TEXT("Adding duplicate key '%s'"), *Key.ToString())
982 Записывает в Key.KeyDetails значение MakeShareable(new FKeyDetails(KeyDetails))
983 Вызывает InputKeys.Add(Key, Key.KeyDetails)
```

<a id="sym-1442256"></a>

## EKeys::AddPairedKey

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 987 · function

```
void EKeys::AddPairedKey(const FKeyDetails & PairedKeyDetails,FKey KeyX,FKey KeyY)
```

AST · строки 987–1015

```
990 Если (!ensureMsgf(PairedKeyDetails.IsAxis2D(), TEXT("Paired key '%s' must be a 2D axis"), *PairedKeyDetails.GetKey().ToString()) || !ensureMsgf(InputKeys.Contains(KeyX), TEXT("Failed to locate key '%s' for pairing. Make sure you've bound it with AddKey before calling AddPairedKey."), *KeyX.ToString()) || !ensureMsgf(InputKeys.Contains(KeyY), TEXT("Failed to locate key '%s' for pairing. Make sure you've bound it with AddKey before calling AddPairedKey."), *KeyY.ToString()) || !ensureMsgf(KeyX.IsAxis1D(), TEXT("Key '%s' is not a 1D axis"), *KeyX.ToString()) || // TODO: Would be good to be able to pair a 2D axis to 1D axis to make a 3D axis. Possibly via another helper function? !ensureMsgf(KeyY.IsAxis1D(), TEXT("Key '%s' is not a 1D axis"), *KeyY.ToString()) || !ensureMsgf(KeyX.GetPairedAxis() == EPairedAxis::Unpaired, TEXT("Key '%s' has been already been paired as key '%s'. Only a single pairing is permitted."), *KeyX.ToString(), *KeyX.GetPairedAxisKey().ToString()) || !ensureMsgf(KeyY.GetPairedAxis() == EPairedAxis::Unpaired, TEXT("Key '%s' has been already been paired as key '%s'. Only a single pairing is permitted."), *KeyY.ToString(), *KeyY.GetPairedAxisKey().ToString()) )
999   Завершает вызов без значения
1003 Вызывает AddKey(PairedKeyDetails)
1007 Записывает в InputKeys[KeyX]->PairedAxis значение EPairedAxis::X
1008 Записывает в InputKeys[KeyY]->PairedAxis значение EPairedAxis::Y
1009 Записывает в InputKeys[KeyX]->PairedAxisKey значение InputKeys[KeyY]->PairedAxisKey = PairedKeyDetails.GetKey()
1011 Вызывает PairedInputKeysLookup.Add( PairedKeyDetails.GetKey(), FPairedKeyDetails{ GetKeyDetails(KeyX), GetKeyDetails(KeyY) } )
```

<a id="sym-1442257"></a>

## EKeys::AddVirtualKey

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1017 · function

```
void EKeys::AddVirtualKey(const FKeyDetails & VirtualKeyDetails,const FKey & VirtualKeyValue)
```

AST · строки 1017–1032

```
1020 Если (!ensureMsgf(VirtualKeyDetails.IsVirtual(), TEXT("Paired key '%s' must be marked as a virtual key"), *VirtualKeyDetails.GetKey().ToString()) || !ensureMsgf(InputKeys.Contains(VirtualKeyValue), TEXT("Failed to locate key '%s' for virtual key creation. Make sure you've bound it with AddKey before calling AddVirtualKey."), *VirtualKeyValue.ToString()) )
1024   Завершает вызов без значения
1028 Вызывает AddKey(VirtualKeyDetails)
1031 Записывает в InputKeys[VirtualKeyDetails.GetKey()]->VirtualKeyValue значение VirtualKeyValue
```

<a id="sym-1442258"></a>

## EKeys::GetAllKeys

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1034 · function

```
void EKeys::GetAllKeys(TArray<FKey> & OutKeys)
```

Передаёт управление InputKeys.GetKeys с аргументами OutKeys. Сам вызов записан как отдельная инструкция.

AST · строки 1034–1037

```
1036 Вызывает InputKeys.GetKeys(OutKeys)
```

<a id="sym-1442259"></a>

## EKeys::RemoveKeysWithCategory

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1039 · function

```
void EKeys::RemoveKeysWithCategory(const FName InCategory)
```

AST · строки 1039–1049

```
1041 Цикл — for (TMap<FKey, TSharedPtr<FKeyDetails> >::TIterator It(InputKeys); It; ++It)
1043   Объявляет — FName KeyCategory = It.Key().GetMenuCategory();
1044   Если (KeyCategory.IsEqual(InCategory))
1046     Вызывает It.RemoveCurrent()
```

<a id="sym-1442260"></a>

## EKeys::GetKeyDetails

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1051 · function

```
TSharedPtr<FKeyDetails> EKeys::GetKeyDetails(const FKey Key)
```

AST · строки 1051–1059

```
1053 Объявляет — TSharedPtr<FKeyDetails>* KeyDetails = InputKeys.Find(Key);
1054 Если (KeyDetails == NULL)
1056   Возвращает TSharedPtr<FKeyDetails>()
1058 Возвращает *KeyDetails
```

<a id="sym-1442261"></a>

## EKeys::AddMenuCategoryDisplayInfo

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1061 · function

```
void EKeys::AddMenuCategoryDisplayInfo(const FName CategoryName,const FText DisplayName,const FName PaletteIcon)
```

AST · строки 1061–1073

```
1063 Вызывает LLM_SCOPE_BYTAG(InputCore_EKeys)
1065 Если (MenuCategoryDisplayInfo.Contains(CategoryName))
1067   Вызывает UE_LOGF(LogInput, Warning, "Category %ls already has menu display info that is being replaced.", *CategoryName.ToString())
1069 Объявляет — FCategoryDisplayInfo DisplayInfo;
1070 Записывает в DisplayInfo.DisplayName значение DisplayName
1071 Записывает в DisplayInfo.PaletteIcon значение PaletteIcon
1072 Записывает в MenuCategoryDisplayInfo.FindOrAdd(CategoryName) значение DisplayInfo
```

<a id="sym-1442262"></a>

## EKeys::GetMenuCategoryDisplayName

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1075 · function

```
FText EKeys::GetMenuCategoryDisplayName(const FName CategoryName)
```

AST · строки 1075–1082

```
1077 Если (FCategoryDisplayInfo* DisplayInfo = MenuCategoryDisplayInfo.Find(CategoryName))
1079   Возвращает DisplayInfo->DisplayName
1081 Возвращает MenuCategoryDisplayInfo[NAME_KeyboardCategory].DisplayName
```

<a id="sym-1442263"></a>

## EKeys::GetMenuCategoryPaletteIcon

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1084 · function

```
FName EKeys::GetMenuCategoryPaletteIcon(const FName CategoryName)
```

AST · строки 1084–1091

```
1086 Если (FCategoryDisplayInfo* DisplayInfo = MenuCategoryDisplayInfo.Find(CategoryName))
1088   Возвращает DisplayInfo->PaletteIcon
1090 Возвращает MenuCategoryDisplayInfo[NAME_KeyboardCategory].PaletteIcon
```

<a id="sym-1442264"></a>

## EKeys::GetPairedKeyDetails

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1093 · function

```
EKeys::FPairedKeyDetails * EKeys::GetPairedKeyDetails(const FKey & PairedKey)
```

Возвращает результат EKeys::PairedInputKeysLookup.Find с аргументами PairedKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1093–1096

```
1095 Возвращает EKeys::PairedInputKeysLookup.Find(PairedKey)
```

<a id="sym-1442265"></a>

## EKeys::GetGamepadDisplayName

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1101 · function

```
UE_DISABLE_OPTIMIZATION_SHIP FText EKeys::GetGamepadDisplayName(const FKey Key)
```

AST · строки 1101–1297

```
1103 Выбор ветви — switch (ConsoleForGamepadLabels)
1105   Ветка EConsoleForGamepadLabels::PS4
1106     Если (Key == EKeys::Gamepad_FaceButton_Bottom)
1108       Возвращает LOCTEXT("PS4_Gamepad_FaceButton_Bottom", "Gamepad X")
1110     Иначе
1110       Если (Key == EKeys::Gamepad_FaceButton_Right)
1112         Возвращает LOCTEXT("PS4_Gamepad_FaceButton_Right", "Gamepad Circle")
1114       Иначе
1114         Если (Key == EKeys::Gamepad_FaceButton_Left)
1116           Возвращает LOCTEXT("PS4_Gamepad_FaceButton_Left", "Gamepad Square")
1118         Иначе
1118           Если (Key == EKeys::Gamepad_FaceButton_Top)
1120             Возвращает LOCTEXT("PS4_Gamepad_FaceButton_Top", "Gamepad Triangle")
1122           Иначе
1122             Если (Key == EKeys::Gamepad_Special_Left)
1124               Возвращает LOCTEXT("PS4_Gamepad_Special_Left", "Gamepad Touchpad Button")
1126             Иначе
1126               Если (Key == EKeys::Gamepad_Special_Left_Touched)
1128                 Возвращает LOCTEXT("PS4_Gamepad_Special_Left_Touched", "Gamepad Touchpad Touched")
1130               Иначе
1130                 Если (Key == EKeys::Gamepad_Special_Right)
1132                   Возвращает LOCTEXT("PS4_Gamepad_Special_Right", "Gamepad Options")
1134                 Иначе
1134                   Если (Key == EKeys::Gamepad_LeftShoulder)
1136                     Возвращает LOCTEXT("PS4_Gamepad_LeftShoulder", "Gamepad L1")
1138                   Иначе
1138                     Если (Key == EKeys::Gamepad_RightShoulder)
1140                       Возвращает LOCTEXT("PS4_Gamepad_RightShoulder", "Gamepad R1")
1142                     Иначе
1142                       Если (Key == EKeys::Gamepad_LeftTrigger)
1144                         Возвращает LOCTEXT("PS4_Gamepad_LeftTrigger", "Gamepad L2")
1146                       Иначе
1146                         Если (Key == EKeys::Gamepad_RightTrigger)
1148                           Возвращает LOCTEXT("PS4_Gamepad_RightTrigger", "Gamepad R2")
1150                         Иначе
1150                           Если (Key == EKeys::Gamepad_LeftTriggerAxis)
1152                             Возвращает LOCTEXT("PS4_Gamepad_LeftTriggerAxis", "Gamepad L2 Axis")
1154                           Иначе
1154                             Если (Key == EKeys::Gamepad_RightTriggerAxis)
1156                               Возвращает LOCTEXT("PS4_Gamepad_RightTriggerAxis", "Gamepad R2 Axis")
1158                             Иначе
1158                               Если (Key == EKeys::Gamepad_LeftThumbstick)
1160                                 Возвращает LOCTEXT("PS4_Gamepad_LeftThumbstick", "Gamepad L3")
1162                               Иначе
1162                                 Если (Key == EKeys::Gamepad_RightThumbstick)
1164                                   Возвращает LOCTEXT("PS4_Gamepad_RightThumbstick", "Gamepad R3")
1166     Выходит из ближайшего цикла или switch — break;
1168   Ветка EConsoleForGamepadLabels::XBoxOne
1169     Если (Key == EKeys::Gamepad_FaceButton_Bottom)
1171       Возвращает LOCTEXT("XBoxOne_Gamepad_FaceButton_Bottom", "Gamepad A")
1173     Иначе
1173       Если (Key == EKeys::Gamepad_FaceButton_Right)
1175         Возвращает LOCTEXT("XBoxOne_Gamepad_FaceButton_Right", "Gamepad B")
1177       Иначе
1177         Если (Key == EKeys::Gamepad_FaceButton_Left)
1179           Возвращает LOCTEXT("XBoxOne_Gamepad_FaceButton_Left", "Gamepad X")
1181         Иначе
1181           Если (Key == EKeys::Gamepad_FaceButton_Top)
1183             Возвращает LOCTEXT("XBoxOne_Gamepad_FaceButton_Top", "Gamepad Y")
1185           Иначе
1185             Если (Key == EKeys::Gamepad_Special_Left)
1187               Возвращает LOCTEXT("XBoxOne_Gamepad_Special_Left", "Gamepad Back")
1189             Иначе
1189               Если (Key == EKeys::Gamepad_Special_Right)
1191                 Возвращает LOCTEXT("XBoxOne_Gamepad_Special_Right", "Gamepad Start")
1193               Иначе
1193                 Если (Key == EKeys::Gamepad_LeftShoulder)
1195                   Возвращает LOCTEXT("Gamepad_LeftShoulder", "Gamepad Left Shoulder")
1197                 Иначе
1197                   Если (Key == EKeys::Gamepad_RightShoulder)
1199                     Возвращает LOCTEXT("Gamepad_RightShoulder", "Gamepad Right Shoulder")
1201                   Иначе
1201                     Если (Key == EKeys::Gamepad_LeftTrigger)
1203                       Возвращает LOCTEXT("Gamepad_LeftTrigger", "Gamepad Left Trigger")
1205                     Иначе
1205                       Если (Key == EKeys::Gamepad_RightTrigger)
1207                         Возвращает LOCTEXT("Gamepad_RightTrigger", "Gamepad Right Trigger")
1209                       Иначе
1209                         Если (Key == EKeys::Gamepad_LeftTriggerAxis)
1211                           Возвращает LOCTEXT("Gamepad_LeftTriggerAxis", "Gamepad Left Trigger Axis")
1213                         Иначе
1213                           Если (Key == EKeys::Gamepad_RightTriggerAxis)
1215                             Возвращает LOCTEXT("Gamepad_RightTriggerAxis", "Gamepad Right Trigger Axis")
1217                           Иначе
1217                             Если (Key == EKeys::Gamepad_LeftThumbstick)
1219                               Возвращает LOCTEXT("Gamepad_LeftThumbstick", "Gamepad Left Thumbstick Button")
1221                             Иначе
1221                               Если (Key == EKeys::Gamepad_RightThumbstick)
1223                                 Возвращает LOCTEXT("Gamepad_RightThumbstick", "Gamepad Right Thumbstick Button")
1225     Выходит из ближайшего цикла или switch — break;
1227   Ветка default
1228     Если (Key == EKeys::Gamepad_FaceButton_Bottom)
1230       Возвращает LOCTEXT("Gamepad_FaceButton_Bottom", "Gamepad Face Button Bottom")
1232     Иначе
1232       Если (Key == EKeys::Gamepad_FaceButton_Right)
1234         Возвращает LOCTEXT("Gamepad_FaceButton_Right", "Gamepad Face Button Right")
1236       Иначе
1236         Если (Key == EKeys::Gamepad_FaceButton_Left)
1238           Возвращает LOCTEXT("Gamepad_FaceButton_Left", "Gamepad Face Button Left")
1240         Иначе
1240           Если (Key == EKeys::Gamepad_FaceButton_Top)
1242             Возвращает LOCTEXT("Gamepad_FaceButton_Top", "Gamepad Face Button Top")
1244           Иначе
1244             Если (Key == EKeys::Gamepad_Special_Left)
1246               Возвращает LOCTEXT("Gamepad_Special_Left", "Gamepad Special Left")
1248             Иначе
1248               Если (Key == EKeys::Gamepad_Special_Right)
1250                 Возвращает LOCTEXT("Gamepad_Special_Right", "Gamepad Special Right")
1252               Иначе
1252                 Если (Key == EKeys::Gamepad_LeftShoulder)
1254                   Возвращает LOCTEXT("Gamepad_LeftShoulder", "Gamepad Left Shoulder")
1256                 Иначе
1256                   Если (Key == EKeys::Gamepad_RightShoulder)
1258                     Возвращает LOCTEXT("Gamepad_RightShoulder", "Gamepad Right Shoulder")
1260                   Иначе
1260                     Если (Key == EKeys::Gamepad_LeftTrigger)
1262                       Ветка препроцессора — #if WITH_EDITOR
1263                         Возвращает LOCTEXT("Gamepad_LeftTrigger_Editor", "Gamepad Left Trigger (Digital)")
1264                         Ветка препроцессора — #else
1265                           Возвращает LOCTEXT("Gamepad_LeftTrigger", "Gamepad Left Trigger")
1268                     Иначе
1268                       Если (Key == EKeys::Gamepad_RightTrigger)
1270                         Ветка препроцессора — #if WITH_EDITOR
1271                           Возвращает LOCTEXT("Gamepad_RightTrigger_Editor", "Gamepad Right Trigger (Digital)")
1272                           Ветка препроцессора — #else
1273                             Возвращает LOCTEXT("Gamepad_RightTrigger", "Gamepad Right Trigger")
1276                       Иначе
1276                         Если (Key == EKeys::Gamepad_LeftTriggerAxis)
1278                           Возвращает LOCTEXT("Gamepad_LeftTriggerAxis", "Gamepad Left Trigger Axis")
1280                         Иначе
1280                           Если (Key == EKeys::Gamepad_RightTriggerAxis)
1282                             Возвращает LOCTEXT("Gamepad_RightTriggerAxis", "Gamepad Right Trigger Axis")
1284                           Иначе
1284                             Если (Key == EKeys::Gamepad_LeftThumbstick)
1286                               Возвращает LOCTEXT("Gamepad_LeftThumbstick", "Gamepad Left Thumbstick Button")
1288                             Иначе
1288                               Если (Key == EKeys::Gamepad_RightThumbstick)
1290                                 Возвращает LOCTEXT("Gamepad_RightThumbstick", "Gamepad Right Thumbstick Button")
1292     Выходит из ближайшего цикла или switch — break;
1295 Вызывает ensureMsgf(false, TEXT("Unexpected key %s using EKeys::GetGamepadDisplayName"), *Key.ToString())
1296 Возвращает FText::FromString(Key.ToString())
```

<a id="sym-1442266"></a>

## FKey::IsValid

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1300 · function

```
UE_ENABLE_OPTIMIZATION_SHIP bool FKey::IsValid() const
```

AST · строки 1300–1308

```
1302 Если (KeyName != NAME_None)
1304   Вызывает ConditionalLookupKeyDetails()
1305   Возвращает KeyDetails.IsValid()
1307 Возвращает false
```

<a id="sym-1442267"></a>

## FKey::ToString

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1310 · function

```
FString FKey::ToString() const
```

Возвращает результат KeyName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1310–1313

```
1312 Возвращает KeyName.ToString()
```

<a id="sym-1442268"></a>

## FKey::GetFName

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1315 · function

```
FName FKey::GetFName() const
```

AST · строки 1315–1318

```
1317 Возвращает KeyName
```

<a id="sym-1442269"></a>

## FKey::IsModifierKey

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1320 · function

```
bool FKey::IsModifierKey() const
```

AST · строки 1320–1324

```
1322 Вызывает ConditionalLookupKeyDetails()
1323 Возвращает (KeyDetails.IsValid() ? KeyDetails->IsModifierKey() : false)
```

<a id="sym-1442270"></a>

## FKey::IsGamepadKey

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1326 · function

```
bool FKey::IsGamepadKey() const
```

AST · строки 1326–1330

```
1328 Вызывает ConditionalLookupKeyDetails()
1329 Возвращает (KeyDetails.IsValid() ? KeyDetails->IsGamepadKey() : false)
```

<a id="sym-1442271"></a>

## FKey::IsTouch

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1332 · function

```
bool FKey::IsTouch() const
```

AST · строки 1332–1336

```
1334 Вызывает ConditionalLookupKeyDetails()
1335 Возвращает (KeyDetails.IsValid() ? KeyDetails->IsTouch() : false)
```

<a id="sym-1442272"></a>

## FKey::IsMouseButton

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1338 · function

```
bool FKey::IsMouseButton() const
```

AST · строки 1338–1342

```
1340 Вызывает ConditionalLookupKeyDetails()
1341 Возвращает (KeyDetails.IsValid() ? KeyDetails->IsMouseButton() : false)
```

<a id="sym-1442273"></a>

## FKey::IsButtonAxis

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1344 · function

```
bool FKey::IsButtonAxis() const
```

AST · строки 1344–1348

```
1346 Вызывает ConditionalLookupKeyDetails()
1347 Возвращает (KeyDetails.IsValid() ? KeyDetails->IsButtonAxis() : false)
```

<a id="sym-1442274"></a>

## FKey::IsAxis1D

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1350 · function

```
bool FKey::IsAxis1D() const
```

AST · строки 1350–1354

```
1352 Вызывает ConditionalLookupKeyDetails()
1353 Возвращает (KeyDetails.IsValid() ? KeyDetails->IsAxis1D() : false)
```

<a id="sym-1442275"></a>

## FKey::IsAxis2D

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1356 · function

```
bool FKey::IsAxis2D() const
```

AST · строки 1356–1360

```
1358 Вызывает ConditionalLookupKeyDetails()
1359 Возвращает (KeyDetails.IsValid() ? KeyDetails->IsAxis2D() : false)
```

<a id="sym-1442276"></a>

## FKey::IsAxis3D

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1362 · function

```
bool FKey::IsAxis3D() const
```

AST · строки 1362–1366

```
1364 Вызывает ConditionalLookupKeyDetails()
1365 Возвращает (KeyDetails.IsValid() ? KeyDetails->IsAxis3D() : false)
```

<a id="sym-1442277"></a>

## FKey::IsDigital

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1368 · function

```
bool FKey::IsDigital() const
```

AST · строки 1368–1372

```
1370 Вызывает ConditionalLookupKeyDetails()
1371 Возвращает (KeyDetails.IsValid() ? KeyDetails->IsDigital() : false)
```

<a id="sym-1442278"></a>

## FKey::IsAnalog

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1374 · function

```
bool FKey::IsAnalog() const
```

AST · строки 1374–1378

```
1376 Вызывает ConditionalLookupKeyDetails()
1377 Возвращает (KeyDetails.IsValid() ? KeyDetails->IsAnalog() : false)
```

<a id="sym-1442279"></a>

## FKey::IsVirtual

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1380 · function

```
bool FKey::IsVirtual() const
```

AST · строки 1380–1384

```
1382 Вызывает ConditionalLookupKeyDetails()
1383 Возвращает (KeyDetails.IsValid() ? KeyDetails->IsVirtual() : false)
```

<a id="sym-1442280"></a>

## FKey::IsBindableInBlueprints

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1386 · function

```
bool FKey::IsBindableInBlueprints() const
```

AST · строки 1386–1390

```
1388 Вызывает ConditionalLookupKeyDetails()
1389 Возвращает (KeyDetails.IsValid() ? KeyDetails->IsBindableInBlueprints() : false)
```

<a id="sym-1442281"></a>

## FKey::ShouldUpdateAxisWithoutSamples

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1392 · function

```
bool FKey::ShouldUpdateAxisWithoutSamples() const
```

AST · строки 1392–1396

```
1394 Вызывает ConditionalLookupKeyDetails()
1395 Возвращает (KeyDetails.IsValid() ? KeyDetails->ShouldUpdateAxisWithoutSamples() : false)
```

<a id="sym-1442282"></a>

## FKey::IsBindableToActions

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1398 · function

```
bool FKey::IsBindableToActions() const
```

AST · строки 1398–1402

```
1400 Вызывает ConditionalLookupKeyDetails()
1401 Возвращает (KeyDetails.IsValid() ? KeyDetails->IsBindableToActions() : false)
```

<a id="sym-1442283"></a>

## FKey::IsDeprecated

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1404 · function

```
bool FKey::IsDeprecated() const
```

AST · строки 1404–1408

```
1406 Вызывает ConditionalLookupKeyDetails()
1407 Возвращает (KeyDetails.IsValid() ? KeyDetails->IsDeprecated() : false)
```

<a id="sym-1442284"></a>

## FKey::IsGesture

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1410 · function

```
bool FKey::IsGesture() const
```

AST · строки 1410–1414

```
1412 Вызывает ConditionalLookupKeyDetails()
1413 Возвращает (KeyDetails.IsValid() ? KeyDetails->IsGesture() : false)
```

<a id="sym-1442285"></a>

## FKeyDetails::GetDisplayName

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1416 · function

```
FText FKeyDetails::GetDisplayName(const bool bLongDisplayName) const
```

AST · строки 1416–1419

```
1418 Возвращает ((bLongDisplayName || !ShortDisplayName.IsSet()) ? LongDisplayName.Get() : ShortDisplayName.Get())
```

<a id="sym-1442286"></a>

## FKey::GetDisplayName

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1421 · function

```
FText FKey::GetDisplayName(const bool bLongDisplayName) const
```

AST · строки 1421–1425

```
1423 Вызывает ConditionalLookupKeyDetails()
1424 Возвращает (KeyDetails.IsValid() ? KeyDetails->GetDisplayName(bLongDisplayName) : FText::FromName(KeyName))
```

<a id="sym-1442287"></a>

## FKey::GetMenuCategory

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1427 · function

```
FName FKey::GetMenuCategory() const
```

AST · строки 1427–1431

```
1429 Вызывает ConditionalLookupKeyDetails()
1430 Возвращает (KeyDetails.IsValid() ? KeyDetails->GetMenuCategory() : EKeys::NAME_KeyboardCategory)
```

<a id="sym-1442288"></a>

## FKey::GetPairedAxis

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1433 · function

```
EPairedAxis FKey::GetPairedAxis() const
```

AST · строки 1433–1437

```
1435 Вызывает ConditionalLookupKeyDetails()
1436 Возвращает (KeyDetails.IsValid() ? KeyDetails->GetPairedAxis() : EPairedAxis::Unpaired)
```

<a id="sym-1442289"></a>

## FKey::GetPairedAxisKey

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1439 · function

```
FKey FKey::GetPairedAxisKey() const
```

AST · строки 1439–1443

```
1441 Вызывает ConditionalLookupKeyDetails()
1442 Возвращает (KeyDetails.IsValid() ? KeyDetails->GetPairedAxisKey() : FKey())
```

<a id="sym-1442290"></a>

## FKey::GetVirtualKey

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1445 · function

```
FKey FKey::GetVirtualKey() const
```

AST · строки 1445–1449

```
1447 Вызывает ConditionalLookupKeyDetails()
1448 Возвращает (KeyDetails.IsValid() ? KeyDetails->GetVirtualKey() : FKey())
```

<a id="sym-1442291"></a>

## FKey::ConditionalLookupKeyDetails

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1451 · function

```
void FKey::ConditionalLookupKeyDetails() const
```

AST · строки 1451–1457

```
1453 Если (!KeyDetails.IsValid())
1455   Записывает в KeyDetails значение EKeys::GetKeyDetails(*this)
```

<a id="sym-1442292"></a>

## FKey::IsSameResolvedKey

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1459 · function

```
bool FKey::IsSameResolvedKey(const FKey & Other) const
```

AST · строки 1459–1464

```
1463 Возвращает GetVirtualKey() == Other.GetVirtualKey()
```

<a id="sym-1442293"></a>

## FKey::SerializeFromMismatchedTag

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1466 · function

```
bool FKey::SerializeFromMismatchedTag(struct FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 1466–1485

```
1468 Если (Tag.GetType().IsEnum(TEXT("EKeys")))
1470   Операция — Slot << KeyName
1471   Объявляет — const FString KeyNameString(KeyName.ToString());
1472   Объявляет — const int32 FindIndex(KeyNameString.Find(TEXT("EKeys::")));
1473   Если (FindIndex != INDEX_NONE)
1475     Записывает в KeyName значение *KeyNameString.RightChop(FindIndex + 7)
1476     Возвращает true
1479 Иначе
1479   Если (Tag.Type == NAME_NameProperty)
1481     Операция — Slot << KeyName
1484 Возвращает false
```

<a id="sym-1442294"></a>

## FKey::ExportTextItem

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1487 · function

```
bool FKey::ExportTextItem(FString & ValueStr,FKey const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 1487–1491

```
1489 Обновляет ValueStr операцией += с KeyName.ToString()
1490 Возвращает true
```

<a id="sym-1442295"></a>

## FKey::ImportTextItem

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1493 · function

```
bool FKey::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 1493–1507

```
1495 Объявляет — FString Temp;
1496 Объявляет — const TCHAR* NewBuffer = FPropertyHelpers::ReadToken(Buffer, Temp);
1497 Если (!NewBuffer)
1499   Возвращает false
1501 Записывает в Buffer значение NewBuffer
1502 Записывает в KeyName значение *Temp
1504 Вызывает ResetKey()
1506 Возвращает true
```

<a id="sym-1442296"></a>

## FKey::PostSerialize

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1509 · function

```
void FKey::PostSerialize(const FArchive & Ar)
```

Передаёт управление ResetKey без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1509–1512

```
1511 Вызывает ResetKey()
```

<a id="sym-1442297"></a>

## FKey::PostScriptConstruct

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1514 · function

```
void FKey::PostScriptConstruct()
```

Передаёт управление KeyDetails.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1514–1517

```
1516 Вызывает KeyDetails.Reset()
```

<a id="sym-1442298"></a>

## FKey::ResetKey

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1519 · function

```
void FKey::ResetKey()
```

AST · строки 1519–1534

```
1521 Вызывает KeyDetails.Reset()
1523 Объявляет — const FString KeyNameStr = KeyName.ToString();
1524 Если (KeyNameStr.StartsWith(FKey::SyntheticCharPrefix))
1527   Объявляет — const FString KeyNameStr2 = KeyNameStr.RightChop(FCString::Strlen(FKey::SyntheticCharPrefix));
1528   Объявляет — const uint32 CharCode = FCString::Atoi(*KeyNameStr2);
1529   Если (CharCode > 0)
1531     Вызывает FInputKeyManager::Get().GetKeyFromCodes(INDEX_NONE, CharCode)
```

<a id="sym-1442299"></a>

## FInputKeyManager::Get

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1541 · function

```
FInputKeyManager & FInputKeyManager::Get()
```

Границы Ctags · строки 1541–1550

```
1543 Вызывает LLM_SCOPE_BYTAG(InputCore_KeyManager)
1545 Если ( !Instance.IsValid() )
1547   Записывает в Instance значение MakeShareable( new FInputKeyManager() )
1549 Возвращает *Instance
```

<a id="sym-1442300"></a>

## FInputKeyManager::InitKeyMappings

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1552 · function

```
void FInputKeyManager::InitKeyMappings()
```

AST · строки 1552–1588

```
1554 Вызывает LLM_SCOPE_BYTAG(InputCore_KeyManager)
1556 Объявляет — static const uint32 MAX_KEY_MAPPINGS(256);
1557 Объявляет — uint32 KeyCodes[MAX_KEY_MAPPINGS], CharCodes[MAX_KEY_MAPPINGS];
1558 Объявляет — FString KeyNames[MAX_KEY_MAPPINGS], CharKeyNames[MAX_KEY_MAPPINGS];
1560 Объявляет — uint32 const CharKeyMapSize(FPlatformInput::GetCharKeyMap(CharCodes, CharKeyNames, MAX_KEY_MAPPINGS));
1561 Объявляет — uint32 const KeyMapSize(FPlatformInput::GetKeyMap(KeyCodes, KeyNames, MAX_KEY_MAPPINGS));
1565 Вызывает KeyMapVirtualToEnum.Reset()
1566 Вызывает KeyMapCharToEnum.Reset()
1567 Цикл — for (uint32 Idx=0; Idx<KeyMapSize; ++Idx)
1569   Объявляет — FKey Key(*KeyNames[Idx]);
1571   Если (!Key.IsValid())
1573     Вызывает EKeys::AddKey(FKeyDetails(Key, Key.GetDisplayName()))
1576   Вызывает KeyMapVirtualToEnum.Add(KeyCodes[Idx], Key)
1578 Цикл — for (uint32 Idx=0; Idx<CharKeyMapSize; ++Idx)
1581   Объявляет — const FKey Key(*CharKeyNames[Idx]);
1583   Если (ensureMsgf(Key.IsValid(), TEXT("Failed to get key for name %s"), *CharKeyNames[Idx]))
1585     Вызывает KeyMapCharToEnum.Add(CharCodes[Idx], Key)
```

<a id="sym-1442301"></a>

## FInputKeyManager::GetKeyFromCodes

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1595 · function

```
FKey FInputKeyManager::GetKeyFromCodes(const uint32 KeyCode,const uint32 CharCode) const
```

AST с фрагментами · строки 1595–1612

```
1597 Объявляет — const FKey* KeyPtr(KeyMapVirtualToEnum.Find(KeyCode));
1598 Если (KeyPtr == nullptr)
1600   Записывает в KeyPtr значение KeyMapCharToEnum.Find(CharCode)
1604 Если (KeyPtr == nullptr && CharCode > 32)
1606   Объявляет — FKey NewKey(*FString::Printf(TEXT("%s%d"), FKey::SyntheticCharPrefix, CharCode));
1607   Вызывает EKeys::AddKey(FKeyDetails(NewKey, FText::AsCultureInvariant(FString::Chr((TCHAR)CharCode)), FKeyDetails::NotBlueprintBindableKey | FKeyDetails::NotActionBindableKey))
1608   Вызывает const_cast<FInputKeyManager*>(this)->KeyMapCharToEnum.Add(CharCode, NewKey)
1609   Возвращает NewKey
1611 Возвращает KeyPtr ? *KeyPtr : EKeys::Invalid
```

<a id="sym-1442302"></a>

## FInputKeyManager::GetCodesFromKey

Source/Runtime/InputCore/Private/InputCoreTypes.cpp, строка 1614 · function

```
void FInputKeyManager::GetCodesFromKey(const FKey Key,const uint32 * & KeyCode,const uint32 * & CharCode) const
```

AST · строки 1614–1618

```
1616 Записывает в CharCode значение KeyMapCharToEnum.FindKey(Key)
1617 Записывает в KeyCode значение KeyMapVirtualToEnum.FindKey(Key)
```

<a id="sym-1442303"></a>

## FLinuxPlatformInput::GetKeyMap

Source/Runtime/InputCore/Private/Linux/LinuxPlatformInput.cpp, строка 9 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END uint32 FLinuxPlatformInput::GetKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

AST · строки 9–85

```
11 Операция — #define ADDKEYMAP(KeyCode, KeyName) if (NumMappings<MaxMappings) { KeyCodes[NumMappings]=KeyCode; KeyNames[NumMappings]=KeyName; ++NumMappings; };
13 Объявляет — uint32 NumMappings = 0;
15 Если (KeyCodes && KeyNames && (MaxMappings > 0))
17   Вызывает ADDKEYMAP(SDLK_BACKSPACE, TEXT("BackSpace"))
18   Вызывает ADDKEYMAP(SDLK_TAB, TEXT("Tab"))
19   Вызывает ADDKEYMAP(SDLK_RETURN, TEXT("Enter"))
20   Вызывает ADDKEYMAP(SDLK_RETURN2, TEXT("Enter"))
21   Вызывает ADDKEYMAP(SDLK_KP_ENTER, TEXT("Enter"))
22   Вызывает ADDKEYMAP(SDLK_PAUSE, TEXT("Pause"))
24   Вызывает ADDKEYMAP(SDLK_ESCAPE, TEXT("Escape"))
25   Вызывает ADDKEYMAP(SDLK_SPACE, TEXT("SpaceBar"))
26   Вызывает ADDKEYMAP(SDLK_PAGEUP, TEXT("PageUp"))
27   Вызывает ADDKEYMAP(SDLK_PAGEDOWN, TEXT("PageDown"))
28   Вызывает ADDKEYMAP(SDLK_END, TEXT("End"))
29   Вызывает ADDKEYMAP(SDLK_HOME, TEXT("Home"))
31   Вызывает ADDKEYMAP(SDLK_LEFT, TEXT("Left"))
32   Вызывает ADDKEYMAP(SDLK_UP, TEXT("Up"))
33   Вызывает ADDKEYMAP(SDLK_RIGHT, TEXT("Right"))
34   Вызывает ADDKEYMAP(SDLK_DOWN, TEXT("Down"))
36   Вызывает ADDKEYMAP(SDLK_INSERT, TEXT("Insert"))
37   Вызывает ADDKEYMAP(SDLK_DELETE, TEXT("Delete"))
39   Вызывает ADDKEYMAP(SDLK_F1, TEXT("F1"))
40   Вызывает ADDKEYMAP(SDLK_F2, TEXT("F2"))
41   Вызывает ADDKEYMAP(SDLK_F3, TEXT("F3"))
42   Вызывает ADDKEYMAP(SDLK_F4, TEXT("F4"))
43   Вызывает ADDKEYMAP(SDLK_F5, TEXT("F5"))
44   Вызывает ADDKEYMAP(SDLK_F6, TEXT("F6"))
45   Вызывает ADDKEYMAP(SDLK_F7, TEXT("F7"))
46   Вызывает ADDKEYMAP(SDLK_F8, TEXT("F8"))
47   Вызывает ADDKEYMAP(SDLK_F9, TEXT("F9"))
48   Вызывает ADDKEYMAP(SDLK_F10, TEXT("F10"))
49   Вызывает ADDKEYMAP(SDLK_F11, TEXT("F11"))
50   Вызывает ADDKEYMAP(SDLK_F12, TEXT("F12"))
52   Вызывает ADDKEYMAP(SDLK_LCTRL, TEXT("LeftControl"))
53   Вызывает ADDKEYMAP(SDLK_LSHIFT, TEXT("LeftShift"))
54   Вызывает ADDKEYMAP(SDLK_LALT, TEXT("LeftAlt"))
55   Вызывает ADDKEYMAP(SDLK_LGUI, TEXT("LeftCommand"))
56   Вызывает ADDKEYMAP(SDLK_RCTRL, TEXT("RightControl"))
57   Вызывает ADDKEYMAP(SDLK_RSHIFT, TEXT("RightShift"))
58   Вызывает ADDKEYMAP(SDLK_RALT, TEXT("RightAlt"))
59   Вызывает ADDKEYMAP(SDLK_RGUI, TEXT("RightCommand"))
61   Вызывает ADDKEYMAP(SDLK_KP_0, TEXT("NumPadZero"))
62   Вызывает ADDKEYMAP(SDLK_KP_1, TEXT("NumPadOne"))
63   Вызывает ADDKEYMAP(SDLK_KP_2, TEXT("NumPadTwo"))
64   Вызывает ADDKEYMAP(SDLK_KP_3, TEXT("NumPadThree"))
65   Вызывает ADDKEYMAP(SDLK_KP_4, TEXT("NumPadFour"))
66   Вызывает ADDKEYMAP(SDLK_KP_5, TEXT("NumPadFive"))
67   Вызывает ADDKEYMAP(SDLK_KP_6, TEXT("NumPadSix"))
68   Вызывает ADDKEYMAP(SDLK_KP_7, TEXT("NumPadSeven"))
69   Вызывает ADDKEYMAP(SDLK_KP_8, TEXT("NumPadEight"))
70   Вызывает ADDKEYMAP(SDLK_KP_9, TEXT("NumPadNine"))
71   Вызывает ADDKEYMAP(SDLK_KP_MULTIPLY, TEXT("Multiply"))
72   Вызывает ADDKEYMAP(SDLK_KP_PLUS, TEXT("Add"))
73   Вызывает ADDKEYMAP(SDLK_KP_MINUS, TEXT("Subtract"))
74   Вызывает ADDKEYMAP(SDLK_KP_DECIMAL, TEXT("Decimal"))
75   Вызывает ADDKEYMAP(SDLK_KP_DIVIDE, TEXT("Divide"))
77   Вызывает ADDKEYMAP(SDLK_CAPSLOCK, TEXT("CapsLock"))
78   Вызывает ADDKEYMAP(SDLK_NUMLOCKCLEAR, TEXT("NumLock"))
79   Вызывает ADDKEYMAP(SDLK_SCROLLLOCK, TEXT("ScrollLock"))
81 Операция — #undef ADDKEYMAP
83 Вызывает check(NumMappings < MaxMappings)
84 Возвращает NumMappings
```

<a id="sym-1442304"></a>

## FLinuxPlatformInput::GetCharKeyMap

Source/Runtime/InputCore/Private/Linux/LinuxPlatformInput.cpp, строка 87 · function

```
uint32 FLinuxPlatformInput::GetCharKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

Возвращает результат FGenericPlatformInput::GetStandardPrintableKeyMap с аргументами KeyCodes, KeyNames, MaxMappings, false, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает FGenericPlatformInput::GetStandardPrintableKeyMap(KeyCodes, KeyNames, MaxMappings, false, true)
```

<a id="sym-1442305"></a>

## FMacPlatformInput::GetKeyMap

Source/Runtime/InputCore/Private/Mac/MacPlatformInput.cpp, строка 7 · function

```
uint32 FMacPlatformInput::GetKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

AST · строки 7–79

```
9 Операция — #define ADDKEYMAP(KeyCode, KeyName) if (NumMappings<MaxMappings) { KeyCodes[NumMappings]=KeyCode; KeyNames[NumMappings]=KeyName; ++NumMappings; };
11 Объявляет — uint32 NumMappings = 0;
13 Если ( KeyCodes && KeyNames && (MaxMappings > 0) )
15   Вызывает ADDKEYMAP( kVK_Delete, TEXT("BackSpace") )
16   Вызывает ADDKEYMAP( kVK_Tab, TEXT("Tab") )
17   Вызывает ADDKEYMAP( kVK_Return, TEXT("Enter") )
18   Вызывает ADDKEYMAP( kVK_ANSI_KeypadEnter, TEXT("Enter") )
20   Вызывает ADDKEYMAP( kVK_CapsLock, TEXT("CapsLock") )
21   Вызывает ADDKEYMAP( kVK_Escape, TEXT("Escape") )
22   Вызывает ADDKEYMAP( kVK_Space, TEXT("SpaceBar") )
23   Вызывает ADDKEYMAP( kVK_PageUp, TEXT("PageUp") )
24   Вызывает ADDKEYMAP( kVK_PageDown, TEXT("PageDown") )
25   Вызывает ADDKEYMAP( kVK_End, TEXT("End") )
26   Вызывает ADDKEYMAP( kVK_Home, TEXT("Home") )
28   Вызывает ADDKEYMAP( kVK_LeftArrow, TEXT("Left") )
29   Вызывает ADDKEYMAP( kVK_UpArrow, TEXT("Up") )
30   Вызывает ADDKEYMAP( kVK_RightArrow, TEXT("Right") )
31   Вызывает ADDKEYMAP( kVK_DownArrow, TEXT("Down") )
33   Вызывает ADDKEYMAP( kVK_ForwardDelete, TEXT("Delete") )
35   Вызывает ADDKEYMAP( kVK_ANSI_Keypad0, TEXT("NumPadZero") )
36   Вызывает ADDKEYMAP( kVK_ANSI_Keypad1, TEXT("NumPadOne") )
37   Вызывает ADDKEYMAP( kVK_ANSI_Keypad2, TEXT("NumPadTwo") )
38   Вызывает ADDKEYMAP( kVK_ANSI_Keypad3, TEXT("NumPadThree") )
39   Вызывает ADDKEYMAP( kVK_ANSI_Keypad4, TEXT("NumPadFour") )
40   Вызывает ADDKEYMAP( kVK_ANSI_Keypad5, TEXT("NumPadFive") )
41   Вызывает ADDKEYMAP( kVK_ANSI_Keypad6, TEXT("NumPadSix") )
42   Вызывает ADDKEYMAP( kVK_ANSI_Keypad7, TEXT("NumPadSeven") )
43   Вызывает ADDKEYMAP( kVK_ANSI_Keypad8, TEXT("NumPadEight") )
44   Вызывает ADDKEYMAP( kVK_ANSI_Keypad9, TEXT("NumPadNine") )
46   Вызывает ADDKEYMAP( kVK_ANSI_KeypadMultiply, TEXT("Multiply") )
47   Вызывает ADDKEYMAP( kVK_ANSI_KeypadPlus, TEXT("Add") )
48   Вызывает ADDKEYMAP( kVK_ANSI_KeypadMinus, TEXT("Subtract") )
49   Вызывает ADDKEYMAP( kVK_ANSI_KeypadDecimal, TEXT("Decimal") )
50   Вызывает ADDKEYMAP( kVK_ANSI_KeypadDivide, TEXT("Divide") )
52   Вызывает ADDKEYMAP( kVK_F1, TEXT("F1") )
53   Вызывает ADDKEYMAP( kVK_F2, TEXT("F2") )
54   Вызывает ADDKEYMAP( kVK_F3, TEXT("F3") )
55   Вызывает ADDKEYMAP( kVK_F4, TEXT("F4") )
56   Вызывает ADDKEYMAP( kVK_F5, TEXT("F5") )
57   Вызывает ADDKEYMAP( kVK_F6, TEXT("F6") )
58   Вызывает ADDKEYMAP( kVK_F7, TEXT("F7") )
59   Вызывает ADDKEYMAP( kVK_F8, TEXT("F8") )
60   Вызывает ADDKEYMAP( kVK_F9, TEXT("F9") )
61   Вызывает ADDKEYMAP( kVK_F10, TEXT("F10") )
62   Вызывает ADDKEYMAP( kVK_F11, TEXT("F11") )
63   Вызывает ADDKEYMAP( kVK_F12, TEXT("F12") )
65   Вызывает ADDKEYMAP( MMK_RightControl, TEXT("RightControl") )
66   Вызывает ADDKEYMAP( MMK_LeftControl, TEXT("LeftControl") )
67   Вызывает ADDKEYMAP( MMK_LeftShift, TEXT("LeftShift") )
68   Вызывает ADDKEYMAP( MMK_CapsLock, TEXT("CapsLock") )
69   Вызывает ADDKEYMAP( MMK_LeftAlt, TEXT("LeftAlt") )
70   Вызывает ADDKEYMAP( MMK_LeftCommand, TEXT("LeftCommand") )
71   Вызывает ADDKEYMAP( MMK_RightShift, TEXT("RightShift") )
72   Вызывает ADDKEYMAP( MMK_RightAlt, TEXT("RightAlt") )
73   Вызывает ADDKEYMAP( MMK_RightCommand, TEXT("RightCommand") )
75 Операция — #undef ADDKEYMAP
77 Вызывает check(NumMappings < MaxMappings)
78 Возвращает NumMappings
```

<a id="sym-1442306"></a>

## FMacPlatformInput::GetCharKeyMap

Source/Runtime/InputCore/Private/Mac/MacPlatformInput.cpp, строка 81 · function

```
uint32 FMacPlatformInput::GetCharKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

Возвращает результат FGenericPlatformInput::GetStandardPrintableKeyMap с аргументами KeyCodes, KeyNames, MaxMappings, false, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает FGenericPlatformInput::GetStandardPrintableKeyMap(KeyCodes, KeyNames, MaxMappings, false, true)
```

<a id="sym-1442307"></a>

## FMacPlatformInput::GetPlatformDeleteKey

Source/Runtime/InputCore/Private/Mac/MacPlatformInput.cpp, строка 86 · function

```
FKey FMacPlatformInput::GetPlatformDeleteKey()
```

AST · строки 86–97

```
90 Объявляет — bool bPlatformDeleteIsBackspace = true;
91 Если (GConfig)
93   Вызывает GConfig->GetBool(TEXT("MacInput"), TEXT("bPlatformDeleteIsBackspace"), bPlatformDeleteIsBackspace, GInputIni)
96 Возвращает bPlatformDeleteIsBackspace ? EKeys::BackSpace : EKeys::Delete
```

<a id="sym-1442308"></a>

## FMacPlatformInput::GetMacNativeModifierKeyCode

Source/Runtime/InputCore/Private/Mac/MacPlatformInput.cpp, строка 99 · function

```
uint32 FMacPlatformInput::GetMacNativeModifierKeyCode(uint32 ModifierKeyCode)
```

AST · строки 99–123

```
101 Выбор ветви — switch(ModifierKeyCode)
103   Ветка MMK_RightCommand
104   Ветка MMK_LeftCommand
105     Возвращает kVK_Command
106   Ветка MMK_LeftShift
107     Возвращает kVK_Shift
108   Ветка MMK_CapsLock
109     Возвращает kVK_CapsLock
110   Ветка MMK_LeftAlt
111     Возвращает kVK_Option
112   Ветка MMK_LeftControl
113     Возвращает kVK_Control
114   Ветка MMK_RightShift
115     Возвращает kVK_RightShift
116   Ветка MMK_RightAlt
117     Возвращает kVK_RightOption
118   Ветка MMK_RightControl
119     Возвращает kVK_RightControl
120   Ветка default
121     Возвращает ModifierKeyCode
```

<a id="sym-1442309"></a>

## FWindowsPlatformInput::GetKeyMap

Source/Runtime/InputCore/Private/Windows/WindowsPlatformInput.cpp, строка 6 · function

```
uint32 FWindowsPlatformInput::GetKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

AST · строки 6–122

```
8 Операция — #define ADDKEYMAP(KeyCode, KeyName) if (NumMappings<MaxMappings) { KeyCodes[NumMappings]=KeyCode; KeyNames[NumMappings]=KeyName; ++NumMappings; };
10 Объявляет — uint32 NumMappings = 0;
12 Если ( KeyCodes && KeyNames && (MaxMappings > 0) )
14   Вызывает ADDKEYMAP( VK_LBUTTON, TEXT("LeftMouseButton") )
15   Вызывает ADDKEYMAP( VK_RBUTTON, TEXT("RightMouseButton") )
16   Вызывает ADDKEYMAP( VK_MBUTTON, TEXT("MiddleMouseButton") )
18   Вызывает ADDKEYMAP( VK_XBUTTON1, TEXT("ThumbMouseButton") )
19   Вызывает ADDKEYMAP( VK_XBUTTON2, TEXT("ThumbMouseButton2") )
21   Вызывает ADDKEYMAP( VK_BACK, TEXT("BackSpace") )
22   Вызывает ADDKEYMAP( VK_TAB, TEXT("Tab") )
23   Вызывает ADDKEYMAP( VK_RETURN, TEXT("Enter") )
24   Вызывает ADDKEYMAP( VK_PAUSE, TEXT("Pause") )
26   Вызывает ADDKEYMAP( VK_CAPITAL, TEXT("CapsLock") )
27   Вызывает ADDKEYMAP( VK_ESCAPE, TEXT("Escape") )
28   Вызывает ADDKEYMAP( VK_SPACE, TEXT("SpaceBar") )
29   Вызывает ADDKEYMAP( VK_PRIOR, TEXT("PageUp") )
30   Вызывает ADDKEYMAP( VK_NEXT, TEXT("PageDown") )
31   Вызывает ADDKEYMAP( VK_END, TEXT("End") )
32   Вызывает ADDKEYMAP( VK_HOME, TEXT("Home") )
34   Вызывает ADDKEYMAP( VK_LEFT, TEXT("Left") )
35   Вызывает ADDKEYMAP( VK_UP, TEXT("Up") )
36   Вызывает ADDKEYMAP( VK_RIGHT, TEXT("Right") )
37   Вызывает ADDKEYMAP( VK_DOWN, TEXT("Down") )
39   Вызывает ADDKEYMAP( VK_INSERT, TEXT("Insert") )
40   Вызывает ADDKEYMAP( VK_DELETE, TEXT("Delete") )
42   Вызывает ADDKEYMAP( VK_NUMPAD0, TEXT("NumPadZero") )
43   Вызывает ADDKEYMAP( VK_NUMPAD1, TEXT("NumPadOne") )
44   Вызывает ADDKEYMAP( VK_NUMPAD2, TEXT("NumPadTwo") )
45   Вызывает ADDKEYMAP( VK_NUMPAD3, TEXT("NumPadThree") )
46   Вызывает ADDKEYMAP( VK_NUMPAD4, TEXT("NumPadFour") )
47   Вызывает ADDKEYMAP( VK_NUMPAD5, TEXT("NumPadFive") )
48   Вызывает ADDKEYMAP( VK_NUMPAD6, TEXT("NumPadSix") )
49   Вызывает ADDKEYMAP( VK_NUMPAD7, TEXT("NumPadSeven") )
50   Вызывает ADDKEYMAP( VK_NUMPAD8, TEXT("NumPadEight") )
51   Вызывает ADDKEYMAP( VK_NUMPAD9, TEXT("NumPadNine") )
53   Вызывает ADDKEYMAP( VK_MULTIPLY, TEXT("Multiply") )
54   Вызывает ADDKEYMAP( VK_ADD, TEXT("Add") )
55   Вызывает ADDKEYMAP( VK_SUBTRACT, TEXT("Subtract") )
56   Вызывает ADDKEYMAP( VK_DECIMAL, TEXT("Decimal") )
57   Вызывает ADDKEYMAP( VK_DIVIDE, TEXT("Divide") )
59   Вызывает ADDKEYMAP( VK_F1, TEXT("F1") )
60   Вызывает ADDKEYMAP( VK_F2, TEXT("F2") )
61   Вызывает ADDKEYMAP( VK_F3, TEXT("F3") )
62   Вызывает ADDKEYMAP( VK_F4, TEXT("F4") )
63   Вызывает ADDKEYMAP( VK_F5, TEXT("F5") )
64   Вызывает ADDKEYMAP( VK_F6, TEXT("F6") )
65   Вызывает ADDKEYMAP( VK_F7, TEXT("F7") )
66   Вызывает ADDKEYMAP( VK_F8, TEXT("F8") )
67   Вызывает ADDKEYMAP( VK_F9, TEXT("F9") )
68   Вызывает ADDKEYMAP( VK_F10, TEXT("F10") )
69   Вызывает ADDKEYMAP( VK_F11, TEXT("F11") )
70   Вызывает ADDKEYMAP( VK_F12, TEXT("F12") )
72   Вызывает ADDKEYMAP( VK_NUMLOCK, TEXT("NumLock") )
74   Вызывает ADDKEYMAP( VK_SCROLL, TEXT("ScrollLock") )
76   Вызывает ADDKEYMAP( VK_LSHIFT, TEXT("LeftShift") )
77   Вызывает ADDKEYMAP( VK_RSHIFT, TEXT("RightShift") )
78   Вызывает ADDKEYMAP( VK_LCONTROL, TEXT("LeftControl") )
79   Вызывает ADDKEYMAP( VK_RCONTROL, TEXT("RightControl") )
80   Вызывает ADDKEYMAP( VK_LMENU, TEXT("LeftAlt") )
81   Вызывает ADDKEYMAP( VK_RMENU, TEXT("RightAlt") )
82   Вызывает ADDKEYMAP( VK_LWIN, TEXT("LeftCommand") )
83   Вызывает ADDKEYMAP( VK_RWIN, TEXT("RightCommand") )
85   Объявляет — TMap<uint32, uint32> ScanToVKMap;
86   Операция — #define MAP_OEM_VK_TO_SCAN(KeyCode) { const uint32 CharCode = MapVirtualKey(KeyCode,2); if (CharCode != 0) { ScanToVKMap.Add(CharCode,KeyCode); } }
87   Вызывает MAP_OEM_VK_TO_SCAN(VK_OEM_1)
88   Вызывает MAP_OEM_VK_TO_SCAN(VK_OEM_2)
89   Вызывает MAP_OEM_VK_TO_SCAN(VK_OEM_3)
90   Вызывает MAP_OEM_VK_TO_SCAN(VK_OEM_4)
91   Вызывает MAP_OEM_VK_TO_SCAN(VK_OEM_5)
92   Вызывает MAP_OEM_VK_TO_SCAN(VK_OEM_6)
93   Вызывает MAP_OEM_VK_TO_SCAN(VK_OEM_7)
94   Вызывает MAP_OEM_VK_TO_SCAN(VK_OEM_8)
95   Вызывает MAP_OEM_VK_TO_SCAN(VK_OEM_PLUS)
96   Вызывает MAP_OEM_VK_TO_SCAN(VK_OEM_COMMA)
97   Вызывает MAP_OEM_VK_TO_SCAN(VK_OEM_MINUS)
98   Вызывает MAP_OEM_VK_TO_SCAN(VK_OEM_PERIOD)
99   Вызывает MAP_OEM_VK_TO_SCAN(VK_OEM_102)
100   Операция — #undef MAP_OEM_VK_TO_SCAN
102   Объявляет — static const uint32 MAX_KEY_MAPPINGS(256);
103   Объявляет — uint32 CharCodes[MAX_KEY_MAPPINGS];
104   Объявляет — FString CharKeyNames[MAX_KEY_MAPPINGS];
105   Объявляет — const int32 CharMappings = GetCharKeyMap(CharCodes, CharKeyNames, MAX_KEY_MAPPINGS);
107   Цикл — for (int32 MappingIndex = 0; MappingIndex < CharMappings; ++MappingIndex)
109     Вызывает ScanToVKMap.Remove(CharCodes[MappingIndex])
112   Цикл — for (auto It(ScanToVKMap.CreateConstIterator()); It; ++It)
114     Вызывает ADDKEYMAP(It.Value(), FString::Chr((TCHAR)It.Key()))
118 Вызывает check(NumMappings < MaxMappings)
119 Возвращает NumMappings
121 Операция — #undef ADDKEYMAP
```

<a id="sym-1442310"></a>

## FWindowsPlatformInput::GetCharKeyMap

Source/Runtime/InputCore/Private/Windows/WindowsPlatformInput.cpp, строка 124 · function

```
uint32 FWindowsPlatformInput::GetCharKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

Возвращает результат FGenericPlatformInput::GetStandardPrintableKeyMap с аргументами KeyCodes, KeyNames, MaxMappings, true, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает FGenericPlatformInput::GetStandardPrintableKeyMap(KeyCodes, KeyNames, MaxMappings, true, false)
```

<a id="sym-1442311"></a>

## FAndroidPlatformInput::GetCharKeyMap

Source/Runtime/InputCore/Public/Android/AndroidPlatformInput.h, строка 10 · prototype

```
uint32 FAndroidPlatformInput::GetCharKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442240)

<a id="sym-1442312"></a>

## FAndroidPlatformInput::GetKeyMap

Source/Runtime/InputCore/Public/Android/AndroidPlatformInput.h, строка 11 · prototype

```
uint32 FAndroidPlatformInput::GetKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442241)

<a id="sym-1442313"></a>

## FGenericPlatformInput::GetKeyMap

Source/Runtime/InputCore/Public/GenericPlatform/GenericPlatformInput.h, строка 14 · function

```
uint32 FGenericPlatformInput::GetKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

AST · строки 14–17

```
16 Возвращает 0
```

<a id="sym-1442314"></a>

## FGenericPlatformInput::GetCharKeyMap

Source/Runtime/InputCore/Public/GenericPlatform/GenericPlatformInput.h, строка 19 · function

```
uint32 FGenericPlatformInput::GetCharKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

AST · строки 19–22

```
21 Возвращает 0
```

<a id="sym-1442315"></a>

## FGenericPlatformInput::RemapKey

Source/Runtime/InputCore/Public/GenericPlatform/GenericPlatformInput.h, строка 25 · function

```
FKey FGenericPlatformInput::RemapKey(FKey Key)
```

AST · строки 25–25

```
25 Возвращает Key
```

<a id="sym-1442316"></a>

## FGenericPlatformInput::GetGamepadAcceptKey

Source/Runtime/InputCore/Public/GenericPlatform/GenericPlatformInput.h, строка 27 · function

```
FKey FGenericPlatformInput::GetGamepadAcceptKey()
```

AST · строки 27–30

```
29 Возвращает EKeys::Gamepad_FaceButton_Bottom
```

<a id="sym-1442317"></a>

## FGenericPlatformInput::GetGamepadBackKey

Source/Runtime/InputCore/Public/GenericPlatform/GenericPlatformInput.h, строка 32 · function

```
FKey FGenericPlatformInput::GetGamepadBackKey()
```

AST · строки 32–35

```
34 Возвращает EKeys::Gamepad_FaceButton_Right
```

<a id="sym-1442318"></a>

## FGenericPlatformInput::GetPlatformDeleteKey

Source/Runtime/InputCore/Public/GenericPlatform/GenericPlatformInput.h, строка 37 · function

```
FKey FGenericPlatformInput::GetPlatformDeleteKey()
```

AST · строки 37–40

```
39 Возвращает EKeys::Delete
```

<a id="sym-1442319"></a>

## FGenericPlatformInput::GetStandardPrintableKeyMap

Source/Runtime/InputCore/Public/GenericPlatform/GenericPlatformInput.h, строка 50 · prototype

```
uint32 FGenericPlatformInput::GetStandardPrintableKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings,bool bMapUppercaseKeys,bool bMapLowercaseKeys)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442242)

Комментарий исходника

```
Retrieves some standard key code mappings (usually called by a subclass's GetCharKeyMap)

@param OutKeyMap Key map to add to.
@param bMapUppercaseKeys If true, will map A, B, C, etc to EKeys::A, EKeys::B, EKeys::C
@param bMapLowercaseKeys If true, will map a, b, c, etc to EKeys::A, EKeys::B, EKeys::C
```

<a id="sym-1442320"></a>

## IInputDebuggingInterface::GetModularFeatureName

Source/Runtime/InputCore/Public/IInputDebuggingInterface.h, строка 16 · function

```
FName IInputDebuggingInterface::GetModularFeatureName()
```

AST · строки 16–20

```
18 Объявляет — static FName FeatureName = FName("InputDebuggingInterface");
19 Возвращает FeatureName
```

<a id="sym-1442321"></a>

## IInputDebuggingInterface::IsAvailable

Source/Runtime/InputCore/Public/IInputDebuggingInterface.h, строка 22 · function

```
bool IInputDebuggingInterface::IsAvailable()
```

AST · строки 22–25

```
24 Возвращает IModularFeatures::Get().IsModularFeatureAvailable(GetModularFeatureName())
```

<a id="sym-1442322"></a>

## IInputDebuggingInterface::Get

Source/Runtime/InputCore/Public/IInputDebuggingInterface.h, строка 27 · function

```
IInputDebuggingInterface & IInputDebuggingInterface::Get()
```

Границы Ctags · строки 27–30

```
29 Возвращает IModularFeatures::Get().GetModularFeature<IInputDebuggingInterface>(GetModularFeatureName())
```

<a id="sym-1442323"></a>

## FIOSPlatformInput::GetKeyMap

Source/Runtime/InputCore/Public/IOS/IOSPlatformInput.h, строка 10 · prototype

```
uint32 FIOSPlatformInput::GetKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442243)

<a id="sym-1442324"></a>

## FIOSPlatformInput::GetCharKeyMap

Source/Runtime/InputCore/Public/IOS/IOSPlatformInput.h, строка 11 · prototype

```
uint32 FIOSPlatformInput::GetCharKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442244)

<a id="sym-1442325"></a>

## FInputCoreModule::StartupModule

Source/Runtime/InputCore/Public/InputCoreModule.h, строка 18 · prototype

```
void FInputCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442246)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
Overloaded to allow the default subsystem a chance to load
```

<a id="sym-1442326"></a>

## FLinuxPlatformInput::GetKeyMap

Source/Runtime/InputCore/Public/Linux/LinuxPlatformInput.h, строка 11 · prototype

```
uint32 FLinuxPlatformInput::GetKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1442327"></a>

## FLinuxPlatformInput::GetCharKeyMap

Source/Runtime/InputCore/Public/Linux/LinuxPlatformInput.h, строка 12 · prototype

```
uint32 FLinuxPlatformInput::GetCharKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442304)

<a id="sym-1442328"></a>

## FMacPlatformInput::GetKeyMap

Source/Runtime/InputCore/Public/Mac/MacPlatformInput.h, строка 10 · prototype

```
uint32 FMacPlatformInput::GetKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442305)

<a id="sym-1442329"></a>

## FMacPlatformInput::GetCharKeyMap

Source/Runtime/InputCore/Public/Mac/MacPlatformInput.h, строка 11 · prototype

```
uint32 FMacPlatformInput::GetCharKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442306)

<a id="sym-1442330"></a>

## FMacPlatformInput::GetPlatformDeleteKey

Source/Runtime/InputCore/Public/Mac/MacPlatformInput.h, строка 12 · prototype

```
FKey FMacPlatformInput::GetPlatformDeleteKey()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442307)

<a id="sym-1442331"></a>

## FMacPlatformInput::GetMacNativeModifierKeyCode

Source/Runtime/InputCore/Public/Mac/MacPlatformInput.h, строка 13 · prototype

```
uint32 FMacPlatformInput::GetMacNativeModifierKeyCode(uint32 ModifierKeyCode)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442308)

<a id="sym-1442332"></a>

## FWindowsPlatformInput::GetKeyMap

Source/Runtime/InputCore/Public/Windows/WindowsPlatformInput.h, строка 10 · prototype

```
uint32 FWindowsPlatformInput::GetKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442309)

<a id="sym-1442333"></a>

## FWindowsPlatformInput::GetCharKeyMap

Source/Runtime/InputCore/Public/Windows/WindowsPlatformInput.h, строка 11 · prototype

```
uint32 FWindowsPlatformInput::GetCharKeyMap(uint32 * KeyCodes,FString * KeyNames,uint32 MaxMappings)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442310)

<a id="sym-1442334"></a>

## FInputDeviceModule::CreateInputDevice

Source/Runtime/InputDevice/Private/InputDeviceModule.cpp, строка 11 · function

```
TSharedPtr<class IInputDevice> FInputDeviceModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 11–15

```
13 Объявляет — TSharedPtr<IInputDevice> DummyVal = NULL;
14 Возвращает DummyVal
```

<a id="sym-1442335"></a>

## IMPLEMENT_MODULE

Source/Runtime/InputDevice/Private/InputDeviceModule.cpp, строка 18 · prototype

```
IMPLEMENT_MODULE(FInputDeviceModule,InputDevice)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1442336"></a>

## IHapticDevice::SetHapticFeedbackValues

Source/Runtime/InputDevice/Public/IHapticDevice.h, строка 19 · prototype

```
void IHapticDevice::SetHapticFeedbackValues(int32 ControllerId,int32 Hand,const FHapticFeedbackValues & Values)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442337"></a>

## IHapticDevice::GetHapticFrequencyRange

Source/Runtime/InputDevice/Public/IHapticDevice.h, строка 24 · prototype

```
void IHapticDevice::GetHapticFrequencyRange(float & MinFrequency,float & MaxFrequency) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442338"></a>

## IHapticDevice::GetHapticAmplitudeScale

Source/Runtime/InputDevice/Public/IHapticDevice.h, строка 29 · prototype

```
float IHapticDevice::GetHapticAmplitudeScale() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442339"></a>

## IInputDevice::~IInputDevice

Source/Runtime/InputDevice/Public/IInputDevice.h, строка 35 · prototype

```
IInputDevice::~IInputDevice()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442340"></a>

## IInputDevice::Tick

Source/Runtime/InputDevice/Public/IInputDevice.h, строка 38 · prototype

```
void IInputDevice::Tick(float DeltaTime)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442341"></a>

## IInputDevice::SendControllerEvents

Source/Runtime/InputDevice/Public/IInputDevice.h, строка 41 · prototype

```
void IInputDevice::SendControllerEvents()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442342"></a>

## IInputDevice::GetThreadAffinity

Source/Runtime/InputDevice/Public/IInputDevice.h, строка 49 · function

```
EInputDeviceThreadAffinity IInputDevice::GetThreadAffinity() const
```

AST · строки 49–49

```
49 Возвращает EInputDeviceThreadAffinity::GameThreadOnly
```

<a id="sym-1442343"></a>

## IInputDevice::SetMessageHandler

Source/Runtime/InputDevice/Public/IInputDevice.h, строка 52 · prototype

```
void IInputDevice::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442344"></a>

## IInputDevice::Exec

Source/Runtime/InputDevice/Public/IInputDevice.h, строка 55 · prototype

```
bool IInputDevice::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442345"></a>

## IInputDevice::SetChannelValue

Source/Runtime/InputDevice/Public/IInputDevice.h, строка 60 · prototype

```
void IInputDevice::SetChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442346"></a>

## IInputDevice::SetChannelValues

Source/Runtime/InputDevice/Public/IInputDevice.h, строка 61 · prototype

```
void IInputDevice::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & values)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442347"></a>

## IInputDevice::SupportsForceFeedback

Source/Runtime/InputDevice/Public/IInputDevice.h, строка 62 · function

```
bool IInputDevice::SupportsForceFeedback(int32 ControllerId)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–62

```
62 Возвращает true
```

<a id="sym-1442348"></a>

## IInputDevice::SetLightColor

Source/Runtime/InputDevice/Public/IInputDevice.h, строка 67 · function

```
void IInputDevice::SetLightColor(int32 ControllerId,FColor Color)
```

Границы Ctags · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1442349"></a>

## IInputDevice::ResetLightColor

Source/Runtime/InputDevice/Public/IInputDevice.h, строка 68 · function

```
void IInputDevice::ResetLightColor(int32 ControllerId)
```

Границы Ctags · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1442350"></a>

## IInputDevice::SetDeviceProperty

Source/Runtime/InputDevice/Public/IInputDevice.h, строка 77 · function

```
void IInputDevice::SetDeviceProperty(int32 ControllerId,const FInputDeviceProperty * Property)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-1442351"></a>

## IInputDevice::GetHapticDevice

Source/Runtime/InputDevice/Public/IInputDevice.h, строка 80 · function

```
class:IHapticDevice * IInputDevice::GetHapticDevice()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 80–83

```
82 Возвращает nullptr
```

<a id="sym-1442352"></a>

## IInputDevice::IsGamepadAttached

Source/Runtime/InputDevice/Public/IInputDevice.h, строка 85 · function

```
bool IInputDevice::IsGamepadAttached() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–88

```
87 Возвращает false
```

<a id="sym-1442353"></a>

## IInputDeviceModule::GetModularFeatureName

Source/Runtime/InputDevice/Public/IInputDeviceModule.h, строка 27 · function

```
FName IInputDeviceModule::GetModularFeatureName()
```

AST · строки 27–31

```
29 Объявляет — static FName FeatureName = FName("InputDevice");
30 Возвращает FeatureName
```

<a id="sym-1442354"></a>

## IInputDeviceModule::StartupModule

Source/Runtime/InputDevice/Public/IInputDeviceModule.h, строка 33 · function

```
void IInputDeviceModule::StartupModule()
```

AST · строки 33–36

```
35 Вызывает IModularFeatures::Get().RegisterModularFeature( GetModularFeatureName(), this )
```

<a id="sym-1442355"></a>

## IInputDeviceModule::Get

Source/Runtime/InputDevice/Public/IInputDeviceModule.h, строка 43 · function

```
IInputDeviceModule & IInputDeviceModule::Get()
```

Границы Ctags · строки 43–46

```
45 Возвращает FModuleManager::LoadModuleChecked< IInputDeviceModule >( "InputDevice" )
```

<a id="sym-1442356"></a>

## IInputDeviceModule::IsAvailable

Source/Runtime/InputDevice/Public/IInputDeviceModule.h, строка 53 · function

```
bool IInputDeviceModule::IsAvailable()
```

AST · строки 53–56

```
55 Возвращает FModuleManager::Get().IsModuleLoaded( "InputDevice" )
```

<a id="sym-1442357"></a>

## IInputDeviceModule::CreateInputDeviceIfPreferred

Source/Runtime/InputDevice/Public/IInputDeviceModule.h, строка 63 · function

```
TSharedPtr<IInputDevice> IInputDeviceModule::CreateInputDeviceIfPreferred(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 63–71

```
65 Если (!FGenericPlatformMisc::IsPreferredInputDevice(GetPreferredDeviceAPIString()))
67   Возвращает nullptr
70 Возвращает CreateInputDevice(InMessageHandler)
```

<a id="sym-1442358"></a>

## IInputDeviceModule::CreateInputDevice

Source/Runtime/InputDevice/Public/IInputDeviceModule.h, строка 79 · prototype

```
TSharedPtr<IInputDevice> IInputDeviceModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442359"></a>

## IInputDeviceModule::CreateInputDevice

Source/Runtime/InputDevice/Public/IInputDeviceModule.h, строка 89 · function

```
TSharedPtr<IInputDevice> IInputDeviceModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler,FInputDeviceCreationParameters InParams)
```

AST · строки 89–98

```
92 Если (InParams.bInitAsPrimaryDevice)
94   Возвращает CreateInputDevice(InMessageHandler)
97 Возвращает nullptr
```

<a id="sym-1442360"></a>

## IInputDeviceModule::GetPreferredDeviceAPIString

Source/Runtime/InputDevice/Public/IInputDeviceModule.h, строка 110 · function

```
const TCHAR * IInputDeviceModule::GetPreferredDeviceAPIString() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 110–113

```
112 Возвращает nullptr
```

<a id="sym-1442361"></a>

## LexToString

Source/Runtime/InstallBundleManager/Private/BundlePrereqCombinedStatusHelper.cpp, строка 10 · function

```
const TCHAR * LexToString(FInstallBundleCombinedProgressTracker::ECombinedBundleStatus Status)
```

AST · строки 10–24

```
12 Объявляет — static const TCHAR* Strings[] = { TEXT("Unknown"), TEXT("Initializing"), TEXT("Updating"), TEXT("Finishing"), TEXT("Finished"), TEXT("Count") };
22 Операция — static_assert(InstallBundleUtil::CastToUnderlying(FInstallBundleCombinedProgressTracker::ECombinedBundleStatus::Count) == UE_ARRAY_COUNT(Strings) - 1, "");
23 Возвращает Strings[InstallBundleUtil::CastToUnderlying(Status)]
```

<a id="sym-1442362"></a>

## FInstallBundleCombinedProgressTracker::FInstallBundleCombinedProgressTracker

Source/Runtime/InstallBundleManager/Private/BundlePrereqCombinedStatusHelper.cpp, строка 26 · function

```
FInstallBundleCombinedProgressTracker::FInstallBundleCombinedProgressTracker(bool bAutoTick,TUniqueFunction<void (const FCombinedProgress &)> InOnTick)
```

AST · строки 26–30

```
27 Инициализирует — : OnTick(MoveTemp(InOnTick))
29 Вызывает SetupDelegates(bAutoTick)
```

<a id="sym-1442363"></a>

## FInstallBundleCombinedProgressTracker::~FInstallBundleCombinedProgressTracker

Source/Runtime/InstallBundleManager/Private/BundlePrereqCombinedStatusHelper.cpp, строка 32 · function

```
FInstallBundleCombinedProgressTracker::~FInstallBundleCombinedProgressTracker()
```

Передаёт управление CleanUpDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает CleanUpDelegates()
```

<a id="sym-1442364"></a>

## FInstallBundleCombinedProgressTracker::FInstallBundleCombinedProgressTracker

Source/Runtime/InstallBundleManager/Private/BundlePrereqCombinedStatusHelper.cpp, строка 37 · function

```
FInstallBundleCombinedProgressTracker::FInstallBundleCombinedProgressTracker(const FInstallBundleCombinedProgressTracker & Other)
```

AST · строки 37–40

```
39 Записывает в *this значение Other
```

<a id="sym-1442365"></a>

## FInstallBundleCombinedProgressTracker::FInstallBundleCombinedProgressTracker

Source/Runtime/InstallBundleManager/Private/BundlePrereqCombinedStatusHelper.cpp, строка 42 · function

```
FInstallBundleCombinedProgressTracker::FInstallBundleCombinedProgressTracker(FInstallBundleCombinedProgressTracker && Other)
```

AST · строки 42–45

```
44 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1442366"></a>

## FInstallBundleCombinedProgressTracker::operator =

Source/Runtime/InstallBundleManager/Private/BundlePrereqCombinedStatusHelper.cpp, строка 47 · function

```
FInstallBundleCombinedProgressTracker & FInstallBundleCombinedProgressTracker::operator =(const FInstallBundleCombinedProgressTracker & Other)
```

Границы Ctags · строки 47–63

```
49 Если (this != &Other)
52   Записывает в RequiredBundleNames значение Other.RequiredBundleNames
53   Записывает в BundleStatusCache значение Other.BundleStatusCache
54   Записывает в CachedBundleWeights значение Other.CachedBundleWeights
55   Записывает в CurrentCombinedProgress значение Other.CurrentCombinedProgress
56   Записывает в InstallBundleManager значение Other.InstallBundleManager
59   Вызывает SetupDelegates(Other.TickHandle.IsValid())
62 Возвращает *this
```

<a id="sym-1442367"></a>

## FInstallBundleCombinedProgressTracker::operator =

Source/Runtime/InstallBundleManager/Private/BundlePrereqCombinedStatusHelper.cpp, строка 65 · function

```
FInstallBundleCombinedProgressTracker & FInstallBundleCombinedProgressTracker::operator =(FInstallBundleCombinedProgressTracker && Other)
```

Границы Ctags · строки 65–86

```
67 Если (this != &Other)
70   Записывает в CurrentCombinedProgress значение Other.CurrentCombinedProgress
71   Записывает в InstallBundleManager значение Other.InstallBundleManager
74   Записывает в RequiredBundleNames значение MoveTemp(Other.RequiredBundleNames)
75   Записывает в BundleStatusCache значение MoveTemp(Other.BundleStatusCache)
76   Записывает в CachedBundleWeights значение MoveTemp(Other.CachedBundleWeights)
79   Вызывает Other.CleanUpDelegates()
82   Вызывает SetupDelegates(Other.TickHandle.IsValid())
85 Возвращает *this
```

<a id="sym-1442368"></a>

## FInstallBundleCombinedProgressTracker::SetupDelegates

Source/Runtime/InstallBundleManager/Private/BundlePrereqCombinedStatusHelper.cpp, строка 88 · function

```
void FInstallBundleCombinedProgressTracker::SetupDelegates(bool bAutoTick)
```

AST · строки 88–98

```
90 Вызывает CleanUpDelegates()
92 Вызывает IInstallBundleManager::InstallBundleCompleteDelegate.AddRaw(this, &FInstallBundleCombinedProgressTracker::OnBundleInstallComplete)
93 Вызывает IInstallBundleManager::PausedBundleDelegate.AddRaw(this, &FInstallBundleCombinedProgressTracker::OnBundleInstallPauseChanged)
94 Если (bAutoTick)
96   Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FInstallBundleCombinedProgressTracker::Tick))
```

<a id="sym-1442369"></a>

## FInstallBundleCombinedProgressTracker::CleanUpDelegates

Source/Runtime/InstallBundleManager/Private/BundlePrereqCombinedStatusHelper.cpp, строка 100 · function

```
void FInstallBundleCombinedProgressTracker::CleanUpDelegates()
```

AST · строки 100–109

```
102 Вызывает IInstallBundleManager::InstallBundleCompleteDelegate.RemoveAll(this)
103 Вызывает IInstallBundleManager::PausedBundleDelegate.RemoveAll(this)
104 Если (TickHandle.IsValid())
106   Вызывает FTSTicker::RemoveTicker(TickHandle)
107   Вызывает TickHandle.Reset()
```

<a id="sym-1442370"></a>

## FInstallBundleCombinedProgressTracker::SetBundlesToTrackFromContentState

Source/Runtime/InstallBundleManager/Private/BundlePrereqCombinedStatusHelper.cpp, строка 111 · function

```
void FInstallBundleCombinedProgressTracker::SetBundlesToTrackFromContentState(const FInstallBundleCombinedContentState & BundleContentState,TArrayView<FName> BundlesToTrack)
```

AST · строки 111–182

```
113 Вызывает RequiredBundleNames.Empty()
114 Вызывает CachedBundleWeights.Empty()
115 Вызывает BundleStatusCache.Empty()
120 Объявляет — bool bAreAllBundlesZeroWeight = true;
121 Перебор — for (const TPair<FName, FInstallBundleContentState>& IndividualBundlePair : BundleContentState.IndividualBundleStates)
123   Объявляет — const FInstallBundleContentState& BundleState = IndividualBundlePair.Value;
124   Если (BundleState.Weight > SMALL_NUMBER)
126     Записывает в bAreAllBundlesZeroWeight значение false
127     Выходит из ближайшего цикла или switch — break;
131 Объявляет — bool bBundleNeedsUpdate = false;
132 Объявляет — float TotalWeight = 0.0f;
133 Перебор — for (const FName& Bundle : BundlesToTrack)
135   Объявляет — const FInstallBundleContentState* BundleState = BundleContentState.IndividualBundleStates.Find(Bundle);
136   Если (ensureAlwaysMsgf(BundleState, TEXT("Trying to track unknown bundle %s"), *Bundle.ToString()))
139     Если (!bAreAllBundlesZeroWeight && (BundleState->Weight <= SMALL_NUMBER))
141       Переходит к следующей итерации — continue;
145     Если (BundleState->State == EInstallBundleInstallState::NotInstalled || BundleState->State == EInstallBundleInstallState::NeedsUpdate)
147       Записывает в bBundleNeedsUpdate значение true
151     Вызывает RequiredBundleNames.Add(Bundle)
154     Объявляет — float Weight = bAreAllBundlesZeroWeight ? 1.0f : BundleState->Weight;
155     Записывает в CachedBundleWeights.FindOrAdd(Bundle) значение Weight
157     Обновляет TotalWeight операцией += с Weight
161 Записывает в CurrentCombinedProgress.bBundleRequiresUpdate значение bBundleNeedsUpdate
163 Если (TotalWeight > 0.0f)
165   Перебор — for (TPair<FName, float>& BundleWeightPair : CachedBundleWeights)
167     Обновляет BundleWeightPair.Value операцией /= с TotalWeight
172 Если (RequiredBundleNames.Num() == 0)
174   Записывает в CurrentCombinedProgress.BackgroundDownloadProgressPercent значение 1.0f
175   Записывает в CurrentCombinedProgress.InstallOnlyProgressPercent значение 1.0f
176   Записывает в CurrentCombinedProgress.ProgressPercent значение 1.0f
177   Записывает в CurrentCombinedProgress.CombinedStatus значение ECombinedBundleStatus::Finished
181 Вызывает UpdateBundleCache()
```

<a id="sym-1442371"></a>

## FInstallBundleCombinedProgressTracker::UpdateBundleCache

Source/Runtime/InstallBundleManager/Private/BundlePrereqCombinedStatusHelper.cpp, строка 184 · function

```
void FInstallBundleCombinedProgressTracker::UpdateBundleCache()
```

AST · строки 184–206

```
187 Если (nullptr == InstallBundleManager)
189   Записывает в InstallBundleManager значение IInstallBundleManager::GetPlatformInstallBundleManager()
192 Объявляет — TSharedPtr<IInstallBundleManager> PinnedBundleManger = InstallBundleManager.Pin();
193 Если (ensureAlwaysMsgf((nullptr != PinnedBundleManger), TEXT("Invalid InstallBundleManager during UpdateBundleCache! Needs to be valid during run!")))
195   Перебор — for (FName& BundleName : RequiredBundleNames)
197     Объявляет — TOptional<FInstallBundleProgress> BundleProgress = PinnedBundleManger->GetBundleProgress(BundleName);
200     Если (BundleProgress.IsSet())
202       Вызывает BundleStatusCache.Add(BundleName, BundleProgress.GetValue())
```

<a id="sym-1442372"></a>

## FInstallBundleCombinedProgressTracker::UpdateCombinedStatus

Source/Runtime/InstallBundleManager/Private/BundlePrereqCombinedStatusHelper.cpp, строка 208 · function

```
void FInstallBundleCombinedProgressTracker::UpdateCombinedStatus()
```

AST · строки 208–298

```
210 Если (RequiredBundleNames.Num() == 0)
211   Завершает вызов без значения
213 Вызывает UpdateCombinedProgress()
215 Объявляет — EInstallBundleStatus EarliestBundleState = EInstallBundleStatus::Count;
216 Объявляет — EInstallBundlePauseFlags CombinedPauseFlags = EInstallBundlePauseFlags::None;
217 Объявляет — bool bIsAnythingPaused = false;
218 Объявляет — bool bIsAnythingFinishing = false;
226 Если ((BundleStatusCache.Num() < RequiredBundleNames.Num()) && (BundleStatusCache.Num() > 0) && (CurrentCombinedProgress.ProgressPercent < 1.0f))
230   Записывает в EarliestBundleState значение EInstallBundleStatus::Updating
233 Объявляет — float EarliestFinishingPercent = 1.0f;
234 Перебор — for (const TPair<FName,FInstallBundleProgress>& BundlePair : BundleStatusCache)
236   Если (BundlePair.Value.Status < EarliestBundleState)
238     Записывает в EarliestBundleState значение BundlePair.Value.Status
241   Если (!bIsAnythingFinishing && BundlePair.Value.Status == EInstallBundleStatus::Finishing)
243     Записывает в EarliestFinishingPercent значение BundlePair.Value.Finishing_Percent
244     Записывает в bIsAnythingFinishing значение true
247   Записывает в bIsAnythingPaused значение bIsAnythingPaused || BundlePair.Value.PauseFlags != EInstallBundlePauseFlags::None
248   Обновляет CombinedPauseFlags операцией |= с BundlePair.Value.PauseFlags
253 Записывает в CurrentCombinedProgress.bIsPaused значение (bIsAnythingPaused && (EarliestBundleState < EInstallBundleStatus::Ready))
254 Если (CurrentCombinedProgress.bIsPaused)
256   Записывает в CurrentCombinedProgress.CombinedPauseFlags значение CombinedPauseFlags
258 Иначе
260   Записывает в CurrentCombinedProgress.CombinedPauseFlags значение EInstallBundlePauseFlags::None
265 Записывает в CurrentCombinedProgress.bDoesCurrentStateSupportPausing значение CurrentCombinedProgress.bBundleRequiresUpdate
267 Если ((EarliestBundleState == EInstallBundleStatus::Requested) || (EarliestBundleState == EInstallBundleStatus::Count))
269   Записывает в CurrentCombinedProgress.CombinedStatus значение ECombinedBundleStatus::Initializing
271 Иначе
271   Если (EarliestBundleState <= EInstallBundleStatus::Updating)
273     Записывает в CurrentCombinedProgress.CombinedStatus значение ECombinedBundleStatus::Updating
275   Иначе
275     Если (EarliestBundleState <= EInstallBundleStatus::Finishing)
279       Если (bIsAnythingFinishing)
281         Записывает в CurrentCombinedProgress.CombinedStatus значение ECombinedBundleStatus::Finishing
282         Записывает в CurrentCombinedProgress.ProgressPercent значение EarliestFinishingPercent
284       Иначе
286         Записывает в CurrentCombinedProgress.CombinedStatus значение ECombinedBundleStatus::Updating
289     Иначе
289       Если (EarliestBundleState == EInstallBundleStatus::Ready)
291         Записывает в CurrentCombinedProgress.CombinedStatus значение ECombinedBundleStatus::Finished
292         Записывает в CurrentCombinedProgress.bDoesCurrentStateSupportPausing значение false
294       Иначе
296         Записывает в CurrentCombinedProgress.CombinedStatus значение ECombinedBundleStatus::Unknown
```

<a id="sym-1442373"></a>

## FInstallBundleCombinedProgressTracker::UpdateCombinedProgress

Source/Runtime/InstallBundleManager/Private/BundlePrereqCombinedStatusHelper.cpp, строка 300 · function

```
void FInstallBundleCombinedProgressTracker::UpdateCombinedProgress()
```

AST · строки 300–334

```
302 Объявляет — float AllBundleProgressPercent = 0.f;
303 Объявляет — float AllBundleDownloadProgressPercent = 0.f;
304 Объявляет — float AllBundleInstallOnlyProgressPercent = 0.f;
305 Объявляет — int32 InstalledBundlesCount = 0;
306 Объявляет — int32 TotalBundlesCount = 0;
307 Вызывает CurrentCombinedProgress.Stats.Empty()
309 Вызывает ensureAlwaysMsgf((CachedBundleWeights.Num() >= BundleStatusCache.Num()), TEXT("Missing Cache Entries for BundleWeights!Any missing bundles will have 0 for their progress!"))
311 Перебор — for (const TPair<FName,FInstallBundleProgress>& BundleStatusPair : BundleStatusCache)
313   Объявляет — const float* FoundWeight = CachedBundleWeights.Find(BundleStatusPair.Key);
314   Если (ensureAlwaysMsgf((nullptr != FoundWeight), TEXT("Found missing entry for BundleWeight! Bundle %s does not have a weight entry!"), *(BundleStatusPair.Key.ToString())))
316     Обновляет AllBundleProgressPercent операцией += с ((*FoundWeight) * BundleStatusPair.Value.Install_Percent)
317     Обновляет AllBundleDownloadProgressPercent операцией += с ((*FoundWeight) * BundleStatusPair.Value.BackgroundDownload_Percent)
318     Обновляет AllBundleInstallOnlyProgressPercent операцией += с ((*FoundWeight) * BundleStatusPair.Value.InstallOnly_Percent)
319     Если (FMath::IsNearlyEqual(BundleStatusPair.Value.Install_Percent, 1.0f))
321       Операция — InstalledBundlesCount++
323     Операция — TotalBundlesCount++
325     Вызывает CurrentCombinedProgress.Stats.Append(BundleStatusPair.Value.Stats)
329 Записывает в CurrentCombinedProgress.ProgressPercent значение FMath::Clamp(AllBundleProgressPercent, 0.f, 1.0f)
330 Записывает в CurrentCombinedProgress.BackgroundDownloadProgressPercent значение FMath::Clamp(AllBundleDownloadProgressPercent, 0.f, 1.0f)
331 Записывает в CurrentCombinedProgress.InstallOnlyProgressPercent значение FMath::Clamp(AllBundleInstallOnlyProgressPercent, 0.f, 1.0f)
332 Записывает в CurrentCombinedProgress.InstalledBundlesCount значение InstalledBundlesCount
333 Записывает в CurrentCombinedProgress.TotalBundlesCount значение TotalBundlesCount
```

<a id="sym-1442374"></a>

## FInstallBundleCombinedProgressTracker::Tick

Source/Runtime/InstallBundleManager/Private/BundlePrereqCombinedStatusHelper.cpp, строка 336 · function

```
bool FInstallBundleCombinedProgressTracker::Tick(float dt)
```

AST · строки 336–349

```
338 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FBundlePrereqCombinedStatusHelper_Tick)
339 Вызывает UpdateBundleCache()
340 Вызывает UpdateCombinedStatus()
342 Если (OnTick)
344   Вызывает OnTick(CurrentCombinedProgress)
348 Возвращает true
```

<a id="sym-1442375"></a>

## FInstallBundleCombinedProgressTracker::GetCurrentCombinedProgress

Source/Runtime/InstallBundleManager/Private/BundlePrereqCombinedStatusHelper.cpp, строка 351 · function

```
const FInstallBundleCombinedProgressTracker::FCombinedProgress & FInstallBundleCombinedProgressTracker::GetCurrentCombinedProgress() const
```

Границы Ctags · строки 351–354

```
353 Возвращает CurrentCombinedProgress
```

<a id="sym-1442376"></a>

## FInstallBundleCombinedProgressTracker::OnBundleInstallComplete

Source/Runtime/InstallBundleManager/Private/BundlePrereqCombinedStatusHelper.cpp, строка 356 · function

```
void FInstallBundleCombinedProgressTracker::OnBundleInstallComplete(FInstallBundleRequestResultInfo CompletedBundleInfo)
```

AST · строки 356–378

```
358 Объявляет — const FName CompletedBundleName = CompletedBundleInfo.BundleName;
359 Объявляет — const bool bBundleCompletedSuccessfully = (CompletedBundleInfo.Result == EInstallBundleResult::OK);
360 Объявляет — const bool bWasRequiredBundle = RequiredBundleNames.Contains(CompletedBundleInfo.BundleName);
362 Если (bBundleCompletedSuccessfully && bWasRequiredBundle)
365   Объявляет — FInstallBundleProgress& BundleCacheInfo = BundleStatusCache.FindOrAdd(CompletedBundleName);
366   Записывает в BundleCacheInfo.Status значение EInstallBundleStatus::Ready
368   Объявляет — TSharedPtr<IInstallBundleManager> PinnedBundleManger = InstallBundleManager.Pin();
369   Если (ensureAlwaysMsgf((nullptr != PinnedBundleManger), TEXT("Invalid InstallBundleManager during OnBundleInstallComplete! Needs to be valid during run!")))
371     Объявляет — TOptional<FInstallBundleProgress> BundleProgress = PinnedBundleManger->GetBundleProgress(CompletedBundleName);
372     Если (ensureAlwaysMsgf(BundleProgress.IsSet(), TEXT("Expected to find BundleProgress for completed bundle, but did not. Leaving old progress values")))
374       Записывает в BundleCacheInfo значение BundleProgress.GetValue()
```

<a id="sym-1442377"></a>

## FInstallBundleCombinedProgressTracker::OnBundleInstallPauseChanged

Source/Runtime/InstallBundleManager/Private/BundlePrereqCombinedStatusHelper.cpp, строка 382 · function

```
void FInstallBundleCombinedProgressTracker::OnBundleInstallPauseChanged(FInstallBundlePauseInfo PauseInfo)
```

AST · строки 382–390

```
384 Объявляет — const bool bWasRequiredBundle = RequiredBundleNames.Contains(PauseInfo.BundleName);
385 Если (bWasRequiredBundle)
387   Объявляет — FInstallBundleProgress& BundleCacheInfo = BundleStatusCache.FindOrAdd(PauseInfo.BundleName);
388   Записывает в BundleCacheInfo.PauseFlags значение PauseInfo.PauseFlags
```

<a id="sym-1442378"></a>

## FInstallBundleCache::~FInstallBundleCache

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 9 · function

```
FInstallBundleCache::~FInstallBundleCache()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1442379"></a>

## FInstallBundleCache::Init

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 13 · function

```
void FInstallBundleCache::Init(FInstallBundleCacheInitInfo InitInfo)
```

AST · строки 13–17

```
15 Записывает в CacheName значение InitInfo.CacheName
16 Записывает в TotalSize значение InitInfo.Size
```

<a id="sym-1442380"></a>

## FInstallBundleCache::AddOrUpdateBundle

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 19 · function

```
void FInstallBundleCache::AddOrUpdateBundle(FInstallBundleSourceType Source,const FInstallBundleCacheBundleInfo & AddInfo)
```

AST · строки 19–33

```
21 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleCache_AddOrUpdateBundle)
23 Объявляет — FPerSourceBundleCacheInfo& Info = PerSourceCacheInfo.FindOrAdd(AddInfo.BundleName).FindOrAdd(Source);
24 Записывает в Info.FullInstallSize значение AddInfo.FullInstallSize
25 Записывает в Info.InstallOverheadSize значение AddInfo.InstallOverheadSize
26 Записывает в Info.CurrentInstallSize значение AddInfo.CurrentInstallSize
27 Записывает в Info.TimeStamp значение AddInfo.TimeStamp
28 Записывает в Info.AgeScalar значение FMath::Clamp(AddInfo.AgeScalar, 0.1, 1.0)
30 Вызывает UpdateCacheInfoFromSourceInfo(AddInfo.BundleName)
32 Вызывает CheckInvariants()
```

<a id="sym-1442381"></a>

## FInstallBundleCache::RemoveBundle

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 35 · function

```
void FInstallBundleCache::RemoveBundle(FInstallBundleSourceType Source,FName BundleName)
```

AST · строки 35–48

```
37 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleCache_RemoveBundle)
39 Объявляет — TMap<FInstallBundleSourceType, FPerSourceBundleCacheInfo>* SourcesMap = PerSourceCacheInfo.Find(BundleName);
40 Если (SourcesMap)
42   Вызывает SourcesMap->Remove(Source)
44   Вызывает UpdateCacheInfoFromSourceInfo(BundleName)
46   Вызывает CheckInvariants()
```

<a id="sym-1442382"></a>

## FInstallBundleCache::GetBundleInfo

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 50 · function

```
TOptional<FInstallBundleCacheBundleInfo> FInstallBundleCache::GetBundleInfo(FName BundleName) const
```

AST · строки 50–66

```
52 Объявляет — TOptional<FInstallBundleCacheBundleInfo> Ret;
54 Если (FBundleCacheInfo* Info = CacheInfo.Find(BundleName))
56   Объявляет — FInstallBundleCacheBundleInfo& OutInfo = Ret.Emplace();
57   Записывает в OutInfo.BundleName значение BundleName
58   Записывает в OutInfo.FullInstallSize значение Info->FullInstallSize
59   Записывает в OutInfo.InstallOverheadSize значение Info->InstallOverheadSize
60   Записывает в OutInfo.CurrentInstallSize значение Info->CurrentInstallSize
61   Записывает в OutInfo.TimeStamp значение Info->TimeStamp
62   Записывает в OutInfo.AgeScalar значение Info->AgeScalar
65 Возвращает Ret
```

<a id="sym-1442383"></a>

## FInstallBundleCache::GetBundleInfo

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 68 · function

```
TOptional<FInstallBundleCacheBundleInfo> FInstallBundleCache::GetBundleInfo(FInstallBundleSourceType Source,FName BundleName) const
```

AST · строки 68–89

```
70 Объявляет — TOptional<FInstallBundleCacheBundleInfo> Ret;
72 Объявляет — const TMap<FInstallBundleSourceType, FPerSourceBundleCacheInfo>* SourcesMap = PerSourceCacheInfo.Find(BundleName);
73 Если (SourcesMap)
75   Объявляет — const FPerSourceBundleCacheInfo* SourceInfo = SourcesMap->Find(Source);
76   Если (SourceInfo)
78     Объявляет — FInstallBundleCacheBundleInfo& OutInfo = Ret.Emplace();
79     Записывает в OutInfo.BundleName значение BundleName
80     Записывает в OutInfo.FullInstallSize значение SourceInfo->FullInstallSize
81     Записывает в OutInfo.InstallOverheadSize значение SourceInfo->InstallOverheadSize
82     Записывает в OutInfo.CurrentInstallSize значение SourceInfo->CurrentInstallSize
83     Записывает в OutInfo.TimeStamp значение SourceInfo->TimeStamp
84     Записывает в OutInfo.AgeScalar значение SourceInfo->AgeScalar
88 Возвращает Ret
```

<a id="sym-1442384"></a>

## FInstallBundleCache::GetSize

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 91 · function

```
uint64 FInstallBundleCache::GetSize() const
```

AST · строки 91–94

```
93 Возвращает TotalSize
```

<a id="sym-1442385"></a>

## FInstallBundleCache::GetUsedSize

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 96 · function

```
uint64 FInstallBundleCache::GetUsedSize() const
```

AST · строки 96–107

```
98 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleCache_GetUsedSize)
100 Объявляет — uint64 UsedSize = 0;
101 Перебор — for (const TPair<FName, FBundleCacheInfo>& Pair : CacheInfo)
103   Обновляет UsedSize операцией += с Pair.Value.GetSize()
106 Возвращает UsedSize
```

<a id="sym-1442386"></a>

## FInstallBundleCache::GetFreeSpaceInternal

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 109 · function

```
uint64 FInstallBundleCache::GetFreeSpaceInternal(uint64 UsedSize) const
```

AST · строки 109–115

```
111 Если (UsedSize > TotalSize)
112   Возвращает 0
114 Возвращает TotalSize - UsedSize
```

<a id="sym-1442387"></a>

## FInstallBundleCache::GetFreeSpace

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 117 · function

```
uint64 FInstallBundleCache::GetFreeSpace() const
```

AST · строки 117–123

```
119 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleCache_GetFreeSpace)
121 Объявляет — uint64 UsedSize = GetUsedSize();
122 Возвращает GetFreeSpaceInternal(UsedSize)
```

<a id="sym-1442388"></a>

## FInstallBundleCache::Reserve

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 125 · function

```
FInstallBundleCacheReserveResult FInstallBundleCache::Reserve(FName BundleName)
```

AST · строки 125–213

```
127 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleCache_Reserve)
129 Объявляет — FInstallBundleCacheReserveResult Result;
131 Объявляет — FBundleCacheInfo* BundleInfo = CacheInfo.Find(BundleName);
132 Если (BundleInfo == nullptr)
134   Записывает в Result.Result значение EInstallBundleCacheReserveResult::Success
135   Возвращает Result
138 Если (BundleInfo->State == ECacheState::PendingEvict)
140   Записывает в Result.Result значение EInstallBundleCacheReserveResult::Fail_PendingEvict
141   Возвращает Result
144 Если (BundleInfo->State == ECacheState::Reserved)
146   Записывает в Result.Result значение EInstallBundleCacheReserveResult::Success
147   Возвращает Result
150 Объявляет — const uint64 SizeNeeded = (BundleInfo->FullInstallSize <= BundleInfo->CurrentInstallSize) ? BundleInfo->InstallOverheadSize : BundleInfo->InstallOverheadSize + (BundleInfo->FullInstallSize - BundleInfo->CurrentInstallSize);
153 Объявляет — const uint64 UsedSize = GetUsedSize();
154 Если (TotalSize >= UsedSize + SizeNeeded)
156   Записывает в BundleInfo->State значение ECacheState::Reserved
157   Записывает в Result.Result значение EInstallBundleCacheReserveResult::Success
159   Возвращает Result
162 Записывает в Result.Result значение EInstallBundleCacheReserveResult::Fail_NeedsEvict
166 Вызывает CacheInfo.ValueSort(FCacheSortPredicate())
168 Объявляет — uint64 CanFreeSpace = 0;
169 Перебор — for (const TPair<FName, FBundleCacheInfo>& Pair : CacheInfo)
171   Если (Pair.Key == BundleName)
172     Переходит к следующей итерации — continue;
174   Если (Pair.Value.State == ECacheState::Reserved)
175     Переходит к следующей итерации — continue;
177   Объявляет — uint64 BundleSize = Pair.Value.GetSize();
178   Если (BundleSize > 0)
180     Вызывает check(UsedSize >= CanFreeSpace)
181     Если (TotalSize < UsedSize - CanFreeSpace + SizeNeeded)
183       Обновляет CanFreeSpace операцией += с BundleSize
184       Объявляет — TArray<FInstallBundleSourceType>& SourcesToEvictFrom = Result.BundlesToEvict.Add(Pair.Key);
185       Вызывает PerSourceCacheInfo.FindChecked(Pair.Key).GenerateKeyArray(SourcesToEvictFrom)
188   Иначе
188     Если (Pair.Value.State == ECacheState::PendingEvict)
193       Объявляет — TArray<FInstallBundleSourceType>& SourcesToEvictFrom = Result.BundlesToEvict.Add(Pair.Key);
194       Вызывает PerSourceCacheInfo.FindChecked(Pair.Key).GenerateKeyArray(SourcesToEvictFrom)
198 Вызывает check(UsedSize >= CanFreeSpace)
199 Если (TotalSize < UsedSize - CanFreeSpace + SizeNeeded)
201   Записывает в Result.Result значение EInstallBundleCacheReserveResult::Fail_CacheFull
203 Иначе
205   Вызывает check(Result.BundlesToEvict.Num() > 0)
208 Ветка препроцессора — #if INSTALLBUNDLE_CACHE_DUMP_INFO
209   Вызывает GetStats(EInstallBundleCacheDumpToLog::Default, true)
212 Возвращает Result
```

<a id="sym-1442389"></a>

## FInstallBundleCache::Flush

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 215 · function

```
FInstallBundleCacheFlushResult FInstallBundleCache::Flush(FInstallBundleSourceType * Source)
```

AST · строки 215–249

```
217 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleCache_Flush)
219 Объявляет — FInstallBundleCacheFlushResult Result;
221 Перебор — for (const TPair<FName, FBundleCacheInfo>& Pair : CacheInfo)
223   Если (Pair.Value.State == ECacheState::Reserved)
224     Переходит к следующей итерации — continue;
226   Если (Pair.Value.CurrentInstallSize == 0)
227     Переходит к следующей итерации — continue;
229   Если (Source)
231     Если (PerSourceCacheInfo.FindChecked(Pair.Key).Contains(*Source))
233       Объявляет — TArray<FInstallBundleSourceType>& SourcesToEvictFrom = Result.BundlesToEvict.Add(Pair.Key);
234       Вызывает SourcesToEvictFrom.Add(*Source)
237   Иначе
239     Объявляет — TArray<FInstallBundleSourceType>& SourcesToEvictFrom = Result.BundlesToEvict.Add(Pair.Key);
240     Вызывает PerSourceCacheInfo.FindChecked(Pair.Key).GenerateKeyArray(SourcesToEvictFrom)
244 Ветка препроцессора — #if INSTALLBUNDLE_CACHE_DUMP_INFO
245   Вызывает GetStats(EInstallBundleCacheDumpToLog::Default, true)
248 Возвращает Result
```

<a id="sym-1442390"></a>

## FInstallBundleCache::Contains

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 251 · function

```
bool FInstallBundleCache::Contains(FName BundleName) const
```

Возвращает результат CacheInfo.Contains с аргументами BundleName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает CacheInfo.Contains(BundleName)
```

<a id="sym-1442391"></a>

## FInstallBundleCache::Contains

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 256 · function

```
bool FInstallBundleCache::Contains(FInstallBundleSourceType Source,FName BundleName) const
```

AST · строки 256–265

```
258 Объявляет — const TMap<FInstallBundleSourceType, FPerSourceBundleCacheInfo>* SourcesMap = PerSourceCacheInfo.Find(BundleName);
259 Если (SourcesMap)
261   Возвращает SourcesMap->Contains(Source)
264 Возвращает false
```

<a id="sym-1442392"></a>

## FInstallBundleCache::IsReserved

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 267 · function

```
bool FInstallBundleCache::IsReserved(FName BundleName) const
```

AST · строки 267–276

```
269 Объявляет — const FBundleCacheInfo* BundleInfo = CacheInfo.Find(BundleName);
270 Если (BundleInfo)
272   Возвращает BundleInfo->State == ECacheState::Reserved
275 Возвращает false
```

<a id="sym-1442393"></a>

## FInstallBundleCache::Release

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 278 · function

```
bool FInstallBundleCache::Release(FName BundleName)
```

AST · строки 278–300

```
280 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleCache_Release)
282 Объявляет — FBundleCacheInfo* BundleInfo = CacheInfo.Find(BundleName);
283 Если (BundleInfo == nullptr)
285   Возвращает true
288 Если (BundleInfo->State == ECacheState::Released)
290   Возвращает true
293 Если (BundleInfo->State == ECacheState::Reserved)
295   Записывает в BundleInfo->State значение ECacheState::Released
296   Возвращает true
299 Возвращает false
```

<a id="sym-1442394"></a>

## FInstallBundleCache::SetPendingEvict

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 302 · function

```
bool FInstallBundleCache::SetPendingEvict(FName BundleName)
```

AST · строки 302–324

```
304 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleCache_SetPendingEvict)
306 Объявляет — FBundleCacheInfo* BundleInfo = CacheInfo.Find(BundleName);
307 Если (BundleInfo == nullptr)
309   Возвращает true
312 Если (BundleInfo->State == ECacheState::PendingEvict)
314   Возвращает true
317 Если (BundleInfo->State == ECacheState::Released)
319   Записывает в BundleInfo->State значение ECacheState::PendingEvict
320   Возвращает true
323 Возвращает false
```

<a id="sym-1442395"></a>

## FInstallBundleCache::ClearPendingEvict

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 326 · function

```
bool FInstallBundleCache::ClearPendingEvict(FName BundleName)
```

AST · строки 326–348

```
328 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleCache_ClearPendingEvict)
330 Объявляет — FBundleCacheInfo* BundleInfo = CacheInfo.Find(BundleName);
331 Если (BundleInfo == nullptr)
333   Возвращает true
336 Если (BundleInfo->State == ECacheState::Released)
338   Возвращает true
341 Если (BundleInfo->State == ECacheState::PendingEvict)
343   Записывает в BundleInfo->State значение ECacheState::Released
344   Возвращает true
347 Возвращает false
```

<a id="sym-1442396"></a>

## FInstallBundleCache::HintRequested

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 350 · function

```
void FInstallBundleCache::HintRequested(FName BundleName,bool bRequested)
```

AST · строки 350–367

```
352 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleCache_HintRequested)
354 Объявляет — FBundleCacheInfo* BundleInfo = CacheInfo.Find(BundleName);
355 Если (BundleInfo)
357   Если (bRequested)
359     Обновляет BundleInfo->HintReqeustedCount операцией += с 1
361   Иначе
363     Обновляет BundleInfo->HintReqeustedCount операцией -= с 1
364     Вызывает check(BundleInfo->HintReqeustedCount >= 0)
```

<a id="sym-1442397"></a>

## FInstallBundleCache::CheckInvariants

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 369 · function

```
void FInstallBundleCache::CheckInvariants() const
```

AST · строки 369–393

```
371 Ветка препроцессора — #if INSTALLBUNDLE_CACHE_CHECK_INVARIANTS
373   Вызывает check(PerSourceCacheInfo.Num() == CacheInfo.Num())
375   Перебор — for (const TPair<FName, FBundleCacheInfo>& CachePair : CacheInfo)
377     Объявляет — const TMap<FInstallBundleSourceType, FPerSourceBundleCacheInfo>* SourcesMap = PerSourceCacheInfo.Find(CachePair.Key);
378     Вызывает check(SourcesMap)
380     Объявляет — uint64 FullInstallSize = 0;
381     Объявляет — uint64 CurrentInstallSize = 0;
382     Перебор — for (const TPair<FInstallBundleSourceType, FPerSourceBundleCacheInfo>& Pair : *SourcesMap)
384       Обновляет FullInstallSize операцией += с Pair.Value.FullInstallSize
385       Обновляет CurrentInstallSize операцией += с Pair.Value.CurrentInstallSize
388     Вызывает check(CachePair.Value.FullInstallSize == FullInstallSize)
389     Вызывает check(CachePair.Value.CurrentInstallSize == CurrentInstallSize)
```

<a id="sym-1442398"></a>

## FInstallBundleCache::GetStats

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 395 · function

```
FInstallBundleCacheStats FInstallBundleCache::GetStats(EInstallBundleCacheStatsFlags Flags,bool bVerbose) const
```

AST с фрагментами · строки 395–554

```
397 Объявляет — FInstallBundleCacheStats Stats;
398 Записывает в Stats.CacheName значение CacheName
399 Записывает в Stats.MaxSize значение TotalSize
401 Объявляет — const bool bDumpToLog = EnumHasAnyFlags(Flags, EInstallBundleCacheStatsFlags::DumpToLog);
402 Объявляет — const bool bDumpToResults = EnumHasAnyFlags(Flags, EInstallBundleCacheStatsFlags::DumpToResults);
404 Если (bDumpToLog)
406   Вызывает UE_LOGF(LogInstallBundleManager, Display, "")
407   Вызывает UE_LOGF(LogInstallBundleManager, Display, "* Install Bundle Cache Stats %ls", *CacheName.ToString())
410   Вызывает CacheInfo.ValueSort(FCacheSortPredicate())
413 Объявляет — auto AddStats = [&Stats, bDumpToResults](FName BundleName, const FBundleCacheInfo& Info) { Stats.UsedSize += Info.GetSize(); if (Info.State == ECacheState::Reserved) { Stats.ReservedSize += Info.CurrentInstallSize; } if (bDumpToResults) { Stats.BundleStats.Emplace(FInstallBundleCacheBundleStats { .BundleName = BundleName, .FullInstallSize = Info.FullInstallSize, .InstallOverheadSize = Info.InstallOverheadSize, .CurrentInstallSize = Info.CurrentInstallSize, .TimeStamp = Info.TimeStamp, .AgeScalar = Info.AgeScalar, .bReserved = Info.State == ECacheState::Reserved, }); } };
439 Операция — #define INSTALLBUNDLECACHE_DEFAULT_LOG(Verbosity) \ if (Info.CurrentInstallSize > 0 || Info.State != ECacheState::Released) \ { \ UE_LOGF(LogInstallBundleManager, Verbosity, "* \tbundle %ls", *BundleName.ToString()) \ UE_LOG(LogInstallBundleManager, Verbosity, TEXT("* \t\tfull size: %" UINT64_FMT), Info.FullInstallSize) \ UE_LOG(LogInstallBundleManager, Verbosity, TEXT("* \t\toverhead size: %" UINT64_FMT), Info.InstallOverheadSize) \ UE_LOG(LogInstallBundleManager, Verbosity, TEXT("* \t\tcurrent size: %" UINT64_FMT), Info.CurrentInstallSize) \ UE_LOGF(LogInstallBundleManager, Verbosity, "* \t\treserved: %ls", (Info.State == ECacheState::Reserved) ? TEXT("true") : TEXT("false")) \ UE_LOGF(LogInstallBundleManager, Verbosity, "* \t\ttimestamp: %ls", *Info.TimeStamp.ToString()) \ UE_LOGF(LogInstallBundleManager, Verbosity, "* \t\tage scale: %f", Info.AgeScalar) \ }
451 Операция — #define INSTALLBUNDLECACHE_CSV_HEADER_LOG(Verbosity) \ UE_LOGF(LogInstallBundleManager, Verbosity, "* \tbundle, full size, overhead size, current size, diff, reserved, timestamp, age scale")
454 Операция — #define INSTALLBUNDLECACHE_CSV_LOG(Verbosity) \ if (Info.CurrentInstallSize > 0 || Info.State != ECacheState::Released) \ { \ const TCHAR* Diff = TEXT("="); \ if (Info.FullInstallSize > Info.CurrentInstallSize) Diff = TEXT(">"); \ else if(Info.FullInstallSize < Info.CurrentInstallSize) Diff = TEXT("<"); \ UE_LOG(LogInstallBundleManager, Verbosity, TEXT("* \t%s, %" UINT64_FMT ", %" UINT64_FMT ", %" UINT64_FMT ", %s, %s, %s, %f"), *BundleName.ToString(), Info.FullInstallSize, Info.InstallOverheadSize, Info.CurrentInstallSize, Diff, (Info.State == ECacheState::Reserved) ? TEXT("true") : TEXT("false"), *Info.TimeStamp.ToString(), Info.AgeScalar) \ }
463 Объявляет — auto DumpToLog_Default = [](FName BundleName, const FBundleCacheInfo& Info) { INSTALLBUNDLECACHE_DEFAULT_LOG(Verbose); };
468 Объявляет — auto DumpToLog_DefaultVerbose = [](FName BundleName, const FBundleCacheInfo& Info) { INSTALLBUNDLECACHE_DEFAULT_LOG(Display); };
473 Объявляет — auto DumpToLog_CSV = [](FName BundleName, const FBundleCacheInfo& Info) { INSTALLBUNDLECACHE_CSV_LOG(Verbose); };
478 Объявляет — auto DumpToLog_CSVVerbose = [](FName BundleName, const FBundleCacheInfo& Info) { INSTALLBUNDLECACHE_CSV_LOG(Display); };
483 Если (!bDumpToLog)
485   Перебор — for (const TPair<FName, FBundleCacheInfo>& CachePair : CacheInfo)
487     Объявляет — const FBundleCacheInfo& Info = CachePair.Value;
488     Вызывает AddStats(CachePair.Key, Info)
491 Иначе
491   Если (EnumHasAnyFlags(Flags, EInstallBundleCacheStatsFlags::CSVFormat))
493     Если (bVerbose)
495       Вызывает INSTALLBUNDLECACHE_CSV_HEADER_LOG(Display)
497       Перебор — for (const TPair<FName, FBundleCacheInfo>& CachePair : CacheInfo)
499         Объявляет — const FBundleCacheInfo& Info = CachePair.Value;
500         Вызывает AddStats(CachePair.Key, Info)
501         Вызывает DumpToLog_CSVVerbose(CachePair.Key, Info)
504     Иначе
506       Вызывает INSTALLBUNDLECACHE_CSV_HEADER_LOG(Verbose)
508       Перебор — for (const TPair<FName, FBundleCacheInfo>& CachePair : CacheInfo)
510         Объявляет — const FBundleCacheInfo& Info = CachePair.Value;
511         Вызывает AddStats(CachePair.Key, Info)
512         Вызывает DumpToLog_CSV(CachePair.Key, Info)
516   Иначе
518     Если (bVerbose)
520       Перебор — for (const TPair<FName, FBundleCacheInfo>& CachePair : CacheInfo)
522         Объявляет — const FBundleCacheInfo& Info = CachePair.Value;
523         Вызывает AddStats(CachePair.Key, Info)
524         Вызывает DumpToLog_DefaultVerbose(CachePair.Key, Info)
527     Иначе
529       Перебор — for (const TPair<FName, FBundleCacheInfo>& CachePair : CacheInfo)
531         Объявляет — const FBundleCacheInfo& Info = CachePair.Value;
532         Вызывает AddStats(CachePair.Key, Info)
533         Вызывает DumpToLog_Default(CachePair.Key, Info)
538 Операция — #undef INSTALLBUNDLECACHE_CSV_LOG
539 Операция — #undef INSTALLBUNDLECACHE_CSV_HEADER_LOG
540 Операция — #undef INSTALLBUNDLECACHE_DEFAULT_LOG
542 Записывает в Stats.FreeSize значение GetFreeSpaceInternal(Stats.UsedSize)
544 Если (bDumpToLog)
546   Вызывает UE_LOG(LogInstallBundleManager, Display, TEXT("* \tsize: %" UINT64_FMT), Stats.MaxSize)
547   Вызывает UE_LOG(LogInstallBundleManager, Display, TEXT("* \tused: %" UINT64_FMT), Stats.UsedSize)
548   Вызывает UE_LOG(LogInstallBundleManager, Display, TEXT("* \treserved: %" UINT64_FMT), Stats.ReservedSize)
549   Вызывает UE_LOG(LogInstallBundleManager, Display, TEXT("* \tfree: %" UINT64_FMT), Stats.FreeSize)
550   Вызывает UE_LOGF(LogInstallBundleManager, Display, "")
553 Возвращает Stats
```

<a id="sym-1442399"></a>

## FInstallBundleCache::GetStats::__anonbf9922930102

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 414 · function

```
FInstallBundleCache::GetStats::__anonbf9922930102(FName BundleName, const FBundleCacheInfo& Info)
```

Лямбда AST · строки 414–435

```
413 Захват лямбды — [&Stats, bDumpToResults]
415 Обновляет Stats.UsedSize операцией += с Info.GetSize()
417 Если (Info.State == ECacheState::Reserved)
419   Обновляет Stats.ReservedSize операцией += с Info.CurrentInstallSize
422 Если (bDumpToResults)
424   Вызывает Stats.BundleStats.Emplace(FInstallBundleCacheBundleStats { .BundleName = BundleName, .FullInstallSize = Info.FullInstallSize, .InstallOverheadSize = Info.InstallOverheadSize, .CurrentInstallSize = Info.CurrentInstallSize, .TimeStamp = Info.TimeStamp, .AgeScalar = Info.AgeScalar, .bReserved = Info.State == ECacheState::Reserved, })
```

<a id="sym-1442400"></a>

## FInstallBundleCache::GetStats::__anonbf9922930202

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 464 · function

```
FInstallBundleCache::GetStats::__anonbf9922930202(FName BundleName, const FBundleCacheInfo& Info)
```

Лямбда AST · строки 464–466

```
463 Захват лямбды — []
465 Вызывает INSTALLBUNDLECACHE_DEFAULT_LOG(Verbose)
```

<a id="sym-1442401"></a>

## FInstallBundleCache::GetStats::__anonbf9922930302

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 469 · function

```
FInstallBundleCache::GetStats::__anonbf9922930302(FName BundleName, const FBundleCacheInfo& Info)
```

Лямбда AST · строки 469–471

```
468 Захват лямбды — []
470 Вызывает INSTALLBUNDLECACHE_DEFAULT_LOG(Display)
```

<a id="sym-1442402"></a>

## FInstallBundleCache::GetStats::__anonbf9922930402

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 474 · function

```
FInstallBundleCache::GetStats::__anonbf9922930402(FName BundleName, const FBundleCacheInfo& Info)
```

Лямбда AST · строки 474–476

```
473 Захват лямбды — []
475 Вызывает INSTALLBUNDLECACHE_CSV_LOG(Verbose)
```

<a id="sym-1442403"></a>

## FInstallBundleCache::GetStats::__anonbf9922930502

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 479 · function

```
FInstallBundleCache::GetStats::__anonbf9922930502(FName BundleName, const FBundleCacheInfo& Info)
```

Лямбда AST · строки 479–481

```
478 Захват лямбды — []
480 Вызывает INSTALLBUNDLECACHE_CSV_LOG(Display)
```

<a id="sym-1442404"></a>

## FInstallBundleCache::UpdateCacheInfoFromSourceInfo

Source/Runtime/InstallBundleManager/Private/InstallBundleCache.cpp, строка 556 · function

```
void FInstallBundleCache::UpdateCacheInfoFromSourceInfo(FName BundleName)
```

AST · строки 556–607

```
558 Вызывает CSV_SCOPED_TIMING_STAT(InstallBundleManager, FInstallBundleCache_UpdateCacheInfoFromSourceInfo)
560 Объявляет — TMap<FInstallBundleSourceType, FPerSourceBundleCacheInfo>* SourcesMap = PerSourceCacheInfo.Find(BundleName);
561 Если (SourcesMap == nullptr)
563   Вызывает CacheInfo.Remove(BundleName)
564   Завершает вызов без значения
567 Если (SourcesMap->Num() == 0)
569   Вызывает PerSourceCacheInfo.Remove(BundleName)
570   Вызывает CacheInfo.Remove(BundleName)
571   Завершает вызов без значения
574 Объявляет — FDateTime TimeStamp = FDateTime::MinValue();
575 Объявляет — double AgeScalar = 1.0;
576 Объявляет — uint64 FullInstallSize = 0;
577 Объявляет — uint64 InstallOverheadSize = 0;
578 Объявляет — uint64 CurrentInstallSize = 0;
579 Перебор — for (const TPair<FInstallBundleSourceType, FPerSourceBundleCacheInfo>& Pair : *SourcesMap)
581   Обновляет FullInstallSize операцией += с Pair.Value.FullInstallSize
582   Обновляет InstallOverheadSize операцией += с Pair.Value.InstallOverheadSize
583   Обновляет CurrentInstallSize операцией += с Pair.Value.CurrentInstallSize
585   Если (Pair.Value.CurrentInstallSize > 0)
587     Если (Pair.Value.TimeStamp > TimeStamp)
589       Записывает в TimeStamp значение Pair.Value.TimeStamp
592     Если (Pair.Value.AgeScalar < AgeScalar)
594       Записывает в AgeScalar значение Pair.Value.AgeScalar
599 Объявляет — FBundleCacheInfo& BundleCacheInfo = CacheInfo.FindOrAdd(BundleName);
600 Вызывает checkf(BundleCacheInfo.FullInstallSize == FullInstallSize || BundleCacheInfo.State != ECacheState::Reserved, TEXT("Bundle %s: FullInstallSize should not be updated while a bundle is Reserved!"), *BundleName.ToString())
602 Записывает в BundleCacheInfo.FullInstallSize значение FullInstallSize
603 Записывает в BundleCacheInfo.InstallOverheadSize значение InstallOverheadSize
604 Записывает в BundleCacheInfo.CurrentInstallSize значение CurrentInstallSize
605 Записывает в BundleCacheInfo.TimeStamp значение TimeStamp
606 Записывает в BundleCacheInfo.AgeScalar значение AgeScalar
```

<a id="sym-1442405"></a>

## IInstallBundleManager::GetPlatformInstallBundleManager

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerInterface.cpp, строка 23 · function

```
TSharedPtr<IInstallBundleManager> IInstallBundleManager::GetPlatformInstallBundleManager()
```

AST · строки 23–56

```
25 Объявляет — static IInstallBundleManagerModule* Module = nullptr;
26 Объявляет — static bool bCheckedIni = false;
28 Если (Module)
30   Возвращает Module->GetInstallBundleManager()
33 Если (!bCheckedIni && !GEngineIni.IsEmpty())
35   Объявляет — FString ModuleName;
36   Ветка препроцессора — #if WITH_EDITOR
37     Вызывает GConfig->GetString(TEXT("InstallBundleManager"), TEXT("EditorModuleName"), ModuleName, GEngineIni)
38     Ветка препроцессора — #else
39       Вызывает GConfig->GetString(TEXT("InstallBundleManager"), TEXT("ModuleName"), ModuleName, GEngineIni)
42   Если (FModuleManager::Get().ModuleExists(*ModuleName))
44     Записывает в Module значение FModuleManager::LoadModulePtr<IInstallBundleManagerModule>(*ModuleName)
47   Записывает в bCheckedIni значение true
50 Если (Module)
52   Возвращает Module->GetInstallBundleManager()
55 Возвращает {}
```

<a id="sym-1442406"></a>

## IInstallBundleManager::SetContext

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerInterface.cpp, строка 58 · function

```
void IInstallBundleManager::SetContext(FName ContextName)
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-1442407"></a>

## IInstallBundleManager::CopyReportTo

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerInterface.cpp, строка 62 · function

```
bool IInstallBundleManager::CopyReportTo(FInstallManagerBundleReport & Report)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–65

```
64 Возвращает false
```

<a id="sym-1442408"></a>

## IInstallBundleManager::GetBundleSource

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerInterface.cpp, строка 67 · function

```
const TSharedPtr<IInstallBundleSource> IInstallBundleManager::GetBundleSource(FInstallBundleSourceType SourceType) const
```

AST · строки 67–70

```
69 Возвращает {}
```

<a id="sym-1442409"></a>

## IInstallBundleManager::RequestUpdateContent

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerInterface.cpp, строка 72 · function

```
TValueOrError<FInstallBundleRequestInfo,EInstallBundleResult> IInstallBundleManager::RequestUpdateContent(FName BundleName,EInstallBundleRequestFlags Flags,ELogVerbosity::Type LogVerbosityOverride,InstallBundleUtil::FContentRequestSharedContextPtr RequestSharedContext)
```

AST · строки 72–75

```
74 Возвращает RequestUpdateContent(MakeArrayView(&BundleName, 1), Flags, LogVerbosityOverride, RequestSharedContext)
```

<a id="sym-1442410"></a>

## IInstallBundleManager::GetContentState

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerInterface.cpp, строка 77 · function

```
FDelegateHandle IInstallBundleManager::GetContentState(FName BundleName,EInstallBundleGetContentStateFlags Flags,bool bAddDependencies,FInstallBundleGetContentStateDelegate Callback,FName RequestTag)
```

AST · строки 77–80

```
79 Возвращает GetContentState(MakeArrayView(&BundleName, 1), Flags, bAddDependencies, MoveTemp(Callback), RequestTag)
```

<a id="sym-1442411"></a>

## IInstallBundleManager::GetInstallState

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerInterface.cpp, строка 82 · function

```
FDelegateHandle IInstallBundleManager::GetInstallState(FName BundleName,bool bAddDependencies,FInstallBundleGetInstallStateDelegate Callback,FName RequestTag)
```

AST · строки 82–85

```
84 Возвращает GetInstallState(MakeArrayView(&BundleName, 1), bAddDependencies, MoveTemp(Callback), RequestTag)
```

<a id="sym-1442412"></a>

## IInstallBundleManager::GetInstallStateSynchronous

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerInterface.cpp, строка 87 · function

```
TValueOrError<FInstallBundleCombinedInstallState,EInstallBundleResult> IInstallBundleManager::GetInstallStateSynchronous(FName BundleName,bool bAddDependencies) const
```

AST · строки 87–90

```
89 Возвращает GetInstallStateSynchronous(MakeArrayView(&BundleName, 1), bAddDependencies)
```

<a id="sym-1442413"></a>

## IInstallBundleManager::RequestReleaseContent

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerInterface.cpp, строка 92 · function

```
TValueOrError<FInstallBundleReleaseRequestInfo,EInstallBundleResult> IInstallBundleManager::RequestReleaseContent(FName ReleaseName,EInstallBundleReleaseRequestFlags Flags,TArrayView<const FName> KeepNames,ELogVerbosity::Type LogVerbosityOverride)
```

AST · строки 92–95

```
94 Возвращает RequestReleaseContent(MakeArrayView(&ReleaseName, 1), Flags, KeepNames, LogVerbosityOverride)
```

<a id="sym-1442414"></a>

## IInstallBundleManager::GetCacheStats

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerInterface.cpp, строка 98 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<FInstallBundleCacheStats> IInstallBundleManager::GetCacheStats(EInstallBundleCacheDumpToLog DumpToLog,ELogVerbosity::Type LogVerbosityOverride)
```

AST · строки 98–111

```
100 Объявляет — EInstallBundleCacheStatsFlags Flags = EInstallBundleCacheStatsFlags::None;
101 Выбор ветви — switch (DumpToLog)
103   Ветка EInstallBundleCacheDumpToLog::CSV
104     Обновляет Flags операцией |= с EInstallBundleCacheStatsFlags::CSVFormat
106   Ветка EInstallBundleCacheDumpToLog::Default
107     Обновляет Flags операцией |= с EInstallBundleCacheStatsFlags::DumpToLog
110 Возвращает GetCacheStats(Flags, LogVerbosityOverride)
```

<a id="sym-1442415"></a>

## IInstallBundleManager::GetCacheStats

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerInterface.cpp, строка 113 · function

```
TOptional<FInstallBundleCacheStats> IInstallBundleManager::GetCacheStats(FInstallBundleSourceOrCache SourceOrCache,EInstallBundleCacheDumpToLog DumpToLog,ELogVerbosity::Type LogVerbosityOverride)
```

AST · строки 113–126

```
115 Объявляет — EInstallBundleCacheStatsFlags Flags = EInstallBundleCacheStatsFlags::None;
116 Выбор ветви — switch (DumpToLog)
118   Ветка EInstallBundleCacheDumpToLog::CSV
119     Обновляет Flags операцией |= с EInstallBundleCacheStatsFlags::CSVFormat
121   Ветка EInstallBundleCacheDumpToLog::Default
122     Обновляет Flags операцией |= с EInstallBundleCacheStatsFlags::DumpToLog
125 Возвращает GetCacheStats(SourceOrCache, Flags, LogVerbosityOverride)
```

<a id="sym-1442416"></a>

## IInstallBundleManager::FlushCache

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerInterface.cpp, строка 129 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS EInstallBundleResult IInstallBundleManager::FlushCache(FInstallBundleManagerFlushCacheCompleteDelegate Callback,ELogVerbosity::Type LogVerbosityOverride)
```

AST · строки 129–132

```
131 Возвращает FlushCache({}, MoveTemp(Callback), LogVerbosityOverride)
```

<a id="sym-1442417"></a>

## IInstallBundleManager::RequestRemoveContentOnNextInit

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerInterface.cpp, строка 134 · function

```
void IInstallBundleManager::RequestRemoveContentOnNextInit(FName RemoveName,TArrayView<const FName> KeepNames)
```

AST · строки 134–137

```
136 Вызывает RequestRemoveContentOnNextInit(MakeArrayView(&RemoveName, 1), KeepNames)
```

<a id="sym-1442418"></a>

## IInstallBundleManager::CancelRequestRemoveContentOnNextInit

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerInterface.cpp, строка 139 · function

```
void IInstallBundleManager::CancelRequestRemoveContentOnNextInit(FName BundleName)
```

AST · строки 139–142

```
141 Вызывает CancelRequestRemoveContentOnNextInit(MakeArrayView(&BundleName, 1))
```

<a id="sym-1442419"></a>

## IInstallBundleManager::CancelUpdateContent

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerInterface.cpp, строка 144 · function

```
void IInstallBundleManager::CancelUpdateContent(FName BundleName)
```

AST · строки 144–147

```
146 Вызывает CancelUpdateContent(MakeArrayView(&BundleName, 1))
```

<a id="sym-1442420"></a>

## IInstallBundleManager::PauseUpdateContent

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerInterface.cpp, строка 149 · function

```
void IInstallBundleManager::PauseUpdateContent(FName BundleName)
```

AST · строки 149–152

```
151 Вызывает PauseUpdateContent(MakeArrayView(&BundleName, 1))
```

<a id="sym-1442421"></a>

## IInstallBundleManager::ResumeUpdateContent

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerInterface.cpp, строка 154 · function

```
void IInstallBundleManager::ResumeUpdateContent(FName BundleName)
```

AST · строки 154–157

```
156 Вызывает ResumeUpdateContent(MakeArrayView(&BundleName, 1))
```

<a id="sym-1442422"></a>

## IInstallBundleManager::UpdateContentRequestFlags

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerInterface.cpp, строка 159 · function

```
void IInstallBundleManager::UpdateContentRequestFlags(FName BundleName,EInstallBundleRequestFlags AddFlags,EInstallBundleRequestFlags RemoveFlags)
```

AST · строки 159–162

```
161 Вызывает UpdateContentRequestFlags(MakeArrayView(&BundleName, 1), AddFlags, RemoveFlags)
```

<a id="sym-1442423"></a>

## IInstallBundleManager::StartPatchCheck

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerInterface.cpp, строка 164 · function

```
void IInstallBundleManager::StartPatchCheck()
```

Передаёт управление PatchCheckCompleteDelegate.Broadcast с аргументами EInstallBundleManagerPatchCheckResult::NoPatchRequired. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает PatchCheckCompleteDelegate.Broadcast(EInstallBundleManagerPatchCheckResult::NoPatchRequired)
```

<a id="sym-1442424"></a>

## IMPLEMENT_MODULE

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FInstallBundleManagerModule,InstallBundleManager)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1442425"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogInstallBundleManager)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1442426"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerPrivate.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogInstallBundleManager,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1442427"></a>

## FInstallBundleReport::TotalDownloadSize

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 9 · function

```
uint64 FInstallBundleReport::TotalDownloadSize() const
```

AST · строки 9–33

```
11 Если (!State.IsSet())
13   Возвращает 0
15 Если (const FStateUpdatable* StateUpdatable = State->TryGet<FStateUpdatable>())
17   Возвращает StateUpdatable->DownloadSize
19 Если (const FStateUpdating* StateUpdating = State->TryGet<FStateUpdating>())
21   Возвращает StateUpdating->DownloadSize
23 Если (const FStateInstalling* StateInstalling = State->TryGet<FStateInstalling>())
25   Возвращает StateInstalling->DownloadedSize
27 Если (const FStateUpdated* StateUpdated = State->TryGet<FStateUpdated>())
29   Возвращает StateUpdated->DownloadedSize
31 Вызывает checkf(false, TEXT("Unsupported state type in TotalDownloadSize()"))
32 Возвращает 0
```

<a id="sym-1442428"></a>

## FInstallBundleReport::DownloadedBytes

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 35 · function

```
uint64 FInstallBundleReport::DownloadedBytes() const
```

AST · строки 35–55

```
37 Если (!State.IsSet() || State->IsType<FStateUpdatable>())
39   Возвращает 0
41 Если (const FStateUpdating* StateUpdating = State->TryGet<FStateUpdating>())
43   Возвращает static_cast<uint64>(FMath::RoundToInt64(StateUpdating->DownloadProgress * StateUpdating->DownloadSize))
45 Если (const FStateInstalling* StateInstalling = State->TryGet<FStateInstalling>())
47   Возвращает StateInstalling->DownloadedSize
49 Если (const FStateUpdated* StateUpdated = State->TryGet<FStateUpdated>())
51   Возвращает StateUpdated->DownloadedSize
53 Вызывает checkf(false, TEXT("Unsupported state type in DownloadedBytes()"))
54 Возвращает 0
```

<a id="sym-1442429"></a>

## FInstallBundleReport::InstallationProgress

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 57 · function

```
float FInstallBundleReport::InstallationProgress() const
```

AST · строки 57–74

```
59 Если (!State.IsSet() || State->IsType<FStateUpdatable>() || State->IsType<FStateUpdating>())
61   Возвращает 0.f
63 Если (const FStateInstalling* StateInstalling = State->TryGet<FStateInstalling>())
65   Вызывает check(StateInstalling->InstallProgress >= 0 && StateInstalling->InstallProgress <= 1.f)
66   Возвращает StateInstalling->InstallProgress
68 Если (State->IsType<FStateUpdated>())
70   Возвращает 1.f
72 Вызывает checkf(false, TEXT("Unsupported state type in DownloadedBytes()"))
73 Возвращает 0
```

<a id="sym-1442430"></a>

## FInstallBundleReport::AddDiscrepancy

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 76 · function

```
void FInstallBundleReport::AddDiscrepancy(uint64 Bytes)
```

AST · строки 76–104

```
78 Если (!Bytes || !State.IsSet())
80   Завершает вызов без значения
82 Если (FStateUpdatable* StateUpdatable = State->TryGet<FStateUpdatable>())
84   Обновляет StateUpdatable->DownloadSize операцией += с Bytes
86 Иначе
86   Если (FStateUpdating* StateUpdating = State->TryGet<FStateUpdating>())
88     Объявляет — const uint64 DownloadedBytes = StateUpdating->DownloadProgress * StateUpdating->DownloadSize + Bytes;
89     Обновляет StateUpdating->DownloadSize операцией += с Bytes
90     Записывает в StateUpdating->DownloadProgress значение DownloadedBytes / float(StateUpdating->DownloadSize)
92   Иначе
92     Если (FStateInstalling* StateInstalling = State->TryGet<FStateInstalling>())
94       Обновляет StateInstalling->DownloadedSize операцией += с Bytes
96     Иначе
96       Если (FStateUpdated* StateInstalled = State->TryGet<FStateUpdated>())
98         Обновляет StateInstalled->DownloadedSize операцией += с Bytes
100       Иначе
102         Вызывает checkf(false, TEXT("Unsupported state type in DownloadedBytes()"))
```

<a id="sym-1442431"></a>

## FInstallBundleSourceReport::TryFindBundleReport

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 106 · function

```
FInstallBundleReport * FInstallBundleSourceReport::TryFindBundleReport(FName BundleName)
```

AST · строки 106–111

```
108 Возвращает Algo::FindByPredicate(Bundles, [&](const FInstallBundleReport& BundleReport) { return BundleReport.BundleName == BundleName; })
```

<a id="sym-1442432"></a>

## FInstallBundleSourceReport::TryFindBundleReport::__anonab92e6140102

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 108 · function

```
FInstallBundleSourceReport::TryFindBundleReport::__anonab92e6140102(const FInstallBundleReport& BundleReport)
```

Лямбда AST · строки 108–110

```
108 Захват лямбды — [&]
109 Возвращает BundleReport.BundleName == BundleName
```

<a id="sym-1442433"></a>

## FInstallBundleSourceReport::FindOrAddBundleReport

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 113 · function

```
FInstallBundleReport & FInstallBundleSourceReport::FindOrAddBundleReport(FName BundleName)
```

Границы Ctags · строки 113–123

```
115 Если (FInstallBundleReport* BundleReport = TryFindBundleReport(BundleName))
117   Возвращает *BundleReport
120 Объявляет — FInstallBundleReport& NewReport = Bundles.Emplace_GetRef();
121 Записывает в NewReport.BundleName значение BundleName
122 Возвращает *TryFindBundleReport(BundleName)
```

<a id="sym-1442434"></a>

## FInstallBundleSourceReport::TotalDownloadSize

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 125 · function

```
uint64 FInstallBundleSourceReport::TotalDownloadSize() const
```

AST · строки 125–133

```
127 Объявляет — uint64 Total = 0;
128 Перебор — for (const FInstallBundleReport& BundleReport : Bundles)
130   Обновляет Total операцией += с BundleReport.TotalDownloadSize()
132 Возвращает Total
```

<a id="sym-1442435"></a>

## FInstallBundleSourceReport::DownloadedBytes

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 135 · function

```
uint64 FInstallBundleSourceReport::DownloadedBytes() const
```

AST · строки 135–143

```
137 Объявляет — uint64 Total = 0;
138 Перебор — for (const FInstallBundleReport& BundleReport : Bundles)
140   Обновляет Total операцией += с BundleReport.DownloadedBytes()
142 Возвращает Total
```

<a id="sym-1442436"></a>

## FInstallBundleSourceReport::TotalBundleCount

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 145 · function

```
int FInstallBundleSourceReport::TotalBundleCount() const
```

Возвращает результат Bundles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает Bundles.Num()
```

<a id="sym-1442437"></a>

## FInstallBundleSourceReport::UpdatedBundleCount

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 150 · function

```
int FInstallBundleSourceReport::UpdatedBundleCount() const
```

AST · строки 150–161

```
152 Объявляет — int Num = 0;
153 Перебор — for (const FInstallBundleReport& BundleReport : Bundles)
155   Если (BundleReport.IsUpdated())
157     Операция — ++Num
160 Возвращает Num
```

<a id="sym-1442438"></a>

## FInstallManagerBundleReport::TryFindBundleSourceReport

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 163 · function

```
FInstallBundleSourceReport * FInstallManagerBundleReport::TryFindBundleSourceReport(const FInstallBundleSourceType & Type)
```

AST · строки 163–168

```
165 Возвращает Algo::FindByPredicate(SourceReports, [SourceType = FName(Type.GetNameStr())](const FInstallBundleSourceReport& BundleSourceReport) { return BundleSourceReport.SourceType == SourceType; })
```

<a id="sym-1442439"></a>

## FInstallManagerBundleReport::TryFindBundleSourceReport::__anonab92e6140202

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 165 · function

```
FInstallManagerBundleReport::TryFindBundleSourceReport::__anonab92e6140202(const FInstallBundleSourceReport& BundleSourceReport)
```

Лямбда AST · строки 165–167

```
165 Захват лямбды — [SourceType = FName(Type.GetNameStr())]
166 Возвращает BundleSourceReport.SourceType == SourceType
```

<a id="sym-1442440"></a>

## FInstallManagerBundleReport::FindOrAddBundleSourceReport

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 170 · function

```
FInstallBundleSourceReport & FInstallManagerBundleReport::FindOrAddBundleSourceReport(const FInstallBundleSourceType & Type)
```

Границы Ctags · строки 170–180

```
172 Если (FInstallBundleSourceReport* BundleSourceReport = TryFindBundleSourceReport(Type))
174   Возвращает *BundleSourceReport
177 Объявляет — FInstallBundleSourceReport& NewReport = SourceReports.Emplace_GetRef();
178 Записывает в NewReport.SourceType значение FName(Type.GetNameStr())
179 Возвращает *TryFindBundleSourceReport(Type)
```

<a id="sym-1442441"></a>

## FInstallManagerBundleReport::GetDownloadProgress

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 182 · function

```
float FInstallManagerBundleReport::GetDownloadProgress() const
```

AST · строки 182–192

```
184 Объявляет — const uint64 TotalBytes = TotalDownloadSize();
185 Если (!TotalBytes)
187   Возвращает 0.f
190 Объявляет — const uint64 Downloaded = DownloadedBytes();
191 Возвращает float(Downloaded) / float(TotalBytes)
```

<a id="sym-1442442"></a>

## FInstallManagerBundleReport::GetInstallationProgress

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 194 · function

```
float FInstallManagerBundleReport::GetInstallationProgress() const
```

AST · строки 194–213

```
196 Объявляет — float TotalProgress = 0;
197 Объявляет — float TotalWeight = 0;
198 Перебор — for (const FInstallBundleSourceReport& SourceReport : SourceReports)
200   Перебор — for (const FInstallBundleReport& BundleReport : SourceReport.Bundles)
202     Объявляет — const float BundleWeight = BundleReport.TotalDownloadSize() / (1024.f * 1024.f * 1024.f);
203     Объявляет — const float BundleProgress = BundleReport.InstallationProgress();
204     Обновляет TotalWeight операцией += с BundleWeight
205     Обновляет TotalProgress операцией += с BundleProgress * BundleWeight
208 Если (!TotalWeight)
210   Возвращает 0.f
212 Возвращает TotalProgress / TotalWeight
```

<a id="sym-1442443"></a>

## FInstallManagerBundleReport::TotalDownloadSize

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 215 · function

```
uint64 FInstallManagerBundleReport::TotalDownloadSize() const
```

AST · строки 215–223

```
217 Объявляет — uint64 Total = 0;
218 Перебор — for (const FInstallBundleSourceReport& SourceReport : SourceReports)
220   Обновляет Total операцией += с SourceReport.TotalDownloadSize()
222 Возвращает Total
```

<a id="sym-1442444"></a>

## FInstallManagerBundleReport::DownloadedBytes

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 225 · function

```
uint64 FInstallManagerBundleReport::DownloadedBytes() const
```

AST · строки 225–233

```
227 Объявляет — uint64 Total = 0;
228 Перебор — for (const FInstallBundleSourceReport& SourceReport : SourceReports)
230   Обновляет Total операцией += с SourceReport.DownloadedBytes()
232 Возвращает Total
```

<a id="sym-1442445"></a>

## FInstallManagerBundleReport::TotalBundleCount

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 235 · function

```
int FInstallManagerBundleReport::TotalBundleCount() const
```

AST · строки 235–243

```
237 Объявляет — int Num = 0;
238 Перебор — for (const FInstallBundleSourceReport& SourceReport : SourceReports)
240   Обновляет Num операцией += с SourceReport.TotalBundleCount()
242 Возвращает Num
```

<a id="sym-1442446"></a>

## FInstallManagerBundleReport::UpdatedBundleCount

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 245 · function

```
int FInstallManagerBundleReport::UpdatedBundleCount() const
```

AST · строки 245–253

```
247 Объявляет — int Num = 0;
248 Перебор — for (const FInstallBundleSourceReport& SourceReport : SourceReports)
250   Обновляет Num операцией += с SourceReport.UpdatedBundleCount()
252 Возвращает Num
```

<a id="sym-1442447"></a>

## FInstallManagerBundleReport::GetProgressString

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 255 · function

```
FString FInstallManagerBundleReport::GetProgressString() const
```

AST · строки 255–270

```
257 Объявляет — const uint64 BytesDownloaded = DownloadedBytes();
258 Объявляет — const uint64 BytesTotal = TotalDownloadSize();
259 Объявляет — const int BundlesUpdated = UpdatedBundleCount();
260 Объявляет — const int BundlesTotal = TotalBundleCount();
261 Объявляет — const double Progress = BytesTotal ? double(BytesDownloaded) / BytesTotal : 0.0;
262 Возвращает FString::Printf(TEXT("{Sess.%d} INST %.2f%% DL %.2f%% [%.2f / %.2fGB] [%d / %d bundles]"), LoadedCount, 100.f * GetInstallationProgress(), 100.f * Progress, BytesDownloaded / (1000.f * 1000.f * 1000.f), BytesTotal / (1000.f * 1000.f * 1000.f), BundlesUpdated, BundlesTotal)
```

<a id="sym-1442448"></a>

## FInstallManagerBundleReport::GetLongProgressString

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 272 · function

```
FString FInstallManagerBundleReport::GetLongProgressString() const
```

AST с фрагментами · строки 272–295

```
274 Объявляет — TStringBuilder<512> ProgressString;
275 Вызывает ProgressString.Append(GetProgressString())
276 Цикл — for (int i = 0; i < SourceReports.Num(); ++i)
278   Если (SourceReports[i].Bundles.IsEmpty())
280     Переходит к следующей итерации — continue;
283   Вызывает ProgressString.Appendf(TEXT(" [%d"), i)
284   Цикл — for (int j = 0; j < SourceReports[i].Bundles.Num(); ++j)
286     Вызывает ProgressString.Appendf(TEXT(" #%d,%s,%" UINT64_FMT "/%" UINT64_FMT "M"), SourceReports[i].Bundles[j].State->GetIndex(), *SourceReports[i].Bundles[j].BundleName.ToString().Right(7), SourceReports[i].Bundles[j].DownloadedBytes() / (1000 * 1000), SourceReports[i].Bundles[j].TotalDownloadSize() / (1000 * 1000))
292   Вызывает ProgressString.Appendf(TEXT("]"))
294 Возвращает ProgressString.ToString()
```

<a id="sym-1442449"></a>

## FInstallManagerBundleReport::GetCombinedStatus

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 297 · function

```
FInstallManagerBundleReport::ECombinedStatus FInstallManagerBundleReport::GetCombinedStatus() const
```

AST · строки 297–355

```
300 Объявляет — const int BundleCount = TotalBundleCount();
301 Если (BundleCount == 0)
303   Возвращает ECombinedStatus::Unknown
307 Объявляет — int NumUpdatable = 0;
308 Объявляет — int NumUpdating = 0;
309 Объявляет — int NumInstalling = 0;
310 Объявляет — int NumUpdated = 0;
311 Перебор — for (const FInstallBundleSourceReport& SourceReport : SourceReports)
313   Перебор — for (const FInstallBundleReport& BundleReport : SourceReport.Bundles)
315     Если (BundleReport.IsUnknown())
317       Возвращает ECombinedStatus::Unknown
319     Если (BundleReport.IsUpdatable())
321       Операция — ++NumUpdatable
323     Иначе
323       Если (BundleReport.IsUpdating())
325         Операция — ++NumUpdating
327       Иначе
327         Если (BundleReport.IsInstalling())
329           Операция — ++NumInstalling
331         Иначе
333           Операция — ++NumUpdated
339 Вызывает check(BundleCount == NumUpdatable + NumUpdating + NumInstalling + NumUpdated)
342 Если (NumUpdatable > 0 && NumUpdating == 0 && NumInstalling == 0 && NumUpdated == 0)
344   Возвращает ECombinedStatus::Updatable
346 Если (NumInstalling > 0 && NumUpdating == 0 && NumUpdatable == 0)
348   Возвращает ECombinedStatus::Finishing
350 Если (NumUpdated == BundleCount)
352   Возвращает ECombinedStatus::Finished
354 Возвращает ECombinedStatus::Updating
```

<a id="sym-1442450"></a>

## FInstallManagerBundleReport::GetLowestCurrentBundleVersion

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 357 · function

```
TOptional<FString> FInstallManagerBundleReport::GetLowestCurrentBundleVersion() const
```

AST · строки 357–374

```
359 Объявляет — TOptional<FString> Lowest;
360 Перебор — for (const FInstallBundleSourceReport& SourceReport : SourceReports)
362   Перебор — for (const FInstallBundleReport& BundleReport : SourceReport.Bundles)
364     Если (BundleReport.SourceVersion.IsSet() && !BundleReport.SourceVersion.GetValue().IsEmpty())
366       Если (!Lowest.IsSet() || BundleReport.SourceVersion.GetValue() < Lowest.GetValue())
368         Записывает в Lowest значение BundleReport.SourceVersion.GetValue()
373 Возвращает Lowest
```

<a id="sym-1442451"></a>

## FInstallManagerBundleReport::GetHighestCurrentBundleVersion

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 376 · function

```
TOptional<FString> FInstallManagerBundleReport::GetHighestCurrentBundleVersion() const
```

AST · строки 376–393

```
378 Объявляет — TOptional<FString> Highest;
379 Перебор — for (const FInstallBundleSourceReport& SourceReport : SourceReports)
381   Перебор — for (const FInstallBundleReport& BundleReport : SourceReport.Bundles)
383     Если (BundleReport.SourceVersion.IsSet() && !BundleReport.SourceVersion.GetValue().IsEmpty())
385       Если (!Highest.IsSet() || BundleReport.SourceVersion.GetValue() > Highest.GetValue())
387         Записывает в Highest значение BundleReport.SourceVersion.GetValue()
392 Возвращает Highest
```

<a id="sym-1442452"></a>

## FInstallManagerBundleReportCache::FInstallManagerBundleReportCache

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 395 · function

```
FInstallManagerBundleReportCache::FInstallManagerBundleReportCache(TArray<TUniquePtr<InstallBundleUtil::FInstallBundleTask>> & AsyncTasks)
```

AST · строки 395–398

```
396 Инициализирует — : AsyncTasks(AsyncTasks) , ReportFilename(FPaths::Combine(FPlatformMisc::GamePersistentDownloadDir(), TEXT("InstallBundleManagerReportCache.json")))
397 Пустое тело функции.
```

<a id="sym-1442453"></a>

## FInstallManagerBundleReportCache::Load

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 400 · function

```
void FInstallManagerBundleReportCache::Load(FInstallManagerBundleReportCacheDoneLoadingDelegate OnLoadCompleteCallback)
```

AST · строки 400–428

```
402 Объявляет — TSharedPtr<FInstallManagerBundleReport> NewReport = MakeShared<FInstallManagerBundleReport>();
403 Вызывает InstallBundleUtil::StartInstallBundleAsyncIOTask(AsyncTasks, [this, NewReport]() { if (FPaths::FileExists(ReportFilename)) { FString JSONStringOnDisk; if (FFileHelper::LoadFileToString(JSONStringOnDisk, *ReportFilename)) { UE_LOGF(LogInstallBundleManager, Display, "Reading InstallManagerBundleReportCache: %ls", *ReportFilename); const bool bSuccess = NewReport->FromJson(JSONStringOnDisk); ensureAlwaysMsgf(bSuccess, TEXT("Invalid JSON found while parsing InstallManagerBundleReportCache: %s"), *ReportFilename); ++NewReport->LoadedCount; } else { UE_LOGF(LogInstallBundleManager, Warning, "Failed to read: %ls", *ReportFilename); } } }, [this, NewReport, OnLoadCompleteCallback = MoveTemp(OnLoadCompleteCallback)]() { Report = MoveTemp(*NewReport); OnLoadCompleteCallback.ExecuteIfBound(); } )
```

<a id="sym-1442454"></a>

## FInstallManagerBundleReportCache::Load::__anonab92e6140302

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 405 · function

```
FInstallManagerBundleReportCache::Load::__anonab92e6140302()
```

Лямбда AST · строки 405–421

```
404 Захват лямбды — [this, NewReport]
406 Если (FPaths::FileExists(ReportFilename))
408   Объявляет — FString JSONStringOnDisk;
409   Если (FFileHelper::LoadFileToString(JSONStringOnDisk, *ReportFilename))
411     Вызывает UE_LOGF(LogInstallBundleManager, Display, "Reading InstallManagerBundleReportCache: %ls", *ReportFilename)
412     Объявляет — const bool bSuccess = NewReport->FromJson(JSONStringOnDisk);
413     Вызывает ensureAlwaysMsgf(bSuccess, TEXT("Invalid JSON found while parsing InstallManagerBundleReportCache: %s"), *ReportFilename)
414     Операция — ++NewReport->LoadedCount
416   Иначе
418     Вызывает UE_LOGF(LogInstallBundleManager, Warning, "Failed to read: %ls", *ReportFilename)
```

<a id="sym-1442455"></a>

## FInstallManagerBundleReportCache::Load::__anonab92e6140402

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 423 · function

```
FInstallManagerBundleReportCache::Load::__anonab92e6140402()
```

Лямбда AST · строки 423–426

```
422 Захват лямбды — [this, NewReport, OnLoadCompleteCallback = MoveTemp(OnLoadCompleteCallback)]
424 Записывает в Report значение MoveTemp(*NewReport)
425 Вызывает OnLoadCompleteCallback.ExecuteIfBound()
```

<a id="sym-1442456"></a>

## FInstallManagerBundleReportCache::SetReport

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 430 · function

```
void FInstallManagerBundleReportCache::SetReport(FInstallManagerBundleReport NewReport)
```

AST · строки 430–441

```
432 Записывает в Report значение MoveTemp(NewReport)
434 Вызывает InstallBundleUtil::StartInstallBundleAsyncIOTask(AsyncTasks, [this, TargetReport = Report]() { const bool bSuccess = FFileHelper::SaveStringToFile(TargetReport.ToJson(), *ReportFilename); return ensureAlwaysMsgf(bSuccess, TEXT("Error saving JSON output for InstallManagerBundleReportCache: %s"), *ReportFilename); }, [] {})
```

<a id="sym-1442457"></a>

## FInstallManagerBundleReportCache::SetReport::__anonab92e6140502

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 436 · function

```
FInstallManagerBundleReportCache::SetReport::__anonab92e6140502()
```

Лямбда AST · строки 436–439

```
435 Захват лямбды — [this, TargetReport = Report]
437 Объявляет — const bool bSuccess = FFileHelper::SaveStringToFile(TargetReport.ToJson(), *ReportFilename);
438 Возвращает ensureAlwaysMsgf(bSuccess, TEXT("Error saving JSON output for InstallManagerBundleReportCache: %s"), *ReportFilename)
```

<a id="sym-1442458"></a>

## FInstallManagerBundleReportCache::SetReport::__anonab92e6140602

Source/Runtime/InstallBundleManager/Private/InstallBundleManagerReporting.cpp, строка 440 · function

```
FInstallManagerBundleReportCache::SetReport::__anonab92e6140602
```

Лямбда AST · строки 440–440

```
440 Захват лямбды — []
440 Пустое тело функции.
```

<a id="sym-1442459"></a>

## LexToString

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 13 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const TCHAR * LexToString(EInstallBundleSourceType Type)
```

AST с фрагментами · строки 13–30

```
15 Объявляет — static const TCHAR* Strings[] = { TEXT("Bulk"), TEXT("Launcher"), TEXT("BuildPatchServices"), #if WITH_PLATFORM_INSTALL_BUNDLE_SOURCE TEXT("Platform"), #endif // WITH_PLATFORM_INSTALL_BUNDLE_SOURCE TEXT("GameCustom"), TEXT("Streaming"), };
29 Возвращает InstallBundleUtil::TLexToString<EInstallBundleSourceType, decltype(Strings), EInstallBundleSourceType::Count>(Type, Strings)
```

<a id="sym-1442460"></a>

## LexFromString

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 34 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS void LexFromString(EInstallBundleSourceType & OutType,const TCHAR * String)
```

AST · строки 34–47

```
36 Записывает в OutType значение EInstallBundleSourceType::Count
38 Перебор — for (EInstallBundleSourceType SourceType : TEnumRange<EInstallBundleSourceType>())
40   Объявляет — const TCHAR* SourceStr = LexToString(SourceType);
41   Если (FCString::Stricmp(SourceStr, String) == 0)
43     Записывает в OutType значение SourceType
44     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1442461"></a>

## FInstallBundleSourceTypeNameTable::FInstallBundleSourceTypeNameTable

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 53 · function

```
FInstallBundleSourceTypeNameTable::FInstallBundleSourceTypeNameTable()
```

AST · строки 53–75

```
55 Вызывает check(IsInGameThread())
58 Объявляет — TArray<FString> ConfgSources;
59 Объявляет — TMap<FString, FString> ConfigFallbackSources;
60 Если (!InstallBundleUtil::GetConfiguredBundleSources(ConfgSources, ConfigFallbackSources))
62   Завершает вызов без значения
65 Перебор — for (FString& Source : ConfgSources)
67   Вызывает NameTable.AddUnique(MoveTemp(Source))
70 Перебор — for (TPair<FString, FString>& Pair : ConfigFallbackSources)
72   Вызывает NameTable.AddUnique(MoveTemp(Pair.Key))
73   Вызывает NameTable.AddUnique(MoveTemp(Pair.Value))
```

<a id="sym-1442462"></a>

## FInstallBundleSourceTypeNameTable::FindBundleSourceTypeByName

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 77 · function

```
FStringView FInstallBundleSourceTypeNameTable::FindBundleSourceTypeByName(FStringView InName) const
```

AST · строки 77–88

```
79 Перебор — for (const FString& Str : NameTable)
81   Если (Str == InName)
83     Возвращает Str
87 Возвращает FStringView(TEXTVIEW(""))
```

<a id="sym-1442463"></a>

## GetInstallBundleSourceTypeNameTable

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 94 · function

```
const FInstallBundleSourceTypeNameTable & GetInstallBundleSourceTypeNameTable()
```

Границы Ctags · строки 94–98

```
96 Объявляет — static FInstallBundleSourceTypeNameTable InstallBundleSourceTypeNameTable;
97 Возвращает InstallBundleSourceTypeNameTable
```

<a id="sym-1442464"></a>

## FInstallBundleSourceType::FInstallBundleSourceType

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 100 · function

```
FInstallBundleSourceType::FInstallBundleSourceType(FStringView InNameStr)
```

AST · строки 100–103

```
101 Инициализирует — : NameStr(GetInstallBundleSourceTypeNameTable().FindBundleSourceTypeByName(InNameStr))
102 Пустое тело функции.
```

<a id="sym-1442465"></a>

## FInstallBundleSourceType::FInstallBundleSourceType

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 106 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FInstallBundleSourceType::FInstallBundleSourceType(EInstallBundleSourceType InLegacySourceType)
```

AST · строки 106–109

```
107 Инициализирует — : NameStr(GetInstallBundleSourceTypeNameTable().FindBundleSourceTypeByName(LexToString(InLegacySourceType)))
108 Пустое тело функции.
```

<a id="sym-1442466"></a>

## LexToString

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 112 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const TCHAR * LexToString(FInstallBundleSourceType Type)
```

Возвращает результат Type.GetNameCStr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает Type.GetNameCStr()
```

<a id="sym-1442467"></a>

## LexToString

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 117 · function

```
const TCHAR * LexToString(EInstallBundleManagerInitResult Result)
```

AST · строки 117–138

```
119 Объявляет — static const TCHAR* Strings[] = { TEXT("OK"), TEXT("BuildMetaDataNotFound"), TEXT("RemoteBuildMetaDataNotFound"), TEXT("BuildMetaDataDownloadError"), TEXT("BuildMetaDataParsingError"), TEXT("DistributionRootParseError"), TEXT("DistributionRootDownloadError"), TEXT("ManifestArchiveError"), TEXT("ManifestCreationError"), TEXT("ManifestDownloadError"), TEXT("BackgroundDownloadsIniDownloadError"), TEXT("NoInternetConnectionError"), TEXT("ConfigurationError"), TEXT("ClientPatchRequiredError"), };
137 Возвращает InstallBundleUtil::TLexToString(Result, Strings)
```

<a id="sym-1442468"></a>

## LexToString

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 140 · function

```
const TCHAR * LexToString(EInstallBundleInstallState State)
```

AST · строки 140–150

```
142 Объявляет — static const TCHAR* Strings[] = { TEXT("NotInstalled"), TEXT("NeedsUpdate"), TEXT("UpToDate"), };
149 Возвращает InstallBundleUtil::TLexToString(State, Strings)
```

<a id="sym-1442469"></a>

## LexToString

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 152 · function

```
const TCHAR * LexToString(EInstallBundleResult Result)
```

AST · строки 152–171

```
154 Объявляет — static const TCHAR* Strings[] = { TEXT("OK"), TEXT("FailedPrereqRequiresLatestClient"), TEXT("FailedPrereqRequiresLatestContent"), TEXT("FailedCacheReserve"), TEXT("InstallError"), TEXT("InstallerOutOfDiskSpaceError"), TEXT("ManifestArchiveError"), TEXT("ConnectivityError"), TEXT("UserCancelledError"), TEXT("InitializationError"), TEXT("InitializationPending"), TEXT("MetadataError"), };
170 Возвращает InstallBundleUtil::TLexToString(Result, Strings)
```

<a id="sym-1442470"></a>

## LexToString

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 173 · function

```
const TCHAR * LexToString(EInstallBundleReleaseResult Result)
```

AST · строки 173–184

```
175 Объявляет — static const TCHAR* Strings[] = { TEXT("OK"), TEXT("ManifestArchiveError"), TEXT("UserCancelledError"), TEXT("MetadataError"), };
183 Возвращает InstallBundleUtil::TLexToString(Result, Strings)
```

<a id="sym-1442471"></a>

## LexToString

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 186 · function

```
const TCHAR * LexToString(EInstallBundleStatus Status)
```

AST · строки 186–197

```
188 Объявляет — static const TCHAR* Strings[] = { TEXT("Requested"), TEXT("Updating"), TEXT("Finishing"), TEXT("Ready"), };
196 Возвращает InstallBundleUtil::TLexToString(Status, Strings)
```

<a id="sym-1442472"></a>

## LexToString

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 199 · function

```
const TCHAR * LexToString(EInstallBundleManagerPatchCheckResult EnumVal)
```

AST · строки 199–212

```
202 Объявляет — static const TCHAR* Strings[] = { TEXT("EInstallBundleManagerPatchCheckResult::NoPatchRequired"), TEXT("EInstallBundleManagerPatchCheckResult::ClientPatchRequired"), TEXT("EInstallBundleManagerPatchCheckResult::ContentPatchRequired"), TEXT("EInstallBundleManagerPatchCheckResult::NoLoggedInUser"), TEXT("EInstallBundleManagerPatchCheckResult::PatchCheckFailure"), };
211 Возвращает InstallBundleUtil::TLexToString(EnumVal, Strings)
```

<a id="sym-1442473"></a>

## LexToString

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 214 · function

```
const TCHAR * LexToString(EInstallBundlePriority Priority)
```

AST · строки 214–224

```
216 Объявляет — static const TCHAR* Strings[] = { TEXT("High"), TEXT("Normal"), TEXT("Low"), };
223 Возвращает InstallBundleUtil::TLexToString(Priority, Strings)
```

<a id="sym-1442474"></a>

## LexToString

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 226 · function

```
const TCHAR * LexToString(EInstallBundleSourceUpdateBundleInfoResult Result)
```

AST · строки 226–238

```
228 Объявляет — static const TCHAR* Strings[] = { TEXT("OK"), TEXT("NotInitailized"), TEXT("AlreadyMounted"), TEXT("AlreadyRequested"), TEXT("IllegalCacheStatus"), };
237 Возвращает InstallBundleUtil::TLexToString(Result, Strings)
```

<a id="sym-1442475"></a>

## LexTryParseString

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 240 · function

```
bool LexTryParseString(EInstallBundlePriority & OutMode,const TCHAR * InBuffer)
```

AST · строки 240–258

```
242 Если (FCString::Stricmp(InBuffer, TEXT("High")) == 0)
244   Записывает в OutMode значение EInstallBundlePriority::High
245   Возвращает true
247 Если (FCString::Stricmp(InBuffer, TEXT("Normal")) == 0)
249   Записывает в OutMode значение EInstallBundlePriority::Normal
250   Возвращает true
252 Если (FCString::Stricmp(InBuffer, TEXT("Low")) == 0)
254   Записывает в OutMode значение EInstallBundlePriority::Low
255   Возвращает true
257 Возвращает false
```

<a id="sym-1442476"></a>

## FInstallBundleCombinedInstallState::GetAllBundlesHaveState

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 260 · function

```
bool FInstallBundleCombinedInstallState::GetAllBundlesHaveState(EInstallBundleInstallState State,TArrayView<const FName> ExcludedBundles) const
```

AST · строки 260–272

```
262 Перебор — for (const TPair<FName, EInstallBundleInstallState>& Pair : IndividualBundleStates)
264   Если (ExcludedBundles.Contains(Pair.Key))
265     Переходит к следующей итерации — continue;
267   Если (Pair.Value != State)
268     Возвращает false
271 Возвращает true
```

<a id="sym-1442477"></a>

## FInstallBundleCombinedInstallState::GetAnyBundleHasState

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 274 · function

```
bool FInstallBundleCombinedInstallState::GetAnyBundleHasState(EInstallBundleInstallState State,TArrayView<const FName> ExcludedBundles) const
```

AST · строки 274–286

```
276 Перебор — for (const TPair<FName, EInstallBundleInstallState>& Pair : IndividualBundleStates)
278   Если (ExcludedBundles.Contains(Pair.Key))
279     Переходит к следующей итерации — continue;
281   Если (Pair.Value == State)
282     Возвращает true
285 Возвращает false
```

<a id="sym-1442478"></a>

## FInstallBundleCombinedContentState::GetAllBundlesHaveState

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 288 · function

```
bool FInstallBundleCombinedContentState::GetAllBundlesHaveState(EInstallBundleInstallState State,TArrayView<const FName> ExcludedBundles) const
```

AST · строки 288–300

```
290 Перебор — for (const TPair<FName, FInstallBundleContentState>& Pair : IndividualBundleStates)
292   Если (ExcludedBundles.Contains(Pair.Key))
293     Переходит к следующей итерации — continue;
295   Если (Pair.Value.State != State)
296     Возвращает false
299 Возвращает true
```

<a id="sym-1442479"></a>

## FInstallBundleCombinedContentState::GetAnyBundleHasState

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 302 · function

```
bool FInstallBundleCombinedContentState::GetAnyBundleHasState(EInstallBundleInstallState State,TArrayView<const FName> ExcludedBundles) const
```

AST · строки 302–314

```
304 Перебор — for (const TPair<FName, FInstallBundleContentState>& Pair : IndividualBundleStates)
306   Если (ExcludedBundles.Contains(Pair.Key))
307     Переходит к следующей итерации — continue;
309   Если (Pair.Value.State == State)
310     Возвращает true
313 Возвращает false
```

<a id="sym-1442480"></a>

## FInstallBundleSourceUpdateContentResultInfo::FInstallBundleSourceUpdateContentResultInfo

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 317 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FInstallBundleSourceUpdateContentResultInfo::FInstallBundleSourceUpdateContentResultInfo()
```

Явное объявление · строки 317–317

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442481"></a>

## FInstallBundleSourceUpdateContentResultInfo::FInstallBundleSourceUpdateContentResultInfo

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 318 · prototype

```
FInstallBundleSourceUpdateContentResultInfo::FInstallBundleSourceUpdateContentResultInfo(FInstallBundleSourceUpdateContentResultInfo &&)
```

Явное объявление · строки 318–318

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442482"></a>

## FInstallBundleSourceUpdateContentResultInfo::~FInstallBundleSourceUpdateContentResultInfo

Source/Runtime/InstallBundleManager/Private/InstallBundleTypes.cpp, строка 319 · prototype

```
FInstallBundleSourceUpdateContentResultInfo::~FInstallBundleSourceUpdateContentResultInfo()
```

Явное объявление · строки 319–319

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442483"></a>

## InstallBundleUtil::GetAppVersion

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 26 · function

```
FString InstallBundleUtil::GetAppVersion()
```

AST · строки 26–29

```
28 Возвращает FString::Printf(TEXT("%s-%s"), FApp::GetBuildVersion(), ANSI_TO_TCHAR(FPlatformProperties::IniPlatformName()))
```

<a id="sym-1442484"></a>

## InstallBundleUtil::HasInternetConnection

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 31 · function

```
bool InstallBundleUtil::HasInternetConnection(ENetworkConnectionType ConnectionType)
```

AST · строки 31–35

```
33 Возвращает ConnectionType != ENetworkConnectionType::AirplaneMode && ConnectionType != ENetworkConnectionType::None
```

<a id="sym-1442485"></a>

## InstallBundleUtil::SplitHostUrl

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 37 · function

```
bool InstallBundleUtil::SplitHostUrl(const FStringView Url,FStringView & OutHost,FStringView & OutRemainder)
```

AST · строки 37–76

```
39 Записывает в OutHost значение OutRemainder = FStringView()
41 Объявляет — const FStringView ProtoHttp = TEXTVIEW("http://");
42 Объявляет — const FStringView ProtoHttps = TEXTVIEW("https://");
43 Объявляет — const FStringView ProtoFile = TEXTVIEW("file://");
45 Объявляет — FStringView Proto;
46 Если (Url.StartsWith(ProtoHttp))
48   Записывает в Proto значение ProtoHttp
50 Иначе
50   Если (Url.StartsWith(ProtoHttps))
52     Записывает в Proto значение ProtoHttps
54   Иначе
54     Если (Url.StartsWith(ProtoFile))
56       Записывает в Proto значение ProtoFile
58     Иначе
60       Возвращает false
63 Объявляет — FStringView ProtoChopped = Url.RightChop(Proto.Len());
65 Объявляет — int32 DelimPos = INDEX_NONE;
66 Если (!ProtoChopped.FindChar(TEXT('/'), DelimPos))
68   Записывает в OutHost значение ProtoChopped
69   Возвращает !OutHost.IsEmpty()
72 Записывает в OutHost значение Url.Left(Proto.Len() + DelimPos)
73 Записывает в OutRemainder значение Url.RightChop(OutHost.Len())
75 Возвращает true
```

<a id="sym-1442486"></a>

## InstallBundleUtil::GetInstallBundlePauseReason

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 78 · function

```
const TCHAR * InstallBundleUtil::GetInstallBundlePauseReason(EInstallBundlePauseFlags Flags)
```

AST · строки 78–95

```
82 Если (EnumHasAnyFlags(Flags, EInstallBundlePauseFlags::UserPaused))
83   Возвращает TEXT("UserPaused")
85 Если (EnumHasAnyFlags(Flags, EInstallBundlePauseFlags::NoInternetConnection))
86   Возвращает TEXT("NoInternetConnection")
88 Если (EnumHasAnyFlags(Flags, EInstallBundlePauseFlags::OnCellularNetwork))
89   Возвращает TEXT("OnCellularNetwork")
91 Если (EnumHasAnyFlags(Flags, EInstallBundlePauseFlags::OnLimitedDataNetwork))
92   Возвращает TEXT("OnLimitedDataNetwork")
94 Возвращает TEXT("")
```

<a id="sym-1442487"></a>

## InstallBundleUtil::GetInstallBundleSectionPrefix

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 97 · function

```
const FString & InstallBundleUtil::GetInstallBundleSectionPrefix()
```

Границы Ctags · строки 97–101

```
99 Объявляет — static FString Prefix("InstallBundleDefinition ");
100 Возвращает Prefix
```

<a id="sym-1442488"></a>

## InstallBundleUtil::GetInstallBundleSubsetSectionPrefix

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 103 · function

```
const FString & InstallBundleUtil::GetInstallBundleSubsetSectionPrefix()
```

Границы Ctags · строки 103–107

```
105 Объявляет — static FString Prefix("InstallBundleSubsetDefinition ");
106 Возвращает Prefix
```

<a id="sym-1442489"></a>

## InstallBundleUtil::GetConfiguredBundleSources

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 109 · function

```
bool InstallBundleUtil::GetConfiguredBundleSources(TArray<FString> & OutSources,TMap<FString,FString> & OutFallbackSources)
```

AST · строки 109–155

```
111 Ветка препроцессора — #ifdef INSTALL_BUNDLE_SOURCES_FALLBACK_CONFIG_SECTION
112   Объявляет — const TCHAR* BundleSourceFallbackSection = TEXT(INSTALL_BUNDLE_SOURCES_FALLBACK_CONFIG_SECTION);
113   Ветка препроцессора — #else
114     Объявляет — const TCHAR* BundleSourceFallbackSection = TEXT("InstallBundleManager.FallbackBundleSources");
117 Объявляет — TArray<FString> ConfigBundleFallbacks;
118 Если (GConfig->GetArray(BundleSourceFallbackSection, TEXT("FallbackBundleSources"), ConfigBundleFallbacks, GInstallBundleIni))
120   Вызывает OutFallbackSources.Empty(ConfigBundleFallbacks.Num())
121   Перебор — for (FString& ConfigFallback : ConfigBundleFallbacks)
124     Вызывает ConfigFallback.ReplaceInline(TEXT("("), TEXT(""))
125     Вызывает ConfigFallback.ReplaceInline(TEXT(")"), TEXT(""))
127     Объявляет — TArray<FString> Tokens;
128     Если (2 != ConfigFallback.ParseIntoArrayWS(Tokens, TEXT(",")))
130       Вызывает ensureAlwaysMsgf(false, TEXT("Malformed entry in InstallBundleManager.FallbackBundleSources"))
131       Возвращает false
134     Вызывает OutFallbackSources.Add(MoveTemp(Tokens[0]), MoveTemp(Tokens[1]))
138 Ветка препроцессора — #ifdef INSTALL_BUNDLE_SOURCES_CONFIG_SECTION
139   Объявляет — const TCHAR* BundleSourceSection = TEXT(INSTALL_BUNDLE_SOURCES_CONFIG_SECTION);
140   Ветка препроцессора — #else
141     Объявляет — const TCHAR* BundleSourceSection = TEXT("InstallBundleManager.BundleSources");
144 Объявляет — TArray<FString> ConfigBundleSources;
145 Если (ensureAlways(GConfig->GetArray(BundleSourceSection, TEXT("DefaultBundleSources"), ConfigBundleSources, GInstallBundleIni)))
147   Записывает в OutSources значение MoveTemp(ConfigBundleSources)
149 Иначе
151   Возвращает false
154 Возвращает true
```

<a id="sym-1442490"></a>

## InstallBundleUtil::HasInstallBundleInConfig

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 157 · function

```
bool InstallBundleUtil::HasInstallBundleInConfig(const FString & BundleName)
```

AST · строки 157–166

```
159 Объявляет — const FConfigFile* InstallBundleConfig = GConfig->FindConfigFile(GInstallBundleIni);
160 Если (InstallBundleConfig)
162   Объявляет — const FString SectionName = InstallBundleUtil::GetInstallBundleSectionPrefix() + BundleName;
163   Возвращает InstallBundleConfig->DoesSectionExist(*SectionName)
165 Возвращает false
```

<a id="sym-1442491"></a>

## InstallBundleUtil::GetMountOptionsFromConfig

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 168 · function

```
bool InstallBundleUtil::GetMountOptionsFromConfig(const FStringView BundleName,FConfigMountOptions & OutMountOptions)
```

AST · строки 168–182

```
170 Объявляет — const FConfigFile* InstallBundleConfig = GConfig->FindConfigFile(GInstallBundleIni);
171 Если (InstallBundleConfig)
173   Объявляет — const FString SectionName = InstallBundleUtil::GetInstallBundleSectionPrefix() + BundleName;
174   Если (InstallBundleConfig->DoesSectionExist(*SectionName))
176     Записывает в OutMountOptions.bWithSoftReferences значение false
177     Вызывает InstallBundleConfig->GetBool(*SectionName, TEXT("bMountSoftReferences"), OutMountOptions.bWithSoftReferences)
178     Возвращает true
181 Возвращает false
```

<a id="sym-1442492"></a>

## InstallBundleUtil::AllInstallBundlePredicate

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 184 · function

```
bool InstallBundleUtil::AllInstallBundlePredicate(const FConfigFile & InstallBundleConfig,const FString & Section)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 184–187

```
186 Возвращает true
```

<a id="sym-1442493"></a>

## InstallBundleUtil::IsPlatformInstallBundlePredicate

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 189 · function

```
bool InstallBundleUtil::IsPlatformInstallBundlePredicate(const FConfigFile & InstallBundleConfig,const FString & Section)
```

AST · строки 189–201

```
191 Объявляет — FString PlatformChunkName;
192 Вызывает InstallBundleConfig.GetString(*Section, TEXT("PlatformChunkName"), PlatformChunkName)
194 Объявляет — int32 ChunkID = 0;
195 Если (PlatformChunkName.IsEmpty() && InstallBundleConfig.GetInt(*Section, TEXT("PlatformChunkID"), ChunkID) && ChunkID < 0)
197   Возвращает false
200 Возвращает true
```

<a id="sym-1442494"></a>

## InstallBundleUtil::LoadBundleRegexFromConfig

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 203 · function

```
TArray<TPair<FString,TArray<FRegexPattern>>> InstallBundleUtil::LoadBundleRegexFromConfig(const FConfigFile & InstallBundleConfig,TFunctionRef<bool (const FConfigFile & InstallBundleConfig,const FString & Section)> SectionPredicate)
```

AST · строки 203–255

```
207 Объявляет — TArray<TPair<FString, TArray<FRegexPattern>>> BundleRegexList;
209 Перебор — for (const TPair<FString, FConfigSection>& Pair : InstallBundleConfig)
211   Объявляет — const FString& Section = Pair.Key;
212   Если (!Section.StartsWith(InstallBundleUtil::GetInstallBundleSectionPrefix()))
213     Переходит к следующей итерации — continue;
215   Если (!SectionPredicate(InstallBundleConfig, Section))
216     Переходит к следующей итерации — continue;
218   Объявляет — TArray<FString> StrSearchRegexPatterns;
219   Если (!InstallBundleConfig.GetArray(*Section, TEXT("FileRegex"), StrSearchRegexPatterns))
220     Переходит к следующей итерации — continue;
222   Объявляет — TArray<FRegexPattern> SearchRegexPatterns;
223   Вызывает SearchRegexPatterns.Reserve(StrSearchRegexPatterns.Num())
224   Перебор — for (const FString& Str : StrSearchRegexPatterns)
226     Вызывает SearchRegexPatterns.Emplace(Str, ERegexPatternFlags::CaseInsensitive)
229   Объявляет — const FString BundleName = Section.RightChop(InstallBundleUtil::GetInstallBundleSectionPrefix().Len());
230   Вызывает BundleRegexList.Emplace(TPair<FString, TArray<FRegexPattern>>(BundleName, MoveTemp(SearchRegexPatterns)))
233 Вызывает BundleRegexList.StableSort([&InstallBundleConfig](const TPair<FString, TArray<FRegexPattern>>& PairA, const TPair<FString, TArray<FRegexPattern>>& PairB) -> bool { int32 BundleAOrder = INT_MAX; int32 BundleBOrder = INT_MAX; const FString SectionA = InstallBundleUtil::GetInstallBundleSectionPrefix() + PairA.Key; const FString SectionB = InstallBundleUtil::GetInstallBundleSectionPrefix() + PairB.Key; if (!InstallBundleConfig.GetInt(*SectionA, TEXT("Order"), BundleAOrder)) { UE_LOGF(LogInstallBundleManager, Warning, "Bundle Section %ls doesn't have an order", *SectionA); } if (!InstallBundleConfig.GetInt(*SectionB, TEXT("Order"), BundleBOrder)) { UE_LOGF(LogInstallBundleManager, Warning, "Bundle Section %ls doesn't have an order", *SectionB); } return BundleAOrder < BundleBOrder; })
254 Возвращает BundleRegexList
```

<a id="sym-1442495"></a>

## InstallBundleUtil::LoadBundleRegexFromConfig::__anon516b47700102

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 234 · function

```
bool InstallBundleUtil::LoadBundleRegexFromConfig::__anon516b47700102(const TPair<FString, TArray<FRegexPattern>>& PairA, const TPair<FString, TArray<FRegexPattern>>& PairB)
```

Лямбда AST · строки 234–252

```
233 Захват лямбды — [&InstallBundleConfig]
235 Объявляет — int32 BundleAOrder = INT_MAX;
236 Объявляет — int32 BundleBOrder = INT_MAX;
238 Объявляет — const FString SectionA = InstallBundleUtil::GetInstallBundleSectionPrefix() + PairA.Key;
239 Объявляет — const FString SectionB = InstallBundleUtil::GetInstallBundleSectionPrefix() + PairB.Key;
241 Если (!InstallBundleConfig.GetInt(*SectionA, TEXT("Order"), BundleAOrder))
243   Вызывает UE_LOGF(LogInstallBundleManager, Warning, "Bundle Section %ls doesn't have an order", *SectionA)
246 Если (!InstallBundleConfig.GetInt(*SectionB, TEXT("Order"), BundleBOrder))
248   Вызывает UE_LOGF(LogInstallBundleManager, Warning, "Bundle Section %ls doesn't have an order", *SectionB)
251 Возвращает BundleAOrder < BundleBOrder
```

<a id="sym-1442496"></a>

## InstallBundleUtil::LoadBundleSubsetRegexFromConfig

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 257 · function

```
TArray<TPair<FString,TArray<FRegexPattern>>> InstallBundleUtil::LoadBundleSubsetRegexFromConfig(const FConfigFile & InstallBundleConfig)
```

AST · строки 257–284

```
259 Объявляет — TArray<TPair<FString, TArray<FRegexPattern>>> BundleSubsetRegexList;
261 Перебор — for (const TPair<FString, FConfigSection>& Pair : InstallBundleConfig)
263   Объявляет — const FString& Section = Pair.Key;
264   Если (!Section.StartsWith(InstallBundleUtil::GetInstallBundleSubsetSectionPrefix()))
266     Переходит к следующей итерации — continue;
269   Объявляет — TArray<FString> StrSearchRegexPatterns;
270   Вызывает InstallBundleConfig.GetArray(*Section, TEXT("FileRegex"), StrSearchRegexPatterns)
272   Объявляет — TArray<FRegexPattern> SearchRegexPatterns;
273   Вызывает SearchRegexPatterns.Reserve(StrSearchRegexPatterns.Num())
274   Перебор — for (const FString& Str : StrSearchRegexPatterns)
276     Вызывает SearchRegexPatterns.Emplace(Str, ERegexPatternFlags::CaseInsensitive)
279   Объявляет — const FString BundleSubsetName = Section.RightChop(InstallBundleUtil::GetInstallBundleSubsetSectionPrefix().Len());
280   Вызывает BundleSubsetRegexList.Emplace(TPair<FString, TArray<FRegexPattern>>(BundleSubsetName, MoveTemp(SearchRegexPatterns)))
283 Возвращает BundleSubsetRegexList
```

<a id="sym-1442497"></a>

## InstallBundleUtil::MatchBundleRegex

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 286 · function

```
bool InstallBundleUtil::MatchBundleRegex(const TArray<TPair<FString,TArray<FRegexPattern>>> & BundleRegexList,const FString & Path,FString & OutBundleName)
```

AST · строки 286–308

```
291 Объявляет — const TPair<FString, TArray<FRegexPattern>>* BundleRegexPair = Algo::FindByPredicate(BundleRegexList, [&Path](const TPair<FString, TArray<FRegexPattern>>& Pair) { const TArray<FRegexPattern>& SearchRegexPatterns = Pair.Value; return Algo::AnyOf(SearchRegexPatterns, [&Path](const FRegexPattern& Pattern) { return FRegexMatcher(Pattern, Path).FindNext(); }); });
301 Если (BundleRegexPair)
303   Записывает в OutBundleName значение BundleRegexPair->Key
304   Возвращает true
307 Возвращает false
```

<a id="sym-1442498"></a>

## InstallBundleUtil::MatchBundleRegex::__anon516b47700202

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 293 · function

```
InstallBundleUtil::MatchBundleRegex::__anon516b47700202(const TPair<FString, TArray<FRegexPattern>>& Pair)
```

Лямбда AST · строки 293–299

```
292 Захват лямбды — [&Path]
294 Объявляет — const TArray<FRegexPattern>& SearchRegexPatterns = Pair.Value;
295 Возвращает Algo::AnyOf(SearchRegexPatterns, [&Path](const FRegexPattern& Pattern) { return FRegexMatcher(Pattern, Path).FindNext(); })
```

<a id="sym-1442499"></a>

## InstallBundleUtil::MatchBundleRegex::__anon516b47700202::__anon516b47700302

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 296 · function

```
InstallBundleUtil::MatchBundleRegex::__anon516b47700202::__anon516b47700302(const FRegexPattern& Pattern)
```

Лямбда AST · строки 296–298

```
295 Захват лямбды — [&Path]
297 Возвращает FRegexMatcher(Pattern, Path).FindNext()
```

<a id="sym-1442500"></a>

## InstallBundleUtil::MatchBundleSubsetRegex

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 310 · function

```
bool InstallBundleUtil::MatchBundleSubsetRegex(const FString & BundleSubset,const TArray<TPair<FString,TArray<FRegexPattern>>> & BundleSubsetRegexList,const FString & Path)
```

AST · строки 310–331

```
315 Объявляет — const TPair<FString, TArray<FRegexPattern>>* BundleRegexPair = Algo::FindByPredicate(BundleSubsetRegexList, [&BundleSubset, &Path](const TPair<FString, TArray<FRegexPattern>>& Pair) { if (Pair.Key != BundleSubset) { return false; } const TArray<FRegexPattern>& SearchRegexPatterns = Pair.Value; return Algo::AnyOf(SearchRegexPatterns, [&Path](const FRegexPattern& Pattern) { return FRegexMatcher(Pattern, Path).FindNext(); }); });
330 Возвращает !!BundleRegexPair
```

<a id="sym-1442501"></a>

## InstallBundleUtil::MatchBundleSubsetRegex::__anon516b47700402

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 317 · function

```
InstallBundleUtil::MatchBundleSubsetRegex::__anon516b47700402(const TPair<FString, TArray<FRegexPattern>>& Pair)
```

Лямбда AST · строки 317–328

```
316 Захват лямбды — [&BundleSubset, &Path]
318 Если (Pair.Key != BundleSubset)
320   Возвращает false
323 Объявляет — const TArray<FRegexPattern>& SearchRegexPatterns = Pair.Value;
324 Возвращает Algo::AnyOf(SearchRegexPatterns, [&Path](const FRegexPattern& Pattern) { return FRegexMatcher(Pattern, Path).FindNext(); })
```

<a id="sym-1442502"></a>

## InstallBundleUtil::MatchBundleSubsetRegex::__anon516b47700402::__anon516b47700502

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 325 · function

```
InstallBundleUtil::MatchBundleSubsetRegex::__anon516b47700402::__anon516b47700502(const FRegexPattern& Pattern)
```

Лямбда AST · строки 325–327

```
324 Захват лямбды — [&Path]
326 Возвращает FRegexMatcher(Pattern, Path).FindNext()
```

<a id="sym-1442503"></a>

## InstallBundleUtil::FInstallBundleManagerScreenSaverControl::IncDisable

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 339 · function

```
void InstallBundleUtil::FInstallBundleManagerScreenSaverControl::IncDisable()
```

AST · строки 339–347

```
341 Если (!bDidDisableScreensaver && FPlatformApplicationMisc::IsScreensaverEnabled())
343   Записывает в bDidDisableScreensaver значение FPlatformApplicationMisc::ControlScreensaver(FGenericPlatformApplicationMisc::EScreenSaverAction::Disable)
346 Операция — ++DisableCount
```

<a id="sym-1442504"></a>

## InstallBundleUtil::FInstallBundleManagerScreenSaverControl::DecDisable

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 349 · function

```
void InstallBundleUtil::FInstallBundleManagerScreenSaverControl::DecDisable()
```

AST · строки 349–357

```
351 Операция — --DisableCount
352 Если (DisableCount == 0 && bDidDisableScreensaver)
354   Вызывает FPlatformApplicationMisc::ControlScreensaver(FGenericPlatformApplicationMisc::EScreenSaverAction::Enable)
355   Записывает в bDidDisableScreensaver значение false
```

<a id="sym-1442505"></a>

## InstallBundleUtil::FInstallBundleSuppressAnalytics::FInstallBundleSuppressAnalytics

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 361 · function

```
InstallBundleUtil::FInstallBundleSuppressAnalytics::FInstallBundleSuppressAnalytics()
```

AST · строки 361–364

```
362 Инициализирует — : bIsEnabled(false)
363 Пустое тело функции.
```

<a id="sym-1442506"></a>

## InstallBundleUtil::FInstallBundleSuppressAnalytics::~FInstallBundleSuppressAnalytics

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 366 · function

```
InstallBundleUtil::FInstallBundleSuppressAnalytics::~FInstallBundleSuppressAnalytics()
```

Передаёт управление Disable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 366–369

```
368 Вызывает Disable()
```

<a id="sym-1442507"></a>

## InstallBundleUtil::FInstallBundleSuppressAnalytics::Enable

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 371 · function

```
void InstallBundleUtil::FInstallBundleSuppressAnalytics::Enable()
```

AST · строки 371–378

```
373 Если (!bIsEnabled)
375   Записывает в bIsEnabled значение true
376   Вызывает ensure(InstallBundleSuppressAnalyticsCounter++ >= 0)
```

<a id="sym-1442508"></a>

## InstallBundleUtil::FInstallBundleSuppressAnalytics::Disable

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 380 · function

```
void InstallBundleUtil::FInstallBundleSuppressAnalytics::Disable()
```

AST · строки 380–387

```
382 Если (bIsEnabled)
384   Записывает в bIsEnabled значение false
385   Вызывает ensure(--InstallBundleSuppressAnalyticsCounter >= 0)
```

<a id="sym-1442509"></a>

## InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 389 · function

```
bool InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled()
```

Результат определяет оператор > для левого операнда InstallBundleSuppressAnalyticsCounter и правого операнда 0.

AST · строки 389–392

```
391 Возвращает InstallBundleSuppressAnalyticsCounter > 0
```

<a id="sym-1442510"></a>

## InstallBundleUtil::StartInstallBundleAsyncIOTask

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 394 · function

```
void InstallBundleUtil::StartInstallBundleAsyncIOTask(TUniqueFunction<void ()> WorkFunc)
```

AST · строки 394–397

```
396 Возвращает StartInstallBundleAsyncIOTask(GIOThreadPool, MoveTemp(WorkFunc))
```

<a id="sym-1442511"></a>

## InstallBundleUtil::StartInstallBundleAsyncIOTask

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 399 · function

```
void InstallBundleUtil::StartInstallBundleAsyncIOTask(FQueuedThreadPool * ThreadPool,TUniqueFunction<void ()> WorkFunc)
```

AST · строки 399–402

```
401 Вызывает (new FAutoDeleteInstallBundleTask(MoveTemp(WorkFunc), nullptr))->StartBackgroundTask(ThreadPool)
```

<a id="sym-1442512"></a>

## InstallBundleUtil::StartInstallBundleAsyncIOTask

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 404 · function

```
void InstallBundleUtil::StartInstallBundleAsyncIOTask(TArray<TUniquePtr<FInstallBundleTask>> & Tasks,TUniqueFunction<void ()> WorkFunc,TUniqueFunction<void ()> OnComplete)
```

AST · строки 404–409

```
406 Объявляет — TUniquePtr<FInstallBundleTask> Task = MakeUnique<FInstallBundleTask>(MoveTemp(WorkFunc), MoveTemp(OnComplete));
407 Вызывает Task->StartBackgroundTask(GIOThreadPool)
408 Вызывает Tasks.Add(MoveTemp(Task))
```

<a id="sym-1442513"></a>

## InstallBundleUtil::StartInstallBundleAsyncIOTask

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 411 · function

```
void InstallBundleUtil::StartInstallBundleAsyncIOTask(FQueuedThreadPool * ThreadPool,TArray<TUniquePtr<FInstallBundleTask>> & Tasks,TUniqueFunction<void ()> WorkFunc,TUniqueFunction<void ()> OnComplete)
```

AST · строки 411–416

```
413 Объявляет — TUniquePtr<FInstallBundleTask> Task = MakeUnique<FInstallBundleTask>(MoveTemp(WorkFunc), MoveTemp(OnComplete));
414 Вызывает Task->StartBackgroundTask(ThreadPool)
415 Вызывает Tasks.Add(MoveTemp(Task))
```

<a id="sym-1442514"></a>

## InstallBundleUtil::FinishInstallBundleAsyncIOTasks

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 418 · function

```
void InstallBundleUtil::FinishInstallBundleAsyncIOTasks(TArray<TUniquePtr<FInstallBundleTask>> & Tasks)
```

AST · строки 418–439

```
420 Объявляет — TArray<TUniquePtr<FInstallBundleTask>> FinishedTasks;
421 Цикл — for (int32 i = 0; i < Tasks.Num();)
423   Объявляет — TUniquePtr<FInstallBundleTask>& Task = Tasks[i];
424   Вызывает check(Task)
425   Если (Task->IsDone())
427     Вызывает FinishedTasks.Add(MoveTemp(Task))
428     Вызывает Tasks.RemoveAtSwap(i, EAllowShrinking::No)
430   Иначе
432     Операция — ++i
435 Перебор — for (TUniquePtr<FInstallBundleTask>& Task : FinishedTasks)
437   Вызывает Task->GetTask().CallOnComplete()
```

<a id="sym-1442515"></a>

## InstallBundleUtil::CleanupInstallBundleAsyncIOTasks

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 441 · function

```
void InstallBundleUtil::CleanupInstallBundleAsyncIOTasks(TArray<TUniquePtr<FInstallBundleTask>> & Tasks)
```

AST · строки 441–451

```
443 Перебор — for (TUniquePtr<FInstallBundleTask>& Task : Tasks)
445   Вызывает check(Task)
446   Если (!Task->Cancel())
448     Вызывает Task->EnsureCompletion(false)
```

<a id="sym-1442516"></a>

## InstallBundleUtil::FContentRequestStatsMap::StatsBegin

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 453 · function

```
void InstallBundleUtil::FContentRequestStatsMap::StatsBegin(const FContentRequestStatsKey & Key)
```

AST · строки 453–462

```
455 Объявляет — FContentRequestStats& Stats = StatsMap.FindOrAdd(Key);
456 Если (false == ensureAlwaysMsgf(Stats.bOpen, TEXT("StatsBegin - Stat closed for %s"), *Key.GetBundleName().ToString()))
458   Записывает в Stats значение FContentRequestStats()
461 Записывает в Stats.StartTime значение FPlatformTime::Seconds()
```

<a id="sym-1442517"></a>

## InstallBundleUtil::FContentRequestStatsMap::StatsEnd

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 464 · function

```
void InstallBundleUtil::FContentRequestStatsMap::StatsEnd(const FContentRequestStatsKey & Key)
```

AST · строки 464–479

```
466 Объявляет — FContentRequestStats& Stats = StatsMap.FindOrAdd(Key);
468 Вызывает ensureAlwaysMsgf(Stats.bOpen && Stats.StartTime > 0, TEXT("StatsEnd - Stat closed for %s"), *Key.GetBundleName().ToString())
469 Если (Stats.bOpen)
471   Вызывает ensureAlwaysMsgf( Algo::AllOf(Stats.StateStats, [](const TPair<FString, FContentRequestStateStats>& Pair) { return !Pair.Value.bOpen; }), TEXT("StatsEnd - StateStat open for %s"), *Key.GetBundleName().ToString())
476   Записывает в Stats.EndTime значение FPlatformTime::Seconds()
477   Записывает в Stats.bOpen значение false
```

<a id="sym-1442518"></a>

## InstallBundleUtil::FContentRequestStatsMap::StatsEnd::__anon516b47700602

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 473 · function

```
InstallBundleUtil::FContentRequestStatsMap::StatsEnd::__anon516b47700602(const TPair<FString, FContentRequestStateStats>& Pair)
```

Лямбда AST · строки 473–473

```
473 Захват лямбды — []
473 Возвращает !Pair.Value.bOpen
```

<a id="sym-1442519"></a>

## InstallBundleUtil::FContentRequestStatsMap::StatsReset

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 481 · function

```
void InstallBundleUtil::FContentRequestStatsMap::StatsReset(const FContentRequestStatsKey & Key)
```

AST · строки 481–493

```
483 Если (FContentRequestStats* Stats = StatsMap.Find(Key))
485   Вызывает ensureAlwaysMsgf(!Stats->bOpen, TEXT("StatsReset - Stat open for %s"), *Key.GetBundleName().ToString())
486   Вызывает ensureAlwaysMsgf( Algo::AllOf(Stats->StateStats, [](const TPair<FString, FContentRequestStateStats>& Pair) { return !Pair.Value.bOpen; }), TEXT("StatsReset - StateStat open for %s"), *Key.GetBundleName().ToString())
491   Вызывает StatsMap.Remove(Key)
```

<a id="sym-1442520"></a>

## InstallBundleUtil::FContentRequestStatsMap::StatsReset::__anon516b47700702

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 488 · function

```
InstallBundleUtil::FContentRequestStatsMap::StatsReset::__anon516b47700702(const TPair<FString, FContentRequestStateStats>& Pair)
```

Лямбда AST · строки 488–488

```
488 Захват лямбды — []
488 Возвращает !Pair.Value.bOpen
```

<a id="sym-1442521"></a>

## InstallBundleUtil::FContentRequestStatsMap::StatsBegin

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 495 · function

```
void InstallBundleUtil::FContentRequestStatsMap::StatsBegin(const FContentRequestStatsKey & Key,const TCHAR * State)
```

AST · строки 495–511

```
497 Объявляет — FContentRequestStats& Stats = StatsMap.FindOrAdd(Key);
498 Если (false == ensureAlwaysMsgf(Stats.bOpen, TEXT("StatsBegin - Stat closed for %s - %s"), *Key.GetBundleName().ToString(), State))
500   Записывает в Stats значение FContentRequestStats()
501   Записывает в Stats.StartTime значение FPlatformTime::Seconds()
504 Объявляет — FContentRequestStateStats& StateStats = Stats.StateStats.FindOrAdd(State);
505 Если (false == ensureAlwaysMsgf(StateStats.bOpen, TEXT("StatsBegin - StateStat closed for %s - %s"), *Key.GetBundleName().ToString(), State))
507   Записывает в StateStats значение FContentRequestStateStats()
510 Записывает в StateStats.StartTime значение FPlatformTime::Seconds()
```

<a id="sym-1442522"></a>

## InstallBundleUtil::FContentRequestStatsMap::StatsEnd

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 513 · function

```
void InstallBundleUtil::FContentRequestStatsMap::StatsEnd(const FContentRequestStatsKey & Key,const TCHAR * State,uint64 DataSize)
```

AST · строки 513–529

```
515 Объявляет — FContentRequestStats& Stats = StatsMap.FindOrAdd(Key);
516 Если (false == ensureAlwaysMsgf(Stats.bOpen && Stats.StartTime > 0, TEXT("StatsEnd - Stat closed for %s - %s"), *Key.GetBundleName().ToString(), State))
518   Записывает в Stats значение FContentRequestStats()
519   Записывает в Stats.StartTime значение FPlatformTime::Seconds()
522 Объявляет — FContentRequestStateStats& StateStats = Stats.StateStats.FindOrAdd(State);
523 Если (ensureAlwaysMsgf(StateStats.bOpen && StateStats.StartTime > 0, TEXT("StatsEnd - StateStat closed for %s - %s"), *Key.GetBundleName().ToString(), State))
525   Записывает в StateStats.EndTime значение FPlatformTime::Seconds()
526   Записывает в StateStats.DataSize значение DataSize
527   Записывает в StateStats.bOpen значение false
```

<a id="sym-1442523"></a>

## InstallBundleUtil::PersistentStats::LexToString

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 533 · function

```
const FString & InstallBundleUtil::PersistentStats::LexToString(ETimingStatNames InType)
```

Границы Ctags · строки 533–582

```
535 Объявляет — static const FString TotalTime_Real("TotalTime_Real");
536 Объявляет — static const FString TotalTime_FG("TotalTime_FG");
537 Объявляет — static const FString TotalTime_BG("TotalTime_BG");
538 Объявляет — static const FString ChunkDBDownloadTime_Real("ChunkDBDownloadTime_Real");
539 Объявляет — static const FString ChunkDBDownloadTime_FG("ChunkDBDownloadTime_FG");
540 Объявляет — static const FString ChunkDBDownloadTime_BG("ChunkDBDownloadTime_BG");
541 Объявляет — static const FString InstallTime_Real("InstallTime_Real");
542 Объявляет — static const FString InstallTime_FG("InstallTime_FG");
543 Объявляет — static const FString InstallTime_BG("InstallTime_BG");
544 Объявляет — static const FString PSOTime_Real("PSOTime_Real");
545 Объявляет — static const FString PSOTime_FG("PSOTime_FG");
546 Объявляет — static const FString PSOTime_BG("PSOTime_BG");
548 Объявляет — static const FString Unknown("<Unknown PersistentStats::ETimingStatNames Value>");
550 Выбор ветви — switch (InType)
552   Ветка ETimingStatNames::TotalTime_Real
553     Возвращает TotalTime_Real
554   Ветка ETimingStatNames::TotalTime_FG
555     Возвращает TotalTime_FG
556   Ветка ETimingStatNames::TotalTime_BG
557     Возвращает TotalTime_BG
558   Ветка ETimingStatNames::ChunkDBDownloadTime_Real
559     Возвращает ChunkDBDownloadTime_Real
560   Ветка ETimingStatNames::ChunkDBDownloadTime_FG
561     Возвращает ChunkDBDownloadTime_FG
562   Ветка ETimingStatNames::ChunkDBDownloadTime_BG
563     Возвращает ChunkDBDownloadTime_BG
564   Ветка ETimingStatNames::InstallTime_Real
565     Возвращает InstallTime_Real
566   Ветка ETimingStatNames::InstallTime_FG
567     Возвращает InstallTime_FG
568   Ветка ETimingStatNames::InstallTime_BG
569     Возвращает InstallTime_BG
570   Ветка ETimingStatNames::PSOTime_Real
571     Возвращает PSOTime_Real
572   Ветка ETimingStatNames::PSOTime_FG
573     Возвращает PSOTime_FG
574   Ветка ETimingStatNames::PSOTime_BG
575     Возвращает PSOTime_BG
576   Ветка default
577     Выходит из ближайшего цикла или switch — break;
580 Вызывает ensureAlwaysMsgf(false, TEXT("Missing PersistentStats::ETimingStatNames LexToString entry! Missing Entry as Int: %d"), (int)(InType))
581 Возвращает Unknown
```

<a id="sym-1442524"></a>

## InstallBundleUtil::PersistentStats::LexToString

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 584 · function

```
const FString & InstallBundleUtil::PersistentStats::LexToString(ECountStatNames InType)
```

Границы Ctags · строки 584–606

```
586 Объявляет — static const FString NumResumedFromBackground("NumResumedFromBackground");
587 Объявляет — static const FString NumResumedFromLaunch("NumResumedFromLaunch");
588 Объявляет — static const FString NumBackgrounded("NumBackgrounded");
590 Объявляет — static const FString Unknown("<Unknown PersistentStats::ETimingStatNames Value>");
592 Выбор ветви — switch (InType)
594   Ветка ECountStatNames::NumResumedFromBackground
595     Возвращает NumResumedFromBackground
596   Ветка ECountStatNames::NumResumedFromLaunch
597     Возвращает NumResumedFromLaunch
598   Ветка ECountStatNames::NumBackgrounded
599     Возвращает NumBackgrounded
600   Ветка default
601     Выходит из ближайшего цикла или switch — break;
604 Вызывает ensureAlwaysMsgf(false, TEXT("Missing PersistentStats::ECountStatNames LexToString entry! Missing Entry as Int: %d"), (int)(InType))
605 Возвращает Unknown
```

<a id="sym-1442525"></a>

## InstallBundleUtil::PersistentStats::IsTimerReal

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 609 · function

```
bool InstallBundleUtil::PersistentStats::IsTimerReal(ETimingStatNames InTimerType)
```

AST · строки 609–637

```
611 Выбор ветви — switch (InTimerType)
614   Ветка ETimingStatNames::TotalTime_Real
615   Ветка ETimingStatNames::ChunkDBDownloadTime_Real
616   Ветка ETimingStatNames::InstallTime_Real
617   Ветка ETimingStatNames::PSOTime_Real
618     Возвращает true
621   Ветка ETimingStatNames::TotalTime_FG
622   Ветка ETimingStatNames::TotalTime_BG
623   Ветка ETimingStatNames::ChunkDBDownloadTime_FG
624   Ветка ETimingStatNames::ChunkDBDownloadTime_BG
625   Ветка ETimingStatNames::InstallTime_FG
626   Ветка ETimingStatNames::InstallTime_BG
627   Ветка ETimingStatNames::PSOTime_FG
628   Ветка ETimingStatNames::PSOTime_BG
629     Возвращает false
631   Ветка default
632     Выходит из ближайшего цикла или switch — break;
635 Вызывает ensureAlwaysMsgf(false, TEXT("Missing PersistentStats::ETimingStatNames IsTimerReal entry! Missing Entry:%s"), *LexToString(InTimerType))
636 Возвращает false
```

<a id="sym-1442526"></a>

## InstallBundleUtil::PersistentStats::IsTimerFG

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 639 · function

```
bool InstallBundleUtil::PersistentStats::IsTimerFG(ETimingStatNames InTimerType)
```

AST · строки 639–667

```
641 Выбор ветви — switch (InTimerType)
644   Ветка ETimingStatNames::TotalTime_FG
645   Ветка ETimingStatNames::ChunkDBDownloadTime_FG
646   Ветка ETimingStatNames::InstallTime_FG
647   Ветка ETimingStatNames::PSOTime_FG
648     Возвращает true
651   Ветка ETimingStatNames::TotalTime_Real
652   Ветка ETimingStatNames::TotalTime_BG
653   Ветка ETimingStatNames::ChunkDBDownloadTime_Real
654   Ветка ETimingStatNames::ChunkDBDownloadTime_BG
655   Ветка ETimingStatNames::InstallTime_Real
656   Ветка ETimingStatNames::InstallTime_BG
657   Ветка ETimingStatNames::PSOTime_Real
658   Ветка ETimingStatNames::PSOTime_BG
659     Возвращает false
661   Ветка default
662     Выходит из ближайшего цикла или switch — break;
665 Вызывает ensureAlwaysMsgf(false, TEXT("Missing PersistentStats::ETimingStatNames IsTimerFG entry! Missing Entry as Int: %s"), *LexToString(InTimerType))
666 Возвращает false
```

<a id="sym-1442527"></a>

## InstallBundleUtil::PersistentStats::IsTimerBG

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 669 · function

```
bool InstallBundleUtil::PersistentStats::IsTimerBG(ETimingStatNames InTimerType)
```

AST · строки 669–697

```
671 Выбор ветви — switch (InTimerType)
674   Ветка ETimingStatNames::TotalTime_BG
675   Ветка ETimingStatNames::ChunkDBDownloadTime_BG
676   Ветка ETimingStatNames::InstallTime_BG
677   Ветка ETimingStatNames::PSOTime_BG
678     Возвращает true
681   Ветка ETimingStatNames::TotalTime_Real
682   Ветка ETimingStatNames::TotalTime_FG
683   Ветка ETimingStatNames::ChunkDBDownloadTime_Real
684   Ветка ETimingStatNames::ChunkDBDownloadTime_FG
685   Ветка ETimingStatNames::InstallTime_Real
686   Ветка ETimingStatNames::InstallTime_FG
687   Ветка ETimingStatNames::PSOTime_Real
688   Ветка ETimingStatNames::PSOTime_FG
689     Возвращает false
691   Ветка default
692     Выходит из ближайшего цикла или switch — break;
695 Вызывает ensureAlwaysMsgf(false, TEXT("Missing PersistentStats::ETimingStatNames IsTimerBG entry! Missing Entry as Int: %s"), *LexToString(InTimerType))
696 Возвращает false
```

<a id="sym-1442528"></a>

## InstallBundleUtil::PersistentStats::GetAssociatedRealTimerName

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 699 · function

```
ETimingStatNames InstallBundleUtil::PersistentStats::GetAssociatedRealTimerName(ETimingStatNames InTimerType)
```

AST · строки 699–733

```
701 Выбор ветви — switch (InTimerType)
704   Ветка ETimingStatNames::TotalTime_Real
705   Ветка ETimingStatNames::TotalTime_FG
706   Ветка ETimingStatNames::TotalTime_BG
707     Возвращает ETimingStatNames::TotalTime_Real
710   Ветка ETimingStatNames::ChunkDBDownloadTime_Real
711   Ветка ETimingStatNames::ChunkDBDownloadTime_FG
712   Ветка ETimingStatNames::ChunkDBDownloadTime_BG
713     Возвращает ETimingStatNames::ChunkDBDownloadTime_Real
716   Ветка ETimingStatNames::InstallTime_Real
717   Ветка ETimingStatNames::InstallTime_FG
718   Ветка ETimingStatNames::InstallTime_BG
719     Возвращает ETimingStatNames::InstallTime_Real
722   Ветка ETimingStatNames::PSOTime_Real
723   Ветка ETimingStatNames::PSOTime_FG
724   Ветка ETimingStatNames::PSOTime_BG
725     Возвращает ETimingStatNames::PSOTime_Real
727   Ветка default
728     Выходит из ближайшего цикла или switch — break;
731 Вызывает ensureAlwaysMsgf(false, TEXT("Missing PersistentStats::ETimingStatNames GetAssociatedRealTimerName entry! Missing Entry as Int: %s"), *LexToString(InTimerType))
732 Возвращает ETimingStatNames::NumStatNames
```

<a id="sym-1442529"></a>

## InstallBundleUtil::PersistentStats::GetAssociatedFGTimerName

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 735 · function

```
ETimingStatNames InstallBundleUtil::PersistentStats::GetAssociatedFGTimerName(ETimingStatNames InTimerType)
```

AST · строки 735–769

```
737 Выбор ветви — switch (InTimerType)
740   Ветка ETimingStatNames::TotalTime_Real
741   Ветка ETimingStatNames::TotalTime_FG
742   Ветка ETimingStatNames::TotalTime_BG
743     Возвращает ETimingStatNames::TotalTime_FG
746   Ветка ETimingStatNames::ChunkDBDownloadTime_Real
747   Ветка ETimingStatNames::ChunkDBDownloadTime_FG
748   Ветка ETimingStatNames::ChunkDBDownloadTime_BG
749     Возвращает ETimingStatNames::ChunkDBDownloadTime_FG
752   Ветка ETimingStatNames::InstallTime_Real
753   Ветка ETimingStatNames::InstallTime_FG
754   Ветка ETimingStatNames::InstallTime_BG
755     Возвращает ETimingStatNames::InstallTime_FG
758   Ветка ETimingStatNames::PSOTime_Real
759   Ветка ETimingStatNames::PSOTime_FG
760   Ветка ETimingStatNames::PSOTime_BG
761     Возвращает ETimingStatNames::PSOTime_FG
763   Ветка default
764     Выходит из ближайшего цикла или switch — break;
767 Вызывает ensureAlwaysMsgf(false, TEXT("Missing PersistentStats::ETimingStatNames GetAssociatedFGTimerName entry! Missing Entry as Int: %s"), *LexToString(InTimerType))
768 Возвращает ETimingStatNames::NumStatNames
```

<a id="sym-1442530"></a>

## InstallBundleUtil::PersistentStats::GetAssociatedBGTimerName

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 771 · function

```
ETimingStatNames InstallBundleUtil::PersistentStats::GetAssociatedBGTimerName(ETimingStatNames InTimerType)
```

AST · строки 771–805

```
773 Выбор ветви — switch (InTimerType)
776   Ветка ETimingStatNames::TotalTime_Real
777   Ветка ETimingStatNames::TotalTime_FG
778   Ветка ETimingStatNames::TotalTime_BG
779     Возвращает ETimingStatNames::TotalTime_BG
782   Ветка ETimingStatNames::ChunkDBDownloadTime_Real
783   Ветка ETimingStatNames::ChunkDBDownloadTime_FG
784   Ветка ETimingStatNames::ChunkDBDownloadTime_BG
785     Возвращает ETimingStatNames::ChunkDBDownloadTime_BG
788   Ветка ETimingStatNames::InstallTime_Real
789   Ветка ETimingStatNames::InstallTime_FG
790   Ветка ETimingStatNames::InstallTime_BG
791     Возвращает ETimingStatNames::InstallTime_BG
794   Ветка ETimingStatNames::PSOTime_Real
795   Ветка ETimingStatNames::PSOTime_FG
796   Ветка ETimingStatNames::PSOTime_BG
797     Возвращает ETimingStatNames::PSOTime_BG
799   Ветка default
800     Выходит из ближайшего цикла или switch — break;
803 Вызывает ensureAlwaysMsgf(false, TEXT("Missing PersistentStats::ETimingStatNames GetAssociatedBGTimerName entry! Missing Entry as Int: %s"), *LexToString(InTimerType))
804 Возвращает ETimingStatNames::NumStatNames
```

<a id="sym-1442531"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::LoadStatsFromDisk

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 807 · function

```
bool InstallBundleUtil::PersistentStats::FPersistentStatsBase::LoadStatsFromDisk()
```

AST · строки 807–831

```
809 Если (!bHasLoadedFromDisk)
811   Объявляет — FString JSONStringOnDisk;
812   Если (FPaths::FileExists(GetFullPathForStatFile()))
814     Вызывает FFileHelper::LoadFileToString(JSONStringOnDisk, *GetFullPathForStatFile())
817   Если (!JSONStringOnDisk.IsEmpty())
819     Записывает в bHasLoadedFromDisk значение FromJson(JSONStringOnDisk)
821     Если (bHasLoadedFromDisk)
823       Вызывает OnLoadingDataFromDisk()
826     Возвращает bHasLoadedFromDisk
830 Возвращает false
```

<a id="sym-1442532"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::SaveStatsToDisk

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 833 · function

```
bool InstallBundleUtil::PersistentStats::FPersistentStatsBase::SaveStatsToDisk()
```

AST · строки 833–837

```
835 Записывает в bIsDirty значение false
836 Возвращает FFileHelper::SaveStringToFile(ToJson(), *GetFullPathForStatFile())
```

<a id="sym-1442533"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::ResetStats

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 839 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::ResetStats(const FString & NewAnalyticsSessionID)
```

AST · строки 839–846

```
841 Вызывает TimingStatsMap.Reset()
842 Вызывает CountStatMap.Reset()
843 Записывает в AnalyticsSessionID значение NewAnalyticsSessionID
845 Записывает в bIsDirty значение true
```

<a id="sym-1442534"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::HasTimingStat

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 848 · function

```
bool InstallBundleUtil::PersistentStats::FPersistentStatsBase::HasTimingStat(ETimingStatNames StatToCheck) const
```

AST · строки 848–852

```
850 Объявляет — const FPersistentTimerData* FoundStat = TimingStatsMap.Find(LexToString(StatToCheck));
851 Возвращает (nullptr != FoundStat)
```

<a id="sym-1442535"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::HasCountStat

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 854 · function

```
bool InstallBundleUtil::PersistentStats::FPersistentStatsBase::HasCountStat(ECountStatNames StatToCheck) const
```

AST · строки 854–858

```
856 Объявляет — const int* FoundStat = CountStatMap.Find(LexToString(StatToCheck));
857 Возвращает (nullptr != FoundStat)
```

<a id="sym-1442536"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::GetTimingStatData

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 860 · function

```
const FPersistentTimerData * InstallBundleUtil::PersistentStats::FPersistentStatsBase::GetTimingStatData(ETimingStatNames StatToGet) const
```

AST · строки 860–863

```
862 Возвращает TimingStatsMap.Find(LexToString(StatToGet))
```

<a id="sym-1442537"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::GetCountStatData

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 865 · function

```
const int * InstallBundleUtil::PersistentStats::FPersistentStatsBase::GetCountStatData(ECountStatNames StatToGet) const
```

AST · строки 865–868

```
867 Возвращает CountStatMap.Find(LexToString(StatToGet))
```

<a id="sym-1442538"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::IncrementCountStat

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 870 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::IncrementCountStat(PersistentStats::ECountStatNames StatToUpdate)
```

AST · строки 870–876

```
872 Объявляет — int& StatCount = CountStatMap.FindOrAdd(LexToString(StatToUpdate));
873 Операция — ++StatCount
875 Записывает в bIsDirty значение true
```

<a id="sym-1442539"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::IsTimingStatStarted

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 878 · function

```
bool InstallBundleUtil::PersistentStats::FPersistentStatsBase::IsTimingStatStarted(PersistentStats::ETimingStatNames StatToUpdate) const
```

AST · строки 878–892

```
880 Объявляет — bool HasStarted = false;
882 Если (HasTimingStat(StatToUpdate))
884   Объявляет — const FPersistentTimerData* FoundStat = GetTimingStatData(StatToUpdate);
885   Если (ensureAlwaysMsgf((nullptr != FoundStat), TEXT("Missing FInstallBundlePersistentTimingData but returned true from HasTimingStat For Stat:%s!"), *LexToString(StatToUpdate)))
887     Записывает в HasStarted значение (FoundStat->LastUpdateTime != 0.)
891 Возвращает HasStarted
```

<a id="sym-1442540"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::StartTimingStat

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 894 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::StartTimingStat(PersistentStats::ETimingStatNames StatToUpdate)
```

AST · строки 894–908

```
896 Если (!IsTimingStatStarted(StatToUpdate))
898   Объявляет — FPersistentTimerData& FoundStat = TimingStatsMap.FindOrAdd(LexToString(StatToUpdate));
899   Записывает в FoundStat.LastUpdateTime значение FPlatformTime::Seconds()
903 Иначе
905   Вызывает UpdateTimingStat(StatToUpdate)
907 Записывает в bIsDirty значение true
```

<a id="sym-1442541"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::StopTimingStat

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 910 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::StopTimingStat(PersistentStats::ETimingStatNames StatToUpdate,bool UpdateTimerOnStop)
```

AST · строки 910–922

```
913 Если (UpdateTimerOnStop && IsTimingStatStarted(StatToUpdate))
915   Вызывает UpdateTimingStat(StatToUpdate)
918 Объявляет — FPersistentTimerData& FoundStat = TimingStatsMap.FindOrAdd(LexToString(StatToUpdate));
919 Записывает в FoundStat.LastUpdateTime значение 0.
921 Записывает в bIsDirty значение true
```

<a id="sym-1442542"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::UpdateTimingStat

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 924 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::UpdateTimingStat(PersistentStats::ETimingStatNames StatToUpdate)
```

AST · строки 924–941

```
926 Если (ensureAlwaysMsgf(IsTimingStatStarted(StatToUpdate), TEXT("Calling UpdateTimingStat on a stat that hasn't been started! %s"), *LexToString(StatToUpdate)))
928   Объявляет — FPersistentTimerData& FoundStat = TimingStatsMap.FindOrAdd(LexToString(StatToUpdate));
930   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
931   Объявляет — const double TimeSinceUpdate = CurrentTime - FoundStat.LastUpdateTime;
933   Если (ensureAlwaysMsgf((TimeSinceUpdate > 0.f), TEXT("Logic Error! Invalid saved LastUpdateTime for Stat %s!"), *LexToString(StatToUpdate)))
935     Обновляет FoundStat.CurrentValue операцией += с TimeSinceUpdate
938   Записывает в FoundStat.LastUpdateTime значение CurrentTime
939   Записывает в bIsDirty значение true
```

<a id="sym-1442543"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::UpdateAllActiveTimers

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 943 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::UpdateAllActiveTimers()
```

AST · строки 943–953

```
945 Цикл — for (uint8 TimingStatNameIndex = 0; TimingStatNameIndex < (uint8)PersistentStats::ETimingStatNames::NumStatNames; ++TimingStatNameIndex)
947   Объявляет — PersistentStats::ETimingStatNames EnumForIndex = (PersistentStats::ETimingStatNames)TimingStatNameIndex;
948   Если (IsTimingStatStarted(EnumForIndex))
950     Вызывает UpdateTimingStat(EnumForIndex)
```

<a id="sym-1442544"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::StopAllActiveTimers

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 955 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::StopAllActiveTimers()
```

AST · строки 955–965

```
957 Цикл — for (uint8 TimingStatIndex = 0; TimingStatIndex < static_cast<uint8>(ETimingStatNames::NumStatNames); ++TimingStatIndex)
959   Объявляет — ETimingStatNames TimingStatAsEnum = static_cast<ETimingStatNames>(TimingStatIndex);
960   Если (IsTimingStatStarted(TimingStatAsEnum))
962     Вызывает StopTimingStat(TimingStatAsEnum)
```

<a id="sym-1442545"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::StatsBegin

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 967 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::StatsBegin(const FString & ExpectedAnalyticsID,bool bForceResetData)
```

AST · строки 967–982

```
969 Записывает в bIsActive значение true
971 Вызывает LoadStatsFromDisk()
974 Если (bForceResetData || !AnalyticsSessionID.Equals(ExpectedAnalyticsID))
976   Вызывает ResetStats(ExpectedAnalyticsID)
981 Вызывает SaveStatsToDisk()
```

<a id="sym-1442546"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::StatsEnd

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 984 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::StatsEnd(bool bStopAllActiveTimers)
```

AST · строки 984–996

```
986 Записывает в bIsActive значение false
988 Если (bStopAllActiveTimers)
990   Вызывает StopAllActiveTimers()
995 Вызывает SaveStatsToDisk()
```

<a id="sym-1442547"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::OnLoadingDataFromDisk

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 998 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::OnLoadingDataFromDisk()
```

Передаёт управление HandleTimerStatsAfterDataLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 998–1001

```
1000 Вызывает HandleTimerStatsAfterDataLoad()
```

<a id="sym-1442548"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::HandleTimerStatsAfterDataLoad

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1003 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::HandleTimerStatsAfterDataLoad()
```

AST · строки 1003–1081

```
1014 Если (IsTimingStatStarted(ETimingStatNames::TotalTime_Real))
1016   Вызывает UpdateTimingStat(ETimingStatNames::TotalTime_Real)
1019 Если (IsTimingStatStarted(ETimingStatNames::ChunkDBDownloadTime_Real))
1021   Вызывает UpdateTimingStat(ETimingStatNames::ChunkDBDownloadTime_Real)
1024 Если (IsTimingStatStarted(ETimingStatNames::InstallTime_Real))
1026   Вызывает UpdateTimingStat(ETimingStatNames::InstallTime_Real)
1029 Если (IsTimingStatStarted(ETimingStatNames::PSOTime_Real))
1031   Вызывает UpdateTimingStat(ETimingStatNames::PSOTime_Real)
1038 Если (IsTimingStatStarted(ETimingStatNames::TotalTime_FG))
1040   Вызывает StopTimingStat(ETimingStatNames::TotalTime_FG, false)
1043 Если (IsTimingStatStarted(ETimingStatNames::ChunkDBDownloadTime_FG))
1045   Вызывает StopTimingStat(ETimingStatNames::ChunkDBDownloadTime_FG, false)
1048 Если (IsTimingStatStarted(ETimingStatNames::InstallTime_FG))
1050   Вызывает StopTimingStat(ETimingStatNames::InstallTime_FG, false)
1053 Если (IsTimingStatStarted(ETimingStatNames::PSOTime_FG))
1055   Вызывает StopTimingStat(ETimingStatNames::PSOTime_FG, false)
1062 Если (IsTimingStatStarted(ETimingStatNames::TotalTime_BG))
1064   Вызывает StopTimingStat(ETimingStatNames::TotalTime_BG, true)
1067 Если (IsTimingStatStarted(ETimingStatNames::ChunkDBDownloadTime_BG))
1069   Вызывает StopTimingStat(ETimingStatNames::ChunkDBDownloadTime_BG, true)
1072 Если (IsTimingStatStarted(ETimingStatNames::InstallTime_BG))
1074   Вызывает StopTimingStat(ETimingStatNames::InstallTime_BG, true)
1077 Если (IsTimingStatStarted(ETimingStatNames::PSOTime_BG))
1079   Вызывает StopTimingStat(ETimingStatNames::PSOTime_BG, true)
```

<a id="sym-1442549"></a>

## InstallBundleUtil::PersistentStats::FSessionPersistentStats::AddRequiredBundles

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1083 · function

```
void InstallBundleUtil::PersistentStats::FSessionPersistentStats::AddRequiredBundles(const TArray<FString> & RequiredBundlesToAdd)
```

AST · строки 1083–1091

```
1085 Перебор — for (const FString& BundleName : RequiredBundlesToAdd)
1087   Вызывает RequiredBundles.AddUnique(BundleName)
1090 Записывает в bIsDirty значение true
```

<a id="sym-1442550"></a>

## InstallBundleUtil::PersistentStats::FSessionPersistentStats::AddRequiredBundles

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1093 · function

```
void InstallBundleUtil::PersistentStats::FSessionPersistentStats::AddRequiredBundles(const TArray<FName> & RequiredBundlesToAdd)
```

AST · строки 1093–1100

```
1095 Перебор — for (FName BundleName : RequiredBundlesToAdd)
1097   Вызывает RequiredBundles.AddUnique(BundleName.ToString())
1099 Записывает в bIsDirty значение true
```

<a id="sym-1442551"></a>

## InstallBundleUtil::PersistentStats::FSessionPersistentStats::GetRequiredBundles

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1102 · function

```
void InstallBundleUtil::PersistentStats::FSessionPersistentStats::GetRequiredBundles(TArray<FString> & OutRequiredBundles) const
```

AST · строки 1102–1109

```
1104 Вызывает OutRequiredBundles.Empty()
1105 Перебор — for (const FString& BundleName : RequiredBundles)
1107   Вызывает OutRequiredBundles.Add(BundleName)
```

<a id="sym-1442552"></a>

## InstallBundleUtil::PersistentStats::FSessionPersistentStats::ResetRequiredBundles

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1111 · function

```
void InstallBundleUtil::PersistentStats::FSessionPersistentStats::ResetRequiredBundles(const TArray<FString> & NewRequiredBundles)
```

AST · строки 1111–1116

```
1113 Вызывает RequiredBundles.Empty()
1114 Вызывает AddRequiredBundles(NewRequiredBundles)
1115 Записывает в bIsDirty значение true
```

<a id="sym-1442553"></a>

## InstallBundleUtil::PersistentStats::FBundlePersistentStats::GetFullPathForStatFile

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1118 · function

```
const FString InstallBundleUtil::PersistentStats::FBundlePersistentStats::GetFullPathForStatFile() const
```

AST · строки 1118–1121

```
1120 Возвращает FPaths::Combine(FPlatformMisc::GamePersistentDownloadDir(), TEXT("PersistentStats"), TEXT("BundleStats"), (BundleName + TEXT(".json")))
```

<a id="sym-1442554"></a>

## InstallBundleUtil::PersistentStats::FSessionPersistentStats::GetFullPathForStatFile

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1123 · function

```
const FString InstallBundleUtil::PersistentStats::FSessionPersistentStats::GetFullPathForStatFile() const
```

AST · строки 1123–1126

```
1125 Возвращает FPaths::Combine(FPlatformMisc::GamePersistentDownloadDir(), TEXT("PersistentStats"), TEXT("SessionStats"), (SessionName + TEXT(".json")))
```

<a id="sym-1442555"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::FPersistentStatContainerBase

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1128 · function

```
InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::FPersistentStatContainerBase()
```

AST · строки 1128–1143

```
1129 Инициализирует — : PerBundlePersistentStatMap() , SessionPersistentStatMap() , TickHandle() , OnApp_EnteringForegroundHandle() , OnApp_EnteringBackgroundHandle() , TimerAutoUpdateTimeRemaining(10.0f) , TimerDirtyStatUpdateTimeRemaining(10.0f) , bShouldAutoUpdateTimersInTick(true) , TimerAutoUpdateRate(10.0f) , bShouldSaveDirtyStatsOnTick(true) , DirtyStatSaveToDiskRate(5.f) , bShouldAutoHandleFGBGStats(true)
1142 Вызывает InitializeBase()
```

<a id="sym-1442556"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::~FPersistentStatContainerBase

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1145 · function

```
InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::~FPersistentStatContainerBase()
```

Передаёт управление ShutdownBase без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1145–1148

```
1147 Вызывает ShutdownBase()
```

<a id="sym-1442557"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::InitializeBase

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1150 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::InitializeBase()
```

AST · строки 1150–1188

```
1154 Вызывает GConfig->GetBool(TEXT("InstallBundleManager.PersistentStatSettings"), TEXT("bShouldAutoUpdateTimersInTick"), bShouldAutoUpdateTimersInTick, GEngineIni)
1155 Вызывает GConfig->GetFloat(TEXT("InstallBundleManager.PersistentStatSettings"), TEXT("TimerAutoUpdateRate"), TimerAutoUpdateRate, GEngineIni)
1157 Вызывает GConfig->GetBool(TEXT("InstallBundleManager.PersistentStatSettings"), TEXT("bShouldSaveDirtyStatsOnTick"), bShouldSaveDirtyStatsOnTick, GEngineIni)
1158 Вызывает GConfig->GetFloat(TEXT("InstallBundleManager.PersistentStatSettings"), TEXT("DirtyStatSaveToDiskRate"), DirtyStatSaveToDiskRate, GEngineIni)
1160 Вызывает GConfig->GetBool(TEXT("InstallBundleManager.PersistentStatSettings"), TEXT("bShouldAutoHandleFGBGStats"), bShouldAutoHandleFGBGStats, GEngineIni)
1163 Вызывает ResetTimerUpdate()
1164 Вызывает ResetDirtyStatUpdate()
1170 Если ((bShouldAutoUpdateTimersInTick || bShouldSaveDirtyStatsOnTick) && !TickHandle.IsValid())
1172   Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FPersistentStatContainerBase::Tick))
1176 Если (bShouldAutoHandleFGBGStats)
1178   Если (!OnApp_EnteringForegroundHandle.IsValid())
1180     Записывает в OnApp_EnteringForegroundHandle значение FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddRaw(this, &FPersistentStatContainerBase::OnApp_EnteringForeground)
1182   Если (!OnApp_EnteringBackgroundHandle.IsValid())
1184     Записывает в OnApp_EnteringBackgroundHandle значение FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddRaw(this, &FPersistentStatContainerBase::OnApp_EnteringBackground)
```

<a id="sym-1442558"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::ShutdownBase

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1190 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::ShutdownBase()
```

AST · строки 1190–1208

```
1192 Если (TickHandle.IsValid())
1194   Вызывает FTSTicker::RemoveTicker(TickHandle)
1195   Вызывает TickHandle.Reset()
1198 Если (OnApp_EnteringForegroundHandle.IsValid())
1200   Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.Remove(OnApp_EnteringForegroundHandle)
1201   Вызывает OnApp_EnteringForegroundHandle.Reset()
1203 Если (OnApp_EnteringBackgroundHandle.IsValid())
1205   Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.Remove(OnApp_EnteringBackgroundHandle)
1206   Вызывает OnApp_EnteringBackgroundHandle.Reset()
```

<a id="sym-1442559"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::Tick

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1210 · function

```
bool InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::Tick(float dt)
```

AST · строки 1210–1237

```
1212 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FPersistentStatContainerBase_Tick)
1213 Если (bShouldAutoUpdateTimersInTick)
1216   Обновляет TimerAutoUpdateTimeRemaining операцией -= с dt
1217   Если (TimerAutoUpdateTimeRemaining < 0.0f)
1219     Вызывает ResetTimerUpdate()
1220     Вызывает UpdateAllBundlesActiveTimers()
1221     Вызывает UpdateAllSessionActiveTimers()
1225 Если (bShouldSaveDirtyStatsOnTick)
1227   Обновляет TimerDirtyStatUpdateTimeRemaining операцией -= с dt
1228   Если (TimerDirtyStatUpdateTimeRemaining < 0.0f)
1230     Вызывает ResetDirtyStatUpdate()
1231     Вызывает SaveAllDirtyStatsToDisk()
1236 Возвращает true
```

<a id="sym-1442560"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnTimerStartedForStat

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1239 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnTimerStartedForStat(FPersistentStatsBase & BundleStatForTimer,ETimingStatNames TimerStarted)
```

AST · строки 1239–1253

```
1242 Если (bShouldAutoHandleFGBGStats && IsTimerReal(TimerStarted))
1244   Вызывает BundleStatForTimer.StartTimingStat(GetAssociatedFGTimerName(TimerStarted))
1247   Объявляет — const ETimingStatNames BGTimingStat = GetAssociatedBGTimerName(TimerStarted);
1248   Если (BundleStatForTimer.IsTimingStatStarted(BGTimingStat))
1250     Вызывает BundleStatForTimer.StopTimingStat(BGTimingStat, true)
```

<a id="sym-1442561"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnTimerStoppedForStat

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1255 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnTimerStoppedForStat(FPersistentStatsBase & BundleStatForTimer,ETimingStatNames TimerStarted)
```

AST · строки 1255–1263

```
1258 Если (bShouldAutoHandleFGBGStats && IsTimerReal(TimerStarted))
1260   Вызывает BundleStatForTimer.StopTimingStat(GetAssociatedFGTimerName(TimerStarted))
1261   Вызывает BundleStatForTimer.StopTimingStat(GetAssociatedBGTimerName(TimerStarted))
```

<a id="sym-1442562"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::ResetTimerUpdate

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1265 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::ResetTimerUpdate()
```

Выполняет присваивание TimerAutoUpdateTimeRemaining из TimerAutoUpdateRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1265–1268

```
1267 Записывает в TimerAutoUpdateTimeRemaining значение TimerAutoUpdateRate
```

<a id="sym-1442563"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::ResetDirtyStatUpdate

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1270 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::ResetDirtyStatUpdate()
```

Выполняет присваивание TimerDirtyStatUpdateTimeRemaining из DirtyStatSaveToDiskRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1270–1273

```
1272 Записывает в TimerDirtyStatUpdateTimeRemaining значение DirtyStatSaveToDiskRate
```

<a id="sym-1442564"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::SaveAllDirtyStatsToDisk

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1275 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::SaveAllDirtyStatsToDisk()
```

AST · строки 1275–1300

```
1277 Объявляет — TArray<FName> AllBundleStatNames;
1278 Вызывает PerBundlePersistentStatMap.GetKeys(AllBundleStatNames)
1279 Перебор — for (FName& BundleName : AllBundleStatNames)
1281   Объявляет — FBundlePersistentStats* BundleStats = PerBundlePersistentStatMap.Find(BundleName);
1282   Вызывает check(BundleStats)
1283   Если (BundleStats->IsDirty())
1285     Вызывает BundleStats->SaveStatsToDisk()
1289 Объявляет — TArray<FString> AllSessionStatNames;
1290 Вызывает SessionPersistentStatMap.GetKeys(AllSessionStatNames)
1291 Перебор — for (const FString& SessionName : AllSessionStatNames)
1293   Объявляет — FSessionPersistentStats* SessionStats = SessionPersistentStatMap.Find(SessionName);
1294   Вызывает check(SessionStats)
1295   Если (SessionStats->IsDirty())
1297     Вызывает SessionStats->SaveStatsToDisk()
```

<a id="sym-1442565"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::RemoveSessionStats

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1302 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::RemoveSessionStats(const FString & SessionName)
```

Передаёт управление SessionPersistentStatMap.Remove с аргументами SessionName. Сам вызов записан как отдельная инструкция.

AST · строки 1302–1305

```
1304 Вызывает SessionPersistentStatMap.Remove(SessionName)
```

<a id="sym-1442566"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::RemoveBundleStats

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1307 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::RemoveBundleStats(FName BundleName)
```

Передаёт управление PerBundlePersistentStatMap.Remove с аргументами BundleName. Сам вызов записан как отдельная инструкция.

AST · строки 1307–1310

```
1309 Вызывает PerBundlePersistentStatMap.Remove(BundleName)
```

<a id="sym-1442567"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StartBundlePersistentStatTracking

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1312 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StartBundlePersistentStatTracking(FName BundleName,const FString & ExpectedAnalyticsID,bool bForceResetStatData)
```

AST · строки 1312–1319

```
1315 Объявляет — const FString ExpectedAnalyticsToUse = ExpectedAnalyticsID.IsEmpty() ? FPersistentStatsBase::GetBaseExpectedAnalyticsID() : ExpectedAnalyticsID;
1317 Объявляет — FBundlePersistentStats& FoundBundleStats = PerBundlePersistentStatMap.FindOrAdd(BundleName, FBundlePersistentStats(BundleName));
1318 Вызывает FoundBundleStats.StatsBegin(ExpectedAnalyticsToUse, bForceResetStatData)
```

<a id="sym-1442568"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StartSessionPersistentStatTracking

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1321 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StartSessionPersistentStatTracking(const FString & SessionName,const TArray<FName> & RequiredBundles,const FString & ExpectedAnalyticsID,bool bForceResetStatData)
```

AST · строки 1321–1334

```
1324 Объявляет — const FString ExpectedAnalyticsToUse = ExpectedAnalyticsID.IsEmpty() ? FPersistentStatsBase::GetBaseExpectedAnalyticsID() : ExpectedAnalyticsID;
1326 Объявляет — FSessionPersistentStats& FoundSessionStats = SessionPersistentStatMap.FindOrAdd(SessionName, FSessionPersistentStats(SessionName));
1327 Вызывает FoundSessionStats.StatsBegin(ExpectedAnalyticsToUse, bForceResetStatData)
1330 Вызывает FoundSessionStats.AddRequiredBundles(RequiredBundles)
1333 Вызывает LoadRequiredBundleDataFromDiskForSession(SessionName)
```

<a id="sym-1442569"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StopBundlePersistentStatTracking

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1336 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StopBundlePersistentStatTracking(FName BundleName,bool bStopAllActiveTimers)
```

AST · строки 1336–1343

```
1338 Объявляет — FBundlePersistentStats* FoundBundleStats = PerBundlePersistentStatMap.Find(BundleName);
1339 Если (nullptr != FoundBundleStats)
1341   Вызывает FoundBundleStats->StatsEnd(bStopAllActiveTimers)
```

<a id="sym-1442570"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StopSessionPersistentStatTracking

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1345 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StopSessionPersistentStatTracking(const FString & SessionName,bool bStopAllActiveTimers)
```

AST · строки 1345–1352

```
1347 Объявляет — FSessionPersistentStats* FoundSessionStats = SessionPersistentStatMap.Find(SessionName);
1348 Если (nullptr != FoundSessionStats)
1350   Вызывает FoundSessionStats->StatsEnd(bStopAllActiveTimers)
```

<a id="sym-1442571"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::LoadRequiredBundleDataFromDiskForSession

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1354 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::LoadRequiredBundleDataFromDiskForSession(const FString & SessionName)
```

AST · строки 1354–1377

```
1356 Объявляет — FSessionPersistentStats* FoundSessionStats = SessionPersistentStatMap.Find(SessionName);
1357 Если (nullptr != FoundSessionStats)
1359   Объявляет — TArray<FString> RequiredBundles;
1360   Вызывает FoundSessionStats->GetRequiredBundles(RequiredBundles)
1362   Перебор — for (const FString& Bundle : RequiredBundles)
1364     Объявляет — FBundlePersistentStats* FoundBundleStats = PerBundlePersistentStatMap.Find(*Bundle);
1365     Если (nullptr == FoundBundleStats)
1367       Объявляет — FBundlePersistentStats NewBundleStats = FBundlePersistentStats(*Bundle);
1368       Вызывает NewBundleStats.LoadStatsFromDisk()
1369       Вызывает PerBundlePersistentStatMap.Emplace(*Bundle, MoveTemp(NewBundleStats))
1371     Иначе
1373       Вызывает FoundBundleStats->LoadStatsFromDisk()
```

<a id="sym-1442572"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StartBundlePersistentStatTimer

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1379 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StartBundlePersistentStatTimer(FName BundleName,ETimingStatNames TimerToStart)
```

AST · строки 1379–1387

```
1381 Объявляет — FBundlePersistentStats& FoundBundleStats = PerBundlePersistentStatMap.FindOrAdd(BundleName, FBundlePersistentStats(BundleName));
1382 Вызывает FoundBundleStats.StartTimingStat(TimerToStart)
1384 Вызывает ensureAlwaysMsgf(FoundBundleStats.IsActive(), TEXT("Invalid attempt to start %s on bundle %s that hasn't yet had StartBundlePersistentStatTracking called on it! Should always start tracking before using persistent stats!"), *LexToString(TimerToStart), *(BundleName.ToString()))
1386 Вызывает OnTimerStartedForStat(FoundBundleStats, TimerToStart)
```

<a id="sym-1442573"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StartSessionPersistentStatTimer

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1389 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StartSessionPersistentStatTimer(const FString & SessionName,ETimingStatNames TimerToStart)
```

AST · строки 1389–1397

```
1391 Объявляет — FSessionPersistentStats& FoundSessionStats = SessionPersistentStatMap.FindOrAdd(SessionName, FSessionPersistentStats(SessionName));
1392 Вызывает FoundSessionStats.StartTimingStat(TimerToStart)
1394 Вызывает ensureAlwaysMsgf(FoundSessionStats.IsActive(), TEXT("Invalid attempt to start %s on session %s that hasn't yet had StartBundlePersistentStatTracking called on it! Should always start tracking before using persistent stats!"), *LexToString(TimerToStart), *SessionName)
1396 Вызывает OnTimerStartedForStat(FoundSessionStats, TimerToStart)
```

<a id="sym-1442574"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StopBundlePersistentStatTimer

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1399 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StopBundlePersistentStatTimer(FName BundleName,ETimingStatNames TimerToStop)
```

AST · строки 1399–1405

```
1401 Объявляет — FBundlePersistentStats& FoundBundleStats = PerBundlePersistentStatMap.FindOrAdd(BundleName, FBundlePersistentStats(BundleName));
1402 Вызывает FoundBundleStats.StopTimingStat(TimerToStop)
1404 Вызывает OnTimerStoppedForStat(FoundBundleStats, TimerToStop)
```

<a id="sym-1442575"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StopSessionPersistentStatTimer

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1407 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StopSessionPersistentStatTimer(const FString & SessionName,ETimingStatNames TimerToStop)
```

AST · строки 1407–1413

```
1409 Объявляет — FSessionPersistentStats& FoundSessionStats = SessionPersistentStatMap.FindOrAdd(SessionName, FSessionPersistentStats(SessionName));
1410 Вызывает FoundSessionStats.StopTimingStat(TimerToStop)
1412 Вызывает OnTimerStoppedForStat(FoundSessionStats, TimerToStop)
```

<a id="sym-1442576"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateBundlePersistentStatTimer

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1415 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateBundlePersistentStatTimer(FName BundleName,ETimingStatNames TimerToUpdate)
```

AST · строки 1415–1419

```
1417 Объявляет — FBundlePersistentStats& FoundBundleStats = PerBundlePersistentStatMap.FindOrAdd(BundleName, FBundlePersistentStats(BundleName));
1418 Вызывает FoundBundleStats.UpdateTimingStat(TimerToUpdate)
```

<a id="sym-1442577"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateSessionPersistentStatTimer

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1421 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateSessionPersistentStatTimer(const FString & SessionName,ETimingStatNames TimerToUpdate)
```

AST · строки 1421–1425

```
1423 Объявляет — FSessionPersistentStats& FoundSessionStats = SessionPersistentStatMap.FindOrAdd(SessionName, FSessionPersistentStats(SessionName));
1424 Вызывает FoundSessionStats.UpdateTimingStat(TimerToUpdate)
```

<a id="sym-1442578"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::IncrementBundlePersistentCounter

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1427 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::IncrementBundlePersistentCounter(FName BundleName,ECountStatNames CounterToUpdate)
```

AST · строки 1427–1433

```
1429 Объявляет — FBundlePersistentStats& FoundBundleStats = PerBundlePersistentStatMap.FindOrAdd(BundleName, FBundlePersistentStats(BundleName));
1430 Вызывает FoundBundleStats.IncrementCountStat(CounterToUpdate)
1432 Вызывает ensureAlwaysMsgf(FoundBundleStats.IsActive(), TEXT("Invalid attempt to increment %s on bundle %s that hasn't yet had StartBundlePersistentStatTracking called on it! Should always start tracking before using persistent stats!"), *LexToString(CounterToUpdate), *(BundleName.ToString()))
```

<a id="sym-1442579"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::IncrementSessionPersistentCounter

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1435 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::IncrementSessionPersistentCounter(const FString & SessionName,ECountStatNames CounterToUpdate)
```

AST · строки 1435–1441

```
1437 Объявляет — FSessionPersistentStats& FoundSessionStats = SessionPersistentStatMap.FindOrAdd(SessionName, FSessionPersistentStats(SessionName));
1438 Вызывает FoundSessionStats.IncrementCountStat(CounterToUpdate)
1440 Вызывает ensureAlwaysMsgf(FoundSessionStats.IsActive(), TEXT("Invalid attempt to increment %s on session %s that hasn't yet had StartBundlePersistentStatTracking called on it! Should always start tracking before using persistent stats!"), *LexToString(CounterToUpdate), *SessionName)
```

<a id="sym-1442580"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnApp_EnteringBackground

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1443 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnApp_EnteringBackground()
```

AST · строки 1443–1448

```
1445 Вызывает SCOPED_ENTER_BACKGROUND_EVENT(STAT_InstallBundle_OnApp_EnteringBackground)
1446 Вызывает OnBackground_HandleBundleStats()
1447 Вызывает OnBackground_HandleSessionStats()
```

<a id="sym-1442581"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnApp_EnteringForeground

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1450 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnApp_EnteringForeground()
```

AST · строки 1450–1454

```
1452 Вызывает OnForeground_HandleBundleStats()
1453 Вызывает OnForeground_HandleSessionStats()
```

<a id="sym-1442582"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnBackground_HandleBundleStats

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1456 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnBackground_HandleBundleStats()
```

AST · строки 1456–1466

```
1458 Перебор — for (TPair<FName, FBundlePersistentStats>& BundlePair : PerBundlePersistentStatMap)
1461   Если (BundlePair.Value.IsActive())
1463     Вызывает UpdateStatsForBackground(BundlePair.Value)
```

<a id="sym-1442583"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnForeground_HandleBundleStats

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1468 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnForeground_HandleBundleStats()
```

AST · строки 1468–1478

```
1470 Перебор — for (TPair<FName, FBundlePersistentStats>& BundlePair : PerBundlePersistentStatMap)
1473   Если (BundlePair.Value.IsActive())
1475     Вызывает UpdateStatsForForeground(BundlePair.Value)
```

<a id="sym-1442584"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnBackground_HandleSessionStats

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1480 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnBackground_HandleSessionStats()
```

AST · строки 1480–1490

```
1482 Перебор — for (TPair<FString, FSessionPersistentStats>& SessionPair : SessionPersistentStatMap)
1485   Если (SessionPair.Value.IsActive())
1487     Вызывает UpdateStatsForBackground(SessionPair.Value)
```

<a id="sym-1442585"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnForeground_HandleSessionStats

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1492 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnForeground_HandleSessionStats()
```

AST · строки 1492–1502

```
1494 Перебор — for (TPair<FString, FSessionPersistentStats>& SessionPair : SessionPersistentStatMap)
1497   Если (SessionPair.Value.IsActive())
1499     Вызывает UpdateStatsForForeground(SessionPair.Value)
```

<a id="sym-1442586"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateStatsForBackground

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1504 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateStatsForBackground(FPersistentStatsBase & StatToUpdate)
```

AST · строки 1504–1531

```
1506 Вызывает StatToUpdate.IncrementCountStat(ECountStatNames::NumBackgrounded)
1509 Если (StatToUpdate.IsTimingStatStarted(ETimingStatNames::TotalTime_FG))
1511   Вызывает StatToUpdate.StartTimingStat(ETimingStatNames::TotalTime_BG)
1512   Вызывает StatToUpdate.StopTimingStat(ETimingStatNames::TotalTime_FG)
1516 Если (StatToUpdate.IsTimingStatStarted(ETimingStatNames::ChunkDBDownloadTime_FG))
1518   Вызывает StatToUpdate.StartTimingStat(ETimingStatNames::ChunkDBDownloadTime_BG)
1519   Вызывает StatToUpdate.StopTimingStat(ETimingStatNames::ChunkDBDownloadTime_FG)
1521 Иначе
1521   Если (StatToUpdate.IsTimingStatStarted(ETimingStatNames::InstallTime_FG))
1523     Вызывает StatToUpdate.StartTimingStat(ETimingStatNames::InstallTime_BG)
1524     Вызывает StatToUpdate.StopTimingStat(ETimingStatNames::InstallTime_FG)
1526   Иначе
1526     Если (StatToUpdate.IsTimingStatStarted(ETimingStatNames::PSOTime_FG))
1528       Вызывает StatToUpdate.StartTimingStat(ETimingStatNames::PSOTime_BG)
1529       Вызывает StatToUpdate.StopTimingStat(ETimingStatNames::PSOTime_FG)
```

<a id="sym-1442587"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateStatsForForeground

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1533 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateStatsForForeground(FPersistentStatsBase & StatToUpdate)
```

AST · строки 1533–1560

```
1535 Вызывает StatToUpdate.IncrementCountStat(ECountStatNames::NumResumedFromBackground)
1538 Если (StatToUpdate.IsTimingStatStarted(ETimingStatNames::TotalTime_BG))
1540   Вызывает StatToUpdate.StopTimingStat(ETimingStatNames::TotalTime_BG)
1541   Вызывает StatToUpdate.StartTimingStat(ETimingStatNames::TotalTime_FG)
1545 Если (StatToUpdate.IsTimingStatStarted(ETimingStatNames::ChunkDBDownloadTime_BG))
1547   Вызывает StatToUpdate.StopTimingStat(ETimingStatNames::ChunkDBDownloadTime_BG)
1548   Вызывает StatToUpdate.StartTimingStat(ETimingStatNames::ChunkDBDownloadTime_FG)
1550 Иначе
1550   Если (StatToUpdate.IsTimingStatStarted(ETimingStatNames::InstallTime_BG))
1552     Вызывает StatToUpdate.StopTimingStat(ETimingStatNames::InstallTime_BG)
1553     Вызывает StatToUpdate.StartTimingStat(ETimingStatNames::InstallTime_FG)
1555   Иначе
1555     Если (StatToUpdate.IsTimingStatStarted(ETimingStatNames::PSOTime_BG))
1557       Вызывает StatToUpdate.StopTimingStat(ETimingStatNames::PSOTime_BG)
1558       Вызывает StatToUpdate.StartTimingStat(ETimingStatNames::PSOTime_FG)
```

<a id="sym-1442588"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateAllBundlesActiveTimers

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1562 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateAllBundlesActiveTimers()
```

AST · строки 1562–1572

```
1564 Объявляет — TArray<FName> BundleNames;
1565 Вызывает PerBundlePersistentStatMap.GetKeys(BundleNames)
1567 Перебор — for (FName BundleName : BundleNames)
1569   Объявляет — InstallBundleUtil::PersistentStats::FBundlePersistentStats& BundleStats = PerBundlePersistentStatMap.FindOrAdd(BundleName, FBundlePersistentStats(BundleName));
1570   Вызывает BundleStats.UpdateAllActiveTimers()
```

<a id="sym-1442589"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateAllSessionActiveTimers

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1574 · function

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateAllSessionActiveTimers()
```

AST · строки 1574–1584

```
1576 Объявляет — TArray<FString> SessionNames;
1577 Вызывает SessionPersistentStatMap.GetKeys(SessionNames)
1579 Перебор — for (const FString& SessionName : SessionNames)
1581   Объявляет — InstallBundleUtil::PersistentStats::FSessionPersistentStats& SessionStats = SessionPersistentStatMap.FindOrAdd(SessionName, FSessionPersistentStats(SessionName));
1582   Вызывает SessionStats.UpdateAllActiveTimers()
```

<a id="sym-1442590"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::GetBaseExpectedAnalyticsID

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1586 · function

```
const FString InstallBundleUtil::PersistentStats::FPersistentStatsBase::GetBaseExpectedAnalyticsID()
```

AST · строки 1586–1590

```
1588 Объявляет — const FString BaseExpectedAnalyticsID = FPlatformMisc::GetDeviceId() + TEXT("_") + FApp::GetBuildVersion();
1589 Возвращает BaseExpectedAnalyticsID
```

<a id="sym-1442591"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::GetBundleStat

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1592 · function

```
const FBundlePersistentStats * InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::GetBundleStat(FName BundleName) const
```

Возвращает результат PerBundlePersistentStatMap.Find с аргументами BundleName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1592–1595

```
1594 Возвращает PerBundlePersistentStatMap.Find(BundleName)
```

<a id="sym-1442592"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::GetSessionStat

Source/Runtime/InstallBundleManager/Private/InstallBundleUtils.cpp, строка 1597 · function

```
const FSessionPersistentStats * InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::GetSessionStat(const FString & SessionName) const
```

Возвращает результат SessionPersistentStatMap.Find с аргументами SessionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1597–1600

```
1599 Возвращает SessionPersistentStatMap.Find(SessionName)
```

<a id="sym-1442593"></a>

## FInstallBundleCombinedProgressTracker::FInstallBundleCombinedProgressTracker

Source/Runtime/InstallBundleManager/Public/BundlePrereqCombinedStatusHelper.h, строка 58 · prototype

```
FInstallBundleCombinedProgressTracker::FInstallBundleCombinedProgressTracker(bool bAutoTick=true,TUniqueFunction<void (const FCombinedProgress &)> OnTick=nullptr)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442362)

Комментарий исходника

```
bAutoTick Whehter this tracker should automatically Tick
```

<a id="sym-1442594"></a>

## FInstallBundleCombinedProgressTracker::~FInstallBundleCombinedProgressTracker

Source/Runtime/InstallBundleManager/Public/BundlePrereqCombinedStatusHelper.h, строка 59 · prototype

```
FInstallBundleCombinedProgressTracker::~FInstallBundleCombinedProgressTracker()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442363)

<a id="sym-1442595"></a>

## FInstallBundleCombinedProgressTracker::FInstallBundleCombinedProgressTracker

Source/Runtime/InstallBundleManager/Public/BundlePrereqCombinedStatusHelper.h, строка 61 · prototype

```
FInstallBundleCombinedProgressTracker::FInstallBundleCombinedProgressTracker(const FInstallBundleCombinedProgressTracker & Other)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442364)

<a id="sym-1442596"></a>

## FInstallBundleCombinedProgressTracker::FInstallBundleCombinedProgressTracker

Source/Runtime/InstallBundleManager/Public/BundlePrereqCombinedStatusHelper.h, строка 62 · prototype

```
FInstallBundleCombinedProgressTracker::FInstallBundleCombinedProgressTracker(FInstallBundleCombinedProgressTracker && Other)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442365)

<a id="sym-1442597"></a>

## FInstallBundleCombinedProgressTracker::operator =

Source/Runtime/InstallBundleManager/Public/BundlePrereqCombinedStatusHelper.h, строка 64 · prototype

```
FInstallBundleCombinedProgressTracker & FInstallBundleCombinedProgressTracker::operator =(const FInstallBundleCombinedProgressTracker & Other)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442366)

<a id="sym-1442598"></a>

## FInstallBundleCombinedProgressTracker::operator =

Source/Runtime/InstallBundleManager/Public/BundlePrereqCombinedStatusHelper.h, строка 65 · prototype

```
FInstallBundleCombinedProgressTracker & FInstallBundleCombinedProgressTracker::operator =(FInstallBundleCombinedProgressTracker && Other)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442367)

<a id="sym-1442599"></a>

## FInstallBundleCombinedProgressTracker::SetBundlesToTrackFromContentState

Source/Runtime/InstallBundleManager/Public/BundlePrereqCombinedStatusHelper.h, строка 68 · prototype

```
void FInstallBundleCombinedProgressTracker::SetBundlesToTrackFromContentState(const FInstallBundleCombinedContentState & BundleContentState,TArrayView<FName> BundlesToTrack)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442370)

Комментарий исходника

```
Setup tracking for all bundles required in the supplied BundleContentState
```

<a id="sym-1442600"></a>

## FInstallBundleCombinedProgressTracker::GetCurrentCombinedProgress

Source/Runtime/InstallBundleManager/Public/BundlePrereqCombinedStatusHelper.h, строка 71 · prototype

```
const FCombinedProgress & FInstallBundleCombinedProgressTracker::GetCurrentCombinedProgress() const
```

Комментарий исходника

```
Get current CombinedBundleStatus for everything setup to track
```

<a id="sym-1442601"></a>

## FInstallBundleCombinedProgressTracker::ForceTick

Source/Runtime/InstallBundleManager/Public/BundlePrereqCombinedStatusHelper.h, строка 74 · function

```
void FInstallBundleCombinedProgressTracker::ForceTick()
```

Передаёт управление Tick с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 74–74

```
74 Вызывает Tick(0)
```

<a id="sym-1442602"></a>

## FInstallBundleCombinedProgressTracker::Tick

Source/Runtime/InstallBundleManager/Public/BundlePrereqCombinedStatusHelper.h, строка 77 · prototype

```
bool FInstallBundleCombinedProgressTracker::Tick(float dt)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442374)

<a id="sym-1442603"></a>

## FInstallBundleCombinedProgressTracker::UpdateBundleCache

Source/Runtime/InstallBundleManager/Public/BundlePrereqCombinedStatusHelper.h, строка 78 · prototype

```
void FInstallBundleCombinedProgressTracker::UpdateBundleCache()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442371)

<a id="sym-1442604"></a>

## FInstallBundleCombinedProgressTracker::UpdateCombinedStatus

Source/Runtime/InstallBundleManager/Public/BundlePrereqCombinedStatusHelper.h, строка 79 · prototype

```
void FInstallBundleCombinedProgressTracker::UpdateCombinedStatus()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442372)

<a id="sym-1442605"></a>

## FInstallBundleCombinedProgressTracker::SetupDelegates

Source/Runtime/InstallBundleManager/Public/BundlePrereqCombinedStatusHelper.h, строка 81 · prototype

```
void FInstallBundleCombinedProgressTracker::SetupDelegates(bool bAutoTick)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442368)

<a id="sym-1442606"></a>

## FInstallBundleCombinedProgressTracker::CleanUpDelegates

Source/Runtime/InstallBundleManager/Public/BundlePrereqCombinedStatusHelper.h, строка 82 · prototype

```
void FInstallBundleCombinedProgressTracker::CleanUpDelegates()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442369)

<a id="sym-1442607"></a>

## FInstallBundleCombinedProgressTracker::OnBundleInstallComplete

Source/Runtime/InstallBundleManager/Public/BundlePrereqCombinedStatusHelper.h, строка 85 · prototype

```
void FInstallBundleCombinedProgressTracker::OnBundleInstallComplete(FInstallBundleRequestResultInfo CompletedBundleInfo)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442376)

Комментарий исходника

```
Called so we can track when a bundle is finished
```

<a id="sym-1442608"></a>

## FInstallBundleCombinedProgressTracker::OnBundleInstallPauseChanged

Source/Runtime/InstallBundleManager/Public/BundlePrereqCombinedStatusHelper.h, строка 86 · prototype

```
void FInstallBundleCombinedProgressTracker::OnBundleInstallPauseChanged(FInstallBundlePauseInfo PauseInfo)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442377)

<a id="sym-1442609"></a>

## FInstallBundleCombinedProgressTracker::UpdateCombinedProgress

Source/Runtime/InstallBundleManager/Public/BundlePrereqCombinedStatusHelper.h, строка 88 · prototype

```
void FInstallBundleCombinedProgressTracker::UpdateCombinedProgress()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442373)

<a id="sym-1442610"></a>

## LexToString

Source/Runtime/InstallBundleManager/Public/BundlePrereqCombinedStatusHelper.h, строка 107 · prototype

```
const TCHAR * LexToString(FInstallBundleCombinedProgressTracker::ECombinedBundleStatus Status)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442361)

<a id="sym-1442611"></a>

## FInstallBundleCache::~FInstallBundleCache

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 56 · prototype

```
FInstallBundleCache::~FInstallBundleCache()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442378)

<a id="sym-1442612"></a>

## FInstallBundleCache::Init

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 58 · prototype

```
void FInstallBundleCache::Init(FInstallBundleCacheInitInfo InitInfo)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442379)

<a id="sym-1442613"></a>

## FInstallBundleCache::GetName

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 60 · function

```
FName FInstallBundleCache::GetName() const
```

AST · строки 60–60

```
60 Возвращает CacheName
```

<a id="sym-1442614"></a>

## FInstallBundleCache::AddOrUpdateBundle

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 63 · prototype

```
void FInstallBundleCache::AddOrUpdateBundle(FInstallBundleSourceType Source,const FInstallBundleCacheBundleInfo & AddInfo)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442380)

Комментарий исходника

```
Add a bundle to the cache.
```

<a id="sym-1442615"></a>

## FInstallBundleCache::RemoveBundle

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 65 · prototype

```
void FInstallBundleCache::RemoveBundle(FInstallBundleSourceType Source,FName BundleName)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442381)

<a id="sym-1442616"></a>

## FInstallBundleCache::GetBundleInfo

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 67 · prototype

```
TOptional<FInstallBundleCacheBundleInfo> FInstallBundleCache::GetBundleInfo(FName BundleName) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442382)

<a id="sym-1442617"></a>

## FInstallBundleCache::GetBundleInfo

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 68 · prototype

```
TOptional<FInstallBundleCacheBundleInfo> FInstallBundleCache::GetBundleInfo(FInstallBundleSourceType Source,FName BundleName) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442383)

<a id="sym-1442618"></a>

## FInstallBundleCache::GetSize

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 71 · prototype

```
uint64 FInstallBundleCache::GetSize() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442384)

Комментарий исходника

```
Return the total size of the cache
```

<a id="sym-1442619"></a>

## FInstallBundleCache::GetUsedSize

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 74 · prototype

```
uint64 FInstallBundleCache::GetUsedSize() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442385)

Комментарий исходника

```
Return the amount of space in use.  This could possbly exceed GetSize() if the cache size is changed or more
bundles are added the to cache.
```

<a id="sym-1442620"></a>

## FInstallBundleCache::GetFreeSpace

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 76 · prototype

```
uint64 FInstallBundleCache::GetFreeSpace() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442387)

Комментарий исходника

```
Return the amount of free space in the cache, clamped to [0, GetSize()]
```

<a id="sym-1442621"></a>

## FInstallBundleCache::Reserve

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 79 · prototype

```
FInstallBundleCacheReserveResult FInstallBundleCache::Reserve(FName BundleName)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442388)

Комментарий исходника

```
Called from bundle manager
```

<a id="sym-1442622"></a>

## FInstallBundleCache::Flush

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 82 · prototype

```
FInstallBundleCacheFlushResult FInstallBundleCache::Flush(FInstallBundleSourceType * Source=nullptr)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442389)

Комментарий исходника

```
Called from bundle manager, returns all bundles that can be evicted
```

<a id="sym-1442623"></a>

## FInstallBundleCache::Contains

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 84 · prototype

```
bool FInstallBundleCache::Contains(FName BundleName) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442390)

<a id="sym-1442624"></a>

## FInstallBundleCache::Contains

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 85 · prototype

```
bool FInstallBundleCache::Contains(FInstallBundleSourceType Source,FName BundleName) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442391)

<a id="sym-1442625"></a>

## FInstallBundleCache::IsReserved

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 87 · prototype

```
bool FInstallBundleCache::IsReserved(FName BundleName) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442392)

<a id="sym-1442626"></a>

## FInstallBundleCache::Release

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 90 · prototype

```
bool FInstallBundleCache::Release(FName BundleName)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442393)

Комментарий исходника

```
Called from bundle manager to make the files for this bundle eligible for eviction
```

<a id="sym-1442627"></a>

## FInstallBundleCache::SetPendingEvict

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 92 · prototype

```
bool FInstallBundleCache::SetPendingEvict(FName BundleName)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442394)

<a id="sym-1442628"></a>

## FInstallBundleCache::ClearPendingEvict

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 94 · prototype

```
bool FInstallBundleCache::ClearPendingEvict(FName BundleName)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442395)

<a id="sym-1442629"></a>

## FInstallBundleCache::HintRequested

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 97 · prototype

```
void FInstallBundleCache::HintRequested(FName BundleName,bool bRequested)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442396)

Комментарий исходника

```
Hint to the cache that this bundle is requested, and we should prefer to evict non-requested bundles if possible
```

<a id="sym-1442630"></a>

## FInstallBundleCache::GetStats

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 99 · prototype

```
FInstallBundleCacheStats FInstallBundleCache::GetStats(EInstallBundleCacheStatsFlags Flags=EInstallBundleCacheStatsFlags::None,bool bVerbose=false) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442398)

<a id="sym-1442631"></a>

## FInstallBundleCache::GetFreeSpaceInternal

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 102 · prototype

```
uint64 FInstallBundleCache::GetFreeSpaceInternal(uint64 UsedSize) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442386)

<a id="sym-1442632"></a>

## FInstallBundleCache::CheckInvariants

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 104 · prototype

```
void FInstallBundleCache::CheckInvariants() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442397)

<a id="sym-1442633"></a>

## FInstallBundleCache::UpdateCacheInfoFromSourceInfo

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 106 · prototype

```
void FInstallBundleCache::UpdateCacheInfoFromSourceInfo(FName BundleName)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442404)

<a id="sym-1442634"></a>

## FInstallBundleCache::FBundleCacheInfo::IsHintRequested

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 135 · function

```
bool FInstallBundleCache::FBundleCacheInfo::IsHintRequested() const
```

Результат определяет оператор > для левого операнда HintReqeustedCount и правого операнда 0.

AST · строки 135–135

```
135 Возвращает HintReqeustedCount > 0
```

<a id="sym-1442635"></a>

## FInstallBundleCache::FBundleCacheInfo::GetSize

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 137 · function

```
uint64 FInstallBundleCache::FBundleCacheInfo::GetSize() const
```

AST · строки 137–151

```
139 Если (State == ECacheState::Released)
140   Возвращает CurrentInstallSize
144 Если (State == ECacheState::PendingEvict)
145   Возвращает 0
147 Если (CurrentInstallSize > FullInstallSize)
148   Возвращает CurrentInstallSize + InstallOverheadSize
150 Возвращает FullInstallSize + InstallOverheadSize
```

<a id="sym-1442636"></a>

## FInstallBundleCache::FCacheSortPredicate::operator ()

Source/Runtime/InstallBundleManager/Public/InstallBundleCache.h, строка 156 · function

```
bool FInstallBundleCache::FCacheSortPredicate::operator ()(const FBundleCacheInfo & A,const FBundleCacheInfo & B) const
```

AST · строки 156–167

```
158 Если (A.IsHintRequested() == B.IsHintRequested())
160   Объявляет — FTimespan AgeA = (Now > A.TimeStamp) ? Now - A.TimeStamp : FTimespan(0);
161   Объявляет — FTimespan AgeB = (Now > B.TimeStamp) ? Now - B.TimeStamp : FTimespan(0);
163   Возвращает AgeA * A.AgeScalar > AgeB * B.AgeScalar
166 Возвращает !A.IsHintRequested() && B.IsHintRequested()
```

<a id="sym-1442637"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 106 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(EInstallBundleManagerInitErrorHandlerResult,FInstallBundleManagerInitErrorHandler,EInstallBundleManagerInitResult)
```

Явное объявление · строки 106–106

```
Объявляет одноадресный делегат. Аргументы объявления — (EInstallBundleManagerInitErrorHandlerResult,FInstallBundleManagerInitErrorHandler,EInstallBundleManagerInitResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1442638"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 107 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FInstallBundleManagerInitCompleteMultiDelegate,EInstallBundleManagerInitResult)
```

Явное объявление · строки 107–107

```
Объявляет многоадресный делегат. Аргументы объявления — (FInstallBundleManagerInitCompleteMultiDelegate,EInstallBundleManagerInitResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1442639"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 109 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FInstallBundleChunkDownloadMetricsMultiDelegate,FInstallBundleChunkDownloadInfo)
```

Явное объявление · строки 109–109

```
Объявляет многоадресный делегат. Аргументы объявления — (FInstallBundleChunkDownloadMetricsMultiDelegate,FInstallBundleChunkDownloadInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1442640"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 110 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FInstallBundleCompleteMultiDelegate,FInstallBundleRequestResultInfo)
```

Явное объявление · строки 110–110

```
Объявляет многоадресный делегат. Аргументы объявления — (FInstallBundleCompleteMultiDelegate,FInstallBundleRequestResultInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1442641"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 111 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FInstallBundlePausedMultiDelegate,FInstallBundlePauseInfo)
```

Явное объявление · строки 111–111

```
Объявляет многоадресный делегат. Аргументы объявления — (FInstallBundlePausedMultiDelegate,FInstallBundlePauseInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1442642"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 112 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FInstallBundleReleasedMultiDelegate,FInstallBundleReleaseRequestResultInfo)
```

Явное объявление · строки 112–112

```
Объявляет многоадресный делегат. Аргументы объявления — (FInstallBundleReleasedMultiDelegate,FInstallBundleReleaseRequestResultInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1442643"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 114 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FInstallBundleManagerOnPatchCheckComplete,EInstallBundleManagerPatchCheckResult)
```

Явное объявление · строки 114–114

```
Объявляет многоадресный делегат. Аргументы объявления — (FInstallBundleManagerOnPatchCheckComplete,EInstallBundleManagerPatchCheckResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1442644"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 116 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FInstallBundleManagerReportingDelegate,const FInstallManagerBundleReport &)
```

Явное объявление · строки 116–116

```
Объявляет многоадресный делегат. Аргументы объявления — (FInstallBundleManagerReportingDelegate,const FInstallManagerBundleReport &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1442645"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 118 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FInstallBundleManagerEnvironmentWantsPatchCheck)
```

Явное объявление · строки 118–118

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FInstallBundleManagerEnvironmentWantsPatchCheck). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1442646"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 120 · prototype

```
DECLARE_DELEGATE_OneParam(FInstallBundleGetInstallStateDelegate,FInstallBundleCombinedInstallState)
```

Явное объявление · строки 120–120

```
Объявляет одноадресный делегат. Аргументы объявления — (FInstallBundleGetInstallStateDelegate,FInstallBundleCombinedInstallState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1442647"></a>

## DECLARE_DELEGATE

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 122 · prototype

```
DECLARE_DELEGATE(FInstallBundleManagerFlushCacheCompleteDelegate)
```

Явное объявление · строки 122–122

```
Объявляет одноадресный делегат. Аргументы объявления — (FInstallBundleManagerFlushCacheCompleteDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1442648"></a>

## DECLARE_DELEGATE

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 123 · prototype

```
DECLARE_DELEGATE(FInstallBundleManagerAllDownloadsCompleted)
```

Явное объявление · строки 123–123

```
Объявляет одноадресный делегат. Аргументы объявления — (FInstallBundleManagerAllDownloadsCompleted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1442649"></a>

## IInstallBundleManager::GetPlatformInstallBundleManager

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 138 · prototype

```
TSharedPtr<IInstallBundleManager> IInstallBundleManager::GetPlatformInstallBundleManager()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442405)

<a id="sym-1442650"></a>

## IInstallBundleManager::~IInstallBundleManager

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 140 · prototype

```
IInstallBundleManager::~IInstallBundleManager()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442651"></a>

## IInstallBundleManager::Initialize

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 142 · function

```
void IInstallBundleManager::Initialize()
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-1442652"></a>

## IInstallBundleManager::HasBundleSource

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 144 · prototype

```
bool IInstallBundleManager::HasBundleSource(FInstallBundleSourceType SourceType) const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442653"></a>

## IInstallBundleManager::SetContext

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 146 · prototype

```
void IInstallBundleManager::SetContext(FName ContextName)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442406)

<a id="sym-1442654"></a>

## IInstallBundleManager::CopyReportTo

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 147 · prototype

```
bool IInstallBundleManager::CopyReportTo(FInstallManagerBundleReport & Report)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442407)

<a id="sym-1442655"></a>

## IInstallBundleManager::GetBundleSource

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 149 · prototype

```
const TSharedPtr<IInstallBundleSource> IInstallBundleManager::GetBundleSource(FInstallBundleSourceType SourceType) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442408)

<a id="sym-1442656"></a>

## IInstallBundleManager::SelectBundleSubset

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 152 · function

```
int32 IInstallBundleManager::SelectBundleSubset(const FString & BundleName,TConstArrayView<FString> BundleSubsets) const
```

AST · строки 152–152

```
152 Возвращает INDEX_NONE
```

<a id="sym-1442657"></a>

## IInstallBundleManager::PushInitErrorCallback

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 154 · prototype

```
FDelegateHandle IInstallBundleManager::PushInitErrorCallback(FInstallBundleManagerInitErrorHandler Callback)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442658"></a>

## IInstallBundleManager::PopInitErrorCallback

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 155 · prototype

```
void IInstallBundleManager::PopInitErrorCallback()
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442659"></a>

## IInstallBundleManager::PopInitErrorCallback

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 156 · prototype

```
void IInstallBundleManager::PopInitErrorCallback(FDelegateHandle Handle)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442660"></a>

## IInstallBundleManager::PopInitErrorCallback

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 157 · prototype

```
void IInstallBundleManager::PopInitErrorCallback(FDelegateUserObjectConst InUserObject)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442661"></a>

## IInstallBundleManager::GetInitState

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 159 · prototype

```
EInstallBundleManagerInitState IInstallBundleManager::GetInitState() const
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442662"></a>

## IInstallBundleManager::RequestUpdateContent

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 161 · prototype

```
TValueOrError<FInstallBundleRequestInfo,EInstallBundleResult> IInstallBundleManager::RequestUpdateContent(FName BundleName,EInstallBundleRequestFlags Flags,ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging,InstallBundleUtil::FContentRequestSharedContextPtr RequestSharedContext=nullptr)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442409)

<a id="sym-1442663"></a>

## IInstallBundleManager::RequestUpdateContent

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 162 · prototype

```
TValueOrError<FInstallBundleRequestInfo,EInstallBundleResult> IInstallBundleManager::RequestUpdateContent(TArrayView<const FName> BundleNames,EInstallBundleRequestFlags Flags,ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging,InstallBundleUtil::FContentRequestSharedContextPtr RequestSharedContext=nullptr)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442664"></a>

## IInstallBundleManager::GetContentState

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 164 · prototype

```
FDelegateHandle IInstallBundleManager::GetContentState(FName BundleName,EInstallBundleGetContentStateFlags Flags,bool bAddDependencies,FInstallBundleGetContentStateDelegate Callback,FName RequestTag=NAME_None)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442410)

<a id="sym-1442665"></a>

## IInstallBundleManager::GetContentState

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 165 · prototype

```
FDelegateHandle IInstallBundleManager::GetContentState(TArrayView<const FName> BundleNames,EInstallBundleGetContentStateFlags Flags,bool bAddDependencies,FInstallBundleGetContentStateDelegate Callback,FName RequestTag=NAME_None)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442666"></a>

## IInstallBundleManager::CancelAllGetContentStateRequestsForTag

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 166 · prototype

```
void IInstallBundleManager::CancelAllGetContentStateRequestsForTag(FName RequestTag)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442667"></a>

## IInstallBundleManager::CancelAllGetContentStateRequests

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 167 · prototype

```
void IInstallBundleManager::CancelAllGetContentStateRequests(FDelegateHandle Handle)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442668"></a>

## IInstallBundleManager::GetInstallState

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 171 · prototype

```
FDelegateHandle IInstallBundleManager::GetInstallState(FName BundleName,bool bAddDependencies,FInstallBundleGetInstallStateDelegate Callback,FName RequestTag=NAME_None)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442411)

Комментарий исходника

```
Less expensive version of GetContentState() that only returns install state
Synchronous versions return null if bundle manager is not yet initialized
```

<a id="sym-1442669"></a>

## IInstallBundleManager::GetInstallState

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 172 · prototype

```
FDelegateHandle IInstallBundleManager::GetInstallState(TArrayView<const FName> BundleNames,bool bAddDependencies,FInstallBundleGetInstallStateDelegate Callback,FName RequestTag=NAME_None)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442670"></a>

## IInstallBundleManager::GetInstallStateSynchronous

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 173 · prototype

```
TValueOrError<FInstallBundleCombinedInstallState,EInstallBundleResult> IInstallBundleManager::GetInstallStateSynchronous(FName BundleName,bool bAddDependencies) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442412)

<a id="sym-1442671"></a>

## IInstallBundleManager::GetInstallStateSynchronous

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 174 · prototype

```
TValueOrError<FInstallBundleCombinedInstallState,EInstallBundleResult> IInstallBundleManager::GetInstallStateSynchronous(TArrayView<const FName> BundleNames,bool bAddDependencies) const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442672"></a>

## IInstallBundleManager::GetAllMountedBundles

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 175 · prototype

```
EInstallBundleResult IInstallBundleManager::GetAllMountedBundles(TArray<FName> & OutBundleNames) const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442673"></a>

## IInstallBundleManager::GetAllBundlesWithState

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 176 · prototype

```
EInstallBundleResult IInstallBundleManager::GetAllBundlesWithState(EInstallBundleInstallState InstallState,TArray<FName> & OutBundleNames) const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442674"></a>

## IInstallBundleManager::CancelAllGetInstallStateRequestsForTag

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 177 · prototype

```
void IInstallBundleManager::CancelAllGetInstallStateRequestsForTag(FName RequestTag)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442675"></a>

## IInstallBundleManager::CancelAllGetInstallStateRequests

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 178 · prototype

```
void IInstallBundleManager::CancelAllGetInstallStateRequests(FDelegateHandle Handle)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442676"></a>

## IInstallBundleManager::RequestReleaseContent

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 180 · prototype

```
TValueOrError<FInstallBundleReleaseRequestInfo,EInstallBundleResult> IInstallBundleManager::RequestReleaseContent(FName ReleaseName,EInstallBundleReleaseRequestFlags Flags,TArrayView<const FName> KeepNames=TArrayView<const FName> (),ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442413)

<a id="sym-1442677"></a>

## IInstallBundleManager::RequestReleaseContent

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 181 · prototype

```
TValueOrError<FInstallBundleReleaseRequestInfo,EInstallBundleResult> IInstallBundleManager::RequestReleaseContent(TArrayView<const FName> ReleaseNames,EInstallBundleReleaseRequestFlags Flags,TArrayView<const FName> KeepNames=TArrayView<const FName> (),ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442678"></a>

## IInstallBundleManager::FlushCache

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 183 · prototype

```
EInstallBundleResult IInstallBundleManager::FlushCache(FInstallBundleManagerFlushCacheCompleteDelegate Callback,ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442416)

<a id="sym-1442679"></a>

## IInstallBundleManager::FlushCache

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 184 · prototype

```
EInstallBundleResult IInstallBundleManager::FlushCache(FInstallBundleSourceOrCache SourceOrCache,FInstallBundleManagerFlushCacheCompleteDelegate Callback,ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442680"></a>

## IInstallBundleManager::GetCacheStats

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 188 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<FInstallBundleCacheStats> IInstallBundleManager::GetCacheStats(EInstallBundleCacheDumpToLog DumpToLog,ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442414)

<a id="sym-1442681"></a>

## IInstallBundleManager::GetCacheStats

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 190 · prototype

```
TOptional<FInstallBundleCacheStats> IInstallBundleManager::GetCacheStats(FInstallBundleSourceOrCache SourceOrCache,EInstallBundleCacheDumpToLog DumpToLog,ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442415)

<a id="sym-1442682"></a>

## IInstallBundleManager::GetCacheStats

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 193 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TArray<FInstallBundleCacheStats> IInstallBundleManager::GetCacheStats(EInstallBundleCacheStatsFlags Flags=EInstallBundleCacheStatsFlags::None,ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442683"></a>

## IInstallBundleManager::GetCacheStats

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 194 · prototype

```
TOptional<FInstallBundleCacheStats> IInstallBundleManager::GetCacheStats(FInstallBundleSourceOrCache SourceOrCache,EInstallBundleCacheStatsFlags Flags=EInstallBundleCacheStatsFlags::None,ELogVerbosity::Type LogVerbosityOverride=ELogVerbosity::NoLogging)
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442684"></a>

## IInstallBundleManager::RequestRemoveContentOnNextInit

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 196 · prototype

```
void IInstallBundleManager::RequestRemoveContentOnNextInit(FName RemoveName,TArrayView<const FName> KeepNames=TArrayView<const FName> ())
```

[Разбор связанной реализации](symbols-1443.md#sym-1442417)

<a id="sym-1442685"></a>

## IInstallBundleManager::RequestRemoveContentOnNextInit

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 197 · prototype

```
void IInstallBundleManager::RequestRemoveContentOnNextInit(TArrayView<const FName> RemoveNames,TArrayView<const FName> KeepNames=TArrayView<const FName> ())
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442686"></a>

## IInstallBundleManager::CancelRequestRemoveContentOnNextInit

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 199 · prototype

```
void IInstallBundleManager::CancelRequestRemoveContentOnNextInit(FName BundleName)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442418)

<a id="sym-1442687"></a>

## IInstallBundleManager::CancelRequestRemoveContentOnNextInit

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 200 · prototype

```
void IInstallBundleManager::CancelRequestRemoveContentOnNextInit(TArrayView<const FName> BundleNames)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442688"></a>

## IInstallBundleManager::GetRequestedRemoveContentOnNextInit

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 202 · prototype

```
TArray<FName> IInstallBundleManager::GetRequestedRemoveContentOnNextInit() const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442689"></a>

## IInstallBundleManager::CancelUpdateContent

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 204 · prototype

```
void IInstallBundleManager::CancelUpdateContent(FName BundleName)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442419)

<a id="sym-1442690"></a>

## IInstallBundleManager::CancelUpdateContent

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 205 · prototype

```
void IInstallBundleManager::CancelUpdateContent(TArrayView<const FName> BundleNames)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442691"></a>

## IInstallBundleManager::PauseUpdateContent

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 207 · prototype

```
void IInstallBundleManager::PauseUpdateContent(FName BundleName)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442420)

<a id="sym-1442692"></a>

## IInstallBundleManager::PauseUpdateContent

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 208 · prototype

```
void IInstallBundleManager::PauseUpdateContent(TArrayView<const FName> BundleNames)
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442693"></a>

## IInstallBundleManager::ResumeUpdateContent

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 210 · prototype

```
void IInstallBundleManager::ResumeUpdateContent(FName BundleName)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442421)

<a id="sym-1442694"></a>

## IInstallBundleManager::ResumeUpdateContent

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 211 · prototype

```
void IInstallBundleManager::ResumeUpdateContent(TArrayView<const FName> BundleNames)
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442695"></a>

## IInstallBundleManager::RequestPausedBundleCallback

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 213 · prototype

```
void IInstallBundleManager::RequestPausedBundleCallback()
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442696"></a>

## IInstallBundleManager::GetBundleProgress

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 215 · prototype

```
TOptional<FInstallBundleProgress> IInstallBundleManager::GetBundleProgress(FName BundleName) const
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442697"></a>

## IInstallBundleManager::GetModifyableContentRequestFlags

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 217 · prototype

```
EInstallBundleRequestFlags IInstallBundleManager::GetModifyableContentRequestFlags() const
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442698"></a>

## IInstallBundleManager::UpdateContentRequestFlags

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 218 · prototype

```
void IInstallBundleManager::UpdateContentRequestFlags(FName BundleName,EInstallBundleRequestFlags AddFlags,EInstallBundleRequestFlags RemoveFlags)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442422)

<a id="sym-1442699"></a>

## IInstallBundleManager::UpdateContentRequestFlags

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 219 · prototype

```
void IInstallBundleManager::UpdateContentRequestFlags(TArrayView<const FName> BundleNames,EInstallBundleRequestFlags AddFlags,EInstallBundleRequestFlags RemoveFlags)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442700"></a>

## IInstallBundleManager::SetCellularPreference

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 220 · prototype

```
void IInstallBundleManager::SetCellularPreference(int32 Value)
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442701"></a>

## IInstallBundleManager::SetLimitedDataPreference

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 221 · prototype

```
void IInstallBundleManager::SetLimitedDataPreference(int32 Value)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442702"></a>

## IInstallBundleManager::UnblockAnyDownloadsWaitingForCellularOptIn

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 225 · function

```
void IInstallBundleManager::UnblockAnyDownloadsWaitingForCellularOptIn()
```

Передаёт управление SetCellularPreference с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 225–230

```
229 Вызывает SetCellularPreference(1)
```

<a id="sym-1442703"></a>

## IInstallBundleManager::SetCacheSize

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 232 · prototype

```
void IInstallBundleManager::SetCacheSize(FName CacheName,uint64 CacheSize)
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442704"></a>

## IInstallBundleManager::StartPatchCheck

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 234 · prototype

```
void IInstallBundleManager::StartPatchCheck()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442423)

<a id="sym-1442705"></a>

## IInstallBundleManager::AddEnvironmentWantsPatchCheckBackCompatDelegate

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 235 · function

```
void IInstallBundleManager::AddEnvironmentWantsPatchCheckBackCompatDelegate(FName Tag,FInstallBundleManagerEnvironmentWantsPatchCheck Delegate)
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-1442706"></a>

## IInstallBundleManager::RemoveEnvironmentWantsPatchCheckBackCompatDelegate

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 236 · function

```
void IInstallBundleManager::RemoveEnvironmentWantsPatchCheckBackCompatDelegate(FName Tag)
```

AST · строки 236–236

```
236 Пустое тело функции.
```

<a id="sym-1442707"></a>

## IInstallBundleManager::SupportsEarlyStartupPatching

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 237 · prototype

```
bool IInstallBundleManager::SupportsEarlyStartupPatching() const
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442708"></a>

## IInstallBundleManager::IsNullInterface

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 239 · prototype

```
bool IInstallBundleManager::IsNullInterface() const
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442709"></a>

## IInstallBundleManager::SetErrorSimulationCommands

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 241 · function

```
void IInstallBundleManager::SetErrorSimulationCommands(const FString & CommandLine)
```

AST · строки 241–241

```
241 Пустое тело функции.
```

<a id="sym-1442710"></a>

## IInstallBundleManager::GetAnalyticsProvider

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 243 · function

```
TSharedPtr<IAnalyticsProviderET> IInstallBundleManager::GetAnalyticsProvider() const
```

AST · строки 243–243

```
243 Возвращает TSharedPtr<IAnalyticsProviderET>()
```

<a id="sym-1442711"></a>

## IInstallBundleManager::StartSessionPersistentStatTracking

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 245 · function

```
void IInstallBundleManager::StartSessionPersistentStatTracking(const FString & SessionName,const TArray<FName> & RequiredBundles=TArray<FName> (),const FString & ExpectedAnalyticsID=FString (),bool bForceResetStatData=false,const FInstallBundleCombinedContentState * State=nullptr)
```

AST · строки 245–245

```
245 Пустое тело функции.
```

<a id="sym-1442712"></a>

## IInstallBundleManager::StopSessionPersistentStatTracking

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 246 · function

```
void IInstallBundleManager::StopSessionPersistentStatTracking(const FString & SessionName)
```

AST · строки 246–246

```
246 Пустое тело функции.
```

<a id="sym-1442713"></a>

## IInstallBundleManager::GetDebugText

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 249 · function

```
void IInstallBundleManager::GetDebugText(TArray<FString> & Output)
```

AST · строки 249–249

```
249 Пустое тело функции.
```

<a id="sym-1442714"></a>

## IInstallBundleManager::HasEverUpdatedContent

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerInterface.h, строка 252 · function

```
bool IInstallBundleManager::HasEverUpdatedContent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 252–252

```
252 Возвращает true
```

<a id="sym-1442715"></a>

## FInstallBundleManagerModule::StartupModule

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerModule.h, строка 23 · function

```
void FInstallBundleManagerModule::StartupModule()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1442716"></a>

## FInstallBundleManagerModule::ShutdownModule

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerModule.h, строка 27 · function

```
void FInstallBundleManagerModule::ShutdownModule()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1442717"></a>

## IInstallBundleManagerModule::PreUnloadCallback

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerModule.h, строка 38 · function

```
void IInstallBundleManagerModule::PreUnloadCallback()
```

AST · строки 38–43

```
40 Записывает в InstallBundleManager значение nullptr
42 Вызывает check(LastInstallBundleManager.IsValid() == false)
```

<a id="sym-1442718"></a>

## IInstallBundleManagerModule::GetInstallBundleManager

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerModule.h, строка 45 · function

```
TSharedPtr<IInstallBundleManager> IInstallBundleManagerModule::GetInstallBundleManager()
```

AST · строки 45–48

```
47 Возвращает InstallBundleManager
```

<a id="sym-1442719"></a>

## TInstallBundleManagerModule::StartupModule

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerModule.h, строка 62 · function

```
void TInstallBundleManagerModule::StartupModule()
```

AST · строки 62–80

```
65 Объявляет — FString ModuleName;
66 Ветка препроцессора — #if WITH_EDITOR
67   Вызывает GConfig->GetString(TEXT("InstallBundleManager"), TEXT("EditorModuleName"), ModuleName, GEngineIni)
68   Ветка препроцессора — #else
69     Вызывает GConfig->GetString(TEXT("InstallBundleManager"), TEXT("ModuleName"), ModuleName, GEngineIni)
72 Если (FModuleManager::Get().GetModule(*ModuleName) == this)
74   Вызывает check(LastInstallBundleManager == nullptr)
75   Записывает в InstallBundleManager значение MakeShared<InstallBundleManagerModuleImpl>()
76   Записывает в LastInstallBundleManager значение InstallBundleManager
78   Вызывает InstallBundleManager->Initialize()
```

<a id="sym-1442720"></a>

## FInstallBundleReport::JSON_SERIALIZE_OPTIONAL_VARIANT_END

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 93 · prototype

```
FInstallBundleReport::JSON_SERIALIZE_OPTIONAL_VARIANT_END()
```

[Одноимённые определения макроса](macros.md#macro-717)

<a id="sym-1442721"></a>

## FInstallBundleReport::TotalDownloadSize

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 97 · prototype

```
END_JSON_SERIALIZER uint64 FInstallBundleReport::TotalDownloadSize() const
```

Комментарий исходника

```
Returns the total amount of bytes that will or has been downloaded for this bundle.
```

<a id="sym-1442722"></a>

## FInstallBundleReport::DownloadedBytes

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 100 · prototype

```
uint64 FInstallBundleReport::DownloadedBytes() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442428)

Комментарий исходника

```
Returns the amount of downloaded bytes for this bundle, should always be 0 <= x <= TotalDownloadSize()
```

<a id="sym-1442723"></a>

## FInstallBundleReport::InstallationProgress

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 104 · prototype

```
float FInstallBundleReport::InstallationProgress() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442429)

Комментарий исходника

```
Returns a value 0 <= x <= 1 to indicate the installation progress.
If the source doesn't support gradual installation progress, this will pop from 0 to 1.
```

<a id="sym-1442724"></a>

## FInstallBundleReport::AddDiscrepancy

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 107 · prototype

```
void FInstallBundleReport::AddDiscrepancy(uint64 Bytes)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442430)

Комментарий исходника

```
Adds missing bytes to content size and download progress
```

<a id="sym-1442725"></a>

## FInstallBundleReport::IsUnknown

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 109 · function

```
bool FInstallBundleReport::IsUnknown() const
```

AST · строки 109–109

```
109 Возвращает !State.IsSet()
```

<a id="sym-1442726"></a>

## FInstallBundleReport::IsUpdatable

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 110 · function

```
bool FInstallBundleReport::IsUpdatable() const
```

AST · строки 110–110

```
110 Возвращает State.IsSet() && State->IsType<FStateUpdatable>()
```

<a id="sym-1442727"></a>

## FInstallBundleReport::IsUpdating

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 111 · function

```
bool FInstallBundleReport::IsUpdating() const
```

AST · строки 111–111

```
111 Возвращает State.IsSet() && State->IsType<FStateUpdating>()
```

<a id="sym-1442728"></a>

## FInstallBundleReport::IsInstalling

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 112 · function

```
bool FInstallBundleReport::IsInstalling() const
```

AST · строки 112–112

```
112 Возвращает State.IsSet() && State->IsType<FStateInstalling>()
```

<a id="sym-1442729"></a>

## FInstallBundleReport::IsUpdated

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 113 · function

```
bool FInstallBundleReport::IsUpdated() const
```

AST · строки 113–113

```
113 Возвращает State.IsSet() && State->IsType<FStateUpdated>()
```

<a id="sym-1442730"></a>

## FInstallBundleSourceReport::TryFindBundleReport

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 136 · prototype

```
END_JSON_SERIALIZER FInstallBundleReport * FInstallBundleSourceReport::TryFindBundleReport(FName BundleName)
```

Комментарий исходника

```
Returns pointer to bundle report that's valid as long as Bundles is not modified.
Returns nullptr if there is no report yet for the given type.
```

<a id="sym-1442731"></a>

## FInstallBundleSourceReport::FindOrAddBundleReport

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 140 · prototype

```
FInstallBundleReport & FInstallBundleSourceReport::FindOrAddBundleReport(FName BundleName)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442433)

Комментарий исходника

```
Returns a reference to the bundle source report for the given type. It adds one if it doesn't exist yet.
The reference is valid as long as SourceReports is not modified.
```

<a id="sym-1442732"></a>

## FInstallBundleSourceReport::TotalDownloadSize

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 143 · prototype

```
uint64 FInstallBundleSourceReport::TotalDownloadSize() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442434)

Комментарий исходника

```
Returns the total amount of bytes that will or has been downloaded for this bundle source for all bundles
```

<a id="sym-1442733"></a>

## FInstallBundleSourceReport::DownloadedBytes

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 146 · prototype

```
uint64 FInstallBundleSourceReport::DownloadedBytes() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442435)

Комментарий исходника

```
Returns the amount of downloaded bytes for this bundle source for all bundles, should always be 0 <= x <= TotalDownloadSize()
```

<a id="sym-1442734"></a>

## FInstallBundleSourceReport::TotalBundleCount

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 149 · prototype

```
int FInstallBundleSourceReport::TotalBundleCount() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442436)

Комментарий исходника

```
Returns the total amount of bundles being updated, regardless of their state
```

<a id="sym-1442735"></a>

## FInstallBundleSourceReport::UpdatedBundleCount

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 152 · prototype

```
int FInstallBundleSourceReport::UpdatedBundleCount() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442437)

Комментарий исходника

```
Returns the amount of bundles that has being updated
```

<a id="sym-1442736"></a>

## FInstallManagerBundleReport::TryFindBundleSourceReport

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 192 · prototype

```
END_JSON_SERIALIZER FInstallBundleSourceReport * FInstallManagerBundleReport::TryFindBundleSourceReport(const FInstallBundleSourceType & Type)
```

Комментарий исходника

```
Returns pointer to bundle source report that's valid as long as SourceReports is not modified.
Returns nullptr if there is no report yet for the given type.
```

<a id="sym-1442737"></a>

## FInstallManagerBundleReport::FindOrAddBundleSourceReport

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 196 · prototype

```
FInstallBundleSourceReport & FInstallManagerBundleReport::FindOrAddBundleSourceReport(const FInstallBundleSourceType & Type)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442440)

Комментарий исходника

```
Returns a reference to the bundle source report for the given type. It adds one if it doesn't exist yet.
The reference is valid as long as SourceReports is not modified.
```

<a id="sym-1442738"></a>

## FInstallManagerBundleReport::GetDownloadProgress

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 200 · prototype

```
float FInstallManagerBundleReport::GetDownloadProgress() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442441)

Комментарий исходника

```
Returns the download progress.
This returns a value 0 <= x <= 1.
```

<a id="sym-1442739"></a>

## FInstallManagerBundleReport::GetInstallationProgress

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 204 · prototype

```
float FInstallManagerBundleReport::GetInstallationProgress() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442442)

Комментарий исходника

```
Returns the overall installation progress, which is separate from the download progress
This returns a value 0 <= x <= 1.
```

<a id="sym-1442740"></a>

## FInstallManagerBundleReport::TotalDownloadSize

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 207 · prototype

```
uint64 FInstallManagerBundleReport::TotalDownloadSize() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442443)

Комментарий исходника

```
Returns the total amount of bytes that will or has been downloaded.
```

<a id="sym-1442741"></a>

## FInstallManagerBundleReport::DownloadedBytes

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 210 · prototype

```
uint64 FInstallManagerBundleReport::DownloadedBytes() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442444)

Комментарий исходника

```
Returns the amount of downloaded bytes, should always be 0 <= x <= TotalDownloadSize()
```

<a id="sym-1442742"></a>

## FInstallManagerBundleReport::TotalBundleCount

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 213 · prototype

```
int FInstallManagerBundleReport::TotalBundleCount() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442445)

Комментарий исходника

```
Returns the total amount of bundles being updated, regardless of their state
```

<a id="sym-1442743"></a>

## FInstallManagerBundleReport::UpdatedBundleCount

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 216 · prototype

```
int FInstallManagerBundleReport::UpdatedBundleCount() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442446)

Комментарий исходника

```
Returns the amount of bundles that has being updated
```

<a id="sym-1442744"></a>

## FInstallManagerBundleReport::GetProgressString

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 219 · prototype

```
FString FInstallManagerBundleReport::GetProgressString() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442447)

Комментарий исходника

```
Returns a progress string
```

<a id="sym-1442745"></a>

## FInstallManagerBundleReport::GetLongProgressString

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 222 · prototype

```
FString FInstallManagerBundleReport::GetLongProgressString() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442448)

Комментарий исходника

```
Returns a longer progress string with more information
```

<a id="sym-1442746"></a>

## FInstallManagerBundleReport::GetCombinedStatus

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 225 · prototype

```
ECombinedStatus FInstallManagerBundleReport::GetCombinedStatus() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442449)

Комментарий исходника

```
Returns a combined status of all bundles
```

<a id="sym-1442747"></a>

## FInstallManagerBundleReport::GetLowestCurrentBundleVersion

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 229 · prototype

```
TOptional<FString> FInstallManagerBundleReport::GetLowestCurrentBundleVersion() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442450)

Комментарий исходника

```
Returns the lowest current versions of any bundle. If any bundle has no such version (in other words, nothing is installed),
or if there are no bundles, this returns an empty optional.
```

<a id="sym-1442748"></a>

## FInstallManagerBundleReport::GetHighestCurrentBundleVersion

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 232 · prototype

```
TOptional<FString> FInstallManagerBundleReport::GetHighestCurrentBundleVersion() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442451)

Комментарий исходника

```
Returns the highest current versions of any bundle. If not a single bundle has a version set, this returns an empty optional.
```

<a id="sym-1442749"></a>

## DECLARE_DELEGATE

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 235 · prototype

```
DECLARE_DELEGATE(FInstallManagerBundleReportCacheDoneLoadingDelegate)
```

Явное объявление · строки 235–235

```
Объявляет одноадресный делегат. Аргументы объявления — (FInstallManagerBundleReportCacheDoneLoadingDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1442750"></a>

## FInstallManagerBundleReportCache::FInstallManagerBundleReportCache

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 240 · prototype

```
FInstallManagerBundleReportCache::FInstallManagerBundleReportCache(TArray<TUniquePtr<InstallBundleUtil::FInstallBundleTask>> & AsyncTasks)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442452)

<a id="sym-1442751"></a>

## FInstallManagerBundleReportCache::Load

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 243 · prototype

```
void FInstallManagerBundleReportCache::Load(FInstallManagerBundleReportCacheDoneLoadingDelegate OnLoadCompleteCallback)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442453)

Комментарий исходника

```
Attempts to load the cached bundle report from disk; calls the delegate when it's done loading.
```

<a id="sym-1442752"></a>

## FInstallManagerBundleReportCache::GetReport

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 246 · function

```
const FInstallManagerBundleReport & FInstallManagerBundleReportCache::GetReport() const
```

Границы Ctags · строки 246–246

```
246 Возвращает Report
```

<a id="sym-1442753"></a>

## FInstallManagerBundleReportCache::SetReport

Source/Runtime/InstallBundleManager/Public/InstallBundleManagerReporting.h, строка 249 · prototype

```
void FInstallManagerBundleReportCache::SetReport(FInstallManagerBundleReport NewReport)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442456)

Комментарий исходника

```
Sets the new report, both in memory, as well as flushing it to disk on a separate thread automatically.
```

<a id="sym-1442754"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 12 · prototype

```
DECLARE_DELEGATE_TwoParams(FInstallBundleSourceInitDelegate,TSharedRef<IInstallBundleSource>,FInstallBundleSourceAsyncInitInfo)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FInstallBundleSourceInitDelegate,TSharedRef<IInstallBundleSource>,FInstallBundleSourceAsyncInitInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1442755"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 14 · prototype

```
DECLARE_DELEGATE_TwoParams(FInstallBundleSourceQueryBundleInfoDelegate,TSharedRef<IInstallBundleSource>,FInstallBundleSourceBundleInfoQueryResult)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FInstallBundleSourceQueryBundleInfoDelegate,TSharedRef<IInstallBundleSource>,FInstallBundleSourceBundleInfoQueryResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1442756"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 15 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(EInstallBundleSourceUpdateBundleInfoResult,FInstallBundleSourceUpdateBundleInfoDelegate,TSharedRef<IInstallBundleSource>,FInstallBundleSourceUpdateBundleInfoResult)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (EInstallBundleSourceUpdateBundleInfoResult,FInstallBundleSourceUpdateBundleInfoDelegate,TSharedRef<IInstallBundleSource>,FInstallBundleSourceUpdateBundleInfoResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1442757"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 16 · prototype

```
DECLARE_DELEGATE_TwoParams(FInstallBundleLostRelevanceForSourceDelegate,TSharedRef<IInstallBundleSource>,TSet<FName>)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FInstallBundleLostRelevanceForSourceDelegate,TSharedRef<IInstallBundleSource>,TSet<FName>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1442758"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 18 · prototype

```
DECLARE_DELEGATE_TwoParams(FInstallBundleCompleteDelegate,TSharedRef<IInstallBundleSource>,FInstallBundleSourceUpdateContentResultInfo)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FInstallBundleCompleteDelegate,TSharedRef<IInstallBundleSource>,FInstallBundleSourceUpdateContentResultInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1442759"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 19 · prototype

```
DECLARE_DELEGATE_TwoParams(FInstallBundlePausedDelegate,TSharedRef<IInstallBundleSource>,FInstallBundleSourcePauseInfo)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FInstallBundlePausedDelegate,TSharedRef<IInstallBundleSource>,FInstallBundleSourcePauseInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1442760"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 20 · prototype

```
DECLARE_DELEGATE_TwoParams(FInstallBundleRemovedDelegate,TSharedRef<IInstallBundleSource>,FInstallBundleSourceReleaseContentResultInfo)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FInstallBundleRemovedDelegate,TSharedRef<IInstallBundleSource>,FInstallBundleSourceReleaseContentResultInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1442761"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 22 · prototype

```
DECLARE_DELEGATE_OneParam(FInstallBundleReportingDelegate,const FInstallBundleReport &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FInstallBundleReportingDelegate,const FInstallBundleReport &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1442762"></a>

## DECLARE_DELEGATE_FourParams

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 24 · prototype

```
DECLARE_DELEGATE_FourParams(FInstallBundleRequestStartedDelegate,const FName &,const FString &,const FString &,const FString &)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FInstallBundleRequestStartedDelegate,const FName &,const FString &,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1442763"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 25 · prototype

```
DECLARE_DELEGATE_TwoParams(FInstallBundleRequestCompletedDelegate,const FName &,const FBundleRequestCompleteInfo &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FInstallBundleRequestCompletedDelegate,const FName &,const FBundleRequestCompleteInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1442764"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 27 · prototype

```
DECLARE_DELEGATE_TwoParams(FInstallBundleSourceContentPatchResultDelegate,TSharedRef<IInstallBundleSource>,bool)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FInstallBundleSourceContentPatchResultDelegate,TSharedRef<IInstallBundleSource>,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1442765"></a>

## IInstallBundleSource::~IInstallBundleSource

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 32 · prototype

```
IInstallBundleSource::~IInstallBundleSource()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442766"></a>

## IInstallBundleSource::GetSourceType

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 35 · prototype

```
FInstallBundleSourceType IInstallBundleSource::GetSourceType() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442767"></a>

## IInstallBundleSource::GetSourceWeight

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 38 · function

```
float IInstallBundleSource::GetSourceWeight() const
```

AST · строки 38–38

```
38 Возвращает 1.0f
```

<a id="sym-1442768"></a>

## IInstallBundleSource::GetSourceCacheAgeScalar

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 41 · function

```
double IInstallBundleSource::GetSourceCacheAgeScalar() const
```

AST · строки 41–41

```
41 Возвращает 1.0
```

<a id="sym-1442769"></a>

## IInstallBundleSource::Init

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 45 · prototype

```
FInstallBundleSourceInitInfo IInstallBundleSource::Init(TSharedRef<InstallBundleUtil::FContentRequestStatsMap> InRequestStats,TSharedPtr<IAnalyticsProviderET> AnalyticsProvider,TSharedPtr<InstallBundleUtil::PersistentStats::FPersistentStatContainerBase> PersistentStatsContainer)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442770"></a>

## IInstallBundleSource::AsyncInit

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 51 · prototype

```
void IInstallBundleSource::AsyncInit(FInstallBundleSourceInitDelegate Callback)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442771"></a>

## IInstallBundleSource::AsyncInit_QueryBundleInfo

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 55 · prototype

```
void IInstallBundleSource::AsyncInit_QueryBundleInfo(FInstallBundleSourceQueryBundleInfoDelegate OnCompleteCallback)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442772"></a>

## IInstallBundleSource::AsyncInit_SetUpdateBundleInfoCallback

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 60 · function

```
void IInstallBundleSource::AsyncInit_SetUpdateBundleInfoCallback(FInstallBundleSourceUpdateBundleInfoDelegate UpdateCallback,FInstallBundleLostRelevanceForSourceDelegate LostRelevanceCallback)
```

AST · строки 60–61

```
61 Пустое тело функции.
```

<a id="sym-1442773"></a>

## IInstallBundleSource::OnBundleInfoPruned

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 63 · function

```
void IInstallBundleSource::OnBundleInfoPruned(FName InBundleName)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1442774"></a>

## IInstallBundleSource::GetInitState

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 66 · prototype

```
EInstallBundleManagerInitState IInstallBundleSource::GetInitState() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442775"></a>

## IInstallBundleSource::GetContentVersion

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 69 · prototype

```
FString IInstallBundleSource::GetContentVersion() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442776"></a>

## IInstallBundleSource::GetBundleDependencies

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 73 · prototype

```
TSet<FName> IInstallBundleSource::GetBundleDependencies(FName InBundleName,TSet<FName> * SkippedUnknownBundles=nullptr) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442777"></a>

## IInstallBundleSource::GetContentState

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 77 · prototype

```
void IInstallBundleSource::GetContentState(TArrayView<const FName> BundleNames,EInstallBundleGetContentStateFlags Flags,FInstallBundleGetContentStateDelegate Callback)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442778"></a>

## IInstallBundleSource::GetBundleSkipReason

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 82 · function

```
EInstallBundleSourceBundleSkipReason IInstallBundleSource::GetBundleSkipReason(FName BundleName) const
```

AST · строки 82–82

```
82 Возвращает EInstallBundleSourceBundleSkipReason::None
```

<a id="sym-1442779"></a>

## IInstallBundleSource::RequestUpdateContent

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 97 · prototype

```
void IInstallBundleSource::RequestUpdateContent(FRequestUpdateContentBundleContext BundleContext)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442780"></a>

## IInstallBundleSource::RequestReleaseContent

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 112 · function

```
void IInstallBundleSource::RequestReleaseContent(FRequestReleaseContentBundleContext BundleContext)
```

AST · строки 112–117

```
114 Объявляет — FInstallBundleSourceReleaseContentResultInfo ResultInfo;
115 Записывает в ResultInfo.BundleName значение BundleContext.BundleName
116 Вызывает BundleContext.CompleteCallback.Execute(AsShared(), MoveTemp(ResultInfo))
```

<a id="sym-1442781"></a>

## IInstallBundleSource::RequestRemoveContentOnNextInit

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 121 · function

```
bool IInstallBundleSource::RequestRemoveContentOnNextInit(TArrayView<const FName> RemoveNames)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 121–121

```
121 Возвращает false
```

<a id="sym-1442782"></a>

## IInstallBundleSource::CancelRequestRemoveContentOnNextInit

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 124 · function

```
bool IInstallBundleSource::CancelRequestRemoveContentOnNextInit(TArrayView<const FName> BundleNames)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–124

```
124 Возвращает false
```

<a id="sym-1442783"></a>

## IInstallBundleSource::GetRequestedRemoveContentOnNextInit

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 126 · function

```
TArray<FName> IInstallBundleSource::GetRequestedRemoveContentOnNextInit() const
```

AST · строки 126–126

```
126 Возвращает {}
```

<a id="sym-1442784"></a>

## IInstallBundleSource::CancelBundles

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 129 · function

```
void IInstallBundleSource::CancelBundles(TArrayView<const FName> BundleNames)
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-1442785"></a>

## IInstallBundleSource::CancelBundles

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 130 · function

```
void IInstallBundleSource::CancelBundles(TArrayView<const FName> BundleNames,TArray<FName> & OutAdditionalBunldlesToCancel)
```

Передаёт управление CancelBundles с аргументами BundleNames. Сам вызов записан как отдельная инструкция.

AST · строки 130–130

```
130 Вызывает CancelBundles(BundleNames)
```

<a id="sym-1442786"></a>

## IInstallBundleSource::UserPauseBundles

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 133 · function

```
void IInstallBundleSource::UserPauseBundles(TArrayView<const FName> BundleNames)
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-1442787"></a>

## IInstallBundleSource::UserResumeBundles

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 134 · function

```
void IInstallBundleSource::UserResumeBundles(TArrayView<const FName> BundleNames)
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-1442788"></a>

## IInstallBundleSource::GetModifyableContentRequestFlags

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 138 · function

```
EInstallBundleRequestFlags IInstallBundleSource::GetModifyableContentRequestFlags() const
```

AST · строки 138–138

```
138 Возвращает EInstallBundleRequestFlags::None
```

<a id="sym-1442789"></a>

## IInstallBundleSource::UpdateContentRequestFlags

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 139 · function

```
void IInstallBundleSource::UpdateContentRequestFlags(TArrayView<const FName> BundleNames,EInstallBundleRequestFlags AddFlags,EInstallBundleRequestFlags RemoveFlags)
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-1442790"></a>

## IInstallBundleSource::SetCellularPreference

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 140 · function

```
void IInstallBundleSource::SetCellularPreference(int32 Value)
```

AST · строки 140–140

```
140 Пустое тело функции.
```

<a id="sym-1442791"></a>

## IInstallBundleSource::SetLimitedDataPreference

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 141 · function

```
void IInstallBundleSource::SetLimitedDataPreference(int32 Value)
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-1442792"></a>

## IInstallBundleSource::GetBundleProgress

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 144 · function

```
TOptional<FInstallBundleSourceProgress> IInstallBundleSource::GetBundleProgress(FName BundleName) const
```

AST · строки 144–144

```
144 Возвращает TOptional<FInstallBundleSourceProgress>()
```

<a id="sym-1442793"></a>

## IInstallBundleSource::GetBundleUpdateStats

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 147 · function

```
TArray<FBuildInstallerStat> & IInstallBundleSource::GetBundleUpdateStats(FName BundleName)
```

Границы Ctags · строки 147–147

```
147 Возвращает EmptyStats
```

<a id="sym-1442794"></a>

## IInstallBundleSource::CheckForContentPatch

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 149 · function

```
void IInstallBundleSource::CheckForContentPatch(FInstallBundleSourceContentPatchResultDelegate Callback)
```

AST · строки 149–149

```
149 Вызывает Callback.Execute(AsShared(), false)
```

<a id="sym-1442795"></a>

## IInstallBundleSource::SetErrorSimulationCommands

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 152 · function

```
void IInstallBundleSource::SetErrorSimulationCommands(const FString & CommandLine)
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-1442796"></a>

## IInstallBundleSource::GetDebugText

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 155 · function

```
void IInstallBundleSource::GetDebugText(TArray<FString> & Output)
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-1442797"></a>

## IInstallBundleSource::SupportsReportingDelegate

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 158 · function

```
bool IInstallBundleSource::SupportsReportingDelegate() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 158–158

```
158 Возвращает false
```

<a id="sym-1442798"></a>

## IInstallBundleSource::SetReportingDelegate

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 159 · function

```
void IInstallBundleSource::SetReportingDelegate(FInstallBundleReportingDelegate Delegate)
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-1442799"></a>

## IInstallBundleSource::SupportsBundleRequestEventDelegates

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 161 · function

```
bool IInstallBundleSource::SupportsBundleRequestEventDelegates() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 161–161

```
161 Возвращает false
```

<a id="sym-1442800"></a>

## IInstallBundleSource::SetBundleRequestStartedDelegate

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 162 · function

```
void IInstallBundleSource::SetBundleRequestStartedDelegate(FInstallBundleRequestStartedDelegate Delegate)
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-1442801"></a>

## IInstallBundleSource::SetBundleRequestCompletedDelegate

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 163 · function

```
void IInstallBundleSource::SetBundleRequestCompletedDelegate(FInstallBundleRequestCompletedDelegate Delegate)
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-1442802"></a>

## IInstallBundleSource::SetAnalyticsProvider

Source/Runtime/InstallBundleManager/Public/InstallBundleSourceInterface.h, строка 166 · prototype

```
void IInstallBundleSource::SetAnalyticsProvider(TSharedPtr<IAnalyticsProviderET> AnalyticsProvider)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442803"></a>

## ENUM_RANGE_BY_COUNT

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 38 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ENUM_RANGE_BY_COUNT(EInstallBundleSourceType,EInstallBundleSourceType::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-1442804"></a>

## LexToString

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 40 · prototype

```
const TCHAR * LexToString(EInstallBundleSourceType Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1442805"></a>

## LexFromString

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 42 · prototype

```
void LexFromString(EInstallBundleSourceType & OutType,const TCHAR * String)
```

Реализация для этой записи пока не установлена.

<a id="sym-1442806"></a>

## FInstallBundleSourceType::FInstallBundleSourceType

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 52 · prototype

```
FInstallBundleSourceType::FInstallBundleSourceType(FStringView InNameStr)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442464)

<a id="sym-1442807"></a>

## FInstallBundleSourceType::FInstallBundleSourceType

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 55 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FInstallBundleSourceType::FInstallBundleSourceType(EInstallBundleSourceType InLegacySourceType)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442465)

<a id="sym-1442808"></a>

## FInstallBundleSourceType::GetName

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 58 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FStringView FInstallBundleSourceType::GetName() const
```

AST · строки 58–58

```
58 Возвращает NameStr
```

<a id="sym-1442809"></a>

## FInstallBundleSourceType::GetNameStr

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 59 · function

```
FString FInstallBundleSourceType::GetNameStr() const
```

Возвращает результат FString с аргументами NameStr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает FString(NameStr)
```

<a id="sym-1442810"></a>

## FInstallBundleSourceType::GetNameCStr

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 60 · function

```
const TCHAR * FInstallBundleSourceType::GetNameCStr() const
```

Возвращает результат NameStr.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает NameStr.GetData()
```

<a id="sym-1442811"></a>

## FInstallBundleSourceType::IsValid

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 62 · function

```
bool FInstallBundleSourceType::IsValid() const
```

AST · строки 62–62

```
62 Возвращает !NameStr.IsEmpty()
```

<a id="sym-1442812"></a>

## FInstallBundleSourceType::operator ==

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 64 · function

```
bool FInstallBundleSourceType::operator ==(const FInstallBundleSourceType Other) const
```

AST · строки 64–68

```
67 Возвращает NameStr.GetData() == Other.NameStr.GetData()
```

<a id="sym-1442813"></a>

## GetTypeHash

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 70 · function

```
uint32 GetTypeHash(FInstallBundleSourceType In)
```

AST · строки 70–74

```
73 Возвращает PointerHash(In.NameStr.GetData())
```

<a id="sym-1442814"></a>

## LexToString

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 76 · prototype

```
const TCHAR * LexToString(FInstallBundleSourceType Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1442815"></a>

## LexToString

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 103 · prototype

```
const TCHAR * LexToString(EInstallBundleManagerInitResult Result)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442467)

<a id="sym-1442816"></a>

## LexToString

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 112 · prototype

```
const TCHAR * LexToString(EInstallBundleInstallState State)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442468)

<a id="sym-1442817"></a>

## FInstallBundleCombinedInstallState::GetAllBundlesHaveState

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 120 · prototype

```
bool FInstallBundleCombinedInstallState::GetAllBundlesHaveState(EInstallBundleInstallState State,TArrayView<const FName> ExcludedBundles=TArrayView<const FName> ()) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442476)

<a id="sym-1442818"></a>

## FInstallBundleCombinedInstallState::GetAnyBundleHasState

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 121 · prototype

```
bool FInstallBundleCombinedInstallState::GetAnyBundleHasState(EInstallBundleInstallState State,TArrayView<const FName> ExcludedBundles=TArrayView<const FName> ()) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442477)

<a id="sym-1442819"></a>

## FInstallBundleContentSize::operator +

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 144 · function

```
FInstallBundleContentSize FInstallBundleContentSize::operator +(const FInstallBundleContentSize & Other) const
```

AST · строки 144–153

```
146 Объявляет — FInstallBundleContentSize Result;
147 Записывает в Result.DownloadSize значение DownloadSize + Other.DownloadSize
148 Записывает в Result.SpaceRequiredForInstall значение SpaceRequiredForInstall + Other.SpaceRequiredForInstall
149 Записывает в Result.SpaceRequiredForInstallOtherDirs значение SpaceRequiredForInstallOtherDirs + Other.SpaceRequiredForInstallOtherDirs
150 Записывает в Result.CurrentSizeOnDisk значение CurrentSizeOnDisk + Other.CurrentSizeOnDisk
151 Записывает в Result.CurrentSizeOnDiskOtherDirs значение CurrentSizeOnDiskOtherDirs + Other.CurrentSizeOnDiskOtherDirs
152 Возвращает Result
```

<a id="sym-1442820"></a>

## FInstallBundleContentSize::operator +=

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 154 · function

```
FInstallBundleContentSize & FInstallBundleContentSize::operator +=(const FInstallBundleContentSize & Other)
```

Границы Ctags · строки 154–158

```
156 Записывает в *this значение *this + Other
157 Возвращает *this
```

<a id="sym-1442821"></a>

## FInstallBundleCombinedContentState::FInstallBundleCombinedContentState

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 166 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FInstallBundleCombinedContentState::FInstallBundleCombinedContentState()
```

Явное объявление · строки 166–166

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442822"></a>

## FInstallBundleCombinedContentState::FInstallBundleCombinedContentState

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 167 · prototype

```
FInstallBundleCombinedContentState::FInstallBundleCombinedContentState(FInstallBundleCombinedContentState &&)
```

Явное объявление · строки 167–167

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442823"></a>

## FInstallBundleCombinedContentState::operator =

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 168 · prototype

```
FInstallBundleCombinedContentState & FInstallBundleCombinedContentState::operator =(FInstallBundleCombinedContentState &&)
```

Явное объявление · строки 168–168

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1442824"></a>

## FInstallBundleCombinedContentState::FInstallBundleCombinedContentState

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 169 · prototype

```
FInstallBundleCombinedContentState::FInstallBundleCombinedContentState(const FInstallBundleCombinedContentState &)
```

Явное объявление · строки 169–169

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442825"></a>

## FInstallBundleCombinedContentState::operator =

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 170 · prototype

```
FInstallBundleCombinedContentState & FInstallBundleCombinedContentState::operator =(const FInstallBundleCombinedContentState &)
```

Явное объявление · строки 170–170

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1442826"></a>

## FInstallBundleCombinedContentState::~FInstallBundleCombinedContentState

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 171 · prototype

```
FInstallBundleCombinedContentState::~FInstallBundleCombinedContentState()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442827"></a>

## FInstallBundleCombinedContentState::GetAllBundlesHaveState

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 196 · prototype

```
bool FInstallBundleCombinedContentState::GetAllBundlesHaveState(EInstallBundleInstallState State,TArrayView<const FName> ExcludedBundles=TArrayView<const FName> ()) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442478)

<a id="sym-1442828"></a>

## FInstallBundleCombinedContentState::GetAnyBundleHasState

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 197 · prototype

```
bool FInstallBundleCombinedContentState::GetAnyBundleHasState(EInstallBundleInstallState State,TArrayView<const FName> ExcludedBundles=TArrayView<const FName> ()) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442479)

<a id="sym-1442829"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 206 · prototype

```
ENUM_CLASS_FLAGS(EInstallBundleGetContentStateFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1442830"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 208 · prototype

```
DECLARE_DELEGATE_OneParam(FInstallBundleGetContentStateDelegate,FInstallBundleCombinedContentState)
```

Явное объявление · строки 208–208

```
Объявляет одноадресный делегат. Аргументы объявления — (FInstallBundleGetContentStateDelegate,FInstallBundleCombinedContentState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1442831"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 223 · prototype

```
ENUM_CLASS_FLAGS(EInstallBundleRequestInfoFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1442832"></a>

## LexToString

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 241 · prototype

```
const TCHAR * LexToString(EInstallBundleResult Result)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442469)

<a id="sym-1442833"></a>

## LexToString

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 270 · prototype

```
const TCHAR * LexToString(EInstallBundleReleaseResult Result)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442470)

<a id="sym-1442834"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 289 · prototype

```
ENUM_CLASS_FLAGS(EInstallBundlePauseFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1442835"></a>

## LexToString

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 299 · prototype

```
const TCHAR * LexToString(EInstallBundleStatus Status)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442471)

<a id="sym-1442836"></a>

## LexToString

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 315 · prototype

```
const TCHAR * LexToString(EInstallBundleManagerPatchCheckResult EnumVal)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442472)

<a id="sym-1442837"></a>

## LexToString

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 328 · prototype

```
const TCHAR * LexToString(EInstallBundlePriority Priority)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442473)

<a id="sym-1442838"></a>

## LexTryParseString

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 329 · prototype

```
bool LexTryParseString(EInstallBundlePriority & OutMode,const TCHAR * InBuffer)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442475)

<a id="sym-1442839"></a>

## LexToString

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 383 · prototype

```
const TCHAR * LexToString(EInstallBundleSourceUpdateBundleInfoResult Result)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442474)

<a id="sym-1442840"></a>

## FInstallBundleSourceUpdateContentResultInfo::FInstallBundleSourceUpdateContentResultInfo

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 392 · prototype

```
FInstallBundleSourceUpdateContentResultInfo::FInstallBundleSourceUpdateContentResultInfo()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442480)

<a id="sym-1442841"></a>

## FInstallBundleSourceUpdateContentResultInfo::FInstallBundleSourceUpdateContentResultInfo

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 393 · prototype

```
FInstallBundleSourceUpdateContentResultInfo::FInstallBundleSourceUpdateContentResultInfo(const FInstallBundleSourceUpdateContentResultInfo &)
```

Явное объявление · строки 393–393

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1442842"></a>

## FInstallBundleSourceUpdateContentResultInfo::FInstallBundleSourceUpdateContentResultInfo

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 394 · prototype

```
FInstallBundleSourceUpdateContentResultInfo::FInstallBundleSourceUpdateContentResultInfo(FInstallBundleSourceUpdateContentResultInfo &&)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442481)

<a id="sym-1442843"></a>

## FInstallBundleSourceUpdateContentResultInfo::~FInstallBundleSourceUpdateContentResultInfo

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 395 · prototype

```
FInstallBundleSourceUpdateContentResultInfo::~FInstallBundleSourceUpdateContentResultInfo()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442482)

<a id="sym-1442844"></a>

## FInstallBundleSourceUpdateContentResultInfo::DidBundleSourceDoWork

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 419 · function

```
bool FInstallBundleSourceUpdateContentResultInfo::DidBundleSourceDoWork() const
```

AST · строки 419–419

```
419 Возвращает (ContentPaths.Num() != 0)
```

<a id="sym-1442845"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 468 · prototype

```
ENUM_CLASS_FLAGS(EInstallBundleSourceBundleSkipReason)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1442846"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/InstallBundleManager/Public/InstallBundleTypes.h, строка 499 · prototype

```
ENUM_CLASS_FLAGS(EInstallBundleCacheStatsFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1442847"></a>

## InstallBundleUtil::GetAppVersion

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 32 · prototype

```
FString InstallBundleUtil::GetAppVersion()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442483)

Комментарий исходника

```
Returns the app version in the same format as BPS versions
```

<a id="sym-1442848"></a>

## InstallBundleUtil::HasInternetConnection

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 34 · prototype

```
bool InstallBundleUtil::HasInternetConnection(ENetworkConnectionType ConnectionType)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442484)

<a id="sym-1442849"></a>

## InstallBundleUtil::SplitHostUrl

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 36 · prototype

```
bool InstallBundleUtil::SplitHostUrl(const FStringView Url,FStringView & OutHost,FStringView & OutRemainder)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442485)

<a id="sym-1442850"></a>

## InstallBundleUtil::GetInstallBundlePauseReason

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 38 · prototype

```
const TCHAR * InstallBundleUtil::GetInstallBundlePauseReason(EInstallBundlePauseFlags Flags)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442486)

<a id="sym-1442851"></a>

## InstallBundleUtil::GetInstallBundleSectionPrefix

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 40 · prototype

```
const FString & InstallBundleUtil::GetInstallBundleSectionPrefix()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442487)

<a id="sym-1442852"></a>

## InstallBundleUtil::GetInstallBundleSubsetSectionPrefix

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 42 · prototype

```
const FString & InstallBundleUtil::GetInstallBundleSubsetSectionPrefix()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442488)

<a id="sym-1442853"></a>

## InstallBundleUtil::GetConfiguredBundleSources

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 44 · prototype

```
bool InstallBundleUtil::GetConfiguredBundleSources(TArray<FString> & OutSources,TMap<FString,FString> & OutFallbackSources)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442489)

<a id="sym-1442854"></a>

## InstallBundleUtil::HasInstallBundleInConfig

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 47 · prototype

```
bool InstallBundleUtil::HasInstallBundleInConfig(const FString & BundleName)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442490)

Комментарий исходника

```
returns true if the given BundleName exists in the InstallBundle.ini config
```

<a id="sym-1442855"></a>

## InstallBundleUtil::GetMountOptionsFromConfig

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 54 · prototype

```
bool InstallBundleUtil::GetMountOptionsFromConfig(const FStringView BundleName,FConfigMountOptions & OutMountOptions)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442491)

<a id="sym-1442856"></a>

## InstallBundleUtil::AllInstallBundlePredicate

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 57 · prototype

```
bool InstallBundleUtil::AllInstallBundlePredicate(const FConfigFile & InstallBundleConfig,const FString & Section)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442492)

Комментарий исходника

```
Returns true
```

<a id="sym-1442857"></a>

## InstallBundleUtil::IsPlatformInstallBundlePredicate

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 60 · prototype

```
bool InstallBundleUtil::IsPlatformInstallBundlePredicate(const FConfigFile & InstallBundleConfig,const FString & Section)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442493)

Комментарий исходника

```
Returns true if this bundle should be included in a platform package
```

<a id="sym-1442858"></a>

## InstallBundleUtil::LoadBundleRegexFromConfig

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 64 · prototype

```
TArray<TPair<FString,TArray<FRegexPattern>>> InstallBundleUtil::LoadBundleRegexFromConfig(const FConfigFile & InstallBundleConfig,TFunctionRef<bool (const FConfigFile & InstallBundleConfig,const FString & Section)> SectionPredicate=AllInstallBundlePredicate)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442494)

Комментарий исходника

```
Returns an ordered regex list used to map files to bundles
SectionPredicate can be used to exclude non-relavent bundles from the list
```

<a id="sym-1442859"></a>

## InstallBundleUtil::LoadBundleSubsetRegexFromConfig

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 69 · prototype

```
TArray<TPair<FString,TArray<FRegexPattern>>> InstallBundleUtil::LoadBundleSubsetRegexFromConfig(const FConfigFile & InstallBundleConfig)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442496)

Комментарий исходника

```
Returns an ordered regex list used to map files to bundle subsets
```

<a id="sym-1442860"></a>

## InstallBundleUtil::MatchBundleRegex

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 73 · prototype

```
bool InstallBundleUtil::MatchBundleRegex(const TArray<TPair<FString,TArray<FRegexPattern>>> & BundleRegexList,const FString & Path,FString & OutBundleName)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442497)

Комментарий исходника

```
Finds a matching install bundle for a given path
```

<a id="sym-1442861"></a>

## InstallBundleUtil::MatchBundleSubsetRegex

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 79 · prototype

```
bool InstallBundleUtil::MatchBundleSubsetRegex(const FString & BundleSubset,const TArray<TPair<FString,TArray<FRegexPattern>>> & BundleSubsetRegexList,const FString & Path)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442500)

Комментарий исходника

```
Return true for a matching install bundle subset for a given path
```

<a id="sym-1442862"></a>

## InstallBundleUtil::CastAsUnderlying

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 88 · function

```
auto & InstallBundleUtil::CastAsUnderlying(EnumType & Type)
```

Границы Ctags · строки 88–93

```
90 Операция — static_assert(TIsEnum<EnumType>::Value, "");
91 Операция — using UnderType = std::underlying_type_t<EnumType>;
92 Возвращает *reinterpret_cast<UnderType*>(&Type)
```

<a id="sym-1442863"></a>

## InstallBundleUtil::CastAsUnderlying

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 96 · function

```
const auto & InstallBundleUtil::CastAsUnderlying(const EnumType & Type)
```

Границы Ctags · строки 96–101

```
98 Операция — static_assert(TIsEnum<EnumType>::Value, "");
99 Операция — using UnderType = std::underlying_type_t<EnumType>;
100 Возвращает *reinterpret_cast<const UnderType*>(&Type)
```

<a id="sym-1442864"></a>

## InstallBundleUtil::CastToUnderlying

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 104 · function

```
auto InstallBundleUtil::CastToUnderlying(EnumType Type)
```

AST · строки 104–109

```
106 Операция — static_assert(TIsEnum<EnumType>::Value, "");
107 Операция — using UnderType = std::underlying_type_t<EnumType>;
108 Возвращает static_cast<UnderType>(Type)
```

<a id="sym-1442865"></a>

## InstallBundleUtil::TLexToString

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 112 · function

```
const TCHAR * InstallBundleUtil::TLexToString(EnumType E,const StringArrType & Strings)
```

AST · строки 112–126

```
114 Объявляет — constexpr auto Count = InstallBundleUtil::CastToUnderlying(EnumCount);
115 Операция — static_assert(Count == UE_ARRAY_COUNT(Strings), "");
117 Объявляет — auto Idx = InstallBundleUtil::CastToUnderlying(E);
118 Если (Idx >= 0 && Idx < Count)
120   Возвращает Strings[Idx]
122 Иначе
124   Возвращает TEXT("")
```

<a id="sym-1442866"></a>

## InstallBundleUtil::FInstallBundleManagerKeepAwake::FInstallBundleManagerKeepAwake

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 134 · function

```
InstallBundleUtil::FInstallBundleManagerKeepAwake::FInstallBundleManagerKeepAwake(bool bNeedsRendering=false)
```

AST · строки 134–135

```
135 Инициализирует — : FEmbeddedKeepAwake(bNeedsRendering ? TagWithRendering : Tag, bNeedsRendering)
135 Пустое тело функции.
```

<a id="sym-1442867"></a>

## InstallBundleUtil::FInstallBundleManagerScreenSaverControl::IncDisable

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 143 · prototype

```
void InstallBundleUtil::FInstallBundleManagerScreenSaverControl::IncDisable()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442503)

<a id="sym-1442868"></a>

## InstallBundleUtil::FInstallBundleManagerScreenSaverControl::DecDisable

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 144 · prototype

```
void InstallBundleUtil::FInstallBundleManagerScreenSaverControl::DecDisable()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442504)

<a id="sym-1442869"></a>

## InstallBundleUtil::FInstallBundleManagerScreenSaverControl::FInstallBundleManagerScreenSaverControl

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 147 · function

```
InstallBundleUtil::FInstallBundleManagerScreenSaverControl::FInstallBundleManagerScreenSaverControl()
```

Передаёт управление IncDisable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает IncDisable()
```

<a id="sym-1442870"></a>

## InstallBundleUtil::FInstallBundleManagerScreenSaverControl::~FInstallBundleManagerScreenSaverControl

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 152 · function

```
InstallBundleUtil::FInstallBundleManagerScreenSaverControl::~FInstallBundleManagerScreenSaverControl()
```

Передаёт управление DecDisable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает DecDisable()
```

<a id="sym-1442871"></a>

## InstallBundleUtil::FInstallBundleManagerScreenSaverControl::FInstallBundleManagerScreenSaverControl

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 157 · function

```
InstallBundleUtil::FInstallBundleManagerScreenSaverControl::FInstallBundleManagerScreenSaverControl(const FInstallBundleManagerScreenSaverControl & Other)
```

Передаёт управление IncDisable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает IncDisable()
```

<a id="sym-1442872"></a>

## InstallBundleUtil::FInstallBundleManagerScreenSaverControl::FInstallBundleManagerScreenSaverControl

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 161 · prototype

```
InstallBundleUtil::FInstallBundleManagerScreenSaverControl::FInstallBundleManagerScreenSaverControl(FInstallBundleManagerScreenSaverControl && Other)
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442873"></a>

## InstallBundleUtil::FInstallBundleManagerScreenSaverControl::operator =

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 163 · prototype

```
FInstallBundleManagerScreenSaverControl & InstallBundleUtil::FInstallBundleManagerScreenSaverControl::operator =(const FInstallBundleManagerScreenSaverControl & Other)
```

Явное объявление · строки 163–163

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1442874"></a>

## InstallBundleUtil::FInstallBundleManagerScreenSaverControl::operator =

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 164 · function

```
FInstallBundleManagerScreenSaverControl & InstallBundleUtil::FInstallBundleManagerScreenSaverControl::operator =(FInstallBundleManagerScreenSaverControl && Other)
```

Границы Ctags · строки 164–168

```
166 Вызывает DecDisable()
167 Возвращает *this
```

<a id="sym-1442875"></a>

## InstallBundleUtil::FInstallBundleSuppressAnalytics::FInstallBundleSuppressAnalytics

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 174 · prototype

```
InstallBundleUtil::FInstallBundleSuppressAnalytics::FInstallBundleSuppressAnalytics()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442505)

<a id="sym-1442876"></a>

## InstallBundleUtil::FInstallBundleSuppressAnalytics::~FInstallBundleSuppressAnalytics

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 175 · prototype

```
InstallBundleUtil::FInstallBundleSuppressAnalytics::~FInstallBundleSuppressAnalytics()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442506)

<a id="sym-1442877"></a>

## InstallBundleUtil::FInstallBundleSuppressAnalytics::Enable

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 177 · prototype

```
void InstallBundleUtil::FInstallBundleSuppressAnalytics::Enable()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442507)

<a id="sym-1442878"></a>

## InstallBundleUtil::FInstallBundleSuppressAnalytics::Disable

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 178 · prototype

```
void InstallBundleUtil::FInstallBundleSuppressAnalytics::Disable()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442508)

<a id="sym-1442879"></a>

## InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 180 · prototype

```
bool InstallBundleUtil::FInstallBundleSuppressAnalytics::IsEnabled()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442509)

<a id="sym-1442880"></a>

## InstallBundleUtil::FInstallBundleWork::FInstallBundleWork

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 189 · prototype

```
InstallBundleUtil::FInstallBundleWork::FInstallBundleWork()
```

Явное объявление · строки 189–189

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442881"></a>

## InstallBundleUtil::FInstallBundleWork::FInstallBundleWork

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 191 · function

```
InstallBundleUtil::FInstallBundleWork::FInstallBundleWork(TUniqueFunction<void ()> InWork,TUniqueFunction<void ()> InOnComplete)
```

AST · строки 191–194

```
192 Инициализирует — : WorkFunc(MoveTemp(InWork)) , OnCompleteFunc(MoveTemp(InOnComplete))
194 Пустое тело функции.
```

<a id="sym-1442882"></a>

## InstallBundleUtil::FInstallBundleWork::DoWork

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 196 · function

```
void InstallBundleUtil::FInstallBundleWork::DoWork()
```

AST · строки 196–202

```
198 Если (WorkFunc)
200   Вызывает WorkFunc()
```

<a id="sym-1442883"></a>

## InstallBundleUtil::FInstallBundleWork::CallOnComplete

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 204 · function

```
void InstallBundleUtil::FInstallBundleWork::CallOnComplete()
```

AST · строки 204–210

```
206 Если (OnCompleteFunc)
208   Вызывает OnCompleteFunc()
```

<a id="sym-1442884"></a>

## InstallBundleUtil::FInstallBundleWork::GetStatId

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 212 · function

```
TStatId InstallBundleUtil::FInstallBundleWork::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FInstallBundleWork, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FInstallBundleWork, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1442885"></a>

## InstallBundleUtil::StartInstallBundleAsyncIOTask

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 225 · prototype

```
void InstallBundleUtil::StartInstallBundleAsyncIOTask(TUniqueFunction<void ()> WorkFunc)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442510)

<a id="sym-1442886"></a>

## InstallBundleUtil::StartInstallBundleAsyncIOTask

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 227 · prototype

```
void InstallBundleUtil::StartInstallBundleAsyncIOTask(FQueuedThreadPool * ThreadPool,TUniqueFunction<void ()> WorkFunc)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442511)

<a id="sym-1442887"></a>

## InstallBundleUtil::StartInstallBundleAsyncIOTask

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 229 · prototype

```
void InstallBundleUtil::StartInstallBundleAsyncIOTask(TArray<TUniquePtr<FInstallBundleTask>> & Tasks,TUniqueFunction<void ()> WorkFunc,TUniqueFunction<void ()> OnComplete)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442512)

<a id="sym-1442888"></a>

## InstallBundleUtil::StartInstallBundleAsyncIOTask

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 231 · prototype

```
void InstallBundleUtil::StartInstallBundleAsyncIOTask(FQueuedThreadPool * ThreadPool,TArray<TUniquePtr<FInstallBundleTask>> & Tasks,TUniqueFunction<void ()> WorkFunc,TUniqueFunction<void ()> OnComplete)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442513)

<a id="sym-1442889"></a>

## InstallBundleUtil::FinishInstallBundleAsyncIOTasks

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 233 · prototype

```
void InstallBundleUtil::FinishInstallBundleAsyncIOTasks(TArray<TUniquePtr<FInstallBundleTask>> & Tasks)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442514)

<a id="sym-1442890"></a>

## InstallBundleUtil::CleanupInstallBundleAsyncIOTasks

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 235 · prototype

```
void InstallBundleUtil::CleanupInstallBundleAsyncIOTasks(TArray<TUniquePtr<FInstallBundleTask>> & Tasks)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442515)

<a id="sym-1442891"></a>

## InstallBundleUtil::FContentRequestStateStats::GetElapsedTime

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 244 · function

```
double InstallBundleUtil::FContentRequestStateStats::GetElapsedTime() const
```

AST · строки 244–247

```
246 Возвращает (EndTime > StartTime) ? (EndTime - StartTime) : 0.0
```

<a id="sym-1442892"></a>

## InstallBundleUtil::FContentRequestStats::GetElapsedTime

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 257 · function

```
double InstallBundleUtil::FContentRequestStats::GetElapsedTime() const
```

AST · строки 257–260

```
259 Возвращает (EndTime > StartTime) ? (EndTime - StartTime) : 0.0
```

<a id="sym-1442893"></a>

## InstallBundleUtil::FContentRequestStatsKey::FContentRequestStatsKey

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 270 · function

```
InstallBundleUtil::FContentRequestStatsKey::FContentRequestStatsKey(FName InBundleName,void * InCookie)
```

AST · строки 270–272

```
271 Инициализирует — : BundleName(InBundleName), Cookie(InCookie)
272 Пустое тело функции.
```

<a id="sym-1442894"></a>

## InstallBundleUtil::FContentRequestStatsKey::GetBundleName

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 274 · function

```
FName InstallBundleUtil::FContentRequestStatsKey::GetBundleName() const
```

AST · строки 274–274

```
274 Возвращает BundleName
```

<a id="sym-1442895"></a>

## InstallBundleUtil::FContentRequestStatsKey::GetCookie

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 275 · function

```
void * InstallBundleUtil::FContentRequestStatsKey::GetCookie() const
```

AST · строки 275–275

```
275 Возвращает Cookie
```

<a id="sym-1442896"></a>

## InstallBundleUtil::FContentRequestStatsKey::operator ==

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 277 · function

```
bool InstallBundleUtil::FContentRequestStatsKey::operator ==(const FContentRequestStatsKey & Other) const
```

AST · строки 277–280

```
279 Возвращает BundleName == Other.BundleName && Cookie == Other.Cookie
```

<a id="sym-1442897"></a>

## InstallBundleUtil::GetTypeHash

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 282 · function

```
uint32 InstallBundleUtil::GetTypeHash(const FContentRequestStatsKey & Key)
```

AST · строки 282–285

```
284 Возвращает HashCombineFast(GetTypeHash(Key.GetBundleName()), GetTypeHash(Key.GetCookie()))
```

<a id="sym-1442898"></a>

## InstallBundleUtil::FContentRequestStatsMap::StatsBegin

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 294 · prototype

```
void InstallBundleUtil::FContentRequestStatsMap::StatsBegin(const FContentRequestStatsKey & Key)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442516)

<a id="sym-1442899"></a>

## InstallBundleUtil::FContentRequestStatsMap::StatsEnd

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 295 · prototype

```
void InstallBundleUtil::FContentRequestStatsMap::StatsEnd(const FContentRequestStatsKey & Key)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442517)

<a id="sym-1442900"></a>

## InstallBundleUtil::FContentRequestStatsMap::StatsBegin

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 296 · prototype

```
void InstallBundleUtil::FContentRequestStatsMap::StatsBegin(const FContentRequestStatsKey & Key,const TCHAR * State)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442521)

<a id="sym-1442901"></a>

## InstallBundleUtil::FContentRequestStatsMap::StatsEnd

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 297 · prototype

```
void InstallBundleUtil::FContentRequestStatsMap::StatsEnd(const FContentRequestStatsKey & Key,const TCHAR * State,uint64 DataSize=0)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442522)

<a id="sym-1442902"></a>

## InstallBundleUtil::FContentRequestStatsMap::StatsReset

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 298 · prototype

```
void InstallBundleUtil::FContentRequestStatsMap::StatsReset(const FContentRequestStatsKey & Key)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442519)

<a id="sym-1442903"></a>

## InstallBundleUtil::FContentRequestStatsMap::FindStats

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 300 · function

```
const FContentRequestStats * InstallBundleUtil::FContentRequestStatsMap::FindStats(const FContentRequestStatsKey & Key) const
```

Возвращает результат StatsMap.Find с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает StatsMap.Find(Key)
```

<a id="sym-1442904"></a>

## InstallBundleUtil::FContentRequestStatsMap::FindStatsChecked

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 305 · function

```
const FContentRequestStats & InstallBundleUtil::FContentRequestStatsMap::FindStatsChecked(const FContentRequestStatsKey & Key) const
```

Возвращает результат StatsMap.FindChecked с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 305–308

```
307 Возвращает StatsMap.FindChecked(Key)
```

<a id="sym-1442905"></a>

## InstallBundleUtil::FContentRequestStatsMap::StatsBegin

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 311 · function

```
void InstallBundleUtil::FContentRequestStatsMap::StatsBegin(FName BundleName)
```

AST · строки 311–311

```
311 Вызывает StatsBegin(FContentRequestStatsKey(BundleName, nullptr))
```

<a id="sym-1442906"></a>

## InstallBundleUtil::FContentRequestStatsMap::StatsEnd

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 313 · function

```
void InstallBundleUtil::FContentRequestStatsMap::StatsEnd(FName BundleName)
```

AST · строки 313–313

```
313 Вызывает StatsEnd(FContentRequestStatsKey(BundleName, nullptr))
```

<a id="sym-1442907"></a>

## InstallBundleUtil::FContentRequestStatsMap::StatsBegin

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 315 · function

```
void InstallBundleUtil::FContentRequestStatsMap::StatsBegin(FName BundleName,const TCHAR * State)
```

AST · строки 315–315

```
315 Вызывает StatsBegin(FContentRequestStatsKey(BundleName, nullptr))
```

<a id="sym-1442908"></a>

## InstallBundleUtil::FContentRequestStatsMap::StatsEnd

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 317 · function

```
void InstallBundleUtil::FContentRequestStatsMap::StatsEnd(FName BundleName,const TCHAR * State,uint64 DataSize=0)
```

AST · строки 317–317

```
317 Вызывает StatsEnd(FContentRequestStatsKey(BundleName, nullptr))
```

<a id="sym-1442909"></a>

## InstallBundleUtil::FContentRequestStatsMap::StatsReset

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 319 · function

```
void InstallBundleUtil::FContentRequestStatsMap::StatsReset(FName BundleName)
```

AST · строки 319–319

```
319 Вызывает StatsReset(FContentRequestStatsKey(BundleName, nullptr))
```

<a id="sym-1442910"></a>

## InstallBundleUtil::FContentRequestStatsMap::GetMap

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 322 · function

```
const TMap<FContentRequestStatsKey,FContentRequestStats> & InstallBundleUtil::FContentRequestStatsMap::GetMap()
```

Границы Ctags · строки 322–322

```
322 Возвращает StatsMap
```

<a id="sym-1442911"></a>

## InstallBundleUtil::PersistentStats::LexToString

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 358 · prototype

```
const FString & InstallBundleUtil::PersistentStats::LexToString(ETimingStatNames InType)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442523)

<a id="sym-1442912"></a>

## InstallBundleUtil::PersistentStats::LexToString

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 359 · prototype

```
const FString & InstallBundleUtil::PersistentStats::LexToString(ECountStatNames InType)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442524)

<a id="sym-1442913"></a>

## InstallBundleUtil::PersistentStats::IsTimerReal

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 362 · prototype

```
bool InstallBundleUtil::PersistentStats::IsTimerReal(ETimingStatNames InTimer)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442525)

Комментарий исходника

```
Returns if the timer is in the _Real set
```

<a id="sym-1442914"></a>

## InstallBundleUtil::PersistentStats::IsTimerFG

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 364 · prototype

```
bool InstallBundleUtil::PersistentStats::IsTimerFG(ETimingStatNames InTimer)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442526)

Комментарий исходника

```
Returns if the timer is in the _FG set
```

<a id="sym-1442915"></a>

## InstallBundleUtil::PersistentStats::IsTimerBG

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 366 · prototype

```
bool InstallBundleUtil::PersistentStats::IsTimerBG(ETimingStatNames InTimer)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442527)

Комментарий исходника

```
Returns if the timer is in the _BG set
```

<a id="sym-1442916"></a>

## InstallBundleUtil::PersistentStats::GetAssociatedRealTimerName

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 369 · prototype

```
ETimingStatNames InstallBundleUtil::PersistentStats::GetAssociatedRealTimerName(ETimingStatNames InTimerType)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442528)

Комментарий исходника

```
Gets the _Real timer when supplied with the corresponding _FG or _BG timer name
```

<a id="sym-1442917"></a>

## InstallBundleUtil::PersistentStats::GetAssociatedFGTimerName

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 371 · prototype

```
ETimingStatNames InstallBundleUtil::PersistentStats::GetAssociatedFGTimerName(ETimingStatNames InTimerType)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442529)

Комментарий исходника

```
Gets the _FG timer when supplied with the corresponding _Real or _BG timer name
```

<a id="sym-1442918"></a>

## InstallBundleUtil::PersistentStats::GetAssociatedBGTimerName

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 373 · prototype

```
ETimingStatNames InstallBundleUtil::PersistentStats::GetAssociatedBGTimerName(ETimingStatNames InTimerType)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442530)

Комментарий исходника

```
Gets the _BG timer when supplied with the corresponding _Real or _FG timer name
```

<a id="sym-1442919"></a>

## InstallBundleUtil::PersistentStats::FPersistentTimerData::FPersistentTimerData

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 384 · function

```
InstallBundleUtil::PersistentStats::FPersistentTimerData::FPersistentTimerData()
```

AST · строки 384–387

```
385 Инициализирует — : LastUpdateTime(0.) , CurrentValue(0.)
387 Пустое тело функции.
```

<a id="sym-1442920"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::~FPersistentStatsBase

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 406 · function

```
InstallBundleUtil::PersistentStats::FPersistentStatsBase::~FPersistentStatsBase()
```

AST · строки 406–406

```
406 Пустое тело функции.
```

<a id="sym-1442921"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::StatsBegin

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 409 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::StatsBegin(const FString & ExpectedAnalyticsID,bool bForceResetData=false)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442545)

Комментарий исходника

```
Tries to load persistent stats from disk and determine if we need to resume our previous persistent session or start a new one
```

<a id="sym-1442922"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::StatsEnd

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 413 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::StatsEnd(bool bStopAllActiveTimers=true)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442546)

Комментарий исходника

```
Tries to set this stat pool as "inactive". By default also stop all active timers.
NOTE: If you don't stop all active timers future calls to UpdateTimingStat will still increment this value and save it off!
```

<a id="sym-1442923"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::IsTimingStatStarted

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 415 · prototype

```
bool InstallBundleUtil::PersistentStats::FPersistentStatsBase::IsTimingStatStarted(ETimingStatNames StatToUpdate) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1442924"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::StartTimingStat

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 416 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::StartTimingStat(ETimingStatNames StatToUpdate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1442925"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::StopTimingStat

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 417 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::StopTimingStat(ETimingStatNames StatToUpdate,bool UpdateTimerOnStop=true)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 962](symbols-1443.md#sym-1442544) · [строка 1040](symbols-1443.md#sym-1442548)

<a id="sym-1442926"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::UpdateTimingStat

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 418 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::UpdateTimingStat(ETimingStatNames StatToUpdate)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 905](symbols-1443.md#sym-1442540) · [строка 915](symbols-1443.md#sym-1442541) · [строка 950](symbols-1443.md#sym-1442543) · [строка 1016](symbols-1443.md#sym-1442548)

<a id="sym-1442927"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::UpdateAllActiveTimers

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 420 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::UpdateAllActiveTimers()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442543)

<a id="sym-1442928"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::StopAllActiveTimers

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 421 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::StopAllActiveTimers()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442544)

<a id="sym-1442929"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::IsActive

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 423 · function

```
bool InstallBundleUtil::PersistentStats::FPersistentStatsBase::IsActive() const
```

AST · строки 423–423

```
423 Возвращает bIsActive
```

<a id="sym-1442930"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::IsDirty

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 424 · function

```
bool InstallBundleUtil::PersistentStats::FPersistentStatsBase::IsDirty() const
```

AST · строки 424–424

```
424 Возвращает bIsDirty
```

<a id="sym-1442931"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::IncrementCountStat

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 426 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::IncrementCountStat(PersistentStats::ECountStatNames StatToUpdate)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442538)

<a id="sym-1442932"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::HasTimingStat

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 428 · prototype

```
bool InstallBundleUtil::PersistentStats::FPersistentStatsBase::HasTimingStat(ETimingStatNames StatToCheck) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442534)

<a id="sym-1442933"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::HasCountStat

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 429 · prototype

```
bool InstallBundleUtil::PersistentStats::FPersistentStatsBase::HasCountStat(ECountStatNames StatToCheck) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442535)

<a id="sym-1442934"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::GetTimingStatData

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 431 · prototype

```
const FPersistentTimerData * InstallBundleUtil::PersistentStats::FPersistentStatsBase::GetTimingStatData(ETimingStatNames StatToGet) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442536)

<a id="sym-1442935"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::GetCountStatData

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 432 · prototype

```
const int * InstallBundleUtil::PersistentStats::FPersistentStatsBase::GetCountStatData(ECountStatNames StatToGet) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442537)

<a id="sym-1442936"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::SaveStatsToDisk

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 436 · prototype

```
bool InstallBundleUtil::PersistentStats::FPersistentStatsBase::SaveStatsToDisk()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442532)

Комментарий исходника

```
Saves the persistent stat data to disk in the location returned by GetFullPathForStatFile()
Returns True if that save succeeds and false otherwise.
```

<a id="sym-1442937"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::LoadStatsFromDisk

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 440 · prototype

```
bool InstallBundleUtil::PersistentStats::FPersistentStatsBase::LoadStatsFromDisk()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442531)

Комментарий исходника

```
Function that allows you to load stats from disk. Returns true if stats were either loaded from disk now, or previously were loaded from disk.
NOTE: This does not begin stat collection, so you should still call StatsBegin on this before handling any stats!
```

<a id="sym-1442938"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::ResetStats

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 443 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::ResetStats(const FString & NewAnalyticsSessionID)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442533)

<a id="sym-1442939"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::OnLoadingDataFromDisk

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 449 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::OnLoadingDataFromDisk()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442547)

Комментарий исходника

```
Called after we load data but before we process any of it.
Useful for fixing up the data loaded from disk before it changes or is acted upon by anything else
NOTE: A call to LoadStatsFromDisk will not necessarily call this! It will only be called when data is actually pulled from
the disk, and its possible to skip pulling data from the disk!
```

<a id="sym-1442940"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::HandleTimerStatsAfterDataLoad

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 452 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatsBase::HandleTimerStatsAfterDataLoad()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442548)

Комментарий исходника

```
Helper to try and reconcile offline and active timers after we load data from disk
```

<a id="sym-1442941"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::FPersistentStatsBase

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 455 · function

```
InstallBundleUtil::PersistentStats::FPersistentStatsBase::FPersistentStatsBase()
```

AST · строки 455–463

```
456 Инициализирует — : TimingStatsMap() , CountStatMap() , AnalyticsSessionID() , bIsActive(false) , bIsDirty(false) , bHasLoadedFromDisk(false)
462 Пустое тело функции.
```

<a id="sym-1442942"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::GetBaseExpectedAnalyticsID

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 480 · prototype

```
const FString InstallBundleUtil::PersistentStats::FPersistentStatsBase::GetBaseExpectedAnalyticsID()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442590)

Комментарий исходника

```
Helper function that generates a basic ExpectedAnalyticsID from device and UE information
```

<a id="sym-1442943"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatsBase::GetFullPathForStatFile

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 485 · prototype

```
const FString InstallBundleUtil::PersistentStats::FPersistentStatsBase::GetFullPathForStatFile() const
```

Явное объявление · строки 485–485

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1442944"></a>

## InstallBundleUtil::PersistentStats::FBundlePersistentStats::FBundlePersistentStats

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 502 · prototype

```
InstallBundleUtil::PersistentStats::FBundlePersistentStats::FBundlePersistentStats()
```

Явное объявление · строки 502–502

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1442945"></a>

## InstallBundleUtil::PersistentStats::FBundlePersistentStats::FBundlePersistentStats

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 508 · function

```
InstallBundleUtil::PersistentStats::FBundlePersistentStats::FBundlePersistentStats(FName BundleNameIn)
```

AST · строки 508–511

```
509 Инициализирует — : BundleName(BundleNameIn.ToString())
510 Пустое тело функции.
```

<a id="sym-1442946"></a>

## InstallBundleUtil::PersistentStats::FBundlePersistentStats::~FBundlePersistentStats

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 513 · prototype

```
InstallBundleUtil::PersistentStats::FBundlePersistentStats::~FBundlePersistentStats()
```

Явное объявление · строки 513–513

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442947"></a>

## InstallBundleUtil::PersistentStats::FBundlePersistentStats::GetFullPathForStatFile

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 517 · prototype

```
const FString InstallBundleUtil::PersistentStats::FBundlePersistentStats::GetFullPathForStatFile() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442553)

<a id="sym-1442948"></a>

## InstallBundleUtil::PersistentStats::FSessionPersistentStats::FSessionPersistentStats

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 534 · prototype

```
InstallBundleUtil::PersistentStats::FSessionPersistentStats::FSessionPersistentStats()
```

Явное объявление · строки 534–534

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1442949"></a>

## InstallBundleUtil::PersistentStats::FSessionPersistentStats::FSessionPersistentStats

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 543 · function

```
InstallBundleUtil::PersistentStats::FSessionPersistentStats::FSessionPersistentStats(const FString & ContentRequestNameIn)
```

AST · строки 543–547

```
544 Инициализирует — : SessionName(ContentRequestNameIn) , RequiredBundles()
546 Пустое тело функции.
```

<a id="sym-1442950"></a>

## InstallBundleUtil::PersistentStats::FSessionPersistentStats::~FSessionPersistentStats

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 549 · prototype

```
InstallBundleUtil::PersistentStats::FSessionPersistentStats::~FSessionPersistentStats()
```

Явное объявление · строки 549–549

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442951"></a>

## InstallBundleUtil::PersistentStats::FSessionPersistentStats::AddRequiredBundles

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 551 · prototype

```
void InstallBundleUtil::PersistentStats::FSessionPersistentStats::AddRequiredBundles(const TArray<FString> & RequiredBundlesToAdd)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442549)

<a id="sym-1442952"></a>

## InstallBundleUtil::PersistentStats::FSessionPersistentStats::AddRequiredBundles

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 552 · prototype

```
void InstallBundleUtil::PersistentStats::FSessionPersistentStats::AddRequiredBundles(const TArray<FName> & RequiredBundlesToAdd)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442550)

<a id="sym-1442953"></a>

## InstallBundleUtil::PersistentStats::FSessionPersistentStats::ResetRequiredBundles

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 556 · prototype

```
void InstallBundleUtil::PersistentStats::FSessionPersistentStats::ResetRequiredBundles(const TArray<FString> & NewRequiredBundles=TArray<FString> ())
```

[Разбор связанной реализации](symbols-1443.md#sym-1442552)

Комментарий исходника

```
Removes all Required Bundle Names except the ones in the NewRequiredBundlesList. If no NewRequiredBundlesList is supplied, just erases all RequiredBundles.
This includes ones loaded from the persistent cache from previous runs. This re-saves the persistent cache file so they will be removed completely.
```

<a id="sym-1442954"></a>

## InstallBundleUtil::PersistentStats::FSessionPersistentStats::GetRequiredBundles

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 559 · prototype

```
void InstallBundleUtil::PersistentStats::FSessionPersistentStats::GetRequiredBundles(TArray<FString> & OutRequiredBundles) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442551)

Комментарий исходника

```
Populates the passed in TArray with all the required bundles' names
```

<a id="sym-1442955"></a>

## InstallBundleUtil::PersistentStats::FSessionPersistentStats::GetFullPathForStatFile

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 563 · prototype

```
const FString InstallBundleUtil::PersistentStats::FSessionPersistentStats::GetFullPathForStatFile() const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442554)

<a id="sym-1442956"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::FPersistentStatContainerBase

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 570 · prototype

```
InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::FPersistentStatContainerBase()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442555)

<a id="sym-1442957"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::~FPersistentStatContainerBase

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 571 · prototype

```
InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::~FPersistentStatContainerBase()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442556)

<a id="sym-1442958"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::InitializeBase

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 574 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::InitializeBase()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442557)

Комментарий исходника

```
NOTE! These 2 functions are not virtual as we call them in the construct/deconstructor!
```

<a id="sym-1442959"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::ShutdownBase

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 575 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::ShutdownBase()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442558)

<a id="sym-1442960"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StartBundlePersistentStatTracking

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 580 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StartBundlePersistentStatTracking(FName BundleName,const FString & ExpectedAnalyticsID=FString (),bool bForceResetStatData=false)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442567)

Комментарий исходника

```
Starts Bundle Persistent Stat Tracking for the given BundleName. Will automatically load applicable data from the disk and reset that cache
if the ExpectedAnalyticsID doesn't match the one previously serialized.
Uses FInstallBundleStatsContainerBase::GetBaseExpectedAnalyticsID if an ExpectedAnalyticsID is not passed in or empty
```

<a id="sym-1442961"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StartSessionPersistentStatTracking

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 585 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StartSessionPersistentStatTracking(const FString & SessionName,const TArray<FName> & RequiredBundles=TArray<FName> (),const FString & ExpectedAnalyticsID=FString (),bool bForceResetStatData=false)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442568)

Комментарий исходника

```
Starts Session Persistent Stat Tracking under the given SessionName. Will automatically load applicable data from the disk and reset that cache
if the ExpectedAnalyticsID doesn't match the one previously serialized.
Uses FInstallBundleStatsContainerBase::GetBaseExpectedAnalyticsID if an ExpectedAnalyticsID is not passed in or empty
```

<a id="sym-1442962"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StopBundlePersistentStatTracking

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 587 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StopBundlePersistentStatTracking(FName BundleName,bool bStopAllActiveTimers=true)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442569)

<a id="sym-1442963"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StopSessionPersistentStatTracking

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 588 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StopSessionPersistentStatTracking(const FString & SessionName,bool bStopAllActiveTimers=true)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442570)

<a id="sym-1442964"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StartBundlePersistentStatTimer

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 590 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StartBundlePersistentStatTimer(FName BundleName,ETimingStatNames TimerToStart)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442572)

<a id="sym-1442965"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StartSessionPersistentStatTimer

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 591 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StartSessionPersistentStatTimer(const FString & SessionName,ETimingStatNames TimerToStart)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442573)

<a id="sym-1442966"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StopBundlePersistentStatTimer

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 593 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StopBundlePersistentStatTimer(FName BundleName,ETimingStatNames TimerToStop)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442574)

<a id="sym-1442967"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StopSessionPersistentStatTimer

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 594 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::StopSessionPersistentStatTimer(const FString & SessionName,ETimingStatNames TimerToStop)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442575)

<a id="sym-1442968"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateBundlePersistentStatTimer

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 596 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateBundlePersistentStatTimer(FName BundleName,ETimingStatNames TimerToUpdate)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442576)

<a id="sym-1442969"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateSessionPersistentStatTimer

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 597 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateSessionPersistentStatTimer(const FString & SessionName,ETimingStatNames TimerToUpdate)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442577)

<a id="sym-1442970"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::IncrementBundlePersistentCounter

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 599 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::IncrementBundlePersistentCounter(FName BundleName,ECountStatNames CounterToUpdate)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442578)

<a id="sym-1442971"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::IncrementSessionPersistentCounter

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 600 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::IncrementSessionPersistentCounter(const FString & SessionName,ECountStatNames CounterToUpdate)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442579)

<a id="sym-1442972"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::GetBundleStat

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 602 · prototype

```
const FBundlePersistentStats * InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::GetBundleStat(FName BundleName) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442591)

<a id="sym-1442973"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::GetSessionStat

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 603 · prototype

```
const FSessionPersistentStats * InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::GetSessionStat(const FString & SessionName) const
```

[Разбор связанной реализации](symbols-1443.md#sym-1442592)

<a id="sym-1442974"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::SaveAllDirtyStatsToDisk

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 605 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::SaveAllDirtyStatsToDisk()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442564)

<a id="sym-1442975"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::RemoveSessionStats

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 608 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::RemoveSessionStats(const FString & SessionName)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442565)

Комментарий исходника

```
Deletes persistent stat information from our stats for this Session/Bundle to reduce memory useage
```

<a id="sym-1442976"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::RemoveBundleStats

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 609 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::RemoveBundleStats(FName BundleName)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442566)

<a id="sym-1442977"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::Tick

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 612 · prototype

```
bool InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::Tick(float dt)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442559)

<a id="sym-1442978"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::ResetTimerUpdate

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 613 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::ResetTimerUpdate()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442562)

<a id="sym-1442979"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::ResetDirtyStatUpdate

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 614 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::ResetDirtyStatUpdate()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442563)

<a id="sym-1442980"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateAllBundlesActiveTimers

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 616 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateAllBundlesActiveTimers()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442588)

<a id="sym-1442981"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateAllSessionActiveTimers

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 617 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateAllSessionActiveTimers()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442589)

<a id="sym-1442982"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnApp_EnteringBackground

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 619 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnApp_EnteringBackground()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442580)

<a id="sym-1442983"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnApp_EnteringForeground

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 620 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnApp_EnteringForeground()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442581)

<a id="sym-1442984"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnBackground_HandleBundleStats

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 622 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnBackground_HandleBundleStats()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442582)

<a id="sym-1442985"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnForeground_HandleBundleStats

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 623 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnForeground_HandleBundleStats()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442583)

<a id="sym-1442986"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnBackground_HandleSessionStats

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 624 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnBackground_HandleSessionStats()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442584)

<a id="sym-1442987"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnForeground_HandleSessionStats

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 625 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnForeground_HandleSessionStats()
```

[Разбор связанной реализации](symbols-1443.md#sym-1442585)

<a id="sym-1442988"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnTimerStartedForStat

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 629 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnTimerStartedForStat(FPersistentStatsBase & BundleStatForTimer,ETimingStatNames TimerStarted)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442560)

Комментарий исходника

```
Called whenever we start a timer
NOTE: doesn't get called by timer's being Start/Stopped for bShouldAutoHandleFGBGStats
```

<a id="sym-1442989"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnTimerStoppedForStat

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 633 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::OnTimerStoppedForStat(FPersistentStatsBase & BundleStatForTimer,ETimingStatNames TimerStarted)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442561)

Комментарий исходника

```
Called whenever we stop a timer
NOTE: doesn't get called by timer's being Start/Stopped for bShouldAutoHandleFGBGStats
```

<a id="sym-1442990"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateStatsForBackground

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 637 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateStatsForBackground(FPersistentStatsBase & StatToUpdate)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442586)

Комментарий исходника

```
Stops active foreground timers when going to background and starts applicable background version
Also increments background counters
```

<a id="sym-1442991"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateStatsForForeground

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 641 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::UpdateStatsForForeground(FPersistentStatsBase & StatToUpdate)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442587)

Комментарий исходника

```
Stops active background timers and resumes applicable foreground timers
Also increments foreground counters
```

<a id="sym-1442992"></a>

## InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::LoadRequiredBundleDataFromDiskForSession

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 647 · prototype

```
void InstallBundleUtil::PersistentStats::FPersistentStatContainerBase::LoadRequiredBundleDataFromDiskForSession(const FString & SessionName)
```

[Разбор связанной реализации](symbols-1443.md#sym-1442571)

Комментарий исходника

```
Goes through this Session's RequiredBundles and loads data from disk for those bundles. Allows us to make sure we have
full data in memory from disk without having to know the previous runs AnalyticsID to call StatsBegin on that bundle.
NOTE: You should still call StatsBegin on the listed bundles before Starting/Incrementing/ETC any analytics! This just
ensures that the previous run data exists for this given session!
```

<a id="sym-1442993"></a>

## InstallBundleUtil::IBundleSourceContentRequestSharedContext::~IBundleSourceContentRequestSharedContext

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 701 · prototype

```
InstallBundleUtil::IBundleSourceContentRequestSharedContext::~IBundleSourceContentRequestSharedContext()
```

Явное объявление · строки 701–701

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442994"></a>

## InstallBundleUtil::FContentRequestSharedContext::FContentRequestSharedContext

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 706 · prototype

```
InstallBundleUtil::FContentRequestSharedContext::FContentRequestSharedContext()
```

Явное объявление · строки 706–706

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442995"></a>

## InstallBundleUtil::FContentRequestSharedContext::FContentRequestSharedContext

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 707 · prototype

```
InstallBundleUtil::FContentRequestSharedContext::FContentRequestSharedContext(const FContentRequestSharedContext & Other)
```

Явное объявление · строки 707–707

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1442996"></a>

## InstallBundleUtil::FContentRequestSharedContext::FContentRequestSharedContext

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 708 · prototype

```
InstallBundleUtil::FContentRequestSharedContext::FContentRequestSharedContext(FContentRequestSharedContext && Other)
```

Явное объявление · строки 708–708

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1442997"></a>

## InstallBundleUtil::FContentRequestSharedContext::operator =

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 709 · prototype

```
FContentRequestSharedContext & InstallBundleUtil::FContentRequestSharedContext::operator =(const FContentRequestSharedContext & Other)
```

Явное объявление · строки 709–709

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1442998"></a>

## InstallBundleUtil::FContentRequestSharedContext::operator =

Source/Runtime/InstallBundleManager/Public/InstallBundleUtils.h, строка 710 · prototype

```
FContentRequestSharedContext & InstallBundleUtil::FContentRequestSharedContext::operator =(FContentRequestSharedContext && Other)
```

Явное объявление · строки 710–710

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1442999"></a>

## __Thunk__AnnotateHappensBefore

Source/Runtime/Instrumentation/Internal/Instrumentation/EntryPoints.h, строка 12 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void __Thunk__AnnotateHappensBefore(const char * f,int l,void * addr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 23](symbols-1444.md#sym-1443009)

<a id="sym-1443000"></a>

## __Thunk__AnnotateHappensAfter

Source/Runtime/Instrumentation/Internal/Instrumentation/EntryPoints.h, строка 13 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void __Thunk__AnnotateHappensAfter(const char * f,int l,void * addr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 28](symbols-1444.md#sym-1443010)

